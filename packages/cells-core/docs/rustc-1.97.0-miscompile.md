# rustc 1.97.0 compares nested Options wrongly

Found on 2026-12-24. The repository's toolchain is 1.97.1 since, which fixes it (its release notes
name one change, a miscompilation in an LLVM optimization, number 159035 in the rust-lang
tracker). Nothing has been reported upstream from here.

`f() == Some(None)`, on an `Option<Option<usize>>`, goes wrong where `f` gives `None`. In the
optimized LLVM IR of the caller the tag is cut to one bit by `trunc nuw`, which promises that it is 0
or 1, but `None` is -1. Turning MIR optimizations off (`-Zmir-opt-level=0`) doesn't change it. In the
cells core it was `Planning::choice_entries` at 25c0c4fe8, a wrong refusal of any reference in a list
in the `wasm-release` profile; the crate has no `unsafe` code. `match` and `matches!` on the same value
came out right in the wasm program. Other enums with a niche tag were not tried.

| Program | 1.97.0 (LLVM 22.1.6) | 1.90, 1.94, 1.96, 1.97.1, 1.98 to 1.101, 1.102 beta, 1.103 nightly |
| --- | --- | --- |
| Native x86_64 | segfaults at 1, 3, s and z; right at 0 and 2 | right at 1, 2, 3, s and z |
| wasm32 | takes the wrong branch for 0 at 1, s and z; right at 2 and 3 | right at 1, 2, 3, s and z |

Native, `rustc --edition 2024 -Copt-level=s -Ccodegen-units=1`; it should print
`0: not equal; 1: equal; 2: not equal;`:

```rust
#[inline(never)]
fn f(k: u8) -> Option<Option<usize>> {
    if k == 0 { None } else { Some(if k == 1 { None } else { Some(k as usize) }) }
}
#[inline(never)] fn yes() -> &'static str { "equal" }
#[inline(never)] fn no() -> &'static str { "not equal" }
#[inline(never)]
fn g(k: u8) -> &'static str { if f(k) == Some(None) { yes() } else { no() } }
fn main() { for k in 0..3u8 { print!("{k}: {}; ", g(std::hint::black_box(k))); } println!(); }
```

wasm32, the same with `--target wasm32-unknown-unknown --crate-type cdylib`; `g(0), g(1), g(2)` should
be `2, 1, 2`:

```rust
#[inline(never)] fn f(k: u32) -> Option<Option<usize>> { if k == 0 { None } else { Some(if k == 1 { None } else { Some(k as usize) }) } }
#[inline(never)] fn yes() -> u32 { std::hint::black_box(1) }
#[inline(never)] fn no() -> u32 { std::hint::black_box(2) }
#[unsafe(no_mangle)] pub extern "C" fn g(k: u32) -> u32 { if f(k) == Some(None) { yes() } else { no() } }
```
