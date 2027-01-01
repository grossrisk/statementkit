# Quick start

**statementkit** parses brokerage statement content into actionable
knowledge and numbers. It is a library for upper applications: you feed
it statement bytes, it returns a structured report. Supported inputs are
**Interactive Brokers Activity Statement CSV**, **Flex XML**, and
**Portfolio Analyst CSV** (performance and risk reports);
the parsing entry point is the same for any of them: the session detects
each file's format from its first bytes. No network I/O, no
credentials, no telemetry; checkable in a network namespace. Every
fixture and example is synthetic; the library has never seen a real
statement and ships none.

Architecture in brief: one pure Rust core (`crates/statementkit`) does
all parsing and derivation. A stable C ABI (`crates/statementkit-c`)
sits on top, and every language binding is a thin shell over that
boundary. A binding never re-implements logic; all bindings run the
same shared vectors, so any behavioral difference between two of them
is a bug (see [Test vectors](vectors.md)). Usage is uniform too: open a
streaming session over a selection of named extractors (targets), feed
it files, take one compact JSON report carrying one fragment per
selected target plus a `meta` block describing what was fed: per unit
its format (`ibkr-stmt-csv`, `ibkr-flex-xml`, or `ibkr-portfolio-csv`),
accounts and period,
and per file its byte and row counters. See [Architecture](architecture.md) and
[Extractor overview](extractors.md).

A first session in ten seconds (Python; every language has the same
shape):

```python
from statementkit import Session

with Session(["income", "trades"]) as s:        # statement CSV or Flex XML
    s.feed(open("statement.csv", "rb").read())
    s.end_file()
    print(s.report())     # {"files":1,"targets":{"income":{...},"trades":{...}},...}

with Session(["holdings", "return-series"]) as s:   # Portfolio Analyst CSV
    s.feed(open("analysis.csv", "rb").read())
    s.end_file()
    print(s.report())     # positions + monthly returns; meta stamps the format
```

The [Extractor overview](extractors.md#quick-index) quick index maps each
target to the statement families it reads; every target page lists its
fragment fields with provenance flags. The same fact printed by more than
one report lands at the same output field path; [Field consolidation](consolidation.md)
maps those paths to their sources in each report.

## Install

### Python

```sh
pip install statementkit
```

Zero-dependency ctypes shim. Wheels bundle the native library for
Linux (x86_64, aarch64), macOS (arm64, x86_64) and Windows (win_amd64).

### Go

cgo over the static library. The header ships in the module; the
library does not: build it, then point the linker at it:

```sh
cargo build --release -p statementkit-c   # -> libstatementkit_c.a
CGO_ENABLED=1 CGO_LDFLAGS=-L/path/to/statementkit/target/release \
  go get github.com/veratist/statementkit/bindings/go
```

### Node / TypeScript

```sh
npm install @veratist/statementkit
```

Raw WASM: zero npm dependencies, zero native toolchain. TypeScript
types ship in the package.

### Rust

```sh
cargo add statementkit
```

The crate is pure: no I/O, no FFI types, no network. Full API
reference: [docs.rs/statementkit](https://docs.rs/statementkit).

### C

Build the library and link it against the hand-maintained header:

```sh
cargo build --release -p statementkit-c
# -I crates/statementkit-c/include target/release/libstatementkit_c.a
# -lm -ldl -lpthread
```

### Java

JDK 22+, Panama FFM: no JNI, no codegen. The jar embeds the natives
for linux-x86_64, linux-aarch64 and windows-x86_64:

```xml
<dependency>
  <groupId>io.github.veratist</groupId>
  <artifactId>statementkit</artifactId>
  <version>0.8.1</version>
</dependency>
```
