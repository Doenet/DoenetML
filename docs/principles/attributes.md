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
- the reference in an `extend` or a `copy` is read without the spaces around it: `extend=" $t "` is
  `extend="$t"`;
- a list attribute is a list of its type: `xs="1 2"` on a `<point>` is two maths. One entry that
  isn't a value of that type is an error at the attribute, in every list attribute, however many
  entries are good, and several are one error, which names each: `parameters="2 y"` on a
  `<matchesPattern>`, whose parameters are variables. An array where a point goes is such an entry
  (`vertices="(1,2) [5,6] (7,8)"`): a blank point, with an error, or an info where a value that can
  change gives it (DIAGNOSTICS-2.2);
- a boolean attribute is read as a `<boolean>` reads its content, so an expression written there is
  computed: `hide="3 > 2"` hides, and `disabled="1 = 2"` is false;
- a keyword is read without case: `simplify="FULL"` and `hide="TRUE"` work;
- an attribute written with no value is the boolean `true`. It is valid on a boolean attribute
  (`hide` hides), and on one that gives `true` a meaning of its own: `simplify` is
  `simplify="full"`, and `grid` on a `<graph>` and `sort` on a selection are others. On any other
  attribute, a number, a text, a name or a list (`<number displayDigits>`, `<textInput prefill>`,
  `<p name>`), it is an error at the attribute, as below. An attribute of one value written empty
  (`displayDigits=""`) isn't one with no value: it is read as not written, with a warning
  (DIAGNOSTICS-2.8), but for `name=""`, an error, as `for=""` on a repeat is.

Text that isn't a value of the attribute's type (a keyword the attribute doesn't take, a word
where it reads a number) is an error at the attribute, and the tag is made as if the attribute
weren't written. What a tag makes of a list attribute with one bad entry is stated with the tag:
the entry left out (matchesPattern.parameter-warnings, mathInput.function-names), the entry blank
(polygon.vertex-not-a-point, line.point-not-a-point), or the attribute read as not written, whole
(function.variables, sideBySide's `widths`).

**Examples.**
| Written | Result |
|---|---|
| `<number displayDigits="2+2">1.23456</number>` | shows `1.235` |
| `<number displayDigits=" 4 ">1.23456</number>` | shows `1.235` |
| `<number displayDigits="4.6">1.23456</number>` | shows `1.2346`: the digits are rounded to 5 |
| `<text name="t">Hello</text><p><text extend=" $t "/></p>` | shows `Hello Hello` |
| `<math simplify>x+x</math>` | shows `2 x` |
| `<math simplify="FULL">x+x</math><p hide="TRUE">a</p><p>b</p>` | shows `2 x b` |
| `<point name="P" xs="1 2"/><p>$P.x $P.y</p>` | shows `(1, 2) 1 2` |
| `<p><matchesPattern pattern="yx" parameters="2 y">3x</matchesPattern></p>` | shows `true`, then an error box; error at `parameters="2 y"` |
| `<p hide="3 > 2">a</p><p>b</p>` | shows `b` |
| `<textInput name="ti" prefill/><p>[$ti]</p>` | an error at `prefill`: shows `[]`, an error box, then `[]` |
| `<number displayDigits>1.23456</number>` | error at `displayDigits`: shows `1.23` (the default digits), then an error box |
| `<number displayDigits="">1.23456</number>` | shows `1.23`; a warning at `displayDigits=""` |
| `<p name="">a</p>` | shows `a`, then an error box; an error at `name=""` |
| `<number displayDigits="bad">1.23456</number>` | error at `displayDigits="bad"`: shows `1.23` (the default digits), then an error box |
| `<math simplify="nonsense">x+x</math>` | error at `simplify="nonsense"`: shows `x + x`, then an error box |

**Exceptions.**
- An attribute that names a type, a tag or a property (`type`, `componentType`, `sortByProp`) is a
  name, matched exactly, not a keyword: TYPES-2.5.
- A value from a reference that can change is read as not written while it is invalid, with an info
  at load: DIAGNOSTICS-2.8.

**Related.** ATTRIBUTES-2.1, DIAGNOSTICS-2.8, NAMES-1.1, TYPES-2.5.

**Status.** Known violations: #3072 (text that isn't a valid value is read as `NaN` or the default,
silently or with a warning or info at the whole tag), #2825 (no error box after a tag with an
attribute in error), #5062 (`numVariants="2+2"` on a `<variantControl>` is ignored), #5074
(`numToSelect="1+1"` is read, with an info that it isn't a whole number), #5085 (the cells core
refuses it), #5114, #5115 (one bad entry of a list attribute is a warning: on the JavaScript core in
`parameters`, `variables` and a math input's function names, on the cells core in the function
names), #5065 (an attribute written with no value is read as one written empty: on the JavaScript
core an error at the whole tag, unless it is a boolean or a keyword; on the cells core silently
empty, or read as not written with a warning).

**Cases.**

```yaml case
name: a number attribute written as text is read as math
doenetML: <number displayDigits="2+2">1.23456</number>
expect: { shows: "1.235" }
```

```yaml case
name: a selection's numToSelect written as a sum is read as math
doenetML: |
    <variantControl uniqueVariants="false"/><p>[<selectFromSequence to="3" numToSelect="1+2" sort/>|<selectPrimeNumbers to="6" numToSelect="1+2" sort/>|<select numToSelect="1+1" type="text">u u</select>]</p>
expect: { shows: "[1, 2, 3|2, 3, 5|u, u]" }
expectedFailures:
    cells:
        ref: "#5085"
        reason: "it is refused where the selection isn't a select"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-bad-attribute-value at "numToSelect=\"1+2\""'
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
principle: DIAGNOSTICS-2.8
name: a number attribute written with no value is an error at the attribute, and the tag is made without it
doenetML: <p name="p"><number displayDigits>1.23456</number></p><p name="q"><sequence from="1" to="3" step/></p>
expect:
    showsOf:
        - { name: p, shows: "1.23⟦⟧" }
        - { name: q, shows: "1, 2, 3⟦⟧" }
    diagnostics:
        - { level: error, marks: displayDigits }
        - { level: error, marks: step }
expectedFailures:
    js:
        ref: "#5065"
        reason: "an error at the whole tag, which is made as an error box alone: the number's digits aren't rounded and the sequence isn't shown"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: no error at "displayDigits"'
            - 'after the load: no error at "step"'
            - 'after the load: unexpected error doenet-e0072 at "<number displayDigits>1.23456</number>"'
            - 'after the load: unexpected error doenet-e0072 at "<sequence from=\"1\" to=\"3\" step/>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a number attribute written empty is read as not written, with a warning, unlike one with no value
doenetML: <p name="p"><number displayDigits="">1.23456</number></p>
expect:
    showsOf: [{ name: p, shows: "1.23" }]
    diagnostics:
        - { level: warning, marks: displayDigits="" }
expectedFailures:
    js:
        ref: "#5104"
        reason: "no warning, and the digits are read as no value: 1.23456"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "displayDigits=\"\""'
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
name: one entry of a list attribute that isn't a value of its type is an error at the attribute, on a matchesPattern and on a function
doenetML: |
    <p name="p"><matchesPattern name="m" pattern="yx" parameters="2 y">3x</matchesPattern> $m.patternMatches</p>
    <setup><function name="f" variables="x 2">x^2</function></setup>
expect:
    showsOf:
        - { name: p, shows: "true⟦⟧ 3" }
    diagnostics:
        - { level: error, marks: parameters="2 y" }
        - { level: error, marks: variables="x 2" }
expectedFailures:
    js:
        ref: "#5114"
        reason: "a warning at each attribute, and no error box"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "parameters=\"2 y\""'
            - 'after the load: no error at "variables=\"x 2\""'
            - 'after the load: unexpected warning doenet-w0017 at "parameters=\"2 y\""'
```

```yaml case
name: an expression written in a boolean attribute is computed, and one with a reference follows it
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p hide="3 > 2">a</p><p hide="$n > 2">b</p><p>c</p>
    <textInput name="ti" disabled="1 = 2"/><textInput name="tj" disabled="2 > 1"/>
    <p name="d">$ti.disabled $tj.disabled</p>
expect: { shows: "[1] b c [] [] false true" }
steps:
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] c [] [] false true" } }
    - { do: typeText, name: ti, value: "hi", expect: { shows: "[3] c [hi] [] false true" } }
```

```yaml case
principle: REFERENCES-1.5
name: a boolean attribute written as a comparison with an XML entity is computed, along a chain of extends too
doenetML: |
    <setup>
    <math name="math1" displayBlanks="3 &gt; 4">x</math>
    <math name="r1" extend="$math1"/>
    <math name="r2" displayBlanks="3&lt;4" extend="$math1"/>
    <math name="r3" displayBlanks="3&lt;4" extend="$r1"/>
    <math name="r4" extend="$r2"/>
    <math name="r5" extend="$r3"/>
    <math name="r6" extend="$r2" displayBlanks="3&gt;4"/>
    <math name="r7" extend="$r3" displayBlanks="3&gt;4"/>
    </setup>
    <p name="v">$math1.displayBlanks $r1.displayBlanks $r2.displayBlanks $r3.displayBlanks $r4.displayBlanks $r5.displayBlanks $r6.displayBlanks $r7.displayBlanks</p>
expect: { showsOf: [{ name: v, shows: "false false true true true true false false" }] }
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
```

```yaml case
name: a table's number written with no value is true
doenetML: <table name="t" number><tabular><row><cell>1</cell></row></tabular></table><table name="u"><tabular><row><cell>2</cell></row></tabular></table>
expect:
    references:
        - { ref: $t.tableName, value: Table 1 }
        - { ref: $u.tableName, value: Table 2 }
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
```

```yaml case
name: white space around the reference in an extend or a copy is ignored
doenetML: '<text name="hi">Hello</text><p name="p"><text extend=" $hi  "/> there|<text copy=" $hi  "/></p>'
expect: { showsOf: [{ name: p, shows: "Hello there|Hello" }] }
```

```yaml case
name: a text, a list or a type written with no value is an error at the attribute, read as not written
doenetML: |
    <textInput name="ti" prefill/><p name="p">[$ti]</p>
    <p name="q"><mathInput name="mi" prefill/></p>
    <p name="r"><list type>1 2</list></p>
    <p name="s"><matchesPattern pattern="x" parameters>x</matchesPattern></p>
    <sideBySide name="sbs" widths><p>a</p><p>b</p></sideBySide>
expect:
    showsOf:
        - { name: ti, shows: "[]" }
        - { name: p, shows: "[]" }
        - { name: q, shows: "[]⟦⟧" }
        - { name: r, shows: "1, 2⟦⟧" }
        - { name: s, shows: "true⟦⟧" }
    renders:
        sbs: { widths: [50, 50], margins: [0, 0] }
    diagnostics:
        - { level: error, marks: prefill }
        - { level: error, marks: prefill }
        - { level: error, marks: type }
        - { level: error, marks: parameters }
        - { level: error, marks: widths }
expectedFailures:
    js:
        ref: "#5065"
        reason: "an error at the whole tag, an error box in its place"
        fails:
            - "after the load: ti shows"
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: r shows"
            - "after the load: s shows"
            - "after the load: renders sbs: it"
            - 'after the load: no error at "prefill"'
            - 'after the load: no error at "type"'
            - 'after the load: no error at "parameters"'
            - 'after the load: no error at "widths"'
            - 'after the load: unexpected error doenet-e0072 at "<textInput name=\"ti\" prefill/>"'
            - 'after the load: unexpected error doenet-e0072 at "<mathInput name=\"mi\" prefill/>"'
            - 'after the load: unexpected error doenet-e0072 at "<list type>1 2</list>"'
            - 'after the load: unexpected error doenet-e0072 at "<matchesPattern pattern=\"x\" parameters>x</matchesPattern>"'
            - 'after the load: unexpected error doenet-e0072 at "<sideBySide name=\"sbs\" widths><p>a</p><p>b</p></sideBySide>"'
    cells:
        ref: "#5065"
        reason: "read as written empty, with no diagnostic"
        fails:
            - 'after the load: q shows'
            - 'after the load: s shows'
            - 'after the load: no error at "prefill"'
            - 'after the load: no error at "parameters"'
            - 'after the load: ti shows "[true]", expected "[]"'
            - 'after the load: p shows "[true]", expected "[]"'
```

```yaml case
name: a name written empty, or with no value, is an error at it, and the tag is made with no name
doenetML: <p name="">a</p><p name>b</p>
expect:
    shows: "a ⟦⟧ b ⟦⟧"
    diagnostics: [{ level: error, marks: name="" }, { level: error, marks: name }]
```

```yaml case
name: an attribute that gives true a meaning of its own is valid with no value
doenetML: |
    <variantControl uniqueVariants="false"/><math simplify>x+x</math> <graph name="g" grid/> <selectFromSequence to="3" numToSelect="3" sort/>
expect:
    shows: "2x [graph] 1, 2, 3"
    renders: { g: { grid: medium } }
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
`fixAxes`, `displayXAxisTickLabels` or `displayYAxisTickLabels` through a bound input).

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
name: an m's, an me's and an md's disabled is read, written by a bound input, and held once fixed
principle: [ATTRIBUTES-2.1, PROPERTIES-2.1, INHERITANCE-1.1]
doenetML: |
    <m name="a" fixed="$fx">x</m><me name="b" fixed="$fx">y</me><md name="c" fixed="$fx"><mrow>z</mrow></md><m name="d" disabled>w</m>
    <p>$a.disabled $b.disabled $c.disabled $d.disabled</p>
    <booleanInput name="ia" bindValueTo="$a.disabled"/><booleanInput name="ib" bindValueTo="$b.disabled"/><booleanInput name="ic" bindValueTo="$c.disabled"/>
    <booleanInput name="fx"/>
expect: { shows: "x y \\notag z w false false false true [false] [false] [false] [false]" }
steps:
    - { do: setBoolean, name: ia, value: true, expect: { shows: "x y \\notag z w true false false true [true] [false] [false] [false]" } }
    - { do: setBoolean, name: ib, value: true, expect: { shows: "x y \\notag z w true true false true [true] [true] [false] [false]" } }
    - { do: setBoolean, name: ic, value: true, expect: { shows: "x y \\notag z w true true true true [true] [true] [true] [false]" } }
    - { do: setBoolean, name: fx, value: true, expect: { shows: "x y \\notag z w true true true true [true] [true] [true] [true]" } }
    - { do: setBoolean, name: ia, value: false, expect: { shows: "x y \\notag z w true true true true [true] [true] [true] [true]" } }
    - { do: setBoolean, name: ib, value: false, expect: { shows: "x y \\notag z w true true true true [true] [true] [true] [true]" } }
    - { do: setBoolean, name: ic, value: false, expect: { shows: "x y \\notag z w true true true true [true] [true] [true] [true]" } }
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
of what it references, read as the attribute's type, and follows it as it changes. **So does a
count:** `numInputs`, `numOutputs`, `numRows`, `numColumns`, `numIterates`, `numSides`,
`numVertices` and `maxNumber` are values like any other, and `numRows="$n"` gives the matrix more or
fewer rows as `n` changes. The attributes read when the document loads instead, before any
reference, are those of TYPES-2.5 and of a `<variantControl>`, the `styleNumber` of a
`<styleDefinition>` (styleDefinition.style-number) and a `<choiceInput>`'s `inline`
(REFERENCES-1.11), all written literally, and a selection's parameters, which take only a reference
the load can read (CHOICES-2.6).

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><p hide="$b">a</p>` | shows `[false] a`; checking `b` shows `[true]` |
| `<number name="n">-3</number><graph name="g" xMin="$n"/><p>$g.xMin</p>` | shows `-3 [graph] -3` |
| `<mathInput name="n" prefill="2"/><p><list maxNumber="$n">1 2 3 4</list></p>` | shows `[2] 1, 2`. Type `3`: `[3] 1, 2, 3` |

**Exceptions.**
- An attribute that names a type, a tag or a property, or decides whether a value is one value or
  a list, is written as plain text: a reference there is an error, TYPES-2.5.
- A value of a type the attribute can't be made from (a text in `hide`) is a blank with a warning:
  REFERENCES-2.2.

**Related.** ATTRIBUTES-2.2, ATTRIBUTES-1.3, REFERENCES-2.2, TYPES-2.5.

**Status.** Known violations, all of the cells core: #5383 (a function's `numInputs` or `numOutputs`
read from an input is refused, and a `numInputs` read from a number a reader changes keeps its first
value),
#5412 (so does a list's `maxNumber`), #2965 (a `<matrix>`'s size that follows a value is refused),
#3832 (and so is a `<collect>`'s `maxNumber`).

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
name: a hide that is one reference to a sibling's hidden follows it, in a list item
doenetML: <ol><li><p name="a" hide="$b.hidden">a</p><p name="b" hide>b</p><p>c</p></li></ol>
expect: { shows: "c" }
```

```yaml case
name: a number attribute that is one reference is its value
doenetML: <number name="n">-3</number><graph name="g" xMin="$n"/><p>$g.xMin</p>
expect: { shows: "-3 [graph] -3" }
```

```yaml case
name: a count that is one reference to a number a reader can change follows it
doenetML: |
    <number name="n">2</number><mathInput name="mi" bindValueTo="$n"/>
    <setup><function name="f">2x</function><functionIterates name="it" function="$f" initialValue="1" numIterates="$n"/></setup>
    <graph><regularPolygon name="s" numSides="$n"/><regularPolygon name="v" numVertices="$n"/></graph><matrixInput name="m" numRows="$n" numColumns="1"/>
    <p name="p">$it.iterates|$s.numSides|$v.numVertices|$m.numRows</p><p name="q"><list maxNumber="$n">1 2 3 4</list></p>
expect: { showsOf: [{ name: p, shows: "2, 4|2|2|2" }, { name: q, shows: "1, 2" }], diagnostics: [{ level: info, marks: 'numIterates="$n"' }, { level: info, marks: 'numSides="$n"' }, { level: info, marks: 'numVertices="$n"' }, { level: info, marks: 'numRows="$n"' }, { level: info, marks: 'maxNumber="$n"' }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "2, 4, 8|3|3|3" }, { name: q, shows: "1, 2, 3" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numIterates=\"$n\""'
            - 'no info at "numSides=\"$n\""'
            - 'no info at "numVertices=\"$n\""'
            - 'no info at "numRows=\"$n\""'
            - 'no info at "maxNumber=\"$n\""'
    cells:
        ref: "#5412, #5180"
        reason: "the list keeps its first count; no info at load where a reader could cause it"
        fails:
            - 'no info at "numIterates=\"$n\""'
            - 'no info at "numSides=\"$n\""'
            - 'no info at "numVertices=\"$n\""'
            - 'no info at "numRows=\"$n\""'
            - 'no info at "maxNumber=\"$n\""'
            - "after step 1 (typeMath): q shows"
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
    diagnostics: [{ level: info, marks: 'hAlign="$a"' }]
steps:
    - do: typeText
      name: a
      value: center
      expect:
          shows: "[center] A"
          references:
              - { ref: $c.hAlign, value: center }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "hAlign=\"$a\""'
    cells:
        ref: "#4032, #5180"
        reason: "a reference in a layout attribute is cells-banned, and the cell an error box with no hAlign; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'after the load: $c.hAlign is'
            - 'after step 1 (typeText): shows'
            - 'after step 1 (typeText): $c.hAlign is'
            - 'no info at "hAlign=\"$a\""'
            - 'unexpected error cells-banned at "<cell name=\"c\" hAlign=\"$a\">A</cell>"'
```

```yaml case
name: a display setting that is one reference is its value, and follows it
doenetML: <mathInput name="mi" prefill="4"/><number name="n">$mi</number><math displayDigits="$n">3.123456x</math>
expect: { shows: "[4] 4 3.123x", diagnostics: [{ level: info, marks: 'displayDigits="$n"' }] }
steps:
    - { do: typeMath, name: mi, value: "2", expect: { shows: "[2] 2 3.1x" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "displayDigits=\"$n\""'
    cells:
        ref: "#3494"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$n\""'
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

**Status.** Known violations: #3010 (the cells core refuses an expression in a point's `hide`, and
a reference in a sideBySide's `widths`, an error with a box), #5356 (the cells core: a `hide`
compares an unordered math in order).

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
principle: boolean.logic
name: a point's hide written as not a reference is recomputed
doenetML: <booleanInput name="bi"/><graph><point name="P" hide="not $bi">(1,2)</point></graph>
expect: { shows: "[false] [graph:]", references: [{ ref: $P.hide, value: true }] }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] [graph: point]", references: [{ ref: $P.hide, value: false }] }
```

```yaml case
name: a point's coordinates written as expressions are recomputed
doenetML: <mathInput name="a" prefill="1"/><point>($a, 2$a)</point>
expect: { shows: "[1] (1,2)", diagnostics: [{ level: info, marks: '<point>($a, 2$a)</point>' }] }
steps:
    - do: typeMath
      name: a
      value: "3"
      expect: { shows: "[3] (3,6)" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<point>($a, 2$a)</point>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<point>($a, 2$a)</point>"'
```

```yaml case
name: a point written in a repeat with its value reads its own iteration's, and a drag changes only the coordinate written as text, kept while the iteration is gone and through a reload
principle: [INTERACTION-1.2, REPEATS-1.2, SAVING-2.1]
doenetML: |
    <mathInput name="mi" prefill="2"/>
    <repeatForSequence name="r" from="1" to="$mi" valueName="i"><graph><point name="P">($i, 0)</point></graph></repeatForSequence>
    <p name="p">$r[1].P|$r[2].P|$r[3].P</p>
expect: { showsOf: [{ name: p, shows: "(1, 0)|(2, 0)|＿" }], diagnostics: &d [{ level: info, marks: 'to="$mi"' }, { level: info, marks: "$r[1].P" }, { level: info, marks: "$r[2].P" }, { level: info, marks: "$r[3].P" }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "(1, 0)|(2, 0)|(3, 0)" }], diagnostics: *d } }
    - { do: drag, name: "r[3].P", to: [7, 8], expect: { showsOf: [{ name: p, shows: "(1, 0)|(2, 0)|(3, 8)" }], diagnostics: *d } }
    - { do: drag, name: "r[2].P", to: [5, 6], expect: { showsOf: [{ name: p, shows: "(1, 0)|(2, 6)|(3, 8)" }], diagnostics: *d } }
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: p, shows: "(1, 0)|＿|＿" }], diagnostics: *d } }
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "(1, 0)|(2, 6)|(3, 8)" }], diagnostics: *d } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(1, 0)|(2, 6)|(3, 8)" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$mi\""'
            - 'no info at "$r[1].P"'
            - 'no info at "$r[2].P"'
            - 'no info at "$r[3].P"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$mi\""'
```

```yaml case
name: a hide, a case's condition and a feedback's condition written with references are true and false as the same words in a boolean are, a comparison of blanks false and an unordered math in any order
principle: [VALUES-1.2]
doenetML: |
    <booleanInput name="bi"/><mathInput name="mi" prefill="1"/><textInput name="ti" prefill="x"/><setup><math name="e"/><math name="u" unordered>(1, 2)</math><number name="n">$mi</number></setup>
    <p name="p1" hide="$e + 1 = 1 + $e">one</p><p name="p2" hide="$u = (2, 1) and $n > 1">two</p><p name="p3" hide="$ti = y">three</p><p name="p4" hide="not $bi">four</p>
    <conditionalContent><case condition="$n > 2"><p>big</p></case><else><p>small</p></else></conditionalContent><feedback condition="$mi > 2"><p>more</p></feedback>
expect: { shows: "[false][1][x]onetwothreesmall" }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { shows: "[false][3][x]onethreebigmore" } }
    - { do: typeText, name: ti, value: "y", expect: { shows: "[false][3][y]onebigmore" } }
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true][3][y]onefourbigmore" } }
    - { do: reload, expect: { shows: "[true][3][y]onefourbigmore" } }
expectedFailures:
    cells:
        ref: "#5356"
        reason: "the hide compares the unordered math in order"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeText): shows"
            - "after step 3 (setBoolean): shows"
            - "after step 4 (reload): shows"
```

```yaml case
name: a line's equation and a curve's parMin and parMax written with a reference follow it, through a reload
principle: SAVING-2.1
doenetML: |
    <mathInput name="mi" prefill="1"/><setup><number name="a">$mi</number></setup>
    <graph><line name="l" equation="y = $a x + 1"/><curve name="c" parMin="$a - 4" parMax="2 $a">(t, t^2)</curve></graph>
    <p name="p">$l.equation|$l.slope|$c.parMin|$c.parMax</p>
expect: { showsOf: [{ name: p, shows: "y = 1 x + 1|1|-3|2" }], diagnostics: [{ level: info, marks: 'equation="y = $a x + 1"' }, { level: info, marks: 'parMin="$a - 4"' }, { level: info, marks: 'parMax="2 $a"' }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "y = 3 x + 1|3|-1|6" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "y = 3 x + 1|3|-1|6" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "equation=\"y = $a x + 1\""'
            - 'no info at "parMin=\"$a - 4\""'
            - 'no info at "parMax=\"2 $a\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "equation=\"y = $a x + 1\""'
            - 'no info at "parMin=\"$a - 4\""'
            - 'no info at "parMax=\"2 $a\""'
```

```yaml case
name: a label's anchor and a vector written with coordinates of a point follow it
doenetML: |
    <mathInput name="a" prefill="2"/><graph><point name="P">(4, 6)</point><label name="l" anchor="($P.x/2, $a)">x</label><vector name="v">($a, $P.y)</vector></graph>
    <p name="p">$l.anchor|$v</p>
expect: { showsOf: [{ name: p, shows: "(2, 2)|(2, 6)" }], diagnostics: [{ level: info, marks: 'anchor="($P.x/2, $a)"' }, { level: info, marks: '<vector name="v">($a, $P.y)</vector>' }] }
steps:
    - { do: drag, name: P, to: [8, 1], expect: { showsOf: [{ name: p, shows: "(4, 2)|(2, 1)" }] } }
    - { do: typeMath, name: a, value: "5", expect: { showsOf: [{ name: p, shows: "(4, 5)|(5, 1)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"($P.x/2, $a)\""'
            - 'no info at "<vector name=\"v\">($a, $P.y)</vector>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"($P.x/2, $a)\""'
            - 'no info at "<vector name=\"v\">($a, $P.y)</vector>"'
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
#3208 (a boolean that reduces to `$b` or `not $b` doesn't run backward).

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
```

```yaml case
name: a disabled input bound to a hide written as a boolean expression is no warning
doenetML: <boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide" disabled/>
expect:
    shows: false false a [false]
    diagnostics: []
```

```yaml case
name: an input that inherits disabled, bound to a hide written as a boolean expression, is no warning
doenetML: <boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><p disabled><booleanInput name="bi" bindValueTo="$p.hide"/></p>
expect:
    shows: false false a [false]
    diagnostics: []
```

```yaml case
name: a fixed input bound to a hide written as a boolean expression is no warning
doenetML: <boolean name="a">false</boolean><boolean name="b">false</boolean><p name="p" hide="$a or $b">a</p><booleanInput name="bi" bindValueTo="$p.hide" fixed/>
expect:
    shows: false false a [false]
    diagnostics: []
```

```yaml case
name: a drag of a point, its extend or a vector, or of a point written from its coordinates, changes the number one coordinate reads and the text of the others, each from where the last drag left it, through a reload
principle: [INTERACTION-1.2, SAVING-2.1]
doenetML: |
    <setup><number name="a">1</number><number name="b">1</number></setup>
    <graph><point name="P">($a, 0)</point><point name="Q" extend="$P"/></graph><graph><vector name="v">($b, 2)</vector><point name="R">($v.y, $b)</point></graph>
    <p name="p">$P|$Q|$a|$v|$R|$b</p>
expect: { showsOf: [{ name: p, shows: "(1, 0)|(1, 0)|1|(1, 2)|(2, 1)|1" }] }
steps:
    - { do: drag, name: P, to: [3, 7], expect: { showsOf: [{ name: p, shows: "(3, 7)|(3, 7)|3|(1, 2)|(2, 1)|1" }] } }
    - { do: drag, name: Q, to: [6, 5], expect: { showsOf: [{ name: p, shows: "(6, 5)|(6, 5)|6|(1, 2)|(2, 1)|1" }] } }
    - { do: drag, name: v, to: [4, 5], expect: { showsOf: [{ name: p, shows: "(6, 5)|(6, 5)|6|(4, 5)|(5, 4)|4" }] } }
    - { do: drag, name: R, to: [7, 8], expect: { showsOf: [{ name: p, shows: "(6, 5)|(6, 5)|6|(8, 7)|(7, 8)|8" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(6, 5)|(6, 5)|6|(8, 7)|(7, 8)|8" }] } }
```

```yaml case
name: an action on a point of three coordinates, one of them a reference, changes the number it reads and the others' text, and one on a point written from those reaches them
principle: [INTERACTION-1.2, SAVING-2.1]
doenetML: |
    <setup><number name="a">1</number><point name="P">($a, 2, 3)</point><point name="Q">($P.y, $P.z, 0)</point></setup>
    <updateValue name="u" target="$P" newValue="(7,8,9)"/><updateValue name="v" target="$Q" newValue="(4,5,6)"/>
    <p name="p">$P|$Q|$a</p>
expect: { showsOf: [{ name: p, shows: "(1, 2, 3)|(2, 3, 0)|1" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "(7, 8, 9)|(8, 9, 0)|7" }] } }
    - { do: click, name: v, expect: { showsOf: [{ name: p, shows: "(7, 4, 5)|(4, 5, 6)|7" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(7, 4, 5)|(4, 5, 6)|7" }] } }
```

```yaml case
name: points whose coordinates read each other's extends pass a drag around, and each number is where it was dropped
principle: INTERACTION-1.2
doenetML: |
    <graph><point name="A">($Be.y, 2)</point><point name="B">($Ae.y, 1)</point></graph><graph><point name="Ae" extend="$A"/><point name="Be" extend="$B"/></graph>
    <p name="p">$A|$B|$Ae|$Be</p>
expect: { showsOf: [{ name: p, shows: "(1, 2)|(2, 1)|(1, 2)|(2, 1)" }] }
steps:
    - { do: drag, name: A, to: [-4, 9], expect: { showsOf: [{ name: p, shows: "(-4, 9)|(9, -4)|(-4, 9)|(9, -4)" }] } }
    - { do: drag, name: Be, to: [3, 5], expect: { showsOf: [{ name: p, shows: "(5, 3)|(3, 5)|(5, 3)|(3, 5)" }] } }
```

```yaml case
name: a coordinate written from the least or the greatest of a list isn't moved by a drag
principle: INTERACTION-1.2
doenetML: |
    <setup><list name="l" type="number">3 8 5</list><max name="m">$l</max><min name="n">$l</min></setup>
    <graph><point name="P">($n, $m - 1)</point><point name="free">(0, 0)</point></graph><p name="p">$P|$l|$free</p>
expect: { showsOf: [{ name: p, shows: "(3, 7)|3, 8, 5|(0, 0)" }] }
steps:
    - { do: drag, name: P, to: [6, 2], expect: { showsOf: [{ name: p, shows: "(3, 7)|3, 8, 5|(0, 0)" }] } }
    - { do: drag, name: free, to: [6, 2], expect: { showsOf: [{ name: p, shows: "(3, 7)|3, 8, 5|(6, 2)" }] } }
```

```yaml case
name: in a section, its copy and its extend, a point written with a reference outside reads and writes it, and a coordinate written as text is the copy's own
principle: [COPIES-1.1, SAVING-2.1]
doenetML: |
    <setup><number name="a">1</number></setup><section name="s"><graph><point name="P">($a, 0)</point></graph></section><section name="s2" copy="$s"/><section name="s3" extend="$s"/>
    <graph><point name="C" copy="$s.P"/></graph><p name="p">$a|$s.P|$s2.P|$s3.P|$C</p>
expect: { showsOf: [{ name: p, shows: "1|(1, 0)|(1, 0)|(1, 0)|(1, 0)" }] }
steps:
    - { do: drag, name: s.P, to: [3, 7], expect: { showsOf: [{ name: p, shows: "3|(3, 7)|(3, 0)|(3, 7)|(3, 0)" }] } }
    - { do: drag, name: s3.P, to: [4, 8], expect: { showsOf: [{ name: p, shows: "4|(4, 8)|(4, 0)|(4, 8)|(4, 0)" }] } }
    - { do: drag, name: C, to: [5, 9], expect: { showsOf: [{ name: p, shows: "5|(5, 8)|(5, 0)|(5, 8)|(5, 9)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "5|(5, 8)|(5, 0)|(5, 8)|(5, 9)" }] } }
```

```yaml case
name: a drag of a vertex, an endpoint or a head written with references changes what they read, and the text beside it
principle: [INTERACTION-1.2, SAVING-2.1]
doenetML: |
    <setup><number name="a">2</number><number name="b">3</number><number name="c">1</number><number name="d">4</number></setup>
    <graph><polygon name="pg" vertices="($a, 1) (3, $b) (0, 0)"/><lineSegment name="s" endpoints="($c, 2) (4, $d)"/><vector name="v" head="($c, 3)" tail="(0, $d)"/></graph>
    <p name="p">$pg.vertices|$s.endpoints|$v.tail $v.head|$a $b $c $d</p>
expect: { showsOf: [{ name: p, shows: "(2, 1), (3, 3), (0, 0)|(1, 2), (4, 4)|(0, 4) (1, 3)|2 3 1 4" }] }
steps:
    - { do: drag, name: pg, part: 2, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(2, 1), (5, 6), (0, 0)|(1, 2), (4, 4)|(0, 4) (1, 3)|2 6 1 4" }] } }
    - { do: drag, name: s, part: 1, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(2, 1), (5, 6), (0, 0)|(5, 6), (4, 4)|(0, 4) (5, 3)|2 6 5 4" }] } }
    - { do: drag, name: v, to: [7, 8], expect: { showsOf: [{ name: p, shows: "(2, 1), (5, 6), (0, 0)|(7, 6), (4, 4)|(0, 4) (7, 8)|2 6 7 4" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(2, 1), (5, 6), (0, 0)|(7, 6), (4, 4)|(0, 4) (7, 8)|2 6 7 4" }] } }
```

```yaml case
name: a line dragged whole changes what its points read, and the text beside it
principle: [INTERACTION-1.2, SAVING-2.1]
doenetML: |
    <setup><number name="a">1</number><number name="b">2</number></setup>
    <graph><line name="l" through="($a, 0) (2, $b)"/><circle name="c" through="($a, 1) (3, $b) (0, 0)"/></graph>
    <p name="p">$l.points|$c.throughPoints|$a $b</p>
expect: { showsOf: [{ name: p, shows: "(1, 0), (2, 2)|(1, 1), (3, 2), (0, 0)|1 2" }] }
steps:
    - { do: drag, name: l, to: [[3, 1], [4, 3]], expect: { showsOf: [{ name: p, shows: "(3, 1), (4, 3)|(3, 1), (3, 3), (0, 0)|3 3" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(3, 1), (4, 3)|(3, 1), (3, 3), (0, 0)|3 3" }] } }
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

**Status.** Known violation: #4998 (the cells core: a `fixed` changed through a tag made from a
list's entry written as a tag is taken).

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
```

```yaml case
name: an input bound to a math's fixed isn't fixed itself, and unfixes the math
principle: INHERITANCE-1.5
doenetML: |
    <math name="m" fixed>y</math> <booleanInput name="bi" bindValueTo="$m.fixed"/>
    <p name="p">$bi.fixed $m.fixed</p>
expect: { showsOf: [{ name: p, shows: "false true" }, { name: bi, shows: "[true]" }] }
steps:
    - { do: setBoolean, name: bi, value: false, expect: { showsOf: [{ name: p, shows: "false false" }, { name: bi, shows: "[false]" }] } }
```

```yaml case
name: a change to an extend's fixed turns its source's on and off, one in a fixed paragraph stays fixed, and one that writes its own changes only that
principle: INHERITANCE-1.6
doenetML: |
    <math name="m">y</math> <math extend="$m" name="r"/> <p fixed><math extend="$m" name="rp"/></p> <math extend="$m" name="own" fixed="false"/>
    <booleanInput name="bi" bindValueTo="$r.fixed"/><booleanInput name="bo" bindValueTo="$own.fixed"/>
    <p name="p">$m.fixed $r.fixed $rp.fixed</p>
    <p name="q">$own.fixed</p>
expect: { showsOf: [{ name: p, shows: "false false true" }, { name: q, shows: "false" }] }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: p, shows: "true true true" }, { name: q, shows: "true" }] } }
    - { do: setBoolean, name: bi, value: false, expect: { showsOf: [{ name: p, shows: "false false true" }, { name: q, shows: "false" }] } }
    - { do: setBoolean, name: bo, value: true, expect: { showsOf: [{ name: p, shows: "false false true" }, { name: q, shows: "true" }] } }
expectedFailures:
    js:
        ref: "#3204"
        reason: "the extend that writes false reports false while its source is fixed"
        fails:
            - 'after step 1 (setBoolean): q shows'
```

```yaml case
name: a change to the fixed of an extend, a list's or one of another type too, goes to its source; to one written on the extend, by reference, or to a copy's, only there
doenetML: |
    <math name="m1">1</math> <math extend="$m1" name="r1"/> <booleanInput name="i1" bindValueTo="$r1.fixed"/>
    <list type="math" name="ml2">1 2</list> <list extend="$ml2" name="r2"/> <booleanInput name="i2" bindValueTo="$r2.fixed"/>
    <math name="m3">1</math> <number extend="$m3" name="r3"/> <booleanInput name="i3" bindValueTo="$r3.fixed"/>
    <boolean name="b4">false</boolean> <math name="m4">1</math> <math extend="$m4.value" fixed="$b4" name="r4"/> <booleanInput name="i4" bindValueTo="$r4.fixed"/>
    <math name="m5">1</math> <math copy="$m5" name="r5"/> <booleanInput name="i5" bindValueTo="$r5.fixed"/>
    <p name="v1">$m1.fixed $r1.fixed</p><p name="v2">$ml2.fixed $r2.fixed</p><p name="v3">$m3.fixed $r3.fixed</p><p name="v4">$m4.fixed $r4.fixed</p><p name="v5">$m5.fixed $r5.fixed</p>
expect:
    showsOf:
        - { name: v1, shows: "false false" }
        - { name: v2, shows: "false false" }
        - { name: v3, shows: "false false" }
        - { name: v4, shows: "false false" }
        - { name: v5, shows: "false false" }
steps:
    - { do: setBoolean, name: i1, value: true, expect: { showsOf: [{ name: v1, shows: "true true" }, { name: i1, shows: "[true]" }] } }
    - { do: setBoolean, name: i1, value: false, expect: { showsOf: [{ name: v1, shows: "false false" }, { name: i1, shows: "[false]" }] } }
    - { do: setBoolean, name: i2, value: true, expect: { showsOf: [{ name: v2, shows: "true true" }, { name: i2, shows: "[true]" }] } }
    - { do: setBoolean, name: i2, value: false, expect: { showsOf: [{ name: v2, shows: "false false" }, { name: i2, shows: "[false]" }] } }
    - { do: setBoolean, name: i3, value: true, expect: { showsOf: [{ name: v3, shows: "true true" }, { name: i3, shows: "[true]" }] } }
    - { do: setBoolean, name: i3, value: false, expect: { showsOf: [{ name: v3, shows: "false false" }, { name: i3, shows: "[false]" }] } }
    - { do: setBoolean, name: i4, value: true, expect: { showsOf: [{ name: v4, shows: "false true" }, { name: i4, shows: "[true]" }] } }
    - { do: setBoolean, name: i4, value: false, expect: { showsOf: [{ name: v4, shows: "false false" }, { name: i4, shows: "[false]" }] } }
    - { do: setBoolean, name: i5, value: true, expect: { showsOf: [{ name: v5, shows: "false true" }, { name: i5, shows: "[true]" }] } }
    - { do: setBoolean, name: i5, value: false, expect: { showsOf: [{ name: v5, shows: "false false" }, { name: i5, shows: "[false]" }] } }
```

```yaml case
name: a change to the fixed of a tag made from a property, a list of one or an input's value is refused, through an extend of that tag too
doenetML: |
    <math name="m1">1</math> <math extend="$m1.value" name="r1"/> <booleanInput name="i1" bindValueTo="$r1.fixed"/>
    <point name="P2">(1,2)</point> <math extend="$P2.x" name="r2"/> <booleanInput name="i2" bindValueTo="$r2.fixed"/>
    <math name="m3">1</math> <number extend="$m3.value" name="r3"/> <booleanInput name="i3" bindValueTo="$r3.fixed"/>
    <point name="P4">(1,2)</point> <list extend="$P4.xs" name="r4"/> <booleanInput name="i4" bindValueTo="$r4.fixed"/>
    <polygon name="g5" vertices="(1,2) (3,4) (5,6)"/> <list extend="$g5.vertices" name="r5"/> <booleanInput name="i5" bindValueTo="$r5.fixed"/>
    <point name="P6">(1,2)</point> <math extend="$P6.x" name="s6"/> <math extend="$s6" name="r6"/> <booleanInput name="i6" bindValueTo="$r6.fixed"/>
    <mathInput name="m7"/> <math extend="$m7" name="r7"/> <booleanInput name="i7" bindValueTo="$r7.fixed"/>
    <p name="v1">$m1.fixed $r1.fixed</p><p name="v2">$P2.fixed $r2.fixed</p><p name="v3">$m3.fixed $r3.fixed</p><p name="v4">$P4.fixed $r4.fixed</p><p name="v5">$g5.fixed $r5.fixed</p><p name="v6">$P6.fixed $s6.fixed $r6.fixed</p><p name="v7">$m7.fixed $r7.fixed</p><booleanInput name="free"/>
expect:
    showsOf:
        - { name: v1, shows: "false false" }
        - { name: v2, shows: "false false" }
        - { name: v3, shows: "false false" }
        - { name: v4, shows: "false false" }
        - { name: v5, shows: "false false" }
        - { name: v6, shows: "false false false" }
        - { name: v7, shows: "false false" }
steps:
    - { do: setBoolean, name: i1, value: true, expect: { showsOf: [{ name: v1, shows: "false false" }, { name: i1, shows: "[false]" }] } }
    - { do: setBoolean, name: i2, value: true, expect: { showsOf: [{ name: v2, shows: "false false" }, { name: i2, shows: "[false]" }] } }
    - { do: setBoolean, name: i3, value: true, expect: { showsOf: [{ name: v3, shows: "false false" }, { name: i3, shows: "[false]" }] } }
    - { do: setBoolean, name: i4, value: true, expect: { showsOf: [{ name: v4, shows: "false false" }, { name: i4, shows: "[false]" }] } }
    - { do: setBoolean, name: i5, value: true, expect: { showsOf: [{ name: v5, shows: "false false" }, { name: i5, shows: "[false]" }] } }
    - { do: setBoolean, name: i6, value: true, expect: { showsOf: [{ name: v6, shows: "false false false" }, { name: i6, shows: "[false]" }] } }
    - { do: setBoolean, name: i7, value: true, expect: { showsOf: [{ name: v7, shows: "false false" }, { name: i7, shows: "[false]" }] } }
    - { do: setBoolean, name: free, value: true, expect: { showsOf: [{ name: free, shows: "[true]" }] } }
```

```yaml case
name: a change to the fixed of a tag made from a list's entry is refused, and one made from a sequence's can't be unfixed
principle: INHERITANCE-2.3
doenetML: |
    <list type="math" name="l1">1 2</list> <math extend="$l1[1]" name="r1"/> <booleanInput name="i1" bindValueTo="$r1.fixed"/>
    <list type="point" name="l2">(1,2) (3,4)</list> <point extend="$l2[1]" name="r2"/> <booleanInput name="i2" bindValueTo="$r2.fixed"/>
    <list type="math" name="l3">1 2</list> <number extend="$l3[1]" name="r3"/> <booleanInput name="i3" bindValueTo="$r3.fixed"/>
    <sequence name="s4" length="2"/> <number extend="$s4[1]" name="r4"/> <booleanInput name="i4" bindValueTo="$r4.fixed"/>
    <p name="v1">$l1.fixed $r1.fixed</p><p name="v2">$l2.fixed $r2.fixed</p><p name="v3">$l3.fixed $r3.fixed</p><p name="v4">$s4.fixed $r4.fixed</p><booleanInput name="free"/>
expect:
    showsOf:
        - { name: v1, shows: "false false" }
        - { name: v2, shows: "false false" }
        - { name: v3, shows: "false false" }
        - { name: v4, shows: "false true" }
steps:
    - { do: setBoolean, name: i1, value: true, expect: { showsOf: [{ name: v1, shows: "false false" }, { name: i1, shows: "[false]" }] } }
    - { do: setBoolean, name: i2, value: true, expect: { showsOf: [{ name: v2, shows: "false false" }, { name: i2, shows: "[false]" }] } }
    - { do: setBoolean, name: i3, value: true, expect: { showsOf: [{ name: v3, shows: "false false" }, { name: i3, shows: "[false]" }] } }
    - { do: setBoolean, name: i4, value: false, expect: { showsOf: [{ name: v4, shows: "false true" }, { name: i4, shows: "[true]" }] } }
    - { do: setBoolean, name: free, value: true, expect: { showsOf: [{ name: free, shows: "[true]" }] } }
```

```yaml case
name: a change to the fixed of a tag made from a list's entry written as a math is refused, there and at the entry
doenetML: |
    <list type="math" name="l"><math>1</math> <math>2</math></list> <math extend="$l[2]" name="e"/> <booleanInput name="i" bindValueTo="$e.fixed"/> <booleanInput name="j" bindValueTo="$l[2].fixed"/>
    <p name="p">$l[2].fixed $e.fixed</p><booleanInput name="free"/>
expect: { showsOf: [{ name: p, shows: "false false" }] }
steps:
    - { do: setBoolean, name: i, value: true, expect: { showsOf: [{ name: p, shows: "false false" }, { name: i, shows: "[false]" }] } }
    - { do: setBoolean, name: j, value: true, expect: { showsOf: [{ name: p, shows: "false false" }, { name: j, shows: "[false]" }] } }
    - { do: setBoolean, name: free, value: true, expect: { showsOf: [{ name: free, shows: "[true]" }] } }
expectedFailures:
    cells:
        ref: "#4998"
        reason: "the change is taken, at the entry too"
        fails:
            - "after step 1 (setBoolean): p shows"
            - "after step 1 (setBoolean): i shows"
            - "after step 2 (setBoolean): p shows"
            - "after step 2 (setBoolean): j shows"
```

```yaml case
name: a change to the fixLocation of an extend, of its own type or another, goes to its source
doenetML: |
    <point name="P1">(1,2)</point> <point extend="$P1" name="r1"/> <booleanInput name="i1" bindValueTo="$r1.fixLocation"/>
    <math name="m2">1</math> <number extend="$m2" name="r2"/> <booleanInput name="i2" bindValueTo="$r2.fixLocation"/>
    <point name="P3">(1,2)</point> <vector extend="$P3" name="r3"/> <booleanInput name="i3" bindValueTo="$r3.fixLocation"/>
    <p name="v1">$P1.fixLocation $r1.fixLocation</p><p name="v2">$m2.fixLocation $r2.fixLocation</p><p name="v3">$P3.fixLocation $r3.fixLocation</p>
expect:
    showsOf:
        - { name: v1, shows: "false false" }
        - { name: v2, shows: "false false" }
        - { name: v3, shows: "false false" }
steps:
    - { do: setBoolean, name: i1, value: true, expect: { showsOf: [{ name: v1, shows: "true true" }, { name: i1, shows: "[true]" }] } }
    - { do: setBoolean, name: i1, value: false, expect: { showsOf: [{ name: v1, shows: "false false" }, { name: i1, shows: "[false]" }] } }
    - { do: setBoolean, name: i2, value: true, expect: { showsOf: [{ name: v2, shows: "true true" }, { name: i2, shows: "[true]" }] } }
    - { do: setBoolean, name: i2, value: false, expect: { showsOf: [{ name: v2, shows: "false false" }, { name: i2, shows: "[false]" }] } }
    - { do: setBoolean, name: i3, value: true, expect: { showsOf: [{ name: v3, shows: "true true" }, { name: i3, shows: "[true]" }] } }
    - { do: setBoolean, name: i3, value: false, expect: { showsOf: [{ name: v3, shows: "false false" }, { name: i3, shows: "[false]" }] } }
```

```yaml case
principle: REFERENCES-2.2
name: a change to the fixLocation of a polygon made from a rectangle goes to the rectangle
doenetML: |
    <rectangle name="s"/> <polygon extend="$s" name="r"/> <booleanInput name="i" bindValueTo="$r.fixLocation"/>
    <p name="v">$s.fixLocation $r.fixLocation</p>
expect: { showsOf: [{ name: v, shows: "false false" }] }
steps:
    - { do: setBoolean, name: i, value: true, expect: { showsOf: [{ name: v, shows: "true true" }, { name: i, shows: "[true]" }] } }
    - { do: setBoolean, name: i, value: false, expect: { showsOf: [{ name: v, shows: "false false" }, { name: i, shows: "[false]" }] } }
expectedFailures:
    js:
        ref: "#5108"
        reason: "the polygon is made with a warning about its children"
        fails:
            - 'after the load: unexpected warning doenet-w0107 at "<polygon extend=\"$s\" name=\"r\"/>"'
            - 'after step 1 (setBoolean): unexpected warning doenet-w0107 at "<polygon extend=\"$s\" name=\"r\"/>"'
            - 'after step 2 (setBoolean): unexpected warning doenet-w0107 at "<polygon extend=\"$s\" name=\"r\"/>"'
```

```yaml case
name: a change to the fixLocation of a tag made from a property, a list of one or a list's entry is refused, through an extend of that tag too
doenetML: |
    <math name="m1">1</math> <math extend="$m1.value" name="r1"/> <booleanInput name="i1" bindValueTo="$r1.fixLocation"/>
    <point name="P2">(1,2)</point> <math extend="$P2.x" name="r2"/> <booleanInput name="i2" bindValueTo="$r2.fixLocation"/>
    <math name="m3">1</math> <number extend="$m3.value" name="r3"/> <booleanInput name="i3" bindValueTo="$r3.fixLocation"/>
    <point name="P4">(1,2)</point> <list extend="$P4.xs" name="r4"/> <booleanInput name="i4" bindValueTo="$r4.fixLocation"/>
    <polygon name="g5" vertices="(1,2) (3,4) (5,6)"/> <list extend="$g5.vertices" name="r5"/> <booleanInput name="i5" bindValueTo="$r5.fixLocation"/>
    <point name="P6">(1,2)</point> <math extend="$P6.x" name="s6"/> <math extend="$s6" name="r6"/> <booleanInput name="i6" bindValueTo="$r6.fixLocation"/>
    <list type="math" name="l7">1 2</list> <math extend="$l7[1]" name="r7"/> <booleanInput name="i7" bindValueTo="$r7.fixLocation"/>
    <list type="point" name="l8">(1,2) (3,4)</list> <point extend="$l8[1]" name="r8"/> <booleanInput name="i8" bindValueTo="$r8.fixLocation"/>
    <p name="v1">$m1.fixLocation $r1.fixLocation</p><p name="v2">$P2.fixLocation $r2.fixLocation</p><p name="v3">$m3.fixLocation $r3.fixLocation</p><p name="v4">$P4.fixLocation $r4.fixLocation</p><p name="v5">$g5.fixLocation $r5.fixLocation</p><p name="v6">$P6.fixLocation $s6.fixLocation $r6.fixLocation</p><p name="v7">$l7.fixLocation $r7.fixLocation</p><p name="v8">$l8.fixLocation $r8.fixLocation</p><booleanInput name="free"/>
expect:
    showsOf:
        - { name: v1, shows: "false false" }
        - { name: v2, shows: "false false" }
        - { name: v3, shows: "false false" }
        - { name: v4, shows: "false false" }
        - { name: v5, shows: "false false" }
        - { name: v6, shows: "false false false" }
        - { name: v7, shows: "false false" }
        - { name: v8, shows: "false false" }
steps:
    - { do: setBoolean, name: i1, value: true, expect: { showsOf: [{ name: v1, shows: "false false" }, { name: i1, shows: "[false]" }] } }
    - { do: setBoolean, name: i2, value: true, expect: { showsOf: [{ name: v2, shows: "false false" }, { name: i2, shows: "[false]" }] } }
    - { do: setBoolean, name: i3, value: true, expect: { showsOf: [{ name: v3, shows: "false false" }, { name: i3, shows: "[false]" }] } }
    - { do: setBoolean, name: i4, value: true, expect: { showsOf: [{ name: v4, shows: "false false" }, { name: i4, shows: "[false]" }] } }
    - { do: setBoolean, name: i5, value: true, expect: { showsOf: [{ name: v5, shows: "false false" }, { name: i5, shows: "[false]" }] } }
    - { do: setBoolean, name: i6, value: true, expect: { showsOf: [{ name: v6, shows: "false false false" }, { name: i6, shows: "[false]" }] } }
    - { do: setBoolean, name: i7, value: true, expect: { showsOf: [{ name: v7, shows: "false false" }, { name: i7, shows: "[false]" }] } }
    - { do: setBoolean, name: i8, value: true, expect: { showsOf: [{ name: v8, shows: "false false" }, { name: i8, shows: "[false]" }] } }
    - { do: setBoolean, name: free, value: true, expect: { showsOf: [{ name: free, shows: "[true]" }] } }
```

```yaml case
name: a change to a math's fixed leaves its extend in a fixed paragraph fixed, one shown after it too, through a reload
principle: INHERITANCE-1.6
doenetML: |
    <math name="m">y</math> <booleanInput name="bm" bindValueTo="$m.fixed"/> <booleanInput name="show"/>
    <p fixed name="e"><math extend="$m" name="early"/> $early.fixed</p>
    <section name="w"><conditionalContent condition="$show"><p fixed><math extend="$m" name="late"/> $late.fixed</p></conditionalContent></section>
    <p name="p">$m.fixed</p>
expect: { showsOf: [{ name: p, shows: "false" }, { name: e, shows: "y true" }, { name: w, shows: "" }] }
steps:
    - { do: setBoolean, name: bm, value: true, expect: { showsOf: [{ name: p, shows: "true" }, { name: e, shows: "y true" }] } }
    - { do: setBoolean, name: bm, value: false, expect: { showsOf: [{ name: p, shows: "false" }, { name: e, shows: "y true" }] } }
    - { do: setBoolean, name: show, value: true, expect: { showsOf: [{ name: p, shows: "false" }, { name: e, shows: "y true" }, { name: w, shows: "y true" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "false" }, { name: e, shows: "y true" }, { name: w, shows: "y true" }] } }
```

```yaml case
name: a change to the fixed of a math in a section or in the section's extend changes both, and a copyWithState made after it has it, through a reload
principle: COPIES-1.2
doenetML: |
    <section name="s"><math name="x">y</math></section> <section extend="$s" fixed="false" name="s2"/>
    <booleanInput name="bx" bindValueTo="$s2.x.fixed"/> <booleanInput name="bs" bindValueTo="$s.x.fixed"/> <booleanInput name="show"/>
    <section name="w"><conditionalContent condition="$show"><section copyWithState="$s" name="sc"/><p>$sc.x.fixed</p></conditionalContent></section>
    <p name="p">$s.x.fixed $s2.x.fixed</p>
expect: { showsOf: [{ name: p, shows: "false false" }] }
steps:
    - { do: setBoolean, name: bx, value: true, expect: { showsOf: [{ name: p, shows: "true true" }] } }
    - { do: setBoolean, name: bx, value: false, expect: { showsOf: [{ name: p, shows: "false false" }] } }
    - { do: setBoolean, name: bx, value: true, expect: { showsOf: [{ name: p, shows: "true true" }] } }
    - { do: setBoolean, name: bs, value: false, expect: { showsOf: [{ name: p, shows: "false false" }] } }
    - { do: setBoolean, name: bs, value: true, expect: { showsOf: [{ name: p, shows: "true true" }] } }
    - { do: setBoolean, name: show, value: true, expect: { showsOf: [{ name: p, shows: "true true" }, { name: w, shows: "y true" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "true true" }, { name: w, shows: "y true" }] } }
```

```yaml case
name: a boolean or an input made from the fixed or fixLocation of an entry of a list of maths reads the entry's source, and a change to it is refused
principle: LISTS-1.4
doenetML: |
    <booleanInput name="f"/> <setup><list type="math" name="l"><math fixed="$f">1</math><math>2</math></list></setup>
    <p><booleanInput name="i1">$l[1].fixed</booleanInput> <booleanInput name="i2">$l[2].fixed</booleanInput> <booleanInput name="b1" bindValueTo="$l[1].fixed"/> <booleanInput name="l1">$l[1].fixLocation</booleanInput></p>
    <p name="p"><boolean>$l[1].fixed</boolean> <boolean>$l[2].fixed</boolean> <boolean extend="$l[1].fixed"/> <boolean extend="$l[2].fixed"/> <boolean extend="$l[1].fixLocation"/>|$i1 $i2 $b1 $l1</p>
expect: { showsOf: [{ name: p, shows: "false false false false false|false false false false" }] }
steps:
    - { do: setBoolean, name: f, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: i1, value: false, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: b1, value: false, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: i2, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: l1, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: f, value: false, expect: { showsOf: [{ name: p, shows: "false false false false false|false false false false" }] } }
```

```yaml case
name: a boolean or an input made from the fixed or fixLocation of an entry of a list of numbers reads the entry's source, and a change to it is refused
principle: LISTS-1.4
doenetML: |
    <booleanInput name="f"/> <setup><list type="number" name="l"><number fixed="$f">1</number><number>2</number></list></setup>
    <p><booleanInput name="i1">$l[1].fixed</booleanInput> <booleanInput name="i2">$l[2].fixed</booleanInput> <booleanInput name="b1" bindValueTo="$l[1].fixed"/> <booleanInput name="l1">$l[1].fixLocation</booleanInput></p>
    <p name="p"><boolean>$l[1].fixed</boolean> <boolean>$l[2].fixed</boolean> <boolean extend="$l[1].fixed"/> <boolean extend="$l[2].fixed"/> <boolean extend="$l[1].fixLocation"/>|$i1 $i2 $b1 $l1</p>
expect: { showsOf: [{ name: p, shows: "false false false false false|false false false false" }] }
steps:
    - { do: setBoolean, name: f, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: i1, value: false, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: b1, value: false, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: i2, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: l1, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: f, value: false, expect: { showsOf: [{ name: p, shows: "false false false false false|false false false false" }] } }
```

```yaml case
name: a boolean or an input made from the fixed or fixLocation of an entry of a list of texts reads the entry's source, and a change to it is refused
principle: LISTS-1.4
doenetML: |
    <booleanInput name="f"/> <setup><list type="text" name="l"><text fixed="$f">a</text><text>b</text></list></setup>
    <p><booleanInput name="i1">$l[1].fixed</booleanInput> <booleanInput name="i2">$l[2].fixed</booleanInput> <booleanInput name="b1" bindValueTo="$l[1].fixed"/> <booleanInput name="l1">$l[1].fixLocation</booleanInput></p>
    <p name="p"><boolean>$l[1].fixed</boolean> <boolean>$l[2].fixed</boolean> <boolean extend="$l[1].fixed"/> <boolean extend="$l[2].fixed"/> <boolean extend="$l[1].fixLocation"/>|$i1 $i2 $b1 $l1</p>
expect: { showsOf: [{ name: p, shows: "false false false false false|false false false false" }] }
steps:
    - { do: setBoolean, name: f, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: i1, value: false, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: b1, value: false, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: i2, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: l1, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: f, value: false, expect: { showsOf: [{ name: p, shows: "false false false false false|false false false false" }] } }
```

```yaml case
name: a boolean or an input made from the fixed or fixLocation of an entry of a list of booleans reads the entry's source, and a change to it is refused
principle: LISTS-1.4
doenetML: |
    <booleanInput name="f"/> <setup><list type="boolean" name="l"><boolean fixed="$f">true</boolean><boolean>false</boolean></list></setup>
    <p><booleanInput name="i1">$l[1].fixed</booleanInput> <booleanInput name="i2">$l[2].fixed</booleanInput> <booleanInput name="b1" bindValueTo="$l[1].fixed"/> <booleanInput name="l1">$l[1].fixLocation</booleanInput></p>
    <p name="p"><boolean>$l[1].fixed</boolean> <boolean>$l[2].fixed</boolean> <boolean extend="$l[1].fixed"/> <boolean extend="$l[2].fixed"/> <boolean extend="$l[1].fixLocation"/>|$i1 $i2 $b1 $l1</p>
expect: { showsOf: [{ name: p, shows: "false false false false false|false false false false" }] }
steps:
    - { do: setBoolean, name: f, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: i1, value: false, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: b1, value: false, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: i2, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: l1, value: true, expect: { showsOf: [{ name: p, shows: "true false true false false|true false true false" }] } }
    - { do: setBoolean, name: f, value: false, expect: { showsOf: [{ name: p, shows: "false false false false false|false false false false" }] } }
```

---

## Tier 3

- **Which properties take a change at all is the tag's.** A curve's `parMin` and `parMax` and a
  line's `slope` take none in the JavaScript core, whatever their attribute is written as
  (`parMin="-2"`, `parMin="$a"`, `parMin="$a-4"`). That is the property's limit, not the
  expression's.
- **Which attributes are held as expressions,** and which keep a component of their own, is the
  JavaScript core's choice (`EXPRESSION_ATTRIBUTES` in
  `packages/doenetml-worker-javascript/src/utils/dast/expressionAttributes.ts`, chosen by measuring
  fixtures). Authors see the same values either way.
