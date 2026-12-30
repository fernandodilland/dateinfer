//! Finds the format of a column of dates from all its values, and says when there is more than one.
//!
//! "03/04/2026" can be in April or in March, but in the same column there is almost always a date
//! that only has one meaning, such as "25/04/2026".
//!
//! ```
//! let column = dateinfer::infer(["03/04/2026", "25/04/2026"])?;
//! assert_eq!(column.only().unwrap().to_string(), "%d/%m/%Y");
//!
//! let column = dateinfer::infer(["03/04/2026", "05/04/2026"])?;
//! assert!(column.only().is_none());
//! // The first one is the most likely.
//! let formats: Vec<String> = column.formats().iter().map(ToString::to_string).collect();
//! assert_eq!(formats, ["%d/%m/%Y", "%m/%d/%Y"]);
//! # Ok::<(), dateinfer::Error>(())
//! ```
//!
//! # The formats
//!
//! They are written with the letters of `strptime`, and can go in `chrono` and `jiff` as they are.
//! For Python, `%:z` is `%z` and `%.f` is `.%f`.
//!
//! - The numbers of a date are in one of these orders: day, month and year; month, day and year;
//!   or year, month and day. There can be anything between them, or nothing, as in "20260403".
//! - The names of months and days are in English, complete or with three letters.
//! - After the date there can be a time, or before it if it has colons. It can have seconds and
//!   their fraction, AM or PM, and an offset such as "+02:00" or "+0200".
//! - Any other word has to be the same in all the values, such as the "T" and the "Z" of ISO 8601.
//!   But "p.m." after an hour is an error, because `strptime` only knows "PM".
//!
//! A value is only read if the date exists, and if its day of the week is the correct one.

mod calendar;
mod format;
mod names;
mod token;

pub use format::Format;

use std::fmt;
use std::ops::RangeInclusive;

/// A column of dates, and the formats that it can still have.
///
/// It does not save the values, so they can come from a file of any size. It can also go on if some
/// of them are wrong, and [`infer`] can not:
///
/// ```
/// use dateinfer::Column;
///
/// let mut column = Column::new();
/// let mut wrong = 0;
/// for value in ["03/04/2026", "N/A", "25/04/2026"] {
///     if !column.add(value) {
///         wrong += 1;
///     }
/// }
/// assert_eq!(column.only().unwrap().to_string(), "%d/%m/%Y");
/// assert_eq!(wrong, 1);
/// ```
#[derive(Debug, Clone)]
pub struct Column {
    formats: Vec<Format>,
    years: RangeInclusive<i32>,
}

impl Default for Column {
    fn default() -> Self {
        Self::new()
    }
}

impl Column {
    /// A column without any value.
    #[must_use]
    pub fn new() -> Self {
        Self {
            formats: Vec::new(),
            years: 1583..=9999,
        }
    }

    /// Only accepts dates in these years. If it is not used, they are from 1583, which is the
    /// first complete one of the calendar, to 9999.
    ///
    /// It has to be before the first value. It helps with the years of two digits:
    ///
    /// ```
    /// use dateinfer::Column;
    ///
    /// // The 25 of April of 2026, or the 26 of April of 2025.
    /// let mut column = Column::new().years(2026..=2030);
    /// column.add("25/04/26");
    /// assert_eq!(column.only().unwrap().to_string(), "%d/%m/%y");
    /// ```
    #[must_use]
    pub fn years(self, years: RangeInclusive<i32>) -> Self {
        Self { years, ..self }
    }

    /// Adds a value, and removes the formats that can not read it.
    ///
    /// If none of them can, it returns `false`, and the column is as before: that value is not
    /// used. Empty values and the spaces at the ends are ignored.
    pub fn add(&mut self, value: &str) -> bool {
        let value = value.trim();
        if value.is_empty() {
            return true;
        }
        let read = |format: &Format| {
            format
                .read(value)
                .filter(|reading| self.years.contains(&reading.date.0))
        };
        if self.formats.is_empty() {
            let all = Format::all(value).into_iter();
            self.formats = all
                .filter_map(|mut format| {
                    read(&format).map(|reading| {
                        format.add(reading);
                        format
                    })
                })
                .collect();
            return !self.formats.is_empty();
        }
        let readings: Vec<_> = self.formats.iter().map(read).collect();
        if readings.iter().all(Option::is_none) {
            return false;
        }
        let mut readings = readings.into_iter();
        self.formats.retain_mut(|format| {
            readings.next().flatten().is_some_and(|reading| {
                format.add(reading);
                true
            })
        });
        true
    }

    /// The format, if there is only one. If not, the column does not say which one it is.
    #[must_use]
    pub fn only(&self) -> Option<&Format> {
        match &self.formats[..] {
            [only] => Some(only),
            _ => None,
        }
    }

    /// All the formats that can read the column, and the most likely first.
    ///
    /// It is the one with the least days between the first date and the last. The wrong ones put the
    /// dates in more months or years. If two have the same, it is the one that is sorted.
    #[must_use]
    pub fn formats(&self) -> Vec<&Format> {
        let mut formats: Vec<&Format> = self.formats.iter().collect();
        formats.sort_by_key(|format| (format.span(), !format.is_sorted()));
        formats
    }
}

/// Why a column does not have a format.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// There are no values, or all of them are empty.
    Empty,
    /// A value is not a date with a known format.
    NotADate {
        /// Its position, from 0.
        index: usize,
        /// The value.
        value: String,
    },
    /// A value is not a date with any of the formats of the ones before it.
    DoesNotFit {
        /// Its position, from 0.
        index: usize,
        /// The value.
        value: String,
        /// The formats of the ones before it.
        formats: Vec<String>,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("there are no dates"),
            Self::NotADate { index, value } => {
                write!(f, "the value {index}, {value:?}, is not a date")
            }
            Self::DoesNotFit {
                index,
                value,
                formats,
            } => {
                write!(
                    f,
                    "the value {index}, {value:?}, does not have the format of the others: {}",
                    formats.join(" or ")
                )
            }
        }
    }
}

impl std::error::Error for Error {}

/// Finds the formats that read all the values.
///
/// Empty values are ignored. To go on after a value that is wrong, use [`Column::add`].
///
/// # Errors
///
/// If there are no values, or one of them does not fit with the ones before it.
pub fn infer<T: AsRef<str>>(values: impl IntoIterator<Item = T>) -> Result<Column, Error> {
    let mut column = Column::new();
    for (index, value) in values.into_iter().enumerate() {
        let value = value.as_ref();
        if !column.add(value) {
            let value = value.to_owned();
            let formats: Vec<String> = column.formats().iter().map(ToString::to_string).collect();
            return Err(if formats.is_empty() {
                Error::NotADate { index, value }
            } else {
                Error::DoesNotFit {
                    index,
                    value,
                    formats,
                }
            });
        }
    }
    if column.formats.is_empty() {
        Err(Error::Empty)
    } else {
        Ok(column)
    }
}
