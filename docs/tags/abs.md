# `<abs>`

What an `<abs>` makes: the absolute value of its content. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with the other operators on one value is the principles': given a list, it applies
to each entry (LISTS-1.9); a blank is kept as a part of a math (VALUES-2.3); an input bound to it
writes back the value it shows (INTERACTION-2.3). What it is of `-Infinity` is not stated yet (#3501).

## The value

### abs.value: the absolute value, or the expression when it has no numerical value

**Statement.** An abs of a number is its absolute value. A math with no numerical value stays an
expression, shown with the absolute value's bars. An abs with no content is a blank (VALUES-1.2).
One of a blank is `|＿|`: the blank is kept as a part of the math (VALUES-2.3).

```yaml case
name: the absolute value, or an expression
doenetML: <p><abs>-5.3</abs> <abs>-x</abs></p>
expect: { shows: "5.3 |-x|" }
```

```yaml case
principle: VALUES-1.2
name: with no content it is a blank
doenetML: <p>[<abs/>]</p>
expect: { shows: "[＿]" }
expectedFailures:
    js:
        ref: "#5197"
        reason: "shown with the absolute value's bars"
        fails:
            - "after the load: shows"
```

```yaml case
principle: VALUES-2.3
name: of a blank, the blank is kept
doenetML: <p>[<abs><math/></abs>]</p>
expect: { shows: "[|＿|]" }
```

## Writing back

### abs.write-back: asked for a negative value, it writes 0

**Statement.** A change that asks an abs for a negative value writes `0`, the nearest value an abs
can give. Asked for a value of 0 or more, it writes that value, the sign of its content not kept
(INTERACTION-2.3). Asked for an expression with no numerical value, it writes that expression, so that it shows it with the
bars: asked for `x` it shows `|x|`, and asked for `|y|`, `|y|`. It is the same whether its content is a number or an
expression when it is asked, and whether that is written in it or comes from a reference.

```yaml case
principle: INTERACTION-2.3
name: an input bound to an abs given -3 shows 0, then 7
doenetML: <abs name="a1">-9</abs><mathInput bindValueTo="$a1" name="a2"/><math extend="$a2.value" name="a3"/>
expect: { shows: "9[9]9" }
steps:
    - do: typeMath
      name: a2
      value: "-3"
      expect: { shows: "0[0]0" }
    - do: typeMath
      name: a2
      value: "7"
      expect: { shows: "7[7]7" }
```

```yaml case
principle: INTERACTION-2.3
name: a drag that asks for a negative x writes 0
doenetML: <number name="n">3</number><graph><point name="P">(<abs>$n</abs>, 2)</point></graph><p>$n $P</p>
expect: { shows: "3[graph: point]3 ( 3, 2 )" }
steps:
    - do: drag
      name: P
      to: [-4, 2]
      expect: { shows: "0[graph: point]0 ( 0, 2 )" }
    - do: drag
      name: P
      to: [5, 2]
      expect: { shows: "5[graph: point]5 ( 5, 2 )" }
```

```yaml case
principle: INTERACTION-2.3
name: an input bound to an abs takes an expression, shown with the bars, whatever the abs held
doenetML: |
    <setup><math name="m">-3</math><math name="k">x</math><abs name="a">$m</abs><abs name="b">$k</abs><abs name="c">x</abs></setup>
    <mathInput name="i">$a</mathInput><mathInput name="j">$b</mathInput><mathInput name="h">$c</mathInput><p name="p">$a, $m; $b, $k; $c</p>
expect: { showsOf: [{ name: p, shows: "3, -3; |x|, x; |x|" }] }
steps:
    - { do: typeMath, name: i, value: x, expect: { showsOf: [{ name: p, shows: "|x|, x; |x|, x; |x|" }] } }
    - { do: typeMath, name: i, value: "-1", expect: { showsOf: [{ name: p, shows: "0, 0; |x|, x; |x|" }] } }
    - { do: typeMath, name: i, value: "-y", expect: { showsOf: [{ name: p, shows: "|-y|, -y; |x|, x; |x|" }] } }
    - { do: typeMath, name: j, value: "|y|", expect: { showsOf: [{ name: p, shows: "|-y|, -y; |y|, y; |x|" }] } }
    - { do: typeMath, name: j, value: "5", expect: { showsOf: [{ name: p, shows: "|-y|, -y; 5, 5; |x|" }] } }
    - { do: typeMath, name: h, value: "-1", expect: { showsOf: [{ name: p, shows: "|-y|, -y; 5, 5; 0" }] } }
    - { do: typeMath, name: h, value: "z", expect: { showsOf: [{ name: p, shows: "|-y|, -y; 5, 5; |z|" }] } }
expectedFailures:
    cells:
        ref: "#5995, #5994"
        reason: "an expression is refused, or replaces the abs"
        fails:
            - 'after step 1 (typeMath): p shows'
            - 'after step 3 (typeMath): p shows'
            - 'after step 4 (typeMath): p shows'
            - 'after step 5 (typeMath): p shows'
            - 'after step 6 (typeMath): p shows'
            - 'after step 7 (typeMath): p shows'
            - 'unexpected warning cells-request-lands-nowhere'
```
