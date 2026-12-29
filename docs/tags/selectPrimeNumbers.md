# `<selectPrimeNumbers>` and `<samplePrimeNumbers>`

What a `<selectPrimeNumbers>` selects: prime numbers from a range, chosen once from the
document's variant. `<samplePrimeNumbers>`, which samples primes from a range the same way and
draws again, is stated here too, as `selectPrimeNumbers.sample-…`. Their cases are run on both
cores, under `Principle cases > <core> core > tags/selectPrimeNumbers.md`; the format is in
[the tag specs' README](README.md).

A `<selectPrimeNumbers>` is a `<selectFromSequence>` whose values are the primes of its range: it
takes `numToSelect`, `withReplacement`, `excludeCombinations` and `sort` as a
`<selectFromSequence>` does, and only what is its own is stated here. What every selection does is
the principles':

- **It is made once, from the variant** (CHOICES-1.1): an extend and a reload show the same
  picks, and a selection in an iteration depends only on its position (CHOICES-2.3).
- **What its parameters may read** (CHOICES-2.1): literals, other selections, a repeat's index;
  an input or a sampler is an error at load.
- **It never fails by chance, and is proven possible at load** (CHOICES-2.4, CHOICES-2.5): a
  range with too few primes for what is asked is an error in every variant.
- **One pick stands for its value; several are a collection** (CHOICES-1.8, LISTS-1.3): its
  items show separated by commas (LISTS-1.1), and `$s[k]` is the k-th.
- **It counts toward unique variants** as CHOICES-2.10 says: `excludeCombinations` stops the
  count, with an info at the selection.

Each case checks that a draw is one it may be with a `<boolean>` written in the document, in
several variants: no case pins which value a variant draws. A case that checks that a sampler drew
again compares five draws from a range of over a thousand primes with `«≠a»`, so that a repeat by
chance is negligible.

## Selecting

### selectPrimeNumbers.primes: it selects primes from `from` to `to`, 2 to 100 by default

**Statement.** A `<selectPrimeNumbers>` selects from the prime numbers p with `from` ≤ p ≤ `to`.
`from` is 2 and `to` is 100 unless written, and neither need be prime: `from="9" to="39"` selects
from 11, 13, …, 37. `exclude` leaves values out; an excluded number that isn't a prime of the range
leaves nothing out. A range with fewer primes than are asked for, including a range with none, is an
error at load, at the selection, in every variant (CHOICES-2.5), and the document shows an error
box in its place. A `numToSelect` of 0 selects nothing, with no error.

```yaml case
name: with nothing written, a prime from 2 to 100
doenetML: <p><selectPrimeNumbers name="s"/></p><p><boolean>$s elementof {2,3,5,7,11,13,17,19,23,29,31,37,41,43,47,53,59,61,67,71,73,79,83,89,97}</boolean></p>
variants: [1, 2, 3]
expect: { shows: "«s» true" }
```

```yaml case
name: from and to need not be prime, and exclude leaves values out
doenetML: |
    <p><selectPrimeNumbers name="a" from="9" to="39" exclude="19 21 40"/></p>
    <p><selectPrimeNumbers name="b" from="50"/></p>
    <p><selectPrimeNumbers name="c" to="6"/></p>
    <p><boolean>$a elementof {11,13,17,23,29,31,37}</boolean> <boolean>$b elementof {53,59,61,67,71,73,79,83,89,97}</boolean> <boolean>$c elementof {2,3,5}</boolean></p>
variants: [1, 2, 3]
expect: { shows: "«a» «b» «c» true true true" }
expectedFailures:
    js:
        ref: "#3888"
        reason: "an info that some variants may repeat, at a constant exclude with from"
        fails:
            - 'after the load (variant 1): unexpected info doenet-i0034 at "<selectPrimeNumbers name=\"a\"'
            - 'after the load (variant 2): unexpected info doenet-i0034 at "<selectPrimeNumbers name=\"a\"'
            - 'after the load (variant 3): unexpected info doenet-i0034 at "<selectPrimeNumbers name=\"a\"'
```

```yaml case
name: a prime at either end of the range may be selected
doenetML: <p><selectPrimeNumbers from="7" to="7"/> <selectPrimeNumbers from="96" to="98"/> <selectPrimeNumbers from="1" to="2"/></p>
variants: [1, 2]
expect: { shows: "7 97 2" }
```

```yaml case
name: a range with too few primes is an error at load
doenetML: <p>a<selectPrimeNumbers from="2" to="6" numToSelect="4"/>b</p><p>c<selectPrimeNumbers from="24" to="28"/>d</p><p>e<selectPrimeNumbers from="30" to="10"/>f</p><p>g<selectPrimeNumbers numToSelect="0"/>h</p>
variants: [1, 2]
expect:
    shows: "a⟦⟧b c⟦⟧d e⟦⟧f gh"
    diagnostics:
        - { level: error, marks: <selectPrimeNumbers from="2" to="6" numToSelect="4"/> }
        - { level: error, marks: <selectPrimeNumbers from="24" to="28"/> }
        - { level: error, marks: <selectPrimeNumbers from="30" to="10"/> }
```

```yaml case
name: primes excluded are never selected, and with nothing written every prime from 2 to 100 may be, made certain by selecting every prime left
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectPrimeNumbers from="9" to="39" exclude="19" numToSelect="7" sort/></p>
    <p><selectPrimeNumbers from="1020" to="1050" exclude="1031 1049" numToSelect="3" sort/></p>
    <p><selectPrimeNumbers numToSelect="25" sort/></p>
    <p>a<selectPrimeNumbers from="9" to="39" exclude="19" numToSelect="8"/>b</p>
    <p>c<selectPrimeNumbers from="1020" to="1050" exclude="1031 1049" numToSelect="4"/>d</p>
variants: [1, 2]
expect:
    shows: "11, 13, 17, 23, 29, 31, 37 1021, 1033, 1039 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97 a⟦⟧b c⟦⟧d"
    diagnostics:
        - { level: error, marks: <selectPrimeNumbers from="9" to="39" exclude="19" numToSelect="8"/> }
        - { level: error, marks: <selectPrimeNumbers from="1020" to="1050" exclude="1031 1049" numToSelect="4"/> }
```

```yaml case
name: primes are selected from large ranges
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectPrimeNumbers from="999980" to="1000000"/> <selectPrimeNumbers from="999950" to="1000000" numToSelect="5" sort/></p>
    <p><samplePrimeNumbers from="99985" to="99990" numSamples="2"/></p>
    <p><selectPrimeNumbers name="s" numToSelect="100" to="1000000"/></p><p>$s.numItems</p>
variants: [1, 2]
expect: { shows: "999983 999953, 999959, 999961, 999979, 999983 99989, 99989 «s» 100" }
```

### selectPrimeNumbers.like-select-from-sequence: several primes, combinations and order, as `<selectFromSequence>` takes them

**Statement.** `numToSelect`, `withReplacement`, `excludeCombinations` and `sort` act on the
primes of the range as they act on a `<selectFromSequence>`'s values
(`selectFromSequence.num-to-select`, `selectFromSequence.exclude-combinations`,
`selectFromSequence.sort`): `numToSelect` primes, all different unless `withReplacement`; a
combination `excludeCombinations` lists, `_` matching any value, is never selected, and the combinations may be written with references to lists and values that can't change (CHOICES-2.1); and `sort`
orders them, increasing with `sort` or `sort="true"`, decreasing with `sort="decreasing"`, as
selected with `sort="false"` or none.

```yaml case
name: several primes are all different, and withReplacement lets them repeat
doenetML: |
    <p><selectPrimeNumbers name="s" from="1020" to="1050" exclude="1031 1049" numToSelect="2"/></p>
    <p><selectPrimeNumbers name="t" to="5" numToSelect="6" withReplacement/></p>
    <p><boolean>$s[1] elementof {1021,1033,1039} and $s[2] elementof {1021,1033,1039} and $s[1] != $s[2]</boolean> <boolean>$t[1] elementof {2,3,5} and $t[2] elementof {2,3,5} and $t[3] elementof {2,3,5} and $t[4] elementof {2,3,5} and $t[5] elementof {2,3,5} and $t[6] elementof {2,3,5}</boolean></p>
variants: [1, 2, 3]
expect: { shows: "«s» «t» true true" }
expectedFailures:
    js:
        ref: "#3888"
        reason: "an info that some variants may repeat, at a constant exclude with from"
        fails:
            - 'after the load (variant 1): unexpected info doenet-i0034 at "<selectPrimeNumbers name=\"s\"'
            - 'after the load (variant 2): unexpected info doenet-i0034 at "<selectPrimeNumbers name=\"s\"'
            - 'after the load (variant 3): unexpected info doenet-i0034 at "<selectPrimeNumbers name=\"s\"'
```

```yaml case
name: a combination excludeCombinations lists is never selected, _ matching any value, and each such selection has an info
doenetML: |
    <p><selectPrimeNumbers name="s" numToSelect="2" from="3" to="7" excludeCombinations="(3 7) (7 3) (3 5) (5 3)"/></p>
    <p><selectPrimeNumbers name="t" numToSelect="3" to="5" withReplacement excludeCombinations="(2 2 _) (2 _ 2) (_ 2 2) (2 2 _)"/></p>
    <p><boolean>($s[1] = 5 and $s[2] = 7) or ($s[1] = 7 and $s[2] = 5)</boolean> <boolean>not ($t[1] = 2 and $t[2] = 2) and not ($t[1] = 2 and $t[3] = 2) and not ($t[2] = 2 and $t[3] = 2)</boolean></p>
variants: [1, 2, 3, 4]
expect:
    shows: "«s» «t» true true"
    diagnostics:
        - { level: info, marks: '<selectPrimeNumbers name="s" numToSelect="2" from="3" to="7" excludeCombinations="(3 7) (7 3) (3 5) (5 3)"/>' }
        - { level: info, marks: '<selectPrimeNumbers name="t" numToSelect="3" to="5" withReplacement excludeCombinations="(2 2 _) (2 _ 2) (_ 2 2) (2 2 _)"/>' }
expectedFailures:
    js:
        ref: "#3888"
        reason: "one info in the document, at its first such selection only"
        fails:
            - 'after the load (variant 1): no info at "<selectPrimeNumbers name=\"t\"'
            - 'after the load (variant 2): no info at "<selectPrimeNumbers name=\"t\"'
            - 'after the load (variant 3): no info at "<selectPrimeNumbers name=\"t\"'
            - 'after the load (variant 4): no info at "<selectPrimeNumbers name=\"t\"'
```

```yaml case
name: combinations are left out in the order written, with _ at any place, beside values of exclude that aren't primes of the range
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectPrimeNumbers name="a" numToSelect="2" from="1020" to="1050" exclude="19 1031 1036 1037 1038 1049 1050 1061" excludeCombinations="(1021 1033) (1033 1039) (1039 1021)"/></p>
    <p><selectPrimeNumbers name="b" numToSelect="3" withReplacement to="3" excludeCombinations="(2 2 _) (2 _ 2) (_ 2 2) (5 2 2) (2 2 2) (2 2 _)"/></p>
    <p><selectPrimeNumbers name="c" numToSelect="4" withReplacement from="3" to="11" excludeCombinations="(3 _ _ _) (_ 5 _ _) (_ _ 7 _) (_ _ _ 11)"/></p>
    <p><selectPrimeNumbers name="d" numToSelect="3" to="5" excludeCombinations="(2 _ _) (_ 3 _) (_ _ 5)"/></p>
    <p><boolean>($a[1] = 1021 and $a[2] = 1039) or ($a[1] = 1033 and $a[2] = 1021) or ($a[1] = 1039 and $a[2] = 1033)</boolean> <boolean>not (($b[1] = 2 and $b[2] = 2) or ($b[1] = 2 and $b[3] = 2) or ($b[2] = 2 and $b[3] = 2))</boolean> <boolean>$c[1] != 3 and $c[2] != 5 and $c[3] != 7 and $c[4] != 11</boolean> <boolean>$d[1] != 2 and $d[2] != 3 and $d[3] != 5 and $d[1] != $d[2] and $d[1] != $d[3] and $d[2] != $d[3]</boolean></p>
variants: [1, 2, 3, 4, 5, 6, 7, 8]
expect: { shows: "«a» «b» «c» «d» true true true true" }
```

```yaml case
name: ten primes each left out at its own place are all different, none in its place
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectPrimeNumbers name="s" numToSelect="10" to="30" excludeCombinations="(2 _ _ _ _ _ _ _ _ _) (_ 3 _ _ _ _ _ _ _ _) (_ _ 5 _ _ _ _ _ _ _) (_ _ _ 7 _ _ _ _ _ _) (_ _ _ _ 11 _ _ _ _ _) (_ _ _ _ _ 13 _ _ _ _) (_ _ _ _ _ _ 17 _ _ _) (_ _ _ _ _ _ _ 19 _ _) (_ _ _ _ _ _ _ _ 23 _) (_ _ _ _ _ _ _ _ _ 29)"/></p>
    <p><sort>$s</sort> <boolean>$s[1] != 2 and $s[2] != 3 and $s[3] != 5 and $s[4] != 7 and $s[5] != 11 and $s[6] != 13 and $s[7] != 17 and $s[8] != 19 and $s[9] != 23 and $s[10] != 29</boolean></p>
# with the combinations ignored, ten primes selected would have none in its place about one time in three, so eight variants
variants: [1, 2, 3, 4, 5, 6, 7, 8]
expect: { shows: "«s» 2, 3, 5, 7, 11, 13, 17, 19, 23, 29 true" }
expectedFailures:
    cells:
        ref: "#4638"
        reason: "more than 60 values and combinations' entries left out is refused (cells-unsupported)"
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - "after the load (variant 3): shows"
            - "after the load (variant 4): shows"
            - "after the load (variant 5): shows"
            - "after the load (variant 6): shows"
            - "after the load (variant 7): shows"
            - "after the load (variant 8): shows"
            - 'unexpected error cells-unsupported at "<selectPrimeNumbers name=\"s\"'
```

```yaml case
principle: [CHOICES-2.5, DIAGNOSTICS-2.2]
name: with numToSelect from another selection, as many primes as it picks, and an index past this variant's count a blank, with an info in every variant
doenetML: |
    <variantControl numVariants="2"/>
    <select name="n"><option selectForVariants="a"><number>1</number></option><option selectForVariants="b"><number>3</number></option></select>
    <p><selectPrimeNumbers name="s" to="30" numToSelect="$n"/></p>
    <p>|$s[2]| $s.numItems</p>
variants: [1]
expect:
    shows: "1 «a» |＿| 1"
    diagnostics:
        - level: info
          marks: <select name="n"><option selectForVariants="a"><number>1</number></option><option selectForVariants="b"><number>3</number></option></select>
        - { level: info, marks: "$s[2]" }
steps:
    - do: load
      variant: 2
      expect:
          shows: "3 «b» |«c»| 3"
          diagnostics:
              - level: info
                marks: <select name="n"><option selectForVariants="a"><number>1</number></option><option selectForVariants="b"><number>3</number></option></select>
              - { level: info, marks: "$s[2]" }
expectedFailures:
    js:
        ref: "#3906"
        reason: "no info at an index past this variant's count"
        fails:
            - 'no info at "$s[2]"'
    cells:
        ref: "#3222, #3906"
        reason: "the info that variants may repeat is at the tag, and none at an index past this variant's count"
        fails:
            - 'no info at "$s[2]"'
            - 'unexpected info doenet-i0023 at "<selectPrimeNumbers name=\"s\" to=\"30\" numToSelect=\"$n\"/>"'
```

```yaml case
name: excludeCombinations may read lists and values that can't change
doenetML: |
    <setup><list type="number" name="ec">1021 1033</list><number name="e1">1033</number><number name="e2">1039</number><math name="e3">1021</math></setup>
    <p><selectPrimeNumbers numToSelect="2" name="s" from="1020" to="1050" exclude="1031 1049" excludeCombinations="$ec ($e1 1039) ($e2 $e3)"/></p>
    <p><boolean>($s[1] = 1033 and $s[2] = 1021) or ($s[1] = 1021 and $s[2] = 1039) or ($s[1] = 1039 and $s[2] = 1033)</boolean></p>
    <p><selectPrimeNumbers numToSelect="2" from="1020" to="1034" exclude="1031" excludeCombinations="$ec"/></p>
variants: [1, 2, 3, 4, 5, 6, 7, 8]
# the list written bare is one combination, which leaves one order of two primes
expect:
    shows: "«s» true 1033, 1021"
    diagnostics:
        - level: info
          marks: <selectPrimeNumbers numToSelect="2" name="s" from="1020" to="1050" exclude="1031 1049" excludeCombinations="$ec ($e1 1039) ($e2 $e3)"/>
        - level: info
          marks: <selectPrimeNumbers numToSelect="2" from="1020" to="1034" exclude="1031" excludeCombinations="$ec"/>
expectedFailures:
    js:
        ref: "#3888"
        reason: "one info in the document, at its first such selection only"
        fails:
            - 'no info at "<selectPrimeNumbers numToSelect=\"2\" from=\"1020\" to=\"1034\"'
```

```yaml case
name: sort orders the primes selected, false in any case leaves them as selected, and sort doesn't stop the count of unique variants
doenetML: |
    <p><selectPrimeNumbers name="a" to="13" numToSelect="5" sort/></p>
    <p><selectPrimeNumbers name="b" to="13" numToSelect="5" sort="true"/></p>
    <p><selectPrimeNumbers name="c" to="13" numToSelect="5" sort="decreasing"/></p>
    <p><boolean>$a[1] &lt; $a[2] and $a[2] &lt; $a[3] and $a[3] &lt; $a[4] and $a[4] &lt; $a[5]</boolean> <boolean>$b[1] &lt; $b[2] and $b[2] &lt; $b[3] and $b[3] &lt; $b[4] and $b[4] &lt; $b[5]</boolean> <boolean>$c[1] > $c[2] and $c[2] > $c[3] and $c[3] > $c[4] and $c[4] > $c[5]</boolean></p>
    <p><selectPrimeNumbers name="t" to="30" numToSelect="10" sort="false"/> <boolean>$t[1] &lt; $t[2] and $t[2] &lt; $t[3] and $t[3] &lt; $t[4] and $t[4] &lt; $t[5] and $t[5] &lt; $t[6] and $t[6] &lt; $t[7] and $t[7] &lt; $t[8] and $t[8] &lt; $t[9] and $t[9] &lt; $t[10]</boolean></p>
    <p><selectPrimeNumbers name="u" to="30" numToSelect="10" sort="  FALSE  "/> <boolean>$u[1] &lt; $u[2] and $u[2] &lt; $u[3] and $u[3] &lt; $u[4] and $u[4] &lt; $u[5] and $u[5] &lt; $u[6] and $u[6] &lt; $u[7] and $u[7] &lt; $u[8] and $u[8] &lt; $u[9] and $u[9] &lt; $u[10]</boolean></p>
variants: [1, 2, 3]
# with sort false, in any case and with spaces, ten primes selected in increasing order by chance is one in 10!
expect: { shows: "«a» «b» «c» true true true «t» false «u» false" }
expectedFailures:
    js:
        ref: "#3888"
        reason: "an info at each sorted selection that variants may repeat"
        fails:
            - "unexpected info doenet-i0031"
```

## Sampling

### selectPrimeNumbers.sample-draws: `<samplePrimeNumbers>` samples primes from its range

**Statement.** A `<samplePrimeNumbers>` draws `numSamples` primes, 1 by default, each from the
primes p with `from` ≤ p ≤ `to` that `exclude` doesn't leave out, `from` and `to` being 2 and 100
unless written, as a `<selectPrimeNumbers>`'s are. Its draws may repeat. With `numSamples` of 1 it
is one value, and with more a collection of them (CHOICES-1.8, LISTS-1.3).

```yaml case
name: a sampler draws primes of its range, which may repeat
doenetML: |
    <p><samplePrimeNumbers name="s" from="50" numSamples="3"/></p>
    <p><samplePrimeNumbers name="t" to="20" exclude="2 3" numSamples="2"/></p>
    <p><samplePrimeNumbers name="u"/></p>
    <p><samplePrimeNumbers to="2" numSamples="3"/></p>
    <p><boolean>$s[1] elementof {53,59,61,67,71,73,79,83,89,97} and $s[2] elementof {53,59,61,67,71,73,79,83,89,97} and $s[3] elementof {53,59,61,67,71,73,79,83,89,97}</boolean> <boolean>$t[1] elementof {5,7,11,13,17,19} and $t[2] elementof {5,7,11,13,17,19}</boolean> <boolean>$u elementof {2,3,5,7,11,13,17,19,23,29,31,37,41,43,47,53,59,61,67,71,73,79,83,89,97}</boolean></p>
    <p>$s.numItems $t.numItems</p>
variants: [1, 2, 3]
expect: { shows: "«s» «t» «u» 2, 2, 2 true true true 3 2" }
```

```yaml case
name: a sampler never draws an excluded prime
doenetML: <p><samplePrimeNumbers from="17" to="23" exclude="17 23" numSamples="3"/></p>
variants: [1, 2, 3]
expect: { shows: "19, 19, 19" }
```

### selectPrimeNumbers.sample-redraws: a sampler draws again when what it reads changes, or when resampled

**Statement.** A `<samplePrimeNumbers>` is a sampler, not a selection (CHOICES-1.1): its
parameters may read what a reader changes, and it draws again from its new range when they change,
and when its `resample` action runs. Once its state is saved, a reload brings back every draw it
had. Without `variantDeterminesSeed`, two loads in the same variant with nothing saved draw
differently, so readers who get the same variant get different samples; with
`variantDeterminesSeed`, its draws come from the variant, so the same variant draws the same
primes on every load, and another variant draws its own.

```yaml case
name: a sampler follows its parameters as an input changes them
doenetML: |
    <mathInput name="n" prefill="2"/><mathInput name="m" prefill="10"/>
    <p><samplePrimeNumbers name="s" from="$m" to="$m+3" numSamples="$n"/></p>
    <p>$s.numItems <boolean>$s[1] >= $m and $s[1] &lt;= $m+3 and $s[2] >= $m and $s[2] &lt;= $m+3</boolean></p>
expect: { shows: "[2] [10] «a» 2 true", diagnostics: [{ level: info, marks: 'numSamples="$n"' }, { level: info, marks: 'from="$m"' }, { level: info, marks: 'to="$m+3"' }, { level: info, marks: '$s[1]' }, { level: info, marks: '$s[1]' }, { level: info, marks: '$s[2]' }, { level: info, marks: '$s[2]' }] }
steps:
    - do: typeMath
      name: m
      value: "20"
      expect: { shows: "[2] [20] 23, 23 2 true" }
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] [20] 23, 23, 23, 23 4 true" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "numSamples=\"$n\""'
            - 'no info at "from=\"$m\""'
            - 'no info at "to=\"$m+3\""'
            - 'no info at "$s[1]"'
            - 'no info at "$s[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numSamples=\"$n\""'
            - 'no info at "from=\"$m\""'
            - 'no info at "to=\"$m+3\""'
            - 'no info at "$s[1]"'
            - 'no info at "$s[2]"'
```

```yaml case
name: resample draws from the same range, and leaves another sampler as it was
doenetML: |
    <p><samplePrimeNumbers name="s" to="10" numSamples="2"/>|<samplePrimeNumbers name="t" from="1000" to="10000"/></p>
    <callAction name="b" actionName="resample" target="$s"><label>new</label></callAction>
    <p><boolean>$s[1] elementof {2,3,5,7} and $s[2] elementof {2,3,5,7}</boolean></p>
expect: { shows: "«s»|«t» new true" }
steps:
    - do: click
      name: b
      expect: { shows: "«s2»|«t» new true" }
    - do: reload
      expect: { shows: "«s2»|«t» new true" }
```

```yaml case
name: a reload brings back a sampler's draws, in any variant
doenetML: <p><samplePrimeNumbers from="50" to="1000" numSamples="3"/></p><p><samplePrimeNumbers to="1000"/></p>
variants: [1, 2, 3]
expect: { shows: "«a» «b»" }
steps:
    - do: reload
      expect: { shows: "«a» «b»" }
```

```yaml case
name: with variantDeterminesSeed, the same variant draws the same primes on every load
doenetML: |
    <setup><sequence length="3" name="q"/></setup>
    <p><samplePrimeNumbers numSamples="5" to="1000" variantDeterminesSeed/></p>
    <p><repeat for="$q"><samplePrimeNumbers to="1000" variantDeterminesSeed/></repeat></p>
variants: [1, 2]
expect: { shows: "«a» «b»" }
steps:
    - do: load
      expect: { shows: "«a» «b»" }
```

```yaml case
name: without variantDeterminesSeed, a new load in the same variant draws again, and a reload keeps the draws (five primes up to 10000, so a repeat by chance is negligible)
doenetML: <p name="p"><samplePrimeNumbers numSamples="5" to="10000"/></p>
variants: [1, 2]
expect: { shows: "«a»" }
steps:
    - do: load
      expect:
          shows: "«≠a»"
          showsOf:
              - { name: p, shows: "«b»" }
    - do: reload
      expect: { shows: "«b»" }
expectedFailures:
    cells:
        ref: "#3011"
        reason: "needs a prototype-side seed: the host (the bridge) gives no seed of a load's own, apart from the variant's, so a new load in the same variant draws the same; the core draws from whatever seed it is given"
        fails:
            - "after step 1 (load) (variant 1): shows"
            - "after step 1 (load) (variant 2): shows"
```

```yaml case
name: with variantDeterminesSeed, another variant draws its own primes (five primes up to 10000, so a repeat by chance is negligible)
doenetML: <p><samplePrimeNumbers numSamples="5" to="10000" variantDeterminesSeed/></p>
variants: [1]
expect: { shows: "«a»" }
steps:
    - do: load
      variant: 2
      expect: { shows: "«≠a»" }
    - do: load
      variant: 1
      expect: { shows: "«a»" }
```

```yaml case
name: resample draws again (five primes up to 10000, so a repeat by chance is negligible)
doenetML: |
    <p name="p"><samplePrimeNumbers name="s" to="10000" numSamples="5"/></p>
    <callAction name="b" actionName="resample" target="$s"><label>new</label></callAction>
expect:
    showsOf:
        - { name: p, shows: "«a»" }
steps:
    - do: click
      name: b
      expect:
          showsOf:
              - { name: p, shows: "«≠a»" }
```

```yaml case
name: a change to what its range reads draws again (five primes from over a thousand, so a repeat by chance is negligible)
doenetML: |
    <mathInput name="m" prefill="1000"/>
    <p name="p"><samplePrimeNumbers name="s" from="$m" to="$m+9000" numSamples="5"/></p>
expect:
    showsOf:
        - { name: p, shows: "«a»" }
    diagnostics:
        - { level: info, marks: 'from="$m"' }
        - { level: info, marks: 'to="$m+9000"' }
steps:
    - do: typeMath
      name: m
      value: "1001"
      expect:
          showsOf:
              - { name: p, shows: "«≠a»" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "from=\"$m\""'
            - 'no info at "to=\"$m+9000\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$m\""'
            - 'no info at "to=\"$m+9000\""'
```

```yaml case
name: a sampler draws again when its numSamples changes, and its exclude may read an input's list (five primes up to 10000, so a repeat by chance is negligible)
doenetML: |
    <mathInput name="n" prefill="5"/>
    <mathInput list prefill="2, 3, 5" name="ex"/>
    <list type="math" name="ml">$ex.list</list>
    <p name="p"><samplePrimeNumbers name="s" to="10000" numSamples="$n"/></p>
    <p name="q">$s[1] $s[2] $s[3] $s[4] $s[5]</p>
    <p name="r"><samplePrimeNumbers to="7" exclude="$ml" numSamples="3"/></p>
expect:
    showsOf:
        - { name: q, shows: "«a»" }
        - { name: r, shows: "7, 7, 7" }
    diagnostics:
        - { level: info, marks: 'numSamples="$n"' }
        - { level: info, marks: '$s[1]' }
        - { level: info, marks: '$s[2]' }
        - { level: info, marks: '$s[3]' }
        - { level: info, marks: '$s[4]' }
        - { level: info, marks: '$s[5]' }
steps:
    - do: typeMath
      name: n
      value: "6"
      expect:
          showsOf:
              - { name: q, shows: "«≠a»" }
              - { name: r, shows: "7, 7, 7" }
    - do: typeMath
      name: ex
      value: "2, 3, 7"
      expect:
          showsOf:
              - { name: r, shows: "5, 5, 5" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "numSamples=\"$n\""'
            - 'no info at "$s[1]"'
            - 'no info at "$s[2]"'
            - 'no info at "$s[3]"'
            - 'no info at "$s[4]"'
            - 'no info at "$s[5]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numSamples=\"$n\""'
            - 'no info at "$s[1]"'
            - 'no info at "$s[2]"'
            - 'no info at "$s[3]"'
            - 'no info at "$s[4]"'
            - 'no info at "$s[5]"'
```

```yaml case
name: with variantDeterminesSeed, prime samplers in a repeat draw the same on every load in a variant, and others in another (five primes up to 10000, so a repeat by chance is negligible)
doenetML: |
    <setup><sequence length="5" name="q"/></setup>
    <p><repeat for="$q"><samplePrimeNumbers to="10000" variantDeterminesSeed/></repeat></p>
variants: [1]
expect: { shows: "«a»" }
steps:
    - { do: load, expect: { shows: "«a»" } }
    - { do: load, variant: 2, expect: { shows: "«≠a»" } }
```
