# `<isInteger>`

What an `<isInteger>` makes: `true` when its value is a whole number, else `false`. This is a tag
spec ([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

## The value

### isInteger.value: true for a value equal to a whole number, false otherwise

**Statement.** An isInteger is `true` when its value is a number equal to a whole number, however it
is written (`6/2`, `sqrt(4)`, `2.0`, `-0`, `-7`), and `false` for any other value: a number that
isn't whole, however close (`2.0000000000001`), an infinity (`1/0`), a math with no numerical value
(`x`), and a blank, since a boolean is never blank (VALUES-1.3). Its value is a boolean, which a `<boolean>` or a condition reads.

```yaml case
name: true for a value equal to a whole number, however written
doenetML: <p><isInteger>3</isInteger> <isInteger>6/2</isInteger> <isInteger>sqrt(4)</isInteger> <isInteger>2.0</isInteger> <isInteger>-0</isInteger> <isInteger>-7</isInteger></p>
expect: { shows: "true true true true true true" }
```

```yaml case
name: false for any other value
doenetML: <p><isInteger>3.5</isInteger> <isInteger>2.0000000000001</isInteger> <isInteger>1/0</isInteger> <isInteger>x</isInteger> <isInteger><math/></isInteger></p>
expect: { shows: "false false false false false" }
```

```yaml case
name: it follows its value, and a condition reads it
doenetML: <mathInput name="mi" prefill="4"/><setup><isInteger name="ii">$mi/2</isInteger></setup><p>$ii <boolean>not $ii</boolean></p>
expect: { shows: "[4] true false" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] false true" }
```
