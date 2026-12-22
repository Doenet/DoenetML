# `<booleanInput>`

What a `<booleanInput>` does: what it holds, what its properties are, and what `asToggleButton`
changes. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`booleanInput.value`, and under it the cases that check it, run on the JavaScript core and the
cells core. What every input shares is stated by the principles, and checked there, with boolean
inputs among their cases; a statement here names the principle:

- an input shows the value it is bound to, by a reference child or `bindValueTo` (both work; a child
  wins), or by `true` or `false` written as its content, a value written in place (#3620),
  and checking it asks that value to change; an input bound to nothing follows its `prefill` until
  the reader checks or unchecks it, and a bound input's `prefill` isn't used; a binding that
  can never write is a warning at the input (INTERACTION-1.1); a change travels back to what the
  author or reader set (INTERACTION-1.2); a condition runs backward only as INTERACTION-2.2 says,
  and otherwise the input snaps back; a `<boolean>` bound to it takes the change as boolean.change
  says;
- checking or unchecking it enters its value, and `valueChanged` says whether the reader did
  (INTERACTION-1.8);
- a number, a math or a text is not a boolean: a boolean input bound to one is bound to a type mix,
  with one warning, at the reference (VALUES-1.4), and checking it snaps back (INTERACTION-1.1,
  #3623);
- a bare reference to it is its value, and `<booleanInput extend="$bi"/>` is the input again
  (REFERENCES-1.3);
- `disabled` and `fixed` take nothing the reader enters (INHERITANCE-1.4), and pass down from
  containers (INHERITANCE-1.5); its label is its `<label>` child, or its name with `labelIsName`
  (INHERITANCE-1.9);
- an `<updateValue>` sets it as an input would (ACTIONS-1.2, ACTIONS-1.3), and `triggerWhen` reads
  it as any boolean (ACTIONS-1.1); a reload keeps what was checked (SAVING-2.1);
- in an answer, it makes a boolean answer (ANSWERS-1.3).

A result reads as the principle cases do: `shows` is what the document shows, where a boolean input
shows as `[true]` when it is checked and `[false]` when it isn't, whatever form it is drawn in, and a
reference check is a reference's exact `value`.

## The value

### booleanInput.value: a boolean input is checked or not, unchecked unless `prefill` is true

**Statement.** A `<booleanInput>` bound to nothing holds a boolean: `true` while it is checked,
`false` while it isn't. It starts unchecked, or checked when its `prefill` is `true`, and the reader
checks and unchecks it. A `prefill` that changes before the reader checks or unchecks the input
changes it too (INTERACTION-1.1). `$bi` and `$bi.value` are the boolean (REFERENCES-1.3), never blank. A reload
keeps what was checked (SAVING-2.1). A boolean input bound to a value shows that value instead
(INTERACTION-1.1).

```yaml case
name: a boolean input starts unchecked, or checked with prefill, and holds what the reader checks
doenetML: <booleanInput name="bi"/><booleanInput name="bt" prefill="true"/><p name="p">$bi|$bt</p>
expect:
    shows: "[false] [true] false|true"
    references:
        - { ref: $bi, value: false }
        - { ref: $bt, value: true }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] [true] true|true" }
    - do: setBoolean
      name: bt
      value: false
      expect: { shows: "[true] [false] true|false" }
    - do: reload
      expect: { shows: "[true] [false] true|false" }
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "[false] [false] false|false" }
```

```yaml case
name: an extend of a boolean input and booleans made from it follow what the reader checks in either input
principle: [REFERENCES-2.2]
doenetML: <booleanInput name="bi" prefill="true"/><booleanInput name="bc" extend="$bi"/><boolean name="v1" extend="$bi"/><boolean name="v2" extend="$v1"/><booleanInput name="other"/>
expect: { shows: "[true] [true] true true [false]" }
steps:
    - do: setBoolean
      name: bc
      value: false
      expect: { shows: "[false] [false] false false [false]" }
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] [true] true true [false]" }
    - do: setBoolean
      name: other
      value: true
      expect: { shows: "[true] [true] true true [true]" }
```

## Properties

### booleanInput.properties: `value` is the boolean, `text` its word in the document's language, and `prefill` what it starts from

**Statement.** `$bi.value` is the boolean, `true` or `false`. `$bi.text` is the word it is shown
with in a text, in the language of the document, as a `<boolean>`'s `text` is (boolean.text):
`true` or `false`, and `verdadero` or `falso` in a `<document lang="es">`; its value doesn't change
with the language. `$bi.prefill` is its `prefill`, `false` where it isn't written
(PROPERTIES-2.1), whatever the reader checks. `valueChanged` is INTERACTION-1.8's; `label` is
INHERITANCE-1.9's. A boolean input has no edit (INTERACTION-1.8), so it has neither `immediateValue`
nor `immediateValueChanged` (#3622): a reference to either is a property it doesn't have, an error
at the reference (DIAGNOSTICS-2.7).

```yaml case
name: the value is the boolean, the text its word, and prefill stays what was written
doenetML: <booleanInput name="bi"/><booleanInput name="bt" prefill="true"/><p name="p">$bi.value $bi.text</p>
expect:
    shows: "[false] [true] false false"
    references:
        - { ref: $bi.value, value: false }
        - { ref: $bt.value, value: true }
        - { ref: $bi.text, value: "false" }
        - { ref: $bi.prefill, value: false }
        - { ref: $bt.prefill, value: true }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          shows: "[true] [true] true true"
          references:
              - { ref: $bi.text, value: "true" }
              - { ref: $bi.prefill, value: false }
expectedFailures:
    cells:
        ref: "#3611"
        reason: "the value property is 1 or 0, and shows as 1 or 0; a boolean input has no text or prefill property"
        fails:
            - "after the load: shows"
            - "after the load: $bi.value is [0]"
            - "after the load: $bt.value is [1]"
            - "after the load: $bi.text is"
            - "after the load: $bi.prefill is"
            - "after the load: $bt.prefill is"
            - 'after the load: unexpected error cells-unknown-prop at "$bi.text"'
            - "after step 1 (setBoolean): shows"
            - "after step 1 (setBoolean): $bi.text is"
            - "after step 1 (setBoolean): $bi.prefill is"
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$bi.text"'
```

```yaml case
name: a boolean input that follows another one the reader checks isn't marked changed
principle: [INTERACTION-1.8]
doenetML: <booleanInput name="x"/><booleanInput name="y" bindValueTo="$x"/><booleanInput name="z">$x</booleanInput>
expect: { shows: "[false] [false] [false]" }
steps:
    - do: setBoolean
      name: x
      value: true
      expect:
          shows: "[true] [true] [true]"
          references:
              - { ref: $x.valueChanged, value: true }
              - { ref: $y.valueChanged, value: false }
              - { ref: $z.valueChanged, value: false }
expectedFailures:
    cells:
        ref: "#3612"
        reason: "valueChanged is 1 or 0, not a boolean, and checking a boolean input never sets it"
        fails:
            - "after step 1 (setBoolean): $x.valueChanged is"
            - "after step 1 (setBoolean): $y.valueChanged is"
            - "after step 1 (setBoolean): $z.valueChanged is"
```

```yaml case
name: the text is in the document's language, and the value isn't
doenetML: <document lang="es"><booleanInput name="bi" prefill="true"/><p name="p">$bi.text</p></document>
expect:
    shows: "[true] verdadero"
    references:
        - { ref: $bi, value: true }
steps:
    - do: setBoolean
      name: bi
      value: false
      expect:
          shows: "[false] falso"
          references:
              - { ref: $bi, value: false }
expectedFailures:
    js:
        ref: "#3537"
        reason: "the words stay true and false in a document whose lang is es"
        fails:
            - "after the load: shows"
            - "after step 1 (setBoolean): shows"
    cells:
        ref: "#3537"
        reason: "lang is not read on a document; a boolean input also has no text property (#3611)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<document lang=\"es\">'
            - 'after the load: unexpected error cells-unknown-prop at "$bi.text"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<document lang=\"es\">'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$bi.text"'
```

```yaml case
name: a boolean input has no immediateValue and no immediateValueChanged
doenetML: <booleanInput name="bi"/><p name="p">$bi.immediateValue|$bi.immediateValueChanged</p>
expect:
    shows: "[false] ⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: $bi.immediateValue }
        - { level: error, marks: $bi.immediateValueChanged }
expectedFailures:
    cells:
        ref: "#3635"
        reason: "immediateValueChanged is another name of valueChanged: it shows 0, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$bi.immediateValueChanged"'
```

## Forms

### booleanInput.toggle-button: `asToggleButton` draws it as a button that stays pressed, holding the same value

**Statement.** A boolean input is drawn as a checkbox, or, with `asToggleButton`, as a toggle
button, pressed while it is `true`. A toggle button's label is in it, not beside it
(`booleanInput.label-position`). The form changes nothing else: it holds the same boolean, the
reader changes it the same way, and everything said of a boolean input holds of it.
`$bi.asToggleButton` says which form it has, `false` where it isn't written (PROPERTIES-2.1).

```yaml case
name: a toggle button holds a boolean as a checkbox does
doenetML: <booleanInput name="bi" asToggleButton/><booleanInput name="c"/><p name="p">$bi|$c</p>
expect:
    shows: "[false] [false] false|false"
    references:
        - { ref: $bi.asToggleButton, value: true }
        - { ref: $c.asToggleButton, value: false }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] [false] true|false" }
    - do: reload
      expect: { shows: "[true] [false] true|false" }
expectedFailures:
    cells:
        ref: "#2995"
        reason: "asToggleButton is an unsupported attribute: an error box, and no property"
        fails:
            - "after the load: shows"
            - "after the load: $bi.asToggleButton is"
            - "after the load: $c.asToggleButton is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<booleanInput name=\"bi\" asToggleButton/>"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<booleanInput name=\"bi\" asToggleButton/>"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): unexpected error cells-unsupported-attribute at "<booleanInput name=\"bi\" asToggleButton/>"'
```

## Presentation

### booleanInput.label-position: `labelPosition` places the label before or after the box, after it by default

**Statement.** `labelPosition` says which side of its box a boolean input's label is on: `end` (the
default), after it, or `start`, before it, read in any letter case (ATTRIBUTES-1.1). Before is to
its left in a left-to-right document, and to its right in a right-to-left one. A value from a
reference is followed as it changes (ATTRIBUTES-1.2). Another value is an error at `labelPosition`,
which is read as not written, and one that a value that can change gives is read as not written
with an info while it is (DIAGNOSTICS-2.8). `$bi.labelPosition` is the position used
(PROPERTIES-2.1). A toggle button (`booleanInput.toggle-button`) has its label in it, so
`labelPosition` written on one does nothing, and is a warning at the attribute (DIAGNOSTICS-2.8).

```yaml case
name: the label is after the box unless labelPosition places it, in any letter case
doenetML: |
    <booleanInput name="bi"><label>Side <m>x</m></label></booleanInput>
    <booleanInput name="biS" labelPosition="start"><label>L</label></booleanInput>
    <booleanInput name="biE" labelPosition="End"><label>L</label></booleanInput>
    <p name="p">$bi.labelPosition $biS.labelPosition $biE.labelPosition</p>
expect:
    showsOf:
        - { name: p, shows: "end start end" }
    renders:
        bi: { label: 'Side \(x\)', labelHasLatex: true, labelPosition: end }
        biS: { label: L, labelHasLatex: false, labelPosition: start }
        biE: { label: L, labelPosition: end }
```

```yaml case
principle: ATTRIBUTES-1.2
name: a labelPosition read from a text input follows it
doenetML: |
    <textInput name="ti" prefill="start"/>
    <booleanInput name="bi" labelPosition="$ti"><label>L</label></booleanInput>
expect:
    renders:
        bi: { label: L, labelPosition: start }
    diagnostics: []
steps:
    - do: typeText
      name: ti
      value: end
      expect:
          renders:
              bi: { labelPosition: end }
          diagnostics: []
    - do: typeText
      name: ti
      value: start
      expect:
          renders:
              bi: { labelPosition: start }
          diagnostics: []
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a labelPosition that isn't one is an error at it, and is read as not written
doenetML: <booleanInput name="bi" labelPosition="middle"><label>L</label></booleanInput>
expect:
    shows: "[false] ⟦⟧"
    renders:
        bi: { label: L, labelPosition: end }
    diagnostics:
        - { level: error, marks: labelPosition="middle" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"middle\""'
            - 'after the load: unexpected info doenet-i0048 at "<booleanInput name=\"bi\"'
    cells:
        ref: "#3075"
        reason: "a warning at the whole tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"middle\""'
            - 'after the load: unexpected warning cells-invalid-attribute-value at "<booleanInput name=\"bi\"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a labelPosition read from a text input that isn't one is read as not written, with an info while it isn't
doenetML: |
    <textInput name="ti" prefill="start"/>
    <booleanInput name="bi" labelPosition="$ti"><label>L</label></booleanInput>
expect:
    renders:
        bi: { label: L, labelPosition: start }
    diagnostics: []
steps:
    - do: typeText
      name: ti
      value: middle
      expect:
          renders:
              bi: { labelPosition: end }
          diagnostics: [ { level: info, marks: 'labelPosition="$ti"' } ]
    - do: typeText
      name: ti
      value: start
      expect:
          renders:
              bi: { labelPosition: start }
          diagnostics: []
expectedFailures:
    js:
        ref: "#4210"
        reason: "the info is at the whole tag, and stays once the value is a position"
        fails:
            - 'after step 1 (typeText): no info at "labelPosition=\"$ti\""'
            - 'after step 1 (typeText): unexpected info doenet-i0048 at "<booleanInput name=\"bi\"'
            - 'after step 2 (typeText): unexpected info doenet-i0048 at "<booleanInput name=\"bi\"'
    cells:
        ref: "#4210"
        reason: "no info"
        fails:
            - 'after step 1 (typeText): no info at "labelPosition=\"$ti\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: labelPosition on a toggle button is a warning, as its label is in the button
doenetML: <booleanInput name="bi" asToggleButton labelPosition="start"><label>On</label></booleanInput>
expect:
    renders:
        bi: { label: On }
    diagnostics:
        - { level: warning, marks: labelPosition="start" }
expectedFailures:
    js:
        ref: "#4212"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "labelPosition=\"start\""'
    cells:
        ref: "#4212, #2995"
        reason: "no warning, and asToggleButton is an unsupported attribute"
        fails:
            - 'after the load: no warning at "labelPosition=\"start\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "<booleanInput name=\"bi\" asToggleButton'
```
