# `<wrapNumberPeriodic>`

What a `<wrapNumberPeriodic>` makes: its content's value, wrapped into an interval as a periodic
value. This is a tag spec ([README](README.md)): each statement has an id from what it says, and
under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with the other operators on one value is the principles': given a list, it applies
to each entry (LISTS-1.9); a change back through it writes the wrapped value (INTERACTION-2.3).

## The value

### wrapNumberPeriodic.value: the value moved by whole periods to lie from the lower bound up to the upper

**Statement.** A wrapNumberPeriodic is its content's value moved by a whole number of periods,
the distance from `lowerValue` to `upperValue`, so that it lies from `lowerValue`, included, up to
`upperValue`, not included; the bounds are `0` and `1` when not written. A value with no numerical
value is `NaN`.
The result is a number, so `isNumber` is `true`, except for `NaN` (math.number), and it is shown
as a number is (number.display): `55.3` shows `0.3`.

```yaml case
name: with the bounds 0 and 1
doenetML: <p><wrapNumberPeriodic name="d">55.25</wrapNumberPeriodic> <wrapNumberPeriodic>-55.25</wrapNumberPeriodic> <wrapNumberPeriodic>0.25</wrapNumberPeriodic></p>
expect:
    shows: "0.25 0.75 0.25"
    references:
        - { ref: $d, value: 0.25 }
        - { ref: $d.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a wrapNumberPeriodic has no isNumber"
        fails:
            - "after the load: $d.isNumber is"
```

```yaml case
principle: number.display
name: shown as a number is, with the default rounding
doenetML: <p><wrapNumberPeriodic>55.3</wrapNumberPeriodic> <wrapNumberPeriodic lowerValue="10" upperValue="40">55.3</wrapNumberPeriodic></p>
expect: { shows: "0.3 25.3" }
expectedFailures:
    cells:
        ref: "#4233"
        reason: "the result shows every digit"
        fails:
            - "after the load: shows"
```

```yaml case
principle: REFERENCES-2.4
name: with bounds written, of a number, a math and an expression, the upper bound itself, and an extend
doenetML: |
    <setup><number name="a">4</number></setup>
    <p><wrapNumberPeriodic name="w1" lowerValue="10" upperValue="40">55.5</wrapNumberPeriodic>|<wrapNumberPeriodic lowerValue="10" upperValue="40">-55.5</wrapNumberPeriodic>|<wrapNumberPeriodic name="w3" lowerValue="10" upperValue="40">12</wrapNumberPeriodic>|<wrapNumberPeriodic name="w4" lowerValue="10" upperValue="40"><math>55.5</math></wrapNumberPeriodic>|<wrapNumberPeriodic name="w5" lowerValue="10" upperValue="40"><number>-55.5</number></wrapNumberPeriodic>|<wrapNumberPeriodic lowerValue="10" upperValue="40"><number>12</number></wrapNumberPeriodic>|<wrapNumberPeriodic lowerValue="10" upperValue="40">12$a</wrapNumberPeriodic>|<wrapNumberPeriodic lowerValue="10" upperValue="40">-12$a</wrapNumberPeriodic>|<wrapNumberPeriodic name="w9" lowerValue="10" upperValue="40">3$a</wrapNumberPeriodic>|<wrapNumberPeriodic lowerValue="10" upperValue="40">40</wrapNumberPeriodic>|<wrapNumberPeriodic name="e1" extend="$w1"/>|<wrapNumberPeriodic extend="$w3"/>|<wrapNumberPeriodic name="e9" extend="$w9"/></p>
expect:
    shows: "25.5|34.5|12|25.5|34.5|12|18|12|12|10|25.5|12|12"
    references:
        - { ref: $w1, value: 25.5 }
        - { ref: $w4, value: 25.5 }
        - { ref: $w5, value: 34.5 }
        - { ref: $w9, value: 12 }
        - { ref: $e1, value: 25.5 }
        - { ref: $w1.isNumber, value: true }
        - { ref: $w9.isNumber, value: true }
        - { ref: $w4.isNumber, value: true }
        - { ref: $w5.isNumber, value: true }
        - { ref: $e1.isNumber, value: true }
        - { ref: $e9.isNumber, value: true }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a wrapNumberPeriodic has no isNumber"
        fails:
            - "after the load: $w1.isNumber is"
            - "after the load: $w9.isNumber is"
            - "after the load: $w4.isNumber is"
            - "after the load: $w5.isNumber is"
            - "after the load: $e1.isNumber is"
            - "after the load: $e9.isNumber is"
```

```yaml case
name: a value with no numerical value is NaN
doenetML: <p><wrapNumberPeriodic name="x1" lowerValue="10" upperValue="40">x+y</wrapNumberPeriodic> <wrapNumberPeriodic name="x2" lowerValue="10" upperValue="40"><math>x+y</math></wrapNumberPeriodic></p>
expect:
    shows: "NaN NaN"
    references:
        - { ref: $x1.isNumber, value: false }
        - { ref: $x2.isNumber, value: false }
expectedFailures:
    cells:
        ref: "#3645, #2987"
        reason: "NaN is shown \\mathrm{NaN}, and a wrapNumberPeriodic has no isNumber"
        fails:
            - "after the load: shows"
            - "after the load: $x1.isNumber is"
            - "after the load: $x2.isNumber is"
```
