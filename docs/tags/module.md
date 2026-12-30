# `<module>`

What a `<module>` does: it is a group of content written once and used again by copying it, with
attributes of its own, declared in its `<moduleAttributes>`, that each copy may set. This is a tag
spec ([README](README.md)): each statement has an id from what it says, `module.attributes`,
`module.types` or `module.undeclared`, and under it the cases that check it, run on the JavaScript
core and the cells core. An input shows as its value in brackets (`[2]`), as do the module's own
paragraphs in these cases, which print their attributes as `[$n $b]`.

What a module shares with other tags is stated by the principles, and their cases are not repeated
here:
- a `<module>`'s declared attributes are parameters: a copy sets them, and an extend can't, which
  is an error (PLACEMENT-1.3, COPIES-1.12);
- a supplied value replaces the default's whole value and keeps the default's other attributes, a
  reference in a supplied value resolves where the copy is written, a boolean written with no value
  is true, a boolean or a number written empty is read as not written, with a warning, and each copy
  makes its own random choices where `copyWithState` keeps the source's (PLACEMENT-1.3);
- a module attribute that names itself is an error (NAMES-1.5);
- `rendered` is an attribute it doesn't have, as on a `<group>`, unless it declares one
  (PLACEMENT-1.2, DIAGNOSTICS-2.8);
- a `<group>` made from a module, by `extend`, `copy` or `copyWithState`, is an error at load: write
  `<module extend="$m"/>`, or `<group>$m</group>` (REFERENCES-2.2).

## Attributes

### module.attributes: each copy shows the module with its own attributes, the defaults where it sets none

**Statement.** A `<module>` shows its content where it is written, with each declared attribute it
writes, and the declared default for the rest; one written in a `<setup>` shows nothing there. Each
`<module copy>` shows the content again, with each declared attribute it writes, literally or as a
reference, and its source's value for the rest: the default, the value written on the definition,
or, for a copy of a copy, the earlier copy's. A value given by a reference changes as what it names
changes. Copies are independent of each other: an input in one copy is not the input in another.
`$c.n` reads a copy's attribute `n`, and where the module declares no `n` and holds one component,
that component's property (LISTS-2.4). `$c` shows the copy again, as a reference to any group does
(REFERENCES-1.2, REFERENCES-1.3). A component declared with the name of one of `<module>`'s own
attributes (such as `disabled`, `asList`, `isResponse`) is a warning at the declaration: the
built-in attribute wins, and the declared component keeps its default whatever a copy writes; the
warning is given whether or not anything writes the name.

```yaml case
name: a copy shows the defaults, or the values it sets
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><module copy="$m"/><module copy="$m" n="3" b="true"/>
expect: { shows: "[1 false] [3 true]" }
```

```yaml case
name: a value given by a reference changes with it
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><mathInput name="mi" prefill="2"/><module copy="$m" n="$mi"/>
expect: { shows: "[2] [2 false]", diagnostics: [{ level: info, marks: 'n="$mi"' }] }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { shows: "[7] [7 false]" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "n=\"$mi\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "n=\"$mi\""'
```

```yaml case
name: copies are independent of each other
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><mathInput name="mi" prefill="$n"/><p>[$mi]</p></module></setup><module name="c1" copy="$m"/><module name="c2" copy="$m" n="2"/>
expect: { shows: "[1] [1] [2] [2]" }
steps:
    - { do: typeMath, name: c1.mi, value: "9", expect: { shows: "[9] [9] [2] [2]" } }
```

```yaml case
name: an attribute written on the definition replaces the default, for its copies too
doenetML: <module name="g" xmin="5"><moduleAttributes><number name="xmin">-10</number></moduleAttributes><p>[$xmin]</p></module><module copy="$g"/>
expect: { shows: "[5] [5]" }
```

```yaml case
name: a copy of a copy keeps the earlier copy's attributes, or overrides them
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><number name="k">2</number></moduleAttributes><p>[$n $k]</p></module></setup><module name="c" copy="$m" n="3"/><module name="d" copy="$c" k="4"/><module copy="$d" n="5"/>
expect: { shows: "[3 2] [3 4] [5 4]" }
```

```yaml case
name: a copy of an extend of a module, or of an extend of a copy, takes its own attributes
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>[$n] <number>$n+1</number></p></module></setup><module name="c" copy="$m" n="4"/><module name="d" extend="$m"/><module copy="$d" n="3"/><module name="e" extend="$c"/><module copy="$e" n="6"/><module copyWithState="$e" n="7"/><module copy="$e"/>
expect: { shows: "[4] 5 [1] 2 [3] 4 [4] 5 [6] 7 [7] 8 [4] 5" }
```

```yaml case
name: a copy's attributes are read through its name
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><module name="c" copy="$m" n="4"/><p>{$c.n} {$c.b}</p>
expect: { shows: "[4 false] {4} {false}" }
```

```yaml case
name: a declared disabled is a warning, and keeps its default
doenetML: <module name="m"><moduleAttributes><boolean name="disabled">true</boolean></moduleAttributes><p>[$disabled]</p></module><module copy="$m" disabled="false"/>
expect:
    shows: "[true] [true]"
    diagnostics:
        - { level: warning, marks: <boolean name="disabled">true</boolean> }
```

```yaml case
name: a declared isResponse is a warning too, and keeps its default
doenetML: <module name="m"><moduleAttributes><text name="isResponse">d</text></moduleAttributes><p>[$isResponse]</p></module><module copy="$m" isResponse="x"/>
expect:
    shows: "[d] [d]"
    diagnostics:
        - { level: warning, marks: <text name="isResponse">d</text> }
```

```yaml case
name: a declared built-in name is a warning even when nothing writes it
doenetML: <module name="m"><moduleAttributes><boolean name="disabled">true</boolean></moduleAttributes><p>[$disabled]</p></module><module copy="$m"/>
expect:
    shows: "[true] [true]"
    diagnostics:
        - { level: warning, marks: <boolean name="disabled">true</boolean> }
expectedFailures:
    js:
        ref: "#4256"
        reason: "no warning when nothing writes the name"
        fails:
            - 'after the load: no warning at "<boolean name=\"disabled\">true</boolean>"'
```

```yaml case
name: a copy written in a setup is shown by a reference, and its attribute read
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>[$n]</p></module><module name="c" copy="$m" n="3"/></setup><p>{$c.n}</p>$c
expect: { shows: "{3} [3]" }
```

```yaml case
name: a copy inside a module passes its own attribute on
doenetML: <setup><module name="inner"><moduleAttributes><number name="x">0</number></moduleAttributes><p>[$x]</p></module><module name="outer"><moduleAttributes><number name="u">1</number></moduleAttributes><p>[$u]</p><module copy="$inner" x="$u+1"/></module></setup><module copy="$outer" u="5"/>
expect: { shows: "[5] [6]" }
```

```yaml case
principle: NAMES-1.2
name: a module's attribute is read from outside it, by its name and through the module's
doenetML: <module name="m"><moduleAttributes><text name="item">who?</text></moduleAttributes><p>Hello $item!</p></module><p>Hello $item!</p><p>Hello $m.item!</p><textInput name="ti" prefill="animal"/><module copy="$m" item="$ti"/>
expect: { shows: "Hello who?! Hello who?! Hello who?! [animal] Hello animal!" }
steps:
    - do: typeText
      name: ti
      value: rock
      expect: { shows: "Hello who?! Hello who?! Hello who?! [rock] Hello rock!" }
```

```yaml case
principle: COPIES-1.7
name: a point in a module and in a copy takes typing and drags on its own, the copy's writing to what it was given
doenetML: <module name="m"><moduleAttributes><math name="x">3</math><math name="y">5</math></moduleAttributes><graph><point name="p" x="$x" y="$y"/></graph><mathInput name="x2">$p.x</mathInput></module><mathInput name="px" prefill="7"/><mathInput name="py" prefill="-7"/><module name="m2" copy="$m" x="$px" y="$py"/>
expect:
    shows: "[graph] [3] [7] [-7] [graph] [7]"
    renders: { m.p: { coords: [3, 5] }, m2.p: { coords: [7, -7] } }
    diagnostics:
        - { level: info, marks: 'x="$px"' }
        - { level: info, marks: 'y="$py"' }
steps:
    - do: typeMath
      name: m.x2
      value: "-6"
      expect:
          shows: "[graph] [-6] [7] [-7] [graph] [7]"
          renders: { m.p: { coords: [-6, 5] }, m2.p: { coords: [7, -7] } }
    - do: typeMath
      name: px
      value: "1"
      expect:
          shows: "[graph] [-6] [1] [-7] [graph] [1]"
          renders: { m.p: { coords: [-6, 5] }, m2.p: { coords: [1, -7] } }
    - do: typeMath
      name: py
      value: "2"
      expect:
          shows: "[graph] [-6] [1] [2] [graph] [1]"
          renders: { m.p: { coords: [-6, 5] }, m2.p: { coords: [1, 2] } }
    - do: typeMath
      name: m2.x2
      value: "-3"
      expect:
          shows: "[graph] [-6] [-3] [2] [graph] [-3]"
          renders: { m.p: { coords: [-6, 5] }, m2.p: { coords: [-3, 2] } }
    - do: drag
      name: m.p
      to: [-8, 9]
      expect:
          shows: "[graph] [-8] [-3] [2] [graph] [-3]"
          renders: { m.p: { coords: [-8, 9] }, m2.p: { coords: [-3, 2] } }
    - do: drag
      name: m2.p
      to: [6, -10]
      expect:
          shows: "[graph] [-8] [6] [-10] [graph] [6]"
          renders: { m.p: { coords: [-8, 9] }, m2.p: { coords: [6, -10] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "x=\"$px\""'
            - 'no info at "y=\"$py\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "x=\"$px\""'
            - 'no info at "y=\"$py\""'
```

```yaml case
principle: ATTRIBUTES-1.2
name: a graph's size and aspectRatio given by a copy follow their inputs
doenetML: <module name="m"><moduleAttributes><text name="size">medium</text><number name="aspectRatio">1</number></moduleAttributes><graph name="g" size="$size" aspectRatio="$aspectRatio"/></module><textInput name="s" prefill="small"/><mathInput name="ar" prefill="1/2"/><module name="m2" copy="$m" size="$s" aspectRatio="$ar"/>
expect:
    renders: { m.g: { width: 425px, aspectRatio: 1 }, m2.g: { width: 255px, aspectRatio: 0.5 } }
    diagnostics:
        - { level: info, marks: 'aspectRatio="$ar"' }
steps:
    - do: typeText
      name: s
      value: large
      expect:
          renders: { m.g: { width: 425px, aspectRatio: 1 }, m2.g: { width: 595px, aspectRatio: 0.5 } }
    - do: typeMath
      name: ar
      value: "3/2"
      expect:
          renders: { m.g: { width: 425px, aspectRatio: 1 }, m2.g: { width: 595px, aspectRatio: 1.5 } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "aspectRatio=\"$ar\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "aspectRatio=\"$ar\""'
```

```yaml case
principle: PLACEMENT-1.3
name: a point given by a reference to a point follows it as it is dragged
doenetML: <module name="m"><moduleAttributes><point name="P">(1,2)</point></moduleAttributes><p>$P</p></module><graph><point name="Q">(5,6)</point></graph><module copy="$m" P="$Q"/>
expect: { shows: "(1, 2) [graph] (5, 6)" }
steps:
    - do: drag
      name: Q
      to: [7, 8]
      expect: { shows: "(1, 2) [graph] (7, 8)" }
```

```yaml case
name: declared displayDigits and displayDecimals are set one at a time
doenetML: <setup><module name="m"><moduleAttributes><integer name="displayDigits">7</integer><integer name="displayDecimals">3</integer></moduleAttributes><p>[$displayDigits $displayDecimals]</p></module></setup><module name="c" copy="$m" displayDigits="4"/><module copy="$c" displayDecimals="1"/>
expect: { shows: "[4 3] [4 1]" }
```

```yaml case
principle: PLACEMENT-1.3
name: a copy of a copy that writes a number empty keeps the earlier copy's value, with a warning
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><number name="k">2</number></moduleAttributes><p>[$n $k]</p></module></setup><module name="c" copy="$m" n="3"/><module copy="$c" n=""/>
expect:
    shows: "[3 2] [3 2]"
    diagnostics:
        - { level: warning, marks: n="" }
expectedFailures:
    js:
        ref: "#2013"
        reason: "the empty number is NaN, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "n=\"\""'
```

```yaml case
principle: point.attraction
name: each copy's answer has its own response and credit, its point attracted to the goal the copy gives
doenetML: |
    <setup><module name="mod"><moduleAttributes><math name="goalx">3</math><math name="goaly">4</math><math name="initialx">0</math><math name="initialy">0</math></moduleAttributes><graph><point name="G" x="$goalx" y="$goaly" hide/><point name="P" x="$initialx" y="$initialy"><attractTo>$G</attractTo></point></graph><answer name="ans"><award referencesAreResponses="$P"><when>$P = ($goalx, $goaly)</when></award></answer></module></setup>
    <module copy="$mod" name="m1"/><p>$m1.ans.submittedResponse $m1.ans.creditAchieved</p>
    <math name="xb">7</math><math name="yb">-5</math>
    <module copy="$mod" name="m2" goalx="$xb" goaly="$yb" initialx="-3" initialy="3"/><p>$m2.ans.submittedResponse $m2.ans.creditAchieved</p>
expect:
    shows: "[graph] [answer] ＿ 0 7 -5 [graph] [answer] ＿ 0"
    renders: { m1.P: { coords: [0, 0] }, m2.P: { coords: [-3, 3] } }
steps:
    - { do: submit, name: m1.ans, expect: {} }
    - do: submit
      name: m2.ans
      expect: { shows: "[graph] [answer] (0, 0) 0 7 -5 [graph] [answer] (-3, 3) 0" }
    - do: drag
      name: m1.P
      to: [3.2, 3.9]
      expect: { renders: { m1.P: { coords: [3, 4] } } }
    - do: drag
      name: m2.P
      to: [7.2, -4.9]
      expect: { renders: { m2.P: { coords: [7, -5] } } }
    - { do: submit, name: m1.ans, expect: {} }
    - do: submit
      name: m2.ans
      expect: { shows: "[graph] [answer] (3, 4) 1 7 -5 [graph] [answer] (7, -5) 1" }
```

```yaml case
principle: [COPIES-1.1, REFERENCES-1.4]
name: a copy of a module and an extend of that copy drag together, apart from the module
doenetML: <module name="m1"><point y="1" name="p"/></module><module name="m2" copy="$m1"/><module extend="$m2" name="m3"/>
expect: { shows: "(0, 1) (0, 1) (0, 1)" }
steps:
    - do: drag
      name: m1.p
      to: [2, 3]
      expect: { shows: "(2, 3) (0, 1) (0, 1)" }
    - do: drag
      name: m2.p
      to: [4, 5]
      expect: { shows: "(2, 3) (4, 5) (4, 5)" }
    - do: drag
      name: m3.p
      to: [6, 7]
      expect: { shows: "(2, 3) (6, 7) (6, 7)" }
```

```yaml case
principle: REFERENCES-1.10
name: a module with one child and no moduleAttributes is shown by an extend, a reference and a copy
doenetML: <module name="m"><text name="t">hi</text></module><p><module extend="$m"/></p><p>$m</p><p><module copy="$m"/></p><p><module extend="$m" name="e"/></p><p><text extend="$e.t"/></p><p><module copy="$m" name="c"/> <module extend="$c" name="ec"/></p><p>$ec.t</p>
expect: { shows: "hi hi hi hi hi hi hi hi hi" }
```

```yaml case
principle: PLACEMENT-1.3
name: attributes named constructor and toString are set by a copy, and an extend setting them is an error for each
doenetML: <module name="m"><moduleAttributes><text name="constructor">c0</text><text name="toString">t0</text></moduleAttributes><p>$constructor $toString</p></module><module copy="$m" constructor="c1" toString="t1"/><module extend="$m" constructor="c1" toString="t1"/>
expect:
    shows: "c0 t0 c1 t1 ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: <module extend="$m" constructor="c1" toString="t1"/>, quotes: [constructor], code: doenet-e0060 }
        - { level: error, marks: <module extend="$m" constructor="c1" toString="t1"/>, quotes: [toString], code: doenet-e0060 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "one error box for the two errors of a tag that isn't made"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3075"
        reason: "one error box for the two errors of a tag that isn't made"
        fails:
            - "after the load: shows"
```

```yaml case
principle: PLACEMENT-1.3
name: an attribute named link is set by a copy, and an extend setting it is an error
doenetML: <module name="m"><moduleAttributes><text name="link">default</text></moduleAttributes><p>$link</p></module><module copy="$m" link="custom"/><p><module extend="$m" link="custom"/></p>
expect:
    shows: "default custom ⟦⟧"
    diagnostics:
        - { level: error, marks: <module extend="$m" link="custom"/>, code: doenet-e0060 }
```

```yaml case
principle: [COPIES-1.7, SAVING-2.3]
name: a drag of a module copy's point in each iteration writes to that iteration's copy and to a shared number, through a reload
doenetML: <module name="p"><moduleAttributes><point name="vertex">(0,0)</point></moduleAttributes><point name="vertex2" extend="$vertex"/></module><number name="y">3</number><mathInput name="n" prefill="1"/><graph><repeatForSequence length="$n" valueName="v" name="r"><setup><number copy="$v" name="v2"/></setup><module copy="$p" vertex="($v2,$y)" name="p2"/></repeatForSequence></graph>
expect:
    renders: { "r[1].p2.vertex2": { coords: [1, 3] } }
    diagnostics:
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect:
          renders: { "r[1].p2.vertex2": { coords: [1, 3] }, "r[2].p2.vertex2": { coords: [2, 3] } }
    - do: drag
      name: r[1].p2.vertex2
      to: [5, 7]
      expect:
          renders: { "r[1].p2.vertex2": { coords: [5, 7] }, "r[2].p2.vertex2": { coords: [2, 7] } }
    - do: drag
      name: r[2].p2.vertex2
      to: [9, -3]
      expect:
          shows: "(0, 0) -3 [2] [graph]"
          renders: { "r[1].p2.vertex2": { coords: [5, -3] }, "r[2].p2.vertex2": { coords: [9, -3] } }
    - do: reload
      expect:
          shows: "(0, 0) -3 [2] [graph]"
          renders: { "r[1].p2.vertex2": { coords: [5, -3] }, "r[2].p2.vertex2": { coords: [9, -3] } }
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
name: an attribute with the name blink is set by a copy that writes it
principle: COPIES-1.12
doenetML: |
    <module name="m"><moduleAttributes><text name="blink">default</text></moduleAttributes><p>$blink</p></module><module copy="$m" blink="custom"/>
expect: { shows: "default custom" }
```

```yaml case
name: a declared asList is one warning at the declaration, written on the definition and on a copy, and keeps its default
doenetML: |
    <module name="n" asList="false"><moduleAttributes><text name="asList">d</text></moduleAttributes><p name="p">$asList</p></module>
    <module name="c" copy="$n" asList="true"/>
expect:
    showsOf: [{ name: n.p, shows: "d" }, { name: c.p, shows: "d" }]
    diagnostics:
        - { level: warning, marks: '<text name="asList">d</text>', code: doenet-w0075 }
expectedFailures:
    cells:
        ref: "#5076"
        reason: "asList itself is taken for an attribute a module doesn't have, an error at each"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "asList=\"false\""'
            - 'after the load: unexpected error doenet-e0004 at "asList=\"true\""'
```

```yaml case
name: a declared asList or isResponse written on the definition, a copy or an extend is one warning at the declaration, and keeps its default
doenetML: |
    <module name="n" isResponse="false"><moduleAttributes><text name="isResponse">d</text></moduleAttributes><p name="p">$isResponse</p></module>
    <module name="m"><moduleAttributes><text name="asList">d</text></moduleAttributes><p name="p">$asList</p></module>
    <module name="e" extend="$m" asList="false"/>
expect:
    showsOf: [{ name: n.p, shows: d }, { name: m.p, shows: d }, { name: e.p, shows: d }]
    diagnostics:
        - { level: warning, marks: '<text name="isResponse">d</text>' }
        - { level: warning, marks: '<text name="asList">d</text>' }
expectedFailures:
    js:
        ref: "#4256"
        reason: "no warning when only an extend writes the name"
        fails:
            - 'after the load: no warning at "<text name=\"asList\">d</text>"'
    cells:
        ref: "#5076"
        reason: "asList itself is taken for an attribute a module doesn't have, an error at it"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "asList=\"false\""'
```

```yaml case
name: a copy of one module inside another, given a sum of the outer module's attributes, takes drags on its own, and writes to the one that isn't fixed
principle: [COPIES-1.7, INTERACTION-2.2]
doenetML: |
    <module name="m"><moduleAttributes><math name="x">3</math><math name="y">5</math></moduleAttributes><graph><point name="p" x="$x" y="$y"/></graph></module>
    <module name="n"><moduleAttributes><math name="u">1</math><math name="v">-2</math></moduleAttributes><graph><point name="q" x="$u" y="$v"/></graph><math name="vfixed" fixed hide>$v</math><module name="m2" copy="$m" x="$u+$vfixed" y="9"/></module>
    <mathInput name="px" prefill="7"/><mathInput name="py" prefill="-7"/><module name="n2" copy="$n" u="$px" v="$py"/>
expect:
    renders: { m.p: { coords: [3, 5] }, n.q: { coords: [1, -2] }, n.m2.p: { coords: [-1, 9] }, n2.q: { coords: [7, -7] }, n2.m2.p: { coords: [0, 9] } }
    diagnostics:
        - { level: info, marks: 'u="$px"' }
        - { level: info, marks: 'v="$py"' }
steps:
    - do: drag
      name: n.m2.p
      to: [-5, -7]
      expect: { renders: { m.p: { coords: [3, 5] }, n.q: { coords: [-3, -2] }, n.m2.p: { coords: [-5, -7] }, n2.q: { coords: [7, -7] }, n2.m2.p: { coords: [0, 9] } } }
    - do: drag
      name: n2.q
      to: [4, 5]
      expect: { renders: { n.q: { coords: [-3, -2] }, n2.q: { coords: [4, 5] }, n2.m2.p: { coords: [9, 9] } } }
    - do: drag
      name: n2.m2.p
      to: [-5, -6]
      expect: { showsOf: [{ name: px, shows: "[-10]" }, { name: py, shows: "[5]" }], renders: { m.p: { coords: [3, 5] }, n.m2.p: { coords: [-5, -7] }, n2.q: { coords: [-10, 5] }, n2.m2.p: { coords: [-5, -6] } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "u=\"$px\""'
            - 'no info at "v=\"$py\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "u=\"$px\""'
            - 'no info at "v=\"$py\""'
```

## Types

### module.types: a supplied value is read as the declared attribute's type

**Statement.** A value a copy supplies is read as a built-in attribute of the declared component's
type (PLACEMENT-1.3, ATTRIBUTES-1.1):
- a `<boolean>` is `true` or `false`, written with no value (`b`) `true`, or given by a reference;
  written empty (`b=""`) it is read as not written, with a warning (PLACEMENT-1.3, which has the
  cases);
- a `<number>` is a number, or an expression that reads as one (`n="$a+1"`); text that isn't one is
  an error at the attribute, with an error box, and the module is made as if the attribute weren't
  written (DIAGNOSTICS-2.8, DIAGNOSTICS-1.2), as is one written with no value (`n`,
  ATTRIBUTES-1.1); written empty (`n=""`) it is read as not written, with a warning at the attribute
  (PLACEMENT-1.3, which has the cases);
- a `<text>` is the text written, with no value (`t`) an error as for a number, and written empty
  (`t=""`) the empty text, with no diagnostic, since an empty text is a value (VALUES-2.4);
- a list, `<list>`, `<list type="number">` or the deprecated `<numberList>` (a warning where it is
  declared), is the list written, which replaces the default, and written empty is the empty list,
  with no diagnostic, since the module can't know whether its content has a use for one;
- a `<label>` is the label's text.

Any other type that takes one value (a `<math>`, a `<point>`) written empty is read as not written,
with a warning, as a number is (PLACEMENT-1.3); no case checks one. What a `<label>` written empty
gives is open: it is text-like, but no decision covers it.

```yaml case
name: a boolean is as written, or from a reference
doenetML: <setup><module name="m"><moduleAttributes><boolean name="b">false</boolean></moduleAttributes><p>[$b]</p></module></setup><booleanInput name="bi"/><module copy="$m" b="true"/><module copy="$m" b="$bi"/>
expect: { shows: "[false] [true] [false]" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] [true] [true]" } }
```

```yaml case
name: a number may be an expression that reads as one, and follows its references
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number></moduleAttributes><p>[$n]</p></module></setup><mathInput name="a" prefill="2"/><module copy="$m" n="$a+1"/>
expect: { shows: "[2] [3]", diagnostics: [{ level: info, marks: 'n="$a+1"' }] }
steps:
    - { do: typeMath, name: a, value: "5", expect: { shows: "[5] [6]" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "n=\"$a+1\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "n=\"$a+1\""'
```

```yaml case
name: a text written empty is the empty text
doenetML: <setup><module name="m"><moduleAttributes><text name="t">d</text></moduleAttributes><p>[$t]</p></module></setup><module copy="$m" t=""/>
expect: { shows: "[]" }
```

```yaml case
name: a number that isn't one is an error, and the default is kept
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><module copy="$m" n="abc"/>
expect:
    shows: "[1 false] ⟦⟧"
    diagnostics:
        - { level: error, marks: n="abc" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the number is NaN, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "n=\"abc\""'
```

```yaml case
name: a list replaces the default, and is read through the copy
doenetML: <setup><module name="m"><moduleAttributes><list type="number" name="vals">1 2</list></moduleAttributes><p>[$vals]</p></module></setup><module name="c" copy="$m" vals="3 4 5"/><p>{$c.vals} {$c.vals[2]}</p>
expect: { shows: "[3, 4, 5] {3, 4, 5} {4}" }
```

```yaml case
name: a list written empty is the empty list
doenetML: <setup><module name="m"><moduleAttributes><list type="number" name="vals">1 2</list></moduleAttributes><p>[$vals]</p></module></setup><module copy="$m" vals=""/>
expect: { shows: "[]" }
```

```yaml case
name: a text list and a numberList replace their defaults too
doenetML: <setup><module name="m"><moduleAttributes><numberList name="nl">1 2</numberList><list name="l">a b</list></moduleAttributes><p>[$nl] [$l]</p></module></setup><module copy="$m" nl="7" l="z"/>
expect:
    shows: "[7] [z]"
    diagnostics:
        - { level: warning, marks: <numberList name="nl">1 2</numberList> }
```

```yaml case
name: a label is the label's text, and is read through the copy
doenetML: <setup><module name="m"><moduleAttributes><label name="lab">Default</label></moduleAttributes><p>[$lab]</p></module></setup><module copy="$m"/><module name="c" copy="$m" lab="New one"/><p>{$c.lab}</p>
expect: { shows: "[Default] [New one] {New one}" }
```

```yaml case
name: a label follows a reference in what it is given, in a copy of a copy, in a copied section and in a repeat, and a title or a label written empty is empty
doenetML: |
    <setup>
      <module name="m"><moduleAttributes><label name="lab">Def</label></moduleAttributes><p>[$lab]</p></module>
      <module name="mt"><moduleAttributes><title name="t">Def</title></moduleAttributes><p>[$t]</p></module>
    </setup>
    <textInput name="ti">q</textInput>
    <section name="s"><module name="c" copy="$m" lab="w $ti"/></section>
    <section name="u" copy="$s"/>
    <module name="d" copy="$c"/><module copy="$c" lab="Own"/>
    <repeat for="5 6" valueName="v"><module copy="$m" lab="n$v"/></repeat>
    <module copy="$m" lab=""/><module copy="$mt" t="T"/><module copy="$mt" t=""/>
    <p>$u.c.lab, $d.lab</p>
expect:
    shows: "[q] [w q] [w q] [w q] [Own] [n5] [n6] [] [T] [] w q, w q"
steps:
    - do: typeText
      name: ti
      value: z
      expect: { shows: "[z] [w z] [w z] [w z] [Own] [n5] [n6] [] [T] [] w z, w z" }
```

## Undeclared attributes

### module.undeclared: an attribute the module doesn't declare is an error

**Statement.** An attribute a `<module>` copy writes that the module doesn't declare is an error at
the attribute, and the copy is made as if it weren't written, with an error box after it
(DIAGNOSTICS-2.8, DIAGNOSTICS-1.2).

```yaml case
name: an undeclared attribute is an error at the attribute
doenetML: <setup><module name="m"><moduleAttributes><number name="n">1</number><boolean name="b">false</boolean></moduleAttributes><p>[$n $b]</p></module></setup><module copy="$m" bogus="1"/>
expect:
    shows: "[1 false] ⟦e0004⟧"
    diagnostics:
        - { level: error, marks: bogus="1", code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box"
        fails:
            - "after the load: shows"
```
