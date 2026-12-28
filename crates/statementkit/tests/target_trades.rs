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
    // forex carries no Realized P/L: only the non-forex closes count
    assert!(
        report.contains("\"close_rows\":6,\"total\":-1185"),
        "{report}"
    );
    assert!(
        report.contains("\"identity_ok\":6,\"identity_bad\":0"),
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
    assert!(twice.contains("\"fills\":16"), "{twice}");
    assert!(
        twice.contains("duplicate fills dropped (overlapping files): 16"),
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
            .replace("\"duplicate fills dropped (overlapping files): 16\",", "",),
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
        report.contains("{\"symbol\":\"SPY\",\"quantity\":100,\"proceeds\":-10000,\"comm\":-10,\"basis\":10000,\"realized\":0,\"code\":\"O\",\"frequency\":\"daily\",\"period_from\":\"2026-09-02\",\"period_to\":\"2026-09-02\",\"stamp\":\"2026-09-02T10:00:00\",\"role\":\"entry\",\"forex\":false,\"fill_key\":\"AAA0000001|SPY|2026-09-02T10:00:00|100|-10000|O\"}"),
        "{report}"
    );
    // one record per deduped printed fill
    assert_eq!(
        report.matches("\"frequency\":\"daily\"").count(),
        16,
        "{report}"
    );
    // option-shaped CSV symbols derive underlying; stock/futures/forex omit it
    assert_eq!(report.matches("\"underlying\":").count(), 2, "{report}");
    assert_eq!(
        report.matches("\"underlying\":\"SPY\",\"role\":\"").count(),
        2,
        "{report}"
    );
}

#[test]
fn derived_underlying_only_on_option_symbols() {
    let csv =
        b"Trades,Header,Symbol,Date/Time,Quantity,Proceeds,Comm/Fee,Basis,Realized P/L,Code\n\
                Trades,Data,ABCW 18SEP26 650 C,\"2026-10-01, 10:00:00\",1,-100,0,100,0,O\n\
                Trades,Data,XYZ 18SEP26 650 P,\"2026-10-01, 10:01:00\",1,-100,0,100,0,O\n\
                Trades,Data,ESZ6,\"2026-10-01, 10:02:00\",1,-5000,0,5000,0,O\n\
                Trades,Data,FDAX 20260320 M,\"2026-10-01, 10:03:00\",1,-5000,0,5000,0,O\n\
                Trades,Data,ABC,\"2026-10-01, 10:04:00\",1,-50,0,50,0,O\n\
                Trades,Data,AAA A,\"2026-10-01, 10:05:00\",1,-50,0,50,0,O\n\
                Trades,Data,EUR.USD,\"2026-10-01, 10:06:00\",1,-50,0,50,0,O\n";
    let report = report_csvs(&[csv], 7);
    assert!(
        report.contains("\"symbol\":\"ABCW 18SEP26 650 C\",\"quantity\":1,\"proceeds\":-100,\"comm\":0,\"basis\":100,\"realized\":0,\"code\":\"O\",\"frequency\":\"daily\",\"period_from\":\"2026-10-01\",\"period_to\":\"2026-10-01\",\"stamp\":\"2026-10-01T10:00:00\",\"underlying\":\"ABC\",\"role\":\"entry\""),
        "{report}"
    );
    assert!(
        report.contains("\"symbol\":\"XYZ 18SEP26 650 P\",\"quantity\":1,\"proceeds\":-100,\"comm\":0,\"basis\":100,\"realized\":0,\"code\":\"O\",\"frequency\":\"daily\",\"period_from\":\"2026-10-01\",\"period_to\":\"2026-10-01\",\"stamp\":\"2026-10-01T10:01:00\",\"underlying\":\"XYZ\",\"role\":\"entry\""),
        "{report}"
    );
    assert_eq!(report.matches("\"underlying\":").count(), 2, "{report}");
}

#[test]
fn flex_fill_record() {
    let report = report_csvs(&[&fixture("flex_full.xml")], 13);
    // Flex derives the code token from its projected signals; `cost`
    // projects as `Basis` through the Trades alias.
    assert!(
        report.contains("{\"symbol\":\"AAA\",\"quantity\":1,\"proceeds\":1,\"comm\":1,\"basis\":1,\"realized\":1,\"code\":\"AAA\",\"frequency\":\"daily\",\"period_from\":\"2024-01-03\",\"period_to\":\"2024-01-03\",\"stamp\":\"2024-01-03T09:30:00\",\"asset_category\":\"AAA\",\"currency\":\"USD\",\"exchange\":\"AAA\",\"order_type\":\"AAA\",\"multiplier\":1,\"price\":1,\"close_price\":1,\"trade_id\":\"AAA\",\"exec_id\":\"AAA\",\"order_id\":\"AAA\",\"model\":\"AAA\",\"underlying\":\"AAA\",\"fx_rate_to_base\":0.05,\"role\":\"unclassified\",\"forex\":false,\"fill_key\":\"AAA0000001|AAA\"}"),
        "{report}"
    );
}

#[test]
fn flex_fx_rate_record_and_omission() {
    let report = report_csvs(&[&fixture("flex_trade_fx.xml")], 7);
    assert!(
        report.contains("{\"symbol\":\"ACME\",\"quantity\":10,\"proceeds\":-100,\"comm\":-1,\"basis\":100,\"realized\":0,\"code\":\"O\",\"frequency\":\"daily\",\"period_from\":\"2026-01-05\",\"period_to\":\"2026-01-05\",\"stamp\":\"2026-01-05T09:30:00\",\"asset_category\":\"Stocks\",\"currency\":\"USD\",\"price\":10,\"fx_rate_to_base\":1.25,\"role\":\"entry\",\"forex\":false,\"contract\":\"STK|ACME\",\"fill_key\":\"AAA0000001|ACME|2026-01-05T09:30:00|10|10|O\"}"),
        "{report}"
    );
    assert_eq!(
        report.matches("\"fx_rate_to_base\":").count(),
        1,
        "{report}"
    );
    let foo_tail = report
        .split("\"symbol\":\"FOO\",\"quantity\":5")
        .nth(1)
        .expect("FOO record");
    let foo_rec = &foo_tail[..foo_tail.find('}').expect("FOO record close")];
    assert!(!foo_rec.contains("\"fx_rate_to_base\""), "{foo_rec}");
    assert!(foo_rec.contains("\"contract\":\"STK|FOO\""), "{foo_rec}");
}

#[test]
fn contract_key_consolidates_across_formats_and_omits_unparsed() {
    let xml = fixture("flex_trade_contract.xml");
    let csv = b"Trades,Header,Asset Category,Symbol,Date/Time,Quantity,T. Price,Proceeds,Comm/Fee,Basis,Realized P/L,Code\n\
        Trades,Data,STK,FOO,\"2026-01-06, 09:30:00\",5,10,-50,-1,50,0,O\n\
        Trades,Data,Equity and Index Options,SPY 18SEP26 650 C,\"2026-01-06, 10:00:00\",1,2.5,-250,-1,250,0,O\n\
        Trades,Data,Options On Futures,SPY 18SEP26 650 C,\"2026-01-06, 10:30:00\",1,2.5,-250,-1,250,0,O\n\
        Trades,Data,Futures,ESZ6,\"2026-01-06, 11:00:00\",1,100,-100,-1,100,0,O\n\
        Trades,Data,Futures,ESZ26,\"2026-01-06, 11:30:00\",1,100,-100,-1,100,0,O\n\
        Trades,Data,Futures,ES DEC 26,\"2026-01-06, 12:00:00\",1,100,-100,-1,100,0,O\n\
        Trades,Data,Futures,FDAX 20260320 M,\"2026-01-06, 12:30:00\",1,100,-100,-1,100,0,O\n\
        Trades,Data,Forex,EUR.USD,\"2026-01-06, 13:00:00\",1000,1.1,-1100,-1,1100,0,O\n\
        Trades,Data,STK,AAA A,\"2026-01-06, 14:00:00\",1,10,-10,-1,10,0,O\n\
        Trades,Data,Equity and Index Options,ACME,\"2026-01-06, 14:30:00\",1,2,-200,-1,200,0,O\n";
    let report = report_csvs(&[&xml, csv.as_slice()], 11);
    for (key, count) in [
        ("STK|FOO", 2),
        ("OPT|SPY|20260918|650|C", 2),
        ("FOP|SPY|20260918|650|C", 1),
        ("FUT|ES|202612", 4),
        ("FUT|FDAX|20260320", 2),
        ("FX|EUR.USD", 2),
        ("STK|AAA A", 1),
    ] {
        assert_eq!(
            report.matches(&format!("\"contract\":\"{key}\"")).count(),
            count,
            "{key}: {report}"
        );
    }
    assert_eq!(report.matches("\"contract\":").count(), 14, "{report}");
    let records = report.split("\"records\":[").nth(1).expect("records block");
    for tail in records.split("\"symbol\":\"ACME\"").skip(1) {
        let head = &tail[..tail.find("\"fill_key\"").expect("fill key")];
        assert!(!head.contains("\"contract\""), "{head}");
    }
    let plain =
        b"Trades,Header,Symbol,Date/Time,Quantity,Proceeds,Comm/Fee,Basis,Realized P/L,Code\n\
        Trades,Data,ABC,\"2026-01-07, 10:00:00\",10,-100,-1,100,0,O\n";
    let no_category = report_csvs(&[plain], 7);
    assert!(!no_category.contains("\"contract\":"), "{no_category}");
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
    assert!(
        report.contains("\"symbols\":[{\"symbol\":\"ZZZ\",\"side\":\"long\",\"entry_qty\":10,\"entry_proceeds\":-100,\"exit_qty\":-10,\"exit_proceeds\":110}],\"unclassified_fills\":4"),
        "{report}"
    );
    assert!(
        report.contains("fills not classified for symbols[] (no open/close token): 4"),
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
    assert!(
        report.contains("\"symbols\":[],\"unclassified_fills\":2"),
        "{report}"
    );
}

#[test]
fn symbol_rows_split_entry_exit_and_skip_transfers_markers() {
    let report = report_csvs(&[&fixture("trades_m1.csv")], 13);
    assert!(
        report.contains("{\"symbol\":\"SPY\",\"side\":\"long\",\"entry_qty\":150,\"entry_proceeds\":-15000,\"exit_qty\":-200,\"exit_proceeds\":20350}"),
        "{report}"
    );
    assert!(
        report.contains("{\"symbol\":\"AAPL\",\"side\":\"long\",\"entry_qty\":10,\"entry_proceeds\":-1000,\"exit_qty\":0,\"exit_proceeds\":null}"),
        "{report}"
    );
    assert!(
        report.contains("{\"symbol\":\"SPY 18SEP26 650 C\",\"side\":\"long\",\"entry_qty\":10,\"entry_proceeds\":-2000,\"exit_qty\":-10,\"exit_proceeds\":0}"),
        "{report}"
    );
    assert!(
        report.contains("{\"symbol\":\"ZZZ\",\"side\":\"short\",\"entry_qty\":-25,\"entry_proceeds\":2500,\"exit_qty\":25,\"exit_proceeds\":-2475}"),
        "{report}"
    );
    assert!(
        report.contains("\"symbols\":[{\"symbol\":\"AAPL\""),
        "{report}"
    );
    assert!(!report.contains("\"symbol\":\"MSFT\",\"side\""), "{report}");
    assert!(!report.contains("\"symbol\":\"XYZ\",\"side\""), "{report}");
    assert!(report.contains("\"unclassified_fills\":2"), "{report}");
    assert!(
        report.contains("fills not classified for symbols[] (no open/close token): 2"),
        "{report}"
    );
}

#[test]
fn proceeds_sum_only_printed_values_and_zero_quantity_adds_no_bucket() {
    let csv =
        b"Trades,Header,Symbol,Date/Time,Quantity,Proceeds,Comm/Fee,Basis,Realized P/L,Code\n\
                Trades,Data,ABC,\"2026-10-01, 10:00:00\",10,-100.1,0,100.1,0,O\n\
                Trades,Data,ABC,\"2026-10-01, 11:00:00\",5,-0.2,0,50,0,O\n\
                Trades,Data,ABC,\"2026-10-01, 11:30:00\",1,,0,10,0,O\n\
                Trades,Data,DEF,\"2026-10-01, 12:00:00\",-4,,0,0,0,C\n\
                Trades,Data,GHI,\"2026-10-01, 13:00:00\",0,-7,0,7,0,O\n";
    let report = report_csvs(&[csv], 9);
    assert!(
        report.contains("{\"symbol\":\"ABC\",\"side\":\"long\",\"entry_qty\":16,\"entry_proceeds\":-100.3,\"exit_qty\":0,\"exit_proceeds\":null}"),
        "{report}"
    );
    assert!(
        report.contains("{\"symbol\":\"DEF\",\"side\":\"long\",\"entry_qty\":0,\"entry_proceeds\":null,\"exit_qty\":-4,\"exit_proceeds\":null}"),
        "{report}"
    );
    assert!(!report.contains("\"symbol\":\"GHI\",\"side\""), "{report}");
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
    assert!(
        report.contains("\"symbols\":[{\"account\":\"AAA0000002\",\"symbol\":\"XYZ\",\"side\":\"long\",\"entry_qty\":10,\"entry_proceeds\":-1000,\"exit_qty\":0,\"exit_proceeds\":null},{\"account\":\"BBB0000003\",\"symbol\":\"XYZ\",\"side\":\"long\",\"entry_qty\":0,\"entry_proceeds\":null,\"exit_qty\":-10,\"exit_proceeds\":1100}]"),
        "{report}"
    );
    assert!(
        report.contains("\"symbols\":[{\"account\":\"AAA0000002\",\"symbol\":\"XYZ\",\"side\":\"long\",\"entry_qty\":10,\"entry_proceeds\":-1000,\"exit_qty\":0,\"exit_proceeds\":null}],\"unclassified_fills\":0,\"records\":[{\"account\":\"AAA0000002\""),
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
fn fill_attrs_match_vector() {
    let csv = fixture("trades_attrs_m1.csv");
    let xml = fixture("flex_trade_attrs.xml");
    let report = report_csvs(&[csv.as_slice(), xml.as_slice()], 11);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/trades_flex_attrs.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"trades\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    assert_eq!(&rest[..end], want.trim_end());
}

#[test]
fn fill_attrs_project_and_omit_absent_cells() {
    let csv = fixture("trades_attrs_m1.csv");
    let xml = fixture("flex_trade_attrs.xml");
    let report = report_csvs(&[csv.as_slice(), xml.as_slice()], 7);

    // CSV row: folded class, T./C. price aliases, no Flex-only keys.
    assert!(report.contains("\"asset_category\":\"Stocks\""), "{report}");
    assert!(report.contains("\"currency\":\"USD\""), "{report}");
    assert!(report.contains("\"price\":25.5"), "{report}");
    assert!(report.contains("\"close_price\":26"), "{report}");
    assert!(
        report.contains("\"fill_key\":\"AAA0000001|ABC|2026-01-07T10:00:00|10|25.5|O\""),
        "{report}"
    );
    let csv_tail = report
        .split("\"symbol\":\"ABC\",\"quantity\":10")
        .nth(1)
        .expect("CSV record");
    let csv_rec = &csv_tail[..csv_tail.find('}').expect("CSV record close")];
    assert!(csv_rec.contains("\"role\":\"entry\""), "{csv_rec}");
    assert!(csv_rec.contains("\"contract\":\"STK|ABC\""), "{csv_rec}");
    for absent in [
        "\"exchange\"",
        "\"order_type\"",
        "\"multiplier\"",
        "\"trade_id\"",
        "\"exec_id\"",
        "\"order_id\"",
        "\"model\"",
        "\"underlying\"",
        "\"fx_rate_to_base\"",
    ] {
        assert!(
            !csv_rec.contains(absent),
            "CSV record has {absent}: {csv_rec}"
        );
    }

    // Flex row: full attributes, exec id first in fill_key.
    for field in [
        "\"asset_category\":\"Options\"",
        "\"currency\":\"USD\"",
        "\"exchange\":\"SMART\"",
        "\"order_type\":\"LMT\"",
        "\"multiplier\":100",
        "\"price\":2.5",
        "\"close_price\":3.1",
        "\"trade_id\":\"TRD-1\"",
        "\"exec_id\":\"EXE-1\"",
        "\"order_id\":\"ORD-1\"",
        "\"model\":\"MODEL1\"",
        "\"underlying\":\"ACME\"",
        "\"role\":\"entry\"",
        "\"fill_key\":\"AAA0000001|EXE-1\"",
    ] {
        assert!(report.contains(field), "missing {field}: {report}");
    }
    // Second row has trade id only; third has no ids, composite key with
    // omitted optional fields.
    assert!(
        report.contains("\"fill_key\":\"AAA0000001|TRD-2\""),
        "{report}"
    );
    let foo_tail = report
        .split("\"symbol\":\"FOO\",\"quantity\":5")
        .nth(1)
        .expect("FOO record");
    let foo_rec = &foo_tail[..foo_tail.find('}').expect("FOO record close")];
    assert!(foo_rec.contains("\"fill_key\":\"AAA0000001|FOO|2026-01-05T11:00:00|5|10|O\""));
    assert!(foo_rec.contains("\"price\":10"));
    assert!(foo_rec.contains("\"contract\":\"STK|FOO\""), "{foo_rec}");
    for absent in [
        "\"exchange\"",
        "\"order_type\"",
        "\"multiplier\"",
        "\"close_price\"",
        "\"trade_id\"",
        "\"exec_id\"",
        "\"order_id\"",
        "\"model\"",
        "\"underlying\"",
        "\"fx_rate_to_base\"",
    ] {
        assert!(
            !foo_rec.contains(absent),
            "FOO record has {absent}: {foo_rec}"
        );
    }
}

#[test]
fn fill_rules_cover_roles_forex_and_content_keys() {
    let data = fixture("trades_m1.csv");
    let report = report_csvs(&[&data], 7);
    for role in ["entry", "exit", "marker", "transfer", "unclassified"] {
        assert!(
            report.contains(&format!("\"role\":\"{role}\"")),
            "{role}: {report}"
        );
    }
    assert_eq!(report.matches("\"forex\":true").count(), 2, "{report}");
    assert_eq!(report.matches("\"forex\":false").count(), 14, "{report}");
    let keys: Vec<&str> = report
        .split("\"fill_key\":\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap_or(""))
        .collect();
    assert_eq!(keys.len(), 16, "{report}");
    let unique: std::collections::BTreeSet<&str> = keys.iter().copied().collect();
    assert_eq!(unique.len(), 16, "fill_key not unique: {keys:?}");
    let again = report_csvs(&[&data], 13);
    assert_eq!(report, again, "fill_key stable across runs");
}

#[test]
fn empty_session_emits_empty_symbols_and_zero_unclassified() {
    let s = Session::open(&["trades"]).expect("target exists");
    let report = s.report_text();
    assert!(
        report.contains("\"symbols\":[],\"unclassified_fills\":0"),
        "{report}"
    );
}

#[test]
fn chunk_invariance() {
    let one = fixture("trades_m1.csv");
    let whole = report_csvs(&[&one], usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(report_csvs(&[&one], size), whole, "chunk {size}");
    }
}
