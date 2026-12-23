# `<cumulativeSum>`

What a `<cumulativeSum>` makes: the running totals of its items, a list as long as its items. This
is a tag spec ([README](README.md)): each statement has an id from what it says, and under it the
cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't add, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); its result is a list, which an index reads and whose `numItems` is its own (LISTS-1.2,
LISTS-1.3); a blank item is held as a part of a math result (`1 + ＿`), and makes a
number result a blank (VALUES-2.3).

## The totals

### cumulativeSum.totals: the k-th entry is the sum of the first k items

**Statement.** A cumulativeSum has one entry for each item, the k-th the sum of the first k items:
`1 2 3` gives `1, 3, 6`. Items with no numerical value give expressions (`x 1` gives `x, x + 1`),
and a blank item stays in every total after it. No items gives no entries.

```yaml case
name: the running totals of the items
doenetML: <p><cumulativeSum name="c">1 2 3</cumulativeSum></p>
expect:
    shows: "1, 3, 6"
    references:
        - { ref: "$c[2]", value: 3 }
        - { ref: $c.numItems, value: 3 }
expectedFailures:
    cells:
        ref: "#3852"
        reason: "numItems of a cumulativeSum is a blank"
        fails:
            - "after the load: $c.numItems is"
```

```yaml case
name: a reference to a list is its entries
doenetML: <list name="l">30 45 12</list><p><cumulativeSum name="c">$l 3</cumulativeSum> $c[3]</p>
expect: { shows: "30, 45, 12 30, 75, 87, 90 87" }
```

```yaml case
name: items with no numerical value give expressions, and a blank stays in every total after it
doenetML: <p><cumulativeSum>x 1</cumulativeSum></p><p><cumulativeSum><number>1</number><math/><number>2</number></cumulativeSum></p>
expect: { shows: "x, x + 1 1, 1 + ＿, 1 + ＿ + 2" }
```

```yaml case
name: no items gives no entries
doenetML: <p>a<cumulativeSum/>b</p>
expect: { shows: "ab" }
```

## As the document runs

### cumulativeSum.follows: the totals follow the items and how many there are

**Statement.** When an item changes, or the items are more or fewer, the totals change with them.

```yaml case
name: the totals follow a change to an item
doenetML: <mathInput name="mi" prefill="2"/><p><cumulativeSum>1 $mi 3</cumulativeSum></p>
expect: { shows: "[2] 1, 3, 6" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 1, 6, 9" }
```

```yaml case
name: the totals follow how many items there are
doenetML: <mathInput name="n" prefill="3"/><p><cumulativeSum><sequence length="$n"/></cumulativeSum></p>
expect: { shows: "[3] 1, 3, 6" }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 1, 3, 6, 10" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] 1, 3" }
expectedFailures:
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<cumulativeSum><sequence length=\"$n\"/></cumulativeSum>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum><sequence length=\"$n\"/></cumulativeSum>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum><sequence length=\"$n\"/></cumulativeSum>"'
```
