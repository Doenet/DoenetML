# Interaction: inputs, dragging, and changes that travel back

What an input shows and changes, how a drag moves an object, and how a change travels back to
what the author or reader set.

Part of the [DoenetML principles](README.md). `INTERACTION-1.n` are Tier 1, author guarantees;
`INTERACTION-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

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

### INTERACTION-1.1: an input shows the value it is bound to; editing it asks that value to change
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

### INTERACTION-1.2: a change travels back to what the author or reader set
- `<math>2$n+1</math>` typed to 11 stores `n=5` (**[probe]**).
- Through a chain of inputs, the change lands on the first input's stored value.

### INTERACTION-2.1: derived values are never stored
The only saved keys of `<math>2$n+1</math>` typed to 11 are the input and `n`
(**[probe]**).

Evidence:
- `T/utils/statePersistenceKeying.test.ts:80` (a drag is saved on the point's `x` and `y`, not on
  the point);
- `T/utils/statePersistenceContents.test.ts:61-129`.

### INTERACTION-1.3: a formula runs backward in the common cases (one changeable value through `+ − × ÷` by constants)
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

These are point- and math-centric.

Tier 3: that the unsimplified form `2·5+1` is kept after an inverse.

### INTERACTION-2.2: the edges of running a formula backward
Beyond the common cases of INTERACTION-1.3: a formula that is not linear in one changeable
value (`$n^2`, `$a+$b`) snaps back, and a tuple writes only the coordinates that can be
inverted (the table in INTERACTION-1.3). Vector, line, circle and polygon formulas are barely
tested.

### INTERACTION-1.4: dragging a whole object moves it rigidly, or not at all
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

### INTERACTION-2.3: a value that snaps runs backward by snapping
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

### INTERACTION-1.5: what blocks a change
Each of these refuses a different set of changes, while the component's value still follows its
children and attributes:

| Attribute | Refuses | Tier |
|---|---|---|
| `fixed` | every change pushed into the component | 1 |
| `draggable="false"` | only the reader's direct drag | 1 |

See [inheritance.md](inheritance.md), INHERITANCE-1.1 to INHERITANCE-1.3.

**Decided** (December 2026, #2693): `fixed` refuses changes to a component's values, not to
which children a container holds, so `addChildren`/`deleteChildren` (only ever the author's own
`<callAction>`) work on a fixed `<graph>` or section, and on one inside a fixed container; the
added children inherit `fixed`, so the reader still can't change them. Today the internal
`<_dynamicChildren>` inherits `fixed` and the action does nothing, silently, against ACTIONS-1.3's
"never silent".

**Children added get the checks written ones get** (decided December 2026, #2701 item 2;
DIAGNOSTICS-2.1): a child the target doesn't take (a `<p>` in a `<tabular>`) is `w0107`, as if written
there, reported at the `<callAction>`'s child. Where the target is known at load, the check is
made at load (DIAGNOSTICS-1.1: an error only at load); otherwise when the action runs, as a warning.

---

## Tier 3: tests of core internals (interaction, saving, actions, answers)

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
| `T/utils/statePersistenceTimers.test.ts` | save timers (#2497): a submission's save cancels the pending debounce, `terminate` clears timers | "the final save still runs" (SAVING-2.1) |
| `T/perf/*` | census and counts | — |
| key-shape assertions in `statePersistenceKeying.test.ts:80`, `:241`, `:277`, `:359` and `statePersistenceShadows.test.ts:96`, `:163`, `:191` | the format of saved keys | "same document, same keys" and "restores from the source entry alone" |
| `answer.test.ts:5981` | a lazy getter | — |
| `rawRendererValue` strings asserted after a snap-back in `mathinput.test.ts` | renderer protocol text | "shows the bound value" |

## Coverage gaps (interaction, saving, actions, answers, variants)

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
- **Variants:** CHOICES-1.7 with `uniqueVariants` off; inserting a random component.
