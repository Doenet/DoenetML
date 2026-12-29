# `<indexOf>`

What an `<indexOf>` makes: for each value of its `target`, the position of the first of its items
equal to it, or `0`. This is a tag spec ([README](README.md)): each statement has an id from what
it says, and under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with the other list operators is the principles':

- **A target that isn't among the items** gives `0` (LISTS-2.12).
- **Its items** are found as a `<list>`'s are, with one type decided at load, and compare as
  LISTS-2.5 says: by value where both have one (`1/2` equals `0.5`), else by their text; a blank
  equals nothing, and so does `NaN`, another `NaN` included. Plain text is maths, as its target is, unless `type` says otherwise (TYPES-2.6),
  and a `type` written converts an item of another value type, as on a `<list>` (LISTS-2.5).
  A `<group>` of several components is one item, which can't be compared: an error at the indexOf
  (LISTS-2.5).
- **Its result** follows how `target` is written: one number for a target of one value, which a
  math, a boolean or an index reads (`$l[$io]`), and a list for several values or a reference to a
  collection (LISTS-1.3).

## The positions

### indexOf.first-position: the position of the first item equal to the target, counted from 1

**Statement.** An indexOf gives the position, counted from 1 in the order written, of the first
of its items equal to the target. A target that is no item gives `0`. With `type="text"` the items
and the target are texts, equal only when they are the same text, case included; with
`type="boolean"`, booleans. Its items are
the values written, text beside a component included, and the values a list or repeat among them
makes (LISTS-2.5).
A target that is `NaN`, a number with no value, equals nothing, an item that is `NaN` included, so
it gives `0` (LISTS-2.5, decided on #3250).

```yaml case
name: the first position of an equal item, counted from 1
doenetML: <p><indexOf target="3">1 3 5 3</indexOf> <indexOf target="1/2">0.5 1</indexOf> <indexOf target="b">a b c</indexOf></p>
expect: { shows: "2 1 2" }
```

```yaml case
principle: LISTS-2.5
name: a NaN target equals no item, an item that is NaN included, so it gives 0
doenetML: <setup><number name="n">x</number></setup><p name="p"><indexOf target="$n">$n y</indexOf> <indexOf target="$n">1 $n</indexOf></p>
expect: { showsOf: [{ name: p, shows: "0 0" }] }
expectedFailures:
    cells:
        ref: "#4342"
        reason: "a NaN target is found where it is the first item: 1 0"
        fails:
            - "after the load: p shows"
```

```yaml case
name: texts are equal only when they are the same text
doenetML: <p><indexOf type="text" target="Cal">Ann Bob Cal</indexOf> <indexOf type="text" target="B">a b</indexOf></p>
expect: { shows: "3 0" }
```

```yaml case
name: booleans with type boolean
doenetML: <p><indexOf type="boolean" target="true"><boolean>false</boolean><boolean>true</boolean></indexOf></p>
expect: { shows: "2" }
```

```yaml case
principle: LISTS-2.5
name: a blank is equal to nothing, and still counts in the position
doenetML: <p><indexOf target="3"><math/><number>3</number></indexOf> <indexOf target="1"><math/><number>3</number></indexOf></p>
expect: { shows: "2 0" }
```

```yaml case
principle: LISTS-2.5
name: values written beside a component are items too
doenetML: <p><indexOf target="2"><number>5</number> 2</indexOf></p>
expect: { shows: "2" }
expectedFailures:
    js:
        ref: "#4182"
        reason: "text beside a component is ignored, with w0015"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0015 at "<indexOf target=\"2\"><number>5</number> 2</indexOf>"'
```

```yaml case
principle: LISTS-2.5
name: the values a repeat makes are items
doenetML: <p><indexOf target="2"><repeatForSequence length="3" valueName="v"><number>$v</number></repeatForSequence></indexOf></p>
expect: { shows: "2" }
```

```yaml case
name: a position reads another list's entry by an index
doenetML: |
    <setup>
        <list type="text" name="symbols">H He Li Be</list>
        <list type="number" name="masses">1.008 4.003 6.94 9.012</list>
        <indexOf name="which" type="text" target="Li">$symbols</indexOf>
    </setup>
    <p>$masses[$which]</p>
expect: { shows: "6.94" }
```

```yaml case
principle: LISTS-2.4
name: a group of one stands for its component
doenetML: <p><indexOf target="2"><group><number>2</number></group><number>3</number></indexOf></p>
expect: { shows: "1" }
```

```yaml case
principle: LISTS-2.5
name: "a group of several is one item, which can't be compared: an error at the indexOf"
doenetML: <indexOf target="2"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></indexOf><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <indexOf target="2"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></indexOf> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<indexOf target=\"2\"><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></indexOf>"'
```

```yaml case
name: true is found among maths as any word is
principle: TYPES-2.6
doenetML: <p><indexOf target="true">a true</indexOf> <indexOf target="hello">a hello</indexOf> <indexOf target="b">a b</indexOf></p>
expect: { shows: "2 2 2" }
expectedFailures:
    cells:
        ref: "#5253"
        reason: "0: true is not found among maths"
        fails:
            - "after the load: shows"
```

### indexOf.targets: one position for each target, in the order of the targets

**Statement.** A `target` of several values, or a reference to a collection, gives one position
for each of its values, in their order, so `target="$wanted"` gives a position for each entry of
`wanted`; a `target` of one value gives one number (LISTS-1.3).

```yaml case
name: one position for each target
doenetML: <list type="text" name="wanted">Cal Ann Eve</list><p><indexOf type="text" target="$wanted">Ann Bob Cal Dee</indexOf></p><p><indexOf target="3 1">1 3 5</indexOf></p>
expect: { shows: "Cal, Ann, Eve 3, 1, 0 2, 1" }
```

```yaml case
name: a target written with a space is two targets, and a text referenced is one
doenetML: <setup><text name="w">New York</text></setup><p><indexOf type="text" target="New York"><text>Boston</text><text>New York</text></indexOf> <indexOf type="text" target="$w"><text>Boston</text><text>New York</text></indexOf></p>
expect: { shows: "0, 0 2" }
```

```yaml case
name: an empty list of targets gives no positions
doenetML: <setup><list name="none"/></setup><p>a<indexOf target="$none">1 2</indexOf>b</p>
expect: { shows: "ab" }
```

```yaml case
name: an empty target is an empty list of targets, and gives nothing, with no diagnostic
doenetML: <p>a<indexOf target="">1 2</indexOf>b</p>
expect: { shows: "ab" }
```

## As the document runs

### indexOf.follows: the positions follow the target and the items

**Statement.** When the target or an item changes, the positions are found again. A target that
is a blank equals no item, so it gives `0`.

```yaml case
name: the position follows the target, and a blank target gives 0
doenetML: <mathInput name="t" prefill="3"/><list type="number" name="l">1 3 5</list><setup><indexOf name="i" target="$t">$l</indexOf></setup><p>$i</p>
expect: { shows: "[3] 1, 3, 5 2" }
steps:
    - do: typeMath
      name: t
      value: "4"
      expect: { shows: "[4] 1, 3, 5 0" }
    - do: typeMath
      name: t
      value: "5"
      expect: { shows: "[5] 1, 3, 5 3" }
    - do: typeMath
      name: t
      value: ""
      expect: { shows: "[] 1, 3, 5 0" }
```

```yaml case
name: the position follows the items
doenetML: <mathInput name="mi" prefill="2"/><p><indexOf target="7">1 $mi 7</indexOf></p>
expect: { shows: "[2] 3" }
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect: { shows: "[7] 2" }
```

## Diagnostics

### indexOf.nothing-to-search: with no items, it gives 0, with a warning, or an info when a value decides

**Statement.** An indexOf with no items gives `0` for each target, which is no position. It is a
warning at the indexOf when the DoenetML shows it has no items, and an info when its items come from
a value that can change and could be none (DIAGNOSTICS-2.9).

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a warning
doenetML: <p>a<indexOf target="2"/>b</p><list name="e"/><p>c<indexOf target="2">$e</indexOf>d</p>
expect:
    shows: "a0b c0d"
    diagnostics:
        - { level: warning, marks: <indexOf target="2"/> }
        - { level: warning, marks: <indexOf target="2">$e</indexOf> }
expectedFailures:
    js:
        ref: "#4181"
        reason: "no items written is an info, i0049, not a warning"
        fails:
            - 'after the load: no warning at "<indexOf target=\"2\"/>"'
            - 'after the load: no warning at "<indexOf target=\"2\">$e</indexOf>"'
            - 'after the load: unexpected info doenet-i0049 at "<indexOf target=\"2\"/>"'
            - 'after the load: unexpected info doenet-i0049 at "<indexOf target=\"2\">$e</indexOf>"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: items from an input, which may be none, are an info at load
doenetML: <mathInput name="mi" list prefill="1"/><p>c<indexOf target="2">$mi</indexOf>d</p>
expect: { shows: "[1] c0d", diagnostics: [{ level: info, marks: <indexOf target="2">$mi</indexOf> }] }
steps:
    - do: typeMath
      name: mi
      value: ""
      expect:
          shows: "[] c0d"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: no info at "<indexOf target=\"2\">$mi</indexOf>"'
    cells:
        ref: "#4179"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<indexOf target=\"2\">$mi</indexOf>"'
```

### indexOf.no-target: with no `target`, it is an error

**Statement.** An indexOf can't work without a `target`: one with none written is an error at the
indexOf, with an error box in its place (DIAGNOSTICS-2.1). A `target` written with no value isn't this:
the error is at the attribute (ATTRIBUTES-1.1), once (DIAGNOSTICS-2.4), and the indexOf gives `0`.

```yaml case
name: no target is an error at the tag, an error box in its place
doenetML: <p><indexOf>1 3 5</indexOf></p>
expect:
    shows: ⟦⟧
    diagnostics:
        - { level: error, marks: <indexOf>1 3 5</indexOf> }
expectedFailures:
    js:
        ref: "#5235"
        reason: "0, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<indexOf>1 3 5</indexOf>"'
            - 'after the load: unexpected warning doenet-w0134 at "<indexOf>1 3 5</indexOf>"'
    cells:
        ref: "#5235"
        reason: "0, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<indexOf>1 3 5</indexOf>"'
            - 'after the load: unexpected warning doenet-w0134 at "<indexOf>1 3 5</indexOf>"'
```

```yaml case
principle: ATTRIBUTES-1.1
name: a target written with no value is an error at it, and nothing more
doenetML: |
    <list type="number" name="l">100 300</list>
    <p name="p"><indexOf name="io" target>$l</indexOf></p>
expect: { showsOf: [{ name: p, shows: "0⟦⟧" }], diagnostics: [{ level: error, marks: target }] }
expectedFailures:
    js:
        ref: "#5065"
        reason: "an error at the whole tag, an error box in place of the indexOf"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "target"'
            - 'after the load: unexpected error doenet-e0072 at "<indexOf name=\"io\" target>$l</indexOf>"'
    cells:
        ref: "#5065"
        reason: "read as written empty: an empty list of positions, with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "target"'
```
