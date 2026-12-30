# `<differences>`

What a `<differences>` makes: how much each of its items is more than the one before it, a list one shorter than its items. This is a tag spec ([README](README.md)): each statement has an id from what it says, and under it the
cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't subtract, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); its result is a list, which an index reads and
whose `numItems` is its own (LISTS-1.2, LISTS-1.3); a blank item makes a number entry a blank
(VALUES-2.3). `forceSymbolic` and `forceNumeric` do to each entry what they do to a `<sum>`
(VALUES-2.11).

## The entries

### differences.entries: the k-th entry is the item after the k-th less the k-th

**Statement.** A differences has one entry fewer than it has items, the k-th the (k+1)-th item less the
k-th: `30 75 87 147` gives `45, 12, 60`. So it undoes a `<cumulativeSum>`, but for the first item. Items
with no numerical value give expressions, as written (`x y` gives `y - x`), exact values are kept
(`1/2 1/3` gives `1/3 - 1/2`), and a blank item stays in the entries it is in. One item, or none, gives no entries.

```yaml case
name: how much each item is more than the one before it
doenetML: <p><differences name="d">30 75 87 147</differences>|<differences>5 5 2</differences>|<differences>0.1 0.3</differences>|<count>$d</count></p>
expect:
    shows: "45, 12, 60|0, -3|0.2|3"
    references:
        - { ref: "$d[3]", value: 60 }
        - { ref: $d.numItems, value: 3 }
```

```yaml case
name: of a list, of a cumulativeSum and of its own result
doenetML: <list name="l">1 4 9 16</list><p><differences name="d">$l</differences>|<differences>$d</differences>|<differences><cumulativeSum>5 3 8 1</cumulativeSum></differences></p>
expect: { shows: "1, 4, 9, 16 3, 5, 7|2, 2|3, 8, 1" }
```

```yaml case
name: items with no numerical value and exact ones give expressions, and a blank stays in the entries it is in
doenetML: <p><differences>x y z</differences>|<differences>1/2 1/3</differences>|<differences><number>2</number><math/><number>3</number></differences></p>
expect: { shows: "y - x, z - y|\\frac{1}{3} - \\frac{1}{2}|＿ - 2, 3 - ＿" }
```

```yaml case
name: forceSymbolic keeps the entries as written, forceNumeric gives numbers, and a text that reads as a number is one
doenetML: <p><differences forceSymbolic>1 3</differences>|<differences forceNumeric>1/2 1/4</differences>|<differences><number>1</number> <text>5</text></differences></p>
expect: { shows: "3 - 1|-0.25|4" }
```

```yaml case
name: one item, or none, gives no entries
doenetML: <p>a<differences/>b<differences>7</differences>c</p>
expect: { shows: "abc" }
```

```yaml case
name: a group of several is one item, an error at the differences
principle: LISTS-2.5
doenetML: <differences><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></differences><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <differences><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></differences> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<differences><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></differences>"'
```

```yaml case
principle: [LISTS-1.5, REFERENCES-2.4, COPIES-1.1]
name: a hidden item counts, and an extend and a copy have the same entries
doenetML: <p><differences name="c">2 <number hide>5</number> 3</differences>|<differences extend="$c"/>|<differences copy="$c"/></p>
expect: { shows: "3, -2|3, -2|3, -2" }
```

```yaml case
principle: VALUES-2.3
name: a blank among numbers makes the entries it is in blank
doenetML: <mathInput name="mi"/><setup><list name="l" type="number">2 $mi 3</list></setup><p><differences>$l</differences></p>
expect: { shows: "[] ＿, ＿" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "NaN, not a blank"
        fails:
            - 'after the load: shows'
```

## As the document runs

### differences.follows: the entries follow the items and how many there are

**Statement.** When an item changes, or the items are more or fewer, the entries change with them.

```yaml case
name: the entries follow a change to an item
doenetML: <mathInput name="mi" prefill="2"/><p><differences>1 $mi 3</differences></p>
expect: { shows: "[2] 1, 1" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 4, -2" }
```

```yaml case
name: the entries follow how many items there are
doenetML: <mathInput name="n" prefill="3"/><p><differences><sequence length="$n"/></differences></p>
expect: { shows: "[3] 1, 1", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 1, 1, 1" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1]" }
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
