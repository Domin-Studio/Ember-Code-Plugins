//! CSS Peek for Ember Code.
//!
//! In HTML, JSX/TSX and Vue files, hovering a name in a `class`, `className`
//! or `id` attribute shows the stylesheet rules that use it, and Go to
//! Definition (F12) jumps to the first one. Stylesheets are the project's
//! `.css`, `.scss`, `.sass` and `.less` files.

wit_bindgen::generate!({
    world: "language-extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::language::{Guest as Language, Location};
use exports::ember::plugin::plugin::{Command, Guest};

struct CssPeek;

/// A class (`.name`) or id (`#name`) found at the cursor.
#[derive(Debug, PartialEq)]
struct Selector {
    prefix: char,
    name: String,
}

impl Selector {
    fn text(&self) -> String {
        format!("{}{}", self.prefix, self.name)
    }
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

/// The class or id name under (line, column), if the cursor is inside a
/// `class=`, `className=`, `:class=` or `id=` attribute value on that line.
fn selector_at(text: &str, line: u32, column: u32) -> Option<Selector> {
    let chars: Vec<char> = text.lines().nth(line as usize)?.chars().collect();
    let col = (column as usize).min(chars.len());
    // The word under the cursor.
    let start = (0..col)
        .rev()
        .take_while(|&i| is_name_char(chars[i]))
        .last()
        .unwrap_or(col);
    let end = (col..chars.len())
        .take_while(|&i| is_name_char(chars[i]))
        .last()
        .map_or(col, |i| i + 1);
    if start >= end {
        return None;
    }
    // The opening quote of the attribute value it's in, then the attribute name.
    let quote_at = (0..start)
        .rev()
        .find(|&i| matches!(chars[i], '"' | '\'' | '`'))?;
    let mut i = quote_at;
    // JSX: className={'card'}
    if i > 0 && chars[i - 1] == '{' {
        i -= 1;
    }
    while i > 0 && chars[i - 1] == ' ' {
        i -= 1;
    }
    if i == 0 || chars[i - 1] != '=' {
        return None;
    }
    i -= 1;
    while i > 0 && chars[i - 1] == ' ' {
        i -= 1;
    }
    let attr_end = i;
    let attr_start = (0..attr_end)
        .rev()
        .take_while(|&j| is_name_char(chars[j]) || chars[j] == ':')
        .last()?;
    let attr: String = chars[attr_start..attr_end]
        .iter()
        .collect::<String>()
        .trim_start_matches(':')
        .to_lowercase();
    // No quote may close the value between the attribute and the word.
    let closing = chars[quote_at + 1..start].contains(&chars[quote_at]);
    if closing {
        return None;
    }
    let prefix = match attr.as_str() {
        "class" | "classname" => '.',
        "id" => '#',
        _ => return None,
    };
    Some(Selector {
        prefix,
        name: chars[start..end].iter().collect(),
    })
}

/// Blanks out comments (keeping line and column positions).
fn without_comments(css: &str) -> Vec<char> {
    let mut out: Vec<char> = css.chars().collect();
    let mut i = 0;
    while i < out.len() {
        if out[i] == '/' && out.get(i + 1) == Some(&'*') {
            let mut j = i;
            while j < out.len() && !(out[j] == '*' && out.get(j + 1) == Some(&'/') && j > i + 1) {
                if out[j] != '\n' {
                    out[j] = ' ';
                }
                j += 1;
            }
            for k in j..(j + 2).min(out.len()) {
                out[k] = ' ';
            }
            i = j + 2;
        } else if out[i] == '/' && out.get(i + 1) == Some(&'/') && (i == 0 || out[i - 1] != ':') {
            // SCSS / Less line comments (not the `//` in `url(https://…)`).
            while i < out.len() && out[i] != '\n' {
                out[i] = ' ';
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

/// A rule using the selector: where it is and the rule's text.
#[derive(Debug, PartialEq)]
struct Rule {
    line: u32,
    column: u32,
    text: String,
}

/// Every rule in a stylesheet whose selector list uses `selector`.
fn find_rules(css: &str, selector: &Selector) -> Vec<Rule> {
    let code = without_comments(css);
    let needle: Vec<char> = selector.text().chars().collect();
    let original: Vec<char> = css.chars().collect();
    let mut rules = Vec::new();
    let mut i = 0;
    while i + needle.len() <= code.len() {
        if code[i..i + needle.len()] != needle[..] {
            i += 1;
            continue;
        }
        let after = code.get(i + needle.len()).copied();
        let whole = !after.is_some_and(is_name_char)
            && !(i > 0 && is_name_char(code[i - 1]) && selector.prefix == '#');
        // A selector reaches `{` before any `;` or `}` (otherwise it's a value, e.g. a colour #abc).
        let opens = code[i..]
            .iter()
            .position(|&c| matches!(c, '{' | ';' | '}'))
            .filter(|&p| code[i + p] == '{');
        if let (true, Some(open_rel)) = (whole, opens) {
            let open = i + open_rel;
            let line_start = code[..i]
                .iter()
                .rposition(|&c| c == '\n')
                .map_or(0, |p| p + 1);
            let mut depth = 0;
            let mut close = open;
            for (k, &c) in code.iter().enumerate().skip(open) {
                match c {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            close = k;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let text: String = original[line_start..=close.min(original.len() - 1)]
                .iter()
                .collect();
            let line = code[..i].iter().filter(|&&c| c == '\n').count() as u32;
            rules.push(Rule {
                line,
                column: (i - line_start) as u32,
                text,
            });
            i = open + 1;
        } else {
            i += 1;
        }
    }
    rules
}

/// Shortens a rule to at most `max` lines for the hover.
fn clip(text: &str, max: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() <= max {
        return text.to_string();
    }
    format!("{}\n  …", lines[..max].join("\n"))
}

fn search_glob() -> String {
    integrations::get_config("stylesheets")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "**/*.{css,scss,sass,less}".to_string())
}

/// (file, rule) for every stylesheet rule using the selector.
fn rules_for(selector: &Selector) -> Vec<(String, Rule)> {
    let mut found = Vec::new();
    for file in integrations::find_files(&search_glob(), 500) {
        let Ok(css) = host::read_file(&file) else {
            continue;
        };
        found.extend(
            find_rules(&css, selector)
                .into_iter()
                .map(|r| (file.clone(), r)),
        );
    }
    found
}

impl Guest for CssPeek {
    fn activate() -> Vec<Command> {
        Vec::new()
    }

    fn run_command(id: String) -> Result<(), String> {
        Err(format!("unknown command {id}"))
    }

    fn active_file_changed(_path: Option<String>) {}
}

impl Language for CssPeek {
    fn languages() -> Vec<String> {
        ["html", "javascriptreact", "typescriptreact", "vue", "php"]
            .map(String::from)
            .to_vec()
    }

    fn definition(_path: String, text: String, line: u32, column: u32) -> Vec<Location> {
        let Some(selector) = selector_at(&text, line, column) else {
            return Vec::new();
        };
        rules_for(&selector)
            .into_iter()
            .map(|(path, r)| {
                let end = r.column + selector.text().chars().count() as u32;
                Location {
                    path,
                    line: r.line,
                    column: r.column,
                    end_line: r.line,
                    end_column: end,
                }
            })
            .collect()
    }

    fn hover(_path: String, text: String, line: u32, column: u32) -> Option<String> {
        if integrations::get_config("hover").is_some_and(|v| v.trim() == "false") {
            return None;
        }
        let selector = selector_at(&text, line, column)?;
        let rules = rules_for(&selector);
        if rules.is_empty() {
            return None;
        }
        let shown: Vec<String> = rules
            .iter()
            .take(3)
            .map(|(file, r)| format!("{file}:{}\n{}", r.line + 1, clip(&r.text, 12)))
            .collect();
        let more = rules.len().saturating_sub(3);
        let tail = if more > 0 {
            format!("\n\n(+{more} more)")
        } else {
            String::new()
        };
        Some(format!("{}{tail}", shown.join("\n\n")))
    }
}

export!(CssPeek);

#[cfg(test)]
mod tests {
    use super::*;

    fn sel(prefix: char, name: &str) -> Option<Selector> {
        Some(Selector {
            prefix,
            name: name.into(),
        })
    }

    #[test]
    fn finds_the_class_or_id_under_the_cursor() {
        let html = r#"<div class="card big" id="main">x</div>"#;
        assert_eq!(selector_at(html, 0, 13), sel('.', "card"));
        assert_eq!(selector_at(html, 0, 18), sel('.', "big"));
        assert_eq!(selector_at(html, 0, 27), sel('#', "main"));
        assert_eq!(
            selector_at(html, 0, 2),
            None,
            "the tag name isn't a selector"
        );
        assert_eq!(selector_at(html, 0, 36), None, "text after the attributes");
        let jsx = r#"<p className='lead-text'>{name}</p>"#;
        assert_eq!(selector_at(jsx, 0, 16), sel('.', "lead-text"));
        assert_eq!(selector_at(jsx, 0, 27), None, "an expression, not a class");
        let vue = r#"<b :class="{ active: on }">"#;
        assert_eq!(selector_at(vue, 0, 14), sel('.', "active"));
        assert_eq!(
            selector_at(r#"<a href="card">"#, 0, 11),
            None,
            "other attributes"
        );
        assert_eq!(
            selector_at(r#"<i className={'icon'} />"#, 0, 16),
            sel('.', "icon")
        );
    }

    #[test]
    fn finds_rules_but_not_values_comments_or_longer_names() {
        let css = "/* .card { old } */\n.card,\n.panel > .card:hover {\n  color: #card;\n}\n.card-title { x: 1 }\n// .card { scss comment }\n@media (x) {\n  .card { margin: 0 }\n}\n";
        let rules = find_rules(
            css,
            &Selector {
                prefix: '.',
                name: "card".into(),
            },
        );
        let at: Vec<(u32, u32)> = rules.iter().map(|r| (r.line, r.column)).collect();
        assert_eq!(
            at,
            [(1, 0), (8, 2)],
            "one rule per selector list: {rules:?}"
        );
        assert_eq!(
            rules[0].text,
            ".card,\n.panel > .card:hover {\n  color: #card;\n}"
        );
        assert_eq!(rules[1].text, "  .card { margin: 0 }");
        let ids = find_rules(
            "#main { a: b }\nb { color: #main2; }",
            &Selector {
                prefix: '#',
                name: "main".into(),
            },
        );
        assert_eq!(ids.len(), 1);
    }

    #[test]
    fn clips_long_rules() {
        let text = (0..20)
            .map(|i| format!("l{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(clip(&text, 2), "l0\nl1\n  …");
        assert_eq!(clip("a\nb", 5), "a\nb");
    }
}
