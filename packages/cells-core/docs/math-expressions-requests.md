# What the cells core would like from math-expressions

The cells core calls the Rust engine directly (`math-expressions` in
`crates/cells-core/Cargo.toml`, pinned by revision; ADR 0011). Where the
engine reads or evaluates math differently from what DoenetML wants, the core
works around it in `crates/cells-core/src/sym/workarounds.rs` and the fix is
listed here, so that each workaround can be deleted once the pin includes it.
The parity test (`crates/cells-core/src/compile/ir/expr.spec.rs`) and the
workarounds' own tests (`sym/workarounds.spec.rs`) say when one is no longer
needed.

This list is the cells core's. The JavaScript worker reaches the engine
through the compat package, and its requests are in the repository root's
`MATH_EXPRESSIONS_UPSTREAM_REQUESTS.md`.

Checked against revision `13543bf1ce6c986f8b554b6a2cc20644a34319d9`. Each
entry reproduces with the `math_expressions` crate alone.

## Open

### 1. No value at an infinity or a pole

`evaluate_to_constant` answers `None` for a function of an infinity or at a
pole, and `evaluate_fast_f64` for any infinity:

```rust
let e = TextToAst::new(Default::default()).convert("log(0)")?;
evaluate_to_constant(&e) // None; DoenetML wants -inf
```

Others: `exp(-infinity)` (wants 0), `sqrt(infinity)` (inf),
`atan(infinity)` (π/2), `acot(0)` (π/2), `atanh(1)` (inf),
`min(-infinity, 5)` (-inf), `max(-infinity, 5)` (5), `csc(0)` (inf).

**Ask:** evaluate over the extended reals as `f64` does, at least where the
result is real: the limit at an infinity and the signed infinity at a pole.

**Workaround:** `Engine::evaluate` evaluates the expression as `f64`
arithmetic where the engine has no value (`workarounds::evaluate_f64`), over
the numeric lowering's functions. The sampling path has its own, older
version of the same workaround (`Engine::real_where_nan`, ADR 0095), which
fills only infinities and only for what the sampling tape compiles.

### 2. A signed exponent is misread

```rust
convert("2^-1") // Mul([Pow(2, Sym("-")), 1]): 2^(−) · 1, so NaN
```

Wanted: `Pow(2, Neg(1))`, as `2^(-1)`, and `e^-x^2` as `e^(-(x^2))`.

**Workaround:** `workarounds::regroup_powers` puts the signed exponent in
parentheses before the text is parsed (`2^-1` → `2^((-1))`). It covers
exponents it can delimit for sure (a number, one letter, a cell leaf, `pi`,
`infinity`, a bracketed group); a call in an exponent (`2^-sin(x)`) is still
misread. Text only, not LaTeX.

### 3. `^` is left-associative

```rust
convert("2^3^2") // Pow(Pow(2, 3), 2): 64
```

Wanted: `2^(3^2)`, 512, as in mathematics and as the numeric lowering reads
it.

**Workaround:** the same `regroup_powers` groups a chain of powers from the
right before parsing (`2^3^2` → `2^(3^(2))`), with the same limits as 2.

### 4. The pattern matcher is not exported

`<matchesPattern>` asks what the current core asks of `math.match(pattern,
params)`. The engine has that matcher, in `math-expressions-rs-wasm`'s
`js_match.rs`, but the `math_expressions` crate does not export it (nor a
default-mode entry for it), so a Rust caller cannot reach it.

**Ask:** export the matcher from the `math_expressions` crate, with its
options (`allowImplicitIdentities`, `allowPermutations`, the variables a
placeholder may or may not be, the excluded matches).

**Workaround:** `sym/pattern.rs` holds a copy of it as it stands at the
pinned revision, on the current core's math tree; its tests in
`components/operators/matches_pattern.spec.rs` say when the copy and the
engine part.

### 5. No numeric eigen-decomposition or root search

`eigenvalues` and `eigenvectors` are exact (roots of the characteristic
polynomial over the rationals), and there is no numeric root search of an
expression on an interval. `<eigenDecomposition>` and `<solveEquations>`
want what the current core's `mathjs` `eigs` and its Brent search find:
numbers, for any square matrix of numbers and any equation in one variable.

**Ask:** a numeric `eigs` over `f64` (complex eigenvalues included) and a
bracketed root search (`fzero`, `fminbr`) over a compiled expression.

**Workaround:** `sym/eigen.rs` (shifted QR on the Hessenberg form, null
spaces by row reduction) and `sym/solve.rs` with `sym/brent.rs` implement
them in the cells core.

## Closed

*(None yet.)*

## Adding an entry

Reproduce it with the `math_expressions` crate alone and the revision the
core pins, say what DoenetML wants, put the workaround in
`sym/workarounds.rs` (not spread over its callers), and give the workaround a
test that fails when the engine changes underneath it.
