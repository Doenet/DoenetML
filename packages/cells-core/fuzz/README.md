# Fuzzing the cells core

Four [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) targets feed the
core what comes from outside it. Each must end in a document, an error or a
diagnostic: never a panic, a stack overflow or an allocation trap, any of
which ends the wasm instance.

| Target          | Input                                                                  |
| --------------- | ---------------------------------------------------------------------- |
| `load_json`     | DAST JSON, as a host hands it to the loader                            |
| `load_binary`   | the binary wire format (`CDST`)                                        |
| `math_text`     | math text, in a `<math>`, a `<number>` and an attribute                |
| `load_and_tick` | a document (binary or JSON), then a student's requests, submits, presses and a save restored |

Each target is a function of `cells_core::testing::fuzz` and runs on a 1 MB
stack, wasm32's.

## Run

Nightly Rust and cargo-fuzz:

```sh
rustup toolchain install nightly
cargo install cargo-fuzz --locked
cd packages/cells-core
cargo +nightly fuzz run -O -s none load_and_tick fuzz/corpus/load_and_tick fuzz/seeds/load_and_tick -- \
    -max_total_time=600 -timeout=30 -rss_limit_mb=2048 -max_len=262144
```

The first directory collects what the run finds (ignored by git); the second
is the committed seed corpus. CI runs every target nightly
(`.github/workflows/cells-core-fuzz.yml`): twenty minutes for each
document target, ten for math text, whose coverage levels off sooner. The
time limit per input is 30 s.

The runs use no sanitizer (`-s none`). The core is safe Rust, apart from
one sound slice cast (`index.rs`), and so is math-expressions, so
AddressSanitizer finds nothing a panic doesn't; it slowed these targets
about eighty times and grew a run's memory past the limit. Under
`cfg(fuzzing)`, which cargo-fuzz sets, the core builds at most 20,000
components (`limits.rs`), and `load_and_tick` stops an input's acts once
they have ticked through 50,000 components (`testing/fuzz.rs`): a count a
student types into a repeat rebuilds it at each act (#3576), bounded but
slow, and the fuzzer looks for crashes, not for that.

## Reproduce a crash

A crash is written to `fuzz/artifacts/<target>/crash-<hash>` (an input
over the time limit to `timeout-<hash>`, over the memory limit to
`oom-<hash>`). The nightly job uploads it as an artifact and opens an issue
titled "Cells core fuzz: <target> crash", or comments on that issue while it
is open (`report-crash.sh`). To reproduce it:

```sh
cargo +nightly fuzz run -O -s none <target> fuzz/artifacts/<target>/crash-<hash>
cargo +nightly fuzz tmin -O -s none <target> fuzz/artifacts/<target>/crash-<hash>   # minimize it
```

or, on stable Rust, copy it into `fuzz/regressions/<target>/` and run
`cargo test -p cells-core --test fuzz_regressions`, which replays every file
there and every seed. Once fixed, keep the minimized input in
`fuzz/regressions/<target>/` under a name that says what it was, so it
stays fixed.

## What it changes

The inputs of `load_json` and `load_and_tick` that are DAST JSON are trees,
and three changes in four are made to the tree (`testing::mutate`): an
element put in a `<repeat>`, a `<select>` or another that makes its children
again, a part of one document put in another, a tag, a text or attributes
changed. libFuzzer's own changes, of bytes, keep the shape of the document
they start from: `<repeat for="1 2" valueName="v"><answer>$v</answer></repeat>`
panicked for weeks while the fuzzer ran each night, since no seed has an
`<answer>` in a repeat and no change of bytes puts one there.

## Seeds

`fuzz/seeds/` holds every golden document, `sir.doenet` and a small
document of each `cells-docgen` shape, in each target's format, and
hand-written math text. Regenerate the document seeds with
`scripts/fuzz-seeds.sh` (it needs the parser built) after a change to the
golden set or the generator.

`scripts/fuzz-corpus.mjs fuzz/corpus` adds every example of the docs and the
document of every spec case, about 7,000, to each target's corpus (it needs
the parser built). They aren't committed: the nightly job makes them, from
the docs and the specs as they are that night.

## Changes over time

`tests/live_walk.rs` walks documents whose counts and cases follow inputs
through typed values, saves and reloads, and checks after each act that they
show what a document written with those values shows. It is a test, not a fuzz
target, run by hand with a seed and a time limit, and by the nightly job for
five minutes:

```sh
WALK_SEED=7 WALK_SECONDS=60 cargo test -p cells-core \
    --features testing --test live_walk -- --ignored --nocapture
```
