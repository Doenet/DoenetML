# Interaction: inputs, dragging, and changes that travel back

What an input shows and changes, how a drag moves an object, and how a change travels back to
what the author or reader set.

Part of the [DoenetML principles](README.md). `INTERACTION-1.n` are Tier 1, author guarantees;
`INTERACTION-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case in [cases/interaction.json](cases/interaction.json), run on the JavaScript
core and the cells core. A result reads "shows" for what the rendered document shows, and `＿` for
a blank; an input shows its value in brackets, `[x]`, and a graph shows as `[graph]`. "Type `x` in `mi`" is a reader entering `x` in the input
`mi`; "drag `P` to (3, 4)" is a reader dragging `P` and letting go there; "drag `l` to (2, 2) (4,
4)" is a whole line or segment dragged until its two points are there. "A reload" is the document
saved and loaded again from what was saved.

---

### INTERACTION-1.1: an input shows the value it is bound to; editing it asks that value to change

**Rule.** An input written with a reference as its child, `<mathInput>$n</mathInput>`, shows that
value, and what the reader enters asks the value to change. If it can change, it does, and
everything that reads it follows; if it can't, the input snaps back to the value. `bindValueTo="$n"`
binds the same way; the child is the form messages and the converter write, and `bindValueTo` stays
for a `<choiceInput>`, whose children are its choices. An input bound to nothing keeps what the
reader enters, starting from its `prefill`; a bound input's `prefill` isn't used.
- **A binding that can never write is a warning** at the input, when the DoenetML shows at load that
  no entry can ever change the value: a `fixed` value, a formula that doesn't run backward
  (INTERACTION-2.2), a property that never takes a change (`$m.latex`). The message quotes what was
  written and says why, and offers both ways forward: bind to something that can change, or make the
  input `disabled` or `fixed` to only show the value. There is no warning when the input itself is
  `disabled` or `fixed`, written on it or inherited.
- **An edit applies or snaps back, never half.** An entry the value can take only in part (another
  dimension, INTERACTION-1.6; another count, INTERACTION-1.7) snaps back whole, with no diagnostic:
  the reader's entry decided it, not the DoenetML.
- **A value refuses an entry it can't hold.** A `<number>` refuses an entry that isn't a number,
  as an `<integer>` refuses one that isn't an integer: the input snaps back, and nothing changes. A
  blank entry is refused too: a bound input writes a number or nothing. There is no diagnostic: the
  reader's entry decided it.
- A blank coordinate (an array given as a point's coordinates) takes no write: a drag leaves it, and
  what it comes from, as it was.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><mathInput name="mi">$n</mathInput>` | shows `3 [3]`. Type `5` in `mi`: `5 [5]` |
| `<number name="n">3</number><mathInput name="mi" bindValueTo="$n"/>` | the same |
| `<text name="t">hello</text><textInput name="ti">$t</textInput>` | shows `hello [hello]`. Type `bye` in `ti`: `bye [bye]` |
| `<boolean name="b">false</boolean><booleanInput name="bi">$b</booleanInput>` | shows `false [false]`. Check `bi`: `true [true]` |
| `<number name="n">3</number><number name="k">4</number><mathInput name="mi" bindValueTo="$k">$n</mathInput>` | shows `3 4 [3]`. Type `5` in `mi`: `5 4 [5]` |
| `<number name="n">3</number><mathInput name="mi" prefill="7">$n</mathInput>` | shows `3 [3]` |
| `<number name="n">3</number><mathInput name="mi">$n</mathInput>` | type `x` in `mi`: `3 [3]`. Clear `mi` and enter the blank: `3 [3]` |
| `<mathInput name="mi" prefill="2"/><p>$mi</p>` | shows `[2] 2`. Type `5` in `mi`: `[5] 5`. A reload: the same |
| `<math name="m" fixed>1</math><mathInput name="mi">$m</mathInput>` | shows `1 [1]`, a warning at the `<mathInput>` quoting `$m`. Type `5` in `mi`: `1 [1]` |
| `<math name="m" fixed>1</math><mathInput name="mi" disabled>$m</mathInput>` | shows `1 [1]`, no diagnostic |
| `<math name="m" fixed>1</math><section fixed><mathInput name="mi">$m</mathInput></section>` | shows `1 [1]`, no diagnostic |

**Exceptions.** What a formula can be run backward through: INTERACTION-1.3, INTERACTION-2.2. What
blocks a change: INTERACTION-1.5. A change to an attribute: ATTRIBUTES-2.2, ATTRIBUTES-2.3. A bare
reference to an input is its value, not a second input: REFERENCES-1.3. An `<updateValue>` aimed at
a value that can't change: ACTIONS-1.2. An edit the reader typed and didn't enter: SAVING-2.4.

**Why.** An author who bound an input meant it to change something, so a binding that can't is
likely a mistake; one that only shows a value says so with `disabled`.

**Related.** INTERACTION-1.2, INTERACTION-1.6, INTERACTION-1.7, ATTRIBUTES-2.3, ACTIONS-1.2,
REFERENCES-1.3, SAVING-2.4, DIAGNOSTICS-2.3.

**Status.** Known violations: #3178 (the warning at a binding that can never write isn't given),
#3202 (a `<number>` takes an entry that isn't a number, or a blank, as `NaN`).

### INTERACTION-1.7: an input bound to a list sets the list as a whole

**Rule.** `<mathInput list>` bound to a list writes what the reader enters to it as a whole, as
`<updateValue target="$l">` would with that value (ACTIONS-1.4): a list of its own entries takes
any number of them; a list whose entries come from elsewhere takes the same number, writing each
through to where it comes from; a list whose whole content is one list passes the entry to it. An
entry the list can't take (another count where it is fixed, more than `maxNumber`, a `<sequence>`,
`<collect>`, `<sort>`, `<shuffle>` or `fixed` list) snaps back whole, with no diagnostic. Bound to
one math, the input sees a list of one entry: one entry is written to it, and more snap back.

**Examples.**
| Written | Result |
|---|---|
| `<list name="l" type="math">1 2</list><mathInput name="mi" list>$l</mathInput>` | shows `1, 2 [1, 2]`. Type `1,2,3` in `mi`: `1, 2, 3 [1, 2, 3]`. A reload: the same |
| `<number name="a">1</number><number name="b">2</number><list name="l">$a $b</list><mathInput name="mi" list>$l</mathInput>` | type `5,6` in `mi`: `5 6 5, 6 [5, 6]`. Type `7,8,9`: `5 6 5, 6 [5, 6]` |
| `<list name="l" type="math" maxNumber="3">1 2</list><mathInput name="mi" list>$l</mathInput>` | type `1,2,3,4` in `mi`: `1, 2 [1, 2]` |
| `<math name="m">x</math><mathInput name="mi" list>$m</mathInput>` | type `y` in `mi`: `y [y]`. Type `y,z`: `y [y]` |

**Exceptions.** What an action does with a list: ACTIONS-1.4. An entry's dimension:
INTERACTION-1.6.

**Related.** INTERACTION-1.1, ACTIONS-1.4, LISTS-2.5.

**Status.** Holds.

### INTERACTION-1.6: a change never changes an object's dimension

**Rule.** A point, vector or other graphical object keeps its dimension against every change from
the inverse direction: an edit, a drag or an `<updateValue>` that would give it another number of
coordinates is refused whole (typing `(4,5,6)` into an input bound to a 2D point snaps back). The
forward direction still changes it: `<point coords="$m"/>` follows `m`. A coordinate written on the
object itself is its own: in `<point z="7">$Q</point>` of a 1D `Q`, a drag writes `Q` only its own
coordinate.
- An `<updateValue>` that would change a dimension reports it when clicked: a warning when both the
  object's dimension and the new value's are decided by the DoenetML (written coordinates, a
  referenced point, a written `x`, `y` or `z`, a literal `newValue`), an info when either depends on
  a value that can change, a value a reader can write only through a point included. In a refused
  write of a whole list, a warning if any offending entry's refusal is decided by the DoenetML, the
  message naming that entry.
- A list of its own pieces, set as a whole, may change its entries' dimensions: its entries are
  values written in it, replaced as a whole (ACTIONS-1.4), not objects edited in place. An edit to
  one entry keeps its dimension, and a list whose entries come from elsewhere writes each through
  its source, which keeps its own.

**Examples.**
| Written | Result |
|---|---|
| `<point name="P">(1,2)</point><mathInput name="mi">$P</mathInput>` | type `(4,5,6)` in `mi`: `(1,2) [(1,2)]`. Type `(4,5)`: `(4,5) [(4,5)]` |
| `<point name="P">(1,2)</point><updateValue name="uv" target="$P" newValue="(4,5,6)"/>` | click `uv`: `(1,2)`, a warning at the `<updateValue>` |
| `<list name="pl" type="point">(1,2) (3,4)</list><updateValue name="uv" target="$pl" newValue="(1,2,3) (4,5,6)"/>` | click `uv`: `(1,2,3), (4,5,6)` |

**Why.** A list's count is how much it holds; an object's dimension is the space it lives in. A 2D
point turned 3D by a reader would leave its graph.

**Related.** INTERACTION-1.1, INTERACTION-1.7, ACTIONS-1.4, DIAGNOSTICS-2.2.

**Status.** Holds.

### INTERACTION-1.2: a change travels back to what the author or reader set

**Rule.** A change to a value computed from others is passed back, through each formula and
reference, to the values the author wrote or the reader entered, and stored there; everything
computed from them follows. Through a chain of inputs, it lands on the first input.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><number name="m">2$n+1</number><mathInput name="mi">$m</mathInput>` | shows `3 7 [7]`. Type `11` in `mi`: `5 11 [11]` |
| `<mathInput name="a"/><mathInput name="b">$a</mathInput><mathInput name="c">$b</mathInput><p>$a</p>` | type `x` in `c`: `[x] [x] [x] x`. A reload: the same |

**Exceptions.** A formula that doesn't run backward: INTERACTION-2.2. A change to an attribute:
ATTRIBUTES-2.2.

**Related.** INTERACTION-1.1, INTERACTION-1.3, INTERACTION-2.1, ATTRIBUTES-2.2.

**Status.** Holds.

### INTERACTION-2.1: derived values are never stored

**Rule.** Only the values the author wrote or the reader entered are stored and saved. A value
computed from them is computed again, after a change and after a reload, so it always follows them.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="ni" prefill="3"/><number name="m">2$ni+1</number><mathInput name="mi">$m</mathInput>` | type `11` in `mi`: `[5] 11 [11]`. A reload: the same. Type `1` in `ni`: `[1] 3 [3]` |

**Related.** INTERACTION-1.2, SAVING-2.1, SAVING-2.2.

**Status.** Holds.

### INTERACTION-1.3: a formula runs backward in the common cases

**Rule.** A change runs backward through a formula with one changeable value combined with constants
by `+ − × ÷`: the value is set so the formula gives what was asked. Values that are `fixed` count as
constants. In a tuple (a point's coordinates, a vector's head), each coordinate runs backward on its
own: those that can are written, and the others keep what they computed.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><number name="m">$n+1</number><mathInput name="mi">$m</mathInput>` | type `10` in `mi`: `9 10 [10]` |
| `<number name="k" fixed>2</number><number name="n">3</number><number name="m">$k $n</number><mathInput name="mi">$m</mathInput>` | shows `2 3 6 [6]`. Type `10` in `mi`: `2 5 10 [10]` |
| `<number name="a">2</number><number name="b">3</number><math name="m">($a^2,$b)</math><mathInput name="mi">$m</mathInput>` | type `(5,6)` in `mi`: `2 6 (2^2,6) [(2^2,6)]` |
| `<number name="a">1</number><number name="b">2</number><number name="c">3</number><graph><point name="P">($a+$b,$c)</point></graph>` | drag `P` to (7, 8): `1 2 8 [graph]` |
| `<number name="a">1</number><number name="b">2</number><graph><vector name="v" head="(2$a,$b)"/></graph>` | drag `v`'s head to (6, 7): `3 7 [graph]` |

**Exceptions.** What doesn't run backward: INTERACTION-2.2. An operator that snaps its value:
INTERACTION-2.3.

**Related.** INTERACTION-1.2, INTERACTION-2.2, INTERACTION-2.3.

**Status.** Holds.

### INTERACTION-2.2: what doesn't run backward snaps back

**Rule.** A formula that isn't one changeable value through `+ − × ÷` by constants (`$n^2`,
`$a+$b`) takes no change: the input snaps back, or the drag leaves the coordinate as it was. A
binding to one of these is a warning (INTERACTION-1.1).
- **A `<boolean>` runs backward when, with its constants filled in, it reduces to `$b` or `not $b`**
  for one changeable value `$b`. That is `not $b`; `xor`, `iff`, `=` and `!=` with a constant; and
  `and`, `or` and `implies` only with a constant that leaves `$b` or `not $b` (`$b and true`,
  `$b or false`, `true implies $b`, `$b implies false`). The same holds for the tags (`<not>`,
  `<xor>`, …). Two changeable values (`$a xor $b`), or a comparison of numbers (`$x > 3`), never run
  backward.
- **A `<text>` runs backward only when it is one value as written:** `<text>Hello $t</text>` takes
  no change.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><number name="m">$n^2</number><mathInput name="mi">$m</mathInput>` | shows `3 9 [9]`, a warning at the `<mathInput>` quoting `$m`. Type `16` in `mi`: `3 9 [9]` |
| `<number name="a">1</number><number name="b">2</number><number name="m">$a+$b</number><mathInput name="mi">$m</mathInput>` | shows `1 2 3 [3]`, a warning at the `<mathInput>`. Type `10` in `mi`: `1 2 3 [3]` |
| `<text name="t">world</text><text name="h">Hello $t</text><textInput name="ti">$h</textInput>` | a warning at the `<textInput>`. Type `Hi` in `ti`: `world Hello world [Hello world]` |
| `<boolean name="b">false</boolean><boolean name="nb">not $b</boolean><booleanInput name="bi">$nb</booleanInput>` | shows `false true [true]`, no diagnostic. Uncheck `bi`: `true false [false]` |
| `<boolean name="b">false</boolean><boolean name="x">$b xor true</boolean><booleanInput name="bi">$x</booleanInput>` | shows `false true [true]`, no diagnostic. Uncheck `bi`: `true false [false]` |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><boolean name="x">$a xor $b</boolean><booleanInput name="bi">$x</booleanInput>` | shows `false false false [false]`, a warning at the `<booleanInput>` quoting `$x`. Check `bi`: `false false false [false]` |

**Exceptions.** A tuple writes the coordinates that run backward: INTERACTION-1.3.

**Why.** A change that could land in more than one way (`$a+$b`, `$a xor $b`), or in none, would
guess; snapping back shows the reader the value didn't change. A boolean that reduces to `$b` or
`not $b` is one value through a step that can be undone exactly, as `$n+1` is.

**Related.** INTERACTION-1.1, INTERACTION-1.3, ATTRIBUTES-2.3.

**Status.** Known violations: #3178 (no warning at the binding), #3208 (a boolean that reduces to
`$b` or `not $b` doesn't run backward).

### INTERACTION-2.4: when one change writes one value twice, the first write wins

**Rule.** When one drag or one entry writes the same value through two paths (a point `($a,$a)`, a
square whose width and height are one value), the first write wins: for a point, its first
coordinate's. The value takes it, during a drag and on release alike, and every place that reads it
follows.

**Examples.**
| Written | Result |
|---|---|
| `<number name="a">1</number><graph><point name="P">($a,$a)</point></graph>` | drag `P` to (3, 5): `3 [graph]` |
| `<number name="a">1</number><math name="m">($a,$a)</math><mathInput name="mi">$m</mathInput>` | type `(3,5)` in `mi`: `3 (3,3) [(3,3)]` |

**Exceptions.** A whole object whose points' writes disagree: INTERACTION-1.4.

**Related.** INTERACTION-1.3, INTERACTION-1.4.

**Status.** Holds.

### INTERACTION-1.4: dragging a whole object moves it rigidly, or not at all

**Rule.** Dragging a whole circle, line, segment or polygon moves it without deforming it, when it
can. If a point of it can't move (it is `fixed`, or isn't a number), the whole object stays where
it was.
- **When its points' writes disagree, it moves and deforms.** An object whose points read one value
  in different ways (`<lineSegment endpoints="($x, 1) (2$x, 3)"/>`) takes what the writes give
  (INTERACTION-2.4), rather than staying put.
- **`rigid` keeps its shape.** A `<polyline>`, `<polygon>` or tag built on them that is `rigid` or
  has `preserveSimilarity` ends a drag only in a move its attributes allow: a translation with
  `allowTranslation`, a turn about the chosen center with `allowRotation`, a uniform scale with
  `allowDilation` down to `minShrink`, never a flip (only the reflect action flips). A `<rectangle>`
  stays upright. When constraints would end the drag otherwise, it snaps to the nearest allowed
  move every constrained vertex accepts, else the drag is refused and its vertices stay as written.
  Such a drag is tentative: its `triggerWhen` actions wait until it is kept, and a refused drag
  sets none off.
- **A shape's attributes govern its own drags.** Dragging a point that a `rigid` polygon's vertices
  reference moves the point, and so the polygon deforms; the polygon is then a new rigid polygon,
  as editing its `vertices` would make one.
- **A drag never leaves a value that isn't a number**, whoever calls it: a move that would is
  refused.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="A">(1,2)</point><point name="B">(3,4)</point><line name="l" through="$A $B"/></graph><p>$A $B</p>` | drag `l` to (2, 2) (4, 4): `[graph] (2,2) (4,4)` |
| `<graph><point name="A">(1,2)</point><point name="B" fixed>(3,4)</point><line name="l" through="$A $B"/></graph><p>$A $B</p>` | drag `l` to (2, 2) (4, 4): `[graph] (1,2) (3,4)` |
| `<number name="x">1</number><graph><lineSegment name="s" endpoints="($x,1) (2$x,3)"/></graph>` | drag `s` to (2, 1) (3, 3): `2 [graph]` |
| `<number name="x">1</number><graph><polygon name="pg" rigid vertices="($x,0) (2$x,0) (0,1)"/></graph>` | drag `pg` to (2, 0) (3, 0) (1, 1): `1 [graph]` |
| `<graph><point name="A" fixed>(x,0)</point><point name="B">(1,1)</point><lineSegment name="s" endpoints="$A $B"/></graph><p>$B</p>` | drag `s` to (1, 0) (2, 1): `[graph] (1,1)` |

**Exceptions.** What blocks a drag: INTERACTION-1.5.

**Why.** Some uses want an object to follow its constraints and deform; an author who wants it
whole writes `rigid`. The core keeps its own state valid rather than trusting its callers: a point
can stop being a number partway through a drag, and a test or another renderer can call the action
directly.

**Related.** INTERACTION-2.4, INTERACTION-1.5, INHERITANCE-1.3.

**Status.** Known violations: #2832 (writes that disagree within one point).

### INTERACTION-2.3: a value that snaps runs backward by writing the value it shows

**Rule.** An operator that snaps its value (`<round>`, `<floor>`, `<ceil>`, `<clampNumber>`, `<abs>`,
a slider's `step`) runs backward by writing to its source the value it shows: what was entered,
snapped. A slider does this whether it is dragged or its value is written by another input bound to
the same value. An author who wants the raw entry reads it from the input.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><round name="r">$n</round><mathInput name="mi">$r</mathInput>` | type `3.7` in `mi`: `4 [4]` |
| `<number name="n">1</number><floor name="f">$n</floor><mathInput name="mi">$f</mathInput>` | type `3.7` in `mi`: `3 [3]` |
| `<number name="n">1</number><ceil name="c">$n</ceil><mathInput name="mi">$c</mathInput>` | type `3.2` in `mi`: `4 [4]` |
| `<number name="n">3</number><clampNumber name="c" lowerValue="0" upperValue="5">$n</clampNumber><mathInput name="mi">$c</mathInput>` | type `8` in `mi`: `5 [5]` |
| `<number name="n">-9</number><abs name="a">$n</abs><mathInput name="mi">$a</mathInput>` | shows `-9 [9]`. Type `7` in `mi`: `7 [7]`, the sign not kept |
| `<number name="n">3</number><slider name="s" from="0" to="10" step="1" bindValueTo="$n"/><mathInput name="mi">$n</mathInput>` | type `3.7` in `mi`: `4 [4]` |

**Why.** Applied twice, each of these operators gives what it gave once, so the value it shows is
a source value that gives exactly what is shown: nothing is guessed, unlike `$a+$b`
(INTERACTION-2.2).

**Related.** INTERACTION-1.3, INTERACTION-2.2.

**Status.** Known violations: #3220 (the JavaScript core writes the value typed through `<round>`,
`<floor>` and `<ceil>`, and both cores keep a value another input writes to a slider's value
unsnapped).

### INTERACTION-1.5: what blocks a change

**Rule.** `fixed` refuses every change pushed into a component, by the reader, a binding or an
action, while its value still follows its children and attributes. `draggable="false"` refuses only
the reader's direct drag: a bound input still changes it. `fixed` refuses changes to a component's
values, not to which children a container holds: `addChildren` and `deleteChildren` work on a fixed
`<graph>` or section, and the children added inherit `fixed`. Children added get the checks written
ones get, as if written there: one the target doesn't take is a warning at the `<callAction>`'s
child, at load when the target is known (DIAGNOSTICS-2.1), otherwise when the action runs.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P" fixed>(1,2)</point></graph><p>$P</p>` | drag `P` to (3, 4): `[graph] (1,2)` |
| `<graph><point name="P" draggable="false">(1,2)</point></graph><mathInput name="mi">$P</mathInput>` | drag `P` to (3, 4): `[graph] [(1,2)]`. Type `(5,6)` in `mi`: `[graph] [(5,6)]` |
| `<mathInput name="mi" prefill="1"/><math name="m" fixed>$mi+1</math>` | type `2` in `mi`: `[2] 2+1` |

**Exceptions.** What `fixed`, `fixLocation`, `draggable` and `disabled` inherit, and what they mean
for a reference: INHERITANCE-1.1 to INHERITANCE-1.6. A binding to a fixed value: INTERACTION-1.1.

**Related.** INHERITANCE-1.1, INHERITANCE-1.3, ACTIONS-1.5, DIAGNOSTICS-2.1.

**Status.** Known violations: #2693 (`addChildren` on a fixed container does nothing, silently),
#2701 (children added aren't checked).

---

## Tier 3

**How the JavaScript core runs a change backward.** An interaction is a request to change one
value. The writer (`packages/doenetml-worker-javascript/src/core/EssentialValueWriter.ts`) asks
that value's inverse how to achieve it; the answer passes a desired value on to a dependency or
stores it, so the chain stops at stored state and everything downstream is computed forward again.
`fixed`, and `fixLocation` on a location, refuse a request before it is inverted. An input commits
in two steps, its value from what was entered, then what was entered from its value as it turned
out; the second step is what makes an input snap back. A one-drag transaction across a whole
object's writes is the cells core's (its ADR 0006); the JavaScript core orders each component's
inverses so the first write lands last.

**The form a math keeps after running backward.** `<math>2$n+1</math>` typed to `11` shows `2·5+1`,
unsimplified, in the JavaScript core; the cells core simplifies it.

**Tests of core internals (interaction, saving, actions, answers).** These test the current core's
machinery, not DoenetML; a new core should not port them. A few contain a property worth restating
as a black-box test:

| Test | What it covers | Worth keeping as a black-box test |
|---|---|---|
| `T/baseComponent/blockerLedger.test.ts` | resolve-blocker bookkeeping | — |
| `T/baseComponent/blockerOrder.test.ts` | topological fitting, cycle report | — |
| `T/baseComponent/arrayFreshness.test.ts` | `numFreshKeys` | — |
| `T/baseComponent/circularCheckMarks.test.ts` | a data structure | — |
| `T/baseComponent/lazyStateVariables.test.ts` | dependency laziness | a write to a value nobody has read works; saved state restores into content not yet shown |
| `T/utils/processQueueExclusive.test.ts` | `runExclusive` | "a save never sees a half-applied update" |
| `T/utils/deferredRendererUpdates.test.ts` | renderer update lanes | "nothing is dropped" |
| `T/utils/statePersistenceRace.test.ts` | ticketed saves | "the newest save wins; payload and score pair" |
| `T/utils/statePersistenceTimers.test.ts` | save timers (#2497) | "the final save still runs" (SAVING-2.1) |
| `T/perf/*` | census and counts | — |
| key-shape assertions in `statePersistenceKeying.test.ts` and `statePersistenceShadows.test.ts` | the format of saved keys | "same document, same keys" and "restores from the source entry alone" |
| `rawRendererValue` strings asserted after a snap-back in `mathinput.test.ts` | renderer protocol text | "shows the bound value" |

`T/` is `packages/doenetml-worker-javascript/src/test/`.

## Coverage gaps (interaction, saving, actions, answers, variants)

- **Reload after typing or dragging:** not tested for most input types (math, text, boolean,
  choice, matrix, fraction), nor for a dragged circle, line, polygon or vector.
- **Formulas run backward:** not tested beyond point and math (vector, line, circle and polygon
  formulas).
- **Refusals:** no test that a write cannot reach a fixed source through *any* form of reference.
- **Ordering:** chained actions that hit the same target.
- **Answers:** credit when what is correct changes after a submission.
- **Variants:** CHOICES-1.7 with `uniqueVariants` off; inserting a random component.
