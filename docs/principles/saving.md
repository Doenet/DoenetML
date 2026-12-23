# Saving: saved state and reload

What a reload restores, what is saved, and how saved state is keyed.

Part of the [DoenetML principles](README.md). `SAVING-1.n` are Tier 1, author guarantees;
`SAVING-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core and
the cells core, except SAVING-2.5's, which a case can't see (it is about what a host is sent, not
what the document shows). A result reads "shows" for what the rendered document shows, and `＿`
for a blank; an input shows its value in brackets, `[x]`. "Type `x` in `mi`" is a reader entering
`x` in the input `mi`; "edit `ti` to `hello`" is a reader typing `hello` in the text input `ti`
without entering it (no Enter, and the input keeps focus). "A reload" is the document saved and
loaded again from what was saved.

---

### SAVING-1.1: hidden or withheld content keeps the reader's work

**Rule.** What the reader did in content that is hidden, or not shown for now (an iteration of a
repeat that shrank, a case switched away), is kept, and comes back with the content: when the
repeat grows again, the case is switched back, or the content is shown, and through a reload in
between. Content withheld this way is not deleted: from outside it acts as
missing while it isn't shown, and its state is untouched.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="2"/><repeatForSequence name="r" length="$n"><mathInput name="mi"/></repeatForSequence>` | shows `[2] [], []`. Type `x` in `r[2].mi`: `[2] [], [x]`. Type `1` in `n`: `[1] []`. Type `2` in `n`: `[2] [], [x]` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><mathInput name="mi"/></case></conditionalContent>` | check `b`, type `x` in `cc.mi`: `[true] [x]`. Uncheck `b`: `[false]`. Check `b`: `[true] [x]` |
| the same, with `b` unchecked after `x` is typed, then a reload | shows `[false]`. Check `b`: `[true] [x]` |
| `<booleanInput name="b"/><mathInput name="mi" hide="$b"/><p>$mi</p>` | type `x` in `mi`: `[false] [x] x`. Check `b`: `[true] x`. Uncheck `b`: `[false] [x] x` |

**Exceptions.** What a reference to withheld content gives: VALUES-1.2 (a blank). An action on it:
ACTIONS-1.1 (nothing, with an info). Where an iteration's work goes when the items change:
REPEATS-1.3. A choice made in withheld content is never made again: CHOICES-1.1.

**Why.** A reader who switches a case away and back, or shrinks a repeat by mistake, gets their work
back.

**Related.** SAVING-2.1, REPEATS-1.3, CHOICES-1.1, ACTIONS-1.1, VALUES-1.2.

**Status.** Holds.

**Cases.**

```yaml case
name: an iteration removed and brought back keeps what was typed in it
doenetML: <mathInput name="n" prefill="2"/><repeatForSequence name="r" length="$n"><mathInput name="mi"/></repeatForSequence>
expect: { shows: "[2] [], []" }
steps:
    - do: typeMath
      name: r[2].mi
      value: x
      expect: { shows: "[2] [], [x]" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] []" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [], [x]" }
```

```yaml case
name: a case switched away and back keeps what was typed in it
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><mathInput name="mi"/></case></conditionalContent>
expect: { shows: "[false]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] []" }
    - do: typeMath
      name: cc.mi
      value: x
      expect: { shows: "[true] [x]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [x]" }
```

```yaml case
name: hidden content keeps what was typed in it
doenetML: <booleanInput name="b"/><mathInput name="mi" hide="$b"/><p>$mi</p>
expect: { shows: "[false] [] ＿" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[false] [x] x" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] x" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [x] x" }
```

```yaml case
name: a case withheld at a reload comes back with what was typed in it
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><mathInput name="mi"/></case></conditionalContent>
expect: { shows: "[false]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] []" }
    - do: typeMath
      name: cc.mi
      value: x
      expect: { shows: "[true] [x]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false]" }
    - do: reload
      expect: { shows: "[false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [x]" }
```

```yaml case
name: a case shown again follows what changed while it was withheld
doenetML: |
    <mathInput name="mi" prefill="1" /><booleanInput name="b" />
    <conditionalContent name="cc"><case condition="$b"><mathInput name="m" /><p><math simplify>$mi + 1</math></p></case></conditionalContent>
expect: { shows: "[1] [false]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[1] [true] [] 2" }
    - do: typeMath
      name: cc.m
      value: x
      expect: { shows: "[1] [true] [x] 2" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[1] [false]" }
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] [false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[5] [true] [x] 6" }
```

### SAVING-2.1: a reload restores exactly what the reader saw

**Rule.** A document loaded again with its saved state shows what the reader saw when it was saved:
every value the reader entered, chose, dragged or changed with an action, every random choice, what
a hint or solution showed, and everything computed from them. What decided a copy's shape (the case
it was made from, a type change) is kept too. Only what can't be computed again is saved (the
reader's work, the draws); the rest is computed again from it. The diagnostics are restored with
the rest (DIAGNOSTICS-2.6).
- A saved value is restored only to the component it was saved for, of the type it was saved as.
- Saved work a host can't read is never overwritten silently: after a restore the host reports as
  failed, or of state in a format the viewer can't read, the viewer reports no state or score until
  the reader chooses to replace the saved work, or a usable restore arrives.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi"/><textInput name="ti"/><booleanInput name="bi"/><p>$mi, $ti, $bi</p>` | type `x+1` in `mi`, `hello` in `ti`, check `bi`: `[x+1] [hello] [true] x+1, hello, true`. A reload: the same |
| `<number name="n">1</number><updateValue name="u" target="$n" newValue="$n+1"/>` | click `u` twice: `3`. A reload: `3`. Click `u`: `4` |
| `<mathInput name="mi" prefill="1"/><p>$mi + 1 = <math simplify>$mi + 1</math></p>` | type `3` in `mi`: `[3] 3 + 1 = 4`. A reload: the same |
| `<math name="m"/><mathInput name="mi" bindValueTo="$m"/><p><math extend="$m"/></p>` | type `x+1` in `mi`: `x + 1 [x+1] x + 1`. A reload: the same |

**Exceptions.** An answer's credit through a reload: ANSWERS-1.1. A component's index, which
isn't what the reader sees: the Tier 3 note below. A reload into an edited document: the Tier 3
note below.

**Related.** SAVING-1.1, SAVING-2.2, SAVING-2.3, SAVING-2.4, DIAGNOSTICS-2.6, ANSWERS-1.1,
COPIES-1.2.

**Status.** Known violations: #2485 (a copy of a source that a repeat or select in a case makes,
`$cc.r[2].p`, is made again at a reload from the case shown then, and copies' saved ids can
collide), #4550 (the cells core loses a change to an entry of a matrix).

**Cases.**

```yaml case
name: a reload restores what the reader entered
doenetML: <mathInput name="mi"/><textInput name="ti"/><booleanInput name="bi"/><p>$mi, $ti, $bi</p>
expect: { shows: "[] [] [false] ＿, , false" }
steps:
    - do: typeMath
      name: mi
      value: x+1
      expect: { shows: "[x+1] [] [false] x+1, , false" }
    - do: typeText
      name: ti
      value: hello
      expect: { shows: "[x+1] [hello] [false] x+1, hello, false" }
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[x+1] [hello] [true] x+1, hello, true" }
    - do: reload
      expect: { shows: "[x+1] [hello] [true] x+1, hello, true" }
```

```yaml case
name: a reload restores a value an action changed
doenetML: <number name="n">1</number><updateValue name="u" target="$n" newValue="$n+1"/>
expect: { shows: "1" }
steps:
    - do: click
      name: u
      expect: { shows: "2" }
    - do: click
      name: u
      expect: { shows: "3" }
    - do: reload
      expect: { shows: "3" }
    - do: click
      name: u
      expect: { shows: "4" }
```

```yaml case
name: a reload restores what the reader saw, values computed from the work included
doenetML: <mathInput name="mi" prefill="1"/><p>$mi + 1 = <math simplify>$mi + 1</math></p>
expect: { shows: "[1] 1 + 1 = 2" }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "[3] 3 + 1 = 4" }
    - do: reload
      expect: { shows: "[3] 3 + 1 = 4" }
```

```yaml case
name: a point constrained to a function, dragged, then reloaded
doenetML: |
    <graph>
      <function name="f">-0.25*x^3+1.5*x+1</function>
      <point name="P"><constrainTo>$f</constrainTo></point>
    </graph>
expect:
    references:
        - { ref: $P.x, value: 0 }
        - { ref: $P.y, value: 1 }
steps:
    - do: drag
      name: P
      to: [1.7, 0.4]
      expect:
          references:
              - { ref: $P.x, value: 1.7 }
              - { ref: $P.y, value: 2.32175 }
    - do: reload
      expect:
          references:
              - { ref: $P.x, value: 1.7 }
              - { ref: $P.y, value: 2.32175 }
```

```yaml case
name: a function's curve and the iterates computed from typed values reload as they were
doenetML: |
    <mathInput name="a" prefill="1"/>
    <mathInput name="n" prefill="2"/>
    <graph><function name="f">$a x</function></graph>
    <setup><functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/></setup>
    <p name="p">[$fi.iterates] $$f(5)</p>
expect:
    showsOf:
        - { name: p, shows: "[1, 1] 5" }
steps:
    - do: typeMath
      name: a
      value: "2"
      expect:
          showsOf:
              - { name: p, shows: "[2, 4] 10" }
    - do: typeMath
      name: n
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "[2, 4, 8] 10" }
          renders:
              f: { passesThrough: [[1, 2], [3, 6]] }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "[2, 4, 8] 10" }
          renders:
              f: { passesThrough: [[1, 2], [3, 6]] }
```

```yaml case
name: a math with no content, changed through an input, reloads changed
doenetML: |
    <math name="m"/>
    <mathInput name="i" bindValueTo="$m"/>
    <p><math extend="$m"/></p>
expect: { shows: "＿ [] ＿" }
steps:
    - do: typeMath
      name: i
      value: "x+1"
      expect: { shows: "x + 1 [x + 1] x + 1" }
    - do: reload
      expect: { shows: "x + 1 [x + 1] x + 1" }
```

```yaml case
name: a reload restores a dragged polygon, polyline and rectangle, and the points they moved
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <polygon name="pg" vertices="$A (3,4) (-5,6)"/>
      <polyline name="c" vertices="(0,0) (1,0) (0,1)"/>
      <rectangle name="r"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[1, 2], [3, 4], [-5, 6]] }
steps:
    - do: drag
      name: pg
      to: [[2, 2], [4, 4], [-4, 6]]
      expect:
          renders:
              pg: { vertices: [[2, 2], [4, 4], [-4, 6]] }
    - do: drag
      name: pg
      part: 2
      to: [7, 8]
      expect:
          renders:
              pg: { vertices: [[2, 2], [7, 8], [-4, 6]] }
    - do: drag
      name: c
      part: 3
      to: [5, 5]
      expect:
          renders:
              c: { vertices: [[0, 0], [1, 0], [5, 5]] }
    - do: drag
      name: r
      part: 3
      to: [4, 5]
      expect:
          renders:
              r: { vertices: [[0, 0], [4, 0], [4, 5], [0, 5]] }
    - do: drag
      name: r
      to: [[1, 2], [5, 2], [5, 7], [1, 7]]
      expect:
          renders:
              r: { vertices: [[1, 2], [5, 2], [5, 7], [1, 7]] }
    - do: reload
      expect:
          renders:
              A: { coords: [2, 2] }
              pg: { vertices: [[2, 2], [7, 8], [-4, 6]] }
              c: { vertices: [[0, 0], [1, 0], [5, 5]] }
              r: { vertices: [[1, 2], [5, 2], [5, 7], [1, 7]] }
          references:
              - { ref: $r.width, value: 4 }
```

```yaml case
name: a reload restores a line segment dragged whole and by each endpoint, and the point it moved
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <lineSegment name="s" endpoints="$A (3,4)"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [3, 4]] }
steps:
    - do: drag
      name: s
      to: [[2, 2], [4, 4]]
      expect:
          renders:
              s: { endpoints: [[2, 2], [4, 4]] }
    - do: drag
      name: s
      part: 1
      to: [0, 0]
      expect:
          renders:
              A: { coords: [0, 0] }
    - do: drag
      name: s
      part: 2
      to: [5, 1]
      expect:
          renders:
              s: { endpoints: [[0, 0], [5, 1]] }
    - do: reload
      expect:
          renders:
              A: { coords: [0, 0] }
              s: { endpoints: [[0, 0], [5, 1]] }
```

```yaml case
name: a reload restores a slope a drag made vertical, Infinity
doenetML: |
    <number name="m">1</number>
    <graph>
      <lineSegment name="s" endpoints="(0,0)" slope="$m"/>
    </graph>
expect:
    references:
        - { ref: $m, value: 1 }
steps:
    - do: drag
      name: s
      part: 2
      to: [0, 3]
      expect:
          renders:
              s: { endpoints: [[0, 0], [0, 3]] }
          references:
              - { ref: $m, value: .inf }
    - do: reload
      expect:
          renders:
              s: { endpoints: [[0, 0], [0, 3]] }
          references:
              - { ref: $m, value: .inf }
expectedFailures:
    cells:
        ref: "#4125"
        reason: "Infinity is saved as null: m reloads as NaN, and the endpoints blank"
        fails:
            - "after step 2 (reload): renders s: endpoints"
            - "after step 2 (reload): $m is"
```

### SAVING-2.2: a reference's state is its source's, saved once; only the reader's work is saved

**Rule.** An `extend` of an input, or any other reference that is the same component again, shares
its source's state: whichever one the reader works in, both change, the work is saved once, and a
reload restores both from it. A document the reader hasn't touched saves nothing, and the saved
state grows only with what the reader does.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi"/><mathInput name="mi2" extend="$mi"/><p>$mi</p>` | type `x` in `mi2`: `[x] [x] x`. A reload: the same. Type `y` in `mi`: `[y] [y] y` |

**Exceptions.** State a reference keeps for itself is saved for it: a shuffled choice's
`submitted`, and whether a collapsible section's, a solution's or a hint's extend is open, which is
the extend's own, so opening one doesn't open the other (REFERENCES-1.9). So is a collapsible
section, a solution or a hint shown again inside an extended container, at any depth. The content and the
reader's work in it stay shared. A `copy` and a `copyWithState` are new components with
their own state: COPIES-1.2.

**Related.** SAVING-2.1, COPIES-1.2, REFERENCES-2.3.

**Status.** Known violations: #4132 (the JavaScript core: an extended solution or collapsible
section shares its source's `open`); #4133 (the cells core: an extended hint or solution shares
it). Through 0.7 an extended section or solution shared its source's `open`; the migration note is
in #2457.

**Cases.**

```yaml case
name: an input shown twice is one input, before and after a reload
doenetML: <mathInput name="mi"/><mathInput name="mi2" extend="$mi"/><p>$mi</p>
expect: { shows: "[] [] ＿" }
steps:
    - do: typeMath
      name: mi2
      value: x
      expect: { shows: "[x] [x] x" }
    - do: reload
      expect: { shows: "[x] [x] x" }
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[y] [y] y" }
```

```yaml case
name: an edit typed in one place of an input shown twice shows in the other before it is entered
doenetML: <mathInput name="mi" prefill="x+1"/><mathInput name="mi2" extend="$mi"/><p>$mi</p>
expect: { shows: "[x + 1] [x + 1] x + 1" }
steps:
    - do: editMath
      name: mi2
      value: x+13
      expect: { shows: "[x + 13] [x + 13] x + 1" }
    - do: typeMath
      name: mi
      value: x+y
      expect: { shows: "[x + y] [x + y] x + y" }
expectedFailures:
    cells:
        ref: "#3627"
        reason: "the boxes show the value while an edit is typed"
        fails:
            - "after step 1 (editMath): shows"
```

### SAVING-2.3: saved state is keyed by what is written, not by build order

**Rule.** Each saved value is matched to its component by where the component is written: its name
path, or for one without a name, its place among what its tag makes (an iteration, a case, an
item). So the same document, loaded again, puts every value back where the reader left it, however
the core happens to build it.
- Saved state is read by the release that saved it. State saved by 0.7 isn't carried into 0.8:
  a change before 0.8 is released can rename keys or change what is saved, with no migration.

**Examples.**
| Written | Result |
|---|---|
| `<repeatForSequence name="r" length="3"><mathInput name="mi"/></repeatForSequence>` | type `x` in `r[2].mi`, `y` in `r[3].mi`: `[] [x] [y]`. A reload: the same |

**Exceptions.** A reload into an edited document: the Tier 3 note below.

**Related.** SAVING-2.1, SAVING-2.5.

**Status.** Known violations: #2485 (the keys a copy gives what it makes can collide across its
different contents).

**Cases.**

```yaml case
name: each iteration's work comes back to that iteration
doenetML: <repeatForSequence name="r" length="3"><mathInput name="mi"/></repeatForSequence>
expect: { shows: "[], [], []" }
steps:
    - do: typeMath
      name: r[2].mi
      value: x
      expect: { shows: "[], [x], []" }
    - do: typeMath
      name: r[3].mi
      value: y
      expect: { shows: "[], [x], [y]" }
    - do: reload
      expect: { shows: "[], [x], [y]" }
```

### SAVING-2.4: an input that isn't being edited shows its edit entered

**Rule.** An edit the reader typed and didn't enter (no Enter, no leaving the input) is entered once
the input can't be the one being edited: when it is shown again after being withheld, when it
becomes hidden or disabled, and at a reload, after which nothing is being edited. A `copyWithState` of an
input with such an edit starts with it entered. It is entered as leaving the input would enter it, and counts as the reader's answer.
Under `readOnly` no edit can be made (INHERITANCE-1.4); one made before the document became
read-only is entered so the input shows its value, and nothing is saved or reported.

**Examples.**
| Written | Result |
|---|---|
| `<textInput name="ti"/><p>$ti</p>` | edit `ti` to `hello`, then a reload: `[hello] hello` |
| `<booleanInput name="b" prefill="true"/><conditionalContent name="cc"><case condition="$b"><textInput name="ti"/><p>$ti</p></case></conditionalContent>` | edit `cc.ti` to `hello`, uncheck `b`: `[false]`. Check `b`: `[true] [hello] hello` |
| `<booleanInput name="b"/><textInput name="ti" disabled="$b"/><p>$ti</p>` | edit `ti` to `hello`, check `b`: `[true] [hello] hello` |
| `<booleanInput name="b"/><textInput name="ti" hide="$b"/><p>$ti</p>` | edit `ti` to `hello`, check `b`: `[true] hello`. Uncheck `b`: `[false] [hello] hello` |

**Why.** An input that can't be focused (hidden or disabled) can't be left, so an edit in it would otherwise never be
entered: the reader would see a value that nothing in the document has.

**Related.** SAVING-2.1, SAVING-1.1, COPIES-1.2, INTERACTION-1.1.

**Status.** Known violations: #3196 (a hidden input keeps its edit unentered).

**Cases.**

```yaml case
name: an edit not entered is entered at a reload
doenetML: <textInput name="ti"/><p>$ti</p>
expect: { shows: "[]" }
steps:
    - do: editText
      name: ti
      value: hello
      expect: { shows: "[hello]" }
    - do: reload
      expect: { shows: "[hello] hello" }
```

```yaml case
name: an edit not entered is entered when its input is shown again
doenetML: <booleanInput name="b" prefill="true"/><conditionalContent name="cc"><case condition="$b"><textInput name="ti"/><p>$ti</p></case></conditionalContent>
expect: { shows: "[true] []" }
steps:
    - do: editText
      name: cc.ti
      value: hello
      expect: { shows: "[true] [hello]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [hello] hello" }
```

```yaml case
name: an edit not entered is entered when its input is disabled
doenetML: <booleanInput name="b"/><textInput name="ti" disabled="$b"/><p>$ti</p>
expect: { shows: "[false] []" }
steps:
    - do: editText
      name: ti
      value: hello
      expect: {}
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [hello] hello" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "disabled on a <textInput> is an unsupported attribute: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<textInput name=\"ti\" disabled=\"$b\"/'
            - 'after step 1 (editText): unexpected error cells-unsupported-attribute at "<textInput name=\"ti\" disabled=\"$b\"/'
            - "after step 2 (setBoolean): shows"
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<textInput name=\"ti\" disabled=\"$b\"/'
```

```yaml case
name: an edit not entered is entered when its input is hidden
doenetML: <booleanInput name="b"/><textInput name="ti" hide="$b"/><p>$ti</p>
expect: { shows: "[false] []" }
steps:
    - do: editText
      name: ti
      value: hello
      expect: { shows: "[false] [hello]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] hello" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [hello] hello" }
expectedFailures:
    js:
        ref: "#3196"
        reason: "a hidden input keeps its edit unentered: $ti stays blank"
        fails:
            - "after step 2 (setBoolean): shows"
            - "after step 3 (setBoolean): shows"
```

### SAVING-2.5: what names a component to a host is the same on every load

**Rule.** What the document tells a host to identify a component (on a recorded event, such as an
answer's submission) is the same on every load of the same document with the same saved state. It
comes from the component's name path, or for a component with none (an unnamed answer, one a copy
or repeat makes), from the same place a saved value is keyed by (SAVING-2.3), never from the order
in which the core made components. Every event also says what kind of object it is about (an
answer, a section, the document), so a host can record answers apart from the rest.

**Examples.**
| Written | Result |
|---|---|
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p name="a">$ci <answer>z</answer></p><p copy="$a"/>` | choose `b`, submit both answers, a reload, submit both again: each answer's submissions name it the same way before and after |

**Why.** A host records submissions under the answer's identity; one that changed at a reload would
split a student's submissions between two answers.

**Related.** SAVING-2.3.

**Status.** Known violations: #3195 (a section's or document's `submitted` event, and the events of
other components, name their object only by its index, and the field naming its kind isn't
added; the viewer's DOM ids of unnamed components are index-based).

---

## Tier 3

**A component's index is allocation order, and may change.** A component's index, and the DOM id
`_id_<index>` the viewer builds from it, follow the order in which the core happens to make
components. Nothing promises that order. It can differ:
- after an edit, for every component after the change;
- between two loads of the same document, with only the reader's work changed: a copy whose
  content depends on a choice the reader made is made earlier or later, and the components after it
  move (#2349);
- within one session, in a different core: the cells core numbers components again whenever a
  structural change, such as a repeat's count changing, rebuilds the document.

The reader sees no difference, since values are restored by their keys (SAVING-2.3). Anything that
must identify a component across a reload, an edit or a rebuild uses its name path or its key,
never its index (SAVING-2.5), and tests look components up again by name after every load. A test
that checks indices stay the same across a reload (`group_copy_variants.test.ts`, "a group copy's
components keep their indices through a reload") checks today's core, not a principle.

**A reload into an edited document.** The core's keys are made so that saved state could survive an
edit elsewhere in the document, but the viewer restores saved state only when the document is the
one it was saved with, so today every edit discards saved state. Carrying state across edits that
are safe for every student (cells-core ADR 0017) is a product decision not yet made; until then,
tests that state survives an edit check the core, not a principle.
