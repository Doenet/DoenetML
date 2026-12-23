# `<implies>`

What an `<implies>` makes: whether its first boolean implies its second. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that check
it, run on the JavaScript core and the cells core. What it shares with the other boolean operators
is the principles': a blank operand isn't true (VALUES-1.3), and a number or a math read as an
operand is a type mix (VALUES-1.4).

Not stated yet: what an implies with other than two operands is. Both cores make one of three or
more `false`, whatever they are.

## The value

### implies.value: of two operands, `false` only when the first is true and the second false

**Statement.** An implies of two booleans is `false` when the first is `true` and the second
`false`, and `true` otherwise. Its operands are the booleans written in it, `true` or `false`,
references to booleans, and `<boolean>`s, separated by spaces, and it follows them as they change.

```yaml case
name: the first implies the second, written as words and references, as they change
doenetML: |
    <booleanInput name="b1"/><booleanInput name="b2"/>
    <p name="p"><implies>$b1 $b2</implies>|<implies><boolean>$b1</boolean> $b2</implies>|<implies>$b1 true</implies>|<implies>$b1 false</implies>|<implies>true $b2</implies>|<implies>false $b2</implies></p>
expect: { showsOf: [{ name: p, shows: "true|true|true|true|false|true" }] }
steps:
    - { do: setBoolean, name: b1, value: true, expect: { showsOf: [{ name: p, shows: "false|false|true|false|false|true" }] } }
    - { do: setBoolean, name: b2, value: true, expect: { showsOf: [{ name: p, shows: "true|true|true|false|true|true" }] } }
```
