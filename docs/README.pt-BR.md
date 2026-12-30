# dateinfer

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![crates.io downloads](https://img.shields.io/crates/d/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![docs.rs](https://img.shields.io/docsrs/dateinfer?style=social&logo=docsdotrs)](https://docs.rs/dateinfer)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/dateinfer/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/dateinfer/actions/workflows/ci.yml)

Encontra o formato de uma coluna de datas a partir de todos os seus valores e avisa quando há mais de
um possível.

```rust
let column = dateinfer::infer(["03/04/2026", "11/04/2026", "25/04/2026"])?;

column.only();     // Some(%d/%m/%Y)
```

"03/04/2026" é em abril ou em março? Uma data sozinha não diz, mas na mesma coluna quase sempre há
uma que diz, como "25/04/2026". As bibliotecas que leem cada data isoladamente precisam adivinhar:
com um milhão de datas de 2020 a 2026, escritas com o dia primeiro, tentar com o mês primeiro e
depois com o dia **lê 36% delas errado, sem nenhum erro**.

Esta nunca adivinha. Se uma coluna tem dois significados, `only` retorna `None`, e `formats` traz
todos eles.

É uma implementação independente, não a versão oficial para Rust do
[dateinfer](https://github.com/jeffreystarr/dateinfer) para Python, que tem o mesmo propósito.

## Como usar

```sh
cargo add dateinfer
```

Os formatos servem para o [chrono](https://crates.io/crates/chrono) e o
[jiff](https://crates.io/crates/jiff) do jeito que estão. Para Python, `%:z` é `%z` e `%.f` é `.%f`.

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

- `Column` não guarda os valores, então eles podem vir de um arquivo de qualquer tamanho, e ela
  continua mesmo que alguns estejam errados.
- `earliest` e `latest` são úteis para perguntar a uma pessoa: "de 3 a 11 de abril, ou de março a
  novembro?".
- `years` serve para aceitar só alguns anos.
- Lê ISO 8601, as datas de e-mails e de servidores web, as que têm barras, pontos ou hífens, as que
  não têm nada entre os números, e também os nomes em inglês, com ou sem hora.
- Não tem dependências. Um milhão de datas leva 0,15 segundo, mais ou menos o mesmo que o chrono
  leva para lê-las.

`cargo run --example column` mostra duas colunas com problemas.

## De quantas datas ela precisa?

Quantas de 20.000 colunas aleatórias têm dois significados, com o dia primeiro:

| Datas | De 2020 a 2026 | Em 60 dias | Um dia após o outro |
|---|---|---|---|
| 1 | 39% | 40% | 39% |
| 3 | 5,8% | 6,1% | 33% |
| 5 | 1,0% | 1,1% | 27% |
| 10 | menos de 0,1% | menos de 0,1% | 10% |
| 20 | 0% | 0% | 0% |

**Com o dia primeiro e dois dígitos para o ano, sempre houve mais de um**: "25/04/26" também é
26 de abril de 2025. `years` pode ajudar. Com o mês primeiro, "04/25/26" só tem um.

O primeiro de `formats` é o que tem menos dias entre a primeira data e a última. Nas colunas acima
com dois significados e três datas ou mais, ele é o correto em 98,9% dos casos ou mais quando as
datas são próximas entre si. Quando elas se espalham por sete anos, acerta só 52% com três datas, o
mesmo que uma moeda, e com dois dígitos para o ano acerta 94%.

## O que ela não faz

- Não lê as datas: só diz como lê-las.
- Não diz se uma coluna é de datas. "1.10.12" pode ser uma versão.
- Não conhece anos anteriores a 1583 sem `years`, então "0001-01-01", que alguns programas usam para
  dizer "nada", não se encaixa.
- O primeiro valor válido decide a forma. Se justamente ele for o errado, os outros não se encaixam.
- Uma coluna com duas formas, como "3 Apr 2026" e "2026-04-03", não tem um formato.
- Não conhece a ordem ano, dia e mês, os ordinais como "3rd", nomes em outros idiomas, segundos
  desde 1970, diferenças de fuso como "+02", frações com vírgula nem horas como "14h30".
- Não aceita "2:30 p.m." com pontos, nem "2:30p", porque `chrono` e `jiff` só conhecem "PM". O
  JavaScript escreve assim no espanhol do México. Substitua antes.
- Lê qualquer tipo de espaço, e o `chrono` também, mas o `jiff` não lê os especiais, como U+00A0.
- Uma diferença de fuso precisa vir depois de uma hora. Em "2026-04-03+02:00", ela é lida como uma
  hora.
- O nome de um fuso horário precisa ser igual em todos os valores e fica no formato como texto.

## Como é testada

- Com 20.000 colunas aleatórias, os formatos são exatamente os que o chrono consegue ler, de uma
  lista de 347, e o verdadeiro sempre está lá.
- Com 1.500 valores, alguns deles errados, são exatamente os que o Python consegue ler.
- Os formatos de programas conhecidos são lidos com chrono e com jiff.

## Versão mínima de Rust suportada

Rust 1.88. O crate não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/dateinfer/discussions) para
perguntas.

## Licença

O [dateinfer](https://github.com/fernandodilland/dateinfer) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
