# `<cobwebPolyline>`

What a `<cobwebPolyline>` does: the cobweb diagram of iterating a function, whose vertices a reader
places one after another and which says which of them are right. This is a tag spec
([README](README.md)): each statement has an id from what it says, `cobwebPolyline.vertices`, and
under it the cases that check it, run on the JavaScript core and the cells core. What every
graphical object shares (its style, its label, `hide`, a reference, a reload) is stated by the
principles. The iterates of a function as a list, with no diagram, are a
[`<functionIterates>`](functionIterates.md).

A result reads as the principle cases do: `renders` is what the cobweb is drawn as in a graph, its
`vertices`, the points its function's curve passes through (`passesThrough`), and its last vertex,
the one a reader has a handle on: whether they can drag it (`lastVertexMovable`) and what it is
labeled with (`lastVertexLabel`). A `drag` step takes the last vertex by its number (`part: 2`).

## The diagram

### cobwebPolyline.drawing: the function's curve, the diagonal, and a path through the vertices

**Statement.** In a graph a cobweb draws the curve of its `function`, the diagonal, and the path
through its vertices in its style's line. The last vertex has a handle, labeled with what it stands
for: `(x_0,0)` for the first, then `(x_0, x_1)` on the curve and `(x_1, x_1)` on the diagonal, and
so on, with the cobweb's `variable`, `x` unless written, for the `x`. Outside a graph it draws
nothing.

```yaml case
name: the curve, the path in its style, and each last vertex's label
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph>
      <cobwebPolyline name="a" function="$f" initialPoint="(4,0)" lockToSolution/>
      <cobwebPolyline name="b" function="$f" initialPoint="(4,0)" lockToSolution numPoints="2" styleNumber="2"/>
      <cobwebPolyline name="c" function="$f" initialPoint="(4,0)" lockToSolution numPoints="3" variable="z"/>
      <cobwebPolyline name="d" function="$f" initialPoint="(4,0)" lockToSolution numPoints="4"/>
    </graph>
expect:
    shows: "[graph: cobwebPolyline, cobwebPolyline, cobwebPolyline, cobwebPolyline]"
    renders:
        a: { vertices: [[4, 0]], lastVertexLabel: "(x_0,0)", lastVertexMovable: true, passesThrough: [[2, 1], [-6, -3]] }
        b: { vertices: [[4, 0], [4, 2]], lastVertexLabel: "(x_{0}, x_{1})", style: { lineColor: "#D4042D", lineWidth: 2, lineStyle: solid } }
        c: { vertices: [[4, 0], [4, 2], [2, 2]], lastVertexLabel: "(z_{1}, z_{1})" }
        d: { vertices: [[4, 0], [4, 2], [2, 2], [2, 1]], lastVertexLabel: "(x_{1}, x_{2})" }
```

```yaml case
principle: DIAGNOSTICS-2.1
name: outside a graph it draws nothing
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <cobwebPolyline name="a" function="$f" numPoints="2" initialPoint="(4,0)" lockToSolution/><p name="p">$a.vertices</p>
expect:
    shows: "(4,0), (4,2)"
```

```yaml case
principle: DIAGNOSTICS-2.1
name: one in a paragraph has a warning
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <p><cobwebPolyline function="$f"/></p>
expect:
    diagnostics: [{ level: warning, marks: '<cobwebPolyline function="$f"/>' }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "<cobwebPolyline function=\"$f\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p><cobwebPolyline function=\"$f\"/></p>"'
    cells:
        ref: "#4061"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<cobwebPolyline function=\"$f\"/>"'
```

```yaml case
principle: INHERITANCE-1.9
name: a cobweb's label
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f"><label>w</label></cobwebPolyline></graph>
    <p name="p">$a.label</p>
expect:
    showsOf: [{ name: p, shows: w }]
    renders:
        a: { label: w }
expectedFailures:
    cells:
        ref: "#5535"
        reason: "its label is not sent"
        fails:
            - "after the load: renders a: label"
```

```yaml case
principle: PROPERTIES-2.1
name: its variable is a property, x when it isn't written
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f"/><cobwebPolyline name="b" function="$f" variable="z"/></graph>
    <p name="p">$a.variable $b.variable</p>
expect:
    showsOf: [{ name: p, shows: x z }]
```

### cobwebPolyline.function-missing: with no `function` it is an error

**Statement.** A cobweb iterates its `function`: with none written it is an error at the tag
(DIAGNOSTICS-2.1), as a `<functionIterates>` is (functionIterates.function), and the rest of the
document is made (DIAGNOSTICS-2.5).

```yaml case
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.5]
name: no function, with one vertex
doenetML: <graph><cobwebPolyline name="a"/></graph><p name="p">c</p>
expect:
    showsOf: [{ name: p, shows: c }]
    diagnostics:
        - { level: error, marks: '<cobwebPolyline name="a"/>' }
expectedFailures:
    js:
        ref: "#5533"
        reason: "no error at a cobweb with no function"
        fails:
            - 'after the load: no error at "<cobwebPolyline name=\"a\"/>"'
    cells:
        ref: "#5533"
        reason: "no error at a cobweb with no function"
        fails:
            - 'after the load: no error at "<cobwebPolyline name=\"a\"/>"'
```

```yaml case
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.5]
name: no function, with three
doenetML: <graph><cobwebPolyline name="a" numPoints="3"/></graph><p name="p">c</p>
expect:
    showsOf: [{ name: p, shows: c }]
    diagnostics:
        - { level: error, marks: '<cobwebPolyline name="a" numPoints="3"/>' }
expectedFailures:
    js:
        ref: "#5533"
        reason: "the document stops loading"
        fails:
            - "does not load: Error: globalDependencyValues.f is not a function"
    cells:
        ref: "#5533"
        reason: "no error at a cobweb with no function"
        fails:
            - 'after the load: no error at "<cobwebPolyline name=\"a\" numPoints=\"3\"/>"'
```

## Vertices

### cobwebPolyline.vertices: `numPoints` vertices, the first at `initialPoint`

**Statement.** A cobweb has `numPoints` vertices, 1 unless written. It is a whole number: one that
isn't whole is rounded, with no diagnostic (ATTRIBUTES-1.1). One written below 0, or that is no
number, is an error at `numPoints`, read as not written (DIAGNOSTICS-2.8), and a blank one, as an
empty input gives, is read as not written too. The first is `initialPoint`, the origin unless
written. Each after it starts at `defaultPoint`, or, with none written, at the center of the graph,
until a reader places it. `vertices` is their list, `numVertices` and `numPoints` how many there
are, and `initialPoint` the first. `numPoints` may change: more vertices appear at the end, fewer go
from the end, and one that comes back is where the reader had left it.

```yaml case
name: where the vertices start
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph xMin="0" xMax="4" yMin="-2" yMax="10">
      <cobwebPolyline name="a" function="$f"/>
      <cobwebPolyline name="b" function="$f" numPoints="3" initialPoint="(4,1)"/>
      <cobwebPolyline name="c" function="$f" numPoints="3" initialPoint="(4,1)" defaultPoint="(3,7)"/>
      <cobwebPolyline name="d" function="$f" numPoints="0"/>
    </graph>
    <p name="p">$a.numPoints $b.numVertices $d.numVertices | $b.initialPoint | $c.vertices</p>
expect:
    renders:
        a: { vertices: [[0, 0]] }
        b: { vertices: [[4, 1], [2, 4], [2, 4]] }
        c: { vertices: [[4, 1], [3, 7], [3, 7]] }
        d: { vertices: [], lastVertexMovable: false }
    showsOf: [{ name: p, shows: "1 3 0 | (4,1) | (4,1), (3,7), (3,7)" }]
```

```yaml case
principle: ATTRIBUTES-1.1
name: a numPoints that isn't whole is rounded
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f" numPoints="2.6" initialPoint="(4,0)" lockToSolution/></graph>
expect:
    renders:
        a: { vertices: [[4, 0], [4, 2], [2, 2]] }
expectedFailures:
    js:
        ref: "#5534"
        reason: "the document stops loading"
        fails:
            - "does not load: Error: Invalid array length"
    cells:
        ref: "#5534"
        reason: "the number of vertices is not rounded"
        fails:
            - "after the load: renders a: vertices"
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a numPoints below 0 is an error, read as not written
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f" numPoints="-1"/></graph>
expect:
    renders:
        a: { vertices: [[0, 0]] }
    diagnostics:
        - { level: error, marks: numPoints="-1" }
expectedFailures:
    js:
        ref: "#5534"
        reason: "it has no vertices, and no error"
        fails:
            - "after the load: renders a: vertices"
            - 'after the load: no error at "numPoints=\"-1\""'
    cells:
        ref: "#5534"
        reason: "it has no vertices, and no error"
        fails:
            - "after the load: renders a: vertices"
            - 'after the load: no error at "numPoints=\"-1\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a numPoints that is no number is an error, read as not written
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f" numPoints="x"/></graph>
expect:
    renders:
        a: { vertices: [[0, 0]] }
    references: [{ ref: $a.numPoints, value: 1 }]
    diagnostics:
        - { level: error, marks: numPoints="x" }
expectedFailures:
    js:
        ref: "#5534"
        reason: "no error"
        fails:
            - 'after the load: no error at "numPoints=\"x\""'
    cells:
        ref: "#5534"
        reason: "it has no vertices, a number of NaN, and no error"
        fails:
            - "after the load: renders a: vertices"
            - "after the load: $a.numPoints is"
            - 'after the load: no error at "numPoints=\"x\""'
```

```yaml case
name: a numPoints from an empty input is read as not written
doenetML: |
    <setup><function name="f">x/2</function></setup><mathInput name="n"/>
    <graph><cobwebPolyline name="a" function="$f" numPoints="$n" initialPoint="(4,0)" lockToSolution/></graph>
    <p name="p">$a.vertices | $a.numPoints</p>
expect:
    showsOf: [{ name: p, shows: "(4,0) | 1" }]
    diagnostics: [{ level: info, marks: 'numPoints="$n"' }]
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "(4,0), (4,2) | 2" }] } }
    - { do: typeMath, name: n, value: "", expect: { showsOf: [{ name: p, shows: "(4,0) | 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
    cells:
        ref: "#5589, #5180"
        reason: "a blank count gives 17 blank vertices more; no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "numPoints=\"$n\""'
            - "after step 2 (typeMath): p shows"
```

```yaml case
principle: SAVING-2.1
name: a vertex added, placed, taken away and brought back is where it was left, after a reload too
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <number name="n">1</number>
    <updateValue name="add" target="$n" newValue="$n+1" type="number"/><updateValue name="del" target="$n" newValue="$n-1" type="number"/>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="(4,0)" numPoints="$n"/></graph>
expect:
    renders: { a: { vertices: [[4, 0]] } }
steps:
    - { do: click, name: add, expect: { renders: { a: { vertices: [[4, 0], [0, 0]] } } } }
    - { do: drag, name: a, part: 2, to: [-3, 5], expect: { renders: { a: { vertices: [[4, 0], [-3, 5]] } } } }
    - { do: click, name: del, expect: { renders: { a: { vertices: [[4, 0]] } } } }
    - { do: click, name: add, expect: { renders: { a: { vertices: [[4, 0], [-3, 5]] } } } }
    - { do: reload, expect: { renders: { a: { vertices: [[4, 0], [-3, 5]] } } } }
    - { do: click, name: add, expect: { renders: { a: { vertices: [[4, 0], [-3, 5], [0, 0]] } } } }
```

```yaml case
name: a hundred vertices
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="(0.9,0)" numPoints="100" lockToSolution/></graph>
    <p name="p">$a.numVertices $a.vertices[2] $a.vertices[51] $a.vertices[100]</p>
expect:
    showsOf: [{ name: p, shows: "100 (0.9,0.81) (0,0) (0,0)" }]
```

### cobwebPolyline.drag: a reader drags the last vertex

**Statement.** A reader drags a cobweb by its last vertex alone, wherever they like; the others
stay. A drag of the first vertex, while it is the only one, goes to what `initialPoint` is written
from: a point, constrained or attracted as it is, or an input (INTERACTION-1.2).
`draggable="false"`, `fixed`, `fixLocation` and `verticesDraggable="false"` each stop the drag. A
reload keeps where each vertex is.

```yaml case
principle: INTERACTION-1.2
name: the first vertex, from a point attracted to a grid, from an input, and from nothing
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <point name="P" x="-1.5" y="0"><attractToGrid dx="0.2" xThreshold="0.05"/></point><mathInput name="mi" prefill="4"/>
    <graph>
      <cobwebPolyline name="a" function="$f" initialPoint="$P"/>
      <cobwebPolyline name="b" function="$f" initialPoint="($mi,1)"/>
      <cobwebPolyline name="c" function="$f"/>
    </graph>
expect:
    renders:
        a: { vertices: [[-1.5, 0]] }
        b: { vertices: [[4, 1]] }
        c: { vertices: [[0, 0]] }
    diagnostics:
        - { level: info, marks: 'initialPoint="($mi,1)"' }
steps:
    - { do: drag, name: a, part: 1, to: [0.98, 0], expect: { renders: { a: { vertices: [[1, 0]] } }, references: [{ ref: $P, value: "(1,0)" }] } }
    - { do: drag, name: b, part: 1, to: [2, 5], expect: { renders: { b: { vertices: [[2, 5]] } }, references: [{ ref: $mi, value: 2 }] } }
    - { do: drag, name: c, part: 1, to: [3, 1], expect: { renders: { c: { vertices: [[3, 1]] } } } }
    - { do: reload, expect: { renders: { a: { vertices: [[1, 0]] }, b: { vertices: [[2, 5]] }, c: { vertices: [[3, 1]] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "initialPoint=\"($mi,1)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "initialPoint=\"($mi,1)\""'
```

```yaml case
principle: SAVING-2.1
name: each vertex placed in turn is kept through a reload
doenetML: |
    <setup><function name="f">x/2</function></setup><mathInput name="n" prefill="1"/>
    <graph><cobwebPolyline name="a" function="$f" numPoints="$n"/></graph>
expect:
    renders: { a: { vertices: [[0, 0]] } }
    diagnostics: [{ level: info, marks: 'numPoints="$n"' }]
steps:
    - { do: drag, name: a, part: 1, to: [2, 0], expect: { renders: { a: { vertices: [[2, 0]] } } } }
    - { do: typeMath, name: n, value: "2", expect: {} }
    - { do: drag, name: a, part: 2, to: [2, 3], expect: { renders: { a: { vertices: [[2, 0], [2, 3]] } } } }
    - { do: typeMath, name: n, value: "3", expect: {} }
    - { do: drag, name: a, part: 3, to: [-1, 1], expect: { renders: { a: { vertices: [[2, 0], [2, 3], [-1, 1]] } } } }
    - { do: reload, expect: { renders: { a: { vertices: [[2, 0], [2, 3], [-1, 1]] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
```

```yaml case
principle: [INHERITANCE-1.1, INHERITANCE-1.3]
name: draggable, fixed and verticesDraggable each stop the drag
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph>
      <cobwebPolyline name="a" function="$f" numPoints="2" draggable="false"/>
      <cobwebPolyline name="b" function="$f" numPoints="2" fixed/>
      <cobwebPolyline name="c" function="$f" numPoints="2" verticesDraggable="false"/>
      <cobwebPolyline name="free" function="$f" numPoints="2"/>
    </graph>
expect:
    renders:
        a: { lastVertexMovable: false }
        b: { lastVertexMovable: false }
        c: { lastVertexMovable: false }
        free: { lastVertexMovable: true }
steps:
    - { do: drag, name: a, part: 2, to: [3, 7], expect: { renders: { a: { vertices: [[0, 0], [0, 0]] } } } }
    - { do: drag, name: b, part: 2, to: [3, 7], expect: { renders: { b: { vertices: [[0, 0], [0, 0]] } } } }
    - { do: drag, name: c, part: 2, to: [3, 7], expect: { renders: { c: { vertices: [[0, 0], [0, 0]] } } } }
    - { do: drag, name: free, part: 2, to: [3, 7], expect: { renders: { free: { vertices: [[0, 0], [3, 7]] } } } }
expectedFailures:
    js:
        ref: "#5559"
        reason: "the vertex verticesDraggable holds has a handle that looks draggable"
        fails:
            - "after the load: renders c: lastVertexMovable"
    cells:
        ref: "#5559"
        reason: "the vertex verticesDraggable holds has a handle that looks draggable"
        fails:
            - "after the load: renders c: lastVertexMovable"
```

```yaml case
principle: INHERITANCE-1.2
name: fixLocation stops the drag
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph>
      <cobwebPolyline name="a" function="$f" numPoints="2" fixLocation/>
      <cobwebPolyline name="free" function="$f" numPoints="2"/>
    </graph>
expect:
    renders: { a: { lastVertexMovable: false } }
steps:
    - { do: drag, name: a, part: 2, to: [3, 7], expect: { renders: { a: { vertices: [[0, 0], [0, 0]] } } } }
    - { do: drag, name: free, part: 2, to: [3, 7], expect: { renders: { free: { vertices: [[0, 0], [3, 7]] } } } }
expectedFailures:
    cells:
        ref: "#5562"
        reason: "the vertex moves"
        fails:
            - "after step 1 (drag): renders a: vertices"
```

### cobwebPolyline.attraction: a vertex near where it belongs goes there

**Statement.** Where a vertex after the first belongs is worked out from the one before it, where
that one is: the second, the fourth and so on belong at the function's value above or below it,
`(x, f(x))`, and the third, the fifth and so on on the diagonal beside it, `(y, y)`. A vertex at most
`attractThreshold`, 0.5 unless written, from where it belongs is there (INTERACTION-2.5); any other
stays where the reader placed it. When where it belongs changes, how near it is goes by where the reader placed
it, not by where it was drawn.

```yaml case
principle: INTERACTION-2.3
name: a cobweb built step by step, each vertex wrong, then near enough
doenetML: |
    <setup><function name="f">1/3*x*(3-x)+x</function></setup>
    <mathInput name="n" prefill="2"/>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="(1,0)" numPoints="$n" attractThreshold="0.2"/></graph>
    <p name="p">$a.vertices</p>
expect:
    showsOf: [{ name: p, shows: "(1,0), (0,0)" }]
    diagnostics: [{ level: info, marks: 'numPoints="$n"' }]
steps:
    - { do: drag, name: a, part: 2, to: [3, 4], expect: { showsOf: [{ name: p, shows: "(1,0), (3,4)" }] } }
    - { do: drag, name: a, part: 2, to: [1, 1.4], expect: { showsOf: [{ name: p, shows: "(1,0), (1,1.4)" }] } }
    - { do: drag, name: a, part: 2, to: [1, 1.6], expect: { showsOf: [{ name: p, shows: "(1,0), (1,1.67)" }] } }
    - { do: typeMath, name: n, value: "3", expect: {} }
    - { do: drag, name: a, part: 3, to: [1.6, 1.6], expect: { showsOf: [{ name: p, shows: "(1,0), (1,1.67), (1.67,1.67)" }] } }
    - { do: typeMath, name: n, value: "4", expect: {} }
    - { do: drag, name: a, part: 4, to: [1.6, 2.4], expect: { showsOf: [{ name: p, shows: "(1,0), (1,1.67), (1.67,1.67), (1.67,2.41)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
```

```yaml case
name: attractThreshold is 0.5 when it isn't written, and is a property
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="(4,0)" numPoints="2"/></graph>
expect:
    references: [{ ref: $a.attractThreshold, value: 0.5 }]
steps:
    - { do: drag, name: a, part: 2, to: [4, 2.6], expect: { renders: { a: { vertices: [[4, 0], [4, 2.6]] } } } }
    - { do: drag, name: a, part: 2, to: [4, 2.4], expect: { renders: { a: { vertices: [[4, 0], [4, 2]] } } } }
```

```yaml case
name: a vertex near enough is where the reader placed it once it belongs elsewhere
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><point name="P">(4,0)</point><cobwebPolyline name="a" function="$f" initialPoint="$P" numPoints="2"/></graph>
expect:
    renders: { a: { vertices: [[4, 0], [0, 0]] } }
steps:
    - { do: drag, name: a, part: 2, to: [4, 2.4], expect: { renders: { a: { vertices: [[4, 0], [4, 2]] } } } }
    - { do: drag, name: P, to: [10, 0], expect: { renders: { a: { vertices: [[10, 0], [4, 2.4]] } } } }
    - { do: drag, name: P, to: [4, 0], expect: { renders: { a: { vertices: [[4, 0], [4, 2]] } } } }
```

### cobwebPolyline.lock: with `lockToSolution` every vertex is where it belongs

**Statement.** With `lockToSolution` each vertex after the first is where it belongs, wherever a
reader drags it, and follows the initial point. `lockToSolution` may be read from a boolean input,
and follows it (ATTRIBUTES-1.2); it is a property, `false` unless written (PROPERTIES-2.1).
`initialPoint` may be a number, the `x` of a point on the horizontal axis, as an input that holds
`0.9` gives: it is `(0.9, 0)`. While it is a blank, every vertex is blank but for a `y` of 0 on the
first (VALUES-2.3).

```yaml case
principle: [VALUES-2.3, DIAGNOSTICS-2.9]
name: an initial point from an input that is empty, a number and a point
doenetML: |
    <setup><function name="f">x^2</function></setup><mathInput name="x0"/>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="$x0" numPoints="4" lockToSolution/></graph>
    <p name="p">$a.vertices</p>
expect:
    showsOf: [{ name: p, shows: "(＿,0), (＿,＿), (＿,＿), (＿,＿)" }]
    diagnostics: [{ level: info, marks: 'initialPoint="$x0"' }]
steps:
    - { do: typeMath, name: x0, value: "0.5", expect: { showsOf: [{ name: p, shows: "(0.5,0), (0.5,0.25), (0.25,0.25), (0.25,0.0625)" }] } }
    - { do: typeMath, name: x0, value: "(2,3)", expect: { showsOf: [{ name: p, shows: "(2,3), (2,4), (4,4), (4,16)" }] } }
expectedFailures:
    js:
        ref: "#3210, #3949"
        reason: "the vertices computed from a blank are NaN; no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "initialPoint=\"$x0\""'
    cells:
        ref: "#5535, #5180"
        reason: "the vertices computed from a blank are NaN; no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "initialPoint=\"$x0\""'
```

```yaml case
name: a drag leaves each vertex where it belongs, and iterates may grow without bound
doenetML: |
    <setup><function name="f">x^2</function></setup><mathInput name="x0" prefill="1.1"/>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="($x0,0)" numPoints="2" lockToSolution/><cobwebPolyline name="b" function="$f" initialPoint="($x0,0)" numPoints="50" lockToSolution/><cobwebPolyline name="free" function="$f" initialPoint="(2,0)" numPoints="2"/></graph>
    <p name="p">$b.vertices[50]</p>
expect:
    renders: { a: { vertices: [[1.1, 0], [1.1, 1.21]] } }
    showsOf: [{ name: p, shows: "(\\infty,\\infty)" }]
    diagnostics:
        - { level: info, marks: 'initialPoint="($x0,0)"' }
        - { level: info, marks: 'initialPoint="($x0,0)"' }
steps:
    - { do: drag, name: a, part: 2, to: [5, 5], expect: { renders: { a: { vertices: [[1.1, 0], [1.1, 1.21]] } } } }
    - { do: drag, name: free, part: 2, to: [5, 5], expect: { renders: { free: { vertices: [[2, 0], [5, 5]] } } } }
    - { do: typeMath, name: x0, value: "3", expect: { renders: { a: { vertices: [[3, 0], [3, 9]] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "initialPoint=\"($x0,0)\""'
            - 'after step 1 (drag): no info at "initialPoint=\"($x0,0)\""'
            - 'after step 2 (drag): no info at "initialPoint=\"($x0,0)\""'
            - 'after step 3 (typeMath): no info at "initialPoint=\"($x0,0)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "initialPoint=\"($x0,0)\""'
            - 'after step 1 (drag): no info at "initialPoint=\"($x0,0)\""'
            - 'after step 2 (drag): no info at "initialPoint=\"($x0,0)\""'
            - 'after step 3 (typeMath): no info at "initialPoint=\"($x0,0)\""'
```

```yaml case
principle: ATTRIBUTES-1.2
name: lockToSolution from a boolean input follows it
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <booleanInput name="L" prefill="true"/>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="(4,0)" numPoints="2" lockToSolution="$L"/></graph>
    <p name="p">$a.vertices</p>
expect:
    showsOf: [{ name: p, shows: "(4,0), (4,2)" }]
steps:
    - { do: setBoolean, name: L, value: false, expect: { showsOf: [{ name: p, shows: "(4,0), (0,0)" }] } }
expectedFailures:
    cells:
        ref: "#3010"
        reason: "lockToSolution takes no reference, and there is no cobweb"
        fails:
            - "after the load: p shows"
            - 'unexpected error doenet-e0090 at "lockToSolution=\"$L\""'
            - "after step 1 (setBoolean): p shows"
```

```yaml case
principle: PROPERTIES-2.1
name: lockToSolution is a property
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f"/><cobwebPolyline name="b" function="$f" lockToSolution/></graph>
    <p name="p">$a.lockToSolution $b.lockToSolution</p>
expect: { showsOf: [{ name: p, shows: "false true" }] }
expectedFailures:
    js:
        ref: "#5591"
        reason: "it is no property"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0106 at "$a.lockToSolution"'
            - 'after the load: unexpected error doenet-e0106 at "$b.lockToSolution"'
```

## Grading

### cobwebPolyline.correct: `correctVertices` says which vertices are where they belong

**Statement.** Every vertex after the first is graded: `correctVertices` has a boolean for each,
`numGradedVertices` counts them, `numCorrectVertices` those that are where they belong, and
`fractionCorrectVertices` is the fraction of them that are, 0 with none graded. A vertex is right
when it is where the vertex before it, right or wrong, puts it. One with a coordinate that isn't a
number is never right.

```yaml case
name: two vertices graded, one right, then a wrong one before a right one
doenetML: |
    <setup><function name="f">x/2</function></setup><mathInput name="n" prefill="2"/>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="(4,0)" numPoints="$n"/></graph>
    <p name="p">$a.correctVertices</p>
    <p name="q">$a.numGradedVertices $a.numCorrectVertices $a.fractionCorrectVertices</p>
expect:
    showsOf: [{ name: p, shows: "false" }, { name: q, shows: "1 0 0" }]
    diagnostics: [{ level: info, marks: 'numPoints="$n"' }]
steps:
    - { do: drag, name: a, part: 2, to: [4, 2], expect: { showsOf: [{ name: p, shows: "true" }, { name: q, shows: "1 1 1" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "true, false" }, { name: q, shows: "2 1 0.5" }] } }
    - { do: typeMath, name: n, value: "2", expect: {} }
    - { do: drag, name: a, part: 2, to: [4, 6], expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: typeMath, name: n, value: "3", expect: {} }
    - { do: drag, name: a, part: 3, to: [6, 6], expect: { showsOf: [{ name: p, shows: "false, true" }, { name: q, shows: "2 1 0.5" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "" }, { name: q, shows: "0 0 0" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
```

```yaml case
name: a vertex with no numeric value is never right
doenetML: |
    <setup><function name="f">3x(1-x)</function></setup><number name="n">3</number>
    <updateValue name="two" target="$n" newValue="2" type="number"/><updateValue name="three" target="$n" newValue="3" type="number"/>
    <graph><cobwebPolyline name="a" function="$f" numPoints="$n" initialPoint="(0.5,0)" defaultPoint="(a,b)" attractThreshold="0.5"/></graph>
    <p name="p">$a.correctVertices</p><p name="q">$a.vertices</p>
expect:
    showsOf: [{ name: p, shows: "false, false" }, { name: q, shows: "(0.5,0), (a,b), (a,b)" }]
steps:
    - { do: click, name: two, expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: drag, name: a, part: 2, to: [0.5, 0.75], expect: { showsOf: [{ name: p, shows: "true" }, { name: q, shows: "(0.5,0), (0.5,0.75)" }] } }
    - { do: click, name: three, expect: { showsOf: [{ name: p, shows: "true, false" }, { name: q, shows: "(0.5,0), (0.5,0.75), (a,b)" }] } }
expectedFailures:
    cells:
        ref: "#5535"
        reason: "a vertex left at defaultPoint is NaN"
        fails:
            - "after the load: q shows"
            - "after step 3 (click): q shows"
```

```yaml case
principle: INTERACTION-2.5
name: with an attractThreshold of 0, only a vertex placed where it belongs is right
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f" numPoints="2" initialPoint="(4,0)" attractThreshold="0"/></graph>
    <p name="p">$a.vertices $a.correctVertices</p>
expect:
    showsOf: [{ name: p, shows: "(4,0), (0,0) false" }]
steps:
    - { do: drag, name: a, part: 2, to: [4, 2.1], expect: { showsOf: [{ name: p, shows: "(4,0), (4,2.1) false" }] } }
    - { do: drag, name: a, part: 2, to: [4, 2], expect: { showsOf: [{ name: p, shows: "(4,0), (4,2) true" }] } }
expectedFailures:
    js:
        ref: "#5568"
        reason: "the vertex is not right"
        fails:
            - "after step 2 (drag): p shows"
```

```yaml case
principle: INTERACTION-2.5
name: with a blank attractThreshold, only a vertex placed exactly where it belongs is right
doenetML: |
    <mathInput name="n"/><setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f" numPoints="2" initialPoint="(4,0)" attractThreshold="$n"/></graph>
    <p name="p">$a.vertices $a.correctVertices</p>
expect:
    showsOf: [{ name: p, shows: "(4,0), (0,0) false" }]
    diagnostics: [{ level: info, marks: 'attractThreshold="$n"' }]
steps:
    - { do: drag, name: a, part: 2, to: [4, 2.1], expect: { showsOf: [{ name: p, shows: "(4,0), (4,2.1) false" }] } }
    - { do: drag, name: a, part: 2, to: [4, 2], expect: { showsOf: [{ name: p, shows: "(4,0), (4,2) true" }] } }
expectedFailures:
    js:
        ref: "#5568, #3949"
        reason: "the vertex is not right, and there is no info at load"
        fails:
            - 'no info at "attractThreshold=\"$n\""'
            - "after step 2 (drag): p shows"
    cells:
        ref: "#5180"
        reason: "no info at load"
        fails:
            - 'no info at "attractThreshold=\"$n\""'
```

### cobwebPolyline.adjusted: `numIterationsRequired` is how many iterations a full fraction takes

**Statement.** `fractionCorrectVerticesAdjusted` is the fraction of right vertices out of
`numGradedVerticesAdjusted`: the vertices graded, or, when they are fewer, those that
`numIterationsRequired` iterations, 0 unless written, take: one for the first and two for each after
it. So a cobweb short of the iterations required can't have the whole fraction.

```yaml case
name: three iterations required
doenetML: |
    <setup><function name="f">x/2</function></setup><mathInput name="n" prefill="1"/>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="(4,0)" numPoints="$n" numIterationsRequired="3" lockToSolution/><cobwebPolyline name="b" function="$f"/></graph>
    <p name="p">$a.numGradedVertices of $a.numGradedVerticesAdjusted: $a.fractionCorrectVertices $a.fractionCorrectVerticesAdjusted</p>
    <p name="q">$b.numIterationsRequired $b.numGradedVerticesAdjusted $b.fractionCorrectVerticesAdjusted</p>
expect:
    showsOf: [{ name: p, shows: "0 of 5: 0 0" }, { name: q, shows: "0 0 0" }]
    diagnostics: [{ level: info, marks: 'numPoints="$n"' }]
steps:
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "2 of 5: 1 0.4" }] } }
    - { do: typeMath, name: n, value: "6", expect: { showsOf: [{ name: p, shows: "5 of 5: 1 1" }] } }
    - { do: typeMath, name: n, value: "8", expect: { showsOf: [{ name: p, shows: "7 of 7: 1 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
```

### cobwebPolyline.answer: its fraction is an award's credit, and its vertices the response

**Statement.** An `<award>`'s `credit` may be `fractionCorrectVerticesAdjusted`, so that an answer
grades the cobweb as it is when it is submitted. With the vertices in a `<considerAsResponses>` they
are the answer's response, one list, recorded at the submission (answer.consider-as-responses). A
change after it that can change the fraction, a vertex added, taken away or moved, lets the answer
be checked again (answer.just-submitted); a move of the first vertex while it is the only one, which
nothing grades, doesn't.

```yaml case
principle: [ANSWERS-1.2, answer.just-submitted]
name: a cobweb built, graded at each submission, its vertices the response
doenetML: |
    <setup><function name="f">1/3*x*(3-x)+x</function></setup>
    <number name="n">1</number>
    <point name="P" hide x="-1.5" y="0"><attractToGrid dx="0.2" xThreshold="0.05"/></point>
    <answer name="init"><award><when>$P.coords = <math>(1,0)</math></when></award></answer>
    <updateValue name="add" target="$n" newValue="$n+1" type="number"/><p name="d"><updateValue name="del" hide="$n=1" target="$n" newValue="$n-1" type="number"><label>less</label></updateValue></p>
    <graph name="g" xMin="-2" xMax="5" yMin="-2.2" yMax="4.5">
      <cobwebPolyline name="a" function="$f" initialPoint="$P" numPoints="$n" attractThreshold="0.2" numIterationsRequired="3"/>
    </graph>
    <answer name="ans"><award credit="$g.a.fractionCorrectVerticesAdjusted"><when>true</when></award><considerAsResponses>$g.a.vertices</considerAsResponses></answer>
    <p name="p">$ans.submittedResponses</p><p name="q">$ans.currentResponses</p>
expect:
    showsOf: [{ name: q, shows: "(-1.5,0)" }, { name: d, shows: "" }]
    renders: { ans: { checkWork: { state: unsubmitted } } }
    references: [{ ref: $ans.creditAchieved, value: 0 }]
steps:
    - { do: submit, name: init, expect: { references: [{ ref: $init.creditAchieved, value: 0 }] } }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "(-1.5,0)" }], references: [{ ref: $ans.creditAchieved, value: 0 }], renders: { ans: { checkWork: { state: incorrect } } } } }
    - { do: drag, name: g.a, part: 1, to: [0.98, 0], expect: { showsOf: [{ name: p, shows: "(-1.5,0)" }, { name: q, shows: "(1,0)" }], renders: { ans: { checkWork: { state: incorrect } } } } }
    - { do: submit, name: init, expect: { references: [{ ref: $init.creditAchieved, value: 1 }] } }
    - { do: click, name: add, expect: { showsOf: [{ name: p, shows: "(-1.5,0)" }, { name: q, shows: "(1,0), (1.5,1.15)" }, { name: d, shows: "less" }], renders: { ans: { checkWork: { state: unsubmitted } } } } }
    - { do: drag, name: g.a, part: 2, to: [1, 1.6], expect: { showsOf: [{ name: p, shows: "(-1.5,0)" }, { name: q, shows: "(1,0), (1,1.666666667)" }] } }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "(1,0), (1,1.666666667)" }], references: [{ ref: $ans.creditAchieved, value: 0.2 }], renders: { ans: { checkWork: { state: partial, percent: 20 } } } } }
    - { do: click, name: add, expect: {} }
    - { do: drag, name: g.a, part: 3, to: [1.6, 1.6], expect: {} }
    - { do: click, name: add, expect: {} }
    - { do: drag, name: g.a, part: 4, to: [1.6, 2.4], expect: {} }
    - { do: submit, name: ans, expect: { references: [{ ref: $ans.creditAchieved, value: 0.6 }] } }
    - { do: click, name: del, expect: { showsOf: [{ name: q, shows: "(1,0), (1,1.666666667), (1.666666667,1.666666667)" }], renders: { ans: { checkWork: { state: unsubmitted } } } } }
    - { do: submit, name: ans, expect: { references: [{ ref: $ans.creditAchieved, value: 0.4 }] } }
    - { do: click, name: add, expect: { showsOf: [{ name: q, shows: "(1,0), (1,1.666666667), (1.666666667,1.666666667), (1.666666667,2.407407407)" }] } }
    - { do: click, name: add, expect: {} }
    - { do: drag, name: g.a, part: 5, to: [2.4, 2.4], expect: {} }
    - { do: click, name: add, expect: {} }
    - { do: drag, name: g.a, part: 6, to: [2.4, 3], expect: {} }
    - { do: submit, name: ans, expect: { references: [{ ref: $ans.creditAchieved, value: 1 }], renders: { ans: { checkWork: { state: correct } } } } }
    - { do: click, name: add, expect: {} }
    - { do: submit, name: ans, expect: { references: [{ ref: $ans.creditAchieved, value: 0.8333333333333334 }] } }
```

## Iterates

### cobwebPolyline.iterates: `iterateValues` are the iterates its vertices show

**Statement.** `iterateValues` is the list of the iterates the vertices stand for: the `x` of the
first vertex, then the `y` of the second, the fourth and so on, where each is, right or wrong.
`numIterateValues` counts them. A `<repeat>` over it makes a row of each.

```yaml case
name: the iterates of a cobweb, right and wrong
doenetML: |
    <setup><function name="f">x/2</function></setup><mathInput name="n" prefill="1"/>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="(4,0)" numPoints="$n"/></graph>
    <p name="p">$a.numIterateValues: $a.iterateValues</p>
expect:
    showsOf: [{ name: p, shows: "1: 4" }]
    diagnostics: [{ level: info, marks: 'numPoints="$n"' }]
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "2: 4, 0" }] } }
    - { do: drag, name: a, part: 2, to: [4, 2], expect: { showsOf: [{ name: p, shows: "2: 4, 2" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "2: 4, 2" }] } }
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "3: 4, 2, 0" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numPoints=\"$n\""'
```

```yaml case
principle: REPEATS-1.1
name: a table of the iterates, by a repeat in typeset math
doenetML: |
    <setup><function name="f">1/3*x*(3-x)+x</function></setup><number name="n">2</number><updateValue name="add" target="$n" newValue="$n+2" type="number"/>
    <graph><cobwebPolyline name="a" function="$f" initialPoint="(1,0)" numPoints="$n" lockToSolution/></graph>
    <md name="m"><repeat for="$a.iterateValues" valueName="x" indexName="i"><mrow>x_{<number>$i-1</number>} &amp; = <math extend="$x" displayDigits="5"/></mrow></repeat></md>
expect:
    showsOf: [{ name: m, shows: "\\notag x_{0} & = 1\\\\\\notag x_{1} & = 1.6667" }]
steps:
    - { do: click, name: add, expect: { showsOf: [{ name: m, shows: "\\notag x_{0} & = 1\\\\\\notag x_{1} & = 1.6667\\\\\\notag x_{2} & = 2.4074" }] } }
```

```yaml case
name: with no vertex there is no iterate
doenetML: |
    <setup><function name="f">x/2</function></setup>
    <graph><cobwebPolyline name="a" function="$f" numPoints="0"/></graph>
    <p name="p">$a.numIterateValues [$a.iterateValues]</p>
expect:
    showsOf: [{ name: p, shows: "0 []" }]
expectedFailures:
    js:
        ref: "#5569"
        reason: "there is one, a blank"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5569"
        reason: "there is one, 0"
        fails:
            - "after the load: p shows"
```
