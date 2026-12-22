#!/usr/bin/env bash
# Build native + wasm libraries, then run every binding suite against the
# shared vectors in tests/vectors/. Assumes cargo, python3, go, node; Java
# uses a system JDK 22+ or the local download in bindings/java/.temurin.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import json
from pathlib import Path
vdir = Path("tests/vectors")
manifest = json.loads(vdir.joinpath("manifest.json").read_text(encoding="utf-8"))
listed = set(manifest["vectors"])
actual = {p.name for p in vdir.iterdir() if p.is_file() and p.name != "manifest.json"}
if listed != actual:
    raise SystemExit(f"manifest drift: missing={sorted(actual - listed)} extra={sorted(listed - actual)}")
if not set(manifest["session"]) <= listed:
    raise SystemExit("manifest session names not in vectors")
PY

cargo build --release -p statementkit-c
cargo build --release -p statementkit-c --target wasm32-unknown-unknown
mkdir -p bindings/node/wasm
cp target/wasm32-unknown-unknown/release/statementkit_c.wasm bindings/node/wasm/statementkit_c.wasm
export STATEMENTKIT_LIB="${STATEMENTKIT_LIB:-$PWD/target/release/libstatementkit_c.so}"

echo '== python (ctypes) =='
python3 bindings/python/test_stream.py

echo '== go (cgo) =='
cmp crates/statementkit-c/include/statementkit.h bindings/go/include/statementkit.h
(cd bindings/go && go test ./...)

echo '== node (raw wasm) =='
(cd bindings/node && node --test test/stream.test.js)

echo '== java (Panama FFM) =='
if command -v javac >/dev/null 2>&1 && \
   [ "$(javac -version 2>&1 | awk '{print $2}' | cut -d. -f1)" -ge 22 ]; then
  JC=javac; JA=java
else
  JC=bindings/java/.temurin/bin/javac; JA=bindings/java/.temurin/bin/java
fi
mkdir -p bindings/java/out
"$JC" -d bindings/java/out \
  bindings/java/src/org/statementkit/*.java \
  bindings/java/test/org/statementkit/*.java
STATEMENTKIT_LIB="$PWD/target/release/libstatementkit_c.so" \
  "$JA" --enable-native-access=ALL-UNNAMED -cp bindings/java/out \
  org.statementkit.StatementKitTest tests/vectors

echo '== all bindings green =='
