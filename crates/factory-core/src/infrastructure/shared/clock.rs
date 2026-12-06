use chrono::{DateTime, Local, NaiveTime, TimeZone, Utc};

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
    /// The first moment of the current day: local midnight for the system
    /// clock, UTC midnight of `now` for the test clocks.
    fn start_of_today(&self) -> DateTime<Utc>;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }

    fn start_of_today(&self) -> DateTime<Utc> {
        let midnight = Local::now().date_naive().and_time(NaiveTime::MIN);
        // A midnight skipped by a clock change starts the day an hour later.
        Local
            .from_local_datetime(&midnight)
            .earliest()
            .or_else(|| {
                Local
                    .from_local_datetime(&(midnight + chrono::Duration::hours(1)))
                    .earliest()
            })
            .map_or_else(
                || utc_midnight(Utc::now()),
                |start| start.with_timezone(&Utc),
            )
    }
}

fn utc_midnight(now: DateTime<Utc>) -> DateTime<Utc> {
    now.date_naive().and_time(NaiveTime::MIN).and_utc()
}

#[cfg(any(test, feature = "test-support"))]
pub struct FixedClock(DateTime<Utc>);

#[cfg(any(test, feature = "test-support"))]
impl FixedClock {
    pub fn new(now: DateTime<Utc>) -> Self {
        Self(now)
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }

    fn start_of_today(&self) -> DateTime<Utc> {
        utc_midnight(self.0)
    }
}

/// A clock a test moves on by hand.
#[cfg(any(test, feature = "test-support"))]
pub struct MovingClock(std::sync::Mutex<DateTime<Utc>>);

#[cfg(any(test, feature = "test-support"))]
impl MovingClock {
    pub fn new(now: DateTime<Utc>) -> Self {
        Self(std::sync::Mutex::new(now))
    }

    pub fn advance(&self, by: chrono::Duration) {
        let mut now = self.0.lock().unwrap();
        *now += by;
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Clock for MovingClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }

    fn start_of_today(&self) -> DateTime<Utc> {
        utc_midnight(self.now())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_start_today_at_midnight_of_the_fixed_time() {
        let now = DateTime::parse_from_rfc3339("2026-03-05T17:45:10Z")
            .unwrap()
            .with_timezone(&Utc);

        let starts = [
            FixedClock::new(now).start_of_today(),
            MovingClock::new(now).start_of_today(),
        ];

        let midnight = DateTime::parse_from_rfc3339("2026-03-05T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        assert_eq!(starts, [midnight, midnight]);
    }
}
