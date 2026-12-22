// Copyright 2026 The textwrap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub(crate) fn fill(t: &str, width: usize) -> String {
    textwrap::fill(t, &textwrap::Options::new(width))
}

pub(crate) fn wrap(t: &str, width: usize) -> usize {
    textwrap::wrap(t, &textwrap::Options::new(width)).len()
}

pub(crate) fn width(t: &str) -> usize {
    textwrap::display_width(t)
}

pub(crate) fn dedent(t: &str) -> usize {
    textwrap::dedent(t).len()
}

pub(crate) fn indent(t: &str) -> usize {
    textwrap::indent(t, "> ").len()
}

fn main() {
    times::all();
}
