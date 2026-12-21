//! Sector fold tests: the vendor's `Unclassified` placeholder and
//! blank cells print no `sector` key at all on both sector carriers.

use statementkit::Session;

fn report(targets: &[&str]) -> String {
    let mut s = Session::open(targets).expect("targets exist");
    let path = format!(
        "{}/../../tests/fixtures/pa_sector_m1.csv",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(path).expect("fixture missing");
    for part in bytes.chunks(7) {
        s.feed(part);
    }
    s.end_file();
    s.report_text()
}

#[test]
fn holdings_drops_unclassified_and_blank_sector() {
    let r = report(&["holdings"]);
    assert_eq!(r.matches("\"sector\":").count(), 1, "{r}");
    assert!(
        r.contains("\"sector\":\"Technology\""),
        "label survives: {r}"
    );
    // unclassified/blank rows sit instrument beside currency.
    assert!(
        r.contains("\"symbol\":\"ACMB\",\"description\":\"Acme Beta\",\"instrument\":\"Stocks\",\"currency\":\"USD\""),
        "ACMB prints no key: {r}"
    );
    assert!(
        r.contains("\"symbol\":\"ACMO\",\"description\":\"Acme Call Option\",\"instrument\":\"Options\",\"currency\":\"USD\""),
        "ACMO prints no key: {r}"
    );
    assert!(!r.contains("Unclassified"), "{r}");
    assert!(!r.contains("\"sector\":\"\""), "{r}");
}

#[test]
fn symbol_pnl_drops_pa_sector_when_unclassified() {
    let r = report(&["symbol-pnl"]);
    assert_eq!(r.matches("\"sector\":").count(), 1, "{r}");
    assert!(
        r.contains(
            "\"symbol\":\"ACMO\",\"description\":\"Acme Call Option\",\"instrument\":\"Options\",\"currency\":\"USD\""
        ),
        "{r}"
    );
    assert!(
        r.contains(
            "\"symbol\":\"ACME\",\"description\":\"Acme Stock A\",\"instrument\":\"Stocks\",\"sector\":\"Technology\",\"currency\":\"USD\""
        ),
        "{r}"
    );
    assert!(!r.contains("Unclassified"), "{r}");
}
