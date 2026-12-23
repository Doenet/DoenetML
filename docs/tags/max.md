# `<max>`

What a `<max>` makes: the largest of its items' values. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript
core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't compare, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); a blank is kept as a part of an expression (VALUES-2.3).

## The value

### max.value: the largest of the items, or an expression when one has no numerical value

**Statement.** A max compares its items by value, exact values included, and gives the largest:
`1/2 0.3 2/3` gives `2/3`, and a list of exact fractions its largest fraction.
When an item has no numerical value, it is an expression, `max(…)` of the items as written. No items is a blank: a warning at the max when the DoenetML shows it has no items, and an
info when a value leaves it none for now (DIAGNOSTICS-2.2).

```yaml case
name: the largest of numbers
doenetML: <p><max>3 1 2</max> <max>-1 5</max></p>
expect: { shows: "3 5" }
```

```yaml case
name: an item with no numerical value gives an expression
doenetML: <p><max>x 1</max></p>
expect: { shows: "\\operatorname{max}( x, 1 )" }
```

```yaml case
name: it follows its items
doenetML: <mathInput name="mi" prefill="2"/><p><max>3 $mi</max></p>
expect: { shows: "[2] 3" }
steps:
    - do: typeMath
      name: mi
      value: "9"
      expect: { shows: "[9] 9" }
```

```yaml case
name: a reference to a list is its entries
doenetML: <list name="l" type="number">4 1 3 2</list><p><max>$l</max></p>
expect: { shows: "4, 1, 3, 2 4" }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a blank, with a warning
doenetML: <p>a<max/>b</p>
expect:
    shows: "a＿b"
    diagnostics:
        - { level: warning, marks: <max/> }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items for now, from a value, is a blank, with an info
doenetML: <mathInput name="n" prefill="2"/><p><max><sequence length="$n"/></max></p>
expect: { shows: "[2] 2" }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] ＿"
          diagnostics:
              - { level: info, marks: <max><sequence length="$n"/></max> }
expectedFailures:
    js:
        ref: "#4235"
        reason: "no info"
        fails:
            - 'after step 1 (typeMath): no info at "<max><sequence length=\"$n\"/></max>"'
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop, so the info can't be seen (#4235)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<max><sequence length=\"$n\"/></max>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<max><sequence length=\"$n\"/></max>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<max><sequence length=\"$n\"/></max>"'
```

```yaml case
name: exact values are compared by value, and the largest is given
doenetML: <list name="l">1/2 0.3 2/3</list><p><max>$l</max></p>
expect: { shows: "\\frac{1}{2}, 0.3, \\frac{2}{3} \\frac{2}{3}" }
expectedFailures:
    js:
        ref: "#4236"
        reason: "left unevaluated: max(1/2, 0.3, 2/3)"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4236"
        reason: "left unevaluated: max(1/2, 0.3, 2/3)"
        fails:
            - "after the load: shows"
```

```yaml case
principle: [LISTS-1.6, LISTS-2.5, REFERENCES-2.4]
name: items written as text, references side by side, a list or a max among them, and an extend
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number></setup>
    <p><max name="n">3 17 1</max>|<max>$a$b$c</max>|<max>$a $b $c</max>|<max><list type="number">3 17 5-4</list></max>|<max name="o"><math>3</math><max><number>17</number><number>1</number></max></max>|<max name="en" extend="$n"/>|<max name="s">x x+y x+y+z</max>|<max name="es" extend="$s"/></p>
expect:
    shows: "17|17|17|17|17|17|\\operatorname{max}( x, x + y, x + y + z )|\\operatorname{max}( x, x + y, x + y + z )"
    references:
        - { ref: $n.isNumber, value: true }
        - { ref: $o.isNumber, value: true }
        - { ref: $en.isNumber, value: true }
        - { ref: $s.isNumber, value: false }
        - { ref: $es.isNumber, value: false }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a max has no isNumber"
        fails:
            - "after the load: $n.isNumber is"
            - "after the load: $o.isNumber is"
            - "after the load: $en.isNumber is"
            - "after the load: $s.isNumber is"
            - "after the load: $es.isNumber is"
```

```yaml case
principle: LISTS-2.5
name: a list with no entries among the items adds none
doenetML: <list name="e"/><p><max>8 $e 0</max> <max>$e 3</max></p>
expect: { shows: "8 3" }
```
