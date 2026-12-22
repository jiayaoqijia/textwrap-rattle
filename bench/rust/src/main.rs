// Copyright 2026 The textwrap-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

pub(crate) fn fill(t: &str, width: usize) -> String {
    textwrap::fill(t, width)
}

pub(crate) fn wrap(t: &str, width: usize) -> usize {
    textwrap::wrap(t, width).len()
}

pub(crate) fn width(t: &str) -> usize {
    textwrap::core::display_width(t)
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
