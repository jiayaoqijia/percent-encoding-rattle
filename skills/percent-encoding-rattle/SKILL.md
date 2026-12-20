---
name: percent-encoding-rattle
description: "Use percent-encoding-rattle, proved percent-encoding and decoding for Rattle. Use when Rattle code (.rt files) builds or reads URLs, paths, queries or anything else with %20-like sequences, when porting Rust code that uses the `percent-encoding` crate, or when a proof has to say what such a text stands for."
license: GPL-3.0-only
---

# percent-encoding-rattle

Percent-encoding as in the URL standard, for any set of ASCII characters. Its contracts are proved, so your own proofs
can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `percent-encoding-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/percent-encoding-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "percent_encoding_rattle")
   local_path_override(module_name = "percent_encoding_rattle", path = "../percent-encoding-rattle")
   ```

3. Add `"@percent_encoding_rattle//percent_encoding"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`. If the program defines its own sets as constants, the target also needs
   `const_eval = True`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use percent_encoding::{AsciiSet, CONTROLS, NON_ALPHANUMERIC, percent_decode, percent_encode, utf8_percent_encode};
use std::borrow::CowSlice;

const FRAGMENT: &AsciiSet = &CONTROLS.add(b' ').add(b'"').add(b'<').add(b'>').add(b'`');

utf8_percent_encode("foo <bar>", FRAGMENT).to_string()              // "foo%20%3Cbar%3E"
percent_decode(b"foo%20bar%3f").decode_utf8()                       // Ok, with "foo bar?"

let bytes: Vec<u8> = percent_decode(b"100% %zz %41").collect();     // b"100% %zz A"
let bytes: CowSlice<'_, u8> = percent_decode(text.as_bytes()).into();
```

- **The caller chooses the set.** Bytes from 128 on are always encoded. `NON_ALPHANUMERIC` leaves only letters and
  digits, and fits for any name or value in a query. `CONTROLS` is a start for smaller sets, such as those of the [URL
  standard](https://url.spec.whatwg.org/#percent-encoded-bytes), which
  [`sets.rs`](../../tests/vector_test/src/sets.rs) has.
- **To get the same bytes back, the set needs `%`.** `CONTROLS` and the sets for a fragment, a path or a query lack it,
  because they are for text that may already be encoded.
- **Decoding never fails.** A `%` without two digits stays as it is. Only `decode_utf8` can give an error, when the
  bytes aren't valid UTF-8.
- **Decode once.** `%2541` decodes to `%41`, and decoding again gives `A`. Check paths after decoding, not before.
- **`+` isn't a space.** That belongs to the encoding of forms, which this library doesn't have.
- **The set has to be `&'static`**, so make it a `const`. `add` and `remove` need a byte below 128, and the build asks
  for a proof. For a literal there is nothing to do.
- **A `Cow` borrows if nothing changes**, so then nothing is allocated. Rattle has `CowStr<'_>` and `CowSlice<'_, u8>`
  for the Rust types `Cow<str>` and `Cow<[u8]>`.
- **There is no `decode_utf8_lossy`.** Give the decoded bytes to `String::from_utf8_lossy`, which has no contract.

## Prove with it

`Rattle.percent_encoding.specs` has the definitions, on lists of bytes. A set is its list of 16 `rows`:

| Word | Meaning |
|:--|:--|
| `encode rows bytes` | The text of the bytes |
| `decode text` | The bytes that a text stands for |
| `contains rows byte` | Whether the set has a byte below 128 |
| `is_encoded rows byte` | Whether the byte is encoded: it is in the set, or it is 128 or more |
| `escape byte` | `%` and two digits |
| `has_escape text` | Whether anything is decoded |
| `IsCow borrows bytes cow` | The `Cow` has these bytes, and borrows them if `borrows` is `true` |

What the calls say, where `encoded` is the result of `percent_encode` and `decoded` that of `percent_decode`:

| After | The fact is |
|:--|:--|
| `percent_encode(bytes, set)` | `known.percent_encode.ensures.value : encoded ≡ record { bytes = bytes; ascii_set = set }` |
| `encoded.to_string()` | `known.to_string.ensures.value : result ≡ encode encoded.ascii_set.now.rows encoded.bytes.now` |
| `percent_decode(text)` | `known.percent_decode.ensures.value : decoded.bytes ≡ text` |
| `let bytes: CowSlice<'_, u8> = decoded.into()` | `known.into-bytes.ensures.value : IsCow (not (has_escape decoded.bytes.now)) (decode decoded.bytes.now) bytes` |
| `decoded.decode_utf8()` | For `Ok`, that the bytes are valid UTF-8, and the same `IsCow` for the text. For `Err`, the place |

`Rattle.percent_encoding.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `decode-encode rows bytes has_percent small` | `decode (encode rows bytes) ≡ bytes`, where `has_percent : contains rows 37 ≡ true` |
| `are-bytes list items` | `small : AreBytes list`, so that each number is below 256, from what Rattle knows of a `&[u8]` |
| `encode-injective rows one other has_percent small small' same` | `one ≡ other`, from equal texts |
| `encode-append rows front back` | The text of a whole is that of its parts |
| `encode-same rows bytes plain`, `decode-same text plain` | Nothing changes, if no byte is encoded, or if there is no `%` |
| `encode-utf8 rows bytes small`, `length-encode rows bytes` | The text is valid UTF-8, and at most three times as long |
| `cow-contents borrows text cow is` | The contents of the `Cow`, from its `IsCow` |
| `bytes-in-turn it bytes`, `pieces-in-turn it pieces` | What an iterator gives when a loop or `collect` takes all of it |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses `decode-encode` and `cow-contents`. It also shows that
`contains rows 37 ≡ true` holds for `NON_ALPHANUMERIC` by computation, under `unfolding contains test_bit`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
