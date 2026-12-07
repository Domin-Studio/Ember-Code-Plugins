"""Validates the registry index and every plugin manifest against the schemas.

CI tooling only — nothing here ships with Ember Code.
"""
import json
import pathlib
import sys
import tomllib

from jsonschema import Draft202012Validator

ROOT = pathlib.Path(__file__).resolve().parents[2]
errors: list[str] = []


def validator(name: str) -> Draft202012Validator:
    schema = json.loads((ROOT / "schemas" / name).read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema)


def check(v: Draft202012Validator, data: object, label: str) -> None:
    for e in sorted(v.iter_errors(data), key=lambda e: list(e.path)):
        where = "/".join(str(p) for p in e.path) or "(root)"
        errors.append(f"{label}: {where}: {e.message}")


manifest_v = validator("plugin-manifest.schema.json")
index_v = validator("registry-index.schema.json")

index = json.loads((ROOT / "registry" / "index.json").read_text(encoding="utf-8"))
check(index_v, index, "registry/index.json")
ids = [p["id"] for p in index.get("plugins", [])]
if len(ids) != len(set(ids)):
    errors.append("registry/index.json: duplicate plugin ids")

manifests = sorted((ROOT / "plugins").glob("*/plugin.toml"))
for path in manifests:
    label = str(path.relative_to(ROOT))
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as e:
        errors.append(f"{label}: invalid TOML: {e}")
        continue
    check(manifest_v, data, label)
    # Every program a plugin runs must be covered by a process:<command> permission.
    perms = set(data.get("permissions", []))
    for kind in ("language_servers", "formatters"):
        for item in data.get(kind, []):
            cmd = item.get("command")
            if isinstance(cmd, str) and f"process:{cmd}" not in perms:
                errors.append(f"{label}: {kind} '{item.get('name')}' runs {cmd} without the permission process:{cmd}")
    # Icon theme files must exist in the plugin folder.
    theme = data.get("icon_theme") or {}
    used = [theme.get(k) for k in ("file", "folder", "folder_open")]
    for k in ("extensions", "file_names", "folder_names", "folder_names_open"):
        used += list((theme.get(k) or {}).values())
    for f in {u for u in used if isinstance(u, str)}:
        if not (path.parent / f).is_file():
            errors.append(f"{label}: icon_theme file {f} is missing")
    # Snippet files must exist and be valid JSON snippet objects.
    for spec in data.get("snippets", []):
        f = spec.get("path")
        if not isinstance(f, str):
            continue
        file = path.parent / f
        if not file.is_file():
            errors.append(f"{label}: snippet file {f} is missing")
            continue
        try:
            snippets = json.loads(file.read_text(encoding="utf-8"))
        except json.JSONDecodeError as e:
            errors.append(f"{label}: {f} is not valid JSON: {e}")
            continue
        if not isinstance(snippets, dict) or not snippets:
            errors.append(f"{label}: {f} must be a non-empty object of snippets")
            continue
        for name, snip in snippets.items():
            if not isinstance(snip, dict) or "prefix" not in snip or "body" not in snip:
                errors.append(f"{label}: {f}: snippet '{name}' needs a prefix and a body")
    expected = path.parent.name
    if isinstance(data.get("id"), str) and data["id"].split(".", 1)[-1] != expected:
        errors.append(f"{label}: id '{data['id']}' must end with the folder name '{expected}'")

for e in errors:
    print(f"::error::{e}")
print(f"Checked registry index and {len(manifests)} manifest(s): {len(errors)} error(s).")
sys.exit(1 if errors else 0)
