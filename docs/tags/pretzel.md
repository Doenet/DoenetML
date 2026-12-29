# `<pretzel>`

What a `<pretzel>` does: it draws the statement of each of its problems beside the answer of
another, and the reader puts the problems in order by numbering them, each the one after the problem
whose answer it is beside. This is a tag spec ([README](README.md)): each statement has an id from what it
says, `pretzel.credit`, and under it the cases that check it, run on the JavaScript core and the
cells core.

What a pretzel shares with other tags is stated by the principles, and checked there; a statement
here names the principle:

- its credit is that of the last submission (ANSWERS-1.1), and `maxNumAttempts` limits the
  submissions (ANSWERS-1.4);
- the order of its problems is a selection, made from the variant and counted among the variants
  (CHOICES-1.1, CHOICES-2.10);
- a `copyWithState` keeps the order and the random choices (COPIES-1.3, which checks it), and a
  `copy` makes its own (COPIES-1.1).

A result reads as the principle cases do: `shows` gives a pretzel's problems in the order drawn, each
as the answer beside it, its box in brackets and its statement. The boxes have no names, so a step
names one by the statement beside it (`beside`).

## The problems

### pretzel.arrangement: each statement is drawn beside a box and the answer of the problem before it

**Statement.** Each `<problem>` of a pretzel holds a `<statement>` and an `<answer>`. The problems are
drawn in an order made from the variant. Each statement has a box to type in, and beside it an
answer: that of the problem written before it, and beside the first problem's the last one's. An answer's content is
shown there, but not its `<label>` or its `<shortDescription>`. A problem with `isDistractor` is
beside its own answer, and is passed over in finding the problem before another. What else a problem
holds, such as a `<hint>`, isn't shown, with a warning at it (DIAGNOSTICS-2.1).

```yaml case
name: each statement is beside the answer of the problem before it, a distractor beside its own, and nothing else a problem holds is shown
doenetML: |
    <pretzel name="p" mode="circuit"><problem><statement><p>P1</p></statement><answer>A1</answer></problem><problem><statement>P2</statement><hint>H</hint><p>more</p><answer>A2</answer></problem></pretzel>
    <pretzel name="q" mode="circuit"><problem><statement>Q1</statement><answer><math>x</math></answer></problem><problem isDistractor><statement>D</statement><answer>B</answer></problem></pretzel>
    <p name="n">$p.numProblems $q.numProblems</p>
expect:
    showsOf:
        - { name: p, shows: "A2 [1] P1 A1 [] P2" }
        - { name: q, shows: "x [1] Q1 B [] D" }
        - { name: n, shows: "2 2" }
    diagnostics:
        - { level: warning, marks: <hint>H</hint> }
        - { level: warning, marks: <p>more</p> }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<hint>H</hint>"'
            - 'no warning at "<p>more</p>"'
    cells:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<hint>H</hint>"'
            - 'no warning at "<p>more</p>"'
```

```yaml case
name: an answer's label and short description aren't shown beside a statement
doenetML: <pretzel name="p" mode="circuit"><problem><statement>S1</statement><answer><label>L1</label><text>K1</text> <text>K2</text></answer></problem><problem><statement>S2</statement><answer><shortDescription>D2</shortDescription><text>K3</text></answer></problem></pretzel>
expect: { shows: "K3 [1] S1 K1 K2 [] S2" }
expectedFailures:
    cells:
        ref: "#5496"
        reason: "the label is shown"
        fails:
            - 'after the load: shows'
```

### pretzel.problems: a problem without a statement or an answer is a warning, and one made with `copy` or `extend` is ignored

**Statement.** A problem written with no `<statement>`, or no `<answer>`, or neither, is a warning at it; it is
drawn with the part it has. A pretzel's problems are written out in it: a `<problem>` made with
`copy` or `extend` is ignored, with a warning at it, so it isn't counted in `numProblems`, nor are its
random choices among the variants.

```yaml case
name: a problem without a statement or an answer is a warning at it, and the others are graded
principle: DIAGNOSTICS-2.4
doenetML: |
    <pretzel name="p"><problem><statement>S1</statement><answer>1</answer></problem><problem><statement>S2</statement></problem></pretzel>
    <pretzel name="q" mode="circuit"><problem><statement>T1</statement><answer>1</answer></problem><problem><answer>2</answer></problem></pretzel>
    <pretzel name="r" mode="circuit"><problem><statement>U1</statement><answer>3</answer></problem><problem/></pretzel>
    <p name="n">$p.numProblems $q.numProblems $r.numProblems|$p.creditAchieved</p>
expect:
    showsOf: [{ name: q, shows: "2 [1] T1 1 []" }, { name: r, shows: "[1] U1 3 []" }, { name: n, shows: "2 2 2|0" }]
    diagnostics: &missing
        - { level: warning, marks: "<problem><statement>S2</statement></problem>", code: doenet-w0076 }
        - { level: warning, marks: "<problem><answer>2</answer></problem>", code: doenet-w0076 }
        - { level: warning, marks: "<problem/>", code: doenet-w0076 }
steps:
    - { do: typeText, name: p, beside: S1, value: "1", expect: { showsOf: [{ name: n, shows: "2 2 2|0" }] } }
    - { do: typeText, name: p, beside: S2, value: "2", expect: { showsOf: [{ name: n, shows: "2 2 2|0" }] } }
    - { do: submit, name: p, expect: { showsOf: [{ name: n, shows: "2 2 2|1" }] } }
expectedFailures:
    js:
        ref: "#5497"
        reason: "one warning for each pretzel, at the whole pretzel"
        fails:
            - 'no warning at "<problem><statement>S2</statement></problem>"'
            - 'no warning at "<problem><answer>2</answer></problem>"'
            - 'no warning at "<problem/>"'
            - 'unexpected warning doenet-w0076 at "<pretzel name=\"p\"><problem><statement>S1</statement><answer>1</answer></problem><problem><statement>S2</statement></problem></pretzel>"'
            - 'unexpected warning doenet-w0076 at "<pretzel name=\"q\" mode=\"circuit\"><problem><statement>T1</statement><answer>1</answer></problem><problem><answer>2</answer></problem></pretzel>"'
            - 'unexpected warning doenet-w0076 at "<pretzel name=\"r\" mode=\"circuit\"><problem><statement>U1</statement><answer>3</answer></problem><problem/></pretzel>"'
    cells:
        ref: "#5497"
        reason: "one warning for each pretzel, at the whole pretzel"
        fails:
            - 'no warning at "<problem><statement>S2</statement></problem>"'
            - 'no warning at "<problem><answer>2</answer></problem>"'
            - 'no warning at "<problem/>"'
            - 'unexpected warning doenet-w0076 at "<pretzel name=\"p\"><problem><statement>S1</statement><answer>1</answer></problem><problem><statement>S2</statement></problem></pretzel>"'
            - 'unexpected warning doenet-w0076 at "<pretzel name=\"q\" mode=\"circuit\"><problem><statement>T1</statement><answer>1</answer></problem><problem><answer>2</answer></problem></pretzel>"'
            - 'unexpected warning doenet-w0076 at "<pretzel name=\"r\" mode=\"circuit\"><problem><statement>U1</statement><answer>3</answer></problem><problem/></pretzel>"'
```

```yaml case
name: a problem made with copy or extend is ignored, with a warning at it, and its random choices aren't counted among the variants
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><problem name="q3"><statement>P3</statement><answer>A3</answer></problem></setup>
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem copy="$q3"/><problem extend="$q3"><statement><selectFromSequence to="5"/></statement></problem></pretzel>
    <pretzel name="r"><problem copy="$q3"/></pretzel>
    <p name="n">$p.numProblems $r.numProblems</p>
expect:
    numVariants: 1
    showsOf: [{ name: p, shows: "A2 [1] P1 A1 [] P2" }, { name: r, shows: "" }, { name: n, shows: "2 0" }]
    diagnostics:
        - { level: warning, marks: '<problem copy="$q3"/>', code: doenet-w0176 }
        - { level: warning, marks: '<problem extend="$q3"><statement><selectFromSequence to="5"/></statement></problem>', code: doenet-w0176 }
        - { level: warning, marks: '<problem copy="$q3"/>', code: doenet-w0176 }
expectedFailures:
    js:
        ref: "#5497"
        reason: "one warning for each pretzel, at the whole pretzel"
        fails:
            - 'no warning at "<problem copy=\"$q3\"/>"'
            - 'no warning at "<problem extend=\"$q3\"><statement><selectFromSequence to=\"5\"/></statement></problem>"'
            - 'unexpected warning doenet-w0176 at "<pretzel name=\"p\" mode=\"circuit\"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem copy=\"$q3\"/><problem extend=\"$q3\"><statement><selectFromSequence to=\"5\"/></statement></problem></pretzel>"'
            - 'unexpected warning doenet-w0176 at "<pretzel name=\"r\"><problem copy=\"$q3\"/></pretzel>"'
    cells:
        ref: "#5498"
        reason: "an error at each, with a box"
        fails:
            - 'no warning at "<problem copy=\"$q3\"/>"'
            - 'no warning at "<problem extend=\"$q3\"><statement><selectFromSequence to=\"5\"/></statement></problem>"'
            - 'unexpected error doenet-e0063 at "<problem copy=\"$q3\"/>"'
            - 'unexpected error doenet-e0063 at "<problem extend=\"$q3\"><statement><selectFromSequence to=\"5\"/></statement></problem>"'
```

## The order

### pretzel.variants: the orders of its problems, and the random choices shown in them, are its variants

**Statement.** The order of the problems is counted among the document's variants, with the random
choices in the statements and answers (CHOICES-2.10): three problems have six orders, and with
`mode="circuit"`, which keeps the first problem first, two. A random choice a problem holds outside
its statement and answer isn't shown, so it isn't counted, and a `<variantControl>` there is ignored, each with a warning at it.

```yaml case
name: a pretzel's variants are its orders times the choices in its statements and answers, and each is different
principle: CHOICES-2.10
doenetML: <pretzel name="p"><problem><statement>P1 <selectFromSequence to="2"/></statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
expect: { numVariants: 4, showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«b»" }] } }
```

```yaml case
name: three problems have six orders, a circuit's two, which keep the first problem first, and choices in a statement, an answer and a distractor are counted
principle: CHOICES-2.10
doenetML: <pretzel mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>
expect: { numVariants: 2 }
steps:
    - { do: load, doenetML: '<pretzel><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>', expect: { numVariants: 6 } }
    - { do: load, doenetML: '<pretzel mode="circuit"><problem><statement>P1 <selectFromSequence to="2"/></statement><answer>A1</answer></problem><problem><statement>P2</statement><answer><selectFromSequence to="3"/></answer></problem><problem isDistractor><statement>P3 <selectFromSequence to="2"/></statement><answer>A3</answer></problem></pretzel>', expect: { numVariants: 24 } }
```

```yaml case
name: a random choice outside a problem's statement and answer isn't counted, and a variantControl there is ignored
principle: CHOICES-2.10
doenetML: <pretzel><problem><selectFromSequence to="5"/><hint><p><selectFromSequence to="7"/></p></hint><statement>P1 <selectFromSequence to="3"/></statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
expect:
    numVariants: 6
    diagnostics:
        - { level: warning, marks: <selectFromSequence to="5"/> }
        - { level: warning, marks: <hint><p><selectFromSequence to="7"/></p></hint> }
steps:
    - { do: load, doenetML: '<pretzel><problem><variantControl numVariants="10"/><statement>P1 <selectFromSequence to="3"/></statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>', expect: { numVariants: 6, diagnostics: [{ level: warning, marks: <variantControl numVariants="10"/> }] } }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'after the load: no warning at "<selectFromSequence to=\"5\"/>"'
            - 'after the load: no warning at "<hint><p><selectFromSequence to=\"7\"/></p></hint>"'
            - 'after step 1 (load): no warning at "<variantControl numVariants=\"10\"/>"'
    cells:
        ref: "#5499, #5558"
        reason: "the choices are counted, with no warning at what is left out"
        fails:
            - 'after the load: no warning at "<selectFromSequence to=\"5\"/>"'
            - 'after the load: no warning at "<hint><p><selectFromSequence to=\"7\"/></p></hint>"'
            - 'after step 1 (load): no warning at "<variantControl numVariants=\"10\"/>"'
            - 'after the load: the document has'
```

### pretzel.circuit: with `mode="circuit"`, the first problem is drawn first and numbered 1

**Statement.** With `mode="circuit"` the first problem written is drawn first, its box holds 1, and
the reader can't change it. The first problem can't be a distractor: `isDistractor` on it is an error at the attribute (DIAGNOSTICS-2.8).
`mode` is `pretzel` when it isn't written.

```yaml case
name: a circuit draws its first problem first in every variant, its box holding a 1 that can't be changed
principle: INHERITANCE-1.4
variants: [1, 2]
doenetML: |
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>
    <pretzel name="q"><problem><statement>Q1</statement><answer>B1</answer></problem></pretzel>
    <p name="m">$p.mode $q.mode|$p.currentResponses[1]</p>
expect:
    showsOf: [{ name: p, shows: "A3 [1] P1 «rest»" }, { name: m, shows: "circuit pretzel|1" }]
steps:
    - { do: typeText, name: p, beside: P1, value: "3", expect: { showsOf: [{ name: p, shows: "A3 [1] P1 «rest»" }, { name: m, shows: "circuit pretzel|1" }] } }
    - { do: typeText, name: p, beside: P2, value: "3", expect: { showsOf: [{ name: p, shows: "A3 [1] P1 «≠rest»" }] } }
```

```yaml case
name: a circuit whose first problem is a distractor is an error at isDistractor, and the rest renders
principle: [DIAGNOSTICS-2.8, DIAGNOSTICS-2.5]
doenetML: |
    <pretzel name="p" mode="circuit"><problem isDistractor><statement>D1</statement><answer>B1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <p name="end">end</p>
expect:
    showsOf: [{ name: end, shows: end }]
    diagnostics: [{ level: error, marks: isDistractor, code: doenet-e0001 }]
expectedFailures:
    js:
        ref: "#5497"
        reason: "the error is at the whole pretzel"
        fails:
            - 'no error at "isDistractor"'
            - 'unexpected error doenet-e0001 at "<pretzel name=\"p\" mode=\"circuit\"><problem isDistractor><statement>D1</statement><answer>B1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>"'
    cells:
        ref: "#5497"
        reason: "the error is at the whole pretzel"
        fails:
            - 'no error at "isDistractor"'
            - 'unexpected error doenet-e0001 at "<pretzel name=\"p\" mode=\"circuit\"><problem isDistractor><statement>D1</statement><answer>B1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>"'
```

## Grading

### pretzel.credit: full credit when the numbers follow the answers around and each distractor is marked `x`

**Statement.** A pretzel is graded as a whole, 1 or 0. It is right when each problem's number is one
more than that of the problem whose answer it is beside, wrapping around at the end, so the reader
may start at any problem and with any number; and when each distractor, which has no number, is marked
`x`, a capital `X` too. A box left blank earns none. In a circuit, the reader starts from the 1
in the first box.

```yaml case
name: numbers that go around in the order written are right wherever they start, and others, or a box left blank, are wrong
principle: ANSWERS-1.1
variants: [1, 2, 3]
doenetML: |
    <pretzel name="p"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>
    <p name="c">$p.creditAchieved</p>
expect: { showsOf: [{ name: c, shows: "0" }] }
steps:
    - { do: typeText, name: p, beside: P1, value: "1", expect: {} }
    - { do: typeText, name: p, beside: P2, value: "2", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "0" }] } }
    - { do: typeText, name: p, beside: P3, value: "3", expect: { showsOf: [{ name: c, shows: "0" }] } }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "1" }] } }
    # around from the second problem
    - { do: typeText, name: p, beside: P1, value: "3", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "0" }] } }
    - { do: typeText, name: p, beside: P2, value: "1", expect: {} }
    - { do: typeText, name: p, beside: P3, value: "2", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "1" }] } }
    # from 12
    - { do: typeText, name: p, beside: P1, value: "12", expect: {} }
    - { do: typeText, name: p, beside: P2, value: "13", expect: {} }
    - { do: typeText, name: p, beside: P3, value: "14", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "1" }] } }
    # the wrong way around
    - { do: typeText, name: p, beside: P1, value: "14", expect: {} }
    - { do: typeText, name: p, beside: P3, value: "12", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "0" }] } }
```

```yaml case
name: a distractor is marked x or X and takes no number, and a pretzel of distractors alone needs each marked
variants: [1, 2]
doenetML: |
    <pretzel name="p"><problem><statement>P1</statement><answer>A1</answer></problem><problem isDistractor><statement>D</statement><answer>B</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>
    <pretzel name="q"><problem isDistractor><statement>E1</statement><answer>C1</answer></problem><problem isDistractor><statement>E2</statement><answer>C2</answer></problem></pretzel>
    <p name="c">$p.creditAchieved $q.creditAchieved</p>
expect: { showsOf: [{ name: c, shows: "0 0" }] }
steps:
    - { do: typeText, name: p, beside: P1, value: "1", expect: {} }
    - { do: typeText, name: p, beside: D, value: "2", expect: {} }
    - { do: typeText, name: p, beside: P2, value: "3", expect: {} }
    - { do: typeText, name: p, beside: P3, value: "4", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "0 0" }] } }
    - { do: typeText, name: p, beside: D, value: X, expect: {} }
    - { do: typeText, name: p, beside: P2, value: "2", expect: {} }
    - { do: typeText, name: p, beside: P3, value: "3", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "1 0" }] } }
    - { do: typeText, name: p, beside: D, value: x, expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "1 0" }] } }
    - { do: typeText, name: q, beside: E1, value: X, expect: {} }
    - { do: typeText, name: q, beside: E2, value: "9", expect: {} }
    - { do: submit, name: q, expect: { showsOf: [{ name: c, shows: "1 0" }] } }
    - { do: typeText, name: q, beside: E2, value: X, expect: {} }
    - { do: submit, name: q, expect: { showsOf: [{ name: c, shows: "1 1" }] } }
```

```yaml case
name: a circuit is numbered from the 1 in its first box, passing over a distractor marked X
variants: [1, 2]
doenetML: |
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem isDistractor><statement>D</statement><answer>B</answer></problem><problem><statement>P4</statement><answer>A4</answer></problem></pretzel>
    <p name="c">$p.creditAchieved</p>
expect: { showsOf: [{ name: c, shows: "0" }] }
steps:
    - { do: typeText, name: p, beside: P2, value: "2", expect: {} }
    - { do: typeText, name: p, beside: D, value: X, expect: {} }
    - { do: typeText, name: p, beside: P4, value: "3", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "1" }] } }
    - { do: typeText, name: p, beside: P2, value: "3", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: c, shows: "0" }] } }
```

### pretzel.properties: its responses are the texts in its boxes, in the order drawn, and a submission is counted

**Statement.** `$p.currentResponses` are the texts typed in the boxes, and `$p.submittedResponses`
those last submitted, each in the order the problems are drawn. `numSubmissions` counts the
submissions, and `maxNumAttempts`, the pretzel's own or the host's, limits them, `numAttemptsLeft`
of them left (ANSWERS-1.4): with none left, the pretzel is disabled, and takes no typing and no
submission. A reload keeps what was typed and the credit (SAVING-2.1).

```yaml case
name: the responses are read in the order drawn, whatever it is
variants: [1, 2, 3]
doenetML: |
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>
    <p name="r">$p.currentResponses</p><p name="s">$p.submittedResponses[2] $p.submittedResponses[3]</p>
expect: { showsOf: [{ name: r, shows: "1, , " }] }
steps:
    - { do: typeText, name: p, beside: P2, value: u, expect: {} }
    # the boxes as drawn: 1, then those of P2 and P3 in the variant's order
    - { do: typeText, name: p, beside: P3, value: v, expect: { showsOf: [{ name: p, shows: "«a» [1] «b» [«second»] «c» [«third»] «d»" }, { name: r, shows: "1, «second», «third»" }] } }
    - { do: submit, name: p, expect: { showsOf: [{ name: s, shows: "«second» «third»" }] } }
```

```yaml case
name: the responses submitted stay as they were until the next submission, through a reload
principle: SAVING-2.1
doenetML: |
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <p name="r">$p.currentResponses|$p.submittedResponses[2]|$p.numSubmissions|$p.creditAchieved</p>
expect: { showsOf: [{ name: r, shows: "1, |＿|0|0" }] }
steps:
    - { do: typeText, name: p, beside: P2, value: "2", expect: { showsOf: [{ name: r, shows: "1, 2|＿|0|0" }] } }
    - { do: submit, name: p, expect: { showsOf: [{ name: r, shows: "1, 2|2|1|1" }] } }
    - { do: typeText, name: p, beside: P2, value: x, expect: { showsOf: [{ name: r, shows: "1, x|2|1|1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "A2 [1] P1 A1 [x] P2" }, { name: r, shows: "1, x|2|1|1" }] } }
    - { do: submit, name: p, expect: { showsOf: [{ name: r, shows: "1, x|x|2|0" }] } }
expectedFailures:
    cells:
        ref: "#5502"
        reason: "a response not submitted yet shows nothing, not a blank"
        fails:
            - 'after the load: r shows'
            - 'after step 1 (typeText): r shows'
```

```yaml case
name: the responses last submitted, read whole, are all of them
principle: LISTS-1.2
doenetML: |
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <p name="s">$p.submittedResponses</p>
expect: {}
steps:
    - { do: typeText, name: p, beside: P2, value: "2", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: s, shows: "1, 2" }] } }
expectedFailures:
    cells:
        ref: "#5561"
        reason: "only the first is shown"
        fails:
            - 'after step 2 (submit): s shows'
```

```yaml case
name: the host's maxNumAttempts caps a pretzel, which takes no typing and no submission with none left
principle: ANSWERS-1.4
flags: { maxNumAttempts: 1 }
doenetML: |
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <p name="r">$p.maxNumAttempts|$p.numAttemptsLeft|$p.numSubmissions|$p.disabled|$p.creditAchieved</p>
expect: { showsOf: [{ name: r, shows: "1|1|0|false|0" }] }
steps:
    - { do: typeText, name: p, beside: P2, value: "7", expect: { showsOf: [{ name: p, shows: "A2 [1] P1 A1 [7] P2" }] } }
    - { do: submit, name: p, expect: { showsOf: [{ name: r, shows: "1|0|1|true|0" }] } }
    - { do: typeText, name: p, beside: P2, value: "2", expect: { showsOf: [{ name: p, shows: "A2 [1] P1 A1 [7] P2" }] } }
    - { do: submit, name: p, expect: { showsOf: [{ name: r, shows: "1|0|1|true|0" }] } }
```

```yaml case
name: a pretzel's own maxNumAttempts limits it
principle: ANSWERS-1.4
doenetML: |
    <pretzel name="p" mode="circuit" maxNumAttempts="2"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <p name="r">$p.maxNumAttempts|$p.numAttemptsLeft|$p.numSubmissions|$p.disabled|$p.creditAchieved</p>
expect: { showsOf: [{ name: r, shows: "2|2|0|false|0" }] }
steps:
    - { do: typeText, name: p, beside: P2, value: "2", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: r, shows: "2|1|1|false|1" }] } }
    - { do: typeText, name: p, beside: P2, value: "7", expect: {} }
    - { do: submit, name: p, expect: { showsOf: [{ name: r, shows: "2|0|2|true|0" }] } }
    - { do: typeText, name: p, beside: P2, value: "2", expect: { showsOf: [{ name: p, shows: "A2 [1] P1 A1 [7] P2" }] } }
    - { do: submit, name: p, expect: { showsOf: [{ name: r, shows: "2|0|2|true|0" }] } }
```

## References and copies

### pretzel.extend: a reference or an extend is the same pretzel again, and can't have problems or a mode of its own

**Statement.** `$p` and `<pretzel extend="$p"/>` show the problems of `p` in the same order, with the
same random values, and share the boxes: what is typed in one is in the other, and so is the credit
(REFERENCES-1.2, REFERENCES-2.3). An extend may write what changes only how it looks, such as
`showCorrectness`. Problems or a `mode` written on it would make another pretzel, so each is an error at
the extend (REFERENCES-1.9).

```yaml case
name: a reference to a pretzel, an extend of it and one of the section holding it show the same problems and share the boxes and the credit
principle: [REFERENCES-1.2, REFERENCES-2.3]
variants: [1, 2]
doenetML: |
    <section name="s"><title>S</title><pretzel name="p"><problem><statement>P1</statement><answer>A1 <selectFromSequence to="1000"/></answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem><statement>P3</statement><answer>A3</answer></problem></pretzel><pretzel name="e" extend="$p" showCorrectness="false"/></section>
    <div name="b">$s.p</div><pretzel name="f" extend="$s.e"/><section name="t" extend="$s"/>
    <p name="c">$s.p.creditAchieved $s.e.creditAchieved $f.creditAchieved $t.p.creditAchieved $t.e.creditAchieved</p>
expect:
    showsOf:
        - { name: s.p, shows: "«p»" }
        - { name: b, shows: "«p»" }
        - { name: s.e, shows: "«p»" }
        - { name: f, shows: "«p»" }
        - { name: t.p, shows: "«p»" }
        - { name: t.e, shows: "«p»" }
        - { name: c, shows: 0 0 0 0 0 }
steps:
    - { do: typeText, name: s.e, beside: P1, value: "1", expect: {} }
    - { do: typeText, name: s.e, beside: P2, value: "2", expect: {} }
    - do: typeText
      name: s.e
      beside: P3
      value: "3"
      expect: { showsOf: [{ name: s.p, shows: "«≠p»" }, { name: s.p, shows: "«q»" }, { name: b, shows: "«q»" }, { name: s.e, shows: "«q»" }, { name: f, shows: "«q»" }, { name: t.p, shows: "«q»" }, { name: t.e, shows: "«q»" }, { name: c, shows: 0 0 0 0 0 }] }
    - { do: submit, name: s.e, expect: { showsOf: [{ name: c, shows: 1 1 1 1 1 }] } }
    - { do: reload, expect: { showsOf: [{ name: s.p, shows: "«q»" }, { name: s.e, shows: "«q»" }, { name: f, shows: "«q»" }, { name: c, shows: 1 1 1 1 1 }] } }
expectedFailures:
    cells:
        ref: "#5500"
        reason: "the extends' problems are in another order"
        fails:
            - 'after the load (variant 1): s.e shows'
            - 'after the load (variant 1): f shows'
            - 'after the load (variant 1): t.e shows'
            - 'after step 3 (typeText) (variant 1): s.e shows'
            - 'after step 3 (typeText) (variant 1): f shows'
            - 'after step 3 (typeText) (variant 1): t.e shows'
            - 'after step 5 (reload) (variant 1): s.e shows'
            - 'after step 5 (reload) (variant 1): f shows'
            - 'after the load (variant 2): s.e shows'
            - 'after the load (variant 2): f shows'
            - 'after the load (variant 2): t.e shows'
            - 'after step 3 (typeText) (variant 2): s.e shows'
            - 'after step 3 (typeText) (variant 2): f shows'
            - 'after step 3 (typeText) (variant 2): t.e shows'
            - 'after step 5 (reload) (variant 2): s.e shows'
            - 'after step 5 (reload) (variant 2): f shows'
```

```yaml case
name: an extend of a pretzel shares its responses and its credit
principle: REFERENCES-2.3
doenetML: |
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <pretzel name="e" extend="$p"/><p name="c">$p.creditAchieved $e.creditAchieved|$p.currentResponses|$e.currentResponses|$e.mode</p>
expect: { showsOf: [{ name: e, shows: "A2 [1] P1 A1 [] P2" }, { name: c, shows: "0 0|1, |1, |circuit" }] }
steps:
    - { do: typeText, name: e, beside: P2, value: "2", expect: { showsOf: [{ name: p, shows: "A2 [1] P1 A1 [2] P2" }, { name: c, shows: "0 0|1, 2|1, 2|circuit" }] } }
    - { do: submit, name: e, expect: { showsOf: [{ name: c, shows: "1 1|1, 2|1, 2|circuit" }] } }
    - { do: reload, expect: { showsOf: [{ name: e, shows: "A2 [1] P1 A1 [2] P2" }, { name: c, shows: "1 1|1, 2|1, 2|circuit" }] } }
```

```yaml case
name: problems, or a mode, written on an extend of a pretzel are an error at the extend, and the rest renders
principle: [REFERENCES-1.9, DIAGNOSTICS-2.5]
doenetML: |
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <div name="a"><pretzel extend="$p"><problem><statement>P3</statement><answer>A3</answer></problem></pretzel></div>
    <div name="b"><pretzel extend="$p" mode="pretzel"/></div>
    <p name="end">end</p>
expect:
    showsOf:
        - { name: p, shows: "A2 [1] P1 A1 [] P2" }
        - { name: a, shows: ⟦⟧ }
        - { name: b, shows: ⟦⟧ }
        - { name: end, shows: end }
    diagnostics:
        - { level: error, marks: '<pretzel extend="$p"><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>', code: doenet-e0057 }
        - { level: error, marks: '<pretzel extend="$p" mode="pretzel"/>', code: doenet-e0056 }
expectedFailures:
    cells:
        ref: "#5500"
        reason: "no error, and the extend is another pretzel"
        fails:
            - 'after the load: a shows'
            - 'after the load: b shows'
            - 'no error at "<pretzel extend=\"$p\"><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>"'
            - 'no error at "<pretzel extend=\"$p\" mode=\"pretzel\"/>"'
```

### pretzel.copy: a `copy` is a new pretzel, which takes more problems, or another mode; a `copyWithState` starts as its source is

**Statement.** `<pretzel copy="$p"/>` is `p`'s DoenetML written again (COPIES-1.1): it makes an order
and random choices of its own, and has its own boxes, so typing in one leaves the other as it was.
Problems written in it are arranged together with its source's (COPIES-1.10), and a `mode` on it is its
own (COPIES-1.12). A `copyWithState` starts with its source's order, random choices and responses, then keeps its
own (COPIES-1.2, COPIES-1.3); a pretzel copied beside it changes neither.

```yaml case
name: a copy of a pretzel arranges the problems written in it with its source's, is graded on all of them, and has its own boxes
principle: [COPIES-1.1, COPIES-1.10]
variants: [1, 2, 3]
doenetML: |
    <pretzel name="p"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <pretzel name="q" copy="$p"><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>
    <p name="n">$p.numProblems $q.numProblems|$p.creditAchieved $q.creditAchieved|$p.currentResponses</p>
expect: { showsOf: [{ name: n, shows: "2 3|0 0|, " }] }
steps:
    - { do: typeText, name: q, beside: P1, value: "1", expect: {} }
    - { do: typeText, name: q, beside: P2, value: "2", expect: {} }
    - { do: submit, name: q, expect: { showsOf: [{ name: n, shows: "2 3|0 0|, " }] } }
    - { do: typeText, name: q, beside: P3, value: "3", expect: {} }
    - { do: submit, name: q, expect: { showsOf: [{ name: n, shows: "2 3|0 1|, " }] } }
```

```yaml case
name: a problem made with copy written in a copy of a pretzel is ignored there too, with a warning at it
principle: COPIES-1.10
doenetML: |
    <setup><problem name="q3"><statement>P3</statement><answer>A3</answer></problem></setup>
    <pretzel name="p" mode="circuit"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <pretzel name="q" copy="$p"><problem copy="$q3"/></pretzel><p name="n">$q.numProblems</p>
expect:
    showsOf: [{ name: q, shows: "A2 [1] P1 A1 [] P2" }, { name: n, shows: "2" }]
    diagnostics: [{ level: warning, marks: '<problem copy="$q3"/>', code: doenet-w0176 }]
expectedFailures:
    js:
        ref: "#5497"
        reason: "the warning is at the whole pretzel copied"
        fails:
            - 'no warning at "<problem copy=\"$q3\"/>"'
            - 'unexpected warning doenet-w0176 at "<pretzel name=\"p\" mode=\"circuit\">'
    cells:
        ref: "#5498"
        reason: "an error at it"
        fails:
            - 'no warning at "<problem copy=\"$q3\"/>"'
            - 'unexpected error doenet-e0063 at "<problem copy=\"$q3\"/>"'
```

```yaml case
name: a copy of a pretzel with a mode is arranged in that mode, a circuit from a pretzel and a pretzel from a circuit
principle: COPIES-1.12
variants: [1, 2]
doenetML: |
    <pretzel name="p"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <pretzel name="c" copy="$p" mode="circuit"/><pretzel name="d" copy="$c" mode="pretzel"/>
    <p name="n">$p.mode $c.mode $d.mode|$c.creditAchieved $d.creditAchieved</p>
expect: { showsOf: [{ name: c, shows: "A2 [1] P1 A1 [] P2" }, { name: n, shows: "pretzel circuit pretzel|0 0" }] }
steps:
    - { do: typeText, name: c, beside: P2, value: "2", expect: {} }
    - { do: submit, name: c, expect: { showsOf: [{ name: n, shows: "pretzel circuit pretzel|1 0" }] } }
    # the box of the pretzel's first problem is empty, and takes any number
    - { do: typeText, name: d, beside: P1, value: "5", expect: {} }
    - { do: typeText, name: d, beside: P2, value: "6", expect: {} }
    - { do: submit, name: d, expect: { showsOf: [{ name: n, shows: "pretzel circuit pretzel|1 1" }] } }
expectedFailures:
    cells:
        ref: "#5501"
        reason: "the first box is as in the source: the circuit has no 1 in it"
        fails:
            - 'after the load (variant 1): c shows'
            - 'after step 2 (submit) (variant 1): n shows'
            - 'after step 5 (submit) (variant 1): n shows'
            - 'after the load (variant 2): c shows'
            - 'after step 2 (submit) (variant 2): n shows'
            - 'after step 5 (submit) (variant 2): n shows'
```

```yaml case
name: a copy of a pretzel draws its own random values, for the problems added too, and keeps them and what is typed in it through a reload
principle: [COPIES-1.1, SAVING-2.1]
variants: [1, 2]
doenetML: |
    <pretzel name="p"><problem><statement>P1 <selectFromSequence name="n" to="1000000"/></statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem></pretzel>
    <pretzel name="q" copy="$p"><problem><statement>P3 <selectFromSequence name="m" to="1000000"/></statement><answer>A3</answer></problem></pretzel>
    <p name="a">$p.n</p><p name="b">$q.n</p><p name="c">$q.m</p>
expect: { showsOf: [{ name: a, shows: "«a»" }, { name: b, shows: "«≠a»" }, { name: b, shows: "«b»" }, { name: c, shows: "«≠a»" }, { name: c, shows: "«≠b»" }, { name: c, shows: "«c»" }, { name: q, shows: "«q»" }] }
steps:
    - { do: typeText, name: q, beside: P2, value: "2", expect: { showsOf: [{ name: q, shows: "«≠q»" }, { name: q, shows: "«r»" }] } }
    - { do: reload, expect: { showsOf: [{ name: a, shows: "«a»" }, { name: b, shows: "«b»" }, { name: c, shows: "«c»" }, { name: q, shows: "«r»" }] } }
```

```yaml case
name: a copyWithState of a pretzel, one of that and one of an extend show its problems in the same order beside a copy with more problems, and keep their own responses through a reload, and their own credit
principle: [COPIES-1.3, COPIES-1.2]
variants: [1, 2, 3]
doenetML: |
    <pretzel name="p"><problem><statement>P1</statement><answer>A1</answer></problem><problem><statement>P2</statement><answer>A2</answer></problem><problem><statement>P3</statement><answer>A3</answer></problem></pretzel>
    <pretzel name="q" copy="$p"><problem><statement>P4</statement><answer>A4</answer></problem></pretzel><pretzel name="r" copy="$p" mode="circuit"/><pretzel name="e" extend="$p"/>
    <pretzel name="w" copyWithState="$p"/><pretzel name="v" copyWithState="$w"/><pretzel name="x" copyWithState="$e"/><pretzel name="y" extend="$w"/>
    <p name="c">$p.creditAchieved $w.creditAchieved $v.creditAchieved $x.creditAchieved $y.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "«p»" }, { name: w, shows: "«p»" }, { name: v, shows: "«p»" }, { name: x, shows: "«p»" }, { name: y, shows: "«p»" }] }
steps:
    - { do: typeText, name: w, beside: P1, value: "1", expect: {} }
    - { do: typeText, name: w, beside: P2, value: "2", expect: {} }
    - { do: typeText, name: w, beside: P3, value: "3", expect: { showsOf: [{ name: p, shows: "«p»" }, { name: w, shows: "«≠p»" }, { name: w, shows: "«w»" }, { name: v, shows: "«p»" }, { name: x, shows: "«p»" }, { name: y, shows: "«w»" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "«p»" }, { name: w, shows: "«w»" }, { name: v, shows: "«p»" }, { name: x, shows: "«p»" }] } }
    - { do: submit, name: w, expect: { showsOf: [{ name: c, shows: 0 1 0 0 1 }] } }
expectedFailures:
    cells:
        ref: "#5035"
        reason: "a copyWithState with nothing added is refused as adding options"
        fails:
            - 'unexpected error doenet-e0069 at "<pretzel name=\"w\" copyWithState=\"$p\"/>"'
            - 'unexpected error doenet-e0069 at "<pretzel name=\"v\" copyWithState=\"$w\"/>"'
            - 'unexpected error doenet-e0069 at "<pretzel name=\"x\" copyWithState=\"$e\"/>"'
            - 'after the load (variant 1): w shows'
            - 'after the load (variant 1): v shows'
            - 'after the load (variant 1): x shows'
            - 'after the load (variant 1): y shows'
            - 'after the load (variant 2): w shows'
            - 'after the load (variant 2): v shows'
            - 'after the load (variant 2): x shows'
            - 'after the load (variant 2): y shows'
            - 'after the load (variant 3): w shows'
            - 'after the load (variant 3): v shows'
            - 'after the load (variant 3): x shows'
            - 'after the load (variant 3): y shows'
            - 'after step 1 (typeText) (variant 1): Error'
            - 'after step 1 (typeText) (variant 2): Error'
            - 'after step 1 (typeText) (variant 3): Error'
```

## Open items

- **How it is laid out** (`maxNumColumns`): no `renders` field describes a pretzel yet.
- **The `submitted` event** a host receives from a pretzel: the format has no check of events.
