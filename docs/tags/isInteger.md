# `<isInteger>`

What an `<isInteger>` makes: `true` when its value is a whole number, else `false`. This is a tag
spec ([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

## The value

### isInteger.value: true for a value equal to a whole number, false otherwise

**Statement.** An isInteger is `true` when its value is a number equal to a whole number, however it
is written (`6/2`, `sqrt(4)`, `2.0`, `-0`, `-7`), and `false` for any other value: a number that
isn't whole, though close (`2.0000000000001`), an infinity (`1/0`), a math with no numerical value
(`x`), and a blank, since a boolean is never blank (VALUES-1.3). Only a value within floating-point
roundoff of a whole number counts as that whole number, as for floor.value: `2 sin(pi/4)^2`,
1.0000000000000002 in floating point, is one. Its value is a boolean, which a `<boolean>` or a
condition reads. The test `isinteger(…)` in a condition asks the same question, and both follow
the value as it changes.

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

```yaml case
name: as an input changes, of a math, a number and half of each, with isinteger() too
doenetML: |
    <mathInput name="n"/><setup><number name="asNum">$n</number></setup>
    <p name="p"><isInteger>$n</isInteger>|<isInteger>$asNum</isInteger>|<boolean>isinteger($n)</boolean>|<boolean>isinteger($asNum)</boolean>|<isInteger>$n/2</isInteger>|<isInteger>$asNum/2</isInteger>|<isInteger>5</isInteger>|<isInteger>5.3</isInteger></p>
expect: { showsOf: [{ name: p, shows: "false|false|false|false|false|false|true|false" }] }
steps:
    - { do: typeMath, name: n, value: "36", expect: { showsOf: [{ name: p, shows: "true|true|true|true|true|true|true|false" }] } }
    - { do: typeMath, name: n, value: "37", expect: { showsOf: [{ name: p, shows: "true|true|true|true|false|false|true|false" }] } }
    - { do: typeMath, name: n, value: "37.1", expect: { showsOf: [{ name: p, shows: "false|false|false|false|false|false|true|false" }] } }
    - { do: typeMath, name: n, value: "42/3", expect: { showsOf: [{ name: p, shows: "true|true|true|true|true|true|true|false" }] } }
    - { do: typeMath, name: n, value: "-39.6/3.3", expect: { showsOf: [{ name: p, shows: "true|true|true|true|true|true|true|false" }] } }
    - { do: typeMath, name: n, value: "x", expect: { showsOf: [{ name: p, shows: "false|false|false|false|false|false|true|false" }] } }
    - { do: typeMath, name: n, value: "\\sqrt{4}", expect: { showsOf: [{ name: p, shows: "true|true|true|true|true|true|true|false" }] } }
    - { do: typeMath, name: n, value: "2\\sin(\\pi/4)^2", expect: { showsOf: [{ name: p, shows: "true|true|true|true|false|false|true|false" }] } }
    - { do: typeMath, name: n, value: "-0", expect: { showsOf: [{ name: p, shows: "true|true|true|true|true|true|true|false" }] } }
    - { do: typeMath, name: n, value: "0/0", expect: { showsOf: [{ name: p, shows: "false|false|false|false|false|false|true|false" }] } }
```
