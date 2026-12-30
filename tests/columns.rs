//! Columns that are in real files, and the cases at the limits.

#![allow(missing_docs)]

use chrono::{DateTime, Datelike};
use dateinfer::{Column, Error, Format, infer};
use jiff::fmt::strtime::BrokenDownTime;
use std::collections::BTreeSet;

fn formats(values: &[&str]) -> Vec<String> {
    infer(values)
        .unwrap()
        .formats()
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// 1,500 values, and the formats that Python can read them with.
#[test]
fn same_as_python() {
    let mut count = 0;
    for line in include_str!("data/strptime.tsv").lines() {
        let mut parts = line.split('\t');
        let value = parts.next().unwrap();
        let expected: BTreeSet<&str> = parts.collect();
        let mut column = Column::new().years(1..=9999);
        column.add(value);
        let found = column.formats();
        // Python writes these two in another way.
        let python = |format: &&Format| {
            format
                .to_string()
                .replace("%:z", "%z")
                .replace("%.f", ".%f")
        };
        let found: BTreeSet<String> = found.iter().map(python).collect();
        for format in &found {
            assert!(expected.contains(&format[..]), "{value}: {format}");
        }
        for format in expected {
            // "May" is short and full.
            assert!(
                found.contains(format) || found.contains(&format.replace("%b", "%B")),
                "{value}: {format}"
            );
            count += 1;
        }
    }
    assert!(count > 1500, "{count}");
}

/// The values of known programs and norms, and that chrono and jiff read them.
#[test]
fn known_formats() {
    let cases = [
        ("2026-04-03", "%Y-%m-%d"),
        ("20260403", "%Y%m%d"),
        ("2026-04-03T10:15:00Z", "%Y-%m-%dT%H:%M:%SZ"),
        (
            "2026-04-03T10:15:00.123456789+02:00",
            "%Y-%m-%dT%H:%M:%S%.f%:z",
        ),
        ("20260403T101500-0600", "%Y%m%dT%H%M%S%z"),
        ("20260403101500", "%Y%m%d%H%M%S"),
        ("202604031015", "%Y%m%d%H%M"),
        (
            "Fri, 03 Apr 2026 10:15:00 +0200",
            "%a, %d %b %Y %H:%M:%S %z",
        ),
        (
            "Friday, 03-Apr-26 10:15:00 GMT",
            "%A, %d-%b-%y %H:%M:%S GMT",
        ),
        ("Fri Apr  3 10:15:00 2026", "%a %b %d %H:%M:%S %Y"),
        ("Fri Apr  3 10:15:00 UTC 2026", "%a %b %d %H:%M:%S UTC %Y"),
        ("04/03 10:15:00 2026", "%m/%d %H:%M:%S %Y"),
        ("03/Apr/2026:10:15:00 +0200", "%d/%b/%Y:%H:%M:%S %z"),
        ("2026:04:03 10:15:00", "%Y:%m:%d %H:%M:%S"),
        ("April 3, 2026, 9:05 pm", "%B %d, %Y, %I:%M %p"),
        ("4/30/2026 12:00:00 AM", "%m/%d/%Y %I:%M:%S %p"),
        ("30.4.2026 9.05", "%d.%m.%Y %H.%M"),
        ("2026年4月3日", "%Y年%m月%d日"),
        ("%2026-04-03", "%%%Y-%m-%d"),
    ];
    for (value, expected) in cases {
        let formats = formats(&[value]);
        assert_eq!(formats[0], expected, "{value}");
        let column = infer([value]).unwrap();
        let (year, month, day) = column.formats()[0].earliest();
        assert!(
            (year, month) == (2026, 4) && (day == 3 || day == 30),
            "{value}"
        );
        let jiff = BrokenDownTime::parse(expected, value)
            .unwrap()
            .to_date()
            .unwrap();
        assert_eq!(
            (
                i32::from(jiff.year()),
                jiff.month().cast_unsigned().into(),
                jiff.day().cast_unsigned().into()
            ),
            (year, month, day),
            "{value}"
        );
        let parsed = if expected.contains('z') {
            DateTime::parse_from_str(value, expected)
                .unwrap()
                .date_naive()
        } else {
            chrono::NaiveDate::parse_and_remainder(value, expected)
                .map(|(date, _)| date)
                .unwrap()
        };
        assert_eq!(
            (parsed.year(), parsed.month(), parsed.day()),
            (year, month, day),
            "{value}"
        );
    }
}

#[test]
fn one_value_can_decide() {
    let column = infer(["03/04/2026", "05/06/2026"]).unwrap();
    assert!(column.only().is_none());
    assert_eq!(
        formats(&["03/04/2026", "05/06/2026", "25/04/2026"]),
        ["%d/%m/%Y"]
    );
    assert_eq!(
        formats(&["03/04/2026", "05/06/2026", "04/25/2026"]),
        ["%m/%d/%Y"]
    );
    // The leap day, and the day of the week.
    assert_eq!(formats(&["01/02/03", "23/02/29"]), ["%d/%m/%y"]);
    assert_eq!(formats(&["01/02/03", "31/02/24"]), ["%y/%m/%d"]);
    assert_eq!(formats(&["Fri 03/04/2026"]), ["%a %d/%m/%Y"]);
    assert_eq!(formats(&["Wed 03/04/2026"]), ["%a %m/%d/%Y"]);
    assert_eq!(formats(&["2000-02-29", "2024-02-29"]), ["%Y-%m-%d"]);
    // The names.
    assert_eq!(formats(&["1 May 2026", "2 Jun 2026"]), ["%d %b %Y"]);
    assert_eq!(formats(&["1 May 2026", "2 JUNE 2026"]), ["%d %B %Y"]);
    assert!(infer(["1 Jan 2026", "2 June 2026"]).is_err());
    // An "a" before the hour is not AM.
    assert_eq!(
        formats(&["25/04/2026 a las 10:30"]),
        ["%d/%m/%Y a las %H:%M"]
    );
}

#[test]
fn order_of_the_values() {
    let is_sorted = |values: &[&str]| infer(values).unwrap().formats()[0].is_sorted();
    let day = |times: [&str; 3]| {
        is_sorted(
            &times
                .map(|time| format!("2026-04-30 {time}"))
                .each_ref()
                .map(String::as_str),
        )
    };
    assert!(day(["10:15", "10:15", "10:16"]) && day(["10:16", "10:15", "10:15"]));
    assert!(!day(["10:15", "10:16", "10:15"]) && !day(["10:15", "10:14", "11:00"]));
    assert!(day(["12:30 AM", "1:00 AM", "11:00 AM"]) && day(["11:00 AM", "12:00 PM", "1:00 PM"]));
    // The time between the first date and the last is more important.
    let column = infer(["01/04/2026", "02/05/2026", "03/04/2026"]).unwrap();
    let sorted: Vec<_> = column
        .formats()
        .iter()
        .map(|format| (format.to_string(), format.is_sorted()))
        .collect();
    assert_eq!(
        sorted,
        [
            (String::from("%d/%m/%Y"), false),
            (String::from("%m/%d/%Y"), true)
        ]
    );
}

/// The first one is the one with the least time between the first date and the last.
#[test]
fn the_most_likely_is_the_first() {
    let days = ["03/04/2026", "05/04/2026", "04/04/2026"];
    assert_eq!(formats(&days), ["%d/%m/%Y", "%m/%d/%Y"]);
    let column = infer(days).unwrap();
    let first = column.formats()[0];
    assert_eq!(
        (first.earliest(), first.latest()),
        ((2026, 4, 3), (2026, 4, 5))
    );
    assert!(!first.is_sorted());
    assert_eq!(
        formats(&["04/03/2026", "04/05/2026"]),
        ["%m/%d/%Y", "%d/%m/%Y"]
    );
    // The two have 31 days, but only one is in order.
    let column = infer(["01/01/2026", "01/02/2026", "02/01/2026"]).unwrap();
    let is_sorted = |format: &&Format| (format.to_string(), format.is_sorted());
    let sorted: Vec<_> = column.formats().iter().map(is_sorted).collect();
    assert_eq!(
        sorted,
        [
            (String::from("%m/%d/%Y"), true),
            (String::from("%d/%m/%Y"), false)
        ]
    );
    let column = infer(["12/11/10 10:00", "12/11/10 11:00", "12/11/10 11:00"]).unwrap();
    assert!(
        column.formats().len() == 3 && column.formats().iter().all(|format| format.is_sorted())
    );
    assert!(
        infer(["3 Apr 2026", "2 Apr 2026", "1 Apr 2026"])
            .unwrap()
            .formats()[0]
            .is_sorted()
    );
}

#[test]
fn years() {
    let with = |years, value| {
        let mut column = Column::new().years(years);
        let is_read = column.add(value);
        (
            is_read,
            column
                .formats()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(with(2026..=2030, "25/04/26").1, ["%d/%m/%y"]);
    assert_eq!(with(2025..=2025, "25/04/26").1, ["%y/%m/%d"]);
    assert_eq!(with(2000..=2010, "25/04/26"), (false, vec![]));
    // The date that some programs use for "nothing".
    assert_eq!(
        infer(["0001-01-01"]).unwrap_err(),
        Error::NotADate {
            index: 0,
            value: String::from("0001-01-01")
        }
    );
    assert_eq!(with(1..=9999, "0001-01-01").1, ["%Y-%m-%d"]);
    assert_eq!(formats(&["1583-01-01", "9999-12-31"]), ["%Y-%m-%d"]);
    assert_eq!(formats(&["04/25/26"]), ["%m/%d/%y"]);
    // The century of a year with two digits.
    let year = |value| infer([value]).unwrap().formats()[0].earliest().0;
    assert_eq!(
        [year("31-Dec-68"), year("31-Dec-69"), year("31-Dec-00")],
        [2068, 1969, 2000]
    );
}

#[test]
fn values_that_do_not_fit() {
    let error = infer(["", "03/04/2026", " ", "2026-04-03"]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the value 3, \"2026-04-03\", does not have the format of the others: %d/%m/%Y or %m/%d/%Y"
    );
    assert_eq!(
        infer(["N/A", "03/04/2026"]).unwrap_err().to_string(),
        "the value 0, \"N/A\", is not a date"
    );
    assert_eq!(infer(["", "  "]).unwrap_err(), Error::Empty);
    assert_eq!(
        infer::<&str>([]).unwrap_err().to_string(),
        "there are no dates"
    );
    // They do not change the column.
    let mut column = Column::new();
    let added = [
        "N/A",
        "03/04/2026",
        "31/02/2026x",
        "2026-04-03",
        "",
        "25/04/2026",
        "04/25/2026",
    ]
    .map(|value| column.add(value));
    assert_eq!(added, [false, true, false, false, true, true, false]);
    for value in [
        "003/04/2026",
        "03/04/20260",
        "03/04/2026 1",
        "03/04/2026/",
        "03/04",
        "03-04-2026",
    ] {
        assert!(!column.add(value), "{value}");
    }
    for (value, wrong) in [
        ("20260403", "2026043"),
        ("2026-04-03 10:15 +02:00", "2026-04-03 10:15 +2:00"),
        ("2026-04-03 10:15:00.5", "2026-04-03 10:15:00.1234567890"),
    ] {
        let mut column = Column::new();
        assert!(column.add(value) && !column.add(wrong), "{wrong}");
    }
    assert_eq!(column.only().unwrap().to_string(), "%d/%m/%Y");
    assert_eq!(column.only().unwrap().latest(), (2026, 4, 25));
}

#[test]
fn not_dates() {
    let numbers = "1 ".repeat(1000);
    let zones = "+1234".repeat(1000);
    let dots = "1.".repeat(18);
    let values = [
        "hello",
        "10:11:12",
        "10:15",
        "1775212800",
        "2026",
        "2026-04",
        "Apr 2026",
        "1.2.3",
        "192.168.10.12",
        "13/13/2026",
        "31/04/2026",
        "29/02/2025",
        "2100-02-29",
        "0/4/2026",
        "3/0/2026",
        "2026-04-03 24:00",
        "2026-04-03 10:60",
        "2026-04-03 10:15:61",
        "2026-04-03 13:00 PM",
        "2026-04-03 0:15 AM",
        "2026-04-03 10:15 +0260",
        "2026-04-03 10:15 +24:00",
        "2026-04-03 10:15 +02:5",
        "2026-04-03 10",
        "2026-04-03 10 15",
        "Fri Fri 2026-04-03",
        "2026-04-03 10:15:00.1234567890",
        "2026-04-03 10:15-30",
        "Thu 2026-04-03",
        "Sept 3 2026",
        "003/04/2026",
        "3/4/026",
        "2026-04-03 2026-04-03",
        "2026-25-04",
        "10:11 PM PM 2026-04-03",
        // They would be 12 hours before, with the letters as a text.
        "3/4/2026, 2:30:00 p.m.",
        "3/4/2026, 2:30:00 p.\u{a0}m.",
        "2:30 P.M. 25/04/2026",
        "2026-04-03 2:30p",
        "2026-04-03 02:30PMZ",
        // It has no day, and 25 is not one.
        "10:30:25 Apr 2026",
        "٣/٤/٢٠٢٦",
        "/",
        "%",
        "😀",
        "é",
        &numbers,
        &zones,
        &dots,
    ];
    for value in values {
        assert!(
            matches!(infer([value]), Err(Error::NotADate { index: 0, .. })),
            "{value}"
        );
    }
}

/// Some values have the fraction of a second, and others do not.
#[test]
fn fractions() {
    let values = [
        "2026-04-03 10:15:00",
        "2026-04-03 10:15:00.25",
        "2026-04-03 10:15:01",
    ];
    assert_eq!(formats(&values), ["%Y-%m-%d %H:%M:%S%.f"]);
    for value in values {
        assert!(chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S%.f").is_ok());
        assert!(BrokenDownTime::parse("%Y-%m-%d %H:%M:%S%.f", value).is_ok());
    }
    // A second that was added to UTC.
    assert_eq!(formats(&["2016-12-31T23:59:60Z"]), ["%Y-%m-%dT%H:%M:%SZ"]);
    assert_eq!(formats(&values[..1]), ["%Y-%m-%d %H:%M:%S"]);
}
