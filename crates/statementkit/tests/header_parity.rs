//! The Go binding keeps a hand-copied C header; both must stay byte-equal.

use std::path::Path;

#[test]
fn go_header_matches_c_header() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let c = std::fs::read(root.join("crates/statementkit-c/include/statementkit.h"))
        .expect("C header missing");
    let go = std::fs::read(root.join("bindings/go/include/statementkit.h"))
        .expect("Go header copy missing");
    assert_eq!(c, go, "Go header drifted from the C header");
}
