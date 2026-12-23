# `<sortIndices>`

What a `<sortIndices>` makes: the positions of its items, listed in the order a `<sort>` would put
the items, so that `$l[$si[1]]` is the smallest entry of `l`. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What a sortIndices shares with every list is the principles':

- **Its items** are found as a `<sort>`'s are, with one type decided at load; items of two types
  with no `type` written, or a wrapper of several, are an error at the tag, and a `type` written
  converts an item of another value type, as on a `<list>` (LISTS-2.5). A word needs `type="text"`
  (TYPES-2.6).
- **Its result** is a list of numbers: it shows separated by commas, `$si[2]` is its second entry,
  and `numItems` is its own (LISTS-1.1, LISTS-1.2, LISTS-1.3).
- **A hidden item** isn't drawn but still counts (LISTS-1.5).

## The positions

### sortIndices.positions: the positions of the items, in the order a sort puts them

**Statement.** A sortIndices lists the position, counted from 1 in the order written, of each of
its items, in the order a `<sort>` of the same items, with the same `type`, `sortByProp`,
`sortByComponent` and `sortVectorsBy`, would put them (`sort.ascending`, `sort.objects`), with the
same diagnostic for a `sortByProp` the items don't have. Items that compare equal keep the order
they were written in, so their positions are in ascending order. No items gives an empty list, which
shows nothing; one item gives `1`. Its entries are numbers,
which an index, an attribute or a math reads, so it orders one list by another:
`$names[$si[1]]` is the name that goes with the smallest value.

```yaml case
name: the positions of the items in the order a sort puts them
doenetML: <p><sortIndices name="si">30 10 20</sortIndices></p>
expect:
    shows: "2, 3, 1"
    references:
        - { ref: "$si[1]", value: 2 }
        - { ref: $si.numItems, value: 3 }
expectedFailures:
    cells:
        ref: "#3852"
        reason: "numItems of a sortIndices is a blank"
        fails:
            - "after the load: $si.numItems is"
```

```yaml case
name: equal items keep the order written, no items gives none, and one item gives 1
doenetML: <p>a<sortIndices>2 1 2 1</sortIndices>b</p><p>c<sortIndices>5</sortIndices>d</p><p>e<sortIndices/>f</p>
expect: { shows: "a2, 4, 1, 3b c1d ef" }
```

```yaml case
principle: LISTS-2.5
name: a blank goes last, and a hidden item still counts
doenetML: <p><sortIndices><number>3</number><math/><number>1</number></sortIndices></p><p><sortIndices><number hide>3</number><number>1</number><number>2</number></sortIndices></p>
expect: { shows: "3, 1, 2 2, 3, 1" }
```

```yaml case
name: texts, booleans and maths with no numerical value are ordered as a sort orders them
doenetML: <setup><list type="text" name="tl">pear ba ab</list></setup><p><sortIndices type="text">b a C</sortIndices></p><p><sortIndices><boolean>true</boolean><boolean>false</boolean></sortIndices></p><p><sortIndices>b 10 a</sortIndices></p><p><sortIndices>$tl</sortIndices></p>
expect: { shows: "3, 2, 1 2, 1 2, 3, 1 3, 2, 1" }
```

```yaml case
name: points are ordered by a coordinate, or by sortByProp
doenetML: |
    <p><sortIndices><point>(3,0)</point><point>(1,2)</point></sortIndices></p>
    <p><sortIndices sortByComponent="2"><point>(1,3)</point><point>(2,1)</point></sortIndices></p>
    <p><sortIndices sortByProp="y"><point>(1,3)</point><point>(2,1)</point></sortIndices></p>
expect: { shows: "2, 1 2, 1 2, 1" }
```

```yaml case
name: an entry orders one list by another, read by an index, a number and an attribute
doenetML: |
    <list type="text" name="names">Cal Ann Bob</list>
    <list type="number" name="v">30 10 20</list>
    <setup><sortIndices name="si">$v</sortIndices><number name="i">2</number></setup>
    <p>$names[$si[1]] $names[$si[$i]]</p>
    <p><number>$si[3]*2</number></p>
    <p><sequence length="$si[3]"/></p>
expect: { shows: "Cal, Ann, Bob 30, 10, 20 Ann Bob 2 1" }
```

```yaml case
principle: LISTS-2.5
name: several lists and loose values are its items together
doenetML: <list name="a">5 1</list><list name="b">3</list><p><sortIndices>$a $b 2</sortIndices></p>
expect: { shows: "5, 1 3 2, 4, 3, 1" }
expectedFailures:
    js:
        ref: "#2569"
        reason: "lists beside a loose value are read as one math: blanks, with w0203 at each list"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0203 at "$a"'
            - 'after the load: unexpected warning doenet-w0203 at "$b"'
```

```yaml case
principle: LISTS-2.5
name: the values a repeat makes are its items
doenetML: <p><sortIndices><repeatForSequence length="3" valueName="v"><number>4-$v</number></repeatForSequence></sortIndices></p>
expect: { shows: "3, 2, 1" }
expectedFailures:
    cells:
        ref: "#4176"
        reason: "a repeat among the items is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<sortIndices><repeatForSequence length=\"3\" valueName=\"v\"><number>4-$v</number></repeatForSequence></sortIndices>"'
```

```yaml case
principle: LISTS-2.5
name: items of two types are an error at the sortIndices
doenetML: <sortIndices><number>3</number><text>a</text></sortIndices><p>c</p>
expect:
    shows: "⟦e0076⟧ c"
    diagnostics:
        - level: error
          marks: <sortIndices><number>3</number><text>a</text></sortIndices>
expectedFailures:
    cells:
        ref: "#4177"
        reason: "no error: the number and the text are both ordered"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sortIndices><number>3</number><text>a</text></sortIndices>"'
```

```yaml case
principle: LISTS-2.5
name: "a group of several is one item, which can't be ordered: an error at the sortIndices"
doenetML: <sortIndices><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></sortIndices><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <sortIndices><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></sortIndices> }
```

## As the document runs

### sortIndices.follows: the positions follow a change to an item, and to how many items there are

**Statement.** When an item's value changes, or the items are more or fewer, the positions are
worked out again.

```yaml case
name: the positions follow a change to an item
doenetML: <mathInput name="mi" prefill="5"/><p><sortIndices>3 $mi 1</sortIndices></p>
expect: { shows: "[5] 3, 1, 2" }
steps:
    - do: typeMath
      name: mi
      value: "0"
      expect: { shows: "[0] 2, 3, 1" }
```

```yaml case
name: the positions follow how many items there are
doenetML: <mathInput name="n" prefill="2"/><p><sortIndices><sequence length="$n" from="9" step="-1"/></sortIndices></p>
expect: { shows: "[2] 2, 1" }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 4, 3, 2, 1" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] 2, 1" }
expectedFailures:
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<sortIndices><sequence length=\"$n\" from=\"9\" step=\"-1\"/></sortIndices>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<sortIndices><sequence length=\"$n\" from=\"9\" step=\"-1\"/></sortIndices>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<sortIndices><sequence length=\"$n\" from=\"9\" step=\"-1\"/></sortIndices>"'
```
