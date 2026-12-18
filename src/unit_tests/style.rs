use super::*;

#[test]
fn formats_time_as_date_and_minutes() {
    let timestamp: Timestamp = "2026-12-01T15:02:59.526255Z".parse().unwrap();

    assert_eq!(format_time(timestamp, &TimeZone::UTC), "2026-12-01 15:02");
}

#[test]
fn start_of_day_is_midnight_in_the_given_zone() {
    let date: Date = "2026-11-10".parse().unwrap();
    let denver = jiff::tz::offset(-7).to_time_zone();

    let start = start_of_day(date, &denver).unwrap();

    assert_eq!(start.to_string(), "2026-11-10T07:00:00Z");
}
