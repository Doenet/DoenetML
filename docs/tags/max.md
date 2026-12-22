# `<max>`

What a `<max>` makes: the largest of its items' values. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript
core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't compare, an error at load at the tag
(LISTS-2.5); a blank is kept as a part of an expression (VALUES-2.3).

## The value

### max.value: the largest of the items, or an expression when one has no numerical value

**Statement.** A max of numbers is the largest of them. When an item has no numerical value, it is
an expression, `max(…)` of the items as written.

```yaml case
name: the largest of numbers
doenetML: <p><max>3 1 2</max> <max>-1 5</max></p>
expect: { shows: "3 5" }
```

```yaml case
name: an item with no numerical value gives an expression
doenetML: <p><max>x 1</max></p>
expect: { shows: "\\operatorname{max}( x, 1 )" }
```

```yaml case
name: it follows its items
doenetML: <mathInput name="mi" prefill="2"/><p><max>3 $mi</max></p>
expect: { shows: "[2] 3" }
steps:
    - do: typeMath
      name: mi
      value: "9"
      expect: { shows: "[9] 9" }
```
