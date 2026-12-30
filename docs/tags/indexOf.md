# `<indexOf>`

What an `<indexOf>` makes: for each value of its `target`, the position of the first of its items
equal to it, or `0`. This is a tag spec ([README](README.md)): each statement has an id from what
it says, and under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles':

- **A target that isn't among the items** gives `0` (LISTS-2.12).
- **Its items** are found as a `<list>`'s are, with one type decided at load, and compare as
  LISTS-2.5 says: by value where both have one (`1/2` equals `0.5`), else by their text; a blank
  equals nothing, and so does `NaN`, another `NaN` included. Plain text is maths, as its target is, unless `type` says otherwise (TYPES-2.6),
  and a `type` written converts an item of another value type, as on a `<list>` (LISTS-2.5).
  A `<group>` of several components is one item, which can't be compared: an error at the indexOf
  (LISTS-2.5).
- **Its result** follows how `target` is written: one number for a target of one value, which a
  math, a boolean or an index reads (`$l[$io]`), and a list for several values or a reference to a
  collection (LISTS-1.3).

## The positions

### indexOf.first-position: the position of the first item equal to the target, counted from 1

**Statement.** An indexOf gives the position, counted from 1 in the order written, of the first
of its items equal to the target. A target that is no item gives `0`. With `type="text"` the items
and the target are texts, equal only when they are the same text, case included; with
`type="boolean"`, booleans. Points and vectors are compared whole, as `=` compares them: among
points, `target="(2,0)"` finds the point (2, 0), and `target="2"`, which is no point, gives `0`. Its
items are
the values written, text beside a component included, and the values a list or repeat among them
makes (LISTS-2.5).
A target that is `NaN`, a number with no value, equals nothing, an item that is `NaN` included, so
it gives `0` (LISTS-2.5, decided on #3250).

```yaml case
name: the first position of an equal item, counted from 1
doenetML: <p><indexOf target="3">1 3 5 3</indexOf> <indexOf target="1/2">0.5 1</indexOf> <indexOf target="b">a b c</indexOf></p>
expect: { shows: "2 1 2" }
```

```yaml case
principle: LISTS-2.5
name: a NaN target equals no item, an item that is NaN included, so it gives 0
doenetML: <setup><number name="n">x</number></setup><p name="p"><indexOf target="$n">$n y</indexOf> <indexOf target="$n">1 $n</indexOf></p>
expect: { showsOf: [{ name: p, shows: "0 0" }] }
```

```yaml case
name: texts are equal only when they are the same text
doenetML: <p><indexOf type="text" target="Cal">Ann Bob Cal</indexOf> <indexOf type="text" target="B">a b</indexOf></p>
expect: { shows: "3 0" }
```

```yaml case
name: booleans with type boolean
doenetML: <p><indexOf type="boolean" target="true"><boolean>false</boolean><boolean>true</boolean></indexOf></p>
expect: { shows: "2" }
```

```yaml case
name: plain text is read as the type written, beside a list too
principle: [TYPES-2.6, LISTS-2.5]
doenetML: |
    <setup><list name="n" type="text">Ann Bob</list></setup>
    <p><indexOf type="number" target="4">3 1 4</indexOf>|<indexOf type="boolean" target="true">false true false</indexOf>|<indexOf type="text" target="Bob">$n Z</indexOf> <indexOf type="text" target="Z">$n Z</indexOf></p>
expect: { shows: "3|2|2 3" }
```

```yaml case
principle: LISTS-2.5
name: points and vectors are compared whole, and a number equals none of them
doenetML: |
    <setup><list name="pl" type="point">(3,1) (1,2) (2,0)</list><list name="vl" type="vector">(3,1) (1,2)</list><point name="P">(1,2)</point></setup>
    <p name="p"><indexOf target="(2,0)">$pl</indexOf> <indexOf target="2">$pl</indexOf> <indexOf target="(2,1)">$pl</indexOf> <indexOf target="$P">$pl</indexOf></p>
    <p name="q"><indexOf target="(1,2)">$vl</indexOf> <indexOf target="1">$vl</indexOf> <indexOf target="(1,2)"><point>(3,1)</point><point>(1,2)</point></indexOf></p>
expect: { showsOf: [{ name: p, shows: "3 0 0 2" }, { name: q, shows: "2 0 2" }] }
expectedFailures:
    js:
        ref: "#5328"
        reason: "a point is found by its first coordinate alone"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
    cells:
        ref: "#5328"
        reason: "points and vectors are refused"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<indexOf target=\"(2,0)\">$pl</indexOf>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<indexOf target=\"2\">$pl</indexOf>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<indexOf target=\"(2,1)\">$pl</indexOf>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<indexOf target=\"$P\">$pl</indexOf>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<indexOf target=\"(1,2)\">$vl</indexOf>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<indexOf target=\"1\">$vl</indexOf>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<indexOf target=\"(1,2)\"><point>(3,1)</point><point>(1,2)</point></indexOf>"'
```

```yaml case
principle: LISTS-2.5
name: a blank is equal to nothing, and still counts in the position
doenetML: <p><indexOf target="3"><math/><number>3</number></indexOf> <indexOf target="1"><math/><number>3</number></indexOf></p>
expect: { shows: "2 0" }
```

```yaml case
principle: LISTS-2.5
name: values written beside a component are items too
doenetML: <p><indexOf target="2"><number>5</number> 2</indexOf></p>
expect: { shows: "2" }
expectedFailures:
    js:
        ref: "#4182"
        reason: "text beside a component is ignored, with w0015"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0015 at "<indexOf target=\"2\"><number>5</number> 2</indexOf>"'
```

```yaml case
principle: LISTS-2.5
name: the values a repeat makes are items
doenetML: <p><indexOf target="2"><repeatForSequence length="3" valueName="v"><number>$v</number></repeatForSequence></indexOf></p>
expect: { shows: "2" }
```

```yaml case
name: a position reads another list's entry by an index
doenetML: |
    <setup>
        <list type="text" name="symbols">H He Li Be</list>
        <list type="number" name="masses">1.008 4.003 6.94 9.012</list>
        <indexOf name="which" type="text" target="Li">$symbols</indexOf>
    </setup>
    <p>$masses[$which]</p>
expect: { shows: "6.94" }
```

```yaml case
principle: LISTS-2.4
name: a group of one stands for its component
doenetML: <p><indexOf target="2"><group><number>2</number></group><number>3</number></indexOf></p>
expect: { shows: "1" }
```

```yaml case
principle: LISTS-2.5
name: "a group of several is one item, which can't be compared: an error at the indexOf"
doenetML: <indexOf target="2"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></indexOf><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <indexOf target="2"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></indexOf> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<indexOf target=\"2\"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></indexOf>"'
```

```yaml case
name: true is found among maths as any word is
principle: TYPES-2.6
doenetML: <p><indexOf target="true">a true</indexOf> <indexOf target="hello">a hello</indexOf> <indexOf target="b">a b</indexOf></p>
expect: { shows: "2 2 2" }
expectedFailures:
    cells:
        ref: "#5253"
        reason: "0: true is not found among maths"
        fails:
            - "after the load: shows"
```

### indexOf.targets: one position for each target, in the order of the targets

**Statement.** A `target` of several values, or a reference to a collection, gives one position
for each of its values, in their order, so `target="$wanted"` gives a position for each entry of
`wanted`, and `target="2 $wanted"` one for `2` before them; a `target` of one value gives one number (LISTS-1.3).

```yaml case
name: one position for each target
doenetML: <list type="text" name="wanted">Cal Ann Eve</list><p><indexOf type="text" target="$wanted">Ann Bob Cal Dee</indexOf></p><p><indexOf target="3 1">1 3 5</indexOf></p>
expect: { shows: "Cal, Ann, Eve 3, 1, 0 2, 1" }
```

```yaml case
name: a target written with a space is two targets, and a text referenced is one
doenetML: <setup><text name="w">New York</text></setup><p><indexOf type="text" target="New York"><text>Boston</text><text>New York</text></indexOf> <indexOf type="text" target="$w"><text>Boston</text><text>New York</text></indexOf></p>
expect: { shows: "0, 0 2" }
```

```yaml case
name: an empty list of targets gives no positions
doenetML: <setup><list name="none"/></setup><p>a<indexOf target="$none">1 2</indexOf>b</p>
expect: { shows: "ab" }
```

```yaml case
name: an empty target is an empty list of targets, and gives nothing, with no diagnostic
doenetML: <p>a<indexOf target="">1 2</indexOf>b</p>
expect: { shows: "ab" }
```

```yaml case
name: a target that is one reference to a list of any type, a sequence, an indexOf, an extend or a list cut by maxNumber gives one position for each of its values
doenetML: |
    <setup><sequence name="s" from="1" to="3"/><list name="n" type="number">2 3 1</list><list name="t" type="text">b c</list><list name="m" type="math">x 2</list><list name="b" type="boolean">true false</list><sequence name="le" type="letters" from="b" to="d"/><list name="e" extend="$n"/><list name="c" type="number" maxNumber="2">3 1 2</list></setup>
    <p name="p"><indexOf name="i" target="$s">$n</indexOf>|<indexOf target="$i">1 2 3</indexOf>|<indexOf type="text" target="$t">a b c</indexOf>|<indexOf target="$t">a b c</indexOf>|<indexOf type="math" target="$m">2 x</indexOf>|<indexOf type="boolean" target="$b">false true</indexOf>|<indexOf type="text" target="$le">a b c d</indexOf>|<indexOf target="$e">3</indexOf>|<indexOf target="$c">1 2 3</indexOf></p>
    <p name="q"><searchSorted target="$n">1 2 3</searchSorted>|<indexOf target="2 $n">1 2 3</indexOf>|<indexOf target="$n $c">1 2 3</indexOf>|<indexOf target="$n[2]">1 2 3</indexOf></p>
expect: { showsOf: [{ name: p, shows: "3, 1, 2|3, 1, 2|2, 3|2, 3|2, 1|2, 1|2, 3, 4|0, 1, 0|3, 1" }, { name: q, shows: "2, 3, 1|2, 2, 3, 1|2, 3, 1, 3, 1|3" }] }
expectedFailures:
    cells:
        ref: "#5359"
        reason: "a list beside another value is refused"
        fails:
            - "after the load: q shows"
            - 'unexpected error cells-bad-math at "<indexOf target=\"2 $n\">1 2 3</indexOf>"'
            - 'unexpected error cells-bad-math at "<indexOf target=\"$n $c\">1 2 3</indexOf>"'
```

```yaml case
name: a target that is a repeat of numbers gives one position for each iteration, and one that names nothing is an error at the reference
principle: LISTS-2.2
doenetML: |
    <setup><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat></setup>
    <p name="p"><indexOf target="$r">3 2 1</indexOf></p><p name="q"><indexOf target="$nothing">1 2 3</indexOf></p>
expect: { showsOf: [{ name: p, shows: "3, 2" }, { name: q, shows: "0⟦⟧" }], diagnostics: [{ level: error, marks: "$nothing" }] }
```

## As the document runs

### indexOf.follows: the positions follow the target and the items

**Statement.** When the target or an item changes, the positions are found again. A target that
is a blank equals no item, so it gives `0`.

```yaml case
name: the position follows the target, and a blank target gives 0
doenetML: <mathInput name="t" prefill="3"/><list type="number" name="l">1 3 5</list><setup><indexOf name="i" target="$t">$l</indexOf></setup><p>$i</p>
expect: { shows: "[3] 1, 3, 5 2" }
steps:
    - do: typeMath
      name: t
      value: "4"
      expect: { shows: "[4] 1, 3, 5 0" }
    - do: typeMath
      name: t
      value: "5"
      expect: { shows: "[5] 1, 3, 5 3" }
    - do: typeMath
      name: t
      value: ""
      expect: { shows: "[] 1, 3, 5 0" }
```

```yaml case
name: the position follows the items
doenetML: <mathInput name="mi" prefill="2"/><p><indexOf target="7">1 $mi 7</indexOf></p>
expect: { shows: "[2] 3" }
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect: { shows: "[7] 2" }
```

```yaml case
name: targets from a list follow its entries, a list in a case while it is shown, a blank while it isn't, and a list in an iteration
principle: [VALUES-1.2]
doenetML: |
    <mathInput name="mi" prefill="3"/><booleanInput name="bi"/><setup><list name="d" type="number">1 $mi</list></setup>
    <conditionalContent name="cc" condition="$bi"><list name="l" type="number">4 5</list></conditionalContent><setup><repeat name="r" for="1 2" valueName="v"><list name="q" type="number">$v 7</list><indexOf name="i" target="$q">7 1 2</indexOf></repeat></setup>
    <p name="p"><indexOf target="$d">1 2 3 4 5</indexOf>|<indexOf target="$cc.l">4 5</indexOf>|<indexOf target="$r[2].q">7 2</indexOf>|$r[1].i|$r[2].i</p>
expect: { showsOf: [{ name: p, shows: "1, 3|0|2, 1|2, 1|3, 1" }], diagnostics: &d [{ level: info, marks: $cc.l }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "1, 5|0|2, 1|2, 1|3, 1" }], diagnostics: *d } }
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: p, shows: "1, 5|1, 2|2, 1|2, 1|3, 1" }], diagnostics: *d } }
    - { do: setBoolean, name: bi, value: false, expect: { showsOf: [{ name: p, shows: "1, 5|0|2, 1|2, 1|3, 1" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.l"'
    cells:
        ref: "#5359, #5180"
        reason: "a list in a case or an iteration is read as one value, a blank, with a warning; no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "$cc.l"'
            - 'unexpected warning doenet-w0203 at "$cc.l"'
            - 'unexpected warning doenet-w0203 at "$r[2].q"'
            - "after step 1 (typeMath): p shows"
            - "after step 2 (setBoolean): p shows"
            - "after step 3 (setBoolean): p shows"
```

```yaml case
name: a position read from an iteration, in a number or an extend, is a blank while the iteration is gone, and is there again when it is back
principle: [VALUES-1.2, REPEATS-1.2]
doenetML: |
    <mathInput name="mi" prefill="2"/><setup><repeatForSequence name="r" from="1" to="$mi" valueName="v"><list name="q" type="number">$v 9</list><indexOf name="i" target="$q">9 1 2</indexOf></repeatForSequence></setup>
    <p name="p"><number>$r[2].i[1]</number>|<number extend="$r[2].i[1]"/>|$r[1].i</p>
expect: { showsOf: [{ name: p, shows: "3|3|2, 1" }], diagnostics: &d [{ level: info, marks: 'to="$mi"' }, { level: info, marks: "$r[2].i[1]" }, { level: info, marks: '<number extend="$r[2].i[1]"/>' }, { level: info, marks: "$r[1].i" }] }
steps:
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: p, shows: "＿|＿|2, 1" }], diagnostics: *d } }
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: p, shows: "3|3|2, 1" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3949, #3210"
        reason: "an info comes and goes with the value, instead of being there from the load; a number of a blank is NaN"
        fails:
            - 'no info at "to=\"$mi\""'
            - 'no info at "$r[2].i[1]"'
            - 'no info at "<number extend=\"$r[2].i[1]\"/>"'
            - 'no info at "$r[1].i"'
            - "after step 1 (typeMath): p shows"
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$mi\""'
```

```yaml case
name: an extend of an indexOf, a copy, and a copy pasted in a repeat that has a list of the name, search for the list the first names
principle: COPIES-1.6
doenetML: |
    <setup><list name="l" type="number">3 1</list><indexOf name="i" target="$l">1 2 3</indexOf><repeat name="r" for="1 2" valueName="v"><list name="l" type="number">$v 5</list><indexOf name="c" copy="$i"/></repeat></setup>
    <p name="p"><indexOf extend="$i"/>|<indexOf copy="$i"/>|$r[1].c|$r[2].c</p>
expect: { showsOf: [{ name: p, shows: "3, 1|3, 1|3, 1|3, 1" }] }
expectedFailures:
    cells:
        ref: "#5358"
        reason: "each is an error, as a list made into one thing"
        fails:
            - "after the load: p shows"
            - 'unexpected error doenet-e0064 at "<indexOf name=\"c\" copy=\"$i\"/>"'
            - 'unexpected error doenet-e0064 at "<indexOf extend=\"$i\"/>"'
            - 'unexpected error doenet-e0064 at "<indexOf copy=\"$i\"/>"'
```

## Diagnostics

### indexOf.nothing-to-search: with no items, it gives 0, with a warning, or an info when a value decides

**Statement.** An indexOf with no items gives `0` for each target, which is no position. It is a
warning at the indexOf when the DoenetML shows it has no items, and an info when its items come from
a value that can change and could be none (DIAGNOSTICS-2.9).

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a warning
doenetML: <p>a<indexOf target="2"/>b</p><list name="e"/><p>c<indexOf target="2">$e</indexOf>d</p>
expect:
    shows: "a0b c0d"
    diagnostics:
        - { level: warning, marks: <indexOf target="2"/> }
        - { level: warning, marks: <indexOf target="2">$e</indexOf> }
expectedFailures:
    js:
        ref: "#4181"
        reason: "no items written is an info, i0049, not a warning"
        fails:
            - 'after the load: no warning at "<indexOf target=\"2\"/>"'
            - 'after the load: no warning at "<indexOf target=\"2\">$e</indexOf>"'
            - 'after the load: unexpected info doenet-i0049 at "<indexOf target=\"2\"/>"'
            - 'after the load: unexpected info doenet-i0049 at "<indexOf target=\"2\">$e</indexOf>"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: items from an input, which may be none, are an info at load
doenetML: <mathInput name="mi" list prefill="1"/><p>c<indexOf target="2">$mi</indexOf>d</p>
expect: { shows: "[1] c0d", diagnostics: [{ level: info, marks: <indexOf target="2">$mi</indexOf> }] }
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
            - 'after the load: no info at "<indexOf target=\"2\">$mi</indexOf>"'
    cells:
        ref: "#4179"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<indexOf target=\"2\">$mi</indexOf>"'
```

### indexOf.no-target: with no `target`, it is an error

**Statement.** An indexOf can't work without a `target`: one with none written is an error at the
indexOf, with an error box in its place (DIAGNOSTICS-2.1). A `target` written with no value isn't this:
the error is at the attribute (ATTRIBUTES-1.1), once (DIAGNOSTICS-2.4), and the indexOf gives `0`.

```yaml case
name: no target is an error at the tag, an error box in its place
doenetML: <p><indexOf>1 3 5</indexOf></p>
expect:
    shows: ⟦⟧
    diagnostics:
        - { level: error, marks: <indexOf>1 3 5</indexOf> }
expectedFailures:
    js:
        ref: "#5235"
        reason: "0, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<indexOf>1 3 5</indexOf>"'
            - 'after the load: unexpected warning doenet-w0134 at "<indexOf>1 3 5</indexOf>"'
    cells:
        ref: "#5235"
        reason: "0, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<indexOf>1 3 5</indexOf>"'
            - 'after the load: unexpected warning doenet-w0134 at "<indexOf>1 3 5</indexOf>"'
```

```yaml case
principle: ATTRIBUTES-1.1
name: a target written with no value is an error at it, and nothing more
doenetML: |
    <list type="number" name="l">100 300</list>
    <p name="p"><indexOf name="io" target>$l</indexOf></p>
expect: { showsOf: [{ name: p, shows: "0⟦⟧" }], diagnostics: [{ level: error, marks: target }] }
expectedFailures:
    js:
        ref: "#5065"
        reason: "an error at the whole tag, an error box in place of the indexOf"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "target"'
            - 'after the load: unexpected error doenet-e0072 at "<indexOf name=\"io\" target>$l</indexOf>"'
    cells:
        ref: "#5065"
        reason: "read as written empty: an empty list of positions, with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "target"'
```
