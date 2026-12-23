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
expectedFailures:
    cells:
        ref: "#4233"
        reason: "every digit is shown, not the default rounding"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#4233"
        reason: "every digit is shown, not the default rounding"
        fails:
            - "after the load: shows"
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a blank, with a warning
doenetML: <p>a<variance/>b</p>
expect:
    shows: "a＿b"
    diagnostics:
        - { level: warning, marks: <variance/> }
expectedFailures:
    js:
        ref: "#4235"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<variance/>"'
    cells:
        ref: "#4235"
        reason: "NaN, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<variance/>"'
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
