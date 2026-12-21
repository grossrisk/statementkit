//! `is_open` membership tests over the synthetic `pos_status_m1`
//! fixture: held means membership in the unit's own Open Positions
//! book; closed symbols and units without a book omit the key.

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

const NOV_WINDOW: &str =
    "\"frequency\":\"irregular\",\"period_from\":\"2026-11-01\",\"period_to\":\"2026-11-30\"";

fn rec(symbol: &str, realized: &str, dividends: &str, all_in: &str) -> String {
    format!(
        "{{\"symbol\":\"{symbol}\",\"instrument\":\"Stocks\",\"realized\":{realized},\"delta_unrealized\":0,\"dividends\":{dividends},\"borrow_fee\":0,\"all_in\":{all_in},{NOV_WINDOW}}}"
    )
}

// a symbol the R&U summary never printed: no identity keys
fn rec_bare(symbol: &str, realized: &str, dividends: &str, all_in: &str) -> String {
    format!(
        "{{\"symbol\":\"{symbol}\",\"realized\":{realized},\"delta_unrealized\":0,\"dividends\":{dividends},\"borrow_fee\":0,\"all_in\":{all_in},{NOV_WINDOW}}}"
    )
}

#[test]
fn held_and_closed_membership() {
    let report = report_csvs(&[&fixture("pos_status_m1.csv")]);
    // partial close: in the book -> the key rides (inserted last)
    let mut held = rec("ACME", "100", "0", "100");
    held = held.replace("}", ",\"is_open\":true}");
    assert!(report.contains(&held), "{report}");
    // held with no trades in the period
    let mut foo = rec("FOO", "0", "0", "0");
    foo = foo.replace("}", ",\"is_open\":true}");
    assert!(report.contains(&foo), "{report}");
    // closed in period: the full record ends without the key
    assert!(report.contains(&rec("ABC", "200", "0", "200")), "{report}");
    // dividend-only symbol outside the book: no R&U row, no identity
    assert!(
        report.contains(&rec_bare("XYZ", "0", "30", "30")),
        "{report}"
    );
}

#[test]
fn lot_only_symbol_has_no_key() {
    let report = report_csvs(&[&fixture("pos_status_m1.csv")]);
    // LOT prints only Lot rows in Open Positions: the Summary gate
    assert!(report.contains(&rec("LOT", "10", "0", "10")), "{report}");
}

#[test]
fn zero_quantity_has_no_key() {
    let report = report_csvs(&[&fixture("pos_status_m1.csv")]);
    assert!(report.contains(&rec("ZZQ", "7", "0", "7")), "{report}");
}

#[test]
fn unparseable_quantity_counts_held_and_is_counted() {
    let report = report_csvs(&[&fixture("pos_status_m1.csv")]);
    let mut bad = rec("BAD", "1", "0", "1");
    bad = bad.replace("}", ",\"is_open\":true}");
    assert!(report.contains(&bad), "{report}");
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

// S3: the book is per unit — a unit without a book cannot strip the
// key from the unit that printed one, and never gains it either.
#[test]
fn books_are_per_unit_across_a_spanning_session() {
    let report = report_csvs(&[
        &fixture("symbol_pnl_m1a.csv"),
        &fixture("pos_status_m1.csv"),
    ]);
    // the second unit's book applies to its own records only
    assert!(
        report.contains("{\"account\":\"BBB0000002\",\"symbol\":\"ACME\",\"instrument\":\"Stocks\",\"realized\":100,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":100,\"frequency\":\"irregular\",\"period_from\":\"2026-11-01\",\"period_to\":\"2026-11-30\",\"is_open\":true}"),
        "{report}"
    );
    // the first unit printed no book: its records carry no key
    assert!(
        report.contains("{\"account\":\"AAA0000001\",\"symbol\":\"BAR\",\"instrument\":\"Stocks\",\"realized\":500,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":500,\"frequency\":\"irregular\",\"period_from\":\"2026-09-01\",\"period_to\":\"2026-09-30\"}"),
        "{report}"
    );
    assert!(!report.contains("\"is_open\":false"), "{report}");
    // ACME is unknown to the Sep unit; never borrowed from the Nov book
    assert!(
        !report.contains("{\"account\":\"AAA0000001\",\"symbol\":\"ACME\""),
        "{report}"
    );
}

#[test]
fn unit_without_book_omits_the_key_for_its_own_records() {
    let report = report_csvs(&[
        &fixture("pos_status_m1.csv"),
        &fixture("symbol_pnl_m1a.csv"),
    ]);
    // the newest unit has no book, yet the older unit's rows keep theirs
    assert!(report.contains("\"symbol\":\"ACME\""), "{report}");
    assert!(report.contains("2026-11-30\",\"is_open\":true"), "{report}");
    // the no-book unit's records end at period_to (session spans: stamped)
    assert!(
        report.contains("{\"account\":\"AAA0000001\",\"symbol\":\"FOO\",\"instrument\":\"Stocks\",\"realized\":100,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":100,\"frequency\":\"irregular\",\"period_from\":\"2026-09-01\",\"period_to\":\"2026-09-30\"}"),
        "{report}"
    );
}
