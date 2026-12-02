//! Java `SimpleDateFormat` patterns and time zone IDs. The patterns are
//! the ones the Apigee pages show: MessageLogging's `<DateFormat>`
//! (`reference/policies/message-logging-policy`) and `crypto.dateFormat`
//! (`reference/javascript-object-model#crypto-object-reference`).

use gw_kit::{JavaDateFormat, TimeZone};

/// 2023-07-04T13:42:17.376Z, the moment of the MessageLogging sample.
const JULY_4: i64 = 1_688_478_137_376;

fn format(pattern: &str, millis: i64, zone: &str) -> String {
    let zone = TimeZone::parse(zone).expect("a known zone");
    JavaDateFormat::parse(pattern)
        .unwrap()
        .format(millis, &zone)
}

#[test]
fn the_documented_message_logging_formats() {
    assert_eq!(
        format("yyMMdd-HH:mm:ss.SSS", JULY_4, "UTC"),
        "230704-13:42:17.376"
    );
    let default = "yyyy-MM-dd'T'HH:mm:ss.SSSZ";
    assert_eq!(
        format(default, JULY_4, "UTC"),
        "2023-07-04T13:42:17.376+0000"
    );
}

#[test]
fn the_documented_crypto_date_format_examples() {
    assert_eq!(format("M", JULY_4, "UTC"), "7");
    assert_eq!(
        format("EEE, d MMM yyyy HH:mm:ss Z", JULY_4, "UTC"),
        "Tue, 4 Jul 2023 13:42:17 +0000"
    );
    // In Java, YYYY is the week year and DD the day of the year.
    assert_eq!(
        format("YYYY-MM-DD HH:mm:ss.SSS", JULY_4, "UTC"),
        "2023-07-185 13:42:17.376"
    );
    assert_eq!(
        format("YYYY-MM-DD HH:mm:ss.SSS", JULY_4, "PST"),
        "2023-07-185 06:42:17.376"
    );
}

#[test]
fn names_twelve_hour_clock_and_zone_letters() {
    let pattern = "EEEE d MMMM yy, h:mm a, k K u G z X XX XXX";
    assert_eq!(
        format(pattern, JULY_4, "America/New_York"),
        "Tuesday 4 July 23, 9:42 AM, 9 9 2 AD EDT -04 -0400 -04:00"
    );
    assert_eq!(format("X z", JULY_4, "GMT"), "Z UTC");
    assert_eq!(format("hh a", 0, "UTC"), "12 AM");
    assert_eq!(format("kk", 0, "UTC"), "24");
    assert_eq!(format("S SSS", 5, "UTC"), "5 005");
}

#[test]
fn quoted_text_and_doubled_quotes_are_literal() {
    assert_eq!(
        format("'day' d 'o''clock' ''", JULY_4, "UTC"),
        "day 4 o'clock '"
    );
}

#[test]
fn the_week_year_follows_the_us_week() {
    // Monday 30 December 2024 is in the week of 1 January 2025.
    let dec_30 = 1_735_516_800_000;
    assert_eq!(format("YYYY yyyy", dec_30, "UTC"), "2025 2024");
}

#[test]
fn an_unsupported_letter_is_named() {
    let error = JavaDateFormat::parse("yyyy-ww").unwrap_err();
    assert!(error.contains("`w`"), "{error}");
}

#[test]
fn united_states_daylight_time_starts_and_ends_at_two_in_the_morning() {
    let pacific = TimeZone::parse("PST").unwrap();
    // 2024-03-10T10:00:00Z is 02:00 PST, when clocks move to 03:00 PDT.
    let start = 1_710_064_800;
    assert_eq!(pacific.offset_at(start - 1), -8 * 3600);
    assert_eq!(pacific.offset_at(start), -7 * 3600);
    assert_eq!(pacific.abbreviation(start), "PDT");
    // 2024-11-03T09:00:00Z is 02:00 PDT, when clocks move back to 01:00 PST.
    let end = 1_730_624_400;
    assert_eq!(pacific.offset_at(end - 1), -7 * 3600);
    assert_eq!(pacific.offset_at(end), -8 * 3600);
    assert_eq!(pacific.abbreviation(end), "PST");
}

#[test]
fn zone_ids() {
    let offset = |id: &str| TimeZone::parse(id).map(|zone| zone.offset_at(0));
    assert_eq!(offset("UTC"), Some(0));
    assert_eq!(offset("GMT+05:30"), Some(19_800));
    assert_eq!(offset("GMT-8"), Some(-28_800));
    assert_eq!(offset("GMT+0900"), Some(32_400));
    assert_eq!(offset("EST"), Some(-18_000));
    assert_eq!(offset("MST"), Some(-25_200));
    // A region of the tz database: Paris was at +01:00 on 1970-01-01.
    assert_eq!(offset("Europe/Paris"), Some(3_600));
    assert_eq!(
        TimeZone::parse("GMT+05:30").unwrap().abbreviation(0),
        "GMT+05:30"
    );
}

#[test]
fn a_tz_database_region_gives_its_offset_and_abbreviation_at_that_instant() {
    let format = JavaDateFormat::parse("HH:mm Z z").unwrap();
    let london = TimeZone::parse("Europe/London").unwrap();
    // 2023-07-04T13:42:17Z and 2023-01-07T13:42:17Z.
    assert_eq!(format.format(1_688_478_137_376, &london), "14:42 +0100 BST");
    assert_eq!(format.format(1_673_098_937_376, &london), "13:42 +0000 GMT");
    assert!(TimeZone::parse("Nowhere/Atlantis").is_none());
}
