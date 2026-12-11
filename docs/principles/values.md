# Values

What a reference becomes where a value is read (in a `<math>`, a `<text>`, a condition), and
what a reference shows when it has nothing to read.

Part of the [DoenetML principles](README.md). `VALUES-1.n` are Tier 1, author guarantees;
`VALUES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### VALUES-1.1: a reference where a value is read acts as that value written there
A reference inside `<math>`, `<number>`, `<text>`, `<boolean>`, an operator or an attribute acts
as the referent's current value written there, converted to the type the parent wants. In a
`<p>` it shows the value. Below, `n` is `<number name="n">5</number>`.

| Written | Means |
|---|---|
| `<text>$n</text>` | `"5"` |
| `<math>$n</math>` | n as math |
| `<number>$q</number>` of a non-numeric math | `NaN` |
| `<boolean>$P = (1,2)</boolean>` | compares the coordinates |

Evidence:
- `T/copying/value_references.test.ts`: `:149` "stands in as the type its parent accepts",
  `:815`, `:1721`;
- `T/copying/drawn_value_references.test.ts:88`, `:136`.

Code:
- `W/utils/valueReference.ts:97` `planValueReference`;
- `W/utils/dast/valueReferences.ts:81`;
- `W/components/abstract/Copy.js:2646`.

A text read as math is parsed in its own notation when that is known (`isLatex` written, or a
`.latex` property), and otherwise, as proposed in D34, in the reader's: today `<math format="latex">`
does not reach a `<text>` (#2408).

Whether a reference becomes a value reference or a full copy is decided by hard-coded lists:
- only number, math, text and boolean values become value references;
- `<graph>`, inputs, `slider`, `matrixInput` and `fractionInput` keep copies;
- points always copy.

The visible consequences are:
- **`<collect>`** finds `$n` written in a `<p>` but not `$n` written inside a `<math>`
  (`T/copying/value_references.test.ts:987`; #2140 changed this).
- **A reference to an input is its value only when the input is named directly.** `$repeat[1]`
  gives a `mathInput`, while `$repeat[1].mi` gives a math
  (`T/copying/extend_references.test.ts:6172`, `:6209`).

The rule authors should be given is:

> A reference is its value where its parent reads or draws a value, and the referent itself
> where its parent takes components (graph, inputs, collect).

The `<collect>` case does not fit that rule yet (D11).

### VALUES-2.1: number display follows a reference that is the whole content, not one inside an expression
These show the referent's `displayDigits` and related settings, unless they set their own:
- `<number>$n</number>`, `<math>$n</math>` and `<text>$n</text>`;
- `$n` in a `<p>`;
- `<math>$Q.x</math>`.

`$n+1` and `($n,1)` use the enclosing component's settings:
- **[probe]** with `n` at `displayDigits="5"`, `<math>$n</math>` shows `5.1235` and
  `<math>($n,1)</math>` shows `(5.12, 1)`.

Evidence:
- `T/copying/value_references.test.ts`:
  - `:119` "display settings follow a direct reference, not an operand, and yield to the
    parent's own";
  - `:900`, `:2448`.
- `T/tagSpecific/math.test.ts:4637`.
- #563 for lists: `numberlist`, `mathlist`, `pointlist`, `vectorlist`, `intervallist`.

Code: `W/utils/numberDisplay.js:250`, the "a sole child passes its formatting up" rule.

Whether formatting should pass through arithmetic was left open in #2127 (D19).

### VALUES-1.2: a reference to one thing that isn't there is missing, and shows as a blank
A reference can name nothing *at the moment*: an index past the end of a list that can grow, an
index from an input, `selectedIndex` before a choice is made, `$ans.submittedResponse` before a
submission. Such a reference is *missing*. Any component can be missing, and a tag whose source is
missing is missing too (REFERENCES-1.1). A reference the DoenetML proves can never name anything (a typo,
a property the component doesn't have, an index into a group of several) is not missing but an
error at load (DIAGNOSTICS-2.7, DIAGNOSTICS-2.1).
- **(Tier 1)** A reference to one thing (a name, an index, a property, an iteration or a pick)
  gives that thing, or a missing value. A reference to a collection (a list, a repeat, a collect)
  or to a `<group>` gives its members, possibly none. That is the only way a reference shows
  nothing (D73): an empty `<group>`, an empty case that is shown, and a `<conditionalContent>`
  with no case shown say nothing is there, by reference as where they are written. A tag made
  from one (`<math extend="$cc"/>`) is still missing, since a tag needs one component.
- **(Tier 1)** Missing shows as `＿` inline, and is not drawn in a graph: a missing point can't
  be dragged. `$ans.submittedResponse` is `＿` until a submission.
- **(Tier 1, answers depend on it)** A missing value never equals anything: another missing
  value, a blank input, or a value. Two missing values give no credit.
- **(Tier 2)** In an operator a missing operand is a blank, as `<math>$a + 1</math>` gives
  `＿ + 1`. `<sum>$l[5] 3</sum>` is missing. A missing number shows `＿`, and `NaN` is kept for a
  computation that has no value.
- **(Tier 2)** `hide` still hides it: a hidden referent stays hidden (VALUES-2.2), and
  `<math extend="$l[$i]" hide/>` shows nothing while `$i` is past the end of `l`.
- **(Tier 2)** It behaves the same in a repeat and a group as at the document level.
- **(Tier 2)** A reference to a component in error is missing too: `$m` of an `m` shown as an
  error is `＿`, with no diagnostic of its own (DIAGNOSTICS-2.5, #2449).

Evidence: `T/copying/value_references.test.ts`, the "references with nothing to read" describe:
- `:2133`, `:2275`, `:2358`, `:2513`, `:2556`, `:2671`;
- and the responses section at `:2764`.

**Done by #2458** (closing #2456). How the rules land:
- **Operators** (as revised by the type rule below, done by #2543): a numeric operator with a
  missing number operand among numbers is `＿` (`<sum>$l[5] 3</sum>` of a `<numberList>`, a
  `<mean>` of a list with a blank entry); with a math operand, or a missing operand of no type,
  the blank takes part (`<sum>$nothing 3</sum>` is `＿ + 3`, a `<sum>` of a `<mathList>` is
  `1 + ＿ + 3`). `<count>` counts a missing operand. A blank operand of a boolean operator is not
  true, and a comparison with one is `false`, `≠` (`not =`) `true` (D88, done by #2815; it was
  missing under D70).
- **`<text>` and `<label>`** read a missing child as `＿`: `<text>x $tl[5] y</text>` is `x ＿ y`.
  A `<text>` reads its children's values and ignores their `hide`, so a hidden missing child is a
  blank in it too. A `<label>` honours its children's `hide`, as a `<p>` does.
- **Answers:** a missing component, or a reference to one, is recorded as one blank math and
  counted as one response, wherever it is.
- **Collections:** `$r`, `$r.y`, a list, and an array property (`$ci.selectedValues`,
  `$f.minima`) give their members, possibly none. A bare `$g` shows what the group holds, but a
  property after a group of several names nothing (LISTS-2.4, D41).

Since DIAGNOSTICS-2.7 (**done by #2855**), `$nothing` in the examples below, a name no component has, is an
error at load (`e0104`); they hold for a reference that names nothing for now, such as an index
past the end from a value (`$l[$i]`).

**Known violations and open questions:**
- **A component whose content holds a missing child is missing (decided, D40; #2461).** A
  component whose value is made from its children (`<number>`, `<integer>`, `<boolean>`,
  `<function>`, the shapes, an award's condition) is missing when a child it reads is missing:
  `<number>$nothing</number>` is `＿`, not `NaN`, and an award whose condition is missing gives
  no credit. Two exceptions: in a `<math>` and a `<text>` the blank takes part
  (`<math>$a + 1</math>` is `＿ + 1`, `<text>x $nothing y</text>` is `x ＿ y`), and a container
  shows the blank inline. In a list a missing entry is a blank entry:
  `<mathList>$l[5] 2</mathList>` is `＿, 2`.

  **Done by #2514** for components that aren't lists. `<number>`, `<integer>`, `<boolean>` (and
  `<when>`, `<matchesPattern>`, `<hasSameFactoring>`; no longer since #2815, D88: a boolean is
  never blank), `<function>` and the shapes set `missingWhenContentMissing` (`BaseComponent`; `contentMissing` and `valueMissing` in
  `W/utils/missing.ts`). Such a component is missing when it has a missing child and nothing else
  but blank text, labels and descriptions. `<math>` gets `contentMissing` only, so a `<number>`
  or `<function>` of such a math is missing. Operators and `<piecewiseFunction>` opt out. An
  expression is decided by the type rule below: `<number>$nothing + 1</number>` is `＿` since
  #2543.
  - It can be missing for a while: `<number>$l[$i]</number>` comes back once `i` names an entry,
    and the renderer switches to the blank and back (`canBecomeMissing`, `drawnMissing`).
  - What is made from it follows it (D37): a tag of another type around it, a property tag of it
    (`<number extend="$n.value"/>`), and its adapter. An unlinked `copy` made while it is missing
    is missing for good, and a reload keeps that (`madeFrom.madeMissing`).

  **Done by #2524 for lists** (closing the list part of #2461): in an authored list, a child
  reference that names nothing, one past the end of a list, or `$nothing` is a blank entry
  (`entriesMissing` in `AuthoredValueList`), and so is a child that is itself missing.
  - A reference to a blank entry is missing (`<number>$a[1]</number>`, `$a = $a`), also through a
    run-time path (`$r[1].a[1]`); a tag of one is missing while it is; an unlinked copy made
    while it is blank is missing for good, also after a reload, and one made before keeps the
    value it was made with.
  - A blank point or vector is missing, drawn as a blank, not `(0, 0)`. It takes no write and no
    action.
  - A shape made from a missing point is missing (`missingWhenEntriesMissing`: a polyline's,
    polygon's and their kin's `vertices`, a curve's and circle's `through`, a line's `through`,
    a line segment's `endpoints`, an angle's `through`), and so are a `<function>` through one
    and a `<bestFitLine>` fit to one (before, the blank was skipped). Skipping it would hide that a
    blank was involved, which is what the type rule's propagation avoids (below).
  - A property a list computes from each entry (`$pl.y`, `$pl.xs`) is `＿` for a blank entry.
  - A list tag over an index that names nothing holds one blank entry, even where a valid index
    would name a row (`<vectorList extend="$c.controlVectors[$m]"/>`), except with
    `removeEmptyArrayEntries`.
  - A `<collect>`, `<sort>` or `<shuffle>` of a list keeps its blank entries.

  **Done by #2543** (closing #2516 and the list items of #2460; #2525 items 1, 5 and the list part
  of 4): a list's `text` and `latex` show a blank entry as `＿` (`$nl.text` is `1, ＿, 3`),
  `matrixSize` of a blank entry is `＿`, a `<math>` list child whose content is only missing
  references is a blank entry, a list of a property of every entry (`$pl.y`) marks its blank
  entries, and a `<math>` reading a child missing for a while is `＿`, not `NaN`. `valueMissing`
  no longer marks the parent's rendered children on every keystroke.

  **Known violations:**
  - **fixed by #2595** (closing #2544): an entry of a repeat's list form of numbers is missing
    where the composite is (`<repeatForSequence …><number>$l[$i] + 1</number></repeatForSequence>`
    shows `11, 21, ＿` in both forms; it was `NaN` as a list). **Fixed by #2650** (closing
    #2596): a numeric `<evaluate>` in a repeat's list form of maths is `＿` where the composite
    is, and `<number>$i + $nothing</number>` in a repeat is `＿`, as outside one;
  - **fixed by #2565** (closing #2525): a `<sort>` keeps a child reference that names nothing,
    placed last (`<sort>$l[5] 3 1</sort>` is `1, 3, ＿`), and a `<ray>`, a `<circle>`'s,
    `<regularPolygon>`'s or `<rectangle>`'s center and a `<parabola>`'s vertex that is a reference
    naming nothing make the shape missing. **Fixed by #2650:** `<ray through="(1,2) $nothing"/>` is
    missing, and a circle centered at a property of a missing circle is missing;
  - **fixed by #2595:** a point or vector whose content is only a reference that names nothing,
    or a blank entry of a `<pointList>`, is missing and not drawn (`<point>$pl[$i]</point>` past
    the end, `<point>$nothing</point>`, `<vector displacement="$pl[2]"/>`). It reads whether the
    references name anything, not whether their sources are missing, so a point and a vector
    defined from each other make no cycle. An unlinked `copy` made while such a point is missing
    stays missing (COPIES-1.1).
  - **A point or vector is missing only when a coordinate it uses is missing** (decided, D49).
    Its value takes `x`/`y` first, then `coords`, then the content, coordinate by coordinate
    (**[probe]**: `<point x="3" y="4">(5,6)</point>` is `(3, 4)`, `<point x="3">(5,6)</point>`
    is `(3, 6)`). So `<point x="3" y="4">$nothing</point>` is the point `(3, 4)`, and
    `<point x="3">$nothing</point>` is missing, its `y` coming from the content. Content the
    attributes override entirely is unused, with a warning that says so. **Done by #2650:**
    `<point x="3" y="4">$nothing</point>` is `(3, 4)`; content the attributes override entirely
    is **`doenet-w0202`** at load, and a written `coords` or `displacement` now comes before the
    content whatever form it takes; a point holding a value reference to a list entry past the end
    or blank, or to a missing point (`<point>$ml[3]</point>`, `<point>$Q</point>`), is missing;
    a vector whose `head` or `tail` names nothing is missing while it uses it. **Fixed by #2730:** a
    vector takes the point's order (D67), a written `xs` ranks with `coords`, and `<latex>` of a
    missing child is `＿`. **Left** for the cells core: a whole reference to a vector missing by
    its endpoints doesn't make a point missing (the point–vector cycle). Content of unknown size
    beside `x` (D49 decision 3): #2737.
- **`null` is never shown, and a `NaN` from a missing input is missing (decided, D40; #2460).**
  `null` or `undefined` never reaches what an author sees. Where `null` means "no value", the
  value is missing (`＿`); #2483's opt-in for `maxNumber` becomes the rule for every such
  attribute. A `NaN` caused by a missing or blank input is missing too: `<median>` of a blank and
  `<clampNumber>` of nothing are `＿`. Only a computation on present inputs that has no value
  stays `NaN`.

  **Why missing propagates:** a blank is almost never what the author intended, or, when it is,
  it is a temporary state until a reader enters something. So a result computed from a blank
  shows that a blank was involved, rather than hiding it behind a value. That is why the rule
  holds whatever the other operands are: `0 × ＿` is `＿`, not `0`. Logic is the exception
  (D88): a boolean is true or false, never blank.

  **The type of the result decides, so a function is not a separate case.** A blank takes part
  in a math, which can hold it, and makes missing a number, which can't:
  - `<math>$nothing + 1</math>` is `＿ + 1`, and so is a symbolic function evaluated at a blank
    (`f(＿)`, `1 + ＿` for `f` = `1+u`);
  - `<number>$nothing + 1</number>` is `＿`, and so is a numeric function evaluated at a blank,
    whether by `<evaluate>`, `$$f($nothing)` or an input not yet submitted;
  - the same holds for a list operator over a blank entry: a math `<sum>` gives `1 + ＿ + 3`, a
    number `<sum>` or `<mean>` gives `＿`;
  - **a boolean is true or false, never blank** (D88, December 2026, reversing D70 back to D40's
    rule): a comparison with a blank operand is `false`, since a blank equals nothing
    (`＿ = 1` is `false`, `not (＿ = 1)` is `true`); `≠` is `not =`, so `＿ != 1` is `true` (D88
    item 9); an empty text is the empty string, not a blank, and equals itself (D88 item 10), and a blank operand of a boolean operator is
    not true (`not ＿` is `true`, `＿ and true` is `false`, `＿ or true` is `true`). An answer
    with nothing entered earns no credit (unless `matchBlanks`); otherwise an award credits
    exactly when its condition is true (D88 item 2). `<isBlank>`/`isblank()` asks whether
    something is blank (#2782).

  **Done by #2543** (closing #2460): a `<number>` is missing while its value is a `NaN` and a child
  is a missing input; numeric operators, `<median>`, `<clampNumber>` and `<wrapNumberPeriodic>`
  follow; `<evaluate>` and `$$f` follow how the function is evaluated (`symbolic="false"` or
  `forceNumeric` gives `＿`; symbolic gives `1 + ＿`); `not`, `and`, `or` and the boolean operators
  are missing for a missing operand (reversed by D88, #2815: the operand is not true); tests (`<isNumber>`, `<matchesPattern>`,
  `<hasSameFactoring>`) stay false, as comparisons do. `null` is never shown: #2483's
  `nullIsMissing` is the rule for every variable, and a regression test references every public
  property of every type and checks that no text or renderer value holds `null`, `undefined` or
  `[object`.

  **Known violations:**
  - **fixed by #2595:** a tag of a property follows it back to `null`: with `<image
    aspectRatio="2">` and its bound input cleared, `<math extend="$im.aspectRatio"/>`, `<text>`
    of it and a `<number>` computed from it are `＿` (they read `NaN`). An unlinked `copy` made
    while the property had a value keeps it;
  - **fixed by #2572** (closing #2545): `$slider.items` is a `<numberList>` or `<textList>`, and
    `$P.scales` and `$sort.sortByComponent` are not properties (`w0104`); decided (D67 decision 8,
    #2581 item 4): a slider given by `from`/`to`/`step` lists the values it steps through, and
    `$slider.items[2]` takes an index (it is `w0100` today, #2581 item 5).
- **`<angle/>` with no measure is blank (decided, D40; #2324).** An angle whose measure nothing
  gives or determines (bare, one or two `through` points, one line) has a blank measure and draws
  nothing, not a right angle. 0.7 documents are not converted (the changeset says to add
  `radians="pi/2"`). **Done by #2543.**
- a bare reference to a name in a branch that isn't active is a blank whatever it names, so
  `<indexOf target="$cc.shown">` of a `<numberList>` in that case has one blank target.
- a bare text child of `<considerAsResponses>` beside a component throws (as before #2458).

Before #2458, what it looked like depended on the parent and on the spelling (**[probe]**):

| Where | Shows |
|---|---|
| `<p>[$l[5]]</p>` | `[]` |
| `<p>[<number extend="$l[5]"/>]</p>` | `[NaN]` |
| `<math>` | `＿` |
| `<number>` | `NaN` |
| `<text>` | `""` |
| `<p>[$P.xs[3]]</p>` | `[]` |
| `<p>[$pl.xs[3]]</p>` | `[＿, ＿]` |
| `<sum>$l[5] 3</sum>` | `3` |

How a missing reference is reported follows NAMES-1.3 since #2410, #2431 and #2432:
`$n.value[1]`, `$ms[1]` (of `<math name="ms">5</math>`) and `$pl[2].coords[1]` (of a
`<pointList>`) name nothing (the last is the first coordinate under D80, done by #2844); since #2458 they are missing and
show `＿`. An index into a scalar entry of a
list still gives `＿` (B34, #2438). A property with no value, such as `$c.maxNumber` with no
limit, is missing (`＿`) since #2483 (closing #2416); since #2543 that holds for every variable
holding `null`. **Fixed by #2514
(closing #2487):** a tag of a property entry with no value is missing while it has none
(`<number extend="$P.z"/>` of a point in the plane, `$f.minimumValue1`, `$ci.selectedValue`
before a choice, `$ans.submittedResponse` before a submission, a spreadsheet cell it doesn't
have). A reference naming one thing that makes nothing is `＿` in a `<text>`, `<math>` or
`<boolean>` (`<text>$c.maxNumber</text>`, `$r[3]`), as is a property no member of a collection
has (`$terms.maths`, `$cc.notThere`), in a `<p>` too. A whole array (`$f.minima`) is still a
list, possibly empty.

**A property the source doesn't have** is a mistake in what the author wrote, so it is warning
`doenet-w0104` (DIAGNOSTICS-2.2), bare or on a tag, and the reference is missing (D37). Since #2447 it is
an error on a tag, which D37 reversed (#2458). Examples: `$n.nonexistent`,
`$$f.x(2)`, and `$cc.notThere`. It is decided in this order:
1. **A name first.** `.notThere` is a property only if no component of the document has that
   name (#2447's `pathStartsWithProperty`).
2. **Then the type's properties, not the value.** It is a mistake only if the referent's type has
   no property of that name (`__prop_name_not_found` in `W/components/abstract/Copy.js`). A
   property the type has, but with no value now, stays missing with no warning: `$P.z` of a 2D
   point, `$c.maxNumber` with no limit (above).
3. **For a conditional or a one-pick chooser, everything its cases or options can be** (LISTS-2.3; a
   wrapper of several takes no property, LISTS-2.4). `$cc.value` is fine when every case holds one
   math. (A collection's own properties don't reach its items, D59.)
   **It warns, decided at load, if any component the composite can hold lacks the property**,
   and each component that lacks it contributes a blank `＿` (decided, D40; #2452). A property
   none has is `w0104`, as before. **Done by #2547** for a select and a conditional whose options
   or cases each hold one component (`doenet-w0192`), and by #2565 for repeats.

Decided with D22 (#2434 item 1). **Done by #2451** (closing #2450), including after names
(`$x.nonexistent`) and after an index (`$s[1].nonexistent`, `$r[1].nonexistent`). On a tag it
is, since #2458 (D37), the same warning as the bare form, and the tag is missing.

For example, nothing is named `x`, so `$cc1.x` of a case holding a math, a text and a number
warns (the text and number have no `x`) and shows the math's `x` beside two blanks.

Before #2458 that table held, a bare reference to one thing that isn't there showed nothing
(`a $l[5] b` was `a  b`), and `<sum>` left a missing operand out.

### VALUES-2.2: `hide` and `fixed` don't pass through where a value is read
These are hidden with their referent:
- `$t` in a `<p>`;
- `<number extend="$n"/>`;
- named extends.

A reference to a graphical component whose value is a math or a text, in a value position
(a `<label>`, `<text>`, `<m>`, `<math>`, `<number>`, a value list), reads that value, not a copy
of the component with its label (done by #2645): `<text>$P</text>` shows the coordinates, and a
point in its own label through an extend loads. In a `<label>`, which leaves out what is hidden,
it is hidden with the point.

Every value position ignores `hide`. This covers a reference used *inside* `<math>`, `<text>`
or an operator, and a hidden child written there directly: hiding part of an expression is
meaningless. Only drawn content, such as a `<p>`, leaves hidden items out. A `fixed` parent does not fix the referent it reads. The
statement to give is: "`hide` applies to what is drawn; a value inside an expression is not
drawn on its own".

Evidence:
- `T/copying/value_references.test.ts:268` "a hidden referent does not hide the reference", and
  `:226`;
- **[probe]**, with `n` a hidden number 5:

  | Written | Shows |
  |---|---|
  | `<text>[$n]</text>` | `[5]` |
  | `<math>$n+1</math>` | `5 + 1` |
  | `<math><number hide>5</number>+1</math>` | `5 + 1` |
  | `<math><group><number hide>5</number><number>2</number></group></math>` | `5 * 2` |
  | `<sum><number hide>5</number><number>2</number></sum>` | `7` |
  | `<text><text hide>a</text>b</text>` | `ab` |
  | `<p><text hide>a</text>b</p>` | `b`: drawn content leaves the hidden item out |

- For a list with a hidden entry, `<math>$l</math>` and `<text>$l</text>` include it (D29).

---

## Tier 3: tests that pin incidental behavior (properties, values, attributes, types)

- **Census and structure assertions.**
  - `T/copying/value_references.test.ts` has 46 census and 39 `valueRefs(core)` assertions, plus
    `referentInfo` and `presentedComponentType` checks (`:38`, `:1289`, `:1549`, `:2036`, `:2784`,
    `:2846`, `:3416`).
  - `T/copying/attribute_values.test.ts:926` (`componentType === "_ref"`, `isDrawn`), `:1107`
    "what each attribute construct creates", and `:608`.
  - These files are already `describe.skipIf(rust)`. Keep the value assertions and drop the
    structure.
- **`T/tagSpecific/expressionAttributes.test.ts`:** the both-ways harness and the `held` lists
  (ATTRIBUTES-1.3).
- **`T/utils/valueFunctions.test.ts`:** unit tests of internal functions. Their semantics are
  covered by PROPERTIES-1.2 and INTERACTION-1.3.
- **Exact diagnostic texts.** `value_references.test.ts:1379` (`Could not find prop xs[$i] …`), and
  `circularReferences.test.ts` asserting that a message names no `<_copy>`.
- **`value_references.test.ts:2723`, `:3061`:** a function's global extremum treated as missing.
  This is an artifact of how `Function.js` stores empty arrays.
- **`value_references.test.ts:1724-1760`:** the exact `byType` counts of a point.
- **`compositeCommas.test.tsx:403`:** where implicit multiplication lands around a list in
  math.

## Coverage gaps (properties, values, attributes, types)

- **Deep prop chains:** about 20 assertions are commented out
  (`extend_references.test.ts:4703`). Decide whether they are supported (D19).
- **Display settings:** carried by about 40 hand declarations, but tested only for point,
  polygon vertex, mathInput, number, list entries and `$P.xs`. A grid like
  `context_attributes.test.ts` would make the coverage uniform.
- **Drawn versus not drawn:** tested for `<p>`, `<label>`, `<cell>`, section and document only,
  not `<li>`, `<title>`, `<caption>` or `<em>`.
- **Writes through attributes:** only `hide` and `xMin` are tested.
- **Chains of references:** only two levels are tested (`value_references.test.ts:1162`,
  `attribute_values.test.ts:72`).
