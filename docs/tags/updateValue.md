# `<updateValue>`

What an `<updateValue>` does on its own: it is a button that sets its `target` to `newValue` when
clicked or triggered, with `newValue` simplified if asked, and with the coordinates of a point
spread over a property that holds them. This is a tag spec ([README](README.md)): each statement
has an id from what it says, `updateValue.simplify`, and under it the cases that check it, run on
the JavaScript core and the cells core.

What every action does is stated by the principles, and checked by their cases, most of them with
an `<updateValue>`; a statement here names the principle:

- it acts when clicked or triggered (`triggerWhen`, `triggerWith`, `triggerWhenObjectsClicked`,
  `triggerWhenObjectsFocused`), and not when it is `disabled` or in content that isn't shown; a
  target that may not be shown is an info at load, and what is chained to it still runs, and one
  the DoenetML never shows is an error at load (ACTIONS-1.1);
- `newValue` is evaluated when it acts, written as an input would write it, through a formula
  backward, and saved; a target that the DoenetML shows can never take a change is an error at
  load, with an error box in its place, and one `fixed` by a value that can change an info at
  load (ACTIONS-1.2);
- `newValue` is read as the target's type, so `type` isn't needed; one written that disagrees is an
  error, and is ignored; a literal `newValue` the target can't hold, or one reference of a type it
  can't hold, is an error at load, and a value that can change and that it may not be able to
  hold an info at load (ACTIONS-1.3);
- a list target is set as a whole, and an index sets one entry; what a list of entries from
  elsewhere, a sequence or a `maxNumber` refuses (ACTIONS-1.4);
- a wrapper of one component stands for it, and a wrapper of several is no target (ACTIONS-1.6);
- chained actions run one after another, each seeing the one before (ACTIONS-2.1); `$uv` is the
  same button, and an extend or copy a new one with no triggers (ACTIONS-2.2);
- its label is its `<label>` child, or its name with `labelIsName` (INHERITANCE-1.9);
- a change never changes a point's dimension (INTERACTION-1.6);
- a target naming nothing is an error at load (DIAGNOSTICS-2.7).

A result reads as the principle cases do: `shows` is what the document shows, which ignores spaces;
a button shows its label.

## The new value

### updateValue.simplify: `simplify` simplifies the new value before it is written

**Statement.** `newValue` is written to a math target as it evaluates, not simplified:
`newValue="$x+1+2"` writes `x + 1 + 2`. With `simplify` (or `simplify="full"`) it is simplified
first: `newValue="3$x"` makes `x` into `3 x`, and a second click makes it `9 x`.
`simplify="numbers"` only combines the numbers: `$y+1+2` writes `y + 3`.

```yaml case
name: with simplify the new value is simplified before it is written
doenetML: <math name="x">x</math> <updateValue name="uv" target="$x" newValue="3$x" simplify/>
expect: { shows: "x " }
steps:
    - { do: click, name: uv, expect: { shows: "3 x " } }
    - { do: click, name: uv, expect: { shows: "9 x " } }
```

```yaml case
name: without simplify the new value is written unsimplified; simplify="numbers" combines only numbers
# Pinning: a newValue with no simplify is written as it evaluates, unsimplified; no principle says so, and both cores agree.
doenetML: <math name="x">x</math> <math name="y">y</math> <math name="z">z</math><updateValue name="none" target="$x" newValue="$x+1+2"/><updateValue name="num" target="$y" newValue="$y+1+2" simplify="numbers"/><updateValue name="full" target="$z" newValue="$z+1+2" simplify="full"/>
expect: { shows: "x y z" }
steps:
    - { do: click, name: none, expect: { shows: "x + 1 + 2 y z" } }
    - { do: click, name: num, expect: { shows: "x + 1 + 2 y + 3 z" } }
    - { do: click, name: full, expect: { shows: "x + 1 + 2 y + 3 z + 3" } }
```

## Coordinates

### updateValue.coordinates: a point, a vector, or a property holding its coordinates as a tuple takes a new value of coordinates

**Statement.** A target that is a point or a vector, or a property that holds its coordinates as a
tuple (a point's `coords`, a vector's `head` or `tail`, a circle's `center`), takes a
`newValue` of coordinates. They are spread across the target, so one `<updateValue>` moves the whole
point: `target="$P.coords" newValue="(5,6)"` sets `x` to 5 and `y` to 6. A point's or a vector's `xs`
is a list, set as one (ACTIONS-1.4): `target="$P.xs" newValue="5 6"` sets `x` to 5 and `y` to 6, and
`newValue="(5,6)"`, one entry, can't be applied to a list of two. A one-coordinate point's `xs`
takes a number, a list of one. A new value is evaluated as coordinates without `simplify`:
`newValue="$v.tail+(1,1)"` moves a tail one unit up and one unit right, and `target="$v"
newValue="2$v"` doubles a vector. A point made from another object's coordinates
(`<point extend="$v.tail"/>`) passes the write to that object (INTERACTION-1.2). A new value with
another number of coordinates changes nothing: INTERACTION-1.6.

```yaml case
name: a property holding a point's coordinates as a tuple takes a point, spread across it
doenetML: |
    <point name="P">(1,2)</point>
    <circle name="c" center="(3,4)"/>
    <vector name="v" tail="(1,1)" head="(4,3)"/>
    <updateValue name="uvCoords" target="$P.coords" newValue="(5,6)"/>
    <updateValue name="uvCenter" target="$c.center" newValue="(7,8)"/>
    <updateValue name="uvTail" target="$v.tail" newValue="(-3,-2)"/>
expect:
    references:
        - { ref: $P, value: "(1,2)" }
        - { ref: $c.center, value: "(3,4)" }
        - { ref: $v.tail, value: "(1,1)" }
        - { ref: $v.head, value: "(4,3)" }
steps:
    - { do: click, name: uvCoords, expect: { references: [ { ref: $P, value: "(5,6)" } ] } }
    - { do: click, name: uvCenter, expect: { references: [ { ref: $c.center, value: "(7,8)" } ] } }
    - { do: click, name: uvTail, expect: { references: [ { ref: $v.tail, value: "(-3,-2)" }, { ref: $v.head, value: "(4,3)" } ] } }
```

```yaml case
name: a new value of coordinates is evaluated as coordinates, without simplify
doenetML: |
    <vector name="v" tail="(1,1)" head="(4,3)"/>
    <updateValue name="uvShift" target="$v.tail" newValue="$v.tail+(1,1)"/>
    <updateValue name="uvDouble" target="$v" newValue="2$v"/>
expect:
    references:
        - { ref: $v.tail, value: "(1,1)" }
        - { ref: $v, value: "(3,2)" }
steps:
    - { do: click, name: uvShift, expect: { references: [ { ref: $v.tail, value: "(2,2)" }, { ref: $v.head, value: "(4,3)" } ] } }
    - { do: click, name: uvDouble, expect: { references: [ { ref: $v.tail, value: "(2,2)" }, { ref: $v, value: "(4,2)" } ] } }
```

```yaml case
name: the xs of a point or a vector is set as a list, and a tuple, one entry, is an error at load
principle: [ACTIONS-1.4, INTERACTION-1.6]
doenetML: |
    <setup><point name="P">(1,2)</point><vector name="v">(1,2)</vector></setup>
    <p name="q"><updateValue name="a" target="$P.xs" newValue="3 4"/><updateValue name="b" target="$P.xs" newValue="(5,6)"/><updateValue name="c" target="$v.xs" newValue="3 4"/><updateValue name="d" target="$v.xs" newValue="(5,6)"/><updateValue name="e" target="$P.xs" newValue="7, 8"/></p>
    <p name="p">$P $v</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧⟦⟧" }, { name: p, shows: "(1, 2) (1, 2)" }]
    diagnostics:
        - { level: error, marks: '<updateValue name="b" target="$P.xs" newValue="(5,6)"/>' }
        - { level: error, marks: '<updateValue name="d" target="$v.xs" newValue="(5,6)"/>' }
steps:
    - { do: click, name: a, expect: { showsOf: [{ name: p, shows: "(3, 4) (1, 2)" }] } }
    - { do: click, name: c, expect: { showsOf: [{ name: p, shows: "(3, 4) (3, 4)" }] } }
    - { do: click, name: e, expect: { showsOf: [{ name: p, shows: "(7, 8) (3, 4)" }] } }
expectedFailures:
    js:
        ref: "#5419"
        reason: "a tuple is applied, and a list is refused: with commas, by an error at load, and with spaces when clicked"
        fails:
            - "after the load: q shows"
            - 'no error at "<updateValue name=\"b\" target=\"$P.xs\" newValue=\"(5,6)\"/>"'
            - 'no error at "<updateValue name=\"d\" target=\"$v.xs\" newValue=\"(5,6)\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"a\" target=\"$P.xs\" newValue=\"3 4\"/>"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"a\" target=\"$P.xs\" newValue=\"3 4\"/>"'
            - "after step 2 (click): p shows"
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"c\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - 'unexpected error doenet-e0098 at "<updateValue name=\"e\" target=\"$P.xs\" newValue=\"7, 8\"/>"'
            - "after step 3 (click): p shows"
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"a\" target=\"$P.xs\" newValue=\"3 4\"/>"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"c\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"e\" target=\"$P.xs\" newValue=\"7, 8\"/>"'
    cells:
        ref: "#5419"
        reason: "a tuple is applied, and a list written with spaces is refused when clicked"
        fails:
            - "after the load: q shows"
            - 'no error at "<updateValue name=\"b\" target=\"$P.xs\" newValue=\"(5,6)\"/>"'
            - 'no error at "<updateValue name=\"d\" target=\"$v.xs\" newValue=\"(5,6)\"/>"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"a\" target=\"$P.xs\" newValue=\"3 4\"/>"'
            - 'after step 2 (click): unexpected info doenet-w0223 at "<updateValue name=\"a\" target=\"$P.xs\" newValue=\"3 4\"/>"'
            - "after step 2 (click): p shows"
            - 'after step 2 (click): unexpected info doenet-w0223 at "<updateValue name=\"c\" target=\"$v.xs\" newValue=\"3 4\"/>"'
            - "after step 3 (click): p shows"
            - 'after step 3 (click): unexpected info doenet-w0223 at "<updateValue name=\"a\" target=\"$P.xs\" newValue=\"3 4\"/>"'
            - 'after step 3 (click): unexpected info doenet-w0223 at "<updateValue name=\"c\" target=\"$v.xs\" newValue=\"3 4\"/>"'
```

```yaml case
name: a one-coordinate point's xs takes a number
doenetML: <point name="Q">9</point><updateValue name="uv" target="$Q.xs" newValue="10"/>
expect: { references: [ { ref: $Q.x, value: 9 } ] }
steps:
    - { do: click, name: uv, expect: { references: [ { ref: $Q.x, value: 10 } ] } }
```

```yaml case
principle: INTERACTION-1.2
name: a point extending a vector's tail, as a target, moves the tail
doenetML: |
    <graph><vector name="v"/></graph>
    <point extend="$v.tail" name="vt"/>
    <updateValue name="uv" target="$vt.coords" newValue="(3,4)"><label>Move tail</label></updateValue>
expect:
    references:
        - { ref: $v.tail, value: "(0,0)" }
steps:
    - do: click
      name: uv
      expect:
          references:
              - { ref: $v.tail, value: "(3,4)" }
```

```yaml case
principle: [INTERACTION-1.2, ACTIONS-2.1]
name: points extending a vector's tail and head, as targets of an updateValue and a triggerSet written before the vector, move it
doenetML: |
    <updateValue name="uv" target="$vt.coords" newValue="(3,4)"><label>Move tail</label></updateValue>
    <triggerSet name="ts"><label>Move both</label><updateValue target="$vh.coords" newValue="(5,6)"/><updateValue target="$vt.coords" newValue="(7,2)"/></triggerSet>
    <graph><vector name="v"/></graph><point extend="$v.tail" name="vt"/><point extend="$v.head" name="vh"/>
expect:
    shows: "Move tail Move both [graph: vector] (0, 0) (1, 0)"
    references:
        - { ref: $v.tail, value: "(0,0)" }
        - { ref: $v.head, value: "(1,0)" }
steps:
    - do: click
      name: uv
      expect:
          references:
              - { ref: $v.tail, value: "(3,4)" }
              - { ref: $v.head, value: "(4,4)" }
    - do: click
      name: ts
      expect:
          references:
              - { ref: $v.tail, value: "(7,2)" }
              - { ref: $v.head, value: "(9,4)" }
```
