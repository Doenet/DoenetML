# `<collect>`

What a `<collect>` does on its own: the components it gathers (`from` and `componentType`), how it
follows its source as the document runs, `maxNumber`, what it gathers from inside something
hidden, a source made later, an extend of what holds it, and its diagnostics. This is a tag spec
([README](README.md)): each statement has an id from what it says, `collect.component-type`, and
under it the cases that check it, run on the JavaScript core and the cells core.

A collect is a collection, and what every collection does is stated by the principles, and
checked there, with collects among their cases; a statement here names the principle:

- its entries show where it is written, in order (PLACEMENT-1.1), separated by commas, or by
  spaces with `displayWithCommas="false"`, which was written `asList` (LISTS-1.1);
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
a repeat, and the entries of another collect. A component of any tag can be collected: values,
graphical objects, inputs, buttons and content such as a `<p>`, which is shown as its source is,
with what is hidden in it hidden.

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
        ref: "#NEW-cells-collect-types"
        reason: "a tag built on componentType (a triangle for polygon) isn't collected"
        fails:
            - "after the load: shows"
```

```yaml case
name: a paragraph is collected as it is shown, what is hidden in it hidden
doenetML: |
    <section name="sec">
      <p name="p1">Hidden text: <text hide>secret</text></p>
      <p extend="$p1"/>
      <p hide>top secret</p>
    </section>
    <collect componentType="p" from="$sec"/>
expect:
    shows: "Hidden text: Hidden text: Hidden text: Hidden text:"
expectedFailures:
    cells:
        ref: "#NEW-cells-collect-types"
        reason: "componentType p is refused: only some tags can be collected"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-bad-collect-type at "<collect componentType=\"p\"'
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
      name: p1a
      to: [2, 0]
      expect: { shows: "[graph: point, point] [graph: point, point, point] (2, 0), (-7, 5), (2, 0), (4, 2), (5, -7)" }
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
name: a collect follows a repeat's count, and a repeat over it, and a collect of that
doenetML: |
    <mathInput name="length" prefill="2"/>
    <mathInput name="mult" prefill="2"/>
    <setup><collect componentType="point" from="$r1" name="c1"/></setup>
    <div name="d">
      <graph><repeatForSequence name="r1" length="$length" valueName="x"><point>($x, $mult$x)</point></repeatForSequence></graph>
      <graph><repeat for="$c1" valueName="pt"><point>($pt.x+1, 1.5$pt.y)</point></repeat></graph>
    </div>
    <graph name="g3"><collect componentType="point" from="$d"/></graph>
    <p><collect componentType="point" from="$g3"/></p>
expect:
    shows: "[2] [2] [graph: point, point] [graph: point, point] [graph: point, point, point, point] (1, 2), (2, 4), (2, 3), (3, 6)"
steps:
    - do: typeMath
      name: length
      value: "3"
      expect:
          shows: "[3] [2] [graph: point, point, point] [graph: point, point, point] [graph: point, point, point, point, point, point] (1, 2), (2, 4), (3, 6), (2, 3), (3, 6), (4, 9)"
    - do: typeMath
      name: mult
      value: "0.5"
      expect:
          shows: "[3] [0.5] [graph: point, point, point] [graph: point, point, point] [graph: point, point, point, point, point, point] (1, 0.5), (2, 1), (3, 1.5), (2, 0.75), (3, 1.5), (4, 2.25)"
    - do: typeMath
      name: length
      value: "1"
      expect:
          shows: "[1] [0.5] [graph: point] [graph: point] [graph: point, point] (1, 0.5), (2, 0.75)"
expectedFailures:
    cells:
        ref: "#NEW-cells-collect-as-list"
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

### collect.max-number: `maxNumber` keeps the first that many

**Statement.** With `maxNumber`, a collect gathers at most that many components, the first in
document order; with no `maxNumber`, there is no limit. A `maxNumber` larger than what there is
gathers them all.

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
        ref: "#3075"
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
expectedFailures:
    cells:
        ref: "#3015"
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
            - 'after step 2 (drag): unexpected error cells-uncopyable-type at "<graph extend=\"$g2\"'
```

## Diagnostics

### collect.no-component-type: a collect with no `componentType` collects nothing, with a warning

**Statement.** A `<collect>` with no `componentType` gathers nothing and shows nothing. It is a
warning at the collect, which says to write the tag to collect (DIAGNOSTICS-2.1: valid, but it does
nothing).

```yaml case
name: no componentType collects nothing, with a warning
doenetML: |
    <graph name="g"><point>(1,2)</point></graph>
    <p>|<collect from="$g"/>|</p>
expect:
    shows: "[graph: point] ||"
    diagnostics:
        - { level: warning, marks: <collect from="$g"/>, code: doenet-w0252 }
expectedFailures:
    cells:
        ref: "#3003"
        reason: "an error at the collect, with an error box, where a warning belongs"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<collect from=\"$g\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect from=\"$g\"/>"'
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
        ref: "#NEW-collect-unknown-type"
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
        ref: "#NEW-collect-no-source-twice"
        reason: "a second diagnostic, a warning that no source was found, at the collect"
        fails:
            - 'after the load: unexpected warning doenet-w0072 at "<collect from=\"$nothing\"'
```
