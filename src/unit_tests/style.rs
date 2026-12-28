use super::*;

#[test]
fn formats_a_timestamp_as_a_date() {
    let timestamp: Timestamp = "2026-12-01T15:02:59.526255Z".parse().unwrap();

    assert_eq!(format_date(timestamp, &TimeZone::UTC), "2026-12-01");
}

#[test]
fn format_date_uses_the_day_in_the_given_zone() {
    let timestamp: Timestamp = "2026-12-02T03:00:00Z".parse().unwrap();
    let denver = jiff::tz::offset(-7).to_time_zone();

    assert_eq!(format_date(timestamp, &denver), "2026-12-01");
}

#[test]
fn start_of_day_is_midnight_in_the_given_zone() {
    let date: Date = "2026-11-10".parse().unwrap();
    let denver = jiff::tz::offset(-7).to_time_zone();

    let start = start_of_day(date, &denver).unwrap();

    assert_eq!(start.to_string(), "2026-11-10T07:00:00Z");
}

#[test]
fn format_dollars_always_shows_two_decimals() {
    assert_eq!(format_dollars("75").unwrap(), "$75.00");
    assert_eq!(format_dollars("200.50").unwrap(), "$200.50");
    assert_eq!(format_dollars("0.5").unwrap(), "$0.50");
}

#[test]
fn format_dollars_rounds_to_the_nearest_cent() {
    assert_eq!(format_dollars("49.9987").unwrap(), "$50.00");
}

#[test]
fn format_dollars_rejects_text_that_is_not_a_number() {
    let err = format_dollars("abc").err().unwrap();

    assert_eq!(err.to_string(), "invalid dollar amount: abc");
}

#[test]
fn formats_price_with_two_decimals() {
    assert_eq!(format_price("153.7275").unwrap(), "$153.73");
    assert_eq!(format_price("4").unwrap(), "$4.00");
}

#[test]
fn rejects_a_price_that_is_not_a_number() {
    let err = format_price("abc").err().unwrap();

    assert!(err.to_string().contains("invalid price: abc"));
}

#[test]
fn format_price_keeps_small_prices_readable() {
    assert_eq!(format_price("0.00002").unwrap(), "$0.000020");
}

#[test]
fn format_price_uses_two_decimals_from_one_dollar_up() {
    assert_eq!(format_price("1").unwrap(), "$1.00");
    assert_eq!(format_price("60000").unwrap(), "$60,000.00");
}

#[test]
fn format_dollars_separates_thousands() {
    assert_eq!(format_dollars("999.99").unwrap(), "$999.99");
    assert_eq!(format_dollars("61250").unwrap(), "$61,250.00");
    assert_eq!(format_dollars("1234567.891").unwrap(), "$1,234,567.89");
}

#[test]
fn format_dollars_separates_after_rounding() {
    assert_eq!(format_dollars("999.999").unwrap(), "$1,000.00");
}

#[test]
fn add_separators_groups_digits_in_threes() {
    assert_eq!(add_separators("999"), "999");
    assert_eq!(add_separators("61250"), "61,250");
    assert_eq!(add_separators("1234567"), "1,234,567");
}

#[test]
fn format_dollars_puts_the_minus_sign_first() {
    assert_eq!(format_dollars("-123.45").unwrap(), "-$123.45");
    assert_eq!(format_dollars("-1234.5").unwrap(), "-$1,234.50");
}
