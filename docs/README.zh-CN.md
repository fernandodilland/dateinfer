# dateinfer

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![crates.io downloads](https://img.shields.io/crates/d/dateinfer?style=social&logo=rust)](https://crates.io/crates/dateinfer)
[![docs.rs](https://img.shields.io/docsrs/dateinfer?style=social&logo=docsdotrs)](https://docs.rs/dateinfer)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/dateinfer/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/dateinfer/actions/workflows/ci.yml)

根据一列日期的所有值找出它的格式，并在可能的格式不止一种时告诉你。

```rust
let column = dateinfer::infer(["03/04/2026", "11/04/2026", "25/04/2026"])?;

column.only();     // Some(%d/%m/%Y)
```

“03/04/2026”是四月还是三月？单看一个日期无法判断，但同一列里几乎总有一个能说明问题的，比如“25/04/2026”。逐个读取日期的库只能靠猜：取一百万个 2020 年到 2026 年之间、日在前的日期，先按月在前尝试，不行再按日在前，结果会**读错 36%，而且不报任何错误**。

这个库从不猜测。如果一列有两种含义，`only` 会返回 `None`，而 `formats` 会列出全部格式。

这是一个独立的实现，并不是 Python 库 [dateinfer](https://github.com/jeffreystarr/dateinfer) 的官方 Rust 版本，只是用途相同。

## 用法

```sh
cargo add dateinfer
```

得到的格式可以直接用于 [chrono](https://crates.io/crates/chrono) 和 [jiff](https://crates.io/crates/jiff)。在 Python 中，`%:z` 要写成 `%z`，`%.f` 要写成 `.%f`。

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

- `Column` 不保存这些值，所以数据可以来自任意大小的文件；即使其中有些值是错的，它也会继续处理。
- `earliest` 和 `latest` 适合用来向人确认：“是 4 月 3 日到 11 日，还是 3 月到 11 月？”
- `years` 用来限定只接受某些年份。
- 它能读取 ISO 8601、电子邮件和 Web 服务器的日期，用斜杠、点或短横线分隔的日期，数字之间没有分隔符的日期，以及英文的月份和星期名称，带不带时间都可以。
- 没有任何依赖。处理一百万个日期需要 0.15 秒，和 chrono 读取它们的时间差不多。

`cargo run --example column` 展示了两个有问题的列。

## 需要多少个日期？

在 20,000 个随机生成、日在前的列中，有两种含义的占多少：

| 日期数 | 2020 年到 2026 年 | 60 天之内 | 逐日连续 |
|---|---|---|---|
| 1 | 39% | 40% | 39% |
| 3 | 5.8% | 6.1% | 33% |
| 5 | 1.0% | 1.1% | 27% |
| 10 | 不到 0.1% | 不到 0.1% | 10% |
| 20 | 0% | 0% | 0% |

**如果日在前且年份只有两位数，可能的格式总是不止一种**：“25/04/26”也可以是 2025 年 4 月 26 日。这时 `years` 可能有帮助。如果月在前，“04/25/26”就只有一种格式。

`formats` 中的第一个，是让首尾两个日期相隔天数最少的那个。在上表中有两种含义且至少有三个日期的列里，如果日期彼此接近，它有 98.9% 或更高的概率是正确的。如果日期分散在七年里，只有三个日期时正确率仅为 52%，和抛硬币一样；年份为两位数时则是 94%。

## 它不做什么

- 它不读取日期，只告诉你该怎么读。
- 它不判断一列是不是日期。“1.10.12”也可能是版本号。
- 不设置 `years` 时，它不识别 1583 年之前的年份，所以有些程序用来表示“空”的“0001-01-01”无法匹配。
- 第一个有效值决定整列的形式。如果错的恰好是它，其余的值就都无法匹配。
- 混有两种形式的列没有对应的格式，例如“3 Apr 2026”和“2026-04-03”。
- 它不识别年、日、月的顺序，“3rd”这样的序数词，其他语言的名称，自 1970 年起的秒数，“+02”这样的偏移量，用逗号表示的小数，也不识别“14h30”这样的时间。
- 它不接受带点的“2:30 p.m.”，也不接受“2:30p”，因为 `chrono` 和 `jiff` 只认识“PM”。JavaScript 在墨西哥西班牙语环境下就是这样输出的。请先替换掉。
- 它能读取任何类型的空格，`chrono` 也可以，但 `jiff` 读不了 U+00A0 这类特殊空格。
- 偏移量必须跟在时间后面。在“2026-04-03+02:00”中，它会被当作时间来读。
- 时区名称在所有值中必须相同，并会作为固定文本写入格式。

## 如何测试

- 用 20,000 个随机列测试：在一份包含 347 种格式的列表中，得到的格式与 chrono 能读取的完全一致，而且真正的格式始终在其中。
- 用 1,500 个值测试（其中有些是错的）：得到的格式与 Python 能读取的完全一致。
- 常见程序的格式都用 chrono 和 jiff 实际读取过。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 没有任何依赖。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/dateinfer/discussions) 提问。

## 许可证

[dateinfer](https://github.com/fernandodilland/dateinfer) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
