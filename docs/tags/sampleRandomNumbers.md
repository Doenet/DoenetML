# `<sampleRandomNumbers>`

What a `<sampleRandomNumbers>` does: it draws `numSamples` numbers from the distribution its
`type` names (`uniform`, `gaussian`, `logNormal`, `normalMixture`, `discreteUniform`,
`hypergeometric`, `binomial` or `poisson`), each type reading its own parameters; it reports the
`mean`, `variance` and `standardDeviation` of that distribution; and parameters that describe no
distribution, or that would take too long to draw from, are reported to the author. A
`<selectRandomNumbers>` takes the same `type` and parameters, with `numToSelect` for
`numSamples`, and draws from the same distributions, so a statement about a distribution holds for
both; what is its own is stated under `<selectRandomNumbers>` below. This is a tag spec
([README](README.md)): each statement has an id from what it says, `sampleRandomNumbers.uniform`,
and under it the cases that check it, run on the JavaScript core and the cells core.

What a sampler shares with other tags is stated by the principles, and checked there; a statement
here names the principle:

- a sampler is not a selection (CHOICES-1.1): it draws again when what it reads changes, or when
  it is resampled, so its parameters may read what a reader changes; with `variantDeterminesSeed`
  it draws from the variant, and without it two fresh loads in the same variant, with no saved
  state, draw differently; either way, once its state is saved, a reload restores every draw;
- a `<selectRandomNumbers>` is a selection: its parameters may not read what a reader changes
  (CHOICES-2.1), and one that can't be made is an error at load (CHOICES-2.5);
- a parameter written for another `type` does nothing, with a warning saying which type reads it
  (DIAGNOSTICS-2.8);
- parameters it can't draw from are an error at load where the DoenetML writes them, since the
  draw can't be honored as written (DIAGNOSTICS-1.1, DIAGNOSTICS-2.1), and an info where they read
  a value that can change (DIAGNOSTICS-2.2); the diagnostics are the same after a reload
  (DIAGNOSTICS-2.6);
- a `<callAction>` naming an action its target's tag doesn't have, as `resample` on a
  `<selectRandomNumbers>`, is an error at its `actionName`, with an error box in its place (ACTIONS-1.5).

A draw is left to chance, so a case writes it `«a»` (the principles' README, "`shows`"): a case
never says which number is drawn. It says that draws changed, after a resample or in another
variant, with `«≠a»`, only where a repeat by chance is negligible: several draws compared
together, and the case's name says so. It checks each draw's range with a
`<boolean>` written in the document, in several variants, and the moments the sampler reports
exactly, with a reference check. Whether the draws follow the distribution, their frequencies or
the moments of many draws, is not checked: the case format has no check of the statistics of
draws.

## Distributions

### sampleRandomNumbers.uniform: a uniform draw lies between `from` and `to`

**Statement.** With no `type`, or `type="uniform"`, each value is drawn uniformly between `from`
and `to`. `from` is 0 when it isn't written, and `to` is 1, or `from` plus 1 when only `from` is
written: `<sampleRandomNumbers/>` draws one number between 0 and 1, `to="8"` draws between 0 and
8, and `from="-5"` between −5 and −4. A `from` above `to` is the same range: `from="-2" to="-4"`
draws between −4 and −2.

```yaml case
name: a uniform draw lies between from and to, with their defaults
doenetML: |
    <p><sampleRandomNumbers name="a"/> <sampleRandomNumbers name="b" numSamples="2" to="8"/> <sampleRandomNumbers name="c" numSamples="2" from="-5"/></p>
    <p><boolean>$a >= 0 and $a <= 1</boolean> <boolean>$b[1] >= 0 and $b[1] <= 8 and $b[2] >= 0 and $b[2] <= 8</boolean> <boolean>$c[1] >= -5 and $c[1] <= -4 and $c[2] >= -5 and $c[2] <= -4</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "«a» «b» «c» true true true"
    references:
        - { ref: $a.mean, value: 0.5 }
        - { ref: $b.mean, value: 4 }
        - { ref: $c.mean, value: -4.5 }
expectedFailures:
    cells:
        ref: "#3908"
        reason: "a reload in a variant other than 1 brings back variant 1's draw of a single sample"
        fails:
            - "after a save and reload (variant 2): <p>"
            - "after a save and reload (variant 3): <p>"
```

```yaml case
name: a from above to is the same range
doenetML: |
    <p><sampleRandomNumbers name="a" numSamples="3" from="-4" to="-2"/></p>
    <p><sampleRandomNumbers name="b" numSamples="3" from="-2" to="-4"/></p>
    <p><selectRandomNumbers name="c" numToSelect="3" from="-2" to="-4"/></p>
    <p><boolean>$a[1] >= -4 and $a[1] <= -2 and $a[2] >= -4 and $a[2] <= -2 and $a[3] >= -4 and $a[3] <= -2</boolean>
    <boolean>$b[1] >= -4 and $b[1] <= -2 and $b[2] >= -4 and $b[2] <= -2 and $b[3] >= -4 and $b[3] <= -2</boolean>
    <boolean>$c[1] >= -4 and $c[1] <= -2 and $c[2] >= -4 and $c[2] <= -2 and $c[3] >= -4 and $c[3] <= -2</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "«a» «b» «c» true true true"
    references:
        - { ref: $a.mean, value: -3 }
        - { ref: $b.mean, value: -3 }
        - { ref: $b.variance, value: 0.3333333333333333 }
        - { ref: $c.mean, value: -3 }
```

### sampleRandomNumbers.gaussian: a gaussian is normal, with `mean` and `standardDeviation` or `variance`

**Statement.** `type="gaussian"` draws from the normal distribution of `mean` (0 when not
written) and `standardDeviation` (1 when not written), or of `variance` in place of the
standard deviation: `variance="0.01"` is `standardDeviation="0.1"`.

```yaml case
name: a gaussian's mean and spread, with their defaults
doenetML: |
    <p><sampleRandomNumbers name="a" type="gaussian" numSamples="3"/></p>
    <p><sampleRandomNumbers name="b" type="gaussian" numSamples="2" standardDeviation="10"/></p>
    <p><sampleRandomNumbers name="c" type="gaussian" mean="-50"/></p>
    <p><selectRandomNumbers name="d" type="gaussian" numToSelect="2" mean="-3" variance="0.01"/></p>
expect:
    shows: "«a» «b» «c» «d»"
    references:
        - { ref: $a.mean, value: 0 }
        - { ref: $a.variance, value: 1 }
        - { ref: $b.mean, value: 0 }
        - { ref: $b.variance, value: 100 }
        - { ref: $b.standardDeviation, value: 10 }
        - { ref: $c.mean, value: -50 }
        - { ref: $c.standardDeviation, value: 1 }
        - { ref: $d.mean, value: -3 }
        - { ref: $d.variance, value: 0.01 }
        - { ref: $d.standardDeviation, value: 0.1 }
```

### sampleRandomNumbers.log-normal: a log-normal draw is `e` to a normal draw, so it is positive

**Statement.** `type="logNormal"` draws `e` raised to a normal draw of mean `logMean` (0 when not
written) and standard deviation `logStandardDeviation` (1 when not written), or of variance
`logVariance` in its place. So every value is above 0, unless it is too small for a number to
hold, when it is 0. `logMean`, `logStandardDeviation` and `logVariance` are reported as their
values; `mean`, `variance` and `standardDeviation` are the log-normal's own
(`sampleRandomNumbers.moments`). A spread of 0 draws `e` to the `logMean` every time.

```yaml case
name: a log-normal draw is positive, and its parameters are of the normal behind it
doenetML: |
    <p><sampleRandomNumbers name="a" type="logNormal" numSamples="3"/></p>
    <p><selectRandomNumbers name="b" type="logNormal" numToSelect="3" logMean="1" logVariance="0.0625"/></p>
    <p><boolean>$a[1] > 0 and $a[2] > 0 and $a[3] > 0</boolean> <boolean>$b[1] > 0 and $b[2] > 0 and $b[3] > 0</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "«a» «b» true true"
    references:
        - { ref: $a.logMean, value: 0 }
        - { ref: $a.logStandardDeviation, value: 1 }
        - { ref: $b.logMean, value: 1 }
        - { ref: $b.logStandardDeviation, value: 0.25 }
        - { ref: $b.logVariance, value: 0.0625 }
```

```yaml case
name: a log-normal with no spread draws e to the logMean every time
doenetML: |
    <p><sampleRandomNumbers name="a" type="logNormal" logMean="2" logStandardDeviation="0" numSamples="3"/></p>
    <p><sampleRandomNumbers name="b" type="logNormal" logMean="0" logStandardDeviation="0" numSamples="3"/></p>
    <p><sampleRandomNumbers name="c" type="logNormal" logMean="-800" logStandardDeviation="0" numSamples="3"/></p>
    <p><sampleRandomNumbers name="d" type="logNormal" logMean="1000" logStandardDeviation="0" numSamples="3"/></p>
expect:
    shows: "7.39, 7.39, 7.39 1, 1, 1 0, 0, 0 ∞, ∞, ∞"
    references:
        - { ref: "$a[1]", value: 7.38905609893065 }
        - { ref: $a.mean, value: 7.38905609893065 }
        - { ref: $a.variance, value: 0 }
        - { ref: $a.standardDeviation, value: 0 }
        - { ref: $b.mean, value: 1 }
        - { ref: $b.variance, value: 0 }
        - { ref: $b.standardDeviation, value: 0 }
        - { ref: "$c[1]", value: 0 }
        - { ref: $c.mean, value: 0 }
        - { ref: $c.variance, value: 0 }
        - { ref: $c.standardDeviation, value: 0 }
        - { ref: $d.mean, value: .inf }
        - { ref: $d.variance, value: 0 }
        - { ref: $d.standardDeviation, value: 0 }
```

### sampleRandomNumbers.normal-mixture: a normal mixture draws each value from one of its components

**Statement.** `type="normalMixture"` draws each value from one of several normal distributions,
its components: `means` lists each component's center, and how many it lists is how many
components there are; `standardDeviations`, or `variances` in their place, gives each component's
spread (1 when not written), and `weights` each component's share of the draws (equal when not
written), relative, so `weights="1 3"` is a quarter and three quarters. A list of one value stands
for every component. A component of weight 0 is never drawn from, and a component with no spread
always gives its center. A mixture of one component is the gaussian of that mean and spread.

```yaml case
name: with no spread, each draw is the center of a component that carries weight
doenetML: |
    <p><sampleRandomNumbers name="a" type="normalMixture" means="0 2" standardDeviations="0" numSamples="3"/></p>
    <p><sampleRandomNumbers name="b" type="normalMixture" means="-50 0 50" standardDeviations="0" weights="0 1 0" numSamples="3"/></p>
    <p><selectRandomNumbers name="c" type="normalMixture" means="-1 1" variances="0 0" weights="1 3" numToSelect="3"/></p>
    <p><boolean>($a[1] = 0 or $a[1] = 2) and ($a[2] = 0 or $a[2] = 2) and ($a[3] = 0 or $a[3] = 2)</boolean>
    <boolean>($c[1] = -1 or $c[1] = 1) and ($c[2] = -1 or $c[2] = 1) and ($c[3] = -1 or $c[3] = 1)</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "«a» 0, 0, 0 «c» true true"
```

```yaml case
name: one value stands for every component, and the defaults are such lists
doenetML: |
    <sampleRandomNumbers name="a" type="normalMixture" means="0 4 8" numSamples="3"/>
    <sampleRandomNumbers name="b" type="normalMixture" means="0 4 8" standardDeviations="2" numSamples="3"/>
    <sampleRandomNumbers name="c" type="normalMixture" means="0 4 8" weights="2" numSamples="3"/>
    <sampleRandomNumbers name="d" type="normalMixture" means="0 4 8" standardDeviations="1 1 1" weights="5 5 5" numSamples="3"/>
expect:
    shows: "«a» «b» «c» «d»"
    references:
        - { ref: $a.mean, value: 4 }
        - { ref: $a.variance, value: 11.666666666666666 }
        - { ref: $b.mean, value: 4 }
        - { ref: $b.variance, value: 14.666666666666664 }
        - { ref: $c.mean, value: 4 }
        - { ref: $c.variance, value: 11.666666666666666 }
        - { ref: $d.mean, value: 4 }
        - { ref: $d.variance, value: 11.666666666666666 }
```

```yaml case
name: a mixture of one component is a gaussian
doenetML: <sampleRandomNumbers name="s" type="normalMixture" means="7" standardDeviations="3" numSamples="3"/>
expect:
    shows: "«a»"
    references:
        - { ref: $s.mean, value: 7 }
        - { ref: $s.variance, value: 9 }
        - { ref: $s.standardDeviation, value: 3 }
```

### sampleRandomNumbers.mixture-parameters: a mixture's `means`, `standardDeviations`, `variances` and `weights` are reported as written

**Statement.** `$s.means`, `$s.standardDeviations`, `$s.variances` and `$s.weights` are the lists
as the author wrote them, not one entry per component nor scaled to add up to 1, with the
spreads given one way reported the other way too: `variances="1 4"` reports `standardDeviations`
1, 2. One left out is its default list, `1`.

```yaml case
name: a mixture's lists as written, the spreads both ways
doenetML: |
    <sampleRandomNumbers name="s" type="normalMixture" means="-4 6" variances="1 4" weights="1 3" numSamples="3"/>
    <sampleRandomNumbers name="t" type="normalMixture" means="-4 6" standardDeviations="1 2" numSamples="3"/>
    <p>$s.means | $s.variances | $s.standardDeviations | $s.weights</p>
    <p>$t.standardDeviations | $t.variances | $t.weights</p>
expect:
    shows: "«a» «b» -4, 6 | 1, 4 | 1, 2 | 1, 3 1, 2 | 1, 4 | 1"
expectedFailures:
    cells:
        ref: "#3915"
        reason: "a sampler has no means, standardDeviations, variances or weights property: an error at each reference"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$s.means"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.variances"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.standardDeviations"'
            - 'after the load: unexpected error cells-unknown-prop at "$s.weights"'
            - 'after the load: unexpected error cells-unknown-prop at "$t.standardDeviations"'
            - 'after the load: unexpected error cells-unknown-prop at "$t.variances"'
            - 'after the load: unexpected error cells-unknown-prop at "$t.weights"'
```

### sampleRandomNumbers.discrete-uniform: a discrete uniform draw is one of the values from `from` by `step` to `to`, but those excluded

**Statement.** `type="discreteUniform"` draws, each value equally likely, one of the values `from`,
`from` + `step`, `from` + 2 `step`, … that aren't past `to`, leaving out those `exclude` lists.
`step` is 1 when not written. With neither `from` nor `to`, the values are the first two from 0 not
excluded; with only `from`, the first two from `from` not excluded (`from="8.5"`: 8.5 and 9.5);
with only `to`, they count down from `to` by `step` and stop before going below 0 (`to="5.5"`: 0.5,
1.5, …, 5.5). A `step` of 0 with only `from` gives `from` twice, so `from="3" step="0"` draws 3
every time. Where there are no values (a `from` above `to`, as `from="5" to="-3"`) or they would be
counted without end (a `step` of 0 with a `to` or past an excluded value, or a `from` or `step`
that isn't a finite number past an excluded one), there is nothing to draw from
(`sampleRandomNumbers.unusable-parameters`).

```yaml case
name: a discrete uniform draw is one of its values, with the defaults
doenetML: |
    <p><sampleRandomNumbers name="a" type="discreteUniform" numSamples="3"/></p>
    <p><sampleRandomNumbers name="b" type="discreteUniform" numSamples="3" to="5.5"/></p>
    <p><selectRandomNumbers name="c" type="discreteUniform" numToSelect="3" from="8.5"/></p>
    <p><boolean>($a[1] = 0 or $a[1] = 1) and ($a[2] = 0 or $a[2] = 1) and ($a[3] = 0 or $a[3] = 1)</boolean>
    <boolean>round($b[1]+0.5) = $b[1]+0.5 and $b[1] >= 0.5 and $b[1] <= 5.5 and round($b[2]+0.5) = $b[2]+0.5 and $b[2] >= 0.5 and $b[2] <= 5.5 and round($b[3]+0.5) = $b[3]+0.5 and $b[3] >= 0.5 and $b[3] <= 5.5</boolean>
    <boolean>($c[1] = 8.5 or $c[1] = 9.5) and ($c[2] = 8.5 or $c[2] = 9.5) and ($c[3] = 8.5 or $c[3] = 9.5)</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "«a» «b» «c» true true true"
    references:
        - { ref: $a.mean, value: 0.5 }
        - { ref: $a.variance, value: 0.25 }
        - { ref: $b.mean, value: 3 }
        - { ref: $b.variance, value: 2.9166666666666665 }
        - { ref: $c.mean, value: 9 }
        - { ref: $c.variance, value: 0.25 }
```

```yaml case
name: a step and an exclusion leave out values
doenetML: |
    <p><sampleRandomNumbers name="a" type="discreteUniform" numSamples="3" from="-3" to="5" step="2"/></p>
    <p><sampleRandomNumbers name="b" type="discreteUniform" numSamples="3" from="-3" to="5" exclude="-2 0"/></p>
    <p><selectRandomNumbers name="c" type="discreteUniform" numToSelect="3" from="-3" to="5" step="2" exclude="3"/></p>
    <p><boolean>round(($a[1]+3)/2) = ($a[1]+3)/2 and $a[1] >= -3 and $a[1] <= 5 and round(($a[2]+3)/2) = ($a[2]+3)/2 and $a[2] >= -3 and $a[2] <= 5 and round(($a[3]+3)/2) = ($a[3]+3)/2 and $a[3] >= -3 and $a[3] <= 5</boolean>
    <boolean>round($b[1]) = $b[1] and $b[1] >= -3 and $b[1] <= 5 and $b[1] != -2 and $b[1] != 0 and round($b[2]) = $b[2] and $b[2] >= -3 and $b[2] <= 5 and $b[2] != -2 and $b[2] != 0 and round($b[3]) = $b[3] and $b[3] >= -3 and $b[3] <= 5 and $b[3] != -2 and $b[3] != 0</boolean>
    <boolean>($c[1] = -3 or $c[1] = -1 or $c[1] = 1 or $c[1] = 5) and ($c[2] = -3 or $c[2] = -1 or $c[2] = 1 or $c[2] = 5) and ($c[3] = -3 or $c[3] = -1 or $c[3] = 1 or $c[3] = 5)</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "«a» «b» «c» true true true"
    references:
        - { ref: $a.mean, value: 1 }
        - { ref: $a.variance, value: 8 }
        - { ref: $b.mean, value: 1.5714285714285714 }
        - { ref: $b.variance, value: 6.816326530612245 }
        - { ref: $c.mean, value: 0.5 }
        - { ref: $c.variance, value: 8.75 }
```

```yaml case
name: an exclusion with only one end, or none, moves past the excluded values
doenetML: |
    <p><sampleRandomNumbers name="a" type="discreteUniform" numSamples="3" exclude="0 2"/></p>
    <p><sampleRandomNumbers name="b" type="discreteUniform" numSamples="3" to="4.5" exclude="1.5 3.5"/></p>
    <p><selectRandomNumbers name="c" type="discreteUniform" numToSelect="3" from="6.5" exclude="6.5 8.5"/></p>
    <p><boolean>($a[1] = 1 or $a[1] = 3) and ($a[2] = 1 or $a[2] = 3) and ($a[3] = 1 or $a[3] = 3)</boolean>
    <boolean>($b[1] = 0.5 or $b[1] = 2.5 or $b[1] = 4.5) and ($b[2] = 0.5 or $b[2] = 2.5 or $b[2] = 4.5) and ($b[3] = 0.5 or $b[3] = 2.5 or $b[3] = 4.5)</boolean>
    <boolean>($c[1] = 7.5 or $c[1] = 9.5) and ($c[2] = 7.5 or $c[2] = 9.5) and ($c[3] = 7.5 or $c[3] = 9.5)</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "«a» «b» «c» true true true"
    references:
        - { ref: $a.mean, value: 2 }
        - { ref: $a.variance, value: 1 }
        - { ref: $b.mean, value: 2.5 }
        - { ref: $b.variance, value: 2.6666666666666665 }
        - { ref: $c.mean, value: 8.5 }
        - { ref: $c.variance, value: 1 }
```

```yaml case
name: a step of 0 with only a from draws that from every time
doenetML: <p><sampleRandomNumbers name="a" type="discreteUniform" from="3" step="0" numSamples="2"/> $a.mean $a.variance</p>
expect: { shows: "3, 3 3 0" }
expectedFailures:
    cells:
        ref: "#3935"
        reason: "an error at the tag: its step can be 0"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-choice-domain at "<sampleRandomNumbers name=\"a\"'
```

### sampleRandomNumbers.hypergeometric: a hypergeometric counts the successes among items drawn without replacement

**Statement.** `type="hypergeometric"` draws the number of successes among `numDraws` items drawn,
without replacement, from `numTotal` items of which `numSuccesses` are successes. Each value is a
whole number from the larger of 0 and `numDraws` − (`numTotal` − `numSuccesses`) to the smaller
of `numDraws` and `numSuccesses`, so where those are equal (the whole population drawn, nothing
drawn, a population of no successes or of all successes) every value is that number. It reports
`mean` `numDraws`·K/N and `variance` `numDraws`·(K/N)·((N−K)/N)·(N−`numDraws`)/(N−1), with N
`numTotal` and K `numSuccesses`, which is 0 for a population of one item, and `standardDeviation`
its square root. The three parameters have no default. One left out, or values that describe no
population (`numTotal` not a positive whole number, `numSuccesses` or `numDraws` not a whole
number from 0 to `numTotal`), describe no distribution, so nothing can be drawn
(`sampleRandomNumbers.unusable-parameters`).

```yaml case
name: a hypergeometric draw lies in its support, and its moments are reported
doenetML: |
    <p>|<sampleRandomNumbers name="s" type="hypergeometric" numTotal="20" numSuccesses="15" numDraws="16" numSamples="5"/>|</p>
    <p><boolean><min>$s</min> >= 11 and <max>$s</max> <= 15 and round($s[1]) = $s[1] and round($s[2]) = $s[2] and round($s[3]) = $s[3] and round($s[4]) = $s[4] and round($s[5]) = $s[5]</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "|«a»| true"
    references:
        - { ref: $s.mean, value: 12 }
        - { ref: $s.variance, value: 0.631578947368421 }
        - { ref: $s.standardDeviation, value: 0.7947194142390263 }
expectedFailures:
    cells:
        ref: "#3908"
        reason: "a reload restores variant 1's draws, not the variant's"
        fails:
            - "after a save and reload (variant 2): <p>"
            - "after a save and reload (variant 3): <p>"
```

```yaml case
name: a hypergeometric whose count is determined gives that count every time
doenetML: |
    <p><sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="10" numSamples="5"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="0" numSamples="5"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="0" numDraws="4" numSamples="5"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="10" numDraws="4" numSamples="5"/></p>
    <p><sampleRandomNumbers name="one" type="hypergeometric" numTotal="1" numSuccesses="1" numDraws="1" numSamples="3"/></p>
expect:
    shows: "4, 4, 4, 4, 4 0, 0, 0, 0, 0 0, 0, 0, 0, 0 4, 4, 4, 4, 4 1, 1, 1"
    references:
        - { ref: $one.mean, value: 1 }
        - { ref: $one.variance, value: 0 }
        - { ref: $one.standardDeviation, value: 0 }
```

```yaml case
name: hypergeometric parameters that describe no population sample nothing
doenetML: |
    <p><sampleRandomNumbers name="a" type="hypergeometric" numSamples="3"/></p>
    <p><sampleRandomNumbers name="b" type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4" numSamples="3"/></p>
    <p><sampleRandomNumbers name="c" type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="11" numSamples="3"/></p>
    <p><sampleRandomNumbers name="d" type="hypergeometric" numTotal="10" numSuccesses="-1" numDraws="4" numSamples="3"/></p>
    <p><sampleRandomNumbers name="e" type="hypergeometric" numTotal="10.5" numSuccesses="4" numDraws="4" numSamples="3"/></p>
    <p><sampleRandomNumbers name="f" type="hypergeometric" numTotal="0" numSuccesses="0" numDraws="0" numSamples="3"/></p>
    <p><sampleRandomNumbers name="g" type="hypergeometric" numTotal="10" numDraws="4" numSamples="3"/></p>
    <p><sampleRandomNumbers name="h" type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="2.5" numSamples="3"/></p>
    <p>|$a.mean|$a.variance|$a.standardDeviation|$b.mean|$b.variance|$b.standardDeviation|$c.mean|$c.variance|$c.standardDeviation|$d.mean|$d.variance|$d.standardDeviation|$e.mean|$e.variance|$e.standardDeviation|$f.mean|$f.variance|$f.standardDeviation|$g.mean|$g.variance|$g.standardDeviation|$h.mean|$h.variance|$h.standardDeviation|</p>
expect:
    shows: "＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ |＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|"
    diagnostics:
        - { level: error, marks: '<sampleRandomNumbers name="a" type="hypergeometric" numSamples="3"/>' }
        - { level: error, marks: numSuccesses="11" }
        - { level: error, marks: numDraws="11" }
        - { level: error, marks: numSuccesses="-1" }
        - { level: error, marks: numTotal="10.5" }
        - { level: error, marks: numTotal="0" }
        - { level: error, marks: '<sampleRandomNumbers name="g" type="hypergeometric" numTotal="10" numDraws="4" numSamples="3"/>' }
        - { level: error, marks: numDraws="2.5" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: no error at "numSuccesses=\"11\""'
            - 'after the load: no error at "numDraws=\"11\""'
            - 'after the load: no error at "numSuccesses=\"-1\""'
            - 'after the load: no error at "numTotal=\"10.5\""'
            - 'after the load: no error at "numTotal=\"0\""'
            - 'after the load: no error at "<sampleRandomNumbers name=\"g\"'
            - 'after the load: no error at "numDraws=\"2.5\""'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"d\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"f\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"g\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"h\"'
    cells:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: no error at "numSuccesses=\"11\""'
            - 'after the load: no error at "numDraws=\"11\""'
            - 'after the load: no error at "numSuccesses=\"-1\""'
            - 'after the load: no error at "numTotal=\"10.5\""'
            - 'after the load: no error at "numTotal=\"0\""'
            - 'after the load: no error at "<sampleRandomNumbers name=\"g\"'
            - 'after the load: no error at "numDraws=\"2.5\""'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"d\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"f\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"g\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"h\"'
```

### sampleRandomNumbers.binomial: a binomial counts the successes in `numTrials` trials, one fair trial by default

**Statement.** `type="binomial"` draws the number of successes in `numTrials` independent trials,
each a success with `probability`. Each value is a whole number from 0 to `numTrials`; a
`probability` of 0 gives 0 every time, one of 1 gives `numTrials` every time, and a `numTrials`
of 0 gives 0. It reports `mean` `numTrials`·p and `variance` `numTrials`·p·(1−p), with p the
`probability`, and `standardDeviation` its square root. `numTrials` is 1 and `probability` 0.5
when not written. A `numTrials` that isn't a whole number from 0, or a `probability` outside 0 to
1, describes no distribution, so nothing can be drawn (`sampleRandomNumbers.unusable-parameters`).

```yaml case
name: a binomial draw lies from 0 to numTrials, and its moments are reported
doenetML: |
    <p>|<sampleRandomNumbers name="s" type="binomial" numTrials="10" probability="0.3" numSamples="5"/>|</p>
    <p><boolean><min>$s</min> >= 0 and <max>$s</max> <= 10 and round($s[1]) = $s[1] and round($s[2]) = $s[2] and round($s[3]) = $s[3] and round($s[4]) = $s[4] and round($s[5]) = $s[5]</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "|«a»| true"
    references:
        - { ref: $s.mean, value: 3 }
        - { ref: $s.variance, value: 2.1 }
        - { ref: $s.standardDeviation, value: 1.449137674618944 }
expectedFailures:
    cells:
        ref: "#3908"
        reason: "a reload restores variant 1's draws, not the variant's"
        fails:
            - "after a save and reload (variant 2): <p>"
            - "after a save and reload (variant 3): <p>"
```

```yaml case
name: a binomial with no parameters is one fair trial
doenetML: |
    <p>|<sampleRandomNumbers name="s" type="binomial" numSamples="5"/>|</p>
    <p><boolean><min>$s</min> >= 0 and <max>$s</max> <= 1 and round($s[1]) = $s[1] and round($s[2]) = $s[2] and round($s[3]) = $s[3] and round($s[4]) = $s[4] and round($s[5]) = $s[5]</boolean></p>
variants: [1, 2]
expect:
    shows: "|«a»| true"
    references:
        - { ref: $s.mean, value: 0.5 }
        - { ref: $s.variance, value: 0.25 }
        - { ref: $s.numTrials, value: 1 }
        - { ref: $s.probability, value: 0.5 }
expectedFailures:
    cells:
        ref: "#3908"
        reason: "a reload restores variant 1's draws, not the variant's"
        fails:
            - "after a save and reload (variant 2): <p>"
```

```yaml case
name: a binomial whose outcome is certain gives it every time
doenetML: |
    <p><sampleRandomNumbers type="binomial" numTrials="6" probability="0" numSamples="4"/></p>
    <p><sampleRandomNumbers type="binomial" numTrials="6" probability="1" numSamples="4"/></p>
    <p><sampleRandomNumbers type="binomial" numTrials="0" probability="0.5" numSamples="4"/></p>
expect: { shows: "0, 0, 0, 0 6, 6, 6, 6 0, 0, 0, 0" }
```

```yaml case
name: binomial parameters out of range sample nothing
doenetML: |
    <p><sampleRandomNumbers name="a" type="binomial" numTrials="6" probability="1.5" numSamples="3"/></p>
    <p><sampleRandomNumbers name="b" type="binomial" numTrials="6" probability="-0.5" numSamples="3"/></p>
    <p><sampleRandomNumbers name="c" type="binomial" numTrials="6.5" probability="0.5" numSamples="3"/></p>
    <p><sampleRandomNumbers name="d" type="binomial" numTrials="-1" probability="0.5" numSamples="3"/></p>
    <p>|$a.mean|$a.variance|$a.standardDeviation|$b.mean|$b.variance|$b.standardDeviation|$c.mean|$c.variance|$c.standardDeviation|$d.mean|$d.variance|$d.standardDeviation|</p>
expect:
    shows: "＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ |＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|"
    diagnostics:
        - { level: error, marks: probability="1.5" }
        - { level: error, marks: probability="-0.5" }
        - { level: error, marks: numTrials="6.5" }
        - { level: error, marks: numTrials="-1" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "probability=\"1.5\""'
            - 'after the load: no error at "probability=\"-0.5\""'
            - 'after the load: no error at "numTrials=\"6.5\""'
            - 'after the load: no error at "numTrials=\"-1\""'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"d\"'
    cells:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "probability=\"1.5\""'
            - 'after the load: no error at "probability=\"-0.5\""'
            - 'after the load: no error at "numTrials=\"6.5\""'
            - 'after the load: no error at "numTrials=\"-1\""'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"d\"'
```

### sampleRandomNumbers.poisson: a poisson's values are whole numbers from 0, and its `mean` is 1 unless written

**Statement.** `type="poisson"` draws whole numbers from 0 with the Poisson distribution of its
`mean`, which is also its `variance`; `standardDeviation` is its square root. A `mean` not written
is 1 (a gaussian's is 0: each distribution has its own default), and a `mean` written as 0 is 0,
which gives 0 every time. A `mean` that is negative or not finite describes no distribution,
so nothing can be drawn (`sampleRandomNumbers.unusable-parameters`).

```yaml case
name: a poisson draw is a whole number from 0, and its mean is also its variance
doenetML: |
    <p>|<sampleRandomNumbers name="s" type="poisson" mean="4" numSamples="5"/>|</p>
    <p><boolean><min>$s</min> >= 0 and round($s[1]) = $s[1] and round($s[2]) = $s[2] and round($s[3]) = $s[3] and round($s[4]) = $s[4] and round($s[5]) = $s[5]</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "|«a»| true"
    references:
        - { ref: $s.mean, value: 4 }
        - { ref: $s.variance, value: 4 }
        - { ref: $s.standardDeviation, value: 2 }
expectedFailures:
    cells:
        ref: "#3908"
        reason: "a reload restores variant 1's draws, not the variant's"
        fails:
            - "after a save and reload (variant 2): <p>"
            - "after a save and reload (variant 3): <p>"
```

```yaml case
name: an unwritten mean is 1 for a poisson and 0 for a gaussian
doenetML: |
    <setup>
        <sampleRandomNumbers name="p" type="poisson" numSamples="3"/>
        <sampleRandomNumbers name="g" type="gaussian" numSamples="3"/>
        <sampleRandomNumbers name="p0" type="poisson" mean="0" numSamples="3"/>
        <sampleRandomNumbers name="g0" type="gaussian" mean="0" numSamples="3"/>
    </setup>
expect:
    references:
        - { ref: $p.mean, value: 1 }
        - { ref: $p.variance, value: 1 }
        - { ref: $p.standardDeviation, value: 1 }
        - { ref: $g.mean, value: 0 }
        - { ref: $p0.mean, value: 0 }
        - { ref: $g0.mean, value: 0 }
```

```yaml case
name: a poisson of mean 0 is always 0, and a negative mean describes no distribution
doenetML: |
    <p><sampleRandomNumbers type="poisson" mean="0" numSamples="4"/></p>
    <p><sampleRandomNumbers name="n" type="poisson" mean="-1" numSamples="3"/></p>
    <p>|$n.mean|$n.variance|$n.standardDeviation|</p>
expect:
    shows: "0, 0, 0, 0 ＿, ＿, ＿ ⟦⟧ |＿|＿|＿|"
    diagnostics:
        - { level: error, marks: mean="-1" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "mean=\"-1\""'
            - 'after the load: unexpected warning doenet-w0131 at "<sampleRandomNumbers name=\"n\"'
    cells:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "mean=\"-1\""'
            - 'after the load: unexpected warning doenet-w0131 at "<sampleRandomNumbers name=\"n\"'
```

## How many values

### sampleRandomNumbers.num-samples: a `numSamples` that isn't whole is rounded to the nearest whole number

**Statement.** A `<sampleRandomNumbers>` draws `numSamples` values, one when it isn't written. A
`numSamples` that isn't a whole number is rounded to the nearest one, a half up, as a sequence's
`length` is: `numSamples="1.4"` draws one value, `numSamples="2.5"` three, and `numSamples="0.4"`
none. Parameters that can't be drawn from give as many blanks.

```yaml case
name: a numSamples that isn't whole is rounded to the nearest whole number
doenetML: |
    <p><sampleRandomNumbers name="a" type="binomial" numTrials="4" numSamples="1.4"/></p>
    <p><sampleRandomNumbers name="b" type="binomial" numTrials="4" numSamples="2.5"/></p>
    <p>a<sampleRandomNumbers name="c" type="binomial" numTrials="4" numSamples="0.4"/>b</p>
    <p><sampleRandomNumbers name="d" type="gaussian" variance="-1" numSamples="1.5"/></p>
    <p><sampleRandomNumbers name="e" type="binomial" numTrials="-1" numSamples="1.5"/></p>
    <p><sampleRandomNumbers name="f" type="logNormal" logVariance="-1" numSamples="1.5"/></p>
    <p>$a.numItems $b.numItems $c.numItems</p>
    <callAction name="again" target="$c" actionName="resample"/>
expect:
    shows: "«a» «b1», «b2», «b3» ab ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ 1 3 0"
    diagnostics:
        - { level: error, marks: variance="-1" }
        - { level: error, marks: numTrials="-1" }
        - { level: error, marks: logVariance="-1" }
steps:
    - do: click
      name: again
      expect:
          shows: "«a» «b1», «b2», «b3» ab ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ 1 3 0"
          diagnostics:
              - { level: error, marks: variance="-1" }
              - { level: error, marks: numTrials="-1" }
              - { level: error, marks: logVariance="-1" }
expectedFailures:
    js:
        ref: "#3937, #3938"
        reason: "a numSamples above 1 that isn't whole is rounded up (1.4 draws two); the unusable samplers are a warning at the tag, with NaN"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "variance=\"-1\""'
            - 'after the load: no error at "numTrials=\"-1\""'
            - 'after the load: no error at "logVariance=\"-1\""'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"d\"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"f\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "variance=\"-1\""'
            - 'after step 1 (click): no error at "numTrials=\"-1\""'
            - 'after step 1 (click): no error at "logVariance=\"-1\""'
            - 'after step 1 (click): unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"d\"'
            - 'after step 1 (click): unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"e\"'
            - 'after step 1 (click): unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"f\"'
    cells:
        ref: "#3937"
        reason: "a numSamples that isn't whole is an error, and the sampler an error box, so the callAction naming it is an error too"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "variance=\"-1\""'
            - 'after the load: no error at "numTrials=\"-1\""'
            - 'after the load: no error at "logVariance=\"-1\""'
            - 'after the load: unexpected error cells-bad-attribute-value at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<sampleRandomNumbers name=\"d\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<sampleRandomNumbers name=\"f\"'
            - 'after the load: unexpected error cells-boxed-referent at "<callAction name=\"again\"'
            - "after step 1 (click): Error: no click for a <_error>"
```

## Reported moments

### sampleRandomNumbers.moments: `mean`, `variance` and `standardDeviation` are the distribution's, not the draws'

**Statement.** `$s.mean`, `$s.variance` and `$s.standardDeviation` are the moments of the
distribution the parameters describe, whatever was drawn: for a uniform, (`from` + `to`)/2 and
(`to` − `from`)²/12; for a discrete uniform, those of its values, each counted once; for a gaussian,
`mean` and the square of its spread; for a log-normal of `logMean` μ and `logStandardDeviation` σ,
e^(μ + σ²/2) and (e^(σ²) − 1) e^(2μ + σ²); for a normal mixture, the weighted average of the
component means, and the weighted average of the component variances plus the weighted spread of
the component means about the mixture's (a component of weight 0 counts in neither). The standard
deviation is the square root of the variance. Each is the number a double holds nearest the
moment: one a number can hold is reported as that number however large or small the parameters
that give it, a moment too large to hold is `∞`, and one too small is 0.

```yaml case
name: the moments of each distribution
doenetML: |
    <sampleRandomNumbers name="u" from="-4" to="-2" numSamples="2"/>
    <sampleRandomNumbers name="ln" type="logNormal" logMean="1" logStandardDeviation="0.25" numSamples="2"/>
    <sampleRandomNumbers name="ln2" type="logNormal" logMean="2" logVariance="4" numSamples="2"/>
    <sampleRandomNumbers name="nm" type="normalMixture" means="-4 6" standardDeviations="1 2" weights="1 3" numSamples="2"/>
    <sampleRandomNumbers name="nm2" type="normalMixture" means="0 10" numSamples="2"/>
    <sampleRandomNumbers name="du" type="discreteUniform" from="-3" to="5" numSamples="2"/>
expect:
    shows: "«a» «b» «c» «d» «e» «f»"
    references:
        - { ref: $u.mean, value: -3 }
        - { ref: $u.variance, value: 0.3333333333333333 }
        - { ref: $u.standardDeviation, value: 0.5773502691896257 }
        - { ref: $ln.mean, value: 2.8045693562372267 }
        - { ref: $ln.variance, value: 0.507288214182373 }
        - { ref: $ln.standardDeviation, value: 0.7122416824241424 }
        - { ref: $ln2.logMean, value: 2 }
        - { ref: $ln2.logStandardDeviation, value: 2 }
        - { ref: $ln2.logVariance, value: 4 }
        - { ref: $ln2.mean, value: 54.598150033144236 }
        - { ref: $ln2.variance, value: 159773.83343196218 }
        - { ref: $nm.mean, value: 3.5 }
        - { ref: $nm.variance, value: 22 }
        - { ref: $nm.standardDeviation, value: 4.69041575982343 }
        - { ref: $nm2.mean, value: 5 }
        - { ref: $nm2.variance, value: 26 }
        - { ref: $du.mean, value: 1 }
        - { ref: $du.variance, value: 6.666666666666667 }
```

```yaml case
name: a mixture's variance is the spread within its components and between their centers
doenetML: |
    <sampleRandomNumbers name="a" type="normalMixture" means="0 2" standardDeviations="0" numSamples="2"/>
    <sampleRandomNumbers name="b" type="normalMixture" means="0 0" standardDeviations="1 3" numSamples="2"/>
    <sampleRandomNumbers name="c" type="normalMixture" means="-50 0 50" standardDeviations="0" weights="0 1 0" numSamples="2"/>
    <sampleRandomNumbers name="d" type="normalMixture" means="100000000 100000001" standardDeviations="0" numSamples="2"/>
    <sampleRandomNumbers name="e" type="normalMixture" means="0 0" standardDeviations="1 1e200" weights="1 1e-300" numSamples="2"/>
expect:
    shows: "«a» «b» 0, 0 «d» «e»"
    references:
        - { ref: $a.mean, value: 1 }
        - { ref: $a.variance, value: 1 }
        - { ref: $a.standardDeviation, value: 1 }
        - { ref: $b.mean, value: 0 }
        - { ref: $b.variance, value: 5 }
        - { ref: $c.mean, value: 0 }
        - { ref: $c.variance, value: 0 }
        - { ref: $d.mean, value: 100000000.5 }
        - { ref: $d.variance, value: 0.25 }
        - { ref: $d.standardDeviation, value: 0.5 }
        - { ref: $e.mean, value: 0 }
        - { ref: $e.variance, value: 1e100 }
```

```yaml case
name: a log-normal's moments are what a number holds, however large or small its parameters
doenetML: |
    <sampleRandomNumbers name="a" type="logNormal" logMean="-1000" logVariance="900" numSamples="2"/>
    <sampleRandomNumbers name="b" type="logNormal" logMean="356" logStandardDeviation="0.1" numSamples="2"/>
    <sampleRandomNumbers name="c" type="logNormal" logMean="500" logStandardDeviation="1e-200" numSamples="2"/>
    <sampleRandomNumbers name="d" type="logNormal" logMean="-1e308" logStandardDeviation="1.4e154" numSamples="2"/>
    <sampleRandomNumbers name="e" type="logNormal" logMean="1e308" logStandardDeviation="0" numSamples="2"/>
    <sampleRandomNumbers name="f" type="logNormal" logMean="-730" logVariance="713" numSamples="2"/>
    <sampleRandomNumbers name="g" type="logNormal" logMean="354" logStandardDeviation="1" numSamples="2"/>
    <sampleRandomNumbers name="h" type="logNormal" logMean="-9e307" logStandardDeviation="9.49e153" numSamples="2"/>
    <sampleRandomNumbers name="i" type="logNormal" logMean="-1.7976931348623157e308" logStandardDeviation="9.49e153" numSamples="2"/>
    <sampleRandomNumbers name="j" type="logNormal" logMean="709" logStandardDeviation="1e-200" numSamples="2"/>
    <sampleRandomNumbers name="k" type="logNormal" logMean="356" logStandardDeviation="1e-170" numSamples="2"/>
    <sampleRandomNumbers name="l" type="logNormal" logMean="0" logStandardDeviation="1e-200" numSamples="2"/>
    <boolean>$b[1] < 10^200 and $b[2] < 10^200 and $g[1] < 10^200 and $g[2] < 10^200</boolean>
expect:
    shows: "0, 0 «b» 1.4035922178528373 * 10^217, 1.4035922178528373 * 10^217 0, 0 ∞, ∞ 0, 0 «g» 0, 0 0, 0 8.218407461554972 * 10^307, 8.218407461554972 * 10^307 4.062894614912666 * 10^154, 4.062894614912666 * 10^154 1, 1 true"
    references:
        - { ref: $a.mean, value: 1.374152566130957e-239 }
        - { ref: $a.variance, value: 1.3838965267367376e-87 }
        - { ref: $a.standardDeviation, value: 3.720075976020836e-44 }
        - { ref: $b.mean, value: 4.0832599589194456e+154 }
        - { ref: $b.variance, value: 1.6756655531207356e+307 }
        - { ref: $b.standardDeviation, value: 4.0934894077312154e+153 }
        - { ref: "$c[1]", value: 1.4035922178528373e+217 }
        - { ref: $c.mean, value: 1.4035922178528375e+217 }
        - { ref: $c.variance, value: 1.970071114017047e+34 }
        - { ref: $c.standardDeviation, value: 140359221785280640 }
        - { ref: $d.mean, value: 0 }
        - { ref: $d.variance, value: .inf }
        - { ref: $d.standardDeviation, value: .inf }
        - { ref: $e.mean, value: .inf }
        - { ref: $e.variance, value: 0 }
        - { ref: $e.standardDeviation, value: 0 }
        - { ref: $f.mean, value: 6.180320667259294e-163 }
        - { ref: $f.variance, value: 1.7139084315424027e-15 }
        - { ref: $f.standardDeviation, value: 4.1399377187856373e-8 }
        - { ref: $g.mean, value: 9.065543260916564e+153 }
        - { ref: $g.variance, value: 1.4121540200061417e+308 }
        - { ref: $g.standardDeviation, value: 1.1883408686088944e+154 }
        - { ref: $h.mean, value: 0 }
        - { ref: $h.variance, value: .inf }
        - { ref: $h.standardDeviation, value: .inf }
        - { ref: $i.mean, value: 0 }
        - { ref: $i.variance, value: 0 }
        - { ref: $i.standardDeviation, value: 0 }
        - { ref: "$j[1]", value: 8.218407461554972e+307 }
        - { ref: $j.mean, value: 8.218407461554972e+307 }
        - { ref: $j.variance, value: 6.754222120413946e+215 }
        - { ref: $j.standardDeviation, value: 8.21840746155479e+107 }
        - { ref: "$k[1]", value: 4.062894614912666e+154 }
        - { ref: $k.mean, value: 4.062894614912666e+154 }
        - { ref: $k.variance, value: 1.6507112651885534e-31 }
        - { ref: $k.standardDeviation, value: 4.062894614912567e-16 }
        - { ref: "$l[1]", value: 1 }
        - { ref: $l.mean, value: 1 }
        - { ref: $l.variance, value: 0 }
        - { ref: $l.standardDeviation, value: 0 }
expectedFailures:
    cells:
        ref: "#3916"
        reason: "a spread whose square underflows or overflows, or a center whose double overflows, gives NaN draws and moments"
        fails:
            - "after the load: shows"
            - "after the load: $c[1] is"
            - "after the load: $c.mean is"
            - "after the load: $c.variance is"
            - "after the load: $c.standardDeviation is"
            - "after the load: $d.mean is"
            - "after the load: $d.variance is"
            - "after the load: $d.standardDeviation is"
            - "after the load: $e.mean is"
            - "after the load: $e.variance is"
            - "after the load: $e.standardDeviation is"
            - "after the load: $h.mean is"
            - "after the load: $h.variance is"
            - "after the load: $h.standardDeviation is"
            - "after the load: $i.mean is"
            - "after the load: $i.variance is"
            - "after the load: $i.standardDeviation is"
            - "after the load: $j[1] is"
            - "after the load: $j.mean is"
            - "after the load: $j.variance is"
            - "after the load: $j.standardDeviation is"
            - "after the load: $k[1] is"
            - "after the load: $k.mean is"
            - "after the load: $k.variance is"
            - "after the load: $k.standardDeviation is"
            - "after the load: $l[1] is"
            - "after the load: $l.mean is"
            - "after the load: $l.variance is"
            - "after the load: $l.standardDeviation is"
```

## Display

### sampleRandomNumbers.display: the number display attributes apply to each value drawn

**Statement.** `displayDigits`, `displayDecimals`, `padZeros` and the other number display
attributes written on a `<sampleRandomNumbers>` or a `<selectRandomNumbers>` apply to each value
it draws, as they would to a `<number>` holding it; a reference to a value keeps them
(INHERITANCE-1.8).

```yaml case
name: display attributes apply to each value drawn
doenetML: |
    <p><selectRandomNumbers type="discreteUniform" from="12.34567891234" to="12.34567891234" displayDigits="10"/></p>
    <p><selectRandomNumbers type="discreteUniform" from="12.3456" to="12.3456" displayDigits="3"/></p>
    <p><selectRandomNumbers type="discreteUniform" from="12.3456" to="12.3456" displayDecimals="3"/></p>
    <p><selectRandomNumbers type="discreteUniform" from="12" to="12" displayDigits="3" padZeros/></p>
    <p><sampleRandomNumbers type="discreteUniform" from="12.3456" to="12.3456" displayDigits="10"/></p>
    <p><sampleRandomNumbers type="discreteUniform" from="12.3456" to="12.3456" displayDigits="3"/></p>
    <p><sampleRandomNumbers type="discreteUniform" from="12.3456" to="12.3456" displayDecimals="3"/></p>
    <p><sampleRandomNumbers type="discreteUniform" from="12" to="12" displayDigits="3" padZeros/></p>
    <p><selectRandomNumbers type="discreteUniform" from="1234.5678" to="1234.5678"/></p>
    <p><sampleRandomNumbers type="discreteUniform" from="5.4321" to="5.4321"/></p>
expect: { shows: "12.34567891 12.3 12.346 12.0 12.3456 12.3 12.346 12.0 1234.57 5.43" }
```

## Diagnostics

### sampleRandomNumbers.unusable-parameters: parameters that describe no distribution draw nothing: an error at the attribute the DoenetML writes, an info from a value that can change

**Statement.** Parameters that describe no distribution can't be drawn from: each of the sampler's
`numSamples` values is a blank, `＿`, and so are its `mean`, `variance` and `standardDeviation`.
Where the DoenetML writes them, the draw can't be honored as written, so it is an error at load
(DIAGNOSTICS-1.1, DIAGNOSTICS-2.1), at the attribute whose value can't be drawn from, with an error
box after the tag (DIAGNOSTICS-1.2); a parameter the distribution needs that isn't written is an
error at the tag. Where they come from a value that can change, it is an info, never an error
(DIAGNOSTICS-2.2). They are: for a gaussian, a `mean` that isn't a finite number, or a spread that
is negative or not finite (a negative `standardDeviation` is refused as written, not squared); for
a log-normal, the same of `logMean` and its spread; for a normal mixture, no `means`, a mean that
isn't finite, a list of spreads or of weights that is neither one value nor one per component, a
spread that is negative or not finite, or weights that are negative, not finite, all 0, or of a
total too large for a number; for a discrete uniform, values that are none or would be counted
without end (`sampleRandomNumbers.discrete-uniform`), marked at `to` for a `from` past it, and at
the `step` or `from` that is 0 or not finite; for a hypergeometric, any of `numTotal`,
`numSuccesses` and `numDraws` not written, or not a population, marked at the `numSuccesses` or
`numDraws` that is more than `numTotal`; for a binomial, a `numTrials` that isn't a whole number
from 0, or a `probability` outside 0 to 1; for a poisson, a `mean` that is negative or not finite.
A resample draws nothing again, and a reload restores the error (DIAGNOSTICS-2.6). For a
`<selectRandomNumbers>`, such parameters are CHOICES-2.5's error, at the attribute too.

```yaml case
name: a gaussian's or a log-normal's spread or center that describes no distribution
doenetML: |
    <p><sampleRandomNumbers name="a" type="gaussian" variance="-1" numSamples="2"/></p>
    <p><sampleRandomNumbers name="b" type="gaussian" standardDeviation="-2" numSamples="2"/></p>
    <p><sampleRandomNumbers name="c" type="gaussian" standardDeviation="Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers name="d" type="gaussian" mean="Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers name="e" type="logNormal" logVariance="-1" numSamples="2"/></p>
    <p><sampleRandomNumbers name="f" type="logNormal" logStandardDeviation="-2" numSamples="2"/></p>
    <p><sampleRandomNumbers name="g" type="logNormal" logVariance="Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers name="h" type="logNormal" logMean="Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers name="i" type="gaussian" variance="Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers name="j" type="logNormal" logStandardDeviation="Infinity" numSamples="2"/></p>
    <p>|$a.mean|$a.variance|$a.standardDeviation|$b.mean|$b.variance|$b.standardDeviation|$c.mean|$c.variance|$c.standardDeviation|$d.mean|$d.variance|$d.standardDeviation|$e.mean|$e.variance|$e.standardDeviation|$f.mean|$f.variance|$f.standardDeviation|$g.mean|$g.variance|$g.standardDeviation|$h.mean|$h.variance|$h.standardDeviation|$i.mean|$i.variance|$i.standardDeviation|$j.mean|$j.variance|$j.standardDeviation|</p>
expect:
    shows: "＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ |＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|"
    diagnostics:
        - { level: error, marks: variance="-1" }
        - { level: error, marks: standardDeviation="-2" }
        - { level: error, marks: standardDeviation="Infinity" }
        - { level: error, marks: mean="Infinity" }
        - { level: error, marks: logVariance="-1" }
        - { level: error, marks: logStandardDeviation="-2" }
        - { level: error, marks: logVariance="Infinity" }
        - { level: error, marks: logMean="Infinity" }
        - { level: error, marks: variance="Infinity" }
        - { level: error, marks: logStandardDeviation="Infinity" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "variance=\"-1\""'
            - 'after the load: no error at "standardDeviation=\"-2\""'
            - 'after the load: no error at "standardDeviation=\"Infinity\""'
            - 'after the load: no error at "mean=\"Infinity\""'
            - 'after the load: no error at "logVariance=\"-1\""'
            - 'after the load: no error at "logStandardDeviation=\"-2\""'
            - 'after the load: no error at "logVariance=\"Infinity\""'
            - 'after the load: no error at "logMean=\"Infinity\""'
            - 'after the load: no error at "variance=\"Infinity\""'
            - 'after the load: no error at "logStandardDeviation=\"Infinity\""'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"d\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"f\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"g\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"h\"'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"i\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"j\"'
    cells:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "variance=\"-1\""'
            - 'after the load: no error at "standardDeviation=\"-2\""'
            - 'after the load: no error at "standardDeviation=\"Infinity\""'
            - 'after the load: no error at "mean=\"Infinity\""'
            - 'after the load: no error at "logVariance=\"-1\""'
            - 'after the load: no error at "logStandardDeviation=\"-2\""'
            - 'after the load: no error at "logVariance=\"Infinity\""'
            - 'after the load: no error at "logMean=\"Infinity\""'
            - 'after the load: no error at "variance=\"Infinity\""'
            - 'after the load: no error at "logStandardDeviation=\"Infinity\""'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"d\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"f\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"g\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"h\"'
            - 'after the load: unexpected warning doenet-w0126 at "<sampleRandomNumbers name=\"i\"'
            - 'after the load: unexpected warning doenet-w0165 at "<sampleRandomNumbers name=\"j\"'
```

```yaml case
name: a normal mixture that describes no distribution
doenetML: |
    <p><sampleRandomNumbers name="a" type="normalMixture" numSamples="2"/></p>
    <p><sampleRandomNumbers name="b" type="normalMixture" means="0 Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers name="c" type="normalMixture" means="0 5" standardDeviations="1 2 3" numSamples="2"/></p>
    <p><sampleRandomNumbers name="d" type="normalMixture" means="0 5" weights="1 2 3" numSamples="2"/></p>
    <p><sampleRandomNumbers name="e" type="normalMixture" means="0 5" standardDeviations="1 -2" numSamples="2"/></p>
    <p><sampleRandomNumbers name="f" type="normalMixture" means="0 5" variances="1 -4" numSamples="2"/></p>
    <p><sampleRandomNumbers name="g" type="normalMixture" means="0 5" weights="0 0" numSamples="2"/></p>
    <p><sampleRandomNumbers name="h" type="normalMixture" means="0 5" weights="1 -1" numSamples="2"/></p>
    <p><sampleRandomNumbers name="i" type="normalMixture" means="0 5" weights="1e308 1e308" numSamples="2"/></p>
    <p><sampleRandomNumbers name="j" type="normalMixture" means="0 5" standardDeviations="1 Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers name="k" type="normalMixture" means="0 5" weights="1 Infinity" numSamples="2"/></p>
    <p>|$a.mean|$a.variance|$a.standardDeviation|$b.mean|$b.variance|$b.standardDeviation|$c.mean|$c.variance|$c.standardDeviation|$d.mean|$d.variance|$d.standardDeviation|$e.mean|$e.variance|$e.standardDeviation|$f.mean|$f.variance|$f.standardDeviation|$g.mean|$g.variance|$g.standardDeviation|$h.mean|$h.variance|$h.standardDeviation|$i.mean|$i.variance|$i.standardDeviation|$j.mean|$j.variance|$j.standardDeviation|$k.mean|$k.variance|$k.standardDeviation|</p>
expect:
    shows: "＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ |＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|"
    diagnostics:
        - { level: error, marks: '<sampleRandomNumbers name="a" type="normalMixture" numSamples="2"/>' }
        - { level: error, marks: means="0 Infinity" }
        - { level: error, marks: standardDeviations="1 2 3" }
        - { level: error, marks: weights="1 2 3" }
        - { level: error, marks: standardDeviations="1 -2" }
        - { level: error, marks: variances="1 -4" }
        - { level: error, marks: weights="0 0" }
        - { level: error, marks: weights="1 -1" }
        - { level: error, marks: weights="1e308 1e308" }
        - { level: error, marks: standardDeviations="1 Infinity" }
        - { level: error, marks: weights="1 Infinity" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: no error at "means=\"0 Infinity\""'
            - 'after the load: no error at "standardDeviations=\"1 2 3\""'
            - 'after the load: no error at "weights=\"1 2 3\""'
            - 'after the load: no error at "standardDeviations=\"1 -2\""'
            - 'after the load: no error at "variances=\"1 -4\""'
            - 'after the load: no error at "weights=\"0 0\""'
            - 'after the load: no error at "weights=\"1 -1\""'
            - 'after the load: no error at "weights=\"1e308 1e308\""'
            - 'after the load: no error at "standardDeviations=\"1 Infinity\""'
            - 'after the load: no error at "weights=\"1 Infinity\""'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"d\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"f\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"g\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"h\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"i\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"j\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"k\"'
    cells:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: no error at "means=\"0 Infinity\""'
            - 'after the load: no error at "standardDeviations=\"1 2 3\""'
            - 'after the load: no error at "weights=\"1 2 3\""'
            - 'after the load: no error at "standardDeviations=\"1 -2\""'
            - 'after the load: no error at "variances=\"1 -4\""'
            - 'after the load: no error at "weights=\"0 0\""'
            - 'after the load: no error at "weights=\"1 -1\""'
            - 'after the load: no error at "weights=\"1e308 1e308\""'
            - 'after the load: no error at "standardDeviations=\"1 Infinity\""'
            - 'after the load: no error at "weights=\"1 Infinity\""'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"d\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"f\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"g\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"h\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"i\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"j\"'
            - 'after the load: unexpected warning doenet-w0166 at "<sampleRandomNumbers name=\"k\"'
```

```yaml case
name: a count distribution that describes no distribution
doenetML: |
    <p><sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4"/></p>
    <p><sampleRandomNumbers type="hypergeometric"/></p>
    <p><sampleRandomNumbers type="binomial" numTrials="6" probability="1.5"/></p>
    <p><sampleRandomNumbers type="binomial" numTrials="-1" probability="0.5"/></p>
    <p><sampleRandomNumbers type="poisson" mean="-1"/></p>
    <p><sampleRandomNumbers type="poisson" mean="Infinity"/></p>
expect:
    shows: "＿ ⟦⟧ ＿ ⟦⟧ ＿ ⟦⟧ ＿ ⟦⟧ ＿ ⟦⟧ ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: numSuccesses="11" }
        - { level: error, marks: '<sampleRandomNumbers type="hypergeometric"/>' }
        - { level: error, marks: probability="1.5" }
        - { level: error, marks: numTrials="-1" }
        - { level: error, marks: mean="-1" }
        - { level: error, marks: mean="Infinity" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numSuccesses=\"11\""'
            - 'after the load: no error at "<sampleRandomNumbers type=\"hypergeometric\"/>"'
            - 'after the load: no error at "probability=\"1.5\""'
            - 'after the load: no error at "numTrials=\"-1\""'
            - 'after the load: no error at "mean=\"-1\""'
            - 'after the load: no error at "mean=\"Infinity\""'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers type=\"hypergeometric\" numTotal=\"10\" numSuccesses=\"11\" numDraws=\"4\"/>"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers type=\"hypergeometric\"/>"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers type=\"binomial\" numTrials=\"6\" probability=\"1.5\"/>"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers type=\"binomial\" numTrials=\"-1\" probability=\"0.5\"/>"'
            - 'after the load: unexpected warning doenet-w0131 at "<sampleRandomNumbers type=\"poisson\" mean=\"-1\"/>"'
            - 'after the load: unexpected warning doenet-w0131 at "<sampleRandomNumbers type=\"poisson\" mean=\"Infinity\"/>"'
    cells:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numSuccesses=\"11\""'
            - 'after the load: no error at "<sampleRandomNumbers type=\"hypergeometric\"/>"'
            - 'after the load: no error at "probability=\"1.5\""'
            - 'after the load: no error at "numTrials=\"-1\""'
            - 'after the load: no error at "mean=\"-1\""'
            - 'after the load: no error at "mean=\"Infinity\""'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers type=\"hypergeometric\" numTotal=\"10\" numSuccesses=\"11\" numDraws=\"4\"/>"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers type=\"hypergeometric\"/>"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers type=\"binomial\" numTrials=\"6\" probability=\"1.5\"/>"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers type=\"binomial\" numTrials=\"-1\" probability=\"0.5\"/>"'
            - 'after the load: unexpected warning doenet-w0131 at "<sampleRandomNumbers type=\"poisson\" mean=\"-1\"/>"'
            - 'after the load: unexpected warning doenet-w0131 at "<sampleRandomNumbers type=\"poisson\" mean=\"Infinity\"/>"'
```

```yaml case
name: a discrete uniform with no values to draw is an error at the attribute, and its draws and moments are blanks
doenetML: |
    <p><sampleRandomNumbers name="a" type="discreteUniform" from="5" to="-3" numSamples="3"/></p>
    <p><sampleRandomNumbers name="b" type="discreteUniform" from="1" to="5" step="0" numSamples="2"/></p>
    <p><sampleRandomNumbers name="c" type="discreteUniform" from="3" step="0" exclude="3" numSamples="2"/></p>
    <p><sampleRandomNumbers name="d" type="discreteUniform" from="1/0" exclude="1/0" numSamples="2"/></p>
    <p><sampleRandomNumbers name="e" type="discreteUniform" to="5" step="0" numSamples="2"/></p>
    <p><sampleRandomNumbers name="f" type="discreteUniform" from="1" step="x" exclude="1 x" numSamples="2"/></p>
    <p><sampleRandomNumbers name="g" type="discreteUniform" from="1" step="x" exclude="x" numSamples="2"/></p>
    <p>|$a.mean|$a.variance|$a.standardDeviation|$b.mean|$c.mean|$d.mean|$e.mean|$f.mean|$f.variance|$g.mean|$g.standardDeviation|</p>
expect:
    shows: "＿, ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ |＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|＿|"
    diagnostics:
        - { level: error, marks: to="-3" }
        - { level: error, marks: step="0" }
        - { level: error, marks: step="0" }
        - { level: error, marks: from="1/0" }
        - { level: error, marks: step="0" }
        - { level: error, marks: step="x" }
        - { level: error, marks: step="x" }
expectedFailures:
    js:
        ref: "#3938"
        reason: "no diagnostic, no values drawn rather than blanks, and moments that are numbers or NaN"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "to=\"-3\""'
            - 'after the load: no error at "step=\"0\""'
            - 'after the load: no error at "from=\"1/0\""'
            - 'after the load: no error at "step=\"x\""'
    cells:
        ref: "#3938, #4354"
        reason: "an error at the tag, an error box with no blanks, NaN draws for an infinite from, and an exclude holding x refused at the tag"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "to=\"-3\""'
            - 'after the load: no error at "step=\"0\""'
            - 'after the load: no error at "from=\"1/0\""'
            - 'after the load: no error at "step=\"x\""'
            - 'after the load: unexpected error cells-choice-domain at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected error cells-choice-domain at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected error cells-choice-domain at "<sampleRandomNumbers name=\"c\"'
            - 'after the load: unexpected error cells-choice-domain at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<sampleRandomNumbers name=\"f\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<sampleRandomNumbers name=\"g\"'
```

```yaml case
principle: DIAGNOSTICS-2.6
name: a resample and a reload keep the error, and still draw nothing
doenetML: |
    <p><sampleRandomNumbers name="s" type="binomial" numTrials="-1" probability="0.5" numSamples="3"/></p>
    <callAction name="again" target="$s" actionName="resample"/>
expect:
    shows: "＿, ＿, ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: numTrials="-1" }
steps:
    - do: click
      name: again
      expect:
          shows: "＿, ＿, ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: numTrials="-1" }
    - do: reload
      expect:
          shows: "＿, ＿, ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: numTrials="-1" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numTrials=\"-1\""'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"s\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "numTrials=\"-1\""'
            - 'after step 1 (click): unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"s\"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): no error at "numTrials=\"-1\""'
            - 'after step 2 (reload): unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"s\"'
    cells:
        ref: "#3938, #3074, #3011"
        reason: "a warning at the tag, not an error at the attribute, NaN for each value, and no resample action"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numTrials=\"-1\""'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"s\"'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "numTrials=\"-1\""'
            - 'after step 1 (click): unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"s\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): no error at "numTrials=\"-1\""'
            - 'after step 2 (reload): unexpected warning doenet-w0129 at "<sampleRandomNumbers name=\"s\"'
            - 'after step 2 (reload): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
```

```yaml case
name: parameters that describe a distribution draw it, with no diagnostic
doenetML: |
    <p><sampleRandomNumbers name="a" type="hypergeometric" numTotal="20" numSuccesses="7" numDraws="5" numSamples="2"/></p>
    <p><sampleRandomNumbers name="b" type="binomial" numTrials="10" probability="0.3" numSamples="2"/></p>
    <p><selectRandomNumbers name="c" type="poisson" mean="4" numToSelect="2"/></p>
    <p><selectRandomNumbers name="d" type="logNormal" logMean="1" logVariance="0.25" numToSelect="2"/></p>
    <p><boolean>round($a[1]) = $a[1] and $a[1] >= 0 and $a[1] <= 5 and round($b[1]) = $b[1] and $b[1] >= 0 and $b[1] <= 10 and round($c[1]) = $c[1] and $c[1] >= 0 and $d[1] > 0</boolean></p>
expect:
    shows: "«a» «b» «c» «d» true"
```

### sampleRandomNumbers.draw-limit: a count distribution that would take more than ten million draws for one value is unusable

**Statement.** A hypergeometric, binomial or poisson value is drawn one item, trial or event at a
time. Parameters that would need more than ten million of those draws for one value are unusable,
as `sampleRandomNumbers.unusable-parameters` says: each value, and each moment, is a blank, with
an error at the attribute to reduce (`numTrials`, a poisson's `mean`, a hypergeometric's
`numDraws`). What counts is the draws made, not the size of the population: a
hypergeometric draws whichever of the items taken and the items left is fewer, so a population of
a billion with ten items taken is drawn. A `numTotal`, `numSuccesses`, `numDraws` or `numTrials`
past the whole numbers a number holds exactly (2^53 − 1, about nine quadrillion) is unusable too,
an error at that attribute, and one at that bound is drawn.

```yaml case
name: more than ten million draws for one value is refused
doenetML: |
    <p><sampleRandomNumbers name="a" type="binomial" numTrials="1000000000" probability="0.5" numSamples="2"/></p>
    <p><sampleRandomNumbers name="b" type="poisson" mean="1000000000" numSamples="2"/></p>
    <p><sampleRandomNumbers name="c" type="hypergeometric" numTotal="1000000000" numSuccesses="1" numDraws="500000000" numSamples="2"/></p>
    <p>|$a.mean|$a.variance|$a.standardDeviation|$b.mean|$b.variance|$b.standardDeviation|$c.mean|$c.variance|$c.standardDeviation|</p>
expect:
    shows: "＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ |＿|＿|＿|＿|＿|＿|＿|＿|＿|"
    diagnostics:
        - { level: error, marks: numTrials="1000000000" }
        - { level: error, marks: mean="1000000000" }
        - { level: error, marks: numDraws="500000000" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numTrials=\"1000000000\""'
            - 'after the load: no error at "mean=\"1000000000\""'
            - 'after the load: no error at "numDraws=\"500000000\""'
            - 'after the load: unexpected warning doenet-w0130 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0132 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0128 at "<sampleRandomNumbers name=\"c\"'
    cells:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numTrials=\"1000000000\""'
            - 'after the load: no error at "mean=\"1000000000\""'
            - 'after the load: no error at "numDraws=\"500000000\""'
            - 'after the load: unexpected warning doenet-w0130 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0132 at "<sampleRandomNumbers name=\"b\"'
            - 'after the load: unexpected warning doenet-w0128 at "<sampleRandomNumbers name=\"c\"'
```

```yaml case
name: the bound is on the draws made, not on the population
doenetML: |
    <p><sampleRandomNumbers name="s" type="hypergeometric" numTotal="1000000000" numSuccesses="400000000" numDraws="10" numSamples="3"/></p>
    <p><sampleRandomNumbers name="t" type="hypergeometric" numTotal="1000000000" numSuccesses="400000000" numDraws="999999990" numSamples="3"/></p>
    <p><boolean>round($s[1]) = $s[1] and $s[1] >= 0 and $s[1] <= 10 and round($s[2]) = $s[2] and $s[2] >= 0 and $s[2] <= 10 and round($s[3]) = $s[3] and $s[3] >= 0 and $s[3] <= 10</boolean>
    <boolean>round($t[1]) = $t[1] and $t[1] >= 399999990 and $t[1] <= 400000000 and round($t[2]) = $t[2] and $t[2] >= 399999990 and $t[2] <= 400000000 and round($t[3]) = $t[3] and $t[3] >= 399999990 and $t[3] <= 400000000</boolean></p>
variants: [1, 2]
expect:
    shows: "«a» «b» true true"
    references:
        - { ref: $s.mean, value: 4 }
        - { ref: $t.mean, value: 399999996 }
expectedFailures:
    cells:
        ref: "#3908"
        reason: "a reload in a variant other than 1 brings back variant 1's draws"
        fails:
            - "after a save and reload (variant 2): <p>"
```

```yaml case
name: a count past the whole numbers a number holds exactly is refused, and one at the bound is drawn
doenetML: |
    <p><sampleRandomNumbers name="a" type="hypergeometric" numTotal="1e16" numSuccesses="10" numDraws="5" numSamples="2"/></p>
    <p><sampleRandomNumbers type="binomial" numTrials="1e16" probability="0.5" numSamples="2"/></p>
    <p><sampleRandomNumbers name="e" type="hypergeometric" numTotal="9007199254740993" numSuccesses="10" numDraws="10" numSamples="2"/></p>
    <p><sampleRandomNumbers name="d" type="hypergeometric" numTotal="1e308" numSuccesses="10" numDraws="10" numSamples="2"/></p>
    <p><sampleRandomNumbers name="c" type="hypergeometric" numTotal="9007199254740991" numSuccesses="4503599627370496" numDraws="10" numSamples="2"/></p>
    <p>|$a.mean|$d.mean|$d.variance|$d.standardDeviation|$e.mean|$e.variance|$e.standardDeviation|</p>
expect:
    shows: "＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ ＿, ＿ ⟦⟧ «c» |＿|＿|＿|＿|＿|＿|＿|"
    references:
        - { ref: $c.mean, value: 5.000000000000001 }
    diagnostics:
        - { level: error, marks: numTotal="1e16" }
        - { level: error, marks: numTrials="1e16" }
        - { level: error, marks: numTotal="9007199254740993" }
        - { level: error, marks: numTotal="1e308" }
expectedFailures:
    js:
        ref: "#3938, #3074"
        reason: "a warning at the tag, not an error at the attribute, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numTotal=\"1e16\""'
            - 'after the load: no error at "numTrials=\"1e16\""'
            - 'after the load: no error at "numTotal=\"9007199254740993\""'
            - 'after the load: no error at "numTotal=\"1e308\""'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"a\"'
            - 'after the load: unexpected warning doenet-w0129 at "<sampleRandomNumbers type=\"binomial\" numTrials=\"1e16\" probability=\"0.5\" numSamples=\"2\"/>"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"e\"'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"d\"'
    cells:
        ref: "#3938, #3917, #3074"
        reason: "no diagnostic for a count of 1e16 or 1e308, a warning at the tag for the others, and NaN for each value and moment"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numTotal=\"1e16\""'
            - 'after the load: no error at "numTrials=\"1e16\""'
            - 'after the load: no error at "numTotal=\"9007199254740993\""'
            - 'after the load: no error at "numTotal=\"1e308\""'
            - 'after the load: unexpected warning doenet-w0127 at "<sampleRandomNumbers name=\"e\"'
```

## Resampling and variants

### sampleRandomNumbers.resample: a resample draws a sampler's values again, from the same distribution

**Statement.** A `<sampleRandomNumbers>` has a `resample` action (`<callAction
actionName="resample">`, ACTIONS-1.5): it draws as many values as before again, from the
distribution its parameters describe now, each in that distribution's range. Only the sampler
resampled draws again; every other sampler keeps its values. A reload restores the values last
drawn (CHOICES-1.1, SAVING-2.1).

```yaml case
name: a resample draws again from the same distribution, and only the sampler resampled (ten draws of each count distribution and five from a continuous range, compared together, so a repeat by chance is negligible)
doenetML: |
    <p name="ph"><sampleRandomNumbers name="h" type="hypergeometric" numTotal="50" numSuccesses="25" numDraws="20" numSamples="10"/></p>
    <p name="pb"><sampleRandomNumbers name="b" type="binomial" numTrials="20" probability="0.5" numSamples="10"/></p>
    <p name="pp"><sampleRandomNumbers name="p" type="poisson" mean="10" numSamples="10"/></p>
    <p name="pt"><sampleRandomNumbers name="t" from="1" to="10" numSamples="5"/></p>
    <p name="ok"><boolean><min>$h</min> >= 0 and <max>$h</max> <= 20 and <min>$b</min> >= 0 and <max>$b</max> <= 20 and <min>$p</min> >= 0 and <min>$t</min> >= 1 and <max>$t</max> <= 10</boolean> <boolean>round($h[1]) = $h[1] and round($h[2]) = $h[2] and round($h[3]) = $h[3] and round($h[4]) = $h[4] and round($h[5]) = $h[5] and round($h[6]) = $h[6] and round($h[7]) = $h[7] and round($h[8]) = $h[8] and round($h[9]) = $h[9] and round($h[10]) = $h[10] and round($b[1]) = $b[1] and round($b[2]) = $b[2] and round($b[3]) = $b[3] and round($b[4]) = $b[4] and round($b[5]) = $b[5] and round($b[6]) = $b[6] and round($b[7]) = $b[7] and round($b[8]) = $b[8] and round($b[9]) = $b[9] and round($b[10]) = $b[10] and round($p[1]) = $p[1] and round($p[2]) = $p[2] and round($p[3]) = $p[3] and round($p[4]) = $p[4] and round($p[5]) = $p[5] and round($p[6]) = $p[6] and round($p[7]) = $p[7] and round($p[8]) = $p[8] and round($p[9]) = $p[9] and round($p[10]) = $p[10]</boolean> $h.numItems $b.numItems $p.numItems $t.numItems</p>
    <callAction name="rh" target="$h" actionName="resample"/>
    <callAction name="rb" target="$b" actionName="resample"/>
    <callAction name="rp" target="$p" actionName="resample"/>
    <callAction name="rt" target="$t" actionName="resample"/>
expect:
    showsOf:
        - { name: ph, shows: "«h»" }
        - { name: pb, shows: "«b»" }
        - { name: pp, shows: "«p»" }
        - { name: pt, shows: "«t»" }
        - { name: ok, shows: "true true 10 10 10 5" }
steps:
    - do: click
      name: rh
      expect:
          showsOf:
              - { name: ph, shows: "«≠h»" }
              - { name: ph, shows: "«h2»" }
              - { name: pb, shows: "«b»" }
              - { name: pp, shows: "«p»" }
              - { name: pt, shows: "«t»" }
              - { name: ok, shows: "true true 10 10 10 5" }
    - do: click
      name: rb
      expect:
          showsOf:
              - { name: ph, shows: "«h2»" }
              - { name: pb, shows: "«≠b»" }
              - { name: pb, shows: "«b2»" }
              - { name: pp, shows: "«p»" }
              - { name: pt, shows: "«t»" }
              - { name: ok, shows: "true true 10 10 10 5" }
    - do: click
      name: rp
      expect:
          showsOf:
              - { name: ph, shows: "«h2»" }
              - { name: pb, shows: "«b2»" }
              - { name: pp, shows: "«≠p»" }
              - { name: pp, shows: "«p2»" }
              - { name: pt, shows: "«t»" }
              - { name: ok, shows: "true true 10 10 10 5" }
    - do: click
      name: rt
      expect:
          showsOf:
              - { name: ph, shows: "«h2»" }
              - { name: pb, shows: "«b2»" }
              - { name: pp, shows: "«p2»" }
              - { name: pt, shows: "«≠t»" }
              - { name: pt, shows: "«t2»" }
              - { name: ok, shows: "true true 10 10 10 5" }
    - do: reload
      expect:
          showsOf:
              - { name: ph, shows: "«h2»" }
              - { name: pb, shows: "«b2»" }
              - { name: pp, shows: "«p2»" }
              - { name: pt, shows: "«t2»" }
              - { name: ok, shows: "true true 10 10 10 5" }
expectedFailures:
    cells:
        ref: "#3011"
        reason: "resample is refused: a warning at each callAction, and the buttons draw nothing new"
        fails:
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"rh\"'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"rb\"'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"rp\"'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"rt\"'
            - "after step 1 (click): ph shows"
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rh\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rb\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rp\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rt\"'
            - "after step 2 (click): pb shows"
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rh\"'
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rb\"'
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rp\"'
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rt\"'
            - "after step 3 (click): pp shows"
            - 'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rh\"'
            - 'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rb\"'
            - 'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rp\"'
            - 'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rt\"'
            - "after step 4 (click): pt shows"
            - 'after step 4 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rh\"'
            - 'after step 4 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rb\"'
            - 'after step 4 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rp\"'
            - 'after step 4 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rt\"'
            - 'after step 5 (reload): unexpected warning cells-action-unsupported at "<callAction name=\"rh\"'
            - 'after step 5 (reload): unexpected warning cells-action-unsupported at "<callAction name=\"rb\"'
            - 'after step 5 (reload): unexpected warning cells-action-unsupported at "<callAction name=\"rp\"'
            - 'after step 5 (reload): unexpected warning cells-action-unsupported at "<callAction name=\"rt\"'
```

```yaml case
name: a resample of a continuous distribution draws again in its range (five draws each, compared together, so a repeat by chance is negligible)
doenetML: |
    <p name="pg"><sampleRandomNumbers name="g" type="gaussian" mean="10" standardDeviation="2" numSamples="5"/></p>
    <p name="pl"><sampleRandomNumbers name="l" type="logNormal" logMean="3" logStandardDeviation="0.5" numSamples="5"/></p>
    <p name="ok"><boolean><min>$l</min> > 0 and <min>$g</min> > -1000 and <max>$g</max> < 1000</boolean> $g.numItems $l.numItems</p>
    <callAction name="rg" target="$g" actionName="resample"/>
    <callAction name="rl" target="$l" actionName="resample"/>
expect:
    showsOf:
        - { name: pg, shows: "«g»" }
        - { name: pl, shows: "«l»" }
        - { name: ok, shows: "true 5 5" }
steps:
    - do: click
      name: rg
      expect:
          showsOf:
              - { name: pg, shows: "«≠g»" }
              - { name: pg, shows: "«g2»" }
              - { name: pl, shows: "«l»" }
              - { name: ok, shows: "true 5 5" }
    - do: click
      name: rl
      expect:
          showsOf:
              - { name: pg, shows: "«g2»" }
              - { name: pl, shows: "«≠l»" }
              - { name: ok, shows: "true 5 5" }
expectedFailures:
    cells:
        ref: "#3011"
        reason: "resample is refused: a warning at each callAction, and the buttons draw nothing new"
        fails:
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"rg\"'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"rl\"'
            - "after step 1 (click): pg shows"
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rg\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rl\"'
            - "after step 2 (click): pl shows"
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rg\"'
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\"rl\"'
```

### sampleRandomNumbers.variant-determines-seed: with `variantDeterminesSeed`, the variant decides a sampler's draws

**Statement.** A `<sampleRandomNumbers variantDeterminesSeed>` draws its values from the document's
variant: loaded again in the same variant, with nothing saved, it draws the same values, as a
selection does (CHOICES-1.6), in an iteration of a repeat too; loaded in another variant, it draws
that variant's values. Without it, two fresh loads in the same variant draw differently
(CHOICES-1.1).

```yaml case
name: with variantDeterminesSeed, a load in the same variant draws the same values
doenetML: |
    <p>|<sampleRandomNumbers name="h" type="hypergeometric" numTotal="50" numSuccesses="25" numDraws="20" numSamples="5" variantDeterminesSeed/>|</p>
    <p>|<sampleRandomNumbers name="b" type="binomial" numTrials="20" probability="0.3" numSamples="5" variantDeterminesSeed/>|</p>
    <p>|<sampleRandomNumbers name="p" type="poisson" mean="6" numSamples="5" variantDeterminesSeed/>|</p>
    <p><boolean><min>$h</min> >= 0 and <max>$h</max> <= 20 and <min>$b</min> >= 0 and <max>$b</max> <= 20 and <min>$p</min> >= 0</boolean></p>
variants: [1, 2]
expect: { shows: "|«h»| |«b»| |«p»| true" }
steps:
    - do: load
      expect: { shows: "|«h»| |«b»| |«p»| true" }
```

```yaml case
name: with variantDeterminesSeed, samplers in a repeat draw the same values in the same variant
doenetML: |
    <p><repeatForSequence to="4">|<sampleRandomNumbers name="x" variantDeterminesSeed/> <boolean>$x > 0 and $x <= 1</boolean></repeatForSequence></p>
variants: [1, 2]
expect: { shows: "|«a» true, |«b» true, |«c» true, |«d» true" }
steps:
    - do: load
      expect: { shows: "|«a» true, |«b» true, |«c» true, |«d» true" }
```

```yaml case
name: with variantDeterminesSeed, a load in another variant draws that variant's values (ten draws of each, compared together, so a repeat by chance is negligible)
doenetML: |
    <p name="ph">|<sampleRandomNumbers name="h" type="hypergeometric" numTotal="50" numSuccesses="25" numDraws="20" numSamples="10" variantDeterminesSeed/>|</p>
    <p name="pb">|<sampleRandomNumbers name="b" type="binomial" numTrials="20" probability="0.3" numSamples="10" variantDeterminesSeed/>|</p>
    <p name="pp">|<sampleRandomNumbers name="p" type="poisson" mean="6" numSamples="10" variantDeterminesSeed/>|</p>
expect:
    showsOf:
        - { name: ph, shows: "|«h»|" }
        - { name: pb, shows: "|«b»|" }
        - { name: pp, shows: "|«p»|" }
steps:
    - do: load
      variant: 2
      expect:
          showsOf:
              - { name: ph, shows: "|«≠h»|" }
              - { name: pb, shows: "|«≠b»|" }
              - { name: pp, shows: "|«≠p»|" }
```

```yaml case
name: with variantDeterminesSeed, samplers in a repeat draw others in another variant (four draws from a continuous range, compared together, so a repeat by chance is negligible)
doenetML: |
    <p name="p"><repeatForSequence to="4">|<sampleRandomNumbers name="x" variantDeterminesSeed/> <boolean>$x > 0 and $x <= 1</boolean></repeatForSequence></p>
expect:
    showsOf:
        - { name: p, shows: "|«a» true, |«b» true, |«c» true, |«d» true" }
        - { name: p, shows: "«all»" }
steps:
    - do: load
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "«≠all»" }
              - { name: p, shows: "|«e» true, |«f» true, |«g» true, |«h» true" }
```

```yaml case
name: with variantDeterminesSeed, samplers in a repeat over a sequence draw the same values in the same variant, and others in another (four draws from a continuous range, compared together, so a repeat by chance is negligible)
doenetML: |
    <setup><sequence name="seq" length="4"/></setup>
    <p name="p"><repeat for="$seq">|<sampleRandomNumbers name="x" variantDeterminesSeed/> <boolean>$x > 0 and $x <= 1</boolean></repeat></p>
expect:
    showsOf:
        - { name: p, shows: "|«a» true, |«b» true, |«c» true, |«d» true" }
        - { name: p, shows: "«all»" }
steps:
    - do: load
      expect:
          showsOf:
              - { name: p, shows: "«all»" }
    - do: load
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "«≠all»" }
              - { name: p, shows: "|«e» true, |«f» true, |«g» true, |«h» true" }
```

## `<selectRandomNumbers>`

### sampleRandomNumbers.select-once: a `<selectRandomNumbers>` draws from the same distributions, once, from the variant

**Statement.** A `<selectRandomNumbers>` takes the same `type` and parameters as a
`<sampleRandomNumbers>`, with `numToSelect` for `numSamples`, draws its values from the same
distribution, each in that distribution's range, and reports the same `mean`, `variance` and
`standardDeviation`. But it is a selection, not a sampler (CHOICES-1.1): its values are made once,
from the variant, kept through a reload, and the same each time the variant is loaded
(CHOICES-1.6), and its parameters may read only what CHOICES-2.1 allows.

```yaml case
name: a selectRandomNumbers draws once from the variant, and reports its distribution's moments
doenetML: |
    <p>|<selectRandomNumbers name="h" type="hypergeometric" numTotal="20" numSuccesses="7" numDraws="5" numToSelect="5"/>|</p>
    <p>|<selectRandomNumbers name="b" type="binomial" numTrials="10" probability="0.3" numToSelect="5"/>|</p>
    <p>|<selectRandomNumbers name="p" type="poisson" mean="4" numToSelect="5"/>|</p>
    <p><boolean><min>$h</min> >= 0 and <max>$h</max> <= 5 and <min>$b</min> >= 0 and <max>$b</max> <= 10 and <min>$p</min> >= 0</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "|«h»| |«b»| |«p»| true"
    references:
        - { ref: $h.mean, value: 1.75 }
        - { ref: $h.variance, value: 0.8980263157894737 }
        - { ref: $b.mean, value: 3 }
        - { ref: $b.variance, value: 2.1 }
        - { ref: $p.mean, value: 4 }
        - { ref: $p.variance, value: 4 }
steps:
    - do: reload
      expect: { shows: "|«h»| |«b»| |«p»| true" }
    - do: load
      expect: { shows: "|«h»| |«b»| |«p»| true" }
```

### sampleRandomNumbers.select-num-to-select: a `numToSelect` from another selection selects as many values as it picks

**Statement.** A `<selectRandomNumbers>`'s `numToSelect` may be another selection
(CHOICES-2.1): in each variant it selects as many values as that selection picks there. An index
past its values is decided by the range the load proves for `numToSelect` (CHOICES-2.5): past
every count the range allows, it is an error at load, at the reference; within the range but past
this variant's count, it is a blank, with an info at the reference (DIAGNOSTICS-2.2). A
`numToSelect` that reads a reference stops the count of unique variants of a selection of a
discrete `type` (`discreteUniform`, `binomial`, `poisson` or `hypergeometric`), whose values may
repeat, so that selection has the info that some variants may repeat (CHOICES-2.10); a continuous
`type` has none.

```yaml case
name: an index past this variant's count is a blank with an info
doenetML: |
    <variantControl numVariants="2"/>
    <select name="n"><option selectForVariants="a"><number>1</number></option><option selectForVariants="b"><number>3</number></option></select>
    <p><selectRandomNumbers name="nums" numToSelect="$n"/></p>
    <p>|$nums[2]|</p>
variants: [1]
expect:
    shows: "1 «a» |＿|"
    diagnostics:
        - level: info
          marks: <select name="n"><option selectForVariants="a"><number>1</number></option><option selectForVariants="b"><number>3</number></option></select>
          code: doenet-i0025
        - { level: info, marks: "$nums[2]" }
expectedFailures:
    js:
        ref: "#3906"
        reason: "no info at an index past this variant's count"
        fails:
            - 'after the load (variant 1): no info at "$nums[2]"'
    cells:
        ref: "#3004, #3222"
        reason: "a numToSelect from a reference is refused; no info that variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<select name=\"n\">'
            - 'after the load (variant 1): no info at "$nums[2]"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectRandomNumbers name=\"nums\"'
```

```yaml case
name: numToSelect from a selection selects as many values as it picks
doenetML: |
    <variantControl numVariants="2"/>
    <select name="n"><option selectForVariants="a"><number>1</number></option><option selectForVariants="b"><number>3</number></option></select>
    <p><selectRandomNumbers name="nums" numToSelect="$n"/></p>
    <p>|$nums[2]|</p>
variants: [2]
expect:
    shows: "3 «a», «b», «c» |«b»|"
    diagnostics:
        - level: info
          marks: <select name="n"><option selectForVariants="a"><number>1</number></option><option selectForVariants="b"><number>3</number></option></select>
          code: doenet-i0025
expectedFailures:
    cells:
        ref: "#3004, #3222"
        reason: "a numToSelect from a reference is refused; no info that variants may repeat"
        fails:
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no info at "<select name=\"n\">'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectRandomNumbers name=\"nums\"'
```

```yaml case
name: an index past every count numToSelect can take is an error at load
doenetML: |
    <selectFromSequence name="n" from="1" to="3" hide/>
    <p><selectRandomNumbers name="nums" numToSelect="$n"/></p>
    <p>|$nums[4]|</p>
variants: [1, 2, 3]
expect:
    shows: "«a» |⟦⟧|"
    diagnostics:
        - { level: error, marks: "$nums[4]" }
expectedFailures:
    js:
        ref: "#3906"
        reason: "a blank with no diagnostic"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "$nums[4]"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "$nums[4]"'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): no error at "$nums[4]"'
    cells:
        ref: "#3004"
        reason: "a numToSelect from a reference is refused"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "$nums[4]"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectRandomNumbers name=\"nums\"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "$nums[4]"'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectRandomNumbers name=\"nums\"'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): no error at "$nums[4]"'
            - 'after the load (variant 3): unexpected error cells-banned at "<selectRandomNumbers name=\"nums\"'
```

```yaml case
name: a numToSelect from a selection gives a discreteUniform the info that some variants may repeat, and a continuous type none
doenetML: |
    <selectFromSequence name="n" from="1" to="3" hide/>
    <p><selectRandomNumbers name="c" numToSelect="$n"/></p>
    <p><selectRandomNumbers name="d" type="discreteUniform" from="1" to="100" numToSelect="$n"/></p>
    <p><selectRandomNumbers name="b" type="binomial" numTrials="10" numToSelect="$n"/></p>
    <p><selectRandomNumbers name="p" type="poisson" mean="4" numToSelect="$n"/></p>
    <p><selectRandomNumbers name="h" type="hypergeometric" numTotal="20" numSuccesses="7" numDraws="5" numToSelect="$n"/></p>
    <p><boolean>$c.numItems = $n and $d.numItems = $n and $b.numItems = $n and $p.numItems = $n and $h.numItems = $n</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "«c» «d» «b» «p» «h» true"
    diagnostics:
        - level: info
          marks: <selectRandomNumbers name="d" type="discreteUniform" from="1" to="100" numToSelect="$n"/>
        - level: info
          marks: <selectRandomNumbers name="b" type="binomial" numTrials="10" numToSelect="$n"/>
        - level: info
          marks: <selectRandomNumbers name="p" type="poisson" mean="4" numToSelect="$n"/>
        - level: info
          marks: <selectRandomNumbers name="h" type="hypergeometric" numTotal="20" numSuccesses="7" numDraws="5" numToSelect="$n"/>
expectedFailures:
    js:
        ref: "#3932"
        reason: "no unique-variants info at a selectRandomNumbers of a discrete type whose numToSelect reads a reference"
        fails:
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"d\"'
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"b\"'
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"p\"'
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"h\"'
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"d\"'
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"b\"'
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"p\"'
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"h\"'
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"d\"'
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"b\"'
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"p\"'
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"h\"'
    cells:
        ref: "#3004, #3222"
        reason: "a numToSelect from a reference is refused; no info that variants may repeat"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"d\"'
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"b\"'
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"p\"'
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"h\"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectRandomNumbers name=\"c\"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectRandomNumbers name=\"d\"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectRandomNumbers name=\"b\"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectRandomNumbers name=\"p\"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectRandomNumbers name=\"h\"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"d\"'
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"b\"'
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"p\"'
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"h\"'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectRandomNumbers name=\"c\"'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectRandomNumbers name=\"d\"'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectRandomNumbers name=\"b\"'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectRandomNumbers name=\"p\"'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectRandomNumbers name=\"h\"'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"d\"'
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"b\"'
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"p\"'
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"h\"'
            - 'after the load (variant 3): unexpected error cells-banned at "<selectRandomNumbers name=\"c\"'
            - 'after the load (variant 3): unexpected error cells-banned at "<selectRandomNumbers name=\"d\"'
            - 'after the load (variant 3): unexpected error cells-banned at "<selectRandomNumbers name=\"b\"'
            - 'after the load (variant 3): unexpected error cells-banned at "<selectRandomNumbers name=\"p\"'
            - 'after the load (variant 3): unexpected error cells-banned at "<selectRandomNumbers name=\"h\"'
```

### sampleRandomNumbers.select-no-resample: a `<selectRandomNumbers>` has no `resample` action

**Statement.** A `<selectRandomNumbers>` is a selection, made once (CHOICES-1.1), so it has no
`resample` action. A `<callAction actionName="resample">` whose target the DoenetML makes one names
an action its target's tag doesn't have: ACTIONS-1.5's error at load, at `actionName`, with an
error box in place of the `<callAction>`, so nothing chained to it runs. The rest of the document
stays live, and the other actions of a `<triggerSet>` it is in still run (DIAGNOSTICS-2.5). The
case is ACTIONS-1.5's.
