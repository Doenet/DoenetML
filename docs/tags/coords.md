# `<coords>`

What a `<coords>` is: a math whose expression is coordinates. This is a tag spec ([README](README.md)): each statement
has an id from what it says, and under it the cases that check it, run on the JavaScript core and the cells
core.

A coords is a `<math>` in what it holds and shows, so what [`math.md`](math.md) states of a math's content, attributes and
display holds of it. What the principles state: `$c[1]` is its first coordinate (NAMES-1.3), an extend of it as a
number or an angle is an error, and a reference beside others in it that names nothing is an error at that reference.

### coords.value: a coords is a math of coordinates

**Statement.** A coords holds the expression written in it, shows it as a math does, and has its coordinates as `x`, `y`,
`z` and `[1]`, `[2]`, …, and how many there are as `numDimensions`. Simplified, coordinates add and multiply as
a vector's: `(1,2)+(3,4)` is `(4,6)`. An expression that isn't coordinates, such as `x`, is held as it is, with no error,
and an empty one is a blank.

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

### coords.use: a coords is a location, or a vector, where one is read

**Statement.** Where a point is read, such as in a `<point>`, in its `coords`, in a `<line>`'s `through` or a `<circle>`'s `center`, a
reference to a coords is the point there, and in a `<vector>` it is the displacement. What changes a coordinate of the
coords changes them all.

```yaml case
name: a point, a line, a circle and a vector read it
doenetML: |
    <setup><coords name="c">(2,4)</coords></setup>
    <graph><point name="P">$c</point><point name="Q" coords="$c"/><line name="l" through="(0,0) $c"/><circle name="o" center="$c"/><vector name="v">$c</vector></graph>
    <p name="p">$P $Q $o.center $l.slope $v.displacement</p>
expect: { showsOf: [{ name: p, shows: "(2,4) (2,4) (2,4) 2 (2,4)" }] }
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
