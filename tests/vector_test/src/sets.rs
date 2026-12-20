// Copyright 2026 The percent-encoding-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The sets that the test cases name by number. This file also compiles against the Rust crate `percent-encoding`.

use percent_encoding::{AsciiSet, CONTROLS, NON_ALPHANUMERIC};

// Those of https://url.spec.whatwg.org/#percent-encoded-bytes
const FRAGMENT: &AsciiSet = &CONTROLS.add(b' ').add(b'"').add(b'<').add(b'>').add(b'`');
const QUERY: &AsciiSet = &CONTROLS.add(b' ').add(b'"').add(b'#').add(b'<').add(b'>');
const PATH: &AsciiSet = &QUERY.add(b'?').add(b'^').add(b'`').add(b'{').add(b'}');
const USERINFO: &AsciiSet =
    &PATH.add(b'/').add(b':').add(b';').add(b'=').add(b'@').add(b'[').add(b'\\').add(b']').add(b'|');
const COMPONENT: &AsciiSet = &USERINFO.add(b'$').add(b'%').add(b'&').add(b'+').add(b',');

// What RFC 3986 leaves unreserved
const RESERVED: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');

const NOTHING: &AsciiSet = &AsciiSet::EMPTY;
const PERCENT: &AsciiSet = &AsciiSet::EMPTY.add(b'%');
const EVERYTHING: &AsciiSet = &AsciiSet::EMPTY.complement();
const ALPHANUMERIC: &AsciiSet = &NON_ALPHANUMERIC.complement();
const BOTH: &AsciiSet = &ALPHANUMERIC.union(CONTROLS.remove(0).remove(127).add(b'%'));
const EDGES: &AsciiSet = &AsciiSet::EMPTY.add(0).add(15).add(16).add(112).add(127).add(64).add(63).remove(16);

pub const COUNT: usize = 14;

pub fn set(number: usize) -> &'static AsciiSet {
    match number {
        0 => CONTROLS,
        1 => NON_ALPHANUMERIC,
        2 => FRAGMENT,
        3 => QUERY,
        4 => PATH,
        5 => USERINFO,
        6 => COMPONENT,
        7 => RESERVED,
        8 => NOTHING,
        9 => PERCENT,
        10 => EVERYTHING,
        11 => ALPHANUMERIC,
        12 => BOTH,
        _ => EDGES,
    }
}
