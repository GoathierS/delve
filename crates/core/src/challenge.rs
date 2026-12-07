//! The weekly challenge: one dungeon a week, the same for everyone, from Monday 00:00 UTC
//! to the next. Its seed comes from the date alone, so it needs no server.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const HOUR: u64 = 3600;
const DAY: u64 = 24 * HOUR;

/// A week, counted from the one that holds January 1st, 1970, a Thursday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Week(u32);

impl Week {
    /// The week of a time in seconds since 1970, UTC.
    pub fn at(unix: u64) -> Week {
        Week(((unix / DAY + 3) / 7) as u32)
    }

    pub fn current() -> Week {
        Week::at(now())
    }

    pub fn previous(self) -> Week {
        Week(self.0.saturating_sub(1))
    }

    /// The ISO 8601 year and number of the week: a week belongs to the year of its Thursday.
    pub fn year_and_number(self) -> (u32, u32) {
        let mut day = self.0 * 7;
        let mut year = 1970u32;
        loop {
            let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
            let len = if leap { 366 } else { 365 };
            if day < len {
                return (year, day / 7 + 1);
            }
            day -= len;
            year += 1;
        }
    }

    /// The seed of its dungeon, e.g. 202650 for week 50 of 2026.
    pub fn seed(self) -> u64 {
        let (year, number) = self.year_and_number();
        u64::from(year * 100 + number)
    }

    /// How long the week still lasts at a time in seconds since 1970, e.g. "6 d 13 h".
    pub fn time_left(self, unix: u64) -> String {
        let end = (u64::from(self.0) + 1) * 7 * DAY - 3 * DAY;
        let left = end.saturating_sub(unix);
        if left >= DAY {
            format!("{} d {} h", left / DAY, left % DAY / HOUR)
        } else {
            format!("{} h {} min", left / HOUR, left % HOUR / 60)
        }
    }
}

impl std::fmt::Display for Week {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (year, number) = self.year_and_number();
        write!(f, "Week {number} of {year}")
    }
}

/// Seconds since 1970, UTC.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Monday, December 7th, 2026, 00:00 UTC.
    const MONDAY: u64 = 1_796_601_600;

    #[test]
    fn weeks_turn_on_monday_midnight() {
        let week = Week::at(MONDAY);
        assert_eq!(week.year_and_number(), (2026, 50));
        assert_eq!(week.seed(), 202_650);
        assert_eq!(Week::at(MONDAY - 1), week.previous());
        assert_eq!(Week::at(MONDAY + 7 * DAY - 1), week);
        assert_ne!(Week::at(MONDAY + 7 * DAY), week);
    }

    #[test]
    fn years_follow_iso_8601() {
        // January 1st, 2027 is a Friday: still week 53 of 2026.
        assert_eq!(Week::at(MONDAY + 25 * DAY).year_and_number(), (2026, 53));
        // Monday, January 4th starts week 1.
        assert_eq!(Week::at(MONDAY + 28 * DAY).year_and_number(), (2027, 1));
        assert_eq!(Week::at(0).year_and_number(), (1970, 1));
    }

    #[test]
    fn time_left_counts_down_to_the_next_monday() {
        let week = Week::at(MONDAY);
        assert_eq!(week.time_left(MONDAY), "7 d 0 h");
        assert_eq!(week.time_left(MONDAY + 6 * DAY + 90 * 60), "22 h 30 min");
    }
}
