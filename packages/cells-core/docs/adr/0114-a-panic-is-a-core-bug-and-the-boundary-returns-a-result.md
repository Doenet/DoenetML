# A panic is a core bug, and the boundary returns a `Result`

Status: proposed 2026-12-11 (#3043). Builds on ADR 0014 (an error depends
only on the source), ADR 0050 (a failure is a box) and the hardening of
#3035, #3036, #3037 and #3039.

## Context

The cells core runs in a wasm instance. A panic there is a trap: the
instance is gone, and with it the document and the student's session. No
ADR said what may panic, and nothing enforced it: outside tests the core
has about 150 `expect`, 90 `unreachable!`, 35 `unwrap` and thousands of
indexings, each a panic if its assumption fails.

Most of those assumptions are sound, and that is how they should be
written: an index the build made is in range, a definition the compile
stamped exists. But the hardening and fuzzing of December 2026 found
assumptions that bytes from outside the core broke: a cell index from a
renderer (`expr_text(u32::MAX)`), a point request on a math cell, a
binary DAST with a falling string offset, a reference with an empty path,
a `<document>` nested inside an element. Each was a panic where an error
or an empty answer belonged, because the code that read the input could
not tell a core invariant from a caller's promise.

## Decision

1. **A panic is a core bug.** No input may cause one: no wire-format
   bytes, no source an author writes, no index, value or text a renderer
   or a student passes, no saved state. A panic, `unreachable!`, `expect`,
   `unwrap` or index may stand only for an invariant the core itself
   establishes, and its message says which (`expect("a repeat has a
   count")`, not `unwrap()`).

2. **The boundary returns a `Result` or an empty answer.** These layers
   take what comes from outside and must check all of it before anything
   else reads it:

   - **Loading** (`dast/`, `Document::load*`): malformed bytes are
     `Error::WireFormat`; malformed but parsed source is a diagnostic at
     the element (ADR 0050).
   - **The tick's entry** (`document/request.rs`, `document/act.rs`'s
     public methods, `tick/`): a request on a cell the document has not,
     or a value the cell cannot hold, is dropped (`TickOutcome::dropped`);
     a rebuild that fails leaves the document as it was
     (`TickOutcome::rebuild_failure`).
   - **Restoring state** (`document/state.rs`): a state that does not fit
     is an error, and the document is unchanged.
   - **The binding** (`cells-wasm`): every index and value of every export
     is checked; an out-of-range one returns the export's empty answer
     (`None`, an empty list or string), or a `JsError` where the export
     returns a `Result`.

   Past the boundary, the compile, the build and the program may rely on
   what it checked, and panic on a broken invariant as a core bug.

3. **Lints enforce it at the boundary.** `clippy::unwrap_used`,
   `clippy::expect_used`, `clippy::panic`, `clippy::unreachable` and
   `clippy::indexing_slicing` are on (`warn`, and CI denies warnings) in
   the boundary's modules: `dast/`, `tick/`, `document/request.rs`,
   `document/act.rs`, `document/state.rs` and `cells-wasm`. A site that
   stands for a core invariant inside them is written so the lint sees
   it (`get` with the invariant named in an `expect`, under
   `#[allow(clippy::…, reason = "…")]` naming the invariant), never with
   the lint off for the module.

4. **The fuzzer checks the rule.** The fuzz targets (`fuzz/`, #3040) feed
   each boundary what an outsider can; any crash is a bug against this
   ADR, fixed at the boundary that let it through, and its input kept in
   `fuzz/regressions/`.

## Consequences

- A reader of core code can tell an invariant from an input check: an
  `expect` names what the core guarantees, and inside the boundary every
  panic site carries its reason.
- The boundary modules are migrated in steps, each a pull request that
  turns the lints on for one module and converts or justifies its sites
  with no warning left.
- Code past the boundary keeps its panics, which stay cheaper and clearer
  than threading `Result` through a build that cannot fail on input the
  boundary has checked. The fuzzer is the evidence that it cannot.

## Migration

1. This ADR; the lints on in `cells-wasm` and `document/request.rs`, with
   their sites converted (a `serde_json` result is the export's empty
   answer or a `JsError`; `attr_text` takes any component index) or
   named as invariants (the tick's reads and writes of the cells the
   inverse chose); and `clippy.toml` letting tests unwrap what they made.
2. `dast/`, once the hardened binary loader (#3036) has landed: its checks
   make every accessor's index an invariant of a loaded DAST.
3. `tick/`: the `desired[0].unwrap()` sites of `tick/invert.rs`, which
   read what the inverse planned.
4. `document/act.rs` and `document/state.rs`.
