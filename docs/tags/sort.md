# `<sort>`

What a `<sort>` makes: its items in ascending order, compared one way for every value type, with a
choice of what to compare for objects. This is a tag spec ([README](README.md)): each statement has
an id from what it says, and under it the cases that check it, run on the JavaScript core and the
cells core.

What every list does is the principles', and a sort is a list:

- **Its items** are found as a `<list>`'s are, and have one type, decided at load; values compare
  pair by pair, by value where they have one, then by text, and a blank goes last; objects and
  content need `sortByProp`; an input written as an item is an error (LISTS-2.5). A word needs
  `type="text"` (TYPES-2.6).
- **It shows** its items separated by commas, `$s[2]` is its second, and a change to an entry goes
  back to where the entry came from, and the sort sorts again (LISTS-1.1, LISTS-1.2).
- **A sort only reorders**: an item keeps its own value and display, and its dimension (LISTS-2.2,
  LISTS-1.4). A hidden item isn't drawn but still counts (LISTS-1.5).
- **`numItems`** and its other properties are its own; an index reaches an item (LISTS-1.3,
  LISTS-2.3). `displayWithCommas`, written `asList` before, is LISTS-1.1's.
- **A write to the sort as a whole** is refused (ACTIONS-1.4, INTERACTION-1.7).

## The order

### sort.ascending: a sort puts its items in ascending order, ties in the order written

**Statement.** The items are put in ascending order, compared as LISTS-2.5 compares values (by
value, then by text, ties in the order written, a blank last). What is the sort's own: the
infinities go with the numbers, `-∞` before every number and `∞` after, so `-3, 2, ∞, x`; texts
compare character by character, by their code points, so an uppercase letter comes before every
lowercase one (`C, a, b`); `false` comes before `true`. No items is an empty sort, which shows
nothing, and one item is itself. Each item keeps its own value and display, and a hidden item is
sorted but not drawn (LISTS-1.4, LISTS-1.5).

```yaml case
name: numbers sort in ascending order, and ties keep the order written
doenetML: <p><sort name="s">3 1 2 1</sort></p>
expect:
    shows: "1, 1, 2, 3"
    references:
        - { ref: "$s[2]", value: 1 }
        - { ref: $s.numItems, value: 4 }
```

```yaml case
name: numbers come before the infinities and maths with no numerical value
doenetML: <p><sort>x 2 -3 ∞</sort></p><p><sort><math>infinity</math><math>5</math><math>-infinity</math></sort></p>
expect: { shows: "-3, 2, \\infty, x -\\infty, 5, \\infty" }
```

```yaml case
# Pinning: texts compare by code point; no principle says how texts order, and both cores agree.
name: texts sort by their code points, so an uppercase letter comes first
doenetML: <p><sort type="text">b a C</sort></p>
expect: { shows: "C, a, b" }
```

```yaml case
name: false comes before true
doenetML: <p><sort><boolean>true</boolean><boolean>false</boolean><boolean>true</boolean></sort></p>
expect: { shows: "false, true, true" }
```

```yaml case
name: no items is an empty sort, and one item is itself
doenetML: <p>a<sort/>b</p><p>c<sort>5</sort>d</p>
expect: { shows: "ab c5d" }
```

```yaml case
principle: LISTS-2.5
name: a blank goes after every value
doenetML: <p><sort><number>3</number><math/><number>1</number></sort></p>
expect: { shows: "1, 3, ＿" }
```

```yaml case
principle: LISTS-1.4
name: an item keeps its own display
doenetML: <p><sort><number displayDigits="2">3.14159</number><number>1</number></sort></p>
expect: { shows: "1, 3.1" }
expectedFailures:
    cells:
        ref: "#3857"
        reason: "the item's displayDigits is dropped: 3.14"
        fails:
            - "after the load: shows"
```

```yaml case
principle: LISTS-1.5
name: a hidden item isn't drawn, but is sorted
doenetML: <p><sort name="s"><number hide>3</number><number>1</number></sort></p>
expect:
    shows: "1"
    references:
        - { ref: "$s.numItems", value: 2 }
        - { ref: "$s[2]", value: 3 }
expectedFailures:
    cells:
        ref: "#4178"
        reason: "a hidden item is drawn"
        fails:
            - "after the load: shows"
```

### sort.objects: points and vectors sort by one coordinate, `sortByComponent`, or by what `sortByProp` names

**Statement.** Points sort by one coordinate, the first unless `sortByComponent="k"` names the
k-th; points whose coordinate is equal keep the order they were written in (`sort.ascending`).
Vectors sort the same way by a coordinate of their displacements, or, with `sortVectorsBy="tail"`,
of their tails. `sortByProp` sorts any items by the property it names, compared as values. What is
sorted is the item itself: it shows as it would unsorted (LISTS-2.2).

```yaml case
name: points sort by their first coordinate, and equal ones keep the order written
doenetML: <p><sort><point>(3,0)</point><point>(1,4)</point><point>(1,2)</point></sort></p>
expect: { shows: "( 1, 4 ), ( 1, 2 ), ( 3, 0 )" }
expectedFailures:
    cells:
        ref: "#4175"
        reason: "an info cells-request-meets-no-inverse with no place, for each coordinate of each point, at load"
        fails:
            - 'after the load: unexpected info cells-request-meets-no-inverse at ""'
```

```yaml case
name: sortByComponent compares one coordinate
doenetML: <p><sort sortByComponent="2"><point>(1,3)</point><point>(2,1)</point></sort></p>
expect: { shows: "( 2, 1 ), ( 1, 3 )" }
expectedFailures:
    cells:
        ref: "#4175"
        reason: "an info cells-request-meets-no-inverse with no place, for each coordinate of each point, at load"
        fails:
            - 'after the load: unexpected info cells-request-meets-no-inverse at ""'
```

```yaml case
name: vectors sort by their displacements, or by their tails with sortVectorsBy
doenetML: |
    <p><sort><vector>(3,4)</vector><vector>(1,0)</vector></sort></p>
    <p><sort sortVectorsBy="tail"><vector tail="(5,0)">(6,0)</vector><vector tail="(1,0)">(9,0)</vector></sort></p>
expect: { shows: "( 1, 0 ), ( 3, 4 ) ( 9, 0 ), ( 6, 0 )" }
expectedFailures:
    cells:
        ref: "#4175"
        reason: "an info cells-request-meets-no-inverse with no place, for each coordinate of each point, at load"
        fails:
            - 'after the load: unexpected info cells-request-meets-no-inverse at ""'
```

```yaml case
name: sortByProp sorts points by the property it names
doenetML: <p><sort sortByProp="y"><point>(1,3)</point><point>(2,1)</point></sort></p>
expect: { shows: "( 2, 1 ), ( 1, 3 )" }
expectedFailures:
    cells:
        ref: "#4175"
        reason: "an info cells-request-meets-no-inverse with no place, for each coordinate of each point, at load"
        fails:
            - 'after the load: unexpected info cells-request-meets-no-inverse at ""'
```

## As the document runs

### sort.follows: a sort sorts again when an item changes, and when it has more or fewer items

**Statement.** When an item's value changes, or the items are more or fewer (a sequence's length,
a list read from an input), the sort puts them in order again.

```yaml case
name: a sort sorts again when an item changes
doenetML: <mathInput name="mi" prefill="5"/><p><sort>3 $mi 1</sort></p>
expect: { shows: "[5] 1, 3, 5" }
steps:
    - do: typeMath
      name: mi
      value: "0"
      expect: { shows: "[0] 0, 1, 3" }
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[2] 1, 2, 3" }
```

```yaml case
name: a sort sorts again when it has more or fewer items
doenetML: <mathInput name="n" prefill="2"/><p><sort>3 <sequence length="$n" from="10" step="-4"/></sort></p>
expect: { shows: "[2] 3, 6, 10" }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] -2, 2, 3, 6, 10" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0] 3" }
expectedFailures:
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<sort>3 <sequence length=\"$n\" from=\"10\" step=\"-4\"/></sort>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<sort>3 <sequence length=\"$n\" from=\"10\" step=\"-4\"/></sort>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<sort>3 <sequence length=\"$n\" from=\"10\" step=\"-4\"/></sort>"'
```

```yaml case
name: a sort of points sorts again as a point is dragged
doenetML: |
    <graph><point name="A">(5,0)</point><point name="B">(2,0)</point><point name="C">(9,0)</point></graph>
    <p><sort>$A $B $C</sort></p>
expect: { shows: "[graph: point, point, point] ( 2, 0 ), ( 5, 0 ), ( 9, 0 )" }
steps:
    - do: drag
      name: A
      to: [10, 1]
      expect: { shows: "[graph: point, point, point] ( 2, 0 ), ( 9, 0 ), ( 10, 1 )" }
    - do: drag
      name: B
      to: [20, 0]
      expect: { shows: "[graph: point, point, point] ( 9, 0 ), ( 10, 1 ), ( 20, 0 )" }
expectedFailures:
    cells:
        ref: "#4175"
        reason: "an info cells-request-meets-no-inverse with no place, for each coordinate of each point, at load and at each drag"
        fails:
            - 'after the load: unexpected info cells-request-meets-no-inverse at ""'
            - 'after step 1 (drag): unexpected info cells-request-meets-no-inverse at ""'
            - 'after step 2 (drag): unexpected info cells-request-meets-no-inverse at ""'
```
