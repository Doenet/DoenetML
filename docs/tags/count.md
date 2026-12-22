# `<count>`

What a `<count>` makes: the number of its items, one number. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

Its items are found as a `<list>`'s are (LISTS-2.5): each value written, each entry of a list it
references, each value a sequence or a repeat makes. Unlike the list operators, its result is one
value, a number, which a `<math>`, a `<number>` or an attribute reads.

## The count

### count.items: a count is the number of its items, whatever their type

**Statement.** A count is the number of its items: each value written, and each entry of a list,
sequence, repeat or selection among them. Every item counts, a blank or a hidden one included,
whatever its type: texts and points count as numbers do. No items counts `0`. A `<group>` of several
components, and an iteration of a repeat that makes several, is one item, counted once (LISTS-2.5).

```yaml case
name: the number of items written and of the entries of a list
doenetML: <list name="l">4 5</list><p><count>1 2 3</count> <count>$l</count> <count>$l 6</count></p>
expect: { shows: "4, 5 3 2 3" }
```

```yaml case
principle: LISTS-1.5
name: a blank and a hidden item count
doenetML: <p><count><math/><number>2</number></count> <count><number hide>1</number><number>2</number></count></p>
expect: { shows: "2 2" }
```

```yaml case
name: texts and points count
doenetML: <p><count><text>x</text><text>y</text></count> <count><point>(1,2)</point><point>(3,4)</point></count></p>
expect: { shows: "2 2" }
```

```yaml case
name: the values a sequence, a repeat and a selection make count
doenetML: |
    <p><count><sequence length="4"/></count> <count><repeatForSequence length="3" valueName="v"><number>$v</number></repeatForSequence></count> <count><selectFromSequence numToSelect="2" length="5"/></count></p>
expect: { shows: "4 3 2" }
```

```yaml case
name: a count is a number, read by a math, a number and an attribute
doenetML: <setup><count name="c">4 5 6</count></setup><p><math simplify>$c^2</math> <number>$c + 1</number> <sequence length="$c"/></p>
expect: { shows: "9 4 1, 2, 3" }
```

```yaml case
name: no items counts 0
doenetML: <p>a<count/>b</p><list name="e"/><p>c<count>$e</count>d</p>
expect: { shows: "a0b c0d" }
expectedFailures:
    js:
        ref: "#4192"
        reason: "a count of no items is a blank"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4192"
        reason: "a count of no items is NaN"
        fails:
            - "after the load: shows"
```

```yaml case
principle: LISTS-2.5
name: a group of several, and an iteration of several, counts once
doenetML: |
    <p><count><group><number>1</number><number>2</number></group><number>3</number></count></p>
    <p><count><repeatForSequence length="2" valueName="v"><number>$v</number><number>10</number></repeatForSequence></count></p>
expect: { shows: "2 2" }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the components are counted: 3 and 4"
        fails:
            - "after the load: shows"
```

## As the document runs

### count.follows: a count follows how many items there are

**Statement.** When the items are more or fewer (a sequence's length, a list read from an input),
the count changes with them.

```yaml case
name: a count follows how many items there are
doenetML: <mathInput name="n" prefill="2"/><p><count><sequence length="$n"/></count></p>
expect: { shows: "[2] 2" }
steps:
    - do: typeMath
      name: n
      value: "5"
      expect: { shows: "[5] 5" }
```
