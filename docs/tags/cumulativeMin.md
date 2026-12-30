# `<cumulativeMin>`

What a `<cumulativeMin>` makes: the smallest of its items so far at each of them, a list as long as its items. This is a tag spec ([README](README.md)): each statement has an id from what it says, and under it the
cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't compare, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); its result is a list, which an index reads and
whose `numItems` is its own (LISTS-1.2, LISTS-1.3); a blank item makes a number entry a blank
(VALUES-2.3). `forceSymbolic` and `forceNumeric` do to each entry what they do to a `<min>`
(VALUES-2.11).

## The entries

### cumulativeMin.entries: the k-th entry is the smallest of the first k items

**Statement.** A cumulativeMin has one entry for each item, the k-th the smallest of the first k items, as
a `<min>` of them gives it (min.value): `3 1 4` gives `3, 1, 1`, and exact values compare by value. Where one of the first k has no
numerical value, the k-th entry is an expression, `min(…)` of them as written; the first entry is the
first item, whatever it is. A blank item stays in every entry after it. No items gives no entries.

```yaml case
name: the smallest of the items so far
doenetML: <p><cumulativeMin name="c">3 1 4 1 5</cumulativeMin>|<cumulativeMin>7</cumulativeMin>|<cumulativeMin>-1 2 -3</cumulativeMin></p>
expect:
    shows: "3, 1, 1, 1, 1|7|-1, -1, -3"
    references:
        - { ref: "$c[3]", value: 1 }
        - { ref: $c.numItems, value: 5 }
```

```yaml case
name: a reference to a list is its entries, and the last entry is the min of the items
doenetML: <list name="l" type="number">3 1 4</list><p><cumulativeMin name="c">$l 2</cumulativeMin>|$c[4] <min>$l 2</min></p>
expect: { shows: "3, 1, 4 3, 1, 1, 1|1 1" }
```

```yaml case
name: exact values compare by value, and an entry is the item itself
principle: LISTS-2.5
doenetML: <p><cumulativeMin>1/2 0.3 2/3</cumulativeMin></p>
expect: { shows: "\\frac{1}{2}, 0.3, 0.3" }
expectedFailures:
    js:
        ref: "#4236"
        reason: "exact values are left unevaluated"
        fails:
            - 'after the load: shows'
    cells:
        ref: "#4236"
        reason: "exact values are left unevaluated"
        fails:
            - 'after the load: shows'
```

```yaml case
name: an item with no numerical value gives an expression from it on, and so does a blank
doenetML: <p><cumulativeMin>x 1 3</cumulativeMin>|<cumulativeMin><number>2</number><math/><number>3</number></cumulativeMin></p>
expect: { shows: "x, \\operatorname{min}( x, 1 ), \\operatorname{min}( x, 1, 3 )|2, \\operatorname{min}( 2, ＿ ), \\operatorname{min}( 2, ＿, 3 )" }
```

```yaml case
name: the entries before an item with no numerical value are numbers
doenetML: <p><cumulativeMin>3 1 x</cumulativeMin></p>
expect: { shows: "3, 1, \\operatorname{min}( 3, 1, x )" }
expectedFailures:
    js:
        ref: "#4236"
        reason: "they are left unevaluated too"
        fails:
            - 'after the load: shows'
    cells:
        ref: "#4236"
        reason: "they are left unevaluated too"
        fails:
            - 'after the load: shows'
```

```yaml case
name: forceSymbolic keeps the entries as written, forceNumeric gives numbers, and a text that reads as a number is one
doenetML: <p><cumulativeMin forceSymbolic>3 1</cumulativeMin>|<cumulativeMin forceNumeric>pi 3</cumulativeMin>|<cumulativeMin><number>4</number> <text>5</text></cumulativeMin></p>
expect: { shows: "3, \\operatorname{min}( 3, 1 )|3.14, 3|4, 4" }
```

```yaml case
principle: VALUES-2.3
name: a blank among numbers makes the entries it is in blank
doenetML: <mathInput name="mi"/><setup><list name="l" type="number">2 $mi 3</list></setup><p><cumulativeMin>$l</cumulativeMin></p>
expect: { shows: "[] 2, ＿, ＿" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "NaN, not a blank"
        fails:
            - 'after the load: shows'
    cells:
        ref: "#5709"
        reason: "NaN, not a blank"
        fails:
            - 'after the load: shows'
```

```yaml case
name: no items gives no entries
doenetML: <p>a<cumulativeMin/>b</p>
expect: { shows: "ab" }
```

```yaml case
name: a group of several is one item, an error at the cumulativeMin
principle: LISTS-2.5
doenetML: <cumulativeMin><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></cumulativeMin><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <cumulativeMin><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></cumulativeMin> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<cumulativeMin><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></cumulativeMin>"'
```

```yaml case
principle: [LISTS-1.5, REFERENCES-2.4, COPIES-1.1]
name: a hidden item counts, and an extend and a copy have the same entries
doenetML: <p><cumulativeMin name="c">4 <number hide>1</number> 3</cumulativeMin>|<cumulativeMin extend="$c"/>|<cumulativeMin copy="$c"/></p>
expect: { shows: "4, 1, 1|4, 1, 1|4, 1, 1" }
```

## As the document runs

### cumulativeMin.follows: the entries follow the items and how many there are

**Statement.** When an item changes, or the items are more or fewer, the entries change with them.

```yaml case
name: the entries follow a change to an item
doenetML: <mathInput name="mi" prefill="2"/><p><cumulativeMin>1 $mi 3</cumulativeMin></p>
expect: { shows: "[2] 1, 1, 1" }
steps:
    - do: typeMath
      name: mi
      value: "-5"
      expect: { shows: "[-5] 1, -5, -5" }
```

```yaml case
name: the entries follow how many items there are
doenetML: <mathInput name="n" prefill="3"/><p><cumulativeMin><sequence length="$n"/></cumulativeMin></p>
expect: { shows: "[3] 1, 1, 1", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 1, 1, 1, 1" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "length=\"$n\""'
            - 'after step 1 (typeMath): no info at "length=\"$n\""'
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "length=\"$n\""'
            - 'after step 1 (typeMath): no info at "length=\"$n\""'
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
```
