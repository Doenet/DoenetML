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
    <p><round name="r1">55.3252326</round> <round name="r2" numDecimals="1">55.3252326</round> <round name="r3" numDigits="3">55.3252326</round> <round name="r4" numDecimals="3">0.5555</round> <round name="r5" numDigits="5">0.555555</round> <round name="r6">0.5</round></p>
    <p><round name="r7">log(31)</round> <round name="r" numDecimals="2">log(31)</round> <round name="r8" numDigits="4">log(31)</round> <round name="r9" numDigits="3">log(31) exp(3) <number>sin(2)</number></round> <round name="r10" numDecimals="-6"><math>exp(20) pi</math></round> <round name="t" numDecimals="3">1/3</round> <round name="u" numDigits="4">2/7</round> <round name="r11" numDigits="3"><math>sin(55.3252326 x)</math></round> <round name="er" extend="$r"/> <round name="e1" extend="$r1"/> <round name="e9" extend="$r9"/></p>
expect:
    shows: "55 55.3 55.3 0.556 0.55556 1 3 3.43 3.434 62.7 1524000000 0.333 0.2857 \\sin(55.3 x) 3.43 55 62.7"
    references:
        - { ref: $r1, value: 55 }
        - { ref: $r2, value: 55.3 }
        - { ref: $r3, value: 55.3 }
        - { ref: $r4, value: 0.556 }
        - { ref: $r5, value: 0.55556 }
        - { ref: $r6, value: 1 }
        - { ref: $r7, value: 3 }
        - { ref: $r, value: 3.43 }
        - { ref: $r8, value: 3.434 }
        - { ref: $r9, value: 62.7 }
        - { ref: $r10, value: 1524000000 }
        - { ref: $t, value: 0.333 }
        - { ref: $u, value: 0.2857 }
        - { ref: $r11, value: "sin(55.3 x)" }
        - { ref: $r11.value, value: "sin(55.3 x)" }
        - { ref: $er, value: 3.43 }
        - { ref: $e1, value: 55 }
        - { ref: $e9, value: 62.7 }
expectedFailures:
    cells:
        ref: "#4677"
        reason: "a round whose value is an expression reads NaN through a reference to it"
        fails:
            - "after the load: $r11 is"
```

```yaml case
principle: REFERENCES-2.4
name: a round of a math or a number shown with fewer digits rounds the full value, and a math that extends it keeps that value
doenetML: |
    <p><round name="a" numDigits="6"><math displayDigits="1">55.3252326</math></round> <round name="b" numDecimals="6"><number displayDecimals="1">55.3252326</number></round> <round name="c" numDigits="6"><number>55.3252326</number></round> <round name="d" numDecimals="6"><math>55.3252326</math></round></p>
    <p><round name="e" numDigits="6"><number displayDecimals="1">55.3252326</number></round> <round name="f" numDecimals="6"><math displayDigits="1">55.3252326</math></round> <round name="g" numDigits="6"><math>55.3252326</math></round> <round name="h" numDecimals="6"><number>55.3252326</number></round></p>
    <setup><math name="ea" extend="$a"/><math name="eb" extend="$b"/><math name="va" extend="$a.value"/><math name="vb" extend="$b.value"/><math name="ee" extend="$e"/><math name="ef" extend="$f"/><math name="ve" extend="$e.value"/><math name="vf" extend="$f.value"/></setup>
expect:
    shows: "55.3252 55.325233 55.3252 55.325233 55.3252 55.325233 55.3252 55.325233"
    references:
        - { ref: $a, value: 55.3252 }
        - { ref: $b, value: 55.325233 }
        - { ref: $c, value: 55.3252 }
        - { ref: $d, value: 55.325233 }
        - { ref: $e, value: 55.3252 }
        - { ref: $f, value: 55.325233 }
        - { ref: $g, value: 55.3252 }
        - { ref: $h, value: 55.325233 }
        - { ref: $ea, value: 55.3252 }
        - { ref: $eb, value: 55.325233 }
        - { ref: $va, value: 55.3252 }
        - { ref: $vb, value: 55.325233 }
        - { ref: $ee, value: 55.3252 }
        - { ref: $ef, value: 55.325233 }
        - { ref: $ve, value: 55.3252 }
        - { ref: $vf, value: 55.325233 }
```

### round.shows-digits: a round shows the digits it rounds to

**Statement.** A round shows the digits it rounds to: with `numDecimals="10"`, each of the ten
places, and with `numDigits="8"`, each of the eight significant digits (it adds no zeros at the end,
so `2` to three places shows `2`). Written on the round, `displayDigits` or `displayDecimals`
decides what it shows instead; its value is still the one it rounds to. The digits it rounds to are
what the round brings with it: in a list, a display setting written on the list decides over them,
and with none written there the round shows its own (LISTS-1.5); one written on a container around
the round, such as a section, replaces only the usual default, so it leaves them alone
(INHERITANCE-1.8).

```yaml case
name: a round with numDecimals shows each place it rounds to
doenetML: <p><round numDecimals="10">1/7</round> <round numDecimals="5">2/3</round> <round numDecimals="10">-3/7</round> <round numDecimals="3">2</round></p>
expect: { shows: "0.1428571429 0.66667 -0.4285714286 2" }
```

```yaml case
name: a round with numDigits shows each significant digit it rounds to
doenetML: <p><round numDigits="8">1/7</round> <round numDigits="6">200/3</round> <round numDigits="7">22/7</round></p>
expect: { shows: "0.14285714 66.6667 3.142857" }
```

```yaml case
name: displayDigits written on a round decides what it shows, not its value
doenetML: <p name="p"><round name="a" numDecimals="10" displayDigits="3">1/7</round> <round numDecimals="10" displayDigits="3">-3/7</round></p><p name="v"><number>10000000000 $a</number></p>
expect: { showsOf: [{ name: p, shows: "0.143 -0.429" }, { name: v, shows: "1428571429" }] }
expectedFailures:
    cells:
        ref: "#4648"
        reason: "displayDigits on a round is ignored: it shows every digit it rounds to"
        fails:
            - "after the load: p shows"
```

```yaml case
name: displayDecimals written on a round decides what it shows, not its value
doenetML: <p><round name="a" numDigits="4" displayDecimals="2">1/7</round> <round numDecimals="10" displayDecimals="4">-3/7</round></p>
expect: { shows: "0.14 -0.4286", references: [{ ref: "$a", value: 0.1429 }] }
expectedFailures:
    cells:
        ref: "#4648"
        reason: "displayDecimals on a round is ignored: it shows every digit it rounds to"
        fails:
            - "after the load: shows"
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
