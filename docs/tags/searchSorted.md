# `<searchSorted>`

What a `<searchSorted>` makes: for each value of its `target`, the place, counted from 1, the value
would take among items already in ascending order. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript
core and the cells core.

What it shares with the other list operators is the principles':

- **A target that takes no part in the ordering**, such as a symbol among numbers, has no place:
  it gives `0` (LISTS-2.12).
- **Its items** are found as a `<list>`'s are, with one type decided at load, and compare as a
  `<sort>` compares them (LISTS-2.5); plain text is maths unless `type` says otherwise
  (TYPES-2.6), and a `type` written converts an item of another value type, as on a `<list>`
  (LISTS-2.5). A blank item takes no part in the ordering but still counts in the place (LISTS-2.5).
- **Its result** follows how `target` is written: one number for a target of one value, and a
  list for several values or a reference to a collection (LISTS-1.3).

## The place

### searchSorted.place: the place the target would take among sorted items

**Statement.** A searchSorted gives the place, counted from 1, at which the target would be put
among its items, which are in ascending order, to keep them in order: before the items equal to it,
or, with `side="right"`, after them. A target below every item gives `1`, and one above every item
one more than the number of items. With `type="text"` the items and the target are texts, compared
as a sort compares them (`sort.ascending`).

A searchSorted doesn't search among points or vectors, sorted or not: items that are points or
vectors are an error at the searchSorted, with an error box in its place, as items it can't compare
are (LISTS-2.5). It never finds one by its first coordinate alone. (Letting it search by whole
points is #5328.)

```yaml case
name: the place the target would take, before equal items, or after them with side right
doenetML: |
    <p><searchSorted target="4">1 3 5</searchSorted></p>
    <p><searchSorted target="3">1 3 3 5</searchSorted> <searchSorted target="3" side="right">1 3 3 5</searchSorted></p>
expect: { shows: "3 2 4" }
```

```yaml case
name: below every item is 1, and above every item one more than the number of items
doenetML: <p><searchSorted target="0">1 3 5</searchSorted> <searchSorted target="9">1 3 5</searchSorted> <searchSorted target="25">10</searchSorted></p>
expect: { shows: "1 4 2" }
```

```yaml case
name: texts with type text
doenetML: <p><searchSorted type="text" target="b">a c e</searchSorted></p>
expect: { shows: "2" }
```

```yaml case
principle: LISTS-2.5
name: items from a reference to a cumulativeSum or a sort are its entries
doenetML: |
    <setup><list type="number" name="pop">30 45 12 60</list><cumulativeSum name="cum">$pop</cumulativeSum><sort name="s">$pop</sort></setup>
    <p><searchSorted target="1">$cum</searchSorted> <searchSorted target="31">$cum</searchSorted> <searchSorted target="88">$cum</searchSorted> <searchSorted target="40">$s</searchSorted></p>
expect: { shows: "1 2 4 3" }
```

```yaml case
principle: LISTS-2.5
name: a blank item takes no part in the ordering but counts in the place
doenetML: <p><searchSorted target="4"><number>1</number><math/><number>3</number><number>5</number></searchSorted></p>
expect: { shows: "4" }
expectedFailures:
    js:
        ref: "#2768"
        reason: "a blank counts as out of order: 0, with the unsorted warning"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0164 at "<searchSorted target=\"4\"><number>1</number><math/><number>3</number><number>5</number></searchSorted>"'
```

```yaml case
principle: LISTS-2.12
name: a blank target has no place, and gives 0
doenetML: <mathInput name="t" prefill="2"/><p><searchSorted target="$t">1 3</searchSorted></p>
expect: { shows: "[2] 2" }
steps:
    - do: typeMath
      name: t
      value: ""
      expect: { shows: "[] 0" }
expectedFailures:
    js:
        ref: "#1965"
        reason: "a blank target is placed past the end"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
principle: LISTS-2.5
name: "a group of several is one item, which can't be compared: an error at the searchSorted"
doenetML: <searchSorted target="2"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></searchSorted><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <searchSorted target="2"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></searchSorted> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<searchSorted target=\"2\"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></searchSorted>"'
```

```yaml case
principle: LISTS-2.5
name: "points or vectors among the items, sorted or not, can't be searched: an error at the searchSorted, whatever the target"
doenetML: |
    <setup><list name="pl" type="point">(3,1) (1,2) (2,0)</list><list name="vl" type="vector">(1,2) (3,1)</list></setup>
    <p name="p">a<searchSorted target="2"><sort>$pl</sort></searchSorted>b<searchSorted target="(1,2)"><sort>$pl</sort></searchSorted></p>
    <p name="q">a<searchSorted target="2">$vl</searchSorted>b<searchSorted target="2"><point>(1,2)</point><point>(3,4)</point></searchSorted></p>
expect:
    showsOf: [{ name: p, shows: "a⟦⟧b⟦⟧" }, { name: q, shows: "a⟦⟧b⟦⟧" }]
    diagnostics:
        - { level: error, marks: '<searchSorted target="2"><sort>$pl</sort></searchSorted>' }
        - { level: error, marks: '<searchSorted target="(1,2)"><sort>$pl</sort></searchSorted>' }
        - { level: error, marks: '<searchSorted target="2">$vl</searchSorted>' }
        - { level: error, marks: '<searchSorted target="2"><point>(1,2)</point><point>(3,4)</point></searchSorted>' }
expectedFailures:
    js:
        ref: "#5328"
        reason: "a point is found by its first coordinate alone, with no error"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: no error at "<searchSorted target=\"2\"><sort>$pl</sort></searchSorted>"'
            - 'after the load: no error at "<searchSorted target=\"(1,2)\"><sort>$pl</sort></searchSorted>"'
            - 'after the load: no error at "<searchSorted target=\"2\">$vl</searchSorted>"'
            - 'after the load: no error at "<searchSorted target=\"2\"><point>(1,2)</point><point>(3,4)</point></searchSorted>"'
```

```yaml case
name: infinities among the items, or as the target, are placed as in a sort, equal to themselves, and an indexOf finds them
principle: [searchSorted.place, indexOf.first-position, LISTS-2.5]
doenetML: |
    <setup><list name="l" type="number">-Infinity 3 Infinity</list><list name="m" type="number">Infinity 3 -Infinity</list></setup>
    <p><searchSorted target="Infinity">$l</searchSorted> <searchSorted target="Infinity" side="right">$l</searchSorted> <searchSorted target="-Infinity" side="right">$l</searchSorted> <searchSorted target="5">$l</searchSorted></p>
    <p><searchSorted allowUnsorted target="Infinity">$m</searchSorted> <searchSorted allowUnsorted target="-Infinity" side="right">$m</searchSorted></p>
    <p><indexOf target="Infinity">$l</indexOf> <indexOf target="-Infinity">$m</indexOf></p>
expect: { shows: "3 4 2 3 3 2 3 3" }
```

### searchSorted.targets: one place for each target, in the order of the targets

**Statement.** A `target` of several values, or a reference to a collection, gives one place for
each of its values, in their order; a `target` of one value gives one number (LISTS-1.3).

```yaml case
name: one place for each target
doenetML: <list name="t">0 4 9</list><p><searchSorted target="$t">1 3 5</searchSorted></p>
expect: { shows: "0, 4, 9 1, 3, 4" }
```

```yaml case
name: a target written as several values gives one place for each, among a sort referenced or with allowUnsorted
doenetML: <setup><list type="number" name="v">30 10 20 10</list><sort name="s">$v</sort></setup><p><searchSorted target="5 10 25 99">$s</searchSorted></p><p><searchSorted allowUnsorted target="5 10 25 99">$v</searchSorted></p>
expect: { shows: "1, 1, 4, 5 1, 1, 4, 5" }
```

```yaml case
name: an empty target is an empty list of targets, and gives nothing, with no diagnostic
doenetML: <p>a<searchSorted target="">1 2</searchSorted>b</p>
expect: { shows: "ab" }
```

```yaml case
name: a target of texts written with a space is two targets, and a text referenced is one
doenetML: |
    <setup><text name="w">New York</text></setup><p><searchSorted type="text" target="New York"><text>Boston</text><text>Rome</text></searchSorted>|<searchSorted type="text" target="$w"><text>Boston</text><text>Rome</text></searchSorted></p>
expect: { shows: "2, 3|2" }
```

```yaml case
name: a place reads another list's entry by an index, one of several is read by its own, and they add up
principle: [searchSorted.targets, LISTS-1.2]
doenetML: |
    <setup><list name="pop" type="number">30 45 12 60</list><cumulativeSum name="cum">$pop</cumulativeSum><list name="town" type="text">A B C D</list><searchSorted name="one" target="80">$cum</searchSorted><searchSorted name="ws" target="1 31 147">$cum</searchSorted></setup>
    <p>$town[$one]|$ws|$ws[3]|$town[$ws[2]]|<sum>$ws</sum></p>
expect: { shows: "C|1, 2, 4|4|B|7" }
```

```yaml case
name: there are as many places as there are targets, as their number changes, none too
doenetML: |
    <mathInput name="n" prefill="2"/><setup><sequence name="t" length="$n"/></setup><p name="p">[<searchSorted name="s" target="$t">1 2 3</searchSorted>] $s.numItems</p>
expect: { showsOf: [{ name: p, shows: "[1, 2] 2" }], diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "[1, 2, 3, 4] 4" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "[] 0" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "[1] 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

### searchSorted.unsorted: items not in ascending order give 0, unless `allowUnsorted`

**Statement.** Items that aren't in ascending order have no place to give, so a searchSorted of them
gives `0`: a warning at the searchSorted when the DoenetML shows they aren't in order, an info, at
load, when a value that can change could put them out of order (DIAGNOSTICS-2.9). With
`allowUnsorted`, the place is the one the target would take among the items sorted (`3 1 5` is
sorted `1, 3, 5`), with no diagnostic.

```yaml case
name: items written out of order give 0 with a warning, and allowUnsorted gives the place among them sorted
doenetML: <p><searchSorted target="2">3 1 5</searchSorted> <searchSorted target="2" allowUnsorted>3 1 5</searchSorted> <searchSorted target="2" allowUnsorted="false">3 1 5</searchSorted> <searchSorted target="2">1 3 5 0</searchSorted></p>
expect:
    shows: "0 2 0 0"
    diagnostics:
        - { level: warning, marks: <searchSorted target="2">3 1 5</searchSorted> }
        - { level: warning, marks: <searchSorted target="2" allowUnsorted="false">3 1 5</searchSorted> }
        - { level: warning, marks: <searchSorted target="2">1 3 5 0</searchSorted> }
```

```yaml case
name: items are judged in the order the search compares them
doenetML: <p><searchSorted type="text" target="b">2 10</searchSorted> <searchSorted target="4">1 x 9</searchSorted> <searchSorted target="4">1 9 x</searchSorted></p>
expect:
    shows: "0 0 2"
    diagnostics:
        - { level: warning, marks: <searchSorted type="text" target="b">2 10</searchSorted> }
        - { level: warning, marks: <searchSorted target="4">1 x 9</searchSorted> }
```

```yaml case
principle: LISTS-2.5
name: a math with no numerical value between numbers is out of order, as components or in a list referenced
doenetML: <setup><list name="ml">1 x 9</list></setup><p><searchSorted target="4"><math>1</math><math>x</math><math>9</math></searchSorted> <searchSorted target="4">$ml</searchSorted></p>
expect:
    shows: "0 0"
    diagnostics:
        - { level: warning, marks: <searchSorted target="4"><math>1</math><math>x</math><math>9</math></searchSorted> }
        - { level: warning, marks: <searchSorted target="4">$ml</searchSorted> }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: items from a reference to a list written out of order are a warning, and a sort of them gives the place
doenetML: <setup><list type="text" name="tl">apple pear fig</list><list type="number" name="scores">30 87 75 147</list><sort name="sorted">$scores</sort></setup><p><searchSorted type="text" target="cherry">$tl</searchSorted> <searchSorted target="80">$scores</searchSorted> <searchSorted target="80">$sorted</searchSorted></p>
expect:
    shows: "0 0 3"
    diagnostics:
        - { level: warning, marks: <searchSorted type="text" target="cherry">$tl</searchSorted> }
        - { level: warning, marks: <searchSorted target="80">$scores</searchSorted> }
```

```yaml case
name: with allowUnsorted, side keeps its meaning and texts are ordered as texts
doenetML: <p><searchSorted allowUnsorted target="2">3 2 1 2 2</searchSorted> <searchSorted allowUnsorted side="right" target="2">3 2 1 2 2</searchSorted> <searchSorted allowUnsorted type="text" target="cherry">pear apple cherry</searchSorted></p>
expect: { shows: "2 5 2" }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: items a reader can put out of order are an info at load, and the place comes back once they are in order
doenetML: <mathInput name="mi" prefill="2"/><setup><list type="number" name="nl">1 $mi 5</list></setup><p><searchSorted target="4">1 $mi 5</searchSorted> <searchSorted target="4">$nl</searchSorted></p>
expect: { shows: "[2] 3 3", diagnostics: [{ level: info, marks: <searchSorted target="4">1 $mi 5</searchSorted> }, { level: info, marks: <searchSorted target="4">$nl</searchSorted> }] }
steps:
    - do: typeMath
      name: mi
      value: "9"
      expect:
          shows: "[9] 0 0"
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "[3] 3 3" }
    - do: typeMath
      name: mi
      value: "0"
      expect:
          shows: "[0] 0 0"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<searchSorted target=\"4\">1 $mi 5</searchSorted>"'
            - 'no info at "<searchSorted target=\"4\">$nl</searchSorted>"'
    cells:
        ref: "#4179"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<searchSorted target=\"4\">1 $mi 5</searchSorted>"'
            - 'no info at "<searchSorted target=\"4\">$nl</searchSorted>"'
```

```yaml case
name: an entry of a list of numbers with no value goes after the others, so before one it is out of order, and so are two others out of order around it
principle: [searchSorted.unsorted, LISTS-2.5, VALUES-1.1]
doenetML: |
    <setup><list name="a" type="number">x x 1 9</list><list name="b" type="number">1 x 9</list><list name="c" type="number">9 x 1</list><list name="d" type="number">1 9 x</list></setup>
    <p name="p"><searchSorted target="10">$a</searchSorted> <searchSorted target="4">$b</searchSorted> <searchSorted target="4">$c</searchSorted></p><p name="q"><searchSorted allowUnsorted target="10">$a</searchSorted> <searchSorted target="10">$d</searchSorted></p>
expect:
    showsOf: [{ name: p, shows: "0 0 0" }, { name: q, shows: "3 3" }]
    diagnostics:
        - { level: warning, marks: <searchSorted target="10">$a</searchSorted> }
        - { level: warning, marks: <searchSorted target="4">$b</searchSorted> }
        - { level: warning, marks: <searchSorted target="4">$c</searchSorted> }
expectedFailures:
    js:
        ref: "#4540"
        reason: "an entry with no value takes no part in the order, so 5 and 2 with no warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "<searchSorted target=\"10\">$a</searchSorted>"'
            - 'after the load: no warning at "<searchSorted target=\"4\">$b</searchSorted>"'
    cells:
        ref: "#5772"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<searchSorted target=\"10\">$a</searchSorted>"'
            - 'after the load: no warning at "<searchSorted target=\"4\">$b</searchSorted>"'
            - 'after the load: no warning at "<searchSorted target=\"4\">$c</searchSorted>"'
```

```yaml case
name: several targets among items out of order each give 0, with one warning, and allowUnsorted leaves the list it reads as it is
principle: [searchSorted.unsorted, DIAGNOSTICS-2.4]
doenetML: |
    <setup><list name="u" type="number">9 1 5</list></setup>
    <p><searchSorted target="1 5 9">$u</searchSorted>|<searchSorted allowUnsorted target="1 5 9">$u</searchSorted>|$u</p>
expect: { shows: "0, 0, 0|1, 2, 3|9, 1, 5", diagnostics: [{ level: warning, marks: <searchSorted target="1 5 9">$u</searchSorted> }] }
```

## Diagnostics

### searchSorted.nothing-to-search: with no items, it gives 0, with a warning, or an info when a value decides

**Statement.** A searchSorted with no items gives `0` for each target, which is no place. It is a
warning at the searchSorted when the DoenetML shows it has no items, and an info when its items come
from a value that can change and could be none (DIAGNOSTICS-2.9).

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a warning
doenetML: <p>a<searchSorted target="2"/>b</p><list name="e"/><p>c<searchSorted target="2">$e</searchSorted>d</p>
expect:
    shows: "a0b c0d"
    diagnostics:
        - { level: warning, marks: <searchSorted target="2"/> }
        - { level: warning, marks: <searchSorted target="2">$e</searchSorted> }
expectedFailures:
    js:
        ref: "#4181"
        reason: "no items written is an info, i0049, not a warning"
        fails:
            - 'after the load: no warning at "<searchSorted target=\"2\"/>"'
            - 'after the load: no warning at "<searchSorted target=\"2\">$e</searchSorted>"'
            - 'after the load: unexpected info doenet-i0049 at "<searchSorted target=\"2\"/>"'
            - 'after the load: unexpected info doenet-i0049 at "<searchSorted target=\"2\">$e</searchSorted>"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: items from an input, which may be none, are an info at load
doenetML: <mathInput name="mi" list prefill="1"/><p>c<searchSorted target="2">$mi</searchSorted>d</p>
expect: { shows: "[1] c2d", diagnostics: [{ level: info, marks: <searchSorted target="2">$mi</searchSorted> }] }
steps:
    - do: typeMath
      name: mi
      value: ""
      expect:
          shows: "[] c0d"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: no info at "<searchSorted target=\"2\">$mi</searchSorted>"'
    cells:
        ref: "#4179"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<searchSorted target=\"2\">$mi</searchSorted>"'
```

```yaml case
name: with nothing to search, several targets each give 0, with one warning, and so with allowUnsorted
principle: [searchSorted.nothing-to-search, DIAGNOSTICS-2.4]
doenetML: |
    <setup><list name="e" type="number"/></setup>
    <p><searchSorted target="1 2 3"/>|<searchSorted allowUnsorted target="2">$e</searchSorted></p>
expect:
    shows: "0, 0, 0|0"
    diagnostics: [{ level: warning, marks: <searchSorted target="1 2 3"/> }, { level: warning, marks: <searchSorted allowUnsorted target="2">$e</searchSorted> }]
expectedFailures:
    js:
        ref: "#4181"
        reason: "an info, not a warning"
        fails:
            - 'after the load: no warning at "<searchSorted target=\"1 2 3\"/>"'
            - 'after the load: no warning at "<searchSorted allowUnsorted target=\"2\">$e</searchSorted>"'
            - 'after the load: unexpected info doenet-i0049 at "<searchSorted target=\"1 2 3\"/>"'
            - 'after the load: unexpected info doenet-i0049 at "<searchSorted allowUnsorted target=\"2\">$e</searchSorted>"'
    cells:
        ref: "#5773"
        reason: "no warning with several targets"
        fails:
            - 'after the load: no warning at "<searchSorted target=\"1 2 3\"/>"'
```

### searchSorted.no-target: with no `target`, it is an error

**Statement.** A searchSorted can't work without a `target`: one with none written is an error at the
searchSorted, with an error box in its place (DIAGNOSTICS-2.1).

```yaml case
name: no target is an error at the tag, an error box in its place
doenetML: <p><searchSorted>1 3 5</searchSorted></p>
expect:
    shows: ⟦⟧
    diagnostics:
        - { level: error, marks: <searchSorted>1 3 5</searchSorted> }
expectedFailures:
    js:
        ref: "#5235"
        reason: "0, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<searchSorted>1 3 5</searchSorted>"'
            - 'after the load: unexpected warning doenet-w0134 at "<searchSorted>1 3 5</searchSorted>"'
    cells:
        ref: "#5235"
        reason: "0, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<searchSorted>1 3 5</searchSorted>"'
            - 'after the load: unexpected warning doenet-w0134 at "<searchSorted>1 3 5</searchSorted>"'
```
