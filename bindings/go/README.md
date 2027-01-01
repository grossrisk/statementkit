# Go binding — implemented (cgo)

`statementkit.go` links the static library through cgo. In the repository,
a plain `go test ./...` works right after building the library for the
host:

```sh
cargo build --release -p statementkit-c   # -> target/release/libstatementkit_c.a
cd bindings/go && go test ./...
```

The `#cgo LDFLAGS` lines are per GOOS and each selects
`libstatementkit_c.a`, never the cdylib:

- linux: GNU ld selects the archive with `-Wl,-Bstatic -lstatementkit_c
  -Wl,-Bdynamic`.
- darwin: ld64 has no `-Bstatic`, so the archive is named directly
  (`${SRCDIR}/../../target/release/libstatementkit_c.a`).
- windows: `-Wl,-Bstatic` on mingw-w64 ld; the arm64
  (`aarch64-pc-windows-gnullvm`) build adds `-lunwind` from
  `link_windows_arm64.go`.

Per-OS build:

| host | build |
|---|---|
| Linux | `cargo build --release -p statementkit-c` |
| macOS | `cargo build --release -p statementkit-c` |
| Windows amd64 | mingw-w64 gcc on PATH; `rustup target add x86_64-pc-windows-gnu`; `cargo build --release --target x86_64-pc-windows-gnu -p statementkit-c` |
| Windows arm64 | llvm-mingw (`aarch64-w64-mingw32-clang`) on PATH; `rustup target add aarch64-pc-windows-gnullvm`; `cargo build --release --target aarch64-pc-windows-gnullvm -p statementkit-c` |

The Windows targets write to `target/<target>/release/`, so from the
repository set `CGO_LDFLAGS=-L<repo>/target/<target>/release` and
`CGO_ENABLED=1` (with the matching `CC`).

```go
statementkit.Version() // "0.8.1"
```

Streaming session over named targets:

```go
data, err := os.ReadFile("statement.csv") // the library opens no files
if err != nil { panic(err) }
s, err := statementkit.NewSession([]string{"income", "trades"})
if err != nil { panic(err) } // unknown target: error carries the ABI message
defer s.Close()
s.Feed(data)
s.EndFile()
text, err := s.Report() // compact JSON; decode with json.Number for exact text
```

Sentinels: `ErrEmpty`, `ErrInvalid`, `ErrPanic`, `ErrNullInput`
(unreachable — the Go shells never pass NULL).

Test: `go test ./...` (shared vectors from `tests/vectors/`).

Distribution: `go get github.com/veratist/statementkit/bindings/go`
fetches the module (header included). The static library is not in the
module zip: build it for the host and export
`CGO_LDFLAGS=-L<dir containing libstatementkit_c.a>` with `CGO_ENABLED=1`
when building your app. On Linux and Windows that is all the module
needs; the directive's `${SRCDIR}/../../target/release` path does not
exist in the module zip and linkers ignore the `-L`. On macOS the darwin
directive names the archive by path, so add a `replace` to a repository
checkout whose `target/release` holds the built archive:

```
replace github.com/veratist/statementkit/bindings/go => ../statementkit/bindings/go
```
