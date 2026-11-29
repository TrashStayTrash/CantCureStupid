use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: i64 = 86_400;

/// (year, month 1-12, day 1-31) in UTC of a unix timestamp in seconds.
pub fn civil_date_from_unix_seconds(unix_seconds: i64) -> (i32, u32, u32) {
    // Days-since-epoch to civil date (Howard Hinnant's algorithm).
    let days_since_epoch = unix_seconds.div_euclid(SECONDS_PER_DAY) + 719_468;
    let era = days_since_epoch.div_euclid(146_097);
    let day_of_era = days_since_epoch.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year as i32, month as u32, day as u32)
}

pub fn current_unix_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0)
}

/// `YYYY-MM-DD` of a unix timestamp in seconds.
pub fn day_text_from_unix_seconds(unix_seconds: i64) -> String {
    let (year, month, day) = civil_date_from_unix_seconds(unix_seconds);
    format!("{year:04}-{month:02}-{day:02}")
}

/// `YYYY-MM` of a unix timestamp in seconds.
pub fn month_text_from_unix_seconds(unix_seconds: i64) -> String {
    let (year, month, _) = civil_date_from_unix_seconds(unix_seconds);
    format!("{year:04}-{month:02}")
}

/// (year, month) of a text starting with `YYYY-MM` (`YYYY-MM` or `YYYY-MM-DD`).
pub fn year_month_from_text(date_text: &str) -> Option<(i32, u32)> {
    let year = date_text.get(0..4)?.parse().ok()?;
    let month: u32 = date_text.get(5..7)?.parse().ok()?;
    (1..=12).contains(&month).then_some((year, month))
}

/// Every (year, month) from `first_year_month` up to and including `last_year_month`.
pub fn months_between(
    first_year_month: (i32, u32),
    last_year_month: (i32, u32),
) -> Vec<(i32, u32)> {
    (first_year_month.0..=last_year_month.0)
        .flat_map(|year| (1..=12).map(move |month| (year, month)))
        .filter(|&year_month| year_month >= first_year_month && year_month <= last_year_month)
        .collect()
}
