# Copies: `copy` and `copyWithState`

What `copy` and `copyWithState` mean. Every rule a copy shares with an `extend` has its own id
here, with its own examples; [references.md](references.md) states the `extend` side.

Part of the [DoenetML principles](README.md). `COPIES-1.n` are Tier 1, author guarantees;
`COPIES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core and
the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a blank; an
input shows its value in brackets, `[x]`, and a graph shows as
`[graph]`. "Type `x` in `mi`" is a reader entering `x` in the input `mi`; "check `b`" checks the
boolean input `b`. `«a»` is a value drawn at random, the same wherever `«a»` appears. A diagnostic
is given by its level and the text it marks; its code and words are today's (DIAGNOSTICS' Tier 3
note).

For the author, one sentence each:
- `extend`: the same component, with your changes (REFERENCES-1.9);
- `copy`: written again here;
- `copyWithState`: a duplicate, with the reader's work and the random choices.

---

## The two copies

### COPIES-1.1: a `copy` is its source's DoenetML written again here, unlinked from it

**Rule.** `<T copy="$x" …/>` behaves as if x's DoenetML were written again at that spot, with what
is written on the copy applied (COPIES-1.9 to COPIES-1.11). It carries none of the reader's state
and none of x's random choices: it starts as written content does. Its random components draw
their own values as written ones do (CHOICES-1.1: a selection is fixed for a given variant), kept
through a reload, so two copies of one source differ. A copy of a choosing tag chooses again, by
what is written on it, and a copy of a `<conditionalContent>` or a repeat decides its own case or
iterations. A `<group>` made by `copy` of a `<conditionalContent>` copies the case (or else)
shown when it is made, so it doesn't follow the condition afterward.

Once made, a copy is on its own: a later change to x doesn't reach it, and a change to the copy
doesn't reach x. References inside it stay live (COPIES-1.4, COPIES-1.6). A copy keeps what it was
made from through a reload: `copy="$cc.p"` is made from the case shown when it was made, also after
a reload (SAVING-2.1). A copy that an update makes (a case becoming shown) is made from its source as
that update leaves it, whatever order the DoenetML is written in.

**Examples.**
| Written | Result |
|---|---|
| `<p name="p">a <math>x+1</math></p><p copy="$p"/>` | shows `a x + 1 a x + 1` |
| `<text name="t">a</text><textInput name="ti" bindValueTo="$t"/><text copy="$t"/>` | shows `a [a] a`. Type `b` in `ti`: `b [b] a` |
| `<math name="m"/><mathInput name="mi" bindValueTo="$m"/><p><math copy="$m"/></p>` | shows `＿ [] ＿`. Type `5x` in `mi`: `5 x [5x] ＿`, and the same after a reload |
| `<mathInput name="mi" prefill="1"/><booleanInput name="b"/><conditionalContent condition="$b"><mathInput copy="$mi"/></conditionalContent>` | shows `[1] [false]`. Type `5` in `mi`, then check `b`: `[5] [true] [1]` |
| `<booleanInput name="b" prefill="true"/><conditionalContent name="cc"><case condition="$b"><text>yes</text></case><else><text>no</text></else></conditionalContent><group copy="$cc"/>` | shows `[true] yes yes`. Uncheck `b`: `[false] no yes` |
| `<p><selectFromSequence name="s" from="1" to="1000"/></p><p><selectFromSequence copy="$s"/></p>` | shows `«a» «b»`, two draws of their own; the same after a reload |
| `<p><selectFromSequence name="s" from="1" to="4" numToSelect="2"/></p><p><selectFromSequence name="c" copy="$s" numToSelect="4"/></p><p><sum>$c</sum></p>` | shows `«a» «b» 10`: the copy picks all four |

**Exceptions.**
- The reader's state and the random choices: `copyWithState`, COPIES-1.2 and COPIES-1.3.
- A copy of a property or a list entry, which has no DoenetML: COPIES-1.5.
- What a copy takes from where its source sits (nothing): INHERITANCE-1.7. The label it shows:
  INHERITANCE-1.9.
- An `<award>` or a `<choice>` can only be copied: ANSWERS-2.2.

**Why.** A module defined in a `<setup>` and used several times, or a question repeated with new
numbers, is meant as if the DoenetML were written again by hand, and two `<select>`s written by
hand choose independently.

**Related.** COPIES-1.2, COPIES-1.3, COPIES-1.9, COPIES-1.10, PLACEMENT-1.3, REFERENCES-1.9,
SAVING-2.1, INHERITANCE-1.7.

**Status.** Known violations: #2580 (an `<award copy>` whose source isn't known at load, or written
in an `<answer copy>`, still gets the input an answer adds), #3885 (a copy made as its source's case
changes, written before the source, is made from the case shown before the change), #4420 (the cells
core: a copied `<text>` or `<math>` in a graph shares its source's anchor).

**Cases.**

```yaml case
name: a copy shows its source's content
doenetML: <p name="p">a <math>x+1</math></p><p copy="$p"/>
expect: { shows: a x + 1 a x + 1 }
```

```yaml case
name: "a copy is not linked to its source: a later change doesn't reach it"
doenetML: <text name="t">a</text><textInput name="ti" bindValueTo="$t"/><text copy="$t"/>
expect: { shows: "a [a] a" }
steps:
    - do: typeText
      name: ti
      value: b
      expect: { shows: "b [b] a" }
```

```yaml case
name: "a copy of a math with no content is not linked to it: a change and a reload don't reach it"
doenetML: |
    <math name="m"/>
    <mathInput name="i" bindValueTo="$m"/>
    <p><math copy="$m"/></p>
expect: { shows: "＿ [] ＿" }
steps:
    - do: typeMath
      name: i
      value: "5x"
      expect: { shows: "5 x [5x] ＿" }
    - do: reload
      expect: { shows: "5 x [5x] ＿" }
```

```yaml case
name: a copy starts as written, not from what the reader did to its source
doenetML: <mathInput name="mi" prefill="1"/><booleanInput name="b"/><conditionalContent condition="$b"><mathInput copy="$mi"/></conditionalContent>
expect: { shows: "[1] [false]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] [false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[5] [true] [1]" }
```

```yaml case
name: a copy's random choices are its own, and stay through a reload
doenetML: <p><selectFromSequence name="s" from="1" to="1000"/></p><p><selectFromSequence copy="$s"/></p>
expect: { shows: «a» «b» }
steps:
    - do: reload
      expect: { shows: «a» «b» }
```

```yaml case
name: "a copy of a choosing tag chooses again: an attribute that decides what is chosen applies"
doenetML: <p><selectFromSequence name="s" from="1" to="4" numToSelect="2"/></p><p><selectFromSequence name="c" copy="$s" numToSelect="4"/></p><p><sum>$c</sum></p>
expect: { shows: «a» «b» 10 }
```

```yaml case
name: a copy of a point starts where it is, and moves on its own
doenetML: <graph><point name="P">(1,2)</point><point copy="$P" name="C"/></graph>
expect:
    renders:
        P: { coords: [1, 2] }
        C: { coords: [1, 2] }
steps:
    - do: drag
      name: C
      to: [3, 4]
      expect:
          renders:
              P: { coords: [1, 2] }
              C: { coords: [3, 4] }
```

```yaml case
principle: SAVING-2.1
name: a copy of a name in a case is made again from that case after a reload
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b"><p name="p">m: <mathInput name="a" prefill="1" /></p></case>
        <else><p name="p">t: <textInput name="a" prefill="hi" /></p></else>
    </conditionalContent>
    <p copy="$cc.p" name="cp" />
expect: { shows: "[true] m: [1] m: [1]" }
steps:
    - do: typeMath
      name: cp.a
      value: "7"
      expect: { shows: "[true] m: [1] m: [7]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] t: [hi] m: [7]" }
    - do: reload
      expect: { shows: "[false] t: [hi] m: [7]" }
```

```yaml case
name: a copy made as its source's case changes is made from the case shown after the change, also when written first
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc2">
        <case condition="$b"><p copy="$cc.p" name="cp" /><p copy="$e.p" name="ep" /></case>
        <else><p copy="$cc.p" name="cp" /><p copy="$e.p" name="ep" /></else>
    </conditionalContent>
    <conditionalContent name="cc">
        <case condition="$b"><p name="p">m: <mathInput name="a" prefill="1" /></p></case>
        <else><p name="p">t: <textInput name="a" prefill="hi" /></p></else>
    </conditionalContent>
    <conditionalContent extend="$cc" name="e" />
expect: { shows: "[true] m: [1] m: [1] m: [1] m: [1]" }
steps:
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] t: [hi] t: [hi] t: [hi] t: [hi]" }
    - do: reload
      expect: { shows: "[false] t: [hi] t: [hi] t: [hi] t: [hi]" }
expectedFailures:
    js:
        ref: "#3885"
        reason: "the copies in cc2, written first, are made from the case cc showed before the change, and kept through a reload"
        fails:
            - "after step 1 (setBoolean): shows"
            - "after step 2 (reload): shows"
    cells:
        ref: "#3840, #3881"
        reason: "a copy of a name every case writes, written in a case of another <conditionalContent>, is refused (it would hold the case shown at load); an extend of a <conditionalContent> is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$e.p\" name=\"ep\" />"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<p copy=\"$e.p\" name=\"ep\" />"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
            - 'after step 2 (reload): unexpected error cells-unsupported at "<p copy=\"$e.p\" name=\"ep\" />"'
```

```yaml case
name: a copy made as its source's case changes is made from the case shown after the change, when written after its source
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b"><p name="p">m: <mathInput name="a" prefill="1" /></p></case>
        <else><p name="p">t: <textInput name="a" prefill="hi" /></p></else>
    </conditionalContent>
    <conditionalContent name="cc2">
        <case condition="$b"><p copy="$cc.p" name="cp" /></case>
        <else><p copy="$cc.p" name="cp" /></else>
    </conditionalContent>
expect: { shows: "[true] m: [1] m: [1]" }
steps:
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] t: [hi] t: [hi]" }
    - do: reload
      expect: { shows: "[false] t: [hi] t: [hi]" }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "a copy of a name every case writes, written in a case of another <conditionalContent>, is refused (it would hold the case shown at load), so cc2 shows nothing"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
```

```yaml case
name: a group copied from a conditional holds the case shown when it was made, and keeps what was entered in it
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b"><mathInput name="a" prefill="1" /></case>
        <else><mathInput name="a" prefill="2" /><text>else</text></else>
    </conditionalContent>
    <group copy="$cc" name="c" />
expect: { shows: "[true] [1] [1]" }
steps:
    - do: typeMath
      name: c.a
      value: "7"
      expect: { shows: "[true] [1] [7]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [2] else [7]" }
    - do: reload
      expect: { shows: "[false] [2] else [7]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [1] [7]" }
    - do: reload
      expect: { shows: "[true] [1] [7]" }
```

```yaml case
name: a copy of a repeat, a copy of a section holding it and a copy of that copy each keep their own right and wrong answers, through a reload
doenetML: |
    <section name="sec1"><mathInput name="n" prefill="1" /><setup><sequence name="s" length="$n"/></setup><repeat for="$s" valueName="v" name="r"><answer name="ans">2$v</answer></repeat></section>
    <section name="sec2"><repeat copy="$sec1.r" name="r" /></section>
    <section name="sec3" copy="$sec1" />
    <section name="sec4" copy="$sec2" />
    <p>$sec1.r[1].ans.creditAchieved $sec2.r[1].ans.creditAchieved $sec3.r[1].ans.creditAchieved $sec4.r[1].ans.creditAchieved</p>
expect: { shows: "[1] [answer] [answer] [1] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: "sec1.r[1].ans", value: "2", expect: {} }
    - { do: submit, name: "sec1.r[1].ans", expect: { shows: "[1] [answer] [answer] [1] [answer] [answer] 1 0 0 0" } }
    - { do: typeMath, name: "sec2.r[1].ans", value: "12", expect: {} }
    - { do: submit, name: "sec2.r[1].ans", expect: { shows: "[1] [answer] [answer] [1] [answer] [answer] 1 0 0 0" } }
    - { do: typeMath, name: "sec3.r[1].ans", value: "2", expect: {} }
    - { do: submit, name: "sec3.r[1].ans", expect: { shows: "[1] [answer] [answer] [1] [answer] [answer] 1 0 1 0" } }
    - { do: typeMath, name: "sec4.r[1].ans", value: "32", expect: {} }
    - { do: submit, name: "sec4.r[1].ans", expect: { shows: "[1] [answer] [answer] [1] [answer] [answer] 1 0 1 0" } }
    - { do: typeMath, name: sec1.n, value: "2", expect: { shows: "[2] [answer], [answer] [answer], [answer] [1] [answer] [answer], [answer] 1 0 1 0" } }
    - { do: typeMath, name: sec3.n, value: "2", expect: { shows: "[2] [answer], [answer] [answer], [answer] [2] [answer], [answer] [answer], [answer] 1 0 1 0" } }
    - { do: typeMath, name: "sec2.r[2].ans", value: "4", expect: {} }
    - do: submit
      name: "sec2.r[2].ans"
      expect:
          references:
              - { ref: "$sec2.r[2].ans.creditAchieved", value: 1 }
              - { ref: "$sec1.r[2].ans.creditAchieved", value: 0 }
              - { ref: "$sec4.r[2].ans.creditAchieved", value: 0 }
    - { do: typeMath, name: "sec4.r[2].ans", value: "14", expect: {} }
    - do: submit
      name: "sec4.r[2].ans"
      expect:
          references:
              - { ref: "$sec4.r[2].ans.creditAchieved", value: 0 }
              - { ref: "$sec2.r[2].ans.creditAchieved", value: 1 }
    - do: reload
      expect:
          shows: "[2] [answer], [answer] [answer], [answer] [2] [answer], [answer] [answer], [answer] 1 0 1 0"
          references:
              - { ref: "$sec2.r[2].ans.creditAchieved", value: 1 }
              - { ref: "$sec4.r[2].ans.creditAchieved", value: 0 }
              - { ref: "$sec4.r[2].ans.submittedResponse", value: 14 }
              - { ref: "$sec2.r[1].ans.submittedResponse", value: 12 }
```

```yaml case
name: a copy of a repeat of answers has answers of its own, right and wrong, and reads the same values
doenetML: |
    <mathInput name="n" prefill="1" />
    <repeatForSequence length="$n" name="r" valueName="v"><answer name="ans">2$v</answer></repeatForSequence>
    <repeatForSequence copy="$r" name="r2" />
expect: { shows: "[1] [answer] [answer]" }
steps:
    - do: typeMath
      name: r[1].ans
      value: "2"
      expect: { shows: "[1] [answer] [answer]" }
    - do: submit
      name: r[1].ans
      expect:
          references:
              - { ref: "$r[1].ans.creditAchieved", value: 1 }
              - { ref: "$r2[1].ans.creditAchieved", value: 0 }
    - { do: typeMath, name: "r2[1].ans", value: "3", expect: {} }
    - do: submit
      name: r2[1].ans
      expect:
          references:
              - { ref: "$r[1].ans.creditAchieved", value: 1 }
              - { ref: "$r2[1].ans.creditAchieved", value: 0 }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [answer], [answer] [answer], [answer]" }
    - { do: typeMath, name: "r[2].ans", value: "4", expect: {} }
    - do: submit
      name: r[2].ans
      expect:
          references:
              - { ref: "$r[2].ans.creditAchieved", value: 1 }
              - { ref: "$r2[2].ans.creditAchieved", value: 0 }
    - { do: typeMath, name: "r2[2].ans", value: "6", expect: {} }
    - do: submit
      name: r2[2].ans
      expect:
          references:
              - { ref: "$r[2].ans.creditAchieved", value: 1 }
              - { ref: "$r2[2].ans.creditAchieved", value: 0 }
```

```yaml case
name: copies of a repeatForSequence of answers, of a section holding it and of a copy of the repeat each keep their own answers, through a reload
doenetML: |
    <section name="sec1"><mathInput name="n" prefill="1"/><repeatForSequence valueName="v" length="$n" name="r"><answer name="ans">2$v</answer></repeatForSequence></section>
    <section name="sec2"><repeatForSequence copy="$sec1.r" name="r"/></section>
    <section name="sec3" copy="$sec1"/>
    <section name="sec4" copy="$sec2"/>
    <p name="c">$sec1.r[1].ans.creditAchieved $sec2.r[1].ans.creditAchieved $sec3.r[1].ans.creditAchieved $sec4.r[1].ans.creditAchieved</p>
expect: { showsOf: [{ name: c, shows: "0 0 0 0" }] }
steps:
    - { do: typeMath, name: "sec1.r[1].ans", value: "2", expect: {} }
    - { do: submit, name: "sec1.r[1].ans", expect: { showsOf: [{ name: c, shows: "1 0 0 0" }] } }
    - { do: typeMath, name: "sec2.r[1].ans", value: "2", expect: {} }
    - { do: submit, name: "sec2.r[1].ans", expect: { showsOf: [{ name: c, shows: "1 1 0 0" }] } }
    - { do: typeMath, name: "sec3.r[1].ans", value: "22", expect: {} }
    - { do: submit, name: "sec3.r[1].ans", expect: { showsOf: [{ name: c, shows: "1 1 0 0" }] } }
    - { do: typeMath, name: sec3.n, value: "2", expect: {} }
    - { do: typeMath, name: "sec3.r[2].ans", value: "4", expect: {} }
    - { do: submit, name: "sec3.r[2].ans", expect: { references: [{ ref: "$sec3.r[2].ans.creditAchieved", value: 1 }] } }
    - { do: typeMath, name: "sec4.r[1].ans", value: "12", expect: {} }
    - { do: submit, name: "sec4.r[1].ans", expect: { showsOf: [{ name: c, shows: "1 1 0 0" }] } }
    - do: reload
      expect:
          showsOf: [{ name: c, shows: "1 1 0 0" }]
          references:
              - { ref: "$sec4.r[1].ans.submittedResponse", value: 12 }
              - { ref: "$sec3.r[1].ans.submittedResponse", value: 22 }
              - { ref: "$sec3.r[2].ans.creditAchieved", value: 1 }
expectedFailures:
    js:
        ref: "#4628"
        reason: "with a copy in the document, the last submission is saved after the save returns, so the reload right after it loses it"
        fails:
            - "after step 12 (reload): $sec4.r[1].ans.submittedResponse is"
```

```yaml case
name: a value typed into an entry of a copy of a list stays with the copy, through a reload, and its source keeps its own
doenetML: |
    <list name="ml" type="math">x <math>y</math> z</list><list name="mc" copy="$ml"/>
    <list name="tl" type="text">a <text>b</text></list><list name="tc" copy="$tl"/>
    <list name="bl" type="boolean">true false</list><list name="bc" copy="$bl"/>
    <list name="il" type="interval">(1,2) [3,4]</list><list name="ic" copy="$il"/>
    <mathInput name="m1" bindValueTo="$mc[1]"/><mathInput name="m2" bindValueTo="$mc[2]"/><textInput name="t2" bindValueTo="$tc[2]"/><booleanInput name="b2" bindValueTo="$bc[2]"/><mathInput name="i2" bindValueTo="$ic[2]"/>
expect: { shows: "x, y, z x, y, z a, b a, b true, false true, false (1, 2), [3, 4] (1, 2), [3, 4] [x][y][b][false][[3, 4]]" }
steps:
    - { do: typeMath, name: m1, value: "q", expect: { shows: "x, y, z q, y, z a, b a, b true, false true, false (1, 2), [3, 4] (1, 2), [3, 4] [q][y][b][false][[3, 4]]" } }
    - { do: typeMath, name: m2, value: "r^2", expect: { shows: "x, y, z q, r^{2}, z a, b a, b true, false true, false (1, 2), [3, 4] (1, 2), [3, 4] [q][r^2][b][false][[3, 4]]" } }
    - { do: typeText, name: t2, value: "zz", expect: { shows: "x, y, z q, r^{2}, z a, b a, zz true, false true, false (1, 2), [3, 4] (1, 2), [3, 4] [q][r^2][zz][false][[3, 4]]" } }
    - { do: setBoolean, name: b2, value: true, expect: { shows: "x, y, z q, r^{2}, z a, b a, zz true, false true, true (1, 2), [3, 4] (1, 2), [3, 4] [q][r^2][zz][true][[3, 4]]" } }
    - { do: typeMath, name: i2, value: "(7,8)", expect: { shows: "x, y, z q, r^{2}, z a, b a, zz true, false true, true (1, 2), [3, 4] (1, 2), (7, 8) [q][r^2][zz][true][(7,8)]" } }
    - { do: reload, expect: { shows: "x, y, z q, r^{2}, z a, b a, zz true, false true, true (1, 2), [3, 4] (1, 2), (7, 8) [q][r^2][zz][true][(7,8)]" } }
expectedFailures:
    cells:
        ref: "#4438, #3462"
        reason: "a value typed into an entry of the copy that is a component written in the list reaches the source too, and those typed into pieces are lost on reload"
        fails:
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeText): shows"
            - "after step 4 (setBoolean): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (reload): shows"
```

```yaml case
name: a copy of a substitute written with another type is its source's DoenetML read as that type
doenetML: |
    <substitute name="t" type="text" match="x" replacement="y">x+1</substitute>
    <substitute name="s" type="math" match="x" replacement="y">x+1</substitute>
    <p name="q"><substitute name="c1" copy="$t" type="math"/>|<substitute name="c2" copy="$s" type="text"/>|<substitute name="c3" copy="$s" type="text" replacement="z"/></p>
expect:
    showsOf: [{ name: q, shows: "y + 1|y+1|z+1" }]
    references:
        - { ref: $c1, value: "y+1" }
        - { ref: $c2, value: "y+1" }
        - { ref: $c3, value: "z+1" }
expectedFailures:
    js:
        ref: "#4765"
        reason: "a copy of a math substitute written with type text is the math's value as text, y + 1, not the source's content read as text"
        fails:
            - "after the load: $c2 is"
            - "after the load: $c3 is"
    cells:
        ref: "#4754"
        reason: "a copy of a substitute is refused (e0065)"
        fails:
            - "after the load: q shows"
            - "after the load: $c1 is"
            - "after the load: $c2 is"
            - "after the load: $c3 is"
            - 'after the load: unexpected error doenet-e0065 at "<substitute name=\"c1\" copy=\"$t\" type=\"math\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<substitute name=\"c2\" copy=\"$s\" type=\"text\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<substitute name=\"c3\" copy=\"$s\" type=\"text\" replacement=\"z\"/>"'
```

```yaml case
name: a copy of each tag that selects or shuffles chooses for itself, and a copyWithState keeps what its source chose, the same on another load and through a reload
principle: [COPIES-1.3, CHOICES-1.6]
variants: [1, 2, 3]
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p name="a0"><select name="a" type="number" numToSelect="5">0 1 2 3 4 5 6 7 8 9</select></p><p name="a1"><select copy="$a"/></p><p name="a2"><select copy="$a"/></p><p name="aw"><select copyWithState="$a"/></p>
    <p name="b0"><selectFromSequence name="b" from="1" to="1000000" numToSelect="2"/></p><p name="b1"><selectFromSequence copy="$b"/></p><p name="b2"><selectFromSequence copy="$b"/></p><p name="bw"><selectFromSequence copyWithState="$b"/></p>
    <p name="c0"><selectRandomNumbers name="c" numToSelect="2"/></p><p name="c1"><selectRandomNumbers copy="$c"/></p><p name="c2"><selectRandomNumbers copy="$c"/></p><p name="cw"><selectRandomNumbers copyWithState="$c"/></p>
    <p name="d0"><selectPrimeNumbers name="d" to="100000" numToSelect="2"/></p><p name="d1"><selectPrimeNumbers copy="$d"/></p><p name="d2"><selectPrimeNumbers copy="$d"/></p><p name="dw"><selectPrimeNumbers copyWithState="$d"/></p>
    <p name="e0"><shuffle name="e"><number>0</number><number>1</number><number>2</number><number>3</number><number>4</number><number>5</number><number>6</number><number>7</number><number>8</number><number>9</number></shuffle></p><p name="e1"><shuffle copy="$e"/></p><p name="e2"><shuffle copy="$e"/></p><p name="ew"><shuffle copyWithState="$e"/></p>
expect:
    showsOf: &chosen
        - { name: a0, shows: "«a»" }
        - { name: a1, shows: "«≠a»" }
        - { name: a1, shows: "«a1»" }
        - { name: a2, shows: "«≠a»" }
        - { name: a2, shows: "«≠a1»" }
        - { name: a2, shows: "«a2»" }
        - { name: aw, shows: "«a»" }
        - { name: b0, shows: "«b»" }
        - { name: b1, shows: "«≠b»" }
        - { name: b1, shows: "«b1»" }
        - { name: b2, shows: "«≠b»" }
        - { name: b2, shows: "«≠b1»" }
        - { name: b2, shows: "«b2»" }
        - { name: bw, shows: "«b»" }
        - { name: c0, shows: "«c»" }
        - { name: c1, shows: "«≠c»" }
        - { name: c1, shows: "«c1»" }
        - { name: c2, shows: "«≠c»" }
        - { name: c2, shows: "«≠c1»" }
        - { name: c2, shows: "«c2»" }
        - { name: cw, shows: "«c»" }
        - { name: d0, shows: "«d»" }
        - { name: d1, shows: "«≠d»" }
        - { name: d1, shows: "«d1»" }
        - { name: d2, shows: "«≠d»" }
        - { name: d2, shows: "«≠d1»" }
        - { name: d2, shows: "«d2»" }
        - { name: dw, shows: "«d»" }
        - { name: e0, shows: "«e»" }
        - { name: e1, shows: "«≠e»" }
        - { name: e1, shows: "«e1»" }
        - { name: e2, shows: "«≠e»" }
        - { name: e2, shows: "«≠e1»" }
        - { name: e2, shows: "«e2»" }
        - { name: ew, shows: "«e»" }
steps:
    - { do: load, expect: { showsOf: *chosen } }
    - { do: reload, expect: { showsOf: *chosen } }
```

```yaml case
name: each copy of a shuffled choice input has an order of its own, and a copyWithState its source's, the same on another load and through a reload
principle: [COPIES-1.3, CHOICES-1.6]
variants: [1, 2, 3]
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup><choiceInput name="f" shuffleOrder><choice>0</choice><choice>1</choice><choice>2</choice><choice>3</choice><choice>4</choice><choice>5</choice><choice>6</choice><choice>7</choice><choice>8</choice><choice>9</choice></choiceInput><choiceInput name="g1" copy="$f"/><choiceInput name="g2" copy="$f"/><choiceInput name="gw" copyWithState="$f"/></setup>
    <p name="f0">$f.choiceTexts</p><p name="f1">$g1.choiceTexts</p><p name="f2">$g2.choiceTexts</p><p name="fw">$gw.choiceTexts</p>
expect:
    showsOf: &chosen
        - { name: f0, shows: "«f»" }
        - { name: f1, shows: "«≠f»" }
        - { name: f1, shows: "«f1»" }
        - { name: f2, shows: "«≠f»" }
        - { name: f2, shows: "«≠f1»" }
        - { name: f2, shows: "«f2»" }
        - { name: fw, shows: "«f»" }
steps:
    - { do: load, expect: { showsOf: *chosen } }
    - { do: reload, expect: { showsOf: *chosen } }
expectedFailures:
    cells:
        ref: "#4942"
        reason: "the choiceTexts of a copy or a copyWithState of a choice input are NaN"
        fails:
            - 'after the load (variant 1): f2 shows'
            - 'after the load (variant 1): fw shows'
            - 'after step 1 (load) (variant 1): f2 shows'
            - 'after step 1 (load) (variant 1): fw shows'
            - 'after step 2 (reload) (variant 1): f2 shows'
            - 'after step 2 (reload) (variant 1): fw shows'
            - 'after the load (variant 2): f2 shows'
            - 'after the load (variant 2): fw shows'
            - 'after step 1 (load) (variant 2): f2 shows'
            - 'after step 1 (load) (variant 2): fw shows'
            - 'after step 2 (reload) (variant 2): f2 shows'
            - 'after step 2 (reload) (variant 2): fw shows'
            - 'after the load (variant 3): f2 shows'
            - 'after the load (variant 3): fw shows'
            - 'after step 1 (load) (variant 3): f2 shows'
            - 'after step 1 (load) (variant 3): fw shows'
            - 'after step 2 (reload) (variant 3): f2 shows'
            - 'after step 2 (reload) (variant 3): fw shows'
```

```yaml case
name: each copy of a sampler draws for itself, and a copyWithState keeps its source's draws, through a reload
principle: COPIES-1.3
variants: [1, 2, 3]
doenetML: |
    <p name="a0"><sampleRandomNumbers name="a" numSamples="2"/></p><p name="a1"><sampleRandomNumbers copy="$a"/></p><p name="a2"><sampleRandomNumbers copy="$a"/></p><p name="aw"><sampleRandomNumbers copyWithState="$a"/></p>
    <p name="b0"><samplePrimeNumbers name="b" to="100000" numSamples="2"/></p><p name="b1"><samplePrimeNumbers copy="$b"/></p><p name="b2"><samplePrimeNumbers copy="$b"/></p><p name="bw"><samplePrimeNumbers copyWithState="$b"/></p>
expect:
    showsOf: &drawn
        - { name: a0, shows: "«a»" }
        - { name: a1, shows: "«≠a»" }
        - { name: a1, shows: "«a1»" }
        - { name: a2, shows: "«≠a»" }
        - { name: a2, shows: "«≠a1»" }
        - { name: a2, shows: "«a2»" }
        - { name: aw, shows: "«a»" }
        - { name: b0, shows: "«b»" }
        - { name: b1, shows: "«≠b»" }
        - { name: b1, shows: "«b1»" }
        - { name: b2, shows: "«≠b»" }
        - { name: b2, shows: "«≠b1»" }
        - { name: b2, shows: "«b2»" }
        - { name: bw, shows: "«b»" }
steps:
    - { do: reload, expect: { showsOf: *drawn } }
```

```yaml case
name: made after the reader worked on their sources, a copy of an input or a point starts as written and a copyWithState where the reader left it, and what is typed in the copy stays its own, through a reload
principle: COPIES-1.2
doenetML: |
    <mathInput name="mi" prefill="1"/><graph><point name="P">(1,2)</point></graph><booleanInput name="show"/>
    <conditionalContent name="cc" condition="$show"><mathInput name="mic" copy="$mi"/><mathInput name="miw" copyWithState="$mi"/><graph><point name="Pc" copy="$P"/><point name="Pw" copyWithState="$P"/></graph><p name="p">$mic $miw $Pc $Pw</p></conditionalContent>
expect: { shows: "[1] [graph: point] [false]" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "[5] [graph: point] [false]" } }
    - { do: drag, name: P, to: [7, 8], expect: { renders: { P: { coords: [7, 8] } } } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[5] [graph: point] [true] [1] [5] [graph: point, point] 1 5 (1,2) (7,8)" } }
    - { do: typeMath, name: cc.mic, value: "3", expect: { shows: "[5] [graph: point] [true] [3] [5] [graph: point, point] 3 5 (1,2) (7,8)" } }
    - { do: reload, expect: { shows: "[5] [graph: point] [true] [3] [5] [graph: point, point] 3 5 (1,2) (7,8)" } }
```

```yaml case
name: each copy of a module draws its own number, and a copyWithState of one keeps that copy's number
principle: PLACEMENT-1.3
doenetML: |
    <setup><module name="m"><p name="v"><selectFromSequence from="1" to="1000000"/></p></module></setup>
    <module name="a" copy="$m"/><module name="b" copy="$m"/><module name="c" copyWithState="$a"/>
expect: { shows: "«a» «≠a» «a»" }
```

```yaml case
name: a copy of a copyWithState of an input or a point, or of an extend of an input, starts as the source is written, through a reload
principle: [COPIES-1.2, COPIES-2.1]
doenetML: |
    <mathInput name="mi" prefill="1"/><mathInput name="e" extend="$mi"/><graph><point name="P">(1,2)</point></graph><booleanInput name="show"/>
    <conditionalContent condition="$show">
        <setup><mathInput name="w" copyWithState="$mi"/><mathInput name="c" copy="$w"/><mathInput name="ec" copy="$e"/></setup>
        <graph><point name="Pw" copyWithState="$P"/><point name="Pc" copy="$Pw"/></graph>
        <p>$w $c|$ec|$Pw $Pc</p>
    </conditionalContent>
expect: { shows: "[1] [1] [graph: point] [false]" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "[5] [5] [graph: point] [false]" } }
    - { do: drag, name: P, to: [7, 8], expect: { renders: { P: { coords: [7, 8] } } } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[5] [5] [graph: point] [true] [graph: point, point] 5 1|1|(7,8) (1,2)" } }
    - { do: reload, expect: { shows: "[5] [5] [graph: point] [true] [graph: point, point] 5 1|1|(7,8) (1,2)" } }
```

```yaml case
name: a copy of a copyWithState of a point written with a reference starts as written, and a copyWithState of one where the reader left the point, through a reload
principle: COPIES-1.2
doenetML: |
    <setup><math name="a">1</math></setup><graph><point name="Q">($a,0)</point></graph><booleanInput name="show"/>
    <conditionalContent condition="$show"><graph><point name="Qw" copyWithState="$Q"/><point name="Qc" copy="$Qw"/><point name="Qww" copyWithState="$Qw"/><point name="Qcww" copy="$Qww"/></graph><p>$Qw $Qc $Qww $Qcww</p></conditionalContent>
expect: { shows: "[graph: point] [false]" }
steps:
    - { do: drag, name: Q, to: [1, 7], expect: { renders: { Q: { coords: [1, 7] } } } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[graph: point] [true] [graph: point, point, point, point] (1,7) (1,0) (1,7) (1,0)", renders: { Q: { coords: [1, 7] } } } }
    - { do: reload, expect: { shows: "[graph: point] [true] [graph: point, point, point, point] (1,7) (1,0) (1,7) (1,0)", renders: { Q: { coords: [1, 7] } } } }
expectedFailures:
    cells:
        ref: "#4946"
        reason: "a copy or a copyWithState, in a conditional, of a point written with a reference is at (0, 0)"
        fails:
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (reload): shows'
```

```yaml case
name: a copy of an extend or of a copyWithState is shown as its source was written, though the reader hid the source, and a copyWithState of either is hidden, through a reload
principle: [COPIES-1.2, COPIES-2.1]
doenetML: |
    <text name="t" hide="false">a</text><text name="e" extend="$t"/><booleanInput name="b" bindValueTo="$t.hide"/><booleanInput name="show"/>
    <conditionalContent condition="$show"><p><text copy="$e"/>|<text copyWithState="$e"/>|<text name="w" copyWithState="$t"/>|<text copy="$w"/>|<text name="ww" copyWithState="$w"/>|<text copy="$ww"/></p></conditionalContent>
expect: { shows: "a a [false] [false]" }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[true] [true] a|||a||a" } }
    - { do: reload, expect: { shows: "[true] [true] a|||a||a" } }
expectedFailures:
    cells:
        ref: "#4947"
        reason: "a copy takes the reader's change to its source's hide, so every copy is hidden"
        fails:
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (reload): shows'
```

```yaml case
name: a copy of what an iteration holds, or of the repeat, made from a copyWithState of a repeat starts as written, through a reload
principle: COPIES-1.2
doenetML: |
    <setup><repeatForSequence name="r" from="1" to="2" valueName="v"><mathInput name="mi" prefill="1"/><text name="t" hide="false">$v</text></repeatForSequence><repeat name="q" for="1 2" valueName="v"><mathInput name="mi" prefill="1"/><text name="t" hide="false">$v</text></repeat></setup>
    <mathInput name="i1" bindValueTo="$r[1].mi"/><booleanInput name="b1" bindValueTo="$r[1].t.hide"/><mathInput name="i2" bindValueTo="$q[1].mi"/><booleanInput name="b2" bindValueTo="$q[1].t.hide"/><booleanInput name="show"/>
    <conditionalContent condition="$show">
        <p><repeatForSequence name="rw" copyWithState="$r"/>|<mathInput copy="$rw[1].mi"/><text copy="$rw[1].t"/>|<repeatForSequence copy="$rw"/></p>
        <p><repeat name="qw" copyWithState="$q"/>|<mathInput copy="$qw[1].mi"/><text copy="$qw[1].t"/>|<repeat copy="$qw"/></p>
    </conditionalContent>
expect: { shows: "[1][false][1][false][false]" }
steps:
    - { do: typeMath, name: i1, value: "5", expect: { shows: "[5][false][1][false][false]" } }
    - { do: typeMath, name: i2, value: "5", expect: { shows: "[5][false][5][false][false]" } }
    - { do: setBoolean, name: b1, value: true, expect: { shows: "[5][true][5][false][false]" } }
    - { do: setBoolean, name: b2, value: true, expect: { shows: "[5][true][5][true][false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[5][true][5][true][true] [5], [1]2|[1]1|[1]1, [1]2 [5], [1]2|[1]1|[1]1, [1]2" } }
    - { do: reload, expect: { shows: "[5][true][5][true][true] [5], [1]2|[1]1|[1]1, [1]2 [5], [1]2|[1]1|[1]1, [1]2" } }
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, as its iterations would have to start from the source's state, which a linked rebuild links instead of seeding (ADR 0128, Consequences); so is a copy of one, and what is copied from it is missing"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeatForSequence copy=\"$rw\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat name=\"qw\" copyWithState=\"$q\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copy=\"$qw\"/>"'
            - 'after step 1 (typeMath): shows'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeatForSequence copy=\"$rw\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat name=\"qw\" copyWithState=\"$q\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat copy=\"$qw\"/>"'
            - 'after step 2 (typeMath): shows'
            - 'after step 2 (typeMath): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-banned at "<repeatForSequence copy=\"$rw\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-banned at "<repeat name=\"qw\" copyWithState=\"$q\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-banned at "<repeat copy=\"$qw\"/>"'
            - 'after step 3 (setBoolean): shows'
            - 'after step 3 (setBoolean): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-banned at "<repeatForSequence copy=\"$rw\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-banned at "<repeat name=\"qw\" copyWithState=\"$q\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-banned at "<repeat copy=\"$qw\"/>"'
            - 'after step 4 (setBoolean): shows'
            - 'after step 4 (setBoolean): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-banned at "<repeatForSequence copy=\"$rw\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-banned at "<repeat name=\"qw\" copyWithState=\"$q\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-banned at "<repeat copy=\"$qw\"/>"'
            - 'after step 5 (setBoolean): shows'
            - 'after step 5 (setBoolean): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 5 (setBoolean): unexpected error cells-banned at "<repeatForSequence copy=\"$rw\"/>"'
            - 'after step 5 (setBoolean): unexpected error cells-banned at "<repeat name=\"qw\" copyWithState=\"$q\"/>"'
            - 'after step 5 (setBoolean): unexpected error cells-banned at "<repeat copy=\"$qw\"/>"'
            - 'after step 6 (reload): shows'
            - 'after step 6 (reload): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 6 (reload): unexpected error cells-banned at "<repeatForSequence copy=\"$rw\"/>"'
            - 'after step 6 (reload): unexpected error cells-banned at "<repeat name=\"qw\" copyWithState=\"$q\"/>"'
            - 'after step 6 (reload): unexpected error cells-banned at "<repeat copy=\"$qw\"/>"'
```

```yaml case
name: a copy of a repeat or a repeatForSequence starts at the prefill and draws its own numbers, and reads its values, through a reload
doenetML: |
    <repeatForSequence name="r" from="1" to="2" valueName="v"><mathInput name="mi" prefill="1"/><p name="s"><selectFromSequence to="1000000" numToSelect="3"/></p><p name="q"><setup><point name="Q">($v,0)</point></setup>$Q</p></repeatForSequence>
    <repeat name="t" for="1 2" valueName="v"><mathInput name="mi" prefill="1"/><p name="s"><selectFromSequence to="1000000" numToSelect="3"/></p><p name="q"><setup><point name="Q">($v,0)</point></setup>$Q</p></repeat>
    <booleanInput name="show"/>
    <conditionalContent name="cc" condition="$show"><repeatForSequence name="rc" copy="$r"/><repeat name="tc" copy="$t"/></conditionalContent>
expect: { shows: "[1] «a» (1,0) [1] «b» (2,0) [1] «c» (1,0) [1] «d» (2,0) [false]" }
steps:
    - { do: typeMath, name: "r[1].mi", value: "5", expect: { shows: "[5] «a» (1,0) [1] «b» (2,0) [1] «c» (1,0) [1] «d» (2,0) [false]" } }
    - { do: typeMath, name: "t[1].mi", value: "6", expect: { shows: "[5] «a» (1,0) [1] «b» (2,0) [6] «c» (1,0) [1] «d» (2,0) [false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[5] «a» (1,0) [1] «b» (2,0) [6] «c» (1,0) [1] «d» (2,0) [true] [1] «≠a» (1,0) [1] «≠b» (2,0) [1] «≠c» (1,0) [1] «≠d» (2,0)" } }
    - { do: reload, expect: { shows: "[5] «a» (1,0) [1] «b» (2,0) [6] «c» (1,0) [1] «d» (2,0) [true] [1] «≠a» (1,0) [1] «≠b» (2,0) [1] «≠c» (1,0) [1] «≠d» (2,0)" } }
```

```yaml case
name: a copy of a repeat or a repeatForSequence starts at the prefill and draws its own numbers, a copyWithState keeps what was typed and drawn, and each reads its values, through a reload
principle: [COPIES-1.2, COPIES-1.3]
doenetML: |
    <repeatForSequence name="r" from="1" to="2" valueName="v"><mathInput name="mi" prefill="1"/><p name="s"><selectFromSequence to="1000000" numToSelect="3"/></p><p name="q"><setup><point name="Q">($v,0)</point></setup>$Q</p></repeatForSequence>
    <repeat name="t" for="1 2" valueName="v"><mathInput name="mi" prefill="1"/><p name="s"><selectFromSequence to="1000000" numToSelect="3"/></p><p name="q"><setup><point name="Q">($v,0)</point></setup>$Q</p></repeat>
    <booleanInput name="show"/>
    <conditionalContent name="cc" condition="$show"><repeatForSequence name="rc" copy="$r"/><repeat name="tc" copy="$t"/><repeatForSequence name="rw" copyWithState="$r"/><repeat name="tw" copyWithState="$t"/></conditionalContent>
expect: { shows: "[1] «a» (1,0) [1] «b» (2,0) [1] «c» (1,0) [1] «d» (2,0) [false]" }
steps:
    - { do: typeMath, name: "r[1].mi", value: "5", expect: { shows: "[5] «a» (1,0) [1] «b» (2,0) [1] «c» (1,0) [1] «d» (2,0) [false]" } }
    - { do: typeMath, name: "t[1].mi", value: "6", expect: { shows: "[5] «a» (1,0) [1] «b» (2,0) [6] «c» (1,0) [1] «d» (2,0) [false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[5] «a» (1,0) [1] «b» (2,0) [6] «c» (1,0) [1] «d» (2,0) [true] [1] «≠a» (1,0) [1] «≠b» (2,0) [1] «≠c» (1,0) [1] «≠d» (2,0) [5] «a» (1,0) [1] «b» (2,0) [6] «c» (1,0) [1] «d» (2,0)" } }
    - { do: reload, expect: { shows: "[5] «a» (1,0) [1] «b» (2,0) [6] «c» (1,0) [1] «d» (2,0) [true] [1] «≠a» (1,0) [1] «≠b» (2,0) [1] «≠c» (1,0) [1] «≠d» (2,0) [5] «a» (1,0) [1] «b» (2,0) [6] «c» (1,0) [1] «d» (2,0)" } }
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, as its iterations would have to start from the source's state, which a linked rebuild links instead of seeding (ADR 0128, Consequences)"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat name=\"tw\" copyWithState=\"$t\"/>"'
            - 'after step 1 (typeMath): shows'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat name=\"tw\" copyWithState=\"$t\"/>"'
            - 'after step 2 (typeMath): shows'
            - 'after step 2 (typeMath): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-banned at "<repeat name=\"tw\" copyWithState=\"$t\"/>"'
            - 'after step 3 (setBoolean): shows'
            - 'after step 3 (setBoolean): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-banned at "<repeat name=\"tw\" copyWithState=\"$t\"/>"'
            - 'after step 4 (reload): shows'
            - 'after step 4 (reload): unexpected error cells-banned at "<repeatForSequence name=\"rw\" copyWithState=\"$r\"/>"'
            - 'after step 4 (reload): unexpected error cells-banned at "<repeat name=\"tw\" copyWithState=\"$t\"/>"'
```

```yaml case
name: a copy of a copyWithState of a module, or of an extend of one, chooses again by the attribute written on it, while a copyWithState or an extend of either keeps the source's choices, through a reload
principle: [COPIES-1.3, COPIES-2.1]
doenetML: |
    <variantControl uniqueVariants="false"/><setup><module name="m"><moduleAttributes><integer name="k">2</integer></moduleAttributes><p name="p"><select name="s" numToSelect="$k" type="number">0 1 2 3 4 5 6 7 8 9</select></p></module></setup>
    <module name="m1" copy="$m"/><module name="mw" copyWithState="$m1" k="4"/><module name="mc" copy="$mw" k="6"/><module name="mww" copyWithState="$mw"/><module name="mcww" copy="$mww" k="5"/>
    <module name="me" extend="$mw"/><module name="ec" copy="$me" k="6"/><module name="ec2" copy="$ec" k="3"/><module name="mee" extend="$me"/><module name="mce" copy="$mee" k="7"/><module name="mwe" copyWithState="$me"/><module name="mcwe" copy="$mwe" k="5"/>
    <p name="n">$m1.s.numItems $mc.s.numItems $mcww.s.numItems|$ec.s.numItems $ec2.s.numItems $mce.s.numItems $mcwe.s.numItems</p>
expect: &again
    showsOf:
        - { name: m1.p, shows: "«a»" }
        - { name: mw.p, shows: "«a»" }
        - { name: mww.p, shows: "«a»" }
        - { name: me.p, shows: "«a»" }
        - { name: mee.p, shows: "«a»" }
        - { name: mwe.p, shows: "«a»" }
        - { name: mc.p, shows: "«mc1», «mc2», «mc3», «mc4», «mc5», «mc6»" }
        - { name: mcww.p, shows: "«mcww1», «mcww2», «mcww3», «mcww4», «mcww5»" }
        - { name: ec.p, shows: "«ec1», «ec2», «ec3», «ec4», «ec5», «ec6»" }
        - { name: ec2.p, shows: "«fc1», «fc2», «fc3»" }
        - { name: mce.p, shows: "«mce1», «mce2», «mce3», «mce4», «mce5», «mce6», «mce7»" }
        - { name: mcwe.p, shows: "«mcwe1», «mcwe2», «mcwe3», «mcwe4», «mcwe5»" }
        - { name: n, shows: "2 6 5|6 3 7 5" }
    diagnostics:
        - { level: warning, marks: '<module name="mw" copyWithState="$m1" k="4"/>', quotes: ["`k`"] }
steps:
    - { do: reload, expect: *again }
expectedFailures:
    cells:
        ref: "#4941"
        reason: "a module attribute reaching a select is no warning on a copyWithState"
        fails:
            - 'after the load: no warning at "<module name=\"mw\" copyWithState=\"$m1\" k=\"4\"/>"'
            - 'after step 1 (reload): no warning at "<module name=\"mw\" copyWithState=\"$m1\" k=\"4\"/>"'
```

```yaml case
name: a copy and a copyWithState of a conditional decide their own case from what the source's condition reads, and each holds what is entered in each of its cases, through reloads
principle: CHOICES-1.4
doenetML: |
    <booleanInput name="b"/>
    <section name="s0"><p name="p"><conditionalContent name="cc"><case condition="$b">true <mathInput name="a"/></case><else>false <mathInput name="a"/></else></conditionalContent></p></section>
    <section name="s1"><p name="p"><conditionalContent copy="$s0.cc" name="cc"/></p></section>
    <section name="s2"><p name="p"><conditionalContent copyWithState="$s0.cc" name="cc"/></p></section>
expect: { shows: "[false] false [] false [] false []" }
steps:
    - { do: typeMath, name: s1.cc.a, value: "5", expect: { shows: "[false] false [] false [5] false []" } }
    - { do: typeMath, name: s2.cc.a, value: "6", expect: { shows: "[false] false [] false [5] false [6]" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] true [] true [] true []" } }
    - { do: typeMath, name: s1.cc.a, value: "7", expect: { shows: "[true] true [] true [7] true []" } }
    - { do: typeMath, name: s2.cc.a, value: "8", expect: { shows: "[true] true [] true [7] true [8]" } }
    - { do: reload, expect: { shows: "[true] true [] true [7] true [8]" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] false [] false [5] false [6]" } }
    - { do: reload, expect: { shows: "[false] false [] false [5] false [6]" } }
```

```yaml case
name: a copy and a copyWithState, made later, of a name in the first case and of an input in it, keep the case they were made from and what is typed in them, whichever case is shown, through reloads
principle: [COPIES-1.2, SAVING-2.1]
doenetML: |
    <mathInput name="n" prefill="1"/>
    <conditionalContent name="cc"><case condition="$n = 1"><p name="p">one: <mathInput name="a"/></p></case><else><p name="p">other: <mathInput name="a"/></p></else></conditionalContent>
    <booleanInput name="b"/>
    <conditionalContent><case condition="$b"><p copy="$cc.p" name="pc"/><p copyWithState="$cc.p" name="pw"/><p name="d"><mathInput copy="$cc.p.a" name="dc"/>|<mathInput copyWithState="$cc.p.a" name="dw"/></p></case></conditionalContent>
expect: { showsOf: [{ name: cc.p, shows: "one: []" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: cc.p, shows: "one: []" }, { name: pc, shows: "one: []" }, { name: pw, shows: "one: []" }, { name: d, shows: "[]|[]" }] } }
    - { do: typeMath, name: pc.a, value: "5", expect: { showsOf: [{ name: pc, shows: "one: [5]" }, { name: pw, shows: "one: []" }] } }
    - { do: typeMath, name: pw.a, value: "6", expect: { showsOf: [{ name: pc, shows: "one: [5]" }, { name: pw, shows: "one: [6]" }] } }
    - { do: typeMath, name: dc, value: "7", expect: { showsOf: [{ name: d, shows: "[7]|[]" }] } }
    - { do: typeMath, name: dw, value: "8", expect: { showsOf: [{ name: cc.p, shows: "one: []" }, { name: pc, shows: "one: [5]" }, { name: pw, shows: "one: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: cc.p, shows: "other: []" }, { name: pc, shows: "one: [5]" }, { name: pw, shows: "one: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: reload, expect: { showsOf: [{ name: cc.p, shows: "other: []" }, { name: pc, shows: "one: [5]" }, { name: pw, shows: "one: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: cc.p, shows: "one: []" }, { name: pc, shows: "one: [5]" }, { name: pw, shows: "one: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: reload, expect: { showsOf: [{ name: cc.p, shows: "one: []" }, { name: pc, shows: "one: [5]" }, { name: pw, shows: "one: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: cc.p, shows: "other: []" }, { name: pc, shows: "one: [5]" }, { name: pw, shows: "one: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: reload, expect: { showsOf: [{ name: cc.p, shows: "other: []" }, { name: pc, shows: "one: [5]" }, { name: pw, shows: "one: [6]" }, { name: d, shows: "[7]|[8]" }] } }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "a copy of a name every case of a conditional writes, itself written in a case of another conditional, is refused, so nothing in it can be typed in"
        fails:
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"pc\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<p copyWithState=\"$cc.p\" name=\"pw\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput copy=\"$cc.p.a\" name=\"dc\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput copyWithState=\"$cc.p.a\" name=\"dw\"/>"'
            - 'after step 1 (setBoolean): pc shows'
            - 'after step 1 (setBoolean): pw shows'
            - 'after step 1 (setBoolean): d shows'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"pc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<p copyWithState=\"$cc.p\" name=\"pw\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<mathInput copy=\"$cc.p.a\" name=\"dc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<mathInput copyWithState=\"$cc.p.a\" name=\"dw\"/>"'
            - 'after step 2 (typeMath): Error: "pc.a" does not resolve: notFound'
```

```yaml case
name: a copy and a copyWithState, made later, of a name in the else and of an input in it, keep the case they were made from and what is typed in them, whichever case is shown, through reloads
principle: [COPIES-1.2, SAVING-2.1]
doenetML: |
    <mathInput name="n" prefill="1"/>
    <conditionalContent name="cc"><case condition="$n = 1"><p name="p">one: <mathInput name="a"/></p></case><else><p name="p">other: <mathInput name="a"/></p></else></conditionalContent>
    <booleanInput name="b"/>
    <conditionalContent><case condition="$b"><p copy="$cc.p" name="pc"/><p copyWithState="$cc.p" name="pw"/><p name="d"><mathInput copy="$cc.p.a" name="dc"/>|<mathInput copyWithState="$cc.p.a" name="dw"/></p></case></conditionalContent>
expect: { showsOf: [{ name: cc.p, shows: "one: []" }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: cc.p, shows: "other: []" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: cc.p, shows: "other: []" }, { name: pc, shows: "other: []" }, { name: pw, shows: "other: []" }, { name: d, shows: "[]|[]" }] } }
    - { do: typeMath, name: pc.a, value: "5", expect: { showsOf: [{ name: pc, shows: "other: [5]" }, { name: pw, shows: "other: []" }] } }
    - { do: typeMath, name: pw.a, value: "6", expect: { showsOf: [{ name: pc, shows: "other: [5]" }, { name: pw, shows: "other: [6]" }] } }
    - { do: typeMath, name: dc, value: "7", expect: { showsOf: [{ name: d, shows: "[7]|[]" }] } }
    - { do: typeMath, name: dw, value: "8", expect: { showsOf: [{ name: cc.p, shows: "other: []" }, { name: pc, shows: "other: [5]" }, { name: pw, shows: "other: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: cc.p, shows: "one: []" }, { name: pc, shows: "other: [5]" }, { name: pw, shows: "other: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: reload, expect: { showsOf: [{ name: cc.p, shows: "one: []" }, { name: pc, shows: "other: [5]" }, { name: pw, shows: "other: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: cc.p, shows: "other: []" }, { name: pc, shows: "other: [5]" }, { name: pw, shows: "other: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: reload, expect: { showsOf: [{ name: cc.p, shows: "other: []" }, { name: pc, shows: "other: [5]" }, { name: pw, shows: "other: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: cc.p, shows: "one: []" }, { name: pc, shows: "other: [5]" }, { name: pw, shows: "other: [6]" }, { name: d, shows: "[7]|[8]" }] } }
    - { do: reload, expect: { showsOf: [{ name: cc.p, shows: "one: []" }, { name: pc, shows: "other: [5]" }, { name: pw, shows: "other: [6]" }, { name: d, shows: "[7]|[8]" }] } }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "a copy of a name every case of a conditional writes, itself written in a case of another conditional, is refused, so nothing in it can be typed in"
        fails:
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"pc\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<p copyWithState=\"$cc.p\" name=\"pw\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput copy=\"$cc.p.a\" name=\"dc\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput copyWithState=\"$cc.p.a\" name=\"dw\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"pc\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<p copyWithState=\"$cc.p\" name=\"pw\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<mathInput copy=\"$cc.p.a\" name=\"dc\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<mathInput copyWithState=\"$cc.p.a\" name=\"dw\"/>"'
            - 'after step 2 (setBoolean): pc shows'
            - 'after step 2 (setBoolean): pw shows'
            - 'after step 2 (setBoolean): d shows'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"pc\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<p copyWithState=\"$cc.p\" name=\"pw\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<mathInput copy=\"$cc.p.a\" name=\"dc\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<mathInput copyWithState=\"$cc.p.a\" name=\"dw\"/>"'
            - 'after step 3 (typeMath): Error: "pc.a" does not resolve: notFound'
```

```yaml case
name: a group made by copy and one by copyWithState from a conditional with an else keep the case they were made from and what is typed in them, through a reload
principle: [COPIES-1.2, SAVING-2.1]
doenetML: |
    <mathInput name="n" prefill="1"/>
    <conditionalContent name="cc"><case condition="$n = 1"><p name="p">one: <mathInput name="a"/></p></case><else><p name="p">other: <mathInput name="a"/></p></else></conditionalContent>
    <group copy="$cc" name="gc"/><group copyWithState="$cc" name="gw"/>
expect: { shows: "[1] one: [] one: [] one: []" }
steps:
    - { do: typeMath, name: gc.a, value: "5", expect: { shows: "[1] one: [] one: [5] one: []" } }
    - { do: typeMath, name: gw.a, value: "6", expect: { shows: "[1] one: [] one: [5] one: [6]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] other: [] one: [5] one: [6]" } }
    - { do: reload, expect: { shows: "[2] other: [] one: [5] one: [6]" } }
```

```yaml case
name: a copy and a copyWithState of a name in a case, in a case switched away and back after the source's changed, keep the case they were made from and what is typed in them, through a reload
principle: [COPIES-1.2, SAVING-1.1]
doenetML: |
    <mathInput name="n" prefill="1"/>
    <conditionalContent name="cc"><case condition="$n = 1"><p name="p">one: <mathInput name="a"/></p></case><else><p name="p">other: <mathInput name="a"/></p></else></conditionalContent>
    <booleanInput name="b" prefill="true"/>
    <conditionalContent name="o"><case condition="$b"><p copy="$cc.p" name="pc"/><p copyWithState="$cc.p" name="pw"/></case><else><p>none</p></else></conditionalContent>
expect: { shows: "[1] one: [] [true] one: [] one: []" }
steps:
    - { do: typeMath, name: o.pc.a, value: "5", expect: { shows: "[1] one: [] [true] one: [5] one: []" } }
    - { do: typeMath, name: o.pw.a, value: "6", expect: { shows: "[1] one: [] [true] one: [5] one: [6]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] other: [] [true] one: [5] one: [6]" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[2] other: [] [false] none" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[2] other: [] [true] one: [5] one: [6]" } }
    - { do: reload, expect: { shows: "[2] other: [] [true] one: [5] one: [6]" } }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "a copy of a name every case of a conditional writes, itself written in a case of another conditional, is refused, so nothing in it can be typed in"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"pc\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<p copyWithState=\"$cc.p\" name=\"pw\"/>"'
            - 'after step 1 (typeMath): Error: "o.pc.a" does not resolve: notFound'
```

```yaml case
name: a copy and a copyWithState, made later, of a name in a case of a conditional's extend keep the case they were made from and what is typed in them, through reloads
principle: [COPIES-1.2, SAVING-2.1]
doenetML: |
    <mathInput name="n" prefill="1"/>
    <conditionalContent name="cc"><case condition="$n = 1"><p name="p">one: <mathInput name="a"/></p></case><else><p name="p">other: <mathInput name="a"/></p></else></conditionalContent>
    <conditionalContent extend="$cc" name="e"/>
    <booleanInput name="b"/>
    <conditionalContent><case condition="$b"><p copy="$e.p" name="pc"/><p copyWithState="$e.p" name="pw"/></case></conditionalContent>
expect: { shows: "[1] one: [] one: [] [false]" }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[1] one: [] one: [] [true] one: [] one: []" } }
    - { do: typeMath, name: pc.a, value: "5", expect: { shows: "[1] one: [] one: [] [true] one: [5] one: []" } }
    - { do: typeMath, name: pw.a, value: "6", expect: { shows: "[1] one: [] one: [] [true] one: [5] one: [6]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] other: [] other: [] [true] one: [5] one: [6]" } }
    - { do: reload, expect: { shows: "[2] other: [] other: [] [true] one: [5] one: [6]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] one: [] one: [] [true] one: [5] one: [6]" } }
    - { do: reload, expect: { shows: "[1] one: [] one: [] [true] one: [5] one: [6]" } }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "a copy of a name every case of a conditional writes, itself written in a case of another conditional, is refused, so nothing in it can be typed in"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$e.p\" name=\"pc\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<p copyWithState=\"$e.p\" name=\"pw\"/>"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<p copy=\"$e.p\" name=\"pc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<p copyWithState=\"$e.p\" name=\"pw\"/>"'
            - 'after step 2 (typeMath): Error: "pc.a" does not resolve: notFound'
```

```yaml case
name: copies of a name in a group in a case, through the group and past it, keep the case they were made from, through a reload
principle: SAVING-2.1
doenetML: |
    <mathInput name="n" prefill="1"/>
    <conditionalContent name="cc"><case condition="$n = 1"><group name="g"><text name="x">one</text></group></case><else><group name="g"><text name="x">other</text></group></else></conditionalContent>
    <p name="p"><text copy="$cc.g.x"/>|<text copy="$cc.x"/></p>
expect: { shows: "[1] one one|one" }
steps:
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] other one|one" } }
    - { do: reload, expect: { shows: "[2] other one|one" } }
```

```yaml case
name: a copy of a name in a conditional nested in another's case keeps both cases, through a reload while the inner one is shown and one while it isn't
principle: SAVING-2.1
doenetML: |
    <mathInput name="n" prefill="1"/><mathInput name="m" prefill="1"/>
    <conditionalContent name="o"><case condition="$n = 1"><conditionalContent name="i"><case condition="$m = 1"><text name="t">one one</text></case><else><text name="t">one other</text></else></conditionalContent></case><else><text name="t">other</text></else></conditionalContent>
    <p name="p"><text copy="$o.t"/></p><booleanInput name="b"/>
    <p name="q"><conditionalContent><case condition="$b"><text copy="$o.t"/></case></conditionalContent></p>
expect: { shows: "[1] [1] one one one one [false]" }
steps:
    - { do: typeMath, name: m, value: "2", expect: { shows: "[1] [2] one other one one [false]" } }
    - { do: reload, expect: { shows: "[1] [2] one other one one [false]" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[1] [2] one other one one [true] one other" } }
    - { do: typeMath, name: m, value: "1", expect: { shows: "[1] [1] one one one one [true] one other" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] [1] other one one [true] one other" } }
    - { do: reload, expect: { shows: "[2] [1] other one one [true] one other" } }
expectedFailures:
    cells:
        ref: "#4598, #3840"
        reason: "a name a nested conditional holds isn't counted for the case holding it, and a copy of it written in a case of another conditional is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0093 at "$o.t"'
            - 'after the load: unexpected error cells-unsupported at "<text copy=\"$o.t\"/>"'
            - 'after step 1 (typeMath): shows'
            - 'after step 1 (typeMath): unexpected error doenet-e0093 at "$o.t"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<text copy=\"$o.t\"/>"'
            - 'after step 2 (reload): shows'
            - 'after step 2 (reload): unexpected error doenet-e0093 at "$o.t"'
            - 'after step 2 (reload): unexpected error cells-unsupported at "<text copy=\"$o.t\"/>"'
            - 'after step 3 (setBoolean): shows'
            - 'after step 3 (setBoolean): unexpected error doenet-e0093 at "$o.t"'
            - 'after step 3 (setBoolean): unexpected error cells-unsupported at "<text copy=\"$o.t\"/>"'
            - 'after step 4 (typeMath): shows'
            - 'after step 4 (typeMath): unexpected error doenet-e0093 at "$o.t"'
            - 'after step 4 (typeMath): unexpected error cells-unsupported at "<text copy=\"$o.t\"/>"'
            - 'after step 5 (typeMath): shows'
            - 'after step 5 (typeMath): unexpected error doenet-e0093 at "$o.t"'
            - 'after step 5 (typeMath): unexpected error cells-unsupported at "<text copy=\"$o.t\"/>"'
            - 'after step 6 (reload): shows'
            - 'after step 6 (reload): unexpected error doenet-e0093 at "$o.t"'
            - 'after step 6 (reload): unexpected error cells-unsupported at "<text copy=\"$o.t\"/>"'
```

```yaml case
name: a text copied by an index that names nothing when it is made stays missing, with an info, once the index names an iteration, through a reload
principle: REFERENCES-1.1
doenetML: |
    <mathInput name="n"/><repeat name="r" for="a b" valueName="v"><text>$v</text></repeat>
    <p name="p1">[<text copy="$r[$n]">!</text>]</p><p name="q">$n</p>
expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: q, shows: "＿" }], diagnostics: &d5 [{ level: info, marks: '<text copy="$r[$n]">!</text>' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: q, shows: "1" }], diagnostics: *d5 } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: q, shows: "1" }], diagnostics: *d5 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing text as nothing"
        fails:
            - 'after the load: p1 shows'
            - 'after step 1 (typeMath): p1 shows'
            - 'after step 2 (reload): p1 shows'
    cells:
        ref: "#3794, #3811"
        reason: "a text copied from an iteration picked by a value is refused"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: no info at "<text copy=\"$r[$n]\">!</text>"'
            - 'after the load: unexpected error cells-unsupported at "<text copy=\"$r[$n]\">!</text>"'
            - 'after step 1 (typeMath): p1 shows'
            - 'after step 1 (typeMath): no info at "<text copy=\"$r[$n]\">!</text>"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<text copy=\"$r[$n]\">!</text>"'
            - 'after step 2 (reload): p1 shows'
            - 'after step 2 (reload): no info at "<text copy=\"$r[$n]\">!</text>"'
            - 'after step 2 (reload): unexpected error cells-unsupported at "<text copy=\"$r[$n]\">!</text>"'
```

```yaml case
name: a point copied from a choice input keeps the choice it was made with, and one made while nothing is chosen stays missing, with an info, through a reload
principle: REFERENCES-1.1
doenetML: |
    <choiceInput name="ci" preselectChoice="1"><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput>
    <choiceInput name="cn"><choice><math>(5,6)</math></choice><choice><math>(7,8)</math></choice></choiceInput>
    <p name="p"><point copy="$ci"/></p><p name="q"><point copy="$cn"/></p><p name="r">$ci.selectedIndex|$cn.selectedIndex</p>
expect: { showsOf: [{ name: p, shows: "(1, 2)" }, { name: q, shows: "＿" }, { name: r, shows: "1|＿" }], diagnostics: &d12 [{ level: info, marks: '<point copy="$cn"/>' }] }
steps:
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: p, shows: "(1, 2)" }, { name: q, shows: "＿" }, { name: r, shows: "2|＿" }], diagnostics: *d12 } }
    - { do: choose, name: cn, index: 2, expect: { showsOf: [{ name: p, shows: "(1, 2)" }, { name: q, shows: "＿" }, { name: r, shows: "2|2" }], diagnostics: *d12 } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(1, 2)" }, { name: q, shows: "＿" }, { name: r, shows: "2|2" }], diagnostics: *d12 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: q shows'
            - 'after step 1 (choose): q shows'
            - 'after step 2 (choose): q shows'
            - 'after step 3 (reload): q shows'
    cells:
        ref: "#4957"
        reason: "a point copied from a choice input is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no info at "<point copy=\"$cn\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<point copy=\"$ci\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<point copy=\"$cn\"/>"'
            - 'after step 1 (choose): p shows'
            - 'after step 1 (choose): q shows'
            - 'after step 1 (choose): no info at "<point copy=\"$cn\"/>"'
            - 'after step 1 (choose): unexpected error cells-unsupported at "<point copy=\"$ci\"/>"'
            - 'after step 1 (choose): unexpected error cells-unsupported at "<point copy=\"$cn\"/>"'
            - 'after step 2 (choose): p shows'
            - 'after step 2 (choose): q shows'
            - 'after step 2 (choose): no info at "<point copy=\"$cn\"/>"'
            - 'after step 2 (choose): unexpected error cells-unsupported at "<point copy=\"$ci\"/>"'
            - 'after step 2 (choose): unexpected error cells-unsupported at "<point copy=\"$cn\"/>"'
            - 'after step 3 (reload): p shows'
            - 'after step 3 (reload): q shows'
            - 'after step 3 (reload): no info at "<point copy=\"$cn\"/>"'
            - 'after step 3 (reload): unexpected error cells-unsupported at "<point copy=\"$ci\"/>"'
            - 'after step 3 (reload): unexpected error cells-unsupported at "<point copy=\"$cn\"/>"'
```

```yaml case
name: a point and a math copied from a choice input whose choices a repeat makes keep the choice they were made with, through a reload
principle: REFERENCES-1.1
doenetML: |
    <choiceInput name="ci" preselectChoice="1"><repeatForSequence length="2" valueName="v"><choice><math>($v,1)</math></choice></repeatForSequence></choiceInput>
    <p name="p"><point copy="$ci"/>|<math copy="$ci"/></p><p name="q">$ci.selectedIndex</p>
expect: { showsOf: [{ name: p, shows: "(1, 1)|(1, 1)" }, { name: q, shows: "1" }] }
steps:
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: p, shows: "(1, 1)|(1, 1)" }, { name: q, shows: "2" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(1, 1)|(1, 1)" }, { name: q, shows: "2" }] } }
expectedFailures:
    js:
        ref: "#5025"
        reason: "the copies follow the choice made"
        fails:
            - 'after step 1 (choose): p shows'
            - 'after step 2 (reload): p shows'
    cells:
        ref: "#3694"
        reason: "a repeat among the choices is refused, and so are the copies of the input, and nothing can be chosen"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"ci\" preselectChoice=\"1\">'
            - 'after the load: unexpected error doenet-e0065 at "<point copy=\"$ci\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<math copy=\"$ci\"/>"'
            - 'after step 1 (choose): Error: "ci" is a <_error>'
```

```yaml case
name: a copy of a group holding a graph of a function and a point draws the function's curve, and a point of its own
doenetML: |
    <p>a</p><group name="g"><graph><function>x</function><point name="A">(1,2)</point></graph></group><group name="c" copy="$g"/><p>$g.A $c.A</p>
expect: { shows: "a [graph: curve, point] [graph: curve, point] (1,2) (1,2)" }
steps:
    - { do: drag, name: c.A, to: [3, 4], expect: { shows: "a [graph: curve, point] [graph: curve, point] (1,2) (3,4)" } }
```

```yaml case
name: a point written from copies of an entry of a sequence picked by the index and of the value in a repeat starts there and is dragged on its own
principle: [COPIES-1.5, INHERITANCE-2.3]
doenetML: |
    <graph><setup><sequence name="s" from="2" to="3"/><sequence name="t" from="4" to="5"/></setup><repeat name="r" for="$s" valueName="v" indexName="i"><point name="P">(<number copy="$t[$i]"/>, <number copy="$v"/>)</point></repeat></graph>
    <p name="p"><list>$t</list>|<list>$s</list></p>
expect: { showsOf: [{ name: p, shows: "4, 5|2, 3" }], renders: { "r[1].P": { coords: [4, 2] }, "r[2].P": { coords: [5, 3] } } }
steps:
    - { do: drag, name: "r[1].P", to: [10, 9], expect: { showsOf: [{ name: p, shows: "4, 5|2, 3" }], renders: { "r[1].P": { coords: [10, 9] }, "r[2].P": { coords: [5, 3] } } } }
    - { do: drag, name: "r[2].P", to: [8, 7], expect: { showsOf: [{ name: p, shows: "4, 5|2, 3" }], renders: { "r[1].P": { coords: [10, 9] }, "r[2].P": { coords: [8, 7] } } } }
```

### COPIES-1.2: a `copyWithState` starts from the source's current reader state, and keeps that snapshot

**Rule.** `<T copyWithState="$x" …/>` is a `copy` that also carries x's state as it is when the
copy is made: everything the reader changed on x (what they typed, dragged or chose, and the
attributes they changed, such as `fixed` or `hide`, or a value written in an iteration), and x's
random choices (COPIES-1.3). A `copyWithState` made after the reader worked on x starts where x
is then; one made at load starts as x was written, and stays there when x changes. Through a
reload it keeps the snapshot it was made with, and what decided its shape (the case of a
`<conditionalContent>` it was made from, the type it was made as); so does one removed and made
again in a session. Inputs in it still take the reader's changes, and references in it stay live
(COPIES-1.4).

A `copyWithState` of a value that is fixed only because it is generated (a repeat's value or
index, a sequence's entry: INHERITANCE-2.3) is not fixed unless `fixed` is written on it: it holds a
value written in place, which takes the reader's changes.

An attribute written on a `copyWithState` decides over the carried state, including the reader's
change to that same attribute (COPIES-1.9). A `copyWithState` of an `<answer>` may add children of
its own (an `<award>`, an input): it is an answer of its own, whose credit is its source's until the
reader submits it. A document loaded from a URI has no reader state, so `copyWithState="doenet:…"`
behaves as `copy`, with a warning at the attribute that says to write `copy`.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi" prefill="1"/><booleanInput name="b"/><conditionalContent condition="$b"><mathInput copyWithState="$mi"/></conditionalContent>` | shows `[1] [false]`. Type `5` in `mi`, then check `b`: `[5] [true] [5]`; the same after a reload |
| `<mathInput name="mi" prefill="1"/><mathInput copyWithState="$mi"/>` | shows `[1] [1]`. Type `5` in `mi`: `[5] [1]` |
| `<graph><point name="P">(1,2)</point></graph><booleanInput name="b"/><conditionalContent condition="$b"><point copyWithState="$P" name="Q"/><p>$Q</p></conditionalContent>` | shows `[graph] [false]`. Drag `P` to (7, 8), then check `b`: `[graph] [true] (7, 8) (7, 8)` |
| `<graph><point name="P">(1,2)</point></graph><booleanInput name="b"/><conditionalContent condition="$b"><point name="Q" copyWithState="$P" x="3"/><p>$Q</p></conditionalContent>` | Drag `P` to (7, 8), then check `b`: `[graph] [true] (3, 8) (3, 8)` |
| `<p name="p">hi</p><booleanInput name="h" bindValueTo="$p.hide"/><booleanInput name="b"/><conditionalContent condition="$b"><p copyWithState="$p" hide="false"/></conditionalContent>` | Check `h`, then `b`: `[true] [true] hi` |
| `<graph><point name="P">(1,2)</point></graph><booleanInput name="f" bindValueTo="$P.fixed"/><booleanInput name="b"/><conditionalContent condition="$b"><point copyWithState="$P" name="Q"/><p>$Q.fixed</p></conditionalContent>` | Check `f`, then `b`: `[graph] [true] [true] (1, 2) true`; the same after a reload |

**Exceptions.** Choices: COPIES-1.3. An input with an edit not entered: SAVING-2.4.

**Why.** This is how an author freezes a reader's work, as a review section that repeats a problem
with the reader's answers.

**Related.** COPIES-1.1, COPIES-1.3, COPIES-1.9, SAVING-2.1, SAVING-2.4, INHERITANCE-1.7.

**Status.** Known violations: #2485 (a source made by a composite inside a case, `$cc.r[2].p`, is
made after a reload from what the reference names then), #3243 (the reader's `fixed`, and a value
written as text in a repeat iteration such as `xMin`, aren't carried), #3803 (the cells core
refuses a change to a `copyWithState` of a generated value).

**Cases.**

```yaml case
name: a copyWithState starts from what the reader did to its source, and keeps it through a reload
doenetML: <mathInput name="mi" prefill="1"/><booleanInput name="b"/><conditionalContent condition="$b"><mathInput copyWithState="$mi"/></conditionalContent>
expect: { shows: "[1] [false]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] [false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[5] [true] [5]" }
    - do: reload
      expect: { shows: "[5] [true] [5]" }
```

```yaml case
name: a copyWithState made at load keeps that snapshot
doenetML: <mathInput name="mi" prefill="1"/><mathInput copyWithState="$mi"/>
expect: { shows: "[1] [1]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] [1]" }
```

```yaml case
name: "a dragged point: a copyWithState made later starts where the reader left it"
doenetML: <graph><point name="P">(1,2)</point></graph><booleanInput name="b"/><conditionalContent condition="$b"><point copyWithState="$P" name="Q"/><p>$Q</p></conditionalContent>
expect: { shows: "[graph] [false]" }
steps:
    - do: drag
      name: P
      to: [7, 8]
      expect: { shows: "[graph] [false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[graph] [true] (7, 8) (7, 8)" }
```

```yaml case
name: an attribute written on a copyWithState decides over the carried state
doenetML: <graph><point name="P">(1,2)</point></graph><booleanInput name="b"/><conditionalContent condition="$b"><point name="Q" copyWithState="$P" x="3"/><p>$Q</p></conditionalContent>
expect: { shows: "[graph] [false]" }
steps:
    - do: drag
      name: P
      to: [7, 8]
      expect: { shows: "[graph] [false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[graph] [true] (3, 8) (3, 8)" }
```

```yaml case
name: the reader's change to an attribute is overridden by the one written on the copyWithState
doenetML: <p name="p">hi</p><booleanInput name="h" bindValueTo="$p.hide"/><booleanInput name="b"/><conditionalContent condition="$b"><p copyWithState="$p" hide="false"/></conditionalContent>
expect: { shows: "hi [false] [false]" }
steps:
    - do: setBoolean
      name: h
      value: true
      expect: { shows: "[true] [false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [true] hi" }
```

```yaml case
name: the reader's change to an attribute is carried
doenetML: <graph><point name="P">(1,2)</point></graph><booleanInput name="f" bindValueTo="$P.fixed"/><booleanInput name="b"/><conditionalContent condition="$b"><point copyWithState="$P" name="Q"/><p>$Q.fixed</p></conditionalContent>
expect: { shows: "[graph] [false] [false]" }
steps:
    - do: setBoolean
      name: f
      value: true
      expect: { shows: "[graph] [true] [false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[graph] [true] [true] (1, 2) true" }
    - do: reload
      expect: { shows: "[graph] [true] [true] (1, 2) true" }
expectedFailures:
    js:
        ref: "#3243"
        reason: "the reader's `fixed` isn't carried: `$Q.fixed` is false"
        fails:
            - "after step 2 (setBoolean): shows"
            - "after step 3 (reload): shows"
```

```yaml case
principle: SAVING-2.1
name: a group copied with state from a conditional keeps the case it was made from, through a reload
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b">m: <mathInput name="a" prefill="1" /></case>
        <else>t: <textInput name="t" prefill="hi" /></else>
    </conditionalContent>
    <group copyWithState="$cc" name="c" />
expect: { shows: "[true] m: [1] m: [1]" }
steps:
    - do: typeMath
      name: c.a
      value: "7"
      expect: { shows: "[true] m: [1] m: [7]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] t: [hi] m: [7]" }
    - do: reload
      expect: { shows: "[false] t: [hi] m: [7]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] m: [1] m: [7]" }
```

```yaml case
name: a group copied with state from a single case keeps what was entered while the case is hidden
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b"><mathInput name="a" prefill="1" /></case>
    </conditionalContent>
    <group copyWithState="$cc" name="c" />
expect: { shows: "[true] [1] [1]" }
steps:
    - do: typeMath
      name: c.a
      value: "5"
      expect: { shows: "[true] [1] [5]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [5]" }
    - do: reload
      expect: { shows: "[false] [5]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [1] [5]" }
```

```yaml case
name: a copyWithState of a repeat made after the reader typed starts from what was typed
doenetML: |
    <booleanInput name="b"/>
    <p><repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat></p>
    <conditionalContent><case condition="$b"><p><repeat copyWithState="$r" name="c"/></p></case></conditionalContent>
expect: { shows: "[false] [], []" }
steps:
    - { do: typeMath, name: "r[2].mi", value: "7", expect: { shows: "[false] [], [7]" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [], [7] [], [7]" } }
    - { do: typeMath, name: "r[2].mi", value: "8", expect: { shows: "[true] [], [8] [], [7]" } }
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, as its iterations would have to start from the source's state, which a linked rebuild links instead of seeding (ADR 0128, Consequences)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$r\" name=\"c\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat copyWithState=\"$r\" name=\"c\"/>"'
            - "after step 2 (setBoolean): shows"
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<repeat copyWithState=\"$r\" name=\"c\"/>"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-banned at "<repeat copyWithState=\"$r\" name=\"c\"/>"'
```

```yaml case
name: a copyWithState of a repeat, with children added, starts from the reader's drags
doenetML: |
    <mathInput name="n" prefill="0" />
    <graph><repeatForSequence from="1" to="2" name="r"><point name="P">(1,1)</point></repeatForSequence></graph>
    <repeatForSequence length="$n" name="outer"><graph><repeatForSequence copyWithState="$r" name="r2"><point name="Q">(5,5)</point></repeatForSequence></graph></repeatForSequence>
expect: { shows: "[0] [graph]" }
steps:
    - do: drag
      name: r[1].P
      to: [3, 4]
      expect: { shows: "[0] [graph]", references: [{ ref: "$r[1].P", value: "(3,4)" }] }
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] [graph] [graph]"
          references:
              - { ref: "$outer[1].r2[1].P", value: "(3,4)" }
              - { ref: "$outer[1].r2[2].P", value: "(1,1)" }
              - { ref: "$outer[1].r2[1].Q", value: "(5,5)" }
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, as its iterations would have to start from the source's state, which a linked rebuild links instead of seeding (ADR 0128, Consequences)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"'
            - "after step 1 (drag): shows"
            - 'after step 1 (drag): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"'
            - "after step 2 (typeMath): shows"
            - "after step 2 (typeMath): $outer[1].r2[1].P is"
            - "after step 2 (typeMath): $outer[1].r2[2].P is"
            - "after step 2 (typeMath): $outer[1].r2[1].Q is"
            - 'after step 2 (typeMath): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"'
```

```yaml case
name: a copyWithState in an iteration starts from the value when the iteration is made
doenetML: |
    <mathInput name="n" prefill="1" />
    <repeatForSequence valueName="v" length="$n" name="r"><graph><point name="P">(<number copyWithState="$n" />, <number copyWithState="$v" />)</point></graph></repeatForSequence>
expect: { shows: "[1] [graph]", references: [{ ref: "$r[1].P", value: "(1,1)" }] }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          shows: "[3] [graph] [graph] [graph]"
          references:
              - { ref: "$r[1].P", value: "(1,1)" }
              - { ref: "$r[3].P", value: "(3,3)" }
    - do: drag
      name: r[3].P
      to: [7, 3]
      expect: { references: [{ ref: "$r[3].P", value: "(7,3)" }] }
    - do: reload
      expect:
          references:
              - { ref: "$r[1].P", value: "(1,1)" }
              - { ref: "$r[3].P", value: "(7,3)" }
```

```yaml case
principle: INHERITANCE-2.3
name: a copyWithState of a repeat's value isn't fixed, and a drag moves it
doenetML: |
    <repeatForSequence name="r" from="3" to="4" valueName="v"><graph><point name="P">(1, <number copyWithState="$v"/>)</point></graph></repeatForSequence>
    <graph><point name="free">(0, 0)</point></graph>
expect: { shows: "[graph] [graph] [graph]", references: [{ ref: "$r[1].P", value: "(1,3)" }] }
steps:
    - do: drag
      name: r[1].P
      to: [5, 8]
      expect: { references: [{ ref: "$r[1].P", value: "(5,8)" }] }
    - do: reload
      expect: { references: [{ ref: "$r[1].P", value: "(5,8)" }] }
    - do: drag
      name: free
      to: [2, 2]
      expect:
          references:
              - { ref: "$r[1].P", value: "(5,8)" }
              - { ref: "$free", value: "(2,2)" }
```

```yaml case
name: a copyWithState of a list made after the reader changed it starts from its values, and one made at load keeps its own, through a reload
doenetML: |
    <list name="ml" type="math">x <math>y</math></list>
    <list name="tl" type="text">a <text>b</text></list>
    <list name="pl" type="point">(1,2) <point>(3,4)</point></list>
    <mathInput name="mi1" bindValueTo="$ml[1]"/><mathInput name="mi2" bindValueTo="$ml[2]"/><textInput name="ti" bindValueTo="$tl[2]"/><mathInput name="mp" bindValueTo="$pl[2]"/>
    <booleanInput name="b"/>
    <conditionalContent condition="$b"><p><list copyWithState="$ml"/> | <list copyWithState="$tl"/> | <list copyWithState="$pl"/></p></conditionalContent>
    <p><list copyWithState="$ml"/></p>
expect: { shows: "x, y a, b (1, 2), (3, 4) [x][y][b][(3, 4)] [false] x, y" }
steps:
    - { do: typeMath, name: mi1, value: "q", expect: { shows: "q, y a, b (1, 2), (3, 4) [q][y][b][(3, 4)] [false] x, y" } }
    - { do: typeMath, name: mi2, value: "r", expect: { shows: "q, r a, b (1, 2), (3, 4) [q][r][b][(3, 4)] [false] x, y" } }
    - { do: typeText, name: ti, value: "z", expect: { shows: "q, r a, z (1, 2), (3, 4) [q][r][z][(3, 4)] [false] x, y" } }
    - { do: typeMath, name: mp, value: "(7,8)", expect: { shows: "q, r a, z (1, 2), (7, 8) [q][r][z][(7, 8)] [false] x, y" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "q, r a, z (1, 2), (7, 8) [q][r][z][(7, 8)] [true] q, r | a, z | (1, 2), (7, 8) x, y" } }
    - { do: reload, expect: { shows: "q, r a, z (1, 2), (7, 8) [q][r][z][(7, 8)] [true] q, r | a, z | (1, 2), (7, 8) x, y" } }
expectedFailures:
    cells:
        ref: "#4439, #4438, #3462"
        reason: "a copyWithState of a list of maths or of texts shows nothing; the one made at load follows a value typed into the sources <math>; the value typed into a piece is lost on reload"
        fails:
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeText): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (setBoolean): shows"
            - "after step 6 (reload): shows"
```

```yaml case
principle: COPIES-2.1
name: a copyWithState of an extend of a list, or of a property, made after the reader changed it starts from its values, through a reload
doenetML: |
    <mathInput name="m" prefill="a"/>
    <list name="l" type="math">$m <math>y</math> z</list>
    <mathInput name="ml2" bindValueTo="$l[2]"/><mathInput name="ml3" bindValueTo="$l[3]"/>
    <list name="e" extend="$l"/>
    <list name="ee" extend="$e"/>
    <graph><point name="P">(1,2)</point><polygon name="poly" vertices="(0,0) (3,0) (0,4)"/></graph>
    <list name="ex" extend="$P.xs"/>
    <list name="ev" extend="$poly.vertices"/>
    <booleanInput name="b"/>
    <conditionalContent name="cc" condition="$b">
      <p><list name="ce" copyWithState="$e"/> | <list copyWithState="$ee"/> | <list copyWithState="$ce"/> | <list copyWithState="$ex"/> | <list copyWithState="$ev"/></p>
    </conditionalContent>
expect: { shows: "[a] a, y, z [y][z] a, y, z a, y, z [graph: point, polygon] 1, 2 (0, 0), (3, 0), (0, 4) [false]" }
steps:
    - { do: typeMath, name: ml2, value: "q", expect: { shows: "[a] a, q, z [q][z] a, q, z a, q, z [graph: point, polygon] 1, 2 (0, 0), (3, 0), (0, 4) [false]" } }
    - { do: typeMath, name: ml3, value: "s", expect: { shows: "[a] a, q, s [q][s] a, q, s a, q, s [graph: point, polygon] 1, 2 (0, 0), (3, 0), (0, 4) [false]" } }
    - { do: drag, name: P, to: [5, 6], expect: { shows: "[a] a, q, s [q][s] a, q, s a, q, s [graph: point, polygon] 5, 6 (0, 0), (3, 0), (0, 4) [false]" } }
    - { do: drag, name: poly, part: 1, to: [1, 1], expect: { shows: "[a] a, q, s [q][s] a, q, s a, q, s [graph: point, polygon] 5, 6 (1, 1), (3, 0), (0, 4) [false]" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[a] a, q, s [q][s] a, q, s a, q, s [graph: point, polygon] 5, 6 (1, 1), (3, 0), (0, 4) [true] a, q, s | a, q, s | a, q, s | 5, 6 | (1, 1), (3, 0), (0, 4)" } }
    - { do: typeMath, name: m, value: "b", expect: { shows: "[b] b, q, s [q][s] b, q, s b, q, s [graph: point, polygon] 5, 6 (1, 1), (3, 0), (0, 4) [true] b, q, s | b, q, s | b, q, s | 5, 6 | (1, 1), (3, 0), (0, 4)" } }
    - { do: drag, name: P, to: [7, 8], expect: { shows: "[b] b, q, s [q][s] b, q, s b, q, s [graph: point, polygon] 7, 8 (1, 1), (3, 0), (0, 4) [true] b, q, s | b, q, s | b, q, s | 5, 6 | (1, 1), (3, 0), (0, 4)" } }
    - { do: drag, name: poly, part: 2, to: [2, 2], expect: { shows: "[b] b, q, s [q][s] b, q, s b, q, s [graph: point, polygon] 7, 8 (1, 1), (2, 2), (0, 4) [true] b, q, s | b, q, s | b, q, s | 5, 6 | (1, 1), (3, 0), (0, 4)" } }
    - { do: reload, expect: { shows: "[b] b, q, s [q][s] b, q, s b, q, s [graph: point, polygon] 7, 8 (1, 1), (2, 2), (0, 4) [true] b, q, s | b, q, s | b, q, s | 5, 6 | (1, 1), (3, 0), (0, 4)" } }
expectedFailures:
    cells:
        ref: "#4439, #3462, #4467"
        reason: "a copyWithState of an extend of a polygon's vertices follows a later drag, and the lists made after the change show nothing"
        fails:
            - "after step 5 (setBoolean): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (drag): shows"
            - "after step 8 (drag): shows"
            - "after step 9 (reload): shows"
```

```yaml case
principle: LISTS-1.5
name: a copyWithState of a list entry keeps the hide it was made with, whether its source's hide follows a value or is changed by the reader, through a reload
doenetML: |
    <booleanInput name="b"/><booleanInput name="a" prefill="true"/>
    <booleanInput name="bP" bindValueTo="$P2.hide"/><booleanInput name="bM" bindValueTo="$m2.hide"/><booleanInput name="bN" bindValueTo="$n2.hide"/>
    <graph><list name="pl" type="point"><point hide="$b">(1,2)</point><point name="P2">(3,4)</point><point hide="$a">(5,6)</point></list></graph>
    <p><list name="ml" type="math"><math hide="$b">x</math><math name="m2">y</math><math hide="$a">z</math></list></p>
    <section name="s"><number hide="$b">1</number><number name="n2">2</number><number hide="$a">3</number></section>
    <collect name="c" from="$s" componentType="number"/>
    <graph><point copyWithState="$pl[1]" name="p1"/><point copyWithState="$pl[2]" name="p2"/><point copyWithState="$pl[3]" name="p3"/></graph>
    <p><math copyWithState="$ml[1]" name="m1c"/><math copyWithState="$ml[2]" name="m2c"/><math copyWithState="$ml[3]" name="m3c"/></p>
    <p><number copyWithState="$c[1]" name="c1"/><number copyWithState="$c[2]" name="c2"/><number copyWithState="$c[3]" name="c3"/></p>
expect:
    shows: "[false] [true] [false] [false] [false] [graph: point, point] x, y 1 2 1, 2 [graph: point, point] x y 1 2"
    references: &made
        - { ref: $p1.hide, value: false }
        - { ref: $p2.hide, value: false }
        - { ref: $p3.hide, value: true }
        - { ref: $m1c.hide, value: false }
        - { ref: $m2c.hide, value: false }
        - { ref: $m3c.hide, value: true }
        - { ref: $c1.hide, value: false }
        - { ref: $c2.hide, value: false }
        - { ref: $c3.hide, value: true }
steps:
    - { do: setBoolean, name: b, value: true, expect: { references: *made } }
    - { do: setBoolean, name: bP, value: true, expect: { references: *made } }
    - { do: setBoolean, name: bM, value: true, expect: { references: *made } }
    - { do: setBoolean, name: bN, value: true, expect: { references: *made } }
    - { do: setBoolean, name: a, value: false, expect: { shows: "[true] [false] [true] [true] [true] [graph: point] z 3 3 [graph: point, point] x y 1 2", references: *made } }
    - { do: reload, expect: { shows: "[true] [false] [true] [true] [true] [graph: point] z 3 3 [graph: point, point] x y 1 2", references: *made } }
    - { do: setBoolean, name: b, value: false, expect: { references: *made } }
    - { do: setBoolean, name: bP, value: false, expect: { references: *made } }
    - { do: setBoolean, name: bM, value: false, expect: { references: *made } }
    - { do: setBoolean, name: bN, value: false, expect: { references: *made } }
    - { do: setBoolean, name: a, value: true, expect: { shows: "[false] [true] [false] [false] [false] [graph: point, point] x, y 1 2 1, 2 [graph: point, point] x y 1 2", references: *made } }
expectedFailures:
    cells:
        ref: "#4444, #4498"
        reason: "a math made with state from a list entry has no hide (#4444), a point made with state follows its source's hide, read as a number (#4498), and a number made with state from a collect's entry has no hide and follows its source's"
        fails:
            - 'after the load: $m1c.hide is'
            - 'after the load: $m2c.hide is'
            - 'after the load: $m3c.hide is'
            - 'after the load: $c1.hide is'
            - 'after the load: $c2.hide is'
            - 'after the load: $c3.hide is'
            - 'after step 1 (setBoolean): $p1.hide is'
            - 'after step 1 (setBoolean): $m1c.hide is'
            - 'after step 1 (setBoolean): $m2c.hide is'
            - 'after step 1 (setBoolean): $m3c.hide is'
            - 'after step 1 (setBoolean): $c1.hide is'
            - 'after step 1 (setBoolean): $c2.hide is'
            - 'after step 1 (setBoolean): $c3.hide is'
            - 'after step 2 (setBoolean): $p1.hide is'
            - 'after step 2 (setBoolean): $p2.hide is'
            - 'after step 2 (setBoolean): $m1c.hide is'
            - 'after step 2 (setBoolean): $m2c.hide is'
            - 'after step 2 (setBoolean): $m3c.hide is'
            - 'after step 2 (setBoolean): $c1.hide is'
            - 'after step 2 (setBoolean): $c2.hide is'
            - 'after step 2 (setBoolean): $c3.hide is'
            - 'after step 3 (setBoolean): $p1.hide is'
            - 'after step 3 (setBoolean): $p2.hide is'
            - 'after step 3 (setBoolean): $m1c.hide is'
            - 'after step 3 (setBoolean): $m2c.hide is'
            - 'after step 3 (setBoolean): $m3c.hide is'
            - 'after step 3 (setBoolean): $c1.hide is'
            - 'after step 3 (setBoolean): $c2.hide is'
            - 'after step 3 (setBoolean): $c3.hide is'
            - 'after step 4 (setBoolean): $p1.hide is'
            - 'after step 4 (setBoolean): $p2.hide is'
            - 'after step 4 (setBoolean): $m1c.hide is'
            - 'after step 4 (setBoolean): $m2c.hide is'
            - 'after step 4 (setBoolean): $m3c.hide is'
            - 'after step 4 (setBoolean): $c1.hide is'
            - 'after step 4 (setBoolean): $c2.hide is'
            - 'after step 4 (setBoolean): $c3.hide is'
            - 'after step 5 (setBoolean): shows'
            - 'after step 5 (setBoolean): $p1.hide is'
            - 'after step 5 (setBoolean): $p2.hide is'
            - 'after step 5 (setBoolean): $p3.hide is'
            - 'after step 5 (setBoolean): $m1c.hide is'
            - 'after step 5 (setBoolean): $m2c.hide is'
            - 'after step 5 (setBoolean): $m3c.hide is'
            - 'after step 5 (setBoolean): $c1.hide is'
            - 'after step 5 (setBoolean): $c2.hide is'
            - 'after step 5 (setBoolean): $c3.hide is'
            - 'after step 6 (reload): shows'
            - 'after step 6 (reload): $p1.hide is'
            - 'after step 6 (reload): $p2.hide is'
            - 'after step 6 (reload): $p3.hide is'
            - 'after step 6 (reload): $m1c.hide is'
            - 'after step 6 (reload): $m2c.hide is'
            - 'after step 6 (reload): $m3c.hide is'
            - 'after step 6 (reload): $c1.hide is'
            - 'after step 6 (reload): $c2.hide is'
            - 'after step 6 (reload): $c3.hide is'
            - 'after step 7 (setBoolean): $p2.hide is'
            - 'after step 7 (setBoolean): $p3.hide is'
            - 'after step 7 (setBoolean): $m1c.hide is'
            - 'after step 7 (setBoolean): $m2c.hide is'
            - 'after step 7 (setBoolean): $m3c.hide is'
            - 'after step 7 (setBoolean): $c1.hide is'
            - 'after step 7 (setBoolean): $c2.hide is'
            - 'after step 7 (setBoolean): $c3.hide is'
            - 'after step 8 (setBoolean): $p3.hide is'
            - 'after step 8 (setBoolean): $m1c.hide is'
            - 'after step 8 (setBoolean): $m2c.hide is'
            - 'after step 8 (setBoolean): $m3c.hide is'
            - 'after step 8 (setBoolean): $c1.hide is'
            - 'after step 8 (setBoolean): $c2.hide is'
            - 'after step 8 (setBoolean): $c3.hide is'
            - 'after step 9 (setBoolean): $p3.hide is'
            - 'after step 9 (setBoolean): $m1c.hide is'
            - 'after step 9 (setBoolean): $m2c.hide is'
            - 'after step 9 (setBoolean): $m3c.hide is'
            - 'after step 9 (setBoolean): $c1.hide is'
            - 'after step 9 (setBoolean): $c2.hide is'
            - 'after step 9 (setBoolean): $c3.hide is'
            - 'after step 10 (setBoolean): $p3.hide is'
            - 'after step 10 (setBoolean): $m1c.hide is'
            - 'after step 10 (setBoolean): $m2c.hide is'
            - 'after step 10 (setBoolean): $m3c.hide is'
            - 'after step 10 (setBoolean): $c1.hide is'
            - 'after step 10 (setBoolean): $c2.hide is'
            - 'after step 10 (setBoolean): $c3.hide is'
            - 'after step 11 (setBoolean): $m1c.hide is'
            - 'after step 11 (setBoolean): $m2c.hide is'
            - 'after step 11 (setBoolean): $m3c.hide is'
            - 'after step 11 (setBoolean): $c1.hide is'
            - 'after step 11 (setBoolean): $c2.hide is'
            - 'after step 11 (setBoolean): $c3.hide is'
```

```yaml case
name: a copyWithState of a repeat carries the reader's changes to a hide, a graph's bound and a dragged anchor in an iteration
doenetML: |
    <div><repeat name="r" for="1 2" valueName="v"><text name="t" hide="false">$v</text><graph name="g" xMin="-3"><number name="n" anchor="(1,2)">$v</number></graph></repeat></div>
    <booleanInput name="b" bindValueTo="$r[1].t.hide"/><updateValue name="u" target="$r[1].g.xMin" newValue="-9" type="number"/><booleanInput name="show"/>
    <conditionalContent condition="$show" name="cc"><repeat copyWithState="$r" name="rc"/></conditionalContent>
expect: { renders: { "$r[1].g": { xMin: -3 } } }
steps:
    - { do: setBoolean, name: b, value: true, expect: {} }
    - { do: click, name: u, expect: { renders: { "$r[1].g": { xMin: -9 } } } }
    - { do: drag, name: "r[1].n", to: [7, 8], expect: { renders: { "$r[1].n": { anchor: [7, 8] } } } }
    - { do: setBoolean, name: show, value: true, expect: { renders: { "$cc.rc[1].g": { xMin: -9 }, "$cc.rc[1].n": { anchor: [7, 8] }, "$cc.rc[2].n": { anchor: [1, 2] } }, references: [{ ref: "$cc.rc[1].t.hide", value: true }, { ref: "$cc.rc[2].t.hide", value: false }] } }
expectedFailures:
    js:
        ref: "#3243"
        reason: "the graph's bound starts again as written"
        fails:
            - "after step 4 (setBoolean): renders $cc.rc[1].g: xMin"
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, as its iterations would have to start from the source's state, which a linked rebuild links instead of seeding (ADR 0128, Consequences)"
        fails:
            - 'after step 4 (setBoolean): renders $cc.rc[1].g: it does not resolve (notFound)'
            - 'after step 4 (setBoolean): renders $cc.rc[1].n: it does not resolve (notFound)'
            - 'after step 4 (setBoolean): renders $cc.rc[2].n: it does not resolve (notFound)'
            - 'after step 4 (setBoolean): $cc.rc[1].t.hide is'
            - 'after step 4 (setBoolean): $cc.rc[2].t.hide is'
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$r\" name=\"rc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat copyWithState=\"$r\" name=\"rc\"/>"'
            - 'after step 2 (click): unexpected error cells-banned at "<repeat copyWithState=\"$r\" name=\"rc\"/>"'
            - 'after step 3 (drag): unexpected error cells-banned at "<repeat copyWithState=\"$r\" name=\"rc\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-banned at "<repeat copyWithState=\"$r\" name=\"rc\"/>"'
```

```yaml case
name: a copyWithState of a repeat of vectors and rays starts from the ends they were dragged to
doenetML: |
    <booleanInput name="b"/>
    <graph><repeat name="r" for="1 2" valueName="t"><vector name="v"/><ray name="w" endpoint="(1,2)" through="(3,5)"/></repeat></graph>
    <graph><point name="E" extend="$r[1].w.endpoint"/><point name="T" extend="$r[1].w.through"/></graph>
    <conditionalContent name="cc" condition="$b"><graph><repeat name="r2" copyWithState="$r"/></graph></conditionalContent>
expect: { shows: "[false] [graph] [graph]" }
steps:
    - do: drag
      name: r[1].v
      to: [6, 7]
      expect: { shows: "[false] [graph] [graph]" }
    - do: drag
      name: r[1].v
      part: tail
      to: [3, 3]
      expect: { shows: "[false] [graph] [graph]" }
    - do: drag
      name: E
      to: [-1, -1]
      expect: { shows: "[false] [graph] [graph]" }
    - do: drag
      name: T
      to: [4, 0]
      expect: { shows: "[false] [graph] [graph]", references: [{ ref: "$r[1].w.endpoint", value: "(-1,-1)" }] }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] [graph] [graph] [graph]"
          references:
              - { ref: "$cc.r2[1].v.tail", value: "(3,3)" }
              - { ref: "$cc.r2[1].v.head", value: "(6,7)" }
              - { ref: "$cc.r2[1].w.endpoint", value: "(-1,-1)" }
              - { ref: "$cc.r2[1].w.through", value: "(4,0)" }
              - { ref: "$cc.r2[2].v.head", value: "(1,0)" }
              - { ref: "$cc.r2[2].w.through", value: "(3,5)" }
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, as its iterations would have to start from the source's state, which a linked rebuild links instead of seeding (ADR 0128, Consequences)"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\"/>"'
            - 'after step 1 (drag): shows'
            - 'after step 1 (drag): unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\"/>"'
            - 'after step 2 (drag): shows'
            - 'after step 2 (drag): unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\"/>"'
            - 'after step 3 (drag): shows'
            - 'after step 3 (drag): unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\"/>"'
            - 'after step 4 (drag): shows'
            - 'after step 4 (drag): unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\"/>"'
            - 'after step 5 (setBoolean): shows'
            - 'after step 5 (setBoolean): $cc.r2[1].v.tail is'
            - 'after step 5 (setBoolean): $cc.r2[1].v.head is'
            - 'after step 5 (setBoolean): $cc.r2[1].w.endpoint is'
            - 'after step 5 (setBoolean): $cc.r2[1].w.through is'
            - 'after step 5 (setBoolean): $cc.r2[2].v.head is'
            - 'after step 5 (setBoolean): $cc.r2[2].w.through is'
            - 'after step 5 (setBoolean): unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\"/>"'
```

```yaml case
name: a copyWithState of a copyWithState, or of an extend, of an input starts where the reader left the source, through a reload
principle: COPIES-2.1
doenetML: |
    <mathInput name="mi" prefill="1"/><mathInput name="e" extend="$mi"/><booleanInput name="show"/>
    <conditionalContent condition="$show"><setup><mathInput name="w" copyWithState="$mi"/><mathInput name="ww" copyWithState="$w"/><mathInput name="cww" copy="$ww"/><mathInput name="ew" copyWithState="$e"/></setup><p>$w $ww $cww $ew</p></conditionalContent>
expect: { shows: "[1] [1] [false]" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "[5] [5] [false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[5] [5] [true] 5 5 1 5" } }
    - { do: reload, expect: { shows: "[5] [5] [true] 5 5 1 5" } }
expectedFailures:
    cells:
        ref: "#4433"
        reason: "a copyWithState of a copyWithState, or of an extend, of an input starts at the source's prefill"
        fails:
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (reload): shows'
```

```yaml case
name: a copyWithState of an input as a math, or of a paragraph holding one, keeps what it was made with, and one whose fixed is a reference follows it, through a reload
doenetML: |
    <mathInput name="mi" prefill="1"/><booleanInput name="bi"/>
    <p name="p"><math copyWithState="$mi"/></p>
    <math name="m" fixed="$bi">x</math> <math copyWithState="$m" name="cm"/>
    <p name="q"><mathInput name="i" prefill="2"/></p><p copyWithState="$q" name="cq"/>
    <mathInput name="o" prefill="7"/><p><math copyWithState="$o"/></p>
expect: { shows: "[1] [false] 1 x x [2] [2] [7] 7", references: [{ ref: $cm.fixed, value: false }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "[5] [false] 1 x x [2] [2] [7] 7" } }
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[5] [true] 1 x x [2] [2] [7] 7", references: [{ ref: $cm.fixed, value: true }] } }
    - { do: typeMath, name: q.i, value: "9", expect: { shows: "[5] [true] 1 x x [9] [2] [7] 7" } }
    - { do: reload, expect: { shows: "[5] [true] 1 x x [9] [2] [7] 7", references: [{ ref: $cm.fixed, value: true }] } }
```

```yaml case
name: a copyWithState in a case switched away and back keeps the value it was made with, whether or not a reload came between
doenetML: |
    <booleanInput name="b" prefill="true"/><mathInput name="mi" prefill="1"/>
    <conditionalContent name="cc"><case condition="$b"><math copyWithState="$mi" name="c"/></case><else><text>none</text></else></conditionalContent>
expect: { shows: "[true] [1] 1" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "[true] [5] 1" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [5] none" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [5] 1" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [5] none" } }
    - { do: reload, expect: { shows: "[false] [5] none" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [5] 1" } }
```

```yaml case
name: a group copied with state from a conditional shown or not shown at load keeps what it was made with, or nothing, as each is hidden and shown, through reloads
principle: SAVING-2.1
doenetML: |
    <booleanInput name="b" prefill="true"/><conditionalContent name="cc" condition="$b"><mathInput name="a" prefill="1"/></conditionalContent>
    <p name="p">c:<group copyWithState="$cc" name="c"/></p>
    <booleanInput name="b2"/><conditionalContent name="cc2" condition="$b2"><mathInput name="a" prefill="2"/></conditionalContent>
    <p name="p2">d:<group copyWithState="$cc2" name="c2"/></p>
expect: { shows: "[true] [1] c:[1] [false] d:" }
steps:
    - { do: typeMath, name: cc.a, value: "5", expect: { shows: "[true] [5] c:[1] [false] d:" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] c:[1] [false] d:" } }
    - { do: setBoolean, name: b2, value: true, expect: { shows: "[false] c:[1] [true] [2] d:" } }
    - { do: reload, expect: { shows: "[false] c:[1] [true] [2] d:" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [5] c:[1] [true] [2] d:" } }
    - { do: reload, expect: { shows: "[true] [5] c:[1] [true] [2] d:" } }
```

```yaml case
name: a group copied with state from a conditional's first case keeps that case and what was typed in it, not what its source got later, through a reload in each case
principle: SAVING-2.1
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <conditionalContent name="cc"><case condition="$b"><mathInput name="a" prefill="1"/></case><else><textInput name="t" prefill="hi"/></else></conditionalContent>
    <group copyWithState="$cc" name="c"/>
expect: { shows: "[true] [1] [1]" }
steps:
    - { do: typeMath, name: c.a, value: "7", expect: { shows: "[true] [1] [7]" } }
    - { do: typeMath, name: cc.a, value: "5", expect: { shows: "[true] [5] [7]" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [hi] [7]" } }
    - { do: reload, expect: { shows: "[false] [hi] [7]" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [5] [7]" } }
    - { do: reload, expect: { shows: "[true] [5] [7]" } }
```

```yaml case
name: a point copied with state from a math keeps the value it was made from as the math changes, its case is switched away and back, and through a reload
principle: [COPIES-2.2, SAVING-2.1]
doenetML: |
    <math name="m">(1,2)</math><updateValue name="u" target="$m" newValue="(3,4)"/><updateValue name="v" target="$m" newValue="(5,6)"/><booleanInput name="b"/>
    <p name="q">$m</p><p name="p"><conditionalContent><case condition="$b"><point copyWithState="$m"/></case><else>none</else></conditionalContent></p>
expect: { showsOf: [{ name: q, shows: "(1, 2)" }, { name: p, shows: "none" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: q, shows: "(3, 4)" }, { name: p, shows: "none" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "(3, 4)" }, { name: p, shows: "(3, 4)" }] } }
    - { do: click, name: v, expect: { showsOf: [{ name: q, shows: "(5, 6)" }, { name: p, shows: "(3, 4)" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: q, shows: "(5, 6)" }, { name: p, shows: "none" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "(5, 6)" }, { name: p, shows: "(3, 4)" }] } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "(5, 6)" }, { name: p, shows: "(3, 4)" }] } }
expectedFailures:
    cells:
        ref: "#4957"
        reason: "a point copied from a math written as a tuple is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-unsupported at "<point copyWithState=\"$m\"/>"'
            - 'after step 1 (click): p shows'
            - 'after step 1 (click): unexpected error cells-unsupported at "<point copyWithState=\"$m\"/>"'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<point copyWithState=\"$m\"/>"'
            - 'after step 3 (click): p shows'
            - 'after step 3 (click): unexpected error cells-unsupported at "<point copyWithState=\"$m\"/>"'
            - 'after step 4 (setBoolean): p shows'
            - 'after step 4 (setBoolean): unexpected error cells-unsupported at "<point copyWithState=\"$m\"/>"'
            - 'after step 5 (setBoolean): p shows'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported at "<point copyWithState=\"$m\"/>"'
            - 'after step 6 (reload): p shows'
            - 'after step 6 (reload): unexpected error cells-unsupported at "<point copyWithState=\"$m\"/>"'
```

```yaml case
name: a point copied with state from what a conditional shows keeps the math it was made from as the case changes, through a reload
principle: [COPIES-2.2, SAVING-2.1]
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <conditionalContent name="cc"><case condition="$b"><math>(5,6)</math></case><else><math>(7,8)</math></else></conditionalContent>
    <p name="p"><point copyWithState="$cc"/></p>
expect: { shows: "[true] (5, 6) (5, 6)" }
steps:
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] (7, 8) (5, 6)" } }
    - { do: reload, expect: { shows: "[false] (7, 8) (5, 6)" } }
expectedFailures:
    cells:
        ref: "#4957"
        reason: "a point copied from a conditional is missing, with an info, though the case shown holds a tuple"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected info doenet-i0053 at "$cc"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 1 (setBoolean): unexpected info doenet-i0053 at "$cc"'
            - 'after step 2 (reload): shows'
            - 'after step 2 (reload): unexpected info doenet-i0053 at "$cc"'
```

```yaml case
name: a group copied with state from a conditional, in a case switched away and back after the conditional's case changed, keeps the case it was made from and what was typed in it
principle: SAVING-1.1
doenetML: |
    <booleanInput name="c" prefill="true"/><booleanInput name="o" prefill="true"/>
    <conditionalContent name="cc"><case condition="$c"><mathInput name="a" prefill="1"/></case><else><textInput name="t" prefill="hi"/></else></conditionalContent>
    <p name="q"><conditionalContent name="outer"><case condition="$o"><group copyWithState="$cc" name="g"/></case><else>no group</else></conditionalContent></p>
expect: { shows: "[true] [true] [1] [1]" }
steps:
    - { do: typeMath, name: outer.g.a, value: "7", expect: { shows: "[true] [true] [1] [7]" } }
    - { do: setBoolean, name: c, value: false, expect: { shows: "[false] [true] [hi] [7]" } }
    - { do: setBoolean, name: o, value: false, expect: { shows: "[false] [false] [hi] no group" } }
    - { do: setBoolean, name: o, value: true, expect: { shows: "[false] [true] [hi] [7]" } }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "a group copied from a conditional, itself written in a case of another, is refused, so nothing in it can be typed in"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-unsupported at "<group copyWithState=\"$cc\" name=\"g\"/>"'
            - 'after step 1 (typeMath): Error: "outer.g.a" does not resolve: notFound'
```

```yaml case
name: a copyWithState of a point written with or without coordinates, or of a text, made at load keeps them through a reload, though its source was dragged or typed into
doenetML: |
    <graph><point name="P">(1,2)</point><point copyWithState="$P" name="Q"/><point name="A"/><point copyWithState="$A" name="B"/></graph>
    <text name="t">hi</text> <textInput bindValueTo="$t" name="ti"/> <text copyWithState="$t" name="t2"/>
expect: { shows: "[graph] hi [hi] hi" }
steps:
    - { do: drag, name: P, to: [3, 4], expect: { renders: { P: { coords: [3, 4] }, Q: { coords: [1, 2] } } } }
    - { do: drag, name: A, to: [5, 6], expect: { renders: { A: { coords: [5, 6] }, B: { coords: [0, 0] } } } }
    - { do: typeText, name: ti, value: yo, expect: { shows: "[graph] yo [yo] hi" } }
    - { do: reload, expect: { shows: "[graph] yo [yo] hi", renders: { P: { coords: [3, 4] }, Q: { coords: [1, 2] }, A: { coords: [5, 6] }, B: { coords: [0, 0] } } } }
```

```yaml case
name: a copyWithState made at load of a text whose hide is written false, or of a paragraph holding one, stays shown through a reload, though the reader hid its source
doenetML: |
    <p name="s"><text name="t" hide="false">a</text>|</p><p name="c"><text copyWithState="$t"/>|</p>
    <p name="p"><text name="i" hide="false">b</text>|</p><p copyWithState="$p" name="cp"/>
    <booleanInput name="b1" bindValueTo="$t.hide"/><booleanInput name="b2" bindValueTo="$p.i.hide"/>
expect: { shows: "a| a| b| b| [false] [false]" }
steps:
    - { do: setBoolean, name: b1, value: true, expect: { shows: "| a| b| b| [true] [false]" } }
    - { do: setBoolean, name: b2, value: true, expect: { shows: "| a| | b| [true] [true]" } }
    - { do: reload, expect: { shows: "| a| | b| [true] [true]" } }
expectedFailures:
    cells:
        ref: "#4958"
        reason: "a copyWithState made at the load follows its source's hide"
        fails:
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (reload): shows'
```

```yaml case
name: where the reader dragged an entry of a sort copied with state as texts is kept, as a repeat before it grows, through a reload
doenetML: |
    <number name="n">1</number><updateValue name="u" target="$n" newValue="4"><label>more</label></updateValue>
    <repeatForSequence length="$n"><math>1</math><math>2</math></repeatForSequence>
    <graph><sort name="s" type="number">3 1 2</sort></graph>
    <graph><sort copyWithState="$s" type="text" name="c"/></graph>
expect: { shows: "1 more 1 2 [graph: number, number, number] [graph: text, text, text]", references: [{ ref: "$c[1]", value: "1" }] }
steps:
    - { do: drag, name: "c[1]", to: [5, 7], expect: { shows: "1 more 1 2 [graph: number, number, number] [graph: text, text, text]", references: [{ ref: "$c[1].anchor", value: "(5,7)" }] } }
    - { do: click, name: u, expect: &m { shows: "4 more 1 2, 1 2, 1 2, 1 2 [graph: number, number, number] [graph: text, text, text]", references: [{ ref: "$c[1]", value: "1" }, { ref: "$c[2]", value: "2" }, { ref: "$c[3]", value: "3" }, { ref: "$c[1].anchor", value: "(5,7)" }, { ref: "$c[2].anchor", value: "(0,0)" }, { ref: "$c[3].anchor", value: "(0,0)" }] } }
    - { do: reload, expect: *m }
expectedFailures:
    cells:
        ref: "#4378"
        reason: "a property after an index into a list is refused, so an entry's anchor can't be read"
        fails:
            - 'after step 1 (drag): $c[1].anchor is'
            - 'after step 2 (click): $c[1].anchor is'
            - 'after step 2 (click): $c[2].anchor is'
            - 'after step 2 (click): $c[3].anchor is'
            - 'after step 3 (reload): $c[1].anchor is'
            - 'after step 3 (reload): $c[2].anchor is'
            - 'after step 3 (reload): $c[3].anchor is'
```

```yaml case
name: a copyWithState of a group, made in a second graph after its two points are dragged, holds them where they were left, and stays there as they are dragged on, through a reload
doenetML: |
    <graph><group name="gr"><point name="P"/><point name="Q"/></group></graph><p name="s1">$gr.P $gr.Q</p>
    <graph><conditionalContent name="cc" condition="$show"><group name="c" copyWithState="$gr"/></conditionalContent></graph><booleanInput name="show"/>
expect: { shows: "[graph: point, point] (0,0) (0,0) [graph:] [false]" }
steps:
    - { do: drag, name: "gr.P", to: [-1, 7], expect: { shows: "[graph: point, point] (-1,7) (0,0) [graph:] [false]" } }
    - { do: drag, name: "gr.Q", to: [5, 3], expect: { shows: "[graph: point, point] (-1,7) (5,3) [graph:] [false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[graph: point, point] (-1,7) (5,3) [graph: point, point] [true]", renders: { "cc.c.P": { coords: [-1, 7] }, "cc.c.Q": { coords: [5, 3] } } } }
    - { do: drag, name: "gr.P", to: [2, -9], expect: { shows: "[graph: point, point] (2,-9) (5,3) [graph: point, point] [true]", renders: { "cc.c.P": { coords: [-1, 7] }, "cc.c.Q": { coords: [5, 3] } } } }
    - { do: drag, name: "gr.Q", to: [1, 8], expect: { shows: "[graph: point, point] (2,-9) (1,8) [graph: point, point] [true]", renders: { "cc.c.P": { coords: [-1, 7] }, "cc.c.Q": { coords: [5, 3] } } } }
    - { do: reload, expect: { shows: "[graph: point, point] (2,-9) (1,8) [graph: point, point] [true]", renders: { "cc.c.P": { coords: [-1, 7] }, "cc.c.Q": { coords: [5, 3] } } } }
```

```yaml case
name: a copyWithState of a repeat, and of a repeatForSequence of groups, made after extends of their points are dragged, holds them where they were left, and stays there as they are dragged on
principle: [INHERITANCE-2.3, REFERENCES-1.4]
doenetML: |
    <graph><setup><sequence name="s" length="2"/></setup><repeat name="r" for="$s" valueName="i"><point name="A">(1, <number copyWithState="$i"/>)</point></repeat><setup><point name="P" extend="$r[1]"/><point name="Q" extend="$r[2]"/></setup></graph><p name="s1">$P $Q</p>
    <graph><conditionalContent name="cc" condition="$show"><repeat name="c" copyWithState="$r"/></conditionalContent></graph>
    <graph><repeatForSequence name="r2" length="2" valueName="i"><group name="g"><point name="A">(1, <number copy="$i"/>)</point></group></repeatForSequence><setup><point name="P2" extend="$r2[1].g.A"/><point name="Q2" extend="$r2[2].g.A"/></setup></graph><p name="s2">$P2 $Q2</p>
    <graph><conditionalContent name="cc2" condition="$show"><repeatForSequence name="c" copyWithState="$r2"/></conditionalContent></graph><booleanInput name="show"/>
expect: { shows: "[graph: point, point] (1,1) (1,2) [graph:] [graph: point, point] (1,1) (1,2) [graph:] [false]" }
steps:
    - { do: drag, name: "P", to: [-1, 7], expect: { shows: "[graph: point, point] (-1,7) (1,2) [graph:] [graph: point, point] (1,1) (1,2) [graph:] [false]" } }
    - { do: drag, name: "Q", to: [5, 3], expect: { shows: "[graph: point, point] (-1,7) (5,3) [graph:] [graph: point, point] (1,1) (1,2) [graph:] [false]" } }
    - { do: drag, name: "P2", to: [-1, 7], expect: { shows: "[graph: point, point] (-1,7) (5,3) [graph:] [graph: point, point] (-1,7) (1,2) [graph:] [false]" } }
    - { do: drag, name: "Q2", to: [5, 3], expect: { shows: "[graph: point, point] (-1,7) (5,3) [graph:] [graph: point, point] (-1,7) (5,3) [graph:] [false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[graph: point, point] (-1,7) (5,3) [graph: point, point] [graph: point, point] (-1,7) (5,3) [graph: point, point] [true]", renders: { "cc.c[1].A": { coords: [-1, 7] }, "cc.c[2].A": { coords: [5, 3] }, "cc2.c[1].g.A": { coords: [-1, 7] }, "cc2.c[2].g.A": { coords: [5, 3] } } } }
    - { do: drag, name: "P", to: [2, -9], expect: { shows: "[graph: point, point] (2,-9) (5,3) [graph: point, point] [graph: point, point] (-1,7) (5,3) [graph: point, point] [true]", renders: { "cc.c[1].A": { coords: [-1, 7] }, "cc.c[2].A": { coords: [5, 3] }, "cc2.c[1].g.A": { coords: [-1, 7] }, "cc2.c[2].g.A": { coords: [5, 3] } } } }
    - { do: drag, name: "Q", to: [1, 8], expect: { shows: "[graph: point, point] (2,-9) (1,8) [graph: point, point] [graph: point, point] (-1,7) (5,3) [graph: point, point] [true]", renders: { "cc.c[1].A": { coords: [-1, 7] }, "cc.c[2].A": { coords: [5, 3] }, "cc2.c[1].g.A": { coords: [-1, 7] }, "cc2.c[2].g.A": { coords: [5, 3] } } } }
    - { do: drag, name: "P2", to: [2, -9], expect: { shows: "[graph: point, point] (2,-9) (1,8) [graph: point, point] [graph: point, point] (2,-9) (5,3) [graph: point, point] [true]", renders: { "cc.c[1].A": { coords: [-1, 7] }, "cc.c[2].A": { coords: [5, 3] }, "cc2.c[1].g.A": { coords: [-1, 7] }, "cc2.c[2].g.A": { coords: [5, 3] } } } }
    - { do: drag, name: "Q2", to: [1, 8], expect: { shows: "[graph: point, point] (2,-9) (1,8) [graph: point, point] [graph: point, point] (2,-9) (1,8) [graph: point, point] [true]", renders: { "cc.c[1].A": { coords: [-1, 7] }, "cc.c[2].A": { coords: [5, 3] }, "cc2.c[1].g.A": { coords: [-1, 7] }, "cc2.c[2].g.A": { coords: [5, 3] } } } }
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, as its iterations would have to start from the source's state, which a linked rebuild links instead of seeding (ADR 0128, Consequences), so the copy isn't shown"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
            - 'after step 1 (drag): shows'
            - 'after step 1 (drag): unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after step 1 (drag): unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
            - 'after step 2 (drag): shows'
            - 'after step 2 (drag): unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after step 2 (drag): unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
            - 'after step 3 (drag): shows'
            - 'after step 3 (drag): unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after step 3 (drag): unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
            - 'after step 4 (drag): shows'
            - 'after step 4 (drag): unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after step 4 (drag): unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
            - 'after step 5 (setBoolean): shows'
            - 'after step 5 (setBoolean): renders cc.c[1].A: it does not resolve (notFound)'
            - 'after step 5 (setBoolean): renders cc.c[2].A: it does not resolve (notFound)'
            - 'after step 5 (setBoolean): renders cc2.c[1].g.A: it does not resolve (notFound)'
            - 'after step 5 (setBoolean): renders cc2.c[2].g.A: it does not resolve (notFound)'
            - 'after step 5 (setBoolean): unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after step 5 (setBoolean): unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
            - 'after step 6 (drag): shows'
            - 'after step 6 (drag): renders cc.c[1].A: it does not resolve (notFound)'
            - 'after step 6 (drag): renders cc.c[2].A: it does not resolve (notFound)'
            - 'after step 6 (drag): renders cc2.c[1].g.A: it does not resolve (notFound)'
            - 'after step 6 (drag): renders cc2.c[2].g.A: it does not resolve (notFound)'
            - 'after step 6 (drag): unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after step 6 (drag): unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
            - 'after step 7 (drag): shows'
            - 'after step 7 (drag): renders cc.c[1].A: it does not resolve (notFound)'
            - 'after step 7 (drag): renders cc.c[2].A: it does not resolve (notFound)'
            - 'after step 7 (drag): renders cc2.c[1].g.A: it does not resolve (notFound)'
            - 'after step 7 (drag): renders cc2.c[2].g.A: it does not resolve (notFound)'
            - 'after step 7 (drag): unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after step 7 (drag): unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
            - 'after step 8 (drag): shows'
            - 'after step 8 (drag): renders cc.c[1].A: it does not resolve (notFound)'
            - 'after step 8 (drag): renders cc.c[2].A: it does not resolve (notFound)'
            - 'after step 8 (drag): renders cc2.c[1].g.A: it does not resolve (notFound)'
            - 'after step 8 (drag): renders cc2.c[2].g.A: it does not resolve (notFound)'
            - 'after step 8 (drag): unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after step 8 (drag): unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
            - 'after step 9 (drag): shows'
            - 'after step 9 (drag): renders cc.c[1].A: it does not resolve (notFound)'
            - 'after step 9 (drag): renders cc.c[2].A: it does not resolve (notFound)'
            - 'after step 9 (drag): renders cc2.c[1].g.A: it does not resolve (notFound)'
            - 'after step 9 (drag): renders cc2.c[2].g.A: it does not resolve (notFound)'
            - 'after step 9 (drag): unexpected error cells-banned at "<repeat name=\"c\" copyWithState=\"$r\"/>"'
            - 'after step 9 (drag): unexpected error cells-banned at "<repeatForSequence name=\"c\" copyWithState=\"$r2\"/>"'
```

```yaml case
name: a copyWithState of a group holding a repeatForSequence and extends of its points, made after the extends are dragged, holds them where they were left, and stays there as they are dragged on
principle: [INHERITANCE-2.3, COPIES-1.4]
doenetML: |
    <graph><group name="gr"><repeatForSequence name="r" length="2" valueName="i"><point name="A">(1, <number copyWithState="$i"/>)</point></repeatForSequence><setup><point name="P" extend="$r[1]"/><point name="Q" extend="$r[2]"/></setup></group></graph><p name="s1">$gr.P $gr.Q</p>
    <graph><conditionalContent name="cc" condition="$show"><group name="c" copyWithState="$gr"/></conditionalContent></graph><booleanInput name="show"/>
expect: { shows: "[graph: point, point] (1,1) (1,2) [graph:] [false]" }
steps:
    - { do: drag, name: "gr.P", to: [-1, 7], expect: { shows: "[graph: point, point] (-1,7) (1,2) [graph:] [false]" } }
    - { do: drag, name: "gr.Q", to: [5, 3], expect: { shows: "[graph: point, point] (-1,7) (5,3) [graph:] [false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[graph: point, point] (-1,7) (5,3) [graph: point, point] [true]", renders: { "cc.c.r[1].A": { coords: [-1, 7] }, "cc.c.r[2].A": { coords: [5, 3] } } } }
    - { do: drag, name: "gr.P", to: [2, -9], expect: { shows: "[graph: point, point] (2,-9) (5,3) [graph: point, point] [true]", renders: { "cc.c.r[1].A": { coords: [-1, 7] }, "cc.c.r[2].A": { coords: [5, 3] } } } }
    - { do: drag, name: "gr.Q", to: [1, 8], expect: { shows: "[graph: point, point] (2,-9) (1,8) [graph: point, point] [true]", renders: { "cc.c.r[1].A": { coords: [-1, 7] }, "cc.c.r[2].A": { coords: [5, 3] } } } }
expectedFailures:
    cells:
        ref: "#4433"
        reason: "in a copyWithState of a group, the repeat starts from its source as written, not from what the reader did"
        fails:
            - 'after step 3 (setBoolean): renders cc.c.r[1].A: coords is'
            - 'after step 3 (setBoolean): renders cc.c.r[2].A: coords is'
            - 'after step 4 (drag): renders cc.c.r[1].A: coords is'
            - 'after step 4 (drag): renders cc.c.r[2].A: coords is'
            - 'after step 5 (drag): renders cc.c.r[1].A: coords is'
            - 'after step 5 (drag): renders cc.c.r[2].A: coords is'
```

```yaml case
name: a copyWithState of a repeat keeps what was typed when it was made, though more is typed in its source, through a reload
doenetML: |
    <p><repeat name="r" for="1 2" valueName="i"><mathInput name="x" prefill="$i"/></repeat></p><booleanInput name="show"/><conditionalContent condition="$show"><p><repeat copyWithState="$r"/></p></conditionalContent>
expect: { shows: "[1], [2] [false]" }
steps:
    - { do: typeMath, name: "r[1].x", value: "5", expect: { shows: "[5], [2] [false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[5], [2] [true] [5], [2]" } }
    - { do: typeMath, name: "r[1].x", value: "7", expect: { shows: "[7], [2] [true] [5], [2]" } }
    - { do: reload, expect: { shows: "[7], [2] [true] [5], [2]" } }
expectedFailures:
    js:
        ref: "#5028"
        reason: "after the reload the copy is made again from where its source is then"
        fails:
            - 'after step 4 (reload): shows'
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, as its iterations would have to start from the source's state, which a linked rebuild links instead of seeding (ADR 0128, Consequences), so the copy isn't shown"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$r\"/>"'
            - 'after step 1 (typeMath): shows'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat copyWithState=\"$r\"/>"'
            - 'after step 2 (setBoolean): shows'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<repeat copyWithState=\"$r\"/>"'
            - 'after step 3 (typeMath): shows'
            - 'after step 3 (typeMath): unexpected error cells-banned at "<repeat copyWithState=\"$r\"/>"'
            - 'after step 4 (reload): shows'
            - 'after step 4 (reload): unexpected error cells-banned at "<repeat copyWithState=\"$r\"/>"'
```

```yaml case
name: a copyWithState of a group holding a repeat keeps what was typed when it was made, though more is typed in its source, through a reload
doenetML: |
    <group name="g"><p><repeat name="r" for="1 2" valueName="i"><mathInput name="x" prefill="$i"/></repeat></p></group><booleanInput name="show"/><conditionalContent condition="$show"><group copyWithState="$g"/></conditionalContent>
expect: { shows: "[1], [2] [false]" }
steps:
    - { do: typeMath, name: "g.r[1].x", value: "5", expect: { shows: "[5], [2] [false]" } }
    - { do: setBoolean, name: show, value: true, expect: { shows: "[5], [2] [true] [5], [2]" } }
    - { do: typeMath, name: "g.r[1].x", value: "7", expect: { shows: "[7], [2] [true] [5], [2]" } }
    - { do: reload, expect: { shows: "[7], [2] [true] [5], [2]" } }
expectedFailures:
    js:
        ref: "#5028"
        reason: "after the reload the copy is made again from where its source is then"
        fails:
            - 'after step 4 (reload): shows'
    cells:
        ref: "#4433"
        reason: "in a copyWithState of a group, the repeat starts from its source as written, not from what the reader did"
        fails:
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (typeMath): shows'
            - 'after step 4 (reload): shows'
```

### COPIES-1.3: a `copyWithState` keeps the source's random choices, however deep; what changes a choice is an error

**Rule.** The random choices of a `<select>`, `<selectFromSequence>`, `<shuffle>`, sampler or
`<pretzel>` are part of the state a `copyWithState` carries, at any depth in the copied content: it
shows the same values as its source, through a reload too. A child written inside it is new
content: it draws its own value, as written content does (CHOICES-1.1).

A `copyWithState` always keeps its source's choices, so anything written on it that would change
one is an error at load that says to use `copy`:
- an attribute that decides what a choosing tag chooses (`numToSelect`, `withReplacement`, a range,
  `exclude`, a sampler's `numSamples` or distribution), checked by name, so `numToSelect="2"` and
  `"3"` are alike, written or computed;
- an added option: an `<option>` in a select, anything in a shuffle, a `<problem>` in a pretzel, a
  `<choice>` in a `<choiceInput>` whose source shuffles.

What is written reaching a nested choice only as the document runs (`<module copyWithState="$m"
k="4"/>`, with `k` setting a nested `numToSelect`) is a warning at the copy, and the carried choices
win: `k` itself takes the written value.

**Examples.**
| Written | Result |
|---|---|
| `<p><selectFromSequence name="s" from="1" to="1000"/></p><p><selectFromSequence copyWithState="$s"/></p>` | shows `«a» «a»`; the same after a reload |
| `<group name="g"><div><p><selectFromSequence from="1" to="1000"/></p></div></group><group copyWithState="$g"/>` | shows `«a» «a»`, in every variant |
| `<group name="g"><p><selectFromSequence from="1" to="1000"/></p></group><group copyWithState="$g"><p><selectFromSequence from="1" to="1000"/></p></group>` | shows `«a» «a» «b»`; the same after a reload |
| `<p><selectFromSequence name="s" from="1" to="4" numToSelect="2"/></p><p><selectFromSequence copyWithState="$s" numToSelect="4"/></p>` | an error at the copy (`e0068`): shows `«a», «b»`, then an error box |
| the same with `numToSelect="2"` on the copy | the same error |
| `<p><select name="s"><option><text>a</text></option><option><text>b</text></option></select></p><p><select copyWithState="$s"><option><text>c</text></option></select></p>` | an error at the copy (`e0069`): shows `«a»`, then an error box |
| `<module name="m"><moduleAttributes><number name="k">2</number></moduleAttributes><p><selectFromSequence from="1" to="100" numToSelect="$k"/></p></module><module copyWithState="$m" k="4"/>` | shows `«a» «b» «a» «b»`, with a warning at the copy (`w0186`) and an info at the inner `<selectFromSequence>` (`i0023`: no unique variants for a computed `numToSelect`) |

**Exceptions.** A `copy` chooses again: COPIES-1.1. A selection is never made again in the
document it is in: CHOICES-1.1.

**Why.** The reader's work only makes sense against the numbers they saw. An attribute that changes
a choice can't be honored and kept at once, and checking it by name keeps the result from depending
on a value.

**Related.** COPIES-1.1, COPIES-1.2, CHOICES-1.1, CHOICES-2.7, PLACEMENT-1.3, DIAGNOSTICS-2.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a copyWithState shows its source's random choice
doenetML: <p><selectFromSequence name="s" from="1" to="1000"/></p><p><selectFromSequence copyWithState="$s"/></p>
expect: { shows: «a» «a» }
steps:
    - do: reload
      expect: { shows: «a» «a» }
```

```yaml case
name: a copyWithState keeps a choice nested at any depth
doenetML: <group name="g"><div><p><selectFromSequence from="1" to="1000"/></p></div></group><group copyWithState="$g"/>
variants: [1, 2, 3]
expect: { shows: «a» «a» }
```

```yaml case
name: a child written inside a copyWithState draws its own value
doenetML: <group name="g"><p><selectFromSequence from="1" to="1000"/></p></group><group copyWithState="$g"><p><selectFromSequence from="1" to="1000"/></p></group>
expect: { shows: «a» «a» «b» }
steps:
    - do: reload
      expect: { shows: «a» «a» «b» }
```

```yaml case
name: an attribute deciding what is chosen, written on a copyWithState, is an error
doenetML: <p><selectFromSequence name="s" from="1" to="4" numToSelect="2"/></p><p><selectFromSequence copyWithState="$s" numToSelect="4"/></p>
expect:
    shows: «a», «b» ⟦e0068⟧
    diagnostics:
        - level: error
          marks: <selectFromSequence copyWithState="$s" numToSelect="4"/>
          code: doenet-e0068
```

```yaml case
name: "the same attribute with the same value is an error too: the check is by name"
doenetML: <p><selectFromSequence name="s" from="1" to="4" numToSelect="2"/></p><p><selectFromSequence copyWithState="$s" numToSelect="2"/></p>
expect:
    shows: «a», «b» ⟦e0068⟧
    diagnostics:
        - level: error
          marks: <selectFromSequence copyWithState="$s" numToSelect="2"/>
          code: doenet-e0068
```

```yaml case
name: an option added to a copyWithState of a select is an error
doenetML: <p><select name="s"><option><text>a</text></option><option><text>b</text></option></select></p><p><select copyWithState="$s"><option><text>c</text></option></select></p>
expect:
    shows: «a» ⟦e0069⟧
    diagnostics:
        - level: error
          marks: <select copyWithState="$s"><option><text>c</text></option></select>
          code: doenet-e0069
```

```yaml case
name: "a written attribute reaching a nested choice: a warning, and the carried choices win"
doenetML: <module name="m"><moduleAttributes><number name="k">2</number></moduleAttributes><p><selectFromSequence from="1" to="100" numToSelect="$k"/></p></module><module copyWithState="$m" k="4"/>
expect:
    shows: «a» «b» «a» «b»
    diagnostics:
        - { level: warning, marks: <module copyWithState="$m" k="4"/>, code: doenet-w0186 }
        - level: info
          marks: <selectFromSequence from="1" to="100" numToSelect="$k"/>
          code: doenet-i0023
```

```yaml case
name: an attribute that decides what a sequence's selection, a sampler or a choice input chooses is an error on a copyWithState of it, and none on a copy
doenetML: |
    <p><selectFromSequence name="q" to="10"/> <sampleRandomNumbers name="r"/></p><choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
    <p name="p"><selectFromSequence copyWithState="$q" to="20"/>|<selectFromSequence copyWithState="$q" exclude="3"/>|<sampleRandomNumbers copyWithState="$r" numSamples="3"/>|<sampleRandomNumbers copyWithState="$r" type="gaussian"/>|<choiceInput copyWithState="$ci" shuffleOrder/></p>
    <p name="c"><selectFromSequence copy="$q" to="20"/>|<selectFromSequence copy="$q" exclude="3"/>|<sampleRandomNumbers copy="$r" numSamples="3"/>|<sampleRandomNumbers copy="$r" type="gaussian"/>|<choiceInput copy="$ci" shuffleOrder/></p>
expect:
    showsOf:
        - { name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }
        - { name: c, shows: "«i»|«j»|«k», «l», «m»|«n»|[]" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence copyWithState="$q" to="20"/>', quotes: ["`to`"] }
        - { level: error, marks: '<selectFromSequence copyWithState="$q" exclude="3"/>', quotes: [exclude] }
        - { level: error, marks: '<sampleRandomNumbers copyWithState="$r" numSamples="3"/>', quotes: [numSamples] }
        - { level: error, marks: '<sampleRandomNumbers copyWithState="$r" type="gaussian"/>', quotes: ["`type`"] }
        - { level: error, marks: '<choiceInput copyWithState="$ci" shuffleOrder/>', quotes: [shuffleOrder] }
```

```yaml case
name: numToSelect and withReplacement are an error on a copyWithState of a select, the source's own number and a reference too, and none on a copy
doenetML: |
    <variantControl uniqueVariants="false"/><setup><number name="n">2</number></setup>
    <p><select name="s" type="text" numToSelect="2">a b c</select> <select name="s1" type="text">a b c</select></p>
    <p name="p"><select copyWithState="$s" numToSelect="3"/>|<select copyWithState="$s" numToSelect="2"/>|<select copyWithState="$s" numToSelect="$n"/>|<select copyWithState="$s1" withReplacement/></p>
    <p name="c"><select copy="$s" numToSelect="3"/>|<select copy="$s" numToSelect="2"/>|<select copy="$s" numToSelect="$n"/>|<select copy="$s1" withReplacement/></p>
expect:
    showsOf:
        - { name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧" }
        - { name: c, shows: "«a», «b», «c»|«d», «e»|«f», «g»|«h»" }
    diagnostics:
        - { level: error, marks: '<select copyWithState="$s" numToSelect="3"/>', quotes: [numToSelect] }
        - { level: error, marks: '<select copyWithState="$s" numToSelect="2"/>', quotes: [numToSelect] }
        - { level: error, marks: '<select copyWithState="$s" numToSelect="$n"/>', quotes: [numToSelect] }
        - { level: error, marks: '<select copyWithState="$s1" withReplacement/>', quotes: [withReplacement] }
expectedFailures:
    cells:
        ref: "#4941"
        reason: "a copyWithState of a select takes numToSelect and withReplacement with no error and shows the source's picks"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<select copyWithState=\"$s\" numToSelect=\"3\"/>"'
            - 'after the load: no error at "<select copyWithState=\"$s\" numToSelect=\"2\"/>"'
            - 'after the load: no error at "<select copyWithState=\"$s\" numToSelect=\"$n\"/>"'
            - 'after the load: no error at "<select copyWithState=\"$s1\" withReplacement/>"'
```

```yaml case
name: an option, a text or plain text added to a copyWithState of a select or a shuffle is an error, a space or a line break is not, and a copy takes each
doenetML: |
    <p><select name="s"><option>a</option><option>b</option></select> <shuffle name="t"><text>a</text><text>b</text></shuffle></p>
    <p name="u0"><shuffle name="u">1 2 3</shuffle></p><p><shuffle name="v">a b c</shuffle></p><p name="w0"><select name="w">a b c</select></p>
    <p name="p"><select copyWithState="$s"><option>c</option></select>|<shuffle copyWithState="$t"><text>c</text></shuffle>|<shuffle copyWithState="$u">4 5</shuffle>|<shuffle copyWithState="$v">d</shuffle>|<shuffle copyWithState="$t">c</shuffle>|<select copyWithState="$w">d e</select></p>
    <p name="u1"><shuffle copyWithState="$u">
    </shuffle></p><p name="w1"><select copyWithState="$w"> </select></p>
    <p name="q"><select copy="$s"><option>c</option></select>|<shuffle copy="$t"><text>c</text></shuffle></p>
expect:
    showsOf:
        - { name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }
        - { name: u0, shows: "«u»" }
        - { name: u1, shows: "«u»" }
        - { name: w0, shows: "«w»" }
        - { name: w1, shows: "«w»" }
        - { name: q, shows: "«x»|«y», «z», «zz»" }
    diagnostics:
        - { level: error, marks: '<select copyWithState="$s"><option>c</option></select>' }
        - { level: error, marks: '<shuffle copyWithState="$t"><text>c</text></shuffle>' }
        - { level: error, marks: '<shuffle copyWithState="$u">4 5</shuffle>' }
        - { level: error, marks: '<shuffle copyWithState="$v">d</shuffle>' }
        - { level: error, marks: '<shuffle copyWithState="$t">c</shuffle>' }
        - { level: error, marks: '<select copyWithState="$w">d e</select>' }
```

```yaml case
name: a copyWithState of a shuffled choice input takes a label and descriptions, and keeps its order
doenetML: |
    <choiceInput name="x" shuffleOrder><choice>a</choice><choice>b</choice><choice>c</choice><choice>d</choice><choice>e</choice><choice>f</choice><choice>g</choice><choice>h</choice></choiceInput>
    <choiceInput name="w" copyWithState="$x"><label>Pick one</label><description><p>Some choices</p></description><shortDescription>choices</shortDescription></choiceInput>
    <p name="p">$x.choiceTexts</p><p name="q">$w.choiceTexts</p><p name="r">$w.label</p>
expect:
    showsOf:
        - { name: p, shows: "«o»" }
        - { name: q, shows: "«o»" }
        - { name: r, shows: "Pick one" }
expectedFailures:
    cells:
        ref: "#4942"
        reason: "the choiceTexts of a copyWithState of a choice input are NaN"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: a choice added to a copyWithState of a shuffled choice input is an error, beside a label and written as a copy or an extend too, and none in a copy
principle: ANSWERS-2.2
doenetML: |
    <choiceInput name="x" shuffleOrder><choice name="c">a</choice><choice>b</choice><choice>c</choice></choiceInput>
    <choiceInput copyWithState="$x"><choice>d</choice></choiceInput>
    <choiceInput copyWithState="$x"><label>Pick one</label><choice>d</choice></choiceInput>
    <choiceInput copyWithState="$x"><label>Pick one</label><choice copy="$c"/></choiceInput>
    <choiceInput copyWithState="$x"><label>Pick one</label><choice extend="$c"/></choiceInput>
    <choiceInput copy="$x"><label>Pick one</label><choice>d</choice></choiceInput>
expect:
    shows: "[] ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ []"
    diagnostics:
        - { level: error, marks: '<choiceInput copyWithState="$x"><choice>d</choice></choiceInput>' }
        - { level: error, marks: '<choiceInput copyWithState="$x"><label>Pick one</label><choice>d</choice></choiceInput>' }
        - { level: error, marks: '<choiceInput copyWithState="$x"><label>Pick one</label><choice copy="$c"/></choiceInput>' }
        - { level: error, marks: '<choiceInput copyWithState="$x"><label>Pick one</label><choice extend="$c"/></choiceInput>' }
        - { level: error, marks: '<choice extend="$c"/>' }
expectedFailures:
    cells:
        ref: "#4943"
        reason: "a choice added to a copyWithState of a shuffled choice input is no error, and only the input is an error where the choice is an extend"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<choiceInput copyWithState=\"$x\"><choice>d</choice></choiceInput>"'
            - 'after the load: no error at "<choiceInput copyWithState=\"$x\"><label>Pick one</label><choice>d</choice></choiceInput>"'
            - 'after the load: no error at "<choiceInput copyWithState=\"$x\"><label>Pick one</label><choice copy=\"$c\"/></choiceInput>"'
            - 'after the load: no error at "<choice extend=\"$c\"/>"'
```

```yaml case
name: a choice added to a copyWithState of a choice input that doesn't shuffle, and hide on one of a select, are allowed
principle: COPIES-1.10
doenetML: |
    <setup><choiceInput name="x"><choice>a</choice><choice>b</choice></choiceInput><choiceInput name="w" copyWithState="$x"><choice>c</choice></choiceInput></setup>
    <p name="p">$w.choiceTexts</p><p><select name="s" type="number" numToSelect="2">1 2 3</select></p><p name="q">|<select copyWithState="$s" hide/>|</p>
expect: { showsOf: [{ name: p, shows: "a, b, c" }, { name: q, shows: "||" }] }
expectedFailures:
    cells:
        ref: "#4426"
        reason: "a copyWithState with a choice written in it offers that choice alone, not the source's too"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a module attribute written on a copyWithState and reaching a choice inside, directly, through a number or as a range, is a warning and takes the written value while the choice stays; a copy chooses again, through a reload
principle: PLACEMENT-1.3
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <module name="a"><moduleAttributes><integer name="k">2</integer></moduleAttributes><p name="p"><select name="s" numToSelect="$k" type="number">0 1 2 3 4 5 6 7 8 9</select></p><p name="q">$k $s.numItems</p></module>
        <module name="b"><moduleAttributes><integer name="k">1</integer></moduleAttributes><integer name="n">$k+1</integer><p name="p"><select name="s" numToSelect="$n" type="number">0 1 2 3 4 5 6 7 8 9</select></p><p name="q">$k $s.numItems</p></module>
        <module name="d"><moduleAttributes><integer name="k">1000000</integer></moduleAttributes><p name="p"><selectFromSequence name="s" from="1" to="$k" numToSelect="2"/></p><p name="q">$k $s.numItems</p></module>
    </setup>
    <module name="a1" copy="$a"/><module name="aw" copyWithState="$a1" k="4"/><module name="ac" copy="$a1" k="4"/>
    <module name="b1" copy="$b"/><module name="bw" copyWithState="$b1" k="3"/><module name="bc" copy="$bw" k="3"/>
    <module name="d1" copy="$d"/><module name="dw" copyWithState="$d1" k="3"/><module name="dc" copy="$dw" k="2"/>
    <p name="t"><sum>$dc.s</sum></p>
expect: &kept
    showsOf:
        - { name: a1.p, shows: "«a»" }
        - { name: a1.q, shows: "2 2" }
        - { name: aw.p, shows: "«a»" }
        - { name: aw.q, shows: "4 2" }
        - { name: ac.p, shows: "«ac1», «ac2», «ac3», «ac4»" }
        - { name: ac.q, shows: "4 4" }
        - { name: b1.p, shows: "«b»" }
        - { name: b1.q, shows: "1 2" }
        - { name: bw.p, shows: "«b»" }
        - { name: bw.q, shows: "3 2" }
        - { name: bc.p, shows: "«bc1», «bc2», «bc3», «bc4»" }
        - { name: bc.q, shows: "3 4" }
        - { name: d1.p, shows: "«d»" }
        - { name: dw.p, shows: "«d»" }
        - { name: dw.q, shows: "3 2" }
        - { name: dc.q, shows: "2 2" }
        - { name: t, shows: "3" }
    diagnostics:
        - { level: warning, marks: '<module name="aw" copyWithState="$a1" k="4"/>', quotes: ["`k`"] }
        - { level: warning, marks: '<module name="bw" copyWithState="$b1" k="3"/>', quotes: ["`k`"] }
        - { level: warning, marks: '<module name="dw" copyWithState="$d1" k="3"/>', quotes: ["`k`"] }
steps:
    - { do: reload, expect: *kept }
expectedFailures:
    cells:
        ref: "#4941"
        reason: "a module attribute reaching a select is no warning on a copyWithState, and the select's numItems is the written count"
        fails:
            - 'after the load: aw.q shows'
            - 'after the load: bw.q shows'
            - 'after the load: no warning at "<module name=\"aw\" copyWithState=\"$a1\" k=\"4\"/>"'
            - 'after the load: no warning at "<module name=\"bw\" copyWithState=\"$b1\" k=\"3\"/>"'
            - 'after step 1 (reload): aw.q shows'
            - 'after step 1 (reload): bw.q shows'
            - 'after step 1 (reload): no warning at "<module name=\"aw\" copyWithState=\"$a1\" k=\"4\"/>"'
            - 'after step 1 (reload): no warning at "<module name=\"bw\" copyWithState=\"$b1\" k=\"3\"/>"'
```

```yaml case
name: a module attribute written on a copyWithState and reaching a choice inside through an index is a warning, and the choice stays; a copy chooses again, through a reload
principle: PLACEMENT-1.3
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <module name="c"><moduleAttributes><integer name="k">1</integer></moduleAttributes><list name="ns" type="number">2 3</list><p name="p"><select name="s" numToSelect="$ns[$k]" type="number">0 1 2 3 4 5 6 7 8 9</select></p><p name="q">$k $s.numItems</p></module>
    </setup>
    <module name="c1" copy="$c"/><module name="cw" copyWithState="$c1" k="2"/><module name="cd" copy="$cw" k="2"/>
expect: &kept
    showsOf:
        - { name: c1.p, shows: "«c»" }
        - { name: c1.q, shows: "1 2" }
        - { name: cw.p, shows: "«c»" }
        - { name: cw.q, shows: "2 2" }
        - { name: cd.p, shows: "«cd1», «cd2», «cd3»" }
        - { name: cd.q, shows: "2 3" }
    diagnostics:
        - { level: warning, marks: '<module name="cw" copyWithState="$c1" k="2"/>', quotes: ["`k`"] }
steps:
    - { do: reload, expect: *kept }
expectedFailures:
    cells:
        ref: "#4945"
        reason: "the document doesn't load: an index into a list, reached by an attribute of a copyWithState of a module, is taken for a list a reader can change"
        fails:
            - 'does not load: Error: `numToSelect` of `<select>` reads ``, which reaches a `<numberList>` that a reader can'
```

```yaml case
name: a module attribute written on a copyWithState and reaching a choice in an angle is a warning, and the angle stays
principle: PLACEMENT-1.3
doenetML: |
    <variantControl uniqueVariants="false"/><setup><module name="m"><moduleAttributes><integer name="k">1000000</integer></moduleAttributes><angle name="a"><selectFromSequence from="4" to="$k"/></angle></module></setup>
    <module name="m1" copy="$m"/><module name="mw" copyWithState="$m1" k="5"/>
    <p name="p">$m1.a.radians</p><p name="q">$mw.a.radians</p>
expect:
    showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "«a»" }]
    diagnostics:
        - { level: warning, marks: '<module name="mw" copyWithState="$m1" k="5"/>', quotes: ["`k`"] }
```

```yaml case
name: a list of numbers or maths given to a copyWithState of a module, and reaching what a choice of numbers inside leaves out, is a warning, and the choice stays, through a reload
principle: PLACEMENT-1.3
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <module name="a"><moduleAttributes><list name="ex" type="number">2 3</list></moduleAttributes><p name="p"><selectPrimeNumbers to="30" numToSelect="4" exclude="$ex"/></p></module>
        <module name="b"><moduleAttributes><list name="ex" type="math">2 3</list></moduleAttributes><p name="p"><selectFromSequence to="30" numToSelect="4" exclude="$ex"/></p></module>
    </setup>
    <module name="a1" copy="$a"/><module name="aw" copyWithState="$a1" ex="5 7 11 13 17"/>
    <module name="b1" copy="$b"/><module name="bw" copyWithState="$b1" ex="5 7 11 13 17"/>
expect: &left
    showsOf:
        - { name: a1.p, shows: "«a»" }
        - { name: aw.p, shows: "«a»" }
        - { name: b1.p, shows: "«b»" }
        - { name: bw.p, shows: "«b»" }
    diagnostics:
        - { level: warning, marks: '<module name="aw" copyWithState="$a1" ex="5 7 11 13 17"/>', quotes: ["`ex`"] }
        - { level: warning, marks: '<module name="bw" copyWithState="$b1" ex="5 7 11 13 17"/>', quotes: ["`ex`"] }
steps:
    - { do: reload, expect: *left }
expectedFailures:
    cells:
        ref: "#4944"
        reason: "the document doesn't load: a list given to a copied module as what a selection excludes is refused with an error about the number of cells"
        fails:
            - 'does not load: Error: prop ''args'' of <selectPrimeNumbers> expects 1 cell(s) but the reference supplies'
```

```yaml case
name: a list given to a copyWithState of a module, and reaching what a choice of letters or maths inside leaves out, is a warning, and the choice stays, an entry holding a space too, through a reload
principle: PLACEMENT-1.3
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <module name="c"><moduleAttributes><list name="ex" type="text">b c</list></moduleAttributes><p name="p"><selectFromSequence type="letters" from="a" to="z" numToSelect="4" exclude="$ex"/></p></module>
        <module name="d"><moduleAttributes><list name="ex" type="math">2x</list></moduleAttributes><p name="p"><selectFromSequence type="math" from="x" step="x" length="5" numToSelect="4" exclude="$ex"/></p></module>
        <module name="e"><moduleAttributes><list name="ex" type="text"><text>a b</text></list></moduleAttributes><p name="p"><selectFromSequence name="s" type="letters" from="a" to="e" numToSelect="5" exclude="$ex"/></p></module>
    </setup>
    <module name="c1" copy="$c"/><module name="cw" copyWithState="$c1" ex="d e f g h"/>
    <module name="d1" copy="$d"/><module name="dw" copyWithState="$d1" ex="3x"/>
    <module name="e1" copy="$e"/><module name="ew" copyWithState="$e1" ex="c"/>
    <p name="t"><sort type="text">$e1.s</sort></p>
expect: &left
    showsOf:
        - { name: c1.p, shows: "«c»" }
        - { name: cw.p, shows: "«c»" }
        - { name: d1.p, shows: "«d»" }
        - { name: dw.p, shows: "«d»" }
        - { name: e1.p, shows: "«e»" }
        - { name: ew.p, shows: "«e»" }
        - { name: t, shows: "a, b, c, d, e" }
    diagnostics:
        - { level: warning, marks: '<module name="cw" copyWithState="$c1" ex="d e f g h"/>', quotes: ["`ex`"] }
        - { level: warning, marks: '<module name="dw" copyWithState="$d1" ex="3x"/>', quotes: ["`ex`"] }
        - { level: warning, marks: '<module name="ew" copyWithState="$e1" ex="c"/>', quotes: ["`ex`"] }
steps:
    - { do: reload, expect: *left }
expectedFailures:
    cells:
        ref: "#4944"
        reason: "an exclude read from a list of texts or maths is refused, so the choice is an error box, its picks can't be read, and the copyWithState has no warning"
        fails:
            - 'after the load: t shows'
            - 'after the load: no warning at "<module name=\"cw\" copyWithState=\"$c1\" ex=\"d e f g h\"/>"'
            - 'after the load: no warning at "<module name=\"dw\" copyWithState=\"$d1\" ex=\"3x\"/>"'
            - 'after the load: no warning at "<module name=\"ew\" copyWithState=\"$e1\" ex=\"c\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<selectFromSequence type=\"letters\" from=\"a\" to=\"z\" numToSelect=\"4\" exclude=\"$ex\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"x\" step=\"x\" length=\"5\" numToSelect=\"4\" exclude=\"$ex\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<selectFromSequence name=\"s\" type=\"letters\" from=\"a\" to=\"e\" numToSelect=\"5\" exclude=\"$ex\"/>"'
            - 'after step 1 (reload): t shows'
            - 'after step 1 (reload): no warning at "<module name=\"cw\" copyWithState=\"$c1\" ex=\"d e f g h\"/>"'
            - 'after step 1 (reload): no warning at "<module name=\"dw\" copyWithState=\"$d1\" ex=\"3x\"/>"'
            - 'after step 1 (reload): no warning at "<module name=\"ew\" copyWithState=\"$e1\" ex=\"c\"/>"'
            - 'after step 1 (reload): unexpected error cells-unsupported at "<selectFromSequence type=\"letters\" from=\"a\" to=\"z\" numToSelect=\"4\" exclude=\"$ex\"/>"'
            - 'after step 1 (reload): unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"x\" step=\"x\" length=\"5\" numToSelect=\"4\" exclude=\"$ex\"/>"'
            - 'after step 1 (reload): unexpected error cells-unsupported at "<selectFromSequence name=\"s\" type=\"letters\" from=\"a\" to=\"e\" numToSelect=\"5\" exclude=\"$ex\"/>"'
```

```yaml case
name: a module attribute written on a copyWithState and reaching a select in a repeat inside is a warning, and each iteration's choice stays; a copy chooses again, through a reload
principle: PLACEMENT-1.3
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <module name="a"><moduleAttributes><integer name="k">1</integer></moduleAttributes><p name="p"><repeatForSequence name="r" length="2"><select name="c" numToSelect="$k" type="number">0 1 2 3 4 5 6 7 8 9</select>;</repeatForSequence></p><p name="q">$k</p></module>
        <module name="b"><moduleAttributes><integer name="k">1</integer></moduleAttributes><p name="p"><repeat name="r" for="a b" valueName="v"><select name="c" numToSelect="$k" type="number">0 1 2 3 4 5 6 7 8 9</select>;</repeat></p><p name="q">$k</p></module>
    </setup>
    <module name="a1" copy="$a"/><module name="aw" copyWithState="$a1" k="2"/><module name="ac" copy="$aw" k="3"/>
    <module name="b1" copy="$b"/><module name="bw" copyWithState="$b1" k="2"/><module name="bc" copy="$bw" k="3"/>
    <p name="t">$ac.r[1].c.numItems $ac.r[2].c.numItems $bc.r[1].c.numItems $bc.r[2].c.numItems</p>
    <p name="u">$a1.r[1].c.numItems $a1.r[2].c.numItems $b1.r[1].c.numItems $b1.r[2].c.numItems</p>
expect: &rep
    showsOf:
        - { name: a1.p, shows: "«a»" }
        - { name: aw.p, shows: "«a»" }
        - { name: b1.p, shows: "«b»" }
        - { name: bw.p, shows: "«b»" }
        - { name: aw.q, shows: "2" }
        - { name: bw.q, shows: "2" }
        - { name: ac.p, shows: "«ac1», «ac2», «ac3»;, «ac4», «ac5», «ac6»;" }
        - { name: bc.p, shows: "«bc1», «bc2», «bc3»;, «bc4», «bc5», «bc6»;" }
        - { name: t, shows: "3 3 3 3" }
        - { name: u, shows: "1 1 1 1" }
    diagnostics:
        - { level: warning, marks: '<module name="aw" copyWithState="$a1" k="2"/>', quotes: ["`k`"] }
        - { level: warning, marks: '<module name="bw" copyWithState="$b1" k="2"/>', quotes: ["`k`"] }
steps:
    - { do: reload, expect: *rep }
expectedFailures:
    cells:
        ref: "#4941"
        reason: "a module attribute reaching a select is no warning on a copyWithState"
        fails:
            - 'after the load: no warning at "<module name=\"aw\" copyWithState=\"$a1\" k=\"2\"/>"'
            - 'after the load: no warning at "<module name=\"bw\" copyWithState=\"$b1\" k=\"2\"/>"'
            - 'after step 1 (reload): no warning at "<module name=\"aw\" copyWithState=\"$a1\" k=\"2\"/>"'
            - 'after step 1 (reload): no warning at "<module name=\"bw\" copyWithState=\"$b1\" k=\"2\"/>"'
```

```yaml case
name: a module attribute written on a copyWithState and reaching a copy of a select in a repeat inside is a warning, and each iteration's choice stays; a copy chooses again, through a reload
principle: PLACEMENT-1.3
doenetML: |
    <variantControl uniqueVariants="false"/><p><select name="s" type="number">0 1 2 3 4 5 6 7 8 9</select></p>
    <setup>
        <module name="c"><moduleAttributes><integer name="k">1</integer></moduleAttributes><p name="p"><repeatForSequence name="r" length="2"><select name="c" copy="$s" numToSelect="$k"/>;</repeatForSequence></p><p name="q">$k</p></module>
        <module name="d"><moduleAttributes><integer name="k">1</integer></moduleAttributes><p name="p"><repeat name="r" for="a b" valueName="v"><select name="c" copy="$s" numToSelect="$k"/>;</repeat></p><p name="q">$k</p></module>
    </setup>
    <module name="c1" copy="$c"/><module name="cw" copyWithState="$c1" k="2"/><module name="cc" copy="$cw" k="3"/>
    <module name="d1" copy="$d"/><module name="dw" copyWithState="$d1" k="2"/><module name="dc" copy="$dw" k="3"/>
    <p name="t">$cc.r[1].c.numItems $cc.r[2].c.numItems $dc.r[1].c.numItems $dc.r[2].c.numItems</p>
    <p name="u">$c1.r[1].c.numItems $c1.r[2].c.numItems $d1.r[1].c.numItems $d1.r[2].c.numItems</p>
expect: &rep
    showsOf:
        - { name: c1.p, shows: "«c»" }
        - { name: cw.p, shows: "«c»" }
        - { name: d1.p, shows: "«d»" }
        - { name: dw.p, shows: "«d»" }
        - { name: cw.q, shows: "2" }
        - { name: dw.q, shows: "2" }
        - { name: cc.p, shows: "«cc1», «cc2», «cc3»;, «cc4», «cc5», «cc6»;" }
        - { name: dc.p, shows: "«dc1», «dc2», «dc3»;, «dc4», «dc5», «dc6»;" }
        - { name: t, shows: "3 3 3 3" }
        - { name: u, shows: "1 1 1 1" }
    diagnostics:
        - { level: warning, marks: '<module name="cw" copyWithState="$c1" k="2"/>', quotes: ["`k`"] }
        - { level: warning, marks: '<module name="dw" copyWithState="$d1" k="2"/>', quotes: ["`k`"] }
steps:
    - { do: reload, expect: *rep }
expectedFailures:
    cells:
        ref: "#4950, #4941"
        reason: "a copy of a select in a repeat is refused in a copy of what holds the repeat, so it is an error box and its count a blank; and a module attribute reaching a select is no warning on a copyWithState"
        fails:
            - 'after the load: cc.p shows'
            - 'after the load: dc.p shows'
            - 'after the load: t shows'
            - 'after the load: u shows'
            - 'after the load: no warning at "<module name=\"cw\" copyWithState=\"$c1\" k=\"2\"/>"'
            - 'after the load: no warning at "<module name=\"dw\" copyWithState=\"$d1\" k=\"2\"/>"'
            - 'after the load: unexpected error cells-banned at "<select name=\"c\" copy=\"$s\" numToSelect=\"$k\"/>"'
            - 'after step 1 (reload): cc.p shows'
            - 'after step 1 (reload): dc.p shows'
            - 'after step 1 (reload): t shows'
            - 'after step 1 (reload): u shows'
            - 'after step 1 (reload): no warning at "<module name=\"cw\" copyWithState=\"$c1\" k=\"2\"/>"'
            - 'after step 1 (reload): no warning at "<module name=\"dw\" copyWithState=\"$d1\" k=\"2\"/>"'
            - 'after step 1 (reload): unexpected error cells-banned at "<select name=\"c\" copy=\"$s\" numToSelect=\"$k\"/>"'
```

```yaml case
name: a list of texts given to a copyWithState of a module, and reaching what a choice in a repeat inside leaves out, is a warning, and each iteration's choice stays, through a reload
principle: PLACEMENT-1.3
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <module name="e"><moduleAttributes><list name="ex" type="text"><text>a b</text></list></moduleAttributes><p name="p"><repeatForSequence name="r" length="2"><selectFromSequence name="s" type="letters" from="a" to="e" numToSelect="5" exclude="$ex"/>;</repeatForSequence></p></module>
        <module name="f"><moduleAttributes><list name="ex" type="text"><text>a b</text></list></moduleAttributes><p name="p"><repeat name="r" for="x y" valueName="v"><selectFromSequence name="s" type="letters" from="a" to="e" numToSelect="5" exclude="$ex"/>;</repeat></p></module>
    </setup>
    <module name="e1" copy="$e"/><module name="ew" copyWithState="$e1" ex="c"/>
    <module name="f1" copy="$f"/><module name="fw" copyWithState="$f1" ex="c"/>
    <p name="t">$e1.r[1].s.numItems $e1.r[2].s.numItems $f1.r[1].s.numItems $f1.r[2].s.numItems</p>
expect: &rep
    showsOf:
        - { name: e1.p, shows: "«e»" }
        - { name: ew.p, shows: "«e»" }
        - { name: f1.p, shows: "«f»" }
        - { name: fw.p, shows: "«f»" }
        - { name: t, shows: "5 5 5 5" }
    diagnostics:
        - { level: warning, marks: '<module name="ew" copyWithState="$e1" ex="c"/>', quotes: ["`ex`"] }
        - { level: warning, marks: '<module name="fw" copyWithState="$f1" ex="c"/>', quotes: ["`ex`"] }
steps:
    - { do: reload, expect: *rep }
expectedFailures:
    cells:
        ref: "#4944"
        reason: "an exclude read from a list of texts is refused, so the count of what is chosen is a blank, and the copyWithState has no warning"
        fails:
            - 'after the load: t shows'
            - 'after the load: no warning at "<module name=\"ew\" copyWithState=\"$e1\" ex=\"c\"/>"'
            - 'after the load: no warning at "<module name=\"fw\" copyWithState=\"$f1\" ex=\"c\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<selectFromSequence name=\"s\" type=\"letters\" from=\"a\" to=\"e\" numToSelect=\"5\" exclude=\"$ex\"/>"'
            - 'after step 1 (reload): t shows'
            - 'after step 1 (reload): no warning at "<module name=\"ew\" copyWithState=\"$e1\" ex=\"c\"/>"'
            - 'after step 1 (reload): no warning at "<module name=\"fw\" copyWithState=\"$f1\" ex=\"c\"/>"'
            - 'after step 1 (reload): unexpected error cells-unsupported at "<selectFromSequence name=\"s\" type=\"letters\" from=\"a\" to=\"e\" numToSelect=\"5\" exclude=\"$ex\"/>"'
```

```yaml case
name: a copyWithState of a section keeps the choice in it whose range a group written later gives, picked once from that range, through a reload
principle: CHOICES-2.7
variants: [1, 2, 3]
doenetML: |
    <variantControl uniqueVariants="false"/>
    <section name="sec"><p name="p"><selectRandomNumbers name="s" from="$g.a" to="$g.b" numToSelect="2"/></p><p name="q"><selectFromSequence name="t" from="$g.a" to="$g.b" numToSelect="2"/></p></section>
    <section name="sec2" copyWithState="$sec"/>
    <setup><group name="g"><number name="a">11</number><number name="b">20</number></group></setup>
    <p name="r">$sec.s.numItems $sec.t.numItems <boolean><min>$sec.s $sec.t</min> >= 11 and <max>$sec.s $sec.t</max> &lt;= 20</boolean></p>
expect: &ranged
    showsOf:
        - { name: sec.p, shows: "«s»" }
        - { name: sec.q, shows: "«t»" }
        - { name: sec2.p, shows: "«s»" }
        - { name: sec2.q, shows: "«t»" }
        - { name: r, shows: "2 2 true" }
steps:
    - { do: reload, expect: *ranged }
```

```yaml case
name: a copyWithState of a group keeps the choices of a chooser in it and of a copy of that chooser in it, which chose for itself
variants: [1, 2, 3]
doenetML: |
    <group name="g"><p name="ps"><selectFromSequence name="s" to="1000000" numToSelect="3"/></p><p name="pc"><selectFromSequence copy="$s"/></p></group>
    <group name="g2" copyWithState="$g"/>
expect:
    showsOf:
        - { name: g.ps, shows: "«a»" }
        - { name: g.pc, shows: "«≠a»" }
        - { name: g.pc, shows: "«b»" }
        - { name: g2.ps, shows: "«a»" }
        - { name: g2.pc, shows: "«b»" }
```

```yaml case
name: a copyWithState of a module holding a copy of a select whose count the module's attribute gives keeps its picks, with a warning, and a copy of it picks again, through a reload
principle: PLACEMENT-1.3
doenetML: |
    <variantControl uniqueVariants="false"/><p><select name="s" type="number">0 1 2 3 4 5 6 7 8 9</select></p>
    <setup><module name="m"><moduleAttributes><integer name="k">2</integer></moduleAttributes><p name="p"><select name="c" copy="$s" numToSelect="$k"/></p></module></setup>
    <module name="m1" copy="$m"/><module name="mw" copyWithState="$m1" k="4"/><module name="mc" copy="$mw" k="5"/><module name="mww" copyWithState="$mw"/><module name="mcww" copy="$mww" k="3"/>
    <p name="n">$m1.c.numItems $mc.c.numItems $mcww.c.numItems</p>
expect: &pick
    showsOf:
        - { name: m1.p, shows: "«a»" }
        - { name: mw.p, shows: "«a»" }
        - { name: mww.p, shows: "«a»" }
        - { name: mc.p, shows: "«mc1», «mc2», «mc3», «mc4», «mc5»" }
        - { name: mcww.p, shows: "«mcww1», «mcww2», «mcww3»" }
        - { name: n, shows: "2 5 3" }
    diagnostics:
        - { level: warning, marks: '<module name="mw" copyWithState="$m1" k="4"/>', quotes: ["`k`"] }
steps:
    - { do: reload, expect: *pick }
expectedFailures:
    cells:
        ref: "#4941"
        reason: "a module attribute reaching a select is no warning on a copyWithState"
        fails:
            - 'after the load: no warning at "<module name=\"mw\" copyWithState=\"$m1\" k=\"4\"/>"'
            - 'after step 1 (reload): no warning at "<module name=\"mw\" copyWithState=\"$m1\" k=\"4\"/>"'
```

```yaml case
name: a group holding a copy of a select picks again in a copy of the group and keeps its picks in a copyWithState, within groups too
principle: COPIES-1.1
doenetML: |
    <variantControl uniqueVariants="false"/><p><select name="s" type="number">0 1 2 3 4 5 6 7 8 9</select></p>
    <group name="g"><p name="p"><select name="c" copy="$s" numToSelect="5"/></p></group><group name="gc" copy="$g"/><group name="gw" copyWithState="$g"/>
    <group name="h"><group><group><group><p name="p"><select name="c" copy="$s" numToSelect="5"/></p></group></group></group></group><group name="hc" copy="$h"/><group name="hw" copyWithState="$h"/>
    <p name="n">$g.c.numItems $gc.c.numItems $h.c.numItems $hc.c.numItems</p>
expect:
    showsOf:
        - { name: g.p, shows: "«a»" }
        - { name: gc.p, shows: "«≠a»" }
        - { name: gw.p, shows: "«a»" }
        - { name: h.p, shows: "«b»" }
        - { name: hc.p, shows: "«≠b»" }
        - { name: hw.p, shows: "«b»" }
        - { name: n, shows: "5 5 5 5" }
```

```yaml case
name: a copyWithState of a section, a group or a div keeps the child written in a copyWithState inside it, and what is after that, through a reload
variants: [1, 2, 3]
doenetML: |
    <section name="s"><group name="g"><selectFromSequence name="x" to="1000" numToSelect="2"/></group> <group name="g2" copyWithState="$g"><selectFromSequence name="z" to="1000" numToSelect="2"/></group></section><section name="s2" copyWithState="$s"/>
    <group name="t"><group name="g"><selectFromSequence name="x" to="1000" numToSelect="2"/></group> <group name="g2" copyWithState="$g"><selectFromSequence name="z" to="1000" numToSelect="2"/></group></group><group name="t2" copyWithState="$t"/>
    <div name="u"><p name="g"><selectFromSequence name="x" to="1000" numToSelect="2"/></p><p name="g2" copyWithState="$g"><selectFromSequence name="z" to="1000" numToSelect="2"/></p><selectFromSequence name="w" to="1000" numToSelect="2"/></div><div name="u2" copyWithState="$u"/>
    <section name="v"><p name="g"><selectFromSequence name="x" to="1000" numToSelect="2"/></p><p name="g2" copyWithState="$g"><selectFromSequence name="z" to="1000" numToSelect="2"/></p><selectFromSequence name="w" to="1000" numToSelect="2"/></section><section name="v2" copyWithState="$v"/>
    <p name="ps">$s.g.x|$s.g2.x|$s.g2.z|$s2.g.x|$s2.g2.x|$s2.g2.z</p>
    <p name="pt">$t.g.x|$t.g2.x|$t.g2.z|$t2.g.x|$t2.g2.x|$t2.g2.z</p>
    <p name="pu">$u.g.x|$u.g2.x|$u.g2.z|$u.w|$u2.g.x|$u2.g2.x|$u2.g2.z|$u2.w</p>
    <p name="pv">$v.g.x|$v.g2.x|$v.g2.z|$v.w|$v2.g.x|$v2.g2.x|$v2.g2.z|$v2.w</p>
expect:
    showsOf: &kept
        - { name: ps, shows: "«a1», «a2»|«a1», «a2»|«b1», «b2»|«a1», «a2»|«a1», «a2»|«b1», «b2»" }
        - { name: pt, shows: "«c1», «c2»|«c1», «c2»|«d1», «d2»|«c1», «c2»|«c1», «c2»|«d1», «d2»" }
        - { name: pu, shows: "«e1», «e2»|«e1», «e2»|«f1», «f2»|«g1», «g2»|«e1», «e2»|«e1», «e2»|«f1», «f2»|«g1», «g2»" }
        - { name: pv, shows: "«h1», «h2»|«h1», «h2»|«i1», «i2»|«j1», «j2»|«h1», «h2»|«h1», «h2»|«i1», «i2»|«j1», «j2»" }
steps:
    - { do: reload, expect: { showsOf: *kept } }
```

```yaml case
name: a copyWithState of a section holding a pretzel, and a copy of it with a problem added, keeps the number drawn in each problem, through a reload
principle: COPIES-1.1
variants: [1, 2]
doenetML: |
    <section name="s">
    <pretzel name="p"><problem><statement><p>P1 <selectFromSequence name="n" to="1000000"/></p></statement><answer>A1</answer></problem><problem><statement><p>P2 <selectFromSequence name="k" to="1000000"/></p></statement><answer>A2</answer></problem><problem><statement><p>P3</p></statement><answer>A3</answer></problem></pretzel>
    <pretzel name="q" copy="$p"><problem><statement><p>P4 <selectFromSequence name="m" to="1000000"/></p></statement><answer>A4</answer></problem></pretzel>
    </section>
    <section name="s2" copyWithState="$s"/>
    <p name="v">$s.p.n|$s.p.k|$s2.p.n|$s2.p.k</p>
    <p name="w">$s.q.n|$s.q.k|$s.q.m|$s2.q.n|$s2.q.k|$s2.q.m</p>
expect:
    showsOf: &numbers
        - { name: v, shows: "«a»|«b»|«a»|«b»" }
        - { name: w, shows: "«c»|«d»|«e»|«c»|«d»|«e»" }
steps:
    - { do: reload, expect: { showsOf: *numbers } }
expectedFailures:
    js:
        ref: "#5034"
        reason: "where the <section> holds a pretzel made by copy, the copyWithState gives that pretzel's problems each other's random numbers, so w shows them in another order"
        fails:
            - "after the load (variant 1): w shows"
            - "after step 1 (reload) (variant 1): w shows"
            - "after the load (variant 2): w shows"
            - "after step 1 (reload) (variant 2): w shows"
```

```yaml case
name: a copyWithState of a section holding a pretzel, and a copy of it with a problem added, keeps the order of the problems in each, through a reload
principle: COPIES-1.1
variants: [1, 2, 3]
doenetML: |
    <section name="s">
    <pretzel name="p"><problem><statement><p>P1</p></statement><answer>A1</answer></problem><problem><statement><p>P2</p></statement><answer>A2</answer></problem><problem><statement><p>P3</p></statement><answer>A3</answer></problem><problem><statement><p>P4</p></statement><answer>A4</answer></problem><problem><statement><p>P5</p></statement><answer>A5</answer></problem></pretzel>
    <pretzel name="q" copy="$p"><problem><statement><p>P6</p></statement><answer>A6</answer></problem></pretzel>
    </section>
    <section name="s2" copyWithState="$s"/>
    <p name="n">$s.p.numProblems $s.q.numProblems $s2.p.numProblems $s2.q.numProblems</p>
expect:
    showsOf: &orders
        - { name: s.p, shows: "«a»" }
        - { name: s2.p, shows: "«a»" }
        - { name: s.q, shows: "«b»" }
        - { name: s2.q, shows: "«b»" }
        - { name: n, shows: "5 6 5 6" }
steps:
    - { do: reload, expect: { showsOf: *orders } }
expectedFailures:
    cells:
        ref: "#5043"
        reason: "a copy or an extend of a pretzel, or of what holds one, draws no box for its problems"
        fails:
            - "after the load (variant 1): s2.p shows"
            - "after the load (variant 1): s2.q shows"
            - "after step 1 (reload) (variant 1): s2.p shows"
            - "after step 1 (reload) (variant 1): s2.q shows"
            - "after the load (variant 2): s2.p shows"
            - "after the load (variant 2): s2.q shows"
            - "after step 1 (reload) (variant 2): s2.p shows"
            - "after step 1 (reload) (variant 2): s2.q shows"
            - "after the load (variant 3): s2.p shows"
            - "after the load (variant 3): s2.q shows"
            - "after step 1 (reload) (variant 3): s2.p shows"
            - "after step 1 (reload) (variant 3): s2.q shows"
```

```yaml case
name: a copyWithState of a pretzel keeps the number drawn in each problem
variants: [1, 2]
doenetML: |
    <pretzel name="p"><problem><statement><p>P1 <selectFromSequence name="n" to="1000000"/></p></statement><answer>A1</answer></problem><problem><statement><p>P2 <selectFromSequence name="k" to="1000000"/></p></statement><answer>A2</answer></problem><problem><statement><p>P3</p></statement><answer>A3</answer></problem></pretzel>
    <pretzel name="q" copyWithState="$p"/>
    <p name="v">$p.n|$p.k|$q.n|$q.k</p>
expect:
    showsOf:
        - { name: v, shows: "«b»|«c»|«b»|«c»" }
expectedFailures:
    cells:
        ref: "#5035"
        reason: "a copyWithState of a <pretzel> with nothing added is refused as adding options to choose among, so v shows nothing for it"
        fails:
            - "after the load (variant 1): v shows"
            - 'after the load (variant 1): unexpected error doenet-e0069 at "<pretzel name=\"q\" copyWithState=\"$p\"/>"'
            - "after the load (variant 2): v shows"
            - 'after the load (variant 2): unexpected error doenet-e0069 at "<pretzel name=\"q\" copyWithState=\"$p\"/>"'
```

```yaml case
name: a copyWithState of a div keeps the child written in a copyWithState in each iteration of a repeat inside it, and what is after that, through a reload
variants: [1, 2]
doenetML: |
    <div name="s"><p name="a"><selectFromSequence name="x" to="1000" numToSelect="2"/></p><repeatForSequence name="r" to="2"><p name="g" copyWithState="$a"><selectFromSequence name="z" to="1000" numToSelect="2"/></p><selectFromSequence name="q" to="1000" numToSelect="2"/></repeatForSequence></div><div name="s2" copyWithState="$s"/>
    <div name="t"><p name="a"><selectFromSequence name="x" to="1000" numToSelect="2"/></p><repeat name="r" for="1 2"><p name="g" copyWithState="$a"><selectFromSequence name="z" to="1000" numToSelect="2"/></p><selectFromSequence name="q" to="1000" numToSelect="2"/></repeat></div><div name="t2" copyWithState="$t"/>
    <p name="qs">$s.r[1].q|$s.r[2].q|$s2.r[1].q|$s2.r[2].q</p>
    <p name="qt">$t.r[1].q|$t.r[2].q|$t2.r[1].q|$t2.r[2].q</p>
    <p name="zs">$s.a.x|$s.r[1].g.x|$s.r[2].g.x|$s.r[1].g.z|$s.r[2].g.z|$s2.r[1].g.z|$s2.r[2].g.z</p>
    <p name="zt">$t.a.x|$t.r[1].g.x|$t.r[2].g.x|$t.r[1].g.z|$t.r[2].g.z|$t2.r[1].g.z|$t2.r[2].g.z</p>
expect:
    showsOf: &iterations
        - { name: qs, shows: "«a1», «a2»|«b1», «b2»|«a1», «a2»|«b1», «b2»" }
        - { name: qt, shows: "«c1», «c2»|«d1», «d2»|«c1», «c2»|«d1», «d2»" }
        - { name: zs, shows: "«x1», «x2»|«x1», «x2»|«x1», «x2»|«e1», «e2»|«f1», «f2»|«e1», «e2»|«f1», «f2»" }
        - { name: zt, shows: "«y1», «y2»|«y1», «y2»|«y1», «y2»|«g1», «g2»|«h1», «h2»|«g1», «g2»|«h1», «h2»" }
steps:
    - { do: reload, expect: { showsOf: *iterations } }
expectedFailures:
    cells:
        ref: "#5033"
        reason: "in the copy of the div, a copyWithState with a child of its own, in a repeat, of a paragraph of the div, is refused, so zs and zt show nothing for it"
        fails:
            - "after the load (variant 1): zs shows"
            - "after the load (variant 1): zt shows"
            - 'after the load (variant 1): unexpected error cells-unsupported at "<p name=\"g\" copyWithState=\"$a\">'
            - "after step 1 (reload) (variant 1): zs shows"
            - "after step 1 (reload) (variant 1): zt shows"
            - 'after step 1 (reload) (variant 1): unexpected error cells-unsupported at "<p name=\"g\" copyWithState=\"$a\">'
            - "after the load (variant 2): zs shows"
            - "after the load (variant 2): zt shows"
            - 'after the load (variant 2): unexpected error cells-unsupported at "<p name=\"g\" copyWithState=\"$a\">'
            - "after step 1 (reload) (variant 2): zs shows"
            - "after step 1 (reload) (variant 2): zt shows"
            - 'after step 1 (reload) (variant 2): unexpected error cells-unsupported at "<p name=\"g\" copyWithState=\"$a\">'
```

```yaml case
name: a copyWithState of a div keeps the child written in a copyWithState in the case a conditional inside it shows, and what is after each, through a reload
variants: [1, 2]
doenetML: |
    <div name="s"><p name="a"><selectFromSequence to="1000" numToSelect="2"/></p><conditionalContent name="c"><case condition="false"><selectFromSequence name="q" to="1000" numToSelect="2"/></case><case condition="true"><p copyWithState="$a">;<selectFromSequence to="1000" numToSelect="2"/></p>|<selectFromSequence name="q" to="1000" numToSelect="2"/></case></conditionalContent>|<selectFromSequence name="u" to="1000" numToSelect="2"/></div>
    <div name="s2" copyWithState="$s"/>
    <p name="v">$s.c.q|$s.u|$s2.c.q|$s2.u</p>
expect:
    showsOf: &shown
        - { name: v, shows: "«q»|«u»|«q»|«u»" }
        - { name: s, shows: "«a» «a»;«z»|«q»|«u»" }
        - { name: s2, shows: "«a» «a»;«z»|«q»|«u»" }
steps:
    - { do: reload, expect: { showsOf: *shown } }
expectedFailures:
    cells:
        ref: "#5033"
        reason: "in the copy of the div, a copyWithState with a child of its own, in a <case>, of a paragraph of the div, is refused, so s2 shows an error there"
        fails:
            - "after the load (variant 1): s2 shows"
            - 'after the load (variant 1): unexpected error cells-unsupported at "<p copyWithState=\"$a\">'
            - "after step 1 (reload) (variant 1): s2 shows"
            - 'after step 1 (reload) (variant 1): unexpected error cells-unsupported at "<p copyWithState=\"$a\">'
            - "after the load (variant 2): s2 shows"
            - 'after the load (variant 2): unexpected error cells-unsupported at "<p copyWithState=\"$a\">'
            - "after step 1 (reload) (variant 2): s2 shows"
            - 'after step 1 (reload) (variant 2): unexpected error cells-unsupported at "<p copyWithState=\"$a\">'
```

```yaml case
name: the child written in a copyWithState of a paragraph, a section or a group keeps its value when the reader has worked elsewhere and the page is loaded again
principle: SAVING-2.1
variants: [1, 2, 3]
doenetML: |
    <mathInput name="mi"/>
    <p name="a"><selectFromSequence name="x" to="1000" numToSelect="2"/></p><p name="a2" copyWithState="$a"><selectFromSequence name="z" to="1000" numToSelect="2"/></p>
    <section name="b"><p><selectFromSequence name="x" to="1000" numToSelect="2"/></p></section><section name="b2" copyWithState="$b"><p><selectFromSequence name="z" to="1000" numToSelect="2"/></p></section>
    <group name="c"><p><selectFromSequence name="x" to="1000" numToSelect="2"/></p></group><group name="c2" copyWithState="$c"><p><selectFromSequence name="z" to="1000" numToSelect="2"/></p></group>
    <p name="q">$mi|$a.x|$a2.x|$a2.z|$b.x|$b2.x|$b2.z|$c.x|$c2.x|$c2.z</p>
expect: { showsOf: [{ name: q, shows: "＿|«a1», «a2»|«a1», «a2»|«b1», «b2»|«c1», «c2»|«c1», «c2»|«d1», «d2»|«e1», «e2»|«e1», «e2»|«f1», «f2»" }] }
steps:
    - { do: typeMath, name: mi, value: "y", expect: { showsOf: &saved [{ name: q, shows: "y|«a1», «a2»|«a1», «a2»|«b1», «b2»|«c1», «c2»|«c1», «c2»|«d1», «d2»|«e1», «e2»|«e1», «e2»|«f1», «f2»" }] } }
    - { do: reload, expect: { showsOf: *saved } }
```

```yaml case
name: a copyWithState of a group keeps the choices in groups in divs in it, one hidden too, a selection, a shuffle and a select
variants: [1, 2, 3]
doenetML: |
    <group name="a"><div><group><p>|<selectFromSequence to="1000" numToSelect="2"/>|</p></group></div></group><group copyWithState="$a"/>
    <group name="b"><div><group><div><group><selectFromSequence to="1000" numToSelect="2"/>|</group></div></group></div></group><group copyWithState="$b"/>
    <group name="c"><div><group><shuffle><p>1</p><p>2</p><p>3</p><p>4</p><p>5</p><p>6</p><p>7</p></shuffle>|</group></div></group><group copyWithState="$c"/>
    <group name="d"><div><group><select numToSelect="4">a b c d e f g h</select>|</group></div></group><group copyWithState="$d"/>
    <group name="e"><div><group hide><selectFromSequence name="n" to="1000" numToSelect="2"/></group></div></group><group name="e2" copyWithState="$e"/>
    <p>$e.n|$e2.n|</p>
expect: { shows: "|«a»||«a»| «b»|«b»| «c»|«c»| «d»|«d»| «e»|«e»|" }
```

```yaml case
name: a copyWithState of a group keeps what a select in a group in a div in it picks, in a document of unique variants
variants: [1, 2, 3]
doenetML: |
    <setup><variantControl uniqueVariants/></setup>
    <group name="g"><div><group><select numToSelect="4">a b c d e f g h</select>|</group></div></group><group copyWithState="$g"/>
expect: { shows: "«a»|«a»|" }
```

```yaml case
name: a copyWithState keeps the number drawn in the option a select picks, in a group, in divs, in a repeat and in a picked option of another select, and as the select itself
variants: [1, 2, 3]
doenetML: |
    <group name="a"><div>|<select><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option></select></div></group><group copyWithState="$a"/>
    <group name="b"><div><div>|<select><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option></select></div></div></group><group copyWithState="$b"/>
    <group name="c"><div><repeatForSequence to="1">|<select><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option></select></repeatForSequence></div></group><group copyWithState="$c"/>
    <group name="d"><div>|<select><option><div><select><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option></select></div></option><option><div><select><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option></select></div></option></select></div></group><group copyWithState="$d"/>
    <group name="e">|<select><option><div><select><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option></select></div></option><option><div><select><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option></select></div></option></select></group><group copyWithState="$e"/>
    <select name="f"><option><div>|<select><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option></select></div></option><option><div>|<select><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option><option><p><selectFromSequence to="1000" numToSelect="2"/></p></option></select></div></option></select><select copyWithState="$f"/>
expect: { shows: "|«a»|«a» |«b»|«b» |«c»|«c» |«d»|«d» |«e»|«e» |«f»|«f»" }
```

```yaml case
name: a child written in a copyWithState of a group draws a value of its own, not one of the source's, which a copyWithState of that copy keeps, the same on another load in the variant and another in another variant (two numbers of a thousand each, so a repeat by chance is negligible)
principle: CHOICES-1.6
doenetML: |
    <p name="a"><group name="g"><selectFromSequence to="1000" numToSelect="2"/>|<selectFromSequence to="1000" numToSelect="2"/></group></p>
    <p name="b"><group name="g2" copyWithState="$g">|<selectFromSequence name="z" to="1000" numToSelect="2"/></group></p>
    <p name="c"><group name="g3" copyWithState="$g2"/></p>
    <p name="d">$g2.z</p>
expect:
    showsOf: &own
        - { name: a, shows: "«x»|«y»" }
        - { name: b, shows: "«x»|«y»|«z»" }
        - { name: c, shows: "«x»|«y»|«z»" }
        - { name: d, shows: "«≠x»" }
        - { name: d, shows: "«≠y»" }
steps:
    - { do: load, expect: { showsOf: *own } }
    - do: load
      variant: 2
      expect:
          showsOf:
              - { name: a, shows: "«x2»|«y2»" }
              - { name: b, shows: "«x2»|«y2»|«z2»" }
              - { name: c, shows: "«x2»|«y2»|«z2»" }
              - { name: d, shows: "«≠z»" }
              - { name: d, shows: "«≠x2»" }
              - { name: d, shows: "«≠y2»" }
```

```yaml case
name: a copyWithState of a conditional keeps the number drawn in what it shows, through a reload
variants: [1, 2, 3]
doenetML: |
    <conditionalContent name="c" condition="true"><selectFromSequence name="n" to="1000" numToSelect="2"/></conditionalContent>|<conditionalContent name="c2" copyWithState="$c"/>
expect: { shows: "«a»|«a»" }
steps:
    - { do: reload, expect: { shows: "«a»|«a»" } }
```

```yaml case
name: a child written in a copyWithState of a group keeps its own value through a reload after the reader worked in the group and in the copy
principle: COPIES-1.2
variants: [1, 2]
doenetML: |
    <p name="a"><group name="g"><selectFromSequence to="1000" numToSelect="2"/>|<mathInput name="mi" prefill="1"/></group></p>
    <p name="b"><group name="g2" copyWithState="$g">|<selectFromSequence name="z" to="1000" numToSelect="2"/></group></p>
    <p name="d">$g2.z</p>
expect: { showsOf: [{ name: a, shows: "«x»|[1]" }, { name: b, shows: "«x»|[1]|«z»" }, { name: d, shows: "«≠x»" }] }
steps:
    - { do: typeMath, name: g.mi, value: "5", expect: { showsOf: [{ name: a, shows: "«x»|[5]" }, { name: b, shows: "«x»|[1]|«z»" }] } }
    - { do: typeMath, name: g2.mi, value: "7", expect: { showsOf: &worked [{ name: a, shows: "«x»|[5]" }, { name: b, shows: "«x»|[7]|«z»" }] } }
    - { do: reload, expect: { showsOf: *worked } }
```

```yaml case
name: a copyWithState of a group keeps the numbers drawn in a repeat in it, in groups, in nested repeats, and in a repeat over numbers drawn in each iteration
variants: [1, 2, 3]
doenetML: |
    <p name="a"><group name="g"><repeatForSequence name="r" to="2"><group><selectFromSequence to="1000" numToSelect="2"/>;</group></repeatForSequence></group></p><p name="a2"><group copyWithState="$g"/></p>
    <group name="h"><div name="d"><repeatForSequence name="r" to="2"><repeatForSequence name="q" to="2"><group><selectFromSequence to="1000" numToSelect="2"/>;</group></repeatForSequence></repeatForSequence></div></group><group name="h2" copyWithState="$h"/>
    <p name="b"><group name="k"><repeat name="r" for="1 2"><repeat name="i" for="a b"><selectFromSequence to="1000" numToSelect="2"/>;</repeat></repeat></group></p><p name="b2"><group copyWithState="$k"/></p>
    <p name="c"><group name="l"><repeat name="r" for="1 2"><selectFromSequence name="m" to="9" numToSelect="2"/>:<repeat name="i" for="$m"><selectFromSequence to="1000" numToSelect="2"/>;</repeat></repeat></group></p><p name="c2"><group copyWithState="$l"/></p>
    <group name="m"><div name="d"><repeatForSequence name="r" to="2"><group><selectFromSequence to="1000" numToSelect="2"/>;</group></repeatForSequence></div></group><group name="m2" copyWithState="$m"/>
expect:
    showsOf:
        - { name: a, shows: "«a»;, «b»;" }
        - { name: a2, shows: "«a»;, «b»;" }
        - { name: h.d, shows: "«c»;, «d»;, «e»;, «f»;" }
        - { name: h2.d, shows: "«c»;, «d»;, «e»;, «f»;" }
        - { name: b, shows: "«g»;, «h»;, «i»;, «j»;" }
        - { name: b2, shows: "«g»;, «h»;, «i»;, «j»;" }
        - { name: c, shows: "«k»:«l»;, «m»;, «n»:«o»;, «p»;" }
        - { name: c2, shows: "«k»:«l»;, «m»;, «n»:«o»;, «p»;" }
        - { name: m.d, shows: "«q»;, «r»;" }
        - { name: m2.d, shows: "«q»;, «r»;" }
```

```yaml case
name: a copyWithState of a repeat or a repeatForSequence keeps the number drawn in each iteration, in a group in its template or not
variants: [1, 2]
doenetML: |
    <p name="a"><repeatForSequence name="r" to="2"><group><selectFromSequence name="n" to="1000" numToSelect="2"/>;</group></repeatForSequence></p><p name="a2"><repeatForSequence copyWithState="$r"/></p>
    <p name="b"><repeat name="s" for="1 2"><group><selectFromSequence name="n" to="1000" numToSelect="2"/>;</group></repeat></p><p name="b2"><repeat copyWithState="$s"/></p>
    <p name="c"><repeat name="t" for="a b c" valueName="v"><selectFromSequence to="1000" numToSelect="2"/>;</repeat></p><p name="c2"><repeat copyWithState="$t"/></p>
    <p name="d">$r[2].n</p><p name="e">$s[2].n</p>
expect:
    showsOf:
        - { name: a, shows: "«a»;, «b»;" }
        - { name: a2, shows: "«a»;, «b»;" }
        - { name: d, shows: "«≠a»" }
        - { name: b, shows: "«c»;, «d»;" }
        - { name: b2, shows: "«c»;, «d»;" }
        - { name: e, shows: "«≠c»" }
        - { name: c, shows: "«e»;, «f»;, «g»;" }
        - { name: c2, shows: "«e»;, «f»;, «g»;" }
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, so a2, b2 and c2 show an error"
        fails:
            - "after the load (variant 1): a2 shows"
            - "after the load (variant 1): b2 shows"
            - "after the load (variant 1): c2 shows"
            - 'after the load (variant 1): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"/>"'
            - 'after the load (variant 1): unexpected error cells-banned at "<repeat copyWithState=\"$s\"/>"'
            - 'after the load (variant 1): unexpected error cells-banned at "<repeat copyWithState=\"$t\"/>"'
            - "after the load (variant 2): a2 shows"
            - "after the load (variant 2): b2 shows"
            - "after the load (variant 2): c2 shows"
            - 'after the load (variant 2): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$r\"/>"'
            - 'after the load (variant 2): unexpected error cells-banned at "<repeat copyWithState=\"$s\"/>"'
            - 'after the load (variant 2): unexpected error cells-banned at "<repeat copyWithState=\"$t\"/>"'
```

```yaml case
name: a child written in a copyWithState of a repeat draws a value of its own in each iteration, none of them the source's, the same on another load in the variant and through a reload, and another in another variant (two numbers of a thousand each, so a repeat by chance is negligible)
principle: CHOICES-1.6
doenetML: |
    <p name="a"><repeat name="r" for="1 2"><selectFromSequence to="1000" numToSelect="2"/>;</repeat></p><p name="a2"><repeat name="r2" copyWithState="$r"><selectFromSequence name="m" to="1000" numToSelect="2"/>;</repeat></p><p name="am">$r2[1].m</p><p name="an">$r2[2].m</p>
    <p name="b"><repeat name="s" for="1 2"><group><selectFromSequence to="1000" numToSelect="2"/>;</group></repeat></p><p name="b2"><repeat name="s2" copyWithState="$s"><selectFromSequence name="m" to="1000" numToSelect="2"/>;</repeat></p><p name="bm">$s2[1].m</p><p name="bn">$s2[2].m</p>
    <p name="c"><repeatForSequence name="t" to="2"><selectFromSequence to="1000" numToSelect="2"/>;</repeatForSequence></p><p name="c2"><repeatForSequence name="t2" copyWithState="$t"><selectFromSequence name="m" to="1000" numToSelect="2"/>;</repeatForSequence></p><p name="cm">$t2[1].m</p><p name="cn">$t2[2].m</p>
    <p name="d"><repeatForSequence name="u" to="2"><group><selectFromSequence to="1000" numToSelect="2"/>;</group></repeatForSequence></p><p name="d2"><repeatForSequence name="u2" copyWithState="$u"><selectFromSequence name="m" to="1000" numToSelect="2"/>;</repeatForSequence></p><p name="dm">$u2[1].m</p><p name="dn">$u2[2].m</p>
expect:
    showsOf: &added
        - { name: a, shows: "«a1»;, «a2»;" }
        - { name: a2, shows: "«a1»;«am»;, «a2»;«an»;" }
        - { name: am, shows: "«≠a1»" }
        - { name: am, shows: "«≠a2»" }
        - { name: an, shows: "«≠a1»" }
        - { name: an, shows: "«≠a2»" }
        - { name: an, shows: "«≠am»" }
        - { name: b, shows: "«b1»;, «b2»;" }
        - { name: b2, shows: "«b1»;«bm»;, «b2»;«bn»;" }
        - { name: bm, shows: "«≠b1»" }
        - { name: bm, shows: "«≠b2»" }
        - { name: bn, shows: "«≠b1»" }
        - { name: bn, shows: "«≠b2»" }
        - { name: bn, shows: "«≠bm»" }
        - { name: c, shows: "«c1»;, «c2»;" }
        - { name: c2, shows: "«c1»;«cm»;, «c2»;«cn»;" }
        - { name: cm, shows: "«≠c1»" }
        - { name: cm, shows: "«≠c2»" }
        - { name: cn, shows: "«≠c1»" }
        - { name: cn, shows: "«≠c2»" }
        - { name: cn, shows: "«≠cm»" }
        - { name: d, shows: "«d1»;, «d2»;" }
        - { name: d2, shows: "«d1»;«dm»;, «d2»;«dn»;" }
        - { name: dm, shows: "«≠d1»" }
        - { name: dm, shows: "«≠d2»" }
        - { name: dn, shows: "«≠d1»" }
        - { name: dn, shows: "«≠d2»" }
        - { name: dn, shows: "«≠dm»" }
steps:
    - { do: reload, expect: { showsOf: *added } }
    - { do: load, expect: { showsOf: *added } }
    - do: load
      variant: 2
      expect:
          showsOf:
              - { name: am, shows: "«≠am»" }
              - { name: bm, shows: "«≠bm»" }
              - { name: cm, shows: "«≠cm»" }
              - { name: dm, shows: "«≠dm»" }
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, so a2, b2, c2 and d2 show an error, and am to dn, read from it, show nothing"
        fails:
            - "after the load: a2 shows"
            - "after the load: an shows"
            - "after the load: b2 shows"
            - "after the load: bn shows"
            - "after the load: c2 shows"
            - "after the load: cn shows"
            - "after the load: d2 shows"
            - "after the load: dn shows"
            - 'after the load: unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\">'
            - 'after the load: unexpected error cells-banned at "<repeat name=\"s2\" copyWithState=\"$s\">'
            - 'after the load: unexpected error cells-banned at "<repeatForSequence name=\"t2\" copyWithState=\"$t\">'
            - 'after the load: unexpected error cells-banned at "<repeatForSequence name=\"u2\" copyWithState=\"$u\">'
            - "after step 1 (reload): a2 shows"
            - "after step 1 (reload): an shows"
            - "after step 1 (reload): b2 shows"
            - "after step 1 (reload): bn shows"
            - "after step 1 (reload): c2 shows"
            - "after step 1 (reload): cn shows"
            - "after step 1 (reload): d2 shows"
            - "after step 1 (reload): dn shows"
            - 'after step 1 (reload): unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\">'
            - 'after step 1 (reload): unexpected error cells-banned at "<repeat name=\"s2\" copyWithState=\"$s\">'
            - 'after step 1 (reload): unexpected error cells-banned at "<repeatForSequence name=\"t2\" copyWithState=\"$t\">'
            - 'after step 1 (reload): unexpected error cells-banned at "<repeatForSequence name=\"u2\" copyWithState=\"$u\">'
            - "after step 2 (load): a2 shows"
            - "after step 2 (load): an shows"
            - "after step 2 (load): b2 shows"
            - "after step 2 (load): bn shows"
            - "after step 2 (load): c2 shows"
            - "after step 2 (load): cn shows"
            - "after step 2 (load): d2 shows"
            - "after step 2 (load): dn shows"
            - 'after step 2 (load): unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\">'
            - 'after step 2 (load): unexpected error cells-banned at "<repeat name=\"s2\" copyWithState=\"$s\">'
            - 'after step 2 (load): unexpected error cells-banned at "<repeatForSequence name=\"t2\" copyWithState=\"$t\">'
            - 'after step 2 (load): unexpected error cells-banned at "<repeatForSequence name=\"u2\" copyWithState=\"$u\">'
            - "after step 3 (load): am shows"
            - "after step 3 (load): bm shows"
            - "after step 3 (load): cm shows"
            - "after step 3 (load): dm shows"
            - 'after step 3 (load): unexpected error cells-banned at "<repeat name=\"r2\" copyWithState=\"$r\">'
            - 'after step 3 (load): unexpected error cells-banned at "<repeat name=\"s2\" copyWithState=\"$s\">'
            - 'after step 3 (load): unexpected error cells-banned at "<repeatForSequence name=\"t2\" copyWithState=\"$t\">'
            - 'after step 3 (load): unexpected error cells-banned at "<repeatForSequence name=\"u2\" copyWithState=\"$u\">'
```

```yaml case
name: a copyWithState of a repeat keeps, in order, the numbers drawn in a repeat in it, in a group or not, in one in that, and in one over numbers drawn in the iteration, through a reload, and other numbers in another variant (eight numbers of a thousand, so a repeat by chance is negligible)
doenetML: |
    <p name="a"><repeat name="r" for="1 2"><repeat for="a b"><selectFromSequence to="1000" numToSelect="2"/>;</repeat></repeat></p><p name="a2"><repeat copyWithState="$r"/></p>
    <p name="b"><repeat name="s" for="1 2"><repeat for="a b"><group><selectFromSequence to="1000" numToSelect="2"/>;</group></repeat></repeat></p><p name="b2"><repeat copyWithState="$s"/></p>
    <p name="c"><repeat name="t" for="1 2"><group><repeat for="a b"><selectFromSequence to="1000" numToSelect="2"/>;</repeat></group></repeat></p><p name="c2"><repeat copyWithState="$t"/></p>
    <p name="d"><repeatForSequence name="u" to="2"><repeat for="a b"><selectFromSequence to="1000" numToSelect="2"/>;</repeat></repeatForSequence></p><p name="d2"><repeatForSequence copyWithState="$u"/></p>
    <p name="e"><repeat name="v" for="1 2"><repeat for="a b"><repeat for="x y"><selectFromSequence to="1000" numToSelect="2"/>;</repeat></repeat></repeat></p><p name="e2"><repeat copyWithState="$v"/></p>
    <p name="f"><repeat name="w" for="1 2"><selectFromSequence name="m" to="9" numToSelect="2"/>:<repeat for="$m"><selectFromSequence to="1000" numToSelect="2"/>;</repeat></repeat></p><p name="f2"><repeat copyWithState="$w"/></p>
expect:
    showsOf: &nested
        - { name: a, shows: "«a»" }
        - { name: a2, shows: "«a»" }
        - { name: b, shows: "«b»" }
        - { name: b2, shows: "«b»" }
        - { name: c, shows: "«c»" }
        - { name: c2, shows: "«c»" }
        - { name: d, shows: "«d»" }
        - { name: d2, shows: "«d»" }
        - { name: e, shows: "«e»" }
        - { name: e2, shows: "«e»" }
        - { name: f, shows: "«f»" }
        - { name: f2, shows: "«f»" }
steps:
    - { do: reload, expect: { showsOf: *nested } }
    - do: load
      variant: 2
      expect:
          showsOf:
              - { name: a, shows: "«≠a»" }
              - { name: a, shows: "«a3»" }
              - { name: a2, shows: "«a3»" }
              - { name: b, shows: "«≠b»" }
              - { name: b, shows: "«b3»" }
              - { name: b2, shows: "«b3»" }
              - { name: c, shows: "«≠c»" }
              - { name: c, shows: "«c3»" }
              - { name: c2, shows: "«c3»" }
              - { name: d, shows: "«≠d»" }
              - { name: d, shows: "«d3»" }
              - { name: d2, shows: "«d3»" }
              - { name: e, shows: "«≠e»" }
              - { name: e, shows: "«e3»" }
              - { name: e2, shows: "«e3»" }
              - { name: f, shows: "«≠f»" }
              - { name: f, shows: "«f3»" }
              - { name: f2, shows: "«f3»" }
expectedFailures:
    cells:
        ref: "ADR 0128"
        reason: "accepted divergence: a copyWithState of a repeat is refused, so a2 to f2 show an error"
        fails:
            - "after the load: a2 shows"
            - "after the load: b2 shows"
            - "after the load: c2 shows"
            - "after the load: d2 shows"
            - "after the load: e2 shows"
            - "after the load: f2 shows"
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$r\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$s\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$t\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeatForSequence copyWithState=\"$u\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$v\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$w\"/>"'
            - "after step 1 (reload): a2 shows"
            - "after step 1 (reload): b2 shows"
            - "after step 1 (reload): c2 shows"
            - "after step 1 (reload): d2 shows"
            - "after step 1 (reload): e2 shows"
            - "after step 1 (reload): f2 shows"
            - 'after step 1 (reload): unexpected error cells-banned at "<repeat copyWithState=\"$r\"/>"'
            - 'after step 1 (reload): unexpected error cells-banned at "<repeat copyWithState=\"$s\"/>"'
            - 'after step 1 (reload): unexpected error cells-banned at "<repeat copyWithState=\"$t\"/>"'
            - 'after step 1 (reload): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$u\"/>"'
            - 'after step 1 (reload): unexpected error cells-banned at "<repeat copyWithState=\"$v\"/>"'
            - 'after step 1 (reload): unexpected error cells-banned at "<repeat copyWithState=\"$w\"/>"'
            - "after step 2 (load): a2 shows"
            - "after step 2 (load): b2 shows"
            - "after step 2 (load): c2 shows"
            - "after step 2 (load): d2 shows"
            - "after step 2 (load): e2 shows"
            - "after step 2 (load): f2 shows"
            - 'after step 2 (load): unexpected error cells-banned at "<repeat copyWithState=\"$r\"/>"'
            - 'after step 2 (load): unexpected error cells-banned at "<repeat copyWithState=\"$s\"/>"'
            - 'after step 2 (load): unexpected error cells-banned at "<repeat copyWithState=\"$t\"/>"'
            - 'after step 2 (load): unexpected error cells-banned at "<repeatForSequence copyWithState=\"$u\"/>"'
            - 'after step 2 (load): unexpected error cells-banned at "<repeat copyWithState=\"$v\"/>"'
            - 'after step 2 (load): unexpected error cells-banned at "<repeat copyWithState=\"$w\"/>"'
```

```yaml case
name: a copyWithState of a sampler keeps its draws, beside it and in a section, and a copy's own draws stay too, through a reload
principle: [COPIES-1.1, CHOICES-1.1]
variants: [1, 2, 3]
doenetML: |
    <p name="a"><sampleRandomNumbers name="s" numSamples="3"/></p><p name="aw"><sampleRandomNumbers copyWithState="$s"/></p><p name="ac"><sampleRandomNumbers copy="$s"/></p><section><p name="as"><sampleRandomNumbers copyWithState="$s"/></p></section>
    <p name="b"><samplePrimeNumbers name="t" numSamples="3" to="100000"/></p><p name="bw"><samplePrimeNumbers copyWithState="$t"/></p><p name="bc"><samplePrimeNumbers copy="$t"/></p><section><p name="bs"><samplePrimeNumbers copyWithState="$t"/></p></section>
    <p name="c"><sampleMultivariateRandomNumber name="u" type="hypergeometric" numInCategories="1000 1000 1000" numDraws="100"/></p><p name="cw"><sampleMultivariateRandomNumber copyWithState="$u"/></p><p name="cc"><sampleMultivariateRandomNumber copy="$u"/></p><section><p name="cs"><sampleMultivariateRandomNumber copyWithState="$u"/></p></section>
    <p name="n">$s.numItems $t.numItems $u.numItems</p>
expect:
    showsOf: &sampled
        - { name: a, shows: "«a»" }
        - { name: aw, shows: "«a»" }
        - { name: as, shows: "«a»" }
        - { name: ac, shows: "«≠a»" }
        - { name: ac, shows: "«ac»" }
        - { name: b, shows: "«b»" }
        - { name: bw, shows: "«b»" }
        - { name: bs, shows: "«b»" }
        - { name: bc, shows: "«≠b»" }
        - { name: bc, shows: "«bc»" }
        - { name: c, shows: "«c»" }
        - { name: cw, shows: "«c»" }
        - { name: cs, shows: "«c»" }
        - { name: cc, shows: "«cc»" }
        - { name: n, shows: "3 3 3" }
steps:
    - { do: reload, expect: { showsOf: *sampled } }
```

```yaml case
name: a copyWithState of a sampler whose count, exclusions, range or number drawn from a group written after it gives, and an extend of one, show its draws, which a reload keeps
principle: [CHOICES-1.1, SAVING-2.1, REFERENCES-1.9]
doenetML: |
    <p name="a"><sampleRandomNumbers name="s" numSamples="$g.k"/></p><p name="aw"><sampleRandomNumbers copyWithState="$s"/></p><p name="ae"><sampleRandomNumbers extend="$s"/></p>
    <p name="b"><sampleRandomNumbers name="t" numSamples="$g.h.k2"/></p><p name="bw"><sampleRandomNumbers copyWithState="$t"/></p>
    <p name="c"><sampleRandomNumbers name="u" numSamples="3" type="discreteUniform" from="1" to="3" exclude="$g.out"/></p><p name="cw"><sampleRandomNumbers copyWithState="$u"/></p>
    <p name="c2"><sampleRandomNumbers name="u2" numSamples="3" type="discreteUniform" from="1" to="1000" exclude="$g.out"/></p><p name="c2w"><sampleRandomNumbers copyWithState="$u2"/></p>
    <p name="d"><sampleRandomNumbers name="v" numSamples="2" from="$g.lo" to="$g.hi"/></p><p name="dw"><sampleRandomNumbers copyWithState="$v"/></p>
    <p name="e"><samplePrimeNumbers name="w" numSamples="2" from="$g.plo" to="$g.phi"/></p><p name="ew"><samplePrimeNumbers copyWithState="$w"/></p>
    <p name="f"><sampleMultivariateRandomNumber name="x" type="hypergeometric" numInCategories="1000 1000 1000" numDraws="$g.m"/></p><p name="fw"><sampleMultivariateRandomNumber copyWithState="$x"/></p>
    <group name="g"><number name="k">2</number><group name="h"><number name="k2">3</number></group><list name="out" type="number">1 2</list><number name="lo">1000</number><number name="hi">1001</number><number name="plo">100000</number><number name="phi">100100</number><number name="m">100</number></group>
    <p name="n">$s.numItems $t.numItems $v.numItems $w.numItems <sum>$x</sum></p>
    <p name="r"><boolean><min>$v</min> >= 1000 and <max>$v</max> &lt;= 1001</boolean> <boolean><min>$w</min> >= 100000 and <max>$w</max> &lt;= 100100</boolean></p>
expect:
    showsOf: &later
        - { name: a, shows: "«a»" }
        - { name: aw, shows: "«a»" }
        - { name: ae, shows: "«a»" }
        - { name: b, shows: "«b»" }
        - { name: bw, shows: "«b»" }
        - { name: c, shows: "3, 3, 3" }
        - { name: cw, shows: "3, 3, 3" }
        - { name: c2, shows: "«c»" }
        - { name: c2w, shows: "«c»" }
        - { name: d, shows: "«d»" }
        - { name: dw, shows: "«d»" }
        - { name: e, shows: "«e»" }
        - { name: ew, shows: "«e»" }
        - { name: f, shows: "«f»" }
        - { name: fw, shows: "«f»" }
        - { name: n, shows: "2 3 2 2 100" }
        - { name: r, shows: "true true" }
steps:
    - { do: reload, expect: { showsOf: *later } }
```

```yaml case
name: a copyWithState of a sampler whose count a conditional written after it gives, in a group or not, shows its draws, which a reload keeps
principle: [CHOICES-1.1, SAVING-2.1]
doenetML: |
    <p name="a"><sampleRandomNumbers name="s" numSamples="$cc.k"/></p><p name="aw"><sampleRandomNumbers copyWithState="$s"/></p>
    <p name="b"><sampleRandomNumbers name="t" numSamples="$g.dd.k"/></p><p name="bw"><sampleRandomNumbers copyWithState="$t"/></p>
    <conditionalContent name="cc"><case condition="true"><number name="k">2</number></case></conditionalContent>
    <group name="g"><conditionalContent name="dd"><case condition="true"><number name="k">3</number></case></conditionalContent></group>
    <p name="n">$s.numItems $t.numItems</p>
expect:
    showsOf: &conditional
        - { name: a, shows: "«a»" }
        - { name: aw, shows: "«a»" }
        - { name: b, shows: "«b»" }
        - { name: bw, shows: "«b»" }
        - { name: n, shows: "2 3" }
steps:
    - { do: reload, expect: { showsOf: *conditional } }
expectedFailures:
    cells:
        ref: "#3011"
        reason: "a copyWithState of a sampler whose numSamples comes from what a <conditionalContent> shows is refused, though its source draws, so aw and bw show an error"
        fails:
            - "after the load: aw shows"
            - "after the load: bw shows"
            - 'after the load: unexpected error cells-banned at "<sampleRandomNumbers copyWithState=\"$s\"/>"'
            - 'after the load: unexpected error cells-banned at "<sampleRandomNumbers copyWithState=\"$t\"/>"'
            - "after step 1 (reload): aw shows"
            - "after step 1 (reload): bw shows"
            - 'after step 1 (reload): unexpected error cells-banned at "<sampleRandomNumbers copyWithState=\"$s\"/>"'
            - 'after step 1 (reload): unexpected error cells-banned at "<sampleRandomNumbers copyWithState=\"$t\"/>"'
```

```yaml case
name: a copyWithState of a sampler whose type a text written after it gives shows its draws, which a reload keeps
principle: [CHOICES-1.1, SAVING-2.1]
doenetML: |
    <p name="a"><sampleRandomNumbers name="s" numSamples="2" type="$g.t" mean="1000"/></p><p name="aw"><sampleRandomNumbers copyWithState="$s"/></p>
    <group name="g"><text name="t">gaussian</text></group>
    <p name="n">$s.numItems <boolean><min>$s</min> > 990 and <max>$s</max> &lt; 1010</boolean></p>
expect:
    showsOf: &typed
        - { name: a, shows: "«a»" }
        - { name: aw, shows: "«a»" }
        - { name: n, shows: "2 true" }
steps:
    - { do: reload, expect: { showsOf: *typed } }
expectedFailures:
    cells:
        ref: "#3010"
        reason: "a type written with a reference is refused, so nothing is drawn and n shows no draws"
        fails:
            - "after the load: n shows"
            - 'after the load: unexpected error doenet-e0090 at "type=\"$g.t\""'
            - "after step 1 (reload): n shows"
            - 'after step 1 (reload): unexpected error doenet-e0090 at "type=\"$g.t\""'
```

```yaml case
name: a copyWithState of a sampler of numbers or of primes whose numSamples is 2.5 shows its three draws
principle: sampleRandomNumbers.num-samples
doenetML: |
    <p name="a"><sampleRandomNumbers name="s" numSamples="2.5"/></p><p name="aw"><sampleRandomNumbers copyWithState="$s"/></p>
    <p name="b"><samplePrimeNumbers name="t" numSamples="2.5" to="100000"/></p><p name="bw"><samplePrimeNumbers copyWithState="$t"/></p>
    <p name="n">$s.numItems $t.numItems</p>
expect:
    showsOf:
        - { name: a, shows: "«a»" }
        - { name: aw, shows: "«a»" }
        - { name: b, shows: "«b»" }
        - { name: bw, shows: "«b»" }
        - { name: n, shows: "3 3" }
expectedFailures:
    cells:
        ref: "#3937"
        reason: "a numSamples that isn't a whole number is refused, on the source and on its copy, so n shows no draws"
        fails:
            - "after the load: n shows"
            - 'after the load: unexpected error cells-bad-attribute-value at "numSamples=\"2.5\""'
            - 'after the load: unexpected error cells-bad-attribute-value at "<sampleRandomNumbers copyWithState=\"$s\"/>"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<samplePrimeNumbers copyWithState=\"$t\"/>"'
```

## References in a copy

### COPIES-1.4: references inside a copy to the copied part name the copy's counterpart

**Rule.** A reference in copied content whose referent is inside the copied part names the copy's
counterpart, however it is spelled: `$mi`, and `$P.h` inside a copy of `P`, alike. It stays live,
so the copy's parts follow each other as the source's do.

**Examples.**
| Written | Result |
|---|---|
| `<group name="g"><mathInput name="mi" prefill="1"/><p>$mi</p></group><group copy="$g" name="gc"/>` | shows `[1] 1 [1] 1`. Type `7` in `gc.mi`: `[1] 1 [7] 7` |
| `<p name="P"><mathInput name="h" prefill="1"/> $P.h</p><p copy="$P" name="c"/>` | shows `[1] 1 [1] 1`. Type `7` in `c.h`: `[1] 1 [7] 7` |

**Exceptions.** A referent outside the copied part: COPIES-1.6. A reference written in an attribute
on the copy tag itself resolves where the copy is written: NAMES-1.5.

**Related.** COPIES-1.6, COPIES-1.13, REFERENCES-1.8, NAMES-1.4.

**Status.** Holds.

**Cases.**

```yaml case
name: a reference inside a copy to the copied part names the copy's counterpart, and the source's its own
doenetML: <group name="g"><mathInput name="mi" prefill="1"/><p>$mi</p></group><group copy="$g" name="gc"/>
expect: { shows: "[1] 1 [1] 1" }
steps:
    - { do: typeMath, name: gc.mi, value: "7", expect: { shows: "[1] 1 [7] 7" } }
    - { do: typeMath, name: g.mi, value: "3", expect: { shows: "[3] 3 [7] 7" } }
```

```yaml case
name: an answer inside a copy grades the copy's own input
doenetML: <group name="g"><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></group><group copy="$g" name="gc"/><p>$g.a.creditAchieved $gc.a.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - do: typeMath
      name: gc.a.mi
      value: x
      expect: { shows: "[answer] [answer] 0 0" }
    - { do: submit, name: gc.a, expect: { shows: "[answer] [answer] 0 1" } }
    - do: typeMath
      name: g.a.mi
      value: y
      expect: { shows: "[answer] [answer] 0 1" }
    - { do: submit, name: g.a, expect: { shows: "[answer] [answer] 0 1" } }
```

```yaml case
name: a conditional inside a copy decides its case from the copy's own input
doenetML: |
    <section name="sec"><booleanInput name="b"/><conditionalContent><case condition="$b">yes</case><else><text>no</text></else></conditionalContent></section>
    <section copy="$sec" name="sec2"/>
expect: { shows: "[false] no [false] no" }
steps:
    - { do: setBoolean, name: sec.b, value: true, expect: { shows: "[true] yes [false] no" } }
    - { do: setBoolean, name: sec2.b, value: true, expect: { shows: "[true] yes [true] yes" } }
    - { do: setBoolean, name: sec.b, value: false, expect: { shows: "[false] no [true] yes" } }
```

```yaml case
name: "through the source's own name too: the rule goes by referent, not spelling"
doenetML: <p name="P"><mathInput name="h" prefill="1"/> $P.h</p><p copy="$P" name="c"/>
expect: { shows: "[1] 1 [1] 1" }
steps:
    - do: typeMath
      name: c.h
      value: "7"
      expect: { shows: "[1] 1 [7] 7" }
    - do: typeMath
      name: h
      value: "3"
      expect: { shows: "[3] 3 [7] 7" }
```

```yaml case
name: a reference to something outside the copied part stays live
doenetML: <mathInput name="n" prefill="1"/><p name="p">$n</p><p copy="$p"/>
expect: { shows: "[1] 1 1" }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] 2 2" }
```

```yaml case
name: a label with a for in a copied group labels the copied input
doenetML: <setup><group name="g"><label for="$ti">M</label><textInput name="ti"/></group></setup><group copy="$g"/>
expect: { shows: "M []", accessibility: [] }
```

```yaml case
name: a reference inside a list by the list's own name names the copy's counterpart in a copy of the list
doenetML: |
    <list name="l" type="math"><math name="h">1</math><math>$l.h</math></list>
    <list name="c" copy="$l"/>
    <mathInput name="mc" bindValueTo="$c.h"/><mathInput name="ml" bindValueTo="$l.h"/>
expect: { shows: "1, 1 1, 1 [1][1]" }
steps:
    - { do: typeMath, name: mc, value: "7", expect: { shows: "1, 1 7, 7 [7][1]" } }
    - { do: typeMath, name: ml, value: "3", expect: { shows: "3, 3 7, 7 [7][3]" } }
expectedFailures:
    cells:
        ref: "#4438"
        reason: "$c.h names the source's h, not the copy's own counterpart, so a value typed into either reaches both"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: a copy of a list of each type follows the references in it
doenetML: |
    <mathInput name="mi" prefill="1"/><booleanInput name="bi"/>
    <setup><list name="bl" type="boolean">$bi true</list><list name="il" type="interval">($mi, 5) [2,3]</list><list name="pl" type="point">($mi, 2) (3,4)</list><list name="vl" type="vector">($mi, 2)</list><list name="tl" type="math">($mi, 9)</list></setup>
    <p><list copy="$bl"/> | <list copy="$il"/> | <list copy="$pl"/> | <list copy="$vl"/> | <list copy="$tl"/></p>
expect: { shows: "[1][false] false, true | (1, 5), [2, 3] | (1, 2), (3, 4) | (1, 2) | (1, 9)" }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { shows: "[7][false] false, true | (7, 5), [2, 3] | (7, 2), (3, 4) | (7, 2) | (7, 9)" } }
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[7][true] true, true | (7, 5), [2, 3] | (7, 2), (3, 4) | (7, 2) | (7, 9)" } }
```

```yaml case
name: a copied group's tag made from a property of a point in it takes the copy's own point, with its display settings; an extend's, the source's
doenetML: |
    <group name="g"><mathInput name="k" prefill="3"/><point name="Q" displayDigits="$k" hide>(1.23456,2)</point><math extend="$Q.x" name="c"/></group>|<group extend="$g" name="g2"/>|<group copy="$g" name="g3"/>
expect: { shows: "[3] 1.23|[3] 1.23|[3] 1.23" }
steps:
    - { do: typeMath, name: g.k, value: "5", expect: { shows: "[5] 1.2346|[5] 1.2346|[3] 1.23" } }
    - { do: typeMath, name: g3.k, value: "2", expect: { shows: "[5] 1.2346|[5] 1.2346|[2] 1.2" } }
expectedFailures:
    cells:
        ref: "#4419"
        reason: "the point's displayDigits from a reference is ignored"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: an attribute reading a point through the graph's own name reads the copy's point in a copy of the graph
doenetML: |
    <graph name="P"><point name="h">(1,2)</point><point name="q" x="$P.h.x" y="3"/></graph>
    <graph name="C" copy="$P"/>
expect: { renders: { P.q: { coords: [1, 3] }, C.q: { coords: [1, 3] } } }
steps:
    - { do: drag, name: C.h, to: [5, 6], expect: { renders: { P.h: { coords: [1, 2] }, P.q: { coords: [1, 3] }, C.h: { coords: [5, 6] }, C.q: { coords: [5, 3] } } } }
```

```yaml case
name: a property of the copied section read through its own name is the copy's, its number and a title written on it
doenetML: |
    <section name="P"><title>t</title><p name="q">$P.sectionNumber $P.title</p></section>
    <section name="C" copy="$P"><title>u</title></section>
expect: { showsOf: [{ name: P.q, shows: "1 t" }, { name: C.q, shows: "2 u" }] }
```

```yaml case
name: in a copy of an extend, and a copy of that, a reference through the source's own name is to the copy's input
doenetML: |
    <section name="A"><number name="n">1</number><group name="g"><mathInput name="x" prefill="5"/><p name="p">$g.x $n</p></group></section>
    <section name="B"><number name="n">2</number><group name="gB" extend="$A.g"/></section>
    <section name="D"><number name="n">4</number><group name="gD" copy="$B.gB"/></section>
    <section name="E"><number name="n">6</number><group name="gE" copy="$D.gD"/></section>
expect: { shows: "1 [5] 5 1 2 [5] 5 1 4 [5] 5 1 6 [5] 5 1" }
steps:
    - { do: typeMath, name: D.gD.x, value: "7", expect: { shows: "1 [5] 5 1 2 [5] 5 1 4 [7] 7 1 6 [5] 5 1" } }
    - { do: typeMath, name: E.gE.x, value: "8", expect: { shows: "1 [5] 5 1 2 [5] 5 1 4 [7] 7 1 6 [8] 8 1" } }
expectedFailures:
    cells:
        ref: "#4955"
        reason: "in a copy of an extend, a reference in a paragraph reads the source's input, not the copy's"
        fails:
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
```

```yaml case
name: a text extending another in a group extends the copy's own in a copy of the group
doenetML: |
    <p name="p"><group name="g"><text name="m">hello</text> <text extend="$m" name="q"/></group></p>
    <p name="p2"><group name="c" copy="$g"/></p>
    <textInput name="im" bindValueTo="$g.m"/><textInput name="ic" bindValueTo="$c.m"/>
expect: { shows: "hello hello hello hello [hello] [hello]" }
steps:
    - { do: typeText, name: ic, value: "bye", expect: { shows: "hello hello bye bye [hello] [bye]" } }
    - { do: typeText, name: im, value: "hi", expect: { shows: "hi hi bye bye [hi] [bye]" } }
```

```yaml case
name: an attribute reading a text input in a group, on a math and on an extend, reads the copy's own in a copy of the group and in a copy of that
principle: REFERENCES-1.5
doenetML: |
    <group name="g"><textInput name="sim" prefill="full"/><p><math name="m">x+x</math>|<math extend="$m" simplify="$sim" name="e"/>|<math name="t" simplify="$sim">x+x+x</math></p></group>
    <group name="g2" copy="$g"/>
    <group name="g3" copy="$g2"/>
expect: { shows: "[full] x+x|2x|3x [full] x+x|2x|3x [full] x+x|2x|3x" }
steps:
    - { do: typeText, name: g.sim, value: "none", expect: { shows: "[none] x+x|x+x|x+x+x [full] x+x|2x|3x [full] x+x|2x|3x" } }
    - { do: typeText, name: g2.sim, value: "none", expect: { shows: "[none] x+x|x+x|x+x+x [none] x+x|x+x|x+x+x [full] x+x|2x|3x" } }
    - { do: typeText, name: g3.sim, value: "none", expect: { shows: "[none] x+x|x+x|x+x+x [none] x+x|x+x|x+x+x [none] x+x|x+x|x+x+x" } }
expectedFailures:
    cells:
        ref: "#3010"
        reason: "simplify written as a reference is an error on a math, so those maths show an error box"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0090 at "simplify=\"$sim\""'
            - 'after step 1 (typeText): shows'
            - 'after step 1 (typeText): unexpected error doenet-e0090 at "simplify=\"$sim\""'
            - 'after step 2 (typeText): shows'
            - 'after step 2 (typeText): unexpected error doenet-e0090 at "simplify=\"$sim\""'
            - 'after step 3 (typeText): shows'
            - 'after step 3 (typeText): unexpected error doenet-e0090 at "simplify=\"$sim\""'
```

```yaml case
name: in a copy of a group, a repeat over an input in the group goes over the copy's own, and so does a point's label in it that reads the value
doenetML: |
    <group name="g"><textInput name="ti" prefill="hello"/><repeat name="a" for="$ti" valueName="x"><text name="w" extend="$x"/><graph><point name="P"><label>$x</label>(1,2)</point></graph><label name="L" extend="$P.label"/></repeat></group>
    <group name="c" copy="$g"/>
    <p name="p">$g.a[1].w|$g.a[1].L|$g.a[1].P.label</p><p name="q">$c.a[1].w|$c.a[1].L|$c.a[1].P.label</p>
expect: { showsOf: [{ name: p, shows: "hello|hello|hello" }, { name: q, shows: "hello|hello|hello" }] }
steps:
    - { do: typeText, name: g.ti, value: "one", expect: { showsOf: [{ name: p, shows: "one|one|one" }, { name: q, shows: "hello|hello|hello" }] } }
    - { do: typeText, name: c.ti, value: "two", expect: { showsOf: [{ name: p, shows: "one|one|one" }, { name: q, shows: "two|two|two" }] } }
expectedFailures:
    cells:
        ref: "#3825"
        reason: "a repeat over one text input is refused, and in a copy of a group that holds it the document stops at load"
        fails:
            - 'does not load: Error: unsupported: <repeat for> takes a list, a sequence, a sampler or a <functionIterates>'' allIteratesWithInitial or iterates'
```

### COPIES-1.6: references to outside the copied part keep their referents

**Rule.** A reference in copied content whose referent is outside the copied part keeps that
referent and stays live. It is not looked up again where the copy is written, so a nearer name there
doesn't capture it, and two names there don't make it ambiguous. An `extend` does the same
(REFERENCES-1.8). The same holds for a copy of an `extend`, of part of one, and of repeat content
showing `$v`.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="1"/><p name="p">$n</p><p copy="$p"/>` | shows `[1] 1 1`. Type `2` in `n`: `[2] 2 2` |
| `<section name="A"><number name="n">1</number><group name="g"><p>$n</p></group></section><section name="T"><number name="n">2</number><group copy="$A.g"/></section>` | shows `1 1 2 1` |
| `<section name="A"><number name="n">1</number><group name="g"><p>$n</p></group></section><section name="U"><group copy="$A.g"/></section><section><number name="n">2</number></section>` | shows `1 1 1 2` |

**Exceptions.** To start from a value and then change on its own: COPIES-1.7.

**Why.** An author copies a problem to reuse it, not to have it read again by whatever is near
where it lands: a copy is the source's DoenetML with its names still meaning what they meant there.

**Related.** COPIES-1.4, COPIES-1.7, REFERENCES-1.8, NAMES-1.5.

**Status.** Known violations: #4474 (the JavaScript core: a copy of a number made while it is a blank
doesn't follow what it reads), #3210 (and shows `NaN`).

**Cases.**

```yaml case
name: a reference to outside the copied part keeps its referent, wherever the copy is written
doenetML: <section name="A"><number name="n">1</number><group name="g"><p>$n</p></group></section><section name="T"><number name="n">2</number><group copy="$A.g"/></section>
expect: { shows: 1 1 2 1 }
```

```yaml case
name: an outside referent is kept where two names would make it ambiguous
doenetML: <section name="A"><number name="n">1</number><group name="g"><p>$n</p></group></section><section name="U"><group copy="$A.g"/></section><section><number name="n">2</number></section>
expect: { shows: 1 1 1 2 }
```

```yaml case
name: a copy made while its source is a blank follows what the source reads once there is a value, and a copy of the source's value stays a blank
principle: COPIES-1.5
doenetML: |
    <mathInput name="mi"/><setup><number name="j">$mi</number><math name="m">$mi</math><number name="k">$mi+1</number><point name="P">($mi,2)</point></setup>
    <p name="p"><number copy="$j"/>|<number copy="$k"/></p><p name="q"><math copy="$m"/>|<point copy="$P"/></p><p name="r"><number copy="$j.value"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: q, shows: "＿|(＿,2)" }, { name: r, shows: "＿" }] }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { showsOf: [{ name: p, shows: "7|8" }, { name: q, shows: "7|(7,2)" }, { name: r, shows: "＿" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "7|8" }, { name: q, shows: "7|(7,2)" }, { name: r, shows: "＿" }] } }
expectedFailures:
    js:
        ref: "#4474, #3210"
        reason: "a copy of a number made while it is a blank stays NaN"
        fails:
            - "after the load: p shows"
            - "after the load: r shows"
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): r shows"
            - "after step 2 (reload): p shows"
            - "after step 2 (reload): r shows"
    cells:
        ref: "#4477"
        reason: "a number copied from a blank value is NaN"
        fails:
            - "after the load: r shows"
            - "after step 1 (typeMath): r shows"
            - "after step 2 (reload): r shows"
```

```yaml case
name: a copy of a repeat whose iterations read a property and an entry of a collect shows what they show, made at load or later, as the settings and a hide change
doenetML: |
    <mathInput name="k" prefill="4"/><booleanInput name="h"/><booleanInput name="show"/>
    <setup><point name="P" displayDigits="$k">(1.23456,2)</point></setup><p name="src"><math displayDigits="$k" hide="$h">2.34567</math><math>3.45678</math></p>
    <setup><collect name="col" componentType="math" from="$src"/></setup>
    <p name="p"><repeatForSequence name="r" from="1" to="2" indexName="i"><math extend="$P.x" simplify/>;<math extend="$col[$i]" simplify/></repeatForSequence></p>
    <p name="q"><repeatForSequence copy="$r"/></p><p name="s"><conditionalContent condition="$show"><repeatForSequence copy="$r"/></conditionalContent></p>
expect: { showsOf: [{ name: p, shows: "1.235;2.346, 1.235;3.46" }, { name: q, shows: "1.235;2.346, 1.235;3.46" }] }
steps:
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: p, shows: "1.2;2.3, 1.2;3.46" }, { name: q, shows: "1.2;2.3, 1.2;3.46" }] } }
    - { do: setBoolean, name: h, value: true, expect: { showsOf: [{ name: p, shows: "1.2;, 1.2;3.46" }, { name: q, shows: "1.2;, 1.2;3.46" }] } }
    - { do: setBoolean, name: show, value: true, expect: { showsOf: [{ name: s, shows: "1.2;, 1.2;3.46" }] } }
expectedFailures:
    cells:
        ref: "#4419"
        reason: "the point's displayDigits from a reference is ignored"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): q shows"
            - "after step 2 (setBoolean): p shows"
            - "after step 2 (setBoolean): q shows"
            - "after step 3 (setBoolean): s shows"
```

```yaml case
name: a copy of a math reading an entry of a list outside it follows the index as the source does, and in a repeat shows the same blank where there is no entry
principle: VALUES-1.2
doenetML: |
    <setup><list name="l" type="number">1 2 3</list></setup><mathInput name="i" prefill="1"/>
    <p name="p"><math name="m">$l[$i]+x</math></p><p name="q" copy="$p"/><p>$q.m</p>
    <repeatForSequence name="r" from="3" to="5" step="2" valueName="v"><p name="s"><math name="m">$l[$v]+x</math></p><p name="t" copy="$s"/></repeatForSequence>
expect: { shows: "[1] 1+x 1+x 1+x 3+x 3+x ＿+x ＿+x" }
steps:
    - { do: typeMath, name: i, value: "2", expect: { shows: "[2] 2+x 2+x 2+x 3+x 3+x ＿+x ＿+x" } }
expectedFailures:
    cells:
        ref: "#3949 (decided 2026-12-21; ADR 0013)"
        reason: "the info at an index from an input is decided at compile and kept; the case expects none"
        fails:
            - 'after the load: unexpected info doenet-i0054 at "$l[$i]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$l[$i]"'
```

```yaml case
name: a reference in a conditional copied into another section is to what it names in the source, in whichever case is shown, through reloads
doenetML: |
    <booleanInput name="b"/>
    <section name="s0"><setup><number name="n">1</number></setup><p><conditionalContent name="cc"><case condition="$b">true $n</case><else>false $n</else></conditionalContent></p></section>
    <section name="s1"><setup><number name="n">2</number></setup><p><conditionalContent copy="$s0.cc"/></p></section>
    <section name="s2"><setup><number name="n">3</number></setup><p><conditionalContent copyWithState="$s0.cc"/></p></section>
expect: { shows: "[false] false 1 false 1 false 1" }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] true 1 true 1 true 1" } }
    - { do: reload, expect: { shows: "[true] true 1 true 1 true 1" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] false 1 false 1 false 1" } }
    - { do: reload, expect: { shows: "[false] false 1 false 1 false 1" } }
expectedFailures:
    cells:
        ref: "#4949"
        reason: "a reference in a copied conditional is to the nearest component of its name where the copy is written"
        fails:
            - 'after the load: shows'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (reload): shows'
            - 'after step 3 (setBoolean): shows'
            - 'after step 4 (reload): shows'
```

```yaml case
name: chains of copies, and of extends and copies, of a group or a paragraph keep the referent of the first at each depth, and follow it
doenetML: |
    <section name="A"><mathInput name="n" prefill="1"/><group name="g"><p name="p">$n</p></group><p name="q">$n</p></section>
    <section name="B"><number name="n">2</number><group name="g" extend="$A.g"/><p name="q" extend="$A.q"/><group name="h" copy="$A.g"/></section>
    <section name="C"><number name="n">3</number><group name="g" extend="$B.g"/><group name="h" copy="$B.h"/></section>
    <section name="D"><number name="n">4</number><group name="g" copy="$C.g"/><p name="q" copy="$B.q"/><group name="h" copy="$C.h"/></section>
    <section name="E"><number name="n">5</number><group name="g" copy="$D.g"/></section>
    <section name="F"><number name="n">6</number><group name="g" copy="$E.g"/><group name="g2" extend="$E.g"/></section>
    <section name="G"><number name="n">7</number><group name="g" copy="$B.g"/></section>
    <section name="H"><number name="n">8</number><group name="g" copy="$G.g"/><group name="g2" extend="$H.g"/></section>
    <section name="U"><group name="g" copy="$B.g"/><group name="h" copy="$D.h"/></section>
expect: { shows: "[1] 1 1 2 1 1 1 3 1 1 4 1 1 1 5 1 6 1 1 7 1 8 1 1 1 1" }
steps:
    - { do: typeMath, name: A.n, value: "x", expect: { shows: "[x] x x 2 x x x 3 x x 4 x x x 5 x 6 x x 7 x 8 x x x x" } }
```

```yaml case
name: a copy of what an iteration holds keeps that iteration's value, and follows what else it refers to
doenetML: |
    <mathInput name="m" prefill="1"/>
    <repeat name="r" for="5 6 7" valueName="i"><p name="p">$i $m</p></repeat>
    <p name="c" copy="$r[2].p"/>
expect: { showsOf: [{ name: c, shows: "6 1" }] }
steps:
    - { do: typeMath, name: m, value: "8", expect: { showsOf: [{ name: c, shows: "6 8" }] } }
```

```yaml case
name: a copy of an extend or of a list's entry keeps the referent of the display settings and the fixed it takes, where its own section has that name too and where it doesn't
doenetML: |
    <section name="A">
        <setup><number name="d">2</number><boolean name="b">true</boolean></setup>
        <p name="p"><math name="m">1.23456</math>|<math name="r" extend="$m" displayDigits="$d"/></p>
        <list name="l" type="math" fixed="$b" displayDigits="$d">1.23456 2.3456789</list>
    </section>
    <section name="T">
        <setup><number name="d">5</number><boolean name="b">false</boolean></setup>
        <p name="p"><math name="r" copy="$A.r"/>|<math name="e" copy="$A.l[2]"/></p>
    </section>
    <section name="U"><p name="p"><math name="r" copy="$A.r"/>|<math name="e" copy="$A.l[2]"/></p></section>
expect:
    showsOf: [{ name: A.p, shows: "1.23|1.2" }, { name: T.p, shows: "1.2|2.3" }, { name: U.p, shows: "1.2|2.3" }]
    references:
        - { ref: $T.e.fixed, value: true }
        - { ref: $U.e.fixed, value: true }
```

```yaml case
name: a copy of a math's value keeps the referent of the math's simplify, where its own section has that name too and where it doesn't
doenetML: |
    <section name="A"><setup><text name="s">full</text></setup><math name="m" simplify="$s">x+x</math></section>
    <section name="T"><setup><text name="s">none</text></setup><p name="p"><math name="c" copy="$A.m.value"/>|<math copy="$A.m.value">y+y</math></p></section>
    <section name="U"><p name="p"><math name="c" copy="$A.m.value"/>|<math copy="$A.m.value">y+y</math></p></section>
expect:
    showsOf: [{ name: T.p, shows: "2 x|2 y" }, { name: U.p, shows: "2 x|2 y" }]
    references: [{ ref: $T.c.simplify, value: full }, { ref: $U.c.simplify, value: full }]
expectedFailures:
    cells:
        ref: "#3010, #4554"
        reason: "simplify written as a reference is an error on a math, and simplify is no property of one"
        fails:
            - 'after the load: T.p shows'
            - 'after the load: U.p shows'
            - 'after the load: $T.c.simplify is'
            - 'after the load: $U.c.simplify is'
            - 'after the load: unexpected error doenet-e0090 at "simplify=\"$s\""'
```

```yaml case
name: a copy, made as its case is first shown, of a group or of an extend of it keeps its referents, through a reload
doenetML: |
    <section name="A"><mathInput name="n" prefill="1"/><group name="g"><p name="p">$n</p></group></section>
    <section name="B"><mathInput name="n" prefill="2"/><group name="g" extend="$A.g"/></section>
    <section name="T"><mathInput name="n" prefill="4"/><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="g" copy="$A.g"/><group name="h" copy="$B.g"/></case></conditionalContent></section>
    <section name="U"><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="g" copy="$A.g"/></case></conditionalContent></section>
expect: { shows: "[1] 1 [2] 1 [4] [false] [false]" }
steps:
    - { do: setBoolean, name: T.b, value: true, expect: { shows: "[1] 1 [2] 1 [4] [true] 1 1 [false]" } }
    - { do: setBoolean, name: U.b, value: true, expect: { shows: "[1] 1 [2] 1 [4] [true] 1 1 [true] 1" } }
    - { do: typeMath, name: A.n, value: "3", expect: { shows: "[3] 3 [2] 3 [4] [true] 3 3 [true] 3" } }
    - { do: reload, expect: { shows: "[3] 3 [2] 3 [4] [true] 3 3 [true] 3" } }
```

```yaml case
name: copies of an extend of a graph keep the referent of an attribute of the extend's source
doenetML: |
    <section name="A"><number name="m">-3</number><graph name="G0" decorative/><graph name="G" copy="$G0" xMin="$m"/></section>
    <section name="B"><number name="m">-5</number><graph name="G" extend="$A.G"/></section>
    <section name="C"><number name="m">-7</number><graph name="G" copy="$B.G"/></section>
    <section name="D"><graph name="G" copy="$B.G"/></section>
expect: { renders: { A.G: { xMin: -3 }, B.G: { xMin: -3 }, C.G: { xMin: -3 }, D.G: { xMin: -3 } } }
```

```yaml case
name: a copy of part of an extend, and a copy of that, keep a referent elsewhere in the extend
doenetML: |
    <section name="A"><number name="n">1</number><group name="g"><mathInput name="x" prefill="7"/><p name="p">$x $n</p></group></section>
    <section name="B"><number name="n">2</number><number name="x">8</number><group name="g" extend="$A.g"/></section>
    <section name="C"><number name="n">3</number><number name="x">9</number><p name="p" copy="$B.g.p"/><p name="p2" copy="$C.p"/></section>
expect: { shows: "1 [7] 7 1 2 8 [7] 7 1 3 9 7 1 7 1" }
steps:
    - { do: typeMath, name: B.g.x, value: "5", expect: { shows: "1 [5] 5 1 2 8 [5] 5 1 3 9 5 1 5 1" } }
```

```yaml case
name: chains of extends and copies of a group keep the source's referents in a repeat, a conditional and a select in it
doenetML: |
    <section name="A"><number name="n">1</number><booleanInput name="b"/>
      <group name="g"><repeat name="r" for="1 2" valueName="v"><p name="p">$v $n</p></repeat><conditionalContent name="cc"><case condition="$b"><p name="p">yes $n</p></case><else><p name="p">no $n</p></else></conditionalContent><select name="s"><option><p name="p">a $n</p></option></select></group>
    </section>
    <section name="B"><number name="n">2</number><group name="g" extend="$A.g"/></section>
    <section name="C"><number name="n">3</number><group name="g" extend="$B.g"/></section>
    <section name="D"><number name="n">4</number><group name="g" copy="$C.g"/></section>
    <section name="E"><number name="n">5</number><group name="g" copy="$D.g"/><group name="h" extend="$E.g"/><group name="k" copy="$E.h"/></section>
    <section name="U"><group name="g" copy="$B.g"/></section>
expect: { showsOf: [{ name: "B.g.r[2].p", shows: "2 1" }, { name: B.g.cc.p, shows: "no 1" }, { name: B.g.s.p, shows: "a 1" }, { name: "C.g.r[2].p", shows: "2 1" }, { name: C.g.cc.p, shows: "no 1" }, { name: C.g.s.p, shows: "a 1" }, { name: "D.g.r[2].p", shows: "2 1" }, { name: D.g.cc.p, shows: "no 1" }, { name: D.g.s.p, shows: "a 1" }, { name: "E.g.r[2].p", shows: "2 1" }, { name: E.g.cc.p, shows: "no 1" }, { name: E.g.s.p, shows: "a 1" }, { name: "E.h.r[2].p", shows: "2 1" }, { name: E.h.cc.p, shows: "no 1" }, { name: E.h.s.p, shows: "a 1" }, { name: "E.k.r[2].p", shows: "2 1" }, { name: E.k.cc.p, shows: "no 1" }, { name: E.k.s.p, shows: "a 1" }, { name: "U.g.r[2].p", shows: "2 1" }, { name: U.g.cc.p, shows: "no 1" }, { name: U.g.s.p, shows: "a 1" }] }
steps:
    - { do: setBoolean, name: A.b, value: true, expect: { showsOf: [{ name: "B.g.r[2].p", shows: "2 1" }, { name: B.g.cc.p, shows: "yes 1" }, { name: B.g.s.p, shows: "a 1" }, { name: "C.g.r[2].p", shows: "2 1" }, { name: C.g.cc.p, shows: "yes 1" }, { name: C.g.s.p, shows: "a 1" }, { name: "D.g.r[2].p", shows: "2 1" }, { name: D.g.cc.p, shows: "yes 1" }, { name: D.g.s.p, shows: "a 1" }, { name: "E.g.r[2].p", shows: "2 1" }, { name: E.g.cc.p, shows: "yes 1" }, { name: E.g.s.p, shows: "a 1" }, { name: "E.h.r[2].p", shows: "2 1" }, { name: E.h.cc.p, shows: "yes 1" }, { name: E.h.s.p, shows: "a 1" }, { name: "E.k.r[2].p", shows: "2 1" }, { name: E.k.cc.p, shows: "yes 1" }, { name: E.k.s.p, shows: "a 1" }, { name: "U.g.r[2].p", shows: "2 1" }, { name: U.g.cc.p, shows: "yes 1" }, { name: U.g.s.p, shows: "a 1" }] } }
expectedFailures:
    cells:
        ref: "#4953"
        reason: "in an extend or a copy of a group, a reference in a repeat, a select or a conditional is to the nearest component of its name where the extend or copy is written, and is an error where none is nearest"
        fails:
            - 'after the load: B.g.r[2].p shows'
            - 'after the load: B.g.cc.p shows'
            - 'after the load: B.g.s.p shows'
            - 'after the load: C.g.r[2].p shows'
            - 'after the load: C.g.cc.p shows'
            - 'after the load: C.g.s.p shows'
            - 'after the load: D.g.r[2].p shows'
            - 'after the load: D.g.cc.p shows'
            - 'after the load: D.g.s.p shows'
            - 'after the load: E.g.r[2].p shows'
            - 'after the load: E.g.cc.p shows'
            - 'after the load: E.g.s.p shows'
            - 'after the load: E.h.r[2].p shows'
            - 'after the load: E.h.cc.p shows'
            - 'after the load: E.h.s.p shows'
            - 'after the load: E.k.r[2].p shows'
            - 'after the load: E.k.cc.p shows'
            - 'after the load: E.k.s.p shows'
            - 'after the load: U.g.r[2].p shows'
            - 'after the load: U.g.cc.p shows'
            - 'after the load: U.g.s.p shows'
            - 'after the load: unexpected error doenet-w0105 at "$n"'
            - 'after step 1 (setBoolean): B.g.r[2].p shows'
            - 'after step 1 (setBoolean): B.g.cc.p shows'
            - 'after step 1 (setBoolean): B.g.s.p shows'
            - 'after step 1 (setBoolean): C.g.r[2].p shows'
            - 'after step 1 (setBoolean): C.g.cc.p shows'
            - 'after step 1 (setBoolean): C.g.s.p shows'
            - 'after step 1 (setBoolean): D.g.r[2].p shows'
            - 'after step 1 (setBoolean): D.g.cc.p shows'
            - 'after step 1 (setBoolean): D.g.s.p shows'
            - 'after step 1 (setBoolean): E.g.r[2].p shows'
            - 'after step 1 (setBoolean): E.g.cc.p shows'
            - 'after step 1 (setBoolean): E.g.s.p shows'
            - 'after step 1 (setBoolean): E.h.r[2].p shows'
            - 'after step 1 (setBoolean): E.h.cc.p shows'
            - 'after step 1 (setBoolean): E.h.s.p shows'
            - 'after step 1 (setBoolean): E.k.r[2].p shows'
            - 'after step 1 (setBoolean): E.k.cc.p shows'
            - 'after step 1 (setBoolean): E.k.s.p shows'
            - 'after step 1 (setBoolean): U.g.r[2].p shows'
            - 'after step 1 (setBoolean): U.g.cc.p shows'
            - 'after step 1 (setBoolean): U.g.s.p shows'
            - 'after step 1 (setBoolean): unexpected error doenet-w0105 at "$n"'
```

```yaml case
name: a copy of an extend of a repeat, a select or a conditional keeps the source's referents, also with an attribute on the extend and in a copied paragraph, as the case switches
doenetML: |
    <section name="A"><number name="n">1</number><booleanInput name="b"/><group name="g"><text>c $n</text></group><repeat name="r" for="5 6" valueName="v"><text>$v $n</text></repeat><select name="s"><option><text>a $n</text></option></select><conditionalContent name="cc"><case condition="$b"><text>yes $n</text></case><else><text>no $n</text></else></conditionalContent></section>
    <section name="B"><number name="n">2</number><p name="pr"><repeat name="r" extend="$A.r"/>|<repeat name="r2" extend="$A.r" styleNumber="2"/></p><p name="ps"><select name="s" extend="$A.s"/>|<select name="s2" extend="$A.s" styleNumber="2"/></p><p name="pcc"><conditionalContent name="cc" extend="$A.cc"/>|<conditionalContent name="cc2" extend="$A.cc" styleNumber="2"/></p></section>
    <section name="D"><number name="n">4</number><p name="p"><repeat copy="$B.r"/>|<repeat copy="$B.r2"/>|<select copy="$B.s"/>|<select copy="$B.s2"/>|<conditionalContent copy="$B.cc"/>|<conditionalContent copy="$B.cc2"/>|</p><p name="qr" copy="$B.pr"/><p name="qs" copy="$B.ps"/><p name="qcc" copy="$B.pcc"/></section>
expect: { showsOf: [{ name: B.pr, shows: "5 1, 6 1|5 1, 6 1" }, { name: B.ps, shows: "a 1|a 1" }, { name: B.pcc, shows: "no 1|no 1" }, { name: D.p, shows: "5 1, 6 1|5 1, 6 1|a 1|a 1|no 1|no 1|" }, { name: D.qr, shows: "5 1, 6 1|5 1, 6 1" }, { name: D.qs, shows: "a 1|a 1" }, { name: D.qcc, shows: "no 1|no 1" }] }
steps:
    - { do: setBoolean, name: A.b, value: true, expect: { showsOf: [{ name: B.pr, shows: "5 1, 6 1|5 1, 6 1" }, { name: B.ps, shows: "a 1|a 1" }, { name: B.pcc, shows: "yes 1|yes 1" }, { name: D.p, shows: "5 1, 6 1|5 1, 6 1|a 1|a 1|yes 1|yes 1|" }, { name: D.qr, shows: "5 1, 6 1|5 1, 6 1" }, { name: D.qs, shows: "a 1|a 1" }, { name: D.qcc, shows: "yes 1|yes 1" }] } }
expectedFailures:
    cells:
        ref: "#4953, #4949"
        reason: "in a copied repeat, select or conditional a reference is to the nearest component of its name where the copy is written"
        fails:
            - 'after the load: D.p shows'
            - 'after the load: D.qr shows'
            - 'after the load: D.qs shows'
            - 'after the load: D.qcc shows'
            - 'after step 1 (setBoolean): D.p shows'
            - 'after step 1 (setBoolean): D.qr shows'
            - 'after step 1 (setBoolean): D.qs shows'
            - 'after step 1 (setBoolean): D.qcc shows'
```

```yaml case
name: a copy of an extend of a repeat, a select or a conditional keeps the source's referents where its own section has none of the name, as the case switches
doenetML: |
    <section name="A"><number name="n">1</number><booleanInput name="b"/><group name="g"><text>c $n</text></group><repeat name="r" for="5 6" valueName="v"><text>$v $n</text></repeat><select name="s"><option><text>a $n</text></option></select><conditionalContent name="cc"><case condition="$b"><text>yes $n</text></case><else><text>no $n</text></else></conditionalContent></section>
    <section name="B"><number name="n">2</number><p name="pr"><repeat name="r" extend="$A.r"/>|<repeat name="r2" extend="$A.r" styleNumber="2"/></p><p name="ps"><select name="s" extend="$A.s"/>|<select name="s2" extend="$A.s" styleNumber="2"/></p><p name="pcc"><conditionalContent name="cc" extend="$A.cc"/>|<conditionalContent name="cc2" extend="$A.cc" styleNumber="2"/></p></section>
    <section name="U"><p name="p"><repeat copy="$B.r"/>|<repeat copy="$B.r2"/>|<select copy="$B.s"/>|<select copy="$B.s2"/>|<conditionalContent copy="$B.cc"/>|<conditionalContent copy="$B.cc2"/>|</p></section>
expect: { showsOf: [{ name: U.p, shows: "5 1, 6 1|5 1, 6 1|a 1|a 1|no 1|no 1|" }] }
steps:
    - { do: setBoolean, name: A.b, value: true, expect: { showsOf: [{ name: U.p, shows: "5 1, 6 1|5 1, 6 1|a 1|a 1|yes 1|yes 1|" }] } }
expectedFailures:
    cells:
        ref: "#4953, #4949"
        reason: "in a copied repeat, select or conditional a reference whose name no component near the copy has, and several elsewhere have, is an error"
        fails:
            - 'after the load: U.p shows'
            - 'after the load: unexpected error doenet-w0105 at "$n"'
            - 'after step 1 (setBoolean): U.p shows'
            - 'after step 1 (setBoolean): unexpected error doenet-w0105 at "$n"'
```

```yaml case
name: a copy of an extend of a collect keeps the source's referents, also with an attribute on the extend and in a copied paragraph
doenetML: |
    <section name="A"><number name="n">1</number><booleanInput name="b"/><group name="g"><text>c $n</text></group><collect name="c" componentType="text" from="$g"/></section>
    <section name="B"><number name="n">2</number><p name="pc"><collect name="c" extend="$A.c"/>|<collect name="c2" extend="$A.c" styleNumber="2"/></p></section>
    <section name="D"><number name="n">4</number><p name="p"><collect copy="$B.c"/>|<collect copy="$B.c2"/>|</p><p name="qc" copy="$B.pc"/></section>
    <section name="U"><p name="p"><collect copy="$B.c"/>|<collect copy="$B.c2"/>|</p></section>
expect: { showsOf: [{ name: B.pc, shows: "c 1|c 1" }, { name: D.p, shows: "c 1|c 1|" }, { name: D.qc, shows: "c 1|c 1" }, { name: U.p, shows: "c 1|c 1|" }] }
expectedFailures:
    cells:
        ref: "#4954"
        reason: "the document doesn't load: a copied paragraph holds an extend of a collect"
        fails:
            - 'does not load: Error: <collect> needs a ''from'' reference and a ''componentType'''
```

```yaml case
name: a copy or an extend of a collect, a sort or a shuffle that a group's extend holds shows that list, a shuffle's copyWithState in its order
principle: [REFERENCES-1.9, COPIES-1.3]
doenetML: |
    <section name="A"><number name="n">1</number><group name="g">
      <group name="h"><text>c $n</text><text>d</text></group>
      <collect name="x" componentType="text" from="$h"/>
      <sort name="s"><number>3</number><number>$n</number></sort>
      <shuffle name="sh"><number>5</number><number>6</number><number>7</number><number>8</number><number>9</number></shuffle>
    </group></section>
    <section name="B"><number name="n">2</number><group name="gB" extend="$A.g"/></section>
    <section name="D"><number name="n">4</number>
      <p name="p1"><collect copy="$B.gB.x"/>|<collect copy="$A.g.x"/>|$B.gB.x|<collect extend="$B.gB.x"/>|<collect name="y" copy="$B.gB.x"/>|<collect copy="$y"/>|<collect copy="$B.gB.x" maxNumber="1"/></p>
      <p name="p2"><sort copy="$B.gB.s"/>|<sort extend="$B.gB.s"/></p>
      <p name="p3">$B.gB.sh</p><p name="p4"><shuffle copyWithState="$B.gB.sh"/></p><p name="p5"><shuffle extend="$B.gB.sh"/></p><p name="p6">$A.g.sh</p><p name="p7"><sort>$A.g.sh</sort></p>
    </section>
    <section name="U"><p name="p1"><collect copy="$B.gB.x"/>|<collect extend="$B.gB.x"/></p></section>
expect:
    showsOf:
        - { name: D.p1, shows: "c 1, d|c 1, d|c 1, d|c 1, d|c 1, d|c 1, d|c 1" }
        - { name: D.p2, shows: "1, 3|1, 3" }
        - { name: D.p3, shows: "«a»" }
        - { name: D.p4, shows: "«a»" }
        - { name: D.p5, shows: "«a»" }
        - { name: D.p6, shows: "«a»" }
        - { name: D.p7, shows: "5, 6, 7, 8, 9" }
        - { name: U.p1, shows: "c 1, d|c 1, d" }
expectedFailures:
    cells:
        ref: "#4755"
        reason: "a copy or an extend of a collect is refused, as if it had no from and no componentType"
        fails:
            - 'after the load: D.p1 shows'
            - 'after the load: U.p1 shows'
            - 'after the load: unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect copy=\"$A.g.x\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect extend=\"$B.gB.x\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect name=\"y\" copy=\"$B.gB.x\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect copy=\"$y\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\" maxNumber=\"1\"/>"'
```

```yaml case
name: a copy and an extend of a collect that a group's extend holds follow what it collects as that grows, empties and comes back
doenetML: |
    <number name="k">2</number><updateValue name="u3" target="$k" newValue="3"/><updateValue name="u0" target="$k" newValue="0"/><updateValue name="u1" target="$k" newValue="1"/>
    <section name="A"><group name="g">
      <group name="h"><repeatForSequence length="$k" valueName="v"><text>t$v</text></repeatForSequence></group>
      <collect name="x" componentType="text" from="$h"/>
    </group></section>
    <section name="B"><group name="gB" extend="$A.g"/></section>
    <p name="p"><collect copy="$B.gB.x"/>|<collect copy="$B.gB.x" maxNumber="1"/>|<collect extend="$B.gB.x"/></p>
expect: { showsOf: [{ name: p, shows: "t1, t2|t1|t1, t2" }] }
steps:
    - { do: click, name: u3, expect: { showsOf: [{ name: p, shows: "t1, t2, t3|t1|t1, t2, t3" }] } }
    - { do: click, name: u0, expect: { showsOf: [{ name: p, shows: "||" }] } }
    - { do: click, name: u1, expect: { showsOf: [{ name: p, shows: "t1|t1|t1" }] } }
expectedFailures:
    cells:
        ref: "#4755"
        reason: "a copy or an extend of a collect is refused, as if it had no from and no componentType"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\" maxNumber=\"1\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect extend=\"$B.gB.x\"/>"'
            - 'after step 1 (click): p shows'
            - 'after step 1 (click): unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\"/>"'
            - 'after step 1 (click): unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\" maxNumber=\"1\"/>"'
            - 'after step 1 (click): unexpected error cells-bad-collect at "<collect extend=\"$B.gB.x\"/>"'
            - 'after step 2 (click): p shows'
            - 'after step 2 (click): unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\"/>"'
            - 'after step 2 (click): unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\" maxNumber=\"1\"/>"'
            - 'after step 2 (click): unexpected error cells-bad-collect at "<collect extend=\"$B.gB.x\"/>"'
            - 'after step 3 (click): p shows'
            - 'after step 3 (click): unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\"/>"'
            - 'after step 3 (click): unexpected error cells-bad-collect at "<collect copy=\"$B.gB.x\" maxNumber=\"1\"/>"'
            - 'after step 3 (click): unexpected error cells-bad-collect at "<collect extend=\"$B.gB.x\"/>"'
```

```yaml case
name: an extend of a module has the module's attributes, and a copy of what it holds, or of the extend, keeps them and the source's referents
principle: PLACEMENT-1.3
doenetML: |
    <section name="A"><number name="n">1</number><module name="m"><moduleAttributes><number name="a">10</number></moduleAttributes><p name="p">$a $n</p></module></section>
    <section name="B"><number name="n">2</number><number name="a">20</number><module name="mc" copy="$A.m" a="30"/><module name="me" extend="$mc"/><module name="me2" extend="$A.m"/></section>
    <section name="C"><number name="n">3</number><number name="a">21</number><p name="pc" copy="$B.me.p"/><p name="pc2" copy="$B.me2.p"/><p name="pa">$B.me.a $B.me2.a <number extend="$B.me.a"/></p><module name="mce" copy="$B.me" a="40"/></section>
expect:
    showsOf:
        - { name: B.me.p, shows: "30 1" }
        - { name: B.me2.p, shows: "10 1" }
        - { name: C.pc, shows: "30 1" }
        - { name: C.pc2, shows: "10 1" }
        - { name: C.pa, shows: "30 10 30" }
        - { name: C.mce.p, shows: "40 1" }
expectedFailures:
    cells:
        ref: "#4956"
        reason: "a copy of an extend of a module ignores the attribute written on it"
        fails:
            - 'after the load: C.mce.p shows'
```

```yaml case
name: a copy, a copyWithState and an extend of a collect hold the inputs collected, and what is typed in any of them reaches the source, through a reload
principle: [REFERENCES-1.9, SAVING-2.2]
doenetML: |
    <section name="s"><mathInput name="i"/></section>
    <collect name="col" componentType="mathInput" from="$s"/>
    <p name="p"><collect copy="$col" name="c"/>|<collect copyWithState="$col" name="w"/>|<collect extend="$col" name="e"/></p>
expect: { shows: "[] [] []|[]|[]" }
steps:
    - { do: typeMath, name: "c[1]", value: "x+1", expect: { shows: "[x+1] [x+1] [x+1]|[x+1]|[x+1]" } }
    - { do: typeMath, name: "w[1]", value: "z", expect: { shows: "[z] [z] [z]|[z]|[z]" } }
    - { do: typeMath, name: "e[1]", value: "y", expect: { shows: "[y] [y] [y]|[y]|[y]" } }
    - { do: reload, expect: { shows: "[y] [y] [y]|[y]|[y]" } }
expectedFailures:
    cells:
        ref: "#4755"
        reason: "a copy or an extend of a collect is refused, as if it had no from and no componentType, so nothing can be typed in them"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-bad-collect at "<collect copy=\"$col\" name=\"c\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect copyWithState=\"$col\" name=\"w\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect extend=\"$col\" name=\"e\"/>"'
            - 'after step 1 (typeMath): Error: "c[1]" does not resolve: notFound'
```

```yaml case
name: a copy, a copyWithState and an extend of a collect from a conditional hold the input of the case shown, and what is typed in it stays with its case, through a reload
principle: [CHOICES-1.4, SAVING-2.1]
doenetML: |
    <booleanInput name="b"/>
    <section name="s"><conditionalContent><case condition="$b"><mathInput name="i"/></case><else><mathInput name="i"/></else></conditionalContent></section>
    <collect name="col" componentType="mathInput" from="$s"/>
    <p name="p">$col|<collect copy="$col" name="c"/>|<collect copyWithState="$col" name="w"/>|<collect extend="$col" name="e"/></p>
expect: { showsOf: [{ name: p, shows: "[]|[]|[]|[]" }] }
steps:
    - { do: typeMath, name: "c[1]", value: "x+1", expect: { showsOf: [{ name: p, shows: "[x+1]|[x+1]|[x+1]|[x+1]" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[]|[]|[]|[]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[]|[]|[]|[]" }] } }
    - { do: typeMath, name: "e[1]", value: "y", expect: { showsOf: [{ name: p, shows: "[y]|[y]|[y]|[y]" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "[x+1]|[x+1]|[x+1]|[x+1]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[x+1]|[x+1]|[x+1]|[x+1]" }] } }
expectedFailures:
    cells:
        ref: "#4755"
        reason: "a copy or an extend of a collect is refused, as if it had no from and no componentType, so nothing can be typed in them"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-bad-collect at "<collect copy=\"$col\" name=\"c\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect copyWithState=\"$col\" name=\"w\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect extend=\"$col\" name=\"e\"/>"'
            - 'after step 1 (typeMath): Error: "c[1]" does not resolve: notFound'
```

```yaml case
name: a copy of a line through two points outside it moves them, copies of a point and of a coordinate are on their own, and a copy of the graph has points and a line of its own
principle: [COPIES-1.1, COPIES-1.4, COPIES-1.5]
doenetML: |
    <graph name="g"><point name="A">(1,2)</point><point name="B">(3,4)</point><line name="l" through="$A $B"/></graph>
    <graph><point name="A2" copy="$A"/><line name="l2" copy="$l"/></graph>
    <graph name="c" copy="$g"/>
    <p name="p">$A $B|$l.points[1] $l.points[2]|$l2.points[1] $l2.points[2]</p><p name="q">$A2|<math copy="$A.x"/></p><p name="r">$c.A $c.B|$c.l.points[1] $c.l.points[2]</p>
expect: { showsOf: [{ name: p, shows: "(1,2) (3,4)|(1,2) (3,4)|(1,2) (3,4)" }, { name: q, shows: "(1,2)|1" }, { name: r, shows: "(1,2) (3,4)|(1,2) (3,4)" }] }
steps:
    - { do: drag, name: A, to: [-9, -3], expect: { showsOf: [{ name: p, shows: "(-9,-3) (3,4)|(-9,-3) (3,4)|(-9,-3) (3,4)" }, { name: q, shows: "(1,2)|1" }, { name: r, shows: "(1,2) (3,4)|(1,2) (3,4)" }] } }
    - { do: drag, name: B, to: [-2, 6], expect: { showsOf: [{ name: p, shows: "(-9,-3) (-2,6)|(-9,-3) (-2,6)|(-9,-3) (-2,6)" }, { name: q, shows: "(1,2)|1" }, { name: r, shows: "(1,2) (3,4)|(1,2) (3,4)" }] } }
    - { do: drag, name: l, to: [[-8, -5], [-1, 4]], expect: { showsOf: [{ name: p, shows: "(-8,-5) (-1,4)|(-8,-5) (-1,4)|(-8,-5) (-1,4)" }, { name: q, shows: "(1,2)|1" }, { name: r, shows: "(1,2) (3,4)|(1,2) (3,4)" }] } }
    - { do: drag, name: A2, to: [5, 4], expect: { showsOf: [{ name: p, shows: "(-8,-5) (-1,4)|(-8,-5) (-1,4)|(-8,-5) (-1,4)" }, { name: q, shows: "(5,4)|1" }, { name: r, shows: "(1,2) (3,4)|(1,2) (3,4)" }] } }
    - { do: drag, name: l2, to: [[-5, -9], [2, 0]], expect: { showsOf: [{ name: p, shows: "(-5,-9) (2,0)|(-5,-9) (2,0)|(-5,-9) (2,0)" }, { name: q, shows: "(5,4)|1" }, { name: r, shows: "(1,2) (3,4)|(1,2) (3,4)" }] } }
    - { do: drag, name: c.A, to: [-4, -9], expect: { showsOf: [{ name: p, shows: "(-5,-9) (2,0)|(-5,-9) (2,0)|(-5,-9) (2,0)" }, { name: q, shows: "(5,4)|1" }, { name: r, shows: "(-4,-9) (3,4)|(-4,-9) (3,4)" }] } }
    - { do: drag, name: c.B, to: [-8, -7], expect: { showsOf: [{ name: p, shows: "(-5,-9) (2,0)|(-5,-9) (2,0)|(-5,-9) (2,0)" }, { name: q, shows: "(5,4)|1" }, { name: r, shows: "(-4,-9) (-8,-7)|(-4,-9) (-8,-7)" }] } }
    - { do: drag, name: c.l, to: [[6, 1], [2, 3]], expect: { showsOf: [{ name: p, shows: "(-5,-9) (2,0)|(-5,-9) (2,0)|(-5,-9) (2,0)" }, { name: q, shows: "(5,4)|1" }, { name: r, shows: "(6,1) (2,3)|(6,1) (2,3)" }] } }
```

```yaml case
name: a point's label and a text in a copy of a group follow the input outside it they read, a label made from the point's label is of the copy's point, and that point is dragged on its own
principle: COPIES-1.4
doenetML: |
    <textInput name="ext" prefill="bye"/>
    <group name="g"><text name="w" extend="$ext.value"/><graph><point name="P"><label>$ext</label>(1,2)</point></graph><label name="L" extend="$P.label"/></group>
    <group name="c" copy="$g"/>
    <p name="p">$g.w|$g.L|$g.P.label</p><p name="q">$c.w|$c.L|$c.P.label</p>
expect: { showsOf: [{ name: p, shows: "bye|bye|bye" }, { name: q, shows: "bye|bye|bye" }], renders: { g.P: { label: bye }, c.P: { label: bye } } }
steps:
    - { do: typeText, name: ext, value: "hi", expect: { showsOf: [{ name: p, shows: "hi|hi|hi" }, { name: q, shows: "hi|hi|hi" }], renders: { g.P: { label: hi }, c.P: { label: hi } } } }
    - { do: drag, name: c.P, to: [3, 4], expect: { renders: { g.P: { label: hi, coords: [1, 2] }, c.P: { label: hi, coords: [3, 4] } } } }
```

```yaml case
name: an extend and a copy of a number outside a group, written in it, are of that number in an extend and a copy of the group beside another of its name, and follow what it reads
principle: REFERENCES-1.8
doenetML: |
    <updateValue name="uv" target="$A.n" newValue="3"/><section name="A"><number name="n">2</number><number name="m">2$n</number><group name="g"><p name="p"><number name="m1" extend="$m"/> <number name="m2" copy="$m"/></p></group></section>
    <section name="B"><number name="n">7</number><number name="m">9</number><group name="e" extend="$A.g"/><group name="c" copy="$A.g"/></section>
expect: { shows: "2 4 4 4 7 9 4 4 4 4" }
steps:
    - { do: click, name: uv, expect: { shows: "3 6 6 6 7 9 6 6 6 6" } }
```

```yaml case
name: copies of a repeat and of a repeatForSequence, and extends, in other sections follow the count they read, and a copy of the section goes by its own
principle: [COPIES-1.4, REFERENCES-1.8, REPEATS-1.1]
doenetML: |
    <section name="s1"><setup><number name="n">2</number><sequence name="seq" length="$n" from="11"/></setup><updateValue name="add" target="$n" newValue="$n+1"/><updateValue name="rem" target="$n" newValue="2"/><div name="d"><repeat name="r" for="$seq" indexName="i" valueName="v"><p>i=$i, v=$v</p></repeat>|<repeatForSequence name="q" length="$n" from="11" indexName="i" valueName="v"><p>i=$i, v=$v</p></repeatForSequence></div></section>
    <section name="s2"><div name="d"><repeat name="r" copy="$s1.r"/>|<repeatForSequence name="q" copy="$s1.q"/></div></section>
    <section name="s3" copy="$s1"/>
    <section name="s4"><div name="d"><repeat name="r" extend="$s1.r"/>|<repeatForSequence name="q" extend="$s1.q"/></div></section>
    <section name="s5" extend="$s1"/>
expect: { showsOf: [{ name: s1.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s2.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s3.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s4.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s5.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }], renders: { s1: { heading: "Section 1" }, s2: { heading: "Section 2" }, s3: { heading: "Section 3" }, s4: { heading: "Section 4" }, s5: { heading: "Section 5" } } }
steps:
    - { do: click, name: s1.add, expect: { showsOf: [{ name: s1.d, shows: "i=1, v=11i=2, v=12i=3, v=13|i=1, v=11i=2, v=12i=3, v=13" }, { name: s2.d, shows: "i=1, v=11i=2, v=12i=3, v=13|i=1, v=11i=2, v=12i=3, v=13" }, { name: s3.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s4.d, shows: "i=1, v=11i=2, v=12i=3, v=13|i=1, v=11i=2, v=12i=3, v=13" }, { name: s5.d, shows: "i=1, v=11i=2, v=12i=3, v=13|i=1, v=11i=2, v=12i=3, v=13" }] } }
    - { do: click, name: s5.rem, expect: { showsOf: [{ name: s1.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s2.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s3.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s4.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s5.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }] } }
    - { do: click, name: s3.add, expect: { showsOf: [{ name: s1.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s2.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s3.d, shows: "i=1, v=11i=2, v=12i=3, v=13|i=1, v=11i=2, v=12i=3, v=13" }, { name: s4.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s5.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }] } }
    - { do: click, name: s3.rem, expect: { showsOf: [{ name: s1.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s2.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s3.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s4.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }, { name: s5.d, shows: "i=1, v=11i=2, v=12|i=1, v=11i=2, v=12" }] } }
```

### COPIES-1.7: to start from another component's current value, use `initialValue` or copy its value

**Rule.** A copy pastes a definition, and references in it stay live (COPIES-1.6), so a copy is
independent of the component it copied but not of what that component refers to. This matters most
for a module attribute that sets an initial value: one supplied as `x0="$initial"` is
`<number name="x0">$initial</number>`, so `copy="$x0"` pastes a live `$initial`. A drag then writes
to the caller's `initial`, or, where the pasted definition can't take the change (`$a+$b`), the drag
is refused. To start a value tag from another value, use `initialValue`:
`<number name="x" initialValue="$x0"/>` starts at x0's value when the page loads, and then changes
on its own. It is read once, kept through a reload even if x0 has changed since, and never written
back to. `copy="$x0.value"` does the same for any component, a graphical one included, since a value
has no definition to paste (COPIES-1.5).

**Examples.**
| Written | Result |
|---|---|
| `<number name="initial">3</number><module name="m"><moduleAttributes><number name="x0">5</number></moduleAttributes><number name="x" copy="$x0"/><graph><point name="P">($x, 0)</point></graph></module><module name="m2" copy="$m" x0="$initial"/>` | shows `3 5 [graph] 3 [graph]`. Drag `m2.P` to (9, 0): `9 5 [graph] 9 [graph]` |
| the same with `copy="$x0.value"` | Drag `m2.P` to (9, 0): `3 5 [graph] 9 [graph]` |
| the same with `<number name="x" initialValue="$x0"/>` | Drag `m2.P` to (9, 0): `3 5 [graph] 9 [graph]` |
| `<number name="x0">3</number><number initialValue="$x0">5</number>` | an error at the second `<number>`: content and `initialValue` both give its value |

**Exceptions.** `initialValue` is only on the value tags `<number>`, `<integer>`, `<math>`, `<text>`
and `<boolean>`, and on a `<slider>`, where it says where the handle starts, read once the same way
(`slider.initial-value`, decided on #3250). It is not on graphical objects; there, copy the value
(`copy="$P.value"`, or a property such as `.x`). With content, `copy` or `extend`, which give the
value too, `initialValue` is an error on a value tag.
An input's `prefill` isn't read once: the input follows it until the reader enters a value
(INTERACTION-1.1).

**Why.** A module tested with a literal or its default works either way, and fails or reaches
outside itself once a caller passes a reference; `initialValue` and copying the value avoid both,
and `initialValue` says what the author means, whatever `x0` is written as.

**Related.** COPIES-1.5, COPIES-1.6, PLACEMENT-1.3, INTERACTION-1.1, INTERACTION-1.3.

**Status.** Known violations: #3244 (`initialValue` is not implemented on the value tags), #4260 (a
slider follows the value until it is moved), #4232 (the cells core: a slider writes back to it).

**Cases.**

```yaml case
name: "a copy of a module attribute pastes its definition: a drag writes to what the caller passed"
doenetML: <number name="initial">3</number><module name="m"><moduleAttributes><number name="x0">5</number></moduleAttributes><number name="x" copy="$x0"/><graph><point name="P">($x, 0)</point></graph></module><module name="m2" copy="$m" x0="$initial"/>
expect: { shows: "3 5 [graph] 3 [graph]" }
steps:
    - do: drag
      name: m2.P
      to: [9, 0]
      expect: { shows: "9 5 [graph] 9 [graph]" }
```

```yaml case
name: a copy of the value starts there and then changes on its own
doenetML: <number name="initial">3</number><module name="m"><moduleAttributes><number name="x0">5</number></moduleAttributes><number name="x" copy="$x0.value"/><graph><point name="P">($x, 0)</point></graph></module><module name="m2" copy="$m" x0="$initial"/>
expect: { shows: "3 5 [graph] 3 [graph]" }
steps:
    - do: drag
      name: m2.P
      to: [9, 0]
      expect: { shows: "3 5 [graph] 9 [graph]" }
```

```yaml case
name: initialValue starts a value tag from a module attribute, and then it changes on its own
doenetML: <number name="initial">3</number><module name="m"><moduleAttributes><number name="x0">5</number></moduleAttributes><number name="x" initialValue="$x0"/><graph><point name="P">($x, 0)</point></graph></module><module name="m2" copy="$m" x0="$initial"/>
expect: { shows: "3 5 [graph] 3 [graph]" }
steps:
    - do: drag
      name: m2.P
      to: [9, 0]
      expect: { shows: "3 5 [graph] 9 [graph]" }
expectedFailures:
    js:
        ref: "#3244"
        reason: "no `initialValue`: e0004 invalid attribute, and `x` is NaN"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0004 at "initialValue=\"$x0\""'
            - "after step 1 (drag): shows"
            - 'after step 1 (drag): unexpected error doenet-e0004 at "initialValue=\"$x0\""'
    cells:
        ref: "#3244"
        reason: "no `initialValue`: an unsupported attribute, and `x` is NaN"
        fails:
            - "after the load: shows"
            - "after step 1 (drag): shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "initialValue=\"$x0\""'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "initialValue=\"$x0\""'
```

```yaml case
name: content together with initialValue is an error
doenetML: <number name="x0">3</number><number initialValue="$x0">5</number>
expect:
    shows: 3 ⟦⟧
    diagnostics:
        - { level: error, marks: <number initialValue="$x0">5</number> }
expectedFailures:
    js:
        ref: "#3244"
        reason: "no `initialValue`: e0004 invalid attribute, and the number shows its content"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<number initialValue=\"$x0\">5</number>'
            - 'after the load: unexpected error doenet-e0004 at "initialValue=\"$x0\""'
    cells:
        ref: "#3244"
        reason: "no `initialValue`: an unsupported-attribute error, and the number shows its content and a box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<number initialValue=\"$x0\">5</number>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "initialValue=\"$x0\""'
```

## What a copy makes

### COPIES-1.5: a copy of a property or a list entry holds its value

**Rule.** `copy="$P.x"` and `copy="$l[2]"` have no DoenetML to paste, so the copy holds the value
as it was when the copy was made, for `copy` and `copyWithState` alike. It keeps the display
settings the value showed, and attributes written on the copy still apply.
A copy of a value that is fixed only because it is generated (a sequence's entry, a repeat's
value or index: INHERITANCE-2.3) is not fixed unless `fixed` is written on it: it holds a value
written in place, which takes a change.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P">(1,2)</point></graph><p><math copy="$P.x"/></p>` | shows `[graph] 1` |
| `<list name="l" type="number" displayDigits="2">3.14159 2.71828</list><p><number copy="$l[2]"/></p>` | shows `3.1, 2.7 2.7` |
| `<number name="n">3.14159</number><p><number copy="$n.value" displayDigits="2"/></p>` | shows `3.14 3.1` |
| `<math name="m" simplify>x+x</math><p><math name="c" copy="$m.value"/></p>` | shows `2x 2x` |

**Exceptions.** A copy of an object's `label`, where the label is a `<label>` tag
(`<label copy="$ti.label"/>`), has DoenetML to paste: it is a copy of that tag, with its markup, and
a reference in it keeps its referent (COPIES-1.6).

**Related.** COPIES-1.7, COPIES-2.1, PROPERTIES-1.1, LISTS-1.4.

**Status.** Known violations: #3803 (the cells core refuses a change to a copy of a generated
value), #4477 (the cells core: a number copied from a blank is `NaN`), #4418 (the cells core: a copy of
a tag made from a property keeps following it).

**Cases.**

```yaml case
name: a copy of a property holds the property's value
doenetML: <graph><point name="P">(1,2)</point></graph><p><math copy="$P.x"/></p>
expect: { shows: "[graph] 1" }
```

```yaml case
name: a copy of a list entry holds the entry's value, with the list's display settings
doenetML: <list name="l" type="number" displayDigits="2">3.14159 2.71828</list><p><number copy="$l[2]"/></p>
expect: { shows: "3.1, 2.7 2.7" }
```

```yaml case
name: an attribute written on a copy of a property applies
doenetML: <number name="n">3.14159</number><p><number copy="$n.value" displayDigits="2"/></p>
expect: { shows: 3.14 3.1 }
```

```yaml case
name: a math copy of a math's value holds the value
doenetML: |
    <math name="m" simplify>x+x</math>
    <p><math name="c" copy="$m.value"/></p>
expect:
    shows: "2 x 2 x"
    references:
        - { ref: $c, value: 2x }
```

```yaml case
principle: INHERITANCE-2.3
name: a copy of a sequence's entry isn't fixed, takes what is typed, and no longer follows the sequence
doenetML: <mathInput name="from" prefill="1"/><p><sequence name="s" from="$from" to="7" step="2"/></p><mathInput name="a"><number copy="$s[1]"/></mathInput>
expect: { shows: "[1] 1, 3, 5, 7 [1]" }
steps:
    - do: typeMath
      name: a
      value: "5"
      expect: { shows: "[1] 1, 3, 5, 7 [5]" }
    - do: typeMath
      name: from
      value: "3"
      expect: { shows: "[3] 3, 5, 7 [5]" }
    - do: typeMath
      name: from
      value: "8"
      expect: { shows: "[8] [5]" }
    - do: typeMath
      name: a
      value: "2"
      expect: { shows: "[8] [2]" }
    - do: typeMath
      name: from
      value: "0"
      expect: { shows: "[0] 0, 2, 4, 6 [2]" }
expectedFailures:
    cells:
        ref: "#3949"
        reason: "the info at an index into what an input sets the length of, decided at compile and kept"
        fails:
            - "unexpected info doenet-i0054"
```

```yaml case
name: a copy of an input's label is a copy of its label tag, and a reference in it keeps its referent
doenetML: <textInput name="ti" prefill="x"><label>T <em>$ti</em></label></textInput><p name="p"><label copy="$ti.label"/></p>
expect: { showsOf: [{ name: p, shows: T x }] }
steps:
    - { do: typeText, name: ti, value: "y", expect: { showsOf: [{ name: p, shows: T y }] } }
```

```yaml case
name: a copy of an input's value holds it as the input changes, and a copy of a text as a number follows what the text holds
principle: [COPIES-2.2, COPIES-1.6]
doenetML: <textInput name="ti" prefill="3"/><setup><text name="t">$ti</text></setup><p><number copy="$ti.value"/>|<number copy="$t"/></p>
expect: { shows: "[3] 3|3" }
steps:
    - { do: typeText, name: ti, value: "5", expect: { shows: "[5] 3|5" } }
expectedFailures:
    cells:
        ref: "#4520"
        reason: "a copy of a text, or of its value, as a number is unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<number copy=\"$ti.value\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<number copy=\"$t\"/>"'
            - "after step 1 (typeText): shows"
            - 'after step 1 (typeText): unexpected error cells-unsupported at "<number copy=\"$ti.value\"/>"'
            - 'after step 1 (typeText): unexpected error cells-unsupported at "<number copy=\"$t\"/>"'
```

```yaml case
name: a copy or an extend of a property that is a list takes the display settings it writes, and one writing none the component's
doenetML: |
    <point name="P" displayDigits="2">(1.23456, 2.34567)</point>
    <p><list type="math" copy="$P.xs" displayDigits="3"/> | <list extend="$P.xs" displayDigits="3"/> | <list type="math" copy="$P.xs" displayDecimals="3"/> | <list type="number" copy="$P.xs" displayDigits="3"/> | <list type="math" copy="$P.xs"/></p>
expect: { shows: "(1.2, 2.3) 1.23, 2.35 | 1.23, 2.35 | 1.235, 2.346 | 1.23, 2.35 | 1.2, 2.3" }
```
```yaml case
name: a copy of a tag made from a property keeps the display settings the tag showed, taken from the source or its default, as the source changes
principle: [PROPERTIES-1.1, COPIES-2.1]
doenetML: |
    <mathInput name="k" prefill="4"/><mathInput name="mi" prefill="1.23456789"/>
    <setup><point name="P" displayDigits="$k">(1.23456,2)</point><math extend="$P.x" name="c"/><math extend="$mi.value" name="miv"/></setup>
    <p name="p">$c|<math copy="$c"/>|<math copy="$c" displayDigits="5"/></p>
    <p name="q">$miv|<math copy="$miv"/></p>
expect: { showsOf: [{ name: p, shows: "1.235|1.235|1.2346" }, { name: q, shows: "1.23456789|1.23456789" }] }
steps:
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: p, shows: "1.2|1.235|1.2346" }] } }
    - { do: typeMath, name: mi, value: "9.87654321", expect: { showsOf: [{ name: q, shows: "9.87654321|1.23456789" }] } }
expectedFailures:
    cells:
        ref: "#4419, #3603, #4418"
        reason: "the point's displayDigits from a reference is ignored, the input's value has the default rounding, and the copy follows the input"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): q shows"
```

```yaml case
name: a point's coordinates as a list, a vertex, and a number collected from a property follow their source's display settings; a copy of that number keeps them
principle: PROPERTIES-1.1
doenetML: |
    <mathInput name="k" prefill="4"/><setup><point name="P" displayDigits="$k">(1.23456,2.34567)</point>
    <graph><polygon name="pg" vertices="(1.23456,2.34567) (3,4) (5,6)" displayDigits="$k"/></graph><number name="n" displayDigits="$k">1.23456</number></setup>
    <p name="pn">$n.value</p><setup><collect name="g" componentType="number" from="$pn"/></setup>
    <p name="p">$P.xs|$pg.vertices[1]|<number extend="$g[1]"/>|<number copy="$g[1]"/></p>
expect: { showsOf: [{ name: p, shows: "1.235, 2.346|(1.235, 2.346)|1.235|1.235" }] }
steps:
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: p, shows: "1.2, 2.3|(1.2, 2.3)|1.2|1.235" }] } }
expectedFailures:
    cells:
        ref: "#4419, #4418"
        reason: "the point's displayDigits from a reference is ignored, and the copy follows the rounding"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: a copy of a math's value keeps how the math was simplified and expanded when it was made
doenetML: |
    <setup><math name="m" simplify="full" expand="false">(x+1)^2+x</math></setup>
    <updateValue name="u1" target="$m.expand" newValue="true" type="boolean"/><updateValue name="u2" target="$m.simplify" newValue="none" type="text"/><booleanInput name="show"/>
    <p name="q">$m</p><p name="p"><conditionalContent condition="$show"><math name="mc" copy="$m.value"/>|$mc.simplify|$mc.expand</conditionalContent></p><p name="s">$m.simplify</p>
expect: { showsOf: [{ name: q, shows: "x + (x + 1)^{2}" }, { name: s, shows: full }] }
steps:
    - { do: click, name: u1, expect: { showsOf: [{ name: q, shows: "x^{2} + 3 x + 1" }] } }
    - { do: setBoolean, name: show, value: true, expect: { showsOf: [{ name: p, shows: "x^{2} + 3 x + 1|full|true" }] } }
    - { do: click, name: u2, expect: { showsOf: [{ name: p, shows: "x^{2} + 3 x + 1|full|true" }, { name: s, shows: none }] } }
expectedFailures:
    cells:
        ref: "#4554"
        reason: "a math's expand takes no change"
        fails:
            - 'after step 1 (click): q shows'
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"u1\" target=\"$m.expand\" newValue=\"true\" type=\"boolean\"/>"'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 2 (setBoolean): unexpected info doenet-w0223 at "<updateValue name=\"u1\" target=\"$m.expand\" newValue=\"true\" type=\"boolean\"/>"'
            - 'after step 3 (click): p shows'
            - 'after step 3 (click): unexpected info doenet-w0223 at "<updateValue name=\"u1\" target=\"$m.expand\" newValue=\"true\" type=\"boolean\"/>"'
```

```yaml case
name: a copy of an entry of a sort of vectors is a vector with the entry's tail and head
doenetML: |
    <graph><vector name="u" tail="(1,1)">(2,3)</vector><vector name="v" tail="(0,2)">(1,1)</vector></graph>
    <setup><sort name="s" sortByProp="x">$u $v</sort></setup><graph><vector name="c" copy="$s[1]"/></graph>
    <p name="q">$c.tail $c.head</p>
expect: { showsOf: [{ name: q, shows: "(0,2) (1,3)" }] }
expectedFailures:
    cells:
        ref: "#4917"
        reason: "the copy is refused"
        fails:
            - 'after the load: q shows'
            - 'after the load: unexpected error cells-unsupported at "<vector name=\"c\" copy=\"$s[1]\"/>"'
```

```yaml case
name: a copy of a property, of a tag made from one, or of an entry of a list keeps the value it was made with as the source changes, through a reload
doenetML: |
    <mathInput name="mi" prefill="1"/><setup><math name="v" extend="$mi.value"/></setup><p name="l"><list name="ml" type="math">1 2</list></p><mathInput name="mi2" bindValueTo="$ml[1]"/>
    <p name="p"><math copy="$mi.value"/>|<math copy="$ml[1]"/></p><p name="q"><math copy="$v"/></p>
expect: { showsOf: [{ name: p, shows: "1|1" }, { name: q, shows: "1" }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "1|1" }, { name: q, shows: "1" }], references: [{ ref: $v, value: 5 }] } }
    - { do: typeMath, name: mi2, value: "6", expect: { showsOf: [{ name: l, shows: "6, 2" }, { name: p, shows: "1|1" }, { name: q, shows: "1" }] } }
    - { do: reload, expect: { showsOf: [{ name: l, shows: "6, 2" }, { name: p, shows: "1|1" }, { name: q, shows: "1" }], references: [{ ref: $v, value: 5 }] } }
expectedFailures:
    cells:
        ref: "#4418"
        reason: "a copy of a math made from a property follows the property"
        fails:
            - 'after step 1 (typeMath): q shows'
            - 'after step 2 (typeMath): q shows'
            - 'after step 3 (reload): q shows'
```

```yaml case
name: a copy of a copyWithState of a property's value, or of a list entry, holds the value captured, not what the reader typed into the copyWithState, which a copyWithState of it keeps, through a reload
principle: COPIES-1.2
doenetML: |
    <mathInput name="mi" prefill="1"/><setup><math name="v" extend="$mi.value"/><math name="w" copyWithState="$v"/><math name="m">x</math><list name="g" type="math">$m</list><math name="gw" copyWithState="$g[1]"/><math name="gl" copy="$gw"/></setup>
    <mathInput name="wi" bindValueTo="$w"/><mathInput name="gi" bindValueTo="$gw"/><p name="p">$v $w</p><p name="q">$m $gw $gl</p><booleanInput name="show"/>
    <conditionalContent condition="$show"><p name="r"><math copy="$w"/> <math name="ww" copyWithState="$w"/> <math copy="$ww"/></p><p name="s"><math copy="$gw"/></p></conditionalContent>
expect: { showsOf: [{ name: p, shows: "1 1" }, { name: q, shows: "x x x" }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "5 1" }, { name: q, shows: "x x x" }] } }
    - { do: typeMath, name: wi, value: "7", expect: { showsOf: [{ name: p, shows: "5 7" }, { name: q, shows: "x x x" }] } }
    - { do: typeMath, name: gi, value: "y", expect: { showsOf: [{ name: p, shows: "5 7" }, { name: q, shows: "x y x" }] } }
    - { do: setBoolean, name: show, value: true, expect: &made { showsOf: [{ name: p, shows: "5 7" }, { name: q, shows: "x y x" }, { name: r, shows: "1 7 1" }, { name: s, shows: "x" }] } }
    - { do: reload, expect: *made }
expectedFailures:
    cells:
        ref: "#4418"
        reason: "a copyWithState of a math made from a property follows the property and writes to it, and so do the copies of it"
        fails:
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeMath): p shows'
            - 'after step 3 (typeMath): p shows'
            - 'after step 4 (setBoolean): p shows'
            - 'after step 4 (setBoolean): r shows'
            - 'after step 5 (reload): p shows'
            - 'after step 5 (reload): r shows'
```

```yaml case
name: a copy of an entry of a list that is a reference holds the value it was made with, through a reload
doenetML: <math name="m">x</math> <list name="g" type="math">$m</list> <math name="c" copy="$g[1]"/> <mathInput name="mi" bindValueTo="$m"/>
expect: { shows: "x x x [x]" }
steps:
    - { do: typeMath, name: mi, value: "y", expect: { shows: "y y x [y]" } }
    - { do: reload, expect: { shows: "y y x [y]" } }
```

```yaml case
name: points copied from a line's points stay where the line was written as the line is dragged, and each is dragged on its own, two copies of one point too
principle: COPIES-1.1
doenetML: |
    <graph><line name="l" through="(1,2) (3,4)"/></graph>
    <graph><point name="A3" copy="$l.points[1]"/></graph><graph><point name="A4" copy="$l.points[1]"/><point name="B4" copy="$l.points[2]"/></graph>
    <p name="p">$l.points[1] $l.points[2]</p><p name="q">$A3|$A4 $B4</p>
expect: { showsOf: [{ name: p, shows: "(1,2) (3,4)" }, { name: q, shows: "(1,2)|(1,2) (3,4)" }] }
steps:
    - { do: drag, name: l, to: [[-8, -5], [-6, -3]], expect: { showsOf: [{ name: p, shows: "(-8,-5) (-6,-3)" }, { name: q, shows: "(1,2)|(1,2) (3,4)" }] } }
    - { do: drag, name: A3, to: [6, -3], expect: { showsOf: [{ name: p, shows: "(-8,-5) (-6,-3)" }, { name: q, shows: "(6,-3)|(1,2) (3,4)" }] } }
    - { do: drag, name: A4, to: [-2, 7], expect: { showsOf: [{ name: p, shows: "(-8,-5) (-6,-3)" }, { name: q, shows: "(6,-3)|(-2,7) (3,4)" }] } }
    - { do: drag, name: B4, to: [-9, -8], expect: { showsOf: [{ name: p, shows: "(-8,-5) (-6,-3)" }, { name: q, shows: "(6,-3)|(-2,7) (-9,-8)" }] } }
expectedFailures:
    cells:
        ref: "#4358"
        reason: "a point copied from an entry of the line's points is refused, so it isn't shown and can't be dragged"
        fails:
            - 'after the load: q shows'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"A3\" copy=\"$l.points[1]\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"A4\" copy=\"$l.points[1]\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"B4\" copy=\"$l.points[2]\"/>"'
            - 'after step 1 (drag): q shows'
            - 'after step 1 (drag): unexpected error cells-unsupported at "<point name=\"A3\" copy=\"$l.points[1]\"/>"'
            - 'after step 1 (drag): unexpected error cells-unsupported at "<point name=\"A4\" copy=\"$l.points[1]\"/>"'
            - 'after step 1 (drag): unexpected error cells-unsupported at "<point name=\"B4\" copy=\"$l.points[2]\"/>"'
            - 'after step 2 (drag): Error: no drag for a <_error>'
```

```yaml case
name: what is typed in a math made from a property reaches its source, and what is typed in a copy of that math stays the copy's
principle: PROPERTIES-1.2
doenetML: |
    <math name="x">x</math><p name="p"><math name="v" extend="$x.value"/>|<math name="c" copy="$v"/></p>
    <mathInput name="iv" bindValueTo="$v"/><mathInput name="ic" bindValueTo="$c"/>
expect: { shows: "x x|x [x] [x]" }
steps:
    - { do: typeMath, name: iv, value: "y", expect: { shows: "y y|x [y] [x]" } }
    - { do: typeMath, name: ic, value: "z", expect: { shows: "y y|z [y] [z]" } }
expectedFailures:
    cells:
        ref: "#4418"
        reason: "the copy keeps following the property, and what is typed in it reaches the property"
        fails:
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
```

```yaml case
name: a copy of a point made from a triangle's vertex, and copies of an extend of that point and of an extend of it, each start where the vertex is and are dragged on their own
principle: COPIES-2.1
doenetML: |
    <graph><triangle name="t"/><point name="v1" extend="$t.vertices[1]"/><point name="v2" extend="$v1"/><point name="v3" extend="$v2"/></graph>
    <graph><point name="c1" copy="$v1"/><point name="c2" copy="$v2"/><point name="c3" copy="$v3"/></graph>
    <p name="p">$t.vertices[1] $v1 $v2 $v3|$c1 $c2 $c3</p>
expect: { showsOf: [{ name: p, shows: "(0,1) (0,1) (0,1) (0,1)|(0,1) (0,1) (0,1)" }] }
steps:
    - { do: drag, name: v1, to: [2, 3], expect: { showsOf: [{ name: p, shows: "(2,3) (2,3) (2,3) (2,3)|(0,1) (0,1) (0,1)" }] } }
    - { do: drag, name: c1, to: [3, 4], expect: { showsOf: [{ name: p, shows: "(2,3) (2,3) (2,3) (2,3)|(3,4) (0,1) (0,1)" }] } }
    - { do: drag, name: c2, to: [4, 5], expect: { showsOf: [{ name: p, shows: "(2,3) (2,3) (2,3) (2,3)|(3,4) (4,5) (0,1)" }] } }
    - { do: drag, name: c3, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(2,3) (2,3) (2,3) (2,3)|(3,4) (4,5) (5,6)" }] } }
expectedFailures:
    cells:
        ref: "#5029"
        reason: "each copy starts at (0, 0)"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (drag): p shows'
            - 'after step 2 (drag): p shows'
            - 'after step 3 (drag): p shows'
```

```yaml case
name: a copy of an entry of a sort of numbers, maths or texts holds the value that entry had, with its digits, as the sort changes
doenetML: |
    <mathInput name="k" prefill="5.1234"/><setup><list name="l" type="number" displayDigits="2">$k 9.1234 7.1234</list><list name="ml" type="math">y+1 x</list><list name="tl" type="text">b a</list></setup>
    <p name="p"><sort name="s">$l</sort>|<sort name="sm">$ml</sort>|<sort name="st">$tl</sort></p><p name="q"><number copy="$s[2]"/>|<math copy="$sm[2]"/>|<text copy="$st[2]"/></p>
expect: { showsOf: [{ name: p, shows: "5.1, 7.1, 9.1|x, y + 1|a, b" }, { name: q, shows: "7.1|y + 1|b" }] }
steps:
    - { do: typeMath, name: k, value: "8", expect: { showsOf: [{ name: p, shows: "7.1, 8, 9.1|x, y + 1|a, b" }, { name: q, shows: "7.1|y + 1|b" }] } }
```

```yaml case
name: a copy of an entry of a collect holds the value it was made with as its source changes
doenetML: |
    <mathInput name="mi" prefill="x+x"/><setup><math name="m" simplify>$mi</math></setup>
    <p name="pg">$m</p><collect name="gm" componentType="math" from="$pg"/><p name="v"><math copy="$gm[1]"/></p>
expect: { showsOf: [{ name: pg, shows: "2 x" }, { name: v, shows: "2 x" }] }
steps:
    - { do: typeMath, name: mi, value: "y+y", expect: { showsOf: [{ name: pg, shows: "2 y" }, { name: v, shows: "2 x" }] } }
expectedFailures:
    cells:
        ref: "#4418"
        reason: "the copy follows its source"
        fails:
            - 'after step 1 (typeMath): v shows'
```

### COPIES-1.8: a tag you write with `copy` makes that tag

**Rule.** `<T copy="$x"/>` and `<T copyWithState="$x"/>` make a T, whatever x holds, as an
`extend` does (REFERENCES-1.1). Where a T can't be made from x, it is an error at load
(COPIES-2.2).

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">x+1</math><math copy="$m"/>` | shows `x + 1 x + 1` |
| `<p name="p">hi</p><p copyWithState="$p"/>` | shows `hi hi` |

**Related.** REFERENCES-1.1, COPIES-1.1, COPIES-2.2.

**Status.** Holds.

**Cases.**

```yaml case
name: a copy written as a math makes a math
doenetML: <math name="m">x+1</math><math copy="$m"/>
expect: { shows: x + 1 x + 1 }
```

```yaml case
name: a copyWithState written as a p makes a p
doenetML: <p name="p">hi</p><p copyWithState="$p"/>
expect: { shows: hi hi }
```

### COPIES-1.9: an attribute written on a copy replaces the source's; the rest are as written on the source

**Rule.** An attribute written on a copy replaces the source's. Every other attribute is as written
on the source, with references in it keeping their referents (COPIES-1.6); nothing comes from
where the source sits (INHERITANCE-1.7).

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" displayDigits="3">1.23456</math><math copy="$m" displayDigits="5"/>` | shows `1.23 1.2346` |
| `<point name="P" styleNumber="2">(1,2)</point><point name="Q" copy="$P" x="5"/><p>$Q.styleNumber</p>` | shows `(1, 2) (5, 2) 2` |

**Exceptions.** Two spellings of one attribute: COPIES-2.3. A copy of a `<label>` doesn't take its
`for`, as a reference to one doesn't (REFERENCES-1.5), so that an input keeps one label; a `for`
written on the copy applies.

**Related.** REFERENCES-1.5, COPIES-1.1, COPIES-2.3, INHERITANCE-1.7.

**Status.** Known violation: #4649 (the cells core: a `<label for>` in a `<setup>` labels its input, so it isn't reported).

**Cases.**

```yaml case
name: an attribute written on a copy replaces the source's
doenetML: <math name="m" displayDigits="3">1.23456</math><math copy="$m" displayDigits="5"/>
expect: { shows: 1.23 1.2346 }
```

```yaml case
name: the attributes not written on the copy are the source's
doenetML: <point name="P" styleNumber="2">(1,2)</point><point name="Q" copy="$P" x="5"/><p>$Q.styleNumber</p>
expect:
    shows: "(1, 2) (5, 2) 2"
    diagnostics:
        - { level: info, marks: styleNumber="2", code: doenet-i0067 }
```

```yaml case
name: a copy of a label doesn't take its for, and one written on the copy applies
doenetML: <setup><label name="l" for="$mi">L</label></setup><p><label copy="$l"/></p><p><label copy="$l" for="$ti"/></p><mathInput name="mi"/><textInput name="ti"/>
expect: { shows: "L L [] []", accessibility: [{ level: 1, marks: <mathInput }] }
expectedFailures:
    cells:
        ref: "#4649"
        reason: "the label in the <setup> still labels the input, so it isn't reported"
        fails:
            - 'after the load: no accessibility level 1 at "<mathInput"'
```

```yaml case
name: a copy of a list with no type written has the type written on its source, and reads the entries written in it with that type
doenetML: |
    <setup><list name="m" type="math">1</list><list name="n" type="number">1</list><list name="t" type="text">a</list></setup>
    <p><list copy="$m"><point>(3,4)</point></list>|<list copy="$n"><math>3/4</math></list>|<list copy="$t"><number>3</number></list></p>
expect: { shows: "1, ( 3, 4 )|1, 0.75|a, 3" }
expectedFailures:
    cells:
        ref: "#4964"
        reason: "the type written on the source is not the copy's, so an entry of another type is a mix, an error"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0076 at "<list copy=\"$m\"><point>(3,4)</point></list>"'
            - 'after the load: unexpected error cells-unsupported at "<list copy=\"$n\"><math>3/4</math></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list copy=\"$t\"><number>3</number></list>"'
    js:
        ref: "#4964"
        reason: "the type written on the source is not the copy's, so an entry of another type is a mix, an error, and a math among numbers stays a math"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0076 at "<list copy=\"$m\"><point>(3,4)</point></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list copy=\"$t\"><number>3</number></list>"'
```

```yaml case
name: an attribute written on a copy of a math and on an extend of it, given by an input, is their own, as each of the three values is doubled by a button
principle: [COPIES-1.1, REFERENCES-1.5]
doenetML: |
    <p name="s"><textInput name="s1" prefill="full"/><textInput name="s2" prefill="none"/></p>
    <p name="p"><math name="m" simplify="$s1">x+x</math>|<math name="c" copy="$m" simplify="$s2"/>|<math name="e" extend="$m" simplify="$s2"/></p>
    <updateValue name="um" target="$m" newValue="2$m"/><updateValue name="uc" target="$c" newValue="2$c"/><updateValue name="ue" target="$e" newValue="2$e"/>
expect: { showsOf: [{ name: p, shows: "2 x|x + x|x + x" }] }
steps:
    - { do: typeText, name: s2, value: "full", expect: { showsOf: [{ name: p, shows: "2 x|2 x|2 x" }] } }
    - { do: typeText, name: s1, value: "none", expect: { showsOf: [{ name: p, shows: "x + x|2 x|2 x" }] } }
    - { do: click, name: um, expect: { showsOf: [{ name: p, shows: "2 (x + x)|2 x|4 x" }] } }
    - { do: click, name: uc, expect: { showsOf: [{ name: p, shows: "2 (x + x)|4 x|4 x" }] } }
    - { do: click, name: ue, expect: { showsOf: [{ name: p, shows: "2 4 x|4 x|8 x" }] } }
    - { do: typeText, name: s2, value: "none", expect: { showsOf: [{ name: p, shows: "2 4 x|2 2 x|2 4 x" }] } }
expectedFailures:
    cells:
        ref: "#3010"
        reason: "simplify written as a reference is an error on a math, so the three show an error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0090 at "simplify=\"$s1\""'
            - 'after the load: unexpected error doenet-e0090 at "simplify=\"$s2\""'
            - 'after step 1 (typeText): p shows'
            - 'after step 1 (typeText): unexpected error doenet-e0090 at "simplify=\"$s1\""'
            - 'after step 1 (typeText): unexpected error doenet-e0090 at "simplify=\"$s2\""'
            - 'after step 2 (typeText): p shows'
            - 'after step 2 (typeText): unexpected error doenet-e0090 at "simplify=\"$s1\""'
            - 'after step 2 (typeText): unexpected error doenet-e0090 at "simplify=\"$s2\""'
            - 'after step 3 (click): p shows'
            - 'after step 3 (click): unexpected error doenet-e0090 at "simplify=\"$s1\""'
            - 'after step 3 (click): unexpected error doenet-e0090 at "simplify=\"$s2\""'
            - 'after step 4 (click): p shows'
            - 'after step 4 (click): unexpected error doenet-e0090 at "simplify=\"$s1\""'
            - 'after step 4 (click): unexpected error doenet-e0090 at "simplify=\"$s2\""'
            - 'after step 5 (click): p shows'
            - 'after step 5 (click): unexpected error doenet-e0090 at "simplify=\"$s1\""'
            - 'after step 5 (click): unexpected error doenet-e0090 at "simplify=\"$s2\""'
            - 'after step 6 (typeText): p shows'
            - 'after step 6 (typeText): unexpected error doenet-e0090 at "simplify=\"$s1\""'
            - 'after step 6 (typeText): unexpected error doenet-e0090 at "simplify=\"$s2\""'
```

### COPIES-1.10: children written inside a copy come after the source's; on a value or object, those that make its value replace the source's

**Rule.** Children written inside a copy of a container come after the source's. A tag whose
children are a set of like things it holds (a `<list>`, a `<sortIndices>`, an `<answer>`, a
`<choiceInput>`, a `<triggerSet>`, `<styleDefinitions>`, `<feedbackDefinitions>`, `<annotations>`,
`<considerAsResponses>`, `<constraintUnion>`) adds the written children in the same way. On a value
or an object, the children that make its value (a number's or a math's expression, a point's
coordinates) are one thing it uses only one of: those written on the copy replace the source's. A
child the tag doesn't take (`<point>` in a `<number>`, a `<label>` in a `<text>`) is a warning and
is ignored. Children written inside a copy of a `<repeat>` or `<repeatForSequence>` are added to
every iteration, as if written at the end of its template.

**Examples.**
| Written | Result |
|---|---|
| `<p name="p">a</p><p copy="$p">b</p>` | shows `a ab` |
| `<number name="n">3</number><number copy="$n">5</number>` | shows `3 5` |
| `<point name="P">(1,2)</point><point copy="$P">(3,4)</point>` | shows `(1, 2) (3, 4)` |
| `<list name="l">1 2</list><list copy="$l">3 4</list>` | shows `1, 2 1, 2, 3, 4` |
| `<number name="n">2</number><number copy="$n"><point>(1,2)</point></number>` | shows `2 2`, with a warning at the copy (`w0107`) |
| `<p><repeatForSequence name="r" from="1" to="2" valueName="v"><number>$v</number></repeatForSequence></p><p><repeatForSequence copy="$r"><text>x</text></repeatForSequence></p>` | shows `1, 2 1x, 2x` |

**Exceptions.** A `<label>` or description: COPIES-1.11.

**Why.** A container's children are many things, and adding to them is what an author means; a
value is one thing, and the written content is the new value. A copy of a repeat rebuilds the
repeat from its DoenetML, so children written inside it extend the template; added once after the
whole copy, they would make it act as `<list copy="$r"><text>x</text></list>`.

**Related.** REFERENCES-1.6, REFERENCES-1.7, COPIES-1.11, COPIES-1.1, LISTS-1.8.

**Status.** Known violations: #2804 (a name inside the content the copy replaced, `$P2.h`, is a
blank with no message), #4479 (the cells core: content on a copy of a point doesn't replace its `x`,
`y`, `xs` or `coords`), #4519 (the JavaScript core: a constraint in a copy of a list of points is an
error), #4521 (the cells core ignores content in a copy of a property), #4543 (and drops the
source's `convertBoolean`), #4426 (and a `<choice>` written in a copy of a `<choiceInput>` isn't
added).

**Cases.**

```yaml case
name: children written inside a copy of a container come after the source's
doenetML: <p name="p">a</p><p copy="$p">b</p>
expect: { shows: a ab }
```

```yaml case
name: on a value, the children that make its value replace the source's
doenetML: <number name="n">3</number><number copy="$n">5</number>
expect: { shows: 3 5 }
```

```yaml case
name: on a point, written coordinates replace the source's
doenetML: <point name="P">(1,2)</point><point copy="$P">(3,4)</point>
expect: { shows: "(1, 2) (3, 4)" }
```

```yaml case
name: a list adds the entries written inside its copy
doenetML: <list name="l">1 2</list><list copy="$l">3 4</list>
expect: { shows: "1, 2 1, 2, 3, 4" }
```

```yaml case
name: a child the copy doesn't take is a warning and is ignored
doenetML: <number name="n">2</number><number copy="$n"><point>(1,2)</point></number>
expect:
    shows: 2 2
    diagnostics:
        - level: warning
          marks: <number copy="$n"><point>(1,2)</point></number>
          code: doenet-w0107
```

```yaml case
name: children written inside a copy of a repeat are added to every iteration
doenetML: |
    <p><repeatForSequence name="r" from="1" to="2" valueName="v"><number>$v</number></repeatForSequence></p>
    <p><repeatForSequence name="rN" from="1" to="2"><number>7</number></repeatForSequence></p>
    <p><repeatForSequence copy="$r" name="r1"><text>x</text></repeatForSequence></p>
    <p><repeatForSequence copy="$rN"><text>x</text></repeatForSequence></p>
    <p><repeatForSequence copy="$r1"><text>y</text></repeatForSequence></p>
expect: { shows: "1, 2 7, 7 1x, 2x 7x, 7x 1xy, 2xy" }
```

```yaml case
name: content written on a copy replaces the x, y, xs, coords or displacement of its source, and an attribute written on the copy comes before it
principle: VALUES-2.6
doenetML: |
    <graph><point name="S" x="1" y="2"/><point name="Q" xs="1 2"/><point name="R" coords="(1,2)"/><vector name="V" x="1" y="2"/><vector name="W" xs="1 2"/><vector name="D" displacement="(1,2)"/><point name="A" copy="$S">(3,4)</point><point name="B" copy="$Q">(3,4)</point><point name="C" copy="$R">(3,4)</point><vector name="E" copy="$V">(3,4)</vector><vector name="F" copy="$W"><point>(3,4)</point></vector><vector name="G" copy="$D">(3,4)</vector><point name="H" copy="$S" x="9">(3,4)</point><vector name="I" copy="$V" y="9">(3,4)</vector></graph><p name="p">$A|$B|$C|$E|$F|$G|$H|$I</p>
expect: { showsOf: [{ name: p, shows: "(3,4)|(3,4)|(3,4)|(3,4)|(3,4)|(3,4)|(9,4)|(3,9)" }] }
expectedFailures:
    cells:
        ref: "#4479"
        reason: "the x, y, xs, coords or displacement of the source is kept, with a warning"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning doenet-w0202 at "<point name=\"A\"'
            - 'after the load: unexpected warning doenet-w0202 at "<point name=\"B\"'
            - 'after the load: unexpected warning doenet-w0202 at "<point name=\"H\"'
            - 'after the load: unexpected warning doenet-w0202 at "<vector name=\"E\"'
            - 'after the load: unexpected warning doenet-w0202 at "<vector name=\"F\"'
            - 'after the load: unexpected warning doenet-w0202 at "<vector name=\"G\"'
            - 'after the load: unexpected warning doenet-w0202 at "<vector name=\"I\"'
```

```yaml case
name: an attribute written on a copy comes before the content written on it, with a warning, though its source was given by content
principle: VALUES-2.6
doenetML: |
    <graph><point name="S">(1,2)</point><point name="T"><math>(1,2)</math></point><vector name="V">(1,2)</vector><vector name="W"><math>(1,2)</math></vector>
    <point name="A" copy="$S" xs="7 8">(3,4)</point><point name="B" copy="$T" coords="(7,8)">(3,4)</point><vector name="C" copy="$V" xs="7 8">(3,4)</vector><vector name="D" copy="$W" displacement="(7,8)">(3,4)</vector></graph><p name="p">$A|$B|$C|$D</p>
expect: { showsOf: [{ name: p, shows: "(7,8)|(7,8)|(7,8)|(7,8)" }], diagnostics: [{ level: warning, marks: '<point name="A" copy="$S" xs="7 8">(3,4)</point>' }, { level: warning, marks: '<point name="B" copy="$T" coords="(7,8)">(3,4)</point>' }, { level: warning, marks: '<vector name="C" copy="$V" xs="7 8">(3,4)</vector>' }, { level: warning, marks: '<vector name="D" copy="$W" displacement="(7,8)">(3,4)</vector>' }] }
```

```yaml case
name: content written on a copy of a property that is a point or a vector replaces its value
principle: COPIES-1.5
doenetML: |
    <graph><vector name="V">(1,2)</vector><polygon name="pg" vertices="(1,2) (3,4) (5,1)"/><point name="A" copy="$V.head">(7,8)</point><point name="B" copy="$pg.vertices[1]">(7,8)</point><vector name="C" copy="$V.displacement">(7,8)</vector><point name="D" copy="$V.head" x="9">(7,8)</point><point name="E" copyWithState="$V.head">(7,8)</point><point name="F" copy="$V.head"><label>L</label></point></graph><p name="p">$A|$B|$C|$D|$E|$F</p>
expect: { showsOf: [{ name: p, shows: "(7,8)|(7,8)|(7,8)|(9,8)|(7,8)|(1,2)" }] }
expectedFailures:
    cells:
        ref: "#4358"
        reason: "a copy of a property that is a point is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"A\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"B\"'
            - 'after the load: unexpected error cells-unsupported at "<vector name=\"C\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"D\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"E\"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"F\"'
```

```yaml case
name: content written in a copy of a number, a math, a text, a boolean or a function replaces what it held, and the source keeps its own
doenetML: |
    <setup><number name="n">2</number><math name="m">x+1</math><text name="t">hi</text><boolean name="b">true</boolean><function name="f">x^2</function></setup>
    <p><number copy="$n">5</number>|<math copy="$m">y</math>|<text copy="$t">there</text>|<boolean copy="$b">false</boolean></p>
    <p>$n|$m|$t|$b</p><setup><function name="g" copy="$f">x^3</function></setup><p>$g.formula $f.formula</p>
expect: { shows: "5|y|there|false 2|x + 1|hi|true x^{3} x^{2}" }
```

```yaml case
name: entries written in a copy of a list come after the source's, with the source's display settings
principle: [LISTS-1.8, REFERENCES-1.5]
doenetML: <setup><list name="ml" type="math">1 2</list><list name="nl" type="number" displayDigits="2">1.2345 2</list></setup><p><list copy="$ml">3</list></p><p><list copy="$nl">7.123</list></p><p>$ml</p>
expect: { shows: "1, 2, 3 1.2, 2, 7.1 1, 2" }
```

```yaml case
name: coordinates written in a copy of a point replace the source's, a math's too, and the label stays unless one is written
principle: COPIES-1.11
doenetML: |
    <graph><point name="P"><label>A</label>(1,2)</point><point name="Q"><math>(1,2)</math></point>
    <point name="a" copy="$P">(3,4)</point><point name="b" copy="$P"><label>C</label>(5,6)</point><point name="c" copy="$Q">(3,4)</point><point name="d" copy="$Q"><math>(5,6)</math></point></graph>
expect:
    renders:
        a: { coords: [3, 4], label: A }
        b: { coords: [5, 6], label: C }
        c: { coords: [3, 4] }
        d: { coords: [5, 6] }
        P: { coords: [1, 2], label: A }
```

```yaml case
name: a constraint written in a copy of a point leaves its coordinates, and coordinates written in one leave its constraint
principle: COPIES-1.1
doenetML: |
    <graph><point name="P">(1.2,3.4)</point><point name="Q">(1.2,3.4)<constrainToGrid/></point>
    <point name="a" copy="$P"><constrainToGrid/></point><point name="b" copyWithState="$P"><constrainToGrid/></point><point name="c" copy="$P">(5.3,6.2)<constrainToGrid/></point><point name="d" copy="$Q">(5.3,6.2)</point></graph>
expect: { renders: { a: { coords: [1, 3] }, b: { coords: [1, 3] }, c: { coords: [5, 6] }, d: { coords: [5, 6] }, P: { coords: [1.2, 3.4] } } }
steps:
    - { do: drag, name: a, to: [4.4, 7.6], expect: { renders: { a: { coords: [4, 8] }, P: { coords: [1.2, 3.4] } } } }
```

```yaml case
name: a constraint written in a copy of a list of points applies to each
doenetML: <graph><list type="point" name="pl">(1.2,3.4) (5.1,6.2)</list><list name="plg" copy="$pl"><constrainToGrid/></list></graph><p name="p">$plg</p>
expect: { showsOf: [{ name: p, shows: "(1, 3), (5, 6)" }] }
expectedFailures:
    js:
        ref: "#4519"
        reason: "the constraint is counted as an item, and the copy is an error"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"plg\"'
```

```yaml case
name: a paragraph written in a copy of a section comes after the source's, whose title it keeps, and an action in a copy of a triggerSet runs with the source's
doenetML: |
    <section name="s"><title>T</title><p>one</p></section><section name="sc" copy="$s"><p>two</p></section>
    <setup><number name="n">1</number><number name="m">1</number></setup>
    <triggerSet name="ts"><updateValue target="$n" newValue="$n+1"/></triggerSet><triggerSet name="ts2" copy="$ts"><updateValue target="$m" newValue="$m+1"/></triggerSet>
    <p name="p">$sc.title $n $m</p>
expect: { showsOf: [{ name: s, shows: "T one" }, { name: sc, shows: "T one two" }, { name: p, shows: "T 1 1" }] }
steps:
    - { do: click, name: ts2, expect: { showsOf: [{ name: p, shows: "T 2 2" }] } }
    - { do: click, name: ts, expect: { showsOf: [{ name: p, shows: "T 3 2" }] } }
```

```yaml case
name: a value typed into a copy that has content of its own stays its own, through a reload
principle: [COPIES-1.1, SAVING-2.1]
doenetML: <number name="n">2</number> <number name="c" copy="$n">5</number> <mathInput name="mi" bindValueTo="$c"/>
expect: { shows: "2 5 [5]" }
steps:
    - { do: typeMath, name: mi, value: "8", expect: { shows: "2 8 [8]" } }
    - { do: reload, expect: { shows: "2 8 [8]" } }
```

```yaml case
name: content written in a copy of a property replaces the value it held
principle: COPIES-1.5
doenetML: <setup><line name="l" through="(0,0) (1,2)"/></setup><p><number copy="$l.slope"/>|<number copy="$l.slope">5</number>|$l.slope</p>
expect: { shows: "2|5|2" }
expectedFailures:
    cells:
        ref: "#4521"
        reason: "the content written is ignored: 2"
        fails:
            - "after the load: shows"
```

```yaml case
principle: COPIES-1.11
name: a formula written in a copy of a function replaces the source's, a reference too, and a label leaves it; a pattern's content and a piecewise function's pieces written in a copy replace the source's
doenetML: |
    <setup><math name="m">x^2</math><math name="m3">x^3</math><function name="f">$m</function><function name="g">x^2</function><function name="h">x^4</function>
    <function name="fr" copy="$f">$m3</function><function name="gr" copy="$g">$m3</function><function name="fh" copy="$h">$f</function><function name="fl" copy="$f"><label>L</label></function>
    <matchesPattern name="mp" pattern="()^2">x^2</matchesPattern><matchesPattern name="mc" copy="$mp">y</matchesPattern>
    <piecewiseFunction name="pf"><function domain="(-10,0)">-x</function></piecewiseFunction><piecewiseFunction name="pfc" copy="$pf"><function domain="[0,10)">x</function></piecewiseFunction></setup>
    <p name="p">$fr.formula|$gr.formula|$fh.formula|$fl.formula $fl.label|$mp $mc|$$pf(-2) $$pfc(-2) $$pfc(2)</p>
expect: { showsOf: [{ name: p, shows: "x^{3}|x^{3}|x^{2}|x^{2} L|true false|2 NaN 2" }] }
expectedFailures:
    cells:
        ref: "#4296"
        reason: "a piecewise function given an argument shows its cases, not evaluated"
        fails:
            - "after the load: p shows"
```

```yaml case
principle: COPIES-1.5
name: coordinates written in a copy of a list's entry replace the entry's, and the list keeps its own
doenetML: <setup><list type="point" name="pl">(1,2) (3,4)</list></setup><p name="p"><point name="P" copy="$pl[1]">(7,8)</point>|$P.x|$pl</p>
expect: { showsOf: [{ name: p, shows: "(7, 8)|7|(1, 2), (3, 4)" }] }
expectedFailures:
    cells:
        ref: "#3844"
        reason: "content on a copy of a list entry is unsupported"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\" copy=\"$pl[1]\">(7,8)</point>"'
```

```yaml case
name: content written in a copy of a vector, a line, an angle or a substitute replaces the source's, and in a copy of a sortIndices comes after it
doenetML: |
    <setup><vector name="v">(1,2)</vector><vector name="vc" copy="$v">(3,4)</vector><line name="l">y=x</line><line name="lc" copy="$l">y=2x</line><angle name="a">pi/2</angle><angle name="ac" copy="$a">pi/3</angle></setup>
    <p name="p">$vc.displacement|$lc.equation|$ac.radians</p>
    <p name="q"><sortIndices name="si">3 1</sortIndices>|<sortIndices copy="$si">2</sortIndices>|<substitute name="sub" match="x" replacement="y">x+1</substitute>|<substitute copy="$sub">x+2</substitute></p>
expect: { showsOf: [{ name: p, shows: '(3,4)|y = 2 x|\frac{\pi}{3}' }, { name: q, shows: "2, 1|2, 3, 1|y+1|y+2" }] }
```

```yaml case
name: content written in a copy of a sum, a product, a mean or a max replaces the source's
doenetML: <p><sum name="s">1 2</sum>|<sum copy="$s">3</sum>|<product name="t">2 3</product>|<product copy="$t">4</product>|<mean name="a">1 3</mean>|<mean copy="$a">8</mean>|<max name="m">1 2</max>|<max copy="$m">1</max></p>
expect: { shows: "3|3|6|4|2|8|2|1" }
expectedFailures:
    cells:
        ref: "#4948"
        reason: "content written in a copy of a sum, a product, a mean or a max is added to the source's"
        fails:
            - 'after the load: shows'
```

```yaml case
name: math written in a copy of a math input is what the copy is bound to, as on an input written on its own, and typing in the copy writes through a formula
principle: [INTERACTION-1.2, INTERACTION-1.3]
doenetML: |
    <setup><math name="x">1</math></setup><mathInput name="mi" prefill="7"/>
    <mathInput name="own">$x+1</mathInput><mathInput name="child" copy="$mi">$x+1</mathInput><mathInput name="attr" copy="$mi" bindValueTo="$x+1"/><mathInput name="m2" copy="$mi">y</mathInput>
    <p name="p">$x|$mi|$own|$child|$attr|$m2</p>
expect: { showsOf: [{ name: p, shows: "1|7|1+1|1+1|1+1|y" }] }
steps:
    - { do: typeMath, name: child, value: "5", expect: { showsOf: [{ name: p, shows: "4|7|4+1|4+1|4+1|y" }] } }
expectedFailures:
    cells:
        ref: "#4951"
        reason: "math written in a copy of a math input with a prefill is ignored: the copy shows the source's prefill, and typing in it writes nothing"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
```

```yaml case
name: text written in a copy of a text input or a boolean input is what the copy is bound to
principle: INTERACTION-1.2
doenetML: |
    <textInput name="t1" prefill="x"><label>t</label></textInput><textInput name="t2" copy="$t1">y</textInput>
    <booleanInput name="b1"><label>b</label></booleanInput><booleanInput name="b2" copy="$b1">true</booleanInput><p name="p">$t1|$t2|$b1|$b2</p>
expect: { showsOf: [{ name: p, shows: "x|y|false|true" }] }
expectedFailures:
    cells:
        ref: "#3634"
        reason: "a text input and a boolean input with text written in them are refused, so a copy given text is an error box and its value a blank"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-unsupported at "<textInput name=\"t2\" copy=\"$t1\">y</textInput>"'
            - 'after the load: unexpected error cells-unsupported at "<booleanInput name=\"b2\" copy=\"$b1\">true</booleanInput>"'
```

```yaml case
name: a response written in a copy of a considerAsResponses comes after the source's, through a reload
doenetML: |
    <mathInput name="x" prefill="7"/> <mathInput name="y" prefill="8"/>
    <answer name="a"><mathInput name="mi"/><award><when>$mi=1</when></award><considerAsResponses name="car"><math>$x</math></considerAsResponses></answer>
    <answer name="b"><mathInput name="mi2"/><award><when>$mi2=1</when></award><considerAsResponses copy="$car"><math>$y</math></considerAsResponses></answer>
    <p name="p">$b.numResponses: $b.currentResponses</p>
expect: { showsOf: [{ name: p, shows: "3: ＿, 7, 8" }] }
steps:
    - { do: typeMath, name: mi2, value: "z", expect: { showsOf: [{ name: p, shows: "3: z, 7, 8" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "3: z, 7, 8" }] } }
expectedFailures:
    cells:
        ref: "#4965"
        reason: "the source's response is left out"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (reload): p shows'
```

```yaml case
name: an annotation written in a copy of an annotations is added to the source's, and each is reached through the copy's name
doenetML: |
    <graph renderer="prefigure"><point name="P"/>
        <annotations name="an"><annotation name="x" ref="$P" text="first"/></annotations>
        <annotations name="an2" copy="$an"><annotation name="y" ref="$P" text="second"/></annotations>
    </graph>
    <p name="p">$an2.x.text|$an2.y.text</p>
expect:
    showsOf: [{ name: p, shows: "first|second" }]
    diagnostics: [{ level: info, marks: '<annotations name="an"><annotation name="x" ref="$P" text="first"/></annotations>', code: doenet-i0020 }]
```

```yaml case
name: a copy of an annotations holds the source's annotation, then the one written in it, and no more
doenetML: |
    <graph renderer="prefigure"><point name="P"/>
        <annotations name="an"><annotation ref="$P" text="first"/></annotations>
        <annotations name="an2" copy="$an"><annotation ref="$P" text="second"/></annotations>
    </graph>
    <setup><collect name="c" from="$an2" componentType="annotation"/></setup>
    <p name="p">$c.numItems|$c[1].text|$c[2].text</p>
expect:
    showsOf: [{ name: p, shows: "2|first|second" }]
    diagnostics: [{ level: info, marks: '<annotations name="an"><annotation ref="$P" text="first"/></annotations>', code: doenet-i0020 }]
expectedFailures:
    cells:
        ref: "#3846"
        reason: "a collect of annotations is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-bad-collect-type at "componentType=\"annotation\""'
            - 'after the load: unexpected error cells-not-indexable at "$c[1].text"'
            - 'after the load: unexpected error cells-not-indexable at "$c[2].text"'
```

```yaml case
name: a copy of a list, given entries or none, has its source's as they were written, not linked, and a name among them reached through the copy, or through a copy of it, is the copy's, through a reload
doenetML: |
    <mathInput name="mi">$l.h</mathInput>
    <p name="p"><list name="l" type="math"><math name="h">1</math> 2</list>|<list name="c" type="math" copy="$l">3 4</list>|<list name="d" type="math" copy="$c"/>|<list name="e" type="math" copy="$l"/></p>
    <p name="q">$c.numItems $d.numItems|$c.h|$d.h|$e.h|<math extend="$c.h"/></p>
    <p name="r"><list name="u">1 2</list>|<list copy="$u">3 4</list>|<list name="t" type="text">a b</list>|<list type="text" copy="$t"><text>c</text></list></p>
expect:
    showsOf:
        - { name: p, shows: "1, 2|1, 2, 3, 4|1, 2, 3, 4|1, 2" }
        - { name: q, shows: "4 4|1|1|1|1" }
        - { name: r, shows: "1, 2|1, 2, 3, 4|a, b|a, b, c" }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { showsOf: [{ name: p, shows: "7, 2|1, 2, 3, 4|1, 2, 3, 4|1, 2" }, { name: q, shows: "4 4|1|1|1|1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "7, 2|1, 2, 3, 4|1, 2, 3, 4|1, 2" }, { name: q, shows: "4 4|1|1|1|1" }] } }
expectedFailures:
    cells:
        ref: "#4438"
        reason: "the copies' entries follow the source's"
        fails:
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): q shows'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): q shows'
```

```yaml case
name: entries written in a copy of a matrix's row or column replace the source's, a point too, as the coordinates of one row do
doenetML: |
    <setup><matrix><row name="r">1 2</row><row>3 4</row></matrix><matrix><column name="k">1 2</column></matrix></setup>
    <p name="p"><matrix><row copy="$r">5</row></matrix>|<matrix><column copy="$k">5</column></matrix>|<matrix><column copy="$k"><point>(3,4)</point></column></matrix></p>
    <p name="q"><matrix><row copy="$r">5 <point>(3,4)</point></row></matrix></p>
    <p name="alone"><matrix><row>5 <point>(3,4)</point></row></matrix></p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{bmatrix} 5 \\end{bmatrix}|\\begin{bmatrix} 5 \\end{bmatrix}|\\begin{bmatrix} (3, 4) \\end{bmatrix}" }
        - { name: q, shows: "\\begin{bmatrix} 5 & (3, 4) \\end{bmatrix}" }
        - { name: alone, shows: "\\begin{bmatrix} 5 & (3, 4) \\end{bmatrix}" }
expectedFailures:
    cells:
        ref: "#4966"
        reason: "what is written in the copy is added to the source's entries"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: vectors written in a copy of a controlVectors or a bezierControls replace the source's controls, as on the tag written alone, a math or a reference to a vector too
doenetML: |
    <setup><vector name="v">(5,6)</vector></setup>
    <graph>
        <curve through="(1,2) (3,4) (5,1)"><bezierControls><controlVectors name="cv">(1,1)</controlVectors></bezierControls></curve>
        <curve name="c" through="(1,2) (3,4) (5,1)"><bezierControls><controlVectors copy="$cv">(2,2)</controlVectors></bezierControls></curve>
        <curve name="d" through="(1,2) (3,4) (5,1)"><bezierControls><controlVectors>(2,2)</controlVectors></bezierControls></curve>
        <curve through="(0,0) (2,2)"><bezierControls name="b">(1,1) (1,1)</bezierControls></curve>
        <curve name="e" through="(0,0) (2,2)"><bezierControls copy="$b"><vector>(3,4)</vector> $v</bezierControls></curve>
        <curve name="f" through="(0,0) (2,2)"><bezierControls><vector>(3,4)</vector> $v</bezierControls></curve>
        <curve name="g" through="(0,0) (2,2)"><bezierControls copy="$b"><math>(7,8)</math></bezierControls></curve>
    </graph>
    <p name="p">$c.controlVectors[1][1] $c.controlVectors[1][2] $c.controlVectors[2][1] $c.controlVectors[2][2] $c.controlVectors[3][1] $c.controlVectors[3][2]</p>
    <p name="q">$d.controlVectors[1][1] $d.controlVectors[1][2] $d.controlVectors[2][1] $d.controlVectors[2][2] $d.controlVectors[3][1] $d.controlVectors[3][2]</p>
    <p name="r">$e.controlVectors[1][1] $e.controlVectors[1][2] $e.controlVectors[2][1] $e.controlVectors[2][2]|$f.controlVectors[1][1] $f.controlVectors[1][2] $f.controlVectors[2][1] $f.controlVectors[2][2]</p>
    <p name="s">$g.controlVectors[1][1] $g.controlVectors[1][2]</p>
expect:
    showsOf:
        - { name: p, shows: "(2, 2) (-2, -2) (-0.536, 0.0531) (0.536, -0.0531) (-0.533, 0.8) (0.533, -0.8)" }
        - { name: q, shows: "(2, 2) (-2, -2) (-0.536, 0.0531) (0.536, -0.0531) (-0.533, 0.8) (0.533, -0.8)" }
        - { name: r, shows: "(3, 4) (-3, -4) (5, 6) (-5, -6)|(3, 4) (-3, -4) (5, 6) (-5, -6)" }
        - { name: s, shows: "(7, 8) (-7, -8)" }
expectedFailures:
    cells:
        ref: "#4967"
        reason: "a copy of controlVectors, a name on bezierControls, and a vector or a math among the controls are refused"
        fails:
            - 'after the load: r shows'
            - 'after the load: s shows'
            - 'after the load: unexpected error cells-unsupported-attribute at "copy=\"$cv\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "name=\"b\""'
            - 'after the load: unexpected error cells-unsupported at "<curve name=\"e\" through=\"(0,0) (2,2)\"><bezierControls copy=\"$b\"><vector>(3,4)</vector> $v</bezierControls></curve>"'
            - 'after the load: unexpected error cells-unsupported at "<curve name=\"f\" through=\"(0,0) (2,2)\"><bezierControls><vector>(3,4)</vector> $v</bezierControls></curve>"'
            - 'after the load: unexpected error cells-unsupported at "<curve name=\"g\" through=\"(0,0) (2,2)\"><bezierControls copy=\"$b\"><math>(7,8)</math></bezierControls></curve>"'
```

```yaml case
name: a point written beside a math in a copy of a bezierControls, which takes none, is a warning and is ignored
doenetML: |
    <graph>
        <curve through="(0,0) (2,2)"><bezierControls name="b">(1,1) (1,1)</bezierControls></curve>
        <curve name="g" through="(0,0) (2,2)"><bezierControls copy="$b"><math>(7,8)</math> <point>(1,2)</point></bezierControls></curve>
    </graph>
    <p name="p">$g.controlVectors[1][1]|$g.controlVectors[1][2]</p>
expect:
    showsOf: [{ name: p, shows: "(7, 8)|(-7, -8)" }]
    diagnostics: [{ level: warning, marks: "<bezierControls copy=\"$b\"><math>(7,8)</math> <point>(1,2)</point></bezierControls>", code: doenet-w0107 }]
expectedFailures:
    cells:
        ref: "#4967"
        reason: "a name on bezierControls and a math among the controls are refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "<bezierControls copy=\"$b\"><math>(7,8)</math> <point>(1,2)</point></bezierControls>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "name=\"b\""'
            - 'after the load: unexpected error cells-unsupported at "<curve name=\"g\" through=\"(0,0) (2,2)\"><bezierControls copy=\"$b\"><math>(7,8)</math> <point>(1,2)</point></bezierControls></curve>"'
```

```yaml case
name: a choice written in a copy of a choice input comes after the source's
doenetML: |
    <choiceInput name="a"><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput name="b" copy="$a"><choice>c</choice></choiceInput>
    <p name="p">$b.choiceTexts</p>
expect: { showsOf: [{ name: p, shows: "a, b, c" }] }
expectedFailures:
    cells:
        ref: "#4426"
        reason: "the source's choices are left out"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a point, a circle or a label that a copy of a number, a text or a point doesn't take is a warning and is ignored, the label by reference too, through a reload
doenetML: |
    <setup><number name="n">2</number><text name="t">hi</text><label name="lab">M</label><point name="P">(1,2)</point></setup>
    <p name="p"><number copy="$n"><point/></number>|<number copy="$n"><label>L</label></number></p><p name="q"><number copy="$n"><circle/></number></p>
    <p name="r"><text copy="$t"><label>L</label></text>|<text copy="$t">$lab</text></p><p name="s"><point copy="$P"><circle/></point></p>
expect:
    showsOf: [{ name: p, shows: "2|2" }, { name: q, shows: "2" }, { name: r, shows: "hi|hi" }, { name: s, shows: "(1, 2)" }]
    diagnostics:
        - { level: warning, marks: "<number copy=\"$n\"><point/></number>", code: doenet-w0107 }
        - { level: warning, marks: "<number copy=\"$n\"><circle/></number>", code: doenet-w0107 }
        - { level: warning, marks: "<number copy=\"$n\"><label>L</label></number>", code: doenet-w0107 }
        - { level: warning, marks: "<text copy=\"$t\"><label>L</label></text>", code: doenet-w0107 }
        - { level: warning, marks: "<text copy=\"$t\">$lab</text>", code: doenet-w0107 }
        - { level: warning, marks: "<point copy=\"$P\"><circle/></point>", code: doenet-w0107 }
steps:
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "2|2" }, { name: q, shows: "2" }, { name: r, shows: "hi|hi" }, { name: s, shows: "(1, 2)" }]
          diagnostics:
              - { level: warning, marks: "<number copy=\"$n\"><point/></number>", code: doenet-w0107 }
              - { level: warning, marks: "<number copy=\"$n\"><circle/></number>", code: doenet-w0107 }
              - { level: warning, marks: "<number copy=\"$n\"><label>L</label></number>", code: doenet-w0107 }
              - { level: warning, marks: "<text copy=\"$t\"><label>L</label></text>", code: doenet-w0107 }
              - { level: warning, marks: "<text copy=\"$t\">$lab</text>", code: doenet-w0107 }
              - { level: warning, marks: "<point copy=\"$P\"><circle/></point>", code: doenet-w0107 }
expectedFailures:
    cells:
        ref: "#4968"
        reason: "what the tag doesn't take replaces its value or is an error, with no warning at the copy, and a label in a number is dropped with none"
        fails:
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: s shows'
            - 'after the load: no warning at "<number copy=\"$n\"><circle/></number>"'
            - 'after the load: no warning at "<number copy=\"$n\"><label>L</label></number>"'
            - 'after the load: no warning at "<text copy=\"$t\"><label>L</label></text>"'
            - 'after the load: no warning at "<text copy=\"$t\">$lab</text>"'
            - 'after the load: no warning at "<point copy=\"$P\"><circle/></point>"'
            - 'after the load: unexpected warning doenet-w0203 at "<circle/>"'
            - 'after the load: unexpected error cells-unsupported at "<point copy=\"$P\"><circle/></point>"'
            - 'after step 1 (reload): q shows'
            - 'after step 1 (reload): r shows'
            - 'after step 1 (reload): s shows'
            - 'after step 1 (reload): no warning at "<number copy=\"$n\"><circle/></number>"'
            - 'after step 1 (reload): no warning at "<number copy=\"$n\"><label>L</label></number>"'
            - 'after step 1 (reload): no warning at "<text copy=\"$t\"><label>L</label></text>"'
            - 'after step 1 (reload): no warning at "<text copy=\"$t\">$lab</text>"'
            - 'after step 1 (reload): no warning at "<point copy=\"$P\"><circle/></point>"'
            - 'after step 1 (reload): unexpected warning doenet-w0203 at "<circle/>"'
            - 'after step 1 (reload): unexpected error cells-unsupported at "<point copy=\"$P\"><circle/></point>"'
```

```yaml case
name: a number, a text, a reference in a tuple, a math or a point written in a copy of a point, a line, a function or an m makes its value, as on the tag written alone
doenetML: |
    <setup><number name="a">5</number><point name="P">(1,2)</point><line name="l">y=x</line><function name="f">x^2</function><m name="mm">x</m></setup>
    <p name="p"><point copy="$P">($a, 4)</point>|<line copy="$l"><math>y=2x</math></line>|<function copy="$f">$a x</function></p>
    <p name="q"><point copy="$P"><number>3</number></point>|<point copy="$P"><text>(5,6)</text></point></p>
    <p name="r"><m copy="$mm"><point>(3,4)</point></m></p>
expect: { showsOf: [{ name: p, shows: "(5, 4)|y = 2 x|5 x" }, { name: q, shows: "3|(5, 6)" }, { name: r, shows: "( 3, 4 )" }] }
expectedFailures:
    cells:
        ref: "#4969, #4966"
        reason: "a point holding a number or a text is refused, and what is written in a copy of an m is added to the source's"
        fails:
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: unexpected error cells-bad-math at "<point copy=\"$P\"><number>3</number></point>"'
            - 'after the load: unexpected error cells-bad-math at "<point copy=\"$P\"><text>(5,6)</text></point>"'
```

```yaml case
name: a reference to a point written in a copy of a text or a text input reads its coordinates
doenetML: |
    <setup><point name="P">(8,9)</point><text name="t">hi</text></setup>
    <textInput name="ti" prefill="hi"/>
    <p name="p"><text copy="$t">$P</text></p><p name="q"><textInput name="ti2" copy="$ti">$P</textInput></p>
expect: { showsOf: [{ name: p, shows: "(8, 9)" }, { name: q, shows: "[(8, 9)]" }] }
expectedFailures:
    cells:
        ref: "#4979"
        reason: "a point in a text input is refused"
        fails:
            - 'after the load: q shows'
            - 'after the load: unexpected error cells-value-does-not-fit at "<textInput name=\"ti2\" copy=\"$ti\">$P</textInput>"'
```

```yaml case
name: a point written in a copy of a text is its coordinates and replaces the source's text, as in a text written alone
doenetML: |
    <setup><text name="t">hi</text></setup>
    <p><text copy="$t"><point>(3,4)</point></text>|<text><point>(3,4)</point></text></p>
expect: { shows: "(3, 4)|(3, 4)" }
expectedFailures:
    js:
        ref: "#3254"
        reason: "the point is left out with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected warning doenet-w0107 at "<text copy=\"$t\"><point>(3,4)</point></text>"'
            - 'after the load: unexpected warning doenet-w0107 at "<text><point>(3,4)</point></text>"'
```

```yaml case
name: a line written in a copy of a number replaces its value, and is the blank it is in a number written alone
doenetML: |
    <setup><number name="n">2</number></setup>
    <p><number copy="$n">5</number>|<number copy="$n"><line through="(0,0) (1,2)"/></number></p>
expect:
    shows: "5|＿"
    diagnostics: [{ level: warning, marks: '<line through="(0,0) (1,2)"/>', code: doenet-w0203 }]
expectedFailures:
    js:
        ref: "#3210"
        reason: "the blank is NaN"
        fails:
            - 'after the load: shows'
```

### COPIES-1.11: a `<label>` or description written on a copy replaces only the source's

**Rule.** A `<label>`, `<shortDescription>` or `<description>` written on a copy replaces the
source's, and leaves the content; one not written comes from the source.

**Examples.**
| Written | Result |
|---|---|
| `<point name="P"><label>A</label>(1,2)</point><point name="c" copy="$P"><label>B</label></point><p>$P.label $c.label</p>` | shows `(1, 2) (1, 2) A B` |

**Related.** REFERENCES-1.7, COPIES-1.10, INHERITANCE-1.9.

**Status.** Holds.

**Cases.**

```yaml case
name: a label written on a copy replaces the source's, and the rest is the source's
doenetML: <point name="P"><label>A</label>(1,2)</point><point name="c" copy="$P"><label>B</label></point><p>$P.label $c.label</p>
expect: { shows: "(1, 2) (1, 2) A B" }
```

### COPIES-1.12: a copy may change what an extend can't: a `<module>`'s attributes, a repeat's or a case's content

**Rule.** A copy is written again, so it may change what an `extend` can't (REFERENCES-1.9): a
`<module>`'s declared attributes, and the attributes that decide a repeat's iterations (`for`,
`from`, `to`, `valueName`, `indexName`) or a `<conditionalContent>`'s case (`condition`). A
`condition` written on a copy is the condition of the one case a `condition` makes, and children
written in that copy join the case, after the source's (COPIES-1.10); on a copy of a
`<conditionalContent>` written with `<case>` or `<else>` children, even one, it is ignored, with a
warning, as it is when written on such a tag (the conditions are its cases',
conditionalContent.condition-with-cases).

**Examples.**
| Written | Result |
|---|---|
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module copy="$m" item="banana"/>` | shows `I like apple. I like banana.` |
| `<p><repeatForSequence name="r" from="1" to="2" valueName="v">$v</repeatForSequence></p><p><repeatForSequence copy="$r" to="3"/></p>` | shows `1, 2 1, 2, 3` |
| `<conditionalContent name="cc" condition="true"><p>shown</p></conditionalContent><conditionalContent copy="$cc" condition="false"/>` | shows `shown` |
| `<booleanInput name="b"/><conditionalContent name="c" condition="$b"><text>yes</text></conditionalContent><p><conditionalContent copy="$c" condition="true"><text>more</text></conditionalContent></p>` | shows `[false]`, then `yesmore`, whatever `b` is |
| `<module extend="$m" item="banana"/>` | an error at load (REFERENCES-1.9) |

**Exceptions.** On a `copyWithState`, an attribute that decides a random choice is an error:
COPIES-1.3.

**Related.** REFERENCES-1.9, PLACEMENT-1.3, COPIES-1.1, COPIES-1.3, NAMES-1.5.

**Status.** Holds.

**Cases.**

```yaml case
name: a copy of a module sets its declared attributes
doenetML: <module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module copy="$m" item="banana"/>
expect: { shows: I like apple. I like banana. }
```

```yaml case
name: an attribute deciding a repeat's iterations applies on a copy
doenetML: <p><repeatForSequence name="r" from="1" to="2" valueName="v">$v</repeatForSequence></p><p><repeatForSequence copy="$r" to="3"/></p>
expect: { shows: "1, 2 1, 2, 3" }
```

```yaml case
name: a condition written on a copy of a conditionalContent applies
doenetML: <conditionalContent name="cc" condition="true"><p>shown</p></conditionalContent><conditionalContent copy="$cc" condition="false"/>
expect: { shows: shown }
```

```yaml case
name: for written on a copy of a repeat makes its iterations, and a reference to the copy shows them
doenetML: |
    <p><repeat for="x y" name="r" valueName="x" indexName="i"><math>$i$x</math></repeat></p>
    <p><repeat copy="$r" for="q p" name="r2" /></p>
    <p>$r2</p>
expect: { shows: "1x, 2y 1q, 2p 1q, 2p" }
```

```yaml case
name: a copy of a module in an iteration, of a repeat or a repeatForSequence, sets its attribute from the iteration's value
doenetML: |
    <module name="mod"><moduleAttributes><number name="num">1</number></moduleAttributes><p>$num</p></module>
    <repeat for="5 6" valueName="v" type="number"><module copy="$mod" num="$v" /></repeat>
    <repeatForSequence from="5" to="6" valueName="w"><module copy="$mod" num="$w" /></repeatForSequence>
expect: { shows: "1 5 6 5 6" }
```

```yaml case
name: a condition written on a copy of a conditionalContent written with a case or an else is ignored, with a warning at it, and one its source ignores isn't given to its copy
doenetML: |
    <p><conditionalContent name="c1"><case condition="false">yes</case><else>no</else></conditionalContent></p>
    <p><conditionalContent name="c2"><case condition="true">one</case></conditionalContent></p>
    <p><conditionalContent name="c3"><else>other</else></conditionalContent></p>
    <p><conditionalContent name="c4" condition="2>3"><case>four</case></conditionalContent></p>
    <p name="q"><conditionalContent copy="$c1" condition="1=1"/>|<conditionalContent copy="$c2" condition="1=2"/>|<conditionalContent copy="$c3" condition="1>2"/>|<conditionalContent copy="$c4"/></p>
expect:
    shows: "no one other four no|one|other|four"
    diagnostics:
        - { level: warning, marks: condition="2>3", code: doenet-w0079 }
        - { level: warning, marks: condition="1=1", code: doenet-w0079 }
        - { level: warning, marks: condition="1=2", code: doenet-w0079 }
        - { level: warning, marks: condition="1>2", code: doenet-w0079 }
```

```yaml case
name: a condition written on a copy of a conditionalContent of one case is its condition, a reference in it followed; a copy with none keeps the source's, and a copy with state takes the one written
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="c" condition="$b"><text>yes</text></conditionalContent>
    <p name="q"><conditionalContent copy="$c" condition="true"/>|<conditionalContent copy="$c" condition="not $b"/>|<conditionalContent copy="$c"/>|<conditionalContent copyWithState="$c" condition="true"/></p>
expect: { showsOf: [{ name: q, shows: "yes|yes||yes" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "yes||yes|yes" }] } }
```

```yaml case
principle: COPIES-1.10
name: children written in a copy of a conditionalContent of one case join that case, under the copy's condition
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="c" condition="$b"><text>yes</text></conditionalContent>
    <p name="q"><conditionalContent copy="$c" condition="true"><text>more</text></conditionalContent></p>
expect: { showsOf: [{ name: q, shows: "yesmore" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "yesmore" }] } }
expectedFailures:
    js:
        ref: "#4764"
        reason: "the written child makes a case of its own, shown while b is false, and the source's case keeps its own condition"
        fails:
            - "after the load: q shows"
            - "after step 1 (setBoolean): q shows"
```

```yaml case
principle: COPIES-1.10
name: valueName and indexName written on a copy of a repeat name its own values, in what it copies and in the children written in it, and the copy follows its source's sequence
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p><repeatForSequence from="$n" to="3" valueName="v" indexName="j" name="r"><number>$v</number></repeatForSequence></p>
    <p><repeatForSequence copy="$r" valueName="u"><text>x</text><number>2$u</number></repeatForSequence></p>
    <p><repeatForSequence copy="$r" indexName="i"><number>10$i</number></repeatForSequence></p>
    <p><repeat for="1 2" valueName="v" name="r2"><number>$v</number></repeat></p>
    <p><repeat copy="$r2" valueName="u" indexName="i"><number>$u$i</number></repeat></p>
    <p><repeatForSequence from="1" to="2" name="r4"><number>7</number></repeatForSequence></p>
    <p><repeatForSequence copy="$r4" valueName="u"><number>2$u</number></repeatForSequence></p>
    <p><repeatForSequence copy="$r" valueName="v"><number>2$v</number></repeatForSequence></p>
expect: { shows: "[1] 1, 2, 3 1x2, 2x4, 3x6 110, 220, 330 1, 2 11, 24 7, 7 72, 74 12, 24, 36" }
steps:
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] 2, 3 2x4, 3x6 210, 320 1, 2 11, 24 7, 7 72, 74 24, 36" } }
expectedFailures:
    cells:
        ref: "#4753"
        reason: "a valueName or indexName written on a copy leaves the source's $v unknown, an error box in each iteration of the source and of the copies"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$v"'
            - 'after the load: unexpected error doenet-w0104 at "$v"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error doenet-w0104 at "$v"'
            - 'after step 1 (typeMath): unexpected error doenet-w0104 at "$v"'
```

```yaml case
name: a copy of a select in error that writes a number of picks it can make picks, and only the source is in error
principle: DIAGNOSTICS-2.4
doenetML: |
    <p name="p">[<select name="s" numToSelect="3"><option><text>a</text></option></select>]</p>
    <p name="q">[<select copy="$s" numToSelect="1"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[a]" }]
    diagnostics:
        - { level: error, marks: <select name="s" numToSelect="3"><option><text>a</text></option></select>, code: doenet-e0035 }
expectedFailures:
    cells:
        ref: "#5079"
        reason: "the copy is refused too"
        fails:
            - 'after the load: q shows'
            - 'after the load: unexpected error cells-banned at "<select copy=\"$s\" numToSelect=\"1\"/>"'
```

### COPIES-1.13: what a copy holds is reached through the copy's own name

**Rule.** What a copy holds is reached through the copy's own name, and is the copy's, not the
source's. A copy with no name adds no names to the document.

**Examples.**
| Written | Result |
|---|---|
| `<p name="p"><textInput name="t" prefill="hi"/></p><p name="c" copy="$p"/><p>$c.t</p>` | shows `[hi] [hi] hi`. Type `yo` in `c.t`: `[hi] [yo] yo` |

**Related.** REFERENCES-1.10, NAMES-1.4, COPIES-1.4.

**Status.** Holds.

**Cases.**

```yaml case
name: what a copy holds is reached through the copy's name, and is the copy's
doenetML: <p name="p"><textInput name="t" prefill="hi"/></p><p name="c" copy="$p"/><p>$c.t</p>
expect: { shows: "[hi] [hi] hi" }
steps:
    - do: typeText
      name: c.t
      value: yo
      expect: { shows: "[hi] [yo] yo" }
```

## Consistency

### COPIES-2.1: a copy of a reference pastes what the reference points to

**Rule.** `copy="$r"`, where `r` is `<T extend="$m" …/>`, pastes m's DoenetML with r's written
attributes on top: `r` has no DoenetML of its own beyond its attributes. The copy then behaves as
that DoenetML written out would: it follows and writes what m's definition refers to, whichever
tag it is, and the attributes on the copy reach its content as they would on m. A copy of an
`extend` of a property holds the value (COPIES-1.5).

**Examples.**
| Written | Result |
|---|---|
| `<number name="a">1</number><graph><point name="P">($a, 0)</point><point name="r" extend="$P"/><point name="c" copy="$r"/></graph><p>$c</p>` | shows `1 [graph] (1, 0)`. Drag `c` to (3, 0): `3 [graph] (3, 0)` |
| `<math name="m">1.23456</math><math name="r" extend="$m" displayDigits="2"/><math copy="$r"/>` | shows `1.23 1.2 1.2` |
| `<mathInput name="a" prefill="2"/><setup><line name="l" equation="y=$a x"/><line name="r" extend="$l"/><line copy="$r" name="c"/></setup><p>$c.equation</p>` | shows `[2] y = 2 x`. Type `3` in `a`: `[3] y = 3 x` |
| `<graph name="g"><point name="B">(3,4)</point></graph><graph extend="$g" name="g2"/><graph copy="$g2" name="g3" styleNumber="4"/><p>$g3.B.styleNumber</p>` | shows `[graph] [graph] [graph] 4` |

**Related.** COPIES-1.1, COPIES-1.5, REFERENCES-1.9, INHERITANCE-1.5.

**Status.** Known violation: #4418 (the cells core: a copy of an `extend` of a property keeps
following it).

**Cases.**

```yaml case
name: "a copy of an extend pastes what the extend names: it follows and writes what that refers to"
doenetML: <number name="a">1</number><graph><point name="P">($a, 0)</point><point name="r" extend="$P"/><point name="c" copy="$r"/></graph><p>$c</p>
expect: { shows: "1 [graph] (1, 0)" }
steps:
    - do: drag
      name: c
      to: [3, 0]
      expect: { shows: "3 [graph] (3, 0)" }
```

```yaml case
name: a copy of an extend takes the extend's written attributes on top
doenetML: <math name="m">1.23456</math><math name="r" extend="$m" displayDigits="2"/><math copy="$r"/>
expect: { shows: 1.23 1.2 1.2 }
```

```yaml case
name: a copy of an extend of a line follows what the line's equation refers to
doenetML: <mathInput name="a" prefill="2"/><setup><line name="l" equation="y=$a x"/><line name="r" extend="$l"/><line copy="$r" name="c"/></setup><p>$c.equation</p>
expect: { shows: "[2] y = 2 x" }
steps:
    - do: typeMath
      name: a
      value: "3"
      expect: { shows: "[3] y = 3 x" }
```

```yaml case
name: an attribute on a copy of an extend reaches the copy's content
doenetML: <graph name="g"><point name="B">(3,4)</point></graph><graph extend="$g" name="g2"/><graph copy="$g2" name="g3" styleNumber="4"/><p>$g3.B.styleNumber</p>
expect: { shows: "[graph] [graph] [graph] 4" }
```

```yaml case
principle: [COPIES-1.1, COPIES-1.5]
name: a copy of an extend of a list pastes the list, and one of an extend of a property its values, neither linked to its source, through a reload
doenetML: |
    <mathInput name="m" prefill="a"/>
    <list name="l" type="math">$m <math>y</math></list>
    <mathInput name="ml2" bindValueTo="$l[2]"/>
    <list name="e" extend="$l"/>
    <list name="e2" extend="$e"/>
    <list name="ce" copy="$e2"/>
    <mathInput name="mce2" bindValueTo="$ce[2]"/>
    <graph><point name="P">(1,2)</point></graph>
    <list name="ex" extend="$P.xs"/>
    <list name="cex" copy="$ex"/>
    <mathInput name="mcex1" bindValueTo="$cex[1]"/>
expect: { shows: "[a] a, y [y] a, y a, y a, y [y] [graph: point] 1, 2 1, 2 [1]" }
steps:
    - { do: typeMath, name: m, value: "b", expect: { shows: "[b] b, y [y] b, y b, y b, y [y] [graph: point] 1, 2 1, 2 [1]" } }
    - { do: typeMath, name: ml2, value: "q", expect: { shows: "[b] b, q [q] b, q b, q b, y [y] [graph: point] 1, 2 1, 2 [1]" } }
    - { do: typeMath, name: mce2, value: "w", expect: { shows: "[b] b, q [q] b, q b, q b, w [w] [graph: point] 1, 2 1, 2 [1]" } }
    - { do: typeMath, name: mcex1, value: "9", expect: { shows: "[b] b, q [q] b, q b, q b, w [w] [graph: point] 1, 2 9, 2 [9]" } }
    - { do: reload, expect: { shows: "[b] b, q [q] b, q b, q b, w [w] [graph: point] 1, 2 9, 2 [9]" } }
expectedFailures:
    cells:
        ref: "#4438, #2989"
        reason: "a copy of an extended list stays linked: a value typed into the list's <math> reaches the copy and one typed into the copy the list; a point has no xs property, so $P.xs extends as an entry too many, the last blank, and the copy of it and the input bound to its entry are empty"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (reload): shows"
```

```yaml case
principle: COPIES-1.2
name: a copyWithState of an extend of a repeat as a list pastes the repeat, not linked to the repeat's values, through a reload
doenetML: |
    <setup><repeat name="r" for="1 2" valueName="v"><math>2$v</math></repeat></setup>
    <p><list name="e" extend="$r"/></p>
    <p><list name="c" copyWithState="$e"/></p>
    <mathInput name="ic" bindValueTo="$c[1]"/><mathInput name="ie" bindValueTo="$e[2]"/>
expect: { shows: "2 1, 2 2 2 1, 2 2 [2 1][2 2]" }
steps:
    - { do: typeMath, name: ic, value: "50", expect: { shows: "2 1, 2 2 2 25, 2 2 [2 25][2 2]" } }
    - { do: typeMath, name: ie, value: "60", expect: { shows: "2 1, 2 30 2 25, 2 2 [2 25][2 30]" } }
    - { do: reload, expect: { shows: "2 1, 2 30 2 25, 2 2 [2 25][2 30]" } }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "a math's inverse writes a part only where the new value has its shape, so 2$v asked for 50 solves nothing (the current core gives v = 25): both inputs snap back"
        fails:
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
            - 'after step 3 (reload): shows'
```

```yaml case
principle: [COPIES-1.9, COPIES-1.1, INHERITANCE-1.7]
name: a copy of a list, of a copy or an extend of it, or of a group as a list, takes the attributes written on its source, a reference in them followed, and a later change to the source's attribute doesn't reach it
doenetML: |
    <booleanInput name="h" prefill="true"/>
    <setup>
        <list name="ml" type="math" hide="$h" displayDigits="2">1.2345 2</list>
        <list name="mf" type="math" hide="$h" fixed displayDigits="2">1.2345 2</list>
        <point name="P" hide labelIsName>(1,2)</point>
        <list name="pl" type="point" fixed>(1,2) (3,4)</list>
        <group name="g"><math hide displayDigits="2">1.2345</math><math>2.3456</math></group>
        <group name="gh" hide><math>1</math></group>
        <list name="m5" type="math" hide displayDigits="5" styleNumber="2">1.23456789 2</list>
        <math name="m" hide displayDigits="5">1.23456789</math>
    </setup>
    <p name="pa"><list extend="$ml" name="le"/>|<list copy="$le" name="c"/>|<list extend="$P" name="eP"/>|<list copy="$eP" name="cP"/></p>
    <p name="pb"><list copy="$mf" name="d"/>|<list copy="$d" name="dd"/>|<list copy="$pl" name="cpl"/>|<list copy="$cpl" name="ccpl"/>|<point copy="$ccpl[1]" name="Q"/>|<list extend="$dd" name="edd"/></p>
    <p name="pg"><list name="ge">$g</list>|<list copy="$g" name="gc"/>|<list copy="$gc" name="gcc"/>|<list extend="$gh" name="eh"/>|<list copy="$gh" name="ch"/>|<list copy="$ch" name="cch"/></p>
    <p name="p1"><list copy="$m5" name="k"/>|<list copy="$m5" name="ks" hide="false"/>|<math copy="$m" name="cm"/></p>
    <booleanInput name="bl"/>
    <list name="ul" type="math" hide="false">1 2</list><math name="um" hide="false" unordered="$bl">1</math>
    <list copy="$ul" name="uc"/><math copy="$um" name="ucm"/><list extend="$ul" name="ue"/>
    <booleanInput name="bh" bindValueTo="$ul.hide"/><booleanInput name="bm" bindValueTo="$um.hide"/>
    <p name="v">$le.hidden $c.hidden $cP.hidden|$d.hidden $d.fixed $dd.hidden $dd.fixed $edd.hidden $edd.fixed $cpl.fixed $ccpl.fixed $Q.fixed|$ge.hidden $gc.hidden $gcc.hidden $eh.hidden $ch.hidden $cch.hidden|$cm.hidden $k.hidden $k.styleNumber $ks.hidden</p>
    <p name="u">$ul.hidden $uc.hidden $ue.hidden $um.hidden $ucm.hidden|$um.unordered $ucm.unordered</p>
expect:
    showsOf:
        - { name: pa, shows: "|||" }
        - { name: p1, shows: "|1.2346, 2|" }
        - { name: v, shows: "true true true|true true true true true true true true true|false false false true true true|true true 2 false" }
        - { name: u, shows: "false false false false false|false false" }
steps:
    - do: setBoolean
      name: h
      value: false
      expect:
          showsOf:
              - { name: pa, shows: "1.2, 2|1.2, 2||" }
              - { name: pb, shows: "1.2, 2|1.2, 2|( 1, 2 ), ( 3, 4 )|( 1, 2 ), ( 3, 4 )|( 1, 2 )|1.2, 2" }
              - { name: v, shows: "false false true|false true false true false true true true true|false false false true true true|true true 2 false" }
    - { do: setBoolean, name: bh, value: true, expect: { showsOf: [{ name: u, shows: "true false true false false|false false" }] } }
    - { do: setBoolean, name: bm, value: true, expect: { showsOf: [{ name: u, shows: "true false true true false|false false" }] } }
    - { do: setBoolean, name: bl, value: true, expect: { showsOf: [{ name: u, shows: "true false true true false|true true" }] } }
expectedFailures:
    cells:
        ref: "#2982, #4597, #4747, #4749, #4766"
        reason: "a list has no hidden or styleNumber property, nor a math hidden; a list made from a group is refused (e0065, cells-list-of-lists), and a copy of one is boxed; unordered from a reference on a math is an error (e0090); the extend of a copy of a copy of the list shows 0, 1"
        fails:
            - 'after the load: v shows'
            - 'after the load: unexpected error cells-list-of-lists at "$g"'
            - 'after the load: unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
            - 'after step 1 (setBoolean): v shows'
            - 'after step 1 (setBoolean): unexpected error cells-list-of-lists at "$g"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-list-of-lists at "$g"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-list-of-lists at "$g"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
            - 'after step 4 (setBoolean): u shows'
            - 'after step 4 (setBoolean): unexpected error cells-list-of-lists at "$g"'
            - 'after step 4 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after step 4 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after step 4 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
```

```yaml case
name: a copy of an extend of a point keeps the reference in its coordinates, which it follows and writes, and holds the other as it was when copied
doenetML: |
    <mathInput name="mi" prefill="1"/><setup><number name="a">$mi</number></setup>
    <graph><point name="P">($a, 0)</point><point name="Q" extend="$P"/><point name="C" copy="$Q"/></graph>
    <p name="p">$P $Q $C</p>
expect: { showsOf: [{ name: p, shows: "(1,0) (1,0) (1,0)" }] }
steps:
    - do: drag
      name: P
      to: [1, 7]
      expect: { showsOf: [{ name: p, shows: "(1,7) (1,7) (1,0)" }] }
    - do: typeMath
      name: mi
      value: "5"
      expect: { showsOf: [{ name: p, shows: "(5,7) (5,7) (5,0)" }] }
    - do: drag
      name: C
      to: [9, 3]
      expect: { shows: "[9] [graph] (9,7) (9,7) (9,3)" }
```

```yaml case
name: a copy of an extend of a point written with numbers holds them, whichever of the two is dragged
doenetML: |
    <graph><point name="R">(4,4)</point><point name="S" extend="$R"/><point name="T" copy="$S"/></graph>
    <p name="p">$R $S $T</p>
expect: { showsOf: [{ name: p, shows: "(4,4) (4,4) (4,4)" }] }
steps:
    - do: drag
      name: R
      to: [6, 6]
      expect: { showsOf: [{ name: p, shows: "(6,6) (6,6) (4,4)" }] }
    - do: drag
      name: T
      to: [1, 2]
      expect: { showsOf: [{ name: p, shows: "(6,6) (6,6) (1,2)" }] }
```

```yaml case
name: a copy of an extend of a vector keeps the reference in its displacement, which it follows and writes, and holds the other as it was when copied
doenetML: |
    <mathInput name="mi" prefill="3"/><setup><number name="a">$mi</number></setup>
    <graph><vector name="V">($a, 2)</vector><vector name="W" extend="$V"/><vector name="X" copy="$W"/></graph>
    <p name="p">$V.head $W.head $X.head</p>
expect: { showsOf: [{ name: p, shows: "(3,2) (3,2) (3,2)" }] }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { showsOf: [{ name: p, shows: "(5,2) (5,2) (5,2)" }] }
    - do: drag
      name: V
      to: [5, 7]
      expect: { showsOf: [{ name: p, shows: "(5,7) (5,7) (5,2)" }] }
    - do: drag
      name: X
      to: [9, 4]
      expect: { shows: "[9] [graph] (9,7) (9,7) (9,4)" }
```

```yaml case
name: a copy of an extend of a vector, written with its ends or its displacement, has its tail and head
doenetML: |
    <graph><vector name="w" tail="(1,1)" head="(4,3)"/><vector name="w2" extend="$w"/><vector name="w3" copy="$w2"/>
    <vector name="p">(1,2)</vector><vector name="p2" extend="$p"/><vector name="p3" copy="$p2"/></graph>
    <p name="q">$w3.tail $w3.head|$p3.tail $p3.head</p>
expect:
    showsOf: [{ name: q, shows: "(1,1) (4,3)|(0,0) (1,2)" }]
    renders: { w3: { tail: [1, 1], head: [4, 3] }, p3: { tail: [0, 0], head: [1, 2] } }
```

```yaml case
name: a copy of an extend of a ray, written with an endpoint, a point it passes through or a direction, has its endpoint and that point
doenetML: |
    <graph><ray name="r" endpoint="(1,2)" through="(3,5)"/><ray name="r2" extend="$r"/><ray name="r3" copy="$r2"/>
    <ray name="s" through="(3,5)" direction="(1,1)"/><ray name="s2" extend="$s"/><ray name="s3" copy="$s2"/>
    <ray name="t" endpoint="(1,2)" direction="(1,1)"/><ray name="t2" extend="$t"/><ray name="t3" copy="$t2"/></graph>
    <p name="q">$r3.endpoint $r3.through|$s3.endpoint $s3.through|$t3.endpoint $t3.through</p>
expect: { showsOf: [{ name: q, shows: "(1,2) (3,5)|(2,4) (3,5)|(1,2) (2,3)" }] }
```

```yaml case
name: extends of a math in a group, and of those, follow it, and a copy of any link of the chain, or of a copy, keeps the math as it was written
principle: [COPIES-1.1, REFERENCES-1.4]
doenetML: |
    <group><p><math name="m">x+x</math></p><math name="a" extend="$m"/> <math name="b" extend="$m"/></group>
    <p name="pe"><math name="c" extend="$m"/>|<math name="e" extend="$a"/>|<math name="g" extend="$e"/>|<math name="i" extend="$b"/>|<math name="k" extend="$i"/></p>
    <p name="pc"><math name="d" copy="$m"/>|<math name="f" copy="$a"/>|<math name="h" copy="$f"/>|<math name="j" copy="$b"/>|<math name="l" copy="$j"/></p>
    <mathInput name="mi" bindValueTo="$g"/><mathInput name="mj" bindValueTo="$h"/>
expect: { shows: "x+x x+x x+x x+x|x+x|x+x|x+x|x+x x+x|x+x|x+x|x+x|x+x [x+x] [x+x]" }
steps:
    - { do: typeMath, name: mi, value: "y", expect: { shows: "y y y y|y|y|y|y x+x|x+x|x+x|x+x|x+x [y] [x+x]" } }
    - { do: typeMath, name: mj, value: "z", expect: { shows: "y y y y|y|y|y|y x+x|x+x|z|x+x|x+x [y] [z]" } }
```

```yaml case
name: an extend of a graph, and a copy of the extend, have the graph's bound and its point's coordinates, style and label, its place too, with a group in the graph or around it; dragged, the point moves the extend's and not the copy's
principle: [REFERENCES-1.5, INHERITANCE-1.5, INHERITANCE-1.9]
doenetML: |
    <graph name="g" xMax="5"><point name="A" styleNumber="2" labelIsName labelPosition="upperLeft">(1,2)</point></graph><graph name="g2" extend="$g"/><graph name="g3" copy="$g2"/>
    <graph name="h" xMax="5"><group><point name="A" styleNumber="2" labelIsName labelPosition="upperLeft">(1,2)</point></group></graph><graph name="h2" extend="$h"/><graph name="h3" copy="$h2"/>
    <group name="k"><graph name="kg" xMax="5"><point name="A" styleNumber="2" labelIsName labelPosition="upperLeft">(1,2)</point></graph></group><group name="k2" extend="$k"/><group name="k3" copy="$k2"/>
    <p name="p">$g.A.styleNumber $g2.A.styleNumber $g3.A.styleNumber|$h.A.styleNumber $h2.A.styleNumber $h3.A.styleNumber|$k.A.styleNumber $k2.A.styleNumber $k3.A.styleNumber</p>
expect: { showsOf: [{ name: p, shows: "2 2 2|2 2 2|2 2 2" }], renders: { g: { xMax: 5 }, g2: { xMax: 5 }, g3: { xMax: 5 }, h: { xMax: 5 }, h2: { xMax: 5 }, h3: { xMax: 5 }, k.kg: { xMax: 5 }, k2.kg: { xMax: 5 }, k3.kg: { xMax: 5 }, g.A: &A { coords: [1, 2], label: A, labelPosition: upperleft }, g2.A: *A, g3.A: *A, h.A: *A, h2.A: *A, h3.A: *A, k.A: *A, k2.A: *A, k3.A: *A } }
steps:
    - { do: drag, name: g.A, to: [4, 5], expect: { renders: { g.A: &B0 { coords: [4, 5], label: A }, g2.A: *B0, g3.A: { coords: [1, 2], label: A } } } }
    - { do: drag, name: h.A, to: [4, 5], expect: { renders: { h.A: &B1 { coords: [4, 5], label: A }, h2.A: *B1, h3.A: { coords: [1, 2], label: A } } } }
    - { do: drag, name: k.A, to: [4, 5], expect: { renders: { k.A: &B2 { coords: [4, 5], label: A }, k2.A: *B2, k3.A: { coords: [1, 2], label: A } } } }
```

```yaml case
name: bounds and a style number written on an extend of a graph are the extend's and a copy of it's, the style for the point that writes none, with a group in the graph or none; dragged, a point moves the extend's and not the copy's
principle: [REFERENCES-1.5, INHERITANCE-1.5]
doenetML: |
    <graph name="g" xMax="5"><point name="A" styleNumber="2">(1,2)</point><point name="B">(3,4)</point></graph><graph name="g2" extend="$g" styleNumber="3" xMin="-3" xMax="7"/><graph name="g3" copy="$g2"/>
    <graph name="h" xMax="5"><group><point name="A" styleNumber="2">(1,2)</point><point name="B">(3,4)</point></group></graph><graph name="h2" extend="$h" styleNumber="3" xMin="-3" xMax="7"/><graph name="h3" copy="$h2"/>
    <p name="p">$g.A.styleNumber $g.B.styleNumber|$g2.A.styleNumber $g2.B.styleNumber|$g3.A.styleNumber $g3.B.styleNumber</p><p name="q">$h.A.styleNumber $h.B.styleNumber|$h2.A.styleNumber $h2.B.styleNumber|$h3.A.styleNumber $h3.B.styleNumber</p>
expect: { showsOf: [{ name: p, shows: "2 1|2 3|2 3" }, { name: q, shows: "2 1|2 3|2 3" }], renders: { g: &a { xMin: -10, xMax: 5 }, g2: &b { xMin: -3, xMax: 7 }, g3: *b, h: *a, h2: *b, h3: *b, g.A: &A { coords: [1, 2] }, g.B: &B { coords: [3, 4] }, g2.A: *A, g2.B: *B, g3.A: *A, g3.B: *B, h.A: *A, h.B: *B, h2.A: *A, h2.B: *B, h3.A: *A, h3.B: *B } }
steps:
    - { do: drag, name: g.A, to: [4, 5], expect: { renders: { g.A: { coords: [4, 5] }, g2.A: { coords: [4, 5] }, g3.A: { coords: [1, 2] } } } }
    - { do: drag, name: h.A, to: [4, 5], expect: { renders: { h.A: { coords: [4, 5] }, h2.A: { coords: [4, 5] }, h3.A: { coords: [1, 2] } } } }
```

```yaml case
name: bounds and a style number written on a copy of an extend of a graph are the copy's alone, the style for the point that writes none, with a group in the graph or none; dragged, a point moves the extend's and not the copy's
principle: [COPIES-1.9, REFERENCES-1.5, INHERITANCE-1.5]
doenetML: |
    <graph name="g" xMax="5"><point name="A" styleNumber="2">(1,2)</point><point name="B">(3,4)</point></graph><graph name="g2" extend="$g" xMin="-3"/><graph name="g3" copy="$g2" styleNumber="4" xMin="-5" xMax="7" yMax="8"/>
    <graph name="h" xMax="5"><group><point name="A" styleNumber="2">(1,2)</point><point name="B">(3,4)</point></group></graph><graph name="h2" extend="$h" xMin="-3"/><graph name="h3" copy="$h2" styleNumber="4" xMin="-5" xMax="7" yMax="8"/>
    <p name="p">$g.A.styleNumber $g.B.styleNumber|$g2.A.styleNumber $g2.B.styleNumber|$g3.A.styleNumber $g3.B.styleNumber</p><p name="q">$h.A.styleNumber $h.B.styleNumber|$h2.A.styleNumber $h2.B.styleNumber|$h3.A.styleNumber $h3.B.styleNumber</p>
expect: { showsOf: [{ name: p, shows: "2 1|2 1|2 4" }, { name: q, shows: "2 1|2 1|2 4" }], renders: { g: &a { xMin: -10, xMax: 5, yMax: 10 }, g2: &b { xMin: -3, xMax: 5, yMax: 10 }, g3: &c { xMin: -5, xMax: 7, yMax: 8 }, h: *a, h2: *b, h3: *c, g.A: &A { coords: [1, 2] }, g.B: &B { coords: [3, 4] }, g2.A: *A, g2.B: *B, g3.A: *A, g3.B: *B, h.A: *A, h.B: *B, h2.A: *A, h2.B: *B, h3.A: *A, h3.B: *B } }
steps:
    - { do: drag, name: g.A, to: [4, 5], expect: { renders: { g.A: { coords: [4, 5] }, g2.A: { coords: [4, 5] }, g3.A: { coords: [1, 2] } } } }
    - { do: drag, name: h.A, to: [4, 5], expect: { renders: { h.A: { coords: [4, 5] }, h2.A: { coords: [4, 5] }, h3.A: { coords: [1, 2] } } } }
```

```yaml case
name: a copy of an extend follows the hide its source reads and shows the digits its source or the extend writes, alone and in a copied paragraph; as the source's value is changed the copy keeps its own, and an extend in the copied paragraph follows
principle: [COPIES-1.1, COPIES-1.6, COPIES-1.9]
doenetML: |
    <booleanInput name="h"/><math name="m" hide="$h" displayDigits="2">1.2345</math><mathInput name="im" bindValueTo="$m"/><p name="p"><math name="r" extend="$m"/>|<math name="r2" extend="$m" displayDigits="4"/></p>
    <p name="q"><math name="c" copy="$r"/>|<math name="c2" copy="$r2"/></p><p name="cp" copy="$p"/>
expect: { shows: "[false] 1.2 [1.2345] 1.2|1.235 1.2|1.235 1.2|1.235" }
steps:
    - { do: setBoolean, name: h, value: true, expect: { shows: "[true] [1.2345] | | |" } }
    - { do: setBoolean, name: h, value: false, expect: { shows: "[false] 1.2 [1.2345] 1.2|1.235 1.2|1.235 1.2|1.235" } }
    - { do: typeMath, name: im, value: "5.6789", expect: { shows: "[false] 5.7 [5.6789] 5.7|5.679 1.2|1.235 5.7|5.679" } }
expectedFailures:
    cells:
        ref: "#5032"
        reason: "an extend of a math that writes a display setting keeps its value when the source is written"
        fails:
            - 'after step 3 (typeMath): shows'
```

```yaml case
name: the displayDigits of a copy of an extend is the source's, or the one the extend writes, also in a copied paragraph
principle: [COPIES-1.9, PROPERTIES-1.2]
doenetML: |
    <setup><math name="m" displayDigits="2">1.2345</math><math name="r" extend="$m"/><math name="c" copy="$r"/><math name="r2" extend="$m" displayDigits="4"/><math name="c2" copy="$r2"/><p name="p"><math name="i" extend="$m"/></p><p name="cp" copy="$p"/></setup>
    <p name="q">$c.displayDigits|$c2.displayDigits|$cp.i.displayDigits</p>
expect: { shows: "2|4|2" }
expectedFailures:
    cells:
        ref: "#5030"
        reason: "the displayDigits read from a copy is the default 3 whatever its source writes"
        fails:
            - 'after the load: shows'
```

```yaml case
name: an extend of a repeat and of a repeatForSequence, and a copy of the extend, repeat the template with its rounding and its fixed
principle: [REFERENCES-1.9, REPEATS-1.1]
doenetML: |
    <p name="p"><repeat name="r" for="1 2" valueName="v"><math name="x" displayDigits="2" fixed>$v+0.123456</math></repeat>|<repeat name="e" extend="$r"/>|<repeat name="c" copy="$e"/></p>
    <p name="q"><repeatForSequence name="r2" from="1" to="2" valueName="v"><math name="x" displayDigits="2" fixed>$v+0.123456</math></repeatForSequence>|<repeatForSequence name="e2" extend="$r2"/>|<repeatForSequence name="c2" copy="$e2"/></p>
    <p name="t">$e[2].x.fixed $c[2].x.fixed $e2[2].x.fixed $c2[2].x.fixed</p>
expect: { showsOf: [{ name: p, shows: "1+0.12, 2+0.12|1+0.12, 2+0.12|1+0.12, 2+0.12" }, { name: q, shows: "1+0.12, 2+0.12|1+0.12, 2+0.12|1+0.12, 2+0.12" }, { name: t, shows: "true true true true" }] }
```

### COPIES-2.2: a copy may make a different tag only between related types, by the same table as an extend

**Rule.** A copy or a `copyWithState` may make a tag other than its source's only between related
types, by the same table as an `extend` (REFERENCES-2.2); only the conversion differs: a fresh
start for `copy`, a snapshot for `copyWithState`. What a composite that stands for one component
holds is its content, so `<text copy="$cc"/>` of a case holding a text is related. Any other pair is
an error at load that names the mismatch.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><text copy="$n"/>` | shows `3 3` |
| `<text name="t">hi</text><point copy="$t"/>` | an error at the copy (`e0065`): shows `hi`, then an error box |

**Related.** REFERENCES-2.2, COPIES-1.8, COPIES-2.4, TYPES-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: a copy as a related type converts
doenetML: <number name="n">3</number><text copy="$n"/>
expect: { shows: 3 3 }
```

```yaml case
name: a copy as an unrelated type is an error at load
doenetML: <text name="t">hi</text><point copy="$t"/>
expect:
    shows: hi ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <point copy="$t"/>, code: doenet-e0065 }
```

```yaml case
name: a point copied with state from a math that is no tuple is missing, with an info, and stays so when the math becomes one, through a reload
principle: [REFERENCES-2.2, COPIES-1.2]
doenetML: |
    <math name="m">x</math><mathInput name="mi" bindValueTo="$m"/><booleanInput name="b"/>
    <p name="q"><conditionalContent name="cc"><case condition="$b"><math>(3,4)</math></case><else><math>hi</math></else></conditionalContent></p>
    <p name="p"><point copyWithState="$m"/>|<point copyWithState="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: q, shows: "hi" }], references: [{ ref: $m, value: "x" }], diagnostics: &d [{ level: info, marks: <point copyWithState="$m"/> }, { level: info, marks: <point copyWithState="$cc"/> }] }
steps:
    - { do: typeMath, name: mi, value: "(7,8)", expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: q, shows: "hi" }], references: [{ ref: $m, value: "(7,8)" }], diagnostics: *d } }
    - { do: setBoolean, name: b, value: true, expect: &e { showsOf: [{ name: p, shows: "＿|＿" }, { name: q, shows: "(3,4)" }], references: [{ ref: $m, value: "(7,8)" }], diagnostics: *d } }
    - { do: reload, expect: *e }
expectedFailures:
    cells:
        ref: "#4957"
        reason: "the info is at the reference, not at the tag that is missing"
        fails:
            - 'after the load: no info at "<point copyWithState=\"$m\"/>"'
            - 'after the load: no info at "<point copyWithState=\"$cc\"/>"'
            - 'after the load: unexpected info doenet-i0053 at "$m"'
            - 'after the load: unexpected info doenet-i0053 at "$cc"'
            - 'after step 1 (typeMath): no info at "<point copyWithState=\"$m\"/>"'
            - 'after step 1 (typeMath): no info at "<point copyWithState=\"$cc\"/>"'
            - 'after step 1 (typeMath): unexpected info doenet-i0053 at "$m"'
            - 'after step 1 (typeMath): unexpected info doenet-i0053 at "$cc"'
            - 'after step 2 (setBoolean): no info at "<point copyWithState=\"$m\"/>"'
            - 'after step 2 (setBoolean): no info at "<point copyWithState=\"$cc\"/>"'
            - 'after step 2 (setBoolean): unexpected info doenet-i0053 at "$m"'
            - 'after step 2 (setBoolean): unexpected info doenet-i0053 at "$cc"'
            - 'after step 3 (reload): no info at "<point copyWithState=\"$m\"/>"'
            - 'after step 3 (reload): no info at "<point copyWithState=\"$cc\"/>"'
            - 'after step 3 (reload): unexpected info doenet-i0053 at "$m"'
            - 'after step 3 (reload): unexpected info doenet-i0053 at "$cc"'
    js:
        ref: "#3235"
        reason: "a missing point's text is that of an empty point, (0, 0)"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 3 (reload): p shows'
```

```yaml case
name: a group made by copy or copyWithState from a collect is an error at load, the same after a reload
principle: REFERENCES-2.2
doenetML: |
    <p name="s"><math>1</math> <math>2</math></p><collect name="col" componentType="math" from="$s"/>
    <p name="q"><group copy="$col"/>|<group copyWithState="$col"/></p>
expect: &e { shows: "1 2 1, 2 ⟦⟧|⟦⟧", diagnostics: [{ level: error, marks: <group copy="$col"/>, quotes: [$col, <group>] }, { level: error, marks: <group copyWithState="$col"/>, quotes: [$col, <group>] }] }
steps:
    - { do: reload, expect: *e }
```

```yaml case
name: a text or a number copied from a group, a pick or a conditional that stands for one component is made from it
principle: REFERENCES-2.2
doenetML: |
    <setup><group name="g"><text>one</text></group><select name="s"><option><number>7</number></option></select><conditionalContent name="cc"><case condition="false"><math>1</math></case><else><math>2</math></else></conditionalContent></setup>
    <p name="p"><text copy="$g"/>|<number copy="$s"/>|<text copy="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "one|7|2" }] }
```

```yaml case
name: a math copied from a point, and a point from a math whose value is a tuple, holds its coordinates
principle: REFERENCES-2.2
doenetML: |
    <setup><point name="P">(3,4)</point><math name="m">(5,6)</math></setup><p name="p"><math name="a" copy="$P"/>|<point name="B" copy="$m"/></p><p name="q">$a.numDimensions|$B.x</p>
expect: { showsOf: [{ name: p, shows: "(3, 4)|(5, 6)" }, { name: q, shows: "2|5" }] }
expectedFailures:
    cells:
        ref: "#5001, #4957"
        reason: "a math copied from a point and a point copied from a math are refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: unexpected error cells-unsupported at "<math name=\"a\" copy=\"$P\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"B\" copy=\"$m\"/>"'
```

```yaml case
name: a math copied from a conditional of a math or a text is an error, whatever case is shown
principle: REFERENCES-2.2
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="mixed"><case condition="$b"><math>1</math></case><else><text>2</text></else></conditionalContent>
    <p name="p">[<math copy="$mixed"/>]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: &d2 [{ level: error, marks: '<math copy="$mixed"/>' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: *d2 } }
expectedFailures:
    cells:
        ref: "#5016"
        reason: "a blank, with no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<math copy=\"$mixed\"/>"'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 1 (setBoolean): no error at "<math copy=\"$mixed\"/>"'
```

### COPIES-2.3: writing either spelling of an attribute that has two replaces both of the source's

**Rule.** When an attribute has an alternative spelling (`displayDigits`/`displayDecimals`,
`variable`/`variables`, `derivVariable(s)`), writing either one on a copy replaces both of the
source's.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" displayDecimals="1">1.23456</math><math copy="$m" displayDigits="3"/>` | shows `1.2 1.23`, the copy by `displayDigits` alone |

**Related.** REFERENCES-2.5, COPIES-1.9.

**Status.** Holds.

**Cases.**

```yaml case
name: writing one spelling on a copy replaces both of the source's
doenetML: <math name="m" displayDecimals="1">1.23456</math><math copy="$m" displayDigits="3"/>
expect: { shows: 1.2 1.23 }
```

```yaml case
name: a copy of an extend that writes displayDecimals does not take the displayDigits of the source, nor its later value
principle: [COPIES-2.1, REFERENCES-2.5]
doenetML: |
    <p><math name="m" displayDigits="5">1.23456789</math>|<math name="r" extend="$m" displayDecimals="1"/>|<math name="c" copy="$r"/></p><p><mathInput name="im" bindValueTo="$m"/></p>
expect: { shows: "1.2346|1.2|1.2 [1.23456789]" }
steps:
    - { do: typeMath, name: im, value: "5.6789123", expect: { shows: "5.6789|5.7|1.2 [5.6789123]" } }
expectedFailures:
    cells:
        ref: "#5032"
        reason: "an extend of a math that writes a display setting keeps its value when the source is written"
        fails:
            - 'after step 1 (typeMath): shows'
```

```yaml case
name: a copy of an extend that writes variable does not take the variables of the source
principle: [COPIES-2.1, REFERENCES-2.5]
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="g" extend="$f" variable="t"/><function name="h" copy="$g"/></setup><p>$f.variables|$g.variables|$h.variables</p>
expect: { shows: "x, y|t|t" }
expectedFailures:
    cells:
        ref: "#5031"
        reason: "the source's variables are kept where the copy or the extend writes the other spelling"
        fails:
            - 'after the load: shows'
```

```yaml case
name: variable written on a copy or an extend of a function replaces its variables, and variables its variable
principle: REFERENCES-2.5
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="fe" extend="$f" variable="t"/><function name="fc" copy="$f" variable="t"/><function name="g" variable="t">t^2</function><function name="gc" copy="$g" variables="u v"/></setup>
    <p name="p">$f.variables|$fe.variables|$fc.variables|$g.variables|$gc.variables</p>
expect: { showsOf: [{ name: p, shows: "x, y|t|t|t|u, v" }] }
expectedFailures:
    cells:
        ref: "#5031"
        reason: "the source's variables are kept where the copy or the extend writes the other spelling"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: derivVariable written on a copy or an extend of a derivative replaces its derivVariables
principle: REFERENCES-2.5
doenetML: |
    <setup><function name="f" variables="x y">x^2y^3</function></setup>
    <p name="p"><derivative name="d" derivVariables="x y">$f</derivative>|<derivative name="de" extend="$d" derivVariable="y"/>|<derivative name="dc" copy="$d" derivVariable="y"/></p><p name="q">$d.derivVariables|$de.derivVariables|$dc.derivVariables</p>
expect: { showsOf: [{ name: p, shows: "6xy^{2}|3x^{2}y^{2}|3x^{2}y^{2}" }, { name: q, shows: "x, y|y|y" }] }
expectedFailures:
    cells:
        ref: "#5031"
        reason: "the source's variables are kept where the copy or the extend writes the other spelling"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: variable written on a copy or an extend of a derivative of a formula replaces its variables
principle: REFERENCES-2.5
doenetML: |
    <p name="p"><derivative name="d" variables="x y">x^2y</derivative>|<derivative name="de" extend="$d" variable="x"/>|<derivative name="dc" copy="$d" variable="x"/></p><p name="q">$d.variables|$de.variables|$dc.variables</p>
expect: { showsOf: [{ name: q, shows: "x, y|x|x" }] }
expectedFailures:
    cells:
        ref: "#5031"
        reason: "the source's variables are kept where the copy or the extend writes the other spelling"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: displayDecimals written on a copy or an extend of a math, a coordinate or a list entry replaces the displayDigits it takes, and only the extend follows the value
principle: [REFERENCES-2.5, INHERITANCE-1.8]
doenetML: |
    <setup><math name="m" displayDigits="5">1.23456789</math><point name="P" displayDigits="5">(1.23456789, 2)</point><list name="l" type="math" displayDigits="5">1.23456789 2</list></setup>
    <p name="p">$m <math extend="$m" displayDecimals="1"/> <math copy="$m" displayDecimals="1"/></p>
    <p name="q">$P.x <math extend="$P.x" displayDecimals="1"/> <math copy="$P.x" displayDecimals="1"/></p>
    <p name="r">$l[1] <math extend="$l[1]" displayDecimals="1"/> <math copy="$l[1]" displayDecimals="1"/></p>
    <mathInput name="im" bindValueTo="$m"/><mathInput name="ix" bindValueTo="$P.x"/><mathInput name="il" bindValueTo="$l[1]"/>
expect: { showsOf: [{ name: p, shows: "1.2346 1.2 1.2" }, { name: q, shows: "1.2346 1.2 1.2" }, { name: r, shows: "1.2346 1.2 1.2" }] }
steps:
    - { do: typeMath, name: im, value: "5.6789123", expect: { showsOf: [{ name: p, shows: "5.6789 5.7 1.2" }] } }
    - { do: typeMath, name: ix, value: "5.6789123", expect: { showsOf: [{ name: q, shows: "5.6789 5.7 1.2" }] } }
    - { do: typeMath, name: il, value: "5.6789123", expect: { showsOf: [{ name: r, shows: "5.6789 5.7 1.2" }] } }
expectedFailures:
    cells:
        ref: "#5032"
        reason: "an extend of a math that writes a display setting keeps its value when the source is written"
        fails:
            - 'after step 1 (typeMath): p shows'
```

### COPIES-2.4: a tag that makes its own content is copied only from one written tag of its kind

**Rule.** A tag that makes its own content (a repeat, a selection or sampler, `<shuffle>`, `<sort>`,
`<sortIndices>`, `<collect>`, `<sequence>`, `<conditionalContent>`, `<intersection>`,
`<substitute>`, `<split>`, `<pretzel>`, …) is made by `copy` or `copyWithState` only from a
reference that always names the same written tag of that kind: `$r`, `$sec.r`, `$outer[k].inner`.
A source of another tag, or a reference that can name different written tags as the case or pick
changes (`$cc.r`, `$s.r`, a name written in one branch only), is an error at load at the copy. Showing
it (`$cc.r`) or a new tag holding it (`<sort>$cc.r</sort>`) stays allowed. An `extend` follows the
same rule (REFERENCES-1.9).

**Examples.**
| Written | Result |
|---|---|
| `<p><repeat name="r" for="1 2" valueName="v">$v</repeat></p><p><repeat copy="$r"/></p>` | shows `1, 2 1, 2` |
| `<conditionalContent name="cc" condition="true"><repeat name="r" for="1 2" valueName="v">$v</repeat></conditionalContent><p><repeat copy="$cc.r"/></p>` | an error at the copy (`e0071`): shows `1, 2`, then an error box |

**Why.** Through a branch, the tag made would be a different written repeat or select in each case,
presented as one.

**Related.** COPIES-2.2, REFERENCES-1.9, CHOICES-1.5.

**Status.** Known violations: #2686 (missed through a copy of a section, or an index into what a
case shows, `$cc[1].r`), #2825 (the JavaScript core: no error box in a case that isn't shown).

**Cases.**

```yaml case
name: a repeat is copied from a repeat
doenetML: <p><repeat name="r" for="1 2" valueName="v">$v</repeat></p><p><repeat copy="$r"/></p>
expect: { shows: "1, 2 1, 2" }
```

```yaml case
name: a repeat copied through what a case shows is an error at load
doenetML: <conditionalContent name="cc" condition="true"><repeat name="r" for="1 2" valueName="v">$v</repeat></conditionalContent><p><repeat copy="$cc.r"/></p>
expect:
    shows: 1, 2 ⟦e0071⟧
    diagnostics:
        - { level: error, marks: <repeat copy="$cc.r"/>, code: doenet-e0071 }
```

---

```yaml case
name: a repeat, a select, a collect, a sort, a sequence, a chooser or a sampler made from what isn't the same written tag is an error at load, in a case not shown too, the same after a reload; one made from its own kind is not
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <number name="n">2</number><group name="h"><math>1</math></group><selectFromSequence name="sfs" to="5" numToSelect="2"/>
        <selectRandomNumbers name="srn" type="gaussian" mean="3" standardDeviation="1" numToSelect="5"/><selectRandomNumbers name="srn1"/><sampleRandomNumbers name="sarn" numSamples="5"/>
        <repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat>
    </setup>
    <p name="q"><repeat extend="$n"/>|<repeat extend="$r[1]"/>|<repeat copy="$h"/>|<select extend="$n"/>|<collect copy="$n"/>|<sort extend="$r"/>|<repeat copyWithState="$n.value"/>|<sequence extend="$n"/>|<selectFromSequence copy="$n"/>|<sequence extend="$sfs"/>|<sampleRandomNumbers name="e" extend="$srn"/>|<sampleRandomNumbers copy="$srn1"/>|<selectRandomNumbers extend="$sarn"/>|<conditionalContent><case condition="$b"><repeat extend="$n"/></case></conditionalContent>|$e|after</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|＿|after" }]
    diagnostics: &d5
        - { level: error, marks: <repeat extend="$n"/>, quotes: [$n, <repeat>] }
        - { level: error, marks: '<repeat extend="$r[1]"/>', quotes: ['$r[1]', <repeat>] }
        - { level: error, marks: <repeat copy="$h"/>, quotes: [$h, <repeat>] }
        - { level: error, marks: <select extend="$n"/>, quotes: [$n, <select>] }
        - { level: error, marks: <collect copy="$n"/>, quotes: [$n, <collect>] }
        - { level: error, marks: <sort extend="$r"/>, quotes: [$r, <sort>] }
        - { level: error, marks: <repeat copyWithState="$n.value"/>, quotes: [$n.value, <repeat>] }
        - { level: error, marks: <sequence extend="$n"/>, quotes: [$n, <sequence>] }
        - { level: error, marks: <selectFromSequence copy="$n"/>, quotes: [$n, <selectFromSequence>] }
        - { level: error, marks: <sequence extend="$sfs"/>, quotes: [$sfs, <sequence>] }
        - { level: error, marks: <sampleRandomNumbers name="e" extend="$srn"/>, quotes: [$srn, <sampleRandomNumbers>] }
        - { level: error, marks: <sampleRandomNumbers copy="$srn1"/>, quotes: [$srn1, <sampleRandomNumbers>] }
        - { level: error, marks: <selectRandomNumbers extend="$sarn"/>, quotes: [$sarn, <selectRandomNumbers>] }
        - { level: error, marks: <repeat extend="$n"/>, quotes: [$n, <repeat>] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|＿|after" }]
          diagnostics: *d5
    - do: reload
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|＿|after" }]
          diagnostics: *d5
    - do: load
      doenetML: |
          <setup>
              <repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat><select name="s"><option><math>1</math></option></select><sequence name="sq" to="3"/>
              <sampleRandomNumbers name="sa" numSamples="3"/><selectRandomNumbers name="se" numToSelect="3"/>
              <sampleRandomNumbers name="a" extend="$sa"/><selectRandomNumbers name="c" extend="$se"/>
          </setup>
          <p name="q"><repeat extend="$r"/>|<select copy="$s"/>|<sequence extend="$sq"/>|$a.numItems $c.numItems</p>
      expect:
          showsOf: [{ name: q, shows: "1, 2|1|1, 2, 3|3 3" }]
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box in the case that isn't shown"
        fails:
            - "after the load: q shows"
    cells:
        ref: "#4795, #3250"
        reason: "a tag in error in a case not shown is drawn as an error box, as DIAGNOSTICS-1.2 says; a copied collect has no numItems (cells-unknown-prop)"
        fails:
            - "after step 3 (load): q shows"
            - 'after step 3 (load): unexpected error cells-unknown-prop at "$c.numItems"'
```

```yaml case
name: a conditional copied from one that each case of another names is an error at load, by copy or copyWithState, the same after the case changes and a reload
principle: REFERENCES-2.2
doenetML: |
    <booleanInput name="a" prefill="true"/><booleanInput name="b" prefill="true"/>
    <conditionalContent name="o"><case condition="$a"><conditionalContent name="i"><case condition="$b"><p name="p">one</p></case><else><p name="p">two</p></else></conditionalContent></case><else><conditionalContent name="i"><case condition="$b"><p name="p">e1</p></case><else><p name="p">e2</p></else></conditionalContent></else></conditionalContent>
    <p name="q"><conditionalContent copy="$o.i"/>|<conditionalContent copyWithState="$o.i"/></p>
expect: { shows: "[true] [true] one ⟦⟧|⟦⟧", diagnostics: &d [{ level: error, marks: <conditionalContent copy="$o.i"/> }, { level: error, marks: <conditionalContent copyWithState="$o.i"/> }] }
steps:
    - { do: setBoolean, name: a, value: false, expect: { shows: "[false] [true] e1 ⟦⟧|⟦⟧", diagnostics: *d } }
    - { do: reload, expect: { shows: "[false] [true] e1 ⟦⟧|⟦⟧", diagnostics: *d } }
```

```yaml case
name: a sequence or a sampler made from an iteration that holds more or another tag, or from a property or an entry, is an error; one made from an iteration holding one sequence is that sequence, which it can't change
principle: REFERENCES-1.9
doenetML: |
    <setup>
        <repeat name="rs" for="1 2"><sequence from="1" to="3"/></repeat>
        <repeat name="r" for="1 2"><sequence from="1" to="3"/><text>a</text></repeat>
        <sequence name="s" from="1" to="3"/><number name="k">1</number><point name="P">(1,2,3)</point>
    </setup>
    <p name="p"><sequence extend="$rs[$k]"/>|<sequence extend="$rs[$k]" to="5"/></p>
    <p name="q"><sequence extend="$r[1]" to="5"/>|<sequence extend="$P.xs" to="5"/>|<sequence copy="$P.xs"/>|<sequence extend="$s[1]"/>|<sequence copy="$P.xs[2]"/>|<sampleRandomNumbers extend="$rs[$k]"/>|after</p>
expect:
    showsOf: [{ name: p, shows: "1, 2, 3|⟦⟧" }, { name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics:
        - { level: error, marks: '<sequence extend="$rs[$k]" to="5"/>', quotes: [to, "$rs[$k]"], code: doenet-e0056 }
        - { level: error, marks: '<sequence extend="$r[1]" to="5"/>', quotes: [<sequence>, "$r[1]"], code: doenet-e0071 }
        - { level: error, marks: '<sequence extend="$P.xs" to="5"/>', quotes: [<sequence>, "$P.xs"], code: doenet-e0071 }
        - { level: error, marks: '<sequence copy="$P.xs"/>', quotes: [<sequence>, "$P.xs"], code: doenet-e0071 }
        - { level: error, marks: '<sequence extend="$s[1]"/>', quotes: [<sequence>, "$s[1]"], code: doenet-e0071 }
        - { level: error, marks: '<sequence copy="$P.xs[2]"/>', quotes: [<sequence>, "$P.xs[2]"], code: doenet-e0071 }
        - { level: error, marks: '<sampleRandomNumbers extend="$rs[$k]"/>', quotes: [<sampleRandomNumbers>, "$rs[$k]"], code: doenet-e0071 }
expectedFailures:
    cells:
        ref: "#3811, #3794"
        reason: "an iteration picked by a value is refused, with an error of its own"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<sequence extend=\"$rs[$k]\" to=\"5\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<sequence extend=\"$rs[$k]\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<sequence extend=\"$rs[$k]\" to=\"5\"/>"'
```

```yaml case
name: a sequence made from an iteration picked by a written number past the end is a blank, with a warning
principle: [REFERENCES-1.1, DIAGNOSTICS-2.2]
doenetML: |
    <setup><number name="n">5</number><repeat name="rs" for="1 2"><sequence from="1" to="3"/></repeat></setup>
    <p name="p"><sequence extend="$rs[$n]"/>|after</p>
expect:
    showsOf: [{ name: p, shows: "＿|after" }]
    diagnostics: [{ level: warning, marks: '<sequence extend="$rs[$n]"/>', code: doenet-w0181 }]
expectedFailures:
    cells:
        ref: "#3811, #3794"
        reason: "an iteration picked by a value is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "<sequence extend=\"$rs[$n]\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<sequence extend=\"$rs[$n]\"/>"'
```

```yaml case
name: a sequence made from an iteration picked by an input that holds an index past the end is a blank, with an info
principle: REFERENCES-1.1
doenetML: |
    <mathInput name="n" prefill="5"/>
    <setup><repeat name="rs" for="1 2" valueName="v"><sequence from="$v" to="3"/></repeat></setup>
    <p name="p"><sequence extend="$rs[$n]"/>|after</p>
expect:
    showsOf: [{ name: p, shows: "＿|after" }]
    diagnostics: [{ level: info, marks: '<sequence extend="$rs[$n]"/>' }]
expectedFailures:
    cells:
        ref: "#3811, #3794"
        reason: "an iteration picked by a value is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "<sequence extend=\"$rs[$n]\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<sequence extend=\"$rs[$n]\"/>"'
```

```yaml case
name: a sequence copied from what names nothing, a value of a sequence, is an error at the reference
principle: [LISTS-2.3, DIAGNOSTICS-2.7]
doenetML: |
    <setup><sequence name="s" from="1" to="3"/></setup>
    <p name="p"><sequence copy="$s.value"/>|after</p>
expect:
    showsOf: [{ name: p, shows: "＿⟦⟧|after" }]
    diagnostics: [{ level: error, marks: $s.value }]
expectedFailures:
    cells:
        ref: "#4900"
        reason: "the sequence of the default values is made"
        fails:
            - 'after the load: p shows'
    js:
        ref: "#2674"
        reason: "it is a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$s.value"'
            - 'after the load: unexpected warning doenet-w0200 at "<sequence copy=\"$s.value\"/>"'
```

```yaml case
name: a sequence made from a conditional or a select that holds one is an error, the same while the conditional holds nothing
principle: REFERENCES-2.2
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <p name="s"><conditionalContent name="cc" condition="$b"><sequence from="1" to="3"/></conditionalContent>|<select name="sel"><option><sequence from="1" to="3"/></option><option><sequence from="1" to="3"/></option></select>|<conditionalContent name="mixed"><case condition="$b"><sequence from="1" to="3"/></case><else><math>x</math></else></conditionalContent></p>
    <p name="p"><sequence extend="$cc"/>|<sequence extend="$sel"/>|<sequence extend="$mixed"/>|after</p>
expect:
    showsOf: [{ name: s, shows: "1, 2, 3|1, 2, 3|1, 2, 3" }, { name: p, shows: "⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics: &d
        - { level: error, marks: '<sequence extend="$cc"/>', quotes: [<sequence>, "$cc"], code: doenet-e0071 }
        - { level: error, marks: '<sequence extend="$sel"/>', quotes: [<sequence>, "$sel"], code: doenet-e0071 }
        - { level: error, marks: '<sequence extend="$mixed"/>', quotes: [<sequence>, "$mixed"], code: doenet-e0071 }
steps:
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: s, shows: "|1, 2, 3|x" }, { name: p, shows: "⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *d } }
```

## Tier 3

- **How a copy is made in the JavaScript core.** `copy` serializes its source without reader state
  (`withoutReaderState` in `BaseComponent.serialize`) and reseeds it from the variant's seed and
  its own `stateId`; `copyWithState` serializes the state (`copyAll`,
  `copyPrimaryEssentialIfShadow`, `copyEssentialStateIfShadow`, `copyVariants` in
  `components/abstract/Copy.js`). Each serialized component gets its `generatedVariantInfo` as its
  desired variant. A copy of an extend walks back to the source's attributes
  (`serializeShadowedAttributes`); references are remapped by referent (`remapRefResolutions`,
  `createNewComponentIndices` with `keepReferents`, `utils/componentIndices.ts`).
- **The reload half of COPIES-1.2 is costly in this core.** Every `copyWithState` is made again at
  save time and compared (`utils/copySnapshot.js`, `snapshotStillMade`), inside
  `ProcessQueue.runExclusive`, by positional `stateId`s with type checks. A core that records the
  copy's own state when it is made gets the same result for free; the cells core seeds a
  `copyWithState` when it is first shown (ADR 0056).
- **The checks behind COPIES-1.3**: the attributes that decide a choice are listed per class
  (`attributesDeterminingChoices`), and the run-time warning comes from `heldChoiceAttribute.js`.
  Today's codes: `e0068` (an attribute), `e0069` (an option), `w0186` (a nested choice reached at
  run time), `w0185` (`copyWithState` of a URI).
- **Migration.** The `v07-to-v08` converter (#2457) renames 0.7's `copy` to `copyWithState`, except
  a copy of a URI, a copy of a module, and a copy that changes what is chosen, which stay `copy`.
  Through 0.7, `copy` meant what `copyWithState` means now.
- **Whether several fresh uses of one module should ever share draws** is not decided; if authors
  ask, they would ask for it explicitly (a seed attribute).
- **A copy of a source that would copy itself** (`<section copy="$S"/>` of a section holding `$S`)
  is a cycle: `e0005` at both, and the rest renders (DIAGNOSTICS-2.5).

## Coverage gaps

- `copyWithState="doenet:…"` (COPIES-1.2) is not a case: the runner loads no URI.
- The `<answer copyWithState>` with children of its own (COPIES-1.2) is pinned by
  `answer_response_types.test.ts`, not a case.
