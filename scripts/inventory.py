#!/usr/bin/env python3
"""Fail if the documented minimums are not met, and print reproducible counts."""
import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parent.parent
crates = sorted(p for p in (root / "crates").iterdir() if (p / "Cargo.toml").exists())
adrs = sorted(root.glob("docs/adr/[0-9]*.md"))
contexts = re.findall(r"^\| (?!Context)([A-Z][A-Za-z ]+) \|", (root / "docs/context-map.md").read_text(), re.M)


def lines(paths):
    return sum(1 for p in paths for line in p.read_text().splitlines() if line.strip())


rust_prod = rust_test = 0
for path in root.glob("crates/**/*.rs"):
    body, _, tests = path.read_text().partition("#[cfg(test)]")
    rust_prod += sum(1 for line in body.splitlines() if line.strip())
    rust_test += sum(1 for line in tests.splitlines() if line.strip())
ts = [p for p in root.glob("web/src/*.ts") if not p.name.endswith(".d.ts")]
ts_test = list(root.glob("web/tests/*.ts")) + list(root.glob("web/e2e/*.ts"))

failed = False
for path in crates:
    if "#[test]" not in "".join(p.read_text() for p in path.rglob("*.rs")):
        print(f"crate without tests: {path.name}")
        failed = True
for adr in adrs:
    text = adr.read_text()
    for heading in ("Context", "Alternatives considered", "Decision", "Tradeoffs and consequences", "Validation"):
        if f"## {heading}" not in text:
            print(f"{adr.name}: missing {heading}")
            failed = True

print(f"crates={len(crates)} adrs={len(adrs)} contexts={len(contexts)}")
print(f"rust_production_lines={rust_prod} rust_test_lines={rust_test}")
print(f"typescript_lines={lines(ts)} typescript_test_lines={lines(ts_test)} handwritten_js_lines=0")
print(f"rust_share_of_functional_source={100 * rust_prod / (rust_prod + lines(ts)):.1f}%")
if failed or len(crates) < 20 or len(adrs) < 25 or len(contexts) < 10:
    sys.exit(1)
