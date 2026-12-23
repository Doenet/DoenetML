# `<mean>`

What a `<mean>` makes: the mean of its items' values. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript
core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't use, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); a blank item is held as a part of a math result (`1 + ＿`), and makes a
number result a blank (VALUES-2.3).

## The value

### mean.value: the sum of the items divided by how many there are

**Statement.** A mean is the sum of its items' values divided by the number of items. Numbers give a
number, shown with the default rounding of a number; items with no numerical value give an
expression (`x y` is `(x + y)/2`), and a blank stays in it. No items is a blank: a warning at the mean when the DoenetML shows it has no items, and an
info when a value leaves it none for now (DIAGNOSTICS-2.2).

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

```yaml case
name: a reference to a list is its entries
doenetML: <list name="l" type="number">4 1 3 2</list><p><mean>$l</mean></p>
expect: { shows: "4, 1, 3, 2 2.5" }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a blank, with a warning
doenetML: <p>a<mean/>b</p>
expect:
    shows: "a＿b"
    diagnostics:
        - { level: warning, marks: <mean/> }
expectedFailures:
    js:
        ref: "#4235"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<mean/>"'
    cells:
        ref: "#4235"
        reason: "NaN, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<mean/>"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items for now, from a value, is a blank, with an info
doenetML: <mathInput name="n" prefill="2"/><p><mean><sequence length="$n"/></mean></p>
expect: { shows: "[2] 1.5" }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] ＿"
          diagnostics:
              - { level: info, marks: <mean><sequence length="$n"/></mean> }
expectedFailures:
    js:
        ref: "#4235"
        reason: "no info"
        fails:
            - 'after step 1 (typeMath): no info at "<mean><sequence length=\"$n\"/></mean>"'
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop, so the info can't be seen (#4235)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<mean><sequence length=\"$n\"/></mean>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<mean><sequence length=\"$n\"/></mean>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<mean><sequence length=\"$n\"/></mean>"'
```
