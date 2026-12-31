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
let e = TextToAst::new(Default::default()).convert("exp(-infinity)")?;
evaluate_to_constant(&e) // None; DoenetML wants 0
```

(`log(0)` was here; DoenetML now wants NaN there, as the current core
gives, CORE-REQUESTS row 195.) Others: `sqrt(infinity)` (inf),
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

### 4. A long sum or product overflows the stack

The text parser builds a sum or a product as a chain of binary nodes, one
per term, and `flatten` recurses through it; juxtaposed terms (`x x x`)
recurse in the parser itself. On a 1 MB stack (wasm32's), in a native
release build, either overflows at 2,000 terms (1,000 pass), which is a
wasm trap that kills the instance. Dropping a chain unflattened recurses
too, overflowing somewhere between 10,000 and 100,000 terms:

```rust
let mut p = TextToAst::new(Default::default());
let sum = vec!["x"; 2000].join(" + ");
flatten(p.convert(&sum)?) // stack overflow; `convert` itself is fine
let juxt = vec!["x"; 2000].join(" ");
p.convert(&juxt) // stack overflow
```

**Ask:** build a run of `+`, `*` and juxtaposed terms as one n-ary node in
the parser's loop (no chain to flatten), and make `flatten` and the
expression's `Drop` iterative; or refuse a chain past a step budget, as
`max_parse_steps` bounds flat loops.

**Workaround:** `workarounds::longest_chain` counts the terms of the longest
run at one bracket level, lexically, and the compile refuses text over
`MAX_MATH_DEPTH` (512) terms before the engine sees it (ADR 0115).

### 5. Eleven nested brackets are the most the parser reads

`MAX_PARSE_DEPTH` (64) counts frames, about five per bracket level, so
`((((((((((((x))))))))))))` (12 levels) and `sin(` nested 12 deep are
"Expression too deeply nested". The JavaScript core, which reads math text
with the same engine (as wasm), refuses at the same depth; the cells core's
own parser read 128 levels before ADR 0115 made the engine its only parser.
No real document in the corpora nests deeper than 5.

**Ask:** a higher ceiling (the comment beside `MAX_PARSE_DEPTH` names an
iterative parser as the real fix), or a budget a caller can set through
`resource_limits` for a thread with a larger stack.

**Workaround:** none; deeper text is refused with the engine's reason. No
DoenetML in the test corpora nests deeper than 8.

### 6. The pattern matcher is not exported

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

### 7. No numeric eigen-decomposition or root search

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
