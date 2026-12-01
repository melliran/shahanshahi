//! Civil Shahanshahi date (year, month, day) with validation per [`SPEC.md`](https://github.com/melliran/shahanshahi/blob/main/SPEC.md).

use crate::convert;
use crate::gregorian::{GregorianDate, GregorianDateError};
use crate::leap::days_in_shahanshahi_month;
use core::fmt;

/// First civil day of the default **legal Shahanshahi era** (inclusive), per SPEC.md § Era of applicability.
pub const LEGAL_ERA_START_YEAR: i32 = 2535;
pub const LEGAL_ERA_START_MONTH: u8 = 1;
pub const LEGAL_ERA_START_DAY: u8 = 1;

/// Conservative inclusive **last** civil day in this crate’s default policy: **10 Shahrivar 2537**, as cited in
/// SPEC.md until the repealing instrument pins the exact last Shahanshahi-labelled day.
pub const LEGAL_ERA_END_YEAR: i32 = 2537;
pub const LEGAL_ERA_END_MONTH: u8 = 6;
pub const LEGAL_ERA_END_DAY: u8 = 10;

/// A valid civil date in the Shahanshahi (Imperial Iranian) calendar: **1 = Farvardin … 12 = Esfand**,
/// with month lengths from the 1925 solar civil law (SPEC.md § Months). Leap **Esfand** uses **Mode A**
/// (33-year arithmetic) on the underlying Hijri Shamsi year `Y_H = Y_S − 1180`.
///
/// # Legal era (default constructor)
///
/// [`ShahanshahiDate::try_new`] accepts only dates in the **inclusive** window
/// [`LEGAL_ERA_START_YEAR`]/[`LEGAL_ERA_START_MONTH`]/[`LEGAL_ERA_START_DAY`]
/// through [`LEGAL_ERA_END_YEAR`]/[`LEGAL_ERA_END_MONTH`]/[`LEGAL_ERA_END_DAY`], matching SPEC.md’s
/// default crate policy (reject civil dates outside the documented Pahlavi Shahanshahi numbering window).
///
/// # Errors
///
/// Invalid month, impossible day-of-month, or (for `try_new`) a calendar-valid date outside that window
/// yield [`ShahanshahiDateError`].
///
/// # Proleptic labelling
///
/// With the **`proleptic`** Cargo feature, [`ShahanshahiDate::try_new_proleptic`] validates the same
/// month grid and leap rule but **does not** enforce the legal era. Such dates are not historically
/// authorized as civil Shahanshahi outside the era (SPEC.md § Proleptic use).
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ShahanshahiDate {
    year: i32,
    month: u8,
    day: u8,
}

/// Why a [`ShahanshahiDate`] could not be constructed.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShahanshahiDateError {
    /// `month` is not in `1..=12`.
    MonthOutOfRange { month: u8 },
    /// `day` is not valid for this year and month (after leap resolution for Esfand).
    DayOutOfRange {
        year: i32,
        month: u8,
        day: u8,
        max_day: u8,
    },
    /// Calendar-valid date outside the default legal era ([`ShahanshahiDate::try_new`] only).
    OutOfLegalEra { year: i32, month: u8, day: u8 },
    /// Proleptic Gregorian components could not be built (e.g. chrono / `time` interop).
    InvalidGregorianDate(GregorianDateError),
}

impl fmt::Display for ShahanshahiDateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MonthOutOfRange { month } => {
                write!(f, "month {month} is not in the range 1..=12 (Farvardin..=Esfand)")
            }
            Self::DayOutOfRange {
                year,
                month,
                day,
                max_day,
            } => write!(
                f,
                "day {day} is invalid for Shahanshahi {year}-{month:02} (max day {max_day})",
            ),
            Self::OutOfLegalEra {
                year,
                month,
                day,
            } => write!(
                f,
                "date {year}-{month:02}-{day:02} is outside the default legal Shahanshahi civil era \
                 (inclusive {sy}-{sm:02}-{sd:02} ..= {ey}-{em:02}-{ed:02}; see SPEC.md and crate docs)",
                sy = LEGAL_ERA_START_YEAR,
                sm = LEGAL_ERA_START_MONTH,
                sd = LEGAL_ERA_START_DAY,
                ey = LEGAL_ERA_END_YEAR,
                em = LEGAL_ERA_END_MONTH,
                ed = LEGAL_ERA_END_DAY,
            ),
            Self::InvalidGregorianDate(err) => {
                write!(f, "invalid Gregorian date from interop: {err}")
            }
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ShahanshahiDateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidGregorianDate(err) => Some(err),
            _ => None,
        }
    }
}

impl From<GregorianDateError> for ShahanshahiDateError {
    fn from(err: GregorianDateError) -> Self {
        Self::InvalidGregorianDate(err)
    }
}

impl fmt::Display for ShahanshahiDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.year < 0 {
            write!(f, "-{:04}-{:02}-{:02}", -self.year, self.month, self.day)
        } else {
            write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
        }
    }
}

impl ShahanshahiDate {
    /// Constructs a date **within the default legal Shahanshahi civil era** only.
    pub fn try_new(year: i32, month: u8, day: u8) -> Result<Self, ShahanshahiDateError> {
        Self::validate_ymd(year, month, day)?;
        if !is_within_legal_era(year, month, day) {
            return Err(ShahanshahiDateError::OutOfLegalEra { year, month, day });
        }
        Ok(Self { year, month, day })
    }

    /// Like [`try_new`](Self::try_new), but allows any year that still fits the 1925 month grid and Mode A leap rule.
    ///
    /// Enable Cargo feature **`proleptic`**. Dates outside the legal era are conventional only (SPEC.md).
    #[cfg(feature = "proleptic")]
    pub fn try_new_proleptic(year: i32, month: u8, day: u8) -> Result<Self, ShahanshahiDateError> {
        Self::validate_ymd(year, month, day)?;
        Ok(Self { year, month, day })
    }

    fn validate_ymd(year: i32, month: u8, day: u8) -> Result<(), ShahanshahiDateError> {
        if !(1..=12).contains(&month) {
            return Err(ShahanshahiDateError::MonthOutOfRange { month });
        }
        let max_day = days_in_month(year, month);
        if !(1..=max_day).contains(&day) {
            return Err(ShahanshahiDateError::DayOutOfRange {
                year,
                month,
                day,
                max_day,
            });
        }
        Ok(())
    }

    #[inline]
    pub const fn year(self) -> i32 {
        self.year
    }

    #[inline]
    pub const fn month(self) -> u8 {
        self.month
    }

    #[inline]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Returns the day of the week for this date.
    ///
    /// Computed via the Rata Die that drives conversion, so there is no extra algorithm cost.
    /// Saturday is the first day of the Iranian civil week.
    pub fn weekday(self) -> crate::Weekday {
        let g = self.to_gregorian();
        let rd = crate::rata_die::gregorian_to_rata_die(g.year(), g.month(), g.day());
        crate::weekday::weekday_from_rata_die(rd)
    }

    /// Formats this date using a strftime-style format string with ASCII romanized names
    /// and Western digits. Equivalent to `format_localized(fmt, Locale::En)`.
    ///
    /// See [`format_localized`](Self::format_localized) for the full specifier table and
    /// Persian-locale output.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use shahanshahi::ShahanshahiDate;
    /// let d = ShahanshahiDate::try_new(2535, 1, 1).unwrap();
    /// assert_eq!(d.format("%d %B %Y"), "01 Farvardin 2535");
    /// assert_eq!(d.format("%Y/%m/%d"), "2535/01/01");
    /// ```
    #[cfg(feature = "std")]
    pub fn format(&self, fmt: &str) -> String {
        self.format_localized(fmt, crate::Locale::En)
    }

    /// Formats this date using a strftime-style format string and the given [`Locale`](crate::Locale).
    ///
    /// | Specifier | `Locale::En` | `Locale::Fa` |
    /// |-----------|-------------|-------------|
    /// | `%Y` | `2535` | `۲۵۳۵` |
    /// | `%m` | `01` | `۰۱` |
    /// | `%d` | `01` | `۰۱` |
    /// | `%B` | `Farvardin` | `فروردین` |
    /// | `%b` | `Far` | `Far` |
    /// | `%A` | `Shanbeh` | `شنبه` |
    /// | `%%` | `%` | `%` |
    ///
    /// `Locale::Fa` converts all output digits to Persian numerals (U+06F0–U+06F9).
    /// Unknown specifiers are passed through unchanged.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use shahanshahi::{ShahanshahiDate, Locale};
    /// let d = ShahanshahiDate::try_new(2535, 1, 1).unwrap();
    /// assert_eq!(d.format_localized("%d %B %Y", Locale::Fa), "۰۱ فروردین ۲۵۳۵");
    /// assert_eq!(d.format_localized("%A، %d %B %Y", Locale::Fa), "یکشنبه، ۰۱ فروردین ۲۵۳۵");
    /// ```
    #[cfg(feature = "std")]
    pub fn format_localized(&self, fmt: &str, locale: crate::Locale) -> String {
        let weekday = self.weekday();
        crate::format::format_shahanshahi(self.year, self.month, self.day, weekday, fmt, locale)
    }

    /// Returns the date `days` civil days after this one, or `None` if the result falls outside the
    /// default **legal Shahanshahi civil era** (same window as [`try_new`](Self::try_new)).
    ///
    /// `days` may be negative (moves backwards). Arithmetic runs on the same anchor day count as
    /// conversion, so there is no round-trip through Gregorian.
    ///
    /// The era check applies only to the **result**. A start date built with `try_new_proleptic`
    /// outside the era gives `None` unless the shift lands inside the era (so `days == 0` gives
    /// `None`); use `checked_add_days_proleptic` (Cargo feature **`proleptic`**) to stay outside it.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use shahanshahi::ShahanshahiDate;
    /// let d = ShahanshahiDate::try_new(2535, 6, 31).unwrap();
    /// assert_eq!(d.checked_add_days(1), ShahanshahiDate::try_new(2535, 7, 1).ok());
    /// assert_eq!(d.checked_add_days(-31), ShahanshahiDate::try_new(2535, 5, 31).ok());
    ///
    /// // Past the last day of the legal era (10 Shahrivar 2537).
    /// let last = ShahanshahiDate::try_new(2537, 6, 10).unwrap();
    /// assert_eq!(last.checked_add_days(1), None);
    /// ```
    pub fn checked_add_days(self, days: i32) -> Option<Self> {
        self.shift_within_legal_era(i64::from(days))
    }

    /// Returns the date `days` civil days before this one, or `None` if the result falls outside
    /// the default **legal Shahanshahi civil era**.
    ///
    /// Equivalent to [`checked_add_days`](Self::checked_add_days) with `-days`; negative `days`
    /// moves forwards. The same era caveat applies.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use shahanshahi::ShahanshahiDate;
    /// let d = ShahanshahiDate::try_new(2536, 1, 1).unwrap();
    /// assert_eq!(d.checked_sub_days(1), ShahanshahiDate::try_new(2535, 12, 29).ok());
    ///
    /// // Before the first day of the legal era (1 Farvardin 2535).
    /// let first = ShahanshahiDate::try_new(2535, 1, 1).unwrap();
    /// assert_eq!(first.checked_sub_days(1), None);
    /// ```
    pub fn checked_sub_days(self, days: i32) -> Option<Self> {
        self.shift_within_legal_era(-i64::from(days))
    }

    /// Like [`checked_add_days`](Self::checked_add_days), but does not enforce the legal era: the
    /// result only has to fit the 1925 month grid and Mode A leap rule (SPEC.md § Proleptic use).
    ///
    /// Currently always returns `Some`; the `Option` leaves room to report year overflow.
    ///
    /// Enable Cargo feature **`proleptic`**.
    ///
    /// # Panics
    ///
    /// Like [`to_gregorian`](Self::to_gregorian), the calendar walk is linear in the number of
    /// years between 2535 and the dates involved. A result whose year does not fit in `i32` is
    /// unsupported: it panics on overflow in debug builds.
    #[cfg(feature = "proleptic")]
    pub fn checked_add_days_proleptic(self, days: i32) -> Option<Self> {
        self.shift_proleptic(i64::from(days))
    }

    /// Like [`checked_sub_days`](Self::checked_sub_days), but does not enforce the legal era.
    ///
    /// Currently always returns `Some`. Enable Cargo feature **`proleptic`**.
    ///
    /// # Panics
    ///
    /// Same as [`checked_add_days_proleptic`](Self::checked_add_days_proleptic).
    #[cfg(feature = "proleptic")]
    pub fn checked_sub_days_proleptic(self, days: i32) -> Option<Self> {
        self.shift_proleptic(-i64::from(days))
    }

    /// Returns the number of civil days from `other` to `self`: positive if `self` is later,
    /// negative if earlier, `0` if equal.
    ///
    /// Computed on the same anchor day count as conversion, with no Gregorian round-trip. It never
    /// fails: both dates are already valid, and the result is `i64` so even far-apart proleptic
    /// dates fit. `self.days_since(other)` is the shift that takes `other` to `self` with
    /// [`checked_add_days`](Self::checked_add_days).
    ///
    /// Like [`to_gregorian`](Self::to_gregorian), run time is linear in the number of years
    /// between 2535 and each date.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use shahanshahi::ShahanshahiDate;
    /// let nowruz_2535 = ShahanshahiDate::try_new(2535, 1, 1).unwrap();
    /// let nowruz_2536 = ShahanshahiDate::try_new(2536, 1, 1).unwrap();
    /// assert_eq!(nowruz_2536.days_since(nowruz_2535), 365);
    /// assert_eq!(nowruz_2535.days_since(nowruz_2536), -365);
    /// assert_eq!(nowruz_2535.checked_add_days(365), Some(nowruz_2536));
    /// ```
    pub fn days_since(self, other: Self) -> i64 {
        self.anchor_offset() - other.anchor_offset()
    }

    /// Day offset of this date from the conversion anchor (1 Farvardin 2535).
    fn anchor_offset(self) -> i64 {
        convert::offset_from_anchor(self.year, self.month, self.day)
    }

    /// Day offset of the shifted date from the conversion anchor (1 Farvardin 2535).
    fn shifted_offset(self, days: i64) -> i64 {
        self.anchor_offset() + days
    }

    fn shift_within_legal_era(self, days: i64) -> Option<Self> {
        let target_offset = self.shifted_offset(days);
        let era_start = convert::offset_from_anchor(
            LEGAL_ERA_START_YEAR,
            LEGAL_ERA_START_MONTH,
            LEGAL_ERA_START_DAY,
        );
        let era_end =
            convert::offset_from_anchor(LEGAL_ERA_END_YEAR, LEGAL_ERA_END_MONTH, LEGAL_ERA_END_DAY);
        // Reject early so large `days` never walk the calendar far outside the era.
        if !(era_start..=era_end).contains(&target_offset) {
            return None;
        }
        let (year, month, day) = convert::shahanshahi_ymd_from_offset(target_offset);
        Self::try_new(year, month, day).ok()
    }

    #[cfg(feature = "proleptic")]
    fn shift_proleptic(self, days: i64) -> Option<Self> {
        let (year, month, day) = convert::shahanshahi_ymd_from_offset(self.shifted_offset(days));
        Self::try_new_proleptic(year, month, day).ok()
    }

    /// Converts this Shahanshahi civil date to the **proleptic Gregorian** anchor calendar (SPEC.md),
    /// using **Rata Die** as the internal scale (see `convert` module).
    ///
    /// This is **infallible** for any [`ShahanshahiDate`] (the type guarantees a valid YMD on the 1925 grid).
    #[inline]
    pub fn to_gregorian(self) -> GregorianDate {
        convert::shahanshahi_to_gregorian(self.year, self.month, self.day)
    }

    /// Parses a **proleptic Gregorian** civil date and returns the matching Shahanshahi YMD, **only if**
    /// it falls in the default **legal Shahanshahi civil era** (same window as [`try_new`](Self::try_new)).
    pub fn try_from_gregorian(date: GregorianDate) -> Result<Self, ShahanshahiDateError> {
        let (y, m, d) = convert::gregorian_to_shahanshahi_ymd(date);
        Self::try_new(y, m, d)
    }

    /// Like [`try_from_gregorian`](Self::try_from_gregorian), but accepts any Shahanshahi YMD consistent
    /// with the 1925 month grid and Mode A leap rule, without enforcing the legal era (SPEC.md § Proleptic use).
    ///
    /// Enable Cargo feature **`proleptic`**.
    #[cfg(feature = "proleptic")]
    pub fn try_from_gregorian_proleptic(date: GregorianDate) -> Result<Self, ShahanshahiDateError> {
        let (y, m, d) = convert::gregorian_to_shahanshahi_ymd(date);
        Self::try_new_proleptic(y, m, d)
    }
}

fn days_in_month(year: i32, month: u8) -> u8 {
    days_in_shahanshahi_month(year, month)
}

fn is_within_legal_era(year: i32, month: u8, day: u8) -> bool {
    let candidate = (year, i32::from(month), i32::from(day));
    let start = (
        LEGAL_ERA_START_YEAR,
        i32::from(LEGAL_ERA_START_MONTH),
        i32::from(LEGAL_ERA_START_DAY),
    );
    let end = (
        LEGAL_ERA_END_YEAR,
        i32::from(LEGAL_ERA_END_MONTH),
        i32::from(LEGAL_ERA_END_DAY),
    );
    candidate >= start && candidate <= end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn era_anchor_ok() {
        let d = ShahanshahiDate::try_new(2535, 1, 1).unwrap();
        assert_eq!((d.year(), d.month(), d.day()), (2535, 1, 1));
    }

    #[test]
    fn era_last_day_ok() {
        ShahanshahiDate::try_new(2537, 6, 10).unwrap();
    }

    #[test]
    fn month_out_of_range() {
        assert!(matches!(
            ShahanshahiDate::try_new(2535, 0, 1),
            Err(ShahanshahiDateError::MonthOutOfRange { .. })
        ));
        assert!(matches!(
            ShahanshahiDate::try_new(2535, 13, 1),
            Err(ShahanshahiDateError::MonthOutOfRange { .. })
        ));
    }

    #[test]
    fn day_out_of_range_mehr() {
        assert!(matches!(
            ShahanshahiDate::try_new(2535, 7, 31),
            Err(ShahanshahiDateError::DayOutOfRange { max_day: 30, .. })
        ));
    }

    #[test]
    fn esfand_29_in_common_year() {
        ShahanshahiDate::try_new(2535, 12, 29).unwrap();
        assert!(matches!(
            ShahanshahiDate::try_new(2535, 12, 30),
            Err(ShahanshahiDateError::DayOutOfRange { max_day: 29, .. })
        ));
    }

    #[cfg(feature = "proleptic")]
    #[test]
    fn proleptic_leap_esfand_30() {
        ShahanshahiDate::try_new_proleptic(2534, 12, 30).unwrap();
    }

    #[test]
    fn before_era_rejected() {
        assert!(matches!(
            ShahanshahiDate::try_new(2534, 12, 29),
            Err(ShahanshahiDateError::OutOfLegalEra { .. })
        ));
    }

    #[test]
    fn after_era_rejected() {
        assert!(matches!(
            ShahanshahiDate::try_new(2537, 6, 11),
            Err(ShahanshahiDateError::OutOfLegalEra { .. })
        ));
        assert!(matches!(
            ShahanshahiDate::try_new(2537, 7, 1),
            Err(ShahanshahiDateError::OutOfLegalEra { .. })
        ));
    }

    #[test]
    fn display_basic() {
        let d = ShahanshahiDate::try_new(2535, 1, 1).unwrap();
        assert_eq!(d.to_string(), "2535-01-01");
    }

    #[test]
    fn display_padding() {
        let d = ShahanshahiDate::try_new(2535, 6, 10).unwrap();
        assert_eq!(d.to_string(), "2535-06-10");
    }

    #[cfg(feature = "proleptic")]
    #[test]
    fn display_negative_year() {
        let d = ShahanshahiDate::try_new_proleptic(-1, 1, 1).unwrap();
        assert_eq!(d.to_string(), "-0001-01-01");
    }

    #[test]
    fn ordering() {
        let a = ShahanshahiDate::try_new(2535, 1, 1).unwrap();
        let b = ShahanshahiDate::try_new(2535, 12, 29).unwrap();
        assert!(a < b);
    }

    fn sh(year: i32, month: u8, day: u8) -> ShahanshahiDate {
        ShahanshahiDate::try_new(year, month, day).unwrap()
    }

    #[test]
    fn days_since_basic_and_antisymmetric() {
        let a = sh(2535, 1, 1);
        let b = sh(2537, 6, 10);
        assert_eq!(a.days_since(a), 0);
        assert_eq!(b.days_since(a), 894);
        assert_eq!(a.days_since(b), -894);
        assert_eq!(sh(2535, 7, 1).days_since(sh(2535, 6, 31)), 1);
    }

    #[test]
    fn days_since_inverts_checked_add_days() {
        let from = sh(2535, 3, 17);
        for days in [-75, -1, 0, 1, 31, 300, 700] {
            let to = from.checked_add_days(days).unwrap();
            assert_eq!(to.days_since(from), i64::from(days));
        }
    }

    #[cfg(feature = "proleptic")]
    #[test]
    fn days_since_proleptic_crosses_leap_year() {
        let leap_start = ShahanshahiDate::try_new_proleptic(2534, 1, 1).unwrap();
        assert_eq!(sh(2535, 1, 1).days_since(leap_start), 366);
    }

    #[test]
    fn add_days_zero_is_identity() {
        assert_eq!(sh(2536, 4, 15).checked_add_days(0), Some(sh(2536, 4, 15)));
        assert_eq!(sh(2536, 4, 15).checked_sub_days(0), Some(sh(2536, 4, 15)));
    }

    #[test]
    fn add_days_rolls_31_day_month_into_30_day_month() {
        // Shahrivar (31 days) → Mehr (30 days).
        assert_eq!(sh(2535, 6, 31).checked_add_days(1), Some(sh(2535, 7, 1)));
        assert_eq!(sh(2535, 7, 1).checked_sub_days(1), Some(sh(2535, 6, 31)));
    }

    #[test]
    fn add_days_rolls_common_esfand_into_next_year() {
        // 2535 is common (Y_H 1355): Esfand has 29 days.
        assert_eq!(sh(2535, 12, 29).checked_add_days(1), Some(sh(2536, 1, 1)));
        assert_eq!(sh(2536, 1, 1).checked_sub_days(1), Some(sh(2535, 12, 29)));
    }

    #[test]
    fn add_days_negative_moves_backwards() {
        assert_eq!(sh(2536, 1, 1).checked_add_days(-1), Some(sh(2535, 12, 29)));
        assert_eq!(sh(2535, 12, 29).checked_sub_days(-1), Some(sh(2536, 1, 1)));
    }

    #[test]
    fn add_days_whole_common_year() {
        assert_eq!(sh(2535, 1, 1).checked_add_days(365), Some(sh(2536, 1, 1)));
    }

    #[test]
    fn add_days_rejects_results_outside_legal_era() {
        assert_eq!(sh(2537, 6, 10).checked_add_days(1), None);
        assert_eq!(sh(2535, 1, 1).checked_sub_days(1), None);
        assert_eq!(sh(2535, 1, 1).checked_add_days(-1), None);
        // The era spans 895 days (index 0..=894): cross it end to end, then overshoot by one.
        let span = 365 + 365 + 31 * 5 + 9;
        assert_eq!(sh(2535, 1, 1).checked_add_days(span), Some(sh(2537, 6, 10)));
        assert_eq!(sh(2535, 1, 1).checked_add_days(span + 1), None);
    }

    #[test]
    fn add_days_extreme_counts_return_none() {
        assert_eq!(sh(2536, 1, 1).checked_add_days(i32::MAX), None);
        assert_eq!(sh(2536, 1, 1).checked_add_days(i32::MIN), None);
        assert_eq!(sh(2536, 1, 1).checked_sub_days(i32::MIN), None);
    }

    #[cfg(feature = "proleptic")]
    #[test]
    fn add_days_era_checked_judges_result_not_proleptic_start() {
        let before_era = ShahanshahiDate::try_new_proleptic(2534, 6, 1).unwrap();
        assert_eq!(before_era.checked_add_days(0), None);
        // 2534 is leap: Esfand 30 + 1 lands on the first day of the era.
        let last_day_before_era = ShahanshahiDate::try_new_proleptic(2534, 12, 30).unwrap();
        assert_eq!(
            last_day_before_era.checked_add_days(1),
            Some(sh(2535, 1, 1))
        );
        assert_eq!(last_day_before_era.checked_add_days(0), None);
    }

    #[cfg(feature = "proleptic")]
    #[test]
    fn add_days_proleptic_crosses_leap_esfand() {
        // 2534 is leap (Y_H 1354 ≡ 1 mod 33): Esfand has 30 days.
        let esfand_29 = ShahanshahiDate::try_new_proleptic(2534, 12, 29).unwrap();
        let esfand_30 = ShahanshahiDate::try_new_proleptic(2534, 12, 30).unwrap();
        assert_eq!(esfand_29.checked_add_days_proleptic(1), Some(esfand_30));
        assert_eq!(
            esfand_29.checked_add_days_proleptic(2),
            Some(sh(2535, 1, 1))
        );
        assert_eq!(
            sh(2535, 1, 1).checked_sub_days_proleptic(1),
            Some(esfand_30)
        );
        let leap_year_start = ShahanshahiDate::try_new_proleptic(2534, 1, 1).unwrap();
        assert_eq!(
            leap_year_start.checked_add_days_proleptic(366),
            Some(sh(2535, 1, 1))
        );
    }

    #[cfg(feature = "proleptic")]
    #[test]
    fn add_days_proleptic_leaves_legal_era() {
        let after_era = ShahanshahiDate::try_new_proleptic(2537, 6, 11).unwrap();
        assert_eq!(
            sh(2537, 6, 10).checked_add_days_proleptic(1),
            Some(after_era)
        );
        assert_eq!(
            after_era.checked_sub_days_proleptic(1),
            Some(sh(2537, 6, 10))
        );
    }

    #[test]
    fn weekday_anchor_is_sunday() {
        // 1 Farvardin 2535 = 1976-03-21 (Gregorian) = Sunday (SPEC anchor).
        let sh = ShahanshahiDate::try_new(2535, 1, 1).unwrap();
        assert_eq!(sh.weekday(), crate::Weekday::Sunday);
    }

    #[test]
    fn weekday_day_walk() {
        use crate::Weekday::*;
        let expected = [
            Sunday, Monday, Tuesday, Wednesday, Thursday, Friday, Saturday,
        ];
        for (i, &day) in expected.iter().enumerate() {
            let g = crate::GregorianDate::try_new(1976, 3, 21 + i as u8).unwrap();
            let sh = ShahanshahiDate::try_from_gregorian(g).unwrap();
            assert_eq!(sh.weekday(), day, "day offset {i}");
        }
    }

    #[test]
    fn to_gregorian_anchor_matches_spec() {
        use crate::GregorianDate;
        let sh = ShahanshahiDate::try_new(2535, 1, 1).unwrap();
        let g = sh.to_gregorian();
        assert_eq!(GregorianDate::try_new(1976, 3, 21).unwrap(), g);
    }

    #[test]
    fn try_from_gregorian_round_trip_legal_era() {
        use crate::GregorianDate;
        let g = GregorianDate::try_new(1976, 7, 22).unwrap();
        let sh = ShahanshahiDate::try_from_gregorian(g).unwrap();
        assert_eq!((sh.year(), sh.month(), sh.day()), (2535, 4, 31));
        assert_eq!(sh.to_gregorian(), g);
    }

    #[test]
    fn try_from_gregorian_rejects_proleptic_only_date() {
        use crate::GregorianDate;
        let g = GregorianDate::try_new(1996, 3, 20).unwrap();
        assert!(matches!(
            ShahanshahiDate::try_from_gregorian(g),
            Err(ShahanshahiDateError::OutOfLegalEra { .. })
        ));
    }

    #[cfg(feature = "proleptic")]
    #[test]
    fn try_from_gregorian_proleptic_accepts_outside_legal_era() {
        use crate::GregorianDate;
        // Golden row: last day of 2554 (= 1374 SH, common in Mode A) ≡ 1996-03-19 Gregorian.
        let g = GregorianDate::try_new(1996, 3, 19).unwrap();
        let sh = ShahanshahiDate::try_from_gregorian_proleptic(g).unwrap();
        assert_eq!((sh.year(), sh.month(), sh.day()), (2554, 12, 29));
    }
}
