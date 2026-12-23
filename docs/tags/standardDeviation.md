# `<standardDeviation>`

What a `<standardDeviation>` makes: the standard deviation of its items' values, of a sample, or with `population` of the
whole population. This is a tag spec ([README](README.md)): each statement has an id from what it
says, and under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't use, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); a number computed from a blank is a blank (VALUES-2.3).

## The value

### standardDeviation.sample: the sample standard deviation, or the population's with `population`

**Statement.** A standardDeviation is the standard deviation of its items' values as a sample, dividing by one less than
the number of items; with `population`, it divides by the number of items. One item has no sample
standard deviation: `NaN`; its population standard deviation is `0`. No items is a blank: a warning at the standardDeviation when the DoenetML shows it has no items, and an
info when a value leaves it none for now (DIAGNOSTICS-2.2).

```yaml case
name: the sample standard deviation, or the population's
doenetML: <p><standardDeviation>2 4 4 4 5 5 7 9</standardDeviation> <standardDeviation population>2 4 4 4 5 5 7 9</standardDeviation></p>
expect: { shows: "2.14 2" }
```

```yaml case
name: one item has no sample standard deviation, and a population standard deviation of 0
doenetML: <p><standardDeviation>5</standardDeviation> <standardDeviation population>5</standardDeviation></p>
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
doenetML: <list name="l" type="number">4 1 3 2</list><p><standardDeviation>$l</standardDeviation></p>
expect: { shows: "4, 1, 3, 2 1.29" }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a blank, with a warning
doenetML: <p>a<standardDeviation/>b</p>
expect:
    shows: "a＿b"
    diagnostics:
        - { level: warning, marks: <standardDeviation/> }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items for now, from a value, is a blank, with an info
doenetML: <mathInput name="n" prefill="2"/><p><standardDeviation><sequence length="$n"/></standardDeviation></p>
expect: { shows: "[2] 0.707" }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] ＿"
          diagnostics:
              - { level: info, marks: <standardDeviation><sequence length="$n"/></standardDeviation> }
expectedFailures:
    js:
        ref: "#4235"
        reason: "no info"
        fails:
            - 'after step 1 (typeMath): no info at "<standardDeviation><sequence length=\"$n\"/></standardDeviation>"'
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop, so the info can't be seen (#4235)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<standardDeviation><sequence length=\"$n\"/></standardDeviation>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<standardDeviation><sequence length=\"$n\"/></standardDeviation>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<standardDeviation><sequence length=\"$n\"/></standardDeviation>"'
```

```yaml case
principle: [LISTS-1.6, LISTS-2.5, REFERENCES-2.4]
name: items written as text, references side by side, a list among them, and an extend
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number></setup>
    <p><standardDeviation name="w">3 17 1</standardDeviation>|<standardDeviation>$a$b$c</standardDeviation>|<standardDeviation>$a $b $c</standardDeviation>|<standardDeviation><list type="number">3 17 5-4</list></standardDeviation>|<standardDeviation name="ew" extend="$w"/></p>
expect:
    shows: "8.72|8.72|8.72|8.72|8.72"
    references:
        - { ref: $w.isNumber, value: true }
        - { ref: $ew.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a standard deviation has no isNumber"
        fails:
            - "after the load: $w.isNumber is"
            - "after the load: $ew.isNumber is"
```

```yaml case
name: a math and a standard deviation among the items
doenetML: <p><standardDeviation name="o"><math>3</math><standardDeviation><number>17</number><number>5-4</number></standardDeviation></standardDeviation> <standardDeviation name="op" population><math>3</math><standardDeviation population><number>17</number><number>5-4</number></standardDeviation></standardDeviation></p>
expect:
    shows: "5.88 2.5"
    references:
        - { ref: $o.isNumber, value: true }
        - { ref: $op.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a standard deviation has no isNumber"
        fails:
            - "after the load: $o.isNumber is"
            - "after the load: $op.isNumber is"
```

```yaml case
principle: REFERENCES-2.4
name: the sample and population standard deviation of the first primes and of 1 to 100, in an extend and a copied paragraph
doenetML: |
    <p name="p"><standardDeviation name="s" displayDigits="10">2 3 5 7</standardDeviation> <standardDeviation name="t" displayDigits="10"><sequence to="100"/></standardDeviation> <standardDeviation population name="ps" displayDigits="10">2 3 5 7</standardDeviation> <standardDeviation population name="pt" displayDigits="10"><sequence to="100"/></standardDeviation></p>
    <p name="q"><standardDeviation name="es" extend="$s"/> <standardDeviation name="et" extend="$t"/> <standardDeviation name="eps" extend="$ps"/> <standardDeviation name="ept" extend="$pt"/></p><p name="r" extend="$p"/>
expect:
    showsOf:
        - { name: p, shows: "2.217355783 29.01149198 1.920286437 28.86607005" }
        - { name: q, shows: "2.217355783 29.01149198 1.920286437 28.86607005" }
        - { name: r, shows: "2.217355783 29.01149198 1.920286437 28.86607005" }
    references:
        - { ref: $s, value: 2.217355782608345 }
        - { ref: $t, value: 29.011491975882016 }
        - { ref: $ps, value: 1.920286436967152 }
        - { ref: $pt, value: 28.86607004772212 }
        - { ref: $es, value: 2.217355782608345 }
        - { ref: $ept, value: 28.86607004772212 }
        - { ref: $eps.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a standard deviation has no isNumber"
        fails:
            - "after the load: $eps.isNumber is"
```
