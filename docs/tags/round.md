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

```yaml case
name: numbers, an expression with a numerical value, an exact fraction and a product are rounded by value, and an extend keeps the rounding
doenetML: |
    <p><round>55.3252326</round> <round numDecimals="1">55.3252326</round> <round numDigits="3">55.3252326</round> <round numDecimals="3">0.5555</round> <round numDigits="5">0.555555</round> <round>0.5</round></p>
    <p><round>log(31)</round> <round name="r" numDecimals="2">log(31)</round> <round numDigits="4">log(31)</round> <round numDigits="3">log(31) exp(3) <number>sin(2)</number></round> <round numDecimals="-6"><math>exp(20) pi</math></round> <round name="t" numDecimals="3">1/3</round> <round name="u" numDigits="4">2/7</round> <round numDigits="3"><math>sin(55.3252326 x)</math></round> <round extend="$r"/></p>
expect:
    shows: "55 55.3 55.3 0.556 0.55556 1 3 3.43 3.434 62.7 1524000000 0.333 0.2857 \\sin(55.3 x) 3.43"
    references:
        - { ref: $r, value: 3.43 }
        - { ref: $t, value: 0.333 }
        - { ref: $u, value: 0.2857 }
```

```yaml case
principle: REFERENCES-2.4
name: a round of a math or a number shown with fewer digits rounds the full value, and a math that extends it keeps that value
doenetML: |
    <p><round name="a" numDigits="6"><math displayDigits="1">55.3252326</math></round> <round name="b" numDecimals="6"><number displayDecimals="1">55.3252326</number></round> <round name="c" numDigits="6"><number>55.3252326</number></round> <round name="d" numDecimals="6"><math>55.3252326</math></round></p>
    <setup><math name="ea" extend="$a"/><math name="eb" extend="$b"/><math name="va" extend="$a.value"/><math name="vb" extend="$b.value"/></setup>
expect:
    shows: "55.3252 55.325233 55.3252 55.325233"
    references:
        - { ref: $a, value: 55.3252 }
        - { ref: $b, value: 55.325233 }
        - { ref: $c, value: 55.3252 }
        - { ref: $d, value: 55.325233 }
        - { ref: $ea, value: 55.3252 }
        - { ref: $eb, value: 55.325233 }
        - { ref: $va, value: 55.3252 }
        - { ref: $vb, value: 55.325233 }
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
