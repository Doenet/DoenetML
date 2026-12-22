# `<slider>`

What a `<slider>` does: the values it takes, where it starts, what it is bound to, and what is drawn
with it. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`slider.value`, and under it the cases that check it, run on the JavaScript core and the cells core.
What a slider shares with the other inputs is stated by the principles; a statement here names the
principle:

- a bare reference to a slider is its value (REFERENCES-1.3); an extend is the slider again
  (REFERENCES-1.3), and a copy another one (COPIES-1.1);
- its label is its `<label>` child, or its name with `labelIsName` (INHERITANCE-1.9);
- `disabled` and `fixed` keep it where it is (INHERITANCE-1.4, INHERITANCE-1.1), on it or on what holds
  it (INHERITANCE-1.5);
- a reload keeps where the reader left it (SAVING-2.1).

Not stated here: `<markers>` (#1164), `height`, which nothing reads (#1790), its style (#2292), and
the buttons `showControls` adds and `rotateTickLabels`, which `renders` doesn't describe. Its short
description, and its diagnostic when it has no name (#4248), are the `<shortDescription>` spec's
(`shortDescription.slider`, DIAGNOSTICS-1.3).

`shows` doesn't show a slider: a case reads where its handle is, and what is drawn with it, by
`renders` (`value`, `valueShown`, `label`, `ticks`, `width`; its `shortDescription` is the
`<shortDescription>` spec's), and its `$s` as any value.

## The value

### slider.value: a slider takes the values from `from` to `to` by `step`, and moves to the nearest

**Statement.** A `<slider>` takes the values `from`, `from` plus `step`, and so on, up to `to`: 0 to
10 by 1 unless written. When no whole number of steps reaches `to`, its last value is the last one
below `to`. It starts at `from`, or at its `initialValue` (slider.initial-value). Moved anywhere,
its handle goes to the nearest value it takes (halfway between two, the larger), so it never leaves
its range. `$s` and `$s.value` are the value it is at, and `$s.from`, `$s.to` and `$s.step` are its
range and step. A slider whose `from` equals `to` has one value, and is valid.

```yaml case
name: a slider goes from 0 to 10 by 1 unless written, starts at its first value, and moves to the nearest value
doenetML: <slider name="s"/><p name="p">$s</p>
expect:
    renders:
        s: { kind: slider, value: 0 }
    references:
        - { ref: $s.from, value: 0 }
        - { ref: $s.to, value: 10 }
        - { ref: $s.step, value: 1 }
steps:
    - do: slide
      name: s
      to: 2.6
      expect:
          showsOf: [{ name: p, shows: "3" }]
          renders: { s: { value: 3 } }
    - do: slide
      name: s
      to: 6.5
      expect: { renders: { s: { value: 7 } } }
    - do: slide
      name: s
      to: 99
      expect: { renders: { s: { value: 10 } } }
    - do: slide
      name: s
      to: -5
      expect: { renders: { s: { value: 0 } } }
    - do: slide
      name: s
      to: 4
      expect: { references: [{ ref: $s, value: 4 }, { ref: $s.value, value: 4 }] }
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "4" }]
          renders: { s: { value: 4 } }
```

```yaml case
name: a slider with its own range and step, which ends at its last whole step
doenetML: |
    <slider name="s" from="2" to="12" step="3"/>
    <slider name="d" from="-1" to="1" step="0.1"/>
    <slider name="r" from="0" to="2pi" step="pi/4"/>
    <slider name="e" from="3" to="3"/>
expect:
    renders:
        s: { value: 2 }
        d: { value: -1 }
        r: { value: 0 }
        e: { value: 3 }
    diagnostics: []
steps:
    - do: slide
      name: s
      to: 12
      expect: { renders: { s: { value: 11 } } }
    - do: slide
      name: d
      to: 0.32
      expect: { renders: { d: { value: 0.3 } } }
    - do: slide
      name: r
      to: 3
      expect: { renders: { r: { value: 3.141592653589793 } } }
    - do: slide
      name: e
      to: 8
      expect: { renders: { e: { value: 3 } } }
```

```yaml case
name: what is written from a slider follows it
principle: REFERENCES-1.3
doenetML: |
    <slider name="s" from="0" to="5"/>
    <graph><point name="P">($s, 1)</point></graph>
    <p name="p">$s^2 <math simplify>$s x</math></p>
expect:
    renders: { P: { coords: [0, 1] } }
steps:
    - do: slide
      name: s
      to: 3
      expect:
          renders: { P: { coords: [3, 1] } }
          showsOf: [{ name: p, shows: "3^2 3 x" }]
    - do: drag
      name: P
      to: [4.2, 9]
      expect:
          renders: { P: { coords: [4, 9] }, s: { value: 4 } }
```

```yaml case
name: an extend of a slider is the slider, a copy another one
principle: [REFERENCES-1.3, COPIES-1.1]
doenetML: <slider name="s" from="0" to="20" step="2"/><slider name="e" extend="$s"/><slider name="c" copy="$s"/>
expect:
    renders: { s: { value: 0 }, e: { value: 0 }, c: { value: 0 } }
steps:
    - do: slide
      name: e
      to: 6
      expect: { renders: { s: { value: 6 }, e: { value: 6 }, c: { value: 0 } } }
    - do: slide
      name: c
      to: 13
      expect: { renders: { s: { value: 6 }, e: { value: 6 }, c: { value: 14 } } }
```

### slider.initial-value: `initialValue` is where a slider starts, read once

**Statement.** `initialValue` is where the handle is when the page loads: at the value nearest to
it. It is read once, at load, kept through a reload, and never written back to, as on a value tag
(COPIES-1.7, decided on #3250): a change of the value it was read from doesn't move the slider, and
the reader's move doesn't change that value. To tie the two together, use `bindValueTo`
(slider.bound). An `initialValue` the DoenetML shows isn't a number, or in a slider of texts isn't
one of them, is an error at the attribute, and the slider starts at its first value
(DIAGNOSTICS-2.8). A slider with `bindValueTo` shows what it is bound to, and its `initialValue`
isn't used, with no diagnostic, as a bound input's `prefill` isn't (INTERACTION-1.1).

```yaml case
name: an initial value is where the slider starts, at the nearest value it takes
doenetML: |
    <slider name="a" initialValue="7"/><slider name="b" initialValue="7.4"/>
    <slider name="c" initialValue="20"/><slider name="d" from="2" initialValue="-3"/>
expect:
    renders: { a: { value: 7 }, b: { value: 7 }, c: { value: 10 }, d: { value: 2 } }
steps:
    - do: slide
      name: a
      to: 2.8
      expect: { renders: { a: { value: 3 } } }
    - do: reload
      expect: { renders: { a: { value: 3 }, b: { value: 7 } } }
```

```yaml case
name: an initial value from a reference is read once, at load, and never written back
principle: COPIES-1.7
doenetML: |
    <number name="n">3</number><slider name="s" initialValue="$n"/><slider name="t" initialValue="$n"/>
    <updateValue name="u" target="$n" newValue="8"/>
expect:
    renders: { s: { value: 3 }, t: { value: 3 } }
steps:
    - do: slide
      name: s
      to: 6
      expect:
          renders: { s: { value: 6 } }
          references: [{ ref: $n, value: 3 }]
    - do: click
      name: u
      expect:
          renders: { s: { value: 6 }, t: { value: 3 } }
          references: [{ ref: $n, value: 8 }]
    - do: reload
      expect:
          renders: { s: { value: 6 }, t: { value: 3 } }
expectedFailures:
    js:
        ref: "#4260"
        reason: "an unmoved slider follows the value"
        fails:
            - "after step 2 (click): renders t: value"
            - "after step 3 (reload): renders t: value"
    cells:
        ref: "#4232, #4260"
        reason: "the reference is a binding, both ways"
        fails:
            - "after step 1 (slide): $n is"
            - "after step 2 (click): renders s: value"
            - "after step 2 (click): renders t: value"
            - "after step 3 (reload): renders s: value"
            - "after step 3 (reload): renders t: value"
```

```yaml case
name: an initial value that isn't a number is an error, and the slider starts at from
principle: DIAGNOSTICS-2.8
doenetML: <slider name="s" from="2" initialValue="x"/>
expect:
    renders: { s: { value: 2 } }
    diagnostics: [{ level: error, marks: initialValue="x" }]
expectedFailures:
    js:
        ref: "#3072"
        reason: "no error"
        fails:
            - 'after the load: no error at "initialValue=\"x\""'
    cells:
        ref: "#3075"
        reason: "an error at the whole slider, which is not made"
        fails:
            - "after the load: renders s: it is"
            - 'after the load: no error at "initialValue=\"x\""'
            - 'after the load: unexpected error cells-bad-attribute-value at "<slider name=\"s\"'
```

```yaml case
name: a bound slider's initial value isn't used
doenetML: <number name="n">3</number><slider name="s" bindValueTo="$n" initialValue="5"/>
expect:
    renders: { s: { value: 3 } }
    references: [{ ref: $n, value: 3 }]
```

### slider.bound: a slider bound to a value shows the nearest value it takes, and writes to it when moved

**Statement.** A slider with `bindValueTo` shows the value it takes nearest to the bound one, and
moving it writes the value it moves to (INTERACTION-1.1, INTERACTION-2.3). What is written in it is
its values, not a binding (slider.items). A bound value it doesn't take (3.4 on a slider of whole
numbers, 30 on one that ends at 10) is left as it is until the slider is moved. When it is itself an
input, what is typed there stays as typed; what another input bound to the same value writes there
is snapped to the nearest value (INTERACTION-2.3). On a slider of numbers, a `<text>` is read as a
number, and written as one. While the bound value is blank, or isn't one the slider can read, the
slider is at its first value (`from`, unless its values are written in it), and `$s` is that value;
the bound value is again left alone. A change goes back through a formula as any input's does, and
one that can't snaps the slider back (INTERACTION-1.3, INTERACTION-2.2); a binding the DoenetML
shows can never write is a warning at the slider (INTERACTION-1.1). An input bound to the slider, or
an `<updateValue>` that names it, moves it to the nearest value (ACTIONS-1.2).

```yaml case
name: a bound slider shows the nearest value it takes, and writes it only when moved
principle: INTERACTION-2.3
doenetML: |
    <number name="n">3.4</number><slider name="s" bindValueTo="$n"/>
    <number name="big">30</number><slider name="t" bindValueTo="$big"/>
expect:
    renders: { s: { value: 3 }, t: { value: 10 } }
    references: [{ ref: $n, value: 3.4 }, { ref: $big, value: 30 }]
steps:
    - do: slide
      name: s
      to: 7.2
      expect:
          renders: { s: { value: 7 } }
          references: [{ ref: $n, value: 7 }]
    - do: slide
      name: t
      to: 6
      expect:
          renders: { t: { value: 6 } }
          references: [{ ref: $big, value: 6 }]
```

```yaml case
name: a slider bound to a value that isn't a number, or is blank, sits at from until it is one
doenetML: |
    <mathInput name="mi"/><slider name="s" from="2" bindValueTo="$mi"/><p name="p">$s</p>
expect:
    renders: { s: { value: 2 } }
    showsOf: [{ name: p, shows: "2" }]
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { renders: { s: { value: 5 } } }
    - do: typeMath
      name: mi
      value: x
      expect:
          renders: { s: { value: 2 } }
          showsOf: [{ name: mi, shows: "[x]" }]
    - do: slide
      name: s
      to: 6
      expect:
          renders: { s: { value: 6 } }
          showsOf: [{ name: mi, shows: "[6]" }]
```

```yaml case
name: a slider bound to a formula writes back through it, and one bound to what never changes doesn't move, with a warning
principle: [INTERACTION-1.1, INTERACTION-1.3, INTERACTION-2.2]
doenetML: |
    <number name="n">3</number><slider name="s" bindValueTo="$n+1"/>
    <number name="f" fixed>2</number><slider name="t" bindValueTo="$f"/>
expect:
    renders: { s: { value: 4 }, t: { value: 2 } }
    diagnostics: [{ level: warning, marks: '<slider name="t" bindValueTo="$f"/>' }]
steps:
    - do: slide
      name: s
      to: 7
      expect:
          renders: { s: { value: 7 } }
          references: [{ ref: $n, value: 6 }]
          diagnostics: [{ level: warning, marks: '<slider name="t" bindValueTo="$f"/>' }]
    - do: slide
      name: t
      to: 7
      expect:
          renders: { t: { value: 2 } }
          references: [{ ref: $f, value: 2 }]
          diagnostics: [{ level: warning, marks: '<slider name="t" bindValueTo="$f"/>' }]
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at a binding that can never write"
        fails:
            - 'after the load: no warning at "<slider name=\"t\" bindValueTo=\"$f\"/>"'
            - 'after step 1 (slide): no warning at "<slider name=\"t\" bindValueTo=\"$f\"/>"'
            - 'after step 2 (slide): no warning at "<slider name=\"t\" bindValueTo=\"$f\"/>"'
    cells:
        ref: "#3178"
        reason: "no warning at a binding that can never write"
        fails:
            - 'after the load: no warning at "<slider name=\"t\" bindValueTo=\"$f\"/>"'
            - 'after step 1 (slide): no warning at "<slider name=\"t\" bindValueTo=\"$f\"/>"'
            - 'after step 2 (slide): no warning at "<slider name=\"t\" bindValueTo=\"$f\"/>"'
```

```yaml case
name: a value typed in the input a slider is bound to stays as typed, and one entered in an input bound to the slider reaches both
principle: INTERACTION-1.2
doenetML: |
    <mathInput name="mi0"/><slider name="s" bindValueTo="$mi0"/><mathInput name="mi" bindValueTo="$s"/>
expect:
    shows: "[] [0]"
    renders: { s: { value: 0 } }
steps:
    - do: typeMath
      name: mi0
      value: "8.7"
      expect: { shows: "[8.7] [9]", renders: { s: { value: 9 } } }
    - do: typeMath
      name: mi
      value: "4.2"
      expect: { shows: "[4] [4]", renders: { s: { value: 4 } } }
    - do: typeMath
      name: mi0
      value: "999"
      expect: { shows: "[999] [10]", renders: { s: { value: 10 } } }
    - do: slide
      name: s
      to: 6
      expect: { shows: "[6] [6]", renders: { s: { value: 6 } } }
```

```yaml case
name: a slider bound to a coordinate of a point moves it, and follows a drag
principle: INTERACTION-1.2
doenetML: |
    <graph><point name="P">(1,2)</point><point name="Q">(1,2)<constrainToGrid dx="2"/></point></graph>
    <slider name="s" bindValueTo="$P.x"/><slider name="t" bindValueTo="$Q.x"/>
expect:
    renders: { s: { value: 1 }, t: { value: 2 } }
steps:
    - do: slide
      name: s
      to: 6
      expect: { renders: { P: { coords: [6, 2] } } }
    - do: drag
      name: P
      to: [3, 5]
      expect: { renders: { s: { value: 3 } } }
    - do: slide
      name: t
      to: 5
      expect: { renders: { Q: { coords: [6, 2] }, t: { value: 6 } } }
```

```yaml case
name: an input bound to a slider, or an action, moves it to the nearest value
principle: [INTERACTION-2.3, ACTIONS-1.2]
doenetML: |
    <slider name="s"/><mathInput name="mi" bindValueTo="$s"/>
    <updateValue name="u" target="$s" newValue="44"/><updateValue name="w" target="$s" newValue="$s-1"/>
expect:
    renders: { s: { value: 0 } }
    showsOf: [{ name: mi, shows: "[0]" }]
steps:
    - do: typeMath
      name: mi
      value: "4.2"
      expect:
          renders: { s: { value: 4 } }
          showsOf: [{ name: mi, shows: "[4]" }]
    - do: typeMath
      name: mi
      value: x
      expect:
          renders: { s: { value: 4 } }
          showsOf: [{ name: mi, shows: "[4]" }]
    - do: click
      name: u
      expect: { renders: { s: { value: 10 } } }
    - do: click
      name: w
      expect: { renders: { s: { value: 9 } } }
```

```yaml case
name: a reference written in a slider is one of its values, not a binding
doenetML: <number name="n">3</number><slider name="s">$n</slider>
expect:
    renders: { s: { value: 3 } }
steps:
    - do: slide
      name: s
      to: 5
      expect:
          renders: { s: { value: 3 } }
          references: [{ ref: $n, value: 3 }]
expectedFailures:
    cells:
        ref: "#4271"
        reason: "the number written in it is ignored, and the slider goes from 0 to 10"
        fails:
            - "after the load: renders s: value"
            - "after step 1 (slide): renders s: value"
```

```yaml case
name: a slider bound to a text reads it as a number, and writes one
principle: INTERACTION-1.1
doenetML: <text name="t">4</text><slider name="s" bindValueTo="$t"/>
expect:
    renders: { s: { value: 4 } }
steps:
    - do: slide
      name: s
      to: 6
      expect:
          renders: { s: { value: 6 } }
          references: [{ ref: $t, value: "6" }]
expectedFailures:
    cells:
        ref: "#4262"
        reason: "a slider bound to a text is refused"
        fails:
            - "after the load: renders s: it is"
            - 'after the load: unexpected error cells-value-does-not-fit at "<slider name=\"s\"'
            - "after step 1 (slide): Error"
```

### slider.range: a slider follows its range and its step

**Statement.** `from`, `to` and `step` may come from other values, and the slider follows them. A
change that leaves it at a value it no longer takes moves it to the nearest one it does. The value
the reader left it at, or its initial value, is kept meanwhile: when the range takes it again, the
slider goes back to it. A slider with no initial value that hasn't been moved is at `from`, and
follows it. While a value gives `from`, `to` or `step` a blank, or something that isn't a number,
that attribute is read as not written, with an info at it (DIAGNOSTICS-2.2, DIAGNOSTICS-2.8).

```yaml case
name: a slider follows its range and step as they change, and goes back to its value when it can
doenetML: |
    <mathInput name="a" prefill="0"/><mathInput name="b" prefill="10"/><mathInput name="st" prefill="1"/>
    <slider name="s" from="$a" to="$b" step="$st" initialValue="8"/>
expect:
    renders: { s: { value: 8 } }
steps:
    - do: typeMath
      name: b
      value: "5"
      expect: { renders: { s: { value: 5 } } }
    - do: typeMath
      name: b
      value: "10"
      expect: { renders: { s: { value: 8 } } }
    - do: typeMath
      name: a
      value: "9"
      expect: { renders: { s: { value: 9 } } }
    - do: typeMath
      name: a
      value: "0"
      expect: { renders: { s: { value: 8 } } }
    - do: typeMath
      name: st
      value: "3"
      expect: { renders: { s: { value: 9 } } }
```

```yaml case
name: where the reader left a slider is kept while its range leaves it out
doenetML: |
    <mathInput name="b" prefill="10"/><slider name="s" to="$b"/>
expect:
    renders: { s: { value: 0 } }
steps:
    - do: slide
      name: s
      to: 7
      expect: { renders: { s: { value: 7 } } }
    - do: typeMath
      name: b
      value: "5"
      expect: { renders: { s: { value: 5 } } }
    - do: typeMath
      name: b
      value: "10"
      expect: { renders: { s: { value: 7 } } }
```

```yaml case
name: a slider with no initial value that hasn't been moved is at from, and follows it
doenetML: |
    <mathInput name="a" prefill="5"/><slider name="s" from="$a" to="20"/>
expect:
    renders: { s: { value: 5 } }
steps:
    - do: typeMath
      name: a
      value: "0"
      expect: { renders: { s: { value: 0 } } }
    - do: typeMath
      name: a
      value: "7"
      expect: { renders: { s: { value: 7 } } }
    - do: slide
      name: s
      to: 12
      expect: { renders: { s: { value: 12 } } }
    - do: typeMath
      name: a
      value: "2"
      expect: { renders: { s: { value: 12 } } }
```

```yaml case
name: a from, a to or a step that is blank, or isn't a number yet, is read as not written, with an info
principle: [DIAGNOSTICS-2.2, DIAGNOSTICS-2.8]
doenetML: |
    <mathInput name="f"/><mathInput name="b"/><mathInput name="st" prefill="x"/>
    <slider name="s" from="$f" initialValue="4"/><slider name="t" to="$b" initialValue="4"/><slider name="u" step="$st" initialValue="4"/>
expect:
    renders: { s: { value: 4 }, t: { value: 4 }, u: { value: 4 } }
    diagnostics:
        - { level: info, marks: from="$f" }
        - { level: info, marks: to="$b" }
        - { level: info, marks: step="$st" }
steps:
    - do: typeMath
      name: b
      value: "3"
      expect:
          renders: { t: { value: 3 } }
          diagnostics:
              - { level: info, marks: from="$f" }
              - { level: info, marks: step="$st" }
expectedFailures:
    js:
        ref: "#4270"
        reason: "no value, or one below the range, with no info"
        fails:
            - "after the load: renders s: value"
            - "after the load: renders t: value"
            - "after the load: renders u: value"
            - 'after the load: no info at "from=\"$f\""'
            - 'after the load: no info at "to=\"$b\""'
            - 'after the load: no info at "step=\"$st\""'
            - 'after step 1 (typeMath): no info at "from=\"$f\""'
            - 'after step 1 (typeMath): no info at "step=\"$st\""'
    cells:
        ref: "#4270"
        reason: "no value, or the first one, with no info"
        fails:
            - "after the load: renders s: value"
            - "after the load: renders t: value"
            - "after the load: renders u: value"
            - 'after the load: no info at "from=\"$f\""'
            - 'after the load: no info at "to=\"$b\""'
            - 'after the load: no info at "step=\"$st\""'
            - 'after step 1 (typeMath): no info at "from=\"$f\""'
            - 'after step 1 (typeMath): no info at "step=\"$st\""'
```

### slider.impossible: a step of 0 or less, or a `from` above `to`, can't work

**Statement.** A `step` of 0 or less is an error at the `step`, and the slider is made as if it
weren't written, with a step of 1 (DIAGNOSTICS-2.8). A `from` above `to` is an error at the slider,
with an error box in its place: neither attribute alone is wrong. When a value decides either, the
slider stays at `from`, whatever the reader does, with an info at the `step` or at the slider
(DIAGNOSTICS-2.2). For the `step`, this is an exception to reading the attribute as not written
(DIAGNOSTICS-2.8). When the values can work again the info goes, and the slider goes back to where
it was. Decided on #3250.

```yaml case
name: a step of 0 or less is an error, and the slider's step is 1
principle: DIAGNOSTICS-2.8
doenetML: <slider name="a" step="0"/><slider name="b" step="-1"/>
expect:
    renders: { a: { value: 0 }, b: { value: 0 } }
    diagnostics: [{ level: error, marks: step="0" }, { level: error, marks: step="-1" }]
steps:
    - do: slide
      name: a
      to: 4.2
      expect: { renders: { a: { value: 4 } } }
    - do: slide
      name: b
      to: 4.2
      expect: { renders: { b: { value: 4 } } }
expectedFailures:
    js:
        ref: "#4261"
        reason: "no error, and the slider stays at 0"
        fails:
            - 'after the load: no error at "step=\"0\""'
            - 'after the load: no error at "step=\"-1\""'
            - "after step 1 (slide): renders a: value"
            - "after step 2 (slide): renders b: value"
    cells:
        ref: "#4261"
        reason: "no error; a step of 0 holds the slider at 0, and one of -1 sends it to 10"
        fails:
            - 'after the load: no error at "step=\"0\""'
            - 'after the load: no error at "step=\"-1\""'
            - "after step 1 (slide): renders a: value"
            - "after step 2 (slide): renders b: value"
```

```yaml case
name: a from above to is an error, with an error box in the slider's place
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-1.2]
doenetML: <p name="p">a</p><slider name="s" from="10" to="0"/>
expect:
    shows: a ⟦⟧
    diagnostics: [{ level: error, marks: <slider name="s" from="10" to="0"/> }]
expectedFailures:
    js:
        ref: "#4261"
        reason: "the slider is made, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<slider name=\"s\" from=\"10\" to=\"0\"/>"'
    cells:
        ref: "#4261"
        reason: "the slider is made, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<slider name=\"s\" from=\"10\" to=\"0\"/>"'
```

```yaml case
name: a range or a step a value makes impossible holds the slider at from, with an info, until it is possible
principle: [DIAGNOSTICS-2.2, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="b" prefill="10"/><mathInput name="st" prefill="1"/>
    <slider name="s" from="3" to="$b" step="$st" initialValue="8"/>
expect:
    renders: { s: { value: 8 } }
steps:
    - do: typeMath
      name: b
      value: "1"
      expect:
          renders: { s: { value: 3 } }
          diagnostics: [{ level: info, marks: '<slider name="s" from="3" to="$b" step="$st" initialValue="8"/>' }]
    - do: slide
      name: s
      to: 2
      expect:
          renders: { s: { value: 3 } }
          diagnostics: [{ level: info, marks: '<slider name="s" from="3" to="$b" step="$st" initialValue="8"/>' }]
    - do: typeMath
      name: b
      value: "10"
      expect: { renders: { s: { value: 8 } } }
    - do: typeMath
      name: st
      value: "0"
      expect:
          renders: { s: { value: 3 } }
          diagnostics: [{ level: info, marks: step="$st" }]
    - do: typeMath
      name: st
      value: "-1"
      expect:
          renders: { s: { value: 3 } }
          diagnostics: [{ level: info, marks: step="$st" }]
    - do: typeMath
      name: st
      value: "1"
      expect: { renders: { s: { value: 8 } } }
expectedFailures:
    js:
        ref: "#4261"
        reason: "no info, and the slider goes below from"
        fails:
            - "after step 1 (typeMath): renders s: value"
            - 'after step 1 (typeMath): no info at "<slider name=\"s\" from=\"3\" to=\"$b\" step=\"$st\" initialValue=\"8\"/>"'
            - "after step 2 (slide): renders s: value"
            - 'after step 2 (slide): no info at "<slider name=\"s\" from=\"3\" to=\"$b\" step=\"$st\" initialValue=\"8\"/>"'
            - 'after step 4 (typeMath): no info at "step=\"$st\""'
            - 'after step 5 (typeMath): no info at "step=\"$st\""'
    cells:
        ref: "#4261"
        reason: "no info, and the slider leaves from, and keeps a move made meanwhile"
        fails:
            - "after step 1 (typeMath): renders s: value"
            - 'after step 1 (typeMath): no info at "<slider name=\"s\" from=\"3\" to=\"$b\" step=\"$st\" initialValue=\"8\"/>"'
            - "after step 2 (slide): renders s: value"
            - 'after step 2 (slide): no info at "<slider name=\"s\" from=\"3\" to=\"$b\" step=\"$st\" initialValue=\"8\"/>"'
            - "after step 3 (typeMath): renders s: value"
            - 'after step 4 (typeMath): no info at "step=\"$st\""'
            - "after step 5 (typeMath): renders s: value"
            - 'after step 5 (typeMath): no info at "step=\"$st\""'
            - "after step 6 (typeMath): renders s: value"
```

## Values written in it

### slider.items: the numbers, or the texts, written in a slider are its values

**Statement.** A slider holding `<number>`s takes them as its values, in increasing order whatever
the order they are written in; its handle goes to the nearest. With `type="text"` it takes the texts
written in it, in the order written, and `$s` is a text. `from`, `to` and `step` do nothing on a
slider with values written in it, or on one of texts: each is a warning at the attribute
(DIAGNOSTICS-2.8). `$s.items` is the list of its values and `$s.numItems` how many there are, of a
slider given `from`, `to` and `step` too (PROPERTIES-1.1).

```yaml case
name: numbers written in a slider are its values, in order, and it moves to the nearest
doenetML: <slider name="s"><number>1</number><number>5</number><number>2</number></slider><p name="p">$s.items</p>
expect:
    renders: { s: { value: 1 } }
    references: [{ ref: $s.numItems, value: 3 }]
    showsOf: [{ name: p, shows: "1, 2, 5" }]
steps:
    - do: slide
      name: s
      to: 3
      expect: { renders: { s: { value: 2 } } }
    - do: slide
      name: s
      to: 4
      expect: { renders: { s: { value: 5 } } }
    - do: slide
      name: s
      to: 9
      expect: { renders: { s: { value: 5 } } }
    - do: slide
      name: s
      to: -5
      expect: { renders: { s: { value: 1 } } }
expectedFailures:
    cells:
        ref: "#2997"
        reason: "the numbers written in it aren't read, and it has no items or numItems"
        fails:
            - "after the load: p shows"
            - "after the load: renders s: value"
            - "after the load: $s.numItems is"
            - 'after the load: unexpected error cells-unknown-prop at "$s.items"'
            - "after step 1 (slide): renders s: value"
            - 'after step 1 (slide): unexpected error cells-unknown-prop at "$s.items"'
            - "after step 2 (slide): renders s: value"
            - 'after step 2 (slide): unexpected error cells-unknown-prop at "$s.items"'
            - "after step 3 (slide): renders s: value"
            - 'after step 3 (slide): unexpected error cells-unknown-prop at "$s.items"'
            - "after step 4 (slide): renders s: value"
            - 'after step 4 (slide): unexpected error cells-unknown-prop at "$s.items"'
```

```yaml case
name: a slider of texts takes the texts written in it, in order
doenetML: |
    <slider name="s" type="text"><label>fruit</label><text>pear</text><text>apple</text><text>hello world</text></slider>
    <slider name="t" type="text" initialValue="b"><text>a</text><text>b</text></slider>
    <p name="p">$s</p><p name="q">$s.items</p>
expect:
    renders: { s: { value: pear, label: fruit }, t: { value: b } }
    showsOf: [{ name: q, shows: "pear, apple, hello world" }]
steps:
    - do: slide
      name: s
      to: hello world
      expect:
          renders: { s: { value: hello world, valueShown: hello world } }
          showsOf: [{ name: p, shows: hello world }]
expectedFailures:
    cells:
        ref: "#2997"
        reason: "a slider takes no type, and has no items"
        fails:
            - "after the load: q shows"
            - "after the load: renders s: value"
            - "after the load: renders t: it is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<slider name=\"s\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<slider name=\"t\"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.items"'
            - "after step 1 (slide): p shows"
            - "after step 1 (slide): renders s: value"
            - "after step 1 (slide): renders s: valueShown"
            - 'after step 1 (slide): unexpected error cells-unsupported-attribute at "<slider name=\"s\"'
            - 'after step 1 (slide): unexpected error cells-bad-attribute-value at "<slider name=\"t\"'
            - 'after step 1 (slide): unexpected error cells-unknown-prop at "$s.items"'
```

```yaml case
name: from, to and step on a slider of texts do nothing, with a warning at each
principle: DIAGNOSTICS-2.8
doenetML: <slider name="s" type="text" from="1" to="2" step="3"><text>a</text></slider>
expect:
    renders: { s: { value: a } }
    diagnostics:
        - { level: warning, marks: from="1" }
        - { level: warning, marks: to="2" }
        - { level: warning, marks: step="3" }
expectedFailures:
    cells:
        ref: "#2997"
        reason: "a slider takes no type, so it reads from, to and step"
        fails:
            - "after the load: renders s: value"
            - 'after the load: no warning at "from=\"1\""'
            - 'after the load: no warning at "to=\"2\""'
            - 'after the load: no warning at "step=\"3\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "<slider name=\"s\"'
```

```yaml case
name: from, to and step on a slider holding numbers do nothing, with a warning at each
principle: DIAGNOSTICS-2.8
doenetML: <slider name="s" from="1" to="20" step="3"><number>2</number><number>6</number></slider>
expect:
    renders: { s: { value: 2 } }
    diagnostics:
        - { level: warning, marks: from="1" }
        - { level: warning, marks: to="20" }
        - { level: warning, marks: step="3" }
expectedFailures:
    js:
        ref: "#4271"
        reason: "they are ignored with no warning"
        fails:
            - 'after the load: no warning at "from=\"1\""'
            - 'after the load: no warning at "to=\"20\""'
            - 'after the load: no warning at "step=\"3\""'
    cells:
        ref: "#4271"
        reason: "the numbers are ignored, and from, to and step are used, with no warning"
        fails:
            - "after the load: renders s: value"
            - 'after the load: no warning at "from=\"1\""'
            - 'after the load: no warning at "to=\"20\""'
            - 'after the load: no warning at "step=\"3\""'
```

```yaml case
name: an initial value that isn't one of a slider's texts is an error, and the slider starts at its first
principle: DIAGNOSTICS-2.8
doenetML: <slider name="t" type="text" initialValue="z"><text>a</text><text>b</text></slider>
expect:
    renders: { t: { value: a } }
    diagnostics: [{ level: error, marks: initialValue="z" }]
expectedFailures:
    js:
        ref: "#3072"
        reason: "no error"
        fails:
            - 'after the load: no error at "initialValue=\"z\""'
    cells:
        ref: "#2997, #3075"
        reason: "a slider takes no type, so any text is an error, at the whole slider, which is not made"
        fails:
            - "after the load: renders t: it is"
            - 'after the load: no error at "initialValue=\"z\""'
            - 'after the load: unexpected error cells-bad-attribute-value at "<slider name=\"t\"'
```

```yaml case
name: lists made from a slider's items
principle: TYPES-2.1
doenetML: |
    <slider name="sn"><number>5</number><number>3</number></slider>
    <slider name="st" type="text"><text>a b</text><text>c</text></slider>
    <p name="p"><list extend="$sn.items" name="nl"/> $nl.numItems <list extend="$st.items" name="tl"/> $tl.numItems</p>
expect:
    showsOf: [{ name: p, shows: "3, 5 2 a b, c 2" }]
expectedFailures:
    cells:
        ref: "#2997"
        reason: "a slider has no items, and takes no type"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<slider name=\"st\"'
            - 'after the load: unexpected error cells-unknown-prop at "$sn.items"'
            - 'after the load: unexpected error cells-unknown-prop at "$st.items"'
```

## What is drawn

### slider.drawn: a slider is drawn with its label, its value and tick marks

**Statement.** A slider is drawn 300 pixels wide, or at its `width`, a length or a percentage. The
value it is at is written beside its label, displayed as its `displayDigits` and the other number
display settings say, unless `showValue="false"`; tick marks are drawn unless `showTicks="false"`.

```yaml case
name: a slider is labeled by its label, or by its name
principle: INHERITANCE-1.9
doenetML: |
    <slider name="b"><label>speed <m>v</m></label></slider>
    <slider name="mySlider" labelIsName/>
expect:
    renders:
        b: { label: 'speed \(v\)', labelHasLatex: true }
        mySlider: { label: my Slider, labelHasLatex: false }
expectedFailures:
    js:
        ref: "#3636"
        reason: "the name is shown in lowercase"
        fails:
            - "after the load: renders mySlider: label"
    cells:
        ref: "#4350"
        reason: "the name is shown in lowercase"
        fails:
            - "after the load: renders mySlider: label"
```

```yaml case
name: a slider is drawn with its label, its value and ticks, 300 pixels wide unless written
doenetML: |
    <slider name="a"/>
    <slider name="b" width="200px" showValue="false" showTicks="false"><label>speed <m>v</m></label></slider>
    <slider name="c" width="50%" from="0" to="1" step="1/3" displayDigits="2" initialValue="0.4"/>
expect:
    renders:
        a: { value: 0, valueShown: "0", label: "", ticks: true, width: 300px }
        b: { valueShown: "", label: 'speed \(v\)', labelHasLatex: true, ticks: false, width: 200px }
        c: { valueShown: "0.33", width: 50% }
expectedFailures:
    cells:
        ref: "#2997"
        reason: "width, showValue and showTicks are refused, and none of what they set is sent"
        fails:
            - "after the load: renders a: valueShown"
            - "after the load: renders a: ticks"
            - "after the load: renders a: width"
            - "after the load: renders b: valueShown"
            - "after the load: renders b: ticks"
            - "after the load: renders b: width"
            - "after the load: renders c: valueShown"
            - "after the load: renders c: width"
            - 'after the load: unexpected error cells-unsupported-attribute at "<slider name=\"b\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<slider name=\"c\"'
```

### slider.held: a disabled or fixed slider doesn't move

**Statement.** A slider with `disabled` or `fixed`, or in a container with either, stays where it is
when the reader moves it (INHERITANCE-1.4, INHERITANCE-1.1, INHERITANCE-1.5).

```yaml case
name: a disabled or fixed slider doesn't move
principle: [INHERITANCE-1.1, INHERITANCE-1.4]
doenetML: |
    <slider name="d" disabled/><slider name="f" fixed/>
    <slider name="free"/>
expect:
    renders: { d: { value: 0 }, f: { value: 0 }, free: { value: 0 } }
steps:
    - do: slide
      name: d
      to: 5
      expect: { renders: { d: { value: 0 } } }
    - do: slide
      name: f
      to: 5
      expect: { renders: { f: { value: 0 } } }
    - do: slide
      name: free
      to: 5
      expect: { renders: { free: { value: 5 } } }
expectedFailures:
    cells:
        ref: "#4264"
        reason: "a slider takes no disabled, and moves"
        fails:
            - 'after the load: unexpected error cells-unsupported-attribute at "<slider name=\"d\" disabled/>"'
            - "after step 1 (slide): renders d: value"
            - 'after step 1 (slide): unexpected error cells-unsupported-attribute at "<slider name=\"d\" disabled/>"'
            - 'after step 2 (slide): unexpected error cells-unsupported-attribute at "<slider name=\"d\" disabled/>"'
            - 'after step 3 (slide): unexpected error cells-unsupported-attribute at "<slider name=\"d\" disabled/>"'
```

```yaml case
name: a slider in a disabled section doesn't move
principle: INHERITANCE-1.5
doenetML: |
    <section disabled><slider name="g"/></section><slider name="free"/>
expect:
    renders: { g: { value: 0 }, free: { value: 0 } }
steps:
    - do: slide
      name: g
      to: 5
      expect: { renders: { g: { value: 0 } } }
    - do: slide
      name: free
      to: 5
      expect: { renders: { free: { value: 5 } } }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "a section takes no disabled, and the slider moves"
        fails:
            - 'after the load: unexpected error cells-unsupported-attribute at "<section disabled><slider name=\"g\"/></section>"'
            - "after step 1 (slide): renders g: value"
            - 'after step 1 (slide): unexpected error cells-unsupported-attribute at "<section disabled><slider name=\"g\"/></section>"'
            - 'after step 2 (slide): unexpected error cells-unsupported-attribute at "<section disabled><slider name=\"g\"/></section>"'
```

```yaml case
name: a slider in a fixed section doesn't move
principle: INHERITANCE-1.5
doenetML: <section fixed><slider name="g"/></section><slider name="free"/>
expect:
    renders: { g: { value: 0 }, free: { value: 0 } }
steps:
    - do: slide
      name: g
      to: 5
      expect: { renders: { g: { value: 0 } } }
    - do: slide
      name: free
      to: 5
      expect: { renders: { free: { value: 5 } } }
```

### slider.placement: a slider is a block of its own; in a graph it isn't drawn, and in a `<p>` it is, with a warning

**Statement.** A slider stands on its own on the page. In a `<graph>` it isn't drawn, with a warning
at the graph (graph.children), and its value is still what `$s` reads. A `<p>` doesn't hold one: it
is drawn there, with a warning at the `<p>` (DIAGNOSTICS-2.1).

```yaml case
name: a slider in a graph isn't drawn, with a warning, and still has its value
principle: graph.children
doenetML: <graph><slider name="s" initialValue="4"/><point name="P">($s,1)</point></graph>
expect:
    shows: "[graph: point]"
    renders: { P: { coords: [4, 1] } }
    diagnostics: [{ level: warning, marks: '<graph><slider name="s" initialValue="4"/><point name="P">($s,1)</point></graph>' }]
expectedFailures:
    cells:
        ref: "#4263"
        reason: "it is drawn in the graph, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<graph><slider name=\"s\" initialValue=\"4\"/><point name=\"P\">($s,1)</point></graph>"'
```

```yaml case
name: a slider in a paragraph is drawn, with a warning
principle: DIAGNOSTICS-2.1
doenetML: <p name="p">a <slider name="s"/> b $s</p>
expect:
    renders: { s: { kind: slider, value: 0 } }
    diagnostics: [{ level: warning, marks: '<p name="p">a <slider name="s"/> b $s</p>' }]
steps:
    - do: slide
      name: s
      to: 3
      expect:
          renders: { s: { value: 3 } }
          diagnostics: [{ level: warning, marks: '<p name="p">a <slider name="s"/> b $s</p>' }]
expectedFailures:
    cells:
        ref: "#4263"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<p name=\"p\">a <slider name=\"s\"/> b $s</p>"'
            - 'after step 1 (slide): no warning at "<p name=\"p\">a <slider name=\"s\"/> b $s</p>"'
```
