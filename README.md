<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">textwrap-rattle</h1>

<p align="center">
  <strong>Text wrapping with a proof of how the lines are chosen</strong>
  <br />
  The Rust crate <a href="https://github.com/mgeisler/textwrap"><code>textwrap</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20textwrap%200.16.4-20%2C000%20cases-blue" alt="tested against textwrap 0.16.4: 20,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/mgeisler/textwrap"><img src="https://img.shields.io/badge/port%20of-textwrap-dea584?logo=rust&amp;logoColor=white" alt="port of: textwrap" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** `wrap` and `wrap_bytes` lose nothing of the text but spaces at the ends of lines and the line endings;
> each line holds one piece that can't be broken, or fits its width; the lines start where first fit says; `fill` is
> the lines of `wrap` joined; `indent`, `dedent` and `display_width` are exact definitions; no `String` is made from
> bytes that might not be UTF-8. Widths come from Unicode's tables by default, through
> [unicode-width-rattle](https://github.com/jiayaoqijia/unicode-width-rattle), and can't be turned off. **Tested
> only:** that the width of each word is the width of its text, that the hyphen splitter and `break_words` cut where the
> crate does, and that the methods of `Options` set what they name, the line ending among it. **Missing:** Unicode line breaking (`unicode-linebreak`), optimal fit (`smawk`), hyphenation by
> dictionary, `refill`, `unfill`, `fill_inplace`, `wrap_columns` and `termwidth`. **Limits:** a line fits its width as
> the sum of its words' widths, so an ANSI escape that runs across two words is counted as the crate counts it, word by
> word. The [whole list](#what-is-missing) is below.

`textwrap` breaks text into lines that fit a width: it finds the words, may split them after a hyphen or break a word
that is too long, and then puts as many words on each line as fit, which is the algorithm called first fit. Here the
contract of `wrap` says what comes out: the text again, cut into lines, each with its indent, and only spaces at the
cuts left out; first fit's lines, each as wide as it may be or holding one piece. These are proved for every input.
Every function ends, and none panics or overflows.

```rust
let text = "textwrap: a small library for wrapping text.";
for line in textwrap::wrap(text, &Options::new(18)) {
    println!("{}", line);                                     // textwrap: a small
}                                                             // library for
                                                              // wrapping text.
let options = Options::new(20).initial_indent("* ").subsequent_indent("  ");
println!("{}", textwrap::fill("one two three four five six", &options));
// * one two three four
//   five six
println!("{}", textwrap::fill("a well-known fact", &Options::new(10)));
// a well-
// known fact
println!("{:?}", textwrap::wrap_first_fit(&[(3, 1), (4, 1), (2, 0)], 8, 8));   // [0, 2]
println!("{}", textwrap::dedent("    x = 1\n      y = 2\n"));                 // x = 1
                                                                              //   y = 2
println!("{}", textwrap::indent("one\n\ntwo\n", "> "));                       // > one
                                                                              // >
                                                                              // > two
println!("{}", words(b"  lead and  trail ").len());                           // 4
```

`words` is `find_words` with a contract of its own, in [`example`](example/src/main.rt).

| Claim | Basis |
|:--|:--|
| `wrap` loses nothing of the text but spaces at the ends of lines and the line endings, and puts each indent where it belongs | **Proved**, for all inputs |
| Each line of `wrap` holds one piece that can't be broken, or its words fit the width left after its indent | **Proved**, for all inputs |
| The lines start where first fit says, and `fill` is those lines joined by the line ending | **Proved**, for all inputs |
| `indent`, `dedent` and `display_width` give exactly what their definitions say | **Proved**, for all inputs |
| Nothing panics or overflows, every call ends, and every `String` is made from UTF-8 | **Proved**, for every input |
| The definitions, the width of each word and the cuts at hyphens and in long words are the crate's | **Tested**, 20,000 cases |
| Speed against the crate | **Measured**, on one machine, in [Benchmarks](#benchmarks) |

## Features

- **Wrapping and filling** of text with several lines, `\n` or `\r\n` line endings, an indent for the first line and
  one for the others, and trailing spaces dropped or kept.
- **Words** as the crate's `WordSeparator::AsciiSpace` finds them, split after a hyphen between letters or digits as
  `WordSplitter::HyphenSplitter` does, and words wider than the line broken apart.
- **Widths** in columns that skip ANSI escape sequences, with the width of each character from Unicode's tables, as
  the crate counts with its default feature `unicode-width`.
- **First fit** on its own, for any words: give the width of each and of the spaces after it.
- **Indent and dedent**, with the crate's rules for blank lines, each proved equal to its definition.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [rustup](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so its compiler is built from source first. That takes four to six hours, needs 32 GiB of memory, and has to
be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/textwrap-rattle.git
cd textwrap-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/textwrap.txt 20000)
bazel run //tests/vector_test -- $PWD/tests/vectors/textwrap.txt
```

The first build took about twenty minutes on a shared machine with 32 cores, most of it for the proofs of Rattle's
standard library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "textwrap_rattle")
local_path_override(module_name = "textwrap_rattle", path = "../textwrap-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@textwrap_rattle//textwrap",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on the
definitions in [`textwrap/specs`](textwrap/specs). This is the core:

```
-- The start of each line: the first at 0, then wherever a word doesn't fit on the line so far.
first_fit first rest sizes = 0 ∷ fits first rest sizes 0 0 0 false

-- A line holds one word, or is no wider than its limit: the widths of its words and of the spaces between them.
LineFits sizes limit a b = (b ≡ suc a) ⊎ (cols sizes a b ≤ limit)

-- Nothing of the text is lost but spaces at the ends of lines and the line endings. The text is its lines joined by
-- the ending; each line comes back as the bodies of the lines made from it, each followed by the spaces dropped after
-- it; each line made is its indent and then its body.
KeepsText text ending first rest keep lines =
    (pieces : List (List ℕ)) × (join ending pieces ≡ text) × RestoresAll pieces first rest keep [] lines
Restores line first rest keep before after =
    (pairs : List (List ℕ × List ℕ)) × (new : List (List ℕ)) × (after ≡ before ++ new)
    × IndentsOf first rest (length before) pairs new × (glue pairs ≡ line) × Gaps keep pairs

-- The width of a text, one character at a time: a state machine for ANSI escapes, and Unicode's width otherwise.
columns state width [] = width
columns state width (c ∷ rest) =
    columns (ansi_step state c).0 (cond (ansi_step state c).1 (sat_add width (char_columns c)) width) rest

-- Each line with the prefix before it, or the prefix without its trailing whitespace if the line is blank.
indent text prefix =
    join (10 ∷ []) (map (indent_line prefix (trim_prefix prefix)) (lines_of false text))
    ++ cond (ends_nl text) (10 ∷ []) []

-- The lines, each without the whitespace that they all share, and a last `\n` only if the text has one.
dedent text = dedent_end (dedent_body (common (lines_of true text)) (lines_of true text)) text
```

`sat_add` stops at the largest number of a machine word, as the code's sums do, so that widths can't overflow.

```mermaid
flowchart LR
    src["<b>textwrap/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>textwrap/specs</b><br/>first fit, words,<br/>widths, lines"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>textwrap/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Its contract |
|:--|:--|
| `wrap(text, options)`, `wrap_bytes` | The line ending is `\n` or `\r\n`. `KeepsText`: the text is the lines' bodies again, with only spaces (and none if trailing spaces are kept) and the line endings left out, and each line is its indent and its body. `WrapsText`: each line of the text is either short and only trimmed, or cut into words that cover it at character boundaries, and its lines start where `first_fit` says, with the widths left after each indent, and fit by `LineFits` |
| `fill(text, options)` | The short case of the crate: the text without its trailing spaces. Otherwise: `result ≡ join ending lines`, for lines as `wrap` gives them |
| `wrap_first_fit(sizes, first, rest)` | `result ≡ first_fit first rest sizes`, and every line that it makes fits by `LineFits` |
| `display_width(text)` | `result ≡ display_width (characters_of text)`, the state machine above, with the width of each character from unicode-width-rattle |
| `indent(text, prefix)` | `result ≡ indent text prefix`, above |
| `dedent(text)` | `result ≡ dedent text`: the prefix is the leading whitespace of the first line that is not blank, cut back at each later line where the characters first differ, as the crate does |
| `find_words`, `split_words`, `break_words` | The words cover the line, and in UTF-8 start and end at characters |
| every function | It ends, and doesn't panic or overflow. Each `String` is made from bytes that are proved to be UTF-8, so the fallback for bad bytes is never taken |

### What is only tested

- The width of each word, which first fit adds, is `display_width_bytes` of its text: the contract of `wrap` bounds
  the sum of those widths. The [tests](#tests) compare every line with the crate's.
- Where `split_words` splits at a hyphen, and where `break_words` breaks a long word.
- That the methods of `Options` set what their names say, and so that `wrap` and `fill` use the line ending that was
  chosen: the contracts say that it is one of the two.
- That the definitions are the crate's rules. They follow its source, and the tests compare the answers.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`textwrap/src`](textwrap/src), and the definitions above.
- **That they are the crate's.** The definitions follow the crate's source, and the tests compare the answers, but
  nothing proves that they agree. The crate counts widths in `f64`, and this port in whole numbers.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, in `textwrap`, not counting the copy of unicode-width-rattle:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 673 | 405 | 2,760 |

The loop of `wrap_first_fit` follows the definition one word per round, so its invariant is one equation. That each
line fits needed a second invariant, about the words since the current line began. That nothing is lost is the
longest proof: the lines that a text line gives are cut from its words, so the proof follows each word from the cut
to the body and the gap after it, and joins them back into the line. `indent` and `dedent` became exact once they
were written over the list of lines, with each character loop tied to its definition and each cut shown to fall
between characters, so that the `String`s are UTF-8.

## Design

```mermaid
flowchart LR
    text["text"] --> lines["<b>split</b><br/>at each line ending"]
    lines --> words["<b>find_words</b><br/>words and spaces"]
    words --> split["<b>split_words</b>, <b>break_words</b><br/>hyphens, long words"]
    split --> fit["<b>wrap_first_fit</b><br/>where each line starts"]
    fit --> out["<b>wrap</b>, <b>fill</b><br/>indent and join"]
    classDef proved fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class lines,words,fit,out proved
    class split step
```

**Words are places.** A `Word` is `start`, `word_end` and `end` in the bytes of the line, and its `width`. The crate
holds string slices; places let a contract say how the words lie in the line.

**First fit is separate.** `wrap_first_fit` takes only the widths, as the crate's does, so its contract doesn't depend
on how words were found. It gives where each line starts, where the crate gives the lines' words.

**Widths are whole numbers.** The crate counts in `f64`; for the widths of text that is the same, and sums stop at the
largest `usize` here instead of growing.

**Unicode widths always.** The crate's feature `unicode-width` is on by default, and here it is the only way: each
character's width is that of [unicode-width-rattle](https://github.com/jiayaoqijia/unicode-width-rattle), whose
package is copied into [`unicode_width`](unicode_width) with its proofs.

**Indentation over lines.** `indent` and `dedent` first cut the text into its lines, as the crate's `lines` and
`split_terminator` do, and then work on each line. That is how their definitions are written too.

## API

| Part | Available |
|:--|:--|
| Wrapping | `wrap`, `fill`, `wrap_bytes`, `wrap_first_fit` |
| Options | `Options::new` and `width`, `line_ending`, `initial_indent`, `subsequent_indent`, `break_words`, `word_splitter`, `preserve_trailing_space`; `LineEnding`, `WordSplitter` |
| Words | `find_words`, `split_words`, `break_words`, `Word`, `display_width`, `display_width_bytes` |
| Indentation | `indent`, `dedent` |

`wrap` gives a `Vec<String>`, where the crate gives a `Vec<Cow<str>>`. `wrap` and `fill` take `&Options`; the crate
also takes a width.

### What is missing

- Two of the crate's default features: word boundaries from Unicode's line breaking (`unicode-linebreak`), and optimal
  fit (`smawk`). Words are split at ASCII spaces only, and lines by first fit. The third, `unicode-width`, is here.
- `WordSplitter::Hyphenation` and `Custom`, `WordSeparator::Custom`, and `Options::with_word_splitter`.
- `refill`, `unfill`, `fill_inplace`, `wrap_columns`, `termwidth` and `Options::with_termwidth`.
- The `core` module's `Fragment` trait: `wrap_first_fit` takes pairs of widths instead.

## Use it with an AI model

[`skills/textwrap-rattle`](skills/textwrap-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/textwrap-rattle
/plugin install textwrap-rattle@textwrap-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/textwrap-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Print a help text wrapped to 60 columns with a two-space indent, and prove that the first line starts with the first
> word.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`textwrap/src`](textwrap/src) | The code, with its contracts |
| [`textwrap/specs`](textwrap/specs) | The definitions: first fit and words |
| [`textwrap/proofs`](textwrap/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 20,000 cases, and compares each with what the Rust crate 0.16.4 gave, built as here: with its
feature `unicode-width`, and without `unicode-linebreak` and `smawk`. A case is a text of up to 60 pieces, a width up to
59, the four options as bits, two indents, a prefix for `indent`, and up to eight words of random widths for
`wrap_first_fit`. The pieces are words, words with hyphens in all places, spaces, `\n`, `\r\n`, a tab, U+00A0, U+3000,
letters of two to four bytes, U+10FF and U+1100 at the edge of the wide range, emoji and a flag, a combining accent, a
zero-width space, a soft hyphen, DEL, NUL, U+2028, a full-width letter, ANSI colours, an `ESC [` sequence that ends at
`@`, a link in `ESC ]` form, and `ESC` before a plain letter. The indents include a tab and a wide character.

Each case compares `display_width`, the words that `find_words` finds, every line of `wrap`, `fill`, `indent`,
`dedent` and `wrap_first_fit`. All 20,000 agree.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Sixteen planted bugs: the build refused all of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and the
build refused each of them with a goal that it could not prove, or a proof that fails over a value:

- first fit lets a word start a new line even when it is the line's first
- first fit uses the first line's width for every line
- first fit uses the two widths the wrong way round
- the sum of widths wraps around instead of stopping at the largest number
- `find_words` starts the next word one byte late
- `display_width` ends an `ESC [` sequence one character later
- `wrap` takes its short way for a line as long as the width
- `LineEnding::CRLF` is written the wrong way round
- `fill` takes its short way for a text as long as the width
- `fill` drops the first byte on its short way
- `fill` leaves out the first line when it joins them
- `indent` gives blank lines the whole prefix
- `indent` joins the lines with a space
- `dedent` lets a blank line set the prefix
- `dedent` starts the prefix one byte late
- `starts_with` skips the first byte

Nine more were refused too, but only because a step of the code had a new name, so they aren't counted.

The parts that are only tested were checked against the [tests](#tests) instead: with `break_words` breaking a long
word when a piece just fits, the build accepts the code, and 3,219 of the 20,000 cases fail.

</details>

## Benchmarks

One call, the best of 45 runs in each of three rounds, and the lower the better. `Rust` is `textwrap` 0.16.4 with its
feature `unicode-width`, as here, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the
last column lets rustc assume it too. The text is 100 kB of English words with some letters of two and three bytes,
and a blank line now and then.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `fill`, width 72 | 2.72 ms | 2.20 ms | **2.12 ms** |
| `wrap`, width 20 | 3.06 ms | 2.41 ms | **2.29 ms** |
| `display_width` | **162 µs** | 220 µs | 220 µs |
| `dedent` | 391 µs | 206 µs | **199 µs** |
| `indent` with `> ` | 251 µs | 90.8 µs | **86.3 µs** |

This was a shared cloud machine with 32 cores, which others were using at the time, so small differences mean little.
`display_width` steps a small state machine for ANSI escapes and looks up each character's width in the packed tables
of unicode-width-rattle. `indent` and `dedent` first cut the text into a list of lines, and test each line for
whitespace one character at a time, where the crate works on string slices. `bazel run //bench` and `cargo run
--release` in `bench/rust` time the same source.

## FAQ

### Is the meaning of each function the crate's?

The tests say so for 20,000 cases. The proofs say that each function does what its definition in `specs` says; that
the definitions are the crate's is tested, not proved.

### Why are widths whole numbers?

The crate's `Fragment` gives widths as `f64`, so that optimal fit can weigh them. First fit only adds and compares
them, and for text the widths are whole numbers, so here they are `usize`, which a proof can reason about exactly.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `textwrap` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //textwrap:textwrap.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/textwrap-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

textwrap-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The functions, their names and their behaviour follow [`textwrap`](https://github.com/mgeisler/textwrap) by Martin
Geisler and others, which is under the [MIT](licenses/textwrap/LICENSE) license. [THIRD_PARTY.md](THIRD_PARTY.md) says
what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
