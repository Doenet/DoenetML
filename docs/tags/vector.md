# `<vector>`

What a `<vector>` does: how its tail, its head and its displacement are written and follow each
other, what a change to one of them keeps, how a reader drags it, what its value is and how it
shows outside a graph, and how it is drawn. This is a tag spec ([README](README.md)): each
statement has an id from what it says, `vector.head-tail`, and under it the cases that check it,
run on the JavaScript core and the cells core. The statements are grouped under headings that
carry no id. What every graphical object shares (`fixed`, `fixLocation`, `draggable`, a drag
passing back through what the vector is written from, a reference, a reload, being drawn in a
style) is stated by the principles, and checked there, with vectors among their cases; a
statement here names the principle, and its cases check only what is particular to a vector.

A result reads as the principle cases do: `shows` is what the document shows, a vector outside a
graph showing its displacement, `(1, 2)`, and a graph the kinds it draws, `[graph: vector]`;
`renders` is what a vector in a graph is drawn as (its tail and head, label, style, and which of
its parts a reader can drag); a reference check is a reference's exact `value`, written at the end
of the document (or inside `at`) without changing it.

## Tail, head and displacement

### vector.head-tail: a vector is given by two of its tail, its head and its displacement

**Statement.** A vector has a tail, a head and a displacement, the head minus the tail. It is
written with any two of them: `tail` and `head`, `tail` and its displacement, or `head` and its
displacement (its displacement written as its content or in `displacement`, `xs`, `x`, `y` or
`z`, vector.displacement). What isn't written is taken from what is: the tail is the origin when
neither it nor the head and the displacement together give it, and the displacement is (1, 0)
when neither it nor the tail and the head together give it. So `<vector/>` goes from (0, 0) to
(1, 0), `<vector head="(2,3)"/>` from the origin, and `<vector tail="(3,4)"/>` to (4, 4). Given all
three, the head is ignored, with a warning at `head` (DIAGNOSTICS-2.2). When what is written gives
different numbers of coordinates (`tail="(3,4,5)"` with `head="(1,2)"`), the vector has no value,
with a warning at the vector that names both. One part may be written from another of the
vector's own (`head="$(v.tail)"`): it is that part, and follows it.

```yaml case
name: nothing written is from the origin to (1,0)
doenetML: <graph><vector name="v"/></graph>
expect:
    shows: "[graph: vector]"
    renders:
        v: { tail: [0, 0], head: [1, 0] }
    references:
        - { ref: $v.tail, value: "(0,0)" }
        - { ref: $v.head, value: "(1,0)" }
        - { ref: $v.displacement, value: "(1,0)" }
```

```yaml case
name: a tail alone has the displacement (1,0); a head alone is from the origin
doenetML: |
    <graph>
      <vector name="t" tail="(3,4)"/>
      <vector name="h" head="(-4,2)"/>
    </graph>
expect:
    renders:
        t: { tail: [3, 4], head: [4, 4] }
        h: { tail: [0, 0], head: [-4, 2] }
    references:
        - { ref: $t.displacement, value: "(1,0)" }
        - { ref: $h.displacement, value: "(-4,2)" }
```

```yaml case
name: a displacement alone is from the origin
doenetML: <graph><vector name="v" displacement="(-4,2)"/></graph>
expect:
    renders:
        v: { tail: [0, 0], head: [-4, 2] }
```

```yaml case
name: any two give the third
doenetML: |
    <graph>
      <vector name="th" tail="(4,1)" head="(-4,2)"/>
      <vector name="td" tail="(4,1)" displacement="(-8,1)"/>
      <vector name="hd" head="(-4,2)" displacement="(-8,1)"/>
    </graph>
expect:
    renders:
        th: { tail: [4, 1], head: [-4, 2] }
        td: { tail: [4, 1], head: [-4, 2] }
        hd: { tail: [4, 1], head: [-4, 2] }
    references:
        - { ref: $th.displacement, value: "(-8,1)" }
        - { ref: $td.head, value: "(-4,2)" }
        - { ref: $hd.tail, value: "(4,1)" }
```

```yaml case
name: given all three, the head is ignored, with a warning
doenetML: <graph><vector name="v" head="(1,2)" tail="(3,4)" displacement="(5,6)"/></graph>
expect:
    references:
        - { ref: $v.head, value: "(8,10)" }
    diagnostics:
        - { level: warning, marks: 'head="(1,2)"', code: doenet-w0007 }
expectedFailures:
    cells:
        ref: "#3075"
        reason: "a diagnostic about an attribute marks the whole tag"
        fails:
            - 'after the load: no warning at "head=\"(1,2)\""'
            - 'after the load: unexpected warning doenet-w0007 at'
```

```yaml case
name: pieces with different numbers of coordinates give no value, with a warning
doenetML: |
    <vector name="a" head="(1,2)" tail="(3,4,5)"/>
    <vector name="b" head="(1,2)" displacement="(3,4,5)"/>
    <vector name="c" tail="(1,2)" displacement="(3,4,5)"/>
expect:
    shows: "＿ ＿ ＿"
    diagnostics:
        - level: warning
          marks: <vector name="a" head="(1,2)" tail="(3,4,5)"/>
          quotes: ["`tail`", "`head`"]
          code: doenet-w0008
        - level: warning
          marks: <vector name="b" head="(1,2)" displacement="(3,4,5)"/>
          quotes: ["`displacement`", "`head`"]
          code: doenet-w0008
        - level: warning
          marks: <vector name="c" tail="(1,2)" displacement="(3,4,5)"/>
          quotes: ["`displacement`", "`tail`"]
          code: doenet-w0008
expectedFailures:
    js:
        ref: "#3426"
        reason: "with its displacement written, the vector shows the displacement"
        fails:
            - 'after the load: shows'
    cells:
        ref: "#2989"
        reason: "a vector has two coordinates: three are an error, cells-bad-math"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at'
            - 'after the load: unexpected error cells-bad-math at'
```

```yaml case
name: an x giving two components and a head with three give no value, and a tail that isn't coordinates gives only its own warning
doenetML: |
    <vector name="a" x="3" head="(5,6,7)"/>
    <vector name="b" x="3" tail="[1,2]"/>
expect:
    shows: "＿ ( 3, 0 )"
    diagnostics:
        - level: warning
          marks: <vector name="a" x="3" head="(5,6,7)"/>
          quotes: ["`x`", "`head`", "`z`"]
          code: doenet-w0008
        - level: warning
          marks: tail="[1,2]"
expectedFailures:
    js:
        ref: "#3426"
        reason: "with x written, the vector shows (3, 0), though the warning says it has no value"
        fails:
            - 'after the load: shows'
    cells:
        ref: "#2989"
        reason: "a vector has two coordinates: three are an error, cells-bad-math"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at'
            - 'after the load: unexpected error cells-bad-math at'
```

```yaml case
name: a part written from another of the vector's own parts follows it
doenetML: |
    <graph>
      <vector name="v1" head="$(v1.tail)" tail="(3,4)"/>
      <vector name="v2" head="$(v2.displacement)" displacement="(3,4)"/>
      <vector name="v4" tail="$(v4.displacement)" displacement="(3,4)"/>
    </graph>
expect:
    renders:
        v1: { tail: [3, 4], head: [3, 4] }
        v2: { tail: [0, 0], head: [3, 4] }
        v4: { tail: [3, 4], head: [6, 8] }
steps:
    - do: drag
      name: v1
      part: head
      to: [1, 2]
      expect:
          renders:
              v1: { tail: [1, 2], head: [1, 2] }
```

### vector.displacement: its displacement is one value, written as its content or in its attributes

**Statement.** A vector's displacement is one value, a tuple or a vector in brackets, written as
its content or in `displacement`; `xs="3 4"` gives it as a list of components, and `x`, `y` and
`z` one component each. The content may be any math whose value is a tuple or a vector: a
`<point>`, a `<vector>`, a `<math>`, a `<coords>`, a reference to one of them, or arithmetic on
them (`(3,4) + 2(1,-1)`). `⟨5,6⟩` is the displacement (5, 6). A single value is a vector of one
dimension, and a tuple of three a vector of three. A comma outside brackets, as in
`<vector>1, 2</vector>` or `head="1, 2"`, is an error. Which of these comes first when several are
written, what `x`, `y` or `z` alone give, and how many components content known only as the
document runs gives, is VALUES-2.6's order, as for a point; an array, a set or an interval isn't
coordinates and gives a blank, which takes no drag, with a warning, or an info where a value
decides it (DIAGNOSTICS-2.2), and so does an entry of a `<list type="vector">` written that way,
with the warning at the list. A drag of a vector passes back to what its displacement
is written from (INTERACTION-1.2), as vector.drag says.

```yaml case
name: a tuple, a point, a vector, a math and coords as content, and xs, x and y as attributes
doenetML: |
    <coords name="c">(-4,2)</coords>
    <graph>
      <vector name="a">(-4,2)</vector>
      <vector name="b"><point>(-4,2)</point></vector>
      <vector name="d"><vector>(-4,2)</vector></vector>
      <vector name="e"><math>(-4,2)</math></vector>
      <vector name="f"><coords extend="$c"/></vector>
      <vector name="g" xs="-4 2"/>
      <vector name="h" x="-4" y="2"/>
      <vector name="i" y="2"/>
    </graph>
expect:
    renders:
        a: { tail: [0, 0], head: [-4, 2] }
        b: { tail: [0, 0], head: [-4, 2] }
        d: { tail: [0, 0], head: [-4, 2] }
        e: { tail: [0, 0], head: [-4, 2] }
        f: { tail: [0, 0], head: [-4, 2] }
        g: { tail: [0, 0], head: [-4, 2] }
        h: { tail: [0, 0], head: [-4, 2] }
        i: { tail: [0, 0], head: [0, 2] }
expectedFailures:
    cells:
        ref: "#3429"
        reason: "an extend of a coords as content is an error, cells-bad-math"
        fails:
            - 'after the load: renders f:'
            - 'after the load: unexpected error cells-bad-math at'
```

```yaml case
name: a drag passes back to the content each displacement is written from
doenetML: |
    <coords name="c">(-4,2)</coords>
    <graph>
      <vector name="b"><point name="P">(-4,2)</point></vector>
      <vector name="d"><vector name="w">(-4,2)</vector></vector>
      <vector name="e"><math name="m">(-4,2)</math></vector>
      <vector name="f"><coords extend="$c"/></vector>
    </graph>
expect:
    renders:
        b: { tail: [0, 0], head: [-4, 2] }
        d: { tail: [0, 0], head: [-4, 2] }
        e: { tail: [0, 0], head: [-4, 2] }
        f: { tail: [0, 0], head: [-4, 2] }
steps:
    - do: drag
      name: b
      to: [1, 2]
      expect:
          references:
              - { ref: $P, value: "(1,2)" }
    - do: drag
      name: d
      to: [3, 4]
      expect:
          references:
              - { ref: $w, value: "(3,4)" }
    - do: drag
      name: e
      to: [5, 6]
      expect:
          references:
              - { ref: $m, value: "(5,6)" }
    - do: drag
      name: f
      to: [7, 8]
      expect:
          references:
              - { ref: $c, value: "(7,8)" }
expectedFailures:
    cells:
        ref: "#3429"
        reason: "an extend of a coords as content is an error, cells-bad-math, so it can't be dragged"
        fails:
            - 'renders f:'
            - 'unexpected error cells-bad-math at'
            - 'after step 4 (drag): Error: no drag for a <_error>'
```

```yaml case
name: arithmetic on vectors, points and tuples
doenetML: |
    <math name="m" fixed>(6,3)</math>
    <graph>
      <vector name="v">(3,4) + 2(1,-1)</vector>
      <vector name="w">2$m - 3$v</vector>
    </graph>
expect:
    references:
        - { ref: $v.displacement, value: "(5,2)" }
        - { ref: $w.displacement, value: "(-3,0)" }
```

```yaml case
name: angle brackets are a vector
doenetML: <vector name="v">⟨5,6⟩</vector>
expect:
    shows: "(5,6)"
```

```yaml case
name: one value is a vector of one dimension; three, of three
doenetML: |
    <vector name="a">1</vector>
    <vector name="b">(1,2,3)</vector>
expect:
    shows: "1 (1,2,3)"
    references:
        - { ref: $a.head, value: 1 }
        - { ref: $a.tail, value: 0 }
        - { ref: $b.numDimensions, value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a vector has two coordinates: one or three are an error, cells-bad-math"
        fails:
            - 'after the load: shows'
            - 'after the load: $a.head is'
            - 'after the load: $a.tail is'
            - 'after the load: $b.numDimensions is'
            - 'after the load: unexpected error cells-bad-math at'
```

```yaml case
name: a comma outside brackets is an error
doenetML: |
    <vector name="a">1, 2</vector>
    <vector name="b" head="1, 2"/>
expect:
    diagnostics:
        - { level: error, marks: '<vector name="a">1, 2</vector>', code: doenet-e0098 }
        - { level: error, marks: '<vector name="b" head="1, 2"/>', code: doenet-e0098 }
```

```yaml case
name: an array, a set or an interval isn't coordinates, and a blank takes no drag
doenetML: |
    <math name="arr">[5,6]</math>
    <graph>
      <vector name="v">$arr</vector>
      <vector name="w">[5,6)</vector>
      <vector name="u">{5,6}</vector>
    </graph>
    <p name="p">$arr; $v $w $u</p>
expect:
    showsOf:
        - { name: p, shows: "[5,6]; ＿ ＿ ＿" }
    diagnostics:
        - { level: info, marks: <vector name="v">$arr</vector>, code: doenet-i0053 }
        - { level: warning, marks: '<vector name="w">[5,6)</vector>' }
        - { level: warning, marks: '<vector name="u">{5,6}</vector>' }
steps:
    - do: drag
      name: v
      to: [4, 7]
      expect:
          showsOf:
              - { name: p, shows: "[5,6]; ＿ ＿ ＿" }
          diagnostics:
              - { level: info, marks: <vector name="v">$arr</vector>, code: doenet-i0053 }
              - { level: warning, marks: '<vector name="w">[5,6)</vector>' }
              - { level: warning, marks: '<vector name="u">{5,6}</vector>' }
expectedFailures:
    cells:
        ref: "#3327, #3371"
        reason: "a set or an interval is read as the coordinates (5, 6), with no warning, and an array from a math is an arity error"
        fails:
            - "after the load: p shows"
            - "after the load: no info at"
            - "after the load: no warning at"
            - "after the load: unexpected error cells-arity-mismatch at"
            - "after step 1 (drag): Error: no drag for a <_error>"
```

```yaml case
name: content whose size is known only as the document runs gives as many components as its value
doenetML: |
    <list name="ml" type="math">(1,2) (4,5) 5</list>
    <mathInput name="i" prefill="2"/>
    <vector name="v" x="3">$ml[$i]</vector>
    <p name="p">$v</p>
expect:
    showsOf:
        - { name: p, shows: "(3, 5)" }
steps:
    - do: typeMath
      name: i
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "3" }
          diagnostics:
              - { level: info, marks: '<vector name="v" x="3">$ml[$i]</vector>', code: doenet-w0202 }
expectedFailures:
    cells:
        ref: "#3444"
        reason: "a vector's content of unknown size is an error (arity mismatch)"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-arity-mismatch at'
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): no info at'
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at'
```

```yaml case
name: an entry of a list of vectors written as an array is blank, with a warning at the list
doenetML: |
    <list name="lv" type="vector">(1,2) [5,6]</list>
expect:
    shows: "(1, 2), ＿"
    diagnostics:
        - { level: warning, marks: '<list name="lv" type="vector">(1,2) [5,6]</list>' }
expectedFailures:
    cells:
        ref: "#3445"
        reason: 'unsupported: a <list type="vector">'
        fails:
            - "after the load: shows"
            - "after the load: no warning at"
            - 'after the load: unexpected error cells-unsupported at'
```

## Changing it

### vector.change: a change to its tail, head or displacement keeps what the vector is written with

**Statement.** A change to one of a vector's tail, head and displacement, through a reference to
it, an input bound to it, an `<updateValue>` or a point that extends it, changes that one and
keeps one of the others. A change to the tail keeps the head, but in a vector written with its
displacement and not its head (or with neither, so that its displacement is (1, 0)), which keeps
its displacement and so moves as a whole. A change to the head keeps the tail, but in a vector
written with its head and its displacement, which keeps its displacement and so moves as a whole.
A change to the displacement keeps the tail, but in a vector written with its head and its
displacement, which keeps its head. A change to a vector's whole value, its displacement,
can't change its number of coordinates (INTERACTION-1.6).

```yaml case
name: a change to the tail keeps the head, or the displacement of a vector written without its head
doenetML: |
    <graph>
      <vector name="vt" tail="(1,2)"/>
      <vector name="vh" head="(-3,4)"/>
      <vector name="vd" displacement="(-5,-6)"/>
      <vector name="vth" tail="(7,-8)" head="(-1,-2)"/>
      <vector name="vtd" tail="(3,-4)" displacement="(5,6)"/>
      <vector name="vhd" head="(-7,8)" displacement="(9,10)"/>
    </graph>
    <graph>
      <point extend="$vt.tail" name="tvt"/>
      <point extend="$vh.tail" name="tvh"/>
      <point extend="$vd.tail" name="tvd"/>
      <point extend="$vth.tail" name="tvth"/>
      <point extend="$vtd.tail" name="tvtd"/>
      <point extend="$vhd.tail" name="tvhd"/>
    </graph>
expect:
    renders:
        vt: { tail: [1, 2], head: [2, 2] }
        vh: { tail: [0, 0], head: [-3, 4] }
        vd: { tail: [0, 0], head: [-5, -6] }
        vth: { tail: [7, -8], head: [-1, -2] }
        vtd: { tail: [3, -4], head: [8, 2] }
        vhd: { tail: [-16, -2], head: [-7, 8] }
steps:
    - do: drag
      name: tvt
      to: [0, 1]
      expect:
          renders:
              vt: { tail: [0, 1], head: [1, 1] }
    - do: drag
      name: tvh
      to: [0, 1]
      expect:
          renders:
              vh: { tail: [0, 1], head: [-3, 4] }
    - do: drag
      name: tvd
      to: [0, 1]
      expect:
          renders:
              vd: { tail: [0, 1], head: [-5, -5] }
    - do: drag
      name: tvth
      to: [0, 1]
      expect:
          renders:
              vth: { tail: [0, 1], head: [-1, -2] }
    - do: drag
      name: tvtd
      to: [0, 1]
      expect:
          renders:
              vtd: { tail: [0, 1], head: [5, 7] }
    - do: drag
      name: tvhd
      to: [0, 1]
      expect:
          renders:
              vhd: { tail: [0, 1], head: [-7, 8] }
          references:
              - { ref: $vhd.displacement, value: "(-7,7)" }
```

```yaml case
name: a change to the head keeps the tail, or the displacement of a vector written with its head and displacement
doenetML: |
    <graph>
      <vector name="vt" tail="(1,2)"/>
      <vector name="vh" head="(-3,4)"/>
      <vector name="vd" displacement="(-5,-6)"/>
      <vector name="vth" tail="(7,-8)" head="(-1,-2)"/>
      <vector name="vtd" tail="(3,-4)" displacement="(5,6)"/>
      <vector name="vhd" head="(-7,8)" displacement="(9,10)"/>
    </graph>
    <graph>
      <point extend="$vt.head" name="hvt"/>
      <point extend="$vh.head" name="hvh"/>
      <point extend="$vd.head" name="hvd"/>
      <point extend="$vth.head" name="hvth"/>
      <point extend="$vtd.head" name="hvtd"/>
      <point extend="$vhd.head" name="hvhd"/>
    </graph>
expect:
    renders:
        vt: { tail: [1, 2], head: [2, 2] }
        vh: { tail: [0, 0], head: [-3, 4] }
        vd: { tail: [0, 0], head: [-5, -6] }
        vth: { tail: [7, -8], head: [-1, -2] }
        vtd: { tail: [3, -4], head: [8, 2] }
        vhd: { tail: [-16, -2], head: [-7, 8] }
steps:
    - do: drag
      name: hvt
      to: [2, 3]
      expect:
          renders:
              vt: { tail: [1, 2], head: [2, 3] }
    - do: drag
      name: hvh
      to: [2, 3]
      expect:
          renders:
              vh: { tail: [0, 0], head: [2, 3] }
    - do: drag
      name: hvd
      to: [2, 3]
      expect:
          renders:
              vd: { tail: [0, 0], head: [2, 3] }
    - do: drag
      name: hvth
      to: [2, 3]
      expect:
          renders:
              vth: { tail: [7, -8], head: [2, 3] }
    - do: drag
      name: hvtd
      to: [2, 3]
      expect:
          renders:
              vtd: { tail: [3, -4], head: [2, 3] }
    - do: drag
      name: hvhd
      to: [2, 3]
      expect:
          renders:
              vhd: { tail: [-7, -7], head: [2, 3] }
          references:
              - { ref: $vhd.displacement, value: "(9,10)" }
```

```yaml case
name: a change to the displacement keeps the tail, or the head of a vector written with its head and displacement
doenetML: |
    <graph>
      <vector name="vt" tail="(1,2)"/>
      <vector name="vh" head="(-3,4)"/>
      <vector name="vd" displacement="(-5,-6)"/>
      <vector name="vth" tail="(7,-8)" head="(-1,-2)"/>
      <vector name="vtd" tail="(3,-4)" displacement="(5,6)"/>
      <vector name="vhd" head="(-7,8)" displacement="(9,10)"/>
    </graph>
    <graph>
      <point extend="$vt.displacement" name="dvt"/>
      <point extend="$vh.displacement" name="dvh"/>
      <point extend="$vd.displacement" name="dvd"/>
      <point extend="$vth.displacement" name="dvth"/>
      <point extend="$vtd.displacement" name="dvtd"/>
      <point extend="$vhd.displacement" name="dvhd"/>
    </graph>
expect:
    renders:
        vt: { tail: [1, 2], head: [2, 2] }
        vh: { tail: [0, 0], head: [-3, 4] }
        vd: { tail: [0, 0], head: [-5, -6] }
        vth: { tail: [7, -8], head: [-1, -2] }
        vtd: { tail: [3, -4], head: [8, 2] }
        vhd: { tail: [-16, -2], head: [-7, 8] }
steps:
    - do: drag
      name: dvt
      to: [1, 1]
      expect:
          renders:
              vt: { tail: [1, 2], head: [2, 3] }
    - do: drag
      name: dvh
      to: [1, 1]
      expect:
          renders:
              vh: { tail: [0, 0], head: [1, 1] }
    - do: drag
      name: dvd
      to: [1, 1]
      expect:
          renders:
              vd: { tail: [0, 0], head: [1, 1] }
    - do: drag
      name: dvth
      to: [1, 1]
      expect:
          renders:
              vth: { tail: [7, -8], head: [8, -7] }
    - do: drag
      name: dvtd
      to: [1, 1]
      expect:
          renders:
              vtd: { tail: [3, -4], head: [4, -3] }
    - do: drag
      name: dvhd
      to: [1, 1]
      expect:
          renders:
              vhd: { tail: [-8, 7], head: [-7, 8] }
```

```yaml case
name: an updateValue on the tail, the head and the displacement changes them as a point extending each does
doenetML: |
    <graph>
      <vector name="v">(3,4)</vector>
    </graph>
    <updateValue name="uvTail" target="$v.tail" newValue="(7,8)"/>
    <updateValue name="uvHead" target="$v.head" newValue="(8,9)"/>
    <updateValue name="uvDisplacement" target="$v.displacement" newValue="(9,1)"/>
expect:
    renders:
        v: { tail: [0, 0], head: [3, 4] }
steps:
    - do: click
      name: uvTail
      expect:
          renders:
              v: { tail: [7, 8], head: [10, 12] }
    - do: click
      name: uvHead
      expect:
          renders:
              v: { tail: [7, 8], head: [8, 9] }
    - do: click
      name: uvDisplacement
      expect:
          renders:
              v: { tail: [7, 8], head: [16, 9] }
```

```yaml case
name: inputs bound to the head, tail and displacement, of the vector and of an extend
principle: PROPERTIES-1.2
doenetML: |
    <vector name="v"/>
    <vector name="v2" extend="$v"/>
    <p>
      <mathInput bindValueTo="$v.head" name="mivh"/>
      <mathInput bindValueTo="$v.tail" name="mivt"/>
      <mathInput bindValueTo="$v.displacement" name="mivd"/>
    </p>
    <p><mathInput bindValueTo="$v2.tail" name="miv2t"/></p>
expect:
    references:
        - { ref: $v.tail, value: "(0,0)" }
        - { ref: $v.head, value: "(1,0)" }
steps:
    - do: typeMath
      name: mivh
      value: "(6,9)"
      expect:
          references:
              - { ref: $v.tail, value: "(0,0)" }
              - { ref: $v.head, value: "(6,9)" }
              - { ref: $v2.head, value: "(6,9)" }
    - do: typeMath
      name: mivt
      value: "(-3,7)"
      expect:
          references:
              - { ref: $v.tail, value: "(-3,7)" }
              - { ref: $v.head, value: "(3,16)" }
    - do: typeMath
      name: mivd
      value: "(-4,1)"
      expect:
          references:
              - { ref: $v.tail, value: "(-3,7)" }
              - { ref: $v.head, value: "(-7,8)" }
    - do: typeMath
      name: miv2t
      value: "(0,0)"
      expect:
          references:
              - { ref: $v.tail, value: "(0,0)" }
              - { ref: $v.head, value: "(-4,1)" }
              - { ref: $v2.tail, value: "(0,0)" }
```

```yaml case
name: vectors written from each other's parts
doenetML: |
    <graph>
      <vector name="u" head="(1,1)"/>
      <vector name="v" tail="$(u.head)" displacement="(1,3)"/>
      <vector name="w" head="$(v.head)" tail="$(u.tail)"/>
    </graph>
expect:
    renders:
        u: { tail: [0, 0], head: [1, 1] }
        v: { tail: [1, 1], head: [2, 4] }
        w: { tail: [0, 0], head: [2, 4] }
steps:
    - do: drag
      name: v
      part: tail
      to: [-3, 2]
      expect:
          renders:
              u: { tail: [0, 0], head: [-3, 2] }
              v: { tail: [-3, 2], head: [2, 4] }
              w: { tail: [0, 0], head: [2, 4] }
    - do: drag
      name: u
      part: head
      to: [7, 1]
      expect:
          renders:
              u: { tail: [0, 0], head: [7, 1] }
              v: { tail: [7, 1], head: [12, 3] }
              w: { tail: [0, 0], head: [12, 3] }
    - do: drag
      name: u
      part: tail
      to: [3, 4]
      expect:
          renders:
              u: { tail: [3, 4], head: [7, 1] }
              v: { tail: [7, 1], head: [12, 3] }
              w: { tail: [3, 4], head: [12, 3] }
    - do: drag
      name: w
      part: tail
      to: [-1, 7]
      expect:
          renders:
              u: { tail: [-1, 7], head: [7, 1] }
              w: { tail: [-1, 7], head: [12, 3] }
    - do: drag
      name: w
      part: head
      to: [-5, -4]
      expect:
          renders:
              v: { tail: [7, 1], head: [-5, -4] }
              w: { tail: [-1, 7], head: [-5, -4] }
    - do: drag
      name: v
      part: head
      to: [4, -7]
      expect:
          renders:
              u: { tail: [-1, 7], head: [7, 1] }
              v: { tail: [7, 1], head: [4, -7] }
              w: { tail: [-1, 7], head: [4, -7] }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "a drag of one end of a vector written with its tail and displacement keeps the displacement, not the other end"
        fails:
            - "after step 1 (drag): renders v: head is"
            - "after step 1 (drag): renders w: head is"
            - "after step 2 (drag): renders v: head is"
            - "after step 2 (drag): renders w: head is"
            - "after step 3 (drag): renders v: head is"
            - "after step 3 (drag): renders w: head is"
            - "after step 4 (drag): renders w: head is"
```

```yaml case
name: a vector extending another's displacement, dragged by its head, keeps its own tail and changes the displacement
doenetML: |
    <graph>
      <vector name="vt" tail="(1,2)"/>
      <vector name="vh" head="(-3,4)"/>
      <vector name="vd" displacement="(-5,-6)"/>
      <vector name="vth" tail="(7,-8)" head="(-1,-2)"/>
      <vector name="vtd" tail="(3,-4)" displacement="(5,6)"/>
      <vector name="vhd" head="(-7,8)" displacement="(9,10)"/>
    </graph>
    <graph>
      <vector extend="$vt.displacement" name="dvt"/>
      <vector extend="$vh.displacement" name="dvh"/>
      <vector extend="$vd.displacement" name="dvd"/>
      <vector extend="$vth.displacement" name="dvth"/>
      <vector extend="$vtd.displacement" name="dvtd"/>
      <vector extend="$vhd.displacement" name="dvhd"/>
    </graph>
expect:
    renders:
        dvt: { tail: [0, 0], head: [1, 0] }
        dvhd: { tail: [0, 0], head: [9, 10] }
steps:
    - do: drag
      name: dvt
      part: head
      to: [2, -3]
      expect:
          renders:
              dvt: { tail: [0, 0], head: [2, -3] }
              vt: { tail: [1, 2], head: [3, -1] }
    - do: drag
      name: dvh
      part: head
      to: [2, -3]
      expect:
          renders:
              vh: { tail: [0, 0], head: [2, -3] }
    - do: drag
      name: dvd
      part: head
      to: [2, -3]
      expect:
          renders:
              vd: { tail: [0, 0], head: [2, -3] }
    - do: drag
      name: dvth
      part: head
      to: [2, -3]
      expect:
          renders:
              vth: { tail: [7, -8], head: [9, -11] }
    - do: drag
      name: dvtd
      part: head
      to: [2, -3]
      expect:
          renders:
              vtd: { tail: [3, -4], head: [5, -7] }
    - do: drag
      name: dvhd
      part: head
      to: [2, -3]
      expect:
          renders:
              dvhd: { tail: [0, 0], head: [2, -3] }
              vhd: { tail: [-9, 11], head: [-7, 8] }
```

## Dragging

### vector.drag: a reader drags the whole vector, or its head or its tail alone

**Statement.** A vector in a graph can be dragged three ways. Dragged by its arrow, the whole
vector moves: its tail and its head move by the same amount, and its displacement stays. Dragged
by its head alone, the head moves and the tail stays where it is; by its tail alone, the tail
moves and the head stays, whatever the vector is written with. A point that extends a vector's
tail is not a drag of the tail but a change to it (vector.change): dragging that point moves a
vector written with its displacement and not its head as a whole. Where the change lands is what
every change does (INTERACTION-1.2): a tail or a head written from a point moves that point, and a
displacement written as content passes the change back to it. A whole vector moves rigidly, or
not at all (INTERACTION-1.4). A whole vector one of whose ends is constrained (written from a
point constrained to a grid, say) moves rigidly by where that end lands: both ends move by the
amount the constrained end moved, so the vector keeps its displacement. Which parts a reader may
drag: vector.drag-parts.

A vector one of whose ends is written from its own displacement (`head="$(v.displacement)"` or
`tail="$(v.displacement)"`) moves when a reader drags either end: the drag isn't refused, and the
vector changes (INTERACTION-1.5). Where its ends land is unspecified, beyond what its definition
fixes: with `head="$(v.displacement)"` the head minus the tail is the head, so the tail is always
the origin, and a drag of the tail moves the head. Neither can be moved rigidly, so what a drag of
the whole of such a vector does is unspecified.

```yaml case
name: by the arrow, by the head and by the tail
doenetML: <graph><vector name="v" tail="(1,2)" head="(3,5)"/></graph>
expect:
    renders:
        v: { tail: [1, 2], head: [3, 5] }
steps:
    - do: drag
      name: v
      part: whole
      to: [[4, 0], [6, 3]]
      expect:
          renders:
              v: { tail: [4, 0], head: [6, 3] }
    - do: drag
      name: v
      part: head
      to: [7, 7]
      expect:
          renders:
              v: { tail: [4, 0], head: [7, 7] }
    - do: drag
      name: v
      part: tail
      to: [-1, -2]
      expect:
          renders:
              v: { tail: [-1, -2], head: [7, 7] }
          references:
              - { ref: $v.displacement, value: "(8,9)" }
```

```yaml case
name: an end dragged alone keeps the other end, in a vector written with its displacement
doenetML: |
    <graph>
      <vector name="td" tail="(1,2)">(3,4)</vector>
      <vector name="hd" head="(4,6)" displacement="(3,4)"/>
      <vector name="d">(3,4)</vector>
    </graph>
expect:
    renders:
        td: { tail: [1, 2], head: [4, 6] }
        hd: { tail: [1, 2], head: [4, 6] }
        d: { tail: [0, 0], head: [3, 4] }
steps:
    - do: drag
      name: d
      part: tail
      to: [1, 1]
      expect:
          renders:
              d: { tail: [1, 1], head: [3, 4] }
          references:
              - { ref: $d.displacement, value: "(2,3)" }
    - do: drag
      name: td
      part: tail
      to: [0, 0]
      expect:
          renders:
              td: { tail: [0, 0], head: [4, 6] }
          references:
              - { ref: $td.displacement, value: "(4,6)" }
    - do: drag
      name: hd
      part: head
      to: [5, 5]
      expect:
          renders:
              hd: { tail: [1, 2], head: [5, 5] }
          references:
              - { ref: $hd.displacement, value: "(4,3)" }
    - do: drag
      name: td
      part: whole
      to: [[1, 1], [5, 7]]
      expect:
          renders:
              td: { tail: [1, 1], head: [5, 7] }
          references:
              - { ref: $td.displacement, value: "(4,6)" }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "a drag of one end of a vector written with its displacement keeps the displacement, not the other end"
        fails:
            - "after step 1 (drag): renders d: head is"
            - "after step 1 (drag): $d.displacement is"
            - "after step 2 (drag): renders td: head is"
            - "after step 2 (drag): $td.displacement is"
            - "after step 3 (drag): renders hd: tail is"
            - "after step 3 (drag): $hd.displacement is"
```

```yaml case
name: a tail dragged alone keeps the head, but a point that extends the tail of a vector written with its displacement moves it whole
doenetML: |
    <graph>
      <vector name="vd" displacement="(1,2)"/>
      <vector name="vh" head="(1,2)"/>
      <point name="Pd" extend="$vd.tail"/>
      <point name="Ph" extend="$vh.tail"/>
    </graph>
expect:
    renders:
        vd: { tail: [0, 0], head: [1, 2] }
        vh: { tail: [0, 0], head: [1, 2] }
steps:
    - do: drag
      name: vd
      part: tail
      to: [3, 4]
      expect:
          renders:
              vd: { tail: [3, 4], head: [1, 2] }
              Pd: { coords: [3, 4] }
    - do: drag
      name: vh
      part: tail
      to: [3, 4]
      expect:
          renders:
              vh: { tail: [3, 4], head: [1, 2] }
              Ph: { coords: [3, 4] }
    - do: load
      expect:
          renders:
              vd: { tail: [0, 0], head: [1, 2] }
              vh: { tail: [0, 0], head: [1, 2] }
    - do: drag
      name: Ph
      to: [-2, 5]
      expect:
          renders:
              vh: { tail: [-2, 5], head: [1, 2] }
    - do: drag
      name: Pd
      to: [-2, 5]
      expect:
          renders:
              vd: { tail: [-2, 5], head: [-1, 7] }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "a drag of the tail of a vector written with its displacement keeps the displacement, not the head"
        fails:
            - "after step 1 (drag): renders vd: head is"
```

```yaml case
name: a vector from points moves them
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(3,5)</point>
      <vector name="v" tail="$A" head="$B"/>
    </graph>
expect:
    renders:
        v: { tail: [1, 2], head: [3, 5] }
steps:
    - do: drag
      name: v
      part: whole
      to: [[2, 2], [4, 5]]
      expect:
          renders:
              A: { coords: [2, 2] }
              B: { coords: [4, 5] }
    - do: drag
      name: v
      part: head
      to: [0, 0]
      expect:
          renders:
              A: { coords: [2, 2] }
              B: { coords: [0, 0] }
    - do: drag
      name: v
      part: tail
      to: [-1, 3]
      expect:
          renders:
              A: { coords: [-1, 3] }
              B: { coords: [0, 0] }
```

```yaml case
name: a whole vector with a constrained end moves by where that end lands
doenetML: |
    <graph>
      <point name="P">(4,1)<constrainToGrid dx="5" dy="3"/></point>
      <point name="Q">(-4,2)</point>
      <vector name="v" tail="$P" head="$Q"/>
      <point name="R">(-4,2)<constrainToGrid dx="5" dy="3"/></point>
      <point name="S">(4,1)</point>
      <vector name="w" tail="$S" head="$R"/>
    </graph>
expect:
    renders:
        v: { tail: [5, 0], head: [-4, 2] }
        w: { tail: [4, 1], head: [-5, 3] }
steps:
    - do: drag
      name: v
      part: whole
      to: [[8, 2], [-1, 4]]
      expect:
          renders:
              v: { tail: [10, 3], head: [1, 5] }
    - do: drag
      name: w
      part: whole
      to: [[7, 3], [-2, 5]]
      expect:
          renders:
              w: { tail: [9, 4], head: [0, 6] }
    - do: drag
      name: v
      part: head
      to: [-5, 7]
      expect:
          renders:
              v: { tail: [10, 3], head: [-5, 7] }
    - do: drag
      name: v
      part: tail
      to: [-3, -9]
      expect:
          renders:
              v: { tail: [-5, -9], head: [-5, 7] }
```

```yaml case
name: an end of a vector written from its own displacement moves when dragged
principle: INTERACTION-1.5
doenetML: |
    <graph>
      <vector name="h" head="$(h.displacement)" displacement="(3,4)"/>
      <vector name="t" tail="$(t.displacement)" displacement="(3,4)"/>
    </graph>
    <p><boolean name="hAsWritten">$(h.head) = (3,4)</boolean> <boolean name="tAsWritten">$(t.tail) = (3,4)</boolean></p>
expect:
    renders:
        h: { tail: [0, 0], head: [3, 4] }
        t: { tail: [3, 4], head: [6, 8] }
    references:
        - { ref: $hAsWritten, value: true }
        - { ref: $tAsWritten, value: true }
steps:
    - do: drag
      name: h
      part: tail
      to: [1, 1]
      expect:
          renders:
              h: { tail: [0, 0] }
          references:
              - { ref: $hAsWritten, value: false }
    - do: drag
      name: t
      part: tail
      to: [1, 1]
      expect:
          references:
              - { ref: $tAsWritten, value: false }
    - do: load
      expect:
          references:
              - { ref: $hAsWritten, value: true }
              - { ref: $tAsWritten, value: true }
    - do: drag
      name: h
      part: head
      to: [1, 2]
      expect:
          renders:
              h: { tail: [0, 0] }
          references:
              - { ref: $hAsWritten, value: false }
    - do: drag
      name: t
      part: head
      to: [1, 2]
      expect:
          references:
              - { ref: $tAsWritten, value: false }
```

```yaml case
name: a z written on a vector of a point in the plane stays its own when dragged, and a vector of one dimension drags along its axis
doenetML: |
    <graph>
      <point name="Q">(1,2)</point>
      <vector name="v" z="7">$Q</vector>
      <vector name="w">(7)</vector>
    </graph>
expect:
    references:
        - { ref: $v.displacement, value: "(1,2,7)" }
        - { ref: $w.x, value: 7 }
steps:
    - do: drag
      name: v
      to: [4, 5]
      expect:
          renders:
              Q: { coords: [4, 5] }
          references:
              - { ref: $v.displacement, value: "(4,5,7)" }
    - do: drag
      name: w
      to: [3, 6]
      expect:
          references:
              - { ref: $w.x, value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a vector has two coordinates: z is refused, and one coordinate is an error, cells-bad-math"
        fails:
            - '$v.displacement is'
            - 'unexpected error cells-unsupported-attribute at'
            - 'unexpected error cells-bad-math at'
            - '$w.x is'
            - 'after step 2 (drag): Error: no drag for a <_error>'
```


### vector.drag-parts: `draggable` holds the whole vector; `headDraggable` and `tailDraggable` hold an end

**Statement.** `draggable="false"` refuses the reader's drag of the whole vector, and
`headDraggable="false"` and `tailDraggable="false"` the drag of its head or its tail alone, each
drawn as a part the reader can't drag. An end's own attribute is the vector's `draggable` unless
written (INHERITANCE-1.3), so `draggable="false"` holds the ends too, and
`draggable="false" headDraggable` lets the reader drag the head alone and not the whole vector.
Each is a property of the vector too (PROPERTIES-2.1). An end that is constrained, not held, still
lets the whole vector be dragged: both ends move rigidly by where the constrained end lands
(vector.drag).

```yaml case
name: each part's drag, as each attribute allows it
principle: INHERITANCE-1.3
doenetML: |
    <graph>
      <vector name="a" head="(1,1)"/>
      <vector name="b" head="(1,2)" headDraggable="false"/>
      <vector name="c" head="(1,3)" tailDraggable="false"/>
      <vector name="d" head="(1,5)" draggable="false"/>
      <vector name="e" head="(1,6)" draggable="false" headDraggable/>
      <vector name="f" head="(1,7)" draggable="false" tailDraggable/>
    </graph>
expect:
    renders:
        a: { movable: true, headMovable: true, tailMovable: true }
        b: { movable: true, headMovable: false, tailMovable: true }
        c: { movable: true, headMovable: true, tailMovable: false }
        d: { movable: false, headMovable: false, tailMovable: false }
        e: { movable: false, headMovable: true, tailMovable: false }
        f: { movable: false, headMovable: false, tailMovable: true }
    references:
        - { ref: $d.draggable, value: false }
        - { ref: $d.headDraggable, value: false }
        - { ref: $e.headDraggable, value: true }
        - { ref: $f.tailDraggable, value: true }
steps:
    - do: drag
      name: a
      part: head
      to: [2, 1]
      expect:
          renders:
              a: { tail: [0, 0], head: [2, 1] }
    - do: drag
      name: b
      part: head
      to: [2, 2]
      expect:
          renders:
              b: { tail: [0, 0], head: [1, 2] }
    - do: drag
      name: b
      part: tail
      to: [-1, -2]
      expect:
          renders:
              b: { tail: [-1, -2], head: [1, 2] }
    - do: drag
      name: c
      part: tail
      to: [-1, -3]
      expect:
          renders:
              c: { tail: [0, 0], head: [1, 3] }
    - do: drag
      name: c
      part: whole
      to: [[1, 1], [2, 4]]
      expect:
          renders:
              c: { tail: [1, 1], head: [2, 4] }
    - do: drag
      name: d
      part: whole
      to: [[1, 1], [2, 6]]
      expect:
          renders:
              d: { tail: [0, 0], head: [1, 5] }
    - do: drag
      name: d
      part: head
      to: [2, 5]
      expect:
          renders:
              d: { tail: [0, 0], head: [1, 5] }
    - do: drag
      name: e
      part: head
      to: [2, 6]
      expect:
          renders:
              e: { tail: [0, 0], head: [2, 6] }
    - do: drag
      name: e
      part: tail
      to: [-1, -6]
      expect:
          renders:
              e: { tail: [0, 0], head: [2, 6] }
    - do: drag
      name: f
      part: tail
      to: [-1, -7]
      expect:
          renders:
              f: { tail: [-1, -7], head: [1, 7] }
    - do: drag
      name: f
      part: whole
      to: [[0, 0], [2, 14]]
      expect:
          renders:
              f: { tail: [-1, -7], head: [1, 7] }
expectedFailures:
    cells:
        ref: "#3320"
        reason: "draggable, headDraggable and tailDraggable read as a number, 1 or 0"
        fails:
            - 'after the load: $d.draggable is'
            - 'after the load: $d.headDraggable is'
            - 'after the load: $e.headDraggable is'
            - 'after the load: $f.tailDraggable is'
```

### vector.fixed: `fixed` and `fixLocation` hold a vector as they hold every graphical object

**Statement.** `fixLocation` refuses any change of where a vector is (INHERITANCE-1.2), `fixed`
any change at all (INHERITANCE-1.1), and a vector either holds is drawn with no part the reader
can drag, whatever its `draggable`, `headDraggable` and `tailDraggable`. The cases, on vectors,
are under those principles.

### vector.constraint-target: a point constrained to a vector is held on it from its tail to its head

**Statement.** A vector is an object a point may be constrained to or attracted to
(`<constrainTo>$v</constrainTo>`, `<attractTo>`, point.constraints): the point is held on the
segment from the vector's tail to its head, at the nearest point of it, and follows the vector as
it moves. With `relativeToGraphScales`, nearest is measured in the graph's scales.

```yaml case
name: a point constrained to a vector, as the vector moves
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
      <vector name="v" tail="$A" head="$B"/>
      <point name="P" x="-5" y="2"><constrainTo>$v</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [1, 2] }
steps:
    - do: drag
      name: v
      part: tail
      to: [-4, 4]
      expect:
          renders:
              v: { tail: [-4, 4], head: [3, 4] }
              P: { coords: [-4, 4] }
    - do: drag
      name: v
      part: head
      to: [4, -4]
      expect:
          renders:
              P: { coords: [-3.5, 3.5] }
    - do: drag
      name: P
      to: [10, 1]
      expect:
          renders:
              P: { coords: [4, -4] }
    - do: drag
      name: P
      to: [9, 7]
      expect:
          renders:
              P: { coords: [1, -1] }
```

```yaml case
name: a point attracted to a vector moves onto it only when near
doenetML: |
    <graph>
      <vector name="v" tail="(-4,4)" head="(4,-4)"/>
      <point name="P" x="-5" y="2"><attractTo>$v</attractTo></point>
    </graph>
expect:
    renders:
        P: { coords: [-5, 2] }
steps:
    - do: drag
      name: P
      to: [1.2, -1]
      expect:
          renders:
              P: { coords: [1.1, -1.1] }
    - do: drag
      name: P
      to: [9, 7]
      expect:
          renders:
              P: { coords: [9, 7] }
```

```yaml case
name: nearest in the graph's scales
doenetML: |
    <graph xMin="-110" xMax="110" yMin="-0.11" yMax="0.11">
      <vector name="l" head="(-1,-0.05)" tail="(1,0.05)"/>
      <point name="P" x="-100" y="0.1"><constrainTo relativeToGraphScales>$l</constrainTo></point>
    </graph>
expect:
    references:
        - { ref: $P.x, value: 1 }
        - { ref: $P.y, value: 0.05 }
```

## Properties

### vector.properties: its tail, head and displacement are its properties, and an index selects a component

**Statement.** `$v.tail`, `$v.head` and `$v.displacement` are its tail, its head and its
displacement. `$v.x`, `$v.y` and `$v.z` are its displacement's components, `$v.xs` the list of
them (a change to it changes the displacement), and an index selects one: `$v[2]` and
`$v.xs[2]` are its second. `$v.numDimensions` is how many it has. `$v.magnitude` is its length; a
change to it scales the vector from its tail, keeping its direction, and a negative one is
refused.

The names `$v.x1`, `$v.x2`, `$v.x3` are not part of this statement: they are entry names,
deprecated in favor of the index form, as PROPERTIES-1.5 states.

```yaml case
name: the parts and components as properties
doenetML: |
    <vector name="u" tail="(1,5)" head="(7,3)"/>
    <vector name="v" tail="(9,1,-3)" head="(-3,10,8)"/>
expect:
    references:
        - { ref: $u.tail, value: "(1,5)" }
        - { ref: $u.head, value: "(7,3)" }
        - { ref: $u.displacement, value: "(6,-2)" }
        - { ref: $u.x, value: 6 }
        - { ref: $u.y, value: -2 }
        - { ref: "$u[2]", value: -2 }
        - { ref: $u.numDimensions, value: 2 }
        - { ref: $v.x, value: -12 }
        - { ref: $v.y, value: 9 }
        - { ref: $v.z, value: 11 }
        - { ref: $v.numDimensions, value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a vector has two coordinates and no numDimensions property: three are an error, cells-bad-math"
        fails:
            - 'after the load: $u.numDimensions is'
            - 'after the load: $v.x is'
            - 'after the load: $v.y is'
            - 'after the load: $v.z is'
            - 'after the load: $v.numDimensions is'
            - 'after the load: unexpected error cells-bad-math at'
```

```yaml case
name: xs is the displacement's components, not the head's
doenetML: <vector name="v" head="(5,7)" tail="(1,2)"/>
expect:
    references:
        - { ref: "$v.xs[1]", value: 4 }
        - { ref: "$v.xs[2]", value: 5 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a vector has no xs property"
        fails:
            - 'after the load: $v.xs[1] is'
            - 'after the load: $v.xs[2] is'
```

```yaml case
name: xs gives a function the components, and a change to an item of xs changes the displacement
doenetML: |
    <function name="f" variables="x y">x+y</function>
    <graph><vector name="v" xs="3 4" tail="(1,1)"/></graph>
    <p name="p"><m>$$f($v.xs)</m> <m>$$f($v.x, $v.y)</m></p>
    <updateValue name="u" target="$v.xs[1]" newValue="5"/>
expect:
    shows: "[graph: vector] 7 7"
    renders:
        v: { tail: [1, 1], head: [4, 5] }
steps:
    - do: click
      name: u
      expect:
          renders:
              v: { tail: [1, 1], head: [6, 5] }
          references:
              - { ref: $v.displacement, value: "(5,4)" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a vector has no xs property: an error box, and the updateValue changes nothing"
        fails:
            - 'after the load: shows'
            - 'cells-unknown-prop at'
            - 'after step 1 (click): renders v: head is'
            - 'after step 1 (click): $v.displacement is'
            - 'after step 1 (click): unexpected warning doenet-w0223 at'
```

```yaml case
name: the magnitude, and a change to it scales the vector from its tail
doenetML: |
    <graph>
      <vector name="v" head="(5,4)" tail="(-2,1)"/>
      <point name="A" extend="$v.tail"/>
      <point name="B" extend="$v.head"/>
    </graph>
    <mathInput name="mi" bindValueTo="$v.magnitude"/>
expect:
    references:
        - { ref: $v.magnitude, value: 7.615773105863909 }
steps:
    - do: drag
      name: A
      to: [1, 1]
      expect:
          references:
              - { ref: $v.magnitude, value: 5 }
    - do: typeMath
      name: mi
      value: "10"
      expect:
          renders:
              v: { tail: [1, 1], head: [9, 7] }
          references:
              - { ref: $v.magnitude, value: 10 }
    - do: typeMath
      name: mi
      value: "-3"
      expect:
          renders:
              v: { tail: [1, 1], head: [9, 7] }
          references:
              - { ref: $v.magnitude, value: 10 }
    - do: drag
      name: B
      to: [-9, 5]
      expect:
          references:
              - { ref: $v.magnitude, value: 10.770329614269007 }
expectedFailures:
    cells:
        ref: "#3427"
        reason: "a negative magnitude reverses the vector"
        fails:
            - 'after step 3 (typeMath): renders v: head is'
            - 'after step 3 (typeMath): $v.magnitude is'
```

```yaml case
name: its components follow what its tail and head are written from
doenetML: |
    <vector name="v" tail="(3,$b)" head="($a,4)"/>
    <mathInput name="a" prefill="1"/>
    <mathInput name="b" prefill="2"/>
expect:
    references:
        - { ref: $v.x, value: -2 }
        - { ref: $v.y, value: 2 }
steps:
    - do: typeMath
      name: a
      value: "7"
      expect:
          references:
              - { ref: $v.x, value: 4 }
              - { ref: $v.y, value: 2 }
    - do: typeMath
      name: b
      value: "-1"
      expect:
          references:
              - { ref: $v.x, value: 4 }
              - { ref: $v.y, value: 5 }
```

## Its value

### vector.value: a vector's value is its displacement, shown as a tuple

**Statement.** A vector's value is its displacement: `$v` where a math is read, in a `<math>` or
in arithmetic, is its displacement, and follows it as the vector changes. Outside a graph a
vector shows its displacement, as a math shows a tuple, with its display settings
(INHERITANCE-1.8), and with `avoidScientificNotation` its components in full; with `displayWithAngleBrackets`, in angle brackets, `⟨1, 2⟩`. An extend of
the vector or of its displacement shows the same way, unless it writes
`displayWithAngleBrackets` itself (REFERENCES-1.5). Vectors add, subtract and scale as math.

```yaml case
name: a math written from a vector follows its displacement
doenetML: |
    <math name="m">$v</math>
    <graph><vector name="v" tail="(1,2)" head="(3,5)"/></graph>
expect:
    references:
        - { ref: $m, value: "(2,3)" }
steps:
    - do: drag
      name: v
      part: head
      to: [9, 7]
      expect:
          references:
              - { ref: $m, value: "(8,5)" }
    - do: drag
      name: v
      part: tail
      to: [-2, 6]
      expect:
          references:
              - { ref: $m, value: "(11,1)" }
```

```yaml case
name: vector arithmetic
doenetML: |
    <vector name="a">(1,2)</vector>
    <vector name="b">(3,4)</vector>
    <p name="sum"><math simplify>$a + $b</math></p>
    <p name="diff"><math simplify>$a - $b</math></p>
    <p name="scaled"><math simplify>c $a</math></p>
expect:
    showsOf:
        - { name: sum, shows: "(4,6)" }
        - { name: diff, shows: "(-2,-2)" }
        - { name: scaled, shows: "(c,2c)" }
```

```yaml case
name: with displayWithAngleBrackets, in angle brackets, and so its extends
doenetML: |
    <booleanInput name="bi"/>
    <p name="p1"><vector name="v1">(1,2)</vector></p>
    <p name="p2"><vector name="v2" displayWithAngleBrackets>(1,2)</vector></p>
    <p name="p3"><vector name="v3" displayWithAngleBrackets="$bi">(1,2)</vector></p>
    <p name="p1a"><vector name="v1a" extend="$v1" displayWithAngleBrackets/></p>
    <p name="p2a"><vector name="v2a" extend="$v2" displayWithAngleBrackets="false"/></p>
    <p name="p2d"><vector name="v2d" extend="$v2.displacement"/></p>
    <p name="p3d"><vector name="v3d" extend="$v3.displacement"/></p>
expect:
    showsOf:
        - { name: p1, shows: "(1,2)" }
        - { name: p2, shows: '\langle 1,2 \rangle' }
        - { name: p3, shows: "(1,2)" }
        - { name: p1a, shows: '\langle 1,2 \rangle' }
        - { name: p2a, shows: "(1,2)" }
        - { name: p2d, shows: '\langle 1,2 \rangle' }
        - { name: p3d, shows: "(1,2)" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          showsOf:
              - { name: p3, shows: '\langle 1,2 \rangle' }
              - { name: p3d, shows: '\langle 1,2 \rangle' }
expectedFailures:
    cells:
        ref: "#3428"
        reason: "displayWithAngleBrackets is refused, so the vector shows in parentheses"
        fails:
            - 'p2 shows'
            - 'p3 shows'
            - 'p1a shows'
            - 'p2a shows'
            - 'p2d shows'
            - 'p3d shows'
            - 'unexpected error cells-unsupported-attribute at'
```

```yaml case
name: avoidScientificNotation shows a component in full
doenetML: |
    <vector name="v1" displacement="(0.000000000007,2000000000000000000000)"/>
    <vector name="v2" displacement="(0.000000000007,2000000000000000000000)" avoidScientificNotation/>
expect:
    shows: "(7 10^{-12},2 10^{21}) (0.000000000007,2000000000000000000000)"
expectedFailures:
    cells:
        ref: "#3435"
        reason: "a vector shows its displacement in scientific notation, whatever avoidScientificNotation says"
        fails:
            - 'after the load: shows'
```

## Label

### vector.label: a vector's label

**Statement.** A `<label>` child labels the vector, and `labelIsName` labels it with its name.
`$v.label` is the label's text. In a graph, the label is drawn along the arrow, with any math in it
typeset; the color it is drawn in is its style's (INHERITANCE-1.11).

```yaml case
name: a label child, drawn along the arrow
doenetML: <graph><vector name="v">(1,2)<label>here</label></vector></graph>
expect:
    renders:
        v: { label: here, labelHasLatex: false }
    references:
        - { ref: $v.label, value: here }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a vector's label isn't sent to the renderer"
        fails:
            - 'after the load: renders v: label is'
```

```yaml case
name: a label with math is typeset
doenetML: <graph><vector name="v"><label><m>\vec{v}</m></label>(-4,2)</vector></graph>
expect:
    renders:
        v: { label: '\(\vec{v}\)', labelHasLatex: true, head: [-4, 2] }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a vector's label isn't sent to the renderer"
        fails:
            - 'after the load: renders v: label is'
            - 'after the load: renders v: labelHasLatex is'
```

```yaml case
name: labelIsName
doenetML: <graph><vector name="u" labelIsName>(1,2)</vector></graph>
expect:
    renders:
        u: { label: u }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a vector's label isn't sent to the renderer"
        fails:
            - 'after the load: renders u: label is'
```

### vector.label-position: `labelPosition` places the label along the arrow

**Statement.** `labelPosition` says where a vector's label is drawn: `center` (the default),
`upperRight`, `upperLeft`, `lowerRight`, `lowerLeft`, `top`, `bottom`, `left` or `right`, in any
case.

```yaml case
name: the default and the positions written
doenetML: |
    <graph>
      <vector name="a" head="(1,1)"><label>a</label></vector>
      <vector name="b" head="(1,2)" labelPosition="upperLeft"><label>b</label></vector>
      <vector name="c" head="(1,3)" labelPosition="LOWERRIGHT"><label>c</label></vector>
      <vector name="d" head="(1,4)" labelPosition="upperRight"><label>d</label></vector>
      <vector name="e" head="(1,5)" labelPosition="lowerLeft"><label>e</label></vector>
      <vector name="f" head="(1,6)" labelPosition="top"><label>f</label></vector>
      <vector name="g" head="(1,7)" labelPosition="Bottom"><label>g</label></vector>
      <vector name="h" head="(1,8)" labelPosition="left"><label>h</label></vector>
      <vector name="i" head="(1,9)" labelPosition="right"><label>i</label></vector>
    </graph>
expect:
    renders:
        a: { labelPosition: center }
        b: { labelPosition: upperleft }
        c: { labelPosition: lowerright }
        d: { labelPosition: upperright }
        e: { labelPosition: lowerleft }
        f: { labelPosition: top }
        g: { labelPosition: bottom }
        h: { labelPosition: left }
        i: { labelPosition: right }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a vector's labelPosition isn't sent to the renderer"
        fails:
            - 'after the load: renders b: labelPosition is'
            - 'after the load: renders c: labelPosition is'
            - 'after the load: renders d: labelPosition is'
            - 'after the load: renders e: labelPosition is'
            - 'after the load: renders f: labelPosition is'
            - 'after the load: renders g: labelPosition is'
            - 'after the load: renders h: labelPosition is'
            - 'after the load: renders i: labelPosition is'
```

## Drawing

### vector.drawn: in a graph, a vector is drawn as an arrow from its tail to its head

**Statement.** A vector in a graph is drawn as an arrow from its tail to its head, with its label,
if it has one, beside it, and a handle at its head and at its tail. With nothing written but its
parts, it has no label and a reader can drag it whole and by each end. A hidden vector isn't drawn.

```yaml case
name: a plain vector
doenetML: <graph><vector name="v" tail="(1,2)" head="(3,4)"/></graph>
expect:
    shows: "[graph: vector]"
    renders:
        v:
            kind: vector
            tail: [1, 2]
            head: [3, 4]
            label: ""
            labelHasLatex: false
            labelPosition: center
            movable: true
            headMovable: true
            tailMovable: true
```

```yaml case
name: vectors in a graph, in the order written, a hidden one left out
doenetML: |
    <graph>
      <vector name="u">(1,2)</vector>
      <point name="P">(1,1)</point>
      <vector name="w" hide>(3,4)</vector>
      <vector name="v">(5,6)</vector>
    </graph>
expect:
    shows: "[graph: vector, point, vector]"
expectedFailures:
    cells:
        ref: "#2982"
        reason: "hide on a vector is unsupported, so the vector is drawn"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-unsupported-attribute at'
```

### vector.not-numbers: a vector whose parts aren't numbers shows its math and isn't drawn

**Statement.** A vector's tail, head or displacement may be math that isn't numbers (`head="A"`,
`head="(a,2)"`). Such a vector is still a vector: it shows its value, its displacement, as math
(`A - B`, `(a - 1, -b + 2)`), and its parts are properties as for any vector. In a graph it isn't
drawn: an end with a coordinate that isn't a number has no place to be drawn.

```yaml case
name: a vector with parts that aren't numbers shows its math and isn't drawn
doenetML: |
    <graph>
      <vector name="v" tail="B" head="A"/>
      <vector name="w" tail="(1,b)" head="(a,2)"/>
    </graph>
    <p name="p">$v, $w, $w.head</p>
expect:
    showsOf:
        - { name: p, shows: "A-B, (a-1,-b+2), (a,2)" }
    renders:
        v: { tail: [null], head: [null] }
        w: { tail: [1, null], head: [null, 2] }
expectedFailures:
    cells:
        ref: "#3441, #2989"
        reason: "a coordinate that isn't a number is NaN, and a tail or head of one coordinate is an error, cells-bad-math"
        fails:
            - "after the load: p shows"
            - "after the load: renders v: it is not drawn"
            - 'after the load: unexpected error cells-bad-math at "<vector name=\"v\" tail=\"B\" head=\"A\"/>"'
```

### vector.style: a vector is drawn as a line in its style

**Statement.** A vector is drawn in its style, as every graphical object is (INHERITANCE-1.11);
what is a vector's own is its line. Its style gives the line's color (`lineColor`, and
`lineColorDarkMode` in the dark theme), its width (`lineWidth`), how it is drawn (`lineStyle`:
`solid`, `dashed` or `dotted`) and its opacity (`lineOpacity`), and `lineWidth` and `lineStyle`
may be written on the vector.

```yaml case
name: the line's width and how it is drawn, written on the vector
doenetML: |
    <graph>
      <vector name="a">(1,2)</vector>
      <vector name="b" lineWidth="1" lineStyle="dashed">(3,4)</vector>
      <vector name="c" lineStyle="dotted">(5,6)</vector>
    </graph>
expect:
    renders:
        a: { style: { lineWidth: 4, lineStyle: solid } }
        b: { style: { lineWidth: 1, lineStyle: dashed } }
        c: { style: { lineStyle: dotted } }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a vector's style isn't sent to the renderer"
        fails:
            - 'after the load: renders a: style.lineWidth'
            - 'after the load: renders a: style.lineStyle'
            - 'after the load: renders b: style.lineWidth'
            - 'after the load: renders b: style.lineStyle'
            - 'after the load: renders c: style.lineStyle'
```

```yaml case
name: the line in its style's colors and opacity, the label in the style's text color or, with applyStyleToLabel, the line's
doenetML: |
    <graph>
      <vector name="a">(1,2)</vector>
      <vector name="b" styleNumber="2">(3,4)<label>b</label></vector>
      <vector name="c" styleNumber="2" applyStyleToLabel>(5,6)<label>c</label></vector>
    </graph>
expect:
    renders:
        a: { style: { lineColor: "#1f5dff", lineColorDarkMode: "#648FFF", lineOpacity: 0.7 } }
        b:
            style:
                lineColor: "#D4042D"
                lineColorDarkMode: "#F1466A"
                lineOpacity: 0.7
                labelColor: "#D4042D"
                labelColorDarkMode: "#FF7A7A"
        c: { style: { lineColor: "#D4042D", labelColor: "#D4042D", labelColorDarkMode: "#F1466A" } }
expectedFailures:
    cells:
        ref: "#3292, #2985"
        reason: "a vector's style isn't sent to the renderer, and applyStyleToLabel is refused"
        fails:
            - 'after the load: renders a: style.lineColor is not sent'
            - 'after the load: renders a: style.lineColorDarkMode is not sent'
            - 'after the load: renders a: style.lineOpacity is not sent'
            - 'after the load: renders b: style.lineColor is not sent'
            - 'after the load: renders b: style.lineColorDarkMode is not sent'
            - 'after the load: renders b: style.lineOpacity is not sent'
            - 'after the load: renders b: style.labelColor is not sent'
            - 'after the load: renders b: style.labelColorDarkMode is not sent'
            - 'after the load: renders c: style.lineColor is not sent'
            - 'after the load: renders c: style.labelColor is not sent'
            - 'after the load: renders c: style.labelColorDarkMode is not sent'
            - 'after the load: unexpected error cells-unsupported-attribute at'
```
