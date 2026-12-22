//! `flow-timing` spanning-session per-account blocks.

use statementkit::Session;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("fixture missing")
}

fn report(items: &[Vec<u8>], chunk: usize) -> String {
    let mut s = Session::open(&["flow-timing"]).expect("target exists");
    for bytes in items {
        for part in bytes.chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

fn fragment(report: &str, files: usize) -> &str {
    let prefix = format!("{{\"files\":{files},\"targets\":{{\"flow-timing\":");
    let rest = report.strip_prefix(&prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    &rest[..end]
}

#[test]
fn spanning_session_emits_per_account_blocks_before_notes() {
    let got = report(&[fixture("flex_flow_span.xml")], 5);
    let acc_at = got.find("\"accounts\":[").expect("accounts key");
    let notes_at = got.find(",\"notes\":[").expect("notes key");
    assert!(acc_at < notes_at, "{got}");
    let acc = &got[acc_at..notes_at];
    assert!(!acc.contains("\"notes\""), "{acc}");
    assert_eq!(acc.matches("\"account\":\"AAA000000").count(), 2, "{acc}");
    assert!(
        acc.contains(
            "{\"account\":\"AAA0000001\",\"window\":{\"from\":\"2026-01-01\",\"to\":\"2026-01-31\",\"periods\":1},\"twr\":{\"cumulative_return\":0.02,\"return_annualized\":0.272644},\"mwr_xirr_annualized\":0.272644,\"behavior_gap_annualized\":-0,\"flow_periods\":0,\"events\":[],\"dated_flows\":[]}"
        ),
        "{acc}"
    );
    assert!(
        acc.contains(
            "{\"account\":\"AAA0000002\",\"window\":{\"from\":\"2026-01-01\",\"to\":\"2026-01-31\",\"periods\":1},\"twr\":{\"cumulative_return\":0.055,\"return_annualized\":0.919105},\"mwr_xirr_annualized\":null,\"behavior_gap_annualized\":null,\"flow_periods\":1,\"events\":[{\"period_from\":\"2026-01-01\",\"period_to\":\"2026-01-31\",\"flow_usd\":500,\"flow_over_nav\":0.191571,\"prior_drift\":null,\"next_drift\":null,\"class\":\"no-prior-window\"}],\"dated_flows\":[{\"date\":\"2026-01-10\",\"flow_usd\":500}]}"
        ),
        "{acc}"
    );
    // top-level keeps the (from,to) fold: one period, first non-None flow wins
    let top = &got[..acc_at];
    assert!(
        top.contains("\"window\":{\"from\":\"2026-01-01\",\"to\":\"2026-01-31\",\"periods\":1},\"twr\":{\"cumulative_return\":0.02"),
        "{top}"
    );
    assert!(
        top.contains("\"flow_periods\":0,\"events\":[],\"dated_flows\":[{\"date\":\"2026-01-10\",\"flow_usd\":500}]"),
        "{top}"
    );
}

#[test]
fn single_account_output_stays_byte_identical() {
    let names = ["flow_m1.csv", "flow_m2.csv", "flow_m3.csv", "flow_m4.csv"];
    let items: Vec<Vec<u8>> = names.iter().map(|n| fixture(n)).collect();
    let got = report(&items, 7);
    let frag = fragment(&got, 4);
    assert!(!frag.contains("\"accounts\":"), "{got}");
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/flow_timing.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    assert_eq!(frag, want.trim_end());
}

#[test]
fn spanning_chunk_invariance() {
    let data = fixture("flex_flow_span.xml");
    let whole = report(std::slice::from_ref(&data), usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(
            report(std::slice::from_ref(&data), size),
            whole,
            "chunk {size}"
        );
    }
}
