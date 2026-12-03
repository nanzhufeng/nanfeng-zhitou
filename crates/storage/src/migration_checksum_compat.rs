//! Exact, audited newline variants shipped in Windows-built Android release
//! 5a0dcf89bdda6caf8ad3756db66746f274104e93f54735dd8d4d6f92801e6294.
//! Only these pairs are equivalent; never normalize arbitrary SQL or stored history.
//! Evidence/newline positions: tests/fixtures/windows_release_migrations.json.

pub(crate) fn matches_released_variant(expected: &str, recorded: &str) -> bool {
    RELEASED_PAIRS.iter().any(|(lf, released)| {
        (expected == *lf && recorded == *released) || (expected == *released && recorded == *lf)
    })
}

const RELEASED_PAIRS: &[(&str, &str)] = &[
    // Actual composed financial migration 28: identity independent fund settlement cash bindings
    (
        "7d3284009eae678f684602374e2f06c3b9de529ffa20596c0368dfb0a595e079",
        "aefa1b0f27f8eab58d7c032f783a695e069165b73e171933c03f77ba11249f66",
    ),
    // Actual composed financial migration 39: identity corporate return sources
    (
        "066d40b4ff5251120f52e52437e924f246018f72ba8743bbcf7136ad0e32c0f2",
        "777e99046630dcbce17b196083bdabaa3a09410a60d54328a0f08dd4b5412374",
    ),
    // cash_source_bindings.sql
    (
        "6f293addcf73e513b249019057406fb67c5ac43c1bb076b319f082d2158bdbec",
        "10e52a0991202bbdf78cf91bb6c08f362a10140f9fbf63075d13fb73723d7c21",
    ),
    // corporate_actions.sql
    (
        "f3bddf04c86bb52863846c8826b0b3e1a2143f1c6a620706f9fe14df9bad83bd",
        "4b5117da589e4a70125f8049e33df1f5bcc840810bfd5887b62d5da389883131",
    ),
    // corporate_return_sources.sql
    (
        "de35d21a70db1d62c3be2ec2613c38b8e360a2e141143211d51164135e8ef3a0",
        "efd2ca9ab162784c534d92aa77b8f682723830793df82f22bf06f502ea42a69d",
    ),
    // declared_cash_balances.sql
    (
        "6630d78485612a4cf1300c2e986578d45978ac587c192121472f4df56a336027",
        "43bf48f38c11db10a5d39539c164f4a0eb52c230873fa1e4804734dbb754b85b",
    ),
    // financial_files.sql
    (
        "3f09708100944ee03ba32b66ebc0704cc679ffd39aef1c90998735bd8aa5f023",
        "ee01e3f524565504b31beac93b7f51d7f9db393d15ebcfe3641e2af3e5d41e47",
    ),
    // financial_summary.sql
    (
        "b0404baa76fd2bc2d4d398c272d5b61683a12ad1cb9829ddadfb03ab7a76a5ec",
        "7195a9b23082a95f9be9d52e9df63792e9a5dfbe39532a017ecdd2d246ce9310",
    ),
    // fund_order_terminations.sql
    (
        "9ef3cd567a6e0cbf38da82c8a667ec2edd17506c0afa2540527c9794b4df6a77",
        "9701d77e2478b3221959f659d1726379931edc7bd5ac79b12e72cef03409611c",
    ),
    // fund_settlements.sql
    (
        "5a71241653ee55554e7f595410d55de1fed72f1d5a2f929a0b9d250f93c03325",
        "e3597708affd19bb9a4870fa26703b9733f4352b278dc6f3144736ec45a168fb",
    ),
    // fund_statement_snapshots.sql
    (
        "d0585d4e6b6864292da77dfb102604938cb60abbe3de153be2aaf97e6e61b1ae",
        "19830016203f46848ce05e702bd217d5545ea3e9acc469143f765d49922985cd",
    ),
    // fx_rates.sql
    (
        "da8cc5cc4c1bb1cd9c19ce367a918373d3a0139e32c78f2cf95ecc3a73e4eea9",
        "b80f3d79653050c9a9962089a8027017f7def1c9c2fdf894138d9d56c64600ee",
    ),
    // holding_checks.sql
    (
        "3753634cd2d35f0b0d155ea295d6f2a839a5b9330d04513d4d8d558b9e5e0bca",
        "70b882030b6debde8128f487071e8ef6b410c50557a723de901e0e240417e85d",
    ),
    // identity_fund_orders.sql
    (
        "260c8faa253f1bf9623cd3262cb8a325c483e1e5b96d2835ebd826d350b280fa",
        "647d7ef20894985321a56d7201b35f6d0c3e3ed302daa9ee1cd849f387eabfae",
    ),
    // identity_funds.sql
    (
        "e38fe8155f3dc8164ee20f92258871857d6983152f39a94292594893a4d6d7a8",
        "ddf16855a3722997c6e02a8fb62eb19b607aaf04baf69edc4860443bdf42404c",
    ),
    // market_prices.sql
    (
        "87821e91c68c71770538458fa027d78f6d86b0b221e98370dfacdbfcac0aaa7f",
        "c2504048691334b889c6c04c32cb216698f3525905ced69c9f6a96a481ce973c",
    ),
    // market_review.sql
    (
        "3f0caab809e205e782d919793789d6fa4c8f8cebe59966923034fc973164cb61",
        "10952ea418a2489c00cba67d85e971332a8e8ad8a6a99978e8a59a4fab6ca226",
    ),
    // market_sessions.sql
    (
        "46368ba23d787faba6e72ca00101a44635c20c70b3a670076424fd5b782469f2",
        "fd3f06fcb7f1e64bfa391920e678a49af883da18d5166b452c45fc554766aecc",
    ),
    // ordinary_estimates.sql
    (
        "10ac4408479440c1e7883f6df8086bd9b5b75582cf3f6b7dea4816a9fb5e6c1c",
        "1700f763d757bfa98a57e50a4c9ff072886ecdbea6a94e7fb2f31cd65659569b",
    ),
    // portfolio_returns/scoped.sql
    (
        "fa660add4cd74de68262ca6ce06695746aa62c8bd88dc4aa221621c80f77af36",
        "ccc42ad108dfc97e209820aec02ef3b5fad9aeee7d901099fe102ecb158a1d90",
    ),
    // research/meeting_calendar_lifecycle.sql
    (
        "48f553b5629110849fd8e5c7491a5f25dc06ab5290b91c06c52aeb496d490a48",
        "24cb703fca4ea50fd44d041c59b769bb630a718c6def6d2715a334b77a3117a3",
    ),
    // research/sell_followup_lifecycle.sql
    (
        "05767cae4ae83346470e320f5cef91248895b491a5727623393e30ddc605d6c5",
        "72d66c7c1e5fe2c8bb30240e726bc8609795d8da114a637f1a5ba151641fa5a3",
    ),
    // sync_notes.sql
    (
        "5b5b4d3cdcba4a3b23345ae32a0209986db9164c4307b4c092adbfe0ff03b4ac",
        "ad1932be2a5e8349c9351e6a42d4d540a96c7d070c3152f266d6fedaa06e91e9",
    ),
    // trade_executions.sql
    (
        "89b43422d28c08a1c9f1ec8c78445542d8cb00a9e93a14596c72ba31ceb46300",
        "bdc50ad82d2aca97e4269afc4a210117a71d3e3861458fc0c9c0ab233ea8c622",
    ),
];
