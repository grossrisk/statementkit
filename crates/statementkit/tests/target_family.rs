//! `family` target tests.

use statementkit::Session;

fn report_fixture_set(chunk: usize) -> String {
    report_fixtures(&["family_m1.csv", "family_m2.csv", "family_m3.csv"], chunk)
}

fn report_fixtures(names: &[&str], chunk: usize) -> String {
    let mut s = Session::open(&["family"]).expect("target exists");
    for name in names {
        let path = format!("{}/../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(path).expect("fixture missing");
        for part in bytes.chunks(chunk.max(1)) {
            s.feed(part);
        }
        s.end_file();
    }
    s.report_text()
}

const PA_SET: [&str; 3] = ["pa_meta_m1.csv", "pa_shape_m1b.csv", "pa_roll_m1.csv"];

#[test]
fn stated_membership_and_types() {
    let report = report_fixture_set(7);
    assert!(
        report.contains("\"marker\":\"(Custom Consolidated)\""),
        "{report}"
    );
    assert!(report.contains("\"members\":[\"U10000025\"]"), "{report}");
    assert!(
        report.contains("\"account_type\":\"Institution Master\""),
        "{report}"
    );
    assert!(
        report.contains("\"master_name\":\"SYNTH GROUP LLC\""),
        "{report}"
    );
    assert!(report.contains("\"members\":null"), "{report}");
}

#[test]
fn tagged_rows_counted_per_section() {
    let report = report_fixture_set(5);
    assert!(
        report.contains("{\"section\":\"Trades\",\"rows\":2}"),
        "{report}"
    );
    assert!(
        report.contains("{\"section\":\"Dividends\",\"rows\":1}"),
        "{report}"
    );
}

#[test]
fn account_marker_does_not_split_counts() {
    let report = report_fixture_set(6);
    let first = report
        .find("{\"account\":\"AAA0000001\",\"sections\"")
        .expect("primary sections block");
    let second = report[first + 1..]
        .find("{\"account\":\"AAA0000001\",\"sections\"")
        .is_none();
    assert!(second, "{report}");
}

#[test]
fn family_blocks_and_twr_rate_rows_recorded() {
    let report = report_fixture_set(3);
    assert!(report.contains("\"nav_files\":1"), "{report}");
    assert!(report.contains("\"combined_nav_files\":1"), "{report}");
    assert!(report.contains("\"twr_rate_rows\":1"), "{report}");
}

#[test]
fn detection_signals_merged() {
    let report = report_fixture_set(4);
    assert!(report.contains("\"legs\":2"), "{report}");
    assert!(report.contains("\"legs\":1"), "{report}");
    assert!(
        report.contains("\"combine_reason\":\"securities_digital_asset_accounts\""),
        "{report}"
    );
    assert!(
        report.contains("\"combine_reason\":\"no_combined_statement_disclaimer\""),
        "{report}"
    );
}

#[test]
fn no_margin_sections_found() {
    let report = report_fixture_set(8);
    assert!(report.contains("\"margin_like_sections\":[]"), "{report}");
}

#[test]
fn fixtures_match_vector() {
    let report = report_fixture_set(7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/family.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":3,\"targets\":{\"family\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    assert_eq!(&rest[..end], want.trim_end());
}

#[test]
fn chunk_invariance() {
    let whole = report_fixture_set(usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(report_fixture_set(size), whole, "chunk {size}");
    }
}

#[test]
fn pa_family_members_and_scope() {
    let report = report_fixtures(&PA_SET, 7);
    assert!(
        report.contains("\"account\":\"Acme Capital Partners LLC\""),
        "{report}"
    );
    assert!(
        report.contains(
            "\"account\":\"Acme Capital Partners LLC\",\"marker\":null,\"account_type\":\"Individual\",\"capabilities\":null,\"master_name\":null,\"members\":[\"U10000001\",\"U10000002\"],\"legs\":2"
        ),
        "{report}"
    );
    assert!(
        report.contains("\"account\":\"AAA0000001\",\"marker\":null,\"account_type\":\"Individual\",\"capabilities\":null,\"master_name\":null,\"members\":[\"AAA0000002\",\"AAA0000003\"],\"legs\":3,\"files\":2"),
        "{report}"
    );
    assert!(report.contains("\"combine_reason\":null"), "{report}");
}

#[test]
fn pa_without_breakdown_has_null_members() {
    let report = report_fixtures(&["pa_shape_m1a.csv"], 5);
    assert!(report.contains("\"account\":\"U10000001\""), "{report}");
    assert!(report.contains("\"members\":null"), "{report}");
    assert!(report.contains("\"legs\":1"), "{report}");
}

#[test]
fn pa_entity_scope_preserves_spaces() {
    let report = report_fixtures(&["pa_entity_m1.csv"], 3);
    assert!(
        report.contains("\"account\":\"Acme Capital Partners LLC\""),
        "{report}"
    );
    assert!(report.contains("\"members\":null"), "{report}");
}

#[test]
fn pa_chunk_invariance() {
    let whole = report_fixtures(&PA_SET, usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(report_fixtures(&PA_SET, size), whole, "chunk {size}");
    }
}

#[test]
fn pa_fixtures_match_vector() {
    let report = report_fixtures(&PA_SET, 7);
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/family_pa.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":3,\"targets\":{\"family\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    assert_eq!(&rest[..end], want.trim_end());
}
