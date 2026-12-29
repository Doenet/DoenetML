# Math text is parsed once, by the engine, and lowered

Status: implemented 2026-12-11 (`compile/ir/lower.rs`). Amends ADR 0005 (numeric math lowers to
operators: the "hand parser" it names goes), ADR 0011 (one symbolic engine:
"the remaining parser to unify" is unified) and ADR 0083 (math text is read as
the current core reads it: the compile no longer reads it a second way).
Issue #3049.

## Context

The compile reads every math text itself (`compile/ir/expr.rs`, a tokenizer
and a recursive-descent parser, ADR 0005) to:

1. find the `$ref`s inside it;
2. decide once whether it is numeric or symbolic (ADR 0043);
3. lower numeric math to plain, invertible operators (`3$a + 2` is `Scale`
   then `Offset`, so a drag writes back through it);
4. give geometry the linear coefficients of an equation (`<line>`).

The symbolic engine (math-expressions, ADR 0011) reads the same text again
wherever the math is symbolic, and ADR 0083 sends text outside the compile's
grammar to it (`Token::Opaque`, `Expr::Written`). So the core reads math text
twice, with two grammars, and the two can disagree; ADR 0011 rejected keeping
a parser of the core's own for just that reason, but kept this one. Its own
bugs are the core's to fix: 3,000 nested parentheses overflowed the stack
(#3035), which PR #3086 bounded with depth limits in this parser and by
keeping too-deep text from the engine, whose `flatten` recurses through a long
chain.

### What the compile's parser buys

Measured on the parent of this ADR's implementation (`claude/cells-3035-math-depth`,
native release build, one core of the session's container).

**Load time.** The per-phase profile (`CELLS_BUILD_PROFILE`, its `parse`
tally) of a load:

| document | load | the compile's parsing | texts parsed |
|---|---|---|---|
| `fixtures/sir.doenet` | 18.5 ms | 30 µs | 12 |
| benchmark `homework` | 2.7 ms | 29 µs | 15 |
| benchmark `lesson` | 2.1 ms | 18 µs | 10 |
| benchmark `venn` (`memory-bench-doc.xml`) | 5.1 ms | 49 µs | 59 |
| shape `depth`, 10,000 | 169 ms | 7.3 ms | 10,000 |
| shape `coords`, 10,000 | 271 ms | 20 ms | 20,000 |
| shape `poly`, 10,000 | 298 ms | 12 ms | 10,000 |
| shape `refs`, 10,000 | 378 ms | 7.6 ms | 10,000 |

(Load is `cells-bench`'s `load_cost`, the median of 5 to 9 loads; the
parse column is from one profiled load, whose timers inflate it.) Parsing is under
1% of a real document's load and 3–6% of a generated one's.

**Per text.** Two corpora (`crates/cells-core/tests/math-corpus/`): every
distinct text the compile's parser met in `cargo test --workspace` (1,530
of 23,744 parses; the depth tests' texts of over 3,000 characters left
out), and the 1,238 texts of the `<math>`, `<number>`, `<point>`,
`<vector>` and `<coords>` elements of the JavaScript worker's tests, each
`$ref` spelled as a leaf. Each text parsed 50 times
(`compile/ir/expr_measure.spec.rs`, `expr_measure_corpora`):

| corpus | parser | p50 | p90 | p99 |
|---|---|---|---|---|
| the core's tests | compile (`tokenize` + `Parser`) | 0.33 µs | 0.62 µs | 2.7 µs |
| | engine (`Engine::parse_tree`) | 2.3 µs | 4.2 µs | 17 µs |
| the JavaScript tests | compile | 0.31 µs | 0.69 µs | 1.2 µs |
| | engine | 2.1 µs | 5.4 µs | 11 µs |

The engine is about seven times slower per text, some 2 µs more.
Constructing its parser (`TextToAst::new`) costs 14 µs, six parses, so a
compile has to keep one. Parsing every text with the engine would add
under 0.2 ms to the real documents above and 20–40 ms (10–15%) to the
10,000-element shapes, before any caching of repeated text.

**Memory.** None to speak of: the parse arena (`Arena<RefId>`) is what the
plans, the build and the template graph read, whichever parser fills it, and
the engine's trees are dropped once lowered.

**Lowering and inversion.** Nothing downstream reads the compile's parser:
numeric-or-symbolic (`Arena::is_numeric`), the reference leaves
(`cell_leaves`), the lowering to operators and their inversion
(`build/expand/math.rs`, `compile/graph/math.rs`), linear coefficients
(`linear_coeffs`) and vector arithmetic (`read/vector_math.rs`) all read the
arena. Whatever fills the arena the same way keeps them.

**Where the two readings disagree.** Of the 1,530 texts of the core's tests,
40 parse differently (one parser refuses what the other reads, or one calls
numeric what the other calls symbolic); of the 1,238 JavaScript texts, 92:

- *The compile reads words as a product of symbols* (48 JavaScript texts):
  `a implies b`, `not a`, `x elementof R`, `angle ABC`, `vec a`, `60 deg`,
  `int f(x) dx`, `sin(90 deg)` are `a·implies·b` and the like to the compile,
  logic, sets, an angle, a vector, degrees and an integral to the engine.
  Each is symbolic either way, so the engine reads a `<math>`'s text in the
  end; but the compile's reading of its structure (its entries, its
  references' positions) is the wrong one.
- *The compile refuses what the engine reads*: `$a**2` (a power), `floor 3.9`
  (a call without parentheses), `max(3 17 5-4)`, `round($a, 1)`,
  `min($a)`, and missing operands (`2+`, `x^()`), which the engine reads as
  the blank and ADR 0083 already gives to the engine in a `<math>`'s own text.
- *The engine refuses what the compile reads*: deeper nesting (the engine
  stops at 64 frames of its recursion, which is 11 nested brackets or calls;
  the compile at 128 levels since #3086), `clamp(…)` (DoenetML's function, which the engine does
  not know and splits into letters), and `x_3 / x_2 + x_1 x_4`, which the
  engine parses (a subscript is its `Index`) but the core's builder tree
  (`sym::Tree`) has no node for.

**Depth in the engine.** On a 1 MB stack (wasm32's), native release build:
nesting of brackets, signs, powers and calls is refused by the engine's
parser ("too deeply nested"), never overflowing: 11 nested brackets or calls
parse, 12 do not. A chain is not bounded: a sum, a product or a
juxtaposition of 2,000 terms overflows the stack (1,000 pass), a
juxtaposition while parsing, a sum or product when the binary chain the
parser builds is flattened (`Engine::parse_tree` flattens) or, past 10,000
terms, dropped.

## Decision

1. **The engine is the one parser of math text.** Every math text the compile
   reads is parsed by math-expressions (the engine's text parser, with
   DoenetML's applied functions and the compile's own, `clamp`), its
   references spelled as leaves (`cellN<plan>`), as the engine already reads a
   symbolic math's text. One parser serves a whole compile.
2. **The compile lowers the engine's tree into its parse arena**
   (`compile/ir/lower.rs`), which keeps everything downstream:
   - a number, a free symbol and a reference leaf are themselves; `pi` is π
     and `e` stays the symbol the lowering reads as Euler's number (ADR 0083);
   - a sum or product of several terms (the engine's, flattened) is the
     left-to-right chain of binary operators the compile's parser made
     (`a - b` and `a - 3`, a term negated or a negative number, are a
     `Sub`), so the operators a numeric math lowers to, and their
     inverses, are those of before;
   - a subscripted symbol (`x_1`) is one symbol;
   - a power, a quotient and a negation are themselves; a call to a function
     the lowering knows (`Func`) is a `Call` when its arguments are as many as
     it takes, as before;
   - a value with entries (a tuple, a list, an interval, a set, a matrix) is
     a `Shape`;
   - anything else the engine reads (a relation, logic, a call to another
     function, an integral, an angle) is `Written`: math only the engine
     reads, over its references and free symbols, always symbolic (ADR 0083
     decision 2).
   Text the engine parses only by filling a missing operand with the blank
   (`2+`) is an error where it was, and the engine's where ADR 0083 made it
   so (a `<math>`'s own text).
3. **Numeric or symbolic, references, lowering, inversion and linear
   coefficients are unchanged**: they read the arena, as before.
4. **The compile's grammar goes**: `Parser` and its depth limits. The
   tokenizer stays as a lexer that splits text where the compile needs
   structure before any parse (a point list's items, an interval's
   endpoints, a condition's operands, an equation's sides); it decides
   nothing about what a piece means, which the engine parses. A later change
   may split structure from the engine's tree instead and delete it too.
5. **Depth is the engine's, but for a chain** (`MAX_MATH_DEPTH`): text whose
   sum, product or juxtaposition runs to more terms at one level than the
   core walks is refused before it reaches the engine
   (`sym::workarounds::longest_chain`), a seam to delete once math-expressions
   builds a long sum without recursing through it
   (`docs/math-expressions-requests.md`, item 4). Nesting is bounded by the
   engine's own limit, and the lowering bounds the depth of the chains it
   builds as the compile's parser did.

6. **No author's or student's word is read as a reference.** A reference is
   spelled for the engine as a leaf symbol, `cellN<i>` or `cellM<i>`, and
   the engine reads any such word back as one: `<math>cellM0</math>` read
   as a reference the math does not have, which panicked
   (`build/expand/resolve.rs`, found by stream B's fuzzer). No spelling is
   safe from an author, since the engine reads any word with a digit
   whole, so a word of that spelling (`cellN` or `cellM` and a digit, not
   after a letter; `sym::engine::reserved_leaf`) is refused wherever text
   enters: the compile's tokenizer and a math's own text, with a located
   `cells-bad-math`, and a student's text (`Engine::parse`,
   `math_of_text`, `number_of_text`) as invalid input. The lowering maps a
   leaf only to a reference of its text (`tests/reserved_leaf_names.rs`).

## Considered options

- **(b) Keep `expr.rs`**, with a differential test against the engine's
  parser over a corpus of math text. Rejected: the measurements show no cost
  that pays for two grammars. The compile's parser is under 1% of a real
  document's load; the engine's slower parse adds under 0.2 ms there, and
  a tenth to a generated document of 10,000 elements, which caching can
  take back. A differential test would have to pin every disagreement above as
  accepted or fix it in the compile's parser, which is the work of writing
  a second engine parser by hand and keeping it in step.
- **Lower from the engine's handle** (import the parse into the engine and
  walk its expression) rather than its builder tree. Rejected: the tree
  (`sym::Tree`) is the engine's export the core already converts both ways,
  and a parse the compile only reads need not be stored.
- **Cache parses by text.** Done: a real document parses a few dozen texts,
  but a generated one parses one per element, mostly the same text over
  other references and numbers (`$c3 + 3`, `$c4 + 4`). The text is
  spelled with its references and its numbers each a leaf, numbered by
  where they first appear (`cellN0 + cellN1`), so it repeats, and a thread
  keeps what the engine parsed each text to (up to 4,096 texts, then it
  starts over). Without it, the engine's parse made the generated shapes
  below 25–60% slower to load. (Numbers joined the key on 2026-12-14; see
  Migration.)

## Consequences

- One reading of math text. The compile's structure of a math (its entries,
  its numeric-ness, where its references sit) is the engine's, so a text the
  compile once read as a product of words (`a implies b`) is the engine's
  logic, sets, angles and integrals.
- Numeric math reads what the engine reads: `$a**2` is a power and
  `floor 3.9` a call. `max(3 17 5-4)` is `max` of one product, which is
  refused as before. `tests/math-corpus/changed-readings.md` lists every
  corpus text whose reading changed, beside the JavaScript core's.
- A trailing sign is part of a symbol to the engine, as in a letter grade
  (`A+`): `2+` is the symbol `2+`, symbolic, where the compile refused it as
  a missing operand. A missing operand elsewhere (`2 + * 3`, `x^()`) is
  still refused outside a `<math>`'s own text.
- Nesting deeper than the engine's limit (11 brackets or calls, where the
  compile allowed 128) is refused with the engine's reason. Outside the depth
  tests, the deepest nesting in the core's test corpus is 8 (one text) and in
  the JavaScript tests' 5; in the real documents (the docs' examples, the
  benchmark's and the core's fixtures) 3. The current core reads math text
  with the same engine (math-expressions 3.0.0-alpha.1, its Rust core as
  wasm) and refuses at the same depth. Raising it is item 5 of
  `docs/math-expressions-requests.md`.
- A subscripted symbol (`x_3`, the engine's `Index`, which the builder tree
  `sym::Tree` has no node for) is one symbol, as the compile read it.
- Load is about the same, medians within 1% (Migration).

## Migration

Done 2026-12-11. `compile/ir/lower.rs` parses and lowers; the compile's
`Parser` and the measurement harness that compared it are gone. Every test
of `cargo test --workspace` passed unchanged, every cost snapshot included,
but the depth tests, which now hold the engine's nesting limit
(`tests/math_depth.rs`). `compile/ir/lower.spec.rs` tests the lowering and
snapshots each corpus text's reading (numeric, symbolic, or refused and
why) in `tests/math-corpus/*.readings`.

Load before and after, `cells-bench`'s `load_cost` in a native release
build, both built on the same machine and run in turn; the minimum and the
median of six rounds of five loads (21 for `sir`):

| document | before, min / median | after, min / median |
|---|---|---|
| shape `depth`, 10,000 | 154 / 168 ms | 150 / 168 ms |
| shape `poly`, 10,000 | 237 / 263 ms | 263 / 266 ms |
| `fixtures/sir.doenet` | 13.6 / 16.5 ms | 16.5 / 16.5 ms |

`poly` writes two references in each text, which the lowering maps back
one by one; its median is 1% slower. The wasm's size was not measured.

*Amended 2026-12-14.* The performance gate of #3098 (exact counts from a
counting allocator) found the cost the timings above missed: the cache's
key kept the text's numbers, so a document whose elements differ by a
constant (the `breadth` and `refs` shapes, `$p.x + i`) missed it every time,
parsed every text with the engine and held up to 4,096 parses through the
load. Against the commit before this ADR's implementation, `breadth` at
10,000 elements peaked 54 bytes an element higher (4,732 against 4,678) and
`refs` at 10,000 made 1,233,774 allocations against 992,774. Two changes
take that back:

- **Numbers are leaves of the key too**, spelled back as numbers when
  lowered (and inside a symbol the engine makes of a trailing sign, `2+`).
  Every corpus text reads as it did; only the engine's messages lose their
  positions (`Expecting ) (at 17)` is now `Expecting )`), which counted
  characters of the compile's spelling, not the author's text.
- **A parse's buffers are kept** (the key, its leaves, the depths of what is
  lowered) rather than allocated each time.

Now, against the same commit: peak heap is the same in every shape at
10,000 (breadth 4,678 and refs 7,176 bytes an element), the bytes a load
allocates are fewer (4 to 76 an element), and a load makes one allocation
more per element (refs-10k 1,002,774), the engine's owned name of each
leaf symbol (`Sym::name`).
