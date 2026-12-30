# dateinfer

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![crates.io downloads](https://img.shields.io/crates/d/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![docs.rs](https://img.shields.io/docsrs/dateinfer?style=social&logo=docsdotrs)](https://docs.rs/dateinfer)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/dateinfer/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/dateinfer/actions/workflows/ci.yml)

Encuentra el formato de una columna de fechas a partir de todos sus valores, y avisa cuando hay más
de uno posible.

```rust
let column = dateinfer::infer(["03/04/2026", "11/04/2026", "25/04/2026"])?;

column.only();     // Some(%d/%m/%Y)
```

¿«03/04/2026» es de abril o de marzo? Una sola fecha no lo dice, pero en la misma columna casi
siempre hay una que sí, como «25/04/2026». Las librerías que leen cada fecha por separado tienen que
adivinar: con un millón de fechas de 2020 a 2026, escritas con el día primero, probar con el mes
primero y luego con el día **lee mal 36 %, sin ningún error**.

Esta nunca adivina. Si una columna tiene dos significados, `only` devuelve `None`, y `formats` los
tiene todos.

Es una implementación independiente, no la versión oficial para Rust de [dateinfer](https://github.com/jeffreystarr/dateinfer) de Python,
que sirve para lo mismo.

## Cómo se usa

```sh
cargo add dateinfer
```

Los formatos sirven tal cual en [chrono](https://crates.io/crates/chrono) y
[jiff](https://crates.io/crates/jiff). Para Python, `%:z` es `%z` y `%.f` es `.%f`.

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

- `Column` no guarda los valores, así que pueden venir de un archivo de cualquier tamaño, y sigue
  aunque algunos estén mal.
- `earliest` y `latest` sirven para preguntarle a una persona: «¿del 3 al 11 de abril, o de marzo a
  noviembre?».
- `years` es para aceptar solo algunos años.
- Lee ISO 8601, las fechas de correos y servidores web, las que llevan diagonales, puntos o guiones,
  las que no llevan nada entre los números y los nombres en inglés, con hora o sin ella.
- No tiene dependencias. Un millón de fechas tarda 0.15 segundos, más o menos lo que chrono
  en leerlas.

`cargo run --example column` tiene dos columnas con problemas.

## ¿Cuántas fechas necesita?

Cuántas de 20,000 columnas al azar tienen dos significados, con el día primero:

| Fechas | De 2020 a 2026 | En 60 días | Un día tras otro |
|---|---|---|---|
| 1 | 39 % | 40 % | 39 % |
| 3 | 5.8 % | 6.1 % | 33 % |
| 5 | 1.0 % | 1.1 % | 27 % |
| 10 | menos de 0.1 % | menos de 0.1 % | 10 % |
| 20 | 0 % | 0 % | 0 % |

**Con el día primero y dos cifras para el año, siempre hubo más de uno**: «25/04/26» también es el 26
de abril de 2025. `years` puede ayudar. Con el mes primero, «04/25/26» solo tiene uno.

El primero de `formats` es el que tiene menos días entre la primera fecha y la última. En las
columnas de arriba con dos significados y tres fechas o más, es el correcto en 98.9 % o más
si las fechas son cercanas. Si están repartidas en siete años, con tres fechas solo acierta 52 %, igual que
una moneda, y con dos cifras para el año, 94 %.

## Lo que no hace

- No lee las fechas: solo dice cómo hacerlo.
- No dice si una columna es de fechas. «1.10.12» puede ser una versión.
- No conoce los años antes de 1583 sin `years`, así que «0001-01-01», que algunos programas usan para
  decir «nada», no cabe.
- El primer valor bueno decide la forma. Si el equivocado es ese, los demás no caben.
- Una columna con dos formas, como «3 Apr 2026» y «2026-04-03», no tiene un formato.
- No conoce el orden año, día y mes, los ordinales como «3rd», los nombres en otros idiomas, los
  segundos desde 1970, las diferencias de hora como «+02», las fracciones con coma ni las horas como
  «14h30».
- No acepta «2:30 p.m.» con puntos ni «2:30p», porque `chrono` y `jiff` solo conocen «PM». JavaScript
  las escribe así en el español de México. Cámbialas antes.
- Lee cualquier tipo de espacio, y `chrono` también, pero `jiff` no lee los especiales, como U+00A0.
- La diferencia de hora va después de una hora. En «2026-04-03+02:00» se lee como una hora.
- El nombre de una zona horaria debe ser igual en todos los valores, y queda en el formato como
  texto.

## Cómo se prueba

- Con 20,000 columnas al azar, los formatos son exactamente los que chrono puede leer, de una lista
  de 347, y el verdadero siempre está.
- Con 1,500 valores, algunos mal, son exactamente los que Python puede leer.
- Los formatos de programas conocidos se leen con chrono y con jiff.

## Versión mínima de Rust

Rust 1.88. No tiene dependencias. Las pruebas usan chrono, jiff y proptest.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/dateinfer/discussions) para las preguntas.

## Licencia

[dateinfer](https://github.com/fernandodilland/dateinfer) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
