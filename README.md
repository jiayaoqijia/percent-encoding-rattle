<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">percent-encoding-rattle</h1>

<p align="center">
  <strong>The <code>%20</code> of URLs, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/servo/rust-url/tree/main/percent_encoding"><code>percent-encoding</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-4%20calls%2C%20proved-brightgreen" alt="unsafe: 4 calls, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20percent--encoding%202.3.2-78%2C300%20cases-blue" alt="tested against percent-encoding 2.3.2: 78,300 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/servo/rust-url"><img src="https://img.shields.io/badge/port%20of-percent--encoding-dea584?logo=rust&amp;logoColor=white" alt="port of: percent-encoding" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

A space in a URL is written `%20`: a percent sign, and the byte as two hexadecimal digits. Which characters need this
depends on the place in the URL, so the caller gives the set. This library writes such text and reads it back. Reading
never fails, because a `%` without two digits after it stands for itself. Two programs that read such a case in
different ways can disagree about what a URL means. Here it is proved what comes out, for every input.

```rust
use percent_encoding::{AsciiSet, CONTROLS, NON_ALPHANUMERIC, percent_decode, utf8_percent_encode};

/// https://url.spec.whatwg.org/#fragment-percent-encode-set
const FRAGMENT: &AsciiSet = &CONTROLS.add(b' ').add(b'"').add(b'<').add(b'>').add(b'`');

assert!(utf8_percent_encode("foo <bar>", FRAGMENT).to_string() == "foo%20%3Cbar%3E");
assert!(utf8_percent_encode("foo bar?", NON_ALPHANUMERIC).to_string() == "foo%20bar%3F");

let bytes: Vec<u8> = percent_decode(b"100% %zz %41").collect();
assert!(bytes.as_slice() == b"100% %zz A");
```

| Claim | Basis |
|:--|:--|
| Encoding and decoding give exactly the bytes that the definition says, for every input and every set, and nothing reads or writes memory that it shouldn't | **Proved** |
| Decoding undoes encoding if the set has `%`. Without it, `%41` can come back as `A` | **Proved**, both |
| It gives the same results as the Rust crate, in 78,300 cases | **Tested** |
| For 1 KiB and more in which nothing changes, writing and reading a whole text is 5.6 to 8.6 times as fast as with the Rust crate. All else is 1.05 to 2.5 times as fast | **Measured**, on one machine |

**Related work.** Others have percent-encoding in Rattle too:

- [AnshulDesai/rjq](https://github.com/AnshulDesai/rjq/tree/a248455f8abeb69638139f10387354e9dd29180a/proved/uri) has
  jq's `@uri` and `@urid` with exact contracts, and a proof that decoding undoes encoding. The set is fixed: all but the
  unreserved characters of RFC 3986. Decoding refuses a `%` without two digits.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/percent_encoding)
  has the same fixed set with SIMD code, and the encoding of forms. For a whole text, its contracts bound the length of
  the result.
- [vibed-and-tested/rust-on-rattle](https://github.com/vibed-and-tested/rust-on-rattle/tree/8ad378bc96b941671083a5199745f0a90546e1f8)
  tries to compile Rust crates unchanged, and lists `percent-encoding` 2.3.2 among those that Rattle doesn't compile.

This one adds the interface of the Rust crate with exact contracts: sets that the caller makes, iterators, results that
borrow when they can, and a `%` that stays if no digits follow. It has SIMD code under those contracts, and was tested
against the crate.

## Features

- **Proved from the definition**, for inputs of every length and for every set of ASCII characters.
- **Every `%` has a proved meaning**, also in `100%`, `%zz` and `%%41`.
- **Proved laws for callers**: decoding undoes encoding, different bytes have different texts, and an encoded text is
  ASCII.
- **Borrowing is proved too**: the contract says when a `Cow` borrows the input, and when it has its own copy.
- **SIMD code** that looks for the next byte to change, 16 at a time.
- **The functions of the Rust crate**, except for [one](#what-is-missing).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/percent-encoding-rattle.git
cd percent-encoding-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/percent-encoding.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/percent-encoding.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "percent_encoding_rattle")
local_path_override(module_name = "percent_encoding_rattle", path = "../percent-encoding-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@percent_encoding_rattle//percent_encoding",
    ],
    const_eval = True,
)
```

A constant such as `FRAGMENT` above calls `add` while the program is compiled. `const_eval = True` allows that for
functions of another crate.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`percent_encoding/specs/Text.antt`](percent_encoding/specs/Text.antt). Texts are lists of
bytes, `∷` puts one in front of a list, and 37 is `%`:

```
digit v = cond (ltb v 10) (48 + v) (55 + v)

escape byte = [ 37, digit (byte / 16), digit (byte % 16) ]

is_encoded rows byte = leb 128 byte || contains rows byte

encode _ [] = []
encode rows (byte ∷ rest) = cond (is_encoded rows byte) (escape byte) [ byte ] ++ encode rows rest

value c = …                        -- 0 to 15 for a digit in either case, and 16 for every other character

is_escape c high low = eqb c 37 && (ltb (value high) 16 && ltb (value low) 16)

decode [] = []
decode (c ∷ []) = [ c ]
decode (c ∷ d ∷ []) = [ c, d ]
decode (c ∷ high ∷ low ∷ rest) =
    cond (is_escape c high low) ((value high * 16 + value low) ∷ decode rest) (c ∷ decode (high ∷ low ∷ rest))
```

```mermaid
flowchart LR
    src["<b>percent_encoding/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>percent_encoding/specs</b><br/>what a text stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>percent_encoding/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `AsciiSet`: `add`, `remove`, `union`, `complement`, `+`, `!`, `contains` | The result has exactly the bytes below 128 that it should |
| `CONTROLS`, `NON_ALPHANUMERIC` | They have the bytes below 32 and 127, and all below 128 but letters and digits |
| `percent_encode_byte` | `%` and the two digits of the byte, in upper case |
| `percent_encode`, `utf8_percent_encode` | `to_string` and `format!` give `encode` of the bytes. So does the `Cow`, which borrows exactly if the text is one piece or empty |
| its iterator | Each step gives one encoded byte, or all bytes up to the next such one. The pieces together are the text |
| `percent_decode`, `percent_decode_str` | The iterator's bytes are `decode` of the text. So are those of the `Cow`, which borrows exactly if nothing is decoded |
| `decode_utf8` | That text if the decoded bytes are valid UTF-8, and otherwise the error with its place |

Nothing panics, and every call ends. `add` and `remove` need a byte below 128, and a program that can't show this isn't
built. The Rust crate panics there. Only `size_hint` has no contract, as everywhere in Rattle.

[`percent_encoding/specs/Lemmas.antt`](percent_encoding/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `decode-encode` | Decoding undoes encoding, if the set has `%` |
| `encode-injective` | Two texts are equal only if their bytes are, if the set has `%` |
| `decode-same`, `encode-same` | A text without `%` decodes to itself, and bytes that needn't be encoded stay as they are |
| `encode-append` | The text of a whole is that of its parts |
| `encode-ascii`, `length-encode` | An encoded text is ASCII, and at most three times as long as the bytes |

`CONTROLS` and the `FRAGMENT` above lack `%`, as in the URL standard. With such a set, `%41` stays as it is and then
decodes to `A`. [`proofs/Examples.antt`](percent_encoding/proofs/Examples.antt) proves this. [`example`](example) uses
`decode-encode` for a function that encodes a text again without changing what it stands for.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones of the public functions in [`percent_encoding/src`](percent_encoding/src),
  and the definition above. The proof checker also computes [known texts](percent_encoding/proofs/Examples.antt) from
  it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 391 | 216 | 1,623 |

That is about four lines of proof for each line of code. Most are about loops that work on runs of bytes, while the
definition takes one byte at a time, and about a `%` near the end of a run. The tables are no work, since the proof
checker tries all 256 bytes.

## Design

**Sets.** A set is 16 numbers. A byte's low half says which one, and its high half which bit of it. So one instruction
looks up the numbers for 16 bytes, another one the bits, and what is left says which bytes have to be encoded:

```mermaid
flowchart LR
    in["16 bytes"] -- "low halves" --> row["<b>look up</b><br/>a row of the set"]
    in -- "high halves" --> bit["<b>look up</b><br/>a bit"]
    row --> both(("and"))
    bit --> both
    both --> test{"all zero, and<br/>all ASCII?"}
    test -- "yes" --> next["the next 16"]
    test -- "no" --> first["the first that isn't<br/>ends the run"]
    classDef look fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class row,bit look
    class first done
```

**Writing.** A run is copied as a whole, and the byte after it comes from a table with three characters for each byte.

**Reading.** The first pass only looks for a `%` with two digits. If there is none, the result borrows the input, and
nothing is allocated. Otherwise the rest is copied, a run at a time:

```mermaid
flowchart LR
    in["text"] --> find{"a % with<br/>two digits?"}
    find -- "none" --> same["<b>borrow the text</b>"]
    find -- "found" --> copy["<b>copy the run</b>"]
    copy --> percent{"two digits<br/>after the %?"}
    percent -- "yes" --> byte["add the byte"]
    percent -- "no" --> keep["add the %"]
    byte --> copy
    keep --> copy
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class copy,byte,keep step
    class same done
```

The iterators give a piece or a byte at a time, without memory of their own.

## API

| Part | Available |
|:--|:--|
| Encoding | `percent_encode`, `utf8_percent_encode`, `percent_encode_byte` |
| `PercentEncode` | `Iterator` of `&str`, `Display`, `Into<Cow<str>>`, `Clone`, `Debug`, `PartialEq`, `Eq` |
| Decoding | `percent_decode`, `percent_decode_str` |
| `PercentDecode` | `Iterator` of `u8`, `Into<Cow<[u8]>>`, `decode_utf8`, `Clone`, `Debug` |
| `AsciiSet` | `EMPTY`, `add`, `remove`, `union`, `complement`, `+`, `!`, `contains`, `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq` |
| Sets | `CONTROLS`, `NON_ALPHANUMERIC` |

In Rattle the two `Cow` types are written `CowStr<'_>` and `CowSlice<'_, u8>`, from `std::borrow`.

### What is missing

- `decode_utf8_lossy`. Rattle's `String::from_utf8_lossy` has no contract, so nothing could be proved about the result.
  You can give it the decoded bytes yourself.
- A `no_std` build.

Three details differ. `contains` is private in the Rust crate, and its `AsciiSet` can't be copied. `Debug` shows other
fields. And where the Rust crate panics, for a byte from 128 on in `add` or `remove`, the build here asks for a proof.

The documentation of the Rust crate says that the `Cow` of an encoded text borrows if no byte is encoded. It also
borrows if the input is a single byte that is encoded, and this port does the same.

## Use it with an AI model

[`skills/percent-encoding-rattle`](skills/percent-encoding-rattle/SKILL.md) is a skill for Claude Code and other tools
that read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each
function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/percent-encoding-rattle
/plugin install percent-encoding-rattle@percent-encoding-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/percent-encoding-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Build the query of a URL from names and values, and prove that reading it gives them back.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`percent_encoding/src`](percent_encoding/src) | The code, with its contracts |
| [`percent_encoding/specs`](percent_encoding/specs) | The definition of the text, and laws for callers |
| [`percent_encoding/proofs`](percent_encoding/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 78,300 cases, and compares each with what the Rust crate 2.3.2 gave: the text or the bytes,
the length of each piece, each `size_hint`, whether the `Cow` borrows, and the place of an error in UTF-8. Among them
are:

- each of the 256 bytes alone with 14 sets, and at each of 36 places of a short text
- each character as the first and as the second digit after a `%`, and every byte in both cases
- all lengths up to 130 and four up to 128 KiB, with all sets, as random bytes and as words
- a `%` with seven different endings after 0 to 69 letters
- 4,000 texts of valid, broken and nested `%` sequences
- 4,000 chains of operations on sets, and each byte added to and removed from four sets, with all 128 members compared

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-nine planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `contains` reads the next row of the set
- `add` forgets the others in the byte's row
- `remove` adds a byte that isn't in the set
- `union` leaves out the last row of the second set
- `complement` gives the set itself
- `!` gives the set itself
- `NON_ALPHANUMERIC` lacks `~`
- `CONTROLS` lacks byte 127
- byte 255 is encoded as `%ff`, in lower case
- `percent_encode_byte` gives the text of the byte beside it
- the vectors take byte 128 for ASCII
- the vectors look up the wrong row
- the vectors look for `&` where they should look for `%`
- a run ends one byte too late
- the test of a single byte takes those from 128 on for ASCII
- the iterator skips the byte after one that it encodes
- the owned `Cow` lacks the last byte if that has to be encoded
- `Display` writes the first piece only
- the iterator gives its first piece for ever
- the `Cow` borrows the first piece if only one byte is left
- `G` is taken for a digit
- the two digits are swapped
- the second digit isn't checked
- the iterator of decoded bytes leaves out a `%` without digits
- such a `%` also takes the next character away
- after `%25`, its `5` stays in the text
- the search ends at the first `%` without digits, and reports that nothing has to be decoded
- the `Cow` is empty if something is decoded
- `decode_utf8` doesn't look at the bytes that it decoded

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

One call, and the lower the better. The length is that of the bytes. In `letters` nothing has to be encoded, `words` has
a space after every one to eight letters, and `bytes` are random, so three quarters of them have to be. The set is
`NON_ALPHANUMERIC`. `Rust` is `percent-encoding` 2.3.2, compiled by rustc 1.97 with LTO. Rattle always assumes a
processor with AVX2, and the last column lets rustc assume it too.

| Call | Input | Length | This crate | Rust | Rust with AVX2 |
|:--|:--|:--|--:|--:|--:|
| `encode` | letters | 32 bytes | **33.3 ns** | 59.3 ns | 89.8 ns |
| | | 1 KiB | **151 ns** | 1.02 µs | 2.01 µs |
| | | 1 MiB | **190 µs** | 1.06 ms | 2.07 ms |
| | words | 32 bytes | **164 ns** | 236 ns | 268 ns |
| | | 1 KiB | **2.50 µs** | 3.51 µs | 4.43 µs |
| | | 1 MiB | **4.13 ms** | 5.49 ms | 6.53 ms |
| | bytes | 32 bytes | **269 ns** | 400 ns | 425 ns |
| | | 1 KiB | **5.19 µs** | 6.96 µs | 9.22 µs |
| | | 1 MiB | **12.6 ms** | 13.8 ms | 16.2 ms |
| `collect` | letters | 32 bytes | **94.3 ns** | 118 ns | 118 ns |
| | | 1 KiB | **1.09 µs** | 1.71 µs | 1.72 µs |
| | | 1 MiB | **1.01 ms** | 1.58 ms | 1.58 ms |
| | words | 32 bytes | **105 ns** | 191 ns | 190 ns |
| | | 1 KiB | **1.29 µs** | 3.00 µs | 3.29 µs |
| | | 1 MiB | **2.93 ms** | 3.77 ms | 4.06 ms |
| | bytes | 32 bytes | **102 ns** | 213 ns | 212 ns |
| | | 1 KiB | **2.27 µs** | 5.60 µs | 5.84 µs |
| | | 1 MiB | **4.43 ms** | 7.52 ms | 7.66 ms |
| `decode_utf8` | letters | 32 bytes | **19.8 ns** | 35.3 ns | 35.1 ns |
| | | 1 KiB | **130 ns** | 999 ns | 1.01 µs |
| | | 1 MiB | **118 µs** | 1.01 ms | 1.01 ms |
| | words | 32 bytes | **93.1 ns** | 207 ns | 236 ns |
| | | 1 KiB | **1.63 µs** | 2.47 µs | 3.89 µs |
| | | 1 MiB | **3.40 ms** | 3.58 ms | 4.48 ms |

These are the best of 45 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`encode` is `to_string`, and `collect` makes a `Vec` from the iterator, one byte at a time. Where much changes, most of
the time goes into copying short runs, and the two crates come close: the smallest difference is 5 %, for `decode_utf8`
of 1 MiB of words. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Which set do I need?

It depends on where the text goes, and the library can't know that. `NON_ALPHANUMERIC` leaves only letters and digits,
so it fits for any name or value in a query. The [URL
standard](https://url.spec.whatwg.org/#percent-encoded-bytes) has smaller sets for each part of a URL, and
[`tests/vector_test/src/sets.rs`](tests/vector_test/src/sets.rs) has them as constants. If someone has to get the same
bytes back, the set needs `%`.

### Does it read `+` as a space?

No, and neither does the Rust crate. That belongs to the encoding of forms, `application/x-www-form-urlencoded`.

### Can I decode before I check a path?

Decode once, and then check what came out. `%252e` decodes to `%2e`, and decoding that again gives a dot. The contract
says what one call gives, and nothing about what a program does with it.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `percent-encoding` there.

### Why are there `unsafe` calls?

A `str` has to be valid UTF-8, and checking the text again would take time. `from_utf8_unchecked` doesn't check it, and
the build asks for a proof instead. The proofs say that an encoded text is ASCII, and that `decode_utf8` has checked the
bytes just before.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //percent_encoding:percent_encoding.dev` is faster than a build
and lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/percent-encoding-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

percent-encoding-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`percent-encoding`](https://github.com/servo/rust-url), copyright (c) 2013-2025 The rust-url
developers, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
