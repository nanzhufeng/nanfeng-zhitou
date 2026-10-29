use nanfeng_core::market_sessions::iana_market_date_at;

#[test]
fn major_market_zones_derive_exact_local_date_and_non_integer_hour_offsets_offline() {
    let instant = 1_780_272_000_000; // 2026-06-01T00:00:00Z
    for (zone, date, offset) in [
        ("UTC", "2026-06-01", 0),
        ("America/New_York", "2026-05-31", -240),
        ("America/Chicago", "2026-05-31", -300),
        ("America/Toronto", "2026-05-31", -240),
        ("America/Mexico_City", "2026-05-31", -360),
        ("America/Sao_Paulo", "2026-05-31", -180),
        ("Europe/London", "2026-06-01", 60),
        ("Europe/Paris", "2026-06-01", 120),
        ("Europe/Zurich", "2026-06-01", 120),
        ("Africa/Johannesburg", "2026-06-01", 120),
        ("Asia/Dubai", "2026-06-01", 240),
        ("Asia/Kolkata", "2026-06-01", 330),
        ("Asia/Shanghai", "2026-06-01", 480),
        ("Asia/Hong_Kong", "2026-06-01", 480),
        ("Asia/Singapore", "2026-06-01", 480),
        ("Asia/Tokyo", "2026-06-01", 540),
        ("Asia/Seoul", "2026-06-01", 540),
        ("Australia/Sydney", "2026-06-01", 600),
        ("Pacific/Auckland", "2026-06-01", 720),
    ] {
        assert_eq!(
            iana_market_date_at(instant, zone).unwrap(),
            (date.into(), offset),
            "{zone}"
        );
    }
}
