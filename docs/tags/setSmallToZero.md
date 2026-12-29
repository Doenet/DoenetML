# `<setSmallToZero>`

What a `<setSmallToZero>` makes: its math, with each number in it that is smaller in size than a
threshold made exactly `0`. This is a tag spec ([README](README.md)): each statement has an id from
what it says, and under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with the other operators on one value is the principles': given a list, it applies
to each entry (LISTS-1.9); a blank is kept as a part of a math (VALUES-2.3); an attribute read from
a value follows it (ATTRIBUTES-1.2).

## The value

### setSmallToZero.threshold: a number smaller in size than the threshold is `0`

**Statement.** Each number in its math whose size is below `threshold` (`10^(-14)` by default) is
made `0`, a negative one too; a number at the threshold or above is kept, so
`<setSmallToZero>10^(-14)</setSmallToZero>` is `10^(-14)` and `10^(-15)` is `0`. A term that becomes 0 is dropped from its sum:
`0.05 x + 0.2` with `threshold="0.1"` is `0.2`. In a tuple each entry is treated alike, and a `<number>` inside is treated as its value. Its value
follows its content, and `threshold` is as written. An input bound to one writes to its content
what is typed, with its small numbers made `0` (INTERACTION-2.3).

```yaml case
name: below the threshold is 0, at it is kept
doenetML: |
    <p><setSmallToZero>10^(-14)</setSmallToZero>|<setSmallToZero>10^(-15)</setSmallToZero>|<setSmallToZero threshold="10^(-13)">10^(-14)</setSmallToZero>|<setSmallToZero><number>0.000000000000001</number></setSmallToZero></p>
    <p><setSmallToZero threshold="0.1">-0.05</setSmallToZero>|<setSmallToZero threshold="0.1">0.1</setSmallToZero>|<setSmallToZero name="z" threshold="0.01">(0.001, 2)</setSmallToZero> $z.threshold</p>
expect: { shows: "\\frac{1}{100000000000000}|0|0|0 0|0.1|( 0, 2 ) 0.01" }
```

```yaml case
name: it follows its content
doenetML: |
    <mathInput name="mi" prefill="0.001"/>
    <p><setSmallToZero threshold="0.01">$mi</setSmallToZero></p>
expect: { shows: "[0.001] 0" }
steps:
    - do: typeMath
      name: mi
      value: "0.5"
      expect: { shows: "[0.5] 0.5" }
```

```yaml case
name: a term that becomes 0 is dropped
doenetML: |
    <p><setSmallToZero threshold="0.1">0.05 x + 0.2</setSmallToZero>; <setSmallToZero>x + 10^(-20) y + 3</setSmallToZero></p>
expect: { shows: "0.2; x + 3" }
expectedFailures:
    cells:
        ref: "#5248"
        reason: "the term stays, as 0 x"
        fails:
            - "after the load: shows"
```

```yaml case
name: an input bound to a setSmallToZero writes to what it is written from
principle: INTERACTION-2.3
doenetML: |
    <math name="m">5</math><setSmallToZero name="s" threshold="0.01">$m</setSmallToZero><mathInput name="mi" bindValueTo="$s"/><p name="p">$m $s</p>
expect: { showsOf: [{ name: p, shows: "5 5" }] }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { showsOf: [{ name: p, shows: "7 7" }] } }
    - { do: typeMath, name: mi, value: "0.002", expect: { showsOf: [{ name: p, shows: "0 0" }, { name: mi, shows: "[0]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "0 0" }, { name: mi, shows: "[0]" }] } }
expectedFailures:
    js:
        ref: "#3220"
        reason: "an entry below the threshold is written as typed, not as the 0 shown"
        fails:
            - "after step 2 (typeMath): p shows"
            - "after step 3 (reload): p shows"
```

### setSmallToZero.blank: with no content, or of a blank, it is a blank

**Statement.** A setSmallToZero with no content, or of a blank, is a blank (VALUES-2.3).

```yaml case
principle: VALUES-2.3
name: with no content, or of a blank, it is a blank
doenetML: <p>[<setSmallToZero/>] [<setSmallToZero><math/></setSmallToZero>]</p>
expect: { shows: "[＿] [＿]" }
```

### setSmallToZero.list: given a list, it applies to each entry

**Statement.** Given a list, written inside or by a reference, it gives the list of each entry with
its small numbers made `0` (LISTS-1.9).

```yaml case
principle: LISTS-1.9
name: given a list, each entry
doenetML: |
    <setup><list name="l">0.000000000000001 2</list></setup>
    <p><setSmallToZero>$l</setSmallToZero></p>
    <p><setSmallToZero><list>0.000000000000001 3</list></setSmallToZero></p>
expect: { shows: "0, 2 0, 3" }
expectedFailures:
    cells:
        ref: "#4934"
        reason: "a list is refused: an arity error, or unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<setSmallToZero>$l</setSmallToZero>"'
            - 'after the load: unexpected error cells-unsupported at "<setSmallToZero><list>0.000000000000001 3</list></setSmallToZero>"'
```
