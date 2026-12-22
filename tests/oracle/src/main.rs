// Copyright 2026 The textwrap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `textwrap` 0.16.4, built with its feature
//! `unicode-width` and without `unicode-linebreak` and `smawk`. Each line is one case:
//!
//! `xTEXT WIDTH OPTS xINITIAL xSUBSEQUENT xPREFIX FIRST REST N W S ... :` and then the answers, each after a space:
//!
//! - `display_width` of the text;
//! - `find_words` of the text, as a count and, for each word, where it starts, where its spaces start and its end;
//! - `wrap`, as a count and the lines; `fill`;
//! - `indent` of the text with PREFIX, and `dedent` of the text;
//! - `wrap_first_fit` of N words with widths W and spaces S, on lines of FIRST and then REST columns, as a count and
//!   the place of each line's first word.
//!
//! OPTS has a bit for each option: 1 break_words, 2 the hyphen splitter (else none), 4 preserve_trailing_space,
//! 8 the line ending `\r\n` (else `\n`). Texts are written as `x` and hex.

use textwrap::core::Fragment;
use textwrap::{LineEnding, Options, WordSeparator, WordSplitter};

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn hex(out: &mut String, bytes: &[u8]) {
    out.push_str(" x");
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
}

#[derive(Debug)]
struct Box2 {
    w: usize,
    s: usize,
}

impl Fragment for Box2 {
    fn width(&self) -> f64 {
        self.w as f64
    }
    fn whitespace_width(&self) -> f64 {
        self.s as f64
    }
    fn penalty_width(&self) -> f64 {
        0.0
    }
}

const PIECES: &[&str] = &[
    "a", "bb", "ccc", "word", "longer", "x-y", "foo-bar", "-", "--", "a-", "-b", "é-ü", "é", "中文", "😀", " ", " ",
    "  ", "   ", "\n", "\n", "\r\n", "\t", "\u{a0}", "\u{3000}", "\x1b[31m", "\x1b[0m", "\x1b[2@",
    "\x1b]8;;u\x1b\\", "\x1bx", "supercalifragilistic", "ab-cd-ef", "1-2", "\u{1100}", "\u{10ff}",
    "e\u{301}", "\u{200b}", "\u{ad}", "\u{7f}", "\u{1f1fa}\u{1f1f8}", "\u{2028}", "\u{ff21}", "\u{0}",
];

const INDENTS: &[&str] = &["", "", "> ", "  ", "* ", "中", "\t", "-->"];
const PREFIXES: &[&str] = &["", "> ", "  ", "#", "\t ", " x "];

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let cases: u64 = std::env::args().nth(2).map(|c| c.parse().unwrap()).unwrap_or(20000);
    let mut r = Random { state: 0x7465_7874 };
    let mut out = String::new();
    for case in 0..cases {
        let mut text = String::new();
        let size = if case % 20 == 0 { r.below(60) } else { r.below(14) };
        for _ in 0..size {
            text.push_str(PIECES[r.below(PIECES.len() as u64) as usize]);
        }
        let width = if case % 10 == 0 { r.below(60) as usize } else { r.below(16) as usize };
        let opts = r.below(16);
        let initial = INDENTS[r.below(INDENTS.len() as u64) as usize];
        let subsequent = INDENTS[r.below(INDENTS.len() as u64) as usize];
        let prefix = PREFIXES[r.below(PREFIXES.len() as u64) as usize];
        let first = r.below(12) as usize;
        let rest = r.below(12) as usize;
        let n = r.below(9) as usize;
        let mut boxes = Vec::new();
        for _ in 0..n {
            boxes.push(Box2 { w: r.below(8) as usize, s: r.below(3) as usize });
        }
        let mut line = String::new();
        hex(&mut line, text.as_bytes());
        line.push_str(&format!(" {} {}", width, opts));
        hex(&mut line, initial.as_bytes());
        hex(&mut line, subsequent.as_bytes());
        hex(&mut line, prefix.as_bytes());
        line.push_str(&format!(" {} {} {}", first, rest, n));
        for b in &boxes {
            line.push_str(&format!(" {} {}", b.w, b.s));
        }
        line.push_str(" :");
        line.push_str(&format!(" {}", textwrap::core::display_width(&text)));
        let words: Vec<_> = WordSeparator::AsciiSpace.find_words(&text).collect();
        line.push_str(&format!(" {}", words.len()));
        let base = text.as_ptr() as usize;
        for w in &words {
            let start = w.word.as_ptr() as usize - base;
            let word_end = start + w.word.len();
            let end = word_end + w.whitespace.len();
            line.push_str(&format!(" {} {} {}", start, word_end, end));
        }
        let options = Options::new(width)
            .break_words(opts & 1 != 0)
            .word_splitter(if opts & 2 != 0 { WordSplitter::HyphenSplitter } else { WordSplitter::NoHyphenation })
            .preserve_trailing_space(opts & 4 != 0)
            .line_ending(if opts & 8 != 0 { LineEnding::CRLF } else { LineEnding::LF })
            .initial_indent(initial)
            .subsequent_indent(subsequent);
        let lines = textwrap::wrap(&text, &options);
        line.push_str(&format!(" {}", lines.len()));
        for l in &lines {
            hex(&mut line, l.as_bytes());
        }
        hex(&mut line, textwrap::fill(&text, &options).as_bytes());
        hex(&mut line, textwrap::indent(&text, prefix).as_bytes());
        hex(&mut line, textwrap::dedent(&text).as_bytes());
        let fitted = textwrap::wrap_algorithms::wrap_first_fit(&boxes, &[first as f64, rest as f64]);
        line.push_str(&format!(" {}", fitted.len()));
        let mut at = 0;
        for l in &fitted {
            line.push_str(&format!(" {}", at));
            at += l.len();
        }
        out.push_str(&line[1..]);
        out.push('\n');
    }
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).expect("make the folder for the cases");
    }
    std::fs::write(&path, out).expect("write the cases");
}
