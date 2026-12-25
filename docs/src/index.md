# Welcome to statementkit

**statementkit** parses brokerage statement content into actionable
knowledge and numbers. A library for upper applications: a pure Rust
core, a stable C ABI, and thin bindings for other languages on top.

All parsing and derivation logic lives in the Rust core and nowhere else.
A binding that re-implements logic, or behaves differently from another
binding, is a bug; every binding runs the same shared test vectors.

**One field path across reports.** A fact printed by an Activity Statement
CSV, a Portfolio Analyst CSV or a Flex XML export lands at the same
output field path whichever report carried it: input section and field
names are projected onto one canonical vocabulary, and output names never
change with the feed. The upper application reads one ground truth
instead of looking the same piece of information up in several
report-specific shapes. See [Field consolidation](consolidation.md) for
the paths and their source fields.

- Supported inputs: **Interactive Brokers Activity Statement CSV** exports,
  **Flex XML** exports, and **Portfolio Analyst CSV files**
  (performance and risk reports). The parsing entry point is the same for
  all three (one streaming session, one `feed`), and each file's format is
  detected from its first bytes (`meta.files[*].format`).
- Published: crates.io (Rust), PyPI (Python), npm (Node, raw WASM),
  Maven Central (Java, natives embedded in the jar), and a
  remotely-fetchable Go module (cgo; `go get
  github.com/grossrisk/statementkit/bindings/go`).
- No network I/O, no credentials, no telemetry; checkable in a network
  namespace.
- Every fixture and example is synthetic. The library has never seen a
  real statement and ships none.

## Layout

```text
crates/statementkit      core: pure functions, no I/O, no FFI types
crates/statementkit-c    C ABI: status codes, out-params, panic-proofed
  include/statementkit.h hand-kept header; discriminants contractual
bindings/python          ctypes shim over the C ABI
bindings/node            raw-WASM npm package, TypeScript types included
bindings/java            Panama FFM, JDK 22+, no JNI
bindings/go              cgo over the static lib
tests/vectors/           shared ground-truth vectors every binding runs
tests/fixtures/          synthetic mock statement CSVs and Flex XML
```

- [Quick start](quickstart.md) installs the library in every language
  and points at your first session.
- Start with [Architecture](architecture.md) to see where logic lives.
- [Extractor overview](extractors.md) covers the 43 pluggable targets: what each
  one is for, which report and sections it reads, the fields it makes
  available, and an example output.
- [Field consolidation](consolidation.md) maps each consolidated output
  field to the source field each report prints, with the routing path
  drawn out.
- [API references](references.md) links the per-ecosystem reference
  docs; this site covers concepts and guides, not signatures.
