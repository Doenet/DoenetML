# Saving: saved state and reload

What a reload restores, what is saved, and how saved state is keyed.

Part of the [DoenetML principles](README.md). `SAVING-1.n` are Tier 1, author guarantees;
`SAVING-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### SAVING-2.1: a reload restores exactly what the reader saw
**Saved work the viewer can't read is never overwritten silently** (done by #2763, closing
#2759): after a restore the host reports as failed, or of state in a format the viewer can't
read, the viewer holds every state report (and score) until the reader chooses "Replace saved
work with this", or a later usable restore arrives, so a truncated or unreadable row can still be
repaired. Documented for hosts under `SPLICE.getState`.

Evidence:
- `T/utils/statePersistenceContents.test.ts:88`, `:200-336` (a revealed solution, an opened hint,
  a paginator page, a slider, a graph's pan, a code editor);
- `T/tagSpecific/answer.test.ts:10114-10448` (submitted responses of each type);
- `curve.bezier.test.ts:2965` (#2328);
- `conditionalcontent_case_state.test.ts:117`;
- `repeatForSequence.test.ts:1916-2382`;
- `T/copying/unlinked_copy_reload.test.ts`.

The end-to-end form is `packages/test-cypress/cypress/e2e/DocViewer/saveLoadState.cy.js`.

Recent fixes show where the current representation is fragile:
- **Math loses its type through JSON** (#2316, #2321, #2323, #2328, #2380). ADR 0017 keeps a kind
  with each entry instead. #2380 (closing #1973 and #2190) fixed the last known cases: a dragged
  `anchor` reloaded as a bare tree, so a PreFigure graph drew the moved component at the origin.
  It also added a guard, `T/baseComponent/essentialMathReload.test.ts`: every `hasEssential`
  state variable whose default is a math-expression must restore it as one. The guard cannot
  see a variable whose default is `null` but which later holds a math-expression.
- **A restore raced an array's size** (#2328).
- **Restored values were trusted rather than recomputed**, so a restored "just submitted" could be
  stale. **Fixed by #2549** (closing #2325, #2174): a saved value is trusted only at load
  (`justRestoredAtLoad`); one restored later, when a case is shown again, is compared again. An
  answer's `justSubmitted` hashes its dependencies by `stateId`, so the hash is the same across
  builds (old hashes needn't be kept, SAVING-2.3). An input keeps an edit not yet entered only while
  `value` is still what the edit was typed over (`valueUnderEdit`, a fingerprint); otherwise its
  `immediateValue` follows `value`. **Fixed by #2597** (closing #2554): an edit doesn't come back
  when the value passed through it while the input was shown, then returned while withheld
  (`valueUnderEdit` is cleared when the input follows its value; for a `<mathInput>`,
  `<textInput>`, `<fractionInput>` and `<matrixInput>`, in the session and through a reload).
  **Decided** (D50; #2598): an input that isn't focused never shows an edit that wasn't entered.
  The core commits, when it is made, any input made from saved state or carried by a copy that
  isn't the one being edited. **Done by #2611:** the core keeps the input being edited, and after
  load and after each update or action enters the edit of every other input made, carried by a
  copy, or shown again (its own `updateValue`, with an `answered` event, as a blur does). So a
  `copyWithState` made by a drag shows the edit entered, an input a drag hides enters its edit
  when shown again, and a reload enters every input's edit; `__componentNeedingUpdateValue` is
  gone. **Done by #2616** (D50 decisions 2 and 3): an input enters its edit when it becomes
  disabled, or is made disabled, with the `answered` event; under `readOnly` the edit is entered
  with no event and nothing saved; an error entering one input's edit no longer rejects the
  request or stops the others. A `<fractionInput>` made from a property of another
  (`<fractionInput extend="$g.value"/>`) is `e0062`, as any input made from a math is, suggesting
  `bindValueTo` (pinned by #2635).
- **A restored value is matched by `stateId`; since #2481 also by type** (B36). The save records
  each component's type (`__componentTypes`), and a value whose type differs from the component
  now at that `stateId` is dropped. The ids themselves can still collide across a copy's
  different contents (SAVING-2.3, #2485).
- **Copies' saved snapshots concern `copyWithState` only** (D33). A `copy` carries no state from its
  source, so it has no snapshot: its own components save their state like written content. Both
  forms keep what decided their shape (the case, the type-change decision) through a reload.
- **What decided a copy's shape was not saved** (B31). #2443 saves the type-change decision and
  the case of a `<conditionalContent>` the copy was made from. Since #2481 a copy of a component
  named inside a case (`$cc.p`, `$cc.g.x`, `$cc[1]`) keeps that case too (B35), and since #2549 so
  does `$e.p` through an extend of a `<conditionalContent>`. Not held: a source a composite in the
  case makes (`$cc.r[2].p`, #2485 item 1), which needs the case kept built or iterations
  serialized with stable references.

A rewrite should save only true sources, and recompute everything else.

The diagnostics should match too. Today they can differ (#1499, comment): with
`$r[2].r2[1].q`, where `r` is a `<repeatForSequence length="$k">` whose iterations each hold a
repeat `r2` whose iterations hold a `q`, setting `k` to 1 shows nothing with no
warning, but after a save and reload the same document adds `doenet-w0104`. Loaded with one
iteration, the index is judged past the end for good, though `k` can grow (REPEATS-1.3).

The guarantee covers what the reader sees and the values that were stored. It does not cover
the core's internal identity for components: a component can come back with a different index
(the Tier 3 note below, #2349).

### SAVING-2.2: a reference's state is its source's, saved once; only the reader's work is saved
- `<mathInput extend="$mi"/>` is the same input shown twice. Whichever half the reader types
  into, one entry is saved.
- Exceptions: state a shadow keeps for itself, such as a copied hint's `open` or a shuffled
  choice's `submitted`.

Evidence:
- `T/utils/statePersistenceShadows.test.ts:96-395` (#1974);
- `statePersistenceContents.test.ts:62`, `:79`, `:180` (#1940, the SCORM size budget).

### SAVING-2.3: saved state is keyed by what is written, not by build order
Keys look like `/~P@x` (a name path plus an attribute), `<composite>|n` and `|case<i>|`.

**State saved before 0.8 is not carried over** (decided, November 2026). 0.8 can't reload state
saved by 0.7, and 0.8 isn't released, so no saved state needs to survive the changes made on the
way to it. A change that renames keys, renumbers `stateId`s or changes what is saved needs no
migration, version marker or tolerance for older saves. What must hold is SAVING-2.1 within 0.8: a
reload restores what the reader saw, with the ids 0.8 assigns. (The 0.7 line is separate: a fix
backported to 0.7 still meets 0.7's saved state.)

Evidence: `T/utils/statePersistenceKeying.test.ts:51-359`, including `:190` "survives an edit
elsewhere in the document".

But the viewer restores only when the document's `cid` matches (`DocViewer.tsx:1204`, #830), so in
production *every* edit throws saved state away. "Survives an edit" is true only in the core.
ADR 0017 proposes carrying state across edits that are safe for every student (D18).

### SAVING-1.1: hidden or withheld content keeps the reader's work
This covers a repeat that shrinks and grows, a case switched away and back, and a group with
`rendered="false"`.

**From outside, withheld content acts as missing (decided, D40; #2152).** A value reference to
it is missing (`＿`, VALUES-1.2); an action that targets it does nothing, with an info; reading it
does not make it evaluate. It keeps its state, and comes back with it. This reconciles #2149's
"behaves as though deleted" with this rule (D18). **Done by #2549** (closing #2152): an
`<updateValue>` or `<callAction>` whose target is withheld does nothing, however it is fired,
with info **`doenet-i0060`** naming the target, and actions chained to it don't run; a reference
reads which property it names but not its value (`withheldValuesNotRead`); a withheld answer's
`justSubmitted` doesn't change until it is shown. An action inside withheld content doesn't fire
(#2529, ACTIONS-1.1).

`i0060` is rightly an info (#2597, checked for #2554): content that is shown and then withheld
needs a condition or a count that can change. An action on a case behind a literal `condition`,
which is never made, has no target and gets `w0043` as a warning, decided by the DoenetML.

**An action's target names one component** (#2597): `target` written as one reference to a
`<group>` of several components, a `<repeat>` or a `<repeatForSequence>` is warning
**`doenet-w0195`** at load, naming the target and what to write instead (`$g.a`, `$r[1].x`).
**Done by #2611** (LISTS-2.3, LISTS-2.4): a target that is a wrapper of one component (`$g` of a group
holding one input, `$r[1]` of an iteration holding one `<number>`, a pick, a shown case) reaches
it, at any depth, for `<updateValue>` and `<animateFromSequence>`. It also made `target="$r.mi"`
reach every iteration's `mi`; **D59 reverts that** (done by #2636): `target="$r.mi"` names
nothing, with `w0200` at load, and the target is written `$r[1].mi`. A wrapper of several is still only a
container (`w0044` when acted on). `w0044` is an info when what a composite holds can change
(DIAGNOSTICS-2.2), a warning otherwise.

---

## Tier 3

**A component's index is allocation order, and may change.**
A component's index, and the DOM id `_id_<index>` the viewer builds from it, follow the order in
which the core happens to make components. Nothing promises that order. It can differ:
- **after an edit**, for every component after the change;
- **between two loads of the same document, with only the reader's work changed.** #2349
  (closed as not planned) has an unlinked copy holding `$ci`, a reference to a choiceInput's
  value. On the first load `ci` has no selection when the copy is made, so the copy's list is
  made later. Loaded again with a saved selection, the list is made first, and the components
  after it move (13 → 15, 14 → 16, 15 → 12). Larger documents moved up to 18 of 56
  components;
- **within one session, in a different core.** The cells core reassigns indices whenever a
  structural change, such as a repeat's count changing, rebuilds the document (its ADR 0004).

The reader sees no difference. Values are restored by `stateId` (SAVING-2.3), so SAVING-2.1 holds.

**Rule:** anything that must identify a component across a reload, an edit or a rebuild uses
the component's name path or its `stateId`, never its index. Tests look components up again,
by name, after every load.
- `packages/test-cypress/cypress/e2e/variants/specifysinglevariant.cy.js` "replacements of
  composites are not included in generated variant info, reload" carried four input indices
  across `cy.reload()`. PR #2364 changes it to look the inputs up by name after each load.
- The paginator tests that do the same are all `it.skip`.

Tests that assert indices stay the same are Tier 3:
- `T/copying/group_copy_variants.test.ts:265` "a group copy's components keep their indices
  through a reload" (#2344). It checks that three answers' inputs have the same `componentIdx`
  after the page is loaded again with saved state. It holds for that document today, but a core
  that numbers components differently would fail it with no author-visible difference. The part
  worth keeping is that the reloaded answers find their saved state; check that by name instead.

The index is still exposed outside the core, in two places:
- recorded events name their component by index. A section's or document's `"submitted"` event
  names it only as `{ componentIdx, componentType }`, with no `rootName`
  (`submitAllAnswers` in `W/utils/scoredSection.js`). Since #2496 those events carry attempt
  counts, so a host has a reason to match them across a reload, and can't (D30);
- the viewer's DOM ids are built from it.

Whether those should use a stable key is decision D30. **Fixed by #2742** (D65 decision 3): an
unnamed answer's `rootName` is its `stateId`, the same on every load, so its submissions no
longer split. **Left** (#2750): section and document events identify their object only by
`componentIdx`; DOM ids of unnamed components are still index-based.
