//! Flex daily pull: one weights snapshot per NAV report date
//! (weights-nav-dates S1). Classes and NAV come from the date's own
//! rows; the position stack and closure ride the max-date bucket.

use statementkit::Session;

fn report() -> String {
    let path = format!(
        "{}/../../tests/fixtures/flex_nav_dates.xml",
        env!("CARGO_MANIFEST_DIR")
    );
    let data = std::fs::read(path).expect("fixture missing");
    let mut s = Session::open(&["weights"]).expect("target exists");
    s.feed(&data);
    s.end_file();
    s.report_text()
}

fn weights_fragment() -> String {
    let got = report();
    let prefix = "{\"files\":1,\"targets\":{\"weights\":";
    let rest = got.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    rest[..end].to_string()
}

#[test]
fn weights_fragment_verbatim() {
    let want = "{\"snapshots\":[{\"date\":\"2024-01-02\",\"nav\":150,\"classes\":[{\"class\":\"Stock\",\"current\":100,\"weight\":0.666667},{\"class\":\"Cash\",\"current\":50,\"weight\":0.333333}],\"symbols\":[],\"plain_rows\":0,\"option_units\":[],\"futures_overlay\":{\"value_usd\":0,\"weight\":0},\"closure\":null,\"notes\":[]},{\"date\":\"2024-01-03\",\"nav\":155,\"classes\":[{\"class\":\"Stock\",\"current\":110,\"weight\":0.709677},{\"class\":\"Cash\",\"current\":45,\"weight\":0.290323}],\"symbols\":[{\"symbol\":\"XYZ\",\"category\":\"Stock\",\"value_usd\":110,\"weight\":0.709677}],\"plain_rows\":1,\"option_units\":[],\"futures_overlay\":{\"value_usd\":0,\"weight\":0},\"closure\":{\"pass\":true,\"gap\":0},\"notes\":[]}],\"dated_snapshots\":2,\"notes\":[\"futures are an overlay line, never a slice: NAV table 1 has no futures class\"]}";
    assert_eq!(weights_fragment(), want);
}

#[test]
fn no_duplicate_class_label_within_any_snapshot() {
    let frag = weights_fragment();
    let records: Vec<&str> = frag.split("{\"date\":\"").skip(1).collect();
    assert_eq!(records.len(), 2, "{frag}");
    for rec in records {
        for label in ["Stock", "Cash"] {
            let needle = format!("\"class\":\"{label}\"");
            assert_eq!(rec.matches(&needle).count(), 1, "{frag}");
        }
    }
}

#[test]
fn history_bucket_has_null_closure_and_two_dated_snapshots() {
    let frag = weights_fragment();
    assert!(frag.contains("\"dated_snapshots\":2"), "{frag}");
    let history = frag.split("{\"date\":\"").nth(1).expect("history record");
    let history = &history[..history.find("{\"date\":\"").unwrap_or(history.len())];
    assert!(history.contains("\"closure\":null"), "{frag}");
    assert!(history.contains("\"symbols\":[]"), "{frag}");
    assert!(history.contains("\"plain_rows\":0"), "{frag}");
}

#[test]
fn chunk_invariance() {
    let path = format!(
        "{}/../../tests/fixtures/flex_nav_dates.xml",
        env!("CARGO_MANIFEST_DIR")
    );
    let data = std::fs::read(path).expect("fixture missing");
    let whole = weights_fragment();
    for size in [1usize, 997, 65536] {
        let mut s = Session::open(&["weights"]).expect("target exists");
        for part in data.chunks(size) {
            s.feed(part);
        }
        s.end_file();
        let got = s.report_text();
        let rest = got
            .strip_prefix("{\"files\":1,\"targets\":{\"weights\":")
            .expect("report shape");
        let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
        assert_eq!(&rest[..end], whole, "chunk {size}");
    }
}

#[test]
fn accrued_rows_close_the_xml_closure() {
    // The XML twin must project the accrual columns: the closure law
    // cash + accruals + non-futures == Total never passed on an
    // accrual book while the projection dropped them.
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<FlexQueryResponse queryName="Activity statement">
<FlexStatement accountId="AAA0000009" fromDate="20260610" toDate="20260610" period="DAILY" whenGenerated="2026-06-11, 08:00:00">
<AccountInformation accountId="AAA0000009" currency="USD"/>
<EquitySummaryInBase>
<EquitySummaryByReportDateInBase accountId="AAA0000009" currency="USD" reportDate="20260610" stock="110.00" cash="45.00" interestAccruals="5.00" dividendAccruals="1.00" total="161.00"/>
</EquitySummaryInBase>
<OpenPositions>
<OpenPosition accountId="AAA0000009" assetCategory="Stock" symbol="XYZ" currency="USD" positionValue="110.00" levelOfDetail="Summary" reportDate="20260610"/>
</OpenPositions>
</FlexStatement>
</FlexQueryResponse>"#;
    let mut s = Session::open(&["weights", "allocation-series"]).expect("targets exist");
    s.feed(xml.as_bytes());
    s.end_file();
    let got = s.report_text();
    assert!(
        got.contains("\"closure\":{\"pass\":true,\"gap\":0}"),
        "accrual rows must close the weights closure: {got}"
    );
    assert!(
        got.contains("{\"class\":\"Interest Accruals\",\"current\":5,\"weight\":0.031056}"),
        "{got}"
    );
    // allocation-series sees the accrual buckets too.
    assert!(got.contains("\"Interest Accruals\":3.105590062"), "{got}");
    assert!(got.contains("\"Dividend Accruals\":0.621118012"), "{got}");
}
