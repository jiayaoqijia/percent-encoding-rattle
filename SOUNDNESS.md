# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Encoding gives exactly the text of the bytes.** That holds for every slice of bytes and every set of ASCII characters.
The contracts are in [`src/lib.rt`](percent_encoding/src/lib.rt), and the text is defined in
[`specs/Text.antt`](percent_encoding/specs/Text.antt).

**Decoding gives exactly the bytes that the text stands for.** A `%` that two digits don't follow stands for itself.
`decode_utf8` gives those bytes as text if they are valid UTF-8, and otherwise the place of the first error.

**Sets have exactly the bytes that they should**, after `add`, `remove`, `union` and `complement`. So do the constants
`CONTROLS` and `NON_ALPHANUMERIC`: [`proofs/Constants.antt`](percent_encoding/proofs/Constants.antt) tries all 128.

**A `Cow` borrows exactly when the contract says so.** For decoding, that is if nothing is decoded.

**Decoding undoes encoding if the set has `%`.** Without it, that can fail, as a proved example shows. These laws and
more are in [`specs/Lemmas.antt`](percent_encoding/specs/Lemmas.antt).

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- Four functions have an `unsafe` block, which turns bytes into a `str` or a `String`. The build asks for a proof that
  they are valid UTF-8, and has it. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or
  adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does the time depend on the data? | Yes. Don't use it for secrets if someone can measure the time |
| Does it behave as the Rust crate does? | 78,300 cases give the same results. The contracts say nothing of the crate |
| Is the set the right one for a part of a URL? | Nothing. The caller chooses it |
| Is `size_hint` right? | The tests compare it with that of the Rust crate. It has no contract, and Rattle lets no proof of safety rest on it |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the text.** It is about 30 lines. [`proofs/Examples.antt`](percent_encoding/proofs/Examples.antt)
  has known texts that the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was a build from a clean clone, without a cache from earlier builds. A later build may use one.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
