# `<repeat>`

What a `<repeat>` does on its own: what its `for` takes as items, what `type` does, what it makes of
a `for` in error, what its value and index are and whether they take a change, what is read from a
repeat whose iterations each hold one value, how a change in an iteration travels back through its
template, and `isResponse`. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `repeat.for`, and under it the cases that check it, run on the JavaScript core and the
cells core.

What every repeat does, `<repeatForSequence>` too, is stated by the principles, and checked there,
with repeats among their cases; a statement here names the principle:

- the content is written once per item, `$v` the item and `$i` its index in each iteration, and any
  other reference keeps the meaning it has where it is written, a reference inside an item too
  (REPEATS-1.1);
- `$r[k]` is iteration k and `$r[k].x` the `x` inside it, with one index per level of nested
  repeats (REPEATS-1.2); names written inside an iteration are reached only through the repeat
  (NAMES-1.4);
- a shorter repeat withholds its extra iterations, and a longer one brings them back with the
  reader's work, through a reload too (REPEATS-1.3, SAVING-1.1);
- the items of a `for` have one type, decided at load, an error at the `for` otherwise, and a name
  after `$v` names what every item declares (REPEATS-2.1, CHOICES-1.5);
- the iterations, when they each hold one value, show separated by commas (LISTS-1.1);
- a value or index from a generated list is fixed (INHERITANCE-2.3), and a change to what an
  iteration shows travels back to what the author or reader set (INTERACTION-1.2, INTERACTION-1.3,
  INTERACTION-2.2);
- `<repeat extend="$r"/>` and `$r` are the repeat again, and its `for` or children written on the
  extend are errors (REFERENCES-1.9); a `copy` rebuilds it from its DoenetML, with its attributes
  replaced as written (COPIES-1.9) and children written inside added to every iteration
  (COPIES-1.10, COPIES-1.12); a `copyWithState` starts from the reader's work (COPIES-1.2);
- `hide` on a repeat, or on a container of it, hides every iteration (INHERITANCE-1.5);
- what is random after a repeat draws the same whatever the repeat holds (CHOICES-1.7);
- how a repeat is built, as one list or as components, never shows (LISTS-2.2).

A result reads as the principle cases do: `shows` is what the document shows, which ignores spaces,
and a reference check is a reference's exact `value`.

## The items

### repeat.for: `for` takes literal text, references and lists, one iteration per item in order

**Statement.** The items of a repeat's `for` are found as a `<sort>`'s children are (LISTS-2.5):
literal text is cut into items by LISTS-1.6's rule; a reference to a list, a `<sequence>`, a
`<collect>`, a `<select>` or another repeat gives one item per entry, option or iteration; a
reference to a `<group>` or an iteration that holds one component stands for that component, and one
that holds several is one item; anything else a reference names is one item. A `for` may mix these,
and its items are then the items of each, in the order written. The repeat writes its template once
per item, in that order (REPEATS-1.1). When what `for` reads changes, the iterations follow: each
iteration's `$v` is the item now at its place.

```yaml case
name: a list in for is its items, in place, as often as it is written
doenetML: |
    <list name="l">1 2 3</list><math name="m7">7</math><math name="m8">8</math>
    <p><repeat for="$l $m8 $m7 $l" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
expect:
    {
        shows: "1, 2, 3 7 8 (1,1), (2,2), (3,3), (4,8), (5,7), (6,1), (7,2), (8,3)",
    }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a for of several references and no literal is cells-unsupported: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$l $m8 $m7 $l\"'
```

```yaml case
name: a group holding one list stands for the list among other items
doenetML: |
    <setup><list name="ml">1 2</list><group name="g"><list>3 4</list></group><sequence name="s" from="5" to="6" /><number name="n7">7</number><math name="m8">8</math></setup>
    <p><repeat for="$ml $g $s $n7 $m8 9" valueName="n"><number>$n^2</number></repeat></p>
expect: { shows: "1, 4, 9, 16, 25, 36, 49, 64, 81" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a group of one list in for is cells-list-of-lists, and the other items come out wrong"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-list-of-lists at "$g"'
```

```yaml case
name: a group holding one repeat stands for the repeat
doenetML: |
    <setup><group name="g"><repeat for="4 5" valueName="x"><math>$x</math></repeat></group></setup>
    <p><repeat for="$g" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
expect: { shows: "(1,4), (2,5)" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a group of one repeat in for is cells-unsupported: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$g\"'
```

```yaml case
name: a list whose entries are references gives their values
doenetML: |
    <math name="a">3</math><math name="b">1</math><setup><list name="c">$a $b 5</list></setup>
    <p><repeat for="$c" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
expect: { shows: "3 1 (1,3), (2,1), (3,5)" }
```

```yaml case
name: a list of each type gives values of its type
doenetML: |
    <setup><list name="ml">x y</list><list name="tl" type="text">dog cat</list><list name="nl">1 2</list><list name="bl" type="boolean">true false</list></setup>
    <p><repeat valueName="v" for="$ml"><math simplify>2$v</math></repeat></p>
    <p><repeat valueName="v" for="$nl"><number>$v + 1</number></repeat></p>
    <p><repeat valueName="v" for="$tl"><text>Hello $v!</text></repeat></p>
    <p><repeat valueName="v" for="$bl"><boolean>not $v</boolean></repeat></p>
expect: { shows: "2x, 2y 2, 3 Hello dog!, Hello cat! false, true" }
expectedFailures:
    cells:
        ref: "#3818"
        reason: "a number made from a value of an untyped list is off: $v + 1 over 1 2 shows 3, 4"
        fails:
            - "after the load: shows"
```

```yaml case
name: the iterations follow a for whose lists change length
doenetML: |
    <mathInput name="n" prefill="2" /><mathInput name="m" prefill="0" />
    <setup><sequence name="s" length="$n" /><sequence name="s10" length="$m" from="10" /></setup>
    <p><repeat for="0 $s $s10" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
expect: { shows: "[2] [0] (1,0), (2,1), (3,2)" }
steps:
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] [0] (1,0)" } }
    - {
          do: typeMath,
          name: m,
          value: "2",
          expect: { shows: "[0] [2] (1,0), (2,10), (3,11)" },
      }
    - {
          do: typeMath,
          name: n,
          value: "1",
          expect: { shows: "[1] [2] (1,0), (2,1), (3,10), (4,11)" },
      }
    - { do: reload, expect: { shows: "[1] [2] (1,0), (2,1), (3,10), (4,11)" } }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "a bare $s in for is cells-no-default-prop: an error box in place of the iterations"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<repeat for=\"0 $s $s10\"'
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): unexpected error cells-no-default-prop"
            - "after step 2 (typeMath): shows"
            - "after step 2 (typeMath): unexpected error cells-no-default-prop"
            - "after step 3 (typeMath): shows"
            - "after step 3 (typeMath): unexpected error cells-no-default-prop"
            - "after step 4 (reload): shows"
            - "after step 4 (reload): unexpected error cells-no-default-prop"
```

```yaml case
name: a group holding a repeat gives its iterations as items, as they change
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><group name="g"><repeatForSequence length="$n" valueName="j"><math>$j</math></repeatForSequence></group></setup>
    <p><repeat for="$g" valueName="v" indexName="i">[$i: $v]</repeat></p>
expect: { shows: "[1] [1: 1]" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] [1: 1], [2: 2], [3: 3]" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a group in for is cells-unsupported: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$g\"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$g\"'
```

```yaml case
principle: REPEATS-2.1
name: an item of several from another repeat follows what it holds
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><repeat name="s" for="1 2" valueName="k"><math name="P">$k</math><conditionalContent><case condition="$n=1"><math>9</math></case></conditionalContent></repeat></setup>
    <p><repeat for="$s" valueName="d" name="r">[$d / $d.P]</repeat></p>
    <p>$r[2].d</p>
expect: { shows: "[1] [19 / 1], [29 / 2] 29" }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [1 / 1], [2 / 2] 2" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] [19 / 1], [29 / 2] 29" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a for that is another repeat is cells-unsupported and $d.P cells-unknown-prop: an error box, $r[2].d a blank"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$s\"'
            - 'after the load: unexpected error cells-unknown-prop at "$d.P"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$s\"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$d.P"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$s\"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$d.P"'
```

```yaml case
name: a repeat over a repeat of points goes over the points
principle: repeat.read-as-list
doenetML: |
    <graph><repeatForSequence name="r" from="1" to="3" indexName="i"><point>($i, $i + 2)</point></repeatForSequence></graph>
    <p><repeat for="$r" valueName="ev">$ev.x</repeat></p>
    <p><sum><repeat for="$r" valueName="ev">$ev.y</repeat></sum></p>
expect:
    shows: "[graph] 1, 2, 3 12"
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a repeat whose for is another repeat is cells-unsupported, and $ev.x, $ev.y are cells-unknown-prop: an error box and NaN"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$r\" valueName=\"ev\">$ev.x'
            - 'after the load: unexpected error cells-unknown-prop at "$ev.x"'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$r\" valueName=\"ev\">$ev.y'
            - 'after the load: unexpected error cells-unknown-prop at "$ev.y"'
```

```yaml case
name: a property whose value is a list gives one item per entry
doenetML: |
    <setup>
      <function name="f" variables="s i">(s - 0.1 s i, i + 0.1 s i - i/2)</function>
      <functionIterates name="it" function="$f" initialValue="(9, 1)" numIterates="3" />
    </setup>
    <graph><repeat name="r" for="$it.allIteratesWithInitial" valueName="x" indexName="i"><point name="P">($i - 1, $x[1])</point></repeat></graph>
    <p>$r[1].P $r[2].P $r[4].P</p>
expect:
    shows: "[graph: point, point, point, point] (0, 9) (1, 8.1) (3, 5.69)"
```

```yaml case
name: a reference to an authored list gives one iteration per entry
doenetML: <setup><list name="terms">2 4 6</list><number name="deltat">2</number></setup><p><repeat for="$terms" valueName="v"><math simplify="numbers">$v/$deltat</math></repeat></p>
expect: { shows: "1, 2, 3" }
```

```yaml case
name: the iterations follow a property whose value is a list as it grows
doenetML: <setup><function name="f" variables="u v">(u+1, 2v)</function><functionIterates name="it" function="$f" initialValue="(0,1)" numIterates="$n" /></setup><mathInput name="n" prefill="3" /><p><repeat name="r" for="$it.allIteratesWithInitial" valueName="x" indexName="i"><number>$x[2] + $i</number></repeat></p><p>$r[2]</p>
expect: { shows: "[3] 2, 4, 7, 12 4" }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 2, 4, 7, 12, 21 4" }
```

```yaml case
name: a collect gives one item per component it collects
doenetML: |
    <graph name="g"><point>(1,2)</point><point>(3,4)</point></graph>
    <collect name="c" from="$g" componentType="point" hide/>
    <p><repeat for="$c" valueName="v" indexName="i">[$i: $v.y]</repeat></p>
expect: { shows: "[graph: point, point] [1: 2], [2: 4]" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a for that is a collect is cells-unsupported, and $v.y cells-unknown-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$c\"'
            - 'after the load: unexpected error cells-unknown-prop at "$v.y"'
```

```yaml case
name: a select of several gives one item per option selected
doenetML: |
    <setup><select name="s" numToSelect="2"><option><math>5</math></option><option><math>5</math></option></select></setup>
    <p><repeat name="r" for="$s" valueName="v" indexName="i">[$i: $v]</repeat> $r.numItems</p>
expect: { shows: "[1: 5], [2: 5] 2" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a for that is a select of several is cells-banned (it needs an index): an error box, and numItems a blank"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<repeat name=\"r\" for=\"$s\"'
```

### repeat.type: `type` says how to read literal text in `for`, and types every item when written

**Statement.** Literal text in `for` is read as maths unless `type` says otherwise (TYPES-2.6): with
`type="text"` each piece is a text, with `type="number"` a number, with `type="boolean"` a boolean.
When `type` is written, every item of `for` is of that type (REPEATS-2.1): an item of a type that
reads as it (an integer, a number or a math, as one type) is read as it, so a math item of a repeat
with `type="number"` is a number (`1/4` is `0.25`); an item of another type is the error of
REPEATS-2.1.

```yaml case
name: literal text is maths unless type says numbers or texts
doenetML: |
    <repeat type="math" for="ab" valueName="x"><math simplify>$x/a</math></repeat>
    <repeat type="number" for="5 6" valueName="x"><number>$x+1</number></repeat>
    <repeat type="text" for="hello" valueName="x"><text>$x!</text></repeat>
    <repeat for="x^2" valueName="x"><math simplify>$x/x</math></repeat>
    <p><repeat for="1/4" valueName="x">$x</repeat>|<repeat for="1/4" type="number" valueName="x">$x</repeat>|<repeat for="1/4" type="text" valueName="x">$x</repeat></p>
expect: { shows: 'b 6, 7 hello! x \frac{1}{4}|0.25|1/4' }
```

```yaml case
name: literal text typed boolean is booleans, and the same text untyped is maths
doenetML: <p><repeat type="boolean" for="true false" valueName="x"><boolean>not $x</boolean></repeat></p><p><repeat for="true false" valueName="x">$x</repeat></p>
expect: { shows: "false, true t r u e, f a l s e" }
```

```yaml case
name: a math typed number is a number
doenetML: <setup><list name="ml" type="math">1/4 3</list></setup><p><repeat for="$ml" type="number" valueName="v">$v</repeat></p>
expect: { shows: "0.25, 3" }
expectedFailures:
    cells:
        ref: "#3826"
        reason: "type on a repeat is cells-unsupported-attribute: the maths are shown, with an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<repeat for=\"$ml\" type=\"number\"'
```

```yaml case
name: the entries of a math sequence typed number are numbers
doenetML: <setup><sequence name="sm" type="math" from="1/4" to="2"/></setup><p><repeat for="$sm" type="number" valueName="v">$v</repeat></p>
expect: { shows: "0.25, 1.25" }
expectedFailures:
    cells:
        ref: "#3826"
        reason: "type on a repeat is cells-unsupported-attribute, and the iterations show 0, 1"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<repeat for=\"$sm\" type=\"number\"'
```

```yaml case
principle: REPEATS-2.1
name: a number in a for typed text is an error at for
doenetML: <setup><number name="n">3</number></setup><p><repeat for="2 $n" type="text" valueName="v">[$v]</repeat></p><p><repeat for="$n" type="text" valueName="v">[$v]</repeat></p>
expect:
    shows: "⟦e0081⟧ ⟦e0081⟧"
    diagnostics:
        - { level: error, marks: for="2 $n", code: doenet-e0081 }
        - { level: error, marks: for="$n", code: doenet-e0081 }
expectedFailures:
    cells:
        ref: "#3826"
        reason: 'no error: for="2 $n" shows [2], [number] (the tag''s name as text), and for="$n" is cells-unsupported'
        fails:
            - "after the load: shows"
            - 'after the load: no error at "for=\"2 $n\""'
            - 'after the load: no error at "for=\"$n\""'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$n\" type=\"text\"'
```

```yaml case
principle: VALUES-1.4
name: a written type types every item though the load can't read the for
doenetML: <group name="g"><boolean>true</boolean></group><collect name="c" from="$g"/><repeat for="$c" type="boolean" valueName="v"><p><number>$v+1</number></p></repeat><repeat for="$c" type="math" valueName="v"><sort>$v <text>hi</text></sort></repeat>
expect:
    shows: "true"
    diagnostics:
        - {
              level: warning,
              marks: <collect name="c" from="$g"/>,
              code: doenet-w0252,
          }
        - { level: warning, marks: $v, code: doenet-w0203 }
        - {
              level: error,
              marks: <sort>$v <text>hi</text></sort>,
              code: doenet-e0076,
          }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a collect without componentType is an error (cells-bad-collect), and a for that is a collect is cells-unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<collect name=\"c\" from=\"$g\"/>"'
            - 'after the load: no warning at "$v"'
            - 'after the load: no error at "<sort>$v <text>hi</text></sort>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect name=\"c\" from=\"$g\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$c\" type=\"boolean\"'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$c\" type=\"math\"'
```

### repeat.for-error: a `for` in error makes no iterations

**Statement.** When the items of `for` can't be one type (REPEATS-2.1), the repeat makes no
iterations: its error box is shown in place of them, the error is reported once, at `for`, and
`$r.numItems` is a blank, as a `<sort>` in error's is.

```yaml case
principle: REPEATS-2.1
name: a math input and a text input in for are two types, and the repeat has no items
doenetML: <mathInput name="mi" prefill="7"/><textInput name="ti" prefill="a"/><p><repeat name="r" for="$mi $ti" valueName="v">[$v]</repeat></p><p>$r.numItems</p>
expect:
    shows: "[7] [a] ⟦e0081⟧ ＿"
    diagnostics:
        - { level: error, marks: for="$mi $ti", code: doenet-e0081 }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a for of several references is cells-unsupported: an error at the repeat, not at for"
        fails:
            - 'after the load: no error at "for=\"$mi $ti\""'
            - 'after the load: unexpected error cells-unsupported at "<repeat name=\"r\" for=\"$mi $ti\"'
```

```yaml case
principle: REPEATS-2.1
name: a select of a math and a text is two types
doenetML: <setup><select name="s"><option><math>1</math></option><option><text>a</text></option></select></setup><p><repeat for="$s" valueName="v">[$v]</repeat></p>
expect:
    shows: "⟦e0081⟧"
    diagnostics:
        - { level: error, marks: for="$s", code: doenet-e0081 }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a select of options of two types is cells-unsupported: an error at the repeat, not at for"
        fails:
            - 'after the load: no error at "for=\"$s\""'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$s\"'
```

```yaml case
principle: REPEATS-2.1
name: a point and a line are two types
doenetML: <setup><point name="A">(1,2)</point><line name="l" through="(0,0) (1,1)"/></setup><p><repeat for="$A $l" valueName="v">[$v]</repeat></p>
expect:
    shows: "⟦e0081⟧"
    diagnostics:
        - { level: error, marks: for="$A $l", code: doenet-e0081 }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a for of several references is cells-unsupported: an error at the repeat, not at for"
        fails:
            - 'after the load: no error at "for=\"$A $l\""'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$A $l\"'
```

```yaml case
principle: REPEATS-2.1
name: a group of several and a literal are content and a math
doenetML: <setup><group name="g"><point>(1,2)</point><number>3</number></group></setup><p><repeat for="$g 3" valueName="v">[$v]</repeat></p>
expect:
    shows: "⟦e0081⟧"
    diagnostics:
        - { level: error, marks: for="$g 3", code: doenet-e0081 }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a group in a for of several references is cells-no-default-prop at the repeat, not an error at for"
        fails:
            - 'after the load: no error at "for=\"$g 3\""'
            - 'after the load: unexpected error cells-no-default-prop at "<repeat for=\"$g 3\"'
```

### repeat.num-items: `numItems` is the number of iterations

**Statement.** `$r.numItems` is the number of iterations the repeat shows, following its `for`. A
repeat's own properties are `numItems` and those every component has; any other name or property
right after the repeat, with no index, names nothing: an error at the reference (LISTS-2.3).

```yaml case
name: numItems follows the for as it changes
doenetML: |
    <mathInput name="n" prefill="0"/><sequence name="s" length="$n" hide/>
    <repeat name="r" for="$s" valueName="v"><p>$v</p></repeat><p>$r.numItems</p>
expect: { shows: "[0] 0" }
steps:
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] 1 2 2" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1 1" } }
```

```yaml case
name: numItems counts the items of a mixed for, not what each iteration holds
doenetML: |
    <setup><list name="l">1 2</list></setup>
    <repeat name="r" for="$l 7" valueName="v"><text>a</text><math>$v</math></repeat><p>$r.numItems</p>
expect: { shows: "a1, a2, a7 3" }
```

```yaml case
name: a repeat's hide and fixed are its own
doenetML: <repeat name="r" for="1 2" valueName="v" hide fixed><math>$v</math></repeat><p>[$r.hide] [$r.fixed]</p>
expect:
    shows: "[true] [true]"
    diagnostics: []
expectedFailures:
    cells:
        ref: "#3852"
        reason: "a repeat's hide reads as a number: $r.hide shows 1"
        fails:
            - "after the load: shows"
```

```yaml case
name: a property after a repeat with no index names nothing, an error
doenetML: <repeat name="r" for="1 2" valueName="v"><point name="P">($v, 0)</point></repeat><p>$r.x</p>
expect:
    shows: (1, 0), (2, 0) ⟦w0200⟧
    diagnostics:
        - { level: error, marks: $r.x, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$r.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.x"'
```

## The value and the index

### repeat.value-takes-change: a value from literal text or an authored list takes a change

**Statement.** A repeat's value comes from an item of its `for`. An item written as literal text in
`for`, or an entry of a list the author wrote, isn't fixed (INHERITANCE-2.3): a change to `$v` in an
iteration, from an input bound to it, an `<updateValue>` or a drag of what reads it, goes to that
item, and every reference to it follows. An item from a generated list (a `<sequence>`, a selection
or a sampler) is fixed, and the change is refused (INHERITANCE-2.3).

```yaml case
name: a value from literal text takes a change
doenetML: <repeat name="r" for="1 2" valueName="v"><mathInput name="mi">$v</mathInput> <math>$v</math></repeat>
expect: { shows: "[1] 1, [2] 2" }
steps:
    - {
          do: typeMath,
          name: "r[2].mi",
          value: "4",
          expect: { shows: "[1] 1, [4] 4" },
      }
    - { do: reload, expect: { shows: "[1] 1, [4] 4" } }
expectedFailures:
    cells:
        ref: "#3819"
        reason: "the value from literal text is fixed: the typed 4 snaps back to 2"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (reload): shows"
```

```yaml case
name: a value from an authored list takes a change, and the list follows
doenetML: <list name="l">1 2</list><repeat name="r" for="$l" valueName="v"><mathInput name="mi">$v</mathInput></repeat>
expect: { shows: "1, 2 [1], [2]" }
steps:
    - {
          do: typeMath,
          name: "r[2].mi",
          value: "4",
          expect: { shows: "1, 4 [1], [4]" },
      }
    - { do: reload, expect: { shows: "1, 4 [1], [4]" } }
expectedFailures:
    cells:
        ref: "#3462"
        reason: "the list entry the change wrote is lost at the reload"
        fails:
            - "after step 2 (reload): shows"
```

```yaml case
name: a value from a sequence is fixed
doenetML: <sequence name="s" length="2" hide/><repeat name="r" for="$s" valueName="v"><mathInput name="mi">$v</mathInput></repeat><mathInput name="free"/>
expect:
    shows: "[1], [2] []"
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi">$v</mathInput>' }
steps:
    - do: typeMath
      name: r[2].mi
      value: "4"
      expect:
          shows: "[1], [2] []"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi">$v</mathInput>' }
    - do: typeMath
      name: free
      value: "1"
      expect:
          shows: "[1], [2] [1]"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi">$v</mathInput>' }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding to a generated value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$v</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$v</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$v</mathInput>"'
    cells:
        ref: "#3178"
        reason: "no warning at the binding to a generated value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$v</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$v</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$v</mathInput>"'
```

### repeat.index: the index is an integer, generated, and fixed

**Statement.** A repeat's index `$i` is the integer k in iteration k: `<integer extend="$i"/>` is an
integer. It is generated, whatever `for` holds, so it is fixed (INHERITANCE-2.3): a change to it, from
an input bound to it, an `<updateValue>` or a drag of what reads it, is refused, as decided on #3792.

```yaml case
principle: INHERITANCE-1.6
name: an extend of the index is fixed, with fixed="false" written on it too
doenetML: |
    <repeat name="r" for="red yellow" type="text" indexName="i"><number extend="$i" name="ind" /><mathInput name="mi">$ind</mathInput><number extend="$i" name="unf" fixed="false" /><mathInput name="mu">$unf</mathInput></repeat>
    <mathInput name="free"/>
expect:
    shows: "1 [1] 1 [1], 2 [2] 2 [2] []"
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi">$ind</mathInput>' }
        - { level: warning, marks: '<mathInput name="mu">$unf</mathInput>' }
steps:
    - do: typeMath
      name: r[2].mi
      value: "4"
      expect:
          shows: "1 [1] 1 [1], 2 [2] 2 [2] []"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi">$ind</mathInput>',
                }
              - {
                    level: warning,
                    marks: '<mathInput name="mu">$unf</mathInput>',
                }
    - do: typeMath
      name: r[2].mu
      value: "4"
      expect:
          shows: "1 [1] 1 [1], 2 [2] 2 [2] []"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi">$ind</mathInput>',
                }
              - {
                    level: warning,
                    marks: '<mathInput name="mu">$unf</mathInput>',
                }
    - do: typeMath
      name: free
      value: "1"
      expect:
          shows: "1 [1] 1 [1], 2 [2] 2 [2] [1]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi">$ind</mathInput>',
                }
              - {
                    level: warning,
                    marks: '<mathInput name="mu">$unf</mathInput>',
                }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding to a fixed value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after the load: no warning at "<mathInput name=\"mu\">$unf</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mu\">$unf</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mu\">$unf</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mu\">$unf</mathInput>"'
    cells:
        ref: "#3178"
        reason: "no warning at the binding to a fixed value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after the load: no warning at "<mathInput name=\"mu\">$unf</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mu\">$unf</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mu\">$unf</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mu\">$unf</mathInput>"'
```

```yaml case
name: the index from an authored list is fixed
doenetML: <list name="l">5 6</list><repeat name="r" for="$l" indexName="i"><mathInput name="mi">$i</mathInput></repeat><mathInput name="free"/>
expect:
    shows: "5, 6 [1], [2] []"
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi">$i</mathInput>' }
steps:
    - do: typeMath
      name: r[2].mi
      value: "4"
      expect:
          shows: "5, 6 [1], [2] []"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi">$i</mathInput>' }
    - do: typeMath
      name: free
      value: "1"
      expect:
          shows: "5, 6 [1], [2] [1]"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi">$i</mathInput>' }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding to a fixed value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$i</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$i</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$i</mathInput>"'
    cells:
        ref: "#3178"
        reason: "no warning at the binding to a fixed value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$i</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$i</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$i</mathInput>"'
```

```yaml case
name: an integer extend of the index is an integer
doenetML: <p><repeat name="r" for="red yellow" type="text" indexName="i"><integer extend="$i" name="ind" /></repeat></p>
expect:
    shows: "1, 2"
    references:
        - { ref: "$r[2].ind", value: 2 }
expectedFailures:
    cells:
        ref: "#3814"
        reason: "the index is a number, and an integer extend of it is e0065: error boxes"
        fails:
            - "after the load: shows"
            - "after the load: $r[2].ind is"
            - 'after the load: unexpected error doenet-e0065 at "<integer extend=\"$i\"'
```

```yaml case
name: the index is an integer, and an extend of the value is the value
doenetML: <repeatForSequence from="5" to="6" valueName="v" indexName="i"><p><number extend="$v"/> <integer extend="$i"/> <number>$v$i</number></p></repeatForSequence>
expect: { shows: "5 1 5 6 2 12" }
expectedFailures:
    cells:
        ref: "#3814"
        reason: '<integer extend="$i"/> is an error (e0065, a number is not an integer): an error box in each iteration'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<integer extend=\"$i\"/>"'
```

```yaml case
principle: INHERITANCE-2.3
name: the index refuses what is typed into an input bound to it, over a sequence and over an authored list
doenetML: |
    <mathInput name="free"/>
    <setup><list name="l">5 6</list></setup>
    <repeatForSequence from="5" to="6" indexName="i" name="r"><mathInput name="mi" bindValueTo="$i"/></repeatForSequence>
    <repeat for="$l" indexName="i" name="s"><mathInput name="mj" bindValueTo="$i"/></repeat>
expect:
    shows: "[] [1], [2] [1], [2]"
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi" bindValueTo="$i"/>' }
        - { level: warning, marks: '<mathInput name="mj" bindValueTo="$i"/>' }
steps:
    - do: typeMath
      name: r[1].mi
      value: "9"
      expect:
          shows: "[] [1], [2] [1], [2]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi" bindValueTo="$i"/>',
                }
              - {
                    level: warning,
                    marks: '<mathInput name="mj" bindValueTo="$i"/>',
                }
    - do: typeMath
      name: s[2].mj
      value: "9"
      expect:
          shows: "[] [1], [2] [1], [2]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi" bindValueTo="$i"/>',
                }
              - {
                    level: warning,
                    marks: '<mathInput name="mj" bindValueTo="$i"/>',
                }
    - do: typeMath
      name: free
      value: "9"
      expect:
          shows: "[9] [1], [2] [1], [2]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi" bindValueTo="$i"/>',
                }
              - {
                    level: warning,
                    marks: '<mathInput name="mj" bindValueTo="$i"/>',
                }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding to a fixed value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\" bindValueTo=\"$i\"/>"'
            - 'after the load: no warning at "<mathInput name=\"mj\" bindValueTo=\"$i\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$i\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mj\" bindValueTo=\"$i\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$i\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mj\" bindValueTo=\"$i\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$i\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mj\" bindValueTo=\"$i\"/>"'
    cells:
        ref: "#3178"
        reason: "no warning at the binding to a fixed value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\" bindValueTo=\"$i\"/>"'
            - 'after the load: no warning at "<mathInput name=\"mj\" bindValueTo=\"$i\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$i\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mj\" bindValueTo=\"$i\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$i\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mj\" bindValueTo=\"$i\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$i\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mj\" bindValueTo=\"$i\"/>"'
```

```yaml case
principle: [INHERITANCE-2.3, ACTIONS-1.2]
name: an updateValue on the index of a literal for is refused, with a warning
doenetML: |
    <repeat for="a b" indexName="i" name="r"><p>$i</p></repeat>
    <updateValue name="uv" target="$r[2].i" newValue="7"/>
    <number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1 2 0"
    diagnostics:
        - {
              level: warning,
              marks: '<updateValue name="uv" target="$r[2].i" newValue="7"/>',
          }
steps:
    - do: click
      name: uv
      expect:
          shows: "1 2 0"
          diagnostics:
              - {
                    level: warning,
                    marks: '<updateValue name="uv" target="$r[2].i" newValue="7"/>',
                }
    - do: click
      name: freeClick
      expect:
          shows: "1 2 1"
          diagnostics:
              - {
                    level: warning,
                    marks: '<updateValue name="uv" target="$r[2].i" newValue="7"/>',
                }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the updateValue: the click silently changes nothing"
        fails:
            - 'after the load: no warning at "<updateValue name=\"uv\"'
            - 'after step 1 (click): no warning at "<updateValue name=\"uv\"'
            - 'after step 2 (click): no warning at "<updateValue name=\"uv\"'
    cells:
        ref: "#3178"
        reason: "the warning comes only once the updateValue is clicked"
        fails:
            - 'after the load: no warning at "<updateValue name=\"uv\"'
```

```yaml case
principle: [INHERITANCE-2.3, INTERACTION-1.2]
name: a drag of a point whose x is the index moves only its y, which goes to the entry it reads
doenetML: |
    <setup><list name="ns" type="number">1 2 3</list></setup>
    <graph><repeatForSequence from="1" to="3" indexName="i" name="Qs"><point name="Q">($i, $ns[$i])</point></repeatForSequence></graph>
    <p>$ns</p>
expect: { shows: "[graph] 1, 2, 3" }
steps:
    - do: drag
      name: Qs[3].Q
      to: [9, 8]
      expect:
          shows: "[graph] 1, 2, 8"
          renders:
              Qs[3].Q: { coords: [3, 8] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the path Qs[3].Q into a repeat built as a list doesn't resolve: the drag can't be sent"
        fails:
            - 'after step 1 (drag): Error: "Qs[3].Q" does not resolve'
    cells:
        ref: "#3462"
        reason: "the entry the drag wrote is lost in the save and reload round trip"
        fails:
            - "after a save and reload"
```

```yaml case
principle: INHERITANCE-2.3
name: a drag of a point whose x is the index of a literal for moves only its y
doenetML: <graph><repeat for="a b c" indexName="i" name="Ps"><point name="P">($i, 1)</point></repeat></graph>
expect:
    shows: "[graph]"
    renders:
        Ps[2].P: { coords: [2, 1] }
steps:
    - do: drag
      name: Ps[2].P
      to: [5, 7]
      expect:
          renders:
              Ps[2].P: { coords: [2, 7] }
```

## A repeat of single values

### repeat.read-as-list: a repeat whose iterations each hold one value is read as the list of them

**Statement.** Where a list is read (`$r` in a `<p>`, an operator on a list such as `<sum>`, the
`for` of another repeat, a `<sort>`), a repeat whose iterations each hold one value is the list of
those values, in order, as LISTS-1.2 says of any list: `<sum>$r</sum>` adds them, and `$r` shows them
separated by commas (LISTS-1.1).

```yaml case
name: a repeat of points is shown as a list, and a repeat over it reads each
doenetML: <repeatForSequence from="1" to="3" indexName="i" name="rp"><point>($i, 2$i)</point></repeatForSequence><p>$rp</p><p><repeat for="$rp" valueName="ev">$ev.y</repeat></p><p><sum><repeat for="$rp" valueName="ev">$ev.y</repeat></sum></p>
expect: { shows: "(1,2), (2,4), (3,6) (1,2), (2,4), (3,6) 2, 4, 6 12" }
expectedFailures:
    cells:
        ref: "#3425, #3825"
        reason: "$rp is cells-uncopyable-type, and a for that is a repeat is cells-unsupported: error boxes"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$rp"'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$rp\"'
            - 'after the load: unexpected error cells-unknown-prop at "$ev.y"'
```

```yaml case
name: a repeat of numbers is shown, summed and maxed as the list of them
doenetML: <p><repeatForSequence name="r" from="1" to="4" valueName="i"><number>$i^2</number></repeatForSequence></p><p>$r</p><p><sum>$r</sum> <max>$r</max></p>
expect: { shows: "1, 4, 9, 16 1, 4, 9, 16 30 16" }
expectedFailures:
    cells:
        ref: "#3015, #3822"
        reason: "$r is cells-uncopyable-type, and <sum>$r</sum>, <max>$r</max> are cells-no-default-prop: error boxes"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$r"'
            - 'after the load: unexpected error cells-no-default-prop at "<sum>$r</sum>"'
            - 'after the load: unexpected error cells-no-default-prop at "<max>$r</max>"'
```

```yaml case
name: a repeat written inside a sum is summed
doenetML: <setup><list name="l" type="number">0 0 10 10</list><number name="mean">5</number></setup><p><sum><repeat for="$l" valueName="v"><number>($v-$mean)^2</number></repeat></sum></p>
expect: { shows: "100" }
expectedFailures:
    cells:
        ref: "#3822"
        reason: "a repeat as the content of a <sum> is cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<sum><repeat'
```

```yaml case
name: a sort reads a repeat of numbers as the list of them
doenetML: |
    <p><repeatForSequence name="r" from="1" to="3" valueName="v"><number>4-$v</number></repeatForSequence></p>
    <p><sort>$r</sort></p>
expect: { shows: "3, 2, 1 1, 2, 3" }
expectedFailures:
    cells:
        ref: "#3822"
        reason: "<sort>$r</sort> is cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<sort>$r</sort>"'
```

### repeat.iteration-stands-for: an iteration holding one component stands for it

**Statement.** An iteration whose template holds one component stands for that component (LISTS-2.4):
`$r[2]` is it, read, shown, extended or named as the target of a trigger as the component is
(LISTS-2.6), as decided on #3792. A `<setup>` in the template doesn't count toward what an
iteration holds (PLACEMENT-1.4), so an iteration holding a `<setup>` and one point stands for the
point. The whole repeat is not a target.

```yaml case
name: an iteration holding a setup and one point stands for the point
doenetML: |
    <repeatForSequence from="1" to="3" indexName="i" name="Ps"><setup><number name="n">$i</number></setup><point>($n,0)</point></repeatForSequence>
    <p><repeat for="$Ps" valueName="v">$v</repeat></p>
    <p><repeat for="$Ps" valueName="v">$v.x</repeat></p>
    <p><count>$Ps</count></p>
expect: { shows: "(1,0), (2,0), (3,0) (1,0), (2,0), (3,0) 1, 2, 3 3" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a repeat whose for is a repeatForSequence is cells-unsupported: error boxes"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$Ps\" valueName=\"v\">$v</repeat>"'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$Ps\" valueName=\"v\">$v.x</repeat>"'
            - 'after the load: unexpected error cells-unknown-prop at "$v.x"'
```

```yaml case
name: a value that is one point has the point's properties
doenetML: |
    <repeatForSequence from="1" to="3" valueName="v" name="Ps"><point>($v,0)</point></repeatForSequence>
    <p><repeat for="$Ps" valueName="w">$w.x</repeat></p>
expect: { shows: "(1,0), (2,0), (3,0) 1, 2, 3" }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a repeat whose for is a repeatForSequence is cells-unsupported: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$Ps\"'
            - 'after the load: unexpected error cells-unknown-prop at "$w.x"'
```

```yaml case
name: a property after an iteration of one point is the point's
doenetML: <repeatForSequence from="1" to="3" indexName="i" name="rp"><point>($i, 2$i)</point></repeatForSequence><p>$rp[3].y</p>
expect: { shows: "(1,2), (2,4), (3,6) 6" }
expectedFailures:
    cells:
        ref: "#3824"
        reason: "$rp[3].y is an unknown reference: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$rp[3].y"'
```

```yaml case
name: an iteration holding one point is the point, read and shown
principle: [REPEATS-1.2, repeat.read-as-list]
doenetML: |
    <graph><repeatForSequence name="r" from="1" to="3" indexName="i"><point name="P">($i, $i + 2)</point></repeatForSequence></graph>
    <p>$r</p>
    <p>$r[2] $r[2].P $r[3].P.x $r[3].x</p>
expect:
    shows: "[graph] (1, 3), (2, 4), (3, 5) (2, 4) (2, 4) 3 3"
expectedFailures:
    cells:
        ref: "#3015, #3824"
        reason: "$r is cells-uncopyable-type, and $r[3].x is an error (unknown reference '$r.x'): error boxes"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$r"'
            - 'after the load: unexpected error doenet-w0104 at "$r[3].x"'
```

```yaml case
name: an extend of an iteration holding one point is the point
doenetML: |
    <repeatForSequence name="r" from="1" to="3" indexName="i"><point name="P">($i, $i + 2)</point></repeatForSequence>
    <point extend="$r[2]" name="Q"/>
    <p>$Q.x</p>
expect: { shows: "(1, 3), (2, 4), (3, 5) (2, 4) 2" }
```

```yaml case
name: an iteration holding one point is a target of a trigger as the point is; the whole repeat is not
doenetML: |
    <graph><repeatForSequence name="Ps" length="3" valueName="v"><point name="P">($v, 1)</point></repeatForSequence></graph>
    <number name="nP">0</number>
    <number name="nIteration">0</number>
    <number name="nAll">0</number>
    <setup>
      <updateValue target="$nP" newValue="$nP+1" triggerWhenObjectsClicked="$Ps[2].P" />
      <updateValue target="$nIteration" newValue="$nIteration+1" triggerWhenObjectsClicked="$Ps[2]" />
      <updateValue target="$nAll" newValue="$nAll+1" triggerWhenObjectsClicked="$Ps" />
    </setup>
expect:
    shows: "[graph] 0 0 0"
steps:
    - do: click
      name: Ps[2].P
      expect: { shows: "[graph] 1 1 0" }
    - do: click
      name: Ps[1].P
      expect: { shows: "[graph] 1 1 0" }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - 'after step 1 (click): Error: "Ps[2].P" does not resolve'
    cells:
        ref: "#3817"
        reason: "a click of the point doesn't count for $Ps[2]: 1 0 0"
        fails:
            - "after step 1 (click): shows"
            - "after step 2 (click): shows"
```

```yaml case
name: an iteration holding one labelled point is a target of a trigger as the point is
doenetML: |
    <graph><repeatForSequence name="Ps" length="3" valueName="v"><point name="P">($v, 1)<label>L</label></point></repeatForSequence></graph>
    <number name="nP">0</number>
    <number name="nIteration">0</number>
    <setup>
      <updateValue target="$nP" newValue="$nP+1" triggerWhenObjectsClicked="$Ps[2].P" />
      <updateValue target="$nIteration" newValue="$nIteration+1" triggerWhenObjectsClicked="$Ps[2]" />
    </setup>
expect:
    shows: "[graph] 0 0"
steps:
    - do: click
      name: Ps[2].P
      expect: { shows: "[graph] 1 1" }
expectedFailures:
    js:
        ref: "#3876"
        reason: "with a label the repeat is built as components, and a click of the point doesn't count for $Ps[2]: 1 0"
        fails:
            - "after step 1 (click): shows"
    cells:
        ref: "#3817"
        reason: "a click of the point doesn't count for $Ps[2]: 1 0"
        fails:
            - "after step 1 (click): shows"
```

## Changes through the template

### repeat.write-through-template: a change to an iteration travels back through its template

**Statement.** A change to what an iteration shows, a value typed into an input bound to it, an
`<updateValue>` aimed at it or a drag of a point it draws, travels back through the template as it
would through the same DoenetML written once (INTERACTION-1.2, INTERACTION-1.3): to the entry of a
list the template reads at the index (`$l[$i]`), to the item that is `$v`
(repeat.value-takes-change), and to a value read from outside the repeat, which then changes in
every iteration. The index takes none (repeat.index). Where the template combines more than one value
that can change, the change is refused and the iteration snaps back (INTERACTION-2.2).

```yaml case
name: a drag of a point in an iteration changes the values it reads from outside the repeat
doenetML: |
    <sequence name="s" from="2" to="3" hide/>
    <graph><repeat for="$s" valueName="n" name="r"><point name="P1">($q$n^2, $P2.x)</point><point name="P2">($t$n, $P1.x)</point></repeat></graph>
    <math name="q">1</math> <math name="t">1</math>
expect:
    shows: "[graph] 1 1"
    references:
        - { ref: "$r[1].P1", value: "(4,2)" }
        - { ref: "$r[2].P2", value: "(3,9)" }
steps:
    - do: drag
      name: r[1].P1
      to: [-8, 6]
      expect:
          shows: "[graph] -2 3"
          references:
              - { ref: "$r[1].P1", value: "(-8,6)" }
              - { ref: "$r[1].P2", value: "(6,-8)" }
              - { ref: "$r[2].P1", value: "(-18,9)" }
              - { ref: "$r[2].P2", value: "(9,-18)" }
    - do: drag
      name: r[2].P2
      to: [3, 9]
      expect:
          shows: "[graph] 1 1"
          references:
              - { ref: "$r[1].P1", value: "(4,2)" }
```

```yaml case
principle: [INTERACTION-1.2, SAVING-2.1]
name: a drag writes the entry the template reads and its iteration's literal, kept through a reload
doenetML: |
    <setup><list name="ns" type="number">1 2 3</list></setup>
    <graph><repeatForSequence from="1" to="3" indexName="i" name="Ps"><point name="P">($ns[$i], 1)</point></repeatForSequence></graph>
    <p>$ns</p>
expect: { shows: "[graph] 1, 2, 3" }
steps:
    - do: drag
      name: Ps[2].P
      to: [5, 7]
      expect:
          shows: "[graph] 1, 5, 3"
          renders:
              Ps[1].P: { coords: [1, 1] }
              Ps[2].P: { coords: [5, 7] }
    - do: reload
      expect:
          shows: "[graph] 1, 5, 3"
          renders:
              Ps[2].P: { coords: [5, 7] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the path Ps[2].P into a repeat built as a list doesn't resolve: the drag can't be sent"
        fails:
            - 'after step 1 (drag): Error: "Ps[2].P" does not resolve'
    cells:
        ref: "#3462"
        reason: "the entry the drag wrote is lost on reload: the list shows 1, 2, 3 and the point (2, 7)"
        fails:
            - "after step 2 (reload): shows"
            - "after step 2 (reload): renders Ps[2].P: coords"
```

```yaml case
principle: INTERACTION-1.2
name: a drag that writes a value read from outside moves every iteration
doenetML: |
    <number name="c">1</number>
    <graph><repeatForSequence from="1" to="3" indexName="i" name="Ps"><point name="P">($i, $c)</point></repeatForSequence></graph>
expect: { shows: "1 [graph]" }
steps:
    - do: drag
      name: Ps[2].P
      to: [6, 3]
      expect:
          shows: "3 [graph]"
          renders:
              Ps[1].P: { coords: [1, 3] }
              Ps[2].P: { coords: [2, 3] }
              Ps[3].P: { coords: [3, 3] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the path Ps[2].P into a repeat built as a list doesn't resolve: the drag can't be sent"
        fails:
            - 'after step 1 (drag): Error: "Ps[2].P" does not resolve'
```

```yaml case
name: a drag of an iteration's point lands in the list entry its template reads
doenetML: |
    <list name="ns">1 2 3</list>
    <graph><repeatForSequence name="r" from="1" to="3" indexName="i"><point name="P">($ns[$i], 1)</point></repeatForSequence></graph>
expect:
    shows: "1, 2, 3 [graph]"
    renders:
        r[1].P: { coords: [1, 1] }
        r[2].P: { coords: [2, 1] }
steps:
    - do: drag
      name: r[1].P
      to: [-1, -2]
      expect:
          shows: "-1, 2, 3 [graph]"
          renders:
              r[1].P: { coords: [-1, -2] }
              r[2].P: { coords: [2, 1] }
    - do: reload
      expect:
          shows: "-1, 2, 3 [graph]"
          renders:
              r[1].P: { coords: [-1, -2] }
              r[2].P: { coords: [2, 1] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - "after the load: renders r[1].P: it does not resolve"
            - "after the load: renders r[2].P: it does not resolve"
            - 'after step 1 (drag): Error: "r[1].P" does not resolve'
    cells:
        ref: "#3818, #3462"
        reason: "$ns[$i] of an untyped list reads entry i-1 (0, then 1), and the entry the drag wrote is lost on reload"
        fails:
            - "after the load: renders r[1].P: coords"
            - "after the load: renders r[2].P: coords"
            - "after step 1 (drag): renders r[1].P: coords"
            - "after step 1 (drag): renders r[2].P: coords"
            - "after step 2 (reload): shows"
            - "after step 2 (reload): renders r[1].P: coords"
            - "after step 2 (reload): renders r[2].P: coords"
```

```yaml case
name: a drag writes each coordinate back to the value outside it reads, and every iteration follows
principle: INTERACTION-1.3
doenetML: |
    <number name="a">1</number>
    <number name="b">5</number>
    <graph><repeatForSequence name="r" length="3" indexName="i"><point name="P">($i + $a, $b)</point></repeatForSequence></graph>
expect:
    shows: "1 5 [graph]"
    renders:
        r[2].P: { coords: [3, 5] }
steps:
    - do: drag
      name: r[2].P
      to: [7, -3]
      expect:
          shows: "5 -3 [graph]"
          renders:
              r[1].P: { coords: [6, -3] }
              r[2].P: { coords: [7, -3] }
              r[3].P: { coords: [8, -3] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - "after the load: renders r[2].P: it does not resolve"
            - 'after step 1 (drag): Error: "r[2].P" does not resolve'
```

```yaml case
name: a drag through the coordinates of the value lands in the authored list's entry
principle: [repeat.value-takes-change, INHERITANCE-2.3]
doenetML: |
    <list name="l">(1,2) (3,4) (5,6)</list>
    <graph><repeat name="r" for="$l" valueName="x"><point name="P">($x[2], $x[1])</point></repeat></graph>
expect:
    shows: "(1, 2), (3, 4), (5, 6) [graph]"
    renders:
        r[1].P: { coords: [2, 1] }
        r[2].P: { coords: [4, 3] }
steps:
    - do: drag
      name: r[2].P
      to: [7, 8]
      expect:
          shows: "(1, 2), (8, 7), (5, 6) [graph]"
          renders:
              r[1].P: { coords: [2, 1] }
              r[2].P: { coords: [7, 8] }
              r[3].P: { coords: [6, 5] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - "after the load: renders r[1].P: it does not resolve"
            - "after the load: renders r[2].P: it does not resolve"
            - 'after step 1 (drag): Error: "r[2].P" does not resolve'
    cells:
        ref: "#3815"
        reason: "$x[2] and $x[1] of the value read the wrong coordinates, so the drag writes (3, 7) into the second entry"
        fails:
            - "after the load: renders r[1].P: coords"
            - "after the load: renders r[2].P: coords"
            - "after step 1 (drag): shows"
            - "after step 1 (drag): renders r[1].P: coords"
            - "after step 1 (drag): renders r[2].P: coords"
            - "after step 1 (drag): renders r[3].P: coords"
            - "after a save and reload: <document>"
            - "after a save and reload: it saves"
```

```yaml case
name: a drag through the index is refused
principle: [repeat.index, INHERITANCE-2.3]
doenetML: |
    <graph><repeatForSequence name="r" from="1" to="2" indexName="i"><point name="P">($i, 2$i)</point></repeatForSequence><point name="free">(0, 0)</point></graph>
expect:
    shows: "[graph]"
    renders:
        r[2].P: { coords: [2, 4] }
steps:
    - do: drag
      name: r[2].P
      to: [5, 6]
      expect:
          renders:
              r[1].P: { coords: [1, 2] }
              r[2].P: { coords: [2, 4] }
    - do: drag
      name: free
      to: [5, 6]
      expect:
          renders:
              free: { coords: [5, 6] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - "after the load: renders r[2].P: it does not resolve"
            - 'after step 1 (drag): Error: "r[2].P" does not resolve'
```

```yaml case
# Pinning: as decided on #3792, an index in a template that names nothing in some iterations only is a
# blank there with no diagnostic, since the reference names something in the others; both cores agree.
name: an index into a number item is a blank coordinate, which takes no drag
principle: [point.coordinates, NAMES-1.3]
doenetML: |
    <list name="l">(1,2) 3</list>
    <graph><repeat name="r" for="$l" valueName="x"><point name="P">($x[2], $x[1])</point></repeat></graph>
expect:
    shows: "(1, 2), 3 [graph]"
    renders:
        r[1].P: { coords: [2, 1] }
        r[2].P: { coords: [null, null] }
steps:
    - do: drag
      name: r[2].P
      to: [7, 8]
      expect:
          shows: "(1, 2), 3 [graph]"
          renders:
              r[2].P: { coords: [null, null] }
    - do: drag
      name: r[1].P
      to: [7, 8]
      expect:
          shows: "(8, 7), 3 [graph]"
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - "after the load: renders r[1].P: it does not resolve"
            - "after the load: renders r[2].P: it does not resolve"
            - 'after step 1 (drag): Error: "r[2].P" does not resolve'
    cells:
        ref: "#3815"
        reason: "an index into the number item reads (＿, 1), and a drag writes over the item, 3 becoming 8; the tuple item reads (2, 3)"
        fails:
            - "after the load: renders r[1].P: coords"
            - "after the load: renders r[2].P: coords"
            - "after step 1 (drag): shows"
            - "after step 1 (drag): renders r[2].P: coords"
            - "after step 2 (drag): shows"
            - "after a save and reload: <document>"
            - "after a save and reload: it saves"
```

```yaml case
name: a write to an iteration runs back to the entry of the list it reads at the index
doenetML: <list name="l" type="number">1 2 3</list><p><repeatForSequence name="r" from="1" to="3" indexName="i"><number>$l[$i]+10</number></repeatForSequence></p><mathInput name="mi" bindValueTo="$r[2]" />
expect: { shows: "1, 2, 3 11, 12, 13 [12]" }
steps:
    - do: typeMath
      name: mi
      value: "17"
      expect: { shows: "1, 7, 3 11, 17, 13 [17]" }
    - do: reload
      expect: { shows: "1, 7, 3 11, 17, 13 [17]" }
expectedFailures:
    cells:
        ref: "#3462"
        reason: "the list entry written is lost at the reload: 1, 2, 3"
        fails:
            - "after step 2 (reload): shows"
```

```yaml case
name: a write to an iteration showing a coordinate of its value goes to that coordinate of the entry
doenetML: <list name="l">(1,2) (3,4)</list><p><repeat name="r" for="$l" valueName="x"><math>$x[2]</math></repeat></p><mathInput name="mi" bindValueTo="$r[2]" /><p><repeat name="q" for="$l" valueName="x"><math>$x</math></repeat></p><mathInput name="mq" bindValueTo="$q[1]" />
expect: { shows: "(1,2), (3,4) 2, 4 [4] (1,2), (3,4) [(1,2)]" }
steps:
    - do: typeMath
      name: mi
      value: "9"
      expect: { shows: "(1,2), (3,9) 2, 9 [9] (1,2), (3,9) [(1,2)]" }
    - do: typeMath
      name: mq
      value: "(5,6)"
      expect: { shows: "(5,6), (3,9) 6, 9 [9] (5,6), (3,9) [(5,6)]" }
expectedFailures:
    cells:
        ref: "#3462"
        reason: "the list entries written are lost at the save-and-reload round trip"
        fails:
            - "after a save and reload: <document>"
            - "after a save and reload: it saves"
```

```yaml case
name: a write through a value read from outside changes it in every iteration
doenetML: <number name="c">5</number><p><repeatForSequence name="r" from="1" to="3" valueName="v"><number>$c + $v</number></repeatForSequence></p><mathInput name="mi" bindValueTo="$r[2]" />
expect: { shows: "5 6, 7, 8 [7]" }
steps:
    - do: typeMath
      name: mi
      value: "12"
      expect: { shows: "10 11, 12, 13 [12]" }
```

```yaml case
name: a generated value is a constant, so a write past an iteration goes to the value outside
principle: INHERITANCE-2.3
doenetML: <number name="c">5</number><p><repeatForSequence name="r" from="1" to="3" valueName="v"><number>$v</number></repeatForSequence></p><mathInput name="mi" bindValueTo="$o" /><number name="o">$r[2] + $c</number><p><repeatForSequence name="r2" from="1" to="3" valueName="v"><math>$v</math></repeatForSequence></p><number name="o2">$r2[2] + $c</number><mathInput name="mi2" bindValueTo="$o2" />
expect: { shows: "5 1, 2, 3 [7] 7 1, 2, 3 7 [7]" }
steps:
    - do: typeMath
      name: mi2
      value: "20"
      expect: { shows: "18 1, 2, 3 [20] 20 1, 2, 3 20 [20]" }
    - do: typeMath
      name: mi
      value: "30"
      expect: { shows: "28 1, 2, 3 [30] 30 1, 2, 3 30 [30]" }
expectedFailures:
    js:
        ref: "#3829"
        reason: "with a <number> template the write is refused: c stays 18"
        fails:
            - "after step 2 (typeMath): shows"
```

```yaml case
name: a write past an iteration that is a product of two changeable values is refused
principle: INTERACTION-2.2
doenetML: <setup><list name="l" type="number">1 2 3</list><number name="k">2</number><repeatForSequence name="r" from="1" to="3" indexName="i"><number>$l[$i]$k</number></repeatForSequence><repeatForSequence name="rm" from="1" to="3" indexName="i"><math>$l[$i]$k</math></repeatForSequence><number name="o">$r[2] + $c</number><number name="om">$rm[2] + $c</number></setup><number name="c">5</number><p>$l $k</p><mathInput name="mi" bindValueTo="$o"/><mathInput name="mim" bindValueTo="$om"/><mathInput name="free" bindValueTo="$c"/>
expect:
    shows: "5 1, 2, 3 2 [9] [9] [5]"
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi" bindValueTo="$o"/>' }
        - { level: warning, marks: '<mathInput name="mim" bindValueTo="$om"/>' }
steps:
    - do: typeMath
      name: mi
      value: "20"
      expect:
          shows: "5 1, 2, 3 2 [9] [9] [5]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi" bindValueTo="$o"/>',
                }
              - {
                    level: warning,
                    marks: '<mathInput name="mim" bindValueTo="$om"/>',
                }
    - do: typeMath
      name: mim
      value: "20"
      expect:
          shows: "5 1, 2, 3 2 [9] [9] [5]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi" bindValueTo="$o"/>',
                }
              - {
                    level: warning,
                    marks: '<mathInput name="mim" bindValueTo="$om"/>',
                }
    - do: typeMath
      name: free
      value: "6"
      expect:
          shows: "6 1, 2, 3 2 [10] [10] [6]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi" bindValueTo="$o"/>',
                }
              - {
                    level: warning,
                    marks: '<mathInput name="mim" bindValueTo="$om"/>',
                }
expectedFailures:
    js:
        ref: "#3178, #3829"
        reason: "no warning at either binding; through the <math> template the write goes to c (16), through the <number> one it is refused"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\"'
            - 'after the load: no warning at "<mathInput name=\"mim\"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mim\"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mim\"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mim\"'
            - "after step 2 (typeMath): shows"
    cells:
        ref: "#3178, #3823"
        reason: "no warning at either binding; the write through the <number> template runs back through the product into l[2] (7.5)"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\"'
            - 'after the load: no warning at "<mathInput name=\"mim\"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mim\"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mim\"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mim\"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after a save and reload: <p>"
            - "after a save and reload: it saves"
```

```yaml case
name: an updateValue with no type writes an iteration's entry as a number; one on a generated value warns and changes nothing
principle: [ACTIONS-1.3, ACTIONS-1.2, INHERITANCE-2.3]
doenetML: <list name="l" type="number">1 2 3</list><p><repeat name="r" for="$l" valueName="v"><number>$v + 10</number></repeat></p><updateValue name="u" target="$r[2]" newValue="$r[2]+1"/><p><repeatForSequence name="s" from="1" to="3" valueName="v"><number>$v</number></repeatForSequence></p><updateValue name="u2" target="$s[2]" newValue="9"/>
expect:
    shows: "1, 2, 3 11, 12, 13 1, 2, 3"
    diagnostics:
        - {
              level: warning,
              marks: '<updateValue name="u2" target="$s[2]" newValue="9"/>',
          }
steps:
    - do: click
      name: u2
      expect:
          shows: "1, 2, 3 11, 12, 13 1, 2, 3"
          diagnostics:
              - {
                    level: warning,
                    marks: '<updateValue name="u2" target="$s[2]" newValue="9"/>',
                }
    - do: click
      name: u
      expect:
          shows: "1, 3, 3 11, 13, 13 1, 2, 3"
          diagnostics:
              - {
                    level: warning,
                    marks: '<updateValue name="u2" target="$s[2]" newValue="9"/>',
                }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the <updateValue> whose target is a generated value"
        fails:
            - 'after the load: no warning at "<updateValue name=\"u2\"'
            - 'after step 1 (click): no warning at "<updateValue name=\"u2\"'
            - 'after step 2 (click): no warning at "<updateValue name=\"u2\"'
    cells:
        ref: "#3462"
        reason: "the list entry written is lost at the save-and-reload round trip"
        fails:
            - "after a save and reload: <document>"
            - "after a save and reload: it saves"
```

### repeat.literal-per-iteration: a literal in the template is each iteration's own

**Statement.** A value written literally in the template (`<point>(1, 2)</point>`, `<math>x</math>`)
is a value of each iteration: a change to it in one iteration changes it there only. It is the
reader's work in that iteration, kept while the repeat is shorter, when it is longer again, and
through a reload (REPEATS-1.3, SAVING-1.1).

```yaml case
principle: [REPEATS-1.3, SAVING-1.1]
name: a dragged literal is its iteration's own, through a shrink, a regrow and a reload
doenetML: |
    <mathInput name="n" prefill="3"/>
    <graph><repeatForSequence from="1" to="$n" indexName="i" name="Ps"><point name="P">($i, 1)</point></repeatForSequence></graph>
expect: { shows: "[3] [graph: point, point, point]" }
steps:
    - do: drag
      name: Ps[3].P
      to: [3, 5]
      expect:
          renders:
              Ps[2].P: { coords: [2, 1] }
              Ps[3].P: { coords: [3, 5] }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [graph: point, point]" }
    - do: typeMath
      name: n
      value: "4"
      expect:
          shows: "[4] [graph: point, point, point, point]"
          renders:
              Ps[3].P: { coords: [3, 5] }
              Ps[4].P: { coords: [4, 1] }
    - do: reload
      expect:
          shows: "[4] [graph: point, point, point, point]"
          renders:
              Ps[3].P: { coords: [3, 5] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the path Ps[3].P into a repeat built as a list doesn't resolve: the drag can't be sent"
        fails:
            - 'after step 1 (drag): Error: "Ps[3].P" does not resolve'
```

```yaml case
name: a drag of a literal point changes it in its iteration only
doenetML: |
    <graph><repeatForSequence name="r" from="1" to="2"><point name="P">(1, 2)</point></repeatForSequence></graph>
expect:
    shows: "[graph]"
    renders:
        r[1].P: { coords: [1, 2] }
        r[2].P: { coords: [1, 2] }
steps:
    - do: drag
      name: r[1].P
      to: [3, 4]
      expect:
          renders:
              r[1].P: { coords: [3, 4] }
              r[2].P: { coords: [1, 2] }
    - do: reload
      expect:
          renders:
              r[1].P: { coords: [3, 4] }
              r[2].P: { coords: [1, 2] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - "after the load: renders r[1].P: it does not resolve"
            - "after the load: renders r[2].P: it does not resolve"
            - 'after step 1 (drag): Error: "r[1].P" does not resolve'
```

```yaml case
name: a dragged literal is kept while the repeat is shorter, and through a reload
principle: [REPEATS-1.3, repeat.index]
doenetML: |
    <mathInput name="n" prefill="3" />
    <graph><repeatForSequence name="r" from="1" to="$n" indexName="i"><point name="P">($i, 1)</point></repeatForSequence></graph>
expect:
    shows: "[3] [graph]"
steps:
    - do: drag
      name: r[3].P
      to: [5, 4]
      expect:
          renders:
              r[3].P: { coords: [3, 4] }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] [graph]" }
    - do: reload
      expect: { shows: "[1] [graph]" }
    - do: typeMath
      name: n
      value: "4"
      expect:
          shows: "[4] [graph]"
          renders:
              r[2].P: { coords: [2, 1] }
              r[3].P: { coords: [3, 4] }
              r[4].P: { coords: [4, 1] }
expectedFailures:
    js:
        ref: "#3809"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it"
        fails:
            - 'after step 1 (drag): Error: "r[3].P" does not resolve'
    cells:
        ref: "#3795"
        reason: "the third iteration, withheld at the reload, comes back at (3, 1), without the drag"
        fails:
            - "after step 4 (typeMath): renders r[3].P: coords"
```

```yaml case
name: a literal template takes a write in one iteration; a generated value refuses it, with a warning at the binding
principle: INHERITANCE-2.3
doenetML: <p><repeatForSequence name="r" from="1" to="3" valueName="v"><number>$v</number></repeatForSequence></p><mathInput name="mi" bindValueTo="$r[2]" /><p><repeatForSequence name="r2" from="1" to="3"><number>7</number></repeatForSequence></p><mathInput name="mi2" bindValueTo="$r2[2]" />
expect:
    shows: "1, 2, 3 [2] 7, 7, 7 [7]"
    diagnostics:
        - {
              level: warning,
              marks: '<mathInput name="mi" bindValueTo="$r[2]" />',
          }
steps:
    - do: typeMath
      name: mi
      value: "12"
      expect:
          shows: "1, 2, 3 [2] 7, 7, 7 [7]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi" bindValueTo="$r[2]" />',
                }
    - do: typeMath
      name: mi2
      value: "9"
      expect:
          shows: "1, 2, 3 [2] 7, 9, 7 [9]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi" bindValueTo="$r[2]" />',
                }
    - do: reload
      expect:
          shows: "1, 2, 3 [2] 7, 9, 7 [9]"
          diagnostics:
              - {
                    level: warning,
                    marks: '<mathInput name="mi" bindValueTo="$r[2]" />',
                }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding to a generated value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 3 (reload): no warning at "<mathInput name=\"mi\"'
    cells:
        ref: "#3178"
        reason: "no warning at the binding to a generated value: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\"'
            - 'after step 3 (reload): no warning at "<mathInput name=\"mi\"'
```

```yaml case
name: a tuple's literal coordinate takes a write in one iteration and stays with its position
principle: [INTERACTION-1.3, REPEATS-1.3]
doenetML: <mathInput name="from" prefill="1" /><p><repeatForSequence name="r" from="$from" to="3" valueName="v"><math>($v, 0)</math></repeatForSequence></p><mathInput name="mi" bindValueTo="$r[2]" />
expect: { shows: "[1] (1,0), (2,0), (3,0) [(2,0)]" }
steps:
    - do: typeMath
      name: mi
      value: "(7,5)"
      expect: { shows: "[1] (1,0), (2,5), (3,0) [(2,5)]" }
    - do: typeMath
      name: from
      value: "0"
      expect: { shows: "[0] (0,0), (1,5), (2,0), (3,0) [(1,5)]" }
    - do: reload
      expect: { shows: "[0] (0,0), (1,5), (2,0), (3,0) [(1,5)]" }
```

```yaml case
name: a literal math nested in the template takes a write in one iteration
principle: INTERACTION-1.3
doenetML: <mathInput name="n" prefill="3" /><p><repeatForSequence name="r" from="2" to="$n" valueName="v"><math>$v <math>x</math></math></repeatForSequence></p><mathInput name="mi1" bindValueTo="$r[1]" /><mathInput name="mi2" bindValueTo="$r[2]" />
expect: { shows: "[3] 2x, 3x [2x] [3x]" }
steps:
    - do: typeMath
      name: mi1
      value: "2y"
      expect: { shows: "[3] 2y, 3x [2y] [3x]" }
    - do: typeMath
      name: mi2
      value: "3z"
      expect: { shows: "[3] 2y, 3z [2y] [3z]" }
expectedFailures:
    cells:
        ref: "#3821"
        reason: "no write reaches a math nested in another: both inputs snap back"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: an empty template takes a write in one iteration
principle: INTERACTION-1.2
doenetML: <p><repeatForSequence name="r" from="1" to="3"><math></math></repeatForSequence></p><mathInput name="mi" bindValueTo="$r[2]" /><p><repeatForSequence name="rn" from="1" to="3"><number></number></repeatForSequence></p><mathInput name="mi2" bindValueTo="$rn[2]" />
expect: { shows: "＿, ＿, ＿ [] NaN, NaN, NaN []" }
steps:
    - do: typeMath
      name: mi
      value: "q"
      expect: { shows: "＿, q, ＿ [q] NaN, NaN, NaN []" }
    - do: typeMath
      name: mi2
      value: "4"
      expect: { shows: "＿, q, ＿ [q] NaN, 4, NaN [4]" }
    - do: reload
      expect: { shows: "＿, q, ＿ [q] NaN, 4, NaN [4]" }
```

```yaml case
name: a literal written in an iteration past a shrink comes back as it was, through a reload
principle: [REPEATS-1.3, SAVING-1.1]
doenetML: <mathInput name="n" prefill="3" /><p><repeatForSequence name="r" from="1" to="$n" valueName="v"><math>($v, 0)</math></repeatForSequence></p><mathInput name="mi" bindValueTo="$r[3]" /><p><repeatForSequence name="r2" from="1" to="$n"><number>7</number></repeatForSequence></p><mathInput name="mi2" bindValueTo="$r2[3]" />
expect: { shows: "[3] (1,0), (2,0), (3,0) [(3,0)] 7, 7, 7 [7]" }
steps:
    - do: typeMath
      name: mi
      value: "(3,8)"
      expect: { shows: "[3] (1,0), (2,0), (3,8) [(3,8)] 7, 7, 7 [7]" }
    - do: typeMath
      name: mi2
      value: "4"
      expect: { shows: "[3] (1,0), (2,0), (3,8) [(3,8)] 7, 7, 4 [4]" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] (1,0), (2,0) [] 7, 7 []" }
    - do: reload
      expect: { shows: "[2] (1,0), (2,0) [] 7, 7 []" }
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] (1,0), (2,0), (3,8), (4,0) [(3,8)] 7, 7, 4, 7 [4]" }
expectedFailures:
    cells:
        ref: "#3795"
        reason: "the iteration withheld at the reload comes back without the values written: (3, 0) and 7"
        fails:
            - "after step 5 (typeMath): shows"
```

## Responses

### repeat.is-response: `isResponse` on a repeat designates each iteration

**Statement.** `isResponse` written on a repeat inside an award designates what each iteration holds
as responses of its answer, in order (`answer.designated-responses`). Outside every award it
designates nothing, with a warning at the attribute, as `answer.designated-responses` says of any
component, and the attribute is ignored (DIAGNOSTICS-2.8): what each iteration holds reads
`isResponse` as `false`, as decided on #3792.

```yaml case
name: outside every award, isResponse designates nothing, with a warning
doenetML: <repeat name="r" isResponse valueName="v" for="1 2"><p name="p">hi $v</p></repeat>
expect:
    shows: "hi 1 hi 2"
    diagnostics:
        - { level: warning, marks: isResponse }
    references:
        - { ref: "$r[1].p.isResponse", value: false }
        - { ref: "$r[2].p.isResponse", value: false }
expectedFailures:
    js:
        ref: "#3748"
        reason: "no warning, and the attribute isn't ignored: each iteration's isResponse is true"
        fails:
            - 'after the load: no warning at "isResponse"'
            - "after the load: $r[1].p.isResponse is"
            - "after the load: $r[2].p.isResponse is"
    cells:
        ref: "#3748"
        reason: "isResponse is cells-unsupported-attribute, an error with a box, no warning, and no isResponse value"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "isResponse"'
            - "after the load: $r[1].p.isResponse is"
            - "after the load: $r[2].p.isResponse is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<repeat name=\"r\" isResponse'
```

```yaml case
name: in an award, isResponse designates each iteration
doenetML: |
    <mathInput name="mi"/>
    <answer name="a"><award><when><repeat isResponse for="1 2" valueName="v"><math>$v$mi</math></repeat> = (x, 2x)</when></award></answer>
    <p>$a.numSubmittedResponses</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "[x] [answer] 0" } }
    - { do: submit, name: a, expect: { shows: "[x] [answer] 2" } }
expectedFailures:
    cells:
        ref: "#3715"
        reason: "a repeat inside a when is refused: the answer is an error box, and submitting it throws"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><award><when><repeat'
            - 'after the load: unexpected error cells-unknown-prop at "$a.numSubmittedResponses"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<answer'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$a.numSubmittedResponses"'
            - "after step 2 (submit): Error"
```
