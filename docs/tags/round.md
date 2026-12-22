# `<round>`

What a `<round>` makes: its value rounded, to a whole number, to `numDecimals` places, or to
`numDigits` significant digits. This is a tag spec ([README](README.md)): each statement has an id
from what it says, and under it the cases that check it, run on the JavaScript core and the cells
core.

What it shares with the other operators on one value is the principles': given a list, it rounds
each entry (LISTS-1.9); a blank gives a blank (VALUES-2.3); an attribute read from a value follows
it (ATTRIBUTES-1.2), and one that isn't a whole number is rounded to the nearest one
(ATTRIBUTES-1.1).

## Rounding

### round.digits: a round rounds its value, half away from zero

**Statement.** A round rounds its value to a whole number; with `numDecimals`, to that many places
after the point (a negative number of places rounds to tens, hundreds, …); with `numDigits`, to that
many significant digits. A half is rounded away from zero (`2.5` is `3`, `-2.5` is `-3`), and the
rounding is of the value as written in decimal, so `1.005` to two places is `1.01`. It rounds the
value, not how its content is shown: a `<number displayDigits="1">` holding `3.14159` rounds as
`3.14159`. A math that isn't a number has each number in it rounded (`x+1.6` is `x + 2`).

```yaml case
name: to a whole number, to decimal places, or to significant digits
doenetML: <p><round>3.14159</round> <round numDecimals="2">3.14159</round> <round numDigits="3">31.4159</round> <round numDecimals="-1">314.159</round></p>
expect: { shows: "3 3.14 31.4 310" }
```

```yaml case
name: a half is rounded away from zero, as the decimal is written
doenetML: <p><round>2.5</round> <round>-2.5</round> <round numDecimals="1">0.05</round> <round numDecimals="2">1.005</round></p>
expect: { shows: "3 -3 0.1 1.01" }
```

```yaml case
name: the value is rounded, not how its content is shown
doenetML: <p><round numDecimals="2"><number displayDigits="1">3.14159</number></round> <round numDecimals="2"><math>pi</math></round></p>
expect: { shows: "3.14 3.14" }
```

```yaml case
name: a math that isn't a number has its numbers rounded
doenetML: <p><round>x+1.6</round></p>
expect: { shows: "x + 2" }
```

```yaml case
name: the rounding follows numDecimals read from a value
doenetML: <mathInput name="n" prefill="2"/><p><round numDecimals="$n">3.14159</round></p>
expect: { shows: "[2] 3.14" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] 3.142" }
```

## Diagnostics

### round.attributes: an empty, invalid or overspecified attribute

**Statement.** `numDecimals=""` (or `numDigits=""`) is read as not written, with a warning at the
attribute. A value that isn't a number (`numDecimals="x"`) is an error at the attribute, read as not
written, with an error box after the round (DIAGNOSTICS-2.8). One that isn't a whole number is
rounded to the nearest one (ATTRIBUTES-1.1): `numDecimals="1.5"` is two places. With both written,
`numDigits` decides and `numDecimals` is ignored, a warning at it (DIAGNOSTICS-2.8).

```yaml case
principle: DIAGNOSTICS-2.8
name: an empty numDecimals is read as not written, with a warning
doenetML: <p><round numDecimals="">3.14159</round></p>
expect:
    shows: "3"
    diagnostics:
        - { level: warning, marks: numDecimals="" }
expectedFailures:
    js:
        ref: "#4231"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "numDecimals=\"\""'
    cells:
        ref: "#4231"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "numDecimals=\"\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a numDecimals that isn't a number is an error at it, read as not written
doenetML: <p><round numDecimals="x">3.14159</round></p>
expect:
    shows: "3 ⟦⟧"
    diagnostics:
        - { level: error, marks: numDecimals="x" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "silent: no error and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numDecimals=\"x\""'
    cells:
        ref: "#3072"
        reason: "silent: no error and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numDecimals=\"x\""'
```

```yaml case
principle: ATTRIBUTES-1.1
name: a numDecimals that isn't a whole number is rounded to the nearest one
doenetML: <p><round numDecimals="1.5">3.14159</round></p>
expect: { shows: "3.14" }
expectedFailures:
    js:
        ref: "#4231"
        reason: "1.5 places is truncated to one: 3.1"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4231"
        reason: "1.5 places is truncated to one: 3.1"
        fails:
            - "after the load: shows"
```

```yaml case
# Pinning: which of numDecimals and numDigits decides is no principle's; both cores take numDigits.
principle: DIAGNOSTICS-2.8
name: with both written, numDigits decides, and numDecimals is a warning
doenetML: <p><round numDecimals="2" numDigits="2">31.4159</round></p>
expect:
    shows: "31"
    diagnostics:
        - { level: warning, marks: numDecimals="2" }
expectedFailures:
    js:
        ref: "#4231"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "numDecimals=\"2\""'
    cells:
        ref: "#4231"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "numDecimals=\"2\""'
```
