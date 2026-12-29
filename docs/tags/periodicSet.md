# `<periodicSet>`

What a `<periodicSet>` makes: the set of numbers `o + n p`, for each of its offsets `o`, its period
`p` and every whole number `n`. This is a tag spec ([README](README.md)): each statement has an id
from what it says, and under it the cases that check it, run on the JavaScript core and the cells
core.

What it shares with other tags is the principles': an attribute read from a value follows it
(ATTRIBUTES-1.2); a blank equals nothing (VALUES-1.3); an answer's credit is that of its last
submission (ANSWERS-1.1).

## The set

### periodicSet.value: two periodic sets are equal when they are the same set of numbers

**Statement.** `offsets` is a list of offsets and `period` one math; together they are the set of
every offset plus a whole multiple of the period. Two periodic sets compare equal when they hold
the same numbers, whichever offsets name them: an offset shifted by a multiple of the period, the
offsets in another order, an offset written twice, or a smaller period with the offsets it needs
(`0` with period `pi` is `0` and `pi` with period `2 pi`). In an `<answer>`, an award that compares
the set a reader enters with the right one earns its credit when they are the same set, and
without `matchPartial`, nothing for another set, or for an offset that isn't a math. With
`matchPartial`, a set that holds some of the right numbers earns part of it: `30, 211` against
`30, 150`, with period `180`, earns 0.5, and `30, 150, 210, 211` earns 0.75. With `matchPartial`, a list of numbers
compared with a set of one offset earns part of the credit too, for those that follow each other by the
period from its first, when that one is in the set: against `0`, with period `3`, `0, 3, 6` earns 0.9
and `0, y, 6` earns 0.3. Letters and numbers that aren't real earn nothing. `minIndex` and `maxIndex` are
the smallest and the largest whole number of periods added; the set goes on without end on a side
where none is written.

```yaml case
name: the same set, whichever offsets name it, is equal
doenetML: |
    <p><boolean><periodicSet offsets="pi/6 5pi/6" period="2pi"/> = <periodicSet offsets="13pi/6, -7pi/6" period="2 pi"/></boolean>
    <boolean><periodicSet offsets="0" period="pi"/> = <periodicSet offsets="0 pi" period="2pi"/></boolean>
    <boolean><periodicSet offsets="0 0" period="pi"/> = <periodicSet offsets="pi" period="pi"/></boolean>
    <boolean><periodicSet offsets="0" period="pi"/> = <periodicSet offsets="0" period="2pi"/></boolean>
    <boolean><periodicSet offsets="0" period="1"/> = <periodicSet offsets="0" period="pi"/></boolean>
    <boolean><periodicSet offsets="1" period="2"/> = <math>1</math></boolean></p>
expect: { shows: "true true true false false false" }
```

```yaml case
principle: ANSWERS-1.1
name: an answer comparing an entered set earns credit for the same set
doenetML: |
    <p>Offsets: <mathInput list name="o"/></p>
    <p>Period: <mathInput name="p"/></p>
    <answer name="ans">
      <award>
        <when>
          <periodicSet offsets="$o.list" period="$p"/>
          =
          <periodicSet offsets="pi/4 3pi/4" period="pi"/>
        </when>
      </award>
    </answer>
    <p>$ans.creditAchieved</p>
expect: { shows: "Offsets: [] Period: [] [answer] 0" }
steps:
    - do: typeMath
      name: o
      value: "-\\pi/4"
      expect: { shows: "Offsets: [-\\pi/4] Period: [] [answer] 0" }
    - do: submit
      name: ans
      expect: { shows: "Offsets: [-\\pi/4] Period: [] [answer] 0" }
    - do: typeMath
      name: p
      value: "\\pi/2"
      expect: { shows: "Offsets: [-\\pi/4] Period: [\\pi/2] [answer] 0" }
    - do: submit
      name: ans
      expect: { shows: "Offsets: [-\\pi/4] Period: [\\pi/2] [answer] 1" }
    - do: typeMath
      name: p
      value: "1"
      expect: { shows: "Offsets: [-\\pi/4] Period: [1] [answer] 1" }
    - do: submit
      name: ans
      expect: { shows: "Offsets: [-\\pi/4] Period: [1] [answer] 0" }
    - do: typeMath
      name: p
      value: "\\pi"
      expect: { shows: "Offsets: [-\\pi/4] Period: [\\pi] [answer] 0" }
    - do: submit
      name: ans
      expect: { shows: "Offsets: [-\\pi/4] Period: [\\pi] [answer] 0" }
    - do: typeMath
      name: o
      value: "-\\pi/4, 5\\pi/4"
      expect: { shows: "Offsets: [-\\pi/4, 5\\pi/4] Period: [\\pi] [answer] 0" }
    - do: submit
      name: ans
      expect: { shows: "Offsets: [-\\pi/4, 5\\pi/4] Period: [\\pi] [answer] 1" }
    - do: typeMath
      name: o
      value: "-\\pi/4, 5\\pi/4, \\pi/4"
      expect: { shows: "Offsets: [-\\pi/4, 5\\pi/4, \\pi/4] Period: [\\pi] [answer] 1" }
    - do: submit
      name: ans
      expect: { shows: "Offsets: [-\\pi/4, 5\\pi/4, \\pi/4] Period: [\\pi] [answer] 1" }
    - do: reload
      expect: { shows: "Offsets: [-\\pi/4, 5\\pi/4, \\pi/4] Period: [\\pi] [answer] 1" }
    - do: typeMath
      name: o
      value: "-\\pi/4, 5\\pi/4, \\pi/2"
      expect: { shows: "Offsets: [-\\pi/4, 5\\pi/4, \\pi/2] Period: [\\pi] [answer] 1" }
    - do: submit
      name: ans
      expect: { shows: "Offsets: [-\\pi/4, 5\\pi/4, \\pi/2] Period: [\\pi] [answer] 0" }
    - do: typeMath
      name: o
      value: "-\\pi/4, 5\\pi/4, ("
      expect: { shows: "Offsets: [-\\pi/4, 5\\pi/4, (] Period: [\\pi] [answer] 0" }
    - do: submit
      name: ans
      expect: { shows: "Offsets: [-\\pi/4, 5\\pi/4, (] Period: [\\pi] [answer] 0" }
```

```yaml case
name: with matchPartial, a set that holds some of the right numbers earns part of the credit
principle: ANSWERS-1.1
doenetML: |
    <setup><periodicSet name="right" offsets="30 150" period="180"/></setup>
    <mathInput name="o" list/><answer name="a" matchPartial><award><when><periodicSet offsets="$o" period="180"/> = $right</when></award></answer><p name="p">$a.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0" }], diagnostics: [] }
steps:
    - { do: typeMath, name: o, value: "30, 211", expect: { } }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0.5" }] } }
    - { do: typeMath, name: o, value: "30, 150, 210, 211", expect: { } }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0.75" }] } }
```

```yaml case
name: a list of numbers against a periodic set earns part of the credit, and letters and numbers that aren't real earn nothing
principle: ANSWERS-1.1
doenetML: |
    <setup><periodicSet name="right" offsets="0" period="3"/></setup>
    <mathInput list name="o"/>
    <answer name="a" matchPartial><award><when><list>$o</list> = $right</when></award></answer><answer name="b" matchPartial><award><when><periodicSet offsets="$o" period="3"/> = $right</when></award></answer><answer name="d"><award><when><list>$o</list> = $right</when></award></answer>
    <p name="c">$a.creditAchieved $b.creditAchieved</p><p name="e">$d.creditAchieved</p>
expect: { showsOf: [{ name: c, shows: 0 0 }] }
steps:
    - { do: typeMath, name: o, value: "0,3,6", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: c, shows: 0.9 0 }] } }
    - { do: submit, name: b, expect: { showsOf: [{ name: c, shows: 0.9 1 }] } }
    - { do: typeMath, name: o, value: "y,z,w", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: c, shows: 0 1 }] } }
    - { do: submit, name: b, expect: { showsOf: [{ name: c, shows: 0 0 }] } }
    - { do: submit, name: d, expect: { showsOf: [{ name: e, shows: "0" }] } }
    - { do: typeMath, name: o, value: "x-x,z,w", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: c, shows: 0 0 }] } }
    - { do: typeMath, name: o, value: "0,y,6", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: c, shows: 0.3 0 }] } }
    - { do: typeMath, name: o, value: "\\sqrt{-4}", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: c, shows: 0 0 }] } }
    - { do: submit, name: b, expect: { showsOf: [{ name: c, shows: 0 0 }] } }
```

```yaml case
name: minIndex and maxIndex limit the set, so a set cut on one side isn't the whole one
doenetML: |
    <periodicSet name="a" offsets="0" period="1"/><periodicSet name="b" offsets="0" period="1" minIndex="0"/>
    <p>$a.minIndex $a.maxIndex $b.minIndex $b.maxIndex <boolean>$a = $b</boolean></p>
expect: { shows: "-∞ ∞ 0 ∞ false" }
```

### periodicSet.blank: with no offsets or no period it is a blank

**Statement.** A periodic set with no offsets, or no period, is a blank, so it equals nothing, not
even another such set (VALUES-1.3), and an answer comparing it earns nothing. Its `period` with
none written is a blank (VALUES-2.3).

```yaml case
principle: VALUES-2.3
name: with no period it is a blank, and its period a blank
doenetML: |
    <periodicSet name="f" offsets="1"/>
    <p>[$f.period] [$f.offsets] <boolean><periodicSet/> = <periodicSet/></boolean></p>
expect: { shows: "[＿] [1] false" }
expectedFailures:
    cells:
        ref: "#4933"
        reason: "a period not written is NaN"
        fails:
            - "after the load: shows"
```

## As a list

### periodicSet.as-list: it shows nothing; `asList` lists its numbers over a few periods

**Statement.** A periodic set shows nothing where it is written. Its `asList` is a list of its
numbers between two `…`: the offsets, each shifted into one period and in increasing order, an
offset that differs from another by a multiple of the period listed once, then the same shifted
by each multiple of the period from `minIndexAsList` to `maxIndexAsList` (`-1` and `1` by default).
With `minIndexAsList` past `maxIndexAsList` it is the two `…` alone. With no period or no offsets, or
when the period or an offset has no numerical value, `asList` is empty.

```yaml case
name: it shows nothing; asList lists its numbers from period -1 to 1
doenetML: |
    <p><periodicSet name="s" offsets="pi/4 3pi/4" period="pi"/></p>
    <p>$s</p>
    <p>$s.asList</p>
expect: { shows: "\\ldots, -\\frac{3 \\pi}{4}, -\\frac{\\pi}{4}, \\frac{\\pi}{4}, \\frac{3 \\pi}{4}, \\frac{5 \\pi}{4}, \\frac{7 \\pi}{4}, \\ldots" }
```

```yaml case
name: asList shifts and orders the offsets, lists one twice written once, and takes its range
doenetML: |
    <periodicSet name="s" offsets="3 1 8 79" period="7"/>
    <periodicSet name="t" extend="$s" minIndexAsList="3" maxIndexAsList="4"/>
    <periodicSet name="u" offsets="1" period="2" minIndexAsList="2" maxIndexAsList="1"/>
    <periodicSet name="v" offsets="x" period="2"/>
    <periodicSet name="w" offsets="1" period="y"/>
    <p>$s.asList|$t.asList|$u.asList|$v.asList|$w.asList</p>
expect: { shows: "\\ldots, -6, -5, -4, 1, 2, 3, 8, 9, 10, \\ldots|\\ldots, 22, 23, 24, 29, 30, 31, \\ldots|\\ldots, \\ldots||" }
```

```yaml case
name: with no period, or no offsets, asList is empty
doenetML: <periodicSet name="e" offsets="3"/><periodicSet name="f" period="7"/><p>[$e.asList] [$f.asList]</p>
expect: { shows: "[] []" }
expectedFailures:
    js:
        ref: "#5248"
        reason: "with no offsets, the two … are listed"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4933"
        reason: "asList is NaN"
        fails:
            - "after the load: shows"
```

## Properties

### periodicSet.properties: its offsets, its period, whether an offset is redundant, and the range of `asList`

**Statement.** `offsets` and `period` are as written; `numOffsets` counts the offsets written, a
redundant one too; `redundantOffsets` is true when two offsets
differ by a multiple of the period, and follows them; `minIndexAsList` and `maxIndexAsList` are
as written, `-1` and `1` by default. An extend of a periodic set is the same set, with the same
properties (REFERENCES-1.9).

```yaml case
name: the properties, written and by default
doenetML: |
    <periodicSet name="s" offsets="pi/4 3pi/4" period="pi"/>
    <p>$s.offsets|$s.period|$s.redundantOffsets|$s.minIndexAsList $s.maxIndexAsList</p>
expect: { shows: "\\frac{\\pi}{4}, \\frac{3 \\pi}{4}|\\pi|false|-1 1" }
```

```yaml case
principle: REFERENCES-1.9
name: redundantOffsets follows the offsets and the period, on an extend too
doenetML: |
    <mathInput list name="o" prefill="pi/4, 3pi/4"/>
    <mathInput name="p" prefill="pi"/>
    <periodicSet name="a" offsets="$o.list" period="$p"/>
    <periodicSet name="a2" extend="$a"/>
    <p>$a.redundantOffsets $a2.redundantOffsets <boolean>$a2 = <periodicSet offsets="pi/4 3pi/4" period="pi"/></boolean></p>
expect: { shows: "[\\frac{\\pi}{4}, \\frac{3 \\pi}{4}] [\\pi] false false true" }
steps:
    - do: typeMath
      name: p
      value: "2\\pi"
      expect: { shows: "[\\frac{\\pi}{4}, \\frac{3 \\pi}{4}] [2\\pi] false false false" }
    - do: typeMath
      name: p
      value: "\\pi/2"
      expect: { shows: "[\\frac{\\pi}{4}, \\frac{3 \\pi}{4}] [\\pi/2] true true true" }
```

```yaml case
name: numOffsets counts the offsets written
doenetML: <periodicSet name="s" offsets="3 1 8 79" period="7"/><p>$s.numOffsets</p>
expect: { shows: "4" }
```
