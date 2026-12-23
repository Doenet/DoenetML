# Properties

What `$x.prop` gives: a value, read and changed through the property.

Part of the [DoenetML principles](README.md). `PROPERTIES-1.n` are Tier 1, author guarantees;
`PROPERTIES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript
core and the cells core. A result reads "shows" for what the rendered document shows, `[…]` for an
input's value and `＿` for a blank. A diagnostic is given by its level and
the text it marks; its code is today's, and a maintainer may change it (DIAGNOSTICS, Tier 3).

---

### PROPERTIES-1.1: `$x.prop` is a new value, not the component

**Rule.** `$x` is x itself; `$x.prop` is a new value that holds x's `prop`, of the type the
property has. A property that holds several values (`$P.xs`, `$s.items`) is one list of them, and
an index reads its entries, whether the values are written out or follow from a rule: the items of a
`<slider>` given `from`, `to` and `step` are the values it steps through. The value keeps
x's number display settings (`displayDigits`, `displayDecimals`, …) and none of x's other
attributes: it is shown even when x is hidden, and it has no label and no style of its own.

**Examples.**
| Written | Result |
|---|---|
| `<text name="t" hide>a</text><p>$t $t.value</p>` | shows `a`: `$t` is t, hidden with it; `$t.value` is shown |
| `<text name="t" hide>a</text><p><text extend="$t.value" name="v"/> $v.hide</p>` | shows `a false` |
| `<point name="P" displayDigits="2">(1.2345, 2)</point><p>$P.x $P.coords</p>` | shows `(1.2, 2) 1.2 (1.2, 2)` |
| `<point name="P" displayDigits="2">(1.2345, 2)</point><point extend="$P.coords"/>` | shows `(1.2, 2) (1.2, 2)` |
| `<point name="P">(1,2)</point><p>$P.xs</p><p>$P.xs[2]</p>` | shows `(1, 2) 1, 2 2` |
| `<slider name="s"><number>1</number><number>5</number></slider><p>$s.items</p><p>$s.items[2]</p>` | shows `1, 5 5` |
| `<slider name="s" from="1" to="3" step="1"/><p>$s.items</p><p>$s.items[2] $s.numItems</p>` | shows `1, 2, 3 2 3` |
| `<graph><vector name="v" styleNumber="2" head="(3,4)"><label>V</label></vector><point extend="$v.head" name="H"/></graph><p>label "$H.label", style $H.styleNumber</p>` | shows `[graph] label "", style 1` |

**Exceptions.**
- A bare `$x` of a component that reads as a value (an input, an answer) is that value, not a
  property: REFERENCES-1.3.
- Whether a property is fixed is its source's: INHERITANCE-1.6. A change to its `fixed` is
  refused: ATTRIBUTES-2.4.
- A property's type: TYPES-2.1.

**Related.** PROPERTIES-1.2, PROPERTIES-1.3, PROPERTIES-2.1, REFERENCES-1.2, VALUES-2.2,
INHERITANCE-1.6, LISTS-1.4.

**Status.** Known violations: #3180 (a point made from `$P.coords` drops the display settings),
#2581 (`$s.items` of a slider given `from`, `to` and `step` is empty, and takes no index), #4419
(the cells core ignores the display settings of a point or a vector given by a reference), #4451
(`$m.value` of an unordered math is compared in any order).

**Cases.**

```yaml case
name: a property of a hidden component is shown
doenetML: <text name="t" hide>a</text><p>$t $t.value</p>
expect: { shows: a }
```

```yaml case
name: a tag made from a property of a hidden component is not hidden
doenetML: <text name="t" hide>a</text><p><text extend="$t.value" name="v"/> $v.hide</p>
expect: { shows: a false }
```

```yaml case
name: a property keeps the number display settings
doenetML: <point name="P" displayDigits="2">(1.2345, 2)</point><p>$P.x $P.coords</p>
expect: { shows: "(1.2, 2) 1.2 (1.2, 2)" }
```

```yaml case
name: a point made from a property keeps the display settings
doenetML: <point name="P" displayDigits="2">(1.2345, 2)</point><point extend="$P.coords"/>
expect: { shows: "(1.2, 2) (1.2, 2)" }
expectedFailures:
    js:
        ref: "#3180"
        reason: "the point has the default digits: shows (1.23, 2)"
        fails:
            - "after the load: shows"
```

```yaml case
name: a property of several values is one list
doenetML: <point name="P">(1,2)</point><p>$P.xs</p><p>$P.xs[2]</p>
expect: { shows: "(1, 2) 1, 2 2" }
```

```yaml case
name: a property has no label or style of its own
doenetML: <graph><vector name="v" styleNumber="2" head="(3,4)"><label>V</label></vector><point extend="$v.head" name="H"/></graph><p>label "$H.label", style $H.styleNumber</p>
expect: { shows: '[graph] label "", style 1' }
expectedFailures:
    cells:
        ref: "principles-alignment.md §6.2"
        reason: "a point has no label or styleNumber prop (cells-unknown-prop)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$H.styleNumber"'
```

```yaml case
name: a slider's items are a list, which an index reads
doenetML: <slider name="s"><number>1</number><number>5</number></slider><p>$s.items</p><p>$s.items[2]</p>
expect: { shows: "1, 5 5" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a slider has no items property"
        fails:
            - "after the load: shows"
```

```yaml case
name: a from/to/step slider's items are the values it steps through
doenetML: <slider name="s" from="1" to="3" step="1"/><p>$s.items</p><p>$s.items[2] $s.numItems</p>
expect: { shows: "1, 2, 3 2 3" }
expectedFailures:
    js:
        ref: "#2581"
        reason: "$s.items is empty and $s.items[2] a blank"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3163"
        reason: "a slider has no items or numItems property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$s.items"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.items[2]"'
```

```yaml case
name: a list made from a property's values isn't hidden with its point, and is fixed when the point is
principle: [LISTS-2.3, INHERITANCE-1.6]
doenetML: |
    <graph><point name="P" hide>(1,2)</point><point name="Q" fixed>(3,4)</point></graph><p name="r"><list extend="$P.xs" name="l"/> | <list extend="$Q.xs" name="m"/></p><p name="s">$l.hide $l.fixed $m.hide $m.fixed</p>
expect: { showsOf: [{ name: r, shows: "1, 2 | 3, 4" }, { name: s, shows: "false false false true" }] }
expectedFailures:
    cells:
        ref: "#4593"
        reason: "the list has a blank third entry"
        fails:
            - "after the load: r shows"
```

```yaml case
name: a number and a math holding a point's coordinate follow a drag, with the point's display settings
principle: VALUES-2.1
doenetML: <graph><point name="P" displayDigits="2">(1.23456,2)</point></graph><p><number>$P.x</number>|<math>$P.x</math></p>
expect: { shows: "[graph] 1.2|1.2" }
steps:
    - { do: drag, name: P, to: [4.5678, 5], expect: { shows: "[graph] 4.6|4.6" } }
expectedFailures:
    cells:
        ref: "#4450"
        reason: "a math or a number holding a coordinate shows it with the default digits"
        fails:
            - "after the load: shows"
            - "after step 1 (drag): shows"
```

```yaml case
name: the value and an entry of an unordered math are new values, compared in order
doenetML: |
    <math name="m" unordered>(1,2)</math> <math name="w" unordered>((1,2),(3,4))</math>
    <p name="p"><boolean>$m = (2,1)</boolean>|<boolean>$w.x = (2,1)</boolean></p>
    <p name="q"><math name="v">$m.value</math> <boolean>$v = (2,1)</boolean></p><p name="r"><boolean>$m.value = (2,1)</boolean></p>
expect: { showsOf: [{ name: p, shows: "true|false" }, { name: q, shows: "(1,2) false" }, { name: r, shows: "false" }] }
expectedFailures:
    js:
        ref: "#4451"
        reason: "the property value keeps the math's unordered"
        fails:
            - "after the load: q shows"
            - "after the load: r shows"
    cells:
        ref: "#4451"
        reason: "the property value read in a comparison keeps the math's unordered"
        fails:
            - "after the load: r shows"
```

### PROPERTIES-1.2: a change to `$x.prop` changes x

**Rule.** A value written to `$x.prop`, from an input bound to it or by a drag, changes x so that
its `prop` takes that value, as the property is worked out backward: setting a circle's diameter
sets its radius. A tag made from the property (`<math extend="$P.x"/>`) passes a change on the same
way.

**Examples.**
| Written | Result |
|---|---|
| `<point name="P">(1,2)</point><mathInput name="mi" bindValueTo="$P.x"/>` | shows `(1, 2) [1]`; typing `5` into `mi` shows `(5, 2) [5]` |
| `<graph><circle name="c" radius="1"/></graph><mathInput name="mi" bindValueTo="$c.diameter"/><p>$c.radius</p>` | shows `[graph] [2] 1`; typing `10` into `mi` shows `[graph] [10] 5` |
| `<point name="P">(1,2)</point><math extend="$P.x" name="x"/><mathInput name="mi" bindValueTo="$x"/>` | shows `(1, 2) 1 [1]`; typing `5` into `mi` shows `(5, 2) 5 [5]` |
| `<point name="P" fixed>(1,2)</point><mathInput name="mi" bindValueTo="$P.x"/>` | shows `(1, 2) [1]`; typing `5` into `mi` changes nothing |
| `<point name="P" fixLocation>(1,2)</point><mathInput name="mi" bindValueTo="$P.x"/>` | shows `(1, 2) [1]`; typing `5` into `mi` changes nothing |
| `<math name="w">(x,y)</math><mathInput name="mi" bindValueTo="$w.x"/>` | shows `(x, y) [x]`; clearing `mi` shows `(＿, y) []`, and typing `q` into it `(q, y) [q]` |

**Exceptions.**
- What refuses a change (`fixed`, `fixLocation`): INTERACTION-1.5, INHERITANCE-1.1, INHERITANCE-1.2.
- A property worked out by a formula that doesn't run backward: INTERACTION-2.2.

**Related.** PROPERTIES-1.1, INTERACTION-1.2, INTERACTION-1.3, ATTRIBUTES-2.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a change to a point's x moves the point
doenetML: <point name="P">(1,2)</point><mathInput name="mi" bindValueTo="$P.x"/>
expect: { shows: "(1, 2) [1]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "(5, 2) [5]" }
```

```yaml case
name: setting a circle's diameter sets its radius
doenetML: <graph><circle name="c" radius="1"/></graph><mathInput name="mi" bindValueTo="$c.diameter"/><p>$c.radius</p>
expect: { shows: "[graph] [2] 1" }
steps:
    - do: typeMath
      name: mi
      value: "10"
      expect: { shows: "[graph] [10] 5" }
```

```yaml case
name: a tag made from a property passes a change on
doenetML: <point name="P">(1,2)</point><math extend="$P.x" name="x"/><mathInput name="mi" bindValueTo="$x"/>
expect: { shows: "(1, 2) 1 [1]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "(5, 2) 5 [5]" }
```

```yaml case
name: a fixed component refuses a change through its property
doenetML: <point name="P" fixed>(1,2)</point><mathInput name="mi" bindValueTo="$P.x"/><mathInput name="free"/>
expect: { shows: "(1, 2) [1] []" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "(1, 2) [1] []" }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
```

```yaml case
name: fixLocation refuses a change through a location property
doenetML: <point name="P" fixLocation>(1,2)</point><mathInput name="mi" bindValueTo="$P.x"/><mathInput name="free"/>
expect: { shows: "(1, 2) [1] []" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "(1, 2) [1] []" }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
```

```yaml case
name: an input bound to an entry of a math changes that entry, to a blank too
doenetML: |
    <math name="w">(x,y)</math>
    <math extend="$w.value"/>
    <math extend="$w"/>
    <mathInput name="i" bindValueTo="$w.x"/>
expect: { shows: "( x, y ) ( x, y ) ( x, y ) [x]" }
steps:
    - do: typeMath
      name: i
      value: ""
      expect: { shows: "( ＿, y ) ( ＿, y ) ( ＿, y ) []" }
    - do: typeMath
      name: i
      value: "q"
      expect: { shows: "( q, y ) ( q, y ) ( q, y ) [q]" }
```

```yaml case
name: an input bound to a coordinate of a point read from a spreadsheet's cell changes the cell, through a reload too
principle: SAVING-2.1
doenetML: |
    <spreadsheet name="ss"><cell name="coords" prefill="(1, 2)"/></spreadsheet>
    <graph><point name="P" coords="$(coords.math)"/></graph>
    <p><mathInput name="x1" bindValueTo="$(P.x1)"/></p>
expect:
    shows: "[graph: point] [1]"
    references:
        - { ref: $coords.text, value: "(1, 2)" }
        - { ref: $ss.cellA1.text, value: "(1, 2)" }
steps:
    - do: typeMath
      name: x1
      value: "3"
      expect:
          shows: "[graph: point] [3]"
          references:
              - { ref: $coords.text, value: "(3, 2)" }
              - { ref: $ss.cellA1.text, value: "(3, 2)" }
    - do: reload
      expect:
          shows: "[graph: point] [3]"
          references:
              - { ref: $coords.text, value: "(3, 2)" }
expectedFailures:
    cells:
        ref: "#3444, #3367"
        reason: "a cell's math is one value, so a point's coords from it is an arity error and draws nothing; a spreadsheet has no cell properties"
        fails:
            - "after the load: shows"
            - "after the load: $ss.cellA1.text is"
            - 'after the load: unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$(coords.math)\"/>"'
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): $coords.text is"
            - "after step 1 (typeMath): $ss.cellA1.text is"
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$(coords.math)\"/>"'
            - "after step 2 (reload): shows"
            - "after step 2 (reload): $coords.text is"
            - 'after step 2 (reload): unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$(coords.math)\"/>"'
```

```yaml case
name: an input bound to a coordinate of a point read from a spreadsheet's cell holding a math changes the cell
doenetML: |
    <tabular><row><cell extend="$ss.cellA1" name="A1"/></row></tabular>
    <spreadsheet name="ss"><cell name="coords"><math>(1,2)</math></cell></spreadsheet>
    <graph><point name="P" coords="$(coords.math)"/></graph>
    <p><mathInput name="x1" bindValueTo="$(P.x1)"/></p>
expect:
    shows: "[graph: point] [1]"
    references:
        - { ref: $coords.text, value: "(1, 2)" }
        - { ref: $A1.text, value: "(1, 2)" }
steps:
    - do: typeMath
      name: x1
      value: "3"
      expect:
          shows: "[graph: point] [3]"
          references:
              - { ref: $coords.text, value: "(3, 2)" }
              - { ref: $A1.text, value: "(3, 2)" }
expectedFailures:
    cells:
        ref: "#3444, #3367"
        reason: "a cell's math is one value, so a point's coords from it is an arity error and draws nothing; a spreadsheet has no cell properties"
        fails:
            - "after the load: shows"
            - "after the load: $A1.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$ss.cellA1"'
            - 'after the load: unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$(coords.math)\"/>"'
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): $coords.text is"
            - "after step 1 (typeMath): $A1.text is"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$ss.cellA1"'
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$(coords.math)\"/>"'
```

```yaml case
name: a change to a cell's math changes what the cell holds
doenetML: |
    <tabular><row><cell name="c"><math>3</math></cell><cell name="d">5</cell></row></tabular>
    <mathInput name="mi" bindValueTo="$c.math"/><mathInput name="mj" bindValueTo="$d.math"/>
expect: { shows: "3 5 [3] [5]" }
steps:
    - { do: typeMath, name: mi, value: "4", expect: { shows: "4 5 [4] [5]" } }
    - { do: typeMath, name: mj, value: "6", expect: { shows: "4 6 [4] [6]" } }
expectedFailures:
    cells:
        ref: "#4026"
        reason: "a change to a cell's math lands nowhere, and the input goes back"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: a change to an entry of a math reaches the input the math reads, a tuple or a vector
principle: INTERACTION-1.2
doenetML: <mathInput name="m" prefill="(a,b,c)"/><math name="m2">$m</math><mathInput name="i" bindValueTo="$m2.z"/><p name="p">$m; $m2.z</p>
expect: { showsOf: [{ name: p, shows: "(a, b, c); c" }] }
steps:
    - { do: typeMath, name: i, value: "f", expect: { showsOf: [{ name: p, shows: "(a, b, f); f" }] } }
    - do: typeMath
      name: m
      value: '\langle a,b,c\rangle'
      expect: { showsOf: [{ name: p, shows: '\langle a, b, c \rangle; c' }] }
    - do: typeMath
      name: i
      value: "g"
      expect: { showsOf: [{ name: p, shows: '\langle a, b, g \rangle; g' }] }
```

```yaml case
name: an input bound to the fourth entry of a math, by its entry name, or to an extend of an entry, changes that entry
principle: PROPERTIES-1.5
doenetML: <p name="p"><math name="m">(a,b,c,d)</math></p><math name="e" extend="$m[1]"/><mathInput name="i4" bindValueTo="$m.x4"/><mathInput name="i1" bindValueTo="$e"/>
expect:
    showsOf: [{ name: p, shows: "(a, b, c, d)" }]
    diagnostics: [{ level: warning, marks: $m.x4 }]
steps:
    - do: typeMath
      name: i4
      value: "q"
      expect:
          showsOf: [{ name: p, shows: "(a, b, c, q)" }]
          diagnostics: [{ level: warning, marks: $m.x4 }]
    - do: typeMath
      name: i1
      value: "r"
      expect:
          showsOf: [{ name: p, shows: "(r, b, c, q)" }]
          diagnostics: [{ level: warning, marks: $m.x4 }]
expectedFailures:
    js:
        ref: "#3446"
        reason: "an entry name is read with no warning"
        fails:
            - 'after the load: no warning at "$m.x4"'
            - 'after step 1 (typeMath): no warning at "$m.x4"'
            - 'after step 2 (typeMath): no warning at "$m.x4"'
    cells:
        ref: "#3448"
        reason: "an entry name is read with no warning"
        fails:
            - 'after the load: no warning at "$m.x4"'
            - 'after step 1 (typeMath): no warning at "$m.x4"'
            - 'after step 2 (typeMath): no warning at "$m.x4"'
```

```yaml case
principle: [point.properties, math.function-symbols]
name: a property that is a list of values is shown with the component's settings, and a value typed into an entry of a list extending it reaches the component
doenetML: |
    <point name="P" displayDigits="2">(1.23456, 2.34567)</point>
    <setup><math name="m" functionSymbols="f g h"/></setup>
    <p>$P.xs | $m.functionSymbols</p>
    <p><list name="l" extend="$P.xs"/></p>
    <mathInput name="mi" bindValueTo="$l[2]"/>
expect: { shows: "(1.2, 2.3) 1.2, 2.3 | f, g, h 1.2, 2.3 [2.34567]" }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { shows: "(1.2, 7) 1.2, 7 | f, g, h 1.2, 7 [7]" } }
expectedFailures:
    cells:
        ref: "#2989, #4469"
        reason: "a point has no xs property, and a math no functionSymbols property; the list extending xs shows nothing"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$m.functionSymbols"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$m.functionSymbols"'
```

### PROPERTIES-1.3: a property after a property is a property of the value so far

**Rule.** Each step after a property reads a property of the value the reference has reached:
`$Q.x.latex` is `.latex` of the math `$Q.x`, as `$m.latex` is of a math `m`, and
`$l.points[1].coords` is `.coords` of the point `$l.points[1]`. A chain follows its source as it
changes, and a change through it reaches the source when each step runs backward
(PROPERTIES-1.2). A step that names nothing is an error at the reference, as a single property
that names nothing is.

**Examples.**
| Written | Result |
|---|---|
| `<point name="Q">(x^2,2)</point><p>$Q.x.latex</p>` | shows `(x^{2}, 2) x^{2}` |
| `<graph><line name="l" through="(1,2) (3,4)"/></graph><p>$l.points[1].coords</p>` | shows `[graph] (1, 2)` |
| `<vector name="v" head="(3,4)" tail="(1,1)"/><p>$v.head.xs</p>` | shows `(2, 3) 3, 4` |
| `<point name="Q">(2x,2)</point><mathInput name="mi" bindValueTo="$Q.x"/><p>$Q.x.latex</p>` | shows `(2 x, 2) [2 x] 2 x`; typing `3y` into `mi` shows `(3 y, 2) [3 y] 3 y` |
| `<graph><line name="l" through="(1,2) (3,4)"/></graph><mathInput name="mi" bindValueTo="$l.points[1].xs[1]"/><p>$l.points[1].coords</p>` | shows `[graph] [1] (1, 2)`; typing `3` into `mi` shows `[graph] [3] (3, 2)` |
| `<point name="Q">(1,2)</point><p>$Q.x.bogus</p>` | error at `$Q.x.bogus`: shows `(1, 2)`, then an error box |

**Exceptions.**
- After a list, a name is the list's own, so `$l.points.x` names nothing: LISTS-2.3.
- Which references that name nothing are errors: DIAGNOSTICS-2.7.

**Related.** PROPERTIES-1.1, PROPERTIES-1.2, NAMES-1.3, LISTS-2.3, DIAGNOSTICS-2.7.

**Status.** Known violations: #2852 (a step that names nothing is a warning, or an info after an
index from an input), #2674 (nor is an index past a fixed end an error), #4417 (the cells core
refuses a property after a property).

**Cases.**

```yaml case
name: a property after a math property is that math's
doenetML: <point name="Q">(x^2,2)</point><p>$Q.x.latex</p>
expect: { shows: "(x^{2}, 2) x^{2}" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a property after a property is cells-path-too-deep: an error with a box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-path-too-deep at "$Q.x.latex"'
```

```yaml case
name: a property after a point of a line is that point's
doenetML: <graph><line name="l" through="(1,2) (3,4)"/></graph><p>$l.points[1].coords</p>
expect: { shows: "[graph] (1, 2)" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a property after a property is cells-path-too-deep: an error with a box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].coords"'
```

```yaml case
name: a property after a vector's head is that point's
doenetML: <vector name="v" head="(3,4)" tail="(1,1)"/><p>$v.head.xs</p>
expect: { shows: "(2, 3) 3, 4" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a property after a property is cells-path-too-deep: an error with a box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-path-too-deep at "$v.head.xs"'
```

```yaml case
name: a chain follows its source
doenetML: <point name="Q">(2x,2)</point><mathInput name="mi" bindValueTo="$Q.x"/><p>$Q.x.latex</p>
expect: { shows: "(2 x, 2) [2 x] 2 x" }
steps:
    - do: typeMath
      name: mi
      value: 3y
      expect: { shows: "(3 y, 2) [3 y] 3 y" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a property after a property is cells-path-too-deep: an error with a box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-path-too-deep at "$Q.x.latex"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$Q.x.latex"'
```

```yaml case
name: a change through a chain reaches the source
doenetML: <graph><line name="l" through="(1,2) (3,4)"/></graph><mathInput name="mi" bindValueTo="$l.points[1].xs[1]"/><p>$l.points[1].coords</p>
expect: { shows: "[graph] [1] (1, 2)" }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "[graph] [3] (3, 2)" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a property after a property is cells-path-too-deep: an error with a box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].xs[1]"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].coords"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$l.points[1].xs[1]"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$l.points[1].coords"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a step that names nothing is an error at the reference
doenetML: <point name="Q">(1,2)</point><p>$Q.x.bogus</p>
expect:
    shows: (1, 2) ⟦⟧
    diagnostics:
        - { level: error, marks: $Q.x.bogus, code: doenet-e0106 }
expectedFailures:
    js:
        ref: "#2852"
        reason: "a warning (w0104) with a blank, no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$Q.x.bogus"'
            - 'after the load: unexpected warning doenet-w0104 at "$Q.x.bogus"'
```

```yaml case
name: a property after a vertex, a point of a line, the head of a vector or the center of a circle is that point's, and so on down a chain
doenetML: |
    <graph><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/><line name="l" through="(7,8) (9,10)"/><vector name="v" tail="(0,0)" head="(4,3)"/><circle name="c" center="(6,1)" radius="1"/></graph>
    <p name="p1">$pg.vertices[3].x|$pg.vertices[3][1]|$pg.vertices[3].coords|$pg.vertices[3].xs|$pg.vertices[3].xs[2]|$pg.vertices[3].x.latex|$pg.vertices[3].x.value</p>
    <p name="p2">$l.points[1].x|$l.points[1][2]|$l.points[1].coords|$l.points[1].xs[1]|$l.points[1].x.latex</p>
    <p name="p3">$v.head.x|$v.head[1]|$v.head.coords|$c.center.x|$c.center.coords</p>
expect: { showsOf: [{ name: p1, shows: "5|5|(5, 6)|5, 6|6|5|5" }, { name: p2, shows: "7|8|(7, 8)|7|7" }, { name: p3, shows: "4|4|(4, 3)|6|(6, 1)" }] }
expectedFailures:
    cells:
        ref: "#4417, #2989, #2987"
        reason: "a property after a property, or after an index into one, is cells-path-too-deep: an error with a box; a point has no xs and a math no latex either"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - "after the load: p3 shows"
            - 'after the load: unexpected error cells-path-too-deep at "$pg.vertices[3].coords"'
            - 'after the load: unexpected error cells-path-too-deep at "$pg.vertices[3].xs"'
            - 'after the load: unexpected error cells-path-too-deep at "$pg.vertices[3].xs[2]"'
            - 'after the load: unexpected error cells-path-too-deep at "$pg.vertices[3].x.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$pg.vertices[3].x.value"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].coords"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].xs[1]"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].x.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$v.head.coords"'
            - 'after the load: unexpected error cells-path-too-deep at "$c.center.coords"'
```

```yaml case
name: a property after a property of a point is that value's, as after a math
doenetML: |
    <graph><point name="Q">(1/2,2)</point></graph>
    <p name="p">$Q.x.latex|$Q.xs[1].latex|$Q.x.text|$Q.xs[1].text|$Q.coords.text|$Q.x.latex.text</p>
    <p name="q">$Q.latex|$Q.coords.latex</p>
expect: { showsOf: [{ name: p, shows: "\\frac{1}{2}|\\frac{1}{2}|1/2|1/2|(1/2, 2)|\\frac{1}{2}" }, { name: q, shows: "\\left( \\frac{1}{2}, 2 \\right)|\\left( \\frac{1}{2}, 2 \\right)" }] }
expectedFailures:
    cells:
        ref: "#4417, #2989"
        reason: "a property after a property is cells-path-too-deep, and a point has no latex property"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$Q.x.text"'
            - 'after the load: unexpected error cells-path-too-deep at "$Q.coords.text"'
            - 'after the load: unexpected error cells-path-too-deep at "$Q.x.latex.text"'
            - 'after the load: unexpected error cells-unknown-prop at "$Q.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$Q.coords.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$Q.xs[1].latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$Q.xs[1].text"'
```

```yaml case
name: a chain, in a paragraph or on a tag, follows a vertex or a point as it is dragged
doenetML: |
    <graph><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/><point name="Q">(1,2)</point></graph>
    <p name="p">$pg.vertices[3].coords|$Q.x.latex|<text extend="$Q.x.latex"/>|<math extend="$pg.vertices[2].coords"/></p>
expect: { showsOf: [{ name: p, shows: "(5, 6)|1|1|(3, 4)" }] }
steps:
    - { do: drag, name: pg, part: 3, to: [-1, -2], expect: { showsOf: [{ name: p, shows: "(-1, -2)|1|1|(3, 4)" }] } }
    - { do: drag, name: Q, to: [3, 4], expect: { showsOf: [{ name: p, shows: "(-1, -2)|3|3|(3, 4)" }] } }
    - { do: drag, name: pg, part: 2, to: [-5, -6], expect: { showsOf: [{ name: p, shows: "(-1, -2)|3|3|(-5, -6)" }] } }
    - { do: drag, name: Q, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(-1, -2)|5|5|(-5, -6)" }] } }
expectedFailures:
    cells:
        ref: "#4417, #2987"
        reason: "a property after a property is cells-path-too-deep: an error with a box; a math has no latex property either"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-path-too-deep at "$pg.vertices[3].coords"'
            - 'after the load: unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$pg.vertices[2].coords"'
            - "after step 1 (drag): p shows"
            - 'after step 1 (drag): unexpected error cells-path-too-deep at "$pg.vertices[3].coords"'
            - 'after step 1 (drag): unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after step 1 (drag): unexpected error cells-path-too-deep at "$pg.vertices[2].coords"'
            - "after step 2 (drag): p shows"
            - 'after step 2 (drag): unexpected error cells-path-too-deep at "$pg.vertices[3].coords"'
            - 'after step 2 (drag): unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after step 2 (drag): unexpected error cells-path-too-deep at "$pg.vertices[2].coords"'
            - "after step 3 (drag): p shows"
            - 'after step 3 (drag): unexpected error cells-path-too-deep at "$pg.vertices[3].coords"'
            - 'after step 3 (drag): unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after step 3 (drag): unexpected error cells-path-too-deep at "$pg.vertices[2].coords"'
            - "after step 4 (drag): p shows"
            - 'after step 4 (drag): unexpected error cells-path-too-deep at "$pg.vertices[3].coords"'
            - 'after step 4 (drag): unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after step 4 (drag): unexpected error cells-path-too-deep at "$pg.vertices[2].coords"'
```

```yaml case
name: a chain is read in an attribute, in a math, and on a tag whose own properties follow
principle: NAMES-1.3
doenetML: |
    <graph><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/><line name="l" through="(7,8) (9,10)"/><point name="Q">(1/2,2)</point>
    <point name="R" x="$pg.vertices[3].coords.x" y="$l.points[1].xs[2]"/></graph>
    <p name="p"><math extend="$l.points[1].xs[1]"/>|<text name="t" extend="$Q.x.latex"/> $t|<math name="a" extend="$pg.vertices[2].coords"/> $a.x|<math>$l.points[1].xs[1] + 1</math></p>
expect: { renders: { R: { coords: [5, 8] } }, showsOf: [{ name: p, shows: "7|\\frac{1}{2} \\frac{1}{2}|(3, 4) 3|7 + 1" }] }
expectedFailures:
    cells:
        ref: "#4417, #2989, #2987"
        reason: "a property after a property is cells-path-too-deep: an error with a box; a point has no xs and a math no latex either"
        fails:
            - "after the load: p shows"
            - "after the load: renders R: coords"
            - 'after the load: unexpected error cells-path-too-deep at "$pg.vertices[3].coords.x"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].xs[2]"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].xs[1]"'
            - 'after the load: unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$pg.vertices[2].coords"'
```

```yaml case
name: a property after an entry of a list or a collect is that entry's, and a chain after it goes on
principle: [NAMES-1.3, INTERACTION-1.2]
doenetML: |
    <graph name="gr"><point>(3,2)</point><point>(5,4)</point></graph>
    <setup><collect name="c" from="$gr" componentType="point"/><list name="pl" type="point">(1,2) (3,4) (5,6)</list><list name="ml" type="math">x y</list><sequence name="s" from="1" to="3"/></setup>
    <mathInput name="n" prefill="1"/><mathInput name="w" bindValueTo="$pl[3].coords.x"/>
    <p name="p">$pl[2].coords.latex|$pl[2].x.latex|$pl[2].xs[2].latex|$c[2].coords.latex|$c[2].x.latex|$ml[2].latex.text|$s[2].value.latex</p>
    <p name="q">$pl[$n].coords.latex|<text extend="$pl[$n].x.latex"/></p><p name="r">$pl</p>
expect: { showsOf: [{ name: p, shows: "\\left( 3, 4 \\right)|3|4|\\left( 5, 4 \\right)|5|y|2" }, { name: q, shows: "\\left( 1, 2 \\right)|1" }] }
steps:
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: q, shows: "\\left( 5, 6 \\right)|5" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: q, shows: "\\left( 3, 4 \\right)|3" }] } }
    - { do: typeMath, name: w, value: "9", expect: { showsOf: [{ name: r, shows: "(1, 2), (3, 4), (9, 6)" }] } }
expectedFailures:
    cells:
        ref: "#4378, #4417, #4587"
        reason: "a property after an entry, and one after that, are refused (cells-path-too-deep), and the list of points beside them is an error too"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: unexpected error cells-path-too-deep at "$pl[2].coords.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$pl[2].x.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$c[2].coords.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$c[2].x.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$ml[2].latex.text"'
            - 'after the load: unexpected error cells-path-too-deep at "$s[2].value.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$pl[$n].coords.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$pl[$n].x.latex"'
            - "after step 1 (typeMath): q shows"
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$pl[2].coords.latex"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$pl[2].x.latex"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$c[2].coords.latex"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$c[2].x.latex"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$ml[2].latex.text"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$s[2].value.latex"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$pl[$n].coords.latex"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$pl[$n].x.latex"'
            - "after step 2 (typeMath): q shows"
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$pl[2].coords.latex"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$pl[2].x.latex"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$c[2].coords.latex"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$c[2].x.latex"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$ml[2].latex.text"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$s[2].value.latex"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$pl[$n].coords.latex"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$pl[$n].x.latex"'
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$pl[2].coords.latex"'
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$pl[2].x.latex"'
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$c[2].coords.latex"'
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$c[2].x.latex"'
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$ml[2].latex.text"'
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$s[2].value.latex"'
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$pl[$n].coords.latex"'
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$pl[$n].x.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$pl[2].xs[2].latex"'
            - 'after the load: unexpected error cells-arity-mismatch at "<p name=\"r\">$pl</p>"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$pl[2].xs[2].latex"'
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<p name=\"r\">$pl</p>"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$pl[2].xs[2].latex"'
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<p name=\"r\">$pl</p>"'
            - "after step 3 (typeMath): r shows"
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$pl[2].xs[2].latex"'
            - 'after step 3 (typeMath): unexpected error cells-arity-mismatch at "<p name=\"r\">$pl</p>"'
```

```yaml case
name: a chain through an index from an input follows the index, in a paragraph and on a tag; a copy keeps what it read
principle: [NAMES-1.3, COPIES-1.5]
doenetML: |
    <graph><line name="l" through="(7,8) (9,10)"/></graph><mathInput name="pn" prefill="1"/><mathInput name="cn" prefill="1"/>
    <p name="p">$l.points[$pn].xs[$cn]|$l.points[$pn].coords.latex|<math name="m" extend="$l.points[$pn].coords"/> $m.x|<math extend="$l.points[2].xs[$pn]"/>|<text extend="$l.points[$pn].coords.latex"/></p>
    <p name="q"><math copy="$l.points[$pn].coords"/></p>
expect: { showsOf: [{ name: p, shows: "7|\\left( 7, 8 \\right)|(7, 8) 7|9|\\left( 7, 8 \\right)" }, { name: q, shows: "(7, 8)" }] }
steps:
    - { do: typeMath, name: cn, value: "2", expect: { showsOf: [{ name: p, shows: "8|\\left( 7, 8 \\right)|(7, 8) 7|9|\\left( 7, 8 \\right)" }] } }
    - { do: typeMath, name: pn, value: "2", expect: { showsOf: [{ name: p, shows: "10|\\left( 9, 10 \\right)|(9, 10) 9|10|\\left( 9, 10 \\right)" }, { name: q, shows: "(7, 8)" }] } }
expectedFailures:
    cells:
        ref: "#4417, #3477, #2989, #2987"
        reason: "a property after an index into a property is cells-path-too-deep, so a tag made from it is refused too; a copy of such a property is unsupported, and a point has no xs and a math no latex"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[$pn].xs[$cn]"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[$pn].coords.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[$pn].coords"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[2].xs[$pn]"'
            - 'after the load: unexpected error cells-unsupported at "<math copy=\"$l.points[$pn].coords\"/>"'
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$l.points[$pn].xs[$cn]"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$l.points[$pn].coords.latex"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$l.points[$pn].coords"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$l.points[2].xs[$pn]"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<math copy=\"$l.points[$pn].coords\"/>"'
            - "after step 2 (typeMath): p shows"
            - "after step 2 (typeMath): q shows"
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$l.points[$pn].xs[$cn]"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$l.points[$pn].coords.latex"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$l.points[$pn].coords"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$l.points[2].xs[$pn]"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<math copy=\"$l.points[$pn].coords\"/>"'
```

```yaml case
name: a property after an entry of a vector's components is that math's, and a change to it moves the head
principle: [LISTS-2.3, INTERACTION-1.2]
doenetML: |
    <graph><vector name="v" tail="(1,1)" head="(4,5)"/></graph><mathInput name="n" prefill="1"/><mathInput name="w" bindValueTo="$v.xs[1]"/><mathInput name="w2" bindValueTo="$v.xs[2].value"/>
    <p name="p">$v.xs[1].text|<text extend="$v.xs[1].latex"/>|$v.xs[$n].latex|$v.head.xs|$v.xs|$v.head $v.displacement</p>
expect: { showsOf: [{ name: p, shows: "3|3|3|4, 5|3, 4|(4, 5) (3, 4)" }] }
steps:
    - { do: typeMath, name: w, value: "7", expect: { showsOf: [{ name: p, shows: "7|7|7|8, 5|7, 4|(8, 5) (7, 4)" }] } }
    - { do: typeMath, name: w2, value: "9", expect: { showsOf: [{ name: p, shows: "7|7|7|8, 10|7, 9|(8, 10) (7, 9)" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "7|7|9|8, 10|7, 9|(8, 10) (7, 9)" }] } }
expectedFailures:
    cells:
        ref: "#4417, #4587"
        reason: "a property after a property is cells-path-too-deep, and the whole paragraph is an error"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
            - 'after the load: unexpected error cells-path-too-deep at "$v.xs[2].value"'
            - 'after the load: unexpected error cells-arity-mismatch at "<p name=\"p\"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$v.xs[2].value"'
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<p name=\"p\"'
            - 'after step 2 (typeMath): unexpected error cells-path-too-deep at "$v.xs[2].value"'
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<p name=\"p\"'
            - 'after step 3 (typeMath): unexpected error cells-path-too-deep at "$v.xs[2].value"'
            - 'after step 3 (typeMath): unexpected error cells-arity-mismatch at "<p name=\"p\"'
```

```yaml case
name: a change through a chain, and a dragged point a chain reads, are kept through a reload
principle: SAVING-2.1
doenetML: |
    <graph><line name="l" through="(7,8) (9,10)"/><point name="Q">(1/2,2)</point></graph><mathInput name="mi" bindValueTo="$l.points[1].xs[1]"/><textInput name="ti" bindValueTo="$Q.x.latex"/>
    <p name="p">$l.points[1].coords|$Q.x.latex</p>
expect: { showsOf: [{ name: p, shows: "(7, 8)|\\frac{1}{2}" }, { name: ti, shows: "[\\frac{1}{2}]" }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "(3, 8)|\\frac{1}{2}" }], renders: { l: { points: [[3, 8], [9, 10]] } } } }
    - { do: drag, name: Q, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(3, 8)|5" }, { name: ti, shows: "[5]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(3, 8)|5" }] } }
expectedFailures:
    cells:
        ref: "#4417, #2989, #2987"
        reason: "a property after a property is cells-path-too-deep, so nothing takes the change; a point has no xs and a math no latex either"
        fails:
            - "after the load: p shows"
            - "after the load: ti shows"
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].xs[1]"'
            - 'after the load: unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.points[1].coords"'
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): renders l: points"
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$l.points[1].xs[1]"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$l.points[1].coords"'
            - "after step 2 (drag): p shows"
            - "after step 2 (drag): ti shows"
            - 'after step 2 (drag): unexpected error cells-path-too-deep at "$l.points[1].xs[1]"'
            - 'after step 2 (drag): unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after step 2 (drag): unexpected error cells-path-too-deep at "$l.points[1].coords"'
            - "after step 3 (reload): p shows"
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "$l.points[1].xs[1]"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "$Q.x.latex"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "$l.points[1].coords"'
```

```yaml case
name: a step of a chain that names nothing is an error at the reference, after a property, after an index, and where another step follows it
principle: DIAGNOSTICS-2.7
doenetML: |
    <graph><line name="l" through="(7,8) (9,10)"/><point name="Q">(1/2,2)</point></graph>
    <setup><list name="pl" type="point">(1,2) (3,4)</list></setup><p>$Q.bad|$Q.x.bad|$Q.bad.x|$Q.x.bad.latex|$Q.x.Latex|$l.points[1].bad|$l.points[1].x.bad|$pl[2].bad.latex</p>
expect:
    shows: "[graph] ⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: $Q.bad }
        - { level: error, marks: $Q.x.bad }
        - { level: error, marks: $Q.bad.x }
        - { level: error, marks: $Q.x.bad.latex }
        - { level: error, marks: $Q.x.Latex }
        - { level: error, marks: "$l.points[1].bad" }
        - { level: error, marks: "$l.points[1].x.bad" }
        - { level: error, marks: "$pl[2].bad.latex" }
expectedFailures:
    js:
        ref: "#2852"
        reason: "a step that names nothing is a warning, and a blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$Q.x.bad"'
            - 'after the load: no error at "$Q.x.bad.latex"'
            - 'after the load: no error at "$Q.x.Latex"'
            - 'after the load: no error at "$l.points[1].bad"'
            - 'after the load: no error at "$l.points[1].x.bad"'
            - 'after the load: no error at "$pl[2].bad.latex"'
            - 'after the load: unexpected warning doenet-w0104 at "$Q.x.bad"'
            - 'after the load: unexpected warning doenet-w0104 at "$Q.x.bad.latex"'
            - 'after the load: unexpected warning doenet-w0104 at "$Q.x.Latex"'
            - 'after the load: unexpected warning doenet-w0104 at "$l.points[1].bad"'
            - 'after the load: unexpected warning doenet-w0104 at "$l.points[1].x.bad"'
            - 'after the load: unexpected warning doenet-w0104 at "$pl[2].bad.latex"'
```

```yaml case
name: a chain after a literal index past the end the DoenetML fixes, or below 1, is an error
principle: [DIAGNOSTICS-2.7, NAMES-1.3]
doenetML: |
    <graph><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/><line name="l" through="(7,8) (9,10)"/><point name="Q">(1/2,2)</point></graph>
    <setup><list name="pl" type="point">(1,2) (3,4)</list><sequence name="s" from="1" to="3"/><vector name="v" tail="(1,1)" head="(4,5)"/></setup><p>$l.points[3]|$l.points[3].x|$l.points[3].coords|$pg.vertices[4].x.latex|$Q.xs[0]|$Q.xs[0].latex|$pl[5].x.latex|$s[7].value.latex|$v.xs[3].text</p>
expect:
    shows: "[graph] ⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: "$l.points[3]" }
        - { level: error, marks: "$l.points[3].x" }
        - { level: error, marks: "$l.points[3].coords" }
        - { level: error, marks: "$pg.vertices[4].x.latex" }
        - { level: error, marks: "$Q.xs[0]" }
        - { level: error, marks: "$Q.xs[0].latex" }
        - { level: error, marks: "$pl[5].x.latex" }
        - { level: error, marks: "$s[7].value.latex" }
        - { level: error, marks: "$v.xs[3].text" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an index past the end or below 1 is a warning or silent, and a blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$l.points[3]"'
            - 'after the load: no error at "$l.points[3].x"'
            - 'after the load: no error at "$l.points[3].coords"'
            - 'after the load: no error at "$pg.vertices[4].x.latex"'
            - 'after the load: no error at "$Q.xs[0]"'
            - 'after the load: no error at "$Q.xs[0].latex"'
            - 'after the load: no error at "$pl[5].x.latex"'
            - 'after the load: no error at "$s[7].value.latex"'
            - 'after the load: no error at "$v.xs[3].text"'
            - 'after the load: unexpected warning doenet-w0104 at "$Q.xs[0].latex"'
            - 'after the load: unexpected warning doenet-w0104 at "$Q.xs[0]"'
    cells:
        ref: "#3075, #4587"
        reason: "a literal index past the end of a property is silent, and the whole paragraph is one arity error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$l.points[3]"'
            - 'after the load: no error at "$l.points[3].x"'
            - 'after the load: no error at "$l.points[3].coords"'
            - 'after the load: no error at "$pg.vertices[4].x.latex"'
            - 'after the load: no error at "$Q.xs[0]"'
            - 'after the load: no error at "$Q.xs[0].latex"'
            - 'after the load: no error at "$pl[5].x.latex"'
            - 'after the load: no error at "$s[7].value.latex"'
            - 'after the load: no error at "$v.xs[3].text"'
            - 'after the load: unexpected error cells-arity-mismatch at "<p>'
```

```yaml case
name: a property an entry lacks is an error, though the index before it is from an input
principle: DIAGNOSTICS-2.7
doenetML: |
    <graph><line name="l" through="(1,2) (5,6)"/><point name="P">(3,4)</point></graph><mathInput name="n" prefill="1"/>
    <p>$P.xs[$n].bad|$P.xs[$n].Latex|$l.points[$n].bad</p>
expect:
    shows: "[graph] [1] ⟦⟧|⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: "$P.xs[$n].bad" }
        - { level: error, marks: "$P.xs[$n].Latex" }
        - { level: error, marks: "$l.points[$n].bad" }
expectedFailures:
    js:
        ref: "#2852"
        reason: "a property the entry lacks is a warning, and a blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$P.xs[$n].bad"'
            - 'after the load: no error at "$P.xs[$n].Latex"'
            - 'after the load: no error at "$l.points[$n].bad"'
            - 'after the load: unexpected warning doenet-w0104 at "$P.xs[$n].bad"'
            - 'after the load: unexpected warning doenet-w0104 at "$P.xs[$n].Latex"'
            - 'after the load: unexpected warning doenet-w0104 at "$l.points[$n].bad"'
```

### PROPERTIES-1.5: an entry of a property is reached by an index, not by a name of its own

**Rule.** A property that holds several values has its entries read by an index: `$P.xs[2]` is a
point's second coordinate, `$g.vertices[2]` a polygon's second vertex, and `$f.maxima[1]` a
function's first maximum. A point's coordinates are also `$P[2]` and `$P.x`, `$P.y`, `$P.z`. The
names made for each entry by rule, a word and the entry's number (`$P.x2`, `$g.vertex2`,
`$f.maximum1`), are deprecated: the JavaScript core still reads them, for existing documents, as
the entry the index names, with a warning that suggests the index form; the cells core may drop
them, or read them the same way, with the same warning. A tag may still define a name with a
number in it on purpose; it is then a deliberate exception, stated in that tag's spec and listed
with its properties in the schema, not an entry name.

**Examples.**
| Written | Result |
|---|---|
| `<point name="P">(2,3)</point><p>$P.xs[2] $P[2] $P.y</p>` | shows `(2, 3) 3 3 3` |
| `<graph><polygon name="g" vertices="(1,2) (3,4) (5,0)"/></graph><p>$g.vertices[2]</p>` | shows `[graph] (3, 4)` |
| `<setup><function name="f">x^2-2x</function></setup><p>$f.minima[1]</p>` | shows `(1, -1)` |
| `<point name="P">(2,3)</point><p>$P.x1 $P.x2</p>` | on the JavaScript core, shows `(2, 3) 2 3`, with a warning at `$P.x1` and one at `$P.x2`, each suggesting the index form |

**Exceptions.**
- What an index selects, and what it gives when it names nothing: NAMES-1.3.
- A property of several values is one list of them: PROPERTIES-1.1.

**Why.** An index says the same thing on every property that holds several values, and needs no
name made for each entry, which no list of a tag's properties shows.

**Related.** PROPERTIES-1.1, PROPERTIES-1.3, NAMES-1.3.

**Status.** Known violation: #3446 (an entry name is read with no warning). Open: whether entry
names become errors (#3284).

**Cases.**

```yaml case
principle: NAMES-1.3
name: an index reaches a point's coordinates
doenetML: <point name="P">(2,3)</point><p>$P.xs[2] $P[2] $P.y</p>
expect:
    shows: "(2, 3) 3 3 3"
    references:
        - { ref: "$P.xs[1]", value: 2 }
        - { ref: "$P[1]", value: 2 }
        - { ref: $P.x, value: 2 }
```

```yaml case
principle: NAMES-1.3
name: an index reaches a polygon's vertices
doenetML: <graph><polygon name="g" vertices="(1,2) (3,4) (5,0)"/></graph><p>$g.vertices[2]</p>
expect:
    shows: "[graph] (3, 4)"
    references:
        - { ref: "$g.vertices[3]", value: "(5,0)" }
```

```yaml case
principle: NAMES-1.3
name: an index reaches a function's minima
doenetML: <setup><function name="f">x^2-2x</function></setup><p>$f.minima[1]</p>
expect:
    shows: "(1, -1)"
```

```yaml case
name: a point's entry name is still read, with a warning
doenetML: <point name="P">(2,3)</point><p>$P.x1 $P.x2</p>
expect:
    shows: "(2, 3) 2 3"
    diagnostics:
        - { level: warning, marks: $P.x1 }
        - { level: warning, marks: $P.x2 }
expectedFailures:
    js:
        ref: "#3446"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$P.x1"'
            - 'after the load: no warning at "$P.x2"'
    cells:
        ref: "#3448"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$P.x1"'
            - 'after the load: no warning at "$P.x2"'
```

```yaml case
name: a polygon's entry name is still read, with a warning
doenetML: |
    <graph>
      <triangle name="t" vertices="(1,2) (3,4) (5,0)"/>
      <point name="E" extend="$t.vertex1"/>
    </graph>
    <p name="q">$t.vertexX1_2</p>
expect:
    renders:
        E: { coords: [1, 2] }
    showsOf:
        - { name: q, shows: "2" }
    diagnostics:
        - { level: warning, marks: $t.vertex1 }
        - { level: warning, marks: $t.vertexX1_2 }
steps:
    - do: drag
      name: E
      to: [-2, 6]
      expect:
          renders:
              t: { vertices: [[-2, 6], [3, 4], [5, 0]] }
expectedFailures:
    js:
        ref: "#3446"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$t.vertex1"'
            - 'after the load: no warning at "$t.vertexX1_2"'
    cells:
        ref: "#3448"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$t.vertex1"'
            - 'after the load: no warning at "$t.vertexX1_2"'
```

```yaml case
name: a line segment's entry names are still read, with a warning
doenetML: |
    <graph>
      <lineSegment name="l" endpoints="(-5,9) (1,2)"/>
      <point name="A" extend="$l.endpoint1"/>
      <point name="B" extend="$l.endpoint2"/>
    </graph>
expect:
    renders:
        A: { coords: [-5, 9] }
        B: { coords: [1, 2] }
    diagnostics:
        - { level: warning, marks: $l.endpoint1 }
        - { level: warning, marks: $l.endpoint2 }
steps:
    - do: drag
      name: B
      to: [3, -4]
      expect:
          renders:
              l: { endpoints: [[-5, 9], [3, -4]] }
    - do: drag
      name: A
      to: [0, 6]
      expect:
          renders:
              l: { endpoints: [[0, 6], [3, -4]] }
expectedFailures:
    js:
        ref: "#3446"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$l.endpoint1"'
            - 'after the load: no warning at "$l.endpoint2"'
    cells:
        ref: "#3448"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$l.endpoint1"'
            - 'after the load: no warning at "$l.endpoint2"'
```

```yaml case
name: a vector's entry names are still read, with a warning
doenetML: <vector name="v" tail="(1,5)" head="(7,3)"/><p>$v.x1 $v.x2 $v.headX1 $v.headX2</p>
expect:
    shows: "(6, -2) 6 -2 7 3"
    diagnostics:
        - { level: warning, marks: $v.x1 }
        - { level: warning, marks: $v.x2 }
        - { level: warning, marks: $v.headX1 }
        - { level: warning, marks: $v.headX2 }
expectedFailures:
    js:
        ref: "#3446"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$v.x1"'
            - 'after the load: no warning at "$v.x2"'
            - 'after the load: no warning at "$v.headX1"'
            - 'after the load: no warning at "$v.headX2"'
    cells:
        ref: "#3448"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$v.x1"'
            - 'after the load: no warning at "$v.x2"'
            - 'after the load: no warning at "$v.headX1"'
            - 'after the load: no warning at "$v.headX2"'
```

```yaml case
name: a math's entry name is still read, with a warning
doenetML: <setup><math name="m">(a,b,c,d)</math></setup><p>$m.x1 $m.x4</p>
expect:
    shows: "a d"
    diagnostics:
        - { level: warning, marks: $m.x1 }
        - { level: warning, marks: $m.x4 }
expectedFailures:
    js:
        ref: "#3446"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$m.x1"'
            - 'after the load: no warning at "$m.x4"'
    cells:
        ref: "#3448"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$m.x1"'
            - 'after the load: no warning at "$m.x4"'
```

### PROPERTIES-2.1: a property with an attribute's name is the attribute's value

**Rule.** Where a tag has a property with the same name as one of its attributes, the property
is the value the attribute sets: what is written, or the default when it isn't written. So a
document can read a setting (`$g.xMin`, `$n.displayDigits`) without knowing whether it was written
or how.

**Examples.**
| Written | Result |
|---|---|
| `<graph name="g" xMin="-4"/><p>$g.xMin $g.xMax</p>` | shows `[graph] -4 10` |
| `<number name="n" displayDigits="2">1.2345</number><p>$n.displayDigits</p>` | shows `1.2 2` |
| `<math name="m" simplify>x+x</math><p>$m.simplify</p>` | shows `2 x full` |
| `<text name="t" hide>a</text><p>$t.hide</p>` | shows `true` |

**Exceptions.**
- `$ans.maxNumAttempts` is the limit that applies, which a host can lower: ANSWERS-1.4.
- A collection has as its own only the properties that describe it as a whole, such as `<tally>`'s
  `categories` or a list's `maxNumber`: LISTS-2.3.
- Not every attribute has a property of its name: `$l.through` of a `<line>` is an error today. One
  is added when a use for it is shown; this rule says only what such a property gives.

**Related.** PROPERTIES-1.1, ATTRIBUTES-1.1, ATTRIBUTES-2.1, ANSWERS-1.4.

**Status.** Holds.

**Cases.**

```yaml case
name: a property is the attribute's value, written or default
doenetML: <graph name="g" xMin="-4"/><p>$g.xMin $g.xMax</p>
expect: { shows: "[graph] -4 10" }
```

```yaml case
name: a display setting read as a property
doenetML: <number name="n" displayDigits="2">1.2345</number><p>$n.displayDigits</p>
expect: { shows: 1.2 2 }
```

```yaml case
name: a keyword attribute read as a property
doenetML: <math name="m" simplify>x+x</math><p>$m.simplify</p>
expect: { shows: 2 x full }
```

```yaml case
name: hide read as a property
doenetML: <text name="t" hide>a</text><p>$t.hide</p>
expect: { shows: "true" }
```

```yaml case
name: fixed, fixLocation and draggable are properties of a point
principle: [INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q" draggable="false">(1,2)</point>
      <point name="R" fixed>(1,2)</point>
      <point name="S" fixLocation>(1,2)</point>
    </graph>
expect:
    references:
        - { ref: $P.draggable, value: true }
        - { ref: $Q.draggable, value: false }
        - { ref: $R.fixed, value: true }
        - { ref: $P.fixed, value: false }
        - { ref: $S.fixLocation, value: true }
        - { ref: $P.fixLocation, value: false }
```

### PROPERTIES-1.4: `sectionNumber` is the number shown, a text; `ownNumber` is a section's own place, a number

**Rule.** A section, and every component numbered as sections are (a `<problem>`, an `<example>`,
an item of a list of problems), has two numbers. `sectionNumber` is the number shown, a text: a
section inside a section includes its parent's number, so the third section in section 2 has
`sectionNumber` `2.3`. `ownNumber` is its own place among what it is numbered with, as a number:
`3` for that section. A component that shows no number, such as a `<proof>`, has neither: both are
blank. To compare or compute with a section's place, use `ownNumber`: as texts, `2.10` doesn't
come after `2.9`.

**Examples.**
| Written | Result |
|---|---|
| `<section name="a"/><section name="b"><section name="b1"/><section name="b2"/></section><p>$b2.sectionNumber $b2.ownNumber $b.ownNumber</p>` | shows `2.2 2 2` |
| `<section name="b"><proof name="pr">x</proof></section><p>[$pr.ownNumber] [$pr.sectionNumber]</p>` | shows `[＿] [＿]`: the proof starts closed |
| `<section name="s1"/><section name="s2"/><section name="s3"><section name="t1"/><section name="t2"/></section><p><boolean>$t2.ownNumber > 1</boolean> <boolean>$t2.ownNumber < $s3.ownNumber</boolean></p>` | shows `true true` |
| `<section name="s"/><section name="t"/><p><number>$t.ownNumber + 1</number></p>` | shows `3` |
| `<section name="s"/><section name="t"/><p><boolean>$t.sectionNumber > 1</boolean></p>` | shows `false`, with a warning at `$t.sectionNumber` that suggests `$t.ownNumber` |

**Exceptions.**
- What a section is numbered among: PROPERTIES-2.2.
- Ordering a text against a number is a type mix: VALUES-1.4.

**Why.** The number shown joins the numbers of the sections around it, so it can't be a number:
section 2.10 follows 2.9, but the number 2.10 is less than 2.9.

**Related.** PROPERTIES-2.2, PROPERTIES-1.1, VALUES-1.2, VALUES-1.4.

**Status.** Known violation: #3210 (the type mix's warning marks the whole `<boolean>`).

**Cases.**

```yaml case
name: sectionNumber is the number shown; ownNumber is the section's own place
doenetML: <section name="a"/><section name="b"><section name="b1"/><section name="b2"/></section><p>$b2.sectionNumber $b2.ownNumber $b.ownNumber</p>
expect: { shows: 2.2 2 2 }
```

```yaml case
name: a component that shows no number has neither number
doenetML: <section name="b"><proof name="pr">x</proof></section><p>[$pr.ownNumber] [$pr.sectionNumber]</p>
expect: { shows: "[＿] [＿]" }
```

```yaml case
name: ownNumber compares as a number
doenetML: <section name="s1"/><section name="s2"/><section name="s3"><section name="t1"/><section name="t2"/></section><p><boolean>$t2.ownNumber > 1</boolean> <boolean>$t2.ownNumber < $s3.ownNumber</boolean></p>
expect: { shows: true true }
```

```yaml case
name: ownNumber computes as a number
doenetML: <section name="s"/><section name="t"/><p><number>$t.ownNumber + 1</number></p>
expect: { shows: "3" }
```

```yaml case
name: ordering sectionNumber against a number is a type mix
doenetML: <section name="s"/><section name="t"/><p><boolean>$t.sectionNumber > 1</boolean></p>
expect:
    shows: "false"
    diagnostics:
        - { level: warning, marks: $t.sectionNumber, code: doenet-w0204 }
expectedFailures:
    js:
        ref: "#3210"
        reason: "the warning marks the whole <boolean>"
        fails:
            - 'after the load: no warning at "$t.sectionNumber"'
            - 'after the load: unexpected warning doenet-w0204 at "<boolean>$t.sectionNumber >'
```

### PROPERTIES-2.2: sections are numbered among themselves, and titled blocks share a counter within their section

**Rule.** Within a section, the sections inside it (`<section>` and its subsections, `<paragraphs>`,
`<problems>`, `<exercises>`) are numbered among themselves, 1, 2, 3, …, and the titled blocks (`<aside>`,
`<definition>`, `<example>`, `<problem>`, …) share another counter, also from 1, as PreTeXt numbers
them. A block's `sectionNumber` includes its section's number only with `includeParentNumber`.
Containers that show no number of their own (a `<div>`, a `<cascade>`) don't interrupt either count.
Titled blocks inside a titled block are numbered from 1 within it. Sections in a block that isn't a
division (a `<blockQuote>`, an `<li>`, a `<sideBySide>`, a `<paginator>`, a `<hint>`, a `<solution>`,
a `<proof>`, a `<span>`) are numbered from 1 there. After any of these, the count around it goes on
from where it was. A section that extends another is numbered where it is shown.

**Examples.**
| Written | Result |
|---|---|
| `<section><definition name="d">x</definition><section name="t"/><example name="e">y</example><section name="u"/></section><p>$d.sectionNumber $t.sectionNumber $e.sectionNumber $u.sectionNumber</p>` | shows `x y 1 1.1 2 1.2` |
| `<section><definition name="d" includeParentNumber>x</definition></section><p>$d.sectionNumber</p>` | shows `x 1.1` |
| `<section name="a"/><div><section name="b"/></div><section name="c"/><p>$a.sectionNumber $b.sectionNumber $c.sectionNumber</p>` | shows `1 2 3` |

**Exceptions.** The number shown against a section's own place: PROPERTIES-1.4.

**Why.** A reader looks for Example 2 among the examples, not among the sections around it.

**Related.** PROPERTIES-1.4.

**Status.** Known violations: #4377 (the cells core: a section inside an extend of a `<div>` reads the
source's number), #4382 (the JavaScript core: a `<div>` in a `<span>` starts the count over).

**Cases.**

```yaml case
name: sections and titled blocks are numbered on two counters
doenetML: <section><definition name="d">x</definition><section name="t"/><example name="e">y</example><section name="u"/></section><p>$d.sectionNumber $t.sectionNumber $e.sectionNumber $u.sectionNumber</p>
expect: { shows: x y 1 1.1 2 1.2 }
```

```yaml case
name: a titled block includes its section's number with includeParentNumber
doenetML: <section><definition name="d" includeParentNumber>x</definition></section><p>$d.sectionNumber</p>
expect: { shows: x 1.1 }
```

```yaml case
name: a div doesn't interrupt the count
doenetML: <section name="a"/><div><section name="b"/></div><section name="c"/><p>$a.sectionNumber $b.sectionNumber $c.sectionNumber</p>
expect: { shows: 1 2 3 }
```

```yaml case
name: sections in a cascade, a div or a group are counted with those around them
principle: section.number
doenetML: |
    <section/><section><subsection name="a"/><cascade><subsection name="b"/></cascade><div><subsection name="c"/><cascade><subsection name="d"/></cascade></div><group><subsection name="e"/></group><subsection name="f"/></section>
    <cascade><section name="g"/></cascade><section name="h"/>
    <p name="p">$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber $e.sectionNumber $f.sectionNumber $g.sectionNumber $h.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "2.1 2.2 2.3 2.4 2.5 2.6 3 4" }] }
```

```yaml case
name: in a cascade, a problem is its section's first titled block and a subsection with includeParentNumber its first subsection
doenetML: |
    <section name="first"><title>First</title></section>
    <section name="second"><title>Second</title><cascade><problem name="p"><p>a</p></problem><subsection name="ss" includeParentNumber><title>Inner</title></subsection></cascade></section>
    <p name="n">$second.sectionNumber $p.sectionNumber $ss.sectionNumber</p>
expect: { showsOf: [{ name: n, shows: "2 1 2.1" }] }
```

```yaml case
name: sections in a cascade around the document's content are numbered as its top-level sections, a figure before them taking no place
principle: section.number
doenetML: |
    <figure name="f"><caption>before</caption></figure>
    <cascade><section name="a"><title>A</title><subsection name="aa"><title>AA</title></subsection></section><section name="b"><title>B</title></section></cascade>
    <p name="n">$a.sectionNumber $aa.sectionNumber $b.sectionNumber</p>
expect: { showsOf: [{ name: n, shows: "1 1.1 2" }] }
```

```yaml case
name: problems in a problems are numbered on through a cascade, before, between and after them
principle: problem.number
doenetML: |
    <problems><cascade><problem name="a"><p>a</p></problem><problem name="b"><p>b</p></problem></cascade><problem name="c"><p>c</p></problem><cascade><problem name="d"><p>d</p></problem></cascade><problem name="e"><p>e</p></problem></problems>
    <p name="n">$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber $e.sectionNumber</p>
expect: { showsOf: [{ name: n, shows: "1 2 3 4 5" }] }
```

```yaml case
name: exercises in an exercises are numbered on through cascades nested two deep
principle: problem.number
doenetML: |
    <exercises><exercise name="a"><p>a</p></exercise><cascade><exercise name="b"><p>b</p></exercise><cascade><exercise name="c"><p>c</p></exercise><exercise name="d"><p>d</p></exercise></cascade><exercise name="e"><p>e</p></exercise></cascade><cascade><cascade><exercise name="f"><p>f</p></exercise></cascade></cascade><exercise name="g"><p>g</p></exercise></exercises>
    <p name="n">$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber $e.sectionNumber $f.sectionNumber $g.sectionNumber</p>
expect: { showsOf: [{ name: n, shows: "1 2 3 4 5 6 7" }] }
```

```yaml case
name: the parts of a problem are numbered on through a cascade
principle: problem.parts
doenetML: |
    <problem><cascade><part name="a"><p>a</p></part><part name="b"><p>b</p></part></cascade><part name="c"><p>c</p></part></problem>
    <p name="n">$a.sectionNumber $b.sectionNumber $c.sectionNumber</p>
expect: { showsOf: [{ name: n, shows: "1 2 3" }] }
```

```yaml case
name: titled blocks in a div are counted with those around them, apart from the sections
principle: problem.number
doenetML: |
    <section name="a"/><div><example name="b"/><problem name="c"/><section name="d"/></div><theorem name="e"/><section name="f"/>
    <p name="p">$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber $e.sectionNumber $f.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1 1 2 2 3 3" }] }
```

```yaml case
name: an aside, a theorem, a note and objectives are counted with the titled blocks, and paragraphs with the sections
principle: PROPERTIES-1.4
doenetML: |
    <aside name="a"/><section/><objectives name="o"/><theorem name="t"/><note name="n"/><paragraphs name="q"/>
    <p name="p">[$a.title] [$t.title] [$n.title] $o.sectionNumber $q.sectionNumber $n.ownNumber</p>
expect: { showsOf: [{ name: p, shows: "[Aside 1] [Theorem 3] [Note 4] 2 2 4" }] }
expectedFailures:
    cells:
        ref: "#2866"
        reason: "an aside has no title property"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a.title"'
```

```yaml case
name: a block with includeParentNumber among subsections is numbered among blocks, and a problem in a section has no parent number
principle: [problem.number, problem.title]
doenetML: |
    <section/><section><subsection/><example name="e" includeParentNumber/><subsection name="s"/><example name="f" includeParentNumber/><problem name="q"/><exercise name="r"/></section>
    <p name="p">[$e.title] [$f.title] $s.sectionNumber [$q.title] [$r.title] $q.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "[Example 2.1] [Example 2.2] 2.2 [Problem 3] [Exercise 4] 3" }] }
```

```yaml case
name: a problems and an exercises are numbered among the sections, and what is in them from 1
doenetML: <section name="a"/><exercises name="b"><exercise name="x"/></exercises><section name="c"/><problems name="d"><problem name="y"/><problem name="z"/></problems><section name="e"/><p name="p">$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber $e.sectionNumber|$x.sectionNumber $y.sectionNumber $z.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1 2 3 4 5|1 1 2" }] }
```

```yaml case
name: sections in a block that isn't a division are numbered from 1, and the count around it goes on
doenetML: |
    <section name="a"/>
    <blockQuote><section name="b1"/><section name="b2"/></blockQuote>
    <ul><li><section name="c1"/><section name="c2"/></li></ul>
    <proof><section name="d1"/><section name="d2"/></proof>
    <sideBySide><section name="f1"/><section name="f2"/></sideBySide>
    <paginator><section name="g1"/><section name="g2"/></paginator>
    <hint><section name="h1"/><section name="h2"/></hint>
    <span><section name="i1"/><section name="i2"/></span>
    <section name="z"/>
    <p name="p">$a.sectionNumber|$b1.sectionNumber $b2.sectionNumber|$c1.sectionNumber $c2.sectionNumber|$d1.sectionNumber $d2.sectionNumber|$f1.sectionNumber $f2.sectionNumber|$g1.sectionNumber $g2.sectionNumber|$h1.sectionNumber $h2.sectionNumber|$i1.sectionNumber $i2.sectionNumber|$z.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1|1 2|1 2|1 2|1 2|1 2|1 2|1 2|2" }] }
```

```yaml case
name: sections in a solution are numbered from 1, through a div, and the count around it goes on
doenetML: <section name="a"/><solution name="s"><section name="b"/><div><section name="c"/></div><section name="d"/></solution><section name="z"/><p name="p">$a.sectionNumber $z.sectionNumber|$b.sectionNumber $c.sectionNumber $d.sectionNumber</p>
expect: {}
steps:
    - { do: open, name: s, expect: { showsOf: [{ name: p, shows: "1 2|1 2 3" }] } }
```

```yaml case
name: titled blocks in a titled block are numbered from 1 within it, and the count around it goes on
doenetML: <example name="a"/><theorem name="b"><example name="c"/><example name="d"/></theorem><example name="e"/><p name="p">$a.sectionNumber $b.sectionNumber|$c.sectionNumber $d.sectionNumber|$e.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1 2|1 2|3" }] }
```

```yaml case
name: a section that extends a later one is numbered where it is shown
doenetML: <section name="x" extend="$later"/><section name="mid"/><section name="later"><p>hi</p></section><p name="p">$x.sectionNumber $mid.sectionNumber $later.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1 2 3" }] }
```

```yaml case
name: a div and a cascade in a block that isn't a division don't interrupt its count
doenetML: <section name="a"/><blockQuote><section name="b"/><div><section name="c"/></div><cascade><div><section name="d"/></div></cascade><section name="e"/></blockQuote><section name="z"/><p name="p">$a.sectionNumber|$b.sectionNumber $c.sectionNumber $d.sectionNumber $e.sectionNumber|$z.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1|1 2 3 4|2" }] }
```

```yaml case
name: a reference to a section, or an extend of a repeated section, is numbered where it is shown, as the sections before it change
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="2"/>
    <conditionalContent condition="$b"><section/><section/></conditionalContent>
    $later
    <repeatForSequence name="r" length="$n"><section name="x"/></repeatForSequence>
    <section extend="$r[2].x" name="c"/>
    <section name="s"/>
    <section name="later"/>
    <p name="p">$r[2].x.sectionNumber $c.sectionNumber $s.sectionNumber $later.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "3 4 5 6" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "5 6 7 8" }] } }
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "5 8 9 10" }] } }
expectedFailures:
    cells:
        ref: "#1499"
        reason: "an index into a repeat whose length a reader enters is an info (doenet-i0054) on the cells core"
        fails:
            - 'after the load: unexpected info doenet-i0054 at "<section extend=\"$r[2].x\" name=\"c\"/>"'
            - 'after the load: unexpected info doenet-i0054 at "$r[2].x.sectionNumber"'
            - 'after step 1 (setBoolean): unexpected info doenet-i0054 at "<section extend=\"$r[2].x\" name=\"c\"/>"'
            - 'after step 1 (setBoolean): unexpected info doenet-i0054 at "$r[2].x.sectionNumber"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "<section extend=\"$r[2].x\" name=\"c\"/>"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$r[2].x.sectionNumber"'
```

```yaml case
name: a section in an extend of a div is numbered where it is shown
doenetML: <div extend="$d" name="e"/><section name="s"/><div name="d"><section name="y"/></div><p name="p">$e.y.sectionNumber $s.sectionNumber $d.y.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1 2 3" }] }
expectedFailures:
    cells:
        ref: "#4377"
        reason: "the source's number is read"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a section shown while a section in a block has some number is no cycle, since the block counts from 1
principle: NAMES-1.7
doenetML: <conditionalContent condition="$s.sectionNumber = 1"><section name="x"><p>hi</p></section></conditionalContent><blockQuote><section name="s"/></blockQuote><p name="p">$s.sectionNumber</p>
expect: { shows: hi 1 }
```

```yaml case
name: a div in a span doesn't interrupt its count
doenetML: <span><section name="b"/><div><section name="c"/><section name="d"/></div><section name="e"/></span><section name="z"/><p name="p">$b.sectionNumber $c.sectionNumber $d.sectionNumber $e.sectionNumber|$z.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1 2 3 4|1" }] }
expectedFailures:
    js:
        ref: "#4382"
        reason: "the div starts the count over"
        fails:
            - "after the load: p shows"
```

---

## Tier 3

- **What a property keeps is declared property by property** in the JavaScript core, by two
  mechanisms (`attributesToShadow`, and `addAttributeComponentsShadowingStateVariables` in about 40
  component files), so a property that keeps more than the display settings, or fewer, is an
  accident of its declaration. Making "the display settings, nothing else" the one default, with
  an exception only where a list entry needs more (`fixed`, `hide`, `styleNumber`, `draggable`,
  `renderMode`, LISTS-1.4), is #3182.
