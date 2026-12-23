# Attributes

What an attribute holds, written as plain text, as one reference or as an expression, and where a
change through it lands.

Part of the [DoenetML principles](README.md). `ATTRIBUTES-1.n` are Tier 1, author guarantees;
`ATTRIBUTES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

An attribute's value is written in one of three forms: plain text (`displayDigits="4"`), exactly
one reference (`hide="$b"`), or an expression (`hide="$a > 2"`). Each form has its own rule, and
an author can learn all three. An attribute's **name** is matched exactly (NAMES-1.1).

Every example is a case under its principle, in its **Cases.**, run on the JavaScript
core and the cells core. A result reads "shows" for what the rendered document shows, and `[…]` for
an input's value. A diagnostic is given by its level and the text it
marks; its code is today's, and a maintainer may change it (DIAGNOSTICS, Tier 3).

---

### ATTRIBUTES-1.1: plain text is read as the attribute's type

**Rule.** An attribute written as plain text is read, when the document loads, as a value of the
attribute's type:
- a number is read from the text as a math is, so `2+2` is `4`, and spaces around it don't count;
  an integer is rounded;
- a list attribute is a list of its type: `xs="1 2"` on a `<point>` is two maths;
- a keyword is read without case: `simplify="FULL"` and `hide="TRUE"` work;
- an attribute written with no value is its value for true: `simplify` is `full`, `hide` hides.

Text that isn't a value of the attribute's type (a keyword the attribute doesn't take, a word
where it reads a number) is an error at the attribute, and the tag is made as if the attribute
weren't written.

**Examples.**
| Written | Result |
|---|---|
| `<number displayDigits="2+2">1.23456</number>` | shows `1.235` |
| `<number displayDigits=" 4 ">1.23456</number>` | shows `1.235` |
| `<number displayDigits="4.6">1.23456</number>` | shows `1.2346`: the digits are rounded to 5 |
| `<math simplify>x+x</math>` | shows `2 x` |
| `<math simplify="FULL">x+x</math><p hide="TRUE">a</p><p>b</p>` | shows `2 x b` |
| `<point name="P" xs="1 2"/><p>$P.x $P.y</p>` | shows `(1, 2) 1 2` |
| `<number displayDigits="bad">1.23456</number>` | error at `displayDigits="bad"`: shows `1.23` (the default digits), then an error box |
| `<math simplify="nonsense">x+x</math>` | error at `simplify="nonsense"`: shows `x + x`, then an error box |

**Exceptions.**
- An attribute that names a type, a tag or a property (`type`, `componentType`, `sortByProp`) is a
  name, matched exactly, not a keyword: TYPES-2.5.
- A value from a reference that can change is judged as the document runs, with an info while it
  is invalid: DIAGNOSTICS-2.8.

**Related.** ATTRIBUTES-2.1, DIAGNOSTICS-2.8, NAMES-1.1, TYPES-2.5.

**Status.** Known violations: #3072 (text that isn't a valid value is read as `NaN` or the
default, silently or with a warning or info at the whole tag), #2825 (no error box after a tag with
an attribute in error).

**Cases.**

```yaml case
name: a number attribute written as text is read as math
doenetML: <number displayDigits="2+2">1.23456</number>
expect: { shows: "1.235" }
```

```yaml case
name: spaces around a number attribute are ignored
doenetML: <number displayDigits=" 4 ">1.23456</number>
expect: { shows: "1.235" }
```

```yaml case
name: an integer attribute rounds
doenetML: <number displayDigits="4.6">1.23456</number>
expect: { shows: "1.2346" }
```

```yaml case
name: a keyword attribute with no value is its value for true
doenetML: <math simplify>x+x</math>
expect: { shows: 2x }
```

```yaml case
name: a keyword is read without case
doenetML: <math simplify="FULL">x+x</math><p hide="TRUE">a</p><p>b</p>
expect: { shows: 2x b }
```

```yaml case
name: a list attribute is a list of its type
doenetML: <point name="P" xs="1 2"/><p>$P.x $P.y</p>
expect: { shows: "(1,2) 1 2" }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: text that isn't a number in a number attribute is an error, and the tag is made without it
doenetML: <number displayDigits="bad">1.23456</number>
expect:
    shows: 1.23 ⟦⟧
    diagnostics:
        - { level: error, marks: displayDigits="bad" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent; the digits read as NaN, so no rounding"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "displayDigits=\"bad\""'
    cells:
        ref: "#3163"
        reason: "silent; shows the default digits with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "displayDigits=\"bad\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a keyword the attribute doesn't take is an error, and the tag is made without it
doenetML: <math simplify="nonsense">x+x</math>
expect:
    shows: x+x ⟦⟧
    diagnostics:
        - { level: error, marks: simplify="nonsense" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "info i0048 at the whole tag, simplify read as none, no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "simplify=\"nonsense\""'
            - 'after the load: unexpected info doenet-i0048 at "<math simplify=\"nonsense\">x+x</math>"'
    cells:
        ref: "#3075"
        reason: "cells-unsupported at the whole tag, and the math is not shown"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "simplify=\"nonsense\""'
            - 'after the load: unexpected error cells-unsupported at "<math simplify=\"nonsense\">x+x</math>"'
```

```yaml case
name: a table's number written with no value is true
doenetML: <table name="t" number><tabular><row><cell>1</cell></row></tabular></table><table name="u"><tabular><row><cell>2</cell></row></tabular></table>
expect:
    references:
        - { ref: $t.tableName, value: Table 1 }
        - { ref: $u.tableName, value: Table 2 }
expectedFailures:
    cells:
        ref: "#4028"
        reason: "number with no value is refused as a number, at the whole table; a table has no tableName property (#3001)"
        fails:
            - "after the load: $t.tableName is"
            - "after the load: $u.tableName is"
            - 'after the load: unexpected error cells-bad-attribute-value at "<table name=\"t\" number>'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: text that isn't a boolean in a table's number is an error, and the table is numbered as if it weren't written
doenetML: <table name="t" number="maybe"><tabular><row><cell>1</cell></row></tabular></table><table name="u"><tabular><row><cell>2</cell></row></tabular></table>
expect:
    references:
        - { ref: $t.tableName, value: Table 1 }
        - { ref: $u.tableName, value: Table 2 }
    diagnostics:
        - { level: error, marks: number="maybe" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent; maybe is read as false, so t is unnumbered"
        fails:
            - "after the load: $t.tableName is"
            - "after the load: $u.tableName is"
            - 'after the load: no error at "number=\"maybe\""'
    cells:
        ref: "#4028"
        reason: "refused as a number, at the whole table; a table has no tableName property (#3001)"
        fails:
            - "after the load: $t.tableName is"
            - "after the load: $u.tableName is"
            - 'after the load: no error at "number=\"maybe\""'
            - 'after the load: unexpected error cells-bad-attribute-value at "<table name=\"t\" number=\"maybe\">'
```

### ATTRIBUTES-2.1: a reader's change to an attribute written as plain text is kept

**Rule.** A value a reader gives an attribute written as plain text, or not written at all,
through an input bound to it or by dragging (an `anchor`), replaces the written value, and is
restored on reload. It reaches the references that take the attribute from that component, and
not one that writes the attribute itself (ATTRIBUTES-2.4).

**Examples.**
| Written | Result |
|---|---|
| `<p name="p" hide="false">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>` | shows `a [false]`; checking `bi` shows `[true]`, and so it stays after a reload |
| `<graph name="g" xMin="-4"/><mathInput name="mi" bindValueTo="$g.xMin"/><p>$g.xMin</p>` | shows `[graph] [-4] -4`; typing `-8` into `mi` shows `[graph] [-8] -8`, and so it stays after a reload |
| `<graph name="g"/><mathInput name="mi" bindValueTo="$g.aspectRatio"/>` | shows `[graph] [1]`; typing `2` into `mi` is refused, and `mi` shows `[1]` again |

**Exceptions.**
- A component that is fixed refuses the change: INHERITANCE-1.1.
- A component's layout isn't written by a reader: a change to a graph's `size`, `width` or
  `aspectRatio` through a bound input is refused, and the input shows the value again (as decided
  on #3250; `graph.bound-input`).

**Related.** ATTRIBUTES-1.1, ATTRIBUTES-2.4, INHERITANCE-1.7, SAVING-2.1.

**Status.** Known violations: #4075 (the JavaScript core refuses a change to a graph's
`fixAxes`, `displayXAxisTickLabels` or `displayYAxisTickLabels` through a bound input), #4076 (the
cells core refuses a change to any of a graph's on/off display settings through a bound input, and
takes one to its `size` without redrawing it).

**Cases.**

```yaml case
name: a reader's change to a hide written as text is kept through a reload
doenetML: <p name="p" hide="false">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>
expect: { shows: "a [false]" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true]" }
    - do: reload
      expect: { shows: "[true]" }
```

```yaml case
name: a reader's change to a graph's xMin written as text is kept through a reload
doenetML: <graph name="g" xMin="-4"/><mathInput name="mi" bindValueTo="$g.xMin"/><p>$g.xMin</p>
expect: { shows: "[graph] [-4] -4" }
steps:
    - do: typeMath
      name: mi
      value: "-8"
      expect: { shows: "[graph] [-8] -8" }
    - do: reload
      expect: { shows: "[graph] [-8] -8" }
```

```yaml case
name: a graph's aspect ratio isn't changed through a bound input
doenetML: |
    <graph name="g"/>
    <mathInput name="mi" bindValueTo="$g.aspectRatio"/>
    <mathInput name="free" bindValueTo="$g.xMin"/>
    <p name="p">$g.aspectRatio $g.xMin</p>
expect: { shows: "[graph] [1] [-10] 1 -10" }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[graph] [1] [-10] 1 -10" }
    - do: typeMath
      name: free
      value: "-8"
      expect: { shows: "[graph] [1] [-8] 1 -8" }
    - do: reload
      expect: { shows: "[graph] [1] [-8] 1 -8" }
```

```yaml case
name: a reader's change to a hide not written, or written with no value, is kept through a reload
doenetML: |
    <p name="p">|<text name="t2">b</text>|<text name="t3" hide>c</text>|</p><booleanInput name="b2" bindValueTo="$t2.hide"/><booleanInput name="b3" bindValueTo="$t3.hide"/>
expect: { shows: "|b|| [false] [true]" }
steps:
    - { do: setBoolean, name: b2, value: true, expect: { shows: "||| [true] [true]" } }
    - { do: setBoolean, name: b3, value: false, expect: { showsOf: [{ name: p, shows: "||c|" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "||c|" }] } }
```

```yaml case
name: a dragged anchor written as numbers is kept through a reload, and a copy made from the DoenetML keeps the anchor written, and can be dragged
principle: COPIES-1.1
doenetML: <graph><text name="t" anchor="(1,2)">a</text><math name="m" anchor="(1,2)" draggable>x</math></graph><graph><text name="c" copy="$t"/></graph>
expect: { renders: { t: { anchor: [1, 2] }, m: { anchor: [1, 2] }, c: { anchor: [1, 2] } } }
steps:
    - { do: drag, name: m, to: [4, -6], expect: { renders: { m: { anchor: [4, -6] }, t: { anchor: [1, 2] } } } }
    - { do: drag, name: t, to: [3, -5], expect: { renders: { t: { anchor: [3, -5] }, c: { anchor: [1, 2] } } } }
    - { do: reload, expect: { renders: { t: { anchor: [3, -5] }, m: { anchor: [4, -6] }, c: { anchor: [1, 2] } } } }
    - { do: drag, name: c, to: [6, 7], expect: { renders: { t: { anchor: [3, -5] }, c: { anchor: [6, 7] } } } }
expectedFailures:
    cells:
        ref: "#4420"
        reason: "the copy shares its source's anchor"
        fails:
            - "after step 2 (drag): renders c: anchor"
            - "after step 3 (reload): renders c: anchor"
            - "after step 4 (drag): renders t: anchor"
```

```yaml case
name: a change to an attribute written as text reaches the extends that take it, not one that writes its own, and one change may set two attributes, all kept through a reload
principle: [ATTRIBUTES-2.4, PROPERTIES-1.2]
doenetML: |
    <p name="p"><text name="t" hide="false">a</text>|<text extend="$t"/>|<text extend="$t" hide="false"/></p><booleanInput name="b" bindValueTo="$t.hide"/>
    <graph name="g" xMin="-4" xMax="6"/><updateValue name="uv" target="$g.xScale" newValue="20" type="number"/>
expect: { showsOf: [{ name: p, shows: "a|a|a" }], renders: { g: { xMin: -4, xMax: 6 } } }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "||a" }] } }
    - { do: click, name: uv, expect: { renders: { g: { xMin: -9, xMax: 11 } } } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "||a" }], renders: { g: { xMin: -9, xMax: 11 } } } }
```

### ATTRIBUTES-1.2: an attribute that is exactly one reference reads as that reference

**Rule.** An attribute whose whole value is one reference (`hide="$b"`, `xMin="$n"`) is the value
of what it references, read as the attribute's type, and follows it as it changes.

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><p hide="$b">a</p>` | shows `[false] a`; checking `b` shows `[true]` |
| `<number name="n">-3</number><graph name="g" xMin="$n"/><p>$g.xMin</p>` | shows `-3 [graph] -3` |

**Exceptions.**
- An attribute that names a type, a tag or a property, or decides whether a value is one value or
  a list, is written as plain text: a reference there is an error, TYPES-2.5.
- A value of a type the attribute can't be made from (a text in `hide`) is a blank with a warning:
  REFERENCES-2.2.

**Related.** ATTRIBUTES-2.2, ATTRIBUTES-1.3, REFERENCES-2.2, TYPES-2.5.

**Status.** Holds.

**Cases.**

```yaml case
name: a hide that is one reference follows it
doenetML: <booleanInput name="b"/><p hide="$b">a</p>
expect: { shows: "[false] a" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true]" }
```

```yaml case
name: a number attribute that is one reference is its value
doenetML: <number name="n">-3</number><graph name="g" xMin="$n"/><p>$g.xMin</p>
expect: { shows: "-3 [graph] -3" }
```

```yaml case
name: a cell's alignment that is one reference reads it, and follows it
doenetML: |
    <textInput name="a" prefill="end"/>
    <tabular><row><cell name="c" hAlign="$a">A</cell></row></tabular>
expect:
    shows: "[end] A"
    references:
        - { ref: $c.hAlign, value: end }
steps:
    - do: typeText
      name: a
      value: center
      expect:
          shows: "[center] A"
          references:
              - { ref: $c.hAlign, value: center }
expectedFailures:
    cells:
        ref: "#4032, #4023"
        reason: "a reference in a layout attribute is cells-banned, and the cell an error box; a cell has no hAlign property"
        fails:
            - "after the load: shows"
            - "after the load: $c.hAlign is"
            - 'after the load: unexpected error cells-banned at "<cell name=\"c\" hAlign=\"$a\">A</cell>"'
            - "after step 1 (typeText): shows"
            - "after step 1 (typeText): $c.hAlign is"
            - 'after step 1 (typeText): unexpected error cells-banned at "<cell name=\"c\" hAlign=\"$a\">A</cell>"'
```

```yaml case
name: a display setting that is one reference is its value, and follows it
doenetML: <mathInput name="mi" prefill="4"/><number name="n">$mi</number><math displayDigits="$n">3.123456x</math>
expect: { shows: "[4] 4 3.123x" }
steps:
    - { do: typeMath, name: mi, value: "2", expect: { shows: "[2] 2 3.1x" } }
```

### ATTRIBUTES-2.2: a change to an attribute that is one reference goes to what it references

**Rule.** A change to an attribute written as exactly one reference, from an input bound to it or
by a drag, is a change to what the reference names, as a change through the reference itself
would be (INTERACTION-1.2).

**Examples.**
| Written | Result |
|---|---|
| `<boolean name="b">false</boolean><p hide="$b" name="p">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>` | shows `false a [false]`; checking `bi` makes `b` true: shows `true [true]`, and so after a reload |
| `<number name="n">-3</number><graph name="g" xMin="$n"/><mathInput name="mi" bindValueTo="$g.xMin"/>` | shows `-3 [graph] [-3]`; typing `-7` into `mi` shows `-7 [graph] [-7]` |

**Exceptions.** What the reference names refuses the change when it can't take one (a fixed
component, a value computed from others): INHERITANCE-1.1, INTERACTION-2.2.

**Related.** ATTRIBUTES-1.2, ATTRIBUTES-2.3, INTERACTION-1.2.

**Status.** Holds.

**Cases.**

```yaml case
name: a change to a hide that is one reference changes what it references
doenetML: <boolean name="b">false</boolean><p hide="$b" name="p">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>
expect: { shows: "false a [false]" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "true [true]" }
    - do: reload
      expect: { shows: "true [true]" }
```

```yaml case
name: a change to an xMin that is one reference changes what it references
doenetML: <number name="n">-3</number><graph name="g" xMin="$n"/><mathInput name="mi" bindValueTo="$g.xMin"/>
expect: { shows: "-3 [graph] [-3]" }
steps:
    - do: typeMath
      name: mi
      value: "-7"
      expect: { shows: "-7 [graph] [-7]" }
```

### ATTRIBUTES-1.3: an attribute written as an expression is recomputed from its references

**Rule.** An attribute written as an expression of references and text (`hide="$a > 2"`,
`condition="$x = 3"`, a point's `($a, 2$a)`) is computed as the same expression written as a value
of the attribute's type would be, and is recomputed whenever a reference changes.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="a" prefill="1"/><p hide="$a > 2">a</p>` | shows `[1] a`; typing `3` into `a` shows `[3]` |
| `<mathInput name="x" prefill="1"/><conditionalContent><case condition="$x = 3">three</case><else>other</else></conditionalContent>` | shows `[1] other`; typing `3` into `x` shows `[3] three` |
| `<mathInput name="a" prefill="1"/><point>($a, 2$a)</point>` | shows `[1] (1, 2)`; typing `3` into `a` shows `[3] (3, 6)` |

**Exceptions.** An attribute that must be plain text: TYPES-2.5.

**Related.** ATTRIBUTES-1.2, ATTRIBUTES-2.3, VALUES-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a hide written as a comparison is recomputed
doenetML: <mathInput name="a" prefill="1"/><p hide="$a > 2">a</p>
expect: { shows: "[1] a" }
steps:
    - do: typeMath
      name: a
      value: "3"
      expect: { shows: "[3]" }
```

```yaml case
name: a case's condition written as an equation is recomputed
doenetML: <mathInput name="x" prefill="1"/><conditionalContent><case condition="$x = 3">three</case><else>other</else></conditionalContent>
expect: { shows: "[1] other" }
steps:
    - do: typeMath
      name: x
      value: "3"
      expect: { shows: "[3] three" }
```

```yaml case
name: a point's coordinates written as expressions are recomputed
doenetML: <mathInput name="a" prefill="1"/><point>($a, 2$a)</point>
expect: { shows: "[1] (1,2)" }
steps:
    - do: typeMath
      name: a
      value: "3"
      expect: { shows: "[3] (3,6)" }
```

### ATTRIBUTES-2.3: a change to an attribute written as an expression goes back through it as for a value of its type

**Rule.** A change to an attribute written as an expression is taken by the rule for a value of
the attribute's type written the same way:
- **A math or a number** takes a change as a `<math>` does (INTERACTION-1.3): when the expression
  is linear in exactly one changeable reference, the change lands on that reference. Dragging a
  point whose coordinates are an expression changes its references, and a coordinate that is
  constant text takes the new value as its text: in `($i, 0)`, the `0` becomes the new y.
- **A boolean** takes a change as a `<boolean>` does (INTERACTION-2.2): `hide="not $b"` and
  `hide="$b or false"` run backward and change `b`; `hide="$a or $b"` and a comparison take none,
  and the change is refused.

An input bound to an attribute that, as written, can never take a change is a warning at load, at
the input. Its message says why the value can't change, quoting the reference and the attribute
as written, and offers both fixes: bind to something that can change, to change it, or make the
input `disabled` or `fixed`, to only show it. An input that is `disabled` or `fixed`, written on
it or inherited, is no warning: it only shows the value.

**Examples.**
| Written | Result |
|---|---|
| `<math name="a">3</math><graph name="g" xMin="$a+1"/><mathInput name="mi" bindValueTo="$g.xMin"/>` | shows `3 [graph] [4]`; typing `-10` into `mi` makes `a` `-11`: shows `-11 [graph] [-10]` |
| `<math name="a">3</math><graph><circle name="c" radius="2$a"/></graph><mathInput name="mi" bindValueTo="$c.radius"/>` | shows `3 [graph] [6]`; typing `10` into `mi` shows `5 [graph] [10]` |
| `<math name="a">3</math><graph><point name="P" x="2$a+1"/></graph><mathInput name="mi" bindValueTo="$P.x"/>` | shows `3 [graph] [7]`; typing `11` into `mi` shows `5 [graph] [11]` |
| `<boolean name="b">false</boolean><p name="p" hide="not $b">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>` | shows `false [true]`; no warning; unchecking `bi` makes `b` true: shows `true a [false]` |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>` | warning at `<booleanInput name="bi" bindValueTo="$p.hide"/>`, quoting `$p.hide` and `$a or $b`; shows `false false a [false]`; checking `bi` changes nothing: shows `false false a [false]` |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide" disabled/>` | shows `false false a [false]`; no warning |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><p disabled><booleanInput name="bi" bindValueTo="$p.hide"/></p>` | shows `false false a [false]`; no warning: `bi` inherits `disabled` |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide" fixed/>` | shows `false false a [false]`; no warning |

**Exceptions.**
- An expression that doesn't run backward (two changeable references, a power): INTERACTION-2.2.
- A property that takes no change whatever its attribute is written as: Tier 3, below.

**Why.** An author who binds an input means it to change something, so a binding that never
can is likely a mistake; an input meant only to show a value says so with `disabled` or `fixed`.

**Related.** ATTRIBUTES-1.3, ATTRIBUTES-2.2, INTERACTION-1.3, INTERACTION-2.2, DIAGNOSTICS-2.3.

**Status.** Known violations: #3178 (the warning at a binding that can never write isn't given),
#3208 (a boolean that reduces to `$b` or `not $b` doesn't run backward), #4507 (the cells core refuses
a `bindValueTo` written as an expression).

**Cases.**

```yaml case
name: a change to an xMin written as a sum lands on its reference
doenetML: <math name="a">3</math><graph name="g" xMin="$a+1"/><mathInput name="mi" bindValueTo="$g.xMin"/>
expect: { shows: "3 [graph] [4]" }
steps:
    - do: typeMath
      name: mi
      value: "-10"
      expect: { shows: "-11 [graph] [-10]" }
```

```yaml case
name: a change to a radius written as a product lands on its reference
doenetML: <math name="a">3</math><graph><circle name="c" radius="2$a"/></graph><mathInput name="mi" bindValueTo="$c.radius"/>
expect: { shows: "3 [graph] [6]" }
steps:
    - do: typeMath
      name: mi
      value: "10"
      expect: { shows: "5 [graph] [10]" }
```

```yaml case
name: a change to a coordinate written as an expression lands on its reference
doenetML: <math name="a">3</math><graph><point name="P" x="2$a+1"/></graph><mathInput name="mi" bindValueTo="$P.x"/>
expect: { shows: "3 [graph] [7]" }
steps:
    - do: typeMath
      name: mi
      value: "11"
      expect: { shows: "5 [graph] [11]" }
```

```yaml case
name: a bindValueTo written as a sum of maths passes an entry to its one changeable value, past a fixed math, a fixed input or a math reading only a fixed one, and a product with none takes no entry
principle: [INTERACTION-1.3, INHERITANCE-1.1]
doenetML: |
    <p name="o"><mathInput name="a0" prefill="2"/> <math name="a" fixed>$a0</math></p>
    <p name="p1"><mathInput name="b" prefill="3"/> <mathInput name="s" bindValueTo="$a+$b"/></p>
    <p name="p2"><mathInput name="r" fixed prefill="1"/> <math name="w">2</math> <mathInput name="t" bindValueTo="$r+$w"/></p>
    <p name="p3"><math name="h">$a</math> <math name="v">2</math> <mathInput name="u" bindValueTo="$h+$v"/></p>
    <p name="p4"><mathInput name="p" bindValueTo="y$a"/></p>
expect:
    showsOf: [{ name: o, shows: "[2] 2" }, { name: p1, shows: "[3] [2+3]" }, { name: p2, shows: "[1] 2 [1+2]" }, { name: p3, shows: "2 2 [2+2]" }, { name: p4, shows: "[y 2]" }]
    diagnostics: &d [{ level: warning, marks: '<mathInput name="p" bindValueTo="y$a"/>' }]
steps:
    - { do: typeMath, name: s, value: "10", expect: { showsOf: [{ name: p1, shows: "[8] [2+8]" }, { name: o, shows: "[2] 2" }], diagnostics: *d } }
    - { do: typeMath, name: t, value: "10", expect: { showsOf: [{ name: p2, shows: "[1] 9 [1+9]" }], diagnostics: *d } }
    - { do: typeMath, name: u, value: "10", expect: { showsOf: [{ name: p3, shows: "2 8 [2+8]" }, { name: o, shows: "[2] 2" }], diagnostics: *d } }
    - { do: typeMath, name: p, value: "10", expect: { showsOf: [{ name: p4, shows: "[y 2]" }, { name: o, shows: "[2] 2" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"p\" bindValueTo=\"y$a\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"p\" bindValueTo=\"y$a\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"p\" bindValueTo=\"y$a\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"p\" bindValueTo=\"y$a\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"p\" bindValueTo=\"y$a\"/>"'
    cells:
        ref: "#4507, #3178"
        reason: "a bindValueTo written as an expression is refused: an error with a box, and there is no input to type in"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - "after the load: p3 shows"
            - "after the load: p4 shows"
            - 'after the load: no warning at "<mathInput name=\"p\" bindValueTo=\"y$a\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput name=\"s\"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput name=\"t\"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput name=\"u\"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput name=\"p\"'
            - "after step 1 (typeMath): Error"
```

```yaml case
principle: INTERACTION-2.2
name: a hide written as not a reference runs backward
doenetML: <boolean name="b">false</boolean><p name="p" hide="not $b">a</p><booleanInput name="bi" bindValueTo="$p.hide"/>
expect: { shows: "false [true]" }
steps:
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "true a [false]" }
expectedFailures:
    js:
        ref: "#3208"
        reason: "not in an attribute doesn't run backward: the input snaps back"
        fails:
            - "after step 1 (setBoolean): shows"
    cells:
        ref: "#3208"
        reason: "not in an attribute doesn't run backward: an info at the input, and it snaps back"
        fails:
            - 'after the load: unexpected info cells-request-meets-no-inverse at "<booleanInput name=\"bi\"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected info cells-request-meets-no-inverse at "<booleanInput name=\"bi\"'
```

```yaml case
name: a hide written as a boolean expression of two references takes no change, and its binding is a warning
doenetML: <boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide"/><booleanInput name="free"/>
expect:
    shows: "false false a [false] [false]"
    diagnostics:
        - level: warning
          marks: <booleanInput name="bi" bindValueTo="$p.hide"/>
          quotes: [$p.hide, $a or $b]
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          shows: "false false a [false] [false]"
          diagnostics:
              - level: warning
                marks: <booleanInput name="bi" bindValueTo="$p.hide"/>
                quotes: [$p.hide, $a or $b]
    - do: setBoolean
      name: free
      value: true
      expect:
          showsOf:
              - { name: free, shows: "[true]" }
          diagnostics:
              - { level: warning, marks: '<booleanInput name="bi" bindValueTo="$p.hide"/>', quotes: ["$p.hide", "$a or $b"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<booleanInput name=\"bi\" bindValueTo=\"$p.hide\"/>"'
            - 'after step 1 (setBoolean): no warning at "<booleanInput name=\"bi\" bindValueTo=\"$p.hide\"/>"'
            - 'after step 2 (setBoolean): no warning at "<booleanInput name=\"bi\" bindValueTo=\"$p.hide\"/>"'
    cells:
        ref: "#3178"
        reason: "an info at the bound input, not a warning"
        fails:
            - 'after the load: no warning at "<booleanInput name=\"bi\" bindValueTo=\"$p.hide\"/>"'
            - 'after the load: unexpected info cells-request-meets-no-inverse at "<booleanInput name=\"bi\" bindValueTo=\"$p.hide\"/>"'
            - 'after step 1 (setBoolean): no warning at "<booleanInput name=\"bi\" bindValueTo=\"$p.hide\"/>"'
            - 'after step 1 (setBoolean): unexpected info cells-request-meets-no-inverse at "<booleanInput name=\"bi\" bindValueTo=\"$p.hide\"/>"'
            - 'after step 2 (setBoolean): no warning at "<booleanInput name=\"bi\" bindValueTo=\"$p.hide\"/>"'
            - 'after step 2 (setBoolean): unexpected info cells-request-meets-no-inverse at "<booleanInput name=\"bi\" bindValueTo=\"$p.hide\"/>"'
```

```yaml case
name: a disabled input bound to a hide written as a boolean expression is no warning
doenetML: <boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide" disabled/>
expect:
    shows: false false a [false]
    diagnostics: []
expectedFailures:
    cells:
        ref: "#3163"
        reason: "`disabled` on a `<booleanInput>` is unsupported, an error, and the binding is an info"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<booleanInput name=\"bi\"'
            - 'after the load: unexpected info cells-request-meets-no-inverse at "<booleanInput name=\"bi\"'
```

```yaml case
name: an input that inherits disabled, bound to a hide written as a boolean expression, is no warning
doenetML: <boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><p disabled><booleanInput name="bi" bindValueTo="$p.hide"/></p>
expect:
    shows: false false a [false]
    diagnostics: []
expectedFailures:
    cells:
        ref: "#3163"
        reason: "`disabled` on a `<p>` is unsupported, an error, and the binding is an info"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected info cells-request-meets-no-inverse at "<booleanInput name=\"bi\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<p disabled><booleanInput name=\"bi\"'
```

```yaml case
name: a fixed input bound to a hide written as a boolean expression is no warning
doenetML: <boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide" fixed/>
expect:
    shows: false false a [false]
    diagnostics: []
```

### ATTRIBUTES-2.4: a change to a reference's attribute lands on whoever supplied the value

**Rule.** A change to an attribute of a reference (an `extend`, `$x`) lands where the value came
from:
- on the source, when the reference takes the attribute from it;
- on the reference, when the reference writes the attribute itself.

`fixed` and `fixLocation` follow the same rule, with two cases of their own: a `copy` has its own
(it is a new component, not a reference), and a change through a property or a list entry
(`<math extend="$m.value"/>`) is refused, since the property's `fixed` is its source's. So a
`<sequence>`'s entries, fixed by default (INHERITANCE-2.3), can't be unfixed through a reference.

**Examples.**
| Written | Result |
|---|---|
| `<text name="t">a</text> <text extend="$t" name="r"/><booleanInput name="bi" bindValueTo="$r.hide"/>` | shows `a a [false]`; checking `bi` hides both: shows `[true]` |
| `<text name="t">a</text> <text extend="$t" name="r" hide="false"/><booleanInput name="bi" bindValueTo="$r.hide"/>` | shows `a a [false]`; checking `bi` hides only `r`: shows `a [true]` |
| `<math name="m">1</math><math extend="$m" name="r"/><booleanInput name="bi" bindValueTo="$r.fixed"/><p>$m.fixed</p>` | shows `1 1 [false] false`; checking `bi` fixes `m`: shows `1 1 [true] true` |
| `<point name="A">(1,2)</point><point extend="$A" name="B" fixLocation="false"/><booleanInput name="bi" bindValueTo="$B.fixLocation"/><p>$A.fixLocation</p>` | shows `(1, 2) (1, 2) [false] false`; checking `bi` changes only `B`: shows `(1, 2) (1, 2) [true] false`, and so after a reload |
| `<math name="m">1</math><math copy="$m" name="r"/><booleanInput name="bi" bindValueTo="$r.fixed"/><p>$m.fixed</p>` | shows `1 1 [false] false`; checking `bi` fixes only `r`: shows `1 1 [true] false` |
| `<math name="m">1</math><math extend="$m.value" name="r"/><booleanInput name="bi" bindValueTo="$r.fixed"/><p>$m.fixed</p>` | shows `1 1 [false] false`; checking `bi` is refused: shows `1 1 [false] false` |

**Exceptions.**
- What `fixed` means for a reference, and what it inherits from where it sits: INHERITANCE-1.6.
- A `copy` is not a reference: it is its source's DoenetML pasted, with attributes of its own, COPIES-1.1.

**Why.** The value is stored once, where it was supplied, so a reader's change has one place to go
and every reference that reads it agrees.

**Related.** ATTRIBUTES-2.1, ATTRIBUTES-2.2, INHERITANCE-1.6, INHERITANCE-1.7, COPIES-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a change to a reference's hide it doesn't write lands on its source
doenetML: <text name="t">a</text> <text extend="$t" name="r"/><booleanInput name="bi" bindValueTo="$r.hide"/>
expect: { shows: "a a [false]" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true]" }
```

```yaml case
name: a change to a reference's hide it writes stays on it
doenetML: <text name="t">a</text> <text extend="$t" name="r" hide="false"/><booleanInput name="bi" bindValueTo="$r.hide"/>
expect: { shows: "a a [false]" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "a [true]" }
```

```yaml case
name: a change to a reference's fixed lands on its source
doenetML: <math name="m">1</math><math extend="$m" name="r"/><booleanInput name="bi" bindValueTo="$r.fixed"/><p>$m.fixed</p>
expect: { shows: "1 1 [false] false" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "1 1 [true] true" }
```

```yaml case
name: a change to a reference's own fixLocation stays on it
doenetML: <point name="A">(1,2)</point><point extend="$A" name="B" fixLocation="false"/><booleanInput name="bi" bindValueTo="$B.fixLocation"/><p>$A.fixLocation</p>
expect: { shows: "(1,2) (1,2) [false] false" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "(1,2) (1,2) [true] false" }
    - do: reload
      expect: { shows: "(1,2) (1,2) [true] false" }
```

```yaml case
name: a copy's fixed is its own
doenetML: <math name="m">1</math><math copy="$m" name="r"/><booleanInput name="bi" bindValueTo="$r.fixed"/><p>$m.fixed</p>
expect: { shows: "1 1 [false] false" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "1 1 [true] false" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the change lands on the source"
        fails:
            - "after step 1 (setBoolean): shows"
```

```yaml case
name: a change to fixed through a property is refused
doenetML: <math name="m">1</math><math extend="$m.value" name="r"/><booleanInput name="bi" bindValueTo="$r.fixed"/><p>$m.fixed</p><booleanInput name="free"/>
expect: { shows: "1 1 [false] false [false]" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "1 1 [false] false [false]" }
    - do: setBoolean
      name: free
      value: true
      expect:
          showsOf:
              - { name: free, shows: "[true]" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the change lands on the source"
        fails:
            - "after step 1 (setBoolean): shows"
```

---

## Tier 3

- **Which properties take a change at all is the tag's.** A curve's `parMin` and `parMax` and a
  line's `slope` take none in the JavaScript core, whatever their attribute is written as
  (`parMin="-2"`, `parMin="$a"`, `parMin="$a-4"`), and dragging a line written as
  `equation="y=2x+$b"` doesn't change `b`. That is the property's limit, not the expression's.
- **Which attributes are held as expressions,** and which keep a component of their own, is the
  JavaScript core's choice (`EXPRESSION_ATTRIBUTES` in
  `packages/doenetml-worker-javascript/src/utils/dast/expressionAttributes.ts`, chosen by measuring
  fixtures). Authors see the same values either way.
