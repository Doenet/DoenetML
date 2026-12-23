# Compile once, build per structure: a hard line between the two

Status: accepted 2026-10-17. Every step of the migration is done; see Progress.
Amended 2026-10-29 (one load sequence), 2026-11-05 (ADR 0035: a build
gains a define stage, the abstract build stops at it, and the compile
holds no program) and 2026-11-05 again (the document owns the engine and
lends it to each build); see the amendments at the end.

The core works in three stages that differ in how often they run and what
they may depend on, and this ADR makes the line between them hard: each
stage has its own types, its own files, its own data that lives as long as
it does, and a rule for what it may read.

| Stage | Runs | Depends on | Produces |
|---|---|---|---|
| **Compile** | once, at load | the source and the seed | `Compiled`: templates, plans, element keys, diagnostics and boxes |
| **Build** | at load, then on every structural change | `Compiled`, the `Session`, iteration counts | cells, program, component table, `Structure` |
| **Tick** | per request | the build's program and cells | changed cells |

A **load** is a compile, then builds until the structure settles. A
**rebuild** is builds until it settles again. Nothing about the source is
redone after load.

## Context

The line exists in the code's vocabulary (`build/compile/`, ADR 0012's
"once per document", ADR 0014's "a function of the source") but not in its
types or its data, and most of the bugs a review of the core found
(`tests/known_bugs.rs`, history) sat on it:

- Every rebuild compiles the document again from the DAST, and lints it,
  because `Compiled<'a>` borrows the DAST and cannot be kept. On a large
  document with one small repeat, most of a rebuild is that compile.
- Work that depends only on the source runs per instance per build: a
  math's text is parsed for every iteration it is stamped in, on every
  build.
- Errors were found inside the build loop, so a build after load could box
  an element (fixed by ADR 0014 with a `Pass` flag that makes the first
  build of a load behave differently from the rest).
- `Carryover` mixes three lifetimes: what the source fixed (boxes,
  diagnostics), what the session accumulated (essential values, the scope
  table, strings interned at runtime, the math engine) and what the last
  build produced (its repeats and essential slots). A rebuild moves all of
  it out of the document and moves it back on failure; the bug where a
  failed rebuild restores an intermediate build's structure is a bug in
  that move.
- A rule placed on the wrong side is invisible until a student reaches the
  count or pick that breaks it, as ADR 0014's survey showed.

## Decision

### Compile: everything about the source, once

`compile(dast, seed) -> Arc<Compiled>`. `Compiled` owns its DAST (`Arc`),
has no lifetime parameter, and the `Document` keeps it for its life when
it can rebuild, that is when it has a repeat; one without never builds
again, and its compile, several times the size of the built document, is
dropped after load. It holds:

- the templates, reference plans, choices and expression arena (today's
  `Compiled`), with math text parsed to trees once;
- per element its key (saved state, ADR 0014's element key) and per
  template its owner;
- the canonical string ids (`extra_strings`);
- **the boxes and the diagnostic list**: lint, then the compile's own
  errors, then the **check**, the abstract build (ADR 0012, ADR 0014) that
  stands for every count and every pick and is discarded. Boxing and
  retrying happen here and nowhere else.

Compile has two steps, named for what they do: **plan** (DAST to templates
and plans, today's `build/compile/`) and **check** (the abstract build). A
rule whose answer cannot differ between two instances of the same source
belongs to plan; one that can, to check, which sees every instance (ADR
0014). Whatever compile can work out, it works out: a build never asks a
question of the source twice.

The check reuses the build's expand and resolve code through the abstract
build `View`. That is a dependency of compile on build's machinery, not on
its data: the `View` trait is the seam, and the abstract build's output
never leaves compile.

### Session: what a student's session accumulates

`Session` holds what must survive every build and nothing a build can
recompute: the scope table, every essential value by key (and values
parked for scopes no build has stamped yet), strings interned at runtime,
the math engine whose handles those values hold, and the seed. It also
keeps the count every repeat last asked for (`Session::counts`), only a
hint: a rebuild that brings an iteration back stamps its nested repeats
with them rather than with none, which spares a second pass when they
are still right. Saved state is `Session` serialized, all but that hint:
`save_state` writes it and `restore_state` fills it, with no knowledge of
builds.

A build reads the session; it does not move it. When a build succeeds, its
new essential values and scopes are written back to the session in one
step. When it fails, there is nothing to undo, because nothing was taken.

### Build: the document's shape at given counts

`build(&Compiled, &Session, &Structure) -> Result<Built, BuildError>` is
the one function a load and every rebuild run: expand, resolve, emit,
schedule. `Structure` is what one build made that the next starts from:
its repeats and their iteration counts, and its essential slots. A build
finds no authoring errors: `BuildError` has no variant for one, only the
gaps ADR 0014 calls `Unchecked`, a cycle and an unsettled structure. The
`Pass` flag goes away, since every build is the same kind.

Because boxes are fixed in `Compiled`, every build compiles to the same
templates and slot offsets, so essential keys are stable by construction.

### Tick

Unchanged: it reads the program and writes cells, and when a structural
cell changes it asks for a rebuild.

### Files

```
src/
  dast/        the parsed source and its wire formats
  components/  the tag vocabulary
  compile/     plan (today's build/compile/), check (cycles.rs, the
               abstract view), lint.rs, diagnostics.rs, element keys;
               `Compiled`
  build/       expand/, resolve, emit, the stamped view, `Structure`
  session.rs   `Session`, saved state
  program/     the instruction set
  tick/        the request engine
  document/    `Document`: an Arc<Compiled>, a Session, the current build
```

The rule a contributor follows: code that needs only the source goes in
`compile/` and runs once; code that needs counts goes in `build/`; data
that must outlive a build goes in `Session`, and nothing else does.

## Terms

The stages keep the words the code and the ADRs already use, given one
meaning each:

- **Compile**: the once-per-load stage (was the first third of a build).
  Its steps are **plan** and **check**.
- **Build**: one pass from `Compiled` and a session to cells (was compile,
  expand and emit; now expand, resolve, emit and schedule). **Stamp** stays
  the verb for one template made once in one scope, inside a build.
- **Settle**: build until every repeat's count matches its count cell. A
  load is compile, then settle; a **rebuild** is settle.
- **Session**: replaces the persistent half of `Carryover`.
- **Structure**: what one build made, which the next starts from (narrowed
  from today's, which also holds session data).
- **Carryover** and `Pass` are retired.

## Migration

Each step keeps the golden diff identical and is measured against the one
before, load and tick:

1. **Compile once.** `Compiled` owns its DAST; the document keeps an
   `Arc<Compiled>`; a rebuild skips plan, lint and check.
2. **Diagnostics in `Compiled`.** Boxing moves into compile; `Pass`
   goes; `BuildError` loses the authoring variants.
3. **`Session` from `Carryover`.** A build reads the session and writes
   back on success; the take-and-restore in `Document::rebuild` goes, and
   with it the failed-rebuild bug in `known_bugs.rs`.
4. **Hoist per-instance work into compile**: math parsed once, plan value
   types, prop lookups by name.
5. **Move the files** to the layout above; update ARCHITECTURE.md and
   GLOSSARY.md.

## Progress

**Step 1, compile once (done).** `build::compile` compiles, checks and boxes,
and returns the `Compiled` with the first build; `build::build` stamps a
kept `Compiled` and nothing else. `Compiled` owns its DAST and holds the
source's diagnostics (lint and boxed errors), so step 2's diagnostics and
the end of `Pass` landed with it. The document keeps the compile only
when it has a repeat, after dropping what only compiling reads (name and
role tables). Measured against the commit before:

- rebuild of a document with a large flat part and a small repeat
  (2,000 numbers and maths, a repeat of 3): 33–37 ms to 17–18 ms;
- rebuild of a 1,000-iteration repeat, in instructions: −0.2%;
- load, in instructions, ten fixtures: −2.3% (sir, whose later passes
  no longer compile) to +0.5%;
- heap held by a loaded document: unchanged without a repeat; +0.3% to
  +2% for the repeat fixtures, +11% for sir, a mixed document, whose
  compile is large beside its one small repeat.

**Step 3, `Session` from `Carryover` (done).** `Carryover` is gone.
`Session` (`session.rs` since step 5) holds the seed and sampling option, the
scope table, the value store (shared, written only by `Session::record`
before a build), parked restored values and runtime strings; `Counts`
holds what each repeat is stamped with; `Structure` keeps only what one
build made. `build(compiled, session, counts, reseed)` reads the
session and returns the next one in its output, so `Document::rebuild`
moves nothing out of the document: the failed-rebuild bug of
`known_bugs.rs` is gone with the take-and-restore, and its test is in
`tests/rebuild_cycles.rs`. (The signature and the engine as of the
engine's move, below.) The function that compiles and returns the first build is
`build::compile`, since compiling is its job; `Document::load` is a load.

**Step 4, per-instance work (done).** A math template's text is parsed
once per compile, not once per instance per build: in a document with
repeats, `Compiled::sym_trees` holds each text's parse, filled by the
first build that finds the math symbolic (numeric math is never parsed
this way). A document without repeats builds each template once and
parses without keeping the tree, which would only raise its load's peak
heap. Whether math parses is still asked by the build, since only math
the build finds symbolic is parsed; the answer depends on the text alone,
so the abstract build finds it as before. Two costs the profile showed in
every build went with it: the cycle-error labels no longer copy every
component's name into a `String` (they read the DAST when a cycle is
reported), and the seeds' math check and the repeat-depth scan no longer
hash every math cell and every scope. Measured against the commit before, in
instructions:

- rebuild of a 1,000-iteration repeat: −43%;
- load: −4.6% (repeat-1000), −2.2% (sir) to −0.03%; ticks within ±1.5%,
  except sir's, which rebuild: −19%;
- peak heap of a load: −3.7% (repeat-1000, repeat-10000) to 0; heap held
  unchanged.

Plan value types and prop lookups by name were not hoisted: after the
above the rebuild's profile is flat, and resolving a math reference's
kind (`math_ref`) is 2% of it.

**Step 5, files (done).** `src/compile/` is today's plan (the old
`build/compile/`), `lint.rs`, and `check.rs`, which holds `compile::compile`
and `compile::diagnose`: the boxing loop, the abstract build check, and for
a document checked by its one stamped build, that build, which the load
keeps. `compile::compile` returns the compile, that first build when there
is one, and the check's time; a load with repeats then builds its first pass
with `build::build` like every other. `src/build/` keeps expand, emit, the
view and the abstract build (`abstract_build.rs`, the old `cycles.rs`),
since the abstract build is build's machinery run through another view; it
offers compile exactly `build::abstract build` and `build::first_build`.
`src/session.rs` holds `Session` and `Counts`, which both stages read.
Compile's items are visible only inside `compile` except the plan types and
the expression arena, which the build stamps; build uses nothing else of
compile's.

**The engine into the session (done).** `Session::engine` holds the math
engine (`Rc<RefCell<Engine>>`); a build borrows it from the session it
reads and passes it on to the next, and the program keeps a clone of the
`Rc` for the tick, which reaches it as before, through one more pointer.
The engine only grows (but for what a lookahead stores and forgets, ADR
0006), so a failed rebuild, which may have imported into
it, leaves every handle the document holds valid and gives nothing back:
`take_engine` and `put_engine` are gone, and so is the fresh engine (and
math parser) `take_engine` made for every rebuild. The abstract build still
builds with an engine of its own. Against the commit before, in
instructions: load −0.6% to +0.03%; ticks −1.2% to 0, sir's, which rebuild,
−21%; a 1,000-iteration rebuild −1.4%.

**Memory (done for now).** In wasm, linear memory never shrinks, so what
a page keeps is a load's high-water mark, not what the document holds
after it; `scripts/wasm-memory.mjs` measures it. The compile was the
largest part of that peak, alive while the first build ran. Now:

- What only planning reads (the name table and geometry roles) belongs to
  the `Compiler` and goes when planning ends; the name table is one
  compact map keyed by interned name, not a `String` and a `Vec` per name
  per ancestor. The plans' spare capacity goes too, before the check.
- A build sizes its tables by the compile's element and slot counts or the
  previous build's (`Session::last_build`), with an eighth to spare, and
  emit counts its slots before reserving; nothing the document keeps
  holds a reservation it did not fill.
- Equal math expressions share a handle (ADR 0011), so neither a rebuild
  nor an unchanged result grows the engine.
- The wasm binding takes the input bytes and frees them once the DAST is
  read (`Document::load_owned`).

Linear memory a load grows by, in MiB, from the commit before step 4 to
the commit that finished this:

| fixture | before | after |
|---|---|---|
| chain-1000 | 1.63 | 1.13 |
| repeat-1000 | 3.13 | 2.56 |
| sir | 2.63 | 2.31 |
| select-1000 | 11.38 | 6.06 |
| wording-1000 | 13.94 | 10.13 |
| grid-1000x10 | 18.19 | 11.75 |
| adventure-3 | 24.06 | 17.94 |
| symchain-1000 | 5.81 | 3.50 |

What remains at the peak is mostly the compile's plans (an `Elem` is 112
bytes, a prop's `Source` 48) beside the first build's tables and the
document it makes.

A document no longer keeps its DAST: it was the largest part of what a
flat document held, kept only so a renderer could read literal
attributes (`attr_text`, `literal_attrs`). Those are now a table of
string ids (`dast::LiteralAttrs`), gathered once the load settles, so
off its peak, and shared by every rebuild; a document with repeats still
reaches the DAST through the compile it keeps. Heap a loaded document
holds, MB, before and after: select-1000 2.34 to 0.55, grid-1000x10 4.21
to 2.25, wording-1000 3.84 to 1.99, adventure-3 8.12 to 4.63, chain-1000
0.37 to 0.14, symchain-1000 2.88 to 2.34; the repeat fixtures do not
change. A load's linear memory does not change either: the freed DAST is
what later rebuilds, a session's math and other documents on the page
reuse.

**`BuildError` (done).** `build::build` and `BuildOutput::schedule`
return `build::BuildError`, whose one variant is `Unchecked`: the compile
missed something. It has no way to say an author's error, a cycle
included: the compile finds every cycle, through the abstract build for a
document with repeats or selects and through the same loop check on the one
build of any other (it once left those to the load's schedule), and a load
can skip the check only with the crate's `testing` feature. The machinery
the build shares with the compile's check (expand, resolve, emit) fails with
a `Failure`, a fact about the source; the compile turns one into a
diagnostic, and the build can only turn it into a `BuildError`. A load and a
rebuild convert it into the crate's `Error`, so their API is unchanged. An
unsettled structure stays the rebuild's own error, since a single build
cannot fail that way. `tests/load_check_is_sound.rs` fails on any `BuildError`; it
used to let some failures end its stamping silently.

**What each stage takes from the other.** The build reads, from the
compile, the plan types (`compile::plan`, which includes `ElemKey`, since
the compile assigns element keys), the expression arena, and `Failure`;
the session and saved state read only `ElemKey`; the tick reads neither.
The compile reads, from the build, only what its check runs:
`build::abstract build`, `build::first_build` and `BuildOutput`, all in
`compile/check.rs`. Per-phase profiling (`profile.rs`) belongs to
neither. A change that needs more across the line is a change to this ADR.
(Amended twice since: `first_build` went with the one load sequence, and
no `BuildOutput` crosses the line since ADR 0035; see the amendments
below.)

## Consequences

- A rebuild costs expand, emit and schedule only. Load does the same work
  as before, in a different place.
- `Compiled` is immutable and shared, and depends on the source alone
  since the check builds every option of every select (ADR 0014's
  amendment): one per document, shareable across students and cacheable
  by a host that can keep it, and the load's diagnostics equal
  `diagnose`'s.
- The take-and-restore dance and the `Pass` flag disappear; a failed
  rebuild leaves the document untouched by construction.
- More of the code's rules become visible in where the code sits. A check
  placed in `build/` that can fail for an author is wrong on its face.

## Considered options

- **Keep one pipeline and cache the compile.** Smaller change, same speed
  for rebuilds, but `Carryover` and the boxing loop stay, and the line
  remains a convention.
- **Other names.** `Blueprint`, `Module` or `Schema` for `Compiled`;
  **instantiate** or **stamp** for build; `State` for the session.
  Rejected: "build", "compile" and "stamp" are already used this way across
  the ADRs and the code, so keeping them costs the least relearning;
  "instantiate" collides with `SymKind::Instantiate`; `State` collides with
  DoenetML's state variables and with saved state, which is the session
  serialized.
- **Make the check independent of build's code.** Rejected: the abstract
  build's value is that it runs the very resolution the build runs, so the
  two cannot disagree about what a reference reaches.

## Amendment: one load sequence, 2026-10-29

As accepted, the compile checked a document with repeats or selects
through the abstract build and any other through its first stamped build,
which the load then kept as its first pass (`build::first_build`). Which
path a document took decided whether its builds classed value slots by the
abstract build's record or by their own walk (ADR 0018), whether its live
cells came from the record or the walk (ADR 0019), and whether its
structural depth was known; a test load with the check off added a third way
to each. Now every document goes through the abstract build and every load
builds from pass zero: compile, abstract build, build until the structure
settles. The compile reads no session, so it depends on the source alone by
construction and `tests/compile_purity.rs` is gone. The record is the one
way a build classes its slots (`compile/plan.rs`, `Record`), the depth is
always the abstract build's, and `Error::UnstableStructure` is gone with the
unchecked case. The price is one more expand and emit at load for a document
without repeats or selects, about the size of its one build; ADR 0012's
measurement of 2026-10-29 has the numbers. Reading the record in every build
also found a bug the first-build path had hidden: a class the record cannot
name (a reactive choice's interface component is synthesized and has no
template slot) was taken as live whatever read it, so a pruned build
computed an interface prop nothing reads from branch cells the record had
pruned and failed as unchecked. Such a class is now live only when a root or
a live class reads it, as in the abstract build's walk (`build/live.rs`).

## Amendment: the abstract build stops at define, 2026-11-05

ADR 0035 splits emit in two at the line the code drew inside it. **Define**
merges aliased slots into the cells they will share, orients the author's
operators and classes every cell; **emit** numbers the cells, pools and
folds the constants, binds the instructions, seeds values and makes
tapes. A build is expand, resolve, define, emit, schedule. The abstract
build runs expand, resolve, its checks and define, and makes no program;
emit runs only in a stamped build and reads no view.

So what the compile reads of the build is now `build::abstract_build`,
which returns `AbstractFindings`, and `build::abstract_signature`, the
input signature (ADR 0017) read off the same definitions, both in
`compile/check.rs`, with the signature's types for `compare_versions`
(`compile/compare.rs`). No `BuildOutput` crosses the line: the compile
never holds a program, made or discarded. The view is read by expand and
resolve, by the abstract build's checks, and once by define, for a loop
of aliases; never by emit or anything after it.

The rule a contributor follows gains a line: a diagnostic raised in emit
is misplaced, as one raised in a stamped build is, and a view read in emit
is a bug. The price the amendment above names, one more expand and emit
at load for a document without repeats or selects, is now an expand,
resolve and define; ADR 0012's section of 2026-11-05 has the numbers.

## Amendment: the document owns the engine, 2026-11-05

"The engine into the session" put the math engine in `Session` as an
`Rc<RefCell<Engine>>`, beside the cache of constant handles (ADR 0028,
`Session::math_constants`), so that it outlived every build. A rebuild
made whole new `Document`s, each pass's computed with the engine, and the
old document had to stay whole if the rebuild failed; the shared `Rc` let
both hold the engine. It cost a build that took `&Session` yet wrote to
the engine through the `RefCell`, every new session cloning the handle, a
request cloning it so its borrow did not hold the document, and an
abstract build making a `Session` only to reach an engine. (The program
no longer keeps a clone for the tick, as the section said: a tick lends
it `&mut Engine`.)

The document's fields already fell in two groups, what one build made and
what outlives every build; the struct now says so. `Document` is `built:
Built`, which a rebuild replaces, `session`, `math: MathStore`, `loaded`
and how a tick recomputes. `MathStore` (`session.rs`) is the engine and the
constant handles, which the session no longer holds. A build takes
`&Session` and `&mut MathStore`; `settle` lends the document's math to
every pass, which yields a `Built` and the session it returned, and a
rebuild that settles replaces `built` and `session` and nothing else. A
failed one leaves the document as it was but for what its math gained,
which, as before, only grows: the engine never truncates, and an equal
expression made again finds its handle, so every handle the document
holds stays valid. A load makes a `MathStore` and moves it into the
document; the abstract build makes its own, so no handle it makes reaches
a document, as ADR 0028 requires of the constant handles.

`Document` reads as its build (`Deref<Target = Built>`), so `doc.cells`
and the build's read methods, now `Built`'s, are unchanged; nothing
derefs mutably, so what writes to a build names `doc.built`, and a
borrow of the engine beside one of the build is two fields lent at once,
not a cloned handle. `BuildOutput::schedule` takes the math the build was
lent and makes a document that owns it; `schedule_built` gives the
`Built` and the session, for a caller that keeps its math itself, as a
test that carries one session through many builds does. `parse_math`
takes `&mut self`, since it adds to the engine. Cloning a document now
copies its engine, which rebuilds the parser, where it used to share it:
only tests clone a document. No behavior changed: the golden dump is
identical.

## Amendment: a host's cap is an input of the compile, 2026-12-11

The compile depends on the source and one more input (the seed is the
session's, which the build reads): what a host sets at load that a
planner reads (`HostSettings`, from `LoadOptions`). It holds the host's
`maxNumAttempts` flag (#2937, with #2498's semantics), which each
answer's and each section-wide check work's limit is planned under: the
smaller of the author's limit and the cap, or the cap alone where the
author wrote no limit or one that is no number. The diagnostics and the version comparison
are about the source and plan without it. The host's other behavior
flags are the document's, not the compile's: `readOnly` refuses every
tick, and `autoSubmit` submits in the tick that changes a response. The
display flags are the worker's (its bridge withholds what they hide).

## Amendment: a host's words are an input of the compile, 2026-12-12

`HostSettings` also holds the words of the document's language
(`LoadOptions::words`, #2945; ADR 0001's amendment of the same date): a
section's planner reads its name and title template there. The
diagnostics and the version comparison are about the source and plan
without them, and a locale change is a new load.

`HostSettings` also holds the host's `showCorrectness` flag
(`LoadOptions::show_correctness`, decided 2026-12-21): with it false, no
answer or container shows correctness, whatever its author writes, and a
reference to `showCorrectness` reads false (answer.show-correctness). The
diagnostics and the version comparison plan without it too, and a change
of the flag is a new load.

## Amendment: a compile is not kept across loads, 2026-12-15

For a short time each source's compile was kept for its next load in
the same thread (#3132, for #3027): a cache in thread-local state, keyed
by the wire-format bytes and the options the compile depends on. It is
gone. Measured, a kept compile saved 70–96% of a load of most documents
(1–5 ms for typical ones, 26–47 ms for the largest real ones), but no
default path reloaded a source in the same wasm instance. The viewer
starts a new worker for every rebuild: a variant change, an editor
recompile, a locale switch, a retry. Only the opt-in shared-core
workers and a reload with saved state that could not be restored would
have reused one. The cost was real: global state whose lifetime no
document owned, holding each source's bytes and compile, with exports
to size and clear it.

If the viewer ever keeps its worker across a variant change, the
reuse should be explicit instead: a document rebuilds from the
`Arc<Compiled>` it already holds (`Loaded::compiled`, kept today only
for a document with a repeat), so the compile has an owner. A load
still compiles through `Document::compile`, apart from the build, for
that.
