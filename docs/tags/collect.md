# `<collect>`

What a `<collect>` does on its own: the components it gathers (`from` and `componentType`), how it
follows its source as the document runs, `maxNumber`, what it gathers from inside something
hidden, a source made later, an extend of what holds it, and its diagnostics. This is a tag spec
([README](README.md)): each statement has an id from what it says, `collect.component-type`, and
under it the cases that check it, run on the JavaScript core and the cells core.

A collect is a collection, and what every collection does is stated by the principles, and
checked there, with collects among their cases; a statement here names the principle:

- its entries show where it is written, in order (PLACEMENT-1.1), separated by commas, or with
  nothing between them with `displayWithCommas="false"`, which was written `asList` (LISTS-1.1);
- a tag that reads it reads one child per entry, and a change written to an entry goes to the
  component it came from (LISTS-1.2); how the core builds it never shows (LISTS-2.2);
- it is many things: an index picks an entry, and `numItems`, its count, is its own property, as
  its `hide`, `fixed` and `disabled` are; a name or another property after it names nothing, with an
  error that suggests an index, and its attributes (`from`, `componentType`, `maxNumber`) are not
  properties (LISTS-1.3, LISTS-2.3);
- an entry stands for the component it came from: its value, its label, `fixed`, `draggable`, its
  style and its own `hide`; a collected input is an input, and a collected button does what its
  source does (LISTS-1.4, LISTS-2.6);
- an entry whose source is hidden is not drawn, but counts; the collect's own `hide` hides what it
  shows, and its `hide="false"` reveals nothing; its `fixed` and `styleNumber` fill in what an
  entry's source doesn't set (LISTS-1.5, LISTS-2.7, INHERITANCE-1.5);
- what is written inside a value component (a `<math>`, a `<number>`) is part of its value, and
  isn't collected (VALUES-1.5);
- `componentType` names a tag, written literally and matched exactly (TYPES-2.5, NAMES-1.1);
- a source that may not be there is an info at the collect, at load (DIAGNOSTICS-2.9).

A result reads as the principle cases do: `shows` is what the document shows, where a graph shows
as `[graph: ` the kinds it draws `]`, and an input its value in brackets. A collect written in a
`<p>` shows its entries there.

## Collecting

### collect.component-type: a collect gathers every component of its `componentType` inside `from`, in document order

**Statement.** `<collect from="$x" componentType="t"/>` gathers every component of the tag `t`, or of
a tag built on it, inside `x` at any depth, in document order: a collect of polygons gathers each
`<triangle>`, `<rectangle>`, `<regularPolygon>` and other tag built on `<polygon>`, as a polygon, so
an entry's properties are a polygon's (LISTS-2.8). It
finds what the tags inside `x` make as well as what is written there: an extend, the iterations of
a repeat, and the entries of another collect. When `x` is itself a list or a list operator, the
collect gathers its entries of the type (a list operator's results, VALUES-1.5), never the list or
the operator itself: `<collect from="$cum" componentType="cumulativeSum"/>` gathers nothing. It
doesn't gather what is inside a `<setup>` in `x`, which isn't shown. A component of any tag can be
collected: values, graphical objects, inputs, buttons and content such as a `<p>`, which is shown as
its source is, with what is hidden in it hidden. The type is the one a list's items have
(LISTS-2.5): an `<interval>` is a type of its own, not a math, so `componentType="math"` doesn't
gather it. Lists can't be gathered, as a collect of them would be a list of lists (LISTS-2.11):
`componentType="list"`, or one of the typed list tags (`mathList`, `numberList`, …), is an error at
the attribute. To gather the entries of the lists in `x`, name their type (`componentType="math"`).

```yaml case
name: points from two graphs, an extend among them, in document order
doenetML: |
    <div name="d">
      <graph><point name="p1">(-3,1)</point><point name="p2">(-7,5)</point></graph>
      <graph><point extend="$p1" name="p1a"/><point name="p3">(4,2)</point><point name="p4">($p2.y, $p2.x)</point></graph>
    </div>
    <p><collect componentType="point" from="$d" name="c"/></p>
expect:
    shows: "[graph: point, point] [graph: point, point, point] (-3, 1), (-7, 5), (-3, 1), (4, 2), (5, -7)"
    references:
        - { ref: "$c[3]", value: "(-3,1)" }
        - { ref: "$c[5]", value: "(5,-7)" }
```

```yaml case
name: a tag built on componentType is collected
doenetML: |
    <graph name="g"><triangle/><polygon vertices="(1,2) (3,4) (5,0)"/><point>(1,1)</point></graph>
    <graph><collect from="$g" componentType="polygon"/></graph>
expect:
    shows: "[graph: triangle, polygon, point] [graph: triangle, polygon]"
```

```yaml case
name: what is inside a setup in the source isn't collected
doenetML: |
    <div name="d"><setup><point>(1,2)</point></setup><point>(3,4)</point></div><p><collect from="$d" componentType="point"/></p>
expect:
    shows: "(3, 4) (3, 4)"
```

```yaml case
name: an interval is not a math, so a collect of maths leaves it out
doenetML: |
    <section name="s"><math>x+1</math><interval>(1,2)</interval></section>
    <p><collect componentType="math" from="$s"/></p>
    <p><collect componentType="interval" from="$s"/></p>
expect:
    shows: "x + 1 (1, 2) x + 1 (1, 2)"
expectedFailures:
    js:
        ref: "#3833"
        reason: "a collect of maths gathers the interval too"
        fails:
            - "after the load: shows"
```

```yaml case
name: a paragraph is collected as it is shown, what is hidden in it hidden
doenetML: |
    <section name="sec">
      <p name="p1">Hidden text: <text hide>secret</text></p>
      <p extend="$p1"/>
      <p hide name="p3">Hidden paragraph with hidden text: <text hide>top secret</text></p>
      <p extend="$p3"/>
    </section>
    <collect name="c1" componentType="p" from="$sec"/>
    <collect name="c2" componentType="p" from="$sec" hide="false"/>
expect:
    shows: "Hidden text: Hidden text: Hidden text: Hidden text: Hidden text: Hidden text:"
    references:
        - { ref: "$c1[3].hidden", value: true }
        - { ref: "$c1[4].hidden", value: true }
        - { ref: "$c2[3].hidden", value: true }
        - { ref: "$c2[4].hidden", value: true }
        - { ref: "$c2[3].text", value: "Hidden paragraph with hidden text: " }
        - { ref: "$c2[4].text", value: "Hidden paragraph with hidden text: " }
expectedFailures:
    js:
        ref: "#4360"
        reason: 'the collect with hide="false" shows the hidden paragraphs it gathers'
        fails:
            - "after the load: shows"
            - "after the load: $c2[3].hidden is"
            - "after the load: $c2[4].hidden is"
```

```yaml case
name: a collect finds the entries another collect gathered
doenetML: |
    <graph name="g1"><point>(1,0)</point><point>(2,0)</point></graph>
    <graph name="g2"><collect componentType="point" from="$g1"/></graph>
    <p><collect componentType="point" from="$g2"/></p>
expect:
    shows: "[graph: point, point] [graph: point, point] (1, 0), (2, 0)"
```

```yaml case
name: a collect of polygons gathers a triangle, a rectangle and a regular polygon as polygons
principle: LISTS-2.8
doenetML: |
    <graph name="g"><triangle vertices="(0,0) (1,0) (0,1)"/><rectangle width="4" height="2"/><regularPolygon numSides="5"/><polygon vertices="(1,2) (3,4) (5,0) (7,7)"/><point>(1,1)</point></graph>
    <graph><collect name="c" from="$g" componentType="polygon"/></graph>
    <p name="p">$c.numItems|$c[1].numVertices|$c[2].numVertices|$c[3].numVertices|$c[4].numVertices|$c[2].area|$c[4].vertices[1]</p>
expect: { showsOf: [{ name: p, shows: "4|3|4|5|4|8|(1,2)" }] }
```

```yaml case
name: a collect of lists is an error at its componentType
principle: LISTS-2.11
doenetML: |
    <section name="s"><list>4 5</list><list type="number">6 7</list></section>
    <p name="p">a<collect componentType="list" from="$s"/>b<collect componentType="numberList" from="$s"/>c</p>
expect:
    showsOf: [{ name: p, shows: "a⟦⟧b⟦⟧c" }]
    diagnostics:
        - { level: error, marks: componentType="list" }
        - { level: error, marks: componentType="numberList" }
expectedFailures:
    js:
        ref: "#4804"
        reason: "no error: a collect of `list` gathers nothing, and one of `numberList` the list of numbers"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "componentType=\"list\""'
            - 'after the load: no error at "componentType=\"numberList\""'
    cells:
        ref: "#4804"
        reason: "no error for `numberList`, which gathers the list of numbers"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "componentType=\"numberList\""'
```

### collect.inside-source: a collect written inside what it gathers from is an error at its `from`

**Statement.** A `<collect>` written inside the component its `from` names would gather from what
holds it: it is a cycle, an error at the reference in the `from` (NAMES-1.7), alone or in an operator
such as `<count>`. To gather from a section inside it, give what is gathered from a name of its own,
as a `<group>` that doesn't hold the collect.

```yaml case
name: a collect inside the graph or the section it gathers from is an error, and one beside a group there gathers from it
principle: NAMES-1.7
doenetML: |
    <graph name="g"><point>(1,2)</point><collect from="$g" componentType="point"/></graph>
    <section name="s"><answer>x</answer><p name="p"><count><collect from="$s" componentType="answer"/></count></p></section>
    <section><group name="h"><math>1</math><math>2</math></group><p name="q"><count><collect from="$h" componentType="math"/></count></p></section>
expect:
    showsOf: [{ name: q, shows: "2" }]
    diagnostics:
        - { level: error, marks: $g }
        - { level: error, marks: $s }
expectedFailures:
    js:
        ref: "#4815"
        reason: "a circular dependency, marked at the whole `<collect>`"
        fails:
            - 'after the load: no error at "$s"'
            - 'after the load: unexpected error doenet-e0005 at "<collect from=\"$s\" componentType=\"answer\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<count><collect from=\"$s\" componentType=\"answer\"/></count>"'
```

### collect.follows: what a collect gathers follows its source as the document runs

**Statement.** An entry of a collect shows its source as it is now: a point dragged, a value
typed, a value that its definition changes. When a component of its `componentType` appears in its
source or goes away (a repeat's count changes, a collect inside it gathers more), the collect
gathers it or drops it, keeping document order. So does an index into a list there, `$l[$i]`: the
collect gathers nothing for it while `i` is out of range, and the entry once `i` reaches one of the
type collected.

```yaml case
name: entries follow their sources as they are dragged
doenetML: |
    <div name="d">
      <graph><point name="p1">(-3,1)</point><point name="p2">(-7,5)</point></graph>
      <graph><point extend="$p1" name="p1a"/><point name="p3">(4,2)</point><point name="p4">($p2.y, $p2.x)</point></graph>
    </div>
    <p><collect componentType="point" from="$d"/></p>
expect:
    shows: "[graph: point, point] [graph: point, point, point] (-3, 1), (-7, 5), (-3, 1), (4, 2), (5, -7)"
steps:
    - do: drag
      name: p1
      to: [-8, 6]
      expect: { shows: "[graph: point, point] [graph: point, point, point] (-8, 6), (-7, 5), (-8, 6), (4, 2), (5, -7)" }
    - do: drag
      name: p1a
      to: [2, 0]
      expect: { shows: "[graph: point, point] [graph: point, point, point] (2, 0), (-7, 5), (2, 0), (4, 2), (5, -7)" }
    - do: drag
      name: p2
      to: [4, 8]
      expect: { shows: "[graph: point, point] [graph: point, point, point] (2, 0), (4, 8), (2, 0), (4, 2), (8, 4)" }
    - do: drag
      name: p4
      to: [-3, -1]
      expect: { shows: "[graph: point, point] [graph: point, point, point] (2, 0), (-1, -3), (2, 0), (4, 2), (-3, -1)" }
    - do: drag
      name: p3
      to: [-5, 9]
      expect: { shows: "[graph: point, point] [graph: point, point, point] (2, 0), (-1, -3), (2, 0), (-5, 9), (-3, -1)" }
```

```yaml case
name: a repeat over a collect reads each entry's coordinates, and a mean of them follows a drag
doenetML: |
    <div name="d">
      <graph><point name="p1">(-3,1)</point><point name="p2">(-7,5)</point></graph>
      <graph><point extend="$p1" name="p1a"/><point name="p3">(4,2)</point><point name="p4">($p2.y, $p2.x)</point></graph>
    </div>
    <graph><collect componentType="point" from="$d" name="c"/></graph>
    <p><list><repeat for="$c" valueName="q">$q.coords</repeat></list></p>
    <p><list><repeat for="$c" valueName="q">$q.x</repeat></list></p>
    <p><mean name="m"><repeat for="$c" valueName="q">$q.y</repeat></mean></p>
expect:
    shows: "[graph: point, point] [graph: point, point, point] [graph: point, point, point, point, point] (-3, 1), (-7, 5), (-3, 1), (4, 2), (5, -7) -3, -7, -3, 4, 5 0.4"
    references:
        - { ref: $m, value: 0.4 }
steps:
    - do: drag
      name: p2
      to: [4, 8]
      expect:
          shows: "[graph: point, point] [graph: point, point, point] [graph: point, point, point, point, point] (-3, 1), (4, 8), (-3, 1), (4, 2), (8, 4) -3, 4, -3, 4, 8 3.2"
          references:
              - { ref: $m, value: 3.2 }
    - do: drag
      name: p1a
      to: [2, 0]
      expect:
          shows: "[graph: point, point] [graph: point, point, point] [graph: point, point, point, point, point] (2, 0), (4, 8), (2, 0), (4, 2), (8, 4) 2, 4, 2, 4, 8 2.8"
          references:
              - { ref: $m, value: 2.8 }
```

```yaml case
name: a collect follows a repeat's count, and a repeat over it, and a collect of that
doenetML: |
    <mathInput name="length" prefill="2"/>
    <mathInput name="mult" prefill="2"/>
    <div name="d">
      <graph><setup><sequence name="seq" to="$length"/></setup><repeat name="r1" for="$seq" valueName="x"><point>($x, $mult$x)</point></repeat><line>y=x/3</line></graph>
      <graph><setup><collect componentType="point" from="$r1" name="c1"/></setup><repeat for="$c1" valueName="pt"><point>($pt.x+1, 1.5$pt.y)</point></repeat></graph>
    </div>
    <graph name="g3"><collect componentType="point" from="$d"/></graph>
    <p><collect componentType="point" from="$g3"/></p>
expect:
    shows: "[2] [2] [graph: point, point, line] [graph: point, point] [graph: point, point, point, point] (1, 2), (2, 4), (2, 3), (3, 6)"
    diagnostics:
        - { level: info, marks: 'to="$length"' }
        - { level: info, marks: '<point>($x, $mult$x)</point>' }
steps:
    - do: typeMath
      name: length
      value: "3"
      expect:
          shows: "[3] [2] [graph: point, point, point, line] [graph: point, point, point] [graph: point, point, point, point, point, point] (1, 2), (2, 4), (3, 6), (2, 3), (3, 6), (4, 9)"
    - do: typeMath
      name: mult
      value: "0.5"
      expect:
          shows: "[3] [0.5] [graph: point, point, point, line] [graph: point, point, point] [graph: point, point, point, point, point, point] (1, 0.5), (2, 1), (3, 1.5), (2, 0.75), (3, 1.5), (4, 2.25)"
    - do: typeMath
      name: length
      value: "1"
      expect:
          shows: "[1] [0.5] [graph: point, line] [graph: point] [graph: point, point] (1, 0.5), (2, 0.75)"
    - do: typeMath
      name: length
      value: "4"
      expect:
          shows: "[4] [0.5] [graph: point, point, point, point, line] [graph: point, point, point, point] [graph: point, point, point, point, point, point, point, point] (1, 0.5), (2, 1), (3, 1.5), (4, 2), (2, 0.75), (3, 1.5), (4, 2.25), (5, 3)"
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$length\""'
            - 'no info at "<point>($x, $mult$x)</point>"'
    cells:
        ref: "#3798, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$length\""'
            - 'no info at "<point>($x, $mult$x)</point>"'
```

```yaml case
name: a collect follows a repeat's count through groups in a section
doenetML: |
    <mathInput name="length" prefill="2"/>
    <mathInput name="mult" prefill="2"/>
    <section name="d">
      <group><setup><sequence name="seq" to="$length"/></setup><repeat name="r1" for="$seq" valueName="x"><point>($x, $mult$x)</point></repeat></group>
      <group><setup><collect componentType="point" from="$r1" name="c1"/></setup><repeat for="$c1" valueName="pt"><point>($pt.x+1, 1.5$pt.y)</point></repeat></group>
    </section>
    <group name="g3"><collect componentType="point" from="$d"/></group>
    <p>|<collect componentType="point" from="$g3"/>|</p>
expect:
    shows: "[2] [2] (1, 2), (2, 4) (2, 3), (3, 6) (1, 2), (2, 4), (2, 3), (3, 6) |(1, 2), (2, 4), (2, 3), (3, 6)|"
    diagnostics:
        - { level: info, marks: 'to="$length"' }
        - { level: info, marks: '<point>($x, $mult$x)</point>' }
steps:
    - do: typeMath
      name: length
      value: "3"
      expect:
          shows: "[3] [2] (1, 2), (2, 4), (3, 6) (2, 3), (3, 6), (4, 9) (1, 2), (2, 4), (3, 6), (2, 3), (3, 6), (4, 9) |(1, 2), (2, 4), (3, 6), (2, 3), (3, 6), (4, 9)|"
    - do: typeMath
      name: mult
      value: "0.5"
      expect:
          shows: "[3] [0.5] (1, 0.5), (2, 1), (3, 1.5) (2, 0.75), (3, 1.5), (4, 2.25) (1, 0.5), (2, 1), (3, 1.5), (2, 0.75), (3, 1.5), (4, 2.25) |(1, 0.5), (2, 1), (3, 1.5), (2, 0.75), (3, 1.5), (4, 2.25)|"
    - do: typeMath
      name: length
      value: "1"
      expect:
          shows: "[1] [0.5] (1, 0.5) (2, 0.75) (1, 0.5), (2, 0.75) |(1, 0.5), (2, 0.75)|"
    - do: typeMath
      name: length
      value: "4"
      expect:
          shows: "[4] [0.5] (1, 0.5), (2, 1), (3, 1.5), (4, 2) (2, 0.75), (3, 1.5), (4, 2.25), (5, 3) (1, 0.5), (2, 1), (3, 1.5), (4, 2), (2, 0.75), (3, 1.5), (4, 2.25), (5, 3) |(1, 0.5), (2, 1), (3, 1.5), (4, 2), (2, 0.75), (3, 1.5), (4, 2.25), (5, 3)|"
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$length\""'
            - 'no info at "<point>($x, $mult$x)</point>"'
    cells:
        ref: "#3798, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$length\""'
            - 'no info at "<point>($x, $mult$x)</point>"'
```

```yaml case
name: a collect of a collect follows a repeat's count
doenetML: |
    <mathInput name="n" prefill="2"/>
    <graph name="g1"><repeatForSequence length="$n" valueName="x"><point>($x, 0)</point></repeatForSequence></graph>
    <graph name="g2"><collect componentType="point" from="$g1"/></graph>
    <p><collect componentType="point" from="$g2"/></p>
expect:
    shows: "[2] [graph: point, point] [graph: point, point] (1, 0), (2, 0)"
    diagnostics:
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] [graph: point, point, point] [graph: point, point, point] (1, 0), (2, 0), (3, 0)" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] [graph: point] [graph: point] (1, 0)" }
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
name: "a collect follows what it collects as it changes"
doenetML: |
  <mathInput name="n" prefill="2" />
  <group name="g">
    <number>10</number>
    <repeatForSequence from="1" to="$n" valueName="v"><number>$v</number></repeatForSequence>
    <conditionalContent condition="$n > 2"><number>100</number></conditionalContent>
  </group>
  <p><collect componentType="number" from="$g" name="c" /></p>
  <p><sum>$c</sum>|<count>$c</count>|$c[3]</p>
expect:
  shows: "[2] 10 1, 2 10, 1, 2 13|3|2"
  diagnostics:
      - { level: info, marks: "$c[3]" }
      - { level: info, marks: 'to="$n"' }
steps:
  - do: typeMath
    name: n
    value: "4"
    expect:
      shows: "[4] 10 1, 2, 3, 4 100 10, 1, 2, 3, 4, 100 120|6|2"
  - do: typeMath
    name: n
    value: "0"
    expect:
      shows: "[0] 10 10 10|1|＿"
  - do: typeMath
    name: n
    value: "3"
    expect:
      shows: "[3] 10 1, 2, 3 100 10, 1, 2, 3, 100 116|5|2"
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info: an index past an end that can change is silent"
        fails:
            - 'no info at "$c[3]"'
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$c[3]"'
            - 'no info at "to=\"$n\""'
```

```yaml case
name: a collect over an index into a list by an input gathers nothing while the index is out of range, and the entry once it reaches one of the type collected
doenetML: |
    <setup><list name="l"><math>1</math><math>2</math></list></setup><mathInput name="i" prefill="3"/>
    <section name="s">$l[$i]</section>
    <p name="p"><collect name="c" from="$s" componentType="math"/></p><p name="q">$c.numItems</p>
expect: { showsOf: [{ name: p, shows: "" }, { name: q, shows: "0" }], diagnostics: [{ level: info, marks: "$l[$i]" }] }
steps:
    - { do: typeMath, name: i, value: "2", expect: { showsOf: [{ name: p, shows: "2" }, { name: q, shows: "1" }] } }
    - { do: typeMath, name: i, value: "3", expect: { showsOf: [{ name: p, shows: "" }, { name: q, shows: "0" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "$l[$i]"'
    cells:
        ref: "#5039"
        reason: "a collect leaves out a reference to a list's entry"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): q shows"
```

```yaml case
name: a list made from a collect, compared in an answer, when an action can add to what is collected
doenetML: |
    <graph name="gr"><shortDescription>points</shortDescription><point>(1,2)</point></graph>
    <callAction name="add" actionName="addChildren" target="$gr"><label>Add a point</label><point>(0,0)</point></callAction>
    <collect name="cp" componentType="point" from="$gr"/>
    <list type="point" name="pl">$cp</list>
    <answer name="a"><award><when>$pl = <list type="point">(1,2)</list></when></award></answer>
    <p name="p">$pl</p><p name="q">$a.creditAchieved</p>
expect:
    showsOf: [{ name: p, shows: "(1, 2)" }]
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: q, shows: "1" }] } }
    - { do: click, name: add, expect: { showsOf: [{ name: p, shows: "(1, 2), (0, 0)" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: q, shows: "0" }] } }
expectedFailures:
    cells:
        ref: "#5629"
        reason: "the comparison is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-no-default-prop at "<when>'
            - "after step 1 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

### collect.list-entries: a list among what a collect gathers gives each of its entries

**Statement.** When what a `<collect>` gathers includes a list of its `componentType` (a
`<list>`, a `<sequence>` with the values `sequence.parameters` gives, a list operator such as
`<cumulativeSum>`), each entry of that list is one item of the collect, in order: shown with
commas between them like the other items (LISTS-1.1), and counted one by one for `maxNumber`,
`numItems` and an index (LISTS-1.2). An attribute written on the collect, such as `styleNumber`,
changes nothing it counts.

```yaml case
name: "a collect gathers the entries of lists among what it collects"
doenetML: |
  <mathInput name="mi" prefill="2" />
  <group name="g">
    <number>1</number>
    <list type="number">5 $mi 7</list>
    <sequence from="1" to="$mi" />
    <cumulativeSum>1 2</cumulativeSum>
    <math>x</math>
  </group>
  <p><collect componentType="number" from="$g" name="cn" /></p>
  <p><collect componentType="math" from="$g" /></p>
  <p><count>$cn</count></p>
expect:
  shows: "[2] 1 5, 2, 7 1, 2 1, 3 x 1, 5, 2, 7, 1, 2 1, 3, x 6"
  diagnostics:
      - { level: info, marks: 'to="$mi"' }
steps:
  - do: typeMath
    name: mi
    value: "3"
    expect:
      shows: "[3] 1 5, 3, 7 1, 2, 3 1, 3 x 1, 5, 3, 7, 1, 2, 3 1, 3, x 7"
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$mi\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$mi\""'
```

```yaml case
name: "a collect counts the entries of a list for maxNumber and an index"
doenetML: |
  <mathInput name="mi" prefill="2" />
  <group name="g"><cumulativeSum>1 2 3</cumulativeSum><math>x</math></group>
  <p><collect componentType="math" from="$g" maxNumber="2" /></p>
  <p><collect componentType="math" from="$g" name="c" /></p>
  <p>$c[2] $c[4]</p>
  <group name="g2"><number>1</number><list type="number">5 $mi 7</list><sequence from="1" to="$mi" /></group>
  <p><collect componentType="number" from="$g2" name="cn" /></p>
  <p>$cn[4] $cn[6]</p>
  <p><collect componentType="number" from="$g2" maxNumber="3" /></p>
expect:
  shows: "[2] 1, 3, 6 x 1, 3 1, 3, 6, x 3 x 1 5, 2, 7 1, 2 1, 5, 2, 7, 1, 2 7 2 1, 5, 2"
  diagnostics:
      - { level: info, marks: 'to="$mi"' }
      - { level: info, marks: '$cn[6]' }
steps:
  - do: typeMath
    name: mi
    value: "3"
    expect:
      shows: "[3] 1, 3, 6 x 1, 3 1, 3, 6, x 3 x 1 5, 3, 7 1, 2, 3 1, 5, 3, 7, 1, 2, 3 7 2 1, 5, 3"
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$mi\""'
            - 'no info at "$cn[6]"'
    cells:
        ref: "#3798, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$mi\""'
            - 'no info at "$cn[6]"'
```

```yaml case
principle: LISTS-1.5
name: "a collect's styleNumber fills in its entries' and changes nothing it counts"
doenetML: |
  <group name="g"><cumulativeSum>1 2 3</cumulativeSum><math>x</math></group>
  <p><collect componentType="math" from="$g" maxNumber="2" styleNumber="2" /></p>
  <p><collect componentType="math" from="$g" styleNumber="2" name="c" /></p>
  <p>$c[2] $c[4]</p>
  <p>$c[1].styleNumber $c[4].styleNumber</p>
expect:
  shows: "1, 3, 6 x 1, 3 1, 3, 6, x 3 x 2 2"
```

### collect.in-graph: an entry of a collect, a sort or a shuffle drawn in a graph is the component gathered

**Statement.** A graph that reads a collect, a `<sort>` or a `<shuffle>` draws each entry as the component it is (LISTS-1.4), with that
component's label, `fixed` and place, and a drag of the entry is a drag of the component. So does a graph that reads one entry by
its index. A sort whose items a drag puts in another order draws them in the new order. An entry that is a value is at
its component's anchor (list.values-in-graph).

```yaml case
name: points and vectors gathered are drawn with their labels and fixed, a sort's in its order
principle: [LISTS-1.4, INHERITANCE-1.9, INHERITANCE-1.1]
doenetML: |
    <graph name="g"><point name="A" labelIsName>(3,1)</point><point name="B" fixed>(1,2)</point><vector name="v" tail="(1,1)" head="(2,3)"/></graph>
    <collect name="c" componentType="point" from="$g"/><sort name="s" sortByComponent="1">$A $B</sort><collect name="cv" componentType="vector" from="$g"/>
    <graph name="h">$c</graph><graph name="i">$s</graph><graph name="j">$cv</graph>
expect: { renders: { "h/point[1]": { coords: [3, 1], label: A }, "h/point[2]": { coords: [1, 2], movable: false }, "i/point[1]": { coords: [1, 2], movable: false }, "i/point[2]": { coords: [3, 1], label: A }, "j/vector[1]": { tail: [1, 1], head: [2, 3] } } }
steps:
    - { do: drag, name: A, to: [0, 0], expect: { renders: { "h/point[1]": { coords: [0, 0] }, "i/point[1]": { coords: [0, 0], label: A } } } }
expectedFailures:
    cells:
        ref: "#5800"
        reason: "a point read by a reference in a sort or a shuffle has no label, and a fixed one is movable"
        fails:
            - 'after the load: renders i/point[1]: movable is true, expected false'
            - 'after the load: renders i/point[2]: label is "", expected "A"'
            - 'after step 1 (drag): renders i/point[1]: label is "", expected "A"'
```

```yaml case
name: an entry gathered, dragged, moves its source
principle: LISTS-1.4
doenetML: |
    <graph name="g"><point name="A" labelIsName>(3,1)</point><point name="B" fixed>(1,2)</point><vector name="v" tail="(1,1)" head="(2,3)"/></graph>
    <collect name="c" componentType="point" from="$g"/><sort name="s" sortByComponent="1">$A $B</sort><collect name="cv" componentType="vector" from="$g"/>
    <graph name="h">$c</graph><graph name="i">$s</graph><graph name="j">$cv</graph>
expect: {}
steps:
    - { do: drag, name: "h/point[1]", to: [2, 2], expect: { renders: { A: { coords: [2, 2] } } } }
    - { do: drag, name: "h/point[2]", to: [9, 9], expect: { renders: { B: { coords: [1, 2] } } } }
    - { do: drag, name: "i/point[2]", to: [0, 4], expect: { renders: { A: { coords: [0, 4] }, "i/point[1]": { coords: [0, 4] } } } }
    - { do: drag, name: "j/vector[1]", part: tail, to: [0, 0], expect: { renders: { v: { tail: [0, 0], head: [2, 3] } } } }
    - { do: drag, name: "j/vector[1]", part: head, to: [4, 4], expect: { renders: { v: { tail: [0, 0], head: [4, 4] } } } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the headless adapter takes no action on a list's entry"
        fails:
            - 'after step 1 (drag): Error: No component with index'
```

```yaml case
name: an entry read by its index is dragged as its source, and has its label and its fixed
principle: [LISTS-1.4, INHERITANCE-1.9, INHERITANCE-1.1]
doenetML: |
    <graph name="g"><point name="A" labelIsName>(3,1)</point><point name="B" fixed>(1,2)</point></graph><graph name="e">$c[1] $c[2]</graph><graph name="w">$sh[1] $s[2]</graph>
    <collect name="c" componentType="point" from="$g"/><shuffle name="sh">$A</shuffle><sort name="s" sortByComponent="1">$A $B</sort>
expect: { renders: { "e/point[1]": { coords: [3, 1], label: A }, "e/point[2]": { coords: [1, 2], movable: false }, "w/point[1]": { coords: [3, 1], label: A }, "w/point[2]": { coords: [3, 1], label: A } } }
steps:
    - { do: drag, name: "e/point[1]", to: [2, 0], expect: { renders: { A: { coords: [2, 0] }, "w/point[1]": { coords: [2, 0] } } } }
    - { do: drag, name: "e/point[2]", to: [9, 9], expect: { renders: { B: { coords: [1, 2] } } } }
    - { do: drag, name: "w/point[2]", to: [4, 4], expect: { renders: { A: { coords: [4, 4] } } } }
expectedFailures:
    cells:
        ref: "#5800"
        reason: "a point read by a reference in a sort or a shuffle has no label, and a fixed one is movable"
        fails:
            - 'after the load: renders w/point[1]: label is "", expected "A"'
            - 'after the load: renders w/point[2]: label is "", expected "A"'
```

```yaml case
name: an entry has its source's style, draggable and label, which it follows, and a hidden one isn't drawn
principle: [LISTS-1.4, INHERITANCE-1.3, INHERITANCE-1.9]
doenetML: |
    <textInput name="ti" prefill="S"/>
    <graph name="g"><point name="A" styleNumber="2">(3,1)<label>$ti</label></point><point hide>(7,7)</point><point name="C" draggable="false">(5,5)</point><vector styleNumber="3" head="(2,3)"/></graph>
    <setup><collect name="c" componentType="point" from="$g"/></setup><graph name="h">$c</graph><graph name="i">$c[1] $c[3]</graph><graph name="j"><collect componentType="vector" from="$g"/></graph>
expect:
    shows: "[S] [graph: point, point, vector] [graph: point, point] [graph: point, point] [graph: vector]"
    renders: { "h/point[1]": { label: S, style: { markerColor: "#D4042D" } }, "h/point[2]": { coords: [5, 5], movable: false }, "i/point[1]": { label: S, style: { markerColor: "#D4042D" } }, "i/point[2]": { coords: [5, 5], movable: false }, "j/vector[1]": { style: { lineColor: "#a6510c" } } }
steps:
    - { do: typeText, name: ti, value: T, expect: { renders: { "h/point[1]": { label: T }, "i/point[1]": { label: T } } } }
    - { do: drag, name: "i/point[2]", to: [9, 9], expect: { renders: { C: { coords: [5, 5] } } } }
    - { do: drag, name: "h/point[2]", to: [9, 9], expect: { renders: { C: { coords: [5, 5] } } } }
    - { do: drag, name: "h/point[1]", to: [9, 9], expect: { renders: { A: { coords: [9, 9] } } } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the headless adapter takes no action on a list's entry"
        fails:
            - 'after step 3 (drag): Error: No component with index'
```

```yaml case
name: a vector gathered, sorted or shuffled is drawn as the vector, and dragged whole or by an end, read by its index too
principle: LISTS-1.4
doenetML: |
    <graph name="g"><vector name="v" tail="(1,1)" head="(2,3)"/><list type="vector"><vector name="w" tail="(2,0)" head="(3,1)"/></list></graph>
    <collect name="c" componentType="vector" from="$g"/><graph name="i">$c[1] $c[2]</graph><graph name="h">$c</graph><graph name="s"><sort name="sv">$v</sort></graph><graph name="s1">$sv[1]</graph><graph name="u"><shuffle>$v</shuffle></graph>
    <p name="p">$v.tail $v.head $w.tail $w.head</p>
expect: { renders: { "i/vector[1]": { tail: [1, 1], head: [2, 3] }, "i/vector[2]": { tail: [2, 0], head: [3, 1] }, "s/vector[1]": { tail: [1, 1], head: [2, 3] }, "s1/vector[1]": { tail: [1, 1], head: [2, 3] }, "u/vector[1]": { tail: [1, 1], head: [2, 3] } } }
steps:
    - { do: drag, name: "i/vector[1]", part: tail, to: [0, 0], expect: { showsOf: [{ name: p, shows: "(0,0) (2,3) (2,0) (3,1)" }] } }
    - { do: drag, name: "i/vector[1]", part: head, to: [4, 4], expect: { showsOf: [{ name: p, shows: "(0,0) (4,4) (2,0) (3,1)" }] } }
    - { do: drag, name: "i/vector[2]", part: whole, to: [[0, 0], [1, 1]], expect: { showsOf: [{ name: p, shows: "(0,0) (4,4) (0,0) (1,1)" }] } }
    - { do: drag, name: "h/vector[1]", part: whole, to: [[1, 1], [5, 5]], expect: { showsOf: [{ name: p, shows: "(1,1) (5,5) (0,0) (1,1)" }] } }
    - { do: drag, name: "s1/vector[1]", part: whole, to: [[1, 0], [5, 4]], expect: { showsOf: [{ name: p, shows: "(1,0) (5,4) (0,0) (1,1)" }] } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the headless adapter takes no action on a list's entry"
        fails:
            - 'after step 4 (drag): Error: No component with index'
    cells:
        ref: "#5818"
        reason: "a vector read by a reference in a sort or a shuffle is drawn as a point, with no tail"
        fails:
            - 'after the load: renders s/vector[1]: "s" draws 0 of kind vector'
            - 'after the load: renders s1/vector[1]: "s1" draws 0 of kind vector'
            - 'after the load: renders u/vector[1]: "u" draws 0 of kind vector'
            - 'after step 5 (drag): Error: "s1/vector[1]": "s1" draws 0 of kind vector'
```

```yaml case
name: an extend of an entry gathered may write its own label, fixed and draggable
principle: [REFERENCES-1.5, INHERITANCE-1.1, INHERITANCE-1.3]
doenetML: |
    <graph name="g"><point name="A" labelIsName fixed>(1,2)</point><point name="B" draggable="false">(3,4)</point></graph><collect name="c" componentType="point" from="$g"/>
    <graph><point name="Q" extend="$c[1]" fixed="false"><label>Q</label></point><point name="D" extend="$c[2]" draggable="true"/></graph>
expect: { renders: { Q: { coords: [1, 2], label: Q, movable: true }, D: { coords: [3, 4], movable: true } } }
steps:
    - { do: drag, name: Q, to: [5, 5], expect: { renders: { A: { coords: [1, 2] } } } }
    - { do: drag, name: D, to: [0, 7], expect: { renders: { B: { coords: [0, 7] } } } }
expectedFailures:
    cells:
        ref: "#5311"
        reason: "an attribute on an extend of an entry is refused"
        fails:
            - 'after the load: renders Q: it'
            - 'after the load: renders D: it'
            - 'unexpected error cells-unsupported at "<point name=\"Q\" extend=\"$c[1]\" fixed=\"false\"><label>Q</label></point>"'
            - 'unexpected error cells-unsupported at "<point name=\"D\" extend=\"$c[2]\" draggable=\"true\"/>"'
            - 'after step 1 (drag): Error: no drag for a <_error>'
```

```yaml case
name: an entry of a shuffle, and an extend of it, have its source's LaTeX label and fixed
principle: [LISTS-1.4, INHERITANCE-1.9, INHERITANCE-1.1]
doenetML: |
    <shuffle name="sh"><point fixed>(1,2)<label><m>x^2</m></label></point></shuffle><graph name="g">$sh[1] <point name="E" extend="$sh[1]"/></graph>
expect: { renders: { "g/point[1]": { label: '\(x^2\)', labelHasLatex: true, movable: false }, E: { label: '\(x^2\)', labelHasLatex: true, movable: false } } }
expectedFailures:
    cells:
        ref: "#5800"
        reason: "an entry of a shuffle has no label, and one read by its index is movable"
        fails:
            - 'after the load: renders g/point[1]: label is'
            - 'after the load: renders g/point[1]: labelHasLatex is'
            - 'after the load: renders g/point[1]: movable is true, expected false'
            - 'after the load: renders E: label is'
            - 'after the load: renders E: labelHasLatex is'
```

```yaml case
name: the values of a sort, of its extend and of a collect are at their sources' anchors
principle: LISTS-1.4
doenetML: |
    <setup><section name="x"><math anchor="(4,4)">2</math><math name="k" anchor="(5,5)">1</math><text anchor="(1,3)">a</text></section></setup>
    <graph name="g"><sort name="s">$x.k 0</sort></graph><graph name="h"><collect componentType="text" from="$x"/></graph><setup><sort name="e" extend="$s"/></setup><graph name="i">$e</graph>
expect: { renders: { "g/math[2]": { anchor: [5, 5] }, "h/text[1]": { anchor: [1, 3] }, "i/math[2]": { anchor: [5, 5] } } }
expectedFailures:
    cells:
        ref: "#5799, #5828"
        reason: "a value read by a reference has no anchor"
        fails:
            - 'after the load: renders g/math[2]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders i/math[2]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders h/text[1]: anchor is [null,null], expected [1,3]'
```

```yaml case
name: an entry read in a fixed graph is held, as an extend and a copy of it there are
principle: [INHERITANCE-1.5, INHERITANCE-1.6]
doenetML: |
    <graph name="g"><point name="A" labelIsName>(3,1)</point></graph><collect name="c" componentType="point" from="$g"/><list name="l" type="point">(1,2)</list>
    <graph name="f" fixed>$c[1] $l[1] <point name="E" extend="$c[1]"/><point name="K" copy="$c[1]"/></graph>
expect: { renders: { "f/point[1]": { coords: [3, 1], label: A, movable: false }, "f/point[2]": { movable: false }, E: { movable: false }, K: { movable: false }, A: { movable: true } } }
steps:
    - { do: drag, name: "f/point[1]", to: [7, 8], expect: { renders: { A: { coords: [3, 1] } } } }
expectedFailures:
    cells:
        ref: "#5802"
        reason: "the graph's fixed doesn't hold a reference to an entry, or a copy of one"
        fails:
            - 'after the load: renders f/point[1]: movable is true, expected false'
            - 'after the load: renders f/point[2]: movable is true, expected false'
            - 'after the load: renders K: movable is true, expected false'
            - 'after step 1 (drag): renders A: coords is [7,8], expected [3,1]'
```

```yaml case
name: an extend or a copy of an entry has its source's fixLocation, or its list's, and a vector's extend in a fixed graph is held
principle: [INHERITANCE-1.2, INHERITANCE-1.5, INHERITANCE-1.6, INHERITANCE-1.7]
doenetML: |
    <graph name="g"><point name="F" fixLocation>(5,6)</point><point name="B">(3,4)</point><vector name="v" head="(1,2)"/><vector name="w" fixLocation head="(1,3)"/></graph>
    <collect name="c" componentType="point" from="$g"/><collect name="cv" componentType="vector" from="$g"/><list type="point" name="l"><point fixLocation>(7,8)</point> (9,10)</list><list type="point" name="k" fixLocation>(1,2) <point>(3,4)</point></list>
    <graph fixed><vector name="V" extend="$cv[1]"/><point name="L2" extend="$l[2]"/></graph>
    <graph name="h">$c[1] <point name="E" extend="$c[1]"/><point name="U" copy="$c[1]"/><point name="L" extend="$l[1]"/><vector name="W" extend="$cv[2]"/><point name="K1" copy="$k[1]"/><point name="K2" copy="$k[2]"/><point name="free" extend="$c[2]"/></graph>
expect: { renders: { V: { movable: false }, L2: { movable: false }, "h/point[1]": { movable: false }, E: { movable: false }, U: { movable: false }, L: { movable: false }, W: { movable: false }, K1: { movable: false }, K2: { movable: false }, free: { movable: true } } }
steps:
    - { do: drag, name: E, to: [0, 0], expect: { renders: { F: { coords: [5, 6] } } } }
    - { do: drag, name: V, part: whole, to: [[1, 1], [2, 3]], expect: { renders: { v: { tail: [0, 0], head: [1, 2] } } } }
    - { do: drag, name: free, to: [-3, 0], expect: { renders: { B: { coords: [-3, 0] } } } }
expectedFailures:
    cells:
        ref: "#5308"
        reason: "an entry written as text doesn't have the list's fixLocation"
        fails:
            - 'after the load: renders K1: movable is true, expected false'
```

### collect.max-number: `maxNumber` keeps the first that many

**Statement.** With `maxNumber`, a collect gathers at most that many components, the first in
document order; with no `maxNumber`, there is no limit. A `maxNumber` larger than what there is
gathers them all, and one a value makes 0 gathers none (written as `0`, it is an error:
`collect.gathers-nothing`). `maxNumber` may come from a value that can
change, such as an input: the collect follows it, and follows the count of what it gathers from,
keeping the first that many.

```yaml case
name: maxNumber keeps the first, and with none there is no limit
doenetML: |
    <graph name="g"><point>(1,2)</point><point>(3,4)</point><point>(5,6)</point></graph>
    <p><collect componentType="point" from="$g" maxNumber="2"/></p>
    <p><collect componentType="point" from="$g" maxNumber="5"/></p>
    <p><collect componentType="point" from="$g"/></p>
expect:
    shows: "[graph: point, point, point] (1, 2), (3, 4) (1, 2), (3, 4), (5, 6) (1, 2), (3, 4), (5, 6)"
```

```yaml case
name: a maxNumber from an input is followed as it and the count change
doenetML: |
    <mathInput name="m" prefill="2"/>
    <mathInput name="n" prefill="3"/>
    <graph name="g"><repeatForSequence length="$n" valueName="x"><point>($x, 0)</point></repeatForSequence></graph>
    <p><collect componentType="point" from="$g" maxNumber="$m"/></p>
    <p><collect componentType="point" from="$g" maxNumber="2$m"/></p>
expect:
    shows: "[2] [3] [graph: point, point, point] (1, 0), (2, 0) (1, 0), (2, 0), (3, 0)"
    diagnostics:
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: 'maxNumber="$m"' }
        - { level: info, marks: 'maxNumber="2$m"' }
steps:
    - do: typeMath
      name: m
      value: "1"
      expect: { shows: "[1] [3] [graph: point, point, point] (1, 0) (1, 0), (2, 0)" }
    - do: typeMath
      name: n
      value: "5"
      expect: { shows: "[1] [5] [graph: point, point, point, point, point] (1, 0) (1, 0), (2, 0)" }
    - do: typeMath
      name: m
      value: "4"
      expect:
          shows: "[4] [5] [graph: point, point, point, point, point] (1, 0), (2, 0), (3, 0), (4, 0) (1, 0), (2, 0), (3, 0), (4, 0), (5, 0)"
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[4] [2] [graph: point, point] (1, 0), (2, 0) (1, 0), (2, 0)" }
    - do: typeMath
      name: m
      value: "0"
      expect: { shows: "[0] [2] [graph: point, point]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "maxNumber=\"$m\""'
            - 'no info at "maxNumber=\"2$m\""'
    cells:
        ref: "#3832, #3798, #5180"
        reason: "a maxNumber that isn't a literal is refused (cells-banned), with an error box in each collect's place; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
            - 'after step 3 (typeMath): shows'
            - 'after step 4 (typeMath): shows'
            - 'after step 5 (typeMath): shows'
            - 'no info at "length=\"$n\""'
            - 'no info at "maxNumber=\"$m\""'
            - 'no info at "maxNumber=\"2$m\""'
            - 'unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"$m\"/>"'
            - 'unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"2$m\"/>"'
```

```yaml case
name: "a collect has no maximum number unless one is given"
doenetML: |
  <section name="sec">
    <number>1</number>
    <number>2</number>
  </section>
  <collect name="c" componentType="number" from="$sec" />
  <collect name="c2" componentType="number" from="$sec" maxNumber="1" />
  <p>[$c.numItems] [$c2.numItems]</p>
expect:
  shows: "1 2 1, 2 1 [2] [1]"
```


### collect.hidden-source: what a collect gathers from inside something hidden is shown where the collect is

**Statement.** A collect shows its entries where it is written, so a component it gathers from
inside a hidden container (a hidden section, a hidden `<p>`) is shown there, as a reference to it
would be; a component with a `hide` of its own stays hidden there (LISTS-1.5), whatever the
collect's own `hide` says.

```yaml case
name: texts from a hidden section are shown, a hidden one isn't
doenetML: |
    <section hide name="sec">
      <p><text>a</text> <text hide>b</text></p>
      <p hide><text>c</text></p>
    </section>
    <p>c1: <collect componentType="text" from="$sec"/></p>
    <p>c2: <collect componentType="text" from="$sec" hide="false"/></p>
expect:
    shows: "c1: a, c c2: a, c"
```

```yaml case
name: paragraphs from a hidden section are shown, a hidden one and its extend aren't
doenetML: |
    <section hide name="sec">
      <p name="p1">Hidden text: <text hide>secret</text></p>
      <p extend="$p1"/>
      <p hide name="p3">Hidden paragraph with hidden text: <text hide>top secret</text></p>
      <p extend="$p3"/>
    </section>
    <collect name="c1" componentType="p" from="$sec"/>
    <collect name="c2" componentType="p" from="$sec" hide="false"/>
expect:
    shows: "Hidden text: Hidden text: Hidden text: Hidden text:"
    references:
        - { ref: "$c1[1].hidden", value: false }
        - { ref: "$c1[3].hidden", value: true }
        - { ref: "$c1[4].hidden", value: true }
        - { ref: "$c2[3].hidden", value: true }
        - { ref: "$c2[4].hidden", value: true }
        - { ref: "$c2[3].text", value: "Hidden paragraph with hidden text: " }
        - { ref: "$c2[4].text", value: "Hidden paragraph with hidden text: " }
expectedFailures:
    js:
        ref: "#4360"
        reason: 'the collect with hide="false" shows the hidden paragraphs it gathers'
        fails:
            - "after the load: shows"
            - "after the load: $c2[3].hidden is"
            - "after the load: $c2[4].hidden is"
```

```yaml case
principle: LISTS-1.5
name: "a collect shows what it collects from a hidden section, and follows each entry's hide and its own"
doenetML: |
  <booleanInput name="h" />
  <section name="s" hide>
    <number>1</number>
    <number hide="$h">2</number>
  </section>
  <p>[<collect componentType="number" from="$s" />]</p>
  <p>[<collect componentType="number" from="$s" hide="$h" />]</p>
expect:
  shows: "[false] [1, 2] [1, 2]"
steps:
  - do: setBoolean
    name: h
    value: true
    expect:
      shows: "[true] [1] []"
  - do: setBoolean
    name: h
    value: false
    expect:
      shows: "[false] [1, 2] [1, 2]"
```


### collect.source-later: a source made later is collected once it is made

**Statement.** A `from` that names a component not made yet, such as a graph in a case not shown,
gathers nothing while it is missing. There is an info at the collect, at load, whether or not the
source is there then (DIAGNOSTICS-2.9). Once the source is made, the collect gathers what it holds,
and when it goes away, the collect is empty again.

```yaml case
name: a graph in a case is collected while the case is shown
doenetML: |
    <booleanInput name="bi"/>
    <conditionalContent name="c" condition="$bi">
      <graph name="g"><point>(1,2)</point><point>(3,4)</point></graph>
    </conditionalContent>
    <p><collect from="$c.g" componentType="point"/></p>
expect:
    shows: "[false]"
    diagnostics:
        - { level: info, marks: <collect from="$c.g" componentType="point"/>, code: doenet-w0072 }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] [graph: point, point] (1, 2), (3, 4)" }
    - do: setBoolean
      name: bi
      value: false
      expect:
          shows: "[false]"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (setBoolean): no info at "<collect from=\"$c.g\" componentType=\"point\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<collect from=\"$c.g\" componentType=\"point\"/>"'
```

### collect.extend: an extend of what holds a collect holds a collect of the same source, with its attributes

**Statement.** An extend of a container that holds a collect (`<graph extend="$g2"/>`) holds a collect
of its own, gathering from the same source, with the attributes written on the collect, which it
follows as they change: what the collect's `fixed` gives its entries, the extend's entries have
too. Its entries are reached through the extend's name (REFERENCES-1.10).

```yaml case
name: an extend of a graph holding a collect has its entries, fixed as the collect says
doenetML: |
    <booleanInput name="f"/>
    <graph name="g1"><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
    <graph name="g2"><collect componentType="point" from="$g1" fixed="$f" name="c"/></graph>
    <graph extend="$g2" name="g3"/>
expect:
    shows: "[false] [graph: point, point] [graph: point, point] [graph: point, point]"
    references:
        - { ref: "$g3.c[2]", value: "(3,4)" }
        - { ref: "$g3.c[1].fixed", value: false }
        - { ref: "$A.fixed", value: false }
steps:
    - do: setBoolean
      name: f
      value: true
      expect:
          references:
              - { ref: "$g3.c[2]", value: "(3,4)" }
              - { ref: "$g3.c[1].fixed", value: true }
              - { ref: "$A.fixed", value: false }
    - do: drag
      name: A
      to: [5, 6]
      expect:
          references:
              - { ref: "$g3.c[1]", value: "(5,6)" }
              - { ref: "$g3.c[2].fixed", value: true }
    - do: setBoolean
      name: f
      value: false
      expect:
          references:
              - { ref: "$g3.c[1].fixed", value: false }
              - { ref: "$g3.c[2].fixed", value: false }
              - { ref: "$B.fixed", value: false }
```

## Diagnostics

### collect.no-component-type: a collect with no `componentType` is an error at it

**Statement.** A `<collect>` with no `componentType` can't do what it is for: it is DoenetML that
can't be honored as written, so it is an error at the collect, whose message names `componentType`
as what to write (DIAGNOSTICS-2.3), and it gathers nothing, with an error box in its place
(DIAGNOSTICS-2.1, DIAGNOSTICS-1.2).

```yaml case
name: no componentType is an error at the collect, with an error box in its place
doenetML: |
    <graph name="g"><point>(1,2)</point></graph>
    <p>|<collect from="$g"/>|</p>
expect:
    shows: "[graph: point] |⟦⟧|"
    diagnostics:
        - { level: error, marks: <collect from="$g"/>, quotes: [componentType], code: doenet-w0252 }
expectedFailures:
    js:
        ref: "#3872"
        reason: "a warning at the collect, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<collect from=\"$g\"/>" quoting ["componentType"]'
            - 'after the load: unexpected warning doenet-w0252 at "<collect from=\"$g\"/>"'
```

```yaml case
name: a collect with no componentType written in a list is an error at the collect, and nothing more at the list
principle: DIAGNOSTICS-2.4
doenetML: |
    <group name="g"><math>1</math></group>
    <p>[<list>  <collect from="$g"/></list>]</p>
expect:
    shows: "1 [⟦e0252⟧]"
    diagnostics:
        - { level: error, marks: <collect from="$g"/>, code: doenet-w0252 }
expectedFailures:
    js:
        ref: "#3872"
        reason: "a collect with no componentType is a warning (w0252), not an error, and shows no box"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<collect from=\"$g\"/>"'
            - 'after the load: unexpected warning doenet-w0252 at "<collect from=\"$g\"/>"'
```

### collect.no-from: a collect with no `from` is an error at it

**Statement.** A `<collect>` with no `from` has nothing to gather from, so it can't do what it is
for: an error at the collect, which gathers nothing, with an error box in its place, as with no
`componentType` (collect.no-component-type). A `from` written with no value is an error at `from`
(ATTRIBUTES-1.1), the one error: the collect reports nothing more (DIAGNOSTICS-2.4). A `from`
names one component: one written with two references is an error at it too (DIAGNOSTICS-2.8).

```yaml case
name: no from is an error at the collect, and a from with no value one at from, each with an error box in its place
principle: [ATTRIBUTES-1.1, DIAGNOSTICS-2.1]
doenetML: |
    <math>x</math><p name="p">[<collect componentType="math"/>]</p><p name="q">[<collect componentType="math" from/>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: '<collect componentType="math"/>' }
        - { level: error, marks: 'from' }
expectedFailures:
    js:
        ref: "#5235, #5065"
        reason: "a warning at each collect, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no error at "<collect componentType=\"math\"/>"'
            - 'after the load: no error at "from"'
            - 'after the load: unexpected warning doenet-w0072 at "<collect componentType=\"math\"/>"'
            - 'after the load: unexpected warning doenet-w0072 at "<collect componentType=\"math\" from/>"'
    cells:
        ref: "#5065"
        reason: "the error for a from with no value is at the whole tag"
        fails:
            - 'after the load: no error at "from"'
            - 'after the load: unexpected error cells-bad-collect at "<collect componentType=\"math\" from/>"'
```

```yaml case
name: a from of two references is an error at it, and the rest renders
principle: DIAGNOSTICS-2.8
doenetML: <section name="v"><title>V</title><p>a</p></section><section name="w"><title>W</title><p>b</p></section><setup><collect name="c" from="$v $w" componentType="p"/></setup><p name="end">end</p>
expect: { showsOf: [{ name: end, shows: end }], diagnostics: [{ level: error, marks: 'from="$v $w"' }] }
expectedFailures:
    js:
        ref: "#5519"
        reason: "a warning at the whole collect"
        fails:
            - 'no error at "from=\"$v $w\""'
            - 'unexpected warning doenet-w0072 at "<collect name=\"c\" from=\"$v $w\" componentType=\"p\"/>"'
    cells:
        ref: "#5519"
        reason: "the error is at the whole collect"
        fails:
            - 'no error at "from=\"$v $w\""'
            - 'unexpected error cells-bad-collect at "<collect name=\"c\" from=\"$v $w\" componentType=\"p\"/>"'
```

### collect.gathers-nothing: a collect the DoenetML shows can gather nothing is a warning, and a `maxNumber` of 0 an error

**Statement.** A collect that, by the DoenetML alone, can gather nothing does nothing, so it is a
warning at the collect (DIAGNOSTICS-2.1, DIAGNOSTICS-2.4), and it shows nothing: a source whose
content, as written, holds no component of the `componentType` and nothing that could make one (no
repeat, selection, conditional, reference, copy or collect inside it), or a source that is only in a
case whose `condition` is written `false`. A `maxNumber` written as `0`
is a value it can't use: an error at the attribute, read as not written (DIAGNOSTICS-2.8). Where
what it gathers depends on values, as when a repeat inside the source makes its iterations from an
input, nothing is said, also while it gathers nothing. A `from` naming what only some cases or
options hold, where one of them may be shown or picked, is an info at the collect, at load, in every
variant (DIAGNOSTICS-2.7's exception, DIAGNOSTICS-1.1).

```yaml case
name: a maxNumber written as 0 is an error at it, read as not written
doenetML: |
    <graph name="g"><point>(1,2)</point></graph>
    <p>|<collect from="$g" componentType="point" maxNumber="0"/>|</p>
expect:
    shows: "[graph: point] |(1,2)⟦⟧|"
    diagnostics:
        - { level: error, marks: 'maxNumber="0"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "the collect gathers nothing, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "maxNumber=\"0\""'
    cells:
        ref: "#5234"
        reason: "the collect gathers nothing, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "maxNumber=\"0\""'
            - 'after the load: unexpected warning cells-collect-gathers-nothing at "maxNumber=\"0\""'
```

```yaml case
name: a source of maths only, collected for points, is a warning at the collect
doenetML: |
    <p name="q"><math>1</math> <math>2</math></p>
    <p>|<collect from="$q" componentType="point"/>|</p>
expect:
    shows: "1 2 ||"
    diagnostics:
        - { level: warning, marks: <collect from="$q" componentType="point"/> }
expectedFailures:
    js:
        ref: "#3887"
        reason: "no warning for a collect that can gather nothing"
        fails:
            - 'after the load: no warning at "<collect from=\"$q\" componentType=\"point\"/>"'
```

```yaml case
name: a source with a repeat that makes no points now is no diagnostic, and is collected once it does
doenetML: |
    <mathInput name="n" prefill="0"/>
    <graph name="g"><repeatForSequence length="$n" valueName="x"><point>($x, 0)</point></repeatForSequence></graph>
    <p>|<collect from="$g" componentType="point"/>|</p>
expect:
    shows: "[0] [graph:] ||"
    diagnostics:
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [graph: point, point] |(1, 0), (2, 0)|" }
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
name: a from naming a section only a case the DoenetML never shows holds is a warning at the collect
principle: DIAGNOSTICS-2.2
doenetML: |
    <conditionalContent name="cc"><case condition="false"><section name="S"><math>x</math></section></case></conditionalContent>
    <p name="p">[<collect componentType="math" from="$cc.S"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[]" }]
    diagnostics:
        - { level: warning, marks: '<collect componentType="math" from="$cc.S"/>' }
expectedFailures:
    cells:
        ref: "#5295"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<collect componentType=\"math\" from=\"$cc.S\"/>"'
```

```yaml case
name: a from naming a group only one option of a select holds is an info at the collect, in every variant
principle: [DIAGNOSTICS-1.1, DIAGNOSTICS-2.2]
variants: [1, 2]
doenetML: |
    <setup><select name="s"><option><group name="S"><math>1</math><math>2</math></group></option><option><math>3</math></option></select></setup>
    <p name="p">[<collect componentType="math" from="$s.S"/>]</p>
expect:
    diagnostics:
        - { level: info, marks: '<collect componentType="math" from="$s.S"/>' }
expectedFailures:
    js:
        ref: "#3949"
        reason: "the info is there only in the variant that doesn't pick that option"
        fails:
            - 'after the load (variant 2): no info at "<collect componentType=\"math\" from=\"$s.S\"/>"'
    cells:
        ref: "#5295"
        reason: "an error at the reference"
        fails:
            - 'no info at "<collect componentType=\"math\" from=\"$s.S\"/>"'
            - 'unexpected error doenet-e0093 at "$s.S"'
```

### collect.unknown-type: a `componentType` that names no tag is an error at it

**Statement.** A `componentType` that names no tag is an attribute value the DoenetML shows is
invalid: an error at the attribute, and the collect gathers nothing, with an error box after it
(DIAGNOSTICS-2.8). A tag written in another case is NAMES-1.1's.

```yaml case
name: a componentType naming no tag is an error at it
doenetML: |
    <graph name="g"><point>(1,2)</point></graph>
    <p>|<collect from="$g" componentType="abc"/>|</p>
expect:
    shows: "[graph: point] |⟦⟧|"
    diagnostics:
        - { level: error, marks: componentType="abc", code: doenet-w0073 }
expectedFailures:
    js:
        ref: "#3072"
        reason: "a warning at the attribute, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "componentType=\"abc\""'
            - 'after the load: unexpected warning doenet-w0073 at "componentType=\"abc\""'
```

### collect.from-nothing: a `from` naming nothing is the reference's error, and the collect gathers nothing

**Statement.** A `from` whose reference the DoenetML proves names nothing is an error at the
reference (DIAGNOSTICS-2.7), with its error box where the collect is. The collect gathers nothing,
and reports nothing more: the error is reported once, at its cause (DIAGNOSTICS-2.4).

```yaml case
name: from naming nothing is one error, at the reference
doenetML: |
    <collect from="$nothing" componentType="point"/>
    <p>end</p>
expect:
    shows: "⟦e0104⟧ end"
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "a second diagnostic, a warning that no source was found, at the collect"
        fails:
            - 'after the load: unexpected warning doenet-w0072 at "<collect from=\"$nothing\"'
```
