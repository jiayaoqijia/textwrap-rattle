// Copyright 2026 The textwrap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `textwrap`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 24
    }
}

const WORDS: &[&str] = &[
    "the", "of", "wrapping", "text", "line", "width", "a", "well-known", "algorithm", "café", "中文", "is", "and",
    "paragraph", "columns", "x",
];

// About `size` bytes of words, with a blank line now and then
fn text(size: usize) -> String {
    let mut r = Random { state: 20261223 };
    let mut out = String::new();
    while out.len() < size {
        out.push_str(WORDS[(r.next() % WORDS.len() as u64) as usize]);
        out.push_str(if r.next() % 97 == 0 { "\n\n" } else { " " });
    }
    out
}

// The same text, each line indented by four spaces
fn indented(text: &str) -> String {
    let mut out = String::new();
    for line in text.split('\n') {
        out.push_str("    ");
        out.push_str(line);
        out.push('\n');
    }
    out
}

const RUNS: usize = 15;

fn timed<F: FnMut() -> usize>(name: &str, mut f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        black_box(f());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<40} {:>12} ns", name, best);
}

pub fn all() {
    let t = text(100_000);
    let lines = crate::fill(&t, 72);
    let block = indented(&lines);
    timed("fill 100 kB, width 72", || crate::fill(black_box(&t), 72).len());
    timed("wrap 100 kB, width 20", || crate::wrap(black_box(&t), 20));
    timed("display_width 100 kB", || crate::width(black_box(&t)));
    timed("dedent 100 kB", || crate::dedent(black_box(&block)));
    timed("indent 100 kB", || crate::indent(black_box(&lines)));
}
