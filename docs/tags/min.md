# `<min>`

What a `<min>` makes: the smallest of its items' values. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript
core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't compare, an error at load at the tag
(LISTS-2.5); a blank is kept as a part of an expression (VALUES-2.3).

## The value

### min.value: the smallest of the items, or an expression when one has no numerical value

**Statement.** A min of numbers is the smallest of them. When an item has no numerical value, it is
an expression, `min(…)` of the items as written.

```yaml case
name: the smallest of numbers
doenetML: <p><min>3 1 2</min> <min>-1 5</min></p>
expect: { shows: "1 -1" }
```

```yaml case
name: an item with no numerical value gives an expression
doenetML: <p><min>x 1</min></p>
expect: { shows: "\\operatorname{min}( x, 1 )" }
```

```yaml case
name: it follows its items
doenetML: <mathInput name="mi" prefill="2"/><p><min>3 $mi</min></p>
expect: { shows: "[2] 2" }
steps:
    - do: typeMath
      name: mi
      value: "9"
      expect: { shows: "[9] 3" }
```
