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
- a source not made yet is an info at the collect that follows it (DIAGNOSTICS-2.9).

A result reads as the principle cases do: `shows` is what the document shows, where a graph shows
as `[graph: ` the kinds it draws `]`, and an input its value in brackets. A collect written in a
`<p>` shows its entries there.

## Collecting

### collect.component-type: a collect gathers every component of its `componentType` inside `from`, in document order

**Statement.** `<collect from="$x" componentType="t"/>` gathers every component of the tag `t`, or of
a tag built on it (a `<triangle>` is a `<polygon>`), inside `x` at any depth, in document order. It
finds what the tags inside `x` make as well as what is written there: an extend, the iterations of
a repeat, and the entries of another collect. When `x` is itself a list or a list operator, the
collect gathers its entries of the type (a list operator's results, VALUES-1.5), never the list or
the operator itself: `<collect from="$cum" componentType="cumulativeSum"/>` gathers nothing. It
doesn't gather what is inside a `<setup>` in `x`, which isn't shown. A component of any tag can be collected: values, graphical objects, inputs,
buttons and content such as a `<p>`, which is shown as its source is, with what is hidden in it
hidden. The type is the one a list's items have (LISTS-2.5): an `<interval>` is a type of its own,
not a math, so `componentType="math"` doesn't gather it.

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
expectedFailures:
    cells:
        ref: "#3846"
        reason: "a tag built on componentType (a triangle for polygon) isn't collected"
        fails:
            - "after the load: shows"
```

```yaml case
name: what is inside a setup in the source isn't collected
doenetML: |
    <div name="d"><setup><point>(1,2)</point></setup><point>(3,4)</point></div><p><collect from="$d" componentType="point"/></p>
expect:
    shows: "(3, 4) (3, 4)"
expectedFailures:
    cells:
        ref: "#3873"
        reason: "the collect gathers the point inside the setup too"
        fails:
            - "after the load: shows"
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
        reason: "the collect with hide=\"false\" shows the hidden paragraphs it gathers"
        fails:
            - "after the load: shows"
            - "after the load: $c2[3].hidden is"
            - "after the load: $c2[4].hidden is"
    cells:
        ref: "#3846"
        reason: "componentType p is refused: only some tags can be collected"
        fails:
            - "after the load: shows"
            - "after the load: $c1[3].hidden is"
            - "after the load: $c1[4].hidden is"
            - "after the load: $c2[3].hidden is"
            - "after the load: $c2[4].hidden is"
            - "after the load: $c2[3].text is"
            - "after the load: $c2[4].text is"
            - 'after the load: unexpected error cells-bad-collect-type at "<collect name=\"c1\" componentType=\"p\" from=\"$sec\"/>"'
            - 'after the load: unexpected error cells-bad-collect-type at "<collect name=\"c2\" componentType=\"p\" from=\"$sec\" hide=\"false\"/>"'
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

### collect.follows: what a collect gathers follows its source as the document runs

**Statement.** An entry of a collect shows its source as it is now: a point dragged, a value
typed, a value that its definition changes. When a component of its `componentType` appears in its
source or goes away (a repeat's count changes, a collect inside it gathers more), the collect
gathers it or drops it, keeping document order.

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
expectedFailures:
    cells:
        ref: "#3847"
        reason: "a repeat over a collect is refused, so the entries' coordinates and their mean aren't read"
        fails:
            - "after the load: shows"
            - "after the load: $m is"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$c\"'
            - 'after the load: unexpected error cells-unknown-prop at "$q.x"'
            - 'after the load: unexpected error cells-unknown-prop at "$q.y"'
            - "after step 1 (drag): shows"
            - "after step 1 (drag): $m is"
            - 'after step 1 (drag): unexpected error cells-unsupported at "<repeat for=\"$c\"'
            - 'after step 1 (drag): unexpected error cells-unknown-prop at "$q.x"'
            - 'after step 1 (drag): unexpected error cells-unknown-prop at "$q.y"'
            - "after step 2 (drag): shows"
            - "after step 2 (drag): $m is"
            - 'after step 2 (drag): unexpected error cells-unsupported at "<repeat for=\"$c\"'
            - 'after step 2 (drag): unexpected error cells-unknown-prop at "$q.x"'
            - 'after step 2 (drag): unexpected error cells-unknown-prop at "$q.y"'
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
    cells:
        ref: "#3847"
        reason: "a repeat over a collect is refused, so the second graph and what is collected from it are empty"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$c1\"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$c1\"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$c1\"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$c1\"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$c1\"'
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
    cells:
        ref: "#3847"
        reason: "a repeat over a collect is refused, so the second group and what is collected from it are empty"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$c1\"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$c1\"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$c1\"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$c1\"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$c1\"'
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
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] [graph: point, point, point] [graph: point, point, point] (1, 0), (2, 0), (3, 0)" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] [graph: point] [graph: point] (1, 0)" }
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
      diagnostics:
        - { level: info, marks: "$c[3]" }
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
      - 'after step 2 (typeMath): no info at "$c[3]"'
  cells:
    ref: "#3848, #3847, #3075"
    reason: "the collect gathers the number in a case not shown, <sum>$c</sum> has no value, and the index past the end gives no info"
    fails:
      - "after the load: shows"
      - 'after the load: unexpected error cells-no-default-prop at "<sum>$c</sum>"'
      - "after step 1 (typeMath): shows"
      - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<sum>$c</sum>"'
      - "after step 2 (typeMath): shows"
      - 'after step 2 (typeMath): no info at "$c[3]"'
      - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<sum>$c</sum>"'
      - "after step 3 (typeMath): shows"
      - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<sum>$c</sum>"'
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
steps:
  - do: typeMath
    name: mi
    value: "3"
    expect:
      shows: "[3] 1 5, 3, 7 1, 2, 3 1, 3 x 1, 5, 3, 7, 1, 2, 3 1, 3, x 7"
expectedFailures:
  cells:
    ref: "#3849"
    reason: "a collect of maths leaves out a <cumulativeSum>'s entries"
    fails:
      - "after the load: shows"
      - "after step 1 (typeMath): shows"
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
steps:
  - do: typeMath
    name: mi
    value: "3"
    expect:
      shows: "[3] 1, 3, 6 x 1, 3 1, 3, 6, x 3 x 1 5, 3, 7 1, 2, 3 1, 5, 3, 7, 1, 2, 3 7 2 1, 5, 3"
expectedFailures:
  cells:
    ref: "#3849"
    reason: "a collect of maths leaves out a <cumulativeSum>'s entries"
    fails:
      - "after the load: shows"
      - "after step 1 (typeMath): shows"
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
expectedFailures:
  cells:
    ref: "#3849"
    reason: "a collect of maths leaves out a <cumulativeSum>'s entries, and an entry has no styleNumber"
    fails:
      - "after the load: shows"
      - 'after the load: unexpected error cells-unknown-prop at "$c[1].styleNumber"'
      - 'after the load: unexpected error cells-unknown-prop at "$c[4].styleNumber"'
```

### collect.max-number: `maxNumber` keeps the first that many

**Statement.** With `maxNumber`, a collect gathers at most that many components, the first in
document order; with no `maxNumber`, there is no limit. A `maxNumber` larger than what there is
gathers them all, and a `maxNumber` of 0 gathers none (written as `0`, a warning:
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
    cells:
        ref: "#3832"
        reason: "a maxNumber that isn't a literal is refused (cells-banned), with an error box in each collect's place"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"$m\"/>"'
            - 'after the load: unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"2$m\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"$m\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"2$m\"/>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"$m\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"2$m\"/>"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"$m\"/>"'
            - 'after step 3 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"2$m\"/>"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"$m\"/>"'
            - 'after step 4 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"2$m\"/>"'
            - "after step 5 (typeMath): shows"
            - 'after step 5 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"$m\"/>"'
            - 'after step 5 (typeMath): unexpected error cells-banned at "<collect componentType=\"point\" from=\"$g\" maxNumber=\"2$m\"/>"'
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
expectedFailures:
  cells:
    ref: "#3003"
    reason: "a collect has no numItems"
    fails:
      - "after the load: shows"
      - 'after the load: unexpected error cells-unknown-prop at "$c.numItems"'
      - 'after the load: unexpected error cells-unknown-prop at "$c2.numItems"'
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
        reason: "the collect with hide=\"false\" shows the hidden paragraphs it gathers"
        fails:
            - "after the load: shows"
            - "after the load: $c2[3].hidden is"
            - "after the load: $c2[4].hidden is"
    cells:
        ref: "#3846"
        reason: "componentType p is refused: only some tags can be collected"
        fails:
            - "after the load: shows"
            - "after the load: $c1[1].hidden is"
            - "after the load: $c1[3].hidden is"
            - "after the load: $c1[4].hidden is"
            - "after the load: $c2[3].hidden is"
            - "after the load: $c2[4].hidden is"
            - "after the load: $c2[3].text is"
            - "after the load: $c2[4].text is"
            - 'after the load: unexpected error cells-bad-collect-type at "<collect name=\"c1\" componentType=\"p\" from=\"$sec\"/>"'
            - 'after the load: unexpected error cells-bad-collect-type at "<collect name=\"c2\" componentType=\"p\" from=\"$sec\" hide=\"false\"/>"'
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
gathers nothing while it is missing, with an info at the collect (DIAGNOSTICS-2.9). Once the source
is made, the collect gathers what it holds, and when it goes away, the collect is empty again.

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
          diagnostics:
              - { level: info, marks: <collect from="$c.g" componentType="point"/>, code: doenet-w0072 }
expectedFailures:
    cells:
        ref: "#3838"
        reason: "a name in a case with no <else> is an error at the <conditionalContent>, so nothing is collected"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<collect from=\"$c.g\"'
            - 'after the load: unexpected error cells-not-in-interface at "<conditionalContent name=\"c\"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-not-in-interface at "<conditionalContent name=\"c\"'
            - "after step 2 (setBoolean): shows"
            - 'after step 2 (setBoolean): no info at "<collect from=\"$c.g\"'
            - 'after step 2 (setBoolean): unexpected error cells-not-in-interface at "<conditionalContent name=\"c\"'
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
expectedFailures:
    cells:
        ref: "#3868"
        reason: "an extend of a container holding a collect is refused"
        fails:
            - "after the load: shows"
            - "after the load: $g3.c[2] is"
            - "after the load: $g3.c[1].fixed is"
            - 'after the load: unexpected error cells-uncopyable-type at "<graph extend=\"$g2\"'
            - "after step 1 (setBoolean): $g3.c[2] is"
            - "after step 1 (setBoolean): $g3.c[1].fixed is"
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "<graph extend=\"$g2\"'
            - "after step 2 (drag): $g3.c[1] is"
            - "after step 2 (drag): $g3.c[2].fixed is"
            - 'after step 2 (drag): unexpected error cells-uncopyable-type at "<graph extend=\"$g2\"'
            - "after step 3 (setBoolean): $g3.c[1].fixed is"
            - "after step 3 (setBoolean): $g3.c[2].fixed is"
            - 'after step 3 (setBoolean): unexpected error cells-uncopyable-type at "<graph extend=\"$g2\"'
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

### collect.gathers-nothing: a collect the DoenetML shows can gather nothing is a warning

**Statement.** A collect that, by the DoenetML alone, can gather nothing does nothing, so it is a
warning (DIAGNOSTICS-2.1), and it shows nothing: a `maxNumber` written as `0`, a warning at the
attribute; or a source whose content, as written, holds no component of the `componentType` and
nothing that could make one (no repeat, selection, conditional, reference, copy or collect inside
it), a warning at the collect (DIAGNOSTICS-2.4). Where what it gathers depends on values, as when
a repeat inside the source makes its iterations from an input, nothing is said, also while it
gathers nothing.

```yaml case
name: a maxNumber written as 0 is a warning at it
doenetML: |
    <graph name="g"><point>(1,2)</point></graph>
    <p>|<collect from="$g" componentType="point" maxNumber="0"/>|</p>
expect:
    shows: "[graph: point] ||"
    diagnostics:
        - { level: warning, marks: maxNumber="0" }
expectedFailures:
    js:
        ref: "#3887"
        reason: "no warning for a collect that can gather nothing"
        fails:
            - 'after the load: no warning at "maxNumber=\"0\""'
    cells:
        ref: "#3887"
        reason: "no warning for a collect that can gather nothing"
        fails:
            - 'after the load: no warning at "maxNumber=\"0\""'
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
    cells:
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
steps:
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [graph: point, point] |(1, 0), (2, 0)|" }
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
    cells:
        ref: "#3075"
        reason: "the error is marked at the whole collect, not at the attribute"
        fails:
            - 'after the load: no error at "componentType=\"abc\""'
            - 'after the load: unexpected error cells-bad-collect-type at "<collect from=\"$g\" componentType=\"abc\"/>"'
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
