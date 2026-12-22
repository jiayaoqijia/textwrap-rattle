---
name: textwrap-rattle
description: "Use textwrap-rattle, text wrapping for Rattle with proofs. Use when Rattle code (.rt files) wraps or fills text to a width, indents or dedents lines, counts the columns of text with ANSI escapes, or splits a line into words; when porting Rust code that uses the `textwrap` crate; or when a proof has to say where lines start."
license: GPL-3.0-only
---

# textwrap-rattle

The Rust crate `textwrap` 0.16.4 with its feature `unicode-width`: `wrap`, `fill`, `indent`, `dedent`, `display_width`
and first fit. Proved: `wrap` loses nothing but spaces at line ends and the line endings, each line holds one piece or
fits its width, the lines start where first fit says, `fill` joins them, and `indent`, `dedent` and `display_width`
equal their definitions. Tested only: a word's width, where hyphens and long words are cut, and that the definitions
are the crate's.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `textwrap-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/textwrap-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "textwrap_rattle")
   local_path_override(module_name = "textwrap_rattle", path = "../textwrap-rattle")
   ```

3. Add `"@textwrap_rattle//textwrap"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use textwrap::Options;

textwrap::wrap("textwrap: a small library for wrapping text.", &Options::new(18));
// ["textwrap: a small", "library for", "wrapping text."]
let options = Options::new(20).initial_indent("* ").subsequent_indent("  ");
textwrap::fill("one two three four five six", &options);   // "* one two three four\n  five six"
textwrap::fill("a well-known fact", &Options::new(10));     // "a well-\nknown fact"
textwrap::wrap_first_fit(&[(3, 1), (4, 1), (2, 0)], 8, 8);  // [0, 2]: lines start at words 0 and 2
textwrap::dedent("    x = 1\n      y = 2\n");               // "x = 1\n  y = 2\n"
textwrap::indent("one\n\ntwo\n", "> ");                     // "> one\n>\n> two\n"
```

- `wrap` and `fill` take `&Options`; build one with `Options::new(width)` and its methods, as in the crate.
- Each character takes its width from Unicode's tables, through unicode-width-rattle, as the crate counts with its
  default feature `unicode-width`. ANSI escapes take none.
- Words are split at ASCII spaces only, and after a hyphen between letters or digits with the default
  `WordSplitter::HyphenSplitter`. Use `WordSplitter::NoHyphenation` to keep them whole.
- `wrap_first_fit` takes `(width, spaces after)` for each word and the widths of the first and other lines, and gives
  the place of each line's first word. The crate's takes `Fragment`s and gives the lines.
- `find_words(line.as_bytes())` gives `Word`s with `start`, `word_end`, `end` and `width`, places in the bytes.
- There is no optimal fit, no Unicode line breaking, no hyphenation by dictionary, and no `refill`, `unfill` or
  `wrap_columns`.

## Prove with it

`Rattle.textwrap.specs` has the definitions. Import them in a `ghost { from Rattle.textwrap.specs use … };` line.

| Word | Meaning |
|:--|:--|
| `first_fit first rest sizes` | Where each line starts: at 0, and then at each word that would make its line too wide, unless it is the line's first |
| `AllFit first rest sizes` | Each line of first fit holds one word, or its words and the spaces between them are no wider than its limit |
| `KeepsText text ending first rest keep lines` | The lines are the text again, with only spaces at the cuts and the line endings left out, each line with its indent |
| `WrapsText text ending width first rest keep lines` | Each line of the text is trimmed if short, else cut into words, and its lines are first fit's |
| `display_width cs` | The columns of the characters `cs`, skipping ANSI escapes |
| `indent text prefix`, `dedent text` | The results of `indent` and `dedent`, over the list of lines |
| `sat_add a b` | `a + b`, stopping at the largest `usize` |
| `Covers line from words to` | The words follow each other from `from` to `to`, each with only spaces after it |

| After | The fact is |
|:--|:--|
| `wrap(text, options)` | The ending is `[10]` or `[13, 10]`, `WrapsText` and `KeepsText` hold for `text.now` and `result` |
| `fill(text, options)` | The short case, or `result ≡ join ending lines` for lines with `WrapsText` |
| `wrap_first_fit(sizes, first, rest)` | `result ≡ first_fit first rest sizes.now`, and `AllFit first rest sizes.now` |
| `display_width(text)` | `result ≡ display_width (characters_of text.now)` |
| `indent(s, prefix)`, `dedent(s)` | `result ≡ indent s.now prefix.now`, `result ≡ dedent s.now` |
| `find_words(line)` | `Covers line.now 0 result (length line.now)` |

That these definitions are the crate's is tested against the crate, not proved.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes several minutes on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
