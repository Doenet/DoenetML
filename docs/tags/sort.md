# `<sort>`

What a `<sort>` makes: its items in ascending order, compared one way for every value type, with a
choice of what to compare for objects. This is a tag spec ([README](README.md)): each statement has
an id from what it says, and under it the cases that check it, run on the JavaScript core and the
cells core.

What every list does is the principles', and a sort is a list:

- **Its items** are found as a `<list>`'s are, and have one type, decided at load; values compare
  pair by pair, by value where they have one, then by text, and a blank goes last; objects and
  content need `sortByProp`; an input written as an item is an error; items of two types are an
  error unless `type` is written, which converts an item of another value type, as on a `<list>`
  (LISTS-2.5). A word needs
  `type="text"` (TYPES-2.6).
- **It shows** its items separated by commas, `$s[2]` is its second, and a change to an entry goes
  back to where the entry came from, and the sort sorts again (LISTS-1.1, LISTS-1.2).
- **A sort only reorders**: an item keeps its own value and display, and its dimension (LISTS-2.2,
  LISTS-1.4); a display setting written on the sort decides over the one an item's source writes,
  as a list's does (LISTS-1.5). A hidden item isn't drawn but still counts (LISTS-1.5).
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
doenetML: <p><sort><boolean>true</boolean><boolean>false</boolean><boolean>true</boolean></sort>|<sort type="boolean">true false true</sort></p>
expect: { shows: "false, true, true|false, true, true" }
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
principle: LISTS-2.5
name: maths sort by their numerical value, not their text, with lists written among them
doenetML: <p><sort><number>3</number><math>pi</math><math>1</math><math>e</math><math>sqrt(3)</math><list type="number">-3 10 2</list><list type="math">log(2) 1/e sin(2) -2/3</list></sort></p>
expect: { shows: "-3, -\\frac{2}{3}, \\frac{1}{e}, \\log(2), \\sin(2), 1, \\sqrt{3}, 2, e, 3, \\pi, 10" }
```

```yaml case
principle: LISTS-2.11
name: lists nested in lists in a sort are joined, and their items sorted together
doenetML: <p><sort><list type="number"><list type="number">3 1</list> 2</list><list type="math"><list type="math">e <list type="math">pi 0</list></list></list></sort></p>
expect: { shows: "0, 1, 2, e, 3, \\pi" }
```

```yaml case
principle: LISTS-1.5
name: a list's display settings act on its entries in a sort
doenetML: <p><sort><list type="number" displayDigits="5"><number>sqrt(2)</number> 10 -3</list><math>e</math></sort></p>
expect: { shows: "-3, 1.4142, e, 10" }
```

```yaml case
principle: TYPES-2.6
name: items written with type number are numbers
doenetML: <p><sort type="number">101 542 1/4 51</sort></p>
expect: { shows: "0.25, 51, 101, 542" }
```

```yaml case
principle: LISTS-2.5
name: texts and lists of texts in a sort sort together
doenetML: <p><sort><text>banana</text><list type="text">grape 15 cherry</list><text>apple</text><list type="text">orange 3</list></sort></p>
expect: { shows: "15, 3, apple, banana, cherry, grape, orange" }
```

```yaml case
principle: VALUES-1.2
name: a blank from an index past the end goes last, among numbers or texts, in a list or not
doenetML: |
    <setup><list name="l">1 2</list><number name="five">5</number><list name="a" type="number">2 $l[$five] 1</list><list name="t" type="text">b $l[$five] a</list></setup>
    <p><sort>$l[$five] 3 1</sort></p><p><sort>$a</sort></p><p><sort>$t</sort></p>
    <p><sort><number>$l[$five]</number> 3 1</sort></p><p><sort><text>b</text><text>$l[$five]</text><text>a</text></sort></p>
    <p><sortIndices>$l[$five] 3 1</sortIndices></p>
expect:
    shows: "1, 3, ＿ 1, 2, ＿ a, b, ＿ 1, 3, ＿ a, b, ＿ 3, 2, 1"
    diagnostics:
        - { level: warning, marks: '$l[$five]' }
        - { level: warning, marks: '$l[$five]' }
        - { level: warning, marks: '$l[$five]' }
        - { level: warning, marks: '$l[$five]' }
        - { level: warning, marks: '$l[$five]' }
        - { level: warning, marks: '$l[$five]' }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no warning at an index the DoenetML fixes past the end"
        fails:
            - 'after the load: no warning at "$l[$five]"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a literal index past the end the DoenetML fixes is an error at the index, its blank sorted last
doenetML: <setup><list name="l">1 2</list></setup><p><sort>$l[5] 3 1</sort></p>
expect:
    shows: "1, 3, ＿ ⟦e0104⟧"
    diagnostics:
        - { level: error, marks: "$l[5]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "no error: a blank, sorted last, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$l[5]"'
```

```yaml case
principle: LISTS-1.4
name: an item keeps its own display
doenetML: <p><sort><number displayDigits="2">3.14159</number><number>1</number></sort></p>
expect: { shows: "1, 3.1" }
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
```

```yaml case
name: references written side by side in a sort are one item, their product
principle: LISTS-1.6
doenetML: |
    <number name="x">10</number><number name="y">3</number>
    <p name="p"><sort name="s" type="number">$x$y 7</sort>; $s.numItems</p>
expect: { showsOf: [{ name: p, shows: "7, 30; 2" }] }
```

```yaml case
name: an item of a sort of numbers written as a formula is its value
principle: LISTS-2.5
doenetML: |
    <number name="x">10</number><number name="y">3</number>
    <p name="p"><sort type="number">2$x, 7, $x+$y</sort></p>
expect: { showsOf: [{ name: p, shows: "7, 13, 20" }] }
```

### sort.objects: points and vectors sort by one coordinate, `sortByComponent`, or by what `sortByProp` names

**Statement.** Points sort by one coordinate, the first unless `sortByComponent="k"` names the k-th;
points whose coordinate is equal keep the order they were written in (`sort.ascending`). A
`sortByComponent` past the coordinates every item has, as `3` for points in the plane, is an error
at it, and the items keep the order they were written in. Vectors sort the same way by a coordinate
of their displacements, or, with `sortVectorsBy="tail"`, of their tails. `sortByProp` sorts any
items by the property it names, compared as values. Items that don't have the property keep the
order they were written in, as ties do, with a warning at the attribute, or an error when the
DoenetML proves no item can have it (DIAGNOSTICS-2.7), as when the items are maths and the property
is no math's. What is sorted is the item itself: it shows as it would unsorted (LISTS-2.2).

```yaml case
name: points sort by their first coordinate, and equal ones keep the order written
doenetML: <p><sort><point>(3,0)</point><point>(1,4)</point><point>(1,2)</point></sort></p>
expect: { shows: "( 1, 4 ), ( 1, 2 ), ( 3, 0 )" }
```

```yaml case
name: sortByComponent compares one coordinate
doenetML: <p><sort sortByComponent="2"><point>(1,3)</point><point>(2,1)</point></sort></p>
expect: { shows: "( 2, 1 ), ( 1, 3 )" }
```

```yaml case
name: a sortByComponent no item has is an error, and the order written is kept, for a sort and a sortIndices
principle: DIAGNOSTICS-2.8
doenetML: <p><sort sortByComponent="3"><point>(5,1)</point><point>(2,3)</point></sort>|<sortIndices sortByComponent="4"><point>(5,1)</point><point>(2,3)</point></sortIndices></p>
expect:
    shows: "(5,1), (2,3) ⟦⟧|1, 2⟦⟧"
    diagnostics: [{ level: error, marks: 'sortByComponent="3"' }, { level: error, marks: 'sortByComponent="4"' }]
expectedFailures:
    js:
        ref: "#5981"
        reason: "no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "sortByComponent=\"3\""'
            - 'after the load: no error at "sortByComponent=\"4\""'
```

```yaml case
name: vectors sort by their displacements, or by their tails with sortVectorsBy
doenetML: |
    <p><sort><vector>(3,4)</vector><vector>(1,0)</vector></sort></p>
    <p><sort sortVectorsBy="tail"><vector tail="(5,0)">(6,0)</vector><vector tail="(1,0)">(9,0)</vector></sort></p>
expect: { shows: "( 1, 0 ), ( 3, 4 ) ( 9, 0 ), ( 6, 0 )" }
```

```yaml case
name: sortByProp sorts points by the property it names
doenetML: <p><sort sortByProp="y"><point>(1,3)</point><point>(2,1)</point></sort></p>
expect: { shows: "( 2, 1 ), ( 1, 3 )" }
```

```yaml case
name: sortByProp sorts again as the property changes, a point of an empty input one coordinate, and ties keep the order written
doenetML: |
    <mathInput name="cs"/>
    <p><sort sortByProp="numDimensions"><point>(a,b)</point><point>w</point><point x="x" y="y" z="z"/><point xs="s t u v"/><point coords="$cs"/></sort></p>
expect: { shows: "[] w, ＿, (a, b), (x, y, z), (s, t, u, v)", diagnostics: [{ level: info, marks: 'coords="$cs"' }] }
steps:
    - do: typeMath
      name: cs
      value: "(a,b,c,d)"
      expect: { shows: "[(a, b, c, d)] w, (a, b), (x, y, z), (s, t, u, v), (a, b, c, d)" }
    - do: typeMath
      name: cs
      value: "(3,4,5)"
      expect: { shows: "[(3, 4, 5)] w, (a, b), (x, y, z), (3, 4, 5), (s, t, u, v)" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "coords=\"$cs\""'
    cells:
        ref: "#3444, #5180"
        reason: "the point from the input is an arity error (cells-arity-mismatch), so the sort is an error box; no info at load where a reader could cause it"
        fails:
            - "after the load: shows"
            - 'no info at "coords=\"$cs\""'
            - 'unexpected error cells-arity-mismatch at "<sort sortByProp=\"numDimensions\"><point>(a,b)</point><point>w</point><point x=\"x\" y=\"y\" z=\"z\"/><point xs=\"s t u v\"/><point coords=\"$cs\"/></sort>"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
principle: DIAGNOSTICS-2.7
name: sortByProp naming a property no item can have keeps the written order, with an error at the attribute, in a sort and a sortIndices
doenetML: |
    <setup><cumulativeSum name="c3">9.5 0.5 -2</cumulativeSum></setup>
    <p><sort sortByProp="nope">$c3 <math>0</math></sort>|<sortIndices sortByProp="nope">$c3</sortIndices></p>
expect:
    shows: "9.5, 10, 8, 0 ⟦⟧|1, 2, 3 ⟦⟧"
    diagnostics:
        - { level: error, marks: sortByProp="nope", code: doenet-w0198 }
        - { level: error, marks: sortByProp="nope", code: doenet-w0198 }
expectedFailures:
    js:
        ref: "#4503"
        reason: "a warning, not an error, so no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "sortByProp=\"nope\""'
            - 'after the load: unexpected warning doenet-w0198 at "sortByProp=\"nope\""'
```

```yaml case
name: a sortByProp that names no property of the items is an error at it, on points, numbers and a sortIndices, and the items keep the order written, the box after them
doenetML: |
    <p name="p"><sort sortByProp="height"><point>(3,1)</point> <point>(1,2)</point></sort></p><p name="q"><sort sortByProp="x" type="number">3 1 2</sort></p><p name="r"><sortIndices sortByProp="height"><point>(3,2)</point> <point>(1,1)</point></sortIndices></p><p name="s"><sort sortByProp="value">c a b</sort></p>
expect:
    showsOf: [{ name: p, shows: "(3, 1), (1, 2) ⟦⟧" }, { name: q, shows: "3, 1, 2 ⟦⟧" }, { name: r, shows: "1, 2 ⟦⟧" }, { name: s, shows: "a, b, c" }]
    diagnostics:
        - { level: error, marks: 'sortByProp="height"', quotes: ["height"] }
        - { level: error, marks: 'sortByProp="x"', quotes: ["x"] }
        - { level: error, marks: 'sortByProp="height"', quotes: ["height"] }
expectedFailures:
    js:
        ref: "#4503"
        reason: "a warning, with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: no error at "sortByProp=\"height\""'
            - 'after the load: no error at "sortByProp=\"x\""'
            - 'after the load: unexpected warning doenet-w0198 at "sortByProp=\"height\""'
            - 'after the load: unexpected warning doenet-w0198 at "sortByProp=\"x\""'
```

```yaml case
name: a sortByProp in another case is applied, on points, texts and a sortIndices, with a warning at it
principle: NAMES-1.1
doenetML: |
    <p name="p"><sort sortByProp="X"><point>(3,1)</point> <point>(1,2)</point></sort></p><p name="q"><sort sortByProp="Y"><point>(3,2)</point> <point>(1,1)</point></sort></p><p name="r"><sort sortByProp="Value">c a b</sort></p><p name="s"><sortIndices sortByProp="Y"><point>(3,2)</point> <point>(1,1)</point></sortIndices></p>
expect:
    showsOf: [{ name: p, shows: "(1, 2), (3, 1)" }, { name: q, shows: "(1, 1), (3, 2)" }, { name: r, shows: "a, b, c" }, { name: s, shows: "2, 1" }]
    diagnostics:
        - { level: warning, marks: 'sortByProp="X"', quotes: ['sortByProp="x"'] }
        - { level: warning, marks: 'sortByProp="Y"', quotes: ['sortByProp="y"'] }
        - { level: warning, marks: 'sortByProp="Value"', quotes: ['sortByProp="value"'] }
        - { level: warning, marks: 'sortByProp="Y"', quotes: ['sortByProp="y"'] }
```

```yaml case
name: a sort of points and a text is that error alone, though its sortByProp is in another case
principle: LISTS-2.5
doenetML: |
    <p><sort sortByProp="X"><point>(3,1)</point> <point>(1,2)</point> <text>a</text></sort></p>
expect:
    diagnostics:
        - { level: error, marks: '<sort sortByProp="X"><point>(3,1)</point> <point>(1,2)</point> <text>a</text></sort>' }
```

```yaml case
name: lists of points and of vectors sort as their points and vectors do, and text beside them is read as a point
doenetML: |
    <list name="pl" type="point">(3,1) (1,2) (2,0)</list>
    <list name="vl" type="vector"><vector tail="(5,6)" head="(7,9)"/><vector tail="(1,1)" head="(2,0)"/><vector tail="(3,0)" head="(3,5)"/></list>
    <p name="a"><sort>$pl</sort> | <sort sortByComponent="2">$pl</sort> | <sort sortByProp="y">$pl</sort> | <sort>$pl (0,5) <point>(2.5,1)</point></sort> | <sortIndices>$pl</sortIndices></p>
    <p name="b"><sort>$vl</sort></p><p name="c"><sort sortVectorsBy="tail">$vl</sort> | <sort sortVectorsBy="tail" sortByComponent="2">$vl</sort></p>
expect:
    showsOf:
        - { name: a, shows: "(1, 2), (2, 0), (3, 1) | (2, 0), (3, 1), (1, 2) | (2, 0), (3, 1), (1, 2) | (0, 5), (1, 2), (2, 0), (2.5, 1), (3, 1) | 2, 3, 1" }
        - { name: b, shows: "(0, 5), (1, -1), (2, 3)" }
        - { name: c, shows: "(1, -1), (0, 5), (2, 3) | (0, 5), (1, -1), (2, 3)" }
```

```yaml case
name: a sortByProp that only some items have, in its case or another, keeps the order written, with a warning at it
doenetML: <p><sort sortByProp="unordered"><math>4</math><number>3</number></sort>|<sort sortByProp="UNORDERED"><math>4</math><number>3</number></sort></p>
expect: { shows: "4, 3|4, 3", diagnostics: [{ level: warning, marks: sortByProp="unordered" }, { level: warning, marks: sortByProp="UNORDERED" }] }
expectedFailures:
    cells:
        ref: "#5855"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "sortByProp=\"unordered\""'
```

```yaml case
name: shapes of two kinds sort by a property both have
doenetML: |
    <setup><triangle name="t" vertices="(0,0) (4,0) (0,4)"/><rectangle name="r" vertices="(0,0) (1,1)"/></setup>
    <graph><sort name="s" sortByProp="area">$t $r</sort></graph>
    <p name="p">$s[1].area $s[2].area</p>
expect: { showsOf: [{ name: p, shows: "1 8" }] }
expectedFailures:
    cells:
        ref: "#5954"
        reason: "the sort is refused with cells-no-default-prop"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s\"'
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
expect: { shows: "[2] 3, 6, 10", diagnostics: [{ level: info, marks: 'length="$n"' }] }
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
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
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
```

```yaml case
name: maths and infinities from inputs sort by value as the inputs change
doenetML: |
    <mathInput name="m1" prefill="sqrt(2)"/><mathInput name="m2" prefill="5/6"/><mathInput name="m3" prefill="Infinity"/><mathInput name="m4" prefill="-Infinity"/>
    <p name="p"><sort>$m1 $m2 $m3 $m4 <number>70</number> <math>-pi</math></sort></p>
expect:
    showsOf:
        - { name: p, shows: "-\\infty, -\\pi, \\frac{5}{6}, \\sqrt{2}, 70, \\infty" }
steps:
    - do: typeMath
      name: m1
      value: "-5"
      expect:
          showsOf:
              - { name: p, shows: "-\\infty, -5, -\\pi, \\frac{5}{6}, 70, \\infty" }
    - do: typeMath
      name: m2
      value: "e^5"
      expect:
          showsOf:
              - { name: p, shows: "-\\infty, -5, -\\pi, 70, e^{5}, \\infty" }
    - do: typeMath
      name: m3
      value: "-100"
      expect:
          showsOf:
              - { name: p, shows: "-\\infty, -100, -5, -\\pi, 70, e^{5}" }
    - do: typeMath
      name: m4
      value: "0"
      expect:
          showsOf:
              - { name: p, shows: "-100, -5, -\\pi, 0, 70, e^{5}" }
```

```yaml case
name: two references to one item are both kept, and a reference to the sort and an index into it follow it
doenetML: <mathInput name="m" prefill="4"/><setup><math name="a">2</math></setup><p><sort name="s">$a $m $a <math>20</math></sort></p><p>$s</p><p>$s[3]</p>
expect: { shows: "[4] 2, 2, 4, 20 2, 2, 4, 20 4" }
steps:
    - do: typeMath
      name: m
      value: "-1"
      expect: { shows: "[-1] -1, 2, 2, 20 -1, 2, 2, 20 2" }
```

```yaml case
principle: LISTS-1.6
name: text after two references is cut into items, and each reference stays its own item
doenetML: <mathInput name="m" prefill="4"/><setup><math name="a">2</math></setup><p><sort>$a $m 20</sort></p>
expect: { shows: "[4] 2, 4, 20" }
steps:
    - do: typeMath
      name: m
      value: "30"
      expect: { shows: "[30] 2, 20, 30" }
expectedFailures:
    js:
        ref: "#1980"
        reason: "the two references are joined into one item, the product 2 4"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a sort of a referenced sequence is empty, grows, empties and has one item
doenetML: <mathInput name="n" prefill="0"/><setup><sequence name="seq" to="$n"/></setup><p>[<sort>$seq</sort>]</p>
expect: { shows: "[0] []", diagnostics: [{ level: info, marks: 'to="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] [1, 2, 3]" }
    - do: typeMath
      name: n
      value: "5"
      expect: { shows: "[5] [1, 2, 3, 4, 5]" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0] []" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] [1]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
principle: VALUES-1.2
name: a blank that comes and goes goes last as the sort sorts again
doenetML: <setup><list name="l">5 2</list></setup><mathInput name="i" prefill="3"/><p><sort>$l[$i] 3 1</sort></p>
expect:
    shows: "[3] 1, 3, ＿"
    diagnostics:
        - { level: info, marks: "$l[$i]" }
steps:
    - do: typeMath
      name: i
      value: "1"
      expect: { shows: "[1] 1, 3, 5" }
    - do: typeMath
      name: i
      value: "4"
      expect:
          shows: "[4] 1, 3, ＿"
expectedFailures:
    js:
        ref: "#1499"
        reason: "an index past the end has no info"
        fails:
            - 'no info at "$l[$i]"'
```

```yaml case
principle: LISTS-2.5
name: numbers with no numerical value go last, and stay last as the sort sorts again
doenetML: <mathInput name="m" prefill="3"/><setup><list name="nl" type="number">x y</list></setup><p><sort>5 $m 1 $nl</sort></p><p><sort><number>3</number><number>NaN</number><number>1</number></sort></p>
expect: { shows: "[3] 1, 3, 5, NaN, NaN 1, 3, NaN" }
steps:
    - do: typeMath
      name: m
      value: "9"
      expect: { shows: "[9] 1, 5, 9, NaN, NaN 1, 3, NaN" }
```

```yaml case
principle: LISTS-2.3
name: a property after an index into a sort is that item's, and it and a reference to the sort follow points dragged
doenetML: |
    <graph><point name="A">(5,0)</point><point name="B">(2,0)</point><point name="C">(9,0)</point></graph>
    <graph><sort name="s">$A $B $C</sort></graph>
    <p>$s</p><p>$s[1].x, $s[2].x, $s[3].x</p>
expect: { shows: "[graph: point, point, point] [graph: point, point, point] (2, 0), (5, 0), (9, 0) 2, 5, 9" }
steps:
    - do: drag
      name: A
      to: [100, 0]
      expect: { shows: "[graph: point, point, point] [graph: point, point, point] (2, 0), (9, 0), (100, 0) 2, 9, 100" }
    - do: drag
      name: B
      to: [20, 0]
      expect: { shows: "[graph: point, point, point] [graph: point, point, point] (9, 0), (20, 0), (100, 0) 9, 20, 100" }
```

```yaml case
principle: VALUES-1.2
name: a submitted response among the items, and a reference to the sort, sort again at each submission
doenetML: |
    <answer name="ans"><mathInput name="mi"/><award><math>x</math></award></answer>
    <p><sort name="s"><math>1</math><math>2</math><math extend="$ans.submittedResponse"/><math>4</math></sort></p><p>$s</p>
expect: { shows: "[answer] 1, 2, 4, ＿ 1, 2, 4, ＿" }
steps:
    - do: typeMath
      name: mi
      value: "x"
      expect: { shows: "[answer] 1, 2, 4, ＿ 1, 2, 4, ＿" }
    - do: submit
      name: ans
      expect: { shows: "[answer] 1, 2, 4, x 1, 2, 4, x" }
    - do: typeMath
      name: mi
      value: "3.5"
      expect: { shows: "[answer] 1, 2, 4, x 1, 2, 4, x" }
    - do: submit
      name: ans
      expect: { shows: "[answer] 1, 2, 3.5, 4 1, 2, 3.5, 4" }
    - do: typeMath
      name: mi
      value: "0"
      expect: { shows: "[answer] 1, 2, 3.5, 4 1, 2, 3.5, 4" }
    - do: submit
      name: ans
      expect: { shows: "[answer] 0, 1, 2, 4 0, 1, 2, 4" }
```
