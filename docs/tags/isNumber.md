# `<isNumber>`

What an `<isNumber>` makes: `true` when its value is a number, else `false`. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that check
it, run on the JavaScript core and the cells core. It reads the expression as written, and the test
`isnumber(…)` in a condition asks the same question (VALUES-2.9).

Not stated yet: whether an infinity (`10/0`) or a complex number is a number, since what counts as a
number is open (#3501). Both cores make an isNumber of `10/0` `false`.

## The value

### isNumber.value: true for a value that is a number, false for one that has none

**Statement.** An isNumber is `true` when its value is a real number, however it is written (`36`,
`37.1`, `42/3`, `sqrt(4)`, `-0`), and `false` when it has no number: a math with a letter in it
(`x`, `x/2`), `NaN` (`0/0`, and a `<number>` of a math with a letter), and a blank, since a boolean
is never blank (VALUES-1.3). It follows its value as that changes, and so does `isnumber(…)`.

```yaml case
principle: VALUES-2.9
name: a number however written, and a math with a letter, NaN or a blank, as an input changes, with isnumber() too
doenetML: |
    <mathInput name="n"/><setup><number name="asNum">$n</number></setup>
    <p name="q"><isNumber>$n</isNumber>|<isNumber>$asNum</isNumber>|<boolean>isnumber($n)</boolean>|<boolean>isnumber($asNum)</boolean>|<isNumber>$n/2</isNumber>|<isNumber>$asNum/2</isNumber>|<isNumber>5</isNumber>|<isNumber>5.3</isNumber></p>
expect: { showsOf: [{ name: q, shows: "false|false|false|false|false|false|true|true" }] }
steps:
    - { do: typeMath, name: n, value: "36", expect: { showsOf: [{ name: q, shows: "true|true|true|true|true|true|true|true" }] } }
    - { do: typeMath, name: n, value: "37", expect: { showsOf: [{ name: q, shows: "true|true|true|true|true|true|true|true" }] } }
    - { do: typeMath, name: n, value: "37.1", expect: { showsOf: [{ name: q, shows: "true|true|true|true|true|true|true|true" }] } }
    - { do: typeMath, name: n, value: "x", expect: { showsOf: [{ name: q, shows: "false|false|false|false|false|false|true|true" }] } }
    - { do: typeMath, name: n, value: "42/3", expect: { showsOf: [{ name: q, shows: "true|true|true|true|true|true|true|true" }] } }
    - { do: typeMath, name: n, value: "-39.6/3.3", expect: { showsOf: [{ name: q, shows: "true|true|true|true|true|true|true|true" }] } }
    - { do: typeMath, name: n, value: "0/0", expect: { showsOf: [{ name: q, shows: "false|false|false|false|false|false|true|true" }] } }
    - { do: typeMath, name: n, value: "\\sqrt{4}", expect: { showsOf: [{ name: q, shows: "true|true|true|true|true|true|true|true" }] } }
    - { do: typeMath, name: n, value: "2\\sin(\\pi/4)^2", expect: { showsOf: [{ name: q, shows: "true|true|true|true|true|true|true|true" }] } }
    - { do: typeMath, name: n, value: "-0", expect: { showsOf: [{ name: q, shows: "true|true|true|true|true|true|true|true" }] } }
```
