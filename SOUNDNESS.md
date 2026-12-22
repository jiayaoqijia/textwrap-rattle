# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## In short

Proved: that `wrap` loses nothing but spaces at the ends of lines and the line endings, that each of its lines holds
one piece or fits its width, that the lines start where first fit says, that `fill` is those lines joined, that
`indent`, `dedent` and `display_width` equal their definitions, that every `String` is made from UTF-8, and that
nothing panics, overflows or fails to end. Tested only: that a word's width is the width of its text, where the
hyphen splitter and `break_words` cut, and that the definitions are the crate's.

## What is proved

**Nothing of the text is lost.** [`textwrap/specs/Restore.antt`](textwrap/specs/Restore.antt) defines `KeepsText`.
The text is its lines joined by the line ending. Each of those lines gives a run of output lines, and each output line
is its indent followed by a body, or empty with an empty body. The bodies, each followed by the bytes dropped after it,
are the text's line again. The dropped bytes are spaces (byte 32), and none when trailing spaces are kept. The first
output line of all has the first indent and the others the second. `wrap`, `wrap_bytes` and `fill` (through `wrap`)
have this contract.

**Each line fits, or holds one piece.** [`textwrap/specs/Fit.antt`](textwrap/specs/Fit.antt) defines `LineFits`: a
line holds one word, or the widths of its words and of the spaces between them add up to no more than its limit. The
first line of first fit may be as wide as the width less the first indent's width, the others the width less the
other indent's. `wrap_first_fit` proves this for every line it makes, and `wrap` carries it for each line of the text.
The widths are those of the words, as the next section says.

**The breaks are first fit's.** [`textwrap/specs/Wrap.antt`](textwrap/specs/Wrap.antt) defines `first_fit`, and
`wrap_first_fit` gives exactly its list. [`textwrap/specs/Assemble.antt`](textwrap/specs/Assemble.antt) defines
`Wrapped`: a short line without an indent is only trimmed, as in the crate, and any other is cut into words that cover
it, at characters if it is UTF-8, and its output lines are the words from each start of `first_fit` to the next. Sums
stop at the largest `usize`, in the definitions as in the code.

**`fill` is the join.** `fill` gives the crate's short case, or the lines of `WrapsText` joined by the line ending.

**`display_width`, `indent` and `dedent` are their definitions.**
[`textwrap/specs/Width.antt`](textwrap/specs/Width.antt) defines the width as a state machine over the characters, with each character's width from unicode-width-rattle.
[`textwrap/specs/Indent.antt`](textwrap/specs/Indent.antt) defines `indent` and `dedent` over the list of lines, as the
crate's `split_terminator('\n')` and `lines()` give them, including how a blank line is treated and how the common
prefix is cut where two lines' characters first differ.

**No silent fallback.** Each `String` is made by `String::from_utf8`, whose error case would give an empty string. The
bytes are proved to be UTF-8 each time, so that case is never taken.

**All of it ends, and nothing panics or overflows**, for every input. The crate is total.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is a word's width the width of its text? | Each word's `width` is set by `display_width_bytes`, and the fit is proved over those widths. The tests compare every line with the crate's |
| Does a line fit as a whole when an ANSI escape runs across two words? | The fit is over the sum of the words' widths, which the crate also uses. The line as a whole may count otherwise |
| Do `split_words` and `break_words` cut where the crate does? | Their words are proved to cover the line, at characters. Where they cut is tested |
| Are the definitions the crate's? | They follow its source. The vector test compares 20,000 cases, with both line endings, both indents, both splitters, long words broken or not, and trailing spaces kept or not |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory? | Nothing. That ends the program, and the theorem allows it |

## What the proofs rest on

- **The definitions** in [`textwrap/specs`](textwrap/specs), and those of unicode-width-rattle in
  [`unicode_width/specs`](unicode_width/specs). They are the part to review against the crate.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
