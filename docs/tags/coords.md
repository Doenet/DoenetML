# `<coords>`

What a `<coords>` is: a math whose expression is coordinates. This is a tag spec ([README](README.md)): each statement
has an id from what it says, and under it the cases that check it, run on the JavaScript core and the cells
core.

A coords is a `<math>` in what it holds and shows, so what [`math.md`](math.md) states of a math's content, attributes and
display holds of it. What the principles state: `$c[1]` is its first coordinate (NAMES-1.3), an extend of it as a
number, a text or an angle is an error (REFERENCES-2.2), and a reference in it that names nothing is an error at that
reference, and a blank there (DIAGNOSTICS-2.7, VALUES-1.2).

### coords.value: a coords is a math of coordinates

**Statement.** A coords holds the expression written in it, shows it as a math does, and, when that is a tuple, has its coordinates as `x`, `y`,
`z` and `[1]`, `[2]`, …, and how many there are as `numDimensions`. Simplified, coordinates add and multiply as
a vector's: `(1,2)+(3,4)` is `(4,6)`. An expression that isn't coordinates, such as `x`, is held as it is, with no error,
and an empty one is a blank. It has no coordinates, so `$c.x` or `$c[1]` of it is an error, as is one past the last coordinate
(NAMES-1.3), and values separated by commas outside brackets, `2,3`, are an error at the coords (LISTS-1.7).

```yaml case
name: coordinates, shown as written, and each of them
doenetML: <p><coords name="c">(2,3)</coords> <coords name="d">(2,3,4)</coords> <coords>(x,y+1)</coords>|$c.x $c.y $c[1]|$d.z $d[3] $d.numDimensions</p>
expect:
    shows: "(2,3) (2,3,4) (x,y+1)|2 3 2|4 4 3"
    references: [{ ref: $c.numDimensions, value: 2 }]
```

```yaml case
name: a math's attributes simplify and round it
doenetML: <p><coords simplify>(1,2)+(3,4)</coords>|<coords simplify>2(1,x)</coords>|<coords>(1+1,2)</coords> <coords simplify>(1+1,x+x)</coords>|<coords displayDigits="3">(1.23456,2)</coords>|<coords displayDecimals="1" padZeros>(1.234,2)</coords></p>
expect: { shows: "(4,6)|(2,2x)|(1+1,2) (2,2x)|(1.23,2)|(1.2,2.0)" }
```

```yaml case
name: a blank, and what isn't coordinates
doenetML: <p><coords/>|<coords>( ,2)</coords>|<coords>x</coords>|<coords>2</coords></p>
expect: { shows: "＿|(＿,2)|x|2" }
```

```yaml case
name: a circle has no value, so a coords of one is a blank, with an error at the reference
principle: VALUES-1.4
doenetML: <setup><circle name="o"/></setup><p><coords>$o</coords></p>
expect: { shows: "＿⟦⟧", diagnostics: [{ level: error, marks: $o }] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a blank, with no error box"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$o"'
            - 'after the load: unexpected warning doenet-w0107 at "<coords>$o</coords>"'
    cells:
        ref: "#3311"
        reason: "a blank, with no error box"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$o"'
            - 'after the load: unexpected warning doenet-w0203 at "$o"'
```

```yaml case
name: references and components in it are parts of the expression
doenetML: |
    <setup><math name="m">(2,3)</math><number name="n">2</number><point name="P">(5,6)</point></setup>
    <p><coords>$m</coords>|<coords>($n,$n+1)</coords>|<coords simplify>$m+(1,1)</coords>|<coords>$P</coords>|<coords><math>(4,5)</math></coords></p>
expect: { shows: "(2,3)|(2,2+1)|(3,4)|(5,6)|(4,5)" }
```

```yaml case
name: an extend and a copy are the same coordinates, with their own display, and an extend of a point is its coordinates
principle: [REFERENCES-2.4, COPIES-1.1]
doenetML: <setup><coords name="c">(1.234,2)</coords><point name="P">(3,4)</point></setup><p>$c|<coords extend="$c" displayDecimals="1"/>|<coords copy="$c"/>|<math extend="$c"/>|<coords extend="$P"/></p>
expect: { shows: "(1.23,2)|(1.2,2)|(1.23,2)|(1.23,2)|(3,4)" }
```

```yaml case
name: an extend and a copy read the content with their own simplify
principle: [REFERENCES-2.4, COPIES-1.1]
doenetML: <p><coords name="c" simplify>(1,2)+(3,4)</coords>|<coords extend="$c" simplify="none"/>|<coords copy="$c" simplify="none"/></p>
expect: { shows: "(4,6)|(1,2)+(3,4)|(1,2)+(3,4)" }
```

```yaml case
name: a text made from it is an error, as an extend or a copy
principle: [REFERENCES-2.2, COPIES-2.2]
doenetML: <setup><coords name="c">(2,3)</coords></setup><p><text extend="$c"/>|<text copy="$c"/></p>
expect: { shows: "⟦⟧|⟦⟧", diagnostics: [{ level: error, marks: '<text extend="$c"/>' }, { level: error, marks: '<text copy="$c"/>' }] }
expectedFailures:
    cells:
        ref: "#5747"
        reason: "the coordinates as a text, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<text extend=\"$c\"/>"'
            - 'after the load: no error at "<text copy=\"$c\"/>"'
```

```yaml case
name: a number, a boolean or an angle made from it is an error
principle: REFERENCES-2.2
doenetML: <setup><coords name="c">(2,3)</coords></setup><p><number extend="$c"/>|<boolean extend="$c"/>|<angle extend="$c"/></p>
expect:
    shows: "⟦⟧|⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: <number extend="$c"/> }
        - { level: error, marks: <boolean extend="$c"/> }
        - { level: error, marks: <angle extend="$c"/> }
```

```yaml case
name: a coordinate that names nothing is a blank, with an error at the reference
principle: [DIAGNOSTICS-2.7, VALUES-1.2]
doenetML: <p><coords>($nothing,2)</coords></p>
expect: { shows: "(＿,2)⟦⟧", diagnostics: [{ level: error, marks: $nothing }] }
```

```yaml case
name: a coordinate past the last, or of what isn't coordinates, is an error
principle: NAMES-1.3
doenetML: <setup><coords name="c">(2,3)</coords><coords name="d">5</coords><coords name="e">x</coords></setup><p>$c.z|$c[3]|$d.x|$d[1]|$e.x</p>
expect:
    shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: $c.z }
        - { level: error, marks: "$c[3]" }
        - { level: error, marks: $d.x }
        - { level: error, marks: "$d[1]" }
        - { level: error, marks: $e.x }
expectedFailures:
    js:
        ref: "#3241, #2674"
        reason: "a blank, or the value itself, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$c.z"'
            - 'after the load: no error at "$c[3]"'
            - 'after the load: no error at "$d.x"'
            - 'after the load: no error at "$d[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$d[1]"'
            - 'after the load: no error at "$e.x"'
```

```yaml case
name: a comma outside brackets is an error at the coords
principle: LISTS-1.7
doenetML: <p><coords>2,3</coords></p>
expect: { shows: "⟦⟧", diagnostics: [{ level: error, marks: '<coords>2,3</coords>' }] }
expectedFailures:
    js:
        ref: "#5757"
        reason: "the two values, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<coords>2,3</coords>"'
    cells:
        ref: "#5757"
        reason: "the two values, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<coords>2,3</coords>"'
```

### coords.use: a coords is a location, or a vector, where one is read

**Statement.** Where a point is read, such as in a `<point>`, in its `coords`, in a `<line>`'s `through` or a `<circle>`'s `center`, a
reference to a coords is the point there, and in a `<vector>` it is the displacement. One value, such as `5`, is a point of one dimension (point.coordinates). A change to the
coords changes each of these, and a drag of a point that reads it changes the coords.

```yaml case
name: a point, a line, a circle and a vector read it
doenetML: |
    <setup><coords name="c">(2,4)</coords></setup>
    <graph><point name="P">$c</point><point name="Q" coords="$c"/><line name="l" through="(0,0) $c"/><circle name="o" center="$c"/><vector name="v">$c</vector></graph>
    <p name="p">$P $Q $o.center $l.slope $v.displacement</p>
expect: { showsOf: [{ name: p, shows: "(2,4) (2,4) (2,4) 2 (2,4)" }] }
```

```yaml case
name: coordinates written as an expression are read as the tuple they come to
principle: REFERENCES-2.2
doenetML: |
    <setup><coords name="c">(1,2)+(3,4)</coords></setup>
    <graph><point name="P">$c</point><circle name="o" center="$c"/><lineSegment name="s" endpoints="$c (0,0)"/><vector name="v">$c</vector></graph>
    <p name="p">$P|$o.center|$s.endpoints|$v.displacement</p>
expect: { showsOf: [{ name: p, shows: "(4,6)|(4,6)|(4,6), (0,0)|(4,6)" }] }
expectedFailures:
    cells:
        ref: "#5745"
        reason: "the point is wrong, and the vector a blank"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a segment, a polygon and a vector's tail read it
doenetML: |
    <setup><coords name="c">(2,4)</coords></setup>
    <graph><lineSegment name="s" endpoints="$c (0,0)"/><polygon name="g" vertices="$c (0,0) (1,3)"/><vector name="v" tail="$c" head="(3,6)"/></graph>
    <p name="p">$s.endpoints|$g.vertices|$v.displacement</p>
expect: { showsOf: [{ name: p, shows: "(2,4), (0,0)|(2,4), (0,0), (1,3)|(1,2)" }] }
```

```yaml case
name: three coordinates are a point, a vector and a point of a line of three dimensions
doenetML: |
    <setup><coords name="c">(2,4,6)</coords><point name="P">$c</point><vector name="v">$c</vector><line name="l" through="(0,0,0) $c"/></setup>
    <p>$P $P.z|$v.displacement|$l.points</p>
expect: { shows: "(2,4,6) 6|(2,4,6)|(0,0,0), (2,4,6)" }
```

```yaml case
name: one value is a point of one dimension
doenetML: <setup><coords name="c">5</coords></setup><p>$c|<point>$c</point></p>
expect: { shows: "5|5" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "an error: a point has two coordinates"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-arity-mismatch at "<point>$c</point>"'
```

```yaml case
name: a drag of a point that reads it changes it, and what else reads it
doenetML: |
    <setup><coords name="d">(5,6)</coords></setup><graph><point name="Q">$d</point><point name="R">$d</point></graph><p name="p">$d $Q $R</p>
expect: { showsOf: [{ name: p, shows: "(5,6) (5,6) (5,6)" }] }
steps:
    - { do: drag, name: Q, to: [1, 2], expect: { showsOf: [{ name: p, shows: "(1,2) (1,2) (1,2)" }] } }
```

```yaml case
name: a coordinate from a slider moves the point, and an input bound to a coordinate changes it
doenetML: |
    <slider name="a" from="0" to="10" initialValue="1"/><setup><coords name="c">($a,2)</coords><coords name="d">(5,6)</coords></setup><mathInput name="x" bindValueTo="$d.x"/>
    <graph><point name="P">$c</point><point name="Q">$d</point></graph><p name="p">$c $P|$d $Q</p>
expect: { showsOf: [{ name: p, shows: "(1,2) (1,2)|(5,6) (5,6)" }] }
steps:
    - { do: slide, name: a, to: 3, expect: { showsOf: [{ name: p, shows: "(3,2) (3,2)|(5,6) (5,6)" }] } }
    - { do: typeMath, name: x, value: "7", expect: { showsOf: [{ name: p, shows: "(3,2) (3,2)|(7,6) (7,6)" }] } }
```

## Open items

- **`$c.x` of a sum that isn't simplified.** The cores differ, and no case checks it: of `(1,2)+(3,4)` it is the whole sum on
  the JavaScript core and a blank on the cells core.
- **A `<math>` that extends a coords, with a `simplify` of its own.** The JavaScript core reads the content again, so with
  `simplify="none"` it is `(1,2)+(3,4)`; the cells core takes the value, `(4,6)`.
