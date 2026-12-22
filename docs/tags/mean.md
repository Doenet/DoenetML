# `<mean>`

What a `<mean>` makes: the mean of its items' values. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript
core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't use, an error at load at the tag
(LISTS-2.5); a mean with a blank in it holds the blank (VALUES-2.3).

## The value

### mean.value: the sum of the items divided by how many there are

**Statement.** A mean is the sum of its items' values divided by the number of items. Numbers give a
number, shown with the default rounding of a number; items with no numerical value give an
expression (`x y` is `(x + y)/2`), and a blank stays in it.

```yaml case
name: numbers give a number
doenetML: <p><mean>1 2 3 4</mean> <mean><number>2</number> 4</mean> <mean forceNumeric>1 2 2</mean></p>
expect: { shows: "2.5 3 1.67" }
expectedFailures:
    cells:
        ref: "#4233"
        reason: "every digit is shown, not the default rounding"
        fails:
            - "after the load: shows"
```

```yaml case
principle: VALUES-2.3
name: items with no numerical value give an expression, a blank included
doenetML: <p><mean>x y</mean> <mean><math/> 2</mean></p>
expect: { shows: "\\frac{x + y}{2} \\frac{＿ + 2}{2}" }
```

```yaml case
name: the mean follows its items
doenetML: <mathInput name="mi" prefill="2"/><p><mean>1 $mi 3</mean></p>
expect: { shows: "[2] 2" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 3" }
```
