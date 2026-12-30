//! That the formats are exactly the ones that read the column, with other libraries that read
//! dates.

#![allow(missing_docs)]

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta};
use dateinfer::infer;
use proptest::prelude::*;
use proptest::sample::select;
use std::collections::BTreeSet;

/// The date part of the formats, with "-" as the separator.
const DATES: [&str; 23] = [
    "%d-%m-%Y",
    "%m-%d-%Y",
    "%Y-%m-%d",
    "%d-%m-%y",
    "%m-%d-%y",
    "%y-%m-%d",
    "%d%m%Y",
    "%m%d%Y",
    "%Y%m%d",
    "%d%m%y",
    "%m%d%y",
    "%y%m%d",
    "%d-%b-%Y",
    "%d-%B-%Y",
    "%b-%d-%Y",
    "%B-%d-%Y",
    "%Y-%b-%d",
    "%Y-%B-%d",
    "%d-%b-%y",
    "%b-%d-%y",
    "%y-%b-%d",
    "%d%b%Y",
    "%a, %d-%b-%Y",
];

const TIMES: [&str; 13] = [
    "",
    " %H:%M",
    " %H:%M:%S",
    "T%H:%M:%S",
    "T%H:%M:%S%.f",
    " %I:%M %p",
    " %I:%M:%S%p",
    " %H.%M",
    " %H%M",
    "T%H%M%S",
    " %H-%M-%S",
    ":%H:%M:%S",
    "T%H:%M:%SZ",
];

const TIMES_FIRST: [&str; 2] = ["%H:%M:%S ", "%I:%M %p, "];

/// All the formats with this separator.
fn known(separator: &str) -> Vec<String> {
    let dates = DATES.map(|date| date.replace('-', separator));
    let last = TIMES
        .iter()
        .flat_map(|time| dates.iter().map(move |date| format!("{date}{time}")));
    let first = TIMES_FIRST
        .iter()
        .flat_map(|time| dates.iter().map(move |date| format!("{time}{date}")));
    last.chain(first)
        .chain([
            String::from("%a %b %d %H:%M:%S %Y"),
            String::from("%A, %B %d, %Y"),
        ])
        .collect()
}

/// If chrono reads the value. It also accepts some that are not exact, such as a year with one
/// digit in `%y`, so the date is written again to see if it is the same.
fn reads(format: &str, value: &str) -> bool {
    let time = if format.contains("%H") || format.contains("%I") {
        NaiveDateTime::parse_from_str(value, format)
    } else {
        NaiveDate::parse_from_str(value, format).map(|date| date.and_time(NaiveTime::MIN))
    };
    // Each number can be with a zero or without it.
    let mut formats = vec![format.to_owned()];
    for number in ["d", "m", "I"] {
        let (from, to) = (format!("%{number}"), format!("%-{number}"));
        formats.extend(
            formats
                .clone()
                .iter()
                .map(|format| format.replace(&from, &to)),
        );
    }
    time.is_ok_and(|time| {
        (1583..=9999).contains(&time.year())
            && formats
                .iter()
                .any(|format| time.format(format).to_string() == value)
    })
}

/// The same format, for days, months and hours like "3" and not "03".
fn without_zeros(format: &str) -> String {
    let is_compact = ["%d%m", "%m%d"]
        .iter()
        .any(|compact| format.contains(compact));
    let format = if is_compact {
        format.to_owned()
    } else {
        format.replace("%d", "%-d").replace("%m", "%-m")
    };
    format.replace("%I", "%-I")
}

fn dates(days: i64, count: usize) -> impl Strategy<Value = Vec<NaiveDateTime>> {
    let first = NaiveDate::from_ymd_opt(2001, 1, 1)
        .unwrap()
        .and_time(NaiveTime::MIN);
    let moment = (0..days, 0_i64..86_400, 0_i64..1000);
    let date = moment.prop_map(move |(day, second, milli)| {
        first + TimeDelta::days(day) + TimeDelta::seconds(second) + TimeDelta::milliseconds(milli)
    });
    proptest::collection::vec(date, 1..=count)
}

fn column() -> impl Strategy<Value = (Vec<NaiveDateTime>, &'static str)> {
    let separator = select(vec!["-", "/", ".", " ", ", "]);
    (
        prop_oneof![dates(40, 5), dates(400, 5), dates(25_000, 5)],
        separator,
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// The formats are the ones that chrono can read, and there are no more.
    #[test]
    fn same_as_chrono((dates, separator) in column(), index in any::<prop::sample::Index>(), is_padded in any::<bool>()) {
        let known = known(separator);
        let format = index.get(&known);
        let written = if is_padded { format.clone() } else { without_zeros(format) };
        let values: Vec<String> = dates.iter().map(|date| date.format(&written).to_string()).collect();
        let is_right = |format: &str| values.iter().all(|value| reads(format, value));
        // The same dates can have two formats. If "May" is the only month, it is short and full, and
        // if there are no fractions, `%.f` is not needed.
        let simple = |format: &str| {
            let full = format.replace("%b", "%B");
            let format = if is_right(&full) { &full } else { format };
            let whole = format.replace("%.f", "");
            if is_right(&whole) { whole } else { format.to_owned() }
        };
        let expected: BTreeSet<String> = known.iter().filter(|format| is_right(format)).map(|format| simple(format)).collect();
        let found = infer(&values).unwrap();
        let found: BTreeSet<String> = found.formats().iter().map(ToString::to_string).collect();
        prop_assert!(found.contains(&simple(format)), "{} {:?} {:?}", format, found, values);
        prop_assert_eq!(found, expected, "{:?}", values);
    }
}
