# `<argMin>`

What an `<argMin>` makes: the position of the smallest of its items. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that check it,
run on the JavaScript core and the cells core. An [`<argMax>`](argMax.md) gives the position of the largest.

What it shares with the other list operators is the principles':

- **Its items** are found as a `<list>`'s are, with one type decided at load, or `type` where it is written, which
  converts an item of another value type (LISTS-2.5). Plain text is maths unless `type` says otherwise (TYPES-2.6).
- **Which item is smaller** is LISTS-2.5's: by value where both have one, an item with a numerical value before one with
  none, and by their text where neither has one, as a `<sort>` orders texts (an uppercase letter before every lowercase
  one, sort.ascending). `false` is before `true`.
- **An input written in it** is an error (LISTS-2.5, REFERENCES-1.11); a reference to one is its value (REFERENCES-1.3).

## The position

### argMin.position: the position of its smallest item, counted from 1

**Statement.** An argMin is a number, the position in the order written of the smallest of its items, and of the first of
them when several are equal. A math, an attribute or an index reads it, so `$l[<argMin>$m</argMin>]` is the item of `$l`
where `$m` is smallest. A hidden item counts (LISTS-1.5), and the position changes as the items do.

```yaml case
name: the position of the smallest item, the first of equal ones
doenetML: <p><argMin>3 1 4 1 5</argMin> <argMin>7</argMin>|<argMin>1/2 0.3 2/3</argMin> <argMin>0.5 1/2</argMin>|<argMin>x 2 -Infinity</argMin> <argMin>x 5 a</argMin></p>
expect: { shows: "2 1|2 1|3 2" }
```

```yaml case
name: text beside a component is an item too
principle: LISTS-2.5
doenetML: <p><argMin>3 <math>-1</math></argMin> <argMin><math>4</math> 5 1</argMin></p>
expect: { shows: "2 3" }
expectedFailures:
    js:
        ref: "#4182"
        reason: "text beside a component is ignored, with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected warning doenet-w0015 at "<argMin>3 <math>-1</math></argMin>"'
            - 'after the load: unexpected warning doenet-w0015 at "<argMin><math>4</math> 5 1</argMin>"'
```

```yaml case
name: it is a number, which a math, an attribute and an index read
doenetML: |
    <setup><list name="scores">72 91 65 88</list><list name="names" type="text">Ann Bob Cal Dee</list><argMin name="low">$scores</argMin></setup>
    <p>$low|$names[$low]|$names[<argMin>$scores</argMin>]|<math simplify>$low+1</math>|<sequence length="$low"/></p>
expect:
    shows: "3|Cal|Cal|4|1, 2, 3"
    references: [{ ref: $low.value, value: 3 }]
```

```yaml case
name: texts are ordered by their characters, numbers by size, and false comes before true
doenetML: |
    <setup><list name="l" type="text">pear apple fig</list></setup>
    <p><argMin>$l</argMin> <argMin type="text">pear apple fig</argMin> <argMin type="text">b a C</argMin>|<argMin type="number">3 1 4</argMin>|<argMin type="number">10 9</argMin> <argMin type="text">10 9</argMin>|<argMin type="boolean">true false true</argMin> <argMin><boolean>true</boolean> <boolean>false</boolean></argMin></p>
expect: { shows: "2 2 3|2|2 1|2 2" }
```

```yaml case
name: a reference to a list is its items, beside others too, and a repeat's are its own
principle: LISTS-2.5
doenetML: |
    <setup><list name="l" type="number">30 10</list></setup>
    <p><argMin type="number">$l 5</argMin>|<argMin>$l $l</argMin>|<argMin><repeat for="3 8 2" valueName="v"><number>$v</number></repeat></argMin></p>
expect: { shows: "3|2|3" }
```

```yaml case
name: a hidden item counts, and an extend and a copy have the same position
principle: [LISTS-1.5, REFERENCES-2.4, COPIES-1.1]
doenetML: <p><argMin name="m"><number>3</number> <number hide>1</number></argMin>|<argMin extend="$m"/>|<argMin copy="$m"/></p>
expect: { shows: "2|2|2" }
```

```yaml case
name: an extend applies its own type to the same items
principle: REFERENCES-2.4
doenetML: <p><argMin name="m">10 9</argMin>|<argMin extend="$m" type="text"/></p>
expect: { shows: "2|1" }
expectedFailures:
    js:
        ref: "#5736"
        reason: "the type is ignored"
        fails:
            - 'after the load: shows'
```

```yaml case
name: "a group of several is one item, which can't be compared: an error at the argMin"
principle: LISTS-2.5
doenetML: <argMin><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></argMin><p>c</p>
expect:
    shows: "⟦⟧ c"
    diagnostics:
        - { level: error, marks: <argMin><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></argMin> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' components are read as items, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<argMin><group><number>1</number><number>2</number></group><group><number>3</number><number>4</number></group></argMin>"'
```

```yaml case
name: the position follows an item
doenetML: <mathInput name="a" prefill="4"/><p name="p"><argMin><number>5</number> $a</argMin></p>
expect: { showsOf: [{ name: p, shows: "2" }] }
steps:
    - { do: typeMath, name: a, value: "9", expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: typeMath, name: a, value: "", expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: typeMath, name: a, value: "5", expect: { showsOf: [{ name: p, shows: "1" }] } }
```

```yaml case
name: points are compared as a sort compares them
principle: LISTS-2.5
doenetML: <p><argMin><point>(3,1)</point> <point>(1,2)</point></argMin></p>
expect: { shows: "2" }
```

```yaml case
name: a type that is none of the types is an error, and is read as not written
principle: DIAGNOSTICS-2.8
doenetML: <p><argMin type="moose">2 1</argMin></p>
expect: { shows: "2⟦⟧", diagnostics: [{ level: error, marks: 'type="moose"' }] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "type=\"moose\""'
            - 'after the load: unexpected warning doenet-w0145 at "<argMin type=\"moose\">2 1</argMin>"'
```

## Blanks and no items

### argMin.blank: a blank is no smallest item, and still counts in the position

**Statement.** An argMin skips a blank, though the position counts it (LISTS-2.5). A value with a
blank in it, such as `2+＿`, is skipped too. When every item is a blank there is no position, and it
is a blank too (`＿`), with a warning at it when every item is written as a blank, as with no items
(argMin.nothing-to-search), and an info at load when a value that can change could make it so
(DIAGNOSTICS-2.9).

```yaml case
name: a blank is skipped, and counts in the position
principle: LISTS-2.5
doenetML: <p><argMin><math/> <number>3</number> <number>2</number></argMin>|<argMin><number>3</number> <math/></argMin></p>
expect: { shows: "3|1" }
```

```yaml case
name: a value with a blank in it is skipped as a blank is, and items all written as blanks give a blank, with a warning
principle: [LISTS-2.5, DIAGNOSTICS-2.1]
doenetML: <p><argMin><math>2+()</math> <number>5</number> <number>1</number></argMin>|<argMin><math/></argMin></p>
expect: { shows: "3|＿", diagnostics: [{ level: warning, marks: <argMin><math/></argMin> }] }
expectedFailures:
    cells:
        ref: "#5981"
        reason: "items all written as blanks give 0, with no warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<argMin><math/></argMin>"'
    js:
        ref: "#5981"
        reason: "items all written as blanks give 1, with no warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<argMin><math/></argMin>"'
```

```yaml case
name: a reference that names nothing is a blank item, so it counts in the position
principle: [LISTS-2.5, VALUES-1.2]
doenetML: <p><argMin>3 $nothing 1</argMin></p>
expect: { shows: "3⟦⟧", diagnostics: [{ level: error, marks: $nothing }] }
expectedFailures:
    js:
        ref: "#2857"
        reason: "2: the reference is no item, so it isn't counted"
        fails:
            - 'after the load: shows'
```

```yaml case
name: when every item is a blank it is a blank, with an info at load
principle: DIAGNOSTICS-2.9
doenetML: <mathInput name="a" prefill="3"/><p name="p"><argMin>$a</argMin></p>
expect: { showsOf: [{ name: p, shows: "1" }], diagnostics: &i [{ level: info, marks: <argMin>$a</argMin> }] }
steps:
    - { do: typeMath, name: a, value: "", expect: { showsOf: [{ name: p, shows: "＿" }], diagnostics: *i } }
expectedFailures:
    js:
        ref: "#2768"
        reason: "1, with no info"
        fails:
            - 'after the load: no info at "<argMin>$a</argMin>"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): no info at "<argMin>$a</argMin>"'
    cells:
        ref: "#2768"
        reason: "0, with no info"
        fails:
            - 'after the load: no info at "<argMin>$a</argMin>"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): no info at "<argMin>$a</argMin>"'
```

```yaml case
name: a choice input with nothing chosen is a blank item, so a choice moves no position
principle: [REFERENCES-1.3, LISTS-2.5]
doenetML: <choiceInput name="ci"><choice>b</choice><choice>c</choice></choiceInput><p name="p"><argMin type="text">$ci d a</argMin></p>
expect: { showsOf: [{ name: p, shows: "3" }] }
steps:
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: p, shows: "3" }] } }
expectedFailures:
    js:
        ref: "#5746"
        reason: "the input is no item, so it isn't counted"
        fails:
            - 'after the load: p shows'
```

### argMin.nothing-to-search: with no items, it gives 0, with a warning, or an info when a value decides

**Statement.** An argMin with no items gives `0`, which is no position. It is a warning at the argMin when the
DoenetML shows it has no items (DIAGNOSTICS-2.1), and an info at load when its items come from a value that can
change and could be none (DIAGNOSTICS-2.9), as for an `<indexOf>` (indexOf.nothing-to-search).

```yaml case
name: no items written is a warning
principle: DIAGNOSTICS-2.2
doenetML: <p>a<argMin/>b</p><list name="e" type="number"/><p>c<argMin>$e</argMin>d</p>
expect:
    shows: "a0b c0d"
    diagnostics:
        - { level: warning, marks: <argMin/> }
        - { level: warning, marks: <argMin>$e</argMin> }
expectedFailures:
    js:
        ref: "#4181"
        reason: "no items written is an info, i0049, not a warning"
        fails:
            - 'after the load: no warning at "<argMin/>"'
            - 'after the load: no warning at "<argMin>$e</argMin>"'
            - 'after the load: unexpected info doenet-i0049 at "<argMin/>"'
            - 'after the load: unexpected info doenet-i0049 at "<argMin>$e</argMin>"'
```

```yaml case
name: items from a value that may be none are an info at load
principle: DIAGNOSTICS-2.9
doenetML: <mathInput name="n" prefill="2"/><p name="p"><argMin><sequence length="$n"/></argMin></p>
expect: { showsOf: [{ name: p, shows: "1" }], diagnostics: &i [{ level: info, marks: <argMin><sequence length="$n"/></argMin> }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "0" }], diagnostics: *i } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "length=\"$n\""'
            - 'after the load: no info at "<argMin><sequence length=\"$n\"/></argMin>"'
    cells:
        ref: "#4179"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "<argMin><sequence length=\"$n\"/></argMin>"'
            - 'after step 1 (typeMath): no info at "<argMin><sequence length=\"$n\"/></argMin>"'
```
