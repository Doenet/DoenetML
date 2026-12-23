# `<tally>`

What a `<tally>` makes: how many of its items are equal to each category, a list of numbers, with
the categories found from the items or declared in `categories`. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles':

- **Its items** are found as a `<list>`'s are, with one type decided at load, and compare as
  LISTS-2.5 says: by value where both have one, else by their text; a blank equals nothing. Items of
  two types are an error at the tally, unless `type` is written, which converts them as on a
  `<list>` (LISTS-2.5). Plain text is maths unless `type` says otherwise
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
name: the categories found read back as the items' type
doenetML: <p><tally name="b"><boolean>true</boolean><boolean>false</boolean><boolean>true</boolean></tally> $b.categories[1] $b.categories[2]</p><p><tally name="w" type="text">b a b</tally> $w.categories[1] $w.categories[2]</p>
expect: { shows: "1, 2 false true 1, 2 a b" }
expectedFailures:
    cells:
        ref: "#4344"
        reason: "the boolean categories read back as 0 and 1"
        fails:
            - "after the load: shows"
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
principle: LISTS-2.5
name: a number with no value is NaN, not a blank, and the NaNs are one category, after the numbers
doenetML: <setup><tally name="t"><number>x</number><number>y</number><number>1</number></tally></setup><p>$t | $t.categories[1] $t.categories[2]</p>
expect: { shows: "1, 2 | 1 NaN" }
expectedFailures:
    js:
        ref: "#4341"
        reason: "the numbers with no value are left out: 1 | 1 \uff3f"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4342"
        reason: "the numbers with no value are left out: 1 | 1 \uff3f"
        fails:
            - "after the load: shows"
```

```yaml case
name: no items gives no counts
doenetML: <p>a<tally/>b</p><list type="number" name="none"/><p>c<tally>$none</tally>d</p>
expect: { shows: "ab cd" }
```

```yaml case
name: the counts are numbers, read by an index, a sum and a max
doenetML: <setup><tally name="t">1 1 2</tally></setup><p>$t[1] <sum>$t</sum> <max>$t</max></p>
expect: { shows: "2 3 2" }
expectedFailures:
    cells:
        ref: "#4180"
        reason: "the tally's value has a third entry, a blank, so its sum and max are NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: a count is a number, so it can be an index into another list
doenetML: <setup><tally name="t">1 1 2</tally><list type="text" name="n">Ann Bob Cal</list></setup><p>$n[$t[1]] $n[$t[2]]</p>
expect: { shows: "Bob Ann" }
```

```yaml case
principle: LISTS-2.5
name: "a group of several is one item, which can't be compared: an error at the tally"
doenetML: <tally><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></tally><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - {
              level: error,
              marks: <tally><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></tally>,
          }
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
name: a written type makes a number beside a text a text, as on a list
doenetML: <tally type="text"><number>1</number><text>a</text></tally><p>c</p>
expect:
    shows: "1, 1 c"
    diagnostics: []
expectedFailures:
    js:
        ref: "#4391"
        reason: "e0076 at the tally"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0076 at "<tally type=\"text\"><number>1</number><text>a</text></tally>"'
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

```yaml case
principle: TYPES-2.6
name: the categories found are in the order a sort gives, counted by value, and read back as the items' type, through a reload
doenetML: |
    <setup><tally name="t1">10 9 x 9</tally><tally name="t2">2x 2*x 2x</tally><tally name="t3" type="text">apple fig apple</tally><tally name="t4">(1,2) (1,2) (3,4)</tally><tally name="u1">1 10 2 1</tally><tally name="u2"><math>1/2</math><math>x</math></tally><tally name="u3"><number>1</number><math>x</math></tally><tally name="u4"><number>2</number><number>1</number></tally><tally name="u5" type="text">b a</tally></setup>
    <p>$t1.categories: $t1 | $t2.categories: $t2 | $t3.categories: $t3 | $t4.categories: $t4</p>
    <p>$u1.categories | <sort>$u1.categories</sort> | $u2.categories | $u3.categories | $u4.categories | $u5.categories</p>
expect: { shows: "9, 10, x: 2, 1, 1 | 2 x: 3 | apple, fig: 2, 1 | (1, 2), (3, 4): 2, 1 1, 2, 10 | 1, 2, 10 | \\frac{1}{2}, x | 1, x | 1, 2 | a, b" }
steps:
    - { do: reload, expect: { shows: "9, 10, x: 2, 1, 1 | 2 x: 3 | apple, fig: 2, 1 | (1, 2), (3, 4): 2, 1 1, 2, 10 | 1, 2, 10 | \\frac{1}{2}, x | 1, x | 1, 2 | a, b" } }
expectedFailures:
    cells:
        ref: "#4180, #4538"
        reason: "the categories are in another order, and a sort of a tally's categories is an arity error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<sort>$u1.categories</sort>": prop ''args'' of '
            - "after step 1 (reload): shows"
            - 'after step 1 (reload): unexpected error cells-arity-mismatch at "<sort>$u1.categories</sort>": prop ''args'' of '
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
expect:
    { shows: "2, 0, 3, 2 | 4 1 2, 1 | true false 2, 1 | x y 1, 1 | NaN fig" }
```

```yaml case
name: a referenced list's items, or a written type, give the type the categories are read as
doenetML: <setup><list type="text" name="f">apple fig apple</list><tally name="t" categories="apple fig">$f</tally><tally name="m" type="math" categories="x y">x y x</tally></setup><p>$t | $t.categories[1] $t.categories[2]</p><p>$m | $m.categories[1] $m.categories[2]</p>
expect: { shows: "2, 1 | apple fig 2, 1 | x y" }
```

```yaml case
principle: NAMES-1.1
name: type written in another case reaches the categories, with a warning, for one release
doenetML: <setup><list type="boolean" name="b">true false true</list><tally name="t1" type="boolean" categories="true false">$b</tally><tally name="t2" Type="boolean" categories="true false">$b</tally><tally name="t3" TYPE="boolean" categories="true false">$b</tally></setup><p>$t1 | $t1.categories[1] $t1.categories[2]</p><p>$t2 | $t2.categories[1] $t2.categories[2]</p><p>$t3 | $t3.categories[1] $t3.categories[2]</p>
expect:
    shows: "2, 1 | true false 2, 1 | true false 2, 1 | true false"
    diagnostics:
        - { level: warning, marks: Type="boolean", code: doenet-w0197 }
        - { level: warning, marks: TYPE="boolean", code: doenet-w0197 }
```

```yaml case
name: the places a searchSorted gives, counted into declared categories
doenetML: <setup><list type="number" name="pop">30 45 12 60</list><cumulativeSum name="cum">$pop</cumulativeSum><list type="number" name="draws">5 40 80 100 20 90 76 3</list><searchSorted name="which" side="left" target="$draws">$cum</searchSorted><tally name="counts" categories="1 2 3 4">$which</tally></setup><p>$which | $counts | <sum>$counts</sum></p>
expect: { shows: "1, 2, 3, 4, 1, 4, 3, 1 | 3, 1, 2, 2 | 8" }
expectedFailures:
    cells:
        ref: "#3005"
        reason: "the searchSorted gives one place only, the first target's: 1 | 1, 0, 0, 0 | 1"
        fails:
            - "after the load: shows"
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
name: a number with no value equals no number category, with an info
doenetML: <p><tally categories="1 2"><number>1</number><number>x</number><number>2</number></tally></p>
expect:
    shows: "1, 1"
    diagnostics:
        - {
              level: info,
              marks: <tally categories="1 2"><number>1</number><number>x</number><number>2</number></tally>,
          }
expectedFailures:
    cells:
        ref: "#4180"
        reason: "no info"
        fails:
            - 'after the load: no info at "<tally categories=\"1 2\"><number>1</number><number>x</number><number>2</number></tally>"'
```

```yaml case
principle: LISTS-2.5
name: a category NaN counts the numbers with no value
doenetML: <p><tally categories="NaN 1"><number>x</number><number>1</number></tally> <tally type="text" categories="NaN 1"><number>x</number><number>1</number></tally></p>
expect: { shows: "1, 1 1, 1" }
expectedFailures:
    js:
        ref: "#4341"
        reason: "the number with no value matches no category: 0, 1, with info i0050"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected info doenet-i0050 at "<tally categories=\"NaN 1\"><number>x</number><number>1</number></tally>"'
            - 'after the load: unexpected info doenet-i0050 at "<tally type=\"text\" categories=\"NaN 1\"><number>x</number><number>1</number></tally>"'
    cells:
        ref: "#4342"
        reason: "the number with no value matches no category: 0, 1"
        fails:
            - "after the load: shows"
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

```yaml case
principle: TYPES-2.6
name: a category written as text is read as the math it is, a math referenced as a category isn't read again from its text, and two categories that are one math are one category named twice, through a reload
doenetML: |
    <setup><math name="c" splitSymbols="false">xy</math></setup>
    <p><tally categories="x+1 2x">x+1 2x 2x</tally> | <tally categories="apple fig">apple fig apple</tally> | <tally categories="(1,2)">(1,2) (3,4) (1,2)</tally> | <tally categories="x+1"><math>x+1</math></tally> | <tally type="text" categories="x+1"><math>x+1</math></tally> | <tally categories="x+1"><text>x+1</text></tally> | <tally categories="(1,2] [1,2)">(1,2] [1,2) (1,2]</tally> | <tally categories="1.00000000000000001x">1.00000000000000001x</tally></p>
    <p><tally categories="$c"><math splitSymbols="false">xy</math><math>xy</math></tally> | <tally categories="$c">xy</tally> | <tally categories="xy $c"><math splitSymbols="false">xy</math><math>xy</math></tally></p>
    <p><tally categories="2x 2*x">2x 2*x</tally> | <tally type="math" categories="2x 2*x">2x 2*x</tally> | <tally type="text" categories="2x 2*x">2x 2*x</tally></p>
expect:
    shows: "1, 2 | 2, 1 | 2 | 1 | 0 | 1 | 2, 1 | 1 1 | 0 | 1, 1 2, 2 | 2, 2 | 1, 1"
    diagnostics:
        - { level: info, marks: '<tally categories="(1,2)">(1,2) (3,4) (1,2)</tally>', code: doenet-i0050 }
        - { level: info, marks: '<tally type="text" categories="x+1"><math>x+1</math></tally>', code: doenet-i0050 }
        - { level: info, marks: '<tally categories="$c"><math splitSymbols="false">xy</math><math>xy</math></tally>', code: doenet-i0050 }
        - { level: info, marks: '<tally categories="$c">xy</tally>', code: doenet-i0050 }
        - { level: warning, marks: '<tally categories="2x 2*x">2x 2*x</tally>', code: doenet-w0142 }
        - { level: warning, marks: '<tally type="math" categories="2x 2*x">2x 2*x</tally>', code: doenet-w0142 }
steps:
    - do: reload
      expect:
          shows: "1, 2 | 2, 1 | 2 | 1 | 0 | 1 | 2, 1 | 1 1 | 0 | 1, 1 2, 2 | 2, 2 | 1, 1"
          diagnostics:
              - { level: info, marks: '<tally categories="(1,2)">(1,2) (3,4) (1,2)</tally>', code: doenet-i0050 }
              - { level: info, marks: '<tally type="text" categories="x+1"><math>x+1</math></tally>', code: doenet-i0050 }
              - { level: info, marks: '<tally categories="$c"><math splitSymbols="false">xy</math><math>xy</math></tally>', code: doenet-i0050 }
              - { level: info, marks: '<tally categories="$c">xy</tally>', code: doenet-i0050 }
              - { level: warning, marks: '<tally categories="2x 2*x">2x 2*x</tally>', code: doenet-w0142 }
              - { level: warning, marks: '<tally type="math" categories="2x 2*x">2x 2*x</tally>', code: doenet-w0142 }
expectedFailures:
    cells:
        ref: "#4180, #4535"
        reason: "categories aren't read as maths (a math referenced, 2x and 2*x), and a tally gives no info or warning"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<tally categories=\"(1,2)\">(1,2) (3,4) (1,2)'
            - 'after the load: no info at "<tally type=\"text\" categories=\"x+1\"><'
            - 'after the load: no info at "<tally categories=\"$c\"><math splitSymbols=\'
            - 'after the load: no info at "<tally categories=\"$c\">xy</tally>"'
            - 'after the load: no warning at "<tally categories=\"2x 2*x\">2x 2*x</tally>"'
            - 'after the load: no warning at "<tally type=\"math\" categories=\"2x 2*x\">'
            - "after step 1 (reload): shows"
            - 'after step 1 (reload): no info at "<tally categories=\"(1,2)\">(1,2) (3,4) (1,2)'
            - 'after step 1 (reload): no info at "<tally type=\"text\" categories=\"x+1\"><'
            - 'after step 1 (reload): no info at "<tally categories=\"$c\"><math splitSymbols=\'
            - 'after step 1 (reload): no info at "<tally categories=\"$c\">xy</tally>"'
            - 'after step 1 (reload): no warning at "<tally categories=\"2x 2*x\">2x 2*x</tally>"'
            - 'after step 1 (reload): no warning at "<tally type=\"math\" categories=\"2x 2*x\">'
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

```yaml case
name: the categories found follow fewer and more items, and declared ones stay with their counts changing
doenetML: <mathInput name="n" prefill="3"/><setup><list name="v" type="number"><repeatForSequence from="1" to="$n" valueName="i"><number>mod($i, 3)</number></repeatForSequence></list><tally name="t">$v</tally></setup><p>$t | $t.categories[1] $t.categories[2] $t.categories[3] | <tally categories="0 1 2">$v</tally></p>
expect: { shows: "[3] 1, 1, 1 | 0 1 2 | 1, 1, 1" }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] 1, 1 | 1 2 ＿ | 0, 1, 1" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1 | 1 ＿ ＿ | 0, 1, 0" }
    - do: typeMath
      name: n
      value: "9"
      expect: { shows: "[9] 3, 3, 3 | 0 1 2 | 3, 3, 3" }
expectedFailures:
    cells:
        ref: "#3822"
        reason: "a repeat in a list is an error, cells-no-default-prop, so the tally has no items"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<list name=\"v\" type=\"number\"><repeatForSequence from=\"1\" to=\"$n\" valueName=\"i\"><number>mod($i, 3)</number></repeatForSequence></list>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<list name=\"v\" type=\"number\"><repeatForSequence from=\"1\" to=\"$n\" valueName=\"i\"><number>mod($i, 3)</number></repeatForSequence></list>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<list name=\"v\" type=\"number\"><repeatForSequence from=\"1\" to=\"$n\" valueName=\"i\"><number>mod($i, 3)</number></repeatForSequence></list>"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<list name=\"v\" type=\"number\"><repeatForSequence from=\"1\" to=\"$n\" valueName=\"i\"><number>mod($i, 3)</number></repeatForSequence></list>"'
```
