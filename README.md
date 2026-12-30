# dateinfer

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![crates.io downloads](https://img.shields.io/crates/d/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![docs.rs](https://img.shields.io/docsrs/dateinfer?style=social&logo=docsdotrs)](https://docs.rs/dateinfer)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/dateinfer/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/dateinfer/actions/workflows/ci.yml)

Finds the format of a column of dates from all its values, and says when there is more than one.

```rust
let column = dateinfer::infer(["03/04/2026", "11/04/2026", "25/04/2026"])?;

column.only();     // Some(%d/%m/%Y)
```

Is "03/04/2026" in April or in March? One date does not say it, but in the same column there is
almost always one that does, such as "25/04/2026". The libraries that read each date by itself have
to guess: with one million dates from 2020 to 2026, written with the day first, to try with the month
first and then with the day **reads 36 % of them wrong, without any error**.

This one never guesses. If a column has two meanings, `only` returns `None`, and `formats` has them
all.

It is an independent implementation, not the official version for Rust of
[dateinfer](https://github.com/jeffreystarr/dateinfer) for Python, which has the same purpose.

## Usage

```sh
cargo add dateinfer
```

The formats are for [chrono](https://crates.io/crates/chrono) and
[jiff](https://crates.io/crates/jiff), as they are. For Python, `%:z` is `%z` and `%.f` is `.%f`.

```rust
let mut column = Column::new();
for value in values {
    if !column.add(value) {
        println!("{value} does not fit with the others");
    }
}
for format in column.formats() {
    println!("{format}: from {:?} to {:?}", format.earliest(), format.latest());
}
```

- `Column` does not save the values, so they can be from a file of any size, and it goes on if some
  of them are wrong.
- `earliest` and `latest` are good to ask a person: "from 3 to 11 of April, or from March to
  November?".
- `years` is to accept only some years.
- It reads ISO 8601, the dates of emails and web servers, the ones with slashes, dots and dashes, the
  ones without anything between the numbers, and names in English, with a time or without it.
- It has no dependencies. One million dates take 0.15 seconds, about the same as chrono to read them.

`cargo run --example column` has two columns with problems.

## How many dates does it need?

How many of 20,000 random columns have two meanings, with the day first:

| Dates | From 2020 to 2026 | In 60 days | One day after another |
|---|---|---|---|
| 1 | 39 % | 40 % | 39 % |
| 3 | 5.8 % | 6.1 % | 33 % |
| 5 | 1.0 % | 1.1 % | 27 % |
| 10 | less than 0.1 % | less than 0.1 % | 10 % |
| 20 | 0 % | 0 % | 0 % |

**With the day first and two digits for the year, it was always more than one**: "25/04/26" is also
the 26 of April of 2025. `years` can help. With the month first, "04/25/26" only has one.

The first of `formats` is the one with the least days from the first date to the last. In the
columns above with two meanings and three dates or more, it is the correct one in 98.9 % or more when
the dates are near each other. When they are in seven years, it is only 52 % with three dates, the
same as a coin, and with two digits for the year it is 94 %.

## What it does not do

- It does not read the dates: it only says how to do it.
- It does not say if a column is of dates. "1.10.12" can be a version.
- It does not know years before 1583 without `years`, so "0001-01-01", which some programs use to
  mean "nothing", does not fit.
- The first good value decides the shape. If it is the wrong one, the others do not fit.
- A column with two shapes, such as "3 Apr 2026" and "2026-04-03", does not have a format.
- It does not know the order year, day and month, the ordinals such as "3rd", names in other
  languages, seconds since 1970, offsets such as "+02", fractions with a
  comma, or hours such as "14h30".
- It does not accept "2:30 p.m." with dots, nor "2:30p", because `chrono` and `jiff` only know "PM".
  JavaScript writes them so in the Spanish of Mexico. Replace them first.
- It reads any type of space, and so does `chrono`, but `jiff` does not read the special ones, such
  as U+00A0.
- An offset has to be after a time. In "2026-04-03+02:00", it is read as a time.
- A name of a time zone has to be the same in all the values, and it is in the format as a text.

## How it is tested

- With 20,000 random columns, the formats are exactly the ones that chrono can read, from a list of
  347, and the real one is always there.
- With 1,500 values, some of them wrong, they are exactly the ones that Python can read.
- The formats of known programs are read with chrono and with jiff.

## Minimum supported Rust version

Rust 1.88. It has no dependencies. The tests use chrono, jiff and proptest.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/dateinfer/discussions) for questions.

## License

[dateinfer](https://github.com/fernandodilland/dateinfer) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
