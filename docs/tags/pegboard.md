# `<pegboard>`

What a `<pegboard>` does: pegs at the points of a lattice over a graph. This is a tag spec
([README](README.md)): each statement has an id from what it says, `pegboard.lattice`, and under it the
cases that check it, run on the JavaScript core and the cells core.

### pegboard.lattice: a peg at each point `dx` and `dy` apart, from its offsets

**Statement.** There is a peg at each point `(xOffset + m dx, yOffset + n dy)`, for `m` and `n` whole
numbers; `dx` and `dy` are 1 and the offsets 0 when they aren't written. Each is a property
(PROPERTIES-2.1). A `dx` or a `dy` that is 0, or isn't a number, is an error at the attribute, read
as not written, and one written empty is read as not written with a warning (DIAGNOSTICS-2.8). A `dx` or a `dy` that a reader could make 0, or
not a number, has an info at it, at load (DIAGNOSTICS-2.9), and is read as not written while it is 0 or
holds something that isn't a number, as `k`, or nothing, once it is cleared
(DIAGNOSTICS-2.8).

```yaml case
name: the lattice when nothing is written, and as written
doenetML: <graph><pegboard name="a"/><pegboard name="b" dx="0.5" dy="2" xOffset="0.25" yOffset="-1"/></graph>
expect:
    shows: "[graph: pegboard, pegboard]"
    renders:
        a: { kind: pegboard, dx: 1, dy: 1, xOffset: 0, yOffset: 0 }
        b: { dx: 0.5, dy: 2, xOffset: 0.25, yOffset: -1 }
    references:
        - { ref: $a.dx, value: 1 }
        - { ref: $a.dy, value: 1 }
        - { ref: $a.xOffset, value: 0 }
        - { ref: $a.yOffset, value: 0 }
        - { ref: $b.dx, value: 0.5 }
        - { ref: $b.dy, value: 2 }
        - { ref: $b.xOffset, value: 0.25 }
        - { ref: $b.yOffset, value: -1 }
```

```yaml case
name: a dx or dy that is 0 or isn't a number is an error at it, and an empty one a warning, read as not written
principle: DIAGNOSTICS-2.8
doenetML: <graph><pegboard name="a" dx="0"/><pegboard name="b" dy="0"/><pegboard name="c" dx="k"/><pegboard name="d" dx=""/></graph>
expect:
    renders:
        a: { dx: 1 }
        b: { dy: 1 }
        c: { dx: 1 }
        d: { dx: 1 }
    diagnostics:
        - { level: error, marks: 'dx="0"' }
        - { level: error, marks: 'dy="0"' }
        - { level: error, marks: 'dx="k"' }
        - { level: warning, marks: 'dx=""' }
expectedFailures:
    js:
        ref: "#5234, #4169"
        reason: "used as written, with no diagnostic"
        fails:
            - "after the load: renders a: dx"
            - "after the load: renders b: dy"
            - "after the load: renders c: dx"
            - "after the load: renders d: dx"
            - 'after the load: no error at "dx=\"0\""'
            - 'after the load: no error at "dy=\"0\""'
            - 'after the load: no error at "dx=\"k\""'
            - 'after the load: no warning at "dx=\"\""'
    cells:
        ref: "#5234"
        reason: "0 is used as written, with no diagnostic"
        fails:
            - "after the load: renders a: dx"
            - "after the load: renders b: dy"
            - 'after the load: no error at "dx=\"0\""'
            - 'after the load: no error at "dy=\"0\""'
```

```yaml case
name: a dx or dy a reader can make 0, or not a number, or clear, has an info at it, at load, and is read as not written while it is
principle: [DIAGNOSTICS-2.8, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="n" prefill="2"/>
    <graph><pegboard name="a" dx="$n"/><pegboard name="b" dy="$n"/></graph>
expect:
    renders: { a: { dx: 2 }, b: { dy: 2 } }
    diagnostics:
        - { level: info, marks: 'dx="$n"' }
        - { level: info, marks: 'dy="$n"' }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect: { renders: { a: { dx: 1 }, b: { dy: 1 } } }
    - do: typeMath
      name: n
      value: "4"
      expect: { renders: { a: { dx: 4 }, b: { dy: 4 } } }
    - do: typeMath
      name: n
      value: "k"
      expect: { renders: { a: { dx: 1 }, b: { dy: 1 } } }
    - do: typeMath
      name: n
      value: ""
      expect: { renders: { a: { dx: 1 }, b: { dy: 1 } } }
expectedFailures:
    js:
        ref: "#3949, #5234"
        reason: "no info, and 0, k and nothing are used as entered"
        fails:
            - 'no info at "dx=\"$n\""'
            - 'no info at "dy=\"$n\""'
            - "after step 1 (typeMath): renders a: dx"
            - "after step 1 (typeMath): renders b: dy"
            - "after step 3 (typeMath): renders a: dx"
            - "after step 3 (typeMath): renders b: dy"
            - "after step 4 (typeMath): renders a: dx"
            - "after step 4 (typeMath): renders b: dy"
    cells:
        ref: "#5180, #5234"
        reason: "no info, and 0, k and nothing are used as entered"
        fails:
            - 'no info at "dx=\"$n\""'
            - 'no info at "dy=\"$n\""'
            - "after step 1 (typeMath): renders a: dx"
            - "after step 1 (typeMath): renders b: dy"
            - "after step 3 (typeMath): renders a: dx"
            - "after step 3 (typeMath): renders b: dy"
            - "after step 4 (typeMath): renders a: dx"
            - "after step 4 (typeMath): renders b: dy"
```

### pegboard.no-label: it takes no label

**Statement.** A pegboard covers the graph, so there is nowhere to draw a label: a `<label>` in it does
nothing, with a warning at it (DIAGNOSTICS-2.1).

```yaml case
name: a label in it does nothing, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: <graph><pegboard name="a"><label>a pegboard</label></pegboard></graph>
expect:
    shows: "[graph: pegboard]"
    renders: { a: { dx: 1 } }
    diagnostics: [{ level: warning, marks: "<label>a pegboard</label>" }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the whole pegboard"
        fails:
            - 'after the load: no warning at "<label>a pegboard</label>"'
            - 'after the load: unexpected warning doenet-w0107 at "<pegboard name=\"a\"><label>a pegboard</label></pegboard>"'
    cells:
        ref: "#4061"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<label>a pegboard</label>"'
```
