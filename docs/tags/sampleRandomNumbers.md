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
- a condition found from what the author wrote is a warning, and from a value that can change an
  info (DIAGNOSTICS-2.2), and the diagnostics are the same after a reload (DIAGNOSTICS-2.6).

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
        - { ref: $c.mean, value: 0 }
        - { ref: $c.variance, value: 0 }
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
1.5, …, 5.5).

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
number from 0 to `numTotal`), describe no distribution: a warning at the tag, and nothing is
sampled (DIAGNOSTICS-2.2). (What `mean`, `variance` and `standardDeviation` report then is a
question with the maintainer on #3792.)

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
    <p><sampleRandomNumbers type="hypergeometric" numSamples="3"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4" numSamples="3"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="11" numSamples="3"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="-1" numDraws="4" numSamples="3"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="10.5" numSuccesses="4" numDraws="4" numSamples="3"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="0" numSuccesses="0" numDraws="0" numSamples="3"/></p>
expect:
    shows: "＿, ＿, ＿ ＿, ＿, ＿ ＿, ＿, ＿ ＿, ＿, ＿ ＿, ＿, ＿ ＿, ＿, ＿"
    diagnostics:
        - { level: warning, marks: <sampleRandomNumbers type="hypergeometric" numSamples="3"/>, code: doenet-w0127 }
        - { level: warning, marks: <sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4" numSamples="3"/>, code: doenet-w0127 }
        - { level: warning, marks: <sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="11" numSamples="3"/>, code: doenet-w0127 }
        - { level: warning, marks: <sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="-1" numDraws="4" numSamples="3"/>, code: doenet-w0127 }
        - { level: warning, marks: <sampleRandomNumbers type="hypergeometric" numTotal="10.5" numSuccesses="4" numDraws="4" numSamples="3"/>, code: doenet-w0127 }
        - { level: warning, marks: <sampleRandomNumbers type="hypergeometric" numTotal="0" numSuccesses="0" numDraws="0" numSamples="3"/>, code: doenet-w0127 }
expectedFailures:
    js:
        ref: "#3074"
        reason: "each sampler shows NaN three times, where it samples nothing"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3074"
        reason: "each sampler shows NaN three times, where it samples nothing"
        fails:
            - "after the load: shows"
```

### sampleRandomNumbers.binomial: a binomial counts the successes in `numTrials` trials, one fair trial by default

**Statement.** `type="binomial"` draws the number of successes in `numTrials` independent trials,
each a success with `probability`. Each value is a whole number from 0 to `numTrials`; a
`probability` of 0 gives 0 every time, one of 1 gives `numTrials` every time, and a `numTrials`
of 0 gives 0. It reports `mean` `numTrials`·p and `variance` `numTrials`·p·(1−p), with p the
`probability`, and `standardDeviation` its square root. `numTrials` is 1 and `probability` 0.5
when not written. A `numTrials` that isn't a whole number from 0, or a `probability` outside 0 to
1, describes no distribution: a warning at the tag, and nothing is sampled (DIAGNOSTICS-2.2). (What
`mean`, `variance` and `standardDeviation` report then is a question with the maintainer on
#3792.)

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
    <p><sampleRandomNumbers type="binomial" numTrials="6" probability="1.5" numSamples="3"/></p>
    <p><sampleRandomNumbers type="binomial" numTrials="6" probability="-0.5" numSamples="3"/></p>
    <p><sampleRandomNumbers type="binomial" numTrials="6.5" probability="0.5" numSamples="3"/></p>
    <p><sampleRandomNumbers type="binomial" numTrials="-1" probability="0.5" numSamples="3"/></p>
expect:
    shows: "＿, ＿, ＿ ＿, ＿, ＿ ＿, ＿, ＿ ＿, ＿, ＿"
    diagnostics:
        - { level: warning, marks: <sampleRandomNumbers type="binomial" numTrials="6" probability="1.5" numSamples="3"/>, code: doenet-w0129 }
        - { level: warning, marks: <sampleRandomNumbers type="binomial" numTrials="6" probability="-0.5" numSamples="3"/>, code: doenet-w0129 }
        - { level: warning, marks: <sampleRandomNumbers type="binomial" numTrials="6.5" probability="0.5" numSamples="3"/>, code: doenet-w0129 }
        - { level: warning, marks: <sampleRandomNumbers type="binomial" numTrials="-1" probability="0.5" numSamples="3"/>, code: doenet-w0129 }
expectedFailures:
    js:
        ref: "#3074"
        reason: "each sampler shows NaN three times, where it samples nothing"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3074"
        reason: "each sampler shows NaN three times, where it samples nothing"
        fails:
            - "after the load: shows"
```

### sampleRandomNumbers.poisson: a poisson's values are whole numbers from 0, and its `mean` is 1 unless written

**Statement.** `type="poisson"` draws whole numbers from 0 with the Poisson distribution of its
`mean`, which is also its `variance`; `standardDeviation` is its square root. A `mean` not written
is 1 (a gaussian's is 0: each distribution has its own default), and a `mean` written as 0 is 0,
which gives 0 every time. A `mean` that is negative or not finite describes no distribution: a
warning at the tag, and nothing is sampled (DIAGNOSTICS-2.2). (What `mean`, `variance` and
`standardDeviation` report then is a question with the maintainer on #3792.)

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
    <p><sampleRandomNumbers type="poisson" mean="-1" numSamples="3"/></p>
expect:
    shows: "0, 0, 0, 0 ＿, ＿, ＿"
    diagnostics:
        - { level: warning, marks: <sampleRandomNumbers type="poisson" mean="-1" numSamples="3"/>, code: doenet-w0131 }
expectedFailures:
    js:
        ref: "#3074"
        reason: "the sampler shows NaN three times, where it samples nothing"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3074"
        reason: "the sampler shows NaN three times, where it samples nothing"
        fails:
            - "after the load: shows"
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
        - { ref: $ln2.logStandardDeviation, value: 2 }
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
expect:
    shows: "0, 0 «b» 1.4035922178528373 * 10^217, 1.4035922178528373 * 10^217 0, 0 ∞, ∞"
    references:
        - { ref: $a.mean, value: 1.374152566130957e-239 }
        - { ref: $a.variance, value: 1.3838965267367376e-87 }
        - { ref: $b.mean, value: 4.0832599589194456e+154 }
        - { ref: $b.variance, value: 1.6756655531207356e+307 }
        - { ref: $c.mean, value: 1.4035922178528375e+217 }
        - { ref: $c.variance, value: 1.970071114017047e+34 }
        - { ref: $d.mean, value: 0 }
        - { ref: $d.variance, value: .inf }
        - { ref: $e.mean, value: .inf }
        - { ref: $e.variance, value: 0 }
expectedFailures:
    cells:
        ref: "#3916"
        reason: "a spread whose square underflows or overflows, or a center whose double overflows, gives NaN draws and moments"
        fails:
            - "after the load: shows"
            - "after the load: $c.mean is"
            - "after the load: $c.variance is"
            - "after the load: $d.mean is"
            - "after the load: $d.variance is"
            - "after the load: $e.mean is"
            - "after the load: $e.variance is"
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
expect: { shows: "12.34567891 12.3 12.346 12.0 12.3456 12.3 12.346 12.0" }
```

## Diagnostics

### sampleRandomNumbers.unusable-parameters: parameters that describe no distribution draw nothing, with a warning naming them

**Statement.** Parameters that describe no distribution make the sampler draw nothing: each of its
`numSamples` values is a blank, `＿`, and the author is told, with a warning at the tag that names
the parameters and their values, or an info when they come from a value that can change
(DIAGNOSTICS-2.2). They are: for a gaussian, a `mean` that isn't a finite number, or a spread that
is negative or not finite (a negative `standardDeviation` is refused as written, not squared);
for a log-normal, the same of `logMean` and its spread; for a normal mixture, no `means`, a mean
that isn't finite, a list of spreads or of weights that is neither one value nor one per
component, a spread that is negative or not finite, or weights that are negative, not finite, all
0, or of a total too large for a number; for a hypergeometric, any of `numTotal`, `numSuccesses`
and `numDraws` not written, or not a population (more successes or draws than items); for a
binomial, a `numTrials` that isn't a whole number from 0, or a `probability` outside 0 to 1; for a
poisson, a `mean` that is negative or not finite. A resample draws nothing again, with the same
warning, and a reload restores it (DIAGNOSTICS-2.6).

```yaml case
name: a gaussian's or a log-normal's spread or center that describes no distribution
doenetML: |
    <p><sampleRandomNumbers type="gaussian" variance="-1" numSamples="2"/></p>
    <p><sampleRandomNumbers type="gaussian" standardDeviation="-2" numSamples="2"/></p>
    <p><sampleRandomNumbers type="gaussian" standardDeviation="Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers type="gaussian" mean="Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers type="logNormal" logVariance="-1" numSamples="2"/></p>
    <p><sampleRandomNumbers type="logNormal" logStandardDeviation="-2" numSamples="2"/></p>
    <p><sampleRandomNumbers type="logNormal" logVariance="Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers type="logNormal" logMean="Infinity" numSamples="2"/></p>
expect:
    shows: "＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿"
    diagnostics:
        - { level: warning, marks: '<sampleRandomNumbers type="gaussian" variance="-1" numSamples="2"/>', code: doenet-w0126 }
        - { level: warning, marks: '<sampleRandomNumbers type="gaussian" standardDeviation="-2" numSamples="2"/>', code: doenet-w0126 }
        - { level: warning, marks: '<sampleRandomNumbers type="gaussian" standardDeviation="Infinity" numSamples="2"/>', code: doenet-w0126 }
        - { level: warning, marks: '<sampleRandomNumbers type="gaussian" mean="Infinity" numSamples="2"/>', code: doenet-w0126 }
        - { level: warning, marks: '<sampleRandomNumbers type="logNormal" logVariance="-1" numSamples="2"/>', code: doenet-w0165 }
        - { level: warning, marks: '<sampleRandomNumbers type="logNormal" logStandardDeviation="-2" numSamples="2"/>', code: doenet-w0165 }
        - { level: warning, marks: '<sampleRandomNumbers type="logNormal" logVariance="Infinity" numSamples="2"/>', code: doenet-w0165 }
        - { level: warning, marks: '<sampleRandomNumbers type="logNormal" logMean="Infinity" numSamples="2"/>', code: doenet-w0165 }
expectedFailures:
    js:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: a normal mixture that describes no distribution
doenetML: |
    <p><sampleRandomNumbers type="normalMixture" numSamples="2"/></p>
    <p><sampleRandomNumbers type="normalMixture" means="0 Infinity" numSamples="2"/></p>
    <p><sampleRandomNumbers type="normalMixture" means="0 5" standardDeviations="1 2 3" numSamples="2"/></p>
    <p><sampleRandomNumbers type="normalMixture" means="0 5" weights="1 2 3" numSamples="2"/></p>
    <p><sampleRandomNumbers type="normalMixture" means="0 5" standardDeviations="1 -2" numSamples="2"/></p>
    <p><sampleRandomNumbers type="normalMixture" means="0 5" variances="1 -4" numSamples="2"/></p>
    <p><sampleRandomNumbers type="normalMixture" means="0 5" weights="0 0" numSamples="2"/></p>
    <p><sampleRandomNumbers type="normalMixture" means="0 5" weights="1 -1" numSamples="2"/></p>
    <p><sampleRandomNumbers type="normalMixture" means="0 5" weights="1e308 1e308" numSamples="2"/></p>
expect:
    shows: "＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿"
    diagnostics:
        - { level: warning, marks: '<sampleRandomNumbers type="normalMixture" numSamples="2"/>', code: doenet-w0166 }
        - { level: warning, marks: '<sampleRandomNumbers type="normalMixture" means="0 Infinity" numSamples="2"/>', code: doenet-w0166 }
        - { level: warning, marks: '<sampleRandomNumbers type="normalMixture" means="0 5" standardDeviations="1 2 3" numSamples="2"/>', code: doenet-w0166 }
        - { level: warning, marks: '<sampleRandomNumbers type="normalMixture" means="0 5" weights="1 2 3" numSamples="2"/>', code: doenet-w0166 }
        - { level: warning, marks: '<sampleRandomNumbers type="normalMixture" means="0 5" standardDeviations="1 -2" numSamples="2"/>', code: doenet-w0166 }
        - { level: warning, marks: '<sampleRandomNumbers type="normalMixture" means="0 5" variances="1 -4" numSamples="2"/>', code: doenet-w0166 }
        - { level: warning, marks: '<sampleRandomNumbers type="normalMixture" means="0 5" weights="0 0" numSamples="2"/>', code: doenet-w0166 }
        - { level: warning, marks: '<sampleRandomNumbers type="normalMixture" means="0 5" weights="1 -1" numSamples="2"/>', code: doenet-w0166 }
        - { level: warning, marks: '<sampleRandomNumbers type="normalMixture" means="0 5" weights="1e308 1e308" numSamples="2"/>', code: doenet-w0166 }
expectedFailures:
    js:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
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
    shows: "＿ ＿ ＿ ＿ ＿ ＿"
    diagnostics:
        - { level: warning, marks: '<sampleRandomNumbers type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4"/>', code: doenet-w0127 }
        - { level: warning, marks: '<sampleRandomNumbers type="hypergeometric"/>', code: doenet-w0127 }
        - { level: warning, marks: '<sampleRandomNumbers type="binomial" numTrials="6" probability="1.5"/>', code: doenet-w0129 }
        - { level: warning, marks: '<sampleRandomNumbers type="binomial" numTrials="-1" probability="0.5"/>', code: doenet-w0129 }
        - { level: warning, marks: '<sampleRandomNumbers type="poisson" mean="-1"/>', code: doenet-w0131 }
        - { level: warning, marks: '<sampleRandomNumbers type="poisson" mean="Infinity"/>', code: doenet-w0131 }
expectedFailures:
    js:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
```

```yaml case
principle: DIAGNOSTICS-2.6
name: a resample and a reload keep the warning, and still draw nothing
doenetML: |
    <p><sampleRandomNumbers name="s" type="binomial" numTrials="-1" probability="0.5" numSamples="3"/></p>
    <callAction name="again" target="$s" actionName="resample"/>
expect:
    shows: "＿, ＿, ＿"
    diagnostics:
        - { level: warning, marks: '<sampleRandomNumbers name="s" type="binomial" numTrials="-1" probability="0.5" numSamples="3"/>', code: doenet-w0129 }
steps:
    - do: click
      name: again
      expect:
          shows: "＿, ＿, ＿"
          diagnostics:
              - { level: warning, marks: '<sampleRandomNumbers name="s" type="binomial" numTrials="-1" probability="0.5" numSamples="3"/>', code: doenet-w0129 }
    - do: reload
      expect:
          shows: "＿, ＿, ＿"
          diagnostics:
              - { level: warning, marks: '<sampleRandomNumbers name="s" type="binomial" numTrials="-1" probability="0.5" numSamples="3"/>', code: doenet-w0129 }
expectedFailures:
    js:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
            - "after step 1 (click): shows"
            - "after step 2 (reload): shows"
    cells:
        ref: "#3011"
        reason: "resample is refused, with a warning, and each value shows NaN (#3074)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - "after step 2 (reload): shows"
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
as `sampleRandomNumbers.unusable-parameters` says: each value is a blank, with a warning at the
tag saying what to reduce. What counts is the draws made, not the size of the population: a
hypergeometric draws whichever of the items taken and the items left is fewer, so a population of
a billion with ten items taken is drawn. A `numTotal`, `numSuccesses`, `numDraws` or `numTrials`
past the whole numbers a number holds exactly (2^53 − 1, about nine quadrillion) is unusable too,
and one at that bound is drawn.

```yaml case
name: more than ten million draws for one value is refused
doenetML: |
    <p><sampleRandomNumbers type="binomial" numTrials="1000000000" probability="0.5" numSamples="2"/></p>
    <p><sampleRandomNumbers type="poisson" mean="1000000000" numSamples="2"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="1000000000" numSuccesses="1" numDraws="500000000" numSamples="2"/></p>
expect:
    shows: "＿, ＿ ＿, ＿ ＿, ＿"
    diagnostics:
        - { level: warning, marks: '<sampleRandomNumbers type="binomial" numTrials="1000000000" probability="0.5" numSamples="2"/>', code: doenet-w0130 }
        - { level: warning, marks: '<sampleRandomNumbers type="poisson" mean="1000000000" numSamples="2"/>', code: doenet-w0132 }
        - { level: warning, marks: '<sampleRandomNumbers type="hypergeometric" numTotal="1000000000" numSuccesses="1" numDraws="500000000" numSamples="2"/>', code: doenet-w0128 }
expectedFailures:
    js:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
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
    <p><sampleRandomNumbers type="hypergeometric" numTotal="1e16" numSuccesses="10" numDraws="5" numSamples="2"/></p>
    <p><sampleRandomNumbers type="binomial" numTrials="1e16" probability="0.5" numSamples="2"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="9007199254740993" numSuccesses="10" numDraws="10" numSamples="2"/></p>
    <p><sampleRandomNumbers type="hypergeometric" numTotal="1e308" numSuccesses="5e307" numDraws="10" numSamples="2"/></p>
    <p><sampleRandomNumbers name="c" type="hypergeometric" numTotal="9007199254740991" numSuccesses="4503599627370496" numDraws="10" numSamples="2"/></p>
expect:
    shows: "＿, ＿ ＿, ＿ ＿, ＿ ＿, ＿ «c»"
    references:
        - { ref: $c.mean, value: 5.000000000000001 }
    diagnostics:
        - { level: warning, marks: '<sampleRandomNumbers type="hypergeometric" numTotal="1e16" numSuccesses="10" numDraws="5" numSamples="2"/>', code: doenet-w0127 }
        - { level: warning, marks: '<sampleRandomNumbers type="binomial" numTrials="1e16" probability="0.5" numSamples="2"/>', code: doenet-w0129 }
        - { level: warning, marks: '<sampleRandomNumbers type="hypergeometric" numTotal="9007199254740993" numSuccesses="10" numDraws="10" numSamples="2"/>', code: doenet-w0127 }
        - { level: warning, marks: '<sampleRandomNumbers type="hypergeometric" numTotal="1e308" numSuccesses="5e307" numDraws="10" numSamples="2"/>', code: doenet-w0127 }
expectedFailures:
    js:
        ref: "#3074"
        reason: "each value shows NaN"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3917"
        reason: "a count of 1e16 or 1e308 draws nothing with no warning, and each value shows NaN (#3074)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<sampleRandomNumbers type=\"hypergeometric\" numTotal=\"1e16\"'
            - 'after the load: no warning at "<sampleRandomNumbers type=\"binomial\" numTrials=\"1e16\"'
            - 'after the load: no warning at "<sampleRandomNumbers type=\"hypergeometric\" numTotal=\"1e308\"'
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
    <p name="ok"><boolean><min>$h</min> >= 0 and <max>$h</max> <= 20 and <min>$b</min> >= 0 and <max>$b</max> <= 20 and <min>$p</min> >= 0 and <min>$t</min> >= 1 and <max>$t</max> <= 10</boolean> $h.numItems $b.numItems $p.numItems $t.numItems</p>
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
        - { name: ok, shows: "true 10 10 10 5" }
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
              - { name: ok, shows: "true 10 10 10 5" }
    - do: click
      name: rb
      expect:
          showsOf:
              - { name: ph, shows: "«h2»" }
              - { name: pb, shows: "«≠b»" }
              - { name: pb, shows: "«b2»" }
              - { name: pp, shows: "«p»" }
              - { name: pt, shows: "«t»" }
              - { name: ok, shows: "true 10 10 10 5" }
    - do: click
      name: rp
      expect:
          showsOf:
              - { name: ph, shows: "«h2»" }
              - { name: pb, shows: "«b2»" }
              - { name: pp, shows: "«≠p»" }
              - { name: pp, shows: "«p2»" }
              - { name: pt, shows: "«t»" }
              - { name: ok, shows: "true 10 10 10 5" }
    - do: click
      name: rt
      expect:
          showsOf:
              - { name: ph, shows: "«h2»" }
              - { name: pb, shows: "«b2»" }
              - { name: pp, shows: "«p2»" }
              - { name: pt, shows: "«≠t»" }
              - { name: pt, shows: "«t2»" }
              - { name: ok, shows: "true 10 10 10 5" }
    - do: reload
      expect:
          showsOf:
              - { name: ph, shows: "«h2»" }
              - { name: pb, shows: "«b2»" }
              - { name: pp, shows: "«p2»" }
              - { name: pt, shows: "«t2»" }
              - { name: ok, shows: "true 10 10 10 5" }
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
    <p name="ok"><boolean><min>$l</min> > 0</boolean> $g.numItems $l.numItems</p>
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
`numToSelect` that reads a reference stops the count of unique variants of a
`type="discreteUniform"`, whose values may repeat, so that selection has the info that some
variants may repeat (CHOICES-2.10); a continuous `type` has none.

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
    <p>$c.numItems $d.numItems <boolean>$c.numItems = $n and $d.numItems = $n</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "«c» «d» «k» «k» true"
    diagnostics:
        - level: info
          marks: <selectRandomNumbers name="d" type="discreteUniform" from="1" to="100" numToSelect="$n"/>
expectedFailures:
    js:
        ref: "#NEW-js-select-random-numbers-unique-variants-info"
        reason: "no unique-variants info at a selectRandomNumbers whose parameter reads a reference"
        fails:
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"d\" type=\"discreteUniform\" from=\"1\" to=\"100\" numToSelect=\"$n\"/>"'
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"d\" type=\"discreteUniform\" from=\"1\" to=\"100\" numToSelect=\"$n\"/>"'
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"d\" type=\"discreteUniform\" from=\"1\" to=\"100\" numToSelect=\"$n\"/>"'
    cells:
        ref: "#3004, #3222"
        reason: "a numToSelect from a reference is refused; no info that variants may repeat"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no info at "<selectRandomNumbers name=\"d\" type=\"discreteUniform\" from=\"1\" to=\"100\" numToSelect=\"$n\"/>"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectRandomNumbers name=\"c\"'
            - 'after the load (variant 1): unexpected error cells-banned at "<selectRandomNumbers name=\"d\"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no info at "<selectRandomNumbers name=\"d\" type=\"discreteUniform\" from=\"1\" to=\"100\" numToSelect=\"$n\"/>"'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectRandomNumbers name=\"c\"'
            - 'after the load (variant 2): unexpected error cells-banned at "<selectRandomNumbers name=\"d\"'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): no info at "<selectRandomNumbers name=\"d\" type=\"discreteUniform\" from=\"1\" to=\"100\" numToSelect=\"$n\"/>"'
            - 'after the load (variant 3): unexpected error cells-banned at "<selectRandomNumbers name=\"c\"'
            - 'after the load (variant 3): unexpected error cells-banned at "<selectRandomNumbers name=\"d\"'
```

### sampleRandomNumbers.select-no-resample: a `<selectRandomNumbers>` has no `resample` action

**Statement.** A `<selectRandomNumbers>` is a selection, made once (CHOICES-1.1), so it has no
`resample` action. A `<callAction actionName="resample">` whose target is one is a warning at the
`<callAction>`, and clicking it changes nothing; the rest of the document stays live, and the
other actions the same click triggers (the rest of a `<triggerSet>`, an action `triggerWith` it)
still run.

(No case yet: whether the warning is given at load or at the click differs between the cores, a
question with the maintainer on #3792.)
