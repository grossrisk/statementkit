//! `symbol-pnl` target tests: per-unit window-stamped records.

use statementkit::Session;

fn report_csvs(items: &[&[u8]], chunk: usize) -> String {
    let mut s = Session::open(&["symbol-pnl"]).expect("target exists");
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

// docs 05 §4 synthetic example: realized 4,000 + Δunreal 700
// + dividends 900 = 5,600 all-in, on the October unit's record.
#[test]
fn all_in_rides_the_units_own_record() {
    let report = report_csvs(
        &[
            &fixture("symbol_pnl_m1a.csv"),
            &fixture("symbol_pnl_m1b.csv"),
        ],
        7,
    );
    // FOO fee is 0 here (NIQ carries it); the Sep unit keeps its own rows.
    assert!(
        report.contains("{\"symbol\":\"FOO\",\"instrument\":\"Stocks\",\"realized\":4000,\"delta_unrealized\":700,\"dividends\":900,\"borrow_fee\":0,\"all_in\":5600,\"frequency\":\"irregular\",\"period_from\":\"2026-10-01\",\"period_to\":\"2026-10-15\"}"),
        "{report}"
    );
    assert!(
        report.contains("{\"symbol\":\"FOO\",\"instrument\":\"Stocks\",\"realized\":100,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":100,\"frequency\":\"irregular\",\"period_from\":\"2026-09-01\",\"period_to\":\"2026-09-30\"}"),
        "{report}"
    );
}

#[test]
fn new_symbol_delta_is_level_when_prior_exists() {
    let report = report_csvs(
        &[
            &fixture("symbol_pnl_m1a.csv"),
            &fixture("symbol_pnl_m1b.csv"),
        ],
        5,
    );
    // GRO absent from the prior snapshot: Δ = its level, not 0
    assert!(
        report.contains("{\"symbol\":\"GRO\",\"instrument\":\"Stocks\",\"realized\":0,\"delta_unrealized\":-2976,\"dividends\":0,\"borrow_fee\":0,\"all_in\":-2976,\"frequency\":\"irregular\",\"period_from\":\"2026-10-01\",\"period_to\":\"2026-10-15\"}"),
        "{report}"
    );
}

#[test]
fn borrow_fee_own_column_negative_sign() {
    let report = report_csvs(
        &[
            &fixture("symbol_pnl_m1a.csv"),
            &fixture("symbol_pnl_m1b.csv"),
        ],
        9,
    );
    assert!(
        report.contains("{\"symbol\":\"NIQ\",\"instrument\":\"Stocks\",\"realized\":0,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":-36,\"all_in\":-36,\"frequency\":\"irregular\",\"period_from\":\"2026-10-01\",\"period_to\":\"2026-10-15\"}"),
        "{report}"
    );
}

#[test]
fn total_row_excluded_stale_symbol_kept_in_its_window() {
    let report = report_csvs(
        &[
            &fixture("symbol_pnl_m1a.csv"),
            &fixture("symbol_pnl_m1b.csv"),
        ],
        4,
    );
    assert!(!report.contains("999"), "poison Total leaked: {report}");
    assert!(
        !report.contains("998") && !report.contains("997") && !report.contains("996"),
        "poison aux-section Total leaked: {report}"
    );
    // R&U totals x2, labeled borrow/dividends/accruals totals; the
    // bare empty-symbol borrow row is dropped uncounted
    assert!(
        report.contains("Total subtotal rows excluded: 5"),
        "{report}"
    );
    // BAR left the Oct book but stays in the Sep window's evidence
    assert!(
        report.contains("{\"symbol\":\"BAR\",\"instrument\":\"Stocks\",\"realized\":500,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":500,\"frequency\":\"irregular\",\"period_from\":\"2026-09-01\",\"period_to\":\"2026-09-30\"}"),
        "{report}"
    );
}

#[test]
fn single_snapshot_delta_zero() {
    let report = report_csvs(&[&fixture("symbol_pnl_m1b.csv")], 6);
    assert!(
        report.contains("\"realized\":4000,\"delta_unrealized\":0"),
        "{report}"
    );
    assert!(report.contains("one snapshot only"), "{report}");
}

#[test]
fn sorted_by_all_in_descending() {
    let report = report_csvs(
        &[
            &fixture("symbol_pnl_m1a.csv"),
            &fixture("symbol_pnl_m1b.csv"),
        ],
        8,
    );
    let f = report.find("\"FOO\",").expect("FOO");
    let n = report.find("\"NIQ\"").expect("NIQ");
    let g = report.find("\"GRO\"").expect("GRO");
    assert!(f < n && n < g, "{report}");
}

#[test]
fn repull_of_the_same_unit_upserts() {
    let a = fixture("symbol_pnl_m1a.csv");
    let report = report_csvs(&[&a, &a], 11);
    assert_eq!(report.matches("\"symbol\":\"FOO\"").count(), 1, "{report}");
    assert_eq!(report.matches("\"symbol\":\"BAR\"").count(), 1, "{report}");
}

fn stmt_csv(account: &str, period: &str, rows: &str) -> String {
    format!(
        "Statement,Header,Account ID,Currency,Period,When Generated\nStatement,Data,Account ID,{account}\nStatement,Data,Currency,USD\nStatement,Data,Period,{period}\nStatement,Data,When Generated,\"January 1, 2027, 04:02:11 EST\"\nRealized & Unrealized Performance Summary,Header,Symbol,Realized S/T Profit,Realized S/T Loss,Realized L/T Profit,Realized L/T Loss,Realized Total,Unrealized S/T Profit,Unrealized S/T Loss,Unrealized L/T Profit,Unrealized L/T Loss,Unrealized Total,Asset Category,Currency\n{}",
        rows
    )
}

// The S3 fix: distinct accounts never share a delta pair or a book.
#[test]
fn spanning_two_accounts_stamps_and_isolates_the_book() {
    let f1 = stmt_csv(
        "AAA0000002",
        "\"December 1, 2026 - December 15, 2026\"",
        "Realized & Unrealized Performance Summary,Data,FOO,5,0,0,0,5,10,0,0,0,10,Stock,USD\n",
    );
    let f2 = format!(
        "{}Realized & Unrealized Performance Summary,Data,FOO,7,0,0,0,7,20,0,0,0,20,Stock,USD\nOpen Positions,Header,DataDiscriminator,Asset Category,Currency,Symbol,Quantity,Mult,Cost Price,Cost Basis,Close Price,Value,Unrealized P/L,Code\nOpen Positions,Data,Summary,Stock,USD,FOO,3,1,10,30,11,33,3,\n",
        stmt_csv(
            "BBB0000003",
            "\"December 16, 2026 - December 31, 2026\"",
            ""
        )
    );
    let report = report_csvs(&[f1.as_bytes(), f2.as_bytes()], 13);
    assert!(
        report.contains("{\"account\":\"AAA0000002\",\"symbol\":\"FOO\",\"instrument\":\"Stocks\",\"realized\":5,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":5,\"frequency\":\"irregular\",\"period_from\":\"2026-12-01\",\"period_to\":\"2026-12-15\"}"),
        "{report}"
    );
    // no prior same-account unit: delta is 0, never the other account's level
    assert!(
        report.contains("{\"account\":\"BBB0000003\",\"symbol\":\"FOO\",\"instrument\":\"Stocks\",\"realized\":7,\"delta_unrealized\":0,\"dividends\":0,\"borrow_fee\":0,\"all_in\":7,\"frequency\":\"irregular\",\"period_from\":\"2026-12-16\",\"period_to\":\"2026-12-31\",\"is_open\":true}"),
        "{report}"
    );
    assert!(
        !report.contains("\"is_open\":true,\"period"),
        "is_open must stay last: {report}"
    );
}

#[test]
fn pa_row_joins_trading_performance_and_open_flag() {
    let report = report_csvs(&[&fixture("pa_full_m1.csv")], 7);
    assert!(
        report.contains("{\"symbol\":\"ACME\",\"description\":\"Acme Manufacturing Corp\",\"instrument\":\"Stocks\",\"sector\":\"Financials\",\"currency\":\"USD\",\"realized\":300,\"unrealized_pnl\":1250,\"trading\":{\"bought\":{\"quantity\":1000,\"avg_price\":25,\"proceeds\":-25000,\"proceeds_base\":-25000},\"sold\":{\"quantity\":400,\"avg_price\":26.5,\"proceeds\":10600,\"proceeds_base\":10600}},\"performance\":{\"avg_weight\":2.5,\"return\":4,\"contribution\":0.1},\"frequency\":\"irregular\",\"period_from\":\"2026-01-01\",\"period_to\":\"2026-03-31\",\"is_open\":true}"),
        "{report}"
    );
    // the vendor guard cell prints null inside the block and is counted
    assert!(
        report.contains(
            "\"performance\":{\"avg_weight\":0.5,\"return\":null,\"contribution\":-0.06}"
        ),
        "{report}"
    );
    assert!(
        report.contains("Total subtotal rows excluded: 2"),
        "{report}"
    );
    assert!(
        report.contains("rows with non-numeric cells: 2"),
        "{report}"
    );
    // no all_in on PA rows: the book prints no opening unrealized
    assert!(!report.contains("\"all_in\""), "{report}");
}

#[test]
fn pa_trading_only_symbol_has_no_pnl_or_performance() {
    let report = report_csvs(&[&fixture("pa_full_m1.csv")], 5);
    assert!(
        report.contains("{\"symbol\":\"ACMJ\",\"description\":\"Acme Tokyo Listings\",\"instrument\":\"Stocks\",\"sector\":\"Consumer Cyclical\",\"currency\":\"JPY\",\"trading\":{\"bought\":{\"quantity\":3000000,\"avg_price\":2500,\"proceeds\":-7500000000,\"proceeds_base\":-48000000},\"sold\":{\"quantity\":1000000,\"avg_price\":2550,\"proceeds\":2550000000,\"proceeds_base\":16320000}},\"frequency\":\"irregular\",\"period_from\":\"2026-01-01\",\"period_to\":\"2026-03-31\"}"),
        "{report}"
    );
    // identity follows the Trade Summary row where the two disagree
    assert!(
        report.contains("\"symbol\":\"ACMF\",\"description\":\"Acme Crude Futures\""),
        "{report}"
    );
}

#[test]
fn pa_currency_names_fold_to_iso_codes() {
    // pa_full now prints the names a real PA export prints; the codes
    // below ride the same records the identity tests pin.
    let report = report_csvs(&[&fixture("pa_full_m1.csv")], 6);
    assert!(
        report.contains("\"symbol\":\"ACME\",\"description\":\"Acme Manufacturing Corp\",\"instrument\":\"Stocks\",\"sector\":\"Financials\",\"currency\":\"USD\""),
        "United States Dollar folded: {report}"
    );
    assert!(
        report.contains("\"currency\":\"GBP\""),
        "Great British Pound folded: {report}"
    );
    assert!(
        report.contains("\"currency\":\"JPY\""),
        "Japanese Yen folded: {report}"
    );
    assert!(
        !report.contains("\"currency\":\"Great British Pound\"")
            && !report.contains("\"currency\":\"United States Dollar\"")
            && !report.contains("\"currency\":\"Japanese Yen\""),
        "name leaked into currency: {report}"
    );
    // alias with dots normalizes; a printed code passes through; an
    // unknown name passes through verbatim (never invented)
    let ccy = report_csvs(&[&fixture("pa_ccy_m1.csv")], 4);
    assert!(
        ccy.contains("\"symbol\":\"ACME\",\"description\":\"Acme Manufacturing Corp\",\"instrument\":\"Stocks\",\"sector\":\"Financials\",\"currency\":\"USD\""),
        "U.S. Dollar folded: {ccy}"
    );
    assert!(ccy.contains("\"symbol\":\"ACMX\",\"description\":\"Acme Index ETF\",\"instrument\":\"ETFs\",\"sector\":\"Technology\",\"currency\":\"EUR\""), "code pass-through: {ccy}");
    assert!(
        ccy.contains("\"currency\":\"Denarian Reserve\""),
        "unknown name verbatim: {ccy}"
    );
}

#[test]
fn fixtures_match_vector() {
    let report = report_csvs(
        &[
            &fixture("symbol_pnl_m1a.csv"),
            &fixture("symbol_pnl_m1b.csv"),
        ],
        7,
    );
    let want = std::fs::read_to_string(format!(
        "{}/../../tests/vectors/symbol_pnl.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("vector missing");
    let prefix = "{\"files\":2,\"targets\":{\"symbol-pnl\":";
    let rest = report.strip_prefix(prefix).expect("report shape");
    let end = rest.rfind(",\"meta\":").expect("meta block") - 1;
    assert_eq!(&rest[..end], want.trim_end());
}

#[test]
fn chunk_invariance() {
    let (a, b) = (fixture("symbol_pnl_m1a.csv"), fixture("symbol_pnl_m1b.csv"));
    let whole = report_csvs(&[&a, &b], usize::MAX);
    for size in [1usize, 31, 4096] {
        assert_eq!(report_csvs(&[&a, &b], size), whole, "chunk {size}");
    }
}

// plan 09: flex records carry the row's own identity and the empty-symbol
// `Total (All Assets)` row never reaches records.
#[test]
fn flex_records_carry_identity_and_drop_total_rows() {
    let mut s = Session::open(&["symbol-pnl"]).expect("target exists");
    for part in fixture("flex_full.xml").chunks(11) {
        s.feed(part);
    }
    s.end_file();
    let report = s.report_text();
    assert!(
        report.contains("{\"symbol\":\"AAA\",\"description\":\"AAA\",\"instrument\":\"Options\",\"realized\":1,\"delta_unrealized\":0,\"dividends\":1,\"borrow_fee\":-1,\"all_in\":1,\"frequency\":\"daily\",\"period_from\":\"2024-01-03\",\"period_to\":\"2024-01-03\",\"is_open\":true}"),
        "{report}"
    );
    assert!(
        !report.contains("999"),
        "Total (All Assets) leaked: {report}"
    );
    assert!(!report.contains("\"symbol\":\"\""), "{report}");
    assert!(
        report.contains("Total subtotal rows excluded: 1"),
        "{report}"
    );
}

#[test]
fn pa_dividends_attach_only_to_existing_symbols() {
    let report = report_csvs(&[&fixture("pa_symbol_div_m1.csv")], 7);
    assert!(
        report.contains("\"symbol\":\"ACME\",\"description\":\"Acme Manufacturing Corp\",\"instrument\":\"Stocks\",\"sector\":\"Financials\",\"currency\":\"USD\",\"dividends\":250"),
        "{report}"
    );
    // Dividends rows for symbols outside the Trade Summary join create no record.
    assert!(!report.contains("\"symbol\":\"ACMX\""), "{report}");
    assert!(!report.contains("\"symbol\":\"ACM\""), "{report}");
    // PA identity keys are presence-only: blanks print no key, never null.
    assert!(
        report.contains("{\"symbol\":\"ACMZ\",\"trading\":"),
        "{report}"
    );
    assert!(!report.contains("\"description\":null"), "{report}");
    assert!(!report.contains("\"instrument\":null"), "{report}");
    assert!(!report.contains("\"currency\":null"), "{report}");
}
