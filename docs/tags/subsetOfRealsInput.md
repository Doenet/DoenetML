# `<subsetOfRealsInput>`

What a `<subsetOfRealsInput>` does: a number line on which a reader builds a set of real numbers. This is a tag
spec ([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with every input is the principles': it shows the value it is bound to (INTERACTION-1.1), a `<label>` in it
or one `for` it names it (INHERITANCE-1.9), and one written where it isn't shown is an error (REFERENCES-1.3).
What a set is, how one is written and compared, and what a `<subsetOfReals>` extending the input is, are in
[`subsetOfReals.md`](subsetOfReals.md) (subsetOfReals.from-input).

How the number line is drawn, and what a click on it does, are the viewer's and have no case: a case changes the set
through an input bound to it.

### subsetOfRealsInput.value: its value is the set it holds, empty unless `prefill` is written

**Statement.** A reference to a subsetOfRealsInput, or to its `subsetValue`, is the set it holds. With no `prefill` that is
the empty set. `prefill` is a set written as a `<subsetOfReals>`'s content is, with intervals or as an inequality
in `variable`, which is `x` unless written. With `format="latex"` it is read as LaTeX.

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
        reason: "format is ignored"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a prefill from another set is that set at the start
doenetML: <setup><subsetOfReals name="r">(0,1)</subsetOfReals></setup><subsetOfRealsInput name="S" prefill="$r"/><p name="p">$S</p>
expect: { showsOf: [{ name: p, shows: "(0,1)" }] }
expectedFailures:
    cells:
        ref: "#5710"
        reason: "the attribute can't be written with a reference"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0090 at "prefill=\"$r\""'
```

### subsetOfRealsInput.bound: bound to a set, it holds that set

**Statement.** With `bindValueTo` a `<subsetOfReals>`, the input holds it, and what changes either changes both
(INTERACTION-1.1). `prefill` is then not used.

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

### subsetOfRealsInput.properties: the ends of the line, its label and its attributes are properties

**Statement.** The line goes from `xMin` to `xMax`, -10 and 10 unless written, with `xLabel` at its end, none unless written.
Its size is `width`, `800px`, and `height`, `300px`, unless written. Each
is a property.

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
    <p name="p">$S.label</p>
expect: { showsOf: [{ name: p, shows: Pick }, { name: q, shows: Choose }] }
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

### subsetOfRealsInput.answer: an award compares the set it holds

**Statement.** An `<award>` whose `<when>` compares a subsetOfRealsInput with a `<subsetOfReals>` is earned when they are the same set,
however each is written (subsetOfReals' comparison). `referencesAreResponses` makes what the input holds the response.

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

### subsetOfRealsInput.references: an extend is the input again, a copy a new one

**Statement.** An extend of a subsetOfRealsInput holds the same set, and what changes one changes the other. A copy starts from
the source's set and then has its own (REFERENCES-1.9, COPIES-1.1).

```yaml case
name: an extend changes with it, and a copy doesn't
principle: [REFERENCES-1.9, COPIES-1.1]
doenetML: |
    <subsetOfRealsInput name="S" prefill="(0,1)"/><subsetOfRealsInput name="E" extend="$S"/><subsetOfRealsInput name="C" copy="$S"/>
    <mathInput name="a" bindValueTo="$E"/><p name="p">$S $E $C</p>
expect: { showsOf: [{ name: p, shows: "(0,1) (0,1) (0,1)" }] }
steps:
    - { do: typeMath, name: a, value: "[2,5]", expect: { showsOf: [{ name: p, shows: "[2,5] [2,5] (0,1)" }] } }
```
