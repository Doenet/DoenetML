# `<mean>`

What a `<mean>` makes: the mean of its items' values. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript
core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't use, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); a blank item is held as a part of a math result (`1 + ＿`), and makes a
number result a blank (VALUES-2.3).

## The value

### mean.value: the sum of the items divided by how many there are

**Statement.** A mean is the sum of its items' values divided by the number of items. Numbers give a
number, shown with the default rounding of a number; items with no numerical value give an
expression (`x y` is `(x + y)/2`), and a blank stays in it. No items is a blank: a warning at the mean when the DoenetML shows it has no items, and an
info when a value leaves it none for now (DIAGNOSTICS-2.2).

```yaml case
name: numbers give a number
doenetML: <p><mean>1 2 3 4</mean> <mean><number>2</number> 4</mean> <mean forceNumeric>1 2 2</mean></p>
expect: { shows: "2.5 3 1.67" }
```

```yaml case
principle: VALUES-2.3
name: items with no numerical value give an expression, a blank included
doenetML: <p><mean>x y</mean> <mean><math/> 2</mean></p>
expect: { shows: "\\frac{x + y}{2} \\frac{＿ + 2}{2}" }
```

```yaml case
name: the mean follows its items
doenetML: <mathInput name="mi" prefill="2"/><p><mean>1 $mi 3</mean></p>
expect: { shows: "[2] 2" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 3" }
```

```yaml case
name: a reference to a list is its entries
doenetML: <list name="l" type="number">4 1 3 2</list><p><mean>$l</mean></p>
expect: { shows: "4, 1, 3, 2 2.5" }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a blank, with a warning
doenetML: <p>a<mean/>b</p>
expect:
    shows: "a＿b"
    diagnostics:
        - { level: warning, marks: <mean/> }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items for now, from a value, is a blank, with an info
doenetML: <mathInput name="n" prefill="2"/><p><mean><sequence length="$n"/></mean></p>
expect: { shows: "[2] 1.5" }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] ＿"
          diagnostics:
              - { level: info, marks: <mean><sequence length="$n"/></mean> }
expectedFailures:
    js:
        ref: "#4235"
        reason: "no info"
        fails:
            - 'after step 1 (typeMath): no info at "<mean><sequence length=\"$n\"/></mean>"'
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop, so the info can't be seen (#4235)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<mean><sequence length=\"$n\"/></mean>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<mean><sequence length=\"$n\"/></mean>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<mean><sequence length=\"$n\"/></mean>"'
```

```yaml case
principle: [LISTS-1.6, LISTS-2.5, REFERENCES-2.4, VALUES-2.11]
name: items written as text, references side by side, a list or a mean among them, and an extend
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number></setup>
    <p><mean name="t">3 17 1</mean>|<mean name="n">$a$b$c</mean>|<mean>$a $b $c</mean>|<mean><list type="number">3 17 5-4</list></mean>|<mean name="w"><math>3</math><mean><number>17</number><number>5-4</number></mean></mean>|<mean name="v">x x+y x+y+z</mean>|<mean name="ev" extend="$v"/>|<mean name="en" extend="$n"/></p>
expect:
    shows: "7|7|7|7|6|\\frac{x + x + y + x + y + z}{3}|\\frac{x + x + y + x + y + z}{3}|7"
    references:
        - { ref: $t.isNumber, value: true }
        - { ref: $n.isNumber, value: true }
        - { ref: $w.isNumber, value: true }
        - { ref: $en.isNumber, value: true }
        - { ref: $ev.isNumber, value: false }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a mean has no isNumber"
        fails:
            - "after the load: $t.isNumber is"
            - "after the load: $n.isNumber is"
            - "after the load: $w.isNumber is"
            - "after the load: $en.isNumber is"
            - "after the load: $ev.isNumber is"
```

```yaml case
principle: REFERENCES-2.4
name: the mean of the first primes and of 1 to 100, in an extend and a copied paragraph
doenetML: |
    <p name="p"><mean name="m">2 3 5 7</mean> <mean name="h"><sequence to="100"/></mean></p><p name="q"><mean extend="$m"/> <mean extend="$h"/></p><p name="r" extend="$p"/>
expect:
    showsOf:
        - { name: p, shows: "4.25 50.5" }
        - { name: q, shows: "4.25 50.5" }
        - { name: r, shows: "4.25 50.5" }
```
