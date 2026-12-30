# `<cumulativeMax>`

What a `<cumulativeMax>` makes: the largest of its items so far at each of them, a list as long as its items. This is a tag spec ([README](README.md)): each statement has an id from what it says, and under it the
cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't compare, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); its result is a list, which an index reads and
whose `numItems` is its own (LISTS-1.2, LISTS-1.3); a blank item makes a number entry a blank
(VALUES-2.3). `forceSymbolic` and `forceNumeric` do to each entry what they do to a `<max>`
(VALUES-2.11).

## The entries

### cumulativeMax.entries: the k-th entry is the largest of the first k items

**Statement.** A cumulativeMax has one entry for each item, the k-th the largest of the first k items, as
a `<max>` of them gives it (max.value): `3 1 4` gives `3, 3, 4`, and exact values compare by value. Where one of the first k has no
numerical value, the k-th entry is an expression, `max(…)` of them as written; the first entry is the
first item, whatever it is. A blank item stays in every entry after it. No items gives no entries.

```yaml case
name: the largest of the items so far
doenetML: <p><cumulativeMax name="c">3 1 4 1 5</cumulativeMax>|<cumulativeMax>7</cumulativeMax>|<cumulativeMax>-1 2 -3</cumulativeMax></p>
expect:
    shows: "3, 3, 4, 4, 5|7|-1, 2, 2"
    references:
        - { ref: "$c[3]", value: 4 }
        - { ref: $c.numItems, value: 5 }
```

```yaml case
name: a reference to a list is its entries, and the last entry is the max of the items
doenetML: <list name="l" type="number">3 1 4</list><p><cumulativeMax name="c">$l 2</cumulativeMax>|$c[4] <max>$l 2</max></p>
expect: { shows: "3, 1, 4 3, 3, 4, 4|4 4" }
```

```yaml case
name: exact values compare by value, and an entry is the item itself
principle: LISTS-2.5
doenetML: <p><cumulativeMax>1/2 0.3 2/3</cumulativeMax></p>
expect: { shows: "\\frac{1}{2}, \\frac{1}{2}, \\frac{2}{3}" }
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
doenetML: <p><cumulativeMax>x 1 3</cumulativeMax>|<cumulativeMax><number>2</number><math/><number>3</number></cumulativeMax></p>
expect: { shows: "x, \\operatorname{max}( x, 1 ), \\operatorname{max}( x, 1, 3 )|2, \\operatorname{max}( 2, ＿ ), \\operatorname{max}( 2, ＿, 3 )" }
```

```yaml case
name: the entries before an item with no numerical value are numbers
doenetML: <p><cumulativeMax>3 1 x</cumulativeMax></p>
expect: { shows: "3, 3, \\operatorname{max}( 3, 1, x )" }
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
doenetML: <p><cumulativeMax forceSymbolic>3 1</cumulativeMax>|<cumulativeMax forceNumeric>pi 3</cumulativeMax>|<cumulativeMax><number>4</number> <text>5</text></cumulativeMax></p>
expect: { shows: "3, \\operatorname{max}( 3, 1 )|3.14, 3.14|4, 5" }
```

```yaml case
principle: VALUES-2.3
name: a blank among numbers makes the entries it is in blank
doenetML: <mathInput name="mi"/><setup><list name="l" type="number">2 $mi 3</list></setup><p><cumulativeMax>$l</cumulativeMax></p>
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
doenetML: <p>a<cumulativeMax/>b</p>
expect: { shows: "ab" }
```

```yaml case
name: a group of several is one item, an error at the cumulativeMax
principle: LISTS-2.5
doenetML: <cumulativeMax><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></cumulativeMax><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <cumulativeMax><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></cumulativeMax> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<cumulativeMax><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></cumulativeMax>"'
```

```yaml case
principle: [LISTS-1.5, REFERENCES-2.4, COPIES-1.1]
name: a hidden item counts, and an extend and a copy have the same entries
doenetML: <p><cumulativeMax name="c">2 <number hide>5</number> 3</cumulativeMax>|<cumulativeMax extend="$c"/>|<cumulativeMax copy="$c"/></p>
expect: { shows: "2, 5, 5|2, 5, 5|2, 5, 5" }
```

## As the document runs

### cumulativeMax.follows: the entries follow the items and how many there are

**Statement.** When an item changes, or the items are more or fewer, the entries change with them.

```yaml case
name: the entries follow a change to an item
doenetML: <mathInput name="mi" prefill="2"/><p><cumulativeMax>1 $mi 3</cumulativeMax></p>
expect: { shows: "[2] 1, 2, 3" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 1, 5, 5" }
```

```yaml case
name: the entries follow how many items there are
doenetML: <mathInput name="n" prefill="3"/><p><cumulativeMax><sequence length="$n"/></cumulativeMax></p>
expect: { shows: "[3] 1, 2, 3", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 1, 2, 3, 4" }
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
