# dateinfer

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![crates.io downloads](https://img.shields.io/crates/d/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![docs.rs](https://img.shields.io/docsrs/dateinfer?style=social&logo=docsdotrs)](https://docs.rs/dateinfer)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/dateinfer/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/dateinfer/actions/workflows/ci.yml)

日付の列のフォーマットを、すべての値をもとに突き止めます。候補が複数あるときは、それも知らせます。

```rust
let column = dateinfer::infer(["03/04/2026", "11/04/2026", "25/04/2026"])?;

column.only();     // Some(%d/%m/%Y)
```

「03/04/2026」は4月でしょうか、それとも3月でしょうか。日付ひとつでは分かりませんが、同じ列にはたいてい「25/04/2026」のように決め手になる値があります。日付をひとつずつ別々に読むライブラリは、推測するしかありません。2020年から2026年までの日付百万件を日が先の形式で書いた場合、まず月が先として試し、だめなら日が先として試すと、**36%を読み違え、しかもエラーは一切出ません**。

このクレートは決して推測しません。列の解釈が二通りあるとき、`only`は`None`を返し、`formats`にはそのすべてが入ります。

これは独立した実装であり、同じ目的を持つPythonの[dateinfer](https://github.com/jeffreystarr/dateinfer)の公式Rust版ではありません。

## 使い方

```sh
cargo add dateinfer
```

フォーマットは[chrono](https://crates.io/crates/chrono)と[jiff](https://crates.io/crates/jiff)でそのまま使えます。Pythonでは、`%:z`は`%z`に、`%.f`は`.%f`になります。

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

- `Column`は値を保存しないので、どんな大きさのファイルから読み込んでもかまいません。一部の値が間違っていても処理を続けます。
- `earliest`と`latest`は、人に確認するときに便利です。例：「4月3日から11日までですか、それとも3月から11月までですか？」
- `years`は、特定の年だけを受け付けるためのものです。
- ISO 8601、メールやWebサーバーの日付、スラッシュ・ドット・ハイフン区切りの日付、数字の間に区切りがない日付、英語の月名や曜日名を、時刻の有無にかかわらず読めます。
- 依存クレートはありません。百万件の日付にかかる時間は0.15秒で、chronoがそれらを読む時間とほぼ同じです。

`cargo run --example column`で、問題のある列の例を二つ見られます。

## 日付はいくつ必要か

日が先の形式で、ランダムな20,000列のうち二通りに解釈できるものの割合です。

| 日付の数 | 2020年から2026年 | 60日以内 | 一日ずつ連続 |
|---|---|---|---|
| 1 | 39% | 40% | 39% |
| 3 | 5.8% | 6.1% | 33% |
| 5 | 1.0% | 1.1% | 27% |
| 10 | 0.1%未満 | 0.1%未満 | 10% |
| 20 | 0% | 0% | 0% |

**日が先で年が二桁の場合は、必ず複数の候補が残りました**。「25/04/26」は2025年4月26日とも読めるからです。`years`が役に立つことがあります。月が先なら、「04/25/26」の候補はひとつだけです。

`formats`の先頭は、最初の日付から最後の日付までの日数が最も短くなるものです。上の表の列のうち、二通りに解釈できて日付が三つ以上あるものでは、日付どうしが近ければ98.9%以上の割合でこれが正解です。日付が七年間に散らばっている場合、日付が三つでは52%にとどまり、コイン投げと変わりません。年が二桁なら94%です。

## できないこと

- 日付そのものは読み取りません。読み方を示すだけです。
- 列が日付かどうかは判定しません。「1.10.12」はバージョン番号かもしれません。
- `years`を指定しない限り、1583年より前の年は扱いません。そのため、一部のプログラムが「値なし」の意味で使う「0001-01-01」は当てはまりません。
- 最初の有効な値が形を決めます。それが間違った値だと、残りの値が当てはまらなくなります。
- 「3 Apr 2026」と「2026-04-03」のように、二つの形が混ざった列にはフォーマットがありません。
- 年・日・月の順、「3rd」のような序数、英語以外の月名や曜日名、1970年からの秒数、「+02」のようなオフセット、カンマを使った小数、「14h30」のような時刻には対応していません。
- ドット付きの「2:30 p.m.」や「2:30p」は受け付けません。`chrono`と`jiff`が「PM」しか認識しないためです。JavaScriptはメキシコのスペイン語でこのように書き出します。先に置き換えてください。
- どんな種類の空白も読めます。`chrono`も同様ですが、`jiff`はU+00A0のような特殊な空白を読めません。
- オフセットは時刻の後ろになければなりません。「2026-04-03+02:00」では、時刻として読まれます。
- タイムゾーン名はすべての値で同じでなければならず、フォーマットには固定の文字列として入ります。

## テスト方法

- ランダムな20,000列で、得られるフォーマットは、347種類の一覧のうちchronoで読めるものと完全に一致し、正解が必ず含まれています。
- 間違った値も含む1,500個の値で、Pythonで読めるものと完全に一致します。
- よく知られたプログラムのフォーマットを、chronoとjiffの両方で読んで確かめています。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/dateinfer/discussions) をご利用ください。

## ライセンス

[dateinfer](https://github.com/fernandodilland/dateinfer) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
