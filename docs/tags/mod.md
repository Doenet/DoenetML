# `<mod>`

What a `<mod>` makes: the remainder of its first item divided by its second. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with the other operators is the principles': its items are found as a `<list>`'s
are (LISTS-2.5); whether it is a number or an expression, and what `forceSymbolic`, `simplify` and
`forceNumeric` do on it (VALUES-2.11).

## The value

### mod.value: the remainder of the first item divided by the second

**Statement.** A mod of two items is the remainder of the first divided by the second: `17 3` is
`2`. An item with no numerical value, or an exact one, gives `mod(…)` of the items as written
(VALUES-2.11).

```yaml case
principle: [LISTS-1.6, REFERENCES-2.4]
name: numbers written as text, references side by side, a mod among them, and an extend
doenetML: |
    <setup><number name="s">17</number><number name="t">3</number><math name="u">3</math></setup>
    <p><mod>17 3</mod>|<mod name="mn"><number>17</number><number>3</number></mod>|<mod>$s$t</mod>|<mod>$s $t</mod>|<mod>$s$u</mod>|<mod name="o"><math>17</math><mod><number>16</number><number>9</number></mod></mod>|<mod name="em" extend="$mn"/></p>
expect:
    shows: "2|2|2|2|2|3|2"
    references:
        - { ref: $mn.isNumber, value: true }
        - { ref: $o.isNumber, value: true }
        - { ref: $em.isNumber, value: true }
```

```yaml case
name: the remainder of a number just below a multiple of the divisor is just below the divisor
principle: math.functions
doenetML: |
    <p name="p"><mod displayDigits="14"><number>3 - 10^(-12)</number><number>1</number></mod></p>
    <p name="q"><number displayDigits="14">mod(3 - 10^(-12), 1)</number></p>
    <p name="r"><boolean>mod(3 - 10^(-12), 1) > 0.5</boolean></p>
expect:
    showsOf: [{ name: p, shows: "0.999999999999" }, { name: q, shows: "0.999999999999" }, { name: r, shows: "true" }]
expectedFailures:
    js:
        ref: "#4889"
        reason: "`<mod>` is negative"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#4889"
        reason: "both are negative"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```
