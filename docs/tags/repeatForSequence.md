# `<repeatForSequence>`

What a `<repeatForSequence>` does: it writes its content once for each value of a sequence, which
its own attributes describe. This is a tag spec ([README](README.md)): each statement has an id
from what it says, `repeatForSequence.sequence`, and under it the cases that check it, run on the
JavaScript core and the cells core.

A `<repeatForSequence>` is a repeat whose items are the values of a sequence: its `from`, `to`,
`step`, `length`, `exclude` and `type` say what those values are as they say it on a `<sequence>`,
so the values are stated by the [`<sequence>` spec](sequence.md) and named here, not restated.
What every repeat does is stated by the principles, and checked there, with
`<repeatForSequence>`s among their cases; a statement here names the principle:

- the content is written once per value, in order; `valueName` is the value and `indexName` its
  place; any other reference inside keeps the meaning it has where it is written (REPEATS-1.1);
- `$r[k]` is iteration k, `$r[k].x` the `x` written in it, and repeats nest, one index per level
  (REPEATS-1.2);
- when it has fewer values its extra iterations are withheld with the reader's work in them, and
  come back with it, through a reload (REPEATS-1.3);
- its iterations show separated by commas, or with nothing between them with
  `displayWithCommas="false"`; in a math, in brackets, they are its items (LISTS-1.1, LISTS-2.1,
  LISTS-2.9);
- a `copy` of it is its DoenetML written again, with iterations of its own, children written
  inside the copy added to each iteration, and attributes written on the copy, such as `to`,
  deciding its values (COPIES-1.1, COPIES-1.10, COPIES-1.12); a `copyWithState` starts from the
  reader's work in it (COPIES-1.2); an `extend` of it, or of what holds it, shows the same
  iterations, following its values as they change (REFERENCES-2.1);
- what a selection inside an iteration picks depends on the iteration's place (CHOICES-2.3).

## The values

### repeatForSequence.sequence: its content is written once for each value of the sequence its attributes describe

**Statement.** A `<repeatForSequence>` writes its content once for each value of the sequence its
`from`, `to`, `step`, `length`, `exclude` and `type` describe, as those attributes describe a
`<sequence>`'s values (`sequence.parameters`, `sequence.letters`, `sequence.math`,
`sequence.exclude`). With none of them written, it goes over 1 to 10. In the k-th iteration, its
`valueName` is the k-th value and its `indexName` is k (REPEATS-1.1), so with a `step` or an
`exclude` the value and the index differ.

```yaml case
name: with no attributes it goes over 1 to 10
doenetML: <p><repeatForSequence valueName="v"><number>$v</number></repeatForSequence></p>
expect: { shows: "1, 2, 3, 4, 5, 6, 7, 8, 9, 10" }
```

```yaml case
name: from and to, with the value and its place
doenetML: '<p><repeatForSequence from="3" to="7" step="2" valueName="v" indexName="i"><text>$i: $v</text></repeatForSequence></p><p><repeatForSequence from="6" to="9" valueName="n"><math simplify>$n^2</math></repeatForSequence></p>'
expect: { shows: "1: 3, 2: 5, 3: 7 36, 49, 64, 81" }
```

```yaml case
name: from, to and length give the step
doenetML: <p><repeatForSequence from="2" to="5" length="2" valueName="v"><number>$v</number></repeatForSequence></p>
expect: { shows: "2, 5" }
```

```yaml case
name: a step and an exclude
doenetML: <p><repeatForSequence type="number" from="2" to="8" step="2" exclude="4" valueName="n" indexName="i"><text>$i:$n</text></repeatForSequence></p>
expect: { shows: "1:2, 2:6, 3:8" }
```

```yaml case
name: a sequence of letters
doenetML: <p><repeatForSequence type="letters" from="f" to="l" step="3" valueName="l" name="r"><text name="t">We have $l.</text></repeatForSequence></p>
expect:
    shows: "We have f., We have i., We have l."
    references:
        - { ref: "$r[2].t", value: "We have i." }
```

```yaml case
name: a sequence of maths
doenetML: <p><repeatForSequence type="math" from="x" step="h" length="3" valueName="x"><math simplify>$x - h</math></repeatForSequence></p>
expect: { shows: "-h + x, x, h + x" }
```

```yaml case
principle: CHOICES-2.10
name: a repeatForSequence of letters whose length a reader types adds no variants, and shows as many letters
doenetML: |
    <p name="p"><selectFromSequence length="2"/></p>
    <div name="t"><repeatForSequence type="letters" length="$n" valueName="v"><p>letter: $v</p></repeatForSequence></div>
    <p>N: <mathInput name="n" prefill="1"/></p>
expect: { numVariants: 2, showsOf: [{ name: p, shows: "«a»" }, { name: t, shows: "letter: a" }], diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "«a»" }, { name: t, shows: "letter: a letter: b letter: c letter: d" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }] } }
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

### repeatForSequence.follows: its iterations follow the values as what its attributes read changes

**Statement.** An attribute may read a value that changes, such as an input. As it changes, the
iterations follow the sequence's values: when there are more values, iterations are added at the
end; when there are fewer, the last are withheld (REPEATS-1.3); when the values change otherwise,
each iteration shows its new value. While the sequence has no values, because its count is 0 or a
parameter is invalid for what it reads now (`sequence.invalid`, an info at the attribute), the
repeat shows nothing, and it shows its iterations again once there are
values. A value the reader wrote into the sequence (`fixed="false"`, as by an input bound to the
`valueName`) is kept, as an entry of a `<sequence>` is, until the sequence's values change, and doesn't come
back when they change back (sequence.written-entry).

```yaml case
name: the iterations follow a length read from an input
doenetML: |
    <mathInput name="n" prefill="0"/>
    <p><repeatForSequence from="2" length="$n" valueName="v"><math simplify>$v^2</math></repeatForSequence></p>
expect: { shows: "[0]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] 4, 9" }
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 4, 9, 16, 25" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 4" }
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

```yaml case
name: the values follow an exclude read from an input, and a blank one excludes nothing
doenetML: |
    <mathInput name="ex" prefill="2" />
    <p><repeatForSequence from="1" to="3" exclude="$ex" valueName="v" indexName="i"><text>$i:$v</text></repeatForSequence></p>
expect: { shows: "[2] 1:1, 2:3" }
steps:
    - do: typeMath
      name: ex
      value: "3"
      expect: { shows: "[3] 1:1, 2:2" }
    - do: typeMath
      name: ex
      value: ""
      expect: { shows: "[] 1:1, 2:2, 3:3" }
```

```yaml case
name: an exclude from an input, blank at the load or not a number, excludes nothing, and each iteration's input follows its value
doenetML: |
    <mathInput name="ex"/>
    <p><repeatForSequence from="1" to="3" exclude="$ex" valueName="v"><mathInput prefill="$v"/></repeatForSequence></p>
expect: { shows: "[] [1], [2], [3]" }
steps:
    - { do: typeMath, name: ex, value: "x", expect: { shows: "[x] [1], [2], [3]" } }
    - { do: typeMath, name: ex, value: "2", expect: { shows: "[2] [1], [3]" } }
    - { do: typeMath, name: ex, value: "3", expect: { shows: "[3] [1], [2]" } }
    - { do: typeMath, name: ex, value: "", expect: { shows: "[] [1], [2], [3]" } }
```

```yaml case
name: a letters from that stops being letters shows nothing, and the iterations come back, of one component or of several
doenetML: |
    <textInput name="tIn" prefill="a"/>
    <p><repeatForSequence type="letters" from="$tIn" length="3" valueName="v"><text>$v</text></repeatForSequence></p>
    <p><repeatForSequence type="letters" from="$tIn" length="3" valueName="v"><text>$v</text><text>!</text></repeatForSequence></p>
expect: { shows: "[a] a, b, c a!, b!, c!", diagnostics: [{ level: info, marks: from="$tIn" }, { level: info, marks: from="$tIn" }] }
steps:
    - do: typeText
      name: tIn
      value: "1"
      expect:
          shows: "[1]"
    - do: typeText
      name: tIn
      value: "x"
      expect: { shows: "[x] x, y, z x!, y!, z!" }
expectedFailures:
    js:
        ref: "#3797"
        reason: "the info is at the whole tag, not at the attribute, and stays once the from is letters again"
        fails:
            - 'no info at "from=\"$tIn\""'
            - 'unexpected info doenet-i0015 at "<repeatForSequence type=\"letters\" from=\"$tIn\" length=\"3\" valueName=\"v\"><text>$v</text></repeatForSequence>"'
            - 'unexpected info doenet-i0015 at "<repeatForSequence type=\"letters\" from=\"$tIn\" length=\"3\" valueName=\"v\"><text>$v</text><text>!</text></repeatForSequence>"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$tIn\""'
```

```yaml case
name: a letters from whose case alone changes is followed, the exclude without regard to case, with an exclude and without
doenetML: |
    <textInput name="start" prefill="a"/>
    <p><repeatForSequence name="r" type="letters" from="$start" length="3" exclude="b" valueName="v"><text>$v</text></repeatForSequence></p>
    <p><repeatForSequence name="r2" type="letters" from="$start" length="2" valueName="v"><text>$v</text></repeatForSequence></p>
    <p>$r[1].v $r[2].v $r2[1].v $r2[2].v</p>
expect: { shows: "[a] a, c a, b a c a b", diagnostics: [{ level: info, marks: '$r[1].v' }, { level: info, marks: '$r[2].v' }, { level: info, marks: '$r2[1].v' }, { level: info, marks: '$r2[2].v' }, { level: info, marks: 'from="$start"' }, { level: info, marks: 'from="$start"' }] }
steps:
    - do: typeText
      name: start
      value: A
      expect: { shows: "[A] A, C A, B A C A B" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$r[1].v"'
            - 'no info at "$r[2].v"'
            - 'no info at "$r2[1].v"'
            - 'no info at "$r2[2].v"'
            - 'no info at "from=\"$start\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$start\""'
```

```yaml case
name: the values follow a from and a step read from inputs, and a longer repeat shows the values now
doenetML: |
    <mathInput name="from" prefill="1"/><mathInput name="step" prefill="1"/><mathInput name="n" prefill="3"/>
    <p><repeatForSequence from="$from" step="$step" length="$n" valueName="v" indexName="i"><text>$i:$v</text></repeatForSequence></p>
expect: { shows: "[1] [1] [3] 1:1, 2:2, 3:3", diagnostics: [{ level: info, marks: 'from="$from"' }, { level: info, marks: 'step="$step"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: from, value: "2", expect: { shows: "[2] [1] [3] 1:2, 2:3, 3:4" } }
    - { do: typeMath, name: step, value: "3", expect: { shows: "[2] [3] [3] 1:2, 2:5, 3:8" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[2] [3] [1] 1:2" } }
    - { do: typeMath, name: from, value: "0", expect: { shows: "[0] [3] [1] 1:0" } }
    - { do: typeMath, name: n, value: "4", expect: { shows: "[0] [3] [4] 1:0, 2:3, 3:6, 4:9" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "step=\"$step\""'
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "step=\"$step\""'
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a value the reader wrote doesn't come back when the sequence changes and changes back
principle: sequence.written-entry
doenetML: |
    <mathInput name="s" prefill="1"/><p><repeatForSequence name="q" from="$s" length="2" valueName="v" fixed="false"><mathInput name="mi">$v</mathInput></repeatForSequence></p>
expect: { showsOf: [{ name: "q[1].mi", shows: "[1]" }], diagnostics: [{ level: info, marks: 'from="$s"' }] }
steps:
    - { do: typeMath, name: "q[1].mi", value: "9", expect: { showsOf: [{ name: "q[1].mi", shows: "[9]" }] } }
    - { do: typeMath, name: s, value: "5", expect: { showsOf: [{ name: "q[1].mi", shows: "[5]" }] } }
    - { do: typeMath, name: s, value: "1", expect: { showsOf: [{ name: "q[1].mi", shows: "[1]" }] } }
expectedFailures:
    js:
        ref: "#5239, #3949"
        reason: "the value written comes back, and no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$s\""'
            - "after step 3 (typeMath): q[1].mi shows"
    cells:
        ref: "#5239, #3798"
        reason: "the value written comes back, and no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$s\""'
            - "after step 3 (typeMath): q[1].mi shows"
```

```yaml case
name: a sequence of maths that leaves out an input's value leaves out one equal to it however it is written, and follows it when it changes
doenetML: |
    <mathInput name="e" prefill="x+1"/><p name="p"><repeatForSequence type="math" from="x" length="3" exclude="$e" valueName="v">$v</repeatForSequence></p>
expect: { showsOf: [{ name: p, shows: "x, x + 2" }], diagnostics: [{ level: info, marks: 'exclude="$e"' }] }
steps:
    - { do: typeMath, name: e, value: "1+x", expect: { showsOf: [{ name: p, shows: "x, x + 2" }] } }
    - { do: typeMath, name: e, value: "x+2", expect: { showsOf: [{ name: p, shows: "x, x + 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load, where a reader could leave something missing or unusable"
        fails:
            - 'no info at "exclude=\"$e\""'
    cells:
        ref: "#5180"
        reason: "no info at load, where a reader could leave something missing or unusable"
        fails:
            - 'no info at "exclude=\"$e\""'
```

## Hiding

### repeatForSequence.hide: `hide` hides every iteration

**Statement.** A `<repeatForSequence>` with `hide` shows none of its iterations. When `hide` reads
a value that changes, the iterations are shown again once it is false: as many as the sequence has
values then, with their values then.

```yaml case
name: hide hides every iteration, and they show again as they are now, hidden from the load too
doenetML: |
    <booleanInput name="h" /><booleanInput name="h2" prefill="true" />
    <mathInput name="n" prefill="2" />
    <p>r: <repeatForSequence hide="$h" length="$n" valueName="a">hi$a</repeatForSequence></p>
    <p>q: <repeatForSequence hide="$h2" length="$n" valueName="a">ho$a</repeatForSequence></p>
expect: { shows: "[false] [true] [2] r: hi1, hi2 q:", diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: setBoolean, name: h, value: true, expect: { shows: "[true] [true] [2] r: q:" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[true] [true] [3] r: q:" } }
    - { do: setBoolean, name: h, value: false, expect: { shows: "[false] [true] [3] r: hi1, hi2, hi3 q:" } }
    - { do: setBoolean, name: h2, value: false, expect: { shows: "[false] [false] [3] r: hi1, hi2, hi3 q: ho1, ho2, ho3" } }
    - { do: setBoolean, name: h2, value: true, expect: { shows: "[false] [true] [3] r: hi1, hi2, hi3 q:" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[false] [true] [1] r: hi1 q:" } }
    - { do: setBoolean, name: h2, value: false, expect: { shows: "[false] [false] [1] r: hi1 q: ho1" } }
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
