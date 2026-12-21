# `<selectFromSequence>`

What a `<selectFromSequence>` selects: values drawn at random from the values a `<sequence>` with
its `from`, `to`, `step`, `length`, `type` and `exclude` would have, one by default, or
`numToSelect` of them, with combinations left out (`excludeCombinations`), numbers with no common
factor (`coprime`) and the picks sorted (`sort`). Its cases are run on both cores, under
`Principle cases > <core> core > tags/selectFromSequence.md`; the format is in
[the tag specs' README](README.md).

A case never pins which value is drawn: a core is free to choose. A case loads several variants
(`variants`) and checks, with a `<boolean>` written in its document, that each draw is one the
statement allows, or makes the draw certain (one value left to pick, or every value picked and
sorted).

What a `<selectFromSequence>` shares with every selection is the principles':

- **It is made once, from the variant** (CHOICES-1.1): an extend of it, and an extend of that,
  show the same picks, and the same variant makes the same picks (CHOICES-1.6). In a repeat, an
  iteration's picks depend only on its position (CHOICES-2.3).
- **What its parameters may read** is another selection, a repeat's index or content that can't
  change, never an input or a sampler (CHOICES-2.1, CHOICES-2.6): `numToSelect="$n"` with `n`
  another selection is fine, `numToSelect="$mi"` with `mi` an input is an error at load.
- **A selection that can't be made is an error at load, in every variant** (CHOICES-2.4,
  CHOICES-2.5, DIAGNOSTICS-1.1), shown as an error box after the tag: 5 values from a sequence of 3,
  or `excludeCombinations` that leave none. How many values a sequence has, within floating point,
  is CHOICES-2.5's one rule. A parameter that reads the selection itself is an error at the
  reference (NAMES-1.7).
- **Whether its variants are unique** is CHOICES-2.10's: a selection whose combinations the load
  can't count has an info at it that some variants may repeat. The cases that aren't about that
  turn unique variants off (`<variantControl uniqueVariants="false"/>`), so they check no such info.
- **One pick stands for its value** (CHOICES-1.8): `$s` is a number, a math or a text wherever it
  is used. Several picks are a collection, shown separated by commas (LISTS-1.1), indexed by
  `$s[k]` and counted by `numItems` (LISTS-1.2).
- **`hide`** hides the picks, and a reference to it is hidden with it unless it writes
  `hide="false"` (INHERITANCE-2.4).

## What it draws from

### selectFromSequence.values: it draws from the values its sequence would have

**Statement.** A `<selectFromSequence>` draws from the values a `<sequence>` written with its
`from`, `to`, `step`, `length`, `type` and `exclude` would have (`sequence.parameters`,
`sequence.letters`, `sequence.math`, `sequence.exclude`): with nothing written, the numbers 1 to
10. It draws one value, unless `numToSelect` says otherwise (`selectFromSequence.num-to-select`).
A value of `exclude` is left out wherever the sequence would have it within floating point, so
`exclude="0"` leaves out the value `-1.8 + 3·0.6` that floating point leaves near 0.

```yaml case
name: with nothing written, it draws one whole number from 1 to 10
doenetML: <selectFromSequence name="s"/> <boolean>$s >= 1 and $s <= 10 and round($s) = $s</boolean>
variants: [1, 2, 3, 4, 5]
expect: { shows: "«s» true" }
```

```yaml case
name: it draws from the numbers, letters or maths its sequence would have
doenetML: |
    <p><selectFromSequence name="a" from="-3" to="5" step="2" exclude="1"/> <boolean>$a = -3 or $a = -1 or $a = 3 or $a = 5</boolean></p>
    <p><selectFromSequence name="b" type="letters" from="c" to="f"/> <boolean>$b = c or $b = d or $b = e or $b = f</boolean></p>
    <p><selectFromSequence name="c" type="math" from="x" step="y" length="3"/> <boolean>$c = x or $c = x + y or $c = x + 2y</boolean></p>
variants: [1, 2, 3, 4, 5]
expect: { shows: "«a» true «b» true «c» true" }
```

```yaml case
name: a value excluded is left out within floating point
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence from="-1.8" to="1.8" step="0.6" exclude="0" numToSelect="6" sort/></p>
expect:
    shows: "-1.8, -1.2, -0.6, 0.6, 1.2, 1.8"
```

```yaml case
principle: CHOICES-2.5
name: a selection's sequence counts its values by the one rule, from literals or from another selection
doenetML: |
    <variantControl uniqueVariants="false"/>
    <selectFromSequence name="s" from="1000" to="1000.3" step="0.1" numToSelect="4"/>
    <selectFromSequence name="f" from="1000" to="1000"/>
    <selectFromSequence name="t" from="$f" to="$f + 0.3" step="0.1" numToSelect="4"/>
    <p>$s.numItems $t.numItems</p>
variants: [1, 2]
expect: { shows: "«s» «f» «t» 4 4" }
expectedFailures:
    cells:
        ref: "#3892"
        reason: "a sequence whose from reads another selection can't be counted: an error box"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-choice-domain at "<selectFromSequence name=\"t\"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-choice-domain at "<selectFromSequence name=\"t\"'
```

```yaml case
name: one value drawn is that value wherever it is used
doenetML: |
    <selectFromSequence name="n" from="2" to="2"/><list name="l">10 20 30</list>
    <p>$n <math displayDigits="$n">3.14159</math> <number>$l[$n]</number> <number>$n</number> <sum>$n $n</sum></p>
expect: { shows: "2 10, 20, 30 2 3.1 20 2 4" }
```

## How many

### selectFromSequence.num-to-select: `numToSelect` values, all different unless `withReplacement`

**Statement.** A `<selectFromSequence>` draws `numToSelect` values. They are all different, unless
`withReplacement` is written, when a value may be drawn again. A `numToSelect` of 0, or below 0, draws nothing,
with no diagnostic (CHOICES-2.5), and one that isn't a whole number is rounded to the nearest
(ATTRIBUTES-1.1). Asking for more different values than its sequence has is an error at load
(CHOICES-2.5), and so is asking for any value from a sequence that has none (every value
excluded), even with `withReplacement`. When `numToSelect` is computed (from another selection, or a repeat's index), an
index past the picks is decided by the range of counts the load proves (CHOICES-2.5): past every
count the range allows, it is an error at load, at the reference; within the range but past this
variant's or iteration's count, it is a blank, with an info at the reference (DIAGNOSTICS-2.2).


```yaml case
name: the values drawn are all different
doenetML: <p><selectFromSequence name="s" from="1" to="2" numToSelect="2"/> <boolean>$s[1] != $s[2]</boolean> $s.numItems</p>
variants: [1, 2, 3]
expect: { shows: "«s» true 2" }
```

```yaml case
name: with withReplacement a value may be drawn again
doenetML: <p><selectFromSequence name="s" from="1" to="1" numToSelect="3" withReplacement/> $s.numItems</p>
expect: { shows: "1, 1, 1 3" }
```

```yaml case
name: a numToSelect of 0 draws nothing
doenetML: <p>x<selectFromSequence name="s" numToSelect="0"/>y</p><p>$s.numItems</p>
expect: { shows: "xy 0" }
expectedFailures:
    cells:
        ref: "#3891"
        reason: "the document doesn't load: the stack overflows"
        fails:
            - "does not load: Error: Maximum call stack size exceeded"
```

```yaml case
principle: [CHOICES-2.5, DIAGNOSTICS-2.2]
name: with a computed numToSelect, an index past every count is an error, and past this count a blank with an info
doenetML: |
    <variantControl uniqueVariants="false"/>
    <repeatForSequence name="r" length="2" indexName="i"><p><selectFromSequence name="s" from="5" to="5" numToSelect="$i" withReplacement/> [$s[2]] [$s[3]]</p></repeatForSequence>
expect:
    shows: "5 [＿] [⟦⟧] 5, 5 [5] [⟦⟧]"
    diagnostics:
        - { level: info, marks: "$s[2]" }
        - { level: error, marks: "$s[3]" }
expectedFailures:
    js:
        ref: "#3906"
        reason: "both indices are blanks, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$s[2]"'
            - 'after the load: no error at "$s[3]"'
    cells:
        ref: "#3012"
        reason: "a numToSelect read from a repeat's index is refused (cells-banned): an error box in each iteration"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$s[2]"'
            - 'after the load: no error at "$s[3]"'
            - 'after the load: unexpected error cells-banned at "<selectFromSequence name=\"s\"'
```

```yaml case
principle: CHOICES-2.5
name: a sequence with no values is an error at load, even with withReplacement, but not for a numToSelect of 0
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p>a<selectFromSequence from="1" to="3" exclude="1 2 3"/>b</p>
    <p>c<selectFromSequence from="1" to="3" exclude="1 2 3" numToSelect="2" withReplacement/>d</p>
    <p>e<selectFromSequence from="1" to="3" exclude="1 2 3" numToSelect="0"/>f</p>
variants: [1, 2]
expect:
    shows: "a⟦⟧b c⟦⟧d ef"
    diagnostics:
        - { level: error, marks: '<selectFromSequence from="1" to="3" exclude="1 2 3"/>' }
        - { level: error, marks: '<selectFromSequence from="1" to="3" exclude="1 2 3" numToSelect="2" withReplacement/>' }
```

```yaml case
principle: [CHOICES-2.5, DIAGNOSTICS-1.1]
name: more different values than the sequence has is an error at load, its box after the tag
doenetML: <section><p>a<selectFromSequence from="1" to="3" numToSelect="5"/>b</p></section><p>c</p>
variants: [1, 2]
expect:
    shows: "a⟦e0036⟧b c"
    diagnostics:
        - level: error
          marks: <selectFromSequence from="1" to="3" numToSelect="5"/>
          code: doenet-e0036
```

```yaml case
principle: ATTRIBUTES-1.1
name: a numToSelect below 0 draws nothing, and one that isn't whole is rounded to the nearest
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p>a<selectFromSequence name="s" from="1" to="5" numToSelect="-1"/>b $s.numItems</p>
    <p>c<selectFromSequence name="t" from="1" to="1" withReplacement numToSelect="2.5"/>d $t.numItems</p>
    <p>e<selectFromSequence name="u" from="1" to="1" withReplacement numToSelect="2.4"/>f $u.numItems</p>
expect: { shows: "ab 0 c1, 1, 1d 3 e1, 1f 2" }
expectedFailures:
    cells:
        ref: "#3921"
        reason: "a numToSelect below 0 or not whole is refused: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-bad-attribute-value at "<selectFromSequence name=\"s\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<selectFromSequence name=\"t\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<selectFromSequence name=\"u\"'
```

## Leaving combinations out

### selectFromSequence.exclude-combinations: `excludeCombinations` leaves out combinations of picks

**Statement.** `excludeCombinations` lists combinations of picks, each in parentheses, in the order
they are picked, that are never drawn: `(-4 -2)` leaves out −4 then −2, not −2 then −4. A `_` in
a combination matches any value, and a combination listed twice is left out as once. A combination is matched as the values of the sequence are, maths
as maths and numbers within floating point, and one holding a value the sequence doesn't have
leaves nothing out, as a value of `exclude` the sequence doesn't have does. When every combination is left out, the selection can't be made: an error at
load (CHOICES-2.4, CHOICES-2.5).

```yaml case
name: combinations listed are never drawn, in the order written
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence name="a" from="-4" to="2" step="2" exclude="0 3 5 8" numToSelect="2" excludeCombinations="(-4 -2) (-2 2) (2 -4) (3 5)"/> <boolean>($a[1] = -4 and $a[2] = 2) or ($a[1] = -2 and $a[2] = -4) or ($a[1] = 2 and $a[2] = -2)</boolean></p>
variants: [1, 2, 3, 4]
expect:
    shows: "«a» true"
```

```yaml case
name: a _ in a combination matches any value, and one listed twice is left out as once
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence name="b" from="1" to="3" numToSelect="3" withReplacement excludeCombinations="(1 1 _) (1 _ 1) (_ 1 1) (1 1 _) (_ 1 1)"/> <boolean>not (($b[1] = 1 and $b[2] = 1) or ($b[1] = 1 and $b[3] = 1) or ($b[2] = 1 and $b[3] = 1))</boolean></p>
    <p><selectFromSequence name="c" from="1" to="3" numToSelect="3" excludeCombinations="(1 _ _) (_ 2 _) (_ _ 3)"/> <boolean>$c[1] != 1 and $c[2] != 2 and $c[3] != 3</boolean></p>
variants: [1, 2, 3, 4]
expect:
    shows: "«b» true «c» true"
```

```yaml case
name: combinations of letters and of maths, and numbers within floating point
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence name="l" type="letters" from="m" to="v" step="3" exclude="p" numToSelect="2" excludeCombinations="(m s) (s v) (v m)"/><setup><text name="l1">$l[1]</text><text name="l2">$l[2]</text></setup> <boolean>($l1 = m and $l2 = v) or ($l1 = s and $l2 = m) or ($l1 = v and $l2 = s)</boolean></p>
    <p><selectFromSequence name="m" type="math" from="x" step="y" length="4" exclude="x+2y" numToSelect="2" excludeCombinations="(x x+y) (x+y x+3y) (x+3y x)"/> <boolean>($m[1] = x and $m[2] = x+3y) or ($m[1] = x+y and $m[2] = x) or ($m[1] = x+3y and $m[2] = x+y)</boolean></p>
    <p><selectFromSequence name="n" from="0.1" to="0.3" step="0.1" numToSelect="2" excludeCombinations="(0.1 0.2) (0.2 0.3) (0.3 0.1)"/> <boolean>($n[1] = 0.1 and $n[2] = 0.3) or ($n[1] = 0.2 and $n[2] = 0.1) or ($n[1] = 0.3 and $n[2] = 0.2)</boolean></p>
variants: [1, 2, 3, 4]
expect:
    shows: "«l» true «m» true «n» true"
```

```yaml case
principle: CHOICES-2.6
name: combinations may be read from lists, numbers and maths that can't change
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup><list name="ec">-4 -2</list><number name="e1">-2</number><number name="e2">2</number><math name="e3">-4</math></setup>
    <p><selectFromSequence name="a" from="-4" to="2" step="2" exclude="0" numToSelect="2" excludeCombinations="($ec) ($e1 2) ($e2 $e3)"/> <boolean>($a[1] = -4 and $a[2] = 2) or ($a[1] = -2 and $a[2] = -4) or ($a[1] = 2 and $a[2] = -2)</boolean></p>
variants: [1, 2, 3, 4]
expect: { shows: "«a» true" }
expectedFailures:
    cells:
        ref: "#3892"
        reason: "combinations read from references are ignored: variant 1 draws -4, -2"
        fails:
            - "after the load (variant 1): shows"
```

```yaml case
principle: CHOICES-2.5
name: combinations that leave none are an error at load
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p>a<selectFromSequence from="1" to="3" numToSelect="3" excludeCombinations="(1 _ _) (_ 1 _) (_ _ 1)"/>b</p>
variants: [1, 2]
expect:
    shows: "a⟦e0044⟧b"
    diagnostics:
        - level: error
          marks: <selectFromSequence from="1" to="3" numToSelect="3" excludeCombinations="(1 _ _) (_ 1 _) (_ _ 1)"/>
          code: doenet-e0044
```

## Numbers with no common factor

### selectFromSequence.coprime: `coprime` draws numbers with no common factor

**Statement.** With `coprime`, two or more numbers drawn have no common factor greater than 1:
the greatest common divisor of them all is 1, though two of them may share a factor (22, 24, 26,
27). 1 has no factor, so 1 and 1 are coprime. Whether `coprime` can be met is decided by the
counts the load proves `numToSelect` can take (CHOICES-2.5). When some possible count is 2 or
more, the values must be positive whole numbers and some combination of that count must have no
common factor; otherwise the selection is an error at load in every variant and draws nothing, even
in a variant whose count is 1. So a sequence with a value that isn't a positive whole number is an
error, and so are one whose values all share a factor and a single value other than 1 drawn with
replacement (CHOICES-2.4, CHOICES-2.5). When every possible count is 1 (`numToSelect` written as 1,
left out, or computed but always 1), `coprime` does nothing as written: any value may be drawn, no
range is an error, and it is a warning at `coprime`, the same in every variant (DIAGNOSTICS-2.8);
such a `coprime` doesn't stop the count of unique variants (CHOICES-2.10).
Otherwise there is no diagnostic, and a variant that draws one number draws any value. What
`coprime` gives is never decided as the reader works. `coprime` also does nothing when the
selection isn't of numbers, or when `excludeCombinations` is written, which decides alone: then it
is a warning at `coprime` (DIAGNOSTICS-2.8).

```yaml case
name: the numbers drawn have no common factor, though two may share one, with or without replacement
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence from="22" to="27" exclude="23 25" numToSelect="4" coprime sort/></p>
    <p><selectFromSequence from="1" to="1" numToSelect="2" withReplacement coprime/></p>
    <p><selectFromSequence name="a" from="1" to="4" numToSelect="2" coprime/> <boolean>not (($a[1] = 2 and $a[2] = 4) or ($a[1] = 4 and $a[2] = 2))</boolean></p>
    <p><selectFromSequence from="6" to="21" exclude="7 8 9 11 12 13 14 16 17 18 19 20" numToSelect="2" coprime sort/></p>
    <p><selectFromSequence from="6" to="21" exclude="7 8 9 11 12 13 14 16 17 18 19 20" numToSelect="2" withReplacement coprime sort/></p>
variants: [1, 2, 3, 4, 5, 6]
expect:
    shows: "22, 24, 26, 27 1, 1 «a» true 10, 21 10, 21"
```

```yaml case
principle: CHOICES-2.5
name: coprime numbers that can't be drawn are an error at load
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p>a<selectFromSequence from="2.5" to="5.5" numToSelect="2" coprime/>b</p>
    <p>c<selectFromSequence from="2" step="4" length="4" numToSelect="2" coprime/>d</p>
    <p>e<selectFromSequence from="2" to="2" numToSelect="2" withReplacement coprime/>f</p>
    <p>g<selectFromSequence from="-2" step="3" length="3" numToSelect="2" coprime/>h</p>
expect:
    shows: "a⟦e0041⟧b c⟦e0042⟧d e⟦e0043⟧f g⟦e0041⟧h"
    diagnostics:
        - { level: error, marks: '<selectFromSequence from="-2" step="3" length="3" numToSelect="2" coprime/>', code: doenet-e0041 }
        - { level: error, marks: '<selectFromSequence from="2.5" to="5.5" numToSelect="2" coprime/>', code: doenet-e0041 }
        - { level: error, marks: '<selectFromSequence from="2" step="4" length="4" numToSelect="2" coprime/>', code: doenet-e0042 }
        - { level: error, marks: '<selectFromSequence from="2" to="2" numToSelect="2" withReplacement coprime/>', code: doenet-e0043 }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: with one number drawn in every variant, coprime does nothing, a warning at it, and any value is drawn
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence name="a" from="4" to="8" step="4" coprime/> <boolean>$a = 4 or $a = 8</boolean></p>
    <p><selectFromSequence name="b" from="0" to="3" numToSelect="1" coprime/> <boolean>$b >= 0 and $b <= 3</boolean></p>
    <p><selectFromSequence name="n" from="1" to="1"/> <selectFromSequence name="c" from="4" to="8" step="4" numToSelect="$n" coprime/> <boolean>$c = 4 or $c = 8</boolean></p>
variants: [1, 2]
expect:
    shows: "«a» true «b» true 1 «c» true"
    diagnostics:
        - { level: warning, marks: coprime }
        - { level: warning, marks: coprime }
        - { level: warning, marks: coprime }
expectedFailures:
    js:
        ref: "#3933"
        reason: "each is an error at the whole tag, and draws nothing"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no warning at "coprime"'
            - 'after the load (variant 1): unexpected error doenet-e0042 at "<selectFromSequence name=\"a\"'
            - 'after the load (variant 1): unexpected error doenet-e0041 at "<selectFromSequence name=\"b\"'
            - 'after the load (variant 1): unexpected error doenet-e0042 at "<selectFromSequence name=\"c\"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no warning at "coprime"'
            - 'after the load (variant 2): unexpected error doenet-e0042 at "<selectFromSequence name=\"a\"'
            - 'after the load (variant 2): unexpected error doenet-e0041 at "<selectFromSequence name=\"b\"'
            - 'after the load (variant 2): unexpected error doenet-e0042 at "<selectFromSequence name=\"c\"'
    cells:
        ref: "#3933, #3012"
        reason: "the first two are an error at the whole tag; a computed numToSelect is refused"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no warning at "coprime"'
            - 'after the load (variant 1): unexpected error cells-choice-domain at "<selectFromSequence name=\"a\"'
            - 'after the load (variant 1): unexpected error cells-choice-domain at "<selectFromSequence name=\"b\"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectFromSequence name=\"c\"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no warning at "coprime"'
            - 'after the load (variant 2): unexpected error cells-choice-domain at "<selectFromSequence name=\"a\"'
            - 'after the load (variant 2): unexpected error cells-choice-domain at "<selectFromSequence name=\"b\"'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectFromSequence name=\"c\"'
```

```yaml case
principle: [DIAGNOSTICS-2.8, CHOICES-2.10]
name: a coprime that does nothing is a warning, and doesn't stop the count of unique variants
doenetML: <p><selectFromSequence name="b" from="1" to="3" coprime/> <boolean>$b >= 1 and $b <= 3</boolean></p>
variants: [1, 2]
expect:
    shows: "«b» true"
    diagnostics:
        - { level: warning, marks: coprime }
expectedFailures:
    js:
        ref: "#3933, #3888"
        reason: "no warning at coprime, and an info that variants may repeat (i0026)"
        fails:
            - 'after the load (variant 1): no warning at "coprime"'
            - 'after the load (variant 1): unexpected info doenet-i0026 at "<selectFromSequence name=\"b\"'
            - 'after the load (variant 2): no warning at "coprime"'
            - 'after the load (variant 2): unexpected info doenet-i0026 at "<selectFromSequence name=\"b\"'
    cells:
        ref: "#3933"
        reason: "no warning at coprime"
        fails:
            - 'after the load (variant 1): no warning at "coprime"'
            - 'after the load (variant 2): no warning at "coprime"'
```

```yaml case
principle: CHOICES-2.5
name: with a computed numToSelect, coprime is decided by every count it can take
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence name="n" from="1" to="2"/></p>
    <p>a<selectFromSequence from="4" to="8" step="4" numToSelect="$n" coprime/>b</p>
    <p><selectFromSequence name="m" from="2" to="3" numToSelect="$n" coprime/> <boolean>$m[1] = 2 or $m[1] = 3</boolean></p>
variants: [1, 2, 3, 4]
expect:
    shows: "«n» a⟦⟧b «m» true"
    diagnostics:
        - { level: error, marks: '<selectFromSequence from="4" to="8" step="4" numToSelect="$n" coprime/>' }
expectedFailures:
    cells:
        ref: "#3012"
        reason: "a computed numToSelect is refused, so the selection that could be made is an error box too"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-banned at "<selectFromSequence name=\"m\"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-banned at "<selectFromSequence name=\"m\"'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): unexpected error cells-banned at "<selectFromSequence name=\"m\"'
            - "after the load (variant 4): shows"
            - 'after the load (variant 4): unexpected error cells-banned at "<selectFromSequence name=\"m\"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: coprime does nothing for letters or beside excludeCombinations, a warning at it
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence name="l" type="letters" from="a" to="b" coprime/> <boolean>$l = a or $l = b</boolean></p>
    <p><selectFromSequence name="e" from="2" to="4" step="2" numToSelect="2" coprime excludeCombinations="(4 2)"/></p>
variants: [1, 2]
expect:
    shows: "«l» true 2, 4"
    diagnostics:
        - { level: warning, marks: coprime }
        - { level: warning, marks: coprime }
expectedFailures:
    js:
        ref: "#3890"
        reason: "each warning marks the whole tag, not coprime"
        fails:
            - 'after the load (variant 1): no warning at "coprime"'
            - 'after the load (variant 1): unexpected warning doenet-w0051 at "<selectFromSequence name=\"l\"'
            - 'after the load (variant 1): unexpected warning doenet-w0052 at "<selectFromSequence name=\"e\"'
            - 'after the load (variant 2): no warning at "coprime"'
            - 'after the load (variant 2): unexpected warning doenet-w0051 at "<selectFromSequence name=\"l\"'
            - 'after the load (variant 2): unexpected warning doenet-w0052 at "<selectFromSequence name=\"e\"'
    cells:
        ref: "#3890"
        reason: "each warning marks the whole tag, not coprime"
        fails:
            - 'after the load (variant 1): no warning at "coprime"'
            - 'after the load (variant 1): unexpected warning doenet-w0051 at "<selectFromSequence name=\"l\"'
            - 'after the load (variant 1): unexpected warning doenet-w0052 at "<selectFromSequence name=\"e\"'
            - 'after the load (variant 2): no warning at "coprime"'
            - 'after the load (variant 2): unexpected warning doenet-w0051 at "<selectFromSequence name=\"l\"'
            - 'after the load (variant 2): unexpected warning doenet-w0052 at "<selectFromSequence name=\"e\"'
```

## Sorting the picks

### selectFromSequence.sort: `sort` puts the picks in order

**Statement.** `sort="increasing"` puts the values drawn in increasing order, `sort="decreasing"`
in decreasing order, and `sort="unsorted"`, the default, leaves them in the order drawn. `sort`
written with no value, or `true`, is `increasing`, and `false` is `unsorted`, in any case
(ATTRIBUTES-1.1). Letters are ordered as their sequence counts them, so `z` comes before `aa`.
A value drawn more than once, with `withReplacement`, appears that many times, side by side.
Maths have no order, so on a selection of maths `sort` does nothing, and is a warning at it
(DIAGNOSTICS-2.8).

```yaml case
name: sort puts the picks in increasing or decreasing order
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence from="1" to="5" numToSelect="5" sort="increasing"/></p>
    <p><selectFromSequence from="1" to="5" numToSelect="5" sort="decreasing"/></p>
    <p><selectFromSequence from="1" to="5" numToSelect="5" sort/></p>
    <p><selectFromSequence from="1" to="5" numToSelect="5" sort=" TRUE "/></p>
    <p><selectFromSequence type="letters" from="y" to="ab" numToSelect="4" sort/></p>
    <p><selectFromSequence type="letters" from="y" to="ab" numToSelect="4" sort="decreasing"/></p>
variants: [1, 2]
expect:
    shows: "1, 2, 3, 4, 5 5, 4, 3, 2, 1 1, 2, 3, 4, 5 1, 2, 3, 4, 5 y, z, aa, ab ab, aa, z, y"
```

```yaml case
name: drawn with withReplacement, sorted values that are equal sit side by side
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence name="s" from="1" to="3" numToSelect="6" withReplacement sort/> <boolean>$s[1] &lt;= $s[2] and $s[2] &lt;= $s[3] and $s[3] &lt;= $s[4] and $s[4] &lt;= $s[5] and $s[5] &lt;= $s[6]</boolean></p>
    <p><selectFromSequence name="t" from="1" to="3" numToSelect="6" withReplacement sort="decreasing"/> <boolean>$t[1] >= $t[2] and $t[2] >= $t[3] and $t[3] >= $t[4] and $t[4] >= $t[5] and $t[5] >= $t[6]</boolean></p>
variants: [1, 2, 3, 4]
expect: { shows: "«s» true «t» true" }
```

```yaml case
name: sort false, in any case, is read with no diagnostic
doenetML: <p><selectFromSequence name="s" from="1" to="2" numToSelect="2" sort="False"/> <boolean>$s[1] != $s[2]</boolean></p>
variants: [1, 2, 3]
expect: { shows: "«s» true" }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: sort on a selection of maths does nothing, a warning at it
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence type="math" from="x" step="x" length="3" numToSelect="3" sort/></p>
expect:
    shows: "«m»"
    diagnostics:
        - { level: warning, marks: sort }
expectedFailures:
    js:
        ref: "#3922"
        reason: "no warning at sort"
        fails:
            - 'after the load: no warning at "sort"'
    cells:
        ref: "#3922"
        reason: "no warning at sort"
        fails:
            - 'after the load: no warning at "sort"'
```

## Its values

### selectFromSequence.fixed: the values drawn are fixed, unless `fixed="false"`

**Statement.** The values drawn are fixed: an input bound to one snaps back (INHERITANCE-2.3).
With `fixed="false"`, a value written into one, by an input bound to it, replaces it and is kept,
through a reload too; the others stay as drawn. `fixed` may read a value, such as an input: while it is
true, a write is refused, and once it is false, writes are taken.

```yaml case
principle: INHERITANCE-2.3
name: a value drawn is fixed, and with fixed false it takes a value, kept through a reload
doenetML: |
    <p><selectFromSequence name="a" from="5" to="5"/> <selectFromSequence name="b" from="6" to="6" fixed="false"/> <selectFromSequence name="c" from="1" to="1" numToSelect="2" withReplacement fixed="false"/></p>
    <mathInput name="ma">$a</mathInput> <mathInput name="mb">$b</mathInput> <mathInput name="mc" bindValueTo="$c[2]"/>
expect:
    shows: "5 6 1, 1 [5] [6] [1]"
    diagnostics:
        - { level: warning, marks: <mathInput name="ma">$a</mathInput> }
steps:
    - do: typeMath
      name: ma
      value: "9"
      expect:
          shows: "5 6 1, 1 [5] [6] [1]"
          diagnostics:
              - { level: warning, marks: <mathInput name="ma">$a</mathInput> }
    - do: typeMath
      name: mb
      value: "8"
      expect:
          shows: "5 8 1, 1 [5] [8] [1]"
          diagnostics:
              - { level: warning, marks: <mathInput name="ma">$a</mathInput> }
    - do: typeMath
      name: mc
      value: "7"
      expect:
          shows: "5 8 1, 7 [5] [8] [7]"
          diagnostics:
              - { level: warning, marks: <mathInput name="ma">$a</mathInput> }
    - do: reload
      expect:
          shows: "5 8 1, 7 [5] [8] [7]"
          diagnostics:
              - { level: warning, marks: <mathInput name="ma">$a</mathInput> }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at a binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"ma\">$a</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ma\">$a</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ma\">$a</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ma\">$a</mathInput>"'
            - 'after step 4 (reload): no warning at "<mathInput name=\"ma\">$a</mathInput>"'
    cells:
        ref: "#3892, #3178"
        reason: "fixed false is ignored, so the writes snap back; no warning at a binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"ma\">$a</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ma\">$a</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ma\">$a</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ma\">$a</mathInput>"'
            - 'after step 4 (reload): no warning at "<mathInput name=\"ma\">$a</mathInput>"'
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (reload): shows"
```

```yaml case
principle: INHERITANCE-2.3
name: fixed read from an input refuses a write while true and takes one while false
doenetML: |
    <booleanInput name="f" prefill="true"/>
    <p><selectFromSequence name="b" fixed="$f" from="6" to="6"/></p>
    <mathInput name="mb">$b</mathInput>
expect: { shows: "[true] 6 [6]" }
steps:
    - do: typeMath
      name: mb
      value: "8"
      expect: { shows: "[true] 6 [6]" }
    - do: setBoolean
      name: f
      value: false
      expect: { shows: "[false] 6 [6]" }
    - do: typeMath
      name: mb
      value: "9"
      expect: { shows: "[false] 9 [9]" }
    - do: setBoolean
      name: f
      value: true
      expect: { shows: "[true] 9 [9]" }
    - do: typeMath
      name: mb
      value: "3"
      expect: { shows: "[true] 9 [9]" }
expectedFailures:
    cells:
        ref: "#3892"
        reason: "fixed false is ignored, so the write snaps back"
        fails:
            - "after step 3 (typeMath): shows"
            - "after step 4 (setBoolean): shows"
            - "after step 5 (typeMath): shows"
```

### selectFromSequence.display: the display settings act on the values drawn

**Statement.** `displayDigits`, `displayDecimals` and `padZeros` act on the numbers drawn, and pass
to a reference that is the whole content of a value component and to a list of one of them
(INHERITANCE-1.8).

```yaml case
principle: INHERITANCE-1.8
name: the display settings act on the values drawn, and pass to a reference to one
doenetML: |
    <p><selectFromSequence name="a" from="1.123456" to="1.123456" displayDigits="3"/> <number>$a</number> <list>$a</list></p>
    <p><selectFromSequence name="d" from="1.1" to="1.1" displayDecimals="3" padZeros/> <number>$d</number></p>
expect: { shows: "1.12 1.12 1.12 1.100 1.100" }
expectedFailures:
    cells:
        ref: "#3892"
        reason: "displayDecimals and padZeros don't pass to a number of the value"
        fails:
            - "after the load: shows"
```
