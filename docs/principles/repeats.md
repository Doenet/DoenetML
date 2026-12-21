# Repeats

`<repeat>` and `<repeatForSequence>`: content written once per item.

Part of the [DoenetML principles](README.md). `REPEATS-1.n` are Tier 1, author guarantees;
`REPEATS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core
and the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a
blank. A diagnostic is given by its level and the text it marks; its
code is today's (DIAGNOSTICS' Tier 3 note).

---

### REPEATS-1.1: a repeat writes its content once per item; `valueName` and `indexName` are per iteration

**Rule.** What is written inside a repeat is shown once for each item of its `for` (or each
number of a `<repeatForSequence>`), in order. In the k-th iteration, `$v`, the repeat's
`valueName`, is item k, and `$i`, its `indexName`, is k. Any other reference written inside keeps
the meaning it has where it is written. That holds for references inside the items the repeat
goes over, too: when an item holds a reference with the same name as the `valueName`, the
reference keeps its own meaning, and the repeat doesn't take it over. So a copy of an item
changes what its original changes. A `valueName` and an `indexName` of one name are one error, at
the `indexName`: the repeat is made as if the `indexName` weren't written (DIAGNOSTICS-2.8), so
`$v` is the value.

**Examples.**
| Written | Result |
|---|---|
| `<repeat for="x y z" valueName="v" indexName="i"><p>$i: $v</p></repeat>` | shows `1: x`, `2: y`, `3: z` |
| `<text name="a">hi</text><repeat for="1 2" valueName="v"><p>$a $v</p></repeat>` | shows `hi`, `hi 1`, `hi 2` |
| `<list name="m">11 22 33 44</list><repeatForSequence from="2" to="3" valueName="i" name="rounded"><math>$m[$i]</math></repeatForSequence><p><repeat for="$rounded" valueName="i">$i</repeat></p>` | the `<p>` shows `22, 33`: each item's `$i` is still `rounded`'s index, 2 then 3 |
| `<repeatForSequence from="1" to="2" valueName="v" indexName="v"><p>$v</p></repeatForSequence>` | one error, at `indexName="v"`: shows `1`, `2`, then an error box |

**Exceptions.** Names written inside an iteration are reached from outside only through the
repeat: NAMES-1.4. A `valueName` written on a copy of a repeat: NAMES-1.5.

**Why.** Read as the outer repeat's `i`, the `$i` inside an item would mean the item it sits
inside, which is circular.

**Related.** REPEATS-1.2, NAMES-1.4, NAMES-1.5, LISTS-1.1, DIAGNOSTICS-2.8.

**Status.** Known violations: #3189 (a `valueName` and an `indexName` of one name are a warning at
the repeat and an error at each `$v`).

**Cases.**

```yaml case
name: the content is written once per item, with its value and index
doenetML: '<repeat for="x y z" valueName="v" indexName="i"><p>$i: $v</p></repeat>'
expect: { shows: "1: x 2: y 3: z" }
```

```yaml case
name: a reference written inside keeps the referent it had where it was written
doenetML: <text name="a">hi</text><repeat for="1 2" valueName="v"><p>$a $v</p></repeat>
expect: { shows: hi hi 1 hi 2 }
```

```yaml case
name: a reference inside an item keeps its meaning, though it shares the value's name
doenetML: <list name="m">11 22 33 44</list><repeatForSequence from="2" to="3" valueName="i" name="rounded"><math>$m[$i]</math></repeatForSequence><p name="p"><repeat for="$rounded" valueName="i">$i</repeat></p>
expect: { shows: "11, 22, 33, 44 22, 33 22, 33" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <repeat> whose for is another repeat is cells-unsupported: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$rounded\"'
```

```yaml case
name: a value and an index of one name are one error at the attribute
doenetML: <repeatForSequence from="1" to="2" valueName="v" indexName="v"><p>$v</p></repeatForSequence>
expect:
    shows: 1 2 ⟦⟧
    diagnostics:
        - { level: error, marks: indexName="v" }
expectedFailures:
    js:
        ref: "#3189"
        reason: "a warning at the repeat, then an error at each `$v`, with a box in each iteration"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "indexName=\"v\""'
            - 'after the load: unexpected error doenet-e0105 at "$v"'
            - 'after the load: unexpected warning doenet-w0189 at "<repeatForSequence from=\"1\" to=\"2\"'
    cells:
        ref: "#3163"
        reason: "one error, but at the whole tag, with a box in place of the repeat"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "indexName=\"v\""'
            - 'after the load: unexpected error cells-bad-attribute-value at "<repeatForSequence from=\"1\" to=\"2\"'
```

```yaml case
name: names written in an iteration are its own, and a reference to outside keeps its referent
doenetML: |
    <p><repeatForSequence name="r" from="3" to="4" valueName="n"><math simplify><number extend="$n" name="b" /> + $b + $a</math></repeatForSequence></p>
    <math name="a">x</math>
expect:
    shows: "x + 6, x + 8 x"
    references:
        - { ref: "$r[2].b", value: 4 }
```

```yaml case
name: an inner repeat's range may read the outer repeat's value
doenetML: <p><repeatForSequence from="1" to="3" valueName="b"><repeatForSequence from="1" to="$b" valueName="a"><math>($a, $b)</math></repeatForSequence></repeatForSequence></p>
expect: { shows: "(1, 1), (1, 2), (2, 2), (1, 3), (2, 3), (3, 3)" }
```

```yaml case
name: an iteration referenced elsewhere keeps the value it was written with
doenetML: |
    <p><repeatForSequence from="1" to="5" valueName="i" name="r"><number>$i</number></repeatForSequence></p>
    <p><m name="m1">x_3 = $r[3]</m></p>
    <p>$m1</p>
expect: { shows: "1, 2, 3, 4, 5 x_3 = 3 x_3 = 3" }
```

### REPEATS-1.2: `$r[k]` is iteration k, and `$r[k].x` is the `x` inside it

**Rule.** An index after a repeat selects an iteration, and a name after that reaches what is
written inside it. The index can come from a value (`$r[$n]`). Repeats nest, with one index per
level: `$a[2].b[3].c` is the `c` in iteration 3 of the repeat `b` in iteration 2 of `a`. An
iteration that holds just one repeat passes the next index to it, so `$r[2][1]` is iteration 1 of
the repeat inside iteration 2 of `r`. An index never selects a component among those an iteration
holds: name it instead.

**Examples.**
| Written | Result |
|---|---|
| `<repeat name="r" for="a b c" valueName="v"><text name="t">$v!</text></repeat><p>$r[2].t</p>` | the `<p>` shows `b!` |
| the same `r`, then `<mathInput name="n" prefill="2"/><p>$r[$n].t</p>` | the `<p>` shows `b!`; typing `3` shows `c!` |
| `<repeat name="r" for="1 2" valueName="i"><repeat name="s" for="x y" valueName="j"><math name="m">$i $j</math></repeat></repeat><p>$r[2].s[1].m</p><p>$r[2][1]</p>` | both `<p>`s show `2 x` |

**Exceptions.** An index past the last iteration: DIAGNOSTICS-2.2. An index after a component
that holds several: NAMES-1.3.

**Related.** REPEATS-1.1, NAMES-1.3, NAMES-1.4.

**Status.** Holds.

**Cases.**

```yaml case
name: an index selects an iteration, and a name after it what is inside
doenetML: <repeat name="r" for="a b c" valueName="v"><text name="t">$v!</text></repeat><p>$r[2].t</p>
expect: { shows: "a!, b!, c! b!" }
```

```yaml case
name: the index can come from a value
doenetML: <repeat name="r" for="a b c" valueName="v"><text name="t">$v!</text></repeat><mathInput name="n" prefill="2"/><p>$r[$n].t</p>
expect: { shows: "a!, b!, c! [2] b!" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "a!, b!, c! [3] c!" }
```

```yaml case
name: nested repeats take one index per level
doenetML: <repeat name="r" for="1 2" valueName="i"><repeat name="s" for="x y" valueName="j"><math name="m">$i $j</math></repeat></repeat><p>$r[2].s[1].m</p><p>$r[2][1]</p>
expect: { shows: "1x, 1y, 2x, 2y 2x 2x" }
expectedFailures:
    cells:
        ref: "#3794"
        reason: "$r[2][1], an index into the repeat an iteration holds, is cells-uncopyable-type: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$r[2][1]"'
```

```yaml case
name: an iteration may read a name in a repeat written after it
doenetML: |
    <repeatForSequence name="r1" from="1" to="3" valueName="n"><math>($n, $r2[3].n2)</math></repeatForSequence>
    <repeatForSequence name="r2" from="4" to="6" valueName="n"><number extend="$n" name="n2" /></repeatForSequence>
expect: { shows: "(1, 6), (2, 6), (3, 6) 4, 5, 6" }
```

```yaml case
name: an extend or a reference reaches into nested repeats inside a paragraph, by name or by index
doenetML: |
    <p><repeatForSequence from="1" to="3" valueName="i" name="a"><repeatForSequence from="1" to="3" valueName="j" name="b"><number name="c">$i + 3$j</number></repeatForSequence></repeatForSequence></p>
    <number extend="$a[2].b[3]" />
    <number extend="$a[2].b[3].c" />
    <number extend="$a[2][3]" />
    <number extend="$a[2][3].c" />
    <number>$a[2][3]</number>
    <number>$a[2].b[3].c</number>
    <p>$a[2].b[3] $a[2][3].c</p>
expect: { shows: "4, 7, 10, 5, 8, 11, 6, 9, 12 11 11 11 11 11 11 11 11" }
expectedFailures:
    cells:
        ref: "#3794"
        reason: "$a[2][3], an index into the repeat an iteration holds, is cells-not-indexable: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-not-indexable at "$a[2][3]"'
            - 'after the load: unexpected error cells-not-indexable at "$a[2][3].c"'
```

```yaml case
name: an iteration taken by an index from an input is shown in an m, and follows the input
doenetML: |
    <mathInput name="n" prefill="3" />
    <p><repeatForSequence from="1" to="5" valueName="i" name="r"><number>$i</number></repeatForSequence></p>
    <p><m>x = $r[$n]</m></p>
expect: { shows: "[3] 1, 2, 3, 4, 5 x = 3" }
steps:
    - do: typeMath
      name: n
      value: "5"
      expect: { shows: "[5] 1, 2, 3, 4, 5 x = 5" }
expectedFailures:
    cells:
        ref: "#3794"
        reason: "$r[$n] outside a math is cells-unsupported: the m shows x = alone"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "$r[$n]"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "$r[$n]"'
```

```yaml case
name: each iteration may read the one before it
doenetML: |
    <list name="vals">1 2 3 4 5 6 7 8 9 10 11 12</list>
    <p><repeatForSequence from="1" to="12" valueName="i" name="cumSums"><number><conditionalContent><case condition="$i=1">$vals[1]</case><else>$cumSums[$i-1] + $vals[$i]</else></conditionalContent></number></repeatForSequence></p>
expect: { shows: "1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12 1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 66, 78" }
expectedFailures:
    cells:
        ref: "#3796"
        reason: "a <conditionalContent> inside a number is cells-unsupported: an error box in each iteration"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<number><conditionalContent>'
```

### REPEATS-1.3: a shorter repeat hides iterations; a longer one brings them back as they were

**Rule.** When a repeat has fewer items, its extra iterations are withheld, not destroyed. When it
has more again, they come back with what the reader did in them: what was typed, answered,
dragged, and what a selection inside picked. That holds through a reload while they are withheld,
and when the repeat goes to no items and back.

The reader's work in an iteration stays with its position. When the items change, rather than
their number, nothing follows an item to its new position: iteration k keeps the work done in
iteration k. A change that rebuilds every iteration (a changed `exclude`, a component in the `for`
replaced by another) may lose the reader's work in all of them, and that is accepted.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="2"/><repeatForSequence name="r" from="1" to="$n" valueName="v"><mathInput name="mi"/></repeatForSequence>` | two empty inputs. Type `x` in the second (`$r[2].mi`), then `n` = 1: one input. `n` = 2: the second shows `x` again. `n` = 0, a reload, then `n` = 2: the second still shows `x` |
| `<mathInput name="a" prefill="1"/><repeat name="r" for="$a 5" valueName="v"><p>$v: <mathInput name="mi"/></p></repeat>` | shows `[1] 1: [] 5: []`. Type `x` in the first (`$r[1].mi`), then `a` = 7: shows `[7] 7: [x] 5: []`, the `x` staying with the first iteration |

**Related.** SAVING-1.1, CHOICES-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a shorter repeat hides iterations, and a longer one brings them back as they were
doenetML: <mathInput name="n" prefill="2"/><repeatForSequence name="r" from="1" to="$n" valueName="v"><mathInput name="mi"/></repeatForSequence>
expect: { shows: "[2] [], []" }
steps:
    - do: typeMath
      name: r[2].mi
      value: x
      expect: { shows: "[2] [], [x]" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] []" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [], [x]" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0]" }
    - do: reload
      expect: { shows: "[0]" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [], [x]" }
expectedFailures:
    cells:
        ref: "#3795"
        reason: "an iteration withheld at a reload comes back empty: its input's value is not saved"
        fails:
            - "after step 6 (typeMath): shows"
```

```yaml case
name: the reader's work stays with an iteration's position when the items change
doenetML: '<mathInput name="a" prefill="1"/><repeat name="r" for="$a 5" valueName="v"><p>$v: <mathInput name="mi"/></p></repeat>'
expect: { shows: "[1] 1: [] 5: []" }
steps:
    - do: typeMath
      name: r[1].mi
      value: x
      expect: { shows: "[1] 1: [x] 5: []" }
    - do: typeMath
      name: a
      value: "7"
      expect: { shows: "[7] 7: [x] 5: []" }
    - do: reload
      expect: { shows: "[7] 7: [x] 5: []" }
```

```yaml case
name: an answer in a withheld iteration comes back submitted, through a reload
doenetML: |
    <mathInput name="n" prefill="2" />
    <repeatForSequence valueName="v" length="$n" name="r"><p>$v + $v = <answer name="ans">2$v</answer></p></repeatForSequence>
expect: { shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]" }
steps:
    - do: typeMath
      name: r[2].ans
      value: "4"
      expect: { shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]" }
    - do: submit
      name: r[2].ans
      expect:
          shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]"
          references:
              - { ref: "$r[2].ans.creditAchieved", value: 1 }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1 + 1 = [answer]" }
    - do: reload
      expect: { shows: "[1] 1 + 1 = [answer]" }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] 1 + 1 = [answer] 2 + 2 = [answer]"
          references:
              - { ref: "$r[2].ans.creditAchieved", value: 1 }
              - { ref: "$r[2].ans.submittedResponse", value: 4 }
expectedFailures:
    cells:
        ref: "#3795"
        reason: "the iteration withheld at the reload comes back never submitted"
        fails:
            - "after step 5 (typeMath): $r[2].ans.creditAchieved is"
            - "after step 5 (typeMath): $r[2].ans.submittedResponse is"
```

### REPEATS-2.1: a repeat's `for` holds one type, decided at load

**Rule.** The items of a `for` are found as a `<sort>`'s are (LISTS-2.5): literal text is cut into
items (LISTS-1.6), a list or a collection is its items, a `<group>` or iteration holding one
component stands for that component, and one holding several is one item. The items have one
type, found from the DoenetML (TYPES-1.1); items of more than one type are an error at load, at
the `for`, shown in place of the iterations.
- Integer, number and math count as one type, and `$v` is the widest present.
- Several components held together are content, so they share a `for` with `<p>`s.
- `type` types the literals and, when written, every item.
- So `$v` has one type in every iteration, and what is written inside is checked at load like any
  other reference.
- A name after `$v`, when the items each hold several components, follows CHOICES-1.5: `$v.P`
  names the `P` of each item when every item names one, with one type. When an item names none,
  `$v.P` is an error at load in every iteration; two types are an error too. A repeat's
  iterations name the same components, so a repeat over another repeat goes over records.

**Examples.**
| Written | Result |
|---|---|
| `<text name="t">hi</text><repeat for="2 $t" valueName="v"><p>$v</p></repeat>` | an error at `for="2 $t"` (today `e0081`): shows `hi`, then an error box |
| the same, with `type="text"` on the repeat | shows `hi`, `2`, `hi` |
| `<number name="n">3</number><repeat for="$n x" valueName="v"><math>$v + 1</math></repeat>` | shows `3`, `3 + 1`, `x + 1` |
| `<group name="g"><text>a</text><text>b</text></group><repeat for="$g" valueName="v"><p>item: $v</p></repeat>` | one iteration: shows `ab`, `item: ab` |
| `<repeat name="data" for="1 2" valueName="k"><number name="P">$k^2</number><text name="L">P$k</text></repeat><repeat for="$data" valueName="d"><p>$d.P is labelled $d.L.</p></repeat>` | the second repeat shows `1 is labelled P1.` and `4 is labelled P2.` |
| `<group name="g1"><math name="P">1</math><text>a</text></group><group name="g2"><math>2</math><text>b</text></group><repeat for="$g1 $g2" valueName="d"><p>$d.P</p></repeat>` | an error at `$d.P` (today `e0093`): an error box in each iteration |

**Exceptions.** Graphical objects of different tags (a point and a line) are not one type: write a
repeat for each. A property after a collection is the collection's own, not each item's, so
every item's property is read with a repeat over it or by index (`$r[2].P`); a slice for every
item (`$r[:].P`) is not available: LISTS-2.3.

**Related.** LISTS-2.5, LISTS-1.6, TYPES-1.1, REFERENCES-2.2, CHOICES-1.5.

**Status.** Known violations: #2569 (`$r[2].d.P`, a name after the value from outside the
iteration, names nothing, and its suggestion names nothing either; a property after a repeat in
error adds a warning).

**Cases.**

```yaml case
name: items of more than one type are an error at load
doenetML: <text name="t">hi</text><repeat for="2 $t" valueName="v"><p>$v</p></repeat>
expect:
    shows: hi ⟦e0081⟧
    diagnostics:
        - { level: error, marks: for="2 $t", code: doenet-e0081 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no error: a math and a text in a for are iterated"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "for=\"2 $t\""'
```

```yaml case
name: type types the literals and every item
doenetML: <text name="t">hi</text><repeat for="2 $t" type="text" valueName="v"><p>$v</p></repeat>
expect: { shows: hi 2 hi }
```

```yaml case
name: a number and a math are one type, and the value is a math
doenetML: <number name="n">3</number><repeat for="$n x" valueName="v"><math>$v + 1</math></repeat>
expect: { shows: "3 3+1, x+1" }
```

```yaml case
name: a group of several is one item
doenetML: '<group name="g"><text>a</text><text>b</text></group><repeat for="$g" valueName="v"><p>item: $v</p></repeat>'
expect: { shows: "ab item: ab" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a group of several in for is iterated child by child"
        fails:
            - "after the load: shows"
```

```yaml case
name: a repeat over another repeat goes over records
doenetML: <repeat name="data" for="1 2" valueName="k"><number name="P">$k^2</number><text name="L">P$k</text></repeat><repeat for="$data" valueName="d"><p>$d.P is labelled $d.L.</p></repeat>
expect: { shows: "1 P1, 4 P2 1 is labelled P1. 4 is labelled P2." }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <repeat> whose for is another repeat is cells-unsupported, and $d.P is cells-unknown-prop: error boxes"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$d.P"'
            - 'after the load: unexpected error cells-unknown-prop at "$d.L"'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$data\" valueName=\"d\"><'
```

```yaml case
name: a name after the value that an item lacks is an error at load
doenetML: <group name="g1"><math name="P">1</math><text>a</text></group><group name="g2"><math>2</math><text>b</text></group><repeat for="$g1 $g2" valueName="d"><p>$d.P</p></repeat>
expect:
    shows: 1a 2b ⟦e0093⟧ ⟦e0093⟧
    diagnostics:
        - { level: error, marks: $d.P, code: doenet-e0093 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: 'for="$g1 $g2", two references, is cells-unsupported: an error box'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$g1 $g2\" valueName=\"d\"'
```

```yaml case
name: "an index into a shuffle in a for is one of its items, of their type"
doenetML: <shuffle name="sh"><boolean>true</boolean><boolean>true</boolean></shuffle><repeat for="$sh[2] $sh[1]" valueName="v"><p><list>$v</list></p></repeat>
expect:
  shows: "true, true true true"
expectedFailures:
  cells:
    ref: "#3858"
    reason: "a for of several references, or of an index, is unsupported"
    fails:
      - "after the load: shows"
      - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$sh[2] $sh[1]\" valueName='
```

```yaml case
name: "an index beside a text in a for is an error, as the whole collection is"
doenetML: <text name="t">hi</text><sort name="so">3 1 2</sort><repeat for="$so[2] $t" valueName="v"><p>$v</p></repeat>
expect:
  shows: "hi 1, 2, 3 ⟦e0081⟧"
  diagnostics:
    - { level: error, marks: 'for="$so[2] $t"', code: doenet-e0081 }
expectedFailures:
  cells:
    ref: "#3858"
    reason: "a for of several references, or of an index, is unsupported"
    fails:
      - 'after the load: no error at "for=\"$so[2] $t\""'
      - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$so[2] $t\" valueName=\"v\'
```

```yaml case
name: "an index into a sort of maths in a for of type text is an error"
doenetML: <sort name="so">3 1 2</sort><repeat type="text" for="$so[2]" valueName="v"><p>$v</p></repeat>
expect:
  shows: "1, 2, 3 ⟦e0081⟧"
  diagnostics:
    - { level: error, marks: 'for="$so[2]"', code: doenet-e0081 }
expectedFailures:
  cells:
    ref: "#3858"
    reason: "a for of several references, or of an index, is unsupported"
    fails:
      - 'after the load: no error at "for=\"$so[2]\""'
      - 'after the load: unexpected error cells-unsupported at "<repeat type=\"text\" for=\"$so[2]\" '
```

---

## Tier 3

- **`fixed="false"` on a repeat** lets a reader drag its value and index (#2229). The reference
  pages don't document it.
- **Whether the JavaScript core reuses or rebuilds an iteration** when the `for` changes, and
  whether it builds a repeat of single values as one list component, are not something an author
  can tell apart (PLACEMENT's Tier 3, LISTS-2.2). Its tests of a repeat that once rebuilt without
  end (#2319), and of documents that once crashed it, pin how it is built.
- **The typed list tags** (`<mathList>`, `<numberList>`, …) in a `for` are lists like `<list>`, and
  are being phased out.
