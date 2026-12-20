# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `percent-encoding`

Copyright (c) 2013-2025 The rust-url developers, under the [MIT](licenses/percent-encoding/LICENSE-MIT) or
[Apache-2.0](licenses/percent-encoding/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `percent_encoding/src/lib.rt` | The interface of version 2.3.2, in its `src/lib.rs`: the names, the signatures, and what each function does. The shortest functions are as there |
| `percent_encoding/src/ascii_set.rt` | The interface in its `src/ascii_set.rs`, and how `NON_ALPHANUMERIC` is made. The set is stored in another way |
| `percent_encoding/src/encode.rt` | The table of `percent_encode_byte`, with three characters for each byte |
| `example/src/main.rt` | Some texts of its documentation |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Percent-encoding elsewhere in Rattle

The [README](README.md) names three other projects. Nothing here comes from them.

## The definition

`percent_encoding/specs/Text.antt` follows the [URL standard](https://url.spec.whatwg.org/#percent-encoded-bytes) of the
WHATWG and section 2.1 of [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986), by T. Berners-Lee, R. Fielding and L.
Masinter. It copies no text from there. `tests/vector_test/src/sets.rs` has the sets that the URL standard names.

Testing 16 bytes for being in a set with two shuffles is a well known technique without a single source.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
