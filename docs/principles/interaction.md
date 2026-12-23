# Interaction: inputs, dragging, and changes that travel back

What an input shows and changes, how a drag moves an object, and how a change travels back to
what the author or reader set.

Part of the [DoenetML principles](README.md). `INTERACTION-1.n` are Tier 1, author guarantees;
`INTERACTION-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript
core and the cells core. A result reads "shows" for what the rendered document shows, and `＿` for
a blank; an input shows its value in brackets, `[x]`, and a graph shows as `[graph]`. "Type `x` in `mi`" is a reader entering `x` in the input
`mi`; "drag `P` to (3, 4)" is a reader dragging `P` and letting go there; "drag `l` to (2, 2) (4,
4)" is a whole line or segment dragged until its two points are there. "A reload" is the document
saved and loaded again from what was saved.

---

### INTERACTION-1.1: an input shows the value it is bound to; editing it asks that value to change

**Rule.** An input written with a reference as its child, `<mathInput>$n</mathInput>`, shows that
value, and what the reader enters asks the value to change. If it can change, it does, and
everything that reads it follows; if it can't, the input snaps back to the value. `bindValueTo="$n"`
binds the same way: both forms work and do the same thing, on every input but a `<choiceInput>`,
whose children are its choices, and a `<slider>`, whose children are its values: each binds only with
`bindValueTo`. Where an input has both, the
child comes first. The child is the form messages and the docs suggest, and the converter writes. A value
written in place as the input's content, text in a `<textInput>hello</textInput>` or `true` in a
`<booleanInput>true</booleanInput>`, is a value the input is bound to, as if it were written
elsewhere and referenced: the input shows it, what the reader enters changes it, and a reload keeps
the change (#3620). An input bound to nothing keeps what the reader enters, starting from its
`prefill`; a bound input's `prefill` isn't used.
- **A prefill is followed until the reader enters a value**, on every input bound to nothing
  (`<mathInput>`, `<textInput>`, `<booleanInput>`). If the prefill changes before the reader enters
  a value, for example because it refers to another input the reader changes, the input's value
  changes with it. That change isn't an entry: `valueChanged` stays `false` (INTERACTION-1.8).
  Once the reader enters a value, the entry stays, and the prefill no longer matters, after a
  reload too. Any entry ends the following, an entry equal to the value the input already has
  included: the reader has made the value theirs. Such an entry isn't a change, so `valueChanged`
  stays `false` (INTERACTION-1.8), but a later change to the prefill no longer reaches the input.
  A reload before an entry keeps following: an input the reader hasn't entered a value in follows
  its prefill as it is now. This is unlike `initialValue`, which is read once
  (COPIES-1.7): a prefill holds nothing of the reader's until they enter a value, so following it
  loses nothing, and it carries an earlier answer forward. With `<mathInput name="b" prefill="$a"/>`, part (b) starts from what the reader entered
  in part (a), even when they enter it after the page loads. Binding `b` to `$a` can't do that,
  because it writes back: an entry in `b` would change `a`.
- **A binding that can never write is a warning** at the input, when the DoenetML shows at load that
  no entry can ever change the value: a `fixed` value, a formula that doesn't run backward
  (INTERACTION-2.2), a property that never takes a change (`$m.latex`). The message quotes what was
  written and says why, and offers both ways forward: bind to something that can change, or make the
  input `disabled` or `fixed` to only show the value. There is no warning when the input itself is
  `disabled` or `fixed`, written on it or inherited. A `<booleanInput>` bound to a type mix (a
  `<number>` or a `<text>`, VALUES-1.4) can never write either, and its one warning is the type
  mix's, at the reference (`$n`): there is no second warning at the input (#3623).
- **An edit applies or snaps back, never half.** An entry the value can take only in part (another
  dimension, INTERACTION-1.6; another count, INTERACTION-1.7) snaps back whole, with no diagnostic:
  the reader's entry decided it, not the DoenetML.
- **A value refuses an entry it can't hold.** A `<number>` refuses an entry that isn't a number,
  and so does an `<integer>`, and a `<boolean>` refuses a text that isn't one of its words (`true`
  or `false` in any case, or their words in the document's language: [its spec](../tags/boolean.md)):
  the input snaps back, and nothing changes. A `<number>` or an `<integer>` refuses a blank entry
  too: a bound input writes a number or nothing. There is no diagnostic: the reader's entry decided
  it. An `<integer>` takes a number that isn't an integer rounded to the nearest integer, as it
  rounds its content, and the input shows it rounded. An entry is read as the value's content would
  be written: a `<textInput>` bound to a number takes `2/4` as `0.5`, and refuses an entry that
  doesn't parse, and one in LaTeX, which is a math input's notation (#3624). A `<booleanInput>` bound
  to a type mix (a `<number>`, VALUES-1.4) can't write it, so checking it snaps back (#3623).
- A blank coordinate (an array given as a point's coordinates) takes no write: a drag leaves it, and
  what it comes from, as it was.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><mathInput name="mi">$n</mathInput>` | shows `3 [3]`. Type `5` in `mi`: `5 [5]` |
| `<number name="n">3</number><mathInput name="mi" bindValueTo="$n"/>` | the same |
| `<text name="t">hello</text><textInput name="ti">$t</textInput>` | shows `hello [hello]`. Type `bye` in `ti`: `bye [bye]` |
| `<boolean name="b">false</boolean><booleanInput name="bi">$b</booleanInput>` | shows `false [false]`. Check `bi`: `true [true]` |
| `<number name="n">3</number><number name="k">4</number><mathInput name="mi" bindValueTo="$k">$n</mathInput>` | shows `3 4 [3]`. Type `5` in `mi`: `5 4 [5]` |
| `<number name="n">3</number><mathInput name="mi" prefill="7">$n</mathInput>` | shows `3 [3]` |
| `<textInput name="ti">hello</textInput><p>$ti</p>` | shows `[hello] hello`. Type `bye` in `ti`: `[bye] bye`. A reload: the same |
| `<number name="n">3</number><mathInput name="mi">$n</mathInput>` | type `x` in `mi`: `3 [3]`. Clear `mi` and enter the blank: `3 [3]` |
| `<integer name="n">5</integer><mathInput name="mi">$n</mathInput>` | type `31.5` in `mi`: `32 [32]`. Type `31`: `31 [31]`. Type `-6.5`: `-6 [-6]`. Type `x`: `-6 [-6]` |
| `<mathInput name="mi" prefill="2"/><p>$mi</p>` | shows `[2] 2`. Type `5` in `mi`: `[5] 5`. A reload: the same |
| `<mathInput name="a" prefill="1"/><mathInput name="b" prefill="$a"/>` | shows `[1] [1]`. Type `2` in `a`: `[2] [2]`. Type `5` in `b`: `[2] [5]`. Type `3` in `a`: `[3] [5]`. A reload, then type `4` in `a`: `[4] [5]` |
| `<textInput name="a" prefill="hi"/><textInput name="b" prefill="$a"/>` | shows `[hi] [hi]`. Type `hello` in `a`: `[hello] [hello]`. Type `mine` in `b`: `[hello] [mine]`. Type `bye` in `a`: `[bye] [mine]`. A reload, then type `later` in `a`: `[later] [mine]` |
| `<booleanInput name="a"/><booleanInput name="b" prefill="$a"/>` | Check `a`: `[true] [true]`. Uncheck `b`: `[true] [false]`. Uncheck `a`, then check it: `[true] [false]`. A reload, then uncheck `a` and check it: `[true] [false]` |
| `<mathInput name="a" prefill="1"/><mathInput name="b" prefill="$a"/>` | type `1` in `b`: `[1] [1]`, and `$b.valueChanged` is `false`. Type `5` in `a`: `[5] [1]`, and `$b.valueChanged` is still `false`; the same for a text input |
| `<mathInput name="a" prefill="1"/><mathInput name="b" prefill="$a"/>` | type `2` in `a`: `[2] [2]`. A reload: the same. Type `3` in `a`: `[3] [3]`; the same for a text input and a boolean input |
| `<math name="m" fixed>1</math><mathInput name="mi">$m</mathInput>` | shows `1 [1]`, a warning at the `<mathInput>` quoting `$m`. Type `5` in `mi`: `1 [1]` |
| `<math name="m" fixed>1</math><mathInput name="mi" disabled>$m</mathInput>` | shows `1 [1]`, no diagnostic |
| `<math name="m" fixed>1</math><section fixed><mathInput name="mi">$m</mathInput></section>` | shows `1 [1]`, no diagnostic |
| `<math name="a">x</math><math name="b">x</math><mathInput name="mi" bindValueTo="$a"/>` | shows `x x [x]`. Type `y` in `mi`: `y x [y]` |

**Exceptions.** What a formula can be run backward through: INTERACTION-1.3, INTERACTION-2.2. What
blocks a change: INTERACTION-1.5. A change to an attribute: ATTRIBUTES-2.2, ATTRIBUTES-2.3. A bare
reference to an input is its value, not a second input: REFERENCES-1.3. An `<updateValue>` aimed at
a value that can't change: ACTIONS-1.2. What is typed and not yet entered: INTERACTION-1.8; once
the input can't be edited: SAVING-2.4. A value tag that starts from another value once and then
changes on its own, `initialValue`: COPIES-1.7. What a math input's prefill is read as, with
`removeStrings` too: mathInput.prefill.

**Why.** An author who bound an input meant it to change something, so a binding that can't is
likely a mistake; one that only shows a value says so with `disabled`. A prefill is where the
reader starts, not something of theirs, so it follows what it refers to until the reader makes it
theirs by entering a value.

**Related.** INTERACTION-1.2, INTERACTION-1.6, INTERACTION-1.7, INTERACTION-1.8, ATTRIBUTES-2.3,
ACTIONS-1.2, REFERENCES-1.3, SAVING-2.4, DIAGNOSTICS-2.3, COPIES-1.7.

**Status.** Known violations: #3178 (the warning at a binding that can never write isn't given),
#3202 (a `<number>` or an `<integer>` takes an entry that isn't a number, or a blank, as `NaN`);
#3543 (the JavaScript core refuses `TRUE` and `FALSE` in capitals, and a word with spaces around
it, written to a `<boolean>`); #3552 (the cells core shows a `<boolean>` in a text input as nothing, or `document`,
and takes `1` and `0`, not the words); #3634 (the cells core refuses a value written
in place as an input's content); #3633 (the JavaScript core keeps a check in a
boolean input bound to a type mix); #3613 (the cells core: a text input bound to a number or a math);
#3602 (the cells core: a math input's prefill can't name another input); #3649 (the cells core: a
text input's prefill can't be a reference, and a boolean input's is a binding that writes back);
#3648 (the JavaScript core: an entry equal to the value the input already has doesn't end the
following of its prefill); #4075 (the JavaScript core: an entry that isn't a number, typed into an
input bound to a graph's bound, makes the bound `NaN`).

**Cases.**

```yaml case
name: an input with a reference child shows its value, and typing changes it
doenetML: <number name="n">3</number><mathInput name="mi">$n</mathInput>
expect: { shows: "3 [3]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "5 [5]" }
```

```yaml case
name: bindValueTo binds as a reference child does
doenetML: <number name="n">3</number><mathInput name="mi" bindValueTo="$n"/>
expect: { shows: "3 [3]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "5 [5]" }
```

```yaml case
name: a text input bound to a text
doenetML: <text name="t">hello</text><textInput name="ti">$t</textInput>
expect: { shows: "hello [hello]" }
steps:
    - do: typeText
      name: ti
      value: bye
      expect: { shows: "bye [bye]" }
```

```yaml case
name: a boolean input bound to a boolean
doenetML: <boolean name="b">false</boolean><booleanInput name="bi">$b</booleanInput>
expect: { shows: "false [false]" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "true [true]" }
```

```yaml case
name: a reference child comes before bindValueTo
doenetML: <number name="n">3</number><number name="k">4</number><mathInput name="mi" bindValueTo="$k">$n</mathInput>
expect: { shows: "3 4 [3]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "5 4 [5]" }
expectedFailures:
    cells:
        ref: "#3607"
        reason: "bindValueTo is used: the input shows 4, and typing writes k"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a bound input's prefill isn't used
doenetML: <number name="n">3</number><mathInput name="mi" prefill="7">$n</mathInput>
expect: { shows: "3 [3]" }
```

```yaml case
name: a text input and a boolean input bound by a child or by bindValueTo, and an extend of each
doenetML: |
    <text name="t">hello there</text><textInput name="a">$t</textInput><textInput name="b" bindValueTo="$t"/><textInput name="c" extend="$a"/>
    <boolean name="f">true</boolean><booleanInput name="d">$f</booleanInput><booleanInput name="e" bindValueTo="$f"/><booleanInput name="g" extend="$d"/>
expect: { shows: "hello there [hello there] [hello there] [hello there] true [true] [true] [true]" }
steps:
    - do: typeText
      name: c
      value: bye now
      expect: { shows: "bye now [bye now] [bye now] [bye now] true [true] [true] [true]" }
    - do: typeText
      name: b
      value: again
      expect: { shows: "again [again] [again] [again] true [true] [true] [true]" }
    - do: setBoolean
      name: e
      value: false
      expect: { shows: "again [again] [again] [again] false [false] [false] [false]" }
    - do: setBoolean
      name: g
      value: true
      expect: { shows: "again [again] [again] [again] true [true] [true] [true]" }
```

```yaml case
name: a reference child comes before bindValueTo on a text input and a boolean input
doenetML: |
    <text name="t">hello</text><text name="k">ignore me</text><textInput name="ti" bindValueTo="$k">$t</textInput>
    <boolean name="b">true</boolean><boolean name="f">false</boolean><booleanInput name="bi" bindValueTo="$f">$b</booleanInput>
expect: { shows: "hello ignore me [hello] true false [true]" }
steps:
    - do: typeText
      name: ti
      value: bye
      expect: { shows: "bye ignore me [bye] true false [true]" }
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "bye ignore me [bye] false false [false]" }
```

```yaml case
name: a value written in place as an input's content is what it is bound to, and comes before bindValueTo
doenetML: <textInput name="ti">hello</textInput><booleanInput name="bi">true</booleanInput><text name="k">ignore</text><textInput name="tk" bindValueTo="$k">there</textInput><p name="p">$ti $bi $tk</p>
expect: { shows: "[hello] [true] ignore [there] hello true there" }
steps:
    - do: typeText
      name: ti
      value: bye
      expect: { shows: "[bye] [true] ignore [there] bye true there" }
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "[bye] [false] ignore [there] bye false there" }
    - do: typeText
      name: tk
      value: now
      expect: { shows: "[bye] [false] ignore [now] bye false now" }
    - do: reload
      expect: { shows: "[bye] [false] ignore [now] bye false now" }
expectedFailures:
    cells:
        ref: "#3634"
        reason: "an input with content other than one reference is unsupported: an error, and no input"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<textInput name=\"ti\">hello</textInput>"'
            - 'after the load: unexpected error cells-unsupported at "<booleanInput name=\"bi\">true</booleanInput>"'
            - 'after the load: unexpected error cells-unsupported at "<textInput name=\"tk\" bindValueTo=\"$k\">there</textInput>"'
            - "after step 1 (typeText): Error"
```

```yaml case
name: a bound text input's or boolean input's prefill isn't used
doenetML: |
    <text name="t">hello there</text><textInput name="ti" prefill="bye now">$t</textInput><textInput name="tb" prefill="bye now" bindValueTo="$t"/>
    <boolean name="b">true</boolean><booleanInput name="bi" prefill="false">$b</booleanInput><booleanInput name="bb" prefill="false" bindValueTo="$b"/>
expect: { shows: "hello there [hello there] [hello there] true [true] [true]" }
steps:
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "hello there [hello there] [hello there] false [false] [false]" }
```

```yaml case
name: "a number refuses an entry that isn't a number: the input snaps back"
doenetML: <number name="n">3</number><mathInput name="mi">$n</mathInput><mathInput name="free"/>
expect: { shows: "3 [3] []" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "3 [3] []" }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
expectedFailures:
    js:
        ref: "#3202"
        reason: "the number takes the entry as NaN, and the input goes blank"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: "an integer takes a number that isn't an integer rounded, and refuses an entry that isn't a number"
doenetML: <integer name="n">5</integer><mathInput name="mi">$n</mathInput><number name="k">5</number><mathInput name="mk">$k</mathInput>
expect: { shows: "5 [5] 5 [5]" }
steps:
    - do: typeMath
      name: mi
      value: "31.5"
      expect: { shows: "32 [32] 5 [5]" }
    - do: typeMath
      name: mi
      value: "31"
      expect: { shows: "31 [31] 5 [5]" }
    - do: typeMath
      name: mi
      value: "-6.5"
      expect: { shows: "-6 [-6] 5 [5]" }
    - do: typeMath
      name: mk
      value: "31.5"
      expect: { shows: "-6 [-6] 31.5 [31.5]" }
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "-6 [-6] 31.5 [31.5]" }
expectedFailures:
    js:
        ref: "#3202"
        reason: "the integer takes the entry as NaN, and the input goes blank"
        fails:
            - "after step 5 (typeMath): shows"
```

```yaml case
name: "a number refuses a blank entry: the input snaps back"
doenetML: <number name="n">3</number><mathInput name="mi">$n</mathInput><mathInput name="free"/>
expect: { shows: "3 [3] []" }
steps:
    - do: typeMath
      name: mi
      value: ""
      expect: { shows: "3 [3] []" }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
expectedFailures:
    js:
        ref: "#3202"
        reason: "the number takes the blank as NaN"
        fails:
            - "after step 1 (typeMath): shows"
    cells:
        ref: "#3202"
        reason: "the number takes the blank as NaN"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: an input bound to nothing starts from its prefill and keeps what is typed
doenetML: <mathInput name="mi" prefill="2"/><p>$mi</p>
expect: { shows: "[2] 2" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 5" }
    - do: reload
      expect: { shows: "[5] 5" }
```

```yaml case
name: a math input follows a prefill that refers to another input until the reader enters a value
principle: INTERACTION-1.8
doenetML: <mathInput name="a" prefill="1"/><mathInput name="b" prefill="$a"/><p name="p">$b</p>
expect:
    shows: "[1] [1] 1"
    references:
        - { ref: $b, value: 1 }
steps:
    - do: typeMath
      name: a
      value: "2"
      expect:
          shows: "[2] [2] 2"
          references:
              - { ref: $b, value: 2 }
              - { ref: $b.valueChanged, value: false }
    - do: typeMath
      name: b
      value: "5"
      expect:
          shows: "[2] [5] 5"
          references:
              - { ref: $b, value: 5 }
              - { ref: $b.valueChanged, value: true }
    - do: typeMath
      name: a
      value: "3"
      expect:
          shows: "[3] [5] 5"
          references:
              - { ref: $b, value: 5 }
    - do: reload
      expect: { shows: "[3] [5] 5" }
    - do: typeMath
      name: a
      value: "4"
      expect:
          shows: "[4] [5] 5"
          references:
              - { ref: $b, value: 5 }
expectedFailures:
    cells:
        ref: "#3602"
        reason: "a prefill naming another input is unsupported: an error, and no input"
        fails:
            - "after the load: shows"
            - "after the load: $b is"
            - 'unexpected error cells-unsupported at "<mathInput name=\"b\" prefill=\"$a\"/>"'
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): $b is"
            - "after step 1 (typeMath): $b.valueChanged is"
            - "after step 2 (typeMath): Error"
```

```yaml case
name: a text input follows a prefill that refers to another input until the reader enters a value
principle: INTERACTION-1.8
doenetML: <textInput name="a" prefill="hi"/><textInput name="b" prefill="$a"/><p name="p">$b</p>
expect:
    shows: "[hi] [hi] hi"
    references:
        - { ref: $b, value: hi }
steps:
    - do: typeText
      name: a
      value: hello
      expect:
          shows: "[hello] [hello] hello"
          references:
              - { ref: $b, value: hello }
              - { ref: $b.valueChanged, value: false }
    - do: typeText
      name: b
      value: mine
      expect:
          shows: "[hello] [mine] mine"
          references:
              - { ref: $b, value: mine }
              - { ref: $b.valueChanged, value: true }
    - do: typeText
      name: a
      value: bye
      expect:
          shows: "[bye] [mine] mine"
          references:
              - { ref: $b, value: mine }
    - do: reload
      expect: { shows: "[bye] [mine] mine" }
    - do: typeText
      name: a
      value: later
      expect:
          shows: "[later] [mine] mine"
          references:
              - { ref: $b, value: mine }
expectedFailures:
    cells:
        ref: "#3649"
        reason: "a text input's prefill can't be a reference: an error, and no input"
        fails:
            - "after the load: shows"
            - "after the load: $b is"
            - 'unexpected error doenet-e0090 at "prefill=\"$a\""'
            - "after step 1 (typeText): shows"
            - "after step 1 (typeText): $b is"
            - "after step 1 (typeText): $b.valueChanged is"
            - "after step 2 (typeText): Error"
```

```yaml case
name: a boolean input follows a prefill that refers to another input until the reader enters a value
principle: INTERACTION-1.8
doenetML: <booleanInput name="a"/><booleanInput name="b" prefill="$a"/><p name="p">$b</p>
expect:
    shows: "[false] [false] false"
    references:
        - { ref: $b, value: false }
steps:
    - do: setBoolean
      name: a
      value: true
      expect:
          shows: "[true] [true] true"
          references:
              - { ref: $b, value: true }
              - { ref: $b.valueChanged, value: false }
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[true] [false] false"
          references:
              - { ref: $b, value: false }
              - { ref: $b.valueChanged, value: true }
    - do: setBoolean
      name: a
      value: false
      expect:
          shows: "[false] [false] false"
    - do: setBoolean
      name: a
      value: true
      expect:
          shows: "[true] [false] false"
          references:
              - { ref: $b, value: false }
    - do: reload
      expect: { shows: "[true] [false] false" }
    - do: setBoolean
      name: a
      value: false
      expect: { shows: "[false] [false] false" }
    - do: setBoolean
      name: a
      value: true
      expect:
          shows: "[true] [false] false"
          references:
              - { ref: $b, value: false }
expectedFailures:
    cells:
        ref: "#3649"
        reason: "the prefill is a binding: unchecking b unchecks a, and b keeps following a, after a reload too; valueChanged is 0 and never set (#3612)"
        fails:
            - "after step 2 (setBoolean): shows"
            - "after step 2 (setBoolean): $b.valueChanged is"
            - "after step 4 (setBoolean): shows"
            - "after step 4 (setBoolean): $b is"
            - "after step 5 (reload): shows"
            - "after step 7 (setBoolean): shows"
            - "after step 7 (setBoolean): $b is"
```

```yaml case
name: an entry equal to the value a math input already has ends the following of its prefill
principle: INTERACTION-1.8
doenetML: |
    <mathInput name="a" prefill="1"/><mathInput name="b" prefill="$a"/><mathInput name="c" prefill="$a"/>
    <p name="p">$b</p>
expect:
    shows: "[1] [1] [1] 1"
    references:
        - { ref: $b, value: 1 }
steps:
    - do: typeMath
      name: b
      value: "1"
      expect:
          shows: "[1] [1] [1] 1"
          references:
              - { ref: $b, value: 1 }
              - { ref: $b.valueChanged, value: false }
    - do: typeMath
      name: a
      value: "5"
      expect:
          shows: "[5] [1] [5] 1"
          references:
              - { ref: $b, value: 1 }
              - { ref: $b.valueChanged, value: false }
              - { ref: $c, value: 5 }
expectedFailures:
    js:
        ref: "#3648"
        reason: "an entry equal to the value the input already has doesn't end the following: b follows a to 5"
        fails:
            - "after step 2 (typeMath): shows"
            - "after step 2 (typeMath): $b is"
    cells:
        ref: "#3602"
        reason: "a prefill naming another input is unsupported: errors, and no inputs"
        fails:
            - "after the load: shows"
            - "after the load: $b is"
            - 'unexpected error cells-unsupported at "<mathInput name=\"b\" prefill=\"$a\"/>"'
            - 'unexpected error cells-unsupported at "<mathInput name=\"c\" prefill=\"$a\"/>"'
            - "after step 1 (typeMath): Error"
```

```yaml case
name: an entry equal to the value a text input already has ends the following of its prefill
principle: INTERACTION-1.8
doenetML: |
    <textInput name="a" prefill="x"/><textInput name="b" prefill="$a"/><textInput name="c" prefill="$a"/>
    <p name="p">$b</p>
expect:
    shows: "[x] [x] [x] x"
    references:
        - { ref: $b, value: x }
steps:
    - do: typeText
      name: b
      value: x
      expect:
          shows: "[x] [x] [x] x"
          references:
              - { ref: $b, value: x }
              - { ref: $b.valueChanged, value: false }
    - do: typeText
      name: a
      value: y
      expect:
          shows: "[y] [x] [y] x"
          references:
              - { ref: $b, value: x }
              - { ref: $b.valueChanged, value: false }
              - { ref: $c, value: y }
expectedFailures:
    js:
        ref: "#3648"
        reason: "an entry equal to the value the input already has doesn't end the following: b follows a to y"
        fails:
            - "after step 2 (typeText): shows"
            - "after step 2 (typeText): $b is"
    cells:
        ref: "#3649"
        reason: "a text input's prefill can't be a reference: errors, and no inputs"
        fails:
            - "after the load: shows"
            - "after the load: $b is"
            - 'unexpected error doenet-e0090 at "prefill=\"$a\""'
            - "after step 1 (typeText): Error"
```

```yaml case
name: after a reload before any entry, an input still follows its prefill as it is now
doenetML: |
    <mathInput name="a" prefill="1"/><mathInput name="b" prefill="$a"/>
    <textInput name="s" prefill="hi"/><textInput name="t" prefill="$s"/>
    <booleanInput name="c"/><booleanInput name="d" prefill="$c"/>
expect: { shows: "[1] [1] [hi] [hi] [false] [false]" }
steps:
    - do: typeMath
      name: a
      value: "2"
      expect: { shows: "[2] [2] [hi] [hi] [false] [false]" }
    - do: typeText
      name: s
      value: hello
      expect: { shows: "[2] [2] [hello] [hello] [false] [false]" }
    - do: setBoolean
      name: c
      value: true
      expect: { shows: "[2] [2] [hello] [hello] [true] [true]" }
    - do: reload
      expect:
          shows: "[2] [2] [hello] [hello] [true] [true]"
          references:
              - { ref: $b.valueChanged, value: false }
    - do: typeMath
      name: a
      value: "3"
      expect: { shows: "[3] [3] [hello] [hello] [true] [true]" }
    - do: typeText
      name: s
      value: bye
      expect: { shows: "[3] [3] [bye] [bye] [true] [true]" }
    - do: setBoolean
      name: c
      value: false
      expect:
          shows: "[3] [3] [bye] [bye] [false] [false]"
          references:
              - { ref: $b, value: 3 }
              - { ref: $t, value: bye }
              - { ref: $d, value: false }
expectedFailures:
    cells:
        ref: "#3649"
        reason: "a text input's prefill can't be a reference; a math input's can't name another input (#3602): errors, and no inputs"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<mathInput name=\"b\" prefill=\"$a\"/>"'
            - 'unexpected error doenet-e0090 at "prefill=\"$s\""'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeText): shows"
            - "after step 3 (setBoolean): shows"
            - "after step 4 (reload): shows"
            - "after step 4 (reload): $b.valueChanged is"
            - "after step 5 (typeMath): shows"
            - "after step 6 (typeText): shows"
            - "after step 7 (setBoolean): shows"
            - "after step 7 (setBoolean): $b is"
            - "after step 7 (setBoolean): $t is"
```

```yaml case
name: a binding to a fixed value is a warning, and typing snaps back
doenetML: <math name="m" fixed>1</math><mathInput name="mi">$m</mathInput><mathInput name="free"/>
expect:
    shows: "1 [1] []"
    diagnostics:
        - level: warning
          marks: <mathInput name="mi">$m</mathInput>
          quotes: [$m]
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect:
          shows: "1 [1] []"
          diagnostics:
              - level: warning
                marks: <mathInput name="mi">$m</mathInput>
                quotes: [$m]
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi">$m</mathInput>', quotes: ["$m"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$m</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$m</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$m</mathInput>"'
```

```yaml case
name: "a disabled input bound to a fixed value only shows it: no warning"
doenetML: <math name="m" fixed>1</math><mathInput name="mi" disabled>$m</mathInput>
expect: { shows: "1 [1]" }
```

```yaml case
name: "an input in a fixed section bound to a fixed value: no warning"
doenetML: <math name="m" fixed>1</math><section fixed><mathInput name="mi">$m</mathInput></section>
expect: { shows: "1 [1]" }
```

```yaml case
name: an input changes the math it is bound to, not another written the same
doenetML: |
    <math name="a">x</math>
    <math name="b">x</math>
    <mathInput name="i" bindValueTo="$a"/>
expect: { shows: "x x [x]" }
steps:
    - do: typeMath
      name: i
      value: "y"
      expect: { shows: "y x [y]" }
```

```yaml case
name: a math input bound to an angle, or to a math made from one, changes the math the angle is made from, or its radians or degrees; one its points measure changes nothing
principle: [REFERENCES-1.4, REFERENCES-2.2]
doenetML: |
    <setup><math name="m">pi/2</math><angle name="a" extend="$m"/><math name="m2">pi/3</math><angle name="a2" extend="$m2"/><math name="mm" extend="$a2"/>
    <math name="r">pi/2</math><angle name="ar" radians="$r"/><math name="d">90</math><angle name="ad" degrees="$d"/><angle name="t" through="(1,0) (0,0) (0,1)"/></setup>
    <mathInput name="i1">$a</mathInput><mathInput name="i2">$mm</mathInput><mathInput name="i3">$ar</mathInput><mathInput name="i4">$ad</mathInput><mathInput name="i5" bindValueTo="$t"/>
    <p name="p">$m $a.radians|$m2 $a2.radians|$r|$d|$t.degrees</p>
expect: { showsOf: [{ name: p, shows: '\frac{\pi}{2} \frac{\pi}{2}|\frac{\pi}{3} \frac{\pi}{3}|\frac{\pi}{2}|90|90' }] }
steps:
    - { do: typeMath, name: i1, value: "1", expect: {} }
    - { do: typeMath, name: i2, value: "2", expect: {} }
    - { do: typeMath, name: i3, value: "3", expect: {} }
    - { do: typeMath, name: i4, value: "\\pi", expect: {} }
    - { do: typeMath, name: i5, value: "1", expect: { showsOf: [{ name: p, shows: "1 1|2 2|3|180|90" }] } }
expectedFailures:
    cells:
        ref: "#4371"
        reason: "a typed π changes nothing back through the degrees"
        fails:
            - "after step 5 (typeMath): p shows"
```

```yaml case
name: a number made from a text, or reading one, passes a typed number to the text, and refuses an entry that isn't a number
principle: [REFERENCES-1.4, REFERENCES-2.2]
doenetML: |
    <textInput name="ti" prefill="3"/><setup><text name="t">4</text><number name="a" extend="$ti"/><number name="b">$ti</number><number name="c" extend="$t"/></setup>
    <mathInput name="ia" bindValueTo="$a"/><mathInput name="ib" bindValueTo="$b"/><mathInput name="ic" bindValueTo="$c"/>
    <p name="p">$ti $a $b|$t $c</p>
expect: { showsOf: [{ name: p, shows: "3 3 3|4 4" }] }
steps:
    - { do: typeMath, name: ia, value: "7", expect: { showsOf: [{ name: p, shows: "7 7 7|4 4" }] } }
    - { do: typeMath, name: ib, value: "2", expect: { showsOf: [{ name: p, shows: "2 2 2|4 4" }] } }
    - { do: typeMath, name: ic, value: "9", expect: { showsOf: [{ name: p, shows: "2 2 2|9 9" }] } }
    - { do: typeMath, name: ib, value: x, expect: { showsOf: [{ name: p, shows: "2 2 2|9 9" }, { name: ib, shows: "[2]" }] } }
    - { do: typeMath, name: ic, value: x, expect: { showsOf: [{ name: p, shows: "2 2 2|9 9" }, { name: ic, shows: "[9]" }] } }
    - { do: typeMath, name: ic, value: "7", expect: { showsOf: [{ name: p, shows: "2 2 2|7 7" }] } }
expectedFailures:
    cells:
        ref: "#4452"
        reason: "a change back through a number that reads a text does nothing"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
            - "after step 4 (typeMath): p shows"
            - "after step 4 (typeMath): ib shows"
            - "after step 5 (typeMath): p shows"
            - "after step 5 (typeMath): ic shows"
            - "after step 6 (typeMath): p shows"
```

### INTERACTION-1.8: what is typed is an input's immediateValue; only what is entered becomes its value

**Rule.** An input the reader types into, a `<textInput>` or a `<mathInput>`, has two values. Its
`immediateValue` is what is in it as the reader types: it changes with each keystroke, and so does
whatever reads `$ti.immediateValue`. Its `value` is what the reader entered, by pressing Enter or
leaving the input. Only an entry changes the `value`, what the input is bound to (INTERACTION-1.1)
and every reference to the input (REFERENCES-1.3); while the reader types, they keep what they were.
Entering asks the value to change; if the value refuses the entry, `immediateValue` snaps back to it
too. While nothing is being typed, `immediateValue` is `value`, and an extend of the input, the same
input again (REFERENCES-1.3), shows the same edit. A change to the `value` from elsewhere, such as an
entry in what the input is bound to, replaces an edit not entered: `immediateValue` is the new
value, and the edit is gone, whatever the value becomes after. A write to an input's `immediateValue` from
elsewhere, such as an entry in another input bound to `$ti.immediateValue`, enters it: the input's
`value` becomes what was written (#3618). `valueChanged` is `false` until the reader enters a value in
the input, and `true` after; `immediateValueChanged` is `false` until the reader types in it. An
entry the same as the value the input already has, its own text entered again, the same expression
as written in a math input (`x+1` entered in one holding `x+1`; `1+x` is a change), a boolean input
set to the value it has, or a choice input given the choice it has, isn't a change: `valueChanged`
stays as it was (#3617). They mark only the input the reader typed into and entered, checked, or
chose in: an input the change is written back to through a binding isn't marked, and an
`<updateValue>` marks nothing (#3617). A `<booleanInput>` has no edit: checking or unchecking it is
entering it, and it has `valueChanged`, but neither `immediateValue` nor `immediateValueChanged` (#3622).

**Examples.**
| Written | Result |
|---|---|
| `<textInput name="ti" prefill="hello"/><textInput name="tc" extend="$ti"/><textInput name="tb" bindValueTo="$ti"/><p>$ti\|$ti.immediateValue</p>` | shows `[hello] [hello] [hello] hello\|hello`. Edit `ti` to `bye`: `[bye] [bye] [hello] hello\|bye`. Enter it: `[bye] [bye] [bye] bye\|bye` |
| `<text name="t">can't <text>update</text> <text>me</text></text><textInput name="ti">$t</textInput>` | edit `ti` to `gone`: `can't update me [gone]`. Enter it: `can't update me [can't update me]` |
| `<textInput name="x" prefill="1"/><textInput name="w" bindValueTo="$x"/>` | edit `w` to `6`: `[1] [6]`. Enter `8` in `x`: `[8] [8]`, and the edit `6` is gone |
| `<textInput name="a" prefill="hi"/><textInput name="b" bindValueTo="$a.immediateValue"/>` | type `yo` in `b` and enter it: `[yo] [yo]`, and `$a` is `yo` |
| `<textInput name="a"/><textInput name="c" bindValueTo="$a"/>` | type `x` in `c` and enter it: `$c.valueChanged` is `true`, `$a.valueChanged` `false` |
| `<textInput name="a" prefill="apple"/><booleanInput name="c"/>` | enter `apple` in `a`, set `c` to unchecked: `$a.valueChanged` and `$c.valueChanged` are `false` |
| `<textInput name="a"/><booleanInput name="c"/>` | `$a.valueChanged`, `$a.immediateValueChanged` and `$c.valueChanged` are `false`. Edit `a` to `x`: `$a.immediateValueChanged` is `true`, `$a.valueChanged` `false`. Enter it: `$a.valueChanged` is `true`. Check `c`: `$c.valueChanged` is `true` |

**Exceptions.** An edit not entered, once the input can't be the one being edited: SAVING-2.4. What
the bound value takes: INTERACTION-1.1, INTERACTION-2.2. Before any entry, an input bound to nothing
follows its `prefill` (INTERACTION-1.1): a change to the prefill changes the `value`, and isn't an
entry, so `valueChanged` stays `false`. An entry equal to the value ends that following, and isn't a
change either: `valueChanged` stays `false`.

**Why.** A reader is still deciding while typing: a half-typed entry shouldn't change the document,
check an answer or set off an action. An author who wants to follow each keystroke reads
`immediateValue`.

**Related.** INTERACTION-1.1, SAVING-2.4, REFERENCES-1.3.

**Status.** Known violations: #3612 (the cells core gives `valueChanged` and
`immediateValueChanged` as `1` and `0`, and never sets a boolean input's `valueChanged`);
#3631 (the JavaScript core marks an input a change is written back to through a
binding, and an `<updateValue>`'s target); #3638 (the JavaScript core marks a boolean input set to the
value it has); #3697 (the JavaScript core marks a choice input given the choice it has); #3460 (the cells core: a bound math input has no edit); #4434 (the cells
core: an edit comes back when its value returns to what the edit was typed over, and is entered
while its case is withheld or at a reload).

**Cases.**

```yaml case
name: what is typed is the immediate value, only an entry changes the value and what it is bound to, and an extend shows the same edit
doenetML: <textInput name="ti" prefill="hello"/><textInput name="tc" extend="$ti"/><textInput name="tb" bindValueTo="$ti"/><p name="p">$ti|$ti.immediateValue</p>
expect: { shows: "[hello] [hello] [hello] hello|hello" }
steps:
    - do: editText
      name: ti
      value: bye
      expect:
          shows: "[bye] [bye] [hello] hello|bye"
          references:
              - { ref: $ti, value: hello }
              - { ref: $ti.value, value: hello }
              - { ref: $ti.immediateValue, value: bye }
              - { ref: $tc.immediateValue, value: bye }
    - do: typeText
      name: ti
      value: bye
      expect: { shows: "[bye] [bye] [bye] bye|bye" }
    - do: editText
      name: tb
      value: abc
      expect: { shows: "[bye] [bye] [abc] bye|bye" }
    - do: typeText
      name: tb
      value: abc
      expect: { shows: "[abc] [abc] [abc] abc|abc" }
    - do: editText
      name: tc
      value: xyz
      expect: { shows: "[xyz] [xyz] [abc] abc|xyz" }
    - do: typeText
      name: tc
      value: xyz
      expect: { shows: "[xyz] [xyz] [xyz] xyz|xyz" }
```

```yaml case
name: an entry the value refuses snaps back what is typed too
doenetML: <text name="t">can't <text>update</text> <text>me</text></text><textInput name="ti">$t</textInput><textInput name="free"/>
expect:
    shows: "can't update me [can't update me] []"
    diagnostics:
        - { level: warning, marks: <textInput name="ti">$t</textInput>, quotes: [$t] }
steps:
    - do: editText
      name: ti
      value: gone
      expect:
          shows: "can't update me [gone] []"
          references:
              - { ref: $ti, value: "can't update me" }
          diagnostics:
              - { level: warning, marks: <textInput name="ti">$t</textInput>, quotes: [$t] }
    - do: typeText
      name: ti
      value: gone
      expect:
          shows: "can't update me [can't update me] []"
          references:
              - { ref: $ti.immediateValue, value: "can't update me" }
          diagnostics:
              - { level: warning, marks: <textInput name="ti">$t</textInput>, quotes: [$t] }
    - do: typeText
      name: free
      value: a
      expect:
          showsOf:
              - { name: free, shows: "[a]" }
          diagnostics:
              - { level: warning, marks: <textInput name="ti">$t</textInput>, quotes: [$t] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<textInput name=\"ti\">$t</textInput>"'
            - 'after step 1 (editText): no warning at "<textInput name=\"ti\">$t</textInput>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"ti\">$t</textInput>"'
            - 'after step 3 (typeText): no warning at "<textInput name=\"ti\">$t</textInput>"'
    cells:
        ref: "#3178"
        reason: "no warning at the binding: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<textInput name=\"ti\">$t</textInput>"'
            - 'after step 1 (editText): no warning at "<textInput name=\"ti\">$t</textInput>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"ti\">$t</textInput>"'
            - 'after step 3 (typeText): no warning at "<textInput name=\"ti\">$t</textInput>"'
```

```yaml case
name: what reads immediateValue follows each keystroke
doenetML: <textInput name="a" prefill="hi"/><textInput name="b" bindValueTo="$a.immediateValue"/><p name="p">$a|$a.immediateValue</p>
expect: { shows: "[hi] [hi] hi|hi" }
steps:
    - do: editText
      name: a
      value: bye
      expect:
          shows: "[bye] [bye] hi|bye"
          references:
              - { ref: $a, value: hi }
              - { ref: $b, value: bye }
    - do: typeText
      name: a
      value: bye
      expect: { shows: "[bye] [bye] bye|bye" }
```

```yaml case
name: valueChanged and immediateValueChanged say whether the reader entered or typed
doenetML: <textInput name="a"/><textInput name="b" prefill="apple"/><booleanInput name="c"/>
expect:
    references:
        - { ref: $a.valueChanged, value: false }
        - { ref: $a.immediateValueChanged, value: false }
        - { ref: $b.valueChanged, value: false }
        - { ref: $c.valueChanged, value: false }
steps:
    - do: editText
      name: a
      value: x
      expect:
          references:
              - { ref: $a.valueChanged, value: false }
              - { ref: $a.immediateValueChanged, value: true }
              - { ref: $b.immediateValueChanged, value: false }
    - do: typeText
      name: a
      value: x
      expect:
          references:
              - { ref: $a.valueChanged, value: true }
              - { ref: $b.valueChanged, value: false }
    - do: setBoolean
      name: c
      value: true
      expect:
          references:
              - { ref: $c.valueChanged, value: true }
    - do: reload
      expect:
          references:
              - { ref: $a.valueChanged, value: true }
              - { ref: $b.valueChanged, value: false }
              - { ref: $c.valueChanged, value: true }
    - do: load
      expect:
          references:
              - { ref: $a.valueChanged, value: false }
              - { ref: $c.valueChanged, value: false }
expectedFailures:
    cells:
        ref: "#3612"
        reason: "valueChanged and immediateValueChanged are 1 or 0, not booleans, and checking a boolean input never sets its valueChanged"
        fails:
            - "after step 3 (setBoolean): $c.valueChanged is"
            - "after step 4 (reload): $c.valueChanged is"
```

```yaml case
name: an entry the same as the value the input has isn't a change, and leaves valueChanged as it was
doenetML: <textInput name="a" prefill="apple"/><booleanInput name="c"/><boolean name="f">true</boolean><booleanInput name="g">$f</booleanInput>
expect: { shows: "[apple] [false] true [true]" }
steps:
    - do: typeText
      name: a
      value: apple
      expect:
          references:
              - { ref: $a.valueChanged, value: false }
    - do: setBoolean
      name: c
      value: false
      expect:
          references:
              - { ref: $c.valueChanged, value: false }
    - do: setBoolean
      name: g
      value: true
      expect:
          references:
              - { ref: $g.valueChanged, value: false }
    - do: typeText
      name: a
      value: pear
      expect:
          references:
              - { ref: $a.valueChanged, value: true }
    - do: typeText
      name: a
      value: pear
      expect:
          references:
              - { ref: $a.valueChanged, value: true }
    - do: setBoolean
      name: c
      value: true
      expect:
          references:
              - { ref: $c.valueChanged, value: true }
    - do: setBoolean
      name: c
      value: true
      expect:
          references:
              - { ref: $c.valueChanged, value: true }
expectedFailures:
    js:
        ref: "#3638"
        reason: "a boolean input set to the value it has is marked changed"
        fails:
            - "after step 2 (setBoolean): $c.valueChanged is"
            - "after step 3 (setBoolean): $g.valueChanged is"
    cells:
        ref: "#3612"
        reason: "valueChanged is 1 or 0, not a boolean, and checking a boolean input never sets its valueChanged"
        fails:
            - "after step 6 (setBoolean): $c.valueChanged is"
            - "after step 7 (setBoolean): $c.valueChanged is"
```

```yaml case
name: a math input's valueChanged says whether the reader entered a value, and an entry the same as its value isn't a change
doenetML: <mathInput name="m" prefill="2"/><mathInput name="k"/>
expect:
    references:
        - { ref: $m.valueChanged, value: false }
        - { ref: $k.valueChanged, value: false }
steps:
    - do: typeMath
      name: m
      value: "2"
      expect:
          references:
              - { ref: $m.valueChanged, value: false }
    - do: typeMath
      name: m
      value: "3"
      expect:
          references:
              - { ref: $m.valueChanged, value: true }
              - { ref: $k.valueChanged, value: false }
    - do: reload
      expect:
          references:
              - { ref: $m.valueChanged, value: true }
              - { ref: $k.valueChanged, value: false }
```

```yaml case
name: only the input the reader entered a value in is marked changed, not one written back to, nor an updateValue's target
doenetML: |
    <textInput name="a"/><textInput name="c" bindValueTo="$a"/><booleanInput name="x"/><booleanInput name="y">$x</booleanInput>
    <textInput name="t" prefill="a"/><updateValue name="u" target="$t" newValue="hello" type="text"/>
    <textInput name="p" prefill="apple"/><textInput name="q">$p.immediateValue</textInput>
expect: { shows: "[] [] [false] [false] [a] [apple] [apple]" }
steps:
    - do: editText
      name: c
      value: yy
      expect:
          shows: "[] [yy] [false] [false] [a] [apple] [apple]"
          references:
              - { ref: $c.immediateValueChanged, value: true }
              - { ref: $a.immediateValueChanged, value: false }
    - do: typeText
      name: c
      value: yy
      expect:
          shows: "[yy] [yy] [false] [false] [a] [apple] [apple]"
          references:
              - { ref: $c.valueChanged, value: true }
              - { ref: $a.valueChanged, value: false }
              - { ref: $a.immediateValueChanged, value: false }
    - do: setBoolean
      name: y
      value: true
      expect:
          shows: "[yy] [yy] [true] [true] [a] [apple] [apple]"
          references:
              - { ref: $y.valueChanged, value: true }
              - { ref: $x.valueChanged, value: false }
    - do: click
      name: u
      expect:
          shows: "[yy] [yy] [true] [true] [hello] [apple] [apple]"
          references:
              - { ref: $t.valueChanged, value: false }
              - { ref: $t.immediateValueChanged, value: false }
    - do: typeText
      name: q
      value: pear
      expect:
          shows: "[yy] [yy] [true] [true] [hello] [pear] [pear]"
          references:
              - { ref: $q.valueChanged, value: true }
              - { ref: $p.valueChanged, value: false }
              - { ref: $p.immediateValueChanged, value: false }
expectedFailures:
    js:
        ref: "#3631"
        reason: "the input a change is written back to, its value or its immediate value, and an updateValue's target, are marked changed"
        fails:
            - "after step 2 (typeText): $a.valueChanged is"
            - "after step 2 (typeText): $a.immediateValueChanged is"
            - "after step 3 (setBoolean): $x.valueChanged is"
            - "after step 4 (click): $t.valueChanged is"
            - "after step 4 (click): $t.immediateValueChanged is"
            - "after step 5 (typeText): $p.valueChanged is"
            - "after step 5 (typeText): $p.immediateValueChanged is"
    cells:
        ref: "#3612"
        reason: "valueChanged and immediateValueChanged are 1 or 0, not booleans, and checking a boolean input never sets its valueChanged"
        fails:
            - "after step 3 (setBoolean): $y.valueChanged is"
```

```yaml case
name: a write to an input's immediateValue from another input enters it
doenetML: <textInput name="a" prefill="hi"/><textInput name="b" bindValueTo="$a.immediateValue"/><p name="p">$a</p>
expect: { shows: "[hi] [hi] hi" }
steps:
    - do: typeText
      name: b
      value: yo
      expect:
          shows: "[yo] [yo] yo"
          references:
              - { ref: $a, value: yo }
              - { ref: $a.value, value: yo }
    - do: reload
      expect: { shows: "[yo] [yo] yo" }
```

```yaml case
name: a value changing from elsewhere replaces a text input's edit, which doesn't come back when the value returns while the input's case is withheld
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <textInput name="x" prefill="1"/>
    <conditionalContent name="cc"><case condition="$b"><textInput name="w" bindValueTo="$x"/></case></conditionalContent>
    <p>$x</p>
expect: { shows: "[true] [1] [1] 1" }
steps:
    # the value changes while the edit is shown, then comes back while the case is withheld
    - { do: editText, name: cc.w, value: "6", expect: { shows: "[true] [1] [6] 1" } }
    - { do: typeText, name: x, value: "8", expect: { shows: "[true] [8] [8] 8" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [8] 8" } }
    - { do: typeText, name: x, value: "1", expect: { shows: "[false] [1] 1" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [1] [1] 1" } }
    # the value changes to the edit itself, and the edit is the value
    - { do: typeText, name: cc.w, value: "4", expect: { shows: "[true] [4] [4] 4" } }
    - { do: editText, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeText, name: x, value: "6", expect: { shows: "[true] [6] [6] 6" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [6] 6" } }
    - { do: typeText, name: x, value: "4", expect: { shows: "[false] [4] 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    # the same through a reload while the case is withheld, from an entered value
    - { do: typeText, name: cc.w, value: "4", expect: { shows: "[true] [4] [4] 4" } }
    - { do: editText, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeText, name: x, value: "6", expect: { shows: "[true] [6] [6] 6" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [6] 6" } }
    - { do: typeText, name: x, value: "4", expect: { shows: "[false] [4] 4" } }
    - { do: reload, expect: { shows: "[false] [4] 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    # the value comes back while the input is shown, and through a reload
    - { do: typeText, name: cc.w, value: "1", expect: { shows: "[true] [1] [1] 1" } }
    - { do: editText, name: cc.w, value: "6", expect: { shows: "[true] [1] [6] 1" } }
    - { do: typeText, name: x, value: "8", expect: { shows: "[true] [8] [8] 8" } }
    - { do: typeText, name: x, value: "1", expect: { shows: "[true] [1] [1] 1" } }
    - { do: reload, expect: { shows: "[true] [1] [1] 1" } }
    # with an else, without a reload and through one
    - do: load
      doenetML: |
          <booleanInput name="b" prefill="true"/>
          <textInput name="x" prefill="4"/>
          <conditionalContent name="cc"><case condition="$b"><textInput name="w" bindValueTo="$x"/></case><else>no</else></conditionalContent>
          <p>$x</p>
      expect: { shows: "[true] [4] [4] 4" }
    - { do: editText, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeText, name: x, value: "6", expect: { shows: "[true] [6] [6] 6" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [6] no 6" } }
    - { do: typeText, name: x, value: "4", expect: { shows: "[false] [4] no 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    - { do: typeText, name: cc.w, value: "4", expect: { shows: "[true] [4] [4] 4" } }
    - { do: editText, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeText, name: x, value: "6", expect: { shows: "[true] [6] [6] 6" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [6] no 6" } }
    - { do: typeText, name: x, value: "4", expect: { shows: "[false] [4] no 4" } }
    - { do: reload, expect: { shows: "[false] [4] no 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
expectedFailures:
    cells:
        ref: "#4434"
        reason: "the edit comes back when the value returns to what it was typed over, and is entered while the case is withheld or at a reload"
        fails:
            - "after step 4 (typeText): shows"
            - "after step 5 (setBoolean): shows"
            - "after step 10 (typeText): shows"
            - "after step 11 (setBoolean): shows"
            - "after step 16 (typeText): shows"
            - "after step 17 (reload): shows"
            - "after step 18 (setBoolean): shows"
            - "after step 22 (typeText): shows"
            - "after step 23 (reload): shows"
            - "after step 28 (typeText): shows"
            - "after step 29 (setBoolean): shows"
            - "after step 34 (typeText): shows"
            - "after step 35 (reload): shows"
            - "after step 36 (setBoolean): shows"
```

```yaml case
name: a choice input's valueChanged says whether the reader chose, and choosing the choice it has isn't a change
doenetML: |
    <choiceInput name="ci" preselectChoice="2"><choice>Yes</choice><choice>No</choice></choiceInput>
    <choiceInput name="cj"><choice>Yes</choice><choice>No</choice></choiceInput>
    <p name="p">$ci.valueChanged $cj.valueChanged</p>
expect: { shows: "[No] [] false false" }
steps:
    - do: choose
      name: ci
      text: "No"
      expect: { shows: "[No] [] false false" }
    - do: choose
      name: cj
      text: "No"
      expect: { shows: "[No] [No] false true" }
    - do: choose
      name: ci
      text: "Yes"
      expect: { shows: "[Yes] [No] true true" }
    - do: reload
      expect: { shows: "[Yes] [No] true true" }
expectedFailures:
    js:
        ref: "#3697"
        reason: "choosing the choice it has marks it changed"
        fails:
            - "after step 1 (choose): shows"
            - "after step 2 (choose): shows"
    cells:
        ref: "#3696"
        reason: "valueChanged is 1 or 0, not a boolean; preselectChoice is an unsupported attribute (#2995)"
        fails:
            - "after step 1 (choose): shows"
            - "after step 2 (choose): shows"
```

```yaml case
name: only the choice input the reader chose in is marked changed, not the one it is bound to
doenetML: |
    <choiceInput name="a" inline><choice>Yes</choice><choice>No</choice></choiceInput>
    <choiceInput name="b" bindValueTo="$a.values"><choice>Yes</choice><choice>No</choice></choiceInput>
    <p name="p">$a.valueChanged $b.valueChanged</p>
expect: { shows: "[] [] false false" }
steps:
    - do: choose
      name: a
      text: "Yes"
      expect: { shows: "[Yes] [Yes] true false" }
    - do: load
      expect: { shows: "[] [] false false" }
    - do: choose
      name: b
      text: "No"
      expect: { shows: "[No] [No] false true" }
expectedFailures:
    js:
        ref: "#3631"
        reason: "the choice input the change is written back to is marked changed"
        fails:
            - "after step 3 (choose): shows"
    cells:
        ref: "#2995"
        reason: "a choice input bound to a list (values) is refused: an error in its place; valueChanged is 1 or 0 (#3696)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"b\" bindValueTo=\"$a.values\">'
            - "after step 1 (choose): shows"
            - 'after step 1 (choose): unexpected error cells-unsupported at "<choiceInput name=\"b\" bindValueTo=\"$a.values\">'
            - "after step 2 (load): shows"
            - 'after step 2 (load): unexpected error cells-unsupported at "<choiceInput name=\"b\" bindValueTo=\"$a.values\">'
            - 'after step 3 (choose): Error: "b" is a <_error>'
```

### INTERACTION-1.7: an input bound to a list sets the list as a whole

**Rule.** `<mathInput list>` bound to a list writes what the reader enters to it as a whole, as
`<updateValue target="$l">` would with that value (ACTIONS-1.4): a list of its own entries takes
any number of them; a list whose entries come from elsewhere takes the same number, writing each
through to where it comes from; a list whose whole content is one list passes the entry to it. An
entry the list can't take (another count where it is fixed, more than `maxNumber`, a `<sequence>`,
even one written `fixed="false"`, a `<collect>`, `<sort>`, `<shuffle>` or `fixed` list) snaps back
whole, with no diagnostic at the entry. A binding that the DoenetML shows can never take an entry gives,
at load, the warning of a binding that can never write (INTERACTION-1.1): one to a `fixed` list, a
`<sequence>` whose entries are fixed (INHERITANCE-2.3), a `<collect>`, a `<sort>` or a `<shuffle>`.
A `<sequence fixed="false">` gives no warning, since an entry of it can be written on its own
(INHERITANCE-2.3), though the list input's entry snaps back. Bound to one math, the input sees a
list of one entry: one entry is written to it, and more snap back.

**Examples.**
| Written | Result |
|---|---|
| `<list name="l" type="math">1 2</list><mathInput name="mi" list>$l</mathInput>` | shows `1, 2 [1, 2]`. Type `1,2,3` in `mi`: `1, 2, 3 [1, 2, 3]`. A reload: the same |
| `<number name="a">1</number><number name="b">2</number><list name="l">$a $b</list><mathInput name="mi" list>$l</mathInput>` | type `5,6` in `mi`: `5 6 5, 6 [5, 6]`. Type `7,8,9`: `5 6 5, 6 [5, 6]` |
| `<list name="l" type="math" maxNumber="3">1 2</list><mathInput name="mi" list>$l</mathInput>` | type `1,2,3,4` in `mi`: `1, 2 [1, 2]` |
| `<math name="m">x</math><mathInput name="mi" list>$m</mathInput>` | type `y` in `mi`: `y [y]`. Type `y,z`: `y [y]` |

**Exceptions.** What an action does with a list: ACTIONS-1.4. An entry's dimension:
INTERACTION-1.6.

**Related.** INTERACTION-1.1, ACTIONS-1.4, LISTS-2.5.

**Status.** Known violations: #3178 (the warning at a binding that can never write isn't given).

**Cases.**

```yaml case
name: a list input bound to a list of its own entries can change its count
doenetML: <list name="l" type="math">1 2</list><mathInput name="mi" list>$l</mathInput>
expect: { shows: "1, 2 [1, 2]" }
steps:
    - do: typeMath
      name: mi
      value: 1,2,3
      expect: { shows: "1, 2, 3 [1, 2, 3]" }
    - do: reload
      expect: { shows: "1, 2, 3 [1, 2, 3]" }
expectedFailures:
    cells:
        ref: "#3610"
        reason: "<mathInput list> bound by its content writes each entry, and keeps the list's count: typing a third entry snaps back"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (reload): shows"
```

```yaml case
name: a list input bound to a list of references writes each entry, and keeps its count
doenetML: <number name="a">1</number><number name="b">2</number><list name="l">$a $b</list><mathInput name="mi" list>$l</mathInput>
expect: { shows: "1 2 1, 2 [1, 2]" }
steps:
    - do: typeMath
      name: mi
      value: 5,6
      expect: { shows: "5 6 5, 6 [5, 6]" }
    - do: typeMath
      name: mi
      value: 7,8,9
      expect: { shows: "5 6 5, 6 [5, 6]" }
```

```yaml case
name: past maxNumber an edit snaps back
doenetML: <list name="l" type="math" maxNumber="3">1 2</list><mathInput name="mi" list>$l</mathInput><mathInput name="free"/>
expect: { shows: "1, 2 [1, 2] []" }
steps:
    - do: typeMath
      name: mi
      value: 1,2,3,4
      expect: { shows: "1, 2 [1, 2] []" }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "5 [5] [1]" }
expectedFailures:
    cells:
        ref: "#3610"
        reason: "a list input bound by its content keeps the list's count: one entry snaps back"
        fails:
            - "after step 3 (typeMath): shows"
```

```yaml case
name: a fixed list and a sequence take no entry from a list input, a binding that can never write
doenetML: |
    <list name="l" type="math" fixed>1 2</list><mathInput name="mi" list bindValueTo="$l"/>
    <sequence name="s" length="2"/><mathInput name="ms" list bindValueTo="$s"/>
    <mathInput name="free"/>
expect:
    shows: "1, 2 [1, 2] 1, 2 [1, 2] []"
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi" list bindValueTo="$l"/>', quotes: [$l] }
        - { level: warning, marks: '<mathInput name="ms" list bindValueTo="$s"/>', quotes: [$s] }
steps:
    - do: typeMath
      name: mi
      value: 5,6
      expect:
          shows: "1, 2 [1, 2] 1, 2 [1, 2] []"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" list bindValueTo="$l"/>', quotes: [$l] }
              - { level: warning, marks: '<mathInput name="ms" list bindValueTo="$s"/>', quotes: [$s] }
    - do: typeMath
      name: ms
      value: 5,6
      expect:
          shows: "1, 2 [1, 2] 1, 2 [1, 2] []"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" list bindValueTo="$l"/>', quotes: [$l] }
              - { level: warning, marks: '<mathInput name="ms" list bindValueTo="$s"/>', quotes: [$s] }
    - do: typeMath
      name: mi
      value: 7,8,9
      expect:
          shows: "1, 2 [1, 2] 1, 2 [1, 2] []"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" list bindValueTo="$l"/>', quotes: [$l] }
              - { level: warning, marks: '<mathInput name="ms" list bindValueTo="$s"/>', quotes: [$s] }
    - do: typeMath
      name: ms
      value: 7,8,9
      expect:
          shows: "1, 2 [1, 2] 1, 2 [1, 2] []"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" list bindValueTo="$l"/>', quotes: [$l] }
              - { level: warning, marks: '<mathInput name="ms" list bindValueTo="$s"/>', quotes: [$s] }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" list bindValueTo="$l"/>', quotes: [$l] }
              - { level: warning, marks: '<mathInput name="ms" list bindValueTo="$s"/>', quotes: [$s] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the inputs snap back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after the load: no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
    cells:
        ref: "#3178"
        reason: "no warning: the inputs snap back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after the load: no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mi\" list bindValueTo'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"ms\" list bindValueTo'
```

```yaml case
name: a sequence with fixed="false" takes no entry from a list input, and gives no warning
doenetML: <sequence name="s" length="2" fixed="false"/><mathInput name="ms" list bindValueTo="$s"/><mathInput name="free"/>
expect: { shows: "1, 2 [1, 2] []" }
steps:
    - do: typeMath
      name: ms
      value: 5,6
      expect: { shows: "1, 2 [1, 2] []" }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
```

```yaml case
name: a list input bound to a sort, a collect or a shuffle is a warning, and snaps back
doenetML: |
    <list name="l" type="math">2 1</list>
    <sort name="so">$l</sort><mathInput name="mso" list bindValueTo="$so"/>
    <group name="g"><math>1</math><math>2</math></group>
    <collect name="c" componentType="math" from="$g"/><mathInput name="mc" list bindValueTo="$c"/>
    <shuffle name="sh">$l</shuffle><mathInput name="msh" list bindValueTo="$sh"/>
    <mathInput name="free"/>
expect:
    showsOf:
        - { name: msh, shows: "[«o»]" }
    diagnostics:
        - { level: warning, marks: '<mathInput name="mso" list bindValueTo="$so"/>' }
        - { level: warning, marks: '<mathInput name="mc" list bindValueTo="$c"/>' }
        - { level: warning, marks: '<mathInput name="msh" list bindValueTo="$sh"/>' }
steps:
    - do: typeMath
      name: mso
      value: 5,6
      expect:
          showsOf:
              - { name: mso, shows: "[1, 2]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mso" list bindValueTo="$so"/>' }
              - { level: warning, marks: '<mathInput name="mc" list bindValueTo="$c"/>' }
              - { level: warning, marks: '<mathInput name="msh" list bindValueTo="$sh"/>' }
    - do: typeMath
      name: msh
      value: 5,6
      expect:
          showsOf:
              - { name: msh, shows: "[«o»]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mso" list bindValueTo="$so"/>' }
              - { level: warning, marks: '<mathInput name="mc" list bindValueTo="$c"/>' }
              - { level: warning, marks: '<mathInput name="msh" list bindValueTo="$sh"/>' }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mso" list bindValueTo="$so"/>' }
              - { level: warning, marks: '<mathInput name="mc" list bindValueTo="$c"/>' }
              - { level: warning, marks: '<mathInput name="msh" list bindValueTo="$sh"/>' }
    - do: typeMath
      name: mc
      value: 5,6
      expect:
          showsOf:
              - { name: mc, shows: "[1, 2]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mso" list bindValueTo="$so"/>' }
              - { level: warning, marks: '<mathInput name="mc" list bindValueTo="$c"/>' }
              - { level: warning, marks: '<mathInput name="msh" list bindValueTo="$sh"/>' }
    - do: typeMath
      name: mc
      value: 5,6,7
      expect:
          showsOf:
              - { name: mc, shows: "[1, 2]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mso" list bindValueTo="$so"/>' }
              - { level: warning, marks: '<mathInput name="mc" list bindValueTo="$c"/>' }
              - { level: warning, marks: '<mathInput name="msh" list bindValueTo="$sh"/>' }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the inputs snap back silently"
        fails:
            - 'no warning at "<mathInput name=\"mso\"'
            - 'no warning at "<mathInput name=\"mc\"'
            - 'no warning at "<mathInput name=\"msh\"'
    cells:
        ref: "#3178"
        reason: "the shuffle's input has the warning twice, once for its value and once for its expression; the collect's bare reference is an error (#3015)"
        fails:
            - 'no warning at "<mathInput name=\"mc\"'
            - 'unexpected error cells-no-default-prop at "<mathInput name=\"mc\"'
            - 'unexpected warning cells-request-reaches-its-source-twice at "<mathInput name=\"msh\"'
            - "after step 4 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
```

```yaml case
name: a list input bound to one math sees a list of one entry
doenetML: <math name="m">x</math><mathInput name="mi" list>$m</mathInput>
expect: { shows: "x [x]" }
steps:
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "y [y]" }
    - do: typeMath
      name: mi
      value: y,z
      expect: { shows: "y [y]" }
```

```yaml case
name: a list of points of its own takes points of any dimension from a list input
doenetML: <list name="pl" type="point"/><mathInput list name="mi" bindValueTo="$pl"/>
expect: { shows: "[]" }
steps:
    - { do: typeMath, name: mi, value: "(1,2), (3,4,5)", expect: { shows: "(1, 2), (3, 4, 5) [(1, 2), (3, 4, 5)]" } }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "the list keeps two coordinates of the point typed with three: (3, 4)"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a list input takes any count in its own content or another list input, with a label too, and writes entries to the maths it reads
principle: mathInput.child-formula
doenetML: |
    <math name="x">1</math><math name="y">2</math><mathInput list name="two">$x, $y</mathInput>
    <mathInput list name="own">1, 2</mathInput><mathInput list name="labeled"><label>L</label>1</mathInput>
    <mathInput list name="one" prefill="1"/><mathInput list name="toList" bindValueTo="$one"/>
    <mathInput list name="one2" prefill="1"/><mathInput list name="labeledTo"><label>L</label>$one2</mathInput>
expect: { shows: "1 2 [1, 2] [1, 2] [1] [1] [1] [1] [1]" }
steps:
    - { do: typeMath, name: two, value: "3, 4", expect: { shows: "3 4 [3, 4] [1, 2] [1] [1] [1] [1] [1]" } }
    - { do: typeMath, name: own, value: "1, 2, 3", expect: { shows: "3 4 [3, 4] [1, 2, 3] [1] [1] [1] [1] [1]" } }
    - { do: typeMath, name: labeled, value: "1, 2", expect: { shows: "3 4 [3, 4] [1, 2, 3] [1, 2] [1] [1] [1] [1]" } }
    - { do: typeMath, name: toList, value: "5, 6, 7", expect: { shows: "3 4 [3, 4] [1, 2, 3] [1, 2] [5, 6, 7] [5, 6, 7] [1] [1]" } }
    - { do: typeMath, name: labeledTo, value: "8, 9", expect: { shows: "3 4 [3, 4] [1, 2, 3] [1, 2] [5, 6, 7] [5, 6, 7] [8, 9] [8, 9]" } }
expectedFailures:
    cells:
        ref: "#3610, #4324"
        reason: "a list input holding two references has no value, and one bound to a list input takes no entry"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
```

```yaml case
name: a list input bound to one math by bindValueTo takes one item, never several
doenetML: <math name="n">1</math><mathInput list name="mb" bindValueTo="$n"/>
expect: { shows: "1 [1]" }
steps:
    - { do: typeMath, name: mb, value: "1, 2", expect: { shows: "1 [1]" } }
    - { do: typeMath, name: mb, value: "5", expect: { shows: "5 [5]" } }
expectedFailures:
    cells:
        ref: "#4324"
        reason: "a list input bound to a math with bindValueTo is empty, and takes no entry"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: a list input bound to a list of its own entries, by content or bindValueTo, takes more, fewer and none, a list of one takes two, an empty list takes entries, and a reload keeps them
principle: ACTIONS-1.4
doenetML: |
    <list name="l">3 4</list> <list name="ml" type="math">1, 2</list> <list name="one">5</list> <list name="none" type="math"/>
    <mathInput list name="mi">$l</mathInput><mathInput list name="mi2" bindValueTo="$l"/><mathInput list name="mml">$ml</mathInput><mathInput list name="mone">$one</mathInput><mathInput list name="mnone" bindValueTo="$none"/>
    <p>$l.numItems|$none[2]|$none.numItems</p>
expect: { shows: "3, 4 1, 2 5 [3, 4] [3, 4] [1, 2] [5] [] 2|＿|0" }
steps:
    - { do: typeMath, name: mi, value: "7, 8", expect: { shows: "7, 8 1, 2 5 [7, 8] [7, 8] [1, 2] [5] [] 2|＿|0" } }
    - { do: typeMath, name: mi2, value: "1, 2, 3", expect: { shows: "1, 2, 3 1, 2 5 [1, 2, 3] [1, 2, 3] [1, 2] [5] [] 3|＿|0" } }
    - { do: typeMath, name: mi, value: "9", expect: { shows: "9 1, 2 5 [9] [9] [1, 2] [5] [] 1|＿|0" } }
    - { do: typeMath, name: mi, value: "", expect: { shows: "1, 2 5 [] [] [1, 2] [5] [] 0|＿|0" } }
    - { do: typeMath, name: mi, value: "x, y", expect: { shows: "x, y 1, 2 5 [x, y] [x, y] [1, 2] [5] [] 2|＿|0" } }
    - { do: typeMath, name: mml, value: "a, b, c", expect: { shows: "x, y a, b, c 5 [x, y] [x, y] [a, b, c] [5] [] 2|＿|0" } }
    - { do: typeMath, name: mone, value: "7, 8", expect: { shows: "x, y a, b, c 7, 8 [x, y] [x, y] [a, b, c] [7, 8] [] 2|＿|0" } }
    - { do: typeMath, name: mnone, value: "u, v", expect: { shows: "x, y a, b, c 7, 8 u, v [x, y] [x, y] [a, b, c] [7, 8] [u, v] 2|v|2" } }
    - { do: reload, expect: { shows: "x, y a, b, c 7, 8 u, v [x, y] [x, y] [a, b, c] [7, 8] [u, v] 2|v|2" } }
    - { do: typeMath, name: mi, value: "1", expect: { shows: "1 a, b, c 7, 8 u, v [1] [1] [a, b, c] [7, 8] [u, v] 1|v|2" } }
expectedFailures:
    cells:
        ref: "#3610"
        reason: "a list input bound by its content is an arity error"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (typeMath): shows"
            - "after step 8 (typeMath): shows"
            - "after step 9 (reload): shows"
            - "after step 10 (typeMath): shows"
```

```yaml case
name: a list input bound to a list of references, a mix, an extend of a list of its own pieces or a point's coordinates writes the same count through, and another count snaps back, through a reload
principle: ACTIONS-1.4
doenetML: |
    <math name="a">1</math> <math name="b">2</math> <list name="refs">$a $b</list> <list name="mix">$a 5</list> <list name="l0" type="math">3 4</list> <list name="ext" extend="$l0"/> <point name="P">(6, 7)</point>
    <mathInput list name="mrefs">$refs</mathInput><mathInput list name="mmix">$mix</mathInput><mathInput list name="mext" bindValueTo="$ext"/><mathInput list name="mxs">$P.xs</mathInput>
expect: { shows: "1 2 1, 2 1, 5 3, 4 3, 4 (6, 7) [1, 2] [1, 5] [3, 4] [6, 7]" }
steps:
    - { do: typeMath, name: mrefs, value: "x, y", expect: { shows: "x y x, y x, 5 3, 4 3, 4 (6, 7) [x, y] [x, 5] [3, 4] [6, 7]" } }
    - { do: typeMath, name: mmix, value: "z, 9", expect: { shows: "z y z, y z, 9 3, 4 3, 4 (6, 7) [z, y] [z, 9] [3, 4] [6, 7]" } }
    - { do: typeMath, name: mext, value: "8, 9", expect: { shows: "z y z, y z, 9 8, 9 8, 9 (6, 7) [z, y] [z, 9] [8, 9] [6, 7]" } }
    - { do: typeMath, name: mxs, value: "1, 2", expect: { shows: "z y z, y z, 9 8, 9 8, 9 (1, 2) [z, y] [z, 9] [8, 9] [1, 2]" } }
    - { do: typeMath, name: mrefs, value: "1, 2, 3", expect: { shows: "z y z, y z, 9 8, 9 8, 9 (1, 2) [z, y] [z, 9] [8, 9] [1, 2]" } }
    - { do: typeMath, name: mmix, value: "1", expect: { shows: "z y z, y z, 9 8, 9 8, 9 (1, 2) [z, y] [z, 9] [8, 9] [1, 2]" } }
    - { do: typeMath, name: mxs, value: "1, 2, 3", expect: { shows: "z y z, y z, 9 8, 9 8, 9 (1, 2) [z, y] [z, 9] [8, 9] [1, 2]" } }
    - { do: reload, expect: { shows: "z y z, y z, 9 8, 9 8, 9 (1, 2) [z, y] [z, 9] [8, 9] [1, 2]" } }
expectedFailures:
    cells:
        ref: "#3610, #4106"
        reason: "a list input bound to an extend of a list is blank, one bound to a point's xs is an arity error, and a write of entries from elsewhere is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-arity-mismatch at "<mathInput list name=\"mxs\">$P.xs</mathInput>"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
            - "after a save and reload"
```

```yaml case
name: a list whose whole content is one list, a list input, a list of its own pieces by reference, extend or nested, passes a list input's entry of any count to it; one with another entry keeps its count; through a reload
principle: ACTIONS-1.4
doenetML: |
    <mathInput list name="mi" prefill="1, 2"/><list name="wmi" type="math">$mi</list><mathInput list name="iwmi">$wmi</mathInput>
    <list name="ml" type="math">1 2</list><list name="lml">$ml</list><mathInput list name="ilml">$lml</mathInput>
    <list name="ml2" type="math">1 2</list><list name="ext" extend="$ml2"/><mathInput list name="iext">$ext</mathInput>
    <list name="ml3" type="math">1 2</list><list name="a">$ml3</list><list name="nest">$a</list><mathInput list name="inest">$nest</mathInput>
    <mathInput list name="mj" prefill="1, 2"/><list name="mix" type="math">1 $mj</list><mathInput list name="imix">$mix</mathInput>
    <p>$ml.numItems</p>
expect: { shows: "[1, 2] 1, 2 [1, 2] 1, 2 1, 2 [1, 2] 1, 2 1, 2 [1, 2] 1, 2 1, 2 1, 2 [1, 2] [1, 2] 1, 1, 2 [1, 1, 2] 2" }
steps:
    - { do: typeMath, name: iwmi, value: "5, 6, 7", expect: { shows: "[5, 6, 7] 5, 6, 7 [5, 6, 7] 1, 2 1, 2 [1, 2] 1, 2 1, 2 [1, 2] 1, 2 1, 2 1, 2 [1, 2] [1, 2] 1, 1, 2 [1, 1, 2] 2" } }
    - { do: typeMath, name: iwmi, value: "8", expect: { shows: "[8] 8 [8] 1, 2 1, 2 [1, 2] 1, 2 1, 2 [1, 2] 1, 2 1, 2 1, 2 [1, 2] [1, 2] 1, 1, 2 [1, 1, 2] 2" } }
    - { do: typeMath, name: ilml, value: "3, 4, 5", expect: { shows: "[8] 8 [8] 3, 4, 5 3, 4, 5 [3, 4, 5] 1, 2 1, 2 [1, 2] 1, 2 1, 2 1, 2 [1, 2] [1, 2] 1, 1, 2 [1, 1, 2] 3" } }
    - { do: typeMath, name: iext, value: "6", expect: { shows: "[8] 8 [8] 3, 4, 5 3, 4, 5 [3, 4, 5] 6 6 [6] 1, 2 1, 2 1, 2 [1, 2] [1, 2] 1, 1, 2 [1, 1, 2] 3" } }
    - { do: typeMath, name: inest, value: "9, 8, 7", expect: { shows: "[8] 8 [8] 3, 4, 5 3, 4, 5 [3, 4, 5] 6 6 [6] 9, 8, 7 9, 8, 7 9, 8, 7 [9, 8, 7] [1, 2] 1, 1, 2 [1, 1, 2] 3" } }
    - { do: typeMath, name: imix, value: "4, 5, 6", expect: { shows: "[8] 8 [8] 3, 4, 5 3, 4, 5 [3, 4, 5] 6 6 [6] 9, 8, 7 9, 8, 7 9, 8, 7 [9, 8, 7] [5, 6] 4, 5, 6 [4, 5, 6] 3" } }
    - { do: typeMath, name: imix, value: "4, 5", expect: { shows: "[8] 8 [8] 3, 4, 5 3, 4, 5 [3, 4, 5] 6 6 [6] 9, 8, 7 9, 8, 7 9, 8, 7 [9, 8, 7] [5, 6] 4, 5, 6 [4, 5, 6] 3" } }
    - { do: reload, expect: { shows: "[8] 8 [8] 3, 4, 5 3, 4, 5 [3, 4, 5] 6 6 [6] 9, 8, 7 9, 8, 7 9, 8, 7 [9, 8, 7] [5, 6] 4, 5, 6 [4, 5, 6] 3" } }
    - { do: typeMath, name: ilml, value: "1", expect: { shows: "[8] 8 [8] 1 1 [1] 6 6 [6] 9, 8, 7 9, 8, 7 9, 8, 7 [9, 8, 7] [5, 6] 4, 5, 6 [4, 5, 6] 1" } }
    - { do: typeMath, name: iwmi, value: "1, 2, 3, 4", expect: { shows: "[1, 2, 3, 4] 1, 2, 3, 4 [1, 2, 3, 4] 1 1 [1] 6 6 [6] 9, 8, 7 9, 8, 7 9, 8, 7 [9, 8, 7] [5, 6] 4, 5, 6 [4, 5, 6] 1" } }
expectedFailures:
    cells:
        ref: "#3610, #4106"
        reason: "a list input bound to a list holding a list input or an extend is blank or one tuple, and a write through a wrapper list is refused"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (typeMath): shows"
            - "after step 8 (reload): shows"
            - "after step 9 (typeMath): shows"
            - "after step 10 (typeMath): shows"
```

```yaml case
name: a list input bound to a list of a sequence or of a collect is a binding that can never write, and snaps back for every count
principle: ACTIONS-1.4
doenetML: |
    <sequence name="s" length="2"/><list name="ls">$s</list><mathInput list name="ils">$ls</mathInput>
    <group name="g"><math>1</math><math>2</math></group><collect name="c" componentType="math" from="$g"/><list name="lc">$c</list><mathInput list name="ilc">$lc</mathInput>
    <mathInput name="free"/>
expect:
    shows: "1, 2 1, 2 [1, 2] 1 2 1, 2 1, 2 [1, 2] []"
    diagnostics:
        - { level: warning, marks: <mathInput list name="ils">$ls</mathInput> }
        - { level: warning, marks: <mathInput list name="ilc">$lc</mathInput> }
steps:
    - do: typeMath
      name: ils
      value: "7, 8"
      expect:
          shows: "1, 2 1, 2 [1, 2] 1 2 1, 2 1, 2 [1, 2] []"
          diagnostics:
              - { level: warning, marks: <mathInput list name="ils">$ls</mathInput> }
              - { level: warning, marks: <mathInput list name="ilc">$lc</mathInput> }
    - do: typeMath
      name: ils
      value: "7, 8, 9"
      expect:
          shows: "1, 2 1, 2 [1, 2] 1 2 1, 2 1, 2 [1, 2] []"
          diagnostics:
              - { level: warning, marks: <mathInput list name="ils">$ls</mathInput> }
              - { level: warning, marks: <mathInput list name="ilc">$lc</mathInput> }
    - do: typeMath
      name: ilc
      value: "7, 8"
      expect:
          shows: "1, 2 1, 2 [1, 2] 1 2 1, 2 1, 2 [1, 2] []"
          diagnostics:
              - { level: warning, marks: <mathInput list name="ils">$ls</mathInput> }
              - { level: warning, marks: <mathInput list name="ilc">$lc</mathInput> }
    - do: typeMath
      name: ilc
      value: "7, 8, 9"
      expect:
          shows: "1, 2 1, 2 [1, 2] 1 2 1, 2 1, 2 [1, 2] []"
          diagnostics:
              - { level: warning, marks: <mathInput list name="ils">$ls</mathInput> }
              - { level: warning, marks: <mathInput list name="ilc">$lc</mathInput> }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
          diagnostics:
              - { level: warning, marks: <mathInput list name="ils">$ls</mathInput> }
              - { level: warning, marks: <mathInput list name="ilc">$lc</mathInput> }
    - do: reload
      expect:
          shows: "1, 2 1, 2 [1, 2] 1 2 1, 2 1, 2 [1, 2] [1]"
          diagnostics:
              - { level: warning, marks: <mathInput list name="ils">$ls</mathInput> }
              - { level: warning, marks: <mathInput list name="ilc">$lc</mathInput> }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the inputs snap back silently"
        fails:
            - 'no warning at "<mathInput list name=\"ils\">$ls</mathInput>"'
            - 'no warning at "<mathInput list name=\"ilc\">$lc</mathInput>"'
    cells:
        ref: "#3178, #3847"
        reason: "no warning; a list of a collect is an error"
        fails:
            - "after the load: shows"
            - 'no warning at "<mathInput list name=\"ils\">$ls</mathInput>"'
            - 'no warning at "<mathInput list name=\"ilc\">$lc</mathInput>"'
            - 'unexpected error cells-no-default-prop at "<list name=\"lc\">$c</list>"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 6 (reload): shows"
```

```yaml case
name: a list whose whole content is one list written in it, extended or nested, passes a list input's entry of any count to it; a copy has its own, an iteration its own, and a list written with another entry keeps its count
principle: ACTIONS-1.4
doenetML: |
    <list name="w"><list name="ml" type="math">1 2</list></list><mathInput list name="iw">$w</mathInput>
    <list name="ml2" type="math">1 2</list><list name="we"><list extend="$ml2"/></list><mathInput list name="iwe">$we</mathInput>
    <list name="wn"><list><list name="ml3" type="math">1 2</list></list></list><mathInput list name="iwn">$wn</mathInput>
    <list name="wc" copy="$w"/><mathInput list name="iwc">$wc</mathInput>
    <mathInput list name="mj" prefill="1, 2"/><list name="wf"><list name="mix" type="math">1 $mj</list></list><mathInput list name="iwf">$wf</mathInput>
    <repeat name="r" for="1 2"><list name="rw"><list name="rml" type="math">1 2</list></list><mathInput list name="riw">$rw</mathInput></repeat>
    <p>$ml|$ml2|$ml3|$wc|$mix|$r[1].rml|$r[2].rml</p>
expect: { shows: "1, 2[1, 2] 1, 21, 2[1, 2] 1, 2[1, 2] 1, 2[1, 2] [1, 2]1, 1, 2[1, 1, 2] 1, 2[1, 2], 1, 2[1, 2] 1, 2|1, 2|1, 2|1, 2|1, 1, 2|1, 2|1, 2" }
steps:
    - { do: typeMath, name: iw, value: "5, 6, 7", expect: { shows: "5, 6, 7[5, 6, 7] 1, 21, 2[1, 2] 1, 2[1, 2] 1, 2[1, 2] [1, 2]1, 1, 2[1, 1, 2] 1, 2[1, 2], 1, 2[1, 2] 5, 6, 7|1, 2|1, 2|1, 2|1, 1, 2|1, 2|1, 2" } }
    - { do: typeMath, name: iwe, value: "8", expect: { shows: "5, 6, 7[5, 6, 7] 88[8] 1, 2[1, 2] 1, 2[1, 2] [1, 2]1, 1, 2[1, 1, 2] 1, 2[1, 2], 1, 2[1, 2] 5, 6, 7|8|1, 2|1, 2|1, 1, 2|1, 2|1, 2" } }
    - { do: typeMath, name: iwn, value: "3, 4, 5", expect: { shows: "5, 6, 7[5, 6, 7] 88[8] 3, 4, 5[3, 4, 5] 1, 2[1, 2] [1, 2]1, 1, 2[1, 1, 2] 1, 2[1, 2], 1, 2[1, 2] 5, 6, 7|8|3, 4, 5|1, 2|1, 1, 2|1, 2|1, 2" } }
    - { do: typeMath, name: iwc, value: "9", expect: { shows: "5, 6, 7[5, 6, 7] 88[8] 3, 4, 5[3, 4, 5] 9[9] [1, 2]1, 1, 2[1, 1, 2] 1, 2[1, 2], 1, 2[1, 2] 5, 6, 7|8|3, 4, 5|9|1, 1, 2|1, 2|1, 2" } }
    - { do: typeMath, name: "r[1].riw", value: "4, 3, 2", expect: { shows: "5, 6, 7[5, 6, 7] 88[8] 3, 4, 5[3, 4, 5] 9[9] [1, 2]1, 1, 2[1, 1, 2] 4, 3, 2[4, 3, 2], 1, 2[1, 2] 5, 6, 7|8|3, 4, 5|9|1, 1, 2|4, 3, 2|1, 2" } }
    - { do: typeMath, name: iwf, value: "4, 5", expect: { shows: "5, 6, 7[5, 6, 7] 88[8] 3, 4, 5[3, 4, 5] 9[9] [1, 2]1, 1, 2[1, 1, 2] 4, 3, 2[4, 3, 2], 1, 2[1, 2] 5, 6, 7|8|3, 4, 5|9|1, 1, 2|4, 3, 2|1, 2" } }
    - { do: typeMath, name: iwf, value: "4, 5, 6", expect: { shows: "5, 6, 7[5, 6, 7] 88[8] 3, 4, 5[3, 4, 5] 9[9] [5, 6]4, 5, 6[4, 5, 6] 4, 3, 2[4, 3, 2], 1, 2[1, 2] 5, 6, 7|8|3, 4, 5|9|4, 5, 6|4, 3, 2|1, 2" } }
    - { do: reload, expect: { shows: "5, 6, 7[5, 6, 7] 88[8] 3, 4, 5[3, 4, 5] 9[9] [5, 6]4, 5, 6[4, 5, 6] 4, 3, 2[4, 3, 2], 1, 2[1, 2] 5, 6, 7|8|3, 4, 5|9|4, 5, 6|4, 3, 2|1, 2" } }
    - { do: typeMath, name: iw, value: "1", expect: { shows: "1[1] 88[8] 3, 4, 5[3, 4, 5] 9[9] [5, 6]4, 5, 6[4, 5, 6] 4, 3, 2[4, 3, 2], 1, 2[1, 2] 1|8|3, 4, 5|9|4, 5, 6|4, 3, 2|1, 2" } }
expectedFailures:
    cells:
        ref: "#4106"
        reason: "a write through a list that holds one list is refused"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (typeMath): shows"
            - "after step 8 (reload): shows"
            - "after step 9 (typeMath): shows"
```

```yaml case
name: a list holding a conditional passes a list input's entry to the list its case shows, whose own rule decides, and keeps an empty count while it shows none; a one-pick select's pick likewise; through a reload
principle: [ACTIONS-1.4, CHOICES-1.8]
doenetML: |
    <mathInput name="n" prefill="1"/><list name="m1" type="math">1 2</list><mathInput list name="mi" prefill="3, 4, 5"/><sequence name="s" length="2"/>
    <conditionalContent name="cc"><case condition="$n=1">$m1</case><case condition="$n=2">$mi</case><case condition="$n=3">$s</case></conditionalContent>
    <list name="w">$cc</list><mathInput list name="iw">$w</mathInput>
    <list name="ww"><conditionalContent><case condition="$n=1"><list name="m2" type="math">6 7</list></case></conditionalContent></list><mathInput list name="iww">$ww</mathInput>
    <select name="sel"><option><list name="m3" type="math">1 2</list></option></select><list name="wsel">$sel</list><mathInput list name="isel">$wsel</mathInput>
    <p>$w|$m1|$mi|$m2|$m3</p>
expect: { shows: "[1]1, 2[3, 4, 5]1, 2 1, 2 1, 2[1, 2] 6, 7[6, 7] 1, 21, 2[1, 2] 1, 2|1, 2|3, 4, 5|6, 7|1, 2" }
steps:
    - { do: typeMath, name: iw, value: "5, 6, 7", expect: { shows: "[1]5, 6, 7[3, 4, 5]1, 2 5, 6, 7 5, 6, 7[5, 6, 7] 6, 7[6, 7] 1, 21, 2[1, 2] 5, 6, 7|5, 6, 7|3, 4, 5|6, 7|1, 2" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2]5, 6, 7[3, 4, 5]1, 2 3, 4, 5 3, 4, 5[3, 4, 5] [] 1, 21, 2[1, 2] 3, 4, 5|5, 6, 7|3, 4, 5||1, 2" } }
    - { do: typeMath, name: iw, value: "8", expect: { shows: "[2]5, 6, 7[8]1, 2 8 8[8] [] 1, 21, 2[1, 2] 8|5, 6, 7|8||1, 2" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3]5, 6, 7[8]1, 2 1, 2 1, 2[1, 2] [] 1, 21, 2[1, 2] 1, 2|5, 6, 7|8||1, 2" } }
    - { do: typeMath, name: iw, value: "9, 9, 9", expect: { shows: "[3]5, 6, 7[8]1, 2 1, 2 1, 2[1, 2] [] 1, 21, 2[1, 2] 1, 2|5, 6, 7|8||1, 2" } }
    - { do: typeMath, name: n, value: "4", expect: { shows: "[4]5, 6, 7[8]1, 2 [] [] 1, 21, 2[1, 2] |5, 6, 7|8||1, 2" } }
    - { do: typeMath, name: iw, value: "1", expect: { shows: "[4]5, 6, 7[8]1, 2 [] [] 1, 21, 2[1, 2] |5, 6, 7|8||1, 2" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1]5, 6, 7[8]1, 2 5, 6, 7 5, 6, 7[5, 6, 7] 6, 7[6, 7] 1, 21, 2[1, 2] 5, 6, 7|5, 6, 7|8|6, 7|1, 2" } }
    - { do: typeMath, name: iww, value: "1, 2, 3", expect: { shows: "[1]5, 6, 7[8]1, 2 5, 6, 7 5, 6, 7[5, 6, 7] 1, 2, 3[1, 2, 3] 1, 21, 2[1, 2] 5, 6, 7|5, 6, 7|8|1, 2, 3|1, 2" } }
    - { do: typeMath, name: isel, value: "4", expect: { shows: "[1]5, 6, 7[8]1, 2 5, 6, 7 5, 6, 7[5, 6, 7] 1, 2, 3[1, 2, 3] 44[4] 5, 6, 7|5, 6, 7|8|1, 2, 3|4" } }
    - { do: reload, expect: { shows: "[1]5, 6, 7[8]1, 2 5, 6, 7 5, 6, 7[5, 6, 7] 1, 2, 3[1, 2, 3] 44[4] 5, 6, 7|5, 6, 7|8|1, 2, 3|4" } }
    - { do: typeMath, name: iw, value: "2", expect: { shows: "[1]2[8]1, 2 2 2[2] 1, 2, 3[1, 2, 3] 44[4] 2|2|8|1, 2, 3|4" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2]2[8]1, 2 8 8[8] [] 44[4] 8|2|8||4" } }
    - { do: typeMath, name: iw, value: "6, 6", expect: { shows: "[2]2[6, 6]1, 2 6, 6 6, 6[6, 6] [] 44[4] 6, 6|2|6, 6||4" } }
expectedFailures:
    cells:
        ref: "#4273"
        reason: "a conditional among a list's items is an error"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-no-default-prop at "<list name=\"w\">$cc</list>"'
            - 'unexpected error cells-no-default-prop at "<list name=\"ww\"><conditionalContent><case condition=\"$n='
            - 'unexpected error doenet-w0104 at "$m2"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (typeMath): shows"
            - "after step 8 (typeMath): shows"
            - "after step 9 (typeMath): shows"
            - "after step 10 (typeMath): shows"
            - "after step 11 (reload): shows"
            - "after step 12 (typeMath): shows"
            - "after step 13 (typeMath): shows"
            - "after step 14 (typeMath): shows"
```

```yaml case
name: a list holding a select of two is a collection of entries from elsewhere, and another count snaps back, through a reload
principle: [ACTIONS-1.4, LISTS-1.3]
doenetML: |
    <list name="sel" type="math"><select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></list><mathInput list name="isel">$sel</mathInput><mathInput name="free"/>
expect: { shows: "«a» [«a»] []" }
steps:
    - { do: typeMath, name: isel, value: "7, 8, 9", expect: { shows: "«a» [«a»] []" } }
    - { do: typeMath, name: free, value: "1", expect: { shows: "«a» [«a»] [1]" } }
    - { do: reload, expect: { shows: "«a» [«a»] [1]" } }
    - { do: typeMath, name: isel, value: "7", expect: { shows: "«a» [«a»] [1]" } }
expectedFailures:
    cells:
        ref: "#4531"
        reason: "a select of several written in a list is read as a group, an error at the list"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-no-default-prop at "<list name=\"sel\" type=\"math\"><select name=\"s\" '
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (reload): shows"
            - "after step 4 (typeMath): shows"
```

```yaml case
name: a list with components written in it that show nothing keeps its count of none, and a list of its own pieces or of none takes any count, through a reload
principle: ACTIONS-1.4
doenetML: |
    <list name="g1" type="math"><group/></list><mathInput list name="ig1">$g1</mathInput>
    <list name="g2" type="math"><group/><group/></list><mathInput list name="ig2">$g2</mathInput>
    <boolean name="b">false</boolean><list name="cc" type="math"><conditionalContent><case condition="$b"><list type="math">1 2</list></case></conditionalContent></list><mathInput list name="icc">$cc</mathInput>
    <list name="se" type="math"><select/></list><mathInput list name="ise">$se</mathInput>
    <list name="t" type="math">1 2</list><mathInput list name="it">$t</mathInput>
    <list name="e" type="math"/><mathInput list name="ie">$e</mathInput>
expect: { shows: "[] [] false[] [] 1, 2[1, 2] []" }
steps:
    - { do: typeMath, name: ig1, value: "7, 8, 9", expect: { shows: "[] [] false[] [] 1, 2[1, 2] []" } }
    - { do: typeMath, name: ig2, value: "7, 8, 9", expect: { shows: "[] [] false[] [] 1, 2[1, 2] []" } }
    - { do: typeMath, name: icc, value: "7, 8, 9", expect: { shows: "[] [] false[] [] 1, 2[1, 2] []" } }
    - { do: typeMath, name: ise, value: "7, 8, 9", expect: { shows: "[] [] false[] [] 1, 2[1, 2] []" } }
    - { do: typeMath, name: it, value: "7, 8, 9", expect: { shows: "[] [] false[] [] 7, 8, 9[7, 8, 9] []" } }
    - { do: typeMath, name: ie, value: "4, 5", expect: { shows: "[] [] false[] [] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: reload, expect: { shows: "[] [] false[] [] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: typeMath, name: ig1, value: "1", expect: { shows: "[] [] false[] [] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: typeMath, name: ig2, value: "1", expect: { shows: "[] [] false[] [] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: typeMath, name: icc, value: "1", expect: { shows: "[] [] false[] [] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: typeMath, name: ise, value: "1", expect: { shows: "[] [] false[] [] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: typeMath, name: it, value: "1", expect: { shows: "[] [] false[] [] 1[1] 4, 5[4, 5]" } }
    - { do: typeMath, name: ie, value: "1, 2, 3", expect: { shows: "[] [] false[] [] 1[1] 1, 2, 3[1, 2, 3]" } }
expectedFailures:
    cells:
        ref: "#4273, #4531"
        reason: "a group, a conditional or a select written in a list is an error at the list"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-no-default-prop at "<list name=\"g1\" type=\"math\"><group/></list>"'
            - 'unexpected error cells-no-default-prop at "<list name=\"g2\" type=\"math\"><group/><group/></list>"'
            - 'unexpected error cells-no-default-prop at "<list name=\"cc\" type=\"math\"><conditionalContent><case '
            - 'unexpected error cells-no-default-prop at "<list name=\"se\" type=\"math\"><select/></list>"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (reload): shows"
            - "after step 8 (typeMath): shows"
            - "after step 9 (typeMath): shows"
            - "after step 10 (typeMath): shows"
            - "after step 11 (typeMath): shows"
            - "after step 12 (typeMath): shows"
            - "after step 13 (typeMath): shows"
```

```yaml case
name: a select made with copy of a one-pick select picks one, an index after it reaches its pick, a function takes the list it shows, and a list holding one passes an entry of any count to its own list
principle: [CHOICES-1.8, LISTS-1.7, ACTIONS-1.4]
doenetML: |
    <setup><function name="f" variables="a b">a+b</function></setup>
    <select name="s"><option><list name="m" type="math">1 2</list></option></select><select name="c" copy="$s"/>
    <p>$c[2]|<math>$$f($s)</math>|<math>$$f($c)</math></p>
    <list name="w"><select copy="$s"/></list><mathInput list name="iw">$w</mathInput>
    <p>$m</p>
expect: { shows: "1, 2 1, 2 2|3|3 1, 2 [1, 2] 1, 2" }
steps:
    - { do: typeMath, name: iw, value: "5, 6, 7", expect: { shows: "1, 2 1, 2 2|3|3 5, 6, 7 [5, 6, 7] 1, 2" } }
    - { do: reload, expect: { shows: "1, 2 1, 2 2|3|3 5, 6, 7 [5, 6, 7] 1, 2" } }
    - { do: typeMath, name: iw, value: "8", expect: { shows: "1, 2 1, 2 2|3|3 8 [8] 1, 2" } }
expectedFailures:
    cells:
        ref: "#3893, #3894, #4681"
        reason: "a select made with copy is refused, so is an index after it, and an evaluation inside a math given it"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<select name=\"c\" copy=\"$s\"/>"'
            - 'unexpected error cells-not-indexable at "$c[2]"'
            - 'unexpected error cells-unsupported at "<math>$$f($s)</math>"'
            - 'unexpected error cells-unsupported at "<math>$$f($c)</math>"'
            - 'unexpected error cells-banned at "<select copy=\"$s\"/>"'
            - 'unexpected error cells-no-default-prop at "<mathInput list name=\"iw\">$w</mathInput>"'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
```

```yaml case
name: a list holding a select whose numToSelect is a reference, or a copy of it, is a collection, written entry by entry, and another count snaps back; a select that picks one by its tag passes any count
principle: [ACTIONS-1.4, CHOICES-1.8, LISTS-1.3]
doenetML: |
    <number name="n">1</number>
    <select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select><list name="w">$sel</list><mathInput list name="iw">$w</mathInput>|
    <select name="c" copy="$sel"/><list name="wc">$c</list><mathInput list name="iwc">$wc</mathInput>|
    <select name="one"><option><list type="math">1 2</list></option></select><list name="w1">$one</list><mathInput list name="iw1">$w1</mathInput>|
    <select name="lit" numToSelect="1"><option><list type="math">1 2</list></option></select><list name="w2">$lit</list><mathInput list name="iw2">$w2</mathInput>
expect: { shows: "1 1, 21, 2[1, 2]| 1, 21, 2[1, 2]| 1, 21, 2[1, 2]| 1, 21, 2[1, 2]", diagnostics: [{ level: info, marks: '<select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select>' }] }
steps:
    - { do: typeMath, name: iw, value: "7, 8, 9", expect: { shows: "1 1, 21, 2[1, 2]| 1, 21, 2[1, 2]| 1, 21, 2[1, 2]| 1, 21, 2[1, 2]", diagnostics: [{ level: info, marks: '<select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select>' }] } }
    - { do: typeMath, name: iwc, value: "7, 8, 9", expect: { shows: "1 1, 21, 2[1, 2]| 1, 21, 2[1, 2]| 1, 21, 2[1, 2]| 1, 21, 2[1, 2]", diagnostics: [{ level: info, marks: '<select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select>' }] } }
    - { do: typeMath, name: iw, value: "5, 6", expect: { shows: "1 5, 65, 6[5, 6]| 1, 21, 2[1, 2]| 1, 21, 2[1, 2]| 1, 21, 2[1, 2]", diagnostics: [{ level: info, marks: '<select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select>' }] } }
    - { do: typeMath, name: iw1, value: "7, 8, 9", expect: { shows: "1 5, 65, 6[5, 6]| 1, 21, 2[1, 2]| 7, 8, 97, 8, 9[7, 8, 9]| 1, 21, 2[1, 2]", diagnostics: [{ level: info, marks: '<select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select>' }] } }
    - { do: typeMath, name: iw2, value: "7, 8, 9", expect: { shows: "1 5, 65, 6[5, 6]| 1, 21, 2[1, 2]| 7, 8, 97, 8, 9[7, 8, 9]| 7, 8, 97, 8, 9[7, 8, 9]", diagnostics: [{ level: info, marks: '<select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select>' }] } }
    - { do: reload, expect: { shows: "1 5, 65, 6[5, 6]| 1, 21, 2[1, 2]| 7, 8, 97, 8, 9[7, 8, 9]| 7, 8, 97, 8, 9[7, 8, 9]", diagnostics: [{ level: info, marks: '<select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select>' }] } }
    - { do: typeMath, name: iw, value: "1", expect: { shows: "1 5, 65, 6[5, 6]| 1, 21, 2[1, 2]| 7, 8, 97, 8, 9[7, 8, 9]| 7, 8, 97, 8, 9[7, 8, 9]", diagnostics: [{ level: info, marks: '<select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select>' }] } }
    - { do: typeMath, name: iw1, value: "1", expect: { shows: "1 5, 65, 6[5, 6]| 1, 21, 2[1, 2]| 11[1]| 7, 8, 97, 8, 9[7, 8, 9]", diagnostics: [{ level: info, marks: '<select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select>' }] } }
expectedFailures:
    cells:
        ref: "#3893, #4531"
        reason: "a select made with copy is refused, a list holding a select of several is refused, and no info"
        fails:
            - "after the load: shows"
            - 'no info at "<select name=\"sel\" numToSelect=\"$n\"><option><list type='
            - 'unexpected error cells-banned at "<list name=\"w\">$sel</list>"'
            - 'unexpected error cells-banned at "<select name=\"c\" copy=\"$sel\"/>"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (reload): shows"
            - "after step 7 (typeMath): shows"
            - "after step 8 (typeMath): shows"
```

```yaml case
name: a list holding a one-pick select whose option holds one list and a setup passes a list input's entry of any count to that list, through a reload
principle: [ACTIONS-1.4, LISTS-2.4, CHOICES-1.8]
doenetML: |
    <list name="so"><select><option><list name="e" type="math">1 2</list><setup><number name="k3">3</number></setup></option></select></list><mathInput list name="iso">$so</mathInput>
    <p>$e</p>
expect: { shows: "1, 2 [1, 2] 1, 2" }
steps:
    - { do: typeMath, name: iso, value: "5, 6, 7", expect: { shows: "5, 6, 7 [5, 6, 7] 5, 6, 7" } }
    - { do: reload, expect: { shows: "5, 6, 7 [5, 6, 7] 5, 6, 7" } }
    - { do: typeMath, name: iso, value: "1", expect: { shows: "1 [1] 1" } }
expectedFailures:
    cells:
        ref: "#4531"
        reason: "a list holding a select is refused, with w0213 at the select"
        fails:
            - "after the load: shows"
            - 'unexpected warning doenet-w0213 at "<select><option><list name=\"e\" type=\"math\">1 2</list><'
            - 'unexpected error cells-no-default-prop at "<mathInput list name=\"iso\">$so</mathInput>"'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
```

```yaml case
name: a list input bound to a list input of two entries, by content or bindValueTo, writes every entry, and takes another count
doenetML: <mathInput list name="mi" prefill="1, 2"/><mathInput list name="mi2">$mi</mathInput><mathInput list name="mi3" bindValueTo="$mi"/>
expect: { shows: "[1, 2] [1, 2] [1, 2]" }
steps:
    - { do: typeMath, name: mi2, value: "3, 4", expect: { shows: "[3, 4] [3, 4] [3, 4]" } }
    - { do: typeMath, name: mi3, value: "5, 6", expect: { shows: "[5, 6] [5, 6] [5, 6]" } }
    - { do: typeMath, name: mi2, value: "1, 2, 3", expect: { shows: "[1, 2, 3] [1, 2, 3] [1, 2, 3]" } }
    - { do: typeMath, name: mi3, value: "4", expect: { shows: "[4] [4] [4]" } }
expectedFailures:
    js:
        ref: "#2764"
        reason: "a list input bound to a list input of two entries keeps its count: another count snaps back"
        fails:
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
    cells:
        ref: "#4324"
        reason: "a list input bound to a list input is one tuple and takes no entry"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
```

### INTERACTION-1.6: a change never changes an object's dimension

**Rule.** A point, vector or other graphical object keeps its dimension against every change from
the inverse direction: an edit, a drag or an `<updateValue>` that would give it another number of
coordinates is refused whole (typing `(4,5,6)` into an input bound to a 2D point snaps back). The
forward direction still changes it: `<point coords="$m"/>` follows `m`. A coordinate written on the
object itself is its own: in `<point z="7">$Q</point>` of a 1D `Q`, a drag writes `Q` only its own
coordinate.
- An `<updateValue>` that would change a dimension, when both the object's dimension and the new
  value's are decided by the DoenetML (written coordinates, a referenced point, a written `x`, `y`
  or `z`, a literal `newValue`), can never act: an error at load, at the action, with an error box
  in its place. When either depends on a value that can change, a value a reader can write only
  through a point included, it is an info when clicked (DIAGNOSTICS-2.2). In a refused write of a
  whole list, an error at load if any offending entry's refusal is decided by the DoenetML, the
  message naming that entry.
- A list of its own pieces, set as a whole, may change its entries' dimensions: its entries are
  values written in it, replaced as a whole (ACTIONS-1.4), not objects edited in place. An edit to
  one entry keeps its dimension, and a list whose entries come from elsewhere writes each through
  its source, which keeps its own.

**Examples.**
| Written | Result |
|---|---|
| `<point name="P">(1,2)</point><mathInput name="mi">$P</mathInput>` | type `(4,5,6)` in `mi`: `(1,2) [(1,2)]`. Type `(4,5)`: `(4,5) [(4,5)]` |
| `<point name="P">(1,2)</point><updateValue name="uv" target="$P" newValue="(4,5,6)"/>` | `(1,2)`, an error at the `<updateValue>`, an error box in its place |
| `<list name="pl" type="point">(1,2) (3,4)</list><updateValue name="uv" target="$pl" newValue="(1,2,3) (4,5,6)"/>` | click `uv`: `(1,2,3), (4,5,6)` |
| `<math name="m">(x,y,z)</math><mathInput name="mi" bindValueTo="$m"/>` | type `(a,b,c)` in `mi`: `(a, b, c) [(a,b,c)]`. Type `(d,e)`: `(d, e) [(d,e)]` |

**Exceptions.** A `<math>` holding a tuple is a value, not an object: it takes a tuple of another
size from an input, as it takes any value typed for it (INTERACTION-1.1).

**Why.** A list's count is how much it holds; an object's dimension is the space it lives in. A 2D
point turned 3D by a reader would leave its graph.

**Related.** INTERACTION-1.1, INTERACTION-1.7, ACTIONS-1.4, DIAGNOSTICS-2.2.

**Status.** Known violations: #4120 (on both cores, an `<updateValue>` that would change a
dimension both written is a warning when clicked, not an error at load).

**Cases.**

```yaml case
name: "an edit can't change a point's dimension: it snaps back"
doenetML: <point name="P">(1,2)</point><mathInput name="mi">$P</mathInput>
expect: { shows: "(1,2) [(1,2)]" }
steps:
    - do: typeMath
      name: mi
      value: (4,5,6)
      expect: { shows: "(1,2) [(1,2)]" }
    - do: typeMath
      name: mi
      value: (4,5)
      expect: { shows: "(4,5) [(4,5)]" }
```

```yaml case
name: "an updateValue that would change a point's dimension, both written, is an error at load"
doenetML: <point name="P">(1,2)</point><updateValue name="uv" target="$P" newValue="(4,5,6)"/><updateValue name="ok" target="$P" newValue="(4,5)"/>
expect:
    shows: "(1,2) ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" target="$P" newValue="(4,5,6)"/>' }
steps:
    - do: click
      name: ok
      expect:
          shows: "(4,5) ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv" target="$P" newValue="(4,5,6)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: the click is refused with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
    cells:
        ref: "#4120"
        reason: "no error at load: the click is refused with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
```

```yaml case
name: "an updateValue that would change a vector's dimension, or its head's or tail's, is an error at load"
doenetML: |
    <vector name="v" tail="(1,1)">(1,2)</vector>
    <p name="btn"><updateValue name="uvd" target="$v" newValue="(4,5,6)"/><updateValue name="uvh" target="$v.head" newValue="(4,5,6)"/><updateValue name="uvt" target="$v.tail" newValue="(4,5,6)"/><updateValue name="ok" target="$v.head" newValue="(4,5)"/></p>
expect:
    showsOf:
        - { name: btn, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
    references:
        - { ref: $v.head, value: "(2,3)" }
        - { ref: $v.tail, value: "(1,1)" }
    diagnostics:
        - { level: error, marks: '<updateValue name="uvd" target="$v" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="uvh" target="$v.head" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="uvt" target="$v.tail" newValue="(4,5,6)"/>' }
steps:
    - do: click
      name: ok
      expect:
          showsOf:
              - { name: btn, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
          references:
              - { ref: $v.head, value: "(4,5)" }
              - { ref: $v.tail, value: "(1,1)" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uvd" target="$v" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uvh" target="$v.head" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uvt" target="$v.tail" newValue="(4,5,6)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: each click is refused with a warning"
        fails:
            - "after the load: btn shows"
            - 'after the load: no error at "<updateValue name=\"uvd\"'
            - 'after the load: no error at "<updateValue name=\"uvh\"'
            - 'after the load: no error at "<updateValue name=\"uvt\"'
            - "after step 1 (click): btn shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uvd\"'
            - 'after step 1 (click): no error at "<updateValue name=\"uvh\"'
            - 'after step 1 (click): no error at "<updateValue name=\"uvt\"'
    cells:
        ref: "#4120"
        reason: "no error at load: each click is refused with a warning"
        fails:
            - "after the load: btn shows"
            - 'after the load: no error at "<updateValue name=\"uvd\"'
            - 'after the load: no error at "<updateValue name=\"uvh\"'
            - 'after the load: no error at "<updateValue name=\"uvt\"'
            - "after step 1 (click): btn shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uvd\"'
            - 'after step 1 (click): no error at "<updateValue name=\"uvh\"'
            - 'after step 1 (click): no error at "<updateValue name=\"uvt\"'
```

```yaml case
name: a list of its own points set as a whole may change their dimension
doenetML: <list name="pl" type="point">(1,2) (3,4)</list><updateValue name="uv" target="$pl" newValue="(1,2,3) (4,5,6)"/>
expect: { shows: "(1,2), (3,4)" }
steps:
    - do: click
      name: uv
      expect: { shows: "(1,2,3), (4,5,6)" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "each entry keeps its dimension, cut to two coordinates: (1, 2), (4, 5)"
        fails:
            - "after step 1 (click): shows"
```

```yaml case
name: a drag keeps a point's third coordinate
doenetML: <graph><point name="A" z="7" xs="1"/><point name="B" z="7">(1)</point></graph>
expect:
    references:
        - { ref: $A, value: "(1,0,7)" }
        - { ref: $B, value: "(1,0,7)" }
steps:
    - do: drag
      name: A
      to: [-1, -2]
      expect:
          references:
              - { ref: $A, value: "(-1,-2,7)" }
              - { ref: $B, value: "(1,0,7)" }
    - do: drag
      name: B
      to: [-1, -2]
      expect:
          references:
              - { ref: $A, value: "(-1,-2,7)" }
              - { ref: $B, value: "(-1,-2,7)" }
```

```yaml case
name: a point follows its source through one, two and three coordinates, and so do its extends
doenetML: <mathInput name="m" prefill="(1,2)"/><point name="P" coords="$m"/><point name="Q" extend="$P"/><p name="n">$P.numDimensions $Q.numDimensions</p>
expect: { shows: "[(1,2)] (1,2) (1,2) 2 2" }
steps:
    - do: typeMath
      name: m
      value: "5"
      expect: { shows: "[5] 5 5 1 1" }
    - do: typeMath
      name: m
      value: (1,2,3)
      expect: { shows: "[(1,2,3)] (1,2,3) (1,2,3) 3 3" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point's dimension is set at the load: coords from a math input is an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$m\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<point name=\"Q\" extend=\"$P\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$m\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<point name=\"Q\" extend=\"$P\"/>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$m\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<point name=\"Q\" extend=\"$P\"/>"'
```

```yaml case
name: a vector of three dimensions dragged by two coordinates keeps its third
doenetML: |
    <graph>
      <vector name="v1">(1,2,3)</vector>
      <vector name="v3" tail="(1,1,1)">(1,2,a)</vector>
      <vector name="v2">(1,2,pi)</vector>
      <vector name="v4" tail="(1,1,pi)"/>
    </graph>
    <graph><point name="free">(0,0)</point></graph>
expect:
    references:
        - { ref: $v1.head, value: "(1,2,3)" }
        - { ref: $v2.head, value: "(1,2,pi)" }
        - { ref: $v4.head, value: "(2,1,pi)" }
steps:
    - do: drag
      name: v1
      to: [4, 5]
      expect:
          references:
              - { ref: $v1.head, value: "(4,5,3)" }
    - do: drag
      name: v3
      to: [4, 5]
      expect:
          references:
              - { ref: $v3.head, value: "(4,5,1+a)" }
              - { ref: $v3.tail, value: "(1,1,1)" }
    - do: drag
      name: v2
      to: [4, 5]
      expect:
          references:
              - { ref: $v2.head, value: "(4,5,pi)" }
              - { ref: $v2.displacement, value: "(4,5,pi)" }
    - do: drag
      name: v4
      to: [4, 5]
      expect:
          references:
              - { ref: $v4.head, value: "(4,5,pi)" }
              - { ref: $v4.tail, value: "(1,1,pi)" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
expectedFailures:
    cells:
        ref: "#3441"
        reason: "a coordinate that isn't a number, a, is NaN"
        fails:
            - 'after step 2 (drag): $v3.head is [[2,3,"NaN"]], expected "(4,5,1+a)"'
```

```yaml case
name: an input bound to a vector's head, tail or displacement can't change its number of coordinates
doenetML: |
    <vector name="v"/>
    <mathInput bindValueTo="$v.head" name="mivh"/>
    <mathInput bindValueTo="$v.displacement" name="mivd"/>
expect:
    references:
        - { ref: $v.head, value: "(1,0)" }
steps:
    - do: typeMath
      name: mivh
      value: "(3,4,5)"
      expect:
          references:
              - { ref: $v.head, value: "(1,0)" }
    - do: typeMath
      name: mivd
      value: "7"
      expect:
          references:
              - { ref: $v.head, value: "(1,0)" }
    - do: typeMath
      name: mivd
      value: "(7,8)"
      expect:
          references:
              - { ref: $v.head, value: "(7,8)" }
```

```yaml case
name: a math holding a tuple takes a tuple of another size from an input
doenetML: |
    <math name="m">(x,y,z)</math>
    <mathInput name="mi" bindValueTo="$m"/>
expect: { shows: "( x, y, z ) [(x,y,z)]" }
steps:
    - do: typeMath
      name: mi
      value: "(a,b,c)"
      expect: { shows: "( a, b, c ) [(a,b,c)]" }
    - do: typeMath
      name: mi
      value: "(d,e)"
      expect: { shows: "( d, e ) [(d,e)]" }
expectedFailures:
    cells:
        ref: "#3480"
        reason: "a tuple of another size is refused: ( a, b, c ) stays"
        fails:
            - "after step 2 (typeMath): shows"
```

```yaml case
principle: DIAGNOSTICS-2.2
name: "a new value from an input of another dimension than the point: an info when clicked, and nothing changes"
doenetML: <point name="P">(1,2)</point><mathInput name="mi" prefill="(4,5,6)"/><updateValue name="uv" target="$P" newValue="$mi"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect: { references: [ { ref: $P, value: "(1,2)" } ] }
steps:
    - do: click
      name: uv
      expect:
          references: [ { ref: $P, value: "(1,2)" } ]
          diagnostics: [ { level: info, marks: '<updateValue name="uv" target="$P" newValue="$mi"/>' } ]
    - do: click
      name: freeClick
      expect:
          showsOf: [ { name: free, shows: "1" } ]
          diagnostics: [ { level: info, marks: '<updateValue name="uv" target="$P" newValue="$mi"/>' } ]
expectedFailures:
    cells:
        ref: "#4101"
        reason: "the refusal is a warning (w0223), not an info"
        fails:
            - 'no info at "<updateValue name=\"uv\"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

### INTERACTION-1.2: a change travels back to what the author or reader set

**Rule.** A change to a value computed from others is passed back, through each formula and
reference, to the values the author wrote or the reader entered, and stored there; everything
computed from them follows. Through a chain of inputs, it lands on the first input.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><number name="m">2$n+1</number><mathInput name="mi">$m</mathInput>` | shows `3 7 [7]`. Type `11` in `mi`: `5 11 [11]` |
| `<mathInput name="a"/><mathInput name="b">$a</mathInput><mathInput name="c">$b</mathInput><p>$a</p>` | type `x` in `c`: `[x] [x] [x] x`. A reload: the same |

**Exceptions.** A formula that doesn't run backward: INTERACTION-2.2. A change to an attribute:
ATTRIBUTES-2.2.

**Related.** INTERACTION-1.1, INTERACTION-1.3, INTERACTION-2.1, ATTRIBUTES-2.2.

**Status.** Known violations: #4548 (the cells core: a drag that writes two entries of a list's entry
keeps one), #4452 (and a change back through a math that reads a text does nothing).

**Cases.**

```yaml case
name: a change through a formula lands on the number it reads
doenetML: <number name="n">3</number><number name="m">2$n+1</number><mathInput name="mi">$m</mathInput>
expect: { shows: "3 7 [7]" }
steps:
    - do: typeMath
      name: mi
      value: "11"
      expect: { shows: "5 11 [11]" }
```

```yaml case
name: a change through a chain of inputs lands on the first
doenetML: <mathInput name="a"/><mathInput name="b">$a</mathInput><mathInput name="c">$b</mathInput><p>$a</p>
expect: { shows: "[] [] [] ＿" }
steps:
    - do: typeMath
      name: c
      value: x
      expect: { shows: "[x] [x] [x] x" }
    - do: reload
      expect: { shows: "[x] [x] [x] x" }
```

```yaml case
name: a point written from inputs moves them when dragged, and they move it
doenetML: |
    <mathInput name="x" prefill="1"/><mathInput name="y" prefill="2"/>
    <graph><point name="P">($x,$y)</point></graph>
expect:
    shows: "[1] [2] [graph]"
    renders:
        P: { coords: [1, 2] }
steps:
    - do: typeMath
      name: x
      value: "-3"
      expect:
          shows: "[-3] [2] [graph]"
          renders:
              P: { coords: [-3, 2] }
    - do: drag
      name: P
      to: [5, -6]
      expect:
          shows: "[5] [-6] [graph]"
          renders:
              P: { coords: [5, -6] }
```

```yaml case
name: a coordinate changed through a point lands on its entry of the tuple it is written from
doenetML: |
    <mathInput name="c" prefill="(1,2)"/><mathInput name="d" prefill="(1,2)"/>
    <point name="P" coords="$c"/><point name="Q" coords="$d.immediateValue"/>
    <mathInput name="px" bindValueTo="$P.x"/><mathInput name="qy" bindValueTo="$Q.y"/>
expect: { shows: "[(1, 2)] [(1, 2)] (1, 2) (1, 2) [1] [2]" }
steps:
    - do: typeMath
      name: px
      value: "3"
      expect: { shows: "[(3, 2)] [(1, 2)] (3, 2) (1, 2) [3] [2]" }
    - do: typeMath
      name: qy
      value: "4"
      expect: { shows: "[(3, 2)] [(1, 4)] (3, 2) (1, 4) [3] [4]" }
expectedFailures:
    cells:
        ref: "#3444"
        reason: "a point whose coords are a tuple from an input is an arity error"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$c\"/>"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"Q\" coords=\"$d.immediateValue\"/>"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: a point's coordinates written in attributes take its drag
doenetML: <graph><point name="A" coords="(1,2)"/><point name="B" xs="3 4"/><point name="C" x="5" y="6"/></graph>
expect:
    shows: "[graph: point, point, point]"
    renders:
        A: { coords: [1, 2] }
        B: { coords: [3, 4] }
        C: { coords: [5, 6] }
steps:
    - do: drag
      name: A
      to: [-1, -2]
      expect:
          renders:
              A: { coords: [-1, -2] }
              B: { coords: [3, 4] }
              C: { coords: [5, 6] }
    - do: drag
      name: B
      to: [-3, -4]
      expect:
          renders:
              A: { coords: [-1, -2] }
              B: { coords: [-3, -4] }
              C: { coords: [5, 6] }
    - do: drag
      name: C
      to: [-5, -6]
      expect:
          renders:
              A: { coords: [-1, -2] }
              B: { coords: [-3, -4] }
              C: { coords: [-5, -6] }
```

```yaml case
name: a drag of a point written from another point moves the other
doenetML: <graph><point name="A">(1,2)</point><point name="P" x="$A.y" y="$A.x"/></graph>
expect:
    renders:
        A: { coords: [1, 2] }
        P: { coords: [2, 1] }
steps:
    - do: drag
      name: P
      to: [5, 6]
      expect:
          renders:
              A: { coords: [6, 5] }
              P: { coords: [5, 6] }
```

```yaml case
name: a coordinate copied from another point passes a drag back to it
doenetML: <graph><point name="P1">(5,6)</point><point name="P2">(1, $P1.y)</point></graph>
expect:
    renders:
        P1: { coords: [5, 6] }
        P2: { coords: [1, 6] }
steps:
    - do: drag
      name: P1
      to: [-1, -7]
      expect:
          renders:
              P1: { coords: [-1, -7] }
              P2: { coords: [1, -7] }
    - do: drag
      name: P2
      to: [9, 8]
      expect:
          renders:
              P1: { coords: [-1, 8] }
              P2: { coords: [9, 8] }
```

```yaml case
name: a drag of an extend that writes a coordinate keeps that coordinate its own, the rest land on the source
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q" extend="$P" x="5"/>
      <point name="R" extend="$Q" y="7"/>
    </graph>
expect:
    renders:
        P: { coords: [1, 2] }
        Q: { coords: [5, 2] }
        R: { coords: [5, 7] }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect:
          renders:
              P: { coords: [1, 4] }
              Q: { coords: [3, 4] }
              R: { coords: [3, 7] }
    - do: drag
      name: R
      to: [-1, -2]
      expect:
          renders:
              P: { coords: [1, 4] }
              Q: { coords: [-1, 4] }
              R: { coords: [-1, -2] }
    - do: drag
      name: P
      to: [6, 0]
      expect:
          renders:
              P: { coords: [6, 0] }
              Q: { coords: [-1, 0] }
              R: { coords: [-1, -2] }
```

```yaml case
name: a polygon's or a polyline's vertex written from a point moves the point, dragged alone or whole
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(-1,-1)</point>
      <polygon name="pg" vertices="$A (3,4) (-5,6)"/>
      <polyline name="c" vertices="(0,0) $B (3,0)"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[1, 2], [3, 4], [-5, 6]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [0, 0]
      expect:
          renders:
              A: { coords: [0, 0] }
              pg: { vertices: [[0, 0], [3, 4], [-5, 6]] }
    - do: drag
      name: pg
      to: [[1, 1], [4, 5], [-4, 7]]
      expect:
          renders:
              A: { coords: [1, 1] }
              pg: { vertices: [[1, 1], [4, 5], [-4, 7]] }
    - do: drag
      name: c
      part: 2
      to: [2, 2]
      expect:
          renders:
              B: { coords: [2, 2] }
    - do: drag
      name: c
      to: [[1, 0], [3, 2], [4, 0]]
      expect:
          renders:
              B: { coords: [3, 2] }
```

```yaml case
name: a vertex written from another polygon's vertex moves that polygon
doenetML: |
    <graph>
      <polygon name="p1" vertices="(0,0) (2,0) (0,2)"/>
      <polygon name="p2" vertices="$p1.vertices[2] (5,5) (4,0)"/>
    </graph>
expect:
    renders:
        p2: { vertices: [[2, 0], [5, 5], [4, 0]] }
steps:
    - do: drag
      name: p2
      part: 1
      to: [3, -1]
      expect:
          renders:
              p1: { vertices: [[0, 0], [3, -1], [0, 2]] }
              p2: { vertices: [[3, -1], [5, 5], [4, 0]] }
```

```yaml case
name: a rectangle's corners, and its width, written from points and a number, move them
doenetML: |
    <graph>
      <point name="P">(0,0)</point>
      <point name="Q">(4,2)</point>
      <rectangle name="r" vertices="$P $Q"/>
      <rectangle name="s" width="$w" height="2"/>
    </graph>
    <number name="w">4</number>
expect:
    shows: "[graph: point, point, rectangle, rectangle] 4"
steps:
    - do: drag
      name: r
      part: 3
      to: [5, 5]
      expect:
          renders:
              P: { coords: [0, 0] }
              Q: { coords: [5, 5] }
    - do: drag
      name: r
      part: 2
      to: [6, -1]
      expect:
          renders:
              P: { coords: [0, -1] }
              Q: { coords: [6, 5] }
    - do: drag
      name: r
      to: [[1, 0], [7, 0], [7, 6], [1, 6]]
      expect:
          renders:
              P: { coords: [1, 0] }
              Q: { coords: [7, 6] }
    - do: drag
      name: s
      part: 3
      to: [6, 6]
      expect:
          shows: "[graph: point, point, rectangle, rectangle] 6"
          renders:
              s: { vertices: [[0, 0], [6, 0], [6, 6], [0, 6]] }
```

```yaml case
name: a line segment's endpoint written from a point moves the point, dragged alone or whole
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
      <lineSegment name="s" endpoints="$A $B"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [3, 4]] }
steps:
    - do: drag
      name: s
      part: 1
      to: [0, 0]
      expect:
          renders:
              A: { coords: [0, 0] }
              B: { coords: [3, 4] }
              s: { endpoints: [[0, 0], [3, 4]] }
    - do: drag
      name: s
      to: [[1, 1], [4, 5]]
      expect:
          renders:
              A: { coords: [1, 1] }
              B: { coords: [4, 5] }
    - do: drag
      name: A
      to: [2, -1]
      expect:
          renders:
              s: { endpoints: [[2, -1], [4, 5]] }
```

```yaml case
name: a circle dragged by its center moves the points it passes through
doenetML: |
    <graph>
      <point name="A">(-2,0)</point>
      <point name="B">(2,0)</point>
      <circle name="c" through="$A $B"/>
    </graph>
expect:
    renders:
        c: { center: [0, 0], radius: 2 }
steps:
    - do: drag
      name: c
      to: [1, 1]
      expect:
          renders:
              A: { coords: [-1, 1] }
              B: { coords: [3, 1] }
              c: { center: [1, 1], radius: 2 }
    - do: reload
      expect:
          renders:
              A: { coords: [-1, 1] }
              B: { coords: [3, 1] }
```

```yaml case
name: a drag of an extend whose x is written from the value its source's x reads moves both, and lands its y on the source
principle: [INTERACTION-1.3, REFERENCES-1.5]
doenetML: |
    <number name="n">1</number><math name="c" simplify>(2$n+1,1)</math>
    <graph><point name="P" coords="$c"/><point name="Q" extend="$P" x="2$n-1"/></graph>
    <graph><point name="P0" coords="(2$n+1,1)"/><point name="Q0" extend="$P0" x="2$n-1"/></graph>
expect:
    renders:
        P: { coords: [3, 1] }
        Q: { coords: [1, 1] }
        P0: { coords: [3, 1] }
steps:
    - do: drag
      name: Q
      to: [-2, 3]
      expect:
          references: [{ ref: $n, value: -0.5 }]
          renders: { P: { coords: [0, 3] }, Q: { coords: [-2, 3] }, P0: { coords: [0, 1] }, Q0: { coords: [-2, 1] } }
    - do: drag
      name: Q0
      to: [4, 5]
      expect:
          references: [{ ref: $n, value: 2.5 }]
          renders: { P0: { coords: [6, 5] }, Q0: { coords: [4, 5] }, P: { coords: [6, 3] } }
```

```yaml case
name: a drag of a point through a math input and a math lands on the number the math reads
principle: INTERACTION-1.3
doenetML: |
    <number name="n">1</number><math name="c" simplify>(2$n+1,1)</math><mathInput name="mi" bindValueTo="$c"/>
    <graph><point name="P" coords="$mi"/><point name="Q" extend="$P" x="2$n-1"/></graph>
expect:
    renders: { P: { coords: [3, 1] }, Q: { coords: [1, 1] } }
steps:
    - do: drag
      name: Q
      to: [-2, 3]
      expect:
          references: [{ ref: $n, value: -0.5 }]
          renders: { P: { coords: [0, 3] }, Q: { coords: [-2, 3] } }
    - do: typeMath
      name: mi
      value: "(6,9)"
      expect:
          references: [{ ref: $n, value: 2.5 }]
          renders: { P: { coords: [6, 9] }, Q: { coords: [4, 9] } }
expectedFailures:
    cells:
        ref: "#3444"
        reason: "a point whose coords is a math input is an error"
        fails:
            - "after the load: renders P: it is"
            - "after the load: renders Q: it is"
            - 'after the load: unexpected error cells-arity-mismatch at "<point name=\"P\" coords=\"$mi\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<point name=\"Q\"'
            - "after step 1 (drag): Error"
```

```yaml case
name: an entry in an input bound to a number that reads a math input changes that math input, and what reads the number follows
doenetML: <mathInput name="mi" prefill="5"/><number name="n">$mi</number><math simplify>$n+1</math><mathInput name="b" bindValueTo="$n"/>
expect: { shows: "[5] 5 6 [5]" }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { shows: "[7] 7 8 [7]" } }
    - { do: typeMath, name: b, value: "10", expect: { shows: "[10] 10 11 [10]" } }
```

### INTERACTION-2.1: derived values are never stored

**Rule.** Only the values the author wrote or the reader entered are stored and saved. A value
computed from them is computed again, after a change and after a reload, so it always follows them.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="ni" prefill="3"/><number name="m">2$ni+1</number><mathInput name="mi">$m</mathInput>` | type `11` in `mi`: `[5] 11 [11]`. A reload: the same. Type `1` in `ni`: `[1] 3 [3]` |

**Related.** INTERACTION-1.2, SAVING-2.1, SAVING-2.2.

**Status.** Holds.

**Cases.**

```yaml case
name: a value computed from the reader's work is computed again, not kept
doenetML: <mathInput name="ni" prefill="3"/><number name="m">2$ni+1</number><mathInput name="mi">$m</mathInput>
expect: { shows: "[3] 7 [7]" }
steps:
    - do: typeMath
      name: mi
      value: "11"
      expect: { shows: "[5] 11 [11]" }
    - do: reload
      expect: { shows: "[5] 11 [11]" }
    - do: typeMath
      name: ni
      value: "1"
      expect: { shows: "[1] 3 [3]" }
```

```yaml case
name: a point coordinate that is a formula of what an input holds follows an entry
doenetML: <mathInput name="a" prefill="2"/><graph><point name="P" x="$a^2" y="1"/><point name="Q" x="$a" y="$a*3"/></graph>
expect: { renders: { P: { coords: [4, 1] }, Q: { coords: [2, 6] } } }
steps:
    - { do: typeMath, name: a, value: "-1.5", expect: { renders: { P: { coords: [2.25, 1] }, Q: { coords: [-1.5, -4.5] } } } }
```

### INTERACTION-1.3: a formula runs backward in the common cases

**Rule.** A change runs backward through a formula with one changeable value combined with constants
by `+ − × ÷`: the value is set so the formula gives what was asked. Values that are `fixed` count as
constants. In a tuple (a point's coordinates, a vector's head), each coordinate runs backward on its
own: those that can are written, and the others keep what they computed.
A list's items in brackets are coordinates of the tuple too (LISTS-2.9): each item takes its
coordinate, as `$a` does in `($a, x)`, and an empty list takes none. An entry with another count
than the tuple has snaps back whole (INTERACTION-2.2).

A drag gives decimals, and what it sets back in a math or a math input is a decimal too: with `2$a`
a point's x, a drag to x = 5 sets `a` to `2.5`, not `5/2`. Typing keeps the kind of number typed: in
an input bound to `2$a`, or to that point's x, `5` sets `a` to `5/2`, `1/3` to `1/6`, and `2.5` to
`1.25`. A `<number>` holds the numeric value either way: `5` sets it to `2.5`.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><number name="m">$n+1</number><mathInput name="mi">$m</mathInput>` | type `10` in `mi`: `9 10 [10]` |
| `<number name="k" fixed>2</number><number name="n">3</number><number name="m">$k $n</number><mathInput name="mi">$m</mathInput>` | shows `2 3 6 [6]`. Type `10` in `mi`: `2 5 10 [10]` |
| `<number name="a">2</number><number name="b">3</number><math name="m">($a^2,$b)</math><mathInput name="mi">$m</mathInput>` | type `(5,6)` in `mi`: `2 6 (2^2,6) [(2^2,6)]` |
| `<number name="a">1</number><number name="b">2</number><number name="c">3</number><graph><point name="P">($a+$b,$c)</point></graph>` | drag `P` to (7, 8): `1 2 8 [graph]` |
| `<number name="a">1</number><number name="b">2</number><graph><vector name="v" head="(2$a,$b)"/></graph>` | drag `v`'s head to (6, 7): `3 7 [graph]` |
| `<math name="a">x</math><math name="b">+$a</math><mathInput name="mi" bindValueTo="$b"/>` | type `y` in `mi`: `y +y [+y]` |
| `<math name="a">1</math><math name="m" simplify>2$a</math><mathInput name="mi" bindValueTo="$m"/>` | type `5` in `mi`: `5/2 5 [5]` |
| `<list name="l" type="math"/><list name="m" type="math">a b</list><math name="c">($l, $m)</math><mathInput name="mi" bindValueTo="$c"/>` | shows `a, b (a, b) [(a, b)]`. Type `(c, d)` in `mi`: `c, d (c, d) [(c, d)]`; then `(e, f, g)`: the same |

**Exceptions.** What doesn't run backward: INTERACTION-2.2. An operator that snaps its value:
INTERACTION-2.3.

**Related.** INTERACTION-1.2, INTERACTION-2.2, INTERACTION-2.3, LISTS-2.9.

**Status.** Known violations: #4351 (the JavaScript core: a drag back through a product writes a
fraction in a math or a math input), #4371 (the cells core: an entry back through a product writes a
decimal, and a typed fraction changes nothing), #4353 (the cells core: an entry back through a math
to a math input changes nothing), #4706 (the cells core: an entry back through a list's items in
brackets changes nothing).

**Cases.**

```yaml case
name: a number one more than another runs backward
doenetML: <number name="n">3</number><number name="m">$n+1</number><mathInput name="mi">$m</mathInput>
expect: { shows: "3 4 [4]" }
steps:
    - do: typeMath
      name: mi
      value: "10"
      expect: { shows: "9 10 [10]" }
```

```yaml case
name: a fixed value counts as a constant
doenetML: <number name="k" fixed>2</number><number name="n">3</number><number name="m">$k $n</number><mathInput name="mi">$m</mathInput>
expect: { shows: "2 3 6 [6]" }
steps:
    - do: typeMath
      name: mi
      value: "10"
      expect: { shows: "2 5 10 [10]" }
```

```yaml case
name: a tuple writes the coordinates that run backward
doenetML: <number name="a">2</number><number name="b">3</number><math name="m">($a^2,$b)</math><mathInput name="mi">$m</mathInput>
expect: { shows: "2 3 (2^{2},3) [(2^{2},3)]" }
steps:
    - do: typeMath
      name: mi
      value: (5,6)
      expect: { shows: "2 6 (2^{2},6) [(2^{2},6)]" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "it shows (4, 3), simplified, and reports an info that the binding meets a power"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected info cells-request-meets-no-inverse at "<mathInput name=\"mi\">$m</mathInput>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected info cells-request-meets-no-inverse at "<mathInput name=\"mi\">$m</mathInput>"'
```

```yaml case
name: a dragged point writes the coordinates that run backward
doenetML: <number name="a">1</number><number name="b">2</number><number name="c">3</number><graph><point name="P">($a+$b,$c)</point></graph>
expect: { shows: "1 2 3 [graph]" }
steps:
    - do: drag
      name: P
      to: [7, 8]
      expect: { shows: "1 2 8 [graph]" }
expectedFailures:
    cells:
        ref: "#3608"
        reason: "the sum of two changeable values is written: a becomes 5"
        fails:
            - "after step 1 (drag): shows"
```

```yaml case
name: a vector's head dragged runs backward through its formula
doenetML: <number name="a">1</number><number name="b">2</number><graph><vector name="v" head="(2$a,$b)"/></graph>
expect: { shows: "1 2 [graph]" }
steps:
    - do: drag
      name: v
      to: [6, 7]
      expect: { shows: "3 7 [graph]" }
```

```yaml case
name: a point whose coordinates are a formula of one value runs backward
doenetML: |
    <math name="d">5</math>
    <graph><point name="P">($d, 3-$d)</point></graph>
expect:
    shows: "5 [graph: point]"
    renders:
        P: { coords: [5, -2] }
steps:
    - do: drag
      name: P
      to: [2, 1]
      expect:
          shows: "2 [graph: point]"
          renders:
              P: { coords: [2, 1] }
```

```yaml case
name: a point of vector arithmetic drags through it
doenetML: |
    <math name="m" fixed>(6,3)</math>
    <graph><point name="P">(3,4) + 2(1,-1)</point><point name="Q">2$m - 3$P</point></graph>
expect:
    shows: "(6,3) [graph: point, point]"
    renders:
        P: { coords: [5, 2] }
        Q: { coords: [-3, 0] }
steps:
    - do: drag
      name: P
      to: [1, 4]
      expect:
          renders:
              P: { coords: [1, 4] }
              Q: { coords: [9, -6] }
    - do: drag
      name: Q
      to: [-9, 9]
      expect:
          renders:
              P: { coords: [7, -1] }
              Q: { coords: [-9, 9] }
```

```yaml case
name: a midpoint drags through a location-fixed point as through a constant, and not through one only draggable="false"
doenetML: |
    <graph>
      <point name="P" fixLocation>(1,2)</point>
      <point name="Q">(3,4)</point>
      <point name="M">($P+$Q)/2</point>
      <point name="P2" draggable="false">(1,2)</point>
      <point name="Q2">(3,4)</point>
      <point name="M2">($P2+$Q2)/2</point>
    </graph>
expect:
    renders:
        M: { coords: [2, 3] }
        M2: { coords: [2, 3] }
steps:
    - do: drag
      name: M
      to: [5, 5]
      expect:
          renders:
              P: { coords: [1, 2] }
              Q: { coords: [9, 8] }
              M: { coords: [5, 5] }
    - do: drag
      name: M2
      to: [5, 5]
      expect:
          renders:
              P2: { coords: [1, 2] }
              Q2: { coords: [3, 4] }
              M2: { coords: [2, 3] }
expectedFailures:
    cells:
        ref: "#3374"
        reason: "the drag is passed back to the point that is only draggable=\"false\""
        fails:
            - "after step 2 (drag): renders P2: coords"
            - "after step 2 (drag): renders M2: coords"
```

```yaml case
name: a vector of vector arithmetic drags through it
doenetML: |
    <math name="m" fixed>(6,3)</math>
    <graph><vector name="v">(3,4) + 2(1,-1)</vector><vector name="w">2$m - 3$v</vector></graph>
expect:
    renders:
        v: { tail: [0, 0], head: [5, 2] }
        w: { tail: [0, 0], head: [-3, 0] }
steps:
    - do: drag
      name: v
      to: [1, 4]
      expect:
          renders:
              v: { head: [1, 4] }
              w: { head: [9, -6] }
    - do: drag
      name: w
      to: [-9, 9]
      expect:
          renders:
              v: { head: [7, -1] }
              w: { head: [-9, 9] }
```

```yaml case
principle: INTERACTION-1.2
name: a polygon's and a polyline's vertices written as formulas run backward to what they read
doenetML: |
    <math name="m" fixed>(-3,2)</math>
    <math name="k">-1</math>
    <graph>
      <point name="P">(2,1)</point>
      <polygon name="pg" vertices="2(2,-3)+(3,4) 3$P $P+2$m (-4,$k)"/>
      <polyline name="c" vertices="$P+2$m (0,0) (1,1)"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[7, -2], [6, 3], [-4, 5], [-4, -1]] }
        c: { vertices: [[-4, 5], [0, 0], [1, 1]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [3, 5]
      expect:
          renders:
              pg: { vertices: [[3, 5], [6, 3], [-4, 5], [-4, -1]] }
    - do: drag
      name: pg
      part: 2
      to: [-9, -6]
      expect:
          renders:
              P: { coords: [-3, -2] }
              pg: { vertices: [[3, 5], [-9, -6], [-9, 2], [-4, -1]] }
              c: { vertices: [[-9, 2], [0, 0], [1, 1]] }
    - do: drag
      name: c
      part: 1
      to: [-3, 1]
      expect:
          renders:
              P: { coords: [3, -3] }
              pg: { vertices: [[3, 5], [9, -9], [-3, 1], [-4, -1]] }
    - do: drag
      name: pg
      part: 4
      to: [2, 7]
      expect:
          renders:
              pg: { vertices: [[3, 5], [9, -9], [-3, 1], [2, 7]] }
          references:
              - { ref: $k, value: 7 }
    - do: drag
      name: pg
      part: 3
      to: [1, 0]
      expect:
          renders:
              P: { coords: [7, -4] }
              pg: { vertices: [[3, 5], [21, -12], [1, 0], [2, 7]] }
              c: { vertices: [[1, 0], [0, 0], [1, 1]] }
```

```yaml case
name: a vertex written from the polygon's other vertices runs backward to the one that isn't fixed
doenetML: |
    <setup>
      <point name="A" extend="$pg.vertices[1]" fixed/>
      <point name="C" extend="$pg.vertices[3]" fixed/>
      <point name="B2" extend="$q.vertices[2]" fixed/>
      <point name="C2" extend="$q.vertices[3]" fixed/>
    </setup>
    <graph>
      <polygon name="pg" vertices="(1,2) (3,4) (-5,6) ($A.x+$C.x-$pg.vertices[2].x, $A.y+$C.y-$pg.vertices[2].y)"/>
      <polygon name="q" vertices="(1,2) (3,4) (-5,6) ($C2[1]+$B2[1]-$q.vertices[1][1], $C2[2]+$B2[2]-$q.vertices[1][2])"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[1, 2], [3, 4], [-5, 6], [-7, 4]] }
        q: { vertices: [[1, 2], [3, 4], [-5, 6], [-3, 8]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [-4, -1]
      expect:
          renders:
              pg: { vertices: [[-4, -1], [3, 4], [-5, 6], [-12, 1]] }
    - do: drag
      name: pg
      part: 4
      to: [7, 0]
      expect:
          renders:
              pg: { vertices: [[-4, -1], [-16, 5], [-5, 6], [7, 0]] }
    - do: drag
      name: pg
      part: 2
      to: [8, 9]
      expect:
          renders:
              pg: { vertices: [[-4, -1], [8, 9], [-5, 6], [-17, -4]] }
    - do: drag
      name: pg
      part: 3
      to: [-3, 7]
      expect:
          renders:
              pg: { vertices: [[-4, -1], [8, 9], [-3, 7], [-15, -3]] }
    - do: drag
      name: q
      part: 2
      to: [8, 9]
      expect:
          renders:
              q: { vertices: [[1, 2], [8, 9], [-5, 6], [2, 13]] }
    - do: drag
      name: q
      part: 3
      to: [-3, 7]
      expect:
          renders:
              q: { vertices: [[1, 2], [8, 9], [-3, 7], [4, 14]] }
    - do: drag
      name: q
      part: 1
      to: [-4, -1]
      expect:
          renders:
              q: { vertices: [[-4, -1], [8, 9], [-3, 7], [9, 17]] }
    - do: drag
      name: q
      part: 4
      to: [7, 0]
      expect:
          renders:
              q: { vertices: [[-2, 16], [8, 9], [-3, 7], [7, 0]] }
```

```yaml case
name: a polygon's and a triangle's vertices written from another's with their coordinates swapped run back to them
doenetML: |
    <setup>
      <point name="flip3">($t1.vertices[3][2], $t1.vertices[3][1])</point>
      <point name="flip6">($t4.vertices[3][2], $t4.vertices[3][1])</point>
    </setup>
    <graph>
      <polygon name="p1" vertices="(-9,6) (-3,7) (4,0) (8,5)"/>
      <polygon name="p2" vertices="$p1.vertices[1] ($p1.vertices[2].y, $p1.vertices[2].x) $p1.vertices[3] ($p1.vertices[4][2], $p1.vertices[4][1])"/>
      <triangle name="t1" vertices="(1,2)"/>
      <triangle name="t2" vertices="($t1.vertices[1].y, $t1.vertices[1].x) ($t1.vertices[2].y, $t1.vertices[2].x) $flip3"/>
      <triangle name="t4" vertices="(1,2) (3,4) (-5,6)"/>
      <triangle name="t5" vertices="($t4.vertices[1].y, $t4.vertices[1].x) ($t4.vertices[2].y, $t4.vertices[2].x) $flip6"/>
      <point name="A" hide>($B.y, $B.x)</point>
      <point name="B" hide>(3,5)</point>
      <point name="C" hide>(-5,2)</point>
      <triangle name="t3" vertices="$A $B $C"/>
    </graph>
expect:
    renders:
        p2: { vertices: [[-9, 6], [7, -3], [4, 0], [5, 8]] }
        t2: { vertices: [[2, 1], [0, 1], [0, 0]] }
        t3: { vertices: [[5, 3], [3, 5], [-5, 2]] }
        t5: { vertices: [[2, 1], [4, 3], [6, -5]] }
steps:
    - do: drag
      name: p1
      to: [[-8, 7], [-2, 8], [5, 1], [9, 6]]
      expect:
          renders:
              p2: { vertices: [[-8, 7], [8, -2], [5, 1], [6, 9]] }
    - do: drag
      name: p2
      to: [[-6, 6], [10, -3], [7, 0], [8, 8]]
      expect:
          renders:
              p1: { vertices: [[-6, 6], [-3, 10], [7, 0], [8, 8]] }
              p2: { vertices: [[-6, 6], [10, -3], [7, 0], [8, 8]] }
    - do: drag
      name: t1
      to: [[2, 3], [2, 1], [1, 1]]
      expect:
          renders:
              t2: { vertices: [[3, 2], [1, 2], [1, 1]] }
    - do: drag
      name: t2
      to: [[2, 4], [0, 4], [0, 3]]
      expect:
          renders:
              t1: { vertices: [[4, 2], [4, 0], [3, 0]] }
              t2: { vertices: [[2, 4], [0, 4], [0, 3]] }
    - do: drag
      name: t3
      part: 1
      to: [-1, 4]
      expect:
          renders:
              t3: { vertices: [[-1, 4], [4, -1], [-5, 2]] }
          references:
              - { ref: $B, value: "(4,-1)" }
    - do: drag
      name: t3
      part: 2
      to: [7, -8]
      expect:
          renders:
              t3: { vertices: [[-8, 7], [7, -8], [-5, 2]] }
    - do: drag
      name: t3
      part: 3
      to: [0, 6]
      expect:
          renders:
              t3: { vertices: [[-8, 7], [7, -8], [0, 6]] }
          references:
              - { ref: $C, value: "(0,6)" }
    - do: drag
      name: t4
      to: [[8, -1], [10, 1], [2, 3]]
      expect:
          renders:
              t5: { vertices: [[-1, 8], [1, 10], [3, 2]] }
    - do: drag
      name: t5
      to: [[2, -5], [4, -3], [6, -11]]
      expect:
          renders:
              t4: { vertices: [[-5, 2], [-3, 4], [-11, 6]] }
              t5: { vertices: [[2, -5], [4, -3], [6, -11]] }
    - do: drag
      name: t4
      part: 3
      to: [0, 7]
      expect:
          renders:
              t5: { vertices: [[2, -5], [4, -3], [7, 0]] }
```

```yaml case
name: a vector's head scaled by a fixed value runs backward to the vector it is written from
doenetML: |
    <point name="zero" fixed>(0,0)</point>
    <mathInput name="a" prefill="2"/>
    <math name="aFixed" fixed>$a</math>
    <graph>
      <vector name="original" tail="$zero" head="(1,3)"/>
      <vector name="multiplied" tail="$zero" head="($aFixed $original.head.x, $aFixed $original.head.y)"/>
    </graph>
expect:
    renders:
        original: { tail: [0, 0], head: [1, 3] }
        multiplied: { tail: [0, 0], head: [2, 6] }
steps:
    - do: drag
      name: multiplied
      to: [5, -4]
      expect:
          renders:
              original: { head: [2.5, -2] }
              multiplied: { head: [5, -4] }
    - do: typeMath
      name: a
      value: "-1"
      expect:
          renders:
              original: { head: [2.5, -2] }
              multiplied: { head: [-2.5, 2] }
    - do: drag
      name: multiplied
      to: [6, 3]
      expect:
          renders:
              original: { head: [-6, -3] }
              multiplied: { head: [6, 3] }
    - do: drag
      name: original
      to: [-5, 1]
      expect:
          renders:
              original: { head: [-5, 1] }
              multiplied: { head: [5, -1] }
expectedFailures:
    cells:
        ref: "#3431"
        reason: "the fixed math holds the input it is written from, so typing into it is refused"
        fails:
            - 'after step 2 (typeMath): renders multiplied: head is'
            - 'after step 3 (drag): renders original: head is'
            - 'after step 4 (drag): renders multiplied: head is'
```

```yaml case
name: a unary plus runs backward
doenetML: |
    <math name="a">x</math>
    <math name="b">+$a</math>
    <mathInput name="i" bindValueTo="$b"/>
expect: { shows: "x +x [+x]" }
steps:
    - do: typeMath
      name: i
      value: "y"
      expect: { shows: "y +y [+y]" }
expectedFailures:
    cells:
        ref: "#3476"
        reason: "a unary plus doesn't run backward"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: points in a repeat that read each other, either one dragged, write the values they read
doenetML: |
    <graph><repeatForSequence from="1" to="3" valueName="n" name="repeat"><point name="P1">($q $n^2, $P2.x)</point><point name="P2">($r $n, $P1.x)</point></repeatForSequence></graph>
    <p><math name="q">1</math> <math name="r">1</math></p>
expect: { shows: "[graph] 1 1", references: [{ ref: "$repeat[3].P1", value: "(9, 3)" }] }
steps:
    - do: drag
      name: repeat[2].P1
      to: [8, 6]
      expect:
          shows: "[graph] 2 3"
          references:
              - { ref: "$repeat[2].P1", value: "(8, 6)" }
              - { ref: "$repeat[3].P1", value: "(18, 9)" }
              - { ref: "$repeat[1].P2", value: "(3, 2)" }
    - do: drag
      name: repeat[1].P2
      to: [5, 7]
      expect:
          shows: "[graph] 7 5"
          references:
              - { ref: "$repeat[1].P2", value: "(5, 7)" }
              - { ref: "$repeat[1].P1", value: "(7, 5)" }
              - { ref: "$repeat[2].P1", value: "(28, 10)" }
              - { ref: "$repeat[3].P2", value: "(15, 63)" }
```

```yaml case
name: a drag back through a product writes a decimal in the input, not a fraction
doenetML: |
    <mathInput name="a" prefill="-3"/><mathInput name="b" prefill="2"/><mathInput name="c" prefill="1"/><graph><point name="P">($a<math extend="$b" fixed/>, -7)</point><point name="Q" x="2$c" y="1"/></graph><p name="p">$a|$b|$c</p>
expect: { showsOf: [{ name: p, shows: "-3|2|1" }], renders: { P: { coords: [-6, -7] }, Q: { coords: [2, 1] } } }
steps:
    - { do: drag, name: P, to: [5, 6], expect: { showsOf: [{ name: a, shows: "[2.5]" }, { name: p, shows: "2.5|2|1" }], renders: { P: { coords: [5, 6] } } } }
    - { do: drag, name: Q, to: [7, 1], expect: { showsOf: [{ name: c, shows: "[3.5]" }, { name: p, shows: "2.5|2|3.5" }], renders: { Q: { coords: [7, 1] } } } }
expectedFailures:
    js:
        ref: "#4351"
        reason: "a fraction is written: 5/2"
        fails:
            - "after step 1 (drag): a shows"
            - "after step 1 (drag): p shows"
            - "after step 2 (drag): c shows"
            - "after step 2 (drag): p shows"
```

```yaml case
name: an entry through a product keeps the kind of number typed, in a math input
doenetML: <mathInput name="a" prefill="1"/><math name="m" simplify>2$a</math><mathInput name="i" bindValueTo="$m"/><p name="p">$a|$i</p>
expect: { showsOf: [{ name: p, shows: "1|2" }] }
steps:
    - { do: typeMath, name: i, value: "5", expect: { showsOf: [{ name: p, shows: "\\frac{5}{2}|5" }] } }
    - { do: typeMath, name: i, value: 1/3, expect: { showsOf: [{ name: p, shows: "\\frac{1}{6}|\\frac{1}{3}" }] } }
    - { do: typeMath, name: i, value: "2.5", expect: { showsOf: [{ name: p, shows: "1.25|2.5" }] } }
expectedFailures:
    cells:
        ref: "#4353"
        reason: "an entry changes nothing"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
```

```yaml case
name: an entry through a product keeps the kind of number typed, in a math
doenetML: <math name="a">1</math><math name="m" simplify>2$a</math><mathInput name="i" bindValueTo="$m"/><p name="p">$a|$i</p>
expect: { showsOf: [{ name: p, shows: "1|2" }] }
steps:
    - { do: typeMath, name: i, value: "5", expect: { showsOf: [{ name: p, shows: "\\frac{5}{2}|5" }] } }
    - { do: typeMath, name: i, value: 1/3, expect: { showsOf: [{ name: p, shows: "\\frac{1}{6}|\\frac{1}{3}" }] } }
    - { do: typeMath, name: i, value: "2.5", expect: { showsOf: [{ name: p, shows: "1.25|2.5" }] } }
expectedFailures:
    cells:
        ref: "#4371"
        reason: "a decimal is written, and a typed fraction changes nothing"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: an entry through a product writes a number's numeric value
doenetML: <number name="a">1</number><math name="m" simplify>2$a</math><mathInput name="i" bindValueTo="$m"/><p name="p">$a|$i</p>
expect: { showsOf: [{ name: p, shows: "1|2" }] }
steps:
    - { do: typeMath, name: i, value: "5", expect: { showsOf: [{ name: p, shows: "2.5|5" }] } }
    - { do: typeMath, name: i, value: 1/4, expect: { showsOf: [{ name: p, shows: "0.125|0.25" }] } }
    - { do: typeMath, name: i, value: "2.5", expect: { showsOf: [{ name: p, shows: "1.25|2.5" }] } }
expectedFailures:
    cells:
        ref: "#4371"
        reason: "a typed fraction changes nothing"
        fails:
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: a point's coordinate written as a product, typed, keeps the kind of number typed, and dragged, writes a decimal
doenetML: <mathInput name="f" prefill="1"/><graph><point name="P" x="2$f" y="1"/></graph><mathInput name="i" bindValueTo="$P.x"/><p name="p">$f</p>
expect: { showsOf: [{ name: p, shows: "1" }], renders: { P: { coords: [2, 1] } } }
steps:
    - { do: typeMath, name: i, value: "5", expect: { showsOf: [{ name: p, shows: "\\frac{5}{2}" }], renders: { P: { coords: [5, 1] } } } }
    - { do: typeMath, name: i, value: 1/3, expect: { showsOf: [{ name: p, shows: "\\frac{1}{6}" }] } }
    - { do: typeMath, name: i, value: "3.5", expect: { showsOf: [{ name: p, shows: "1.75" }], renders: { P: { coords: [3.5, 1] } } } }
    - { do: drag, name: P, to: [5, 1], expect: { showsOf: [{ name: p, shows: "2.5" }], renders: { P: { coords: [5, 1] } } } }
expectedFailures:
    js:
        ref: "#4351"
        reason: "a drag writes a fraction"
        fails:
            - "after step 4 (drag): p shows"
    cells:
        ref: "#4371"
        reason: "a decimal is written, and a typed fraction changes nothing"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: a drag back through a product writes a decimal in a math, and an entry keeps the kind of number typed
doenetML: <math name="a">1</math><graph><point name="P" x="2$a" y="1"/></graph><mathInput name="i" bindValueTo="$P.x"/><p name="p">$a</p>
expect: { showsOf: [{ name: p, shows: "1" }], renders: { P: { coords: [2, 1] } } }
steps:
    - { do: drag, name: P, to: [7, 1], expect: { showsOf: [{ name: p, shows: "3.5" }], renders: { P: { coords: [7, 1] } } } }
    - { do: typeMath, name: i, value: "5", expect: { showsOf: [{ name: p, shows: "\\frac{5}{2}" }], renders: { P: { coords: [5, 1] } } } }
expectedFailures:
    js:
        ref: "#4351"
        reason: "a drag writes a fraction"
        fails:
            - "after step 1 (drag): p shows"
    cells:
        ref: "#4371"
        reason: "a decimal is written"
        fails:
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: the max or min of one value runs backward to it
doenetML: |
    <number name="a">3</number><math name="b">4</math><max name="x">$a</max><min name="y">$b</min><mathInput name="mi">$x</mathInput><mathInput name="ni">$y</mathInput>
expect: { shows: "3 4 3 4 [3] [4]" }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { shows: "7 4 7 4 [7] [4]" } }
    - { do: typeMath, name: ni, value: "1", expect: { shows: "7 1 7 1 [7] [1]" } }
```

```yaml case
name: an entry back through a math's formula lands on the math input it reads
doenetML: <mathInput name="mi" prefill="5"/><math name="m">$mi+1</math><mathInput name="b" bindValueTo="$m"/>
expect: { shows: "[5] 5+1 [5+1]" }
steps:
    - { do: typeMath, name: b, value: "10", expect: { shows: "[9] 9+1 [9+1]" } }
expectedFailures:
    cells:
        ref: "#4353"
        reason: "the entry changes nothing"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a sum passes an entry to its one changeable value, past a fixed number, a fixed input or a number reading only a fixed one, and a product with none takes no entry
principle: [INHERITANCE-1.1, INTERACTION-1.1]
doenetML: |
    <setup><mathInput name="a0" prefill="2"/><number name="a" fixed>$a0</number><mathInput name="r" fixed prefill="1"/><number name="h">$a</number></setup>
    <number name="b">3</number> <number name="s">$a+$b</number> <mathInput name="mi">$s</mathInput>
    <number name="w">2</number> <number name="t">$r+$w</number> <mathInput name="mj">$t</mathInput>
    <number name="v">3</number> <number name="u">$h+$v</number> <mathInput name="mk">$u</mathInput>
    <number name="p">2$a</number> <mathInput name="ml">$p</mathInput> <p>$a0 $a</p>
expect:
    shows: "3 5 [5] 2 3 [3] 3 5 [5] 4 [4] 2 2"
    diagnostics: &d [{ level: warning, marks: '<mathInput name="ml">$p</mathInput>' }]
steps:
    - { do: typeMath, name: mi, value: "10", expect: { shows: "8 10 [10] 2 3 [3] 3 5 [5] 4 [4] 2 2", diagnostics: *d } }
    - { do: typeMath, name: mj, value: "10", expect: { shows: "8 10 [10] 9 10 [10] 3 5 [5] 4 [4] 2 2", diagnostics: *d } }
    - { do: typeMath, name: mk, value: "10", expect: { shows: "8 10 [10] 9 10 [10] 8 10 [10] 4 [4] 2 2", diagnostics: *d } }
    - { do: typeMath, name: ml, value: "10", expect: { shows: "8 10 [10] 9 10 [10] 8 10 [10] 4 [4] 2 2", diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"ml\">$p</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ml\">$p</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ml\">$p</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ml\">$p</mathInput>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"ml\">$p</mathInput>"'
    cells:
        ref: "#3178"
        reason: "no warning at the binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"ml\">$p</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ml\">$p</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ml\">$p</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ml\">$p</mathInput>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"ml\">$p</mathInput>"'
```

```yaml case
name: a sum of maths passes an entry to its one changeable value, past a fixed math, a fixed input or a math reading only a fixed one, and a product with none takes no entry
principle: [INHERITANCE-1.1, INTERACTION-1.1]
doenetML: |
    <mathInput name="a0" prefill="2"/> <math name="a" fixed>$a0</math>
    <p name="p1"><mathInput name="r" fixed prefill="1"/> <math name="w">2</math> <math name="t">$r+$w</math> <mathInput name="it" bindValueTo="$t"/></p>
    <p name="p2"><math name="h">$a</math> <math name="v">2</math> <math name="u">$h+$v</math> <mathInput name="iu" bindValueTo="$u"/></p>
    <p><math name="pr">y$a</math> <mathInput name="ip" bindValueTo="$pr"/></p>
    <p name="p4"><mathInput name="b" prefill="3"/> <math name="s">$a+$b</math> <mathInput name="is" bindValueTo="$s"/></p><p name="o">$a0 $a</p>
expect:
    showsOf: [{ name: p1, shows: "[1] 2 1+2 [1+2]" }, { name: p2, shows: "2 2 2+2 [2+2]" }, { name: pr, shows: "y 2" }, { name: p4, shows: "[3] 2+3 [2+3]" }, { name: o, shows: "2 2" }]
    diagnostics: &d [{ level: warning, marks: '<mathInput name="ip" bindValueTo="$pr"/>' }]
steps:
    - { do: typeMath, name: it, value: "10", expect: { showsOf: [{ name: p1, shows: "[1] 9 1+9 [1+9]" }], diagnostics: *d } }
    - { do: typeMath, name: iu, value: "10", expect: { showsOf: [{ name: p2, shows: "2 8 2+8 [2+8]" }, { name: o, shows: "2 2" }], diagnostics: *d } }
    - { do: typeMath, name: ip, value: "10", expect: { showsOf: [{ name: pr, shows: "y 2" }, { name: o, shows: "2 2" }], diagnostics: *d } }
    - { do: typeMath, name: is, value: "10", expect: { showsOf: [{ name: p4, shows: "[8] 2+8 [2+8]" }, { name: o, shows: "2 2" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
    cells:
        ref: "#4353, #3178"
        reason: "an entry back through a math that reads a math input, itself or through another math, changes nothing, and there is no warning at the binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
            - "after step 1 (typeMath): p1 shows"
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
            - "after step 2 (typeMath): p2 shows"
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
            - "after step 4 (typeMath): p4 shows"
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"ip\" bindValueTo=\"$pr\"/>"'
```

```yaml case
name: a drag back through a product with a sequence's entry, or with an entry of a fixed list, changes the other factor
principle: INHERITANCE-2.3
doenetML: |
    <sequence name="s" from="2" to="3"/> <list name="l" type="number" fixed>2 3</list> <math name="r">1</math> <math name="q">1</math>
    <graph><point name="P">($r$s[1]^2, 1)</point><point name="Q">($q$l[1], 1)</point></graph>
expect: { shows: "2, 3 2, 3 1 1 [graph]" }
steps:
    - { do: drag, name: P, to: [8, 1], expect: { shows: "2, 3 2, 3 2 1 [graph]", renders: { P: { coords: [8, 1] } } } }
    - { do: drag, name: Q, to: [8, 1], expect: { shows: "2, 3 2, 3 2 4 [graph]", renders: { Q: { coords: [8, 1] } } } }
```

```yaml case
name: a midpoint drags through a location-fixed point's coordinates, a location-fixed circle's center or a location-fixed line's point as through constants
principle: INHERITANCE-1.2
doenetML: |
    <graph>
      <point name="P" fixLocation>(3,4)</point><circle name="c" center="(3,4)" fixLocation/><line name="l" through="(3,4) (0,0)" fixLocation/>
      <point name="Q1">(5,6)</point><point name="M1">($P.coords+$Q1.coords)/2</point>
      <point name="Q2">(5,6)</point><point name="M2">(($P.x+$Q2.x)/2, ($P.y+$Q2.y)/2)</point>
      <point name="Q3">(5,6)</point><point name="M3">($c.center+$Q3)/2</point>
      <point name="Q4">(5,6)</point><point name="M4">($l.points[1]+$Q4)/2</point>
    </graph>
expect: { renders: { M1: { coords: [4, 5] }, M2: { coords: [4, 5] }, M3: { coords: [4, 5] }, M4: { coords: [4, 5] } } }
steps:
    - { do: drag, name: M1, to: [5, 6], expect: { renders: { M1: { coords: [5, 6] }, Q1: { coords: [7, 8] } } } }
    - { do: drag, name: M2, to: [5, 6], expect: { renders: { M2: { coords: [5, 6] }, Q2: { coords: [7, 8] }, P: { coords: [3, 4] } } } }
    - { do: drag, name: M3, to: [5, 6], expect: { renders: { M3: { coords: [5, 6] }, Q3: { coords: [7, 8] }, c: { center: [3, 4] } } } }
    - { do: drag, name: M4, to: [5, 6], expect: { renders: { M4: { coords: [5, 6] }, Q4: { coords: [7, 8] }, l: { points: [[3, 4], [0, 0]] } } } }
expectedFailures:
    cells:
        ref: "#4449"
        reason: "a circle's center or a line's point read in a point's expression is refused, and the point is an error"
        fails:
            - "after the load: renders M3: it is"
            - "after the load: renders M4: it is"
            - 'after the load: unexpected error cells-unknown-prop at "<point name=\"M3\"'
            - 'after the load: unexpected error cells-unknown-prop at "<point name=\"M4\"'
            - 'after step 1 (drag): unexpected error cells-unknown-prop at "<point name=\"M3\"'
            - 'after step 1 (drag): unexpected error cells-unknown-prop at "<point name=\"M4\"'
            - 'after step 2 (drag): unexpected error cells-unknown-prop at "<point name=\"M3\"'
            - 'after step 2 (drag): unexpected error cells-unknown-prop at "<point name=\"M4\"'
            - "after step 3 (drag): Error"
```

```yaml case
principle: LISTS-2.9
name: an input bound to a math holding a list's items in angle brackets writes each item its coordinate, and past an empty list the value beside it
doenetML: |
    <setup><list name="l" type="math"/><list name="m" type="math">a b</list></setup>
    <p><math name="b">⟨$l, x⟩</math> <mathInput name="bi" bindValueTo="$b"/> <math name="c">⟨$l, $m⟩</math> <mathInput name="ci" bindValueTo="$c"/> $m</p>
expect: { shows: "x [x] \\langle a, b \\rangle [\\langle a, b \\rangle] a, b" }
steps:
    - do: typeMath
      name: bi
      value: "y"
      expect: { shows: "y [y] \\langle a, b \\rangle [\\langle a, b \\rangle] a, b" }
    - do: typeMath
      name: ci
      value: "\\langle c, d \\rangle"
      expect: { shows: "y [y] \\langle c, d \\rangle [\\langle c, d \\rangle] c, d" }
expectedFailures:
    cells:
        ref: "#4706"
        reason: "an empty list beside one value in brackets keeps the brackets, and neither input takes an entry"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
principle: LISTS-2.9
name: an input bound to a math holding a list's items in brackets or braces writes each item its coordinate, and an entry of another count snaps back
doenetML: |
    <setup><list name="l" type="math"/><list name="m" type="math">a b</list></setup>
    <p><math name="b">($l, x)</math> <mathInput name="bi" bindValueTo="$b"/></p>
    <p><math name="c">($l, $m)</math> <mathInput name="ci" bindValueTo="$c"/> $m</p>
    <p><math name="e">{$l}</math> <mathInput name="ei" bindValueTo="$e"/></p>
    <p><math name="w">(<sequence length="0"/>, $l, x)</math> <mathInput name="wi" bindValueTo="$w"/></p>
expect: { shows: "x [x] (a, b) [(a, b)] a, b \\{\\} [\\{\\}] x [x]" }
steps:
    - { do: typeMath, name: bi, value: "y", expect: { shows: "y [y] (a, b) [(a, b)] a, b \\{\\} [\\{\\}] x [x]" } }
    - { do: typeMath, name: ci, value: "(c, d)", expect: { shows: "y [y] (c, d) [(c, d)] c, d \\{\\} [\\{\\}] x [x]" } }
    - { do: typeMath, name: ci, value: "(e, f, g)", expect: { shows: "y [y] (c, d) [(c, d)] c, d \\{\\} [\\{\\}] x [x]" } }
    - { do: typeMath, name: ei, value: "\\{5\\}", expect: { shows: "y [y] (c, d) [(c, d)] c, d \\{\\} [\\{\\}] x [x]" } }
    - { do: typeMath, name: wi, value: "y", expect: { shows: "y [y] (c, d) [(c, d)] c, d \\{\\} [\\{\\}] y [y]" } }
expectedFailures:
    cells:
        ref: "#4706"
        reason: "an empty list beside one value in brackets keeps the brackets, and no input takes an entry"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
```

```yaml case
principle: LISTS-2.9
name: an input bound to a math holding two lists' items in brackets writes each list its own items, and an entry of another count snaps back
doenetML: |
    <setup><list name="l" type="math">p</list><list name="m" type="math">a b</list></setup>
    <p><math name="c">($l, $m)</math> <mathInput name="ci" bindValueTo="$c"/> $l|$m</p>
expect: { shows: "(p, a, b) [(p, a, b)] p|a, b" }
steps:
    - { do: typeMath, name: ci, value: "(q, c, d)", expect: { shows: "(q, c, d) [(q, c, d)] q|c, d" } }
    - { do: typeMath, name: ci, value: "(r, s)", expect: { shows: "(q, c, d) [(q, c, d)] q|c, d" } }
expectedFailures:
    cells:
        ref: "#4706"
        reason: "the input takes no entry"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
principle: LISTS-2.9
name: what is typed beside a sequence's items in brackets stays as the sequence's length changes, and through a reload
doenetML: |
    <mathInput name="n" prefill="2"/>
    <sequence name="l" length="$n" hide/>
    <p><math name="written">(<sequence length="$n"/>, x)</math> <mathInput name="wi" bindValueTo="$written"/></p>
    <p><math name="referenced">($l, x)</math> <mathInput name="ri" bindValueTo="$referenced"/></p>
expect: { shows: "[2] (1, 2, x) [(1, 2, x)] (1, 2, x) [(1, 2, x)]" }
steps:
    - { do: typeMath, name: wi, value: "(1, 2, y)", expect: { shows: "[2] (1, 2, y) [(1, 2, y)] (1, 2, x) [(1, 2, x)]" } }
    - { do: typeMath, name: ri, value: "(1, 2, y)", expect: { shows: "[2] (1, 2, y) [(1, 2, y)] (1, 2, y) [(1, 2, y)]" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] (1, 2, 3, y) [(1, 2, 3, y)] (1, 2, 3, y) [(1, 2, 3, y)]" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] y [y] y [y]" } }
    - { do: typeMath, name: wi, value: "z", expect: { shows: "[0] z [z] y [y]" } }
    - { do: typeMath, name: ri, value: "z", expect: { shows: "[0] z [z] z [z]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] (1, z) [(1, z)] (1, z) [(1, z)]" } }
    - { do: reload, expect: { shows: "[1] (1, z) [(1, z)] (1, z) [(1, z)]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] (1, 2, z) [(1, 2, z)] (1, 2, z) [(1, 2, z)]" } }
expectedFailures:
    cells:
        ref: "#4706"
        reason: "a sequence in a math's brackets, written or referenced, is refused: an error box"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (typeMath): shows"
            - "after step 8 (reload): shows"
            - "after step 9 (typeMath): shows"
            - 'unexpected error cells-no-default-prop at "<math name=\"written\"'
            - 'unexpected error cells-no-default-prop at "<math name=\"referenced\"'
```

### INTERACTION-2.2: what doesn't run backward snaps back

**Rule.** A formula that isn't one changeable value through `+ − × ÷` by constants (`$n^2`,
`$a+$b`) takes no change: the input snaps back, or the drag leaves the coordinate as it was. A
binding to one of these is a warning (INTERACTION-1.1).
- **A `<boolean>` runs backward when, with its constants filled in, it reduces to `$b` or `not $b`**
  for one changeable value `$b`. That is `not $b`; `xor`, `iff`, `=` and `!=` with a constant; and
  `and`, `or` and `implies` only with a constant that leaves `$b` or `not $b` (`$b and true`,
  `$b or false`, `true implies $b`, `$b implies false`). The same holds for the tags (`<not>`,
  `<xor>`, …). Two changeable values (`$a xor $b`), or a comparison of numbers (`$x > 3`), never run
  backward.
- **A `<text>` runs backward only when it is one value as written:** `<text>Hello $t</text>` takes
  no change.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><number name="m">$n^2</number><mathInput name="mi">$m</mathInput>` | shows `3 9 [9]`, a warning at the `<mathInput>` quoting `$m`. Type `16` in `mi`: `3 9 [9]` |
| `<number name="a">1</number><number name="b">2</number><number name="m">$a+$b</number><mathInput name="mi">$m</mathInput>` | shows `1 2 3 [3]`, a warning at the `<mathInput>`. Type `10` in `mi`: `1 2 3 [3]` |
| `<text name="t">world</text><text name="h">Hello $t</text><textInput name="ti">$h</textInput>` | a warning at the `<textInput>`. Type `Hi` in `ti`: `world Hello world [Hello world]` |
| `<boolean name="b">false</boolean><boolean name="nb">not $b</boolean><booleanInput name="bi">$nb</booleanInput>` | shows `false true [true]`, no diagnostic. Uncheck `bi`: `true false [false]` |
| `<boolean name="b">false</boolean><boolean name="x">$b xor true</boolean><booleanInput name="bi">$x</booleanInput>` | shows `false true [true]`, no diagnostic. Uncheck `bi`: `true false [false]` |
| `<boolean name="a">false</boolean><boolean name="b">false</boolean><boolean name="x">$a xor $b</boolean><booleanInput name="bi">$x</booleanInput>` | shows `false false false [false]`, a warning at the `<booleanInput>` quoting `$x`. Check `bi`: `false false false [false]` |
| `<math name="n">3</math><math name="t" simplify>$n(3,4)</math><mathInput name="mi" bindValueTo="$t"/>` | shows `3 (9, 12) [(9, 12)]`. Type `(6,8)` in `mi`: the same |
| `<math name="u">1</math><math name="c" fixed>-2</math><graph><point name="P" x="$u+$c" y="0"/></graph>` | shows `1 -2 [graph]`, `P` at (-1, 0). Drag `P` to (5, 0): `7 -2 [graph]`, `P` at (5, 0): `c` is fixed, so `u` is the one changeable value |

**Exceptions.** A tuple writes the coordinates that run backward: INTERACTION-1.3.

**Why.** A change that could land in more than one way (`$a+$b`, `$a xor $b`), or in none, would
guess; snapping back shows the reader the value didn't change. A boolean that reduces to `$b` or
`not $b` is one value through a step that can be undone exactly, as `$n+1` is.

**Related.** INTERACTION-1.1, INTERACTION-1.3, ATTRIBUTES-2.3.

**Status.** Known violations: #3178 (no warning at the binding), #3208 (a boolean that reduces to
`$b` or `not $b` doesn't run backward).

**Cases.**

```yaml case
name: "a square doesn't run backward: a warning, and typing snaps back"
doenetML: <number name="n">3</number><number name="m">$n^2</number><mathInput name="mi">$m</mathInput><mathInput name="free"/>
expect:
    shows: "3 9 [9] []"
    diagnostics:
        - level: warning
          marks: <mathInput name="mi">$m</mathInput>
          quotes: [$m]
steps:
    - do: typeMath
      name: mi
      value: "16"
      expect:
          shows: "3 9 [9] []"
          diagnostics:
              - level: warning
                marks: <mathInput name="mi">$m</mathInput>
                quotes: [$m]
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi">$m</mathInput>', quotes: ["$m"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$m</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$m</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$m</mathInput>"'
```

```yaml case
name: a sum of two changeable values doesn't run backward
doenetML: <number name="a">1</number><number name="b">2</number><number name="m">$a+$b</number><mathInput name="mi">$m</mathInput><mathInput name="free"/>
expect:
    shows: "1 2 3 [3] []"
    diagnostics:
        - level: warning
          marks: <mathInput name="mi">$m</mathInput>
          quotes: [$m]
steps:
    - do: typeMath
      name: mi
      value: "10"
      expect:
          shows: "1 2 3 [3] []"
          diagnostics:
              - level: warning
                marks: <mathInput name="mi">$m</mathInput>
                quotes: [$m]
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi">$m</mathInput>', quotes: ["$m"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$m</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$m</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$m</mathInput>"'
    cells:
        ref: "#3178"
        reason: "no warning, and typing writes a: a becomes 8"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$m</mathInput>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$m</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$m</mathInput>"'
```

```yaml case
name: a text of several pieces doesn't run backward
doenetML: <text name="t">world</text><text name="h">Hello $t</text><textInput name="ti">$h</textInput><textInput name="free"/>
expect:
    shows: "world Hello world [Hello world] []"
    diagnostics:
        - level: warning
          marks: <textInput name="ti">$h</textInput>
          quotes: [$h]
steps:
    - do: typeText
      name: ti
      value: Hi
      expect:
          shows: "world Hello world [Hello world] []"
          diagnostics:
              - level: warning
                marks: <textInput name="ti">$h</textInput>
                quotes: [$h]
    - do: typeText
      name: free
      value: a
      expect:
          showsOf:
              - { name: free, shows: "[a]" }
          diagnostics:
              - { level: warning, marks: '<textInput name="ti">$h</textInput>', quotes: ["$h"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<textInput name=\"ti\">$h</textInput>"'
            - 'after step 1 (typeText): no warning at "<textInput name=\"ti\">$h</textInput>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"ti\">$h</textInput>"'
    cells:
        ref: "#3178"
        reason: "no warning: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<textInput name=\"ti\">$h</textInput>"'
            - 'after step 1 (typeText): no warning at "<textInput name=\"ti\">$h</textInput>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"ti\">$h</textInput>"'
```

```yaml case
name: a boolean's not runs backward
doenetML: <boolean name="b">false</boolean><boolean name="nb">not $b</boolean><booleanInput name="bi">$nb</booleanInput>
expect: { shows: "false true [true]" }
steps:
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "true false [false]" }
expectedFailures:
    js:
        ref: "#3208"
        reason: "not doesn't run backward: the input snaps back"
        fails:
            - "after step 1 (setBoolean): shows"
```

```yaml case
name: a boolean xor a constant runs backward
doenetML: <boolean name="b">false</boolean><boolean name="x">$b xor true</boolean><booleanInput name="bi">$x</booleanInput>
expect: { shows: "false true [true]" }
steps:
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "true false [false]" }
expectedFailures:
    js:
        ref: "#3211, #3208"
        reason: "xor in an expression isn't read as an operator (#3211): x is false, and the input snaps back"
        fails:
            - "after the load: shows"
            - "after step 1 (setBoolean): shows"
```

```yaml case
name: "two changeable booleans under xor don't run backward: a warning, and the input snaps back"
doenetML: <boolean name="a">false</boolean><boolean name="b">false</boolean><boolean name="x">$a xor $b</boolean><booleanInput name="bi">$x</booleanInput><booleanInput name="free"/>
expect:
    shows: "false false false [false] [false]"
    diagnostics:
        - level: warning
          marks: <booleanInput name="bi">$x</booleanInput>
          quotes: [$x]
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          shows: "false false false [false] [false]"
          diagnostics:
              - level: warning
                marks: <booleanInput name="bi">$x</booleanInput>
                quotes: [$x]
    - do: setBoolean
      name: free
      value: true
      expect:
          showsOf:
              - { name: free, shows: "[true]" }
          diagnostics:
              - { level: warning, marks: '<booleanInput name="bi">$x</booleanInput>', quotes: ["$x"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<booleanInput name=\"bi\">$x</booleanInput>"'
            - 'after step 1 (setBoolean): no warning at "<booleanInput name=\"bi\">$x</booleanInput>"'
            - 'after step 2 (setBoolean): no warning at "<booleanInput name=\"bi\">$x</booleanInput>"'
```

```yaml case
name: a point coordinate that is a formula of the other coordinate keeps it, and follows it
doenetML: <graph><point name="P">($y^2/10, <math name="y">1</math>)</point></graph>
expect:
    references:
        - { ref: $P.x, value: 0.1 }
steps:
    - do: drag
      name: P
      to: [-9, 6]
      expect:
          references:
              - { ref: $P.x, value: 3.6 }
              - { ref: $P.y, value: 6 }
```

```yaml case
name: a drag of a point written from inputs moves only the coordinates that run backward
doenetML: |
    <mathInput name="x" prefill="3"/><mathInput name="y" prefill="2"/>
    <mathInput name="a" prefill="-3"/><mathInput name="b" prefill="2"/>
    <graph><point name="P">($x^2,$y)</point><point name="Q">($a$b, -7)</point></graph>
expect:
    shows: "[3] [2] [-3] [2] [graph]"
    renders:
        P: { coords: [9, 2] }
        Q: { coords: [-6, -7] }
steps:
    - do: drag
      name: P
      to: [5, 6]
      expect:
          shows: "[3] [6] [-3] [2] [graph]"
          renders:
              P: { coords: [9, 6] }
    - do: drag
      name: Q
      to: [5, 6]
      expect:
          shows: "[3] [6] [-3] [2] [graph]"
          renders:
              Q: { coords: [-6, 6] }
expectedFailures:
    cells:
        ref: "#3608"
        reason: "the product of two inputs is written: a becomes 2.5"
        fails:
            - "after step 2 (drag): shows"
            - "after step 2 (drag): renders Q: coords"
```

```yaml case
name: a number times a tuple snaps back; a number times a number runs backward
doenetML: |
    <math name="n">3</math>
    <math name="t" simplify>$n(3,4)</math>
    <mathInput name="i" bindValueTo="$t"/>
    <math name="n2">3</math>
    <math name="t2" simplify>$n2*4</math>
    <mathInput name="i2" bindValueTo="$t2"/>
expect: { shows: "3 ( 9, 12 ) [( 9, 12 )] 3 12 [12]" }
steps:
    - do: typeMath
      name: i
      value: "(6,8)"
      expect: { shows: "3 ( 9, 12 ) [( 9, 12 )] 3 12 [12]" }
    - do: typeMath
      name: i2
      value: "8"
      expect: { shows: "3 ( 9, 12 ) [( 9, 12 )] 2 8 [8]" }
```

```yaml case
name: a sum of one changeable value and a fixed one runs backward to the changeable one
doenetML: <math name="u">1</math><math name="c" fixed>-2</math><graph><point name="P" x="$u+$c" y="0"/></graph>
expect:
    shows: "1 -2 [graph]"
    references:
        - { ref: $P.x, value: -1 }
steps:
    - do: drag
      name: P
      to: [5, 0]
      expect:
          shows: "7 -2 [graph]"
          references:
              - { ref: $P.x, value: 5 }
```

```yaml case
name: "a comparison of numbers doesn't run backward: a warning, and the input snaps back"
doenetML: <mathInput name="n" prefill="5"/><boolean name="c">$n > 3</boolean><booleanInput name="ci">$c</booleanInput><booleanInput name="free"/>
expect:
    shows: "[5] true [true] [false]"
    diagnostics:
        - level: warning
          marks: <booleanInput name="ci">$c</booleanInput>
          quotes: [$c]
steps:
    - do: setBoolean
      name: ci
      value: false
      expect:
          shows: "[5] true [true] [false]"
          diagnostics:
              - level: warning
                marks: <booleanInput name="ci">$c</booleanInput>
                quotes: [$c]
    - do: setBoolean
      name: free
      value: true
      expect:
          showsOf:
              - { name: free, shows: "[true]" }
          diagnostics:
              - { level: warning, marks: '<booleanInput name="ci">$c</booleanInput>', quotes: ["$c"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the input snaps back silently"
        fails:
            - 'no warning at "<booleanInput name=\"ci\">$c</booleanInput>"'
```

```yaml case
name: the max or min of several values takes no change, with a warning at the binding
doenetML: |
    <number name="a">3</number><number name="b">4</number><max name="x">$a 2</max><min name="y">$b 9</min><mathInput name="mi">$x</mathInput><mathInput name="ni">$y</mathInput>
    <p><max name="u"><number>3</number><number>6</number></max> <max name="v"><math fixed>3</math><math fixed>6</math></max></p><mathInput name="mu" bindValueTo="$u"/><mathInput name="mv" bindValueTo="$v"/><mathInput name="free" prefill="1"/>
expect:
    shows: "3 4 3 4 [3] [4]6 6[6][6][1]"
    diagnostics: &d [{ level: warning, marks: <mathInput name="mi">$x</mathInput>, quotes: [$x] }, { level: warning, marks: <mathInput name="ni">$y</mathInput>, quotes: [$y] }, { level: warning, marks: <mathInput name="mu" bindValueTo="$u"/> }, { level: warning, marks: <mathInput name="mv" bindValueTo="$v"/> }]
steps:
    - { do: typeMath, name: mi, value: "7", expect: { shows: "3 4 3 4 [3] [4]6 6[6][6][1]", diagnostics: *d } }
    - { do: typeMath, name: ni, value: "1", expect: { shows: "3 4 3 4 [3] [4]6 6[6][6][1]", diagnostics: *d } }
    - { do: typeMath, name: mu, value: "9", expect: { shows: "3 4 3 4 [3] [4]6 6[6][6][1]", diagnostics: *d } }
    - { do: typeMath, name: mu, value: "x", expect: { shows: "3 4 3 4 [3] [4]6 6[6][6][1]", diagnostics: *d } }
    - { do: typeMath, name: mv, value: "9", expect: { shows: "3 4 3 4 [3] [4]6 6[6][6][1]", diagnostics: *d } }
    - { do: typeMath, name: free, value: "2", expect: { shows: "3 4 3 4 [3] [4]6 6[6][6][2]", diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding: the inputs snap back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after the load: no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after the load: no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after the load: no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
    cells:
        ref: "#3178"
        reason: "no warning at the binding: the inputs snap back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after the load: no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after the load: no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after the load: no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"mi\">$x</mathInput>" quoting ["$x"]'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"ni\">$y</mathInput>" quoting ["$y"]'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"mu\" bindValueTo=\"$u\"/>"'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
```

```yaml case
principle: INTERACTION-1.3
name: a max of a changeable value and a fixed one takes no change, with a warning at the binding
doenetML: |
    <p><max name="x"><number>3</number><number fixed>6</number></max> <max name="y"><number fixed>3</number><number>6</number></max> <max name="z"><math fixed>3</math><math>6</math></max></p><mathInput name="mx" bindValueTo="$x"/><mathInput name="my" bindValueTo="$y"/><mathInput name="mz" bindValueTo="$z"/><mathInput name="free" prefill="1"/>
expect:
    shows: "6 6 6[6][6][6][1]"
    diagnostics: &d
        - { level: warning, marks: <mathInput name="mx" bindValueTo="$x"/> }
        - { level: warning, marks: <mathInput name="my" bindValueTo="$y"/> }
        - { level: warning, marks: <mathInput name="mz" bindValueTo="$z"/> }
steps:
    - { do: typeMath, name: mx, value: "9", expect: { shows: "6 6 6[6][6][6][1]", diagnostics: *d } }
    - { do: typeMath, name: my, value: "2", expect: { shows: "6 6 6[6][6][6][1]", diagnostics: *d } }
    - { do: typeMath, name: mz, value: "9", expect: { shows: "6 6 6[6][6][6][1]", diagnostics: *d } }
    - { do: typeMath, name: mz, value: "x", expect: { shows: "6 6 6[6][6][6][1]", diagnostics: *d } }
    - { do: typeMath, name: free, value: "2", expect: { shows: "6 6 6[6][6][6][2]", diagnostics: *d } }
expectedFailures:
    js:
        ref: "#4667, #3178"
        reason: "the entry is passed to the changeable value, and no warning"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after the load: no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after the load: no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - "after step 5 (typeMath): shows"
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
    cells:
        ref: "#3178"
        reason: "no warning at the binding: the inputs snap back silently"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after the load: no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after the load: no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$x\"/>"'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$y\"/>"'
            - 'after step 5 (typeMath): no warning at "<mathInput name=\"mz\" bindValueTo=\"$z\"/>"'
```

### INTERACTION-2.4: when one change writes one value twice, the first write wins

**Rule.** When one drag or one entry writes the same value through two paths (a point `($a,$a)`, a
square whose width and height are one value), the first write wins: for a point, its first
coordinate's. The value takes it, during a drag and on release alike, and every place that reads it
follows.

**Examples.**
| Written | Result |
|---|---|
| `<number name="a">1</number><graph><point name="P">($a,$a)</point></graph>` | drag `P` to (3, 5): `3 [graph]` |
| `<number name="a">1</number><math name="m">($a,$a)</math><mathInput name="mi">$m</mathInput>` | type `(3,5)` in `mi`: `3 (3,3) [(3,3)]` |

**Exceptions.** A whole object whose points' writes disagree: INTERACTION-1.4.

**Related.** INTERACTION-1.3, INTERACTION-1.4.

**Status.** Holds.

**Cases.**

```yaml case
name: "a drag writing one value twice: the first write wins"
doenetML: <number name="a">1</number><graph><point name="P">($a,$a)</point></graph>
expect: { shows: "1 [graph]" }
steps:
    - do: drag
      name: P
      to: [3, 5]
      expect: { shows: "3 [graph]" }
```

```yaml case
name: "a typed edit writing one value twice: the first write wins"
doenetML: <number name="a">1</number><math name="m">($a,$a)</math><mathInput name="mi">$m</mathInput>
expect: { shows: "1 (1,1) [(1,1)]" }
steps:
    - do: typeMath
      name: mi
      value: (3,5)
      expect: { shows: "3 (3,3) [(3,3)]" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a warning that the request reaches a twice, and the edit is refused"
        fails:
            - 'after the load: unexpected warning cells-request-reaches-its-source-twice at "<mathInput name=\"mi\">$m</mathInput>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at "<mathInput name=\"mi\">$m</mathInput>"'
```

### INTERACTION-1.4: dragging a whole object moves it rigidly, or not at all

**Rule.** Dragging a whole circle, line, segment, vector or polygon moves it without deforming it,
when it can. If a point of it can't move (it is `fixed`, or isn't a number), the whole object stays where
it was.
- **When its points' writes disagree, it moves and deforms.** An object whose points read one value
  in different ways (`<lineSegment endpoints="($x, 1) (2$x, 3)"/>`) takes what the writes give
  (INTERACTION-2.4), rather than staying put.
- **`rigid` keeps its shape.** A `<polyline>`, `<polygon>` or tag built on them that is `rigid` or
  has `preserveSimilarity` ends a drag only in a move its attributes allow: a translation with
  `allowTranslation`, a turn about the chosen center with `allowRotation`, a uniform scale with
  `allowDilation` down to `minShrink`, never a flip (only the reflect action flips). A `<rectangle>`
  stays upright. When constraints would end the drag otherwise, it snaps to the nearest allowed
  move every constrained vertex accepts, else the drag is refused and its vertices stay as written.
  Such a drag is tentative: its `triggerWhen` actions wait until it is kept, and a refused drag
  sets none off.
- **A shape's attributes govern its own drags.** Dragging a point that a `rigid` polygon's vertices
  reference moves the point, and so the polygon deforms; the polygon is then a new rigid polygon,
  as editing its `vertices` would make one.
- **A drag never leaves a value that isn't a number**, whoever calls it: a move that would is
  refused.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="A">(1,2)</point><point name="B">(3,4)</point><line name="l" through="$A $B"/></graph><p>$A $B</p>` | drag `l` to (2, 2) (4, 4): `[graph] (2,2) (4,4)` |
| `<graph><point name="A">(1,2)</point><point name="B" fixed>(3,4)</point><line name="l" through="$A $B"/></graph><p>$A $B</p>` | drag `l` to (2, 2) (4, 4): `[graph] (1,2) (3,4)` |
| `<number name="x">1</number><graph><lineSegment name="s" endpoints="($x,1) (2$x,3)"/></graph>` | drag `s` to (2, 1) (3, 3): `2 [graph]` |
| `<number name="x">1</number><graph><polygon name="pg" rigid vertices="($x,0) (2$x,0) (0,1)"/></graph>` | drag `pg` to (2, 0) (3, 0) (1, 1): `1 [graph]` |
| `<graph><point name="A" fixed>(x,0)</point><point name="B">(1,1)</point><lineSegment name="s" endpoints="$A $B"/></graph><p>$B</p>` | drag `s` to (1, 0) (2, 1): `[graph] (1,1)` |

**Exceptions.** What blocks a drag: INTERACTION-1.5.

**Why.** Some uses want an object to follow its constraints and deform; an author who wants it
whole writes `rigid`. The core keeps its own state valid rather than trusting its callers: a point
can stop being a number partway through a drag, and a test or another renderer can call the action
directly.

**Related.** INTERACTION-2.4, INTERACTION-1.5, INHERITANCE-1.3.

**Status.** Known violations: #2832 (writes that disagree within one point).

**Cases.**

```yaml case
name: a whole line moves rigidly
doenetML: <graph><point name="A">(1,2)</point><point name="B">(3,4)</point><line name="l" through="$A $B"/></graph><p>$A $B</p>
expect: { shows: "[graph] (1,2) (3,4)" }
steps:
    - do: drag
      name: l
      to: [[2, 2], [4, 4]]
      expect: { shows: "[graph] (2,2) (4,4)" }
```

```yaml case
name: a whole line with a fixed point doesn't move
doenetML: <graph><point name="A">(1,2)</point><point name="B" fixed>(3,4)</point><line name="l" through="$A $B"/></graph><p>$A $B</p><graph><point name="free">(0,0)</point></graph>
expect: { shows: "[graph] (1,2) (3,4) [graph]" }
steps:
    - do: drag
      name: l
      to: [[2, 2], [4, 4]]
      expect: { shows: "[graph] (1,2) (3,4) [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: a segment whose ends' writes disagree moves and deforms
doenetML: <number name="x">1</number><graph><lineSegment name="s" endpoints="($x,1) (2$x,3)"/></graph>
expect: { shows: "1 [graph]" }
steps:
    - do: drag
      name: s
      to: [[2, 1], [3, 3]]
      expect: { shows: "2 [graph]" }
```

```yaml case
name: a rigid polygon whose vertices' writes disagree doesn't move
doenetML: <number name="x">1</number><graph><polygon name="pg" rigid vertices="($x,0) (2$x,0) (0,1)"/></graph><graph><point name="free">(0,0)</point></graph>
expect: { shows: "1 [graph] [graph]" }
steps:
    - do: drag
      name: pg
      to: [[2, 0], [3, 0], [1, 1]]
      expect: { shows: "1 [graph] [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: a drag never leaves a value that isn't a number
doenetML: <graph><point name="A" fixed>(x,0)</point><point name="B">(1,1)</point><lineSegment name="s" endpoints="$A $B"/></graph><p>$B</p><graph><point name="free">(0,0)</point></graph>
expect: { shows: "[graph] (1,1) [graph]" }
steps:
    - do: drag
      name: s
      to: [[1, 0], [2, 1]]
      expect: { shows: "[graph] (1,1) [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: a whole vector with a fixed end doesn't move
doenetML: |
    <graph>
      <point name="A" fixed>(1,2)</point>
      <point name="B">(3,4)</point>
      <vector name="v" tail="$A" head="$B"/>
      <vector name="w" tail="(1,2)" head="$B"/>
    </graph>
expect:
    renders:
        v: { tail: [1, 2], head: [3, 4] }
steps:
    - do: drag
      name: v
      part: whole
      to: [[2, 2], [4, 4]]
      expect:
          renders:
              A: { coords: [1, 2] }
              B: { coords: [3, 4] }
              v: { tail: [1, 2], head: [3, 4] }
    - do: drag
      name: w
      part: whole
      to: [[2, 2], [4, 4]]
      expect:
          renders:
              B: { coords: [4, 4] }
              w: { tail: [2, 2], head: [4, 4] }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "a whole drag writes the head where the tail, written from a fixed point, is refused, so the vector deforms"
        fails:
            - "after step 1 (drag): renders B: coords is"
            - "after step 1 (drag): renders v: head is"
```

```yaml case
name: a polygon with a vertex from a fixed point keeps that vertex, and doesn't move whole
doenetML: |
    <graph>
      <point name="A" fixed>(1,2)</point>
      <polygon name="pg" vertices="$A (3,4) (-5,6)"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[1, 2], [3, 4], [-5, 6]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [0, 0]
      expect:
          renders:
              pg: { vertices: [[1, 2], [3, 4], [-5, 6]] }
    - do: drag
      name: pg
      to: [[2, 3], [4, 5], [-4, 7]]
      expect:
          renders:
              pg: { vertices: [[1, 2], [3, 4], [-5, 6]] }
    - do: drag
      name: pg
      part: 2
      to: [5, 5]
      expect:
          renders:
              pg: { vertices: [[1, 2], [5, 5], [-5, 6]] }
```

```yaml case
name: a polygon with two vertices from fixed points isn't moved whole through its extend, where a third of the drop isn't exact
doenetML: |
    <graph name="g1">
      <point name="A" fixed>(1,2)</point>
      <point name="B">(-1,-1)</point>
      <point name="C" fixed>(5,2)</point>
      <polygon name="pg" vertices="$A 3$B $C"/>
    </graph>
    <graph name="g2"><polygon name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g2.pg: { vertices: [[1, 2], [-3, -3], [5, 2]] }
        g3.pg: { vertices: [[1, 2], [-3, -3], [5, 2]] }
steps:
    - do: drag
      name: g2.pg
      to: [[4.3882352941176475, 2.2196073644301473], [0.38823529411764707, -2.7803926355698527], [8.388235294117647, 2.2196073644301473]]
      expect:
          renders:
              g1.pg: { vertices: [[1, 2], [-3, -3], [5, 2]] }
              g2.pg: { vertices: [[1, 2], [-3, -3], [5, 2]] }
              g3.pg: { vertices: [[1, 2], [-3, -3], [5, 2]] }
    - do: drag
      name: g2.pg
      part: 2
      to: [3, 6]
      expect:
          renders:
              g1.B: { coords: [1, 2] }
              g1.pg: { vertices: [[1, 2], [3, 6], [5, 2]] }
```

```yaml case
name: a polygon or a polyline with a vertex that isn't a number doesn't move whole
doenetML: |
    <graph>
      <polygon name="pg" vertices="(a,0) (2,0) (0,2)"/>
      <polyline name="c" vertices="(a,0) (2,0) (0,2)"/>
    </graph>
expect:
    references:
        - { ref: "$pg.vertices[2][1]", value: 2 }
        - { ref: "$pg.vertices[3][2]", value: 2 }
steps:
    - do: drag
      name: pg
      to: [[1, 1], [3, 1], [1, 3]]
      expect:
          references:
              - { ref: "$pg.vertices[2][1]", value: 2 }
              - { ref: "$pg.vertices[3][2]", value: 2 }
    - do: drag
      name: c
      to: [[1, 1], [3, 1], [1, 3]]
      expect:
          references:
              - { ref: "$c.vertices[2][1]", value: 2 }
    - do: drag
      name: pg
      part: 2
      to: [4, 4]
      expect:
          references:
              - { ref: "$pg.vertices[2][1]", value: 4 }
              - { ref: "$pg.vertices[3][2]", value: 2 }
expectedFailures:
    cells:
        ref: "#4062"
        reason: "a whole drag moves the vertices that are numbers"
        fails:
            - "after step 1 (drag): $pg.vertices[2][1] is"
            - "after step 1 (drag): $pg.vertices[3][2] is"
            - "after step 2 (drag): $c.vertices[2][1] is"
            - "after step 3 (drag): $pg.vertices[3][2] is"
```

```yaml case
name: a line segment with an endpoint that isn't a number doesn't move whole
doenetML: <graph><lineSegment name="s" endpoints="(a,0) (2,0)"/></graph>
expect:
    references:
        - { ref: "$s.endpoints[2]", value: "(2,0)" }
steps:
    - do: drag
      name: s
      to: [[1, 1], [3, 1]]
      expect:
          references:
              - { ref: "$s.endpoints[1][2]", value: 0 }
              - { ref: "$s.endpoints[2]", value: "(2,0)" }
    - do: drag
      name: s
      part: 2
      to: [4, 4]
      expect:
          references:
              - { ref: "$s.endpoints[2]", value: "(4,4)" }
expectedFailures:
    cells:
        ref: "#4062"
        reason: "a whole drag moves the segment, the coordinates that are numbers"
        fails:
            - "after step 1 (drag): $s.endpoints[1][2] is"
            - "after step 1 (drag): $s.endpoints[2] is"
```

```yaml case
name: a circle through a fixed point isn't moved by a drag of its center
doenetML: |
    <graph>
      <point name="A" fixed>(-2,0)</point>
      <point name="B">(2,0)</point>
      <circle name="c" through="$A $B"/>
      <circle name="free" radius="1"/>
    </graph>
expect:
    renders:
        c: { center: [0, 0], radius: 2 }
steps:
    - do: drag
      name: c
      to: [2, 2]
      expect:
          renders:
              c: { center: [0, 0], radius: 2 }
              A: { coords: [-2, 0] }
              B: { coords: [2, 0] }
    - do: drag
      name: free
      to: [2, 2]
      expect:
          renders:
              free: { center: [2, 2] }
```

### INTERACTION-2.3: a value that snaps runs backward by writing the value it shows

**Rule.** An operator that snaps its value (`<round>`, `<floor>`, `<ceil>`, `<clampNumber>`,
`<wrapNumberPeriodic>`, `<abs>`, a slider's `step`) runs backward by writing to its source the
value it shows: what was entered, snapped. A slider does this whether it is dragged or its value is
written by another input bound to the same value. An author who wants the raw entry reads it from
the input.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><round name="r">$n</round><mathInput name="mi">$r</mathInput>` | type `3.7` in `mi`: `4 4 [4]` |
| `<number name="n">1</number><floor name="f">$n</floor><mathInput name="mi">$f</mathInput>` | type `3.7` in `mi`: `3 3 [3]` |
| `<number name="n">1</number><ceil name="c">$n</ceil><mathInput name="mi">$c</mathInput>` | type `3.2` in `mi`: `4 4 [4]` |
| `<number name="n">3</number><clampNumber name="c" lowerValue="0" upperValue="5">$n</clampNumber><mathInput name="mi">$c</mathInput>` | type `8` in `mi`: `5 5 [5]` |
| `<number name="n">-9</number><abs name="a">$n</abs><mathInput name="mi">$a</mathInput>` | shows `-9 9 [9]`. Type `7` in `mi`: `7 7 [7]`, the sign not kept |
| `<number name="n">3</number><slider name="s" from="0" to="10" step="1" bindValueTo="$n"/><mathInput name="mi">$n</mathInput>` | type `3.7` in `mi`: `4 [4]` |

**Why.** Applied twice, each of these operators gives what it gave once, so the value it shows is
a source value that gives exactly what is shown: nothing is guessed, unlike `$a+$b`
(INTERACTION-2.2).

**Related.** INTERACTION-1.3, INTERACTION-2.2.

**Status.** Known violations: #3220 (the JavaScript core writes the value typed through `<round>`,
`<floor>` and `<ceil>`, and both cores keep a value another input writes to a slider's value
unsnapped).

**Cases.**

```yaml case
name: an input bound to a round writes the rounded value back
doenetML: <number name="n">3</number><round name="r">$n</round><mathInput name="mi">$r</mathInput>
expect: { shows: "3 3 [3]" }
steps:
    - do: typeMath
      name: mi
      value: "3.7"
      expect: { shows: "4 4 [4]" }
expectedFailures:
    js:
        ref: "#3220"
        reason: "the value typed is written to n, not the rounded value"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: an input bound to a floor writes the floor back
doenetML: <number name="n">1</number><floor name="f">$n</floor><mathInput name="mi">$f</mathInput>
expect: { shows: "1 1 [1]" }
steps:
    - do: typeMath
      name: mi
      value: "3.7"
      expect: { shows: "3 3 [3]" }
expectedFailures:
    js:
        ref: "#3220"
        reason: "the value typed is written to n, not the floor"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: an input bound to a ceil writes the ceiling back
doenetML: <number name="n">1</number><ceil name="c">$n</ceil><mathInput name="mi">$c</mathInput>
expect: { shows: "1 1 [1]" }
steps:
    - do: typeMath
      name: mi
      value: "3.2"
      expect: { shows: "4 4 [4]" }
expectedFailures:
    js:
        ref: "#3220"
        reason: "the value typed is written to n, not the ceil"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: an input bound to a clampNumber writes the clamped value back
doenetML: <number name="n">3</number><clampNumber name="c" lowerValue="0" upperValue="5">$n</clampNumber><mathInput name="mi">$c</mathInput>
expect: { shows: "3 3 [3]" }
steps:
    - do: typeMath
      name: mi
      value: "8"
      expect: { shows: "5 5 [5]" }
```

```yaml case
name: an input bound to an abs writes the value it shows back, sign not kept
doenetML: <number name="n">-9</number><abs name="a">$n</abs><mathInput name="mi">$a</mathInput>
expect: { shows: "-9 9 [9]" }
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect: { shows: "7 7 [7]" }
```

```yaml case
name: a slider with a step snaps a value another input writes
doenetML: <number name="n">3</number><slider name="s" from="0" to="10" step="1" bindValueTo="$n"/><mathInput name="mi">$n</mathInput>
expect: { shows: "3 [3]" }
steps:
    - do: typeMath
      name: mi
      value: "3.7"
      expect: { shows: "4 [4]" }
expectedFailures:
    js:
        ref: "#3220"
        reason: "n takes 3.7 and keeps it; the slider snaps only what it shows"
        fails:
            - "after step 1 (typeMath): shows"
    cells:
        ref: "#3220"
        reason: "n takes 3.7 and keeps it; the slider snaps only what it shows"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
principle: INTERACTION-1.2
name: a drag back through a floor, a ceil, a round and an abs, in a graph and in its extend, writes the snapped values, 0 for an abs asked for a negative value
doenetML: |
    <graph name="g"><point name="A" layer="1">(6.1,7.6)</point><point name="B">(<floor>$A.x</floor>, <ceil>$A.y</ceil>)</point><point name="C">(<abs>$B.y</abs>, <round>$A.x</round>)</point></graph><graph extend="$g" name="g2"/><p>$A $B $C</p><p>$g2.A $g2.B $g2.C</p>
expect: { shows: "[graph: point, point, point][graph: point, point, point]( 6.1, 7.6 ) ( 6, 8 ) ( 8, 6 ) ( 6.1, 7.6 ) ( 6, 8 ) ( 8, 6 )" }
steps:
    - do: drag
      name: A
      to: [-5.1, 0.3]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( -5.1, 0.3 ) ( -6, 1 ) ( 1, -5 ) ( -5.1, 0.3 ) ( -6, 1 ) ( 1, -5 )" }
    - do: drag
      name: A
      to: [-7.9, -5.8]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( -7.9, -5.8 ) ( -8, -5 ) ( 5, -8 ) ( -7.9, -5.8 ) ( -8, -5 ) ( 5, -8 )" }
    - do: drag
      name: B
      to: [3.4, 8.6]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( 3, 9 ) ( 3, 9 ) ( 9, 3 ) ( 3, 9 ) ( 3, 9 ) ( 9, 3 )" }
    - do: drag
      name: B
      to: [7.7, -4.4]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( 7, -4 ) ( 7, -4 ) ( 4, 7 ) ( 7, -4 ) ( 7, -4 ) ( 4, 7 )" }
    - do: drag
      name: C
      to: [9.4, -1.3]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( -1, 10 ) ( -1, 10 ) ( 10, -1 ) ( -1, 10 ) ( -1, 10 ) ( 10, -1 )" }
    - do: drag
      name: C
      to: [-8.9, -4.6]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( -5, 0 ) ( -5, 0 ) ( 0, -5 ) ( -5, 0 ) ( -5, 0 ) ( 0, -5 )" }
    - do: drag
      name: g2.A
      to: [6.8, 3.7]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( 6.8, 3.7 ) ( 6, 4 ) ( 4, 7 ) ( 6.8, 3.7 ) ( 6, 4 ) ( 4, 7 )" }
    - do: drag
      name: g2.A
      to: [1.2, -1.4]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( 1.2, -1.4 ) ( 1, -1 ) ( 1, 1 ) ( 1.2, -1.4 ) ( 1, -1 ) ( 1, 1 )" }
    - do: drag
      name: g2.B
      to: [-6.6, 3.2]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( -7, 4 ) ( -7, 4 ) ( 4, -7 ) ( -7, 4 ) ( -7, 4 ) ( 4, -7 )" }
    - do: drag
      name: g2.B
      to: [-4.3, -8.9]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( -5, -8 ) ( -5, -8 ) ( 8, -5 ) ( -5, -8 ) ( -5, -8 ) ( 8, -5 )" }
    - do: drag
      name: g2.C
      to: [6.4, 2.3]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( 2, 7 ) ( 2, 7 ) ( 7, 2 ) ( 2, 7 ) ( 2, 7 ) ( 7, 2 )" }
    - do: drag
      name: g2.C
      to: [-5.6, 7.8]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( 8, 0 ) ( 8, 0 ) ( 0, 8 ) ( 8, 0 ) ( 8, 0 ) ( 0, 8 )" }
expectedFailures:
    js:
        ref: "#3220"
        reason: "the value dragged is written to A, not the snapped value"
        fails:
            - "after step 3 (drag): shows"
            - "after step 4 (drag): shows"
            - "after step 5 (drag): shows"
            - "after step 6 (drag): shows"
            - "after step 9 (drag): shows"
            - "after step 10 (drag): shows"
            - "after step 11 (drag): shows"
            - "after step 12 (drag): shows"
```

```yaml case
principle: INTERACTION-1.2
name: a drag back through a clampNumber and a wrapNumberPeriodic, in a graph and in its extend, writes the clamped and wrapped values
doenetML: |
    <graph name="g"><point name="A" layer="1">(6,7)</point><point name="B">(<clampNumber lowerValue="-2" upperValue="5">$A.x</clampNumber>, <wrapNumberPeriodic lowerValue="-2" upperValue="5">$A.y</wrapNumberPeriodic>)</point><point name="C">($B.y, $B.x)</point></graph><graph extend="$g" name="g2"/><p>$A $B $C</p><p>$g2.A $g2.B $g2.C</p>
expect: { shows: "[graph: point, point, point][graph: point, point, point]( 6, 7 ) ( 5, 0 ) ( 0, 5 ) ( 6, 7 ) ( 5, 0 ) ( 0, 5 )" }
steps:
    - do: drag
      name: A
      to: [-5, 0]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( -5, 0 ) ( -2, 0 ) ( 0, -2 ) ( -5, 0 ) ( -2, 0 ) ( 0, -2 )" }
    - do: drag
      name: B
      to: [9, -3]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( 5, 4 ) ( 5, 4 ) ( 4, 5 ) ( 5, 4 ) ( 5, 4 ) ( 4, 5 )" }
    - do: drag
      name: C
      to: [8, -4]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( -2, 1 ) ( -2, 1 ) ( 1, -2 ) ( -2, 1 ) ( -2, 1 ) ( 1, -2 )" }
    - do: drag
      name: g2.A
      to: [10, -10]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( 10, -10 ) ( 5, 4 ) ( 4, 5 ) ( 10, -10 ) ( 5, 4 ) ( 4, 5 )" }
    - do: drag
      name: g2.B
      to: [11, -13]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( 5, 1 ) ( 5, 1 ) ( 1, 5 ) ( 5, 1 ) ( 5, 1 ) ( 1, 5 )" }
    - do: drag
      name: g2.C
      to: [12, -3]
      expect: { shows: "[graph: point, point, point][graph: point, point, point]( -2, -2 ) ( -2, -2 ) ( -2, -2 ) ( -2, -2 ) ( -2, -2 ) ( -2, -2 )" }
```

### INTERACTION-1.5: what blocks a change

**Rule.** `fixed` refuses every change pushed into a component, by the reader, a binding or an
action, while its value still follows its children and attributes. `draggable="false"` refuses only
the reader's direct drag: a bound input still changes it. `fixed` refuses changes to a component's
values, not to which children a container holds: `addChildren` and `deleteChildren` work on a fixed
`<graph>` or section, and the children added inherit `fixed`. Children added get the checks written
ones get, as if written there: one the target doesn't take is a warning at the `<callAction>`'s
child, at load when the target is known (DIAGNOSTICS-2.1), otherwise when the action runs.
- **Nothing else refuses a drag.** A reader's drag of a graphical object, whole or by a part, isn't
  refused unless something written holds what the drag would move (`fixed`, `fixLocation`,
  `draggable="false"`, a part's own flag such as a vector's `headDraggable="false"`), or the logic
  of the object's own definition fixes it: a formula that doesn't run backward (INTERACTION-2.2); a
  move that would leave a value that isn't a number, or that a `rigid` shape's attributes and
  constraints don't allow (INTERACTION-1.4); the tail of a vector whose head is written from its
  own displacement, which is always the origin. Otherwise the object moves. Where it lands may be
  left unspecified, as for a vector written from its own displacement (vector.drag).

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P" fixed>(1,2)</point></graph><p>$P</p>` | drag `P` to (3, 4): `[graph] (1,2)` |
| `<graph><point name="P" draggable="false">(1,2)</point></graph><mathInput name="mi">$P</mathInput>` | drag `P` to (3, 4): `[graph] [(1,2)]`. Type `(5,6)` in `mi`: `[graph] [(5,6)]` |
| `<mathInput name="mi" prefill="1"/><math name="m" fixed>$mi+1</math>` | type `2` in `mi`: `[2] 2+1` |

**Exceptions.** What `fixed`, `fixLocation`, `draggable` and `disabled` inherit, and what they mean
for a reference: INHERITANCE-1.1 to INHERITANCE-1.6. A binding to a fixed value: INTERACTION-1.1.

**Related.** INHERITANCE-1.1, INHERITANCE-1.3, ACTIONS-1.5, DIAGNOSTICS-2.1.

**Status.** Known violations: #2693 (`addChildren` on a fixed container does nothing, silently),
#2701 (children added aren't checked).

**Cases.**

```yaml case
name: a fixed point can't be dragged
doenetML: <graph><point name="P" fixed>(1,2)</point></graph><p>$P</p><graph><point name="free">(0,0)</point></graph>
expect: { shows: "[graph] (1,2) [graph]" }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect: { shows: "[graph] (1,2) [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: draggable=false refuses only the drag
doenetML: <graph><point name="P" draggable="false">(1,2)</point></graph><mathInput name="mi">$P</mathInput>
expect: { shows: "[graph] [(1,2)]" }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect: { shows: "[graph] [(1,2)]" }
    - do: typeMath
      name: mi
      value: (5,6)
      expect: { shows: "[graph] [(5,6)]" }
```

```yaml case
name: a fixed value still follows what defines it
doenetML: <mathInput name="mi" prefill="1"/><math name="m" fixed>$mi+1</math>
expect: { shows: "[1] 1+1" }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[2] 2+1" }
```

---

## Tier 3

**How the JavaScript core runs a change backward.** An interaction is a request to change one
value. The writer (`packages/doenetml-worker-javascript/src/core/EssentialValueWriter.ts`) asks
that value's inverse how to achieve it; the answer passes a desired value on to a dependency or
stores it, so the chain stops at stored state and everything downstream is computed forward again.
`fixed`, and `fixLocation` on a location, refuse a request before it is inverted. An input commits
in two steps, its value from what was entered, then what was entered from its value as it turned
out; the second step is what makes an input snap back. A one-drag transaction across a whole
object's writes is the cells core's (its ADR 0006); the JavaScript core orders each component's
inverses so the first write lands last.

**The form a math keeps after running backward.** `<math>2$n+1</math>` typed to `11` shows `2·5+1`,
unsimplified, in the JavaScript core; the cells core simplifies it.

**Tests of core internals (interaction, saving, actions, answers).** These test the current core's
machinery, not DoenetML; a new core should not port them. A few contain a property worth restating
as a black-box test:

| Test | What it covers | Worth keeping as a black-box test |
|---|---|---|
| `T/baseComponent/blockerLedger.test.ts` | resolve-blocker bookkeeping | — |
| `T/baseComponent/blockerOrder.test.ts` | topological fitting, cycle report | — |
| `T/baseComponent/arrayFreshness.test.ts` | `numFreshKeys` | — |
| `T/baseComponent/circularCheckMarks.test.ts` | a data structure | — |
| `T/baseComponent/lazyStateVariables.test.ts` | dependency laziness | a write to a value nobody has read works; saved state restores into content not yet shown |
| `T/utils/processQueueExclusive.test.ts` | `runExclusive` | "a save never sees a half-applied update" |
| `T/utils/deferredRendererUpdates.test.ts` | renderer update lanes | "nothing is dropped" |
| `T/utils/statePersistenceRace.test.ts` | ticketed saves | "the newest save wins; payload and score pair" |
| `T/utils/statePersistenceTimers.test.ts` | save timers (#2497) | "the final save still runs" (SAVING-2.1) |
| `T/perf/*` | census and counts | — |
| key-shape assertions in `statePersistenceKeying.test.ts` and `statePersistenceShadows.test.ts` | the format of saved keys | "same document, same keys" and "restores from the source entry alone" |
| `rawRendererValue` strings asserted after a snap-back in `mathinput.test.ts` | renderer protocol text | "shows the bound value" |

`T/` is `packages/doenetml-worker-javascript/src/test/`.

## Coverage gaps (interaction, saving, actions, answers, variants)

- **Reload after typing or dragging:** not tested for most input types (math, text, boolean,
  choice, matrix, fraction), nor for a dragged circle, line, polygon or vector.
- **Formulas run backward:** not tested beyond point, vector and math (line, circle and polygon
  formulas).
- **Refusals:** no test that a write cannot reach a fixed source through *any* form of reference.
- **Ordering:** chained actions that hit the same target.
- **Answers:** credit when what is correct changes after a submission.
- **Variants:** CHOICES-1.7 with `uniqueVariants` off; inserting a random component.
