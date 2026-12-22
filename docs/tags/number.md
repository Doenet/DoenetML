# `<number>`

What a `<number>` does: how its content becomes one number, how it is shown, what its properties
are, what `valueOnNaN` and `convertBoolean` do, and what an `<integer>`, a number rounded to a whole
number, adds. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`number.display`, and under it the cases that check it, run on the JavaScript core and the cells
core. A `<number>` reads its content as a `<math>` does (VALUES-2.8), so much of what it does is
stated by the [`<math>` spec](math.md) and named here, not restated. What every value shares is
stated by the principles, and checked there, with numbers among their cases; a statement here
names the principle:

- a number is one value, and several values are a `<list>`; a comma outside brackets is an error
  (LISTS-1.7);
- its content is read as a math reads it, with no other number spellings (VALUES-2.8), and what is
  written inside it is part of its value (VALUES-1.5);
- a reference read in its content acts as its value written there (VALUES-1.1); a reference to one
  thing that isn't there is a blank, `＿` (VALUES-1.2), and a number computed from a blank is a
  blank, while `NaN` is kept for a computation on present values that has none (VALUES-2.3);
- `valueOnBlank` and `isblank()` (VALUES-2.5);
- a boolean in a number is a type mix, unless `convertBoolean` counts it as `1` or `0` (VALUES-1.4);
- display settings travel with the value and pass down from containers (INHERITANCE-1.8,
  VALUES-2.1), and a number whose whole content is one value takes its display settings (VALUES-2.1);
  either spelling of a rounding setting written on an extend replaces both of the source's
  (REFERENCES-2.5);
- a property is a new value (PROPERTIES-1.1), and a copy of a property holds its value
  (COPIES-1.5);
- an input bound to a number shows it and changes it (INTERACTION-1.1), back through a formula
  (INTERACTION-1.3), or snaps back (INTERACTION-2.2); a number refuses an entry that isn't a number,
  and an integer takes a number that isn't an integer rounded, from an input (INTERACTION-1.1) or
  an `<updateValue>` (ACTIONS-1.3);
- a number in a graph is placed at its anchor as a math is (math.anchor).

What a number is beyond the clear cases (complex values, infinities, exact rationals, and which
tests such as `isNumber` a number has) is open (#3501): no statement here says what
`<number>sqrt(-4)</number>`, `<number>1/0</number>` or `<number>re(2-4i)</number>` is.

A result reads as the principle cases do: `shows` is what the document shows, and a reference
check is a reference's exact `value`, a number at full precision. What the display settings do is
checked by what is shown, and a value by a reference.

## The value

### number.content: a number is its content evaluated, at full precision

**Statement.** The content of a `<number>` is read as one mathematical expression, as a `<math>`
reads it (VALUES-2.8, math.content, math.notation), and evaluated: its value is the number the
expression is, at full precision, so `<number>1+1</number>` is 2, `<number>2 3</number>` is 6 and
`<number>log(0.5/0.3)</number>` is ln(5/3) to every digit. A `<math>` or a `<number>` written inside
it is an operand (VALUES-1.5): `<number><math>5+<math>3</math></math></number>` is 8. A `<group>` in
it is read as its content (REFERENCES-1.3). An expression
with no number, such as `x+1` or a relation `x>y`, is `NaN` (VALUES-2.8), and so is a `<number>`
with no content, or only spaces (REFERENCES-1.1: `<number/>` is `NaN`). A missing operand, as in
`<number>8/</number>`, or an empty pair of brackets, as in `<number>2+()+5</number>` or
`<number>()</number>`, is a blank in the expression, as in a math (math.display-blanks), so the
number is a blank, `＿` (VALUES-2.3). Any blank written in a number's content in the DoenetML is a
warning at the number, since a number's value can't hold a blank (DIAGNOSTICS-2.2). This differs
from a `<math>`, which warns only at an operator with nothing on one side and takes empty brackets
as a blank written on purpose (math.display-blanks). A blank in a `<math>` written in the number's
content is written in its content too: `<number><math>2+()</math></number>` and
`<number><math>8/</math></number>` are each a blank and a warning at the number, while the inner
math follows the math rule, so `<math>8/</math>` also warns at the math and `<math>2+()</math>`
doesn't. When an input or an action writes to that math, its value can change (DIAGNOSTICS-2.2), so the
blank gives an info at the number instead: `<number><math name="m">2+()</math></number>` with
`<mathInput>$m</mathInput>` elsewhere. A blank typed by a reader into an input the
number reads gives no diagnostic: the reader's entry decided it. A `<number>` written inside a
`<math>` is one operand of it, its value (VALUES-1.5): `<math>x+<number>3</number></math>` is
`x + 3`. An extend of a number is the same number (REFERENCES-1.2).

```yaml case
name: a number is its content evaluated
doenetML: |
    <p><number name="a">1+1</number>|<number extend="$a"/>|<number name="p">2 3</number>|<number name="l">log(0.5/0.3)</number>|<math name="lm">$l</math></p>
    <p><number name="x">x+1</number>|<number extend="$x"/>|<number>x>y</number>|<number>3<math>x+1</math></number></p>
expect:
    shows: "2|2|6|0.511|0.511 NaN|NaN|NaN|NaN"
    references:
        - { ref: $a, value: 2 }
        - { ref: $p, value: 6 }
        - { ref: $l, value: 0.5108256237659907 }
        - { ref: $lm, value: 0.5108256237659907 }
```

```yaml case
name: a math or a number written inside a number is an operand, and a number inside a math is its value
doenetML: |
    <p><number name="n"><math>5+<math>3</math></math></number>|<number name="k"><number>2</number>^<math>3</math>-1</number>|<math name="m">x+<number>3</number></math></p>
expect:
    shows: "8|7|x + 3"
    references:
        - { ref: $n, value: 8 }
        - { ref: $k, value: 7 }
        - { ref: $m, value: x+3 }
```

```yaml case
name: a number with no content is NaN
doenetML: <p><number/>|<number></number>|<number> </number></p>
expect: { shows: "NaN|NaN|NaN" }
```

```yaml case
name: a missing operand written in a number is a blank and a warning
doenetML: <p><number>8/</number>|<number>8/2</number></p>
expect:
    shows: "＿|4"
    diagnostics:
        - { level: warning, marks: <number>8/</number>, code: cells-bad-math }
expectedFailures:
    js:
        ref: "#3509"
        reason: "NaN (#3210), with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<number>8/</number>"'
```

```yaml case
name: empty brackets written in a number are a blank and a warning
doenetML: <p><number>2+()+5</number>|<number>()</number>|<number>2+5</number></p>
expect:
    shows: "＿|＿|7"
    diagnostics:
        - { level: warning, marks: <number>2+()+5</number>, code: cells-bad-math }
        - { level: warning, marks: <number>()</number>, code: cells-bad-math }
expectedFailures:
    js:
        ref: "#3509"
        reason: "NaN (#3210), with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<number>2+()+5</number>"'
            - 'after the load: no warning at "<number>()</number>"'
```

```yaml case
name: a blank in a math written in a number is a warning at the number
doenetML: <p><number><math>2+()</math></number>|<number><math>8/</math></number>|<number><math>2+5</math></number></p>
expect:
    shows: "＿|＿|7"
    diagnostics:
        - { level: warning, marks: "<number><math>2+()</math></number>" }
        - { level: warning, marks: "<number><math>8/</math></number>" }
        - { level: warning, marks: <math>8/</math> }
expectedFailures:
    js:
        ref: "#3509"
        reason: "NaN (#3210), with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<number><math>2+()</math></number>"'
            - 'after the load: no warning at "<number><math>8/</math></number>"'
            - 'after the load: no warning at "<math>8/</math>"'
```

```yaml case
name: a blank in a math written in a number that an input writes to is an info at the number
doenetML: <p><number><math name="m">2+()</math></number>|<number><math>2+()</math></number></p><mathInput name="mi">$m</mathInput>
expect:
    shows: "＿|＿ [2 + ＿]"
    diagnostics:
        - { level: info, marks: "<number><math name=\"m\">2+()</math></number>" }
        - { level: warning, marks: "<number><math>2+()</math></number>" }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect:
          shows: "3|＿ [3]"
          diagnostics:
              - { level: warning, marks: "<number><math>2+()</math></number>" }
expectedFailures:
    js:
        ref: "#3509"
        reason: "NaN (#3210), with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<number><math name=\"m\">2+()</math></number>"'
            - 'after the load: no warning at "<number><math>2+()</math></number>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no warning at "<number><math>2+()</math></number>"'
    cells:
        ref: "#3949 (decided 2026-12-21; ADR 0013)"
        reason: "the info is decided at compile and stays after the value changes; the case expects it to go"
        fails:
            - 'after step 1 (typeMath): unexpected info cells-number-of-blank at "<number><math name=\"m\">2+()</math></number>'
```

```yaml case
name: a missing operand typed into an input a number reads is a blank, with no diagnostic
doenetML: <mathInput name="mi" prefill="4"/><p name="p"><number>$mi</number>|<number>$mi+1</number></p>
expect: { shows: "[4] 4|5" }
steps:
    - do: typeMath
      name: mi
      value: "8/"
      expect:
          showsOf:
              - { name: p, shows: "＿|＿" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a number computed from a missing operand is NaN"
        fails:
            - "after step 1 (typeMath): p shows"
```

### number.odd-roots: a negative number to a power with an odd denominator is the real root

**Statement.** A negative number raised to a fraction whose denominator is odd is the real root:
`(-8)^(1/3)` is -2, `(-27)^(-2/3)` is 1/9 and `(-32)^(3/5)` is -8, as it is for a positive base
(`8^(1/3)` is 2). What an even root of a negative number is, a complex number or `NaN`, is open
(#3501).

```yaml case
name: an odd root of a negative number is real
doenetML: |
    <p><number name="a">(-8)^(1/3)</number>|<number name="b">(-27)^(-2/3)</number>|<number name="c">(-32)^(3/5)</number>|<number name="d">8^(1/3)</number>|<number name="e">27^(-2/3)</number>|<number name="f">32^(3/5)</number></p>
expect:
    shows: "-2|0.111|-8|2|0.111|8"
    references:
        - { ref: $a, value: -2 }
        - { ref: $b, value: 0.1111111111111111 }
        - { ref: $c, value: -8 }
        - { ref: $d, value: 2 }
        - { ref: $e, value: 0.1111111111111111 }
        - { ref: $f, value: 8 }
```

## How it is shown

### number.display: a number is shown as text, rounded as a math's numbers are

**Statement.** A number is shown as text, with its value rounded as a math's numbers are, by the
same settings meaning the same: by default to 3 significant digits or 2 decimals, whichever keeps
more digits, or by `displayDigits` and `displayDecimals`, a negative `displayDecimals` rounding to
tens, hundreds and so on, and a setting that isn't a number giving the default rounding with a
warning (math.rounding); `padZeros` (math.pad-zeros); `displaySmallAsZero` (math.small-as-zero);
and scientific notation for a size of `10^{21}` or more, or less than `10^{-6}`, unless
`avoidScientificNotation` (math.scientific-display). A number in scientific notation is written in
text notation, `5.02 * 10^(-15)`. Its value keeps every digit. The settings may follow a value.

```yaml case
name: a number is rounded for display, and its value isn't
doenetML: |
    <p><number name="a">234234823.34235235324</number>|<number>5.4285023408250342</number>|<number>1/3</number>|<number displayDigits="5">621802.3520303639164826281</number>|<number displayDecimals="5">621802.3520303639164826281</number>|<number displayDigits="5" displayDecimals="1">31.3835205397397634</number>|<number displayDecimals="-3">35203423.02</number>|<number displayDigits="5" displayDecimals="3">234234823.34235235324</number></p>
    <p><number displayDigits="5" padZeros>62.1</number>|<number padZeros>62.1</number>|<number displayDecimals="3" padZeros>22</number>|<number displayDigits="5" padZeros>162.1*10^(-3)</number></p>
expect:
    shows: "234234823.34|5.43|0.333|621800|621802.35203|31.384|35203000|234234823.342 62.100|62.10|22.000|0.16210"
    references:
        - { ref: $a, value: 234234823.34235235 }
```

```yaml case
name: a small number is shown as 0 or in scientific notation, written as text
doenetML: |
    <p><number name="s">0.000000000000005023481340324</number>|<number displaySmallAsZero="false">0.000000000000005023481340324</number>|<number displaySmallAsZero="false" displayDigits="5">0.000000000000005023481340324</number>|<number displaySmallAsZero="false" displayDigits="4" padZeros>0.000000000000005</number></p>
    <p><number>0.000001</number>|<number>0.0000001</number>|<number>7/10^12</number>|<number avoidScientificNotation>7/10^12</number>|<number>10^20</number>|<number>2*10^21</number>|<number avoidScientificNotation>2*10^21</number></p>
expect:
    shows: "0|5.02 * 10^(-15)|5.0235 * 10^(-15)|5.000 * 10^(-15) 0.000001|1 * 10^(-7)|7 * 10^(-12)|0.000000000007|100000000000000000000|2 * 10^21|2000000000000000000000"
    references:
        - { ref: $s, value: 0.000000000000005023481340324 }
```

```yaml case
name: displaySmallAsZero gives the size below which a number is shown as 0
doenetML: |
    <p><number>10.1^(-21)</number>|<number displaySmallAsZero="false">10.1^(-21)</number>|<number displaySmallAsZero="10^(-20)">10.1^(-19)</number>|<number displaySmallAsZero="10.1^(-20)">10.1^(-21)</number>|<number displaySmallAsZero="0.00001">0.000002</number></p>
expect: { shows: "0|8.11 * 10^(-22)|8.28 * 10^(-20)|0|0" }
```

```yaml case
name: the display settings may follow a value
doenetML: |
    <number name="n">35203423.02352343201</number>
    <mathInput name="d" prefill="3"/>
    <mathInput name="e" prefill="3"/>
    <p><number extend="$n" displayDigits="$d" displayDecimals="$e"/></p>
expect: { shows: "35203423.02 [3] [3] 35203423.024" }
steps:
    - do: typeMath
      name: e
      value: "-10"
      expect: { shows: "35203423.02 [3] [-10] 35200000" }
    - do: typeMath
      name: d
      value: "12"
      expect: { shows: "35203423.02 [12] [-10] 35203423.0235" }
    - do: typeMath
      name: d
      value: "1"
      expect: { shows: "35203423.02 [1] [-10] 40000000" }
    - do: typeMath
      name: e
      value: "-3"
      expect: { shows: "35203423.02 [1] [-3] 35203000" }
```

```yaml case
name: a setting that isn't a number, with no other, rounds by default with a warning
doenetML: |
    <number name="n">35203423.02352343201</number>
    <mathInput name="d" prefill="x"/>
    <p><number extend="$n" displayDigits="$d"/></p>
expect:
    shows: "35203423.02 [x] 35203423.02"
    diagnostics:
        - { level: warning, marks: displayDigits="$d" }
steps:
    - do: typeMath
      name: d
      value: "2"
      expect: { shows: "35203423.02 [2] 35000000" }
expectedFailures:
    js:
        ref: "#3494"
        reason: "every digit is shown, 35203423.023523435, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "displayDigits=\"$d\""'
    cells:
        ref: "#3494"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "displayDigits=\"$d\""'
```

```yaml case
name: displayDecimals rounds a tiny number to 0, padded or not, with displaySmallAsZero off too
principle: math.pad-zeros
doenetML: <p><number displaySmallAsZero="false" displayDecimals="3">0.000000000000005</number>|<number displaySmallAsZero="false" displayDecimals="3" padZeros>0.000000000000005</number>|<number displayDigits="4" padZeros>0.000000000000005</number>|<number displaySmallAsZero="false">0.000000000000005</number></p>
expect: { shows: "0|0.000|0.000|5 * 10^(-15)" }
```

```yaml case
name: a number's settings that come from the math written in it pass to its value, and its own win
principle: [VALUES-2.1, INHERITANCE-1.8]
doenetML: <p><number name="a"><math displayDecimals="4">8.5203845251</math></number>|<number extend="$a.value"/>|<number displayDigits="8"><math displayDecimals="4">8.5203845251</math></number></p>
expect: { shows: "8.5204|8.5204|8.5203845" }
expectedFailures:
    cells:
        ref: "#3478"
        reason: "displayDecimals written on the math inside doesn't reach the number"
        fails:
            - "after the load: shows"
```

```yaml case
name: avoidScientificNotation is turned off on an extend of a number
principle: REFERENCES-1.5
doenetML: <p><number name="n" avoidScientificNotation>7/10^12</number>|<number extend="$n"/>|<number extend="$n" avoidScientificNotation="false"/></p>
expect: { shows: "0.000000000007|0.000000000007|7 * 10^(-12)" }
```

### number.render-as-math: `renderAsMath` typesets a number as a math

**Statement.** A number is shown as text unless `renderAsMath` is written: then it is typeset as a
math is, with the same digits. `$n.renderAsMath` is whether it is (PROPERTIES-2.1), `false` by
default. How the number is typeset isn't checked yet (a format feature, `how a value is typeset`):
`shows` reads the same digits either way.

```yaml case
name: renderAsMath is a property
doenetML: <p><number name="a" renderAsMath>pi</number>|<number name="b">pi</number></p>
expect:
    shows: "3.14|3.14"
    references:
        - { ref: $a.renderAsMath, value: true }
        - { ref: $b.renderAsMath, value: false }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "renderAsMath is an unsupported attribute, and a number has no renderAsMath property"
        fails:
            - "after the load: shows"
            - "after the load: $a.renderAsMath is"
            - "after the load: $b.renderAsMath is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<number name=\"a\" renderAsMath'
```

## Properties

### number.properties: `value`, `text`, `latex` and `math`

**Statement.** `$n.value` is the number at full precision. `$n.text` is the text the number is
shown with, its display settings applied (`5.02 * 10^(-15)`, `2.500`, `NaN`), and `$n.latex` the
same in LaTeX (`5.02 \cdot 10^{-15}`). `$n.math` is a math of its value that keeps its display
settings (PROPERTIES-1.1), shown typeset (`5.02 10^{-15}`).

```yaml case
name: the value, text, latex and math of a number
doenetML: |
    <number name="n" displaySmallAsZero="false">0.0000000000000050234</number>
    <number name="m" padZeros displayDecimals="3">2.5</number>
    <number name="z">x</number>
    <p><text extend="$n.text"/>|<math extend="$n.math"/>|$n.latex|<text extend="$m.text"/>|<math extend="$m.math"/>|<number extend="$m.value"/>|$m.latex</p>
expect:
    shows: '5.02 * 10^(-15) 2.500 NaN 5.02 * 10^(-15)|5.02 10^{-15}|5.02 \cdot 10^{-15}|2.500|2.500|2.500|2.500'
    references:
        - { ref: $n.value, value: 0.0000000000000050234 }
        - { ref: $n.text, value: "5.02 * 10^(-15)" }
        - { ref: $n.math, value: 0.0000000000000050234 }
        - { ref: $m.text, value: "2.500" }
        - { ref: $z.text, value: "NaN" }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a number has no text, latex or math property"
        fails:
            - "after the load: shows"
            - "after the load: $n.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$n.latex"'
            - "after the load: $n.math is"
            - "after the load: $m.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$m.latex"'
            - "after the load: $z.text is"
            - 'after the load: unexpected error cells-unknown-prop at "$n.text"'
            - 'after the load: unexpected error cells-unknown-prop at "$n.math"'
            - 'after the load: unexpected error cells-unknown-prop at "$m.text"'
            - 'after the load: unexpected error cells-unknown-prop at "$m.math"'
```

## When it has no number

### number.value-on-nan: `valueOnNaN` replaces a value that isn't a number

**Statement.** `valueOnNaN` is the value a number takes, read as a number, in place of any value
that isn't a number: a `NaN` from an expression with no number (`x`, `0/0`, `x>y`) and a blank
alike, so a number computed from an empty input is that value (VALUES-2.3), and so is one with a
missing operand, `<number valueOnNaN="7">8/</number>` (number.content). With `valueOnBlank`
written too, a blank takes `valueOnBlank` and a `NaN` takes `valueOnNaN` (VALUES-2.5). The value it
takes is an ordinary number: it is shown, a number holding it reads it, and an input bound to it
shows it and changes the number (INTERACTION-1.1). A number written inside one has its own
`valueOnNaN`.

```yaml case
name: valueOnNaN replaces NaN and a blank; valueOnBlank takes the blank
doenetML: |
    <mathInput name="mi"/>
    <p><number name="a" valueOnNaN="3">$mi</number>|<number>$mi</number>|<number valueOnNaN="-9">x>y</number>|<number valueOnNaN="2">0/0</number>|<number valueOnNaN="2">5</number>|<number valueOnBlank="0" valueOnNaN="-1">$mi/$mi</number></p>
    <p><number valueOnNaN="3"><number>$mi</number></number>|<number><number valueOnNaN="4">$mi</number></number></p>
expect:
    shows: "[] 3|＿|-9|2|5|0 3|4"
    references:
        - { ref: $a, value: 3 }
steps:
    - do: typeMath
      name: mi
      value: "x"
      expect: { shows: "[x] 3|NaN|-9|2|5|-1 3|4" }
    - do: typeMath
      name: mi
      value: "0"
      expect: { shows: "[0] 0|0|-9|2|5|-1 0|0" }
    - do: typeMath
      name: mi
      value: "3/4"
      expect: { shows: "[3/4] 0.75|0.75|-9|2|5|1 0.75|0.75" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a number computed from a blank input is NaN"
        fails:
            - "after the load: shows"
    cells:
        ref: "#2987"
        reason: "valueOnNaN is an unsupported attribute"
        fails:
            - "after the load: shows"
            - "after the load: $a is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<number'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<number'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<number'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<number'
```

```yaml case
name: a number with a missing operand takes its valueOnNaN, with the warning
doenetML: <p><number valueOnNaN="7">8/</number>|<number valueOnNaN="7">8/2</number></p>
expect:
    shows: "7|4"
    diagnostics:
        - { level: warning, marks: <number valueOnNaN="7">8/</number>, code: cells-bad-math }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<number valueOnNaN=\"7\">8/</number>"'
    cells:
        ref: "#2987"
        reason: "valueOnNaN is an unsupported attribute: a blank"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"7\">8/</number>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"7\">8/2</number>"'
```

```yaml case
name: an input bound to a number showing its valueOnNaN changes it, and is refused what isn't a number
doenetML: <number name="n" valueOnNaN="5"/><mathInput name="mi">$n</mathInput>
expect: { shows: "5 [5]" }
steps:
    - do: typeMath
      name: mi
      value: "3/4"
      expect: { shows: "0.75 [0.75]" }
    - do: typeMath
      name: mi
      value: "x"
      expect: { shows: "0.75 [0.75]" }
expectedFailures:
    js:
        ref: "#3202"
        reason: "the entry isn't refused: the number is NaN, shown as its valueOnNaN"
        fails:
            - "after step 2 (typeMath): shows"
    cells:
        ref: "#2987"
        reason: "valueOnNaN is an unsupported attribute: NaN, and the input is empty"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<number name=\"n\"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<number name=\"n\"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<number name=\"n\"'
```

```yaml case
name: an entry reaches the empty number written inside a number
principle: INTERACTION-1.3
doenetML: <p name="p"><number name="n"><number/></number>|<number name="o" valueOnNaN="5"><number/></number>|<number name="i"><number valueOnNaN="5"/></number></p><mathInput name="mn">$n</mathInput><mathInput name="mo">$o</mathInput><mathInput name="mi">$i</mathInput>
expect: { showsOf: [{ name: p, shows: "NaN|5|5" }, { name: mn, shows: "[]" }, { name: mo, shows: "[5]" }, { name: mi, shows: "[5]" }] }
steps:
    - { do: typeMath, name: mn, value: "3/4", expect: { showsOf: [{ name: p, shows: "0.75|5|5" }, { name: mn, shows: "[0.75]" }] } }
    - { do: typeMath, name: mo, value: "3/4", expect: { showsOf: [{ name: p, shows: "0.75|0.75|5" }, { name: mo, shows: "[0.75]" }] } }
    - { do: typeMath, name: mi, value: "3/4", expect: { showsOf: [{ name: p, shows: "0.75|0.75|0.75" }, { name: mi, shows: "[0.75]" }] } }
expectedFailures:
    cells:
        ref: "#2987, #3821"
        reason: "valueOnNaN is an unsupported attribute, and an entry doesn't reach a number written inside"
        fails:
            - "after the load: p shows"
            - "after the load: mo shows"
            - "after the load: mi shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<number name=\"o\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"5\"/>"'
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): mn shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<number name=\"o\"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"5\"/>"'
            - "after step 2 (typeMath): p shows"
            - "after step 2 (typeMath): mo shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<number name=\"o\"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"5\"/>"'
            - "after step 3 (typeMath): p shows"
            - "after step 3 (typeMath): mi shows"
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<number name=\"o\"'
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"5\"/>"'
```

```yaml case
name: a counted boolean added to a letter is no number, replaced by valueOnNaN
principle: number.content
doenetML: <setup><boolean name="b">true</boolean></setup><p><number convertBoolean>$b+y</number>|<number convertBoolean valueOnNaN="9">$b+y</number></p>
expect: { shows: "NaN|9" }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "valueOnNaN is an unsupported attribute"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<number convertBoolean valueOnNaN=\"9\">$b+y</number>"'
```

### number.convert-boolean: a number that counts one boolean writes 1 or 0 back as true or false

**Statement.** A `<number convertBoolean>` whose whole content is one boolean is `1` or `0`
(VALUES-1.4), and an input bound to it changes the boolean: `1` makes it `true`, `0` makes it
`false`. Any other value is refused: the input snaps back, and nothing changes (INTERACTION-1.1). A
fixed one takes no change (INHERITANCE-1.1), and an input bound to it is a warning at the input, as
any binding that can never write is (INTERACTION-1.1). A formula with no boolean in it has nothing
for `convertBoolean` to count, so it runs backward as it does without it (INTERACTION-1.3):
`<number convertBoolean>$n0+3</number>` given `1000` makes `n0` 997.

```yaml case
name: an input bound to a number counting one boolean writes it back
doenetML: |
    <boolean name="b">true</boolean><number name="n" convertBoolean>$b</number><mathInput name="mi">$n</mathInput>
    <number name="f" convertBoolean fixed>$b</number><mathInput name="mif">$f</mathInput>
expect:
    shows: "true 1 [1] 1 [1]"
    diagnostics:
        - { level: warning, marks: '<mathInput name="mif">$f</mathInput>', quotes: ["$f"] }
steps:
    - do: typeMath
      name: mi
      value: "0"
      expect:
          shows: "false 0 [0] 0 [0]"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mif">$f</mathInput>', quotes: ["$f"] }
    - do: typeMath
      name: mi
      value: "1"
      expect:
          shows: "true 1 [1] 1 [1]"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mif">$f</mathInput>', quotes: ["$f"] }
    - do: typeMath
      name: mif
      value: "0"
      expect:
          shows: "true 1 [1] 1 [1]"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mif">$f</mathInput>', quotes: ["$f"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the input bound to the fixed number: it snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mif\">$f</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mif\">$f</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mif\">$f</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mif\">$f</mathInput>"'
```

```yaml case
name: a number counting one boolean refuses a value other than 1 or 0
doenetML: <boolean name="b">true</boolean><number name="n" convertBoolean>$b</number><mathInput name="mi">$n</mathInput><mathInput name="free"/>
expect: { shows: "true 1 [1] []" }
steps:
    - do: typeMath
      name: mi
      value: "0"
      expect: { shows: "false 0 [0] []" }
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "false 0 [0] []" }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
    - do: typeMath
      name: mi
      value: "1"
      expect: { shows: "true 1 [1] [1]" }
expectedFailures:
    cells:
        ref: "#3506"
        reason: "the number takes 5, and the boolean stays false"
        fails:
            - "after step 2 (typeMath): shows"
```

```yaml case
name: convertBoolean on a formula with no boolean leaves it running backward
doenetML: |
    <number name="n0">5</number><number name="n3" convertBoolean>$n0+3</number><mathInput name="mi">$n3</mathInput>
    <number name="m0">5</number><number name="m3">$m0+3</number><mathInput name="mk">$m3</mathInput>
expect: { shows: "5 8 [8] 5 8 [8]" }
steps:
    - do: typeMath
      name: mi
      value: "1000"
      expect: { shows: "997 1000 [1000] 5 8 [8]" }
    - do: typeMath
      name: mk
      value: "10"
      expect: { shows: "997 1000 [1000] 7 10 [10]" }
expectedFailures:
    js:
        ref: "#3506"
        reason: "the formula with convertBoolean doesn't run backward: the input snaps back to 8"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: convertBoolean of false is as if it weren't written
principle: VALUES-1.4
doenetML: <setup><boolean name="b">true</boolean></setup><p name="p"><number convertBoolean="false">$b</number>|<number name="a">2</number>|<number name="f" convertBoolean="false">$a+5</number></p><mathInput name="mi">$f</mathInput>
expect:
    showsOf: [{ name: p, shows: "＿|2|7" }]
    diagnostics: [{ level: warning, marks: $b, code: doenet-w0203 }]
steps:
    - { do: typeMath, name: mi, value: "10", expect: { showsOf: [{ name: p, shows: "＿|5|10" }], diagnostics: [{ level: warning, marks: $b, code: doenet-w0203 }] } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a number computed from a blank is NaN"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
```

## In a graph

### number.graph: a number in a graph is drawn as text at its anchor

**Statement.** A `<number>` or an `<integer>` in a `<graph>` is drawn there, as text, at its
`anchor`, the origin unless written, placed beside it as `positionFromAnchor` says, as a math is
(math.anchor). `$n.anchor`, `$n.positionFromAnchor` and `$n.draggable` are those values; a reader
can drag it unless `draggable="false"`, `fixed` or `fixLocation` holds it (graph.anchor, INHERITANCE-1.3,
INHERITANCE-1.1, INHERITANCE-1.2).

```yaml case
name: a number in a graph and its anchor
doenetML: |
    <graph><number name="n" anchor="(3,4)" positionFromAnchor="left">5</number><number name="k" draggable="false">6</number><integer name="i" anchor="(1,2)">7.2</integer></graph>
expect:
    shows: "[graph: number, number, integer]"
    references:
        - { ref: $n.anchor, value: "(3,4)" }
        - { ref: $k.anchor, value: "(0,0)" }
        - { ref: $n.positionFromAnchor, value: left }
        - { ref: $n.draggable, value: true }
        - { ref: $k.draggable, value: false }
        - { ref: $i.anchor, value: "(1,2)" }
expectedFailures:
    cells:
        ref: "#3508"
        reason: "a number's anchor, positionFromAnchor and draggable have no value"
        fails:
            - "after the load: $n.anchor is"
            - "after the load: $k.anchor is"
            - "after the load: $n.positionFromAnchor is"
            - "after the load: $n.draggable is"
            - "after the load: $k.draggable is"
            - "after the load: $i.anchor is"
```

## `<integer>`

### number.integer: an `<integer>` is a number rounded to the nearest whole number

**Statement.** An `<integer>` is a `<number>` whose value is rounded to the nearest whole number,
a half rounded up: `2.5` is 3, `-2.5` is -2, `-6.5` is -6 and `1.2+1.1` is 2. It reads its content
as a number does (number.content), so one with no number is `NaN`, and one computed from a blank is
a blank (VALUES-2.3). The value it takes for a blank with `valueOnBlank` is rounded too. An extend
of it is the same integer. It has a number's display settings, meaning the same (number.display):
`<integer displayDigits="2">12345</integer>` shows `12000`, and `displayDecimals="-2"` shows
`12300`. An input bound to it takes a number that isn't an integer rounded, and shows it rounded
(INTERACTION-1.1), and an `<updateValue>` with such a number as its `newValue` sets it rounded
(ACTIONS-1.3).

```yaml case
name: an integer rounds to the nearest whole number, a half up
doenetML: |
    <p><integer name="a">2.5</integer>|<integer>-2.5</integer>|<integer>-6.5</integer>|<integer>9.5</integer>|<integer name="b">1.2+1.1</integer>|<integer extend="$b"/>|<integer>3.4</integer>|<integer>x+1</integer>|<integer><math>5/2</math></integer></p>
expect:
    shows: "3|-2|-6|10|2|2|3|NaN|3"
    references:
        - { ref: $a, value: 3 }
        - { ref: $b, value: 2 }
```

```yaml case
name: an integer computed from an input follows it, rounded
doenetML: <mathInput name="mi"/><p><integer>$mi</integer>|<integer valueOnBlank="2.6">$mi</integer></p>
expect: { shows: "[] ＿|3" }
steps:
    - do: typeMath
      name: mi
      value: "-6.5"
      expect: { shows: "[-6.5] -6|-6" }
    - do: typeMath
      name: mi
      value: "-6.5x"
      expect: { shows: "[-6.5 x] NaN|NaN" }
    - do: typeMath
      name: mi
      value: "9.5"
      expect: { shows: "[9.5] 10|10" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "an integer computed from a blank input is NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: an integer is rounded for display as a number is
doenetML: |
    <p><integer name="i" displayDigits="2">12345</integer>|<integer displayDecimals="-2">12345</integer>|<integer padZeros displayDecimals="1">3.6</integer>|<integer>12345</integer>|<number displayDigits="2">12345</number></p>
expect:
    shows: "12000|12300|4.0|12345|12000"
    references:
        - { ref: $i, value: 12345 }
        - { ref: $i.displayDigits, value: 2 }
expectedFailures:
    cells:
        ref: "#3507"
        reason: "an integer is shown with every digit, and has no displayDigits value"
        fails:
            - "after the load: shows"
            - "after the load: $i.displayDigits is"
```
