# dateinfer

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![crates.io downloads](https://img.shields.io/crates/d/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![docs.rs](https://img.shields.io/docsrs/dateinfer?style=social&logo=docsdotrs)](https://docs.rs/dateinfer)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/dateinfer/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/dateinfer/actions/workflows/ci.yml)

Ermittelt das Format einer Datumsspalte aus allen ihren Werten und sagt Bescheid, wenn mehr als
eines infrage kommt.

```rust
let column = dateinfer::infer(["03/04/2026", "11/04/2026", "25/04/2026"])?;

column.only();     // Some(%d/%m/%Y)
```

Liegt „03/04/2026“ im April oder im März? Ein einzelnes Datum verrät das nicht, aber in derselben
Spalte steht fast immer eines, das es tut, etwa „25/04/2026“. Bibliotheken, die jedes Datum für sich
lesen, müssen raten: Wer eine Million Datumsangaben von 2020 bis 2026, bei denen der Tag vorn steht,
erst mit dem Monat vorn und dann mit dem Tag vorn zu lesen versucht, **liest 36 % davon falsch, ohne
jede Fehlermeldung**.

Dieses Crate rät nie. Ist eine Spalte mehrdeutig, gibt `only` den Wert `None` zurück, und `formats`
enthält alle Möglichkeiten.

Es ist eine unabhängige Implementierung, nicht die offizielle Rust-Version von
[dateinfer](https://github.com/jeffreystarr/dateinfer) für Python, das denselben Zweck hat.

## Verwendung

```sh
cargo add dateinfer
```

Die Formate funktionieren unverändert mit [chrono](https://crates.io/crates/chrono) und
[jiff](https://crates.io/crates/jiff). Für Python wird `%:z` zu `%z` und `%.f` zu `.%f`.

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

- `Column` speichert die Werte nicht. Sie können also aus einer beliebig großen Datei kommen, und
  einzelne fehlerhafte Werte stören nicht.
- `earliest` und `latest` eignen sich für eine Rückfrage beim Menschen: „vom 3. bis 11. April oder
  von März bis November?“.
- Mit `years` lässt du nur bestimmte Jahre zu.
- Gelesen werden ISO 8601, die Datumsangaben von E-Mails und Webservern, solche mit Schrägstrichen,
  Punkten und Bindestrichen, solche ganz ohne Trennzeichen zwischen den Zahlen und englische Namen,
  jeweils mit oder ohne Uhrzeit.
- Es hat keine Abhängigkeiten. Eine Million Datumsangaben dauern 0,15 Sekunden, etwa so lange, wie
  chrono zum Lesen braucht.

`cargo run --example column` zeigt zwei problematische Spalten.

## Wie viele Datumsangaben braucht es?

So viele von 20.000 zufälligen Spalten sind mehrdeutig, wenn der Tag vorn steht:

| Datumsangaben | Von 2020 bis 2026 | Innerhalb von 60 Tagen | Ein Tag nach dem anderen |
|---|---|---|---|
| 1 | 39 % | 40 % | 39 % |
| 3 | 5,8 % | 6,1 % | 33 % |
| 5 | 1,0 % | 1,1 % | 27 % |
| 10 | weniger als 0,1 % | weniger als 0,1 % | 10 % |
| 20 | 0 % | 0 % | 0 % |

**Mit dem Tag vorn und zweistelliger Jahreszahl gab es immer mehr als ein Format**: „25/04/26“ ist
auch der 26. April 2025. Hier kann `years` helfen. Mit dem Monat vorn hat „04/25/26“ nur eines.

An erster Stelle steht in `formats` das Format, bei dem zwischen dem ersten und dem letzten Datum die
wenigsten Tage liegen. Bei den mehrdeutigen Spalten von oben mit mindestens drei Datumsangaben ist es
in 98,9 % der Fälle oder mehr das richtige, wenn sie zeitlich nah beieinanderliegen. Verteilen sie sich
auf sieben Jahre, sind es bei drei Datumsangaben nur 52 %, also nicht besser als ein Münzwurf, und
bei zweistelliger Jahreszahl 94 %.

## Was es nicht kann

- Es liest die Datumsangaben nicht ein, sondern sagt nur, wie das geht.
- Es sagt nicht, ob eine Spalte überhaupt Datumsangaben enthält. „1.10.12“ kann auch eine Version
  sein.
- Ohne `years` kennt es keine Jahre vor 1583. „0001-01-01“, das manche Programme für „nichts“
  verwenden, passt deshalb nicht.
- Der erste brauchbare Wert bestimmt den Aufbau. Ist ausgerechnet er der falsche, passen die anderen
  nicht.
- Eine Spalte mit zweierlei Aufbau, etwa „3 Apr 2026“ und „2026-04-03“, hat kein Format.
- Es kennt weder die Reihenfolge Jahr, Tag, Monat noch Ordnungszahlen wie „3rd“, Namen in anderen
  Sprachen, Sekunden seit 1970, Zeitzonen-Offsets wie „+02“, Sekundenbruchteile mit Komma oder
  Uhrzeiten wie „14h30“.
- „2:30 p.m.“ mit Punkten akzeptiert es nicht, „2:30p“ ebenso wenig, denn `chrono` und `jiff` kennen
  nur „PM“. JavaScript schreibt Uhrzeiten im mexikanischen Spanisch so. Ersetze sie vorher.
- Es liest jede Art von Leerzeichen, `chrono` ebenfalls, `jiff` dagegen keine besonderen wie U+00A0.
- Ein Offset muss auf eine Uhrzeit folgen. In „2026-04-03+02:00“ wird er als Uhrzeit gelesen.
- Der Name einer Zeitzone muss in allen Werten gleich sein und steht im Format als fester Text.

## Wie es getestet wird

- Bei 20.000 zufälligen Spalten sind die Formate genau die aus einer Liste von 347, die chrono lesen
  kann, und das tatsächliche ist immer dabei.
- Bei 1.500 Werten, einige davon fehlerhaft, sind es genau die, die Python lesen kann.
- Die Formate bekannter Programme werden mit chrono und mit jiff gelesen.

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/dateinfer/discussions) für
Fragen.

## Lizenz

[dateinfer](https://github.com/fernandodilland/dateinfer) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
