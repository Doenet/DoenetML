# `<abs>`

What an `<abs>` makes: the absolute value of its content. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with the other operators on one value is the principles': given a list, it applies
to each entry (LISTS-1.9); a blank is kept as a part of a math (VALUES-2.3); an input bound to it
writes back the value it shows (INTERACTION-2.3). What it writes back when asked for an
expression with no numerical value is not stated yet, nor what it is of `-Infinity` (#3501).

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
    cells:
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
(INTERACTION-2.3).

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
