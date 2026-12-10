use chrono::{DateTime, Duration, Utc};
use factory_core::infrastructure::shared::clock::Clock;

/// `just now`, `18m ago`, `3h ago`, `yesterday`, `4d ago`, `Dec 2`.
pub fn ago(at: DateTime<Utc>, clock: &dyn Clock) -> String {
    let now = clock.now();
    let seconds = (now - at).num_seconds();
    if seconds < 60 {
        return "just now".to_string();
    }
    if seconds < 3600 {
        return format!("{}m ago", seconds / 60);
    }
    let today = clock.start_of_today();
    if at >= today {
        return format!("{}h ago", seconds / 3600);
    }
    if at >= today - Duration::days(1) {
        return "yesterday".to_string();
    }
    if seconds < 7 * 86_400 {
        return format!("{}d ago", seconds / 86_400);
    }
    at.format("%b %-d").to_string()
}

/// `<1m`, `18m`, `3h`, `2d`.
pub fn span(seconds: i64) -> String {
    match seconds {
        ..60 => "<1m".to_string(),
        60..3600 => format!("{}m", seconds / 60),
        3600..86_400 => format!("{}h", seconds / 3600),
        _ => format!("{}d", seconds / 86_400),
    }
}

/// A moment as the API writes it: RFC 3339.
pub fn parse(at: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(at)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_core::infrastructure::shared::clock::FixedClock;

    #[test]
    fn it_should_say_minutes_and_hours_ago() {
        let said = [
            ago_from("2026-12-09T11:59:30Z"),
            ago_from("2026-12-09T11:55:00Z"),
            ago_from("2026-12-09T09:00:00Z"),
        ];

        assert_eq!(said, ["just now", "5m ago", "3h ago"]);
    }

    #[test]
    fn it_should_say_yesterday() {
        assert_eq!(ago_from("2026-12-08T10:00:00Z"), "yesterday");
    }

    #[test]
    fn it_should_say_days_ago_within_a_week() {
        assert_eq!(ago_from("2026-12-05T10:00:00Z"), "4d ago");
    }

    #[test]
    fn it_should_give_the_date_after_a_week() {
        assert_eq!(ago_from("2026-12-02T10:00:00Z"), "Dec 2");
    }

    #[test]
    fn it_should_switch_unit_exactly_at_a_minute_an_hour_and_a_week() {
        let said = [
            ago_from("2026-12-09T11:59:00Z"),
            ago_from("2026-12-09T11:00:00Z"),
            ago_from("2026-12-02T12:00:00Z"),
        ];

        assert_eq!(said, ["1m ago", "1h ago", "Dec 2"]);
    }

    #[test]
    fn it_should_give_short_spans() {
        let spans = [0, 59, 60, 18 * 60, 3 * 3600, 2 * 86_400].map(span);

        assert_eq!(spans, ["<1m", "<1m", "1m", "18m", "3h", "2d"]);
    }

    fn clock() -> FixedClock {
        // Noon on 2026-12-09.
        FixedClock::new(parse("2026-12-09T12:00:00Z").unwrap())
    }

    fn ago_from(at: &str) -> String {
        ago(parse(at).unwrap(), &clock())
    }
}
