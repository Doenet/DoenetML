# `<isBetween>`

What an `<isBetween>` makes: `true` when its value lies between two limits, else `false`. This is a
tag spec ([README](README.md)): each statement has an id from what it says, and under it the cases
that check it, run on the JavaScript core and the cells core. A blank value isn't between any
limits, since a boolean is never blank (VALUES-1.3).

## The value

### isBetween.value: between the two limits, in either order, the limits included unless `strict`

**Statement.** An isBetween is `true` when its value is a number that lies between the two numbers
of `limits`, written in either order, the limits themselves included. With `strict` the limits
aren't included, so equal limits hold no value. It is `false` when its value has no number: `NaN`
(`0/0`), or a math with a letter in it, read as written as isNumber reads it (VALUES-2.9), so `x-x`
and `0y` aren't between `-1` and `5` though they would cancel to `0`; and it is `false` when a limit
given by reference has no number, a blank or a letter: where a reader could make it so, there is an
info at `limits`, at load (DIAGNOSTICS-2.9). With no `limits` it is `false`. It follows its value,
its limits and `strict` as they change.

```yaml case
name: between limits in either order, included or strict, as the value, the limits and strict change
doenetML: |
    <mathInput name="x"/><mathInput name="x1"/><mathInput name="x2"/><booleanInput name="strict"/>
    <p name="p"><isBetween limits="$x1 $x2" strict="$strict">$x</isBetween></p>
expect: { showsOf: [{ name: p, shows: "false" }], diagnostics: [{ level: info, marks: 'limits="$x1 $x2"' }] }
steps:
    - { do: typeMath, name: x, value: "3", expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: typeMath, name: x1, value: "3", expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: typeMath, name: x2, value: "3", expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: setBoolean, name: strict, value: true, expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: typeMath, name: x2, value: "5", expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: setBoolean, name: strict, value: false, expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: typeMath, name: x, value: "4", expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: setBoolean, name: strict, value: true, expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: typeMath, name: x1, value: "8", expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: typeMath, name: x, value: "7", expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: typeMath, name: x2, value: "8", expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: setBoolean, name: strict, value: false, expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: typeMath, name: x2, value: "6", expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: typeMath, name: x1, value: "y", expect: { showsOf: [{ name: p, shows: "false" }] } }
    - { do: typeMath, name: x1, value: "8", expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: typeMath, name: x, value: "0/0", expect: { showsOf: [{ name: p, shows: "false" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "limits=\"$x1 $x2\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "limits=\"$x1 $x2\""'
```

```yaml case
name: a math with a letter isn't between the limits, even one that would cancel
doenetML: |
    <mathInput name="x"/>
    <p name="p"><isBetween limits="-1 5">$x</isBetween>|<isBetween limits="-1 5" strict>$x</isBetween></p>
expect: { showsOf: [{ name: p, shows: "false|false" }] }
steps:
    - { do: typeMath, name: x, value: "2", expect: { showsOf: [{ name: p, shows: "true|true" }] } }
    - { do: typeMath, name: x, value: "y", expect: { showsOf: [{ name: p, shows: "false|false" }] } }
    - { do: typeMath, name: x, value: "x-x", expect: { showsOf: [{ name: p, shows: "false|false" }] } }
    - { do: typeMath, name: x, value: "y+1", expect: { showsOf: [{ name: p, shows: "false|false" }] } }
    - { do: typeMath, name: x, value: "0y", expect: { showsOf: [{ name: p, shows: "false|false" }] } }
```

## Limits that can't work

### isBetween.letter-limit: a limit written with a letter is an error

**Statement.** A limit written with a letter in the DoenetML (`limits="-1 y"`) is invalid, an
error at load at `limits`: the isBetween is made as if `limits` weren't written, so it is `false`,
and an error box follows it (DIAGNOSTICS-2.8). A limit with a letter given by reference isn't an
error: the isBetween is `false` (isBetween.value).

```yaml case
principle: DIAGNOSTICS-2.8
name: a limit written with a letter is an error at limits, and the isBetween is made without them
doenetML: |
    <p name="p1">a|<isBetween limits="-1 y">0</isBetween></p>
    <p name="p2"><isBetween>0</isBetween></p>
expect:
    showsOf:
        - { name: p1, shows: "a|false ⟦⟧" }
        - { name: p2, shows: "false" }
    diagnostics:
        - { level: error, marks: limits="-1 y" }
expectedFailures:
    js:
        ref: "#4840"
        reason: "false, with no error"
        fails:
            - "after the load: p1 shows"
            - 'after the load: no error at "limits=\"-1 y\""'
    cells:
        ref: "#4841"
        reason: "the error box takes the isBetween's place"
        fails:
            - "after the load: p1 shows"
```
