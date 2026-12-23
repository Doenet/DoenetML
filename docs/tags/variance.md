# `<variance>`

What a `<variance>` makes: the variance of its items' values, of a sample, or with `population` of the
whole population. This is a tag spec ([README](README.md)): each statement has an id from what it
says, and under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't use, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); a number computed from a blank is a blank (VALUES-2.3).

## The value

### variance.sample: the sample variance, or the population's with `population`

**Statement.** A variance is the variance of its items' values as a sample, dividing by one less than
the number of items; with `population`, it divides by the number of items. One item has no sample
variance: `NaN`; its population variance is `0`. No items is a blank: a warning at the variance when the DoenetML shows it has no items, and an
info when a value leaves it none for now (DIAGNOSTICS-2.2).

```yaml case
name: the sample variance, or the population's
doenetML: <p><variance>1 2 3 4</variance> <variance population>1 2 3 4</variance></p>
expect: { shows: "1.67 1.25" }
```

```yaml case
name: one item has no sample variance, and a population variance of 0
doenetML: <p><variance>5</variance> <variance population>5</variance></p>
expect: { shows: "NaN 0" }
expectedFailures:
    cells:
        ref: "#3645"
        reason: "NaN is shown \\mathrm{NaN}"
        fails:
            - "after the load: shows"
```

```yaml case
name: a reference to a list is its entries
doenetML: <list name="l" type="number">4 1 3 2</list><p><variance>$l</variance></p>
expect: { shows: "4, 1, 3, 2 1.67" }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a blank, with a warning
doenetML: <p>a<variance/>b</p>
expect:
    shows: "a＿b"
    diagnostics:
        - { level: warning, marks: <variance/> }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items for now, from a value, is a blank, with an info
doenetML: <mathInput name="n" prefill="2"/><p><variance><sequence length="$n"/></variance></p>
expect: { shows: "[2] 0.5" }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] ＿"
          diagnostics:
              - { level: info, marks: <variance><sequence length="$n"/></variance> }
expectedFailures:
    js:
        ref: "#4235"
        reason: "no info"
        fails:
            - 'after step 1 (typeMath): no info at "<variance><sequence length=\"$n\"/></variance>"'
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop, so the info can't be seen (#4235)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<variance><sequence length=\"$n\"/></variance>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<variance><sequence length=\"$n\"/></variance>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<variance><sequence length=\"$n\"/></variance>"'
```

```yaml case
principle: [LISTS-1.6, LISTS-2.5, REFERENCES-2.4, VALUES-2.11]
name: items written as text, references side by side, a list among them, and an extend
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number></setup>
    <p><variance name="v">3 17 1</variance>|<variance name="n">$a$b$c</variance>|<variance>$a $b $c</variance>|<variance><list type="number">3 17 5-4</list></variance>|<variance name="ev" extend="$v"/></p>
expect:
    shows: "76|76|76|76|76"
    references:
        - { ref: $v.isNumber, value: true }
        - { ref: $n.isNumber, value: true }
        - { ref: $ev.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a variance has no isNumber"
        fails:
            - "after the load: $v.isNumber is"
            - "after the load: $n.isNumber is"
            - "after the load: $ev.isNumber is"
```

```yaml case
principle: VALUES-2.11
name: a math and a variance among the items
doenetML: <p><variance name="w"><math>3</math><variance><number>17</number><number>5-4</number></variance></variance> <variance name="wp" population><math>4</math><variance population><number>17</number><number>5-4</number></variance></variance></p>
expect:
    shows: "7812.5 900"
    references:
        - { ref: $w.isNumber, value: true }
        - { ref: $wp.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a variance has no isNumber"
        fails:
            - "after the load: $w.isNumber is"
            - "after the load: $wp.isNumber is"
```

```yaml case
principle: REFERENCES-2.4
name: the sample and population variance of the first primes and of 1 to 100, in an extend and a copied paragraph
doenetML: |
    <p name="p"><variance name="v" displayDigits="10">2 3 5 7</variance> <variance name="h" displayDigits="10"><sequence to="100"/></variance> <variance population name="pv" displayDigits="10">2 3 5 7</variance> <variance population name="ph" displayDigits="10"><sequence to="100"/></variance></p>
    <p name="q"><variance name="ev" extend="$v"/> <variance name="eh" extend="$h"/> <variance name="epv" extend="$pv"/> <variance name="eph" extend="$ph"/></p><p name="r" extend="$p"/>
expect:
    showsOf:
        - { name: p, shows: "4.916666667 841.6666667 3.6875 833.25" }
        - { name: q, shows: "4.916666667 841.6666667 3.6875 833.25" }
        - { name: r, shows: "4.916666667 841.6666667 3.6875 833.25" }
    references:
        - { ref: $v, value: 4.916666666666667 }
        - { ref: $h, value: 841.6666666666666 }
        - { ref: $pv, value: 3.6875 }
        - { ref: $ph, value: 833.25 }
        - { ref: $ev, value: 4.916666666666667 }
        - { ref: $eph, value: 833.25 }
        - { ref: $epv.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a variance has no isNumber"
        fails:
            - "after the load: $epv.isNumber is"
```
