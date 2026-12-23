# Types

This document covers the type of every value a reference reaches: what decides it, and when.

Part of the [DoenetML principles](README.md). `TYPES-1.n` are Tier 1, author guarantees;
`TYPES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core and
the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a blank. A
diagnostic is given by its level and the text it marks; its code is
today's, and a maintainer may change it (DIAGNOSTICS, Tier 3).

---

### TYPES-1.1: every value a reference reaches has one type, decided from the DoenetML

**Rule.** Whether a value is a math, a number, a text, a boolean, a point or any other type is
decided from what the author wrote, when the document loads. What a reader enters, the variant,
the case shown and saved state never change a type. So whether `<point extend="$x"/>` is allowed,
and what `$x` gives in a `<math>`, is known before anyone reads the document, the same in every
variant, and a tag made from a value of a type it can't be made from is an error at load
(REFERENCES-2.2).

**Examples.**
| Written | Result |
|---|---|
| `<select name="s" type="text">a b</select><point extend="$s"/>` | error at `<point extend="$s"/>` (a text can't make a point), in every variant: shows the text picked, then an error box |
| `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hi</when></award></answer><point extend="$a.currentResponses.ti"/>` | error at `<point extend="$a.currentResponses.ti"/>` at load, before anything is typed: the response `ti` is a text |
| `<choiceInput name="c"><choice><math>(1,2)</math></choice><choice>cat</choice></choiceInput><point extend="$c.selectedValue"/>` | error at `<point extend="$c.selectedValue"/>` at load, whichever choice is selected: one choice is a text, so the value is a text |

**Exceptions.**
- Which tag may be made from which type: REFERENCES-2.2.
- A value of the right type that can't be used now (a point from a math that isn't a tuple yet)
  is missing, with an info (VALUES-1.2, DIAGNOSTICS-2.2), not an error.

**Why.** An author who loads a document and sees no error must be able to trust that no reader,
in any variant, meets one (DIAGNOSTICS-1.1). That needs every type to be known at load.

**Related.** TYPES-2.1, TYPES-2.3, TYPES-2.4, REFERENCES-2.2, DIAGNOSTICS-1.1.

**Status.** Known violations: #2646 (some types the DoenetML decides are still `e0091`, TYPES-2.3).

**Cases.**

```yaml case
name: a select's type decides, in every variant, that a point can't be made from it
doenetML: <select name="s" type="text">a b</select><point extend="$s"/>
variants: [1, 2, 3]
expect:
    diagnostics:
        - { level: error, marks: <point extend="$s"/>, code: doenet-e0065 }
```

```yaml case
principle: TYPES-2.2
name: a text response can't make a point, decided before anything is typed
doenetML: <answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hi</when></award></answer><point extend="$a.currentResponses.ti"/>
expect:
    shows: "[answer] ⟦e0065⟧"
    diagnostics:
        - level: error
          marks: <point extend="$a.currentResponses.ti"/>
          code: doenet-e0065
```

```yaml case
principle: TYPES-2.1
name: a choice input with a text choice has text values, whichever is selected
doenetML: <choiceInput name="c"><choice><math>(1,2)</math></choice><choice>cat</choice></choiceInput><point extend="$c.selectedValue"/>
expect:
    diagnostics:
        - { level: error, marks: <point extend="$c.selectedValue"/>, code: doenet-e0065 }
```

---

## What decides a type

### TYPES-2.1: a property's type is fixed by its tag, or worked out at load from what is written

**Rule.** A property has the type its tag gives it, or, where that depends on the document, the
type worked out when the document loads from what is written: the attributes that say a type
(`type`), and the tags of the components it is made from. A part's type is its tag, as
REFERENCES-2.2 types parts: a bare `$y` is y's tag, a list's entry its entry type, and a part
inside a choice follows CHOICES-1.5's every-branch rule. Never from a value.
- A selectable type (`<select>`, `<selectFromSequence>`, a `<slider>`'s `value` and `items`,
  `<animateFromSequence>`'s `value`) is typed by its `type`.
- A `<choiceInput>`'s values are maths when every choice holds one math and nothing else, not even
  space around it: a `<math>`, a `<number>`, or one written in LaTeX, an `<m>`, `<me>` or `<men>`
  (#3723). They are texts otherwise. Either way, also when a `<repeat>` makes the choices.
- A property made into points or vectors (`$c.center`, `$pl.vertices[2]`, `$v.displacement`) has
  that type: a point or a vector, not a math.
- A property whose type would follow its value is not a property: `$g.grid` of a `<graph>` names
  nothing.

**Examples.**
| Written | Result |
|---|---|
| `<circle name="c" center="(1,2)"/><point extend="$c.center"/><text extend="$c.center"/>` | shows `(1, 2)`, then an error box; error at `<text extend="$c.center"/>` (a point can't make a text) |
| `<choiceInput name="c"><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput><point extend="$c.selectedValue"/>` | no error: the values are maths, so a point can be made. Nothing is selected, so the point is missing |
| `<graph name="g"/><p>$g.grid</p>` | error at `$g.grid`: an error box in the `<p>` |

**Exceptions.**
- Plain text, typed by where it is written: TYPES-2.6.
- An answer's responses, each with its own type: TYPES-2.2.
- How a value's type converts when a tag of another type is made from it: REFERENCES-2.2.

**Related.** TYPES-1.1, TYPES-2.2, TYPES-2.6, REFERENCES-2.2, CHOICES-1.5, LISTS-2.5.

**Status.** Known violations: #2646 (`<text extend="$pl.vertices"/>` of all a polyline's vertices
is an empty text with no error; the values of a choice input whose math choices a `<repeat>` makes
are `e0091`).

**Cases.**

```yaml case
name: "a circle's center is a point: a point can be made from it, a text can't"
doenetML: <circle name="c" center="(1,2)"/><point extend="$c.center"/><text extend="$c.center"/>
expect:
    shows: (1, 2) ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <text extend="$c.center"/>, code: doenet-e0065 }
```

```yaml case
principle: TYPES-2.2
name: "a line response is a line, as a circle's center is a point: a line can be made from it, a text can't"
doenetML: |
    <graph><line name="l" through="(1,2) (3,4)"/><line name="m" through="(0,0) (1,1)"/></graph>
    <answer name="a"><award><when>$l = $m</when></award></answer>
    <p>[<text extend="$a.currentResponses.l"/>]</p><graph><line name="r" extend="$a.currentResponses.l"/></graph>
expect:
    shows: "[graph: line, line] [answer] [⟦e0065⟧] [graph: line]"
    renders:
        r: { points: [[1, 2], [3, 4]] }
    diagnostics:
        - { level: error, marks: <text extend="$a.currentResponses.l"/>, code: doenet-e0065 }
expectedFailures:
    js:
        ref: "#4481"
        reason: "the line response is typed as a text: the text is no error, the line e0065"
        fails:
            - "after the load: shows"
            - "after the load: renders r: it is drawn as a _error"
            - 'after the load: no error at "<text extend=\"$a.currentResponses.l\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<line name=\"r\" extend=\"$a.currentResponses.l\"/>"'
    cells:
        ref: "#4166"
        reason: "a bare reference to a line in a when has no default prop, so the answer is an error box and its field names nothing"
        fails:
            - "after the load: shows"
            - "after the load: renders r: it is not drawn"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><award><when>$l = $m</when>'
            - 'after the load: unexpected error cells-no-default-prop at "<when>$l = $m</when>"'
            - 'after the load: unexpected error doenet-e0101 at "<line name=\"r\" extend=\"$a.currentResponses.l\"/>"'
```

```yaml case
name: a choice input whose choices are all maths has math values
doenetML: <choiceInput name="c"><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput><point extend="$c.selectedValue"/>
expect:
    diagnostics: []
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a point from a choice input's selected value is an error (one cell for two coordinates)"
        fails:
            - 'after the load: unexpected error cells-arity-mismatch at "<point extend=\"$c.selectedValue\"/>"'
```

```yaml case
name: a graph's grid is not a property
doenetML: <graph name="g"/><p>$g.grid</p>
expect:
    shows: "[graph] ⟦e0106⟧"
    diagnostics:
        - { level: error, marks: $g.grid, code: doenet-e0106 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "`$g.grid` reads the grid"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$g.grid"'
```

```yaml case
name: a choice input whose choices each hold one math, a <math>, an <m>, an <me> or an <men>, has math values
doenetML: |
    <choiceInput name="ci"><choice><math>x + x</math></choice><choice><m>y+y</m></choice><choice><me>z+z</me></choice><choice><men>u+u</men></choice></choiceInput>
    <p name="p">$ci|<math extend="$ci" simplify/></p>
expect:
    shows: "[] ＿|＿"
steps:
    - do: choose
      name: ci
      index: 2
      expect: { showsOf: [{ name: p, shows: "y + y|2 y" }] }
    - do: choose
      name: ci
      index: 3
      expect: { showsOf: [{ name: p, shows: "z + z|2 z" }] }
    - do: choose
      name: ci
      index: 4
      expect: { showsOf: [{ name: p, shows: "u + u|2 u" }] }
    - do: choose
      name: ci
      index: 1
      expect: { showsOf: [{ name: p, shows: "x + x|2 x" }] }
expectedFailures:
    cells:
        ref: "#3723"
        reason: "a choice holding an <m> or <me> has no value, and the math made from a choice input isn't simplified"
        fails:
            - "after the load: shows"
            - "after step 1 (choose): p shows"
            - "after step 2 (choose): p shows"
            - "after step 3 (choose): p shows"
            - "after step 4 (choose): p shows"
```

```yaml case
name: a text choice a repeat makes gives the choice input text values, decided at load
doenetML: |
    <choiceInput name="b"><choice><math>(1, 2)</math></choice><repeat for="1" valueName="v"><choice>cat $v</choice></repeat></choiceInput>
    <point extend="$b.selectedValue"/>
expect:
    shows: "[] ⟦e0065⟧"
    diagnostics:
        - { level: error, marks: <point extend="$b.selectedValue"/>, code: doenet-e0065 }
steps:
    - do: choose
      name: b
      index: 1
      expect:
          shows: "[(1, 2)] ⟦e0065⟧"
          diagnostics:
              - { level: error, marks: <point extend="$b.selectedValue"/>, code: doenet-e0065 }
expectedFailures:
    cells:
        ref: "#3694"
        reason: "a repeat among the choices is an error, and there is no choice input"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"b\">'
            - 'after step 1 (choose): Error: "b" is a <_error>: a choose step chooses'
```

```yaml case
name: math choices a repeat makes give the choice input math values, decided at load
doenetML: |
    <choiceInput name="b"><repeat for="1 2" valueName="v"><choice><math>($v, 2)</math></choice></repeat></choiceInput>
    <point extend="$b.selectedValue"/>
expect:
    shows: "[]"
steps:
    - do: choose
      name: b
      index: 2
      expect: { shows: "[(2, 2)] (2, 2)" }
expectedFailures:
    js:
        ref: "#2646"
        reason: "the type isn't read through the repeat (the issue's item 5): e0091 at the point"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0091 at "<point extend=\"$b.selectedValue\"/>"'
            - "after step 1 (choose): shows"
            - 'after step 1 (choose): unexpected error doenet-e0091 at "<point extend=\"$b.selectedValue\"/>"'
    cells:
        ref: "#3694"
        reason: "a repeat among the choices is an error, and there is no choice input"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"b\">'
            - 'after the load: unexpected error cells-boxed-referent at "<point extend=\"$b.selectedValue\"/>"'
            - 'after step 1 (choose): Error: "b" is a <_error>: a choose step chooses'
```

```yaml case
name: a choice holding a number is a math choice, and one with space around its math a text choice
doenetML: |
    <choiceInput name="a"><choice><number>1</number></choice><choice><math>(3,4)</math></choice></choiceInput>
    <choiceInput name="b"><choice> <math>(1,2)</math> </choice><choice><math>(3,4)</math></choice></choiceInput>
    <point extend="$a.selectedValue"/><point extend="$b.selectedValue"/>
expect:
    diagnostics:
        - { level: error, marks: <point extend="$b.selectedValue"/>, code: doenet-e0065 }
expectedFailures:
    cells:
        ref: "#3731"
        reason: "the choice input's values are texts: a point made from them is an error"
        fails:
            - 'after the load: unexpected error cells-arity-mismatch at "<point extend=\"$a.selectedValue\"/>"'
```

```yaml case
name: a tag that can't be made from a property is an error at load in a case not shown yet, and a property has its type through a group and a number
doenetML: |
    <booleanInput name="b"/><setup><number name="n">3</number><point name="P">(1,2)</point><group name="g">$P.x</group></setup><conditionalContent><case condition="$b"><point extend="$n.value"/></case></conditionalContent>
    <p name="p"><math extend="$g"/>|<number extend="$P.x"/></p>
expect: { showsOf: [{ name: p, shows: "1|1" }], diagnostics: &d [{ level: error, marks: '<point extend="$n.value"/>', code: doenet-e0065 }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { diagnostics: *d } }
expectedFailures:
    cells:
        ref: "#3714"
        reason: "a math made from a group holding one math is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$g\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$g\"/>"'
```

```yaml case
name: a choice input of words can't make a point, whole or by an entry of its selected values; one of maths can
doenetML: |
    <booleanInput name="b"/><choiceInput name="words"><choice>cat</choice><choice>dog</choice></choiceInput><choiceInput name="maths" preselectChoice="1"><choice><math>(1,2)</math></choice><choice><m>y</m></choice></choiceInput>
    <conditionalContent><case condition="$b"><point extend="$words"/><point extend="$words.selectedValues[1]"/></case></conditionalContent><p name="p"><point extend="$maths"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2)" }], diagnostics: [{ level: error, marks: '<point extend="$words"/>' }, { level: error, marks: '<point extend="$words.selectedValues[1]"/>' }] }
expectedFailures:
    cells:
        ref: "#3731"
        reason: "a math choice input's value is a text, so no point is made from it"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$maths\"/>"'
```

```yaml case
name: choices a repeat makes from an empty list have the list's type, a text that can't make a point, or a math that may later
doenetML: |
    <setup><list name="tl" type="text"/><list name="ml" type="math"/></setup><choiceInput name="texts"><repeat for="$tl" valueName="v"><choice>$v</choice></repeat></choiceInput><choiceInput name="maths"><repeat for="$ml" valueName="v"><choice>$v</choice></repeat></choiceInput>
    <p name="p1"><point extend="$texts"/></p><p name="p2"><point extend="$maths"/></p>
expect: { showsOf: [{ name: p1, shows: "⟦⟧" }, { name: p2, shows: "＿" }], diagnostics: [{ level: error, marks: '<point extend="$texts"/>' }, { level: info, marks: '<point extend="$maths"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing <point> as (0, 0)"
        fails:
            - "after the load: p2 shows"
    cells:
        ref: "#3694, #3731"
        reason: "a repeat among the choices is refused, and a math choice input's value is a text"
        fails:
            - "after the load: p2 shows"
            - 'after the load: no info at "<point extend=\"$maths\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"texts\"'
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"maths\"'
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$maths\"/>"'
```

```yaml case
name: a choice of words added to a copy of a choice input of maths makes the copy's values texts
principle: COPIES-1.10
doenetML: |
    <choiceInput name="ci"><choice><math>(1,2)</math></choice></choiceInput><choiceInput name="ci2" copy="$ci"><choice>dog</choice></choiceInput>
    <p name="p1"><point extend="$ci"/></p><p name="p2"><point extend="$ci2"/></p><p name="p3">$ci2.selectedValue</p>
expect: { showsOf: [{ name: p2, shows: "⟦⟧" }], diagnostics: &d [{ level: info, marks: '<point extend="$ci"/>' }, { level: error, marks: '<point extend="$ci2"/>' }] }
steps:
    - { do: choose, name: ci2, index: 2, expect: { showsOf: [{ name: p3, shows: dog }], diagnostics: *d } }
expectedFailures:
    cells:
        ref: "#4426, #3731"
        reason: "the choice written on the copy isn't added, and a math choice input's value is a text"
        fails:
            - 'after the load: no info at "<point extend=\"$ci\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$ci\"/>"'
            - "after step 1 (choose): Error"
```

```yaml case
name: a math with space around it in a choice makes the values texts, and the choice shows what it holds
doenetML: |
    <choiceInput name="c"><choice> <math>x</math> </choice></choiceInput><p name="p">$c</p><p name="q"><point extend="$c"/></p>
expect: &e { showsOf: [{ name: q, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: '<point extend="$c"/>' }] }
steps:
    - { do: choose, name: c, index: 1, expect: { showsOf: [{ name: p, shows: x }, { name: q, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: '<point extend="$c"/>' }] } }
```

```yaml case
name: choices that hold a lorem have text values
doenetML: |
    <choiceInput name="ci"><choice><lorem generateWords="3"/></choice><choice><lorem generateWords="3"/></choice></choiceInput><p name="p"><text name="t" extend="$ci.selectedValue" hide/>$t.numWords</p><p name="q"><point extend="$ci.selectedValue"/></p>
expect: { showsOf: [{ name: q, shows: "⟦⟧" }], diagnostics: &d [{ level: error, marks: '<point extend="$ci.selectedValue"/>' }] }
steps:
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: p, shows: "3" }], diagnostics: *d } }
expectedFailures:
    cells:
        ref: "#2988"
        reason: "numWords of a text made from the chosen choice is NaN"
        fails:
            - "after step 1 (choose): p shows"
```

```yaml case
name: a choice of math whose LaTeX doesn't parse is a math, a blank
doenetML: |
    <choiceInput name="ci" preselectChoice="1"><choice><m>\frac{</m></choice><choice><math>x</math></choice></choiceInput><p name="p">$ci</p><p name="q"><math extend="$ci"/></p>
expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "＿" }] }
expectedFailures:
    cells:
        ref: "#3723"
        reason: "a choice holding an <m> is a text"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a slider's value and items are texts with type text and numbers without, and an animation's letters are texts
doenetML: |
    <booleanInput name="b"/><slider name="s" type="text"><text>a</text><text>b</text></slider><slider name="n" from="1" to="5"/><animateFromSequence name="an" type="letters" from="a" to="e"/>
    <conditionalContent><case condition="$b"><point extend="$s"/><point extend="$s.value"/></case></conditionalContent><p name="p1"><point extend="$n.value"/></p><p name="p2"><math extend="$n"/></p><p name="p3"><list extend="$s.items"/></p><p name="p4"><text extend="$an.value"/></p><p name="p5"><point extend="$an.value"/></p>
expect: { showsOf: [{ name: p1, shows: "⟦⟧" }, { name: p2, shows: "1" }, { name: p3, shows: "a, b" }, { name: p4, shows: a }, { name: p5, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: '<point extend="$s"/>' }, { level: error, marks: '<point extend="$s.value"/>' }, { level: error, marks: '<point extend="$n.value"/>' }, { level: error, marks: '<point extend="$an.value"/>' }] }
expectedFailures:
    cells:
        ref: "#2997"
        reason: "a slider takes no type, and has no items property"
        fails:
            - "after the load: p3 shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<slider name=\"s\"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.items"'
```

```yaml case
name: the categories a tally finds have its items' type, also when it has no items
doenetML: |
    <setup><list name="ml" type="math"/><tally name="numbers"><number>2</number><number>1</number><number>2</number></tally><tally name="maths"><math>2</math><math>1</math></tally><tally name="pieces">007 008 007</tally><tally name="empty">$ml</tally></setup>
    <p name="p1">$numbers.categories|$maths.categories|$pieces.categories</p><p name="p2"><point extend="$numbers.categories[1]"/></p><p name="p3"><text extend="$maths.categories[1]"/></p><p name="p4"><point extend="$empty.categories[1]"/></p>
expect: { showsOf: [{ name: p1, shows: "1, 2|1, 2|7, 8" }, { name: p2, shows: "⟦⟧" }, { name: p3, shows: "1" }, { name: p4, shows: "＿" }], diagnostics: [{ level: error, marks: '<point extend="$numbers.categories[1]"/>' }, { level: info, marks: '<point extend="$empty.categories[1]"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing <point> as (0, 0)"
        fails:
            - "after the load: p4 shows"
    cells:
        ref: "#3913, #4425, #3444"
        reason: "categories shows only its first entry, a text made from an entry shows a tag name, and a point from a math known only as the document runs is an error"
        fails:
            - "after the load: p1 shows"
            - "after the load: p3 shows"
            - "after the load: p4 shows"
            - 'after the load: no info at "<point extend=\"$empty.categories[1]\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<point extend=\"$empty.categories[1]\"/>"'
```

```yaml case
name: a text choice in a case not shown gives the choice input text values from the start, read as numbers where one is wanted
principle: [TYPES-1.1, VALUES-2.8]
doenetML: |
    <booleanInput name="b"/>
    <choiceInput name="ci"><choice><math>1</math></choice><choice><math>2</math></choice><conditionalContent condition="$b"><choice>hello</choice></conditionalContent></choiceInput>
    <p name="p"><number>$ci.selectedValue</number>|<boolean>$ci.selectedValue = 1</boolean>|<text>$ci.selectedValue</text></p>
    <point name="P" extend="$ci.selectedValue"/>
expect:
    diagnostics: &d [{ level: error, marks: '<point name="P" extend="$ci.selectedValue"/>' }]
steps:
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: p, shows: "1|true|1" }], diagnostics: *d } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1|true|1" }], diagnostics: *d } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: p, shows: "NaN|false|hello" }], diagnostics: *d } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: p, shows: "2|false|2" }], diagnostics: *d } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "2|false|2" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#4365"
        reason: "an info at a number reading a text that isn't a number"
        fails:
            - 'after step 3 (choose): unexpected info doenet-i0053 at "<number>$ci.selectedValue</number>"'
    cells:
        ref: "#4447"
        reason: "a conditionalContent among a choice input's choices is refused, so there is no choice to choose"
        fails:
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"ci\"'
            - "after step 1 (choose): Error"
```

### TYPES-2.2: an answer's responses may differ in type, each decided at load

**Rule.** An answer's responses are reached by name, and each has its own type, decided at load:
an input's type, or the tag of the component that is the response. `$a.currentResponses.ti` of a
`<textInput name="ti">` is a text beside a `<mathInput>`'s math. A response missing now has the
type it has when it is there: a text `＿`, a math `＿`, a number `＿`, a boolean `false`. A
number computed from a blank is recorded as `＿` too, and `0/0` as `NaN` (VALUES-2.3). A
response from a `<conditionalContent>` has the type every case gives it, as CHOICES-1.5 types a
name; a math in one case and a text in another is an error at the `<conditionalContent>`, with
its error box in place of it.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi" prefill="x"/><textInput name="ti" prefill="hi"/><answer name="a"><award><when>$mi = x and $ti = hi</when></award></answer><p><math extend="$a.currentResponses.mi"/> <text extend="$a.currentResponses.ti"/></p>` | shows `[x] [hi] [answer] x hi`; no error |
| `<list name="l" type="text">a b</list><answer name="a"><award><when>$l[3] = c</when></award></answer><p><boolean extend="$a.currentResponse"/></p>` | error at `<boolean extend="$a.currentResponse"/>`: the response is a missing text, and a text can't make a boolean |
| `<booleanInput name="b"/><answer name="a"><award><when><conditionalContent><case condition="$b"><math isResponse>x</math></case><else><text isResponse>a</text></else></conditionalContent> = x</when></award></answer>` | error at the `<conditionalContent>`: shows `[false]`, then an error box in its place, then `= x` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>x</math></case><else><math>y</math></else></conditionalContent><answer name="a"><considerAsResponses>$cc</considerAsResponses><award><when>$cc = x</when></award></answer><p><text extend="$a.currentResponse"/></p>` | shows `[false] y [answer] y`; no error: the response is a math in every case, and a text can be made from a math |

**Exceptions.**
- An answer's own type, which decides how its awards are read: ANSWERS-1.3.
- A response whose type can't be decided at load: TYPES-2.3.

**Related.** TYPES-2.1, TYPES-2.3, TYPES-2.4, ANSWERS-1.2, ANSWERS-2.1, CHOICES-1.5, VALUES-1.2.

**Status.** Known violations: #2646 (`forAnswer` inputs of different types, a response reached
through an index, and a response from a `<conditionalContent>` whose cases are all maths are `e0091`
though written; a missing list response isn't given its entry type), #4565 (the JavaScript core: a
number computed from a blank is recorded as `NaN`), #4481 (a line response is typed as a text).

**Cases.**

```yaml case
name: a math response and a text response, each reached by name with its own type
doenetML: <mathInput name="mi" prefill="x"/><textInput name="ti" prefill="hi"/><answer name="a"><award><when>$mi = x and $ti = hi</when></award></answer><p><math extend="$a.currentResponses.mi"/> <text extend="$a.currentResponses.ti"/></p>
expect: { shows: "[x] [hi] [answer] x hi" }
```

```yaml case
principle: VALUES-1.2
name: "a missing response has the type of its entry: a missing text can't make a boolean"
doenetML: <list name="l" type="text">a b</list><answer name="a"><award><when>$l[3] = c</when></award></answer><p><boolean extend="$a.currentResponse"/></p>
expect:
    shows: a, b [answer] ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <boolean extend="$a.currentResponse"/>, code: doenet-e0065 }
```

```yaml case
principle: CHOICES-1.5
name: a response that is a math in one case and a text in another is an error at the conditional
doenetML: <booleanInput name="b"/><answer name="a"><award><when><conditionalContent><case condition="$b"><math isResponse>x</math></case><else><text isResponse>a</text></else></conditionalContent> = x</when></award></answer>
expect:
    shows: "[false] ⟦e0082⟧ = x"
    diagnostics:
        - level: error
          marks: <conditionalContent><case condition="$b"><math isResponse>x</math></case><else><text isResponse>a</text></else></conditionalContent>
          code: doenet-e0082
expectedFailures:
    cells:
        ref: "#3715"
        reason: "a <conditionalContent> inside a <when> is unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<conditionalContent><case'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><award><when><'
```

```yaml case
name: a response from a conditional whose cases are all maths is a math, decided at load
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>x</math></case><else><math>y</math></else></conditionalContent><answer name="a"><considerAsResponses>$cc</considerAsResponses><award><when>$cc = x</when></award></answer><p><text extend="$a.currentResponse"/></p>
expect:
    shows: "[false] y [answer] y"
    diagnostics: []
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] x [answer] x"
          diagnostics: []
expectedFailures:
    js:
        ref: "#2646"
        reason: "`$a.currentResponse` is `e0091` at the `<text extend>`, a type the DoenetML decides"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0091 at "<text extend=\"$a.currentResponse\"/>"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error doenet-e0091 at "<text extend=\"$a.currentResponse\"/>"'
    cells:
        ref: "#3680"
        reason: "a `<considerAsResponses>` naming a `<conditionalContent>` is unsupported, an error at the answer"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><considerAsResponses'
            - 'after the load: unexpected error cells-boxed-referent at "<text extend=\"$a.currentResponse\"/>"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<answer name=\"a\"><considerAsResponses'
            - 'after step 1 (setBoolean): unexpected error cells-boxed-referent at "<text extend=\"$a.currentResponse\"/>"'
```

```yaml case
name: a conditional written in a considerAsResponses whose cases are all maths is a math response
doenetML: |
    <booleanInput name="b"/>
    <answer name="same"><considerAsResponses><conditionalContent><case condition="$b"><math>x</math></case><else><math>y</math></else></conditionalContent></considerAsResponses><award><when>true</when></award></answer>
    <p name="p"><text extend="$same.currentResponse"/></p>
expect: { showsOf: [{ name: p, shows: "y" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "x" }] } }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses holding a conditional is refused"
        fails:
            - "after the load: p shows"
            - "after step 1 (setBoolean): p shows"
            - 'unexpected error cells-unsupported at "<answer name=\"same\"><considerAsResponses>'
            - 'unexpected error cells-boxed-referent at "<text extend=\"$same.currentResponse\"/>'
```

```yaml case
name: each response has its input's type at load, also read in a case not shown
doenetML: |
    <booleanInput name="b"/>
    <answer name="ans"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = a</when></award></answer>
    <conditionalContent><case condition="$b"><point extend="$ans.currentResponses.ti"/><point extend="$ans.submittedResponses.ti"/></case></conditionalContent>
expect:
    shows: "[false] [answer] ⟦e0065⟧ ⟦e0065⟧"
    diagnostics:
        - { level: error, marks: <point extend="$ans.currentResponses.ti"/>, code: doenet-e0065 }
        - { level: error, marks: <point extend="$ans.submittedResponses.ti"/>, code: doenet-e0065 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the errors in a case not shown are given but draw no error box"
        fails:
            - "after the load: shows"
```

```yaml case
name: an answer whose responses share a type is that type
doenetML: |
    <answer name="ans" type="text">hello</answer>
    <mathInput name="m2" forAnswer="$ans2"/> <answer name="ans2"><award><when>$m2 = x</when></award></answer>
    <p><point extend="$ans"/></p><p><math extend="$ans2.currentResponses.m2"/></p>
expect:
    shows: "[answer] [] [answer] ⟦e0065⟧ ＿"
    diagnostics:
        - { level: error, marks: <point extend="$ans"/>, code: doenet-e0065 }
```

```yaml case
name: a tag made from an extend of a text answer is a tag made from a text
doenetML: <answer name="t" type="text">hello</answer><answer name="te" extend="$t"/><p><point extend="$te"/></p>
expect:
    diagnostics: [{ level: error, marks: <point extend="$te"/>, code: doenet-e0065 }]
```

```yaml case
principle: CHOICES-1.5
name: a considerAsResponses holding a conditional whose cases differ in type is an error at the conditional
doenetML: |
    <booleanInput name="b"/>
    <answer name="mixed"><considerAsResponses><conditionalContent><case condition="$b"><math>x</math></case><else><text>y</text></else></conditionalContent></considerAsResponses><award><when>true</when></award></answer>
expect:
    shows: "[false] ⟦e0082⟧"
    diagnostics:
        - level: error
          marks: <conditionalContent><case condition="$b"><math>x</math></case><else><text>y</text></else></conditionalContent>
          code: doenet-e0082
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming a conditionalContent is refused, an error at the answer"
        fails:
            - 'after the load: no error at "<conditionalContent><case condition=\"$b\"><'
            - 'unexpected error cells-unsupported at "<answer name=\"mixed\"><considerAsResponses><'
```

```yaml case
name: a group holding a field has the response's type
doenetML: |
    <answer name="ans"><textInput name="ti"/><mathInput name="mi"/><award><when>$mi = x and $ti = a</when></award></answer>
    <group name="g">$ans.currentResponses.mi</group><p><math extend="$g"/></p>
expect: { shows: "[answer] ＿ ＿" }
steps:
    - { do: typeMath, name: mi, value: y, expect: { shows: "[answer] y y" } }
expectedFailures:
    cells:
        ref: "#3714"
        reason: "a math made with extend from a group is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error doenet-e0065 at "<math extend=\"$g\"/>": cannot extend a <'
            - "after step 1 (typeMath): shows"
```

```yaml case
name: "a line with no points is a line response, as its tag is: a line can be made from it, a text can't"
doenetML: |
    <answer name="ans"><considerAsResponses><line/></considerAsResponses><award><when>true</when></award></answer>
    <p>[<text extend="$ans.currentResponse"/>]</p><graph><line extend="$ans.currentResponse"/></graph>
expect:
    shows: "[answer] [⟦e0065⟧] [graph: line]"
    diagnostics:
        - { level: error, marks: <text extend="$ans.currentResponse"/>, code: doenet-e0065 }
expectedFailures:
    js:
        ref: "#4481"
        reason: "the line response is typed as a text: the text is no error, the line e0065"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<text extend=\"$ans.currentResponse\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<line extend=\"$ans.currentResponse\"/>"'
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming a line is refused, so the answer is an error box and the tags made from its response are errors"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"ans\"><considerAsResponses><line/>'
            - 'after the load: unexpected error cells-path-too-deep at "<line extend=\"$ans.currentResponse\"/>"'
```

```yaml case
name: a response that may be missing has its entry's type, and is recorded as a missing value of it
doenetML: |
    <number name="five">5</number> <list name="ml">x</list> <list name="pl" type="point">(1,2)</list> <list name="tl" type="text">a</list>
    <choiceInput name="ci"><choice>dog</choice><choice>cat</choice></choiceInput> <mathInput name="mi"/>
    <answer name="a1"><award><when>$ci = dog</when></award><considerAsResponses>$ci</considerAsResponses></answer>
    <answer name="a2"><award><when><number isResponse>2$mi</number> = 6</when></award></answer>
    <answer name="a3"><award><when>true</when></award><considerAsResponses>$tl[2]</considerAsResponses></answer>
    <answer name="a4"><award><when>true</when></award><considerAsResponses>$pl[2]</considerAsResponses></answer>
    <answer name="a5"><award><when>true</when></award><considerAsResponses>$ml[$five]</considerAsResponses></answer>
    <p><text extend="$a1.submittedResponse"/> | <number extend="$a2.submittedResponse"/> | <text extend="$a3.submittedResponse"/> | <point extend="$a4.submittedResponse"/> | <math extend="$a5.submittedResponse"/></p>
expect: {}
steps:
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - { do: submit, name: a5, expect: { shows: "5 x (1,2) a [] [] [answer] [answer] [answer] [answer] [answer] ＿ | ＿ | ＿ | ＿ | ＿" } }
expectedFailures:
    js:
        ref: "#4565"
        reason: "a number computed from a blank is recorded as NaN"
        fails:
            - "after step 5 (submit): shows"
    cells:
        ref: "#3444, #3722, #3743"
        reason: "a point made from a response is an error, its number of coordinates being known only as the document runs, and a choice input with nothing chosen and a missing text response show nothing, not a blank"
        fails:
            - 'unexpected error cells-arity-mismatch at "<point extend=\"$a4.submittedResponse\"/>'
            - "after step 5 (submit): shows"
```

```yaml case
name: a missing boolean response is false, and a polygon missing a vertex a blank
doenetML: |
    <number name="five">5</number><list type="boolean" name="bl">true</list><list type="point" name="pl">(1,2)</list>
    <answer name="a3"><award><when><boolean isResponse>$bl[$five]</boolean></when></award></answer>
    <answer name="a4"><award><when>true</when></award><considerAsResponses><polygon vertices="(0,0) $pl[3] (1,1)"/></considerAsResponses></answer>
    <p name="p">$a3.submittedResponses | $a4.submittedResponses</p>
expect: {}
steps:
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: { showsOf: [{ name: p, shows: "false | ＿" }] } }
expectedFailures:
    cells:
        ref: "#4372, #3680"
        reason: "a boolean response is a number, a blank that is NaN after a reload (#4372), and a considerAsResponses holding a polygon is refused (#3680)"
        fails:
            - 'unexpected error cells-unsupported at "<answer name=\"a4\">'
            - "after a save and reload: <p>"
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
principle: TYPES-2.1
name: a property whose value is a point is a point response, so a text made from it is an error
doenetML: |
    <circle name="c"/> <booleanInput name="b"/>
    <answer name="a2"><award><when>$c.center = (0,0)</when></award></answer>
    <conditionalContent><case condition="$b"><text extend="$a2.currentResponse"/></case></conditionalContent>
expect:
    shows: "[false] [answer] ⟦e0065⟧"
    diagnostics:
        - { level: error, marks: <text extend="$a2.currentResponse"/>, code: doenet-e0065 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the error in a case not shown draws no error box"
        fails:
            - "after the load: shows"
```

```yaml case
name: a number response computed from a blank is recorded as a blank, and one with no value as NaN
principle: [VALUES-2.3]
doenetML: |
    <mathInput name="mi"/><answer name="a"><award><when><number isResponse>2$mi</number> = 6</when></award></answer><answer name="c"><award><when><number isResponse>0/0</number> = 1</when></award></answer>
    <p name="p">[$a.submittedResponse] [$c.submittedResponse]</p>
expect: { showsOf: [{ name: p, shows: "[＿] [＿]" }] }
steps:
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "[＿] [NaN]" }] } }
    - { do: typeMath, name: mi, value: "3", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "[6] [NaN]" }] } }
expectedFailures:
    js:
        ref: "#4565"
        reason: "the response is recorded as NaN"
        fails:
            - "after the load: p shows"
            - "after step 2 (submit): p shows"
    cells:
        ref: "#4338"
        reason: "a number an award reads isn't recorded as the response: the answer records the input instead, or a blank"
        fails:
            - "after step 2 (submit): p shows"
            - "after step 4 (submit): p shows"
```

```yaml case
name: a value read inside a math, a floor or a sum in an award is recorded as the number, math, boolean or text it is, and a missing one as a missing value of its type
principle: ANSWERS-2.1
doenetML: |
    <setup><number name="n">3</number><list name="l" type="number">1 2 3</list><list name="b" type="boolean">false true true</list><list name="t" type="text">a b c</list></setup>
    <mathInput name="mi" prefill="2"/>
    <repeatForSequence name="r" from="2" to="4" step="2" valueName="v">
      <answer name="s"><award><when><sum>$l[$v] 1</sum> = 3</when></award></answer><answer name="a"><award><when><and>$b[$v] true</and></when></award></answer><answer name="x"><award><when><text>$t[$v]</text> = b</when></award></answer>
    </repeatForSequence>
    <answer name="m"><award><when><math>$n+1</math> = 4</when></award></answer><answer name="f"><award><when><floor>$n</floor> = 3</when></award></answer>
    <answer name="e"><award><when>$l[2] = 2</when></award></answer><answer name="i"><award><when><math>$mi+1</math> = 3</when></award></answer>
    <p name="p"><number extend="$m.submittedResponse"/>|<number extend="$f.submittedResponse"/>|<number extend="$e.submittedResponse"/></p><p name="q"><math extend="$i.submittedResponse"/></p>
    <p name="o"><number extend="$r[1].s.submittedResponse"/>|<boolean extend="$r[1].a.submittedResponse"/></p><p name="o2"><number extend="$r[2].s.submittedResponse"/></p><p name="o3"><boolean extend="$r[2].a.submittedResponse"/></p>
    <p name="tx"><text extend="$r[1].x.submittedResponse"/>|<text extend="$r[2].x.submittedResponse"/></p>
    <p name="c">$m.creditAchieved $f.creditAchieved $e.creditAchieved $i.creditAchieved|$r[1].s.creditAchieved $r[1].a.creditAchieved $r[1].x.creditAchieved|$r[2].s.creditAchieved $r[2].a.creditAchieved $r[2].x.creditAchieved</p>
expect: {}
steps:
    - { do: submit, name: m, expect: {} }
    - { do: submit, name: f, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: i, expect: { showsOf: [{ name: p, shows: "3|3|2" }, { name: q, shows: "2" }] } }
    - { do: submit, name: "r[1].s", expect: {} }
    - { do: submit, name: "r[1].a", expect: {} }
    - { do: submit, name: "r[1].x", expect: {} }
    - { do: submit, name: "r[2].s", expect: {} }
    - { do: submit, name: "r[2].a", expect: {} }
    - do: submit
      name: r[2].x
      expect: { showsOf: [{ name: o, shows: "2|true" }, { name: o2, shows: "＿" }, { name: o3, shows: "false" }, { name: tx, shows: "b|＿" }, { name: c, shows: "1 1 1 1|1 1 1|0 0 0" }] }
expectedFailures:
    js:
        ref: "#4565"
        reason: "a missing number response is recorded as NaN, not as a blank"
        fails:
            - "after step 10 (submit): o2 shows"
    cells:
        ref: "#4338, #3688, #4610"
        reason: "a missing boolean entry an award reads is recorded as a blank, not false, a text response is typed as a math, and a missing number is NaN after a reload"
        fails:
            - "after step 10 (submit): tx shows"
            - "after step 10 (submit): o3 shows"
            - "after a save and reload: <p>"
```

```yaml case
name: a choice input's place is a number response, missing until a choice is made, however it is named as a response
principle: [ANSWERS-2.1, answer.consider-as-responses]
doenetML: |
    <choiceInput name="c"><choice>a</choice><choice>b</choice></choiceInput><setup><number name="n">3</number><list name="l" type="number">1 2 3</list></setup>
    <answer name="a"><award><when>$c.selectedIndex = 2</when></award></answer>
    <answer name="k"><considerAsResponses>$n $c.selectedIndex</considerAsResponses><award><when>$n = 3</when></award></answer>
    <group name="g"><answer name="h"><considerAsResponses>$c.selectedIndex</considerAsResponses><award><when>true</when></award></answer></group>
    <answer name="w"><mathInput name="own" prefill="x"/><award referencesAreResponses="$n $l[2] $c.selectedIndex"><when>$own = x and <math>$n+1</math> = 4 and $l[2] = 2 and $c.selectedIndex = 2</when></award></answer>
    <answer name="z"><award referencesAreResponses="$c.selectedIndex"><when>$n = 3 and $c.selectedIndex = 2</when></award></answer>
    <p name="p"><number extend="$a.submittedResponse"/> $a.creditAchieved|<number extend="$g.h.submittedResponse"/> $g.h.creditAchieved|<number extend="$z.submittedResponse"/> $z.creditAchieved</p>
    <p name="q">$k.submittedResponses.n $k.numSubmittedResponses $k.creditAchieved|$w.submittedResponses.own $w.submittedResponses.n $w.numSubmittedResponses $w.creditAchieved</p>
expect: {}
steps:
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: k, expect: {} }
    - { do: submit, name: g.h, expect: {} }
    - { do: submit, name: w, expect: {} }
    - { do: submit, name: z, expect: { showsOf: [{ name: p, shows: "＿ 0|＿ 0|＿ 0" }, { name: q, shows: "3 2 1|x 3 4 0" }] } }
    - { do: choose, name: c, index: 2, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: k, expect: {} }
    - { do: submit, name: g.h, expect: {} }
    - { do: submit, name: w, expect: {} }
    - { do: submit, name: z, expect: { showsOf: [{ name: p, shows: "2 1|2 1|2 1" }, { name: q, shows: "3 2 1|x 3 4 1" }] } }
expectedFailures:
    js:
        ref: "#4565"
        reason: "a missing number response is recorded as NaN, not as a blank"
        fails:
            - "after step 5 (submit): p shows"
    cells:
        ref: "#4338"
        reason: "a choice input's place, a number and the answer's own input beside them aren't all recorded as responses"
        fails:
            - "after step 5 (submit): p shows"
            - "after step 5 (submit): q shows"
            - "after step 11 (submit): q shows"
```

```yaml case
name: a list's entry that isn't there is one response, missing, in an iteration, a group or a copy, and one that is there is its value
principle: [ANSWERS-2.1, VALUES-1.2]
doenetML: |
    <setup><list name="l" type="number">5 6 7</list><list name="ml">x y z</list><list name="t" type="text">a b c</list></setup><mathInput name="mi" prefill="6"/>
    <repeatForSequence name="r" from="2" to="4" step="2" valueName="v">
      <answer name="n"><award><when>$l[$v] = 6</when></award></answer><answer name="m"><award><when>$ml[$v] = y</when></award></answer><answer name="w"><award><when>$l[$v] = $mi</when></award></answer>
      <answer name="o" type="text"><textInput name="own" prefill="b"/><award referencesAreResponses="$t[$v]">$t[$v]</award></answer>
      <group name="g"><answer name="a"><award><when>$l[$v] = 6</when></award></answer></group><section name="s"><answer name="a"><award><when>$l[$v] = 6</when></award></answer></section><section name="s2" copy="$s"/>
      <answer name="k"><considerAsResponses>$l[$v]</considerAsResponses><award><when>true</when></award></answer>
    </repeatForSequence>
    <p name="p1">$r[1].n.submittedResponse|$r[1].m.submittedResponse|$r[1].g.a.submittedResponse|$r[1].s.a.submittedResponse|$r[1].s2.a.submittedResponse|$r[1].k.submittedResponse</p>
    <p name="p2">$r[2].n.submittedResponse|$r[2].m.submittedResponse|$r[2].g.a.submittedResponse|$r[2].s.a.submittedResponse|$r[2].s2.a.submittedResponse|$r[2].k.submittedResponse</p>
    <p name="c">$r[1].n.creditAchieved $r[1].m.creditAchieved $r[1].w.creditAchieved|$r[2].n.creditAchieved $r[2].m.creditAchieved $r[2].w.creditAchieved $r[2].k.creditAchieved</p><p name="n">$r[1].w.numSubmittedResponses $r[2].w.numSubmittedResponses</p><p name="o">$r[1].o.creditAchieved $r[1].o.numSubmittedResponses|$r[2].o.creditAchieved $r[2].o.numSubmittedResponses</p><p name="u">$r[1].o.submittedResponses|$r[2].o.submittedResponses</p>
expect: {}
steps:
    - { do: submit, name: "r[1].n", expect: {} }
    - { do: submit, name: "r[1].m", expect: {} }
    - { do: submit, name: "r[1].w", expect: {} }
    - { do: submit, name: "r[1].g.a", expect: {} }
    - { do: submit, name: "r[1].s.a", expect: {} }
    - { do: submit, name: "r[1].s2.a", expect: {} }
    - { do: submit, name: "r[2].n", expect: {} }
    - { do: submit, name: "r[2].m", expect: {} }
    - { do: submit, name: "r[2].w", expect: {} }
    - { do: submit, name: "r[2].g.a", expect: {} }
    - { do: submit, name: "r[2].s.a", expect: {} }
    - { do: submit, name: "r[2].s2.a", expect: {} }
    - { do: submit, name: "r[1].o", expect: {} }
    - { do: submit, name: "r[2].o", expect: { showsOf: [{ name: o, shows: "1 2|0 2" }, { name: u, shows: "b, b|b, ＿" }] } }
    - { do: submit, name: "r[1].k", expect: {} }
    - do: submit
      name: r[2].k
      expect: { showsOf: [{ name: p1, shows: "6|y|6|6|6|6" }, { name: p2, shows: "＿|＿|＿|＿|＿|＿" }, { name: c, shows: "1 1 1|0 0 0 0" }, { name: n, shows: "2 2" }] }
expectedFailures:
    js:
        ref: "#4565"
        reason: "a missing number response is recorded as NaN, not as a blank"
        fails:
            - "after step 16 (submit): p2 shows"
    cells:
        ref: "#3679, #4338"
        reason: "referencesAreResponses on an award is refused, and an entry an award reads isn't always recorded, so it isn't counted, shows a blank and can earn credit"
        fails:
            - 'after the load: unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 1 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 2 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 3 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 4 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 5 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 6 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 7 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 8 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 9 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 10 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 11 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 12 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 13 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - "after step 14 (submit): o shows"
            - "after step 14 (submit): u shows"
            - 'after step 14 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - 'after step 15 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - "after step 16 (submit): p1 shows"
            - "after step 16 (submit): c shows"
            - "after step 16 (submit): n shows"
            - 'after step 16 (submit): unexpected error cells-unsupported-attribute at "<award referencesAreResponses=\"$t[$v]\">$t[$v]</award>"'
            - "after a save and reload: <p>"
```

```yaml case
name: an award comparing two entries of a list at a repeat's index records both and credits them when equal, one past the end missing
principle: [ANSWERS-2.1, VALUES-1.3]
doenetML: |
    <setup><list name="l" type="number">1 2 2</list></setup>
    <repeatForSequence name="r" from="1" to="3" indexName="i"><answer name="a"><award><when>$l[$i] = $l[$i+1]</when></award></answer></repeatForSequence>
    <p name="p">$r[1].a.creditAchieved $r[2].a.creditAchieved $r[3].a.creditAchieved</p><p name="q">$r[1].a.numSubmittedResponses $r[2].a.numSubmittedResponses $r[3].a.numSubmittedResponses</p>
expect: {}
steps:
    - { do: submit, name: "r[1].a", expect: {} }
    - { do: submit, name: "r[2].a", expect: {} }
    - { do: submit, name: "r[3].a", expect: { showsOf: [{ name: p, shows: "0 1 0" }, { name: q, shows: "2 2 2" }] } }
expectedFailures:
    js:
        ref: "#4454"
        reason: "in the first iteration one response is counted, not two"
        fails:
            - "after step 3 (submit): q shows"
```

```yaml case
name: a property with no value now is a missing response of its type, a text or a number, and earns nothing
principle: [VALUES-2.3, ANSWERS-1.9]
doenetML: |
    <setup><answer><mathInput/><award name="w">1</award></answer></setup><graph><image name="im" source="a.png" decorative/></graph><mathInput name="mi" prefill="1"/>
    <booleanInput name="b" prefill="true"/><choiceInput name="ct"><choice>one</choice><conditionalContent condition="$b"><choice>two</choice></conditionalContent></choiceInput>
    <answer name="t"><award><when>$w.feedbackText != hello</when></award></answer><answer name="n"><award><when>$im.aspectRatio != 1</when></award></answer><answer name="c"><award><when>$ct.selectedValue != one</when></award></answer>
    <p name="p"><text extend="$t.submittedResponse"/> $t.creditAchieved</p><p name="q"><number extend="$n.submittedResponse"/> $n.creditAchieved</p><p name="s"><text extend="$c.submittedResponse"/> $c.creditAchieved</p>
expect: {}
steps:
    - { do: submit, name: t, expect: { showsOf: [{ name: p, shows: "＿ 0" }] } }
    - { do: submit, name: n, expect: { showsOf: [{ name: q, shows: "＿ 0" }] } }
    - { do: choose, name: ct, index: 2, expect: {} }
    - { do: submit, name: c, expect: { showsOf: [{ name: s, shows: "two 1" }] } }
    - { do: setBoolean, name: b, value: false, expect: {} }
    - { do: submit, name: c, expect: { showsOf: [{ name: s, shows: "＿ 0" }] } }
expectedFailures:
    js:
        ref: "#4448, #4565"
        reason: "the value of a choice no longer shown is recorded as an empty text, and a missing number as NaN, not as a blank"
        fails:
            - "after step 6 (submit): s shows"
            - "after step 2 (submit): q shows"
    cells:
        ref: "#4447, #3688, #4338, #4555"
        reason: "a conditionalContent among a choice input's choices is refused, a text response is typed as a math, and a property an award reads isn't recorded, so an answer with nothing entered earns credit; a feedbackText not written is an empty text, not a blank"
        fails:
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"ct\"'
            - "after step 1 (submit): p shows"
            - 'after step 1 (submit): unexpected error cells-unsupported at "<choiceInput name=\"ct\"'
            - "after step 2 (submit): q shows"
            - 'after step 2 (submit): unexpected error cells-unsupported at "<choiceInput name=\"ct\"'
            - "after step 3 (choose): Error"
            - "after a save and reload: <p>"
```

```yaml case
name: a missing boolean tag is one response, false, whether a considerAsResponses holds it, names it in a repeat's iteration, or an award names it
principle: [REFERENCES-1.1, answer.consider-as-responses]
doenetML: |
    <booleanInput name="show"/><conditionalContent name="cc"><case condition="$show"><boolean>true</boolean></case></conditionalContent><setup><number name="n">3</number></setup>
    <setup><repeatForSequence name="r" length="1"><boolean name="k" extend="$cc"/><text>t</text></repeatForSequence></setup>
    <answer name="a"><considerAsResponses>$n $r[1].k.value</considerAsResponses><award><when>$n = 3</when></award></answer>
    <answer name="c"><considerAsResponses><boolean extend="$cc"/> $n</considerAsResponses><award><when>$n = 3</when></award></answer>
    <answer name="e"><considerAsResponses><boolean extend="$cc"/></considerAsResponses><award><when>true</when></award></answer>
    <setup><boolean name="m" extend="$cc"/></setup><answer name="d"><award referencesAreResponses="$m"><when>$m</when></award></answer>
    <p name="p">$a.creditAchieved $c.creditAchieved</p><p name="q">$a.numSubmittedResponses $c.numSubmittedResponses</p><p name="s"><boolean extend="$d.submittedResponse"/> $d.creditAchieved</p><p name="t"><boolean extend="$e.submittedResponse"/></p>
expect:
    diagnostics: &d
        - { level: info, marks: '<boolean name="k" extend="$cc"/>' }
        - { level: info, marks: '<boolean extend="$cc"/>' }
        - { level: info, marks: '<boolean extend="$cc"/>' }
        - { level: info, marks: '<boolean name="m" extend="$cc"/>' }
steps:
    - { do: submit, name: a, expect: { diagnostics: *d } }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "1 1" }, { name: q, shows: "2 2" }], diagnostics: *d } }
    - { do: submit, name: e, expect: { showsOf: [{ name: t, shows: "false" }], diagnostics: *d } }
    - { do: submit, name: d, expect: { showsOf: [{ name: s, shows: "false 0" }], diagnostics: *d } }
expectedFailures:
    cells:
        ref: "#4457, #3680"
        reason: "a boolean made from a conditionalContent is refused, and a considerAsResponses naming one too, so each answer is an error"
        fails:
            - 'after the load: no info at "<boolean name=\"k\" extend=\"$cc\"/>"'
            - 'after the load: no info at "<boolean extend=\"$cc\"/>"'
            - 'after the load: no info at "<boolean name=\"m\" extend=\"$cc\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<boolean name=\"k\" extend=\"$cc\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"c\"'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"e\"'
            - 'after the load: unexpected error doenet-e0065 at "<boolean name=\"m\" extend=\"$cc\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"d\"'
            - 'after the load: unexpected error cells-boxed-referent at "<boolean extend=\"$d.submittedResponse\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<boolean extend=\"$e.submittedResponse\"/>"'
            - "after step 1 (submit): Error"
```

### TYPES-2.3: a type that can't be decided is an error at load

**Rule.** Where what is written doesn't decide a type, a reference that needs it is an error at
load, at the reference. In practice it is an answer's responses of more than one type, in places
known only as the document runs: made by a `<repeat>` or a `<select>` in an award, or beside a
list whose length can change. The reference is the error, whether it is bare, made into a tag or
in an expression; the answer still grades, and its inputs can still be read.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi"/><textInput name="ti"/><answer name="a"><award><when><repeat for="1 2" valueName="v"><math isResponse>$v$mi</math></repeat><text isResponse>$ti</text></when></award></answer><p>$a.currentResponses</p>` | error at `$a.currentResponses`: shows `[] [] [answer]`, then an error box in the `<p>` |

**Exceptions.**
- A response whose type is decided, though only the run time orders it: TYPES-2.2 (it is to be
  typed, not an error).
- A type a reference reaches through a choice: CHOICES-1.5.

**Related.** TYPES-1.1, TYPES-2.2, REFERENCES-2.2, DIAGNOSTICS-1.1, DIAGNOSTICS-2.7.

**Status.** Known violations: #2646 (some of these errors are for types the DoenetML decides; a
reference to an undecided type that only the run time finds makes nothing, with no diagnostic).

**Cases.**

```yaml case
name: "responses of two types in places known only as the document runs: the reference is the error"
doenetML: <mathInput name="mi"/><textInput name="ti"/><answer name="a"><award><when><repeat for="1 2" valueName="v"><math isResponse>$v$mi</math></repeat><text isResponse>$ti</text></when></award></answer><p>$a.currentResponses</p>
expect:
    shows: "[] [] [answer] ⟦e0091⟧"
    diagnostics:
        - { level: error, marks: $a.currentResponses, code: doenet-e0091 }
expectedFailures:
    cells:
        ref: "#3715"
        reason: "a <repeat> inside a <when> is unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$a.currentResponses"'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><award><when><repeat'
```

```yaml case
name: responses from a conditional with no else have no place, so a reference to them all is an error
doenetML: |
    <booleanInput name="b"/>
    <answer name="ans"><considerAsResponses><conditionalContent><case condition="$b"><math>x</math></case></conditionalContent><text>a</text></considerAsResponses><award><when>true</when></award></answer>
    <p>$ans</p>
expect:
    shows: "[false] [answer] ⟦e0091⟧"
    diagnostics:
        - { level: error, marks: $ans, code: doenet-e0091 }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming a conditionalContent is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$ans'
            - 'unexpected error cells-unsupported at "<answer name=\"ans\"><considerAsResponses><'
```

```yaml case
name: responses a select in an award makes are not typed; a copy of the answer is no error, and it grades
doenetML: |
    <mathInput name="mi" prefill="x"/> <textInput name="ti" prefill="t"/>
    <answer name="a1"><award><when><select><option><text isResponse>$ti</text></option><option><text isResponse>$ti</text></option></select> = t and <math isResponse>$mi</math> = x</when></award></answer>
    <p>$a1</p><answer name="a2" copy="$a1"/><p>$a1.creditAchieved</p>
expect:
    shows: "[x] [t] [answer] ⟦e0091⟧ [answer] 0"
    diagnostics:
        - { level: error, marks: $a1, code: doenet-e0091 }
steps:
    - do: submit
      name: a1
      expect:
          shows: "[x] [t] [answer] ⟦e0091⟧ [answer] 1"
          diagnostics:
              - { level: error, marks: $a1, code: doenet-e0091 }
expectedFailures:
    cells:
        ref: "#3715"
        reason: "a <select> inside a <when> is refused, so the copy of that answer is refused with it"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$a1'
            - 'unexpected error cells-unsupported at "<answer name=\"a1\"><award><when><select><'
            - 'unexpected error cells-boxed-referent at "<answer name=\"a2\" copy=\"$a1\"/>'
            - "after step 1 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: a tag made from an answer whose responses aren't typed is the error, as the bare reference is
doenetML: |
    <mathInput name="mi" prefill="(1,2)"/><textInput name="ti" prefill="t"/>
    <answer name="a"><award><when><math isResponse>$mi</math> <select><option><text isResponse>$ti</text></option><option><text isResponse>$ti</text></option></select></when></award></answer>
    <p><point extend="$a"/></p><p><text extend="$a"/></p><answer name="a2" copy="$a"/>
expect:
    diagnostics:
        - { level: error, marks: <point extend="$a"/>, code: doenet-e0091 }
        - { level: error, marks: <text extend="$a"/>, code: doenet-e0091 }
expectedFailures:
    cells:
        ref: "#3715"
        reason: "a select inside a when is refused, so the answer and its copy are error boxes"
        fails:
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><award><when>'
            - 'after the load: unexpected error cells-boxed-referent at "<answer name=\"a2\" copy=\"$a\"/>"'
```

### TYPES-2.4: saved state never decides a type

**Rule.** A type is the DoenetML's, so a reload gives the type the DoenetML gives, whatever was
saved, and saved state carries no type (SAVING-2.3).

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hi</when></award></answer><p><math extend="$a.currentResponses.mi"/></p><point extend="$a.currentResponses.ti"/>` | error at `<point extend="$a.currentResponses.ti"/>`. Typing `x` into `mi` shows `x` in the `<p>`; after a reload, it still shows `x` and the same error |

**Related.** TYPES-1.1, SAVING-2.1, SAVING-2.3.

**Status.** Holds.

**Cases.**

```yaml case
name: a reload gives the types the DoenetML gives
doenetML: <answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hi</when></award></answer><p><math extend="$a.currentResponses.mi"/> <math extend="$a.submittedResponses.mi"/></p><point extend="$a.currentResponses.ti"/><point extend="$a.submittedResponses.ti"/>
expect:
    shows: "[answer] ＿ ＿ ⟦e0065⟧ ⟦e0065⟧"
    diagnostics:
        - { level: error, marks: <point extend="$a.currentResponses.ti"/>, code: doenet-e0065 }
        - { level: error, marks: <point extend="$a.submittedResponses.ti"/>, code: doenet-e0065 }
steps:
    - do: typeMath
      name: mi
      value: x
      expect:
          shows: "[answer] x ＿ ⟦e0065⟧ ⟦e0065⟧"
          diagnostics:
              - { level: error, marks: <point extend="$a.currentResponses.ti"/>, code: doenet-e0065 }
              - { level: error, marks: <point extend="$a.submittedResponses.ti"/>, code: doenet-e0065 }
    - do: typeText
      name: ti
      value: hi
      expect:
          diagnostics:
              - { level: error, marks: <point extend="$a.currentResponses.ti"/>, code: doenet-e0065 }
              - { level: error, marks: <point extend="$a.submittedResponses.ti"/>, code: doenet-e0065 }
    - do: submit
      name: a
      expect:
          shows: "[answer] x x ⟦e0065⟧ ⟦e0065⟧"
          diagnostics:
              - { level: error, marks: <point extend="$a.currentResponses.ti"/>, code: doenet-e0065 }
              - { level: error, marks: <point extend="$a.submittedResponses.ti"/>, code: doenet-e0065 }
    - do: reload
      expect:
          shows: "[answer] x x ⟦e0065⟧ ⟦e0065⟧"
          diagnostics:
              - { level: error, marks: <point extend="$a.currentResponses.ti"/>, code: doenet-e0065 }
              - { level: error, marks: <point extend="$a.submittedResponses.ti"/>, code: doenet-e0065 }
```

### TYPES-2.5: a type, tag or property named in an attribute is written literally

**Rule.** An attribute that says what type a component's values are (`type` on `<select>`,
`<sequence>`, `<repeat>`, `<sort>`, `<list>`, `<answer>`, `<updateValue>`, …), which tag to take
(`<collect componentType>`, `<dataFrame columnTypes>`), which property to read
(`<sort sortByProp>`), whether a value is one value or a list (`<choiceInput selectMultiple>`,
`<mathInput list>`), or how a `<math>` reads its content (`format`, `splitSymbols`,
`functionSymbols`, `parseScientificNotation`), a `<mathInput>` its entry (`splitSymbols`, `functionSymbols`,
`parseScientificNotation`, `unionFromU`), and an `<answer>` or an `<award>` its content and the
input the answer adds (`splitSymbols`, `parseScientificNotation`), is read when the document loads,
before any reference. A reference there is an error at the
attribute: `type="$t"` and `componentType="$t"` are errors alike, and the tag is made without
the attribute (DIAGNOSTICS-2.8). A type named this way is a tag name, matched exactly
(NAMES-1.1): `type="Text"` is applied as `text` with a warning for one release, as
`componentType="Math"` is, and then becomes an error. `letters`, which a `<sequence>`, a
`<repeatForSequence>`, a `<selectFromSequence>` and an `<animateFromSequence>` take beside the tag
names, is matched the same way.

**Examples.**
| Written | Result |
|---|---|
| `<text name="t">text</text><select type="$t">a b</select>` | error at `type="$t"` |
| `<text name="p">x</text><sort sortByProp="$p"><point>(2,1)</point><point>(1,2)</point></sort>` | error at `sortByProp="$p"` |
| `<group name="g"><math>x</math></group><text name="t">math</text><collect componentType="$t" from="$g"/>` | error at `componentType="$t"` |
| `<boolean name="b">true</boolean><choiceInput selectMultiple="$b"><choice>a</choice><choice>b</choice></choiceInput>` | error at `selectMultiple="$b"` |
| `<text name="t">latex</text><math format="$t">pi x</math>` | shows `latex πx`, an error at `format="$t"`: the math reads its content as text, where `pi` is π (as LaTeX it would be `p i x`) |
| `<boolean name="b">false</boolean><math splitSymbols="$b">xyz</math>` | shows `false x y z`, an error at `splitSymbols="$b"` |
| `<select name="s" type="Text">a b</select><point extend="$s"/>` | warning at `type="Text"`; the values are texts, so error at `<point extend="$s"/>` |
| `<p><sequence type="LETTERS" from="a" to="c"/></p>` | shows `a, b, c`, a warning at `type="LETTERS"` |

**Exceptions.** Three attributes named `type` choose a kind of something, not a type, and are
keywords that may be one reference (ATTRIBUTES-1.2), like `simplify`: `<chart type>` (`bar`, …),
a sampler's distribution (`<sampleRandomNumbers type="uniform">`) and `<extractMath type>`.

**Why.** So every type is in what is written (TYPES-2.1), and an author meets one rule wherever a
type is named.

**Related.** TYPES-2.1, NAMES-1.1, DIAGNOSTICS-2.8, ATTRIBUTES-1.2.

**Status.** Known violations: #2647 (`<collect componentType>` and `<dataFrame columnTypes>` take a
reference; a type in another case is `w0145` and read as no type, or, on an `<answer>` or an
`<updateValue>`, applied with no warning), #2756 (`selectMultiple` takes a
reference), #3482 (a `<math>`'s `format`, `splitSymbols`, `functionSymbols` and
`parseScientificNotation`, and an `<answer>`'s or an `<award>`'s `splitSymbols` and
`parseScientificNotation`, take a reference), #3629 (a `<mathInput>`'s reading settings take a
reference), #4566 and #4567 (a type in another case has no warning: of a `<sequence>` and the tags
like it in the JavaScript core, and of any but a `<list>` in the cells core).

**Cases.**

```yaml case
name: a select's type written with a reference is an error at the attribute
doenetML: <text name="t">text</text><select type="$t">a b</select>
expect:
    diagnostics:
        - { level: error, marks: type="$t", code: doenet-e0090 }
```

```yaml case
name: a sort's sortByProp written with a reference is an error at the attribute
doenetML: <text name="p">x</text><sort sortByProp="$p"><point>(2,1)</point><point>(1,2)</point></sort>
expect:
    diagnostics:
        - { level: error, marks: sortByProp="$p", code: doenet-e0090 }
```

```yaml case
name: a collect's componentType written with a reference is an error at the attribute
doenetML: <group name="g"><math>x</math></group><text name="t">math</text><collect componentType="$t" from="$g"/>
expect:
    diagnostics:
        - { level: error, marks: componentType="$t", code: doenet-e0090 }
expectedFailures:
    js:
        ref: "#2647"
        reason: "componentType takes a reference, matched as the document runs"
        fails:
            - 'after the load: no error at "componentType=\"$t\""'
```

```yaml case
name: a choice input's selectMultiple written with a reference is an error at the attribute
doenetML: <boolean name="b">true</boolean><choiceInput selectMultiple="$b"><choice>a</choice><choice>b</choice></choiceInput>
expect:
    diagnostics:
        - { level: error, marks: selectMultiple="$b", code: doenet-e0090 }
expectedFailures:
    js:
        ref: "#2756"
        reason: "selectMultiple takes a reference"
        fails:
            - 'after the load: no error at "selectMultiple=\"$b\""'
```

```yaml case
name: how a math reads its content, written with a reference, is an error at the attribute
doenetML: |
    <text name="t">latex</text><boolean name="b">false</boolean><text name="f">h</text>
    <p><math format="$t">pi x</math>|<math splitSymbols="$b">xyz</math>|<math functionSymbols="$f">h(x)</math></p>
expect:
    shows: 'latex false h \pi x ⟦⟧|x y z ⟦⟧|h x ⟦⟧'
    diagnostics:
        - { level: error, marks: format="$t" }
        - { level: error, marks: splitSymbols="$b" }
        - { level: error, marks: functionSymbols="$f" }
expectedFailures:
    js:
        ref: "#3482"
        reason: "each attribute follows its reference, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "format=\"$t\""'
            - 'after the load: no error at "splitSymbols=\"$b\""'
            - 'after the load: no error at "functionSymbols=\"$f\""'
    cells:
        ref: "#3482"
        reason: "the math isn't made: its error box stands in its place"
        fails:
            - "after the load: shows"
```

```yaml case
principle: NAMES-1.1
name: a type in another case is applied, with a warning
doenetML: <select name="s" type="Text">a b</select><point extend="$s"/>
expect:
    diagnostics:
        - { level: warning, marks: type="Text", code: doenet-w0197 }
        - { level: error, marks: <point extend="$s"/>, code: doenet-e0065 }
expectedFailures:
    js:
        ref: "#2647"
        reason: 'type="Text" is w0145 and read as no type, so the values are maths, and the point made from them is missing, with an info (i0053), not an error'
        fails:
            - 'after the load: no error at "<point extend=\"$s\"/>"'
            - 'after the load: unexpected info doenet-i0053 at "<point extend=\"$s\"/>"'
    cells:
        ref: "#3163"
        reason: 'type="Text" is w0145 and read as no type, so the values are maths, and the point made from them is missing, with an info (i0053), not an error'
        fails:
            - 'after the load: no error at "<point extend=\"$s\"/>"'
            - 'after the load: unexpected info doenet-i0053 at "$s"'
```

```yaml case
name: a math's parseScientificNotation written with a reference is an error at the attribute
doenetML: <boolean name="b">true</boolean><p name="p"><math parseScientificNotation="$b">2E3</math></p>
expect:
    showsOf: [{ name: p, shows: '2 \operatorname{E3} ⟦⟧' }]
    diagnostics: [{ level: error, marks: parseScientificNotation="$b" }]
expectedFailures:
    js:
        ref: "#3482"
        reason: "the attribute follows its reference, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "parseScientificNotation=\"$b\""'
    cells:
        ref: "#3482"
        reason: "the math isn't made: its error box stands in its place"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a sequence's type in another case is applied, with a warning, and so is a shuffle's or a sort's
doenetML: |
    <p name="p"><sequence type="LETTERS" from="a" to="c"/></p><p name="q"><repeatForSequence type="Letters" from="a" to="b" valueName="v">$v</repeatForSequence></p><p name="r"><selectFromSequence type="lEtters" from="a" to="a"/></p><p name="s"><shuffle type="Number">1 1</shuffle></p><p name="t"><sort type="Text">b a</sort></p>
    <text name="x">a</text><animateFromSequence name="an" target="$x" type="letterS" from="a" to="c"/>
expect:
    showsOf: [{ name: p, shows: "a, b, c" }, { name: q, shows: "a, b" }, { name: r, shows: "a" }, { name: s, shows: "1, 1" }, { name: t, shows: "a, b" }]
    diagnostics: [{ level: warning, marks: type="LETTERS" }, { level: warning, marks: type="Letters" }, { level: warning, marks: type="lEtters" }, { level: warning, marks: type="Number" }, { level: warning, marks: type="Text" }, { level: warning, marks: type="letterS" }]
expectedFailures:
    js:
        ref: "#4566, #2647"
        reason: "the type of a sequence is applied with no warning, and a shuffle's or a sort's is ignored"
        fails:
            - 'after the load: no warning at "type=\"LETTERS\""'
            - 'after the load: no warning at "type=\"Letters\""'
            - 'after the load: no warning at "type=\"lEtters\""'
            - 'after the load: no warning at "type=\"Number\""'
            - 'after the load: no warning at "type=\"Text\""'
            - 'after the load: no warning at "type=\"letterS\""'
            - 'after the load: unexpected warning doenet-w0145 at "<shuffle type=\"Number\">1 1</shuffle>"'
            - 'after the load: unexpected warning doenet-w0145 at "<sort type=\"Text\">b a</sort>"'
    cells:
        ref: "#4567"
        reason: "the type is applied with no warning"
        fails:
            - 'after the load: no warning at "type=\"LETTERS\""'
            - 'after the load: no warning at "type=\"Letters\""'
            - 'after the load: no warning at "type=\"lEtters\""'
            - 'after the load: no warning at "type=\"Number\""'
            - 'after the load: no warning at "type=\"Text\""'
            - 'after the load: no warning at "type=\"letterS\""'
```

### TYPES-2.6: plain text in a list is maths unless `type` says otherwise, typed at load

**Rule.** Plain text written as a list's items is cut into pieces and typed when the document
loads, by a `type` when one is written, which always wins, and otherwise as maths. This holds
wherever plain text gives items: a `<list>` (LISTS-1.8), a `<repeat>`'s `for`, `<select>`'s text,
and the tags that compare or count values (`<sort>`, `<sortIndices>`, `<shuffle>`, `<argMin>`,
`<argMax>`, `<indexOf>`, `<searchSorted>`, `<tally>`, `<binCounts>`). No kind is detected from
the pieces: numbers are floating point, so `1/3` would turn into `0.3333…`, and what a list shows
would change as one piece changed. Maths compare as LISTS-2.5 says: those with a numerical value
by value, before those without, which compare by their text. A math keeps its value only: `007`
is `7`. `type="number"` asks for numbers, and words need `type="text"`: as maths, `apple` is a
product of letters. A piece that doesn't parse (`x²`) is a blank with the diagnostic the same text
gives in a `<math>` (VALUES-1.2, DIAGNOSTICS-2.2): a warning, at the tag holding the piece, which
has no tag of its own. A piece `＿` is a blank with no diagnostic, as `<math>＿</math>` is.

Components in those tags are typed by their tags, and a `<number>` beside a `<text>` in a
`<markers>`, or in a `<tally>` with no `type`, is an error at the tag, as LISTS-2.5 makes it for
`<sort>`; a `type` written on a `<tally>` converts them, as on a `<list>` (LISTS-2.5). Plain text
is never such a mix.

**Examples.**
| Written | Result |
|---|---|
| `<sort>10 2 1</sort>` | shows `1, 2, 10` |
| `<sort>10 9 x</sort>` | shows `9, 10, x` |
| `<sort>b 10 a</sort>` | shows `10, a, b` |
| `<indexOf target="b">a b c</indexOf>` | shows `2` |
| `<sort type="text">10 2 1</sort>` | shows `1, 10, 2` |
| `<sort type="text">banana apple</sort>` | shows `apple, banana` |
| `<sort>007 3</sort>` | shows `3, 7` |
| `<sort type="text">007 3</sort>` | shows `007, 3` |
| `<tally><number>1</number><text>a</text></tally>` | error at the `<tally>`, an error box in its place |
| `<repeat for="1 x" valueName="v"><math>2$v</math></repeat>` | shows `2 1, 2 x`: both pieces are maths |
| `<sort>x² 1 a</sort>` | shows `1, a, ＿`, a warning at the `<sort>` |
| `<indexOf target="＿">＿ y</indexOf>` | shows `0`: a blank equals nothing |

**Exceptions.**
- In an `<answer>`'s awards, plain text is read as the answer's type: ANSWERS-1.3.
- A `<sort>` or `<shuffle>` of components of more than one type, and a `type` written on one: LISTS-2.5.
- How text is cut into pieces: LISTS-1.6.
- A `target` of `<searchSorted>` or `<indexOf>` that doesn't parse has its one warning at `target`,
  the text that causes it (DIAGNOSTICS-2.4), not at the tag: LISTS-2.12. "At the tag" is for a
  piece of the tag's content, which has nothing smaller to mark.

**Related.** TYPES-2.1, LISTS-2.5, LISTS-1.6, LISTS-1.8, LISTS-2.12, REPEATS-2.1, ANSWERS-1.3.

**Status.** Holds on the JavaScript core. Known violations: #3163 (the cells core reads the pieces
in a `<sort>` as texts, so `<sort>10 9 x</sort>` shows `10, 9, x`, and an `<indexOf>` of them
shows nothing; a number beside a text in a `<tally>` is counted, not an error), #2581 (the
JavaScript core gives no warning for a piece that doesn't parse), #4616 (the cells core: no
warning for a piece that doesn't parse in a `<tally>` or a `<sort>`, and a warning for `＿` in an
`<indexOf>` or a `<searchSorted>`), #1965 (both cores place a `<searchSorted>`'s blank target).

**Cases.**

```yaml case
name: plain text in a sort is maths, which sort by value
doenetML: <sort>10 2 1</sort>
expect: { shows: "1, 2, 10" }
```

```yaml case
principle: LISTS-2.5
name: a piece that is no number leaves the others maths, sorted by value before it
doenetML: <sort>10 9 x</sort>
expect: { shows: "9, 10, x" }
```

```yaml case
principle: LISTS-2.5
name: maths with no numerical value sort by their text, after those with one
doenetML: <sort>b 10 a</sort>
expect: { shows: "10, a, b" }
```

```yaml case
name: plain text in an index operator is maths, like its target
doenetML: <indexOf target="b">a b c</indexOf>
expect: { shows: "2" }
```

```yaml case
name: words in a sort need type text
doenetML: <sort type="text">banana apple</sort>
expect: { shows: "apple, banana" }
```

```yaml case
name: a written type wins
doenetML: <sort type="text">10 2 1</sort>
expect: { shows: "1, 10, 2" }
```

```yaml case
name: a math keeps its value only
doenetML: <sort>007 3</sort>
expect: { shows: "3, 7" }
```

```yaml case
name: a text keeps what is written
doenetML: <sort type="text">007 3</sort>
expect: { shows: "007, 3" }
```

```yaml case
name: a repeat's text is math
doenetML: <repeat for="1 x" valueName="v"><math>2$v</math></repeat>
expect: { shows: "2 1, 2 x" }
```

```yaml case
principle: LISTS-2.5
name: a number beside a text in a tally is an error at the tally
doenetML: <tally><number>1</number><text>a</text></tally>
expect:
    shows: ⟦e0076⟧
    diagnostics:
        - level: error
          marks: <tally><number>1</number><text>a</text></tally>
          code: doenet-e0076
```

```yaml case
principle: LISTS-2.5
name: plain text in a sort is maths, letters, numbers beside a letter, tuples, words and fractions, and a written type text makes texts, through a reload
doenetML: |
    <p><sort>b a c</sort></p>
    <p><sort>10 9 x</sort></p>
    <p><sort>(3,4) (1,2)</sort></p>
    <p><sort>banana apple</sort></p>
    <p><sort type="text">banana apple</sort></p>
    <p><sort type="text">10 9 x</sort></p>
    <p><sort>3 1 2</sort></p>
    <p><sort>1/3 1/4</sort></p>
expect: { shows: "a, b, c 9, 10, x (1, 2), (3, 4) a p p l e, b a n a n a apple, banana 10, 9, x 1, 2, 3 \\frac{1}{4}, \\frac{1}{3}" }
steps:
    - { do: reload, expect: { shows: "a, b, c 9, 10, x (1, 2), (3, 4) a p p l e, b a n a n a apple, banana 10, 9, x 1, 2, 3 \\frac{1}{4}, \\frac{1}{3}" } }
expectedFailures:
    cells:
        ref: "#4535"
        reason: "fractions written as text in a sort are shown as decimals, 0.25, 0.333"
        fails:
            - "after the load: shows"
            - "after step 1 (reload): shows"
```

```yaml case
principle: LISTS-2.5
name: an index into a sort or a shuffle of tuples written as text is a math, in a list beside a math, through a reload
doenetML: |
    <setup><sort name="so">(3,4) (1,2)</sort><shuffle name="sh">(5,6) (7,8)</shuffle></setup>
    <p><list>$so[1] $so[2]</list></p>
    <p><list>$sh[1] $sh[2]</list> | <list>$sh[1] <math>z</math></list></p>
expect: { shows: "(1, 2), (3, 4) «a», «b» | «a», z" }
steps:
    - { do: reload, expect: { shows: "(1, 2), (3, 4) «a», «b» | «a», z" } }
```

```yaml case
principle: LISTS-2.5
name: plain text in a shuffle is maths, tuples and letters, and a written type text makes texts, through a reload
doenetML: |
    <p><shuffle name="sh1">(1,2) (3,4)</shuffle></p>
    <p><shuffle name="sh2">10 9 x</shuffle></p>
    <p><shuffle name="sh3" type="text">banana apple</shuffle></p>
    <p><sort>$sh1</sort> | <sort>$sh2</sort> | <sort type="text">$sh3</sort></p>
    <shuffle name="sh">a b</shuffle><list>$sh <text>c</text></list>
expect:
    shows: "«a» «b» «c» (1, 2), (3, 4) | 9, 10, x | apple, banana «d» ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <list>$sh <text>c</text></list>, code: doenet-e0076 }
steps:
    - do: reload
      expect:
          shows: "«a» «b» «c» (1, 2), (3, 4) | 9, 10, x | apple, banana «d» ⟦e0076⟧"
          diagnostics:
              - { level: error, marks: <list>$sh <text>c</text></list>, code: doenet-e0076 }
expectedFailures:
    cells:
        ref: "#4185, #3855"
        reason: "a sort of a shuffle reads the wrong values, and a text beside a shuffle's items is no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<list>$sh <text>c</text></list>"'
            - "after step 1 (reload): shows"
            - 'after step 1 (reload): no error at "<list>$sh <text>c</text></list>"'
```

```yaml case
principle: LISTS-2.5
name: plain text in a sortIndices, an indexOf, an argMin, an argMax and a searchSorted is maths, ordered as a sort orders them, and a written type text makes texts, through a reload
doenetML: |
    <p><sortIndices>10 9 x</sortIndices> | <sortIndices>(3,4) (1,2)</sortIndices> | <sortIndices>b a c</sortIndices> | <sortIndices type="text">10 9 x</sortIndices></p>
    <p><indexOf target="b">a b c</indexOf> <indexOf target="(1,2)">(3,4) (1,2)</indexOf> <indexOf target="1/2">0.5 1</indexOf> <indexOf type="text" target="b">a b c</indexOf> <indexOf type="text" target="apple">banana apple</indexOf></p>
    <p><argMin>10 9 x</argMin> <argMax>10 9 x</argMax> <argMin>b a c</argMin> <argMin type="text">10 9 x</argMin></p>
    <p><searchSorted target="9.5">9 10 x</searchSorted> <searchSorted target="b">a b c</searchSorted> <searchSorted target="y">9 10 x z</searchSorted></p>
expect: { shows: "2, 1, 3 | 2, 1 | 2, 1, 3 | 1, 2, 3 2 2 1 2 2 2 3 2 1 2 2 4" }
steps:
    - { do: reload, expect: { shows: "2, 1, 3 | 2, 1 | 2, 1, 3 | 1, 2, 3 2 2 1 2 2 2 3 2 1 2 2 4" } }
expectedFailures:
    cells:
        ref: "#4535"
        reason: "an argMin of 10 9 x gives 1, and a searchSorted takes a symbol after numbers as out of order, 0 with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0164 at "<searchSorted target=\"9.5\">9 10 x</'
            - 'after the load: unexpected warning doenet-w0164 at "<searchSorted target=\"y\">9 10 x z</'
            - "after step 1 (reload): shows"
            - 'after step 1 (reload): unexpected warning doenet-w0164 at "<searchSorted target=\"9.5\">9 10 x</'
            - 'after step 1 (reload): unexpected warning doenet-w0164 at "<searchSorted target=\"y\">9 10 x z</'
```

```yaml case
principle: [VALUES-1.2, DIAGNOSTICS-2.2, LISTS-2.5]
name: a piece that doesn't parse is a blank, with a warning at the tag holding it, and a piece ＿ a blank with none, through a reload
doenetML: |
    <setup><math name="e"/></setup>
    <p name="i1"><indexOf target="x²">＿ y</indexOf></p>
    <p name="i2"><indexOf target="＿">＿ y</indexOf></p>
    <p name="i3"><indexOf target="y ＿">x² y</indexOf></p>
    <p name="t1"><tally>x² ＿ x</tally></p>
    <p name="t2"><tally>＿ a+＿ a+＿</tally></p>
    <p name="c1"><tally categories="＿">x² ＿ $e</tally></p>
    <p name="c2"><tally categories="x ＿">x ＿ x²</tally></p>
    <p name="c3"><tally categories="＿ ＿">＿</tally></p>
    <p name="c4"><tally type="math" categories="＿ x²">＿</tally></p>
    <p name="c5"><tally categories="x²">＿ $e</tally></p>
    <p name="s1"><searchSorted target="x²">1 ＿ ＿</searchSorted></p>
    <p name="s2"><searchSorted target="1" side="right">1 1 x²</searchSorted></p>
    <p name="o1"><sort>x² 1 ＿ a</sort></p>
    <p name="o2"><sortIndices>x² 1 ＿ a</sortIndices></p>
    <p name="o3"><sort>a+＿ b</sort></p>
    <p name="o4"><sortIndices>＿ a+＿ x² b</sortIndices></p>
expect:
    showsOf:
        - { name: i1, shows: "0" }
        - { name: i2, shows: "0" }
        - { name: i3, shows: "2, 0" }
        - { name: t1, shows: "1" }
        - { name: t2, shows: "" }
        - { name: c1, shows: "0" }
        - { name: c2, shows: "1, 0" }
        - { name: c3, shows: "0, 0" }
        - { name: c4, shows: "0, 0" }
        - { name: c5, shows: "0" }
        - { name: s1, shows: "0" }
        - { name: s2, shows: "3" }
        - { name: o1, shows: "1, a, ＿, ＿" }
        - { name: o2, shows: "2, 4, 1, 3" }
        - { name: o3, shows: "b, a + ＿" }
        - { name: o4, shows: "4, 1, 2, 3" }
    diagnostics:
        - { level: warning, marks: 'target="x²"' }
        - { level: warning, marks: '<indexOf target="y ＿">x² y</indexOf>' }
        - { level: warning, marks: '<tally>x² ＿ x</tally>' }
        - { level: warning, marks: '<tally categories="＿">x² ＿ $e</tally>' }
        - { level: warning, marks: '<tally categories="x ＿">x ＿ x²</tally>' }
        - { level: warning, marks: '<tally type="math" categories="＿ x²">＿</tally>' }
        - { level: warning, marks: '<tally categories="x²">＿ $e</tally>' }
        - { level: warning, marks: 'target="x²"' }
        - { level: warning, marks: '<searchSorted target="1" side="right">1 1 x²</searchSorted>' }
        - { level: warning, marks: '<sort>x² 1 ＿ a</sort>' }
        - { level: warning, marks: '<sortIndices>x² 1 ＿ a</sortIndices>' }
        - { level: warning, marks: '<sortIndices>＿ a+＿ x² b</sortIndices>' }
        - { level: info, marks: '<tally categories="＿">x² ＿ $e</tally>', code: doenet-i0050 }
        - { level: info, marks: '<tally categories="x ＿">x ＿ x²</tally>', code: doenet-i0050 }
        - { level: info, marks: '<tally categories="＿ ＿">＿</tally>', code: doenet-i0050 }
        - { level: info, marks: '<tally type="math" categories="＿ x²">＿</tally>', code: doenet-i0050 }
        - { level: info, marks: '<tally categories="x²">＿ $e</tally>', code: doenet-i0050 }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: i1, shows: "0" }
              - { name: i2, shows: "0" }
              - { name: i3, shows: "2, 0" }
              - { name: t1, shows: "1" }
              - { name: t2, shows: "" }
              - { name: c1, shows: "0" }
              - { name: c2, shows: "1, 0" }
              - { name: c3, shows: "0, 0" }
              - { name: c4, shows: "0, 0" }
              - { name: c5, shows: "0" }
              - { name: s1, shows: "0" }
              - { name: s2, shows: "3" }
              - { name: o1, shows: "1, a, ＿, ＿" }
              - { name: o2, shows: "2, 4, 1, 3" }
              - { name: o3, shows: "b, a + ＿" }
              - { name: o4, shows: "4, 1, 2, 3" }
          diagnostics:
              - { level: warning, marks: 'target="x²"' }
              - { level: warning, marks: '<indexOf target="y ＿">x² y</indexOf>' }
              - { level: warning, marks: '<tally>x² ＿ x</tally>' }
              - { level: warning, marks: '<tally categories="＿">x² ＿ $e</tally>' }
              - { level: warning, marks: '<tally categories="x ＿">x ＿ x²</tally>' }
              - { level: warning, marks: '<tally type="math" categories="＿ x²">＿</tally>' }
              - { level: warning, marks: '<tally categories="x²">＿ $e</tally>' }
              - { level: warning, marks: 'target="x²"' }
              - { level: warning, marks: '<searchSorted target="1" side="right">1 1 x²</searchSorted>' }
              - { level: warning, marks: '<sort>x² 1 ＿ a</sort>' }
              - { level: warning, marks: '<sortIndices>x² 1 ＿ a</sortIndices>' }
              - { level: warning, marks: '<sortIndices>＿ a+＿ x² b</sortIndices>' }
              - { level: info, marks: '<tally categories="＿">x² ＿ $e</tally>', code: doenet-i0050 }
              - { level: info, marks: '<tally categories="x ＿">x ＿ x²</tally>', code: doenet-i0050 }
              - { level: info, marks: '<tally categories="＿ ＿">＿</tally>', code: doenet-i0050 }
              - { level: info, marks: '<tally type="math" categories="＿ x²">＿</tally>', code: doenet-i0050 }
              - { level: info, marks: '<tally categories="x²">＿ $e</tally>', code: doenet-i0050 }
expectedFailures:
    js:
        ref: "#2581, #1965"
        reason: "no warning for a piece that doesn't parse; a blank target is placed, 2, with no warning at target"
        fails:
            - "after the load: s1 shows"
            - 'after the load: no warning at "target=\"x²\""'
            - "after step 1 (reload): s1 shows"
            - 'after step 1 (reload): no warning at "target=\"x²\""'
            - 'after the load: no warning at "<indexOf target=\"y ＿\">x² y</indexOf>"'
            - 'after the load: no warning at "<tally>x² ＿ x</tally>"'
            - 'after the load: no warning at "<tally categories=\"＿\">x² ＿ $e</tally>"'
            - 'after the load: no warning at "<tally categories=\"x ＿\">x ＿ x²</tally>"'
            - 'after the load: no warning at "<tally type=\"math\" categories=\"＿ x²\">＿</tally>"'
            - 'after the load: no warning at "<tally categories=\"x²\">＿ $e</tally>"'
            - 'after the load: no warning at "<searchSorted target=\"1\" side=\"right\">1 1 x²</searchSorted>"'
            - 'after the load: no warning at "<sort>x² 1 ＿ a</sort>"'
            - 'after the load: no warning at "<sortIndices>x² 1 ＿ a</sortIndices>"'
            - 'after the load: no warning at "<sortIndices>＿ a+＿ x² b</sortIndices>"'
            - 'after step 1 (reload): no warning at "<indexOf target=\"y ＿\">x² y</indexOf>"'
            - 'after step 1 (reload): no warning at "<tally>x² ＿ x</tally>"'
            - 'after step 1 (reload): no warning at "<tally categories=\"＿\">x² ＿ $e</tally>"'
            - 'after step 1 (reload): no warning at "<tally categories=\"x ＿\">x ＿ x²</tally>"'
            - 'after step 1 (reload): no warning at "<tally type=\"math\" categories=\"＿ x²\">＿</tally>"'
            - 'after step 1 (reload): no warning at "<tally categories=\"x²\">＿ $e</tally>"'
            - 'after step 1 (reload): no warning at "<searchSorted target=\"1\" side=\"right\">1 1 x²</searchSorted>"'
            - 'after step 1 (reload): no warning at "<sort>x² 1 ＿ a</sort>"'
            - 'after step 1 (reload): no warning at "<sortIndices>x² 1 ＿ a</sortIndices>"'
            - 'after step 1 (reload): no warning at "<sortIndices>＿ a+＿ x² b</sortIndices>"'
    cells:
        ref: "#4180, #4535, #4616, #4624, #1965"
        reason: "a blank equals a blank in an indexOf and is not put after every other value; a tally counts a blank, gives no info for an unmatched item and takes two blanks as one category; a target of two pieces is not read; a warning only for a target that doesn't parse, and one for ＿; a blank target is placed, 2, with no warning at target"
        fails:
            - "after the load: s1 shows"
            - 'after the load: no warning at "target=\"x²\""'
            - "after step 1 (reload): s1 shows"
            - 'after step 1 (reload): no warning at "target=\"x²\""'
            - 'after the load: i1 shows'
            - 'after the load: i2 shows'
            - 'after the load: i3 shows'
            - 'after the load: t1 shows'
            - 'after the load: t2 shows'
            - 'after the load: c1 shows'
            - 'after the load: c2 shows'
            - 'after the load: c3 shows'
            - 'after the load: c4 shows'
            - 'after the load: o1 shows'
            - 'after the load: o2 shows'
            - 'after the load: o3 shows'
            - 'after the load: o4 shows'
            - 'after the load: no warning at "<tally>x² ＿ x</tally>"'
            - 'after the load: no warning at "<tally categories=\"＿\">x² ＿ $e</tally>"'
            - 'after the load: no warning at "<tally categories=\"x ＿\">x ＿ x²</tally>"'
            - 'after the load: no warning at "<tally type=\"math\" categories=\"＿ x²\">＿</tally>"'
            - 'after the load: no warning at "<tally categories=\"x²\">＿ $e</tally>"'
            - 'after the load: no warning at "<searchSorted target=\"1\" side=\"right\">1 1 x²</searchSorted>"'
            - 'after the load: no warning at "<sort>x² 1 ＿ a</sort>"'
            - 'after the load: no warning at "<sortIndices>x² 1 ＿ a</sortIndices>"'
            - 'after the load: no warning at "<sortIndices>＿ a+＿ x² b</sortIndices>"'
            - 'after the load: no info at "<tally categories=\"＿\">x² ＿ $e</tally>"'
            - 'after the load: no info at "<tally categories=\"x ＿\">x ＿ x²</tally>"'
            - 'after the load: no info at "<tally categories=\"＿ ＿\">＿</tally>"'
            - 'after the load: no info at "<tally type=\"math\" categories=\"＿ x²\">＿</tally>"'
            - 'after the load: no info at "<tally categories=\"x²\">＿ $e</tally>"'
            - 'after the load: unexpected warning cells-bad-math at "<indexOf target=\"＿\">＿ y</indexOf>"'
            - 'after the load: unexpected warning doenet-w0142 at "<tally categories=\"＿ ＿\">＿</tally>"'
            - 'after step 1 (reload): i1 shows'
            - 'after step 1 (reload): i2 shows'
            - 'after step 1 (reload): i3 shows'
            - 'after step 1 (reload): t1 shows'
            - 'after step 1 (reload): t2 shows'
            - 'after step 1 (reload): c1 shows'
            - 'after step 1 (reload): c2 shows'
            - 'after step 1 (reload): c3 shows'
            - 'after step 1 (reload): c4 shows'
            - 'after step 1 (reload): o1 shows'
            - 'after step 1 (reload): o2 shows'
            - 'after step 1 (reload): o3 shows'
            - 'after step 1 (reload): o4 shows'
            - 'after step 1 (reload): no warning at "<tally>x² ＿ x</tally>"'
            - 'after step 1 (reload): no warning at "<tally categories=\"＿\">x² ＿ $e</tally>"'
            - 'after step 1 (reload): no warning at "<tally categories=\"x ＿\">x ＿ x²</tally>"'
            - 'after step 1 (reload): no warning at "<tally type=\"math\" categories=\"＿ x²\">＿</tally>"'
            - 'after step 1 (reload): no warning at "<tally categories=\"x²\">＿ $e</tally>"'
            - 'after step 1 (reload): no warning at "<searchSorted target=\"1\" side=\"right\">1 1 x²</searchSorted>"'
            - 'after step 1 (reload): no warning at "<sort>x² 1 ＿ a</sort>"'
            - 'after step 1 (reload): no warning at "<sortIndices>x² 1 ＿ a</sortIndices>"'
            - 'after step 1 (reload): no warning at "<sortIndices>＿ a+＿ x² b</sortIndices>"'
            - 'after step 1 (reload): no info at "<tally categories=\"＿\">x² ＿ $e</tally>"'
            - 'after step 1 (reload): no info at "<tally categories=\"x ＿\">x ＿ x²</tally>"'
            - 'after step 1 (reload): no info at "<tally categories=\"＿ ＿\">＿</tally>"'
            - 'after step 1 (reload): no info at "<tally type=\"math\" categories=\"＿ x²\">＿</tally>"'
            - 'after step 1 (reload): no info at "<tally categories=\"x²\">＿ $e</tally>"'
            - 'after step 1 (reload): unexpected warning cells-bad-math at "<indexOf target=\"＿\">＿ y</indexOf>"'
            - 'after step 1 (reload): unexpected warning doenet-w0142 at "<tally categories=\"＿ ＿\">＿</tally>"'
            - 'after the load: unexpected warning cells-bad-math at "<searchSorted target=\"x²\">1 ＿ ＿</searchSorted>"'
            - 'after step 1 (reload): unexpected warning cells-bad-math at "<searchSorted target=\"x²\">1 ＿ ＿</searchSorted>"'
            - 'after the load: unexpected warning cells-bad-math at "<indexOf target=\"x²\">＿ y</indexOf>"'
            - 'after step 1 (reload): unexpected warning cells-bad-math at "<indexOf target=\"x²\">＿ y</indexOf>"'
```

---

## Tier 3

- **A `<dataFrame>`'s `auto` column type** is worked out from its data file as the document
  runs. A data file is not the DoenetML, so it is outside TYPES-1.1; `columnTypes` written as
  `number` or `string` is TYPES-2.5's.
