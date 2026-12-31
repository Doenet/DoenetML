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
#2581 (`$s.items` of a slider given `from`, `to` and `step` is empty, and takes no index), #4451
(`$m.value` of an unordered math is compared in any order), #5242 (the cells core: a number made
from a `value` keeps its source's `renderAsMath`).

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
```

```yaml case
name: a slider's items are a list, which an index reads
doenetML: <slider name="s"><number>1</number><number>5</number></slider><p>$s.items</p><p>$s.items[2]</p>
expect: { shows: "1, 5 5" }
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
```

```yaml case
name: a list made from a property's values isn't hidden with its point, and is fixed when the point is
principle: [LISTS-2.3, INHERITANCE-1.6]
doenetML: |
    <graph><point name="P" hide>(1,2)</point><point name="Q" fixed>(3,4)</point></graph><p name="r"><list extend="$P.xs" name="l"/> | <list extend="$Q.xs" name="m"/></p><p name="s">$l.hide $l.fixed $m.hide $m.fixed</p>
expect: { showsOf: [{ name: r, shows: "1, 2 | 3, 4" }, { name: s, shows: "false false false true" }] }
```

```yaml case
name: a number and a math holding a point's coordinate follow a drag, with the point's display settings
principle: VALUES-2.1
doenetML: <graph><point name="P" displayDigits="2">(1.23456,2)</point></graph><p><number>$P.x</number>|<math>$P.x</math></p>
expect: { shows: "[graph] 1.2|1.2" }
steps:
    - { do: drag, name: P, to: [4.5678, 5], expect: { shows: "[graph] 4.6|4.6" } }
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

```yaml case
name: a boolean, a text and a coords made from a property, one of them hidden, and tags made from those, show the property
doenetML: |
    <math name="x" displayBlanks="false" hide>x</math>
    <point name="A" labelIsName>(1,2)</point><point name="A2" extend="$A"/>
    <p name="p"><boolean extend="$x.displayBlanks"/>|<text name="f" extend="$x.format"/>|<text name="h" extend="$x.format" hide/>|<text extend="$f" hide/>|<text extend="$h"/>|$x.format</p>
    <p name="q"><coords name="c" extend="$A.coords"/>|<text extend="$c.latex"/>|<coords name="d" extend="$A2.coords"/>|<text extend="$d.latex"/></p>
expect: { showsOf: [{ name: p, shows: "false|text||||text" }, { name: q, shows: "(1, 2)|\\left( 1, 2 \\right)|(1, 2)|\\left( 1, 2 \\right)" }] }
```

```yaml case
name: a reference is hidden with its referent and comes back with it, its value isn't, and a tag made from the value has none of the referent's style or renderMode
doenetML: |
    <booleanInput name="h" prefill="true"/><setup><text name="t" hide="$h">secret</text><number name="n" styleNumber="2" renderAsMath>5</number><math name="m" styleNumber="3" renderMode="display">x</math></setup>
    <p name="p">A $t B $t.value</p>
    <p name="q"><number name="ne" extend="$n"/> <number name="nv" extend="$n.value"/> <math name="me" extend="$m"/> <math name="mv" extend="$m.value"/></p>
    <p name="r">$ne.styleNumber $nv.styleNumber|$me.styleNumber $mv.styleNumber|$me.renderMode $mv.renderMode|$ne.renderAsMath</p>
expect:
    showsOf: [{ name: p, shows: "A B secret" }, { name: q, shows: "5 5 x x" }, { name: r, shows: "2 0|3 0|display inline|true" }]
    renders: { ne: { textColor: "#D4042D" }, nv: { textColor: black }, me: { textColor: "#BE5A0E" }, mv: { textColor: black } }
steps:
    - { do: setBoolean, name: h, value: false, expect: { showsOf: [{ name: p, shows: "A secret B secret" }] } }
    - { do: setBoolean, name: h, value: true, expect: { showsOf: [{ name: p, shows: "A B secret" }] } }
```

```yaml case
name: the value of an entry of a list or a collect is shown though the entry is hidden, and a tag made from it has none of the entry's style or hide
principle: LISTS-1.4
doenetML: |
    <setup><section name="s"><math styleNumber="3" hide>x</math><text styleNumber="4" hide>hi</text></section><list name="l" type="math"><math styleNumber="3" hide>y</math></list></setup>
    <collect name="cm" componentType="math" from="$s"/><collect name="ct" componentType="text" from="$s"/>
    <p name="p">$cm[1].value|$ct[1].value|$l[1].value</p>
    <p name="q"><math name="a" extend="$cm[1].value"/>|<text name="b" extend="$ct[1].value"/>|<math name="c" extend="$l[1].value"/></p>
    <p name="r">$a.styleNumber $a.hide|$b.styleNumber $b.hide|$c.styleNumber $c.hide</p>
expect: { showsOf: [{ name: p, shows: "x|hi|y" }, { name: q, shows: "x|hi|y" }, { name: r, shows: "0 false|0 false|0 false" }] }
expectedFailures:
    js:
        ref: "#5041"
        reason: ".value after an index into a list or a collect is the entry itself, hidden and in its style"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
```

```yaml case
name: a number made from a number's value keeps its display digits, and not its renderAsMath
doenetML: |
    <number name="n" renderAsMath displayDigits="3">1.23456</number><number name="m" extend="$n.value"/><number name="k" extend="$n"/>
    <p name="p">$m.renderAsMath $k.renderAsMath</p>
expect: { shows: "1.23 1.23 1.23 false true" }
expectedFailures:
    cells:
        ref: "#5242"
        reason: "renderAsMath follows the value"
        fails:
            - "after the load: shows"
```

```yaml case
name: a reference is drawn in its source's color and typeset as it is, and one to its value isn't
doenetML: |
    <number name="n" renderAsMath styleNumber="2">5</number><math name="m" renderMode="display" styleNumber="2">x</math>
    <p name="p">$n $n.value $m $m.value</p>
expect:
    renders:
        p:
            values:
                - { as: inline, textColor: "#D4042D" }
                - { as: text, textColor: black }
                - { as: display, textColor: "#D4042D" }
                - { as: inline, textColor: black }
expectedFailures:
    cells:
        ref: "#5812"
        reason: "a number with renderAsMath is drawn as text"
        fails:
            - 'after the load: renders p: values'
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
    <p><mathInput name="x1" bindValueTo="$P.xs[1]"/></p>
expect:
    shows: "[graph: point] [1]"
    references:
        - { ref: $coords.text, value: "(1, 2)" }
        - { ref: $ss.cellA1.text, value: "(1, 2)" }
    diagnostics:
        - { level: info, marks: 'coords="$(coords.math)"' }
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
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "coords=\"$(coords.math)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "coords=\"$(coords.math)\""'
```

```yaml case
name: an input bound to a coordinate of a point read from a spreadsheet's cell holding a math changes the cell
doenetML: |
    <tabular><row><cell extend="$ss.cellA1" name="A1"/></row></tabular>
    <spreadsheet name="ss"><cell name="coords"><math>(1,2)</math></cell></spreadsheet>
    <graph><point name="P" coords="$(coords.math)"/></graph>
    <p><mathInput name="x1" bindValueTo="$P.xs[1]"/></p>
expect:
    shows: "[graph: point] [1]"
    references:
        - { ref: $coords.text, value: "(1, 2)" }
        - { ref: $A1.text, value: "(1, 2)" }
    diagnostics:
        - { level: info, marks: 'coords="$(coords.math)"' }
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
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "coords=\"$(coords.math)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "coords=\"$(coords.math)\""'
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
index from an input), #2674 (nor is an index past a fixed end an error).

**Cases.**

```yaml case
name: a property after a math property is that math's
doenetML: <point name="Q">(x^2,2)</point><p>$Q.x.latex</p>
expect: { shows: "(x^{2}, 2) x^{2}" }
```

```yaml case
name: a property after a point of a line is that point's
doenetML: <graph><line name="l" through="(1,2) (3,4)"/></graph><p>$l.points[1].coords</p>
expect: { shows: "[graph] (1, 2)" }
```

```yaml case
name: a property after a vector's head is that point's
doenetML: <vector name="v" head="(3,4)" tail="(1,1)"/><p>$v.head.xs</p>
expect: { shows: "(2, 3) 3, 4" }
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
```

```yaml case
name: a property after a property of a point is that value's, as after a math
doenetML: |
    <graph><point name="Q">(1/2,2)</point></graph>
    <p name="p">$Q.x.latex|$Q.xs[1].latex|$Q.x.text|$Q.xs[1].text|$Q.coords.text|$Q.x.latex.text</p>
    <p name="q">$Q.latex|$Q.coords.latex</p>
expect: { showsOf: [{ name: p, shows: "\\frac{1}{2}|\\frac{1}{2}|1/2|1/2|(1/2, 2)|\\frac{1}{2}" }, { name: q, shows: "\\left( \\frac{1}{2}, 2 \\right)|\\left( \\frac{1}{2}, 2 \\right)" }] }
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
```

```yaml case
name: a chain is read in an attribute, in a math, and on a tag whose own properties follow
principle: NAMES-1.3
doenetML: |
    <graph><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/><line name="l" through="(7,8) (9,10)"/><point name="Q">(1/2,2)</point>
    <point name="R" x="$pg.vertices[3].coords.x" y="$l.points[1].xs[2]"/></graph>
    <p name="p"><math extend="$l.points[1].xs[1]"/>|<text name="t" extend="$Q.x.latex"/> $t|<math name="a" extend="$pg.vertices[2].coords"/> $a.x|<math>$l.points[1].xs[1] + 1</math></p>
expect: { renders: { R: { coords: [5, 8] } }, showsOf: [{ name: p, shows: "7|\\frac{1}{2} \\frac{1}{2}|(3, 4) 3|7 + 1" }] }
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
expect: { showsOf: [{ name: p, shows: "\\left( 3, 4 \\right)|3|4|\\left( 5, 4 \\right)|5|y|2" }, { name: q, shows: "\\left( 1, 2 \\right)|1" }], diagnostics: [{ level: info, marks: '$pl[$n].coords.latex' }, { level: info, marks: '<text extend="$pl[$n].x.latex"/>' }] }
steps:
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: q, shows: "\\left( 5, 6 \\right)|5" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: q, shows: "\\left( 3, 4 \\right)|3" }] } }
    - { do: typeMath, name: w, value: "9", expect: { showsOf: [{ name: r, shows: "(1, 2), (3, 4), (9, 6)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$pl[$n].coords.latex"'
            - 'no info at "<text extend=\"$pl[$n].x.latex\"/>"'
```

```yaml case
name: a chain through an index from an input follows the index, in a paragraph and on a tag; a copy keeps what it read
principle: [NAMES-1.3, COPIES-1.5]
doenetML: |
    <graph><line name="l" through="(7,8) (9,10)"/></graph><mathInput name="pn" prefill="1"/><mathInput name="cn" prefill="1"/>
    <p name="p">$l.points[$pn].xs[$cn]|$l.points[$pn].coords.latex|<math name="m" extend="$l.points[$pn].coords"/> $m.x|<math extend="$l.points[2].xs[$pn]"/>|<text extend="$l.points[$pn].coords.latex"/></p>
    <p name="q"><math copy="$l.points[$pn].coords"/></p>
expect: { showsOf: [{ name: p, shows: "7|\\left( 7, 8 \\right)|(7, 8) 7|9|\\left( 7, 8 \\right)" }, { name: q, shows: "(7, 8)" }], diagnostics: [{ level: info, marks: '$l.points[$pn].xs[$cn]' }, { level: info, marks: '$l.points[$pn].coords.latex' }, { level: info, marks: '<math name="m" extend="$l.points[$pn].coords"/>' }, { level: info, marks: '<math extend="$l.points[2].xs[$pn]"/>' }, { level: info, marks: '<text extend="$l.points[$pn].coords.latex"/>' }] }
steps:
    - { do: typeMath, name: cn, value: "2", expect: { showsOf: [{ name: p, shows: "8|\\left( 7, 8 \\right)|(7, 8) 7|9|\\left( 7, 8 \\right)" }] } }
    - { do: typeMath, name: pn, value: "2", expect: { showsOf: [{ name: p, shows: "10|\\left( 9, 10 \\right)|(9, 10) 9|10|\\left( 9, 10 \\right)" }, { name: q, shows: "(7, 8)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l.points[$pn].xs[$cn]"'
            - 'no info at "$l.points[$pn].coords.latex"'
            - 'no info at "<math name=\"m\" extend=\"$l.points[$pn].coords\"/>"'
            - 'no info at "<math extend=\"$l.points[2].xs[$pn]\"/>"'
            - 'no info at "<text extend=\"$l.points[$pn].coords.latex\"/>"'
    cells:
        ref: "#3949"
        reason: "an info at a copy, which holds the value it was made with, so no reader can make it missing"
        fails:
            - 'unexpected info doenet-i0054 at "<math copy=\"$l.points[$pn].coords\"/>"'
```

```yaml case
name: a property after an entry of a vector's components is that math's, and a change to it moves the head
principle: [LISTS-2.3, INTERACTION-1.2]
doenetML: |
    <graph><vector name="v" tail="(1,1)" head="(4,5)"/></graph><mathInput name="n" prefill="1"/><mathInput name="w" bindValueTo="$v.xs[1]"/><mathInput name="w2" bindValueTo="$v.xs[2].value"/>
    <p name="p">$v.xs[1].text|<text extend="$v.xs[1].latex"/>|$v.xs[$n].latex|$v.head.xs|$v.xs|$v.head $v.displacement</p>
expect: { showsOf: [{ name: p, shows: "3|3|3|4, 5|3, 4|(4, 5) (3, 4)" }], diagnostics: [{ level: info, marks: '$v.xs[$n].latex' }] }
steps:
    - { do: typeMath, name: w, value: "7", expect: { showsOf: [{ name: p, shows: "7|7|7|8, 5|7, 4|(8, 5) (7, 4)" }] } }
    - { do: typeMath, name: w2, value: "9", expect: { showsOf: [{ name: p, shows: "7|7|7|8, 10|7, 9|(8, 10) (7, 9)" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "7|7|9|8, 10|7, 9|(8, 10) (7, 9)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$v.xs[$n].latex"'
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

```yaml case
name: an index into a line's points, then a name, a coordinate by index, or a property of that, follow the line as it is dragged
doenetML: |
    <graph><line name="l" through="(4,3) (5,6)"/><line name="k" through="(1/2,3) (5,6)"/></graph>
    <p name="p">$l.points[1].coords|$l.points[1].x|$l.points[1].y|$l.points[1].xs[1]|$l.points[1].xs[2]|$l.points[1][1]|$l.points[1][2]</p>
    <p name="q">$l.points[2].coords|$l.points[2].x|$l.points[2].y|$l.points[2].xs[1]|$l.points[2].xs[2]|$l.points[2][1]|$l.points[2][2]</p>
    <p name="r">$k.points[1].coords.latex|$k.points[1].x.latex|$k.points[1].y.latex|$k.points[1].xs[1].latex|$k.points[1].xs[2].latex</p>
expect: { showsOf: [{ name: p, shows: "(4, 3)|4|3|4|3|4|3" }, { name: q, shows: "(5, 6)|5|6|5|6|5|6" }, { name: r, shows: "\\left( \\frac{1}{2}, 3 \\right)|\\frac{1}{2}|3|\\frac{1}{2}|3" }] }
steps:
    - { do: drag, name: l, to: [[7, 1], [8, 4]], expect: { showsOf: [{ name: p, shows: "(7, 1)|7|1|7|1|7|1" }, { name: q, shows: "(8, 4)|8|4|8|4|8|4" }] } }
    - { do: drag, name: k, to: [[2, 8], [6.5, 11]], expect: { showsOf: [{ name: r, shows: "\\left( 2, 8 \\right)|2|8|2|8" }] } }
```

```yaml case
name: a tag made from a line's point, a coordinate of it by name or by index, or the LaTeX of one, follows the line as it is dragged
doenetML: |
    <graph><point name="A">(2/3,3/4)</point><point name="B">(5/8,6/10)</point><line name="l" through="$A $B" displayDigits="2"/></graph>
    <p name="a"><math extend="$l.points[1].coords"/>|<number extend="$l.points[1].x"/>|<number extend="$l.points[1].y"/>|<number extend="$l.points[1].xs[1]"/>|<number extend="$l.points[1].xs[2]"/>|<number extend="$l.points[1][1]"/>|<number extend="$l.points[1][2]"/></p>
    <p name="b"><math extend="$l.points[2].coords"/>|<number extend="$l.points[2].x"/>|<number extend="$l.points[2].y"/>|<number extend="$l.points[2].xs[1]"/>|<number extend="$l.points[2].xs[2]"/>|<number extend="$l.points[2][1]"/>|<number extend="$l.points[2][2]"/></p>
    <p name="c"><text extend="$l.points[1].coords.latex"/>|<text extend="$l.points[1].x.latex"/>|<text extend="$l.points[1].y.latex"/>|<text extend="$l.points[1].xs[1].latex"/>|<text extend="$l.points[1].xs[2].latex"/></p>
expect: { showsOf: [{ name: a, shows: '( \frac{2}{3}, \frac{3}{4} )|0.67|0.75|0.67|0.75|0.67|0.75' }, { name: b, shows: '( \frac{5}{8}, \frac{3}{5} )|0.63|0.6|0.63|0.6|0.63|0.6' }, { name: c, shows: '\left( \frac{2}{3}, \frac{3}{4} \right)|\frac{2}{3}|\frac{3}{4}|\frac{2}{3}|\frac{3}{4}' }] }
steps:
    - { do: drag, name: A, to: [7, 8], expect: { showsOf: [{ name: a, shows: "(7, 8)|7|8|7|8|7|8" }, { name: c, shows: '\left( 7, 8 \right)|7|8|7|8' }] } }
    - { do: drag, name: B, to: [9, 0], expect: { showsOf: [{ name: a, shows: "(7, 8)|7|8|7|8|7|8" }, { name: b, shows: "(9, 0)|9|0|9|0|9|0" }] } }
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

**Status.** Known violations: #3446 (an entry name is read with no warning), #5343 (the cells core:
the error for one in another case suggests no name). Open: whether entry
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
          diagnostics:
              - { level: warning, marks: $t.vertex1 }
              - { level: warning, marks: $t.vertexX1_2 }
expectedFailures:
    js:
        ref: "#3446"
        reason: "read with no warning"
        fails:
            - 'no warning at "$t.vertex1"'
            - 'no warning at "$t.vertexX1_2"'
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
          diagnostics:
              - { level: warning, marks: $l.endpoint1 }
              - { level: warning, marks: $l.endpoint2 }
    - do: drag
      name: A
      to: [0, 6]
      expect:
          renders:
              l: { endpoints: [[0, 6], [3, -4]] }
          diagnostics:
              - { level: warning, marks: $l.endpoint1 }
              - { level: warning, marks: $l.endpoint2 }
expectedFailures:
    js:
        ref: "#3446"
        reason: "read with no warning"
        fails:
            - 'no warning at "$l.endpoint1"'
            - 'no warning at "$l.endpoint2"'
```

```yaml case
name: a line's entry names are still read, with a warning, and a copy of one holds the point as it was written
principle: [COPIES-1.5, COPIES-1.1]
doenetML: |
    <graph><line name="l" through="(1,2) (3,4)"/><point name="A" copy="$l.point1"/><point name="B" copy="$l.point2"/></graph>
expect: { renders: { A: { coords: [1, 2] }, B: { coords: [3, 4] } }, diagnostics: [{ level: warning, marks: $l.point1 }, { level: warning, marks: $l.point2 }] }
steps:
    - { do: drag, name: l, to: [[-8, -5], [-6, -3]], expect: { renders: { l: { points: [[-8, -5], [-6, -3]] }, A: { coords: [1, 2] }, B: { coords: [3, 4] } }, diagnostics: [{ level: warning, marks: $l.point1 }, { level: warning, marks: $l.point2 }] } }
    - { do: drag, name: A, to: [6, -3], expect: { renders: { l: { points: [[-8, -5], [-6, -3]] }, A: { coords: [6, -3] }, B: { coords: [3, 4] } }, diagnostics: [{ level: warning, marks: $l.point1 }, { level: warning, marks: $l.point2 }] } }
    - { do: drag, name: B, to: [-9, -8], expect: { renders: { l: { points: [[-8, -5], [-6, -3]] }, A: { coords: [6, -3] }, B: { coords: [-9, -8] } }, diagnostics: [{ level: warning, marks: $l.point1 }, { level: warning, marks: $l.point2 }] } }
expectedFailures:
    js:
        ref: "#3446"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$l.point1"'
            - 'after the load: no warning at "$l.point2"'
            - 'after step 1 (drag): no warning at "$l.point1"'
            - 'after step 1 (drag): no warning at "$l.point2"'
            - 'after step 2 (drag): no warning at "$l.point1"'
            - 'after step 2 (drag): no warning at "$l.point2"'
            - 'after step 3 (drag): no warning at "$l.point1"'
            - 'after step 3 (drag): no warning at "$l.point2"'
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
```

```yaml case
name: an entry's own name in another case is an error that suggests the property with an index
doenetML: |
    <graph><point name="P">(1,2)</point><polygon name="poly" vertices="(1,2) (3,4) (5,6)"/></graph><p name="p">$P.X1, $poly.Vertex2, $poly.VertexX2_1, $poly.VERTEX100000</p><p name="q">$P.xs[1], $poly.vertices[2], $poly.vertices[2][1]</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧, ⟦⟧, ⟦⟧, ⟦⟧" }, { name: q, shows: "1, (3, 4), 3" }]
    diagnostics:
        - { level: error, marks: $P.X1, quotes: ["`$P.xs[1]`"] }
        - { level: error, marks: $poly.Vertex2, quotes: ["`$poly.vertices[2]`"] }
        - { level: error, marks: $poly.VertexX2_1, quotes: ["`$poly.vertices[2][1]`"] }
        - { level: error, marks: $poly.VERTEX100000, quotes: ["`$poly.vertices[100000]`"] }
expectedFailures:
    cells:
        ref: "#5343"
        reason: "the errors suggest no name"
        fails:
            - 'after the load: no error at "$P.X1"'
            - 'after the load: no error at "$poly.Vertex2"'
            - 'after the load: no error at "$poly.VertexX2_1"'
            - 'after the load: no error at "$poly.VERTEX100000"'
            - 'after the load: unexpected error doenet-e0106 at "$P.X1"'
            - 'after the load: unexpected error doenet-e0106 at "$poly.Vertex2"'
            - 'after the load: unexpected error doenet-e0106 at "$poly.VertexX2_1"'
            - 'after the load: unexpected error doenet-e0106 at "$poly.VERTEX100000"'
```

```yaml case
name: an index from an input into a circle's through points, a line's points or a polyline's vertices follows it, a blank where it names nothing
doenetML: |
    <graph><circle name="c" through="(2,-3) (3,4) (-3,4)"/><line name="l" through="(5,6) (7,8)"/><polyline name="p" vertices="(1,2) (3,4) (5,6)"/></graph>
    <mathInput name="n"/>
    <p name="q">$c.throughPoints[$n] | $l.points[$n] | $p.vertices[$n]</p>
    <p name="r">$c.throughPoints[2][$n] | $l.points[2][$n] | $p.vertices[2][$n]</p>
expect:
    showsOf: [{ name: q, shows: "＿ | ＿ | ＿" }, { name: r, shows: "＿ | ＿ | ＿" }]
    diagnostics:
        - { level: info, marks: "$c.throughPoints[$n]" }
        - { level: info, marks: "$l.points[$n]" }
        - { level: info, marks: "$p.vertices[$n]" }
        - { level: info, marks: "$c.throughPoints[2][$n]" }
        - { level: info, marks: "$l.points[2][$n]" }
        - { level: info, marks: "$p.vertices[2][$n]" }
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: q, shows: "(2, -3) | (5, 6) | (1, 2)" }, { name: r, shows: "3 | 7 | 3" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: q, shows: "(3, 4) | (7, 8) | (3, 4)" }, { name: r, shows: "4 | 8 | 4" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: q, shows: "(-3, 4) | ＿ | (5, 6)" }, { name: r, shows: "＿ | ＿ | ＿" }] } }
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: q, shows: "＿ | ＿ | ＿" }, { name: r, shows: "＿ | ＿ | ＿" }] } }
```

```yaml case
name: a value typed for a point's entry name changes that coordinate, through an extend too, and one past the point's dimension is an error
doenetML: |
    <point name="P">(1,2)</point><point name="Q" extend="$P"/><mathInput name="a" bindValueTo="$Q.x1"/><mathInput name="b" bindValueTo="$P.x2"/><p name="p">$P [$P.x3]</p>
expect:
    showsOf: [{ name: p, shows: "(1, 2) [⟦⟧]" }]
    diagnostics: [{ level: warning, marks: $Q.x1 }, { level: warning, marks: $P.x2 }, { level: error, marks: $P.x3 }]
steps:
    - { do: typeMath, name: a, value: "5", expect: { showsOf: [{ name: p, shows: "(5, 2) [⟦⟧]" }] } }
    - { do: typeMath, name: b, value: "7", expect: { showsOf: [{ name: p, shows: "(5, 7) [⟦⟧]" }] } }
expectedFailures:
    js:
        ref: "#3446, #2674"
        reason: "an entry name is read with no warning, and one that names nothing with no error"
        fails:
            - "p shows"
            - 'no warning at "$Q.x1"'
            - 'no warning at "$P.x2"'
            - 'no error at "$P.x3"'
    cells:
        ref: "#2674"
        reason: "an entry name that names nothing is no error, only the warning that it is an old name"
        fails:
            - "p shows"
            - 'no error at "$P.x3"'
            - 'unexpected warning cells-entry-name at "$P.x3"'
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

**Rule.** A section, and every component numbered as sections are (a `<problem>`, an `<example>`, an
item of a list of problems), has two numbers. `sectionNumber` is the number shown, a text: a section
inside a section includes its parent's number, so the third section in section 2 has `sectionNumber`
`2.3`. `ownNumber` is its own place among what it is numbered with, as a number: `3` for that
section. A component that shows no number, such as a `<proof>`, has neither: both are blank. A
`<proof>` in a list of problems shows one, and has both (section.as-list). To compare or compute
with a section's place, use `ownNumber`: as texts, `2.10` doesn't come after `2.9`.

**Examples.**
| Written | Result |
|---|---|
| `<section name="a"/><section name="b"><section name="b1"/><section name="b2"/></section><p>$b2.sectionNumber $b2.ownNumber $b.ownNumber</p>` | shows `2.2 2 2` |
| `<section name="b"><proof name="pr">x</proof></section><p>[$pr.ownNumber] [$pr.sectionNumber]</p>` | shows `[＿] [＿]`: the proof starts closed |
| `<section name="s1"/><section name="s2"/><section name="s3"><section name="t1"/><section name="t2"/></section><p><boolean>$t2.ownNumber > 1</boolean> <boolean>$t2.ownNumber < $s3.ownNumber</boolean></p>` | shows `true true` |
| `<section name="s"/><section name="t"/><p><number>$t.ownNumber + 1</number></p>` | shows `3` |
| `<section name="s"/><section name="t"/><p><boolean>$t.sectionNumber > 1</boolean></p>` | shows `false` and an error box; an error at `$t.sectionNumber` that suggests `$t.ownNumber` |

**Exceptions.**
- What a section is numbered among: PROPERTIES-2.2.
- Ordering a text against a number can never hold, an error: VALUES-1.4.

**Why.** The number shown joins the numbers of the sections around it, so it can't be a number:
section 2.10 follows 2.9, but the number 2.10 is less than 2.9.

**Related.** PROPERTIES-2.2, PROPERTIES-1.1, VALUES-1.2, VALUES-1.4.

**Status.** Known violations: #3311 (both cores: ordering `sectionNumber` against a
number is a warning, with no error box), #3210 (the JavaScript core: the warning marks the whole
`<boolean>`), #5683 (both cores: a
`<proof>` in a list of problems has no number).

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
name: ordering sectionNumber against a number can never hold, an error
doenetML: <section name="s"/><section name="t"/><p><boolean>$t.sectionNumber > 1</boolean></p>
expect:
    shows: "false ⟦⟧"
    diagnostics:
        - { level: error, marks: $t.sectionNumber }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole <boolean>"
        fails:
            - 'after the load: shows'
            - 'no error at "$t.sectionNumber"'
            - 'unexpected warning doenet-w0204 at "<boolean>$t.sectionNumber > 1</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$t.sectionNumber"'
            - 'unexpected warning doenet-w0204 at "$t.sectionNumber"'
```

```yaml case
name: a problem that is an item of a list has both numbers, and ownNumber follows as a section is added before it
doenetML: |
    <section asList><problem name="q1"/><problem name="q2"/></section>
    <booleanInput name="b"/><conditionalContent condition="$b"><section/></conditionalContent><section name="s"/>
    <p name="p">$q2.ownNumber $q2.sectionNumber|$s.ownNumber <number>$s.ownNumber+1</number></p>
expect: { showsOf: [{ name: p, shows: "2 2|2 3" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "2 2|3 4" }] } }
expectedFailures:
    cells:
        ref: "#4092"
        reason: "asList on a section is warned about as the deprecated attribute"
        fails:
            - 'unexpected warning doenet-w0108 at "asList"'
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
expect: { showsOf: [{ name: p, shows: "3 4 5 6" }], diagnostics: [{ level: info, marks: '<section extend="$r[2].x" name="c"/>' }, { level: info, marks: '$r[2].x.sectionNumber' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "5 6 7 8" }] } }
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "5 8 9 10" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<section extend=\"$r[2].x\" name=\"c\"/>"'
            - 'no info at "$r[2].x.sectionNumber"'
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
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

```yaml case
name: sections and titled blocks that repeats make are numbered on their two counters with the ones written around them, and renumber as a count changes
doenetML: |
    <mathInput name="n" prefill="2"/>
    <section name="s1"/><repeatForSequence length="$n"><aside startOpen><title>A</title></aside></repeatForSequence>
    <section name="s2"/><repeatForSequence name="r" length="$n"><section name="x"/></repeatForSequence><aside name="a"/><section name="s3"/>
    <p name="p">$s1.sectionNumber $s2.sectionNumber $s3.sectionNumber $a.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1 2 5 3" }], diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "1 2 7 5" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "1 2 3 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: sections in a statement, an introduction or a conclusion are counted with those beside them, and one in a div without its parent's number keeps its place
doenetML: |
    <problem><statement><subsection name="a"/></statement><subsection name="b"/></problem>
    <section><introduction><subsection name="c"/></introduction><subsection name="d"/><conclusion><subsection name="e"/></conclusion></section>
    <section><subsection name="f"/><div><subsection name="g" includeParentNumber="false"/></div><subsection name="h"/></section>
    <p name="p">$a.sectionNumber $b.sectionNumber|$c.sectionNumber $d.sectionNumber $e.sectionNumber|$f.sectionNumber $g.sectionNumber $h.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1.1 1.2|1.1 1.2 1.3|2.1 2 2.3" }] }
```

```yaml case
name: sections in a paragraph are numbered from 1, and the count around it goes on
principle: section.placement
doenetML: |
    <section name="a"/><p><section name="b"/><section name="c"/></p><section name="d"/><p name="p">$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber</p>
expect:
    showsOf: [{ name: p, shows: "1 1 2 2" }]
    diagnostics:
        - { level: warning, marks: <section name="b"/> }
        - { level: warning, marks: <section name="c"/> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "one warning, at the paragraph"
        fails:
            - 'after the load: no warning at "<section name=\"b\"/>"'
            - 'after the load: no warning at "<section name=\"c\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p><section name=\"b\"/><section name=\"c\"/></p>"'
    cells:
        ref: "#5232"
        reason: "one warning, at the paragraph"
        fails:
            - 'after the load: no warning at "<section name=\"b\"/>"'
            - 'after the load: no warning at "<section name=\"c\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p><section name=\"b\"/><section name=\"c\"/></p>"'
```

---

### PROPERTIES-2.3: `$x.doenetML` is the DoenetML x is written in

**Rule.** Every component written in the DoenetML has a `doenetML`, a text: its own tag as the author
wrote it, with everything in it. It is what is written, not what x is now, so a value typed into an
input, or a drag, doesn't change it, and nothing can be written to it (INTERACTION-2.2). On a tag
written with `extend` or `copy` it is that tag, not its source's. In an extend or a copy of what holds
x, x's counterpart has the same one. The indentation that the lines of the tag share is dropped, as
`<displayDoenetML>` drops it (`displayDoenetML.content`).

**Examples.**
| Written | Result |
|---|---|
| `<p name="p">Hello <math>1+1</math></p><p>$p.doenetML</p>` | shows `Hello 1+1 <p name="p">Hello <math>1+1</math></p>` |
| `<math name="m">x+x</math><math name="n" extend="$m" simplify/><p>$n.doenetML</p>` | shows `x+x 2 x <math name="n" extend="$m" simplify/>` |

**Exceptions.** DoenetML shown without being made: `displayDoenetML.content`.

**Related.** PROPERTIES-1.1, NAMES-1.4, REFERENCES-1.4, COPIES-1.1.

**Status.** Known violation: #2982 (the cells core has no `doenetML`).

**Cases.**

```yaml case
name: a component's doenetML is its tag as written, whatever it shows now, and takes no change
principle: INTERACTION-2.2
doenetML: |
    <mathInput name="mi" prefill="1"/><p name="p">Hello $mi <math>1+1</math></p><p name="e"/><p name="f" />
    <p name="d">$p.doenetML|$mi.doenetML|$e.doenetML|$f.doenetML</p><p name="s">$sec.doenetML</p><section name="sec"><title>T</title></section>
    <textInput name="ti" bindValueTo="$p.doenetML"/>
expect:
    showsOf:
        - { name: d, shows: '<p name="p">Hello $mi <math>1+1</math></p>|<mathInput name="mi" prefill="1"/>|<p name="e"/>|<p name="f" />' }
        - { name: s, shows: '<section name="sec"><title>T</title></section>' }
    diagnostics: [{ level: warning, marks: <textInput name="ti" bindValueTo="$p.doenetML"/> }]
steps:
    - { do: typeText, name: ti, value: x, expect: { showsOf: [{ name: ti, shows: '[<p name="p">Hello $mi <math>1+1</math></p>]' }, { name: d, shows: '<p name="p">Hello $mi <math>1+1</math></p>|<mathInput name="mi" prefill="1"/>|<p name="e"/>|<p name="f" />' }] } }
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: p, shows: Hello 2 1+1 }, { name: d, shows: '<p name="p">Hello $mi <math>1+1</math></p>|<mathInput name="mi" prefill="1"/>|<p name="e"/>|<p name="f" />' }] } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the input"
        fails:
            - 'no warning at "<textInput name=\"ti\" bindValueTo=\"$p.doenetML\"/>"'
    cells:
        ref: "#2982"
        reason: "no component has a doenetML"
        fails:
            - 'no warning at "<textInput name=\"ti\" bindValueTo=\"$p.doenetML\"/>"'
            - 'after the load: d shows'
            - 'after the load: s shows'
            - 'unexpected error doenet-e0106 at "$p.doenetML"'
            - 'unexpected error doenet-e0106 at "$mi.doenetML"'
            - 'unexpected error doenet-e0106 at "$e.doenetML"'
            - 'unexpected error doenet-e0106 at "$f.doenetML"'
            - 'unexpected error doenet-e0106 at "$sec.doenetML"'
            - 'after step 1 (typeText): ti shows'
            - 'after step 1 (typeText): d shows'
            - 'after step 2 (typeMath): d shows'
```

```yaml case
name: the indentation the lines of a tag share is dropped from its doenetML
doenetML: |
    <section>
        <p name="p">
          Did you know
          <math>1 + 1</math>
        </p>
        <p name="q"
        />
    </section>
expect: { references: [{ ref: $p.doenetML, value: "<p name=\"p\">\n  Did you know\n  <math>1 + 1</math>\n</p>" }, { ref: $q.doenetML, value: "<p name=\"q\"\n/>" }] }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "no component has a doenetML"
        fails:
            - 'after the load: $p.doenetML is'
            - 'after the load: $q.doenetML is'
```

```yaml case
name: the doenetML of an extend or a copy is its own tag, and that of its counterpart in an extend or a copy of what holds it is the same
principle: [NAMES-1.4, COPIES-1.1]
doenetML: |
    <section name="s"><title>S</title><p name="p"><text>Hello</text></p><p name="q" extend="$p"><text>world</text></p><math name="m">x+x</math><math name="n" copy="$m" simplify/></section>
    <section name="t" extend="$s"/><section name="u" copy="$s"/><group name="g"><p name="r">r</p></group><group name="h" extend="$g"><p name="v">v</p></group>
    <p name="a">$s.p.doenetML|$s.q.doenetML|$s.n.doenetML</p><p name="b">$t.p.doenetML|$t.q.doenetML|$t.n.doenetML</p><p name="c">$u.p.doenetML|$u.q.doenetML|$u.n.doenetML</p>
    <p name="d">$h.r.doenetML|$h.v.doenetML</p>
expect:
    showsOf:
        - { name: a, shows: '<p name="p"><text>Hello</text></p>|<p name="q" extend="$p"><text>world</text></p>|<math name="n" copy="$m" simplify/>' }
        - { name: b, shows: '<p name="p"><text>Hello</text></p>|<p name="q" extend="$p"><text>world</text></p>|<math name="n" copy="$m" simplify/>' }
        - { name: c, shows: '<p name="p"><text>Hello</text></p>|<p name="q" extend="$p"><text>world</text></p>|<math name="n" copy="$m" simplify/>' }
        - { name: d, shows: '<p name="r">r</p>|<p name="v">v</p>' }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "no component has a doenetML"
        fails:
            - 'after the load: a shows'
            - 'after the load: b shows'
            - 'after the load: c shows'
            - 'after the load: d shows'
            - 'unexpected error doenet-e0106 at "$s.p.doenetML"'
            - 'unexpected error doenet-e0106 at "$s.q.doenetML"'
            - 'unexpected error doenet-e0106 at "$s.n.doenetML"'
            - 'unexpected error doenet-e0106 at "$t.p.doenetML"'
            - 'unexpected error doenet-e0106 at "$t.q.doenetML"'
            - 'unexpected error doenet-e0106 at "$t.n.doenetML"'
            - 'unexpected error doenet-e0106 at "$u.p.doenetML"'
            - 'unexpected error doenet-e0106 at "$u.q.doenetML"'
            - 'unexpected error doenet-e0106 at "$u.n.doenetML"'
            - 'unexpected error doenet-e0106 at "$h.r.doenetML"'
            - 'unexpected error doenet-e0106 at "$h.v.doenetML"'
```

### PROPERTIES-2.4: what is in a `<setup>` takes no number

**Rule.** Whatever is numbered (a section, a titled block, a table, a figure, an equation or a display's row,
a footnote) is numbered as if what is in a `<setup>` weren't there, however deep it is in it: in a
`<select>`, a `<repeat>` or a section. So the first table shown is Table 1, whatever tables a `<setup>` holds.
What is made from it elsewhere, by a reference, an `extend` or a `copy`, is numbered where it is shown, as
any other.

**Examples.**
| Written | Result |
|---|---|
| `<setup><men name="a">x</men></setup><men name="z">y</men><p>$z.equationTag</p>` | shows `1` in the paragraph |
| `<men hide>x</men><men name="z">y</men><p>$z.equationTag</p>` | shows `2` in the paragraph: hidden, not in a `<setup>` |

**Exceptions.** None. Something hidden isn't in a `<setup>`: it keeps its number, so that the numbers don't shift as
content is hidden or shown (INHERITANCE-1.12). What the original in a `<setup>` gives for its own number
(`$t.tableEnumeration`) is left open.

**Why.** What a `<setup>` holds is never shown where it is written, so a number it took would be one the
reader finds missing: tables numbered 2, 4, 6.

**Related.** PROPERTIES-1.4, PROPERTIES-2.2, INHERITANCE-1.12.

**Status.** Known violations: #5914 (both cores: a table, a figure, a numbered equation and a footnote in a
`<setup>` are counted).

**Cases.**

```yaml case
name: a table in a setup takes no number, and a reference to it is numbered where it is shown
doenetML: |
    <setup><table name="t"><title>D</title><tabular><row><cell>1</cell></row></tabular></table></setup><div name="d">$t</div>
    <table name="z"><title>D</title><tabular><row><cell>1</cell></row></tabular></table>
    <p name="q">$z.tableEnumeration</p>
expect: { showsOf: [{ name: q, shows: "2" }] }
expectedFailures:
    js:
        ref: "#5914"
        reason: "the table in the setup is counted"
        fails: ["after the load: q"]
    cells:
        ref: "#5914"
        reason: "the table in the setup is counted"
        fails: ["after the load: q"]
```

```yaml case
name: a figure in a setup takes no number
doenetML: |
    <setup><figure><caption>a</caption></figure></setup>
    <figure name="z"><caption>b</caption></figure>
    <p name="q">$z.figureEnumeration</p>
expect: { showsOf: [{ name: q, shows: "1" }] }
expectedFailures:
    js:
        ref: "#5914"
        reason: "the figure in the setup is counted"
        fails: ["after the load: q"]
    cells:
        ref: "#5914"
        reason: "the figure in the setup is counted"
        fails: ["after the load: q"]
```

```yaml case
name: a men in a setup takes no number
doenetML: |
    <setup><men>x</men></setup><men name="z">y</men>
    <p name="q">$z.equationTag</p>
expect: { showsOf: [{ name: q, shows: "1" }] }
expectedFailures:
    js:
        ref: "#5914"
        reason: "the equation in the setup is counted"
        fails: ["after the load: q"]
    cells:
        ref: "#5914"
        reason: "the equation in the setup is counted"
        fails: ["after the load: q"]
```

```yaml case
name: the numbered rows of an mdn and of an md in a setup take no numbers
doenetML: |
    <setup><mdn><mrow>a</mrow><mrow>b</mrow></mdn><md><mrow number>c</mrow></md></setup><men name="z">y</men>
    <p name="q">$z.equationTag</p>
expect: { showsOf: [{ name: q, shows: "1" }] }
expectedFailures:
    js:
        ref: "#5914"
        reason: "the three rows in the setup are counted"
        fails: ["after the load: q"]
    cells:
        ref: "#5914"
        reason: "the three rows in the setup are counted"
        fails: ["after the load: q"]
```

```yaml case
name: a footnote in a setup takes no number
doenetML: |
    <setup><footnote>a</footnote></setup><p>b<footnote name="z">c</footnote></p>
    <p name="q">$z.footnoteTag</p>
expect: { showsOf: [{ name: q, shows: "1" }] }
expectedFailures:
    js:
        ref: "#5914"
        reason: "the footnote in the setup is counted"
        fails: ["after the load: q"]
    cells:
        ref: "#5914"
        reason: "the footnote in the setup is counted"
        fails: ["after the load: q"]
```

```yaml case
name: a section and a titled block in a setup take no numbers
doenetML: |
    <setup><section><p>a</p></section><problem><p>b</p></problem></setup><section name="s"/><problem name="r"/>
    <p name="q">$s.sectionNumber $r.sectionNumber</p>
expect: { showsOf: [{ name: q, shows: "1 1" }] }
```

```yaml case
name: a table in a select, a repeat or a section in a setup takes no number
doenetML: |
    <setup><select><option><table><title>D</title><tabular><row><cell>1</cell></row></tabular></table></option></select><repeatForSequence length="2"><table><title>D</title><tabular><row><cell>1</cell></row></tabular></table></repeatForSequence><section><table><title>D</title><tabular><row><cell>1</cell></row></tabular></table></section></setup>
    <table name="z"><title>D</title><tabular><row><cell>1</cell></row></tabular></table>
    <p name="q">$z.tableEnumeration</p>
expect: { showsOf: [{ name: q, shows: "1" }] }
expectedFailures:
    js:
        ref: "#5914"
        reason: "the four tables in the setup are counted"
        fails: ["after the load: q"]
    cells:
        ref: "#5914"
        reason: "the four tables in the setup are counted"
        fails: ["after the load: q"]
```

```yaml case
name: a table in a setup within a section takes no number
doenetML: |
    <section><setup><table><title>D</title><tabular><row><cell>1</cell></row></tabular></table></setup><table name="z"><title>D</title><tabular><row><cell>1</cell></row></tabular></table></section>
    <p name="q">$z.tableEnumeration</p>
expect: { showsOf: [{ name: q, shows: "1" }] }
expectedFailures:
    js:
        ref: "#5914"
        reason: "the table in the setup is counted"
        fails: ["after the load: q"]
    cells:
        ref: "#5914"
        reason: "the table in the setup is counted"
        fails: ["after the load: q"]
```

```yaml case
name: a hidden table, figure, equation and footnote keep their numbers
doenetML: |
    <table hide><title>D</title><tabular><row><cell>1</cell></row></tabular></table><figure hide><caption>a</caption></figure><table name="t"><title>D</title><tabular><row><cell>1</cell></row></tabular></table>
    <men hide>x</men><men name="e">y</men><p><footnote hide>a</footnote><footnote name="f">b</footnote></p>
    <p name="q">$t.tableEnumeration $e.equationTag $f.footnoteTag</p>
expect: { showsOf: [{ name: q, shows: "3 2 2" }] }
```

## Tier 3

- **What a property keeps is declared property by property** in the JavaScript core, by two
  mechanisms (`attributesToShadow`, and `addAttributeComponentsShadowingStateVariables` in about 40
  component files), so a property that keeps more than the display settings, or fewer, is an
  accident of its declaration. Making "the display settings, nothing else" the one default, with
  an exception only where a list entry needs more (`fixed`, `hide`, `styleNumber`, `draggable`,
  `renderMode`, LISTS-1.4), is #3182.
