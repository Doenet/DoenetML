# `<summaryStatistics>`

What a `<summaryStatistics>` makes: a table of statistics of its items, each of which is a property too. This
is a tag spec ([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a `<list>`'s
are, and a wrapper of several is one item it can't use, an error at load at the tag (LISTS-2.5); an item of
another value type, such as a `<text>`, converts as in a `<list>` with `type` written, with no error
(LISTS-2.5, LISTS-2.8).

A case checks the table with `renders`: `statistics`, its columns, each `[name, value]`, the value as it is
written there ([principles README](../principles/README.md)).

## The statistics

### summaryStatistics.values: `$s.mean`, `$s.count` and the rest are statistics of its items

**Statement.** Each statistic is a property, whether the table shows it or not: `mean`, `stdev`,
`variance`, `stderr`, `count`, `minimum`, `quartile1`, `median`, `quartile3`, `maximum`, `range` and `sum`. Each is a number, also of exact
values. The variance and the standard deviation are a sample's, so that one value has none:
`NaN` (variance.sample, standardDeviation.sample). `stderr` is the standard error of the mean, the
standard deviation over the square root of the count. The quartiles are the values a quarter
and three quarters of the way through the items in order, between two of them where they fall between
(`1 2 3 4 5 6` has `2.25` and `4.75`), and `range` is the maximum less the minimum.

```yaml case
name: the twelve statistics of numbers, written in any order
doenetML: <summaryStatistics name="s">4 1 6 3 5 2</summaryStatistics><p>$s.mean|$s.stdev|$s.variance|$s.stderr|$s.count|$s.minimum|$s.quartile1|$s.median|$s.quartile3|$s.maximum|$s.range|$s.sum</p>
expect:
    shows: "3.5|1.87|3.5|0.764|6|1|2.25|3.5|4.75|6|5|21"
    references:
        - { ref: $s.quartile1, value: 2.25 }
        - { ref: $s.count, value: 6 }
```

```yaml case
name: of an odd number of items, and of ones all the same
doenetML: <summaryStatistics name="s">9 1 5 3 7</summaryStatistics><summaryStatistics name="e">7 7 7</summaryStatistics><p>$s.quartile1 $s.median $s.quartile3|$e.mean $e.median $e.stdev $e.variance $e.stderr $e.range</p>
expect: { shows: "3 5 7|7 7 0 0 0 0" }
```

```yaml case
name: maths, a list, a tally and a number beside plain text are items, exact values as numbers
principle: LISTS-2.5
doenetML: <setup><list name="l">1/2 3/2</list><tally name="t">1 1 1 2 3 3</tally></setup><setup><summaryStatistics name="a">$l <number>4</number> 1+1</summaryStatistics><summaryStatistics name="b">$t</summaryStatistics><summaryStatistics name="m"><math>1+1</math><math>3^2</math></summaryStatistics></setup><p>$a.count $a.sum $a.median|$b.count $b.sum $b.minimum $b.maximum|$m.sum $m.maximum</p>
expect: { shows: "4 8 1.75|3 6 1 3|11 9" }
```

```yaml case
name: one value has no variance, standard deviation or standard error, and every other statistic
principle: variance.sample
doenetML: <summaryStatistics name="s">7</summaryStatistics><p>$s.variance $s.stdev $s.stderr|$s.count $s.mean $s.minimum $s.quartile1 $s.median $s.quartile3 $s.maximum $s.range $s.sum</p>
expect: { shows: "NaN NaN NaN|1 7 7 7 7 7 7 0 7" }
expectedFailures:
    js:
        ref: "#1862"
        reason: "each is 0"
        fails:
            - 'after the load: shows'
    cells:
        ref: "#1862"
        reason: "each is 0"
        fails:
            - 'after the load: shows'
```

```yaml case
name: the median of numbers near the largest there is, of the smallest there is, and of ones that differ past the twelfth digit
doenetML: |
    <setup><summaryStatistics name="b">1E308 1.5E308</summaryStatistics><summaryStatistics name="e">5E-324 5E-324</summaryStatistics><summaryStatistics name="c">1.0000000000003 1.0000000000001 1.0000000000002</summaryStatistics></setup>
    <p><boolean>$e.median > 0</boolean> <number>($c.median - 1) * 10^13</number></p>
expect:
    shows: "true 2"
    references: [{ ref: $b.median, value: 1.25e+308 }]
```

```yaml case
name: a group of several is one item, an error at the summaryStatistics
principle: LISTS-2.5
doenetML: <summaryStatistics><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></summaryStatistics><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics: [{ level: error, marks: <summaryStatistics><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></summaryStatistics> }]
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<summaryStatistics><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></summaryStatistics>"'
```

```yaml case
name: the statistics follow the items
doenetML: <mathInput name="n" prefill="3"/><mathInput name="m" prefill="5"/><summaryStatistics name="s" statisticsToDisplay="count mean"><sequence length="$n"/> $m 6</summaryStatistics><p name="p">$s.count $s.mean $s.maximum</p>
expect:
    showsOf: [{ name: p, shows: "5 3.4 6" }]
    renders: { s: { kind: summaryStatistics, statistics: [[mean, "3.4"], [count, "5"]] } }
    diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: $m }]
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          showsOf: [{ name: p, shows: "3 4 6" }]
          renders: { s: { statistics: [[mean, "4"], [count, "3"]] } }
    - { do: typeMath, name: m, value: "9", expect: { showsOf: [{ name: p, shows: "3 5.33 9" }] } }
expectedFailures:
    cells:
        ref: "#5981"
        reason: "no info at load at an item a reader can leave blank"
        fails:
            - 'after the load: no info at "$m"'
            - 'after step 1 (typeMath): no info at "$m"'
            - 'after step 2 (typeMath): no info at "$m"'
    js:
        ref: "#3949, #5981"
        reason: "no info at load where a reader could cause it; no info at load at an item a reader can leave blank"
        fails:
            - 'after the load: no info at "length=\"$n\""'
            - 'after the load: no info at "$m"'
            - 'after step 1 (typeMath): no info at "length=\"$n\""'
            - 'after step 1 (typeMath): no info at "$m"'
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
            - 'after step 2 (typeMath): no info at "$m"'
```

```yaml case
name: a hidden item counts, and an extend and a copy have the same items, with the statistics and digits written on them
principle: [LISTS-1.5, REFERENCES-2.4, COPIES-1.1]
doenetML: |
    <summaryStatistics name="s"><number hide>1</number> 2.25</summaryStatistics>
    <summaryStatistics name="e" extend="$s" statisticsToDisplay="sum"/><summaryStatistics name="c" copy="$s" statisticsToDisplay="count maximum" displayDigits="2"/>
    <p>$s.count $s.sum|$e.count $e.sum|$c.count $c.sum</p>
expect:
    shows: "2 3.25|2 3.25|2 3.3"
    renders:
        e: { kind: summaryStatistics, statistics: [[sum, "3.25"]] }
        c: { kind: summaryStatistics, statistics: [[count, "2"], [maximum, "2.3"]] }
```

### summaryStatistics.missing: an item that isn't a number is left out, and a summary of none is blank

**Statement.** An item with no numerical value, an infinite one and a blank are left out, as in a
box plot (chart.boxes): `count` is how many are left. There is a warning at each, or one at the
summaryStatistics for plain text (DIAGNOSTICS-2.1), and from a value that can change an info at the
value, at load (DIAGNOSTICS-2.9). With no numbers left, `count` and `sum` are `0`, as a `<sum>` of
nothing is, and the mean, the minimum and the like have no value: a blank where one is read
(VALUES-2.3), and an empty cell in the table. No items at all is a warning at the summaryStatistics
when the DoenetML shows it has none, and an info, at load, when a value that can change could leave
it none (DIAGNOSTICS-2.2, DIAGNOSTICS-2.9), as for a `<mean>` (mean.value).

```yaml case
name: items that aren't finite numbers are left out, with a warning at each, or one at the tag for text
doenetML: <summaryStatistics name="s" statisticsToDisplay="count sum">2 x 1/0 <math/> 4 1/2 <text>absent</text></summaryStatistics><p>$s.count|$s.sum|$s.maximum</p>
expect:
    shows: "3|6.5|4"
    renders: { s: { kind: summaryStatistics, statistics: [[count, "3"], [sum, "6.5"]] } }
    diagnostics:
        - { level: warning, marks: '<summaryStatistics name="s" statisticsToDisplay="count sum">2 x 1/0 <math/> 4 1/2 <text>absent</text></summaryStatistics>' }
        - { level: warning, marks: <math/> }
        - { level: warning, marks: <text>absent</text> }
expectedFailures:
    cells:
        ref: "#5981"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<summaryStatistics name=\"s\" statisticsToDisplay=\"count sum\">2 x 1/0 <math/> 4 1/2 <text>absent</text></summaryStatistics>"'
            - 'after the load: no warning at "<math/>"'
            - 'after the load: no warning at "<text>absent</text>"'
    js:
        ref: "#5981"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<summaryStatistics name=\"s\" statisticsToDisplay=\"count sum\">2 x 1/0 <math/> 4 1/2 <text>absent</text></summaryStatistics>"'
            - 'after the load: no warning at "<math/>"'
            - 'after the load: no warning at "<text>absent</text>"'
```

```yaml case
name: with no numbers, the count and the sum are 0 and the mean, the maximum and the like are blanks, their cells empty
principle: VALUES-2.3
doenetML: <summaryStatistics name="s" statisticsToDisplay="count mean maximum">x</summaryStatistics><p>$s.count|$s.mean|$s.median|$s.stdev|$s.range|$s.sum</p>
expect:
    shows: "0|＿|＿|＿|＿|0"
    renders: { s: { kind: summaryStatistics, statistics: [[mean, ""], [count, "0"], [maximum, ""]] } }
    diagnostics: [{ level: warning, marks: '<summaryStatistics name="s" statisticsToDisplay="count mean maximum">x</summaryStatistics>' }]
expectedFailures:
    cells:
        ref: "#5706, #5981"
        reason: "each is NaN; no warning, and the sum is NaN"
        fails:
            - 'after the load: shows'
            - 'after the load: renders s: statistics'
            - 'after the load: no warning at "<summaryStatistics name=\"s\" statisticsToDisplay=\"count mean maximum\">x</summaryStatistics>"'
    js:
        ref: "#5981"
        reason: "no warning, and the sum is a blank"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<summaryStatistics name=\"s\" statisticsToDisplay=\"count mean maximum\">x</summaryStatistics>"'
```

```yaml case
name: no items written is a warning
principle: DIAGNOSTICS-2.2
doenetML: <summaryStatistics name="s"/><p>$s.count</p>
expect:
    shows: "0"
    diagnostics: [{ level: warning, marks: <summaryStatistics name="s"/> }]
expectedFailures:
    js:
        ref: "#5235"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "<summaryStatistics name=\"s\"/>"'
    cells:
        ref: "#5235"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "<summaryStatistics name=\"s\"/>"'
```

```yaml case
name: items a reader can take away are an info at load, and with none the cells are empty
principle: DIAGNOSTICS-2.9
doenetML: <mathInput name="n" prefill="2"/><summaryStatistics name="s" statisticsToDisplay="count mean"><sequence length="$n"/></summaryStatistics><p name="p">$s.count $s.mean</p>
expect:
    showsOf: [{ name: p, shows: "2 1.5" }]
    diagnostics:
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: '<summaryStatistics name="s" statisticsToDisplay="count mean"><sequence length="$n"/></summaryStatistics>' }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect:
          showsOf: [{ name: p, shows: "0 ＿" }]
          renders: { s: { kind: summaryStatistics, statistics: [[mean, ""], [count, "0"]] } }
expectedFailures:
    js:
        ref: "#4235, #3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "length=\"$n\""'
            - 'after the load: no info at "<summaryStatistics name=\"s\" statisticsToDisplay=\"count mean\"><sequence length=\"$n\"/></summaryStatistics>"'
            - 'after step 1 (typeMath): no info at "length=\"$n\""'
            - 'after step 1 (typeMath): no info at "<summaryStatistics name=\"s\" statisticsToDisplay=\"count mean\"><sequence length=\"$n\"/></summaryStatistics>"'
    cells:
        ref: "#4235, #5706"
        reason: "the cell is ＿"
        fails:
            - 'after step 1 (typeMath): renders s: statistics: "mean ＿, count 0", expected "mean (empty), count 0"'
```

## The table

### summaryStatistics.shown: the table has the statistics `statisticsToDisplay` names, in one order

**Statement.** `statisticsToDisplay` is a list of statistics, by name, and of three names for several: `default`,
which it is when it isn't written, for `mean`, `stdev`, `count`, `minimum`, `quartile1`, `median`,
`quartile3` and `maximum`; `fiveNumberSummary` for `minimum`, `quartile1`, `median`, `quartile3` and `maximum`;
and `all`. The table has a column for each statistic named, once, in the order summaryStatistics.values lists them, whatever
the order written, and `$s.statisticsToDisplay` is the list of them. A name is read without case
(ATTRIBUTES-1.1). One that is none of these is an error at the attribute, and is left out; with none left, it
is read as not written (DIAGNOSTICS-2.8). So is `statisticsToDisplay=""`, which names none: an error too, as
`categories=""` is on a `<tally>` (tally.categories).

```yaml case
name: the statistics shown when nothing is written
doenetML: <summaryStatistics name="s">1 2 3 4 5 6</summaryStatistics><p>$s.statisticsToDisplay</p>
expect:
    shows: "mean, stdev, count, minimum, quartile1, median, quartile3, maximum"
    renders:
        s:
            kind: summaryStatistics
            statistics: [[mean, "3.5"], [stdev, "1.87"], [count, "6"], [minimum, "1"], [quartile1, "2.25"], [median, "3.5"], [quartile3, "4.75"], [maximum, "6"]]
```

```yaml case
name: the statistics named, in the order of the table, a name for several beside one
doenetML: |
    <setup><list name="l">1 2</list></setup>
    <summaryStatistics name="a" statisticsToDisplay="sum mean">$l</summaryStatistics>
    <summaryStatistics name="b" statisticsToDisplay="default sum mean">$l</summaryStatistics>
    <summaryStatistics name="c" statisticsToDisplay="fivenumbersummary MEAN">$l</summaryStatistics>
    <summaryStatistics name="d" statisticsToDisplay="all">$l</summaryStatistics>
    <summaryStatistics name="e" statisticsToDisplay="fiveNumberSummary">$l</summaryStatistics>
    <p>$a.statisticsToDisplay|$b.statisticsToDisplay|$c.statisticsToDisplay|$d.statisticsToDisplay|$e.statisticsToDisplay</p>
expect:
    shows: "mean, sum|mean, stdev, count, minimum, quartile1, median, quartile3, maximum, sum|mean, minimum, quartile1, median, quartile3, maximum|mean, stdev, variance, stderr, count, minimum, quartile1, median, quartile3, maximum, range, sum|minimum, quartile1, median, quartile3, maximum"
    renders:
        a: { kind: summaryStatistics, statistics: [[mean, "1.5"], [sum, "3"]] }
        c:
            kind: summaryStatistics
            statistics: [[mean, "1.5"], [minimum, "1"], [quartile1, "1.25"], [median, "1.5"], [quartile3, "1.75"], [maximum, "2"]]
        d:
            kind: summaryStatistics
            statistics: [[mean, "1.5"], [stdev, "0.707"], [variance, "0.5"], [stderr, "0.5"], [count, "2"], [minimum, "1"], [quartile1, "1.25"], [median, "1.5"], [quartile3, "1.75"], [maximum, "2"], [range, "1"], [sum, "3"]]
```

```yaml case
name: a name that is no statistic is an error at the attribute, the others shown, or the default ones
principle: DIAGNOSTICS-2.8
doenetML: |
    <summaryStatistics name="a" statisticsToDisplay="mean mode">1 2</summaryStatistics>
    <summaryStatistics name="b" statisticsToDisplay="mode">1 2</summaryStatistics>
    <summaryStatistics name="c" statisticsToDisplay="">1 2</summaryStatistics>
    <p name="p">$a.statisticsToDisplay|$b.statisticsToDisplay|$c.statisticsToDisplay</p>
expect:
    showsOf: [{ name: p, shows: "mean|mean, stdev, count, minimum, quartile1, median, quartile3, maximum|mean, stdev, count, minimum, quartile1, median, quartile3, maximum" }]
    diagnostics:
        - { level: error, marks: 'statisticsToDisplay="mean mode"' }
        - { level: error, marks: 'statisticsToDisplay="mode"' }
        - { level: error, marks: 'statisticsToDisplay=""' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "an info at the tag, none for an empty one, and the table is empty with none left"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "statisticsToDisplay=\"mean mode\""'
            - 'after the load: no error at "statisticsToDisplay=\"mode\""'
            - 'after the load: no error at "statisticsToDisplay=\"\""'
            - 'after the load: unexpected info doenet-i0021 at "<summaryStatistics name=\"a\" statisticsToDisplay=\"mean mode\">1 2</summaryStatistics>"'
            - 'after the load: unexpected info doenet-i0021 at "<summaryStatistics name=\"b\" statisticsToDisplay=\"mode\">1 2</summaryStatistics>"'
```

### summaryStatistics.digits: the settings of a number's digits are its statistics', but for the count

**Statement.** `displayDigits`, `displayDecimals`, `displaySmallAsZero`, `padZeros` and
`avoidScientificNotation` say how each statistic is written, in the table and where one is referenced, as
on a `<number>`. The statistic itself isn't rounded, and `count`, how many there are, is always written whole.

```yaml case
name: the statistics are rounded in the table and where they are read, their values kept
doenetML: <summaryStatistics name="s" statisticsToDisplay="mean sum" displayDigits="2">1.234 2.345</summaryStatistics><p>$s.mean|$s.sum|$s.range|<number>$s.mean+1</number></p>
expect:
    shows: "1.8|3.6|1.1|2.79"
    renders: { s: { kind: summaryStatistics, statistics: [[mean, "1.8"], [sum, "3.6"]] } }
    references: [{ ref: $s.mean, value: 1.7895 }]
```

```yaml case
name: decimals, padding, small numbers and scientific notation
doenetML: |
    <summaryStatistics name="a" statisticsToDisplay="mean sum" padZeros displayDecimals="3">1 2</summaryStatistics>
    <summaryStatistics name="b" statisticsToDisplay="mean" displayDecimals="4">1 2 2</summaryStatistics>
    <summaryStatistics name="c" statisticsToDisplay="mean" avoidScientificNotation>0.000000123</summaryStatistics>
    <summaryStatistics name="d" statisticsToDisplay="minimum maximum" displaySmallAsZero="1E-6">0.0000001 5</summaryStatistics>
    <p>$a.mean $b.mean $c.mean $d.minimum</p>
expect:
    shows: "1.500 1.6667 0.000000123 0"
    renders:
        a: { kind: summaryStatistics, statistics: [[mean, "1.500"], [sum, "3.000"]] }
        b: { kind: summaryStatistics, statistics: [[mean, "1.6667"]] }
        c: { kind: summaryStatistics, statistics: [[mean, "0.000000123"]] }
        d: { kind: summaryStatistics, statistics: [[minimum, "0"], [maximum, "5"]] }
```

```yaml case
name: a count is whole whatever the digits
doenetML: <summaryStatistics name="s" statisticsToDisplay="count" displayDigits="2"><sequence length="123"/></summaryStatistics><p>$s.count</p>
expect:
    shows: "123"
    renders: { s: { kind: summaryStatistics, statistics: [[count, "123"]] } }
expectedFailures:
    cells:
        ref: "#5706"
        reason: "the table rounds it"
        fails:
            - 'after the load: renders s: statistics: "count 120", expected "count 123"'
```
