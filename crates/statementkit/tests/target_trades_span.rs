//! `trades` spanning-session `accounts[]` blocks and per-account FIFO.

use statementkit::Session;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("fixture missing")
}

fn report(items: &[&[u8]], chunk: usize) -> String {
    let mut s = Session::open(&["trades"]).expect("target exists");
    for bytes in items {
        for part in bytes.chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

fn trades_fragment(report: &str) -> &str {
    let prefix = "{\"files\":1,\"targets\":{\"trades\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    &rest[..end]
}

#[test]
fn spanning_session_emits_per_account_blocks_before_notes() {
    let got = report(&[&fixture("flex_trades_span.xml")], 5);
    let acc_at = got.find("\"accounts\":[").expect("accounts key");
    let notes_at = got.find(",\"notes\":[").expect("notes key");
    assert!(acc_at < notes_at, "{got}");
    assert!(
        got.contains("\"accounts\":[{\"account\":\"AAA0000001\",\"blocks\":1,\"fills\":3,\"transfers\":0,\"marker_close_rows\":1,\"closes_matched\":1,\"closes_censored\":1,\"hold_seconds\":{\"p25\":3600,\"p50\":3600,\"p75\":3600,\"p90\":3600,\"same_day_share\":1}"),
        "{got}"
    );
    assert!(
        got.contains("{\"account\":\"AAA0000002\",\"blocks\":1,\"fills\":2,\"transfers\":0,\"marker_close_rows\":0,\"closes_matched\":1,\"closes_censored\":0,\"hold_seconds\":{\"p25\":14400,\"p50\":14400,\"p75\":14400,\"p90\":14400,\"same_day_share\":1}"),
        "{got}"
    );
    // account-first records inside each block
    assert!(
        got.contains("{\"account\":\"AAA0000001\",\"symbol\":\"AAA\",\"quantity\":10"),
        "{got}"
    );
    assert!(
        got.contains("{\"account\":\"AAA0000002\",\"symbol\":\"ZZZ\",\"quantity\":-5"),
        "{got}"
    );
    // top-level counts equal the sum of the account blocks
    assert!(got.contains("\"blocks\":2,\"fills\":5"), "{got}");
    assert!(
        got.contains("\"marker_close_rows\":1,\"closes_matched\":2,\"closes_censored\":1"),
        "{got}"
    );
    assert!(
        got.contains("\"hold_seconds\":{\"p25\":3600,\"p50\":3600,\"p75\":14400,\"p90\":14400,\"same_day_share\":1}"),
        "{got}"
    );
    // symbols and unclassified_fills ride in both top-level and account blocks
    assert!(
        got.contains("\"symbols\":[{\"account\":\"AAA0000001\",\"symbol\":\"AAA\",\"side\":\"long\",\"entry_qty\":10,\"entry_proceeds\":-100,\"exit_qty\":-10,\"exit_proceeds\":110}"),
        "{got}"
    );
    assert!(
        got.contains("\"symbols\":[{\"account\":\"AAA0000001\",\"symbol\":\"AAA\",\"side\":\"long\",\"entry_qty\":10,\"entry_proceeds\":-100,\"exit_qty\":-10,\"exit_proceeds\":110},{\"account\":\"AAA0000001\",\"symbol\":\"BBB\",\"side\":\"long\",\"entry_qty\":0,\"entry_proceeds\":null,\"exit_qty\":-1,\"exit_proceeds\":5}],\"unclassified_fills\":0,\"records\":[{\"account\":\"AAA0000001\""),
        "{got}"
    );
    assert!(
        got.contains("\"symbols\":[{\"account\":\"AAA0000002\",\"symbol\":\"ZZZ\",\"side\":\"long\",\"entry_qty\":5,\"entry_proceeds\":-100,\"exit_qty\":-5,\"exit_proceeds\":105}],\"unclassified_fills\":0,\"records\":[{\"account\":\"AAA0000002\",\"symbol\":\"ZZZ\",\"quantity\":5"),
        "{got}"
    );
}

#[test]
fn single_account_output_stays_byte_identical() {
    let csv = report(&[&fixture("trades_m1.csv")], 7);
    let csv_frag = trades_fragment(&csv);
    assert!(!csv_frag.contains("\"accounts\":"), "{csv}");
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/trades.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    assert_eq!(csv_frag, want.trim_end());

    let xml = report(&[&fixture("flex_trade_codes.xml")], 11);
    let xml_frag = trades_fragment(&xml);
    assert!(!xml_frag.contains("\"accounts\":"), "{xml}");
    assert_eq!(
        xml_frag,
        "{\"blocks\":1,\"fills\":2,\"transfers\":0,\"marker_close_rows\":0,\"closes_matched\":1,\"closes_censored\":0,\"hold_seconds\":{\"p25\":172800,\"p50\":172800,\"p75\":172800,\"p90\":172800,\"same_day_share\":0},\"hours\":[{\"class\":\"other\",\"hour\":9,\"fills\":2}],\"realized_pnl\":{\"close_rows\":0,\"total\":0,\"identity_ok\":0,\"identity_bad\":0,\"open_rows_with_pnl\":0},\"symbols\":[{\"symbol\":\"ZZZ\",\"side\":\"long\",\"entry_qty\":10,\"entry_proceeds\":-100,\"exit_qty\":-10,\"exit_proceeds\":110}],\"unclassified_fills\":0,\"records\":[{\"symbol\":\"ZZZ\",\"quantity\":10,\"proceeds\":-100,\"comm\":-1,\"basis\":null,\"realized\":0,\"code\":\"O\",\"frequency\":\"daily\",\"period_from\":\"2024-01-03\",\"period_to\":\"2024-01-03\",\"stamp\":\"2024-01-03T09:30:00\",\"currency\":\"USD\",\"price\":10,\"role\":\"entry\",\"forex\":false,\"fill_key\":\"AAA0000001|ZZZ|2024-01-03T09:30:00|10|10|O\"},{\"symbol\":\"ZZZ\",\"quantity\":-10,\"proceeds\":110,\"comm\":-1,\"basis\":null,\"realized\":9,\"code\":\"C\",\"frequency\":\"daily\",\"period_from\":\"2024-01-05\",\"period_to\":\"2024-01-05\",\"stamp\":\"2024-01-05T09:30:00\",\"currency\":\"USD\",\"price\":11,\"role\":\"exit\",\"forex\":false,\"fill_key\":\"AAA0000001|ZZZ|2024-01-05T09:30:00|-10|11|C\"}],\"notes\":[\"holds are FIFO-matched approximations; Realized P/L is IB's own per-row number\",\"censored closes keep their Realized P/L; their hold is unknown, not zero\",\"records[] lists every matched-order fill the section printed, one per row, dated by its printed Date/Time — settle dates are not printed by this section; account is prepended only when the session spans\"]}"
    );
}

#[test]
fn spanning_chunk_invariance() {
    let data = fixture("flex_trades_span.xml");
    let whole = report(&[&data], usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(report(&[&data], size), whole, "chunk {size}");
    }
}
