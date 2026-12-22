// Copyright 2026 The textwrap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

fn nibble(b: u8) -> u8 {
    if b >= b'a' { b - b'a' + 10 } else { b - b'0' }
}

impl<'a> Reader<'a> {
    fn end(&mut self) -> usize {
        let mut i = self.at;
        while i < self.data.len() && self.data[i] != b' ' && self.data[i] != b'\n' {
            i += 1;
        }
        i
    }

    // The next item as a number, or `None` for `-`.
    fn place(&mut self) -> Option<usize> {
        let end = self.end();
        let mut value: usize = 0;
        let mut none = false;
        for i in self.at..end {
            if self.data[i] == b'-' {
                none = true;
            } else {
                value = value.wrapping_mul(10).wrapping_add((self.data[i] - b'0') as usize);
            }
        }
        self.at = end + 1;
        if none { None } else { Some(value) }
    }

    fn number(&mut self) -> usize {
        match self.place() {
            Some(n) => n,
            None => usize::MAX,
        }
    }

    fn bytes(&mut self) -> Vec<u8> {
        let end = self.end();
        let mut out = Vec::new();
        let mut i = self.at + 1;
        while i + 1 < end + 1 && i < end {
            out.push(nibble(self.data[i]) * 16 + nibble(self.data[i + 1]));
            i += 2;
        }
        self.at = end + 1;
        out
    }
}

fn as_text(bytes: &[u8]) -> &str {
    match std::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(_) => "",
    }
}

fn same_text(got: &[u8], want: &Vec<u8>) -> bool {
    got == want.as_slice()
}

// Checks one line from `from`, and gives which answer was first wrong, or 0.
fn check(data: &[u8], from: usize) -> usize {
    let mut r = Reader { data, at: from };
    let text_bytes = r.bytes();
    let width = r.number();
    let opts = r.number();
    let initial = r.bytes();
    let subsequent = r.bytes();
    let prefix = r.bytes();
    let first = r.number();
    let rest = r.number();
    let n = r.number();
    let mut sizes = Vec::new();
    for _ in 0..n {
        let w = r.number();
        let s = r.number();
        sizes.push((w, s));
    }
    r.at += 2;
    let text = match std::str::from_utf8(&text_bytes) {
        Ok(t) => t,
        Err(_) => return 99,
    };
    let initial = as_text(&initial);
    let subsequent = as_text(&subsequent);
    let prefix = as_text(&prefix);
    if textwrap::display_width(text) != r.number() {
        return 1;
    }
    let words = textwrap::find_words(text.as_bytes());
    if words.len() != r.number() {
        return 2;
    }
    for w in words.iter() {
        let start = r.number();
        let word_end = r.number();
        let end = r.number();
        if w.start != start || w.word_end != word_end || w.end != end {
            return 2;
        }
    }
    let options = textwrap::Options::new(width)
        .break_words(opts & 1 != 0)
        .word_splitter(if opts & 2 != 0 {
            textwrap::WordSplitter::HyphenSplitter
        } else {
            textwrap::WordSplitter::NoHyphenation
        })
        .preserve_trailing_space(opts & 4 != 0)
        .line_ending(if opts & 8 != 0 { textwrap::LineEnding::CRLF } else { textwrap::LineEnding::LF })
        .initial_indent(initial)
        .subsequent_indent(subsequent);
    let lines = textwrap::wrap(text, &options);
    if lines.len() != r.number() {
        return 3;
    }
    for l in lines.iter() {
        if !same_text(l.as_bytes(), &r.bytes()) {
            return 3;
        }
    }
    if !same_text(textwrap::fill(text, &options).as_bytes(), &r.bytes()) {
        return 4;
    }
    if !same_text(textwrap::indent(text, prefix).as_bytes(), &r.bytes()) {
        return 5;
    }
    if !same_text(textwrap::dedent(text).as_bytes(), &r.bytes()) {
        return 6;
    }
    let starts = textwrap::wrap_first_fit(sizes.as_slice(), first, rest);
    if starts.len() != r.number() {
        return 7;
    }
    for s in starts.iter() {
        if *s != r.number() {
            return 7;
        }
    }
    0
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let wrong = check(&data, from);
        let mut end = from;
        while data[end] != b'\n' {
            end += 1;
        }
        if wrong == 0 {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, answer {}", line, wrong);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
