# `<cumulativeProduct>`

What a `<cumulativeProduct>` makes: the running products of its items, a list as long as its items. This is a tag spec ([README](README.md)): each statement has an id from what it says, and under it the
cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't multiply, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); its result is a list, which an index reads and
whose `numItems` is its own (LISTS-1.2, LISTS-1.3); a blank item makes a number entry a blank
(VALUES-2.3). `forceSymbolic` and `forceNumeric` do to each entry what they do to a `<product>`
(VALUES-2.11).

## The products

### cumulativeProduct.products: the k-th entry is the product of the first k items

**Statement.** A cumulativeProduct has one entry for each item, the k-th the product of the first k items, as a
`<product>` of them gives it (product.value): `1 2 3 4` gives `1, 2, 6, 24`. Items with no numerical value
give expressions, as written (`x 2` gives `x, x 2`), exact values are kept (`1/2 2/3` gives
`1/2, 1/2 2/3`), and a blank item stays in every product after it. No items gives no entries.

```yaml case
name: the running products of the items
doenetML: <p><cumulativeProduct name="c">1 2 3 4</cumulativeProduct>|<cumulativeProduct>2 0 5</cumulativeProduct>|<cumulativeProduct>7</cumulativeProduct></p>
expect:
    shows: "1, 2, 6, 24|2, 0, 0|7"
    references:
        - { ref: "$c[3]", value: 6 }
        - { ref: $c.numItems, value: 4 }
```

```yaml case
name: a reference to a list is its entries, and a sequence is its terms
doenetML: <list name="l">30 45</list><p><cumulativeProduct>$l 2</cumulativeProduct>|<cumulativeProduct><sequence from="1" to="6"/></cumulativeProduct></p>
expect: { shows: "30, 45 30, 1350, 2700|1, 2, 6, 24, 120, 720" }
```

```yaml case
name: items with no numerical value and exact ones give expressions, and a blank stays in every product after it
doenetML: <p><cumulativeProduct>x 2 y</cumulativeProduct>|<cumulativeProduct>1/2 2/3</cumulativeProduct>|<cumulativeProduct><number>2</number><math/><number>3</number></cumulativeProduct></p>
expect: { shows: "x, x 2, x 2 y|\\frac{1}{2}, \\frac{1}{2} \\frac{2}{3}|2, 2 ＿, 2 ＿ 3" }
```

```yaml case
name: no items gives no entries
doenetML: <p>a<cumulativeProduct/>b</p>
expect: { shows: "ab" }
```

```yaml case
principle: VALUES-2.11
name: forceSymbolic keeps the products as written, and forceNumeric gives numbers
doenetML: <p><cumulativeProduct forceSymbolic>1 2 3</cumulativeProduct>|<cumulativeProduct forceNumeric>1/2 4 x</cumulativeProduct></p>
expect: { shows: "1, 1 2, 1 2 3|0.5, 2, NaN" }
```

```yaml case
name: displayDigits rounds each entry shown
doenetML: <p><cumulativeProduct name="c" displayDigits="4">1.05 1.03 1.08</cumulativeProduct>|$c[3]</p>
expect: { shows: "1.05, 1.082, 1.168|1.168" }
```

```yaml case
name: a group of several is one item, an error at the cumulativeProduct
principle: LISTS-2.5
doenetML: <cumulativeProduct><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></cumulativeProduct><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <cumulativeProduct><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></cumulativeProduct> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<cumulativeProduct><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></cumulativeProduct>"'
```

```yaml case
principle: [LISTS-1.5, REFERENCES-2.4, COPIES-1.1]
name: a hidden item counts, and an extend and a copy have the same entries
doenetML: <p><cumulativeProduct name="c">2 <number hide>5</number> 3</cumulativeProduct>|<cumulativeProduct extend="$c"/>|<cumulativeProduct copy="$c"/></p>
expect: { shows: "2, 10, 30|2, 10, 30|2, 10, 30" }
```

```yaml case
principle: VALUES-2.3
name: a blank among numbers makes the entries it is in blank
doenetML: <mathInput name="mi"/><setup><list name="l" type="number">2 $mi 3</list></setup><p><cumulativeProduct>$l</cumulativeProduct></p>
expect: { shows: "[] 2, ＿, ＿" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "NaN, not a blank"
        fails:
            - 'after the load: shows'
```

## As the document runs

### cumulativeProduct.follows: the entries follow the items and how many there are

**Statement.** When an item changes, or the items are more or fewer, the entries change with them.

```yaml case
name: the entries follow a change to an item
doenetML: <mathInput name="mi" prefill="2"/><p><cumulativeProduct>1 $mi 3</cumulativeProduct></p>
expect: { shows: "[2] 1, 2, 6" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 1, 5, 15" }
```

```yaml case
name: the entries follow how many items there are
doenetML: <mathInput name="n" prefill="3"/><p><cumulativeProduct><sequence length="$n"/></cumulativeProduct></p>
expect: { shows: "[3] 1, 2, 6", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 1, 2, 6, 24" }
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
