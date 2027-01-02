# `<hasSameFactoring>`

What a `<hasSameFactoring>` makes: `true` when its two maths are equal and factored alike, else `false`.
This is a tag spec ([README](README.md)): each statement has an id from what it says, and under it the cases
that check it, run on the JavaScript core and the cells core. A blank isn't factored like anything, since a boolean is
never blank and a blank equals nothing (VALUES-1.3). Children written inside an extend of one are an
error (REFERENCES-1.9).

## The value

### hasSameFactoring.value: the two maths are equal, and have as many factors

**Statement.** A hasSameFactoring holds two maths, text in it split into them as a `<list>`'s is (LISTS-1.6), and is `true` when they are equal and both are products of as
many factors of the first degree and as many of the second in `variable`, which is `x` unless written; or when they
are equal and neither is a product. A power is as many factors as its exponent, so `(x+1)^2` is two, and a power of a
product is that product as many times. The order of the factors doesn't matter, nor which of them have a minus sign or
a number taken out of them: `(2x-2)(x+1)/2` is factored as `(x-1)(x+1)` is, and `x^2-1` isn't. It follows its maths as they change.

`pi`, `e` and `i` are numbers, as `sqrt(2)` is: `pi(x-1)(x+1)` is factored as `(x-1)(pi x+pi)` is.

A factor that has other variables but not `variable` counts as one of the first degree, so `y(x+1)` is two factors.
One factor over a number isn't a product, though a number times one is: `(x+1)/2` isn't factored as `1/2(x+1)` is.

With one math, or more than two, it is `false` and can never be anything else, an error at it. With none it is
`false`, with a warning, as for any tag without the content it needs (DIAGNOSTICS-2.1).

```yaml case
name: equal maths are factored alike when both are products of the same number of factors, in any order, with numbers and signs moved between them
doenetML: |
    <p><hasSameFactoring><math>(x-1)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x+1)(x-1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>((x-1)(x+1))</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>-(1-x)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(1-x)(-1-x)</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring><math>(2x-2)(x+1)/2</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>0.25(2x-2)(2x+2)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x/3-1/3)(3x+3)</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
expect: { shows: "true|true|true|true|true true|true|true" }
```

```yaml case
name: a math that isn't factored, that isn't equal, or that has another factor isn't factored alike
doenetML: |
    <p><hasSameFactoring><math>x^2-1</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(2x^2-2)/2</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>sqrt(x^2-1)^2</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x^2-1)x/x</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring><math>(1-x)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(2x-2)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x-1)(x+1)(cos(x)^2+sin(x)^2)</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
expect: { shows: "false|false|false|false false|false|false" }
```

```yaml case
name: pi, e and i are numbers, moved between factors as any other, but where the number must match
doenetML: |
    <p><hasSameFactoring><math>pi(x-1)(x+1)</math> <math>(x-1)(pi x+pi)</math></hasSameFactoring>|<hasSameFactoring><math>e(x-1)(x+1)</math> <math>(x-1)(e x+e)</math></hasSameFactoring>|<hasSameFactoring><math>i(x-1)(x+1)</math> <math>(x-1)(i x+i)</math></hasSameFactoring>|<hasSameFactoring><math>sqrt(2)(x-1)(x+1)</math> <math>(x-1)(sqrt(2)x+sqrt(2))</math></hasSameFactoring></p>
    <p><hasSameFactoring monomialFactorMustMatch><math>pi(x-1)(x+1)</math> <math>(x-1)(pi x+pi)</math></hasSameFactoring>|<hasSameFactoring><math>y(x-1)(x+1)</math> <math>(x-1)(y x+y)</math></hasSameFactoring></p>
expect: { shows: "true|true|true|true false|false" }
expectedFailures:
    cells:
        ref: "#5984"
        reason: "each is counted as a variable"
        fails:
            - 'after the load: shows'
    js:
        ref: "#5984"
        reason: "each is counted as a variable"
        fails:
            - 'after the load: shows'
```

```yaml case
name: two maths written as text are split as a list's are, by a space or a comma
principle: LISTS-1.6
doenetML: <p><hasSameFactoring>(x-1)(x+1) (x+1)(x-1)</hasSameFactoring>|<hasSameFactoring>(x-1)(x+1), (x+1)(x-1)</hasSameFactoring>|<hasSameFactoring>(x-1)(x+1) x^2-1</hasSameFactoring></p>
expect: { shows: "true|true|false" }
expectedFailures:
    cells:
        ref: "#5984"
        reason: "text in it isn't split, with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected warning cells-content-needed at "<hasSameFactoring>(x-1)(x+1) (x+1)(x-1)</hasSameFactoring>"'
            - 'after the load: unexpected warning cells-content-needed at "<hasSameFactoring>(x-1)(x+1), (x+1)(x-1)</hasSameFactoring>"'
            - 'after the load: unexpected warning cells-content-needed at "<hasSameFactoring>(x-1)(x+1) x^2-1</hasSameFactoring>"'
    js:
        ref: "#5984"
        reason: "text in it is refused, with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected warning doenet-w0107 at "<hasSameFactoring>(x-1)(x+1) (x+1)(x-1)</hasSameFactoring>"'
            - 'after the load: unexpected warning doenet-w0107 at "<hasSameFactoring>(x-1)(x+1), (x+1)(x-1)</hasSameFactoring>"'
            - 'after the load: unexpected warning doenet-w0107 at "<hasSameFactoring>(x-1)(x+1) x^2-1</hasSameFactoring>"'
```

```yaml case
name: a power is as many factors as its exponent
doenetML: |
    <p><hasSameFactoring><math>(x-1)(x+1)^2</math> <math>(x-1)(x+1)^2</math></hasSameFactoring>|<hasSameFactoring><math>(x+1)(x-1)(x+1)</math> <math>(x-1)(x+1)^2</math></hasSameFactoring>|<hasSameFactoring><math>(1/4*x-1/4)(2x+2)^2</math> <math>(x-1)(x+1)^2</math></hasSameFactoring>|<hasSameFactoring><math>(x^2-1)(x+1)</math> <math>(x-1)(x+1)^2</math></hasSameFactoring>|<hasSameFactoring><math>(x-1)(x^2+2x+1)</math> <math>(x-1)(x+1)^2</math></hasSameFactoring></p>
    <p><hasSameFactoring><math>4(x+2)^2</math> <math>(2x+4)^2</math></hasSameFactoring>|<hasSameFactoring><math>(2(x+2))^2</math> <math>(2x+4)^2</math></hasSameFactoring>|<hasSameFactoring><math>(4x+8)(x+2)</math> <math>(2x+4)^2</math></hasSameFactoring>|<hasSameFactoring><math>4(x^2+4x+4)</math> <math>(2x+4)^2</math></hasSameFactoring></p>
expect: { shows: "true|true|true|false|false true|true|true|false" }
```

```yaml case
# Pinning: that the factors themselves aren't compared: both cores count them by degree.
name: a factoring in part is one of a first-degree factor and one of a second-degree one, whichever they are
doenetML: <p><hasSameFactoring><math>(x^2-1)(x+2)</math> <math>(x-1)(x^2+3x+2)</math></hasSameFactoring>|<hasSameFactoring><math>(x^2+x-2)(x+1)</math> <math>(x-1)(x^2+3x+2)</math></hasSameFactoring>|<hasSameFactoring><math>(x-1)(x+1)(x+2)</math> <math>(x-1)(x^2+3x+2)</math></hasSameFactoring></p>
expect: { shows: "true|true|false" }
```

```yaml case
name: a power of a product has the factors of the product
doenetML: <p><hasSameFactoring><math>((x-1)(x+1))^2</math> <math>(x-1)^2(x+1)^2</math></hasSameFactoring>|<hasSameFactoring><math>((x-1)(x+1))^2</math> <math>(x^2-1)^2</math></hasSameFactoring></p>
expect: { shows: "true|false" }
```

```yaml case
name: two equal maths that aren't products are factored alike
doenetML: <p><hasSameFactoring><math>x^2-1</math> <math>-1+x^2</math></hasSameFactoring>|<hasSameFactoring><math>2</math> <math>1+1</math></hasSameFactoring>|<hasSameFactoring><math>x</math> <math>y</math></hasSameFactoring></p>
expect: { shows: "true|true|false" }
```

```yaml case
name: variable says what the factors are factors in
doenetML: <p><hasSameFactoring variable="z"><math>5(6z-4)(z+2)</math> <math>(6z-4)(5z+10)</math></hasSameFactoring>|<hasSameFactoring variable="z"><math>30z^2+40z-40</math> <math>(6z-4)(5z+10)</math></hasSameFactoring>|<hasSameFactoring variable="z"><math>(z^2-1)(z+2)</math> <math>(z-1)(z^2+3z+2)</math></hasSameFactoring>|<hasSameFactoring variable="z"><math>(z^2-1)(z+2)</math> <math>(z-1)(z+1)(z+2)</math></hasSameFactoring></p>
expect: { shows: "true|false|true|false" }
```

```yaml case
# Pinning: that a factor without the variable counts as one of the first degree: both cores count it so.
name: a factor that has only other variables counts as one of the first degree
doenetML: |
    <p><hasSameFactoring><math>y(x+1)(x+2)</math> <math>(x+1)(x+2)y</math></hasSameFactoring>|<hasSameFactoring><math>y(x+1)(x+2)</math> <math>(x y+y)(x+2)</math></hasSameFactoring></p>
    <p><hasSameFactoring><math>5(6z-4)(z+2)</math> <math>(6z-4)(5z+10)</math></hasSameFactoring>|<hasSameFactoring><math>(30z-20)(z+2)</math> <math>(6z-4)(5z+10)</math></hasSameFactoring>|<hasSameFactoring><math>5(2-3z)(z+2)(-2)</math> <math>(6z-4)(5z+10)</math></hasSameFactoring>|<hasSameFactoring><math>30z^2+40z-40</math> <math>(6z-4)(5z+10)</math></hasSameFactoring></p>
expect: { shows: "true|false true|true|true|false" }
```

```yaml case
# Pinning: that one factor over a number isn't a product, and a number times one is: both cores have it so.
name: one factor over a number isn't a product, and a number times one is
doenetML: <p><hasSameFactoring><math>(x+1)/2</math> <math>x/2+1/2</math></hasSameFactoring>|<hasSameFactoring><math>(x+1)/2</math> <math>1/2(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>2(x+1)</math> <math>2x+2</math></hasSameFactoring>|<hasSameFactoring><math>2(x+1)</math> <math>(x+1)2</math></hasSameFactoring></p>
expect: { shows: "true|false|false|true" }
```

```yaml case
name: a variable that isn't one is an error at it, and it is x
principle: DIAGNOSTICS-2.8
doenetML: <p><hasSameFactoring variable="2"><math>(x+1)(x-1)</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
expect:
    shows: "true⟦⟧"
    diagnostics: [{ level: error, marks: 'variable="2"' }]
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning, and no error box"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "variable=\"2\""'
            - 'after the load: unexpected warning doenet-w0017 at "variable=\"2\""'
```

```yaml case
name: it follows its maths, and a blank is factored like nothing
doenetML: <mathInput name="mi"/><setup><math name="e">(x+1)(x+2)</math></setup><p name="p"><hasSameFactoring>$mi $e</hasSameFactoring></p>
expect: { showsOf: [{ name: p, shows: "false" }] }
steps:
    - { do: typeMath, name: mi, value: "(x+2)(x+1)", expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: typeMath, name: mi, value: "x^2+3x+2", expect: { showsOf: [{ name: p, shows: "false" }] } }
```

```yaml case
name: with one math, or three, it is false, with an error at it, and with none a warning
principle: DIAGNOSTICS-2.1
doenetML: <p><hasSameFactoring/>|<hasSameFactoring><math>x</math></hasSameFactoring>|<hasSameFactoring><math>x</math> <math>x</math> <math>x</math></hasSameFactoring></p>
expect:
    shows: "false|false⟦⟧|false⟦⟧"
    diagnostics:
        - { level: warning, marks: <hasSameFactoring/> }
        - { level: error, marks: <hasSameFactoring><math>x</math></hasSameFactoring> }
        - { level: error, marks: <hasSameFactoring><math>x</math> <math>x</math> <math>x</math></hasSameFactoring> }
expectedFailures:
    cells:
        ref: "#5981"
        reason: "one math, or three, is a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<hasSameFactoring><math>x</math></hasSameFactoring>"'
            - 'after the load: no error at "<hasSameFactoring><math>x</math> <math>x</math> <math>x</math></hasSameFactoring>"'
            - 'after the load: unexpected warning cells-content-needed at "<hasSameFactoring><math>x</math></hasSameFactoring>"'
            - 'after the load: unexpected warning cells-content-needed at "<hasSameFactoring><math>x</math> <math>x</math> <math>x</math></hasSameFactoring>"'
    js:
        ref: "#5235, #5981"
        reason: "no diagnostic; one math, or three, has no diagnostic"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<hasSameFactoring/>"'
            - 'after the load: no error at "<hasSameFactoring><math>x</math></hasSameFactoring>"'
            - 'after the load: no error at "<hasSameFactoring><math>x</math> <math>x</math> <math>x</math></hasSameFactoring>"'
```

### hasSameFactoring.strictness: three attributes ask for more alike

**Statement.** Each of these is `false` unless written, may be a reference, and asks for all the ones above it do:

- `restrictDivision`: a whole product over a number isn't factored as a product is, though one times a fraction, or with
  a factor over a number, is: `(2x-2)(x+1)/2` isn't factored as `(x-1)(x+1)` is, and `1/2(2x-2)(x+1)` and
  `(2x-2)/2(x+1)` are.
- `monomialFactorMustMatch`: the product of the factors that are numbers or variables on their own is the same in both, but
  for a sign, and they are written side by side: `4(x-1)(x+1)` is factored as `4(2x-2)(x/2+1/2)` is, not as `2(x-1)(2x+2)`.
- `allowOnlySignDifferences`: the other factors, each simplified, are the same too, but for signs: `(x+4+x)(x+1)` is
  factored as `(2x+4)(x+1)` is, not as `2(x+2)(x+1)`.

```yaml case
name: each asks for more, of a product with a number
doenetML: |
    <p><hasSameFactoring><math>4x^2-4</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>4(1-x)(-1-x)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>-4(1-x)(1+x)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>4(2x-2)(1/2+x/2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>2(x-1)(2x+2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(2x-2)(x+1)2</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(3x-3)(8x+8)(1/6)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(3x-3)(8x+8)/6</math> <math>4(x-1)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring restrictDivision><math>4x^2-4</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>4(1-x)(-1-x)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>-4(1-x)(1+x)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>4(2x-2)(1/2+x/2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>2(x-1)(2x+2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(2x-2)(x+1)2</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(3x-3)(8x+8)(1/6)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(3x-3)(8x+8)/6</math> <math>4(x-1)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring monomialFactorMustMatch><math>4x^2-4</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>4(1-x)(-1-x)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>-4(1-x)(1+x)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>4(2x-2)(1/2+x/2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>2(x-1)(2x+2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(2x-2)(x+1)2</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(3x-3)(8x+8)(1/6)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(3x-3)(8x+8)/6</math> <math>4(x-1)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring allowOnlySignDifferences><math>4x^2-4</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>4(1-x)(-1-x)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>-4(1-x)(1+x)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>4(2x-2)(1/2+x/2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>2(x-1)(2x+2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(2x-2)(x+1)2</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(3x-3)(8x+8)(1/6)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(3x-3)(8x+8)/6</math> <math>4(x-1)(x+1)</math></hasSameFactoring></p>
expect: { shows: "false|true|true|true|true|true|true|true false|true|true|true|true|true|true|false false|true|true|true|false|false|false|false false|true|true|false|false|false|false|false" }
```

```yaml case
name: each asks for more, of a product with no number
doenetML: |
    <p><hasSameFactoring><math>(x+1)(x-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x+1)(1)(x-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>-(x+1)(1/2-x)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x/2+1/2)(2x-1)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x+1)(2x-1)(1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x+1)(1-2x)(-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x+1)(2x-1)/2</math> <math>(x-1/2)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring restrictDivision><math>(x+1)(x-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(x+1)(1)(x-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>-(x+1)(1/2-x)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(x/2+1/2)(2x-1)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(x+1)(2x-1)(1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(x+1)(1-2x)(-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(x+1)(2x-1)/2</math> <math>(x-1/2)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring monomialFactorMustMatch><math>(x+1)(x-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(x+1)(1)(x-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>-(x+1)(1/2-x)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(x/2+1/2)(2x-1)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(x+1)(2x-1)(1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(x+1)(1-2x)(-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(x+1)(2x-1)/2</math> <math>(x-1/2)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring allowOnlySignDifferences><math>(x+1)(x-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x+1)(1)(x-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>-(x+1)(1/2-x)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x/2+1/2)(2x-1)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x+1)(2x-1)(1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x+1)(1-2x)(-1/2)</math> <math>(x-1/2)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x+1)(2x-1)/2</math> <math>(x-1/2)(x+1)</math></hasSameFactoring></p>
expect: { shows: "true|true|true|true|true|true|true true|true|true|true|true|true|false true|true|true|true|false|false|false true|true|true|false|false|false|false" }
```

```yaml case
name: a product over a number isn't factored as one times a fraction is, with any of the three, and one times a fraction is as the product with restrictDivision
doenetML: |
    <p><hasSameFactoring><math>(x-1)(x+1)/2</math> <math>1/2(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(x-1)(x+1)/2</math> <math>1/2(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(x-1)(x+1)/2</math> <math>1/2(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x-1)(x+1)/2</math> <math>1/2(x-1)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring><math>1/2(2x-2)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>1/2(2x-2)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>1/2(2x-2)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>1/2(2x-2)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
    <p><hasSameFactoring><math>(2x-2)/2(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(2x-2)/2(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(2x-2)/2(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(2x-2)/2(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
expect: { shows: "true|false|false|false true|true|false|false true|true|true|false" }
```

```yaml case
name: a power of a number is a number, and one of a factor is that factor again
doenetML: |
    <p><hasSameFactoring><math>4(x+2)(x+2)</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring><math>4(x+2)^2</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring><math>4(2x+4)(x/2+1)</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring><math>(2x+4)^2</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring><math>(x+4+x)^2</math> <math>2^2(x+2)^2</math></hasSameFactoring></p>
    <p><hasSameFactoring monomialFactorMustMatch><math>4(x+2)(x+2)</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>4(x+2)^2</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>4(2x+4)(x/2+1)</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(2x+4)^2</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(x+4+x)^2</math> <math>2^2(x+2)^2</math></hasSameFactoring></p>
    <p><hasSameFactoring allowOnlySignDifferences><math>4(x+2)(x+2)</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>4(x+2)^2</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>4(2x+4)(x/2+1)</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(2x+4)^2</math> <math>2^2(x+2)^2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x+4+x)^2</math> <math>2^2(x+2)^2</math></hasSameFactoring></p>
expect: { shows: "true|true|true|true|true true|true|true|false|false true|true|false|false|false" }
```

```yaml case
# Pinning: that the numbers and variables are to be side by side: no principle asks it, and both cores do.
name: numbers and variables written apart don't match, even in the same math twice
doenetML: |
    <p><hasSameFactoring monomialFactorMustMatch><math>2(1-x)(1+x)(-2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(1-x)(1+x)(-4)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>2*2(x-1)(x+1)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>2x(x+1)</math> <math>2x(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>2x(x+1)</math> <math>x(2x+2)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>2(x+1)x</math> <math>2(x+1)x</math></hasSameFactoring></p>
    <p><hasSameFactoring restrictDivision><math>2(1-x)(1+x)(-2)</math> <math>4(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(2x-2)/2(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(1-x)(1+x)(-4)</math> <math>4(x-1)(x+1)</math></hasSameFactoring></p>
expect: { shows: "false|true|true|true|false|false true|true|true" }
```

```yaml case
name: a number taken out of a squared factor is a number on its own
doenetML: |
    <p><hasSameFactoring monomialFactorMustMatch><math>4(x+2)^2</math> <math>(2x+4)^2</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(x+4+x)^2</math> <math>(2x+4)^2</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(4x+8)(x+2)</math> <math>(2x+4)^2</math></hasSameFactoring></p>
    <p><hasSameFactoring allowOnlySignDifferences><math>4(x+2)^2</math> <math>(2x+4)^2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x+4+x)^2</math> <math>(2x+4)^2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(4x+8)(x+2)</math> <math>(2x+4)^2</math></hasSameFactoring></p>
expect: { shows: "false|true|true false|true|false" }
```

```yaml case
# Pinning: as above, the product's number written each time isn't side by side with itself.
name: a power of a product has the product's number each time, apart
doenetML: <p><hasSameFactoring monomialFactorMustMatch><math>(2(x+2))^2</math> <math>(2x+4)^2</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(2(x+2))^2</math> <math>4(x+2)^2</math></hasSameFactoring></p>
expect: { shows: "false|false" }
```

```yaml case
name: what isn't factored alike without an attribute isn't with one
doenetML: <p><hasSameFactoring><math>(x^2-1)/2</math> <math>(x-1)(x+1)/2</math></hasSameFactoring>|<hasSameFactoring restrictDivision><math>(x^2-1)/2</math> <math>(x-1)(x+1)/2</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(x^2-1)/2</math> <math>(x-1)(x+1)/2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x^2-1)/2</math> <math>(x-1)(x+1)/2</math></hasSameFactoring></p>
expect: { shows: "false|false|false|false" }
expectedFailures:
    js:
        ref: "#5732"
        reason: "it is with one"
        fails:
            - 'after the load: shows'
```

```yaml case
name: allowOnlySignDifferences allows any factor's sign to differ
doenetML: <p><hasSameFactoring allowOnlySignDifferences><math>(1-x)^2</math> <math>(x-1)^2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(1-x)(1-x)</math> <math>(x-1)(x-1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(-x)(x+1)</math> <math>-x(x+1)</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(1-x)(x+1)(-1)</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
expect: { shows: "true|true|true|true" }
expectedFailures:
    js:
        ref: "#5732"
        reason: "it is false for some"
        fails:
            - 'after the load: shows'
```

```yaml case
name: a variable with a minus sign is a variable on its own, so with monomialFactorMustMatch the sign may be anywhere
doenetML: <p><hasSameFactoring><math>(-x)(x+1)</math> <math>-x(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>(-x)(x+1)</math> <math>-x(x+1)</math></hasSameFactoring>|<hasSameFactoring monomialFactorMustMatch><math>2(-y)(x+1)</math> <math>-2y(x+1)</math></hasSameFactoring></p>
expect: { shows: "true|true|true" }
expectedFailures:
    js:
        ref: "#5732"
        reason: "a variable with a minus sign isn't counted as one on its own"
        fails:
            - 'after the load: shows'
```

```yaml case
name: with allowOnlySignDifferences, the factors of two products over numbers are the same too, but for signs
doenetML: <p><hasSameFactoring allowOnlySignDifferences><math>(1-x)(x+1)/2</math> <math>(x-1)(x+1)/2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(x-1)(x+1)/2</math> <math>(x-1)(x+1)/2</math></hasSameFactoring>|<hasSameFactoring allowOnlySignDifferences><math>(2x-2)(x+1)/4</math> <math>(x-1)(x+1)/2</math></hasSameFactoring></p>
expect: { shows: "false|true|false" }
expectedFailures:
    js:
        ref: "#5732"
        reason: "a math over a number isn't looked into, so any two that are equal are factored alike"
        fails:
            - 'after the load: shows'
```

```yaml case
name: one follows a reference
principle: ATTRIBUTES-1.2
doenetML: <booleanInput name="b"/><p name="p"><hasSameFactoring restrictDivision="$b"><math>(2x-2)(x+1)/2</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
expect: { showsOf: [{ name: p, shows: "true" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "false" }] } }
```

```yaml case
name: allowedErrorInNumbers lets the numbers differ a little, as a boolean's does
principle: boolean.allowed-error
doenetML: <p><hasSameFactoring allowedErrorInNumbers="0.01"><math>(x-1.001)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring>|<hasSameFactoring><math>(x-1.001)(x+1)</math> <math>(x-1)(x+1)</math></hasSameFactoring></p>
expect: { shows: "true|false" }
```

## In an answer

### hasSameFactoring.award: in an award's condition, an answer is graded by how it is factored

**Statement.** A hasSameFactoring in an `<award>`'s `<when>` reading an input of the answer is a condition like
any other: the award is earned when it is `true`. With a second award of less credit, a factoring in part earns that.

```yaml case
name: an award earned by the factoring of the entry, and less by a factoring in part
doenetML: |
    <setup><math name="f">(x-1)(x+1)^2</math><math name="part">(x+1)(x^2-1)</math></setup>
    <answer name="a"><mathInput name="r"/><award><when><hasSameFactoring>$r $f</hasSameFactoring></when></award><award credit="0.5"><when><hasSameFactoring>$r $part</hasSameFactoring></when></award></answer>
    <p name="p">$a.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: typeMath, name: r, value: "(x+1)(x-1)(x+1)", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: typeMath, name: r, value: "(x^2-1)(x+1)", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0.5" }] } }
    - { do: typeMath, name: r, value: "x^3+x^2-x-1", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0" }] } }
```

## Open items

- **A factor of the third degree or higher, or one that isn't a polynomial.** Both cores have `false`, even for the same
  math twice: `(x^3+2)(x+1)` and `(x^3+2)(x+1)`, or `sin(x)(x+1)` and `(x+1)sin(x)`. With `allowOnlySignDifferences`
  these are `true`. Two quotients are `true` too, `(x-1)(x+1)/x` and `(x^2-1)/x`, as neither is a product, so
  `(x-1)(x+1)x/x` isn't factored as `(x-1)(x+1)` is. No statement says so, and no case checks it.
- **A factor of the second degree whose `x^2` is times another variable.** Both cores have `false`, even for the same math
  twice, `(a x^2+1)(x+1)` and `(a x^2+1)(x+1)`, though `a x^2+1` is of the second degree in `x`. With
  `allowOnlySignDifferences` it is `true`. No case checks it.
- **A factor that is a product with a minus sign, a product over a number, or a power of a power.** Both cores count it as
  one factor, so `x(-(x-1)(x+1))` isn't factored as `-x(x-1)(x+1)` is, `(x-1)(x+1)/2*2` as `(x-1)(x+1)`, nor
  `x((x+1)^2)^2` as `x(x+1)^4`. By the statement each would be. No case checks it.
