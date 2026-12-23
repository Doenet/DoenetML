# `<conditionalContent>`

What a `<conditionalContent>` and its `<case>`s and `<else>` do on their own: a `condition` written
beside cases, what a case tells about its condition (`conditionSatisfied`), an `<else>`, which has
no condition of its own, a case or an else copied into another `<conditionalContent>`, and an
extend of a `<conditionalContent>`. This is a tag spec ([README](README.md)): each statement has
an id from what it says, `conditionalContent.extend`, and under it the cases that check it, run on
the JavaScript core and the cells core. A `<case>` and an `<else>` are always branches of a
`<conditionalContent>`, so they are stated here, as `conditionalContent.case-…` and
`conditionalContent.else-…`.

Most of what a `<conditionalContent>` does is stated by the principles, and checked there; a
statement here names the principle:

- it shows the content of the first case whose condition is true, else the `<else>`, or nothing;
  written with `condition` and no cases, it shows its children while the condition is true; which
  case is shown follows the conditions as they change (CHOICES-1.3);
- what the case shown holds appears where the `<conditionalContent>` is written, and the tag
  around it reads it as if it had been written there, a `<p>`'s text included (PLACEMENT-1.1);
- what a reader entered, chose, dragged or submitted in a case stays with that case, through
  switches and reloads (CHOICES-1.4), and a case not shown keeps its work and, from outside, acts as
  missing (SAVING-1.1, VALUES-1.2);
- a name inside it is visible outside, as a `<group>`'s is, when every case and the `<else>` declare
  it with one type; otherwise a reference to it is an error at load (CHOICES-1.5, NAMES-1.2);
- a reference to it stands for what it shows, and an index after it reaches into that; it is not a
  collection (CHOICES-1.8);
- an extend can't change its conditions or content, and a `<case>` or `<else>` can't be extended
  (REFERENCES-1.9); a `copy` is its DoenetML written again, which decides its own case, and a
  `condition` written on the copy applies (COPIES-1.1, COPIES-1.12); a `copyWithState` keeps the
  case it was made from (COPIES-1.2);
- the errors and warnings of every case are reported at load, shown or not (CHOICES-2.8,
  DIAGNOSTICS-1.1).

A result reads as the principle cases do: `shows` is what the document shows, where the case not
shown shows nothing, an input shows its value in brackets and an answer shows as `[answer]`; a
reference check is a reference's exact `value`.

## Cases and the else

### conditionalContent.condition-with-cases: a `condition` beside cases is ignored, with a warning

**Statement.** A `<conditionalContent>` with `<case>` or `<else>` children shows by its cases'
conditions alone: a `condition` written on it is ignored, with a warning at the attribute
(DIAGNOSTICS-2.8). Without case or else children, its `condition` decides whether its children are
shown (CHOICES-1.3).

```yaml case
name: a condition beside cases is ignored, with a warning at it
doenetML: |
    <conditionalContent condition="false">
        <case condition="true">A</case>
        <else>B</else>
    </conditionalContent>
    <conditionalContent condition="true">C</conditionalContent>
    <conditionalContent condition="false">D</conditionalContent>
expect:
    shows: "A C"
    diagnostics:
        - { level: warning, marks: condition="false", code: doenet-w0079 }
expectedFailures:
    cells:
        ref: "#3834"
        reason: "the condition is ignored with no warning"
        fails:
            - 'after the load: no warning at "condition=\"false\""'
```

```yaml case
name: a condition that is one reference, ignored beside cases, is a warning at the condition
doenetML: <boolean name="c">true</boolean><conditionalContent condition="$c"><case condition="true">x</case></conditionalContent>
expect: { shows: "true x", diagnostics: [{ level: warning, marks: condition="$c" }] }
expectedFailures:
    cells:
        ref: "#3834"
        reason: "the condition is ignored with no warning"
        fails:
            - 'after the load: no warning at "condition=\"$c\""'
```

### conditionalContent.case-condition-satisfied: `conditionSatisfied` is whether a case's condition is true

**Statement.** `$c.conditionSatisfied` of a `<case>` named `c` is whether its condition is true now,
whether or not the case is the one shown: a case whose condition is true after an earlier case
whose condition is true too isn't shown (CHOICES-1.3), and its `conditionSatisfied` is true.

```yaml case
name: conditionSatisfied follows the condition, shown or not
doenetML: |
    <mathInput name="mi" />
    <conditionalContent>
        <case name="c1" condition="$mi > 0"><p>positive</p></case>
        <case name="c2" condition="$mi > 1"><p>big</p></case>
    </conditionalContent>
    <p>$c1.conditionSatisfied $c2.conditionSatisfied</p>
expect: { shows: "[] false false" }
steps:
    - do: typeMath
      name: mi
      value: "1"
      expect: { shows: "[1] positive true false" }
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[2] positive true true" }
expectedFailures:
    cells:
        ref: "#3835"
        reason: "a case's name is an unknown reference, so its conditionSatisfied is an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$c1.conditionSatisfied"'
            - 'after the load: unexpected error doenet-w0104 at "$c2.conditionSatisfied"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error doenet-w0104 at "$c1.conditionSatisfied"'
            - 'after step 1 (typeMath): unexpected error doenet-w0104 at "$c2.conditionSatisfied"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error doenet-w0104 at "$c1.conditionSatisfied"'
            - 'after step 2 (typeMath): unexpected error doenet-w0104 at "$c2.conditionSatisfied"'
```

### conditionalContent.case-copy: a case copied into another conditional is a case of it

**Statement.** A `<case>` can't be extended (REFERENCES-1.9), but it can be copied: `<case
copy="$c"/>` written in another `<conditionalContent>` is a case of that one, at the place it is
written among its cases, with the source's condition and content written again (COPIES-1.1); the
references in them keep their referents (COPIES-1.6). The source stays a case of its own
`<conditionalContent>`, which shows as it did.

```yaml case
name: a copied case is a case of the conditional it is written in, in its place
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc1">
        <case name="positiveCase" condition="$n > 0"><text>positive</text></case>
        <else><text>non-positive</text></else>
    </conditionalContent></p>
    <p><conditionalContent name="cc2">
        <case copy="$positiveCase" />
        <case condition="$n < 0 or $n > 0"><text>nonzero</text></case>
        <else><text>neither</text></else>
    </conditionalContent></p>
    <p>$cc1 | $cc2</p>
expect: { shows: "[] non-positive neither non-positive | neither" }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] positive positive positive | positive" }
    - do: typeMath
      name: n
      value: "-1"
      expect: { shows: "[-1] non-positive nonzero non-positive | nonzero" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0] non-positive neither non-positive | neither" }
expectedFailures:
    cells:
        ref: "#3836, #3015"
        reason: "copy is not read on a <case>: the copied case is an error box; a bare reference to a <conditionalContent> is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "$cc1"'
            - 'after the load: unexpected error cells-banned at "$cc2"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "$cc1"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "$cc2"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-banned at "$cc1"'
            - 'after step 2 (typeMath): unexpected error cells-banned at "$cc2"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-banned at "$cc1"'
            - 'after step 3 (typeMath): unexpected error cells-banned at "$cc2"'
            - 'after the load: unexpected error cells-unsupported-attribute at "copy=\"$positiveCase\""'
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "copy=\"$positiveCase\""'
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "copy=\"$positiveCase\""'
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "copy=\"$positiveCase\""'
```

### conditionalContent.else-copy: an else copied into another conditional is its else

**Statement.** An `<else>` can't be extended (REFERENCES-1.9), but it can be copied: `<else
copy="$e"/>` written in another `<conditionalContent>` is that one's `<else>`, shown when none of
its own cases' conditions is true, with the source's content written again (COPIES-1.1).

```yaml case
name: a copied else is the else of the conditional it is written in
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc1">
        <case condition="$n > 0"><text>hello</text></case>
        <else name="bye"><text>bye</text></else>
    </conditionalContent></p>
    <p><conditionalContent name="cc2">
        <case condition="$n < 0"><text>hello</text></case>
        <case condition="$n > 0"><text>oops</text></case>
        <else copy="$bye" />
    </conditionalContent></p>
    <p>$cc1 | $cc2</p>
expect: { shows: "[] bye bye bye | bye" }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] hello oops hello | oops" }
    - do: typeMath
      name: n
      value: "-1"
      expect: { shows: "[-1] bye hello bye | hello" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0] bye bye bye | bye" }
expectedFailures:
    cells:
        ref: "#3836, #3015"
        reason: "copy is not read on an <else>: the copied else is an error box; a bare reference to a <conditionalContent> is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "$cc1"'
            - 'after the load: unexpected error cells-banned at "$cc2"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "$cc1"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "$cc2"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-banned at "$cc1"'
            - 'after step 2 (typeMath): unexpected error cells-banned at "$cc2"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-banned at "$cc1"'
            - 'after step 3 (typeMath): unexpected error cells-banned at "$cc2"'
            - 'after the load: unexpected error cells-unsupported-attribute at "copy=\"$bye\""'
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "copy=\"$bye\""'
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "copy=\"$bye\""'
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "copy=\"$bye\""'
```

### conditionalContent.else-no-condition: an `<else>` has no `condition` and no `conditionSatisfied`

**Statement.** An `<else>` is shown when no case's condition is true, and has no condition of its
own: it has no `condition` attribute, and no `conditionSatisfied` property. A `condition` written
on an `<else>` is an attribute it doesn't have, an error at the attribute, and the `<else>` is made
as if it weren't written (DIAGNOSTICS-2.8). `$e.conditionSatisfied` of an `<else>` named `e` is a
property it doesn't have, an error at the reference (DIAGNOSTICS-2.7).

```yaml case
principle: DIAGNOSTICS-2.8
name: a condition written on an else is an error at it, and the else is shown as if it weren't written
doenetML: |
    <mathInput name="n" />
    <conditionalContent>
        <case condition="$n > 0">positive</case>
        <else condition="false">other</else>
    </conditionalContent>
expect:
    shows: "[] other ⟦e0004⟧"
    diagnostics:
        - { level: error, marks: condition="false", code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#3869"
        reason: "the else reads its condition, so it isn't shown, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "condition=\"false\""'
    cells:
        ref: "#3870"
        reason: "the else reads its condition, so it isn't shown, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "condition=\"false\""'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: an else has no conditionSatisfied, an error at the reference
doenetML: |
    <mathInput name="n" />
    <conditionalContent>
        <case condition="$n > 0">positive</case>
        <else name="e">other</else>
    </conditionalContent>
    <p>$e.conditionSatisfied</p>
expect:
    shows: "[] other ⟦e0106⟧"
    diagnostics:
        - { level: error, marks: $e.conditionSatisfied, code: doenet-e0106 }
expectedFailures:
    js:
        ref: "#3869"
        reason: "an else has a conditionSatisfied, always true"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$e.conditionSatisfied"'
```

## In math

### conditionalContent.in-math: in a math, the case shown is math text read where the conditional is written

**Statement.** A `<conditionalContent>` written in a `<math>`, whose cases are text and references,
is read as the text of the case shown, written where the conditional is: the math follows the
case as the conditions change (PLACEMENT-1.1, CHOICES-1.3).

```yaml case
name: a conditional in a math is the text of the case shown
doenetML: |
    <booleanInput name="b"/>
    <p><math name="m">2<conditionalContent><case condition="$b">x</case><else>y</else></conditionalContent></math></p>
    <number name="n">2</number>
    <p><math name="k"><conditionalContent><case condition="$n > 1">$n</case><else>0</else></conditionalContent>+1</math> <number>$k</number></p>
expect: { shows: "[false] 2 y 2 2 + 1 3" }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] 2 x 2 2 + 1 3" } }
```

```yaml case
name: a conditional in a math spliced into an expression keeps the current core's precedence
doenetML: |
    <booleanInput name="b"/>
    <p><math name="m">2<conditionalContent><case condition="$b">x</case><else>y+1</else></conditionalContent></math></p>
expect: { shows: "[false] 2 y + 1" }
expectedFailures:
    cells:
        ref: "#4504"
        reason: "the case shown is read as a value written there: 2(y+1), not the spliced 2y+1"
        fails:
            - "after the load: shows"
```

## Extends

### conditionalContent.extend: an extend shows the case its source shows, linked to it

**Statement.** `<conditionalContent extend="$cc"/>` has no conditions of its own (REFERENCES-1.9):
it shows the case `cc` shows, and changes case when `cc` does. What it shows is linked to what `cc`
shows, so what a reader enters in an input of one is in the other's. A name inside is reached
through the extend's own name, `$e.x` (REFERENCES-1.10), under the same rule of every branch as
`$cc.x` (CHOICES-1.5), and an extend of the extend is the same again. Each case's inputs and
answers in the extend are that case's: what was entered or submitted in one case isn't applied to
another's, and comes back with its case (CHOICES-1.4).

```yaml case
principle: REFERENCES-1.10
name: an extend, and an extend of it, show the case their source shows, and reach its names
doenetML: |
    <mathInput name="n" />
    <p>a: <conditionalContent name="cc">
        <case condition="$n < 0"><text name="t">dog</text></case>
        <case condition="$n <= 1"><text name="t">cat</text></case>
        <else><text name="t">mouse</text></else>
    </conditionalContent></p>
    <p>a1: <text extend="$cc" name="a1" /> $a1.value</p>
    <p>b: <conditionalContent extend="$cc" name="cc2" /></p>
    <p>b1: <text extend="$cc2.t" name="b1" /> $b1.value</p>
    <p>c: <conditionalContent extend="$cc2" name="cc3" /> $cc3.t</p>
expect: { shows: "[] a: mouse a1: mouse mouse b: mouse b1: mouse mouse c: mouse mouse" }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] a: cat a1: cat cat b: cat b1: cat cat c: cat cat" }
    - do: typeMath
      name: n
      value: "10"
      expect: { shows: "[10] a: mouse a1: mouse mouse b: mouse b1: mouse mouse c: mouse mouse" }
    - do: typeMath
      name: n
      value: "-1"
      expect: { shows: "[-1] a: dog a1: dog dog b: dog b1: dog dog c: dog dog" }
    - do: typeMath
      name: n
      value: "x"
      expect: { shows: "[x] a: mouse a1: mouse mouse b: mouse b1: mouse mouse c: mouse mouse" }
expectedFailures:
    cells:
        ref: "#3881"
        reason: "an extend of a <conditionalContent> is refused, and names reached through it are unknown"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent extend=\"$cc2\" name=\"cc3\" />"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.t"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc3.t"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc2\" name=\"cc3\" />"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc2.t"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc3.t"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after step 2 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc2\" name=\"cc3\" />"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc2.t"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc3.t"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after step 3 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc2\" name=\"cc3\" />"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cc2.t"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cc3.t"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after step 4 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc2\" name=\"cc3\" />"'
            - 'after step 4 (typeMath): unexpected error cells-unknown-prop at "$cc2.t"'
            - 'after step 4 (typeMath): unexpected error cells-unknown-prop at "$cc3.t"'
```

```yaml case
principle: CHOICES-1.4
name: what is entered in an extend's case is in its source's, and stays with that case
doenetML: |
    <mathInput name="n" prefill="1" />
    <conditionalContent name="cc">
        <case condition="$n < 0"><p>Favorite animal? <textInput name="response" /></p><p>I like $response, too.</p></case>
        <else><p>Name? <textInput name="response" /></p><p>Hello, $response!</p></else>
    </conditionalContent>
    <conditionalContent name="cc2" extend="$cc" />
    <p>Again: $cc2.response</p>
expect: { shows: "[1] Name? [] Hello, ! Name? [] Hello, ! Again:" }
steps:
    - do: typeText
      name: cc2.response
      value: Fred
      expect: { shows: "[1] Name? [Fred] Hello, Fred! Name? [Fred] Hello, Fred! Again: Fred" }
    - do: typeMath
      name: n
      value: "-1"
      expect:
          { shows: "[-1] Favorite animal? [] I like , too. Favorite animal? [] I like , too. Again:" }
    - do: typeText
      name: cc2.response
      value: dogs
      expect:
          {
              shows: "[-1] Favorite animal? [dogs] I like dogs, too. Favorite animal? [dogs] I like dogs, too. Again: dogs",
          }
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] Name? [Fred] Hello, Fred! Name? [Fred] Hello, Fred! Again: Fred" }
    - do: typeText
      name: cc.response
      value: Goodbye
      expect:
          { shows: "[3] Name? [Goodbye] Hello, Goodbye! Name? [Goodbye] Hello, Goodbye! Again: Goodbye" }
expectedFailures:
    cells:
        ref: "#3881"
        reason: "an extend of a <conditionalContent> is refused, so its input can't be found"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\" />"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.response"'
            - 'after step 1 (typeText): Error: "cc2.response" does not resolve'
```

```yaml case
principle: CHOICES-1.4
name: each case's answer in an extend is its own, and gets its submission back
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b"><answer name="ans"><mathInput name="mi" /><award>x</award></answer></case>
        <else><answer name="ans"><mathInput name="mi" /><award>y</award></answer></else>
    </conditionalContent>
    <conditionalContent extend="$cc" name="e" />
    <p>$e.ans.creditAchieved $e.ans.justSubmitted</p>
expect: { shows: "[true] [answer] [answer] 0 false" }
steps:
    - do: typeMath
      name: e.mi
      value: x
      expect: { shows: "[true] [answer] [answer] 0 false" }
    - do: submit
      name: e.ans
      expect: { shows: "[true] [answer] [answer] 1 true" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [answer] [answer] 0 false" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [answer] [answer] 1 true" }
expectedFailures:
    cells:
        ref: "#3881"
        reason: "an extend of a <conditionalContent> is refused, so its answer can't be found"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"e\" />"'
            - 'after the load: unexpected error cells-path-too-deep at "$e.ans.creditAchieved"'
            - 'after the load: unexpected error cells-path-too-deep at "$e.ans.justSubmitted"'
            - 'after step 1 (typeMath): Error: "e.mi" does not resolve'
```

```yaml case
principle: CHOICES-1.5
name: a name one case lacks is an error through an extend and an extend of it
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc">
        <case condition="$n < 0"><text name="a">dog</text> <math name="b">x</math> <text name="c">optional</text></case>
        <case condition="$n <= 1"><text name="a">cat</text> <math name="b">y</math></case>
        <else><text name="a">mouse</text> <math name="b">z</math></else>
    </conditionalContent></p>
    <p><math extend="$cc.b" /></p>
    <p><conditionalContent name="cc2" extend="$cc" /></p>
    <p>$cc2.a|$cc2.b|$cc2.c</p>
    <p><conditionalContent extend="$cc2" name="cc3" /></p>
    <p>$cc3.a|$cc3.b|$cc3.c</p>
expect:
    shows: "[] mouse z z mouse z mouse|z|⟦e0093⟧ mouse z mouse|z|⟦e0093⟧"
    diagnostics:
        - { level: error, marks: $cc2.c, code: doenet-e0093 }
        - { level: error, marks: $cc3.c, code: doenet-e0093 }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] cat y y cat y cat|y|⟦e0093⟧ cat y cat|y|⟦e0093⟧"
          diagnostics:
              - { level: error, marks: $cc2.c, code: doenet-e0093 }
              - { level: error, marks: $cc3.c, code: doenet-e0093 }
    - do: typeMath
      name: n
      value: "-1"
      expect:
          shows: "[-1] dog x optional x dog x optional dog|x|⟦e0093⟧ dog x optional dog|x|⟦e0093⟧"
          diagnostics:
              - { level: error, marks: $cc2.c, code: doenet-e0093 }
              - { level: error, marks: $cc3.c, code: doenet-e0093 }
    - do: typeMath
      name: n
      value: x
      expect:
          shows: "[x] mouse z z mouse z mouse|z|⟦e0093⟧ mouse z mouse|z|⟦e0093⟧"
          diagnostics:
              - { level: error, marks: $cc2.c, code: doenet-e0093 }
              - { level: error, marks: $cc3.c, code: doenet-e0093 }
expectedFailures:
    cells:
        ref: "#3881"
        reason: "an extend of a <conditionalContent> is refused, and names reached through it are unknown"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\" />"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent extend=\"$cc2\" name=\"cc3\" />"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.a"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.b"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc3.a"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc3.b"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\" />"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc2\" name=\"cc3\" />"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc2.a"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc2.b"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc3.a"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc3.b"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\" />"'
            - 'after step 2 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc2\" name=\"cc3\" />"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc2.a"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc2.b"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc3.a"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc3.b"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\" />"'
            - 'after step 3 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc2\" name=\"cc3\" />"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cc2.a"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cc2.b"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cc3.a"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cc3.b"'
```

```yaml case
principle: CHOICES-1.5
name: a name no branch declares is an error through an extend, where the cases hold several components
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc">
        <case condition="$n < 0"><text name="a">dog</text> <math name="b">x</math></case>
        <else><text name="a">mouse</text> <math name="b">z</math></else>
    </conditionalContent></p>
    <p><conditionalContent name="cc2" extend="$cc" /></p>
    <p>$cc2.d|$cc2.a</p>
expect:
    shows: "[] mouse z mouse z ⟦⟧|mouse"
    diagnostics:
        - { level: error, marks: $cc2.d }
steps:
    - do: typeMath
      name: n
      value: "-1"
      expect:
          shows: "[-1] dog x dog x ⟦⟧|dog"
          diagnostics:
              - { level: error, marks: $cc2.d }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a property after a wrapper of several is warning w0191 and a blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$cc2.d"'
            - 'after the load: unexpected warning doenet-w0191 at "$cc2.d"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no error at "$cc2.d"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0191 at "$cc2.d"'
    cells:
        ref: "#3881"
        reason: "an extend of a <conditionalContent> is refused, and names reached through it are unknown"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\" />"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.a"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\" />"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc2.a"'
```

```yaml case
principle: CHOICES-1.5
name: an extend of the single-case form shows what its source shows, and names reached through it are blank while it shows nothing
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc" condition="$n > 0"><text name="a">dog</text> mouse <text name="b">cat</text></conditionalContent></p>
    <p><conditionalContent extend="$cc" name="cc2" /></p>
    <p>[$cc2.a] [$cc2.b]</p>
expect: { shows: "[] [＿] [＿]" }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] dog mouse cat dog mouse cat [dog] [cat]" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0] [＿] [＿]" }
expectedFailures:
    cells:
        ref: "#3881"
        reason: "an extend of a <conditionalContent> is refused, and names reached through it are unknown"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.a"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.b"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc2.a"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc2.b"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc2.a"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc2.b"'
```

```yaml case
principle: [CHOICES-1.5, NAMES-1.5]
name: an extend shows its source's case, whose content reads what is written before and after the conditional, and reaches its names
doenetML: |
    <text name="x1">dog</text><text name="x2">cat</text><text name="x3">mouse</text>
    <mathInput name="n" />
    <p><conditionalContent name="cc">
      <case condition="$n < 0"><text name="animal" extend="$x1" /> <text name="plant" extend="$y1" /> <math name="p" simplify>3<math name="a1">x</math><math name="b1">a</math> + $a1$b1</math></case>
      <case condition="$n <= 1"><text name="animal" extend="$x2" /> <text name="plant" extend="$y2" /> <math name="p" simplify>4<math name="a2">y</math><math name="b2">b</math> + $a2$b2</math></case>
      <else><text name="animal" extend="$x3" /> <text name="plant" extend="$y3" /> <math name="p" simplify>5<math name="a3">z</math><math name="b3">c</math> + $a3$b3</math></else>
    </conditionalContent></p>
    <text name="y1">tree</text><text name="y2">shrub</text><text name="y3">bush</text>
    <p><text extend="$cc.animal" /> <text extend="$cc.plant" /> <math extend="$cc.p" /></p>
    <p><conditionalContent extend="$cc" name="cc2" /></p>
    <p><text extend="$cc2.animal" /> <text extend="$cc2.plant" /> <math extend="$cc2.p" /></p>
expect:
    {
        shows: "dog cat mouse [] mouse bush 6 c z tree shrub bush mouse bush 6 c z mouse bush 6 c z mouse bush 6 c z",
    }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          {
              shows: "dog cat mouse [1] cat shrub 5 b y tree shrub bush cat shrub 5 b y cat shrub 5 b y cat shrub 5 b y",
          }
    - do: typeMath
      name: n
      value: "-1"
      expect:
          {
              shows: "dog cat mouse [-1] dog tree 4 a x tree shrub bush dog tree 4 a x dog tree 4 a x dog tree 4 a x",
          }
    - do: typeMath
      name: n
      value: "10"
      expect:
          {
              shows: "dog cat mouse [10] mouse bush 6 c z tree shrub bush mouse bush 6 c z mouse bush 6 c z mouse bush 6 c z",
          }
expectedFailures:
    cells:
        ref: "#3881"
        reason: "an extend of a <conditionalContent> is refused, and names reached through it are unknown"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.animal"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.plant"'
            - 'after the load: unexpected error cells-unknown-prop at "$cc2.p"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc2.animal"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc2.plant"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$cc2.p"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc2.animal"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc2.plant"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cc2.p"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cc2.animal"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cc2.plant"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cc2.p"'
```

```yaml case
principle: CHOICES-1.8
name: an extend of a conditional whose branches show text and references shows the same text and references
doenetML: |
    <setup><text name="animal1">fox</text><text name="verb1">jumps</text><text name="animal2">elephant</text><text name="verb2">trumpets</text></setup>
    <mathInput name="n" />
    <p name="pa">a: <conditionalContent name="cc"><case condition="$n > 0">The $animal1 $verb1.</case><else>The $animal2 $verb2.</else></conditionalContent></p>
    <p name="pPieces">pieces: <conditionalContent extend="$cc" name="cc2" /></p>
expect:
    shows: "[] a: The elephant trumpets. pieces: The elephant trumpets."
    references:
        - { ref: $pa.text, value: "a: The elephant trumpets." }
        - { ref: $pPieces.text, value: "pieces: The elephant trumpets." }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] a: The fox jumps. pieces: The fox jumps."
          references:
              - { ref: $pa.text, value: "a: The fox jumps." }
              - { ref: $pPieces.text, value: "pieces: The fox jumps." }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] a: The elephant trumpets. pieces: The elephant trumpets."
          references:
              - { ref: $pa.text, value: "a: The elephant trumpets." }
              - { ref: $pPieces.text, value: "pieces: The elephant trumpets." }
expectedFailures:
    cells:
        ref: "#3881, #3837"
        reason: "an extend of a <conditionalContent> is refused, and a <p> has no text property"
        fails:
            - "after the load: shows"
            - "after the load: $pPieces.text is"
            - 'after the load: unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): $pPieces.text is"
            - 'after step 1 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - "after step 2 (typeMath): shows"
            - "after step 2 (typeMath): $pPieces.text is"
            - 'after step 2 (typeMath): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"cc2\" />"'
            - "after the load: unexpected warning cells-unsupported at \"<p name=\\\"pPieces\\\">pieces: <conditionalContent extend=\\\"$cc\\\" name=\\\"cc2\\\" /></p>\""
            - "after step 1 (typeMath): unexpected warning cells-unsupported at \"<p name=\\\"pPieces\\\">pieces: <conditionalContent extend=\\\"$cc\\\" name=\\\"cc2\\\" /></p>\""
            - "after step 2 (typeMath): unexpected warning cells-unsupported at \"<p name=\\\"pPieces\\\">pieces: <conditionalContent extend=\\\"$cc\\\" name=\\\"cc2\\\" /></p>\""
```
