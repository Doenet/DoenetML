# `<fractionInput>`

What a `<fractionInput>` does: what it holds, how it splits a value it is bound to into its two
boxes, what its properties are, and what it gives an answer. This is a tag spec
([README](README.md)): each statement has an id from what it says, `fractionInput.value`, and under
it the cases that check it, run on the JavaScript core and the cells core. What every input shares
is stated by the principles; a statement here names the principle:

- an input shows the value it is bound to, by a reference child, a math child or `bindValueTo`,
  and what the reader enters asks that value to change (INTERACTION-1.1); a change travels back to
  what the author or reader set (INTERACTION-1.2);
- what is typed is its `immediateValue`, and becomes its `value` when the reader enters it;
  `valueChanged` and `immediateValueChanged` say whether the reader entered or typed
  (INTERACTION-1.8); an edit not entered is entered at a reload (SAVING-2.4);
- a bare reference to it is its value, and `<fractionInput extend="$fi"/>` is the input again
  (REFERENCES-1.3);
- `disabled` and `fixed` take nothing the reader enters (INHERITANCE-1.4); its label is its
  `<label>` child (INHERITANCE-1.9); each box is named on its own (`shortDescription.boxes`);
- an `<updateValue>` sets it as an input would (ACTIONS-1.2); a reload keeps what was entered
  (SAVING-2.1);
- in an answer, it makes a math answer (ANSWERS-1.3).

A step types into a box by its name (`box: numerator`). Some cases set the boxes by `prefillNumerator` and
`prefillDenominator`, by what the input is bound to, or by an `<updateValue>` of `$fi.numerator` or
`$fi.denominator`. A result reads as the principle cases do: `shows` is what the document shows,
where a fraction input is `[]`, since it draws nothing `shows` reads, and its value is shown as a
fraction, `\frac{2}{3}`.

## The value

### fractionInput.value: two boxes, a numerator over a denominator, whose value is the one divided by the other

**Statement.** A `<fractionInput>` is two boxes, a numerator over a denominator, each holding a
math as a math input's box does. `$fi.numerator` and `$fi.denominator` are what the two boxes
hold, each a blank while it is empty. Its value is the numerator divided by the denominator, as
written, not simplified: a blank while both boxes are empty, and a fraction with a blank in it
while one is (`\frac{2}{＿}`). Bound to nothing, the boxes start from `prefillNumerator` and
`prefillDenominator`, read as a `<math>` reads text, or as LaTeX with `format="latex"`. A reload
keeps what the boxes hold (SAVING-2.1).

```yaml case
name: the boxes start empty or from their prefills, and the value is one over the other
doenetML: |
    <fractionInput name="fi"/><fractionInput name="fp" prefillNumerator="5" prefillDenominator="x"/>
    <fractionInput name="fa" prefillNumerator="2"/>
    <fractionInput name="fl" format="latex" prefillNumerator="\frac{a}{b}" prefillDenominator="c"/>
    <p name="p">$fi.value|$fi.numerator|$fi.denominator</p>
    <p name="q">$fp.value|$fp.numerator|$fp.denominator|$fa.value|$fa.denominator</p>
expect:
    showsOf:
        - { name: p, shows: "＿|＿|＿" }
        - { name: q, shows: "\\frac{5}{x}|5|x|\\frac{2}{＿}|＿" }
    references:
        - { ref: $fp.value, value: "5/x" }
        - { ref: $fl.numerator, value: "a/b" }
        - { ref: $fl.value, value: "(a/b)/c" }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "＿|＿|＿" }
              - { name: q, shows: "\\frac{5}{x}|5|x|\\frac{2}{＿}|＿" }
```

```yaml case
name: a reader types into each box, and the value is one over the other once entered
doenetML: <fractionInput name="fi"/><p name="p">$fi.numerator $fi.denominator|$fi.text|$fi.immediateValue</p>
expect: { showsOf: [{ name: p, shows: "＿ ＿|＿|＿" }] }
steps:
    - { do: typeMath, name: fi, box: numerator, value: "2", expect: { showsOf: [{ name: p, shows: "2 ＿|2/＿|\\frac{2}{＿}" }] } }
    - { do: editMath, name: fi, box: denominator, value: "3", expect: { showsOf: [{ name: p, shows: "2 ＿|2/＿|\\frac{2}{3}" }] } }
    - { do: typeMath, name: fi, box: denominator, value: "3", expect: { showsOf: [{ name: p, shows: "2 3|2/3|\\frac{2}{3}" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "2 3|2/3|\\frac{2}{3}" }] } }
expectedFailures:
    cells:
        ref: "#5820"
        reason: "what is typed isn't in the immediate value until it is entered"
        fails:
            - 'after step 2 (editMath): p shows'
```

### fractionInput.bound: bound to a math, a fraction goes into its two boxes, and anything else over a denominator of 1

**Statement.** A fraction input bound to a math (INTERACTION-1.1) shows a fraction's numerator in
its numerator box and its denominator in its denominator box, with a minus sign in the numerator
(`-4/5` is `-4` over `5`). A math that isn't a fraction goes into the numerator, over a
denominator of `1`. It follows the math as it changes. A change to `$fi.numerator` or
`$fi.denominator`, as a reader's entry in that box is, changes the fraction and goes back to the
math it is bound to (PROPERTIES-1.2, INTERACTION-1.2). In one bound to a math that isn't a fraction, it
makes the math that fraction: bound to `5`, a numerator changed to 6 makes it `6/1`.

```yaml case
name: a bound fraction is split into the boxes, a sign kept in the numerator and anything else over 1
doenetML: |
    <mathInput name="mi" prefill="2/3"/>
    <fractionInput name="a" bindValueTo="$mi"/><fractionInput name="b">$mi</fractionInput>
    <fractionInput name="c"><math>-4/5</math></fractionInput>
    <p name="p">$a.numerator $a.denominator|$b.numerator $b.denominator|$c.numerator $c.denominator</p>
expect: { showsOf: [{ name: p, shows: "2 3|2 3|-4 5" }] }
steps:
    - { do: typeMath, name: mi, value: "-7/x", expect: { showsOf: [{ name: p, shows: "-7 x|-7 x|-4 5" }] } }
    - do: typeMath
      name: mi
      value: "y"
      expect:
          showsOf: [{ name: p, shows: "y 1|y 1|-4 5" }]
          references:
              - { ref: $a.value, value: "y/1" }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "y 1|y 1|-4 5" }] } }
```

```yaml case
name: a change to a box goes back to the math the fraction input is bound to
principle: [PROPERTIES-1.2, INTERACTION-1.2]
doenetML: |
    <mathInput name="mi" prefill="2/3"/><fractionInput name="fi" bindValueTo="$mi"/>
    <updateValue name="u" target="$fi.denominator" newValue="5"/>
    <p name="p">$fi.value|$mi</p>
expect: { showsOf: [{ name: p, shows: "\\frac{2}{3}|\\frac{2}{3}" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "\\frac{2}{5}|\\frac{2}{5}" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "\\frac{2}{5}|\\frac{2}{5}" }] } }
```

```yaml case
name: a change to the numerator of a fraction input bound to a math that isn't a fraction makes the math that numerator over 1
doenetML: |
    <math name="five">5</math><fractionInput name="g">$five</fractionInput>
    <updateValue name="u" target="$g.numerator" newValue="6"/><p name="p">$five $g.numerator $g.denominator</p>
expect: { showsOf: [{ name: p, shows: "5 5 1" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: '\frac{6}{1} 6 1' }] } }
expectedFailures:
    cells:
        ref: "#5246"
        reason: "the change is refused, with an info"
        fails:
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$g.numerator\" newValue=\"6\"/>"'
```

```yaml case
name: what a reader types in a box goes back to the math the fraction input is bound to, a sign with the numerator
doenetML: |
    <mathInput name="m" prefill="2/3"/><math name="n">-2/3</math><fractionInput name="a" bindValueTo="$m"/><fractionInput name="b">$m</fractionInput><fractionInput name="c" bindValueTo="$n"/><p name="p">$m.text $n.text</p>
expect: { showsOf: [{ name: p, shows: "2/3 -2/3" }] }
steps:
    - { do: typeMath, name: a, box: numerator, value: "5", expect: { showsOf: [{ name: p, shows: "5/3 -2/3" }] } }
    - { do: typeMath, name: b, box: denominator, value: "7", expect: { showsOf: [{ name: p, shows: "5/7 -2/3" }] } }
    - { do: typeMath, name: c, box: denominator, value: "5", expect: { showsOf: [{ name: p, shows: "5/7 -2/5" }], references: [{ ref: $c.numerator, value: -2 }] } }
    - { do: typeMath, name: c, box: numerator, value: "-4", expect: { showsOf: [{ name: p, shows: "5/7 -4/5" }] } }
```

```yaml case
name: what a reader types in a box bound to a math that isn't a fraction makes the math that fraction
doenetML: <math name="m">5</math><math name="n">5</math><fractionInput name="a" bindValueTo="$m"/><fractionInput name="b" bindValueTo="$n"/><p name="p">$m.text $n.text</p>
expect: { showsOf: [{ name: p, shows: "5 5" }] }
steps:
    - { do: typeMath, name: a, box: numerator, value: "6", expect: { showsOf: [{ name: p, shows: "6/1 5" }] } }
    - { do: typeMath, name: b, box: denominator, value: "3", expect: { showsOf: [{ name: p, shows: "6/1 5/3" }] } }
expectedFailures:
    cells:
        ref: "#5246"
        reason: "the change is refused"
        fails:
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeMath): p shows'
```

## Properties

### fractionInput.properties: `numerator`, `denominator`, `value`, `immediateValue` and `text`, and the prefills as written

**Statement.** `$fi.numerator`, `$fi.denominator` and `$fi.value` are maths (fractionInput.value).
`$fi.immediateValue` is the value while nothing is being typed (INTERACTION-1.8). `$fi.text` is
the value as text (`5/x`, `＿` while it is blank). `$fi.prefillNumerator` and
`$fi.prefillDenominator` are what those attributes say (PROPERTIES-2.1). `valueChanged` and
`immediateValueChanged` are `false` until the reader enters or types in a box, and a change
written to a box from elsewhere, by an input bound to it or an `<updateValue>`, marks neither
(INTERACTION-1.8).

```yaml case
name: the properties of a fraction input, and a change from elsewhere marks nothing
principle: [INTERACTION-1.8]
doenetML: |
    <fractionInput name="fi"/><fractionInput name="fp" prefillNumerator="5" prefillDenominator="x"><label>F</label></fractionInput>
    <mathInput name="mi" bindValueTo="$fp.numerator"/>
    <p name="p">$fi.text|$fp.text|$fp.immediateValue|$fp.prefillNumerator|$fp.prefillDenominator|$fp.label</p>
    <p name="q">$fp.valueChanged $fp.immediateValueChanged</p>
expect:
    showsOf:
        - { name: p, shows: "＿|5/x|\\frac{5}{x}|5|x|F" }
        - { name: q, shows: "false false" }
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect:
          showsOf:
              - { name: p, shows: "＿|7/x|\\frac{7}{x}|5|x|F" }
              - { name: q, shows: "false false" }
expectedFailures:
    js:
        ref: "#3631"
        reason: "a fraction input a bound input writes to is marked changed"
        fails:
            - "after step 1 (typeMath): q shows"
```

```yaml case
name: what a reader types in a box marks the immediate value changed, and its entry the value too
principle: INTERACTION-1.8
doenetML: <fractionInput name="fi"/><p name="p">$fi.valueChanged $fi.immediateValueChanged</p>
expect: { showsOf: [{ name: p, shows: "false false" }] }
steps:
    - { do: editMath, name: fi, box: numerator, value: "2", expect: { showsOf: [{ name: p, shows: "false true" }] } }
    - { do: typeMath, name: fi, box: numerator, value: "2", expect: { showsOf: [{ name: p, shows: "true true" }] } }
expectedFailures:
    cells:
        ref: "#5820"
        reason: "immediateValueChanged stays false"
        fails:
            - 'after step 1 (editMath): p shows'
```

```yaml case
name: what is typed in a box and not entered is entered at a reload
principle: SAVING-2.4
doenetML: <fractionInput name="fi"/><matrixInput name="mi"/><p name="p">$fi.text $mi.text</p>
expect: { showsOf: [{ name: p, shows: "＿ [[＿]]" }] }
steps:
    - { do: editMath, name: fi, box: numerator, value: "2", expect: { showsOf: [{ name: p, shows: "＿ [[＿]]" }] } }
    - { do: editMath, name: mi, box: [1, 1], value: "x", expect: { showsOf: [{ name: p, shows: "＿ [[＿]]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "2/＿ [[x]]" }] } }
expectedFailures:
    cells:
        ref: "#5820"
        reason: "the reload loses it"
        fails:
            - 'after step 3 (reload): p shows'
```

## In an answer

### fractionInput.answer: an answer compares its value, the fraction as written

**Statement.** A fraction input in an `<answer>` gives the answer its value, the fraction
(ANSWERS-1.3), compared at the submission as any math response is (ANSWERS-1.1): `4/6` equals
`2/3`, and with `symbolicEquality` only the same fraction does. With `colorInputsSeparately`, each box is
colored by the awards that read it, as an input is (answer.color-inputs-separately).

```yaml case
name: an answer compares the fraction, numerically or symbolically
doenetML: |
    <answer name="a1"><fractionInput name="f1" prefillNumerator="2" prefillDenominator="3"/><award><math>2/3</math></award></answer>
    <answer name="a2" symbolicEquality><fractionInput name="f2" prefillNumerator="2" prefillDenominator="10"/><award>1/5</award></answer>
    <updateValue name="u" target="$f1.denominator" newValue="5"/>
    <updateValue name="v" target="$f1.numerator" newValue="4"/>
    <updateValue name="w" target="$f1.denominator" newValue="6"/>
    <p name="p">$a1.creditAchieved $a2.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0 0" }] }
steps:
    - { do: submit, name: a1, expect: { showsOf: [{ name: p, shows: "1 0" }] } }
    - { do: submit, name: a2, expect: { showsOf: [{ name: p, shows: "1 0" }] } }
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "1 0" }] } }
    - { do: submit, name: a1, expect: { showsOf: [{ name: p, shows: "0 0" }] } }
    - { do: click, name: v, expect: { showsOf: [{ name: p, shows: "0 0" }] } }
    - { do: click, name: w, expect: { showsOf: [{ name: p, shows: "0 0" }] } }
    - { do: submit, name: a1, expect: { showsOf: [{ name: p, shows: "1 0" }] } }
```

```yaml case
name: an answer credits the fraction a reader types
doenetML: <answer name="a"><fractionInput/><award><math>2/3</math></award></answer>
expect: { references: [{ ref: $a.creditAchieved, value: 0 }] }
steps:
    - { do: typeMath, name: a, box: numerator, value: "4", expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: a, box: denominator, value: "6", expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 1 }], renders: { a: { checkWork: { state: correct } } } } }
```

```yaml case
name: with colorInputsSeparately each box shows its own award's result, whatever its credit, in the answer or outside it
doenetML: |
    <answer name="a" numAwardsCredited="2" colorInputsSeparately><fractionInput name="f"/><award credit="0.5"><when>$f.numerator = 2</when></award><award credit="0.5"><when>$f.denominator = 3</when></award></answer>
    <fractionInput name="g" forAnswer="$b"/><answer name="b" numAwardsCredited="2" colorInputsSeparately><award credit="2"><when>$g.numerator = 2</when></award><award credit="2"><when>$g.denominator = 3</when></award></answer>
expect: { renders: { f: { boxCorrectness: [none, none] }, g: { boxCorrectness: [none, none] } } }
steps:
    - { do: typeMath, name: f, box: numerator, value: "2", expect: { renders: { f: { boxCorrectness: [none, none] } } } }
    - { do: typeMath, name: f, box: denominator, value: "5", expect: { renders: { f: { boxCorrectness: [none, none] } } } }
    - { do: submit, name: a, expect: { renders: { f: { correctness: partial, boxCorrectness: [correct, incorrect] } }, references: [{ ref: $a.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: g, box: numerator, value: "7", expect: { renders: { g: { boxCorrectness: [none, none] } } } }
    - { do: typeMath, name: g, box: denominator, value: "3", expect: { renders: { g: { boxCorrectness: [none, none] } } } }
    - { do: submit, name: b, expect: { renders: { g: { boxCorrectness: [incorrect, correct] } }, references: [{ ref: $b.creditAchieved, value: 1 }] } }
expectedFailures:
    cells:
        ref: "#5821"
        reason: "both boxes are colored by the answer's credit"
        fails:
            - 'after step 3 (submit): renders f: boxCorrectness'
            - 'after step 6 (submit): renders g: boxCorrectness'
```

## References to it

### fractionInput.references: `$fi` is its value; an extend is the input again, a copy a new one

**Statement.** A bare reference to a fraction input is its value (REFERENCES-1.3).
`<fractionInput extend="$fi"/>` is the same input again, with the same boxes (REFERENCES-1.3); a
`copy` is a new one made from the same DoenetML, unlinked (COPIES-1.1); a `copyWithState` starts
from what it holds when the copy is made (COPIES-1.2). An `<updateValue>` whose target is `$fi`
sets the fraction (ACTIONS-1.2). An input made from a math is an error at the tag: an input isn't
its value (REFERENCES-2.2). That includes a fraction input or a math input made from `$fi.value`,
and a fraction input made from `$fi.numerator` or `$fi.denominator`.

```yaml case
name: a bare reference is the value, an extend the same input, a copy a new one
doenetML: |
    <fractionInput name="fr" prefillNumerator="2" prefillDenominator="3"/>
    <updateValue name="u" target="$fr.numerator" newValue="4"/>
    <updateValue name="v" target="$fr" newValue="1/3"/>
    <fractionInput name="e" extend="$fr"/><fractionInput name="c" copy="$fr"/><fractionInput name="w" copyWithState="$fr"/>
    <p name="p">$fr|$e.value|$c.value|$w.value</p>
expect: { showsOf: [{ name: p, shows: "\\frac{2}{3}|\\frac{2}{3}|\\frac{2}{3}|\\frac{2}{3}" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "\\frac{4}{3}|\\frac{4}{3}|\\frac{2}{3}|\\frac{2}{3}" }] } }
    - { do: click, name: v, expect: { showsOf: [{ name: p, shows: "\\frac{1}{3}|\\frac{1}{3}|\\frac{2}{3}|\\frac{2}{3}" }] } }
expectedFailures:
    cells:
        ref: "#4905"
        reason: "a bare reference to a fraction input, an extend or a copy of one is an error, and an updateValue of it changes nothing"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"v\" target=\"$fr\" newValue=\"1/3\"/>"'
            - 'after the load: unexpected error cells-banned at "<fractionInput name=\"e\" extend=\"$fr\"/>"'
            - 'after the load: unexpected error cells-banned at "<fractionInput name=\"c\" copy=\"$fr\"/>"'
            - 'after the load: unexpected error cells-banned at "<fractionInput name=\"w\" copyWithState=\"$fr\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"v\" target=\"$fr\" newValue=\"1/3\"/>"'
            - 'after step 1 (click): unexpected error cells-banned at "<fractionInput name=\"e\" extend=\"$fr\"/>"'
            - 'after step 1 (click): unexpected error cells-banned at "<fractionInput name=\"c\" copy=\"$fr\"/>"'
            - 'after step 1 (click): unexpected error cells-banned at "<fractionInput name=\"w\" copyWithState=\"$fr\"/>"'
            - "after step 2 (click): p shows"
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"v\" target=\"$fr\" newValue=\"1/3\"/>"'
            - 'after step 2 (click): unexpected error cells-banned at "<fractionInput name=\"e\" extend=\"$fr\"/>"'
            - 'after step 2 (click): unexpected error cells-banned at "<fractionInput name=\"c\" copy=\"$fr\"/>"'
            - 'after step 2 (click): unexpected error cells-banned at "<fractionInput name=\"w\" copyWithState=\"$fr\"/>"'
```

```yaml case
principle: REFERENCES-2.2
name: an input made from a math is an error
doenetML: |
    <fractionInput name="fr"/><math name="m">1/2</math>
    <p name="p">a|<fractionInput extend="$m"/>|<fractionInput extend="$fr.value"/>|<fractionInput copy="$fr.numerator"/></p>
    <p name="q">b|<fractionInput copyWithState="$fr.denominator"/>|<mathInput extend="$fr.value"/>|<mathInput extend="$m"/></p>
expect:
    showsOf:
        - { name: p, shows: "a|⟦⟧|⟦⟧|⟦⟧" }
        - { name: q, shows: "b|⟦⟧|⟦⟧|⟦⟧" }
    diagnostics:
        - { level: error, marks: <fractionInput extend="$m"/> }
        - { level: error, marks: <fractionInput extend="$fr.value"/> }
        - { level: error, marks: <fractionInput copy="$fr.numerator"/> }
        - { level: error, marks: <fractionInput copyWithState="$fr.denominator"/> }
        - { level: error, marks: <mathInput extend="$fr.value"/> }
        - { level: error, marks: <mathInput extend="$m"/> }
```

```yaml case
name: what a reader types in an extend's box is its source's, and in a copy's its own
doenetML: |
    <fractionInput name="fr"/><fractionInput name="e" extend="$fr"/><fractionInput name="c" copy="$fr"/><booleanInput name="s"/><conditionalContent condition="$s"><fractionInput name="w" copyWithState="$fr"/></conditionalContent>
    <p name="p">$fr.text $e.text $c.text</p>
expect: { showsOf: [{ name: p, shows: "＿ ＿ ＿" }] }
steps:
    - { do: typeMath, name: fr, box: numerator, value: "2", expect: { showsOf: [{ name: p, shows: "2/＿ 2/＿ ＿" }] } }
    - { do: typeMath, name: e, box: denominator, value: "3", expect: { showsOf: [{ name: p, shows: "2/3 2/3 ＿" }] } }
    - { do: typeMath, name: c, box: numerator, value: "5", expect: { showsOf: [{ name: p, shows: "2/3 2/3 5/＿" }] } }
    - { do: setBoolean, name: s, value: true, expect: { references: [{ ref: $w.text, value: 2/3 }] } }
    - { do: typeMath, name: w, box: numerator, value: "7", expect: { showsOf: [{ name: p, shows: "2/3 2/3 5/＿" }], references: [{ ref: $w.text, value: 7/3 }] } }
expectedFailures:
    cells:
        ref: "#4905"
        reason: "an extend or a copy of a fraction input is an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-banned at "<fractionInput name=\"e\" extend=\"$fr\"/>"'
            - 'after the load: unexpected error cells-banned at "<fractionInput name=\"c\" copy=\"$fr\"/>"'
            - 'after the load: unexpected error cells-banned at "<fractionInput name=\"w\" copyWithState=\"$fr\"/>"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<fractionInput name=\"e\" extend=\"$fr\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<fractionInput name=\"c\" copy=\"$fr\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<fractionInput name=\"w\" copyWithState=\"$fr\"/>"'
            - 'after step 2 (typeMath): Error: can''t type into "e": it isn''t drawn'
```

### fractionInput.min-component-width: `minComponentWidth` is the least width of each box, a size

**Statement.** `minComponentWidth` works for each of its two boxes as `minWidth` does for a
`<mathInput>` (`mathInput.min-width`), as decided on #3250: a box is never narrower, and grows wider
as what is typed needs. It is 20 pixels unless written, room for one or two characters, where a
`<mathInput>`'s `minWidth` is 50. It is a size, a number of pixels or a length with a unit, and one
that can't be read, or is negative, is an error at the attribute, and the input is made as if it
weren't written. `$fr.minComponentWidth` shows the size in its normal form (`120px`).

```yaml case
name: each box is drawn at least as wide as minComponentWidth, 20px unless written
doenetML: <mathInput name="w" prefill="30"/><fractionInput name="a" minComponentWidth="$w"/><fractionInput name="b" minComponentWidth="120"/><fractionInput name="c"/>
expect: { renders: { a: { boxWidths: [30px, 30px] }, b: { boxWidths: [120px, 120px] }, c: { boxWidths: [20px, 20px] } } }
steps:
    - { do: typeMath, name: w, value: "100", expect: { renders: { a: { boxWidths: [100px, 100px] } } } }
expectedFailures:
    js:
        ref: "#5192"
        reason: "the least width is 0 unless written"
        fails:
            - 'after the load: renders c: boxWidths'
    cells:
        ref: "#5192"
        reason: "the least width is 0 unless written"
        fails:
            - 'after the load: renders c: boxWidths'
```

```yaml case
name: minComponentWidth is a size, shown in pixels, and 20px unless written
doenetML: |
    <fractionInput name="a" minComponentWidth="120"/><fractionInput name="b" minComponentWidth="80px"/><fractionInput name="c"/><p name="p">$a.minComponentWidth $b.minComponentWidth $c.minComponentWidth</p>
expect: { showsOf: [{ name: p, shows: "120px 80px 20px" }] }
expectedFailures:
    js:
        ref: "#5192"
        reason: "it is no property, and isn't read as a size"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0106 at "$a.minComponentWidth"'
            - 'after the load: unexpected error doenet-e0106 at "$b.minComponentWidth"'
            - 'after the load: unexpected error doenet-e0106 at "$c.minComponentWidth"'
    cells:
        ref: "#5192"
        reason: "it is no property, and isn't read as a size"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-i0051 at "minComponentWidth=\"80px\""'
            - 'after the load: unexpected error doenet-e0106 at "$a.minComponentWidth"'
            - 'after the load: unexpected error doenet-e0106 at "$b.minComponentWidth"'
            - 'after the load: unexpected error doenet-e0106 at "$c.minComponentWidth"'
```

```yaml case
name: a minComponentWidth that isn't a size, or is negative, is an error at the attribute
doenetML: |
    <fractionInput minComponentWidth="wide"/><fractionInput minComponentWidth="-5"/>
expect: { diagnostics: [{ level: error, marks: minComponentWidth="wide" }, { level: error, marks: minComponentWidth="-5" }] }
expectedFailures:
    js:
        ref: "#5192"
        reason: "no error for a value that is no size"
        fails:
            - 'after the load: no error at "minComponentWidth=\"wide\""'
            - 'after the load: no error at "minComponentWidth=\"-5\""'
    cells:
        ref: "#5192"
        reason: "no error for a negative size"
        fails:
            - 'after the load: no error at "minComponentWidth=\"-5\""'
```
