// Copyright 2026 The percent-encoding-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `percent-encoding` 2.3.2.
//!
//! A case is a line `KIND SET INPUT STATUS A B OUTPUT`, with all numbers in base 10. INPUT and OUTPUT are numbers of
//! bytes: those of the input follow the line, then those of the output, and then a line break. SET is a number of
//! `../vector_test/src/sets.rs`. The kinds are:
//!
//! - `b`: `percent_encode_byte` of the one byte
//! - `e`: `percent_encode`, as text. STATUS is 1 if the `Cow` borrows.
//! - `p`: the pieces of `percent_encode`: before each one `size_hint`, and then its length, and at last `size_hint`
//! - `d`: `percent_decode`, as bytes. STATUS is 1 if the `Cow` borrows.
//! - `h`: what `size_hint` is for `percent_decode` before each byte, and at last
//! - `u`: `decode_utf8`. STATUS is 0 if it is owned, 1 if it borrows, and 2 for an error. A is then `valid_up_to`, and
//!   B is `error_len`, or 0 for `None`.
//! - `s`: steps from the set that is named, two bytes for each: 0 adds the second byte, 1 removes it, 2 is
//!   `complement`, 3 is `!`, 4 is `union` with the set of that number, and 5 is `+` with it. The output has a 1 for
//!   each byte below 128 that is in the set then. STATUS is 1 if the set is equal to the one that is named.

use percent_encoding::{AsciiSet, percent_decode, percent_encode, percent_encode_byte};
use std::borrow::Cow;
use std::io::Write;

#[path = "../../vector_test/src/sets.rs"]
mod sets;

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

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    fn letters(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| b'a' + self.below(26) as u8).collect()
    }

    /// Letters with something else every now and then
    fn words(&mut self, len: usize) -> Vec<u8> {
        let every = 1 + self.below(40);
        (0..len)
            .map(|_| if self.below(every) == 0 { self.next() as u8 } else { b'a' + self.below(26) as u8 })
            .collect()
    }

    /// Pieces that a decoder has to tell apart
    fn escapes(&mut self, pieces: usize) -> Vec<u8> {
        let some =
            ["%", "%%", "%4", "%41", "%zz", "%4g", "%g4", "%c3%A9", "%C3", "%2", "%25", "%2541", "é", "a", "%%41"];
        let mut text = Vec::new();
        for _ in 0..pieces {
            match self.below(4) {
                0 => {
                    let len = self.below(40);
                    text.extend(self.letters(len))
                }
                1 => text.extend(percent_encode_byte(self.next() as u8).bytes()),
                2 => text.extend(some[self.below(some.len())].bytes()),
                _ => text.extend(format!("%{:02x}", self.below(128)).bytes()),
            }
        }
        text
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
}

fn hint(text: &mut String, (low, high): (usize, Option<usize>)) {
    text.push_str(&format!("{low}:{} ", high.unwrap()));
}

impl Cases {
    fn case(&mut self, kind: char, set: usize, input: &[u8], status: (usize, usize, usize), output: &[u8]) {
        let (from, to) = (input.len(), output.len());
        let (status, a, b) = status;
        writeln!(self.out, "{kind} {set} {from} {status} {a} {b} {to}").unwrap();
        self.out.write_all(input).unwrap();
        self.out.write_all(output).unwrap();
        self.out.write_all(b"\n").unwrap();
    }

    fn encoding(&mut self, number: usize, bytes: &[u8]) {
        let encoded = percent_encode(bytes, sets::set(number));
        let text = encoded.to_string();
        let cow: Cow<str> = encoded.clone().into();
        assert_eq!(cow, text);
        let borrows = matches!(cow, Cow::Borrowed(_)) as usize;
        self.case('e', number, bytes, (borrows, 0, 0), text.as_bytes());
        if bytes.len() <= 200 {
            let mut pieces = String::new();
            let mut left = encoded;
            loop {
                hint(&mut pieces, left.size_hint());
                match left.next() {
                    Some(piece) => pieces.push_str(&format!("{} ", piece.len())),
                    None => break,
                }
            }
            self.case('p', number, bytes, (0, 0, 0), pieces.as_bytes());
        }
    }

    fn decoding(&mut self, text: &[u8]) {
        let decoded = percent_decode(text);
        let bytes: Vec<u8> = decoded.clone().collect();
        let cow: Cow<[u8]> = decoded.clone().into();
        assert_eq!(cow, bytes);
        let borrows = matches!(cow, Cow::Borrowed(_)) as usize;
        self.case('d', 0, text, (borrows, 0, 0), &bytes);
        match decoded.clone().decode_utf8() {
            Ok(it) => self.case('u', 0, text, (matches!(it, Cow::Borrowed(_)) as usize, 0, 0), it.as_bytes()),
            Err(error) => self.case('u', 0, text, (2, error.valid_up_to(), error.error_len().unwrap_or(0)), &[]),
        }
        if text.len() <= 100 {
            let mut hints = String::new();
            let mut left = decoded;
            loop {
                hint(&mut hints, left.size_hint());
                if left.next().is_none() {
                    break;
                }
            }
            self.case('h', 0, text, (0, 0, 0), hints.as_bytes());
        }
    }

    fn steps(&mut self, number: usize, steps: &[u8]) {
        let first = sets::set(number);
        let mut set = first.union(AsciiSet::EMPTY);
        for step in steps.chunks(2) {
            let it = step[1];
            let other = sets::set(it as usize).union(AsciiSet::EMPTY);
            set = match step[0] {
                0 => set.add(it),
                1 => set.remove(it),
                2 => set.complement(),
                3 => !set,
                4 => set.union(other),
                _ => set + other,
            };
        }
        let is_same = (&set == first) as usize;
        let set: &'static AsciiSet = Box::leak(Box::new(set));
        let members: Vec<u8> =
            (0..128).map(|byte| b'0' + (percent_encode(&[byte], set).to_string().len() == 3) as u8).collect();
        self.case('s', number, steps, (is_same, 0, 0), &members);
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()) };
    let mut random = Random { state: 20261220 };

    // Each byte alone, and at each place of a short text
    for c in 0..=255 {
        cases.case('b', 0, &[c], (0, 0, 0), percent_encode_byte(c).as_bytes());
        for number in 0..sets::COUNT {
            cases.encoding(number, &[c]);
        }
        for place in 0..36 {
            let mut bytes = random.letters(36);
            bytes[place] = c;
            cases.encoding(1 + place % 8, &bytes);
        }
        // Each character as either digit, and what follows `%%`
        cases.decoding(&[b'%', c, b'7']);
        cases.decoding(&[b'%', b'7', c]);
        cases.decoding(&[b'%', b'%', c, b'7', c]);
        cases.decoding(&[b'%', c]);
        cases.decoding(&[c]);
    }

    // Each pair of digits, in both cases
    for byte in 0..=255 {
        cases.decoding(format!("%{byte:02x}").as_bytes());
        cases.decoding(format!("%{byte:02X}%").as_bytes());
        cases.decoding(format!("%{:x}{:X}", byte >> 4, byte & 15).as_bytes());
    }

    for len in (0..=130).chain([1000, 4097, 1 << 16, (1 << 17) + 7]) {
        for number in 0..sets::COUNT {
            let bytes = random.bytes(len);
            cases.encoding(number, &bytes);
            let bytes = random.words(len);
            cases.encoding(number, &bytes);
            cases.decoding(&bytes);
            cases.decoding(percent_encode(&bytes, sets::set(number)).to_string().as_bytes());
        }
        let bytes = random.letters(len);
        cases.encoding(1, &bytes);
        cases.decoding(&bytes);
        cases.decoding(&random.bytes(len));
    }

    // `%` and what follows it at each place around the groups of 16
    for end in ["%", "%4", "%41", "%zz", "%4z", "%%41", "%é"] {
        for len in 0..70 {
            let mut text = random.letters(len);
            text.extend(end.bytes());
            cases.decoding(&text);
            text.extend(random.letters(20));
            cases.decoding(&text);
        }
    }
    for _ in 0..4000 {
        let pieces = random.below(12);
        let text = random.escapes(pieces);
        cases.decoding(&text);
        cases.encoding(random.next() as usize % sets::COUNT, &text);
    }

    for _ in 0..4000 {
        let number = random.below(sets::COUNT);
        let mut steps = Vec::new();
        for _ in 0..random.below(8) {
            let step = random.below(6) as u8;
            steps.extend([step, if step < 2 { random.below(128) } else { random.below(sets::COUNT) } as u8]);
        }
        cases.steps(number, &steps);
    }
    for byte in 0..128 {
        for number in [0, 1, 10, 13] {
            cases.steps(number, &[0, byte]);
            cases.steps(number, &[1, byte]);
        }
    }
}
