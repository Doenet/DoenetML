# `<point>`

What a `<point>` does: where its coordinates come from, what its properties give, how a reader
drags it, and what holds it in place. This is a tag spec ([README](README.md)): each statement has
an id from what it says, `point.coordinates`, and under it the cases that check it, run on the
JavaScript core and the cells core. The statements are grouped under headings that carry no id. What
every graphical object shares (`fixed`, `fixLocation`, `draggable`, a drag passing back through
what the point is written from, a reference, a reload, being drawn in a style) is stated by the
principles, and checked there, with points among their cases; a statement here names the
principle, and its cases check only what is particular to a point.

A result reads as the principle cases do: `shows` is what the document shows, a point outside a
graph showing its coordinates, `(1, 2)`, and a graph the kinds it draws, `[graph: point]` (or
`[graph]`, when a case doesn't check them); `renders` is what a point in a graph is drawn as (its
coordinates, label, style, and whether a reader can drag it); a reference check is what `$ref`
shows, or its exact `value`, written at the end of the document (or inside `at`) without
changing it.

## Coordinates

### point.coordinates: a point's coordinates are one value, a tuple or a vector in brackets, written as its content

**Statement.** A point's coordinates are one value, a tuple or a vector in brackets, written as
its content (or in `coords`, point.attributes). `<point>(1, 2)</point>` is the point (1, 2), and `(1, 2, 3)` a point of
three dimensions. The content may be any math whose value is a tuple or a vector: arithmetic on
points and tuples, a `<vector>`, a reference to a point or a math. A vector in angle brackets,
`⟨5,6⟩` (`\langle 5,6 \rangle` in a `<math format="latex">`), gives the coordinates 5 and 6. The same holds wherever a
tuple is read as a point, a vector or an iterate: `⟨a,b⟩` reads the same as `(a,b)`. A `<math>`
holding `⟨a,b⟩` shows it as a vector. A single value is a point of one dimension. A point with no
coordinates is the origin, (0, 0). A comma outside brackets, as in `<point>1, 2</point>`, is an
error at the point. The keyboard's less-than and greater-than signs aren't brackets, so the comma
in `&lt;1,2&gt;` is outside brackets, and is the same error. An array in square brackets, `[5,6]`, isn't coordinates: it gives a blank
coordinate, with a warning at the point suggesting `(5,6)` (VALUES-2.6). A blank coordinate takes
no drag: dragging the point leaves what the array comes from as it was. A `<point>` written as content gives its
coordinates, as a reference to one does, and a drag of the outer point moves it. A coordinate may
be complex: `sqrt(-1)` is `i`.

```yaml case
name: a tuple as content
doenetML: <point name="P">(1,2)</point>
expect:
    shows: "(1,2)"
```

```yaml case
name: three coordinates
doenetML: <point name="P">(1,2,3)</point>
expect:
    shows: "(1,2,3)"
    references:
        - { ref: $P.numDimensions, value: 3 }
        - { ref: $P.z, value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: three are refused"
        fails:
            - "after the load: shows"
            - "after the load: $P.numDimensions is"
            - "after the load: $P.z is"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\">(1,2,3)</point>"'
```

```yaml case
name: no coordinates is the origin
doenetML: <point name="P"/>
expect:
    shows: "(0,0)"
```

```yaml case
name: one value is a point of one dimension
doenetML: <point name="P">1</point>
expect:
    shows: "1"
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: one is an error, cells-bad-math"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\">1</point>"'
```

```yaml case
name: arithmetic on tuples and points
doenetML: |
    <math name="m" fixed>(6,3)</math>
    <point name="P">(3,4) + 2(1,-1)</point>
    <point name="Q">2$m - 3$P</point>
expect:
    shows: "(6,3) (5,2) (-3,0)"
```

```yaml case
name: a vector, a reference to a point, a reference to a math
doenetML: |
    <math name="m">(4,5)</math>
    <point name="A"><vector>(1,2)</vector></point>
    <point name="B">$A</point>
    <point name="C">$m</point>
expect:
    shows: "(4,5) (1,2) (1,2) (4,5)"
```

```yaml case
name: the midpoint of two points
doenetML: |
    <point name="P">(1,2)</point><point name="Q">(3,-4)</point>
    <point name="M">($P+$Q)/2</point>
expect:
    shows: "(1,2) (3,-4) (2,-1)"
```

```yaml case
name: a reference to another point's coordinates
doenetML: |
    <point name="P1">(5,6)</point>
    <point name="P2">(1, $P1.y)</point>
expect:
    shows: "(5,6) (1,6)"
```

```yaml case
name: a matrix times a point
doenetML: |
    <matrix name="A"><row>3 -1</row><row>1 2</row></matrix>
    <point name="P">(1,2)</point>
    <point name="Q">$A$P</point>
expect:
    references:
        - { ref: $Q, value: "(1,5)" }
expectedFailures:
    cells:
        ref: "#3326"
        reason: "a matrix times a point is (NaN, NaN)"
        fails:
            - "after the load: $Q is"
```

```yaml case
name: a comma outside brackets is an error
doenetML: <point name="P">1, 2</point>
expect:
    diagnostics:
        - { level: error, marks: '<point name="P">1, 2</point>', code: doenet-e0098 }
```

```yaml case
name: an array gives a blank coordinate, with a warning
doenetML: <point name="P">[5,6]</point>
expect:
    shows: "＿"
    diagnostics:
        - { level: warning, marks: '<point name="P">[5,6]</point>', quotes: ["(5, 6)"] }
expectedFailures:
    cells:
        ref: "#3327"
        reason: "the array is read as the coordinates (5, 6), with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<point name=\"P\">[5,6]</point>"'
```

```yaml case
name: a blank coordinate from an array takes no drag
doenetML: <mathInput name="mi" prefill="[5,6]"/><graph><point name="P">$mi</point></graph>
expect:
    shows: "[[5,6]] [graph]"
    diagnostics:
        - { level: info, marks: '<point name="P">$mi</point>', quotes: ["(5, 6)"] }
steps:
    - do: drag
      name: P
      to: [1, 2]
      expect:
          shows: "[[5,6]] [graph]"
          diagnostics:
              - { level: info, marks: '<point name="P">$mi</point>', quotes: ["(5, 6)"] }
    - do: typeMath
      name: mi
      value: (3,4)
      expect:
          shows: "[(3,4)] [graph]"
          renders:
              P: { coords: [3, 4] }
    - do: drag
      name: P
      to: [1, 2]
      expect:
          shows: "[(1,2)] [graph]"
          renders:
              P: { coords: [1, 2] }
expectedFailures:
    cells:
        ref: "#3371"
        reason: "an array from an input is an error at the point, not a blank coordinate with an info, and the drag throws"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<point name=\"P\">$mi</point>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<point name=\"P\">$mi</point>"'
            - "after step 1 (drag): Error: no drag for a <_error>"
```

```yaml case
name: a vector in angle brackets gives its coordinates
doenetML: <point name="P">⟨5,6⟩</point>
expect:
    shows: "(5,6)"
```

```yaml case
name: a point written as content gives its coordinates, and a drag moves it
doenetML: |
    <graph>
      <point name="p1"><point name="p2">(1,2)</point></point>
      <point name="p3"><point extend="$p1" name="p4"/></point>
    </graph>
expect:
    renders:
        p1: { coords: [1, 2] }
        p3: { coords: [1, 2] }
steps:
    - do: drag
      name: p3
      to: [3, 4]
      expect:
          renders:
              p1: { coords: [3, 4] }
              p3: { coords: [3, 4] }
          references:
              - { ref: $p2.coords, value: "(3,4)" }
```

```yaml case
name: a coordinate may be complex, written or typed
doenetML: |
    <graph><point name="C">(sqrt(-1), 1)</point></graph>
    <mathInput name="mi">$C</mathInput>
expect:
    references:
        - { ref: $C.x, value: i }
        - { ref: $C.y, value: 1 }
steps:
    - do: typeMath
      name: mi
      value: (\sqrt{-1}, 2)
      expect:
          references:
              - { ref: $C.x, value: i }
              - { ref: $C.y, value: 2 }
    - do: typeMath
      name: mi
      value: (-1, 2)
      expect:
          references:
              - { ref: $C.x, value: -1 }
              - { ref: $C.y, value: 2 }
expectedFailures:
    cells:
        ref: "#3373"
        reason: "a complex coordinate is NaN, written or typed"
        fails:
            - "after the load: $C.x is"
            - "after step 1 (typeMath): $C.x is"
```

```yaml case
name: a math holding a vector gives a point and a vector their coordinates, and stays a vector
doenetML: |
    <setup><math name="m">⟨1,2⟩</math><math name="n" format="latex">\langle 3,4 \rangle</math></setup>
    <p name="p">$m $n|<point>$m</point> <point>$n</point> <point coords="$m"/> <point>$m + (1,1)</point> <vector>$m</vector></p>
expect: { showsOf: [{ name: p, shows: "\\langle 1, 2 \\rangle \\langle 3, 4 \\rangle|(1, 2) (3, 4) (1, 2) (2, 3) (1, 2)" }] }
expectedFailures:
    cells:
        ref: "#4400"
        reason: "a vector held in a math gives no coordinates"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<point>$m</point>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<point>$n</point>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<point coords=\"$m\"/>"'
            - 'after the load: unexpected error cells-bad-math at "<point>$m + (1,1)</point>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<vector>$m</vector>"'
```

```yaml case
name: less-than and greater-than signs aren't brackets, so a comma between them is an error
doenetML: |
    <graph><point name="P">&lt;1,2&gt;</point><vector name="v">&lt;1,2&gt;</vector></graph><math>&lt;1,2&gt;</math>
expect:
    diagnostics:
        - { level: error, marks: '<point name="P">&lt;1,2&gt;</point>', code: doenet-e0098 }
        - { level: error, marks: '<vector name="v">&lt;1,2&gt;</vector>', code: doenet-e0098 }
        - { level: error, marks: '<math>&lt;1,2&gt;</math>', code: doenet-e0098 }
```

```yaml case
name: a tuple or a vector in angle brackets beside a point in a list, a sort or a shuffle is a point
doenetML: |
    <p name="p"><list><point>(3,4)</point> ⟨1,2⟩</list></p>
    <p name="q"><sort><point>(3,4)</point> (1,2)</sort></p>
    <p name="r"><sort><point>(3,4)</point> ⟨1,2⟩</sort></p>
    <p name="s"><shuffle><point>(3,4)</point> ⟨3,4⟩</shuffle></p>
expect: { showsOf: [{ name: p, shows: "(3, 4), (1, 2)" }, { name: q, shows: "(1, 2), (3, 4)" }, { name: r, shows: "(1, 2), (3, 4)" }, { name: s, shows: "(3, 4), (3, 4)" }] }
expectedFailures:
    js:
        ref: "#4403"
        reason: "in a sort or a shuffle, the vector is read as a math"
        fails:
            - "after the load: r shows"
            - "after the load: s shows"
            - 'after the load: unexpected error doenet-e0076 at "<sort><point>(3,4)</point> ⟨1,2⟩</sort>"'
            - 'after the load: unexpected error doenet-e0076 at "<shuffle><point>(3,4)</point> ⟨3,4⟩</shuffle>"'
    cells:
        ref: "#4389, #4405"
        reason: "the vector is split at its comma in a list, and the text beside a point is refused in a sort or a shuffle"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: r shows"
            - "after the load: s shows"
            - 'after the load: unexpected error cells-bad-math at "<list><point>(3,4)</point> ⟨1,2⟩</list>"'
            - 'after the load: unexpected error cells-unsupported at "<sort><point>(3,4)</point> (1,2)</sort>"'
            - 'after the load: unexpected error cells-unsupported at "<sort><point>(3,4)</point> ⟨1,2⟩</sort>"'
            - 'after the load: unexpected error cells-unsupported at "<shuffle><point>(3,4)</point> ⟨3,4⟩</shuffle>"'
```

### point.attributes: `coords`, `xs`, `x`, `y` and `z` give its coordinates as attributes

**Statement.** `coords="(1, 2)"` gives the whole location as one value, as the content does (point.coordinates), so a comma outside
brackets, `coords="1, 2"`, is an error there too; `xs="1 2"` gives it as a list of coordinates. `x`, `y` and `z` give one coordinate each. A
coordinate nothing gives is 0: `<point x="1"/>` is (1, 0), and `<point z="7" xs="1"/>` is
(1, 0, 7).

```yaml case
name: coords, xs, and x and y
doenetML: |
    <point name="A" coords="(3,4)"/>
    <point name="B" xs="5 6"/>
    <point name="C" x="7" y="8"/>
expect:
    shows: "(3,4) (5,6) (7,8)"
```

```yaml case
name: x alone is a point of two dimensions
doenetML: <point name="A" x="1"/>
expect:
    shows: "(1,0)"
```

```yaml case
name: xs or coords of one value is a point of one dimension
doenetML: |
    <point name="B" xs="1"/>
    <point name="C" coords="1"/>
expect:
    shows: "1 1"
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: one is an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"B\" xs=\"1\"/>"'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"C\" coords=\"1\"/>"'
```

```yaml case
name: z after a shorter xs leaves the coordinates between at 0
doenetML: <point name="A" z="7" xs="1"/>
expect:
    shows: "(1,0,7)"
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: z is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"A\" z=\"7\" xs=\"1\"/>"'
```

```yaml case
name: coordinates from another point's properties
doenetML: |
    <point name="A">(1,2)</point>
    <point name="P" x="$A.y" y="$A.x"/>
expect:
    shows: "(1,2) (2,1)"
```

### point.attribute-order: `x`, `y` and `z` come first, then `coords` or `xs`, then the content

**Statement.** Each coordinate is taken from `x`, `y` or `z` first, then from `coords` or `xs`, then
from the point's content: `<point x="3">(5,6)</point>` is (3, 6), and `<point xs="2 3" x="5"/>`
is (5, 3). Content that the attributes override entirely, as in `<point x="3" y="4">(5,6)</point>`,
`<point coords="(3,4)">(5,6)</point>` or `<point xs="3 4">(5,6)</point>`, isn't used, and gives a
warning at the point (VALUES-2.6). A single value gives only the first coordinate, so `x` alone
overrides it entirely: `<point x="3">5</point>` and `<point x="3"><math>5</math></point>` are the
point of one dimension 3, with the warning.

```yaml case
name: x overrides the content's first coordinate
doenetML: <point name="P" x="3">(5,6)</point>
expect:
    shows: "(3,6)"
```

```yaml case
name: x overrides xs's first coordinate, y coords's second
doenetML: |
    <point name="P" xs="2 3" x="5"/>
    <point name="Q" coords="(1,2)" y="5"/>
expect:
    shows: "(5,3) (1,5)"
```

```yaml case
name: content x and y override entirely isn't used, with a warning
doenetML: <point name="P" x="3" y="4">(5,6)</point>
expect:
    shows: "(3,4)"
    diagnostics:
        - { level: warning, marks: '<point name="P" x="3" y="4">(5,6)</point>', code: doenet-w0202 }
```

```yaml case
name: content coords overrides isn't used, with a warning
doenetML: <point name="P" coords="(3,4)">(5,6)</point>
expect:
    shows: "(3,4)"
    diagnostics:
        - { level: warning, marks: '<point name="P" coords="(3,4)">(5,6)</point>', code: doenet-w0202 }
```

```yaml case
name: a single value x overrides entirely isn't used, with a warning
doenetML: <point name="P" x="3">5</point>
expect:
    shows: "3"
    diagnostics:
        - { level: warning, marks: '<point name="P" x="3">5</point>' }
expectedFailures:
    cells:
        ref: "#2989, #3370"
        reason: "a point has two coordinates: one is an error, cells-bad-math"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<point name=\"P\" x=\"3\">5</point>"'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\" x=\"3\">5</point>"'
```

```yaml case
name: content xs overrides isn't used, with a warning
doenetML: <point name="P" xs="3 4">(5,6)</point>
expect:
    shows: "(3,4)"
    diagnostics:
        - { level: warning, marks: '<point name="P" xs="3 4">(5,6)</point>' }
```

```yaml case
name: a math tag x overrides entirely isn't used, with a warning
doenetML: <point name="P" x="3"><math>5</math></point>
expect:
    shows: "3"
    diagnostics:
        - { level: warning, marks: '<point name="P" x="3"><math>5</math></point>' }
expectedFailures:
    cells:
        ref: "#2989, #3370"
        reason: "a point has two coordinates: one is an error, cells-bad-math"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<point name=\"P\" x=\"3\"><math>5</math></point>"'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\" x=\"3\"><math>5</math></point>"'
```

### point.properties: its coordinates are its properties, and an index selects one

**Statement.** `$P.x`, `$P.y` and `$P.z` are its coordinates; `$P.xs` is the list of them,
`$P.coords` the point's value, and `$P.numDimensions` how many it has. An index selects a
coordinate: `$P[2]` and `$P.xs[2]` are its second. A coordinate's value is exact: a display
setting rounds what it shows, not what it is. A point shows its coordinates as a math does, with the same display
settings: `avoidScientificNotation` shows `7 10^{-12}` in full.

The names `$P.x1`, `$P.x2`, `$P.x3` are not part of this statement: they are entry names,
deprecated in favor of the index form, as PROPERTIES-1.5 states.

```yaml case
name: the coordinates as properties
doenetML: <point name="P">(2,3)</point>
expect:
    references:
        - { ref: $P.x, value: 2 }
        - { ref: $P.y, value: 3 }
        - { ref: $P.coords, value: "(2,3)" }
        - { ref: $P, value: "(2,3)" }
```

```yaml case
name: the third coordinate of a point of three dimensions
doenetML: <point name="P">(1,2,3)</point>
expect:
    references:
        - { ref: $P.z, value: 3 }
        - { ref: "$P[3]", value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: three are refused"
        fails:
            - "after the load: $P.z is"
            - "after the load: $P[3] is"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\">(1,2,3)</point>"'
```

```yaml case
name: xs is the list of its coordinates
doenetML: |
    <point name="P">(2,3)</point>
    <p name="xs">$P.xs</p>
expect:
    shows: "(2,3) 2, 3"
    showsOf:
        - { name: xs, shows: "2, 3" }
    references:
        - { ref: "$P.xs[1]", value: 2 }
        - { ref: "$P.xs[2]", value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has no xs property: an error box"
        fails:
            - "after the load: shows"
            - "after the load: xs shows"
            - "after the load: $P.xs[1] is"
            - "after the load: $P.xs[2] is"
            - 'after the load: unexpected error cells-unknown-prop at "$P.xs"'
```

```yaml case
name: numDimensions counts its coordinates
doenetML: |
    <point name="P">(2,3)</point>
    <point name="Q" x="1"/>
expect:
    references:
        - { ref: $P.numDimensions, value: 2 }
        - { ref: $Q.numDimensions, value: 2 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has no numDimensions property: an error box"
        fails:
            - "after the load: $P.numDimensions is"
            - "after the load: $Q.numDimensions is"
```

```yaml case
name: numDimensions of points of one and three dimensions
doenetML: |
    <point name="A">1</point>
    <point name="B" xs="1"/>
    <point name="C">(1,2,3)</point>
expect:
    references:
        - { ref: $A.numDimensions, value: 1 }
        - { ref: $B.numDimensions, value: 1 }
        - { ref: $C.numDimensions, value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates, and no numDimensions property"
        fails:
            - "after the load: $A.numDimensions is"
            - "after the load: $B.numDimensions is"
            - "after the load: $C.numDimensions is"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"A\">1</point>"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"B\" xs=\"1\"/>"'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"C\">(1,2,3)</point>"'
```

```yaml case
name: an index selects a coordinate
doenetML: <point name="P">(2,3)</point>
expect:
    references:
        - { ref: "$P[1]", value: 2 }
        - { ref: "$P[2]", value: 3 }
```

```yaml case
name: a coordinate's value isn't rounded as it is shown
doenetML: <point name="P" displayDigits="2">(32.252609, 0.0672854)</point>
expect:
    shows: "(32,0.067)"
    references:
        - { ref: $P.x, value: 32.252609 }
        - { ref: $P.y, value: 0.0672854 }
```

```yaml case
name: avoidScientificNotation shows a coordinate in full
doenetML: |
    <point name="p1" x="0.000000000007" y="2000000000000000000000"/>
    <point name="p2" x="0.000000000007" y="2000000000000000000000" avoidScientificNotation/>
expect:
    shows: "(7 10^{-12},2 10^{21}) (0.000000000007,2000000000000000000000)"
```

## Dragging

### point.drag: a reader drags a point; the drag lands where the point's coordinates come from

**Statement.** A point in a graph can be dragged: a drag asks for the coordinates the point was
dropped at. Where that lands is what every change does, stated by the principles and checked
there: each coordinate passes the change back to what it is written from (INTERACTION-1.2), a
formula runs backward in the common cases (INTERACTION-1.3), and one that doesn't keeps its
coordinate (INTERACTION-2.2).

```yaml case
name: a dragged point is where it is dropped
doenetML: <graph><point name="P">(1,2)</point></graph>
expect:
    shows: "[graph: point]"
    references:
        - { ref: $P, value: "(1,2)" }
    renders:
        P: { coords: [1, 2] }
steps:
    - do: drag
      name: P
      to: [3, -4]
      expect:
          references:
              - { ref: $P.x, value: 3 }
              - { ref: $P.y, value: -4 }
          renders:
              P: { coords: [3, -4], movable: true }
```

### point.drag-keeps-dimension: a drag never changes a point's dimension, and keeps a coordinate it doesn't move

**Statement.** A drag keeps a point's dimension and a coordinate it doesn't move, as every change
does (INTERACTION-1.6): a point of three dimensions dragged in a graph keeps its `z`. The case is
under INTERACTION-1.6.

### point.drag-saved: a dragged point is saved where it was dragged, constraints included

**Statement.** A reload restores a dragged point where the drag left it, after its constraints,
as it restores everything the reader did (SAVING-2.1). The case is under SAVING-2.1.

### point.drag-constrained: a drag writes the constrained drop point, which the constraints apply to again

**Statement.** A drag writes the point it was dropped at, with the constraints applied, as the
point's coordinates. The point then shows those coordinates with the constraints applied again, as
it always shows its coordinates (point.constraints). When the constraints work together, applying
them a second time changes nothing, so the drag rests where the constraints put the drop point:
for one constraint, and for several that work together, such as a grid and then a line through
its points. When they don't, such as two grids with different offsets, the second application can
move the point again, so it comes to rest farther from the drop point than the constraints alone
would put it. A write that reaches a constrained point through another point, a drag of a
point written from it or of one it is written from, is constrained the same way.

**Why.** Writing what the constraints show, rather than what was dropped, is how every value that
snaps runs backward (INTERACTION-2.3). Decided in cells ADR 0080.

```yaml case
name: two grids that don't work together move a drag twice
doenetML: |
    <graph>
      <point name="P" xs="1 3.1">
        <constrainToGrid dx="2" dy="2"/>
        <constrainToGrid dx="2" dy="2" xOffset="1" yOffset="1"/>
      </point>
    </graph>
expect:
    references:
        - { ref: $P.coords, value: "(3,5)" }
steps:
    - do: drag
      name: P
      to: [3, 2.9]
      expect:
          references:
              - { ref: $P.coords, value: "(7,5)" }
    - do: drag
      name: P
      to: [0.2, 0.2]
      expect:
          references:
              - { ref: $P.coords, value: "(3,3)" }
```

```yaml case
name: a write reaching a constrained point through another point is constrained
doenetML: |
    <graph>
      <point name="original">(1.2,3.6)</point>
      <point name="constrained" x="$(original.x)+1" y="$(original.y)+1"><constrainToGrid/></point>
      <point name="follower">($constrained.x+1, $constrained.y+1)</point>
    </graph>
expect:
    renders:
        original: { coords: [1.2, 3.6] }
        constrained: { coords: [2, 5] }
        follower: { coords: [3, 6] }
steps:
    - do: drag
      name: constrained
      to: [-3.4, 6.7]
      expect:
          renders:
              original: { coords: [-4, 6] }
              constrained: { coords: [-3, 7] }
              follower: { coords: [-2, 8] }
    - do: drag
      name: follower
      to: [5.3, -2.2]
      expect:
          renders:
              original: { coords: [3, -4] }
              constrained: { coords: [4, -3] }
              follower: { coords: [5, -2] }
```

### point.fixed: `draggable`, `fixed` and `fixLocation` hold a point as they hold every graphical object

**Statement.** `draggable="false"` refuses the reader's drag (INHERITANCE-1.3), `fixLocation`
any change of where it is (INHERITANCE-1.2), `fixed` any change at all (INHERITANCE-1.1), and a
point any of them holds is drawn as one the reader can't drag. Each is a property of the point too,
as every attribute is (PROPERTIES-2.1). The cases, on points, are under those principles.

## Constraints and attraction

### point.constraints: a constraint written in a point holds it where the constraint says

**Statement.** A point takes constraints as children: `<constrainToGrid/>`, `<constrainTo>` an
object (a line, a point, a segment, a circle, a function's graph, the sides of a polygon or a
polyline), `<constrainToGraph/>`,
`<constrainToInterior>` an object that has an inside (a polygon, a circle). The point shows its
coordinates as the constraints put them, and `$P.constraintUsed` is `true`. `<constrainTo>` puts
the point at the nearest point of the object, and with several objects in it, the nearest of them.
`<constrainToInterior>` leaves a point inside the object where it is, and puts one outside at the
nearest point of the object's edge. `<constrainToGraph/>` holds the point inside the graph's
bounds, a `buffer` (0.01 by default) of the graph's width or height in from each edge: in a graph
from -10 to 10, no farther right than 9.8. Several constraints apply in the order written, each to
where the one before put the point. A constraint's attributes may come from other values, and when they change the point
moves at once. When the object a point is constrained to moves, the constraint applies again to the
point's own coordinates, where it was written or where a drag last left it (point.drag-constrained),
not to where it was drawn before the object moved. A grid's coordinate with a blank spacing or
offset isn't constrained. A constraint made for two dimensions leaves a point of one where it is.
Where a drag of a constrained point comes to rest is point.drag-constrained; a value an action or an
input writes to the point is constrained the same way.

A constraint's object is a reference to one, or one written inside the constraint, which is its
object and isn't drawn. The nearest point is measured in the graph's coordinates, or, with
`relativeToGraphScales`, in the graph's scales: each coordinate's distance as a fraction of the
range its axis shows. `<constraintUnion>` holds several constraints, and puts the point at the
nearest of the places they would put it. `<constrainToAngles>` turns the point about its `center`
(the origin unless written) to the nearest of its angles, keeping its distance from it. The angles
are a list, in radians (LISTS-1.6); with no angle that is a number, or a center with a coordinate
that isn't one, it leaves the point where it is, as it does a point of three dimensions.

A constraint in a `<group>` in the point constrains it, and one in a `<conditionalContent>` does
while its case is shown (PLACEMENT-1.1, PLACEMENT-1.2); so do objects in a group or a case in the
constraint. One with no object it can use, as written (`<constrainTo/>`, or one holding a number),
can never act: it is an error at the constraint, and the point is drawn without it (DIAGNOSTICS-2.1,
DIAGNOSTICS-2.5), as decided on #3250. One that a value leaves with no object for now (a `<repeat>` with no items yet)
doesn't constrain until it has one, with an info at the constraint meanwhile (DIAGNOSTICS-2.2).
A constraint in a list of points constrains each of them; anywhere else outside a point it does
nothing, with a warning at the tag it is in (DIAGNOSTICS-2.1).

```yaml case
name: constrained to a grid
doenetML: <graph><point name="P" xs="1.2 3.6"><constrainToGrid/></point></graph>
expect:
    shows: "[graph: point]"
    renders:
        P: { coords: [1, 4] }
steps:
    - do: drag
      name: P
      to: [-2.4, 0.4]
      expect:
          renders:
              P: { coords: [-2, 0] }
```

```yaml case
name: constraintUsed says a constraint applied
principle: point.attraction
doenetML: |
    <graph>
      <point name="P" xs="1.2 3.6"><constrainToGrid/></point>
      <point name="Q" xs="-7.1 8.9"><attractToGrid/></point>
      <point name="R" xs="1 2"/>
    </graph>
expect:
    references:
        - { ref: $P.constraintUsed, value: true }
        - { ref: $Q.constraintUsed, value: true }
        - { ref: $R.constraintUsed, value: false }
steps:
    - do: drag
      name: Q
      to: [1.5, 3.9]
      expect:
          references:
              - { ref: $Q.constraintUsed, value: false }
expectedFailures:
    cells:
        ref: "#3320"
        reason: "constraintUsed reads as a number, 1 or 0"
        fails:
            - "after the load: $P.constraintUsed is"
            - "after the load: $Q.constraintUsed is"
            - "after the load: $R.constraintUsed is"
            - "after step 1 (drag): $Q.constraintUsed is"
```

```yaml case
name: a grid with a spacing and an offset
doenetML: <graph><point name="P" xs="1.2 3.6"><constrainToGrid dx="2" dy="3" xOffset="1" yOffset="1"/></point></graph>
expect:
    renders:
        P: { coords: [1, 4] }
steps:
    - do: drag
      name: P
      to: [2.4, -1.6]
      expect:
          renders:
              P: { coords: [3, -2] }
```

```yaml case
name: constrained to a line
doenetML: |
    <graph>
      <line name="l" through="(0,2) (2,0)"/>
      <point name="A" xs="-1 -5"><constrainTo>$l</constrainTo></point>
    </graph>
expect:
    shows: "[graph: line, point]"
    renders:
        A: { coords: [3, -1] }
steps:
    - do: drag
      name: A
      to: [0, 0]
      expect:
          renders:
              A: { coords: [1, 1] }
```

```yaml case
name: constrained to a point
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="P" xs="5 5"><constrainTo>$A</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [1, 2] }
steps:
    - do: drag
      name: P
      to: [7, 7]
      expect:
          renders:
              A: { coords: [1, 2] }
              P: { coords: [1, 2] }
    - do: drag
      name: A
      to: [3, 3]
      expect:
          renders:
              A: { coords: [3, 3] }
              P: { coords: [3, 3] }
```

```yaml case
name: constrained to a segment, and following it when it moves
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="(0,0) (4,0)"/>
      <point name="P" xs="2 3"><constrainTo>$s</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [2, 0] }
steps:
    - do: drag
      name: P
      to: [6, 1]
      expect:
          renders:
              P: { coords: [4, 0] }
    - do: drag
      name: s
      part: 2
      to: [0, 4]
      expect:
          renders:
              P: { coords: [0, 0] }
    - do: drag
      name: s
      to: [[-1, 1], [-1, 5]]
      expect:
          renders:
              P: { coords: [-1, 1] }
```

```yaml case
name: constrained to a circle
doenetML: |
    <graph>
      <circle name="c" center="(0,0)" radius="2"/>
      <point name="P" xs="4 0"><constrainTo>$c</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [2, 0] }
steps:
    - do: drag
      name: P
      to: [0, -5]
      expect:
          renders:
              P: { coords: [0, -2] }
```

```yaml case
name: constrained to the interior of a circle, and following the circle when it moves
doenetML: |
    <graph>
      <circle name="c" center="(0,0)" radius="2" filled/>
      <point name="P" xs="4 0"><constrainToInterior>$c</constrainToInterior></point>
      <point name="Q" xs="0 5"><constrainTo>$c</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [2, 0] }
        Q: { coords: [0, 2] }
steps:
    - do: drag
      name: P
      to: [1, 1]
      expect:
          renders:
              P: { coords: [1, 1] }
    - do: drag
      name: P
      to: [0, -5]
      expect:
          renders:
              P: { coords: [0, -2] }
    - do: drag
      name: c
      to: [0, 4]
      expect:
          renders:
              P: { coords: [0, 2] }
              Q: { coords: [0, 6] }
```

```yaml case
name: constrained to the interior of a polygon
doenetML: |
    <graph>
      <polygon name="sq" vertices="(0,0) (2,0) (2,2) (0,2)"/>
      <point name="P" xs="3 1"><constrainToInterior>$sq</constrainToInterior></point>
    </graph>
expect:
    renders:
        P: { coords: [2, 1] }
steps:
    - do: drag
      name: P
      to: [1, 1.5]
      expect:
          renders:
              P: { coords: [1, 1.5] }
    - do: drag
      name: P
      to: [1, 5]
      expect:
          renders:
              P: { coords: [1, 2] }
    - do: drag
      name: sq
      to: [[0, -2], [2, -2], [2, 0], [0, 0]]
      expect:
          renders:
              P: { coords: [1, 0] }
    - do: drag
      name: sq
      part: 3
      to: [2, 6]
      expect:
          renders:
              P: { coords: [1, 2] }
    - do: drag
      name: P
      to: [3, -3]
      expect:
          renders:
              P: { coords: [2, -2] }
```

```yaml case
name: constrained to the sides of a polygon or a polyline, and following the polygon when it moves
doenetML: |
    <graph>
      <polygon name="pg" vertices="(0,0) (4,0) (4,4)"/>
      <polyline name="pl" vertices="(0,0) (4,0) (4,4)"/>
      <point name="P" xs="1 2"><constrainTo>$pg</constrainTo></point>
      <point name="Q" xs="1 2"><constrainTo>$pl</constrainTo></point>
      <triangle name="t" vertices="(0,0) (6,0) (0,6)"/>
      <point name="R" xs="10 10"><constrainTo>$t</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [1.5, 1.5] }
        Q: { coords: [1, 0] }
        R: { coords: [3, 3] }
steps:
    - do: drag
      name: P
      to: [5, 6]
      expect:
          renders:
              P: { coords: [4, 4] }
    - do: drag
      name: P
      to: [2, -3]
      expect:
          renders:
              P: { coords: [2, 0] }
    - do: drag
      name: pg
      to: [[0, 1], [4, 1], [4, 5]]
      expect:
          renders:
              P: { coords: [2, 1] }
    - do: drag
      name: pg
      part: 1
      to: [0, -3]
      expect:
          renders:
              P: { coords: [1.6, 0.2] }
    - do: drag
      name: R
      to: [-3, 8]
      expect:
          renders:
              R: { coords: [0, 6] }
    - do: drag
      name: R
      to: [8, 4]
      expect:
          renders:
              R: { coords: [5, 1] }
    - do: drag
      name: R
      to: [1, 3]
      expect:
          renders:
              R: { coords: [0, 3] }
    - do: drag
      name: R
      to: [-5, 4]
      expect:
          renders:
              R: { coords: [0, 4] }
    - do: drag
      name: R
      to: [-7, -3]
      expect:
          renders:
              R: { coords: [0, 0] }
    - do: drag
      name: R
      to: [8, -8]
      expect:
          renders:
              R: { coords: [6, 0] }
    - do: drag
      name: R
      to: [1.5, 3.5]
      expect:
          renders:
              R: { coords: [2, 4] }
    - do: drag
      name: Q
      to: [3, 2.5]
      expect:
          renders:
              Q: { coords: [4, 2.5] }
    - do: drag
      name: Q
      to: [-1, 0.5]
      expect:
          renders:
              Q: { coords: [0, 0] }
    - do: drag
      name: Q
      to: [5, 6]
      expect:
          renders:
              Q: { coords: [4, 4] }
    - do: drag
      name: pl
      to: [[-1, 0], [3, 0], [3, 4]]
      expect:
          renders:
              Q: { coords: [3, 4] }
    - do: drag
      name: pl
      part: 3
      to: [3, 2]
      expect:
          renders:
              Q: { coords: [3, 2] }
```

```yaml case
name: a grid, then a line, in the order written
doenetML: |
    <graph>
      <line name="l" equation="y=0" fixed/>
      <point name="P" x="-1.5" y="7.9"><constrainToGrid/><constrainTo>$l</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [-1, 0] }
steps:
    - do: drag
      name: P
      to: [8.5, -6.2]
      expect:
          renders:
              P: { coords: [9, 0] }
```

```yaml case
name: constrained to a function's graph
doenetML: |
    <graph>
      <function name="f">x^2 - 2x</function>
      <point name="P" x="2" y="5"><constrainTo>$f</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [2, 0] }
steps:
    - do: drag
      name: P
      to: [1, 7]
      expect:
          renders:
              P: { coords: [1, -1] }
```

```yaml case
name: the nearest of several objects
doenetML: |
    <graph>
      <line name="l1">y = x + 7</line>
      <line name="l2">y = x - 3</line>
      <point name="P" xs="3 2"><constrainTo>$l1 $l2</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [4, 1] }
steps:
    - do: drag
      name: P
      to: [-5, 3]
      expect:
          renders:
              P: { coords: [-4.5, 2.5] }
```

```yaml case
name: held inside its graph
doenetML: <graph><point name="A" x="1" y="2"><constrainToGraph/></point></graph>
expect:
    renders:
        A: { coords: [1, 2] }
steps:
    - do: drag
      name: A
      to: [105, 3]
      expect:
          references:
              - { ref: $A.x, value: 9.8 }
              - { ref: $A.y, value: 3 }
```

```yaml case
name: a grid's spacing and offsets from inputs; a coordinate with a blank one isn't constrained
doenetML: |
    <mathInput name="dx"/><mathInput name="dy"/><mathInput name="xo"/><mathInput name="yo"/>
    <graph>
      <point name="P" xs="2.2 4.6"><constrainToGrid dx="$dx" dy="$dy" xOffset="$xo" yOffset="$yo"/></point>
    </graph>
expect:
    renders:
        P: { coords: [2.2, 4.6] }
steps:
    - do: typeMath
      name: dx
      value: "1"
      expect:
          renders:
              P: { coords: [2.2, 4.6] }
    - do: typeMath
      name: dy
      value: "1"
      expect:
          renders:
              P: { coords: [2.2, 4.6] }
    - do: typeMath
      name: xo
      value: "0"
      expect:
          renders:
              P: { coords: [2, 4.6] }
    - do: typeMath
      name: yo
      value: "0"
      expect:
          renders:
              P: { coords: [2, 5] }
    - do: typeMath
      name: dx
      value: "3"
      expect:
          renders:
              P: { coords: [3, 5] }
    - do: typeMath
      name: xo
      value: "1"
      expect:
          renders:
              P: { coords: [1, 5] }
    - do: typeMath
      name: dy
      value: "0.5"
      expect:
          renders:
              P: { coords: [1, 4.5] }
    - do: drag
      name: P
      to: [5.3, -2.2]
      expect:
          renders:
              P: { coords: [4, -2] }
```

```yaml case
name: a point constrained to a line moves when the line does
doenetML: |
    <graph>
      <point name="P1">(0,2)</point>
      <point name="P2">(2,0)</point>
      <line name="l" through="$P1 $P2"/>
      <point name="A" xs="-1 -5"><constrainTo>$l</constrainTo></point>
    </graph>
expect:
    renders:
        A: { coords: [3, -1] }
steps:
    - do: drag
      name: P1
      to: [3, 1]
      expect:
          renders:
              A: { coords: [-2, -4] }
    - do: drag
      name: A
      to: [9, -3]
      expect:
          renders:
              A: { coords: [4, 2] }
```

```yaml case
name: the nearest of lines and points
doenetML: |
    <graph>
      <line name="l1">y = x + 7</line>
      <point name="Q">(4,-6)</point>
      <point name="P" xs="3 2"><constrainTo>$l1 $Q</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [-1, 6] }
steps:
    - do: drag
      name: P
      to: [4.2, -5.5]
      expect:
          renders:
              P: { coords: [4, -6] }
    - do: drag
      name: P
      to: [-5, 3]
      expect:
          renders:
              P: { coords: [-4.5, 2.5] }
```

```yaml case
name: the nearest of hidden lines and the points of a repeat
doenetML: |
    <graph>
      <line name="l1" hide>y = x + 7</line>
      <line name="l2" hide>y = x - 3</line>
      <setup><sequence name="s" from="-10" to="10"/></setup>
      <repeat name="r" for="$s" valueName="n"><point hide>($n,$n+2)</point></repeat>
      <point name="P" xs="3 2"><constrainTo>$l1 $l2 $r</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [4, 1] }
steps:
    - do: drag
      name: P
      to: [9, -5]
      expect:
          renders:
              P: { coords: [3.5, 0.5] }
    - do: drag
      name: P
      to: [3.4, 5.5]
      expect:
          renders:
              P: { coords: [3, 5] }
    - do: drag
      name: P
      to: [-9, 8]
      expect:
          renders:
              P: { coords: [-4, 3] }
expectedFailures:
    cells:
        ref: "#3380, #2982"
        reason: "a <repeat> in <constrainTo> is refused, so the point is an error, and hide on a <line> is unsupported"
        fails:
            - "after the load: renders P: it is not drawn"
            - 'after the load: unexpected error cells-unsupported-attribute at "<line name=\"l1\" hide>'
            - 'after the load: unexpected error cells-unsupported-attribute at "<line name=\"l2\" hide>'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\" xs=\"3 2\">'
            - "after step 1 (drag): Error: no drag for a <_error>"
```

```yaml case
name: a point of one dimension keeps its coordinate under a constraint made for two
doenetML: |
    <graph>
      <point name="P1" xs="1"><constrainTo><function>x^2</function></constrainTo></point>
      <point name="P2" xs="4"><constrainTo><line>y=2x</line></constrainTo></point>
    </graph>
expect:
    references:
        - { ref: $P1.coords, value: "1" }
        - { ref: $P2.coords, value: "4" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "only points of two dimensions"
        fails:
            - "after the load: $P1.coords is"
            - "after the load: $P2.coords is"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P1\" xs=\"1\"><constrainTo><function>x^2</function></constrainTo></point>"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P2\" xs=\"4\"><constrainTo><line>y=2x</line></constrainTo></point>"'
```

```yaml case
name: an object written in the constraint is its object, and isn't drawn
doenetML: |
    <graph>
        <point name="P">(3,4)<constrainTo><line through="(0,0) (1,0)"/></constrainTo></point>
        <point name="Q">(1.3,5)<attractTo><line through="(1,0) (1,1)"/></attractTo></point>
        <point name="R">(6,1)<constrainToInterior><circle center="(0,1)" radius="2"/></constrainToInterior></point>
    </graph>
expect:
    shows: "[graph: point, point, point]"
    renders:
        P: { coords: [3, 0] }
        Q: { coords: [1, 5] }
        R: { coords: [2, 1] }
steps:
    - do: drag
      name: P
      to: [-2, 7]
      expect:
          renders:
              P: { coords: [-2, 0] }
expectedFailures:
    cells:
        ref: "#3981"
        reason: "a constraint whose object isn't a reference removes its point"
        fails:
            - "after the load: shows"
            - "after the load: renders P: it is"
            - "after the load: renders Q: it is"
            - "after the load: renders R: it is"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"Q\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"R\"'
            - "after step 1 (drag): Error"
```

```yaml case
name: objects in a group in the constraint, and in a case, which applies while its case is shown
principle: PLACEMENT-1.2
doenetML: |
    <graph>
        <line name="l" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/>
        <point name="P">(1.2,2.9)<constrainTo><group>$l</group></constrainTo></point>
        <point name="Q">(1.2,2.9)<constrainTo><conditionalContent><case condition="$b">$l</case><else>$k</else></conditionalContent></constrainTo></point>
    </graph>
    <booleanInput name="b"/>
expect:
    renders:
        P: { coords: [1.2, 0] }
        Q: { coords: [0, 2.9] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          renders:
              Q: { coords: [1.2, 0] }
expectedFailures:
    cells:
        ref: "#3981"
        reason: "a constraint whose object isn't a reference removes its point"
        fails:
            - "after the load: renders P: it is"
            - "after the load: renders Q: it is"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"Q\"'
            - "after step 1 (setBoolean): renders Q: it is"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<point name=\"P\"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<point name=\"Q\"'
```

```yaml case
name: a constraint in a group applies
principle: PLACEMENT-1.2
doenetML: <graph><point name="P">(1.2,2.9)<group><constrainToGrid/></group></point></graph>
expect:
    renders:
        P: { coords: [1, 3] }
steps:
    - do: drag
      name: P
      to: [-2.4, 7.1]
      expect:
          renders:
              P: { coords: [-2, 7] }
expectedFailures:
    js:
        ref: "#4239"
        reason: "the constraint is ignored, with a warning at it"
        fails:
            - "after the load: renders P: coords"
            - 'after the load: unexpected warning doenet-w0107 at "<constrainToGrid/>"'
            - "after step 1 (drag): renders P: coords"
            - 'after step 1 (drag): unexpected warning doenet-w0107 at "<constrainToGrid/>"'
    cells:
        ref: "#4239"
        reason: "the point is an error, and isn't drawn"
        fails:
            - "after the load: renders P: it is"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\"'
            - "after step 1 (drag): Error"
```

```yaml case
name: a constraint in a case applies while its case is shown
principle: PLACEMENT-1.1
doenetML: |
    <graph><point name="P">(1.2,2.9)<conditionalContent><case condition="$b"><constrainToGrid/></case></conditionalContent></point></graph>
    <booleanInput name="b"/>
expect:
    renders:
        P: { coords: [1.2, 2.9] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          renders:
              P: { coords: [1, 3] }
    - do: setBoolean
      name: b
      value: false
      expect:
          renders:
              P: { coords: [1.2, 2.9] }
expectedFailures:
    js:
        ref: "#4239"
        reason: "the constraint is ignored"
        fails:
            - "after step 1 (setBoolean): renders P: coords"
    cells:
        ref: "#4239"
        reason: "the point is an error, and isn't drawn"
        fails:
            - "after the load: renders P: it is"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\"'
            - "after step 1 (setBoolean): renders P: it is"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<point name=\"P\"'
            - "after step 2 (setBoolean): renders P: it is"
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<point name=\"P\"'
```

```yaml case
name: with relativeToGraphScales, the nearest point is the nearest in the graph's scales
doenetML: |
    <graph name="g" yMin="-100" yMax="100">
        <line name="l" through="(0,0) (1,10)"/>
        <point name="P">(10.1,0)<constrainTo relativeToGraphScales>$l</constrainTo></point>
        <point name="Q">(10.1,0)<constrainTo>$l</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [5.05, 50.5] }
        Q: { coords: [0.1, 1] }
steps:
    - do: navigate
      name: g
      to: [-10, 10, -10, 10]
      expect:
          renders:
              P: { coords: [0.1, 1] }
              Q: { coords: [0.1, 1] }
    - do: navigate
      name: g
      to: [-10, 10, -100, 100]
      expect:
          renders:
              P: { coords: [5.05, 50.5] }
    - do: drag
      name: P
      to: [4, 0]
      expect:
          renders:
              P: { coords: [2, 20] }
```

```yaml case
name: with relativeToGraphScales, the nearest of several objects is the nearest in the graph's scales
doenetML: |
    <graph yMin="-100" yMax="100">
        <line name="h" equation="y=30"/><line name="v" equation="x=5"/>
        <point name="P">(0,0)<constrainTo relativeToGraphScales>$h $v</constrainTo></point>
        <point name="Q">(0,0)<constrainTo>$h $v</constrainTo></point>
        <point name="A">(0,0)<attractTo relativeToGraphScales threshold="0.2">$h $v</attractTo></point>
        <circle name="c" center="(0,40)" radius="4"/><circle name="d" center="(8,0)" radius="2"/>
        <point name="I">(0,0)<constrainToInterior relativeToGraphScales>$c $d</constrainToInterior></point>
    </graph>
expect:
    renders:
        P: { coords: [0, 30] }
        Q: { coords: [5, 0] }
        A: { coords: [0, 30] }
        I: { coords: [0, 36] }
expectedFailures:
    js:
        ref: "#4251"
        reason: "the objects are compared by the distance in the graph's coordinates"
        fails:
            - "after the load: renders P: coords"
            - "after the load: renders I: coords"
    cells:
        ref: "#4251"
        reason: "the objects are compared by the distance in the graph's coordinates"
        fails:
            - "after the load: renders P: coords"
            - "after the load: renders I: coords"
```

```yaml case
name: a constraintUnion puts the point at the nearest its constraints would
doenetML: |
    <graph>
        <line name="l" through="(0,0) (1,0)"/>
        <point name="P">(3.2,1)<constraintUnion><constrainTo>$l</constrainTo><constrainToGrid dx="2" dy="2"/></constraintUnion></point>
    </graph>
expect:
    renders:
        P: { coords: [3.2, 0] }
steps:
    - do: drag
      name: P
      to: [4.1, 1.8]
      expect:
          renders:
              P: { coords: [4, 2] }
    - do: drag
      name: P
      to: [4.1, 0.5]
      expect:
          renders:
              P: { coords: [4.1, 0] }
```

```yaml case
name: a value written by an action, or by an input for one coordinate, is constrained
principle: point.drag-constrained
doenetML: |
    <graph><point name="P">(1.2,2.9)<constrainToGrid dx="2" dy="2"/></point></graph>
    <updateValue name="u" target="$P" newValue="(3.4,4.8)"/>
    <updateValue name="ux" target="$P.x" newValue="7.2"/>
    <mathInput name="mi" bindValueTo="$P.x"/>
expect:
    renders:
        P: { coords: [2, 2] }
steps:
    - do: click
      name: u
      expect:
          renders:
              P: { coords: [4, 4] }
    - do: click
      name: ux
      expect:
          renders:
              P: { coords: [8, 4] }
    - do: typeMath
      name: mi
      value: "-3.1"
      expect:
          showsOf: [{ name: mi, shows: "[-4]" }]
          renders:
              P: { coords: [-4, 4] }
```

```yaml case
name: a point typed into an input bound to a constrained point is constrained
principle: [point.drag-constrained, INTERACTION-1.1]
doenetML: |
    <graph><point name="P">(1.2,2.9)<constrainToGrid dx="2" dy="2"/></point></graph>
    <mathInput name="mi" bindValueTo="$P"/>
expect:
    renders:
        P: { coords: [2, 2] }
steps:
    - do: typeMath
      name: mi
      value: "(3.4,4.8)"
      expect:
          showsOf: [{ name: mi, shows: "[(4, 4)]" }]
          renders:
              P: { coords: [4, 4] }
expectedFailures:
    cells:
        ref: "#4241"
        reason: "the input's entry is refused, with warnings at load"
        fails:
            - 'after the load: unexpected warning cells-request-reaches-its-source-twice at "<mathInput name=\"mi\"'
            - "after step 1 (typeMath): mi shows"
            - "after step 1 (typeMath): renders P: coords"
            - 'after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at "<mathInput name=\"mi\"'
```

```yaml case
# Pinning: a spacing of 0, and one below 0. Neither is an error today, and the 0 could be read as
# not written, a spacing of 1; the case records what both cores do.
name: a grid's spacing of 0 leaves its coordinate as it is, and a negative one is its size, with no diagnostic
doenetML: |
    <graph>
        <point name="P">(1.2,2.9)<constrainToGrid dx="0" dy="-2"/></point>
        <point name="Q">(1.2,2.9)<constrainToGrid dx="$d" dy="2"/></point>
    </graph>
    <mathInput name="d" prefill="0"/>
expect:
    renders:
        P: { coords: [1.2, 2] }
        Q: { coords: [1.2, 2] }
    diagnostics: []
steps:
    - do: typeMath
      name: d
      value: "-3"
      expect:
          renders:
              Q: { coords: [0, 2] }
          diagnostics: []
    - do: typeMath
      name: d
      value: "1"
      expect:
          renders:
              Q: { coords: [1, 2] }
```

```yaml case
name: a constraint or an attraction with no object it can use is an error, and the point is drawn without it
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.5]
doenetML: |
    <number name="n">1</number>
    <graph>
        <legend name="lg"><label>P</label></legend>
        <point name="P">(1.2,2.9)<constrainTo/></point>
        <point name="Q">(3,4)<constrainTo>$n</constrainTo></point>
        <point name="R">(5,6)<attractTo/></point>
        <point name="S">(7,8)<constrainToInterior/></point>
        <point name="T">(-3,4)<constrainTo>$lg</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [1.2, 2.9] }
        Q: { coords: [3, 4] }
        R: { coords: [5, 6] }
        S: { coords: [7, 8] }
        T: { coords: [-3, 4] }
    diagnostics:
        - { level: error, marks: <constrainTo/> }
        - { level: error, marks: <constrainTo>$n</constrainTo> }
        - { level: error, marks: <attractTo/> }
        - { level: error, marks: <constrainToInterior/> }
        - { level: error, marks: <constrainTo>$lg</constrainTo> }
steps:
    - do: drag
      name: P
      to: [-2.5, 7]
      expect:
          renders:
              P: { coords: [-2.5, 7] }
expectedFailures:
    js:
        ref: "#4240"
        reason: "a warning at the one holding a number and at the reference to the legend, and nothing at the empty ones"
        fails:
            - 'after the load: no error at "<constrainTo/>"'
            - 'after the load: no error at "<constrainTo>$n</constrainTo>"'
            - 'after the load: no error at "<attractTo/>"'
            - 'after the load: no error at "<constrainToInterior/>"'
            - 'after the load: no error at "<constrainTo>$lg</constrainTo>"'
            - 'after the load: unexpected warning doenet-w0010 at "$lg"'
            - 'after the load: unexpected warning doenet-w0107 at "<constrainTo>$n</constrainTo>"'
            - 'after step 1 (drag): unexpected warning doenet-w0010 at "$lg"'
            - 'after step 1 (drag): unexpected warning doenet-w0107 at "<constrainTo>$n</constrainTo>"'
    cells:
        ref: "#4240"
        reason: "an error at each point, and none is drawn"
        fails:
            - "after the load: renders P: it is"
            - "after the load: renders Q: it is"
            - "after the load: renders R: it is"
            - "after the load: renders S: it is"
            - "after the load: renders T: it is"
            - 'after the load: no error at "<constrainTo/>"'
            - 'after the load: no error at "<constrainTo>$n</constrainTo>"'
            - 'after the load: no error at "<attractTo/>"'
            - 'after the load: no error at "<constrainToInterior/>"'
            - 'after the load: no error at "<constrainTo>$lg</constrainTo>"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"Q\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"R\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"S\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"T\"'
            - "after step 1 (drag): Error"
```

```yaml case
name: a constraint whose object is made later applies from then, with an info while it has none
principle: DIAGNOSTICS-2.2
doenetML: |
    <graph>
        <point name="P">(1.2,2.9)<constrainTo><repeatForSequence from="1" to="$n" valueName="v"><line equation="y=$v"/></repeatForSequence></constrainTo></point>
    </graph>
    <mathInput name="n" prefill="0"/>
expect:
    renders:
        P: { coords: [1.2, 2.9] }
    diagnostics:
        - { level: info, marks: '<constrainTo><repeatForSequence from="1" to="$n" valueName="v"><line equation="y=$v"/></repeatForSequence></constrainTo>' }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect:
          renders:
              P: { coords: [1.2, 2] }
          diagnostics: []
    - do: typeMath
      name: n
      value: "0"
      expect:
          renders:
              P: { coords: [1.2, 2.9] }
          diagnostics:
              - { level: info, marks: '<constrainTo><repeatForSequence from="1" to="$n" valueName="v"><line equation="y=$v"/></repeatForSequence></constrainTo>' }
expectedFailures:
    js:
        ref: "#4240"
        reason: "no info while the constraint has no object"
        fails:
            - 'after the load: no info at "<constrainTo><repeatForSequence from=\"1\" to=\"$n\" valueName=\"v\"><line equation=\"y=$v\"/></repeatForSequence></constrainTo>"'
            - 'after step 2 (typeMath): no info at "<constrainTo><repeatForSequence from=\"1\" to=\"$n\" valueName=\"v\"><line equation=\"y=$v\"/></repeatForSequence></constrainTo>"'
    cells:
        ref: "#3380"
        reason: "a repeat in a constraint removes the point"
        fails:
            - "after the load: renders P: it is"
            - 'after the load: no info at "<constrainTo><repeatForSequence from=\"1\" to=\"$n\" valueName=\"v\"><line equation=\"y=$v\"/></repeatForSequence></constrainTo>"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\"'
            - "after step 1 (typeMath): renders P: it is"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<point name=\"P\"'
            - "after step 2 (typeMath): renders P: it is"
            - 'after step 2 (typeMath): no info at "<constrainTo><repeatForSequence from=\"1\" to=\"$n\" valueName=\"v\"><line equation=\"y=$v\"/></repeatForSequence></constrainTo>"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<point name=\"P\"'
```

```yaml case
name: a constraint in a list of points constrains each of them
doenetML: |
    <graph><list type="point" name="pl"><constrainToGrid/>(1.2,2.1) (3.4,4.4)</list></graph>
    <p name="p">$pl</p>
expect:
    showsOf: [{ name: p, shows: "(1, 2), (3, 4)" }]
    diagnostics: []
expectedFailures:
    cells:
        ref: "#4255"
        reason: "the list is refused, with an error"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"point\" name=\"pl\">'
```

```yaml case
name: a constraint outside a point does nothing, with a warning at what holds it
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph><constrainToGrid/><point name="P">(1.2,2.9)</point></graph>
    <p name="p">a<constrainTo>$P</constrainTo></p>
expect:
    renders:
        P: { coords: [1.2, 2.9] }
    showsOf: [{ name: p, shows: a }]
    diagnostics:
        - { level: warning, marks: '<graph><constrainToGrid/><point name="P">(1.2,2.9)</point></graph>' }
        - { level: warning, marks: '<p name="p">a<constrainTo>$P</constrainTo></p>' }
expectedFailures:
    cells:
        ref: "#4254"
        reason: "an error at each constraint, with a box, not a warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "<graph><constrainToGrid/><point name=\"P\">(1.2,2.9)</point></graph>"'
            - 'after the load: no warning at "<p name=\"p\">a<constrainTo>$P</constrainTo></p>"'
            - 'after the load: unexpected error cells-unsupported at "<constrainToGrid/>"'
            - 'after the load: unexpected error cells-unsupported at "<constrainTo>$P</constrainTo>"'
```

```yaml case
name: constrained to angles, about the origin or a center
doenetML: |
    <graph>
        <point name="P">(3,4)<constrainToAngles>0, pi/2, pi, 3pi/2</constrainToAngles></point>
        <point name="Q">(4,5)<constrainToAngles center="(1,1)">0 pi</constrainToAngles></point>
    </graph>
expect:
    renders:
        P: { coords: [0, 5] }
        Q: { coords: [6, 1] }
steps:
    - do: drag
      name: P
      to: [-4, 3]
      expect:
          renders:
              P: { coords: [-5, 0] }
    - do: drag
      name: P
      to: [-4, -3]
      expect:
          renders:
              P: { coords: [-5, 0] }
    - do: drag
      name: P
      to: [3, -4]
      expect:
          renders:
              P: { coords: [0, -5] }
    - do: drag
      name: Q
      to: [-2, 5]
      expect:
          renders:
              Q: { coords: [-4, 1] }
expectedFailures:
    cells:
        ref: "#2962"
        reason: "constrainToAngles isn't supported, and its point has no coordinates"
        fails:
            - "after the load: renders P: coords"
            - "after the load: renders Q: coords"
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles>0, pi/2, pi, 3pi/2</constrainToAngles>"'
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles center=\"(1,1)\">'
            - "after step 1 (drag): renders P: coords"
            - 'after step 1 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, pi/2, pi, 3pi/2</constrainToAngles>"'
            - 'after step 1 (drag): unexpected error doenet-e0002 at "<constrainToAngles center=\"(1,1)\">'
            - "after step 2 (drag): renders P: coords"
            - 'after step 2 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, pi/2, pi, 3pi/2</constrainToAngles>"'
            - 'after step 2 (drag): unexpected error doenet-e0002 at "<constrainToAngles center=\"(1,1)\">'
            - "after step 3 (drag): renders P: coords"
            - 'after step 3 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, pi/2, pi, 3pi/2</constrainToAngles>"'
            - 'after step 3 (drag): unexpected error doenet-e0002 at "<constrainToAngles center=\"(1,1)\">'
            - "after step 4 (drag): renders Q: coords"
            - 'after step 4 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, pi/2, pi, 3pi/2</constrainToAngles>"'
            - 'after step 4 (drag): unexpected error doenet-e0002 at "<constrainToAngles center=\"(1,1)\">'
```

```yaml case
name: the angles are a list, from references, components and text
principle: LISTS-1.6
doenetML: |
    <list name="l">0 pi</list><math name="a">pi</math>
    <graph>
        <point name="P">(-3,4)<constrainToAngles>$l</constrainToAngles></point>
        <point name="Q">(-3,4)<constrainToAngles><angle>0</angle><angle degrees="180"/></constrainToAngles></point>
        <point name="R">(-3,4)<constrainToAngles>0, $a</constrainToAngles></point>
        <point name="S">(-3,4)<constrainToAngles>0 $a</constrainToAngles></point>
        <point name="U">(-3,4)<constrainToAngles><number>0</number><math>pi</math></constrainToAngles></point>
        <point name="V">(-3,4)<constrainToAngles><list type="math">0, pi</list></constrainToAngles></point>
    </graph>
expect:
    renders:
        P: { coords: [-5, 0] }
        Q: { coords: [-5, 0] }
        R: { coords: [-5, 0] }
        S: { coords: [-5, 0] }
        U: { coords: [-5, 0] }
        V: { coords: [-5, 0] }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          renders:
              P: { coords: [5, 0] }
    - do: drag
      name: Q
      to: [3, 4]
      expect:
          renders:
              Q: { coords: [5, 0] }
    - do: drag
      name: R
      to: [3, 4]
      expect:
          renders:
              R: { coords: [5, 0] }
    - do: drag
      name: S
      to: [3, 4]
      expect:
          renders:
              S: { coords: [5, 0] }
    - do: drag
      name: U
      to: [3, 4]
      expect:
          renders:
              U: { coords: [5, 0] }
    - do: drag
      name: V
      to: [3, 4]
      expect:
          renders:
              V: { coords: [5, 0] }
expectedFailures:
    cells:
        ref: "#2962"
        reason: "constrainToAngles isn't supported, and its point has no coordinates"
        fails:
            - "after the load: renders P: coords"
            - "after the load: renders Q: coords"
            - "after the load: renders R: coords"
            - "after the load: renders S: coords"
            - "after the load: renders U: coords"
            - "after the load: renders V: coords"
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles>$l</constrainToAngles>"'
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles>'
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles>0, $a</constrainToAngles>"'
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles>0 $a</constrainToAngles>"'
            - "after step 1 (drag): renders P: coords"
            - 'after step 1 (drag): unexpected error doenet-e0002 at "<constrainToAngles>$l</constrainToAngles>"'
            - 'after step 1 (drag): unexpected error doenet-e0002 at "<constrainToAngles>'
            - 'after step 1 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, $a</constrainToAngles>"'
            - 'after step 1 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0 $a</constrainToAngles>"'
            - "after step 2 (drag): renders Q: coords"
            - 'after step 2 (drag): unexpected error doenet-e0002 at "<constrainToAngles>$l</constrainToAngles>"'
            - 'after step 2 (drag): unexpected error doenet-e0002 at "<constrainToAngles>'
            - 'after step 2 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, $a</constrainToAngles>"'
            - 'after step 2 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0 $a</constrainToAngles>"'
            - "after step 3 (drag): renders R: coords"
            - 'after step 3 (drag): unexpected error doenet-e0002 at "<constrainToAngles>$l</constrainToAngles>"'
            - 'after step 3 (drag): unexpected error doenet-e0002 at "<constrainToAngles>'
            - 'after step 3 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, $a</constrainToAngles>"'
            - 'after step 3 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0 $a</constrainToAngles>"'
            - "after step 4 (drag): renders S: coords"
            - 'after step 4 (drag): unexpected error doenet-e0002 at "<constrainToAngles>$l</constrainToAngles>"'
            - 'after step 4 (drag): unexpected error doenet-e0002 at "<constrainToAngles>'
            - 'after step 4 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, $a</constrainToAngles>"'
            - 'after step 4 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0 $a</constrainToAngles>"'
            - "after step 5 (drag): renders U: coords"
            - 'after step 5 (drag): unexpected error doenet-e0002 at "<constrainToAngles>$l</constrainToAngles>"'
            - 'after step 5 (drag): unexpected error doenet-e0002 at "<constrainToAngles>'
            - 'after step 5 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, $a</constrainToAngles>"'
            - 'after step 5 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0 $a</constrainToAngles>"'
            - "after step 6 (drag): renders V: coords"
            - 'after step 6 (drag): unexpected error doenet-e0002 at "<constrainToAngles>$l</constrainToAngles>"'
            - 'after step 6 (drag): unexpected error doenet-e0002 at "<constrainToAngles>'
            - 'after step 6 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0, $a</constrainToAngles>"'
            - 'after step 6 (drag): unexpected error doenet-e0002 at "<constrainToAngles>0 $a</constrainToAngles>"'
```

```yaml case
name: a piece of the text of angles that isn't a number is dropped, with a warning, and the rest are used
principle: LISTS-1.6
doenetML: |
    <graph>
        <point name="P">(-3,4)<constrainToAngles>0 / pi</constrainToAngles></point>
        <point name="Q">(3,4)<constrainToAngles>0, pi</constrainToAngles></point>
    </graph>
expect:
    renders:
        P: { coords: [-5, 0] }
        Q: { coords: [5, 0] }
    diagnostics:
        - { level: warning, marks: <constrainToAngles>0 / pi</constrainToAngles>, code: doenet-w0222 }
expectedFailures:
    cells:
        ref: "#2962"
        reason: "constrainToAngles isn't supported, and its point has no coordinates"
        fails:
            - "after the load: renders P: coords"
            - "after the load: renders Q: coords"
            - 'after the load: no warning at "<constrainToAngles>0 / pi</constrainToAngles>"'
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles>0 / pi</constrainToAngles>"'
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles>0, pi</constrainToAngles>"'
```

```yaml case
name: the nearest angle is found across the negative axis, where an angle is written below 0
doenetML: <graph><point name="P">(-4,3)<constrainToAngles>-pi, pi/2</constrainToAngles></point></graph>
expect:
    renders:
        P: { coords: [-5, 0] }
steps:
    - do: drag
      name: P
      to: [-4, -3]
      expect:
          renders:
              P: { coords: [-5, 0] }
expectedFailures:
    cells:
        ref: "#2962"
        reason: "constrainToAngles isn't supported, and its point has no coordinates"
        fails:
            - "after the load: renders P: coords"
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles>-pi, pi/2</constrainToAngles>"'
            - "after step 1 (drag): renders P: coords"
            - 'after step 1 (drag): unexpected error doenet-e0002 at "<constrainToAngles>-pi, pi/2</constrainToAngles>"'
```

```yaml case
name: with no angle that is a number, a center with a coordinate that isn't, or a point of three dimensions, the point isn't constrained
doenetML: |
    <graph>
        <point name="P">(3,4)<constrainToAngles>$a</constrainToAngles></point>
        <point name="N">(3,4)<constrainToAngles center="($a,0)">0</constrainToAngles></point>
        <point name="M">(3,0.1)<attractToAngles center="($a,0)">0</attractToAngles></point>
    </graph>
    <point name="T" x="3" y="4" z="2"><constrainToAngles>0</constrainToAngles></point>
    <mathInput name="a" prefill="t"/>
expect:
    renders:
        P: { coords: [3, 4] }
        N: { coords: [3, 4] }
        M: { coords: [3, 0.1] }
    references:
        - { ref: $P.constraintUsed, value: false }
        - { ref: $N.constraintUsed, value: false }
        - { ref: $M.constraintUsed, value: false }
        - { ref: $T, value: "(3,4,2)" }
    diagnostics:
        - { level: info, marks: <constrainToAngles>$a</constrainToAngles> }
steps:
    - do: typeMath
      name: a
      value: "0"
      expect:
          renders:
              P: { coords: [5, 0] }
              N: { coords: [5, 0] }
          references:
              - { ref: $P.constraintUsed, value: true }
              - { ref: $N.constraintUsed, value: true }
              - { ref: $M.constraintUsed, value: true }
              - { ref: $T, value: "(3,4,2)" }
expectedFailures:
    js:
        ref: "#2747"
        reason: "an angle dropped because of a value is a warning, not an info"
        fails:
            - 'after the load: no info at "<constrainToAngles>$a</constrainToAngles>"'
            - 'after the load: unexpected warning doenet-w0222 at "<constrainToAngles>$a</constrainToAngles>"'
    cells:
        ref: "#2962, #2989"
        reason: "constrainToAngles and attractToAngles aren't supported, and a point has only two coordinates"
        fails:
            - "after the load: renders P: coords"
            - "after the load: renders N: coords"
            - "after the load: renders M: coords"
            - "after the load: $P.constraintUsed is"
            - "after the load: $N.constraintUsed is"
            - "after the load: $M.constraintUsed is"
            - "after the load: $T is"
            - 'after the load: no info at "<constrainToAngles>$a</constrainToAngles>"'
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles>$a</constrainToAngles>"'
            - 'after the load: unexpected error doenet-e0002 at "<constrainToAngles center=\"($a,0)\">0</constrainToAngles>"'
            - 'after the load: unexpected error doenet-e0002 at "<attractToAngles center=\"($a,0)\">0</attractToAngles>"'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"T\"'
            - "after step 1 (typeMath): renders P: coords"
            - "after step 1 (typeMath): renders N: coords"
            - "after step 1 (typeMath): $P.constraintUsed is"
            - "after step 1 (typeMath): $N.constraintUsed is"
            - "after step 1 (typeMath): $M.constraintUsed is"
            - "after step 1 (typeMath): $T is"
            - 'after step 1 (typeMath): unexpected error doenet-e0002 at "<constrainToAngles>$a</constrainToAngles>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0002 at "<constrainToAngles center=\"($a,0)\">0</constrainToAngles>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0002 at "<attractToAngles center=\"($a,0)\">0</attractToAngles>"'
            - 'after step 1 (typeMath): unexpected error cells-bad-math at "<point name=\"T\"'
```

```yaml case
name: a point held to a repeat's points equals the one it is on, compared with each in another repeat, as it is dragged
principle: VALUES-1.1
doenetML: |
    <graph><repeatForSequence name="pts" from="1" to="4" valueName="k"><point>($k, 0)</point></repeatForSequence><point name="P">(1.1, 0.2)<constrainTo>$pts</constrainTo></point></graph>
    <p name="p"><repeatForSequence from="1" to="4" valueName="j"><boolean>$P = <point>$pts[$j]</point></boolean></repeatForSequence></p>
expect:
    showsOf: [{ name: p, shows: "true, false, false, false" }]
    renders: { P: { coords: [1, 0] } }
steps:
    - { do: drag, name: P, to: [3.2, 1], expect: { showsOf: [{ name: p, shows: "false, false, true, false" }], renders: { P: { coords: [3, 0] } } } }
expectedFailures:
    cells:
        ref: "#3380, #4556"
        reason: "a repeat in a constrainTo is refused, and the point is an error; a comparison with a point written in it is refused too"
        fails:
            - "after the load: p shows"
            - "after the load: renders P: it is"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\"'
            - 'after the load: unexpected error cells-bad-math at "<boolean>$P = <point>$pts[$j]</point></boolean>"'
            - "after step 1 (drag): Error"
```

```yaml case
name: when the object moves, a constrained point is placed again from where it was written or a drag left it
doenetML: |
    <graph>
      <polygon name="pg" vertices="(0,0) (4,0) (4,4) (0,4)"/>
      <point name="B">(5.2,2)<constrainTo>$pg</constrainTo></point>
      <circle name="c" center="(0,0)" radius="2"/>
      <point name="D">(3,0)<constrainTo>$c</constrainTo></point>
    </graph>
expect:
    renders:
        B: { coords: [4, 2] }
        D: { coords: [2, 0] }
steps:
    - do: drag
      name: pg
      to: [[3, 0], [7, 0], [7, 4], [3, 4]]
      expect:
          renders:
              B: { coords: [7, 2] }
    - do: drag
      name: c
      to: [3, 1]
      expect:
          renders:
              D: { coords: [3, -1] }
    - do: drag
      name: B
      to: [2.5, 1]
      expect:
          renders:
              B: { coords: [3, 1] }
    - do: drag
      name: D
      to: [4, 4]
      expect:
          renders:
              D: { coords: [3.632455532033676, 2.8973665961010275] }
    - do: drag
      name: pg
      to: [[0.6, 0], [4.6, 0], [4.6, 4], [0.6, 4]]
      expect:
          renders:
              B: { coords: [3, 0] }
    - do: drag
      name: c
      to: [5, 4]
      expect:
          renders:
              D: { coords: [3.4430487335085456, 2.744650346010859] }
```

### point.attraction: an attraction moves a point only when it is near

**Statement.** `<attractToGrid/>` and `<attractTo>` an object move the point onto the grid or the
object only when it is near: for a grid, within its `xThreshold` and `yThreshold` (0.2 by default)
of a grid point; for an object, within its `threshold` (0.5 by default) of it. Elsewhere the point
stays where it is put, and `$P.constraintUsed` is `false`. With several objects in one `<attractTo>`, the point is
attracted to the nearest. An attraction applies wherever the point is put, by a drag of it or
through another point written from it, and again when the object moves, and its attributes may come from other values, as a
constraint's may. When the object moves, the attraction applies again to the point's own
coordinates, where it was written or where a drag last left it, the attracted spot, not to where it was drawn before
the object moved, as a constraint does (point.constraints). With `includeGridlines`, each coordinate
near its own grid line snaps to it. With `relativeToGraphScales` on an `<attractTo>`, how near is
measured in the graph's scales: the `threshold` is a fraction of the graph's width and height (0.02 by default). `<attractToConstraint>`
moves the point where the constraint in it would, and `<attractToAngles>` where
`<constrainToAngles>` would, when that is within the `threshold` of it (0.5 by default for the
first, 0.3 for the second).

```yaml case
name: attracted to a grid, near and far
doenetML: <graph><point name="P" xs="-7.1 8.9"><attractToGrid/></point></graph>
expect:
    renders:
        P: { coords: [-7, 9] }
steps:
    - do: drag
      name: P
      to: [1.5, 3.9]
      expect:
          renders:
              P: { coords: [1.5, 3.9] }
```

```yaml case
name: attracted to grid lines
doenetML: <graph><point name="P" xs="1.5 3.9"><attractToGrid includeGridlines/></point></graph>
expect:
    renders:
        P: { coords: [1.5, 4] }
steps:
    - do: drag
      name: P
      to: [2.1, 0.5]
      expect:
          renders:
              P: { coords: [2, 0.5] }
```

```yaml case
name: attracted to a line
doenetML: |
    <graph>
      <line name="l" through="(0,0) (1,0)"/>
      <point name="p" x="3" y="2"><attractTo>$l</attractTo></point>
      <point name="q" x="3" y="2"><attractTo threshold="3">$l</attractTo></point>
    </graph>
expect:
    renders:
        p: { coords: [3, 2] }
        q: { coords: [3, 0] }
steps:
    - do: drag
      name: p
      to: [4, 0.3]
      expect:
          renders:
              p: { coords: [4, 0] }
              q: { coords: [3, 0] }
    - do: drag
      name: p
      to: [4, -0.6]
      expect:
          renders:
              p: { coords: [4, -0.6] }
              q: { coords: [3, 0] }
```

```yaml case
name: attracted to a segment, only near it, and again when it moves
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="(0,0) (4,0)"/>
      <point name="P" x="2" y="3"><attractTo>$s</attractTo></point>
    </graph>
expect:
    renders:
        P: { coords: [2, 3] }
steps:
    - do: drag
      name: P
      to: [2, 0.3]
      expect:
          renders:
              P: { coords: [2, 0] }
    - do: drag
      name: P
      to: [5, 0.2]
      expect:
          renders:
              P: { coords: [5, 0.2] }
    - do: drag
      name: P
      to: [3, -0.4]
      expect:
          renders:
              P: { coords: [3, 0] }
    - do: drag
      name: s
      to: [[0, 0.3], [4, 0.3]]
      expect:
          renders:
              P: { coords: [3, 0.3] }
    - do: drag
      name: P
      to: [-0.2, 0.5]
      expect:
          renders:
              P: { coords: [0, 0.3] }
```

```yaml case
name: attracted to a point
doenetML: |
    <graph>
      <point name="goal">(-4.1, 7.4)</point>
      <point name="a" x="4.9" y="-1.1"><attractTo>$goal</attractTo></point>
    </graph>
expect:
    renders:
        a: { coords: [4.9, -1.1] }
steps:
    - do: drag
      name: a
      to: [-4, 7.6]
      expect:
          renders:
              a: { coords: [-4.1, 7.4] }
```

```yaml case
name: attracted to the sides of a polygon or a polyline, and to the polygon where it moves
doenetML: |
    <graph>
      <polygon name="pg" vertices="(0,0) (4,0) (4,4)"/>
      <polyline name="pl" vertices="(0,0) (4,0) (4,4)"/>
      <point name="P" xs="1 3"><attractTo>$pg</attractTo></point>
      <point name="Q" xs="1 3"><attractTo>$pl</attractTo></point>
    </graph>
expect:
    renders:
        P: { coords: [1, 3] }
        Q: { coords: [1, 3] }
steps:
    - do: drag
      name: P
      to: [2, 0.3]
      expect:
          renders:
              P: { coords: [2, 0] }
    - do: drag
      name: P
      to: [1.2, 1.5]
      expect:
          renders:
              P: { coords: [1.35, 1.35] }
    - do: drag
      name: Q
      to: [1.2, 1.5]
      expect:
          renders:
              Q: { coords: [1.2, 1.5] }
    - do: drag
      name: Q
      to: [3.7, 2]
      expect:
          renders:
              Q: { coords: [4, 2] }
    - do: drag
      name: P
      to: [5.3, 1]
      expect:
          renders:
              P: { coords: [5.3, 1] }
    - do: drag
      name: pg
      to: [[1, 0], [5, 0], [5, 4]]
      expect:
          renders:
              P: { coords: [5, 1] }
    - do: drag
      name: P
      to: [5.2, 4.3]
      expect:
          renders:
              P: { coords: [5, 4] }
    - do: drag
      name: P
      to: [6, 5.2]
      expect:
          renders:
              P: { coords: [6, 5.2] }
    - do: drag
      name: pg
      part: 3
      to: [6, 5]
      expect:
          renders:
              P: { coords: [6, 5] }
    - do: drag
      name: Q
      to: [2, 0.3]
      expect:
          renders:
              Q: { coords: [2, 0] }
    - do: drag
      name: Q
      to: [-0.2, 0.3]
      expect:
          renders:
              Q: { coords: [0, 0] }
    - do: drag
      name: Q
      to: [-1, 0.2]
      expect:
          renders:
              Q: { coords: [-1, 0.2] }
    - do: drag
      name: Q
      to: [4.2, 4.3]
      expect:
          renders:
              Q: { coords: [4, 4] }
    - do: drag
      name: Q
      to: [4.3, 5.5]
      expect:
          renders:
              Q: { coords: [4.3, 5.5] }
    - do: drag
      name: Q
      to: [5.3, 2]
      expect:
          renders:
              Q: { coords: [5.3, 2] }
    - do: drag
      name: pl
      to: [[1, 0], [5, 0], [5, 4]]
      expect:
          renders:
              Q: { coords: [5, 2] }
    - do: drag
      name: pl
      part: 3
      to: [5, 1.8]
      expect:
          renders:
              Q: { coords: [5, 1.8] }
```

```yaml case
name: a grid's spacing, offsets and thresholds from inputs; blank, no attraction applies
doenetML: |
    <mathInput name="dx"/><mathInput name="dy"/>
    <mathInput name="xo" prefill="0"/><mathInput name="yo" prefill="0"/>
    <mathInput name="xt" prefill="0.2"/><mathInput name="yt" prefill="0.2"/>
    <graph><point name="P" xs="1.5 3.9"><attractToGrid dx="$dx" dy="$dy" xOffset="$xo" yOffset="$yo" xThreshold="$xt" yThreshold="$yt"/></point></graph>
expect:
    renders:
        P: { coords: [1.5, 3.9] }
steps:
    - do: typeMath
      name: dx
      value: "0.5"
      expect:
          renders:
              P: { coords: [1.5, 3.9] }
    - do: typeMath
      name: dy
      value: "1"
      expect:
          renders:
              P: { coords: [1.5, 4] }
    - do: typeMath
      name: dy
      value: "3"
      expect:
          renders:
              P: { coords: [1.5, 3.9] }
    - do: typeMath
      name: yt
      value: "1"
      expect:
          renders:
              P: { coords: [1.5, 3] }
    - do: typeMath
      name: dx
      value: "2"
      expect:
          renders:
              P: { coords: [1.5, 3.9] }
    - do: typeMath
      name: xt
      value: "1"
      expect:
          renders:
              P: { coords: [2, 3] }
    - do: typeMath
      name: xo
      value: "1"
      expect:
          renders:
              P: { coords: [1, 3] }
    - do: typeMath
      name: yo
      value: "0.5"
      expect:
          renders:
              P: { coords: [1, 3.5] }
```

```yaml case
name: includeGridlines from an input, toggled
doenetML: |
    <booleanInput name="bi"/>
    <graph><point name="P" xs="1.5 3.9"><attractToGrid includeGridlines="$bi"/></point></graph>
expect:
    renders:
        P: { coords: [1.5, 3.9] }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          renders:
              P: { coords: [1.5, 4] }
    - do: setBoolean
      name: bi
      value: false
      expect:
          renders:
              P: { coords: [1.5, 3.9] }
```

```yaml case
name: a point attracted to a line that moves is attracted where the line now is
doenetML: |
    <graph>
      <point name="P1">(0,0)</point>
      <point name="P2">(1,0)</point>
      <line name="l" through="$P1 $P2"/>
      <point name="A" xs="3 0.3"><attractTo>$l</attractTo></point>
    </graph>
expect:
    renders:
        A: { coords: [3, 0] }
steps:
    - do: drag
      name: P1
      to: [0, 4]
      expect:
          renders:
              P1: { coords: [0, 4] }
              A: { coords: [3, 0.3] }
    - do: drag
      name: P2
      to: [1, 4]
      expect:
          renders:
              P2: { coords: [1, 4] }
              A: { coords: [3, 0.3] }
    - do: drag
      name: A
      to: [2, 3.8]
      expect:
          renders:
              A: { coords: [2, 4] }
```

```yaml case
name: attracted to the nearest of several objects
doenetML: |
    <graph>
      <line name="l">y = 2</line>
      <point name="Q">(5,5)</point>
      <point name="P" xs="1 2.3"><attractTo>$l $Q</attractTo></point>
    </graph>
expect:
    renders:
        P: { coords: [1, 2] }
steps:
    - do: drag
      name: P
      to: [5.2, 4.6]
      expect:
          renders:
              P: { coords: [5, 5] }
    - do: drag
      name: P
      to: [-3, 6]
      expect:
          renders:
              P: { coords: [-3, 6] }
```

```yaml case
name: attracted to the nearest of hidden lines and the points of a repeat, when near
doenetML: |
    <graph>
      <line name="l1" hide>y = x + 7</line>
      <line name="l2" hide>y = x - 3</line>
      <setup><sequence name="s" from="-10" to="10"/></setup>
      <repeat name="r" for="$s" valueName="n"><point hide>($n,$n+2)</point></repeat>
      <point name="P" xs="3 2"><attractTo threshold="1">$l1 $l2 $r</attractTo></point>
    </graph>
expect:
    renders:
        P: { coords: [3, 2] }
steps:
    - do: drag
      name: P
      to: [3.1, 0.5]
      expect:
          renders:
              P: { coords: [3.3, 0.3] }
    - do: drag
      name: P
      to: [9, -5]
      expect:
          renders:
              P: { coords: [9, -5] }
    - do: drag
      name: P
      to: [3.1, 5.1]
      expect:
          renders:
              P: { coords: [3, 5] }
    - do: drag
      name: P
      to: [-9, 8]
      expect:
          renders:
              P: { coords: [-9, 8] }
    - do: drag
      name: P
      to: [-8.8, -2.3]
      expect:
          renders:
              P: { coords: [-9.05, -2.05] }
expectedFailures:
    cells:
        ref: "#3380, #2982"
        reason: "a <repeat> in <attractTo> is refused, so the point is an error, and hide on a <line> is unsupported"
        fails:
            - "after the load: renders P: it is not drawn"
            - 'after the load: unexpected error cells-unsupported-attribute at "<line name=\"l1\" hide>'
            - 'after the load: unexpected error cells-unsupported-attribute at "<line name=\"l2\" hide>'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\" xs=\"3 2\">'
            - "after step 1 (drag): Error: no drag for a <_error>"
```

```yaml case
name: an attracted point put near through another point moves onto the object
doenetML: |
    <graph>
      <point name="goal">(3,4)</point>
      <point name="P1" xs="-1 -1"><attractTo>$goal</attractTo></point>
      <point name="P2" x="$P1.x" y="$P1.y+8"/>
    </graph>
expect:
    renders:
        P1: { coords: [-1, -1] }
        P2: { coords: [-1, 7] }
steps:
    - do: drag
      name: P2
      to: [2.9, 11.8]
      expect:
          renders:
              P1: { coords: [3, 4] }
              P2: { coords: [3, 12] }
    - do: drag
      name: P2
      to: [-5, 2]
      expect:
          renders:
              P1: { coords: [-5, -6] }
              P2: { coords: [-5, 2] }
```

```yaml case
name: with relativeToGraphScales, near is measured in the graph's scales, as a fraction of them
doenetML: |
    <graph name="g" yMin="-100" yMax="100">
        <line name="l" through="(0,0) (1,10)"/>
        <point name="A">(1,15.2)<attractTo>$l</attractTo></point>
        <point name="B">(1,15.2)<attractTo relativeToGraphScales>$l</attractTo></point>
        <point name="C">(1,16)<attractTo relativeToGraphScales>$l</attractTo></point>
        <point name="D">(1,16)<attractTo relativeToGraphScales threshold="0.03">$l</attractTo></point>
    </graph>
expect:
    renders:
        A: { coords: [1, 15.2] }
        B: { coords: [1.26, 12.6] }
        C: { coords: [1, 16] }
        D: { coords: [1.3, 13] }
steps:
    - do: navigate
      name: g
      to: [-20, 20, -200, 200]
      expect:
          renders:
              C: { coords: [1.3, 13] }
```

```yaml case
name: attractToConstraint attracts to where its constraint would put the point, when that is near
doenetML: |
    <graph>
        <line name="l" through="(0,0) (1,0)"/>
        <point name="Q">(3.2,0.3)<attractToConstraint><constrainTo>$l</constrainTo></attractToConstraint></point>
        <point name="R">(3.2,0.8)<attractToConstraint threshold="1"><constrainTo>$l</constrainTo></attractToConstraint></point>
    </graph>
expect:
    renders:
        Q: { coords: [3.2, 0] }
        R: { coords: [3.2, 0] }
steps:
    - do: drag
      name: Q
      to: [1, 0.6]
      expect:
          renders:
              Q: { coords: [1, 0.6] }
    - do: drag
      name: Q
      to: [1, -0.4]
      expect:
          renders:
              Q: { coords: [1, 0] }
```

```yaml case
name: attractToConstraint of a constraintUnion attracts to the nearest of its constraints, when near
doenetML: |
    <graph>
        <line name="l" through="(0,0) (1,0)"/>
        <point name="P">(3.2,0.3)<attractToConstraint><constraintUnion><constrainTo>$l</constrainTo><constrainToGrid dx="2" dy="2"/></constraintUnion></attractToConstraint></point>
    </graph>
expect:
    renders:
        P: { coords: [3.2, 0] }
steps:
    - do: drag
      name: P
      to: [4.1, 1.8]
      expect:
          renders:
              P: { coords: [4, 2] }
    - do: drag
      name: P
      to: [3.2, 1.3]
      expect:
          renders:
              P: { coords: [3.2, 1.3] }
```

```yaml case
name: attracted to an angle, only near it
doenetML: |
    <graph>
        <point name="A">(3,4)<attractToAngles>0</attractToAngles></point>
        <point name="B">(3,4)<attractToAngles threshold="5">0</attractToAngles></point>
    </graph>
expect:
    renders:
        A: { coords: [3, 4] }
        B: { coords: [5, 0] }
    references:
        - { ref: $A.constraintUsed, value: false }
        - { ref: $B.constraintUsed, value: true }
steps:
    - do: drag
      name: A
      to: [5, 0.2]
      expect:
          references:
              - { ref: $A.constraintUsed, value: true }
              - { ref: $A.y, value: 0 }
    - do: drag
      name: A
      to: [5, 0.4]
      expect:
          renders:
              A: { coords: [5, 0.4] }
expectedFailures:
    cells:
        ref: "#2962"
        reason: "attractToAngles isn't supported, and its point has no coordinates"
        fails:
            - "after the load: renders A: coords"
            - "after the load: renders B: coords"
            - "after the load: $A.constraintUsed is"
            - "after the load: $B.constraintUsed is"
            - 'after the load: unexpected error doenet-e0002 at "<attractToAngles>0</attractToAngles>"'
            - 'after the load: unexpected error doenet-e0002 at "<attractToAngles threshold=\"5\">0</attractToAngles>"'
            - "after step 1 (drag): $A.constraintUsed is"
            - "after step 1 (drag): $A.y is"
            - 'after step 1 (drag): unexpected error doenet-e0002 at "<attractToAngles>0</attractToAngles>"'
            - 'after step 1 (drag): unexpected error doenet-e0002 at "<attractToAngles threshold=\"5\">0</attractToAngles>"'
            - "after step 2 (drag): renders A: coords"
            - 'after step 2 (drag): unexpected error doenet-e0002 at "<attractToAngles>0</attractToAngles>"'
            - 'after step 2 (drag): unexpected error doenet-e0002 at "<attractToAngles threshold=\"5\">0</attractToAngles>"'
```

```yaml case
name: when the object moves, an attracted point is placed again from where it was written or a drag left it
doenetML: |
    <graph>
      <polygon name="pg" vertices="(0,0) (4,0) (4,4) (0,4)"/>
      <point name="B">(5.2,2)<attractTo threshold="1.5">$pg</attractTo></point>
      <circle name="c" center="(0,0)" radius="2"/>
      <point name="D">(3,0)<attractTo threshold="1.5">$c</attractTo></point>
    </graph>
expect:
    renders:
        B: { coords: [4, 2] }
        D: { coords: [2, 0] }
steps:
    - do: drag
      name: pg
      to: [[3, 0], [7, 0], [7, 4], [3, 4]]
      expect:
          renders:
              B: { coords: [5.2, 2] }
    - do: drag
      name: c
      to: [3, 1]
      expect:
          renders:
              D: { coords: [3, -1] }
    - do: drag
      name: B
      to: [2.5, 1]
      expect:
          renders:
              B: { coords: [3, 1] }
    - do: drag
      name: D
      to: [4, 4]
      expect:
          renders:
              D: { coords: [3.632455532033676, 2.8973665961010275] }
    - do: drag
      name: pg
      to: [[0.6, 0], [4.6, 0], [4.6, 4], [0.6, 4]]
      expect:
          renders:
              B: { coords: [3, 0] }
    - do: drag
      name: c
      to: [5, 4]
      expect:
          renders:
              D: { coords: [3.4430487335085456, 2.744650346010859] }
```

## References

### point.written-from-each-other: points may be written from each other, both ways, without a cycle

**Statement.** A point's coordinate may come from another point whose coordinate comes from the
first, as long as no coordinate comes from itself: `<point name="P1" x="$P2.y" y="2"/>` and
`<point name="P2" x="$P1.y" y="1"/>` are (1, 2) and (2, 1). Each can be dragged, and the other
follows. A coordinate may come from the point's own other coordinate,
`(3, 2$P.x+1)`.

```yaml case
name: two points written from each other
doenetML: <graph><point name="P1" x="$P2.y" y="2"/><point name="P2" x="$P1.y" y="1"/></graph>
expect:
    shows: "[graph: point, point]"
    renders:
        P1: { coords: [1, 2] }
        P2: { coords: [2, 1] }
steps:
    - do: drag
      name: P1
      to: [3, 4]
      expect:
          renders:
              P1: { coords: [3, 4] }
              P2: { coords: [4, 3] }
    - do: drag
      name: P2
      to: [5, 6]
      expect:
          renders:
              P1: { coords: [6, 5] }
              P2: { coords: [5, 6] }
```

```yaml case
name: the same, written as content
doenetML: <graph><point name="P1">($P2.y, 2)</point><point name="P2">($P1.y, 1)</point></graph>
expect:
    renders:
        P1: { coords: [1, 2] }
        P2: { coords: [2, 1] }
```

```yaml case
name: three points in a ring
doenetML: |
    <graph>
      <point name="A">($C.y, 7)</point>
      <point name="B">($A.y, -2)</point>
      <point name="C">($B.y, 5)</point>
    </graph>
expect:
    renders:
        A: { coords: [5, 7] }
        B: { coords: [7, -2] }
        C: { coords: [-2, 5] }
```

```yaml case
name: a coordinate written from the point's other coordinate
doenetML: <graph><point name="P1">(3, 2$P1.x+1)</point><point name="P2">(2$P2.y+1, 3)</point></graph>
expect:
    renders:
        P1: { coords: [3, 7] }
        P2: { coords: [7, 3] }
steps:
    - do: drag
      name: P1
      to: [-3, 5]
      expect:
          renders:
              P1: { coords: [-3, -5] }
              P2: { coords: [7, 3] }
    - do: drag
      name: P2
      to: [9, -7]
      expect:
          renders:
              P1: { coords: [-3, -5] }
              P2: { coords: [9, 4] }
expectedFailures:
    cells:
        ref: "#3328"
        reason: "the drag solves x from the dropped y: (2,5) where (-3,-5) is meant"
        fails:
            - "after step 1 (drag): renders P1: coords"
            - "after step 2 (drag): renders P1: coords"
```

```yaml case
name: a value read by one coordinate of a repeat's points reads their other coordinate
doenetML: |
    <number name="a">1</number>
    <graph><repeatForSequence name="r" length="3" indexName="i"><point name="P">($i + $a, $c)</point></repeatForSequence></graph>
    <number name="c"><sum>$r[1].P.x $r[2].P.x $r[3].P.x</sum></number>
    <p>$r[1].P $r[3].P</p>
expect:
    shows: "1 [graph] 9 (2, 9) (4, 9)"
```

```yaml case
name: a coordinate of a repeat's points reads their other coordinate, and a drag writes it
doenetML: |
    <list name="l">1 4 5</list>
    <setup><list name="xs" type="number">$r[1].P.x $r[2].P.x $r[3].P.x</list></setup>
    <graph><repeatForSequence name="r" from="1" to="3" indexName="i"><point name="P">($l[$i], <number fixed>$xs[$i] + 1</number>)</point></repeatForSequence></graph>
expect:
    shows: "1, 4, 5 [graph]"
    renders:
        r[2].P: { coords: [4, 5] }
steps:
    - do: drag
      name: r[2].P
      to: [6, 3]
      expect:
          shows: "1, 6, 5 [graph]"
          renders:
              r[1].P: { coords: [1, 2] }
              r[2].P: { coords: [6, 7] }
              r[3].P: { coords: [5, 6] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - "after the load: renders r[2].P: it does not resolve"
            - 'after step 1 (drag): Error: "r[2].P" does not resolve'
    cells:
        ref: "#3818, #3812"
        reason: "$l[$i] of an untyped list reads entry i-1, and a point with a fixed coordinate refuses the drag: the list stays 1, 4, 5"
        fails:
            - "after the load: renders r[2].P: coords"
            - "after step 1 (drag): shows"
            - "after step 1 (drag): renders r[1].P: coords"
            - "after step 1 (drag): renders r[2].P: coords"
            - "after step 1 (drag): renders r[3].P: coords"
```

### point.reference: a reference to a point is the point; a copy is a new point

**Statement.** `$P` and `<point extend="$P"/>` are the point again (REFERENCES-1.2,
REFERENCES-1.4): dragging either moves both, and a coordinate written on an extend replaces the
source's (REFERENCES-1.5). A `copy="$P"` is a point of its own, starting where `P` is written
(COPIES-1.1). The cases, on points, are under those principles.

## Label

### point.label: a point's label

**Statement.** A `<label>` child labels the point, and `labelIsName` labels it with its name.
`$P.label` is the label's text. In a graph, the label is drawn beside the point, with any math in
it typeset; the color it is drawn in is its style's (INHERITANCE-1.11). A label may be written
from the point's own coordinates, and follows them as they change.

```yaml case
name: a label child
doenetML: <graph><point name="B">(3,4)<label>here</label></point></graph>
expect:
    references:
        - { ref: $B.label, value: "here" }
```

```yaml case
name: a label written from another point's label
doenetML: |
    <graph><point name="P1"><label>P</label>(5,6)</point><point name="P2">(1,3)<label>$P1.label'</label></point></graph>
expect:
    references:
        - { ref: $P1.label, value: "P" }
        - { ref: $P2.label, value: "P'" }
```

```yaml case
name: labelIsName
doenetML: <graph><point name="A" labelIsName>(1,2)</point></graph>
expect:
    references:
        - { ref: $A.label, value: "A" }
expectedFailures:
    cells:
        ref: "#2984"
        reason: "a point has no label property: $A.label is a number with no value"
        fails:
            - "after the load: $A.label is"
```

```yaml case
name: a label written from the point's own coordinates
doenetML: |
    <graph><point name="P">(1,2)<label>$P.x</label></point></graph>
    <p name="l">$P.label</p>
expect:
    showsOf:
        - { name: l, shows: "1" }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          showsOf:
              - { name: l, shows: "3" }
```

```yaml case
name: a label is drawn beside the point
doenetML: <graph><point name="P">(1,2)<label>A</label></point></graph>
expect:
    renders:
        P: { label: A, labelHasLatex: false }
```

```yaml case
name: a label with math is typeset
doenetML: <graph><point name="P">(1,2)<label><m>\alpha^2</m></label></point></graph>
expect:
    renders:
        P: { label: '\(\alpha^2\)', labelHasLatex: true }
```

### point.label-position: `labelPosition` places the label around the point

**Statement.** `labelPosition` says where a point's label is drawn: `upperRight` (the default),
`upperLeft`, `lowerRight`, `lowerLeft`, `top`, `bottom`, `left` or `right`, in any case, with any
spaces around it ignored.

```yaml case
name: the default and a position written
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q" labelPosition="lowerLeft">(3,4)</point>
    </graph>
expect:
    shows: "[graph: point, point]"
    renders:
        P: { labelPosition: upperright }
        Q: { labelPosition: lowerleft }
```

```yaml case
name: every position, in any case
doenetML: |
    <graph>
      <point name="A" labelPosition="UPPERLEFT">(1,1)</point>
      <point name="B" labelPosition="upperright">(2,2)</point>
      <point name="C" labelPosition="LowerRight">(3,3)</point>
      <point name="D" labelPosition="lowerleft">(4,4)</point>
      <point name="E" labelPosition="Top">(5,5)</point>
      <point name="F" labelPosition="BOTTOM">(6,6)</point>
      <point name="G" labelPosition="left">(7,7)</point>
      <point name="H" labelPosition="Right">(8,8)</point>
    </graph>
expect:
    renders:
        A: { labelPosition: upperleft }
        B: { labelPosition: upperright }
        C: { labelPosition: lowerright }
        D: { labelPosition: lowerleft }
        E: { labelPosition: top }
        F: { labelPosition: bottom }
        G: { labelPosition: left }
        H: { labelPosition: right }
```

```yaml case
name: spaces around a position are ignored
doenetML: <graph><point name="P" labelPosition="  upperLeft   ">(1,2)</point></graph>
expect:
    renders:
        P: { labelPosition: upperleft }
```

```yaml case
name: a position and a label read from inputs follow them
doenetML: |
    <graph><point name="P" labelPosition="$labelPos"><label>$label</label>(1,2)</point></graph>
    <textInput name="label" prefill="A"/>
    <choiceInput inline preselectChoice="1" name="labelPos">
      <choice>upperRight</choice>
      <choice>upperLeft</choice>
      <choice>lowerRight</choice>
      <choice>lowerLeft</choice>
    </choiceInput>
expect:
    renders:
        P: { label: A, labelPosition: upperright }
steps:
    - do: typeText
      name: label
      value: B
      expect:
          renders:
              P: { label: B, labelPosition: upperright }
    - do: choose
      name: labelPos
      text: upperLeft
      expect:
          renders:
              P: { label: B, labelPosition: upperleft }
    - do: choose
      name: labelPos
      text: lowerRight
      expect:
          renders:
              P: { labelPosition: lowerright }
    - do: choose
      name: labelPos
      text: lowerLeft
      expect:
          renders:
              P: { labelPosition: lowerleft }
expectedFailures:
    cells:
        ref: "#3010"
        reason: "a labelPosition given by a reference stays the default; preselectChoice is an unsupported attribute (#2995)"
        fails:
            - 'after the load: unexpected error cells-unsupported-attribute at "<choiceInput inline preselectChoice=\"1\" name=\"labelPos\">'
            - 'after step 1 (typeText): unexpected error cells-unsupported-attribute at "<choiceInput inline preselectChoice=\"1\" name=\"labelPos\">'
            - "after step 2 (choose): renders P: labelPosition"
            - 'after step 2 (choose): unexpected error cells-unsupported-attribute at "<choiceInput inline preselectChoice=\"1\" name=\"labelPos\">'
            - "after step 3 (choose): renders P: labelPosition"
            - 'after step 3 (choose): unexpected error cells-unsupported-attribute at "<choiceInput inline preselectChoice=\"1\" name=\"labelPos\">'
            - "after step 4 (choose): renders P: labelPosition"
            - 'after step 4 (choose): unexpected error cells-unsupported-attribute at "<choiceInput inline preselectChoice=\"1\" name=\"labelPos\">'
```

## Drawing

### point.drawn: in a graph, a point is drawn as a marker at its coordinates

**Statement.** A point in a graph is drawn as a marker at its coordinates, with its label, if it has
one, beside it. With nothing written but its coordinates, it has no label and a reader can drag it.
A graph draws its points in the order written, and a hidden point not at all.

**Note.** An `<endpoint>` and an `<equilibriumPoint>` are drawn as points too: an open endpoint,
and an equilibrium point that isn't stable, as an open marker. That is their tags' business, and
their cases are kept here until those tags have specs of their own. An entry of a
`<list type="point">` is drawn as a point by LISTS-2.8, whose case it is.

```yaml case
name: a plain point
doenetML: <graph><point name="P">(1,2)</point></graph>
expect:
    shows: "[graph: point]"
    renders:
        P:
            kind: point
            coords: [1, 2]
            label: ""
            labelHasLatex: false
            labelPosition: upperright
            movable: true
```

```yaml case
name: points in a graph, in the order written
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <circle/>
      <point name="Q" hide>(3,4)</point>
      <point name="R">(5,6)</point>
    </graph>
expect:
    shows: "[graph: point, circle, point]"
    renders:
        P: { coords: [1, 2] }
        R: { coords: [5, 6] }
```

```yaml case
name: an endpoint and an equilibrium point are drawn as points
doenetML: |
    <graph>
      <endpoint name="E">(1,2)</endpoint>
      <equilibriumPoint name="Q">(3,4)</equilibriumPoint>
    </graph>
expect:
    shows: "[graph: point, point]"
    renders:
        E: { kind: point, coords: [1, 2], movable: true }
        Q: { kind: point, coords: [3, 4], movable: true }
```

```yaml case
name: an open endpoint and an unstable equilibrium point are drawn open
doenetML: |
    <graph>
      <endpoint name="E">(1,2)</endpoint>
      <endpoint name="F" open>(3,4)</endpoint>
      <equilibriumPoint name="Q">(5,6)</equilibriumPoint>
      <equilibriumPoint name="R" stable="false">(7,8)</equilibriumPoint>
    </graph>
expect:
    renders:
        E: { style: { filled: true } }
        F: { style: { filled: false } }
        Q: { style: { filled: true } }
        R: { style: { filled: false } }
```

### point.style: a point is drawn in the style its `styleNumber` selects, style 1 by default

**Statement.** A point is drawn in its style, as every graphical object is (INHERITANCE-1.11);
what is a point's own is its marker. Its style gives the marker's color (`markerColor`, and
`markerColorDarkMode` in the dark theme), its shape (`markerStyle`), its size (`markerSize`, 5 in
the styles that come with DoenetML) and its opacity (`markerOpacity`). The shape, the size and
whether it is filled (`markerFilled`) may be written on the point; its colors and its opacity are its
style's only (INHERITANCE-1.11). The shapes are `circle`, `square`, `triangle` (also written `triangleUp`),
`triangleDown`, `triangleLeft`, `triangleRight`, `diamond`, `cross` and `plus`. A marker is drawn
filled, but not with `markerFilled="false"`, and a `cross` or a `plus`, which has no inside, never.

```yaml case
name: every marker shape, and which are filled
doenetML: |
    <graph>
      <point name="a" markerStyle="circle">(1,1)</point>
      <point name="b" markerStyle="square">(2,2)</point>
      <point name="c" markerStyle="triangle">(3,3)</point>
      <point name="d" markerStyle="triangleDown">(4,4)</point>
      <point name="e" markerStyle="triangleLeft">(5,5)</point>
      <point name="f" markerStyle="triangleRight">(6,6)</point>
      <point name="g" markerStyle="diamond">(7,7)</point>
      <point name="h" markerStyle="cross">(8,8)</point>
      <point name="i" markerStyle="plus">(9,9)</point>
    </graph>
expect:
    renders:
        a: { style: { markerStyle: circle, filled: true } }
        b: { style: { markerStyle: square, filled: true } }
        c: { style: { markerStyle: triangle, filled: true } }
        d: { style: { markerStyle: triangledown, filled: true } }
        e: { style: { markerStyle: triangleleft, filled: true } }
        f: { style: { markerStyle: triangleright, filled: true } }
        g: { style: { markerStyle: diamond, filled: true } }
        h: { style: { markerStyle: cross, filled: false } }
        i: { style: { markerStyle: plus, filled: false } }
```

```yaml case
name: triangleUp is triangle
doenetML: |
    <graph>
      <point name="P" markerStyle="triangleUp">(1,1)</point>
      <point name="Q" markerStyle="triangle">(2,2)</point>
    </graph>
expect:
    renders:
        P: { style: { markerStyle: triangle } }
        Q: { style: { markerStyle: triangle } }
```

```yaml case
name: markerFilled="false" draws an open marker, and a size written replaces the style's
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q" markerFilled="false">(3,4)</point>
      <point name="R" markerSize="9">(5,6)</point>
    </graph>
expect:
    renders:
        P: { style: { markerSize: 5, filled: true } }
        Q: { style: { markerColor: "#1f5dff", filled: false } }
        R: { style: { markerSize: 9 } }
```
