# `<implies>`

What an `<implies>` makes: whether its first boolean implies its second. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that check
it, run on the JavaScript core and the cells core. What it shares with the other boolean operators
is the principles': a blank operand isn't true (VALUES-1.3), and a number or a math read as an
operand is a type mix (VALUES-1.4).

Not stated yet: what an implies of one operand or none is, and when the info for a count a
changing value decides comes and goes (#3949).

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

## The operands

### implies.operands: three or more operands are an error

**Statement.** An implies of three or more operands, as the DoenetML shows them, is an error at
load, at the implies, with an error box in its place: there is no one reading of `a ⇒ b ⇒ c`.
Where a changing value decides how many operands there are (a reference to a list), it is an info
instead (DIAGNOSTICS-2.2).

```yaml case
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-1.2]
name: three or more operands, written or by reference, are an error, with an error box in its place
doenetML: |
    <booleanInput name="b1"/><booleanInput name="b2"/><booleanInput name="b3"/>
    <p name="p">a|<implies>true true true</implies>|<implies>$b1 $b2 $b3</implies>|<implies>$b1 $b2 false true</implies></p>
expect:
    showsOf: [{ name: p, shows: "a|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: <implies>true true true</implies> }
        - { level: error, marks: <implies>$b1 $b2 $b3</implies> }
        - { level: error, marks: <implies>$b1 $b2 false true</implies> }
steps:
    - do: setBoolean
      name: b1
      value: true
      expect:
          showsOf: [{ name: p, shows: "a|⟦⟧|⟦⟧|⟦⟧" }]
          diagnostics:
              - { level: error, marks: <implies>true true true</implies> }
              - { level: error, marks: <implies>$b1 $b2 $b3</implies> }
              - { level: error, marks: <implies>$b1 $b2 false true</implies> }
expectedFailures:
    js:
        ref: "#4838"
        reason: "false, with no error"
        fails:
            - 'after the load: p shows "a|false|false|false", expected "a|⟦⟧|⟦⟧|⟦⟧"'
            - 'after the load: no error at "<implies>true true true</implies>"'
            - 'after the load: no error at "<implies>$b1 $b2 $b3</implies>"'
            - 'after the load: no error at "<implies>$b1 $b2 false true</implies>"'
            - 'after step 1 (setBoolean): p shows "a|false|false|false", expected "a|⟦⟧|⟦⟧|⟦⟧"'
            - 'after step 1 (setBoolean): no error at "<implies>true true true</implies>"'
            - 'after step 1 (setBoolean): no error at "<implies>$b1 $b2 $b3</implies>"'
            - 'after step 1 (setBoolean): no error at "<implies>$b1 $b2 false true</implies>"'
    cells:
        ref: "#4839"
        reason: "false, with no error"
        fails:
            - 'after the load: p shows "a|false|false|false", expected "a|⟦⟧|⟦⟧|⟦⟧"'
            - 'after the load: no error at "<implies>true true true</implies>"'
            - 'after the load: no error at "<implies>$b1 $b2 $b3</implies>"'
            - 'after the load: no error at "<implies>$b1 $b2 false true</implies>"'
            - 'after step 1 (setBoolean): p shows "a|false|false|false", expected "a|⟦⟧|⟦⟧|⟦⟧"'
            - 'after step 1 (setBoolean): no error at "<implies>true true true</implies>"'
            - 'after step 1 (setBoolean): no error at "<implies>$b1 $b2 $b3</implies>"'
            - 'after step 1 (setBoolean): no error at "<implies>$b1 $b2 false true</implies>"'
```

