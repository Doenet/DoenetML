# `<sum>`

What a `<sum>` makes: the sum of its items' values. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript
core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, a list or collection among them is its entries, and a wrapper of several is one item
it can't add, an error at load at the tag (LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); a blank item is held as a part of a math result (`1 + ＿`), and makes a
number result a blank (VALUES-2.3).

## The value

### sum.value: the sum of the items, as a number or an expression

**Statement.** A sum adds its items' values. Numbers give a number, shown with the default rounding
of a number (`0.1 0.2` is `0.3`); `forceNumeric` gives a number even from exact values. Items with
no numerical value give an expression of the sum (`x 2 x` is `x + 2 + x`, as written); a blank item
stays in it as a blank (`1 + ＿`). Exact values stay exact and the sum isn't simplified:
`1/2 1/3` is `1/2 + 1/3`. No items is `0`, the empty sum: a warning at the sum when the DoenetML
shows it has no items (DIAGNOSTICS-2.2), and nothing when a value leaves it none, since `0` is a
full answer, not a missing part (DIAGNOSTICS-2.1; decided on #3250). The result reads
as a number where one is read: in an attribute, a `<number>` or a comparison.

```yaml case
name: numbers give a number, shown with the default rounding
doenetML: <p><sum>1 2 3</sum> <sum>0.1 0.2</sum> <sum forceNumeric>1/2 1/3</sum> <sum>5</sum></p>
expect: { shows: "6 0.3 0.833 5" }
```

```yaml case
principle: VALUES-2.3
name: items with no numerical value give an expression, a blank included
doenetML: <p><sum>x 2 x</sum> <sum><number>1</number><math/></sum></p>
expect: { shows: "x + 2 + x 1 + ＿" }
```

```yaml case
principle: LISTS-2.5
name: lists, sequences and wrappers of one among the items are their values
doenetML: <list name="l">1 2 3</list><p><sum>$l 4</sum> <sum><sequence length="4"/></sum> <sum><group><number>7</number></group> 1</sum></p>
expect: { shows: "1, 2, 3 10 10 8" }
```

```yaml case
principle: LISTS-2.5
name: the values a repeat makes are its items
doenetML: <p><sum><repeatForSequence length="3" valueName="v"><number>$v</number></repeatForSequence></sum></p>
expect: { shows: "6" }
expectedFailures:
    cells:
        ref: "#3822"
        reason: "a repeat inside the sum is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<sum><repeatForSequence length=\"3\" valueName=\"v\"><number>$v</number></repeatForSequence></sum>"'
```

```yaml case
name: the sum is read as a number, and follows its items
doenetML: <mathInput name="mi" prefill="2"/><setup><sum name="s">1 $mi</sum></setup><p>$s <number>$s*2</number> <sequence length="$s"/> <boolean>$s > 3</boolean></p>
expect: { shows: "[2] 3 6 1, 2, 3 false" }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "[3] 4 8 1, 2, 3, 4 true" }
```

```yaml case
# Pinning: both cores leave an exact sum unsimplified, and the maintainer kept it (#3250).
name: exact values stay exact, and the sum isn't simplified
doenetML: <p><sum>1/2 1/3</sum></p>
expect: { shows: "\\frac{1}{2} + \\frac{1}{3}" }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is 0, with a warning
doenetML: <p>a<sum/>b</p>
expect:
    shows: "a0b"
    diagnostics:
        - { level: warning, marks: <sum/> }
expectedFailures:
    js:
        ref: "#4235"
        reason: "a blank, not 0"
        fails:
            - "after the load: shows"
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items for now, from a value, is 0, with nothing said
doenetML: <mathInput name="n" prefill="2"/><p><sum><sequence length="$n"/></sum></p>
expect: { shows: "[2] 3" }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0] 0" }
expectedFailures:
    js:
        ref: "#4235"
        reason: "a blank, not 0"
        fails:
            - "after step 1 (typeMath): shows"
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<sum><sequence length=\"$n\"/></sum>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<sum><sequence length=\"$n\"/></sum>"'
```

```yaml case
name: a reference to a list is its entries
doenetML: <list name="l" type="number">4 1 3 2</list><p><sum>$l</sum></p>
expect: { shows: "4, 1, 3, 2 10" }
```

```yaml case
principle: [LISTS-1.6, LISTS-2.5, REFERENCES-2.4, VALUES-2.11]
name: items written as text, references side by side, a list or a sum among them, and an extend
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number><math name="q">6/2</math></setup>
    <p><sum name="t">3 17 1</sum>|<sum>6/2 17 5-4</sum>|<sum name="n">$a$b$c</sum>|<sum>$a $b $c</sum>|<sum>$q$b$c</sum>|<sum><list type="number">3 17 5-4</list></sum>|<sum name="w"><math>3</math><sum><number>17</number><number>1</number></sum></sum>|<sum name="s">x x+y x+y+z</sum>|<sum><list type="math">x x+y x+y+z</list></sum>|<sum name="en" extend="$n"/>|<sum name="es" extend="$s"/></p>
expect:
    shows: "21|\\frac{6}{2} + 17 + 5 - 4|21|21|\\frac{6}{2} + 17 + 1|21|21|x + x + y + x + y + z|x + x + y + x + y + z|21|x + x + y + x + y + z"
    references:
        - { ref: $t.isNumber, value: true }
        - { ref: $n.isNumber, value: true }
        - { ref: $w.isNumber, value: true }
        - { ref: $en.isNumber, value: true }
        - { ref: $es.isNumber, value: false }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a sum has no isNumber"
        fails:
            - "after the load: $t.isNumber is"
            - "after the load: $n.isNumber is"
            - "after the load: $w.isNumber is"
            - "after the load: $en.isNumber is"
            - "after the load: $es.isNumber is"
```
