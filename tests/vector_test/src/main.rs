// Copyright 2026 The percent-encoding-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use percent_encoding::{
    percent_decode, percent_decode_str, percent_encode, percent_encode_byte, utf8_percent_encode, AsciiSet,
};
use std::borrow::{Cow, CowSlice, CowStr};

mod sets;

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

fn hint(text: &mut String, hint: (usize, Option<usize>)) {
    let high = hint.1.unwrap_or(usize::MAX);
    text.push_str(&format!("{}:{} ", hint.0, high));
}

type Status = (usize, usize, usize);

const FINE: Status = (0, 0, 0);
const WRONG: Status = (9, 9, 9);

fn encoding(set: &'static AsciiSet, input: &[u8]) -> (Status, Vec<u8>) {
    let text = percent_encode(input, set).to_string();
    // The same by way of a `str`, of the pieces, and of a `Cow`
    if let Ok(input) = std::str::from_utf8(input) {
        if utf8_percent_encode(input, set).to_string() != text {
            return (WRONG, Vec::new());
        }
    }
    let joined: String = percent_encode(input, set).collect();
    if joined != text {
        return (WRONG, Vec::new());
    }
    let cow: CowStr<'_> = percent_encode(input, set).into();
    let borrows = matches!(cow, Cow::Borrowed(_)) as usize;
    if cow.into_owned() != text {
        return (WRONG, Vec::new());
    }
    ((borrows, 0, 0), text.into_bytes())
}

fn pieces(set: &'static AsciiSet, input: &[u8]) -> Vec<u8> {
    let mut left = percent_encode(input, set);
    let mut text = String::new();
    loop {
        hint(&mut text, left.size_hint());
        match left.next() {
            Some(piece) => text.push_str(&format!("{} ", piece.len())),
            None => break,
        }
    }
    text.into_bytes()
}

fn decoding(input: &[u8]) -> (Status, Vec<u8>) {
    let bytes: Vec<u8> = percent_decode(input).collect();
    if let Ok(input) = std::str::from_utf8(input) {
        let same: Vec<u8> = percent_decode_str(input).collect();
        if same != bytes {
            return (WRONG, Vec::new());
        }
    }
    let cow: CowSlice<'_, u8> = percent_decode(input).into();
    let borrows = matches!(cow, Cow::Borrowed(_)) as usize;
    if cow.into_owned() != bytes {
        return (WRONG, Vec::new());
    }
    ((borrows, 0, 0), bytes)
}

fn hints(input: &[u8]) -> Vec<u8> {
    let mut left = percent_decode(input);
    let mut text = String::new();
    loop {
        hint(&mut text, left.size_hint());
        if left.next().is_none() {
            break;
        }
    }
    text.into_bytes()
}

fn text(input: &[u8]) -> (Status, Vec<u8>) {
    match percent_decode(input).decode_utf8() {
        Ok(cow) => {
            let borrows = matches!(cow, Cow::Borrowed(_)) as usize;
            ((borrows, 0, 0), cow.into_owned().into_bytes())
        }
        Err(error) => ((2, error.valid_up_to(), error.error_len().unwrap_or(0)), Vec::new()),
    }
}

fn steps(first: &'static AsciiSet, steps: &[u8]) -> (Status, Vec<u8>) {
    let mut set = *first;
    let mut i = 0;
    while i < steps.len() {
        let it = steps[i + 1];
        if it >= 128 {
            return (WRONG, Vec::new());
        }
        let other = *sets::set(it as usize);
        set = match steps[i] {
            0 => set.add(it),
            1 => set.remove(it),
            2 => set.complement(),
            3 => !set,
            4 => set.union(other),
            _ => set + other,
        };
        i += 2;
    }
    let mut members = Vec::new();
    for byte in 0..128u8 {
        members.push(b'0' + set.contains(byte) as u8);
    }
    (((&set == first) as usize, 0, 0), members)
}

// What this library gives for a case.
fn answer(kind: u8, set: usize, input: &[u8]) -> (Status, Vec<u8>) {
    let set = sets::set(set);
    match kind {
        b'b' => (FINE, percent_encode_byte(input[0]).as_bytes().to_vec()),
        b'e' => encoding(set, input),
        b'p' => (FINE, pieces(set, input)),
        b'd' => decoding(input),
        b'h' => (FINE, hints(input)),
        b'u' => text(input),
        _ => steps(set, input),
    }
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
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
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (set, next) = number(&data, from + 2);
        let (input, next) = number(&data, next);
        let (status, next) = number(&data, next);
        let (a, next) = number(&data, next);
        let (b, next) = number(&data, next);
        let (output, start) = number(&data, next);
        let middle = start + input;
        let end = middle + output;
        let (result, list) = answer(kind, set, &data[start..middle]);
        if result == (status, a, b) && list.as_slice() == &data[middle..end] {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
