# `<tally>`

What a `<tally>` makes: how many of its items are equal to each category, a list of numbers, with
the categories found from the items or declared in `categories`. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles':

- **Its items** are found as a `<list>`'s are, with one type decided at load, and compare as
  LISTS-2.5 says: by value where both have one, else by their text; a blank equals nothing. Items of
  two types are an error at the tally (LISTS-2.5). Plain text is maths unless `type` says otherwise
  (TYPES-2.6).
- **Its result** is a list of numbers: `$t[2]` is the second count, and `numItems` is its own.
  `$t.categories` is the list of its categories, a property of the tally as a whole (LISTS-1.3,
  LISTS-2.3).

## The counts

### tally.counts: one count for each distinct value, in the order a sort puts them

**Statement.** Without `categories`, the categories are the distinct values among the items, in
the order a `<sort>` of them would put them (`sort.ascending`), and the tally gives, for each, how
many items are equal to it. A blank equals nothing, so it is no category and isn't counted
(LISTS-2.5). No items gives no counts.

```yaml case
name: a count for each distinct value, in ascending order
doenetML: <p><tally name="t">1 3 1 2 3 1</tally></p>
expect:
    shows: "3, 1, 2"
    references:
        - { ref: "$t[1]", value: 3 }
        - { ref: "$t.categories[3]", value: 3 }
```

```yaml case
name: the categories are in the order a sort puts them
doenetML: <setup><tally name="t">x 1 x ∞</tally></setup><p>$t</p><p>$t.categories[1] $t.categories[2] $t.categories[3]</p>
expect: { shows: "1, 1, 2 1 \\infty x" }
expectedFailures:
    cells:
        ref: "#4180"
        reason: "the categories are in another order: 1, x, \u221e"
        fails:
            - "after the load: shows"
```

```yaml case
principle: TYPES-2.6
name: plain text is maths, equal and ordered by value
doenetML: <setup><tally name="t">10 2 2/2 1 10</tally></setup><p>$t</p>
expect:
    shows: "2, 1, 2"
    references:
        - { ref: "$t.categories[2]", value: 2 }
        - { ref: "$t.categories[3]", value: 10 }
```

```yaml case
name: booleans and texts
doenetML: <p><tally><boolean>true</boolean><boolean>false</boolean><boolean>true</boolean></tally></p><p><tally type="text">b a b</tally></p>
expect: { shows: "1, 2 1, 2" }
```

```yaml case
principle: LISTS-2.5
name: a blank is no category and isn't counted
doenetML: <p><tally><number>1</number><math/><number>1</number></tally></p>
expect: { shows: "2" }
expectedFailures:
    cells:
        ref: "#4180"
        reason: "a blank is counted, as a category of its own"
        fails:
            - "after the load: shows"
```

```yaml case
name: no items gives no counts
doenetML: <p>a<tally/>b</p>
expect: { shows: "ab" }
```

```yaml case
name: the counts are numbers, read by an index and a sum
doenetML: <setup><tally name="t">1 1 2</tally></setup><p>$t[1] <sum>$t</sum></p>
expect: { shows: "2 3" }
expectedFailures:
    cells:
        ref: "#4180"
        reason: "the tally's value has a third entry, a blank, so its sum is NaN"
        fails:
            - "after the load: shows"
```

```yaml case
principle: LISTS-2.5
name: "a group of several is one item, which can't be compared: an error at the tally"
doenetML: <tally><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></tally><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <tally><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></tally> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<tally><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></tally>"'
```

```yaml case
principle: LISTS-2.5
name: values written beside a component, and a sequence, are items too
doenetML: <p><tally><number>2</number> 1 2</tally> <tally><sequence length="3"/></tally></p>
expect: { shows: "1, 2 1, 1, 1" }
expectedFailures:
    js:
        ref: "#4182"
        reason: "text beside a component is ignored, with w0015"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0015 at "<tally><number>2</number> 1 2</tally>"'
```

### tally.categories: `categories` names the categories, in its order

**Statement.** With `categories`, the tally gives, for each category in the order written, how many
items are equal to it, `0` for one no item equals. A category named twice is counted in each of its
places, the same, and is a warning at the tally. An item equal to no category isn't counted, and
is an info at the tally (DIAGNOSTICS-2.2). `categories=""`, an empty list, could only give an
empty tally, so it is an invalid value: an error at the attribute, and the tally counts as if
`categories` weren't written, with an error box after it (DIAGNOSTICS-2.8). The categories are read
as the items' type:
`categories="1/2 2"` counts `0.5` as `1/2`.

```yaml case
name: a count for each category written, in its order
doenetML: <p><tally categories="1 2 4">2 1 2</tally> <tally categories="false true"><boolean>true</boolean></tally> <tally categories="1/2 2">0.5 2 0.5</tally></p>
expect: { shows: "1, 2, 0 0, 1 2, 1" }
```

```yaml case
name: the categories read back in the order written, as the items' type
doenetML: |
    <setup><tally name="n" categories="4 3 2 1">1 4 1 2 2 2 4</tally><tally name="b" categories="true false"><boolean>true</boolean><boolean>false</boolean><boolean>true</boolean></tally><tally name="m" categories="x y">x y x</tally><tally name="w" type="text" categories="NaN fig"><text>NaN</text><text>fig</text></tally></setup>
    <p>$n | $n.categories[1] $n.categories[4]</p><p>$b | $b.categories[1] $b.categories[2]</p><p>$m | $m.categories[1] $m.categories[2]</p><p>$w | $w.categories[1] $w.categories[2]</p>
expect: { shows: "2, 0, 3, 2 | 4 1 2, 1 | true false 2, 1 | x y 1, 1 | NaN fig" }
```

```yaml case
name: an item equal to no category isn't counted, with an info
doenetML: <p><tally categories="1 2">1 3 1</tally></p>
expect:
    shows: "2, 0"
    diagnostics:
        - { level: info, marks: <tally categories="1 2">1 3 1</tally> }
expectedFailures:
    cells:
        ref: "#4180"
        reason: "no info"
        fails:
            - 'after the load: no info at "<tally categories=\"1 2\">1 3 1</tally>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: an empty categories is an error at it, and the tally counts as if it weren't written
doenetML: <p><tally categories="">1 2 1</tally></p>
expect:
    shows: "2, 1 ⟦⟧"
    diagnostics:
        - { level: error, marks: categories="" }
expectedFailures:
    js:
        ref: "#4184"
        reason: "no counts, with info i0050, and no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "categories=\"\""'
            - 'after the load: unexpected info doenet-i0050 at "<tally categories=\"\">1 2 1</tally>"'
    cells:
        ref: "#4216"
        reason: "the counts are right, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "categories=\"\""'
```

```yaml case
name: a category named twice counts in each place, with a warning
doenetML: <p><tally categories="1 1 2">1 2 1</tally></p>
expect:
    shows: "2, 2, 1"
    diagnostics:
        - { level: warning, marks: <tally categories="1 1 2">1 2 1</tally> }
```

## As the document runs

### tally.follows: the counts follow the items

**Statement.** When an item changes, or the items are more or fewer, the categories found from the
items and their counts change with them; declared categories stay, with their counts changing.

```yaml case
name: the counts and categories follow a change to an item
doenetML: <mathInput name="mi" prefill="1"/><p><tally>1 $mi 2</tally> <tally categories="1 2 3">1 $mi</tally></p>
expect: { shows: "[1] 2, 1 2, 0, 0" }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[2] 1, 2 1, 1, 0" }
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "[3] 1, 1, 1 1, 0, 1" }
```

```yaml case
name: a category no item equals any more is dropped, with its count, and comes back
doenetML: <mathInput name="mi" prefill="3"/><p><tally>1 2 $mi</tally></p>
expect: { shows: "[3] 1, 1, 1" }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[2] 1, 2" }
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "[3] 1, 1, 1" }
```

```yaml case
name: the counts follow how many items there are
doenetML: <mathInput name="n" prefill="2"/><p><tally><sequence length="$n"/><number>1</number></tally></p>
expect: { shows: "[2] 2, 1" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] 2, 1, 1" }
expectedFailures:
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<tally><sequence length=\"$n\"/><number>1</number></tally>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<tally><sequence length=\"$n\"/><number>1</number></tally>"'
```

