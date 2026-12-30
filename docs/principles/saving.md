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
ACTIONS-1.1 (nothing, with an info at load). Where an iteration's work goes when the items change:
REPEATS-1.3. A choice made in withheld content is never made again: CHOICES-1.1.

**Why.** A reader who switches a case away and back, or shrinks a repeat by mistake, gets their work
back.

**Related.** SAVING-2.1, REPEATS-1.3, CHOICES-1.1, ACTIONS-1.1, VALUES-1.2.

**Status.** Holds.

**Cases.**

```yaml case
name: an iteration removed and brought back keeps what was typed in it
doenetML: <mathInput name="n" prefill="2"/><repeatForSequence name="r" length="$n"><mathInput name="mi"/></repeatForSequence>
expect: { shows: "[2] [], []", diagnostics: [{ level: info, marks: 'length="$n"' }] }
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
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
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
principle: VALUES-1.2
name: a property read from outside a case withheld at a reload is a blank, and the case comes back with what was typed in it
doenetML: <booleanInput name="b" prefill="true"/><conditionalContent name="cc"><case condition="$b"><mathInput name="mi"/></case></conditionalContent><p name="o">$cc.mi.value</p>
expect: { shows: "[true] [] ＿", diagnostics: [{ level: info, marks: '$cc.mi.value' }] }
steps:
    - { do: typeMath, name: cc.mi, value: x, expect: { shows: "[true] [x] x" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] ＿" } }
    - { do: reload, expect: { shows: "[false] ＿" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [x] x" } }
expectedFailures:
    js:
        ref: "#4497, #3949"
        reason: "after the reload, the property of the input in the withheld case shows nothing, not a blank; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$cc.mi.value"'
            - "after step 3 (reload): shows"
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.mi.value"'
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

```yaml case
name: an input bound outside its case follows a change made while the case was withheld, through a reload, with an else too
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <mathInput name="x" prefill="1"/>
    <conditionalContent name="cc"><case condition="$b"><mathInput name="w" bindValueTo="$x"/></case></conditionalContent>
expect: { shows: "[true] [1] [1]" }
steps:
    - { do: typeMath, name: cc.w, value: "4", expect: { shows: "[true] [4] [4]" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [4]" } }
    - { do: typeMath, name: x, value: "8", expect: { shows: "[false] [8]" } }
    - { do: reload, expect: { shows: "[false] [8]" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [8] [8]" } }
    - do: load
      doenetML: |
          <booleanInput name="b" prefill="true"/>
          <mathInput name="x" prefill="1"/>
          <conditionalContent name="cc"><case condition="$b"><mathInput name="w" bindValueTo="$x"/></case><else>no</else></conditionalContent>
      expect: { shows: "[true] [1] [1]" }
    - { do: typeMath, name: cc.w, value: "4", expect: { shows: "[true] [4] [4]" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [4] no" } }
    - { do: typeMath, name: x, value: "8", expect: { shows: "[false] [8] no" } }
    - { do: reload, expect: { shows: "[false] [8] no" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [8] [8]" } }
```

```yaml case
principle: ACTIONS-2.1
name: an input an action changes as the chain of actions withholds its case comes back changed
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <conditionalContent name="cc"><case condition="$b">
      <mathInput name="mi"/>
      <updateValue name="u" triggerWhen="$mi = 5" target="$mi" newValue="7"/>
      <updateValue triggerWith="$u" target="$b" newValue="false" type="boolean"/>
    </case></conditionalContent>
expect: { shows: "[true] []" }
steps:
    - { do: typeMath, name: cc.mi, value: "5", expect: { shows: "[false]" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [7]" } }
    # the second action triggered by what the first wrote, with an else
    - do: load
      doenetML: |
          <booleanInput name="b" prefill="true"/>
          <conditionalContent name="cc"><case condition="$b">
            <mathInput name="mi"/>
            <updateValue triggerWhen="$mi = 5" target="$mi" newValue="7"/>
            <updateValue triggerWhen="$mi = 7" target="$b" newValue="false" type="boolean"/>
          </case><else>no</else></conditionalContent>
      expect: { shows: "[true] []" }
    - { do: typeMath, name: cc.mi, value: "5", expect: { shows: "[false] no" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [7]" } }
```

```yaml case
name: an answer in a withheld case, read from outside it, keeps its submission
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <section name="sec" sectionWideCheckWork>
      <conditionalContent name="cc"><case condition="$b">
        <number name="n">3</number>
        <answer name="ans" creditByAttempt="1 0.5 0.25"><mathInput name="mj" prefill="2"/><award><when>$mj = $n</when></award></answer>
      </case></conditionalContent>
    </section>
    <p name="o">$cc.ans.justSubmitted</p>
expect: { showsOf: [{ name: o, shows: "false" }], diagnostics: [{ level: info, marks: '$cc.ans.justSubmitted' }] }
steps:
    - do: submit
      name: sec
      expect:
          showsOf: [{ name: o, shows: "true" }]
          references:
              - { ref: $cc.ans.creditAchieved, value: 0 }
              - { ref: $cc.ans.numSubmissions, value: 1 }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: o, shows: "＿" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: o, shows: "true" }] } }
    # nothing changed since the submission, so there is nothing to submit
    - do: submit
      name: sec
      expect:
          showsOf: [{ name: o, shows: "true" }]
          references: [{ ref: $cc.ans.numSubmissions, value: 1 }]
    - { do: typeMath, name: cc.mj, value: "3", expect: { showsOf: [{ name: o, shows: "false" }] } }
    - do: submit
      name: sec
      expect:
          showsOf: [{ name: o, shows: "true" }]
          references:
              - { ref: $cc.ans.creditAchieved, value: 0.5 }
              - { ref: $cc.ans.numSubmissions, value: 2 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$cc.ans.justSubmitted"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.ans.justSubmitted"'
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
collide).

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
name: a number in a setup takes what an updateValue writes, read by nothing or in a paragraph, and a reload keeps it
principle: ACTIONS-1.2
doenetML: <setup><number name="n">5</number><number name="m">6</number></setup><updateValue name="u" target="$n" newValue="8"/><updateValue name="v" target="$m" newValue="9"/><p name="p">$m</p>
expect: { showsOf: [{ name: p, shows: "6" }] }
steps:
    - { do: click, name: u, expect: { references: [{ ref: $n, value: 8 }] } }
    - { do: click, name: v, expect: { showsOf: [{ name: p, shows: "9" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "9" }], references: [{ ref: $n, value: 8 }] } }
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
    diagnostics:
        - { level: info, marks: 'numIterates="$n"' }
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
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "numIterates=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numIterates=\"$n\""'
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
```

```yaml case
name: a reload restores the page a paginator was turned to
doenetML: |
    <paginator name="pg"><section name="s1"><p>one</p></section><section name="s2"><p>two</p></section></paginator>
    <callAction name="go" target="$pg" actionName="setPage" number="2"><label>page 2</label></callAction>
expect:
    shows: "one page 2"
    references: [{ ref: $pg.currentPage, value: 1 }]
steps:
    - do: click
      name: go
      expect:
          shows: "two page 2"
          references: [{ ref: $pg.currentPage, value: 2 }]
    - do: reload
      expect:
          shows: "two page 2"
          references: [{ ref: $pg.currentPage, value: 2 }]
```

```yaml case
name: a reload restores what was written in a code editor
doenetML: <codeEditor name="ce"/><p name="p">$ce</p>
expect: { showsOf: [{ name: p, shows: "" }] }
steps:
    - do: typeText
      name: ce
      value: written by the reader
      expect: { showsOf: [{ name: p, shows: "written by the reader" }] }
    - do: reload
      expect: { showsOf: [{ name: p, shows: "written by the reader" }] }
```

```yaml case
principle: LISTS-1.2
name: a reload restores a sort a typed value made sort again, and the input bound to its entry
doenetML: |
    <sort name="s"><number>5</number><math>3</math><number>1</number></sort>
    <p>$s</p>
    <mathInput name="mi" bindValueTo="$s[1]"/>
expect: { shows: "1, 3, 5 1, 3, 5 [1]" }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { shows: "3, 5, 7 3, 5, 7 [3]" } }
    - { do: reload, expect: { shows: "3, 5, 7 3, 5, 7 [3]" } }
    - do: load
      doenetML: |
          <sort name="s">5 3 1</sort>
          <p>$s</p>
          <mathInput name="mi" bindValueTo="$s[1]"/>
      expect: { shows: "1, 3, 5 1, 3, 5 [1]" }
    - { do: typeMath, name: mi, value: "7", expect: { shows: "3, 5, 7 3, 5, 7 [3]" } }
    - { do: reload, expect: { shows: "3, 5, 7 3, 5, 7 [3]" } }
```

```yaml case
name: a reload restores a sampler's draws and a selection after the reader worked elsewhere (three draws each from a continuous range, so a repeat by chance is negligible)
doenetML: |
    <textInput name="ti"/>
    <p name="s"><sampleRandomNumbers numSamples="3" from="0" to="1"/></p>
    <p name="t"><selectRandomNumbers numToSelect="3" from="0" to="1"/></p>
expect: { showsOf: [{ name: s, shows: "«a»" }, { name: t, shows: "«b»" }] }
steps:
    - do: typeText
      name: ti
      value: worked
      expect: { showsOf: [{ name: s, shows: "«a»" }, { name: t, shows: "«b»" }] }
    - { do: reload, expect: { shows: "[worked] «a» «b»" } }
```

```yaml case
name: 'a math, a number or a text with no anchor written, dragged by its anchor, keeps it through a reload, and what reads the anchor reads it as a point'
doenetML: |
    <graph>
        <math name="c">1</math>
        <point name="P" extend="$c.anchor" />
    </graph>
    <p name="p">$c.anchor</p>
    <math name="m">$c.anchor</math>
expect:
    shows: "[graph: math, point] (0, 0) (0, 0)"
    renders:
        c: { anchor: [0, 0] }
        P: { coords: [0, 0] }
steps:
    - do: drag
      name: c
      to: [3, 4]
      expect:
          shows: "[graph: math, point] (3, 4) (3, 4)"
          renders:
              c: { anchor: [3, 4] }
              P: { coords: [3, 4] }
    - do: reload
      expect:
          shows: "[graph: math, point] (3, 4) (3, 4)"
          renders:
              c: { anchor: [3, 4] }
              P: { coords: [3, 4] }
    - do: load
      doenetML: |
          <graph>
              <number name="c">1</number>
              <point name="P" extend="$c.anchor" />
          </graph>
          <p name="p">$c.anchor</p>
          <math name="m">$c.anchor</math>
      expect:
          shows: "[graph: number, point] (0, 0) (0, 0)"
          renders:
              c: { anchor: [0, 0] }
              P: { coords: [0, 0] }
    - do: drag
      name: c
      to: [3, 4]
      expect:
          shows: "[graph: number, point] (3, 4) (3, 4)"
          renders:
              c: { anchor: [3, 4] }
              P: { coords: [3, 4] }
    - do: reload
      expect:
          shows: "[graph: number, point] (3, 4) (3, 4)"
          renders:
              c: { anchor: [3, 4] }
              P: { coords: [3, 4] }
    - do: load
      doenetML: |
          <graph>
              <text name="c">1</text>
              <point name="P" extend="$c.anchor" />
          </graph>
          <p name="p">$c.anchor</p>
          <math name="m">$c.anchor</math>
      expect:
          shows: "[graph: text, point] (0, 0) (0, 0)"
          renders:
              c: { anchor: [0, 0] }
              P: { coords: [0, 0] }
    - do: drag
      name: c
      to: [3, 4]
      expect:
          shows: "[graph: text, point] (3, 4) (3, 4)"
          renders:
              c: { anchor: [3, 4] }
              P: { coords: [3, 4] }
    - do: reload
      expect:
          shows: "[graph: text, point] (3, 4) (3, 4)"
          renders:
              c: { anchor: [3, 4] }
              P: { coords: [3, 4] }
```

```yaml case
name: a value or index written by a drag is kept through a reload
doenetML: |
    <setup><function name="f" variables="t">t^2/2</function></setup>
    <graph>
      <repeatForSequence name="r1" from="1" to="3" valueName="v" fixed="false"><point name="P">($v,$$f($v))</point></repeatForSequence>
      <repeatForSequence name="r2" from="1" to="3" indexName="i" fixed="false"><point name="P">($i,10)</point></repeatForSequence>
      <group fixed="false"><repeatForSequence name="r3" from="1" to="3" valueName="v"><point name="P">($v,$$f($v))</point></repeatForSequence></group>
      <group fixed="false"><repeatForSequence name="r4" from="1" to="3" indexName="i"><point name="P">($i,10)</point></repeatForSequence></group>
    </graph>
    <p>$r1[1].P $r1[2].P $r1[3].P $r2[1].P $r2[2].P $r2[3].P $r3[1].P $r3[2].P $r3[3].P $r4[1].P $r4[2].P $r4[3].P</p>
expect:
    renders:
        r1[1].P: { coords: [1, 0.5] }
        r1[2].P: { coords: [2, 2] }
        r1[3].P: { coords: [3, 4.5] }
        r2[1].P: { coords: [1, 10] }
        r2[2].P: { coords: [2, 10] }
        r2[3].P: { coords: [3, 10] }
steps:
    - do: drag
      name: r1[2].P
      to: [4, 0]
      expect:
          renders:
              r1[1].P: { coords: [1, 0.5] }
              r1[2].P: { coords: [4, 8] }
              r1[3].P: { coords: [3, 4.5] }
    - do: drag
      name: r2[3].P
      to: [6, 10]
      expect:
          renders:
              r2[1].P: { coords: [1, 10] }
              r2[2].P: { coords: [2, 10] }
              r2[3].P: { coords: [6, 10] }
    - do: drag
      name: r3[2].P
      to: [4, 0]
      expect:
          renders:
              r3[1].P: { coords: [1, 0.5] }
              r3[2].P: { coords: [4, 8] }
              r3[3].P: { coords: [3, 4.5] }
    - do: drag
      name: r4[3].P
      to: [6, 10]
      expect:
          renders:
              r4[1].P: { coords: [1, 10] }
              r4[2].P: { coords: [2, 10] }
              r4[3].P: { coords: [6, 10] }
    - do: reload
      expect:
          renders:
              r1[1].P: { coords: [1, 0.5] }
              r1[2].P: { coords: [4, 8] }
              r1[3].P: { coords: [3, 4.5] }
              r2[1].P: { coords: [1, 10] }
              r2[2].P: { coords: [2, 10] }
              r2[3].P: { coords: [6, 10] }
              r3[1].P: { coords: [1, 0.5] }
              r3[2].P: { coords: [4, 8] }
              r3[3].P: { coords: [3, 4.5] }
              r4[1].P: { coords: [1, 10] }
              r4[2].P: { coords: [2, 10] }
              r4[3].P: { coords: [6, 10] }
```

```yaml case
name: a reload restores a regular polygon dragged whole
doenetML: |
    <graph><regularPolygon name="rp" numSides="4" center="(1,2)" circumRadius="2"/></graph>
expect:
    references:
        - { ref: $rp.center, value: "(1,2)" }
        - { ref: "$rp.vertices[1]", value: "(3,2)" }
steps:
    - do: drag
      name: rp
      to: [[7, 3], [5, 5], [3, 3], [5, 1]]
      expect:
          renders:
              rp: { vertices: [[7, 3], [5, 5], [3, 3], [5, 1]] }
          references:
              - { ref: $rp.center, value: "(5,3)" }
    - do: reload
      expect:
          renders:
              rp: { vertices: [[7, 3], [5, 5], [3, 3], [5, 1]] }
          references:
              - { ref: $rp.center, value: "(5,3)" }
              - { ref: $rp.circumRadius, value: 2 }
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
section shares its source's `open`). Through 0.7 an extended section or solution shared its source's
`open`; the migration note is in #2457.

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
      expect:
          shows: "[x] [x] x"
          references:
              - { ref: $mi.valueChanged, value: true }
              - { ref: $mi2.valueChanged, value: true }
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
```

```yaml case
name: a text input shown twice is one input, and a reload restores both
doenetML: <textInput name="ti"/><textInput name="ti2" extend="$ti"/><p>$ti</p>
expect: { shows: "[] []" }
steps:
    - do: typeText
      name: ti2
      value: hello
      expect:
          shows: "[hello] [hello] hello"
          references:
              - { ref: $ti.valueChanged, value: true }
              - { ref: $ti2.valueChanged, value: true }
    - do: reload
      expect:
          shows: "[hello] [hello] hello"
          references:
              - { ref: $ti.valueChanged, value: true }
              - { ref: $ti2.valueChanged, value: true }
```

```yaml case
name: an action on an extend of a number changes the number, and a reload restores both
doenetML: <number name="n">5</number><number extend="$n" name="n2"/><updateValue name="uv" target="$n2" newValue="7" type="number"><label>set</label></updateValue>
expect: { shows: "5 5 set" }
steps:
    - { do: click, name: uv, expect: { shows: "7 7 set" } }
    - { do: reload, expect: { shows: "7 7 set" } }
```

```yaml case
name: a point dragged through its extend in a graph moves the point, through reloads and a second drag
doenetML: <point name="P"/><graph><point extend="$P" name="P2"/></graph>
expect: { references: [{ ref: $P, value: "(0,0)" }] }
steps:
    - do: drag
      name: P2
      to: [1.5, 2.40625]
      expect:
          renders: { P2: { coords: [1.5, 2.40625] } }
          references: [{ ref: $P, value: "(1.5,2.40625)" }]
    - do: reload
      expect:
          renders: { P2: { coords: [1.5, 2.40625] } }
          references: [{ ref: $P, value: "(1.5,2.40625)" }]
    - do: drag
      name: P2
      to: [-3, 4]
      expect: { references: [{ ref: $P, value: "(-3,4)" }] }
    - do: reload
      expect:
          renders: { P2: { coords: [-3, 4] } }
          references: [{ ref: $P, value: "(-3,4)" }]
```

```yaml case
name: a shuffled choice keeps its submitted mark through a reload
doenetML: |
    <answer name="ans"><choiceInput name="ci"><shuffle>
      <choice name="c1" credit="1">correct</choice><choice name="c2">wrong one</choice><choice name="c3">wrong two</choice>
    </shuffle></choiceInput></answer>
expect:
    references:
        - { ref: $c1.submitted, value: false }
        - { ref: $c2.submitted, value: false }
        - { ref: $c3.submitted, value: false }
steps:
    - { do: choose, name: ci, text: wrong one, expect: { references: [{ ref: $c2.submitted, value: false }] } }
    - do: submit
      name: ans
      expect:
          references:
              - { ref: $c1.submitted, value: false }
              - { ref: $c2.submitted, value: true }
              - { ref: $c3.submitted, value: false }
    - do: reload
      expect:
          references:
              - { ref: $c1.submitted, value: false }
              - { ref: $c2.submitted, value: true }
              - { ref: $c3.submitted, value: false }
```

### SAVING-2.3: saved state is keyed by what is written, not by build order

**Rule.** Each saved value is matched to its component by where the component is written: its name
path, or for one without a name, its place among what its tag makes (an iteration, a case, an
item). So the same document, loaded again, puts every value back where the reader left it, however
the core happens to build it.
- Saved work survives a point release: what 0.8.1 saved, 0.8.2 restores, with what its variant showed
  (CHOICES-1.6). It need not survive a release such as 0.9, which may rename keys or change what is
  saved, with no conversion; nor is what 0.7 saved read by 0.8. What can't be read is never
  overwritten silently (SAVING-2.1).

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

```yaml case
name: a point written with x and y, dragged, comes back where it was dragged at each reload
doenetML: <graph><point name="P" x="0" y="1"/></graph>
expect: { renders: { P: { coords: [0, 1] } } }
steps:
    - { do: drag, name: P, to: [3, -5], expect: { renders: { P: { coords: [3, -5] } } } }
    - do: reload
      expect:
          renders: { P: { coords: [3, -5] } }
          references: [{ ref: $P.x, value: 3 }, { ref: $P.y, value: -5 }]
    - { do: reload, expect: { renders: { P: { coords: [3, -5] } } } }
    - { do: reload, expect: { renders: { P: { coords: [3, -5] } } } }
```

```yaml case
principle: COPIES-1.1
name: a copy of a point, dragged, comes back where it was dragged at each reload, and its source stays
doenetML: <graph><point name="A" x="1" y="2"/><point copy="$A" name="A2"/></graph>
expect: { renders: { A: { coords: [1, 2] }, A2: { coords: [1, 2] } } }
steps:
    - { do: drag, name: A2, to: [3, -5], expect: { renders: { A: { coords: [1, 2] }, A2: { coords: [3, -5] } } } }
    - { do: reload, expect: { renders: { A: { coords: [1, 2] }, A2: { coords: [3, -5] } } } }
    - { do: reload, expect: { renders: { A: { coords: [1, 2] }, A2: { coords: [3, -5] } } } }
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
    - do: load
      doenetML: <booleanInput name="b" prefill="true"/><conditionalContent name="cc"><case condition="$b"><textInput name="ti"/><p>$ti</p></case><else>no</else></conditionalContent>
      expect: { shows: "[true] []" }
    - { do: editText, name: cc.ti, value: hello, expect: { shows: "[true] [hello]" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] no" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [hello] hello" } }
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
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [hello] hello" } }
    - { do: reload, expect: { shows: "[false] [hello] hello" } }
```

```yaml case
name: an edit in a box of a fraction input is entered when the input is disabled
doenetML: <booleanInput name="b"/><fractionInput name="fi" prefillNumerator="1" prefillDenominator="2" disabled="$b"/><p name="p">$fi.text</p>
expect: { showsOf: [{ name: p, shows: 1/2 }] }
steps:
    - { do: editMath, name: fi, box: numerator, value: "3", expect: { showsOf: [{ name: p, shows: 1/2 }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: 3/2 }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: 3/2 }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: 3/2 }] } }
expectedFailures:
    cells:
        ref: "#5820"
        reason: "the edit is lost"
        fails:
            - 'after step 2 (setBoolean): p shows'
            - 'after step 3 (setBoolean): p shows'
            - 'after step 4 (reload): p shows'
```

```yaml case
name: a copyWithState of a matrix input made while a box of it holds an edit starts with the edit entered
principle: COPIES-1.2
doenetML: |
    <matrixInput name="mx" prefill="1"/><graph><point name="P">(0,0)</point></graph><conditionalContent condition="$P.x > 1"><matrixInput name="mc" copyWithState="$mx"/></conditionalContent><p name="p">$mx.text</p>
expect: { showsOf: [{ name: p, shows: "[[1]]" }] }
steps:
    - { do: editMath, name: mx, box: [1, 1], value: "4", expect: { showsOf: [{ name: p, shows: "[[1]]" }] } }
    - { do: drag, name: P, to: [2, 0], expect: { showsOf: [{ name: p, shows: "[[1]]" }], references: [{ ref: $mc.text, value: "[[4]]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[[4]]" }], references: [{ ref: $mc.text, value: "[[4]]" }] } }
expectedFailures:
    cells:
        ref: "#5826"
        reason: "it is refused"
        fails:
            - 'after the load: unexpected error cells-unsupported at "<matrixInput name=\"mc\" copyWithState=\"$mx\"/>"'
            - 'after step 1 (editMath): unexpected error cells-unsupported at "<matrixInput name=\"mc\" copyWithState=\"$mx\"/>"'
            - 'after step 2 (drag): $mc.text is'
            - 'after step 2 (drag): unexpected error cells-unsupported at "<matrixInput name=\"mc\" copyWithState=\"$mx\"/>"'
            - 'after step 3 (reload): p shows'
            - 'after step 3 (reload): $mc.text is'
            - 'after step 3 (reload): unexpected error cells-unsupported at "<matrixInput name=\"mc\" copyWithState=\"$mx\"/>"'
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

```yaml case
principle: COPIES-1.2
name: a copyWithState made while its source holds an edit starts with the edit entered; the source, still being edited, keeps it until a reload
# A drag of the point is a change the reader makes without leaving the input.
doenetML: |
    <mathInput name="mi" prefill="1"/>
    <graph><point name="P">(0,0)</point></graph>
    <conditionalContent name="cc"><case condition="$P.x > 1"><mathInput name="c" copyWithState="$mi"/><p>$c</p></case></conditionalContent>
    <p>$mi</p>
expect: { shows: "[1] [graph] 1" }
steps:
    - { do: editMath, name: mi, value: "4", expect: { shows: "[4] [graph] 1" } }
    - { do: drag, name: P, to: [2, 0], expect: { shows: "[4] [graph] [4] 4 1" } }
    - { do: reload, expect: { shows: "[4] [graph] [4] 4 4" } }
```

```yaml case
principle: COPIES-1.2
name: a copyWithState made as the reader types starts with the edit entered; the input typed into keeps it until a reload
doenetML: |
    <textInput name="ti" prefill="a"/>
    <conditionalContent name="cc"><case condition="$ti.immediateValue = b"><textInput name="c" copyWithState="$ti"/><p>$c</p></case></conditionalContent>
    <p>$ti</p>
expect: { shows: "[a] a" }
steps:
    - { do: editText, name: ti, value: b, expect: { shows: "[b] [b] b a" } }
    - { do: reload, expect: { shows: "[b] [b] b b" } }
```

```yaml case
name: content made as the reader types leaves the edit of the input typed into
doenetML: |
    <mathInput name="mi" prefill="1"/>
    <conditionalContent><case condition="$mi.immediateValue > 3"><mathInput name="other" prefill="2"/></case></conditionalContent>
    <repeatForSequence length="$mi.immediateValue"><mathInput/></repeatForSequence>
    <p>$mi</p>
expect: { shows: "[1] [] 1", diagnostics: [{ level: info, marks: 'length="$mi.immediateValue"' }] }
steps:
    - { do: editMath, name: mi, value: "4", expect: { shows: "[4] [2] [], [], [], [] 1" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$mi.immediateValue\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$mi.immediateValue\""'
```

```yaml case
name: an edit in a bound input whose case is withheld is entered when the case is shown again, through a reload too, with an else too
# Whether the edit is entered as the case is withheld, or only when it is shown again, isn't
# stated: «a» to «f» are each what the value is while it is withheld.
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <mathInput name="x" prefill="1"/>
    <conditionalContent name="cc"><case condition="$b"><mathInput name="w" bindValueTo="$x"/></case></conditionalContent>
    <p>$x</p>
expect: { shows: "[true] [1] [1] 1" }
steps:
    - { do: editMath, name: cc.w, value: "4", expect: { shows: "[true] [1] [4] 1" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [«a»] «a»" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [«b»] «b»" } }
    - { do: reload, expect: { shows: "[false] [«c»] «c»" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [6] [6] 6" } }
    - do: load
      doenetML: |
          <booleanInput name="b" prefill="true"/>
          <mathInput name="x" prefill="1"/>
          <conditionalContent name="cc"><case condition="$b"><mathInput name="w" bindValueTo="$x"/></case><else>no</else></conditionalContent>
          <p>$x</p>
      expect: { shows: "[true] [1] [1] 1" }
    - { do: editMath, name: cc.w, value: "4", expect: { shows: "[true] [1] [4] 1" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [«d»] no «d»" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [«e»] no «e»" } }
    - { do: reload, expect: { shows: "[false] [«f»] no «f»" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [6] [6] 6" } }
```

```yaml case
name: an edit typed into an extend is entered in its source when the extend is withheld, with an else too
# A drag of the point is a change the reader makes without leaving the input.
doenetML: |
    <mathInput name="a" prefill="1"/>
    <graph><point name="P">(0,0)</point></graph>
    <conditionalContent name="cc"><case condition="$P.x < 1"><mathInput name="e" extend="$a"/></case></conditionalContent>
    <p>$a</p>
expect: { shows: "[1] [graph] [1] 1" }
steps:
    - { do: editMath, name: cc.e, value: "4", expect: { shows: "[4] [graph] [4] 1" } }
    - { do: drag, name: P, to: [2, 0], expect: { shows: "[4] [graph] 4" } }
    - { do: drag, name: P, to: [0, 0], expect: { shows: "[4] [graph] [4] 4" } }
    - do: load
      doenetML: |
          <mathInput name="a" prefill="1"/>
          <graph><point name="P">(0,0)</point></graph>
          <conditionalContent name="cc"><case condition="$P.x < 1"><mathInput name="e" extend="$a"/></case><else>no</else></conditionalContent>
          <p>$a</p>
      expect: { shows: "[1] [graph] [1] 1" }
    - { do: editMath, name: cc.e, value: "4", expect: { shows: "[4] [graph] [4] 1" } }
    - { do: drag, name: P, to: [2, 0], expect: { shows: "[4] [graph] no 4" } }
    - { do: drag, name: P, to: [0, 0], expect: { shows: "[4] [graph] [4] 4" } }
```

```yaml case
name: an extend made or shown again leaves the edit of the input typed into through another extend
# A drag of the point is a change the reader makes without leaving the input.
doenetML: |
    <mathInput name="a" prefill="1"/>
    <mathInput name="e" extend="$a"/>
    <graph><point name="P">(0,0)</point></graph>
    <conditionalContent name="cc"><case condition="$P.x > 1"><mathInput name="f" extend="$a"/></case></conditionalContent>
    <p>$a</p>
expect: { shows: "[1] [1] [graph] 1" }
steps:
    - { do: editMath, name: e, value: "4", expect: { shows: "[4] [4] [graph] 1" } }
    - { do: drag, name: P, to: [2, 0], expect: { shows: "[4] [4] [graph] [4] 1" } }
    - { do: drag, name: P, to: [0, 0], expect: { shows: "[4] [4] [graph] 1" } }
    - { do: drag, name: P, to: [2, 0], expect: { shows: "[4] [4] [graph] [4] 1" } }
```

```yaml case
name: a reload enters the edit of every input, not only the last edited
doenetML: |
    <mathInput name="mi" prefill="1"/>
    <textInput name="ti" prefill="a"/>
    <mathInput name="mi2" prefill="2"/>
    <codeEditor name="ce" prefill="a"/>
    <p name="p">$mi $ti $mi2 $ce</p>
expect: { shows: "[1] [a] [2] 1 a 2 a" }
steps:
    - { do: editMath, name: mi, value: "4", expect: { shows: "[4] [a] [2] 1 a 2 a" } }
    - { do: editText, name: ti, value: b, expect: { shows: "[4] [b] [2] 1 a 2 a" } }
    - { do: editText, name: ce, value: b, expect: { shows: "[4] [b] [2] 1 a 2 a" } }
    - { do: editMath, name: mi2, value: "5", expect: { shows: "[4] [b] [5] 1 a 2 a" } }
    - { do: reload, expect: { shows: "[4] [b] [5] 4 b 5 b" } }
```

```yaml case
name: an input disabled as the reader types into it enters the edit
doenetML: <mathInput name="mi" prefill="1" disabled="$mi.immediateValue > 3"/><p>$mi</p>
expect: { shows: "[1] 1" }
steps:
    - { do: editMath, name: mi, value: "2", expect: { shows: "[2] 1" } }
    - { do: editMath, name: mi, value: "4", expect: { shows: "[4] 4", references: [{ ref: $mi.disabled, value: true }] } }
```

```yaml case
name: an input disabled by an edit another input enters is entered too
# A drag of the point is a change the reader makes without leaving the input.
doenetML: |
    <mathInput name="mi" prefill="1" disabled="$cc.c.value > 3"/>
    <graph><point name="P">(0,0)</point></graph>
    <conditionalContent name="cc"><case condition="$P.x > 1"><mathInput name="c" copyWithState="$mi"/></case></conditionalContent>
    <p>$mi</p>
expect: { shows: "[1] [graph] 1", diagnostics: [{ level: info, marks: '$cc.c.value' }] }
steps:
    - { do: editMath, name: mi, value: "4", expect: { shows: "[4] [graph] 1" } }
    - do: drag
      name: P
      to: [2, 0]
      expect:
          shows: "[4] [graph] [4] 4"
          references: [{ ref: $mi.disabled, value: true }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$cc.c.value"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.c.value"'
```

```yaml case
name: an input disabled while its case is withheld enters the edit it was withheld with when shown again
doenetML: |
    <graph><point name="P">(0,0)</point></graph>
    <booleanInput name="d"/>
    <conditionalContent name="cc"><case condition="$P.x < 1"><mathInput name="w" prefill="1" disabled="$d"/><p>$w</p></case></conditionalContent>
expect: { shows: "[graph] [false] [1] 1" }
steps:
    - { do: editMath, name: cc.w, value: "4", expect: { shows: "[graph] [false] [4] 1" } }
    - { do: drag, name: P, to: [2, 0], expect: { shows: "[graph] [false]" } }
    - { do: setBoolean, name: d, value: true, expect: { shows: "[graph] [true]" } }
    - { do: drag, name: P, to: [0, 0], expect: { shows: "[graph] [true] [4] 4" } }
```

```yaml case
principle: ACTIONS-1.1
name: an edit entered as its input is disabled runs the actions chained to the input
# A drag of the point is a change the reader makes without leaving the input.
doenetML: |
    <mathInput name="mi" prefill="1" disabled="$P.x > 1"/>
    <graph><point name="P">(0,0)</point></graph>
    <number name="count">0</number>
    <updateValue name="uv" target="$count" newValue="$count+1" type="number" triggerWith="$mi"/>
expect: { shows: "[1] [graph] 0" }
steps:
    - { do: editMath, name: mi, value: "4", expect: { shows: "[4] [graph] 0" } }
    - do: drag
      name: P
      to: [2, 0]
      expect:
          shows: "[4] [graph] 1"
          references: [{ ref: $mi, value: 4 }]
    - { do: drag, name: P, to: [0, 0], expect: { shows: "[4] [graph] 1" } }
    - { do: reload, expect: { shows: "[4] [graph] 1" } }
```

### SAVING-2.5: what names a component to a host is the same on every load

**Rule.** What the document tells a host to identify a component (on a recorded event, such as an
answer's submission) is the same on every load of the same document with the same saved state. It
comes from the component's name path, or for a component with none (an unnamed answer, one a copy
or repeat makes), from the same place a saved value is keyed by (SAVING-2.3), never from the order
in which the core made components. The inputs recorded in a `"submitted"` event are named by their
full paths (`k.n` for the input `n` of a section `k`), those of an extended section and of a copied
one alike. Every event also says what kind of object it is about (an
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
added; the viewer's DOM ids of unnamed components are index-based), #5163 (the JavaScript core names
the inputs of an extended section without their paths).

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
are safe for every student (cells-core ADR 0017) is a product decision not yet made (#4528); until then,
tests that state survives an edit check the core, not a principle.
