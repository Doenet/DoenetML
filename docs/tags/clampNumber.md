# `<clampNumber>`

What a `<clampNumber>` makes: its content's value, held between two bounds. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

What it shares with the other operators on one value is the principles': given a list, it applies
to each entry (LISTS-1.9); a change back through it writes the clamped value (INTERACTION-2.3).

## The value

### clampNumber.value: the value, or the nearer bound when it is outside them

**Statement.** A clampNumber is its content's value when it lies between `lowerValue` and
`upperValue`, and otherwise the nearer of them; the bounds are `0` and `1` when not written. An
infinite value is clamped like any other, to a bound. A value with no numerical value is `NaN`.
The result is a number, so `isNumber` is `true`, except for `NaN` (math.number).

```yaml case
name: with the bounds 0 and 1
doenetML: <p><clampNumber name="d">55.3</clampNumber> <clampNumber>-55.3</clampNumber> <clampNumber>0.3</clampNumber></p>
expect:
    shows: "1 0 0.3"
    references:
        - { ref: $d.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a clampNumber has no isNumber"
        fails:
            - "after the load: $d.isNumber is"
```

```yaml case
principle: REFERENCES-2.4
name: with bounds written, of a number, a math, an expression and an infinity, and an extend
doenetML: |
    <setup><number name="a">4</number></setup>
    <p><clampNumber name="c1" lowerValue="10" upperValue="40">55.3</clampNumber>|<clampNumber lowerValue="10" upperValue="40">-55.3</clampNumber>|<clampNumber name="c3" lowerValue="10" upperValue="40">12</clampNumber>|<clampNumber name="c4" lowerValue="10" upperValue="40"><math>55.3</math></clampNumber>|<clampNumber name="c5" lowerValue="10" upperValue="40"><number>-55.3</number></clampNumber>|<clampNumber lowerValue="10" upperValue="40"><number>12</number></clampNumber>|<clampNumber lowerValue="10" upperValue="40">12$a</clampNumber>|<clampNumber lowerValue="10" upperValue="40">-12$a</clampNumber>|<clampNumber name="c9" lowerValue="10" upperValue="40">3$a</clampNumber>|<clampNumber lowerValue="10" upperValue="40">Infinity</clampNumber>|<clampNumber lowerValue="10" upperValue="40">-Infinity</clampNumber>|<clampNumber name="e1" extend="$c1"/>|<clampNumber extend="$c3"/>|<clampNumber name="e9" extend="$c9"/></p>
expect:
    shows: "40|10|12|40|10|12|40|10|12|40|10|40|12|12"
    references:
        - { ref: $c1.isNumber, value: true }
        - { ref: $c9.isNumber, value: true }
        - { ref: $c4.isNumber, value: true }
        - { ref: $c5.isNumber, value: true }
        - { ref: $e1.isNumber, value: true }
        - { ref: $e9.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a clampNumber has no isNumber"
        fails:
            - "after the load: $c1.isNumber is"
            - "after the load: $c9.isNumber is"
            - "after the load: $c4.isNumber is"
            - "after the load: $c5.isNumber is"
            - "after the load: $e1.isNumber is"
            - "after the load: $e9.isNumber is"
```

```yaml case
name: a value with no numerical value is NaN
doenetML: <p><clampNumber name="x1" lowerValue="10" upperValue="40">x+y</clampNumber> <clampNumber name="x2" lowerValue="10" upperValue="40"><math>x+y</math></clampNumber></p>
expect:
    shows: "NaN NaN"
    references:
        - { ref: $x1.isNumber, value: false }
        - { ref: $x2.isNumber, value: false }
expectedFailures:
    cells:
        ref: "#3645, #2987"
        reason: "NaN is shown \\mathrm{NaN}, and a clampNumber has no isNumber"
        fails:
            - "after the load: shows"
            - "after the load: $x1.isNumber is"
            - "after the load: $x2.isNumber is"
```
