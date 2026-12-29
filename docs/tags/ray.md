# `<ray>`

What a `<ray>` does: how its endpoint, the point it goes through and its direction are written and
follow each other, what a change to one of them keeps, how a reader drags it, what it gives as
properties, and how it is drawn. This is a tag spec ([README](README.md)): each statement has an id
from what it says, `ray.parts`, and under it the cases that check it, run on the JavaScript core
and the cells core. The statements are grouped under headings that carry no id. What every graphical
object shares (`fixed`, `fixLocation`, `draggable`, a drag passing back through what a part is written
from, a reference, a reload, being drawn in its style with its label) is stated by the principles,
and checked there; a statement here names the principle, and its cases check only what is particular
to a ray. A ray's parts work as a vector's do ([vector.md](vector.md)): its endpoint as the tail, its
through point as the head, and its direction as the displacement.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: ray]`; `renders` is what a ray in a graph is drawn as (its `endpoint`, `through`, the
point it goes through, its label and where it is drawn, its style, and whether a reader can drag it);
a reference check is a reference's exact `value`, written at the end of the document without
changing it.

## Endpoint, through point and direction

### ray.parts: a ray is given by two of its endpoint, a point it goes through and its direction

**Statement.** A ray starts at its `endpoint` and goes on without end through its `through` point. Its
`direction` is the through point minus the endpoint. It is written with any two of the three, and what
isn't written is taken from what is: the endpoint is the origin when neither it nor the through point
and the direction together give it, and the direction is (1, 0) when neither it nor the endpoint and
the through point together give it. So `<ray/>` goes from (0, 0) through (1, 0), `<ray
through="(2,3)"/>` starts at the origin, and `<ray endpoint="(3,4)"/>` goes through (4, 4). Given all
three, the through point is ignored, with a warning at `through` (DIAGNOSTICS-2.8). A part may be a
reference to a point or a vector, which it then is (ATTRIBUTES-1.2); a part read from a value blank
for now is blank, and so is what is worked out from it, and the ray isn't drawn until the value is
there (VALUES-1.2). A part read from what a reader enters has an info at its attribute, at load
(DIAGNOSTICS-2.9), as a vector's does (vector.head-tail). One part may be written from another of the
ray's own (`through="$r.direction"`): it is that part, and follows it. An extend of a ray that writes a part takes the rest from its source, as
if all were written on one ray (REFERENCES-1.5).

```yaml case
name: nothing written, one part, and any two parts
doenetML: |
    <graph>
      <ray name="n"/><ray name="d" direction="(-4,2)"/><ray name="e" endpoint="(3,4)"/><ray name="t" through="(-4,2)"/>
      <ray name="ed" direction="(-8,1)" endpoint="(4,1)"/><ray name="td" direction="(-8,1)" through="(-4,2)"/><ray name="et" endpoint="(4,1)" through="(-4,2)"/>
    </graph>
expect:
    shows: "[graph: ray, ray, ray, ray, ray, ray, ray]"
    renders:
        n: { endpoint: [0, 0], through: [1, 0] }
        d: { endpoint: [0, 0], through: [-4, 2] }
        e: { endpoint: [3, 4], through: [4, 4] }
        t: { endpoint: [0, 0], through: [-4, 2] }
        ed: { endpoint: [4, 1], through: [-4, 2] }
        td: { endpoint: [4, 1], through: [-4, 2] }
        et: { endpoint: [4, 1], through: [-4, 2] }
    references:
        - { ref: $n.direction, value: "(1,0)" }
        - { ref: $t.direction, value: "(-4,2)" }
        - { ref: $td.endpoint, value: "(4,1)" }
        - { ref: $et.direction, value: "(-8,1)" }
```

```yaml case
name: a through point beside an endpoint and a direction is ignored, with a warning
doenetML: <graph><ray name="r" through="(1,2)" endpoint="(3,4)" direction="(5,6)"/></graph>
expect:
    renders: { r: { endpoint: [3, 4], through: [8, 10] } }
    diagnostics:
        - { level: warning, marks: 'through="(1,2)"' }
```

```yaml case
name: a ray whose point is an entry not there now comes once it is
doenetML: |
    <setup><list name="pl" type="point">(1,2) (3,4)</list></setup><mathInput name="i" prefill="3"/>
    <graph><ray name="r" endpoint="(1,1)" through="$pl[$i]"/><ray name="s" endpoint="$pl[$i]" direction="(1,0)"/><ray name="t" direction="$pl[$i]"/></graph>
    <p name="p">$r.through.x|$r.direction.x|$s.endpoint.x|$s.through.x|$t.direction.x|$t.through.x</p>
expect:
    showsOf: [{ name: p, shows: "＿|＿|＿|＿|＿|＿" }]
    diagnostics:
        - { level: info, marks: "$pl[$i]" }
        - { level: info, marks: "$pl[$i]" }
        - { level: info, marks: "$pl[$i]" }
steps:
    - do: typeMath
      name: i
      value: "2"
      expect:
          showsOf: [{ name: p, shows: "3|2|3|4|3|3" }]
          renders:
              r: { endpoint: [1, 1], through: [3, 4] }
              s: { endpoint: [3, 4], through: [4, 4] }
              t: { endpoint: [0, 0], through: [3, 4] }
expectedFailures:
    js:
        ref: "#3949, #5442"
        reason: "no info at load where a reader could cause it, and a direction not there shows nothing"
        fails:
            - "after the load: p shows"
            - 'no info at "$pl[$i]"'
```

```yaml case
name: with a direction that is an entry not there now, the endpoint is still the origin
doenetML: |
    <setup><list type="vector" name="pl">(1,2)</list></setup><mathInput name="i" prefill="1"/>
    <graph><ray name="t" direction="$pl[$i]"/></graph><p name="p">$t.endpoint.x</p>
expect:
    showsOf: [{ name: p, shows: "0" }]
    diagnostics: [{ level: info, marks: "$pl[$i]" }]
steps:
    - { do: typeMath, name: i, value: "3", expect: { showsOf: [{ name: p, shows: "0" }] } }
expectedFailures:
    js:
        ref: "#5487, #3949"
        reason: "the endpoint is a blank while the entry is missing, and no info at load where a reader could cause it"
        fails:
            - 'no info at "$pl[$i]"'
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: a direction from an input has an info at load, and the ray follows it
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="d" prefill="(3,4)"/>
    <graph><ray name="r" endpoint="(1,2)" direction="$d"/></graph>
expect:
    renders: { r: { endpoint: [1, 2], through: [4, 6] } }
    diagnostics:
        - { level: info, marks: 'direction="$d"' }
steps:
    - { do: typeMath, name: d, value: "(1,1)", expect: { renders: { r: { endpoint: [1, 2], through: [2, 3] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "direction=\"$d\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "direction=\"$d\""'
```

```yaml case
name: a direction written from a vector is that vector's displacement
principle: ATTRIBUTES-1.2
doenetML: |
    <graph><vector name="v" tail="(1,1)" head="(3,2)"/><ray name="r" endpoint="(0,0)" direction="$v"/></graph>
expect:
    renders: { r: { endpoint: [0, 0], through: [2, 1] } }
steps:
    - { do: drag, name: v, to: [2, 4], expect: { renders: { r: { endpoint: [0, 0], through: [1, 3] } } } }
```

```yaml case
name: a part written from another of the ray's own is that part
doenetML: |
    <graph>
      <ray name="a" through="$a.direction" direction="(3,4)"/>
      <ray name="b" endpoint="$b.direction" direction="(3,4)"/>
    </graph>
expect:
    renders:
        a: { endpoint: [0, 0], through: [3, 4] }
        b: { endpoint: [3, 4], through: [6, 8] }
```

```yaml case
name: a direction written from the ray's own endpoint or through point is that part
doenetML: |
    <graph>
      <ray name="a" direction="$a.through" through="(3,4)"/>
      <ray name="b" direction="$b.endpoint" endpoint="(3,4)"/>
    </graph>
expect:
    renders:
        a: { endpoint: [0, 0], through: [3, 4] }
        b: { endpoint: [3, 4], through: [6, 8] }
expectedFailures:
    cells:
        ref: "#5439"
        reason: "a dependency cycle at each reference"
        fails:
            - "after the load: renders a: it is not drawn"
            - "after the load: renders b: it is not drawn"
            - 'after the load: unexpected error doenet-e0005 at "$a.through"'
            - 'after the load: unexpected error doenet-e0005 at "$b.endpoint"'
```

```yaml case
name: extends that each write a part take the rest from their sources, and a drag of each goes where its parts are written
principle: [REFERENCES-1.5, REFERENCES-1.4]
doenetML: |
    <graph name="g0">
      <ray name="v0"/><ray extend="$v0" through="(3,4)" name="v1"/><ray extend="$v1" endpoint="(-1,0)" name="v2"/>
      <ray extend="$v0" endpoint="(2,-6)" name="v3"/><ray extend="$v3" direction="(-3,4)" name="v4"/>
      <ray extend="$v0" direction="(5,-1)" name="v5"/><ray extend="$v5" through="(6,2)" name="v6"/>
    </graph>
    <graph extend="$g0" name="g1"/>
expect:
    renders:
        g0.v0: { endpoint: [0, 0], through: [1, 0] }
        g0.v1: { endpoint: [0, 0], through: [3, 4] }
        g0.v2: { endpoint: [-1, 0], through: [3, 4] }
        g0.v3: { endpoint: [2, -6], through: [3, -6] }
        g0.v4: { endpoint: [2, -6], through: [-1, -2] }
        g0.v5: { endpoint: [0, 0], through: [5, -1] }
        g0.v6: { endpoint: [1, 3], through: [6, 2] }
        g1.v6: { endpoint: [1, 3], through: [6, 2] }
steps:
    - do: drag
      name: g0.v0
      to: [[1, 1], [2, 1]]
      expect:
          renders:
              g1.v0: { endpoint: [1, 1], through: [2, 1] }
              g0.v1: { endpoint: [1, 1], through: [3, 4] }
              g0.v2: { endpoint: [-1, 0], through: [3, 4] }
              g0.v3: { endpoint: [2, -6], through: [3, -6] }
              g0.v5: { endpoint: [1, 1], through: [6, 0] }
              g0.v6: { endpoint: [1, 3], through: [6, 2] }
    - do: drag
      name: g1.v2
      to: [[0, 0], [4, 4]]
      expect:
          renders:
              g0.v0: { endpoint: [1, 1], through: [2, 1] }
              g0.v1: { endpoint: [1, 1], through: [4, 4] }
              g0.v2: { endpoint: [0, 0], through: [4, 4] }
    - do: drag
      name: g1.v4
      to: [[3, -5], [0, -1]]
      expect:
          renders:
              g0.v3: { endpoint: [3, -5], through: [4, -5] }
              g0.v4: { endpoint: [3, -5], through: [0, -1] }
    - do: drag
      name: g0.v6
      to: [[2, 4], [7, 3]]
      expect:
          renders:
              g0.v5: { endpoint: [1, 1], through: [6, 0] }
              g1.v6: { endpoint: [2, 4], through: [7, 3] }
```

### ray.dimensions: a ray's parts have the same number of coordinates

**Statement.** A ray whose parts have three coordinates is three-dimensional: its `numDimensions` is 3.
When what is written gives different numbers of coordinates (`endpoint="(3,4,5)"` with
`through="(1,2)"`), the ray has no value and isn't drawn, with an error at the ray that names both, as
for a vector (vector.head-tail).

```yaml case
name: a ray in three dimensions
doenetML: <setup><ray name="r" endpoint="(1,2,3)" direction="(3,4,5)"/></setup>
expect:
    references:
        - { ref: $r.through, value: "(4,6,8)" }
        - { ref: $r.numDimensions, value: 3 }
```

```yaml case
name: parts with different numbers of coordinates give no value, with an error at the ray
doenetML: |
    <graph><ray name="a" through="(1,2)" endpoint="(3,4,5)"/></graph>
    <graph><ray name="b" through="(1,2)" direction="(3,4,5)"/></graph>
    <graph><ray name="c" endpoint="(1,2)" direction="(3,4,5)"/></graph>
expect:
    shows: "[graph: ray] ⟦⟧ [graph: ray] ⟦⟧ [graph: ray] ⟦⟧"
    diagnostics:
        - { level: error, marks: '<ray name="a" through="(1,2)" endpoint="(3,4,5)"/>', quotes: ["`endpoint`", "`through`"] }
        - { level: error, marks: '<ray name="b" through="(1,2)" direction="(3,4,5)"/>', quotes: ["`direction`", "`through`"] }
        - { level: error, marks: '<ray name="c" endpoint="(1,2)" direction="(3,4,5)"/>', quotes: ["`direction`", "`endpoint`"] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the ray, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<ray name=\"a\" through=\"(1,2)\" endpoint=\"(3,4,5)\"/>"'
            - 'after the load: no error at "<ray name=\"b\" through=\"(1,2)\" direction=\"(3,4,5)\"/>"'
            - 'after the load: no error at "<ray name=\"c\" endpoint=\"(1,2)\" direction=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0006 at "<ray name=\"a\" through=\"(1,2)\" endpoint=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0006 at "<ray name=\"b\" through=\"(1,2)\" direction=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0006 at "<ray name=\"c\" endpoint=\"(1,2)\" direction=\"(3,4,5)\"/>"'
    cells:
        ref: "#5234"
        reason: "a warning at the ray, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<ray name=\"a\" through=\"(1,2)\" endpoint=\"(3,4,5)\"/>"'
            - 'after the load: no error at "<ray name=\"b\" through=\"(1,2)\" direction=\"(3,4,5)\"/>"'
            - 'after the load: no error at "<ray name=\"c\" endpoint=\"(1,2)\" direction=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0006 at "<ray name=\"a\" through=\"(1,2)\" endpoint=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0006 at "<ray name=\"b\" through=\"(1,2)\" direction=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0006 at "<ray name=\"c\" endpoint=\"(1,2)\" direction=\"(3,4,5)\"/>"'
```

```yaml case
name: a direction entered with another number of coordinates gives no value, with an info from load that stays
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="d" prefill="(3,4)"/><graph><ray name="r" endpoint="(1,2)" direction="$d"/></graph>
expect:
    renders: { r: { endpoint: [1, 2], through: [4, 6] } }
    diagnostics: [{ level: info, marks: 'direction="$d"' }]
steps:
    - do: typeMath
      name: d
      value: "(1,2,3)"
      expect: { renders: { r: { endpoint: [], through: [] } } }
    - do: typeMath
      name: d
      value: "(2,1)"
      expect: { renders: { r: { endpoint: [1, 2], through: [3, 3] } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it, and one at the ray once the numbers differ"
        fails:
            - 'no info at "direction=\"$d\""'
            - 'after step 1 (typeMath): unexpected info doenet-w0006 at "<ray name=\"r\" endpoint=\"(1,2)\" direction=\"$d\"/>"'
    cells:
        ref: "#5458, #5180"
        reason: "it is still drawn in the plane, and there is no info at load where a reader could cause it"
        fails:
            - 'no info at "direction=\"$d\""'
            - "after step 1 (typeMath): renders r: endpoint"
            - "after step 1 (typeMath): renders r: through"
```

### ray.not-numbers: a ray whose parts aren't numbers keeps their math and isn't drawn

**Statement.** A ray's endpoint, through point or direction may be math that isn't numbers
(`through="A"`, `through="(a,2)"`). Such a ray is still a ray, with no diagnostic: its parts are
properties as for any ray, worked out as math, and in a graph it isn't drawn, as a vector whose parts
aren't numbers isn't (vector.not-numbers). An endpoint or a through point written with a blank coordinate
(`through="(,3)"`) has a warning at it (DIAGNOSTICS-2.1), as in every shape (line.point-not-a-point),
and the ray isn't drawn.

```yaml case
name: an endpoint or a through point written with a blank coordinate is blank there, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: <graph><ray name="a" endpoint="(1,2)" through="(,3)"/><ray name="b" endpoint="(1,)" through="(3,4)"/></graph>
expect:
    renders:
        a: { endpoint: [1, 2], through: [null, 3] }
        b: { endpoint: [1, null], through: [3, 4] }
    diagnostics:
        - { level: warning, marks: 'through="(,3)"' }
        - { level: warning, marks: 'endpoint="(1,)"' }
expectedFailures:
    js:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'after the load: no warning at "through=\"(,3)\""'
            - 'after the load: no warning at "endpoint=\"(1,)\""'
    cells:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'after the load: no warning at "through=\"(,3)\""'
            - 'after the load: no warning at "endpoint=\"(1,)\""'
```

```yaml case
name: parts with coordinates that aren't numbers keep their math, and the ray isn't drawn
doenetML: |
    <graph>
      <ray name="a" endpoint="(1,b)" through="(a,2)"/>
      <ray name="b" endpoint="(sqrt(-4),1)" through="(3,4)"/>
      <ray name="c" endpoint="(q,b)" through="(3,4)"/>
    </graph>
expect:
    shows: "[graph: ray, ray, ray]"
    renders:
        a: { endpoint: [1, null], through: [null, 2] }
        b: { endpoint: [null, 1], through: [3, 4] }
        c: { endpoint: [null, null], through: [3, 4] }
    references:
        - { ref: $a.endpoint, value: "(1,b)" }
        - { ref: $a.direction, value: "(a-1,2-b)" }
```

```yaml case
name: parts that are symbols keep their math, and the ray isn't drawn
doenetML: <graph><ray name="r" endpoint="B" through="A"/></graph><p name="p">$r.endpoint, $r.through</p>
expect:
    shows: "[graph: ray] B, A"
    renders: { r: { endpoint: [null], through: [null] } }
expectedFailures:
    cells:
        ref: "#5440"
        reason: "an error at the whole tag"
        fails:
            - "after the load: shows"
            - "after the load: renders r: it is not drawn"
            - 'after the load: unexpected error cells-bad-math at "<ray name=\"r\" endpoint=\"B\" through=\"A\"/>"'
```

### ray.empty-attribute: an empty part is as if not written

**Statement.** An empty `endpoint`, `through` or `direction` is read as not written, with a warning at
it (DIAGNOSTICS-2.8): the ray is the one the rest of what is written makes.

```yaml case
name: an empty endpoint, through or direction is read as not written, with a warning
doenetML: |
    <graph>
      <ray name="a" through="" endpoint="(3,4)"/><ray name="b" endpoint="" through="(3,4)"/><ray name="c" direction=""/>
    </graph>
expect:
    renders:
        a: { endpoint: [3, 4], through: [4, 4] }
        b: { endpoint: [0, 0], through: [3, 4] }
        c: { endpoint: [0, 0], through: [1, 0] }
    diagnostics:
        - { level: warning, marks: 'through=""' }
        - { level: warning, marks: 'endpoint=""' }
        - { level: warning, marks: 'direction=""' }
expectedFailures:
    js:
        ref: "#4169"
        reason: "read as a blank, with no warning"
        fails:
            - "after the load: renders a: through"
            - 'after the load: no warning at "through=\"\""'
            - 'after the load: no warning at "endpoint=\"\""'
            - 'after the load: no warning at "direction=\"\""'
```

## Changing it

### ray.change: a change to its endpoint, through point or direction keeps what the ray is written with

**Statement.** A change to one of a ray's endpoint, through point and direction, through a reference to
it, an input bound to it or a point that extends it, dragged, changes that one and keeps one of the
others. A change to the endpoint keeps the through point in a ray written with it, and keeps the
direction in any other, which so moves as a whole. A change to the through point keeps the endpoint,
but in a ray written with its through point and its direction, which keeps its direction and so moves as
a whole. A change to the direction keeps the endpoint, but in a ray written with its through point and
its direction, which keeps its through point. A vector that extends the direction has its own tail: dragged
whole, it changes nothing, and dragged by its head, it changes the direction. A change can't change the
number of coordinates (INTERACTION-1.6).

```yaml case
name: a change to the endpoint keeps the through point where it is written, and else the direction
doenetML: |
    <graph>
      <ray name="n"/><ray name="d" direction="(-4,2)"/><ray name="e" endpoint="(3,4)"/><ray name="t" through="(-4,2)"/>
      <ray name="ed" direction="(-8,1)" endpoint="(4,1)"/><ray name="td" direction="(-8,1)" through="(-4,2)"/><ray name="et" endpoint="(4,1)" through="(-4,2)"/>
    </graph>
    <graph>
      <point name="Pn" extend="$n.endpoint"/><point name="Pd" extend="$d.endpoint"/><point name="Pe" extend="$e.endpoint"/><point name="Pt" extend="$t.endpoint"/>
      <point name="Ped" extend="$ed.endpoint"/><point name="Ptd" extend="$td.endpoint"/><point name="Pet" extend="$et.endpoint"/>
    </graph>
expect:
    renders: { Ptd: { coords: [4, 1] } }
steps:
    - { do: drag, name: Pn, to: [2, 3], expect: { renders: { n: { endpoint: [2, 3], through: [3, 3] } } } }
    - { do: drag, name: Pd, to: [2, 3], expect: { renders: { d: { endpoint: [2, 3], through: [-2, 5] } } } }
    - { do: drag, name: Pe, to: [2, 3], expect: { renders: { e: { endpoint: [2, 3], through: [3, 3] } } } }
    - { do: drag, name: Pt, to: [2, 3], expect: { renders: { t: { endpoint: [2, 3], through: [-4, 2] } } } }
    - { do: drag, name: Ped, to: [2, 3], expect: { renders: { ed: { endpoint: [2, 3], through: [-6, 4] } } } }
    - { do: drag, name: Ptd, to: [2, 3], expect: { renders: { td: { endpoint: [2, 3], through: [-4, 2] } } } }
    - { do: drag, name: Pet, to: [2, 3], expect: { renders: { et: { endpoint: [2, 3], through: [-4, 2] } } } }
```

```yaml case
name: a change to the through point keeps the endpoint, or the direction of a ray written with both of them
doenetML: |
    <graph>
      <ray name="n"/><ray name="d" direction="(-4,2)"/><ray name="e" endpoint="(3,4)"/><ray name="t" through="(-4,2)"/>
      <ray name="ed" direction="(-8,1)" endpoint="(4,1)"/><ray name="td" direction="(-8,1)" through="(-4,2)"/><ray name="et" endpoint="(4,1)" through="(-4,2)"/>
    </graph>
    <graph>
      <point name="Pn" extend="$n.through"/><point name="Pd" extend="$d.through"/><point name="Pe" extend="$e.through"/><point name="Pt" extend="$t.through"/>
      <point name="Ped" extend="$ed.through"/><point name="Ptd" extend="$td.through"/><point name="Pet" extend="$et.through"/>
    </graph>
expect:
    renders: { Pn: { coords: [1, 0] } }
steps:
    - { do: drag, name: Pn, to: [5, 5], expect: { renders: { n: { endpoint: [0, 0], through: [5, 5] } } } }
    - { do: drag, name: Pd, to: [5, 5], expect: { renders: { d: { endpoint: [0, 0], through: [5, 5] } } } }
    - { do: drag, name: Pe, to: [5, 5], expect: { renders: { e: { endpoint: [3, 4], through: [5, 5] } } } }
    - { do: drag, name: Pt, to: [5, 5], expect: { renders: { t: { endpoint: [0, 0], through: [5, 5] } } } }
    - { do: drag, name: Ped, to: [5, 5], expect: { renders: { ed: { endpoint: [4, 1], through: [5, 5] } } } }
    - { do: drag, name: Ptd, to: [5, 5], expect: { renders: { td: { endpoint: [13, 4], through: [5, 5] } } } }
    - { do: drag, name: Pet, to: [5, 5], expect: { renders: { et: { endpoint: [4, 1], through: [5, 5] } } } }
```

```yaml case
name: a change to the direction keeps the endpoint, or the through point of a ray written with it and its direction
doenetML: |
    <graph>
      <ray name="n"/><ray name="d" direction="(-4,2)"/><ray name="e" endpoint="(3,4)"/><ray name="t" through="(-4,2)"/>
      <ray name="ed" direction="(-8,1)" endpoint="(4,1)"/><ray name="td" direction="(-8,1)" through="(-4,2)"/><ray name="et" endpoint="(4,1)" through="(-4,2)"/>
    </graph>
    <graph>
      <vector name="Vn" extend="$n.direction"/><vector name="Vd" extend="$d.direction"/><vector name="Ve" extend="$e.direction"/><vector name="Vt" extend="$t.direction"/>
      <vector name="Ved" extend="$ed.direction"/><vector name="Vtd" extend="$td.direction"/><vector name="Vet" extend="$et.direction"/>
    </graph>
expect:
    renders: { Vtd: { tail: [0, 0], head: [-8, 1] } }
steps:
    - { do: drag, name: Vn, to: [2, -3], expect: { renders: { n: { endpoint: [0, 0], through: [2, -3] } } } }
    - { do: drag, name: Vd, to: [2, -3], expect: { renders: { d: { endpoint: [0, 0], through: [2, -3] } } } }
    - { do: drag, name: Ve, to: [2, -3], expect: { renders: { e: { endpoint: [3, 4], through: [5, 1] } } } }
    - { do: drag, name: Vt, to: [2, -3], expect: { renders: { t: { endpoint: [0, 0], through: [2, -3] } } } }
    - { do: drag, name: Ved, to: [2, -3], expect: { renders: { ed: { endpoint: [4, 1], through: [6, -2] } } } }
    - { do: drag, name: Vtd, to: [2, -3], expect: { renders: { td: { endpoint: [-6, 5], through: [-4, 2] } } } }
    - { do: drag, name: Vet, to: [2, -3], expect: { renders: { et: { endpoint: [4, 1], through: [6, -2] } } } }
```

```yaml case
name: a vector extending the direction has its own tail, and only its displacement is the ray's
doenetML: |
    <graph><ray name="r" direction="(1,2)"/></graph>
    <graph><vector extend="$r.direction" name="u"/><vector extend="$r.direction" name="w"/></graph>
expect:
    renders: { u: { tail: [0, 0], head: [1, 2] } }
steps:
    - do: drag
      name: u
      part: whole
      to: [[3, 3], [4, 5]]
      expect:
          renders:
              r: { endpoint: [0, 0], through: [1, 2] }
              u: { tail: [3, 3], head: [4, 5] }
              w: { tail: [0, 0], head: [1, 2] }
    - do: drag
      name: u
      to: [5, 2]
      expect:
          renders:
              r: { endpoint: [0, 0], through: [2, -1] }
              w: { tail: [0, 0], head: [2, -1] }
    - do: drag
      name: r
      to: [[4, 4], [6, 3]]
      expect:
          renders:
              u: { tail: [3, 3], head: [5, 2] }
              w: { tail: [0, 0], head: [2, -1] }
```

```yaml case
name: a ray written from points follows them, each way it is written
doenetML: |
    <graph>
      <point name="A">(1,2)</point><point name="B">(-3,4)</point><point name="C">(-5,-6)</point>
      <ray name="ed" endpoint="$A" direction="$C"/><ray name="td" through="$B" direction="$C"/><ray name="et" endpoint="$A" through="$B"/>
    </graph>
expect:
    renders:
        ed: { endpoint: [1, 2], through: [-4, -4] }
        td: { endpoint: [2, 10], through: [-3, 4] }
        et: { endpoint: [1, 2], through: [-3, 4] }
steps:
    - do: drag
      name: A
      to: [0, 0]
      expect:
          renders:
              ed: { endpoint: [0, 0], through: [-5, -6] }
              et: { endpoint: [0, 0], through: [-3, 4] }
    - do: drag
      name: B
      to: [1, 1]
      expect:
          renders:
              td: { endpoint: [6, 7], through: [1, 1] }
              et: { endpoint: [0, 0], through: [1, 1] }
    - do: drag
      name: C
      to: [2, 3]
      expect:
          renders:
              ed: { endpoint: [0, 0], through: [2, 3] }
              td: { endpoint: [-1, -2], through: [1, 1] }
```

```yaml case
name: an input bound to a part changes it, in the ray or an extend of it, and an entry with another number of coordinates snaps back
principle: [INTERACTION-1.1, INTERACTION-1.6]
doenetML: |
    <setup><ray name="v"/><ray name="w" extend="$v"/></setup>
    <mathInput name="vt" bindValueTo="$v.through"/><mathInput name="ve" bindValueTo="$v.endpoint"/><mathInput name="vd" bindValueTo="$v.direction"/>
    <mathInput name="wt" bindValueTo="$w.through"/><mathInput name="we" bindValueTo="$w.endpoint"/><mathInput name="wd" bindValueTo="$w.direction"/>
expect:
    references: [{ ref: $v.through, value: "(1,0)" }]
steps:
    - { do: typeMath, name: vt, value: '\langle 6,9\rangle', expect: { references: [{ ref: $v.endpoint, value: "(0,0)" }, { ref: $w.through, value: "(6,9)" }] } }
    - { do: typeMath, name: ve, value: '\langle -3,7\rangle', expect: { references: [{ ref: $v.through, value: "(3,16)" }, { ref: $w.endpoint, value: "(-3,7)" }] } }
    - { do: typeMath, name: vd, value: "(-4,1)", expect: { references: [{ ref: $v.through, value: "(-7,8)" }, { ref: $w.endpoint, value: "(-3,7)" }] } }
    - { do: typeMath, name: vd, value: "(9,8,7)", expect: { references: [{ ref: $v.direction, value: "(-4,1)" }] } }
    - { do: typeMath, name: ve, value: "(-5,-6,-7)", expect: { references: [{ ref: $v.endpoint, value: "(-3,7)" }] } }
    - { do: typeMath, name: vt, value: "(9,-9,7)", expect: { references: [{ ref: $v.through, value: "(-7,8)" }] } }
    - { do: typeMath, name: wt, value: "(0,1,2,3)", expect: { references: [{ ref: $v.through, value: "(-7,8)" }] } }
    - { do: typeMath, name: we, value: '\langle 2,4,6,8\rangle', expect: { references: [{ ref: $v.endpoint, value: "(-3,7)" }] } }
    - { do: typeMath, name: wd, value: '\langle -8,-6,=4,-2\rangle', expect: { references: [{ ref: $v.direction, value: "(-4,1)" }] } }
    - { do: typeMath, name: wd, value: "(1,1)", expect: { references: [{ ref: $v.direction, value: "(1,1)" }, { ref: $v.through, value: "(-2,8)" }] } }
```

```yaml case
name: rays written from each other's parts move together
doenetML: |
    <graph>
      <ray name="u" through="(1,1)"/><ray name="v" endpoint="$u.through" direction="(1,3)"/><ray name="w" through="$v.through" endpoint="$u.endpoint"/>
      <point name="uh" extend="$u.through"/><point name="ue" extend="$u.endpoint"/><point name="wh" extend="$w.through"/>
    </graph>
expect:
    renders:
        v: { endpoint: [1, 1], through: [2, 4] }
        w: { endpoint: [0, 0], through: [2, 4] }
steps:
    - do: drag
      name: uh
      to: [7, 1]
      expect:
          renders:
              u: { endpoint: [0, 0], through: [7, 1] }
              v: { endpoint: [7, 1], through: [8, 4] }
              w: { endpoint: [0, 0], through: [8, 4] }
    - do: drag
      name: ue
      to: [3, 4]
      expect:
          renders:
              u: { endpoint: [3, 4], through: [7, 1] }
              w: { endpoint: [3, 4], through: [8, 4] }
    - do: drag
      name: wh
      to: [-5, -4]
      expect:
          renders:
              v: { endpoint: [7, 1], through: [-5, -4] }
              w: { endpoint: [3, 4], through: [-5, -4] }
    - do: drag
      name: v
      to: [[8, 2], [-4, -3]]
      expect:
          renders:
              u: { endpoint: [3, 4], through: [8, 2] }
              v: { endpoint: [8, 2], through: [-4, -3] }
              w: { endpoint: [3, 4], through: [-4, -3] }
```

```yaml case
name: three rays in a ring, each with a part of another's, and points extending them
doenetML: |
    <graph>
      <ray name="r1" through="$r2.through" endpoint="(1,0)"/><ray name="r2" endpoint="$r3.endpoint" through="(3,2)"/><ray name="r3" through="$r1.endpoint" endpoint="(-1,4)"/>
    </graph>
    <graph><point extend="$r1.through" name="t1"/><point extend="$r2.endpoint" name="e2"/><point extend="$r3.through" name="t3"/></graph>
expect:
    renders:
        r1: { endpoint: [1, 0], through: [3, 2] }
        r2: { endpoint: [-1, 4], through: [3, 2] }
        r3: { endpoint: [-1, 4], through: [1, 0] }
steps:
    - do: drag
      name: t1
      to: [7, -3]
      expect:
          renders:
              r1: { endpoint: [1, 0], through: [7, -3] }
              r2: { endpoint: [-1, 4], through: [7, -3] }
    - do: drag
      name: e2
      to: [9, -8]
      expect:
          renders:
              r2: { endpoint: [9, -8], through: [7, -3] }
              r3: { endpoint: [9, -8], through: [1, 0] }
    - do: drag
      name: t3
      to: [-5, 8]
      expect:
          renders:
              r1: { endpoint: [-5, 8], through: [7, -3] }
              r3: { endpoint: [9, -8], through: [-5, 8] }
```

```yaml case
name: a through point scaled by a fixed value runs backward to the ray it is written from, and so does a point written from coordinates of both ends
principle: INTERACTION-1.3
doenetML: |
    <mathInput name="a" prefill="2"/><setup><point name="z" fixed>(0,0)</point><math name="af" fixed>$a</math></setup>
    <graph>
      <ray name="o" endpoint="$z" through="(1,3)"/><ray name="m" endpoint="$z" through="($af$o.through.x, $af$o.through.y)"/>
      <point name="om" extend="$o.through"/><point name="mm" extend="$m.through"/>
    </graph>
    <graph>
      <ray name="v" endpoint="(1,2)" through="(-2,3)"/><point name="c" x="$v.through.x" y="$v.endpoint.y"/>
    </graph>
expect:
    renders:
        m: { endpoint: [0, 0], through: [2, 6] }
        c: { coords: [-2, 2] }
    diagnostics:
        - { level: info, marks: 'through="($af$o.through.x, $af$o.through.y)"' }
steps:
    - { do: drag, name: om, to: [-5, 1], expect: { renders: { m: { through: [-10, 2] } } } }
    - { do: drag, name: mm, to: [6, -8], expect: { renders: { o: { through: [3, -4] }, m: { through: [6, -8] } } } }
    - { do: typeMath, name: a, value: "-3", expect: { renders: { o: { through: [3, -4] }, m: { through: [-9, 12] } } } }
    - { do: drag, name: mm, to: [-6, -3], expect: { renders: { o: { through: [2, 1] }, m: { through: [-6, -3] } } } }
    - { do: drag, name: c, to: [-6, 0], expect: { renders: { v: { endpoint: [1, 0], through: [-6, 3] } } } }
    - { do: drag, name: v, to: [[3, -1], [-4, 2]], expect: { renders: { c: { coords: [-4, -1] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"($af$o.through.x, $af$o.through.y)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"($af$o.through.x, $af$o.through.y)\""'
```

## Dragging

### ray.drag: a reader drags the whole ray, which moves without turning

**Statement.** A ray in a graph is dragged whole: its endpoint and its through point move by the same
amount, and its direction stays (INTERACTION-1.4), whatever it is written with. It has no handle to drag
one end alone: an author who wants one writes a point there (`<ray endpoint="$P" through="$Q"/>`, or a
point that extends the part, ray.change). Where the drag lands is what every change does
(INTERACTION-1.2): a part written from a point moves that point. A ray one of whose points is
constrained moves rigidly by where that point lands, and one with a point that can't move stays where it
was. `fixed`, `fixLocation` and `draggable="false"` hold it (INHERITANCE-1.1, INHERITANCE-1.2,
INHERITANCE-1.3), and a reload restores it where the drag left it (SAVING-2.1).

```yaml case
name: a whole drag, whatever the ray is written with, restored after a reload, and what extends it follows
doenetML: |
    <graph>
      <ray name="n"/><ray name="ed" direction="(-8,1)" endpoint="(4,1)"/><ray name="td" direction="(-8,1)" through="(-4,2)"/><ray name="et" endpoint="(4,1)" through="(-4,2)"/>
    </graph>
    <graph name="g2"><ray name="x" extend="$et"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders: { n: { movable: true }, g3.x: { endpoint: [4, 1], through: [-4, 2] } }
steps:
    - { do: drag, name: n, to: [[3, 2], [4, 2]], expect: { renders: { n: { endpoint: [3, 2], through: [4, 2] } } } }
    - { do: drag, name: ed, to: [[7, 3], [-1, 4]], expect: { renders: { ed: { endpoint: [7, 3], through: [-1, 4] } } } }
    - { do: drag, name: td, to: [[7, 3], [-1, 4]], expect: { renders: { td: { endpoint: [7, 3], through: [-1, 4] } } } }
    - { do: drag, name: g3.x, to: [[7, 3], [-1, 4]], expect: { renders: { et: { endpoint: [7, 3], through: [-1, 4] }, g2.x: { endpoint: [7, 3], through: [-1, 4] } } } }
    - { do: drag, name: et, to: [[0, 0], [-8, 1]], expect: { renders: { g3.x: { endpoint: [0, 0], through: [-8, 1] } } } }
    - do: reload
      expect:
          renders:
              n: { endpoint: [3, 2], through: [4, 2] }
              ed: { endpoint: [7, 3], through: [-1, 4] }
              td: { endpoint: [7, 3], through: [-1, 4] }
              et: { endpoint: [0, 0], through: [-8, 1] }
```

```yaml case
name: a whole drag moves the points a ray is written from, and one of them held to a grid moves the whole ray by where it lands
doenetML: |
    <graph>
      <point name="P">(4,1)<constrainToGrid dx="5" dy="3"/></point><point name="Q">(-4,2)</point>
      <ray name="a" endpoint="$P" through="$Q"/><ray name="b" endpoint="$Q" through="$P"/>
      <point name="ae" extend="$a.endpoint"/><vector name="bd" extend="$b.direction"/>
    </graph>
expect:
    renders:
        a: { endpoint: [5, 0], through: [-4, 2] }
        b: { endpoint: [-4, 2], through: [5, 0] }
steps:
    - do: drag
      name: a
      to: [[8, 2], [-1, 4]]
      expect:
          renders:
              a: { endpoint: [10, 3], through: [1, 5] }
              P: { coords: [10, 3] }
              Q: { coords: [1, 5] }
    - do: drag
      name: ae
      to: [-3, -9]
      expect: { renders: { a: { endpoint: [-5, -9], through: [1, 5] } } }
    - do: drag
      name: b
      to: [[2, 7], [-4, -7]]
      expect:
          renders:
              b: { endpoint: [1, 8], through: [-5, -6] }
              P: { coords: [-5, -6] }
    - do: drag
      name: bd
      to: [2, -3]
      expect: { renders: { b: { endpoint: [1, 8], through: [5, 6] } } }
```

```yaml case
name: a ray with a point that can't move stays where it was, and its other point can still be dragged
doenetML: |
    <graph>
      <point name="z" fixed>(0,0)</point><point name="A">(1,3)</point>
      <ray name="r" endpoint="$z" through="$A"/>
    </graph>
expect:
    renders: { r: { endpoint: [0, 0], through: [1, 3] } }
steps:
    - do: drag
      name: r
      to: [[1, 1], [2, 4]]
      expect: { renders: { r: { endpoint: [0, 0], through: [1, 3] }, A: { coords: [1, 3] } } }
    - do: drag
      name: A
      to: [2, 2]
      expect: { renders: { r: { endpoint: [0, 0], through: [2, 2] } } }
expectedFailures:
    cells:
        ref: "#5438"
        reason: "the other point moves"
        fails:
            - "after step 1 (drag): renders r: through"
            - "after step 1 (drag): renders A: coords"
```

```yaml case
name: a ray that is fixed, has its location fixed or isn't draggable stays where it was
principle: [INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <graph><ray name="a" fixed/><ray name="b" fixLocation/><ray name="c" draggable="false"/><ray name="free"/></graph>
expect:
    renders: { a: { movable: false }, b: { movable: false }, c: { movable: false }, free: { movable: true } }
steps:
    - { do: drag, name: a, to: [[1, 1], [2, 1]], expect: { renders: { a: { endpoint: [0, 0], through: [1, 0] } } } }
    - { do: drag, name: b, to: [[1, 1], [2, 1]], expect: { renders: { b: { endpoint: [0, 0], through: [1, 0] } } } }
    - { do: drag, name: c, to: [[1, 1], [2, 1]], expect: { renders: { c: { endpoint: [0, 0], through: [1, 0] } } } }
    - { do: drag, name: free, to: [[1, 1], [2, 1]], expect: { renders: { free: { endpoint: [1, 1], through: [2, 1] } } } }
expectedFailures:
    js:
        ref: "#5441"
        reason: "the ray that isn't draggable moves"
        fails:
            - "after step 3 (drag): renders c: endpoint"
            - "after step 3 (drag): renders c: through"
```

### ray.constraint-target: a point constrained to a ray is held on it, from its endpoint on

**Statement.** A ray is an object a point may be constrained to or attracted to
(`<constrainTo>$r</constrainTo>`, `<attractTo>`, point.constraints): the point is held at the nearest
point of the ray, which goes on past its through point and ends at its endpoint, and follows the ray as
it moves. With `relativeToGraphScales`, nearest is measured in the graph's scales.

```yaml case
name: a point constrained to a ray, past its through point and past its endpoint, as the ray moves
doenetML: |
    <graph>
      <point name="A">(1,2)</point><point name="B">(3,4)</point><ray name="r" endpoint="$A" through="$B"/>
      <point name="P" x="-5" y="2"><constrainTo>$r</constrainTo></point>
    </graph>
expect:
    renders: { P: { coords: [1, 2] } }
steps:
    - { do: drag, name: P, to: [10, 13], expect: { renders: { P: { coords: [11, 12] } } } }
    - { do: drag, name: P, to: [-9, -9], expect: { renders: { P: { coords: [1, 2] } } } }
    - { do: drag, name: P, to: [4, 3], expect: { renders: { P: { coords: [3, 4] } } } }
    - { do: drag, name: r, to: [[4, 2], [6, 4]], expect: { renders: { P: { coords: [4.5, 2.5] } } } }
```

```yaml case
name: a point attracted to a ray moves onto it only when near, past its through point too, and onto its endpoint near it
doenetML: |
    <graph>
      <ray name="r" endpoint="(-4,4)" through="(4,-4)"/>
      <point name="P" x="-5" y="2"><attractTo>$r</attractTo></point>
    </graph>
expect:
    renders: { P: { coords: [-5, 2] } }
steps:
    - { do: drag, name: P, to: [3.3, -3.6], expect: { renders: { P: { coords: [3.45, -3.45] } } } }
    - { do: drag, name: P, to: [7.3, -7.6], expect: { renders: { P: { coords: [7.45, -7.45] } } } }
    - { do: drag, name: P, to: [-4.2, 4.3], expect: { renders: { P: { coords: [-4, 4] } } } }
    - { do: drag, name: P, to: [-4.4, 4.5], expect: { renders: { P: { coords: [-4.4, 4.5] } } } }
```

```yaml case
name: nearest in the graph's scales
doenetML: |
    <graph xMin="-100" xMax="100" yMin="-0.1" yMax="0.1">
      <ray name="r" endpoint="(1,0.05)" through="(-1,-0.05)"/>
      <point name="P" x="-100" y="0.1"><constrainTo relativeToGraphScales>$r</constrainTo></point>
    </graph>
expect:
    renders: { P: { coords: [1, 0.05] } }
steps:
    - { do: drag, name: P, to: [50.5, 0.024], expect: { renders: { P: { coords: [0.5, 0.025] } } } }
```

## Properties

### ray.properties: its endpoint, through point and direction, and an index or an axis reaches a coordinate

**Statement.** `$r.endpoint` and `$r.through` are points and `$r.direction` a vector (PROPERTIES-1.1): an
index or an axis reaches a coordinate (`$r.through[2]`, `$r.endpoint.x`), as a point's does. `$r.numDimensions`
is how many coordinates they have. They show with the ray's display settings, which an extend that
writes one replaces (INHERITANCE-1.8). A ray has no value of its own. Its `draggable`, true unless written,
and `labelPosition`, in lowercase, `center` unless written, are properties too (PROPERTIES-2.1), and its
style is described in words as any object's is (INHERITANCE-1.14): `thick blue ray` for style 1.

```yaml case
name: coordinates by index and by axis, and the settings unless written
doenetML: |
    <graph><ray name="r" endpoint="(1,2)" through="(5,8)"/><point name="P">($r.endpoint.x, $r.through.y)</point></graph>
expect:
    renders: { P: { coords: [1, 8] } }
    references:
        - { ref: $r.endpoint.y, value: 2 }
        - { ref: "$r.through[1]", value: 5 }
        - { ref: "$r.direction[2]", value: 6 }
        - { ref: $r.direction.x, value: 4 }
        - { ref: $r.numDimensions, value: 2 }
        - { ref: $r.draggable, value: true }
        - { ref: $r.labelPosition, value: center }
```

```yaml case
name: the settings as written, and no value of its own
doenetML: |
    <graph><ray name="r" draggable="false" labelPosition="LowerRight"/></graph><p>$r.value</p>
expect:
    shows: "[graph: ray] ⟦⟧"
    references:
        - { ref: $r.draggable, value: false }
        - { ref: $r.labelPosition, value: lowerright }
    diagnostics:
        - { level: error, marks: $r.value }
```

```yaml case
name: its parts show with its display settings, and an extend's own
principle: INHERITANCE-1.8
doenetML: |
    <setup>
      <ray endpoint="(2.58106823,510.523950183)" through="(5.2164162,623.5234601)" name="a"/><ray extend="$a" name="b" displayDigits="6"/><ray extend="$a" name="c" displayDecimals="0"/>
    </setup>
    <p name="p"><vector extend="$a.direction"/> <point extend="$a.endpoint"/> <point extend="$a.through"/></p>
    <p name="q"><vector extend="$b.direction"/> <point extend="$b.endpoint"/> <point extend="$b.through"/></p>
    <p name="r"><vector extend="$c.direction"/> <point extend="$c.endpoint"/> <point extend="$c.through"/></p>
expect:
    showsOf:
        - { name: p, shows: "(2.64, 113) (2.58, 510.52) (5.22, 623.52)" }
        - { name: q, shows: "(2.63535, 113) (2.58107, 510.524) (5.21642, 623.523)" }
        - { name: r, shows: "(3, 113) (3, 511) (5, 624)" }
```

```yaml case
name: a ray's style in words
principle: INHERITANCE-1.14
doenetML: |
    <setup>
      <styleDefinition styleNumber="1" lineColor="brown"/><styleDefinition styleNumber="2" lineColor="#540907" lineColorWord="dark red"/>
    </setup>
    <graph><ray name="A"/><ray name="B" styleNumber="2"/><ray name="C" styleNumber="5"/></graph>
    <p name="p">$A.styleDescription, $B.styleDescriptionWithNoun, $C.styleDescriptionWithNoun</p>
expect:
    showsOf: [{ name: p, shows: "thick brown, dark red ray, thin black ray" }]
```

```yaml case
name: a ray's style in words, in style 1
principle: INHERITANCE-1.14
doenetML: <graph><ray name="r"/></graph><p>$r.styleDescription, $r.styleDescriptionWithNoun</p>
expect: { shows: "[graph: ray] thick blue, thick blue ray" }
```

## Drawing

### ray.drawn: a ray is drawn from its endpoint through its through point, with its label along it

**Statement.** A ray in a graph is drawn as a line in its style (INHERITANCE-1.11), from its endpoint on
through its through point. It isn't filled, and has no `filled` or `label` attribute: written, each is an
attribute the tag doesn't have (DIAGNOSTICS-2.8). It is labeled as every object is (INHERITANCE-1.9), by a
`<label>` child or, with `labelIsName`, by its name, and `labelPosition` says where the label is drawn:
`center` (the default), `upperRight`, `upperLeft`, `lowerRight`, `lowerLeft`, `top`, `bottom`, `left` or
`right`, in any case. Another value is invalid, an error at `labelPosition`, and the label is drawn at the
center (DIAGNOSTICS-2.8). Outside a graph a ray draws nothing, and its properties can still be read: at the
document's top level with no diagnostic, and in a paragraph with a warning (DIAGNOSTICS-2.1).

```yaml case
name: a label child with math, a name, and where the label is drawn
doenetML: |
    <graph>
      <ray name="r"><label><m>\vec{v}</m></label></ray>
      <ray name="AB" labelIsName labelPosition="upperLeft"/>
      <ray name="s"/>
    </graph>
expect:
    renders:
        r: { endpoint: [0, 0], through: [1, 0], label: '\(\vec{v}\)', labelHasLatex: true, labelPosition: center }
        AB: { label: AB, labelPosition: upperleft }
        s: { label: "" }
```

```yaml case
name: each labelPosition, in any case
doenetML: |
    <graph>
      <ray name="a" labelIsName labelPosition="upperRight"/><ray name="b" labelIsName labelPosition="LOWERRIGHT"/><ray name="c" labelIsName labelPosition="lowerLeft"/>
      <ray name="d" labelIsName labelPosition="top"/><ray name="e" labelIsName labelPosition="Bottom"/><ray name="f" labelIsName labelPosition="left"/>
      <ray name="h" labelIsName labelPosition="right"/><ray name="i" labelIsName labelPosition="Center"/>
    </graph>
expect:
    renders:
        a: { labelPosition: upperright }
        b: { labelPosition: lowerright }
        c: { labelPosition: lowerleft }
        d: { labelPosition: top }
        e: { labelPosition: bottom }
        f: { labelPosition: left }
        h: { labelPosition: right }
        i: { labelPosition: center }
```

```yaml case
name: a labelPosition that isn't one, and the attributes a ray doesn't have
doenetML: |
    <graph><ray name="t" labelIsName labelPosition="foo"/></graph>
    <graph><ray name="u" label="x"/></graph>
    <graph><ray name="v" filled/></graph>
expect:
    shows: "[graph: ray] ⟦⟧ [graph: ray] ⟦⟧ [graph: ray] ⟦⟧"
    renders: { t: { label: t, labelPosition: center }, u: { label: "" } }
    diagnostics:
        - { level: error, marks: 'labelPosition="foo"' }
        - { level: error, marks: 'label="x"' }
        - { level: error, marks: filled }
expectedFailures:
    js:
        ref: "#2825, #3072"
        reason: "no error box, and an info at the whole tag for the position"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"foo\""'
            - 'after the load: unexpected info doenet-i0048 at "<ray name=\"t\" labelIsName labelPosition=\"foo\"/>"'
```

```yaml case
name: outside a graph a ray draws nothing, with a warning at one in a paragraph
doenetML: |
    <ray name="r" endpoint="(1,2)" through="(3,5)"/>
    <p>a <ray endpoint="(1,2)" through="(3,5)"/> b $r.direction</p>
expect:
    shows: a b (2,3)
    diagnostics:
        - { level: warning, marks: '<ray endpoint="(1,2)" through="(3,5)"/>' }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the whole paragraph"
        fails:
            - 'after the load: no warning at "<ray endpoint=\"(1,2)\" through=\"(3,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>a <ray endpoint=\"(1,2)\" through=\"(3,5)\"/> b $r.direction</p>"'
    cells:
        ref: "#4061"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<ray endpoint=\"(1,2)\" through=\"(3,5)\"/>"'
```
