# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `textwrap`

Copyright (c) 2016 Martin Geisler, under the [MIT license](licenses/textwrap/LICENSE).

| Files | Follow |
|:--|:--|
| `textwrap/src` | The interface and behaviour of version 0.16.4 with its feature `unicode-width` and without `unicode-linebreak` and `smawk`: `wrap`, `fill`, `Options`, `indent`, `dedent`, `display_width`, `WordSeparator::AsciiSpace`, `WordSplitter::HyphenSplitter`, `break_words` and `wrap_first_fit`, from `src/wrap.rs`, `src/fill.rs`, `src/options.rs`, `src/indentation.rs`, `src/core.rs`, `src/word_separators.rs`, `src/word_splitters.rs` and `src/wrap_algorithms.rs` |
| `textwrap/specs` | The rules of `wrap_first_fit`, `AsciiSpace`, `display_width`, `wrap`, `fill`, `indent` and `dedent`, written as definitions |

The file headers say GPL-3.0-only, which covers what is new in them. The parts that follow the crate stay under its
MIT license as well, and are marked as changed by this list. The code is new: words are places in the bytes of a line
instead of string slices, widths are whole numbers instead of `f64`, and first fit gives where the lines start.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## unicode-width-rattle, and the Rust crate `unicode-width`

[`unicode_width`](unicode_width) is the package of the same name from
[unicode-width-rattle](https://github.com/jiayaoqijia/unicode-width-rattle), at its commit `ca9071a`, copied with its
specifications and proofs and not changed. It is under the GPL-3.0-only, as this repository is.

It follows the Rust crate `unicode-width` 0.2.3, by kwantam, Manish Goregaokar and The Rust Project Developers, under
the [MIT](licenses/unicode-width/LICENSE-MIT) or [Apache-2.0](licenses/unicode-width/LICENSE-APACHE) license, as you
choose; its notice is in [`licenses/unicode-width/COPYRIGHT`](licenses/unicode-width/COPYRIGHT). Its data is from the
Unicode Character Database, Copyright (c) 1991-2025 Unicode, Inc., and
[`licenses/unicode-width/LICENSE-UNICODE`](licenses/unicode-width/LICENSE-UNICODE) has Unicode's license for it.

`tests/oracle` and `bench/rust` depend on the crate `unicode-width` too, and `cargo` downloads it.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
