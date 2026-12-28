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
- **A math takes any math.** A `<math>` holding a number takes `x` typed into an input bound to it.
  A point's coordinate is a math, so it takes an entry that isn't a number as that math: `b` typed
  into an input bound to `$P.x` makes the point `(b, 2)`.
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
| `<math name="a">1</math><mathInput name="mi">$a</mathInput>` | type `x` in `mi`: `x [x]` |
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
it, written to a `<boolean>`); #3634 (the cells core refuses a value written
in place as an input's content); #3633 (the JavaScript core keeps a check in a
boolean input bound to a type mix); #3613 (the cells core: a text input bound to a number or a math);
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

```yaml case
name: an entry of a list of numbers written as a text or read from a text input refuses a letter typed into an input bound to it, and passes a number
doenetML: |
    <textInput name="ti" prefill="3"/> <mathInput name="mi" bindValueTo="$l[1]"/> <mathInput name="mi2" bindValueTo="$k[1]"/>
    <p name="p">$ti|<list name="l" type="number">$ti 2</list></p>
    <p name="q"><list name="k" type="number"><text name="t">4</text> 2</list>|$t</p>
expect: { showsOf: [{ name: p, shows: "3|3, 2" }, { name: q, shows: "4, 2|4" }] }
steps:
    - { do: typeMath, name: mi, value: "x", expect: { showsOf: [{ name: p, shows: "3|3, 2" }] } }
    - { do: typeMath, name: mi, value: "8", expect: { showsOf: [{ name: p, shows: "8|8, 2" }, { name: q, shows: "4, 2|4" }] } }
    - { do: typeMath, name: mi2, value: "x", expect: { showsOf: [{ name: q, shows: "4, 2|4" }] } }
    - { do: typeMath, name: mi2, value: "9", expect: { showsOf: [{ name: p, shows: "8|8, 2" }, { name: q, shows: "9, 2|9" }] } }
expectedFailures:
    cells:
        ref: "#4452"
        reason: "a number typed changes nothing"
        fails:
            - 'after step 2 (typeMath): p shows'
            - 'after step 4 (typeMath): p shows'
            - 'after step 4 (typeMath): q shows'
```

```yaml case
name: an input bound to a point's coordinate writes an entry that isn't a number as its math
doenetML: |
    <graph><point name="P">(1,2)</point></graph>
    <mathInput name="mi" bindValueTo="$P.x"/>
    <p name="p">$P</p>
expect: { showsOf: [{ name: p, shows: "(1,2)" }] }
steps:
    - { do: typeMath, name: mi, value: b, expect: { showsOf: [{ name: p, shows: "(b,2)" }] } }
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "(3,2)" }] } }
```

```yaml case
name: an input bound to a math that holds a number takes an entry that isn't one
doenetML: |
    <math name="a">1</math><mathInput name="m">$a</mathInput> <math name="b">2</math><mathInput name="n" bindValueTo="$b"/>
expect: { shows: "1 [1] 2 [2]" }
steps:
    - { do: typeMath, name: m, value: x, expect: { shows: "x [x] 2 [2]" } }
    - { do: typeMath, name: m, value: z, expect: { shows: "z [z] 2 [2]" } }
    - { do: typeMath, name: n, value: y, expect: { shows: "z [z] y [y]" } }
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
        reason: "parked, feature work: a choice input bound to a list (values) is refused loudly (choice_input.rs `bound`, cells-unsupported), an error in its place; binding it needs a list write-back; valueChanged is 1 or 0 (#3696)"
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
```

```yaml case
name: a list input bound to one math by bindValueTo takes one item, never several
doenetML: <math name="n">1</math><mathInput list name="mb" bindValueTo="$n"/>
expect: { shows: "1 [1]" }
steps:
    - { do: typeMath, name: mb, value: "1, 2", expect: { shows: "1 [1]" } }
    - { do: typeMath, name: mb, value: "5", expect: { shows: "5 [5]" } }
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
        ref: "#3847"
        reason: "a list input bound to a list of a collect is refused (cells-arity-mismatch), an error box, so it has no warning"
        fails:
            - "after the load: shows"
            - 'no warning at "<mathInput list name=\"ilc\">$lc</mathInput>"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<mathInput list name=\"ilc\">$lc</mathInput>"'
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<mathInput list name=\"ilc\">$lc</mathInput>"'
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<mathInput list name=\"ilc\">$lc</mathInput>"'
            - 'after step 3 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue'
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
        reason: "a conditional among a list's items is an error: one written in the list, showing a list, names several values where an item is one (cells-unsupported), an error box no input can type into"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-no-default-prop at "<list name=\"w\">$cc</list>"'
            - 'after the load: unexpected error cells-unsupported at "<list name=\"ww\"><conditionalContent><case condition=\"$n=1\"><list name=\"m2\" type=\"math\">6 7</list>'
            - 'after the load: unexpected error doenet-w0104 at "$m2"'
            - 'after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue that the core API''s adapter translates'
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
```

```yaml case
name: a list with components written in it that show nothing keeps its count of none, and a list of its own pieces or of none takes any count, through a reload
principle: ACTIONS-1.4
doenetML: |
    <list name="g1" type="math"><group/></list><mathInput list name="ig1">$g1</mathInput>
    <list name="g2" type="math"><group/><group/></list><mathInput list name="ig2">$g2</mathInput>
    <boolean name="b">false</boolean><list name="cc" type="math"><conditionalContent><case condition="$b"><list type="math">1 2</list></case></conditionalContent></list><mathInput list name="icc">$cc</mathInput>
    <list name="t" type="math">1 2</list><mathInput list name="it">$t</mathInput>
    <list name="e" type="math"/><mathInput list name="ie">$e</mathInput>
expect: { shows: "[] [] false[] 1, 2[1, 2] []" }
steps:
    - { do: typeMath, name: ig1, value: "7, 8, 9", expect: { shows: "[] [] false[] 1, 2[1, 2] []" } }
    - { do: typeMath, name: ig2, value: "7, 8, 9", expect: { shows: "[] [] false[] 1, 2[1, 2] []" } }
    - { do: typeMath, name: icc, value: "7, 8, 9", expect: { shows: "[] [] false[] 1, 2[1, 2] []" } }
    - { do: typeMath, name: it, value: "7, 8, 9", expect: { shows: "[] [] false[] 7, 8, 9[7, 8, 9] []" } }
    - { do: typeMath, name: ie, value: "4, 5", expect: { shows: "[] [] false[] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: reload, expect: { shows: "[] [] false[] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: typeMath, name: ig1, value: "1", expect: { shows: "[] [] false[] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: typeMath, name: ig2, value: "1", expect: { shows: "[] [] false[] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: typeMath, name: icc, value: "1", expect: { shows: "[] [] false[] 7, 8, 9[7, 8, 9] 4, 5[4, 5]" } }
    - { do: typeMath, name: it, value: "1", expect: { shows: "[] [] false[] 1[1] 4, 5[4, 5]" } }
    - { do: typeMath, name: ie, value: "1, 2, 3", expect: { shows: "[] [] false[] 1[1] 1, 2, 3[1, 2, 3]" } }
expectedFailures:
    cells:
        ref: "#4273, #4531"
        reason: "a group or a conditional written in a list is an error at the list (a conditional showing a list names several values where an item is one, cells-unsupported)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<list name=\"g1\" type=\"math\"><group/></list>"'
            - 'after the load: unexpected error cells-no-default-prop at "<list name=\"g2\" type=\"math\"><group/><group/></list>"'
            - 'after the load: unexpected error cells-unsupported at "<list name=\"cc\" type=\"math\"><conditionalContent><case condition=\"$b\"><list type=\"math\">1 2</list></case></conditionalContent></list>"'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue that the core API's adapter translates"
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
        ref: "#4681"
        reason: "an evaluation inside a math given a select is refused"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<math>$$f($s)</math>"'
            - 'unexpected error cells-unsupported at "<math>$$f($c)</math>"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (reload): shows"
            - "after step 3 (typeMath): shows"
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
        reason: "a list holding a select whose numToSelect is a reference, or a copy of one, is refused (cells-banned), an error box no input can type into"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<list name=\"w\">$sel</list>"'
            - 'after the load: unexpected error cells-banned at "<list name=\"wc\">$c</list>"'
            - 'after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue'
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
```

```yaml case
name: a list of its own points set as a whole may change their dimension
doenetML: <list name="pl" type="point">(1,2) (3,4)</list><updateValue name="uv" target="$pl" newValue="(1,2,3) (4,5,6)"/>
expect: { shows: "(1,2), (3,4)" }
steps:
    - do: click
      name: uv
      expect: { shows: "(1,2,3), (4,5,6)" }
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
```

```yaml case
name: 'a point''s or a vector''s dimension isn''t changed by an edit, more coordinates or fewer, nor its source''s; a math takes any'
doenetML: |
    <p name="a"><math name="t">(1,2)</math> <mathInput name="it">$t</mathInput></p>
    <p name="p"><point name="P">(1,2)</point> | <math name="m">(1,2)</math> | <point name="Pm" coords="$m"/> | <point name="Pxy" x="1" y="2"/> | <vector name="V">(1,2)</vector></p>
    <p name="q"><mathInput name="iP">$P</mathInput> <mathInput name="iPm">$Pm</mathInput> <mathInput name="iPxy">$Pxy</mathInput> <mathInput name="iV">$V</mathInput></p>
expect:
    showsOf:
        - { name: a, shows: "(1,2) [(1,2)]" }
        - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
        - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
steps:
    - do: typeMath
      name: it
      value: "(4,5,6)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5,6) [(4,5,6)]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iP
      value: "(4,5,6)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5,6) [(4,5,6)]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPm
      value: "(4,5,6)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5,6) [(4,5,6)]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPxy
      value: "(4,5,6)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5,6) [(4,5,6)]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iV
      value: "(4,5,6)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5,6) [(4,5,6)]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iP
      value: "(9,8)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5,6) [(4,5,6)]" }
              - { name: p, shows: "(9,8) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(9,8)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPm
      value: "(9,8)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5,6) [(4,5,6)]" }
              - { name: p, shows: "(9,8) | (9,8) | (9,8) | (1,2) | (1,2)" }
              - { name: q, shows: "[(9,8)] [(9,8)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPxy
      value: "(9,8)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5,6) [(4,5,6)]" }
              - { name: p, shows: "(9,8) | (9,8) | (9,8) | (9,8) | (1,2)" }
              - { name: q, shows: "[(9,8)] [(9,8)] [(9,8)] [(1,2)]" }
    - do: typeMath
      name: iV
      value: "(9,8)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5,6) [(4,5,6)]" }
              - { name: p, shows: "(9,8) | (9,8) | (9,8) | (9,8) | (9,8)" }
              - { name: q, shows: "[(9,8)] [(9,8)] [(9,8)] [(9,8)]" }
    - do: load
      doenetML: |
          <p name="a"><math name="t">(1,2,3)</math> <mathInput name="it">$t</mathInput></p>
          <p name="p"><point name="P">(1,2,3)</point> | <math name="m">(1,2,3)</math> | <point name="Pm" coords="$m"/> | <point name="Pxy" x="1" y="2" z="3"/> | <vector name="V">(1,2,3)</vector></p>
          <p name="q"><mathInput name="iP">$P</mathInput> <mathInput name="iPm">$Pm</mathInput> <mathInput name="iPxy">$Pxy</mathInput> <mathInput name="iV">$V</mathInput></p>
      expect:
          showsOf:
              - { name: a, shows: "(1,2,3) [(1,2,3)]" }
              - { name: p, shows: "(1,2,3) | (1,2,3) | (1,2,3) | (1,2,3) | (1,2,3)" }
              - { name: q, shows: "[(1,2,3)] [(1,2,3)] [(1,2,3)] [(1,2,3)]" }
    - do: typeMath
      name: it
      value: "(4,5)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5) [(4,5)]" }
              - { name: p, shows: "(1,2,3) | (1,2,3) | (1,2,3) | (1,2,3) | (1,2,3)" }
              - { name: q, shows: "[(1,2,3)] [(1,2,3)] [(1,2,3)] [(1,2,3)]" }
    - do: typeMath
      name: iP
      value: "(4,5)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5) [(4,5)]" }
              - { name: p, shows: "(1,2,3) | (1,2,3) | (1,2,3) | (1,2,3) | (1,2,3)" }
              - { name: q, shows: "[(1,2,3)] [(1,2,3)] [(1,2,3)] [(1,2,3)]" }
    - do: typeMath
      name: iPm
      value: "(4,5)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5) [(4,5)]" }
              - { name: p, shows: "(1,2,3) | (1,2,3) | (1,2,3) | (1,2,3) | (1,2,3)" }
              - { name: q, shows: "[(1,2,3)] [(1,2,3)] [(1,2,3)] [(1,2,3)]" }
    - do: typeMath
      name: iPxy
      value: "(4,5)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5) [(4,5)]" }
              - { name: p, shows: "(1,2,3) | (1,2,3) | (1,2,3) | (1,2,3) | (1,2,3)" }
              - { name: q, shows: "[(1,2,3)] [(1,2,3)] [(1,2,3)] [(1,2,3)]" }
    - do: typeMath
      name: iV
      value: "(4,5)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5) [(4,5)]" }
              - { name: p, shows: "(1,2,3) | (1,2,3) | (1,2,3) | (1,2,3) | (1,2,3)" }
              - { name: q, shows: "[(1,2,3)] [(1,2,3)] [(1,2,3)] [(1,2,3)]" }
    - do: typeMath
      name: iP
      value: "(9,8,7)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5) [(4,5)]" }
              - { name: p, shows: "(9,8,7) | (1,2,3) | (1,2,3) | (1,2,3) | (1,2,3)" }
              - { name: q, shows: "[(9,8,7)] [(1,2,3)] [(1,2,3)] [(1,2,3)]" }
    - do: typeMath
      name: iPm
      value: "(9,8,7)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5) [(4,5)]" }
              - { name: p, shows: "(9,8,7) | (9,8,7) | (9,8,7) | (1,2,3) | (1,2,3)" }
              - { name: q, shows: "[(9,8,7)] [(9,8,7)] [(1,2,3)] [(1,2,3)]" }
    - do: typeMath
      name: iPxy
      value: "(9,8,7)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5) [(4,5)]" }
              - { name: p, shows: "(9,8,7) | (9,8,7) | (9,8,7) | (9,8,7) | (1,2,3)" }
              - { name: q, shows: "[(9,8,7)] [(9,8,7)] [(9,8,7)] [(1,2,3)]" }
    - do: typeMath
      name: iV
      value: "(9,8,7)"
      expect:
          showsOf:
              - { name: a, shows: "(4,5) [(4,5)]" }
              - { name: p, shows: "(9,8,7) | (9,8,7) | (9,8,7) | (9,8,7) | (9,8,7)" }
              - { name: q, shows: "[(9,8,7)] [(9,8,7)] [(9,8,7)] [(9,8,7)]" }
    - do: load
      doenetML: |
          <p name="a"><math name="t">(1,2)</math> <mathInput name="it">$t</mathInput></p>
          <p name="p"><point name="P">(1,2)</point> | <math name="m">(1,2)</math> | <point name="Pm" coords="$m"/> | <point name="Pxy" x="1" y="2"/> | <vector name="V">(1,2)</vector></p>
          <p name="q"><mathInput name="iP">$P</mathInput> <mathInput name="iPm">$Pm</mathInput> <mathInput name="iPxy">$Pxy</mathInput> <mathInput name="iV">$V</mathInput></p>
      expect:
          showsOf:
              - { name: a, shows: "(1,2) [(1,2)]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: it
      value: "4"
      expect:
          showsOf:
              - { name: a, shows: "4 [4]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iP
      value: "4"
      expect:
          showsOf:
              - { name: a, shows: "4 [4]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPm
      value: "4"
      expect:
          showsOf:
              - { name: a, shows: "4 [4]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPxy
      value: "4"
      expect:
          showsOf:
              - { name: a, shows: "4 [4]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iV
      value: "4"
      expect:
          showsOf:
              - { name: a, shows: "4 [4]" }
              - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iP
      value: "(9,8)"
      expect:
          showsOf:
              - { name: a, shows: "4 [4]" }
              - { name: p, shows: "(9,8) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(9,8)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPm
      value: "(9,8)"
      expect:
          showsOf:
              - { name: a, shows: "4 [4]" }
              - { name: p, shows: "(9,8) | (9,8) | (9,8) | (1,2) | (1,2)" }
              - { name: q, shows: "[(9,8)] [(9,8)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPxy
      value: "(9,8)"
      expect:
          showsOf:
              - { name: a, shows: "4 [4]" }
              - { name: p, shows: "(9,8) | (9,8) | (9,8) | (9,8) | (1,2)" }
              - { name: q, shows: "[(9,8)] [(9,8)] [(9,8)] [(1,2)]" }
    - do: typeMath
      name: iV
      value: "(9,8)"
      expect:
          showsOf:
              - { name: a, shows: "4 [4]" }
              - { name: p, shows: "(9,8) | (9,8) | (9,8) | (9,8) | (9,8)" }
              - { name: q, shows: "[(9,8)] [(9,8)] [(9,8)] [(9,8)]" }
expectedFailures:
    cells:
        ref: "#3480, #2989"
        reason: "the math refuses a tuple of another size; a point whose coords is a math of three coordinates is blank"
        fails:
            - 'after step 1 (typeMath): a shows'
            - 'after step 2 (typeMath): a shows'
            - 'after step 3 (typeMath): a shows'
            - 'after step 4 (typeMath): a shows'
            - 'after step 5 (typeMath): a shows'
            - 'after step 6 (typeMath): a shows'
            - 'after step 7 (typeMath): a shows'
            - 'after step 8 (typeMath): a shows'
            - 'after step 9 (typeMath): a shows'
            - 'after step 10 (load): p shows'
            - 'after step 10 (load): q shows'
            - "after step 10 (load): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 11 (typeMath): a shows'
            - 'after step 11 (typeMath): p shows'
            - 'after step 11 (typeMath): q shows'
            - "after step 11 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 12 (typeMath): a shows'
            - 'after step 12 (typeMath): p shows'
            - 'after step 12 (typeMath): q shows'
            - "after step 12 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 13 (typeMath): a shows'
            - 'after step 13 (typeMath): p shows'
            - 'after step 13 (typeMath): q shows'
            - "after step 13 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 14 (typeMath): a shows'
            - 'after step 14 (typeMath): p shows'
            - 'after step 14 (typeMath): q shows'
            - "after step 14 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 15 (typeMath): a shows'
            - 'after step 15 (typeMath): p shows'
            - 'after step 15 (typeMath): q shows'
            - "after step 15 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 16 (typeMath): a shows'
            - 'after step 16 (typeMath): p shows'
            - 'after step 16 (typeMath): q shows'
            - "after step 16 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 17 (typeMath): a shows'
            - 'after step 17 (typeMath): p shows'
            - 'after step 17 (typeMath): q shows'
            - "after step 17 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 18 (typeMath): a shows'
            - 'after step 18 (typeMath): p shows'
            - 'after step 18 (typeMath): q shows'
            - "after step 18 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 19 (typeMath): a shows'
            - 'after step 19 (typeMath): p shows'
            - 'after step 19 (typeMath): q shows'
            - "after step 19 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 21 (typeMath): a shows'
            - 'after step 22 (typeMath): a shows'
            - 'after step 23 (typeMath): a shows'
            - 'after step 24 (typeMath): a shows'
            - 'after step 25 (typeMath): a shows'
            - 'after step 26 (typeMath): a shows'
            - 'after step 27 (typeMath): a shows'
            - 'after step 28 (typeMath): a shows'
            - 'after step 29 (typeMath): a shows'
```

```yaml case
name: a point following a math changes dimension with it, and then takes edits of its new dimension alone
doenetML: |
    <mathInput name="im">$m</mathInput> <mathInput name="iPm">$Pm</mathInput>
    <p name="p"><math name="m">(1,2)</math> <point name="Pm" coords="$m"/> <point name="Pc"><math>$m</math></point> $Pm.numDimensions</p>
expect:
    showsOf:
        - { name: p, shows: "(1,2) (1,2) (1,2) 2" }
steps:
    - do: typeMath
      name: im
      value: "(4,5,6)"
      expect:
          showsOf:
              - { name: p, shows: "(4,5,6) (4,5,6) (4,5,6) 3" }
    - do: typeMath
      name: iPm
      value: "(7,8,9)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8,9) (7,8,9) (7,8,9) 3" }
    - do: typeMath
      name: iPm
      value: "(1,2)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8,9) (7,8,9) (7,8,9) 3" }
    - do: typeMath
      name: im
      value: "(1,2)"
      expect:
          showsOf:
              - { name: p, shows: "(1,2) (1,2) (1,2) 2" }
expectedFailures:
    cells:
        ref: "#3480, #3444"
        reason: "the math refuses a tuple of another size; a point whose content is a <math> holding a reference to a tuple is an error"
        fails:
            - 'after the load: p shows'
            - "after the load: unexpected error cells-bad-math at \"<point name=\\\"Pc\\\"><math>$m</math></point>\": cannot parse math '': expected a tuple like (x, y)"
            - 'after step 1 (typeMath): p shows'
            - "after step 1 (typeMath): unexpected error cells-bad-math at \"<point name=\\\"Pc\\\"><math>$m</math></point>\": cannot parse math '': expected a tuple like (x, y)"
            - 'after step 2 (typeMath): p shows'
            - "after step 2 (typeMath): unexpected error cells-bad-math at \"<point name=\\\"Pc\\\"><math>$m</math></point>\": cannot parse math '': expected a tuple like (x, y)"
            - 'after step 3 (typeMath): p shows'
            - "after step 3 (typeMath): unexpected error cells-bad-math at \"<point name=\\\"Pc\\\"><math>$m</math></point>\": cannot parse math '': expected a tuple like (x, y)"
            - 'after step 4 (typeMath): p shows'
            - "after step 4 (typeMath): unexpected error cells-bad-math at \"<point name=\\\"Pc\\\"><math>$m</math></point>\": cannot parse math '': expected a tuple like (x, y)"
```

```yaml case
name: 'a line''s point, a polygon''s vertex, an entry of a list of points and a vector''s head and tail keep their dimension against an edit'
doenetML: |
    <graph>
      <line name="l" through="(1,2) (3,4)"/>
      <polygon name="poly" vertices="(1,2) (3,4) (5,7)"/>
      <list name="pl" type="point">(1,2) (3,4)</list>
      <vector name="V" tail="(0,0)" head="(1,2)"/>
    </graph>
    <p name="q"><mathInput name="il">$l.points[1]</mathInput> <mathInput name="ipoly">$poly.vertices[1]</mathInput> <mathInput name="ipl">$pl[1]</mathInput> <mathInput name="ihead">$V.head</mathInput> <mathInput name="itail">$V.tail</mathInput></p>
    <p name="p">$l.points | $poly.vertices | $pl | $V.head | $V.tail</p>
expect:
    showsOf:
        - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)] [(0,0)]" }
        - { name: p, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (1,2) | (0,0)" }
steps:
    - do: typeMath
      name: il
      value: "(8,9,10)"
      expect:
          showsOf:
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)] [(0,0)]" }
              - { name: p, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (1,2) | (0,0)" }
    - do: typeMath
      name: ipoly
      value: "(8,9,10)"
      expect:
          showsOf:
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)] [(0,0)]" }
              - { name: p, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (1,2) | (0,0)" }
    - do: typeMath
      name: ipl
      value: "(8,9,10)"
      expect:
          showsOf:
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)] [(0,0)]" }
              - { name: p, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (1,2) | (0,0)" }
    - do: typeMath
      name: ihead
      value: "(8,9,10)"
      expect:
          showsOf:
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)] [(0,0)]" }
              - { name: p, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (1,2) | (0,0)" }
    - do: typeMath
      name: itail
      value: "(8,9,10)"
      expect:
          showsOf:
              - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)] [(0,0)]" }
              - { name: p, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (1,2) | (0,0)" }
    - do: typeMath
      name: il
      value: "(8,9)"
      expect:
          showsOf:
              - { name: q, shows: "[(8,9)] [(1,2)] [(1,2)] [(1,2)] [(0,0)]" }
              - { name: p, shows: "(8,9), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (1,2) | (0,0)" }
    - do: typeMath
      name: ipoly
      value: "(8,9)"
      expect:
          showsOf:
              - { name: q, shows: "[(8,9)] [(8,9)] [(1,2)] [(1,2)] [(0,0)]" }
              - { name: p, shows: "(8,9), (3,4) | (8,9), (3,4), (5,7) | (1,2), (3,4) | (1,2) | (0,0)" }
    - do: typeMath
      name: ipl
      value: "(8,9)"
      expect:
          showsOf:
              - { name: q, shows: "[(8,9)] [(8,9)] [(8,9)] [(1,2)] [(0,0)]" }
              - { name: p, shows: "(8,9), (3,4) | (8,9), (3,4), (5,7) | (8,9), (3,4) | (1,2) | (0,0)" }
    - do: typeMath
      name: ihead
      value: "(8,9)"
      expect:
          showsOf:
              - { name: q, shows: "[(8,9)] [(8,9)] [(8,9)] [(8,9)] [(0,0)]" }
              - { name: p, shows: "(8,9), (3,4) | (8,9), (3,4), (5,7) | (8,9), (3,4) | (8,9) | (0,0)" }
```

```yaml case
name: an edit of another dimension is refused after a reload too, and one of the same dimension is kept
doenetML: |
    <p name="a"><math name="t">(1,2)</math> <mathInput name="it">$t</mathInput></p>
    <p name="p"><point name="P">(1,2)</point> | <math name="m">(1,2)</math> | <point name="Pm" coords="$m"/> | <point name="Pxy" x="1" y="2"/> | <vector name="V">(1,2)</vector></p>
    <p name="q"><mathInput name="iP">$P</mathInput> <mathInput name="iPm">$Pm</mathInput> <mathInput name="iPxy">$Pxy</mathInput> <mathInput name="iV">$V</mathInput></p>
expect:
    showsOf:
        - { name: a, shows: "(1,2) [(1,2)]" }
        - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2)" }
        - { name: q, shows: "[(1,2)] [(1,2)] [(1,2)] [(1,2)]" }
steps:
    - do: typeMath
      name: iP
      value: "(4,5)"
      expect:
          showsOf:
              - { name: a, shows: "(1,2) [(1,2)]" }
              - { name: p, shows: "(4,5) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(4,5)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iV
      value: "(6,7,8)"
      expect:
          showsOf:
              - { name: a, shows: "(1,2) [(1,2)]" }
              - { name: p, shows: "(4,5) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(4,5)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPm
      value: "(6,7,8)"
      expect:
          showsOf:
              - { name: a, shows: "(1,2) [(1,2)]" }
              - { name: p, shows: "(4,5) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(4,5)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: reload
      expect:
          showsOf:
              - { name: a, shows: "(1,2) [(1,2)]" }
              - { name: p, shows: "(4,5) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(4,5)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iP
      value: "(9,9,9)"
      expect:
          showsOf:
              - { name: a, shows: "(1,2) [(1,2)]" }
              - { name: p, shows: "(4,5) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(4,5)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iPm
      value: "(9,9,9)"
      expect:
          showsOf:
              - { name: a, shows: "(1,2) [(1,2)]" }
              - { name: p, shows: "(4,5) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(4,5)] [(1,2)] [(1,2)] [(1,2)]" }
    - do: typeMath
      name: iV
      value: "(9,9,9)"
      expect:
          showsOf:
              - { name: a, shows: "(1,2) [(1,2)]" }
              - { name: p, shows: "(4,5) | (1,2) | (1,2) | (1,2) | (1,2)" }
              - { name: q, shows: "[(4,5)] [(1,2)] [(1,2)] [(1,2)]" }
```

```yaml case
name: 'an updateValue of another dimension is an error at load for a point, a vector, a line''s point, a vertex or an entry written with it, and an info when clicked for a point whose coordinates a math gives'
doenetML: |
    <p name="p"><math name="t">(1,2)</math> | <point name="P">(1,2)</point> | <math name="m">(1,2)</math> | <point name="Pm" coords="$m"/> | <point name="Pxy" x="1" y="2"/> | <vector name="V">(1,2)</vector> | <point name="P3">(1,2,3)</point></p>
    <graph>
      <line name="l" through="(1,2) (3,4)"/>
      <polygon name="poly" vertices="(1,2) (3,4) (5,7)"/>
      <list name="pl" type="point">(1,2) (3,4)</list>
    </graph>
    <p name="q">$l.points | $poly.vertices | $pl | $V.tail</p>
    <p name="b">
      <updateValue name="uP" target="$P" newValue="(4,5,6)"/>
      <updateValue name="uPxy" target="$Pxy" newValue="(4,5,6)"/>
      <updateValue name="uV" target="$V" newValue="(4,5,6)"/>
      <updateValue name="uP3" target="$P3" newValue="(4,5)"/>
      <updateValue name="uPOne" target="$P" newValue="4"/>
      <updateValue name="ul" target="$l.points[2]" newValue="(4,5,6)"/>
      <updateValue name="upoly" target="$poly.vertices[2]" newValue="(4,5,6)"/>
      <updateValue name="upl" target="$pl[2]" newValue="(4,5,6)"/>
      <updateValue name="utail" target="$V.tail" newValue="(4,5,6)"/>
    </p>
    <updateValue name="ut" target="$t" newValue="(4,5,6)"/>
    <updateValue name="uPm" target="$Pm" newValue="(4,5,6)"/>
    <updateValue name="uPSame" target="$P" newValue="(7,8)"/>
expect:
    showsOf:
        - { name: p, shows: "(1,2) | (1,2) | (1,2) | (1,2) | (1,2) | (1,2) | (1,2,3)" }
        - { name: q, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (0,0)" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="uP" target="$P" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="uPxy" target="$Pxy" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="uV" target="$V" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="uP3" target="$P3" newValue="(4,5)"/>' }
        - { level: error, marks: '<updateValue name="uPOne" target="$P" newValue="4"/>' }
        - { level: error, marks: '<updateValue name="ul" target="$l.points[2]" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="upoly" target="$poly.vertices[2]" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="upl" target="$pl[2]" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="utail" target="$V.tail" newValue="(4,5,6)"/>' }
steps:
    - do: click
      name: ut
      expect:
          showsOf:
              - { name: p, shows: "(4,5,6) | (1,2) | (1,2) | (1,2) | (1,2) | (1,2) | (1,2,3)" }
              - { name: q, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (0,0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uP" target="$P" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uPxy" target="$Pxy" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uV" target="$V" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uP3" target="$P3" newValue="(4,5)"/>' }
              - { level: error, marks: '<updateValue name="uPOne" target="$P" newValue="4"/>' }
              - { level: error, marks: '<updateValue name="ul" target="$l.points[2]" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="upoly" target="$poly.vertices[2]" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="upl" target="$pl[2]" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="utail" target="$V.tail" newValue="(4,5,6)"/>' }
    - do: click
      name: uPm
      expect:
          showsOf:
              - { name: p, shows: "(4,5,6) | (1,2) | (1,2) | (1,2) | (1,2) | (1,2) | (1,2,3)" }
              - { name: q, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (0,0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uP" target="$P" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uPxy" target="$Pxy" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uV" target="$V" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uP3" target="$P3" newValue="(4,5)"/>' }
              - { level: error, marks: '<updateValue name="uPOne" target="$P" newValue="4"/>' }
              - { level: error, marks: '<updateValue name="ul" target="$l.points[2]" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="upoly" target="$poly.vertices[2]" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="upl" target="$pl[2]" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="utail" target="$V.tail" newValue="(4,5,6)"/>' }
              - { level: info, marks: '<updateValue name="uPm" target="$Pm" newValue="(4,5,6)"/>' }
    - do: click
      name: uPSame
      expect:
          showsOf:
              - { name: p, shows: "(4,5,6) | (7,8) | (1,2) | (1,2) | (1,2) | (1,2) | (1,2,3)" }
              - { name: q, shows: "(1,2), (3,4) | (1,2), (3,4), (5,7) | (1,2), (3,4) | (0,0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uP" target="$P" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uPxy" target="$Pxy" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uV" target="$V" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uP3" target="$P3" newValue="(4,5)"/>' }
              - { level: error, marks: '<updateValue name="uPOne" target="$P" newValue="4"/>' }
              - { level: error, marks: '<updateValue name="ul" target="$l.points[2]" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="upoly" target="$poly.vertices[2]" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="upl" target="$pl[2]" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="utail" target="$V.tail" newValue="(4,5,6)"/>' }
              - { level: info, marks: '<updateValue name="uPm" target="$Pm" newValue="(4,5,6)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"uP\" target=\"$P\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uPxy\" target=\"$Pxy\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uV\" target=\"$V\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uP3\" target=\"$P3\" newValue=\"(4,5)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uPOne\" target=\"$P\" newValue=\"4\"/>"'
            - 'after the load: no error at "<updateValue name=\"ul\" target=\"$l.points[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"upoly\" target=\"$poly.vertices[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"upl\" target=\"$pl[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"utail\" target=\"$V.tail\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"uP\" target=\"$P\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uPxy\" target=\"$Pxy\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uV\" target=\"$V\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uP3\" target=\"$P3\" newValue=\"(4,5)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uPOne\" target=\"$P\" newValue=\"4\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"ul\" target=\"$l.points[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"upoly\" target=\"$poly.vertices[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"upl\" target=\"$pl[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"utail\" target=\"$V.tail\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"uP\" target=\"$P\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uPxy\" target=\"$Pxy\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uV\" target=\"$V\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uP3\" target=\"$P3\" newValue=\"(4,5)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uPOne\" target=\"$P\" newValue=\"4\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"ul\" target=\"$l.points[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"upoly\" target=\"$poly.vertices[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"upl\" target=\"$pl[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"utail\" target=\"$V.tail\" newValue=\"(4,5,6)\"/>"'
            - 'after step 3 (click): b shows'
            - 'after step 3 (click): no error at "<updateValue name=\"uP\" target=\"$P\" newValue=\"(4,5,6)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"uPxy\" target=\"$Pxy\" newValue=\"(4,5,6)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"uV\" target=\"$V\" newValue=\"(4,5,6)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"uP3\" target=\"$P3\" newValue=\"(4,5)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"uPOne\" target=\"$P\" newValue=\"4\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"ul\" target=\"$l.points[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"upoly\" target=\"$poly.vertices[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"upl\" target=\"$pl[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"utail\" target=\"$V.tail\" newValue=\"(4,5,6)\"/>"'
    cells:
        ref: "#4120, #3480"
        reason: "no error at load at some of the actions; the math refuses a tuple of another size"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"uPxy\" target=\"$Pxy\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uPOne\" target=\"$P\" newValue=\"4\"/>"'
            - 'after the load: no error at "<updateValue name=\"ul\" target=\"$l.points[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"upoly\" target=\"$poly.vertices[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): p shows'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"uPxy\" target=\"$Pxy\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uPOne\" target=\"$P\" newValue=\"4\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"ul\" target=\"$l.points[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"upoly\" target=\"$poly.vertices[2]\" newValue=\"(4,5,6)\"/>"'
            - "after step 1 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"ut\\\" target=\\\"$t\\\" newValue=\\\"(4,5,6)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - 'after step 2 (click): p shows'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"uPxy\" target=\"$Pxy\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uPOne\" target=\"$P\" newValue=\"4\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"ul\" target=\"$l.points[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"upoly\" target=\"$poly.vertices[2]\" newValue=\"(4,5,6)\"/>"'
            - "after step 2 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"ut\\\" target=\\\"$t\\\" newValue=\\\"(4,5,6)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - 'after step 3 (click): p shows'
            - 'after step 3 (click): b shows'
            - 'after step 3 (click): no error at "<updateValue name=\"uPxy\" target=\"$Pxy\" newValue=\"(4,5,6)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"uPOne\" target=\"$P\" newValue=\"4\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"ul\" target=\"$l.points[2]\" newValue=\"(4,5,6)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"upoly\" target=\"$poly.vertices[2]\" newValue=\"(4,5,6)\"/>"'
            - "after step 3 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"ut\\\" target=\\\"$t\\\" newValue=\\\"(4,5,6)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
```

```yaml case
name: 'an updateValue of another dimension on a point or vector given by another one, or to one''s coordinates, is an error at load; where an input gives either, an info when clicked'
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q">(1,2,3)</point>
      <vector name="V">(1,2)</vector>
      <point name="Pc" coords="$P"/>
      <point name="Pe" extend="$P"/>
      <vector name="W" displacement="$V"/>
    </graph>
    <mathInput name="mi">(1,2)</mathInput>
    <point name="Pmi" coords="$mi"/>
    <mathInput name="nv">(4,5,6)</mathInput>
    <p name="p">$P $Pc $Pe $V $W $Pmi</p>
    <p name="b"><updateValue name="uPc" target="$Pc" newValue="(4,5,6)"/> <updateValue name="uPe" target="$Pe" newValue="(4,5,6)"/> <updateValue name="uW" target="$W" newValue="(4,5,6)"/> <updateValue name="uQ" target="$P" newValue="$Q"/></p>
    <updateValue name="uPmi" target="$Pmi" newValue="(4,5,6)"/>
    <updateValue name="uNv" target="$P" newValue="$nv"/>
expect:
    showsOf:
        - { name: p, shows: "(1,2) (1,2) (1,2) (1,2) (1,2) (1,2)" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="uPc" target="$Pc" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="uPe" target="$Pe" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="uW" target="$W" newValue="(4,5,6)"/>' }
        - { level: error, marks: '<updateValue name="uQ" target="$P" newValue="$Q"/>' }
steps:
    - do: click
      name: uPmi
      expect:
          showsOf:
              - { name: p, shows: "(1,2) (1,2) (1,2) (1,2) (1,2) (1,2)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uPc" target="$Pc" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uPe" target="$Pe" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uW" target="$W" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uQ" target="$P" newValue="$Q"/>' }
              - { level: info, marks: '<updateValue name="uPmi" target="$Pmi" newValue="(4,5,6)"/>' }
    - do: click
      name: uNv
      expect:
          showsOf:
              - { name: p, shows: "(1,2) (1,2) (1,2) (1,2) (1,2) (1,2)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uPc" target="$Pc" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uPe" target="$Pe" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uW" target="$W" newValue="(4,5,6)"/>' }
              - { level: error, marks: '<updateValue name="uQ" target="$P" newValue="$Q"/>' }
              - { level: info, marks: '<updateValue name="uPmi" target="$Pmi" newValue="(4,5,6)"/>' }
              - { level: info, marks: '<updateValue name="uNv" target="$P" newValue="$nv"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"uPc\" target=\"$Pc\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uPe\" target=\"$Pe\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uW\" target=\"$W\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uQ\" target=\"$P\" newValue=\"$Q\"/>"'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"uPc\" target=\"$Pc\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uPe\" target=\"$Pe\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uW\" target=\"$W\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uQ\" target=\"$P\" newValue=\"$Q\"/>"'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"uPc\" target=\"$Pc\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uPe\" target=\"$Pe\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uW\" target=\"$W\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uQ\" target=\"$P\" newValue=\"$Q\"/>"'
    cells:
        ref: "#4120"
        reason: "no error at load at an action on a point or vector given by another one"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"uPc\" target=\"$Pc\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uPe\" target=\"$Pe\" newValue=\"(4,5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uW\" target=\"$W\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"uPc\" target=\"$Pc\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uPe\" target=\"$Pe\" newValue=\"(4,5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uW\" target=\"$W\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"uPc\" target=\"$Pc\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uPe\" target=\"$Pe\" newValue=\"(4,5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uW\" target=\"$W\" newValue=\"(4,5,6)\"/>"'
```

```yaml case
name: a list of points set to points of another dimension is an error at load naming the entry the DoenetML decides, and an info when clicked only when a value decides every one
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <point name="Pc" coords="$P"/>
      <point name="Pe" extend="$P"/>
      <point name="Q">(1,2,3)</point>
      <point name="Q3">(5,6,7)</point>
    </graph>
    <mathInput name="mi">(1,2)</mathInput><point name="Pmi" coords="$mi"/>
    <mathInput name="mi2">(3,4)</mathInput><point name="Pmi2" coords="$mi2"/>
    <mathInput list name="nvl">(1,2,3),(5,6,7)</mathInput>
    <p name="p"><list name="l1" type="point">$Pmi $P</list> | <list name="l2" type="point">$Pmi $Pc</list> | <list name="l3" type="point">$Pmi $Pe</list> | <list name="l4" type="point">$Pmi $Pmi2</list> | <list name="l5" type="point">$P $Pc</list> | <list name="l6" type="point">$P $Pc</list></p>
    <p name="b"><updateValue name="u1" target="$l1" newValue="(1,2,3) (5,6,7)"/> <updateValue name="u2" target="$l2" newValue="(1,2,3) (5,6,7)"/> <updateValue name="u3" target="$l3" newValue="(1,2,3) (5,6,7)"/> <updateValue name="u5" target="$l5" newValue="$Q $Q3"/></p>
    <updateValue name="u4" target="$l4" newValue="(1,2,3) (5,6,7)"/>
    <updateValue name="u6" target="$l6" newValue="$nvl"/>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (1, 2) | (1, 2), (1, 2) | (1, 2), (1, 2) | (1, 2), (3, 4) | (1, 2), (1, 2) | (1, 2), (1, 2)" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u1" target="$l1" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 2"] }
        - { level: error, marks: '<updateValue name="u2" target="$l2" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 2"] }
        - { level: error, marks: '<updateValue name="u3" target="$l3" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 2"] }
        - { level: error, marks: '<updateValue name="u5" target="$l5" newValue="$Q $Q3"/>', quotes: ["entry 1"] }
steps:
    - do: click
      name: u4
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (1, 2) | (1, 2), (1, 2) | (1, 2), (1, 2) | (1, 2), (3, 4) | (1, 2), (1, 2) | (1, 2), (1, 2)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1" target="$l1" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="u2" target="$l2" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="u3" target="$l3" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="u5" target="$l5" newValue="$Q $Q3"/>', quotes: ["entry 1"] }
              - { level: info, marks: '<updateValue name="u4" target="$l4" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 1"] }
    - do: click
      name: u6
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (1, 2) | (1, 2), (1, 2) | (1, 2), (1, 2) | (1, 2), (3, 4) | (1, 2), (1, 2) | (1, 2), (1, 2)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1" target="$l1" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="u2" target="$l2" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="u3" target="$l3" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="u5" target="$l5" newValue="$Q $Q3"/>', quotes: ["entry 1"] }
              - { level: info, marks: '<updateValue name="u4" target="$l4" newValue="(1,2,3) (5,6,7)"/>', quotes: ["entry 1"] }
              - { level: info, marks: '<updateValue name="u6" target="$l6" newValue="$nvl"/>', quotes: ["entry 1"] }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1\" target=\"$l1\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"u2\" target=\"$l2\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$l3\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"u5\" target=\"$l5\" newValue=\"$Q $Q3\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"u1\" target=\"$l1\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"u2\" target=\"$l2\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"u3\" target=\"$l3\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"u5\" target=\"$l5\" newValue=\"$Q $Q3\"/>" quoting ["entry 1"]'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"u1\" target=\"$l1\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 2 (click): no error at "<updateValue name=\"u2\" target=\"$l2\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 2 (click): no error at "<updateValue name=\"u3\" target=\"$l3\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 2 (click): no error at "<updateValue name=\"u5\" target=\"$l5\" newValue=\"$Q $Q3\"/>" quoting ["entry 1"]'
    cells:
        ref: "#4106"
        reason: "a list whose entries come from elsewhere is an arity error as a target"
        fails:
            - 'after the load: no error at "<updateValue name=\"u1\" target=\"$l1\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"u2\" target=\"$l2\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$l3\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"u5\" target=\"$l5\" newValue=\"$Q $Q3\"/>" quoting ["entry 1"]'
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u1\\\" target=\\\"$l1\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u2\\\" target=\\\"$l2\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u3\\\" target=\\\"$l3\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u5\\\" target=\\\"$l5\\\" newValue=\\\"$Q $Q3\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u4\\\" target=\\\"$l4\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u6\\\" target=\\\"$l6\\\" newValue=\\\"$nvl\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - 'after step 1 (click): no error at "<updateValue name=\"u1\" target=\"$l1\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"u2\" target=\"$l2\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"u3\" target=\"$l3\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"u5\" target=\"$l5\" newValue=\"$Q $Q3\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no info at "<updateValue name=\"u4\" target=\"$l4\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 1"]'
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u1\\\" target=\\\"$l1\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u2\\\" target=\\\"$l2\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u3\\\" target=\\\"$l3\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u5\\\" target=\\\"$l5\\\" newValue=\\\"$Q $Q3\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u4\\\" target=\\\"$l4\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u6\\\" target=\\\"$l6\\\" newValue=\\\"$nvl\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - 'after step 2 (click): no error at "<updateValue name=\"u1\" target=\"$l1\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 2 (click): no error at "<updateValue name=\"u2\" target=\"$l2\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 2 (click): no error at "<updateValue name=\"u3\" target=\"$l3\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 2"]'
            - 'after step 2 (click): no error at "<updateValue name=\"u5\" target=\"$l5\" newValue=\"$Q $Q3\"/>" quoting ["entry 1"]'
            - 'after step 2 (click): no info at "<updateValue name=\"u4\" target=\"$l4\" newValue=\"(1,2,3) (5,6,7)\"/>" quoting ["entry 1"]'
            - 'after step 2 (click): no info at "<updateValue name=\"u6\" target=\"$l6\" newValue=\"$nvl\"/>" quoting ["entry 1"]'
            - "after step 2 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u1\\\" target=\\\"$l1\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 2 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u2\\\" target=\\\"$l2\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 2 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u3\\\" target=\\\"$l3\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 2 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u5\\\" target=\\\"$l5\\\" newValue=\\\"$Q $Q3\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 2 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u4\\\" target=\\\"$l4\\\" newValue=\\\"(1,2,3) (5,6,7)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 2 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"u6\\\" target=\\\"$l6\\\" newValue=\\\"$nvl\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
```

```yaml case
name: arithmetic on tuples, typed or a newValue, is written as the coordinates it gives, or refused when it gives another number of them
doenetML: |
    <p name="p"><point name="P">(1,2)</point> | <vector name="V">(1,2)</vector> | $V.tail | <point name="One">3</point></p>
    <graph>
      <polygon name="poly" vertices="(1,2) (3,4) (5,7)"/>
      <list name="pl" type="point">(1,2) (3,4)</list>
    </graph>
    <p name="q">$poly.vertices | $pl</p>
    <updateValue name="uP" target="$P" newValue="$P+(1,1)"/>
    <updateValue name="uV" target="$V" newValue="2$V"/>
    <updateValue name="uHead" target="$V.head" newValue="$V.head+(1,1)"/>
    <updateValue name="uPoly" target="$poly.vertices[2]" newValue="$poly.vertices[2]+(1,1)"/>
    <updateValue name="uPl" target="$pl[1]" newValue="$pl[1]+(1,1)"/>
    <updateValue name="uPlWhole" target="$pl" newValue="(1,1)+(2,2) (1,2,3)"/>
    <mathInput name="iP">$P</mathInput> <mathInput name="iV">$V</mathInput> <mathInput name="iPl">$pl[2]</mathInput> <mathInput name="iTail">$V.tail</mathInput> <mathInput name="iOne">$One</mathInput>
expect:
    showsOf:
        - { name: p, shows: "(1,2) | (1,2) | (0,0) | 3" }
        - { name: q, shows: "(1, 2), (3, 4), (5, 7) | (1, 2), (3, 4)" }
steps:
    - do: click
      name: uP
      expect:
          showsOf:
              - { name: p, shows: "(2,3) | (1,2) | (0,0) | 3" }
              - { name: q, shows: "(1, 2), (3, 4), (5, 7) | (1, 2), (3, 4)" }
    - do: click
      name: uV
      expect:
          showsOf:
              - { name: p, shows: "(2,3) | (2,4) | (0,0) | 3" }
              - { name: q, shows: "(1, 2), (3, 4), (5, 7) | (1, 2), (3, 4)" }
    - do: click
      name: uHead
      expect:
          showsOf:
              - { name: p, shows: "(2,3) | (3,5) | (0,0) | 3" }
              - { name: q, shows: "(1, 2), (3, 4), (5, 7) | (1, 2), (3, 4)" }
    - do: click
      name: uPoly
      expect:
          showsOf:
              - { name: p, shows: "(2,3) | (3,5) | (0,0) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (1, 2), (3, 4)" }
    - do: click
      name: uPl
      expect:
          showsOf:
              - { name: p, shows: "(2,3) | (3,5) | (0,0) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (2, 3), (3, 4)" }
    - do: typeMath
      name: iP
      value: "2(3,4)"
      expect:
          showsOf:
              - { name: p, shows: "(6,8) | (3,5) | (0,0) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (2, 3), (3, 4)" }
    - do: typeMath
      name: iP
      value: "x(1,2)"
      expect:
          showsOf:
              - { name: p, shows: "(x, 2 x) | (3,5) | (0,0) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (2, 3), (3, 4)" }
    - do: typeMath
      name: iV
      value: "(1,1)+(2,2)"
      expect:
          showsOf:
              - { name: p, shows: "(x, 2 x) | (3,3) | (0,0) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (2, 3), (3, 4)" }
    - do: typeMath
      name: iPl
      value: "2(1,1)"
      expect:
          showsOf:
              - { name: p, shows: "(x, 2 x) | (3,3) | (0,0) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (2, 3), (2, 2)" }
    - do: typeMath
      name: iTail
      value: "(1,1)-(1,0)"
      expect:
          showsOf:
              - { name: p, shows: "(x, 2 x) | (3,3) | (0,1) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (2, 3), (2, 2)" }
    - do: click
      name: uPlWhole
      expect:
          showsOf:
              - { name: p, shows: "(x, 2 x) | (3,3) | (0,1) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (3, 3), (1, 2, 3)" }
    - do: typeMath
      name: iP
      value: "(1,2)+(1,2,3)"
      expect:
          showsOf:
              - { name: p, shows: "(x, 2 x) | (3,3) | (0,1) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (3, 3), (1, 2, 3)" }
    - do: typeMath
      name: iP
      value: "3(1,1,1)"
      expect:
          showsOf:
              - { name: p, shows: "(x, 2 x) | (3,3) | (0,1) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (3, 3), (1, 2, 3)" }
    - do: typeMath
      name: iOne
      value: "(1,2)+(3,4)"
      expect:
          showsOf:
              - { name: p, shows: "(x, 2 x) | (3,3) | (0,1) | 3" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (3, 3), (1, 2, 3)" }
    - do: typeMath
      name: iOne
      value: "4"
      expect:
          showsOf:
              - { name: p, shows: "(x, 2 x) | (3,3) | (0,1) | 4" }
              - { name: q, shows: "(1, 2), (4, 5), (5, 7) | (3, 3), (1, 2, 3)" }
expectedFailures:
    cells:
        ref: "#4098, #4857, #4850, #2989"
        reason: "a reference to a point or a vector in a newValue is an error; arithmetic typed or in a newValue is refused, or left as written in a list; an input bound to an entry of the list, or to a point of one coordinate, takes nothing"
        fails:
            - "after the load: unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after the load: unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after the load: unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after the load: unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after the load: unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 1 (click): p shows'
            - "after step 1 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 1 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 1 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 1 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 1 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 1 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 2 (click): p shows'
            - "after step 2 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 2 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 2 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 2 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 2 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 2 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 3 (click): p shows'
            - "after step 3 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 3 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 3 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 3 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 3 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 3 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 4 (click): p shows'
            - 'after step 4 (click): q shows'
            - "after step 4 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 4 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 4 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 4 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 4 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 4 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 5 (click): p shows'
            - 'after step 5 (click): q shows'
            - "after step 5 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 5 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 5 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 5 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 5 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 5 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 6 (typeMath): p shows'
            - 'after step 6 (typeMath): q shows'
            - "after step 6 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 6 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 6 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 6 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 6 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 6 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 7 (typeMath): p shows'
            - 'after step 7 (typeMath): q shows'
            - "after step 7 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 7 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 7 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 7 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 7 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 7 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 8 (typeMath): p shows'
            - 'after step 8 (typeMath): q shows'
            - "after step 8 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 8 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 8 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 8 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 8 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 8 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 9 (typeMath): p shows'
            - 'after step 9 (typeMath): q shows'
            - "after step 9 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 9 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 9 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 9 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 9 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 9 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 10 (typeMath): p shows'
            - 'after step 10 (typeMath): q shows'
            - "after step 10 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 10 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 10 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 10 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 10 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 10 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 11 (click): p shows'
            - 'after step 11 (click): q shows'
            - "after step 11 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 11 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 11 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 11 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 11 (click): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 11 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 12 (typeMath): p shows'
            - 'after step 12 (typeMath): q shows'
            - "after step 12 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 12 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 12 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 12 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 12 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 12 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 13 (typeMath): p shows'
            - 'after step 13 (typeMath): q shows'
            - "after step 13 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 13 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 13 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 13 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 13 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 13 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 14 (typeMath): p shows'
            - 'after step 14 (typeMath): q shows'
            - "after step 14 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 14 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 14 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 14 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 14 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 14 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 15 (typeMath): p shows'
            - 'after step 15 (typeMath): q shows'
            - "after step 15 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uP\\\" target=\\\"$P\\\" newValue=\\\"$P+(1,1)\\\"/>\": cannot parse math 'P': a reference inside math must name one cell"
            - "after step 15 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uV\\\" target=\\\"$V\\\" newValue=\\\"2$V\\\"/>\": cannot parse math 'V': a reference inside math must name one cell"
            - "after step 15 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uHead\\\" target=\\\"$V.head\\\" newValue=\\\"$V.head+(1,1)\\\"/>\": cannot parse math 'V.head': a reference inside math must name one cell"
            - "after step 15 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPoly\\\" target=\\\"$poly.vertices[2]\\\" newValue=\\\"$poly.vertices[2]+(1,1)\\\"/>\": cannot parse math 'poly.vertices': a reference inside math must name one cell"
            - "after step 15 (typeMath): unexpected error cells-bad-math at \"<updateValue name=\\\"uPl\\\" target=\\\"$pl[1]\\\" newValue=\\\"$pl[1]+(1,1)\\\"/>\": cannot parse math 'pl': a reference inside math must name one cell"
            - "after step 15 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iPl\\\">$pl[2]</mathInput>\": a request on 'iPl.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
```

```yaml case
name: arithmetic on tuples written to a list of vectors, to an entry, to its tail or to the whole list, is written as the coordinates it gives
doenetML: |
    <p name="p"><list name="vl" type="vector">(1,2) (3,4,5)</list> | <list name="vlc"><vector>(1,2)</vector><vector>(3,4,5)</vector></list></p>
    <p name="t">$vl[1].tail $vl[2].tail</p>
    <updateValue name="u" target="$vl[1]" newValue="(1,1)+(2,2)"/>
    <mathInput list name="iw">$vl</mathInput> <mathInput list name="iwc">$vlc</mathInput>
    <mathInput name="iTail">$vl[1].tail</mathInput>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4, 5) | (1, 2), (3, 4, 5)" }
        - { name: t, shows: "(0, 0) (0, 0, 0)" }
steps:
    - do: click
      name: u
      expect:
          showsOf:
              - { name: p, shows: "(3, 3), (3, 4, 5) | (1, 2), (3, 4, 5)" }
              - { name: t, shows: "(0, 0) (0, 0, 0)" }
    - do: typeMath
      name: iTail
      value: "(1,1)+(2,2)"
      expect:
          showsOf:
              - { name: p, shows: "(3, 3), (3, 4, 5) | (1, 2), (3, 4, 5)" }
              - { name: t, shows: "(3, 3) (0, 0, 0)" }
    - do: typeMath
      name: iw
      value: "2(1,1),(3,4,5)"
      expect:
          showsOf:
              - { name: p, shows: "(2, 2), (3, 4, 5) | (1, 2), (3, 4, 5)" }
    - do: typeMath
      name: iwc
      value: "(1,1)+(2,2),(3,4,5)"
      expect:
          showsOf:
              - { name: p, shows: "(2, 2), (3, 4, 5) | (3, 3), (3, 4, 5)" }
expectedFailures:
    cells:
        ref: "#4857, #2989, #4850"
        reason: "a sum or a multiple of tuples is refused, or a blank in a list input; a list of tags of different dimensions drops a third coordinate; an input bound to the tail takes nothing"
        fails:
            - 'after the load: unexpected warning cells-dropped-coordinate at "<list name=\"vlc\"><vector>(1,2)</vector><vector>(3,4,5)</vector></list>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<mathInput list name=\"iwc\">$vlc</mathInput>"'
            - 'after step 1 (click): p shows'
            - 'after step 1 (click): unexpected warning cells-dropped-coordinate at "<list name=\"vlc\"><vector>(1,2)</vector><vector>(3,4,5)</vector></list>"'
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$vl[1]\" newValue=\"(1,1)+(2,2)\"/>"'
            - 'after step 1 (click): unexpected error cells-arity-mismatch at "<mathInput list name=\"iwc\">$vlc</mathInput>"'
            - 'after step 2 (typeMath): p shows'
            - 'after step 2 (typeMath): t shows'
            - 'after step 2 (typeMath): unexpected warning cells-dropped-coordinate at "<list name=\"vlc\"><vector>(1,2)</vector><vector>(3,4,5)</vector></list>"'
            - 'after step 2 (typeMath): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$vl[1]\" newValue=\"(1,1)+(2,2)\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<mathInput list name=\"iwc\">$vlc</mathInput>"'
            - 'after step 3 (typeMath): p shows'
            - 'after step 3 (typeMath): unexpected warning cells-dropped-coordinate at "<list name=\"vlc\"><vector>(1,2)</vector><vector>(3,4,5)</vector></list>"'
            - 'after step 3 (typeMath): unexpected info doenet-w0223 at "<updateValue name=\"u\" target=\"$vl[1]\" newValue=\"(1,1)+(2,2)\"/>"'
            - 'after step 3 (typeMath): unexpected error cells-arity-mismatch at "<mathInput list name=\"iwc\">$vlc</mathInput>"'
            - 'after step 4 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue that the core API''s adapter translates'
```

```yaml case
name: 'an entry of a list of points, one of two coordinates and one of three, keeps its point''s dimension'
doenetML: |
    <graph name="g">
      <point name="P">(1,2)</point>
      <point name="Q">(3,4,5)</point>
    </graph>
    <setup><list name="l" type="point">$P $Q</list></setup>
    <graph><point name="A">$l[1]</point></graph>
    <mathInput name="i1">$l[1]</mathInput><mathInput name="i2">$l[2]</mathInput>
    <updateValue name="u1" target="$l[1]" newValue="(9,9)"/>
    <p name="b"><updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/> <updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/></p>
    <p name="p">$P $Q $P.numDimensions</p>
expect:
    showsOf:
        - { name: p, shows: "(1,2) (3,4,5) 2" }
        - { name: b, shows: "⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
        - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
steps:
    - do: typeMath
      name: i1
      value: "(7,8)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: typeMath
      name: i1
      value: "(6,6,0)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: typeMath
      name: i2
      value: "(6,6)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: typeMath
      name: i2
      value: "(6,6,6)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (6,6,6) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: p, shows: "(9,9) (6,6,6) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: drag
      name: A
      to: [-5, -6]
      expect:
          showsOf:
              - { name: p, shows: "(-5,-6) (6,6,6) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 5 (click): b shows'
            - 'after step 5 (click): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 5 (click): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 6 (drag): b shows'
            - 'after step 6 (drag): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 6 (drag): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
    cells:
        ref: "#4120, #4850"
        reason: "no error at load at the actions; an input bound to the entry has a warning at load and takes nothing"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$l[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$l[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 2 (typeMath): p shows'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$l[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 3 (typeMath): p shows'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$l[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 4 (typeMath): p shows'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$l[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 5 (click): p shows'
            - 'after step 5 (click): b shows'
            - 'after step 5 (click): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 5 (click): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - "after step 5 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 5 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$l[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 6 (drag): p shows'
            - 'after step 6 (drag): b shows'
            - 'after step 6 (drag): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 6 (drag): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - "after step 6 (drag): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 6 (drag): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$l[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'P.x', reaches it along more than one path, so the request could not land where it asks"
```

```yaml case
name: 'an entry of a collect, one of two coordinates and one of three, keeps its point''s dimension'
doenetML: |
    <graph name="g">
      <point name="P">(1,2)</point>
      <point name="Q">(3,4,5)</point>
    </graph>
    <setup><collect name="l" componentType="point" from="$g"/></setup>
    <graph><point name="A">$l[1]</point></graph>
    <mathInput name="i1">$l[1]</mathInput><mathInput name="i2">$l[2]</mathInput>
    <updateValue name="u1" target="$l[1]" newValue="(9,9)"/>
    <p name="b"><updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/> <updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/></p>
    <p name="p">$P $Q $P.numDimensions</p>
expect:
    showsOf:
        - { name: p, shows: "(1,2) (3,4,5) 2" }
        - { name: b, shows: "⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
        - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
steps:
    - do: typeMath
      name: i1
      value: "(7,8)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: typeMath
      name: i1
      value: "(6,6,0)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: typeMath
      name: i2
      value: "(6,6)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: typeMath
      name: i2
      value: "(6,6,6)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (6,6,6) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: p, shows: "(9,9) (6,6,6) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
    - do: drag
      name: A
      to: [-5, -6]
      expect:
          showsOf:
              - { name: p, shows: "(-5,-6) (6,6,6) 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$l[1]" newValue="(9,9,9)"/>' }
              - { level: error, marks: '<updateValue name="u2Two" target="$l[2]" newValue="(9,9)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 5 (click): b shows'
            - 'after step 5 (click): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 5 (click): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
            - 'after step 6 (drag): b shows'
            - 'after step 6 (drag): no error at "<updateValue name=\"u1Three\" target=\"$l[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 6 (drag): no error at "<updateValue name=\"u2Two\" target=\"$l[2]\" newValue=\"(9,9)\"/>"'
    cells:
        ref: "#4850, #4120"
        reason: "an index into the collect is an error in an input and as a target"
        fails:
            - "after the load: unexpected error cells-bad-math at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": cannot parse math 'l': a reference inside math names values of different shapes"
            - "after the load: unexpected error cells-bad-math at \"<mathInput name=\\\"i2\\\">$l[2]</mathInput>\": cannot parse math 'l': a reference inside math names values of different shapes"
            - "after the load: unexpected error cells-bad-math at \"<updateValue name=\\\"u1\\\" target=\\\"$l[1]\\\" newValue=\\\"(9,9)\\\"/>\": cannot parse math 'l': a reference inside math names values of different shapes"
            - 'after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue'
```

```yaml case
name: 'a drag of an entry of a list of vectors of two and three components keeps its vector''s dimension'
doenetML: |
    <p name="p"><vector name="V">(1,2)</vector> <vector name="W">(3,4,5)</vector></p>
    <graph><list name="vl" type="vector">$V $W</list></graph>
expect:
    showsOf:
        - { name: p, shows: "(1,2) (3,4,5)" }
steps:
    - do: drag
      name: vl[1]
      part: head
      to: [-5, -6]
      expect:
          showsOf:
              - { name: p, shows: "(-5,-6) (3,4,5)" }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the case runner's reference to an entry of the list names nothing in the headless adapter"
        fails:
            - 'after step 1 (drag): Error: "vl[1]" does not resolve: notFound'
    cells:
        ref: "#4856"
        reason: "the drag does nothing"
        fails:
            - 'after step 1 (drag): p shows'
```

```yaml case
name: 'a drag of an entry of a list of points of two and three coordinates keeps its point''s dimension'
doenetML: |
    <p name="p"><point name="P">(1,2)</point> <point name="Q">(3,4,5)</point></p>
    <graph><list name="pl" type="point">$P $Q</list></graph>
expect:
    showsOf:
        - { name: p, shows: "(1,2) (3,4,5)" }
steps:
    - do: drag
      name: pl[1]
      to: [-5, -6]
      expect:
          showsOf:
              - { name: p, shows: "(-5,-6) (3,4,5)" }
    - do: drag
      name: pl[2]
      to: [-7, -8]
      expect:
          showsOf:
              - { name: p, shows: "(-5,-6) (-7,-8,5)" }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the case runner's reference to an entry of the list names nothing in the headless adapter"
        fails:
            - 'after step 1 (drag): Error: "pl[1]" does not resolve: notFound'
```

```yaml case
name: an entry of a list of points written in it keeps its own dimension against an edit
doenetML: |
    <p name="p"><list name="pl" type="point">(1,2) (3,4,5)</list></p>
    <mathInput name="i1">$pl[1]</mathInput>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4, 5)" }
        - { name: i1, shows: "[(1,2)]" }
steps:
    - do: typeMath
      name: i1
      value: "(7,8)"
      expect:
          showsOf:
              - { name: p, shows: "(7, 8), (3, 4, 5)" }
              - { name: i1, shows: "[(7,8)]" }
    - do: typeMath
      name: i1
      value: "(6,6,0)"
      expect:
          showsOf:
              - { name: p, shows: "(7, 8), (3, 4, 5)" }
              - { name: i1, shows: "[(7,8)]" }
expectedFailures:
    cells:
        ref: "#4850"
        reason: "the input has a warning at load and takes nothing"
        fails:
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$pl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): i1 shows'
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$pl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 2 (typeMath): p shows'
            - 'after step 2 (typeMath): i1 shows'
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$pl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'pl.expr', reaches it along more than one path, so the request could not land where it asks"
```

```yaml case
name: an entry of a list of vectors written in it keeps its own dimension, through a reload
doenetML: |
    <p name="p"><list name="vl" type="vector">(1,2) $m</list></p>
    <math name="m">(3,4,5)</math>
    <mathInput name="i1">$vl[1]</mathInput><mathInput name="im">$m</mathInput>
    <updateValue name="u1" target="$vl[1]" newValue="(9,9)"/>
    <p name="b"><updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/></p>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4, 5)" }
        - { name: i1, shows: "[(1, 2)]" }
        - { name: b, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
steps:
    - do: typeMath
      name: i1
      value: "(7,8)"
      expect:
          showsOf:
              - { name: p, shows: "(7, 8), (3, 4, 5)" }
              - { name: i1, shows: "[(7, 8)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: typeMath
      name: i1
      value: "(6,6,0)"
      expect:
          showsOf:
              - { name: p, shows: "(7, 8), (3, 4, 5)" }
              - { name: i1, shows: "[(7, 8)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: typeMath
      name: i1
      value: "(5,5,3)"
      expect:
          showsOf:
              - { name: p, shows: "(7, 8), (3, 4, 5)" }
              - { name: i1, shows: "[(7, 8)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: p, shows: "(9, 9), (3, 4, 5)" }
              - { name: i1, shows: "[(9, 9)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: typeMath
      name: im
      value: "(3,4)"
      expect:
          showsOf:
              - { name: p, shows: "(9, 9), (3, 4)" }
              - { name: i1, shows: "[(9, 9)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "(9, 9), (3, 4)" }
              - { name: i1, shows: "[(9, 9)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: typeMath
      name: i1
      value: "(1,1,1)"
      expect:
          showsOf:
              - { name: p, shows: "(9, 9), (3, 4)" }
              - { name: i1, shows: "[(9, 9)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: typeMath
      name: i1
      value: "(2,2)"
      expect:
          showsOf:
              - { name: p, shows: "(2, 2), (3, 4)" }
              - { name: i1, shows: "[(2, 2)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 4 (click): b shows'
            - 'after step 4 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 5 (typeMath): b shows'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 6 (reload): b shows'
            - 'after step 6 (reload): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 7 (typeMath): b shows'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 8 (typeMath): b shows'
            - 'after step 8 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
    cells:
        ref: "#4120, #2989"
        reason: "no error at load at the action; an entry of three components from a math is blank, with an info"
        fails:
            - 'after the load: p shows'
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after the load: unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 1 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 2 (typeMath): p shows'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 2 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 3 (typeMath): p shows'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 3 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 4 (click): p shows'
            - 'after step 4 (click): b shows'
            - 'after step 4 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 4 (click): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 5 (typeMath): p shows'
            - 'after step 5 (typeMath): b shows'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 5 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 6 (reload): p shows'
            - 'after step 6 (reload): b shows'
            - 'after step 6 (reload): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 6 (reload): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 7 (typeMath): p shows'
            - 'after step 7 (typeMath): b shows'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 7 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
            - 'after step 8 (typeMath): p shows'
            - 'after step 8 (typeMath): b shows'
            - 'after step 8 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 8 (typeMath): unexpected info doenet-i0053 at \"$m\": `$m` holds 3 entries, not a pair: it gives no point's coordinates"
```

```yaml case
name: 'an entry of a list of vectors of two and three components keeps its vector''s dimension, dragged or edited, through a reload'
doenetML: |
    <graph>
      <vector name="V">(1,2)</vector>
      <vector name="W">(3,4,5)</vector>
    </graph>
    <graph><list name="vl" type="vector">$V $W</list></graph>
    <graph><vector name="A">$vl[1]</vector></graph>
    <mathInput name="i1">$vl[1]</mathInput><mathInput name="i2">$vl[2]</mathInput>
    <updateValue name="u1" target="$vl[1]" newValue="(9,9)"/>
    <p name="b"><updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/></p>
    <p name="p">$V $W</p>
expect:
    showsOf:
        - { name: p, shows: "(1,2) (3,4,5)" }
        - { name: i1, shows: "[(1,2)]" }
        - { name: b, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
steps:
    - do: typeMath
      name: i1
      value: "(7,8)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5)" }
              - { name: i1, shows: "[(7,8)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: typeMath
      name: i1
      value: "(6,6,0)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5)" }
              - { name: i1, shows: "[(7,8)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: typeMath
      name: i1
      value: "(5,5,3)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5)" }
              - { name: i1, shows: "[(7,8)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: typeMath
      name: i2
      value: "(6,6)"
      expect:
          showsOf:
              - { name: p, shows: "(7,8) (3,4,5)" }
              - { name: i1, shows: "[(7,8)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: p, shows: "(9,9) (3,4,5)" }
              - { name: i1, shows: "[(9,9)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: drag
      name: A
      part: head
      to: [-2, -3]
      expect:
          showsOf:
              - { name: p, shows: "(-2,-3) (3,4,5)" }
              - { name: i1, shows: "[(-2,-3)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "(-2,-3) (3,4,5)" }
              - { name: i1, shows: "[(-2,-3)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
    - do: typeMath
      name: i1
      value: "(1,1)"
      expect:
          showsOf:
              - { name: p, shows: "(1,1) (3,4,5)" }
              - { name: i1, shows: "[(1,1)]" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1]" newValue="(9,9,9)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 5 (click): b shows'
            - 'after step 5 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 6 (drag): b shows'
            - 'after step 6 (drag): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 7 (reload): b shows'
            - 'after step 7 (reload): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - 'after step 8 (typeMath): b shows'
            - 'after step 8 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
    cells:
        ref: "#4120, #4850"
        reason: "no error at load at the action; the inputs have a warning at load and take nothing"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$vl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$vl[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): i1 shows'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$vl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$vl[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 2 (typeMath): p shows'
            - 'after step 2 (typeMath): i1 shows'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$vl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$vl[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 3 (typeMath): p shows'
            - 'after step 3 (typeMath): i1 shows'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$vl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$vl[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 4 (typeMath): p shows'
            - 'after step 4 (typeMath): i1 shows'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$vl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$vl[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 5 (click): b shows'
            - 'after step 5 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 5 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$vl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 5 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$vl[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 6 (drag): b shows'
            - 'after step 6 (drag): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 6 (drag): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$vl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 6 (drag): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$vl[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 7 (reload): b shows'
            - 'after step 7 (reload): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 7 (reload): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$vl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 7 (reload): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$vl[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 8 (typeMath): p shows'
            - 'after step 8 (typeMath): i1 shows'
            - 'after step 8 (typeMath): b shows'
            - 'after step 8 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1]\" newValue=\"(9,9,9)\"/>"'
            - "after step 8 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$vl[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 8 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$vl[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
```

```yaml case
name: a list of points written in it takes entries of other dimensions set as a whole, by an updateValue or a list input, and each entry then keeps its own, through a reload
doenetML: |
    <p name="p"><list name="l" type="point">(1,2) (3,4)</list></p>
    <updateValue name="u3" target="$l" newValue="(1,2,3) (4,5,6)"/>
    <updateValue name="uMixed" target="$l" newValue="(7,8,9) (1,1) 2"/>
    <mathInput name="nv" prefill="(5,5)"/><updateValue name="u1Two" target="$l[1]" newValue="$nv"/>
    <mathInput list name="mi">$l</mathInput>
    <mathInput name="i1">$l[1]</mathInput>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4)" }
steps:
    - do: click
      name: u3
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (4, 5, 6)" }
    - do: typeMath
      name: i1
      value: "(5,5)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (4, 5, 6)" }
    - do: typeMath
      name: mi
      value: "(1,2),(3,4)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4)" }
    - do: click
      name: uMixed
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (1, 1), 2" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (1, 1), 2" }
    - do: typeMath
      name: i1
      value: "(4,4)"
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (1, 1), 2" }
    - do: typeMath
      name: mi
      value: "(1,2,3),(3,4,5)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (3, 4, 5)" }
    - do: click
      name: u1Two
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (3, 4, 5)" }
          diagnostics:
              - { level: info, marks: '<updateValue name="u1Two" target="$l[1]" newValue="$nv"/>' }
expectedFailures:
    cells:
        ref: "#4850"
        reason: "the input bound to an entry has a warning at load"
        fails:
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 1 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 4 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 5 (reload): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 6 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 7 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 8 (click): unexpected warning cells-request-reaches-its-source-twice at "<mathInput name=\"i1\">$l[1]</mathInput>"'
```

```yaml case
name: a list of vectors written in it takes entries of other dimensions set as a whole, by an updateValue or a list input, and each entry then keeps its own, through a reload
doenetML: |
    <p name="p"><list name="l" type="vector">(1,2) (3,4)</list></p>
    <updateValue name="u3" target="$l" newValue="(1,2,3) (4,5,6)"/>
    <updateValue name="uMixed" target="$l" newValue="(7,8,9) (1,1) 2"/>
    <mathInput name="nv" prefill="(5,5)"/><updateValue name="u1Two" target="$l[1]" newValue="$nv"/>
    <mathInput list name="mi">$l</mathInput>
    <mathInput name="i1">$l[1]</mathInput>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4)" }
steps:
    - do: click
      name: u3
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (4, 5, 6)" }
    - do: typeMath
      name: i1
      value: "(5,5)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (4, 5, 6)" }
    - do: typeMath
      name: mi
      value: "(1,2),(3,4)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4)" }
    - do: click
      name: uMixed
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (1, 1), 2" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (1, 1), 2" }
    - do: typeMath
      name: i1
      value: "(4,4)"
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (1, 1), 2" }
    - do: typeMath
      name: mi
      value: "(1,2,3),(3,4,5)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (3, 4, 5)" }
    - do: click
      name: u1Two
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (3, 4, 5)" }
          diagnostics:
              - { level: info, marks: '<updateValue name="u1Two" target="$l[1]" newValue="$nv"/>' }
expectedFailures:
    cells:
        ref: "#4850"
        reason: "the input bound to an entry has a warning at load"
        fails:
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 1 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 4 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 5 (reload): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 6 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 7 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$l[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'l.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 8 (click): unexpected warning cells-request-reaches-its-source-twice at "<mathInput name=\"i1\">$l[1]</mathInput>"'
```

```yaml case
name: once a list of points written in it is set to points of three coordinates, an action giving an entry two is refused, with an info
doenetML: |
    <p name="p"><list name="l" type="point">(1,2) (3,4)</list></p>
    <updateValue name="u3" target="$l" newValue="(1,2,3) (4,5,6)"/>
    <updateValue name="u" target="$l[1]" newValue="(5,5)"/>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4)" }
steps:
    - do: click
      name: u
      expect:
          showsOf:
              - { name: p, shows: "(5, 5), (3, 4)" }
    - do: click
      name: u3
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (4, 5, 6)" }
    - do: click
      name: u
      expect:
          showsOf:
              - { name: p, shows: "(1, 2, 3), (4, 5, 6)" }
          diagnostics:
              - { level: info, marks: '<updateValue name="u" target="$l[1]" newValue="(5,5)"/>' }
expectedFailures:
    js:
        ref: "#4867"
        reason: "a warning, not an info"
        fails:
            - 'after step 3 (click): no info at "<updateValue name=\"u\" target=\"$l[1]\" newValue=\"(5,5)\"/>"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u\" target=\"$l[1]\" newValue=\"(5,5)\"/>"'
```

```yaml case
name: once a list of vectors written in it is set as a whole, the tail of an entry still takes a change, from an action or an input
doenetML: |
    <p name="p"><list name="l" type="vector">(1,2) (3,4)</list> | $l[1].tail</p>
    <mathInput name="mi">$l[1].tail</mathInput>
    <updateValue name="t" target="$l[1].tail" newValue="(1,1)"/>
    <updateValue name="u" target="$l" newValue="(5,6) (7,8)"/>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4) | (0, 0)" }
steps:
    - do: click
      name: u
      expect:
          showsOf:
              - { name: p, shows: "(5, 6), (7, 8) | (0, 0)" }
    - do: click
      name: t
      expect:
          showsOf:
              - { name: p, shows: "(5, 6), (7, 8) | (1, 1)" }
    - do: typeMath
      name: mi
      value: "(2,2)"
      expect:
          showsOf:
              - { name: p, shows: "(5, 6), (7, 8) | (2, 2)" }
expectedFailures:
    js:
        ref: "#4866"
        reason: "the tail takes nothing once the list is set"
        fails:
            - 'after step 2 (click): p shows'
            - 'after step 3 (typeMath): p shows'
    cells:
        ref: "#4850"
        reason: "the tail of an entry never takes a change"
        fails:
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"t\" target=\"$l[1].tail\" newValue=\"(1,1)\"/>"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"t\" target=\"$l[1].tail\" newValue=\"(1,1)\"/>"'
            - 'after step 2 (click): p shows'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"t\" target=\"$l[1].tail\" newValue=\"(1,1)\"/>"'
            - 'after step 3 (typeMath): p shows'
            - 'after step 3 (typeMath): unexpected warning doenet-w0223 at "<updateValue name=\"t\" target=\"$l[1].tail\" newValue=\"(1,1)\"/>"'
```

```yaml case
name: 'a list whose points come from elsewhere, set to an entry of another dimension, keeps every one: an error at load, or an info when clicked where an input gives the point''s coordinates'
doenetML: |
    <point name="P">(1,2)</point><point name="Q">(3,4)</point>
    <mathInput name="mPmi">(1,2)</mathInput><point name="Pmi" coords="$mPmi"/>
    <p name="p"><list name="l1" type="point">$P $Q</list> | <list name="l2" type="point">$P (3,4)</list> | <list name="l3" type="point"><point>(1,2)</point><point>(3,4)</point></list> | <list name="l4" type="point">$Pmi $Q</list> | <list name="l5" type="point">$P.coords $Q</list> | <list name="l6">$P $Q</list></p>
    <p name="b">
      <updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>
      <updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>
      <updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>
      <updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>
      <updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>
      <updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>
      <updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>
      <updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>
      <updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>
      <updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>
      <updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>
    </p>
    <updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>
    <updateValue name="s1" target="$l1" newValue="(7,8) (5,6)"/>
    <updateValue name="s2" target="$l2" newValue="(7,9) (5,7)"/>
    <updateValue name="s3" target="$l3" newValue="(6,8) (4,6)"/>
    <updateValue name="s4" target="$l4" newValue="(4,8) (4,7)"/>
    <updateValue name="s5" target="$l5" newValue="(2,8) (3,7)"/>
    <updateValue name="s6" target="$l6" newValue="(2,9) (3,9)"/>
    <mathInput list name="i1">$l1</mathInput>
    <mathInput list name="i2">$l2</mathInput>
    <mathInput list name="i3">$l3</mathInput>
    <mathInput list name="i4">$l4</mathInput>
    <mathInput list name="i5">$l5</mathInput>
    <mathInput list name="i6">$l6</mathInput>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4)" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
        - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
        - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
        - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
        - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
        - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
        - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
        - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
        - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
        - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
        - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
steps:
    - do: click
      name: a4
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: typeMath
      name: i1
      value: "(9,9,9),(8,8)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: typeMath
      name: i2
      value: "(9,9,9),(8,8)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: typeMath
      name: i3
      value: "(9,9,9),(8,8)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: typeMath
      name: i4
      value: "(9,9,9),(8,8)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: typeMath
      name: i5
      value: "(9,9,9),(8,8)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: typeMath
      name: i6
      value: "(9,9,9),(8,8)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: click
      name: s1
      expect:
          showsOf:
              - { name: p, shows: "(7, 8), (5, 6) | (7, 8), (3, 4) | (1, 2), (3, 4) | (1, 2), (5, 6) | (7, 8), (5, 6) | (7, 8), (5, 6)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: click
      name: s2
      expect:
          showsOf:
              - { name: p, shows: "(7, 9), (5, 6) | (7, 9), (5, 7) | (1, 2), (3, 4) | (1, 2), (5, 6) | (7, 9), (5, 6) | (7, 9), (5, 6)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: click
      name: s3
      expect:
          showsOf:
              - { name: p, shows: "(7, 9), (5, 6) | (7, 9), (5, 7) | (6, 8), (4, 6) | (1, 2), (5, 6) | (7, 9), (5, 6) | (7, 9), (5, 6)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: click
      name: s4
      expect:
          showsOf:
              - { name: p, shows: "(7, 9), (4, 7) | (7, 9), (5, 7) | (6, 8), (4, 6) | (4, 8), (4, 7) | (7, 9), (4, 7) | (7, 9), (4, 7)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: click
      name: s5
      expect:
          showsOf:
              - { name: p, shows: "(2, 8), (3, 7) | (2, 8), (5, 7) | (6, 8), (4, 6) | (4, 8), (3, 7) | (2, 8), (3, 7) | (2, 8), (3, 7)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
    - do: click
      name: s6
      expect:
          showsOf:
              - { name: p, shows: "(2, 9), (3, 9) | (2, 9), (5, 7) | (6, 8), (4, 6) | (4, 8), (3, 9) | (2, 9), (3, 9) | (2, 9), (3, 9)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a3" target="$l3" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a5" target="$l5" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a6" target="$l6" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b3" target="$l3" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b4" target="$l4" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b5" target="$l5" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b6" target="$l6" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: info, marks: '<updateValue name="a4" target="$l4" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 5 (typeMath): b shows'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 6 (typeMath): b shows'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 7 (typeMath): b shows'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 7 (typeMath): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 8 (click): b shows'
            - 'after step 8 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 8 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 8 (click): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 8 (click): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 8 (click): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 8 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 8 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 8 (click): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 8 (click): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 8 (click): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 8 (click): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 9 (click): b shows'
            - 'after step 9 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 9 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 9 (click): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 9 (click): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 9 (click): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 9 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 9 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 9 (click): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 9 (click): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 9 (click): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 9 (click): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 10 (click): b shows'
            - 'after step 10 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 10 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 10 (click): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 10 (click): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 10 (click): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 10 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 10 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 10 (click): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 10 (click): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 10 (click): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 10 (click): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 11 (click): b shows'
            - 'after step 11 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 11 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 11 (click): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 11 (click): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 11 (click): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 11 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 11 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 11 (click): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 11 (click): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 11 (click): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 11 (click): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 12 (click): b shows'
            - 'after step 12 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 12 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 12 (click): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 12 (click): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 12 (click): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 12 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 12 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 12 (click): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 12 (click): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 12 (click): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 12 (click): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 13 (click): b shows'
            - 'after step 13 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 13 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 13 (click): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 13 (click): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 13 (click): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 13 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 13 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 13 (click): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 13 (click): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 13 (click): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 13 (click): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
    cells:
        ref: "#4106"
        reason: "a list whose entries come from elsewhere is an arity error as a target and in a list input"
        fails:
            - 'after the load: no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a1\\\" target=\\\"$l1\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a2\\\" target=\\\"$l2\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a3\\\" target=\\\"$l3\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a5\\\" target=\\\"$l5\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a6\\\" target=\\\"$l6\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b1\\\" target=\\\"$l1\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b2\\\" target=\\\"$l2\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b3\\\" target=\\\"$l3\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b4\\\" target=\\\"$l4\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b5\\\" target=\\\"$l5\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b6\\\" target=\\\"$l6\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a4\\\" target=\\\"$l4\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"s1\\\" target=\\\"$l1\\\" newValue=\\\"(7,8) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"s2\" target=\"$l2\" newValue=\"(7,9) (5,7)\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"s3\" target=\"$l3\" newValue=\"(6,8) (4,6)\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"s4\" target=\"$l4\" newValue=\"(4,8) (4,7)\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"s5\" target=\"$l5\" newValue=\"(2,8) (3,7)\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"s6\" target=\"$l6\" newValue=\"(2,9) (3,9)\"/>"'
            - "after the load: unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i1\\\">$l1</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i2\\\">$l2</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i3\\\">$l3</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i4\\\">$l4</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i5\\\">$l5</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i6\\\">$l6</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - 'after step 1 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"a3\" target=\"$l3\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"a5\" target=\"$l5\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"a6\" target=\"$l6\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b3\" target=\"$l3\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b4\" target=\"$l4\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b5\" target=\"$l5\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no error at "<updateValue name=\"b6\" target=\"$l6\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (click): no info at "<updateValue name=\"a4\" target=\"$l4\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a1\\\" target=\\\"$l1\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a2\\\" target=\\\"$l2\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a3\\\" target=\\\"$l3\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a5\\\" target=\\\"$l5\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a6\\\" target=\\\"$l6\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b1\\\" target=\\\"$l1\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b2\\\" target=\\\"$l2\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b3\\\" target=\\\"$l3\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b4\\\" target=\\\"$l4\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b5\\\" target=\\\"$l5\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b6\\\" target=\\\"$l6\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a4\\\" target=\\\"$l4\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<updateValue name=\\\"s1\\\" target=\\\"$l1\\\" newValue=\\\"(7,8) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - 'after step 1 (click): unexpected error cells-arity-mismatch at "<updateValue name=\"s2\" target=\"$l2\" newValue=\"(7,9) (5,7)\"/>"'
            - 'after step 1 (click): unexpected error cells-arity-mismatch at "<updateValue name=\"s3\" target=\"$l3\" newValue=\"(6,8) (4,6)\"/>"'
            - 'after step 1 (click): unexpected error cells-arity-mismatch at "<updateValue name=\"s4\" target=\"$l4\" newValue=\"(4,8) (4,7)\"/>"'
            - 'after step 1 (click): unexpected error cells-arity-mismatch at "<updateValue name=\"s5\" target=\"$l5\" newValue=\"(2,8) (3,7)\"/>"'
            - 'after step 1 (click): unexpected error cells-arity-mismatch at "<updateValue name=\"s6\" target=\"$l6\" newValue=\"(2,9) (3,9)\"/>"'
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i1\\\">$l1</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i2\\\">$l2</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i3\\\">$l3</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i4\\\">$l4</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i5\\\">$l5</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after step 1 (click): unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i6\\\">$l6</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - 'after step 2 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue'
```

```yaml case
name: 'a list whose vectors come from elsewhere, set to an entry of another dimension, keeps every one: an error at load'
doenetML: |
    <vector name="V">(1,2)</vector><p name="v0"><list name="vl0" type="vector">(1,2) (9,9)</list></p>
    <p name="p"><list name="l1" type="vector">$V (3,4)</list> | <list name="l2" type="vector">$vl0[1] (3,4)</list></p>
    <p name="b">
      <updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>
      <updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>
      <updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>
      <updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>
    </p>
    <updateValue name="s1" target="$l1" newValue="(7,8) (5,6)"/>
    <updateValue name="s2" target="$l2" newValue="(7,8) (5,6)"/>
    <mathInput list name="i1">$l1</mathInput>
    <mathInput list name="i2">$l2</mathInput>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4)" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
        - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
        - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
        - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
steps:
    - do: typeMath
      name: i1
      value: "(9,9,9),(8,8)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
    - do: typeMath
      name: i2
      value: "(9,9,9),(8,8)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
    - do: click
      name: s1
      expect:
          showsOf:
              - { name: p, shows: "(7, 8), (5, 6) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
    - do: click
      name: s2
      expect:
          showsOf:
              - { name: p, shows: "(7, 8), (5, 6) | (7, 8), (5, 6)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="a1" target="$l1" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="a2" target="$l2" newValue="(1,2,3) (5,6)"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="b1" target="$l1" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
              - { level: error, marks: '<updateValue name="b2" target="$l2" newValue="(5,6) (1,2,3)"/>', quotes: ["entry 2"] }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 3 (click): b shows'
            - 'after step 3 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 3 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 3 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 3 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 4 (click): b shows'
            - 'after step 4 (click): no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 4 (click): no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after step 4 (click): no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after step 4 (click): no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
    cells:
        ref: "#4106"
        reason: "a list whose entries come from elsewhere is an arity error as a target and in a list input"
        fails:
            - 'after the load: no error at "<updateValue name=\"a1\" target=\"$l1\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"a2\" target=\"$l2\" newValue=\"(1,2,3) (5,6)\"/>" quoting ["entry 1"]'
            - 'after the load: no error at "<updateValue name=\"b1\" target=\"$l1\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - 'after the load: no error at "<updateValue name=\"b2\" target=\"$l2\" newValue=\"(5,6) (1,2,3)\"/>" quoting ["entry 2"]'
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a1\\\" target=\\\"$l1\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"a2\\\" target=\\\"$l2\\\" newValue=\\\"(1,2,3) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b1\\\" target=\\\"$l1\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"b2\\\" target=\\\"$l2\\\" newValue=\\\"(5,6) (1,2,3)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"s1\\\" target=\\\"$l1\\\" newValue=\\\"(7,8) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<updateValue name=\\\"s2\\\" target=\\\"$l2\\\" newValue=\\\"(7,8) (5,6)\\\"/>\": prop 'target' of <updateValue> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i1\\\">$l1</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - "after the load: unexpected error cells-arity-mismatch at \"<mathInput list name=\\\"i2\\\">$l2</mathInput>\": prop 'expr' of <mathInput> expects 1 cell(s) but the reference supplies 4"
            - 'after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue'
```

```yaml case
name: 'an extend of an entry of a list of vectors from text keeps the entry''s dimension, written whole or by its displacement'
doenetML: |
    <p name="v"><list name="vl" type="vector">(1,2) (3,4,5)</list></p>
    <vector name="S" extend="$vl[1]"/><vector name="S2" extend="$S"/>
    <mathInput name="iS">$S</mathInput><mathInput name="iSd">$S.displacement</mathInput>
    <p name="b"><updateValue name="u3" target="$S2" newValue="(7,8,9)"/></p>
    <updateValue name="u2" target="$S2" newValue="(7,8)"/>
expect:
    showsOf:
        - { name: v, shows: "(1, 2), (3, 4, 5)" }
        - { name: S, shows: "(1, 2)" }
        - { name: b, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
steps:
    - do: typeMath
      name: iSd
      value: "(3,3,3)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 2), (3, 4, 5)" }
              - { name: S, shows: "(1, 2)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
    - do: typeMath
      name: iS
      value: "(4,4,4)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 2), (3, 4, 5)" }
              - { name: S, shows: "(1, 2)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
    - do: typeMath
      name: iSd
      value: "(3,3,0)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 2), (3, 4, 5)" }
              - { name: S, shows: "(1, 2)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
    - do: typeMath
      name: iSd
      value: "(3,3)"
      expect:
          showsOf:
              - { name: v, shows: "(3, 3), (3, 4, 5)" }
              - { name: S, shows: "(3, 3)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
    - do: click
      name: u2
      expect:
          showsOf:
              - { name: v, shows: "(7, 8), (3, 4, 5)" }
              - { name: S, shows: "(7, 8)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 5 (click): b shows'
            - 'after step 5 (click): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
    cells:
        ref: "#4120, #4850"
        reason: "no error at load at the action; the inputs have a warning at load and take nothing"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 4 (typeMath): v shows'
            - 'after step 4 (typeMath): S shows'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 5 (click): b shows'
            - 'after step 5 (click): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 5 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 5 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
```

```yaml case
name: 'an extend of an entry of a list of vectors from a vector keeps the entry''s dimension, written whole or by its displacement'
doenetML: |
    <vector name="V">(1,2)</vector>
    <p name="v"><list name="vl" type="vector">$V (3,4,5)</list></p>
    <vector name="S" extend="$vl[1]"/><vector name="S2" extend="$S"/>
    <mathInput name="iS">$S</mathInput><mathInput name="iSd">$S.displacement</mathInput>
    <p name="b"><updateValue name="u3" target="$S2" newValue="(7,8,9)"/></p>
    <updateValue name="u2" target="$S2" newValue="(7,8)"/>
expect:
    showsOf:
        - { name: v, shows: "(1, 2), (3, 4, 5)" }
        - { name: S, shows: "(1, 2)" }
        - { name: b, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
steps:
    - do: typeMath
      name: iSd
      value: "(3,3,3)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 2), (3, 4, 5)" }
              - { name: S, shows: "(1, 2)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
    - do: typeMath
      name: iS
      value: "(4,4,4)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 2), (3, 4, 5)" }
              - { name: S, shows: "(1, 2)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
    - do: typeMath
      name: iSd
      value: "(3,3,0)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 2), (3, 4, 5)" }
              - { name: S, shows: "(1, 2)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
    - do: typeMath
      name: iSd
      value: "(3,3)"
      expect:
          showsOf:
              - { name: v, shows: "(3, 3), (3, 4, 5)" }
              - { name: S, shows: "(3, 3)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
    - do: click
      name: u2
      expect:
          showsOf:
              - { name: v, shows: "(7, 8), (3, 4, 5)" }
              - { name: S, shows: "(7, 8)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$S2" newValue="(7,8,9)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - 'after step 5 (click): b shows'
            - 'after step 5 (click): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
    cells:
        ref: "#4120, #4850"
        reason: "no error at load at the action; the inputs have a warning at load and take nothing"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 4 (typeMath): v shows'
            - 'after step 4 (typeMath): S shows'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 5 (click): b shows'
            - 'after step 5 (click): no error at "<updateValue name=\"u3\" target=\"$S2\" newValue=\"(7,8,9)\"/>"'
            - "after step 5 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iS\\\">$S</mathInput>\": a request on 'iS.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
            - "after step 5 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iSd\\\">$S.displacement</mathInput>\": a request on 'iSd.value' is refused: the value it would write, 'V.x', reaches it along more than one path, so the request could not land where it asks"
```

```yaml case
name: 'a vector whose content or displacement is an entry of a list of vectors has the entry''s dimension'
doenetML: |
    <p name="v"><list name="vl" type="vector">(1,2) (3,4,5)</list> | <list name="wl" type="vector">(1,2) (3,4,5)</list></p>
    <p name="p"><vector name="A">$vl[1]</vector> <vector name="B" displacement="$wl[1]"/> <vector name="L" displacement="(1,2,0)"/></p>
    <mathInput name="iA">$A</mathInput><mathInput name="iB">$B</mathInput>
    <updateValue name="u2" target="$A" newValue="(7,8)"/><updateValue name="w2" target="$B" newValue="(7,8)"/>
    <p name="b"><updateValue name="u3" target="$A" newValue="(7,8,9)"/> <updateValue name="u20" target="$A" newValue="(6,6,0)"/> <updateValue name="w3" target="$B" newValue="(7,8,9)"/> <updateValue name="w20" target="$B" newValue="(6,6,0)"/> <updateValue name="uL" target="$L" newValue="(7,8)"/></p>
expect:
    showsOf:
        - { name: v, shows: "(1, 2), (3, 4, 5) | (1, 2), (3, 4, 5)" }
        - { name: p, shows: "(1, 2) (1, 2) (1, 2, 0)" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u3" target="$A" newValue="(7,8,9)"/>' }
        - { level: error, marks: '<updateValue name="u20" target="$A" newValue="(6,6,0)"/>' }
        - { level: error, marks: '<updateValue name="w3" target="$B" newValue="(7,8,9)"/>' }
        - { level: error, marks: '<updateValue name="w20" target="$B" newValue="(6,6,0)"/>' }
        - { level: error, marks: '<updateValue name="uL" target="$L" newValue="(7,8)"/>' }
steps:
    - do: click
      name: u2
      expect:
          showsOf:
              - { name: v, shows: "(7, 8), (3, 4, 5) | (1, 2), (3, 4, 5)" }
              - { name: p, shows: "(7, 8) (1, 2) (1, 2, 0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$A" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="u20" target="$A" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="w3" target="$B" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="w20" target="$B" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="uL" target="$L" newValue="(7,8)"/>' }
    - do: typeMath
      name: iA
      value: "(4,4,4)"
      expect:
          showsOf:
              - { name: v, shows: "(7, 8), (3, 4, 5) | (1, 2), (3, 4, 5)" }
              - { name: p, shows: "(7, 8) (1, 2) (1, 2, 0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$A" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="u20" target="$A" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="w3" target="$B" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="w20" target="$B" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="uL" target="$L" newValue="(7,8)"/>' }
    - do: typeMath
      name: iA
      value: "(4,4)"
      expect:
          showsOf:
              - { name: v, shows: "(4, 4), (3, 4, 5) | (1, 2), (3, 4, 5)" }
              - { name: p, shows: "(4, 4) (1, 2) (1, 2, 0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$A" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="u20" target="$A" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="w3" target="$B" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="w20" target="$B" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="uL" target="$L" newValue="(7,8)"/>' }
    - do: click
      name: w2
      expect:
          showsOf:
              - { name: v, shows: "(4, 4), (3, 4, 5) | (7, 8), (3, 4, 5)" }
              - { name: p, shows: "(4, 4) (7, 8) (1, 2, 0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$A" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="u20" target="$A" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="w3" target="$B" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="w20" target="$B" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="uL" target="$L" newValue="(7,8)"/>' }
    - do: typeMath
      name: iB
      value: "(4,4,4)"
      expect:
          showsOf:
              - { name: v, shows: "(4, 4), (3, 4, 5) | (7, 8), (3, 4, 5)" }
              - { name: p, shows: "(4, 4) (7, 8) (1, 2, 0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$A" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="u20" target="$A" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="w3" target="$B" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="w20" target="$B" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="uL" target="$L" newValue="(7,8)"/>' }
    - do: typeMath
      name: iB
      value: "(4,4)"
      expect:
          showsOf:
              - { name: v, shows: "(4, 4), (3, 4, 5) | (4, 4), (3, 4, 5)" }
              - { name: p, shows: "(4, 4) (4, 4) (1, 2, 0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u3" target="$A" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="u20" target="$A" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="w3" target="$B" newValue="(7,8,9)"/>' }
              - { level: error, marks: '<updateValue name="w20" target="$B" newValue="(6,6,0)"/>' }
              - { level: error, marks: '<updateValue name="uL" target="$L" newValue="(7,8)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after the load: no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after the load: no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - 'after step 4 (click): b shows'
            - 'after step 4 (click): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 4 (click): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 4 (click): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 4 (click): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 4 (click): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - 'after step 5 (typeMath): b shows'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - 'after step 6 (typeMath): b shows'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
    cells:
        ref: "#4120, #4850"
        reason: "no error at load at the actions; the inputs have a warning at load and take nothing"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after the load: no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after the load: no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iA\\\">$A</mathInput>\": a request on 'iA.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iB\\\">$B</mathInput>\": a request on 'iB.value' is refused: the value it would write, 'wl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - "after step 1 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iA\\\">$A</mathInput>\": a request on 'iA.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 1 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iB\\\">$B</mathInput>\": a request on 'iB.value' is refused: the value it would write, 'wl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iA\\\">$A</mathInput>\": a request on 'iA.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iB\\\">$B</mathInput>\": a request on 'iB.value' is refused: the value it would write, 'wl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 3 (typeMath): v shows'
            - 'after step 3 (typeMath): p shows'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iA\\\">$A</mathInput>\": a request on 'iA.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iB\\\">$B</mathInput>\": a request on 'iB.value' is refused: the value it would write, 'wl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 4 (click): v shows'
            - 'after step 4 (click): p shows'
            - 'after step 4 (click): b shows'
            - 'after step 4 (click): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 4 (click): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 4 (click): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 4 (click): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 4 (click): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - "after step 4 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iA\\\">$A</mathInput>\": a request on 'iA.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 4 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iB\\\">$B</mathInput>\": a request on 'iB.value' is refused: the value it would write, 'wl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 5 (typeMath): v shows'
            - 'after step 5 (typeMath): p shows'
            - 'after step 5 (typeMath): b shows'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - "after step 5 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iA\\\">$A</mathInput>\": a request on 'iA.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 5 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iB\\\">$B</mathInput>\": a request on 'iB.value' is refused: the value it would write, 'wl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 6 (typeMath): v shows'
            - 'after step 6 (typeMath): p shows'
            - 'after step 6 (typeMath): b shows'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"u3\" target=\"$A\" newValue=\"(7,8,9)\"/>"'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"u20\" target=\"$A\" newValue=\"(6,6,0)\"/>"'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"w3\" target=\"$B\" newValue=\"(7,8,9)\"/>"'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"w20\" target=\"$B\" newValue=\"(6,6,0)\"/>"'
            - 'after step 6 (typeMath): no error at "<updateValue name=\"uL\" target=\"$L\" newValue=\"(7,8)\"/>"'
            - "after step 6 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iA\\\">$A</mathInput>\": a request on 'iA.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 6 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"iB\\\">$B</mathInput>\": a request on 'iB.value' is refused: the value it would write, 'wl.expr', reaches it along more than one path, so the request could not land where it asks"
```

```yaml case
name: 'the tail of an entry of a list of vectors keeps the entry''s dimension'
doenetML: |
    <vector name="V">(1,2)</vector>
    <setup><list name="vl" type="vector">$V (3,4,5) (6,7)</list></setup>
    <p name="b"><updateValue name="u1Three" target="$vl[1].tail" newValue="(1,2,3)"/> <updateValue name="u1Zero" target="$vl[1].tail" newValue="(2,2,0)"/> <updateValue name="u3Three" target="$vl[3].tail" newValue="(1,1,1)"/></p>
    <updateValue name="u1" target="$vl[1].tail" newValue="(1,2)"/><updateValue name="u3" target="$vl[3].tail" newValue="(1,1)"/><updateValue name="u2" target="$vl[2].tail" newValue="(1,1,1)"/>
    <mathInput name="iTail">$vl[1].tail</mathInput>
    <p name="p">$V $V.tail | $vl[1].tail $vl[2].tail $vl[3].tail</p>
expect:
    showsOf:
        - { name: p, shows: "(1, 2) (0, 0) | (0, 0) (0, 0, 0) (0, 0)" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u1Three" target="$vl[1].tail" newValue="(1,2,3)"/>' }
        - { level: error, marks: '<updateValue name="u1Zero" target="$vl[1].tail" newValue="(2,2,0)"/>' }
        - { level: error, marks: '<updateValue name="u3Three" target="$vl[3].tail" newValue="(1,1,1)"/>' }
steps:
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: p, shows: "(1, 2) (1, 2) | (1, 2) (0, 0, 0) (0, 0)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1].tail" newValue="(1,2,3)"/>' }
              - { level: error, marks: '<updateValue name="u1Zero" target="$vl[1].tail" newValue="(2,2,0)"/>' }
              - { level: error, marks: '<updateValue name="u3Three" target="$vl[3].tail" newValue="(1,1,1)"/>' }
    - do: click
      name: u3
      expect:
          showsOf:
              - { name: p, shows: "(1, 2) (1, 2) | (1, 2) (0, 0, 0) (1, 1)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1].tail" newValue="(1,2,3)"/>' }
              - { level: error, marks: '<updateValue name="u1Zero" target="$vl[1].tail" newValue="(2,2,0)"/>' }
              - { level: error, marks: '<updateValue name="u3Three" target="$vl[3].tail" newValue="(1,1,1)"/>' }
    - do: click
      name: u2
      expect:
          showsOf:
              - { name: p, shows: "(1, 2) (1, 2) | (1, 2) (1, 1, 1) (1, 1)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1].tail" newValue="(1,2,3)"/>' }
              - { level: error, marks: '<updateValue name="u1Zero" target="$vl[1].tail" newValue="(2,2,0)"/>' }
              - { level: error, marks: '<updateValue name="u3Three" target="$vl[3].tail" newValue="(1,1,1)"/>' }
    - do: typeMath
      name: iTail
      value: "(5,5,5)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2) (1, 2) | (1, 2) (1, 1, 1) (1, 1)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1].tail" newValue="(1,2,3)"/>' }
              - { level: error, marks: '<updateValue name="u1Zero" target="$vl[1].tail" newValue="(2,2,0)"/>' }
              - { level: error, marks: '<updateValue name="u3Three" target="$vl[3].tail" newValue="(1,1,1)"/>' }
    - do: typeMath
      name: iTail
      value: "(5,5)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2) (5, 5) | (5, 5) (1, 1, 1) (1, 1)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1].tail" newValue="(1,2,3)"/>' }
              - { level: error, marks: '<updateValue name="u1Zero" target="$vl[1].tail" newValue="(2,2,0)"/>' }
              - { level: error, marks: '<updateValue name="u3Three" target="$vl[3].tail" newValue="(1,1,1)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - 'after step 3 (click): b shows'
            - 'after step 3 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - 'after step 5 (typeMath): b shows'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
    cells:
        ref: "#4120, #4850"
        reason: "no error at load at the actions; the tail takes no change"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - "after the load: unexpected warning doenet-w0223 at \"<updateValue name=\\\"u1Three\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2,3)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after the load: unexpected warning doenet-w0223 at \"<updateValue name=\\\"u3Three\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after the load: unexpected warning doenet-w0223 at \"<updateValue name=\\\"u2\\\" target=\\\"$vl[2].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - 'after step 1 (click): p shows'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - "after step 1 (click): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u1Three\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2,3)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 1 (click): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u3Three\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 1 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"u1\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - "after step 1 (click): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u2\\\" target=\\\"$vl[2].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - 'after step 2 (click): p shows'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - "after step 2 (click): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u1Three\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2,3)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 2 (click): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u3Three\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 2 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"u1\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - "after step 2 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"u3\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - "after step 2 (click): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u2\\\" target=\\\"$vl[2].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - 'after step 3 (click): p shows'
            - 'after step 3 (click): b shows'
            - 'after step 3 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - "after step 3 (click): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u1Three\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2,3)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 3 (click): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u3Three\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 3 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"u1\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - "after step 3 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"u3\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - "after step 3 (click): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u2\\\" target=\\\"$vl[2].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - 'after step 4 (typeMath): p shows'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - "after step 4 (typeMath): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u1Three\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2,3)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 4 (typeMath): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u3Three\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 4 (typeMath): unexpected info doenet-w0223 at \"<updateValue name=\\\"u1\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - "after step 4 (typeMath): unexpected info doenet-w0223 at \"<updateValue name=\\\"u3\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - "after step 4 (typeMath): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u2\\\" target=\\\"$vl[2].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - 'after step 5 (typeMath): p shows'
            - 'after step 5 (typeMath): b shows'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].tail\" newValue=\"(1,2,3)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].tail\" newValue=\"(2,2,0)\"/>"'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].tail\" newValue=\"(1,1,1)\"/>"'
            - "after step 5 (typeMath): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u1Three\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2,3)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 5 (typeMath): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u3Three\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
            - "after step 5 (typeMath): unexpected info doenet-w0223 at \"<updateValue name=\\\"u1\\\" target=\\\"$vl[1].tail\\\" newValue=\\\"(1,2)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - "after step 5 (typeMath): unexpected info doenet-w0223 at \"<updateValue name=\\\"u3\\\" target=\\\"$vl[3].tail\\\" newValue=\\\"(1,1)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
            - "after step 5 (typeMath): unexpected warning doenet-w0223 at \"<updateValue name=\\\"u2\\\" target=\\\"$vl[2].tail\\\" newValue=\\\"(1,1,1)\\\"/>\": this <updateValue> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)"
```

```yaml case
name: 'the head of an entry of a list of vectors keeps the entry''s dimension'
doenetML: |
    <vector name="V">(1,2)</vector>
    <p name="v"><list name="vl" type="vector">$V (3,4,5) (6,7)</list> | <list name="two" type="vector">(1,2) (3,4)</list></p>
    <p name="b"><updateValue name="u1Three" target="$vl[1].head" newValue="(1,2,3)"/> <updateValue name="u1Zero" target="$vl[1].head" newValue="(4,4,0)"/> <updateValue name="u2" target="$vl[2].head" newValue="(1,1)"/> <updateValue name="u3Three" target="$vl[3].head" newValue="(1,1,1)"/> <updateValue name="uTwoZero" target="$two[1].head" newValue="(5,5,0)"/></p>
    <updateValue name="u1" target="$vl[1].head" newValue="(1,1)+(2,2)"/>
expect:
    showsOf:
        - { name: v, shows: "(1, 2), (3, 4, 5), (6, 7) | (1, 2), (3, 4)" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u1Three" target="$vl[1].head" newValue="(1,2,3)"/>' }
        - { level: error, marks: '<updateValue name="u1Zero" target="$vl[1].head" newValue="(4,4,0)"/>' }
        - { level: error, marks: '<updateValue name="u2" target="$vl[2].head" newValue="(1,1)"/>' }
        - { level: error, marks: '<updateValue name="u3Three" target="$vl[3].head" newValue="(1,1,1)"/>' }
        - { level: error, marks: '<updateValue name="uTwoZero" target="$two[1].head" newValue="(5,5,0)"/>' }
steps:
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: v, shows: "(3, 3), (3, 4, 5), (6, 7) | (1, 2), (3, 4)" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$vl[1].head" newValue="(1,2,3)"/>' }
              - { level: error, marks: '<updateValue name="u1Zero" target="$vl[1].head" newValue="(4,4,0)"/>' }
              - { level: error, marks: '<updateValue name="u2" target="$vl[2].head" newValue="(1,1)"/>' }
              - { level: error, marks: '<updateValue name="u3Three" target="$vl[3].head" newValue="(1,1,1)"/>' }
              - { level: error, marks: '<updateValue name="uTwoZero" target="$two[1].head" newValue="(5,5,0)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$vl[1].head\" newValue=\"(1,2,3)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].head\" newValue=\"(4,4,0)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u2\" target=\"$vl[2].head\" newValue=\"(1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u3Three\" target=\"$vl[3].head\" newValue=\"(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uTwoZero\" target=\"$two[1].head\" newValue=\"(5,5,0)\"/>"'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].head\" newValue=\"(1,2,3)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].head\" newValue=\"(4,4,0)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u2\" target=\"$vl[2].head\" newValue=\"(1,1)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].head\" newValue=\"(1,1,1)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"uTwoZero\" target=\"$two[1].head\" newValue=\"(5,5,0)\"/>"'
    cells:
        ref: "#4120, #4857"
        reason: "no error at load at the actions; the sum of two tuples is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$vl[1].head\" newValue=\"(1,2,3)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].head\" newValue=\"(4,4,0)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u2\" target=\"$vl[2].head\" newValue=\"(1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u3Three\" target=\"$vl[3].head\" newValue=\"(1,1,1)\"/>"'
            - 'after step 1 (click): v shows'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "<updateValue name=\"u1Three\" target=\"$vl[1].head\" newValue=\"(1,2,3)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u1Zero\" target=\"$vl[1].head\" newValue=\"(4,4,0)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u2\" target=\"$vl[2].head\" newValue=\"(1,1)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u3Three\" target=\"$vl[3].head\" newValue=\"(1,1,1)\"/>"'
            - "after step 1 (click): unexpected info doenet-w0223 at \"<updateValue name=\\\"u1\\\" target=\\\"$vl[1].head\\\" newValue=\\\"(1,1)+(2,2)\\\"/>\": this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)"
```

```yaml case
name: 'an entry of a collect of a list of vectors keeps the entry''s dimension'
doenetML: |
    <p name="v"><list name="vl" type="vector">(1,2) (3,4,5)</list></p>
    <setup><collect componentType="vector" name="c" from="$vl"/></setup>
    <mathInput name="i1">$c[1]</mathInput><mathInput name="i2">$c[2]</mathInput>
    <updateValue name="u1" target="$c[1]" newValue="(6,6)"/>
    <p name="b"><updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/></p>
expect:
    showsOf:
        - { name: v, shows: "(1, 2), (3, 4, 5)" }
        - { name: b, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/>' }
steps:
    - do: typeMath
      name: i1
      value: "(1,3)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 3), (3, 4, 5)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/>' }
    - do: typeMath
      name: i1
      value: "(1,3,4)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 3), (3, 4, 5)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/>' }
    - do: typeMath
      name: i2
      value: "(1,1)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 3), (3, 4, 5)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/>' }
    - do: typeMath
      name: i1
      value: "(2,3,0)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 3), (3, 4, 5)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/>' }
    - do: typeMath
      name: i2
      value: "(1,1,1)"
      expect:
          showsOf:
              - { name: v, shows: "(1, 3), (1, 1, 1)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/>' }
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: v, shows: "(6, 6), (1, 1, 1)" }
              - { name: b, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1Three" target="$c[1]" newValue="(6,6,6)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - 'after step 5 (typeMath): b shows'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - 'after step 6 (click): b shows'
            - 'after step 6 (click): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
    cells:
        ref: "#4120, #4850"
        reason: "no error at load at the action; the inputs have a warning at load and take nothing"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$c[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$c[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 1 (typeMath): v shows'
            - 'after step 1 (typeMath): b shows'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$c[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 1 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$c[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 2 (typeMath): v shows'
            - 'after step 2 (typeMath): b shows'
            - 'after step 2 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$c[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 2 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$c[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 3 (typeMath): v shows'
            - 'after step 3 (typeMath): b shows'
            - 'after step 3 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$c[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 3 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$c[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 4 (typeMath): v shows'
            - 'after step 4 (typeMath): b shows'
            - 'after step 4 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$c[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$c[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 5 (typeMath): v shows'
            - 'after step 5 (typeMath): b shows'
            - 'after step 5 (typeMath): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - "after step 5 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$c[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 5 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$c[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 6 (click): v shows'
            - 'after step 6 (click): b shows'
            - 'after step 6 (click): no error at "<updateValue name=\"u1Three\" target=\"$c[1]\" newValue=\"(6,6,6)\"/>"'
            - "after step 6 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i1\\\">$c[1]</mathInput>\": a request on 'i1.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
            - "after step 6 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"i2\\\">$c[2]</mathInput>\": a request on 'i2.value' is refused: the value it would write, 'vl.expr', reaches it along more than one path, so the request could not land where it asks"
```

```yaml case
name: a copy of an entry of a list of vectors keeps its dimension against an edit
doenetML: <setup><list name="vl" type="vector">(1,2)</list></setup><p name="p"><vector name="S" copy="$vl[1]"/></p><mathInput name="iS">$S</mathInput>
expect:
    showsOf:
        - { name: p, shows: "(1, 2)" }
steps:
    - do: typeMath
      name: iS
      value: "(7,8,9)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2)" }
    - do: typeMath
      name: iS
      value: "(7,8)"
      expect:
          showsOf:
              - { name: p, shows: "(7, 8)" }
```

```yaml case
name: 'a drag writes a point''s source only the coordinates it gives, and keeps the others as the point''s own, through a reload'
doenetML: |
    <p name="s"><math name="Qm">3</math> $Q $Q.numDimensions</p>
    <graph>
      <point name="Q">(3)</point>
      <point name="A" z="7">$Q</point>
      <point name="B" z="7">$Qm</point>
      <point name="C" z="7">(3)</point>
    </graph>
    <p name="p">$A $B $C</p>
expect:
    showsOf:
        - { name: s, shows: "3 3 1" }
        - { name: p, shows: "(3, 0, 7) (3, 0, 7) (3, 0, 7)" }
steps:
    - do: drag
      name: A
      to: [-1, -2]
      expect:
          showsOf:
              - { name: s, shows: "3 -1 1" }
              - { name: p, shows: "(-1, -2, 7) (3, 0, 7) (3, 0, 7)" }
    - do: drag
      name: B
      to: [-1, -2]
      expect:
          showsOf:
              - { name: s, shows: "-1 -1 1" }
              - { name: p, shows: "(-1, -2, 7) (-1, -2, 7) (3, 0, 7)" }
    - do: drag
      name: C
      to: [-1, -2]
      expect:
          showsOf:
              - { name: s, shows: "-1 -1 1" }
              - { name: p, shows: "(-1, -2, 7) (-1, -2, 7) (-1, -2, 7)" }
    - do: reload
      expect:
          showsOf:
              - { name: s, shows: "-1 -1 1" }
              - { name: p, shows: "(-1, -2, 7) (-1, -2, 7) (-1, -2, 7)" }
    - do: drag
      name: Q
      to: [4, 5]
      expect:
          showsOf:
              - { name: s, shows: "-1 4 1" }
              - { name: p, shows: "(4, -2, 7) (-1, -2, 7) (-1, -2, 7)" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "content of one coordinate from a point or a math, beside z, is an arity error"
        fails:
            - 'after the load: p shows'
            - "after the load: unexpected error cells-arity-mismatch at \"<point name=\\\"A\\\" z=\\\"7\\\">$Q</point>\": prop 'coords' of <point> expects 2 cell(s) but the reference supplies 1"
            - "after the load: unexpected error cells-arity-mismatch at \"<point name=\\\"B\\\" z=\\\"7\\\">$Qm</point>\": prop 'coords' of <point> expects 2 cell(s) but the reference supplies 1"
            - 'after step 1 (drag): Error: no drag for a <_error>'
```

```yaml case
name: 'a list of points of one, two and three coordinates, written in it, keeps each entry''s own, shown, referred to, dragged and written'
doenetML: |
    <setup><list type="point" name="w">(7,8,9) (1,1) (2)</list><point name="A">(7,8,9)</point><point name="B">(1,1)</point><point name="C">2</point></setup>
    <graph>
      <list type="point" name="l">(7,8,9) (1,1) (2)</list>
      <point name="K">(1.1,1.4)<constrainTo>$l</constrainTo></point>
    </graph>
    <setup><list type="point" name="r">$A $B $C</list></setup>
    <graph><point name="X" extend="$l[2]"/><point name="Y" extend="$w[2]"/></graph>
    <p name="p">$l | $r | $X | $X.numDimensions</p><p name="q">$w | $Y | $Y.numDimensions</p><p name="k">$K</p>
    <p name="b"><updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/> <updateValue name="uRefs" target="$r" newValue="(1,1) (2,2,2) 3"/></p>
    <updateValue name="uWhole" target="$w" newValue="(1,2) (3,4,5)"/>
expect:
    showsOf:
        - { name: p, shows: "(7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2 | (1, 1) | 2" }
        - { name: b, shows: "⟦⟧ ⟦⟧" }
        - { name: q, shows: "(7, 8, 9), (1, 1), 2 | (1, 1) | 2" }
        - { name: k, shows: "(1, 1)" }
    diagnostics:
        - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
        - { level: error, marks: '<updateValue name="uRefs" target="$r" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
steps:
    - do: drag
      name: X
      to: [4, 5]
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (1, 1), 2 | (4, 5) | 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
              - { level: error, marks: '<updateValue name="uRefs" target="$r" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
    - do: click
      name: uWhole
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (1, 1), 2 | (4, 5) | 2" }
              - { name: q, shows: "(1, 2), (3, 4, 5) | (3, 4, 5) | 3" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
              - { level: error, marks: '<updateValue name="uRefs" target="$r" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 1 (drag): b shows'
            - 'after step 1 (drag): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 1 (drag): no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
    cells:
        ref: "#4120, #4854"
        reason: "no error at load at the actions; the constraint to the list is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: k shows'
            - 'after the load: no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<constrainTo>$l</constrainTo>": unsupported: a repeat in a constraint whose count follows a value, or is more than 40: a constraint reads a count of objects fixed when the document loads'
            - 'after step 1 (drag): b shows'
            - 'after step 1 (drag): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 1 (drag): no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 1 (drag): unexpected error cells-unsupported at "<constrainTo>$l</constrainTo>": unsupported: a repeat in a constraint whose count follows a value, or is more than 40: a constraint reads a count of objects fixed when the document loads'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 2 (click): unexpected error cells-unsupported at "<constrainTo>$l</constrainTo>": unsupported: a repeat in a constraint whose count follows a value, or is more than 40: a constraint reads a count of objects fixed when the document loads'
```

```yaml case
name: 'a list of points of one, two and three coordinates, of point tags, keeps each entry''s own, shown, referred to, dragged and written'
doenetML: |
    <setup><point name="A">(7,8,9)</point><point name="B">(1,1)</point><point name="C">2</point></setup>
    <graph>
      <list name="l"><point>(7,8,9)</point><point>(1,1)</point><point>2</point></list>
      <point name="K">(1.1,1.4)<constrainTo>$l</constrainTo></point>
    </graph>
    <graph><point name="X" extend="$l[2]"/></graph>
    <p name="p">$l | $X | $X.numDimensions</p><p name="k">$K</p>
    <p name="b"><updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/> <updateValue name="uRefs" target="$l" newValue="(1,1) (2,2,2) 3"/> <updateValue name="uWhole" target="$l" newValue="(1,2) (3,4,5)"/></p>
expect:
    showsOf:
        - { name: p, shows: "(7, 8, 9), (1, 1), 2 | (1, 1) | 2" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: k, shows: "(1, 1)" }
    diagnostics:
        - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
        - { level: error, marks: '<updateValue name="uRefs" target="$l" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
        - { level: error, marks: '<updateValue name="uWhole" target="$l" newValue="(1,2) (3,4,5)"/>' }
steps:
    - do: drag
      name: X
      to: [4, 5]
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (4, 5) | 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
              - { level: error, marks: '<updateValue name="uRefs" target="$l" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="uWhole" target="$l" newValue="(1,2) (3,4,5)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uRefs\" target=\"$l\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after the load: no error at "<updateValue name=\"uWhole\" target=\"$l\" newValue=\"(1,2) (3,4,5)\"/>"'
            - 'after step 1 (drag): b shows'
            - 'after step 1 (drag): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 1 (drag): no error at "<updateValue name=\"uRefs\" target=\"$l\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 1 (drag): no error at "<updateValue name=\"uWhole\" target=\"$l\" newValue=\"(1,2) (3,4,5)\"/>"'
    cells:
        ref: "#2989, #4120"
        reason: "a list of tags of different dimensions is an arity error; no error at load at an action"
        fails:
            - 'after the load: p shows'
            - 'after the load: k shows'
            - 'after the load: no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uRefs\" target=\"$l\" newValue=\"(1,1) (2,2,2) 3\"/>" quoting ["entry 1"]'
            - "after the load: unexpected error cells-arity-mismatch at \"<list name=\\\"l\\\"><point>(7,8,9)</point><point>(1,1)</point><point>2</point></list>\": prop 'coords' of <pointList> expects 2 cell(s) but the reference supplies 1"
            - "after the load: unexpected error cells-boxed-referent at \"<constrainTo>$l</constrainTo>\": '$l' names a component with an error of its own, so this cannot be planned from it"
            - "after the load: unexpected error doenet-e0064 at \"<point name=\\\"X\\\" extend=\\\"$l[2]\\\"/>\": `<point>` can't be made from `$l[2]` (a `<list>`): that is"
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"uRefs\" target=\"$l\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 1 (drag): Error: no drag for a <_error>'
```

```yaml case
name: 'a list of vectors of one, two and three coordinates, written in it, keeps each entry''s own, shown, referred to, dragged and written'
doenetML: |
    <setup><list type="vector" name="w">(7,8,9) (1,1) (2)</list><vector name="A">(7,8,9)</vector><vector name="B">(1,1)</vector><vector name="C">2</vector></setup>
    <graph>
      <list type="vector" name="l">(7,8,9) (1,1) (2)</list>
      <point name="K">(1.3,0.9)<constrainTo>$l</constrainTo></point>
    </graph>
    <setup><list type="vector" name="r">$A $B $C</list></setup>
    <graph><vector name="X" extend="$l[2]"/><vector name="Y" extend="$w[2]"/></graph>
    <p name="p">$l | $r | $X | $X.numDimensions</p><p name="q">$w | $Y | $Y.numDimensions</p><p name="k">$K</p>
    <p name="b"><updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/> <updateValue name="uRefs" target="$r" newValue="(1,1) (2,2,2) 3"/></p>
    <updateValue name="uWhole" target="$w" newValue="(1,2) (3,4,5)"/>
expect:
    showsOf:
        - { name: p, shows: "(7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2 | (1, 1) | 2" }
        - { name: b, shows: "⟦⟧ ⟦⟧" }
        - { name: q, shows: "(7, 8, 9), (1, 1), 2 | (1, 1) | 2" }
        - { name: k, shows: "(1, 1)" }
    diagnostics:
        - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
        - { level: error, marks: '<updateValue name="uRefs" target="$r" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
steps:
    - do: drag
      name: X
      part: head
      to: [4, 5]
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (1, 1), 2 | (4, 5) | 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
              - { level: error, marks: '<updateValue name="uRefs" target="$r" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
    - do: click
      name: uWhole
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (1, 1), 2 | (4, 5) | 2" }
              - { name: q, shows: "(1, 2), (3, 4, 5) | (3, 4, 5) | 3" }
              - { name: b, shows: "⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
              - { level: error, marks: '<updateValue name="uRefs" target="$r" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 1 (drag): b shows'
            - 'after step 1 (drag): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 1 (drag): no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
    cells:
        ref: "#4120, #4854, #4856"
        reason: "no error at load at the actions; the constraint to the list is refused; the drag does nothing"
        fails:
            - 'after the load: b shows'
            - 'after the load: k shows'
            - 'after the load: no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<constrainTo>$l</constrainTo>": unsupported: a repeat in a constraint whose count follows a value, or is more than 40: a constraint reads a count of objects fixed when the document loads'
            - 'after step 1 (drag): p shows'
            - 'after step 1 (drag): b shows'
            - 'after step 1 (drag): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 1 (drag): no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 1 (drag): unexpected error cells-unsupported at "<constrainTo>$l</constrainTo>": unsupported: a repeat in a constraint whose count follows a value, or is more than 40: a constraint reads a count of objects fixed when the document loads'
            - 'after step 2 (click): p shows'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"uRefs\" target=\"$r\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 2 (click): unexpected error cells-unsupported at "<constrainTo>$l</constrainTo>": unsupported: a repeat in a constraint whose count follows a value, or is more than 40: a constraint reads a count of objects fixed when the document loads'
```

```yaml case
name: 'a list of vectors of one, two and three coordinates, of vector tags, keeps each entry''s own, shown, referred to, dragged and written'
doenetML: |
    <setup><vector name="A">(7,8,9)</vector><vector name="B">(1,1)</vector><vector name="C">2</vector></setup>
    <graph>
      <list name="l"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list>
      <point name="K">(1.3,0.9)<constrainTo>$l</constrainTo></point>
    </graph>
    <graph><vector name="X" extend="$l[2]"/></graph>
    <p name="p">$l | $X | $X.numDimensions</p><p name="k">$K</p>
    <p name="b"><updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/> <updateValue name="uRefs" target="$l" newValue="(1,1) (2,2,2) 3"/> <updateValue name="uWhole" target="$l" newValue="(1,2) (3,4,5)"/></p>
expect:
    showsOf:
        - { name: p, shows: "(7, 8, 9), (1, 1), 2 | (1, 1) | 2" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: k, shows: "(1, 1)" }
    diagnostics:
        - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
        - { level: error, marks: '<updateValue name="uRefs" target="$l" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
        - { level: error, marks: '<updateValue name="uWhole" target="$l" newValue="(1,2) (3,4,5)"/>' }
steps:
    - do: drag
      name: X
      part: head
      to: [4, 5]
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (4, 5) | 2" }
              - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uOne" target="$l[2]" newValue="(1,1,1)"/>' }
              - { level: error, marks: '<updateValue name="uRefs" target="$l" newValue="(1,1) (2,2,2) 3"/>', quotes: ["entry 1"] }
              - { level: error, marks: '<updateValue name="uWhole" target="$l" newValue="(1,2) (3,4,5)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "an <updateValue> that would change a dimension, both written, is no error at load: the click is refused"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uRefs\" target=\"$l\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after the load: no error at "<updateValue name=\"uWhole\" target=\"$l\" newValue=\"(1,2) (3,4,5)\"/>"'
            - 'after step 1 (drag): b shows'
            - 'after step 1 (drag): no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after step 1 (drag): no error at "<updateValue name=\"uRefs\" target=\"$l\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 1 (drag): no error at "<updateValue name=\"uWhole\" target=\"$l\" newValue=\"(1,2) (3,4,5)\"/>"'
    cells:
        ref: "#2989, #4120"
        reason: "a list of tags of different dimensions is an arity error; no error at load at an action"
        fails:
            - 'after the load: p shows'
            - 'after the load: k shows'
            - 'after the load: no error at "<updateValue name=\"uOne\" target=\"$l[2]\" newValue=\"(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"uRefs\" target=\"$l\" newValue=\"(1,1) (2,2,2) 3\"/>" quoting ["entry 1"]'
            - "after the load: unexpected error cells-arity-mismatch at \"<list name=\\\"l\\\"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list>\": prop 'coords' of <vectorList> expects 2 cell(s) but the reference supplies 1"
            - "after the load: unexpected error cells-boxed-referent at \"<constrainTo>$l</constrainTo>\": '$l' names a component with an error of its own, so this cannot be planned from it"
            - "after the load: unexpected error doenet-e0064 at \"<vector name=\\\"X\\\" extend=\\\"$l[2]\\\"/>\": `<vector>` can't be made from `$l[2]` (a `<list>`): that is"
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"uRefs\" target=\"$l\" newValue=\"(1,1) (2,2,2) 3\"/>"'
            - 'after step 1 (drag): Error: a <_error> has no part head to drag'
```

```yaml case
name: an entry of a list of points or vectors of one, two and three coordinates, dragged, keeps its own dimension
doenetML: |
    <graph>
      <list type="point" name="l1">(7,8,9) (1,1) (2)</list>
      <list name="l2"><point>(7,8,9)</point><point>(1,1)</point><point>2</point></list>
      <list type="vector" name="l3">(7,8,9) (1,1) (2)</list>
      <list name="l4"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list>
    </graph>
    <p name="p">$l1 | $l2 | $l3 | $l4</p>
expect:
    showsOf:
        - { name: p, shows: "(7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2" }
    renders:
        l1[2]: { coords: [1, 1] }
        l3[2]: { tail: [0, 0], head: [1, 1] }
steps:
    - do: drag
      name: l1[2]
      to: [4, 5]
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2" }
    - do: drag
      name: l2[2]
      to: [4, 5]
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 2 | (7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2" }
    - do: drag
      name: l3[2]
      part: head
      to: [4, 5]
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 2 | (7, 8, 9), (1, 1), 2" }
    - do: drag
      name: l4[2]
      part: head
      to: [4, 5]
      expect:
          showsOf:
              - { name: p, shows: "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 2" }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the case runner's reference to an entry of the list names nothing in the headless adapter"
        fails:
            - 'after the load: renders l1[2]: it does not resolve'
            - 'after the load: renders l3[2]: it does not resolve'
            - 'after step 1 (drag): Error: "l1[2]" does not resolve: notFound'
    cells:
        ref: "#2989, #4856"
        reason: "a list of tags of different dimensions is an arity error; the drag of a vector of the list does nothing"
        fails:
            - 'after the load: p shows'
            - "after the load: unexpected error cells-arity-mismatch at \"<list name=\\\"l2\\\"><point>(7,8,9)</point><point>(1,1)</point><point>2</point></list>\": prop 'coords' of <pointList> expects 2 cell(s) but the reference supplies 1"
            - "after the load: unexpected error cells-arity-mismatch at \"<list name=\\\"l4\\\"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list>\": prop 'coords' of <vectorList> expects 2 cell(s) but the reference supplies 1"
            - 'after step 1 (drag): p shows'
            - "after step 1 (drag): unexpected error cells-arity-mismatch at \"<list name=\\\"l2\\\"><point>(7,8,9)</point><point>(1,1)</point><point>2</point></list>\": prop 'coords' of <pointList> expects 2 cell(s) but the reference supplies 1"
            - "after step 1 (drag): unexpected error cells-arity-mismatch at \"<list name=\\\"l4\\\"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list>\": prop 'coords' of <vectorList> expects 2 cell(s) but the reference supplies 1"
            - 'after step 2 (drag): Error: "l2[2]" does not resolve: notFound'
```

```yaml case
name: a vector whose content is a point drags, writing the point only its own coordinates
doenetML: |
    <p name="p"><point name="Q">(1,2)</point> <point name="Q1" xs="1"/></p>
    <graph>
      <vector name="v1">$Q</vector>
      <vector name="v2" z="7">$Q</vector>
      <vector name="v3" z="7"><point extend="$Q"/></vector>
      <vector name="v4" z="7">$Q1</vector>
      <vector name="v5" x="3">$Q</vector>
      <vector name="v6"><point extend="$Q"/></vector>
    </graph>
    <p name="pv">$v1 $v2 $v3 $v4 $v5 $v6</p><p name="pe">$v6.tail $v6.head</p>
expect:
    showsOf:
        - { name: p, shows: "(1, 2) 1" }
        - { name: pv, shows: "(1, 2) (1, 2, 7) (1, 2, 7) (1, 0, 7) (3, 2) (1, 2)" }
        - { name: pe, shows: "(0, 0) (1, 2)" }
steps:
    - do: drag
      name: v1
      part: head
      to: [4, 6]
      expect:
          showsOf:
              - { name: p, shows: "(4, 6) 1" }
              - { name: pv, shows: "(4, 6) (4, 6, 7) (4, 6, 7) (1, 0, 7) (3, 6) (4, 6)" }
    - do: drag
      name: v2
      part: head
      to: [5, 8]
      expect:
          showsOf:
              - { name: p, shows: "(5, 8) 1" }
              - { name: pv, shows: "(5, 8) (5, 8, 7) (5, 8, 7) (1, 0, 7) (3, 8) (5, 8)" }
    - do: drag
      name: v3
      part: head
      to: [2, 3]
      expect:
          showsOf:
              - { name: p, shows: "(2, 3) 1" }
              - { name: pv, shows: "(2, 3) (2, 3, 7) (2, 3, 7) (1, 0, 7) (3, 3) (2, 3)" }
    - do: drag
      name: v4
      part: head
      to: [4, 6]
      expect:
          showsOf:
              - { name: p, shows: "(2, 3) 4" }
              - { name: pv, shows: "(2, 3) (2, 3, 7) (2, 3, 7) (4, 6, 7) (3, 3) (2, 3)" }
    - do: drag
      name: v6
      part: whole
      to: [[1, 1], [3, 4]]
      expect:
          showsOf:
              - { name: p, shows: "(2, 3) 4" }
              - { name: pv, shows: "(2, 3) (2, 3, 7) (2, 3, 7) (4, 6, 7) (3, 3) (2, 3)" }
              - { name: pe, shows: "(1, 1) (3, 4)" }
    - do: drag
      name: v5
      part: head
      to: [6, 9]
      expect:
          showsOf:
              - { name: p, shows: "(2, 9) 4" }
              - { name: pv, shows: "(2, 9) (2, 9, 7) (2, 9, 7) (4, 6, 7) (6, 9) (2, 9)" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "content of one coordinate from a point, beside z, is an arity error"
        fails:
            - 'after the load: pv shows'
            - "after the load: unexpected error cells-arity-mismatch at \"<vector name=\\\"v4\\\" z=\\\"7\\\">$Q1</vector>\": prop 'coords' of <vector> expects 2 cell(s) but the reference supplies 1"
            - 'after step 1 (drag): pv shows'
            - "after step 1 (drag): unexpected error cells-arity-mismatch at \"<vector name=\\\"v4\\\" z=\\\"7\\\">$Q1</vector>\": prop 'coords' of <vector> expects 2 cell(s) but the reference supplies 1"
            - 'after step 2 (drag): pv shows'
            - "after step 2 (drag): unexpected error cells-arity-mismatch at \"<vector name=\\\"v4\\\" z=\\\"7\\\">$Q1</vector>\": prop 'coords' of <vector> expects 2 cell(s) but the reference supplies 1"
            - 'after step 3 (drag): pv shows'
            - "after step 3 (drag): unexpected error cells-arity-mismatch at \"<vector name=\\\"v4\\\" z=\\\"7\\\">$Q1</vector>\": prop 'coords' of <vector> expects 2 cell(s) but the reference supplies 1"
            - 'after step 4 (drag): Error: a <_error> has no part head to drag'
```

```yaml case
name: a vector with a z of its own whose content is a math writes the math only its own coordinates when dragged
doenetML: |
    <p name="p"><math name="m1">1</math> <math name="m2">(1,2)</math></p>
    <graph>
      <vector name="v1" z="7">$m1</vector>
      <vector name="v2" z="7">$m2</vector>
    </graph>
    <p name="pv">$v1 $v2</p>
expect:
    showsOf:
        - { name: p, shows: "1 (1,2)" }
        - { name: pv, shows: "(1, 0, 7) (1, 2, 7)" }
steps:
    - do: drag
      name: v1
      part: head
      to: [4, 6]
      expect:
          showsOf:
              - { name: p, shows: "4 (1,2)" }
              - { name: pv, shows: "(4, 6, 7) (1, 2, 7)" }
    - do: drag
      name: v2
      part: head
      to: [3, 5]
      expect:
          showsOf:
              - { name: p, shows: "4 (3,5)" }
              - { name: pv, shows: "(4, 6, 7) (3, 5, 7)" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "content of one coordinate from a math, beside z, is an arity error"
        fails:
            - 'after the load: pv shows'
            - "after the load: unexpected error cells-arity-mismatch at \"<vector name=\\\"v1\\\" z=\\\"7\\\">$m1</vector>\": prop 'coords' of <vector> expects 2 cell(s) but the reference supplies 1"
            - 'after step 1 (drag): Error: a <_error> has no part head to drag'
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
fraction in a math or a math input).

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
```

```yaml case
name: an entry through a product keeps the kind of number typed, in a math
doenetML: <math name="a">1</math><math name="m" simplify>2$a</math><mathInput name="i" bindValueTo="$m"/><p name="p">$a|$i</p>
expect: { showsOf: [{ name: p, shows: "1|2" }] }
steps:
    - { do: typeMath, name: i, value: "5", expect: { showsOf: [{ name: p, shows: "\\frac{5}{2}|5" }] } }
    - { do: typeMath, name: i, value: 1/3, expect: { showsOf: [{ name: p, shows: "\\frac{1}{6}|\\frac{1}{3}" }] } }
    - { do: typeMath, name: i, value: "2.5", expect: { showsOf: [{ name: p, shows: "1.25|2.5" }] } }
```

```yaml case
name: an entry through a product writes a number's numeric value
doenetML: <number name="a">1</number><math name="m" simplify>2$a</math><mathInput name="i" bindValueTo="$m"/><p name="p">$a|$i</p>
expect: { showsOf: [{ name: p, shows: "1|2" }] }
steps:
    - { do: typeMath, name: i, value: "5", expect: { showsOf: [{ name: p, shows: "2.5|5" }] } }
    - { do: typeMath, name: i, value: 1/4, expect: { showsOf: [{ name: p, shows: "0.125|0.25" }] } }
    - { do: typeMath, name: i, value: "2.5", expect: { showsOf: [{ name: p, shows: "1.25|2.5" }] } }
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
```

```yaml case
name: a point written from an extend's coordinates, swapped, passes a drag back to the source, and a drag of either reaches all three
doenetML: |
    <graph><point name="p1">(1,2)</point></graph>
    <graph><point name="p2" extend="$p1"/></graph>
    <graph><point name="p3">(<math extend="$p2.y"/>,<math extend="$p2.x"/>)</point></graph>
expect: { renders: { p1: { coords: [1, 2] }, p2: { coords: [1, 2] }, p3: { coords: [2, 1] } } }
steps:
    - { do: drag, name: p1, to: [-3, 5], expect: { renders: { p1: { coords: [-3, 5] }, p2: { coords: [-3, 5] }, p3: { coords: [5, -3] } } } }
    - { do: drag, name: p2, to: [6, -9], expect: { renders: { p1: { coords: [6, -9] }, p2: { coords: [6, -9] }, p3: { coords: [-9, 6] } } } }
    - { do: drag, name: p3, to: [-2, -7], expect: { renders: { p1: { coords: [-7, -2] }, p2: { coords: [-7, -2] }, p3: { coords: [-2, -7] } } } }
    - { do: reload, expect: { renders: { p1: { coords: [-7, -2] }, p2: { coords: [-7, -2] }, p3: { coords: [-2, -7] } } } }
```

```yaml case
name: 'a coordinate that adds a repeat''s value to another number takes a drag only where the value is fixed'
doenetML: |
    <p name="p"><number name="a">0</number> <number name="b">0</number> <number name="c">0</number></p>
    <graph>
      <repeatForSequence name="r1" from="1" to="3" valueName="v" fixed="false"><point name="P">($v+$a,1)</point></repeatForSequence>
      <group fixed="false"><repeatForSequence name="r2" from="1" to="3" valueName="v"><point name="P">($v+$b,1)</point></repeatForSequence></group>
      <repeatForSequence name="r3" from="1" to="3" valueName="v"><point name="P">($v+$c,1)</point></repeatForSequence>
    </graph>
    <p>$r1[1].P $r1[2].P $r1[3].P $r2[1].P $r2[2].P $r2[3].P $r3[1].P $r3[2].P $r3[3].P</p>
expect:
    showsOf:
        - { name: p, shows: "0 0 0" }
steps:
    - do: drag
      name: r1[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "0 0 0" }
          renders:
              r1[1].P: { coords: [1, 1] }
              r1[2].P: { coords: [2, 8] }
              r1[3].P: { coords: [3, 1] }
    - do: drag
      name: r2[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "0 0 0" }
          renders:
              r2[1].P: { coords: [1, 1] }
              r2[2].P: { coords: [2, 8] }
              r2[3].P: { coords: [3, 1] }
    - do: drag
      name: r3[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "0 0 5" }
          renders:
              r3[1].P: { coords: [6, 1] }
              r3[2].P: { coords: [7, 8] }
              r3[3].P: { coords: [8, 1] }
expectedFailures:
    cells:
        ref: "#4847"
        reason: "fixed=\"false\" is ignored: the value or index takes no change"
        fails:
            - 'after step 1 (drag): p shows'
            - 'after step 1 (drag): renders r1[1].P: coords is'
            - 'after step 1 (drag): renders r1[2].P: coords is'
            - 'after step 1 (drag): renders r1[3].P: coords is'
            - 'after step 2 (drag): p shows'
            - 'after step 2 (drag): renders r2[1].P: coords is'
            - 'after step 2 (drag): renders r2[2].P: coords is'
            - 'after step 2 (drag): renders r2[3].P: coords is'
            - 'after step 3 (drag): p shows'
```

```yaml case
name: 'a math that adds a repeat''s value to another number takes what is typed only where the value is fixed'
doenetML: |
    <p name="p"><number name="a">0</number> <number name="b">0</number> <number name="c">0</number></p>
    <p name="q1"><repeatForSequence name="r1" from="1" to="3" valueName="v" fixed="false"><math>$v+$a</math></repeatForSequence></p>
    <p name="q2"><group fixed="false"><repeatForSequence name="r2" from="1" to="3" valueName="v"><math>$v+$b</math></repeatForSequence></group></p>
    <p name="q3"><repeatForSequence name="r3" from="1" to="3" valueName="v"><math>$v+$c</math></repeatForSequence></p>
    <mathInput name="i1" bindValueTo="$r1[2]"/><mathInput name="i2" bindValueTo="$r2[2]"/><mathInput name="i3" bindValueTo="$r3[2]"/>
expect:
    showsOf:
        - { name: p, shows: "0 0 0" }
        - { name: q1, shows: "1 + 0, 2 + 0, 3 + 0" }
steps:
    - do: typeMath
      name: i1
      value: "8"
      expect:
          showsOf:
              - { name: p, shows: "0 0 0" }
              - { name: q1, shows: "1 + 0, 2 + 0, 3 + 0" }
    - do: typeMath
      name: i2
      value: "8"
      expect:
          showsOf:
              - { name: p, shows: "0 0 0" }
              - { name: q2, shows: "1 + 0, 2 + 0, 3 + 0" }
    - do: typeMath
      name: i3
      value: "8"
      expect:
          showsOf:
              - { name: p, shows: "0 0 6" }
              - { name: q3, shows: "1 + 6, 2 + 6, 3 + 6" }
expectedFailures:
    cells:
        ref: "#4847"
        reason: "fixed=\"false\" is ignored: the value or index takes no change"
        fails:
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): q1 shows'
            - 'after step 2 (typeMath): p shows'
            - 'after step 2 (typeMath): q2 shows'
            - 'after step 3 (typeMath): p shows'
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
| `<math name="n">3</math><math name="t" simplify>$n(3,4)</math><mathInput name="mi" bindValueTo="$t"/>` | shows `3 (9, 12) [(9, 12)]`, a warning at the `<mathInput>` quoting `$t`. Type `(6,8)` in `mi`: the same |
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
name: a number times a tuple snaps back, with a warning at the binding; a number times a number runs backward
doenetML: |
    <math name="n">3</math>
    <math name="t" simplify>$n(3,4)</math>
    <mathInput name="i" bindValueTo="$t"/>
    <math name="n2">3</math>
    <math name="t2" simplify>$n2*4</math>
    <mathInput name="i2" bindValueTo="$t2"/>
expect:
    shows: "3 ( 9, 12 ) [( 9, 12 )] 3 12 [12]"
    diagnostics: &d [{ level: warning, marks: '<mathInput name="i" bindValueTo="$t"/>', quotes: [$t] }]
steps:
    - do: typeMath
      name: i
      value: "(6,8)"
      expect: { shows: "3 ( 9, 12 ) [( 9, 12 )] 3 12 [12]", diagnostics: *d }
    - do: typeMath
      name: i2
      value: "8"
      expect: { shows: "3 ( 9, 12 ) [( 9, 12 )] 2 8 [8]", diagnostics: *d }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding"
        fails:
            - 'no warning at "<mathInput name=\"i\" bindValueTo=\"$t\"/>" quoting ["$t"]'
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
```

```yaml case
name: 'a point whose coordinates both read an entry of a list, alone or in a repeat, takes its first coordinate''s write'
doenetML: |
    <p name="p"><list name="a" type="number">1 2</list></p>
    <graph><point name="P">($a[1],$a[1])</point></graph>
expect:
    showsOf:
        - { name: p, shows: "1, 2" }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          showsOf:
              - { name: p, shows: "3, 2" }
          renders:
              P: { coords: [3, 3] }
    - do: load
      doenetML: |
          <p name="p"><list name="a" type="number">1 2</list></p>
          <graph><repeatForSequence name="r" length="2" indexName="i"><point name="P">($a[$i],$a[$i])</point></repeatForSequence></graph>
          <setup><collect from="$r" componentType="point"/></setup>
      expect:
          showsOf:
              - { name: p, shows: "1, 2" }
    - do: drag
      name: r[1].P
      to: [3, 4]
      expect:
          showsOf:
              - { name: p, shows: "3, 2" }
          renders:
              r[1].P: { coords: [3, 3] }
    - do: load
      doenetML: |
          <p name="p"><list name="a" type="number">1 2</list></p>
          <graph><repeat name="r" for="$a" valueName="x"><point name="P">($x,$x)</point></repeat></graph>
          <setup><collect from="$r" componentType="point"/></setup>
      expect:
          showsOf:
              - { name: p, shows: "1, 2" }
    - do: drag
      name: r[1].P
      to: [3, 4]
      expect:
          showsOf:
              - { name: p, shows: "3, 2" }
          renders:
              r[1].P: { coords: [3, 3] }
    - do: load
      doenetML: |
          <p name="p"><list name="a" type="number">1 2</list></p>
          <graph><repeat name="r" for="$a" valueName="x"><point name="P">($x,2$x)</point></repeat></graph>
          <setup><collect from="$r" componentType="point"/></setup>
      expect:
          showsOf:
              - { name: p, shows: "1, 2" }
    - do: drag
      name: r[1].P
      to: [3, 4]
      expect:
          showsOf:
              - { name: p, shows: "3, 2" }
          renders:
              r[1].P: { coords: [3, 6] }
    - do: load
      doenetML: |
          <p name="p"><math name="a">1</math>, 2</p>
          <graph><point name="P">($a,$a)</point></graph>
      expect:
          showsOf:
              - { name: p, shows: "1, 2" }
    - do: drag
      name: P
      to: [3, 4]
      expect:
          showsOf:
              - { name: p, shows: "3, 2" }
          renders:
              P: { coords: [3, 3] }
expectedFailures:
    cells:
        ref: "#3328"
        reason: "in a repeat over a list the last write wins"
        fails:
            - 'after step 5 (drag): p shows'
            - 'after step 5 (drag): renders r[1].P: coords is'
```

```yaml case
name: 'a square whose width and height read one value takes its corner''s first coordinate, also where only the second changed'
doenetML: |
    <p name="p"><number name="l">3</number></p>
    <graph><rectangle name="r" width="$l" height="$l"/></graph>
expect:
    showsOf:
        - { name: p, shows: "3" }
steps:
    - do: drag
      name: r
      part: 3
      to: [6, 4]
      expect:
          showsOf:
              - { name: p, shows: "6" }
          renders:
              r: { vertices: [[0, 0], [6, 0], [6, 6], [0, 6]] }
    - do: drag
      name: r
      part: 3
      to: [8, 4]
      expect:
          showsOf:
              - { name: p, shows: "8" }
          renders:
              r: { vertices: [[0, 0], [8, 0], [8, 8], [0, 8]] }
    - do: drag
      name: r
      part: 3
      to: [5, 4]
      expect:
          showsOf:
              - { name: p, shows: "5" }
          renders:
              r: { vertices: [[0, 0], [5, 0], [5, 5], [0, 5]] }
    - do: drag
      name: r
      part: 3
      to: [5, 7]
      expect:
          showsOf:
              - { name: p, shows: "5" }
          renders:
              r: { vertices: [[0, 0], [5, 0], [5, 5], [0, 5]] }
```

```yaml case
name: a vertex of a polygon, a polyline, a triangle or a rectangle, or a whole polygon, whose coordinates read one value
doenetML: |
    <p name="p"><number name="x1">1</number> <math name="x2">1</math> <number name="x3">1</number> <math name="x4">1</math> <number name="x5">1</number> <math name="x6">1</math> <number name="x7">1</number> <math name="x8">1</math></p>
    <graph>
      <polygon name="c1" vertices="($x1,$x1+1) (3,4) (5,1)"/>
      <polygon name="c2" vertices="($x2,$x2+1) (3,4) (5,1)"/>
      <polyline name="c3" vertices="($x3,$x3+1) (3,4) (5,1)"/>
      <triangle name="c4" vertices="($x4,$x4+1) (3,4) (5,1)"/>
      <rectangle name="c5" vertices="($x5,$x5+1) (8,9)"/>
      <rectangle name="c6" vertices="($x6,$x6+1)" width="3" height="2"/>
      <rectangle name="c7" vertices="($x7,$x7+1)" center="(8,9)"/>
      <rectangle name="c8" center="($x8,$x8+1)"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "1 1 1 1 1 1 1 1" }
steps:
    - do: drag
      name: c1
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 1 1 1 1 1 1 1" }
          renders:
              c1: { vertices: [[3, 4], [3, 4], [5, 1]] }
    - do: drag
      name: c2
      to: [[3, 10], [5, 12], [7, 9]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 1 1 1 1 1 1" }
    - do: drag
      name: c3
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 1 1 1 1 1" }
          renders:
              c3: { vertices: [[3, 4], [3, 4], [5, 1]] }
    - do: drag
      name: c4
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 1 1 1 1" }
          renders:
              c4: { vertices: [[3, 4], [3, 4], [5, 1]] }
    - do: drag
      name: c5
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 1 1 1" }
          renders:
              c5: { vertices: [[3, 4], [8, 4], [8, 9], [3, 9]] }
    - do: drag
      name: c6
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 3 1 1" }
    - do: drag
      name: c7
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 3 3 1" }
    - do: drag
      name: c8
      to: [[2.5, 9.5], [3.5, 9.5], [3.5, 10.5], [2.5, 10.5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 3 3 3" }
          renders:
              c8: { vertices: [[2.5, 3.5], [3.5, 3.5], [3.5, 4.5], [2.5, 4.5]] }
expectedFailures:
    cells:
        ref: "#4845"
        reason: "a rectangle with a center doesn't move"
        fails:
            - 'after step 7 (drag): p shows'
            - 'after step 8 (drag): p shows'
            - 'after step 8 (drag): renders c8: vertices is'
```

```yaml case
name: 'a vertex from a repeat''s point, a list''s entry or a point, whose coordinates read one value'
doenetML: |
    <p name="p"><number name="x1">1</number> <math name="x2">1</math> <number name="x3">1</number> <math name="x4">1</math></p>
    <graph>
      <repeatForSequence name="r1" length="3" indexName="i"><point>($x1+$i,$x1+$i+1)</point></repeatForSequence><polygon name="c1" vertices="$r1"/>
      <repeatForSequence name="r2" length="3" indexName="i"><point>($x2+$i,$x2+$i+1)</point></repeatForSequence><polyline name="c2" vertices="$r2"/>
      <list name="pl" type="point">($x3,$x3+1) (3,4) (5,1)</list><polygon name="c3" vertices="$pl"/>
      <point name="P">($x4,$x4+1)</point><polygon name="c4" vertices="$P (3,4) (5,1)"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "1 1 1 1" }
steps:
    - do: drag
      name: c1
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "2 1 1 1" }
          renders:
              c1: { vertices: [[3, 4], [4, 5], [5, 6]] }
    - do: drag
      name: c2
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "2 2 1 1" }
          renders:
              c2: { vertices: [[3, 4], [4, 5], [5, 6]] }
    - do: drag
      name: c3
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "2 2 3 1" }
          renders:
              c3: { vertices: [[3, 4], [3, 4], [5, 1]] }
    - do: drag
      name: c4
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "2 2 3 3" }
          renders:
              c4: { vertices: [[3, 4], [3, 4], [5, 1]] }
```

```yaml case
name: an endpoint of a segment or a vector whose coordinates read one value, and a whole segment, vector or line
doenetML: |
    <p name="p"><number name="x1">1</number> <math name="x2">1</math> <number name="x3">1</number> <math name="x4">1</math> <number name="x5">1</number> <math name="x6">1</math> <number name="x7">1</number> <math name="x8">1</math></p>
    <graph>
      <lineSegment name="c1" endpoints="($x1,$x1+1) (3,4)"/>
      <lineSegment name="c2" endpoints="($x2,$x2+1) (3,4)"/>
      <lineSegment name="c3" endpoints="($x3,$x3+1) (2$x3,7)"/>
      <vector name="c4" head="($x4,$x4+1)" tail="(0,0)"/>
      <vector name="c5" tail="($x5,$x5+1)" head="(2$x5,7)"/>
      <vector name="c6">($x6,$x6+1)</vector>
      <vector name="c7" displacement="($x7,$x7+1)"/>
      <line name="c8" through="($x8,$x8+1) (3,4)"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "1 1 1 1 1 1 1 1" }
steps:
    - do: drag
      name: c1
      part: 1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 1 1 1 1 1 1 1" }
          renders:
              c1: { endpoints: [[3, 4], [3, 4]] }
    - do: drag
      name: c2
      to: [[3, 10], [5, 12]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 1 1 1 1 1 1" }
    - do: drag
      name: c3
      to: [[3, 10], [4, 15]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 1 1 1 1 1" }
          renders:
              c3: { endpoints: [[3, 4], [6, 15]] }
    - do: drag
      name: c4
      part: head
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 1 1 1 1" }
          renders:
              c4: { head: [3, 4] }
    - do: drag
      name: c5
      part: whole
      to: [[3, 10], [4, 15]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 1 1 1" }
          renders:
              c5: { tail: [3, 4], head: [6, 15] }
    - do: drag
      name: c6
      part: head
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 3 1 1" }
          renders:
              c6: { head: [3, 4] }
    - do: drag
      name: c7
      part: head
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 3 3 1" }
          renders:
              c7: { head: [3, 4] }
    - do: drag
      name: c8
      to: [[3, 10], [5, 12]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 3 3 3" }
```

```yaml case
name: 'a circle''s center or a point it goes through, and a point''s coords or content, whose coordinates read one value'
doenetML: |
    <p name="p"><number name="x1">1</number> <math name="x2">1</math> <number name="x3">1</number> <math name="x4">1</math> <number name="x5">1</number></p>
    <graph>
      <circle name="c1" center="($x1,$x1+1)"/>
      <circle name="c2" through="($x2,$x2+1)"/>
      <circle name="c3" through="($x3,$x3+1) (8,9)"/>
      <point name="c4" coords="($x4,$x4+1)"/>
      <point name="c5"><math>($x5,$x5+1)</math></point>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "1 1 1 1 1" }
steps:
    - do: drag
      name: c1
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 1 1 1 1" }
          renders:
              c1: { center: [3, 4] }
    - do: drag
      name: c2
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 1 1 1" }
    - do: drag
      name: c3
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 -0.5 1 1" }
    - do: drag
      name: c4
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 -0.5 3 1" }
          renders:
              c4: { coords: [3, 4] }
    - do: drag
      name: c5
      to: [3, 10]
      expect:
          showsOf:
              - { name: p, shows: "3 3 -0.5 3 3" }
          renders:
              c5: { coords: [3, 4] }
expectedFailures:
    cells:
        ref: "#4845"
        reason: "a circle through two points doesn't move"
        fails:
            - 'after step 3 (drag): p shows'
            - 'after step 4 (drag): p shows'
            - 'after step 5 (drag): p shows'
```

```yaml case
name: an action on a list whose entries read one value, or an entry typed into a math whose components do, writes the first
doenetML: |
    <p name="p"><math name="x">1</math> <number name="y">1</number> <text name="z">a</text> <math name="w">1</math></p>
    <p name="q">[$l] [$m] [$k] [$n]</p>
    <setup>
      <list name="l" type="math">$x <math>$x+1</math></list>
      <list name="m" type="number">$y <number>$y+1</number></list>
      <list name="k" type="text">$z $z</list>
      <math name="n">($w,$w+1)</math>
    </setup>
    <updateValue name="ul" target="$l" newValue="3, 7"/>
    <updateValue name="um" target="$m" newValue="3, 7"/>
    <updateValue name="uk" target="$k" newValue="c, d"/>
    <mathInput name="mi" bindValueTo="$n"/>
expect:
    showsOf:
        - { name: p, shows: "1 1 a 1" }
        - { name: q, shows: "[1, 1 + 1] [1, 2] [a, a] [( 1, 1 + 1 )]" }
steps:
    - do: click
      name: ul
      expect:
          showsOf:
              - { name: p, shows: "3 1 a 1" }
              - { name: q, shows: "[3, 3 + 1] [1, 2] [a, a] [( 1, 1 + 1 )]" }
    - do: click
      name: um
      expect:
          showsOf:
              - { name: p, shows: "3 3 a 1" }
              - { name: q, shows: "[3, 3 + 1] [3, 4] [a, a] [( 1, 1 + 1 )]" }
    - do: click
      name: uk
      expect:
          showsOf:
              - { name: p, shows: "3 3 c 1" }
              - { name: q, shows: "[3, 3 + 1] [3, 4] [c, c] [( 1, 1 + 1 )]" }
    - do: typeMath
      name: mi
      value: (3,10)
      expect:
          showsOf:
              - { name: p, shows: "3 3 c 3" }
              - { name: q, shows: "[3, 3 + 1] [3, 4] [c, c] [( 3, 3 + 1 )]" }
expectedFailures:
    cells:
        ref: "#3328, #4865"
        reason: "the last write wins in the lists of maths and of texts; the input bound to the math has a warning at load and takes no entry"
        fails:
            - "after the load: unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"mi\\\" bindValueTo=\\\"$n\\\"/>\": a request on 'mi.value' is refused: the value it would write, 'w.value', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 1 (click): p shows'
            - 'after step 1 (click): q shows'
            - "after step 1 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"mi\\\" bindValueTo=\\\"$n\\\"/>\": a request on 'mi.value' is refused: the value it would write, 'w.value', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 2 (click): p shows'
            - 'after step 2 (click): q shows'
            - "after step 2 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"mi\\\" bindValueTo=\\\"$n\\\"/>\": a request on 'mi.value' is refused: the value it would write, 'w.value', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 3 (click): p shows'
            - 'after step 3 (click): q shows'
            - "after step 3 (click): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"mi\\\" bindValueTo=\\\"$n\\\"/>\": a request on 'mi.value' is refused: the value it would write, 'w.value', reaches it along more than one path, so the request could not land where it asks"
            - 'after step 4 (typeMath): p shows'
            - 'after step 4 (typeMath): q shows'
            - "after step 4 (typeMath): unexpected warning cells-request-reaches-its-source-twice at \"<mathInput name=\\\"mi\\\" bindValueTo=\\\"$n\\\"/>\": a request on 'mi.value' is refused: the value it would write, 'w.value', reaches it along more than one path, so the request could not land where it asks"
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
  refused. So a point with a coordinate that isn't a number, `(a, 2)`, stays where it is, its other
  coordinate too.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="A">(1,2)</point><point name="B">(3,4)</point><line name="l" through="$A $B"/></graph><p>$A $B</p>` | drag `l` to (2, 2) (4, 4): `[graph] (2,2) (4,4)` |
| `<graph><point name="A">(1,2)</point><point name="B" fixed>(3,4)</point><line name="l" through="$A $B"/></graph><p>$A $B</p>` | drag `l` to (2, 2) (4, 4): `[graph] (1,2) (3,4)` |
| `<number name="x">1</number><graph><lineSegment name="s" endpoints="($x,1) (2$x,3)"/></graph>` | drag `s` to (2, 1) (3, 3): `2 [graph]` |
| `<number name="x">1</number><graph><polygon name="pg" rigid vertices="($x,0) (2$x,0) (0,1)"/></graph>` | drag `pg` to (2, 0) (3, 0) (1, 1): `1 [graph]` |
| `<graph><point name="A" fixed>(x,0)</point><point name="B">(1,1)</point><lineSegment name="s" endpoints="$A $B"/></graph><p>$B</p>` | drag `s` to (1, 0) (2, 1): `[graph] (1,1)` |
| `<graph><point name="P">(a,2)</point></graph><p>$P</p>` | drag `P` to (2, 3): `[graph] (a,2)` |

**Exceptions.** What blocks a drag: INTERACTION-1.5.

**Why.** Some uses want an object to follow its constraints and deform; an author who wants it
whole writes `rigid`. The core keeps its own state valid rather than trusting its callers: a point
can stop being a number partway through a drag, and a test or another renderer can call the action
directly.

**Related.** INTERACTION-2.4, INTERACTION-1.5, INHERITANCE-1.3.

**Status.** Known violations: #2832 (writes that disagree within one point), #4775 (both cores: a
drag moves a point with a coordinate that isn't a number, and the coordinate is lost).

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

```yaml case
name: 'a whole segment, vector, polyline, polygon or triangle whose points'' writes disagree deforms, its first point where it was dropped'
doenetML: |
    <p name="p"><math name="a">1</math> <math name="b">1</math> <math name="d">1</math> <math name="g">1</math> <math name="h">1</math></p>
    <graph>
      <lineSegment name="s" endpoints="($a,1) (2$a,3)"/>
      <vector name="v" tail="($b,1)" head="(2$b,3)"/>
      <polyline name="c" vertices="($d,1) (2$d,3) (5,5)"/>
      <polygon name="pg" vertices="($g,1) (2$g,3) (5,5)"/>
      <triangle name="t" vertices="($h,1) (2$h,3) (5,5)"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "1 1 1 1 1" }
steps:
    - do: drag
      name: s
      to: [[3, 1], [4, 3]]
      expect:
          showsOf:
              - { name: p, shows: "3 1 1 1 1" }
          renders:
              s: { endpoints: [[3, 1], [6, 3]] }
    - do: drag
      name: v
      part: whole
      to: [[3, 1], [4, 3]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 1 1 1" }
          renders:
              v: { tail: [3, 1], head: [6, 3] }
    - do: drag
      name: c
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 1 1" }
          renders:
              c: { vertices: [[3, 1], [6, 3], [7, 5]] }
    - do: drag
      name: pg
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 1" }
          renders:
              pg: { vertices: [[3, 1], [6, 3], [7, 5]] }
    - do: drag
      name: t
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3" }
          renders:
              t: { vertices: [[3, 1], [6, 3], [7, 5]] }
```

```yaml case
name: 'a rigid polyline, polygon or triangle whose vertices'' writes disagree doesn''t move, and the value they read stays as it was written'
doenetML: |
    <p name="p"><math name="d">1</math> <math name="g">1/3</math> <math name="h" format="latex">\frac{1}{3}</math></p>
    <graph>
      <polyline name="c" rigid vertices="($d,1) (2$d,3) (5,5)"/>
      <polygon name="pg" rigid vertices="($g,1) (2$g,3) (5,5)"/>
      <triangle name="t" rigid vertices="($h,1) (2$h,3) (5,5)"/>
    </graph>
    <graph><point name="free">(0,0)</point></graph>
expect:
    showsOf:
        - { name: p, shows: "1 \\frac{1}{3} \\frac{1}{3}" }
steps:
    - do: drag
      name: c
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "1 \\frac{1}{3} \\frac{1}{3}" }
          renders:
              c: { vertices: [[1, 1], [2, 3], [5, 5]] }
    - do: drag
      name: pg
      to: [[2.3333333333333335, 1], [2.6666666666666665, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "1 \\frac{1}{3} \\frac{1}{3}" }
          renders:
              pg: { vertices: [[0.3333333333333333, 1], [0.6666666666666666, 3], [5, 5]] }
    - do: drag
      name: t
      to: [[2.3333333333333335, 1], [2.6666666666666665, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "1 \\frac{1}{3} \\frac{1}{3}" }
          renders:
              t: { vertices: [[0.3333333333333333, 1], [0.6666666666666666, 3], [5, 5]] }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
    - do: load
      doenetML: |
          <p name="p"><math name="k">1/3 + 0y</math></p>
          <graph><polyline name="c" rigid vertices="($k,1) (2$k,3) (5,5)"/></graph>
      expect:
          showsOf:
              - { name: p, shows: "\\frac{1}{3} + 0 y" }
          renders:
              c: { vertices: [[0.3333333333333333, 1], [0.6666666666666666, 3], [5, 5]] }
    - do: drag
      name: c
      to: [[2.3333333333333335, 1], [2.6666666666666665, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "\\frac{1}{3} + 0 y" }
          renders:
              c: { vertices: [[0.3333333333333333, 1], [0.6666666666666666, 3], [5, 5]] }
expectedFailures:
    cells:
        ref: "#4846"
        reason: "a vertex at x = 1/3 + 0y has no x"
        fails:
            - 'after step 5 (load): renders c: vertices is'
            - 'after step 6 (drag): renders c: vertices is'
```

```yaml case
name: 'a whole segment, polyline, polygon or triangle whose points'' writes agree moves rigidly, rigid or not'
doenetML: |
    <p name="p"><math name="a">1</math> <math name="b">1</math> <math name="c">1</math> <math name="d">1</math> <math name="e">1</math> <math name="f">1</math> <math name="g">1</math></p>
    <graph>
      <lineSegment name="s" endpoints="($a,1) ($a+1,3)"/>
      <polyline name="l" vertices="($b,1) ($b+1,3) (5,5)"/>
      <polygon name="pg" vertices="($c,1) ($c+1,3) (5,5)"/>
      <triangle name="t" vertices="($d,1) ($d+1,3) (5,5)"/>
      <polyline name="rl" rigid vertices="($e,1) ($e+1,3) (5,5)"/>
      <polygon name="rpg" rigid vertices="($f,1) ($f+1,3) (5,5)"/>
      <triangle name="rt" rigid vertices="($g,1) ($g+1,3) (5,5)"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "1 1 1 1 1 1 1" }
steps:
    - do: drag
      name: s
      to: [[3, 1], [4, 3]]
      expect:
          showsOf:
              - { name: p, shows: "3 1 1 1 1 1 1" }
          renders:
              s: { endpoints: [[3, 1], [4, 3]] }
    - do: drag
      name: l
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 1 1 1 1 1" }
          renders:
              l: { vertices: [[3, 1], [4, 3], [7, 5]] }
    - do: drag
      name: pg
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 1 1 1 1" }
          renders:
              pg: { vertices: [[3, 1], [4, 3], [7, 5]] }
    - do: drag
      name: t
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 1 1 1" }
          renders:
              t: { vertices: [[3, 1], [4, 3], [7, 5]] }
    - do: drag
      name: rl
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 1 1" }
          renders:
              rl: { vertices: [[3, 1], [4, 3], [7, 5]] }
    - do: drag
      name: rpg
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 3 1" }
          renders:
              rpg: { vertices: [[3, 1], [4, 3], [7, 5]] }
    - do: drag
      name: rt
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "3 3 3 3 3 3 3" }
          renders:
              rt: { vertices: [[3, 1], [4, 3], [7, 5]] }
```

```yaml case
name: 'a polyline or polygon whose vertices'' writes agree but for rounding moves rigidly by where its vertex on a grid lands, rigid or not'
doenetML: |
    <p name="p"><math name="xpl">0.1</math> <math name="xpg">0.1</math> <math name="xrl">0.1</math> <math name="xrpg">0.1</math></p>
    <graph>
      <point name="Apl">(5,5)<constrainToGrid/></point>
      <polyline name="pl" vertices="($xpl,1) ($xpl+0.1,3) $Apl"/>
      <point name="Apg">(5,5)<constrainToGrid/></point>
      <polygon name="pg" vertices="($xpg,1) ($xpg+0.1,3) $Apg"/>
      <point name="Arl">(5,5)<constrainToGrid/></point>
      <polyline name="rl" rigid vertices="($xrl,1) ($xrl+0.1,3) $Arl"/>
      <point name="Arpg">(5,5)<constrainToGrid/></point>
      <polygon name="rpg" rigid vertices="($xrpg,1) ($xrpg+0.1,3) $Arpg"/>
    </graph>
expect:
    renders:
        pl: { vertices: [[0.1, 1], [0.2, 3], [5, 5]] }
        pg: { vertices: [[0.1, 1], [0.2, 3], [5, 5]] }
        rl: { vertices: [[0.1, 1], [0.2, 3], [5, 5]] }
        rpg: { vertices: [[0.1, 1], [0.2, 3], [5, 5]] }
steps:
    - do: drag
      name: pl
      to: [[0.7, 1], [0.8, 3], [5.6, 5]]
      expect:
          renders:
              pl: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: pl
      to: [[1.4300000000000002, 1], [1.53, 3], [6.33, 5]]
      expect:
          renders:
              pl: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: pg
      to: [[0.7, 1], [0.8, 3], [5.6, 5]]
      expect:
          renders:
              pg: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: pg
      to: [[1.4300000000000002, 1], [1.53, 3], [6.33, 5]]
      expect:
          renders:
              pg: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: rl
      to: [[0.7, 1], [0.8, 3], [5.6, 5]]
      expect:
          renders:
              rl: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: rl
      to: [[1.4300000000000002, 1], [1.53, 3], [6.33, 5]]
      expect:
          renders:
              rl: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: rpg
      to: [[0.7, 1], [0.8, 3], [5.6, 5]]
      expect:
          renders:
              rpg: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: rpg
      to: [[1.4300000000000002, 1], [1.53, 3], [6.33, 5]]
      expect:
          renders:
              rpg: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
```

```yaml case
name: 'writes that differ by rounding alone agree at zero too: the shape moves rigidly, rigid or not'
doenetML: |
    <p name="p"><math name="xpl">0.2</math> <math name="xpg">0.2</math> <math name="xrl">0.2</math> <math name="xrpg">0.2</math></p>
    <graph>
      <point name="Apl">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polyline name="pl" vertices="($xpl,1) ($xpl+0.1,3) $Apl"/>
      <point name="Apg">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polygon name="pg" vertices="($xpg,1) ($xpg+0.1,3) $Apg"/>
      <point name="Arl">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polyline name="rl" rigid vertices="($xrl,1) ($xrl+0.1,3) $Arl"/>
      <point name="Arpg">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polygon name="rpg" rigid vertices="($xrpg,1) ($xrpg+0.1,3) $Arpg"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "0.2 0.2 0.2 0.2" }
steps:
    - do: drag
      name: pl
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              pl: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
    - do: drag
      name: pg
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              pg: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
    - do: drag
      name: rl
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              rl: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
    - do: drag
      name: rpg
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              rpg: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
```

```yaml case
name: 'writes that differ by rounding alone, to a tuple read whole and by its x, agree: the shape moves rigidly, rigid or not'
doenetML: |
    <p name="p"><math name="Ppl">(0.2,1)</math> <math name="Ppg">(0.2,1)</math> <math name="Prl">(0.2,1)</math> <math name="Prpg">(0.2,1)</math></p>
    <graph>
      <point name="Apl">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polyline name="pl" vertices="$Ppl ($Ppl.x+0.1,3) $Apl"/>
      <point name="Apg">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polygon name="pg" vertices="$Ppg ($Ppg.x+0.1,3) $Apg"/>
      <point name="Arl">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polyline name="rl" rigid vertices="$Prl ($Prl.x+0.1,3) $Arl"/>
      <point name="Arpg">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polygon name="rpg" rigid vertices="$Prpg ($Prpg.x+0.1,3) $Arpg"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "( 0.2, 1 ) ( 0.2, 1 ) ( 0.2, 1 ) ( 0.2, 1 )" }
steps:
    - do: drag
      name: pl
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              pl: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
    - do: drag
      name: pg
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              pg: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
    - do: drag
      name: rl
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              rl: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
    - do: drag
      name: rpg
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              rpg: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
```

```yaml case
name: 'writes that differ by rounding alone, to a math written in LaTeX, agree: the shape moves rigidly, rigid or not'
doenetML: |
    <p name="p"><math name="xpl" format="latex">\frac{1}{5}</math> <math name="xpg" format="latex">\frac{1}{5}</math> <math name="xrl" format="latex">\frac{1}{5}</math> <math name="xrpg" format="latex">\frac{1}{5}</math></p>
    <graph>
      <point name="Apl">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polyline name="pl" vertices="($xpl,1) ($xpl+0.1,3) $Apl"/>
      <point name="Apg">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polygon name="pg" vertices="($xpg,1) ($xpg+0.1,3) $Apg"/>
      <point name="Arl">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polyline name="rl" rigid vertices="($xrl,1) ($xrl+0.1,3) $Arl"/>
      <point name="Arpg">(5,5)<constrainToGrid dx="0.1" dy="0.1"/></point>
      <polygon name="rpg" rigid vertices="($xrpg,1) ($xrpg+0.1,3) $Arpg"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "\\frac{1}{5} \\frac{1}{5} \\frac{1}{5} \\frac{1}{5}" }
steps:
    - do: drag
      name: pl
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              pl: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
    - do: drag
      name: pg
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              pg: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
    - do: drag
      name: rl
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              rl: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
    - do: drag
      name: rpg
      to: [[-0.00999999999999998, 1], [0.09, 3], [4.79, 5]]
      expect:
          renders:
              rpg: { vertices: [[0, 1], [0.1, 3], [4.8, 5]] }
expectedFailures:
    cells:
        ref: "#4844"
        reason: "a shape reading a math written as a fraction, beside a vertex on a grid, doesn't move"
        fails:
            - 'after step 1 (drag): renders pl: vertices is'
            - 'after step 2 (drag): renders pg: vertices is'
            - 'after step 3 (drag): renders rl: vertices is'
            - 'after step 4 (drag): renders rpg: vertices is'
```

```yaml case
name: a shape reading a tuple whole and by its x, its writes differing by rounding alone, moves rigidly by where its vertex on a grid lands
doenetML: |
    <p name="p"><math name="Ppl">(0.1,1)</math> <math name="Ppg">(0.1,1)</math> <math name="Prl">(0.1,1)</math> <math name="Prpg">(0.1,1)</math></p>
    <graph>
      <point name="Apl">(5,5)<constrainToGrid/></point>
      <polyline name="pl" vertices="$Ppl ($Ppl.x+0.1,3) $Apl"/>
      <point name="Apg">(5,5)<constrainToGrid/></point>
      <polygon name="pg" vertices="$Ppg ($Ppg.x+0.1,3) $Apg"/>
      <point name="Arl">(5,5)<constrainToGrid/></point>
      <polyline name="rl" rigid vertices="$Prl ($Prl.x+0.1,3) $Arl"/>
      <point name="Arpg">(5,5)<constrainToGrid/></point>
      <polygon name="rpg" rigid vertices="$Prpg ($Prpg.x+0.1,3) $Arpg"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "( 0.1, 1 ) ( 0.1, 1 ) ( 0.1, 1 ) ( 0.1, 1 )" }
steps:
    - do: drag
      name: pl
      to: [[0.7, 1], [0.8, 3], [5.6, 5]]
      expect:
          renders:
              pl: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: pl
      to: [[1.4300000000000002, 1], [1.53, 3], [6.33, 5]]
      expect:
          renders:
              pl: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: pg
      to: [[0.7, 1], [0.8, 3], [5.6, 5]]
      expect:
          renders:
              pg: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: pg
      to: [[1.4300000000000002, 1], [1.53, 3], [6.33, 5]]
      expect:
          renders:
              pg: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: rl
      to: [[0.7, 1], [0.8, 3], [5.6, 5]]
      expect:
          renders:
              rl: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: rl
      to: [[1.4300000000000002, 1], [1.53, 3], [6.33, 5]]
      expect:
          renders:
              rl: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: rpg
      to: [[0.7, 1], [0.8, 3], [5.6, 5]]
      expect:
          renders:
              rpg: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
    - do: drag
      name: rpg
      to: [[1.4300000000000002, 1], [1.53, 3], [6.33, 5]]
      expect:
          renders:
              rpg: { vertices: [[1.1, 1], [1.2, 3], [6, 5]] }
```

```yaml case
name: a shape reading a tuple whole and by its x moves rigidly by where its attracted vertex lands, rigid or not
doenetML: |
    <p name="p"><math name="Ppl">(0,1)</math> <math name="Ppg">(0,1)</math> <math name="Prl">(0,1)</math> <math name="Prpg">(0,1)</math></p>
    <graph>
      <point name="Apl">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polyline name="pl" vertices="$Ppl ($Ppl.x+0.1,3) $Apl"/>
      <point name="Apg">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polygon name="pg" vertices="$Ppg ($Ppg.x+0.1,3) $Apg"/>
      <point name="Arl">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polyline name="rl" rigid vertices="$Prl ($Prl.x+0.1,3) $Arl"/>
      <point name="Arpg">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polygon name="rpg" rigid vertices="$Prpg ($Prpg.x+0.1,3) $Arpg"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "(0,1) (0,1) (0,1) (0,1)" }
steps:
    - do: drag
      name: pl
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              pl: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
    - do: drag
      name: pg
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              pg: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
    - do: drag
      name: rl
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              rl: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
    - do: drag
      name: rpg
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              rpg: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
```

```yaml case
name: a shape reading a tuple written in LaTeX whole and by its x moves rigidly by where its attracted vertex lands, rigid or not
doenetML: |
    <p name="p"><math name="Ppl" format="latex">\left(0,1\right)</math> <math name="Ppg" format="latex">\left(0,1\right)</math> <math name="Prl" format="latex">\left(0,1\right)</math> <math name="Prpg" format="latex">\left(0,1\right)</math></p>
    <graph>
      <point name="Apl">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polyline name="pl" vertices="$Ppl ($Ppl.x+0.1,3) $Apl"/>
      <point name="Apg">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polygon name="pg" vertices="$Ppg ($Ppg.x+0.1,3) $Apg"/>
      <point name="Arl">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polyline name="rl" rigid vertices="$Prl ($Prl.x+0.1,3) $Arl"/>
      <point name="Arpg">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polygon name="rpg" rigid vertices="$Prpg ($Prpg.x+0.1,3) $Arpg"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "(0,1) (0,1) (0,1) (0,1)" }
steps:
    - do: drag
      name: pl
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              pl: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
    - do: drag
      name: pg
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              pg: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
    - do: drag
      name: rl
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              rl: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
    - do: drag
      name: rpg
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              rpg: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
expectedFailures:
    cells:
        ref: "#4844"
        reason: "a shape reading a tuple written in LaTeX, beside a constrained vertex, doesn't move"
        fails:
            - 'after step 1 (drag): renders pl: vertices is'
            - 'after step 2 (drag): renders pg: vertices is'
            - 'after step 3 (drag): renders rl: vertices is'
            - 'after step 4 (drag): renders rpg: vertices is'
```

```yaml case
name: a shape reading a tuple, one entry of it from another math, whole and by its x moves rigidly by where its attracted vertex lands, rigid or not
doenetML: |
    <p name="p"><math name="bpl">1</math> <math name="Ppl">(0,$bpl)</math> <math name="bpg">1</math> <math name="Ppg">(0,$bpg)</math> <math name="brl">1</math> <math name="Prl">(0,$brl)</math> <math name="brpg">1</math> <math name="Prpg">(0,$brpg)</math></p>
    <graph>
      <point name="Apl">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polyline name="pl" vertices="$Ppl ($Ppl.x+0.1,3) $Apl"/>
      <point name="Apg">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polygon name="pg" vertices="$Ppg ($Ppg.x+0.1,3) $Apg"/>
      <point name="Arl">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polyline name="rl" rigid vertices="$Prl ($Prl.x+0.1,3) $Arl"/>
      <point name="Arpg">(5,5)<attractTo><point>(5.4,5.3)</point></attractTo></point>
      <polygon name="rpg" rigid vertices="$Prpg ($Prpg.x+0.1,3) $Arpg"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "1 (0,1) 1 (0,1) 1 (0,1) 1 (0,1)" }
steps:
    - do: drag
      name: pl
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              pl: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
    - do: drag
      name: pg
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              pg: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
    - do: drag
      name: rl
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              rl: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
    - do: drag
      name: rpg
      to: [[0.33, 1], [0.43000000000000005, 3], [5.33, 5]]
      expect:
          renders:
              rpg: { vertices: [[0.4, 1.3], [0.5, 3.3], [5.4, 5.3]] }
```

```yaml case
name: a shape reading a tuple whole and by its x moves rigidly by where its vertex on a grid lands, rigid or not
doenetML: |
    <p name="p"><math name="Ppl">(0,1)</math> <math name="Ppg">(0,1)</math> <math name="Prl">(0,1)</math> <math name="Prpg">(0,1)</math></p>
    <graph>
      <point name="Apl">(5,5)<constrainToGrid/></point>
      <polyline name="pl" vertices="$Ppl ($Ppl.x+0.1,3) $Apl"/>
      <point name="Apg">(5,5)<constrainToGrid/></point>
      <polygon name="pg" vertices="$Ppg ($Ppg.x+0.1,3) $Apg"/>
      <point name="Arl">(5,5)<constrainToGrid/></point>
      <polyline name="rl" rigid vertices="$Prl ($Prl.x+0.1,3) $Arl"/>
      <point name="Arpg">(5,5)<constrainToGrid/></point>
      <polygon name="rpg" rigid vertices="$Prpg ($Prpg.x+0.1,3) $Arpg"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "(0,1) (0,1) (0,1) (0,1)" }
steps:
    - do: drag
      name: pl
      to: [[0.6, 1.33], [0.7, 3.33], [5.6, 5.33]]
      expect:
          renders:
              pl: { vertices: [[1, 1], [1.1, 3], [6, 5]] }
    - do: drag
      name: pg
      to: [[0.6, 1.33], [0.7, 3.33], [5.6, 5.33]]
      expect:
          renders:
              pg: { vertices: [[1, 1], [1.1, 3], [6, 5]] }
    - do: drag
      name: rl
      to: [[0.6, 1.33], [0.7, 3.33], [5.6, 5.33]]
      expect:
          renders:
              rl: { vertices: [[1, 1], [1.1, 3], [6, 5]] }
    - do: drag
      name: rpg
      to: [[0.6, 1.33], [0.7, 3.33], [5.6, 5.33]]
      expect:
          renders:
              rpg: { vertices: [[1, 1], [1.1, 3], [6, 5]] }
```

```yaml case
name: 'a shape reading one value itself and through a math that reads it, where the writes disagree, deforms, and a rigid one doesn''t move'
doenetML: |
    <p name="p"><math name="P">(1,2)</math> <math name="R">$P</math> <math name="Q">(1,2)</math> <math name="S">$Q</math> <math name="m">$W</math></p>
    <graph>
      <polygon name="pg" vertices="($P.x,1) (2$R.x,3) (5,5)"/>
      <polyline name="rl" rigid vertices="($Q.x,1) (2$S.x,3) (5,5)"/>
      <point name="W">(1,2)</point>
      <polygon name="rpg" rigid vertices="($W.x,1) (2$m.x,3) (5,5)"/>
    </graph>
    <graph><point name="free">(0,0)</point></graph>
expect:
    showsOf:
        - { name: p, shows: "(1,2) (1,2) (1,2) (1,2) (1,2)" }
steps:
    - do: drag
      name: pg
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "(3,2) (3,2) (1,2) (1,2) (1,2)" }
          renders:
              pg: { vertices: [[3, 1], [6, 3], [7, 5]] }
    - do: drag
      name: rl
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "(3,2) (3,2) (1,2) (1,2) (1,2)" }
          renders:
              rl: { vertices: [[1, 1], [2, 3], [5, 5]] }
    - do: drag
      name: rpg
      to: [[3, 1], [4, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "(3,2) (3,2) (1,2) (1,2) (1,2)" }
          renders:
              rpg: { vertices: [[1, 1], [2, 3], [5, 5]] }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: a shape reading a point itself and through a math of the point deforms where the writes disagree and moves rigidly where they agree
doenetML: |
    <p name="p"><math name="m">$P</math> <math name="n">$Q</math> <math name="k">$R</math> <math name="j">$S</math></p>
    <graph>
      <point name="P">(1,5)</point>
      <lineSegment name="s" endpoints="($P.x,1) (2$m.x,3)"/>
      <point name="Q">(1,5)</point>
      <polygon name="pg" vertices="($Q.x,1) (2$n.x,3) (5,5)"/>
      <point name="R">(-3,2)</point>
      <polygon name="q" vertices="($R.x,1) (2$k.x,3) (5,5)"/>
      <point name="S">(1,5)</point>
      <polygon name="a" vertices="$S ($j.x+1,3) (5,5)"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "(1,5) (1,5) (-3,2) (1,5)" }
steps:
    - do: drag
      name: s
      to: [[3, 1], [4, 3]]
      expect:
          renders:
              P: { coords: [3, 5] }
              s: { endpoints: [[3, 1], [6, 3]] }
    - do: drag
      name: pg
      to: [[1.5, 1], [2.5, 3], [5.5, 5]]
      expect:
          renders:
              Q: { coords: [1.5, 5] }
              pg: { vertices: [[1.5, 1], [3, 3], [5.5, 5]] }
    - do: drag
      name: q
      to: [[-3.5, 1], [-6.5, 3], [4.5, 5]]
      expect:
          renders:
              R: { coords: [-3.5, 2] }
              q: { vertices: [[-3.5, 1], [-7, 3], [4.5, 5]] }
    - do: drag
      name: a
      to: [[3, 6], [4, 4], [7, 6]]
      expect:
          renders:
              S: { coords: [3, 6] }
              a: { vertices: [[3, 6], [4, 4], [7, 6]] }
```

```yaml case
name: a drag of a rigid shape that is refused sets off no trigger and submits no answer; a change that is kept does
doenetML: |
    <p name="p"><math name="x">1/3</math> <number name="n">0</number> $a.numSubmissions $a.creditAchieved</p>
    <graph>
      <polygon name="pg" rigid vertices="($x,1) (2$x,3) (5,5)"/>
      <polyline name="c" rigid vertices="($x,1) (2$x,3) (5,5)"/>
    </graph>
    <updateValue triggerWhen="$x > 1" target="$n" newValue="$n+1" type="number"/>
    <answer name="a"><award><when>$x > 1</when></award></answer>
    <callAction triggerWhen="$x > 1" target="$a" actionName="submitAnswer"/>
    <mathInput name="mi" bindValueTo="$x"/>
expect:
    showsOf:
        - { name: p, shows: "\\frac{1}{3} 0 0 0" }
steps:
    - do: drag
      name: pg
      to: [[2.3333333333333335, 1], [2.6666666666666665, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "\\frac{1}{3} 0 0 0" }
    - do: drag
      name: c
      to: [[2.3333333333333335, 1], [2.6666666666666665, 3], [7, 5]]
      expect:
          showsOf:
              - { name: p, shows: "\\frac{1}{3} 0 0 0" }
    - do: typeMath
      name: mi
      value: "2"
      expect:
          showsOf:
              - { name: p, shows: "2 1 1 1" }
```

```yaml case
name: 'a whole segment with an endpoint from a fixed point doesn''t move'
doenetML: |
    <p name="p"><math name="x">1</math></p>
    <graph>
      <point name="B" fixed>(2,3)</point>
      <lineSegment name="s" endpoints="($x,1) $B"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "1" }
steps:
    - do: drag
      name: s
      to: [[3, 1], [4, 3]]
      expect:
          showsOf:
              - { name: p, shows: "1" }
          renders:
              s: { endpoints: [[1, 1], [2, 3]] }
    - do: drag
      name: s
      part: 1
      to: [3, 1]
      expect:
          showsOf:
              - { name: p, shows: "3" }
          renders:
              s: { endpoints: [[3, 1], [2, 3]] }
```

```yaml case
name: 'a shape written from another polygon''s vertices, dragged whole, moves both rigidly by where a vertex on a grid lands, rigid or not'
doenetML: |
    <graph>
      <point name="A1">(1,2)<constrainToGrid/></point>
      <polygon name="s1" vertices="$A1 (4,1) (3,5)"/>
      <polygon name="o1" vertices="$s1.vertices"/>
    </graph>
    <graph>
      <point name="A2">(1,2)<constrainToGrid/></point>
      <polygon name="s2" vertices="$A2 (4,1) (3,5)"/>
      <polyline name="o2" vertices="$s2.vertices"/>
    </graph>
    <graph>
      <point name="A3">(1,2)<constrainToGrid/></point>
      <polygon name="s3" vertices="$A3 (4,1) (3,5)"/>
      <triangle name="o3" vertices="$s3.vertices"/>
    </graph>
    <graph>
      <point name="A4">(1,2)<constrainToGrid/></point>
      <polygon name="s4" vertices="$A4 (4,1) (3,5)"/>
      <polygon name="o4" rigid vertices="$s4.vertices"/>
    </graph>
    <graph>
      <point name="A5">(1,2)<constrainToGrid/></point>
      <polygon name="s5" vertices="$A5 (4,1) (3,5)"/>
      <polyline name="o5" rigid vertices="$s5.vertices"/>
    </graph>
    <graph>
      <point name="A6">(1,2)<constrainToGrid/></point>
      <polygon name="s6" vertices="$A6 (4,1) (3,5)"/>
      <triangle name="o6" rigid vertices="$s6.vertices"/>
    </graph>
expect:
    renders:
        o1: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o2: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o3: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o4: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o5: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o6: { vertices: [[1, 2], [4, 1], [3, 5]] }
steps:
    - do: drag
      name: o1
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o1: { vertices: [[2, 2], [5, 1], [4, 5]] }
              s1: { vertices: [[2, 2], [5, 1], [4, 5]] }
    - do: drag
      name: o2
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o2: { vertices: [[2, 2], [5, 1], [4, 5]] }
              s2: { vertices: [[2, 2], [5, 1], [4, 5]] }
    - do: drag
      name: o3
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o3: { vertices: [[2, 2], [5, 1], [4, 5]] }
              s3: { vertices: [[2, 2], [5, 1], [4, 5]] }
    - do: drag
      name: o4
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o4: { vertices: [[2, 2], [5, 1], [4, 5]] }
              s4: { vertices: [[2, 2], [5, 1], [4, 5]] }
    - do: drag
      name: o5
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o5: { vertices: [[2, 2], [5, 1], [4, 5]] }
              s5: { vertices: [[2, 2], [5, 1], [4, 5]] }
    - do: drag
      name: o6
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o6: { vertices: [[2, 2], [5, 1], [4, 5]] }
              s6: { vertices: [[2, 2], [5, 1], [4, 5]] }
```

```yaml case
name: 'a shape written from another polygon''s vertices, one of them a fixed point, isn''t moved whole, rigid or not'
doenetML: |
    <graph>
      <point name="A1" fixed>(1,2)</point>
      <polygon name="s1" vertices="$A1 (4,1) (3,5)"/>
      <polygon name="o1" vertices="$s1.vertices"/>
    </graph>
    <graph>
      <point name="A2" fixed>(1,2)</point>
      <polygon name="s2" vertices="$A2 (4,1) (3,5)"/>
      <polyline name="o2" vertices="$s2.vertices"/>
    </graph>
    <graph>
      <point name="A3" fixed>(1,2)</point>
      <polygon name="s3" vertices="$A3 (4,1) (3,5)"/>
      <triangle name="o3" vertices="$s3.vertices"/>
    </graph>
    <graph>
      <point name="A4" fixed>(1,2)</point>
      <polygon name="s4" vertices="$A4 (4,1) (3,5)"/>
      <polygon name="o4" rigid vertices="$s4.vertices"/>
    </graph>
    <graph>
      <point name="A5" fixed>(1,2)</point>
      <polygon name="s5" vertices="$A5 (4,1) (3,5)"/>
      <polyline name="o5" rigid vertices="$s5.vertices"/>
    </graph>
    <graph>
      <point name="A6" fixed>(1,2)</point>
      <polygon name="s6" vertices="$A6 (4,1) (3,5)"/>
      <triangle name="o6" rigid vertices="$s6.vertices"/>
    </graph>
expect:
    renders:
        o1: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o2: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o3: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o4: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o5: { vertices: [[1, 2], [4, 1], [3, 5]] }
        o6: { vertices: [[1, 2], [4, 1], [3, 5]] }
steps:
    - do: drag
      name: o1
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o1: { vertices: [[1, 2], [4, 1], [3, 5]] }
              s1: { vertices: [[1, 2], [4, 1], [3, 5]] }
    - do: drag
      name: o2
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o2: { vertices: [[1, 2], [4, 1], [3, 5]] }
              s2: { vertices: [[1, 2], [4, 1], [3, 5]] }
    - do: drag
      name: o3
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o3: { vertices: [[1, 2], [4, 1], [3, 5]] }
              s3: { vertices: [[1, 2], [4, 1], [3, 5]] }
    - do: drag
      name: o4
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o4: { vertices: [[1, 2], [4, 1], [3, 5]] }
              s4: { vertices: [[1, 2], [4, 1], [3, 5]] }
    - do: drag
      name: o5
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o5: { vertices: [[1, 2], [4, 1], [3, 5]] }
              s5: { vertices: [[1, 2], [4, 1], [3, 5]] }
    - do: drag
      name: o6
      to: [[1.6, 1.8], [4.6, 0.8], [3.6, 4.8]]
      expect:
          renders:
              o6: { vertices: [[1, 2], [4, 1], [3, 5]] }
              s6: { vertices: [[1, 2], [4, 1], [3, 5]] }
    - do: drag
      name: o1
      part: 2
      to: [4, 0]
      expect:
          renders:
              o1: { vertices: [[1, 2], [4, 0], [3, 5]] }
              s1: { vertices: [[1, 2], [4, 0], [3, 5]] }
```

```yaml case
name: a rigid polygon, or one with preserveSimilarity, with vertices on two grids moves whole by the nearest translation both accept
doenetML: |
    <graph>
      <point name="P"><constrainToGrid/></point>
      <point name="Q"><constrainToGrid xOffset="0.5" yOffset="0.5" dx="1/3"/></point>
      <polygon name="pg" rigid vertices="$P $Q (-3,2) (-2,-1)"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[0, 0], [0.16666666666666666, 0.5], [-3, 2], [-2, -1]] }
steps:
    - do: drag
      name: pg
      to: [[0.6, -0.2], [0.7666666666666666, 0.3], [-2.4, 1.8], [-1.4, -1.2]]
      expect:
          renders:
              pg: { vertices: [[1, 0], [1.1666666666666667, 0.5], [-2, 2], [-1, -1]] }
    - do: drag
      name: pg
      to: [[2, 1], [2.166666666666667, 1.5], [-1, 3], [0, 0]]
      expect:
          renders:
              pg: { vertices: [[2, 1], [2.166666666666667, 1.5], [-1, 3], [0, 0]] }
    - do: drag
      name: pg
      to: [[2.4, 1.4], [2.566666666666667, 1.9], [-0.6, 3.4], [0.4, 0.4]]
      expect:
          renders:
              pg: { vertices: [[2, 1], [2.166666666666667, 1.5], [-1, 3], [0, 0]] }
    - do: drag
      name: pg
      to: [[4.3, -0.7], [4.466666666666667, -0.19999999999999996], [1.2999999999999998, 1.3], [2.3, -1.7]]
      expect:
          renders:
              pg: { vertices: [[4, -1], [4.166666666666667, -0.5], [1, 1], [2, -2]] }
    - do: load
      doenetML: |
          <graph>
            <point name="P"><constrainToGrid/></point>
            <point name="Q"><constrainToGrid xOffset="0.5" yOffset="0.5" dx="1/3"/></point>
            <polygon name="pg" preserveSimilarity vertices="$P $Q (-3,2) (-2,-1)"/>
          </graph>
      expect:
          renders:
              pg: { vertices: [[0, 0], [0.16666666666666666, 0.5], [-3, 2], [-2, -1]] }
    - do: drag
      name: pg
      to: [[0.6, -0.2], [0.7666666666666666, 0.3], [-2.4, 1.8], [-1.4, -1.2]]
      expect:
          renders:
              pg: { vertices: [[1, 0], [1.1666666666666667, 0.5], [-2, 2], [-1, -1]] }
    - do: drag
      name: pg
      to: [[2, 1], [2.166666666666667, 1.5], [-1, 3], [0, 0]]
      expect:
          renders:
              pg: { vertices: [[2, 1], [2.166666666666667, 1.5], [-1, 3], [0, 0]] }
    - do: drag
      name: pg
      to: [[2.4, 1.4], [2.566666666666667, 1.9], [-0.6, 3.4], [0.4, 0.4]]
      expect:
          renders:
              pg: { vertices: [[2, 1], [2.166666666666667, 1.5], [-1, 3], [0, 0]] }
    - do: drag
      name: pg
      to: [[4.3, -0.7], [4.466666666666667, -0.19999999999999996], [1.2999999999999998, 1.3], [2.3, -1.7]]
      expect:
          renders:
              pg: { vertices: [[4, -1], [4.166666666666667, -0.5], [1, 1], [2, -2]] }
expectedFailures:
    cells:
        ref: "#4142"
        reason: "the vertices snap apart: the polygon is deformed"
        fails:
            - 'after step 1 (drag): renders pg: vertices is'
            - 'after step 2 (drag): renders pg: vertices is'
            - 'after step 3 (drag): renders pg: vertices is'
            - 'after step 4 (drag): renders pg: vertices is'
            - 'after step 6 (drag): renders pg: vertices is'
            - 'after step 7 (drag): renders pg: vertices is'
            - 'after step 8 (drag): renders pg: vertices is'
            - 'after step 9 (drag): renders pg: vertices is'
```

```yaml case
name: 'a rigid polygon, or one with preserveSimilarity, with vertices on two grids isn''t turned by its first vertex: no turn keeps both on their grids'
doenetML: |
    <graph>
      <point name="P"><constrainToGrid/></point>
      <point name="Q"><constrainToGrid xOffset="0.5" yOffset="0.5" dx="1/3"/></point>
      <polygon name="pg" rigid vertices="$P $Q (-3,2) (-2,-1)"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[0, 0], [0.16666666666666666, 0.5], [-3, 2], [-2, -1]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [1.2, 0.4]
      expect:
          renders:
              pg: { vertices: [[0, 0], [0.16666666666666666, 0.5], [-3, 2], [-2, -1]] }
    - do: drag
      name: pg
      part: 1
      to: [0.3, -2.6]
      expect:
          renders:
              pg: { vertices: [[0, 0], [0.16666666666666666, 0.5], [-3, 2], [-2, -1]] }
    - do: load
      doenetML: |
          <graph>
            <point name="P"><constrainToGrid/></point>
            <point name="Q"><constrainToGrid xOffset="0.5" yOffset="0.5" dx="1/3"/></point>
            <polygon name="pg" preserveSimilarity vertices="$P $Q (-3,2) (-2,-1)"/>
          </graph>
      expect:
          renders:
              pg: { vertices: [[0, 0], [0.16666666666666666, 0.5], [-3, 2], [-2, -1]] }
    - do: drag
      name: pg
      part: 1
      to: [1.2, 0.4]
      expect:
          renders:
              pg: { vertices: [[0, 0], [0.16666666666666666, 0.5], [-3, 2], [-2, -1]] }
    - do: drag
      name: pg
      part: 1
      to: [0.3, -2.6]
      expect:
          renders:
              pg: { vertices: [[0, 0], [0.16666666666666666, 0.5], [-3, 2], [-2, -1]] }
    - do: drag
      name: pg
      to: [[1, 1], [1.1666666666666667, 1.5], [-2, 3], [-1, 0]]
      expect:
          renders:
              pg: { vertices: [[1, 1], [1.1666666666666667, 1.5], [-2, 3], [-1, 0]] }
expectedFailures:
    cells:
        ref: "#4142"
        reason: "the vertices snap apart: the polygon is deformed"
        fails:
            - 'after step 1 (drag): renders pg: vertices is'
            - 'after step 2 (drag): renders pg: vertices is'
            - 'after step 4 (drag): renders pg: vertices is'
            - 'after step 5 (drag): renders pg: vertices is'
            - 'after step 6 (drag): renders pg: vertices is'
```

```yaml case
name: 'a rigid polygon whose vertices'' constraints accept different places moves only where all do'
doenetML: |
    <graph>
      <point name="A">(2,2)<constrainToGrid dx="2" dy="2"/></point>
      <point name="B">(4,1)<constrainToGrid/></point>
      <polygon name="pg" rigid vertices="$A $B (3,5)"/>
    </graph>
    <graph>
      <point name="C">(0,0)<constrainTo><point>(0,0)</point><point>(1,0)</point></constrainTo></point>
      <point name="D">(3,0)<constrainTo><point>(3,0)</point><point>(5,0)</point></constrainTo></point>
      <polygon name="q" rigid vertices="$C $D (2,2)"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[2, 2], [4, 1], [3, 5]] }
steps:
    - do: drag
      name: pg
      to: [[3.3, 2.2], [5.3, 1.2], [4.3, 5.2]]
      expect:
          renders:
              pg: { vertices: [[4, 2], [6, 1], [5, 5]] }
    - do: drag
      name: pg
      to: [[4.6, 1.8], [6.6, 0.8], [5.6, 4.8]]
      expect:
          renders:
              pg: { vertices: [[4, 2], [6, 1], [5, 5]] }
    - do: drag
      name: q
      to: [[1.6, 0], [4.6, 0], [3.6, 2]]
      expect:
          renders:
              q: { vertices: [[0, 0], [3, 0], [2, 2]] }
expectedFailures:
    cells:
        ref: "#4142"
        reason: "the vertices snap apart: the polygon is deformed"
        fails:
            - 'after step 1 (drag): renders pg: vertices is'
            - 'after step 2 (drag): renders pg: vertices is'
            - 'after step 3 (drag): renders q: vertices is'
```

```yaml case
name: a drag of a vertex whose constraints would turn the polygon over leaves it as it was
doenetML: |
    <graph>
      <point name="C">(1,1)<constrainTo><point>(1,1)</point></constrainTo></point>
      <point name="A">(0,0)<constrainTo><point>(0,0)</point><point>(2,0)</point></constrainTo></point>
      <point name="B">(2,0)<constrainTo><point>(0,0)</point><point>(2,0)</point></constrainTo></point>
      <polygon name="pg" rigid vertices="$C $A $B"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[1, 1], [0, 0], [2, 0]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [1, -0.3333333333333333]
      expect:
          renders:
              pg: { vertices: [[1, 1], [0, 0], [2, 0]] }
    - do: load
      doenetML: |
          <graph>
            <point name="C">(1,1)<constrainTo><point>(1,1)</point></constrainTo></point>
            <point name="A">(0,0)<constrainTo><point>(0,0)</point><point>(2,0)</point></constrainTo></point>
            <point name="B">(2,0)<constrainTo><point>(0,0)</point><point>(2,0)</point></constrainTo></point>
            <polygon name="pg" preserveSimilarity vertices="$C $A $B"/>
          </graph>
      expect:
          renders:
              pg: { vertices: [[1, 1], [0, 0], [2, 0]] }
    - do: drag
      name: pg
      part: 1
      to: [1, -0.3333333333333333]
      expect:
          renders:
              pg: { vertices: [[1, 1], [0, 0], [2, 0]] }
    - do: load
      doenetML: |
          <graph>
            <point name="C">(1,1)<constrainTo><point>(1,1)</point></constrainTo></point>
            <point name="A">(0,0)<constrainTo><point>(0,0)</point><point>(2,0)</point></constrainTo></point>
            <point name="B">(2,0)<constrainTo><point>(0,0)</point><point>(2,0)</point></constrainTo></point>
            <polygon name="pg" vertices="$C $A $B"/>
            <polygon name="free" rigid vertices="(1,1) (0,0) (2,0)"/>
          </graph>
      expect:
          renders:
              pg: { vertices: [[1, 1], [0, 0], [2, 0]] }
    - do: drag
      name: pg
      part: 1
      to: [1, -0.3333333333333333]
      expect:
          renders:
              pg: { vertices: [[1, 1], [0, 0], [2, 0]] }
    - do: drag
      name: free
      part: 1
      to: [1, -0.3333333333333333]
      expect:
          renders:
              free: { vertices: [[1, -0.3333333333333333], [2, 0.6666666666666666], [0, 0.6666666666666666]] }
expectedFailures:
    cells:
        ref: "#4142"
        reason: "the polygon is turned over"
        fails:
            - 'after step 1 (drag): renders pg: vertices is'
            - 'after step 3 (drag): renders pg: vertices is'
```

```yaml case
name: a rigid rectangle, however it is defined, is translated by its first corner, and with allowTranslation false stays
doenetML: |
    <graph>
      <rectangle name="r1" rigid vertices="(0,0) (2,1)"/>
      <rectangle name="h1" rigid allowTranslation="false" vertices="(0,0) (2,1)"/>
      <rectangle name="r2" rigid vertices="(0,0)" width="2" height="1"/>
      <rectangle name="h2" rigid allowTranslation="false" vertices="(0,0)" width="2" height="1"/>
      <rectangle name="r3" rigid center="(1,0.5)" width="2" height="1"/>
      <rectangle name="h3" rigid allowTranslation="false" center="(1,0.5)" width="2" height="1"/>
    </graph>
expect:
    renders:
        r1: { vertices: [[0, 0], [2, 0], [2, 1], [0, 1]] }
        h1: { vertices: [[0, 0], [2, 0], [2, 1], [0, 1]] }
        r2: { vertices: [[0, 0], [2, 0], [2, 1], [0, 1]] }
        h2: { vertices: [[0, 0], [2, 0], [2, 1], [0, 1]] }
        r3: { vertices: [[0, 0], [2, 0], [2, 1], [0, 1]] }
        h3: { vertices: [[0, 0], [2, 0], [2, 1], [0, 1]] }
steps:
    - do: drag
      name: r1
      part: 1
      to: [1, 0.5]
      expect:
          renders:
              r1: { vertices: [[1, 0.5], [3, 0.5], [3, 1.5], [1, 1.5]] }
    - do: drag
      name: h1
      part: 1
      to: [-1, -0.2]
      expect:
          renders:
              h1: { vertices: [[0, 0], [2, 0], [2, 1], [0, 1]] }
    - do: drag
      name: r2
      part: 1
      to: [1, 0.5]
      expect:
          renders:
              r2: { vertices: [[1, 0.5], [3, 0.5], [3, 1.5], [1, 1.5]] }
    - do: drag
      name: h2
      part: 1
      to: [-1, -0.2]
      expect:
          renders:
              h2: { vertices: [[0, 0], [2, 0], [2, 1], [0, 1]] }
    - do: drag
      name: r3
      part: 1
      to: [1, 0.5]
      expect:
          renders:
              r3: { vertices: [[1, 0.5], [3, 0.5], [3, 1.5], [1, 1.5]] }
    - do: drag
      name: h3
      part: 1
      to: [-1, -0.2]
      expect:
          renders:
              h3: { vertices: [[0, 0], [2, 0], [2, 1], [0, 1]] }
```

```yaml case
name: 'a whole rectangle whose corners'' writes disagree deforms, and a rigid one doesn''t move'
doenetML: |
    <p name="p"><math name="x">1</math> <math name="y">1</math></p>
    <graph>
      <rectangle name="r" rigid vertices="($x,0) (2$x,1)"/>
      <rectangle name="d" vertices="($y,0) (2$y,1)"/>
    </graph>
expect:
    showsOf:
        - { name: p, shows: "1 1" }
steps:
    - do: drag
      name: r
      to: [[3, 0], [4, 0], [4, 1], [3, 1]]
      expect:
          showsOf:
              - { name: p, shows: "1 1" }
          renders:
              r: { vertices: [[1, 0], [2, 0], [2, 1], [1, 1]] }
    - do: drag
      name: d
      to: [[3, 0], [4, 0], [4, 1], [3, 1]]
      expect:
          showsOf:
              - { name: p, shows: "1 3" }
          renders:
              d: { vertices: [[3, 0], [6, 0], [6, 1], [3, 1]] }
expectedFailures:
    cells:
        ref: "#4845"
        reason: "the rectangle that isn't rigid doesn't move"
        fails:
            - 'after step 2 (drag): p shows'
            - 'after step 2 (drag): renders d: vertices is'
```

```yaml case
name: 'a rigid polygon one of whose vertices reads how many vertices it has doesn''t move'
doenetML: |
    <p name="p"><math name="n">2</math></p>
    <graph>
      <repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point></repeatForSequence>
      <polygon name="pg" rigid vertices="($n,5) (0,6) $r"/>
    </graph>
    <graph><point name="free">(0,0)</point></graph>
expect:
    renders:
        pg: { vertices: [[2, 5], [0, 6], [1, 0], [2, 0]] }
steps:
    - do: drag
      name: pg
      to: [[3, 6], [1, 7], [2, 1], [3, 1]]
      expect:
          showsOf:
              - { name: p, shows: "2" }
          renders:
              pg: { vertices: [[2, 5], [0, 6], [1, 0], [2, 0]] }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
expectedFailures:
    cells:
        ref: "#4852"
        reason: "a repeat whose count follows a value, beside other vertices, is an arity error"
        fails:
            - 'after the load: renders pg: it is'
            - "after the load: unexpected error cells-arity-mismatch at \"<polygon name=\\\"pg\\\" rigid vertices=\\\"($n,5) (0,6) $r\\\"/>\": prop 'coords' of <polygon> expects 2 cell(s) but the reference supplies 1"
            - 'after step 1 (drag): Error: no drag for a <_error>'
```

```yaml case
name: a point with a coordinate that isn't a number isn't moved by a drag
doenetML: |
    <graph><point name="P">(a,2)</point><point name="free">(0,0)</point></graph><p name="p">$P</p>
expect: { showsOf: [{ name: p, shows: "(a,2)" }] }
steps:
    - { do: drag, name: P, to: [2, 3], expect: { showsOf: [{ name: p, shows: "(a,2)" }] } }
    - { do: drag, name: free, to: [2, 3], expect: { renders: { free: { coords: [2, 3] } } } }
expectedFailures:
    js:
        ref: "#4775"
        reason: "a drag moves the point, losing its coordinate that isn't a number"
        fails:
            - "after step 1 (drag): p shows"
    cells:
        ref: "#4775"
        reason: "a drag moves the point, losing its coordinate that isn't a number"
        fails:
            - "after step 1 (drag): p shows"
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
