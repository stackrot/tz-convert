use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::{AmbiguousOffset, TimeZone};

pub fn parse(value: &str) -> Result<DateTime, String> {
    let value = value.trim();
    // %Y also takes signed and shorter years, so 26 would mean the year 0026.
    let year = value.split('-').next().unwrap_or_default();
    let four_digits = year.len() == 4 && year.bytes().all(|byte| byte.is_ascii_digit());

    DateTime::strptime("%Y-%m-%d %H:%M", value)
        .ok()
        .filter(|_| four_digits)
        .ok_or_else(|| "Invalid time. Please use YYYY-MM-DD HH:MM.".into())
}

pub fn resolve(timezone: &TimeZone, time: DateTime) -> Result<Timestamp, String> {
    match timezone.to_ambiguous_timestamp(time).offset() {
        AmbiguousOffset::Unambiguous { offset } => offset
            .to_timestamp(time)
            .map_err(|_| "This time is outside the supported range.".into()),
        AmbiguousOffset::Gap { .. } => {
            Err("This time does not exist in the source timezone.".into())
        }
        AmbiguousOffset::Fold { before, after } => Err(format!(
            "This time occurs twice in the source timezone (UTC offsets {before} and {after}). Choose an unambiguous time."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(value: &str) -> DateTime {
        DateTime::strptime("%Y-%m-%d %H:%M", value).unwrap()
    }

    fn zone(name: &str) -> TimeZone {
        TimeZone::get(name).unwrap()
    }

    #[test]
    fn rejects_instants_outside_the_supported_range() {
        let error = resolve(&zone("Pacific/Kiritimati"), parse("-9999-01-01 00:00"));
        assert!(error.unwrap_err().contains("outside the supported range"));
    }

    #[test]
    fn validates_calendar_dates() {
        for value in [
            "tomorrow",
            "2026-02-30 12:00",
            "2026-01-01 24:00",
            "26-07-15 12:00",
            "-2026-07-15 12:00",
            "+2026-07-15 12:00",
        ] {
            assert!(super::parse(value).is_err(), "{value}");
        }
        assert!(super::parse("2024-02-29 00:00").is_ok());
    }
}
