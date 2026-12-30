# `<chart>`

What a `<chart>` does, with its part `<series>`: what its data is and how it follows what it is
made from, its series, its categories, its type, its settings and legend, what is saved, and its
warnings. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`chart.values`, and under it the cases that check it, run on the JavaScript core and the cells
core. A `<series>` is part of a chart, and is stated here.

What the principles and other specs state holds of a chart:

- it is named for a screen reader by its `<shortDescription>`, which follows the references in it,
  and one with none that isn't `decorative` is reported (DIAGNOSTICS-1.3, `shortDescription.names`,
  `shortDescription.text`, `shortDescription.decorative`);
- an `<xLabel>` and a `<yLabel>` are children of a graph or of a chart (`xLabel.outside-graph`,
  `yLabel.outside-graph`);
- a chart draws in a style's colors, style 1 unless one is written (INHERITANCE-1.5);
- a chart counts a series exactly when the series would be drawn if the chart were shown, so
  hiding the chart hides no data (LISTS-1.5);
- its `type` is a keyword, written as plain text (TYPES-2.5).

A chart is a picture, and the cases read what it draws with `renders` and `kind: chart`: its axes with
their numbers and names, its bars, points, lines, slices and boxes, the values printed, the legend, the
title, its colors, and what a screen reader says at each mark. They read a chart's properties in a
paragraph. How much room is left around the picture, and where in that room the title, the names
and the legend go, isn't stated, nor is what `shows` gives for the chart itself (open items).

## The data

### chart.values: a chart's data is its values, written, or by reference, which it follows

**Statement.** The values of a chart with no `<series>` are its children apart from those that say
what it is (a `<title>`, a `<shortDescription>`, a `<description>`, an `<xLabel>` and a
`<yLabel>`): numbers written as text, split at spaces (a fraction such as `1/2` is its value), a
`<number>` or a `<math>` child, and references to numbers or to lists of numbers, each entry of a
list one value. Several references with spaces between them are each one value, in the order
written. In a bar chart a value that isn't a number, or is infinite, draws no bar, with a warning
at that value, or at the chart for text; from a value that can change, it is an info at the value,
at load (DIAGNOSTICS-2.9).
`$c.values` is the values in order, and `$c.values[2]` the second (PROPERTIES-1.5). The values
follow what they are made from as it changes: a reference to a list whose entries change, or that
grows, gives the chart the new values.

```yaml case
name: a reference to a number list is the chart's data, its categories a reference to a text list
doenetML: |
    <list type="number" name="counts">3 5 2</list>
    <list type="text" name="kinds">apple pear plum</list>
    <chart name="c" type="bar" categories="$kinds" displayValues size="large" legendPosition="outsideBottom">
        <shortDescription>Fruit, <number>$counts[1]</number> apples</shortDescription>
        <yLabel>count</yLabel>
        $counts
    </chart>
    <p name="p">$c.values|$c.values[2]|$c.categories|$c.numSeries</p>
expect:
    showsOf: [{ name: p, shows: "3, 5, 2|5|apple, pear, plum|1" }]
    renders:
        c:
            kind: chart
            shortDescription: "Fruit, 3 apples"
            xNames: [apple, pear, plum]
            yLabel: count
            bars: [{ y: [0, 3] }, { y: [0, 5] }, { y: [0, 2] }]
```

```yaml case
name: single numbers side by side are the values, in the order written
doenetML: |
    <number name="a">4</number><number name="b">1</number><number name="d">7</number>
    <chart name="c" type="bar" categories="x y z">
        <shortDescription>Three counts</shortDescription>
        <yLabel>n</yLabel>
        $a $b $d
    </chart>
    <chart name="e" type="bar"><shortDescription>Written</shortDescription>1/2 3/4 <number>2</number> <math>5</math></chart>
    <p name="p">$c.values|$e.values</p>
expect:
    showsOf: [{ name: p, shows: "4, 1, 7|0.5, 0.75, 2, 5" }]
```

```yaml case
name: the values are read by an index, one past the last is an error, and a sum adds them
principle: [chart.values, PROPERTIES-1.5, DIAGNOSTICS-2.7]
doenetML: |
    <chart name="c" type="bar" categories="N S E W"><shortDescription>Four bars</shortDescription>41 63 18 78</chart>
    <p name="p">$c.values[1] $c.values[2] [$c.values[9]] <sum>$c.values</sum></p>
expect:
    showsOf: [{ name: p, shows: "41 63 [⟦⟧] 200" }]
    diagnostics: [{ level: error, marks: "$c.values[9]" }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "a literal index past a fixed end is a silent blank"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$c.values[9]"'
```

```yaml case
name: the values follow a number the reader enters
doenetML: |
    <mathInput name="mi" prefill="4"/>
    <chart name="c" type="bar"><shortDescription>Two bars, the first $mi</shortDescription>$mi 9</chart>
    <p name="p">$c.values</p>
expect:
    showsOf: [{ name: p, shows: "4, 9" }]
    renders:
        c: { shortDescription: "Two bars, the first 4" }
    diagnostics: [{ level: info, marks: "$mi" }]
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect:
          showsOf: [{ name: p, shows: "7, 9" }]
          renders:
              c: { shortDescription: "Two bars, the first 7" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$mi"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$mi"'
```

```yaml case
name: a bar value that isn't a number is a warning at it
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart type="bar"><shortDescription>S</shortDescription>4 <math>x</math> 9</chart>
expect: { diagnostics: [{ level: warning, marks: '<math>x</math>' }] }
expectedFailures:
    js:
        ref: "#5250"
        reason: "the warning is at the chart"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: unexpected warning doenet-w0144 at "<chart type=\"bar\"><shortDescription>S</shortDescription>4 <math>x</math> 9</chart>"'
    cells:
        ref: "#5250"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
```

```yaml case
name: a value from an input that may not be a number is an info at it at load, and text that isn't a number is a warning at the chart
principle: [DIAGNOSTICS-2.2, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="m" prefill="3"/>
    <chart name="c" type="bar"><shortDescription>S</shortDescription>4 $m</chart><p name="p">$c.values</p>
    <chart type="bar"><shortDescription>T</shortDescription>4 x</chart>
expect:
    showsOf: [{ name: p, shows: "4, 3" }]
    diagnostics:
        - { level: info, marks: '$m' }
        - { level: warning, marks: '<chart type="bar"><shortDescription>T</shortDescription>4 x</chart>' }
steps:
    - { do: typeMath, name: m, value: "x", expect: {} }
    - { do: typeMath, name: m, value: "5", expect: { showsOf: [{ name: p, shows: "4, 5" }] } }
expectedFailures:
    js:
        ref: "#3949, #5250"
        reason: "no info at the value at load, only one at the chart while it isn't a number"
        fails:
            - 'no info at "$m"'
            - 'after step 1 (typeMath): unexpected info doenet-w0144 at "<chart name=\"c\" type=\"bar\"><shortDescription>S</shortDescription>4 $m</chart>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$m"'
```

```yaml case
name: a value in a repeat's template that an input gives is one info at it, at load
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="a"/><repeat for="$a 1" valueName="v"><chart type="bar"><shortDescription>S</shortDescription>4 $v</chart></repeat>
expect:
    diagnostics:
        - { level: info, marks: '$v' }
steps:
    - { do: typeMath, name: a, value: "5", expect: {} }
expectedFailures:
    js:
        ref: "#3949, #5250"
        reason: "no info at the value at load, only one at the chart while it isn't a number"
        fails:
            - 'no info at "$v"'
            - 'after the load: unexpected info doenet-w0144 at "<chart type=\"bar\"><shortDescription>S</shortDescription>4 $v</chart>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$v"'
```

```yaml case
name: a title or an axis label put in a chart by a reference isn't one of its values
doenetML: |
    <setup><yLabel name="yl">people</yLabel><title name="tt">T</title></setup>
    <chart name="c" type="bar"><shortDescription>S</shortDescription>$yl 1 1</chart><p name="p">$c.values</p>
    <chart name="d" type="bar"><shortDescription>T</shortDescription>$tt 1 1</chart><p name="q">$d.values</p>
expect: { showsOf: [{ name: p, shows: "1, 1" }, { name: q, shows: "1, 1" }] }
expectedFailures:
    cells:
        ref: "#5325"
        reason: "the label and the title are counted as values"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

## Series

### chart.series: with `<series>` children, each series is a group of the data, and `numSeries` counts them

**Statement.** A chart with `<series>` children has as its data the values of its series, each
read as a chart with no series reads its children (chart.values), apart from its `<label>`, which
names it. `$s.values` is a series' values and `$s.label` its label's text; `$c.values` is every
value of the chart, series by series, and `$c.numSeries` the number of series. A chart written
with values and no series has one series holding them, so its `numSeries` is 1. A series with no
values is still a series: its values are empty, and it grows as what it is made from grows. A
series that is hidden, or inside something hidden between it and the chart, isn't a series of the
chart (LISTS-1.5): it isn't counted in `numSeries` or `values`, though it keeps its own `values`.
A chart's `hide` hides no series: its data stays what it is. Values written in a chart beside its
series aren't data: see chart.diagnostics.

```yaml case
name: references to single numbers side by side in each series
doenetML: |
    <number name="a">1</number><number name="b">2</number><number name="d">3</number>
    <chart name="c" type="bar" categories="x y z">
        <shortDescription>Two groups</shortDescription>
        <yLabel>n</yLabel>
        <series name="s1"><label>First</label>$a $b $d</series>
        <series name="s2"><label>Second</label>$d $b $a</series>
    </chart>
    <p name="p">$c.values|$c.numSeries|$s1.values|$s2.values[1]|$s1.label $s2.label</p>
expect:
    showsOf: [{ name: p, shows: "1, 2, 3, 3, 2, 1|2|1, 2, 3|3|First Second" }]
```

```yaml case
name: a series made from an empty math list grows by one value per click, and a reload keeps it
principle: chart.saving
doenetML: |
    <list type="math" name="ys"/>
    <updateValue name="add3" target="$ys" newValue="$ys, 3"><label>add 3</label></updateValue>
    <updateValue name="add5" target="$ys" newValue="$ys, 5"><label>add 5</label></updateValue>
    <chart name="c" type="line">
        <shortDescription>Growing</shortDescription>
        <xLabel>trial</xLabel><yLabel>value</yLabel>
        <series name="s"><label>Trials</label>$ys</series>
    </chart>
    <p name="p">$c.values|$c.numSeries|$s.values</p>
expect:
    showsOf: [{ name: p, shows: "|1|" }]
steps:
    - { do: click, name: add3, expect: { showsOf: [{ name: p, shows: "3|1|3" }] } }
    - { do: click, name: add5, expect: { showsOf: [{ name: p, shows: "3, 5|1|3, 5" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "3, 5|1|3, 5" }] } }
```

```yaml case
name: a hidden series isn't a series of the chart, and a hidden chart keeps its series
doenetML: |
    <chart name="c" type="bar">
        <shortDescription>One hidden</shortDescription>
        <series name="s1">1 2</series><series name="s2" hide>4 5</series><series name="s3"/>
    </chart>
    <chart name="d" type="bar" hide>
        <shortDescription>Hidden</shortDescription>
        <series>4 9</series><series>6 1</series>
    </chart>
    <chart name="b" type="bar" hide><shortDescription>B</shortDescription><series>4 9</series><series hide>6 1</series></chart>
    <chart name="h" type="bar"><series><label>first</label>4 9</series><series hide><label>second</label>6 1</series></chart>
    <p name="p">$c.numSeries|$c.values|$s2.values|$d.numSeries|$d.values</p>
    <p name="q">$b.values</p>
expect:
    showsOf: [{ name: p, shows: "2|1, 2|4, 5|2|4, 9, 6, 1" }, { name: q, shows: "4, 9" }]
    renders:
        c: { kind: chart, bars: [{ y: [0, 1] }, { y: [0, 2] }] }
        h: { kind: chart, bars: [{ y: [0, 4] }, { y: [0, 9] }], legend: { entries: [{ label: first }] }, spoken: ["1: 4", "2: 9"] }
```

```yaml case
name: a series in a hidden group isn't a series of the chart, with no warning
doenetML: |
    <chart name="c" type="bar"><shortDescription>A</shortDescription><series>4 9</series><group hide><series>6 1</series></group></chart>
    <chart name="d" type="bar" hide><shortDescription>B</shortDescription><series>4 9</series><group hide><series>6 1</series></group></chart>
    <p name="p">$c.values|$c.numSeries|$d.values|$d.numSeries</p>
expect:
    showsOf: [{ name: p, shows: "4, 9|1|4, 9|1" }]
```

## Categories

### chart.categories: `categories` names the chart's positions, which are numbered where it names none

**Statement.** `categories` names the chart's positions, in order: words written in it, split at
spaces, or a reference to a list of texts, which it follows. `$c.categories` is the name of each
position, and `$c.categories[2]` the second's (PROPERTIES-1.5). A reference to one text is one
category, whatever spaces the text holds. A chart with no `categories` has its positions numbered,
so its `categories` are `1`, `2`, and so on, one per value of its longest series; a box plot and a
histogram have none (chart.boxes, chart.bins).
Positions past the last name are numbered, and more names than positions are a warning at
`categories`, as the last ones name nothing (DIAGNOSTICS-2.1). A bar chart, and a scatter or a line chart whose series
have no `x`, writes each name under its position, exactly as the author wrote it; a pie names its
slices by them (chart.printed-values).

```yaml case
name: categories written as words, by reference, or none
doenetML: |
    <list type="text" name="kinds">apple pear plum</list>
    <chart name="c" type="bar" categories="$kinds"><shortDescription>A</shortDescription>3 5 2</chart>
    <chart name="d" type="bar" categories="North South"><shortDescription>B</shortDescription>3 5</chart>
    <chart name="e" type="line"><shortDescription>C</shortDescription>1 2</chart>
    <chart name="f" type="bar"><shortDescription>D</shortDescription><series>4 9 2</series><series>6</series></chart>
    <p name="p">$c.categories|$c.categories[2]|$d.categories|$e.categories|$f.categories</p>
expect:
    showsOf: [{ name: p, shows: "apple, pear, plum|pear|North, South|1, 2|1, 2, 3" }]
```

```yaml case
name: a reference to one text is one category, whatever spaces it holds
doenetML: |
    <textInput name="ti" prefill="x y"/><chart type="bar" name="c" categories="$ti"><shortDescription>S</shortDescription>1 2</chart><p name="p">$c.categories</p>
expect: { showsOf: [{ name: p, shows: "x y, 2" }] }
```

```yaml case
name: each name is under its position as written, and a position with none is numbered
doenetML: |
    <chart name="a" type="bar" categories="A">1 2</chart>
    <chart name="b" type="bar" categories="'a&amp;b' '&lt;i&gt;'"><shortDescription>Q &amp; A &lt;here&gt;</shortDescription>1 2</chart>
    <chart name="d" type="bar">4 7</chart>
expect:
    renders:
        a: { kind: chart, xNames: [A, "2"] }
        b: { kind: chart, shortDescription: "Q & A <here>", xNames: ["'a&b'", "'<i>'"], spoken: ["'a&b': 1", "'<i>': 2"] }
        d: { kind: chart, xNames: ["1", "2"], xNumbers: null }
```

```yaml case
name: more names than positions are a warning at categories
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart name="a" type="bar" categories="A B C D">1 2</chart>
    <chart name="b" type="pie" categories="E F G">1 1</chart>
expect:
    renders:
        a: { kind: chart, xNames: [A, B] }
        b: { kind: chart, legend: { entries: [{ label: E }, { label: F }] } }
    diagnostics: [{ level: warning, marks: 'categories="A B C D"' }, { level: warning, marks: 'categories="E F G"' }]
expectedFailures:
    js:
        ref: "#5585"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "categories=\"A B C D\""'
            - 'after the load: no warning at "categories=\"E F G\""'
    cells:
        ref: "#5585"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "categories=\"A B C D\""'
            - 'after the load: no warning at "categories=\"E F G\""'
```

## The type

### chart.type: `type` names the chart drawn; with none, the chart is an error

**Statement.** `type` names the chart drawn: `bar`, `line`, `scatter`, `pie`, `box` or `histogram`,
a keyword read in any letter case (ATTRIBUTES-1.1). `$c.type` is the type, in lower case. `type` is
written literally: a reference there is an error at the attribute, read as not written (TYPES-2.5).
To let a reader choose the kind of chart, write one for each case of a `<conditionalContent>`. A
chart can't be drawn without a `type`: one with none is an error at the chart, with an error box in
its place (DIAGNOSTICS-2.1). An extend of a chart has its source's type and data, and can't change
the type: a `type` on it is an error at the attribute, as on an extend of a list (REFERENCES-1.9). A
`copy` can. A `type` that names no chart is an error at the attribute, and one written empty a
warning there (DIAGNOSTICS-2.8): either is the one diagnostic, the chart draws nothing, and
`$c.type` is a blank (VALUES-2.3), while its data and the rest of its properties are what they would
be with a type.

```yaml case
name: the type is a keyword in any letter case
doenetML: |
    <chart name="c" type="Bar"><shortDescription>A</shortDescription>4</chart>
    <chart name="d" type="line"><shortDescription>B</shortDescription>4 5</chart>
    <p name="p">$c.type|$d.type</p>
expect:
    showsOf: [{ name: p, shows: "bar|line" }]
    renders: { c: { kind: chart, bars: [{}], lines: [] }, d: { kind: chart, bars: [], lines: [{}] } }
```

```yaml case
name: a chart with no type is an error at the chart, an error box in its place
doenetML: |
    <chart name="c" categories="A B"><shortDescription>S</shortDescription>4 9</chart>
    <p name="p">after</p>
expect:
    shows: ⟦⟧ after
    diagnostics:
        - { level: error, marks: '<chart name="c" categories="A B"><shortDescription>S</shortDescription>4 9</chart>' }
expectedFailures:
    js:
        ref: "#5235"
        reason: "nothing drawn, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<chart name=\"c\" categories=\"A B\"><shortDescription>S</shortDescription>4 9</chart>"'
            - 'after the load: unexpected warning doenet-w0146 at "<chart name=\"c\" categories=\"A B\"><shortDescription>S</shortDescription>4 9</chart>"'
    cells:
        ref: "#5235"
        reason: "nothing drawn, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<chart name=\"c\" categories=\"A B\"><shortDescription>S</shortDescription>4 9</chart>"'
            - 'after the load: unexpected warning doenet-w0146 at "<chart name=\"c\" categories=\"A B\"><shortDescription>S</shortDescription>4 9</chart>"'
```

```yaml case
name: an extend keeps its source's type and data
doenetML: |
    <chart name="c" type="bar"><shortDescription>A</shortDescription>4 5</chart>
    <chart extend="$c" name="copy"/>
    <p name="p">$copy.type|$copy.values</p>
expect:
    showsOf: [{ name: p, shows: "bar|4, 5" }]
    renders: { copy: { kind: chart, bars: [{ y: [0, 4] }, { y: [0, 5] }] } }
```

```yaml case
name: a type that names no chart is one error, at the attribute, and the chart keeps its data
doenetML: |
    <chart name="c" type="donut"><shortDescription>S</shortDescription>4</chart>
    <p name="p">[$c.type]|$c.values</p>
expect:
    showsOf: [{ name: p, shows: "[＿]|4" }]
    renders: { c: { kind: chart, drawn: false } }
    diagnostics:
        - { level: error, marks: 'type="donut"' }
expectedFailures:
    js:
        ref: "#5250"
        reason: "no error at the attribute: an info and a warning at the chart"
        fails:
            - 'after the load: no error at "type=\"donut\""'
            - 'after the load: unexpected info doenet-i0051 at "<chart name=\"c\" type=\"donut\"><shortDescription>S</shortDescription>4</chart>"'
            - 'after the load: unexpected warning doenet-w0146 at "<chart name=\"c\" type=\"donut\"><shortDescription>S</shortDescription>4</chart>"'
    cells:
        ref: "#4980, #5250"
        reason: "no error at the attribute: a warning at the chart, and the type is NaN"
        fails:
            - 'after the load: unexpected warning doenet-w0146 at "<chart name=\"c\" type=\"donut\"><shortDescription>S</shortDescription>4</chart>"'
```

```yaml case
name: a type on an extend of a chart is an error, and a copy takes another type
principle: REFERENCES-1.9
doenetML: |
    <chart name="c" type="bar"><shortDescription>A</shortDescription>4 5</chart>
    <chart extend="$c" type="line"/>
    <chart name="k" copy="$c" type="line"/><p name="p">$k.type|$k.values</p>
expect:
    showsOf: [{ name: p, shows: "line|4, 5" }]
    diagnostics: [{ level: error, marks: type="line" }]
expectedFailures:
    js:
        ref: "#5157"
        reason: "no error"
        fails:
            - 'after the load: no error at "type=\"line\""'
```

```yaml case
name: a type written empty is one warning, at type
principle: DIAGNOSTICS-2.8
doenetML: |
    <chart name="c" type=""><shortDescription>S</shortDescription>4 9</chart><p name="p">$c.type</p>
expect:
    showsOf: [{ name: p, shows: "＿" }]
    renders: { c: { kind: chart, drawn: false } }
    diagnostics: [{ level: warning, marks: 'type=""' }]
expectedFailures:
    js:
        ref: "#5250"
        reason: "an info and a warning at the chart, none at the attribute"
        fails:
            - 'after the load: no warning at "type=\"\""'
            - 'after the load: unexpected info doenet-i0051 at "<chart name=\"c\" type=\"\"><shortDescription>S</shortDescription>4 9</chart>"'
            - 'after the load: unexpected warning doenet-w0146 at "<chart name=\"c\" type=\"\"><shortDescription>S</shortDescription>4 9</chart>"'
    cells:
        ref: "#5250, #4980"
        reason: "a warning at the chart, not at the attribute, and the type is NaN"
        fails:
            - 'after the load: no warning at "type=\"\""'
            - 'after the load: unexpected warning doenet-w0146 at "<chart name=\"c\" type=\"\"><shortDescription>S</shortDescription>4 9</chart>"'
            - 'after the load: unexpected error cells-bad-keyword at "type=\"\""'
```

```yaml case
name: a chart for each case of a conditional lets a reader choose the kind, and a type written with a reference is an error
principle: TYPES-2.5
doenetML: |
    <booleanInput name="b"/><setup><text name="t">bar</text></setup>
    <conditionalContent name="cc"><case condition="$b"><chart name="k" type="line"><shortDescription>S</shortDescription>4 9</chart></case><else><chart name="k" type="bar"><shortDescription>S</shortDescription>4 9</chart></else></conditionalContent>
    <chart name="c" type="$t"><shortDescription>S</shortDescription>4 9</chart>
    <p name="p">$cc.k.type|$c.type|$c.values</p>
expect:
    showsOf: [{ name: p, shows: "bar|＿|4, 9" }]
    diagnostics:
        - { level: error, marks: 'type="$t"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "line|＿|4, 9" }] } }
expectedFailures:
    js:
        ref: "#5251"
        reason: "a reference in type is taken"
        fails:
            - "after the load: p shows"
            - "after step 1 (setBoolean): p shows"
            - 'no error at "type=\"$t\""'
    cells:
        ref: "#4980"
        reason: "a chart whose type is in error has no values"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (setBoolean): p shows'
            - 'after the load: no error at "type=\"$t\""'
            - 'after step 1 (setBoolean): no error at "type=\"$t\""'
```

## The drawing

### chart.bars: a bar chart draws a bar for each value, standing on 0 over its position

**Statement.** A bar chart draws each value as a bar over the value's position on the horizontal
axis, the first over 1, the second over 2, and so on. The bar stands on 0 and is as tall as its
value; a negative one hangs from 0. It is as wide as `barWidth`, a fraction of the distance from one
position to the next, 0.8 unless written. The horizontal axis runs from 0 to one past the last
position, so the gap before the first bar and the gap after the last are the same at any width. The
position of a value with no bar (chart.values) stays, empty, with its name under it. A bar chart with
no values has its axes and no bars.

```yaml case
name: a bar for each value over its position, a negative one hanging from 0, at the width written
doenetML: |
    <chart name="a" type="bar">41 63 18 78</chart>
    <chart name="b" type="bar" barWidth="0.5">5 -3</chart>
    <chart name="d" type="bar" barWidth="1"><number>1</number><math>7</math><number>3</number></chart>
expect:
    renders:
        a:
            kind: chart
            xRange: [0, 5]
            bars:
                - { x: [0.6, 1.4], y: [0, 41] }
                - { x: [1.6, 2.4], y: [0, 63] }
                - { x: [2.6, 3.4], y: [0, 18] }
                - { x: [3.6, 4.4], y: [0, 78] }
        b: { kind: chart, xRange: [0, 3], bars: [{ x: [0.75, 1.25], y: [0, 5] }, { x: [1.75, 2.25], y: [-3, 0] }] }
        d: { kind: chart, xRange: [0, 4], bars: [{ x: [0.5, 1.5], y: [0, 1] }, { x: [1.5, 2.5], y: [0, 7] }, { x: [2.5, 3.5], y: [0, 3] }] }
```

```yaml case
name: a value that isn't a number leaves its position empty, under its name
principle: [chart.values, chart.categories, DIAGNOSTICS-2.1]
doenetML: |
    <chart name="c" type="bar" categories="North South East">4 <math>x</math> 2</chart>
    <chart name="d" type="bar">4 <math>1/0</math> 2</chart>
expect:
    renders:
        c: { kind: chart, xRange: [0, 4], xNames: [North, South, East], bars: [{ x: [0.6, 1.4], y: [0, 4] }, { x: [2.6, 3.4], y: [0, 2] }] }
        d: { kind: chart, xNames: ["1", "2", "3"], yRange: [0, 5], bars: [{ x: [0.6, 1.4], y: [0, 4] }, { x: [2.6, 3.4], y: [0, 2] }] }
    diagnostics: [{ level: warning, marks: "<math>x</math>" }, { level: warning, marks: "<math>1/0</math>" }]
expectedFailures:
    js:
        ref: "#5250"
        reason: "the warnings are at the charts"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "<math>1/0</math>"'
            - 'after the load: unexpected warning doenet-w0144 at "<chart name=\"c\" type=\"bar\" categories=\"North South East\">4 <math>x</math> 2</chart>"'
            - 'after the load: unexpected warning doenet-w0144 at "<chart name=\"d\" type=\"bar\">4 <math>1/0</math> 2</chart>"'
    cells:
        ref: "#5250"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "<math>1/0</math>"'
```

```yaml case
name: a bar chart with no values has its axes and no bars
doenetML: <chart name="c" type="bar"/>
expect: { renders: { c: { kind: chart, drawn: true, xRange: [0, 1], yRange: [0, 1], bars: [] } } }
```

```yaml case
name: a value that changes changes its bar, and the axis it is measured on
principle: chart.axes
doenetML: |
    <number name="n">4</number><updateValue name="b" target="$n" newValue="$n+20"/>
    <chart name="c" type="bar">$n 9</chart>
expect:
    renders: { c: { kind: chart, yRange: [0, 10], bars: [{ y: [0, 4] }, { y: [0, 9] }] } }
steps:
    - { do: click, name: b, expect: { renders: { c: { kind: chart, yRange: [0, 25], bars: [{ y: [0, 24] }, { y: [0, 9] }] } } } }
```

### chart.layout: the bars of several series stand side by side, or stacked with `layout="stacked"`

**Statement.** A bar chart of several series has a bar of each over each position. With `layout`
`grouped`, the default, they stand side by side in the order of the series, sharing the width one
bar would have. With `stacked`, each has the whole width: the positive values are stacked up from 0
in the order of the series, and the negative ones down from it. A series with fewer values than
another has none at the later positions. A chart of one series is drawn the same either way.

```yaml case
name: two series side by side, the shorter one with no bar at the last position
doenetML: |
    <chart name="c" type="bar"><series>4 9 2</series><series>6 5</series></chart>
expect:
    renders:
        c:
            kind: chart
            xRange: [0, 4]
            yRange: [0, 10]
            bars:
                - { x: [0.6, 1], y: [0, 4] }
                - { x: [1.6, 2], y: [0, 9] }
                - { x: [2.6, 3], y: [0, 2] }
                - { x: [1, 1.4], y: [0, 6] }
                - { x: [2, 2.4], y: [0, 5] }
```

```yaml case
name: stacked, the positive values rise from 0 and the negative ones hang from it, and the axis holds the totals
principle: chart.axes
doenetML: |
    <chart name="c" type="bar" layout="stacked"><series>4 9</series><series>-3 2</series><series>1 -2</series></chart>
    <chart name="f" type="bar" layout="stacked"><series>0.1</series><series>0.2</series><series>0.3</series></chart>
    <chart name="one" type="bar" layout="stacked">4 9</chart>
expect:
    renders:
        c:
            kind: chart
            yRange: [-5, 15]
            bars:
                - { x: [0.6, 1.4], y: [0, 4] }
                - { x: [1.6, 2.4], y: [0, 9] }
                - { x: [0.6, 1.4], y: [-3, 0] }
                - { x: [1.6, 2.4], y: [9, 11] }
                - { x: [0.6, 1.4], y: [4, 5] }
                - { x: [1.6, 2.4], y: [-2, 0] }
        f: { kind: chart, bars: [{ y: [0, 0.1] }, { y: [0.1, 0.3] }, { y: [0.3, 0.6] }] }
        one: { kind: chart, bars: [{ x: [0.6, 1.4], y: [0, 4] }, { x: [1.6, 2.4], y: [0, 9] }] }
```

### chart.points: a scatter and a line chart draw a point for each value, at its `x` or over its position

**Statement.** A `scatter` chart draws each value as a point, and a `line` chart draws a line through
the points of each series, in the order written, whatever their `x`. A line chart draws the points
too, unless `markers` is false. Where a series has an `x`, a list of numbers, each value is drawn at
the number beside it, and the horizontal axis is numbered; where none has, each is drawn over its
position, under its name, as a bar is (chart.categories). One series with an `x` numbers the axis
for all of them, and one with no `x` then has no points.

A point needs both numbers: a value with no `x`, an `x` with no value, and a value that isn't a
number draw nothing, with a warning at what isn't drawn: the value, the `x`, or, for a value written
as text, the tag it is in (DIAGNOSTICS-2.1). An entry of `x` that isn't a number is an error at the `x`
(DIAGNOSTICS-2.8), and the value beside it isn't drawn; the others are drawn at theirs.

```yaml case
name: a scatter chart's points are at their x, on a numbered axis, and a line goes through them in the order written
doenetML: |
    <chart name="s" type="scatter"><series x="1 2 3">4 9 2</series></chart>
    <chart name="l" type="line"><series x="3 1 2">4 9 2</series></chart>
expect:
    renders:
        s:
            kind: chart
            xRange: [0, 4]
            xNumbers: [0, 1, 2, 3, 4]
            xNames: null
            points: [{ at: [1, 4] }, { at: [2, 9] }, { at: [3, 2] }]
            lines: []
        l:
            kind: chart
            points: [{ at: [3, 4] }, { at: [1, 9] }, { at: [2, 2] }]
            lines: [{ through: [[3, 4], [1, 9], [2, 2]] }]
```

```yaml case
name: with no x, the points are over their positions, under their names
principle: [chart.categories, chart.spoken]
doenetML: |
    <chart name="s" type="scatter" categories="A B C">4 9 2</chart>
    <chart name="l" type="line" categories="A B">4 9 2</chart>
expect:
    renders:
        s: { kind: chart, xRange: [0, 4], xNumbers: null, xNames: [A, B, C], points: [{ at: [1, 4] }, { at: [2, 9] }, { at: [3, 2] }], spoken: ["A: 4", "B: 9", "C: 2"] }
        l: { kind: chart, xRange: [0, 4], xNumbers: null, xNames: [A, B, "3"], lines: [{ through: [[1, 4], [2, 9], [3, 2]] }] }
```

```yaml case
name: a line chart with markers false draws its line alone
doenetML: |
    <chart name="l" type="line" markers="false"><series x="1 2 3">4 9 2</series></chart>
expect: { renders: { l: { kind: chart, points: [], lines: [{ through: [[1, 4], [2, 9], [3, 2]] }] } } }
```

```yaml case
name: an x with no value, a value with no x, and one that isn't a number aren't drawn, each a warning at it
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart name="a" type="scatter"><series x="1 2 3">4 9</series></chart>
    <chart name="b" type="scatter"><series x="1 2"><number>4</number><number>9</number><number>7</number></series></chart>
    <chart name="d" type="scatter"><series x="1 2 5">4 9 2</series></chart>
    <chart name="e" type="scatter"><series x="3 4">4 9 2</series></chart>
    <chart name="f" type="line"><series x="1 2 4">4 <math>q</math> 7</series></chart>
expect:
    renders:
        a: { kind: chart, points: [{ at: [1, 4] }, { at: [2, 9] }] }
        b: { kind: chart, points: [{ at: [1, 4] }, { at: [2, 9] }] }
        d: { kind: chart, points: [{ at: [1, 4] }, { at: [2, 9] }, { at: [5, 2] }] }
        e: { kind: chart, points: [{ at: [3, 4] }, { at: [4, 9] }] }
        f: { kind: chart, points: [{ at: [1, 4] }, { at: [4, 7] }] }
    diagnostics:
        - { level: warning, marks: 'x="1 2 3"' }
        - { level: warning, marks: "<number>7</number>" }
        - { level: warning, marks: '<series x="3 4">4 9 2</series>' }
        - { level: warning, marks: "<math>q</math>" }
expectedFailures:
    js:
        ref: "#5581"
        reason: "one warning, at the chart"
        fails:
            - 'after the load: no warning at "x=\"1 2 3\""'
            - 'after the load: no warning at "<number>7</number>"'
            - 'after the load: unexpected warning doenet-w0148 at "<chart name=\"a\" type=\"scatter\"><series x=\"1 2 3\">4 9</series></chart>"'
            - 'after the load: unexpected warning doenet-w0148 at "<chart name=\"b\" type=\"scatter\"><series x=\"1 2\"><number>4</number><number>9</number><number>7</number></series></chart>"'
            - 'after the load: no warning at "<series x=\"3 4\">4 9 2</series>"'
            - 'after the load: no warning at "<math>q</math>"'
            - 'after the load: unexpected warning doenet-w0148 at "<chart name=\"e\" type=\"scatter\"><series x=\"3 4\">4 9 2</series></chart>"'
            - 'after the load: unexpected warning doenet-w0148 at "<chart name=\"f\" type=\"line\"><series x=\"1 2 4\">4 <math>q</math> 7</series></chart>"'
    cells:
        ref: "#5581"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "x=\"1 2 3\""'
            - 'after the load: no warning at "<number>7</number>"'
            - 'after the load: no warning at "<series x=\"3 4\">4 9 2</series>"'
            - 'after the load: no warning at "<math>q</math>"'
```

```yaml case
name: an x with an entry that isn't a number is one error, at the x, and the points at its numbers are drawn
principle: DIAGNOSTICS-2.8
doenetML: |
    <chart name="c" type="scatter"><series x="1 a 3">4 9 2</series></chart>
expect:
    renders: { c: { kind: chart, points: [{ at: [1, 4] }, { at: [3, 2] }] } }
    diagnostics: [{ level: error, marks: 'x="1 a 3"' }]
expectedFailures:
    js:
        ref: "#5582"
        reason: "a warning at the chart"
        fails:
            - 'after the load: no error at "x=\"1 a 3\""'
            - 'after the load: unexpected warning doenet-w0148 at "<chart name=\"c\" type=\"scatter\"><series x=\"1 a 3\">4 9 2</series></chart>"'
    cells:
        ref: "#5582"
        reason: "no error"
        fails:
            - 'after the load: no error at "x=\"1 a 3\""'
```

```yaml case
name: beside a series with an x, a series with none has no points and no legend entry, with a warning at it
principle: [chart.legend, DIAGNOSTICS-2.1]
doenetML: |
    <chart name="c" type="line"><series x="1 2 3"><label>measured</label>4 9 2</series><series><label>placed</label>5 6 7</series></chart>
expect:
    renders:
        c:
            kind: chart
            xNumbers: [0, 1, 2, 3, 4]
            xNames: null
            points: [{ at: [1, 4] }, { at: [2, 9] }, { at: [3, 2] }]
            lines: [{}]
            legend: { entries: [{ swatch: line, label: measured }] }
    diagnostics: [{ level: warning, marks: "<series><label>placed</label>5 6 7</series>" }]
expectedFailures:
    js:
        ref: "#5581"
        reason: "the warning is at the chart"
        fails:
            - 'after the load: no warning at "<series><label>placed</label>5 6 7</series>"'
            - 'after the load: unexpected warning doenet-w0148 at "<chart name=\"c\" type=\"line\"><series x=\"1 2 3\"><label>measured</label>4 9 2</series><series><label>placed</label>5 6 7</series></chart>"'
    cells:
        ref: "#5581"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<series><label>placed</label>5 6 7</series>"'
```

```yaml case
name: an x on a series of a bar chart or a pie does nothing, a warning at it
principle: DIAGNOSTICS-2.8
doenetML: |
    <chart name="b" type="bar"><series x="5 6">4 9</series></chart>
    <chart name="p" type="pie"><series x="7 8">4 9</series></chart>
expect:
    renders:
        b: { kind: chart, xNames: ["1", "2"], bars: [{ x: [0.6, 1.4], y: [0, 4] }, { x: [1.6, 2.4], y: [0, 9] }] }
    diagnostics: [{ level: warning, marks: 'x="5 6"' }, { level: warning, marks: 'x="7 8"' }]
expectedFailures:
    js:
        ref: "#5583"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "x=\"5 6\""'
            - 'after the load: no warning at "x=\"7 8\""'
    cells:
        ref: "#5583"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "x=\"5 6\""'
            - 'after the load: no warning at "x=\"7 8\""'
```

### chart.axes: an axis runs between round numbers around the data, or to the bounds written

**Statement.** The vertical axis of a bar, a scatter and a line chart, and the horizontal one where
it is numbered (chart.points), is numbered at the multiples of a round step, 1, 2 or 5 times a
power of ten: the smallest that cuts the axis into at most five parts, and a whole one where all the
data along the axis, and its bounds, are whole. A scatter's and a line's axis ends at the first
round numbers past the data on both sides, multiples of such a step, so no point is on its edge, and
values all the same are in the middle of it; it holds 0 only where the data brings it there. A bar
chart's axis ends past its bars in the same way, but always holds 0: with no negative value it
starts there, and with no positive one it ends one step above it.

`yMin`, `yMax`, `xMin` and `xMax` written are where the axis starts and ends instead. Its numbers are
still multiples of the step. One bound written at or past the end the axis would have is kept, and the
other end follows it, to where a scatter's axis ends for values that are all at that bound: `yMin="6"`
over a bar of 4 gives an axis from 6 to 7. What lies past a bound isn't drawn: a bar and a line are cut off there,
though a bar is still measured from 0; a point past it is left out whole, and one inside it is drawn
whole, however near the edge. A value of a bar, a scatter or a line chart whose bar or point lies wholly past a bound the DoenetML
fixes isn't seen: an info at it, or at the tag it is in for text, as for a value outside a histogram's
cut points (chart.bins). For a value a reader can take past the bound, it is there at load, whatever
the value is then (DIAGNOSTICS-2.9). An outlier (chart.boxes) wholly past a bound has one too, at it, or at the tag it is in for text. So have a box with
its whiskers and a histogram's bar that holds values (chart.bins). Each of these is of several values, so its one
info is at the tag that holds them, the series or, with none, the chart, whether they are written as text or as
tags (decided on #3250); several bars past the bound are one info there (DIAGNOSTICS-2.4). What is only cut off has none. Where a reader could set a bound so that a value
is left out, there is one info at the bound's attribute, at load, and none at the values.

A bound that isn't a number, or is infinite, is an error at it, read as not written (DIAGNOSTICS-2.8).
Two bounds that are reversed or equal are an error at the chart, as neither alone is wrong, and the
chart is drawn as if neither were written. A graph differs: it draws reversed bounds as a reversed
axis (graph.crossed-bounds), which a chart can't.

`$c.yMin`, `$c.yMax`, `$c.xMin` and `$c.xMax` are the numbers the axis runs between, written or not
(PROPERTIES-2.1), and blanks for an axis with no numbers: the horizontal one of a chart whose
positions have names, and both of a pie (VALUES-2.3).

```yaml case
name: a bar chart's axis holds 0, and ends at a round number past the tallest bar
doenetML: |
    <chart name="a" type="bar">41 63 18 78</chart>
    <chart name="b" type="bar">80</chart>
    <chart name="d" type="bar">5 -3</chart>
    <chart name="e" type="bar">-5 -3</chart>
    <chart name="f" type="bar">0.35 0.42 0.28</chart>
    <chart name="g" type="bar">0.0001 0.0002</chart>
    <chart name="h" type="bar">503 1064</chart>
    <chart name="z" type="bar">0 0</chart>
expect:
    renders:
        a: { kind: chart, yRange: [0, 80], yNumbers: [0, 20, 40, 60, 80] }
        b: { kind: chart, yRange: [0, 100], yNumbers: [0, 20, 40, 60, 80, 100] }
        d: { kind: chart, yRange: [-4, 6], yNumbers: [-4, -2, 0, 2, 4, 6] }
        e: { kind: chart, yRange: [-6, 2], yNumbers: [-6, -4, -2, 0, 2] }
        f: { kind: chart, yRange: [0, 0.5], yNumbers: [0, 0.1, 0.2, 0.3, 0.4, 0.5] }
        g: { kind: chart, yRange: [0, 0.00025], yNumbers: [0, 0.00005, 0.0001, 0.00015, 0.0002, 0.00025] }
        h: { kind: chart, yRange: [0, 1500], yNumbers: [0, 500, 1000, 1500] }
        z: { kind: chart, yRange: [0, 1], bars: [{ y: [0, 0] }, { y: [0, 0] }] }
```

```yaml case
name: a bound written is where the axis ends, its numbers still multiples of a round step
doenetML: |
    <chart name="a" type="bar" yMax="100">41 63</chart>
    <chart name="b" type="bar" yMin="10" yMax="95">50</chart>
    <chart name="d" type="bar" yMin="0" yMax="1000">1</chart>
    <chart name="e" type="bar" yMin="0.1" yMax="0.9">1</chart>
    <chart name="f" type="scatter" xMin="-5" xMax="15"><series x="1 2 3">4 9 2</series></chart>
expect:
    renders:
        a: { kind: chart, yRange: [0, 100], yNumbers: [0, 20, 40, 60, 80, 100] }
        b: { kind: chart, yRange: [10, 95], yNumbers: [20, 40, 60, 80] }
        d: { kind: chart, yRange: [0, 1000], yNumbers: [0, 200, 400, 600, 800, 1000] }
        e: { kind: chart, yRange: [0.1, 0.9], yNumbers: [0.2, 0.4, 0.6, 0.8] }
        f: { kind: chart, xRange: [-5, 15], xNumbers: [-5, 0, 5, 10, 15], yRange: [0, 10] }
```

```yaml case
name: bars are cut off at a bound, still measured from 0, and one that ends before it isn't seen
doenetML: |
    <chart name="c" type="bar" yMin="5" yMax="8">4 9 2 7</chart>
    <chart name="d" type="bar" yMin="5">4 9 2</chart>
expect:
    renders:
        c: { kind: chart, yRange: [5, 8], xNames: ["1", "2", "3", "4"], bars: [{ x: [1.6, 2.4], y: [5, 8] }, { x: [3.6, 4.4], y: [5, 7] }] }
        d: { kind: chart, yRange: [5, 10], bars: [{ x: [1.6, 2.4], y: [5, 9] }] }
    diagnostics:
        - { level: info, marks: '<chart name="c" type="bar" yMin="5" yMax="8">4 9 2 7</chart>' }
        - { level: info, marks: '<chart name="d" type="bar" yMin="5">4 9 2</chart>' }
expectedFailures:
    js:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<chart name=\"c\" type=\"bar\" yMin=\"5\" yMax=\"8\">4 9 2 7</chart>"'
            - 'after the load: no info at "<chart name=\"d\" type=\"bar\" yMin=\"5\">4 9 2</chart>"'
    cells:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<chart name=\"c\" type=\"bar\" yMin=\"5\" yMax=\"8\">4 9 2 7</chart>"'
            - 'after the load: no info at "<chart name=\"d\" type=\"bar\" yMin=\"5\">4 9 2</chart>"'
```

```yaml case
name: a point past a bound isn't drawn, nor its value, nor said, and the line through it is drawn
principle: [chart.points, chart.printed-values, chart.spoken]
doenetML: |
    <chart name="s" type="scatter" yMax="5" displayValues><series x="1 2 3">4 99 2</series></chart>
    <chart name="l" type="line" yMax="5"><series x="1 2 3">4 99 2</series></chart>
expect:
    renders:
        s: { kind: chart, yRange: [0, 5], points: [{ at: [1, 4] }, { at: [3, 2] }], printed: [{ text: "4", at: [1, 4] }, { text: "2", at: [3, 2] }], spoken: ["1, 4", "3, 2"] }
        l: { kind: chart, points: [{ at: [1, 4] }, { at: [3, 2] }], lines: [{ through: [[1, 4], [2, 99], [3, 2]] }] }
    diagnostics:
        - { level: info, marks: '<series x="1 2 3">4 99 2</series>' }
        - { level: info, marks: '<series x="1 2 3">4 99 2</series>' }
expectedFailures:
    js:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<series x=\"1 2 3\">4 99 2</series>"'
            - 'after the load: no info at "<series x=\"1 2 3\">4 99 2</series>"'
    cells:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<series x=\"1 2 3\">4 99 2</series>"'
            - 'after the load: no info at "<series x=\"1 2 3\">4 99 2</series>"'
```

```yaml case
name: a scatter's axes needn't hold 0, and values all the same are in the middle of the axis
doenetML: |
    <chart name="a" type="scatter"><series x="100 101 102">50 52 51</series></chart>
    <chart name="b" type="scatter"><series x="1 2">7 7</series></chart>
    <chart name="d" type="scatter"><series x="-1 -2 -3">-4 -9 -2</series></chart>
    <chart name="e" type="scatter"><series x="1e20 1e20">1e20 1e20</series></chart>
expect:
    renders:
        a: { kind: chart, xRange: [99, 103], yRange: [49, 53], xNumbers: [99, 100, 101, 102, 103], yNumbers: [49, 50, 51, 52, 53] }
        b: { kind: chart, xRange: [0, 3], yRange: [6, 8], yNumbers: [6, 7, 8] }
        d: { kind: chart, xRange: [-4, 0], yRange: [-10, 0] }
        e: { kind: chart, points: [{ at: [1e20, 1e20] }, { at: [1e20, 1e20] }] }
```

```yaml case
name: a bar whose value is a rounding error past a number of the axis is still below its top
doenetML: <chart name="c" type="bar"><number>0.1+0.2</number></chart>
expect: { renders: { c: { kind: chart, yRange: [0, 0.4], bars: [{ y: [0, 0.3] }] } } }
```

```yaml case
name: the largest numbers, and the smallest, are drawn
doenetML: |
    <chart name="a" type="bar">1e308</chart>
    <chart name="s" type="bar" layout="stacked"><series>1e308</series><series>1e308</series><series>5</series></chart>
    <chart name="u" type="bar" layout="stacked" displayValues><series>1e300</series><series>1.7976931348623157e308</series></chart>
    <chart name="b" type="bar">5e-324</chart>
    <chart name="r" type="bar" aspectRatio="5e-324">4</chart>
    <chart name="t" type="scatter"><series x="1 2">1.7976931348623157e308 1.7976931348623157e308</series></chart>
    <chart name="v" type="scatter" legendPosition="outsideBottom"><title>T</title><series x="1e308 1.7e308"><label>s</label>4 9</series></chart>
expect:
    renders:
        a: { kind: chart, yRange: [0, 1.5e+308], bars: [{ y: [0, 1e+308] }] }
        s: { kind: chart, bars: [{ y: [0, 1e+308] }, {}, {}] }
        u: { kind: chart, bars: [{ y: [0, 1e+300] }, {}], printed: [{}, {}] }
        b: { kind: chart, bars: [{}] }
        r: { kind: chart, bars: [{ y: [0, 4] }] }
        t: { kind: chart, points: [{}, {}] }
        v: { kind: chart, title: T, points: [{ at: [1e+308, 4] }, { at: [1.7e+308, 9] }], legend: { position: outsidebottom, entries: [{ label: s }] } }
```

```yaml case
name: a bound that isn't a number is an error at it, read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <chart name="a" type="bar" yMin="x">4</chart>
expect:
    renders: { a: { kind: chart, yRange: [0, 5] } }
    diagnostics: [{ level: error, marks: 'yMin="x"' }]
expectedFailures:
    js:
        ref: "#5582"
        reason: "no error"
        fails:
            - 'after the load: no error at "yMin=\"x\""'
```

```yaml case
name: the bounds are properties, the numbers an axis runs between, blank for an axis with none
principle: PROPERTIES-2.1
doenetML: |
    <chart name="b" type="bar" yMax="20">4 9 2</chart>
    <chart name="s" type="scatter" xMax="10"><series x="1 2 3">4 9 2</series></chart>
    <chart name="l" type="line" categories="A B">4 9</chart>
    <chart name="p" type="pie">4 9</chart>
    <p name="q">$b.xMin $b.xMax $b.yMin $b.yMax|$s.xMin $s.xMax $s.yMin $s.yMax|$l.xMin $l.xMax|$p.xMin $p.xMax $p.yMin $p.yMax</p>
expect:
    showsOf: [{ name: q, shows: "＿ ＿ 0 20|0 10 0 10|＿ ＿|＿ ＿ ＿ ＿" }]
expectedFailures:
    cells:
        ref: "#5584"
        reason: "a chart has none of the four properties"
        fails:
            - 'after the load: q shows'
            - 'after the load: unexpected error doenet-e0106 at "$b.xMin"'
            - 'after the load: unexpected error doenet-e0106 at "$b.xMax"'
            - 'after the load: unexpected error doenet-e0106 at "$b.yMin"'
            - 'after the load: unexpected error doenet-e0106 at "$b.yMax"'
            - 'after the load: unexpected error doenet-e0106 at "$s.xMin"'
            - 'after the load: unexpected error doenet-e0106 at "$s.xMax"'
            - 'after the load: unexpected error doenet-e0106 at "$s.yMin"'
            - 'after the load: unexpected error doenet-e0106 at "$s.yMax"'
            - 'after the load: unexpected error doenet-e0106 at "$l.xMin"'
            - 'after the load: unexpected error doenet-e0106 at "$l.xMax"'
            - 'after the load: unexpected error doenet-e0106 at "$p.xMin"'
            - 'after the load: unexpected error doenet-e0106 at "$p.xMax"'
            - 'after the load: unexpected error doenet-e0106 at "$p.yMin"'
            - 'after the load: unexpected error doenet-e0106 at "$p.yMax"'
```

```yaml case
name: a histogram has all four bounds, and a box plot the two of its vertical axis
principle: [PROPERTIES-2.1, chart.boxes, chart.bins]
doenetML: |
    <chart name="h" type="histogram">2 3 3 4 4 4 5 5 6 9</chart><chart name="b" type="box">1 2 3 4 5 6</chart>
    <p name="p">$h.xMin $h.xMax $h.yMin $h.yMax|$b.xMin $b.xMax $b.yMin $b.yMax</p>
expect: { showsOf: [{ name: p, shows: "2 10 0 6|＿ ＿ 0 8" }] }
expectedFailures:
    cells:
        ref: "#5584"
        reason: "a chart has none of the four properties"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0106 at "$h.xMin"'
            - 'after the load: unexpected error doenet-e0106 at "$h.xMax"'
            - 'after the load: unexpected error doenet-e0106 at "$h.yMin"'
            - 'after the load: unexpected error doenet-e0106 at "$h.yMax"'
            - 'after the load: unexpected error doenet-e0106 at "$b.xMin"'
            - 'after the load: unexpected error doenet-e0106 at "$b.xMax"'
            - 'after the load: unexpected error doenet-e0106 at "$b.yMin"'
            - 'after the load: unexpected error doenet-e0106 at "$b.yMax"'
```

```yaml case
name: large values close together have an axis that holds them
principle: chart.boxes
doenetML: |
    <chart name="a" type="scatter">1000000000000001 1000000000000002 1000000000000003</chart>
    <chart name="b" type="box">1000000000000001 1000000000000002 1000000000000003</chart>
expect: { renders: { a: { kind: chart, points: [{}, {}, {}] }, b: { kind: chart, boxes: [{}] } } }
expectedFailures:
    js: { ref: "#5623", reason: "both ends of the axis are the same number", fails: ['after the load: renders a', 'after the load: renders b'] }
    cells: { ref: "#5623", reason: "both ends of the axis are the same number", fails: ['after the load: renders a', 'after the load: renders b'] }
```

```yaml case
name: a lone bound past the data is kept, and the other end of the axis follows it
doenetML: |
    <chart name="a" type="bar" yMin="6">4</chart>
    <chart name="b" type="bar" yMax="-3">4</chart>
    <chart name="d" type="scatter" xMin="9"><series x="1 2 3">4 9 2</series></chart>
    <chart name="e" type="scatter" xMax="-9"><series x="1 2 3">4 9 2</series></chart>
    <chart name="f" type="bar" yMin="5">4</chart>
expect:
    renders:
        a: { kind: chart, yRange: [6, 7], bars: [] }
        b: { kind: chart, yRange: [-4, -3], bars: [] }
        d: { kind: chart, xRange: [9, 10], points: [] }
        e: { kind: chart, xRange: [-10, -9], points: [] }
        f: { kind: chart, yRange: [5, 6], bars: [] }
    diagnostics:
        - { level: info, marks: '<chart name="a" type="bar" yMin="6">4</chart>' }
        - { level: info, marks: '<chart name="b" type="bar" yMax="-3">4</chart>' }
        - { level: info, marks: '<series x="1 2 3">4 9 2</series>' }
        - { level: info, marks: '<series x="1 2 3">4 9 2</series>' }
        - { level: info, marks: '<chart name="f" type="bar" yMin="5">4</chart>' }
expectedFailures:
    js:
        ref: "#5585"
        reason: "the bound is ignored, and there is no info"
        fails:
            - 'after the load: renders a: yRange is [0,5], expected [6,7]'
            - 'after the load: renders a: bars: 1 drawn ([{"x":[0.6,1.4],"y":[0,4],"color":"#1f5dff"}]), expected 0'
            - 'after the load: renders b: yRange is [0,5], expected [-4,-3]'
            - 'after the load: renders b: bars: 1 drawn ([{"x":[0.6,1.4],"y":[0,4],"color":"#1f5dff"}]), expected 0'
            - 'after the load: renders d: xRange is [0,4], expected [9,10]'
            - 'after the load: renders d: points: 3 drawn ([{"at":[1,4],"color":"#1f5dff"},{"at":[2,9],"color":"#1f5dff"},{"at":[3,2],"color":"#1f5dff"}]), expected 0'
            - 'after the load: renders e: xRange is [0,4], expected [-10,-9]'
            - 'after the load: renders e: points: 3 drawn ([{"at":[1,4],"color":"#1f5dff"},{"at":[2,9],"color":"#1f5dff"},{"at":[3,2],"color":"#1f5dff"}]), expected 0'
            - 'after the load: renders f: yRange is [0,5], expected [5,6]'
            - 'after the load: renders f: bars: 1 drawn ([{"x":[0.6,1.4],"y":[0,4],"color":"#1f5dff"}]), expected 0'
            - 'after the load: no info at "<chart name=\"a\" type=\"bar\" yMin=\"6\">4</chart>"'
            - 'after the load: no info at "<chart name=\"b\" type=\"bar\" yMax=\"-3\">4</chart>"'
            - 'after the load: no info at "<series x=\"1 2 3\">4 9 2</series>"'
            - 'after the load: no info at "<series x=\"1 2 3\">4 9 2</series>"'
            - 'after the load: no info at "<chart name=\"f\" type=\"bar\" yMin=\"5\">4</chart>"'
    cells:
        ref: "#5585"
        reason: "the bound is ignored, and there is no info"
        fails:
            - 'after the load: renders a: yRange is [0,5], expected [6,7]'
            - 'after the load: renders a: bars: 1 drawn ([{"x":[0.6,1.4],"y":[0,4],"color":"#1f5dff"}]), expected 0'
            - 'after the load: renders b: yRange is [0,5], expected [-4,-3]'
            - 'after the load: renders b: bars: 1 drawn ([{"x":[0.6,1.4],"y":[0,4],"color":"#1f5dff"}]), expected 0'
            - 'after the load: renders d: xRange is [0,4], expected [9,10]'
            - 'after the load: renders d: points: 3 drawn ([{"at":[1,4],"color":"#1f5dff"},{"at":[2,9],"color":"#1f5dff"},{"at":[3,2],"color":"#1f5dff"}]), expected 0'
            - 'after the load: renders e: xRange is [0,4], expected [-10,-9]'
            - 'after the load: renders e: points: 3 drawn ([{"at":[1,4],"color":"#1f5dff"},{"at":[2,9],"color":"#1f5dff"},{"at":[3,2],"color":"#1f5dff"}]), expected 0'
            - 'after the load: renders f: yRange is [0,5], expected [5,6]'
            - 'after the load: renders f: bars: 1 drawn ([{"x":[0.6,1.4],"y":[0,4],"color":"#1f5dff"}]), expected 0'
            - 'after the load: no info at "<chart name=\"a\" type=\"bar\" yMin=\"6\">4</chart>"'
            - 'after the load: no info at "<chart name=\"b\" type=\"bar\" yMax=\"-3\">4</chart>"'
            - 'after the load: no info at "<series x=\"1 2 3\">4 9 2</series>"'
            - 'after the load: no info at "<series x=\"1 2 3\">4 9 2</series>"'
            - 'after the load: no info at "<chart name=\"f\" type=\"bar\" yMin=\"5\">4</chart>"'
```

```yaml case
name: reversed or equal bounds are an error at the chart, drawn as if neither were written
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart name="a" type="bar" yMin="10" yMax="5">4</chart>
    <chart name="b" type="bar" yMin="5" yMax="5">4</chart>
    <chart name="d" type="scatter" xMin="15" xMax="-5"><series x="1 2 3">4 9 2</series></chart>
expect:
    renders:
        a: { kind: chart, yRange: [0, 5], bars: [{ y: [0, 4] }] }
        b: { kind: chart, yRange: [0, 5], bars: [{ y: [0, 4] }] }
        d: { kind: chart, xRange: [0, 4], points: [{}, {}, {}] }
    diagnostics:
        - { level: error, marks: '<chart name="a" type="bar" yMin="10" yMax="5">4</chart>' }
        - { level: error, marks: '<chart name="b" type="bar" yMin="5" yMax="5">4</chart>' }
        - { level: error, marks: '<chart name="d" type="scatter" xMin="15" xMax="-5"><series x="1 2 3">4 9 2</series></chart>' }
expectedFailures:
    js:
        ref: "#5585"
        reason: "no error"
        fails:
            - 'after the load: no error at "<chart name=\"a\" type=\"bar\" yMin=\"10\" yMax=\"5\">4</chart>"'
            - 'after the load: no error at "<chart name=\"b\" type=\"bar\" yMin=\"5\" yMax=\"5\">4</chart>"'
            - 'after the load: no error at "<chart name=\"d\" type=\"scatter\" xMin=\"15\" xMax=\"-5\"><series x=\"1 2 3\">4 9 2</series></chart>"'
    cells:
        ref: "#5585"
        reason: "no error"
        fails:
            - 'after the load: no error at "<chart name=\"a\" type=\"bar\" yMin=\"10\" yMax=\"5\">4</chart>"'
            - 'after the load: no error at "<chart name=\"b\" type=\"bar\" yMin=\"5\" yMax=\"5\">4</chart>"'
            - 'after the load: no error at "<chart name=\"d\" type=\"scatter\" xMin=\"15\" xMax=\"-5\"><series x=\"1 2 3\">4 9 2</series></chart>"'
```

```yaml case
name: an infinite bound is an error at it, read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <chart name="a" type="bar" yMax="Infinity">4</chart>
    <chart name="b" type="bar" yMin="-Infinity" yMax="8">4</chart>
expect:
    renders:
        a: { kind: chart, yRange: [0, 5] }
        b: { kind: chart, yRange: [0, 8] }
    diagnostics: [{ level: error, marks: 'yMax="Infinity"' }, { level: error, marks: 'yMin="-Infinity"' }]
expectedFailures:
    js:
        ref: "#5585"
        reason: "no error, and the bound beside it is ignored too"
        fails:
            - 'after the load: renders b: yRange is [0,5], expected [0,8]'
            - 'after the load: no error at "yMax=\"Infinity\""'
            - 'after the load: no error at "yMin=\"-Infinity\""'
    cells:
        ref: "#5585"
        reason: "no error"
        fails:
            - 'after the load: no error at "yMax=\"Infinity\""'
            - 'after the load: no error at "yMin=\"-Infinity\""'
```

```yaml case
name: a bar wholly past a bound has no value printed, isn't said, and gives its series no legend entry
principle: [chart.printed-values, chart.spoken, chart.legend]
doenetML: |
    <chart name="c" type="bar" yMin="5" displayValues categories="A B"><series><label>a</label>4 9</series><series><label>b</label>2 1</series></chart>
    <chart name="d" type="bar" yMin="5"><series><label>a</label>4 2</series><series>9 8</series></chart>
expect:
    renders:
        c:
            kind: chart
            bars: [{ x: [1.6, 2], y: [5, 9] }]
            printed: [{ text: "9", at: [1.8, 9], side: top }]
            legend: { entries: [{ label: a }] }
            spoken: [{ series: a, marks: ["B: 9"] }, { series: b, marks: [] }]
        d: { kind: chart, legend: null }
    diagnostics:
        - { level: info, marks: '<series><label>a</label>4 9</series>' }
        - { level: info, marks: '<series><label>b</label>2 1</series>' }
        - { level: info, marks: '<series><label>a</label>4 2</series>' }
expectedFailures:
    js:
        ref: "#5585"
        reason: "its value is printed and said, its series has a legend entry, and there is no info"
        fails:
            - 'after the load: renders c: printed: 4 drawn ([{"text":"4","at":[0.8,4],"side":"top"},{"text":"9","at":[1.8,9],"side":"top"},{"text":"2","at":[1.2,2],"side":"top"},{"text":"1","at":[2.2,1],"side":"top"}]), expected 1'
            - 'after the load: renders c: legend.entries: 2 drawn ([{"swatch":"rectangle","label":"a","color":"#1f5dff"},{"swatch":"rectangle","label":"b","color":"#D4042D"}]), expected 1'
            - 'after the load: renders c: spoken is [{"series":"a","marks":["A: 4","B: 9"]},{"series":"b","marks":["A: 2","B: 1"]}], expected [{"series":"a","marks":["B: 9"]},{"series":"b","marks":[]}]'
            - 'after the load: renders d: legend is {"position":"outsideright","entries":[{"swatch":"rectangle","label":"a","color":"#1f5dff"}]}, expected null'
            - 'after the load: no info at "<series><label>a</label>4 9</series>"'
            - 'after the load: no info at "<series><label>b</label>2 1</series>"'
            - 'after the load: no info at "<series><label>a</label>4 2</series>"'
    cells:
        ref: "#5585"
        reason: "its value is printed and said, its series has a legend entry, and there is no info"
        fails:
            - 'after the load: renders c: printed: 4 drawn ([{"text":"4","at":[0.8,4],"side":"top"},{"text":"9","at":[1.8,9],"side":"top"},{"text":"2","at":[1.2,2],"side":"top"},{"text":"1","at":[2.2,1],"side":"top"}]), expected 1'
            - 'after the load: renders c: legend.entries: 2 drawn ([{"swatch":"rectangle","label":"a","color":"#1f5dff"},{"swatch":"rectangle","label":"b","color":"#D4042D"}]), expected 1'
            - 'after the load: renders c: spoken is [{"series":"a","marks":["A: 4","B: 9"]},{"series":"b","marks":["A: 2","B: 1"]}], expected [{"series":"a","marks":["B: 9"]},{"series":"b","marks":[]}]'
            - 'after the load: renders d: legend is {"position":"outsideright","entries":[{"swatch":"rectangle","label":"a","color":"#1f5dff"}]}, expected null'
            - 'after the load: no info at "<series><label>a</label>4 9</series>"'
            - 'after the load: no info at "<series><label>b</label>2 1</series>"'
            - 'after the load: no info at "<series><label>a</label>4 2</series>"'
```

```yaml case
name: a value past a bound is an info at it, one from a slider at load, whatever it is, and a bar cut off has none
principle: DIAGNOSTICS-2.9
doenetML: |
    <chart name="a" type="bar" yMin="5"><number>4</number><number>9</number></chart>
    <chart name="b" type="scatter" yMax="5"><series x="1 2 3"><number>3</number><number>99</number><number>2</number></series></chart>
    <chart name="d" type="bar" yMax="5"><number>9</number></chart>
    <slider name="m" from="0" to="10" initialValue="4"/><chart name="e" type="scatter" yMax="5"><series x="1 2">$m 2</series></chart>
expect:
    renders:
        a: { kind: chart, bars: [{ y: [5, 9] }] }
        b: { kind: chart, points: [{ at: [1, 3] }, { at: [3, 2] }] }
        d: { kind: chart, bars: [{ y: [0, 5] }] }
        e: { kind: chart, points: [{ at: [1, 4] }, { at: [2, 2] }] }
    diagnostics:
        - { level: info, marks: "<number>4</number>" }
        - { level: info, marks: "<number>99</number>" }
        - { level: info, marks: "$m" }
steps:
    - { do: slide, name: m, to: 8, expect: { renders: { e: { kind: chart, points: [{ at: [2, 2] }] } } } }
expectedFailures:
    js:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<number>4</number>"'
            - 'after the load: no info at "<number>99</number>"'
            - 'after the load: no info at "$m"'
            - 'after step 1 (slide): no info at "<number>4</number>"'
            - 'after step 1 (slide): no info at "<number>99</number>"'
            - 'after step 1 (slide): no info at "$m"'
    cells:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<number>4</number>"'
            - 'after the load: no info at "<number>99</number>"'
            - 'after the load: no info at "$m"'
            - 'after step 1 (slide): no info at "<number>4</number>"'
            - 'after step 1 (slide): no info at "<number>99</number>"'
            - 'after step 1 (slide): no info at "$m"'
```

```yaml case
name: a bound a reader can set past a value is one info at the bound, at load, and none at the values; one that can only cut a bar off, or never reaches a value, has none
principle: DIAGNOSTICS-2.9
doenetML: |
    <slider name="m" from="3" to="10" initialValue="10"/><slider name="k" from="3" to="10" initialValue="5"/><slider name="n" from="10" to="20" initialValue="10"/>
    <chart name="a" type="scatter" yMin="0" yMax="$m"><series x="1 2 3"><number>4</number><number>8</number><number>9</number></series></chart>
    <chart name="b" type="bar" yMax="$k"><number>4</number><number>9</number></chart>
    <chart name="d" type="scatter" yMin="0" yMax="$n"><series x="1 2">4 9</series></chart>
expect:
    renders:
        a: { kind: chart, yRange: [0, 10], points: [{ at: [1, 4] }, { at: [2, 8] }, { at: [3, 9] }] }
        b: { kind: chart, yRange: [0, 5], bars: [{ y: [0, 4] }, { y: [0, 5] }] }
    diagnostics:
        - { level: info, marks: 'yMax="$m"' }
steps:
    - do: slide
      name: m
      to: 5
      expect:
          renders:
              a: { kind: chart, yRange: [0, 5], points: [{ at: [1, 4] }] }
expectedFailures:
    js:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "yMax=\"$m\""'
            - 'after step 1 (slide): no info at "yMax=\"$m\""'
    cells:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "yMax=\"$m\""'
            - 'after step 1 (slide): no info at "yMax=\"$m\""'
```

### chart.slices: a pie draws the values of its one series as shares of a circle, clockwise from the top

**Statement.** A pie draws each value as a slice, the value's share of their total: the first starts
at the top, and the rest follow clockwise, in the order written, around the whole circle. It is a
circle whatever the chart's `aspectRatio`, and has no axes. A value of 0 has no slice.

A pie draws its first series. Each other `<series>` is a warning at it (DIAGNOSTICS-2.1): its values
are still among the chart's (chart.series). A negative value, or one that isn't a number or is
infinite, is no share: it has no slice, isn't counted in the total, and is a warning at it, or at the
tag it is in for text (DIAGNOSTICS-2.1). A pie whose values are all 0 draws no slices, with a warning at the
chart; one with no values draws none, with no diagnostic.

```yaml case
name: the slices are the values' shares, clockwise from the top, a circle at any aspect ratio, with no axes
doenetML: |
    <chart name="a" type="pie" aspectRatio="4">41 63 18 78</chart>
    <chart name="b" type="pie" aspectRatio="0.5">5</chart>
    <chart name="d" type="pie">1e308 1e308 1e308</chart>
expect:
    renders:
        a:
            kind: chart
            xRange: null
            yRange: null
            xNumbers: null
            yNumbers: null
            xNames: null
            slices: [{ from: 0, to: 73.8 }, { from: 73.8, to: 187.2 }, { from: 187.2, to: 219.6 }, { from: 219.6, to: 360 }]
        b: { kind: chart, slices: [{ from: 0, to: 360 }] }
        d: { kind: chart, slices: [{ from: 0, to: 120 }, { from: 120, to: 240 }, { from: 240, to: 360 }] }
```

```yaml case
name: a value of 0 has no slice, and is still a value of the chart
principle: chart.values
doenetML: |
    <chart name="c" type="pie" categories="A B C">4 0 6</chart><p name="p">$c.values</p>
expect:
    renders:
        c: { kind: chart, slices: [{ from: 0, to: 144 }, { from: 144, to: 360 }], legend: { entries: [{ label: A }, { label: C }] } }
    showsOf: [{ name: p, shows: "4, 0, 6" }]
```

```yaml case
name: a negative value and one that isn't a number are no shares, each a warning at it
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart name="a" type="pie"><number>4</number><number>-2</number><number>6</number></chart>
    <chart name="b" type="pie">4 <math>x</math> 6</chart>
    <chart name="d" type="pie"><number>-1</number></chart>
    <chart name="t" type="pie">4 -2 6</chart>
expect:
    renders:
        a: { kind: chart, slices: [{ from: 0, to: 144 }, { from: 144, to: 360 }] }
        b: { kind: chart, slices: [{ from: 0, to: 144 }, { from: 144, to: 360 }] }
        d: { kind: chart, slices: [] }
        t: { kind: chart, slices: [{ from: 0, to: 144 }, { from: 144, to: 360 }] }
    diagnostics:
        - { level: warning, marks: "<number>-2</number>" }
        - { level: warning, marks: "<math>x</math>" }
        - { level: warning, marks: "<number>-1</number>" }
        - { level: warning, marks: '<chart name="t" type="pie">4 -2 6</chart>' }
expectedFailures:
    js:
        ref: "#5581"
        reason: "the warnings are at the chart"
        fails:
            - 'after the load: no warning at "<number>-2</number>"'
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "<number>-1</number>"'
            - 'after the load: unexpected warning doenet-w0150 at "<chart name=\"a\" type=\"pie\"><number>4</number><number>-2</number><number>6</number></chart>"'
            - 'after the load: unexpected warning doenet-w0149 at "<chart name=\"b\" type=\"pie\">4 <math>x</math> 6</chart>"'
            - 'after the load: unexpected warning doenet-w0150 at "<chart name=\"d\" type=\"pie\"><number>-1</number></chart>"'
    cells:
        ref: "#5581"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<number>-2</number>"'
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "<number>-1</number>"'
```

```yaml case
name: a pie of zeros draws nothing, with a warning at the chart, and one with no values has none
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart name="z" type="pie">0 0</chart><chart name="e" type="pie"/>
expect:
    renders:
        z: { kind: chart, drawn: true, slices: [], legend: null }
        e: { kind: chart, drawn: true, slices: [], legend: null }
    diagnostics: [{ level: warning, marks: '<chart name="z" type="pie">0 0</chart>' }]
```

```yaml case
name: a pie draws its first series, with a warning at each other
principle: [chart.series, DIAGNOSTICS-2.1]
doenetML: |
    <chart name="c" type="pie"><series>1 1</series><series>3 5</series></chart>
    <p name="p">$c.numSeries|$c.values</p>
expect:
    renders: { c: { kind: chart, slices: [{ from: 0, to: 180 }, { from: 180, to: 360 }] } }
    showsOf: [{ name: p, shows: "2|1, 1, 3, 5" }]
    diagnostics: [{ level: warning, marks: "<series>3 5</series>" }]
expectedFailures:
    js:
        ref: "#5581"
        reason: "the warning is at the chart"
        fails:
            - 'after the load: no warning at "<series>3 5</series>"'
            - 'after the load: unexpected warning doenet-w0152 at "<chart name=\"c\" type=\"pie\"><series>1 1</series><series>3 5</series></chart>"'
    cells:
        ref: "#5581"
        reason: "the warning is at the chart"
        fails:
            - 'after the load: no warning at "<series>3 5</series>"'
            - 'after the load: unexpected warning doenet-w0152 at "<chart name=\"c\" type=\"pie\"><series>1 1</series><series>3 5</series></chart>"'
```

### chart.boxes: a box plot draws the five-number summary of each series, and the values far from it as points

**Statement.** A `box` chart draws a box for each series, side by side, each over its position, with
its label under it, or its number with none. (A chart written with values and no series has one
box.) The box runs from the first quartile to the third, with a line across it at the median. A
whisker runs out from each end of it to the furthest value within one and a half times the box's
height of that end, with a short line across it there, and each value further out, an outlier, is a
point of its own. An end with no value past it, or only outliers, has no whisker: one value, or one
repeated, is a line at that value. The quartiles are those of `<summaryStatistics>`
(chart.series-summary).

Its vertical axis is a scatter's (chart.axes): it needn't hold 0, a box is cut off at a bound, and
an outlier past one isn't drawn. A series with no values keeps its position and its label, with
nothing over it. A value that isn't a number, or is infinite, isn't counted, a warning at it, or at
the tag it is in for text (DIAGNOSTICS-2.1).

A box plot has no legend, as its boxes are named under them, prints no values, and has no categories:
`$c.categories` is empty. `legend`, `legendPosition`, `displayValues` and `categories` written on one
do nothing, a warning at each (DIAGNOSTICS-2.8).

```yaml case
name: a box runs from the first quartile to the third, its whiskers to the furthest values near it, and a value further out is a point
doenetML: |
    <chart name="a" type="box">1 2 3 4 5 6</chart>
    <chart name="b" type="box">44 55 58 60 62 65 66 70 72 96</chart>
    <chart name="d" type="box">0.1 0.2 0.3 0.4</chart>
    <chart name="e" type="box">1 2 3 4 7</chart>
    <chart name="f" type="box">-4 2 3 4 5</chart>
expect:
    renders:
        a: { kind: chart, xRange: [0, 2], yRange: [0, 8], boxes: [{ over: 1, box: [2.25, 4.75], median: 3.5, whiskers: [1, 6], outliers: [] }] }
        b: { kind: chart, boxes: [{ box: [58.5, 69], median: 63.5, whiskers: [44, 72], outliers: [96] }] }
        d:
            kind: chart
            boxes: [{ box: [0.175, 0.325], median: 0.25, whiskers: [0.1, 0.4] }]
            spoken: ["1: minimum 0.1, first quartile 0.175, median 0.25, third quartile 0.325, maximum 0.4"]
        e: { kind: chart, boxes: [{ box: [2, 4], median: 3, whiskers: [1, 7], outliers: [] }] }
        f: { kind: chart, boxes: [{ box: [2, 4], median: 3, whiskers: [2, 5], outliers: [-4] }] }
```

```yaml case
name: each series has a box over its label, or its number, in its own color, with no legend, and one with no values keeps its place
principle: [chart.series-style, chart.legend]
doenetML: |
    <chart name="c" type="box">
        <series><label>morning</label>52 61 63 68 70 71 75 78 84 91</series>
        <series><label>group <m>x</m></label></series>
        <series>60 62 64 65 66 68 70</series>
    </chart>
    <p name="p">$c.showLegend</p>
expect:
    renders:
        c:
            kind: chart
            xRange: [0, 4]
            yRange: [50, 100]
            xNames: [morning, 'group \(x\)', "3"]
            boxes:
                - { over: 1, box: [64.25, 77.25], median: 70.5, whiskers: [52, 91], color: "#1F5DFF" }
                - { over: 3, box: [63, 67], median: 65, whiskers: [60, 70], color: "#A6510C" }
            legend: null
    showsOf: [{ name: p, shows: "false" }]
expectedFailures:
    js:
        ref: "#5618"
        reason: "a warning about the marker of a third series"
        fails:
            - 'after the load: unexpected warning doenet-w0093 at "<chart name=\"c\" type=\"box\">\n    <series><label>morning</label>52 61 63 68 70 71 75 78 84 91</series>\n    <series><label>group <m>x</m></label></series>\n    <series>60 62 64 65 66 68 70</series>\n</chart>"'
    cells:
        ref: "#5617"
        reason: "showLegend is true"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a value alone, or repeated, is a line at it, and there is no whisker where no value but an outlier lies past the box
doenetML: |
    <chart name="a" type="box">5</chart>
    <chart name="b" type="box">7 7 7 7</chart>
    <chart name="d" type="box">2 2 2 2 2 2 2 6 9 12</chart>
    <chart name="e" type="box">1 1 1 100</chart>
expect:
    renders:
        a: { kind: chart, boxes: [{ box: [5, 5], median: 5, whiskers: [5, 5], outliers: [] }] }
        b: { kind: chart, boxes: [{ box: [7, 7], median: 7, whiskers: [7, 7], outliers: [] }] }
        d: { kind: chart, boxes: [{ box: [2, 5], median: 2, whiskers: [2, 9], outliers: [12] }] }
        e: { kind: chart, boxes: [{ box: [1, 25.75], median: 1, whiskers: [1, 25.75], outliers: [100] }] }
```

```yaml case
name: a box plot's axis needn't hold 0, and what lies past a bound is cut off or left out
principle: chart.axes
doenetML: |
    <chart name="a" type="box">158 162 165 168 170 172 175 178 181</chart>
    <chart name="b" type="box" yMin="60" yMax="90">44 55 58 60 62 65 66 70 72 96</chart>
    <chart name="d" type="box" yMin="0" yMax="10">44 55 58 60 62 65 66 70 72 96</chart>
expect:
    renders:
        a: { kind: chart, yRange: [150, 190] }
        b: { kind: chart, yRange: [60, 90], boxes: [{ box: [60, 69], median: 63.5, whiskers: [60, 72], outliers: [] }] }
        d: { kind: chart, yRange: [0, 10], boxes: [] }
    diagnostics:
        - { level: info, marks: '<chart name="b" type="box" yMin="60" yMax="90">44 55 58 60 62 65 66 70 72 96</chart>' }
        - { level: info, marks: '<chart name="d" type="box" yMin="0" yMax="10">44 55 58 60 62 65 66 70 72 96</chart>' }
expectedFailures:
    js:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<chart name=\"b\" type=\"box\" yMin=\"60\" yMax=\"90\">44 55 58 60 62 65 66 70 72 96</chart>"'
            - 'after the load: no info at "<chart name=\"d\" type=\"box\" yMin=\"0\" yMax=\"10\">44 55 58 60 62 65 66 70 72 96</chart>"'
    cells:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<chart name=\"b\" type=\"box\" yMin=\"60\" yMax=\"90\">44 55 58 60 62 65 66 70 72 96</chart>"'
            - 'after the load: no info at "<chart name=\"d\" type=\"box\" yMin=\"0\" yMax=\"10\">44 55 58 60 62 65 66 70 72 96</chart>"'
```

```yaml case
name: an outlier, a box and a bar of a histogram past a bound are an info at the value, or at the tag that holds the text, and one cut off has none
principle: [chart.axes, chart.bins, DIAGNOSTICS-2.2]
doenetML: |
    <chart name="a" type="box" yMax="80">44 55 58 60 62 65 66 70 72 <number>96</number></chart>
    <chart name="b" type="box" yMin="56">52 55 58 60 62 65 66 70 72</chart>
    <chart name="d" type="box" yMax="50"><series>1 2 3 4</series><series>61 62 63 64</series></chart>
    <chart name="e" type="histogram" bins="0 5 10 15" xMax="9">1 2 7 12</chart>
    <chart name="f" type="histogram" bins="0 5 10" xMax="8">1 2 7 9</chart>
expect:
    renders:
        a: { kind: chart, boxes: [{ outliers: [] }] }
        b: { kind: chart, boxes: [{ whiskers: [56, 72], outliers: [] }] }
        d: { kind: chart, boxes: [{ over: 1 }] }
        e: { kind: chart, bars: [{ y: [0, 2] }, { y: [0, 1] }] }
        f: { kind: chart, bars: [{ x: [0, 5], y: [0, 2] }, { x: [5, 8], y: [0, 2] }] }
    diagnostics:
        - { level: info, marks: "<number>96</number>" }
        - { level: info, marks: "<series>61 62 63 64</series>" }
        - { level: info, marks: '<chart name="e" type="histogram" bins="0 5 10 15" xMax="9">1 2 7 12</chart>' }
expectedFailures:
    js:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<number>96</number>"'
            - 'after the load: no info at "<series>61 62 63 64</series>"'
            - 'after the load: no info at "<chart name=\"e\" type=\"histogram\" bins=\"0 5 10 15\" xMax=\"9\">1 2 7 12</chart>"'
    cells:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<number>96</number>"'
            - 'after the load: no info at "<series>61 62 63 64</series>"'
            - 'after the load: no info at "<chart name=\"e\" type=\"histogram\" bins=\"0 5 10 15\" xMax=\"9\">1 2 7 12</chart>"'
```

```yaml case
name: a box and a bar of values written as tags, wholly past a bound, are one info each, at the series, or at the chart with no series
principle: [chart.axes, chart.bins, DIAGNOSTICS-2.4]
doenetML: |
    <chart name="a" type="box" yMax="50"><series>1 2 3 4</series><series><number>61</number><number>62</number><number>63</number></series></chart>
    <chart name="b" type="box" yMin="0" yMax="10"><number>61</number><number>62</number><number>63</number></chart>
    <chart name="d" type="histogram" bins="0 5 10 15 20" xMax="9"><number>1</number><number>7</number><number>12</number><number>17</number></chart>
expect:
    renders:
        a: { kind: chart, boxes: [{ over: 1 }] }
        b: { kind: chart, boxes: [] }
        d: { kind: chart, bars: [{ y: [0, 1] }, { y: [0, 1] }] }
    diagnostics:
        - { level: info, marks: "<series><number>61</number><number>62</number><number>63</number></series>" }
        - { level: info, marks: '<chart name="b" type="box" yMin="0" yMax="10"><number>61</number><number>62</number><number>63</number></chart>' }
        - { level: info, marks: '<chart name="d" type="histogram" bins="0 5 10 15 20" xMax="9"><number>1</number><number>7</number><number>12</number><number>17</number></chart>' }
expectedFailures:
    js:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<series><number>61</number><number>62</number><number>63</number></series>"'
            - 'after the load: no info at "<chart name=\"b\" type=\"box\" yMin=\"0\" yMax=\"10\"><number>61</number><number>62</number><number>63</number></chart>"'
            - 'after the load: no info at "<chart name=\"d\" type=\"histogram\" bins=\"0 5 10 15 20\" xMax=\"9\"><number>1</number><number>7</number><number>12</number><number>17</number></chart>"'
    cells:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<series><number>61</number><number>62</number><number>63</number></series>"'
            - 'after the load: no info at "<chart name=\"b\" type=\"box\" yMin=\"0\" yMax=\"10\"><number>61</number><number>62</number><number>63</number></chart>"'
            - 'after the load: no info at "<chart name=\"d\" type=\"histogram\" bins=\"0 5 10 15 20\" xMax=\"9\"><number>1</number><number>7</number><number>12</number><number>17</number></chart>"'
```

```yaml case
name: a box plot of the largest numbers is drawn, and one of numbers a rounding error apart
doenetML: |
    <chart name="a" type="box">1E308 1.5E308</chart>
    <chart name="b" type="box">1 1.0000000000001 1.00000000000005</chart>
    <chart name="d" type="box">1E-16 2E-16 3E-16 4E-16</chart>
    <chart name="e" type="box">3E-16 2E-16 2E-16</chart>
expect:
    renders:
        a:
            kind: chart
            boxes: [{ box: [1.125e+308, 1.375e+308], median: 1.25e+308, whiskers: [1e+308, 1.5e+308] }]
            spoken: ["1: minimum 1e+308, first quartile 1.125e+308, median 1.25e+308, third quartile 1.375e+308, maximum 1.5e+308"]
        b: { kind: chart, boxes: [{ median: 1, outliers: [] }] }
        d:
            kind: chart
            boxes: [{ outliers: [] }]
            spoken: ["1: minimum 1e-16, first quartile 1.75e-16, median 2.5e-16, third quartile 3.25e-16, maximum 4e-16"]
        e:
            kind: chart
            boxes: [{ outliers: [] }]
            spoken: ["1: minimum 2e-16, first quartile 2e-16, median 2e-16, third quartile 2.5e-16, maximum 3e-16"]
expectedFailures:
    js:
        ref: "#1895"
        reason: "quartiles closer than a rounding error come out wrong, so a value is drawn as an outlier"
        fails:
            - 'after the load: renders b: boxes[1].outliers is [1.0000000000001], expected []'
            - 'after the load: renders d: boxes[1].outliers is [1e-16], expected []'
            - 'after the load: renders d: spoken is'
            - 'after the load: renders e: boxes[1].outliers is [3e-16,2e-16,2e-16], expected []'
            - 'after the load: renders e: spoken is'
    cells:
        ref: "#1895"
        reason: "quartiles closer than a rounding error come out wrong, so a value is drawn as an outlier"
        fails:
            - 'after the load: renders b: boxes[1].outliers is [1.0000000000001], expected []'
            - 'after the load: renders d: boxes[1].outliers is [1e-16], expected []'
            - 'after the load: renders d: spoken is'
            - 'after the load: renders e: boxes[1].outliers is [3e-16,2e-16,2e-16], expected []'
            - 'after the load: renders e: spoken is'
```

```yaml case
name: a box plot with no values draws its axes alone
doenetML: <chart name="c" type="box"/>
expect: { renders: { c: { kind: chart, xRange: [0, 2], xNames: ["1"], boxes: [] } } }
```

```yaml case
name: a value of a box plot that isn't a number isn't counted, a warning at it, or at the tag it is in for text
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart name="c" type="box">1 2 3 4 5 6 <math>x</math></chart>
    <chart name="d" type="box"><series>1 2 3 4 5 6 x</series></chart>
    <chart name="e" type="box">1 2 3 4 5 6 <math>1/0</math></chart>
expect:
    renders:
        c: { kind: chart, boxes: [{ box: [2.25, 4.75], median: 3.5 }] }
        d: { kind: chart, boxes: [{ box: [2.25, 4.75], median: 3.5 }] }
        e: { kind: chart, boxes: [{ box: [2.25, 4.75], median: 3.5 }] }
    diagnostics:
        - { level: warning, marks: "<math>x</math>" }
        - { level: warning, marks: "<series>1 2 3 4 5 6 x</series>" }
        - { level: warning, marks: "<math>1/0</math>" }
expectedFailures:
    js:
        ref: "#5581"
        reason: "the warning is at the chart"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "<series>1 2 3 4 5 6 x</series>"'
            - 'after the load: no warning at "<math>1/0</math>"'
            - 'after the load: unexpected warning doenet-w0154 at "<chart name=\"c\" type=\"box\">1 2 3 4 5 6 <math>x</math></chart>"'
            - 'after the load: unexpected warning doenet-w0154 at "<chart name=\"d\" type=\"box\"><series>1 2 3 4 5 6 x</series></chart>"'
            - 'after the load: unexpected warning doenet-w0154 at "<chart name=\"e\" type=\"box\">1 2 3 4 5 6 <math>1/0</math></chart>"'
    cells:
        ref: "#5581"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "<series>1 2 3 4 5 6 x</series>"'
            - 'after the load: no warning at "<math>1/0</math>"'
```

```yaml case
name: categories on a box plot do nothing, a warning at them
principle: [chart.categories, DIAGNOSTICS-2.8]
doenetML: |
    <chart name="c" type="box" categories="North South"><series><label>A</label>1 2 3</series><series><label>B</label>4 5 6</series></chart>
    <p name="p">[$c.categories]</p>
expect:
    renders: { c: { kind: chart, xNames: [A, B] } }
    showsOf: [{ name: p, shows: "[]" }]
    diagnostics: [{ level: warning, marks: 'categories="North South"' }]
expectedFailures:
    js:
        ref: "#5581"
        reason: "the warning is at the chart"
        fails:
            - 'after the load: no warning at "categories=\"North South\""'
            - 'after the load: unexpected warning doenet-w0155 at "<chart name=\"c\" type=\"box\" categories=\"North South\"><series><label>A</label>1 2 3</series><series><label>B</label>4 5 6</series></chart>"'
```

```yaml case
name: a legend or printed values asked for on a box plot aren't drawn, a warning at each attribute
principle: [chart.legend, chart.printed-values, DIAGNOSTICS-2.8]
doenetML: |
    <chart name="c" type="box" legend legendPosition="outsideBottom" displayValues><series><label>A</label>1 2 3</series></chart>
    <p name="p">$c.showLegend</p>
expect:
    renders: { c: { kind: chart, legend: null, printed: [] } }
    showsOf: [{ name: p, shows: "false" }]
    diagnostics:
        - { level: warning, marks: legend }
        - { level: warning, marks: 'legendPosition="outsideBottom"' }
        - { level: warning, marks: displayValues }
expectedFailures:
    js:
        ref: "#5583"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "legend"'
            - 'after the load: no warning at "legendPosition=\"outsideBottom\""'
    cells:
        ref: "#5583, #5089, #5617"
        reason: "no warning, and showLegend is true"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "legend"'
            - 'after the load: no warning at "legendPosition=\"outsideBottom\""'
            - 'after the load: no warning at "displayValues"'
```

### chart.series-summary: `$s.minimum`, `$s.quartile1`, `$s.median`, `$s.quartile3`, `$s.maximum` and `$s.outliers` summarize a series

**Statement.** A `<series>` has as properties its five-number summary, `minimum`, `quartile1`,
`median`, `quartile3` and `maximum`, the numbers `<summaryStatistics>` gives for the same values,
and `outliers`, the values a box plot draws as points (chart.boxes), whatever the type of its
chart. With no numbers to summarize, the five are blanks (VALUES-2.3) and `outliers` is empty.

```yaml case
name: a series' summary is the one summaryStatistics gives, on any chart
doenetML: |
    <chart type="box"><series name="s">1 2 3 4 5 6</series></chart>
    <chart type="bar"><series name="b">1 2 3 4 5 6</series></chart>
    <summaryStatistics name="ss" statisticsToDisplay="fiveNumberSummary">1 2 3 4 5 6</summaryStatistics>
    <chart type="box"><series name="e"/></chart>
    <p name="p">$s.minimum $s.quartile1 $s.median $s.quartile3 $s.maximum</p>
    <p name="q">$ss.minimum $ss.quartile1 $ss.median $ss.quartile3 $ss.maximum</p>
    <p name="r">$b.median|$e.minimum $e.quartile1 $e.median $e.quartile3 $e.maximum|[$e.outliers]</p>
expect:
    showsOf:
        - { name: p, shows: "1 2.25 3.5 4.75 6" }
        - { name: q, shows: "1 2.25 3.5 4.75 6" }
        - { name: r, shows: "3.5|＿ ＿ ＿ ＿ ＿|[]" }
expectedFailures:
    cells:
        ref: "#5617"
        reason: "the summary of no numbers is NaN"
        fails:
            - 'after the load: r shows'
            - 'after the load: unexpected error doenet-e0106 at "$e.outliers"'
```

```yaml case
name: a series' outliers are the values a box plot draws as points
principle: chart.boxes
doenetML: |
    <chart type="box"><series name="s">44 55 58 60 62 65 66 70 72 96</series><series name="u">1 2 3 4 5 6</series></chart>
    <chart type="bar"><series name="v">1 1 1 100</series></chart>
    <p name="p">$s.outliers|$s.outliers[1]|[$u.outliers]|$v.outliers</p>
expect: { showsOf: [{ name: p, shows: "96|96|[]|100" }] }
expectedFailures:
    cells:
        ref: "#5617"
        reason: "a series has no outliers"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0106 at "$s.outliers"'
            - 'after the load: unexpected error doenet-e0106 at "$s.outliers[1]"'
            - 'after the load: unexpected error doenet-e0106 at "$u.outliers"'
            - 'after the load: unexpected error doenet-e0106 at "$v.outliers"'
```

### chart.bins: a histogram draws a bar for each bin, as tall as the number of values in it

**Statement.** A `histogram` divides the range of its values into bins, and draws a bar over each,
standing on 0 and as tall as the number of values in it, with no gap between a bar and the next. A
bin with no values has a bar of no height.

`bins` says what the bins are. Two numbers or more are the cut points the bins run between, none
smaller than the one before it. One, a whole number from 1 to 1000, is how many bins of the same width to
cut the range of the values into (one alone for values too close together to cut), or, when they are all the same, a range between round numbers that
holds the value. With no `bins`, the chart picks round numbers to cut at. Unless `bins` says the cut
points, every value is in a bin, however close the values are to each other. A value on a cut point
is in the bin that starts there, or in the last bin when none does; with `closed="right"` it is in the
one that ends there, or in the first (binCounts.counts).

The vertical axis starts at 0, unless `yMin` is written, and counts in whole numbers, unless a bound written isn't whole (chart.axes). The horizontal
one runs from the first cut point to the last, or around them when they are all the same, unless
`xMin` or `xMax` is written. When the bins all have the same width, it is numbered at cut points,
every one of them or, with many, every second, third, and so on, and past the bins at the same step.
When they don't, or when a bound leaves too many such numbers, or fewer than two, it is numbered at a
round step (chart.axes).

`$c.binEdges` is the list of the cut points and `$c.binCounts` that of the counts, both empty in a
chart of another type.

A histogram draws its first series: each other is a warning at it. A value that isn't a number, or is
infinite, isn't counted, a warning at it, or at the tag it is in for text (DIAGNOSTICS-2.1). `bins` that can't be used (a number of
bins that isn't a whole number from 1 to 1000, cut points that decrease or that aren't numbers) is
an error at it, read as not written (DIAGNOSTICS-2.8). A value outside the cut points written is in no
bin, an info at it, or at the tag it is in for text: an author may mean to show only the main part of
the data. `categories` and `barWidth` do nothing, a
warning at each, and `$c.categories` is empty.

```yaml case
name: with no bins written, the bars stand side by side over round numbers, each as tall as its count
doenetML: |
    <chart name="c" type="histogram">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="d" type="histogram">7 7 7</chart>
    <chart name="e" type="histogram">1</chart>
expect:
    renders:
        c:
            kind: chart
            xRange: [2, 10]
            yRange: [0, 6]
            xNumbers: [2, 4, 6, 8, 10]
            yNumbers: [0, 2, 4, 6]
            xNames: null
            bars: [{ x: [2, 4], y: [0, 3] }, { x: [4, 6], y: [0, 5] }, { x: [6, 8], y: [0, 1] }, { x: [8, 10], y: [0, 1] }]
            legend: null
            spoken: ["2 to 4, count 3", "4 to 6, count 5", "6 to 8, count 1", "8 to 10, count 1"]
        d: { kind: chart, xRange: [6, 8], bars: [{ x: [6, 8], y: [0, 3] }] }
        e: { kind: chart, xRange: [1, 2], yNumbers: [0, 1, 2], bars: [{ x: [1, 2], y: [0, 1] }] }
```

```yaml case
name: one number for bins is how many there are, of the same width, over the range of the values
doenetML: |
    <chart name="a" type="histogram" bins="4">1 2 3 4 5 6 7 8 9 10</chart>
    <chart name="b" type="histogram" bins="4">7 7 7</chart>
    <chart name="d" type="histogram" bins="5">-2.8461937482716 -1.5 -0.9 0 0.4 1.2 1.9 2.7</chart>
    <chart name="e" type="histogram" bins="1000">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="f" type="histogram" bins="2">1</chart>
expect:
    renders:
        a:
            kind: chart
            xNumbers: [1, 3.25, 5.5, 7.75, 10]
            bars: [{ x: [1, 3.25], y: [0, 3] }, { x: [3.25, 5.5], y: [0, 2] }, { x: [5.5, 7.75], y: [0, 2] }, { x: [7.75, 10], y: [0, 3] }]
        b: { kind: chart, xNumbers: [6, 6.5, 7, 7.5, 8], bars: [{ y: [0, 0] }, { y: [0, 0] }, { x: [7, 7.5], y: [0, 3] }, { y: [0, 0] }] }
        d:
            kind: chart
            xRange: [-2.8461937482716, 2.7]
            bars: [{ y: [0, 1] }, { y: [0, 2] }, { y: [0, 2] }, { y: [0, 1] }, { y: [0, 2] }]
        e: { kind: chart, xRange: [2, 9], xNumbers: [2, 3.169, 4.338, 5.507, 6.676, 7.845] }
        f: { kind: chart, bars: [{ x: [1, 1.5], y: [0, 1] }, { x: [1.5, 2], y: [0, 0] }] }
```

```yaml case
name: several numbers for bins are the cut points, and a bin with no values has a bar of no height
doenetML: |
    <chart name="a" type="histogram" bins="0 5 10 20">1 2 3 11 12</chart>
    <chart name="b" type="histogram" bins="0 5 10"/>
    <chart name="e" type="histogram"/>
    <chart name="f" type="histogram" bins="5 5">5 5</chart>
expect:
    renders:
        a:
            kind: chart
            xRange: [0, 20]
            xNumbers: [0, 5, 10, 15, 20]
            yRange: [0, 4]
            bars: [{ x: [0, 5], y: [0, 3] }, { x: [5, 10], y: [0, 0] }, { x: [10, 20], y: [0, 2] }]
            spoken: ["0 to 5, count 3", "5 to 10, count 0", "10 to 20, count 2"]
        b: { kind: chart, bars: [{ x: [0, 5], y: [0, 0] }, { x: [5, 10], y: [0, 0] }] }
        e: { kind: chart, drawn: true, bars: [] }
        f: { kind: chart, xRange: [4, 6], bars: [{ x: [5, 5], y: [0, 2] }] }
```

```yaml case
name: a value on a cut point is in the bin that starts there, or with closed right the one that ends there
doenetML: |
    <chart name="l" type="histogram" bins="0 5 10">0 5 10</chart>
    <chart name="r" type="histogram" bins="0 5 10" closed="right">0 5 10</chart>
    <chart name="e" type="histogram" bins="0 5 5">5</chart>
    <chart name="f" type="histogram" bins="0 0 5" closed="right">0</chart>
expect:
    renders:
        l: { kind: chart, bars: [{ y: [0, 1] }, { y: [0, 2] }] }
        r: { kind: chart, bars: [{ y: [0, 2] }, { y: [0, 1] }] }
        e: { kind: chart, bars: [{ y: [0, 0] }, { y: [0, 1] }] }
        f: { kind: chart, bars: [{ y: [0, 1] }, { y: [0, 0] }] }
```

```yaml case
name: every value is in a bin, however close the values are
doenetML: |
    <chart name="a" type="histogram">111365559.74588975 111365559.70256011 111365559.78202449 111365559.80143051 111365559.6999208</chart>
    <chart name="b" type="histogram"><number>1</number><number>1.0000000000000002</number></chart>
    <chart name="e" type="histogram" bins="4"><number>1</number><number>1.0000000000000002</number></chart>
expect:
    renders:
        a: { kind: chart, bars: [{ y: [0, 3] }, { y: [0, 1] }, { y: [0, 1] }] }
        b: { kind: chart, bars: [{ y: [0, 2] }] }
        e: { kind: chart, bars: [{ y: [0, 2] }] }
```

```yaml case
name: the horizontal axis is numbered at cut points, every few of them when there are many, or at a round step
principle: chart.axes
doenetML: |
    <chart name="a" type="histogram" bins="0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20">1 2 3</chart>
    <chart name="b" type="histogram" xMin="-5" xMax="14" yMax="9">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="d" type="histogram" xMin="-100" xMax="100" yMin="0.5">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="e" type="histogram" bins="6">1013.21 1013.26 1013.29 1013.15 1013.33 1013.16 1013.29 1013.16 1013.17 1013.34 1013.32</chart>
    <setup><list type="number" name="cuts"><sequence from="0" to="2" step="1/3"/></list></setup>
    <chart name="f" type="histogram" bins="$cuts">0.1 0.4 0.5 0.8 1.1 1.2 1.5 1.9</chart>
    <chart name="g" type="histogram" bins="1000000000 1000000001 1000000002.001">1000000000.5 1000000001.5</chart>
    <chart name="h" type="histogram" bins="1000000000 1000000001 1000000002">1000000000.5 1000000001.5</chart>
    <chart name="i" type="histogram" bins="5">1.234567890123456 3 5 7 9.876543210987654</chart>
expect:
    renders:
        a: { kind: chart, xNumbers: [0, 4, 8, 12, 16, 20], bars: [{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}] }
        b: { kind: chart, xRange: [-5, 14], yRange: [0, 9], xNumbers: [-4, -2, 0, 2, 4, 6, 8, 10, 12, 14] }
        d: { kind: chart, xRange: [-100, 100], yRange: [0.5, 6], xNumbers: [-100, -50, 0, 50, 100] }
        e: { kind: chart, xRange: [1013.15, 1013.34], xNumbers: [1013.15, 1013.18166667, 1013.21333333, 1013.245, 1013.27666667, 1013.30833333, 1013.34] }
        f: { kind: chart, xNumbers: [0, 0.333333333333, 0.666666666667, 1, 1.33333333333, 1.66666666667, 2] }
        g: { kind: chart, xNumbers: [1000000000, 1000000000.5, 1000000001, 1000000001.5, 1000000002] }
        h: { kind: chart, xNumbers: [1000000000, 1000000001, 1000000002] }
        i: { kind: chart, xRange: [1.234567890123456, 9.876543210987654], xNumbers: [1.23456789012, 2.96296295430, 4.69135801847, 6.41975308264, 8.14814814681, 9.87654321099] }
```

```yaml case
name: binEdges and binCounts are the cut points and the counts, as binCounts counts them, empty for another type
doenetML: |
    <chart name="c" type="histogram">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="d" type="histogram" bins="0 4 8 12">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="b" type="bar">4 9</chart>
    <chart name="e" type="histogram"/>
    <p name="p">$c.binEdges|$c.binCounts|$c.binEdges[2]|<max>$c.binCounts</max></p>
    <p name="q">$d.binCounts|<binCounts bins="0 4 8 12">2 3 3 4 4 4 5 5 6 9</binCounts></p>
    <p name="r">[$b.binEdges][$b.binCounts][$e.binEdges]</p>
expect:
    showsOf:
        - { name: p, shows: "2, 4, 6, 8, 10|3, 5, 1, 1|4|5" }
        - { name: q, shows: "3, 6, 1|3, 6, 1" }
        - { name: r, shows: "[][][]" }
expectedFailures:
    cells:
        ref: "#5617"
        reason: "a chart has no binEdges or binCounts"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: unexpected error doenet-e0106 at "$c.binEdges"'
            - 'after the load: unexpected error doenet-e0106 at "$c.binCounts"'
            - 'after the load: unexpected error doenet-e0106 at "$c.binEdges[2]"'
            - 'after the load: unexpected error doenet-e0106 at "$c.binCounts"'
            - 'after the load: unexpected error doenet-e0106 at "$d.binCounts"'
            - 'after the load: unexpected error doenet-e0106 at "$b.binEdges"'
            - 'after the load: unexpected error doenet-e0106 at "$b.binCounts"'
            - 'after the load: unexpected error doenet-e0106 at "$e.binEdges"'
```

```yaml case
name: the bins follow the values and a bins a reader changes
doenetML: |
    <mathInput name="last" prefill="9"/><mathInput name="n" prefill="4"/>
    <chart name="a" type="histogram">2 3 3 4 4 4 5 5 6 $last</chart>
    <chart name="b" type="histogram" bins="$n">1 2 3 4 5 6 7 8 9 10</chart>
expect:
    renders:
        a: { kind: chart, bars: [{ x: [2, 4] }, { x: [4, 6] }, { x: [6, 8] }, { x: [8, 10] }] }
        b: { kind: chart, bars: [{ y: [0, 3] }, { y: [0, 2] }, { y: [0, 2] }, { y: [0, 3] }] }
    diagnostics: [{ level: info, marks: "$last" }, { level: info, marks: 'bins="$n"' }]
steps:
    - do: typeMath
      name: last
      value: "29"
      expect: { renders: { a: { kind: chart, bars: [{ x: [0, 10], y: [0, 9] }, { x: [10, 20], y: [0, 0] }, { x: [20, 30], y: [0, 1] }] } } }
    - do: typeMath
      name: n
      value: "5"
      expect: { renders: { b: { kind: chart, bars: [{ x: [1, 2.8], y: [0, 2] }, { y: [0, 2] }, { y: [0, 2] }, { y: [0, 2] }, { x: [8.2, 10], y: [0, 2] }] } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$last"'
            - 'after the load: no info at "bins=\"$n\""'
            - 'after step 1 (typeMath): no info at "$last"'
            - 'after step 1 (typeMath): no info at "bins=\"$n\""'
            - 'after step 2 (typeMath): no info at "$last"'
            - 'after step 2 (typeMath): no info at "bins=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$last"'
            - 'after the load: no info at "bins=\"$n\""'
            - 'after step 1 (typeMath): no info at "$last"'
            - 'after step 1 (typeMath): no info at "bins=\"$n\""'
            - 'after step 2 (typeMath): no info at "$last"'
            - 'after step 2 (typeMath): no info at "bins=\"$n\""'
```

```yaml case
name: a histogram's values are printed above its bars, its legend names its series, and a screen reader says each bin and its count
principle: [chart.printed-values, chart.legend, chart.spoken]
doenetML: |
    <chart name="c" type="histogram" bins="0 5 10 15" displayValues><series><label>heights</label>1 2 3 4 5 6</series></chart>
expect:
    renders:
        c:
            kind: chart
            printed: [{ text: "4", at: [2.5, 4], side: top }, { text: "2", at: [7.5, 2], side: top }, { text: "0", at: [12.5, 0], side: top }]
            legend: { entries: [{ swatch: rectangle, label: heights, color: "#1F5DFF" }] }
            spoken: ["0 to 5, count 4", "5 to 10, count 2", "10 to 15, count 0"]
```

```yaml case
name: a histogram draws its first series, and counts no value that isn't a number, with a warning at each
principle: [chart.series, DIAGNOSTICS-2.1]
doenetML: |
    <chart name="a" type="histogram" bins="0 5 10"><series>1 2 3</series><series><label>B</label>6 7 8 9</series></chart>
    <chart name="b" type="histogram" bins="0 5 10">1 2 <math>x</math></chart>
    <chart name="d" type="histogram" bins="0 5 10">1 2 3 x</chart>
    <chart name="e" type="histogram" bins="0 5 10">1 2 <math>1/0</math></chart>
expect:
    renders:
        a: { kind: chart, bars: [{ y: [0, 3] }, { y: [0, 0] }], legend: null, spoken: ["0 to 5, count 3", "5 to 10, count 0"] }
        b: { kind: chart, bars: [{ y: [0, 2] }, { y: [0, 0] }] }
        d: { kind: chart, bars: [{ y: [0, 3] }, { y: [0, 0] }] }
        e: { kind: chart, bars: [{ y: [0, 2] }, { y: [0, 0] }] }
    diagnostics:
        - { level: warning, marks: "<series><label>B</label>6 7 8 9</series>" }
        - { level: warning, marks: "<math>x</math>" }
        - { level: warning, marks: '<chart name="d" type="histogram" bins="0 5 10">1 2 3 x</chart>' }
        - { level: warning, marks: "<math>1/0</math>" }
expectedFailures:
    js:
        ref: "#5581"
        reason: "the warnings are at the chart"
        fails:
            - 'after the load: no warning at "<series><label>B</label>6 7 8 9</series>"'
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "<math>1/0</math>"'
            - 'after the load: unexpected warning doenet-w0157 at "<chart name=\"a\" type=\"histogram\" bins=\"0 5 10\"><series>1 2 3</series><series><label>B</label>6 7 8 9</series></chart>"'
            - 'after the load: unexpected warning doenet-w0156 at "<chart name=\"b\" type=\"histogram\" bins=\"0 5 10\">1 2 <math>x</math></chart>"'
            - 'after the load: unexpected warning doenet-w0156 at "<chart name=\"e\" type=\"histogram\" bins=\"0 5 10\">1 2 <math>1/0</math></chart>"'
    cells:
        ref: "#5581"
        reason: "one warning, at the chart, and none for the value"
        fails:
            - 'after the load: no warning at "<series><label>B</label>6 7 8 9</series>"'
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "<math>1/0</math>"'
            - 'after the load: unexpected warning doenet-w0157 at "<chart name=\"a\" type=\"histogram\" bins=\"0 5 10\"><series>1 2 3</series><series><label>B</label>6 7 8 9</series></chart>"'
```

```yaml case
name: bins that can't be used is an error at it, and the chart picks its own
principle: DIAGNOSTICS-2.8
doenetML: |
    <chart name="a" type="histogram" bins="2.5">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="b" type="histogram" bins="0">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="d" type="histogram" bins="0 10 5">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="e" type="histogram" bins="0 5 Infinity">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="f" type="histogram" bins="0 x 5">2 3 3 4 4 4 5 5 6 9</chart>
    <chart name="g" type="histogram" bins="1001">2 3 3 4 4 4 5 5 6 9</chart>
expect:
    renders:
        a: { kind: chart, xNumbers: [2, 4, 6, 8, 10] }
        b: { kind: chart, xNumbers: [2, 4, 6, 8, 10] }
        d: { kind: chart, xNumbers: [2, 4, 6, 8, 10] }
        e: { kind: chart, xNumbers: [2, 4, 6, 8, 10] }
        f: { kind: chart, xNumbers: [2, 4, 6, 8, 10] }
        g: { kind: chart, xNumbers: [2, 4, 6, 8, 10] }
    diagnostics:
        - { level: error, marks: 'bins="2.5"' }
        - { level: error, marks: 'bins="0"' }
        - { level: error, marks: 'bins="0 10 5"' }
        - { level: error, marks: 'bins="0 5 Infinity"' }
        - { level: error, marks: 'bins="0 x 5"' }
        - { level: error, marks: 'bins="1001"' }
expectedFailures:
    js:
        ref: "#5582"
        reason: "a warning at the chart"
        fails:
            - 'after the load: no error at "bins=\"2.5\""'
            - 'after the load: no error at "bins=\"0\""'
            - 'after the load: no error at "bins=\"0 10 5\""'
            - 'after the load: no error at "bins=\"0 5 Infinity\""'
            - 'after the load: no error at "bins=\"0 x 5\""'
            - 'after the load: no error at "bins=\"1001\""'
            - 'after the load: unexpected warning doenet-w0158 at "<chart name=\"a\" type=\"histogram\" bins=\"2.5\">2 3 3 4 4 4 5 5 6 9</chart>"'
            - 'after the load: unexpected warning doenet-w0158 at "<chart name=\"b\" type=\"histogram\" bins=\"0\">2 3 3 4 4 4 5 5 6 9</chart>"'
            - 'after the load: unexpected warning doenet-w0159 at "<chart name=\"d\" type=\"histogram\" bins=\"0 10 5\">2 3 3 4 4 4 5 5 6 9</chart>"'
            - 'after the load: unexpected warning doenet-w0159 at "<chart name=\"e\" type=\"histogram\" bins=\"0 5 Infinity\">2 3 3 4 4 4 5 5 6 9</chart>"'
            - 'after the load: unexpected warning doenet-w0159 at "<chart name=\"f\" type=\"histogram\" bins=\"0 x 5\">2 3 3 4 4 4 5 5 6 9</chart>"'
            - 'after the load: unexpected warning doenet-w0158 at "<chart name=\"g\" type=\"histogram\" bins=\"1001\">2 3 3 4 4 4 5 5 6 9</chart>"'
    cells:
        ref: "#5582"
        reason: "a warning, not an error"
        fails:
            - 'after the load: no error at "bins=\"2.5\""'
            - 'after the load: no error at "bins=\"0\""'
            - 'after the load: no error at "bins=\"0 10 5\""'
            - 'after the load: no error at "bins=\"0 5 Infinity\""'
            - 'after the load: no error at "bins=\"0 x 5\""'
            - 'after the load: no error at "bins=\"1001\""'
            - 'after the load: unexpected warning doenet-w0158 at "bins=\"2.5\""'
            - 'after the load: unexpected warning doenet-w0158 at "bins=\"0\""'
            - 'after the load: unexpected warning doenet-w0159 at "bins=\"0 10 5\""'
            - 'after the load: unexpected warning doenet-w0159 at "bins=\"0 5 Infinity\""'
            - 'after the load: unexpected warning doenet-w0159 at "bins=\"0 x 5\""'
            - 'after the load: unexpected warning doenet-w0158 at "bins=\"1001\""'
```

```yaml case
name: categories and barWidth on a histogram do nothing, a warning at each
principle: [chart.categories, DIAGNOSTICS-2.8]
doenetML: |
    <chart name="c" type="histogram" categories="North South" barWidth="0.5">1 2 3</chart><p name="p">[$c.categories]</p>
expect:
    renders: { c: { kind: chart, bars: [{ x: [1, 2] }, { x: [2, 3] }] } }
    showsOf: [{ name: p, shows: "[]" }]
    diagnostics: [{ level: warning, marks: 'categories="North South"' }, { level: warning, marks: 'barWidth="0.5"' }]
expectedFailures:
    js:
        ref: "#5581"
        reason: "the warnings are at the chart"
        fails:
            - 'after the load: no warning at "categories=\"North South\""'
            - 'after the load: no warning at "barWidth=\"0.5\""'
            - 'after the load: unexpected warning doenet-w0160 at "<chart name=\"c\" type=\"histogram\" categories=\"North South\" barWidth=\"0.5\">1 2 3</chart>"'
            - 'after the load: unexpected warning doenet-w0161 at "<chart name=\"c\" type=\"histogram\" categories=\"North South\" barWidth=\"0.5\">1 2 3</chart>"'
```

```yaml case
name: a value outside the cut points written is in no bin, an info at it, or at the chart for text
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart name="a" type="histogram" bins="0 5 10">1 2 <number>25</number></chart>
    <chart name="b" type="histogram" bins="0 5 10">1 2 25</chart>
expect:
    renders:
        a: { kind: chart, bars: [{ y: [0, 2] }, { y: [0, 0] }] }
        b: { kind: chart, bars: [{ y: [0, 2] }, { y: [0, 0] }] }
    diagnostics:
        - { level: info, marks: "<number>25</number>" }
        - { level: info, marks: '<chart name="b" type="histogram" bins="0 5 10">1 2 25</chart>' }
expectedFailures:
    js:
        ref: "#5585"
        reason: "the info for a value in a tag is at the chart"
        fails:
            - 'after the load: no info at "<number>25</number>"'
            - 'after the load: unexpected info doenet-i0052 at "<chart name=\"a\" type=\"histogram\" bins=\"0 5 10\">1 2 <number>25</number></chart>"'
    cells:
        ref: "#5585"
        reason: "no info"
        fails:
            - 'after the load: no info at "<number>25</number>"'
            - 'after the load: no info at "<chart name=\"b\" type=\"histogram\" bins=\"0 5 10\">1 2 25</chart>"'
```

```yaml case
name: a bound that isn't whole numbers the counts in fractions, and one that leaves fewer than two cut points in view numbers the axis at a round step
principle: chart.axes
doenetML: |
    <chart name="a" type="histogram" bins="0 5 10" yMax="2.5">1 2</chart>
    <chart name="b" type="histogram" bins="0 10 20" xMin="5" xMax="15">1 12</chart>
expect:
    renders:
        a: { kind: chart, yNumbers: [0, 0.5, 1, 1.5, 2, 2.5] }
        b: { kind: chart, xNumbers: [6, 8, 10, 12, 14] }
```

### chart.printed-values: `displayValues` prints each value beside what is drawn for it

**Statement.** With `displayValues`, each value is printed beside its mark, unless the mark lies
wholly past a bound (chart.axes): above a bar, below a
negative one, above a point, whether or not a line chart draws its points, and at the rim of a pie's slice, outside it. A bar cut off at the end it runs to has its value at that
edge, inside the chart: below the top edge, or above the bottom one for a negative bar. A histogram prints the count of each bin above its bar, 0 for
a bin with no values, and a box plot prints nothing (chart.boxes). In a stacked chart each is at the end of its own part of the bar, over
whatever is drawn there. Without it, a chart prints no values.

A pie's slices are named by its `categories`, or by their numbers, in its legend; with no legend,
the names are at the rim, each with its value after it in parentheses when `displayValues` is
written. A name is on the side of the pie its slice is on.

```yaml case
name: a value is printed above its bar or point, and below a negative bar
doenetML: |
    <chart name="a" type="bar" displayValues>41 -5</chart>
    <chart name="n" type="bar">41 -5</chart>
    <chart name="g" type="bar" displayValues><series>4 -5</series><series>3 6</series></chart>
    <chart name="l" type="line" displayValues markers="false"><series x="1 2 3">4 9 2</series></chart>
    <chart name="s" type="bar" layout="stacked" displayValues><series>4</series><series>3</series><series>-2</series></chart>
expect:
    renders:
        a: { kind: chart, printed: [{ text: "41", at: [1, 41], side: top }, { text: "-5", at: [2, -5], side: bottom }] }
        n: { kind: chart, printed: [] }
        g:
            kind: chart
            printed:
                - { text: "4", at: [0.8, 4], side: top }
                - { text: "-5", at: [1.8, -5], side: bottom }
                - { text: "3", at: [1.2, 3], side: top }
                - { text: "6", at: [2.2, 6], side: top }
        l:
            kind: chart
            points: []
            printed: [{ text: "4", at: [1, 4], side: top }, { text: "9", at: [2, 9], side: top }, { text: "2", at: [3, 2], side: top }]
        s:
            kind: chart
            printed: [{ text: "4", at: [1, 4], side: top }, { text: "3", at: [1, 7], side: top }, { text: "-2", at: [1, -2], side: bottom }]
```

```yaml case
name: a pie's names are in its legend, or at the rim with none, each on its slice's side, its value in parentheses
principle: [chart.legend, chart.categories]
doenetML: |
    <chart name="g" type="pie" categories="A B C D">4 4 4 4</chart>
    <chart name="r" type="pie" categories="A B C D" legend="false">4 4 4 4</chart>
    <chart name="v" type="pie" categories="A B C D" displayValues>4 4 4 4</chart>
    <chart name="w" type="pie" categories="A B" legend="false" displayValues>7 7</chart>
    <chart name="o" type="pie" categories="A B C D E F G H" legend="false">1 1 1 1 1 1 1 1</chart>
expect:
    renders:
        g: { kind: chart, legend: { entries: [{ label: A }, { label: B }, { label: C }, { label: D }] }, printed: [] }
        r:
            kind: chart
            legend: null
            printed: [{ text: A, side: upperright }, { text: B, side: lowerright }, { text: C, side: lowerleft }, { text: D, side: upperleft }]
        v: { kind: chart, printed: [{ text: "4", side: upperright }, { text: "4", side: lowerright }, { text: "4", side: lowerleft }, { text: "4", side: upperleft }] }
        w: { kind: chart, printed: [{ text: "A (7)", at: [1, 0], side: right }, { text: "B (7)", at: [-1, 0], side: left }] }
        o:
            kind: chart
            printed:
                - { text: A, side: top }
                - { text: B, side: upperright }
                - { text: C, side: right }
                - { text: D, side: lowerright }
                - { text: E, side: bottom }
                - { text: F, side: lowerleft }
                - { text: G, side: left }
                - { text: H, side: upperleft }
```

```yaml case
name: the value of a bar cut off at the end it runs to is printed at that edge, inside the chart
doenetML: |
    <chart name="a" type="bar" yMax="5" displayValues>4 9</chart>
    <chart name="b" type="bar" yMin="-5" displayValues>-8 3</chart>
expect:
    renders:
        a: { kind: chart, printed: [{ text: "4", at: [1, 4], side: top }, { text: "9", at: [2, 5], side: bottom }] }
        b: { kind: chart, printed: [{ text: "-8", at: [1, -5], side: top }, { text: "3", at: [2, 3], side: top }] }
expectedFailures:
    js:
        ref: "#5585"
        reason: "it is printed where the whole bar would end"
        fails:
            - 'after the load: renders a: printed[2].at is [2,9], expected [2,5]'
            - 'after the load: renders a: printed[2].side is "top", expected "bottom"'
            - 'after the load: renders b: printed[1].at is [1,-8], expected [1,-5]'
            - 'after the load: renders b: printed[1].side is "bottom", expected "top"'
    cells:
        ref: "#5585"
        reason: "it is printed where the whole bar would end"
        fails:
            - 'after the load: renders a: printed[2].at is [2,9], expected [2,5]'
            - 'after the load: renders a: printed[2].side is "top", expected "bottom"'
            - 'after the load: renders b: printed[1].at is [1,-8], expected [1,-5]'
            - 'after the load: renders b: printed[1].side is "bottom", expected "top"'
```

### chart.spoken: a screen reader steps through a chart's marks, each by its name and its value

**Statement.** A reader with a screen reader can step through what a chart draws: each bar, slice,
and point over a position by the position's name and its value (`North: 41`), and each point at an
`x` by its two numbers (`1, 4`). A bar or a box plot's box wholly past a bound, or a point past one, isn't said. A chart that draws several series has them as a level of its own, each by
its label, or by its place, as `series 2`, when it has none or one with no text in it
(DIAGNOSTICS-1.3), with its marks in it. A line chart that draws no points has one stop for each
line, its series' label or place. A box is said by its label, or its number with none, and its five-number
summary, and an outlier by the same name and its value; a histogram's bar by its bin and its count.

```yaml case
name: each mark is said by its name and its value, or by its two numbers
doenetML: |
    <chart name="b" type="bar" categories="North South">41 63</chart>
    <chart name="p" type="pie">3 5</chart>
    <chart name="s" type="scatter"><series x="1 2">4 9</series></chart>
    <chart name="l" type="line" categories="A B">4 9</chart>
expect:
    renders:
        b: { kind: chart, spoken: ["North: 41", "South: 63"] }
        p: { kind: chart, spoken: ["1: 3", "2: 5"] }
        s: { kind: chart, spoken: ["1, 4", "2, 9"] }
        l: { kind: chart, spoken: ["A: 4", "B: 9"] }
```

```yaml case
name: a box is said by its five-number summary, and each outlier by its value
principle: chart.boxes
doenetML: |
    <chart name="a" type="box"><series><label>A</label>44 55 58 60 62 65 66 70 72 96</series></chart>
    <chart name="b" type="box"><series><label>morning</label>1 2 3 4 5 6</series><series>7</series></chart>
expect:
    renders:
        a:
            kind: chart
            spoken: ["A: minimum 44, first quartile 58.5, median 63.5, third quartile 69, maximum 96", "A: outlier 96"]
        b:
            kind: chart
            spoken:
                - { series: morning, marks: ["morning: minimum 1, first quartile 2.25, median 3.5, third quartile 4.75, maximum 6"] }
                - { series: series 2, marks: ["2: minimum 7, first quartile 7, median 7, third quartile 7, maximum 7"] }
```

```yaml case
name: several series are a level of their own, each by its label or its place, and a line with no points is one stop
doenetML: |
    <chart name="b" type="bar"><series><label>2024</label>4 9</series><series>6</series></chart>
    <chart name="l" type="line" markers="false"><series x="1 2"><label>a</label>4 9</series></chart>
    <chart name="m" type="line" markers="false">4 9</chart>
    <chart name="n" type="line" markers="false"><series><label>a</label>4 9</series><series>5 6</series></chart>
expect:
    renders:
        b: { kind: chart, spoken: [{ series: "2024", marks: ["1: 4", "2: 9"] }, { series: series 2, marks: ["1: 6"] }] }
        l: { kind: chart, spoken: [a] }
        m: { kind: chart, spoken: [series 1] }
        n: { kind: chart, spoken: [{ series: a, marks: [a] }, { series: series 2, marks: [series 2] }] }
```

```yaml case
name: a series whose label is empty or only spaces is said by its place, and has no legend entry
principle: chart.legend
doenetML: |
    <chart name="b" type="bar"><series><label>a</label>4</series><series><label> </label>5</series><series><label/>6</series></chart>
    <chart name="l" type="line" markers="false"><series><label> </label>5 6</series></chart>
expect:
    renders:
        b:
            kind: chart
            legend: { entries: [{ label: a }] }
            spoken: [{ series: a, marks: ["1: 4"] }, { series: series 2, marks: ["1: 5"] }, { series: series 3, marks: ["1: 6"] }]
        l: { kind: chart, legend: null, spoken: [series 1] }
expectedFailures:
    cells:
        ref: "#5612"
        reason: "a label of only spaces is said as a space"
        fails:
            - 'after the load: renders b: spoken'
            - 'after the load: renders l: spoken'
```

```yaml case
name: a box wholly past a bound isn't said
principle: chart.boxes
doenetML: <chart name="c" type="box" yMin="0" yMax="10">44 55 58 60 62 65 66 70 72 96</chart>
expect:
    renders: { c: { kind: chart, boxes: [], spoken: [] } }
    diagnostics:
        [
            {
                level: info,
                marks: '<chart name="c" type="box" yMin="0" yMax="10">44 55 58 60 62 65 66 70 72 96</chart>',
            },
        ]
expectedFailures:
    js:
        ref: "#5585"
        reason: "it is said, and there is no info"
        fails:
            - 'after the load: no info at "<chart name=\"c\" type=\"box\" yMin=\"0\" yMax=\"10\">44 55 58 60 62 65 66 70 72 96</chart>"'
            - 'after the load: renders c: spoken is ["1: minimum 44, first quartile 58.5, median 63.5, third quartile 69, maximum 96"], expected []'
    cells:
        ref: "#5585"
        reason: "it is said, and there is no info"
        fails:
            - 'after the load: no info at "<chart name=\"c\" type=\"box\" yMin=\"0\" yMax=\"10\">44 55 58 60 62 65 66 70 72 96</chart>"'
            - 'after the load: renders c: spoken is ["1: minimum 44, first quartile 58.5, median 63.5, third quartile 69, maximum 96"], expected []'
```

### chart.size: a chart is as wide as a graph of its `size`, and one and a half times as wide as tall

**Statement.** A chart's `size` and `width` give it the width they give a graph (graph.size), and its
height is its width over its `aspectRatio`; what each is unless written is in chart.settings. An
`aspectRatio` that isn't a positive number is an error at it, read as not written (DIAGNOSTICS-2.8).

```yaml case
name: a chart's width is its size's, and its shape its aspect ratio
doenetML: |
    <chart name="a" type="bar">4</chart>
    <chart name="b" type="bar" size="tiny" aspectRatio="2">4</chart>
    <chart name="d" type="pie" size="small" aspectRatio="1/2">4</chart>
    <chart name="e" type="line" width="600px">4 9</chart>
expect:
    renders:
        a: { kind: chart, width: 425px, aspectRatio: 1.5 }
        b: { kind: chart, width: 70px, aspectRatio: 2, bars: [{ y: [0, 4] }] }
        d: { kind: chart, width: 255px, aspectRatio: 0.5 }
        e: { kind: chart, width: 595px }
```

```yaml case
name: an aspectRatio that isn't a positive number is an error at it, and the chart has the default shape
principle: DIAGNOSTICS-2.8
doenetML: |
    <chart name="a" type="bar" aspectRatio="0">4</chart>
    <chart name="b" type="bar" aspectRatio="-2">4</chart>
    <chart name="d" type="bar" aspectRatio="x">4</chart>
expect:
    renders:
        a: { kind: chart, aspectRatio: 1.5 }
        b: { kind: chart, aspectRatio: 1.5 }
        d: { kind: chart, aspectRatio: 1.5 }
    diagnostics:
        - { level: error, marks: 'aspectRatio="0"' }
        - { level: error, marks: 'aspectRatio="-2"' }
        - { level: error, marks: 'aspectRatio="x"' }
expectedFailures:
    js:
        ref: "#5582"
        reason: "no error"
        fails:
            - 'after the load: no error at "aspectRatio=\"0\""'
            - 'after the load: no error at "aspectRatio=\"-2\""'
            - 'after the load: no error at "aspectRatio=\"x\""'
    cells:
        ref: "#5582"
        reason: "no error for a number that isn't positive"
        fails:
            - 'after the load: no error at "aspectRatio=\"0\""'
            - 'after the load: no error at "aspectRatio=\"-2\""'
```

## Settings and the legend

### chart.settings: a setting written on a chart is its property, or the default where it isn't written

**Statement.** `displayValues`, `size`, `aspectRatio`, `layout`, `markers` and `legend` are
properties of a chart with the attribute's value, or its default where it isn't written
(PROPERTIES-2.1): `displayValues` false, `size` `medium`, `aspectRatio` 1.5, `layout` `grouped`,
`markers` true and `legend` true. `legendPosition` is as documented, `outsideBottom` written so.
`barWidth` is a fraction of a bar's slot, above 0 and at most 1, and another number is an error at the
attribute (DIAGNOSTICS-2.8); from a value that can change, it is an info there, at load
(DIAGNOSTICS-2.9). A chart has no `numValues`. A setting the type doesn't draw with does nothing, a
warning at it (DIAGNOSTICS-2.8): `barWidth` and `layout` are a bar chart's, `markers` a line chart's, `bins` and `closed` a histogram's,
a pie has no bounds, a horizontal axis with names has no `xMin` or `xMax`, and one with numbers no
`categories`.

```yaml case
name: settings written and left to their defaults
doenetML: |
    <chart name="c" type="bar" displayValues size="large" aspectRatio="2" legend="false"><shortDescription>A</shortDescription>4</chart>
    <chart name="d" type="line"><shortDescription>B</shortDescription>4 5</chart>
    <p name="p">$c.displayValues $c.size $c.aspectRatio $c.legend|$d.displayValues $d.size $d.aspectRatio $d.layout $d.markers $d.legend</p>
expect:
    showsOf: [{ name: p, shows: "true large 2 false|false medium 1.5 grouped true true" }]
```

```yaml case
name: legendPosition reads back as documented, and a chart has no numValues
principle: DIAGNOSTICS-2.7
doenetML: |
    <chart type="bar" name="c" legendPosition="outsideBottom"><shortDescription>S</shortDescription>1 2</chart><p name="p">$c.legendPosition [$c.numValues]</p>
expect: { showsOf: [{ name: p, shows: "outsideBottom [⟦⟧]" }], diagnostics: [{ level: error, marks: $c.numValues }] }
expectedFailures:
    js:
        ref: "#5250"
        reason: "legendPosition is outsidebottom"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5250"
        reason: "numValues is a property"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$c.numValues"'
```

```yaml case
name: a barWidth outside (0, 1] is an error at it
principle: DIAGNOSTICS-2.8
doenetML: |
    <chart name="a" type="bar" barWidth="5"><shortDescription>S</shortDescription>4 9</chart>
    <chart name="b" type="bar" barWidth="0"><shortDescription>S</shortDescription>4 9</chart>
    <chart name="c" type="bar" barWidth="-0.5"><shortDescription>S</shortDescription>4 9</chart>
expect:
    renders:
        a: { kind: chart, bars: [{ x: [0.6, 1.4] }, {}] }
        b: { kind: chart, bars: [{ x: [0.6, 1.4] }, {}] }
        c: { kind: chart, bars: [{ x: [0.6, 1.4] }, {}] }
    references: [{ ref: $a.barWidth, value: 0.8 }]
    diagnostics:
        - { level: error, marks: 'barWidth="5"' }
        - { level: error, marks: 'barWidth="0"' }
        - { level: error, marks: 'barWidth="-0.5"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the chart"
        fails:
            - 'after the load: no error at "barWidth=\"5\""'
            - 'after the load: no error at "barWidth=\"0\""'
            - 'after the load: no error at "barWidth=\"-0.5\""'
            - 'after the load: unexpected warning doenet-w0143 at "<chart name=\"a\" type=\"bar\" barWidth=\"5\"><shortDescription>S</shortDescription>4 9</chart>"'
            - 'after the load: unexpected warning doenet-w0143 at "<chart name=\"b\" type=\"bar\" barWidth=\"0\"><shortDescription>S</shortDescription>4 9</chart>"'
            - 'after the load: unexpected warning doenet-w0143 at "<chart name=\"c\" type=\"bar\" barWidth=\"-0.5\"><shortDescription>S</shortDescription>4 9</chart>"'
    cells:
        ref: "#5234"
        reason: "a warning at the chart"
        fails:
            - 'after the load: no error at "barWidth=\"5\""'
            - 'after the load: no error at "barWidth=\"0\""'
            - 'after the load: no error at "barWidth=\"-0.5\""'
            - 'after the load: unexpected warning doenet-w0143 at "<chart name=\"a\" type=\"bar\" barWidth=\"5\"><shortDescription>S</shortDescription>4 9</chart>"'
            - 'after the load: unexpected warning doenet-w0143 at "<chart name=\"b\" type=\"bar\" barWidth=\"0\"><shortDescription>S</shortDescription>4 9</chart>"'
            - 'after the load: unexpected warning doenet-w0143 at "<chart name=\"c\" type=\"bar\" barWidth=\"-0.5\"><shortDescription>S</shortDescription>4 9</chart>"'
```

```yaml case
name: a barWidth from an input, which may be outside (0, 1], is an info at it at load
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="w" prefill="0.5"/><chart type="bar" barWidth="$w"><shortDescription>S</shortDescription>4</chart>
expect:
    diagnostics:
        - { level: info, marks: 'barWidth="$w"' }
steps:
    - { do: typeMath, name: w, value: "5", expect: {} }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load, only one at the chart while the value is out of range"
        fails:
            - 'no info at "barWidth=\"$w\""'
            - 'after step 1 (typeMath): unexpected info doenet-w0143 at "<chart type=\"bar\" barWidth=\"$w\"><shortDescription>S</shortDescription>4</chart>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "barWidth=\"$w\""'
```

```yaml case
name: a setting the chart doesn't draw with is a warning at it
principle: DIAGNOSTICS-2.8
doenetML: |
    <chart name="p" type="pie" layout="stacked">1 1</chart>
    <chart name="b" type="bar" xMin="-9">1 1</chart>
    <chart name="s" type="scatter" categories="A B"><series x="1 2">1 1</series></chart>
    <chart name="m" type="bar" markers="false">1 1</chart>
    <chart name="w" type="line" barWidth="0.5">1 1</chart>
    <chart name="q" type="pie" yMax="5">1 1</chart>
    <chart name="h" type="bar" bins="3" closed="right">1 1</chart>
expect:
    renders:
        p: { kind: chart, slices: [{ from: 0, to: 180 }, { from: 180, to: 360 }] }
        b: { kind: chart, xRange: [0, 3] }
        s: { kind: chart, xNames: null, xNumbers: [0, 1, 2, 3] }
        q: { kind: chart, yRange: null, slices: [{ from: 0, to: 180 }, { from: 180, to: 360 }] }
    diagnostics:
        - { level: warning, marks: 'layout="stacked"' }
        - { level: warning, marks: 'xMin="-9"' }
        - { level: warning, marks: 'categories="A B"' }
        - { level: warning, marks: 'markers="false"' }
        - { level: warning, marks: 'barWidth="0.5"' }
        - { level: warning, marks: 'yMax="5"' }
        - { level: warning, marks: 'bins="3"' }
        - { level: warning, marks: 'closed="right"' }
expectedFailures:
    js:
        ref: "#5583"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "layout=\"stacked\""'
            - 'after the load: no warning at "xMin=\"-9\""'
            - 'after the load: no warning at "categories=\"A B\""'
    cells:
        ref: "#5583, #5089"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "layout=\"stacked\""'
            - 'after the load: no warning at "xMin=\"-9\""'
            - 'after the load: no warning at "categories=\"A B\""'
            - 'after the load: no warning at "markers=\"false\""'
            - 'after the load: no warning at "barWidth=\"0.5\""'
            - 'after the load: no warning at "yMax=\"5\""'
            - 'after the load: no warning at "bins=\"3\""'
            - 'after the load: no warning at "closed=\"right\""'
```

### chart.legend: a legend is drawn when a series has a label, unless `legend` is false; `showLegend` says whether it is

**Statement.** A chart draws a legend when at least one of the series it draws something
for has a `<label>` with text in it, unless `legend` is false; a box plot has none (chart.boxes). `$c.showLegend` says whether a legend is drawn.
A series with no values draws none, so a chart whose only labeled
series is empty has no legend, and so has one whose only values aren't numbers. The legend has an
entry for each labeled series something is drawn for, so none for one whose bars all lie wholly past
a bound, in order: its label beside a swatch in the
color it is drawn in, a line for a line chart and a box for the others. A pie's names its slices, by
their names, so it has one whenever a slice is drawn.

`legendPosition` places it: `outsideRight`, the default, beside the chart, `outsideBottom` below
it, or in a corner of the drawing, `upperRight`, `upperLeft`, `lowerRight` or `lowerLeft`.

```yaml case
name: showLegend is true for a labeled series, false for unlabeled ones or legend false
doenetML: |
    <chart type="bar" name="named"><shortDescription>A</shortDescription><series><label>2024</label>4</series></chart>
    <chart type="bar" name="unnamed"><shortDescription>B</shortDescription><series>4</series><series>9</series></chart>
    <chart type="bar" name="off" legend="false"><shortDescription>C</shortDescription><series><label>2024</label>4</series></chart>
    <p name="p">$named.showLegend $unnamed.showLegend $off.showLegend</p>
expect:
    showsOf: [{ name: p, shows: "true false false" }]
```

```yaml case
name: a chart whose only labeled series is empty has no legend
doenetML: |
    <chart type="bar" name="c"><shortDescription>S</shortDescription><series><label>a</label></series><series>4 9</series></chart><p name="p">$c.showLegend</p>
expect: { showsOf: [{ name: p, shows: "false" }], diagnostics: [] }
```

```yaml case
name: the legend has an entry for each labeled series drawn, in its color, a line's by a line
principle: chart.series-style
doenetML: |
    <chart name="b" type="bar"><series><label>one</label>4</series><series>9</series><series><label>rate <m>x^2</m></label>5</series></chart>
    <chart name="l" type="line"><series x="1 2"><label>first</label>4 9</series></chart>
    <chart name="s" type="scatter"><series x="1 2"><label>first</label>4 9</series></chart>
    <chart name="p" type="pie" categories="A B">1 1</chart>
    <chart name="e" type="pie">0 1</chart>
    <chart name="u" type="bar">4 9</chart>
    <chart name="off" type="bar" legend="false"><series><label>one</label>4</series></chart>
expect:
    renders:
        b:
            kind: chart
            legend:
                position: outsideright
                entries: [{ swatch: rectangle, label: one, color: "#1F5DFF" }, { swatch: rectangle, label: 'rate \(x^2\)', color: "#A6510C" }]
        l: { kind: chart, legend: { entries: [{ swatch: line, label: first, color: "#1F5DFF" }] } }
        s: { kind: chart, legend: { entries: [{ swatch: rectangle, label: first }] } }
        p: { kind: chart, legend: { entries: [{ swatch: rectangle, label: A, color: "#1F5DFF" }, { label: B, color: "#D4042D" }] } }
        e: { kind: chart, legend: { entries: [{ label: "2" }] } }
        u: { kind: chart, legend: null }
        off: { kind: chart, legend: null }
```

```yaml case
name: showLegend is true for a pie with a slice, and false for one with none or legend false, and for a labeled series whose values aren't numbers
principle: [chart.values, chart.slices]
doenetML: |
    <chart name="c" type="bar"><series><label>a</label><math>x</math></series></chart>
    <chart name="d" type="pie">1 1</chart><chart name="e" type="pie"/>
    <chart name="f" type="pie" legend="false">1 1</chart><chart name="z" type="pie">0 0</chart>
    <p name="p">$c.showLegend $d.showLegend $e.showLegend $f.showLegend $z.showLegend</p>
expect:
    renders: { c: { kind: chart, bars: [], legend: null }, d: { kind: chart, legend: {} }, e: { kind: chart, legend: null } }
    showsOf: [{ name: p, shows: "false true false false false" }]
    diagnostics: [{ level: warning, marks: "<math>x</math>" }, { level: warning, marks: '<chart name="z" type="pie">0 0</chart>' }]
expectedFailures:
    js:
        ref: "#5250"
        reason: "the warning is at the chart"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: unexpected warning doenet-w0144 at "<chart name=\"c\" type=\"bar\"><series><label>a</label><math>x</math></series></chart>"'
    cells:
        ref: "#5250, #5584"
        reason: "no warning, and showLegend is false for a pie and true for a series with nothing drawn"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "<math>x</math>"'
```

```yaml case
name: legendPosition places the legend beside the chart, below it or in a corner
doenetML: |
    <chart name="b" type="bar" legendPosition="outsideBottom"><series><label>a</label>4</series></chart>
    <chart name="ur" type="bar" legendPosition="upperRight"><series><label>a</label>4</series></chart>
    <chart name="ul" type="bar" legendPosition="upperLeft"><series><label>a</label>4</series></chart>
    <chart name="lr" type="bar" legendPosition="lowerRight"><series><label>a</label>4</series></chart>
    <chart name="ll" type="pie" legendPosition="lowerLeft">4 9</chart>
    <chart name="tiny" type="bar" size="tiny"><series><label>a label longer than the chart is wide</label>4</series></chart>
    <chart name="long" type="bar"><series><label>a label much longer than a chart of the usual size is wide, which covers all of it</label>4</series></chart>
expect:
    renders:
        b: { kind: chart, legend: { position: outsidebottom } }
        ur: { kind: chart, legend: { position: upperright } }
        ul: { kind: chart, legend: { position: upperleft } }
        lr: { kind: chart, legend: { position: lowerright } }
        ll: { kind: chart, legend: { position: lowerleft } }
        tiny: { kind: chart, legend: { position: outsideright } }
        long: { kind: chart, legend: { position: outsideright } }
```

```yaml case
name: a histogram whose labeled series has no values has its bins and no legend
principle: chart.bins
doenetML: |
    <chart name="c" type="histogram" bins="0 5 10"><series><label>a</label></series></chart><p name="p">$c.showLegend</p>
expect:
    renders: { c: { kind: chart, bars: [{ y: [0, 0] }, { y: [0, 0] }], legend: null } }
    showsOf: [{ name: p, shows: "false" }]
expectedFailures:
    js:
        ref: "#5585"
        reason: "a legend for a series with no values"
        fails:
            - 'after the load: p shows'
            - 'after the load: renders c: legend is {"position":"outsideright","entries":[{"swatch":"rectangle","label":"a","color":"#1f5dff"}]}, expected null'
    cells:
        ref: "#5585"
        reason: "a legend for a series with no values"
        fails:
            - 'after the load: renders c: legend is {"position":"outsideright","entries":[{"swatch":"rectangle","label":"a","color":"#1f5dff"}]}, expected null'
```

### chart.series-style: the series take consecutive style numbers from the chart's, unless one writes its own

**Statement.** A chart's series are drawn in consecutive styles: the first series in the chart's
`styleNumber` (1 unless written), the next in the one after it, and so on, by their place among
the chart's children, so hiding one doesn't change the others'. A series with a `styleNumber` of
its own keeps it. `$s.styleNumber` is the style a series is drawn in: its bars, its points, its line
and its entry in the legend are in that style's color. A pie, which draws one series, takes a style
for each slice: the first in the series' style, the next in the one after it. A value of 0, though
it has no slice, takes a style, so the slices after it keep their colors when it changes; a value
that is no share (chart.slices) takes none.

```yaml case
name: the series are numbered on from the chart's style, and a written one is kept
doenetML: |
    <chart type="bar" name="c" styleNumber="2">
        <shortDescription>A</shortDescription>
        <series name="s1">4</series><series name="s2">6</series><series name="s3" styleNumber="6">1</series>
    </chart>
    <chart type="bar" name="d">
        <shortDescription>B</shortDescription>
        <series name="t1">4</series><series name="t2" hide>9</series><series name="t3">2</series>
    </chart>
    <p name="p">$s1.styleNumber $s2.styleNumber $s3.styleNumber|$t1.styleNumber $t2.styleNumber $t3.styleNumber</p>
expect:
    showsOf: [{ name: p, shows: "2 3 6|1 2 3" }]
```

```yaml case
name: each series is drawn in its style's color, a series a repeat makes too
doenetML: |
    <chart name="c" type="bar" styleNumber="2"><series>4</series><series hide>9</series><series styleNumber="1">1</series><series>1</series></chart>
    <chart name="l" type="line"><series x="1 2">4 9</series><series x="1 2">5 5</series></chart>
    <chart name="r" type="bar"><repeat for="1 2 3" valueName="v"><series>$v</series></repeat></chart>
expect:
    renders:
        c: { kind: chart, bars: [{ y: [0, 4], color: "#D4042D" }, { y: [0, 1], color: "#1F5DFF" }, { y: [0, 1], color: black }] }
        l: { kind: chart, points: [{ color: "#1F5DFF" }, {}, { color: "#D4042D" }, {}], lines: [{ color: "#1F5DFF" }, { color: "#D4042D" }] }
        r: { kind: chart, bars: [{ color: "#1F5DFF" }, { color: "#D4042D" }, { color: "#A6510C" }] }
```

```yaml case
name: a pie's slices take consecutive styles from its series', a 0 keeping its place and a value that is no share none
principle: chart.slices
doenetML: |
    <chart name="a" type="pie">4 5 6</chart>
    <chart name="b" type="pie" styleNumber="2">1 1</chart>
    <chart name="d" type="pie"><series styleNumber="4">1 1</series></chart>
    <chart name="z" type="pie">4 0 6</chart>
    <chart name="n" type="pie"><number>4</number><number>-1</number><math>1/0</math><number>6</number></chart>
expect:
    renders:
        a: { kind: chart, slices: [{ color: "#1F5DFF" }, { color: "#D4042D" }, { color: "#A6510C" }] }
        b: { kind: chart, slices: [{ color: "#D4042D" }, { color: "#A6510C" }] }
        d: { kind: chart, slices: [{ color: "#644CD6" }, { color: black }] }
        z: { kind: chart, slices: [{ color: "#1F5DFF" }, { color: "#A6510C" }] }
        n: { kind: chart, slices: [{ from: 0, to: 144, color: "#1F5DFF" }, { from: 144, to: 360, color: "#D4042D" }] }
    diagnostics: [{ level: warning, marks: "<number>-1</number>" }, { level: warning, marks: "<math>1/0</math>" }]
expectedFailures:
    js:
        ref: "#5581"
        reason: "the warnings are at the chart"
        fails:
            - 'after the load: no warning at "<number>-1</number>"'
            - 'after the load: no warning at "<math>1/0</math>"'
            - 'after the load: unexpected warning doenet-w0149 at "<chart name=\"n\" type=\"pie\"><number>4</number><number>-1</number><math>1/0</math><number>6</number></chart>"'
            - 'after the load: unexpected warning doenet-w0150 at "<chart name=\"n\" type=\"pie\"><number>4</number><number>-1</number><math>1/0</math><number>6</number></chart>"'
    cells:
        ref: "#5581"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<number>-1</number>"'
            - 'after the load: no warning at "<math>1/0</math>"'
```

### chart.axis-labels: an `<xLabel>` and a `<yLabel>` label the chart's axes, and aren't values

**Statement.** An `<xLabel>` or a `<yLabel>` in a chart labels its horizontal or vertical axis, and
isn't one of its values. `$c.xLabel` and `$c.yLabel` are the labels' text, as a graph's are
(`xLabel.content`, `yLabel.content`), empty where none is written. A pie has no axes, so an
`<xLabel>` or a `<yLabel>` in one does nothing, whatever its text comes from: a warning at the label
(DIAGNOSTICS-2.1).

```yaml case
name: the axis labels are the chart's properties, empty with none
doenetML: |
    <chart name="c" type="line">
        <shortDescription>A</shortDescription>
        <xLabel>trial</xLabel><yLabel>value</yLabel>
        1 2
    </chart>
    <chart name="d" type="line"><shortDescription>B</shortDescription>1 2</chart>
    <chart name="e" type="bar"><shortDescription>C</shortDescription><yLabel>mass <m>m^2</m></yLabel>1 2</chart>
    <p name="p">$c.xLabel|$c.yLabel|$c.values|[$d.xLabel][$d.yLabel]</p>
expect:
    showsOf: [{ name: p, shows: "trial|value|1, 2|[][]" }]
    renders:
        c: { kind: chart, xLabel: trial, yLabel: value }
        d: { kind: chart, xLabel: "", yLabel: "" }
        e: { kind: chart, xLabel: "", yLabel: 'mass \(m^2\)' }
```

```yaml case
name: an axis label written in a pie is a warning at the label, whatever its text comes from
principle: DIAGNOSTICS-2.1
doenetML: |
    <textInput name="ti" prefill="people"/>
    <chart type="pie" categories="A B"><shortDescription>S</shortDescription><xLabel>kind</xLabel>1 1</chart>
    <chart type="pie" categories="A B"><shortDescription>T</shortDescription><yLabel>$ti</yLabel>1 1</chart>
expect:
    diagnostics:
        - { level: warning, marks: '<xLabel>kind</xLabel>' }
        - { level: warning, marks: '<yLabel>$ti</yLabel>' }
expectedFailures:
    js:
        ref: "#5250"
        reason: "the diagnostic is at the chart, and an info where the label's text comes from an input"
        fails:
            - 'after the load: no warning at "<xLabel>kind</xLabel>"'
            - 'after the load: no warning at "<yLabel>$ti</yLabel>"'
            - 'after the load: unexpected warning doenet-w0153 at "<chart type=\"pie\" categories=\"A B\"><shortDescription>S</shortDescription><xLabel>kind</xLabel>1 1</chart>"'
            - 'after the load: unexpected info doenet-w0153 at "<chart type=\"pie\" categories=\"A B\"><shortDescription>T</shortDescription><yLabel>$ti</yLabel>1 1</chart>"'
    cells:
        ref: "#5250"
        reason: "the warning is at the chart"
        fails:
            - 'after the load: no warning at "<xLabel>kind</xLabel>"'
            - 'after the load: no warning at "<yLabel>$ti</yLabel>"'
            - 'after the load: unexpected warning doenet-w0153 at "<chart type=\"pie\" categories=\"A B\"><shortDescription>S</shortDescription><xLabel>kind</xLabel>1 1</chart>"'
            - 'after the load: unexpected warning doenet-w0153 at "<chart type=\"pie\" categories=\"A B\"><shortDescription>T</shortDescription><yLabel>$ti</yLabel>1 1</chart>"'
```

```yaml case
name: a title a reference puts in a chart leaves a warning about a value beside it a warning, and an axis label one puts in a pie is a warning at the reference
principle: [chart.values, DIAGNOSTICS-2.1, DIAGNOSTICS-2.2]
doenetML: |
    <chart type="bar" categories="A B"><shortDescription>S</shortDescription><title name="tt">T</title><yLabel name="yl">people</yLabel>1 1</chart>
    <chart type="bar"><shortDescription>T</shortDescription>$tt <math>4</math> <math>x</math></chart>
    <chart type="pie" categories="A B"><shortDescription>U</shortDescription>$yl 1 1</chart>
expect:
    diagnostics:
        - { level: warning, marks: '<math>x</math>' }
        - { level: warning, marks: '$yl' }
expectedFailures:
    js:
        ref: "#5250"
        reason: "each warning is at the chart"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "$yl"'
            - 'after the load: unexpected warning doenet-w0144 at "<chart type=\"bar\"><shortDescription>T</shortDescription>$tt <math>4</math> <math>x</math></chart>"'
            - 'after the load: unexpected warning doenet-w0153 at "<chart type=\"pie\" categories=\"A B\"><shortDescription>U</shortDescription>$yl 1 1</chart>"'
    cells:
        ref: "#5250, #5325"
        reason: "no warning, the label in the pie being counted as a value"
        fails:
            - 'after the load: no warning at "<math>x</math>"'
            - 'after the load: no warning at "$yl"'
```

### chart.title: `title` is the text of the chart's `<title>`, empty with none; a hidden title is no title

**Statement.** A `<title>` in a chart is drawn above it, and isn't one of its values. `$c.title` is
its text, with math in it as text (`a x²`), and the empty text where the chart has none. The title
drawn is that text. A hidden `<title>` isn't drawn, and the
chart has no title; a chart's own `hide` leaves its title as it is, as it does its series
(chart.series).

```yaml case
name: the title, a hidden title, and the title of a hidden chart
doenetML: |
    <chart name="c" type="bar"><title>Counts by region</title><shortDescription>A</shortDescription>4</chart>
    <chart name="d" type="bar"><title hide>Not this</title><shortDescription>B</shortDescription>4</chart>
    <chart name="e" type="bar" hide><title>Still the title</title><shortDescription>C</shortDescription>4</chart>
    <chart name="f" type="bar"><shortDescription>D</shortDescription>4</chart>
    <p name="p">$c.title|$d.title|$e.title|$f.title|$c.values</p>
    <chart name="g" type="pie"><title>Two halves</title>1 1</chart>
expect:
    showsOf: [{ name: p, shows: "Counts by region||Still the title||4" }]
    renders:
        c: { kind: chart, title: Counts by region }
        d: { kind: chart, title: "" }
        f: { kind: chart, title: "" }
        g: { kind: chart, title: Two halves }
```

```yaml case
name: math in a title is drawn as text
doenetML: <chart name="c" type="bar"><title>a <m>x^2</m></title>4</chart>
expect: { renders: { c: { kind: chart, title: a x² } } }
expectedFailures:
    cells:
        ref: "#5611"
        reason: "the math is left out"
        fails:
            - 'after the load: renders c: title'
```

```yaml case
name: the title property has the math in the title as text
doenetML: <chart name="c" type="bar"><title>a <m>x^2</m></title>4</chart><p name="p">$c.title</p>
expect: { showsOf: [{ name: p, shows: a x² }] }
```

## Saving

### chart.saving: a chart saves nothing of its own; a reload restores what it is made from

**Statement.** A reader changes a chart only through what it is made from: an input, a sample
drawn again, a list an `<updateValue>` sets. A chart saves nothing of its own: a reload restores
what it is made from (SAVING-2.1), and so the chart's data, as it was.

```yaml case
name: the data follows a sample the reader draws again, and a reload keeps the last draw
principle: chart.values
doenetML: |
    <sampleRandomNumbers name="r" numSamples="3" from="0" to="10"/>
    <callAction name="again" target="$r" actionName="resample"><label>Draw again</label></callAction>
    <chart name="c" type="bar" categories="a b c"><shortDescription>Draws</shortDescription><yLabel>value</yLabel>$r</chart>
    <p name="p">$c.values|$r</p>
    <p name="q">$c.values</p>
expect:
    showsOf: [{ name: p, shows: "«v»|«v»" }]
steps:
    - do: click
      name: again
      expect: { showsOf: [{ name: p, shows: "«w»|«w»" }, { name: q, shows: "«≠v»" }] }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "«w»|«w»" }] } }
```

## Warnings

### chart.diagnostics: values written beside a chart's series, and a chart in a `<p>`, are warnings

**Statement.** In a chart with `<series>` children, values written beside the series aren't data:
they aren't drawn or counted in `values`, with a
warning at the tag that holds them, one for each, or at the chart for text (DIAGNOSTICS-2.1). A chart is
a block of its own: in a `<p>` it is drawn, with a warning at the chart, as a table there is. A
`<series>` outside a chart is a warning at the series (DIAGNOSTICS-2.1). A chart with no type is
chart.type's.

```yaml case
name: a value beside a series is a warning at the chart, and isn't data
doenetML: |
    <chart name="c" type="bar"><shortDescription>S</shortDescription>7<series>4 9</series></chart>
    <p name="p">$c.values|$c.numSeries</p>
expect:
    showsOf: [{ name: p, shows: "4, 9|1" }]
    diagnostics:
        - { level: warning, marks: '<chart name="c" type="bar"><shortDescription>S</shortDescription>7<series>4 9</series></chart>', code: doenet-w0147 }
```

```yaml case
name: a tag that doesn't belong beside a series is one warning, at that tag
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart type="bar" name="c"><shortDescription>S</shortDescription><series>4 9</series><boolean>true</boolean></chart>
expect: { diagnostics: [{ level: warning, marks: '<boolean>true</boolean>' }] }
expectedFailures:
    cells:
        ref: "#5250"
        reason: "the warning is at the chart"
        fails:
            - 'after the load: no warning at "<boolean>true</boolean>"'
            - 'after the load: unexpected warning doenet-w0147 at "<chart type=\"bar\" name=\"c\"><shortDescription>S</shortDescription><series>4 9</series><boolean>true</boolean></chart>"'
```

```yaml case
name: two numbers beside a series are two warnings, one at each
principle: DIAGNOSTICS-2.1
doenetML: |
    <chart name="c" type="bar"><series>4 9</series><number>7</number><number>8</number></chart>
expect:
    renders: { c: { kind: chart, bars: [{ y: [0, 4] }, { y: [0, 9] }] } }
    diagnostics:
        - { level: warning, marks: "<number>7</number>" }
        - { level: warning, marks: "<number>8</number>" }
expectedFailures:
    js:
        ref: "#5250"
        reason: "one warning, at the chart"
        fails:
            - 'after the load: no warning at "<number>7</number>"'
            - 'after the load: no warning at "<number>8</number>"'
            - 'after the load: unexpected warning doenet-w0147 at "<chart name=\"c\" type=\"bar\"><series>4 9</series><number>7</number><number>8</number></chart>"'
    cells:
        ref: "#5250"
        reason: "one warning, at the chart"
        fails:
            - 'after the load: no warning at "<number>7</number>"'
            - 'after the load: no warning at "<number>8</number>"'
            - 'after the load: unexpected warning doenet-w0147 at "<chart name=\"c\" type=\"bar\"><series>4 9</series><number>7</number><number>8</number></chart>"'
```

```yaml case
name: a chart in a p is drawn, with a warning at the chart
principle: DIAGNOSTICS-2.1
doenetML: |
    <p name="p">a <chart type="bar" name="c"><shortDescription>S</shortDescription>1 2</chart> b</p>
expect: { renders: { c: { shortDescription: S } }, diagnostics: [{ level: warning, marks: '<chart type="bar" name="c"><shortDescription>S</shortDescription>1 2</chart>' }] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "<chart type=\"bar\" name=\"c\"><shortDescription>S</shortDescription>1 2</chart>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p\">a <chart type=\"bar\" name=\"c\"><shortDescription>S</shortDescription>1 2</chart> b</p>"'
    cells:
        ref: "#5250"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<chart type=\"bar\" name=\"c\"><shortDescription>S</shortDescription>1 2</chart>"'
```

## Open items

- **What `shows` reads of a chart itself**: not stated. The JavaScript core sends a chart with no
  children, so it shows nothing; the cells core sends its values as its children, and `shows`
  reads them (`12` for a bar chart of 1 and 2), though the prototype's chart renderer doesn't draw
  them.
- **An axis whose ends aren't among its numbers**: not stated. The ends of a bar chart of -4 and 4 are
  -5 and 5, and its numbers are -4, -2, 0, 2 and 4, on both cores: the round step its ends are
  multiples of is 5, and the one it is numbered with 2.
- **A pie's shares**: whether a slice prints or says its percentage is #1892.
- **A label's math in what a screen reader says**: it is said as its LaTeX (#1899).
- **Whether a drawing fits its picture**: the room left for the numbers, the names, the title and a
  legend is measured in pixels, and no case reads it. A legend larger than its chart doesn't fit
  (#1887), and an axis whose ends are further apart than the largest number can't be drawn (#1903).
