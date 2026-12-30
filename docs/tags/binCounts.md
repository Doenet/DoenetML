# `<binCounts>`

What a `<binCounts>` makes: how many of its items are in each interval between the cut points `bins`
gives, a list of numbers. This is a tag spec ([README](README.md)): each statement has an id from what it
says, and under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a `<list>`'s
are, and a wrapper of several is one item it can't compare, an error at load at the tag (LISTS-2.5). It counts numbers, so
it acts as a `<list type="number">` does: an item of another value type, such as a `<text>`, converts, with
no error (LISTS-2.5, LISTS-2.8). Its result is a list, which an index reads and whose `numItems` is its own
(LISTS-1.2, LISTS-1.3). A histogram counts its values in the same way (chart.bins).

## The counts

### binCounts.counts: one count for each two cut points in a row, of the items between them

**Statement.** `bins` is a list of cut points, each no smaller than the one before it, and the k-th count is
how many items are from the k-th cut point to the next: `bins="0 1 2"` has two bins. An item on a cut
point is in the bin that starts there, or in the last bin when none does; with `closed="right"` it is in
the bin that ends there, or in the first. So a bin between two equal cut points holds nothing, unless it is
the last one, or with `closed="right"` the first. An item outside the cut points isn't counted. A
bin with no items counts `0`, so no items gives a `0` for each bin.

```yaml case
name: how many items are in each bin, the last one with its end
doenetML: <p><binCounts name="b" bins="0 1 2">0 1/2 1 3/2 2</binCounts>|<binCounts bins="1/2 pi 4">3.1 3.2 sqrt(2)</binCounts>|$n[$b[1]] <sum>$b</sum></p><setup><list name="n" type="text">Ann Bob</list></setup>
expect:
    shows: "2, 3|2, 1|Bob 5"
    references:
        - { ref: "$b[2]", value: 3 }
        - { ref: $b.numItems, value: 2 }
```

```yaml case
name: closed="right" counts an item on a cut point in the bin that ends there, the first bin with its start
doenetML: <list type="number" name="v">0 0.5 1 1.5 2</list><p><binCounts bins="0 1 2" closed="right">$v</binCounts>|<binCounts bins="0 1 2" closed="LEFT">$v</binCounts></p>
expect: { shows: "0, 0.5, 1, 1.5, 2 3, 2|2, 3" }
```

```yaml case
name: with running totals as cut points, closed="right" counts the draws from each part of a population
doenetML: <setup><list type="number" name="pop">30 45 12 60</list><cumulativeSum name="cum">$pop</cumulativeSum><list type="number" name="draws">5 40 80 100 20 90 76 3</list></setup><p><binCounts bins="0 $cum" closed="right">$draws</binCounts>|<binCounts bins="0 $cum" closed="right">1 30 31 75 76 87 88 147</binCounts></p>
expect: { shows: "3, 1, 2, 2|2, 2, 2, 2" }
```

```yaml case
# Pinning: that nothing is said of it: both cores have no diagnostic. A histogram has an info at such a value
# (chart.bins). And that a cut point may be infinite, which no statement says: both cores take one.
name: an item outside the cut points isn't counted
doenetML: <p><binCounts bins="0 10">-5 0 5 10 15</binCounts>|<binCounts bins="-infinity 0 infinity">-3 2 5</binCounts></p>
expect: { shows: "3|1, 2" }
```

```yaml case
name: two equal cut points are a bin with nothing in it, but for the last one, or the first with closed right
doenetML: <p><binCounts bins="0 1 1 2">0 0.5 1 1.5 2</binCounts>|<binCounts bins="0 1 1">1</binCounts>|<binCounts bins="0 0 1">0</binCounts>|<binCounts bins="0 0 1" closed="right">0</binCounts>|<binCounts bins="0 1 1" closed="right">1</binCounts></p>
expect: { shows: "2, 0, 3|0, 1|0, 1|1, 0|1, 0" }
```

```yaml case
name: no items gives a 0 for each bin
doenetML: <list type="number" name="none"/><p><binCounts bins="0 1 2"/>|<binCounts bins="0 1 2">$none</binCounts></p>
expect: { shows: "0, 0|0, 0" }
```

```yaml case
name: a group of several is one item, an error at the binCounts
principle: LISTS-2.5
doenetML: <binCounts bins="0 2 5"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></binCounts><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: '<binCounts bins="0 2 5"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></binCounts>' }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<binCounts bins=\"0 2 5\"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></binCounts>"'
```

```yaml case
name: a hidden item counts, and an extend and a copy have the same counts
principle: [LISTS-1.5, REFERENCES-2.4, COPIES-1.1]
doenetML: <p><binCounts name="b" bins="0 1 2"><number hide>0.5</number> 1 2</binCounts>|<binCounts extend="$b"/>|<binCounts copy="$b"/></p>
expect: { shows: "1, 2|1, 2|1, 2" }
```

```yaml case
name: an extend applies its own closed and bins to the same items
principle: REFERENCES-2.4
doenetML: <p><binCounts name="b" bins="0 1 2">1</binCounts>|<binCounts extend="$b" closed="right"/>|<binCounts extend="$b" bins="0 2 4"/></p>
expect: { shows: "0, 1|1, 0|1, 0" }
expectedFailures:
    js:
        ref: "#5736"
        reason: "the attribute is ignored, with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected warning doenet-w0168 at "<binCounts extend=\"$b\" closed=\"right\"/>"'
            - 'after the load: unexpected warning doenet-w0168 at "<binCounts extend=\"$b\" bins=\"0 2 4\"/>"'
```

### binCounts.not-a-number: an item that isn't a number is in no bin

**Statement.** An item that reads as a number is counted as it, a `<text>` too. One that doesn't, such as a
`<number>x</number>` or the text `apple`, or a blank, is in no bin, with a warning at it, or at the
binCounts for plain text (DIAGNOSTICS-2.1), as in a histogram (chart.bins); from a value that can change, it
is an info at the value, at load (DIAGNOSTICS-2.9). The other items are counted as they are without it.

```yaml case
name: a text that reads as a number is counted as it
principle: LISTS-2.5
doenetML: <p><binCounts bins="0 1 2"><text>0.5</text> <number>1.5</number></binCounts></p>
expect: { shows: "1, 1" }
expectedFailures:
    js:
        ref: "#5704"
        reason: "every count is 0, with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected warning doenet-w0140 at "<binCounts bins=\"0 1 2\"><text>0.5</text> <number>1.5</number></binCounts>"'
    cells:
        ref: "#5704"
        reason: "every count is 0, with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected warning doenet-w0140 at "<binCounts bins=\"0 1 2\"><text>0.5</text> <number>1.5</number></binCounts>"'
```

```yaml case
name: an item that isn't a number is in no bin, with a warning at it, and the others are counted
principle: DIAGNOSTICS-2.1
doenetML: |
    <p><binCounts bins="0 1 2"><number>x</number> <number>1.5</number></binCounts></p>
    <p><binCounts bins="0 1 2"><math>y</math> <number>1.5</number></binCounts></p>
    <p><binCounts bins="0 1 2"><text>apple</text> <number>1.5</number></binCounts></p>
    <p><binCounts bins="0 1 2"><math/> <number>1.5</number></binCounts></p><p><binCounts bins="0 1 2">z 1.5</binCounts></p>
expect:
    shows: "0, 1 0, 1 0, 1 0, 1 0, 1"
    diagnostics:
        - { level: warning, marks: <number>x</number> }
        - { level: warning, marks: <math>y</math> }
        - { level: warning, marks: <text>apple</text> }
        - { level: warning, marks: <math/> }
        - { level: warning, marks: '<binCounts bins="0 1 2">z 1.5</binCounts>' }
expectedFailures:
    js:
        ref: "#5704"
        reason: "every count is 0 beside a math, a text or a blank, with a warning at the tag, and there is none for the number"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<number>x</number>"'
            - 'after the load: no warning at "<math>y</math>"'
            - 'after the load: no warning at "<text>apple</text>"'
            - 'after the load: no warning at "<math/>"'
            - 'after the load: unexpected warning doenet-w0140 at "<binCounts bins=\"0 1 2\"><math>y</math> <number>1.5</number></binCounts>"'
            - 'after the load: unexpected warning doenet-w0140 at "<binCounts bins=\"0 1 2\"><text>apple</text> <number>1.5</number></binCounts>"'
            - 'after the load: unexpected warning doenet-w0140 at "<binCounts bins=\"0 1 2\"><math/> <number>1.5</number></binCounts>"'
    cells:
        ref: "#5704"
        reason: "every count is 0 beside a text, with a warning at the tag, and there is none for the others"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<number>x</number>"'
            - 'after the load: no warning at "<math>y</math>"'
            - 'after the load: no warning at "<text>apple</text>"'
            - 'after the load: no warning at "<math/>"'
            - 'after the load: no warning at "<binCounts bins=\"0 1 2\">z 1.5</binCounts>"'
            - 'after the load: unexpected warning doenet-w0140 at "<binCounts bins=\"0 1 2\"><text>apple</text> <number>1.5</number></binCounts>"'
```

### binCounts.bins: it needs `bins`, two cut points or more, none smaller than the one before it

**Statement.** With no `bins` written there is nothing to count in: an error at the tag (DIAGNOSTICS-2.1).
`bins` that aren't cut points (one number or none, numbers that decrease, or one that isn't a number) are an
error at the attribute, with no counts (DIAGNOSTICS-2.8); where a value a reader can enter could make them so, an info there, at
load, with no counts while they are (DIAGNOSTICS-2.9). `closed` is `left`, unless written, or `right`;
another word is an error at it, read as not written.

```yaml case
name: no bins is an error at the tag
principle: DIAGNOSTICS-2.1
doenetML: <p><binCounts>1 2</binCounts></p>
expect:
    shows: "⟦⟧"
    diagnostics: [{ level: error, marks: <binCounts>1 2</binCounts> }]
expectedFailures:
    js:
        ref: "#5235"
        reason: "no counts, with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<binCounts>1 2</binCounts>"'
            - 'after the load: unexpected warning doenet-w0138 at "<binCounts>1 2</binCounts>"'
    cells:
        ref: "#5235"
        reason: "no counts, with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<binCounts>1 2</binCounts>"'
            - 'after the load: unexpected warning doenet-w0138 at "<binCounts>1 2</binCounts>"'
```

```yaml case
name: bins that aren't cut points are an error at it, with no counts
principle: DIAGNOSTICS-2.8
doenetML: |
    <p>a<binCounts bins="5">1 2</binCounts></p><p>b<binCounts bins="">1</binCounts></p>
    <p>c<binCounts bins="0 5 2">1 3 4</binCounts></p><p>d<binCounts bins="1 x 5">0 0</binCounts></p>
expect:
    shows: "a⟦⟧ b⟦⟧ c⟦⟧ d⟦⟧"
    diagnostics:
        - { level: error, marks: 'bins="5"' }
        - { level: error, marks: 'bins=""' }
        - { level: error, marks: 'bins="0 5 2"' }
        - { level: error, marks: 'bins="1 x 5"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the tag"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "bins=\"5\""'
            - 'after the load: no error at "bins=\"\""'
            - 'after the load: no error at "bins=\"0 5 2\""'
            - 'after the load: no error at "bins=\"1 x 5\""'
            - 'after the load: unexpected warning doenet-w0139 at "<binCounts bins=\"5\">1 2</binCounts>"'
            - 'after the load: unexpected warning doenet-w0139 at "<binCounts bins=\"\">1</binCounts>"'
            - 'after the load: unexpected warning doenet-w0141 at "<binCounts bins=\"0 5 2\">1 3 4</binCounts>"'
            - 'after the load: unexpected warning doenet-w0141 at "<binCounts bins=\"1 x 5\">0 0</binCounts>"'
    cells:
        ref: "#5234"
        reason: "a warning at the tag"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "bins=\"5\""'
            - 'after the load: no error at "bins=\"\""'
            - 'after the load: no error at "bins=\"0 5 2\""'
            - 'after the load: no error at "bins=\"1 x 5\""'
            - 'after the load: unexpected warning doenet-w0139 at "<binCounts bins=\"5\">1 2</binCounts>"'
            - 'after the load: unexpected warning doenet-w0138 at "<binCounts bins=\"\">1</binCounts>"'
            - 'after the load: unexpected warning doenet-w0141 at "<binCounts bins=\"0 5 2\">1 3 4</binCounts>"'
            - 'after the load: unexpected warning doenet-w0141 at "<binCounts bins=\"1 x 5\">0 0</binCounts>"'
```

```yaml case
name: a closed that is neither left nor right is an error at it, read as not written
principle: DIAGNOSTICS-2.8
doenetML: <p><binCounts bins="0 1 2" closed="up">1</binCounts></p>
expect:
    shows: "0, 1⟦⟧"
    diagnostics: [{ level: error, marks: 'closed="up"' }]
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the tag"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "closed=\"up\""'
            - 'after the load: unexpected info doenet-i0048 at "<binCounts bins=\"0 1 2\" closed=\"up\">1</binCounts>"'
```

```yaml case
name: cut points a reader can put out of order have an info at bins, at load, and no counts while they are
principle: DIAGNOSTICS-2.9
doenetML: <mathInput name="n" prefill="2"/><p><binCounts bins="0 $n 4">1 3</binCounts></p>
expect:
    shows: "[2] 1, 1"
    diagnostics: [{ level: info, marks: 'bins="0 $n 4"' }]
steps:
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] 1, 1" } }
    - { do: typeMath, name: n, value: "5", expect: { shows: "[5]" } }
    - { do: typeMath, name: n, value: "0.5", expect: { shows: "[0.5] 0, 2" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it, and one at the tag while they are"
        fails:
            - 'after the load: no info at "bins=\"0 $n 4\""'
            - 'after step 1 (typeMath): no info at "bins=\"0 $n 4\""'
            - 'after step 2 (typeMath): no info at "bins=\"0 $n 4\""'
            - 'after step 2 (typeMath): unexpected info doenet-w0141 at "<binCounts bins=\"0 $n 4\">1 3</binCounts>"'
            - 'after step 3 (typeMath): no info at "bins=\"0 $n 4\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it, and the counts are blanks while they are"
        fails:
            - 'after the load: no info at "bins=\"0 $n 4\""'
            - 'after step 1 (typeMath): no info at "bins=\"0 $n 4\""'
            - 'after step 2 (typeMath): shows'
            - 'after step 2 (typeMath): no info at "bins=\"0 $n 4\""'
            - 'after step 3 (typeMath): no info at "bins=\"0 $n 4\""'
```

### binCounts.bin-edges: `$b.binEdges` is the list of the cut points

**Statement.** `binEdges` is the list of the cut points, in order, so a sentence can say which interval a count is of.

```yaml case
name: the cut points read back, one and all
doenetML: <setup><binCounts name="b" bins="-3 -1 1 3">-2 0 0.5 2 2.5</binCounts></setup><p>$b.binEdges|$b|$b.binEdges[1] to $b.binEdges[2] has $b[1]</p>
expect: { shows: "-3, -1, 1, 3|1, 2, 2|-3 to -1 has 1" }
expectedFailures:
    cells:
        ref: "#5705"
        reason: "it has no binEdges"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0106 at "$b.binEdges"'
            - 'after the load: unexpected error doenet-e0106 at "$b.binEdges[1]"'
            - 'after the load: unexpected error doenet-e0106 at "$b.binEdges[2]"'
```

## As the document runs

### binCounts.follows: the counts follow the items, and the bins the cut points

**Statement.** When an item changes, or the items are more or fewer, the counts change with them. When the
cut points are more or fewer, so are the counts.

```yaml case
name: the counts follow a change to an item, which a reader may leave blank
doenetML: <mathInput name="mi" prefill="1"/><p><binCounts bins="0 2 4">0 $mi 3</binCounts></p>
expect: { shows: "[1] 2, 1", diagnostics: [{ level: info, marks: $mi }] }
steps:
    - { do: typeMath, name: mi, value: "2", expect: { shows: "[2] 1, 2" } }
    - { do: typeMath, name: mi, value: "9", expect: { shows: "[9] 1, 1" } }
    - { do: typeMath, name: mi, value: "", expect: { shows: "[] 1, 1" } }
expectedFailures:
    js:
        ref: "#3949, #5704"
        reason: "no info at load where a reader could cause it, and every count is 0 beside a blank"
        fails:
            - 'after the load: no info at "$mi"'
            - 'after step 1 (typeMath): no info at "$mi"'
            - 'after step 2 (typeMath): no info at "$mi"'
            - 'after step 3 (typeMath): shows'
            - 'after step 3 (typeMath): no info at "$mi"'
            - 'after step 3 (typeMath): unexpected info doenet-w0140 at "<binCounts bins=\"0 2 4\">0 $mi 3</binCounts>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$mi"'
            - 'after step 1 (typeMath): no info at "$mi"'
            - 'after step 2 (typeMath): no info at "$mi"'
            - 'after step 3 (typeMath): no info at "$mi"'
```

```yaml case
name: the counts follow how many items there are
doenetML: <mathInput name="n" prefill="2"/><p><binCounts bins="0 2 4"><sequence length="$n"/></binCounts></p>
expect: { shows: "[2] 1, 1", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "4", expect: { shows: "[4] 1, 3" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1, 0" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "length=\"$n\""'
            - 'after step 1 (typeMath): no info at "length=\"$n\""'
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
    cells:
        ref: "#5705, #3798"
        reason: "items whose number a value gives are an error, and there is no info"
        fails:
            - 'after the load: shows'
            - 'after the load: no info at "length=\"$n\""'
            - 'after the load: unexpected error cells-unsupported at "<binCounts bins=\"0 2 4\"><sequence length=\"$n\"/></binCounts>"'
            - 'after step 1 (typeMath): shows'
            - 'after step 1 (typeMath): no info at "length=\"$n\""'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<binCounts bins=\"0 2 4\"><sequence length=\"$n\"/></binCounts>"'
            - 'after step 2 (typeMath): shows'
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<binCounts bins=\"0 2 4\"><sequence length=\"$n\"/></binCounts>"'
```

```yaml case
name: there are more bins, or fewer, as the cut points are
doenetML: <mathInput name="n" prefill="3"/><setup><sequence name="e" from="0" to="$n"/></setup><p><binCounts bins="$e">0.5 1.5 2.5 3.5 4.5</binCounts></p>
expect:
    shows: "[3] 1, 1, 1"
    diagnostics: [{ level: info, marks: 'to="$n"' }, { level: info, marks: 'bins="$e"' }]
steps:
    - { do: typeMath, name: n, value: "5", expect: { shows: "[5] 1, 1, 1, 1, 1" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "4", expect: { shows: "[4] 1, 1, 1, 1" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it, and one at the tag with one cut point"
        fails:
            - 'after the load: no info at "to=\"$n\""'
            - 'after the load: no info at "bins=\"$e\""'
            - 'after step 1 (typeMath): no info at "to=\"$n\""'
            - 'after step 1 (typeMath): no info at "bins=\"$e\""'
            - 'after step 2 (typeMath): no info at "to=\"$n\""'
            - 'after step 2 (typeMath): no info at "bins=\"$e\""'
            - 'after step 2 (typeMath): unexpected info doenet-w0139 at "<binCounts bins=\"$e\">0.5 1.5 2.5 3.5 4.5</binCounts>"'
            - 'after step 3 (typeMath): no info at "to=\"$n\""'
            - 'after step 3 (typeMath): no info at "bins=\"$e\""'
            - 'after step 4 (typeMath): no info at "to=\"$n\""'
            - 'after step 4 (typeMath): no info at "bins=\"$e\""'
    cells:
        ref: "#5705, #3798, #5180"
        reason: "cut points whose number a value gives have no counts, and there is no info"
        fails:
            - 'after the load: shows'
            - 'after the load: no info at "to=\"$n\""'
            - 'after the load: no info at "bins=\"$e\""'
            - 'after the load: unexpected warning doenet-w0139 at "<binCounts bins=\"$e\">0.5 1.5 2.5 3.5 4.5</binCounts>"'
            - 'after step 1 (typeMath): shows'
            - 'after step 1 (typeMath): no info at "to=\"$n\""'
            - 'after step 1 (typeMath): no info at "bins=\"$e\""'
            - 'after step 1 (typeMath): unexpected warning doenet-w0139 at "<binCounts bins=\"$e\">0.5 1.5 2.5 3.5 4.5</binCounts>"'
            - 'after step 2 (typeMath): no info at "to=\"$n\""'
            - 'after step 2 (typeMath): no info at "bins=\"$e\""'
            - 'after step 2 (typeMath): unexpected warning doenet-w0139 at "<binCounts bins=\"$e\">0.5 1.5 2.5 3.5 4.5</binCounts>"'
            - 'after step 3 (typeMath): shows'
            - 'after step 3 (typeMath): no info at "to=\"$n\""'
            - 'after step 3 (typeMath): no info at "bins=\"$e\""'
            - 'after step 3 (typeMath): unexpected warning doenet-w0139 at "<binCounts bins=\"$e\">0.5 1.5 2.5 3.5 4.5</binCounts>"'
            - 'after step 4 (typeMath): shows'
            - 'after step 4 (typeMath): no info at "to=\"$n\""'
            - 'after step 4 (typeMath): no info at "bins=\"$e\""'
            - 'after step 4 (typeMath): unexpected warning doenet-w0139 at "<binCounts bins=\"$e\">0.5 1.5 2.5 3.5 4.5</binCounts>"'
```
