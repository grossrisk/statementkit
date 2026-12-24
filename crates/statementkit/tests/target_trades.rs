//! `trades` target tests.

use statementkit::Session;

fn report_csvs(items: &[&[u8]], chunk: usize) -> String {
    let mut s = Session::open(&["trades"]).expect("target exists");
    for bytes in items {
        for part in bytes.chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("fixture missing")
}

#[test]
fn fifo_holds_percentiles_and_censoring() {
    let report = report_csvs(&[&fixture("trades_m1.csv")], 7);
    assert!(report.contains("\"blocks\":4"), "{report}");
    assert!(report.contains("\"transfers\":1"), "{report}");
    assert!(report.contains("\"marker_close_rows\":1"), "{report}");
    assert!(report.contains("\"closes_matched\":4"), "{report}");
    assert!(report.contains("\"closes_censored\":1"), "{report}");
    // holds: EUR 30m, SPY 4h, ES 15h05, expiry 11d6h40
    assert!(
        report.contains(
            "\"p25\":1800,\"p50\":14400,\"p75\":54300,\"p90\":974400,\"same_day_share\":0.5"
        ),
        "{report}"
    );
    assert!(report.contains("left-censored closes: 1 of 5"), "{report}");
}

#[test]
fn block_variants_keep_forex_and_futures_amounts() {
    let report = report_csvs(&[&fixture("trades_m1.csv")], 5);
    // ES close matched from the Notional Value block; EUR close from the
    // Comm in USD block: both must be in the matched count
    assert!(report.contains("\"closes_matched\":4"), "{report}");
    // forex carries no Realized P/L: only the four realized closes count
    assert!(
        report.contains("\"close_rows\":4,\"total\":-1185"),
        "{report}"
    );
    assert!(
        report.contains("\"identity_ok\":4,\"identity_bad\":0"),
        "{report}"
    );
}

#[test]
fn open_row_pnl_artifact_counted_and_excluded() {
    let report = report_csvs(&[&fixture("trades_m1.csv")], 9);
    assert!(report.contains("\"open_rows_with_pnl\":1"), "{report}");
    assert!(
        report.contains("artifact: 1 (total 12, excluded)"),
        "{report}"
    );
    // total -1185 = 275+40+500-2000, the +12 artifact is not in it
    assert!(report.contains("\"total\":-1185"), "{report}");
}

#[test]
fn expiry_marker_kept_in_holds_excluded_from_hours() {
    let report = report_csvs(&[&fixture("trades_m1.csv")], 4096);
    assert!(report.contains("\"marker_close_rows\":1"), "{report}");
    // no hour-16 bucket at all: the 16:20 expiry print is excluded
    assert!(!report.contains("\"hour\":16"), "{report}");
}

#[test]
fn duplicates_across_overlapping_files_drop_to_one_leg() {
    let one = fixture("trades_m1.csv");
    let twice = report_csvs(&[&one, &one], 13);
    assert!(twice.contains("\"fills\":12"), "{twice}");
    assert!(
        twice.contains("duplicate fills dropped (overlapping files): 12"),
        "{twice}"
    );
    let once = report_csvs(&[&one], 13);
    let frag = |s: &str| {
        let a = s.find("\"targets\":").expect("targets");
        let b = s.find(",\"meta\":").expect("meta block");
        s[a..b + 1].to_string()
    };
    assert_eq!(
        frag(&twice)
            .replace("\"blocks\":8", "\"blocks\":4",)
            .replace("\"duplicate fills dropped (overlapping files): 12\",", "",),
        frag(&once)
    );
}

#[test]
fn fifo_lots_span_across_files() {
    let open =
        b"Trades,Header,Symbol,Date/Time,Quantity,Proceeds,Comm/Fee,Basis,Realized P/L,Code\n\
                 Trades,Data,XYZ,\"2026-10-30, 10:00:00\",10,-1000,-1,1000,0,O\n";
    let close =
        b"Trades,Header,Symbol,Date/Time,Quantity,Proceeds,Comm/Fee,Basis,Realized P/L,Code\n\
                  Trades,Data,XYZ,\"2026-11-02, 10:00:00\",-10,1100,-1,-1000,99,C\n";
    let report = report_csvs(&[open, close], 6);
    // hold = 3 days exactly
    assert!(report.contains("\"p25\":259200"), "{report}");
    assert!(report.contains("\"total\":99"), "{report}");
    assert!(report.contains("\"identity_ok\":1"), "{report}");
}

#[test]
fn dated_fill_records() {
    let report = report_csvs(&[&fixture("trades_m1.csv")], 7);
    // the first match-order fill, dated by its printed Date/Time
    assert!(
        report.contains("{\"symbol\":\"SPY\",\"quantity\":100,\"proceeds\":-10000,\"comm\":-10,\"basis\":10000,\"realized\":0,\"code\":\"O\",\"frequency\":\"daily\",\"period_from\":\"2026-09-02\",\"period_to\":\"2026-09-02\"}"),
        "{report}"
    );
    // one record per deduped printed fill
    assert_eq!(
        report.matches("\"frequency\":\"daily\"").count(),
        12,
        "{report}"
    );
}

#[test]
fn flex_fill_record() {
    let report = report_csvs(&[&fixture("flex_full.xml")], 13);
    // Flex derives the code token from its projected signals; `cost`
    // projects as `Basis` through the Trades alias.
    assert!(
        report.contains("{\"symbol\":\"AAA\",\"quantity\":1,\"proceeds\":1,\"comm\":1,\"basis\":1,\"realized\":1,\"code\":\"AAA\",\"frequency\":\"daily\",\"period_from\":\"2024-01-03\",\"period_to\":\"2024-01-03\"}"),
        "{report}"
    );
}

#[test]
fn flex_basis_alias_fires_close_identity() {
    let report = report_csvs(&[&fixture("flex_trade_basis.xml")], 9);
    assert!(
        report.contains("\"realized_pnl\":{\"close_rows\":1,\"total\":61,\"identity_ok\":1,\"identity_bad\":0,\"open_rows_with_pnl\":0}"),
        "{report}"
    );
    assert!(
        report.contains("{\"symbol\":\"AAA\",\"quantity\":-1,\"proceeds\":100,\"comm\":1,\"basis\":-40,\"realized\":61,\"code\":\"C\""),
        "{report}"
    );
}

#[test]
fn flex_open_close_indicators_derive_code_and_match_fifo() {
    let report = report_csvs(&[&fixture("flex_trade_codes.xml")], 11);
    assert!(report.contains("\"code\":\"O\""), "{report}");
    assert!(report.contains("\"code\":\"C\""), "{report}");
    assert!(report.contains("\"closes_matched\":1"), "{report}");
    assert!(report.contains("\"basis\":null"), "{report}");
}

#[test]
fn flex_trade_code_provenance_keeps_type_values_unclassified() {
    let report = report_csvs(&[&fixture("flex_trade_types.xml")], 13);
    // Indicator O/C classify and match FIFO; Transaction Type fallback never does.
    assert!(report.contains("\"closes_matched\":1"), "{report}");
    assert!(report.contains("\"closes_censored\":0"), "{report}");
    assert!(report.contains("\"marker_close_rows\":0"), "{report}");
    assert!(report.contains("\"transfers\":0"), "{report}");
    assert!(
        report.contains("\"realized_pnl\":{\"close_rows\":0,\"total\":0,\"identity_ok\":0,\"identity_bad\":0,\"open_rows_with_pnl\":0}"),
        "{report}"
    );
    assert!(
        report.contains("\"hours\":[{\"class\":\"other\",\"hour\":9,\"fills\":2},{\"class\":\"other\",\"hour\":10,\"fills\":1},{\"class\":\"other\",\"hour\":11,\"fills\":1},{\"class\":\"other\",\"hour\":12,\"fills\":1},{\"class\":\"other\",\"hour\":13,\"fills\":1}]"),
        "{report}"
    );
    assert!(report.contains("\"code\":\"O\""), "{report}");
    assert!(report.contains("\"code\":\"C\""), "{report}");
    assert!(report.contains("\"code\":\"ExchTrade\""), "{report}");
    assert!(report.contains("\"code\":\"Cancel\""), "{report}");
    assert!(report.contains("\"code\":\"C;O\""), "{report}");
    assert_eq!(
        report.matches("\"frequency\":\"daily\"").count(),
        6,
        "{report}"
    );
}

#[test]
fn flex_placeholder_indicator_is_not_a_close_token() {
    let report = report_csvs(&[&fixture("flex_full.xml")], 13);
    assert!(
        report.contains("\"realized_pnl\":{\"close_rows\":0,\"total\":0,\"identity_ok\":0,\"identity_bad\":0,\"open_rows_with_pnl\":1}"),
        "{report}"
    );
}

#[test]
fn spanning_files_stamp_records_first() {
    let header = "Statement,Header,Account ID,Currency,Period,When Generated\nStatement,Data,Account ID,{A}\nStatement,Data,Currency,USD\nStatement,Data,Period,\"October 1, 2026 - October 31, 2026\"\nStatement,Data,When Generated,\"November 1, 2026, 04:02:11 EST\"\nTrades,Header,Symbol,Date/Time,Quantity,Proceeds,Comm/Fee,Basis,Realized P/L,Code\n";
    let f1 = header.replace("{A}", "AAA0000002").clone()
        + "Trades,Data,XYZ,\"2026-10-05, 10:00:00\",10,-1000,-1,1000,0,O\n";
    let f2 = header.replace("{A}", "BBB0000003").clone()
        + "Trades,Data,XYZ,\"2026-10-06, 10:00:00\",-10,1100,-1,-1000,99,C\n";
    let report = report_csvs(&[f1.as_bytes(), f2.as_bytes()], 5);
    // session spans two accounts: account is the first key of every record
    assert!(
        report.contains("{\"account\":\"AAA0000002\",\"symbol\":\"XYZ\",\"quantity\":10"),
        "{report}"
    );
    assert!(
        report.contains("{\"account\":\"BBB0000003\",\"symbol\":\"XYZ\",\"quantity\":-10"),
        "{report}"
    );
}

#[test]
fn fixtures_match_vector() {
    let report = report_csvs(&[&fixture("trades_m1.csv")], 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/trades.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":1,\"targets\":{\"trades\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    assert_eq!(&rest[..end], want.trim_end());
}

#[test]
fn chunk_invariance() {
    let one = fixture("trades_m1.csv");
    let whole = report_csvs(&[&one], usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(report_csvs(&[&one], size), whole, "chunk {size}");
    }
}
