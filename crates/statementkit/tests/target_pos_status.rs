//! `is_open` membership tests over the synthetic `pos_status_m1`
//! fixture: held means membership in the Open Positions book of the
//! newest unit; closed symbols and units without a book omit the key.

use statementkit::Session;

fn report_csvs(items: &[&[u8]]) -> String {
    let mut s = Session::open(&["symbol-pnl"]).expect("target exists");
    for bytes in items {
        s.feed(bytes);
        s.end_file();
    }
    s.report_text()
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("fixture missing")
}

#[test]
fn held_and_closed_membership() {
    let report = report_csvs(&[&fixture("pos_status_m1.csv")]);
    // partial close: in the book -> the key rides
    assert!(
        report.contains("{\"symbol\":\"ACME\",\"realized\":100,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":100,\"is_open\":true}"),
        "{report}"
    );
    // held with no trades in the period
    assert!(
        report.contains("{\"symbol\":\"FOO\",\"realized\":0,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":0,\"is_open\":true}"),
        "{report}"
    );
    // closed in period: the full record ends without the key
    assert!(
        report.contains("{\"symbol\":\"ABC\",\"realized\":200,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":200}"),
        "{report}"
    );
    // dividend-only symbol outside the book
    assert!(
        report.contains("{\"symbol\":\"XYZ\",\"realized\":0,\"delta_unrealized\":0,\"dividends\":30,\"borrow_fee\":0,\"all_in\":30}"),
        "{report}"
    );
}

#[test]
fn lot_only_symbol_has_no_key() {
    let report = report_csvs(&[&fixture("pos_status_m1.csv")]);
    // LOT prints only Lot rows in Open Positions: the Summary gate
    assert!(
        report.contains("{\"symbol\":\"LOT\",\"realized\":10,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":10}"),
        "{report}"
    );
}

#[test]
fn zero_quantity_has_no_key() {
    let report = report_csvs(&[&fixture("pos_status_m1.csv")]);
    assert!(
        report.contains("{\"symbol\":\"ZZQ\",\"realized\":7,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":7}"),
        "{report}"
    );
}

#[test]
fn unparseable_quantity_counts_held_and_is_counted() {
    let report = report_csvs(&[&fixture("pos_status_m1.csv")]);
    assert!(
        report.contains("{\"symbol\":\"BAD\",\"realized\":1,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":1,\"is_open\":true}"),
        "{report}"
    );
    assert!(
        report.contains("book rows with unparseable or missing quantity, counted held: 1"),
        "{report}"
    );
}

#[test]
fn totals_row_does_not_leak() {
    let report = report_csvs(&[&fixture("pos_status_m1.csv")]);
    assert!(!report.contains("999"), "Totals subtotal leaked: {report}");
}

#[test]
fn newest_unit_book_wins() {
    let report = report_csvs(&[
        &fixture("symbol_pnl_m1a.csv"),
        &fixture("pos_status_m1.csv"),
    ]);
    // the second unit's book applies to the merged view
    assert!(
        report.contains("{\"symbol\":\"ACME\",\"realized\":100,\"delta_unrealized\":50,\"dividends\":0,\"borrow_fee\":0,\"all_in\":150,\"is_open\":true}"),
        "{report}"
    );
    // closed in the newest book: no key anywhere for ABC
    assert!(
        report.contains("{\"symbol\":\"ABC\",\"realized\":200,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":200}"),
        "{report}"
    );
    assert!(!report.contains("\"is_open\":false"), "{report}");
}

#[test]
fn newest_unit_without_book_omits_the_key() {
    let report = report_csvs(&[
        &fixture("pos_status_m1.csv"),
        &fixture("symbol_pnl_m1a.csv"),
    ]);
    assert!(!report.contains("\"is_open\""), "{report}");
}
