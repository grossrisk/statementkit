//! `nav-series` target tests.

use statementkit::Session;

fn report_csv(csvs: &[&[u8]]) -> String {
    let mut s = Session::open(&["nav-series"]).expect("target exists");
    for bytes in csvs {
        for chunk in bytes.chunks(7) {
            s.feed(chunk);
        }
        s.end_file();
    }
    s.report_text()
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("fixture missing")
}

fn fragment(report: &str) -> &str {
    let prefix = "{\"files\":2,\"targets\":{\"nav-series\":";
    let Some(rest) = report.strip_prefix(prefix) else {
        panic!("unexpected report shape: {report}")
    };
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    &rest[..end]
}

#[test]
fn fixtures_match_vector() {
    let report = report_csv(&[&fixture("daily_sample.csv"), &fixture("monthly_sample.csv")]);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/nav_series.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    assert_eq!(fragment(&report), want.trim_end());
}

#[test]
fn fixture_report_is_chunk_invariant() {
    let (d, m) = (fixture("daily_sample.csv"), fixture("monthly_sample.csv"));
    let mut slow = Session::open(&["nav-series"]).unwrap();
    for bytes in [&d, &m] {
        for b in bytes.iter() {
            slow.feed(std::slice::from_ref(b));
        }
        slow.end_file();
    }
    assert_eq!(slow.report_text(), report_csv(&[&d, &m]));
}

#[test]
fn single_day_record_exact_text() {
    let csv = b"Statement,Data,Period,\"May 5, 2026\"\n\
                Change in Combined NAV,Header,Field,Value\n\
                Change in NAV,Data,Starting Value,100\n\
                Change in NAV,Data,Ending Value,115\n\
                Change in NAV,Data,Mark-to-Market,20\n\
                Change in NAV,Data,Deposits & Withdrawals,-5\n";
    let report = report_csv(&[csv]);
    let want = "{\"files\":1,\"targets\":{\"nav-series\":{\"records\":[{\
        \"period\":\"May 5, 2026\",\"period_from\":\"2026-05-05\",\"period_to\":\"2026-05-05\",\
        \"frequency\":\"daily\",\"opening_nav\":100,\"closing_nav\":115,\"period_pnl\":20,\
        \"components\":{\"Mark-to-Market\":20,\"Interest\":null,\"Dividends\":null,\
        \"Commissions\":null,\"Withholding Tax\":null,\"Change in Interest Accruals\":null,\
        \"Change in Dividend Accruals\":null,\"Other FX Translations\":null,\
        \"Position Transfers\":null,\"Deposits & Withdrawals\":-5},\
        \"identity_exact\":true}],\
        \"notes\":[]}},\
        \"meta\":{\"files\":[{\"index\":0,\"format\":\"ibkr-stmt-csv\",\"accounts\":[],\"from\":\"2026-05-05\",\"to\":\"2026-05-05\",\"period\":null,\"when_generated\":null}],\"accounts\":[],\"sources\":[{\"index\":0,\"format\":\"ibkr-stmt-csv\",\"bytes\":234,\"units\":1,\"sections\":1,\"rows\":4,\"bad_rows\":0}]}}";
    assert_eq!(report, want);
}

#[test]
fn broken_identity_is_reported() {
    let csv = b"Statement,Data,Period,\"May 5, 2026\"\n\
                Change in Combined NAV,Header,Field,Value\n\
                Change in NAV,Data,Starting Value,100\n\
                Change in NAV,Data,Ending Value,115\n\
                Change in NAV,Data,Mark-to-Market,20\n";
    let report = report_csv(&[csv]);
    assert!(report.contains("\"identity_exact\":false"));
    assert!(report.contains("failing the End-Start = sum(keys) identity: 1"));
}

#[test]
fn unparsable_value_is_counted_and_null() {
    let csv = b"Statement,Data,Period,\"May 5, 2026\"\n\
                Change in Combined NAV,Header,Field,Value\n\
                Change in NAV,Data,Starting Value,100\n\
                Change in NAV,Data,Ending Value,115\n\
                Change in NAV,Data,Mark-to-Market,NaN\n\
                Change in NAV,Data,Deposits & Withdrawals,5\n";
    let report = report_csv(&[csv]);
    assert!(report.contains("\"Mark-to-Market\":null"));
    assert!(report.contains("EAV values that failed to parse: 1"));
    // NaN counted as 0: 100 + 0 - 5 == 95 != 115.
    assert!(report.contains("\"identity_exact\":false"));
}

#[test]
fn two_blocks_in_one_file_make_two_records() {
    let block = "Change in Combined NAV,Header,Field,Value\n\
                 Change in NAV,Data,Starting Value,1\n\
                 Change in NAV,Data,Ending Value,2\n\
                 Change in NAV,Data,Mark-to-Market,1\n";
    let csv = format!("Statement,Data,Period,\"May 5, 2026\"\n{block}{block}");
    let report = report_csv(&[csv.as_bytes()]);
    assert_eq!(report.match_indices("\"frequency\":\"daily\"").count(), 2);
}

#[test]
fn missing_period_gives_unknown_frequency() {
    let csv = b"Change in Combined NAV,Header,Field,Value\n\
                Change in NAV,Data,Starting Value,1\n\
                Change in NAV,Data,Ending Value,1\n";
    let report = report_csv(&[csv]);
    assert!(report.contains("\"frequency\":\"unknown\""));
    assert!(report.contains("unparsable statement Period: 1"));
}

#[test]
fn unknown_target_names_are_rejected_with_the_list() {
    match Session::open(&["nope"]) {
        Ok(_) => panic!("must not open"),
        Err(e) => {
            let msg = e.to_string();
            assert!(msg.contains("nope"), "{msg}");
            assert!(msg.contains("nav-series"), "{msg}");
        }
    }
}

#[test]
fn pa_allocation_rows_become_points_with_chain_identity() {
    let report = report_csv(&[&fixture("pa_daily_m1.csv")]);
    // single-line pin: a \-continued literal breaks silently
    let first = "{\"records\":[{\"period_from\":\"2026-01-19\",\"period_to\":\"2026-01-19\",\"frequency\":\"daily\",\"closing_nav\":1000200,\"flows_net\":0,\"implied_pnl\":200,\"identity_exact\":true}";
    assert!(report.contains(first), "{report}");
    // The fixture chain is built flow-at-CLOSE (pa_daily.rs pins that
    // arithmetic), so under the open convention (D2) the deposit day is
    // a genuinely broken chain point: no key, false, counted note.
    assert!(
        report.contains(
            "\"closing_nav\":1057203.360392,\"flows_net\":50000,\"identity_exact\":false}"
        ),
        "{report}"
    );
    // redemption day: printed zero closes the open-convention chain
    // against the flow, and the corrected diff is exactly 0.
    assert!(
        report.contains(
            "\"closing_nav\":0,\"flows_net\":-1054031.750310824,\"implied_pnl\":0,\"identity_exact\":true}],\"notes\""
        ),
        "{report}"
    );
    // deduped across the two allocation sections: six days, six points
    assert_eq!(
        report.match_indices("\"closing_nav\"").count(),
        6,
        "{report}"
    );
    // five evaluable points carry implied P&L; the deposit day breaks
    // the open chain, is suppressed, and counts a note
    assert_eq!(
        report.match_indices("\"implied_pnl\":").count(),
        5,
        "{report}"
    );
    assert!(
        report.contains("\"NAV chain residuals against printed returns: 1\""),
        "{report}"
    );
    assert!(
        report.contains("\"implied_pnl suppressed on points with a broken NAV chain: 1\""),
        "{report}"
    );
    assert!(!report.contains("\"components\":{"), "{report}");
    assert!(!report.contains("\"opening_nav\""), "{report}");
    let mut big = Session::open(&["nav-series"]).expect("target exists");
    big.feed(&fixture("pa_daily_m1.csv"));
    big.end_file();
    assert_eq!(big.report_text(), report);
}

#[test]
fn pa_points_without_printed_returns_render_null_identity() {
    let report = report_csv(&[&fixture("pa_mix_m1.csv")]);
    assert!(report.contains("\"frequency\":\"monthly\""), "{report}");
    // first point: no anchor, no prior -> no implied P&L
    assert!(
        report.contains("\"closing_nav\":1000000,\"flows_net\":0,\"identity_exact\":null"),
        "{report}"
    );
    // unevaluable is not broken: chained points still emit the diff
    assert!(
        report.contains(
            "\"closing_nav\":1015000,\"flows_net\":0,\"implied_pnl\":15000,\"identity_exact\":null"
        ),
        "{report}"
    );
    assert_eq!(
        report.match_indices("\"implied_pnl\":").count(),
        4,
        "{report}"
    );
    assert!(
        report.contains("NAV chain residuals against printed returns: 0"),
        "{report}"
    );
}

#[test]
fn implied_pnl_is_suppressed_on_broken_chain_points() {
    let report = report_csv(&[&fixture("pa_daily_m1.csv"), &fixture("pa_daily_m2.csv")]);
    // m2's first day chains from m1's closing zero: the chain check
    // fails, so the key is suppressed and counted in a note.
    assert!(
        report.contains("\"period_from\":\"2026-02-02\",\"period_to\":\"2026-02-02\",\"frequency\":\"daily\",\"closing_nav\":1014223.567813932,\"flows_net\":0,\"identity_exact\":false}"),
        "{report}"
    );
    assert!(
        report.contains("implied_pnl suppressed on points with a broken NAV chain: 2"),
        "{report}"
    );
    // 26 points, two flow days, one suppressed break: 23 carry the key
    assert_eq!(
        report.match_indices("\"implied_pnl\":").count(),
        24,
        "{report}"
    );
}

#[test]
fn flow_day_chains_and_emits_under_open_convention() {
    // Real-export grammar (D2 drill): the day's flow compounds at the
    // day's return. The close rule misses this by 1000 on a tolerance
    // of 111, so only the open rule can pass it.
    let csv = b"Introduction,Header,Name,Account,Alias,BaseCurrency,AccountType,AnalysisPeriod,PerformanceMeasure\n\
                Introduction,Data,Acme Member One,U1000001,,USD,Individual,\"January 21, 2026 to January 22, 2026 (Daily)\",TWR\n\
                Allocation by Asset Class,MetaInfo,Analysis Period,\"January 21, 2026 - January 22, 2026\"\n\
                Allocation by Asset Class,Header,Date,NAV\n\
                Allocation by Asset Class,Data,20260121,1000000\n\
                Allocation by Asset Class,Data,20260122,1111000\n\
                Time Period Benchmark Comparison,MetaInfo,Analysis Period,\"January 21, 2026 - January 22, 2026\"\n\
                Time Period Benchmark Comparison,Header,Date,U1000001,U1000001Return\n\
                Time Period Benchmark Comparison,Data,01/21/26,U1000001,0\n\
                Time Period Benchmark Comparison,Data,01/22/26,U1000001,1.0\n\
                Key Statistics,MetaInfo,Analysis Period,\"January 21, 2026 - January 22, 2026\"\n\
                Key Statistics,Header,BeginningNAV,EndingNAV\n\
                Key Statistics,Data,1000000,1111000\n\
                Deposits And Withdrawals,MetaInfo,Analysis Period,\"January 21, 2026 - January 22, 2026\"\n\
                Deposits And Withdrawals,Header,Date,Type,Description,Amount\n\
                Deposits And Withdrawals,Data,01/22/26,Deposit,Contribution,100000\n";
    let report = report_csv(&[csv]);
    assert!(
        report.contains(
            "{\"records\":[{\"period_from\":\"2026-01-21\",\"period_to\":\"2026-01-21\",\"frequency\":\"daily\",\"closing_nav\":1000000,\"flows_net\":0,\"implied_pnl\":0,\"identity_exact\":true}"
        ),
        "{report}"
    );
    // first point from the anchor, second point: 1111000 - 1000000
    // - 100000x1.01 = 10000, keyed on a flow day for the first time.
    assert!(
        report.contains(
            "\"closing_nav\":1111000,\"flows_net\":100000,\"implied_pnl\":10000,\"identity_exact\":true}]"
        ),
        "{report}"
    );
    assert!(
        report.contains("\"NAV chain residuals against printed returns: 0\""),
        "{report}"
    );
    assert!(!report.contains("implied_pnl suppressed"), "{report}");
}

#[test]
fn flow_day_without_printed_return_gets_no_key() {
    // No printed return means the flow cannot be compounded, so a
    // flow day stays keyless; null identity is not a broken chain.
    let csv = b"Introduction,Header,Name,Account,Alias,BaseCurrency,AccountType,AnalysisPeriod,PerformanceMeasure\n\
                Introduction,Data,Acme Member One,U1000001,,USD,Individual,\"January 21, 2026 to January 22, 2026 (Daily)\",TWR\n\
                Allocation by Asset Class,MetaInfo,Analysis Period,\"January 21, 2026 - January 22, 2026\"\n\
                Allocation by Asset Class,Header,Date,NAV\n\
                Allocation by Asset Class,Data,20260121,1000000\n\
                Allocation by Asset Class,Data,20260122,1111000\n\
                Key Statistics,MetaInfo,Analysis Period,\"January 21, 2026 - January 22, 2026\"\n\
                Key Statistics,Header,BeginningNAV,EndingNAV\n\
                Key Statistics,Data,1000000,1111000\n\
                Deposits And Withdrawals,MetaInfo,Analysis Period,\"January 21, 2026 - January 22, 2026\"\n\
                Deposits And Withdrawals,Header,Date,Type,Description,Amount\n\
                Deposits And Withdrawals,Data,01/22/26,Deposit,Contribution,100000\n";
    let report = report_csv(&[csv]);
    assert!(
        report.contains(
            "\"closing_nav\":1000000,\"flows_net\":0,\"implied_pnl\":0,\"identity_exact\":null"
        ),
        "{report}"
    );
    assert!(
        report.contains("\"closing_nav\":1111000,\"flows_net\":100000,\"identity_exact\":null}"),
        "{report}"
    );
    assert_eq!(
        report.match_indices("\"implied_pnl\":").count(),
        1,
        "{report}"
    );
    assert!(!report.contains("implied_pnl suppressed"), "{report}");
}

#[test]
fn broken_chain_file_suppresses_every_point() {
    let report = report_csv(&[&fixture("pa_full_m1.csv")]);
    assert!(
        report.contains("implied_pnl suppressed on points with a broken NAV chain: 5"),
        "{report}"
    );
    assert!(!report.contains("\"implied_pnl\":"), "{report}");
    // the point head renders exactly the pre-derivation bytes
    assert!(
        report.contains("{\"records\":[{\"period_from\":\"2026-01-01\",\"period_to\":\"2026-01-31\",\"frequency\":\"monthly\",\"closing_nav\":1000000,\"flows_net\":0,\"identity_exact\":false}"),
        "{report}"
    );
}

#[test]
fn pa_points_are_stamped_when_the_session_spans_accounts() {
    let report = report_csv(&[&fixture("pa_full_m1.csv"), &fixture("pa_second_m1.csv")]);
    assert!(
        report.contains("{\"account\":\"AAA0000001\",\"period_from\":"),
        "{report}"
    );
    assert!(
        report.contains("{\"account\":\"BBB0000001\",\"period_from\":"),
        "{report}"
    );
}

#[test]
fn activity_files_never_render_point_keys() {
    let report = report_csv(&[&fixture("daily_sample.csv"), &fixture("monthly_sample.csv")]);
    assert!(!report.contains("flows_net"), "{report}");
    assert!(!report.contains("\"implied_pnl\":"), "{report}");
    assert!(!report.contains("NAV chain residuals"), "{report}");
}
