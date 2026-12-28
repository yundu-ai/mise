//! Dependency-free Gregorian calendar arithmetic used by [`super::MonthCalendar`].

/// A calendar date as `(year, month 1..=12, day 1..=31)`.
pub type YearMonthDay = (i32, u32, u32);

/// First column of a month grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Weekday {
    /// ISO weeks (Monday first).
    #[default]
    Monday,
    /// US-style weeks (Sunday first).
    Sunday,
}

/// One cell of a fixed 6 × 7 month grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarCell {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    /// `false` for leading / trailing days of the neighbouring months.
    pub in_month: bool,
}

impl CalendarCell {
    /// The cell as a `(year, month, day)` tuple.
    pub fn date(&self) -> YearMonthDay {
        (self.year, self.month, self.day)
    }
}

/// Gregorian leap-year rule.
pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Days in `month` (clamped into `1..=12`).
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month.clamp(1, 12) {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Weekday of a date with Monday = `0` … Sunday = `6` (Sakamoto's method).
pub fn weekday_of(year: i32, month: u32, day: u32) -> u32 {
    const T: [i64; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let m = month.clamp(1, 12);
    let y = i64::from(year) - i64::from(m < 3);
    let sunday_based = (y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        + T[(m - 1) as usize]
        + i64::from(day))
    .rem_euclid(7);
    ((sunday_based + 6) % 7) as u32
}

/// `(year, month)` shifted by `delta` months.
pub fn shift_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let index = i64::from(year) * 12 + i64::from(month.clamp(1, 12) - 1) + i64::from(delta);
    (index.div_euclid(12) as i32, index.rem_euclid(12) as u32 + 1)
}

/// Date `days` days after (or before, when negative) `date`.
pub fn add_days(date: YearMonthDay, days: i32) -> YearMonthDay {
    let (mut y, mut m, d) = date;
    m = m.clamp(1, 12);
    let mut d = i64::from(d.clamp(1, days_in_month(y, m))) + i64::from(days);
    while d < 1 {
        (y, m) = shift_month(y, m, -1);
        d += i64::from(days_in_month(y, m));
    }
    while d > i64::from(days_in_month(y, m)) {
        d -= i64::from(days_in_month(y, m));
        (y, m) = shift_month(y, m, 1);
    }
    (y, m, d as u32)
}

/// 42 cells (6 weeks × 7 days) covering `month`, padded with neighbouring-month days.
pub fn month_grid(year: i32, month: u32, week_start: Weekday) -> Vec<CalendarCell> {
    let month = month.clamp(1, 12);
    let first = weekday_of(year, month, 1);
    let leading = match week_start {
        Weekday::Monday => first,
        Weekday::Sunday => (first + 1) % 7,
    };
    let start = add_days((year, month, 1), -(leading as i32));
    (0..42)
        .map(|i| {
            let (y, m, d) = add_days(start, i);
            CalendarCell {
                year: y,
                month: m,
                day: d,
                in_month: y == year && m == month,
            }
        })
        .collect()
}

/// English month name for `month` (`1..=12`).
pub fn month_name(month: u32) -> &'static str {
    const NAMES: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    NAMES[(month.clamp(1, 12) - 1) as usize]
}
