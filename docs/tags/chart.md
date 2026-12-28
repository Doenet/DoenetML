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
- its `type` is a keyword that may be one reference (TYPES-2.5, ATTRIBUTES-1.2).

A chart is drawn as a picture made from its data, its type and its settings. What the picture is
made of (its marks, scale, margins, legend placement and colors) isn't stated here: a case reads
neither it nor what `shows` gives for the chart itself (an open item). The cases show a chart's
properties in a paragraph and read them there, and read its accessible name with `renders`, as
the principle cases do.

## The data

### chart.values: a chart's data is its values, written, or by reference, which it follows

**Statement.** The values of a chart with no `<series>` are its children apart from those that say
what it is (a `<title>`, a `<shortDescription>`, a `<description>`, an `<xLabel>` and a
`<yLabel>`): numbers written as text, split at spaces (a fraction such as `1/2` is its value), a
`<number>` or a `<math>` child, and references to numbers or to lists of numbers, each entry of a
list one value. Several references written side by side are each one value, in the order written.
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
        c: { shortDescription: "Fruit, 3 apples" }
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
name: the values follow a number the reader enters
doenetML: |
    <mathInput name="mi" prefill="4"/>
    <chart name="c" type="bar"><shortDescription>Two bars, the first $mi</shortDescription>$mi 9</chart>
    <p name="p">$c.values</p>
expect:
    showsOf: [{ name: p, shows: "4, 9" }]
    renders:
        c: { shortDescription: "Two bars, the first 4" }
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect:
          showsOf: [{ name: p, shows: "7, 9" }]
          renders:
              c: { shortDescription: "Two bars, the first 7" }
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
expectedFailures:
    cells:
        ref: "#4105"
        reason: "the list and the comma are read as one math, NaN"
        fails:
            - "after step 1 (click): p shows"
            - "after step 2 (click): p shows"
            - "after step 3 (reload): p shows"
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
    <p name="p">$c.numSeries|$c.values|$s2.values|$d.numSeries|$d.values</p>
    <p name="q">$b.values</p>
expect:
    showsOf: [{ name: p, shows: "2|1, 2|4, 5|2|4, 9, 6, 1" }, { name: q, shows: "4, 9" }]
expectedFailures:
    cells:
        ref: "#4981"
        reason: "a hidden series is counted in numSeries and values"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```

```yaml case
name: a series in a hidden group isn't a series of the chart, with no warning
doenetML: |
    <chart name="c" type="bar"><shortDescription>A</shortDescription><series>4 9</series><group hide><series>6 1</series></group></chart>
    <chart name="d" type="bar" hide><shortDescription>B</shortDescription><series>4 9</series><group hide><series>6 1</series></group></chart>
    <p name="p">$c.values|$c.numSeries|$d.values|$d.numSeries</p>
expect:
    showsOf: [{ name: p, shows: "4, 9|1|4, 9|1" }]
expectedFailures:
    cells:
        ref: "#4981"
        reason: "a series in a hidden group is warning w0147, a value beside the series"
        fails:
            - 'after the load: unexpected warning doenet-w0147 at "<chart name=\"c\" type=\"bar\"><shortDescription>A</shortDescription><series>4 9</series><group hide><series>6 1</series></group></chart>"'
            - 'after the load: unexpected warning doenet-w0147 at "<chart name=\"d\" type=\"bar\" hide><shortDescription>B</shortDescription><series>4 9</series><group hide><series>6 1</series></group></chart>"'
```

## Categories

### chart.categories: `categories` names the chart's positions, which are numbered where it names none

**Statement.** `categories` names the chart's positions, in order: words written in it, split at
spaces, or a reference to a list of texts, which it follows. `$c.categories` is the name of each
position, and `$c.categories[2]` the second's (PROPERTIES-1.5). A chart with no `categories` has
its positions numbered, so its `categories` are `1`, `2`, and so on, one per value of its longest
series.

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

## The type

### chart.type: `type` names the chart drawn; with none, nothing is drawn, with a warning

**Statement.** `type` names the chart drawn: `bar`, `line`, `scatter`, `pie`, `box` or `histogram`,
a keyword read in any letter case (ATTRIBUTES-1.1). `$c.type` is the type, in lower case. `type` may
be one reference, which it follows (TYPES-2.5, ATTRIBUTES-1.2). A chart with no `type` has no type:
nothing is drawn, with a warning at the chart (DIAGNOSTICS-2.1), and `$c.type` is a blank
(VALUES-2.3). Its data and the rest of its properties are what they would be with a type. An extend
of a chart has its source's type and data, and can't change the type: a `type` on it is an error at
the attribute, as on an extend of a list (REFERENCES-1.9). A `copy` can. A `type` that names no chart is
DIAGNOSTICS-2.8's: an error at the attribute, and the chart made as if it weren't written.

```yaml case
name: the type is a keyword in any letter case
doenetML: |
    <chart name="c" type="Bar"><shortDescription>A</shortDescription>4</chart>
    <chart name="d" type="line"><shortDescription>B</shortDescription>4 5</chart>
    <p name="p">$c.type|$d.type</p>
expect:
    showsOf: [{ name: p, shows: "bar|line" }]
```

```yaml case
name: a chart with no type draws nothing, with a warning, and keeps its data
doenetML: |
    <chart name="c" categories="A B"><shortDescription>S</shortDescription>4 9</chart>
    <p name="p">[$c.type]|$c.values|$c.categories</p>
expect:
    showsOf: [{ name: p, shows: "[＿]|4, 9|A, B" }]
    diagnostics:
        - { level: warning, marks: '<chart name="c" categories="A B"><shortDescription>S</shortDescription>4 9</chart>' }
expectedFailures:
    cells:
        ref: "#4980"
        reason: "the type of a chart with none is NaN, not a blank"
        fails:
            - "after the load: p shows"
```

```yaml case
name: the type follows a reference
doenetML: |
    <textInput name="ti" prefill="bar"/>
    <chart name="c" type="$ti"><shortDescription>S</shortDescription>4 9</chart>
    <p name="p">$c.type|$c.values</p>
expect:
    showsOf: [{ name: p, shows: "bar|4, 9" }]
steps:
    - do: typeText
      name: ti
      value: line
      expect: { showsOf: [{ name: p, shows: "line|4, 9" }] }
expectedFailures:
    cells:
        ref: "#4980"
        reason: "a type written as a reference is error e0090"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0090 at "type=\"$ti\""'
            - "after step 1 (typeText): p shows"
            - 'after step 1 (typeText): unexpected error doenet-e0090 at "type=\"$ti\""'
```

```yaml case
name: an extend keeps its source's type and data
doenetML: |
    <chart name="c" type="bar"><shortDescription>A</shortDescription>4 5</chart>
    <chart extend="$c" name="copy"/>
    <p name="p">$copy.type|$copy.values</p>
expect:
    showsOf: [{ name: p, shows: "bar|4, 5" }]
```

```yaml case
name: a type that names no chart is an error at the attribute
doenetML: |
    <chart name="c" type="donut"><shortDescription>S</shortDescription>4</chart>
    <p name="p">[$c.type]|$c.values</p>
expect:
    showsOf: [{ name: p, shows: "[＿]|4" }]
    diagnostics:
        - { level: error, marks: 'type="donut"' }
        - { level: warning, marks: '<chart name="c" type="donut"><shortDescription>S</shortDescription>4</chart>' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "no error at the attribute: an info at the chart"
        fails:
            - 'after the load: no error at "type=\"donut\""'
            - 'after the load: unexpected info doenet-i0051 at "<chart name=\"c\" type=\"donut\"><shortDescription>S</shortDescription>4</chart>"'
    cells:
        ref: "#4980"
        reason: "no error at the attribute, and the type is NaN"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "type=\"donut\""'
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

## Settings and the legend

### chart.settings: a setting written on a chart is its property, or the default where it isn't written

**Statement.** `displayValues`, `size`, `aspectRatio`, `layout`, `markers` and `legend` are
properties of a chart with the attribute's value, or its default where it isn't written
(PROPERTIES-2.1): `displayValues` false, `size` `medium`, `aspectRatio` 1.5, `layout` `grouped`,
`markers` true and `legend` true. What each does to the picture isn't stated here.

```yaml case
name: settings written and left to their defaults
doenetML: |
    <chart name="c" type="bar" displayValues size="large" aspectRatio="2" legend="false"><shortDescription>A</shortDescription>4</chart>
    <chart name="d" type="line"><shortDescription>B</shortDescription>4 5</chart>
    <p name="p">$c.displayValues $c.size $c.aspectRatio $c.legend|$d.displayValues $d.size $d.aspectRatio $d.layout $d.markers $d.legend</p>
expect:
    showsOf: [{ name: p, shows: "true large 2 false|false medium 1.5 grouped true true" }]
```

### chart.legend: a legend is drawn when a series has a label, unless `legend` is false; `showLegend` says whether it is

**Statement.** A chart draws a legend when it has a type and at least one of its series, holding
values, has a `<label>`, unless `legend` is false. `$c.showLegend` says whether a legend is drawn.
A labeled series with no values is an open item.

```yaml case
name: showLegend is true for a labeled series, false for unlabeled ones, legend false, or no type
doenetML: |
    <chart type="bar" name="named"><shortDescription>A</shortDescription><series><label>2024</label>4</series></chart>
    <chart type="bar" name="unnamed"><shortDescription>B</shortDescription><series>4</series><series>9</series></chart>
    <chart type="bar" name="off" legend="false"><shortDescription>C</shortDescription><series><label>2024</label>4</series></chart>
    <chart name="none"><shortDescription>E</shortDescription><series><label>2024</label>4</series></chart>
    <p name="p">$named.showLegend $unnamed.showLegend $off.showLegend $none.showLegend</p>
expect:
    showsOf: [{ name: p, shows: "true false false false" }]
    diagnostics:
        - { level: warning, marks: '<chart name="none"><shortDescription>E</shortDescription><series><label>2024</label>4</series></chart>' }
expectedFailures:
    cells:
        ref: "#4982"
        reason: "a chart has no showLegend"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$named.showLegend"'
            - 'after the load: unexpected error cells-unknown-prop at "$unnamed.showLegend"'
            - 'after the load: unexpected error cells-unknown-prop at "$off.showLegend"'
            - 'after the load: unexpected error cells-unknown-prop at "$none.showLegend"'
```

### chart.series-style: the series take consecutive style numbers from the chart's, unless one writes its own

**Statement.** A chart's series are drawn in consecutive styles: the first series in the chart's
`styleNumber` (1 unless written), the next in the one after it, and so on, by their place among
the chart's children, so hiding one doesn't change the others'. A series with a `styleNumber` of
its own keeps it. `$s.styleNumber` is the style a series is drawn in.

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
expectedFailures:
    cells:
        ref: "#4983"
        reason: "each series' styleNumber property is 1, not the chart's and the ones after it (the drawing gets consecutive styles)"
        fails:
            - "after the load: p shows"
```

### chart.axis-labels: an `<xLabel>` and a `<yLabel>` label the chart's axes, and aren't values

**Statement.** An `<xLabel>` or a `<yLabel>` in a chart labels its horizontal or vertical axis, and
isn't one of its values. `$c.xLabel` and `$c.yLabel` are the labels' text, as a graph's are
(`xLabel.content`, `yLabel.content`), empty where none is written.

```yaml case
name: the axis labels are the chart's properties, empty with none
doenetML: |
    <chart name="c" type="line">
        <shortDescription>A</shortDescription>
        <xLabel>trial</xLabel><yLabel>value</yLabel>
        1 2
    </chart>
    <chart name="d" type="line"><shortDescription>B</shortDescription>1 2</chart>
    <p name="p">$c.xLabel|$c.yLabel|$c.values|[$d.xLabel][$d.yLabel]</p>
expect:
    showsOf: [{ name: p, shows: "trial|value|1, 2|[][]" }]
expectedFailures:
    cells:
        ref: "#4982"
        reason: "a chart has no xLabel or yLabel"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$c.xLabel"'
            - 'after the load: unexpected error cells-unknown-prop at "$c.yLabel"'
            - 'after the load: unexpected error cells-unknown-prop at "$d.xLabel"'
            - 'after the load: unexpected error cells-unknown-prop at "$d.yLabel"'
```

### chart.title: `title` is the text of the chart's `<title>`, empty with none; a hidden title is no title

**Statement.** A `<title>` in a chart is drawn with it, and isn't one of its values. `$c.title` is
its text, and the empty text where the chart has none. A hidden `<title>` isn't drawn, and the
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
expect:
    showsOf: [{ name: p, shows: "Counts by region||Still the title||4" }]
expectedFailures:
    cells:
        ref: "#4981"
        reason: "a hidden title is the chart's title"
        fails:
            - "after the load: p shows"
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

### chart.diagnostics: values written beside a chart's series are a warning at the chart

**Statement.** In a chart with `<series>` children, values written beside the series aren't data:
they aren't drawn or counted in `values`, with a warning at the chart (DIAGNOSTICS-2.1). A chart
with no type is chart.type's.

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

## Open items

- **What `shows` reads of a chart itself**: not stated. The JavaScript core sends a chart with no
  children, so it shows nothing; the cells core sends its values as its children, and `shows`
  reads them (`12` for a bar chart of 1 and 2), though the prototype's chart renderer doesn't draw
  them.
- **A chart in a `<p>`**: not stated. The JavaScript core warns that a `<p>` doesn't take it
  (`w0107`) and draws nothing there; the cells core draws it with no warning.
- **What a `<series>` outside a chart gives**: not stated. That it is a warning is DIAGNOSTICS-2.1's
  (the cells core gives none: #5090); both cores read its `values`.
- **`numValues`**: not stated. The cells core has it (the number of values), the JavaScript core
  doesn't (error `e0106`), and the schema doesn't list it.
- **A labeled series with no values**: not stated. The reference page says the legend appears as
  soon as a series has a label; the JavaScript core draws none for a chart whose only labeled series
  is empty (`showLegend` false), and the cells core has no `showLegend` (#4982).
- **`legendPosition` read back**: not stated. Written `outsideBottom`, the JavaScript core gives
  `outsidebottom`, the cells core `outsideBottom`.
- **`yMin`, `yMax`, `xMin`, `xMax` and `barWidth`**: not stated. They are the axis and the bar width
  the picture is drawn with, which follow the drawing's own scale; the cells core has none of the
  four bounds yet (`cells-unknown-prop`).
- **`categories` from a reference to one text** (`categories="$ti"` with a text input holding
  `x y`): not stated. Both cores read it as one category, `x y` (ATTRIBUTES-1.2), so the second
  position is numbered `2`; an author may expect two categories.
- **A `type` written empty**: not stated. DIAGNOSTICS-2.8 reads an attribute written empty as not
  written, with a warning at it, and neither core warns at the attribute: the JavaScript core gives
  an info at the chart and the warning of no type, the cells core the warning of no type alone.
- **A `type` written on an extend** (`<chart extend="$c" type="pie"/>`): not stated. The
  JavaScript core draws the extend as a pie and leaves `$c` a bar chart; the cells core gives error
  `e0056`, an extend can't change what a tag makes (REFERENCES-1.9). Whether a chart's type is what
  it makes or how it looks isn't decided.
- **A value that isn't a number**: not stated. In a bar chart, a series holding `<math>x</math>`
  is warning `w0144` on the JavaScript core, and nothing on the cells core.
- **`barWidth` outside (0, 1]**: not stated. Both cores warn at the chart (`w0143`) and draw the
  bars 0.8 wide; whether DIAGNOSTICS-2.8's error at the attribute (#3072) reaches a number out of
  range isn't decided.
- **The diagnostics' codes**: not stated. A chart with no type is warning `w0146` on the
  JavaScript core and `cells-chart-no-type` on the cells core.
