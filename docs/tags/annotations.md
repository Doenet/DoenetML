# `<annotations>` and `<annotation>`

What an `<annotations>` does: written in a graph that PreFigure draws (`renderer="prefigure"`), its
`<annotation>`s say what a screen reader reads as a reader steps through the picture. This is a tag
spec ([README](README.md)): each statement has an id from what it says, `annotations.steps`, and under
it the cases that check it, run on the JavaScript core and the cells core. The picture itself is
`graph.prefigure`'s ([graph](graph.md)), and the graph's name its `<shortDescription>`'s
([shortDescription](shortDescription.md)).

A result is read with `renders`, on the graph: `draws`, the objects drawn, and `spoken`, the first
annotation with its `parts`, each with what it is `about`: `graph`, or the number of an object in
`draws`, or `null` ([README](README.md#checks-of-one-component)).

## What is read

### annotations.steps: a reader steps from the first annotation into the ones written in it, in order

**Statement.** A screen reader starts at the first `<annotation>` of the graph's `<annotations>` and
reads its `text`. The annotations written in it are its parts: a reader steps into them, and from
one to the next in the order written, and each may have parts of its own. With `circular`, going past
the last part leads back to the first. An annotation written after the first, not in it, can't be
reached: a warning at it (DIAGNOSTICS-2.1). Of two `<annotations>` in one graph the last is read, with
an info at the one before (DIAGNOSTICS-2.1).

An annotation's `speech` is what is said where a reader asks for more, and with `sonify` a reader can
hear the object as a sound.

```yaml case
name: an annotation, its parts in the order written, and theirs
doenetML: |
    <graph name="g" renderer="prefigure">
        <point name="P">(1,2)</point><point name="Q">(3,4)</point>
        <annotations>
            <annotation ref="$g" text="all">
                <annotation ref="$Q" text="first"/>
                <annotation text="group" circular><annotation ref="$P" text="second"/></annotation>
            </annotation>
        </annotations>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws: [{ at: [1, 2] }, { at: [3, 4] }]
            spoken:
                about: graph
                text: all
                circular: false
                parts:
                    - { about: 2, text: first, parts: [] }
                    - { about: null, text: group, circular: true, parts: [{ about: 1, text: second }] }
```

```yaml case
name: the speech of an annotation, and one that can be heard as a sound
doenetML: |
    <graph name="g" renderer="prefigure">
        <function name="f">x^2</function>
        <annotations>
            <annotation text="all"><annotation ref="$f" text="short" speech="longer" sonify/></annotation>
        </annotations>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws: [{ kind: curve }]
            spoken:
                speech: null
                sonify: false
                parts: [{ about: 1, text: short, speech: longer, sonify: true }]
```

```yaml case
name: an annotation after the first can't be reached, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph name="g" renderer="prefigure">
        <annotations><annotation text="first"/><annotation text="second"/></annotations>
    </graph>
expect:
    renders:
        g: { kind: prefigure, spoken: { about: null, text: first, parts: [] } }
    diagnostics:
        - { level: warning, marks: '<annotation text="second"/>' }
expectedFailures:
    js:
        ref: "#5643"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<annotation text=\"second\"/>"'
    cells:
        ref: "#5643"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<annotation text=\"second\"/>"'
```

```yaml case
name: of two annotations in a graph the last is read, with an info at the first
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph name="g" renderer="prefigure">
        <annotations><annotation text="first"/></annotations>
        <annotations><annotation text="second"/></annotations>
    </graph>
expect:
    renders:
        g: { kind: prefigure, spoken: { text: second } }
    diagnostics:
        - { level: info, marks: '<annotations><annotation text="first"/></annotations>' }
```

### annotations.text: an annotation reads its text, and follows the references in it

**Statement.** What is read at an annotation is its `text`, with the references in it, which it follows.
An annotation with no `text` has nothing to say: an error at it (DIAGNOSTICS-2.1). Where a reader could
leave the text empty, there is an info at `text`, at load (DIAGNOSTICS-2.9).

```yaml case
name: a text with references follows them
doenetML: |
    <number name="n">1</number><updateValue name="uv" target="$n" newValue="5"/>
    <graph name="g" renderer="prefigure">
        <point name="P">($n,2)</point>
        <annotations><annotation ref="$P" text="P is at x = $P.x"/></annotations>
    </graph>
expect:
    renders:
        g: { kind: prefigure, spoken: { about: 1, text: P is at x = 1 } }
steps:
    - do: click
      name: uv
      expect:
          renders:
              g: { kind: prefigure, spoken: { text: P is at x = 5 } }
```

```yaml case
name: a text may give what each kind of object has, as the texts the editor offers do
doenetML: |
    <graph renderer="prefigure">
        <point name="p">(2,5)</point><endpoint name="ep">(1,4)</endpoint><equilibriumPoint name="eq">(3,7)</equilibriumPoint>
        <lineSegment name="seg" endpoints="(1,2) (3,4)"/><ray name="r" endpoint="(1,2)" through="(5,8)"/>
        <vector name="v" tail="(1,2)" head="(4,6)"/><circle name="c" center="(0,0)" radius="3"/>
        <polyline name="pl" vertices="(0,0) (2,0) (1,1)"/><polygon name="pg" vertices="(0,0) (2,0) (1,1) (0,3)"/>
        <rectangle name="rect" center="(4,0.5)" width="2" height="1"/>
        <annotations>
            <annotation text="A graph.">
                <annotation name="a1" ref="$p" text="A point with x-coordinate $p.x and y-coordinate $p.y."/>
                <annotation name="a2" ref="$ep" text="An endpoint with x-coordinate $ep.x and y-coordinate $ep.y."/>
                <annotation name="a3" ref="$eq" text="An equilibrium point with x-coordinate $eq.x and y-coordinate $eq.y."/>
                <annotation name="a4" ref="$seg" text="A line segment from ($seg.endpoints[1].x, $seg.endpoints[1].y) to ($seg.endpoints[2].x, $seg.endpoints[2].y)."/>
                <annotation name="a5" ref="$r" text="A ray from ($r.endpoint.x, $r.endpoint.y) through ($r.through.x, $r.through.y)."/>
                <annotation name="a6" ref="$v" text="A vector from ($v.tail.x, $v.tail.y) to ($v.head.x, $v.head.y)."/>
                <annotation name="a7" ref="$c" text="A circle with radius $c.radius centered at ($c.center.x, $c.center.y)."/>
                <annotation name="a8" ref="$pl" text="A polyline with $pl.numVertices vertices."/>
                <annotation name="a9" ref="$pg" text="A polygon with $pg.numVertices vertices."/>
                <annotation name="a10" ref="$rect" text="A rectangle of width $rect.width and height $rect.height."/>
            </annotation>
        </annotations>
    </graph>
expect:
    references:
        - { ref: $a1.text, value: A point with x-coordinate 2 and y-coordinate 5. }
        - { ref: $a2.text, value: An endpoint with x-coordinate 1 and y-coordinate 4. }
        - { ref: $a3.text, value: An equilibrium point with x-coordinate 3 and y-coordinate 7. }
        - { ref: $a4.text, value: "A line segment from (1, 2) to (3, 4)." }
        - { ref: $a5.text, value: "A ray from (1, 2) through (5, 8)." }
        - { ref: $a6.text, value: "A vector from (1, 2) to (4, 6)." }
        - { ref: $a7.text, value: "A circle with radius 3 centered at (0, 0)." }
        - { ref: $a8.text, value: A polyline with 3 vertices. }
        - { ref: $a9.text, value: A polygon with 4 vertices. }
        - { ref: $a10.text, value: A rectangle of width 2 and height 1. }
```

```yaml case
name: an annotation with no text is an error at it
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph name="g" renderer="prefigure">
        <point name="P">(1,2)</point>
        <annotations><annotation text="all"><annotation ref="$P"/><annotation/></annotation></annotations>
    </graph>
expect:
    diagnostics:
        - { level: error, marks: '<annotation ref="$P"/>' }
        - { level: error, marks: '<annotation/>' }
expectedFailures:
    js:
        ref: "#5643"
        reason: "warnings, at the ref and at the graph"
        fails:
            - 'after the load: no error at "<annotation ref=\"$P\"/>"'
            - 'after the load: no error at "<annotation/>"'
            - 'after the load: unexpected warning doenet-w0099 at "$P"'
            - 'after the load: unexpected warning doenet-w0099 at "<graph name=\"g\" renderer=\"prefigure\">\n    <point name=\"P\">(1,2)</point>\n    <annotations><annotation text=\"all\"><annotation ref=\"$P\"/><annotation/></annotation></annotations>\n</graph>"'
    cells:
        ref: "#5643"
        reason: "warnings"
        fails:
            - 'after the load: no error at "<annotation ref=\"$P\"/>"'
            - 'after the load: no error at "<annotation/>"'
            - 'after the load: unexpected warning doenet-w0099 at "<annotation ref=\"$P\"/>"'
            - 'after the load: unexpected warning doenet-w0099 at "<annotation/>"'
```

```yaml case
name: a text that a reader could leave empty is an info at load
principle: DIAGNOSTICS-2.9
doenetML: |
    <textInput name="t"/>
    <graph name="g" renderer="prefigure"><annotations><annotation text="$t"/></annotations></graph>
expect:
    renders:
        g: { kind: prefigure, spoken: { text: "" } }
    diagnostics:
        - { level: info, marks: 'text="$t"' }
steps:
    - do: typeText
      name: t
      value: a curve
      expect:
          renders:
              g: { kind: prefigure, spoken: { text: a curve } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load; a warning at the annotation's ref, or at the graph, while the text is empty"
        fails:
            - 'after the load: no info at "text=\"$t\""'
            - 'after the load: unexpected warning doenet-w0099 at "<graph name=\"g\" renderer=\"prefigure\"><annotations><annotation text=\"$t\"/></annotations></graph>"'
            - 'after step 1 (typeText): no info at "text=\"$t\""'
    cells:
        ref: "#5643"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "text=\"$t\""'
            - 'after step 1 (typeText): no info at "text=\"$t\""'
```

### annotations.ref: an annotation is about the graph, or one object the graph draws, that its `ref` names

**Statement.** An annotation's `ref` names what it is about, which is highlighted as it is read: the
graph, or one object that PreFigure draws in it, of any kind (a text, a function's curve, an entry of a
repeat). An annotation with no `ref` is about nothing in particular, such as a group. A `ref` that names
anything else (what is outside the graph or isn't drawn by PreFigure, such as an input), or more than
one thing, or that is no reference, is an error at `ref`, and the annotation is read as one with no
`ref` (DIAGNOSTICS-2.8, and as decided on #3250). A reference that names nothing is an error at it, once (DIAGNOSTICS-2.7).

While the object is hidden, the annotation isn't read. Where a value hides it (`hide="$b"`), that has no
diagnostic, as it is hidden with its object on purpose (decided on #3250). When the DoenetML hides it for
good, there is a warning at the annotation (DIAGNOSTICS-2.1).

```yaml case
name: a ref names the graph, a point, a text or a function's curve, one drawn in pieces too
doenetML: |
    <graph name="g" renderer="prefigure">
        <point name="P">(1,2)</point><text name="t">hi</text>
        <annotations>
            <annotation ref="$g" text="all"><annotation ref="$P" text="a"/><annotation ref="$t" text="b"/></annotation>
        </annotations>
    </graph>
    <graph name="h" renderer="prefigure">
        <function name="f" through="(1,2) (-5,7) (4,3) (6,1)"/>
        <annotations><annotation ref="$f" text="c"/></annotations>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws: [{ kind: point }, { kind: text }]
            spoken: { about: graph, parts: [{ about: 1 }, { about: 2 }] }
        h: { kind: prefigure, draws: [{ kind: curve }], spoken: { about: 1, text: c } }
```

```yaml case
name: a ref names a vector, an angle or a region
doenetML: |
    <graph name="g" renderer="prefigure">
        <vector name="v"/><angle name="a" through="(1,0) (0,0) (0,1)"/>
        <regionBetweenCurves name="r" boundaryValues="0 1"><function>x</function><function>x^2</function></regionBetweenCurves>
        <annotations>
            <annotation text="all"><annotation ref="$v" text="a"/><annotation ref="$a" text="b"/><annotation ref="$r" text="c"/></annotation>
        </annotations>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws: [{ kind: vector }, { kind: angle }, { kind: regionBetweenCurves }]
            spoken: { parts: [{ about: 1 }, { about: 2 }, { about: 3 }] }
expectedFailures:
    js:
        ref: "#5667"
        reason: "the annotation of the angle names nothing in the drawing"
        fails:
            - 'after the load: renders g: its drawing can''t be read: an annotation of angle_1, which isn''t drawn'
    cells:
        ref: "#5667"
        reason: "the annotation of the angle names nothing in the drawing"
        fails:
            - 'after the load: renders g: its drawing can''t be read: an annotation of angle_1, which isn''t drawn'
```

```yaml case
name: a ref names an object that a repeat makes
doenetML: |
    <graph name="g" renderer="prefigure">
        <repeat name="r" for="1 2" valueName="v"><point name="Q">($v,1)</point></repeat>
        <annotations><annotation ref="$r[2].Q" text="second"/></annotations>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ at: [1, 1] }, { at: [2, 1] }], spoken: { about: 2, text: second } }
```

```yaml case
name: a ref to what is outside the graph, or isn't drawn by PreFigure, is an error at ref, and the annotation is read without it
principle: DIAGNOSTICS-2.8
doenetML: |
    <point name="O">(4,5)</point><function name="h">x</function>
    <graph name="g" renderer="prefigure">
        <point name="P">(1,2)</point><textInput name="ti"/>
        <annotations>
            <annotation text="all">
                <annotation ref="$O" text="a"/><annotation ref="$h" text="b"/>
                <annotation ref="$ti" text="c"/><annotation ref="$P" text="d"/>
            </annotation>
        </annotations>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            spoken:
                parts: [{ about: null, text: a }, { about: null, text: b }, { about: null, text: c }, { about: 1, text: d }]
    diagnostics:
        - { level: error, marks: 'ref="$O"' }
        - { level: error, marks: 'ref="$h"' }
        - { level: error, marks: 'ref="$ti"' }
expectedFailures:
    js:
        ref: "#5643"
        reason: "warnings at the references, and the annotations aren't read"
        fails:
            - 'after the load: renders g: spoken.parts: 1 said (["d"]), expected 4'
            - 'after the load: no error at "ref=\"$O\""'
            - 'after the load: no error at "ref=\"$h\""'
            - 'after the load: no error at "ref=\"$ti\""'
            - 'after the load: unexpected warning doenet-w0097 at "$O"'
            - 'after the load: unexpected warning doenet-w0097 at "$h"'
            - 'after the load: unexpected warning doenet-w0098 at "$ti"'
    cells:
        ref: "#5643"
        reason: "warnings at the annotations, none for an input, and the annotations aren't read"
        fails:
            - 'after the load: renders g: spoken.parts: 1 said (["d"]), expected 4'
            - 'after the load: no error at "ref=\"$O\""'
            - 'after the load: no error at "ref=\"$h\""'
            - 'after the load: no error at "ref=\"$ti\""'
            - 'after the load: unexpected warning doenet-w0097 at "<annotation ref=\"$O\" text=\"a\"/>"'
            - 'after the load: unexpected warning doenet-w0097 at "<annotation ref=\"$h\" text=\"b\"/>"'
```

```yaml case
name: a ref that is no reference, or names two things, is an error at ref, and the annotation is read without it
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph name="g" renderer="prefigure">
        <point name="P">(1,2)</point><point name="Q">(3,4)</point>
        <annotations>
            <annotation text="all"><annotation ref="hello" text="a"/><annotation ref="$P $Q" text="b"/></annotation>
        </annotations>
    </graph>
expect:
    renders:
        g: { kind: prefigure, spoken: { parts: [{ about: null, text: a }, { about: null, text: b }] } }
    diagnostics:
        - { level: error, marks: 'ref="hello"' }
        - { level: error, marks: 'ref="$P $Q"' }
expectedFailures:
    js:
        ref: "#5643"
        reason: "warnings, and with two references it is about the first"
        fails:
            - 'after the load: renders g: spoken.parts[2].about is 1, expected null'
            - 'after the load: no error at "ref=\"hello\""'
            - 'after the load: no error at "ref=\"$P $Q\""'
            - 'after the load: unexpected warning doenet-w0077 at "ref=\"hello\""'
            - 'after the load: unexpected warning doenet-w0096 at "$P"'
    cells:
        ref: "#5643"
        reason: "warnings, and with two references it is about the first"
        fails:
            - 'after the load: renders g: spoken.parts[2].about is 1, expected null'
            - 'after the load: no error at "ref=\"hello\""'
            - 'after the load: no error at "ref=\"$P $Q\""'
            - 'after the load: unexpected warning doenet-w0077 at "ref=\"hello\""'
            - 'after the load: unexpected warning doenet-w0096 at "<annotation ref=\"$P $Q\" text=\"b\"/>"'
```

```yaml case
name: a ref that names nothing is one error, at the reference
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.7]
doenetML: |
    <graph name="g" renderer="prefigure">
        <annotations><annotation text="all"><annotation ref="$missing" text="a"/></annotation></annotations>
    </graph>
expect:
    diagnostics:
        - { level: error, marks: "$missing" }
expectedFailures:
    js:
        ref: "#5643"
        reason: "a warning beside the error"
        fails:
            - 'after the load: unexpected warning doenet-w0095 at "$missing"'
```

```yaml case
name: an annotation of what the DoenetML hides isn't read, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph name="g" renderer="prefigure">
        <point name="P" hide>(1,2)</point>
        <annotations><annotation text="all"><annotation ref="$P" text="hidden"/></annotation></annotations>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [], spoken: { parts: [] } }
    diagnostics:
        - { level: warning, marks: '<annotation ref="$P" text="hidden"/>' }
expectedFailures:
    js:
        ref: "#5643"
        reason: "the warning is at the reference"
        fails:
            - 'after the load: no warning at "<annotation ref=\"$P\" text=\"hidden\"/>"'
            - 'after the load: unexpected warning doenet-w0098 at "$P"'
```

```yaml case
name: an annotation of what a value hides is read only while it is shown, with no diagnostic
doenetML: |
    <booleanInput name="b"/>
    <graph name="g" renderer="prefigure">
        <point name="P" hide="$b">(1,2)</point>
        <annotations><annotation text="all"><annotation ref="$P" text="a point"/></annotation></annotations>
    </graph>
expect:
    renders:
        g: { kind: prefigure, spoken: { text: all, parts: [{ about: 1, text: a point }] } }
steps:
    - { do: setBoolean, name: b, value: true, expect: { renders: { g: { kind: prefigure, spoken: { text: all, parts: [] } } } } }
    - { do: setBoolean, name: b, value: false, expect: { renders: { g: { kind: prefigure, spoken: { text: all, parts: [{ about: 1 }] } } } } }
expectedFailures:
    js:
        ref: "#5643"
        reason: "a warning once the object is hidden"
        fails:
            - 'after step 1 (setBoolean): unexpected warning doenet-w0098 at "$P"'
```

### annotations.renderer: only a graph that PreFigure draws reads its annotations

**Statement.** In a graph that PreFigure doesn't draw, an `<annotations>` does nothing: a warning at it
(DIAGNOSTICS-2.1).

```yaml case
name: annotations in a graph PreFigure doesn't draw are a warning at them
principle: DIAGNOSTICS-2.1
doenetML: <graph name="g"><annotations><annotation text="a"/></annotations></graph>
expect:
    renders:
        g: { kind: graph, renderer: doenet }
    diagnostics:
        - { level: warning, marks: '<annotations><annotation text="a"/></annotations>' }
expectedFailures:
    js:
        ref: "#5643"
        reason: "an info at the graph"
        fails:
            - 'after the load: no warning at "<annotations><annotation text=\"a\"/></annotations>"'
            - 'after the load: unexpected info doenet-i0019 at "<graph name=\"g\"><annotations><annotation text=\"a\"/></annotations></graph>"'
    cells:
        ref: "#5643"
        reason: "nothing"
        fails:
            - 'after the load: no warning at "<annotations><annotation text=\"a\"/></annotations>"'
```

## Open items

- **An annotation in error** for having no `text`, or a `ref` that names nothing: whether it is still a step
  isn't stated, as the error must be fixed (DIAGNOSTICS-2.5).
- **Math in what is read**: whether it warns, as math in a `<shortDescription>` does, is #1898.
