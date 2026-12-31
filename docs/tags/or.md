# `<or>`

What an `<or>` makes: `true` when any boolean it holds is. This is a tag spec ([README](README.md)):
each statement has an id from what it says, and under it the cases that check it, run on the
JavaScript core and the cells core. What it shares with the other boolean operators is the
principles': a blank operand isn't true (VALUES-1.3), and a number or a math read as an operand is a
type mix (VALUES-1.4). It is the word `or` written in a `<boolean>` (boolean.logic) as a tag.

## The value

### or.value: `true` when any operand is true

**Statement.** An or is `true` when any boolean it holds is `true`, and `false` when each is
`false`. Its operands are the booleans written in it, `true` or `false`, references to booleans,
`<boolean>`s and comparisons, split as a `<list>`'s entries are (LISTS-1.6). It follows them as
they change.

```yaml case
principle: boolean.logic
name: any of three booleans, with true and with false beside them, as they change, and the word or
doenetML: |
    <booleanInput name="b1"/><booleanInput name="b2"/><booleanInput name="b3"/>
    <p name="p"><or>$b1 $b2 $b3</or>|<or>$b1 <boolean>$b2</boolean> $b3</or>|<or>$b1 $b2 $b3 true</or>|<or>$b1 $b2 $b3 false</or>|<boolean>$b1 or $b2 or $b3</boolean></p>
    <p name="e"><boolean extend="$b1"/> <boolean extend="$b2"/> <boolean extend="$b3"/></p>
expect: { showsOf: [{ name: p, shows: "false|false|true|false|false" }, { name: e, shows: "false false false" }] }
steps:
    - { do: setBoolean, name: b1, value: true, expect: { showsOf: [{ name: p, shows: "true|true|true|true|true" }, { name: e, shows: "true false false" }] } }
    - { do: setBoolean, name: b2, value: true, expect: { showsOf: [{ name: p, shows: "true|true|true|true|true" }, { name: e, shows: "true true false" }] } }
    - { do: setBoolean, name: b3, value: true, expect: { showsOf: [{ name: p, shows: "true|true|true|true|true" }, { name: e, shows: "true true true" }] } }
```
