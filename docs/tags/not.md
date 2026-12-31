# `<not>`

What a `<not>` makes: the negation of the boolean it holds. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that check
it, run on the JavaScript core and the cells core. What it shares with the other boolean operators
is the principles': a blank operand isn't true (VALUES-1.3), and a number or a math read as its
operand is a type mix (VALUES-1.4). It is the word `not` written in a `<boolean>` (boolean.logic) as
a tag.

## The value

### not.value: `true` when what it holds is false, and `false` when it is true

**Statement.** A not is `true` when the boolean it holds is `false`, and `false` when it is `true`.
What it holds is a boolean written in it, `true` or `false`, a reference to one, a `<boolean>`, or a
condition (`<when>`), and the not follows it as it changes.

```yaml case
principle: boolean.logic
name: the negation of a word, a boolean and a reference, as the boolean changes
doenetML: <booleanInput name="bi"/><p><not><boolean extend="$bi" name="bv"/></not>|<not>true</not>|<not>false</not>|<not>$bi</not>|<boolean>not $bi</boolean>|$bv</p>
expect: { shows: "[false] true|false|true|true|true|false" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] false|false|true|false|false|true" } }
```

```yaml case
name: the negation of a condition, as it changes
doenetML: <mathInput name="mi"/><p><not><when><math extend="$mi" name="mv"/> > 1</when></not> $mv</p>
expect: { shows: "[] true ＿" }
steps:
    - { do: typeMath, name: mi, value: "2", expect: { shows: "[2] false 2", references: [{ ref: $mv, value: 2 }] } }
    - { do: typeMath, name: mi, value: "1", expect: { shows: "[1] true 1", references: [{ ref: $mv, value: 1 }] } }
```
