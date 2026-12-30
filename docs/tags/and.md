# `<and>`

What an `<and>` makes: `true` when each boolean it holds is. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that check
it, run on the JavaScript core and the cells core. What it shares with the other boolean operators
is the principles': a blank operand isn't true (VALUES-1.3), and a number or a math read as an
operand is a type mix (VALUES-1.4). It is the word `and` written in a `<boolean>` (boolean.logic) as
a tag.

## The value

### and.value: `true` when each operand is true

**Statement.** An and is `true` when each boolean it holds is `true`, and `false` when any is
`false`. Its operands are the booleans written in it, `true` or `false`, references to booleans,
`<boolean>`s and comparisons, split as a `<list>`'s entries are (LISTS-1.6). It follows them as
they change.

```yaml case
principle: boolean.logic
name: each of three booleans, with true and with false beside them, as they change, and the word and
doenetML: |
    <booleanInput name="b1"/><booleanInput name="b2"/><booleanInput name="b3"/>
    <p name="p"><and>$b1 $b2 $b3</and>|<and>$b1 <boolean>$b2</boolean> $b3</and>|<and>$b1 $b2 $b3 true</and>|<and>$b1 $b2 $b3 false</and>|<boolean>$b1 and $b2 and $b3</boolean></p>
    <p name="e"><boolean extend="$b1"/> <boolean extend="$b2"/> <boolean extend="$b3"/></p>
expect: { showsOf: [{ name: p, shows: "false|false|false|false|false" }, { name: e, shows: "false false false" }] }
steps:
    - { do: setBoolean, name: b1, value: true, expect: { showsOf: [{ name: p, shows: "false|false|false|false|false" }, { name: e, shows: "true false false" }] } }
    - { do: setBoolean, name: b2, value: true, expect: { showsOf: [{ name: p, shows: "false|false|false|false|false" }, { name: e, shows: "true true false" }] } }
    - { do: setBoolean, name: b3, value: true, expect: { showsOf: [{ name: p, shows: "true|true|true|false|true" }, { name: e, shows: "true true true" }] } }
```
