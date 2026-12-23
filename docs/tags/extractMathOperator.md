# `<extractMathOperator>`

What an `<extractMathOperator>` makes: the operator at the top of a math, as text. This is a tag
spec ([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

## The value

### extractMathOperator.value: the math's outermost operator

**Statement.** An extractMathOperator of a math is the operator its expression is built with at
the top, as text: `+` for a sum.

```yaml case
name: the operator of a sum
doenetML: <math name="expr" functionSymbols="f g">f(x)+g(y,z)+h(q)</math><p><extractMathOperator>$expr</extractMathOperator></p>
expect: { shows: "f(x) + g( y, z ) + h q+" }
```
