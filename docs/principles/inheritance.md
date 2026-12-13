# Inheritance: `fixed`, `fixLocation`, `draggable`, `disabled`, `hide`, style, formatting, labels

How these attributes reach content inside a container, and through references and copies.

Part of the [DoenetML principles](README.md). `INHERITANCE-1.n` are Tier 1, author guarantees;
`INHERITANCE-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

These attributes are declared on every component (`BaseComponent.createAttributesObject`,
`W/components/abstract/BaseComponent.js:545-640`). Each one means something to authors, and each
reaches content inside a container. The survey found that five of them are inherited by four
different rules. Some of the differences are principled; others are not.

## How each attribute is computed today

Each attribute's value combines up to three inputs:
- **the component's own attribute**, as written on it;
- **its container**, the component it sits in;
- **for a linked reference** (`$x`, `extend`), its source.

The columns say how each input is used.

| Attribute | If the component writes it itself | Taken from its container | Taken through a linked reference | Code |
|---|---|---|---|---|
| `hide` | **only adds to the others.** `hide="true"` hides it, but `hide="false"` cannot unhide it inside a hidden container. | yes: hidden if the container is hidden | the source's own `hide` attribute, but not the hiding of the source's container. Exception: a bare `$x` of a hidden list, group, repeat or select is shown (D9) | `BaseComponent.js:753-829` |
| `disabled` | **overrides everything else**, `false` included | yes, unless the component writes its own | the source's own `disabled` attribute, but not the disabling of the source's container | `BaseComponent.js:860-978` |
| `fixed`, `fixLocation` | **overrides everything else** for that component. On a linked reference it reports `false` while writes are still refused at the fixed source (D7) | yes, unless the component writes its own. A `<group>` counts as a container | the source's **effective** value, including what the source's container gives it | `W/utils/contextAttribute.js` |
| `styleNumber` | **overrides everything else** | the nearest enclosing setting wins | the source's own attribute | `W/core/StateVariableDefinitionFactory.ts:1291-1305`, `:1640-1690` |
| display settings (`displayDigits`, …) | **overrides everything else** | **never from a container.** Instead, a component whose whole content is one value takes that value's settings (VALUES-2.1) | yes, also through property references | `W/utils/numberDisplay.js` |
| `draggable` | **the only input**: the attribute is not inherited at all | no | yes | per component, e.g. `Point.js:67-74` |

Some internal routes count as "the container" in the code:
- a component produced by a `<repeat>`, `<select>` or `<group>` treats that tag as its
  container (the code calls it the *source composite*);
- a value converted for its parent, such as a number shown as a math, treats the original as
  its container (the *adapter source*);
- for `fixed` and `fixLocation`, a list entry treats the component it came from as its
  container (the *list-entry source*).

`readOnly` mode forces `disabled` to true everywhere.

---

## What each attribute means

### INHERITANCE-1.1: `fixed`: it follows what defines it, and nothing can push a change into it
A fixed component still changes whenever what defines it changes: its children and its
attributes. `<math fixed>$n+1</math>` follows `n`, including when the reader types into an
input that `n` reads.

What `fixed` refuses is every change pushed into the component from the other direction:
- a change passed back from something that depends on it, such as an input bound to it with
  `bindValueTo`, or a dragged reference to it;
- an `<updateValue>` that targets it;
- the reader dragging it, or typing into it, directly;
- since #2230, a click that would trigger an action on it.

A write that would pass *through* a fixed component to its own sources stops there:
`<math fixed>$a</math>` with an input bound to it does not change `a`
(`T/copying/value_references.test.ts:226`). `fixed` itself always stays writable.

`draggable="false"` refuses only part of what `fixed` refuses: the reader's direct drag (INHERITANCE-1.3).
The word "fixed" suggests a constant value, which is not what it means. See D23.

`modifyIndirectly="false"` used to refuse only changes passed back from things that depend on the
component, while still allowing the reader's direct drag. #2339 removed it in favor of `fixed`. It
is now ignored, with deprecation warning `doenet-w0177`.

Enforcement is central, in `W/core/EssentialValueWriter.ts:800-809` and at `:1195-1210` for
shadow sources.

Evidence:
- `T/baseComponent/baseComponentProperties.test.ts:121`, `:136`, `:151`;
- `T/tagSpecific/mathinput.test.ts:2565` "values revert if bind to fixed value", `:10840`;
- `polygon.test.ts:4489`, `linesegment.test.ts:1637`;
- `graph.test.ts:2281` "fixed graph implies fixAxes";
- `point.test.ts:434`, `:6188`;
- `T/copying/context_attributes.test.ts:402` (clicks).

Uniformity: well covered for point, vector, line, ray, polygon and polyline. Thin for circle and
curve. **None** for triangle, rectangle, parabola, angle or slider.

### INHERITANCE-1.2: `fixLocation`: it can't move, by drag or by any other change
Code: `W/core/EssentialValueWriter.ts:811-845`.

Evidence:
- `T/tagSpecific/point.test.ts:6188` "fix location versus fixed", `:6716`;
- `T/utils/in-graph.ts` (text, math, inputs and buttons in graphs).

Gap: `fixLocation` has no test at all for line, segment, ray, vector, polygon, polyline,
circle, curve, parabola or angle.

### INHERITANCE-2.1: what counts as a component's location
Writes to state variables flagged `isLocation` are refused. Writes to anything else, such as a
label or a style, still go through.
- A circle's radius counts as a location (**[probe]**).
- A `<math>`'s value does not (#2209), and neither does an input's value.

### INHERITANCE-1.3: `draggable="false"`: the reader can't drag it
**[probe]** A `<point name="P" draggable="false">` refuses a drag.

The check is repeated in each graphical class, about 15 places (`Point.js:1039`, `:1158`,
`:1308`; `Circle.js:420`; `Line.js:1008`, …). The renderer treats `draggable="false"` like
`fixLocation`. The behavior is consistent, but the implementation should be one rule in the
writer: refuse a change to a location variable when the request comes from the reader dragging
this same component and it is not draggable. This is an implementation note (D19).

Sub-flags such as `verticesDraggable` and `endpointsDraggable` default to `draggable`.
`draggable` is *not* inherited from a graph.

### INHERITANCE-2.2: other changes still move a component that isn't draggable
**[probe]** A `<point name="P" draggable="false">` refuses a drag, but
`<mathInput bindValueTo="$P"/>` moves it.

### INHERITANCE-1.4: `disabled`: an input, button or answer takes no input and does not act
`disabled` is checked in each interactive component's action handler, not in the core:
- inputs, `utils/input.js:241`, `:284`, `MathInput.js:1226`, `BooleanInput.js:280`,
  `ChoiceInput.js:1626`, `Slider.js:728`;
- `Answer.js:2658`;
- `UpdateValue.js:561`, `CallAction.js:224`, `TriggerSet.js:140-150`.

Since #2315 a disabled action also ignores triggers and does not pass a chain on. A disabled
input's *value* can still change from elsewhere.

Evidence:
- `T/baseComponent/baseComponentProperties.test.ts:714`;
- `T/tagSpecific/updatevalue.test.ts:3817`;
- `callAction.test.ts:2612`;
- `triggerset.test.ts:1765`, `:1858`, `:1912`;
- `choiceinput.test.ts:1470`.

Inconsistencies:
- `disabled` is accepted on every component but read by only about 20 classes. A
  `<point disabled>` and points inside `<graph disabled>` still drag (**[probe]**).
- A `fixed` input refuses typing but does not look disabled, so it silently reverts.

See D8 for both.

---

## How they are inherited

### INHERITANCE-1.5: an attribute on a container applies to its content; an item inside opts out with its own
| Attribute | Rule |
|---|---|
| `fixed`, `fixLocation`, `disabled` | Content inside a container that sets the attribute has it too, unless the item writes its own value. `<graph fixed><point fixed="false"/></graph>` has a draggable point. |
| `hide` | Content inside a hidden container is hidden, and **cannot** unhide itself: a visible thing inside an invisible box makes no sense. |
| `styleNumber` | The nearest enclosing setting wins. A `<group>` or `<repeat>` counts as a container. With none, the component's own default: style 0, the page's text, for everything but graphical objects, which default to style 1 (D87). A label takes its object's style. |

Evidence:
- `T/baseComponent/baseComponentProperties.test.ts:166` "can override fixed of parent", and
  `:781` "can override disabled of parent";
- `T/tagSpecific/group.test.ts:635`;
- `T/tagSpecific/styleOverride.test.ts:738-885`. That file includes "a group nested in a graph
  and a graph nested in a section style their points identically" and states that "authors
  shouldn't have to know which components are composites".
- **[probe]** `<section hide><text hide="false"/></section>` stays hidden.

A reader's write to `fixed` on an item that has no `fixed` of its own becomes that item's own
value, and from then on it beats the container.

The same holds for lists. A list's own attributes act on its entries as a container's do: they
fill in what an entry's source does not set, and never override or clear it (D29). To override a
set of components, write a reference to each, for example `<repeat for="$c" valueName="P"><point
extend="$P" styleNumber="2"/></repeat>`, where `c` is a `<collect componentType="point">`. A
shorter opt-in form is deferred until authors ask for one (D31).

### INHERITANCE-2.3: generated values are fixed by default
These cannot be dragged or overwritten unless `fixed="false"` is set on the generator or an
ancestor:
- entries of `<sequence>`;
- the samplers;
- `<select>`;
- a repeat's `valueName` and `indexName`.

Authored lists are not fixed. A point at `($v, 0)` inside a repeat therefore drags only under
`fixed="false"`.

Evidence:
- `T/tagSpecific/fixedFalseDrags.test.ts:141`, `:301`, `:734` (#2229);
- `T/tagSpecific/repeat.test.ts:1381`.

---

## Through references and copies

### INHERITANCE-1.6: a reference is fixed when its source is fixed or where it sits is fixed
`$x`, an `extend`, `$x.prop` and `$l[i]` read the source's **effective** `fixed`. A point fixed
only by its graph makes every reference to it fixed, wherever the reference sits (#2193, #2230).
The same holds for `fixLocation`.

The reason is that writes through a reference land on the source and would be refused there
anyway. Reporting `fixed` truthfully on the reference means reading the source.

Evidence:
- `T/copying/context_attributes.test.ts`, the most systematic test in this area:
  - `:123`, every one of 23 reference forms × 5 containers × 3 source settings, for both
    attributes;
  - `:152`, `:182`, `:219`, `:385`, `:626`.
- `T/baseComponent/baseComponentProperties.test.ts:672`.

Three problems in this area are listed in D7:
- A linked reference with its own `fixed="false"` *reports* false but cannot be dragged.
- A write to a reference's `fixed` is forwarded to the source. A reader control on a copy can
  therefore unfix a point inside `<graph fixed>` (#2197; **[probe]** at `894d3ea` the symptom is gone: the write is refused outright. What it should do is #2235).
- `<math extend="$m" fixed="false"/>` of a fixed `m` lets a bound input **change `m`**. This
  was **[probe]**d twice, and is a bug. For points and inputs the same write is refused.

**Done by #2575** (closing #2538): a reference to one list entry, or to a property, written among
a list's or a `<sort>`'s children (`<mathList>$l[1] $l[2]</mathList>`, `$P.x`, `$seq[1]`) is
fixed as its source is (`entryFixed`, `entryFixLocation`), for every list type.

**Done by #2524** (closing #2239): a reference to one list entry, its value, a property of it, a
tag of it or an unlinked copy, reads `fixed` and `fixLocation` from the entry's source
(`listEntryContextArrays`, `listEntrySource`). **Known violation (#2526):** a `<booleanList>` holds no
per-entry `fixed`, so `<boolean extend="$bl[1]"/>` of a fixed boolean reports `false`, though a write
through it is still refused at the source. The per-entry arrays were tied to placing entries in a
graph, which booleans aren't; every list should hold them.

### INHERITANCE-2.4: other attributes follow where the reference sits, not the source's container
A reference takes its source's *own* `hide`, `disabled` and `styleNumber` attributes. It does
not take the hiding, disabling or style of the *container* the source sits in. (For `hide`, a
bare reference to a hidden list, group, repeat or select is an exception: it is shown. See D9.)
- an extend of a text inside a hidden section is shown;
- an extend of a point in `<graph styleNumber="5">`, placed in a plain graph, has style 1.

Evidence:
- `T/copying/extend_references.test.ts:1087`, `:1155`, `:1228`;
- `T/tagSpecific/listcomponentcollections.test.ts:434`;
- `T/tagSpecific/styleOverride.test.ts` "extending a graph re-resolves styleNumber against the
  new context";
- **[probe]**.

The split from INHERITANCE-1.6 is principled: `fixed` is about what can be written, while hiding and
style are about presentation, which follows where the reference is drawn. Nothing states this
rule today.

`disabled` is the exception that is not principled. It protects writes the way `fixed` does,
but follows INHERITANCE-2.4 instead of INHERITANCE-1.6. **[probe]** An enabled extend of an input disabled by its
`<section disabled>` writes through to the disabled input. See D8.

### INHERITANCE-1.7: a copy takes the attributes written on its source, not those where the source sits
`copy="$x"` takes exactly the attributes written on x, with references in them still live. It
takes nothing from x's container, and nothing from what readers wrote to x's attributes. That is
COPIES-1.1 applied to attributes.

Evidence:
- `T/copying/context_attributes.test.ts:441`, `:525`, `:563`, `:594`;
- #2240.

**Fixed by #2739:** a copy written as another type (`<text copy="$m"/>` of a `<math fixed>`,
`<vector copy="$P"/>` of a `<point fixLocation>`, also through a composite) takes its source's
written `fixed` and `fixLocation`, as the `extend` form does (INHERITANCE-1.6). An attribute written on the
copy still decides.

Exceptions:
- `labelIsName` is never pasted (`labels.test.ts:355`).
- A reader's write to a *literal* attribute such as `hide` **is** carried into a later copy,
  while one to `fixed` is not. That contradicts the rule (D2).

---

## Formatting and labels

### INHERITANCE-1.8: display settings travel with the value, not down from containers
A value shown directly keeps its source's `displayDigits` and related settings. That covers
`$n`, `<number>$n</number>`, an extend and `$P.x`. An operand inside an expression takes the
enclosing component's settings, and an attribute written on the component wins. A parent never
passes its formatting down to its children. Details are in
[values.md](values.md), VALUES-2.1.

### INHERITANCE-1.9: labels
An object's label is the first of these that exists:
1. its `<label>` child;
2. a label written by the reader;
3. its name, if `labelIsName`;
4. for a list entry, the label of the component it came from;
5. for a reference, its source's label.

References and copies show their source's label unless they set their own. A property
reference has no label.

**A reference to a label keeps its markup** (#2529, closing #2115): `$l`, and `$ti.label` in a
`<p>`, are a linked copy of the `<label>` child, so `<em>` and math stay. In a `<text>`, a
`<boolean>`, an input or a `<graph>`, where a string is wanted, it is the label's text.

**Known violations and open questions** (#2537):
- `$l.value` of a `<label>` is the label's text, by decision (#2537, PROPERTIES-1.1: a property is a new value).
  Math stays math: in a `<p>` it is a new label whose value keeps the math as LaTeX
  (`Area \(x^2\) is big`, `hasLatex`), so it renders; other markup (`<em>`) is dropped. In a
  `<text>`, it is the text form (`Area x² is big`). This is what `main` does; nothing to change.
- a `<label for>` inside an extended group labels the **source's** input, and a label copied out
  of a repeat iteration labels no input. Decided by D43 (REFERENCES-1.8): `for` inside an extend points to
  the extend's counterpart, and is dropped when it points outside. Postponed to the cells core;
  REFERENCES-1.8 lists the tests;
- **fixed by #2572:** `$ti2.label` of a copy of an input copies its source's `<label>` with its
  markup, and a write reaches a label held in markup with one child (`<label><em>Hello</em>
  </label>` takes `Bye` as `<em>Bye</em>`). A label with several children refuses a write, as a
  `<text>` with several children does (INTERACTION-2.2); a binding to it is a warning (INTERACTION-1.1). #2537 stays open for
  items 2 and 3 (D43).

Code: `W/utils/label.ts:369-520`.

Tests: `T/graphical/labels.test.ts:295`, `:355`, `:610`, `:731`, `:1062-1074`.

### INHERITANCE-1.10: `disableAfterCorrect` (overlaps ANSWERS-1.4; to merge when folding)
After a correct submission, the answer and the inputs inside it stop accepting changes. An input
*outside* the answer that the answer grades stays enabled (**[probe]**).

Only two tests cover this, both on sugared answers (`T/tagSpecific/answer.test.ts:4634`, `:7875`).

---

## A simpler model for a rewrite

Every row of the table at the top is an instance of one primitive: an inherited attribute,
described by four parameters.

| Parameter | Values |
|---|---|
| combine | OR, or nearest wins |
| own setting overrides | yes or no |
| follows a linked reference's source | the source's own attribute, or its effective value |
| writes go to | the component, or whoever supplied the value |

Proposed settings, once D7 and D8 are settled:

| Attribute | combine | own overrides | through a linked reference | protects writes |
|---|---|---|---|---|
| `hide` | OR | no | own attribute | no |
| `styleNumber` | nearest | yes | own attribute | no |
| `fixed`, `fixLocation` | OR | yes (on a linked reference it can only add) | effective value | yes |
| `disabled` | OR | yes | effective value, if D8(a) is chosen | yes, for reader input |

`W/utils/contextAttribute.js` alone is about 400 lines of special cases for two attributes, and
`disabled` and `hidden` each have their own definition of over 100 lines. One primitive with a
four-column table is much simpler. It is also easy to explain, because each column is something
an author can be told.

## Tier 3 candidates

| Test | Why |
|---|---|
| `baseComponentProperties.test.ts:370` | Pins that an extend with `fixed="false"` reports false while it cannot be dragged (D7). The value propagation in it is Tier 2 |
| `baseComponentProperties.test.ts:1000` | Pins the mirroring of `disabledPreliminary`, which is an implementation path |
| `context_attributes.test.ts:268` | A write to a reference's `fixed` is forwarded to the source (D7, #2197) |
| `context_attributes.test.ts:312` | Writes are not mirrored into references made later. This is a consequence of the implementation |
| `labels.test.ts:355` | `labelIsName` is preserved on a copy, even when the copy sets `labelIsName="false"` (D19) |
| `fixedFalseDrags.test.ts:343`, `:506` | What happens to a written repeat value when the repeat shrinks, or its `from` or `step` changes. A policy choice |
| `fixedFalseDrags.test.ts:654` | Follows from the invertibility algorithm, not from `fixed` |
| `baseComponentProperties.test.ts:1179` | `permid` is documented as unused |

## Coverage gaps

- `fixLocation` on every graphical component except point. Circle's radius counting as a
  location is not pinned.
- `fixed` on triangle, rectangle, parabola, angle and slider.
- That a non-draggable object still moves under indirect writes, for every graphical family.
- `disabled` on graphical objects, and an extend of an input disabled by its container.
- Inputs, buttons and sliders inside `<section fixed>`.
- A reference grid like `context_attributes.test.ts:123` for `hide`, `disabled` and
  `styleNumber`. One shared grid would make INHERITANCE-1.6 and INHERITANCE-2.4 explicit.
- Three levels of nesting, such as a copy of an extend of an extend inside a fixed group.
- `disableAfterCorrect` with an explicit input child, with a choiceInput, and with an input
  outside the answer.
