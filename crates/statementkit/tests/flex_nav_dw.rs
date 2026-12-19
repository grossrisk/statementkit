//! The ChangeInNAV unfold prints the deposits slot under the frozen
//! CSV-twin field name `Deposits & Withdrawals`. The old slash form
//! fed no target, so deposits were counted as 0 and rode into
//! period_pnl (owner report S1: a +500k deposit printed as the day's
//! P&L).

use statementkit::Session;

fn report() -> String {
    let mut s = Session::open(&["nav-series", "attribution", "twr"]).expect("targets exist");
    let path = format!(
        "{}/../../tests/fixtures/flex_dw.xml",
        env!("CARGO_MANIFEST_DIR")
    );
    s.feed(&std::fs::read(path).expect("fixture missing"));
    s.end_file();
    s.report_text()
}

#[test]
fn deposit_nets_out_of_the_nav_series_block() {
    let got = report();
    assert!(got.contains("\"Deposits & Withdrawals\":500"), "{got}");
    assert!(got.contains("\"period_pnl\":98"), "{got}");
    assert!(got.contains("\"identity_exact\":true"), "{got}");
}

#[test]
fn deposit_lands_in_the_attribution_flows_bucket() {
    let got = report();
    assert!(got.contains("\"flows\":500"), "{got}");
}

#[test]
fn twr_chain_subtracts_the_deposit() {
    let got = report();
    // (1598 - 1000 - 500) / 1000; a missed flow would read 0.598.
    assert!(
        got.contains("\"fallback\":0.098,\"source\":\"nav_chain\""),
        "{got}"
    );
}

#[test]
fn slash_spelling_never_prints() {
    let got = report();
    assert!(!got.contains("Deposits/Withdrawals"), "{got}");
}
