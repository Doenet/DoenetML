# `<variance>`

What a `<variance>` makes: the variance of its items' values, of a sample, or with `population` of the
whole population. This is a tag spec ([README](README.md)): each statement has an id from what it
says, and under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't use, an error at load at the tag
(LISTS-2.5); a number computed from a blank is a blank (VALUES-2.3).

## The value

### variance.sample: the sample variance, or the population's with `population`

**Statement.** A variance is the variance of its items' values as a sample, dividing by one less than
the number of items; with `population`, it divides by the number of items. One item has no sample
variance: `NaN`; its population variance is `0`.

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
