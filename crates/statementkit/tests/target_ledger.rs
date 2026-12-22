//! `ledger` target tests (merged capital-base, subaccount-ledger, subset-ledger).

use statementkit::Session;

fn report(fixtures: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["ledger"]).expect("target exists");
    for name in fixtures {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(path).expect("fixture missing");
        for part in bytes.chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

fn report_spec(fixtures: &[&str], spec: &str, chunk: usize) -> String {
    let mut s = Session::open(&[spec]).expect("target exists");
    for name in fixtures {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(path).expect("fixture missing");
        for part in bytes.chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

const CAP: [&str; 3] = ["cap_m1.csv", "cap_m2.csv", "cap_m3.csv"];
const SUB: [&str; 3] = ["ledger_m1.csv", "ledger_m2.csv", "ledger_m3.csv"];
const SEL: [&str; 2] = ["sel_m1.csv", "sel_m2.csv"];

fn assert_vector(report: &str, files: usize, vector: &str) {
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/{vector}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = format!("{{\"files\":{files},\"targets\":{{\"ledger\":");
    let rest = report.strip_prefix(&prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    assert_eq!(&rest[..end], want.trim_end());
}

#[test]
fn notional_bases_disclose_k() {
    let report = report(&CAP, 7);
    assert!(
        report.contains("{\"kind\":\"notional\",\"k\":100000"),
        "{report}"
    );
    assert!(report.contains("\"k\":2000000"), "{report}");
    assert!(
        report.contains("\"return_annualized\":-0.377425"),
        "{report}"
    );
    assert!(
        report.contains("\"return_annualized\":-0.018871"),
        "{report}"
    );
}

#[test]
fn family_nav_base_is_time_average_disclosed() {
    let report = report(&CAP, 5);
    assert!(
        report.contains("{\"kind\":\"family-nav\",\"k\":1000000"),
        "{report}"
    );
    assert!(report.contains("\"nav_min\":900000"), "{report}");
    assert!(report.contains("\"nav_max\":1100000"), "{report}");
}

#[test]
fn vol_target_base_returns_equal_target_vol() {
    let report = report(&CAP, 6);
    assert!(report.contains("\"kind\":\"vol-target\""), "{report}");
    assert!(
        report.contains("\"volatility_annualized\":0.15"),
        "{report}"
    );
}

#[test]
fn ratios_identical_across_bases() {
    let report = report(&CAP, 4);
    assert!(
        report.contains("\"sharpe_annualized\":-1.448286"),
        "{report}"
    );
    assert!(report.contains("\"profit_factor\":0.845771"), "{report}");
}

#[test]
fn never_compounded_and_no_margin_base() {
    let report = report(&CAP, 3);
    assert!(!report.contains("compound"), "{report}");
    assert!(!report.contains("margin"), "{report}");
}

#[test]
fn fixtures_match_vector() {
    assert_vector(&report(&CAP, 7), 3, "ledger.json");
}

#[test]
fn realized_plus_carry_sums() {
    let report = report(&SUB, 7);
    assert!(report.contains("\"pnl\":1100"), "{report}");
    assert!(report.contains("\"pnl\":-310"), "{report}");
}

#[test]
fn metrics_without_capital_base() {
    let report = report(&SUB, 5);
    assert!(report.contains("\"max_drawdown_usd\":-2010"), "{report}");
    assert!(report.contains("\"profit_factor\":0.845771"), "{report}");
    assert!(report.contains("\"recovery\":-0.154229"), "{report}");
    assert!(
        report.contains("\"sharpe_annualized\":-1.448286"),
        "{report}"
    );
}

#[test]
fn marker_variant_shares_the_bare_leg() {
    let report = report(&SUB, 6);
    assert!(report.contains("\"pnl\":-2010"), "{report}");
}

#[test]
fn member_leg_gets_its_own_ledger() {
    let report = report(&SUB, 4);
    assert!(report.contains("\"account\":\"U10000025\""), "{report}");
    assert!(report.contains("\"sharpe_annualized\":null"), "{report}");
}

#[test]
fn non_usd_rows_counted_and_dropped() {
    let report = report(&SUB, 3);
    assert!(
        report.contains("\"reason\":\"Interest: non-USD\""),
        "{report}"
    );
    assert!(
        report.contains("reconcile with Change in Combined NAV"),
        "{report}"
    );
}

#[test]
fn subaccount_fixtures_match_vector() {
    assert_vector(&report(&SUB, 7), 3, "ledger_subaccount.json");
}

#[test]
fn roots_carry_options_and_futures_expiries() {
    let report = report(&SEL, 7);
    assert!(
        report.contains(
            "{\"root\":\"ABC\",\"realized\":-100,\"commissions\":-5,\"dividends\":50,\"borrow_fee\":-4,\"total\":-59,"
        ),
        "{report}"
    );
    assert!(
        report.contains(
            "{\"root\":\"MNE\",\"realized\":800,\"commissions\":-6,\"dividends\":0,\"borrow_fee\":0,\"total\":794,"
        ),
        "{report}"
    );
}

#[test]
fn booking_period_is_the_files_period() {
    let report = report(&SEL, 6);
    assert!(
        report
            .contains("{\"period_from\":\"2026-02-01\",\"period_to\":\"2026-02-28\",\"total\":95}"),
        "{report}"
    );
    assert!(report.contains("\"grand_total\":735"), "{report}");
}

#[test]
fn capital_free_metrics_only() {
    let report = report(&SEL, 5);
    assert!(report.contains("\"max_drawdown_usd\":-202"), "{report}");
    assert!(report.contains("\"profit_factor\":0.707921"), "{report}");
    assert!(report.contains("\"recovery\":-0.292079"), "{report}");
}

#[test]
fn non_usd_counted_not_mixed() {
    let report = report(&SEL, 4);
    assert!(report.contains("\"non_usd_rows\":2"), "{report}");
    assert!(!report.contains("\"dividends\":57"), "{report}");
}

#[test]
fn declared_bases_move_ratios_do_not() {
    let report = report(&SEL, 6);
    assert!(
        report.contains(
            "{\"kind\":\"notional\",\"k\":100000,\"return_annualized\":0.0433,\"volatility_annualized\":0.009354,\"cum_ratio\":0.00735}"
        ),
        "{report}"
    );
    assert!(
        report.contains("\"kind\":\"family-nav-avg\",\"k\":1010000"),
        "{report}"
    );
    assert!(
        report.contains("\"nav_min\":1000000,\"nav_max\":1020000"),
        "{report}"
    );
}

#[test]
fn subset_fixtures_match_vector() {
    assert_vector(&report(&SEL, 7), 2, "ledger_subset.json");
}

#[test]
fn chunk_invariance() {
    for (fixtures, spec) in [
        (&CAP[..], "ledger"),
        (&SUB[..], "ledger"),
        (&SEL[..], "ledger"),
        (&CAP[..], "ledger?vol_target=0.3"),
    ] {
        let whole = report_spec(fixtures, spec, usize::MAX);
        for size in [1usize, 31, 4096] {
            assert_eq!(report_spec(fixtures, spec, size), whole, "chunk {size}");
        }
    }
}

/// Number after the first occurrence of `key`.
fn num_after(report: &str, key: &str) -> f64 {
    let at = report.find(key).expect(key) + key.len();
    let tail = &report[at..];
    let end = tail.find([',', '}', ']']).expect("number end");
    tail[..end].parse().expect("number")
}

#[test]
fn vol_target_knob_rescales_base() {
    let default = report_spec(&CAP, "ledger", 7);
    assert!(default.contains("\"vol_target\":0.15"), "{default}");
    let k15 = num_after(&default, "\"kind\":\"vol-target\",\"k\":");
    let tuned = report_spec(&CAP, "ledger?vol_target=0.3", 7);
    assert!(tuned.contains("\"vol_target\":0.3"), "{tuned}");
    let k30 = num_after(&tuned, "\"kind\":\"vol-target\",\"k\":");
    assert!((k30 * 2.0 - k15).abs() <= 1e-3, "k15 {k15} k30 {k30}");
}

#[test]
fn vol_target_out_of_limit_rejected() {
    for spec in [
        "ledger?vol_target=0",
        "ledger?vol_target=2",
        "ledger?vol_target=-0.1",
        "ledger?vol_target=NaN",
    ] {
        match Session::open(&[spec]) {
            Ok(_) => panic!("spec {spec} must not open"),
            Err(e) => assert!(e.to_string().contains(spec), "{e}"),
        }
    }
}

#[test]
fn retired_names_do_not_open() {
    for name in ["capital-base", "subaccount-ledger", "subset-ledger"] {
        assert!(Session::open(&[name]).is_err(), "{name} must be retired");
    }
}
