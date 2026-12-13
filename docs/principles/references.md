# References and `extend`

What a bare reference `$x` and an `extend` mean. A `copy` is in [copies.md](copies.md),
how a name is found in [names.md](names.md).

Part of the [DoenetML principles](README.md). `REFERENCES-1.n` are Tier 1, author guarantees;
`REFERENCES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

`RS/` is `packages/doenetml-worker-rust/lib-doenetml-core/src/dast/ref_resolve/`.

## The three forms in one picture

| Form | What it is | State | References inside the source |
|---|---|---|---|
| `$x` | x itself, shown again | shared with x | keep the meaning they have in x |
| `<T extend="$x" …/>` | x itself, with the changes written on it | shared with x | keep the meaning they have in x |
| `<T copy="$x" …/>` | x's DoenetML written again here: no reader state, its own random choices | its own, starting as written | keep the meaning they have in x (COPIES-1.6) |
| `<T copyWithState="$x" …/>` | x's DoenetML pasted here, with the reader's current state and x's random choices | its own, starting from x's | keep the meaning they have in x (COPIES-1.6) |

`copy` and `copyWithState` are the two forms of COPIES-1.1 and COPIES-1.2. Through 0.7, `copy` meant what `copyWithState`
means now. Below, "a copy" means either form unless a principle names one.

Everything below refines this table.

---

### REFERENCES-1.1: a tag you write makes that tag
In a document without errors, `<T extend="$x" …>…</T>` always makes exactly one T, whatever x
holds. The same holds for `copy` and `copyWithState`. An author who writes `<math>` can rely on
a math: `$x + 1`, `$x.value` and an answer that checks `$x` all read one.

**The T can be missing** (D37, VALUES-1.2). A tag whose source is missing is itself missing, whatever
it adds: its own children and attributes don't make it something else. A missing tag shows `＿`
inline and is not drawn in a graph. It is not `<T/>`: `<text/>` is still `""`, `<number/>` `NaN`,
`<boolean/>` `false`, `<point/>` (0, 0).

| Written | Shows while the source is missing |
|---|---|
| `<math extend="$nothing"/>` | `＿` |
| `<p extend="$nothing">hi</p>` | `＿` |
| `<mathInput extend="$nothing"/>` | `＿`, with no input box |
| `<point extend="$nothing"/>` in a graph | not drawn |
| `<p extend="$r[$i]">note</p>` while the index names nothing | `＿`, until it names an iteration |

A name on a missing tag reads it as missing. `hide` still hides it. A missing input has no box,
so the reader can't type into something a link will later replace.

**Type is decided at load; presence is not required.** Whether a T can be made from x is decided
from the DoenetML alone. It is an error only when the DoenetML can't guarantee *the type*: an
unrelated pair, mixed types, or a composite that can hold several components (REFERENCES-2.2). When x may
hold nothing, the tag is missing while it does:

| Cause | Diagnostic | While it lasts |
|---|---|---|
| no referent, an ambiguous name, a property the type doesn't have, a literal index below 1 | the same error as the bare reference (`e0104`–`e0106`, DIAGNOSTICS-2.7, **done by #2855**); the cases of #2674 still open keep the warning (`w0104`, `w0181`) | missing, for good, shown as the error where its parent can show one, else with the error after the tag holding it (with the warning for the cases still open) |
| a name or index CHOICES-1.5's every-branch rule rejects | the same error as the bare reference (`e0093`–`e0095`, since #2679) | in error |
| no case active, a `<conditionalContent>` with no `<else>`, a case or option holding nothing | info | missing while no case holds one |
| an index that names nothing because of its value | info `i0054` | missing until it names one |
| a value that does not convert (`<point extend="$mi"/>` while mi is not a tuple) | info `i0053` | missing until it converts |

So the bare form and the tag report the same diagnostics, at the same level (REFERENCES-1.2).

**Done by #2458** (closing #2456):
- a missing tag is a component of its type, with its own attributes (so `hide` hides it) and none
  of its children, holding `<T/>`'s value with `valueMissing` true. It is drawn by the shared
  `_blank` renderer. A composite or list tag whose source is missing (`<group extend="$nothing"/>`,
  `<numberList extend="$nothing"/>`) is a `_missing`, one blank;
- on a tag, `w0104`, `w0105`, `w0181` and `w0183` are warnings with the tag missing. The `noElse`
  reason of `e0064` is gone. A `<conditionalContent>` with no `<else>`, or a branch holding
  nothing, gives a missing tag with the new info **`doenet-i0055`** while no case is true;
- `i0053` and `i0054` say the tag is missing. A tag's `i0054` is left out where a warning or
  error at the tag, or in its `extend`/`copy` reference, already says why.

**Known violations and gaps:**
- **A bare reference's index info is postponed to the new core (#2281).** A bare `$r[$i]` that
  names nothing shows `＿` but reports as before D37: silent past the end, a `w0104` for a
  dynamic index below 1 that stays after the index changes, and `w0181` past what a composite
  made, which can go stale. Deciding its info again after every update made a 1000-iteration
  repeat with 2000 bare indexed references about 30 ms slower per update, so it was taken out.
  The tag form has its `i0054`;
- **fixed by #2524:** a list tag over an index that names nothing at run time holds one blank
  entry, and a list keeps a missing entry as a blank (`<mathList>$l[5] 2</mathList>` is `＿, 2`);
- **fixed by #2524** (closing #2244): a list extend through a path resolved only at run time
  (`<mathList extend="$r[1].ml"/>`) follows the list it names, and its `fixed`;
- a `<group>` tag of an index that names nothing (`<group extend="$r[$i]"/>`) shows nothing with
  `w0181`/`w0104`. It is not a scalar tag, so it is not made missing;
- a tag of an iteration has its `i0054` until the iteration is made, but not again once the
  repeat shrinks past it: the iteration is withheld, and the tag is missing with no info;
- a `<group>` holding a `<conditionalContent>` with no `<else>`, as a scalar tag, is missing
  without `i0055`, and so is a tag of a case or option written empty;
- **a deliberate exception:** a tag of an array entry that has no value yet but can be written
  (`<text extend="$ci.selectedValue"/>` before a choice, `<feedback extend="$award.feedback"/>`)
  is not missing, because it is linked to the entry so that a write reaches it. The bare
  `$ci.selectedValue` is `＿`;
- a missing `<label>` used as a point's or input's label shows `""`, and a bare reference to a
  missing `<label>` reads `""`, since it is a copy rather than a value reference;
- an entry of `_repeatValueList` (a repeat whose iteration is one `<number>`) does not carry
  missingness, so `$r[1].m.value` of a missing `m` reads `NaN`;
- `<group><group/><math/></group>`, one component beside a child that holds nothing, is not
  decided at load;
- B22 (a nested `<conditionalContent>` or `<select>`, or a component reached through a `_copy`)
  was fixed by #2484: the one component a composite holds is found through references.

History: #2447 (closing #2445) implemented D36, deciding at load and making a missing referent on
a tag an error. D37 kept the load-time type check and reversed the errors for missing (#2458).

### REFERENCES-1.2: `$x` means the `extend` with nothing added
`$x` means `<T extend="$x"/>`, where T is the referent's own tag. Write the `extend` out only to
change the type, or to add a name, attributes or children.

The equivalence holds both ways, missing included (D37, #2458). With no referent, `$m` and
`<math extend="$m"/>` are both a blank, with the same warning. **Known violation:** an index that
names nothing has `i0054` on a tag but not bare (REFERENCES-1.1; postponed to the new core).

Exceptions:
- An extend of a `case`, `else` or `option` is an error, bare `$c` included (D32, REFERENCES-1.9). Such a
  part means something only inside the tag that chooses it.
- An extend stops being bare-equivalent as soon as it has a name, an attribute, children or a
  different type.
- A name alone already changes the click identity (REFERENCES-2.3).

### REFERENCES-2.1: `$x` and `<T extend="$x"/>` agree on every property
The two forms are built the same way, so they behave the same in every container. That
includes `fixed` containers, `<math>…+1</math>` and `<text>…!</text>`, and holds before and after
the source is hidden.

Evidence:
- `T/copying/extend_parity.test.ts:52` "are made and shown the same way": 7 references ×
  4 containers;
- #2233.

Code: `packages/doenetml-worker-rust/lib-doenetml-core/src/dast/ref_expand.rs:43-91` turns bare
into extend. `W/utils/dast/valueReferences.ts:780` `unadornedExtendType` plans both the same way.

### REFERENCES-1.3: a bare reference to an input is the input's value
`$mi` is the math the reader entered, not a second input. `<mathInput extend="$mi"/>` gives a
second input tied to the first. So for these components, a bare reference and the unadorned
extend differ.

**[probe]** `<p>$mi $ti $bi $s</p>` (a mathInput, a textInput, a booleanInput and a slider)
holds four value references. `<p><mathInput extend="$mi"/></p>` holds a `mathInput`.

The mechanism is `variableForImplicitProp` on the referent's class
(`W/components/abstract/Copy.js:493-595`). An implicit prop is used unless `createComponentOfType`
names the referent's own type, which the written-out extend does.
- **Classes that read as a different type:** every input (`Input.js`, `MathInput`, `TextInput`,
  `BooleanInput`, `ChoiceInput`, `Slider`, `MatrixInput`, `FractionInput`, `CodeEditor`,
  `SubsetOfRealsInput`, `OrbitalDiagramInput`), `Answer` (`submittedResponses`), `Award`
  (`awarded`) and `Choice` (`submitted`).
- **Classes where it is only an optimization:** `Math`, `Text`, `Number`, `Boolean` and `Label`
  read their own `value`, which gives the same type.

Evidence: `T/copying/extend_references.test.ts:6040` "implicitProp from an input", `:6172`
"references of composites ignore implicitProp", and `:6209` (`$repeat[1]` gives an input, while
`$repeat[1].mi` gives a math).

The input case is a long-standing author idiom. The answer, award and choice cases are less
obvious, and none is documented as a rule (D21).

**A written input is never its value** (decided November 2026, on review of #2716; D46 part 2
item 1 as amended). An input written as a tag is an input: it is shown where it is written. So
it may be a child only of a tag that shows its children: a container (`<p>`, a section,
`<graph>`, `<answer>`, …) or a composite that shows what it holds (a `<group>`, a case, an
option, a repeat's template). **Not in a `<label>`, `<title>` or `<shortDescription>`**
(decided): these name something, often an input, in a few words, and an input inside one has no
meaning, so it is `e0100` too. **Not in a `<ref>`** (decided December 2026, on review of #2716):
its children are the text of a link, clicked as a whole, so an input there can't be used; a
reference there (`<ref to="$s">go to $mi</ref>`) is the input's value. **Not in a `<choice>` of an inline `<choiceInput>`**
(decided, revised December 2026): an inline choice input is a dropdown and can't show an input
in a choice, so it is `e0100` there. A choice of a choice input that is not inline (radio
buttons or checkboxes) shows its content and may hold an input
(`<choiceInput><choice><textInput prefill="alpha"/></choice><choice>dog</choice></choiceInput>`,
pinned in `test-cypress/…/tagSpecific/choiceinput.cy.js`). **`inline` is a literal attribute, decided at load**
(decided December 2026): whether a choice input is a dropdown or a list of choices is part of
what it is, not a value that changes, so this error is decided at load (DIAGNOSTICS-1.1). A reference
there (`inline="$b"`) is an error at load, as for other literal attributes (TYPES-2.5); `inline` was a
`<boolean>` attribute before. The converter (#2457) reports a document that wrote one. **The
same for an inline `<answer>`** (decided December 2026): its choices are an inline choice
input's, so an input in one is `e0100`, and an `<answer>`'s `inline` is literal too
(`inline="$b"` is `e0090`). A `<choiceInput>` or `<answer>` made with `copy` or `extend` is
inline by its own written `inline`, else by its source's (through copies of copies), else, for a
`<choiceInput>`, by an inline `<answer>` holding it. **Allowed in a `<caption>` or a
`<description>`:** they can hold long rendered content, paragraphs included, where an author may
want an input; there is no reason to refuse it unless it causes a problem. **Allowed in a `<setup>`**
(decided): a `<setup>` neither shows nor reads its children; it defines components to be
referenced elsewhere. An input there is not shown itself: `$mi` is its value, and
`<mathInput extend="$mi"/>` shows it, in as many places as the author wants, all tied to the one
input. A tag that does not show its children but reads them
(a value tag such as `<math>` or `<boolean>`, an operator such as `<sum>`, a `<when>`, a list, a
`<sort>`, `<shuffle>` or `<collect>`, a list operator such as `<sortIndices>`, `<tally>` or
`<argMin>`, a graphical object such as `<point>`; also a `<mathInput>`, `<matrixInput>` or
`<textInput>`, which read their children, other than their own `<label>` and descriptions, as
their value) may not hold one: it is an error at load,
`doenet-e0100`, at the input, suggesting the input written outside with a name and `$name`
where its value is wanted. This holds also when the input is the one component of a wrapper
there (LISTS-2.4). **It holds at any depth** (decided December 2026, on review of #2716): an input
must be written where it is shown, so it is `e0100` whenever any tag around it, up to a
`<setup>`, does not show its children. A wrapper of several holding an input and other content
(`<tally><group><mathInput/> <math>4</math></group></tally>`), or a `<p>` holding one, is the
same error under a `<tally>` or a `<math>`, since nothing under them is shown. Under a tag that
*does* show its items, a wrapper of several is content and is shown, so an input in it is
valid: `<shuffle><group><mathInput/> text</group> …</shuffle>` shuffles the parts, inputs and
all; so does a `<list>` of content (D46 part 1 item 12). Only the input written directly as an
item, or as a wrapper's one component, is an error there, since it would stand for a value.
A `<callAction>`'s children are what its action adds, neither shown nor read in place, and
may be any tag. **A `copy` pastes an input** (decided December 2026, on review of #2716; COPIES-1.1):
a `copy` or `copyWithState` is its source's DoenetML pasted in place, so an input the source
holds is a new input written where the copy is, not a value and not tied to the source. In a
tag that doesn't show its children, the copy is `e0100` (at any depth of the source; in a
`<list>`, `<sort>` or `<shuffle>`, when the source is the input alone or a wrapper of one); for
the value, write a reference. In a tag that shows its children, the copy shows its own input,
unlinked: `copy` from the written prefill, `copyWithState` from the source's state when made
(COPIES-1.1, COPIES-1.2). A copy of another tag than its source's is made from the source's value (D26, REFERENCES-2.2) and
is no error.

**Fixed by #2773** (closing #2731): an input in a `<textInput>` is `e0100`; a copy through an iteration (`copy="$r[1].g"`) is read; an input made from an `<answer>` is `e0065`; a copy of an inline choice input pasting an input in a choice is `e0100`; `e0057` no longer beside `e0100`. **Known violations:** **fixed by #2716:** a written input was read as its value, or dropped, in
lists, sorts, value tags, operators, the list operators, a `<matrix>`'s rows, a `<label>`, a
`<ref>` and an inline choice; each is `e0100` now (a `<choiceInput>` in `<considerAsResponses>`
stopped the document). **Left (#2731):** an input in a `<textInput>` is `w0107` from its sugar's
`<text>`, not `e0100`; a `copy` whose source is named through an index (`copy="$r[1].g"`) is not
read at load, so its pasted input is no `e0100`; `<choiceInput copy="$a0">` of an `<answer>`
gets a false `e0100` (read as inline at load, not as the document runs); a copy of an inline
choice input pastes an input in a choice shown as `＿`, with no diagnostic.

**What a reference to something holding an input gives** (decided December 2026; issue
#2727). One meaning per place:
1. **A reference that names an input is its value, everywhere**: `$mi`, and a path ending at
   the input (`$g.mi`, `$r[1].mi`, `$s.mi`).
2. **A bare reference to what shows content shows that content again**, its inputs as inputs
   linked to the originals: `$p`, `$g`, `$r[1]`, `$cc`, whatever the count, a group of one
   included. Otherwise adding a second component to a group would flip `$g` from a value to an
   input.
3. **Where a value is read, a wrapper of one stands for its component and an input for its
   value** (LISTS-2.4 for the bare reference): in a value tag's content, a list, a sort, an operator
   or an attribute, `$g` of a group holding one `<mathInput>` is mi's value (`<math>$g</math>`,
   `<text>$g</text>`, `<sum>$g</sum>`, `<list>$g</list>`). A wrapper of several, or a container
   (`$p`), is content there: the usual type mismatch. So no linked input lands where a value is
   read, which `e0100` would refuse.

Today 1 and 2 hold (`extend_references.test.ts` "references of composites ignore
implicitProp"). Since #2716, 3 holds for a wrapper of one in every tag that doesn't render its
children and in attributes (`<text>$g</text>` is `7`, `<point x="$gs"/>` of a group holding a
slider moves the slider). **Left (#2727, PR 89), each decided by the rules above:**
- a `<label>`, `<title>`, `<shortDescription>`, `<choice>` or `<ref>` shows its children but holds
  no input (REFERENCES-1.3) and reads text, so `$g` there gives the value; today it shows the linked
  input;
- where the load decides a type, a wrapper of one is read as its input's value type
  (`<list>$gs</list>` of a slider is a number list); today it is a math list;
- a wrapper of several where a value is read is the type mismatch; today it is read (`$g2` is a
  product in `<math>`, a sum in `<sum>`);
- what a wrapper holds is counted at load (LISTS-2.4), not as the document runs (a group of an input
  and a `<conditionalContent>`);
- `<text>$g</text>` of a `<choiceInput>` is its value (`cat`); today a blank.

Tier 3: that both forms are built as a `_ref` value reference is an implementation choice
(the `_ref` assertions in `extend_parity.test.ts` and `extend_references.test.ts`).

### REFERENCES-1.4: a reference is linked in both directions
`$x` and `<T extend="$x"/>` show x's current state. Typing into, dragging or `updateValue` on
the reference changes x.

Evidence:
- `T/copying/unlinked copy.test.ts:285` "copy no link, base test": `updateValue` on an extend
  doubles the source.
- `T/copying/extend_references.test.ts`:
  - `:3320` "add children with extend": dragging `g1a.P1` moves `P1`;
  - `:511` "extend props of extend still updatable".
- Per-component "all updatable with copies" tests, e.g. `T/tagSpecific/circle.test.ts:5099`.
- **[probe]** `<point name="pv" extend="$v"/>` of a vector: dragging `pv` changes `v`.

Code: shadowing in `W/core/StateVariableDefinitionFactory.ts:496-800`. Writes go to the shadow
source through `W/core/EssentialValueWriter.ts`.

### REFERENCES-1.5: an attribute written on an extend replaces the source's; the rest are inherited
- The extend's `name` is never inherited.
- **A reference that names a `<label>` never takes its `for`** (#2529, decided). `$l`, `<label
  extend="$l"/>`, `<label copy="$l"/>`, `$g.l` and `$ti.label` show the label again without
  becoming a second label of the input it is `for`. Like `name`, `for` says what the label is,
  not what it shows. A `for` written on the reference itself applies. A label copied because it
  is inside what a reference names keeps its `for` (`$g` of a group holding it, `$r[1]`), so
  `$g` agrees with `<group extend="$g"/>` (REFERENCES-1.2). The list of attributes a reference never
  takes from what it names: `name`, `for` (of a label named directly) and `labelIsName`
  (INHERITANCE-1.7).
- Along a chain of extends, each link's own attribute wins.

**[probe]**
```xml
<math name="m" hide="$h" displayDigits="2">1.2345</math>
<math name="e"  extend="$m" displayDigits="4"/>   <!-- 1.235, hides with h -->
<math name="e2" extend="$m" hide="false"/>        <!-- shown even when h is true -->
```

Evidence:
- `T/copying/attribute_values.test.ts:33` "an attribute written on an extend beats the one it
  would take from the referent";
- `:72` "along a chain of extends … each link's own attribute wins";
- `T/copying/extend_references.test.ts:86` "extend overwrites properties".
- The same pattern is tested ad hoc in about 15 tag files:
  - `angle.test.ts:1381`, `graph.test.ts:2148`, `line.test.ts:5630`;
  - `circle.test.ts:5469`, `boolean.test.ts:1604`, `hint.test.ts:103`, `label.test.ts:1401`;
  - `functionTag.test.ts:645` and four more in that file;
  - `math.test.ts:2759`, `:3140`.

Code: `W/components/abstract/Copy.js:1697-1745`. Extends also use per-variable
`dontRecurseToShadowsIfHaveAttribute` lists.


### REFERENCES-2.5: writing either spelling of an attribute that has two replaces both of the source's
When an attribute has an alternative spelling (`displayDigits`/`displayDecimals`,
`variable`/`variables`, `derivVariable(s)`), writing either one on an extend replaces both of
the source's.
- Tests: `T/copying/unlinked copy.test.ts:2504`, which covers extend, copy, a copy of a prop and
  a copy of a list entry.
- Implemented twice: `replacesOnReference` for copies and hand-written dependency lists for
  extends (#2241). One rule should have one mechanism.

### REFERENCES-1.6: children written inside an extend come after the source's
`<p name="pe" extend="$p">b</p>` of `<p name="p">a<text name="t">x</text></p>` shows "axb".
`$pe.t` resolves (**[probe]**).

Evidence: `T/copying/extend_references.test.ts`:
- `:3320` "add children with extend";
- `:3470`, `:3614`, `:3763` (groups, including several levels);
- `:4335` "recreated replacements include added children";
- `:4482` (with a prop and an index);
- `:3266` and `:6876` (children still appear when the referent is invalid).

Code: `W/components/abstract/Copy.js:1747-1758`, `addChildrenFromComposite` (`:4448`).

Exception: composites (REFERENCES-1.9).

Since #2483 the children written on a `copy` or `extend` are read with the type's sugar, as on a
tag written on its own: `<point copy="$P">(3,4)</point>` is at (3,4) (B13, #2395), as are a
`<vector>`, `<line>` or `<angle>` child; on `<sum>`, `<series>` and `<sortIndices>` the child is
appended to the source's terms; on an input it is what the input is bound to, as `bindValueTo`.
A child's sugar overrides an attribute written on the copy. `<row>` children on a `<matrix>` copy
or extend are appended to the source's rows, as this rule says. (`[[5,6],[7,8]]` is how a matrix's
text is shown, not how one is written; `<math>` reads it as a list of lists.)

**Done by #2542** (closing #2486): a child the component wouldn't use beside its source's is not
added, with `doenet-w0190` on a copy and `doenet-w0169` on an extend:
- a child group read once (a `<function>`'s formula, `<matchesPattern>`'s maths, an
  `<orbitalDiagram>`'s diagram): on a copy the written child replaces the source's (REFERENCES-1.7); on an
  extend it is ignored, since an extend can't change what the tag makes (REFERENCES-1.9);
- a `<math>` beside a `<matrix>`'s rows or beside its source's `<math>`, and a `<curve>`'s functions
  beside `through`;
- on an extend of an input, any child but a label or a description.

A copy made from a value (`<point copy="$pl[1]">(7,8)</point>`) takes the written child.

**Fixed by #2591:** a child written on a copy of a `<substitute>` replaces the source's; a
`<function>` whose formula is a reference (`<function name="f">$m</function>`) recognizes it, so a
formula written on its copy replaces it, and on an extend it is ignored with `w0169`; a `<math>`
written on a copy of a `<matrix>` replaces the source's (REFERENCES-1.7, below). A reference child is typed
as what it stands for when sorting a copy's children, so `<curve copy="$c">$f</curve>` of a curve
with `through` points ignores `$f` with `w0190`. **Left** (#2594): a `<function>` whose formula is
a reference to a composite (`$g`) still isn't recognized, and `$g` written on its copy is kept,
unused, with no warning; a `<row>` written on a copy of a matrix made from a `<math>` is added,
and the source's `<math>` goes unused, with no warning.

### REFERENCES-1.7: of a child a tag uses only one of, the last written wins
A component uses only one `<label>`, `<title>` or `<shortDescription>`. When more than one is
written, the last one is used. REFERENCES-1.6 appends added children after the source's, so a `<label>`
or `<title>` written inside an `extend` or `copy` replaces the source's. That is not an
exception to REFERENCES-1.6; it is the same rule an author meets when writing two labels directly.

**[probe]** These were checked by writing two labels directly, and by adding one in an
`extend` and in a `copy`:

| What | Components | Two written | Added in `extend` or `copy` |
|---|---|---|---|
| `<label>` | `point`, `vector`, `line`, `lineSegment`, `ray`, `circle`, `polygon`, `polyline`, `curve`, `function`, `piecewiseFunction`, `mathInput`, `textInput`, `booleanInput`, `choiceInput`, `slider`, `matrixInput`, `fractionInput`, `updateValue`, `callAction`, `triggerSet`, `answer` | the second | the added one |
| `<title>` | `section`, `hint` | the second | the added one |
| `<title>` | `<table>` | **the first** | **the source's** |
| `<caption>` | `<figure>` | **the first** | **the source's** |
| `<shortDescription>` | `graph`, `image` | the second | the added one |
| `<math>` | `matrix` (done by #2591) | the second, with `w0194` | the added one; on an extend, ignored with `w0169` |

Code:
- `<label>`: one shared definition in `W/utils/label.ts:454`, which takes the last label child.
  The renderer's `labelChildInd` (`:239`) also uses the last.
- `<title>`: `SectioningComponent.js:509`, `Hint.js:109` and `Chart.js:1022` take the last.
- `<shortDescription>`: `Input.js:949` and `Video.js:169` take the last.
- The two exceptions: `Table.js:140`, `:165` and `Figure.js:155`, `:181` take index `[0]`. So
  does `Document.js:199`, though a document is not extended. On a table or figure, an `extend`
  cannot change the title or caption at all. This looks like an accident, and D25 proposes
  making them follow the rule.

`<legend>` is different on purpose: it takes one `<label>` per item.

**A `<matrix>` takes one `<math>` child** (decided, #2546; done by #2591). It used to join its
`<math>` children into one expression, as a `<math>` joins its children, so
`<matrix><math>$A</math><math>$B</math></matrix>` was a 1×1 matrix holding the unevaluated product
`A B`. Now a second `<math>` is warning **`doenet-w0194`** and the last one is used (a matrix reads
it with `childIndices: [-1]`), and so a `<math>` written on a copy of a matrix replaces the
source's: `<matrix copy="$M"><math>$A - $B</math></matrix>` of
`<matrix name="M"><math>$A + $B</math></matrix>` is `A − B`. Plain text in a matrix is one `<math>`
child (`<matrix>1 2</matrix>` is the 1×1 matrix `1 * 2`), so it isn't affected, and neither are
bare references (`<matrix>$A $B</matrix>`). A `<math>` beside `<row>`s or `<column>`s is dropped,
with `w0194` (it was dropped silently on a matrix written whole).

No test pins the "last one wins" rule, for any component, either written directly or through an
`extend`. The only related test is a point's label being overridden on an extend
(`extend_references.test.ts:86`). This rule should be one schema-driven sweep over every
component with a single-child group ([testing-principles.md](testing-principles.md) §2.3).

**Known violation:** an `<award>` with two `<when>` children uses the **first**, silently,
whether written out or copied with a `<when>` added (#2571's probe; before it, an extend adding
a `<when>` gave no credit for it, #2531). Tracked in #2580; the rule belongs in the cells core's
shared mechanism. Enforcing the rule
component by component leaves gaps like this one. In the cells core it should be one mechanism:
each component declares which child groups take one child, and one shared rule picks the last.
That is worth doing there, not retrofitting into the JavaScript core.

### REFERENCES-2.2: a different tag is allowed only between related types; any other pair is an error
`<T extend="$x"/>` with T different from x's type asks for a T made from x. The same table decides
`copy` and `copyWithState` (D26). The allowed cases:
- **between value types:**
  - math, number and text among each other, and text from a boolean (shown as the word). **A
    text is not a boolean** (D68): `<boolean extend="$t"/>` is an error suggesting
    `<boolean>$t = true</boolean>`; a text where a boolean is wanted is a blank with `w0203`.
    **Done by #2672** (closing #2659). A text in a `<group>` inside a `<booleanList>`
    is judged too (pinned by #2705). **A boolean is not a number
    or a math** (D47 decision 3): `<math extend="$b"/>` is an error that suggests
    `<number convertBoolean>$b</number>`, the one place a boolean is read as `1` or `0`. A number
    is not a boolean either (D47 decision 4): `<boolean extend="$n"/>` is an error suggesting
    `<boolean>$n != 0</boolean>`. **Done by #2651** (closing #2582): `e0065` with the suggestion,
    and a mix in content or an attribute is a blank with **`doenet-w0203`**. A list from a list
    of another kind (`<booleanList extend="$ml"/>`) is `e0065` (done by #2672), and an index into
    a `<conditionalContent>` is type-checked at load (done by #2670);
  - point, vector and coords, among each other;
  - math from a point, vector or coords, as the tuple of its coordinates;
  - a point, vector or coords from a math whose value is a tuple;
  - a value type from an input: `<math extend="$mi"/>` is mi's value, as `$mi` is (REFERENCES-1.3);
  - a list from the matching scalar or list (#2231).
- **from a composite that always stands for one component (D36):** a composite, or an instance
  of one, counts as its component when the DoenetML guarantees it always holds exactly one, of
  one type. This is NAMES-1.3's pass-through applied to type changes. From the DoenetML:
  - in a `<conditionalContent>`, each case and the `<else>`, if there is one, holds at most one
    component, all of the same type. No `<else>`, no case active, or a case holding nothing gives
    a missing T with an info (REFERENCES-1.1, D37);
  - a `<select>` or other selector has `numToSelect` written as `1`, or left out. A reference
    is an error, even if its value is 1;
  - a `<group>`, `<sort>` or `<shuffle>` holds at most one component;
  - a part's type is its tag:
    - a bare `$y` is y's tag, and a nested composite is looked through;
    - a bare string is a text (#2433);
    - a case, `<else>` or option written with `copy` is what it copies;
    - an index into a list is the list's entry type. An index into a select, repeat or
      `<repeatForSequence>` is one pick or iteration. An index into a `<collect>` with a written
      `componentType` is one component of that type;
    - a name inside a composite (`$s.go`) is each component of that name in its written
      descendants, including in what a copy among them copies. `<math name="go">` in one option
      and `<number name="go">` in another are two types;
    - a property is typed at load (TYPES-1.1; done by #2602 and #2603), and a repeat's
      `valueName` has the one type of its `for`'s items (REPEATS-2.1, #2600). Only a property whose type
      the DoenetML doesn't decide is TYPES-2.3's **`doenet-e0091`**, at the reference (#2642).
      `doenet-e0067` remains only for a composite holding such a reference (#2646).
  - a type that already is the tag written counts as that tag: an `<integer>` case and a
    `<number>` else are one type for a `<number>` or a `<numberList>`, but not for an
    `<integer>` or a `<math>`.

  Authors write `<math extend="$s"/>` for a one-pick select, `<text extend="$cc"/>` of text cases,
  `<math extend="$g"/>`, and `<number extend="$s"/>` of a one-value
  `selectFromSequence`. An iteration, `<math extend="$r[1]"/>`, is an index (REFERENCES-1.1).
- **a list from a composite whose components all have one type that matches its entry type**,
  at any count, none included: `<mathList extend="$g"/>`, `<numberList extend="$c"/>` of a
  `<collect>`, a `<conditionalContent>` with no `<else>`, a select with `numToSelect="$n"`.

Not allowed, each an error whose message gives the clearer form (DIAGNOSTICS-2.3):
- **an input from a value type.** An input is not the same thing as its value. "To edit `$m1`,
  write `<mathInput bindValueTo="$m1"/>`; to start from its value, `prefill="$m1"`."
- **a container** (`<p>`, `<section>`, `<div>`) as another tag: "use `$p.text`".
- **a composite the DoenetML does not guarantee stands for one component**, as a scalar tag:
  - a case or option of another type, or two types that could each become T ("wrap it:
    `<math>$cc</math>`");
  - `numToSelect` that is not a literal 1, a `<repeat>`, `<collect>`, `<sequence>` or
    `<intersection>` ("use `$x[1]`").
  `<point extend="$i"/>` of an intersection is `<point extend="$i[1]"/>`.
  A literal index past what a selector picks (`$s[2]` of a one-pick select) is warning
  `doenet-w0181`, and the tag is missing (D37, #2458; #2447 had made it an error on a scalar tag).
- **a list from components of more than one type** ("wrap it: `<mathList>$g</mathList>`").
- **a `<group>` from a collection** (a list, `<repeat>`, `<collect>`, a select of several, …).
  A collection keeps its kind (LISTS-1.3); "write `<group>$r</group>`, or `<repeat extend="$r"/>`".
  Decided (D64), also for a list: `<group extend="$pl"/>`. **Known violation** (#2649): allowed today. A group made from a list or a `<collect>` acts as
  the list (`$g[2]`, `$g.numItems`), and one made from a `<repeat>` or a select of several shows
  nothing, with no message.
- **any other pair.**

What the composite holds is decided at load and not again (D36). Only a value conversion is
checked as the value changes: while a math is not a tuple, `<point extend="$m"/>` is a missing
point, not drawn, with an info (REFERENCES-1.1, DIAGNOSTICS-2.2).

For the allowed pairs the result is x's value as a T. It is linked both ways where the conversion
can be run backward: **[probe]** `<point extend="$v"/>` of a vector is draggable, and dragging it
moves `v`.

Done by #2427 (content fixed at load) and #2436 (content made at run time). #2447 (D36) replaced
#2436's run-time check of the composite with a load-time check of every case:
`W/utils/dast/typeChangeAtLoad.ts`, a pass over the serialized document after sugar and before
the list forms, which records `typeChangeAtLoad` on each `_copy` written as a tag. The table is
`typeChangeRule` in `W/utils/typeChange.js`, applied only to author-written extends and copies.
**A component becomes only what it stands in as** (D69): its adapters' types (`<math
extend="$line"/>`, `<text extend="$ion"/>`, `<text extend="$l"/>` of a label), and no chain past
them; an `<angle>` is a math, made only from a value. **Done by #2672** (closing #2659 and
#478): each chain past an adapter is `e0065` naming the property to write (`$l.slope`,
`$f.formula`), the same in content of a value tag a blank with `w0203`, a `<label>` from a value
`e0065` suggesting `<label>$m</label>`, and a number from a text that isn't a number missing with
`i0053`. **Done by #2705** (closing #2677): a reference
to a composite showing one stand-in is judged (`<number>$cc</number>` showing a line: `w0203`
naming `$cc.slope`); `<number>$t</number>` of `hello` is missing with `i0053`; an angle writes back
to its math; an angle reads a text as a math (D78.3). **Left** (#2707): a composite written in
place in a value tag is not judged.

`<coords>` follows the point group, though it inherits from `<math>`.

Diagnostics:
- **`doenet-e0062`:** an input from a value;
- **`doenet-e0063`:** a container with a `text` (`<p>`, `<li>`) as another tag, suggesting
  `$p.text`;
- **`doenet-e0064`:** a composite that can hold several components. Its reason says why:
  `numToSelect`, any number, or a case, option or iteration holding several. Its
  `noElse` reason is gone since #2458: a part holding nothing gives a missing tag, with info
  **`doenet-i0055`** while no case of a `<conditionalContent>` with no `<else>` is true;
- **`doenet-e0065`:** any other pair;
- **`doenet-e0066`:** different types, suggesting `<T>$x</T>`, for a scalar or a list tag;
- **`doenet-e0067`:** a composite holding a reference to a property whose type isn't decided at
  load; to be replaced by `e0091` at the reference (#2646);
- **`doenet-i0053`:** an info for a value that does not allow the tag (a point from a non-tuple,
  a boolean from a math that is not true or false). The tag is missing (D37, #2458);
- **`doenet-i0054`:** an info for an index that names nothing now (REFERENCES-1.1).

The run-time `e0064` and `e0065` infos from #2436 are gone (#2447).

A linked extend takes the converted value again when it converts. A copy stays as it was made.

Evidence: `T/copying/type_change.test.ts`, `T/copying/type_change_run_time.test.ts`.

Not decided yet (behave as before): content holding a list (written there or by a bare `$l`), a
list or `<group>` written as the tag, internal list forms, and unresolved paths. An index after a
reference to a copy (`$a1[2]` of `<group name="a1" extend="$a"/>`) selects a child of the copy,
not a pick of what it copies, so it is left to run time (compare B26). Since #2518 the rule
decides it: the copy passes the index through if it holds one component, else names nothing.

**Done by #2484** (closing #2440, #2429, #2437; B22, B24, B30): an input written as a related
tag reads its value, so `<point extend="$mi"/>` is `(1, 2)` and dragging it edits `mi`. A boolean
is `1`/`0` as a number or math (`convertBoolean`, which an author's `<number convertBoolean>`
can now be written through). A `<boolean>` from a text reads the word `true`/`false`, and any
other text is missing with `i0053`. A property source is checked against its value as it
changes (`<point extend="$P.x"/>` is missing). `bindValueTo` of a `<subsetOfRealsInput>` works.

**Done by #2542** (closing #2488, #2501):
- `<point extend="$ci"/>` of a `<choiceInput>` is decided again as the selection changes;
- a component in error beside others in what a tag is made from is missing, so the tag is made
  from the rest;
- **a tag that makes its list of values itself** (`<sequence>`, `<sampleRandomNumbers>`,
  `<selectPrimeNumbers>`, `<samplePrimeNumbers>`, `<sampleMultivariateRandomNumber>`,
  `<sortIndices>`) is made only from one component of its own type. Anything else, a property or
  an entry included (`<sequence extend="$s.value"/>`, `$s[1]`), is `doenet-e0071`, which says to
  write the reference bare. A `<conditionalContent>` or `<select>` holding one sequence in each
  part is one sequence, and `<sequence extend="$cc"/>` is `＿` while no case is true.

Known violations:
- **fixed by #2591:** a point, vector or coords made from a property holding a list of values
  (`<point extend="$ci"/>` of a `<choiceInput>`, `$a.submittedResponses` of an `<answer>`,
  `$t.categories` of a `<tally>`) is
  missing while it holds none or several, with info **`doenet-i0061`** (it was `(0, 0)`, or the
  first). A text choice among the choices is `e0065` at load, also while nothing is selected. A
  `<point copy>` of it is decided when it is made (COPIES-1.1);
- **fixed by #2591:** a component in error is dropped from a group's content whenever the content
  changes, not only when the copy is first made;
- **fixed by #2591:** a composite tag (`<repeat>`, `<select>`, `<collect>`, `<sort>`, …) made
  from a property or an entry (`$s.value`, `$l[2]`) is `doenet-e0071` ("a `<repeat>` makes its
  content itself, so it can be made only from another `<repeat>`"); it showed nothing;
- **done by #2670** (#2594 item 2, D48 decision 2): `e0071` for every tag that makes its own
  content, made from anything but the very same tag (`<repeat extend="$n"/>`, `$r[1]`); only from a
  reference that always names the same written tag, not through a branch or a wrapper (D78.1,
  #2676); also
  `<sampleRandomNumbers extend="$s"/>` of a `<selectRandomNumbers>` (closing #1986);
- a tag made from a group whose only content is
  a case that comes to show an error is still `(0, 0)`; a point from a property whose entries'
  type appears only later (an answer's `submittedResponses` with a `<textInput>` response, a
  `<tally>`'s categories that start empty, a `<choiceInput>` whose text choices a `<repeat>`
  makes) was `e0065` after load (DIAGNOSTICS-1.1); **fixed by #2602 and #2603**, it is `e0065` at load; a selection that names
  no choice makes `selectedValues` `[undefined]`, and a point from it gets `i0053` naming
  `undefined`;
- a copy that made nothing could report a different info after a reload (B37). #2447 removed
  the run-time `e0065` of its example; whether two infos can still differ is not checked;
- a `<select>` whose options are all written with `copy` failed to load (B39); fixed by #2468.

Fixed: a type-changed copy keeps its decision through a reload since #2443 (B31). Infos follow
their condition since #2444 (B33). Bare-text cases convert since #2447 (B23).

Cost (Tier 3): a linked extend that follows run-time content is about twice as slow as before
(#2436). #2447 did not recover it. It keeps `typeChangeContent` watching the composite, though
that no longer decides anything. The watching is still needed to:
- make the copy from the one component a case or pick holds, which changes when a case further
  in changes;
- stop two `<conditionalContent>`s extending each other from recursing.

The perf census is unchanged.

Evidence for the related pairs:
- `T/copying/extend_references.test.ts:3200` "extend wraps to match specified type" (math,
  number and coords from a mathInput and a point), and `:6366`;
- `T/copying/list_extend_attributes.test.ts` (#2231).

**Current behavior for unrelated pairs does not need to be reproduced.** Today an unrelated pair
gives a default T, sometimes with a confusing "Invalid children" warning and sometimes with no
warning at all. For example, `<boolean extend="$m"/>` of a math is silently `false`. A
container tag (`<p extend="$m"/>`) just holds the referent. A new core should give the error
instead, and no test should pin today's results. The test named "handle extending or copying
with invalid component type" covers an unrecognized tag name, not an unrelated pair.

Inconsistency within the related pairs: across a type change, a list extend takes the source's
same-named attributes (`hide`, `fixed`, display settings, #2231), but a scalar extend does not
(D19).

### REFERENCES-1.8: a reference inside an extend means what it means in the source, or its counterpart in the extend
An extend is the same component again. A reference inside the extended subtree:
- **to something outside the subtree** means what it means in the source, through any number of
  chained extends;
- **to something inside the subtree** means its counterpart in the extend, as in a copy (COPIES-1.4).

So extend and copy follow one rule for references, and differ only in whether they share state.
For values the two readings agree, since the counterpart is the same component again. They
differ where identity matters, or where the extend changes its own root:
- a `<label for>`, a legend label's `forObject`, an input's `forAnswer` inside the subtree point to
  the extend's own input, object or answer. One that points outside the subtree is dropped, as
  for a reference that names a label (REFERENCES-1.5, #2529);
- a reference to the root's own part sees what the extend gives it: an attribute written on the
  extend (REFERENCES-1.5), a replaced single child (REFERENCES-1.7), an added child (REFERENCES-1.6).

**Known violation, postponed to the cells core** (D43): the JavaScript core keeps every reference
inside an extend bound to the source. It builds an extend's internal references as shadows of the
source's resolved ones (below), and remapping them isn't worth the change there. Fixes that depend
on remapping (#2537 items 2 and 3) wait for the cells core. These examples are its tests; each
shows the current result and the one wanted:

| Document | Today | Wanted |
|---|---|---|
| `<section name="s"><title>Old</title><p>This section: $s.title</p></section>` and `<section extend="$s"><title>New</title></section>` | the extend's paragraph says "Old" | "New" |
| `<group name="g"><textInput name="ti3"/><label name="l3" for="$ti3">M</label></group>` and `<group name="g3" extend="$g"/>` | `g3.l3` labels `g.ti3`, which has two labels; `g3.ti3` has none | `g3.l3` labels `g3.ti3` |
| `<textInput name="t"/><group name="g"><label for="$t">T</label></group>` and `<group extend="$g"/>` | `t` has two labels | the extend's label labels nothing |
| `<repeat name="r" …><textInput name="tr"/><label for="$tr">…</label></repeat>` and `$r[1]` | the label labels no input (#2537 item 3) | the counterpart input, or nothing |
| `<group name="g"><answer name="a">x</answer><mathInput forAnswer="$a"/></group>` and `<group extend="$g"/>` | the extend's input is for `g.a` | the extend's `a` (same state; the link follows the extend) |
| `<graph name="gr"><point name="P"/><legend><label forObject="$P">P</label></legend></graph>` and `<graph extend="$gr"/>` | the extend's legend entry is for `gr.P` | the extend's `P` |

The first is **[probe]**d; the others follow from the code and should be confirmed when the tests
are written.

**[probe]** (a reference to something outside the subtree)
```xml
<section name="A"><number name="n">1</number><group name="g"><p name="p">$n</p></group></section>
<section name="T"><number name="n">2</number><group extend="$A.g" name="ge"/></section>
```
`T.ge.p` is 1, even though `T` has its own `n`.

Evidence:
- `T/copying/extend_references.test.ts`: `:2401` (four levels), `:6408` (three levels), `:2908`,
  and `:3153`/`:3177` "extend repeat";
- `T/copying/external_references.test.ts:409`.

Code: `expandShadowingComposite` (`W/core/CompositeExpander.ts:426`) copies the source's
replacements without resolving them again. When a linked shadow does have to re-resolve and
fails, it falls back to the source's binding (#1805,
`W/core/dependencies/refResolutionDependencies.ts:278`).

### REFERENCES-1.9: an extend is the same thing again; it can't change what a tag makes
An `extend` shares its source's content and state. It can have its own name and can look
different, but it cannot change what the component makes or what its state can hold. Trying to
is an error located on the extend, which shows the error in place of its content. The rest of
the document renders.

- **Allowed on any extend:** a bare extend (the same as `$x`, REFERENCES-1.2), a name, and attributes that
  only change appearance (`hide`, `styleNumber`, display settings, `asList`, `disabled`,
  `fixed`), and a `<label>`, `<shortDescription>` or `<description>` written inside a tag that
  takes one (D71).
- **A container's extend can present more** (D71). A value or an object *is* what it holds, so an
  extend can't change that: children written inside one are an error that suggests a new tag
  (`<math>$m+1</math>`) or `copy`. A container (`<section>`, `<p>`, `<graph>`, `<group>`,
  `<module>`, …) *presents* what it holds: an extend shows the same content again, still linked,
  and may add to it, so `<section extend="$mySec"><title>New Title</title></section>` is the
  same section presented with a new title. Its properties that describe how it presents itself
  (`.title`, `.text`) are the extend's own, as `hide` is; its shared state never differs. The
  line falls there because a value has an equivalent written form (`<math>$m+1</math>`, and
  `<m>$e+1</m>` for an `<m>`, which counts as a value here) and a container doesn't
  (`<section>$mySec</section>` nests a section), so an extend is the only way to get a linked
  container presented differently.
- **Errors** (Tier 2, the list authors are not given):
  - on a tag whose content is made rather than written, an attribute its class declares beyond
    those an extend applies, `doenet-e0056` (on a `pretzel`, only `mode`), and children written
    inside, `doenet-e0057`. The tags are `repeat`, `repeatForSequence`, the `select…` and
    `sample…` tags, `shuffle`, `conditionalContent`, `collect`, `sort`, `sortIndices`,
    `sequence`, `intersection`, `substitute`, `split`, `lorem`, `idx` and `pretzel`;
  - on a `<module>`, a module attribute declared in its `<moduleAttributes>`, `doenet-e0060`;
  - on a `<choiceInput>`, choices written inside, `doenet-e0058`, and `shuffleOrder`,
    `doenet-e0059`;
  - any extend of `case`, `else` or `option`, `doenet-e0061`, including a bare `$c` (REFERENCES-1.2's one
    exception). `<case copy="$c"/>` still works;
  - on an `<answer>` (D32, done by #2603): an attribute that decides what it records or how it
    grades (`type`, `weight`, `handGraded`, `matchPartial`, `maxNumAttempts`, `creditByAttempt`,
    the comparison and choice attributes, …) is `doenet-e0083`, and anything written inside but
    a `<label>`, `<shortDescription>` or `<description>` (an input, an `<award>`, text the sugar
    would read) is `doenet-e0084`. An appearance attribute (`showCorrectness`, `submitLabel`, …) is
    allowed, and `<answer copy>` makes an answer of its own, which may add anything.

  ```xml
  <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
  <answer extend="$a" weight="2"/>                 <!-- error: weight changes how it grades -->
  <answer extend="$a"><award><when>$mi = y</when></award></answer>  <!-- error -->
  <answer extend="$a" showCorrectness="false"/>    <!-- allowed -->
  ```
- **The message** names the tag, what it makes, why an extend can't change it, and what to write
  instead, citing the reference: "A `<repeat>` makes its content from `for`. An `extend` shows
  the same content as `$r2`, so it can't change `for`. To show the content of `$r2` again, remove
  `for`. To make a new `<repeat>` with a different `for`, use `copy`."
- **Still warnings:** `doenet-w0168` and `doenet-w0169` remain for composites and lists outside
  the list above. **An attribute a module neither has nor declares** is `e0004` in every form
  since #2726 (DIAGNOSTICS-2.8 wins over the earlier warning): a module has no `displayDigits`, so it can't
  take effect there.
- **Done by #2672** (closing #2668; D71): children inside an extend of a value or an object are
  `e0057`, suggesting `<math>$m+1</math>` for a value, a `<boolean>` joining them with `and`/`or`,
  and `copy` for an object or an input (`<point copy="$P">(3,4)</point>`); a container's, a list's or a `<spreadsheet>`'s extend (D71 item 8: the original stays recognizably present as parts; a list's shared entries then its own)
  takes children. #2705 fixed the double report, the forms for `<slider>`
  and `<isNumber>`, and the quoting. On a `copy`, a value's or object's children replace its
  content (D78.2, COPIES-1.1).
- **A reference to an errored extend** (`$e`, `<repeat copy="$e"/>`) shows the error again and
  reports it again at its own location.
- **Through a composite** (done by #2642): an extend of a `<conditionalContent>` holding the
  tag in every case, or of a one-pick `<select>` holding it (`<answer extend="$cc" weight="2"/>`,
  a `<choiceInput>`'s `e0058`/`e0059`), gets the same errors, as one through a `<group>` did.
  `<answer copyWithState="$a">` with an `<award>` added is allowed (COPIES-1.2): it is its own
  answer starting from a snapshot (COPIES-1.2), as `copy` makes one; pinned by a test (#2642).

Evidence: `T/copying/extend_cannot_change_content.test.ts` (91 tests, #2409): bare, named and
appearance-only extends of 18 tags, display settings taking effect, a named extend reaching
inside, one error test per banned attribute and kind of child, `module`, `choiceInput`,
`case`/`else`/`option`, an extended `group` holding a repeat.

Code: `extendChangesContentErrors` and `attributesAnExtendApplies` in
`W/components/abstract/Copy.js`. The parser's `conditionalContent` and `repeat` sugar skips an
element written with `extend`, which fixed B12.

**Done by #2542** (closing #2217, #2211, #2216; D4, B5): `condition` on a copy of a
`<conditionalContent>` written without `<case>` becomes the condition of the case the sugar made
(beside written cases it is ignored with `w0079`, as on the tag written whole); a copy that writes
`valueName` or `indexName` gets aliases for each name; `replacement` on a copy of a `<substitute>`
is read with its `type`. **Fixed by #2591:** `<substitute copy="$t" type="math">` of a text
substitute (and the reverse) loads and substitutes, and a substitute with no `match` passes a
written value to its child. **Decided** (D48 decision 1): a child written in a copy of a repeat
doesn't see the source's `valueName` or `indexName` (NAMES-1.5); the copy writes its own, which
overrides the source's as any attribute written on a copy does.
**[probe]** at `894d3ea`, #2218 and the copy half of #2215 look fixed. #2219
(`styleNumber` on an extend of `<intersection>`) was fixed by #2426.

### REFERENCES-1.10: what an extend holds is reached through the extend's own name; a reference with no name makes no names
- **Through a name.** With `<p name="e" extend="$p"/>`, `$e.t` reaches e's own counterpart of
  p's `t`, which is linked to it.
- **Without a name.** A reference with no name of its own adds no names to the document, as a
  reference never does. That stays true when the path goes through an ancestor, so the
  ancestor's name does not help:

  ```xml
  <p name="p"><text name="t">hi</text></p>
  <section name="sec1">$p</section>
  <section name="sec2"><group name="g">$p</group></section>
  ```

  | Reference | Result |
  |---|---|
  | `$sec1.p`, `$sec1.t` | do not resolve: the bare `$p` brings neither p's name nor t's into `sec1` |
  | `$sec2.g.p`, `$sec2.g.t` | do not resolve, for the same reason |

  Evidence: `T/copying/extend_references.test.ts:6549` "reference inside composite adds to index
  resolution but not names". That test also asserts that `$sec2.g[1].t` reaches `t` by its
  position in the group. That part changes under D27, which decides that an index never selects
  a child of a group (#2518).

To reach into a reference, name it: `<p extend="$p" name="e"/>`, then `$e.t`.

**List extends (fixed by #2393).** `$e.h` reaches e's counterpart of `h` for
`<mathList name="e" extend="$l"/>` of `<mathList name="l"><math name="h">x</math> 2</mathList>`,
as `$E.h` does for `<p name="E" extend="$P"/>` of `<p name="P"><math name="h">x</math></p>`.
Before #2393 a linked list extend had no children of its own to name (defect B10, #2376). This
holds for every authored list, an extend of an extend (`$e2.h`), a reference written before the
extend, and a list inside an extended component (`$Pe.Q.h` of `<p name="Pe" extend="$P2"/>`, where
`P2` holds a `<mathList name="Q">` with a `<math name="h">`). `$e.l` still names
nothing (NAMES-1.4).
Evidence: `T/tagSpecific/listcomponentvaluelists.test.ts:753`, `:843`, `:934`, `:995`, `:1040`.

Other tests: `:1626`, `:1837`, `:6408`, `:5773`.

### REFERENCES-2.3: an extend shares state, not identity
A bare `$P` stands for P as a click target. A *named* extend or copy is a component of its own:
- a trigger on `$P` fires only for clicks on P;
- a trigger on `$Q`, where Q extends P, fires only for clicks on Q;
- a click on a copy fires neither.

Evidence:
- `T/tagSpecific/clickTarget.test.ts:165` "a bare reference to a click target is a click target,
  but an extension is not";
- **[probe]** for points.

Gap: no test of a named extend of a point as its own target.

### REFERENCES-2.4: an extend follows the source's definition; an extend of a property takes its value
- `<math extend="$m" simplify="none"/>` of `<math simplify>x+x</math>` gives `x+x`. The extend
  re-reads m's children with its own `simplify`.
- `<math extend="$m.value" simplify="none"/>` gives `2x` (`T/tagSpecific/math.test.ts:2759`).
- `splitSymbols` likewise re-parses (`:3140`).

This is defensible: an extend means "same definition, my attributes", and a property means
"that value". The cost is that it pins exactly which state is shared: the unnormalized children,
not the visible value. A rewrite has to decide which inputs an extend shares. The rule worth
keeping is "attributes that control how the content is read apply to the extend's reading of
the same content".

---

## Nesting: the rules compose

When references are chained, each link follows its own rule:
- **an `extend`** keeps the meaning its source's references already have (REFERENCES-1.8);
- **a `copy` or `copyWithState`** pastes the source's DoenetML, and keeps what its names meant
  there too (COPIES-1.6, #2397).

The example below chains extends and copies of one group. The group holds a paragraph that
shows `$n`, and every section except F has its own number named `n`.

```xml
<section name="A">
  <number name="n">1</number>
  <group name="g"><p name="p">n is $n</p></group>
</section>

<section name="B"><number name="n">2</number> <group name="gB" extend="$A.g"/></section>
<section name="C"><number name="n">3</number> <group name="gC" extend="$B.gB"/></section>
<section name="D"><number name="n">4</number> <group name="gD" copy="$C.gC"/></section>
<section name="E"><number name="n">5</number> <group name="gE" copy="$D.gD"/></section>
<section name="F">                            <group name="gF" copy="$E.gE"/></section>
<section name="G"><number name="n">6</number> <group name="gG" extend="$E.gE"/></section>
```

Each group's paragraph shows (**[probe]** on main at `a53fbb9`, after #2400):

| Paragraph | Shows | Why |
|---|---|---|
| `A.g.p` | n is 1 | the original; its `$n` is A's `n` |
| `B.gB.p` | n is 1 | `gB` extends `g`, so its `$n` still means A's `n`, though B has its own `n` |
| `C.gC.p` | n is 1 | an extend of an extend: still A's `n` |
| `D.gD.p` | n is 1 | `gD` copies `gC`, which stands for `g` (COPIES-2.1). Its `$n` keeps A's `n` (COPIES-1.6). Before #2397 it found D's `n` (4), and between #2397 and #2400 C's (3), where the extend `gC` is written (B14) |
| `E.gE.p` | n is 1 | a copy of a copy keeps what `$n` meant in `gD`. Before #2397, 5 |
| `F.gF.p` | n is 1 | the same. Before #2397 it was empty: from F, which has no `n`, the `n`s in A to E and G were equally near |
| `G.gG.p` | n is 1 | `gG` extends the copy `gE`, so it keeps what `$n` means in `gE`. Before #2397, 5 |

The same holds for a reference in an attribute written on a copy (NAMES-1.5):

```xml
<section name="T">
  <number name="m">-3</number>
  <graph name="G1"/>
  <graph name="G2" copy="$G1" xMin="$m"/>     <!-- xMin -3: T's m -->
</section>
<section name="U">
  <number name="m">-5</number>
  <graph name="G3" extend="$T.G2"/>            <!-- xMin -3: keeps G2's meaning of $m -->
  <graph name="G4" copy="$T.G2"/>              <!-- xMin -3: keeps G2's meaning of $m (-5 before #2397) -->
</section>
```

**[probe]** confirms the three values. The test is `extend_references.test.ts:7759`, updated by
#2397.

Coverage of nesting is thin. `copy_keeps_referents.test.ts` (#2397, #2400) now covers copy
chains at depths 1–3, capture inside copied content, a copy of repeat-iteration content
(`copy="$r[2].p"`), chains that mix extends and copies such as the one above, and copies of
direct extends of content-making tags. These cases still have no tests:
- live references at depth 3 through extends;
- modules nested three deep.

Privacy of names inside a copy (NAMES-1.4) is tested since #2367.

See [testing-principles.md](testing-principles.md) §4 for a sweep that runs every component
through extend and copy at depths 1–3.

---

## Tier 3: tests that pin incidental behavior (names, references and copies)

| Test | Why it is incidental |
|---|---|
| `_ref` versus full-component assertions in `extend_parity.test.ts` and `extend_references.test.ts` (#2233) | Which internal kind a reference becomes. Keep the "same text, same `fixed`" half |
| `copy_of_extend.test.ts:150-280`, the #2199 repros (`essentialVarName` for vector `tail2`, ray `direction2`) | Load-without-crashing checks of an internal naming quirk. Keep "a copy of an extend of a ray loads" |
| `copy_of_extend.test.ts` `bothWays` toggle (expression attributes on and off) | Proves two internal representations agree. Keep the expected values; drop the toggle |
| `unlinked_copy_reload.test.ts:84` "holds nothing when no copy's source changed" | A saved-state size optimization |
| `unlinked_copy_reload.test.ts:229-421` (`stateId` type matching across cases) | Follows from positional `stateId`s |
| `module.test.ts:1474`, `:1505` (module attributes named `constructor`, `toString`, `link`) | Robustness against prototype maps and `_copy` attribute collisions |
| `utils/copy.test.ts` (whole file) | Unit test of an internal fallback. Keep one integration test of "a reference to a point in its own label shows its value" |
| `warningsInfos.test.ts` w0168/w0169 exemptions for `_copy`'s own attributes | Artifacts of the `_copy` encoding |
| `circularReferences.test.ts:27-67` `rejects.toThrow` | Pins "the document fails to load" as the failure mode (DIAGNOSTICS-2.5) |

## The critical tests for names, references and copies

A new core should pass these before anything else in this area:
- `T/copying/extend_parity.test.ts` (REFERENCES-1.2)
- `T/copying/attribute_values.test.ts:33`, `:72` (REFERENCES-1.5)
- `T/copying/extend_references.test.ts`:
  - `:3200` (REFERENCES-2.2);
  - `:3266-4609`, the added-children tests (REFERENCES-1.6);
  - `:2401`, `:6408` (REFERENCES-1.8, NAMES-1.3);
  - `:7583-7790` (NAMES-1.5).
- `T/copying/unlinked copy.test.ts`:
  - `:285`, `:981`, `:1056`, `:1118` (COPIES-1.1, COPIES-1.4);
  - `:2112-2312` (COPIES-1.2);
  - `:1689` (COPIES-1.5);
  - `:2406`, `:2504` (COPIES-2.1, REFERENCES-2.5).
- `T/copying/copy_of_extend.test.ts` (COPIES-2.1), minus the Tier 3 items above
- `T/copying/unlinked_copy_reload.test.ts:20` (COPIES-1.2 through reload)
- `T/copying/external_references.test.ts` (NAMES-1.6)
- `T/tagSpecific/module.test.ts:68`, `:539`, `:1715-1930` (modules)
- `RS/resolve.test.rs`, `RS/build_resolver.test.rs` (NAMES-1.2, NAMES-1.4)
