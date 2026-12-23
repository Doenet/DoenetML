# A copy shares nothing, and a copy with state is seeded when it is first shown

Status: proposed 2026-11-30.

Builds on ADR 0023 (an extend takes what it inherits as the referent binds
it), ADR 0059 (a copy shares its referent's draw), ADR 0017 (saved state),
ADR 0012 (the prefill rule) and ADR 0042 (a button pressed by the document
is a follow-up tick). Implements the
principles' `copy` and `copyWithState` (`docs/principles/copies.md`:
COPIES-1.1 to COPIES-1.3, and the question of which state a copy carries,
since settled in COPIES-1.2 (#3243), on Doenet/DoenetML
`claude/wizardly-cray-9tas6j` at `09aef56`).

## Context

The principles define two unlinked copies (COPIES-1.1 to COPIES-1.3, Tier 1):

- **`<T copy="$x"/>`** is x's DoenetML written again here. It carries no
  reader state, and its random components draw their own values, fixed for
  a variant and kept through a reload (COPIES-1.1).
- **`<T copyWithState="$x"/>`** is the same, starting from x's current
  reader state and keeping x's random choices at any depth (COPIES-1.2, COPIES-1.3).
  A copy made after the reader changed x starts where x is then, and keeps
  that snapshot through a reload, even when x changes after.

Both cut the link to x in both directions. Attributes written on the copy
override x's, and children written inside it are appended (COPIES-1.1, COPIES-1.10). A
reference whose referent is inside the copied part names the copy's
counterpart; one whose referent is outside keeps it and stays live (COPIES-1.4,
COPIES-1.6). Names inside are private, reached through the copy's name
(NAMES-1.4). A copy of a prop or a list entry holds the value it had when made
(COPIES-1.5). A copy of an extend pastes what the extend points to, under the
extend's own attributes (COPIES-2.1).

Today the cells core refuses `copy`, `copyWithState` and `copySource`
(`docs/principles-alignment.md` §4.2). It has most of what they need:

- **An extend with changes of its own** is planned from its record merged
  over the referent's, with what it inherits planned where the referent sits
  (`Planning::plan_with_extend`, ADR 0023): COPIES-1.1's override and COPIES-1.6's
  kept referents. What makes it an extend and not a copy is one step: every
  given leaf it did not give itself is a `Share`, linked to the referent's
  port (`compile/stages/plan/copies.rs`).
- **A container extend** gets clones of its referent's children, named under
  it (`compile/stages/outline/copies.rs`), each planned as a bare copy that
  aliases its counterpart.
- **A seed** (`ScopeConst::Seed`, the mechanism behind `prefill="$n"`)
  gives an essential cell another cell's value when it is first built, unless
  the session carries one, and does not bind the two afterwards
  (`Emit::seed_cells`).
- **Essential keys** carry essential values across rebuilds, so an iteration
  that goes and comes back keeps its values.
- **Load-time draws** come from streams keyed by stable key and scope, so
  an element at a new position draws anew. An extend shares its referent's
  draw by the same `Share` step, unless it writes what the draw depends on
  (`GivenId::Draw`, ADR 0059).

The JavaScript core finds a `copyWithState`'s moment of making
naturally: it makes the copy when its `<conditionalContent>` case is first
shown. The cells core builds every branch at load (a reactive choice), so a
seed would take x's state at load, not when the case opens, and COPIES-1.2's
probe (a copy revealed after the reader typed shows what was typed) would
fail. The JavaScript core also keeps snapshots through a reload by remaking
every copy at save and comparing (`copySnapshot.js`). COPIES-1.2 asks for "the
same author-visible result" from "a core that records the copy's own state
when it is made".

## Decision

### 1. A `copy` is an extend that shares nothing

`copy="$x"` is planned as `extend="$x"` with changes of its own always, never
the bare-copy alias, and with no `Share` pushed. Its given leaves start at
their given values. With no `Share`, its draws (ADR 0059) are its own, keyed
by its own stable key (COPIES-1.1). Nothing new is needed at build or tick time.

### 2. A container copy's clones are planned from their records

A clone of a copy is planned from its own record, not as a bare copy. A
reference in the record whose referent is inside the copied subtree is
rebased to the clone counterpart. One whose referent is outside keeps it, as
`rebase_record` does for a referent reached by a path. A copy of a copy is
expanded after its referent, as container extends are now. A copy of an
extend plans from what the extend points to, under the extend's own
attributes (COPIES-2.1).

A copy that writes changes of its own of a referent outside its scope
(reached by an index, in another repeat or choice) is refused with a
diagnostic, as ADR 0023 refuses an extend there.

### 3. A `copyWithState` is a copy seeded where an extend would share

Where `plan_with_extend` would push a `Share`, a `copyWithState` seeds the
port from the referent's: the clone's essential cell starts at x's and goes
its own way. Derived state needs nothing: it recomputes from the seeded
cells and the live outside references, which is COPIES-1.4 and COPIES-1.6.

A draw is not seeded: its `Share` stays a `Share`, so every draw in the
copied part is its source's (COPIES-1.3). A draw is a constant, so the alias
binds nothing that can change. A child added inside the copy is not in the
copied part and draws its own.

Where ADR 0059 gives an extend that writes what its draw depends on
(`DrawOn`) a draw of its own, a `copyWithState` is refused instead: an
attribute that decides a draw, or an added option, is an error (COPIES-1.3,
`doenet-e0068`, `doenet-e0069`). `DrawOn` is the list the check reads, in
place of the current core's `attributesDeterminingChoices`. A `copyWithState` of a URI behaves as `copy`
with `doenet-w0185`.

### 4. A seed may name a computed cell

A seed whose source is computed (an operator's output) takes the value the
source has once computed. A load seeds from the previous pass's values, and a
load whose seed reads a computed source runs one more pass (`settle`, which
already reseeds every pass after the first). This makes COPIES-1.5 a seed: a copy
of a prop holds the value seeded into its own essential value cell. The
prefill rule (ADR 0012) is unchanged for `prefill`. For a copy, the cycle
check treats the seed as reading nothing at tick time, which it does not.

An input's edit (amended 2026-12-23, #4433): a `copyWithState` of an input
made while the reader is typing in its source starts with that edit
entered, as the current core's copy does. Its value is seeded from the
source's `immediateValue`, not from the value the edit is typed over, and
its `immediateBase` is not seeded, so it holds no edit of its own in
progress. The source keeps its edit unentered. What the copy's value then
decides goes on as it would after an entry: an input the copy's value
disables enters its edit (SAVING-2.4), as any input disabled with an
edit does.

### 5. A `copyWithState` is made when it is first shown

A `copyWithState` has two hidden ports:

- **`shown`**: 0/1, the product of the `active` cells of the cases around it
  (its gate), or 1 when no case is around it. It is marked `read_by_action`,
  so it is live.
- **`made`**: an essential 0/1, initially 0.

The rule: **a copy is seeded from x as x is the first time the copy is
shown**.

- **Shown when built.** At load, or in an iteration or scope a rebuild
  makes, the copy is seeded at build (decision 3). When that build settles,
  `made` is set. A load or rebuild writes it, like the seed.
- **Shown later.** When a tick settles and a copy's `shown` went from 0 to 1
  while its `made` is 0, the copy is made in a follow-up tick, as ADR 0042
  presses a button. The follow-up writes every seeded cell of the copy from
  its source's current value and sets `made`. The tick that opened the case
  has settled, so x is read as the reader left it, computed cells included.
- **Shown again.** A case that closes and reopens does not reseed: `made` is
  1. The copy returns with the state it was left in, as every branch does.

The make is a press with its own action, not a new kind of tick:

- **Ordering.** The copies a tick made are made in one follow-up tick,
  before any button that tick pressed. That way a button reads the copies it
  revealed. That follow-up counts once toward `MAX_FOLLOW_UPS`. Its writes
  may raise conditions or open cases in turn, and those follow as ADR 0042
  says.
- **Writes.** The follow-up writes the seeded cells directly, as a restore
  does, not as requests through the inverses. A copy under a hold
  (`fixed`, ADR 0022) is still made, and a seeded cell whose inverse would
  route elsewhere still takes its own value.
- **What does not fire.** A copy that was not there before the tick (a new
  iteration's) does not fire: it was seeded at build. A restore fires
  nothing (ADR 0042).

A `copy` has neither port: it has no state to take, so it is the same
whenever it is shown.

### 6. Saved state holds a made copy's snapshot when it differs

Saved state also holds (ADR 0017 holds every touched value):

- a `copyWithState`'s `made`, whenever it is 1;
- a seeded cell of a made copy, whenever its value differs from its seed
  source's current value.

A reload restores both before seeding, and a carried value is not seeded
again (`Emit::seed_cells`). So a copy whose source changed after it was made
keeps its snapshot. A copy whose source did not change holds nothing, and its
reseed gives the same value. A copy made before the reload is not made again
when its case next opens. A copy never shown holds nothing, and is seeded
when first shown, from x as it is then.

Seeding does not mark a cell touched. A student's later write to a copy
does, and is saved as any write is.

## Considered options

- **A cell that samples and holds.** A seeded cell follows its source while
  the copy is hidden and freezes when shown: one stateful operator, no
  follow-up tick. Rejected: it is a new kind of cell, the only one whose
  value depends on its own history, and the tick, the cycle check and saved
  state would each need a case for it. The follow-up tick exists, and a
  copy being made is an event, which is what ADR 0042 models.
- **Accept seeding at load.** Rejected: it breaks COPIES-1.2's
  copy-revealed-after-typing case, which is Tier 1 and the snapshot idiom
  authors use (`unlinked copy.test.ts:2112-2312`).
- **Build a case's branch only when first shown.** Rejected: it gives up
  ADR 0009's reactive choice, under which a change of branch is an ordinary
  tick, never a rebuild, for one tag.
- **Make each copy in its own follow-up tick.** Rejected: a case with many
  copies would exhaust `MAX_FOLLOW_UPS`, and copies made together do not
  read each other.
- **Requests through the inverses.** Rejected: a hold would refuse a copy
  of a fixed component, and an inverse could route a write on a cloned
  derived cell back to x, which is the link COPIES-1.1 cuts.
- **Mark seeded cells touched.** Rejected: ADR 0017 says writes by a load do
  not touch. Every copy would then be saved, and an edit that changes a
  source would never reach a copy nobody touched.
- **Remake and compare at save** (the JavaScript core's `snapshotStillMade`).
  Rejected: COPIES-1.2 asks to drop it. Comparing a seeded cell with its source is
  the same answer, and costs one compare per seed.
- **Paste the DAST before naming.** COPIES-1.1 read literally: clone the source's
  DoenetML at outlining and plan it as written there. Rejected: references
  in the paste would resolve again where it lands, which COPIES-1.6 reverses, and
  ADR 0023 already plans inherited parts where the referent sits.

## Consequences

- `copy` and `copyWithState` stop being refused. `copySource`, which the
  principles do not define, stays refused.
- A document with no `copyWithState` ticks as before: no `shown` port is
  live, and the follow-up check is empty.
- Every seeded cell of a hidden copy takes its seed at load, and again when
  first shown. The first seed is never seen.
- Saved state gains `made` flags and differing snapshots. A copy whose
  source nobody changed adds nothing.
- `GLOSSARY.md`: *Copy* names what a component-level reference makes, which
  this ADR calls an extend. Rename that entry *Extend*, and add *Copy* (an
  extend that shares nothing), *Copy with state* (one seeded where an extend
  shares) and *Made* (a copy with state that has taken its snapshot).
- **Parity.** This repository's JavaScript core predates COPIES-1.1. Its `copy` is
  what the principles call `copyWithState`, and its tests are written with
  that meaning. Until the JavaScript core takes #2467, the parity adapter
  (`test-core-cells.ts`) reads `copy` as `copyWithState`, or the parity
  report counts those tests as gaps of meaning, not of support.
- **Deviation kept.** COPIES-1.2's "a copy deleted and made again within a session
  keeps its snapshot" holds for a copy in a case (`made` is kept). For an
  iteration whose count falls and rises it holds too, by essential key. The
  principles name no other way to delete a copy.

## Migration

1. `copy`, decisions 1 and 2. Container clones planned from records with
   rebased references. Specs: COPIES-1.1, COPIES-1.4, COPIES-2.1, COPIES-1.6, NAMES-1.4 and COPIES-1.1's
   own draws (`unlinked copy.test.ts:285`, `:981`, `:1056`, `:1118`,
   `copy_keeps_referents.test.ts`).
2. `copyWithState` at load, decision 3: seeds in place of shares, choices
   aliased, and `e0068`, `e0069`, `w0185`
   (`group_copy_variants.test.ts`).
3. Seeds from computed cells, decision 4, and COPIES-1.5
   (`unlinked copy.test.ts:1689`).
4. `shown`, `made` and the make follow-up, decision 5, in
   `document/act.rs` beside `tick_and_follow`
   (`unlinked copy.test.ts:2112-2312`).
5. Saved state, decision 6
   (`unlinked_copy_reload.test.ts`).

## Implementation notes

Where the code departs from the text above, and why:

- **Clones** (decision 2) are planned by planning the original where it
  sits and rewriting that plan through the copies' maps
  (`compile/stages/plan/remap.rs`): each reference, expression and
  structural read (`Arg::Elem`) into the copied part names the clone. A
  copy's `$ref` children get entries of their own, planned the same way.
  A container copy (or extend) whose referent sits in another template
  (a group copied into a case, `$r[2].g`) clones the referent's children
  there: a clone's original is planned in its own template, and a
  reference in its plan that leaves the copied part is read through the
  copy's path (`rebase_ref`), so the snapshot idiom of COPIES-1.2 holds for a
  group.
- **Seeds** (decisions 3 and 4) are `ScopeConst::SeedOf(Arg)`: a port's
  value as it is, of the port's type. A copy's seeded cell is state
  whether or not a student can write it, so a rebuild carries it. A seed
  of a computed value is given its source's value once the build has
  computed, and the build computes again (`Structure::late_seeds`), in
  place of a further pass.
- **`shown` and `made`** (decision 5) are not ports. The build lists each
  copy with state's seeded cells and sources (`Structure::copy_seeds`);
  the document reads `shown` off the gates above the copy, and the session
  holds `made` by scope and element key (`Session::made`). Each seeded
  component of a copy is made on its own, which comes to the same, since
  its clones sit under the cases its root sits under.
- **Saved state** (decision 6) holds the made copies as a top-level
  `made` list beside `state`. A restore runs after the load has seeded,
  so it gives each seeded cell of a made copy that the state did not hold
  its source's restored value.

