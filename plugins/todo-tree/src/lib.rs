//! Todo Tree for Ember Code.
//!
//! Finds TODO, FIXME and similar tags in comments across the open folder (or
//! the current file) and lists them; choosing one opens the file there. The
//! status bar counts the tags in the active file.

wit_bindgen::generate!({
    world: "extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::plugin::{Command, Guest};

struct TodoTree;

const DEFAULT_TAGS: &str = "TODO,FIXME,HACK,XXX,BUG";
const DEFAULT_FILES: &str = "**/*";
/// Files read per search (find-files returns at most 2000).
const MAX_FILES: u32 = 2000;
/// Larger files are skipped (generated or minified code).
const MAX_FILE_BYTES: usize = 1_000_000;

/// Text that starts a comment in common languages.
const COMMENT_MARKERS: &[&str] = &["//", "#", "/*", "*", "<!--", "--", ";", "%", "REM ", "rem "];

/// One tag found: 0-based line, character column of the tag, and the text from the tag on.
#[derive(Debug, PartialEq)]
struct Hit {
    line: u32,
    column: u32,
    text: String,
}

/// The tags to look for, from a comma-separated setting.
fn tags(setting: Option<String>) -> Vec<String> {
    let raw = setting
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_TAGS.into());
    raw.split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

/// Tags inside comments: the tag must come after a comment marker on its
/// line (only spaces or other comment characters between them), stand as a
/// whole word, and be followed by `:`, `(`, a space or the end of the line.
fn scan(text: &str, tags: &[String]) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (line_no, line) in text.lines().enumerate() {
        if line.len() > 2000 {
            continue; // minified
        }
        let chars: Vec<char> = line.chars().collect();
        // Every place a comment may start on this line, in order.
        let mut starts: Vec<usize> = COMMENT_MARKERS
            .iter()
            .flat_map(|m| line.match_indices(m).map(move |(byte, _)| (byte, m.len())))
            .map(|(byte, len)| line[..byte + len].chars().count())
            .collect();
        starts.sort_unstable();
        starts.dedup();
        'found: for start in starts {
            let mut i = start;
            // Skip spaces and repeated comment characters ("// ", "## ", " * ").
            while i < chars.len() && (chars[i].is_whitespace() || "/#*-;!%".contains(chars[i])) {
                i += 1;
            }
            let rest: String = chars[i..].iter().collect();
            for tag in tags {
                if !rest.starts_with(tag.as_str()) {
                    continue;
                }
                let ends_ok = match rest[tag.len()..].chars().next() {
                    None => true,
                    Some(c) => c == ':' || c == '(' || c == '!' || c.is_whitespace(),
                };
                if ends_ok {
                    let text = rest
                        .trim_end()
                        .trim_end_matches("*/")
                        .trim_end_matches("-->")
                        .trim()
                        .to_string();
                    hits.push(Hit {
                        line: line_no as u32,
                        column: i as u32,
                        text,
                    });
                    break 'found;
                }
            }
        }
    }
    hits
}

fn search(paths: Vec<String>, tags: &[String]) -> Vec<integrations::Found> {
    let mut found = Vec::new();
    for path in paths {
        let Ok(text) = host::read_file(&path) else {
            continue;
        };
        if text.len() > MAX_FILE_BYTES {
            continue;
        }
        for hit in scan(&text, tags) {
            found.push(integrations::Found {
                path: path.clone(),
                line: hit.line,
                column: hit.column,
                text: hit.text,
            });
        }
    }
    found
}

fn config_tags() -> Vec<String> {
    tags(integrations::get_config("tags"))
}

impl Guest for TodoTree {
    fn activate() -> Vec<Command> {
        vec![
            Command {
                id: "folder".into(),
                title: "Todo Tree: List Tags in Folder".into(),
            },
            Command {
                id: "file".into(),
                title: "Todo Tree: List Tags in Current File".into(),
            },
        ]
    }

    fn run_command(id: String) -> Result<(), String> {
        let tags = config_tags();
        match id.as_str() {
            "folder" => {
                let pattern = integrations::get_config("files")
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(DEFAULT_FILES.into());
                let paths = integrations::find_files(&pattern, MAX_FILES);
                let found = search(paths, &tags);
                integrations::show_locations(
                    &format!("Tags ({}) — {}", found.len(), tags.join(", ")),
                    &found,
                );
                Ok(())
            }
            "file" => {
                let path = host::active_file().ok_or("Open a file first.")?;
                let found = search(vec![path], &tags);
                integrations::show_locations(
                    &format!("Tags in this file ({})", found.len()),
                    &found,
                );
                Ok(())
            }
            other => Err(format!("unknown command {other}")),
        }
    }

    fn active_file_changed(path: Option<String>) {
        let count = path
            .and_then(|p| host::read_file(&p).ok())
            .filter(|t| t.len() <= MAX_FILE_BYTES)
            .map(|t| scan(&t, &config_tags()).len())
            .unwrap_or(0);
        host::set_status(&if count == 0 {
            String::new()
        } else {
            format!("☑ {count} TODO")
        });
    }
}

export!(TodoTree);

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> Vec<String> {
        tags(None)
    }

    #[test]
    fn finds_tags_in_comments_of_many_languages() {
        let text = "fn main() {\n    // TODO: tidy this\n    let todo = 1; // FIXME(ana) overflow\n}\n\
                    # HACK keep for py2\n/* XXX: remove */\n<!-- BUG: wrong link -->\n  * TODO list item in a block comment\n-- TODO sql\n";
        let hits = scan(text, &t());
        let lines: Vec<(u32, u32, &str)> = hits
            .iter()
            .map(|h| (h.line, h.column, h.text.as_str()))
            .collect();
        assert_eq!(
            lines,
            [
                (1, 7, "TODO: tidy this"),
                (2, 21, "FIXME(ana) overflow"),
                (4, 2, "HACK keep for py2"),
                (5, 3, "XXX: remove"),
                (6, 5, "BUG: wrong link"),
                (7, 4, "TODO list item in a block comment"),
                (8, 3, "TODO sql"),
            ]
        );
    }

    #[test]
    fn ignores_tags_outside_comments_and_inside_words() {
        let text = "let TODO = 1;\nprint(\"TODO\")\n// TODOS are fine\n// see FIXME later\n// TODOlist\n// todo: lower case\n";
        assert!(scan(text, &t()).is_empty(), "{:?}", scan(text, &t()));
    }

    #[test]
    fn tags_come_from_the_setting() {
        assert_eq!(tags(Some(" NOTE, REVIEW ,".into())), ["NOTE", "REVIEW"]);
        assert_eq!(tags(Some("  ".into())), t());
        let hits = scan(
            "// NOTE: keep\n// TODO: not this one\n",
            &tags(Some("NOTE".into())),
        );
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].text, "NOTE: keep");
    }

    #[test]
    fn columns_count_characters() {
        let hits = scan("/* żółw */ // TODO: ünïcode\n", &t());
        assert_eq!(hits[0].column, 14);
    }
}
