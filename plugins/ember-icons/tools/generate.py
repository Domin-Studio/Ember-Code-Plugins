"""Generates the Ember Icons theme: icons/*.svg and the [icon_theme] section
of plugin.toml. Every icon is drawn here (a small stroke font for badge
letters, plus simple glyphs); nothing is copied from other icon sets.

Run from the plugin folder:  python tools/generate.py
"""
import pathlib

HERE = pathlib.Path(__file__).resolve().parent.parent
ICONS = HERE / "icons"

# ----------------------------------------------------------------- stroke font
# Each glyph: polylines in a unit box (x 0..1 left to right, y 0..1 top to bottom).
FONT = {
    "A": [[(0, 1), (0.5, 0), (1, 1)], [(0.2, 0.62), (0.8, 0.62)]],
    "B": [[(0, 0), (0, 1), (0.75, 1), (1, 0.8), (1, 0.62), (0.75, 0.5), (0, 0.5)], [(0, 0), (0.7, 0), (0.92, 0.18), (0.92, 0.32), (0.7, 0.5)]],
    "C": [[(1, 0.12), (0.8, 0), (0.25, 0), (0, 0.22), (0, 0.78), (0.25, 1), (0.8, 1), (1, 0.88)]],
    "D": [[(0, 0), (0, 1), (0.65, 1), (1, 0.75), (1, 0.25), (0.65, 0), (0, 0)]],
    "E": [[(1, 0), (0, 0), (0, 1), (1, 1)], [(0, 0.5), (0.75, 0.5)]],
    "F": [[(1, 0), (0, 0), (0, 1)], [(0, 0.5), (0.75, 0.5)]],
    "G": [[(1, 0.12), (0.8, 0), (0.25, 0), (0, 0.22), (0, 0.78), (0.25, 1), (0.8, 1), (1, 0.8), (1, 0.55), (0.55, 0.55)]],
    "H": [[(0, 0), (0, 1)], [(1, 0), (1, 1)], [(0, 0.5), (1, 0.5)]],
    "I": [[(0.5, 0), (0.5, 1)], [(0.15, 0), (0.85, 0)], [(0.15, 1), (0.85, 1)]],
    "J": [[(1, 0), (1, 0.78), (0.75, 1), (0.25, 1), (0, 0.8)]],
    "K": [[(0, 0), (0, 1)], [(1, 0), (0, 0.6)], [(0.3, 0.42), (1, 1)]],
    "L": [[(0, 0), (0, 1), (1, 1)]],
    "M": [[(0, 1), (0, 0), (0.5, 0.55), (1, 0), (1, 1)]],
    "N": [[(0, 1), (0, 0), (1, 1), (1, 0)]],
    "O": [[(0.25, 0), (0.75, 0), (1, 0.22), (1, 0.78), (0.75, 1), (0.25, 1), (0, 0.78), (0, 0.22), (0.25, 0)]],
    "P": [[(0, 1), (0, 0), (0.75, 0), (1, 0.2), (1, 0.4), (0.75, 0.55), (0, 0.55)]],
    "Q": [[(0.25, 0), (0.75, 0), (1, 0.22), (1, 0.78), (0.75, 1), (0.25, 1), (0, 0.78), (0, 0.22), (0.25, 0)], [(0.6, 0.7), (1, 1.05)]],
    "R": [[(0, 1), (0, 0), (0.75, 0), (1, 0.2), (1, 0.38), (0.75, 0.52), (0, 0.52)], [(0.45, 0.52), (1, 1)]],
    "S": [[(1, 0.12), (0.8, 0), (0.2, 0), (0, 0.15), (0, 0.38), (0.2, 0.5), (0.8, 0.5), (1, 0.62), (1, 0.85), (0.8, 1), (0.2, 1), (0, 0.88)]],
    "T": [[(0, 0), (1, 0)], [(0.5, 0), (0.5, 1)]],
    "U": [[(0, 0), (0, 0.78), (0.25, 1), (0.75, 1), (1, 0.78), (1, 0)]],
    "V": [[(0, 0), (0.5, 1), (1, 0)]],
    "W": [[(0, 0), (0.22, 1), (0.5, 0.45), (0.78, 1), (1, 0)]],
    "X": [[(0, 0), (1, 1)], [(1, 0), (0, 1)]],
    "Y": [[(0, 0), (0.5, 0.5), (1, 0)], [(0.5, 0.5), (0.5, 1)]],
    "Z": [[(0, 0), (1, 0), (0, 1), (1, 1)]],
    "+": [[(0.5, 0.2), (0.5, 0.8)], [(0.15, 0.5), (0.85, 0.5)]],
    "#": [[(0.35, 0), (0.25, 1)], [(0.8, 0), (0.7, 1)], [(0, 0.33), (1, 0.33)], [(0, 0.67), (1, 0.67)]],
}


def poly(points):
    return "M" + " L".join(f"{x:.2f} {y:.2f}" for x, y in points)


def text_paths(label, box_x, box_y, box_w, box_h):
    """Draws `label` centred in the given box; returns path data."""
    n = len(label)
    gap = 1.0 if n <= 2 else 0.8
    w = min(4.0 if n <= 2 else 3.0, (box_w - gap * (n - 1)) / n)
    h = min(6.0, box_h)
    total = n * w + (n - 1) * gap
    x0 = box_x + (box_w - total) / 2
    y0 = box_y + (box_h - h) / 2
    parts = []
    for i, ch in enumerate(label):
        gx = x0 + i * (w + gap)
        for line in FONT[ch]:
            parts.append(poly([(gx + px * w, y0 + py * h) for px, py in line]))
    return " ".join(parts)


def svg(body):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">{body}</svg>\n'


STROKE = 'fill="none" stroke-linecap="round" stroke-linejoin="round"'


def badge(label, color, ink="#FFFFFF"):
    sw = 1.45 if len(label) <= 2 else 1.25
    return svg(
        f'<rect x="1" y="2.5" width="14" height="11" rx="2.6" fill="{color}"/>'
        f'<path d="{text_paths(label, 1.5, 3, 13, 10)}" {STROKE} stroke="{ink}" stroke-width="{sw}"/>'
    )


# A page with a folded corner, then a glyph drawn on it.
PAGE = "M3.5 1.5 H9.5 L12.5 4.5 V14.5 H3.5 Z"


def page(color, glyph, glyph_color="#FFFFFF", width=1.3):
    return svg(
        f'<path d="{PAGE}" fill="{color}"/>'
        f'<path d="M9.5 1.5 V4.5 H12.5" fill="none" stroke="#FFFFFF" stroke-opacity="0.45" stroke-width="0.9" stroke-linejoin="round"/>'
        f'<path d="{glyph}" {STROKE} stroke="{glyph_color}" stroke-width="{width}"/>'
    )


GLYPHS = {
    "braces": "M7 6.5 C6 6.5 6 7.2 6 8 C6 8.8 5.6 9 5.2 9 C5.6 9 6 9.2 6 10 C6 10.8 6 11.5 7 11.5 M9 6.5 C10 6.5 10 7.2 10 8 C10 8.8 10.4 9 10.8 9 C10.4 9 10 9.2 10 10 C10 10.8 10 11.5 9 11.5",
    "angles": "M6.6 6.6 L4.8 9 L6.6 11.4 M9.4 6.6 L11.2 9 L9.4 11.4",
    "lines": "M5.5 7 H10.5 M5.5 9 H10.5 M5.5 11 H9",
    "image": "M5 12 L7.2 9 L8.6 10.6 L9.6 9.6 L11 12 Z M9.8 7.2 h0.01",
    "lock": "M6 9 V7.6 C6 6.3 10 6.3 10 7.6 V9 M5.2 9 H10.8 V12.6 H5.2 Z",
    "gear": "M8 6.2 V7 M8 11 V11.8 M5.2 9 H6 M10 9 H10.8 M6 7 L6.6 7.6 M9.4 10.4 L10 11 M10 7 L9.4 7.6 M6.6 10.4 L6 11 M8 7.6 A1.4 1.4 0 1 0 8 10.4 A1.4 1.4 0 1 0 8 7.6",
    "branch": "M6.2 6.6 V11.4 M6.2 9.6 C6.2 8.4 9.8 9 9.8 7.4 M6.2 6.6 h0.01 M9.8 7 h0.01 M6.2 11.6 h0.01",
    "play": "M6.5 6.8 L10.2 9 L6.5 11.2 Z",
    "box": "M5 7.4 L8 6 L11 7.4 V10.8 L8 12.2 L5 10.8 Z M5 7.4 L8 8.8 L11 7.4 M8 8.8 V12.2",
    "info": "M8 8.4 V11.4 M8 6.6 h0.01",
}

# ----------------------------------------------------------------- folders
FOLDER = "M1.5 4 C1.5 3.2 2 2.8 2.7 2.8 H6.2 L7.6 4.2 H13.3 C14 4.2 14.5 4.7 14.5 5.4 V12.4 C14.5 13.1 14 13.6 13.3 13.6 H2.7 C2 13.6 1.5 13.1 1.5 12.4 Z"
FOLDER_OPEN_BACK = "M1.5 4 C1.5 3.2 2 2.8 2.7 2.8 H6.2 L7.6 4.2 H12.8 C13.4 4.2 13.8 4.6 13.8 5.2 V6.6 H1.5 Z"
FOLDER_OPEN_FRONT = "M1.5 13.6 L3.2 7.2 C3.35 6.8 3.7 6.6 4.1 6.6 H14.6 C15.1 6.6 15.4 7 15.3 7.5 L13.7 13 C13.6 13.4 13.2 13.6 12.8 13.6 Z"

FOLDER_GLYPHS = {
    "code": "M6.4 7.4 L5 9.2 L6.4 11 M9.6 7.4 L11 9.2 L9.6 11",
    "check": "M5.6 9.3 L7.3 11 L10.6 7.6",
    "lines": "M5.6 7.8 H10.4 M5.6 9.4 H10.4 M5.6 11 H8.8",
    "box": "M5.6 8.2 L8 7.2 L10.4 8.2 V10.6 L8 11.6 L5.6 10.6 Z M8 9.2 V11.6 M5.6 8.2 L8 9.2 L10.4 8.2",
    "branch": "M6.6 7.4 V11.2 M6.6 9.8 C6.6 8.8 9.4 9.2 9.4 7.8",
    "image": "M5.6 11 L7.4 8.6 L8.6 9.9 L9.4 9.1 L10.6 11 Z",
    "arrow": "M8 7.2 V10.8 M6.4 9.4 L8 11 L9.6 9.4",
    "gear": "M8 7.4 A1.6 1.6 0 1 0 8 10.6 A1.6 1.6 0 1 0 8 7.4 M8 6.8 V7.4 M8 10.6 V11.2 M6 9 H6.4 M9.6 9 H10",
    "prompt": "M5.8 7.8 L7.4 9.2 L5.8 10.6 M8.2 10.8 H10.4",
    "grid": "M5.8 7.4 H7.6 V9.2 H5.8 Z M8.4 7.4 H10.2 V9.2 H8.4 Z M5.8 10 H7.6 V11.8 H5.8 Z M8.4 10 H10.2 V11.8 H8.4 Z",
    "globe": "M8 7 A2.2 2.2 0 1 0 8 11.4 A2.2 2.2 0 1 0 8 7 M5.8 9.2 H10.2 M8 7 C7 8.2 7 10.2 8 11.4 C9 10.2 9 8.2 8 7",
    "book": "M5.4 7.4 C6.4 7 7.4 7.2 8 7.8 C8.6 7.2 9.6 7 10.6 7.4 V11.2 C9.6 10.8 8.6 11 8 11.6 C7.4 11 6.4 10.8 5.4 11.2 Z M8 7.8 V11.6",
    "star": "M8 6.9 L8.7 8.4 L10.3 8.6 L9.1 9.7 L9.4 11.3 L8 10.5 L6.6 11.3 L6.9 9.7 L5.7 8.6 L7.3 8.4 Z",
}


def folder(color, glyph=None, open_=False):
    if open_:
        body = (f'<path d="{FOLDER_OPEN_BACK}" fill="{color}" opacity="0.7"/>'
                f'<path d="{FOLDER_OPEN_FRONT}" fill="{color}"/>')
    else:
        body = f'<path d="{FOLDER}" fill="{color}"/>'
    if glyph:
        shift = ' transform="translate(0.8 0.4)"' if open_ else ""
        body += f'<path d="{FOLDER_GLYPHS[glyph]}" {STROKE} stroke="#FFFFFF" stroke-width="1.15"{shift}/>'
    return svg(body)


# ----------------------------------------------------------------- the set
# icon name -> svg text
icons = {}
extensions = {}
file_names = {}
folder_names = {}
folder_names_open = {}


def add_badge(name, label, color, exts=(), names=(), ink="#FFFFFF"):
    icons[name] = badge(label, color, ink)
    for e in exts:
        extensions[e] = f"icons/{name}.svg"
    for n in names:
        file_names[n] = f"icons/{name}.svg"


def add_page(name, color, glyph, exts=(), names=(), glyph_color="#FFFFFF"):
    icons[name] = page(color, GLYPHS[glyph], glyph_color)
    for e in exts:
        extensions[e] = f"icons/{name}.svg"
    for n in names:
        file_names[n] = f"icons/{name}.svg"


# Languages
add_badge("javascript", "JS", "#E9C84A", ["js", "mjs", "cjs"], ink="#2B2B2B")
add_badge("javascriptreact", "JSX", "#D9B43A", ["jsx"], ink="#2B2B2B")
add_badge("typescript", "TS", "#3A76C2", ["ts", "mts", "cts"])
add_badge("typescriptreact", "TSX", "#2F63A8", ["tsx"])
add_badge("typescript-def", "DTS", "#5B8BC9", ["d.ts", "d.mts", "d.cts"])
add_badge("python", "PY", "#3A73AC", ["py", "pyw", "pyi", "ipynb"])
add_badge("rust", "RS", "#C0613A", ["rs"])
add_badge("go", "GO", "#2F9FC0", ["go"])
add_badge("c", "C", "#5677B8", ["c"])
add_badge("c-header", "H", "#7D65B8", ["h"])
add_badge("cpp", "C++", "#4F6FB0", ["cpp", "cc", "cxx", "c++"])
add_badge("cpp-header", "H++", "#7257AE", ["hpp", "hh", "hxx"])
add_badge("csharp", "C#", "#6B3FA6", ["cs", "csx"])
add_badge("java", "JV", "#C8682A", ["java", "jar"])
add_badge("kotlin", "KT", "#9B62D6", ["kt", "kts"])
add_badge("swift", "SW", "#E8603A", ["swift"])
add_badge("ruby", "RB", "#B8352E", ["rb", "erb", "gemspec"], names=["gemfile", "rakefile"])
add_badge("php", "PHP", "#6E72A8", ["php"])
add_badge("lua", "LUA", "#34449A", ["lua"])
add_badge("dart", "DT", "#2B9FC8", ["dart"])
add_badge("zig", "ZIG", "#D79B2C", ["zig"], ink="#2B2B2B")
add_badge("sql", "SQL", "#D08A1E", ["sql", "sqlite"])
add_badge("shell", "SH", "#4A9E4E", ["sh", "bash", "zsh", "fish"])
add_badge("powershell", "PS", "#2D68AE", ["ps1", "psm1", "psd1"])
add_badge("batch", "BAT", "#6F6F6F", ["bat", "cmd"])
add_badge("wasm", "WA", "#6656C9", ["wasm", "wat"])
add_badge("graphql", "GQL", "#CC3A92", ["graphql", "gql"])
add_badge("vue", "V", "#3AA876", ["vue"])
add_badge("svelte", "SV", "#E8562E", ["svelte"])
add_badge("astro", "AST", "#D2502E", ["astro"])
# Web and data
add_page("html", "#DE5530", "angles", ["html", "htm", "xhtml"])
add_badge("css", "CSS", "#2C78CC", ["css"])
add_badge("scss", "SC", "#BE5088", ["scss", "sass"])
add_badge("less", "LS", "#2B4C80", ["less"])
add_page("json", "#C49A22", "braces", ["json", "jsonc", "json5", "webmanifest"])
add_badge("yaml", "YML", "#B03A4C", ["yaml", "yml"])
add_badge("toml", "TML", "#985A39", ["toml"])
add_page("xml", "#E08A35", "angles", ["xml", "xsd", "xsl", "plist"])
add_badge("svg", "SVG", "#E89B34", ["svg"], ink="#2B2B2B")
add_badge("markdown", "MD", "#3F87A0", ["md", "markdown", "mdx"])
add_badge("csv", "CSV", "#3A9258", ["csv", "tsv"])
add_badge("pdf", "PDF", "#CC3737", ["pdf"])
add_page("text", "#8A8A8A", "lines", ["txt", "log", "out"])
add_page("image", "#8B5CC0", "image", ["png", "jpg", "jpeg", "gif", "webp", "ico", "bmp", "tif", "tiff", "avif"])
add_page("archive", "#8B6C46", "box", ["zip", "tar", "gz", "tgz", "7z", "rar", "xz", "bz2"])
add_page("lockfile", "#7D7D7D", "lock", ["lock"], names=["package-lock.json", "yarn.lock", "pnpm-lock.yaml", "cargo.lock", "poetry.lock", "gemfile.lock", "composer.lock", "bun.lockb"])
add_page("config", "#6E7F8E", "gear", ["ini", "cfg", "conf", "properties", "editorconfig"], names=[".editorconfig", ".npmrc", ".nvmrc"])
add_badge("env", "ENV", "#CFA12A", ["env"], names=[".env", ".env.local", ".env.example", ".env.development", ".env.production"], ink="#2B2B2B")
add_page("git", "#DD5A40", "branch", [], names=[".gitignore", ".gitattributes", ".gitmodules", ".gitkeep", ".mailmap"])
add_page("executable", "#4C9A62", "play", ["exe", "msi", "app", "dll", "so", "dylib"])
# Well-known files
add_badge("package", "PKG", "#C23B33", names=["package.json"])
add_badge("cargo", "CRG", "#B5603A", names=["cargo.toml"])
add_badge("tsconfig", "TSC", "#2F63A8", names=["tsconfig.json", "jsconfig.json"])
add_badge("eslint", "ESL", "#5442B8", names=["eslint.config.js", "eslint.config.mjs", "eslint.config.cjs", ".eslintrc", ".eslintrc.json", ".eslintrc.js", ".eslintignore"])
add_badge("prettier", "PRT", "#3D9EA4", names=[".prettierrc", ".prettierrc.json", ".prettierrc.js", ".prettierignore", "prettier.config.js"])
add_badge("docker", "DK", "#2A88D0", ["dockerfile"], names=["dockerfile", "docker-compose.yml", "docker-compose.yaml", "compose.yaml", ".dockerignore"])
add_badge("make", "MK", "#7A6A3A", ["mk"], names=["makefile", "cmakelists.txt"])
add_page("readme", "#3F87A0", "info", [], names=["readme.md", "readme", "readme.txt"])
add_badge("license", "LIC", "#A08A2A", ["license"], names=["license", "license.md", "license.txt", "license-mit", "license-apache", "copying"], ink="#2B2B2B")
add_badge("ember", "EMB", "#E8622C", names=["launch.toml", "tasks.toml"])

icons["file"] = page("#8A8A8A", "")

# Folders
FOLDER_COLOR = "#D9A441"
icons["folder"] = folder(FOLDER_COLOR)
icons["folder-open"] = folder(FOLDER_COLOR, open_=True)
SPECIAL = {
    "code": ("#4E8FD6", ["src", "source", "lib", "app", "pkg", "crates", "packages"]),
    "check": ("#4BA36A", ["test", "tests", "__tests__", "spec", "specs", "e2e"]),
    "lines": ("#3F87A0", ["docs", "doc", "documentation"]),
    "box": ("#8C8C8C", ["node_modules", "vendor", "third_party", ".venv", "venv"]),
    "branch": ("#DD5A40", [".git", ".github", ".gitlab"]),
    "image": ("#8B5CC0", ["assets", "images", "img", "icons", "media", "static"]),
    "arrow": ("#7C7C7C", ["dist", "build", "out", "target", "bin", "release"]),
    "gear": ("#6E7F8E", ["config", "configs", ".config", "settings", ".vscode", ".idea", ".ember"]),
    "prompt": ("#4A9E4E", ["scripts", "script", "tools", "bin-scripts"]),
    "grid": ("#2F9FC0", ["components", "widgets", "views", "pages", "ui"]),
    "globe": ("#3A9258", ["public", "www", "web", "site"]),
    "book": ("#A07A3A", ["examples", "example", "samples", "tutorial"]),
    "star": ("#E8622C", ["plugins", "extensions", "addons"]),
}
for glyph, (color, names) in SPECIAL.items():
    icons[f"folder-{glyph}"] = folder(color, glyph)
    icons[f"folder-{glyph}-open"] = folder(color, glyph, open_=True)
    for n in names:
        folder_names[n] = f"icons/folder-{glyph}.svg"
        folder_names_open[n] = f"icons/folder-{glyph}-open.svg"


# ----------------------------------------------------------------- output
def toml_table(name, mapping):
    lines = [f"[icon_theme.{name}]"]
    for k in sorted(mapping):
        lines.append(f'"{k}" = "{mapping[k]}"')
    return "\n".join(lines)


ICONS.mkdir(exist_ok=True)
for old in ICONS.glob("*.svg"):
    old.unlink()
for name, text in icons.items():
    (ICONS / f"{name}.svg").write_text(text, encoding="utf-8", newline="\n")

theme = "\n\n".join([
    '[icon_theme]\nname = "Ember Icons"\nfile = "icons/file.svg"\nfolder = "icons/folder.svg"\nfolder_open = "icons/folder-open.svg"',
    toml_table("extensions", extensions),
    toml_table("file_names", file_names),
    toml_table("folder_names", folder_names),
    toml_table("folder_names_open", folder_names_open),
])
manifest = HERE / "plugin.toml"
head = manifest.read_text(encoding="utf-8").split("# --- generated by tools/generate.py ---")[0].rstrip()
manifest.write_text(f"{head}\n\n# --- generated by tools/generate.py ---\n{theme}\n", encoding="utf-8", newline="\n")

# A preview page for checking the set by eye.
cells = "".join(f'<figure><img src="icons/{n}.svg" width="48"><figcaption>{n}</figcaption></figure>' for n in sorted(icons))
(HERE / "preview.html").write_text(
    "<!doctype html><meta charset=utf-8><title>Ember Icons</title><style>body{font:12px sans-serif;display:flex;flex-wrap:wrap;gap:12px;background:#1e1e1e;color:#ccc}figure{margin:0;width:96px;text-align:center}</style>"
    + cells, encoding="utf-8")
print(f"{len(icons)} icons, {len(extensions)} extensions, {len(file_names)} file names, {len(folder_names)} folder names")
