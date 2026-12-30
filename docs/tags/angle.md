# `<angle>`

What an `<angle>` does: how its measure is written, or worked out from three points or from two
lines, which of the two angles there it is, where it is drawn when points or a line leave part of it
open, what it gives as properties, what a change to one of them changes, and how it is shown and
drawn. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`angle.measure`, and under it the cases that check it, run on the JavaScript core and the cells
core. The statements are grouped under headings that carry no id. What every graphical object
shares (`hide`, a reference, a reload, being drawn in its style with its label) is stated by the
principles, and checked there; a statement here names the principle, and its cases check only what
is particular to an angle. An angle's value is a math: what can be made from it, and what it can be
made from, is REFERENCES-2.2, which has angles among its cases.

A result reads as the principle cases do: `shows` is what the document shows, an angle outside a
graph showing its measure, and a graph the kinds it draws, `[graph: angle]`; `renders` is what an
angle in a graph is drawn as: its `vertex`, its `arc`, the directions of its two sides in degrees,
from the positive x-axis, the arc going counterclockwise from the first to the second (`[0, 90]`; so
`[270, 0]` is a right angle too, below the x-axis, and `[0, 270]` the rest of the turn), its
`radius`, whether it is drawn with the `square` of a right angle, and its label; a reference check
is a reference's exact `value`, written at the end of the document without changing it. Whether a
measure worked out from numbers is written exactly or as a decimal is open (#4066), so the cases
compare it by value.

## Its measure

### angle.measure: a measure is written in `radians`, in `degrees`, or as the angle's content, in radians

**Statement.** An angle's measure is a math, written in `radians`, in `degrees`, or as the angle's
content, which is in radians. The other unit is worked out from it: `degrees="90"` is π/2 radians. A
measure may be a symbol, or hold one (`<angle>alpha</angle>`): it keeps its math in both units (α
radians are 180α/π degrees), and in a graph the angle isn't drawn, as it has no size. `inDegrees`
says only how the angle is shown (angle.shown), not what its content means: `<angle
inDegrees>30</angle>` is 30 radians.

```yaml case
name: a right angle, written four ways, in both units
doenetML: |
    <setup>
      <angle name="a">pi/2</angle><angle name="b" radians="pi/2"/><angle name="c" degrees="90"/>
      <math name="p">pi</math><angle name="d">$p/2</angle>
    </setup>
    <p name="p1"><math simplify>2$a</math>|<math simplify>2$b.radians</math>|<math simplify>2$c.angle</math>|<math simplify>2$d.degrees</math></p>
expect:
    showsOf: [{ name: p1, shows: \pi|\pi|\pi|180 }]
    references:
        - { ref: $a.radians, value: pi/2 }
        - { ref: $a.degrees, value: 90 }
        - { ref: $b.degrees, value: 90 }
        - { ref: $c.radians, value: pi/2 }
        - { ref: $c.degrees, value: 90 }
        - { ref: $d.radians, value: pi/2 }
```

```yaml case
name: a measure that is a symbol keeps its math in both units, and isn't drawn
doenetML: |
    <graph><angle name="a">alpha</angle><angle name="b" degrees="alpha"/></graph>
expect:
    shows: "[graph: angle, angle]"
    renders:
        a: { vertex: [0, 0], arc: null }
        b: { vertex: [0, 0], arc: null }
    references:
        - { ref: $a.radians, value: alpha }
        - { ref: $a.degrees, value: 180 alpha/pi }
        - { ref: $b.degrees, value: alpha }
        - { ref: $b.radians, value: alpha pi/180 }
```

```yaml case
name: content is in radians, with inDegrees too
doenetML: <setup><angle name="a" inDegrees>2</angle></setup>
expect:
    references:
        - { ref: $a.radians, value: 2 }
        - { ref: $a.degrees, value: 360/pi }
```

### angle.extend: an extend has its source's measure, and what is written on it only places it; a copy can have its own

**Statement.** An extend of an angle is the same angle again: its measure is its source's, however
the source is made, by a measure, by points or by lines, and so is the measure of an `<angle>` that
extends anything else an angle can be made from, such as a `<math>` or a number (REFERENCES-1.9,
REFERENCES-2.2). What is written on the extend only places it, and the measure is turned from the
first side, as on an angle written with a measure (angle.partly-placed): one or two points in
`through`, or one line in `betweenLines`, in place of the points or the lines of its source. With
neither, or with an empty one, it is where its source is, or, when its source is no angle, at the
origin, with its first side along the positive x-axis. What it doesn't use is ignored, with a
warning at the attribute (DIAGNOSTICS-2.8): a third point, a second line, and `chooseReflexAngle`,
as the source has chosen. The extend follows its source's measure as that changes, and keeps its own
place.

`radians` or `degrees` on an extend is an error at the attribute, whatever its value, even the
source's, with the error box in place of the angle. An empty one is read as not written, with a
warning, as on any angle (angle.empty-attribute). The message names the source, and suggests
`inDegrees`, which says how the measure is shown, or a `copy`, for an angle with a measure of its
own. `inDegrees`, the display settings, a style and a label may be written on an extend.

A copy may have a measure, points or lines of its own. A measure written on it, in `radians`, in
`degrees` or as content, replaces one its source is written with, in whichever way, with no warning
(COPIES-1.10, COPIES-2.3). On a copy of an angle made by points or lines it is used too, turned from
the first side they give (angle.partly-placed), with no warning at a point or a line of its source's
that it then doesn't use. Points or lines written on a copy replace its source's points or lines,
with no warning, so two points or one line on a copy of an angle made by points or lines leave it
with no measure (angle.no-measure). They replace a measure its source is written with only when they
give one themselves, three points or two lines (COPIES-2.3); one or two points, or one line, only
place it (angle.partly-placed).

```yaml case
name: a measure written on an extend is an error at it, in either unit, over a source written in radians, in degrees, as content or by points
principle: REFERENCES-1.9
doenetML: |
    <setup><angle name="a" radians="pi/3"/><angle name="b" degrees="60"/><angle name="c">pi/3</angle><angle name="d" through="(1,0) (0,0) (0,1)"/></setup>
    <p name="p"><angle extend="$a" radians="1"/>|<angle extend="$a" degrees="11"/></p>
    <p name="q"><angle extend="$b" radians="2"/>|<angle extend="$b" degrees="12"/></p>
    <p name="r"><angle extend="$c" radians="3"/>|<angle extend="$c" degrees="13"/></p>
    <p name="s"><angle extend="$d" radians="4"/>|<angle extend="$d" degrees="14"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }, { name: q, shows: "⟦⟧|⟦⟧" }, { name: r, shows: "⟦⟧|⟦⟧" }, { name: s, shows: "⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'radians="1"', quotes: ["$a", inDegrees, copy] }
        - { level: error, marks: 'degrees="11"', quotes: ["$a", inDegrees, copy] }
        - { level: error, marks: 'radians="2"', quotes: ["$b", inDegrees, copy] }
        - { level: error, marks: 'degrees="12"', quotes: ["$b", inDegrees, copy] }
        - { level: error, marks: 'radians="3"', quotes: ["$c", inDegrees, copy] }
        - { level: error, marks: 'degrees="13"', quotes: ["$c", inDegrees, copy] }
        - { level: error, marks: 'radians="4"', quotes: ["$d", inDegrees, copy] }
        - { level: error, marks: 'degrees="14"', quotes: ["$d", inDegrees, copy] }
expectedFailures:
    js:
        ref: "#5635"
        reason: "no error, and the measure is taken or ignored"
        fails:
            - 'p shows'
            - 'q shows'
            - 'r shows'
            - 's shows'
            - 'no error at "radians=\"1\""'
            - 'no error at "degrees=\"11\""'
            - 'no error at "radians=\"2\""'
            - 'no error at "degrees=\"12\""'
            - 'no error at "radians=\"3\""'
            - 'no error at "degrees=\"13\""'
            - 'no error at "radians=\"4\""'
            - 'no error at "degrees=\"14\""'
    cells:
        ref: "#5635"
        reason: "no error, and the measure is taken or ignored"
        fails:
            - 'p shows'
            - 'q shows'
            - 'r shows'
            - 's shows'
            - 'no error at "radians=\"1\""'
            - 'no error at "degrees=\"11\""'
            - 'no error at "radians=\"2\""'
            - 'no error at "degrees=\"12\""'
            - 'no error at "radians=\"3\""'
            - 'no error at "degrees=\"13\""'
            - 'no error at "radians=\"4\""'
            - 'no error at "degrees=\"14\""'
```

```yaml case
name: a measure on an extend is an error with its source's own value too, and over an extend or a copy, and a reference to such an extend is a blank
principle: REFERENCES-1.9
doenetML: |
    <setup><angle name="a" radians="pi/3"/><angle name="b" extend="$a"/><angle name="c" copy="$a"/></setup>
    <p name="p"><angle name="e" extend="$a" radians="pi/3"/>|<angle extend="$b" degrees="20"/>|<angle extend="$c" degrees="30"/></p><p name="q">$e</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "＿" }]
    diagnostics:
        - { level: error, marks: 'radians="pi/3"', quotes: ["$a", inDegrees, copy] }
        - { level: error, marks: 'degrees="20"', quotes: ["$b", inDegrees, copy] }
        - { level: error, marks: 'degrees="30"', quotes: ["$c", inDegrees, copy] }
expectedFailures:
    js:
        ref: "#5635"
        reason: "no error, and the measure is taken or ignored"
        fails:
            - 'p shows'
            - 'q shows'
            - 'no error at "radians=\"pi/3\""'
            - 'no error at "degrees=\"20\""'
            - 'no error at "degrees=\"30\""'
    cells:
        ref: "#5635"
        reason: "no error, and the measure is taken or ignored"
        fails:
            - 'p shows'
            - 'q shows'
            - 'no error at "radians=\"pi/3\""'
            - 'no error at "degrees=\"20\""'
            - 'no error at "degrees=\"30\""'
```

```yaml case
name: a measure on an extend of a submitted angle is an error at it
principle: REFERENCES-1.9
doenetML: |
    <setup><angle name="A">pi/3</angle></setup>
    <answer name="ans"><considerAsResponses>$A</considerAsResponses><award><when>true</when></award></answer>
    <p name="p"><angle extend="$ans.submittedResponse" degrees="30"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }]
    diagnostics: [{ level: error, marks: 'degrees="30"', quotes: ["$ans.submittedResponse", inDegrees, copy] }]
expectedFailures:
    js:
        ref: "#5635"
        reason: "no error, and the measure is taken or ignored"
        fails:
            - 'p shows'
            - 'no error at "degrees=\"30\""'
    cells:
        ref: "#5635"
        reason: "no error, and the measure is taken or ignored"
        fails:
            - 'p shows'
            - 'no error at "degrees=\"30\""'
```

```yaml case
name: inDegrees, digits, a radius and a label on an extend are its own, and its measure its source's
principle: REFERENCES-1.9
doenetML: |
    <mathInput name="mi" prefill="pi/3"/><graph><angle name="a" radians="$mi"/><angle name="e" extend="$a" radius="2"><label>L</label></angle></graph>
    <angle name="d" extend="$a" inDegrees/> <setup><angle name="b">1.2345</angle></setup><angle name="f" extend="$b" displayDigits="2"/>
expect:
    showsOf: [{ name: d, shows: '60^\circ' }, { name: f, shows: '1.2' }]
    renders: { a: { arc: [0, 60], radius: 1, label: "" }, e: { arc: [0, 60], radius: 2, label: L } }
    diagnostics: [{ level: info, marks: 'radians="$mi"' }]
steps:
    - do: typeMath
      name: mi
      value: \pi/4
      expect:
          showsOf: [{ name: d, shows: '45^\circ' }]
          renders: { e: { arc: [0, 45], radius: 2, label: L } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radians=\"$mi\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radians=\"$mi\""'
```

```yaml case
name: a measure written on a copy replaces its source's, in either unit or as content, whichever way that is written
principle: [COPIES-1.9, COPIES-1.10, COPIES-2.3]
doenetML: |
    <setup><angle name="a" radians="pi/3"/><angle name="b" degrees="60"/><angle name="c">pi/3</angle></setup>
    <p name="p"><angle name="a1" copy="$a" radians="pi/6"/><angle name="a2" copy="$a" degrees="30"/><angle name="a3" copy="$a">pi/6</angle></p>
    <p name="q"><angle name="b1" copy="$b" radians="pi/6"/><angle name="b2" copy="$b" degrees="30"/><angle name="b3" copy="$b">pi/6</angle></p>
    <p name="r"><angle name="c1" copy="$c" radians="pi/6"/><angle name="c2" copy="$c" degrees="30"/><angle name="c3" copy="$c">pi/6</angle></p>
expect:
    references: [{ ref: $a.degrees, value: 60 }, { ref: $a1.degrees, value: 30 }, { ref: $a2.degrees, value: 30 }, { ref: $a3.degrees, value: 30 }, { ref: $b1.degrees, value: 30 }, { ref: $b2.degrees, value: 30 }, { ref: $b3.degrees, value: 30 }, { ref: $c1.degrees, value: 30 }, { ref: $c2.degrees, value: 30 }, { ref: $c3.degrees, value: 30 }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#5636"
        reason: "degrees written on a copy is ignored beside the radians or the content of its source"
        fails:
            - '$a2.degrees is'
            - '$c2.degrees is'
    cells:
        ref: "#5636"
        reason: "degrees written on a copy is ignored beside the radians of its source, and content beside its radians or degrees"
        fails:
            - '$a2.degrees is'
            - '$a3.degrees is'
            - '$b3.degrees is'
```

```yaml case
name: a measure on an angle that extends a math, a number or a coordinate is the same error
principle: REFERENCES-1.9
doenetML: |
    <setup><math name="m">pi/3</math><number name="n">2</number><point name="P">(3,4)</point></setup>
    <p name="p"><angle extend="$m" degrees="11"/>|<angle extend="$n" radians="1"/>|<angle extend="$P.x" degrees="12"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'degrees="11"', quotes: ["$m", inDegrees, copy] }
        - { level: error, marks: 'radians="1"', quotes: ["$n", inDegrees, copy] }
        - { level: error, marks: 'degrees="12"', quotes: ["$P.x", inDegrees, copy] }
expectedFailures:
    js:
        ref: "#5635"
        reason: "no error, and the measure is ignored"
        fails:
            - 'p shows'
            - 'no error at "degrees=\"11\""'
            - 'no error at "radians=\"1\""'
            - 'no error at "degrees=\"12\""'
    cells:
        ref: "#5635"
        reason: "no error, and the measure is used"
        fails:
            - 'p shows'
            - 'no error at "degrees=\"11\""'
            - 'no error at "radians=\"1\""'
            - 'no error at "degrees=\"12\""'
```

```yaml case
name: an empty radians or degrees on an extend is read as not written, with a warning
principle: DIAGNOSTICS-2.8
doenetML: |
    <setup><angle name="a" radians="pi/3"/><angle name="b" degrees="60"/></setup>
    <p name="p"><angle extend="$a" degrees=""/>|<angle extend="$b" radians=""/></p>
expect:
    showsOf: [{ name: p, shows: '\frac{\pi}{3}|\frac{\pi}{3}' }]
    diagnostics: [{ level: warning, marks: 'degrees=""' }, { level: warning, marks: 'radians=""' }]
expectedFailures:
    js:
        ref: "#4169"
        reason: "read as a blank, with no warning"
        fails:
            - 'p shows'
            - 'no warning at "degrees=\"\""'
            - 'no warning at "radians=\"\""'
```

```yaml case
name: a measure on a copy of an angle made by points or lines is used, turned from its first side, with no warning
principle: COPIES-1.9
doenetML: |
    <graph>
      <angle name="a" through="(1,1) (0,0) (-1,1)"/><line name="k" through="(0,0) (1,1)"/><line name="l" through="(0,0) (-1,1)"/><angle name="b" betweenLines="$k $l"/>
      <angle name="ac" copy="$a" degrees="30"/><angle name="bc" copy="$b" radians="pi/6"/>
    </graph>
expect:
    references: [{ ref: $a.degrees, value: 90 }, { ref: $b.degrees, value: 90 }, { ref: $ac.degrees, value: 30 }, { ref: $bc.degrees, value: 30 }]
    renders: { a: { arc: [45, 135] }, b: { arc: [45, 135] }, ac: { arc: [45, 75] }, bc: { arc: [45, 75] } }
    diagnostics: []
expectedFailures:
    js:
        ref: "#5544"
        reason: "drawn as the points or the lines give it, though its measure is right"
        fails:
            - 'renders ac: arc'
            - 'renders bc: arc'
```

```yaml case
name: two points on an extend place it, with its source's measure, whether the source is made by points, by lines, by a measure or a math
principle: REFERENCES-1.9
doenetML: |
    <setup><math name="d">pi/2</math></setup>
    <graph>
      <line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><angle name="a" through="(1,0) (0,0) (0,1)"/><angle name="b" betweenLines="$h $k"/><angle name="c" degrees="90"/>
      <angle name="ae" extend="$a" through="(2,2) (1,1)"/><angle name="be" extend="$b" through="(2,2) (1,1)"/><angle name="ce" extend="$c" through="(2,2) (1,1)"/><angle name="de" extend="$d" through="(2,2) (1,1)"/>
    </graph>
expect:
    renders: { ae: { vertex: [1, 1], arc: [45, 135] }, be: { vertex: [1, 1], arc: [45, 135] }, ce: { vertex: [1, 1], arc: [45, 135] }, de: { vertex: [1, 1], arc: [45, 135] } }
    references: [{ ref: $ae.degrees, value: 90 }, { ref: $be.degrees, value: 90 }, { ref: $ce.degrees, value: 90 }, { ref: $de.degrees, value: 90 }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#5659"
        reason: "over a source made by points or lines, blank, or the points are ignored"
        fails:
            - 'renders ae: arc'
            - 'renders be: vertex'
            - 'renders be: arc'
            - '$ae.degrees is'
    cells:
        ref: "#5659"
        reason: "over a source made by points or lines, blank, or the points are ignored"
        fails:
            - 'renders ae: arc'
            - 'renders be: vertex'
            - 'renders be: arc'
            - '$ae.degrees is'
```

```yaml case
name: with nothing to place it, an extend is where its source is, and an angle from a math is at the origin
principle: REFERENCES-1.9
doenetML: |
    <setup><math name="m">pi/2</math></setup>
    <graph>
      <line name="h" through="(1,1) (3,1)"/><line name="k" through="(1,1) (1,3)"/>
      <angle name="a" through="(1,3) (2,2) (1,1)"/><angle name="b" betweenLines="$h $k"/>
      <angle name="ae" extend="$a"/><angle name="be" extend="$b"/><angle name="me" extend="$m"/>
    </graph>
expect:
    renders: { ae: { vertex: [2, 2], arc: [135, 225] }, be: { vertex: [1, 1], arc: [0, 90] }, me: { vertex: [0, 0], arc: [0, 90] } }
    references: [{ ref: $ae.degrees, value: 90 }, { ref: $be.degrees, value: 90 }, { ref: $me.degrees, value: 90 }]
    diagnostics: []
```

```yaml case
name: one point on an extend gives the direction of its first side, with its vertex at the origin, whatever its source is made of
principle: REFERENCES-1.9
doenetML: |
    <setup><math name="d">pi/2</math></setup>
    <graph>
      <line name="h" through="(1,1) (3,1)"/><line name="k" through="(1,1) (1,3)"/><angle name="a" through="(3,2) (2,2) (2,3)"/><angle name="b" betweenLines="$h $k"/><angle name="c" degrees="90"/>
      <angle name="ae" extend="$a" through="(1,1)"/><angle name="be" extend="$b" through="(1,1)"/><angle name="ce" extend="$c" through="(1,1)"/><angle name="de" extend="$d" through="(1,1)"/>
    </graph>
expect:
    renders: { ae: { vertex: [0, 0], arc: [45, 135] }, be: { vertex: [0, 0], arc: [45, 135] }, ce: { vertex: [0, 0], arc: [45, 135] }, de: { vertex: [0, 0], arc: [45, 135] } }
    references: [{ ref: $ae.degrees, value: 90 }, { ref: $be.degrees, value: 90 }, { ref: $ce.degrees, value: 90 }, { ref: $de.degrees, value: 90 }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#5659"
        reason: "over a source made by points the extend is blank, and over one made by lines its point is ignored"
        fails:
            - 'renders ae: arc'
            - 'renders be: vertex'
            - 'renders be: arc'
            - '$ae.degrees is'
    cells:
        ref: "#5659"
        reason: "over a source made by points the extend is blank, and over one made by lines its point is ignored"
        fails:
            - 'renders ae: arc'
            - 'renders be: vertex'
            - 'renders be: arc'
            - '$ae.degrees is'
```

```yaml case
name: an empty through on an extend is as if not written
principle: REFERENCES-1.9
doenetML: |
    <graph>
      <line name="h" through="(1,1) (3,1)"/><line name="k" through="(1,1) (1,3)"/><angle name="a" through="(3,2) (2,2) (2,3)"/><angle name="b" betweenLines="$h $k"/><angle name="c" degrees="90"/>
      <angle name="ae" extend="$a" through=""/><angle name="be" extend="$b" through=""/><angle name="ce" extend="$c" through=""/>
    </graph>
expect:
    renders: { ae: { vertex: [2, 2], arc: [0, 90] }, be: { vertex: [1, 1], arc: [0, 90] }, ce: { vertex: [0, 0], arc: [0, 90] } }
    references: [{ ref: $ae.degrees, value: 90 }, { ref: $be.degrees, value: 90 }, { ref: $ce.degrees, value: 90 }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#5659"
        reason: "over a source made by points the extend is blank, at the origin"
        fails:
            - 'renders ae: vertex'
            - 'renders ae: arc'
            - '$ae.degrees is'
    cells:
        ref: "#5659"
        reason: "over a source made by points the extend is blank, at the origin"
        fails:
            - 'renders ae: vertex'
            - 'renders ae: arc'
            - '$ae.degrees is'
```

```yaml case
name: an empty betweenLines on an extend is as if not written
principle: REFERENCES-1.9
doenetML: |
    <graph>
      <line name="h" through="(1,1) (3,1)"/><line name="k" through="(1,1) (1,3)"/><angle name="a" through="(3,2) (2,2) (2,3)"/><angle name="b" betweenLines="$h $k"/><angle name="c" degrees="90"/>
      <angle name="ae" extend="$a" betweenLines=""/><angle name="be" extend="$b" betweenLines=""/><angle name="ce" extend="$c" betweenLines=""/>
    </graph>
    <p name="p">$ae.degrees|$be.degrees|$ce.degrees</p>
expect:
    renders: { ae: { vertex: [2, 2], arc: [0, 90] }, be: { vertex: [1, 1], arc: [0, 90] }, ce: { vertex: [0, 0], arc: [0, 90] } }
    showsOf: [{ name: p, shows: 90|90|90 }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#5430"
        reason: "the document does not load"
        fails:
            - 'does not load'
    cells:
        ref: "#5659"
        reason: "over a source made by lines the extend is blank, at the origin"
        fails:
            - 'renders be: vertex'
            - 'renders be: arc'
            - 'p shows'
```

```yaml case
name: three points on an extend place it by the first two, with a warning, and leave its source's measure
principle: REFERENCES-1.9
doenetML: |
    <setup><math name="d">pi/2</math></setup>
    <graph>
      <line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><angle name="a" through="(1,0) (0,0) (0,1)"/><angle name="b" betweenLines="$h $k"/><angle name="c" degrees="90"/>
      <angle name="ae" extend="$a" through="(1,1) (0,0) (1,0)"/><angle name="be" extend="$b" through="(1,1) (0,0) (2,0)"/><angle name="ce" extend="$c" through="(1,1) (0,0) (3,0)"/><angle name="de" extend="$d" through="(1,1) (0,0) (4,0)"/>
    </graph>
expect:
    renders: { ae: { vertex: [0, 0], arc: [45, 135] }, be: { vertex: [0, 0], arc: [45, 135] }, ce: { vertex: [0, 0], arc: [45, 135] }, de: { vertex: [0, 0], arc: [45, 135] } }
    references: [{ ref: $ae.degrees, value: 90 }, { ref: $be.degrees, value: 90 }, { ref: $ce.degrees, value: 90 }, { ref: $de.degrees, value: 90 }]
    diagnostics:
        - { level: warning, marks: 'through="(1,1) (0,0) (1,0)"' }
        - { level: warning, marks: 'through="(1,1) (0,0) (2,0)"' }
        - { level: warning, marks: 'through="(1,1) (0,0) (3,0)"' }
        - { level: warning, marks: 'through="(1,1) (0,0) (4,0)"' }
expectedFailures:
    js:
        ref: "#5659, #5544"
        reason: "over a source made by points or lines, the extend's own give its measure, or its points are ignored; over a measure, it is drawn as they give it; no warning"
        fails:
            - 'renders ae: arc'
            - 'renders be: arc'
            - 'renders ce: arc'
            - 'renders de: arc'
            - '$ae.degrees is'
            - 'no warning at "through=\"(1,1) (0,0) (1,0)\""'
            - 'no warning at "through=\"(1,1) (0,0) (2,0)\""'
            - 'no warning at "through=\"(1,1) (0,0) (3,0)\""'
            - 'no warning at "through=\"(1,1) (0,0) (4,0)\""'
    cells:
        ref: "#5659, #5544"
        reason: "over a source made by points or lines, the extend's own give its measure, or its points are ignored; no warning"
        fails:
            - 'renders ae: arc'
            - 'renders be: arc'
            - '$ae.degrees is'
            - 'no warning at "through=\"(1,1) (0,0) (1,0)\""'
            - 'no warning at "through=\"(1,1) (0,0) (2,0)\""'
            - 'no warning at "through=\"(1,1) (0,0) (3,0)\""'
            - 'no warning at "through=\"(1,1) (0,0) (4,0)\""'
```

```yaml case
name: one line on an extend places it, with its source's measure
principle: REFERENCES-1.9
doenetML: |
    <setup><math name="d">pi/2</math></setup>
    <graph>
      <line name="l" through="(0,0) (1,1)"/><line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><angle name="a" through="(1,0) (0,0) (0,1)"/><angle name="b" betweenLines="$h $k"/><angle name="c" degrees="90"/>
      <angle name="ae" extend="$a" betweenLines="$l"/><angle name="be" extend="$b" betweenLines="$l"/><angle name="ce" extend="$c" betweenLines="$l"/><angle name="de" extend="$d" betweenLines="$l"/>
    </graph>
expect:
    renders: { ae: { vertex: [0, 0], arc: [45, 135] }, be: { vertex: [0, 0], arc: [45, 135] }, ce: { vertex: [0, 0], arc: [45, 135] }, de: { vertex: [0, 0], arc: [45, 135] } }
    references: [{ ref: $ae.degrees, value: 90 }, { ref: $be.degrees, value: 90 }, { ref: $ce.degrees, value: 90 }, { ref: $de.degrees, value: 90 }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#5659"
        reason: "blank over a source made by points or lines"
        fails:
            - 'renders ae: arc'
            - 'renders be: arc'
            - '$ae.degrees is'
            - '$be.degrees is'
    cells:
        ref: "#5659"
        reason: "blank over a source made by points or lines"
        fails:
            - 'renders ae: arc'
            - 'renders be: arc'
            - '$ae.degrees is'
            - '$be.degrees is'
```

```yaml case
name: two lines on an extend place it by the first, with a warning, and leave its source's measure
principle: REFERENCES-1.9
doenetML: |
    <setup><math name="d">pi/2</math></setup>
    <graph>
      <line name="l" through="(0,0) (1,1)"/><line name="m1" through="(0,0) (1,-2)"/><line name="m2" through="(0,0) (1,-3)"/><line name="m3" through="(0,0) (1,-4)"/><line name="m4" through="(0,0) (1,-5)"/><line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><angle name="a" through="(1,0) (0,0) (0,1)"/><angle name="b" betweenLines="$h $k"/><angle name="c" degrees="90"/>
      <angle name="ae" extend="$a" betweenLines="$l $m1"/><angle name="be" extend="$b" betweenLines="$l $m2"/><angle name="ce" extend="$c" betweenLines="$l $m3"/><angle name="de" extend="$d" betweenLines="$l $m4"/>
    </graph>
expect:
    renders: { ae: { vertex: [0, 0], arc: [45, 135] }, be: { vertex: [0, 0], arc: [45, 135] }, ce: { vertex: [0, 0], arc: [45, 135] }, de: { vertex: [0, 0], arc: [45, 135] } }
    references: [{ ref: $ae.degrees, value: 90 }, { ref: $be.degrees, value: 90 }, { ref: $ce.degrees, value: 90 }, { ref: $de.degrees, value: 90 }]
    diagnostics:
        - { level: warning, marks: 'betweenLines="$l $m1"' }
        - { level: warning, marks: 'betweenLines="$l $m2"' }
        - { level: warning, marks: 'betweenLines="$l $m3"' }
        - { level: warning, marks: 'betweenLines="$l $m4"' }
expectedFailures:
    js:
        ref: "#5659, #5544"
        reason: "over a source made by points or lines, the extend's own give its measure; over a measure, it is drawn as they give it; no warning"
        fails:
            - 'renders ae: arc'
            - 'renders be: arc'
            - 'renders ce: arc'
            - 'renders de: arc'
            - '$ae.degrees is'
            - '$be.degrees is'
            - 'no warning at "betweenLines=\"$l $m1\""'
            - 'no warning at "betweenLines=\"$l $m2\""'
            - 'no warning at "betweenLines=\"$l $m3\""'
            - 'no warning at "betweenLines=\"$l $m4\""'
    cells:
        ref: "#5659, #5544"
        reason: "over a source made by points or lines, the extend's own give its measure; no warning"
        fails:
            - 'renders ae: arc'
            - 'renders be: arc'
            - '$ae.degrees is'
            - '$be.degrees is'
            - 'no warning at "betweenLines=\"$l $m1\""'
            - 'no warning at "betweenLines=\"$l $m2\""'
            - 'no warning at "betweenLines=\"$l $m3\""'
            - 'no warning at "betweenLines=\"$l $m4\""'
```

```yaml case
name: chooseReflexAngle on an extend is ignored, with a warning, and leaves its source's choice
principle: REFERENCES-1.9
doenetML: |
    <setup><math name="d">pi/2</math></setup>
    <graph>
      <line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><angle name="a" through="(1,0) (0,0) (0,1)"/><angle name="b" betweenLines="$h $k"/><angle name="c" degrees="90"/><angle name="r" through="(1,0) (0,0) (0,1)" chooseReflexAngle="always"/>
      <angle name="ae" extend="$a" chooseReflexAngle="always"/><angle name="be" extend="$b" chooseReflexAngle="Always"/><angle name="ce" extend="$c" chooseReflexAngle="ALWAYS"/><angle name="de" extend="$d" chooseReflexAngle="allowed"/><angle name="re" extend="$r" chooseReflexAngle="never"/>
    </graph>
expect:
    references: [{ ref: $ae.degrees, value: 90 }, { ref: $be.degrees, value: 90 }, { ref: $ce.degrees, value: 90 }, { ref: $de.degrees, value: 90 }, { ref: $re.degrees, value: 270 }]
    diagnostics:
        - { level: warning, marks: 'chooseReflexAngle="always"' }
        - { level: warning, marks: 'chooseReflexAngle="Always"' }
        - { level: warning, marks: 'chooseReflexAngle="ALWAYS"' }
        - { level: warning, marks: 'chooseReflexAngle="allowed"' }
        - { level: warning, marks: 'chooseReflexAngle="never"' }
expectedFailures:
    js:
        ref: "#5659, #4071"
        reason: "over a source made by points or lines, the extend's choice is used, and nowhere is there a warning"
        fails:
            - '$ae.degrees is'
            - '$be.degrees is'
            - '$re.degrees is'
            - 'no warning at "chooseReflexAngle=\"always\""'
            - 'no warning at "chooseReflexAngle=\"Always\""'
            - 'no warning at "chooseReflexAngle=\"ALWAYS\""'
            - 'no warning at "chooseReflexAngle=\"allowed\""'
            - 'no warning at "chooseReflexAngle=\"never\""'
    cells:
        ref: "#5659, #4071"
        reason: "over a source made by points or lines, the extend's choice is used, and nowhere is there a warning"
        fails:
            - '$ae.degrees is'
            - '$be.degrees is'
            - '$re.degrees is'
            - 'no warning at "chooseReflexAngle=\"always\""'
            - 'no warning at "chooseReflexAngle=\"Always\""'
            - 'no warning at "chooseReflexAngle=\"ALWAYS\""'
            - 'no warning at "chooseReflexAngle=\"allowed\""'
            - 'no warning at "chooseReflexAngle=\"never\""'
```

```yaml case
name: an extend placed by its own points follows its source's measure as a point is dragged, and keeps its place, through a reload
principle: REFERENCES-1.9
doenetML: |
    <graph>
      <point name="P">(0,3)</point><point name="Q">(2,2)</point><angle name="a" through="(1,0) (0,0) $P"/>
      <angle name="e" extend="$a" through="$Q (1,1)"/>
    </graph>
    <p name="p">$e.degrees</p>
expect: { showsOf: [{ name: p, shows: "90" }], renders: { a: { vertex: [0, 0], arc: [0, 90] }, e: { vertex: [1, 1], arc: [45, 135] } } }
steps:
    - { do: drag, name: P, to: [3, 3], expect: { showsOf: [{ name: p, shows: "45" }], renders: { a: { arc: [0, 45] }, e: { vertex: [1, 1], arc: [45, 90] } } } }
    - { do: drag, name: Q, to: [1, 4], expect: { showsOf: [{ name: p, shows: "45" }], renders: { a: { arc: [0, 45] }, e: { vertex: [1, 1], arc: [90, 135] } } } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "45" }], renders: { a: { arc: [0, 45] }, e: { vertex: [1, 1], arc: [90, 135] } } } }
expectedFailures:
    js:
        ref: "#5659"
        reason: "the extend is blank"
        fails:
            - 'p shows'
            - 'renders e: arc'
    cells:
        ref: "#5659"
        reason: "the extend is blank"
        fails:
            - 'p shows'
            - 'renders e: arc'
```

```yaml case
name: points or lines written on a copy replace its source's, and give it a measure of its own, with no warning
principle: COPIES-1.9
doenetML: |
    <graph>
      <line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><line name="l" through="(0,0) (1,1)"/>
      <angle name="a" through="(1,0) (0,0) (0,1)"/><angle name="b" betweenLines="$h $k"/>
      <angle name="ap" copy="$a" through="(1,0) (0,0) (1,1)"/><angle name="al" copy="$a" betweenLines="$h $l"/><angle name="bl" copy="$b" betweenLines="$h $l"/>
    </graph>
expect:
    renders: { ap: { arc: [0, 45] }, al: { arc: [0, 45] }, bl: { arc: [0, 45] } }
    references: [{ ref: $a.degrees, value: 90 }, { ref: $b.degrees, value: 90 }, { ref: $ap.degrees, value: 45 }, { ref: $al.degrees, value: 45 }, { ref: $bl.degrees, value: 45 }]
    diagnostics: []
```

```yaml case
name: three points or two lines on a copy replace the measure or the lines of its source, with no warning
principle: [COPIES-1.9, COPIES-2.3]
doenetML: |
    <graph>
      <line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><line name="l" through="(0,0) (1,1)"/>
      <angle name="a" degrees="90"/><angle name="b">pi/2</angle><angle name="c" betweenLines="$h $k"/>
      <angle name="ap" copy="$a" through="(1,0) (0,0) (1,1)"/><angle name="al" copy="$a" betweenLines="$h $l"/><angle name="bp" copy="$b" through="(1,0) (0,0) (1,1)"/><angle name="bl" copy="$b" betweenLines="$h $l"/><angle name="cp" copy="$c" through="(1,0) (0,0) (1,1)"/>
    </graph>
expect:
    renders: { ap: { arc: [0, 45] }, al: { arc: [0, 45] }, bp: { arc: [0, 45] }, bl: { arc: [0, 45] }, cp: { arc: [0, 45] } }
    references: [{ ref: $ap.degrees, value: 45 }, { ref: $al.degrees, value: 45 }, { ref: $bp.degrees, value: 45 }, { ref: $bl.degrees, value: 45 }, { ref: $cp.degrees, value: 45 }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#5684"
        reason: "the source's measure or its lines stay, though the first four are drawn as their own points or lines give them"
        fails:
            - 'renders cp: arc'
            - '$ap.degrees is'
            - '$al.degrees is'
            - '$bp.degrees is'
            - '$bl.degrees is'
            - '$cp.degrees is'
    cells:
        ref: "#5684"
        reason: "the source's measure or its lines stay"
        fails:
            - 'renders ap: arc'
            - 'renders al: arc'
            - 'renders bp: arc'
            - 'renders bl: arc'
            - 'renders cp: arc'
            - '$ap.degrees is'
            - '$al.degrees is'
            - '$bp.degrees is'
            - '$bl.degrees is'
            - '$cp.degrees is'
```

```yaml case
name: one or two points, or one line, on a copy of an angle written with a measure only place it
principle: COPIES-1.9
doenetML: |
    <graph>
      <line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><line name="l" through="(0,0) (1,1)"/>
      <angle name="a" degrees="90"/><angle name="b" radians="pi/2" through="(3,2) (2,2)"/>
      <angle name="a1" copy="$a" through="(1,1)"/><angle name="a2" copy="$a" through="(2,2) (1,1)"/><angle name="al" copy="$a" betweenLines="$l"/><angle name="b2" copy="$b" through="(2,2) (1,1)"/><angle name="bl" copy="$b" betweenLines="$l"/>
    </graph>
expect:
    renders: { a1: { vertex: [0, 0], arc: [45, 135] }, a2: { vertex: [1, 1], arc: [45, 135] }, al: { vertex: [0, 0], arc: [45, 135] }, b2: { vertex: [1, 1], arc: [45, 135] }, bl: { vertex: [0, 0], arc: [45, 135] } }
    references: [{ ref: $a1.degrees, value: 90 }, { ref: $a2.degrees, value: 90 }, { ref: $al.degrees, value: 90 }, { ref: $b2.degrees, value: 90 }, { ref: $bl.degrees, value: 90 }]
    diagnostics: []
```

```yaml case
name: two points on a copy of an angle written with a measure along a line replace the line, and place it
principle: COPIES-1.9
doenetML: |
    <graph><line name="k" through="(0,0) (0,1)"/><angle name="a" degrees="90" betweenLines="$k"/><angle name="e" copy="$a" through="(2,2) (1,1)"/></graph>
expect:
    renders: { a: { vertex: [0, 0], arc: [90, 180] }, e: { vertex: [1, 1], arc: [45, 135] } }
    references: [{ ref: $e.degrees, value: 90 }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#5684"
        reason: "the source's line stays, and the points are ignored"
        fails:
            - 'renders e: vertex'
            - 'renders e: arc'
    cells:
        ref: "#5684"
        reason: "the source's line stays, and the points are ignored"
        fails:
            - 'renders e: vertex'
            - 'renders e: arc'
```

```yaml case
name: two points or one line on a copy of an angle made by points or lines replace them, and leave it with no measure
principle: [COPIES-1.9, angle.no-measure]
doenetML: |
    <graph>
      <line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><line name="l" through="(0,0) (1,1)"/>
      <angle name="a" through="(1,0) (0,0) (0,1)"/><angle name="b" betweenLines="$h $k"/>
      <angle name="a2" copy="$a" through="(2,2) (1,1)"/><angle name="al" copy="$a" betweenLines="$l"/><angle name="b2" copy="$b" through="(2,2) (1,1)"/><angle name="bl" copy="$b" betweenLines="$l"/>
    </graph>
    <p name="p">$a2.degrees|$al.degrees|$b2.degrees|$bl.degrees</p>
expect:
    renders: { a2: { vertex: [1, 1], arc: null }, al: { arc: null }, b2: { vertex: [1, 1], arc: null }, bl: { arc: null } }
    showsOf: [{ name: p, shows: ＿|＿|＿|＿ }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#5684"
        reason: "points on a copy of an angle made by lines are ignored"
        fails:
            - 'renders b2: vertex'
            - 'renders b2: arc'
            - 'p shows'
    cells:
        ref: "#5684"
        reason: "points on a copy of an angle made by lines are ignored"
        fails:
            - 'renders b2: vertex'
            - 'renders b2: arc'
            - 'p shows'
```

### angle.no-measure: an angle whose measure nothing gives is blank

**Statement.** With no measure written, no source to take one from (angle.extend), and fewer than
three points or two lines to work it out from, an angle's measure is a blank (VALUES-2.3), and in a
graph it isn't drawn. So `<angle/>` is blank, not a right angle, and so are
`<angle through="$A $B"/>` and an angle along one line. An angle whose points come from values blank
for now is blank until they are there (VALUES-1.2).

```yaml case
name: no measure, with nothing written, one or two points, or one line
doenetML: |
    <graph>
      <line name="l" through="(0,1) (1,1)"/>
      <angle name="n"/><angle name="o" through="(3,5)"/><angle name="t" through="(3,5) (6,1)"/><angle name="b" betweenLines="$l"/>
    </graph>
    <p name="p">$n.radians, $n.degrees, $o.radians, $t.radians, $b.radians</p>
expect:
    showsOf: [{ name: p, shows: "＿, ＿, ＿, ＿, ＿" }]
    renders:
        n: { vertex: [0, 0], arc: null }
        o: { vertex: [0, 0], arc: null }
        t: { vertex: [6, 1], arc: null }
        b: { vertex: [0, 1], arc: null }
```

```yaml case
name: a measure from an entry not there now, or from a reference that names nothing, is blank, and the angle comes once the entry is there
doenetML: |
    <setup><list name="l" type="number">1</list></setup>
    <mathInput name="i" prefill="5"/>
    <graph>
      <line name="ln" through="(0,0) (1,0)"/>
      <angle name="a" betweenLines="$ln" radians="$l[$i]"/>
      <angle name="b" betweenLines="$ln" radians="$nothing"/>
    </graph>
    <p name="p">$a.radians, $b.radians</p>
expect:
    showsOf: [{ name: p, shows: "＿, ＿" }]
    renders:
        a: { vertex: [0, 0], arc: null }
        b: { vertex: [0, 0], arc: null }
    diagnostics:
        - { level: info, marks: "$l[$i]" }
        - { level: error, marks: $nothing }
steps:
    - do: typeMath
      name: i
      value: "1"
      expect:
          showsOf: [{ name: p, shows: "1, ＿" }]
          renders:
              a: { vertex: [0, 0], arc: [0, 57.29577951308232] }
    - do: typeMath
      name: i
      value: "2"
      expect:
          showsOf: [{ name: p, shows: "＿, ＿" }]
          renders:
              a: { vertex: [0, 0], arc: null }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[$i]"'
```

```yaml case
name: an angle whose points come and go with a value is blank while a point is missing, in a copy of a repeat too
doenetML: |
    <mathInput name="n" prefill="3"/>
    <graph>
      <repeatForSequence name="pts" length="$n" valueName="i"><point>($i, $i)</point></repeatForSequence>
      <repeat name="r" for="1" valueName="v"><angle name="a" through="(1,0) (0,0) $pts[3]"/></repeat>
      <repeat copy="$r" name="rc"/>
      <angle name="B" through="(1,0) (0,0) $pts[3]"/>
      <angle name="C" extend="$B"/>
      <angle name="D" copy="$C"/>
    </graph>
    <p name="p">$r[1].a.degrees, $rc[1].a.degrees, $B.degrees, $C.degrees, $D.degrees</p>
expect:
    showsOf: [{ name: p, shows: "45, 45, 45, 45, 45" }]
    diagnostics:
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: "$pts[3]" }
        - { level: info, marks: "$pts[3]" }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect: { showsOf: [{ name: p, shows: "＿, ＿, ＿, ＿, ＿" }] }
    - do: typeMath
      name: n
      value: "3"
      expect: { showsOf: [{ name: p, shows: "45, 45, 45, 45, 45" }] }
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "no info for an index past an end that can change, nor at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "$pts[3]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

## From points and lines

### angle.through: three points give an angle, at the second

**Statement.** `through` lists the three points an angle is made by, separated by spaces or by
commas: its vertex is the second, and its sides go toward the first and the third. A point may be a
reference to a point, and the angle follows it as it moves, and one reference may give several, as one to a
repeat's points does. The measure is worked out from the
points.

```yaml case
name: the angle at the second of three points follows them, and so do an extend of it and its measure
doenetML: |
    <graph><point name="P">(4,4)</point><angle name="a" through="$P (2,4) (2,9)"/></graph>
    <setup><angle name="e" extend="$a"/></setup>
    <p name="p">$a.degrees, $e.degrees, <math extend="$a.degrees"/></p>
expect:
    shows: "[graph: point, angle] 90, 90, 90"
    renders:
        a: { vertex: [2, 4], arc: [0, 90], radius: 1 }
    references:
        - { ref: $a.degrees, value: 90 }
        - { ref: $a.radians, value: "1.5707963267948966" }
steps:
    - do: drag
      name: P
      to: [4, 6]
      expect:
          showsOf: [{ name: p, shows: "45, 45, 45" }]
          renders:
              a: { vertex: [2, 4], arc: [45, 90] }
    - do: drag
      name: P
      to: [2, 0]
      expect:
          showsOf: [{ name: p, shows: "180, 180, 180" }]
```

```yaml case
name: three points separated by commas
doenetML: <graph><angle name="a" through="(1,0), (0,0), (0,1)"/></graph>
expect:
    renders: { a: { vertex: [0, 0], arc: [0, 90] } }
```

```yaml case
name: one reference gives all three points, a list's or a repeat's
doenetML: |
    <setup><list name="l" type="point">(1,0) (0,0) (0,1)</list></setup>
    <graph>
      <repeatForSequence name="r" length="3" valueName="i"><point>($i, 2)</point></repeatForSequence>
      <angle name="a" through="$l"/><angle name="b" through="$r"/>
    </graph>
expect:
    renders:
        a: { vertex: [0, 0], arc: [0, 90] }
        b: { vertex: [2, 2] }
    references:
        - { ref: $a.degrees, value: 90 }
        - { ref: $b.degrees, value: 180 }
```

```yaml case
name: points of a repeat whose count an input gives, all by one reference, make an angle while there are three
doenetML: |
    <mathInput name="n" prefill="3"/>
    <graph>
      <repeatForSequence name="pts" length="$n" valueName="i"><point>($i, 2)</point></repeatForSequence>
      <angle name="a" through="$pts"/>
    </graph>
    <p name="p">$a.degrees</p>
expect:
    showsOf: [{ name: p, shows: "180" }]
    diagnostics:
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: 'through="$pts"' }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect: { showsOf: [{ name: p, shows: ＿ }] }
    - do: typeMath
      name: n
      value: "3"
      expect: { showsOf: [{ name: p, shows: "180" }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "through=\"$pts\""'
    cells:
        ref: "#5456, #5180"
        reason: "no angle, with an error at it, and no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "length=\"$n\""'
            - 'no info at "through=\"$pts\""'
            - 'unexpected error cells-arity-mismatch at "<angle name=\"a\" through=\"$pts\"/>"'
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: an angle whose sides go the same way measures 0
doenetML: <graph><angle name="a" through="(1,1) (0,0) (3,3)"/></graph>
expect:
    renders:
        a: { arc: [45, 45] }
    references:
        - { ref: $a.degrees, value: 0 }
```

### angle.reflex: `chooseReflexAngle` says which of the two angles between its sides it is

**Statement.** Two sides make two angles, one of at most half a turn and one of at least that, its
reflex angle. An angle worked out from points or lines is the first by default
(`chooseReflexAngle="never"`), whichever side is written first, and the reflex angle with `always`.
With `allowed`, it is the one that goes counterclockwise from its first side to its second, so its
measure may be anything up to a full turn. The angle drawn is the one measured; with `never` or
`always`, which of the two is drawn when each is half a turn isn't stated. `chooseReflexAngle` is a
keyword, in any case (ATTRIBUTES-1.1), and may come from a reference, which the angle follows
(ATTRIBUTES-1.2). A measure written, in `radians`, `degrees` or content, is kept as it is, and
`chooseReflexAngle` does nothing, with a warning at it (DIAGNOSTICS-2.8): `radians="3pi/2"` is three
quarters of a turn, and a negative measure stays negative. It is the same on an extend, which has
its source's measure (angle.extend). How the arc of a negative measure is drawn isn't stated.

```yaml case
name: the angle that is at most half a turn by default, the reflex one with always, and the one counterclockwise with allowed
doenetML: |
    <graph>
      <angle name="n" through="(1,0) (0,0) (0,1)"/>
      <angle name="c" through="(1,0) (0,0) (0,-1)" chooseReflexAngle="allowed"/>
      <angle name="d" through="(1,0) (0,0) (0,1)" chooseReflexAngle="allowed"/>
    </graph>
expect:
    renders:
        n: { arc: [0, 90] }
        c: { arc: [0, 270] }
        d: { arc: [0, 90] }
    references:
        - { ref: $n.degrees, value: 90 }
        - { ref: $c.degrees, value: 270 }
        - { ref: $d.degrees, value: 90 }
```

```yaml case
name: the angle drawn is the one measured, when it goes counterclockwise from the side written second
doenetML: |
    <graph>
      <angle name="n" through="(1,0) (0,0) (0,-1)"/>
      <angle name="a" through="(1,0) (0,0) (0,1)" chooseReflexAngle="ALWAYS"/>
    </graph>
expect:
    renders:
        n: { arc: [270, 0] }
        a: { arc: [90, 0] }
    references:
        - { ref: $n.degrees, value: 90 }
        - { ref: $a.degrees, value: 270 }
expectedFailures:
    cells:
        ref: "#5427"
        reason: "drawn counterclockwise from the first side by the measure, which is the wrong side"
        fails:
            - "after the load: renders n: arc"
            - "after the load: renders a: arc"
```

```yaml case
name: the reflex angle between two lines
doenetML: |
    <graph>
      <line name="l1" through="(0,0) (1,0)"/><line name="l2" through="(0,0) (0,1)"/>
      <angle name="a" betweenLines="$l1 $l2" chooseReflexAngle="always"/>
    </graph>
expect:
    renders: { a: { vertex: [0, 0], arc: [90, 0] } }
    references: [{ ref: $a.degrees, value: 270 }]
expectedFailures:
    cells:
        ref: "#5427"
        reason: "drawn counterclockwise from the first side by the measure, which is the wrong side"
        fails:
            - "after the load: renders a: arc"
```

```yaml case
name: the choice given by a text a button writes, as a point moves
doenetML: |
    <text name="t">never</text>
    <graph>
      <point name="A">(0,-1)</point>
      <angle name="a" through="$A (0,0) (1,0)" chooseReflexAngle="$t"/>
    </graph>
    <updateValue name="allowed" target="$t" newValue="allowed"/>
    <updateValue name="always" target="$t" newValue="always"/>
expect:
    renders: { a: { arc: [270, 0] } }
    references: [{ ref: $a.degrees, value: 90 }, { ref: $a.chooseReflexAngle, value: never }]
steps:
    - do: click
      name: always
      expect: { references: [{ ref: $a.degrees, value: 270 }, { ref: $a.chooseReflexAngle, value: always }] }
    - do: drag
      name: A
      to: [0, 1]
      expect: { renders: { a: { arc: [90, 0] } }, references: [{ ref: $a.degrees, value: 270 }] }
    - do: click
      name: allowed
      expect: { references: [{ ref: $a.degrees, value: 270 }, { ref: $a.chooseReflexAngle, value: allowed }] }
    - do: drag
      name: A
      to: [0, -1]
      expect: { renders: { a: { arc: [270, 0] } }, references: [{ ref: $a.degrees, value: 90 }] }
expectedFailures:
    cells:
        ref: "#5428"
        reason: "a reference is an error at the attribute, and the angle isn't made"
        fails:
            - "after the load: renders a: it is not drawn"
            - "after the load: $a.degrees is"
            - "after the load: $a.chooseReflexAngle is"
            - 'unexpected error doenet-e0090 at "chooseReflexAngle=\"$t\""'
            - "after step 1 (click): $a.degrees is"
            - "after step 1 (click): $a.chooseReflexAngle is"
            - "after step 2 (drag): renders a: it is not drawn"
            - "after step 2 (drag): $a.degrees is"
            - "after step 3 (click): $a.degrees is"
            - "after step 3 (click): $a.chooseReflexAngle is"
            - "after step 4 (drag): renders a: it is not drawn"
            - "after step 4 (drag): $a.degrees is"
```

```yaml case
name: a measure written is kept, more than half a turn or negative, and chooseReflexAngle beside one does nothing, with a warning
doenetML: |
    <graph>
      <angle name="a" radians="3pi/2"/>
      <angle name="b" degrees="-90"/>
      <angle name="c" degrees="450"/>
      <angle name="d" degrees="60" chooseReflexAngle="always"/>
    </graph>
expect:
    renders:
        a: { arc: [0, 270] }
        c: { arc: [0, 90] }
        d: { arc: [0, 60] }
    references:
        - { ref: $a.degrees, value: 270 }
        - { ref: $d.degrees, value: 60 }
        - { ref: $b.radians, value: -pi/2 }
        - { ref: $c.degrees, value: 450 }
    diagnostics:
        - { level: warning, marks: 'chooseReflexAngle="always"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "chooseReflexAngle=\"always\""'
    cells:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "chooseReflexAngle=\"always\""'
```

### angle.between-lines: two lines give an angle, where they meet

**Statement.** `betweenLines` lists two lines: the angle's vertex is where they meet, and it goes
from the first to the second, following the lines as they move. A line written through two points
goes from its first point to its second, so writing its points in the other order gives the other
angle the lines make. Which way a line written as an equation goes isn't stated (#392), so the cases
check only lines written through points. Lines that never meet make no angle, and neither does a line
with no value, such as one through one point twice: the angle is blank and isn't drawn (VALUES-1.2),
until they do. Lines that never meet are a warning at `betweenLines` when nothing can turn them, and an
info there when a reader could, as for points that coincide (angle.degenerate, DIAGNOSTICS-2.9). Two
lines that are the same line don't meet at one point, so they are the same: a blank, with the same
diagnostic.

```yaml case
name: the angle where two lines meet follows them
doenetML: |
    <graph>
      <point name="A">(3,1)</point>
      <line name="l1" through="(1,1) $A"/><line name="l2" through="(1,-5) (1,4)"/>
      <angle name="a" radius="2" betweenLines="$l1 $l2"/>
      <angle name="b" betweenLines="$l1 $l2" chooseReflexAngle="allowed"/>
    </graph>
    <setup><angle name="e" extend="$a"/></setup><p name="p">$e.degrees</p>
expect:
    renders:
        a: { vertex: [1, 1], arc: [0, 90], radius: 2 }
    showsOf: [{ name: p, shows: "90" }]
steps:
    - do: drag
      name: A
      to: [3, 3]
      expect:
          renders:
              a: { vertex: [1, 1], arc: [45, 90] }
          showsOf: [{ name: p, shows: "45" }]
    - do: drag
      name: A
      to: [0, 2]
      expect:
          references:
              - { ref: $a.degrees, value: 45 }
              - { ref: $b.degrees, value: 315 }
          renders:
              b: { vertex: [1, 1], arc: [135, 90] }
```

```yaml case
name: a line written through its points in the other order gives the other angle
doenetML: |
    <graph>
      <line name="l1" through="(0,0) (1,0)"/><line name="l2" through="(0,0) (1,1)"/><line name="l3" through="(1,1) (0,0)"/>
      <angle name="a" betweenLines="$l1 $l2" chooseReflexAngle="allowed"/>
      <angle name="b" betweenLines="$l1 $l3" chooseReflexAngle="allowed"/>
    </graph>
expect:
    renders:
        a: { arc: [0, 45] }
        b: { arc: [0, 225] }
    references:
        - { ref: $a.degrees, value: 45 }
        - { ref: $b.degrees, value: 225 }
```

```yaml case
name: two lines that don't meet, or one with no value, make no angle until they do
doenetML: |
    <graph>
      <point name="A">(3,4)</point>
      <line name="l1" through="(1,2) $A"/><line name="l2" through="(6,2) (8,4)"/>
      <angle name="a" betweenLines="$l1 $l2"/>
    </graph>
    <p name="p">$a.degrees</p>
expect:
    showsOf: [{ name: p, shows: ＿ }]
    renders: { a: { arc: null } }
    diagnostics: [{ level: info, marks: 'betweenLines="$l1 $l2"' }]
steps:
    - do: drag
      name: A
      to: [3, 0]
      expect:
          renders: { a: { vertex: [3.5, -0.5], arc: [315, 45] } }
          showsOf: [{ name: p, shows: "90" }]
    - do: drag
      name: A
      to: [1, 2]
      expect:
          renders: { a: { arc: null } }
          showsOf: [{ name: p, shows: ＿ }]
expectedFailures:
    js:
        ref: "#5472"
        reason: "no diagnostic"
        fails:
            - 'no info at "betweenLines=\"$l1 $l2\""'
    cells:
        ref: "#5472"
        reason: "no diagnostic"
        fails:
            - 'no info at "betweenLines=\"$l1 $l2\""'
```

```yaml case
name: two lines that are the same line, whichever way each goes, have no angle, and have one once a reader turns one
doenetML: |
    <graph>
      <point name="A">(3,3)</point><line name="l" through="(0,0) (1,1)"/><line name="m" through="(2,2) (3,3)"/><line name="n" through="(3,3) (2,2)"/><line name="o" through="(0,0) $A"/>
      <angle name="a" betweenLines="$l $m"/><angle name="b" betweenLines="$l $n"/><angle name="c" betweenLines="$l $o"/>
    </graph>
    <p name="p">$a.degrees, $b.degrees, $c.degrees</p>
expect:
    showsOf: [{ name: p, shows: "＿, ＿, ＿" }]
    renders: { a: { arc: null }, b: { arc: null }, c: { arc: null } }
    diagnostics:
        - { level: warning, marks: 'betweenLines="$l $m"' }
        - { level: warning, marks: 'betweenLines="$l $n"' }
        - { level: info, marks: 'betweenLines="$l $o"' }
steps:
    - do: drag
      name: A
      to: [0, 3]
      expect: { showsOf: [{ name: p, shows: "＿, ＿, 45" }], renders: { c: { arc: [45, 90] } } }
expectedFailures:
    js:
        ref: "#5484, #5472"
        reason: "the angle is 0 or 180, with no diagnostic"
        fails:
            - "after the load: p shows"
            - "after the load: renders a: arc"
            - "after the load: renders b: arc"
            - "after the load: renders c: arc"
            - 'no warning at "betweenLines=\"$l $m\""'
            - 'no warning at "betweenLines=\"$l $n\""'
            - 'no info at "betweenLines=\"$l $o\""'
            - "after step 1 (drag): p shows"
    cells:
        ref: "#5472"
        reason: "no diagnostic"
        fails:
            - 'no warning at "betweenLines=\"$l $m\""'
            - 'no warning at "betweenLines=\"$l $n\""'
            - 'no info at "betweenLines=\"$l $o\""'
```

```yaml case
name: horizontal parallel lines have no angle
doenetML: |
    <graph>
      <line name="l1" through="(0,0) (1,0)"/><line name="l2" through="(0,1) (1,1)"/>
      <angle name="a" betweenLines="$l1 $l2"/>
    </graph>
    <p name="p">$a.degrees</p>
expect:
    showsOf: [{ name: p, shows: ＿ }]
    renders: { a: { arc: null } }
    diagnostics: [{ level: warning, marks: 'betweenLines="$l1 $l2"' }]
expectedFailures:
    js:
        ref: "#5454, #5472"
        reason: "the angle is 0, drawn at the origin, with no diagnostic"
        fails:
            - "after the load: p shows"
            - "after the load: renders a: arc"
            - 'after the load: no warning at "betweenLines=\"$l1 $l2\""'
    cells:
        ref: "#5472"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "betweenLines=\"$l1 $l2\""'
```

```yaml case
name: angles in a repeat and in its copy are worked out from their points and lines
doenetML: |
    <graph>
      <point name="P">(1,0)</point>
      <line name="l1" through="(0,0) $P"/><line name="l2" through="(0,0) (0,1)"/>
      <repeat name="r" for="1 -1" valueName="v">
        <angle name="a" through="$P (0,0) (0,$v)"/>
        <angle name="b" betweenLines="$l1 $l2"/>
      </repeat>
      <repeat copy="$r" name="rc"/>
    </graph>
    <p name="p">$r[1].a.degrees $r[1].b.degrees $r[2].a.degrees $rc[1].a.degrees $rc[2].a.degrees $rc[2].b.degrees</p>
expect:
    showsOf: [{ name: p, shows: "90 90 90 90 90 90" }]
steps:
    - do: drag
      name: P
      to: [1, 1]
      expect:
          showsOf: [{ name: p, shows: "45 45 135 45 135 45" }]
```

### angle.partly-placed: with a measure, fewer points or one line place its first side

**Statement.** An angle written with a measure needs only its first side placed, and turns
counterclockwise from it by the measure:
- nothing else written: its vertex is the origin, and its first side goes along the positive x-axis;
- `through` with one point: its vertex is the origin, and its first side goes toward the point;
- `through` with two points: its vertex is the second, and its first side goes toward the first;
- `betweenLines` with one line: its vertex is the line's point nearest the origin, and its first side
  goes along the line, toward its second point, or, for a line written as an equation, to the right
  (which way it goes along a vertical one isn't stated).

An extend with one or two points, or one line, of its own is placed in the same way, by its source's
measure (angle.extend).

```yaml case
name: a measure alone, with one point, and with two, as the points move
doenetML: |
    <graph>
      <point name="A">(3,3)</point><point name="B">(3,0)</point>
      <angle name="n" degrees="30"/>
      <angle name="o" through="$A" radians="pi/3"/>
      <angle name="t" through="$A $B" degrees="60"/>
    </graph>
expect:
    renders:
        n: { vertex: [0, 0], arc: [0, 30] }
        o: { vertex: [0, 0], arc: [45, 105] }
        t: { vertex: [3, 0], arc: [90, 150] }
steps:
    - do: drag
      name: A
      to: [-2, 0]
      expect:
          renders:
              o: { vertex: [0, 0], arc: [180, 240] }
              t: { vertex: [3, 0], arc: [180, 240] }
          references: [{ ref: $o.radians, value: pi/3 }]
    - do: drag
      name: B
      to: [-2, -1]
      expect: { renders: { t: { vertex: [-2, -1], arc: [90, 150] } } }
```

```yaml case
name: a measure from an input, turned from one point, and kept as a symbol
doenetML: |
    <mathInput name="mi" prefill="pi/3"/><mathInput name="md" prefill="90"/>
    <graph>
      <angle name="a" through="(1,1)" radians="$mi"/><angle name="b" through="(1,1)" degrees="$md"/>
    </graph>
expect:
    renders:
        a: { arc: [45, 105] }
        b: { arc: [45, 135] }
    references: [{ ref: $a.degrees, value: 60 }, { ref: $b.radians, value: pi/2 }]
    diagnostics:
        - { level: info, marks: 'radians="$mi"' }
        - { level: info, marks: 'degrees="$md"' }
steps:
    - do: typeMath
      name: mi
      value: 2\pi/5
      expect:
          renders: { a: { arc: [45, 117] } }
          references: [{ ref: $a.radians, value: 2 pi/5 }]
    - do: typeMath
      name: mi
      value: \theta
      expect:
          renders: { a: { arc: null } }
          references: [{ ref: $a.radians, value: theta }]
    - do: typeMath
      name: md
      value: \theta
      expect:
          renders: { b: { arc: null } }
          references: [{ ref: $b.radians, value: theta pi/180 }]
    - do: typeMath
      name: md
      value: "180"
      expect:
          renders: { b: { arc: [45, 225] } }
          references: [{ ref: $b.radians, value: pi }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radians=\"$mi\""'
            - 'no info at "degrees=\"$md\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radians=\"$mi\""'
            - 'no info at "degrees=\"$md\""'
```

```yaml case
name: an angle extending a submitted angle takes its measure, turned from its own points or line, through a reload
principle: REFERENCES-1.9
doenetML: |
    <mathInput name="mi"/><setup><angle name="A" radians="$mi"/></setup>
    <answer name="ans"><considerAsResponses>$A</considerAsResponses><award><when>true</when></award></answer>
    <graph>
      <line name="l" through="(0,0) (1,1)"/>
      <angle name="a" extend="$ans.submittedResponse"/>
      <angle name="p" extend="$ans.submittedResponse" through="(1,1) (0,0)"/>
      <angle name="b" extend="$ans.submittedResponse" betweenLines="$l"/>
    </graph>
expect:
    diagnostics: [{ level: info, marks: 'radians="$mi"' }]
steps:
    - { do: typeMath, name: mi, value: \pi/3, expect: {} }
    - do: submit
      name: ans
      expect:
          renders: { a: { arc: [0, 60] }, p: { arc: [45, 105] }, b: { arc: [45, 105] } }
          references: [{ ref: $a.radians, value: pi/3 }]
    - do: reload
      expect:
          renders: { a: { arc: [0, 60] }, p: { arc: [45, 105] }, b: { arc: [45, 105] } }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - do: submit
      name: ans
      expect:
          renders: { a: { arc: null }, p: { arc: null }, b: { arc: null } }
          references: [{ ref: $p.radians, value: x }]
    - { do: typeMath, name: mi, value: "", expect: {} }
    - { do: submit, name: ans, expect: { renders: { a: { arc: null }, p: { arc: null }, b: { arc: null } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radians=\"$mi\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radians=\"$mi\""'
```

```yaml case
name: a measure along one line, at its point nearest the origin, as the line changes
doenetML: |
    <graph>
      <point name="A">(2,2)</point>
      <line name="l" through="(0,2) $A"/><line name="k">y = x + 2</line>
      <angle name="a" betweenLines="$l" degrees="90"/><angle name="b" betweenLines="$k" radians="pi/3"/>
    </graph>
expect:
    renders:
        a: { vertex: [0, 2], arc: [0, 90] }
        b: { vertex: [-1, 1], arc: [45, 105] }
steps:
    - do: drag
      name: A
      to: [-2, 0]
      expect: { renders: { a: { vertex: [-1, 1], arc: [225, 315] } } }
```

### angle.overspecified: a point, a line or a measure it doesn't use is ignored, with a warning

**Statement.** Points in `through` past the third, and lines in `betweenLines` past the second, are
ignored, with a warning at the attribute (DIAGNOSTICS-2.1), as a triangle's fourth vertex is
(triangle.overspecified). Of what gives the measure, an angle uses `radians`, then `degrees`; a
measure written comes before what the points or the lines give, and places the second side: its
first side is the one they give (angle.partly-placed). `betweenLines` comes before `through`. What
isn't used is ignored, with a warning at it (DIAGNOSTICS-2.8). A measure in `radians` or `degrees`
comes before one that is the angle's content, which is ignored, with a warning at the angle, as a
point's content is (point.attribute-order). An extend has its source's measure, beside three points
or two lines of its own too: they place its first side, with a warning at them, as on one tag
(angle.extend).

```yaml case
name: a measure in radians or degrees is used before the content, with a warning at the angle
doenetML: <p name="p"><angle name="a" radians="2">1</angle> <angle name="b" degrees="90">1</angle></p>
expect:
    showsOf: [{ name: p, shows: "2 \\frac{\\pi}{2}" }]
    diagnostics:
        - { level: warning, marks: '<angle name="a" radians="2">1</angle>' }
        - { level: warning, marks: '<angle name="b" degrees="90">1</angle>' }
expectedFailures:
    js:
        ref: "#5483"
        reason: "the content is used, with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "<angle name=\"a\" radians=\"2\">1</angle>"'
            - 'after the load: no warning at "<angle name=\"b\" degrees=\"90\">1</angle>"'
    cells:
        ref: "#5483"
        reason: "no warning at the content that is ignored"
        fails:
            - 'after the load: no warning at "<angle name=\"a\" radians=\"2\">1</angle>"'
            - 'after the load: no warning at "<angle name=\"b\" degrees=\"90\">1</angle>"'
```

```yaml case
name: a fourth point is ignored, with a warning
doenetML: <graph><angle name="a" through="(1,0) (0,0) (0,1) (3,3)"/></graph>
expect:
    renders: { a: { vertex: [0, 0], arc: [0, 90] } }
    diagnostics:
        - { level: warning, marks: 'through="(1,0) (0,0) (0,1) (3,3)"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "through=\"(1,0) (0,0) (0,1) (3,3)\""'
    cells:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "through=\"(1,0) (0,0) (0,1) (3,3)\""'
```

```yaml case
name: a third line is ignored, with a warning, and an extend of the angle reports nothing more
doenetML: |
    <graph>
      <line name="l1" through="(0,0) (1,0)"/><line name="l2" through="(0,0) (0,1)"/><line name="l3" through="(-1,2) (-3,4)"/>
      <angle name="a" betweenLines="$l1 $l2 $l3"/>
    </graph>
    <setup><math extend="$a"/></setup>
expect:
    renders: { a: { vertex: [0, 0], arc: [0, 90] } }
    diagnostics:
        - { level: warning, marks: 'betweenLines="$l1 $l2 $l3"' }
expectedFailures:
    js:
        ref: "#5433"
        reason: "no angle, and an info at the whole tag"
        fails:
            - "after the load: renders a: vertex"
            - "after the load: renders a: arc"
            - 'after the load: no warning at "betweenLines=\"$l1 $l2 $l3\""'
            - 'after the load: unexpected info doenet-i0017 at "<angle name=\"a\" betweenLines=\"$l1 $l2 $l3\"/>"'
    cells:
        ref: "#5433"
        reason: "no angle, and an info at the whole tag"
        fails:
            - "after the load: renders a: vertex"
            - "after the load: renders a: arc"
            - 'after the load: no warning at "betweenLines=\"$l1 $l2 $l3\""'
            - 'after the load: unexpected info doenet-i0017 at "<angle name=\"a\" betweenLines=\"$l1 $l2 $l3\"/>"'
```

```yaml case
name: radians before degrees, a measure before a third point, and lines before points, what isn't used ignored with a warning
doenetML: |
    <graph>
      <line name="l1" through="(0,0) (1,0)"/><line name="l2" through="(0,0) (0,1)"/>
      <angle name="a" radians="pi/2" degrees="45"/>
      <angle name="b" through="(0,1) (0,0) (-1,0)" degrees="60"/>
      <angle name="c" betweenLines="$l1 $l2" through="(1,1) (5,5) (0,1)"/>
      <angle name="d" betweenLines="$l1 $l2" degrees="60"/>
    </graph>
expect:
    renders:
        a: { arc: [0, 90] }
        b: { vertex: [0, 0], arc: [90, 150] }
        c: { vertex: [0, 0], arc: [0, 90] }
        d: { vertex: [0, 0], arc: [0, 60] }
    references:
        - { ref: $a.degrees, value: 90 }
        - { ref: $b.degrees, value: 60 }
        - { ref: $c.degrees, value: 90 }
        - { ref: $d.degrees, value: 60 }
    diagnostics:
        - { level: warning, marks: 'degrees="45"' }
        - { level: warning, marks: 'through="(0,1) (0,0) (-1,0)"' }
        - { level: warning, marks: 'through="(1,1) (5,5) (0,1)"' }
        - { level: warning, marks: 'betweenLines="$l1 $l2"' }
expectedFailures:
    js:
        ref: "#4071, #5434"
        reason: "ignored with no diagnostic, and an angle with a measure is drawn at its three points, or between its two lines"
        fails:
            - "after the load: renders b: arc"
            - "after the load: renders d: arc"
            - 'after the load: no warning at "degrees=\"45\""'
            - 'after the load: no warning at "through=\"(0,1) (0,0) (-1,0)\""'
            - 'after the load: no warning at "through=\"(1,1) (5,5) (0,1)\""'
            - 'after the load: no warning at "betweenLines=\"$l1 $l2\""'
    cells:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "degrees=\"45\""'
            - 'after the load: no warning at "through=\"(0,1) (0,0) (-1,0)\""'
            - 'after the load: no warning at "through=\"(1,1) (5,5) (0,1)\""'
            - 'after the load: no warning at "betweenLines=\"$l1 $l2\""'
```

```yaml case
name: three points or two lines on an extend of an angle written with a measure leave the measure, and place its first side, with a warning at what isn't used
principle: REFERENCES-1.9
doenetML: |
    <graph>
      <line name="l1" through="(0,0) (1,1)"/><line name="l2" through="(0,0) (1,0)"/><angle name="a" radians="pi/3"/><angle name="b">pi/3</angle>
      <angle name="p" extend="$a" through="(1,1) (0,0) (-1,1)"/><angle name="q" extend="$a" betweenLines="$l1 $l2"/><angle name="r" extend="$b" through="(1,0) (0,0) (-1,1)"/>
    </graph>
expect:
    renders: { a: { arc: [0, 60] }, p: { arc: [45, 105] }, q: { arc: [45, 105] }, r: { arc: [0, 60] } }
    references: [{ ref: $p.radians, value: pi/3 }, { ref: $q.radians, value: pi/3 }]
    diagnostics:
        - { level: warning, marks: 'through="(1,1) (0,0) (-1,1)"' }
        - { level: warning, marks: 'betweenLines="$l1 $l2"' }
        - { level: warning, marks: 'through="(1,0) (0,0) (-1,1)"' }
expectedFailures:
    js:
        ref: "#5544"
        reason: "drawn as the points or the lines give it, though its radians stays, with no warning"
        fails:
            - 'renders p: arc'
            - 'renders q: arc'
            - 'renders r: arc'
            - 'no warning at "through=\"(1,1) (0,0) (-1,1)\""'
            - 'no warning at "betweenLines=\"$l1 $l2\""'
            - 'no warning at "through=\"(1,0) (0,0) (-1,1)\""'
    cells:
        ref: "#5544"
        reason: "no warning at what isn't used"
        fails:
            - 'no warning at "through=\"(1,1) (0,0) (-1,1)\""'
            - 'no warning at "betweenLines=\"$l1 $l2\""'
            - 'no warning at "through=\"(1,0) (0,0) (-1,1)\""'
```

```yaml case
name: three points on an extend of a submitted angle leave its measure, in a copy of the extend that a condition shows too
principle: REFERENCES-1.9
doenetML: |
    <setup><angle name="A">pi/3</angle></setup>
    <answer name="ans"><considerAsResponses>$A</considerAsResponses><award><when>true</when></award></answer>
    <graph><angle name="C" extend="$ans.submittedResponse" through="(1,1) (0,0) (-1,1)"/><conditionalContent name="cc" condition="$ans.creditAchieved = 1"><angle name="D" copy="$C"/></conditionalContent></graph>
expect: { diagnostics: [{ level: warning, marks: 'through="(1,1) (0,0) (-1,1)"' }] }
steps:
    - { do: submit, name: ans, expect: { renders: { C: { arc: [45, 105] }, cc.D: { arc: [45, 105] } }, references: [{ ref: $C.radians, value: pi/3 }] } }
expectedFailures:
    js:
        ref: "#5544"
        reason: "drawn as the points give it, with no warning"
        fails:
            - 'no warning at "through=\"(1,1) (0,0) (-1,1)\""'
            - 'after step 1 (submit): renders C: arc'
            - 'after step 1 (submit): renders cc.D: arc'
            - 'after step 1 (submit): $C.radians is'
    cells:
        ref: "#5544"
        reason: "no warning at what isn't used"
        fails:
            - 'no warning at "through=\"(1,1) (0,0) (-1,1)\""'
```

### angle.point-not-a-point: a point that isn't one, or isn't numbers, gives no measure

**Statement.** A point of `through` is a point. One written as a number or an array
(`through="(1,2) 3"`) is an error at `through`, as a polygon's vertex is (polygon.vertex-not-a-point),
and one written as a symbol, or with a coordinate that isn't a number (`(a,2)`, or a pair, `((1,2),1)`), has no diagnostic.
Either way, a measure worked out from it is a blank, and the angle isn't drawn. A measure written is
kept, and the angle still isn't drawn, as it has no first side. An angle is drawn in a plane: a point
written with a third coordinate is taken without it, with a warning at `through`, as a rectangle's
corner is (rectangle.dimensions). One written with a blank coordinate (`(,5)`) has a warning at `through`
(DIAGNOSTICS-2.1), as in every shape (line.point-not-a-point).

```yaml case
name: a point written with a blank coordinate gives no measure, with a warning at through
principle: DIAGNOSTICS-2.1
doenetML: <graph><angle name="a" through="(0,1) (0,0) (,5)"/></graph><p name="p">$a.degrees</p>
expect:
    showsOf: [{ name: p, shows: ＿ }]
    renders: { a: { arc: null } }
    diagnostics: [{ level: warning, marks: 'through="(0,1) (0,0) (,5)"' }]
expectedFailures:
    cells:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'after the load: no warning at "through=\"(0,1) (0,0) (,5)\""'
```

```yaml case
name: a point written as a number or an array is an error at through, and the angle is blank
doenetML: |
    <graph><angle name="a" through="(0,1) (0,0) 3"/></graph>
    <graph><angle name="b" through="(0,1) (0,0) [5,6]"/></graph>
    <p name="p">$a.radians $b.radians</p>
expect:
    shows: "[graph: angle] ⟦⟧ [graph: angle] ⟦⟧ ＿ ＿"
    renders:
        a: { vertex: [0, 0], arc: null }
        b: { vertex: [0, 0], arc: null }
    diagnostics:
        - { level: error, marks: 'through="(0,1) (0,0) 3"' }
        - { level: error, marks: 'through="(0,1) (0,0) [5,6]"' }
expectedFailures:
    js:
        ref: "#4070, #5234"
        reason: "the number is read as the point (3, 0), and the array is two warnings, not an error"
        fails:
            - "after the load: shows"
            - "after the load: renders a: arc"
            - 'after the load: no error at "through=\"(0,1) (0,0) 3\""'
            - 'after the load: no error at "through=\"(0,1) (0,0) [5,6]\""'
            - 'after the load: unexpected warning doenet-i0053 at "through=\"(0,1) (0,0) [5,6]\""'
            - 'after the load: unexpected warning doenet-w0048 at "through=\"(0,1) (0,0) [5,6]\""'
    cells:
        ref: "#5234"
        reason: "an array is read as a point, with no error"
        fails:
            - "after the load: shows"
            - "after the load: renders b: arc"
            - 'after the load: no error at "through=\"(0,1) (0,0) [5,6]\""'
```

```yaml case
name: points that aren't numbers give no measure, with no diagnostic, and a measure written is kept
doenetML: |
    <graph>
      <angle name="a" through="(0,1) (0,0) A"/>
      <angle name="b" through="(sqrt(-4),1) (0,0) (1,0)"/>
      <angle name="c" through="(q,b) (0,0) (1,0)"/>
      <angle name="d" through="(q,b) (0,0)" radians="pi/2"/>
      <angle name="e" through="((1,2),1) (0,0) (1,5)"/>
    </graph>
    <p name="p">$a.radians|$b.radians|$c.radians|$d.radians|$e.radians</p>
expect:
    showsOf: [{ name: p, shows: '＿|＿|＿|\frac{\pi}{2}|＿' }]
    renders:
        a: { arc: null }
        b: { arc: null }
        c: { arc: null }
        e: { arc: null }
        d: { vertex: [0, 0], arc: null }
expectedFailures:
    js:
        ref: "#5852"
        reason: "a warning at the pair"
        fails:
            - 'after the load: unexpected warning doenet-w0048 at "through=\"((1,2),1) (0,0) (1,5)\""'
    cells:
        ref: "#5435"
        reason: "the measure is NaN, not a blank"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a third coordinate is dropped, with a warning
doenetML: <graph><angle name="a" through="(1,0,5) (0,0) (0,1)"/></graph>
expect:
    renders: { a: { vertex: [0, 0], arc: [0, 90] } }
    diagnostics:
        - { level: warning, marks: 'through="(1,0,5) (0,0) (0,1)"' }
expectedFailures:
    js:
        ref: "#4072"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "through=\"(1,0,5) (0,0) (0,1)\""'
```

```yaml case
name: a point of an angle with a coordinate from an input is an info at through at load, and the angle has a measure once it is a number
doenetML: <mathInput name="a"/><graph><angle name="b" through="($a,1) (0,0) (1,0)"/></graph><p name="p">$b.degrees</p>
expect: { showsOf: [{ name: p, shows: ＿ }], diagnostics: [{ level: info, marks: 'through="($a,1) (0,0) (1,0)"' }] }
steps:
    - { do: typeMath, name: a, value: "1", expect: { showsOf: [{ name: p, shows: "45" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "the info goes once the coordinate is a number"
        fails:
            - 'after step 1 (typeMath): no info at "through=\"($a,1) (0,0) (1,0)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"($a,1) (0,0) (1,0)\""'
```

### angle.degenerate: an angle with a side of no length is no angle, with a warning or an info

**Statement.** A point of an angle's side that is where its vertex is gives that side no direction,
so the angle has no measure: it is blank and isn't drawn (VALUES-1.2). It is a warning at `through`
when nothing can change it, and an info there when a reader could separate the points, or could set
them exactly at one place (DIAGNOSTICS-2.9), as for a line through one point twice (line.degenerate).

```yaml case
name: a side's point written where the vertex is makes no angle, with a warning
doenetML: |
    <graph>
      <angle name="a" through="(1,1) (1,1) (2,2)"/>
      <angle name="b" through="(1,1) (0,0) (0,0)"/>
      <angle name="c" through="(1,-1) (0,0) (0,0)"/>
    </graph>
    <p name="p">$a.degrees, $b.radians, $c.degrees</p>
expect:
    showsOf: [{ name: p, shows: "＿, ＿, ＿" }]
    renders:
        a: { arc: null }
        b: { arc: null }
        c: { arc: null }
    diagnostics:
        - { level: warning, marks: 'through="(1,1) (1,1) (2,2)"' }
        - { level: warning, marks: 'through="(1,1) (0,0) (0,0)"' }
        - { level: warning, marks: 'through="(1,-1) (0,0) (0,0)"' }
expectedFailures:
    js:
        ref: "#5455"
        reason: "a measure, one of them drawn, and no diagnostic"
        fails:
            - "after the load: p shows"
            - "after the load: renders c: arc"
            - 'after the load: no warning at "through=\"(1,1) (1,1) (2,2)\""'
            - 'after the load: no warning at "through=\"(1,1) (0,0) (0,0)\""'
            - 'after the load: no warning at "through=\"(1,-1) (0,0) (0,0)\""'
    cells:
        ref: "#5455"
        reason: "a measure, two of them drawn, and no diagnostic"
        fails:
            - "after the load: p shows"
            - "after the load: renders b: arc"
            - "after the load: renders c: arc"
            - 'after the load: no warning at "through=\"(1,1) (1,1) (2,2)\""'
            - 'after the load: no warning at "through=\"(1,1) (0,0) (0,0)\""'
            - 'after the load: no warning at "through=\"(1,-1) (0,0) (0,0)\""'
```

```yaml case
name: a side's point a reader can drag off the vertex, and an angle once it is off, with an info that stays
doenetML: |
    <graph><point name="A">(1,1)</point><angle name="a" through="$A (1,1) (2,1)"/></graph>
    <p name="p">$a.degrees</p>
expect:
    showsOf: [{ name: p, shows: ＿ }]
    renders: { a: { arc: null } }
    diagnostics: [{ level: info, marks: 'through="$A (1,1) (2,1)"' }]
steps:
    - do: drag
      name: A
      to: [1, -1]
      expect:
          showsOf: [{ name: p, shows: "90" }]
          renders: { a: { arc: [270, 0] } }
expectedFailures:
    js:
        ref: "#5455"
        reason: "a measure while the points coincide, and no diagnostic"
        fails:
            - "after the load: p shows"
            - 'no info at "through=\"$A (1,1) (2,1)\""'
    cells:
        ref: "#5455"
        reason: "a measure while the points coincide, and no diagnostic"
        fails:
            - "after the load: p shows"
            - 'no info at "through=\"$A (1,1) (2,1)\""'
```

```yaml case
name: a side's point on a grid, which a reader can set exactly at the vertex, has an info at load, and makes no angle there
principle: DIAGNOSTICS-2.9
doenetML: |
    <graph><point name="A">(3,0)<constrainToGrid/></point><angle name="a" through="$A (0,0) (0,1)"/></graph>
    <p name="p">$a.degrees</p>
expect:
    showsOf: [{ name: p, shows: "90" }]
    diagnostics: [{ level: info, marks: 'through="$A (0,0) (0,1)"' }]
steps:
    - do: drag
      name: A
      to: [0, 0]
      expect:
          showsOf: [{ name: p, shows: ＿ }]
          renders: { a: { arc: null } }
expectedFailures:
    js:
        ref: "#5455"
        reason: "a measure while the points coincide, and no diagnostic"
        fails:
            - 'no info at "through=\"$A (0,0) (0,1)\""'
            - "after step 1 (drag): p shows"
    cells:
        ref: "#5455"
        reason: "a measure while the points coincide, and no diagnostic"
        fails:
            - 'no info at "through=\"$A (0,0) (0,1)\""'
            - "after step 1 (drag): p shows"
```

### angle.empty-attribute: an empty `radians`, `degrees` or `radius` is as if not written; an empty `through` or `betweenLines` lists nothing

**Statement.** An empty `radians`, `degrees` or `radius` is read as not written, with a warning at
it (DIAGNOSTICS-2.8). An empty `through` or `betweenLines` is a list of nothing, a value an angle
takes, with no diagnostic, as for a line (line.empty-attribute): the angle is the one the rest of
what is written makes, and an extend is where its source is (angle.extend). On a copy, an empty
`through` replaces its source's points, as any attribute does (COPIES-1.9).

```yaml case
name: an empty radians, degrees or radius is read as not written, with a warning; an empty through is no points
doenetML: |
    <graph>
      <angle name="a" radians="" degrees="90"/>
      <angle name="b" degrees=""/>
      <angle name="c" radius="" degrees="60"/>
      <angle name="d" through="" degrees="60"/>
    </graph>
expect:
    renders:
        a: { arc: [0, 90] }
        b: { vertex: [0, 0], arc: null }
        c: { arc: [0, 60], radius: 1 }
        d: { arc: [0, 60] }
    diagnostics:
        - { level: warning, marks: 'radians=""' }
        - { level: warning, marks: 'degrees=""' }
        - { level: warning, marks: 'radius=""' }
expectedFailures:
    js:
        ref: "#4169"
        reason: "read as a blank, with no warning"
        fails:
            - "after the load: renders a: arc"
            - "after the load: renders c: radius"
            - 'after the load: no warning at "radians=\"\""'
            - 'after the load: no warning at "degrees=\"\""'
            - 'after the load: no warning at "radius=\"\""'
```

```yaml case
name: an empty through on a copy of an angle made by points leaves it blank
principle: COPIES-1.9
doenetML: |
    <graph><angle name="a" through="(3,2) (2,2) (2,3)"/><angle name="c" copy="$a" through=""/></graph>
    <p name="p">$a.degrees|$c.degrees</p>
expect:
    showsOf: [{ name: p, shows: 90|＿ }]
    renders: { a: { vertex: [2, 2], arc: [0, 90] }, c: { vertex: [0, 0], arc: null } }
    diagnostics: []
```

```yaml case
name: an empty betweenLines is no lines
doenetML: <graph><angle name="a" betweenLines="" degrees="60"/></graph>
expect:
    renders: { a: { vertex: [0, 0], arc: [0, 60] } }
expectedFailures:
    js:
        ref: "#5430"
        reason: "the document doesn't load"
        fails:
            - "does not load: Error: Cannot read properties of undefined (reading 'stateValues')"
```

## Properties

### angle.properties: its measure in radians and in degrees, and its settings

**Statement.** An angle's properties (PROPERTIES-1.1) are its measure, `radians` and `degrees`;
`angle` and `value`, which are `radians` under other names; and its settings, `radius` (1 unless
written), `chooseReflexAngle` (in lowercase), `inDegrees` and `emphasizeRightAngle`, each the
attribute's value (PROPERTIES-2.1). It has no property for the points it is drawn through. Whether its
style is described in words, as an object's is (INHERITANCE-1.14), isn't stated. Where a math is read,
an angle is its measure in radians.

```yaml case
name: the measure's names, and the settings unless written
doenetML: |
    <setup><angle name="a" degrees="180"/></setup><p name="p"><math simplify>2$a</math></p>
expect:
    showsOf: [{ name: p, shows: 2 \pi }]
    references:
        - { ref: $a.radians, value: pi }
        - { ref: $a.angle, value: pi }
        - { ref: $a.value, value: pi }
        - { ref: $a.degrees, value: 180 }
        - { ref: $a.radius, value: 1 }
        - { ref: $a.chooseReflexAngle, value: never }
        - { ref: $a.inDegrees, value: false }
        - { ref: $a.emphasizeRightAngle, value: true }
```

```yaml case
name: the settings as written, and no property for its vertex or its points
doenetML: |
    <setup><angle name="a" through="(1,0) (0,0) (0,1)" radius="2" chooseReflexAngle="Allowed" inDegrees emphasizeRightAngle="false"/></setup>
    <p>$a.vertex</p><p>$a.points</p>
expect:
    shows: ⟦⟧ ⟦⟧
    references:
        - { ref: $a.radius, value: 2 }
        - { ref: $a.chooseReflexAngle, value: allowed }
        - { ref: $a.inDegrees, value: true }
        - { ref: $a.emphasizeRightAngle, value: false }
    diagnostics:
        - { level: error, marks: $a.vertex }
        - { level: error, marks: $a.points }
expectedFailures:
    cells:
        ref: "#5471"
        reason: "its points are numbers, not an error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$a.points"'
```

### angle.change: a change to its measure goes to what the measure is written in

**Statement.** A change to an angle's `radians` or `degrees` (an input bound to one) goes back to
what gives the measure (ATTRIBUTES-2.1, ATTRIBUTES-2.3), in the unit it is written in: 90 typed for
the `degrees` of an angle with `radians="$m"` makes `m` π/2, and it is kept, whether the measure is
written from a reference or as a value. An angle worked out from points or lines takes no change to
its measure: the input snaps back (INTERACTION-2.2), and, as it can never write, has a warning at it,
at load (INTERACTION-1.1). A change to `radius` is kept, and restored on a
reload.

```yaml case
name: degrees and radians typed for an angle written from a reference in either unit change what it is written from
doenetML: |
    <setup><math name="m">1</math><angle name="a" radians="$m"/><math name="n">60</math><angle name="b" degrees="$n"/></setup>
    <mathInput name="ar">$a.radians</mathInput><mathInput name="ad">$a.degrees</mathInput>
    <mathInput name="br">$b.radians</mathInput><mathInput name="bd">$b.degrees</mathInput>
expect:
    references: [{ ref: $m, value: 1 }, { ref: $n, value: 60 }]
    diagnostics:
        - { level: info, marks: 'radians="$m"' }
        - { level: info, marks: 'degrees="$n"' }
steps:
    - { do: typeMath, name: ar, value: "2", expect: { references: [{ ref: $m, value: 2 }] } }
    - { do: typeMath, name: ad, value: "90", expect: { references: [{ ref: $m, value: pi/2 }, { ref: $a.radians, value: pi/2 }] } }
    - { do: typeMath, name: br, value: \pi, expect: { references: [{ ref: $n, value: 180 }] } }
    - { do: typeMath, name: bd, value: "90", expect: { references: [{ ref: $n, value: 90 }, { ref: $b.radians, value: pi/2 }] } }
expectedFailures:
    js:
        ref: "#3949, #5432"
        reason: "a change to the degrees is refused, and no info at load where a reader could cause it"
        fails:
            - 'no info at "radians=\"$m\""'
            - 'no info at "degrees=\"$n\""'
            - "after step 2 (typeMath): $m is"
            - "after step 2 (typeMath): $a.radians is"
            - "after step 4 (typeMath): $n is"
            - "after step 4 (typeMath): $b.radians is"
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radians=\"$m\""'
            - 'no info at "degrees=\"$n\""'
```

```yaml case
name: a button that writes the radians or the degrees of an angle whose content is a reference changes what it is written from
doenetML: |
    <setup><math name="m">1</math><angle name="a">$m</angle></setup>
    <updateValue name="r" target="$a.radians" newValue="2"/><updateValue name="d" target="$a.degrees" newValue="90"/>
expect:
    references: [{ ref: $m, value: 1 }]
steps:
    - { do: click, name: r, expect: { references: [{ ref: $m, value: 2 }] } }
    - { do: click, name: d, expect: { references: [{ ref: $m, value: pi/2 }, { ref: $a.degrees, value: 90 }] } }
expectedFailures:
    js:
        ref: "#5432"
        reason: "a change to the degrees is refused"
        fails:
            - "after step 2 (click): $m is"
            - "after step 2 (click): $a.degrees is"
```

```yaml case
name: a measure typed for an angle its points or its lines measure is refused, and one typed for an angle written with its measure is taken
doenetML: |
    <graph>
      <line name="l1" through="(0,0) (1,0)"/><line name="l2" through="(0,0) (0,1)"/>
      <angle name="t" through="(1,0) (0,0) (0,1)"/><angle name="u" betweenLines="$l1 $l2"/><angle name="w" radians="1"/>
    </graph>
    <mathInput name="td">$t.degrees</mathInput><mathInput name="ur">$u.radians</mathInput><mathInput name="wr">$w.radians</mathInput>
expect:
    references: [{ ref: $t.degrees, value: 90 }, { ref: $u.degrees, value: 90 }]
    diagnostics:
        - { level: warning, marks: '<mathInput name="td">$t.degrees</mathInput>' }
        - { level: warning, marks: '<mathInput name="ur">$u.radians</mathInput>' }
steps:
    - { do: typeMath, name: td, value: "45", expect: { showsOf: [{ name: td, shows: "[90]" }], renders: { t: { arc: [0, 90] } }, references: [{ ref: $t.degrees, value: 90 }] } }
    - { do: typeMath, name: ur, value: "1", expect: { renders: { u: { arc: [0, 90] } }, references: [{ ref: $u.degrees, value: 90 }] } }
    - { do: typeMath, name: wr, value: "2", expect: { references: [{ ref: $w.radians, value: 2 }] } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at an input that can never write"
        fails:
            - 'no warning at "<mathInput name=\"td\">$t.degrees</mathInput>"'
            - 'no warning at "<mathInput name=\"ur\">$u.radians</mathInput>"'
    cells:
        ref: "#3178"
        reason: "no warning at an input that can never write"
        fails:
            - 'no warning at "<mathInput name=\"td\">$t.degrees</mathInput>"'
            - 'no warning at "<mathInput name=\"ur\">$u.radians</mathInput>"'
```

```yaml case
name: a measure typed for an angle written as a value is kept, through a reload
doenetML: |
    <graph><angle name="a" radians="pi/3" radius="2"/><angle name="b" degrees="60"/></graph>
    <mathInput name="ar">$a.radians</mathInput><mathInput name="ad">$a.degrees</mathInput>
    <mathInput name="bd">$b.degrees</mathInput>
expect:
    renders: { a: { arc: [0, 60] }, b: { arc: [0, 60] } }
steps:
    - { do: typeMath, name: ar, value: \pi/2, expect: { renders: { a: { arc: [0, 90] } } } }
    - { do: typeMath, name: ad, value: "45", expect: { renders: { a: { arc: [0, 45] } } } }
    - { do: typeMath, name: bd, value: "30", expect: { renders: { b: { arc: [0, 30] } } } }
    - { do: reload, expect: { renders: { a: { arc: [0, 45] }, b: { arc: [0, 30] } } } }
expectedFailures:
    js:
        ref: "#5432"
        reason: "a change to the degrees is refused"
        fails:
            - "after step 2 (typeMath): renders a: arc"
            - "after step 3 (typeMath): renders b: arc"
            - "after step 4 (reload): renders a: arc"
            - "after step 4 (reload): renders b: arc"
    cells:
        ref: "#5432"
        reason: "a change to a measure written with math, or in degrees, is refused"
        fails:
            - "after step 1 (typeMath): renders a: arc"
            - "after step 2 (typeMath): renders a: arc"
            - "after step 3 (typeMath): renders b: arc"
            - "after step 4 (reload): renders a: arc"
            - "after step 4 (reload): renders b: arc"
```

```yaml case
name: a radius typed for an angle is kept, through a reload
doenetML: |
    <graph><angle name="a" radians="1"/><angle name="b" radius="2" radians="1"/></graph>
    <mathInput name="ra">$a.radius</mathInput><mathInput name="rb">$b.radius</mathInput>
expect:
    renders: { a: { radius: 1 }, b: { radius: 2 } }
steps:
    - { do: typeMath, name: ra, value: "3", expect: { renders: { a: { radius: 3 }, b: { radius: 2 } } } }
    - { do: typeMath, name: rb, value: "4", expect: { renders: { a: { radius: 3 }, b: { radius: 4 } } } }
    - { do: reload, expect: { renders: { a: { radius: 3 }, b: { radius: 4 } } } }
expectedFailures:
    js:
        ref: "#5431"
        reason: "the document doesn't load again"
        fails:
            - "after step 3 (reload): Error: dependencyValues.radius.evaluate_to_constant is not a function"
```

## Shown and drawn

### angle.shown: outside a graph, an angle shows its measure

**Statement.** Outside a graph, an angle is shown as its measure, in radians, or, with `inDegrees`, in
degrees, with a degree sign (`90^\circ`). It has a number's display settings (`displayDigits`,
`displayDecimals`, `displaySmallAsZero`, `padZeros`, `avoidScientificNotation`), which an extend that
writes one replaces, and the others keep (INHERITANCE-1.8): the last one written along a chain of
extends decides between digits and decimals. A measure written with π keeps it.

```yaml case
name: a measure shown in radians or in degrees, at the top level
doenetML: <angle radians="pi/2"/> <angle radians="pi/2" inDegrees/> <angle through="(1,0) (0,0) (1,1)" inDegrees/>
expect: { shows: '\frac{\pi}{2} 90^\circ 45^\circ' }
```

```yaml case
name: a measure shown in degrees in a paragraph, as an input says
doenetML: |
    <booleanInput name="b"/><p name="p"><angle radians="pi/2" inDegrees/>, <angle radians="pi/2" inDegrees="$b"/></p>
expect: { showsOf: [{ name: p, shows: '90^\circ, \frac{\pi}{2}' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: '90^\circ, 90^\circ' }] } }
expectedFailures:
    js:
        ref: "#5436"
        reason: "in a paragraph, the angle shows radians"
        fails:
            - "after the load: p shows"
            - "after step 1 (setBoolean): p shows"
```

```yaml case
name: digits and decimals of a measure, and the last written along a chain of extends decides
principle: INHERITANCE-1.8
doenetML: |
    <p name="p"><angle name="a">1.39372582305929123842034823</angle>|<angle name="g" displayDigits="5" extend="$a"/>|<angle name="c" displayDecimals="6" extend="$a"/>|<angle name="gc" displayDigits="5" extend="$c"/>|<angle displayDecimals="6" extend="$g"/>|<angle displayDecimals="6" extend="$gc"/></p>
    <p name="q"><angle radians="0.000000000007"/>|<angle radians="0.000000000007" avoidScientificNotation/>|<angle radians="1.5" displayDecimals="3" padZeros/></p>
expect:
    showsOf:
        - { name: p, shows: 1.39|1.3937|1.393726|1.3937|1.393726|1.393726 }
        - { name: q, shows: '7 10^{-12}|0.000000000007|1.500' }
```

```yaml case
name: a measure near 0 is shown as 0, unless displaySmallAsZero is false
doenetML: <p><angle radians="0.000000000000001"/>|<angle radians="0.000000000000001" displaySmallAsZero="false"/></p>
expect: { shows: '0|1 10^{-15}' }
```

### angle.radius: `radius` is how large its arc is drawn

**Statement.** `radius` is the radius of the arc an angle is drawn with in a graph, 1 unless written.
It is a math, and may come from a reference. An angle whose radius is blank, isn't a number or isn't
more than 0 has no arc to draw, so it isn't drawn; its measure doesn't depend on it.

```yaml case
name: the radius from an input, which isn't a number, or is one
doenetML: |
    <mathInput name="r"/>
    <graph><angle name="a" radius="$r" degrees="60"/></graph>
    <p name="p">$a.radius, $a.degrees</p>
expect:
    showsOf: [{ name: p, shows: "＿, 60" }]
    renders: { a: { arc: [0, 60], radius: null } }
    diagnostics:
        - { level: info, marks: 'radius="$r"' }
steps:
    - do: typeMath
      name: r
      value: "2"
      expect:
          showsOf: [{ name: p, shows: "2, 60" }]
          renders: { a: { arc: [0, 60], radius: 2 } }
    - do: typeMath
      name: r
      value: "-3"
      expect:
          showsOf: [{ name: p, shows: "-3, 60" }]
          renders: { a: { radius: -3 } }
    - do: typeMath
      name: r
      value: x
      expect:
          showsOf: [{ name: p, shows: "x, 60" }]
          renders: { a: { radius: null } }
    - do: typeMath
      name: r
      value: "4"
      expect:
          renders: { a: { radius: 4 } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$r\""'
    cells:
        ref: "#5180, #5429"
        reason: "no info at load where a reader could cause it, and the angle is drawn with radius 1 when its radius is no positive number"
        fails:
            - "after the load: renders a: radius"
            - 'no info at "radius=\"$r\""'
            - "after step 2 (typeMath): renders a: radius"
            - "after step 3 (typeMath): renders a: radius"
```

### angle.right-angle: a right angle is drawn with a square, unless `emphasizeRightAngle` is false

**Statement.** In a graph, a right angle is drawn with a square in place of its arc.
`emphasizeRightAngle="false"` draws it with an arc, as any other angle. It may come from a reference,
and an input bound to it changes it.

```yaml case
name: a right angle's square, which no other angle has, off as written, from an input, and through an input bound to it
doenetML: |
    <graph>
      <angle name="a" through="(1,0) (0,0) (0,1)"/>
      <angle name="b" through="(0,1) (0,0) (-1,0)" emphasizeRightAngle="false"/>
      <angle name="c" degrees="90" emphasizeRightAngle="$bc"/>
      <angle name="d" degrees="60"/>
    </graph>
    <booleanInput name="ba">$a.emphasizeRightAngle</booleanInput><booleanInput name="bb" bindValueTo="$b.emphasizeRightAngle"/><booleanInput name="bc"/>
expect:
    shows: "[graph: angle, angle, angle, angle] [true] [false] [false]"
    renders:
        a: { square: true }
        b: { square: false }
        c: { square: false }
        d: { square: false }
steps:
    - { do: setBoolean, name: ba, value: false, expect: { renders: { a: { square: false } }, references: [{ ref: $a.emphasizeRightAngle, value: false }] } }
    - { do: setBoolean, name: bb, value: true, expect: { renders: { b: { square: true } } } }
    - { do: setBoolean, name: bc, value: true, expect: { renders: { c: { square: true } } } }
    - { do: reload, expect: { renders: { a: { square: false }, b: { square: true }, c: { square: true } } } }
```

### angle.label: an angle's label, and no `label` attribute

**Statement.** An angle is labeled as every object is (INHERITANCE-1.9), by a `<label>` child, which
isn't part of its measure, or, with `labelIsName`, by its name, with math typeset. It has no `label`
attribute: written, it is an attribute the tag doesn't have (DIAGNOSTICS-2.8). Where its
`labelPosition` places its label is open (#4155).

```yaml case
name: a label child, with math, beside a measure or points, and labelIsName
doenetML: |
    <graph>
      <angle name="a"><label><m>\alpha^2</m></label>pi/3</angle>
      <angle name="b" through="(1,0) (0,0) (0,1)"><label>This is <math>m/2</math></label></angle>
      <angle name="c" labelIsName degrees="60"/>
      <angle name="d" degrees="60"/>
    </graph>
expect:
    renders:
        a: { arc: [0, 60], label: '\(\alpha^2\)', labelHasLatex: true }
        b: { arc: [0, 90], label: 'This is \(\frac{m}{2}\)', labelHasLatex: true }
        c: { label: c, labelHasLatex: false }
        d: { label: "" }
```

```yaml case
name: a label attribute is one an angle doesn't have
doenetML: <graph><angle name="a" label="x" degrees="60"/></graph>
expect:
    shows: "[graph: angle] ⟦⟧"
    renders: { a: { label: "" } }
    diagnostics:
        - { level: error, marks: 'label="x"' }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box"
        fails:
            - "after the load: shows"
```
