# dateinfer

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![crates.io downloads](https://img.shields.io/crates/d/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![docs.rs](https://img.shields.io/docsrs/dateinfer?style=social&logo=docsdotrs)](https://docs.rs/dateinfer)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/dateinfer/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/dateinfer/actions/workflows/ci.yml)

Trouve le format d'une colonne de dates à partir de toutes ses valeurs, et signale quand il y en a
plusieurs possibles.

```rust
let column = dateinfer::infer(["03/04/2026", "11/04/2026", "25/04/2026"])?;

column.only();     // Some(%d/%m/%Y)
```

« 03/04/2026 », est-ce en avril ou en mars ? Une date seule ne le dit pas, mais dans la même colonne
il y en a presque toujours une qui le dit, comme « 25/04/2026 ». Les bibliothèques qui lisent chaque
date séparément doivent deviner : avec un million de dates de 2020 à 2026, écrites avec le jour en
premier, essayer d'abord avec le mois en tête, puis avec le jour, **en lit 36 % de travers, sans
aucune erreur**.

Celle-ci ne devine jamais. Si une colonne a deux sens, `only` renvoie `None`, et `formats` les
contient tous.

C'est une implémentation indépendante, et non la version officielle pour Rust de
[dateinfer](https://github.com/jeffreystarr/dateinfer) pour Python, qui a le même but.

## Utilisation

```sh
cargo add dateinfer
```

Les formats conviennent tels quels à [chrono](https://crates.io/crates/chrono) et à
[jiff](https://crates.io/crates/jiff). Pour Python, `%:z` devient `%z` et `%.f` devient `.%f`.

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

- `Column` ne conserve pas les valeurs : elles peuvent donc venir d'un fichier de n'importe quelle
  taille, et elle continue même si certaines sont erronées.
- `earliest` et `latest` servent à poser la question à une personne : « du 3 au 11 avril, ou de mars
  à novembre ? ».
- `years` sert à n'accepter que certaines années.
- Elle lit l'ISO 8601, les dates des e-mails et des serveurs web, celles avec des barres obliques,
  des points ou des tirets, celles sans rien entre les nombres, et les noms en anglais, avec ou sans
  heure.
- Elle n'a aucune dépendance. Un million de dates prend 0,15 seconde, à peu près le temps qu'il faut
  à chrono pour les lire.

`cargo run --example column` montre deux colonnes à problèmes.

## Combien de dates lui faut-il ?

Combien de colonnes aléatoires, sur 20 000, ont deux sens, avec le jour en premier :

| Dates | De 2020 à 2026 | Sur 60 jours | Un jour après l'autre |
|---|---|---|---|
| 1 | 39 % | 40 % | 39 % |
| 3 | 5,8 % | 6,1 % | 33 % |
| 5 | 1,0 % | 1,1 % | 27 % |
| 10 | moins de 0,1 % | moins de 0,1 % | 10 % |
| 20 | 0 % | 0 % | 0 % |

**Avec le jour en premier et deux chiffres pour l'année, il y en a toujours eu plusieurs** :
« 25/04/26 » est aussi le 26 avril 2025. `years` peut aider. Avec le mois en premier, « 04/25/26 »
n'en a qu'un.

Le premier de `formats` est celui qui a le moins de jours entre la première date et la dernière. Dans
les colonnes ci-dessus qui ont deux sens et trois dates ou plus, c'est le bon dans 98,9 % des cas ou
plus quand les dates sont proches les unes des autres. Quand elles s'étalent sur sept ans, il n'est
bon que dans 52 % des cas avec trois dates, autant qu'à pile ou face, et avec deux chiffres pour
l'année, dans 94 %.

## Ce qu'elle ne fait pas

- Elle ne lit pas les dates : elle dit seulement comment les lire.
- Elle ne dit pas si une colonne contient des dates. « 1.10.12 » peut être une version.
- Elle ne connaît pas les années avant 1583 sans `years` ; « 0001-01-01 », que certains programmes
  utilisent pour dire « rien », ne convient donc pas.
- La première valeur valable décide de la forme. Si c'est elle la mauvaise, les autres ne
  conviennent pas.
- Une colonne avec deux formes, comme « 3 Apr 2026 » et « 2026-04-03 », n'a pas de format.
- Elle ne connaît pas l'ordre année, jour et mois, les ordinaux comme « 3rd », les noms dans d'autres
  langues, les secondes depuis 1970, les décalages horaires comme « +02 », les fractions avec une
  virgule, ni les heures comme « 14h30 ».
- Elle n'accepte ni « 2:30 p.m. » avec des points, ni « 2:30p », car `chrono` et `jiff` ne
  connaissent que « PM ». JavaScript les écrit ainsi dans l'espagnol du Mexique. Remplacez-les avant.
- Elle lit tous les types d'espaces, et `chrono` aussi, mais `jiff` ne lit pas les espaces spéciales,
  comme U+00A0.
- Un décalage horaire doit suivre une heure. Dans « 2026-04-03+02:00 », il est lu comme une heure.
- Le nom d'un fuseau horaire doit être le même dans toutes les valeurs, et il figure dans le format
  comme du texte.

## Comment elle est testée

- Avec 20 000 colonnes aléatoires, les formats sont exactement ceux que chrono peut lire, dans une
  liste de 347, et le vrai y est toujours.
- Avec 1 500 valeurs, dont certaines erronées, ce sont exactement ceux que Python peut lire.
- Les formats de programmes connus sont lus avec chrono et avec jiff.

## Version minimale de Rust prise en charge

Rust 1.88. Le crate n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/dateinfer/discussions) pour
vos questions.

## Licence

[dateinfer](https://github.com/fernandodilland/dateinfer) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
