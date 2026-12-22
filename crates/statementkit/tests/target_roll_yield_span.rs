//! `roll-yield` Flex readers and spanning-session per-account blocks.

use statementkit::Session;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("fixture missing")
}

fn report(items: &[Vec<u8>], chunk: usize) -> String {
    let mut s = Session::open(&["roll-yield"]).expect("target exists");
    for bytes in items {
        for part in bytes.chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

#[test]
fn spanning_flex_session_emits_per_account_blocks() {
    let got = report(std::slice::from_ref(&fixture("flex_roll_span.xml")), 9);
    let acc_at = got.find("\"accounts\":[").expect("accounts key");
    let notes_at = got.find(",\"notes\":[").expect("notes key");
    let total_at = got.find("\"total_roll_cost\":-14000").expect("top total");
    assert!(total_at < acc_at, "{got}");
    assert!(acc_at < notes_at, "{got}");
    let acc = &got[acc_at..notes_at];
    assert!(!acc.contains("\"notes\""), "{acc}");
    assert_eq!(acc.matches("\"account\":\"AAA000000").count(), 2, "{acc}");
    assert!(
        acc.contains(
            "{\"account\":\"AAA0000001\",\"rolls\":[{\"flat_date\":\"2026-06-10\",\"closing_fill\":\"CLU6\",\"next_contract\":\"CLV6\",\"close_price\":70,\"open_price\":69,\"quantity\":2,\"multiplier\":1000,\"roll_cost\":2000,\"gap_ratio\":-0.014286,\"gap_annualized\":-0.171429,\"cost_over_nav\":0.01}],\"unmatched_closes\":0,\"total_roll_cost\":2000}"
        ),
        "{acc}"
    );
    assert!(
        acc.contains(
            "{\"account\":\"AAA0000002\",\"rolls\":[{\"flat_date\":\"2026-06-10\",\"closing_fill\":\"CLU6\",\"next_contract\":\"CLV6\",\"close_price\":80,\"open_price\":82,\"quantity\":4,\"multiplier\":2000,\"roll_cost\":-16000,\"gap_ratio\":0.025,\"gap_annualized\":0.3,\"cost_over_nav\":-0.04}],\"unmatched_closes\":0,\"total_roll_cost\":-16000}"
        ),
        "{acc}"
    );
}

#[test]
fn single_account_output_stays_byte_identical() {
    let got = report(&[fixture("roll_m1.csv")], 7);
    let prefix = "{\"files\":1,\"targets\":{\"roll-yield\":";
    let rest = got.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    let frag = &rest[..end];
    assert!(!frag.contains("\"accounts\":"), "{got}");
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/roll_yield.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    assert_eq!(frag, want.trim_end());
}

#[test]
fn spanning_chunk_invariance() {
    let data = fixture("flex_roll_span.xml");
    let whole = report(std::slice::from_ref(&data), usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(
            report(std::slice::from_ref(&data), size),
            whole,
            "chunk {size}"
        );
    }
}
