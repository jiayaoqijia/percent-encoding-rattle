// Copyright 2026 The percent-encoding-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times encoding and decoding. This file also compiles against the Rust crate `percent-encoding`, with which it
// compares: see README.md.

use percent_encoding::{percent_decode, percent_encode, NON_ALPHANUMERIC};
use std::hint::black_box;
use std::time::Instant;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u8 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 56) as u8
    }

    // Nothing has to be encoded.
    fn letters(&mut self, len: usize) -> Vec<u8> {
        let mut text: Vec<u8> = Vec::new();
        for _ in 0..len {
            text.push(b'a' + self.next() % 26);
        }
        text
    }

    // Words of one to eight letters, with a space after each
    fn words(&mut self, len: usize) -> Vec<u8> {
        let mut text: Vec<u8> = Vec::new();
        while text.len() < len {
            let letters = self.next() % 8 + 1;
            for _ in 0..letters {
                text.push(b'a' + self.next() % 26);
            }
            text.push(b' ');
        }
        text.truncate(len);
        text
    }

    // Three quarters of them have to be encoded.
    fn bytes(&mut self, len: usize) -> Vec<u8> {
        let mut text: Vec<u8> = Vec::new();
        for _ in 0..len {
            text.push(self.next());
        }
        text
    }
}

// `len` is that of the bytes, also for decoding. `best` is the time of all rounds together.
fn report(name: &str, input: &str, size: &str, best: u64, len: usize, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 1000 / best;
    println!(
        "{:<12} {:<8} {:<9} {:>9}.{} ns {:>3}.{:03} GB/s",
        name, input, size, tenths / 10, tenths % 10, speed / 1000, speed % 1000
    );
}

const RUNS: usize = 9;

fn one(input: &str, size: &str, data: &[u8], rounds: usize) {
    let len = data.len();
    let text = percent_encode(data, NON_ALPHANUMERIC).to_string();

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(percent_encode(black_box(data), NON_ALPHANUMERIC).to_string());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode", input, size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let bytes: Vec<u8> = percent_decode(black_box(text.as_bytes())).collect();
            black_box(bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("collect", input, size, best, len, rounds);

    if input == "bytes" {
        return;
    }
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(percent_decode(black_box(text.as_bytes())).decode_utf8());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode_utf8", input, size, best, len, rounds);
}

pub fn all() {
    let mut random = Random { state: 20261220 };
    for (size, len, rounds) in [("32 bytes", 32, 200000), ("1 KiB", 1024, 10000), ("1 MiB", 1048576, 10)] {
        one("letters", size, &random.letters(len), rounds);
        one("words", size, &random.words(len), rounds);
        one("bytes", size, &random.bytes(len), rounds);
    }
}
