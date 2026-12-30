//! The names of the months and the days of the week, in English.

const MONTHS: [&str; 12] = [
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

/// From the day 0 of the calendar in `calendar.rs`.
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// How a name is written. "May" is both.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Length {
    pub(crate) is_short: bool,
    pub(crate) is_full: bool,
}

impl Length {
    /// The ways that both have, if there is any.
    pub(crate) fn and(self, other: Self) -> Option<Self> {
        let both = Self {
            is_short: self.is_short && other.is_short,
            is_full: self.is_full && other.is_full,
        };
        (both.is_short || both.is_full).then_some(both)
    }
}

/// The index of the name.
fn find(names: &[&str], word: &str) -> Option<(usize, Length)> {
    names.iter().enumerate().find_map(|(index, name)| {
        let length = Length {
            is_short: name[..3].eq_ignore_ascii_case(word),
            is_full: name.eq_ignore_ascii_case(word),
        };
        (length.is_short || length.is_full).then_some((index, length))
    })
}

pub(crate) fn month(word: &str) -> Option<(usize, Length)> {
    find(&MONTHS, word)
}

pub(crate) fn weekday(word: &str) -> Option<(usize, Length)> {
    find(&WEEKDAYS, word)
}

/// If it is PM.
pub(crate) fn half(word: &str) -> Option<bool> {
    let is_pm = word.eq_ignore_ascii_case("PM");
    (is_pm || word.eq_ignore_ascii_case("AM")).then_some(is_pm)
}

/// If a word after an hour can be AM or PM in a way that the formats do not have, such as "2:30p",
/// or the first letter of "2:30 p.m.".
pub(crate) fn is_other_half(word: &str) -> bool {
    ["a", "p", "amz", "pmz"]
        .iter()
        .any(|other| word.eq_ignore_ascii_case(other))
}
