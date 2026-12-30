#!/usr/bin/env python3
"""Fail closed while any release gate is unmet. Deployment depends on this."""
import pathlib
import sys
import tomllib

root = pathlib.Path(__file__).resolve().parent.parent
gates = tomllib.loads((root / "qualification.toml").read_text())["gates"]
unmet = [
    f"{name}: {gate.get('note') or 'missing evidence'}"
    for name, gate in gates.items()
    if gate.get("met") is not True or not gate.get("evidence") or not (root / gate["evidence"]).is_file()
]
for line in unmet:
    print(f"UNMET {line}")
sys.exit(1 if unmet else 0)
