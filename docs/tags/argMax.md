# `<argMax>`

What an `<argMax>` makes: the position of the largest of its items. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that check it,
run on the JavaScript core and the cells core.

It is an [`<argMin>`](argMin.md) in every way but which item it finds, so what `argMin.md` states of an argMin's items, type,
result and diagnostics holds of an argMax. The cases here check what a core could do another way.

### argMax.position: the position of its largest item, counted from 1

**Statement.** An argMax is a number, the position in the order written of the largest of its items, and of the first of
them when several are equal. An item with no numerical value comes after every number (LISTS-2.5), so it is
larger: the argMax of `1 x 3` is `2`.

```yaml case
name: the position of the largest item, the first of equal ones
doenetML: <p><argMax>3 1 4 1 5 9 2 9</argMax> <argMax>7</argMax>|<argMax>1/2 0.3 2/3</argMax> <argMax>0.5 1/2</argMax>|<argMax>1 x 3</argMax> <argMax>1 Infinity 5 Infinity</argMax> <argMax>Infinity x 3</argMax></p>
expect: { shows: "6 1|3 1|2 2 2" }
```

```yaml case
name: it is a number, which a math and an index read
doenetML: |
    <setup><list name="scores">72 91 65 88</list><list name="names" type="text">Ann Bob Cal Dee</list><argMax name="best">$scores</argMax></setup>
    <p>$best|$names[$best]|$names[<argMax>$scores</argMax>]|<math simplify>$best+1</math></p>
expect:
    shows: "2|Bob|Bob|3"
    references: [{ ref: $best.value, value: 2 }]
```

```yaml case
name: texts are ordered by their characters, numbers by size, and true comes after false
doenetML: |
    <setup><list name="l" type="text">pear apple fig</list></setup>
    <p><argMax>$l</argMax> <argMax type="text">pear apple fig</argMax> <argMax type="text">b a C</argMax>|<argMax type="number">9 10</argMax> <argMax type="text">9 10</argMax>|<argMax type="boolean">false true false</argMax></p>
expect: { shows: "1 1 1|2 1|2" }
```

```yaml case
name: a reference to a list is its items, beside others too
principle: LISTS-2.5
doenetML: |
    <setup><list name="l" type="number">5 6</list><list name="n" type="text">Ann Bob</list></setup>
    <p><argMax type="number">$l 9 1</argMax>|<argMax type="text">$n Z</argMax>|<argMax>$l $l</argMax></p>
expect: { shows: "3|3|2" }
```

```yaml case
name: the position follows an item
doenetML: <mathInput name="a" prefill="4"/><p name="p"><argMax><number>5</number> $a</argMax></p>
expect: { showsOf: [{ name: p, shows: "1" }] }
steps:
    - { do: typeMath, name: a, value: "9", expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: typeMath, name: a, value: "5", expect: { showsOf: [{ name: p, shows: "1" }] } }
```

```yaml case
name: an argMax made from an argMin is an error, as an extend or a copy
principle: [REFERENCES-2.2, COPIES-2.2]
doenetML: <setup><argMin name="m">1 2</argMin></setup><p><argMax extend="$m"/>|<argMax copy="$m"/></p>
expect:
    shows: "⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: <argMax extend="$m"/> }
        - { level: error, marks: <argMax copy="$m"/> }
expectedFailures:
    js:
        ref: "#5741"
        reason: "the argMin's result, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<argMax extend=\"$m\"/>"'
            - 'after the load: no error at "<argMax copy=\"$m\"/>"'
```

### argMax.blank: a blank is no largest item, and no items gives 0

**Statement.** As an argMin does (argMin.blank, argMin.nothing-to-search), an argMax skips a blank, though a `<sort>` puts it
last, and is a blank when every item is. With no items it gives `0`, with a warning when the DoenetML shows it.

```yaml case
name: a blank is skipped, though a sort puts it last, and counts in the position
principle: LISTS-2.5
doenetML: <p><argMax><number>3</number> <math/></argMax>|<argMax><math/> <number>3</number></argMax>|<argMax><number>1</number> <math/> <number>3</number></argMax></p>
expect: { shows: "1|2|3" }
expectedFailures:
    js:
        ref: "#2768"
        reason: "a blank is taken as the largest"
        fails:
            - 'after the load: shows'
```

```yaml case
name: a value with a blank in it is skipped as a blank is, and items all written as blanks give a blank, with a warning
principle: [LISTS-2.5, DIAGNOSTICS-2.1]
doenetML: <p><argMax><math>2+()</math> <number>5</number> <number>1</number></argMax>|<argMax><math/></argMax></p>
expect: { shows: "2|＿", diagnostics: [{ level: warning, marks: <argMax><math/></argMax> }] }
expectedFailures:
    cells:
        ref: "#5981"
        reason: "items all written as blanks give 0, with no warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<argMax><math/></argMax>"'
    js:
        ref: "#5981"
        reason: "a value with a blank is the largest, and items all written as blanks give 1, with no warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<argMax><math/></argMax>"'
```

```yaml case
name: when every item is a blank it is a blank, with an info at load
principle: DIAGNOSTICS-2.9
doenetML: <mathInput name="a" prefill="3"/><p name="p"><argMax>$a</argMax></p>
expect: { showsOf: [{ name: p, shows: "1" }], diagnostics: &i [{ level: info, marks: <argMax>$a</argMax> }] }
steps:
    - { do: typeMath, name: a, value: "", expect: { showsOf: [{ name: p, shows: "＿" }], diagnostics: *i } }
expectedFailures:
    js:
        ref: "#2768"
        reason: "1, with no info"
        fails:
            - 'after the load: no info at "<argMax>$a</argMax>"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): no info at "<argMax>$a</argMax>"'
    cells:
        ref: "#2768"
        reason: "0, with no info"
        fails:
            - 'after the load: no info at "<argMax>$a</argMax>"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): no info at "<argMax>$a</argMax>"'
```

```yaml case
name: no items written is a warning
principle: DIAGNOSTICS-2.2
doenetML: <p>a<argMax/>b</p>
expect: { shows: "a0b", diagnostics: [{ level: warning, marks: <argMax/> }] }
expectedFailures:
    js:
        ref: "#4181"
        reason: "no items written is an info, i0049, not a warning"
        fails:
            - 'after the load: no warning at "<argMax/>"'
            - 'after the load: unexpected info doenet-i0049 at "<argMax/>"'
```
