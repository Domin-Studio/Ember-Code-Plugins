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
    expected = path.parent.name
    if isinstance(data.get("id"), str) and data["id"].split(".", 1)[-1] != expected:
        errors.append(f"{label}: id '{data['id']}' must end with the folder name '{expected}'")

for e in errors:
    print(f"::error::{e}")
print(f"Checked registry index and {len(manifests)} manifest(s): {len(errors)} error(s).")
sys.exit(1 if errors else 0)
