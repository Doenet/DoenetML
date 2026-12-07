# Interaction and state: inverses, saved state, actions, answers, variants

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`. Tiers are defined in the [README](README.md).

## How it works today, in one paragraph

An interaction is a request to change one value.
- **Inverting.** The writer (`W/core/EssentialValueWriter.ts:592`) asks that value's inverse
  how to achieve the change. The answer either passes a desired value on to a dependency
  (`setDependency`) or stores it (`setEssentialValue`). The chain stops at stored state, and
  everything downstream is recomputed forward.
- **Refusing.** `fixed`, and `fixLocation` on location variables, refuse requests before they
  are inverted.
- **Committing an input.** An input commits in two steps: `value := immediateValue`, then
  `immediateValue := value` as it actually turned out. The second step is what makes an input
  "snap back".
- **Saving.** Stored values are keyed by a document-derived `stateId` and saved.

---

## 1. Inverse updates and binding

### INT-1: an input shows the value it is bound to; editing it asks that value to change (Tier 1)
`<mathInput bindValueTo="$x"/>`, or an input with a child, shows `$x`. Typing changes `$x` if it
can be changed. Otherwise the input snaps back to `$x`.

The value comes from the first of these that exists: the child, then `bindValueTo`, then the
input's own stored value, with `prefill` as its default.

A reference as the child acts exactly as `bindValueTo` does, and is the form the docs, messages
and converter suggest (D65): `<mathInput>$m</mathInput>`. `bindValueTo` stays for a
`<choiceInput>`, whose children are its choices.

```xml
<math name="m" fixed>1</math><mathInput bindValueTo="$m"/>   <!-- type 5: shows 1 again -->
<number name="n">3</number><mathInput bindValueTo="$n"/>     <!-- type 5: n = 5 -->
```

Evidence, across every input type:
- `T/tagSpecific/mathinput.test.ts:2350`, `:2565`, `:2152`;
- `booleaninput.test.ts:336`, `:452`, `:484`;
- `textinput.test.ts:594`, `:726`, `:782`;
- `choiceinput.test.ts:1049`;
- `fractioninput.test.ts:198`.

Coverage is uneven: 44 test files exercise `bindValueTo` for mathInput, and **none** for
subsetOfRealsInput.

A failed write is silent. No diagnostic tells the author that a binding only works one way (D15).

**An edit applies or snaps back, never half** (D85 item 6, decided December 2026). A list's
count can change from an edit when its entries are its own (D85). **An object's dimension is not
changed from the inverse direction:** typing `(4,5,6)` into an input bound to a 2D point, vector
or other graphical object snaps back. A list's count is how much it holds; a point's dimension is
the space it lives in, and a 2D point turned 3D by a reader would leave its graph. The forward
direction still changes it (`<point coords="$m"/>` follows `m`). **Fixed by #2770** (closing #2734):
the point, vector and the point's source kept the first two coordinates (`(4,5)`) instead of
snapping back. A list of its own pieces may change its entries' dimensions by a whole write (D85
item 6, done by #2791); its leftovers are #2809, done by #2820.

### INT-2: a change travels back to what the author or reader set; derived values are never stored (Tier 1 for the effect, Tier 2 for where it is stored)
- `<math>2$n+1</math>` typed to 11 stores `n=5` (**[probe]**). The only saved keys are the
  input and `n`.
- Through a chain of inputs, the change lands on the first input's stored value.

Evidence:
- `T/utils/statePersistenceKeying.test.ts:80` (a drag is saved on the point's `x` and `y`, not on
  the point);
- `T/utils/statePersistenceContents.test.ts:61-129`.

### INT-3: a formula runs backward coordinate by coordinate, when each coordinate depends on one changeable value through `+ − × ÷` by constants (Tier 1 for the common cases, Tier 2 for the edges)
Values that are `fixed` count as constants. In a tuple, only
the coordinates that can be inverted are written.

| Written | Action | Result (**[probe]**) |
|---|---|---|
| `<math>2$n+1</math>` (n=3) | type 11 | n=5; the math shows `2·5+1` |
| `<math>$n^2</math>` | type 16 | snaps back |
| `<math>$a+$b</math>` | type 10 | snaps back: two free values |
| `<math>($a^2,$b)</math>` | type (5,6) | b=6; a is unchanged |
| `<number>$n+1</number>` | type 10 | n=9 |
| `<point>($a+$b,$c)</point>` | drag to (7,8) | c=8; x stays |
| `<vector head="(2$a,$b)"/>` | head to (6,7) | a=3, b=7 |

Code: `W/utils/valueFunctions/math.js:374-457`, `:668-880`.

Evidence:
- `T/tagSpecific/point.test.ts:420`, `:434`, `:448`;
- `mathinput.test.ts:11440`, `:11609`;
- `math.test.ts:3965-4070`, `:12828`;
- `number.test.ts:2315`.

These are point- and math-centric. Vector, line, circle and polygon formulas are barely tested.

Tier 3: that the unsimplified form `2·5+1` is kept after an inverse.

### INT-4: dragging a whole object moves it rigidly, or not at all (Tier 1)
Dragging a whole circle, line or polygon never deforms it. If part of it cannot move, the whole
object stays put (**[probe]**: `<line through="$A $B"/>` with B fixed does not move).

**Amended (decided December 2026, #2781 item 5): when its points' writes disagree, the object
moves and deforms.** A whole object whose points read one value in different ways
(`<lineSegment endpoints="($x, 1) (2$x, 3)"/>`, `<vector tail="($x, 1)" head="(2$x, 3)"/>`) is
moved rigidly when it can be; when the writes of one drag disagree, it takes what they give and
deforms, rather than staying put. An author sees it move and can decide whether that is wanted,
and some uses want an object to deform to match its constraints. An author who wants rigidity
writes `rigid` (on `<polyline>`, `<polygon>` and the tags built on them), and then a drag that
can't be rigid leaves the object as it was. The fixed-part case above is unchanged. **Done by
#2795**, with the maintainer's rule for shapes that keep their shape: a drag of a `<polyline>`,
`<polygon>` or `<triangle>` that is `rigid` or has `preserveSimilarity` ends only in a move its
attributes allow (a translation with `allowTranslation`, a turn about the chosen center with
`allowRotation`, a uniform scale with `allowDilation` down to `minShrink`, never a flip: only the
reflect action flips); when constraints would end it otherwise, it snaps to the nearest allowed
move every constrained vertex accepts, else the drag is refused and what its vertices read stays as
written. Such a drag is tentative, so its `triggerWhen` actions wait until it is kept, and a
refused drag sets none off. **A shape's attributes govern its own drags** (decided December
2026): dragging a point `P` that a `rigid` polygon's vertices reference moves `P`, and so the
polygon deforms. That changes what defines the polygon, which is then a new rigid polygon, as
editing its `vertices` would make one. Leftovers #2800 (the first write across a drag's separate
instructions, a `rigid` `<rectangle>`), **done by #2829**: the first write wins across a ray's,
vector's and circle's points; a `<rectangle>` that is `rigid` or has `preserveSimilarity` stays
upright, so a vertex drag translates it (`rigid`) or scales it about its center, and a drag ending
otherwise is refused; a shape of one vertex is moved by its vertex; a disagreement through a math
that reads a point is seen. Leftovers #2832 (writes that disagree within one point).

**A drag never leaves a value that isn't a number** (decided December 2026, #2809 item 7): when a
point a whole object holds fixed isn't numerical (`<point fixed>(x,0)</point>` as a segment's
endpoint, a blank entry), the move is refused and the object stays as it was, rather than its
other points moving to `NaN`. The renderer doesn't draw such an object, so a reader can't drag it
today, but the core's actions don't rely on the renderer's checks: a point can turn
non-numerical partway through a drag, and a test, another renderer or a future `<callAction>` can
call the action directly. A `NaN` saved can't be dragged back. The general rule: where a check in
the core is cheap, the core keeps its own state valid instead of trusting its callers. **Done by #2820**, for a
whole line, segment, ray, vector, polygon, polyline, rectangle and circle.

The cells core generalizes this (ADR 0006).

### INT-5: operators that snap a value invert by projecting (Tier 2; not uniform today)
`<round>`, `<floor>`, `<ceil>`, `<clampNumber>`, `<abs>`, `<min>` and `<max>` can be bound to an
input. Today they behave differently (**[probe]**, D15):

| Operator or input | What the source receives |
|---|---|
| `<abs>` | a projected value, losing the sign: −9 typed to 7 gives n = 7 |
| `<round>`, `<floor>`, `<ceil>` | the raw value: n = 3.7 under a round that shows 4 |
| a slider dragged directly | a projected value |
| another input writing into a value a slider is bound to | the raw value |

ADR 0003 says "project, then pass the projected value down" reproduces the current core. That
is true only for a slider dragged directly.

### INT-6: what blocks a change (Tier 1)
Each of these refuses a different set of changes, while the component's value still follows its
children and attributes:

| Attribute | Refuses | Tier |
|---|---|---|
| `fixed` | every change pushed into the component | 1 |
| `draggable="false"` | only the reader's direct drag | 1 |

See [inherited-attributes.md](inherited-attributes.md), CTX-1 to CTX-3.

**Decided** (December 2026, #2693): `fixed` refuses changes to a component's values, not to
which children a container holds, so `addChildren`/`deleteChildren` (only ever the author's own
`<callAction>`) work on a fixed `<graph>` or section, and on one inside a fixed container; the
added children inherit `fixed`, so the reader still can't change them. Today the internal
`<_dynamicChildren>` inherits `fixed` and the action does nothing, silently, against ACT-2a's
"never silent".

**Children added get the checks written ones get** (decided December 2026, #2701 item 2;
DIAG-1): a child the target doesn't take (a `<p>` in a `<tabular>`) is `w0107`, as if written
there, reported at the `<callAction>`'s child. Where the target is known at load, the check is
made at load (DIAG-7: an error only at load); otherwise when the action runs, as a warning.

---

## 2. Saved state and reload

### SAVE-1: a reload restores exactly what the reader saw (Tier 2; to authors, "your work is still there")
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
  builds (old hashes needn't be kept, SAVE-3). An input keeps an edit not yet entered only while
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
  different contents (SAVE-3, #2485).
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
iteration, the index is judged past the end for good, though `k` can grow (COMP-7).

The guarantee covers what the reader sees and the values that were stored. It does not cover
the core's internal identity for components: a component can come back with a different index
(SAVE-5, #2349).

### SAVE-2: a shadow's state is its source's, and is saved once; only the reader's work is saved (Tier 2)
- `<mathInput extend="$mi"/>` is the same input shown twice. Whichever half the reader types
  into, one entry is saved.
- Exceptions: state a shadow keeps for itself, such as a copied hint's `open` or a shuffled
  choice's `submitted`.

Evidence:
- `T/utils/statePersistenceShadows.test.ts:96-395` (#1974);
- `statePersistenceContents.test.ts:62`, `:79`, `:180` (#1940, the SCORM size budget).

### SAVE-3: saved state is keyed by a document-derived id, not by build order (Tier 2)
Keys look like `/~P@x` (a name path plus an attribute), `<composite>|n` and `|case<i>|`.

**State saved before 0.8 is not carried over** (decided, November 2026). 0.8 can't reload state
saved by 0.7, and 0.8 isn't released, so no saved state needs to survive the changes made on the
way to it. A change that renames keys, renumbers `stateId`s or changes what is saved needs no
migration, version marker or tolerance for older saves. What must hold is SAVE-1 within 0.8: a
reload restores what the reader saw, with the ids 0.8 assigns. (The 0.7 line is separate: a fix
backported to 0.7 still meets 0.7's saved state.)

Evidence: `T/utils/statePersistenceKeying.test.ts:51-359`, including `:190` "survives an edit
elsewhere in the document".

But the viewer restores only when the document's `cid` matches (`DocViewer.tsx:1204`, #830), so in
production *every* edit throws saved state away. "Survives an edit" is true only in the core.
ADR 0017 proposes carrying state across edits that are safe for every student (D18).

### SAVE-4: hidden or withheld content keeps the reader's work (Tier 1 since #2318)
This covers a repeat that shrinks and grows, a case switched away and back, and a group with
`rendered="false"`.

**From outside, withheld content acts as missing (decided, D40; #2152).** A value reference to
it is missing (`＿`, VAL-5); an action that targets it does nothing, with an info; reading it
does not make it evaluate. It keeps its state, and comes back with it. This reconciles #2149's
"behaves as though deleted" with this rule (D18). **Done by #2549** (closing #2152): an
`<updateValue>` or `<callAction>` whose target is withheld does nothing, however it is fired,
with info **`doenet-i0060`** naming the target, and actions chained to it don't run; a reference
reads which property it names but not its value (`withheldValuesNotRead`); a withheld answer's
`justSubmitted` doesn't change until it is shown. An action inside withheld content doesn't fire
(#2529, ACT-1).

`i0060` is rightly an info (#2597, checked for #2554): content that is shown and then withheld
needs a condition or a count that can change. An action on a case behind a literal `condition`,
which is never made, has no target and gets `w0043` as a warning, decided by the DoenetML.

**An action's target names one component** (#2597): `target` written as one reference to a
`<group>` of several components, a `<repeat>` or a `<repeatForSequence>` is warning
**`doenet-w0195`** at load, naming the target and what to write instead (`$g.a`, `$r[1].x`).
**Done by #2611** (COLL-2, COLL-3): a target that is a wrapper of one component (`$g` of a group
holding one input, `$r[1]` of an iteration holding one `<number>`, a pick, a shown case) reaches
it, at any depth, for `<updateValue>` and `<animateFromSequence>`. It also made `target="$r.mi"`
reach every iteration's `mi`; **D59 reverts that** (done by #2636): `target="$r.mi"` names
nothing, with `w0200` at load, and the target is written `$r[1].mi`. A wrapper of several is still only a
container (`w0044` when acted on). `w0044` is an info when what a composite holds can change
(DIAG-2), a warning otherwise.

### SAVE-5: a component's index is allocation order, and is not guaranteed to stay the same (not a guarantee)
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

The reader sees no difference. Values are restored by `stateId` (SAVE-3), so SAVE-1 holds.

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

---

## 3. Actions

### ACT-1: an action acts when clicked or triggered, unless it is disabled (Tier 1)
`<updateValue>`, `<callAction>` and `<triggerSet>` act when clicked, or when triggered in one of
these ways:
- `triggerWhen`, which fires on a false→true *change* only, never at load;
- `triggerWith="$other"`, which follows another action;
- `triggerWhenObjectsClicked` or `triggerWhenObjectsFocused`.

`disabled`, including an inherited one, stops all of these and stops anything chained to them
(#2315).

**An action withheld from what is shown does not act** (#2529, closing #2120): one in a case not
shown, or in a repeat iteration that was removed, doesn't fire through `triggerWith`,
`triggerWhenObjectsClicked` or `triggerWhenObjectsFocused`, and a reference to it is not a click
target. It fires again once shown. This is SAVE-4's "withheld content acts as missing" (D40).

Evidence:
- `T/tagSpecific/updatevalue.test.ts:1223-3817`;
- `callAction.test.ts:839-2694`;
- `triggerset.test.ts:380-1912`.

### ACT-2: `newValue` is evaluated when the action runs, and changes its target through the target's inverse (Tier 1)
The same rules as INT-3 apply. `<updateValue target="$m" newValue="25"/>`, where `m` is `$n^2`,
silently does nothing. A counter `newValue="$n+1"` clicked twice and then reloaded shows 3
(**[probe]**).

Evidence: `T/tagSpecific/updatevalue.test.ts:272-400`, `:3404`, `:3455`, `:3512`.

### ACT-2a: `newValue` is read as the target's type (Tier 1; D54)
An `<updateValue>` sets its target to `newValue`, read as the target's type. The type is decided at
load, as for any reference (TYPE): a bare `$b` is b's tag, an input is what it holds, and a
property has its type. Authors don't write `type`.

```xml
<boolean name="b">false</boolean>
<updateValue target="$b" newValue="true"/>       <!-- b becomes true -->
<textInput name="ti" prefill="hi"/>
<updateValue target="$ti" newValue="bye now"/>   <!-- ti becomes "bye now" -->
```

- A `newValue` of a related type converts as REF-5 allows (a math into a text target writes its
  text). Booleans and numbers stay apart (D47): `newValue="true"` on a number target is a type
  mix, with a warning.
- Targets of more than one type are an error at load: `newValue` is one value, read one way.
- A written `type` that agrees with the target is allowed but unneeded. One that disagrees is an
  error at load naming the target's type.
- An update that can't be applied is reported, never silent, and never throws.

**Done by #2703** (closing #2607): the target's type is decided at load and written as the
`type` the sugar reads; a disagreeing `type` is **`doenet-e0096`** (ignored), targets of more than
one type **`doenet-e0097`** (nothing changes), and `newValue="true"` on a number or math target is
the boolean–number mix `w0203`, a blank. **Left** (#2706): a target the pass doesn't read (a
`<collect>`, a `<sequence>`, a wrapper made by `extend`/`copy`) still reads `newValue` as a math
or the written `type`; a `<choiceInput>` target is ignored (`w0044`). **Decided** (December 2026,
#2706 item 2): an input stands for what it holds (REF-1a), so `newValue` is read as a text and
selects the choice with that text, as a reader clicking it would; a text matching no choice is a
warning naming the choices, and nothing changes; with `selectMultiple`, `newValue` is a list of
texts (D85). A `fixed` target is still refused silently (#2693).

**A list target** (decided December 2026, D85, #2689): a list is one target, set as a whole, with
`newValue` read as a list of its entry type (`newValue="$l 4"` appends 4). The number of entries
can change when they are the list's own (literal pieces, or none). When entries come from
elsewhere (`<list>$a $b</list>`, `$P.xs`, a mix), the same count writes each entry through its
reference and another count is refused with a warning (also for components written in it, and a
`<sort>` or `<shuffle>` takes no write); a list whose whole content is one list, or an extend of
one, passes the write to that list, whose rule decides (D85 item 7); past `maxNumber` an edit
snaps back (item 8); to append there, write a list of its own
as an entry (`<list name="l">$a $b <list name="l2"/></list>`) and target `$l2`. A bound
`<mathInput list>` writes the same way, snapping back where the action would warn (INT-1).
**Today** a list target is as many targets as it has entries, the D41 reading D59 reverted
(COLL-2): `newValue` is written to each entry, so an empty `<numberList>` gives only `w0043` and
no list can change its count. **A list's own actions** (decided December 2026, #2690; lower priority): `append` and `prepend`
(each taking a list of the entry type), `removeFirst`, `removeLast` and `clear` (taking none),
run with `<callAction>`. Each is defined as the `<updateValue>` write it stands for (`append` of
`$x` is `newValue="$l $x"`, `prepend` is `"$x $l"`, `clear` is `""`, the removals what a slice
would give), so all follow D85, `w0223` included: on entries from elsewhere they are refused,
naming the nested list to add to. They exist for convenience (an author's intent read directly,
and no `$l$x` spacing pitfall, D40) and to make one set of list actions. An entry read in the same
`<triggerSet>` before a removal gives the one removed (ACT-3).

**`<callAction>` passes a value with one attribute, `value`** (decided December 2026, #2690),
read as the type the action declares (as ACT-2a reads `newValue`), decided at load from the
target's tag and `actionName`: `<callAction target="$g" actionName="deleteChildren" value="2"/>`.
A value given to an action that takes none, or missing where one is needed, is an error at load;
an unrelated type is REF-5's error. `number` and `numbers`, the ad hoc attributes used only by
`deleteChildren`, are retired; the converter (#2457) rewrites them.

### ACT-3: actions run one after another, and each sees the result of the previous one (Tier 2)
- A `<triggerSet>` doing `$n+10`, then `$n+100`, from n=3 gives 113.
- A chain in which `a` doubles n, then `b` and `c` (both `triggerWith="$a"`) do `n+1` and `10n`,
  gives 1 → 2 → 3 → 30 (**[probe]**).

The order of chained actions is the order in which they were registered, which is effectively
document order. No test pins the order of chained actions that hit the same target.

`T/baseComponent/blockerOrder.test.ts` is **not** this guarantee. It tests an internal
scheduling structure.

**Decided** (December 2026, #2692): what is chained to an action (`triggerWith`,
`triggerWhenObjectsClicked`) is read when the action starts, so the chained actions run after it
even when the action removed its own trigger, whether its case is deleted or withheld. **Today** they are dropped when the trigger was in
one of several cases (deleted), but run when it was in a single case (withheld): the same
DoenetML acts differently, with no message.

### ACT-4: a bare `$uv` is the same button; an `extend` or `copy` is a new button that carries no triggers (Tier 2)
Here `uv` is an action, such as `<updateValue name="uv">`.

Evidence:
- `T/tagSpecific/updatevalue.test.ts:1127` "chained updates, copies don't copy triggers", `:1693`;
- `callAction.test.ts:1243`;
- one click on overlapping objects runs the action once (`updatevalue.test.ts:1464`, `:1550`,
  #2311).

---

## 4. Answers

### ANS-1: credit records the last submission; it is not a live grade (Tier 1 in effect)
If what is correct changes after a submission, the recorded credit does not change. Only "just
submitted" turns false (**[probe]**: the credit stays 1 after the award's value changes, after a
reload, and after a reload into an edited award).

Gradebooks depend on this. ADR 0017 in the cells core instead says "credit derived … the answer
regrades". That needs a decision (D16).

Applied to `<answer type="videoWatched">` (#2539, decided): credit saved before a change to how
watching is counted (#2532) isn't re-graded on reload. The answer submits itself each time a
watched segment is recorded, so its credit catches up the next time the student watches. Since
#2575, segments are kept through late polls and fast playback. **Known violation** (#2581): an
HTML5 `<video source>` records no viewing, so its `videoWatched` answer can never give credit.

Evidence: `T/tagSpecific/answer.test.ts:5214`, `:4565`, `:4634`, `:7663`, `:7875`, `:4957`,
`:4988`.

### ANS-2: an answer's responses are its inputs; with no inputs, the references inside its awards (Tier 1 for inputs, Tier 2 for the reference rule)
Rules:
- With no input, every *reference* in an award is a potential response (#826).
- `<considerAsResponses>` and `referencesAreResponses` select references explicitly.
- `forAnswer` on an input outside the answer makes it a response (#836).
- A missing entry is an empty response that equals nothing (VAL-5).
- `referencesAreResponses` holds on an award made by `copy`, and on one reached through an
  `extend` of what holds it, from load and after an update (#2529, closing #2151). An award
  can't itself be extended (D42, done by #2571). A path through a `<group>` (`$g.gp.x`, a `<point name="gp">` in a
  `<group name="g">`) and the
  math of a `<select>` are marked too; #2575 pinned it with a test (closing #2538).

Evidence: `answer.test.ts:3583-3947`, `:8892-9232`; the responses section of
`T/copying/value_references.test.ts`.

### ANS-4: an answer's type comes from its input (Tier 1; D55)
An award's content is compared with the input written inside the answer, so that input's type is
the answer's type. Plain text in every award of the answer is read as that type. With no input
inside, the awards' typed content decides it, references included, and so decides the input the
answer adds. Authors write `type` only when nothing else decides it.

```xml
<answer><textInput/>hello there</answer>               <!-- a text: "hello there" earns credit -->
<answer><booleanInput/>true</answer>                   <!-- a boolean -->
<answer><award><text>hello</text></award><award credit="0.5">hi</award></answer>
                                                       <!-- a text input; "hi" is a text too -->
<text name="t">hello</text> <answer>$t</answer>        <!-- a text input, since $t is a text -->
<answer type="text">hello there</answer>               <!-- nothing else decides: type is needed -->
```

- A written `type` that disagrees with the input is an error at load.
- Award content of another type than the input (`<textInput/>` with `<math>2</math>`) can never
  earn credit: a type-mix warning at load.
- With more than one input, an award with content and no `<when>` is compared with nothing: a
  warning at load suggesting a `<when>`.
- A `forAnswer` input is reached only through a `<when>`. An answer with one, whose award has
  content and no `<when>`, adds an input of its own: a warning at load suggesting moving the input
  inside, or a `<when>`.
- `<considerAsResponses>` and `referencesAreResponses` decide what is recorded and what a
  `<when>` reads; they don't decide the type. A `<when>` reads its literal text by detection
  (D45 decision 7).

**Done by #2648** (closing #2608; `W/utils/dast/answerTypesAtLoad.ts`): each example above earns
credit. A `type` that disagrees with the input is **`doenet-e0092`**; award content of another
type is **`doenet-w0205`**; an award with content in an answer with several inputs is
**`doenet-w0206`**, and with a `forAnswer` input **`doenet-w0207`**. A bare reference to a
`<when>` is a boolean value, so `<answer>$w</answer>` adds a `<booleanInput>`.

**Fixed by #2671** (closing #2657; D67 decisions 2–5): an `<award copy>` from outside the answer
reads plain text as the answer's type; no false `w0206`/`w0207` for an indexed reference to a
composite holding a `<when>`; content of another type inside a composite gets `w0205`; `w0205` alone
where it and `w0203` would both fire; a warning names a reference's value (`$ti` gives a `text`);
`w0078` at the attribute; `type` trimmed. An `<award>` inside a composite in an answer (a group,
an option, a case, an iteration) is the answer's award (COMP-1). Left: `w0197` for `type` in
another case (PR 49, #2647).

**An answer's `<label>` labels its one written input** (D66 decision 2; done by #2671): with
several inputs, or an input with a label of its own, it labels none, with **`doenet-w0209`**. Left
(#2580): an input written inside a `<group>` in the answer, or with `copy`, doesn't take it, with no
warning. **Fixed by #2751:** a copied or extended answer's own `<label>` labels its input (it
took the source's). **Left** (#2754): a copy's own hidden `<label>` should leave its input
unlabeled; it falls through to the source's. **Fixed by #2658** (D70): a boolean answer no longer credits "false" for plain text
whose operand the boolean–number rule blanks (`<award>$b = 1</award>`) or that names nothing: the
logic is missing, and a missing value equals nothing. **Under D88** (December 2026) such logic is
`false` again, two-valued; a broken reference is caught at load by D75 (an error), and a blank
response still earns nothing.

### ANS-3: `maxNumAttempts` and `disableAfterCorrect` stop submission (Tier 1)
See CTX-12. Code: `effectiveMaxNumAttempts`, `invertMaxNumAttempts`, and the `maxNumAttempts` and
`numAttemptsLeft` definitions in `W/utils/answer.js`.

**The host can lower the limit** (#2498). A host page sets the flag `maxNumAttempts` without
editing the document:
- an answer allows the smaller of the author's `maxNumAttempts` and the flag. The flag only
  lowers a limit, never raises it;
- inside a `sectionWideCheckWork` container, the flag caps the container's check-work button; a
  container without `sectionWideCheckWork` keeps the author's value;
- **an exception to "the property is the attribute"** (VAL-1, VAL-7): `$ans.maxNumAttempts` is
  the limit that applies, so "You have $ans.maxNumAttempts attempts" stays true under a cap;
- a write to `maxNumAttempts` goes to the attribute, or to the `<number>` it references, or,
  with no attribute, to a stored value rounded to an integer. The capped value is never stored
  (INT-2, VAL-7, VAL-11);
- the flag raises no diagnostic. The warnings that `maxNumAttempts` is ignored (`w0070`, `w0081`)
  fire only for an attribute the author wrote (DIAG-2, DIAG-4).

Since #2496, a `"submitted"` event from an answer, a pretzel or a section-wide check work carries
`numSubmissions`, `maxNumAttempts` and `numAttemptsLeft` in its `result`. Every event's
`timestamp` is ISO 8601 UTC, and the event `version` is `0.2.0`.

---

### ANS-5: a part with nothing to weigh carries no weight (Tier 1; decided December 2026, #2801)
**A scored section with no answers, or with only `weight="0"` answers, behaves exactly as though
it had `weight="0"`.** Its own credit is unchanged (a section with nothing to score is complete,
D66 decision 14, D86 item 3), but it adds nothing to the credit of the container around it: one with
no scored descendants at all is left out of its parent's parts, and is not one of the document's
items; one whose scored descendants weigh nothing is a part of weight 0, so a section-wide check
work whose other parts weigh nothing can still ask it. The rule composes: a container holding only
empty containers is empty itself. `<cascade>` made this common, since it then scored every step:
an activity started at 25.8% credit before any input, from its prose steps. Section-wide check work
agrees with the score (wrapping zero-weight answers in a section makes no difference). **Done by
#2801.** Breaking: a document with one answer beside an empty `<problem>` starts at 0, not 0.5.

**`weight` reports the weight a section carries** (done by #2805): 0 when it doesn't aggregate
or has nothing to weigh, as `fixed` reports the effective value; a `weight` written on a container
that doesn't aggregate does nothing, so it gets a warning (`doenet-w0254`, D76 item 3), an info
when a value decides `aggregateScores` or `sectionWideCheckWork` (DIAG-2), withdrawn when the
container comes to aggregate. An aggregating container with nothing to weigh gets no diagnostic:
its answers may not be shown yet, and a prose step of a cascade is routine. Breaking, rare:
`<answer weight="$prob.weight">` inside `prob` is now a circular reference.

**A cascade reveals its steps without changing how the document is scored** (decided December
2026; done by #2808). A `<cascade>` tracks its steps' progress (`childrenTrackProgress`) instead
of making them aggregate, so a step is scored as the same section would be outside a cascade: it
aggregates only when its author says so (`aggregateScores`, `sectionWideCheckWork`, a
`<problem>`), otherwise its answers count individually and are the document's items. When steps
are revealed, `numCompleted` and the heading bar are unchanged: a step completes when its answers'
weighted progress does, a prose step when it is shown, and a `weight="0"` answer doesn't count
toward completion (ANS-5). A `weight` on a step that doesn't aggregate is ignored with `w0254`.
Breaking: a section holding a cascade whose steps hold different numbers of answers scores
differently; `aggregateScores` on the steps restores one part per step. D86 item 1 is dropped.

**A section's `creditAchieved` reports its credit whether or not it aggregates** (decided December
2026, on review of #2808; #2811, PR 118): the weighted credit of what it holds, as an aggregating
section's is. `weight` says whether it counts as one part of the score around it; `creditAchieved`
says how much of it is done, and agrees with its heading bar. Scoring is unchanged, since a
container that doesn't aggregate is looked through. **Known violation** until #2811: it reads `0`
(`$plain.creditAchieved` with one of two answers correct; a cascade step done).

## 5. Variants

### VAR-1: the same variant index gives the same selections (Tier 1)
Evidence: `T/variants/specifySingleVariant.test.ts:348-1306`; `uniqueVariants.test.ts`.

### VAR-2: adding content that is not random does not change a variant's selections (Tier 1)
Evidence: `specifySingleVariant.test.ts:1421`. Its own TODO notes that this holds only with
`uniqueVariants` on.

### VAR-3: with unique variants (the default), adding any random component re-maps every variant (current behavior; Tier 3 candidate)
The variant index is spread as a mixed-radix number over all random descendants
(`W/utils/variants.ts:15-56`). **[probe]**: appending a five-way `<selectFromSequence>` *after*
two existing selections changes both of them.

Seeding each random component from (variant index, its stable key) would make additions safe, at
the cost of exact unique-variant enumeration (D17). The exact value tables in
`uniqueVariants.test.ts` are Tier 3 under either choice.

---

## 6. Tests of core internals (Tier 3)

These test the current core's machinery, not DoenetML. A new core should not port them. A few
contain a Tier 2 property worth restating as a black-box test, noted in the table.

| Test | What it covers | Worth keeping as a black-box test |
|---|---|---|
| `T/baseComponent/blockerLedger.test.ts` | resolve-blocker bookkeeping | — |
| `T/baseComponent/blockerOrder.test.ts` | topological fitting, cycle report | — |
| `T/baseComponent/arrayFreshness.test.ts` | `numFreshKeys` | — |
| `T/baseComponent/circularCheckMarks.test.ts` | a data structure | — |
| `T/baseComponent/lazyStateVariables.test.ts` | dependency laziness | `:58` (a write to a value nobody has read works), `:77` (saved state restores into content not yet shown) |
| `T/utils/processQueueExclusive.test.ts` | `runExclusive` | "a save never sees a half-applied update" |
| `T/utils/deferredRendererUpdates.test.ts` | renderer update lanes | "nothing is dropped" (`:507`, `:923`) |
| `T/utils/statePersistenceRace.test.ts` | ticketed saves | "the newest save wins; payload and score pair" |
| `T/utils/statePersistenceTimers.test.ts` | save timers (#2497): a submission's save cancels the pending debounce, `terminate` clears timers | "the final save still runs" (SAVE-1) |
| `T/perf/*` | census and counts | — |
| key-shape assertions in `statePersistenceKeying.test.ts:80`, `:241`, `:277`, `:359` and `statePersistenceShadows.test.ts:96`, `:163`, `:191` | the format of saved keys | "same document, same keys" and "restores from the source entry alone" |
| `answer.test.ts:5981` | a lazy getter | — |
| `rawRendererValue` strings asserted after a snap-back in `mathinput.test.ts` | renderer protocol text | "shows the bound value" |

## 7. Coverage gaps

- **Reload after typing or dragging:** not tested for most input types (math, text, boolean,
  choice, matrix, fraction), nor for a dragged circle, line, polygon or vector.
- **Formula inversion:** not tested beyond point and math (vector, line, circle and polygon
  formulas).
- **Refusals and conflicts:**
  - no test that a write cannot reach a fixed source through *any* form of reference (D7);
  - no test of a single request writing one source twice (D15).
- **Ordering:** chained actions that hit the same target.
- **Projection operators:** what the source receives under round, floor, ceil, clamp and wrap.
- **Answers:** credit when what is correct changes after a submission.
- **Variants:** VAR-2 with `uniqueVariants` off; inserting a random component.
