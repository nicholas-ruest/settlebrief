#!/usr/bin/env bash
# The one fixed validation command. Every stage must pass; nothing is skipped.
set -euo pipefail
cd "$(dirname "$0")/.."
step() { printf '\n== %s\n' "$*"; }

step "inventory";   python3 -I scripts/inventory.py
step "svg";         for f in docs/explainers/*.svg; do python3 -I -c "import sys,xml.dom.minidom as m; m.parse(sys.argv[1])" "$f"; grep -q "<animate" "$f"; done
step "format";      cargo fmt --all -- --check
step "clippy";      cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
step "rust tests";  cargo test --workspace --all-features --locked
step "release";     cargo build --workspace --release --locked
step "docs";        RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
step "unsafe scan"
for lib in crates/*/src/lib.rs; do grep -q '#!\[forbid(unsafe_code)\]' "$lib" || { echo "missing forbid(unsafe_code): $lib"; exit 1; }; done
step "rustsec";     cargo audit
step "held-out";    cargo run --release --locked -p sb-bench --bin holdout
step "contract drift"
cargo run -q --locked -p sb-app --example contract | diff - web/tests/sample-view.json
step "wasm + frontend"
( cd web
  npm ci
  npm run wasm
  npm run typecheck
  npm run lint
  npm test
  npm run build
  npm audit --omit=dev
  grep -q '3\.5\.2' dist/assets/editor-*.js
  ! grep -q '3\.4\.17' dist/assets/editor-*.js
  npm run e2e )
step "release qualification"; python3 -I scripts/qualify.py
step "passed"
