//! A format, and how it reads a value.

use crate::calendar::{days, days_in_month};
use crate::names::{Length, half, is_other_half, month, weekday};
use crate::token::{Token, Tokens};
use std::fmt;
use std::mem::discriminant;

/// A number of a date. Its letter is the one of `strptime`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Field {
    Year,
    ShortYear,
    Month,
    Day,
    Hour,
    Minute,
    Second,
}

use Field::{Day, Hour, Minute, Month, Second, ShortYear, Year};

/// A part of a format.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Piece {
    /// One number, or some of them without anything between them.
    Number(&'static [Field]),
    Month(Length),
    Weekday(Length),
    /// AM or PM.
    Half,
    /// A dot and some digits, that are always after the seconds. Many programs do not write them
    /// if they are 0, so they can be in only some of the values.
    Fraction {
        is_used: bool,
    },
    Zone {
        has_colon: bool,
    },
    Word(String),
    Mark(char),
}

/// The fields that a number can have, by its number of digits.
const NUMBERS: &[(usize, &[Field])] = &[
    (1, &[Day]),
    (1, &[Month]),
    (1, &[Hour]),
    (2, &[Day]),
    (2, &[Month]),
    (2, &[ShortYear]),
    (2, &[Hour]),
    (2, &[Minute]),
    (2, &[Second]),
    (4, &[Year]),
    (4, &[Hour, Minute]),
    (6, &[Day, Month, ShortYear]),
    (6, &[Month, Day, ShortYear]),
    (6, &[ShortYear, Month, Day]),
    (6, &[Hour, Minute, Second]),
    (8, &[Day, Month, Year]),
    (8, &[Month, Day, Year]),
    (8, &[Year, Month, Day]),
    (12, &[Year, Month, Day, Hour, Minute]),
    (14, &[Year, Month, Day, Hour, Minute, Second]),
];

/// What a format reads in a value.
#[derive(Clone, Copy)]
pub(crate) struct Reading {
    pub(crate) date: (i32, u32, u32),
    /// Seconds from midnight.
    pub(crate) time: u32,
    month: Option<Length>,
    weekday: Option<Length>,
    has_fraction: bool,
}

/// One of the formats that a column can have.
///
/// Its text, with [`to_string`](ToString::to_string), has the letters of `strptime`, so it can go in
/// `chrono` and `jiff` as it is.
#[derive(Clone, Debug)]
pub struct Format {
    pieces: Vec<Piece>,
    pub(crate) first: (i32, u32, u32),
    pub(crate) last: (i32, u32, u32),
    /// The previous value, and if they have all been in order.
    pub(crate) previous: ((i32, u32, u32), u32),
    pub(crate) is_up: bool,
    pub(crate) is_down: bool,
}

impl Format {
    /// All the formats that this value has, if its numbers are good. Not all of them are.
    pub(crate) fn all(value: &str) -> Vec<Self> {
        let tokens: Vec<Token> = Tokens(value).take(MOST_TOKENS + 1).collect();
        let mut all = Vec::new();
        if tokens.len() <= MOST_TOKENS {
            build(&tokens, &mut Vec::new(), &mut all);
        }
        let new = |pieces| Self {
            pieces,
            first: (i32::MAX, 0, 0),
            last: (i32::MIN, 0, 0),
            previous: ((0, 0, 0), 0),
            is_up: true,
            is_down: true,
        };
        all.into_iter().map(new).collect()
    }

    /// Reads a value, if it has this format.
    pub(crate) fn read(&self, value: &str) -> Option<Reading> {
        let mut tokens = Tokens(value);
        let mut numbers = Numbers::default();
        let (mut day_of_week, mut is_pm) = (None, None);
        let (mut month_length, mut weekday_length) = (None, None);
        let mut has_fraction = false;
        for piece in &self.pieces {
            if matches!(piece, Piece::Fraction { .. }) {
                if let Some(rest) = after_fraction(&tokens) {
                    has_fraction = true;
                    tokens = rest;
                }
                continue;
            }
            match (piece, tokens.next()?) {
                (Piece::Number(fields), Token::Number(digits)) => numbers.read(fields, digits)?,
                (Piece::Month(length), Token::Word(word)) => {
                    let (index, new) = month(word)?;
                    month_length = Some(length.and(new)?);
                    numbers.month = u32::try_from(index).ok()? + 1;
                }
                (Piece::Weekday(length), Token::Word(word)) => {
                    let (index, new) = weekday(word)?;
                    weekday_length = Some(length.and(new)?);
                    day_of_week = Some(index);
                }
                (Piece::Half, Token::Word(word)) => is_pm = Some(half(word)?),
                (Piece::Zone { has_colon }, Token::Mark('+' | '-')) => {
                    read_zone(&mut tokens, *has_colon)?;
                }
                (Piece::Word(word), Token::Word(other)) if word == other => {}
                (Piece::Mark(mark), Token::Mark(other)) if *mark == other => {}
                _ => return None,
            }
        }
        let date = numbers.date()?;
        let is_weekday =
            day_of_week.is_none_or(|index| i64::try_from(index) == Ok(days(date).rem_euclid(7)));
        let time = numbers.time(is_pm)?;
        let is_right = is_weekday && tokens.next().is_none();
        is_right.then_some(Reading {
            date,
            time,
            month: month_length,
            weekday: weekday_length,
            has_fraction,
        })
    }

    /// Adds a value that was read with it.
    pub(crate) fn add(&mut self, reading: Reading) {
        for piece in &mut self.pieces {
            match piece {
                Piece::Month(length) => *length = reading.month.unwrap_or(*length),
                Piece::Weekday(length) => *length = reading.weekday.unwrap_or(*length),
                Piece::Fraction { is_used } => *is_used |= reading.has_fraction,
                _ => {}
            }
        }
        let new = (reading.date, reading.time);
        if self.first.0 != i32::MAX {
            self.is_up &= self.previous <= new;
            self.is_down &= self.previous >= new;
        }
        self.previous = new;
        self.first = self.first.min(reading.date);
        self.last = self.last.max(reading.date);
    }

    /// The first date of the column, with this format: year, month and day.
    #[must_use]
    pub fn earliest(&self) -> (i32, u32, u32) {
        self.first
    }

    /// The last date of the column, with this format: year, month and day.
    #[must_use]
    pub fn latest(&self) -> (i32, u32, u32) {
        self.last
    }

    /// If each value is after the previous one, or the same, or if it is the opposite for all.
    #[must_use]
    pub fn is_sorted(&self) -> bool {
        self.is_up || self.is_down
    }

    /// The days between the first and the last.
    pub(crate) fn span(&self) -> i64 {
        days(self.last) - days(self.first)
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let has_half = self.pieces.contains(&Piece::Half);
        for piece in &self.pieces {
            match piece {
                Piece::Number(fields) => {
                    for field in *fields {
                        f.write_str(match field {
                            Year => "%Y",
                            ShortYear => "%y",
                            Month => "%m",
                            Day => "%d",
                            Hour if has_half => "%I",
                            Hour => "%H",
                            Minute => "%M",
                            Second => "%S",
                        })?;
                    }
                }
                Piece::Month(length) => f.write_str(if length.is_full { "%B" } else { "%b" })?,
                Piece::Weekday(length) => f.write_str(if length.is_full { "%A" } else { "%a" })?,
                Piece::Half => f.write_str("%p")?,
                Piece::Fraction { is_used } => f.write_str(if *is_used { "%.f" } else { "" })?,
                Piece::Zone { has_colon } => f.write_str(if *has_colon { "%:z" } else { "%z" })?,
                Piece::Word(word) => f.write_str(word)?,
                Piece::Mark('%') => f.write_str("%%")?,
                Piece::Mark(mark) => write!(f, "{mark}")?,
            }
        }
        Ok(())
    }
}

const MOST_TOKENS: usize = 40;

/// The numbers of a value.
#[derive(Default)]
struct Numbers {
    year: u32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
}

impl Numbers {
    /// Reads some digits, if they are only of these fields.
    fn read(&mut self, fields: &[Field], digits: &str) -> Option<()> {
        let mut rest = digits;
        for field in fields {
            let width = match field {
                Year => 4,
                Day | Month | Hour if fields.len() == 1 => rest.len().clamp(1, 2),
                _ => 2,
            };
            let number = rest.get(..width)?.parse().ok()?;
            rest = &rest[width..];
            match field {
                Year => self.year = number,
                // The rule of POSIX.
                ShortYear => {
                    self.year = if number < 69 {
                        2000 + number
                    } else {
                        1900 + number
                    }
                }
                Month => self.month = number,
                Day => self.day = number,
                Hour => self.hour = number,
                Minute => self.minute = number,
                Second => self.second = number,
            }
        }
        rest.is_empty().then_some(())
    }

    /// The date, if it exists.
    fn date(&self) -> Option<(i32, u32, u32)> {
        let year = i32::try_from(self.year).ok()?;
        let is_date = (1..=days_in_month(year, self.month)).contains(&self.day);
        is_date.then_some((year, self.month, self.day))
    }

    /// The seconds from midnight, if the time exists.
    fn time(&self, is_pm: Option<bool>) -> Option<u32> {
        let hour = match is_pm {
            Some(_) if !(1..=12).contains(&self.hour) => return None,
            Some(is_pm) => self.hour % 12 + if is_pm { 12 } else { 0 },
            None => self.hour,
        };
        // There is a second 60 in some of the days of UTC.
        let is_time = hour < 24 && self.minute < 60 && self.second <= 60;
        is_time.then_some(hour * 3600 + self.minute * 60 + self.second)
    }
}

/// Reads the numbers of an offset, after its sign.
fn read_zone(tokens: &mut Tokens, has_colon: bool) -> Option<()> {
    let Token::Number(digits) = tokens.next()? else {
        return None;
    };
    let (hours, minutes) = if has_colon {
        let (Token::Mark(':'), Token::Number(minutes)) = (tokens.next()?, tokens.next()?) else {
            return None;
        };
        (digits, minutes)
    } else {
        digits.split_at_checked(2)?
    };
    let is_zone = hours.len() == 2 && minutes.len() == 2 && hours < "24" && minutes < "60";
    is_zone.then_some(())
}

/// The tokens after a fraction, if there is one.
fn after_fraction<'a>(tokens: &Tokens<'a>) -> Option<Tokens<'a>> {
    let mut tokens = tokens.clone();
    let is_dot = tokens.next() == Some(Token::Mark('.'));
    let is_fraction =
        is_dot && matches!(tokens.next(), Some(Token::Number(digits)) if digits.len() <= 9);
    is_fraction.then_some(tokens)
}

/// Puts all the formats for the tokens after `pieces` in `all`.
fn build(tokens: &[Token], pieces: &mut Vec<Piece>, all: &mut Vec<Vec<Piece>>) {
    if let Some(Piece::Number([.., Second])) = pieces.last() {
        let rest = match tokens {
            [Token::Mark('.'), Token::Number(digits), rest @ ..] if digits.len() <= 9 => rest,
            _ => tokens,
        };
        pieces.push(Piece::Fraction { is_used: false });
        build(rest, pieces, all);
        pieces.pop();
        return;
    }
    let has_hour = pieces
        .iter()
        .any(|piece| matches!(piece, Piece::Number(fields) if fields.contains(&Hour)));
    let mut go = |piece: Piece, rest: &[Token]| {
        // Without this, a value with many numbers would never end.
        let is_repeated = pieces.iter().any(|old| match (old, &piece) {
            (Piece::Word(_) | Piece::Mark(_), _) => false,
            (Piece::Number(old), Piece::Number(new)) => old.iter().any(|field| new.contains(field)),
            _ => discriminant(old) == discriminant(&piece),
        });
        if !is_repeated {
            pieces.push(piece);
            build(rest, pieces, all);
            pieces.pop();
        }
    };
    let any = Length {
        is_short: true,
        is_full: true,
    };
    // As a text, "2:30 p.m." would be at night.
    if has_hour && matches!(tokens, [Token::Word(word), ..] if is_other_half(word)) {
        return;
    }
    match *tokens {
        [] => {
            if is_format(pieces) {
                all.push(pieces.clone());
            }
            return;
        }
        [
            Token::Mark('+' | '-'),
            Token::Number(_),
            Token::Mark(':'),
            Token::Number(_),
            ref rest @ ..,
        ] => {
            go(Piece::Zone { has_colon: true }, rest);
        }
        [Token::Mark('+' | '-'), Token::Number(digits), ref rest @ ..] if digits.len() == 4 => {
            go(Piece::Zone { has_colon: false }, rest);
        }
        _ => {}
    }
    let rest = &tokens[1..];
    match tokens[0] {
        Token::Number(digits) => {
            for (_, fields) in NUMBERS.iter().filter(|(length, _)| *length == digits.len()) {
                go(Piece::Number(fields), rest);
            }
        }
        Token::Word(word) if month(word).is_some() => go(Piece::Month(any), rest),
        Token::Word(word) if weekday(word).is_some() => go(Piece::Weekday(any), rest),
        Token::Word(word) if half(word).is_some() => go(Piece::Half, rest),
        Token::Word(word) => go(Piece::Word(word.to_owned()), rest),
        Token::Mark(mark) => go(Piece::Mark(mark), rest),
    }
}

/// If the pieces are in an order that people use. The numbers can still be wrong.
fn is_format(pieces: &[Piece]) -> bool {
    let has_full_year = pieces.contains(&Piece::Number(&[Year]));
    // A letter for each field.
    let mut order = String::new();
    let mut time_marks = Vec::new();
    let mut has_date_colon = false;
    for (index, piece) in pieces.iter().enumerate() {
        let back = |count: usize| index.checked_sub(count).map(|index| &pieces[index]);
        match piece {
            Piece::Number(fields) => {
                let needed: Option<&[Field]> = match fields[0] {
                    Minute => Some(&[Hour]),
                    Second => Some(&[Minute]),
                    _ => None,
                };
                if let Some(needed) = needed {
                    match (back(2), back(1)) {
                        (Some(Piece::Number(fields)), Some(Piece::Mark(mark)))
                            if *fields == needed && *mark != ' ' =>
                        {
                            time_marks.push(*mark);
                        }
                        _ => return false,
                    }
                }
                has_date_colon |= matches!(fields[0], Day | Month)
                    && !order.is_empty()
                    && back(1) == Some(&Piece::Mark(':'));
                order.extend(fields.iter().map(|field| match field {
                    Year | ShortYear => 'Y',
                    Month => 'M',
                    Day => 'D',
                    Hour => 'h',
                    Minute => 'm',
                    Second => 's',
                }));
            }
            Piece::Month(_) => order.push('M'),
            Piece::Half => order.push('p'),
            Piece::Zone { .. } => order.push('z'),
            Piece::Weekday(_) | Piece::Fraction { .. } | Piece::Word(_) | Piece::Mark(_) => {}
        }
    }
    let (before, rest) = order.split_at(order.find('h').unwrap_or(order.len()));
    let (time, after) = rest.split_at(rest.find(['Y', 'M', 'D']).unwrap_or(rest.len()));
    let time = time.strip_suffix('z').unwrap_or(time);
    let time = time.strip_suffix('p').unwrap_or(time);
    let is_place = match (before.len(), after.len()) {
        (3, 0) => true,
        (0, 3) => time_marks.first() == Some(&':'),
        (2, 1) => time_marks.first() == Some(&':') && before == "MD" && has_full_year,
        _ => false,
    };
    let date = format!("{before}{after}");
    is_place
        && ["", "hm", "hms"].contains(&time)
        && ["DMY", "MDY", "YMD"].contains(&date.as_str())
        && time_marks.windows(2).all(|marks| marks[0] == marks[1])
        // "10:11:12" is a time.
        && (!has_date_colon || date == "YMD" && has_full_year)
}
