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
expectedFailures:
    cells:
        ref: "#3840"
        reason: "a <p> named in every branch is refused, an error at the <conditionalContent>"
        fails:
            - "after the load: shows"
            - 'after step 1 (typeMath): Error: "cp.a" does not resolve'
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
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
        reason: "a <p> named in every branch is refused, an error at the <conditionalContent>; an extend of a <conditionalContent> is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"e\" />"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.p"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"e\" />"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$e.p"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): unexpected error cells-banned at "<conditionalContent extend=\"$cc\" name=\"e\" />"'
            - 'after step 2 (reload): unexpected error cells-unknown-prop at "$e.p"'
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
            - 'after step 2 (reload): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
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
        reason: "a <p> named in every branch is refused, an error at the <conditionalContent>, and the copies of it are boxed"
        fails:
            - "after the load: shows"
            - "after step 1 (setBoolean): shows"
            - "after step 2 (reload): shows"
            - 'after the load: unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<p copy=\"$cc.p\" name=\"cp\" />"'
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
expectedFailures:
    cells:
        ref: "#3841"
        reason: "a <group> can't be made from a <conditionalContent>"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<group copy=\"$cc\" name=\"c\" />"'
            - 'after step 1 (typeMath): Error: "c.a" does not resolve'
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
expectedFailures:
    cells:
        ref: "#3015"
        reason: "a section copy holding a sequence, or a repeat, is uncopyable: typing into sec3's answer throws"
        fails:
            - "after the load: shows"
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
            - 'unexpected error cells-uncopyable-type at "<section name=\"sec3\"'
            - 'unexpected error cells-uncopyable-type at "<section name=\"sec4\"'
            - 'unexpected error cells-unknown-prop at "$sec3.r[1].ans.creditAchieved"'
            - 'unexpected error cells-unknown-prop at "$sec4.r[1].ans.creditAchieved"'
            - 'after step 5 (typeMath): Error: "sec3.r[1].ans" does not resolve'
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
    cells:
        ref: "#3015, #4645"
        reason: "a copy of a section holding a copy of the repeat is refused; in the copy of sec1 the repeat doesn't follow the copy's own n, so typing into its second answer throws"
        fails:
            - "c shows"
            - 'unexpected error cells-uncopyable-type at "<section name=\"sec4\" copy=\"$sec2\"/>"'
            - 'unexpected error cells-unknown-prop at "$sec4.r[1].ans.creditAchieved"'
            - 'after step 8 (typeMath): Error: "sec3.r[2].ans" does not resolve'
            - "after a save and reload: "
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
expectedFailures:
    cells:
        ref: "#3841"
        reason: "a <group> can't be made from a <conditionalContent>"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<group copyWithState=\"$cc\" name=\"c\" />"'
            - 'after step 1 (typeMath): Error: "c.a" does not resolve'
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
expectedFailures:
    cells:
        ref: "#3841"
        reason: "a <group> can't be made from a <conditionalContent>"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<group copyWithState=\"$cc\" name=\"c\" />"'
            - 'after step 1 (typeMath): Error: "c.a" does not resolve'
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
        ref: "#3015"
        reason: "a copyWithState of a repeat is cells-banned: an error box in place of the copy"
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
        ref: "#3015"
        reason: "a copyWithState of a <repeatForSequence> is refused (cells-banned): an error box"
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
expectedFailures:
    cells:
        ref: "#3800"
        reason: "the drag of the third iteration's point, made after the load, is lost at the reload: (3, 3)"
        fails:
            - "after step 3 (reload): $r[3].P is"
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
expectedFailures:
    cells:
        ref: "#3803"
        reason: "the copy of the repeat's value takes no change: the drag moves only x, (5, 3)"
        fails:
            - "after step 1 (drag): $r[1].P is"
            - "after step 2 (reload): $r[1].P is"
            - "after step 3 (drag): $r[1].P is"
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
        ref: "#4439, #2989, #3462, #4467"
        reason: "the copyWithState of the lists of maths shows nothing; a point has no xs property; a copyWithState of an extend of a polygon's vertices follows a later drag; the piece typed into is lost on reload"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (drag): shows"
            - "after step 4 (drag): shows"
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
        reason: "a math made with state from a list entry is refused (#4444), a point made with state follows its source's hide, read as a number (#4498), and a number made with state from a collect's entry has no hide and follows its source's"
        fails:
            - "after the load: shows"
            - "after the load: $m1c.hide is"
            - "after the load: $m2c.hide is"
            - "after the load: $m3c.hide is"
            - "after the load: $c1.hide is"
            - "after the load: $c2.hide is"
            - "after the load: $c3.hide is"
            - 'after the load: unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 1 (setBoolean): $p1.hide is"
            - "after step 1 (setBoolean): $m1c.hide is"
            - "after step 1 (setBoolean): $m2c.hide is"
            - "after step 1 (setBoolean): $m3c.hide is"
            - "after step 1 (setBoolean): $c1.hide is"
            - "after step 1 (setBoolean): $c2.hide is"
            - "after step 1 (setBoolean): $c3.hide is"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 2 (setBoolean): $p1.hide is"
            - "after step 2 (setBoolean): $p2.hide is"
            - "after step 2 (setBoolean): $m1c.hide is"
            - "after step 2 (setBoolean): $m2c.hide is"
            - "after step 2 (setBoolean): $m3c.hide is"
            - "after step 2 (setBoolean): $c1.hide is"
            - "after step 2 (setBoolean): $c2.hide is"
            - "after step 2 (setBoolean): $c3.hide is"
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 3 (setBoolean): $p1.hide is"
            - "after step 3 (setBoolean): $p2.hide is"
            - "after step 3 (setBoolean): $m1c.hide is"
            - "after step 3 (setBoolean): $m2c.hide is"
            - "after step 3 (setBoolean): $m3c.hide is"
            - "after step 3 (setBoolean): $c1.hide is"
            - "after step 3 (setBoolean): $c2.hide is"
            - "after step 3 (setBoolean): $c3.hide is"
            - 'after step 3 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 4 (setBoolean): $p1.hide is"
            - "after step 4 (setBoolean): $p2.hide is"
            - "after step 4 (setBoolean): $m1c.hide is"
            - "after step 4 (setBoolean): $m2c.hide is"
            - "after step 4 (setBoolean): $m3c.hide is"
            - "after step 4 (setBoolean): $c1.hide is"
            - "after step 4 (setBoolean): $c2.hide is"
            - "after step 4 (setBoolean): $c3.hide is"
            - 'after step 4 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 5 (setBoolean): shows"
            - "after step 5 (setBoolean): $p1.hide is"
            - "after step 5 (setBoolean): $p2.hide is"
            - "after step 5 (setBoolean): $p3.hide is"
            - "after step 5 (setBoolean): $m1c.hide is"
            - "after step 5 (setBoolean): $m2c.hide is"
            - "after step 5 (setBoolean): $m3c.hide is"
            - "after step 5 (setBoolean): $c1.hide is"
            - "after step 5 (setBoolean): $c2.hide is"
            - "after step 5 (setBoolean): $c3.hide is"
            - 'after step 5 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 6 (reload): shows"
            - "after step 6 (reload): $p1.hide is"
            - "after step 6 (reload): $p2.hide is"
            - "after step 6 (reload): $p3.hide is"
            - "after step 6 (reload): $m1c.hide is"
            - "after step 6 (reload): $m2c.hide is"
            - "after step 6 (reload): $m3c.hide is"
            - "after step 6 (reload): $c1.hide is"
            - "after step 6 (reload): $c2.hide is"
            - "after step 6 (reload): $c3.hide is"
            - 'after step 6 (reload): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 6 (reload): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 6 (reload): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 7 (setBoolean): $p2.hide is"
            - "after step 7 (setBoolean): $p3.hide is"
            - "after step 7 (setBoolean): $m1c.hide is"
            - "after step 7 (setBoolean): $m2c.hide is"
            - "after step 7 (setBoolean): $m3c.hide is"
            - "after step 7 (setBoolean): $c1.hide is"
            - "after step 7 (setBoolean): $c2.hide is"
            - "after step 7 (setBoolean): $c3.hide is"
            - 'after step 7 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 7 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 7 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 8 (setBoolean): $p3.hide is"
            - "after step 8 (setBoolean): $m1c.hide is"
            - "after step 8 (setBoolean): $m2c.hide is"
            - "after step 8 (setBoolean): $m3c.hide is"
            - "after step 8 (setBoolean): $c1.hide is"
            - "after step 8 (setBoolean): $c2.hide is"
            - "after step 8 (setBoolean): $c3.hide is"
            - 'after step 8 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 9 (setBoolean): $p3.hide is"
            - "after step 9 (setBoolean): $m1c.hide is"
            - "after step 9 (setBoolean): $m2c.hide is"
            - "after step 9 (setBoolean): $m3c.hide is"
            - "after step 9 (setBoolean): $c1.hide is"
            - "after step 9 (setBoolean): $c2.hide is"
            - "after step 9 (setBoolean): $c3.hide is"
            - 'after step 9 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 9 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 9 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 10 (setBoolean): $p3.hide is"
            - "after step 10 (setBoolean): $m1c.hide is"
            - "after step 10 (setBoolean): $m2c.hide is"
            - "after step 10 (setBoolean): $m3c.hide is"
            - "after step 10 (setBoolean): $c1.hide is"
            - "after step 10 (setBoolean): $c2.hide is"
            - "after step 10 (setBoolean): $c3.hide is"
            - 'after step 10 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 10 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 10 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
            - "after step 11 (setBoolean): shows"
            - "after step 11 (setBoolean): $m1c.hide is"
            - "after step 11 (setBoolean): $m2c.hide is"
            - "after step 11 (setBoolean): $m3c.hide is"
            - "after step 11 (setBoolean): $c1.hide is"
            - "after step 11 (setBoolean): $c2.hide is"
            - "after step 11 (setBoolean): $c3.hide is"
            - 'after step 11 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\" name=\"m1c\"/>"'
            - 'after step 11 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[2]\" name=\"m2c\"/>"'
            - 'after step 11 (setBoolean): unexpected error cells-unsupported at "<math copyWithState=\"$ml[3]\" name=\"m3c\"/>"'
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
        ref: "#3015"
        reason: "a copyWithState of a repeat is refused"
        fails:
            - 'after the load: unexpected error cells-banned at ""'
            - 'after step 1 (setBoolean): unexpected error cells-banned at ""'
            - 'after step 2 (click): unexpected error cells-banned at ""'
            - 'after step 3 (drag): unexpected error cells-banned at ""'
            - "after step 4 (setBoolean): renders $cc.rc[1].g: it does not resolve (notFound)"
            - "after step 4 (setBoolean): renders $cc.rc[1].n: it does not resolve (notFound)"
            - "after step 4 (setBoolean): renders $cc.rc[2].n: it does not resolve (notFound)"
            - "after step 4 (setBoolean): $cc.rc[1].t.hide is"
            - "after step 4 (setBoolean): $cc.rc[2].t.hide is"
            - 'after step 4 (setBoolean): unexpected error cells-banned at ""'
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
        ref: "#4437, #4438"
        reason: "$c.h is an unknown property, and a value typed into the source reaches the copy"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$c.h"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$c.h"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$c.h"'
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
expectedFailures:
    cells:
        ref: "#3445"
        reason: 'unsupported: a <list type="vector">, an error box in its place and its copy shows nothing'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">($mi, 2)</list>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">($mi, 2)</list>"'
            - "after step 2 (setBoolean): shows"
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">($mi, 2)</list>"'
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
        ref: "#4422, #4419"
        reason: "a tag made from a collect's entry is refused, and the point's displayDigits from a reference is ignored"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): q shows"
            - "after step 2 (setBoolean): p shows"
            - "after step 2 (setBoolean): q shows"
            - "after step 3 (setBoolean): s shows"
            - 'after the load: unexpected error cells-not-indexable at "<math extend=\"$col[$i]\" simplify/>"'
            - 'after step 1 (typeMath): unexpected error cells-not-indexable at "<math extend=\"$col[$i]\" simplify/>"'
            - 'after step 2 (setBoolean): unexpected error cells-not-indexable at "<math extend=\"$col[$i]\" simplify/>"'
            - 'after step 3 (setBoolean): unexpected error cells-not-indexable at "<math extend=\"$col[$i]\" simplify/>"'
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
            - 'after the load: unexpected error cells-unsupported-attribute at "<number name=\"x\" initialValue=\"$x0\"/>"'
            - "after step 1 (drag): shows"
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "<number name=\"x\" initialValue=\"$x0\"/>"'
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
expectedFailures:
    cells:
        ref: "#3477"
        reason: "a copy of a math's value as a math is unsupported"
        fails:
            - "after the load: shows"
            - "after the load: $c is"
            - 'after the load: unexpected error cells-unsupported at "<math name=\"c\" copy=\"$m.value\"/>"'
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
        ref: "#3803"
        reason: "the copy takes no change, with a warning that the input's change can never land, and follows from; and the info at an index into what an input sets the length of, decided at compile and kept (#3949)"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - 'unexpected warning cells-request-lands-nowhere at "<mathInput name=\"a\"><number copy=\"$s[1]\"/></mathInput>"'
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
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has no xs property: each list is an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<list type=\"math\" copy=\"$P.xs\" displayDigits=\"3\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<list type=\"math\" copy=\"$P.xs\" displayDecimals=\"3\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<list type=\"number\" copy=\"$P.xs\" displayDigits=\"3\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<list type=\"math\" copy=\"$P.xs\"/>"'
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
        ref: "#4554, #3477"
        reason: "simplify after a copy of a math is unsupported, and a copy of a math's value doesn't keep how it was simplified and expanded"
        fails:
            - 'after the load: unexpected error cells-unsupported at "$mc.simplify"'
            - "after step 1 (click): q shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u1\"'
            - 'after step 1 (click): unexpected error cells-unsupported at "$mc.simplify"'
            - "after step 2 (setBoolean): p shows"
            - 'after step 2 (setBoolean): unexpected warning doenet-w0223 at "<updateValue name=\"u1\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "$mc.simplify"'
            - "after step 3 (click): p shows"
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u1\"'
            - 'after step 3 (click): unexpected error cells-unsupported at "$mc.simplify"'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no styleNumber property on a point"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "styleNumber=\"2\""'
            - 'after the load: unexpected error cells-unknown-prop at "$Q.styleNumber"'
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

### COPIES-1.10: children written inside a copy come after the source's; on a value or object, those that make its value replace the source's

**Rule.** Children written inside a copy of a container come after the source's. A tag whose
children are a set of like things it holds (a `<list>`, an `<answer>`, a `<choiceInput>`, a
`<triggerSet>`, `<styleDefinitions>`, `<feedbackDefinitions>`, `<annotations>`,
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an arity error, no warning, and the copy shows nothing"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<number copy=\"$n\"><point>(1,2)</point'
            - 'after the load: unexpected error cells-arity-mismatch at "<number copy=\"$n\"><point>(1,2)</point'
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
    cells:
        ref: "#4632"
        reason: "the points are constrained, but a warning says the constraint is an invalid child"
        fails:
            - 'after the load: unexpected warning doenet-w0107 at "<list name=\"plg\"'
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
expectedFailures:
    cells:
        ref: "#4752"
        reason: "a copy of a conditionalContent is banned"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent copy=\"$cc\"'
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
expectedFailures:
    cells:
        ref: "#4752"
        reason: "a copy of a conditionalContent is refused, and the condition beside a case gives no warning (#3834)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "condition=\"2>3\""'
            - 'after the load: no warning at "condition=\"1=1\""'
            - 'after the load: no warning at "condition=\"1=2\""'
            - 'after the load: no warning at "condition=\"1>2\""'
            - 'after the load: unexpected error cells-banned at "<conditionalContent copy=\"$c1\" condition=\"1=1\"/>"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent copy=\"$c2\" condition=\"1=2\"/>"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent copy=\"$c3\" condition=\"1>2\"/>"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent copy=\"$c4\"/>"'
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
expectedFailures:
    cells:
        ref: "#4752"
        reason: "a copy of a conditionalContent is refused"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent copy=\"$c\" condition=\"true\"/>"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent copy=\"$c\" condition=\"not $b\"/>"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent copy=\"$c\"/>"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent copyWithState=\"$c\" condition=\"true\"/>"'
            - "after step 1 (setBoolean): q shows"
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<conditionalContent copy=\"$c\" condition=\"true\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<conditionalContent copy=\"$c\" condition=\"not $b\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<conditionalContent copy=\"$c\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<conditionalContent copyWithState=\"$c\" condition=\"true\"/>"'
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
    cells:
        ref: "#4752"
        reason: "a copy of a conditionalContent is refused"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-banned at "<conditionalContent copy=\"$c\" condition=\"true\"><text>more</text></conditionalContent>"'
            - "after step 1 (setBoolean): q shows"
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<conditionalContent copy=\"$c\" condition=\"true\"><text>more</text></conditionalContent>"'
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
expectedFailures:
    cells:
        ref: "#3808"
        reason: "the line's equation shows rescaled (0 = -0.4 x + 0.2 y)"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
```

```yaml case
name: an attribute on a copy of an extend reaches the copy's content
doenetML: <graph name="g"><point name="B">(3,4)</point></graph><graph extend="$g" name="g2"/><graph copy="$g2" name="g3" styleNumber="4"/><p>$g3.B.styleNumber</p>
expect: { shows: "[graph] [graph] [graph] 4" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no styleNumber property on a point"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$g3.B.styleNumber"'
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
        reason: "a value typed into the list's <math> reaches the copy and one typed into the copy the list; a point has no xs property, so the input bound to the copy's entry is refused and typing into it throws"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<mathInput name=\"mcex1\" bindValueTo=\"$cex[1]\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<mathInput name=\"mcex1\" bindValueTo=\"$cex[1]\"/>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<mathInput name=\"mcex1\" bindValueTo=\"$cex[1]\"/>"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-arity-mismatch at "<mathInput name=\"mcex1\" bindValueTo=\"$cex[1]\"/>"'
            - "after step 4 (typeMath): Error"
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
        reason: "an extend of a repeat as a list is refused (e0065), an error box in its place, and typing into the input bound to the copy throws"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<list name=\"e\" extend=\"$r\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<mathInput name=\"ic\" bindValueTo=\"$c[1]\"/>"'
            - "after step 1 (typeMath): Error"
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
        reason: "a list has no hidden or styleNumber property, nor a math hidden; a list made from a point or from a group is refused (e0065, cells-list-of-lists), and a copy of one is boxed; unordered from a reference on a math is an error (e0090); the extend of a copy of a copy of the list shows 0, 1"
        fails:
            - 'after step 1 (setBoolean): pb shows'
            - 'after the load: pa shows'
            - 'after the load: v shows'
            - 'after the load: u shows'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$P\" name=\"eP\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<list copy=\"$eP\" name=\"cP\"/>"'
            - 'after the load: unexpected error cells-list-of-lists at "$g"'
            - 'after the load: unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<list copy=\"$ch\" name=\"cch\"/>"'
            - 'after the load: unexpected error doenet-e0090 at "unordered=\"$bl\""'
            - 'after the load: unexpected error cells-boxed-referent at "<math copy=\"$um\" name=\"ucm\"/>"'
            - 'after the load: unexpected error cells-unknown-prop at "$le.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$c.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$cP.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$d.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$dd.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$edd.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$ge.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$gcc.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$eh.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$ch.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$cch.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$cm.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$k.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$k.styleNumber"'
            - 'after the load: unexpected error cells-unknown-prop at "$ks.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$ul.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$uc.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$ue.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$um.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$ucm.hidden"'
            - 'after step 1 (setBoolean): pa shows'
            - 'after step 1 (setBoolean): v shows'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$P\" name=\"eP\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-boxed-referent at "<list copy=\"$eP\" name=\"cP\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-list-of-lists at "$g"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-boxed-referent at "<list copy=\"$ch\" name=\"cch\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0090 at "unordered=\"$bl\""'
            - 'after step 1 (setBoolean): unexpected error cells-boxed-referent at "<math copy=\"$um\" name=\"ucm\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$le.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$c.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$cP.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$d.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$dd.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$edd.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$ge.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$gcc.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$eh.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$ch.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$cch.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$cm.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$k.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$k.styleNumber"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$ks.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$ul.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$uc.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$ue.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$um.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$ucm.hidden"'
            - 'after step 2 (setBoolean): u shows'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$P\" name=\"eP\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-boxed-referent at "<list copy=\"$eP\" name=\"cP\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-list-of-lists at "$g"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-boxed-referent at "<list copy=\"$ch\" name=\"cch\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0090 at "unordered=\"$bl\""'
            - 'after step 2 (setBoolean): unexpected error cells-boxed-referent at "<math copy=\"$um\" name=\"ucm\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$le.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$c.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$cP.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$d.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$dd.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$edd.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$ge.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$gcc.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$eh.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$ch.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$cch.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$cm.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$k.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$k.styleNumber"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$ks.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$ul.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$uc.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$ue.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$um.hidden"'
            - 'after step 2 (setBoolean): unexpected error cells-unknown-prop at "$ucm.hidden"'
            - 'after step 3 (setBoolean): u shows'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$P\" name=\"eP\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-boxed-referent at "<list copy=\"$eP\" name=\"cP\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-list-of-lists at "$g"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-boxed-referent at "<list copy=\"$ch\" name=\"cch\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0090 at "unordered=\"$bl\""'
            - 'after step 3 (setBoolean): unexpected error cells-boxed-referent at "<math copy=\"$um\" name=\"ucm\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$le.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$c.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$cP.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$d.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$dd.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$edd.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$ge.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$gcc.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$eh.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$ch.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$cch.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$cm.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$k.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$k.styleNumber"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$ks.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$ul.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$uc.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$ue.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$um.hidden"'
            - 'after step 3 (setBoolean): unexpected error cells-unknown-prop at "$ucm.hidden"'
            - 'after step 4 (setBoolean): u shows'
            - 'after step 4 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$P\" name=\"eP\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-boxed-referent at "<list copy=\"$eP\" name=\"cP\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-list-of-lists at "$g"'
            - 'after step 4 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$g\" name=\"gc\"/>"'
            - 'after step 4 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$gh\" name=\"eh\"/>"'
            - 'after step 4 (setBoolean): unexpected error doenet-e0065 at "<list copy=\"$gh\" name=\"ch\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-boxed-referent at "<list copy=\"$ch\" name=\"cch\"/>"'
            - 'after step 4 (setBoolean): unexpected error doenet-e0090 at "unordered=\"$bl\""'
            - 'after step 4 (setBoolean): unexpected error cells-boxed-referent at "<math copy=\"$um\" name=\"ucm\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$le.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$c.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$cP.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$d.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$dd.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$edd.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$ge.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$gcc.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$eh.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$ch.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$cch.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$cm.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$k.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$k.styleNumber"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$ks.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$ul.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$uc.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$ue.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$um.hidden"'
            - 'after step 4 (setBoolean): unexpected error cells-unknown-prop at "$ucm.hidden"'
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
case shows, `$cc[1].r`).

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
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||＿|after" }]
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
    cells:
        ref: "#4594, #4730"
        reason: "a tag in error in a case not shown is drawn as an error box; the refusals (cells-banned, cells-bad-collect, cells-path-too-deep, cells-unsupported) do not quote the reference and the tag"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<repeat extend=\"$n\"/>" quoting ["$n","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$r[1]\"/>" quoting ["$r[1]","<repeat>"]'
            - 'after the load: no error at "<repeat copy=\"$h\"/>" quoting ["$h","<repeat>"]'
            - 'after the load: no error at "<select extend=\"$n\"/>" quoting ["$n","<select>"]'
            - 'after the load: no error at "<collect copy=\"$n\"/>" quoting ["$n","<collect>"]'
            - 'after the load: no error at "<repeat copyWithState=\"$n.value\"/>" quoting ["$n.value","<repeat>"]'
            - 'after the load: no error at "<sampleRandomNumbers name=\"e\" extend=\"$srn\"/>" quoting ["$srn","<sampleRandomNumbers>"]'
            - 'after the load: no error at "<selectRandomNumbers extend=\"$sarn\"/>" quoting ["$sarn","<selectRandomNumbers>"]'
            - 'after the load: no error at "<repeat extend=\"$n\"/>" quoting ["$n","<repeat>"]'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$n\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$r[1]\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copy=\"$h\"/>"'
            - 'after the load: unexpected error cells-banned at "<select extend=\"$n\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect copy=\"$n\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$n.value\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<sampleRandomNumbers name=\"e\" extend=\"$srn\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<selectRandomNumbers extend=\"$sarn\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$n\"/>"'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$n\"/>" quoting ["$n","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$r[1]\"/>" quoting ["$r[1]","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat copy=\"$h\"/>" quoting ["$h","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<select extend=\"$n\"/>" quoting ["$n","<select>"]'
            - 'after step 1 (setBoolean): no error at "<collect copy=\"$n\"/>" quoting ["$n","<collect>"]'
            - 'after step 1 (setBoolean): no error at "<repeat copyWithState=\"$n.value\"/>" quoting ["$n.value","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<sampleRandomNumbers name=\"e\" extend=\"$srn\"/>" quoting ["$srn","<sampleRandomNumbers>"]'
            - 'after step 1 (setBoolean): no error at "<selectRandomNumbers extend=\"$sarn\"/>" quoting ["$sarn","<selectRandomNumbers>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$n\"/>" quoting ["$n","<repeat>"]'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$n\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$r[1]\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat copy=\"$h\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<select extend=\"$n\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-bad-collect at "<collect copy=\"$n\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat copyWithState=\"$n.value\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-path-too-deep at "<sampleRandomNumbers name=\"e\" extend=\"$srn\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-path-too-deep at "<selectRandomNumbers extend=\"$sarn\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$n\"/>"'
            - 'after step 2 (reload): no error at "<repeat extend=\"$n\"/>" quoting ["$n","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$r[1]\"/>" quoting ["$r[1]","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat copy=\"$h\"/>" quoting ["$h","<repeat>"]'
            - 'after step 2 (reload): no error at "<select extend=\"$n\"/>" quoting ["$n","<select>"]'
            - 'after step 2 (reload): no error at "<collect copy=\"$n\"/>" quoting ["$n","<collect>"]'
            - 'after step 2 (reload): no error at "<repeat copyWithState=\"$n.value\"/>" quoting ["$n.value","<repeat>"]'
            - 'after step 2 (reload): no error at "<sampleRandomNumbers name=\"e\" extend=\"$srn\"/>" quoting ["$srn","<sampleRandomNumbers>"]'
            - 'after step 2 (reload): no error at "<selectRandomNumbers extend=\"$sarn\"/>" quoting ["$sarn","<selectRandomNumbers>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$n\"/>" quoting ["$n","<repeat>"]'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$n\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$r[1]\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat copy=\"$h\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<select extend=\"$n\"/>"'
            - 'after step 2 (reload): unexpected error cells-bad-collect at "<collect copy=\"$n\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat copyWithState=\"$n.value\"/>"'
            - 'after step 2 (reload): unexpected error cells-path-too-deep at "<sampleRandomNumbers name=\"e\" extend=\"$srn\"/>"'
            - 'after step 2 (reload): unexpected error cells-path-too-deep at "<selectRandomNumbers extend=\"$sarn\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$n\"/>"'
            - 'after step 3 (load): q shows'
            - 'after step 3 (load): unexpected error cells-banned at "<select copy=\"$s\"/>"'
            - 'after step 3 (load): unexpected error cells-unknown-prop at "$c.numItems"'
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
