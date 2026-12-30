# `<subsetOfRealsInput>`

What a `<subsetOfRealsInput>` does: a number line on which a reader builds a set of real numbers. This is a tag
spec ([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with every input is the principles': it shows the value it is bound to (INTERACTION-1.1), a `<label>` in it
or one `for` it names it (INHERITANCE-1.9, label.for), and one written where it isn't shown is an error (REFERENCES-1.11).
What a set is, how one is written and compared, and what a `<subsetOfReals>` extending the input is, are in
[`subsetOfReals.md`](subsetOfReals.md) (subsetOfReals.from-input).

How the number line is drawn is the viewer's, and has no case. A click on it adds, moves or removes a point or an interval: a case
has no step for one, and changes the set through an input bound to it.

### subsetOfRealsInput.value: its value is the set it holds, empty unless `prefill` is written

**Statement.** A reference to a subsetOfRealsInput, or to its `subsetValue`, is the set it holds. With no `prefill` that is
the empty set. `prefill` is a set written as a `<subsetOfReals>`'s content is, with intervals or as an inequality
in `variable`, which is `x` unless written. With `format="latex"` it is read as LaTeX. It may be a reference to a set, which
the input follows until the reader enters one (INTERACTION-1.1). A `prefill` that is no set of real numbers, and a
`variable` that isn't a symbol, are errors at the attribute, read as not written, and an empty one is read as not written
with a warning (DIAGNOSTICS-2.8).

```yaml case
name: the empty set, or the prefill, as intervals, points or an inequality
doenetML: |
    <subsetOfRealsInput name="S"/><subsetOfRealsInput name="T" prefill="(-1,3]"/><subsetOfRealsInput name="U" prefill="{1,4}"/>
    <subsetOfRealsInput name="V" prefill="0 < x < 3"/><subsetOfRealsInput name="W" variable="t" prefill="t > 0"/>
    <p name="p">$S $S.subsetValue|$T $T.subsetValue|$U|$V|$W $W.variable</p>
expect: { showsOf: [{ name: p, shows: "\\varnothing \\varnothing|(-1,3] (-1,3]|\\{ 1 \\} \\cup \\{ 4 \\}|(0,3)|(0,\\infty) t" }] }
```

```yaml case
name: a prefill read as LaTeX
doenetML: <subsetOfRealsInput name="S" format="latex" prefill="x \ge 1"/><p name="p">$S</p>
expect: { showsOf: [{ name: p, shows: "[1,\\infty)" }] }
expectedFailures:
    cells:
        ref: "#5742"
        reason: "an inequality in LaTeX is read as the empty set"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a prefill from another set is followed until the reader enters one
principle: INTERACTION-1.1
doenetML: |
    <setup><subsetOfReals name="r">(0,1)</subsetOfReals></setup><mathInput name="b" bindValueTo="$r"/>
    <subsetOfRealsInput name="S" prefill="$r"/><mathInput name="a" bindValueTo="$S"/><p name="p">$S</p>
expect: { showsOf: [{ name: p, shows: "(0,1)" }] }
steps:
    - { do: typeMath, name: b, value: "(1,2)", expect: { showsOf: [{ name: p, shows: "(1,2)" }] } }
    - { do: typeMath, name: a, value: "(5,6)", expect: { showsOf: [{ name: p, shows: "(5,6)" }] } }
    - { do: typeMath, name: b, value: "(3,4)", expect: { showsOf: [{ name: p, shows: "(5,6)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(5,6)" }] } }
expectedFailures:
    cells:
        ref: "#3010"
        reason: "the attribute can't be written with a reference"
        fails:
            - 'p shows'
            - 'unexpected error doenet-e0090 at "prefill=\"$r\""'
```

```yaml case
name: a prefill that can't be read as a set is an error, and is read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <subsetOfRealsInput name="S" prefill="(1,2"/><subsetOfRealsInput name="T" prefill="(a,b)"/><subsetOfRealsInput name="U" prefill="t > 1"/>
    <p name="p">$S|$T|$U</p>
expect:
    showsOf: [{ name: p, shows: "\\varnothing|\\varnothing|\\varnothing" }]
    diagnostics:
        - { level: error, marks: 'prefill="(1,2"' }
        - { level: error, marks: 'prefill="(a,b)"' }
        - { level: error, marks: 'prefill="t > 1"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "no error at any, and a blank for one that is read as no set"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "prefill=\"(1,2\""'
            - 'after the load: no error at "prefill=\"(a,b)\""'
            - 'after the load: no error at "prefill=\"t > 1\""'
    cells:
        ref: "#5234"
        reason: "no error at any, and a blank for one that is read as no set"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "prefill=\"(1,2\""'
            - 'after the load: no error at "prefill=\"(a,b)\""'
            - 'after the load: no error at "prefill=\"t > 1\""'
```

```yaml case
name: a prefill written empty is read as not written, with a warning
principle: DIAGNOSTICS-2.8
doenetML: <subsetOfRealsInput name="S" prefill=""/><p name="p">$S</p>
expect:
    showsOf: [{ name: p, shows: "\\varnothing" }]
    diagnostics: [{ level: warning, marks: 'prefill=""' }]
expectedFailures:
    js:
        ref: "#5755"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "prefill=\"\""'
    cells:
        ref: "#5755"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "prefill=\"\""'
```

```yaml case
name: a variable that isn't a symbol, or is empty, is read as not written, with an error or a warning at it
principle: DIAGNOSTICS-2.8
doenetML: <subsetOfRealsInput name="S" variable="3" prefill="x > 1"/><subsetOfRealsInput name="T" variable="" prefill="x > 1"/><p name="p">$S $S.variable|$T $T.variable</p>
expect:
    showsOf: [{ name: p, shows: "(1,\\infty) x|(1,\\infty) x" }]
    diagnostics:
        - { level: error, marks: 'variable="3"' }
        - { level: warning, marks: 'variable=""' }
expectedFailures:
    js:
        ref: "#5478"
        reason: "a blank for each, with a warning at variable and at the reference"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "variable=\"3\""'
            - 'after the load: unexpected warning doenet-w0017 at "variable=\"3\""'
            - 'after the load: unexpected warning doenet-w0017 at "$S"'
            - 'after the load: unexpected warning doenet-w0017 at "$T"'
    cells:
        ref: "#5478"
        reason: "a blank for the number, with no diagnostic"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "variable=\"3\""'
```

### subsetOfRealsInput.bound: bound to a set, it holds that set

**Statement.** With `bindValueTo` a `<subsetOfReals>` or another `<subsetOfRealsInput>`, the input holds its set, and what
changes either changes both (INTERACTION-1.1). A reference to one written as its child, `<subsetOfRealsInput>$r</subsetOfRealsInput>`, binds it the
same way. `prefill` is then not used.

```yaml case
name: a set another input changes is the set it holds
principle: INTERACTION-1.1
doenetML: |
    <setup><subsetOfReals name="r">(0,1)</subsetOfReals></setup>
    <subsetOfRealsInput name="S" bindValueTo="$r"/><mathInput name="a" bindValueTo="$S"/><p name="p">$S $r</p>
expect: { showsOf: [{ name: p, shows: "(0,1) (0,1)" }] }
steps:
    - { do: typeMath, name: a, value: "[2,5]", expect: { showsOf: [{ name: p, shows: "[2,5] [2,5]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[2,5] [2,5]" }] } }
expectedFailures:
    cells:
        ref: "#5493"
        reason: "a change to a subsetOfReals written in place is refused"
        fails:
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (reload): p shows'
```

```yaml case
name: a prefill beside bindValueTo isn't used
principle: INTERACTION-1.1
doenetML: |
    <setup><subsetOfReals name="r">(0,1)</subsetOfReals></setup>
    <subsetOfRealsInput name="S" bindValueTo="$r" prefill="(4,5)"/><p name="p">$S $r</p>
expect: { showsOf: [{ name: p, shows: "(0,1) (0,1)" }] }
```

```yaml case
name: a reference written as its child binds it the same way
principle: INTERACTION-1.1
doenetML: |
    <subsetOfRealsInput name="r" prefill="(0,1)"/>
    <subsetOfRealsInput name="S">$r</subsetOfRealsInput><mathInput name="a" bindValueTo="$S"/><p name="p">$S $r</p>
expect: { showsOf: [{ name: p, shows: "(0,1) (0,1)" }] }
steps:
    - { do: typeMath, name: a, value: "[2,5]", expect: { showsOf: [{ name: p, shows: "[2,5] [2,5]" }] } }
expectedFailures:
    js:
        ref: "#5756"
        reason: "the child is ignored, with a warning"
        fails:
            - 'after the load: p shows'
            - 'unexpected warning doenet-w0107 at "<subsetOfRealsInput name=\"S\">$r</subsetOfRealsInput>"'
            - 'after step 1 (typeMath): p shows'
    cells:
        ref: "#5756"
        reason: "the child is ignored"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
```

### subsetOfRealsInput.properties: its attributes, and the points and intervals of its set, are properties

**Statement.** The line goes from `xMin` to `xMax`, -10 and 10 unless written, with `xLabel` at its end, none unless written.
Its size is `width`, `800px`, and `height`, `300px`, unless written. Each
is a property, and so are `variable`, `format`, `prefill`, and the `points`, `pointsClosed`, `intervals` and `isolatedPoints`
of the set it holds (subsetOfReals.properties). An end that is no number, or a `format` other than `text` and `latex`, is an
error at the attribute, read as not written, and an empty end is read as not written with a warning (DIAGNOSTICS-2.8).

```yaml case
name: the ends and the label of the line
doenetML: |
    <subsetOfRealsInput name="S"/><subsetOfRealsInput name="T" xMin="0" xMax="4" xLabel="t"/>
    <p name="p">$S.xMin $S.xMax|$T.xMin $T.xMax $T.xLabel</p>
expect: { showsOf: [{ name: p, shows: "-10 10|0 4 t" }] }
expectedFailures:
    cells:
        ref: "#5742"
        reason: "no property xLabel"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0106 at "$T.xLabel"'
```

```yaml case
name: its size, unless written, is 800 by 300 pixels
doenetML: <subsetOfRealsInput name="S"/><subsetOfRealsInput name="T" width="400px" height="200px"/><p name="p">$S.width $S.height|$T.width $T.height</p>
expect: { showsOf: [{ name: p, shows: "800px 300px|400px 200px" }] }
expectedFailures:
    js:
        ref: "#4006"
        reason: "a size property shows nothing"
        fails:
            - 'after the load: p shows'
    cells:
        ref: "#5742"
        reason: "no properties width and height"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0106 at "$S.width"'
            - 'after the load: unexpected error doenet-e0106 at "$S.height"'
            - 'after the load: unexpected error doenet-e0106 at "$T.width"'
            - 'after the load: unexpected error doenet-e0106 at "$T.height"'
```

```yaml case
name: a label written in it is its label, and one for it is drawn where it is
principle: [INHERITANCE-1.9, label.for]
doenetML: |
    <subsetOfRealsInput name="S"><label>Pick</label></subsetOfRealsInput><p name="q"><label for="$T">Choose</label></p><subsetOfRealsInput name="T"/>
    <subsetOfRealsInput name="mine" labelIsName/><p name="p">$S.label $mine.label</p>
expect: { showsOf: [{ name: p, shows: Pick mine }, { name: q, shows: Choose }] }
expectedFailures:
    js:
        ref: "#5743"
        reason: "a warning at the label"
        fails:
            - 'after the load: unexpected warning doenet-w0026 at "<label for=\"$T\">Choose</label>"'
    cells:
        ref: "#5743"
        reason: "a warning at the label"
        fails:
            - 'after the load: unexpected warning doenet-w0026 at "<label for=\"$T\">Choose</label>"'
```

```yaml case
name: an end that is no number, or a format that is none of the formats, is an error, and is read as not written
principle: DIAGNOSTICS-2.8
doenetML: <subsetOfRealsInput name="S" xMin="cat" prefill="(0,1)"/><subsetOfRealsInput name="T" format="moose" prefill="(0,1)"/><p name="p">$S.xMin $T</p>
expect:
    showsOf: [{ name: p, shows: "-10 (0,1)" }]
    diagnostics:
        - { level: error, marks: 'xMin="cat"' }
        - { level: error, marks: 'format="moose"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "the end is NaN, and the format is an info"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "xMin=\"cat\""'
            - 'after the load: no error at "format=\"moose\""'
            - 'after the load: unexpected info doenet-i0048 at "<subsetOfRealsInput name=\"T\" format=\"moose\" prefill=\"(0,1)\"/>"'
    cells:
        ref: "#5234"
        reason: "the end is NaN, with no error at either"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "xMin=\"cat\""'
            - 'after the load: no error at "format=\"moose\""'
```

```yaml case
name: an end written empty is read as not written, with a warning
principle: DIAGNOSTICS-2.8
doenetML: <subsetOfRealsInput name="S" xMin="" xMax="3"/><p name="p">$S.xMin $S.xMax</p>
expect:
    showsOf: [{ name: p, shows: "-10 3" }]
    diagnostics: [{ level: warning, marks: 'xMin=""' }]
expectedFailures:
    js:
        ref: "#5755"
        reason: "the end is NaN, with no warning"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "xMin=\"\""'
```

```yaml case
name: the points and intervals of the set it holds, and its attributes as written
doenetML: |
    <subsetOfRealsInput name="S" variable="t" prefill="(0,1) union {4}"/>
    <p name="p">$S.points|$S.intervals|$S.isolatedPoints|$S.variable|$S.format|$S.prefill</p><p name="q">$S.pointsClosed</p>
expect: { showsOf: [{ name: p, shows: "0, 1, 4|(0,1)|4|t|text|(0,1) union {4}" }, { name: q, shows: "false, false, true" }] }
expectedFailures:
    cells:
        ref: "#5470"
        reason: "the booleans of pointsClosed show as maths"
        fails:
            - 'after the load: q shows'
```

### subsetOfRealsInput.answer: an award compares the set it holds

**Statement.** An `<award>` whose `<when>` compares a subsetOfRealsInput with a `<subsetOfReals>` is earned when they are the same set,
however each is written (subsetOfReals.display-mode). What the input holds is the response where
`referencesAreResponses` or a `<considerAsResponses>` names it (answer.designated-responses, answer.consider-as-responses).

```yaml case
name: the set is graded by what it holds, however it is written
doenetML: |
    <subsetOfRealsInput name="S"/><mathInput name="a" bindValueTo="$S"/>
    <answer name="ans"><award referencesAreResponses="$S"><when>$S = <subsetOfReals>[-2,2]</subsetOfReals></when></award></answer>
    <p name="p">$ans.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: typeMath, name: a, value: "(-2,2)", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: typeMath, name: a, value: "[-2,1] \\cup [0,2]", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "1" }] } }
```

```yaml case
name: the set submitted is the response
doenetML: |
    <subsetOfRealsInput name="S" prefill="(-2,2)"/>
    <answer name="ans"><award referencesAreResponses="$S"><when>$S = <subsetOfReals>[-2,2]</subsetOfReals></when></award></answer>
    <p name="p">$ans.submittedResponse</p>
expect: { showsOf: [{ name: p, shows: "＿" }] }
steps:
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "(-2,2)" }] } }
expectedFailures:
    js:
        ref: "#3683"
        reason: "the document does not load"
        fails:
            - 'does not load: Error: subset.toMathExpression is not a function'
```

```yaml case
name: the set submitted is a response held by considerAsResponses, through a reload
principle: [ANSWERS-1.2, answer.consider-as-responses]
doenetML: |
    <subsetOfRealsInput name="S" prefill="[0,1) union {3}"/>
    <answer name="ans"><considerAsResponses>$S</considerAsResponses><award><when>true</when></award></answer>
    <p name="p">$ans.submittedResponse</p>
expect: { showsOf: [{ name: p, shows: "＿" }] }
steps:
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "[0,1) \\cup \\{ 3 \\}" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[0,1) \\cup \\{ 3 \\}" }] } }
expectedFailures:
    js:
        ref: "#3683"
        reason: "the document does not load"
        fails:
            - 'does not load: Error: subset.toMathExpression is not a function'
```

### subsetOfRealsInput.references: an extend is the input again, a copy a new one

**Statement.** An extend of a subsetOfRealsInput holds the same set, and what changes one changes the other (REFERENCES-1.4). A
`variable` on it is its own (REFERENCES-1.5), and leaves the set as it is (REFERENCES-1.9). A copy is a
new input, written as the source is but for what it writes (COPIES-1.1, COPIES-1.9): it starts from the source's `prefill`, or its
own, and then has its own set, and a copy of one with `bindValueTo` is bound to the same set. A `prefill` or `bindValueTo` on an
extend is ignored, with a warning (REFERENCES-1.9).

```yaml case
name: an extend changes with it, and a copy doesn't
principle: [REFERENCES-1.4, COPIES-1.1]
doenetML: |
    <subsetOfRealsInput name="S" prefill="(0,1)"/><subsetOfRealsInput name="E" extend="$S"/><subsetOfRealsInput name="C" copy="$S"/>
    <mathInput name="a" bindValueTo="$E"/><p name="p">$S $E $C</p>
expect: { showsOf: [{ name: p, shows: "(0,1) (0,1) (0,1)" }] }
steps:
    - { do: typeMath, name: a, value: "[2,5]", expect: { showsOf: [{ name: p, shows: "[2,5] [2,5] (0,1)" }] } }
```

```yaml case
name: a copy of a bound one is bound to the same set, and its own prefill isn't used
principle: [COPIES-1.1, INTERACTION-1.1]
doenetML: |
    <subsetOfRealsInput name="r" prefill="(0,1)"/><subsetOfRealsInput name="S" bindValueTo="$r"/>
    <subsetOfRealsInput name="C" copy="$S"/><subsetOfRealsInput name="D" copy="$S" prefill="(7,8)"/>
    <mathInput name="a" bindValueTo="$C"/><p name="p">$r $S $C $D</p>
expect: { showsOf: [{ name: p, shows: "(0,1) (0,1) (0,1) (0,1)" }] }
steps:
    - { do: typeMath, name: a, value: "[2,5]", expect: { showsOf: [{ name: p, shows: "[2,5] [2,5] [2,5] [2,5]" }] } }
```

```yaml case
name: a starting value on an extend is ignored, with a warning, and one on a copy is the copy's own
principle: [REFERENCES-1.9, COPIES-1.9]
doenetML: |
    <setup><subsetOfReals name="r">(7,8)</subsetOfReals></setup><subsetOfRealsInput name="S" prefill="(0,1)"/>
    <subsetOfRealsInput name="E" extend="$S" prefill="(2,3)"/><subsetOfRealsInput name="F" extend="$S" bindValueTo="$r"/><subsetOfRealsInput name="C" copy="$S" prefill="(4,5)"/>
    <p name="p">$S $E $F $C</p>
expect:
    showsOf: [{ name: p, shows: "(0,1) (0,1) (0,1) (4,5)" }]
    diagnostics:
        - { level: warning, marks: 'prefill="(2,3)"' }
        - { level: warning, marks: 'bindValueTo="$r"' }
expectedFailures:
    js:
        ref: "#4827"
        reason: "a starting value on an extend is taken, with no warning"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "prefill=\"(2,3)\""'
            - 'after the load: no warning at "bindValueTo=\"$r\""'
    cells:
        ref: "#4827"
        reason: "a starting value on an extend is taken, with no warning"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "prefill=\"(2,3)\""'
            - 'after the load: no warning at "bindValueTo=\"$r\""'
```

```yaml case
name: an extend with a variable of its own holds the same set
principle: [REFERENCES-1.5, REFERENCES-1.9]
doenetML: |
    <subsetOfRealsInput name="A" prefill="x > 1"/><subsetOfRealsInput name="E" extend="$A" variable="t"/><p name="p">$A|$E|$E.variable</p>
expect: { showsOf: [{ name: p, shows: "(1,\\infty)|(1,\\infty)|t" }] }
expectedFailures:
    js:
        ref: "#5760"
        reason: "the source's prefill is read again in the extend's variable, a blank"
        fails:
            - 'after the load: p shows'
    cells:
        ref: "#5760"
        reason: "the source's prefill is read again in the extend's variable, a blank"
        fails:
            - 'after the load: p shows'
```

### subsetOfRealsInput.placement: one in a `<p>` is drawn, with a warning, and one where a value is read is an error

**Statement.** A subsetOfRealsInput is a block of its own: in a `<p>` it is drawn where it is, with a warning at it
(DIAGNOSTICS-2.1), as an orbital diagram there is (orbitalDiagram.in-paragraph). One written in a tag that reads its
children, such as a `<math>`, is an error at it (REFERENCES-1.11).

```yaml case
name: one written in a paragraph
principle: DIAGNOSTICS-2.1
doenetML: <p name="p">a <subsetOfRealsInput name="S" prefill="(0,1)"/> b</p>
expect:
    showsOf: [{ name: p, shows: "a [] b" }]
    diagnostics: [{ level: warning, marks: '<subsetOfRealsInput name="S" prefill="(0,1)"/>' }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "<subsetOfRealsInput name=\"S\" prefill=\"(0,1)\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p\">'
    cells:
        ref: "#5587"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<subsetOfRealsInput name=\"S\" prefill=\"(0,1)\"/>"'
```

```yaml case
name: one written in a math is an error
principle: REFERENCES-1.11
doenetML: <p name="p">[<math><subsetOfRealsInput/></math>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics: [{ level: error, marks: <subsetOfRealsInput/> }]
expectedFailures:
    cells:
        ref: "#5340"
        reason: "no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<subsetOfRealsInput/>"'
```

## Open items

- **What the line looks like**: no case reads it. The viewer draws every line from -10 to 10 and at one size, whatever
  `xMin`, `xMax`, `xLabel`, `width` and `height` say, and those attributes are left out of the reference page until it does (#391).
- **An `xMin` that is more than `xMax`**: what it means isn't stated. Both cores keep the two as written, with no diagnostic.
- **One written in an `<answer>`**: ANSWERS-1.2 makes the inputs written in an answer its responses. The JavaScript core doesn't
  take this one: it warns that an `<award>` can't hold it, and the answer has no response. The cells core refuses the answer. Neither
  has `forAnswer` on it. Whether it is to be a response isn't decided.
- **What a reader does on the line**: which click adds, moves or removes a point or an interval, how it is rounded, and the buttons
  that clear the line or fill it aren't stated yet, and no step does them.
