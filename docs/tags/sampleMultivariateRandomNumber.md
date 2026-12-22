# `<sampleMultivariateRandomNumber>`

What a `<sampleMultivariateRandomNumber>` does: it draws `numDraws` items without replacement from
a population split into categories (`type="hypergeometric"`, the one distribution it has), and
shows how many of the drawn items fall in each category, one number per category; the moments it
reports (`means` and `variances`, with `numCategories`, `numTotal` and `numDraws`); its `type`,
which must be written; the parameters that describe no population, and a draw too large to make;
no categories at all; its `resample` action; and `variantDeterminesSeed`. This is a tag spec ([README](README.md)): each statement has
an id from what it says, `sampleMultivariateRandomNumber.draw`, and under it the cases that check
it, run on the JavaScript core and the cells core.

It is a **sampler**, not a selection (CHOICES-1.1), and it has no select form. What it shares with
`<sampleRandomNumbers>` (a `resample` action, `variantDeterminesSeed`, refusing a draw too large to
make promptly, sampling nothing where its parameters describe no distribution) it does in the same
way, stated here for this tag: `sampleRandomNumbers.unusable-parameters` and
`sampleRandomNumbers.draw-limit` state the same of a `<sampleRandomNumbers>`. What every sampler,
or every list, does is stated by the principles, and checked there; a statement here names the
principle:

- unlike a selection, it draws again when what it reads changes or when it is resampled, so a
  selection's parameters can't read it; with `variantDeterminesSeed` it draws from the variant,
  and without it two fresh loads in the same variant, with no saved state, draw differently;
  either way, once its state is saved, a reload restores its draws (CHOICES-1.1, CHOICES-2.1,
  SAVING-2.1);
- its numbers are a list: shown separated by commas, or with nothing between them with
  `displayWithCommas="false"`, which was written `asList` (LISTS-1.1); `$s[2]` is the second
  category's number and `$s.numItems` how many categories there are (LISTS-1.2);
- display settings written on it (`displayDecimals`, `padZeros`) act on the numbers it makes, as a
  list's own attributes act on its entries (LISTS-1.5, INHERITANCE-1.8);
- `means`, `variances`, `numCategories`, `numTotal`, `numDraws` and `type` describe it as a whole,
  so they are its own properties, and an index reaches one entry, `$s.means[2]` (LISTS-2.3);
- `<callAction actionName="resample">` runs its `resample` action (ACTIONS-1.5);
- parameters it can't draw from are an error at load when the DoenetML writes them, since the draw
  can't be honored as written (DIAGNOSTICS-1.1, DIAGNOSTICS-2.1), and an info when they read a
  value that can change (DIAGNOSTICS-2.2); nothing sampled is a blank, `＿` (DIAGNOSTICS-2.2,
  #3074).

A result reads as the principle cases do: `shows` is what the document shows, `＿` a blank. A draw
left to chance is written `«a»`, and its range is checked by a `<boolean>` written in the document,
over several variants. A case says that draws changed, after a resample or in another variant,
with `«≠a»`, only where a repeat by chance is negligible, and its name says so; how the draws are distributed (their
frequencies, or moments computed from many draws) isn't checked here: that needs the format
feature `statistics over draws`.

## Drawing

### sampleMultivariateRandomNumber.draw: one number per category, how many of `numDraws` items drawn without replacement fall in it

**Statement.** `<sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2"
numDraws="4"/>` draws `numDraws` items without replacement from a population whose categories have
the sizes `numInCategories` lists, and shows one number per category, in the order the categories
are written: how many of the drawn items are of that category. Each number is a whole number from
0 to its category's size, and together they add up to `numDraws`. Drawing the whole population
gives `numInCategories` itself; drawing nothing gives a 0 for each category; an empty category
always gets 0; and a single category gets every draw. Parameters that describe a population raise
no diagnostic.

```yaml case
name: each category's number is in range, and together they add up to numDraws
doenetML: |
    <p><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="5 3 2" numDraws="4"/></p>
    <p>|$s[2]|</p>
    <boolean>$s.numItems = 3 and $s[1] >= 0 and $s[1] <= 5 and $s[2] >= 0 and $s[2] <= 3 and $s[3] >= 0 and $s[3] <= 2 and round($s[1]) = $s[1] and round($s[2]) = $s[2] and round($s[3]) = $s[3] and $s[1] + $s[2] + $s[3] = 4</boolean>
variants: [1, 2, 3, 4, 5]
expect: { shows: "«a», «b», «c» |«b»| true" }
steps:
    - do: reload
      expect: { shows: "«a», «b», «c» |«b»| true" }
expectedFailures:
    cells:
        ref: "#3908"
        reason: "a reload in a variant other than the first brings back the first variant's draws"
        fails:
            - "after step 1 (reload) (variant 2): shows"
            - "after step 1 (reload) (variant 3): shows"
            - "after step 1 (reload) (variant 4): shows"
            - "after step 1 (reload) (variant 5): shows"
```

```yaml case
name: the whole population, none of it, an empty category and a single category
doenetML: |
    <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2" numDraws="10"/></p>
    <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2" numDraws="0"/></p>
    <p><sampleMultivariateRandomNumber name="e" type="hypergeometric" numInCategories="6 0 4" numDraws="3"/></p>
    <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="7" numDraws="3"/></p>
    <boolean>$e[2] = 0 and $e[1] + $e[3] = 3</boolean>
variants: [1, 2, 3]
expect: { shows: "5, 3, 2 0, 0, 0 «a», 0, «b» 3 true" }
expectedFailures:
    cells:
        ref: "#3908"
        reason: "a reload in a variant other than the first brings back the first variant's draws"
        fails:
            - "after a save and reload (variant 2): <p>"
            - "after a save and reload (variant 3): <p>"
```

## Moments

### sampleMultivariateRandomNumber.moments: `means` and `variances` are each category's, from the parameters

**Statement.** `$s.means` lists each category's expected number, `numDraws` times the category's
share of the population, n·Kᵢ/N, and `$s.variances` each category's variance,
n·(Kᵢ/N)·(1 − Kᵢ/N)·(N − n)/(N − 1), where N is `numTotal`, the population's size, Kᵢ the
category's size and n `numDraws`. `$s.numCategories` is the number of categories, `$s.numTotal` N
and `$s.numDraws` n. They describe the distribution, not the draws. A population of no items has
every mean and variance 0, and a population of one item every variance 0, where the formula would
divide 0 by 0.

```yaml case
name: the means, variances and sizes of a population of 5, 3 and 2, drawing 4
doenetML: |
    <sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="5 3 2" numDraws="4"/>
    <p name="m">$s.means</p>
    <p name="v">$s.variances</p>
    <p name="n">$s.numCategories $s.numTotal $s.numDraws</p>
expect:
    showsOf:
        - { name: m, shows: "2, 1.2, 0.8" }
        - { name: v, shows: "0.667, 0.56, 0.427" }
        - { name: n, shows: "3 10 4" }
    references:
        - { ref: "$s.means[1]", value: 2 }
        - { ref: "$s.means[2]", value: 1.2 }
        - { ref: "$s.means[3]", value: 0.8 }
        - { ref: "$s.variances[1]", value: 0.6666666666666666 }
        - { ref: "$s.variances[2]", value: 0.56 }
        - { ref: "$s.variances[3]", value: 0.4266666666666667 }
expectedFailures:
    cells:
        ref: "#3913"
        reason: "$s.means and $s.variances show only their first entry"
        fails:
            - "after the load: m shows"
            - "after the load: v shows"
```

```yaml case
name: a population of no items, and one of one item, have 0 where the formula divides 0 by 0
doenetML: |
    <p><sampleMultivariateRandomNumber name="z" type="hypergeometric" numInCategories="0 0" numDraws="0"/>|$z.means|$z.variances</p>
    <p><sampleMultivariateRandomNumber name="o" type="hypergeometric" numInCategories="1 0" numDraws="1"/>|$o.means|$o.variances</p>
expect: { shows: "0, 0|0, 0|0, 0 1, 0|1, 0|0, 0" }
expectedFailures:
    cells:
        ref: "#3913"
        reason: "$z.means and the others show only their first entry"
        fails:
            - "after the load: shows"
```

## Parameters

### sampleMultivariateRandomNumber.type: `type` must be written, and `hypergeometric` is the one it takes

**Statement.** `type` names the distribution, and `type="hypergeometric"` is the only one. It has no
default, on purpose, so a document keeps its meaning when other distributions are added. Without
`type`, the DoenetML can't be honored as written: an error at the tag, as a `<collect>` with no
`componentType` is (DIAGNOSTICS-2.1), and nothing is sampled, so it shows one blank per category,
with an error box after it (DIAGNOSTICS-1.2), and its `means` and `variances` are blanks, while
`numCategories` and `numTotal` still report the categories written. A `type`
it doesn't take (`type="gaussian"`) is an invalid keyword: an error at `type` (DIAGNOSTICS-2.8),
and the tag is made as if `type` weren't written, so it samples nothing in the same way; that
error is the only one (DIAGNOSTICS-2.4).

```yaml case
name: no type, or one it doesn't take, is an error and samples nothing
doenetML: |
    <p><sampleMultivariateRandomNumber name="a" numInCategories="5 3 2" numDraws="4"/></p>
    <p><sampleMultivariateRandomNumber name="b" type="gaussian" numInCategories="5 3 2" numDraws="4"/></p>
    <p><sampleMultivariateRandomNumber name="c" type="hypergeometric" numInCategories="5 3 2" numDraws="10"/></p>
    <p>|$b.type|$c.type|</p>
    <p>|$a.means|$a.variances|$b.means|$b.variances|$a.numCategories|$a.numTotal|</p>
expect:
    shows: "＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ 5, 3, 2 |＿|hypergeometric| |＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|3|10|"
    diagnostics:
        - { level: error, marks: '<sampleMultivariateRandomNumber name="a" numInCategories="5 3 2" numDraws="4"/>' }
        - { level: error, marks: type="gaussian" }
expectedFailures:
    js:
        ref: "#3936, #3072"
        reason: "a warning at the tag with no type, and an info and a warning for an unknown type; NaN for each category"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sampleMultivariateRandomNumber name=\"a\"'
            - 'after the load: no error at "type=\"gaussian\""'
            - 'after the load: unexpected warning doenet-w0137 at "<sampleMultivariateRandomNumber name=\"a\"'
            - 'after the load: unexpected info doenet-i0051 at "<sampleMultivariateRandomNumber name=\"b\"'
            - 'after the load: unexpected warning doenet-w0137 at "<sampleMultivariateRandomNumber name=\"b\"'
    cells:
        ref: "#3936, #3913, #4355"
        reason: "an unknown type is an error at the tag, not at type; each sampler shows only an error box, numCategories and numTotal are blanks, each list of moments shows one entry, and there is no type property"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "type=\"gaussian\""'
            - 'after the load: unexpected error cells-unknown-prop at "$b.type"'
            - 'after the load: unexpected error cells-unknown-prop at "$c.type"'
            - 'after the load: unexpected error cells-unsupported at "<sampleMultivariateRandomNumber name=\"b\"'
```

### sampleMultivariateRandomNumber.unusable-parameters: parameters that describe no population sample nothing, an error at the attribute the DoenetML writes

**Statement.** `numDraws` has no default. Where `numDraws` is missing, negative, not a whole number
or more than the population holds, or a category's size is negative or not a whole number, the
parameters describe no population that can be drawn from; so do a category, a population or a
`numDraws` too large for whole numbers to be counted exactly (past 2⁵³), and a draw so large that
making it would stop the page responding (more than about ten million random draws, counted as
`sampleRandomNumbers.draw-limit` counts them, by whichever of the items taken and the items left is
fewer). Then it samples nothing: it shows a blank for each category, and its `means` and
`variances` are blanks too (DIAGNOSTICS-2.2, #3074). Where the DoenetML writes the parameters, it is
an error at load (DIAGNOSTICS-1.1, DIAGNOSTICS-2.1), at the attribute that can't be drawn from:
`numInCategories` for a category or a total that can't be counted, `numDraws` for a draw that
can't be made from that population; with an error box after the tag (DIAGNOSTICS-1.2). A missing
`numDraws` is an error at the tag. Where they read a value that can change, it is an info, never an
error (DIAGNOSTICS-2.2). A resample samples nothing again, and the error stays, through a reload
too (DIAGNOSTICS-2.6).

```yaml case
name: each kind of unusable parameter samples nothing, with an error at the attribute
doenetML: |
    <p><sampleMultivariateRandomNumber name="a" type="hypergeometric" numInCategories="5 3 2"/></p>
    <p><sampleMultivariateRandomNumber name="b" type="hypergeometric" numInCategories="5 3 2" numDraws="11"/></p>
    <p><sampleMultivariateRandomNumber name="c" type="hypergeometric" numInCategories="5 3 2" numDraws="-1"/></p>
    <p><sampleMultivariateRandomNumber name="d" type="hypergeometric" numInCategories="5 3 2" numDraws="2.5"/></p>
    <p><sampleMultivariateRandomNumber name="e" type="hypergeometric" numInCategories="5.5 3 2" numDraws="4"/></p>
    <p><sampleMultivariateRandomNumber name="f" type="hypergeometric" numInCategories="5 -3 2" numDraws="4"/></p>
    <p><sampleMultivariateRandomNumber name="g" type="hypergeometric" numInCategories="1e308 5e307" numDraws="10"/></p>
    <p><sampleMultivariateRandomNumber name="h" type="hypergeometric" numInCategories="9007199254740991 9007199254740991" numDraws="10"/></p>
    <p><sampleMultivariateRandomNumber name="i" type="hypergeometric" numInCategories="1000000000 1000000000 1000000000" numDraws="1500000000"/></p>
    <p>|$a.means|$a.variances|$b.means|$b.variances|$c.means|$c.variances|$d.means|$d.variances|$e.means|$e.variances|$f.means|$f.variances|$g.means|$g.variances|$h.means|$h.variances|$i.means|$i.variances|</p>
expect:
    shows: "＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ |＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿, ＿|＿, ＿|＿, ＿|＿, ＿|＿, ＿|＿, ＿, ＿|＿, ＿, ＿|"
    diagnostics:
        - level: error
          marks: <sampleMultivariateRandomNumber name="a" type="hypergeometric" numInCategories="5 3 2"/>
        - { level: error, marks: numDraws="11" }
        - { level: error, marks: numDraws="-1" }
        - { level: error, marks: numDraws="2.5" }
        - { level: error, marks: numInCategories="5.5 3 2" }
        - { level: error, marks: numInCategories="5 -3 2" }
        - { level: error, marks: numInCategories="1e308 5e307" }
        - { level: error, marks: numInCategories="9007199254740991 9007199254740991" }
        - { level: error, marks: numDraws="1500000000" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each category and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sampleMultivariateRandomNumber name=\"a\"'
            - 'after the load: no error at "numDraws=\"11\""'
            - 'after the load: no error at "numDraws=\"-1\""'
            - 'after the load: no error at "numDraws=\"2.5\""'
            - 'after the load: no error at "numInCategories=\"5.5 3 2\""'
            - 'after the load: no error at "numInCategories=\"5 -3 2\""'
            - 'after the load: no error at "numInCategories=\"1e308 5e307\""'
            - 'after the load: no error at "numInCategories=\"9007199254740991 9007199254740991\""'
            - 'after the load: no error at "numDraws=\"1500000000\""'
            - 'after the load: unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"a\"'
            - 'after the load: unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"b\"'
            - 'after the load: unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"c\"'
            - 'after the load: unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"d\"'
            - 'after the load: unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"e\"'
            - 'after the load: unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"f\"'
            - 'after the load: unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"g\"'
            - 'after the load: unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"h\"'
            - 'after the load: unexpected warning doenet-w0136 at "<sampleMultivariateRandomNumber name=\"i\"'
    cells:
        ref: "#3914, #3074, #3913"
        reason: "no diagnostic, NaN for each category and moment, and each list of moments shows one entry"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sampleMultivariateRandomNumber name=\"a\"'
            - 'after the load: no error at "numDraws=\"11\""'
            - 'after the load: no error at "numDraws=\"-1\""'
            - 'after the load: no error at "numDraws=\"2.5\""'
            - 'after the load: no error at "numInCategories=\"5.5 3 2\""'
            - 'after the load: no error at "numInCategories=\"5 -3 2\""'
            - 'after the load: no error at "numInCategories=\"1e308 5e307\""'
            - 'after the load: no error at "numInCategories=\"9007199254740991 9007199254740991\""'
            - 'after the load: no error at "numDraws=\"1500000000\""'
```

```yaml case
name: a draw that leaves ten items of a large population is drawn, since it costs ten draws
doenetML: |
    <p><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="1000000000 1000000000 1000000000" numDraws="2999999990"/></p>
    <boolean>$s.numItems = 3 and $s[1] >= 999999990 and $s[2] >= 999999990 and $s[3] >= 999999990 and $s[1] + $s[2] + $s[3] = 2999999990</boolean>
expect: { shows: "«a» true" }
expectedFailures:
    cells:
        ref: "#3927"
        reason: "refused: NaN for each category, with no diagnostic"
        fails:
            - "after the load: shows"
```

```yaml case
name: a draw of 900000 items from thirteen categories is drawn, since it costs 900000 draws however many categories there are
doenetML: |
    <p><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="200000 200000 200000 200000 200000 200000 200000 200000 200000 200000 200000 200000 200000" numDraws="900000"/></p>
    <boolean>$s.numItems = 13 and <min>$s</min> >= 0 and $s[1] + $s[2] + $s[3] + $s[4] + $s[5] + $s[6] + $s[7] + $s[8] + $s[9] + $s[10] + $s[11] + $s[12] + $s[13] = 900000</boolean>
expect: { shows: "«a» true" }
expectedFailures:
    js:
        ref: "#3927"
        reason: "a violation: it multiplies the draw's cost by the number of categories − 1, so it refuses the draw: NaN for each category, with a warning at the tag"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0136 at "<sampleMultivariateRandomNumber name=\"s\"'
```

```yaml case
name: a resample and a reload sample nothing again, and keep the error
doenetML: |
    <p><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="5 3 2" numDraws="11"/></p>
    <callAction name="again" target="$s" actionName="resample"><label>Resample</label></callAction>
expect:
    shows: "＿, ＿, ＿ ⟦⟧ Resample"
    diagnostics:
        - { level: error, marks: numDraws="11" }
steps:
    - do: click
      name: again
      expect:
          shows: "＿, ＿, ＿ ⟦⟧ Resample"
          diagnostics:
              - { level: error, marks: numDraws="11" }
    - do: reload
      expect:
          shows: "＿, ＿, ＿ ⟦⟧ Resample"
          diagnostics:
              - { level: error, marks: numDraws="11" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each category"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numDraws=\"11\""'
            - 'after the load: unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"s\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "numDraws=\"11\""'
            - 'after step 1 (click): unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"s\"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): no error at "numDraws=\"11\""'
            - 'after step 2 (reload): unexpected warning doenet-w0135 at "<sampleMultivariateRandomNumber name=\"s\"'
    cells:
        ref: "#3914, #3074, #3011"
        reason: "no diagnostic, NaN for each category, and no resample action"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numDraws=\"11\""'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "numDraws=\"11\""'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): no error at "numDraws=\"11\""'
            - 'after step 2 (reload): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
```

```yaml case
name: a numDraws from an input that describes no population is an info, not an error, and samples nothing, through a reload too
doenetML: |
    <mathInput name="n" prefill="4"/>
    <p><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="5 3 2" numDraws="$n"/></p>
    <p>|$s.means[1]|$s.variances[2]|</p>
expect: { shows: "[4] «a», «b», «c» |2|0.56|" }
steps:
    - do: typeMath
      name: n
      value: "11"
      expect:
          shows: "[11] ＿, ＿, ＿ |＿|＿|"
          diagnostics:
              - level: info
                marks: <sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="5 3 2" numDraws="$n"/>
    - do: reload
      expect:
          shows: "[11] ＿, ＿, ＿ |＿|＿|"
          diagnostics:
              - level: info
                marks: <sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="5 3 2" numDraws="$n"/>
expectedFailures:
    js:
        ref: "#3074"
        reason: "NaN for each category and moment"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (reload): shows"
    cells:
        ref: "#3011"
        reason: "a sampler's parameter that reads an input is refused as an error at load"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-choice-not-constant at "<sampleMultivariateRandomNumber name=\"s\"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<sampleMultivariateRandomNumber name=\"s\"'
            - 'after step 1 (typeMath): unexpected error cells-choice-not-constant at "<sampleMultivariateRandomNumber name=\"s\"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): no info at "<sampleMultivariateRandomNumber name=\"s\"'
            - 'after step 2 (reload): unexpected error cells-choice-not-constant at "<sampleMultivariateRandomNumber name=\"s\"'
```

### sampleMultivariateRandomNumber.no-categories: without `numInCategories`, there is nothing to sample, with a warning

**Statement.** `numInCategories` is a list, empty when it isn't written, and its length decides how
many numbers there are. Without it there are no categories, so the sampler makes no numbers and
shows nothing: `$s.numItems` and `$s.numCategories` are 0, and `$s.means` and `$s.variances` are
empty lists. Since the DoenetML leaves the population out, this is a warning at the tag
(DIAGNOSTICS-2.1), whether or not `numDraws` is written; with no `numDraws` either, that is also
`sampleMultivariateRandomNumber.unusable-parameters`' error at the tag, so the tag has both.

```yaml case
name: no categories make no numbers and empty moments, with a warning
doenetML: |
    <p>a<sampleMultivariateRandomNumber name="s" type="hypergeometric" numDraws="0"/>b</p>
    <p>|$s.numItems|$s.numCategories|$s.means|$s.variances|</p>
expect:
    shows: "a b |0|0|||"
    diagnostics:
        - level: warning
          marks: <sampleMultivariateRandomNumber name="s" type="hypergeometric" numDraws="0"/>
          code: doenet-w0135
expectedFailures:
    cells:
        ref: "#3913"
        reason: "$s.means of no categories stops the core"
        fails:
            - "does not load: RuntimeError: unreachable: The cells core stopped"
```

```yaml case
name: no categories and no numDraws make no numbers either, with a warning, and the missing numDraws is an error
doenetML: <p>a<sampleMultivariateRandomNumber name="s" type="hypergeometric"/>b</p><p>|$s.numItems|</p>
expect:
    shows: "a ⟦⟧ b |0|"
    diagnostics:
        - level: warning
          marks: <sampleMultivariateRandomNumber name="s" type="hypergeometric"/>
          code: doenet-w0135
        - level: error
          marks: <sampleMultivariateRandomNumber name="s" type="hypergeometric"/>
expectedFailures:
    js:
        ref: "#3938"
        reason: "no error for the missing numDraws"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sampleMultivariateRandomNumber name=\"s\"'
    cells:
        ref: "#3914"
        reason: "no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<sampleMultivariateRandomNumber name=\"s\"'
            - 'after the load: no error at "<sampleMultivariateRandomNumber name=\"s\"'
```

## Drawing again

### sampleMultivariateRandomNumber.resample: `resample` draws again from the same population

**Statement.** Its `resample` action, which a `<callAction actionName="resample">` runs
(ACTIONS-1.5), draws again from the same parameters: new numbers, each in its category's range and
together adding up to `numDraws`, which, from a small population, may happen to be the same as
before. A reload brings back
the numbers last drawn (CHOICES-1.1, SAVING-2.1). Its moments don't change.

```yaml case
name: a resample draws in range again, and a reload keeps what it drew
doenetML: |
    <p><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="40 30 30" numDraws="30"/></p>
    <boolean>$s.numItems = 3 and $s[1] >= 0 and $s[1] <= 30 and $s[2] >= 0 and $s[2] <= 30 and $s[3] >= 0 and $s[3] <= 30 and $s[1] + $s[2] + $s[3] = 30</boolean>
    <p name="m">$s.means[1] $s.means[2] $s.means[3]</p>
    <callAction name="again" target="$s" actionName="resample"><label>Resample</label></callAction>
expect: { shows: "«a» true 12 9 9 Resample" }
steps:
    - do: click
      name: again
      expect: { shows: "«b» true 12 9 9 Resample" }
    - do: reload
      expect: { shows: "«b» true 12 9 9 Resample" }
expectedFailures:
    cells:
        ref: "#3011"
        reason: "no resample action: the button does nothing, with a warning"
        fails:
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - 'after step 2 (reload): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
```

```yaml case
name: a resample draws other numbers (a population of a million, so a repeat by chance is negligible)
doenetML: |
    <p name="p"><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="400000 300000 300000" numDraws="300000"/></p>
    <p name="ok"><boolean>$s.numItems = 3 and $s[1] >= 0 and $s[2] >= 0 and $s[3] >= 0 and $s[1] + $s[2] + $s[3] = 300000</boolean></p>
    <callAction name="again" target="$s" actionName="resample"><label>Resample</label></callAction>
expect:
    showsOf:
        - { name: p, shows: "«a»" }
        - { name: ok, shows: "true" }
steps:
    - do: click
      name: again
      expect:
          showsOf:
              - { name: p, shows: "«≠a»" }
              - { name: ok, shows: "true" }
expectedFailures:
    cells:
        ref: "#3011"
        reason: "no resample action: the button does nothing, with a warning"
        fails:
            - "after step 1 (click): p shows"
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
```

## Variants

### sampleMultivariateRandomNumber.variant-determines-seed: with `variantDeterminesSeed`, the variant decides the draws

**Statement.** With `variantDeterminesSeed`, its draws come from the document's variant: loaded
again in the same variant, with nothing saved, it draws the same numbers, as a selection does
(CHOICES-1.6); loaded in another variant, it draws that variant's numbers. Without it, two fresh
loads in the same variant draw differently (CHOICES-1.1).

```yaml case
name: the same variant draws the same with variantDeterminesSeed
doenetML: <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="40 30 30" numDraws="30" variantDeterminesSeed/></p>
variants: [1, 2, 3]
expect: { shows: "«a»" }
steps:
    - do: load
      expect: { shows: "«a»" }
    - do: reload
      expect: { shows: "«a»" }
```

```yaml case
name: with variantDeterminesSeed, samplers draw the same in the same variant and others in another (five samplers compared together, so a repeat by chance is negligible)
doenetML: |
    <p name="p"><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="40 30 30" numDraws="30" variantDeterminesSeed/> <sampleMultivariateRandomNumber type="hypergeometric" numInCategories="40 30 30" numDraws="30" variantDeterminesSeed/> <sampleMultivariateRandomNumber type="hypergeometric" numInCategories="40 30 30" numDraws="30" variantDeterminesSeed/> <sampleMultivariateRandomNumber type="hypergeometric" numInCategories="40 30 30" numDraws="30" variantDeterminesSeed/> <sampleMultivariateRandomNumber type="hypergeometric" numInCategories="40 30 30" numDraws="30" variantDeterminesSeed/></p>
expect:
    showsOf:
        - { name: p, shows: "«a»" }
steps:
    - do: load
      expect:
          showsOf:
              - { name: p, shows: "«a»" }
    - do: load
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "«≠a»" }
```
