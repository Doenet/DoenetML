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
displacement (its displacement written as its content or in `displacement`, `xs`, `x`, `y` or `z`,
vector.displacement). What isn't written is taken from what is: the tail is the origin when neither
it nor the head and the displacement together give it, and the displacement is (1, 0) when neither
it nor the tail and the head together give it. So `<vector/>` goes from (0, 0) to (1, 0),
`<vector head="(2,3)"/>` from the origin, and `<vector tail="(3,4)"/>` to (4, 4). Given all three,
the head is ignored, with a warning at `head` (DIAGNOSTICS-2.2). When what is written gives
different numbers of coordinates (`tail="(3,4,5)"` with `head="(1,2)"`), the vector has no value,
with an error at the vector that names both, as attributes that contradict each other can't be used
(DIAGNOSTICS-2.8), or a warning there where one of the two is its content. A part read from what a
reader enters has an info at its attribute, at load (DIAGNOSTICS-2.9). One part may be written from
another of the vector's own (`head="$(v.tail)"`): it is that part, and follows it.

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
```

```yaml case
name: pieces with different numbers of coordinates give no value, with an error at the vector
doenetML: |
    <vector name="a" head="(1,2)" tail="(3,4,5)"/>
    <vector name="b" head="(1,2)" displacement="(3,4,5)"/>
    <vector name="c" tail="(1,2)" displacement="(3,4,5)"/>
expect:
    shows: "＿ ⟦⟧ ＿ ⟦⟧ ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: '<vector name="a" head="(1,2)" tail="(3,4,5)"/>' }
        - { level: error, marks: '<vector name="b" head="(1,2)" displacement="(3,4,5)"/>' }
        - { level: error, marks: '<vector name="c" tail="(1,2)" displacement="(3,4,5)"/>' }
expectedFailures:
    js:
        ref: "#5234, #3426"
        reason: "a warning at the vector, which shows the displacement written"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<vector name=\"a\" head=\"(1,2)\" tail=\"(3,4,5)\"/>"'
            - 'after the load: no error at "<vector name=\"b\" head=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
            - 'after the load: no error at "<vector name=\"c\" tail=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"a\" head=\"(1,2)\" tail=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"b\" head=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"c\" tail=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
    cells:
        ref: "#5234"
        reason: "a warning at the vector, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<vector name=\"a\" head=\"(1,2)\" tail=\"(3,4,5)\"/>"'
            - 'after the load: no error at "<vector name=\"b\" head=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
            - 'after the load: no error at "<vector name=\"c\" tail=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"a\" head=\"(1,2)\" tail=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"b\" head=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"c\" tail=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
```

```yaml case
name: an x giving two components and a head with three give no value, and a tail that isn't coordinates gives only its own error
doenetML: |
    <vector name="a" x="3" head="(5,6,7)"/>
    <vector name="b" x="3" tail="[1,2]"/>
expect:
    shows: "＿ ⟦⟧ ( 3, 0 ) ⟦⟧"
    diagnostics:
        - { level: error, marks: '<vector name="a" x="3" head="(5,6,7)"/>' }
        - { level: error, marks: 'tail="[1,2]"' }
expectedFailures:
    js:
        ref: "#5234, #3426"
        reason: "a warning at the vector, which shows the displacement written"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<vector name=\"a\" x=\"3\" head=\"(5,6,7)\"/>"'
            - 'after the load: no error at "tail=\"[1,2]\""'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"a\" x=\"3\" head=\"(5,6,7)\"/>"'
            - 'after the load: unexpected warning doenet-i0053 at "tail=\"[1,2]\""'
    cells:
        ref: "#5234"
        reason: "a warning at the vector, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<vector name=\"a\" x=\"3\" head=\"(5,6,7)\"/>"'
            - 'after the load: no error at "tail=\"[1,2]\""'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"a\" x=\"3\" head=\"(5,6,7)\"/>"'
            - 'after the load: unexpected warning doenet-i0053 at "tail=\"[1,2]\""'
```

```yaml case
name: an extend or a copy writing a tail of another dimension has no value, with a warning; from an input, an info
doenetML: |
    <vector name="w">(1,2)</vector>|<vector name="e" extend="$w" tail="(1,2,3)"/>|<vector name="c" copy="$w" tail="(1,2,3)"/>|<mathInput name="mi">(1,2,3)</mathInput>|<vector name="f" extend="$w" tail="$mi"/>
expect:
    shows: "(1, 2) | ＿ | ＿ | [(1,2,3)] | ＿"
    diagnostics:
        - level: warning
          marks: <vector name="e" extend="$w" tail="(1,2,3)"/>
          quotes: ["`tail`"]
          code: doenet-w0008
        - level: warning
          marks: <vector name="c" copy="$w" tail="(1,2,3)"/>
          quotes: ["`tail`"]
          code: doenet-w0008
        - level: info
          marks: <vector name="f" extend="$w" tail="$mi"/>
          quotes: ["`tail`"]
          code: doenet-w0008
expectedFailures:
    js:
        ref: "#3426"
        reason: "the vector shows its displacement, though the warning says it has no value"
        fails:
            - "after the load: shows"
```

```yaml case
name: an x, or an x and a y, beside a head or a tail of one coordinate give no value, with an error at the vector
doenetML: |
    <vector name="a" x="3" head="5"/>|<vector name="b" x="3" y="4" tail="5"/>
expect:
    shows: "＿⟦⟧ | ＿⟦⟧"
    diagnostics:
        - { level: error, marks: '<vector name="a" x="3" head="5"/>' }
        - { level: error, marks: '<vector name="b" x="3" y="4" tail="5"/>' }
expectedFailures:
    js:
        ref: "#5234, #3426"
        reason: "a warning at the vector, which shows the displacement written"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<vector name=\"a\" x=\"3\" head=\"5\"/>"'
            - 'after the load: no error at "<vector name=\"b\" x=\"3\" y=\"4\" tail=\"5\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"a\" x=\"3\" head=\"5\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"b\" x=\"3\" y=\"4\" tail=\"5\"/>"'
    cells:
        ref: "#5234"
        reason: "a warning at the vector, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<vector name=\"a\" x=\"3\" head=\"5\"/>"'
            - 'after the load: no error at "<vector name=\"b\" x=\"3\" y=\"4\" tail=\"5\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"a\" x=\"3\" head=\"5\"/>"'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"b\" x=\"3\" y=\"4\" tail=\"5\"/>"'
```

```yaml case
name: one cause, one diagnostic, at the vector that writes the pieces, not at a copy or an extend
principle: DIAGNOSTICS-2.4
doenetML: |
    <graph>
      <vector tail="[1,2]" head="(3,4)"/>
      <vector head="(3,4)">[1,2]</vector>
      <vector name="v2" tail="(1,2,3)" head="(3,4)"/>
      <vector copy="$v2"/>
      <vector name="w">(1,1)</vector>
      <vector copy="$w" tail="(1,2,3)"/>
      <vector extend="$v2"/>
    </graph>
expect:
    diagnostics:
        - { level: error, marks: 'tail="[1,2]"' }
        - { level: warning, marks: '<vector head="(3,4)">[1,2]</vector>', code: doenet-i0053 }
        - { level: error, marks: '<vector name="v2" tail="(1,2,3)" head="(3,4)"/>' }
        - { level: warning, marks: '<vector copy="$w" tail="(1,2,3)"/>', code: doenet-w0008 }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the vector, with no error box"
        fails:
            - 'after the load: no error at "tail=\"[1,2]\""'
            - 'after the load: no error at "<vector name=\"v2\" tail=\"(1,2,3)\" head=\"(3,4)\"/>"'
            - 'after the load: unexpected warning doenet-i0053 at "tail=\"[1,2]\""'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"v2\" tail=\"(1,2,3)\" head=\"(3,4)\"/>"'
    cells:
        ref: "#5234"
        reason: "a warning at the vector, with no error box"
        fails:
            - 'after the load: no error at "tail=\"[1,2]\""'
            - 'after the load: no error at "<vector name=\"v2\" tail=\"(1,2,3)\" head=\"(3,4)\"/>"'
            - 'after the load: unexpected warning doenet-i0053 at "tail=\"[1,2]\""'
            - 'after the load: unexpected warning doenet-w0008 at "<vector name=\"v2\" tail=\"(1,2,3)\" head=\"(3,4)\"/>"'
```

```yaml case
name: a part written from another of the vector's own parts follows it
doenetML: |
    <graph>
      <vector name="v1" head="$(v1.tail)" tail="(3,4)"/>
      <vector name="v2" head="$(v2.displacement)" displacement="(3,4)"/>
      <vector name="v4" tail="$(v4.displacement)" displacement="(3,4)"/>
      <vector name="v3" tail="$(v3.head)" head="(3,4)"/>
    </graph>
expect:
    renders:
        v1: { tail: [3, 4], head: [3, 4] }
        v2: { tail: [0, 0], head: [3, 4] }
        v4: { tail: [3, 4], head: [6, 8] }
        v3: { tail: [3, 4], head: [3, 4] }
steps:
    - do: drag
      name: v1
      part: head
      to: [1, 2]
      expect:
          renders:
              v1: { tail: [1, 2], head: [1, 2] }
    - do: drag
      name: v1
      part: tail
      to: [-4, 5]
      expect:
          renders:
              v1: { tail: [-4, 5], head: [-4, 5] }
    - do: drag
      name: v3
      part: head
      to: [1, 2]
      expect:
          renders:
              v3: { tail: [1, 2], head: [1, 2] }
    - do: drag
      name: v3
      part: tail
      to: [-4, 5]
      expect:
          renders:
              v3: { tail: [-4, 5], head: [-4, 5] }
```

```yaml case
name: vectors and a point written from each other's parts and from their own are no cycle
doenetML: |
    <graph>
      <vector name="v1" head="$(v1.tail)" tail="(3,4)"/>
      <vector name="v2" tail="$(v1.head)" head="(5,5)"/>
      <vector name="v3" tail="$(v2.head)" head="$(v2.tail)"/>
      <vector name="v5" displacement="$(v5.head)" head="(3,4)"/>
      <point name="P">$(v5.head)</point>
      <vector name="v6" tail="$P" head="$(v6.tail)"/>
    </graph>
expect:
    renders:
        v1: { tail: [3, 4], head: [3, 4] }
        v2: { tail: [3, 4], head: [5, 5] }
        v3: { tail: [5, 5], head: [3, 4] }
        v5: { tail: [0, 0], head: [3, 4] }
        P: { coords: [3, 4] }
        v6: { tail: [3, 4], head: [3, 4] }
```

```yaml case
name: 'the tail, head and displacement of an entry of a list of vectors written in it have the entry''s dimension'
doenetML: |
    <graph><list type="vector" name="l">(7,8,9) (1,1) (2)</list></graph>
    <setup><vector name="X" extend="$l[2]"/></setup>
    <p name="p">$l[1].tail | $l[2].tail $l[2].head $l[2].displacement | $l[3].tail $l[3].head | $X.tail</p>
expect:
    showsOf:
        - { name: p, shows: "(0, 0, 0) | (0, 0) (1, 1) (1, 1) | 0 2 | (0, 0)" }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "(0, 0, 0) | (0, 0) (1, 1) (1, 1) | 0 2 | (0, 0)" }
```

```yaml case
name: 'the tail, head and displacement of an entry of a list of vectors of vector tags have the entry''s dimension'
doenetML: |
    <graph><list name="l"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list></graph>
    <setup><vector name="X" extend="$l[2]"/></setup>
    <p name="p">$l[1].tail | $l[2].tail $l[2].head $l[2].displacement | $l[3].tail $l[3].head | $X.tail</p>
expect:
    showsOf:
        - { name: p, shows: "(0, 0, 0) | (0, 0) (1, 1) (1, 1) | 0 2 | (0, 0)" }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "(0, 0, 0) | (0, 0) (1, 1) (1, 1) | 0 2 | (0, 0)" }
```

```yaml case
name: a vector whose pieces have different numbers of coordinates is an error naming them, or a warning where one is its content
doenetML: |
    <graph>
      <vector x="3" head="(5,6)"/>
      <vector head="(5,6)">7</vector>
      <vector tail="(1,2)" displacement="(3,4,5)"/>
      <vector head="(1,2)" tail="(3,4,5)"/>
      <vector xs="3" head="(5,6,7)"/>
      <vector x="3" y="4" z="5" head="(5,6)"/>
      <vector y="3" head="(5,6,7)"/>
      <vector x="3" z="5" head="(5,6)"/>
      <vector x="3" head="(5,6,7)"/>
    </graph>
expect:
    diagnostics:
        - { level: warning, marks: '<vector head="(5,6)">7</vector>', quotes: ["`head`"], code: doenet-w0008 }
        - { level: error, marks: '<vector tail="(1,2)" displacement="(3,4,5)"/>', quotes: ["`displacement`", "`tail`"] }
        - { level: error, marks: '<vector head="(1,2)" tail="(3,4,5)"/>', quotes: ["`tail`", "`head`"] }
        - { level: error, marks: '<vector xs="3" head="(5,6,7)"/>', quotes: ["`xs`", "`head`"] }
        - { level: error, marks: '<vector x="3" y="4" z="5" head="(5,6)"/>', quotes: ["`x`", "`y`", "`z`", "`head`"] }
        - { level: error, marks: '<vector y="3" head="(5,6,7)"/>', quotes: ["`y`", "`head`", "`z`"] }
        - { level: error, marks: '<vector x="3" z="5" head="(5,6)"/>', quotes: ["`x`", "`z`", "`head`"] }
        - { level: error, marks: '<vector x="3" head="(5,6,7)"/>', quotes: ["`x`", "`head`", "`z`"] }
steps:
    - do: reload
      expect:
          diagnostics:
              - { level: warning, marks: '<vector head="(5,6)">7</vector>', quotes: ["`head`"], code: doenet-w0008 }
              - { level: error, marks: '<vector tail="(1,2)" displacement="(3,4,5)"/>', quotes: ["`displacement`", "`tail`"] }
              - { level: error, marks: '<vector head="(1,2)" tail="(3,4,5)"/>', quotes: ["`tail`", "`head`"] }
              - { level: error, marks: '<vector xs="3" head="(5,6,7)"/>', quotes: ["`xs`", "`head`"] }
              - { level: error, marks: '<vector x="3" y="4" z="5" head="(5,6)"/>', quotes: ["`x`", "`y`", "`z`", "`head`"] }
              - { level: error, marks: '<vector y="3" head="(5,6,7)"/>', quotes: ["`y`", "`head`", "`z`"] }
              - { level: error, marks: '<vector x="3" z="5" head="(5,6)"/>', quotes: ["`x`", "`z`", "`head`"] }
              - { level: error, marks: '<vector x="3" head="(5,6,7)"/>', quotes: ["`x`", "`head`", "`z`"] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the vector, with no error box"
        fails:
            - 'no error at "<vector tail=\"(1,2)\" displacement=\"(3,4,5)\"/>" quoting ["`displacement`","`tail`"]'
            - 'no error at "<vector head=\"(1,2)\" tail=\"(3,4,5)\"/>" quoting ["`tail`","`head`"]'
            - 'no error at "<vector xs=\"3\" head=\"(5,6,7)\"/>" quoting ["`xs`","`head`"]'
            - 'no error at "<vector x=\"3\" y=\"4\" z=\"5\" head=\"(5,6)\"/>" quoting ["`x`","`y`","`z`","`head`"]'
            - 'no error at "<vector y=\"3\" head=\"(5,6,7)\"/>" quoting ["`y`","`head`","`z`"]'
            - 'no error at "<vector x=\"3\" z=\"5\" head=\"(5,6)\"/>" quoting ["`x`","`z`","`head`"]'
            - 'no error at "<vector x=\"3\" head=\"(5,6,7)\"/>" quoting ["`x`","`head`","`z`"]'
            - 'unexpected warning doenet-w0008 at "<vector tail=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector head=\"(1,2)\" tail=\"(3,4,5)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector xs=\"3\" head=\"(5,6,7)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector x=\"3\" y=\"4\" z=\"5\" head=\"(5,6)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector y=\"3\" head=\"(5,6,7)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector x=\"3\" z=\"5\" head=\"(5,6)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector x=\"3\" head=\"(5,6,7)\"/>"'
    cells:
        ref: "#5234"
        reason: "a warning at the vector, with no error box"
        fails:
            - 'no error at "<vector tail=\"(1,2)\" displacement=\"(3,4,5)\"/>" quoting ["`displacement`","`tail`"]'
            - 'no error at "<vector head=\"(1,2)\" tail=\"(3,4,5)\"/>" quoting ["`tail`","`head`"]'
            - 'no error at "<vector xs=\"3\" head=\"(5,6,7)\"/>" quoting ["`xs`","`head`"]'
            - 'no error at "<vector x=\"3\" y=\"4\" z=\"5\" head=\"(5,6)\"/>" quoting ["`x`","`y`","`z`","`head`"]'
            - 'no error at "<vector y=\"3\" head=\"(5,6,7)\"/>" quoting ["`y`","`head`","`z`"]'
            - 'no error at "<vector x=\"3\" z=\"5\" head=\"(5,6)\"/>" quoting ["`x`","`z`","`head`"]'
            - 'no error at "<vector x=\"3\" head=\"(5,6,7)\"/>" quoting ["`x`","`head`","`z`"]'
            - 'unexpected warning doenet-w0008 at "<vector tail=\"(1,2)\" displacement=\"(3,4,5)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector head=\"(1,2)\" tail=\"(3,4,5)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector xs=\"3\" head=\"(5,6,7)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector x=\"3\" y=\"4\" z=\"5\" head=\"(5,6)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector y=\"3\" head=\"(5,6,7)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector x=\"3\" z=\"5\" head=\"(5,6)\"/>"'
            - 'unexpected warning doenet-w0008 at "<vector x=\"3\" head=\"(5,6,7)\"/>"'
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
document runs gives, is VALUES-2.6's order, as for a point. Of `displacement` and `xs` written
together, `displacement` is used, whichever is first, with a warning at `xs`, the attribute ignored
(DIAGNOSTICS-2.8), as for a point's `coords` and `xs` (point.attribute-order). An array, a set or an interval isn't
coordinates and gives a blank, which takes no drag, with a warning, or an info where a value
decides it (DIAGNOSTICS-2.2), and so does an entry of a `<list type="vector">` written that way,
with the warning at the list. A drag of a vector passes back to what its displacement
is written from (INTERACTION-1.2), as vector.drag says.

```yaml case
name: displacement is used before xs, whichever is written first, with a warning at xs
principle: DIAGNOSTICS-2.8
doenetML: <graph><vector name="v" displacement="(1,2)" xs="3 4"/><vector name="w" xs="5 6" displacement="(1,2)"/></graph>
expect:
    renders:
        v: { tail: [0, 0], head: [1, 2] }
        w: { tail: [0, 0], head: [1, 2] }
    diagnostics:
        - { level: warning, marks: 'xs="3 4"' }
        - { level: warning, marks: 'xs="5 6"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "no warning at the xs that displacement overrides"
        fails:
            - 'after the load: no warning at "xs=\"3 4\""'
            - 'after the load: no warning at "xs=\"5 6\""'
    cells:
        ref: "#4071"
        reason: "no warning at the xs that displacement overrides"
        fails:
            - 'after the load: no warning at "xs=\"3 4\""'
            - 'after the load: no warning at "xs=\"5 6\""'
```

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
```

```yaml case
name: a displacement written from the components of extends passes a drag back through them
doenetML: |
    <graph>
      <vector name="v1" tail="(1,2)" head="(3,5)"/>
      <vector extend="$v1" name="v2"/>
      <vector extend="$v1.displacement" name="v3"/>
      <vector name="v4" displacement="($v2.y, $v3.x)"/>
    </graph>
expect:
    renders:
        v3: { tail: [0, 0], head: [2, 3] }
        v4: { tail: [0, 0], head: [3, 2] }
steps:
    - do: drag
      name: v1
      part: head
      to: [3, 7]
      expect:
          renders:
              v4: { tail: [0, 0], head: [5, 2] }
    - do: drag
      name: v1
      part: tail
      to: [-2, -1]
      expect:
          renders:
              v4: { tail: [0, 0], head: [8, 5] }
    - do: drag
      name: v2
      part: head
      to: [4, 1]
      expect:
          renders:
              v1: { tail: [-2, -1], head: [4, 1] }
              v4: { tail: [0, 0], head: [2, 6] }
    - do: drag
      name: v2
      part: tail
      to: [5, 7]
      expect:
          renders:
              v1: { tail: [5, 7], head: [4, 1] }
              v4: { tail: [0, 0], head: [-6, -1] }
    - do: drag
      name: v3
      part: head
      to: [-6, 3]
      expect:
          renders:
              v1: { tail: [5, 7], head: [-1, 10] }
              v3: { tail: [0, 0], head: [-6, 3] }
              v4: { tail: [0, 0], head: [3, -6] }
    - do: drag
      name: v3
      part: tail
      to: [-1, 4]
      expect:
          renders:
              v1: { tail: [5, 7], head: [0, 6] }
              v3: { tail: [-1, 4], head: [-6, 3] }
              v4: { tail: [0, 0], head: [-1, -5] }
    - do: drag
      name: v4
      part: head
      to: [6, -2]
      expect:
          renders:
              v1: { tail: [5, 7], head: [3, 13] }
              v3: { tail: [-1, 4], head: [-3, 10] }
    - do: drag
      name: v4
      part: tail
      to: [7, 2]
      expect:
          renders:
              v4: { tail: [7, 2], head: [6, -2] }
              v1: { tail: [5, 7], head: [1, 6] }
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
```

```yaml case
name: a comma outside brackets is an error
doenetML: |
    <vector name="a">1, 2</vector>
    <vector name="b" head="1, 2"/>
expect:
    diagnostics:
        - { level: error, marks: '<vector name="a">1, 2</vector>', code: doenet-e0098 }
        - { level: error, marks: 'head="1, 2"', code: doenet-e0098 }
expectedFailures:
    js:
        ref: "#4797"
        reason: "the error in `head` is marked at the vector, not at the attribute"
        fails:
            - 'after the load: no error at "head=\"1, 2\""'
            - 'after the load: unexpected error doenet-e0098 at "<vector name=\"b\" head=\"1, 2\"/>"'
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
    diagnostics:
        - { level: info, marks: '<vector name="v" x="3">$ml[$i]</vector>', code: doenet-w0202 }
        - { level: info, marks: '$ml[$i]' }
steps:
    - do: typeMath
      name: i
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "3" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: no info at "<vector name=\"v\" x=\"3\">$ml[$i]</vector>"'
            - 'no info at "$ml[$i]"'
    cells:
        ref: "#4608"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<vector name=\"v\" x=\"3\">$ml[$i]</vector>"'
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
        ref: "#4868"
        reason: "doenet-i0053 is an info, as everywhere else (REFERENCES-2.2); the case and the JS core give a warning here"
        fails:
            - "after the load: no warning at"
            - "after the load: unexpected info doenet-i0053 at"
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
      <vector name="vn"/>
      <vector name="vc">(2,-3)</vector>
      <vector name="vtc" tail="(-2,5)">(4,-1)</vector>
      <vector name="vhc" head="(6,-5)">(3,2)</vector>
    </graph>
    <graph>
      <point extend="$vt.tail" name="tvt"/>
      <point extend="$vh.tail" name="tvh"/>
      <point extend="$vd.tail" name="tvd"/>
      <point extend="$vth.tail" name="tvth"/>
      <point extend="$vtd.tail" name="tvtd"/>
      <point extend="$vhd.tail" name="tvhd"/>
      <point extend="$vn.tail" name="tvn"/>
      <point extend="$vc.tail" name="tvc"/>
      <point extend="$vtc.tail" name="tvtc"/>
      <point extend="$vhc.tail" name="tvhc"/>
    </graph>
expect:
    renders:
        vt: { tail: [1, 2], head: [2, 2] }
        vh: { tail: [0, 0], head: [-3, 4] }
        vd: { tail: [0, 0], head: [-5, -6] }
        vth: { tail: [7, -8], head: [-1, -2] }
        vtd: { tail: [3, -4], head: [8, 2] }
        vhd: { tail: [-16, -2], head: [-7, 8] }
        vn: { tail: [0, 0], head: [1, 0] }
        vc: { tail: [0, 0], head: [2, -3] }
        vtc: { tail: [-2, 5], head: [2, 4] }
        vhc: { tail: [3, -7], head: [6, -5] }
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
    - do: drag
      name: tvn
      to: [0, 1]
      expect:
          renders:
              vn: { tail: [0, 1], head: [1, 1] }
    - do: drag
      name: tvc
      to: [0, 1]
      expect:
          renders:
              vc: { tail: [0, 1], head: [2, -2] }
    - do: drag
      name: tvtc
      to: [0, 1]
      expect:
          renders:
              vtc: { tail: [0, 1], head: [4, 0] }
    - do: drag
      name: tvhc
      to: [0, 1]
      expect:
          renders:
              vhc: { tail: [0, 1], head: [6, -5] }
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
      <vector name="vn"/>
      <vector name="vc">(2,-3)</vector>
      <vector name="vtc" tail="(-2,5)">(4,-1)</vector>
      <vector name="vhc" head="(6,-5)">(3,2)</vector>
    </graph>
    <graph>
      <point extend="$vt.head" name="hvt"/>
      <point extend="$vh.head" name="hvh"/>
      <point extend="$vd.head" name="hvd"/>
      <point extend="$vth.head" name="hvth"/>
      <point extend="$vtd.head" name="hvtd"/>
      <point extend="$vhd.head" name="hvhd"/>
      <point extend="$vn.head" name="hvn"/>
      <point extend="$vc.head" name="hvc"/>
      <point extend="$vtc.head" name="hvtc"/>
      <point extend="$vhc.head" name="hvhc"/>
    </graph>
expect:
    renders:
        vt: { tail: [1, 2], head: [2, 2] }
        vh: { tail: [0, 0], head: [-3, 4] }
        vd: { tail: [0, 0], head: [-5, -6] }
        vth: { tail: [7, -8], head: [-1, -2] }
        vtd: { tail: [3, -4], head: [8, 2] }
        vhd: { tail: [-16, -2], head: [-7, 8] }
        vn: { tail: [0, 0], head: [1, 0] }
        vc: { tail: [0, 0], head: [2, -3] }
        vtc: { tail: [-2, 5], head: [2, 4] }
        vhc: { tail: [3, -7], head: [6, -5] }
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
    - do: drag
      name: hvn
      to: [2, 3]
      expect:
          renders:
              vn: { tail: [0, 0], head: [2, 3] }
    - do: drag
      name: hvc
      to: [2, 3]
      expect:
          renders:
              vc: { tail: [0, 0], head: [2, 3] }
    - do: drag
      name: hvtc
      to: [2, 3]
      expect:
          renders:
              vtc: { tail: [-2, 5], head: [2, 3] }
    - do: drag
      name: hvhc
      to: [2, 3]
      expect:
          renders:
              vhc: { tail: [-1, 1], head: [2, 3] }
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
      <vector name="vn"/>
      <vector name="vc">(2,-3)</vector>
      <vector name="vtc" tail="(-2,5)">(4,-1)</vector>
      <vector name="vhc" head="(6,-5)">(3,2)</vector>
    </graph>
    <graph>
      <point extend="$vt.displacement" name="dvt"/>
      <point extend="$vh.displacement" name="dvh"/>
      <point extend="$vd.displacement" name="dvd"/>
      <point extend="$vth.displacement" name="dvth"/>
      <point extend="$vtd.displacement" name="dvtd"/>
      <point extend="$vhd.displacement" name="dvhd"/>
      <point extend="$vn.displacement" name="dvn"/>
      <point extend="$vc.displacement" name="dvc"/>
      <point extend="$vtc.displacement" name="dvtc"/>
      <point extend="$vhc.displacement" name="dvhc"/>
    </graph>
expect:
    renders:
        vt: { tail: [1, 2], head: [2, 2] }
        vh: { tail: [0, 0], head: [-3, 4] }
        vd: { tail: [0, 0], head: [-5, -6] }
        vth: { tail: [7, -8], head: [-1, -2] }
        vtd: { tail: [3, -4], head: [8, 2] }
        vhd: { tail: [-16, -2], head: [-7, 8] }
        vn: { tail: [0, 0], head: [1, 0] }
        vc: { tail: [0, 0], head: [2, -3] }
        vtc: { tail: [-2, 5], head: [2, 4] }
        vhc: { tail: [3, -7], head: [6, -5] }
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
    - do: drag
      name: dvn
      to: [1, 1]
      expect:
          renders:
              vn: { tail: [0, 0], head: [1, 1] }
    - do: drag
      name: dvc
      to: [1, 1]
      expect:
          renders:
              vc: { tail: [0, 0], head: [1, 1] }
    - do: drag
      name: dvtc
      to: [1, 1]
      expect:
          renders:
              vtc: { tail: [-2, 5], head: [-1, 6] }
    - do: drag
      name: dvhc
      to: [1, 1]
      expect:
          renders:
              vhc: { tail: [5, -6], head: [6, -5] }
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
    <vector extend="$v" name="v2"/>
    <updateValue name="uvTail2" target="$v2.tail" newValue="(0,0)"/>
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
    - do: click
      name: uvTail2
      expect:
          renders:
              v: { tail: [0, 0], head: [9, 1] }
          references:
              - { ref: $v2.tail, value: "(0,0)" }
              - { ref: $v2.head, value: "(9,1)" }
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
    <p>
      <mathInput bindValueTo="$v2.head" name="miv2h"/>
      <mathInput bindValueTo="$v2.tail" name="miv2t"/>
      <mathInput bindValueTo="$v2.displacement" name="miv2d"/>
    </p>
expect:
    references:
        - { ref: $v.tail, value: "(0,0)" }
        - { ref: $v.head, value: "(1,0)" }
steps:
    - do: typeMath
      name: mivh
      value: '\langle 6,9 \rangle'
      expect:
          references:
              - { ref: $v.tail, value: "(0,0)" }
              - { ref: $v.head, value: "(6,9)" }
              - { ref: $v2.head, value: "(6,9)" }
    - do: typeMath
      name: mivt
      value: '\langle -3,7 \rangle'
      expect:
          references:
              - { ref: $v.tail, value: "(-3,7)" }
              - { ref: $v.head, value: "(3,16)" }
    - do: typeMath
      name: mivd
      value: '\langle -4,1 \rangle'
      expect:
          references:
              - { ref: $v.tail, value: "(-3,7)" }
              - { ref: $v.head, value: "(-7,8)" }
              - { ref: $v2.tail, value: "(-3,7)" }
              - { ref: $v2.head, value: "(-7,8)" }
    - do: typeMath
      name: miv2t
      value: "(0,0)"
      expect:
          references:
              - { ref: $v.tail, value: "(0,0)" }
              - { ref: $v.head, value: "(-4,1)" }
              - { ref: $v2.tail, value: "(0,0)" }
    - do: typeMath
      name: mivt
      value: "(-5,-6,-7)"
      expect:
          references:
              - { ref: $v.tail, value: "(0,0)" }
              - { ref: $v.head, value: "(-4,1)" }
              - { ref: $v2.tail, value: "(0,0)" }
              - { ref: $v2.head, value: "(-4,1)" }
    - do: typeMath
      name: miv2h
      value: "(0,1,2,3)"
      expect:
          references:
              - { ref: $v.tail, value: "(0,0)" }
              - { ref: $v.head, value: "(-4,1)" }
              - { ref: $v2.tail, value: "(0,0)" }
              - { ref: $v2.head, value: "(-4,1)" }
    - do: typeMath
      name: miv2t
      value: '\langle 2,4,6,8 \rangle'
      expect:
          references:
              - { ref: $v.tail, value: "(0,0)" }
              - { ref: $v.head, value: "(-4,1)" }
              - { ref: $v2.tail, value: "(0,0)" }
              - { ref: $v2.head, value: "(-4,1)" }
    - do: typeMath
      name: miv2d
      value: '\langle -8,-6,=4,-2 \rangle'
      expect:
          references:
              - { ref: $v.tail, value: "(0,0)" }
              - { ref: $v.head, value: "(-4,1)" }
              - { ref: $v2.tail, value: "(0,0)" }
              - { ref: $v2.head, value: "(-4,1)" }
```

```yaml case
name: a point written from components of points extending its head and tail passes a drag back to each
doenetML: |
    <graph>
      <vector name="v" tail="(1,2)" head="(-2,3)"/>
      <point extend="$v.head" name="vh"/>
      <point extend="$v.tail" name="vt"/>
      <point name="c" x="$vh.x" y="$vt.y"/>
    </graph>
expect:
    renders:
        c: { coords: [-2, 2] }
steps:
    - do: drag
      name: v
      part: whole
      to: [[3, -1], [0, 0]]
      expect:
          renders:
              vh: { coords: [0, 0] }
              vt: { coords: [3, -1] }
              c: { coords: [0, -1] }
    - do: drag
      name: vh
      to: [2, 9]
      expect:
          renders:
              v: { tail: [3, -1], head: [2, 9] }
              c: { coords: [2, -1] }
    - do: drag
      name: vt
      to: [-3, 10]
      expect:
          renders:
              v: { tail: [-3, 10], head: [2, 9] }
              c: { coords: [2, 10] }
    - do: drag
      name: c
      to: [-6, 0]
      expect:
          renders:
              v: { tail: [-3, 0], head: [-6, 9] }
              vh: { coords: [-6, 9] }
              vt: { coords: [-3, 0] }
```

```yaml case
name: points extending parts written from other vectors' parts move those parts
doenetML: |
    <graph>
      <vector name="v1" head="$v2.head" tail="(1,0)"/>
      <vector name="v2" tail="$v3.tail" head="(3,2)"/>
      <vector name="v3" head="$v1.tail" tail="(-1,4)"/>
    </graph>
    <graph>
      <point extend="$v1.head" name="v1h"/>
      <point extend="$v1.tail" name="v1t"/>
      <point extend="$v2.head" name="v2h"/>
      <point extend="$v2.tail" name="v2t"/>
      <point extend="$v3.head" name="v3h"/>
      <point extend="$v3.tail" name="v3t"/>
    </graph>
expect:
    renders:
        v1: { tail: [1, 0], head: [3, 2] }
        v2: { tail: [-1, 4], head: [3, 2] }
        v3: { tail: [-1, 4], head: [1, 0] }
steps:
    - do: drag
      name: v1h
      to: [7, -3]
      expect:
          renders:
              v1: { tail: [1, 0], head: [7, -3] }
              v2: { tail: [-1, 4], head: [7, -3] }
    - do: drag
      name: v1t
      to: [-1, -4]
      expect:
          renders:
              v1: { tail: [-1, -4], head: [7, -3] }
              v3: { tail: [-1, 4], head: [-1, -4] }
    - do: drag
      name: v2t
      to: [9, -8]
      expect:
          renders:
              v2: { tail: [9, -8], head: [7, -3] }
              v3: { tail: [9, -8], head: [-1, -4] }
    - do: drag
      name: v2h
      to: [3, 2]
      expect:
          renders:
              v1: { tail: [-1, -4], head: [3, 2] }
              v2: { tail: [9, -8], head: [3, 2] }
    - do: drag
      name: v3h
      to: [-5, 8]
      expect:
          renders:
              v1: { tail: [-5, 8], head: [3, 2] }
              v3: { tail: [9, -8], head: [-5, 8] }
    - do: drag
      name: v3t
      to: [0, -5]
      expect:
          renders:
              v2: { tail: [0, -5], head: [3, 2] }
              v3: { tail: [0, -5], head: [-5, 8] }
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
```

```yaml case
name: an extend of the vector given as content, and of the displacement, keep their own tails and change the displacement
doenetML: |
    <graph><vector name="v"><vector name="d">(1,2)</vector></vector></graph>
    <graph><vector extend="$v" name="v2"/></graph>
    <graph><vector extend="$d" name="e"/></graph>
    <graph><vector extend="$v.displacement" name="f"/></graph>
expect:
    renders:
        v2: { tail: [0, 0], head: [1, 2] }
        e: { tail: [0, 0], head: [1, 2] }
        f: { tail: [0, 0], head: [1, 2] }
steps:
    - do: drag
      name: v
      part: whole
      to: [[-4, 9], [-3, 11]]
      expect:
          renders:
              v2: { tail: [-4, 9], head: [-3, 11] }
              e: { tail: [0, 0], head: [1, 2] }
              f: { tail: [0, 0], head: [1, 2] }
    - do: drag
      name: v2
      part: whole
      to: [[7, 3], [8, 5]]
      expect:
          renders:
              v: { tail: [7, 3], head: [8, 5] }
    - do: drag
      name: e
      part: whole
      to: [[7, -3], [8, -1]]
      expect:
          renders:
              e: { tail: [7, -3], head: [8, -1] }
              v: { tail: [7, 3], head: [8, 5] }
    - do: drag
      name: e
      part: head
      to: [8, -2]
      expect:
          renders:
              e: { tail: [7, -3], head: [8, -2] }
              v: { tail: [7, 3], head: [8, 4] }
              f: { tail: [0, 0], head: [1, 1] }
    - do: drag
      name: f
      part: whole
      to: [[0, 4], [1, 5]]
      expect:
          renders:
              f: { tail: [0, 4], head: [1, 5] }
              v: { tail: [7, 3], head: [8, 4] }
    - do: drag
      name: f
      part: head
      to: [-7, 1]
      expect:
          renders:
              f: { tail: [0, 4], head: [-7, 1] }
              v: { tail: [7, 3], head: [0, 0] }
              e: { tail: [7, -3], head: [0, -6] }
```

```yaml case
name: a vector written from points, each way, dragged by each end, its points moved, and an extend dragged by each end
doenetML: |
    <graph>
      <point name="tvt">(1,2)</point>
      <point name="hvh">(-3,4)</point>
      <point name="dvd">(-5,-6)</point>
      <point name="tvth">(7,-8)</point>
      <point name="hvth">(-1,-2)</point>
      <point name="tvtd">(3,-4)</point>
      <point name="dvtd">(5,6)</point>
      <point name="hvhd">(-7,8)</point>
      <point name="dvhd">(9,10)</point>
    </graph>
    <graph>
      <vector name="vt" tail="$tvt"/>
      <vector name="vh" head="$hvh"/>
      <vector name="vd" displacement="$dvd"/>
      <vector name="vth" tail="$tvth" head="$hvth"/>
      <vector name="vtd" tail="$tvtd" displacement="$dvtd"/>
      <vector name="vhd" head="$hvhd" displacement="$dvhd"/>
    </graph>
    <graph>
      <vector extend="$vt" name="vt2"/>
      <vector extend="$vh" name="vh2"/>
      <vector extend="$vd" name="vd2"/>
      <vector extend="$vth" name="vth2"/>
      <vector extend="$vtd" name="vtd2"/>
      <vector extend="$vhd" name="vhd2"/>
    </graph>
expect:
    renders:
        vt: { tail: [1, 2], head: [2, 2] }
        vh: { tail: [0, 0], head: [-3, 4] }
        vd: { tail: [0, 0], head: [-5, -6] }
        vth: { tail: [7, -8], head: [-1, -2] }
        vtd: { tail: [3, -4], head: [8, 2] }
        vhd: { tail: [-16, -2], head: [-7, 8] }
        vhd2: { tail: [-16, -2], head: [-7, 8] }
steps:
    - do: drag
      name: vt
      part: tail
      to: [-3, 5]
      expect:
          renders:
              vt: { tail: [-3, 5], head: [2, 2] }
              tvt: { coords: [-3, 5] }
    - do: drag
      name: vh
      part: tail
      to: [9, -2]
      expect:
          renders:
              vh: { tail: [9, -2], head: [-3, 4] }
              hvh: { coords: [-3, 4] }
    - do: drag
      name: vd
      part: tail
      to: [0, 7]
      expect:
          renders:
              vd: { tail: [0, 7], head: [-5, -6] }
              dvd: { coords: [-5, -13] }
    - do: drag
      name: vth
      part: tail
      to: [-7, 4]
      expect:
          renders:
              vth: { tail: [-7, 4], head: [-1, -2] }
              tvth: { coords: [-7, 4] }
              hvth: { coords: [-1, -2] }
    - do: drag
      name: vtd
      part: tail
      to: [5, -9]
      expect:
          renders:
              vtd: { tail: [5, -9], head: [8, 2] }
              tvtd: { coords: [5, -9] }
              dvtd: { coords: [3, 11] }
    - do: drag
      name: vhd
      part: tail
      to: [-1, -6]
      expect:
          renders:
              vhd: { tail: [-1, -6], head: [-7, 8] }
              hvhd: { coords: [-7, 8] }
              dvhd: { coords: [-6, 14] }
    - do: drag
      name: vt
      part: head
      to: [5, -1]
      expect:
          renders:
              vt: { tail: [-3, 5], head: [5, -1] }
              tvt: { coords: [-3, 5] }
    - do: drag
      name: vh
      part: head
      to: [3, -6]
      expect:
          renders:
              vh: { tail: [9, -2], head: [3, -6] }
              hvh: { coords: [3, -6] }
    - do: drag
      name: vd
      part: head
      to: [1, -9]
      expect:
          renders:
              vd: { tail: [0, 7], head: [1, -9] }
              dvd: { coords: [1, -16] }
    - do: drag
      name: vth
      part: head
      to: [6, 2]
      expect:
          renders:
              vth: { tail: [-7, 4], head: [6, 2] }
              tvth: { coords: [-7, 4] }
              hvth: { coords: [6, 2] }
    - do: drag
      name: vtd
      part: head
      to: [-6, -4]
      expect:
          renders:
              vtd: { tail: [5, -9], head: [-6, -4] }
              tvtd: { coords: [5, -9] }
              dvtd: { coords: [-11, 5] }
    - do: drag
      name: vhd
      part: head
      to: [-4, 8]
      expect:
          renders:
              vhd: { tail: [-1, -6], head: [-4, 8] }
              hvhd: { coords: [-4, 8] }
              dvhd: { coords: [-3, 14] }
    - do: drag
      name: tvt
      to: [9, -1]
      expect:
          renders:
              vt: { tail: [9, -1], head: [17, -7] }
    - do: drag
      name: tvth
      to: [3, -2]
      expect:
          renders:
              vth: { tail: [3, -2], head: [6, 2] }
    - do: drag
      name: tvtd
      to: [-1, 5]
      expect:
          renders:
              vtd: { tail: [-1, 5], head: [-12, 10] }
    - do: drag
      name: hvh
      to: [5, 3]
      expect:
          renders:
              vh: { tail: [9, -2], head: [5, 3] }
    - do: drag
      name: hvth
      to: [-8, -3]
      expect:
          renders:
              vth: { tail: [3, -2], head: [-8, -3] }
    - do: drag
      name: hvhd
      to: [7, -6]
      expect:
          renders:
              vhd: { tail: [10, -20], head: [7, -6] }
    - do: drag
      name: dvd
      to: [-1, -2]
      expect:
          renders:
              vd: { tail: [0, 7], head: [-1, 5] }
    - do: drag
      name: dvtd
      to: [-6, 8]
      expect:
          renders:
              vtd: { tail: [-1, 5], head: [-7, 13] }
    - do: drag
      name: dvhd
      to: [3, -7]
      expect:
          renders:
              vhd: { tail: [4, 1], head: [7, -6] }
    - do: drag
      name: vt2
      part: tail
      to: [1, 1]
      expect:
          renders:
              vt: { tail: [1, 1], head: [17, -7] }
              tvt: { coords: [1, 1] }
    - do: drag
      name: vh2
      part: tail
      to: [2, 2]
      expect:
          renders:
              vh: { tail: [2, 2], head: [5, 3] }
              hvh: { coords: [5, 3] }
    - do: drag
      name: vd2
      part: tail
      to: [3, 3]
      expect:
          renders:
              vd: { tail: [3, 3], head: [-1, 5] }
              dvd: { coords: [-4, 2] }
    - do: drag
      name: vth2
      part: tail
      to: [4, 4]
      expect:
          renders:
              vth: { tail: [4, 4], head: [-8, -3] }
              tvth: { coords: [4, 4] }
    - do: drag
      name: vtd2
      part: tail
      to: [5, 5]
      expect:
          renders:
              vtd: { tail: [5, 5], head: [-7, 13] }
              tvtd: { coords: [5, 5] }
              dvtd: { coords: [-12, 8] }
    - do: drag
      name: vhd2
      part: tail
      to: [6, 6]
      expect:
          renders:
              vhd: { tail: [6, 6], head: [7, -6] }
              hvhd: { coords: [7, -6] }
              dvhd: { coords: [1, -12] }
    - do: drag
      name: vt2
      part: head
      to: [0, -1]
      expect:
          renders:
              vt: { tail: [1, 1], head: [0, -1] }
              tvt: { coords: [1, 1] }
    - do: drag
      name: vh2
      part: head
      to: [-2, 0]
      expect:
          renders:
              vh: { tail: [2, 2], head: [-2, 0] }
              hvh: { coords: [-2, 0] }
    - do: drag
      name: vd2
      part: head
      to: [0, 0]
      expect:
          renders:
              vd: { tail: [3, 3], head: [0, 0] }
              dvd: { coords: [-3, -3] }
    - do: drag
      name: vth2
      part: head
      to: [-5, 5]
      expect:
          renders:
              vth: { tail: [4, 4], head: [-5, 5] }
              hvth: { coords: [-5, 5] }
    - do: drag
      name: vtd2
      part: head
      to: [1, 2]
      expect:
          renders:
              vtd: { tail: [5, 5], head: [1, 2] }
              tvtd: { coords: [5, 5] }
              dvtd: { coords: [-4, -3] }
    - do: drag
      name: vhd2
      part: head
      to: [2, 3]
      expect:
          renders:
              vhd: { tail: [6, 6], head: [2, 3] }
              hvhd: { coords: [2, 3] }
              dvhd: { coords: [-4, -3] }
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
      <vector name="vn"/>
      <vector name="vc">(2,-3)</vector>
      <vector name="vtc" tail="(-2,5)">(4,-1)</vector>
      <vector name="vhc" head="(6,-5)">(3,2)</vector>
    </graph>
    <graph>
      <vector extend="$vt.displacement" name="dvt"/>
      <vector extend="$vh.displacement" name="dvh"/>
      <vector extend="$vd.displacement" name="dvd"/>
      <vector extend="$vth.displacement" name="dvth"/>
      <vector extend="$vtd.displacement" name="dvtd"/>
      <vector extend="$vhd.displacement" name="dvhd"/>
      <vector extend="$vn.displacement" name="dvn"/>
      <vector extend="$vc.displacement" name="dvc"/>
      <vector extend="$vtc.displacement" name="dvtc"/>
      <vector extend="$vhc.displacement" name="dvhc"/>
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
    - do: drag
      name: dvn
      part: head
      to: [2, -3]
      expect:
          renders:
              vn: { tail: [0, 0], head: [2, -3] }
    - do: drag
      name: dvc
      part: head
      to: [2, -3]
      expect:
          renders:
              vc: { tail: [0, 0], head: [2, -3] }
    - do: drag
      name: dvtc
      part: head
      to: [2, -3]
      expect:
          renders:
              vtc: { tail: [-2, 5], head: [0, 2] }
    - do: drag
      name: dvhc
      part: head
      to: [2, -3]
      expect:
          renders:
              vhc: { tail: [4, -2], head: [6, -5] }
    - do: drag
      name: dvt
      part: whole
      to: [[-4, -5], [-2, -8]]
      expect:
          renders:
              dvt: { tail: [-4, -5], head: [-2, -8] }
              vt: { tail: [1, 2], head: [3, -1] }
```

```yaml case
name: the tail, the head and the displacement of a vector drawn in other graphs, and extends of those graphs, move with it and move it
doenetML: |
    <graph><vector name="v" tail="(3,5)" head="(-4,2)"/></graph>
    <graph name="g2"><point name="t" extend="$v.tail"/><point name="h" extend="$v.head"/><vector name="d" extend="$v.displacement"/><vector name="w" extend="$v"/></graph>
    <graph><point name="dt" extend="$d.tail"/><point name="dh" extend="$d.head"/><vector name="e" extend="$d.displacement"/></graph>
    <graph name="g4" extend="$g2"/>
expect:
    renders: { d: { tail: [0, 0], head: [-7, -3] }, w: { tail: [3, 5], head: [-4, 2] }, e: { tail: [0, 0], head: [-7, -3] }, g4.d: { tail: [0, 0], head: [-7, -3] }, g4.t: { coords: [3, 5] } }
steps:
    - { do: drag, name: dt, to: [1, 1], expect: { renders: { v: { tail: [3, 5], head: [-4, 2] }, d: { tail: [1, 1], head: [-6, -2] }, g4.d: { tail: [1, 1], head: [-6, -2] }, e: { tail: [0, 0], head: [-7, -3] } } } }
    - { do: drag, name: g4.t, to: [0, 0], expect: { renders: { v: { tail: [0, 0], head: [-4, 2] }, w: { tail: [0, 0], head: [-4, 2] }, d: { tail: [1, 1], head: [-3, 3] }, e: { tail: [0, 0], head: [-4, 2] } } } }
    - { do: drag, name: dh, to: [5, 5], expect: { renders: { v: { tail: [0, 0], head: [4, 4] }, h: { coords: [4, 4] }, g4.w: { tail: [0, 0], head: [4, 4] } } } }
    - { do: drag, name: e, part: head, to: [1, 2], expect: { renders: { v: { tail: [0, 0], head: [1, 2] }, d: { tail: [1, 1], head: [2, 3] } } } }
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
amount the constrained end moved, so the vector keeps its displacement. A whole vector whose tail
and displacement read one value can't keep both: the tail's write is the first (INTERACTION-2.4), so
the tail lands where it is dragged, and the head follows. One whose head and displacement read one
value has its tail at the origin always, so dragged whole it doesn't move, and its head can still be
dragged alone (INTERACTION-1.4). Which parts a reader may
drag: vector.drag-parts.

A vector one of whose ends is written from its own displacement (`head="$(v.displacement)"` or
`tail="$(v.displacement)"`), or its displacement from one of its ends (`displacement="$(v.tail)"`), moves
when a reader drags either end: the drag isn't refused, and the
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
name: by the arrow, whatever it is written with, and what extends its parts follows
doenetML: |
    <graph>
      <vector name="vn"/>
      <vector name="vt" tail="(1,2)"/>
      <vector name="vh" head="(-3,4)"/>
      <vector name="vd" displacement="(-5,-6)"/>
      <vector name="vc">(2,-3)</vector>
      <vector name="vth" tail="(7,-8)" head="(-1,-2)"/>
      <vector name="vtd" tail="(3,-4)" displacement="(5,6)"/>
      <vector name="vhd" head="(-7,8)" displacement="(9,10)"/>
      <vector name="vtc" tail="(-2,5)">(4,-1)</vector>
      <vector name="vhc" head="(6,-5)">(3,2)</vector>
    </graph>
    <graph>
      <point extend="$vth.tail" name="T"/>
      <point extend="$vth.head" name="H"/>
      <vector extend="$vth.displacement" name="D"/>
    </graph>
expect:
    renders:
        vhc: { tail: [3, -7], head: [6, -5] }
        T: { coords: [7, -8] }
        D: { tail: [0, 0], head: [-8, 6] }
steps:
    - do: drag
      name: vn
      part: whole
      to: [[3, 2], [4, 2]]
      expect:
          renders:
              vn: { tail: [3, 2], head: [4, 2] }
          references:
              - { ref: $vn.displacement, value: "(1,0)" }
    - do: drag
      name: vt
      part: whole
      to: [[4, 4], [5, 4]]
      expect:
          renders:
              vt: { tail: [4, 4], head: [5, 4] }
    - do: drag
      name: vh
      part: whole
      to: [[3, 2], [0, 6]]
      expect:
          renders:
              vh: { tail: [3, 2], head: [0, 6] }
    - do: drag
      name: vd
      part: whole
      to: [[3, 2], [-2, -4]]
      expect:
          renders:
              vd: { tail: [3, 2], head: [-2, -4] }
    - do: drag
      name: vc
      part: whole
      to: [[3, 2], [5, -1]]
      expect:
          renders:
              vc: { tail: [3, 2], head: [5, -1] }
    - do: drag
      name: vth
      part: whole
      to: [[10, -6], [2, 0]]
      expect:
          renders:
              vth: { tail: [10, -6], head: [2, 0] }
              T: { coords: [10, -6] }
              H: { coords: [2, 0] }
              D: { tail: [0, 0], head: [-8, 6] }
    - do: drag
      name: vtd
      part: whole
      to: [[6, -2], [11, 4]]
      expect:
          renders:
              vtd: { tail: [6, -2], head: [11, 4] }
    - do: drag
      name: vhd
      part: whole
      to: [[-13, 0], [-4, 10]]
      expect:
          renders:
              vhd: { tail: [-13, 0], head: [-4, 10] }
    - do: drag
      name: vtc
      part: whole
      to: [[1, 7], [5, 6]]
      expect:
          renders:
              vtc: { tail: [1, 7], head: [5, 6] }
    - do: drag
      name: vhc
      part: whole
      to: [[6, -5], [9, -3]]
      expect:
          renders:
              vhc: { tail: [6, -5], head: [9, -3] }
    - do: drag
      name: H
      to: [4, 4]
      expect:
          renders:
              vth: { tail: [10, -6], head: [4, 4] }
              D: { tail: [0, 0], head: [-6, 10] }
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
      <vector extend="$w.displacement" name="dw"/>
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
    - do: drag
      name: w
      part: head
      to: [-2, 4]
      expect:
          renders:
              w: { tail: [9, 4], head: [0, 3] }
    - do: drag
      name: dw
      part: head
      to: [2, -3]
      expect:
          renders:
              w: { tail: [9, 4], head: [10, 0] }
              dw: { tail: [0, 0], head: [1, -4] }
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
```

```yaml case
name: a vector of one dimension is dragged along its one axis, by its head, its tail or whole
doenetML: |
    <graph>
      <vector name="v2" displacement="3"/>
      <vector name="v3">(7)</vector>
      <vector name="v4">7</vector>
    </graph>
    <p name="p2">$v2.tail $v2.head $v2.numDimensions</p><p name="p3">$v3.tail $v3.head $v3.numDimensions</p><p name="p4">$v4.tail $v4.head $v4.numDimensions</p>
expect:
    showsOf:
        - { name: p2, shows: "0 3 1" }
        - { name: p3, shows: "0 7 1" }
        - { name: p4, shows: "0 7 1" }
steps:
    - do: drag
      name: v2
      part: head
      to: [4, 6]
      expect:
          showsOf:
              - { name: p2, shows: "0 4 1" }
    - do: drag
      name: v2
      part: tail
      to: [1, 2]
      expect:
          showsOf:
              - { name: p2, shows: "1 4 1" }
    - do: drag
      name: v2
      part: whole
      to: [[2, 5], [6, 0]]
      expect:
          showsOf:
              - { name: p2, shows: "2 6 1" }
    - do: drag
      name: v3
      part: head
      to: [4, 6]
      expect:
          showsOf:
              - { name: p3, shows: "0 4 1" }
    - do: drag
      name: v3
      part: tail
      to: [1, 2]
      expect:
          showsOf:
              - { name: p3, shows: "1 4 1" }
    - do: drag
      name: v3
      part: whole
      to: [[2, 5], [6, 0]]
      expect:
          showsOf:
              - { name: p3, shows: "2 6 1" }
    - do: drag
      name: v4
      part: head
      to: [4, 6]
      expect:
          showsOf:
              - { name: p4, shows: "0 4 1" }
    - do: drag
      name: v4
      part: tail
      to: [1, 2]
      expect:
          showsOf:
              - { name: p4, shows: "1 4 1" }
    - do: drag
      name: v4
      part: whole
      to: [[2, 5], [6, 0]]
      expect:
          showsOf:
              - { name: p4, shows: "2 6 1" }
```

```yaml case
name: a whole vector whose tail and displacement read one value lands by its tail
principle: [INTERACTION-1.4, INTERACTION-2.4]
doenetML: |
    <math name="m">(1,2)</math>
    <graph><vector name="v" tail="$m" displacement="$m"/></graph>
    <p name="p">$m; $v.tail; $v.head</p>
expect: { showsOf: [{ name: p, shows: "(1,2); (1,2); (2,4)" }] }
steps:
    - { do: drag, name: v, part: whole, to: [[4, 1], [5, 3]], expect: { showsOf: [{ name: p, shows: "(4,1); (4,1); (8,2)" }] } }
```

```yaml case
name: a head dragged alone keeps the tail of a vector of three components too, written with its head and displacement
doenetML: <graph><vector name="v" head="(1,2,3)" displacement="(1,1,1)"/><vector name="w" tail="(0,0,1)" displacement="(1,2,3)"/></graph><p name="p">$v.tail $v.head</p><p name="q">$w.tail $w.head</p>
expect: { showsOf: [{ name: p, shows: "(0, 1, 2) (1, 2, 3)" }, { name: q, shows: "(0, 0, 1) (1, 2, 4)" }] }
steps:
    - { do: drag, name: w, to: [5, 6], expect: { showsOf: [{ name: q, shows: "(0, 0, 1) (5, 6, 4)" }] } }
    - { do: drag, name: v, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(0, 1, 2) (5, 6, 3)" }] } }
    - { do: drag, name: v, part: tail, to: [1, 1], expect: { showsOf: [{ name: p, shows: "(1, 1, 2) (5, 6, 3)" }] } }
```

```yaml case
principle: [vector.drag, INTERACTION-1.5]
name: a vector whose displacement is written from its own head or tail moves when an end is dragged
doenetML: |
    <graph><vector name="h" displacement="$(h.head)" head="(3,4)"/><vector name="t" displacement="$(t.tail)" tail="(3,4)"/></graph>
    <p name="p"><boolean>$(h.head) = (3,4)</boolean> <boolean>$(t.tail) = (3,4)</boolean></p>
expect: { renders: { h: { tail: [0, 0], head: [3, 4] }, t: { tail: [3, 4], head: [6, 8] } }, showsOf: [{ name: p, shows: true true }] }
steps:
    - { do: drag, name: h, part: head, to: [1, 2], expect: { renders: { h: { tail: [0, 0], head: [1, 2] } }, showsOf: [{ name: p, shows: false true }] } }
    - { do: drag, name: t, part: head, to: [-1, 1], expect: { showsOf: [{ name: p, shows: false false }] } }
    - { do: load, expect: { showsOf: [{ name: p, shows: true true }] } }
    - { do: drag, name: h, part: tail, to: [1, 1], expect: { renders: { h: { tail: [0, 0] } }, showsOf: [{ name: p, shows: false true }] } }
    - { do: drag, name: t, part: tail, to: [1, 1], expect: { showsOf: [{ name: p, shows: false false }] } }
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
      <vector name="g" head="(1,4)" headDraggable="false" tailDraggable="false"/>
      <vector name="h" head="(1,8)" draggable="false" headDraggable tailDraggable/>
    </graph>
expect:
    renders:
        a: { movable: true, headMovable: true, tailMovable: true }
        b: { movable: true, headMovable: false, tailMovable: true }
        c: { movable: true, headMovable: true, tailMovable: false }
        d: { movable: false, headMovable: false, tailMovable: false }
        e: { movable: false, headMovable: true, tailMovable: false }
        f: { movable: false, headMovable: false, tailMovable: true }
        g: { movable: true, headMovable: false, tailMovable: false }
        h: { movable: false, headMovable: true, tailMovable: true }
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
    - do: drag
      name: b
      part: whole
      to: [[0, 1], [2, 5]]
      expect:
          renders:
              b: { tail: [0, 1], head: [2, 5] }
    - do: drag
      name: e
      part: whole
      to: [[1, 1], [3, 7]]
      expect:
          renders:
              e: { tail: [0, 0], head: [2, 6] }
    - do: drag
      name: g
      part: head
      to: [2, 4]
      expect:
          renders:
              g: { tail: [0, 0], head: [1, 4] }
    - do: drag
      name: g
      part: tail
      to: [-1, -4]
      expect:
          renders:
              g: { tail: [0, 0], head: [1, 4] }
    - do: drag
      name: g
      part: whole
      to: [[1, 1], [2, 5]]
      expect:
          renders:
              g: { tail: [1, 1], head: [2, 5] }
    - do: drag
      name: h
      part: head
      to: [2, 8]
      expect:
          renders:
              h: { tail: [0, 0], head: [2, 8] }
    - do: drag
      name: h
      part: tail
      to: [-1, -8]
      expect:
          renders:
              h: { tail: [-1, -8], head: [2, 8] }
    - do: drag
      name: h
      part: whole
      to: [[0, 0], [3, 16]]
      expect:
          renders:
              h: { tail: [-1, -8], head: [2, 8] }
```

```yaml case
name: an extend of the graph holds each part as the vector does
doenetML: |
    <graph name="g0">
      <vector name="b" head="(1,2)" headDraggable="false"/>
      <vector name="d" head="(1,5)" draggable="false"/>
      <vector name="e" head="(1,6)" draggable="false" headDraggable/>
    </graph>
    <graph extend="$g0" name="g1"/>
expect:
    renders:
        g1.b: { movable: true, headMovable: false, tailMovable: true }
        g1.d: { movable: false, headMovable: false, tailMovable: false }
        g1.e: { movable: false, headMovable: true, tailMovable: false }
steps:
    - do: drag
      name: g1.b
      part: head
      to: [2, 2]
      expect:
          renders:
              g0.b: { tail: [0, 0], head: [1, 2] }
    - do: drag
      name: g1.b
      part: whole
      to: [[1, 1], [2, 3]]
      expect:
          renders:
              g0.b: { tail: [1, 1], head: [2, 3] }
              g1.b: { tail: [1, 1], head: [2, 3] }
    - do: drag
      name: g1.d
      part: whole
      to: [[1, 1], [2, 6]]
      expect:
          renders:
              g1.d: { tail: [0, 0], head: [1, 5] }
    - do: drag
      name: g1.e
      part: head
      to: [3, 6]
      expect:
          renders:
              g0.e: { tail: [0, 0], head: [3, 6] }
              g1.e: { tail: [0, 0], head: [3, 6] }
    - do: drag
      name: g1.e
      part: tail
      to: [-1, -6]
      expect:
          renders:
              g1.e: { tail: [0, 0], head: [3, 6] }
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
    - do: drag
      name: P
      to: [-4.2, 4.3]
      expect:
          renders:
              P: { coords: [-4, 4] }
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
displacement. `$v.x`, `$v.y` and `$v.z` are its displacement's components, `$v.xs` the list of them
(a change to it changes the displacement), and an index selects one: `$v[2]` and `$v.xs[2]` are its
second. So does an index into its value, `$v.value[2]`, however the vector is written, as
`$P.value[2]` of a point does. `$v.numDimensions` is how many it has. `$v.magnitude` is its length;
a change to it scales the vector from its tail, keeping its direction, and a negative one is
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
```

```yaml case
name: xs is the displacement's components, not the head's
doenetML: <vector name="v" head="(5,7)" tail="(1,2)"/>
expect:
    references:
        - { ref: "$v.xs[1]", value: 4 }
        - { ref: "$v.xs[2]", value: 5 }
```

```yaml case
name: xs gives a function the components, and a change to an item of xs changes the displacement
doenetML: |
    <setup><function name="f" variables="x y">x+y</function></setup>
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
    <math extend="$v.magnitude" name="mag"/>
    <mathInput name="mi2" bindValueTo="$mag"/>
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
    - do: typeMath
      name: mi2
      value: "5"
      expect:
          references:
              - { ref: $v.magnitude, value: 5 }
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
    diagnostics:
        - { level: info, marks: 'tail="(3,$b)"' }
        - { level: info, marks: 'head="($a,4)"' }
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
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "tail=\"(3,$b)\""'
            - 'no info at "head=\"($a,4)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "tail=\"(3,$b)\""'
            - 'no info at "head=\"($a,4)\""'
```

```yaml case
name: an index into the value of a vector written with displacement or a point is its component
doenetML: |
    <graph><vector name="v" displacement="(3,4)"/><vector name="w" tail="(1,1)" head="(3,4)"/><point name="P">(5,6)</point></graph><p name="p">$v.value[2] $w.value[2] $P.value[2]</p>
expect: { showsOf: [{ name: p, shows: "4 3 6" }] }
expectedFailures:
    cells:
        ref: "#5253"
        reason: "a vector has no property value"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0106 at "$v.value[2]"'
            - 'after the load: unexpected error doenet-e0106 at "$w.value[2]"'
```

```yaml case
name: an index past the last component of a head written in two is an error
doenetML: <vector name="v" head="(1,2)"/><p name="q">$v.head[3]</p><p name="r">$v.head[2]</p>
expect: { showsOf: [{ name: q, shows: "⟦⟧" }, { name: r, shows: "2" }], diagnostics: [{ level: error, marks: "$v.head[3]" }] }
expectedFailures:
    js:
        ref: "#5333"
        reason: "a blank, with no diagnostic"
        fails:
            - "after the load: q shows"
            - 'no error at "$v.head[3]"'
    cells:
        ref: "#5333"
        reason: "a blank, with no diagnostic"
        fails:
            - "after the load: q shows"
            - 'no error at "$v.head[3]"'
```

```yaml case
name: xs of a vector given by its displacement, its xs or in three dimensions, whose entries are numbered by an index alone
principle: PROPERTIES-1.1
doenetML: |
    <setup><vector name="d" displacement="(3,4)"/><vector name="x" xs="6 -1"/><vector name="v">(1,2,3)</vector></setup>
    <p name="p">$d.xs|$x.xs|$v.xs|$v.xs[3]|$d.xsEntry1</p>
expect: { showsOf: [{ name: p, shows: "3, 4|6, -1|1, 2, 3|3|⟦⟧" }], diagnostics: [{ level: error, marks: $d.xsEntry1 }] }
```

```yaml case
name: a change to xs, whole by an action or an entry through a list made from it, or a drag of a point written from its entries, changes the displacement and keeps the tail, and an action giving it one coordinate is an error
principle: [INTERACTION-1.2, INTERACTION-1.6]
doenetML: |
    <graph><vector name="v" displacement="(1,2)"/><vector name="w" head="(5,7)" tail="(1,2)"/><point name="P" x="$w.xs[1]" y="$w.xs[2]"/></graph>
    <updateValue name="u" target="$v.xs" newValue="3 4"/><updateValue name="u2" target="$v.xs" newValue="3"/><setup><list name="l" extend="$v.xs"/></setup><mathInput name="mi" bindValueTo="$l[2]"/>
    <p name="p">$v.xs|$v.displacement|$w.xs|$w.tail|$w.head</p>
expect: { showsOf: [{ name: p, shows: "1, 2|(1, 2)|4, 5|(1, 2)|(5, 7)" }], diagnostics: [{ level: error, marks: '<updateValue name="u2" target="$v.xs" newValue="3"/>' }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "3, 4|(3, 4)|4, 5|(1, 2)|(5, 7)" }] } }
    - { do: click, name: u2, expect: { showsOf: [{ name: p, shows: "3, 4|(3, 4)|4, 5|(1, 2)|(5, 7)" }] } }
    - { do: typeMath, name: mi, value: "9", expect: { showsOf: [{ name: p, shows: "3, 9|(3, 9)|4, 5|(1, 2)|(5, 7)" }] } }
    - { do: drag, name: P, to: [6, 1], expect: { showsOf: [{ name: p, shows: "3, 9|(3, 9)|6, 1|(1, 2)|(7, 3)" }] } }
expectedFailures:
    js:
        ref: "#5419, #4120"
        reason: "a list is refused; an <updateValue> that would change a dimension is no error at load: the click is refused"
        fails:
            - 'no error at "<updateValue name=\"u2\" target=\"$v.xs\" newValue=\"3\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - 'after step 3 (typeMath): unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - 'after step 4 (drag): unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - "after step 2 (click): p shows"
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u2\" target=\"$v.xs\" newValue=\"3\"/>"'
            - 'after step 3 (typeMath): unexpected warning doenet-w0223 at "<updateValue name=\"u2\" target=\"$v.xs\" newValue=\"3\"/>"'
            - 'after step 4 (drag): unexpected warning doenet-w0223 at "<updateValue name=\"u2\" target=\"$v.xs\" newValue=\"3\"/>"'
            - "after step 3 (typeMath): p shows"
            - "after step 4 (drag): p shows"
    cells:
        ref: "#5419, #4120"
        reason: "a list is refused; an <updateValue> that would change a dimension is no error at load: the click is refused"
        fails:
            - 'no error at "<updateValue name=\"u2\" target=\"$v.xs\" newValue=\"3\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - 'after step 2 (click): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - 'after step 3 (typeMath): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - 'after step 4 (drag): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - "after step 2 (click): p shows"
            - 'after step 2 (click): unexpected info doenet-w0223 at "<updateValue name=\"u2\" target=\"$v.xs\" newValue=\"3\"/>"'
            - 'after step 3 (typeMath): unexpected info doenet-w0223 at "<updateValue name=\"u2\" target=\"$v.xs\" newValue=\"3\"/>"'
            - 'after step 4 (drag): unexpected info doenet-w0223 at "<updateValue name=\"u2\" target=\"$v.xs\" newValue=\"3\"/>"'
            - "after step 3 (typeMath): p shows"
            - "after step 4 (drag): p shows"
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
    <p name="p3a"><vector name="v3a" extend="$v3" displayWithAngleBrackets="!$bi"/></p>
    <p name="p1d"><vector name="v1d" extend="$v1.displacement"/></p>
    <p name="p2d"><vector name="v2d" extend="$v2.displacement"/></p>
    <p name="p3d"><vector name="v3d" extend="$v3.displacement"/></p>
    <p name="p1ad"><vector extend="$v1a.displacement"/></p>
    <p name="p2ad"><vector extend="$v2a.displacement"/></p>
    <p name="p3ad"><vector extend="$v3a.displacement"/></p>
expect:
    showsOf:
        - { name: p1, shows: "(1,2)" }
        - { name: p2, shows: '\langle 1,2 \rangle' }
        - { name: p3, shows: "(1,2)" }
        - { name: p1a, shows: '\langle 1,2 \rangle' }
        - { name: p2a, shows: "(1,2)" }
        - { name: p3a, shows: '\langle 1,2 \rangle' }
        - { name: p1d, shows: "(1,2)" }
        - { name: p2d, shows: '\langle 1,2 \rangle' }
        - { name: p3d, shows: "(1,2)" }
        - { name: p1ad, shows: '\langle 1,2 \rangle' }
        - { name: p2ad, shows: "(1,2)" }
        - { name: p3ad, shows: '\langle 1,2 \rangle' }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          showsOf:
              - { name: p3, shows: '\langle 1,2 \rangle' }
              - { name: p3a, shows: "(1,2)" }
              - { name: p3d, shows: '\langle 1,2 \rangle' }
              - { name: p3ad, shows: "(1,2)" }
    - do: drag
      name: v1
      to: [2, 4]
      expect:
          showsOf:
              - { name: p1, shows: "(2,4)" }
    - do: drag
      name: v2
      to: [3, 5]
      expect:
          showsOf:
              - { name: p2, shows: '\langle 3,5 \rangle' }
    - do: drag
      name: v3
      to: [4, 6]
      expect:
          showsOf:
              - { name: p1, shows: "(2,4)" }
              - { name: p2, shows: '\langle 3,5 \rangle' }
              - { name: p3, shows: '\langle 4,6 \rangle' }
              - { name: p1a, shows: '\langle 2,4 \rangle' }
              - { name: p2a, shows: "(3,5)" }
              - { name: p3a, shows: "(4,6)" }
              - { name: p1d, shows: "(2,4)" }
              - { name: p2d, shows: '\langle 3,5 \rangle' }
              - { name: p3d, shows: '\langle 4,6 \rangle' }
              - { name: p1ad, shows: '\langle 2,4 \rangle' }
              - { name: p2ad, shows: "(3,5)" }
              - { name: p3ad, shows: "(4,6)" }
```

```yaml case
name: avoidScientificNotation shows a component in full
doenetML: |
    <vector name="v1" displacement="(0.000000000007,2000000000000000000000)"/>
    <vector name="v2" displacement="(0.000000000007,2000000000000000000000)" avoidScientificNotation/>
expect:
    shows: "(7 10^{-12},2 10^{21}) (0.000000000007,2000000000000000000000)"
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
```

```yaml case
name: a label with math is typeset
doenetML: <graph><vector name="v"><label><m>\vec{v}</m></label>(-4,2)</vector></graph>
expect:
    renders:
        v: { label: '\(\vec{v}\)', labelHasLatex: true, head: [-4, 2] }
```

```yaml case
name: labelIsName
doenetML: <graph><vector name="u" labelIsName>(1,2)</vector></graph>
expect:
    renders:
        u: { label: u }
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
      <vector name="q" head="(q,b)"/>
      <vector name="s" head="(sqrt(-4),1)"/>
    </graph>
    <p name="p">$v, $w, $w.head</p>
expect:
    showsOf:
        - { name: p, shows: "A-B, (a-1,-b+2), (a,2)" }
    renders:
        v: { tail: [null], head: [null] }
        w: { tail: [1, null], head: [null, 2] }
        q: { tail: [0, 0], head: [null, null] }
        s: { tail: [0, 0], head: [null, 1] }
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
```
