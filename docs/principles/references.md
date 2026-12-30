# References and `extend`

What a bare reference `$x` and an `extend` mean. A `copy` is in [copies.md](copies.md), how a name
is found in [names.md](names.md).

Part of the [DoenetML principles](README.md). `REFERENCES-1.n` are Tier 1, author guarantees;
`REFERENCES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript
core and the cells core, except where Coverage gaps says otherwise. A result reads "shows" for what
the rendered document shows, and `＿` for a blank; an input shows its
value in brackets, `[x]`, and a graph or an answer shows as `[graph]` or `[answer]`. "Type `x` in
`mi`" is a reader entering `x` in the input `mi`; "check `b`" checks the boolean input `b`. A
diagnostic is given by its level and the text it marks; its code and words are today's
(DIAGNOSTICS' Tier 3 note).

## The forms in one picture

| Form | What it is | State | References inside the source |
|---|---|---|---|
| `$x` | x itself, shown again | shared with x | keep the meaning they have in x |
| `<T extend="$x" …/>` | x itself, with the changes written on it | shared with x | keep the meaning they have in x, or name the extend's counterpart (REFERENCES-1.8) |
| `<T copy="$x" …/>` | x's DoenetML written again here: no reader state, its own random choices | its own, starting as written | COPIES-1.4, COPIES-1.6 |
| `<T copyWithState="$x" …/>` | x's DoenetML pasted here, with the reader's current state and x's random choices | its own, starting from x's | COPIES-1.4, COPIES-1.6 |

For the author, one sentence: an `extend` is the same component, with your changes; a reference is
the extend with no changes.

---

## What a reference is

### REFERENCES-1.1: a tag you write makes that tag; while its source is missing, the tag is missing

**Rule.** `<T extend="$x" …>…</T>` makes exactly one T, whatever x holds, so a `<math>` can be read
as a math (`$e + 1`, `$e.value`, an answer that checks `$e`). Whether a T can be made from x is
decided at load, from the DoenetML alone (REFERENCES-2.2); x need not be there.

While x is missing (an index that names nothing now, a value that doesn't convert, no case shown,
a case holding nothing) the tag is missing too, whatever it adds: it shows `＿` inline, isn't drawn
in a graph, and a missing input has no box, so the reader can't type into what a link will later
replace. A name on it reads it as missing, and `hide` still hides it. A missing tag is not `<T/>`:
`<number/>` is `NaN`, a missing `<number>` is `＿`. When x is there again, the tag is made from it
again, with its own attributes and children. Each cause is reported as for the bare reference: an
error at the reference when the DoenetML proves it can never name anything (DIAGNOSTICS-2.7), an
info while a value decides it (DIAGNOSTICS-2.2).

**Examples.**
| Written | Result |
|---|---|
| `<p><math extend="$nothing"/></p><p>a</p>` | shows `＿`, then an error box, then `a`; an error at `$nothing` (today `e0104`) |
| `<list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math extend="$l[$i]"/></p>` | shows `1, 2 [3] ＿`, with an info at the `<math>` (today `i0054`). Type `1` in `i`: `1, 2 [1] 1`, and the info stays |
| `<list name="l" type="number">1 2</list><mathInput name="i" prefill="3"/><p><number extend="$l[$i]"/></p>` | shows `1, 2 [3] ＿`, with an info at the `<number>` |
| `<repeat name="r" for="1 2" valueName="v"><p>$v</p></repeat><mathInput name="i" prefill="3"/><p extend="$r[$i]">note</p><p>end</p>` | shows `1 2 [3] ＿ end`, with an info at the `<p>`. Type `1` in `i`: `1 2 [1] 1note end` |
| `<repeat name="r" for="1 2"><mathInput name="mi"/></repeat><mathInput name="i" prefill="3"/><p><mathInput extend="$r[$i].mi"/></p>` | shows `[], [] [3] ＿`, with an info at the extend. Type `2` in `i`: `[], [] [2] []` |
| `<mathInput name="mi" prefill="(1,2)"/><graph><point name="P" extend="$mi"/></graph><p>$P.x</p>` | shows `[(1, 2)] [graph] 1`, with an info at the `<point>` (today `i0053`). Type `x` in `mi`: `[x] [graph] ＿`, P not drawn |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math></case></conditionalContent><p><math extend="$cc"/></p>` | shows `[false] ＿`, with an info at the `<math>` (today `i0055`). Check `b`: `[true] 1 1` |
| `<list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math name="m" extend="$l[$i]"/> $m.value</p>` | shows `1, 2 [3] ＿ ＿`, with an info at the `<math>` |
| `<list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math extend="$l[$i]" hide/>a</p>` | shows `1, 2 [3] a`, with an info at the `<math>` |

**Exceptions.**
- An entry that has no value yet but can be written (`<text extend="$ci.selectedValue"/>` before a
  choice, `<feedback extend="$aw.feedback"/>`) is linked to the entry, so a write reaches it, and is
  not missing; the bare `$ci.selectedValue` is `＿`.
- A `<group>` or list made from what is missing: it holds nothing (VALUES-1.2). A `<group>` or
  `<list>` made from a reference in error holds nothing too (DIAGNOSTICS-2.7).
- Which pairs of types are allowed: REFERENCES-2.2.

**Why.** An author who writes `<math>` needs to know it is a math. A value that is sometimes missing
is still of its type, so presence needn't be guaranteed for the type to be.

**Related.** REFERENCES-1.2, REFERENCES-2.2, COPIES-1.8, VALUES-1.2, DIAGNOSTICS-2.2,
DIAGNOSTICS-2.7, CHOICES-1.5.

**Status.** Known violations: #3235 (the JavaScript core's flat document names a missing tag by its
type, with `<T/>`'s value; a missing label reads `""`; a few missing tags made through a `<group>`,
a repeat's iteration or a name in a case not shown lack their info), #4473 (the JavaScript core: a `<text>` holding a
coordinate of a missing point shows 0), #4523 (the JavaScript core: a number from a
conditionalContent of texts is `NaN` once its case changes).

**Cases.**

```yaml case
name: a tag whose referent can never be found is an error at the reference
doenetML: <p><math extend="$nothing"/></p><p>a</p>
expect:
    shows: ＿ ⟦e0104⟧ a
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a box in place of the math, not the math as `＿` with its box after it"
        fails:
            - "after the load: shows"
```

```yaml case
name: a tag of an index that names nothing now is missing until it names one, with an info, which stays
doenetML: <list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math extend="$l[$i]"/></p>
expect:
    shows: 1, 2 [3] ＿
    diagnostics:
        - { level: info, marks: '<math extend="$l[$i]"/>', code: doenet-i0054 }
steps:
    - do: typeMath
      name: i
      value: "1"
      expect:
          shows: 1, 2 [1] 1
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "<math extend=\"$l[$i]\"/>"'
```

```yaml case
name: a missing number is a blank, not NaN
doenetML: <list name="l" type="number">1 2</list><mathInput name="i" prefill="3"/><p><number extend="$l[$i]"/></p>
expect:
    shows: 1, 2 [3] ＿
    diagnostics:
        - { level: info, marks: '<number extend="$l[$i]"/>', code: doenet-i0054 }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing <number> as NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: a missing container is a blank, and comes back with its own children
doenetML: <repeat name="r" for="1 2" valueName="v"><p>$v</p></repeat><mathInput name="i" prefill="3"/><p extend="$r[$i]">note</p><p>end</p>
expect:
    shows: 1 2 [3] ＿ end
    diagnostics:
        - { level: info, marks: '<p extend="$r[$i]">note</p>', code: doenet-i0054 }
steps:
    - do: typeMath
      name: i
      value: "1"
      expect:
          shows: 1 2 [1] 1note end
expectedFailures:
    js:
        ref: "#3235, #3949"
        reason: "the flat document shows the missing <p> as nothing; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): no info at "<p extend=\"$r[$i]\">note</p>"'
```

```yaml case
name: a missing input has no box
doenetML: <repeat name="r" for="1 2"><mathInput name="mi"/></repeat><mathInput name="i" prefill="3"/><p><mathInput extend="$r[$i].mi"/></p>
expect:
    shows: "[], [] [3] ＿"
    diagnostics:
        - { level: info, marks: '<mathInput extend="$r[$i].mi"/>' }
steps:
    - do: typeMath
      name: i
      value: "2"
      expect:
          shows: "[], [] [2] []"
expectedFailures:
    js:
        ref: "#3235, #3949"
        reason: "the flat document shows the missing input as a box; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): no info at "<mathInput extend=\"$r[$i].mi\"/>"'
```

```yaml case
name: a point from a value that isn't a tuple is missing, with an info, and not drawn
doenetML: <mathInput name="mi" prefill="(1,2)"/><graph><point name="P" extend="$mi"/></graph><p>$P.x</p>
expect:
    shows: "[(1, 2)] [graph] 1"
    diagnostics:
        - { level: info, marks: <point name="P" extend="$mi"/>, code: doenet-i0053 }
steps:
    - do: typeMath
      name: mi
      value: x
      expect:
          shows: "[x] [graph] ＿"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: no info at "<point name=\"P\" extend=\"$mi\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<point name=\"P\" extend=\"$mi\"/>"'
```

```yaml case
name: a tag of a conditionalContent holding nothing now is missing, with an info
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math></case></conditionalContent><p><math extend="$cc"/></p>
expect:
    shows: "[false] ＿"
    diagnostics:
        - { level: info, marks: <math extend="$cc"/>, code: doenet-i0055 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 1"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (setBoolean): no info at "<math extend=\"$cc\"/>"'
```

```yaml case
name: a name on a missing tag reads it as missing
doenetML: <list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math name="m" extend="$l[$i]"/> $m.value</p>
expect:
    shows: 1, 2 [3] ＿ ＿
    diagnostics:
        - { level: info, marks: '<math name="m" extend="$l[$i]"/>', code: doenet-i0054 }
```

```yaml case
name: hide still hides a missing tag
doenetML: <list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math extend="$l[$i]" hide/>a</p>
expect:
    shows: 1, 2 [3] a
    diagnostics:
        - { level: info, marks: '<math extend="$l[$i]" hide/>', code: doenet-i0054 }
```

```yaml case
name: a math made from a math with a name, from an entry of a collect and from the entry's value has the value, and a point made from a point in a graph is a point
doenetML: |
    <math name="m">1.5</math><section name="s"><math renderMode="display">2</math></section>
    <collect componentType="math" from="$s" name="c"/>
    <p name="p">[<math name="named" extend="$m"/>] $named [<math extend="$c[1]"/>] [<math extend="$c[1].value"/>]</p>
    <graph name="g"><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph>
expect:
    showsOf: [{ name: p, shows: "[1.5] 1.5 [2] [2]" }]
    renders: { P: { kind: point, coords: [1, 2] }, Q: { kind: point, coords: [1, 2] } }
```

```yaml case
name: each kind of tag made from what a case holds is missing while the case isn't shown, unlike the tag written empty, with an info, which stays once it is shown
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><math name="m">1</math><number name="n">2</number><text name="t">a</text><boolean name="B">true</boolean><point name="P">(3,4)</point></case></conditionalContent></setup>
    <p name="e">[<text/>][<number/>][<boolean/>][<point/>]</p>
    <p name="p">$cc.m|$cc.n|$cc.t|$cc.B|$cc.P</p><p name="q"><math extend="$cc.m"/>|<number extend="$cc.n"/>|<text extend="$cc.t"/>|<math extend="$cc.n"/>|<text extend="$cc.n"/>|<number extend="$cc.n.value"/>|<math extend="$cc.P.x"/></p><p name="r"><boolean extend="$cc.B"/></p><p name="s"><point extend="$cc.P"/></p>
expect: { showsOf: [{ name: e, shows: "[][NaN][false][(0, 0)]" }, { name: p, shows: "＿|＿|＿|＿|＿" }, { name: q, shows: "＿|＿|＿|＿|＿|＿|＿" }, { name: r, shows: "false" }, { name: s, shows: "＿" }], diagnostics: [{ level: info, marks: '<math extend="$cc.m"/>' }, { level: info, marks: '<number extend="$cc.n"/>' }, { level: info, marks: '<text extend="$cc.t"/>' }, { level: info, marks: '<math extend="$cc.n"/>' }, { level: info, marks: '<text extend="$cc.n"/>' }, { level: info, marks: '<number extend="$cc.n.value"/>' }, { level: info, marks: '<math extend="$cc.P.x"/>' }, { level: info, marks: '<boolean extend="$cc.B"/>' }, { level: info, marks: '<point extend="$cc.P"/>' }, { level: info, marks: '$cc.m' }, { level: info, marks: '$cc.n' }, { level: info, marks: '$cc.t' }, { level: info, marks: '$cc.B' }, { level: info, marks: '$cc.P' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1|2|a|true|(3, 4)" }, { name: q, shows: "1|2|a|2|2|2|3" }, { name: r, shows: "true" }, { name: s, shows: "(3, 4)" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿|＿" }, { name: q, shows: "＿|＿|＿|＿|＿|＿|＿" }] } }
expectedFailures:
    js:
        ref: "#3235, #3949"
        reason: "the flat document shows a missing number as NaN, a missing text as nothing and a missing point as (0, 0), and a tag made from a name in a case not shown has no info; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - "after the load: q shows"
            - "after step 2 (setBoolean): q shows"
            - "after the load: s shows"
            - 'no info at "<math extend=\"$cc.m\"/>"'
            - 'no info at "<number extend=\"$cc.n\"/>"'
            - 'no info at "<text extend=\"$cc.t\"/>"'
            - 'no info at "<math extend=\"$cc.n\"/>"'
            - 'no info at "<text extend=\"$cc.n\"/>"'
            - 'no info at "<number extend=\"$cc.n.value\"/>"'
            - 'no info at "<math extend=\"$cc.P.x\"/>"'
            - 'no info at "<boolean extend=\"$cc.B\"/>"'
            - 'no info at "<point extend=\"$cc.P\"/>"'
            - 'no info at "$cc.m"'
            - 'no info at "$cc.n"'
            - 'no info at "$cc.t"'
            - 'no info at "$cc.B"'
            - 'no info at "$cc.P"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.m"'
            - 'no info at "$cc.n"'
            - 'no info at "$cc.t"'
            - 'no info at "$cc.B"'
            - 'no info at "$cc.P"'
```

```yaml case
name: each kind of tag extending or copying what names nothing is one error, at the reference, whatever it adds
principle: DIAGNOSTICS-2.7
doenetML: |
    <p name="p">[<math extend="$nothing">+1</math>][<text extend="$nothing">hi</text>][<mathInput extend="$nothing"/>][<number extend="$nothing"/>][<boolean extend="$nothing"/>][<point extend="$nothing"/>][<group extend="$nothing">hi</group>][<math copy="$nothing"/>]</p>
expect: { diagnostics: [{ level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }] }
```

```yaml case
name: a missing point's coordinate is a blank in a paragraph, a math and a text
doenetML: |
    <mathInput name="mi" prefill="x"/><graph name="g"><point name="P" extend="$mi"/><point name="R">(1,2)</point></graph><p name="p">$P|$P.x|<math>$P.x+1</math>|<text>$P.x</text></p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿+1|＿" }], diagnostics: [{ level: info, marks: '<point name="P" extend="$mi"/>' }] }
expectedFailures:
    js:
        ref: "#3235, #4473"
        reason: "the flat document shows the missing point as (0, 0), and a text holding its coordinate shows 0"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a tag made from the choice of a choice input shows a blank before a choice, and the choice after
principle: VALUES-2.3
doenetML: |
    <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p name="p">[<text extend="$ci.selectedValue"/>][$ci.selectedValue]</p>
expect: { showsOf: [{ name: p, shows: "[＿][＿]" }] }
steps:
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: p, shows: "[b][b]" }] } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the tag as an empty text"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a math or a point from a group holding one made from a group's conditional follows the case shown, both ways, through a reload
principle: [REFERENCES-2.2, LISTS-2.4]
doenetML: |
    <booleanInput name="b"/>
    <group name="g0"><conditionalContent><case condition="$b"><text>1</text></case><else><text>a</text></else></conditionalContent></group><group name="g1"><math extend="$g0"/></group>
    <group name="h0"><conditionalContent><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point></else></conditionalContent></group><group name="h1"><point extend="$h0"/></group>
    <p name="p"><math extend="$g1"/></p><p name="q"><point extend="$h1"/></p>
expect: { showsOf: [{ name: p, shows: "a" }, { name: q, shows: "(3, 4)" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1" }, { name: q, shows: "(1, 2)" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "a" }, { name: q, shows: "(3, 4)" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1" }, { name: q, shows: "(1, 2)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "1" }, { name: q, shows: "(1, 2)" }] } }
```

```yaml case
name: a text from an iteration and a math from a list entry stay missing, with an info at each, while each index typed, or none, names nothing, through a reload
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="n" prefill="3"/><repeat name="r" for="a b" valueName="v"><text>$v</text></repeat><list name="ml">7 8</list>
    <p name="p1">[<text extend="$r[$n]"/>]</p><p name="p2">[<math extend="$ml[$n]"/>]</p><p name="p3">$n</p>
expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: p2, shows: "[＿]" }, { name: p3, shows: "3" }], diagnostics: &d2 [{ level: info, marks: '<text extend="$r[$n]"/>' }, { level: info, marks: '<math extend="$ml[$n]"/>' }] }
steps:
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: p2, shows: "[＿]" }, { name: p3, shows: "4" }], diagnostics: *d2 } }
    - { do: typeMath, name: n, value: "", expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: p2, shows: "[＿]" }, { name: p3, shows: "＿" }], diagnostics: *d2 } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: p2, shows: "[＿]" }, { name: p3, shows: "＿" }], diagnostics: *d2 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing text as nothing"
        fails:
            - 'after the load: p1 shows'
            - 'after step 1 (typeMath): p1 shows'
            - 'after step 2 (typeMath): p1 shows'
            - 'after step 3 (reload): p1 shows'
```

```yaml case
name: an extend of a paragraph with a child of its own is a blank, without the child, while no index or one past the end is typed, through a reload
doenetML: |
    <mathInput name="n"/><repeat name="r" for="a b" valueName="v"><p>$v</p></repeat>
    <section name="s"><p extend="$r[$n]">!</p></section><p name="q">$n</p>
expect: { showsOf: [{ name: s, shows: "＿" }, { name: q, shows: "＿" }], diagnostics: &d4 [{ level: info, marks: '<p extend="$r[$n]">!</p>' }] }
steps:
    - { do: typeMath, name: n, value: "5", expect: { showsOf: [{ name: s, shows: "＿" }, { name: q, shows: "5" }], diagnostics: *d4 } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: s, shows: "＿" }, { name: q, shows: "3" }], diagnostics: *d4 } }
    - { do: reload, expect: { showsOf: [{ name: s, shows: "＿" }, { name: q, shows: "3" }], diagnostics: *d4 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing paragraph as nothing"
        fails:
            - 'after the load: s shows'
            - 'after step 1 (typeMath): s shows'
            - 'after step 2 (typeMath): s shows'
            - 'after step 3 (reload): s shows'
```

```yaml case
name: an input reached by an index a button writes is the input of the iteration the index names, and what is typed in it goes there, through a reload
principle: REFERENCES-1.4
doenetML: |
    <number name="k">1</number><updateValue name="u" target="$k" newValue="2"/><repeat name="r" for="5 6" valueName="v"><mathInput prefill="$v"/></repeat>
    <p name="p1"><mathInput name="ex" extend="$r[$k]"/>|$ex</p><p name="p2">$r[1]|$r[2]</p>
expect: { showsOf: [{ name: p1, shows: "[5]|5" }, { name: p2, shows: "[5]|[6]" }] }
steps:
    - { do: typeMath, name: ex, value: "9", expect: { showsOf: [{ name: p1, shows: "[9]|9" }, { name: p2, shows: "[9]|[6]" }] } }
    - { do: click, name: u, expect: { showsOf: [{ name: p1, shows: "[6]|6" }, { name: p2, shows: "[9]|[6]" }] } }
    - { do: typeMath, name: ex, value: "7", expect: { showsOf: [{ name: p1, shows: "[7]|7" }, { name: p2, shows: "[9]|[7]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "[7]|7" }, { name: p2, shows: "[9]|[7]" }] } }
```

```yaml case
name: an input reached by an index stays a blank, with an info, while each index typed names nothing, through a reload
doenetML: |
    <mathInput name="k" prefill="3"/><repeat name="r" for="5 6" valueName="v"><mathInput prefill="$v"/></repeat>
    <p name="p1"><mathInput name="ex" extend="$r[$k]"/></p><p name="p2">$ex</p><p name="p3">$k</p>
expect: { showsOf: [{ name: p1, shows: "＿" }, { name: p2, shows: "＿" }, { name: p3, shows: "3" }], diagnostics: &d6 [{ level: info, marks: '<mathInput name="ex" extend="$r[$k]"/>' }] }
steps:
    - { do: typeMath, name: k, value: "4", expect: { showsOf: [{ name: p1, shows: "＿" }, { name: p2, shows: "＿" }, { name: p3, shows: "4" }], diagnostics: *d6 } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "＿" }, { name: p2, shows: "＿" }, { name: p3, shows: "4" }], diagnostics: *d6 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing input as a box"
        fails:
            - 'after the load: p1 shows'
            - 'after step 1 (typeMath): p1 shows'
            - 'after step 2 (reload): p1 shows'
```

```yaml case
name: a point from an entry of a list that holds a math input or a math of one stays missing, with an info, while each value typed is no tuple, through a reload
principle: REFERENCES-2.2
doenetML: |
    <mathInput name="mi" prefill="1"/><math name="m">$mi</math><list name="l" type="math">$mi</list><list name="l2" type="math">$m</list>
    <p name="p"><point extend="$l[1]"/>|<point extend="$l2[1]"/></p><p name="r"><point extend="$m"/></p><p name="q">$mi</p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: r, shows: "＿" }, { name: q, shows: "1" }], diagnostics: &d18 [{ level: info, marks: '<point extend="$l[1]"/>' }, { level: info, marks: '<point extend="$l2[1]"/>' }, { level: info, marks: '<point extend="$m"/>' }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: r, shows: "＿" }, { name: q, shows: "5" }], diagnostics: *d18 } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "＿|＿" }, { name: r, shows: "＿" }, { name: q, shows: "5" }], diagnostics: *d18 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p shows'
            - 'after the load: r shows'
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): r shows'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): r shows'
    cells:
        ref: "#4592, #4480, #4957"
        reason: "a point from an entry of a list has no info"
        fails:
            - 'after the load: no info at "<point extend=\"$l[1]\"/>"'
            - 'after the load: no info at "<point extend=\"$l2[1]\"/>"'
            - 'after step 1 (typeMath): no info at "<point extend=\"$l[1]\"/>"'
            - 'after step 1 (typeMath): no info at "<point extend=\"$l2[1]\"/>"'
            - 'after step 2 (reload): no info at "<point extend=\"$l[1]\"/>"'
            - 'after step 2 (reload): no info at "<point extend=\"$l2[1]\"/>"'
```

```yaml case
name: a point from an entry of a list that holds a math follows the tuples written to the math, through a reload
principle: REFERENCES-2.2
# a button writes the tuple, so the math never holds what is no tuple (#3949)
doenetML: |
    <math name="m">(1,2)</math><updateValue name="u" target="$m" newValue="(3,4)"/><list name="l">$m</list><list name="lm" type="math">$m</list>
    <p name="p"><point extend="$l[1]"/>|<point extend="$lm[1]"/>|<point extend="$m"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2)|(1, 2)|(1, 2)" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "(3, 4)|(3, 4)|(3, 4)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(3, 4)|(3, 4)|(3, 4)" }] } }
```

```yaml case
name: a number made from an entry of a sequence is a blank while the sequence is too short, in a math and in the grid of a graph and its extend, and is read again once it is there
doenetML: |
    <mathInput name="k" prefill="1"/><setup><sequence name="s" to="$k"/><number name="a">3</number></setup><number name="n" extend="$s[2]"/><math name="m">$n+1</math>
    <graph name="g" grid="$a $n"/><graph name="h" extend="$g"/>
expect:
    showsOf: [{ name: m, shows: "＿ + 1" }]
    renders: { g: { grid: none }, h: { grid: none } }
    diagnostics: [{ level: info, marks: 'to="$k"' }, { level: info, marks: '<number name="n" extend="$s[2]"/>' }, { level: info, marks: 'grid="$a $n"' }]
steps:
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: m, shows: "2 + 1" }], renders: { g: { grid: [3, 2] }, h: { grid: [3, 2] } } } }
    - { do: typeMath, name: k, value: "1", expect: { showsOf: [{ name: m, shows: "＿ + 1" }], renders: { g: { grid: none }, h: { grid: none } } } }
    - { do: typeMath, name: k, value: "3", expect: { showsOf: [{ name: m, shows: "2 + 1" }], renders: { g: { grid: [3, 2] }, h: { grid: [3, 2] } } } }
expectedFailures:
    js:
        ref: "#3949, #3072"
        reason: "no info at the attributes, and one at the number only while it is a blank; a warning at each graph while its grid can't be used"
        fails:
            - 'no info at "to=\"$k\""'
            - 'no info at "grid=\"$a $n\""'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g\" grid=\"$a $n\"/>"'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"h\" extend=\"$g\"/>"'
            - 'after step 1 (typeMath): no info at "<number name=\"n\" extend=\"$s[2]\"/>"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0119 at "<graph name=\"g\" grid=\"$a $n\"/>"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0119 at "<graph name=\"h\" extend=\"$g\"/>"'
            - 'after step 3 (typeMath): no info at "<number name=\"n\" extend=\"$s[2]\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at the attributes"
        fails:
            - 'no info at "to=\"$k\""'
            - 'no info at "grid=\"$a $n\""'
```

### REFERENCES-1.2: `$x` means the `extend` with nothing added

**Rule.** `$x` means `<T extend="$x"/>`, where T is the tag `$x` stands for: x's own tag, or an
input's value type (REFERENCES-1.3). The two show, link and report the same, a missing referent
included. Write the `extend` out only to change the type, or to add a name, attributes or children;
once it has any of these it is no longer the bare form.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">x</math><p>$m</p><p><math extend="$m"/></p>` | shows `x x x` |
| `<p>$nothing</p><p><math extend="$nothing"/></p>` | shows an error box, then `＿` and an error box; an error at each `$nothing` |
| `<mathInput name="mi" prefill="x"/><p>$mi <math extend="$mi"/></p>` | shows `[x] x x`. Type `y` in `mi`: `[y] y y` |
| `<list name="l">1 2</list><mathInput name="i" prefill="3"/><p>$l[$i]</p>` | shows `1, 2 [3] ＿`, with an info at `$l[$i]`. Type `1` in `i`: `1, 2 [1] 1` |
| `<conditionalContent><case name="c" condition="true">a</case></conditionalContent><p>$c</p>` | shows `a`, then an error box; an error at `$c` (today `e0061`) |

**Exceptions.**
- A `<case>`, `<else>` or `<option>` can't be extended, bare `$c` included: REFERENCES-1.9.
- A name alone already changes the click identity: REFERENCES-2.3.
- A reference in error: a tag of one component is made without it and shows `＿`, then its error
  box, where the bare form is the box alone; a `<group>` or `<list>` holds nothing
  (DIAGNOSTICS-2.7).
- Among the items of a list or an operator, `$a$b` is one item, and
  `<number extend="$a"/><number extend="$b"/>` two: where a value is read, a reference acts as the
  value written there (VALUES-1.1), so it joins what it touches, and a tag is an item of its own
  (LISTS-1.6). In a `<math>`, which splits nothing, the two agree.

**Why.** Authors write `$x` all the time; it must mean the one thing they can also write out.

**Related.** REFERENCES-1.1, REFERENCES-1.3, REFERENCES-2.1, REFERENCES-1.9, VALUES-1.5.

**Status.** Known violations: #1499 (a bare index that names nothing now has no info).

**Cases.**

```yaml case
name: $m and <math extend="$m"/> show the same
doenetML: <math name="m">x</math><p>$m</p><p><math extend="$m"/></p>
expect: { shows: x x x }
```

```yaml case
name: with no referent, the bare form and the tag report the same error
doenetML: <p>$nothing</p>
expect:
    shows: ⟦e0104⟧
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
steps:
    - do: load
      doenetML: <p><math extend="$nothing"/></p>
      expect:
          shows: ＿ ⟦e0104⟧
          diagnostics:
              - { level: error, marks: $nothing, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a box in place of the math, not the math as `＿` with its box after it"
        fails:
            - "after step 1 (load): shows"
```

```yaml case
name: a bare reference to an input and a math made from it agree
doenetML: <mathInput name="mi" prefill="x"/><p>$mi <math extend="$mi"/></p>
expect: { shows: "[x] x x" }
steps:
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[y] y y" }
```

```yaml case
name: a bare index that names nothing now is a blank with an info, as the tag is
doenetML: <list name="l">1 2</list><mathInput name="i" prefill="3"/><p>$l[$i]</p>
expect:
    shows: 1, 2 [3] ＿
    diagnostics:
        - { level: info, marks: "$l[$i]", code: doenet-i0054 }
steps:
    - do: typeMath
      name: i
      value: "1"
      expect:
          shows: 1, 2 [1] 1
expectedFailures:
    js:
        ref: "#1499"
        reason: "a bare index past an end that can change has no info"
        fails:
            - 'no info at "$l[$i]"'
```

```yaml case
name: a bare reference to a case is an error, as its extend is
doenetML: <conditionalContent><case name="c" condition="true">a</case></conditionalContent><p>$c</p>
expect:
    shows: a ⟦e0061⟧
    diagnostics:
        - { level: error, marks: $c, code: doenet-e0061 }
```

```yaml case
principle: NAMES-1.2
name: a bare reference to a group, written before the group and the texts it reads, shows its content again, live
doenetML: |
    $g
    <group name="g"><p name="ap">The animal $phrase.</p><group name="h"><p extend="$ap" name="ap2"/></group><group extend="$h" name="h2"/></group>
    <text extend="$phrase1" name="phrase"/>
    <text name="phrase1">is $article $animal</text>
    <text name="article">$article1</text>
    <text extend="$article2" name="article1"/>
    <text name="article2">a</text>
    <textInput name="animal" prefill="fox"/>
expect:
    shows: "The animal is a fox. The animal is a fox. The animal is a fox. The animal is a fox. The animal is a fox. The animal is a fox. is a fox is a fox a a a [fox]"
steps:
    - do: typeText
      name: animal
      value: beetle
      expect:
          shows: "The animal is a beetle. The animal is a beetle. The animal is a beetle. The animal is a beetle. The animal is a beetle. The animal is a beetle. is a beetle is a beetle a a a [beetle]"
```

```yaml case
name: a tabular, a row and a cell shown again by a reference and by an extend
principle: REFERENCES-1.3
doenetML: |
    <tabular name="t"><row name="r"><cell name="c">a</cell><cell>b</cell></row></tabular>
    $t
    <tabular extend="$t"/>
    <tabular>$r<row extend="$r"/></tabular>
    <tabular><row>$c<cell extend="$c"/></row></tabular>
expect: { shows: "ab ab ab abab aa" }
```

```yaml case
name: in a list or an operator, references with nothing between them are one item, and their extends two; in a math the two agree
principle: LISTS-1.6
doenetML: |
    <setup><number name="a">3</number><number name="b">5</number><text name="t">hi</text><text name="u">yo</text></setup>
    <p name="p"><list>$a$b</list>|<list><number extend="$a"/><number extend="$b"/></list></p>
    <p name="q"><sum>$a$b</sum>|<sum><number extend="$a"/><number extend="$b"/></sum></p>
    <p name="r"><list type="text">$t$u</list>|<list type="text"><text extend="$t"/><text extend="$u"/></list></p>
    <p name="s"><math>$a$b</math>|<math><number extend="$a"/><number extend="$b"/></math>|<text>$t$u</text>|<text><text extend="$t"/><text extend="$u"/></text></p>
expect:
    showsOf:
        - { name: p, shows: "15|3, 5" }
        - { name: q, shows: "15|8" }
        - { name: r, shows: "hiyo|hi, yo" }
        - { name: s, shows: "3 5|3 5|hiyo|hiyo" }
expectedFailures:
    js:
        ref: "#5717"
        reason: "each reference is an operand of its own"
        fails:
            - 'after the load: q shows'
    cells:
        ref: "#4885, #5718"
        reason: "each reference is an item of its own"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
```

### REFERENCES-2.1: `$x` and `<T extend="$x"/>` agree on every property

**Rule.** The two forms are built the same way, so they agree on every property and behave the
same in every container: in a `fixed` one, as an operand (`<math>$m+1</math>`), in a `<text>`, and
before and after the source is hidden.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">x</math><p><math>$m+1</math> <math><math extend="$m"/>+1</math></p>` | shows `x x + 1 x + 1` |
| `<number name="n" displayDigits="2">3.14159</number><p>$n <number extend="$n"/></p>` | shows `3.1 3.1 3.1` |

**Exceptions.** Among the items of a list or an operator, a reference joins what it touches and a
tag is an item of its own: LISTS-1.6, REFERENCES-1.2.

**Related.** REFERENCES-1.2, INHERITANCE-2.4.

**Status.** Holds.

**Cases.**

```yaml case
name: as an operand, the two forms agree
doenetML: <math name="m">x</math><p><math>$m+1</math> <math><math extend="$m"/>+1</math></p>
expect: { shows: x x + 1 x + 1 }
```

```yaml case
name: the two forms show the source's display settings alike
doenetML: <number name="n" displayDigits="2">3.14159</number><p>$n <number extend="$n"/></p>
expect: { shows: 3.1 3.1 3.1 }
```

```yaml case
name: an extend of a repeat, and of a paragraph holding it, follow its values
doenetML: |
    <mathInput name="n" prefill="0"/>
    <p name="p1"><repeatForSequence name="r" from="1" length="$n" valueName="v"><math simplify>$v^2</math></repeatForSequence></p>
    <p><repeatForSequence extend="$r" /></p>
    <p extend="$p1" />
expect: { shows: "[0]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] 1, 4, 9 1, 4, 9 1, 4, 9" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1 1 1" }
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
name: a reference to a repeat whose iterations name their own parts, and an extend of a paragraph holding the reference, follow its length
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p><repeatForSequence name="r" from="3" length="$n" valueName="v" indexName="j"><math simplify><number extend="$v" name="b"/> + <number extend="$j" name="i"/> + $a + <math name="q">z</math> + $q + $b + $i</math> and <math>x</math></repeatForSequence></p>
    <math name="a">x</math>
    <p name="p2">$r</p>
    <p extend="$p2"/>
expect: { shows: "[1] x + 2 z + 8 and x x x + 2 z + 8 and x x + 2 z + 8 and x", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] x + 2 z + 8 and x, x + 2 z + 12 and x x x + 2 z + 8 and x, x + 2 z + 12 and x x + 2 z + 8 and x, x + 2 z + 12 and x" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] x + 2 z + 8 and x x x + 2 z + 8 and x x + 2 z + 8 and x" } }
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
name: in a paragraph, fixed or not, the two forms of a reference to each kind of value and to a property agree, before and after the source is hidden
doenetML: |
    <booleanInput name="h"/>
    <setup><math name="m" displayDigits="5" hide="$h">1.23456789</math><number name="n" displayDigits="5">1.23456789</number><text name="t" hide="$h">hi</text><boolean name="b">true</boolean><point name="P">(1,2)</point></setup>
    <p name="a">$m|$n|$t|$b|$m.value|$n.value|$P.x</p>
    <p name="a2"><math extend="$m"/>|<number extend="$n"/>|<text extend="$t"/>|<boolean extend="$b"/>|<math extend="$m.value"/>|<number extend="$n.value"/>|<math extend="$P.x"/></p>
    <p name="f" fixed>$m|$n|$t|$b|$m.value|$n.value|$P.x</p>
    <p name="f2" fixed><math extend="$m"/>|<number extend="$n"/>|<text extend="$t"/>|<boolean extend="$b"/>|<math extend="$m.value"/>|<number extend="$n.value"/>|<math extend="$P.x"/></p>
expect: { showsOf: [{ name: a, shows: "1.2346|1.2346|hi|true|1.2346|1.2346|1" }, { name: a2, shows: "1.2346|1.2346|hi|true|1.2346|1.2346|1" }, { name: f, shows: "1.2346|1.2346|hi|true|1.2346|1.2346|1" }, { name: f2, shows: "1.2346|1.2346|hi|true|1.2346|1.2346|1" }] }
steps:
    - do: setBoolean
      name: h
      value: true
      expect: { showsOf: [{ name: a, shows: "|1.2346||true|1.2346|1.2346|1" }, { name: a2, shows: "|1.2346||true|1.2346|1.2346|1" }, { name: f, shows: "|1.2346||true|1.2346|1.2346|1" }, { name: f2, shows: "|1.2346||true|1.2346|1.2346|1" }] }
```

```yaml case
name: in a text, the two forms of a reference to each kind of value and to a property agree, before and after the source is hidden
doenetML: |
    <booleanInput name="h"/>
    <setup><math name="m" displayDigits="5" hide="$h">1.23456789</math><number name="n" displayDigits="5">1.23456789</number><text name="t" hide="$h">hi</text><boolean name="b">true</boolean><point name="P">(1,2)</point></setup>
    <p name="a"><text>$m!</text>|<text>$n!</text>|<text>$t!</text>|<text>$b!</text>|<text>$P.x!</text></p>
    <p name="a2"><text><math extend="$m"/>!</text>|<text><number extend="$n"/>!</text>|<text><text extend="$t"/>!</text>|<text><boolean extend="$b"/>!</text>|<text><math extend="$P.x"/>!</text></p>
    <p name="v"><text>$m.value!</text>|<text>$n.value!</text></p>
    <p name="v2"><text><math extend="$m.value"/>!</text>|<text><number extend="$n.value"/>!</text></p>
    <p name="k">[$t]</p>
expect: { showsOf: [{ name: k, shows: "[hi]" }, { name: a, shows: "1.2346!|1.2346!|hi!|true!|1!" }, { name: a2, shows: "1.2346!|1.2346!|hi!|true!|1!" }, { name: v, shows: "1.2346!|1.2346!" }, { name: v2, shows: "1.2346!|1.2346!" }] }
steps:
    - do: setBoolean
      name: h
      value: true
      expect: { showsOf: [{ name: k, shows: "[]" }, { name: a, shows: "1.2346!|1.2346!|hi!|true!|1!" }, { name: a2, shows: "1.2346!|1.2346!|hi!|true!|1!" }, { name: v, shows: "1.2346!|1.2346!" }, { name: v2, shows: "1.2346!|1.2346!" }] }
```

```yaml case
name: in a math, the two forms of a reference to each kind of value and to a property agree, before and after the source is hidden
doenetML: |
    <booleanInput name="h"/>
    <setup><math name="m" displayDigits="5" hide="$h">1.23456789</math><number name="n" displayDigits="5">1.23456789</number><text name="t" hide="$h">hi</text><boolean name="b">true</boolean><point name="P">(1,2)</point></setup>
    <p name="a"><math>$m+1</math>|<math>$n+1</math>|<math>$t+1</math>|<math>$m.value+1</math>|<math>$n.value+1</math>|<math>$P.x+1</math></p>
    <p name="a2"><math><math extend="$m"/>+1</math>|<math><number extend="$n"/>+1</math>|<math><text extend="$t"/>+1</math>|<math><math extend="$m.value"/>+1</math>|<math><number extend="$n.value"/>+1</math>|<math><math extend="$P.x"/>+1</math></p>
    <p name="b1"><math>$b+1</math></p>
    <p name="b2"><math><boolean extend="$b"/>+1</math></p>
    <p name="k">[$t]</p>
expect: { showsOf: [{ name: k, shows: "[hi]" }, { name: a, shows: "1.23 + 1|1.23 + 1|h i + 1|1.23 + 1|1.23 + 1|1 + 1" }, { name: a2, shows: "1.23 + 1|1.23 + 1|h i + 1|1.23 + 1|1.23 + 1|1 + 1" }, { name: b1, shows: "＿ + 1 ⟦⟧" }, { name: b2, shows: "＿ + 1 ⟦⟧" }], diagnostics: [{ level: error, marks: "$b" }, { level: error, marks: '<boolean extend="$b"/>' }] }
steps:
    - do: setBoolean
      name: h
      value: true
      expect: { showsOf: [{ name: k, shows: "[]" }, { name: a, shows: "1.23 + 1|1.23 + 1|h i + 1|1.23 + 1|1.23 + 1|1 + 1" }, { name: a2, shows: "1.23 + 1|1.23 + 1|h i + 1|1.23 + 1|1.23 + 1|1 + 1" }, { name: b1, shows: "＿ + 1 ⟦⟧" }, { name: b2, shows: "＿ + 1 ⟦⟧" }], diagnostics: [{ level: error, marks: "$b" }, { level: error, marks: '<boolean extend="$b"/>' }] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: b1 shows'
            - 'after the load: b2 shows'
            - 'no error at "$b"'
            - 'no error at "<boolean extend=\"$b\"/>"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "<boolean extend=\"$b\"/>"'
            - 'after step 1 (setBoolean): b1 shows'
            - 'after step 1 (setBoolean): b2 shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: b1 shows'
            - 'after the load: b2 shows'
            - 'no error at "$b"'
            - 'no error at "<boolean extend=\"$b\"/>"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "<boolean extend=\"$b\"/>"'
            - 'after step 1 (setBoolean): b1 shows'
            - 'after step 1 (setBoolean): b2 shows'
```

```yaml case
name: in an answer with no input, a reference in a condition and the extend written out are the same responses, and one marked as the response is the only one
principle: [ANSWERS-2.1]
doenetML: |
    <mathInput name="mi"/><textInput name="ti"/>
    <answer name="a"><award><when>$mi = x and $ti = hello</when></award></answer>
    <answer name="b"><award><when><math extend="$mi"/> = x and <text extend="$ti"/> = hello</when></award></answer>
    <answer name="c"><award><when><math extend="$mi" isResponse/> = x and $ti = hello</when></award></answer>
    <p name="p">$a.numResponses $a.creditAchieved|$b.numResponses $b.creditAchieved|$c.numResponses $c.creditAchieved</p>
    <p name="q">$a.submittedResponses|$b.submittedResponses|$c.submittedResponses</p>
expect: { showsOf: [{ name: p, shows: "2 0|2 0|1 0" }] }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { showsOf: [{ name: p, shows: "2 0|2 0|1 0" }] }
    - do: typeText
      name: ti
      value: hello
      expect: { showsOf: [{ name: p, shows: "2 0|2 0|1 0" }] }
    - do: submit
      name: a
      expect: { showsOf: [{ name: p, shows: "2 1|2 0|1 0" }] }
    - do: submit
      name: b
      expect: { showsOf: [{ name: p, shows: "2 1|2 1|1 0" }] }
    - do: submit
      name: c
      expect: { showsOf: [{ name: p, shows: "2 1|2 1|1 1" }, { name: q, shows: "x, hello|x, hello|x" }] }
```

### REFERENCES-1.3: a reference that names an input is its value; one to what shows content shows it again

**Rule.** One meaning per place:
1. **A reference that names an input is its value, everywhere:** `$mi`, and a path ending at the
   input (`$g.mi`, `$r[1].mi`). `<mathInput extend="$mi"/>` is the input again, a second box tied
   to the first. The same holds for an `<answer>` with one response (its submitted response,
   ANSWERS-1.2), an `<award>` (whether it was awarded) and a `<choice>` (whether it was submitted).
2. **A bare reference to what shows content shows that content again**, its inputs as inputs
   linked to the originals: `$p`, `$g`, `$r[1]`, `$cc`, whatever the count, a group of one
   included. Adding a second component to a group doesn't flip `$g` from a value to an input.
3. **Where a value is read, a wrapper of one stands for its component and an input for its
   value:** in a value tag's content, a list, a sort, an operator or an attribute, `$g` of a group
   holding one `<mathInput>` is the input's value. A wrapper of several, or a container (`$p`), is
   content there: a type mismatch, an error (VALUES-1.4), except that a `<group>` of several in the
   content of a `<math>`, a `<number>`, an `<integer>`, a `<text>` or a `<boolean>` is read as its
   content, and that a wrapper of several as an item of a list, a sort or a shuffle is decided by the
   exception below. So no linked input lands where a value is read.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi" prefill="x"/><p>$mi</p><p><mathInput extend="$mi"/></p>` | shows `[x] x [x]`. Type `y` in `mi`: `[y] y [y]` |
| `<textInput name="ti" prefill="hi"/><booleanInput name="bi"/><p>$ti $bi</p>` | shows `[hi] [false] hi false` |
| `<group name="g"><mathInput name="mi" prefill="1"/></group><p>$g.mi</p>` | shows `[1] 1` |
| `<group name="g"><mathInput name="mi" prefill="1"/></group><p>$g</p><p><math>$g + 1</math></p>` | shows `[1] [1] 1 + 1`. Type `2` in `mi`: `[2] [2] 2 + 1` |
| `<p name="p">a <mathInput name="mi" prefill="1"/></p>$p` | shows `a [1] a [1]`. Type `2` in `mi`: `a [2] a [2]` |
| `<group name="g"><mathInput name="mi" prefill="7"/></group><p><text>$g</text></p>` | shows `[7] 7` |
| `<answer name="a"><mathInput name="mi"/><award name="aw"><when>$mi = x</when></award></answer><p>$aw</p>` | shows `[answer] false`. Type `x` in `mi`, submit `a`: `[answer] true` |
| `<list name="l"><group><math>1</math><math>x</math></group></list><p><sum>$l</sum></p>` | shows `1 x` and an error box; an error at the `<sum>`, which can't add a group of several (LISTS-2.5) |
| `<group name="g"><math>x</math><math>y</math></group><p><math>2$g^2</math></p>` | shows `x y 2 x y^2` |

**Exceptions.**
- A `<group>` in the content of a `<math>`, a `<number>`, an `<integer>`, a `<text>` or a
  `<boolean>` is read as its content, as if the group weren't there, by a reference, by an extend or
  written there (PLACEMENT-1.1): with `<number>3</number>` and `<number>4</number>` in `n`,
  `<number>2$n</number>` is 24, as `<number>2 3 4</number>` is. It is still a mismatch in an
  attribute that takes one value (`x="$g"`), given to a function (`$$f($g)`, LISTS-1.7), and as an
  item of a list read in a math (`<math>($l)</math>`).
- What a bare `$a` gives for an answer with several responses: ANSWERS-1.2, open (#3192).
- Where an input may be written at all: REFERENCES-1.11.
- A hidden input's value is shown: INHERITANCE-2.4.
- A group of several as an item of a list whose `type` converts its entries, and a group holding a
  list or other collection as an item of a list, a sort or a shuffle: LISTS-2.11 (an error at
  load). Otherwise a group of several in a list, sort or shuffle is one content item, and one a
  tag that compares or combines values can't use, an error at the tag: LISTS-2.5.

**Why.** "A reference to an input is the value the reader entered" is a long-standing author idiom;
`extend` with the input's tag is how to show the input twice.

**Related.** REFERENCES-1.2, REFERENCES-1.11, LISTS-2.4, LISTS-2.5, LISTS-2.11, LISTS-2.9,
LISTS-1.7, VALUES-1.4, ANSWERS-1.2, ANSWERS-2.2, INHERITANCE-2.4.

**Status.** Open: #3192. Known violations: #3311 (both cores: a type mismatch is a warning, with no
error box),
#2727 (a `<label>`, `<title>`, `<shortDescription>`, `<choice>` or `<ref>` shows the linked input
for `$g` where it should read its value; a wrapper of one isn't typed at load as its input's value;
a wrapper of several is read, not a mismatch, in an attribute that takes one value, and also as an
item of a list that is read for its value (`<math>($l)</math>`, `<point xs="$l"/>`; in a `<sum>`,
#4190); what a wrapper holds is counted as the document runs; a wrapper of one input in a `<sort>`
is sorted as a linked input), #5338 (both cores: a label holding a reference to a group of one input
shows the input), #5342 (the cells core: a number made from a group of one text or text input is a
wrong number), #5350 (the cells core: a group holding a conditional gives no value in a text, one
with a `<setup>` gives none or shows the setup's content too, and an extend of a group of one input
is the input in a list), #5377 (the JavaScript core: a text reading a group of several leaves out an
input in it), #5547 (the cells core: an index into a collect of paragraphs or divs is refused),
#5217 (the cells core: an input with a conditional written in it doesn't follow it),
#5646 (the cells core: a number made from a reference to a group of a written number is a blank).

**Cases.**

```yaml case
name: a reference to an input is its value; an extend with its tag is the input again
doenetML: <mathInput name="mi" prefill="x"/><p>$mi</p><p><mathInput extend="$mi"/></p>
expect: { shows: "[x] x [x]" }
steps:
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[y] y [y]" }
```

```yaml case
name: an index into a collect of paragraphs or divs shows the one gathered
doenetML: <section name="w"><title>W</title><p>a</p><div>d</div></section><setup><collect name="c" from="$w" componentType="p"/><collect name="d" from="$w" componentType="div"/></setup><div name="i">$c[1]</div><div name="j">$d[1]</div>
expect: { showsOf: [{ name: i, shows: a }, { name: j, shows: d }] }
expectedFailures:
    cells:
        ref: "#5547"
        reason: "an index into a collect of paragraphs or divs is refused"
        fails:
            - 'after the load: i shows'
            - 'after the load: j shows'
            - 'unexpected error cells-uncopyable-type at "$c[1]"'
            - 'unexpected error cells-uncopyable-type at "$d[1]"'
```

```yaml case
name: a text input and a boolean input are their values
doenetML: <textInput name="ti" prefill="hi"/><booleanInput name="bi"/><p>$ti $bi</p>
expect: { shows: "[hi] [false] hi false" }
```

```yaml case
name: a path ending at an input is its value
doenetML: <group name="g"><mathInput name="mi" prefill="1"/></group><p>$g.mi</p>
expect: { shows: "[1] 1" }
```

```yaml case
name: a bare group shows its input again, linked; where a value is read it is the value
doenetML: <group name="g"><mathInput name="mi" prefill="1"/></group><p>$g</p><p><math>$g + 1</math></p>
expect: { shows: "[1] [1] 1 + 1" }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[2] [2] 2 + 1" }
```

```yaml case
name: a bare reference to a paragraph shows its input again, linked
doenetML: <p name="p">a <mathInput name="mi" prefill="1"/></p>$p
expect: { shows: "a [1] a [1]" }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "a [2] a [2]" }
```

```yaml case
name: a group of one input in a text is the input's value
doenetML: <group name="g"><mathInput name="mi" prefill="7"/></group><p><text>$g</text></p>
expect: { shows: "[7] 7" }
```

```yaml case
name: a reference to an award is whether it was awarded
doenetML: <answer name="a"><mathInput name="mi"/><award name="aw"><when>$mi = x</when></award></answer><p>$aw</p>
expect: { shows: "[answer] false" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: {}
    - do: submit
      name: a
      expect: { shows: "[answer] true" }
```

```yaml case
name: a wrapper of one input, as an item of a list, is the input's value
doenetML: <group name="g"><mathInput name="mi" prefill="2"/></group><list>$g 1</list>
expect: { shows: "[2] 2, 1" }
```

```yaml case
name: a wrapper of one input, as an item of a sort, is the input's value
doenetML: <group name="g"><mathInput name="mi" prefill="2"/></group><sort>$g 1</sort>
expect: { shows: "[2] 1, 2" }
expectedFailures:
    js:
        ref: "#2727"
        reason: "the input is sorted as a linked input, shown as an input: `[2]1, [2]`"
        fails:
            - "after the load: shows"
```

```yaml case
principle: LISTS-2.5
name: a list holding a group of several, in a sum, is an error at the sum
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><p><sum>$l</sum></p>
expect:
    shows: 1 x ⟦⟧
    diagnostics:
        - { level: error, marks: <sum>$l</sum> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the group's maths are added: 1 + x, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sum>$l</sum>"'
```

```yaml case
name: a list holding a group of several, in brackets in a math, is a type mismatch
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><p><math>($l)</math></p>
expect:
    shows: "1 x ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $l }
expectedFailures:
    js:
        ref: "#3311, #2727"
        reason: "no error, and no error box; the group's maths are read: 1 x, with no warning"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
```

```yaml case
name: a list holding a group of several, in a point's xs, is a type mismatch
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><p><point xs="$l"/></p>
expect:
    shows: "1 x (0, 0) ⟦⟧"
    diagnostics:
        - { level: error, marks: $l }
expectedFailures:
    js:
        ref: "#3311, #2727"
        reason: "no error, and no error box; the group's maths are read: (1, x), with no warning"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
```

```yaml case
name: a group of several in a number or an integer is read as its content, by a reference, by an extend and written there
principle: PLACEMENT-1.1
doenetML: |
    <setup><group name="n"><number>3</number><number>4</number></group><group name="s"><number>3</number> + <number>4</number></group></setup>
    <p><number>$n</number>|<number>2$s</number>|<number>$n+1</number>|<integer>$n+0.6</integer></p><p><number><group extend="$n"/></number>|<number>2<group extend="$n"/></number>|<integer><group extend="$n"/></integer></p>
    <p><number>2<group><number>3</number><number>4</number></group></number>|<integer><group><number>3</number><number>4</number></group></integer></p>
expect: { shows: "12|10|13|13 12|24|12 24|12" }
```

```yaml case
name: a group of several in a text or a boolean is read as its content, by a reference, by an extend and written there
principle: PLACEMENT-1.1
doenetML: |
    <setup><group name="n"><number>3</number><number>4</number></group><group name="t"><text>ab</text> <text>cd</text></group><group name="g"><math>x</math><math>y</math></group><group name="b"><boolean>true</boolean> and <boolean>false</boolean></group></setup>
    <p><text>a $t b</text>|<text>$g</text>|<text>a <group extend="$t"/> b</text>|<text>a <group><text>ab</text> <text>cd</text></group> b</text></p>
    <p><boolean>$n = 12</boolean>|<boolean>$g = xy</boolean>|<boolean>$b</boolean>|<boolean>not ($b)</boolean>|<boolean><group extend="$n"/> = 12</boolean>|<boolean><group><number>3</number><number>4</number></group> = 12</boolean></p>
expect: { shows: "a ab cd b|xy|a ab cd b|a ab cd b true|true|false|true|true|true" }
```

```yaml case
name: a group of several in a one-value attribute is a type mismatch
principle: VALUES-1.4
doenetML: |
    <setup><group name="n"><number>3</number><number>4</number></group><group name="g"><math>x</math><math>y</math></group></setup>
    <graph><point name="P" x="$g" y="1"/></graph><mathInput prefill="$g"/><p name="p">$P|<number displayDigits="$n">1.23456789</number></p>
expect:
    showsOf: [{ name: p, shows: "(0, 1)|1.23 ⟦⟧" }]
    diagnostics:
        - { level: error, marks: $g }
        - { level: error, marks: $g }
        - { level: error, marks: $n }
expectedFailures:
    js:
        ref: "#3311, #2727"
        reason: "no error, and no error box; the group is read as its content, with no warning"
        fails:
            - 'after the load: p shows'
            - 'no error at "$g"'
            - 'no error at "$n"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$g"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$g"'
            - 'unexpected warning doenet-w0203 at "$n"'
```

```yaml case
name: a group of one math, or a conditionalContent showing one, is its value in a number and a math, and a group of a line and a math is shown by reference
doenetML: |
    <setup><group name="g"><math>2</math></group><conditionalContent name="cc"><case condition="true"><math>3</math></case></conditionalContent><group name="g2"><point>(1,2)</point><math>1</math></group></setup>
    <p><number>$g</number>|<math>$g+1</math>|<number>$cc</number></p><p>$g2</p>
expect: { shows: "2|2 + 1|3 (1, 2)1" }
```

```yaml case
name: extends of a group and of the paragraph around it, and extends of those, follow a sequence in the group whose length is an input
doenetML: |
    <p name="p1"><group name="g"><sequence type="letters" from="a" length="$n"/></group></p><mathInput name="n" prefill="0"/>
    <p name="p2"><group name="g2" extend="$g"/></p>
    <p name="p3" extend="$p1"/>
    <p name="p4"><group extend="$g2"/></p>
    <p name="p5" extend="$p3"/>
expect: { showsOf: [{ name: p1, shows: "" }, { name: p2, shows: "" }, { name: p3, shows: "" }, { name: p4, shows: "" }, { name: p5, shows: "" }], diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p1, shows: "a, b" }, { name: p2, shows: "a, b" }, { name: p3, shows: "a, b" }, { name: p4, shows: "a, b" }, { name: p5, shows: "a, b" }] } }
    - { do: typeMath, name: n, value: "5", expect: { showsOf: [{ name: p1, shows: "a, b, c, d, e" }, { name: p2, shows: "a, b, c, d, e" }, { name: p3, shows: "a, b, c, d, e" }, { name: p4, shows: "a, b, c, d, e" }, { name: p5, shows: "a, b, c, d, e" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p1, shows: "a" }, { name: p2, shows: "a" }, { name: p3, shows: "a" }, { name: p4, shows: "a" }, { name: p5, shows: "a" }] } }
    - { do: typeMath, name: n, value: "6", expect: { showsOf: [{ name: p1, shows: "a, b, c, d, e, f" }, { name: p2, shows: "a, b, c, d, e, f" }, { name: p3, shows: "a, b, c, d, e, f" }, { name: p4, shows: "a, b, c, d, e, f" }, { name: p5, shows: "a, b, c, d, e, f" }] } }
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
name: a reference to a math input is its value, as a math made from it is, and a math input made from it is an input
doenetML: <mathInput name="mi" prefill="x+x"/><p name="p">$mi|<math extend="$mi"/>|<math extend="$mi" simplify/>|<mathInput extend="$mi"/></p>
expect: { showsOf: [{ name: p, shows: "x + x|x + x|2 x|[x + x]" }] }
```

```yaml case
name: a reference to a collect or a group of inputs, to a repeat, or to its iteration is inputs; one to an input named in an iteration is its value
doenetML: |
    <group name="g"><mathInput prefill="x"/><mathInput prefill="y"/></group>
    <p><collect componentType="mathInput" from="$g" name="col"/></p><p name="a">$col</p><p name="b">$g</p>
    <repeat name="r" for="x y" valueName="v"><mathInput name="mi" prefill="$v"/></repeat>
    <p name="c">$r</p><p name="d">$r[1]$r[2]</p><p name="e">$r[1].mi$r[2].mi</p>
expect: { showsOf: [{ name: a, shows: "[x], [y]" }, { name: b, shows: "[x][y]" }, { name: c, shows: "[x], [y]" }, { name: d, shows: "[x][y]" }, { name: e, shows: "xy" }] }
```

```yaml case
name: a reference to a repeat whose middle iteration holds a repeat shows every point in order, with commas, as that one grows, empties and shrinks
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><repeat name="g" for="0 1 9" valueName="k"><conditionalContent><case condition="$k=1"><repeatForSequence length="$n" valueName="v"><point>($v,1)</point></repeatForSequence></case><else><point>($k,$k)</point></else></conditionalContent></repeat></setup>
    <p name="p">$g</p>
expect: { showsOf: [{ name: p, shows: "(0,0), (1,1), (9,9)" }], diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "(0,0), (1,1), (2,1), (3,1), (9,9)" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "(0,0), (9,9)" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "(0,0), (1,1), (2,1), (9,9)" }] } }
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "(0,0), (1,1), (2,1), (3,1), (4,1), (9,9)" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "(0,0), (1,1), (9,9)" }] } }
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
name: a reference to each kind of value, an input's among them, shows its value in a paragraph, a label, a cell, a section and the document, and follows it and its digits
principle: VALUES-1.1
doenetML: |
    <setup><number name="n" displayDigits="$dd">3.14159</number><math name="m">x+1</math><text name="t">hi</text><boolean name="b">true</boolean></setup>
    <p name="in"><mathInput name="mi" prefill="y"/><mathInput name="dd" prefill="3"/><booleanInput name="bi"/><booleanInput name="bl"><label>Check $n</label></booleanInput></p>
    <p name="p">A $n B $m C $t D $b E $mi F $n.value G $bi</p>
    <tabular><row><cell name="c">$m $mi</cell></row></tabular>
    <section name="s">$t $mi</section>
    $mi $b
expect:
    shows: "[y] [3] [false] [false] A 3.14 B x + 1 C hi D true E y F 3.14 G false x + 1 y hi y y true"
    references: [{ ref: $bl.label, value: "Check 3.14" }]
    diagnostics:
        - { level: info, marks: 'displayDigits="$dd"' }
steps:
    - { do: typeMath, name: mi, value: "z", expect: { shows: "[z] [3] [false] [false] A 3.14 B x + 1 C hi D true E z F 3.14 G false x + 1 z hi z z true" } }
    - { do: typeMath, name: dd, value: "5", expect: { shows: "[z] [5] [false] [false] A 3.1416 B x + 1 C hi D true E z F 3.1416 G false x + 1 z hi z z true", references: [{ ref: $bl.label, value: "Check 3.1416" }] } }
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[z] [5] [true] [false] A 3.1416 B x + 1 C hi D true E z F 3.1416 G true x + 1 z hi z z true" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "displayDigits=\"$dd\""'
    cells:
        ref: "#3494"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$dd\""'
```

```yaml case
name: a reference to or an extend of what holds an input is the input's value in a sum, a tally, a math, a text, a label and a list, and follows it
doenetML: |
    <setup><group name="g"><mathInput name="mi" prefill="7"/></group><repeat name="r" for="1 2" valueName="v"><mathInput prefill="$v"/></repeat></setup>
    <p name="p1"><sum>$g</sum> <sum><group extend="$g"/></sum> <sum>$r</sum></p><p name="p2"><tally>$g</tally> <tally><group extend="$g"/></tally> <tally>$r</tally></p><p name="p3"><math>$g</math> <math><group extend="$g"/></math> <math>($r)</math></p><p name="p4"><text>$g</text> <text><group extend="$g"/></text> <text>$r</text></p><graph><point name="P"><label>$g</label></point><point name="Q"><label><group extend="$g"/></label></point><point name="R"><label>$r</label></point></graph><p name="p5">$P.label $Q.label $R.label</p><p name="p6"><list>$g</list> <list><group extend="$g"/></list> <list>$r</list></p>
expect:
    showsOf: [{ name: p1, shows: "7 7 3" }, { name: p2, shows: "1 1 1, 1" }, { name: p3, shows: "7 7 (1, 2)" }, { name: p4, shows: "7 7 1, 2" }, { name: p5, shows: "7 7 1, 2" }, { name: p6, shows: "7 7 1, 2" }]
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p1, shows: "5 5 3" }, { name: p2, shows: "1 1 1, 1" }, { name: p3, shows: "5 5 (1, 2)" }, { name: p4, shows: "5 5 1, 2" }, { name: p5, shows: "5 5 1, 2" }, { name: p6, shows: "5 5 1, 2" }] } }
expectedFailures:
    js:
        ref: "#5338"
        reason: "the label holds the input, not its value"
        fails:
            - 'after the load: p5 shows'
            - 'after step 1 (typeMath): p5 shows'
    cells:
        ref: "#5338, #5350"
        reason: "the label and the list hold the input, not its value"
        fails:
            - 'after the load: p5 shows'
            - 'after step 1 (typeMath): p5 shows'
            - 'after the load: p6 shows'
            - 'after step 1 (typeMath): p6 shows'
```

```yaml case
name: a group of one math input, slider, text input or boolean input is its value in a text, a number and a math, as a reference to the input is, and a paragraph shows the input, linked
doenetML: |
    <setup><group name="gmi"><mathInput name="mi" prefill="7"/></group><group name="gsl"><slider name="sl" from="1" to="5" initialValue="3"/></group><group name="gti"><textInput name="ti" prefill="2"/></group><group name="gbi"><booleanInput name="bi" prefill="true"/></group></setup>
    <p name="p"><text>$mi</text> <text>$gmi</text> <text><group extend="$gmi"/></text>|<text>$gsl</text> <number>$gsl</number> <math>$gsl</math>|<text>$gti</text> <number>$gti</number> <math>$gti</math>|<text>$gbi</text> <text><group extend="$gbi"/></text></p><p name="shown">$gmi</p>
expect:
    showsOf: [{ name: p, shows: "7 7 7|3 3 3|2 2 2|true true" }, { name: shown, shows: "[7]" }]
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "5 5 5|3 3 3|2 2 2|true true" }, { name: shown, shows: "[5]" }] } }
    - { do: typeText, name: ti, value: "4", expect: { showsOf: [{ name: p, shows: "5 5 5|3 3 3|4 4 4|true true" }, { name: shown, shows: "[5]" }] } }
expectedFailures:
    cells:
        ref: "#5342"
        reason: "a number made from the text input's group is a wrong number"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeText): p shows'
```

```yaml case
name: an iteration, a case, a path into one or into a section, holding one input, is its value in every tag that reads a value
doenetML: |
    <setup><repeat name="r" for="1 7" valueName="v"><mathInput name="mi" prefill="$v"/></repeat><conditionalContent name="cc" condition="true"><mathInput prefill="7"/></conditionalContent><section name="s"><mathInput name="ms" prefill="7"/></section><group name="gb"><booleanInput name="bi" prefill="true"/></group><group name="g4"><group><mathInput prefill="7"/></group></group></setup>
    <p name="p1"><text>$r[2]</text> <text>$cc</text> <text>$r[2].mi</text> <text>$s.ms</text> <text>$g4</text></p><p name="p2"><math>$r[2]</math> <math>$cc</math> <math>$r[2].mi</math> <math>$s.ms</math> <math>$g4</math></p><p name="p3"><number>$r[2]</number> <number>$cc</number> <number>$r[2].mi</number> <number>$s.ms</number> <number>$g4</number></p><p name="p4"><sum>$r[2]</sum> <sum>$cc</sum> <list>$r[2]</list> <list>$cc</list></p><p name="p5"><boolean>$gb</boolean> <boolean>$gb.bi</boolean> <boolean>$r[2] = 7</boolean></p>
expect:
    showsOf: [{ name: p1, shows: "7 7 7 7 7" }, { name: p2, shows: "7 7 7 7 7" }, { name: p3, shows: "7 7 7 7 7" }, { name: p4, shows: "7 7 7 7" }, { name: p5, shows: "true true true" }]
```

```yaml case
name: a paragraph holding an input is an error at the reference, with a blank there, in a text, a math and a number
principle: VALUES-1.4
doenetML: |
    <p name="pp"><mathInput prefill="7"/></p><p name="q"><text>$pp</text>|<math>$pp</math>|<number>$pp</number></p>
expect:
    showsOf: [{ name: q, shows: "＿ ⟦⟧|＿ ⟦⟧|＿ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: '$pp' }
        - { level: error, marks: '$pp' }
        - { level: error, marks: '$pp' }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning at the whole tag, with no error box; the text shows nothing, and the number shows NaN"
        fails:
            - 'after the load: q shows'
            - 'no error at "$pp"'
            - 'unexpected warning doenet-w0107 at "<text>$pp</text>"'
            - 'unexpected warning doenet-w0107 at "<math>$pp</math>"'
            - 'unexpected warning doenet-w0107 at "<number>$pp</number>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: q shows'
            - 'no error at "$pp"'
            - 'unexpected warning doenet-w0203 at "$pp"'
```

```yaml case
name: a wrapper is its one input's value while it holds only that, as a condition or a count changes what it holds
principle: LISTS-2.4
doenetML: |
    <booleanInput name="b"/><booleanInput name="c" prefill="true"/><mathInput name="n" prefill="1"/><setup><group name="g"><mathInput prefill="7"/><conditionalContent condition="$b"><math>2</math></conditionalContent></group><group name="h"><conditionalContent condition="$c"><mathInput prefill="8"/></conditionalContent></group><repeatForSequence name="r" from="1" to="$n" valueName="v"><mathInput prefill="$v"/></repeatForSequence></setup><p name="p">[<text>$g</text>] [<text>$h</text>]</p><p name="q">[<text>$r</text>]</p>
expect:
    showsOf: [{ name: p, shows: "[7] [8]" }, { name: q, shows: "[1]" }]
    diagnostics:
        - { level: info, marks: 'to="$n"' }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: q, shows: "[1, 2]" }] } }
    - { do: setBoolean, name: c, value: false, expect: { showsOf: [{ name: p, shows: "[7] []" }, { name: q, shows: "[1, 2]" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: q, shows: "[1]" }] } }
    - { do: setBoolean, name: c, value: true, expect: { showsOf: [{ name: p, shows: "[7] [8]" }, { name: q, shows: "[1]" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "[1]" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "[7] [8]" }, { name: q, shows: "[1]" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798, #5350"
        reason: "no info at load where a reader could cause it, and a conditional's input isn't read through a group, with a warning"
        fails:
            - 'after the load: p shows'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 4 (setBoolean): p shows'
            - 'after step 6 (setBoolean): p shows'
            - 'no info at "to=\"$n\""'
            - 'unexpected warning doenet-w0203 at "$g"'
            - 'unexpected warning doenet-w0203 at "$h"'
```

```yaml case
name: a group of several, one an input, is read in a text and a math as its content, the input as its value
principle: LISTS-2.4
doenetML: |
    <booleanInput name="b"/><setup><group name="g"><mathInput name="mi" prefill="7"/> <math>2</math></group><group name="g3"><group><mathInput prefill="7"/></group> <math>2</math></group><group name="h"><mathInput prefill="8"/> <conditionalContent condition="$b"><math>3</math></conditionalContent></group></setup><p name="p"><text>$g</text>|<math>$g</math>|<text>$g3</text></p><p name="q"><text>$h</text></p>
expect: { showsOf: [{ name: p, shows: "7 2|7 2|7 2" }, { name: q, shows: "8" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "8 3" }] } }
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "5 2|5 2|7 2" }] } }
expectedFailures:
    js:
        ref: "#5377"
        reason: "the text leaves the input out, with a warning, and an entry in the input is refused"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (setBoolean): q shows'
            - 'unexpected warning doenet-w0107 at "<text>$g</text>"'
            - 'unexpected warning doenet-w0107 at "<text>$g3</text>"'
            - 'after step 2 (typeMath): Error: The core refused the action "updateRawValue": Cannot read properties of undefined (reading ''replace'')'
    cells:
        ref: "#5350"
        reason: "a conditional's math isn't read through a group, with a warning"
        fails:
            - 'after the load: q shows'
            - 'after step 1 (setBoolean): q shows'
            - 'unexpected warning doenet-w0203 at "$h"'
```

```yaml case
name: an input with a conditional written in it is bound to what the conditional shows
principle: CHOICES-1.8
doenetML: |
    <number name="r">6</number><text name="w">hey</text><boolean name="y">true</boolean>
    <booleanInput name="b"/>
    <p name="p"><mathInput name="m" disabled><conditionalContent condition="$b">$r</conditionalContent></mathInput> $m</p>
    <p name="q"><textInput name="t" disabled><conditionalContent condition="$b">$w</conditionalContent></textInput> $t</p>
    <p name="s"><mathInput name="k" disabled><conditionalContent condition="$b">7</conditionalContent></mathInput> $k</p>
    <p name="u"><booleanInput name="z" disabled><conditionalContent condition="$b">$y</conditionalContent></booleanInput> $z</p>
expect:
    showsOf: [{ name: p, shows: "[] ＿" }, { name: q, shows: "[]" }, { name: s, shows: "[] ＿" }, { name: u, shows: "[false] false" }]
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: "[6] 6" }, { name: q, shows: "[hey] hey" }, { name: s, shows: "[7] 7" }, { name: u, shows: "[true] true" }]
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf: [{ name: p, shows: "[] ＿" }, { name: q, shows: "[]" }, { name: s, shows: "[] ＿" }, { name: u, shows: "[false] false" }]
expectedFailures:
    cells:
        ref: "#5217"
        reason: "the input doesn't follow the condition, and bare text in the conditional is refused"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: s shows"
            - "after the load: u shows"
            - 'unexpected error cells-no-default-prop at "<mathInput name=\"k\" disabled>'
            - "after step 1 (setBoolean): s shows"
            - "after step 2 (setBoolean): p shows"
            - "after step 2 (setBoolean): q shows"
            - "after step 2 (setBoolean): s shows"
            - "after step 2 (setBoolean): u shows"
```

```yaml case
name: a reference to a group of a written number is the number in a number
doenetML: |
    <group name="h">20</group>
    <p name="p"><number>$h</number> <math>$h + 1</math></p>
expect:
    showsOf: [{ name: p, shows: "20 20 + 1" }]
expectedFailures:
    cells:
        ref: "#5646"
        reason: "the number is a blank, with a warning"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning doenet-w0203 at "$h"'
```

```yaml case
name: a reference to a value is drawn as its type is, a number, a text and a boolean as text and a math typeset, and follows it
doenetML: |
    <mathInput name="dd" prefill="3"/><mathInput name="mi" prefill="y"/><booleanInput name="bi"/><number name="n" displayDigits="$dd">5.4321</number><math name="m">x+1</math><text name="t">hi</text><boolean name="b">true</boolean>
    <p name="p">$n $m $t $b $mi $bi $n.value</p><section name="s">$t $m</section><tabular><row><cell name="c">$m</cell><cell name="d">$n</cell></row></tabular>
expect:
    diagnostics: [{ level: info, marks: 'displayDigits="$dd"' }]
    showsOf: [{ name: p, shows: 5.43 x + 1 hi true y false 5.43 }]
    renders: { p: { values: [text, inline, text, text, inline, text, text] }, s: { values: [text, inline] }, c: { values: [inline] }, d: { values: [text] } }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect:
          showsOf: [{ name: p, shows: 5.43 x + 1 hi true 3 false 5.43 }]
          renders: { p: { values: [text, inline, text, text, inline, text, text] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$dd\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$dd\""'
```

### REFERENCES-1.11: an input you write is shown where you write it

**Rule.** An input written as a tag is an input, shown where it is written, never a value. So it may
be written only where its parent, and every tag around that up to a `<setup>`, shows its children:
a container (`<p>`, a section, a `<graph>`, an `<answer>`, a `<caption>`, a `<description>`, …), or
what shows what it holds (a `<group>`, a case, an option, what is written inside a repeat, a
`<shuffle>` or a `<list>` of content). Anywhere else it is an error at load at the input, which
suggests writing the input outside with a name and `$name` where its value is wanted:
- in a tag that reads its children rather than showing them: a value tag (`<math>`, `<boolean>`,
  …), an operator, a `<when>`, a list of values, `<sort>`, `<collect>`, a list operator (`<tally>`,
  `<sortIndices>`, …), a graphical object, or an input that reads its children as its value
  (`<mathInput>`, `<textInput>`, `<matrixInput>`), its own label and descriptions aside;
- in a `<label>`, `<title>` or `<shortDescription>`, which name something in a few words, and in a
  `<ref>`, whose children are the text of one link; a reference there is the input's value;
- in a `<choice>` of an inline `<choiceInput>` or `<answer>`, a dropdown. A choice input that is not
  inline shows its choices' content and may hold an input. `inline` is written literally, decided at
  load: `inline="$b"` is an error at the attribute.

Under a tag that shows its items, only an input written as an item, or as a wrapper's one component,
is the error, since it would stand for a value; a wrapper of several is content and is shown. A
`<setup>` shows nothing: an input there is shown wherever `<mathInput extend="$mi"/>` is written,
and `$mi` is its value. A `<callAction>`'s children are what it adds, and may be any tag. A `copy`
pastes an input (COPIES-1.1): it is a new input where the copy is written, under the same rule.

**Examples.**
| Written | Result |
|---|---|
| `<math><mathInput/></math><p>a</p>` | shows an error box, then `a`; an error at `<mathInput/>` (today `e0100`) |
| `<tally><group><mathInput/> <math>4</math></group></tally>` | shows `1`, then an error box; an error at `<mathInput/>` |
| `<shuffle><group><mathInput/> text</group></shuffle>` | shows `[] text` |
| `<list type="math"><mathInput/> 3</list>` | shows `＿, 3`, then an error box; an error at `<mathInput/>` |
| `<choiceInput inline><choice><textInput prefill="alpha"/></choice><choice>dog</choice></choiceInput>` | an error at `<textInput prefill="alpha"/>` |
| `<boolean name="b">true</boolean><choiceInput inline="$b"><choice>a</choice><choice>b</choice></choiceInput>` | an error at `inline="$b"` (today `e0090`) |
| `<mathInput name="mi" prefill="1"/><ref to="$mi">go to $mi</ref>` | shows `[1] go to 1` |
| `<setup><mathInput name="mi" prefill="2"/></setup><p>$mi</p><p><mathInput extend="$mi"/><mathInput extend="$mi"/></p>` | shows `2 [2] [2]`. Type `3` in `mi`: `3 [3] [3]` |
| `<mathInput name="mi" prefill="1"/><math><mathInput copy="$mi"/></math><p>a</p>` | shows `[1]`, an error box, then `a`; an error at `<mathInput copy="$mi"/>` |

**Why.** An input written inside something that only reads a value would be a box nobody sees, or
an input read as a number; the error says where it belongs.

**Related.** REFERENCES-1.3, LISTS-2.5, COPIES-1.1, DIAGNOSTICS-1.1, TYPES-2.5.

**Status.** Known violations: #2857 (the JavaScript core: an input written as an item of a list
shows its error box in the item's place, not `＿` with the box after the list), #5340 (the cells
core: an input written in a link, a label, a choice, an award or a wrapper has no error, or another
one).

**Cases.**

```yaml case
principle: LISTS-2.8
name: an input in a list of maths is an error, as in any list of values
doenetML: <list type="math"><mathInput/> 3</list>
expect:
    shows: ＿, 3 ⟦e0100⟧
    diagnostics:
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "the error box takes the input's place, among the items, with no `＿` and no comma: `⟦e0100⟧3`"
        fails:
            - "after the load: shows"
```

```yaml case
name: an input in a value tag is an error at the input
doenetML: <math><mathInput/></math><p>a</p>
expect:
    shows: ⟦e0100⟧ a
    diagnostics:
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
```

```yaml case
name: an input under a tag that reads its children is an error at any depth
doenetML: <tally><group><mathInput/> <math>4</math></group></tally>
expect:
    shows: 1 ⟦e0100⟧
    diagnostics:
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "the box is drawn before the tally's entries"
        fails:
            - "after the load: shows"
```

```yaml case
name: an input written in a math input's content is an error at the input
doenetML: <mathInput name="mi"><mathInput/></mathInput><p>c</p>
expect:
    shows: ⟦e0100⟧ c
    diagnostics:
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
```

```yaml case
name: a wrapper of several under a tag that shows its items is content, inputs and all
doenetML: <shuffle><group><mathInput/> text</group></shuffle>
expect: { shows: "[] text" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <shuffle> of a <group> is refused"
        fails:
            - "after the load: shows"
```

```yaml case
name: an input in a choice of an inline choice input is an error
doenetML: <choiceInput inline><choice><textInput prefill="alpha"/></choice><choice>dog</choice></choiceInput>
expect:
    diagnostics:
        - { level: error, marks: <textInput prefill="alpha"/>, code: doenet-e0100 }
```

```yaml case
name: inline is written literally
doenetML: <boolean name="b">true</boolean><choiceInput inline="$b"><choice>a</choice><choice>b</choice></choiceInput>
expect:
    diagnostics:
        - { level: error, marks: inline="$b", code: doenet-e0090 }
```

```yaml case
name: a reference in a ref is the input's value
doenetML: <mathInput name="mi" prefill="1"/><ref to="$mi">go to $mi</ref>
expect: { shows: "[1] go to 1" }
```

```yaml case
name: an input in a setup is shown wherever it is extended, all tied to one input
doenetML: <setup><mathInput name="mi" prefill="2"/></setup><p>$mi</p><p><mathInput extend="$mi"/><mathInput extend="$mi"/></p>
expect: { shows: "2 [2] [2]" }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "3 [3] [3]" }
```

```yaml case
name: a copy pastes an input, under the same rule
doenetML: <mathInput name="mi" prefill="1"/><math><mathInput copy="$mi"/></math><p>a</p>
expect:
    shows: "[1] ⟦e0100⟧ a"
    diagnostics:
        - { level: error, marks: <mathInput copy="$mi"/>, code: doenet-e0100 }
```

```yaml case
name: an input that is the one component of a group, a repeat's iteration, a case or a nested list in a list is an error at the input; a group of several is content
principle: LISTS-2.5
doenetML: |
    <p name="p1"><list><group><mathInput/></group> 3</list></p>
    <p name="p2"><list><repeat for="1 2" valueName="v"><mathInput/></repeat></list></p>
    <p name="p3"><list><conditionalContent><case condition="true"><textInput/></case></conditionalContent> <text>a</text></list></p>
    <p name="p4"><list><list><slider/></list> <text>a</text></list></p>
    <p name="p5"><list><group><textInput/><text>b</text></group> <group><math>1</math><text>a</text></group></list></p>
expect:
    showsOf:
        - { name: p1, shows: "＿, 3 ⟦e0100⟧" }
        - { name: p2, shows: "＿, ＿ ⟦e0100⟧" }
        - { name: p3, shows: "＿, a ⟦e0100⟧" }
        - { name: p4, shows: "＿, a ⟦e0100⟧" }
        - { name: p5, shows: "[]b, 1a" }
    diagnostics:
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
        - { level: error, marks: <textInput/>, code: doenet-e0100 }
        - { level: error, marks: <slider/>, code: doenet-e0100 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "the error box takes the item's place, with no `＿`"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - "after the load: p3 shows"
            - "after the load: p4 shows"
            - "after the load: p5 shows"
```

```yaml case
name: an input written in a list operator, a collect, a row or column of a matrix, or a value, operator or graphical object is one error at the input, and the rest is shown
doenetML: |
    <p><sortIndices><mathInput/> 3 1</sortIndices><tally><textInput/> a</tally><argMin><slider/> 3 1</argMin><argMax><mathInput/> 3 1</argMax><indexOf target="3"><mathInput/> 3 1</indexOf><searchSorted target="3"><mathInput/> 3 5</searchSorted><binCounts bins="0 5 10"><mathInput/> 3 6</binCounts><collect componentType="math"><mathInput/></collect></p>
    <p><matrix><row><mathInput/> 2</row><row>3 4</row></matrix><matrix><column><mathInput/> 2</column><column>3 4</column></matrix><matrix><row><cell><mathInput/></cell> 2</row></matrix><matrix><repeat for="1" valueName="v"><row><mathInput/> $v</row></repeat></matrix></p>
    <p><text><textInput/></text><boolean><booleanInput/></boolean><number><slider/></number><sum><mathInput/></sum><function><mathInput/></function><math>1 + <math><mathInput/></math></math><tally><math><mathInput/></math> 3</tally></p>
    <graph name="g"><point><mathInput/></point><point name="P">(1,2)</point></graph><solution><math>1 + <mathInput/></math></solution><setup><when><textInput prefill="w"/></when></setup><p name="after">$P</p>
expect:
    showsOf: [{ name: after, shows: "(1, 2)" }]
    renders: { P: { coords: [1, 2] } }
    diagnostics:
        - { level: error, marks: '<mathInput/>', quotes: ["`<sortIndices>`"] }
        - { level: error, marks: '<textInput/>', quotes: ["`<tally>`"] }
        - { level: error, marks: '<slider/>', quotes: ["`<argMin>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<argMax>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<indexOf>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<searchSorted>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<binCounts>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<collect>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<row>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<column>`"] }
        - { level: error, marks: '<mathInput/>' }
        - { level: error, marks: '<mathInput/>', quotes: ["`<row>`"] }
        - { level: error, marks: '<textInput/>', quotes: ["`<text>`"] }
        - { level: error, marks: '<booleanInput/>', quotes: ["`<boolean>`"] }
        - { level: error, marks: '<slider/>', quotes: ["`<number>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<sum>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<function>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<point>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<textInput prefill="w"/>', quotes: ["`<when>`"] }
expectedFailures:
    cells:
        ref: "#5340, #5093"
        reason: "no error for a text, and another one, at the whole tag, for a boolean, a when, a point, a collect and a matrix whose row a repeat makes"
        fails:
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: no error at "<textInput/>"'
            - 'after the load: no error at "<booleanInput/>"'
            - 'after the load: no error at "<textInput prefill=\"w\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect componentType=\"math\"><mathInput/></collect>"'
            - 'after the load: unexpected error cells-no-default-prop at "<matrix><repeat for=\"1\" valueName=\"v\"><row><mathInput/> $v</row></repeat></matrix>"'
            - 'after the load: unexpected error cells-unsupported at "<boolean><booleanInput/></boolean>"'
            - 'after the load: unexpected error cells-unsupported at "<point><mathInput/></point>"'
            - 'after the load: unexpected error cells-unsupported at "<when><textInput prefill=\"w\"/></when>"'
```

```yaml case
name: an input written in an award of an answer is an error at the input
doenetML: |
    <answer name="a"><mathInput name="mi"/><award><mathInput/></award></answer><p name="after">after</p>
expect:
    showsOf: [{ name: after, shows: "after" }]
    diagnostics:
        - { level: error, marks: '<mathInput/>', quotes: ["`<award>`"] }
expectedFailures:
    cells:
        ref: "#5340"
        reason: "the whole answer is the error"
        fails:
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><mathInput name=\"mi\"/><award><mathInput/></award></answer>"'
```

```yaml case
name: an input written in a label, a title or a short description, in a wrapper there too, is an error at the input, and an input's own label is none
doenetML: |
    <graph><point><label><mathInput/></label></point><point><label><group><mathInput/></group></label></point></graph><textInput><label>Name <mathInput/></label></textInput><section><title>Part <mathInput/></title></section><graph><shortDescription><mathInput/></shortDescription></graph><p name="ok"><mathInput><label>x</label></mathInput></p>
expect:
    showsOf: [{ name: ok, shows: "[]" }]
    diagnostics:
        - { level: error, marks: '<mathInput/>', quotes: ["`<label>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<label>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<label>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<title>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<shortDescription>`"] }
expectedFailures:
    cells:
        ref: "#5340"
        reason: "no error"
        fails:
            - 'after the load: no error at "<mathInput/>"'
```

```yaml case
name: an input in a choice of a choice input inline by itself, by its answer or by what it copies is an error at the input
doenetML: |
    <choiceInput name="c0" inline><choice>a</choice><choice><group><mathInput/> a</group></choice></choiceInput>
    <answer inline><choiceInput><choice><textInput/></choice><choice>b</choice></choiceInput></answer>
    <answer inline=" TRUE "><choice><slider/></choice><choice>b</choice></answer>
    <choiceInput name="c1" inline><choice>a</choice></choiceInput><choiceInput name="c2" copy="$c1"><choice><booleanInput/></choice></choiceInput>
    <choiceInput name="c3" extend="$c1"/><choiceInput copy="$c3"><choice><matrixInput/></choice></choiceInput>
    <choiceInput extend="$c1"><choice><mathInput prefill="5"/></choice></choiceInput>
    <choiceInput name="c5"><choice>a</choice></choiceInput><choiceInput copy="$c5" inline><choice><mathInput prefill="1"/></choice></choiceInput>
    <answer inline="false"><choiceInput copy="$c1"><choice><mathInput prefill="2"/></choice></choiceInput></answer>
    <answer inline><choiceInput copy="$c5"><choice><mathInput prefill="3"/></choice></choiceInput></answer>
    <answer name="a0" inline><choice credit="1">a</choice></answer><answer copy="$a0"><choice><mathInput prefill="4"/></choice></answer>
expect:
    diagnostics:
        - { level: error, marks: '<mathInput/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<textInput/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<slider/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<booleanInput/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<matrixInput/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<choiceInput extend="$c1"><choice><mathInput prefill="5"/></choice></choiceInput>' }
        - { level: error, marks: '<mathInput prefill="5"/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<mathInput prefill="1"/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<mathInput prefill="2"/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<mathInput prefill="3"/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<mathInput prefill="4"/>', quotes: ["`<choice>`"] }
expectedFailures:
    cells:
        ref: "#5340, #5386"
        reason: "the error names the choice input, not the choice, there is none for a slider in an answer's choice, nor in a choice added to an extend or to a copy of one, and a copy of an answer is an internal error"
        fails:
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: no error at "<textInput/>"'
            - 'after the load: no error at "<slider/>"'
            - 'after the load: no error at "<booleanInput/>"'
            - 'after the load: no error at "<matrixInput/>"'
            - 'after the load: no error at "<mathInput prefill=\"1\"/>"'
            - 'after the load: no error at "<mathInput prefill=\"2\"/>"'
            - 'after the load: no error at "<mathInput prefill=\"3\"/>"'
            - 'after the load: no error at "<mathInput prefill=\"4\"/>"'
            - 'after the load: no error at "<mathInput prefill=\"5\"/>"'
            - 'after the load: unexpected error doenet-e0100 at "<mathInput/>"'
            - 'after the load: unexpected error doenet-e0100 at "<textInput/>"'
            - 'after the load: unexpected error doenet-e0100 at "<booleanInput/>"'
            - 'after the load: unexpected error doenet-e0100 at "<mathInput prefill=\"1\"/>"'
            - 'after the load: unexpected error doenet-e0100 at "<mathInput prefill=\"2\"/>"'
            - 'after the load: unexpected error doenet-e0100 at "<mathInput prefill=\"3\"/>"'
            - 'after the load: unexpected error cells-internal at "<answer copy=\"$a0\"><choice><mathInput prefill=\"4\"/></choice></answer>"'
```

```yaml case
name: a choice input shown as a list, by its own inline or its source's before an answer's, or as its source's answer isn't copied, holds inputs that work
doenetML: |
    <choiceInput name="ci1"><choice><textInput name="ti" prefill="alpha"/></choice><choice>dog</choice></choiceInput>
    <choiceInput name="ci2" selectMultiple inline="false"><choice><mathInput name="mi"/></choice><choice>cat</choice></choiceInput>
    <answer><choiceInput name="ci3"><choice credit="1">d</choice><choice><mathInput name="mi3"/></choice></choiceInput></answer>
    <choiceInput name="c0" inline><choice>a</choice></choiceInput><choiceInput name="ci4" copy="$c0" inline="false"><choice><mathInput name="mi4"/></choice></choiceInput>
    <answer inline><choiceInput name="c6"><choice credit="1">a</choice></choiceInput></answer><choiceInput name="ci6" copy="$c6"><choice><mathInput name="mi6"/></choice></choiceInput>
    <choiceInput name="c7" inline="false"><choice credit="1">a</choice></choiceInput><answer inline><choiceInput name="ci7" copy="$c7"><choice><mathInput name="mi7"/></choice></choiceInput></answer>
    <p name="p">$ti $mi $mi3 $ci4.mi4 $ci6.mi6 $ci7.mi7</p><p name="q">$ci3.inline $ci4.inline $ci6.inline $ci7.inline $c6.inline</p>
expect:
    showsOf: [{ name: p, shows: "alpha ＿ ＿ ＿ ＿ ＿" }, { name: q, shows: "false false false false true" }]
steps:
    - { do: typeText, name: ti, value: beta, expect: { showsOf: [{ name: p, shows: "beta ＿ ＿ ＿ ＿ ＿" }] } }
    - { do: typeMath, name: mi, value: x, expect: { showsOf: [{ name: p, shows: "beta x ＿ ＿ ＿ ＿" }] } }
    - { do: typeMath, name: mi3, value: "1", expect: { showsOf: [{ name: p, shows: "beta x 1 ＿ ＿ ＿" }] } }
    - { do: typeMath, name: ci4.mi4, value: "2", expect: { showsOf: [{ name: p, shows: "beta x 1 2 ＿ ＿" }] } }
    - { do: typeMath, name: ci6.mi6, value: "3", expect: { showsOf: [{ name: p, shows: "beta x 1 2 3 ＿" }] } }
    - { do: typeMath, name: ci7.mi7, value: "4", expect: { showsOf: [{ name: p, shows: "beta x 1 2 3 4" }] } }
```

```yaml case
name: an empty inline is read as not written, with a warning at it, so an input in a choice works
principle: DIAGNOSTICS-2.8
doenetML: |
    <answer inline=""><choiceInput name="c1"><choice credit="1">e</choice><choice><mathInput name="mi"/></choice></choiceInput></answer><choiceInput name="c2" inline=" "><choice>e</choice><choice><mathInput name="mj"/></choice></choiceInput><p name="p">$mi $mj $c1.inline $c2.inline</p>
expect:
    showsOf: [{ name: p, shows: "＿ ＿ false false" }]
    diagnostics:
        - { level: warning, marks: 'inline=""' }
        - { level: warning, marks: 'inline=" "' }
steps:
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: p, shows: "1 ＿ false false" }] } }
    - { do: typeMath, name: mj, value: "2", expect: { showsOf: [{ name: p, shows: "1 2 false false" }] } }
expectedFailures:
    js:
        ref: "#5100"
        reason: "no warning"
        fails:
            - 'no warning at "inline=\"\""'
            - 'no warning at "inline=\" \""'
```

```yaml case
name: an answer's inline written with a reference is an error at it alone, whatever its choices hold
doenetML: |
    <boolean name="b">true</boolean><choiceInput inline="$b"><choice><mathInput/></choice><choice>b</choice></choiceInput><answer inline="$b"><choice credit="1">a</choice><choice>b</choice></answer><answer inline="$b"><choiceInput><choice><mathInput/></choice><choice credit="1">b</choice></choiceInput></answer><answer inline="$b"><mathInput name="mi"/><award><when>$mi = 1</when></award></answer>
expect:
    diagnostics:
        - { level: error, marks: 'inline="$b"' }
        - { level: error, marks: 'inline="$b"' }
        - { level: error, marks: 'inline="$b"' }
        - { level: error, marks: 'inline="$b"' }
```

```yaml case
name: an input in the text of a link is an error at the input, at any depth, and in a copy of the link
doenetML: |
    <section name="s"><title>S</title><ref name="r0" to="$s">a</ref></section><p><ref to="$s"><mathInput/></ref><ref to="$s">go to <textInput/></ref><ref to="$s"><em>go <slider/></em></ref><ref to="$s"><group><booleanInput/></group></ref><ref copy="$r0"><matrixInput/></ref></p><div><ref to="$s"><p>go <mathInput prefill="1"/></p></ref></div>
expect:
    diagnostics:
        - { level: error, marks: '<mathInput/>', quotes: ["`<ref>`"] }
        - { level: error, marks: '<textInput/>', quotes: ["`<ref>`"] }
        - { level: error, marks: '<slider/>', quotes: ["`<ref>`"] }
        - { level: error, marks: '<booleanInput/>', quotes: ["`<ref>`"] }
        - { level: error, marks: '<matrixInput/>', quotes: ["`<ref>`"] }
        - { level: error, marks: '<mathInput prefill="1"/>', quotes: ["`<ref>`"] }
expectedFailures:
    cells:
        ref: "#5340"
        reason: "no error"
        fails:
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: no error at "<textInput/>"'
            - 'after the load: no error at "<slider/>"'
            - 'after the load: no error at "<booleanInput/>"'
            - 'after the load: no error at "<matrixInput/>"'
            - 'after the load: no error at "<mathInput prefill=\"1\"/>"'
```

```yaml case
name: an inline copy or extend of a choice input, or an inline copy of an answer, whose source has an input in a choice is an error at it, and one shown as a list is none
doenetML: |
    <choiceInput name="ci"><choice>x</choice><choice><mathInput/></choice></choiceInput><answer name="a0"><choiceInput><choice credit="1">x</choice><choice><textInput/></choice></choiceInput></answer>
    <p><choiceInput copy="$ci" inline/><choiceInput extend="$ci" inline/><answer inline><choiceInput name="c9" copy="$ci"/></answer><answer copy="$a0" inline/><choiceInput name="c2" copy="$ci"/><choiceInput copy="$c2" inline/></p>
expect:
    diagnostics:
        - { level: error, marks: '<choiceInput copy="$ci" inline/>', quotes: ["`<mathInput>`"] }
        - { level: error, marks: '<choiceInput extend="$ci" inline/>', quotes: ["`<mathInput>`"] }
        - { level: error, marks: '<choiceInput name="c9" copy="$ci"/>', quotes: ["`<mathInput>`"] }
        - { level: error, marks: '<answer copy="$a0" inline/>', quotes: ["`<textInput>`"] }
        - { level: error, marks: '<choiceInput copy="$c2" inline/>', quotes: ["`<mathInput>`"] }
expectedFailures:
    cells:
        ref: "#5340"
        reason: "no error, except on the extend"
        fails:
            - 'after the load: no error at "<choiceInput copy=\"$ci\" inline/>"'
            - 'after the load: no error at "<choiceInput name=\"c9\" copy=\"$ci\"/>"'
            - 'after the load: no error at "<answer copy=\"$a0\" inline/>"'
            - 'after the load: no error at "<choiceInput copy=\"$c2\" inline/>"'
```

```yaml case
name: a copy of a choice input or a group in an iteration is checked at load as a copy of any other
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><choiceInput name="c" inline><choice>x</choice><choice>y</choice></choiceInput><group name="g"><mathInput prefill="$v"/></group></repeat>
    <p><choiceInput copy="$r[1].c"><choice><mathInput/></choice></choiceInput><choiceInput name="c2" copy="$r[2].c"/><choiceInput copy="$c2"><choice><textInput/></choice></choiceInput><text><group copy="$r[1].g"/></text></p>
expect:
    diagnostics:
        - { level: error, marks: '<mathInput/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<textInput/>', quotes: ["`<choice>`"] }
        - { level: error, marks: '<group copy="$r[1].g"/>', quotes: ["`<text>`"] }
expectedFailures:
    cells:
        ref: "#5340, #5386"
        reason: "another error, at the whole tag, which a copy with no input in it has too"
        fails:
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: no error at "<textInput/>"'
            - 'after the load: no error at "<group copy=\"$r[1].g\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<choiceInput copy=\"$r[1].c\"><choice><mathInput/></choice></choiceInput>"'
            - 'after the load: unexpected error cells-unsupported at "<choiceInput copy=\"$c2\"><choice><textInput/></choice></choiceInput>"'
            - 'after the load: unexpected error cells-unsupported at "<text><group copy=\"$r[1].g\"/></text>"'
```

```yaml case
name: an input in a wrapper, a paragraph or a module, at any depth in a tag that reads its children, is an error at the input, once
doenetML: |
    <p><tally><group><mathInput/></group></tally><math><select><option><textInput/></option></select></math><text><conditionalContent><case condition="true"><slider/></case></conditionalContent></text><sum><repeat for="1 2" valueName="v"><mathInput/></repeat></sum></p>
    <p><math><group><mathInput/> + 4</group></math><list type="math"><group><mathInput/> 4</group> 3</list><math><module><mathInput/></module></math><sum><repeat for="1 2" valueName="v"><mathInput/> $v</repeat></sum><math><list><group><mathInput/> 4</group></list></math><tally><p><mathInput/></p></tally><math><p><mathInput/></p></math></p>
    <setup><math name="m"><mathInput/></math></setup><p name="p">$m</p>
expect:
    showsOf: [{ name: p, shows: "＿" }]
    diagnostics:
        - { level: error, marks: '<mathInput/>', quotes: ["`<tally>`"] }
        - { level: error, marks: '<textInput/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<slider/>', quotes: ["`<text>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<sum>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<list>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<sum>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<tally>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<math>`"] }
        - { level: error, marks: '<mathInput/>', quotes: ["`<math>`"] }
expectedFailures:
    cells:
        ref: "#5340"
        reason: "another error, or a warning, at the wrapper or at the whole tag, or none for an option in a math"
        fails:
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: no error at "<textInput/>"'
            - 'after the load: no error at "<slider/>"'
            - 'after the load: unexpected error cells-no-default-prop at "<tally><group><mathInput/></group></tally>"'
            - 'after the load: unexpected error cells-unsupported at "<text><conditionalContent><case condition=\"true\"><slider/></case></conditionalContent></text>"'
            - 'after the load: unexpected error cells-list-of-lists at "<group><mathInput/> 4</group>"'
            - 'after the load: unexpected warning doenet-w0203 at "<module><mathInput/></module>"'
            - 'after the load: unexpected error cells-no-default-prop at "<sum><repeat for=\"1 2\" valueName=\"v\"><mathInput/> $v</repeat></sum>"'
            - 'after the load: unexpected warning doenet-w0203 at "<list><group><mathInput/> 4</group></list>"'
            - 'after the load: unexpected error cells-no-default-prop at "<tally><p><mathInput/></p></tally>"'
            - 'after the load: unexpected warning doenet-w0203 at "<p><mathInput/></p>"'
```

```yaml case
name: an input in a math input, a text input or a matrix input, a copy of one or one in a setup too, is an error at the inner input, and one in its description works
doenetML: |
    <mathInput name="m0"/><p><matrixInput><mathInput/></matrixInput><textInput><textInput prefill="1"/></textInput><textInput><label>x</label><group><slider/></group></textInput><mathInput><booleanInput/></mathInput><mathInput><label>x</label><p><textInput/></p></mathInput><mathInput copy="$m0"><mathInput prefill="1"/></mathInput></p><setup><mathInput><mathInput prefill="2"/></mathInput></setup>
    <p><mathInput name="a"><description><p>Type <textInput name="t1" prefill="3"/></p></description></mathInput> <mathInput name="d">$t1</mathInput> <matrixInput><description><textInput name="t2" prefill="a"/></description></matrixInput> <textInput><description><p>Type <mathInput name="t3" prefill="x"/></p></description></textInput></p><p name="p">$t1 $t2 $t3</p>
expect:
    showsOf: [{ name: p, shows: "3 a x" }]
    diagnostics:
        - { level: error, marks: '<mathInput/>', quotes: ["`<matrixInput>`"] }
        - { level: error, marks: '<textInput prefill="1"/>', quotes: ["`<textInput>`"] }
        - { level: error, marks: '<slider/>', quotes: ["`<textInput>`"] }
        - { level: error, marks: '<booleanInput/>', quotes: ["`<mathInput>`"] }
        - { level: error, marks: '<textInput/>', quotes: ["`<mathInput>`"] }
        - { level: error, marks: '<mathInput prefill="1"/>', quotes: ["`<mathInput>`"] }
        - { level: error, marks: '<mathInput prefill="2"/>', quotes: ["`<mathInput>`"] }
steps:
    - { do: typeText, name: t1, value: "5", expect: { showsOf: [{ name: p, shows: "5 a x" }] } }
expectedFailures:
    cells:
        ref: "#5340"
        reason: "there is no error in a matrix input, and one in a group or a paragraph is another error, or a warning"
        fails:
            - 'no error at "<mathInput/>"'
            - 'no error at "<slider/>"'
            - 'no error at "<textInput/>"'
            - 'unexpected error cells-unsupported at "<textInput><label>x</label><group><slider/></group></textInput>"'
            - 'unexpected warning doenet-w0203 at "<p><textInput/></p>"'
```

```yaml case
name: a callAction's child may be an input, which it adds, with no error
doenetML: |
    <section name="sec"><title>S</title><p>a</p></section><p><callAction name="c" actionName="addChildren" target="$sec"><mathInput prefill="5"/></callAction></p>
expect: { showsOf: [{ name: sec, shows: "S a" }] }
steps:
    - { do: click, name: c, expect: { showsOf: [{ name: sec, shows: "S a [5]" }] } }
```

```yaml case
name: a copy of a group, a paragraph, a repeat, a case or an option holding an input, in a tag that reads its children, is an error at the copy that names the input
doenetML: |
    <setup><group name="g"><mathInput name="mi" prefill="7"/></group><p name="pp">x <mathInput/></p><group name="h"><group copy="$g"/></group><repeat name="r" for="1 2" valueName="v"><mathInput prefill="$v"/></repeat><group name="gs"><slider/></group><group name="plain"><text>a</text></group><group name="adds" extend="$plain"><mathInput prefill="7"/></group><conditionalContent name="cc"><case condition="true"><mathInput/></case></conditionalContent><select name="sel"><option><mathInput/></option></select></setup>
    <p><text><group copy="$g"/></text><point><group name="q" copy="$g"/></point><list><group name="u" copy="$g"/> 3</list><math><group copyWithState="$g"/></math><math><p copy="$pp"/></math><text><group copy="$h"/></text><sum><repeat copy="$r"/></sum><text><group copy="$cc"/></text><text><group copy="$sel"/></text><number><group copy="$gs"/></number><text><group copy="$adds"/></text></p>
expect:
    diagnostics:
        - { level: error, marks: '<group copy="$g"/>', quotes: ["`<mathInput>`", "`<text>`"] }
        - { level: error, marks: '<group name="q" copy="$g"/>', quotes: ["`<mathInput>`", "`<point>`"] }
        - { level: error, marks: '<group name="u" copy="$g"/>', quotes: ["`<mathInput>`", "`<list>`"] }
        - { level: error, marks: '<group copyWithState="$g"/>', quotes: ["`<mathInput>`", "`<math>`"] }
        - { level: error, marks: '<p copy="$pp"/>', quotes: ["`<mathInput>`", "`<math>`"] }
        - { level: error, marks: '<group copy="$h"/>', quotes: ["`<mathInput>`", "`<text>`"] }
        - { level: error, marks: '<repeat copy="$r"/>', quotes: ["`<mathInput>`", "`<sum>`"] }
        - { level: error, marks: '<group copy="$cc"/>', quotes: ["`<mathInput>`", "`<text>`"] }
        - { level: error, marks: '<group copy="$sel"/>', quotes: ["`<mathInput>`", "`<text>`"] }
        - { level: error, marks: '<group copy="$gs"/>', quotes: ["`<slider>`", "`<number>`"] }
        - { level: error, marks: '<group copy="$adds"/>', quotes: ["`<mathInput>`", "`<text>`"] }
expectedFailures:
    cells:
        ref: "#5340"
        reason: "no error, or another one"
        fails:
            - 'after the load: no error at "<group copy=\"$g\"/>"'
            - 'after the load: no error at "<group name=\"q\" copy=\"$g\"/>"'
            - 'after the load: no error at "<group name=\"u\" copy=\"$g\"/>"'
            - 'after the load: no error at "<group copyWithState=\"$g\"/>"'
            - 'after the load: no error at "<p copy=\"$pp\"/>"'
            - 'after the load: no error at "<group copy=\"$h\"/>"'
            - 'after the load: no error at "<repeat copy=\"$r\"/>"'
            - 'after the load: no error at "<group copy=\"$cc\"/>"'
            - 'after the load: no error at "<group copy=\"$sel\"/>"'
            - 'after the load: no error at "<group copy=\"$gs\"/>"'
            - 'after the load: no error at "<group copy=\"$adds\"/>"'
            - 'after the load: unexpected error doenet-e0100 at "<mathInput prefill=\"$v\"/>"'
            - 'after the load: unexpected error doenet-e0076 at "<list><group name=\"u\" copy=\"$g\"/> 3</list>"'
            - 'after the load: unexpected warning doenet-w0203 at "<p copy=\"$pp\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<text><group copy=\"$cc\"/></text>"'
            - 'after the load: unexpected error cells-unsupported at "<text><group copy=\"$sel\"/></text>"'
```

```yaml case
name: a value made from an input by a copy of another tag, an extend a copied group holds, and a reference to an input in a copied group's setup, are the input's value, no error
doenetML: |
    <setup><group name="g"><mathInput name="mi" prefill="7"/></group><group name="linked"><group extend="$g"/></group><group name="defines"><setup><mathInput name="x" prefill="8"/></setup>$x</group><group name="several"><mathInput prefill="7"/> and text</group></setup>
    <p name="p"><point>(<number copy="$mi"/>, <number copyWithState="$mi"/>)</point> <text><math copy="$g"/></text> <text><group copy="$linked"/></text> <text><group copy="$defines"/></text></p><p name="q"><list><group copy="$several"/></list></p>
expect: { showsOf: [{ name: p, shows: "(7, 7) 7 7 8" }, { name: q, shows: "[7] and text" }] }
expectedFailures:
    cells:
        ref: "#5350"
        reason: "the setup's content is shown too"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a tag that shows its children shows the inputs in it, in containers, cells, descriptions, captions, feedback and solutions, with no error
doenetML: |
    <div><mathInput prefill="1"/></div><section><mathInput prefill="2"/></section><ol><li><mathInput prefill="3"/></li></ol><p name="p1"><span><mathInput prefill="4"/></span> <em><mathInput prefill="5"/></em> <group><mathInput prefill="6"/></group> <select><option><mathInput prefill="7"/></option></select> <module><mathInput prefill="8"/></module></p><p name="p2"><repeat for="1 2" valueName="v"><mathInput prefill="$v"/></repeat></p>
    <figure><caption>Enter <mathInput/></caption><p>a</p></figure><graph><shortDescription>a graph</shortDescription><description><mathInput/></description></graph><tabular><row><cell><mathInput/></cell></row></tabular><feedback condition="true"><mathInput/></feedback><solution><mathInput/></solution><aside postponeRendering><title>A</title><mathInput/></aside><proof postponeRendering><mathInput/></proof>
    <p name="p3"><group><mathInput prefill="7"/> <math>4</math></group></p><graph><mathInput name="a" prefill="1"/><point>(1,2)</point></graph><p><m>x+<mathInput name="b" prefill="2"/></m></p><pretzel><problem><statement>s</statement><answer><mathInput name="c" prefill="3"/></answer></problem><problem><statement>t</statement><answer>t</answer></problem></pretzel><p name="p4">$a $b $c</p>
expect:
    showsOf: [{ name: p1, shows: "[4] [5] [6] [7] [8]" }, { name: p2, shows: "[1], [2]" }, { name: p3, shows: "[7] 4" }, { name: p4, shows: "1 2 3" }]
```

```yaml case
name: an input in a setup and each extend of it change together, whichever the reader types in
doenetML: |
    <setup><mathInput name="mi" prefill="2"/></setup><p name="p">$mi</p><p name="q"><mathInput name="e1" extend="$mi"/> <mathInput name="e2" extend="$mi"/></p>
expect: { showsOf: [{ name: p, shows: "2" }, { name: q, shows: "[2] [2]" }] }
steps:
    - { do: typeMath, name: e1, value: "5", expect: { showsOf: [{ name: p, shows: "5" }, { name: q, shows: "[5] [5]" }] } }
    - { do: typeMath, name: e2, value: "x", expect: { showsOf: [{ name: p, shows: "x" }, { name: q, shows: "[x] [x]" }] } }
```

```yaml case
name: a shuffle or a list of content shows groups that hold inputs, which work
doenetML: |
    <shuffle name="sh"><group><p>a <mathInput name="a"/></p> <text>first</text></group> <group><p>b <mathInput name="b"/></p> <text>second</text></group></shuffle><p><list name="l"><group><mathInput name="c"/> <text>third</text></group> <group><text>x</text> <text>y</text></group></list></p><div><list><p><mathInput name="d"/></p> <p>a</p></list></div><p name="p">$a $c $d</p>
expect: { showsOf: [{ name: p, shows: "＿ ＿ ＿" }] }
steps:
    - { do: typeMath, name: a, value: "y", expect: { showsOf: [{ name: p, shows: "y ＿ ＿" }] } }
    - { do: typeMath, name: c, value: "z", expect: { showsOf: [{ name: p, shows: "y z ＿" }] } }
    - { do: typeMath, name: d, value: "w", expect: { showsOf: [{ name: p, shows: "y z w" }] } }
```

```yaml case
name: an input written in an extend of a value is its own error, with none for a child in an extend; other children beside it are that error, which suggests a form without the input
doenetML: |
    <math name="m0">1</math><mathInput name="mi0"/><p><math extend="$m0"><mathInput/></math></p><p><mathInput extend="$mi0"><textInput/></mathInput></p><p><math extend="$m0"><slider/> + 1</math></p>
expect:
    diagnostics:
        - { level: error, marks: '<mathInput/>' }
        - { level: error, marks: '<textInput/>' }
        - { level: error, marks: '<slider/>' }
        - { level: error, marks: '<math extend="$m0"><slider/> + 1</math>', quotes: ["$m0 + 1"] }
expectedFailures:
    cells:
        ref: "#5340"
        reason: "the error is that an extend has content, at the whole tag, with none at an input alone, and suggests no form without the input"
        fails:
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: no error at "<textInput/>"'
            - 'after the load: no error at "<math extend=\"$m0\"><slider/> + 1</math>"'
            - 'after the load: unexpected error doenet-e0057 at "<math extend=\"$m0\"><mathInput/></math>"'
            - 'after the load: unexpected error doenet-e0057 at "<mathInput extend=\"$mi0\"><textInput/></mathInput>"'
            - 'after the load: unexpected error doenet-e0057 at "<math extend=\"$m0\"><slider/> + 1</math>"'
```

```yaml case
name: what reads a math that an input written in it made an error is a blank there, and the rest shows
principle: DIAGNOSTICS-2.5
doenetML: |
    <setup><math name="m"><mathInput/></math></setup><p name="p1"><math>$m + 1</math></p><p name="p2"><list>$m 4</list></p>
expect:
    showsOf: [{ name: p1, shows: "＿+1" }, { name: p2, shows: "＿, 4" }]
    diagnostics:
        - { level: error, marks: '<mathInput/>' }
```

### REFERENCES-1.4: a reference is linked in both directions

**Rule.** `$x` and `<T extend="$x"/>` show x's current state, and a change made through the reference
(typing, a drag, an `<updateValue>`) changes x. Across a type change the link runs backward where the
conversion can (REFERENCES-2.2).

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><p>$P</p>` | shows `[graph] (1, 2)`. Drag `Q` to (3, 4): `[graph] (3, 4)` |
| `<graph><vector name="v" head="(1,2)"/><point name="pv" extend="$v"/></graph><p>$v.head</p>` | shows `[graph] (1, 2)`. Drag `pv` to (3, 4): `[graph] (3, 4)` |
| `<number name="n">1</number><number name="e" extend="$n"/><updateValue name="u" target="$e" newValue="2$e" type="number"/>` | shows `1 1`. Click `u`: `2 2` |

**Exceptions.** A write the source refuses (`fixed`, `disabled`): INHERITANCE-1.6, INHERITANCE-2.4.
Whether a write lands and what the reader sees when it can't: INTERACTION-1.1.

**Related.** REFERENCES-1.2, REFERENCES-2.2, REFERENCES-2.3, INTERACTION-1.1, INHERITANCE-1.6.

**Status.** Holds.

**Cases.**

```yaml case
name: dragging an extend moves its source
doenetML: <graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><p>$P</p>
expect: { shows: "[graph] (1, 2)" }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect: { shows: "[graph] (3, 4)" }
```

```yaml case
name: a point made from a vector drags the vector
doenetML: <graph><vector name="v" head="(1,2)"/><point name="pv" extend="$v"/></graph><p>$v.head</p>
expect: { shows: "[graph] (1, 2)" }
steps:
    - do: drag
      name: pv
      to: [3, 4]
      expect: { shows: "[graph] (3, 4)" }
```

```yaml case
name: an updateValue on an extend changes its source
doenetML: <number name="n">1</number><number name="e" extend="$n"/><updateValue name="u" target="$e" newValue="2$e" type="number"/>
expect: { shows: 1 1 }
steps:
    - do: click
      name: u
      expect: { shows: 2 2 }
```

```yaml case
name: an extend in another graph drags the original
doenetML: |
    <graph name="g1"><point name="P">(1,2)</point></graph>
    <graph><point extend="$P" name="Q"/></graph>
expect:
    shows: "[graph: point] [graph: point]"
    renders:
        P: { coords: [1, 2] }
        Q: { coords: [1, 2] }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect:
          renders:
              P: { coords: [3, 4] }
              Q: { coords: [3, 4] }
    - do: drag
      name: P
      to: [5, 6]
      expect:
          renders:
              P: { coords: [5, 6] }
              Q: { coords: [5, 6] }
```

---

```yaml case
name: an extend of a vector, in another graph and in a copy of that graph, drags the original, and the original them
doenetML: |
    <graph name="g1">
      <vector name="v" tail="(-1,2)" head="(-2,3)"/>
      <point name="A">(-4,7)</point>
      <point name="B">(3,5)</point>
      <vector name="w" tail="$A" head="$B"/>
    </graph>
    <graph name="g2">
      <vector extend="$g1.v" name="v"/>
      <vector extend="$g1.w" name="w"/>
    </graph>
    <graph extend="$g2" name="g3"/>
    <p name="s"><vector extend="$g3.v" name="v"/> <vector extend="$g3.w" name="w"/></p>
expect:
    renders:
        g2.v: { tail: [-1, 2], head: [-2, 3] }
        g3.w: { tail: [-4, 7], head: [3, 5] }
    references:
        - { ref: $s.v.tail, value: "(-1,2)" }
        - { ref: $s.w.head, value: "(3,5)" }
steps:
    - do: drag
      name: g1.v
      part: whole
      to: [[5, -8], [4, -7]]
      expect:
          renders:
              g2.v: { tail: [5, -8], head: [4, -7] }
              g3.v: { tail: [5, -8], head: [4, -7] }
          references:
              - { ref: $s.v.tail, value: "(5,-8)" }
              - { ref: $s.v.head, value: "(4,-7)" }
    - do: drag
      name: g2.v
      part: whole
      to: [[3, 1], [2, 2]]
      expect:
          renders:
              g1.v: { tail: [3, 1], head: [2, 2] }
              g3.v: { tail: [3, 1], head: [2, 2] }
          references:
              - { ref: $s.v.tail, value: "(3,1)" }
              - { ref: $s.v.head, value: "(2,2)" }
    - do: drag
      name: g3.v
      part: whole
      to: [[2, 6], [1, 7]]
      expect:
          renders:
              g1.v: { tail: [2, 6], head: [1, 7] }
              g2.v: { tail: [2, 6], head: [1, 7] }
    - do: drag
      name: g1.w
      part: whole
      to: [[1, 1], [8, -1]]
      expect:
          renders:
              g1.A: { coords: [1, 1] }
              g1.B: { coords: [8, -1] }
              g2.w: { tail: [1, 1], head: [8, -1] }
              g3.w: { tail: [1, 1], head: [8, -1] }
          references:
              - { ref: $s.w.tail, value: "(1,1)" }
              - { ref: $s.w.head, value: "(8,-1)" }
    - do: drag
      name: g2.w
      part: whole
      to: [[0, 0], [7, -2]]
      expect:
          renders:
              g1.A: { coords: [0, 0] }
              g1.B: { coords: [7, -2] }
              g3.w: { tail: [0, 0], head: [7, -2] }
    - do: drag
      name: g3.w
      part: whole
      to: [[-3, -6], [4, -8]]
      expect:
          renders:
              g1.A: { coords: [-3, -6] }
              g1.B: { coords: [4, -8] }
              g2.w: { tail: [-3, -6], head: [4, -8] }
          references:
              - { ref: $s.w.tail, value: "(-3,-6)" }
              - { ref: $s.w.head, value: "(4,-8)" }
```

```yaml case
principle: REFERENCES-1.5
name: a polygon and its extend drag together; a rectangle's extend that writes its height keeps it
doenetML: |
    <graph>
      <polygon name="pg" vertices="(0,0) (2,0) (0,2)"/>
      <polygon name="q" extend="$pg" styleNumber="2"/>
      <rectangle name="r" width="2"/>
      <rectangle name="s" extend="$r" height="3"/>
    </graph>
expect:
    renders:
        q: { vertices: [[0, 0], [2, 0], [0, 2]], style: { lineColor: "#D4042D" } }
        s: { vertices: [[0, 0], [2, 0], [2, 3], [0, 3]] }
steps:
    - do: drag
      name: q
      part: 2
      to: [3, 1]
      expect:
          renders:
              pg: { vertices: [[0, 0], [3, 1], [0, 2]] }
              q: { vertices: [[0, 0], [3, 1], [0, 2]] }
    - do: drag
      name: pg
      to: [[1, 1], [4, 2], [1, 3]]
      expect:
          renders:
              q: { vertices: [[1, 1], [4, 2], [1, 3]] }
    - do: drag
      name: s
      part: 3
      to: [5, 5]
      expect:
          renders:
              s: { vertices: [[0, 0], [5, 0], [5, 5], [0, 5]] }
              r: { vertices: [[0, 0], [5, 0], [5, 1], [0, 1]] }
```

```yaml case
name: a segment's extend that writes its first endpoint keeps it, and shares the second
doenetML: |
    <graph name="g">
      <lineSegment name="l" endpoints="(-5,9)"/>
      <lineSegment name="m" extend="$l" endpoints="(4,-2)"/>
      <lineSegment name="n" extend="$m"/>
      <point name="A" extend="$l.endpoints[1]"/>
      <point name="B" extend="$n.endpoints[2]"/>
    </graph>
    <graph name="h" extend="$g"/>
expect:
    renders:
        g.l: { endpoints: [[-5, 9], [0, 0]] }
        g.m: { endpoints: [[4, -2], [0, 0]] }
        g.n: { endpoints: [[4, -2], [0, 0]] }
        h.n: { endpoints: [[4, -2], [0, 0]] }
steps:
    - do: drag
      name: g.l
      part: 2
      to: [-1, -4]
      expect:
          renders:
              g.l: { endpoints: [[-5, 9], [-1, -4]] }
              g.m: { endpoints: [[4, -2], [-1, -4]] }
              g.n: { endpoints: [[4, -2], [-1, -4]] }
    - do: drag
      name: g.m
      to: [[5, -1], [0, -3]]
      expect:
          renders:
              g.l: { endpoints: [[-5, 9], [0, -3]] }
              g.m: { endpoints: [[5, -1], [0, -3]] }
              g.n: { endpoints: [[5, -1], [0, -3]] }
    - do: drag
      name: g.l
      to: [[-4, 10], [1, -2]]
      expect:
          renders:
              g.l: { endpoints: [[-4, 10], [1, -2]] }
              g.m: { endpoints: [[5, -1], [1, -2]] }
              g.n: { endpoints: [[5, -1], [1, -2]] }
    - do: drag
      name: g.n
      part: 1
      to: [2, 2]
      expect:
          renders:
              g.l: { endpoints: [[-4, 10], [1, -2]] }
              g.m: { endpoints: [[2, 2], [1, -2]] }
              g.n: { endpoints: [[2, 2], [1, -2]] }
    - do: drag
      name: g.A
      to: [0, 0]
      expect:
          renders:
              g.l: { endpoints: [[0, 0], [1, -2]] }
              g.m: { endpoints: [[2, 2], [1, -2]] }
    - do: drag
      name: g.B
      to: [3, 3]
      expect:
          renders:
              g.l: { endpoints: [[0, 0], [3, 3]] }
              g.m: { endpoints: [[2, 2], [3, 3]] }
              g.n: { endpoints: [[2, 2], [3, 3]] }
    - do: drag
      name: h.m
      part: 1
      to: [6, 1]
      expect:
          renders:
              g.l: { endpoints: [[0, 0], [3, 3]] }
              g.m: { endpoints: [[6, 1], [3, 3]] }
              h.n: { endpoints: [[6, 1], [3, 3]] }
    - do: drag
      name: h.n
      to: [[7, 2], [4, 4]]
      expect:
          renders:
              g.l: { endpoints: [[0, 0], [4, 4]] }
              g.m: { endpoints: [[7, 2], [4, 4]] }
              h.l: { endpoints: [[0, 0], [4, 4]] }
    - do: drag
      name: h.B
      to: [-2, -2]
      expect:
          renders:
              g.l: { endpoints: [[0, 0], [-2, -2]] }
              g.n: { endpoints: [[7, 2], [-2, -2]] }
              h.m: { endpoints: [[7, 2], [-2, -2]] }
```

```yaml case
name: a triangle's extend that writes some of its vertices keeps them, and shares the rest, in a group and the group's extend
doenetML: |
    <group name="g1">
      <graph>
        <triangle name="t1"/>
        <triangle name="t2" extend="$t1" vertices="(3,-2)"/>
        <triangle name="t3" extend="$t1" vertices="(5,2) (6,-1)"/>
        <triangle name="t4" extend="$t1" vertices="(9,0) (-4,5) (2,-3)"/>
      </graph>
    </group>
    <group name="g2" extend="$g1"/>
expect:
    renders:
        g2.t1: { vertices: [[0, 1], [1, 0], [0, 0]] }
        g2.t2: { vertices: [[3, -2], [1, 0], [0, 0]] }
        g2.t3: { vertices: [[5, 2], [6, -1], [0, 0]] }
        g2.t4: { vertices: [[9, 0], [-4, 5], [2, -3]] }
steps:
    - do: drag
      name: g1.t1
      to: [[3, 3], [4, 2], [3, 2]]
      expect:
          renders:
              g2.t1: { vertices: [[3, 3], [4, 2], [3, 2]] }
              g2.t2: { vertices: [[3, -2], [4, 2], [3, 2]] }
              g2.t3: { vertices: [[5, 2], [6, -1], [3, 2]] }
              g2.t4: { vertices: [[9, 0], [-4, 5], [2, -3]] }
    - do: drag
      name: g2.t1
      part: 2
      to: [-1, -4]
      expect:
          renders:
              g1.t1: { vertices: [[3, 3], [-1, -4], [3, 2]] }
              g1.t2: { vertices: [[3, -2], [-1, -4], [3, 2]] }
    - do: drag
      name: g2.t2
      to: [[-1, -1], [-5, -3], [-1, 3]]
      expect:
          renders:
              g1.t1: { vertices: [[3, 3], [-5, -3], [-1, 3]] }
              g1.t2: { vertices: [[-1, -1], [-5, -3], [-1, 3]] }
              g1.t3: { vertices: [[5, 2], [6, -1], [-1, 3]] }
    - do: drag
      name: g1.t3
      part: 1
      to: [0, 0]
      expect:
          renders:
              g2.t3: { vertices: [[0, 0], [6, -1], [-1, 3]] }
              g2.t1: { vertices: [[3, 3], [-5, -3], [-1, 3]] }
    - do: drag
      name: g2.t4
      to: [[2, -8], [-11, -3], [-5, -11]]
      expect:
          renders:
              g1.t4: { vertices: [[2, -8], [-11, -3], [-5, -11]] }
              g1.t1: { vertices: [[3, 3], [-5, -3], [-1, 3]] }
    - do: drag
      name: g2.t3
      part: 3
      to: [9, -5]
      expect:
          renders:
              g1.t1: { vertices: [[3, 3], [-5, -3], [9, -5]] }
              g1.t2: { vertices: [[-1, -1], [-5, -3], [9, -5]] }
              g1.t3: { vertices: [[0, 0], [6, -1], [9, -5]] }
    - do: drag
      name: g1.t3
      to: [[1, 1], [7, 0], [10, -4]]
      expect:
          renders:
              g2.t1: { vertices: [[3, 3], [-5, -3], [10, -4]] }
              g2.t3: { vertices: [[1, 1], [7, 0], [10, -4]] }
    - do: drag
      name: g1.t4
      part: 2
      to: [0, -8]
      expect:
          renders:
              g2.t4: { vertices: [[2, -8], [0, -8], [-5, -11]] }
              g2.t1: { vertices: [[3, 3], [-5, -3], [10, -4]] }
```

```yaml case
name: a polyline, its extend in another graph and the extend in an extend of that graph drag together
doenetML: |
    <graph name="g1"><polyline name="c" vertices="(0,0) (2,0) (0,2)"/></graph>
    <graph name="g2"><polyline name="c" extend="$g1.c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g3.c: { vertices: [[0, 0], [2, 0], [0, 2]] }
steps:
    - do: drag
      name: g3.c
      part: 2
      to: [3, 1]
      expect:
          renders:
              g1.c: { vertices: [[0, 0], [3, 1], [0, 2]] }
              g2.c: { vertices: [[0, 0], [3, 1], [0, 2]] }
    - do: drag
      name: g2.c
      to: [[1, 1], [4, 2], [1, 3]]
      expect:
          renders:
              g1.c: { vertices: [[1, 1], [4, 2], [1, 3]] }
              g3.c: { vertices: [[1, 1], [4, 2], [1, 3]] }
```

```yaml case
name: a line's extend that writes its first point keeps it, and shares the second
doenetML: |
    <graph name="g1">
      <line name="l" through="(-5,9)"/>
      <point name="B" extend="$l.points[2]"/>
    </graph>
    <graph name="g2">
      <line name="m" extend="$g1.l" through="(4,-2)"/>
      <line name="n" extend="$m"/>
      <point name="A" extend="$n.points[1]"/>
      <point name="C" extend="$n.points[2]"/>
    </graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g1.l: { points: [[-5, 9], [0, 0]] }
        g2.m: { points: [[4, -2], [0, 0]] }
        g2.n: { points: [[4, -2], [0, 0]] }
        g3.m: { points: [[4, -2], [0, 0]] }
        g3.n: { points: [[4, -2], [0, 0]] }
steps:
    - do: drag
      name: g1.B
      to: [-1, -4]
      expect:
          renders:
              g1.l: { points: [[-5, 9], [-1, -4]] }
              g3.n: { points: [[4, -2], [-1, -4]] }
    - do: drag
      name: g2.m
      to: [[5, -1], [0, -3]]
      expect:
          renders:
              g1.l: { points: [[-5, 9], [0, -3]] }
              g3.n: { points: [[5, -1], [0, -3]] }
    # The source dragged whole moves its own first point and the shared second; the
    # extends keep their first point.
    - do: drag
      name: g1.l
      to: [[-4, 10], [1, -2]]
      expect:
          renders:
              g1.l: { points: [[-4, 10], [1, -2]] }
              g2.m: { points: [[5, -1], [1, -2]] }
              g3.n: { points: [[5, -1], [1, -2]] }
    # A point extending the first point of an extend of the extend, in the graph's
    # extend, moves the first point the extend writes, and not the source's.
    - do: drag
      name: g3.A
      to: [2, 2]
      expect:
          renders:
              g1.l: { points: [[-4, 10], [1, -2]] }
              g2.m: { points: [[2, 2], [1, -2]] }
              g2.n: { points: [[2, 2], [1, -2]] }
              g3.m: { points: [[2, 2], [1, -2]] }
    - do: drag
      name: g3.C
      to: [3, 0]
      expect:
          renders:
              g1.l: { points: [[-4, 10], [3, 0]] }
              g2.m: { points: [[2, 2], [3, 0]] }
    - do: drag
      name: g3.n
      to: [[1, 1], [2, -1]]
      expect:
          renders:
              g1.l: { points: [[-4, 10], [2, -1]] }
              g2.m: { points: [[1, 1], [2, -1]] }
              g2.n: { points: [[1, 1], [2, -1]] }
              g3.A: { coords: [1, 1] }
```

```yaml case
principle: INTERACTION-1.4
name: a line through a fixed point, its extend and the extend in an extend of that graph don't move whole; their second point does
doenetML: |
    <graph name="g1">
      <point name="p" hide fixed>(-5,9)</point>
      <line name="l" through="$p"/>
      <point name="P1" extend="$l.points[1]"/>
      <point name="P2" extend="$l.points[2]"/>
    </graph>
    <graph name="g2">
      <line name="l" extend="$g1.l"/>
      <point name="P1" extend="$l.points[1]"/>
      <point name="P2" extend="$l.points[2]"/>
    </graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g3.l: { points: [[-5, 9], [0, 0]] }
steps:
    - do: drag
      name: g1.P1
      to: [7, -3]
      expect:
          renders:
              g1.l: { points: [[-5, 9], [0, 0]] }
              g3.l: { points: [[-5, 9], [0, 0]] }
    - do: drag
      name: g1.P2
      to: [-1, -4]
      expect:
          renders:
              g1.l: { points: [[-5, 9], [-1, -4]] }
              g3.l: { points: [[-5, 9], [-1, -4]] }
    - do: drag
      name: g1.l
      to: [[0, 18], [4, 5]]
      expect:
          renders:
              g1.l: { points: [[-5, 9], [-1, -4]] }
              g3.l: { points: [[-5, 9], [-1, -4]] }
    - do: drag
      name: g3.P1
      to: [-3, 7]
      expect:
          renders:
              g1.l: { points: [[-5, 9], [-1, -4]] }
              g2.l: { points: [[-5, 9], [-1, -4]] }
    - do: drag
      name: g2.l
      to: [[-8, 16], [-4, 3]]
      expect:
          renders:
              g1.l: { points: [[-5, 9], [-1, -4]] }
              g3.l: { points: [[-5, 9], [-1, -4]] }
    - do: drag
      name: g3.l
      to: [[-13, 7], [-9, -6]]
      expect:
          renders:
              g1.l: { points: [[-5, 9], [-1, -4]] }
              g3.l: { points: [[-5, 9], [-1, -4]] }
    - do: drag
      name: g3.P2
      to: [6, -6]
      expect:
          renders:
              g1.l: { points: [[-5, 9], [6, -6]] }
              g2.l: { points: [[-5, 9], [6, -6]] }
```

```yaml case
name: a line written as an equation, its extend in another graph and the extend in an extend of that graph drag together
doenetML: |
    <graph name="g1">
      <line name="l" equation="y = 2x - 4"/>
      <line name="k">y = -x + 1</line>
    </graph>
    <graph name="g2">
      <line name="l" extend="$g1.l"/>
      <line name="k" extend="$g1.k"/>
    </graph>
    <graph name="g3" extend="$g2"/>
expect:
    references:
        - { ref: $g3.l.equation, value: "y = 2x - 4" }
        - { ref: $g3.l.slope, value: 2 }
        - { ref: $g3.l.coeff0, value: 4 }
        - { ref: $g3.l.coeffVar1, value: -2 }
        - { ref: $g3.l.coeffVar2, value: 1 }
        - { ref: $g3.l.xIntercept, value: 2 }
        - { ref: $g3.l.yIntercept, value: -4 }
        - { ref: $g3.l.variables, value: [x, y] }
        - { ref: $g3.k.equation, value: "y = -x + 1" }
steps:
    - do: drag
      name: g2.l
      to: [[1.2, -0.6], [1.4, -0.2]]
      expect:
          references:
              - { ref: $g1.l.equation, value: "y = 2x - 3" }
              - { ref: $g3.l.equation, value: "y = 2x - 3" }
              - { ref: $g1.l.slope, value: 2 }
              - { ref: $g1.l.coeff0, value: 3 }
              - { ref: $g3.l.coeff0, value: 3 }
              - { ref: $g1.l.coeffVar1, value: -2 }
              - { ref: $g1.l.coeffVar2, value: 1 }
              - { ref: $g1.l.xIntercept, value: 1.5 }
              - { ref: $g3.l.yIntercept, value: -3 }
    - do: drag
      name: g3.l
      to: [[1.2, 0.4], [1.4, 0.8]]
      expect:
          references:
              - { ref: $g1.l.equation, value: "y = 2x - 2" }
              - { ref: $g2.l.equation, value: "y = 2x - 2" }
              - { ref: $g1.l.coeff0, value: 2 }
              - { ref: $g2.l.coeff0, value: 2 }
              - { ref: $g2.l.xIntercept, value: 1 }
    - do: drag
      name: g1.l
      to: [[1.2, 1.4], [1.4, 1.8]]
      expect:
          references:
              - { ref: $g2.l.equation, value: "y = 2x - 1" }
              - { ref: $g3.l.equation, value: "y = 2x - 1" }
              - { ref: $g3.l.slope, value: 2 }
              - { ref: $g3.l.yIntercept, value: -1 }
    # The line written with its equation as content drags the same way.
    - do: drag
      name: g3.k
      to: [[0.5, 1.5], [1, 1]]
      expect:
          references:
              - { ref: $g1.k.equation, value: "y = -x + 2" }
              - { ref: $g2.k.equation, value: "y = -x + 2" }
              - { ref: $g1.k.slope, value: -1 }
              - { ref: $g1.k.yIntercept, value: 2 }
```

```yaml case
name: a circle, its extend in another graph and the extend in an extend of that graph drag together, and so does a point extending its center
doenetML: |
    <graph name="g1"><circle name="c" center="(-1,3)" radius="2"/></graph>
    <graph><point name="C" extend="$g1.c.center"/></graph>
    <graph name="g2"><circle name="c" extend="$g1.c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g3.c: { center: [-1, 3], radius: 2 }
        C: { coords: [-1, 3] }
steps:
    - do: drag
      name: g1.c
      to: [2, 3]
      expect:
          renders:
              g2.c: { center: [2, 3], radius: 2 }
              g3.c: { center: [2, 3], radius: 2 }
              C: { coords: [2, 3] }
    - do: drag
      name: C
      to: [-6, -2]
      expect:
          renders:
              g1.c: { center: [-6, -2], radius: 2 }
              g3.c: { center: [-6, -2], radius: 2 }
    - do: drag
      name: g3.c
      to: [6, -8]
      expect:
          renders:
              g1.c: { center: [6, -8], radius: 2 }
              g2.c: { center: [6, -8], radius: 2 }
              C: { coords: [6, -8] }
```

```yaml case
name: a vector extending a displacement, and an extend of that vector, share one tail of their own
doenetML: |
    <graph><vector name="v" tail="(1,2)" head="(3,5)"/></graph>
    <graph><vector name="d1" extend="$v.displacement"/></graph>
    <graph><vector name="d2" extend="$d1"/></graph>
expect: { renders: { v: { tail: [1, 2], head: [3, 5] }, d1: { tail: [0, 0], head: [2, 3] }, d2: { tail: [0, 0], head: [2, 3] } } }
steps:
    - { do: drag, name: v, part: whole, to: [[-4, 6], [-2, 9]], expect: { renders: { v: { tail: [-4, 6], head: [-2, 9] }, d1: { tail: [0, 0], head: [2, 3] }, d2: { tail: [0, 0], head: [2, 3] } } } }
    - { do: drag, name: v, part: head, to: [1, 5], expect: { renders: { d1: { tail: [0, 0], head: [5, -1] }, d2: { tail: [0, 0], head: [5, -1] } } } }
    - { do: drag, name: d1, part: whole, to: [[5, 0], [10, -1]], expect: { renders: { v: { tail: [-4, 6], head: [1, 5] }, d1: { tail: [5, 0], head: [10, -1] }, d2: { tail: [5, 0], head: [10, -1] } } } }
    - { do: drag, name: d2, part: head, to: [1, 6], expect: { renders: { v: { tail: [-4, 6], head: [-8, 12] }, d1: { tail: [5, 0], head: [1, 6] }, d2: { tail: [5, 0], head: [1, 6] } } } }
    - { do: drag, name: d2, part: whole, to: [[-5, -2], [-9, 4]], expect: { renders: { v: { tail: [-4, 6], head: [-8, 12] }, d1: { tail: [-5, -2], head: [-9, 4] }, d2: { tail: [-5, -2], head: [-9, 4] } } } }
    - { do: drag, name: v, part: head, to: [1, 6], expect: { renders: { v: { tail: [-4, 6], head: [1, 6] }, d1: { tail: [-5, -2], head: [0, -2] }, d2: { tail: [-5, -2], head: [0, -2] } } } }
```

```yaml case
name: a problem that reads its own credit and another problem's answer, and its extend, share answers, right and wrong
doenetML: |
    <mathInput name="mi" prefill="p"/><answer name="a0">x</answer>
    <problem name="p1"><answer name="ans">y</answer><p name="q">$p1.creditAchieved $mi $p2.ans.creditAchieved</p></problem>
    <problem name="p2"><answer name="ans">z</answer><p name="q">$p2.creditAchieved $mi $p1.ans.creditAchieved</p></problem>
    <problem name="p3" extend="$p1"/><problem name="p4" extend="$p2"/>
    <p name="j">$a0.justSubmitted $p1.ans.justSubmitted $p2.ans.justSubmitted $p3.ans.justSubmitted $p4.ans.justSubmitted</p>
    <p name="c">$a0.creditAchieved|$p1.ans.currentResponse $p3.ans.currentResponse|$p2.ans.currentResponse $p4.ans.currentResponse</p>
expect: { showsOf: [{ name: p1.q, shows: "0 p 0" }, { name: p2.q, shows: "0 p 0" }, { name: p3.q, shows: "0 p 0" }, { name: p4.q, shows: "0 p 0" }, { name: j, shows: "false false false false false" }, { name: c, shows: "0|＿ ＿|＿ ＿" }] }
steps:
    - { do: typeMath, name: a0, value: x, expect: {} }
    - { do: submit, name: a0, expect: { showsOf: [{ name: p1.q, shows: "0 p 0" }, { name: p2.q, shows: "0 p 0" }, { name: p3.q, shows: "0 p 0" }, { name: p4.q, shows: "0 p 0" }, { name: j, shows: "true false false false false" }, { name: c, shows: "1|＿ ＿|＿ ＿" }] } }
    - { do: typeMath, name: p1.ans, value: y, expect: { showsOf: [{ name: c, shows: "1|y y|＿ ＿" }] } }
    - { do: submit, name: p1.ans, expect: { showsOf: [{ name: p1.q, shows: "1 p 0" }, { name: p2.q, shows: "0 p 1" }, { name: p3.q, shows: "1 p 0" }, { name: p4.q, shows: "0 p 1" }, { name: j, shows: "true true false true false" }] } }
    - { do: typeMath, name: p4.ans, value: z, expect: { showsOf: [{ name: c, shows: "1|y y|z z" }] } }
    - { do: submit, name: p4.ans, expect: { showsOf: [{ name: p1.q, shows: "1 p 1" }, { name: p2.q, shows: "1 p 1" }, { name: p3.q, shows: "1 p 1" }, { name: p4.q, shows: "1 p 1" }, { name: j, shows: "true true true true true" }] } }
    - { do: typeMath, name: p3.ans, value: a, expect: { showsOf: [{ name: c, shows: "1|a a|z z" }, { name: j, shows: "true false true false true" }] } }
    - { do: submit, name: p3.ans, expect: { showsOf: [{ name: p1.q, shows: "0 p 1" }, { name: p2.q, shows: "1 p 0" }, { name: p3.q, shows: "0 p 1" }, { name: p4.q, shows: "1 p 0" }, { name: j, shows: "true true true true true" }] } }
    - { do: typeMath, name: mi, value: q, expect: { showsOf: [{ name: p1.q, shows: "0 q 1" }, { name: p2.q, shows: "1 q 0" }, { name: p3.q, shows: "0 q 1" }, { name: p4.q, shows: "1 q 0" }] } }
```

## What an extend may change

### REFERENCES-1.5: an attribute written on an extend replaces the source's; the rest come from the source

**Rule.** An attribute written on an extend replaces the source's; every other attribute is the
source's, with references in it keeping their meaning. Along a chain of extends, each link's own
attribute wins. An extend that makes another tag (REFERENCES-2.2) takes the source's attributes
that its own tag has, a list's and a single value's alike.

An extend never takes the source's `name`, and a reference that names a `<label>` never takes its
`for`: `$l`, `<label extend="$l"/>` and `$ti.label` show the label again without becoming a second
label of its input. A `for` written on the reference applies. A label inside what a reference names
(`$g` of a group holding it) keeps its `for` (REFERENCES-1.8).

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" displayDigits="2">1.2345</math><p><math extend="$m" displayDigits="4"/></p>` | shows `1.2 1.235` |
| `<booleanInput name="h" prefill="true"/><math name="m" hide="$h">1</math><p><math extend="$m"/><math extend="$m" hide="false"/></p>` | shows `[true] 1`. Uncheck `h`: `[false] 1 1 1` |
| `<math name="m" displayDigits="2">1.2345</math><math name="a" extend="$m" displayDigits="3"/><math name="b" extend="$a" displayDigits="4"/><math extend="$b"/>` | shows `1.2 1.23 1.235 1.235` |
| `<math name="m" displayDigits="2">1.2345</math><p><number extend="$m"/></p>` | shows `1.2 1.2` |
| `<textInput name="ti" prefill="a"><label name="l">T</label></textInput><p>$l</p><p>$ti.label</p>` | shows `[a] T T` |

**Exceptions.** Two spellings of one attribute: REFERENCES-2.5. What an extend can't change at all:
REFERENCES-1.9. Points, lines or `chooseReflexAngle` on an extend of an `<angle>` don't change its
measure: REFERENCES-1.9. What a reference takes from where its source sits: INHERITANCE-2.4.
`labelIsName`: INHERITANCE-1.9. On a copy: COPIES-1.9.

**Why.** `name` and `for` say what a component is, not what it shows.

**Related.** REFERENCES-2.5, REFERENCES-1.9, COPIES-1.9, INHERITANCE-1.9, INHERITANCE-2.4.

**Status.** Known violation: #2845 (the JavaScript core: `displayWithCommas` isn't a name yet, so an
extend of a repeat can't write it).

**Cases.**

```yaml case
name: an attribute written on an extend replaces the source's
doenetML: <math name="m" displayDigits="2">1.2345</math><p><math extend="$m" displayDigits="4"/></p>
expect: { shows: 1.2 1.235 }
```

```yaml case
name: the source's hide carries, unless the extend writes its own
doenetML: <booleanInput name="h" prefill="true"/><math name="m" hide="$h">1</math><p><math extend="$m"/><math extend="$m" hide="false"/></p>
expect: { shows: "[true] 1" }
steps:
    - do: setBoolean
      name: h
      value: false
      expect: { shows: "[false] 1 1 1" }
```

```yaml case
name: along a chain of extends each link's own attribute wins
doenetML: <math name="m" displayDigits="2">1.2345</math><math name="a" extend="$m" displayDigits="3"/><math name="b" extend="$a" displayDigits="4"/><math extend="$b"/>
expect: { shows: 1.2 1.23 1.235 1.235 }
```

```yaml case
name: an extend making another tag takes the source's attributes its tag has
doenetML: <math name="m" displayDigits="2">1.2345</math><p><number extend="$m"/></p>
expect: { shows: 1.2 1.2 }
```

```yaml case
name: a reference to a label shows it again
doenetML: <textInput name="ti" prefill="a"><label name="l">T</label></textInput><p>$l</p><p>$ti.label</p>
expect: { shows: "[a] T T" }
```

```yaml case
name: an extend of a point may change a coordinate, and the rest follow
doenetML: <graph><point name="A" x="1" y="2"/><point extend="$A" name="A1" x="-1"/></graph>
expect:
    renders:
        A: { coords: [1, 2] }
        A1: { coords: [-1, 2] }
```

```yaml case
name: an extend of a vector that writes its tail, head or displacement takes the rest from its source
doenetML: |
    <graph>
      <vector name="v0"/>
      <vector extend="$v0" head="(3,4)" name="v1"/>
      <vector extend="$v1" tail="(-1,0)" name="v2"/>
      <vector extend="$v0" tail="(2,-6)" name="v3"/>
      <vector extend="$v3" displacement="(-3,4)" name="v4"/>
      <vector extend="$v0" displacement="(5,-1)" name="v5"/>
      <vector extend="$v5" head="(6,2)" name="v6"/>
    </graph>
expect:
    renders:
        v0: { tail: [0, 0], head: [1, 0] }
        v1: { tail: [0, 0], head: [3, 4] }
        v2: { tail: [-1, 0], head: [3, 4] }
        v3: { tail: [2, -6], head: [3, -6] }
        v4: { tail: [2, -6], head: [-1, -2] }
        v5: { tail: [0, 0], head: [5, -1] }
        v6: { tail: [1, 3], head: [6, 2] }
steps:
    - do: drag
      name: v0
      part: whole
      to: [[1, 1], [2, 1]]
      expect:
          renders:
              v0: { tail: [1, 1], head: [2, 1] }
              v1: { tail: [1, 1], head: [3, 4] }
              v2: { tail: [-1, 0], head: [3, 4] }
              v3: { tail: [2, -6], head: [3, -6] }
              v4: { tail: [2, -6], head: [-1, -2] }
              v5: { tail: [1, 1], head: [6, 0] }
              v6: { tail: [1, 3], head: [6, 2] }
```

```yaml case
principle: REFERENCES-1.5
name: each end of a chain of vector extends that write a part dragged, in the graph and in an extend of it
doenetML: |
    <graph name="g0">
      <vector name="v0"/>
      <vector extend="$v0" head="(3,4)" name="v1"/>
      <vector extend="$v1" tail="(-1,0)" name="v2"/>
      <vector extend="$v0" tail="(2,-6)" name="v3"/>
      <vector extend="$v3" displacement="(-3,4)" name="v4"/>
      <vector extend="$v0" displacement="(5,-1)" name="v5"/>
      <vector extend="$v5" head="(6,2)" name="v6"/>
    </graph>
    <graph extend="$g0" name="g1"/>
expect:
    renders:
        g1.v6: { tail: [1, 3], head: [6, 2] }
steps:
    - do: drag
      name: g0.v0
      part: tail
      to: [3, 5]
      expect:
          renders:
              g0.v0: { tail: [3, 5], head: [1, 0] }
              g0.v1: { tail: [3, 5], head: [3, 4] }
              g0.v2: { tail: [-1, 0], head: [3, 4] }
              g0.v3: { tail: [2, -6], head: [0, -11] }
              g0.v4: { tail: [2, -6], head: [-1, -2] }
              g0.v5: { tail: [3, 5], head: [8, 4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v0: { tail: [3, 5], head: [1, 0] }
    - do: drag
      name: g1.v0
      part: head
      to: [-2, 8]
      expect:
          renders:
              g0.v0: { tail: [3, 5], head: [-2, 8] }
              g0.v1: { tail: [3, 5], head: [3, 4] }
              g0.v2: { tail: [-1, 0], head: [3, 4] }
              g0.v3: { tail: [2, -6], head: [-3, -3] }
              g0.v4: { tail: [2, -6], head: [-1, -2] }
              g0.v5: { tail: [3, 5], head: [8, 4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v0: { tail: [3, 5], head: [-2, 8] }
    - do: drag
      name: g0.v1
      part: head
      to: [-9, -1]
      expect:
          renders:
              g0.v0: { tail: [3, 5], head: [-2, 8] }
              g0.v1: { tail: [3, 5], head: [-9, -1] }
              g0.v2: { tail: [-1, 0], head: [-9, -1] }
              g0.v3: { tail: [2, -6], head: [-3, -3] }
              g0.v4: { tail: [2, -6], head: [-1, -2] }
              g0.v5: { tail: [3, 5], head: [8, 4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v1: { tail: [3, 5], head: [-9, -1] }
    - do: drag
      name: g1.v1
      part: tail
      to: [5, -3]
      expect:
          renders:
              g0.v0: { tail: [5, -3], head: [0, 0] }
              g0.v1: { tail: [5, -3], head: [-9, -1] }
              g0.v2: { tail: [-1, 0], head: [-9, -1] }
              g0.v3: { tail: [2, -6], head: [-3, -3] }
              g0.v4: { tail: [2, -6], head: [-1, -2] }
              g0.v5: { tail: [5, -3], head: [10, -4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v1: { tail: [5, -3], head: [-9, -1] }
    - do: drag
      name: g0.v2
      part: tail
      to: [7, 9]
      expect:
          renders:
              g0.v0: { tail: [5, -3], head: [0, 0] }
              g0.v1: { tail: [5, -3], head: [-9, -1] }
              g0.v2: { tail: [7, 9], head: [-9, -1] }
              g0.v3: { tail: [2, -6], head: [-3, -3] }
              g0.v4: { tail: [2, -6], head: [-1, -2] }
              g0.v5: { tail: [5, -3], head: [10, -4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v2: { tail: [7, 9], head: [-9, -1] }
    - do: drag
      name: g1.v2
      part: head
      to: [8, 4]
      expect:
          renders:
              g0.v0: { tail: [5, -3], head: [0, 0] }
              g0.v1: { tail: [5, -3], head: [8, 4] }
              g0.v2: { tail: [7, 9], head: [8, 4] }
              g0.v3: { tail: [2, -6], head: [-3, -3] }
              g0.v4: { tail: [2, -6], head: [-1, -2] }
              g0.v5: { tail: [5, -3], head: [10, -4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v2: { tail: [7, 9], head: [8, 4] }
    - do: drag
      name: g0.v3
      part: head
      to: [-4, -7]
      expect:
          renders:
              g0.v0: { tail: [5, -3], head: [-1, -4] }
              g0.v1: { tail: [5, -3], head: [8, 4] }
              g0.v2: { tail: [7, 9], head: [8, 4] }
              g0.v3: { tail: [2, -6], head: [-4, -7] }
              g0.v4: { tail: [2, -6], head: [-1, -2] }
              g0.v5: { tail: [5, -3], head: [10, -4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v3: { tail: [2, -6], head: [-4, -7] }
    - do: drag
      name: g1.v3
      part: tail
      to: [-6, 2]
      expect:
          renders:
              g0.v0: { tail: [5, -3], head: [7, -12] }
              g0.v1: { tail: [5, -3], head: [8, 4] }
              g0.v2: { tail: [7, 9], head: [8, 4] }
              g0.v3: { tail: [-6, 2], head: [-4, -7] }
              g0.v4: { tail: [-6, 2], head: [-9, 6] }
              g0.v5: { tail: [5, -3], head: [10, -4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v3: { tail: [-6, 2], head: [-4, -7] }
    - do: drag
      name: g0.v4
      part: tail
      to: [-2, 3]
      expect:
          renders:
              g0.v0: { tail: [5, -3], head: [7, -12] }
              g0.v1: { tail: [5, -3], head: [8, 4] }
              g0.v2: { tail: [7, 9], head: [8, 4] }
              g0.v3: { tail: [-2, 3], head: [0, -6] }
              g0.v4: { tail: [-2, 3], head: [-9, 6] }
              g0.v5: { tail: [5, -3], head: [10, -4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v4: { tail: [-2, 3], head: [-9, 6] }
    - do: drag
      name: g1.v4
      part: head
      to: [2, 0]
      expect:
          renders:
              g0.v0: { tail: [5, -3], head: [7, -12] }
              g0.v1: { tail: [5, -3], head: [8, 4] }
              g0.v2: { tail: [7, 9], head: [8, 4] }
              g0.v3: { tail: [-2, 3], head: [0, -6] }
              g0.v4: { tail: [-2, 3], head: [2, 0] }
              g0.v5: { tail: [5, -3], head: [10, -4] }
              g0.v6: { tail: [1, 3], head: [6, 2] }
              g1.v4: { tail: [-2, 3], head: [2, 0] }
    - do: drag
      name: g0.v5
      part: head
      to: [-9, -8]
      expect:
          renders:
              g0.v0: { tail: [5, -3], head: [7, -12] }
              g0.v1: { tail: [5, -3], head: [8, 4] }
              g0.v2: { tail: [7, 9], head: [8, 4] }
              g0.v3: { tail: [-2, 3], head: [0, -6] }
              g0.v4: { tail: [-2, 3], head: [2, 0] }
              g0.v5: { tail: [5, -3], head: [-9, -8] }
              g0.v6: { tail: [20, 7], head: [6, 2] }
              g1.v5: { tail: [5, -3], head: [-9, -8] }
    - do: drag
      name: g1.v5
      part: tail
      to: [3, 7]
      expect:
          renders:
              g0.v0: { tail: [3, 7], head: [5, -2] }
              g0.v1: { tail: [3, 7], head: [8, 4] }
              g0.v2: { tail: [7, 9], head: [8, 4] }
              g0.v3: { tail: [-2, 3], head: [0, -6] }
              g0.v4: { tail: [-2, 3], head: [2, 0] }
              g0.v5: { tail: [3, 7], head: [-9, -8] }
              g0.v6: { tail: [18, 17], head: [6, 2] }
              g1.v5: { tail: [3, 7], head: [-9, -8] }
    - do: drag
      name: g0.v6
      part: tail
      to: [8, -7]
      expect:
          renders:
              g0.v0: { tail: [3, 7], head: [5, -2] }
              g0.v1: { tail: [3, 7], head: [8, 4] }
              g0.v2: { tail: [7, 9], head: [8, 4] }
              g0.v3: { tail: [-2, 3], head: [0, -6] }
              g0.v4: { tail: [-2, 3], head: [2, 0] }
              g0.v5: { tail: [3, 7], head: [1, 16] }
              g0.v6: { tail: [8, -7], head: [6, 2] }
              g1.v6: { tail: [8, -7], head: [6, 2] }
    - do: drag
      name: g1.v6
      part: head
      to: [9, -5]
      expect:
          renders:
              g0.v0: { tail: [3, 7], head: [5, -2] }
              g0.v1: { tail: [3, 7], head: [8, 4] }
              g0.v2: { tail: [7, 9], head: [8, 4] }
              g0.v3: { tail: [-2, 3], head: [0, -6] }
              g0.v4: { tail: [-2, 3], head: [2, 0] }
              g0.v5: { tail: [3, 7], head: [4, 9] }
              g0.v6: { tail: [8, -7], head: [9, -5] }
              g1.v6: { tail: [8, -7], head: [9, -5] }
```

```yaml case
name: along a chain of extends of a boolean each link's own comparison setting wins
doenetML: |
    <boolean name="b">x+x = 2x</boolean>
    <p><boolean name="b1" extend="$b" symbolicEquality/>|<boolean name="b2" extend="$b1" symbolicEquality="false"/>|<boolean name="b3" extend="$b2" symbolicEquality="true"/>|<boolean name="b4" extend="$b1" simplifyOnCompare/>|<boolean name="b5" extend="$b4" simplifyOnCompare="false"/>|<boolean name="b6" extend="$b5" simplifyOnCompare="true"/></p>
expect: { shows: "true false|true|false|true|false|true" }
```

```yaml case
name: displayWithCommas written on an extend of a repeat replaces the source's
doenetML: |
    <p><repeatForSequence name="r" to="3" valueName="v"><number>$v</number></repeatForSequence></p>
    <p><repeatForSequence extend="$r" displayWithCommas="false" /></p>
expect: { shows: "1, 2, 3 123" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: an error, and the items keep their commas"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
name: a reference to a label, and an extend, don't take its for, and one written on the extend applies
doenetML: <setup><label name="l" for="$mi">L</label></setup><p>$l <label extend="$l"/></p><p><label extend="$l" for="$ti"/></p><mathInput name="mi"/><textInput name="ti"/>
expect: { shows: "L L L [] []", accessibility: [{ level: 1, marks: <mathInput }] }
```

```yaml case
name: display settings written on an extend, of a number or of a property and along a chain of extends, win over the ones taken, which follow an input
doenetML: |
    <mathInput name="k" prefill="4"/><setup><number name="n" displayDigits="$k">1.234567</number><point name="P" displayDigits="4">(1.23456,2)</point>
    <math extend="$P.x" name="c"/><math extend="$c" name="e" displayDecimals="1"/></setup>
    <p name="p">$n|<number extend="$n" displayDigits="5"/>|<number extend="$n"/>|<number extend="$n" displayDecimals="1"/></p>
    <p name="q">$c|<math extend="$P.x" displayDigits="5"/>|<math extend="$P.x" displayDecimals="1"/>|<math extend="$c" displayDigits="5"/>|$e|<math extend="$c"/>|<math extend="$e"/></p>
expect: { showsOf: [{ name: p, shows: "1.235|1.2346|1.235|1.2" }, { name: q, shows: "1.235|1.2346|1.2|1.2346|1.2|1.235|1.2" }], diagnostics: [{ level: info, marks: 'displayDigits="$k"' }] }
steps:
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: p, shows: "1.2|1.2346|1.2|1.2" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "displayDigits=\"$k\""'
    cells:
        ref: "#3494"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$k\""'
```

```yaml case
principle: [INHERITANCE-1.6, INHERITANCE-2.4]
name: an extend of a list takes the attributes written on the list that it doesn't write, through a path decided as the document runs too, and an extend of a point as a list takes the point's; fixed="false" on it can't unfix the list
doenetML: |
    <booleanInput name="h" prefill="true"/><mathInput name="i" prefill="1"/>
    <setup>
        <list name="ml" type="math" displayDigits="5" hide fixed>1.23456789 2</list>
        <list name="md" type="math" disabled styleNumber="2">1 2</list>
        <point name="P" hide disabled styleNumber="3">(1,2)</point>
        <repeat for="1" name="r"><list name="ml" type="math" hide="$h" fixed displayDigits="2">1.2345 2</list></repeat>
        <repeatForSequence length="2" name="r2" indexName="k"><list name="ml" type="math" hide="$k=1" fixed="$k=1" displayDigits="$k+1">1.2345 2</list></repeatForSequence>
    </setup>
    <p name="p1"><list extend="$ml" name="e1"/>|<list extend="$ml" name="e2" hide="false" displayDigits="2" fixed="false"/>|<list copy="$ml" name="e3" hide="false"><math>7.123456</math></list></p>
    <p name="p2"><list extend="$md" name="e"/>|<list extend="$P" name="eP"/></p>
    <p name="p3"><list extend="$r[1].ml" name="f"/>|<list copy="$f" name="cf"/>|<list extend="$r2[$i].ml" name="f2"/></p>
    <p name="v">$e1.hidden $e1.fixed|$e2.hidden $e2.fixed|$e3.fixed|$e.disabled $e.styleNumber|$eP.hidden $eP.disabled $eP.styleNumber|$f.hidden $f.fixed|$cf.hidden $cf.fixed|$f2.hidden $f2.fixed</p>
expect:
    showsOf:
        - { name: p1, shows: "|1.2, 2|1.2346, 2, 7.1235" }
        - { name: p3, shows: "||" }
        - { name: v, shows: "true true|false true|true|true 2|true true 3|true true|true true|true true" }
    diagnostics:
        - { level: info, marks: '<list extend="$r2[$i].ml" name="f2"/>' }
steps:
    - do: setBoolean
      name: h
      value: false
      expect:
          showsOf:
              - { name: p3, shows: "1.2, 2|1.2, 2|" }
              - { name: v, shows: "true true|false true|true|true 2|true true 3|false true|false true|true true" }
    - do: typeMath
      name: i
      value: "2"
      expect:
          showsOf:
              - { name: p3, shows: "1.2, 2|1.2, 2|1.23, 2" }
              - { name: v, shows: "true true|false true|true|true 2|true true 3|false true|false true|false false" }
    - do: typeMath
      name: i
      value: "1"
      expect:
          showsOf:
              - { name: p3, shows: "1.2, 2|1.2, 2|" }
              - { name: v, shows: "true true|false true|true|true 2|true true 3|false true|false true|true true" }
expectedFailures:
    js:
        ref: "#3204, #3949"
        reason: "fixed=\"false\" on the extend of a fixed list reports false; no info at load where a reader could cause it"
        fails:
            - 'after the load: v shows'
            - 'after step 1 (setBoolean): v shows'
            - 'after step 2 (typeMath): v shows'
            - 'after step 3 (typeMath): v shows'
            - 'no info at "<list extend=\"$r2[$i].ml\" name=\"f2\"/>"'
    cells:
        ref: "#3212, #4597, #4747"
        reason: "disabled on a list or a point is refused, an accepted divergence (#3212); a list made from a point doesn't take the point's attributes"
        fails:
            - 'after the load: v shows'
            - 'after step 1 (setBoolean): v shows'
            - 'after step 2 (typeMath): v shows'
            - 'after step 3 (typeMath): v shows'
            - 'unexpected error cells-unsupported-attribute at "disabled"'
```

```yaml case
name: along a chain of extends each link's own displayBlanks wins
doenetML: |
    <p name="p"><math name="a" displayBlanks="false">2+()+5</math>|<math name="b" extend="$a"/>|<math name="c" extend="$b" displayBlanks="true"/>|<math name="d" extend="$c"/>|<math extend="$d" displayBlanks="false"/></p>
expect: { showsOf: [{ name: p, shows: "2 + + 5|2 + + 5|2 + ＿ + 5|2 + ＿ + 5|2 + + 5" }] }
```

```yaml case
name: digits and decimals written on a tag made from a line, its points, a point of it or a coordinate are the tag's own, and what is read from the tag has them
doenetML: |
    <graph><line name="l" through="(3.92639372,9.8293629453) (0.9060742037,32.93520806203104)" displayDigits="2"/><line name="k" extend="$l" displayDecimals="4"/></graph>
    <p name="a">$l.points[1].coords|$l.points[1].x|$l.points[1].xs[2]|$l.points[1]|$l.points</p>
    <p name="b"><math extend="$l.points[1].coords" displayDecimals="4"/>|<number extend="$l.points[1].x" displayDecimals="4"/>|<number extend="$l.points[1].xs[2]" displayDecimals="4"/>|<point extend="$l.points[1]" displayDecimals="4"/>|<list extend="$l.points" displayDecimals="4"/></p>
    <p name="c">$k.points[1].coords|$k.points[1].x|$k.points[1].xs[2]|$k.points[1]|$k.points|$k.latex</p>
expect: { showsOf: [{ name: a, shows: "(3.9, 9.8)|3.9|9.8|(3.9, 9.8)|(3.9, 9.8), (0.91, 33)" }, { name: b, shows: "(3.9264, 9.8294)|3.9264|9.8294|(3.9264, 9.8294)|(3.9264, 9.8294), (0.9061, 32.9352)" }, { name: c, shows: "(3.9264, 9.8294)|3.9264|9.8294|(3.9264, 9.8294)|(3.9264, 9.8294), (0.9061, 32.9352)|0 = -23.1058 x - 3.0203 y + 120.4105" }] }
```

```yaml case
name: a math's extend has its simplify, one written on it is its own, and a math named in either is as it is written
doenetML: |
    <math name="m" simplify><math name="s">x</math>+x</math>
    <p name="p">$m|<math name="m1" extend="$m"/>|<math name="m2" extend="$m" simplify="false"/></p>
    <p name="q">$m1.s|$m2.s|<math extend="$m1.s"/>|<math extend="$m2.s"/></p>
expect: { showsOf: [{ name: p, shows: "2 x|2 x|x + x" }, { name: q, shows: "x|x|x|x" }] }
```

### REFERENCES-2.5: writing either spelling of an attribute that has two replaces both of the source's

**Rule.** When an attribute has another spelling (`displayDigits`/`displayDecimals`,
`variable`/`variables`, `derivVariable`/`derivVariables`), writing either one on an extend replaces
both of the source's.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" displayDecimals="1">1.23456</math><p><math extend="$m" displayDigits="3"/></p>` | shows `1.2 1.23`, the extend by `displayDigits` alone |

**Related.** REFERENCES-1.5, COPIES-2.3.

**Status.** Holds.

**Cases.**

```yaml case
name: either spelling of an attribute replaces both of the source's
doenetML: <math name="m" displayDecimals="1">1.23456</math><p><math extend="$m" displayDigits="3"/></p>
expect: { shows: 1.2 1.23 }
```

```yaml case
name: either spelling written on an extend of a number replaces both of the source's
doenetML: <p><number name="a" displayDecimals="3">5.4285023408250342</number>|<number extend="$a" displayDigits="2"/>|<number name="b" displayDigits="12">234234823.34235235324</number>|<number extend="$b" displayDecimals="0"/></p>
expect: { shows: "5.429|5.4|234234823.342|234234823" }
```

```yaml case
name: displayDecimals written on an extend of a math replaces its displayDigits
doenetML: <p><math name="n" displayDigits="5">1.23456</math>|<math extend="$n" displayDecimals="1"/></p>
expect: { shows: "1.2346|1.2" }
```

### REFERENCES-1.6: children written inside an extend come after the source's

**Rule.** Children written inside the extend of a container (REFERENCES-1.9) come after the
source's, and are the extend's own; a name among them is reached through the extend's name. A child
is read as it would be written inside the tag on its own. The extend's own children don't change when
the source's do: a point added inside an extend of a graph, and moved by the reader, keeps its place
when a conditional in the source shows another case.

**Examples.**
| Written | Result |
|---|---|
| `<p name="p">a<text name="t">x</text></p><p name="pe" extend="$p">b</p><p>$pe.t</p>` | shows `ax axb x` |
| `<group name="g"><text>a</text></group><p><group extend="$g"><text>b</text></group></p>` | shows `a ab` |
| `<list name="l">1 2</list><p><list name="e" extend="$l">3 4</list></p><p>$l.numItems $e.numItems</p>` | shows `1, 2 1, 2, 3, 4 2 4` |

**Exceptions.** A child a tag takes only one of, such as a `<label>` or `<title>`: REFERENCES-1.7.
Children inside the extend of a value or an object: REFERENCES-1.9. On a copy: COPIES-1.10.

**Related.** REFERENCES-1.7, REFERENCES-1.9, REFERENCES-1.10, COPIES-1.10, PLACEMENT-1.2.

**Status.** Known violations: #2594 (a `<function>`'s formula written as a reference to a `<group>`
isn't recognized as its formula), #5033 (the cells core: in an extend of a container, a copy written
in a repeat or a conditional shows the child written in it twice), #5513 (the cells core: a child
added to an extended group is doubled, or refused by reference).

**Cases.**

```yaml case
name: an extend of a container shows a copy in a repeat or a conditional in it, with the child written in the copy, once
principle: REFERENCES-1.9
doenetML: |
    <section name="s"><p name="a">x</p><repeatForSequence to="1"><p copy="$a">y</p></repeatForSequence><conditionalContent condition="true"><p copy="$a">z</p></conditionalContent></section>
    <section name="e" extend="$s"/><group name="g"><p name="b">x</p><repeat for="1"><p copyWithState="$b">y</p></repeat></group><group extend="$g"/>
expect: { shows: "x xy xz x xy xz x xy x xy" }
expectedFailures:
    cells:
        ref: "#5033"
        reason: "the child written in the copy shows twice in the extend"
        fails:
            - "after the load: shows"
```

```yaml case
name: children inside a paragraph's extend come after the source's, and are reached through its name
doenetML: <p name="p">a<text name="t">x</text></p><p name="pe" extend="$p">b</p><p>$pe.t</p>
expect: { shows: ax axb x }
```

```yaml case
name: children inside a group's extend come after the source's
doenetML: <group name="g"><text>a</text></group><p><group extend="$g"><text>b</text></group></p>
expect: { shows: a ab }
```

```yaml case
name: entries inside a list's extend come after the source's, and are its own
doenetML: <list name="l">1 2</list><p><list name="e" extend="$l">3 4</list></p><p>$l.numItems $e.numItems</p>
expect: { shows: "1, 2 1, 2, 3, 4 2 4" }
```

```yaml case
name: a vector added inside a graph's extend is there alone, and the graph's point is dragged through either
doenetML: |
    <graph name="g1"><point name="P">(1,2)</point></graph>
    <graph name="g2" extend="$g1"><vector name="v">(4,5)</vector></graph>
    <p name="p"><math extend="$P"/> <math extend="$g2.P"/> <math extend="$v"/></p>
expect:
    shows: "[graph: point] [graph: point, vector] (1, 2) (1, 2) (4, 5)"
    renders: { g2.P: { coords: [1, 2] }, v: { tail: [0, 0], head: [4, 5] } }
steps:
    - { do: drag, name: P, to: [3, 5], expect: { showsOf: [{ name: p, shows: "(3, 5) (3, 5) (4, 5)" }], renders: { g2.P: { coords: [3, 5] } } } }
    - { do: drag, name: v, part: head, to: [8, 7], expect: { showsOf: [{ name: p, shows: "(3, 5) (3, 5) (8, 7)" }] } }
    - { do: drag, name: g2.P, to: [2, 1], expect: { showsOf: [{ name: p, shows: "(2, 1) (2, 1) (8, 7)" }], renders: { P: { coords: [2, 1] } } } }
```

```yaml case
name: a vector added inside a group's extend is there alone, and the group's point is dragged through either
doenetML: |
    <graph><group name="g1"><point name="P">(1,2)</point></group></graph>
    <graph><group name="g2" extend="$g1"><vector name="v">(4,5)</vector></group></graph>
    <p name="p"><math extend="$P"/> <math extend="$g2.P"/> <math extend="$v"/></p>
expect:
    shows: "[graph: point] [graph: point, vector] (1, 2) (1, 2) (4, 5)"
steps:
    - { do: drag, name: P, to: [3, 5], expect: { showsOf: [{ name: p, shows: "(3, 5) (3, 5) (4, 5)" }], renders: { g2.P: { coords: [3, 5] } } } }
    - { do: drag, name: v, part: head, to: [8, 7], expect: { showsOf: [{ name: p, shows: "(3, 5) (3, 5) (8, 7)" }] } }
    - { do: drag, name: g2.P, to: [2, 1], expect: { showsOf: [{ name: p, shows: "(2, 1) (2, 1) (8, 7)" }], renders: { P: { coords: [2, 1] } } } }
```

```yaml case
name: a child added inside an extend is shared with an extend of the group holding that extend, dragged from either
doenetML: |
    <group name="h1"><graph name="g"><point name="P">(1,2)</point></graph><graph name="g2" extend="$g"><vector name="v">(4,5)</vector></graph></group>
    <group name="h2" extend="$h1"/>
expect:
    shows: "[graph: point] [graph: point, vector] [graph: point] [graph: point, vector]"
    renders: { h2.g.P: { coords: [1, 2] }, h2.g2.P: { coords: [1, 2] }, h2.g2.v: { tail: [0, 0], head: [4, 5] } }
steps:
    - { do: drag, name: P, to: [3, 5], expect: { renders: { g2.P: { coords: [3, 5] }, h2.g.P: { coords: [3, 5] }, h2.g2.P: { coords: [3, 5] } } } }
    - { do: drag, name: v, part: whole, to: [[-2, 6], [2, 11]], expect: { renders: { v: { tail: [-2, 6], head: [2, 11] }, h2.g2.v: { tail: [-2, 6], head: [2, 11] } } } }
    - { do: drag, name: h2.g2.P, to: [-9, -8], expect: { renders: { P: { coords: [-9, -8] }, g2.P: { coords: [-9, -8] }, h2.g.P: { coords: [-9, -8] } } } }
    - { do: drag, name: h2.g2.v, part: head, to: [-9, 6], expect: { renders: { v: { tail: [-2, 6], head: [-9, 6] }, h2.g2.v: { tail: [-2, 6], head: [-9, 6] } } } }
```

```yaml case
name: children added at each level of extends of groups in groups read each other and what is beside them, and move together
doenetML: |
    <group name="h0">
      <group name="h1"><graph name="g"><point name="P">(1,2)</point></graph><graph name="g2" extend="$g"><vector name="v">(4,5)</vector></graph><graph name="g3" extend="$g2"><circle name="c" center="$g.P" radius="1"/><circle name="d" radius="1"/></graph></group>
      <group name="h2" extend="$h1"><graph name="g4" extend="$g3"><lineSegment name="s" endpoints="$g4.d.center $g.P"/></graph></group>
    </group>
    <group name="h3" extend="$h0"><graph name="g5" extend="$h2.g4"><vector name="w" tail="$g5.s.endpoints[1]" head="$h3.v.head"/></graph></group>
expect:
    renders: { h2.g3.c: { center: [1, 2] }, h3.h2.g4.s: { endpoints: [[0, 0], [1, 2]] }, h3.g5.P: { coords: [1, 2] }, h3.g5.c: { center: [1, 2] }, h3.g5.w: { tail: [0, 0], head: [4, 5] } }
steps:
    - { do: drag, name: h1.g.P, to: [3, 5], expect: { renders: { h2.g3.c: { center: [3, 5] }, h3.h2.g4.s: { endpoints: [[0, 0], [3, 5]] }, h3.g5.P: { coords: [3, 5] }, h3.g5.c: { center: [3, 5] } } } }
    - { do: drag, name: h1.g2.v, part: head, to: [5, 1], expect: { renders: { h3.h2.g4.v: { tail: [0, 0], head: [5, 1] }, h3.g5.w: { tail: [0, 0], head: [5, 1] } } } }
    - { do: drag, name: h1.g3.d, to: [-6, 2], expect: { renders: { h2.g4.s: { endpoints: [[-6, 2], [3, 5]] }, h3.g5.d: { center: [-6, 2] }, h3.g5.w: { tail: [-6, 2], head: [5, 1] } } } }
```

```yaml case
name: a child added to the extend of a graph each case has its own of stays with the graph of the case shown
principle: REFERENCES-1.1
doenetML: |
    <mathInput name="n" prefill="1"/>
    <conditionalContent name="cc"><case condition="$n > 1"><graph name="g1"><point name="P">(3,4)</point></graph></case><else><graph name="g1"><point name="P">(5,6)</point></graph></else></conditionalContent>
    <graph name="g2" extend="$cc.g1"><point name="Q">(7,8)</point></graph>
    <p name="p"><point extend="$cc.g1.P"/> <point extend="$g2.P"/> <point extend="$g2.Q"/></p>
expect: { shows: "[1] [graph: point] [graph: point, point] (5, 6) (5, 6) (7, 8)" }
steps:
    - { do: drag, name: cc.g1.P, to: [10, 9], expect: { showsOf: [{ name: p, shows: "(10, 9) (10, 9) (7, 8)" }] } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] [graph: point] [graph: point, point] (3, 4) (3, 4) (7, 8)" } }
    - { do: drag, name: cc.g1.P, to: [6, 1], expect: { showsOf: [{ name: p, shows: "(6, 1) (6, 1) (7, 8)" }] } }
    - { do: drag, name: g2.Q, to: [9, 3], expect: { showsOf: [{ name: p, shows: "(6, 1) (6, 1) (9, 3)" }], renders: { g2.Q: { coords: [9, 3] } } } }
expectedFailures:
    cells:
        ref: "#4898"
        reason: "a graph made from a graph each case names holds that graph, nested in it"
        fails:
            - 'after the load: shows'
            - 'after step 2 (typeMath): shows'
            - "after the load: unexpected error cells-unsupported at \"<graph name=\\\"g2\\\" extend=\\\"$cc.g1\\\"><point name=\\\"Q\\\">(7,8)</point></graph>\""
            - "after the load: unexpected error doenet-e0106 at \"$g2.P\""
            - "after step 1 (drag): p shows \"( 10, 9 ) ＿⟦e0106⟧ ＿\", expected \"(10, 9) (10, 9) (7, 8)\""
            - "after step 1 (drag): unexpected error cells-unsupported at \"<graph name=\\\"g2\\\" extend=\\\"$cc.g1\\\"><point name=\\\"Q\\\">(7,8)</point></graph>\""
            - "after step 1 (drag): unexpected error doenet-e0106 at \"$g2.P\""
            - "after step 2 (typeMath): unexpected error cells-unsupported at \"<graph name=\\\"g2\\\" extend=\\\"$cc.g1\\\"><point name=\\\"Q\\\">(7,8)</point></graph>\""
            - "after step 2 (typeMath): unexpected error doenet-e0106 at \"$g2.P\""
            - "after step 3 (drag): p shows \"( 6, 1 ) ＿⟦e0106⟧ ＿\", expected \"(6, 1) (6, 1) (7, 8)\""
            - "after step 3 (drag): unexpected error cells-unsupported at \"<graph name=\\\"g2\\\" extend=\\\"$cc.g1\\\"><point name=\\\"Q\\\">(7,8)</point></graph>\""
            - "after step 3 (drag): unexpected error doenet-e0106 at \"$g2.P\""
            - "after step 4 (drag): Error: \"g2.Q\" does not resolve: notFound"
```

```yaml case
name: a point extending the vertex an input picks, with a label of its own naming the index, follows it; while no vertex is picked, the point and its label are missing
principle: REFERENCES-1.1
doenetML: |
    <mathInput name="i" prefill="1"/>
    <graph><rectangle name="r" width="4" height="6" center="(3,5)"/><point name="P" extend="$r.vertices[$i]"><label><m>V_$i</m></label></point></graph>
    <p name="p">$P|<point extend="$P"/>|<label extend="$P.label"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2)|(1, 2)|V_1" }], renders: { P: { coords: [1, 2] } }, diagnostics: [{ level: info, marks: '<point name="P" extend="$r.vertices[$i]"><label><m>V_$i</m></label></point>', code: doenet-i0054 }] }
steps:
    - { do: typeMath, name: i, value: "2", expect: { showsOf: [{ name: p, shows: "(5, 2)|(5, 2)|V_2" }], renders: { P: { coords: [5, 2] } } } }
    - { do: typeMath, name: i, value: "", expect: { showsOf: [{ name: p, shows: "＿|＿|＿" }] } }
    - { do: typeMath, name: i, value: "3", expect: { showsOf: [{ name: p, shows: "(5, 8)|(5, 8)|V_3" }], renders: { P: { coords: [5, 8] } } } }
expectedFailures:
    js:
        ref: "#3235, #2852, #3949"
        reason: "a missing point is the origin with an empty label where it is read, with its info twice, and an info that the property isn't found is at the point once an index names one again; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 2 (typeMath): p shows'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "<point name=\"P\" extend=\"$r.vertices[$i]\"><label><m>V_$i</m></label></point>"'
            - 'no info at "<point name=\"P\" extend=\"$r.vertices[$i]\"><label><m>V_$i</m></label></point>"'
    cells:
        ref: "#4902"
        reason: "a label made from a missing point's is that point's label"
        fails:
            - 'after step 2 (typeMath): p shows'
```

```yaml case
name: an extend of a list given entries is linked with its source both ways, counts its own entries too, and a name after it is the source's, through a reload
doenetML: |
    <mathInput name="mi">$e[1]</mathInput> <mathInput name="mi2">$l.h</mathInput>
    <p name="p"><list name="l" type="math"><math name="h">1</math> 2</list>|<list name="e" extend="$l">3 4</list>|$l.numItems $e.numItems|$e.h</p>
    <p name="q"><list name="u">1 2</list>|<list name="v" extend="$u">3 4</list>|$v.numItems</p>
expect: { showsOf: [{ name: p, shows: "1, 2|1, 2, 3, 4|2 4|1" }, { name: q, shows: "1, 2|1, 2, 3, 4|4" }] }
steps:
    - { do: typeMath, name: mi, value: "7", expect: { showsOf: [{ name: p, shows: "7, 2|7, 2, 3, 4|2 4|7" }] } }
    - { do: typeMath, name: mi2, value: "9", expect: { showsOf: [{ name: p, shows: "9, 2|9, 2, 3, 4|2 4|9" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "9, 2|9, 2, 3, 4|2 4|9" }] } }
```

```yaml case
name: content added in an extend of a section, a paragraph, a graph or a group comes after the source's, still linked, and is reached through the extend's name
principle: REFERENCES-1.9
doenetML: |
    <section name="s"><title>Old</title><p><text name="t">a</text></p></section><section name="s2" extend="$s"><title>New</title><p name="added">b</p></section>
    <p name="p">c$t</p><p name="p2" extend="$p">d</p>
    <graph name="g"><point name="P">(1,2)</point></graph><graph name="g2" extend="$g"><point name="Q">(3,4)</point></graph>
    <group name="gr"><math name="m">1</math></group> <group name="gr2" extend="$gr"><math name="k">2</math></group>
    <p name="q">$gr2|$gr2.k|$s.title|$s2.title|$g2.Q</p>
    <p name="r" extend="$s2.added"/><updateValue name="u" target="$t" newValue="z"/><updateValue name="v" target="$m" newValue="5"/>
expect:
    showsOf: [{ name: s2, shows: "New a b" }, { name: p2, shows: "cad" }, { name: r, shows: "b" }, { name: q, shows: "1 2|2|Old|New|(3, 4)" }]
    renders: { g2.P: { kind: point, coords: [1, 2] }, g2.Q: { kind: point, coords: [3, 4] } }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: s2, shows: "New z b" }, { name: p2, shows: "czd" }] } }
    - { do: click, name: v, expect: { showsOf: [{ name: q, shows: "5 2|2|Old|New|(3, 4)" }] } }
    - { do: drag, name: g.P, to: [5, 6], expect: { renders: { g2.P: { coords: [5, 6] }, g2.Q: { coords: [3, 4] } } } }
```

```yaml case
name: a value added in an extend of a chart is read as the chart's own are, a number one more and a boolean a type mix, an error at it, through a reload
principle: VALUES-1.4
doenetML: |
    <setup><boolean name="b">true</boolean><number name="n">7</number></setup>
    <chart name="c" type="line"><shortDescription>A</shortDescription>1 <number name="w">2</number></chart>
    <chart name="c2" extend="$c">$n</chart><chart name="c3" extend="$c">$b</chart>
    <p name="p">$c.values|$c2.values</p><updateValue name="u" target="$w" newValue="5"/>
expect:
    showsOf: [{ name: p, shows: "1, 2|1, 2, 7" }]
    diagnostics: &d [{ level: error, marks: $b, quotes: [$b] }]
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "1, 5|1, 5, 7" }], diagnostics: *d } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "1, 5|1, 5, 7" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
name: a point added inside an extend of a graph, moved by the reader, keeps its place when a conditional in the source shows another case
principle: SAVING-2.1
doenetML: |
    <booleanInput name="b"/>
    <graph name="g"><conditionalContent><case condition="$b"><point>(1,1)</point></case><else><circle/></else></conditionalContent></graph>
    <graph name="h" extend="$g"><point name="P">(3,4)</point></graph>
expect: { renders: { h.P: { coords: [3, 4] } } }
steps:
    - { do: drag, name: h.P, to: [5, 6], expect: { renders: { h.P: { coords: [5, 6] } } } }
    - { do: setBoolean, name: b, value: true, expect: { renders: { h.P: { coords: [5, 6] } } } }
    - { do: reload, expect: { renders: { h.P: { coords: [5, 6] } } } }
```

```yaml case
name: children written inside an extend of a group, in an option or a repeat's template, come after the group's, by reference too
principle: [REFERENCES-1.2, NAMES-1.7]
doenetML: |
    <setup><group name="g"><math>1</math></group></setup>
    <p name="p"><select name="s"><option><group extend="$g"><math>5</math></group></option></select>|$s</p>
    <p name="q"><select name="t"><option><group><group extend="$g"><number>5</number></group></group></option></select></p>
    <p name="r"><repeat name="u" for="1"><group extend="$g"><math>5</math></group></repeat></p><p name="v">$u</p>
expect: { showsOf: [{ name: p, shows: "1 5|1 5" }, { name: q, shows: 1 5 }, { name: r, shows: 1 5 }, { name: v, shows: 1 5 }] }
expectedFailures:
    cells:
        ref: "#5513"
        reason: "a reference to the select is refused, and one to the repeat has the child twice"
        fails:
            - 'after the load: p shows'
            - 'after the load: v shows'
            - 'unexpected error cells-uncopyable-type at "$s"'
```

### REFERENCES-1.7: of a child a tag uses only one of, the last written wins

**Rule.** A component uses only one `<label>`, `<title>` or `<shortDescription>` (a `<table>`'s
and a `<document>`'s `<title>` included), a `<figure>` one `<caption>`, an `<award>` one `<when>`.
A `<matrix>` given by a `<math>` uses one, and a `<graph>` one `<xLabel>` and one `<yLabel>`. When
more than one is written, the last is used, and there is an info at each one that isn't: writing
another is a standard way to replace the one before it, so it isn't the warning DIAGNOSTICS-2.1 gives
what is ignored. The info is for one that is replaced whatever the values are. One that a later one
replaces only while a value says so, a second `<title>` in a `<conditionalContent>`, or in a repeat whose
count a value decides, has none: replacing it is the point of writing it. Children written inside an `extend` come after the source's (REFERENCES-1.6), so one
written there replaces the source's, and one written in a `copy` does too (COPIES-1.10, COPIES-1.11):
neither gives an info. A `<legend>` takes one `<label>` per item, and is not such a child.

**Examples.**
| Written | Result |
|---|---|
| `<point name="P"><label>A</label><label>B</label>(1,2)</point><p>$P.label</p>` | shows `(1, 2) B`, with an info at `<label>A</label>` |
| `<graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"><label>B</label></point></graph><p>$P.label $Q.label</p>` | shows `[graph] A B` |
| `<hint name="h"><title>A</title><title>B</title><p>x</p></hint><p>$h.title</p>` | shows `B B`: the closed hint shows its title |
| `<graph name="g"><shortDescription>A</shortDescription><shortDescription>B</shortDescription></graph><p>$g.shortDescription</p>` | shows `[graph] B` |
| `<section name="s"><title>Old</title><p>x</p></section><section name="s2" extend="$s"><title>New</title></section><p>$s.title $s2.title</p>` | shows `Old x New x Old New` |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when><when>$mi = y</when></award></answer><p>$a.creditAchieved</p>` | type `y` in `mi`, submit `a`: `[answer] 1` |
| `<table name="t"><title>A</title><title>B</title><tabular><row><cell>1</cell></row></tabular></table><p>$t.title</p>` | shows `B 1 B` |
| `<table name="t"><title>Old</title><tabular><row><cell>1</cell></row></tabular></table><table name="t2" extend="$t"><title>New</title></table><p>$t.title $t2.title</p>` | shows `Old 1 New 1 Old New` |
| `<figure name="f"><caption>A</caption><caption>B</caption><p>x</p></figure><p>$f.caption</p>` | shows `x Figure 1: B B` |
| `<matrix name="M"><math format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math format="latex">\begin{bmatrix}5 & 6\\7 & 8\end{bmatrix}</math></matrix>` | shows the matrix `[[5, 6], [7, 8]]`, with an info at the first `<math>` (today a warning at the `<matrix>`, `w0194`) |

**Related.** REFERENCES-1.6, COPIES-1.10, COPIES-1.11.

**Status.** Known violations: #2580 (an `<award>` uses its first `<when>`), #3245 (a `<table>`,
`<figure>` and `<document>` take their first `<title>`/`<caption>`), #5443, #5444 (neither core
gives the info at one that isn't used; two `<math>`s in a `<matrix>` give a warning at it).

**Cases.**

```yaml case
name: of two labels, the last is used
doenetML: <point name="P"><label>A</label><label>B</label>(1,2)</point><p>$P.label</p>
expect: { shows: "(1, 2) B", diagnostics: [{ level: info, marks: "<label>A</label>" }] }
expectedFailures:
    js:
        ref: "#5443"
        reason: "no info"
        fails:
            - 'after the load: no info at "<label>A</label>"'
    cells:
        ref: "#5444"
        reason: "no info"
        fails:
            - 'after the load: no info at "<label>A</label>"'
```

```yaml case
name: a title that a later one replaces only while a condition holds, or while a repeat has a copy, has no info
doenetML: |
    <booleanInput name="b"/><number name="n">0</number><updateValue name="u" target="$n" newValue="1"/>
    <hint name="h"><title>A</title><conditionalContent condition="$b"><title>B</title></conditionalContent><p>x</p></hint>
    <section name="k"><title>C</title><repeatForSequence length="$n"><title>D</title></repeatForSequence><p>y</p></section>
expect: { showsOf: [{ name: h, shows: A }, { name: k, shows: C y }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: h, shows: B }] } }
    - { do: click, name: u, expect: { showsOf: [{ name: k, shows: D y }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: h, shows: A }] } }
```

```yaml case
name: a title that one of two cases replaces whichever is shown has an info
doenetML: |
    <booleanInput name="b"/>
    <hint name="h"><title>A</title><conditionalContent><case condition="$b"><title>B</title></case><else><title>C</title></else></conditionalContent><p>x</p></hint>
expect:
    showsOf: [{ name: h, shows: C }]
    diagnostics: [{ level: info, marks: "<title>A</title>" }]
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: h, shows: B }] } }
expectedFailures:
    js:
        ref: "#5443"
        reason: "no info"
        fails:
            - 'no info at "<title>A</title>"'
    cells:
        ref: "#5444"
        reason: "no info"
        fails:
            - 'no info at "<title>A</title>"'
```

```yaml case
name: a label written inside an extend replaces the source's
doenetML: <graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"><label>B</label></point></graph><p>$P.label $Q.label</p>
expect: { shows: "[graph] A B" }
```

```yaml case
name: of two titles, the last is used
doenetML: <hint name="h"><title>A</title><title>B</title><p>x</p></hint><p>$h.title</p>
expect: { shows: B B, diagnostics: [{ level: info, marks: "<title>A</title>" }] }
expectedFailures:
    js:
        ref: "#5443"
        reason: "no info"
        fails:
            - 'after the load: no info at "<title>A</title>"'
    cells:
        ref: "#5444"
        reason: "no info"
        fails:
            - 'after the load: no info at "<title>A</title>"'
```

```yaml case
name: of two short descriptions, the last is used
doenetML: <graph name="g"><shortDescription>A</shortDescription><shortDescription>B</shortDescription></graph><p>$g.shortDescription</p>
expect: { shows: "[graph] B", diagnostics: [{ level: info, marks: "<shortDescription>A</shortDescription>" }] }
expectedFailures:
    js:
        ref: "#5443"
        reason: "no info"
        fails:
            - 'after the load: no info at "<shortDescription>A</shortDescription>"'
    cells:
        ref: "#5444"
        reason: "no info"
        fails:
            - 'after the load: no info at "<shortDescription>A</shortDescription>"'
```

```yaml case
name: a title written inside a section's extend replaces the source's
doenetML: <section name="s"><title>Old</title><p>x</p></section><section name="s2" extend="$s"><title>New</title></section><p>$s.title $s2.title</p>
expect: { shows: Old x New x Old New }
```

```yaml case
name: of two whens in an award, the last is used
doenetML: <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when><when>$mi = y</when></award></answer><p>$a.creditAchieved</p>
expect: { diagnostics: [{ level: info, marks: "<when>$mi = x</when>" }] }
steps:
    - do: typeMath
      name: mi
      value: y
      expect: {}
    - do: submit
      name: a
      expect:
          shows: "[answer] 1"
          diagnostics: [{ level: info, marks: "<when>$mi = x</when>" }]
expectedFailures:
    js:
        ref: "#2580, #5443"
        reason: "the first <when> is used, with a stray w0203 at each, and no info"
        fails:
            - 'no info at "<when>$mi = x</when>"'
            - 'unexpected warning doenet-w0203 at "<when>$mi = x</when>"'
            - 'unexpected warning doenet-w0203 at "<when>$mi = y</when>"'
            - "after step 2 (submit): shows"
    cells:
        ref: "#5444"
        reason: "no info"
        fails:
            - 'no info at "<when>$mi = x</when>"'
```

```yaml case
name: of two titles in a table, the last is used
doenetML: <table name="t"><title>A</title><title>B</title><tabular><row><cell>1</cell></row></tabular></table><p>$t.title</p>
expect:
    shows: B 1 B
    diagnostics: [{ level: info, marks: "<title>A</title>" }]
    renders:
        t: { heading: "Table 1: B", title: B }
expectedFailures:
    js:
        ref: "#3245, #5443"
        reason: "draws A in its heading, then the second title B, before its tabular; `$t.title` is A; no info"
        fails:
            - "after the load: shows"
            - "after the load: renders t: heading"
            - "after the load: renders t: title"
            - 'after the load: no info at "<title>A</title>"'
    cells:
        ref: "#5444"
        reason: "no info"
        fails:
            - 'after the load: no info at "<title>A</title>"'
```

```yaml case
name: a title written inside a table's extend replaces the source's
doenetML: <table name="t"><title>Old</title><tabular><row><cell>1</cell></row></tabular></table><table name="t2" extend="$t"><title>New</title></table><p>$t.title $t2.title</p>
expect:
    shows: Old 1 New 1 Old New
    renders:
        t: { heading: "Table 1: Old", title: Old }
        t2: { heading: "Table 2: New", title: New }
expectedFailures:
    js:
        ref: "#3245"
        reason: "the extend draws the source's title Old in its heading, then New after its tabular, and `$t2.title` is Old"
        fails:
            - "after the load: shows"
            - "after the load: renders t2: heading is"
            - "after the load: renders t2: title is"
```

```yaml case
name: of two captions in a figure, the last is used
doenetML: <figure name="f"><caption>A</caption><caption>B</caption><p>x</p></figure><p>$f.caption</p>
expect: { shows: "x Figure 1: B B", diagnostics: [{ level: info, marks: "<caption>A</caption>" }] }
expectedFailures:
    js:
        ref: "#3245, #5443"
        reason: "draws B, but `$f.caption` is A; no info"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<caption>A</caption>"'
    cells:
        ref: "#5444"
        reason: "no info"
        fails:
            - 'after the load: no info at "<caption>A</caption>"'
```

```yaml case
name: of two maths in a matrix, the last is used, with an info at the other
doenetML: <matrix name="M"><math format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math format="latex">\begin{bmatrix}5 & 6\\7 & 8\end{bmatrix}</math></matrix>
expect:
    shows: \begin{bmatrix} 5 & 6 \ 7 & 8 \end{bmatrix}
    diagnostics:
        - level: info
          marks: <math format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math>
expectedFailures:
    js:
        ref: "#5443"
        reason: "a warning at the matrix"
        fails:
            - 'after the load: no info at "<math format=\"latex\">\\begin{bmatrix}1 & 2\\\\3 & 4\\end{bmatrix}</math>"'
            - 'after the load: unexpected warning doenet-w0194 at "<matrix name=\"M\"><math format=\"latex\">\\begin{bmatrix}1 & 2\\\\3 & 4\\end{bmatrix}</math><math format=\"latex\">\\begin{bmatrix}5 & 6\\\\7 & 8\\end{bmatrix}</math></matrix>"'
    cells:
        ref: "#5444"
        reason: "a warning at the matrix"
        fails:
            - 'after the load: no info at "<math format=\"latex\">\\begin{bmatrix}1 & 2\\\\3 & 4\\end{bmatrix}</math>"'
            - 'after the load: unexpected warning doenet-w0194 at "<matrix name=\"M\"><math format=\"latex\">\\begin{bmatrix}1 & 2\\\\3 & 4\\end{bmatrix}</math><math format=\"latex\">\\begin{bmatrix}5 & 6\\\\7 & 8\\end{bmatrix}</math></matrix>"'
```

```yaml case
name: a title, a label or a short description written in an extend or a copy replaces the source's with no info, and of two written there the first has one
doenetML: |
    <section name="s"><title>A</title><p>x</p></section><section name="e" extend="$s"><title>B</title></section><section name="c" copy="$s"><title>C</title></section><section name="f" copy="$s"><title>D</title><title>E</title></section>
    <graph name="g"><shortDescription>A</shortDescription><point name="P"><label>A</label>(1,2)</point></graph><graph extend="$g" name="ge"><shortDescription>B</shortDescription></graph><graph copy="$g" name="gc"><shortDescription>C</shortDescription><point name="Q" extend="$P"><label>B</label></point></graph>
    <p name="p">$s.title $e.title $c.title $f.title $g.shortDescription $ge.shortDescription $gc.shortDescription $gc.Q.label</p>
expect: { showsOf: [{ name: p, shows: "A B C E A B C B" }], diagnostics: [{ level: info, marks: "<title>D</title>" }] }
expectedFailures:
    js:
        ref: "#5443"
        reason: "no info"
        fails:
            - 'after the load: no info at "<title>D</title>"'
    cells:
        ref: "#5444"
        reason: "no info"
        fails:
            - 'after the load: no info at "<title>D</title>"'
```

### REFERENCES-1.9: an extend is the same thing again; it can't change what a tag makes

**Rule.** An `extend` shares its source's content and state, but for being open (a container's
bullet below). It can have its own name and look
different, but it can't change what the component makes or what its state can hold. Trying to is an
error at load at the extend, which shows the error box in place of its content; the rest renders, and a
reference to the extend in error is a blank (DIAGNOSTICS-2.5). The message names the tag, what it
makes, why an extend can't change it, and what to write instead.
- **Allowed on any extend:** a name, the attributes that change only how it looks (`hide`,
  `styleNumber`, display settings, `disabled`, `fixed`, a container's `startOpen`), and a `<label>`, `<shortDescription>` or
  `<description>` inside a tag that takes one.
- **A value or an object is what it holds** (a `<math>`, `<number>`, `<text>`, `<boolean>`, an input,
  a `<point>`, `<line>`, `<matrix>`, `<function>`, `<answer>`, `<m>`, …): children written inside
  its extend are an error, which suggests a new tag holding the reference (`<math>$m+1</math>`) or a
  `copy`.
- **An `<angle>`'s measure is what it holds:** an `<angle>` that extends another, however that one
  is made, or anything else it can be made from (a `<math>`, a number; REFERENCES-2.2), has its
  source's measure (`angle.extend`; decided on #3250). `radians` or `degrees` on it is an error at
  the attribute, whatever its value, even the source's; an empty one is read as not written, with a
  warning (DIAGNOSTICS-2.8). The message suggests `inDegrees`, which changes how the measure is
  shown, or a `copy`, a new angle. `through` and `betweenLines` on it only place it; an empty one is
  as if not written. A third point, a second line and `chooseReflexAngle` are ignored, with a
  warning. This is for angles only: a coordinate on an extend of a `<point>`, and the like, replace
  the source's (REFERENCES-1.5).
- **A starting value on an extend of an input is ignored**, with a warning at the attribute: the
  extend holds what its source holds. Starting values are `prefill`, `prefillLatex` and
  `bindValueTo`, a `<slider>`'s `initialValue` and a `<choiceInput>`'s `preselectChoice`. An input
  that starts from a value of its own is a `copy`.
- **A container presents what it holds** (a `<section>`, `<p>`, `<graph>`, `<group>`, `<module>`,
  a `<tabular>` and its `<row>`, `<feedback>`, `<hint>`, …): its extend shows the same content again,
  still linked, and may add to it (REFERENCES-1.6); a `<title>` written inside replaces the title.
  Its properties that describe how it presents itself (`.title`, `.text`, its credit over what it
  holds) are the extend's own, as `hide` is, and so is being open: the extend of a collapsible
  section, a solution or a hint opens and closes on its own, its `open` saved for it (SAVING-2.2),
  while the content and the reader's work in it stay shared. It starts open or closed as its own
  `startOpen` says, else as its source is written to start. So does a collapsible section, a
  solution or a hint shown again inside an extended container, at any depth. A `<list>` and a `<spreadsheet>` add in the same way:
  the source's entries or rows, shared, then the extend's own. A `<list>` made from any collection
  adds too. A `<matrix>`'s `<row>` is part of one value, and can't. A `<list>`'s `type` decides how
  its entries are read and held, so `type` on its extend is an error at the attribute, whatever its
  value, even the source's; the message suggests writing `type` on the source, or a `copy`. Its
  added children are read with its source's type (LISTS-2.8).
- **A tag that makes its own content** (a repeat, a selection or sampler, `<shuffle>`, `<sort>`,
  `<sortIndices>`, `<collect>`, `<sequence>`, `<conditionalContent>`, `<intersection>`,
  `<substitute>`, `<split>`, `<lorem>`, `<idx>`, `<pretzel>`): an attribute that decides the content
  (`for`, `numToSelect`, `condition`, `from`, …) and children written inside are errors; its extend
  is made only from a reference that always names the same written tag of its kind (COPIES-2.4). A
  `sortByProp` on a `<sort>`'s extend is this one error, at the extend, also when it is written with
  a reference, which the tag doesn't take (`sortByProp="$t"`, TYPES-2.5).
- **A `<module>`:** an attribute it declares in `<moduleAttributes>` is an error (PLACEMENT-1.3).
- **A `<choiceInput>`:** choices written inside, and `shuffleOrder`, are errors.
- **An `<answer>`:** an attribute that decides what it records or how it grades (`type`, `weight`,
  `maxNumAttempts`, the comparison attributes, …), and anything written inside but a label or
  description, are errors; an appearance attribute (`showCorrectness`) is allowed.
- **A `<case>`, `<else>` or `<option>`** can't be extended at all, bare `$c` included: a branch means
  something only inside the tag that chooses it.

The same errors apply through a `<conditionalContent>` or a one-pick selection that holds the tag
in every branch.

**Examples.**
| Written | Result |
|---|---|
| `<p><repeat name="r" for="1 2" valueName="v">$v</repeat></p><p><repeat extend="$r" for="3"/></p>` | shows `1, 2`, then an error box; an error at the extend (today `e0056`) |
| `<number name="n">2</number><number extend="$n">5</number>` | shows `2`, then an error box; an error at the extend (today `e0057`) |
| `<number name="n">2</number><number name="e" extend="$n">5</number><p>$e</p>` | shows `2`, an error box, then `＿`; one error, at the extend |
| `<m name="e">x</m><m extend="$e">+1</m>` | shows `x`, then an error box; an error at the extend |
| `<math name="m" displayDigits="2">1.2345</math><p><math extend="$m" displayDigits="4"/></p>` | shows `1.2 1.235` |
| `<section name="s"><title>A</title><p>hi</p></section><section name="e" extend="$s"><title>B</title><p>more</p></section><p>$s.title $e.title</p>` | shows `A hi B hi more A B` |
| `<p name="p">a</p><p extend="$p">b</p>` | shows `a ab` |
| `<tabular><row name="r"><cell>1</cell></row><row extend="$r"><cell>2</cell></row></tabular>` | shows `1 1 2` |
| `<p><sequence name="s" from="1" to="3"/></p><p><sequence extend="$s">7</sequence></p>` | shows `1, 2, 3`, then an error box; an error at the extend |
| `<module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m" item="banana"/>` | shows `I like apple.`, then an error box; an error at the extend (today `e0060`) |
| `<mathInput name="o" prefill="3"/><mathInput name="e" extend="$o" prefill="4"/>` | shows `[3] [3]`, a warning at `prefill="4"`. Type `8` in `e`: `[8] [8]` |
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci"><choice>c</choice></choiceInput>` | shows `[]`, then an error box; an error at the extend (today `e0058`) |
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci" shuffleOrder/>` | shows `[]`, then an error box; an error at the extend (today `e0059`) |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a" weight="2"/>` | shows `[answer]`, then an error box; an error at the extend (today `e0083`) |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a"><award><when>$mi = y</when></award></answer>` | shows `[answer]`, then an error box; an error at the extend (today `e0084`) |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a" showCorrectness="false"/>` | shows `[answer] [answer]` |
| `<conditionalContent><case name="c" condition="true">a</case></conditionalContent><case extend="$c"/>` | shows `a`, then an error box; an error at the extend (today `e0061`) |
| `<list name="ml" type="math"><math>1</math></list><list name="e" extend="$ml" type="math">3</list><p>$e</p>` | shows `1`, an error box, then `＿`; an error at `type="math"` (today `e0056`) |
| `<angle name="a" radians="pi/3"/><angle extend="$a" degrees="30"/>` | shows `π/3`, then an error box; an error at `degrees="30"` |
| `<graph><angle name="a" through="(1,0) (0,0) (0,1)"/><angle extend="$a" through="(1,1) (0,0)"/></graph>` | a second right angle, its first side toward (1,1) |

**Exceptions.** What a copy may change instead: COPIES-1.12. An attribute no tag has: DIAGNOSTICS-2.8.

**Why.** A value has a written form that adds to it (`<math>$m+1</math>`); a container doesn't
(`<section>$s</section>` nests a section), so an extend is the only way to present a linked container
differently. A tag that makes its content would make other content, and then it is not the same
thing again: that is a `copy`.

**Related.** REFERENCES-1.2, REFERENCES-1.6, REFERENCES-1.7, COPIES-1.12, COPIES-2.4, PLACEMENT-1.2,
PLACEMENT-1.3, ANSWERS-2.2, DIAGNOSTICS-2.5.

**Status.** Known violations: #5849 (the cells core: an extend of a conditional or a select that holds
an answer takes no attribute), #2764 (`list="false"` on an extend), #2686 (an extend of a tag that
makes its content, through a copy or an index into what a case shows), #3075 (the cells core:
`type="math"` on the extend of a `<list>` of numbers is no error), #2701 (the JavaScript core: rows
written inside a `<spreadsheet>`'s extend are error `e0057`, and a copy's rows replace its
source's), #5635 (both cores: a measure on an extend of an `<angle>` is no error), #5659 (both
cores: points, lines or `chooseReflexAngle` on an extend of an `<angle>` made by points or lines
change its measure or are ignored, and an empty `through` or `betweenLines` leaves it blank), #5544
and #4071 (both cores: no warning at what such an extend doesn't use), #4132 (the JavaScript core:
an extended solution or collapsible section shares its source's `open`), #5425 (the JavaScript core:
a `sortByProp` written with a reference on a `<sort>`'s extend has its error at the attribute),
#4827 (the JavaScript core takes a slider's and a choice input's starting value written on an
extend, and gives no warning at one on any input), #2825 (the JavaScript core: no error box in a
case that isn't shown), #5602 (the cells core refuses an extend of a module in which a button adds a
copy of a list an action writes), #5737 (the cells core: a component written inside an extend of an
operator, such as a `<max>`, an `<and>` or a `<hasSameFactoring>`, is one more item, with no error).

**Cases.**

```yaml case
name: an attribute that decides a repeat's content is an error on its extend
doenetML: <p><repeat name="r" for="1 2" valueName="v">$v</repeat></p><p><repeat extend="$r" for="3"/></p>
expect:
    shows: 1, 2 ⟦e0056⟧
    diagnostics:
        - { level: error, marks: <repeat extend="$r" for="3"/>, code: doenet-e0056 }
```

```yaml case
name: children inside a value's extend are an error
doenetML: <number name="n">2</number><number extend="$n">5</number>
expect:
    shows: 2 ⟦e0057⟧
    diagnostics:
        - { level: error, marks: <number extend="$n">5</number>, code: doenet-e0057 }
```

```yaml case
name: a reference to an extend in error is a blank, with the one error
doenetML: <number name="n">2</number><number name="e" extend="$n">5</number><p>$e</p>
expect:
    shows: 2 ⟦e0057⟧ ＿
    diagnostics:
        - level: error
          marks: <number name="e" extend="$n">5</number>
          code: doenet-e0057
```

```yaml case
name: "an m counts as a value: children inside its extend are an error"
doenetML: <m name="e">x</m><m extend="$e">+1</m>
expect:
    shows: x ⟦e0057⟧
    diagnostics:
        - { level: error, marks: <m extend="$e">+1</m>, code: doenet-e0057 }
```

```yaml case
name: a display setting on an extend takes effect
doenetML: <math name="m" displayDigits="2">1.2345</math><p><math extend="$m" displayDigits="4"/></p>
expect: { shows: 1.2 1.235 }
```

```yaml case
name: "a section's extend presents more: a new title, added content"
doenetML: <section name="s"><title>A</title><p>hi</p></section><section name="e" extend="$s"><title>B</title><p>more</p></section><p>$s.title $e.title</p>
expect: { shows: A hi B hi more A B }
```

```yaml case
name: a paragraph's extend adds its children
doenetML: <p name="p">a</p><p extend="$p">b</p>
expect: { shows: a ab }
```

```yaml case
name: a table row's extend adds its cells
doenetML: <tabular><row name="r"><cell>1</cell></row><row extend="$r"><cell>2</cell></row></tabular>
expect: { shows: 1 1 2 }
```

```yaml case
name: children inside a sequence's extend are an error
doenetML: <p><sequence name="s" from="1" to="3"/></p><p><sequence extend="$s">7</sequence></p>
expect:
    shows: 1, 2, 3 ⟦e0057⟧
    diagnostics:
        - { level: error, marks: <sequence extend="$s">7</sequence>, code: doenet-e0057 }
```

```yaml case
name: a declared module attribute on a module's extend is an error
doenetML: <module name="m"><moduleAttributes><text name="item">apple</text></moduleAttributes><p>I like $item.</p></module><module extend="$m" item="banana"/>
expect:
    shows: I like apple. ⟦e0060⟧
    diagnostics:
        - { level: error, marks: <module extend="$m" item="banana"/>, code: doenet-e0060 }
```

```yaml case
name: choices inside a choice input's extend are an error
doenetML: <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci"><choice>c</choice></choiceInput>
expect:
    shows: "[] ⟦e0058⟧"
    diagnostics:
        - level: error
          marks: <choiceInput extend="$ci"><choice>c</choice></choiceInput>
          code: doenet-e0058
```

```yaml case
name: shuffleOrder on a choice input's extend is an error
doenetML: <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci" shuffleOrder/>
expect:
    shows: "[] ⟦e0059⟧"
    diagnostics:
        - level: error
          marks: <choiceInput extend="$ci" shuffleOrder/>
          code: doenet-e0059
```

```yaml case
name: an attribute that decides how an answer grades is an error on its extend
doenetML: <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a" weight="2"/>
expect:
    shows: "[answer] ⟦e0083⟧"
    diagnostics:
        - { level: error, marks: <answer extend="$a" weight="2"/>, code: doenet-e0083 }
```

```yaml case
name: an award inside an answer's extend is an error
doenetML: <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a"><award><when>$mi = y</when></award></answer>
expect:
    shows: "[answer] ⟦e0084⟧"
    diagnostics:
        - level: error
          marks: <answer extend="$a"><award><when>$mi = y</when></award></answer>
          code: doenet-e0084
```

```yaml case
name: an appearance attribute on an answer's extend is allowed
doenetML: <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a" showCorrectness="false"/>
expect: { shows: "[answer] [answer]" }
```

```yaml case
name: a case can't be extended
doenetML: <conditionalContent><case name="c" condition="true">a</case></conditionalContent><case extend="$c"/>
expect:
    shows: a ⟦e0061⟧
    diagnostics:
        - { level: error, marks: <case extend="$c"/>, code: doenet-e0061 }
```

```yaml case
principle: LISTS-2.8
name: "`type` on a list's extend is an error, even naming the source's type"
doenetML: <list name="ml" type="math"><math>1</math></list><list name="e" extend="$ml" type="math">3</list><p>$e</p>
expect:
    shows: 1 ⟦e0056⟧ ＿
    diagnostics:
        - { level: error, marks: type="math", code: doenet-e0056 }
```

```yaml case
principle: REFERENCES-1.10
name: an extend of a repeat shows its iterations, reached through its own name
doenetML: |
    <repeat name="r" for="-10 5" valueName="n"><graph><repeat name="s" for="1 2" valueName="l"><point name="P">($l+$n, 0)</point></repeat></graph></repeat>
    <repeat extend="$r" name="rc"/>
expect:
    shows: "[graph: point, point] [graph: point, point] [graph: point, point] [graph: point, point]"
    references:
        - { ref: "$rc[2].s[2].P", value: "(7,0)" }
        - { ref: "$rc[1].s[1].P", value: "(-9,0)" }
```

```yaml case
principle: REFERENCES-1.3
name: an extend of a repeat and a reference to it follow it from no items
doenetML: |
    <setup><sequence name="s" from="$from" to="$to" length="$count"/></setup>
    <p name="p1"><repeat name="r" for="$s" valueName="n"><math simplify>$n^2</math></repeat></p>
    <mathInput name="from" prefill="1"/><mathInput name="to" prefill="2"/><mathInput name="count" prefill="0"/>
    <p><repeat extend="$r" name="r2" /></p>
    <p>$r2</p>
    <p extend="$p1" />
expect: { shows: "[1] [2] [0]", diagnostics: [{ level: info, marks: 'from="$from"' }, { level: info, marks: 'to="$to"' }, { level: info, marks: 'length="$count"' }] }
steps:
    - { do: typeMath, name: count, value: "1", expect: { shows: "1 [1] [2] [1] 1 1 1" } }
    - { do: typeMath, name: count, value: "0", expect: { shows: "[1] [2] [0]" } }
    - { do: typeMath, name: count, value: "2", expect: { shows: "1, 4 [1] [2] [2] 1, 4 1, 4 1, 4" } }
    - { do: typeMath, name: to, value: "5", expect: { shows: "1, 25 [1] [5] [2] 1, 25 1, 25 1, 25" } }
    - { do: typeMath, name: count, value: "3", expect: { shows: "1, 9, 25 [1] [5] [3] 1, 9, 25 1, 9, 25 1, 9, 25" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$count\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$count\""'
```

```yaml case
principle: REFERENCES-1.3
name: a repeatForSequence whose from, to and length are inputs, its extend, a reference to that and extends of extends of its paragraph follow it from no values
doenetML: |
    <p name="p1"><repeatForSequence name="r" from="$from" to="$to" length="$count" valueName="n"><math simplify>$n^2</math></repeatForSequence></p>
    <mathInput name="from" prefill="1"/><mathInput name="to" prefill="2"/><mathInput name="count" prefill="0"/>
    <p><repeatForSequence extend="$r" name="r2"/></p>
    <p>$r2</p>
    <p extend="$p1" name="p4"/>
    <p extend="$p4" name="p5"/>
    <p extend="$p5"/>
expect: { shows: "[1] [2] [0]", diagnostics: [{ level: info, marks: 'from="$from"' }, { level: info, marks: 'to="$to"' }, { level: info, marks: 'length="$count"' }] }
steps:
    - { do: typeMath, name: count, value: "1", expect: { shows: "1 [1] [2] [1] 1 1 1 1 1" } }
    - { do: typeMath, name: count, value: "0", expect: { shows: "[1] [2] [0]" } }
    - { do: typeMath, name: count, value: "2", expect: { shows: "1, 4 [1] [2] [2] 1, 4 1, 4 1, 4 1, 4 1, 4" } }
    - { do: typeMath, name: from, value: "3", expect: {} }
    - { do: typeMath, name: to, value: "5", expect: { shows: "9, 25 [3] [5] [2] 9, 25 9, 25 9, 25 9, 25 9, 25" } }
    - { do: typeMath, name: count, value: "0", expect: { shows: "[3] [5] [0]" } }
    - { do: typeMath, name: count, value: "3", expect: { shows: "9, 16, 25 [3] [5] [3] 9, 16, 25 9, 16, 25 9, 16, 25 9, 16, 25 9, 16, 25" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$count\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$count\""'
```

```yaml case
name: extends of two repeats that read each other follow them from no items
doenetML: |
    <setup><sequence name="s" from="1" to="2" length="$count"/></setup>
    <graph><repeat name="r1" for="$s" valueName="n"><point name="P">(-$n, $n($r2[1].P.x))</point></repeat><repeat name="r2" for="$s" valueName="n"><point name="P">($n, $n($r1[1].P.x))</point></repeat></graph>
    <mathInput name="count" prefill="0"/>
    <graph><repeat name="c1" extend="$r1" /><repeat name="c2" extend="$r2" /></graph>
expect: { shows: "[graph:] [0] [graph:]", diagnostics: [{ level: info, marks: 'length="$count"' }] }
steps:
    - do: typeMath
      name: count
      value: "2"
      expect:
          shows: "[graph: point, point, point, point] [2] [graph: point, point, point, point]"
          references:
              - { ref: "$r1[2].P", value: "(-2,2)" }
              - { ref: "$r2[2].P", value: "(2,-2)" }
              - { ref: "$c1[2].P", value: "(-2,2)" }
              - { ref: "$c2[1].P", value: "(1,-1)" }
    - { do: typeMath, name: count, value: "0", expect: { shows: "[graph:] [0] [graph:]" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$count\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$count\""'
```

```yaml case
name: two repeatForSequences that read each other, their extends, extends of those and an extend of their graph follow them from no values
doenetML: |
    <graph name="g1"><repeatForSequence name="r1" from="$from" to="$to" length="$count" valueName="n"><point name="P">(-$n, $n($r2[1].P.x))</point></repeatForSequence><repeatForSequence name="r2" from="$from" to="$to" length="$count" valueName="n"><point name="P">($n, $n($r1[1].P.x))</point></repeatForSequence></graph>
    <mathInput name="from" prefill="1"/><mathInput name="to" prefill="2"/><mathInput name="count" prefill="0"/>
    <graph><repeatForSequence name="c1" extend="$r1"/><repeatForSequence name="c2" extend="$r2"/></graph>
    <graph><repeatForSequence name="d1" extend="$c1"/><repeatForSequence name="d2" extend="$c2"/></graph>
    <graph extend="$g1" name="g4"/>
expect:
    shows: "[graph:] [1] [2] [0] [graph:] [graph:] [graph:]"
    diagnostics:
        - { level: info, marks: "$r2[1].P.x" }
        - { level: info, marks: "$r1[1].P.x" }
        - { level: info, marks: 'from="$from"' }
        - { level: info, marks: 'to="$to"' }
        - { level: info, marks: 'length="$count"' }
        - { level: info, marks: 'from="$from"' }
        - { level: info, marks: 'to="$to"' }
        - { level: info, marks: 'length="$count"' }
steps:
    - do: typeMath
      name: count
      value: "1"
      expect:
          shows: "[graph: point, point] [1] [2] [1] [graph: point, point] [graph: point, point] [graph: point, point]"
          references:
              - { ref: "$r1[1].P", value: "(-1,1)" }
              - { ref: "$c2[1].P", value: "(1,-1)" }
              - { ref: "$d1[1].P", value: "(-1,1)" }
              - { ref: "$g4.r2[1].P", value: "(1,-1)" }
    - do: typeMath
      name: count
      value: "0"
      expect:
          shows: "[graph:] [1] [2] [0] [graph:] [graph:] [graph:]"
    - { do: typeMath, name: count, value: "2", expect: { references: [{ ref: "$r1[2].P", value: "(-2,2)" }, { ref: "$d2[2].P", value: "(2,-2)" }] } }
    - { do: typeMath, name: from, value: "3", expect: {} }
    - do: typeMath
      name: to
      value: "5"
      expect:
          shows: "[graph: point, point, point, point] [3] [5] [2] [graph: point, point, point, point] [graph: point, point, point, point] [graph: point, point, point, point]"
          references:
              - { ref: "$r1[2].P", value: "(-5,15)" }
              - { ref: "$r2[1].P", value: "(3,-9)" }
              - { ref: "$c1[2].P", value: "(-5,15)" }
              - { ref: "$d2[2].P", value: "(5,-15)" }
              - { ref: "$g4.r1[2].P", value: "(-5,15)" }
    - do: typeMath
      name: count
      value: "0"
      expect:
          shows: "[graph:] [3] [5] [0] [graph:] [graph:] [graph:]"
    - do: typeMath
      name: count
      value: "3"
      expect:
          references:
              - { ref: "$r1[2].P", value: "(-4,12)" }
              - { ref: "$d1[3].P", value: "(-5,15)" }
              - { ref: "$c2[3].P", value: "(5,-15)" }
expectedFailures:
    js:
        ref: "#1499, #3949"
        reason: "no info: an index past an end that can change is silent; no info at load where a reader could cause it"
        fails:
            - 'no info at "$r2[1].P.x"'
            - 'no info at "$r1[1].P.x"'
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$count\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "to=\"$to\""'
            - 'no info at "length=\"$count\""'
```

```yaml case
principle: [COPIES-1.6, REFERENCES-2.4]
name: an extend, a copy and a bare reference of a repeat follow the input its attributes read
doenetML: |
    <mathInput name="to" prefill="3"/>
    <p><repeatForSequence from="1" to="$to" valueName="v" indexName="i" name="r"><number>$i$v</number></repeatForSequence></p>
    <p><repeatForSequence extend="$r"/></p>
    <p><repeatForSequence copy="$r"/></p>
    <p>$r</p>
expect: { shows: "[3] 1, 4, 9 1, 4, 9 1, 4, 9 1, 4, 9", diagnostics: [{ level: info, marks: 'to="$to"' }] }
steps:
    - do: typeMath
      name: to
      value: "4"
      expect: { shows: "[4] 1, 4, 9, 16 1, 4, 9, 16 1, 4, 9, 16 1, 4, 9, 16" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$to\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$to\""'
```

```yaml case
name: an extend of what holds a conditional, and a reference to it, show the case it shows
doenetML: |
    <booleanInput name="b"/>
    <group name="g">Greeting: <conditionalContent><case condition="$b">Hello!</case><else>Bye.</else></conditionalContent></group>
    <p><group extend="$g"/></p>
    <p>$g</p>
expect: { shows: "[false] Greeting: Bye. Greeting: Bye. Greeting: Bye." }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] Greeting: Hello! Greeting: Hello! Greeting: Hello!" }
```

```yaml case
name: children written inside an extend of a repeat are an error
doenetML: <p><repeat name="r" for="1 2" valueName="v">$v</repeat></p><p><repeat extend="$r"><math>9</math></repeat></p>
expect:
    shows: "1, 2 ⟦e0057⟧"
    diagnostics:
        - { level: error, marks: <repeat extend="$r"><math>9</math></repeat>, code: doenet-e0057 }
```

```yaml case
name: children inside the extend of a math, a boolean, a slider or a test of a value are an error that names what it extends
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup><math name="m">x</math><boolean name="b">true</boolean><slider name="s"/><isNumber name="a">5</isNumber><isInteger name="e">5</isInteger><isBetween name="c" limits="0 2">5</isBetween><matchesPattern name="d" pattern="x">x</matchesPattern><hasSameFactoring name="f"><math>x</math><math>x</math></hasSameFactoring></setup>
    <div name="p"><math extend="$m">y</math>|<boolean extend="$b">= false</boolean>|<slider extend="$s">x</slider>|<isNumber extend="$a">x</isNumber>|<isInteger extend="$e">x</isInteger>|<isBetween extend="$c">x</isBetween>|<matchesPattern extend="$d">y</matchesPattern>|<hasSameFactoring extend="$f">x</hasSameFactoring></div>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: <math extend="$m">y</math>, quotes: [$m] }
        - { level: error, marks: <boolean extend="$b">= false</boolean>, quotes: [$b] }
        - { level: error, marks: <slider extend="$s">x</slider>, quotes: [$s] }
        - { level: error, marks: <isNumber extend="$a">x</isNumber>, quotes: [$a] }
        - { level: error, marks: <isInteger extend="$e">x</isInteger>, quotes: [$e] }
        - { level: error, marks: <isBetween extend="$c">x</isBetween>, quotes: [$c] }
        - { level: error, marks: <matchesPattern extend="$d">y</matchesPattern>, quotes: [$d] }
        - { level: error, marks: <hasSameFactoring extend="$f">x</hasSameFactoring>, quotes: [$f] }
```

```yaml case
name: a component written inside the extend of an operator is an error
doenetML: |
    <setup><max name="k">1 2</max><sum name="s">1 2</sum><count name="c">1 2</count><and name="n">true</and><hasSameFactoring name="h"><math>x</math><math>x</math></hasSameFactoring></setup>
    <p name="p"><max extend="$k"><math>5</math></max>|<sum extend="$s"><math>5</math></sum>|<count extend="$c"><math>5</math></count>|<and extend="$n"><boolean>false</boolean></and>|<hasSameFactoring extend="$h"><math>y</math></hasSameFactoring></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: <max extend="$k"><math>5</math></max> }
        - { level: error, marks: <sum extend="$s"><math>5</math></sum> }
        - { level: error, marks: <count extend="$c"><math>5</math></count> }
        - { level: error, marks: <and extend="$n"><boolean>false</boolean></and> }
        - { level: error, marks: <hasSameFactoring extend="$h"><math>y</math></hasSameFactoring> }
expectedFailures:
    cells:
        ref: "#5737"
        reason: "the component is one more item, or one of the maths compared, with no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<max extend=\"$k\"><math>5</math></max>"'
            - 'after the load: no error at "<sum extend=\"$s\"><math>5</math></sum>"'
            - 'after the load: no error at "<count extend=\"$c\"><math>5</math></count>"'
            - 'after the load: no error at "<and extend=\"$n\"><boolean>false</boolean></and>"'
            - 'after the load: no error at "<hasSameFactoring extend=\"$h\"><math>y</math></hasSameFactoring>"'
```

```yaml case
name: text inside the extend of a code editor or a subset of the reals input is an error
doenetML: <codeEditor name="c"/><codeEditor extend="$c">x</codeEditor><subsetOfRealsInput name="r"/><subsetOfRealsInput extend="$r">x</subsetOfRealsInput>
expect:
    diagnostics:
        - { level: error, marks: <codeEditor extend="$c">x</codeEditor>, quotes: [$c] }
        - { level: error, marks: <subsetOfRealsInput extend="$r">x</subsetOfRealsInput>, quotes: [$r] }
```

```yaml case
name: a label written inside a matrix input's extend is the extend's own
principle: REFERENCES-1.7
doenetML: <matrixInput name="mi"><label>A</label></matrixInput><matrixInput name="m2" extend="$mi"><label>L</label></matrixInput><p name="p">$mi.label $m2.label</p>
expect: { showsOf: [{ name: p, shows: "A L" }] }
```

```yaml case
name: a repeat made from a reference that always names one written repeat is no error, through a section, a group, an extend, an iteration, a copy of a section and beside branches that don't hold it, and an extend of a conditional or a select as its own tag shows what it does
principle: CHOICES-1.5
doenetML: |
    <mathInput name="k" prefill="2"/><booleanInput name="b"/>
    <setup>
        <repeat name="r" for="1 2 3" valueName="v"><text>a$v</text></repeat>
        <section name="sec"><repeat name="rsec" for="1 2 3" valueName="v"><text>a$v</text></repeat><conditionalContent><case condition="true"><math>1</math></case></conditionalContent></section>
        <group name="g"><repeat name="rg" for="1 2 3" valueName="v"><text>a$v</text></repeat></group>
        <repeat name="r3" extend="$r"/>
        <repeat name="outer" for="1 2" valueName="w"><repeat name="inner" for="$w 7" valueName="v"><text>i$v</text></repeat></repeat>
        <repeat name="o2" for="1 2"><group name="go"><repeat name="r" for="1 2 3" valueName="v"><text>a$v</text></repeat></group></repeat>
        <repeat name="o3" for="1 2"><repeat name="r" for="1 2 3" valueName="v"><text>a$v</text></repeat><conditionalContent><case condition="true"><math>1</math></case></conditionalContent></repeat>
        <section name="s1"><select><option><math>1</math></option></select><repeat name="rs1" for="1 2 3" valueName="v"><text>a$v</text></repeat></section><section name="s2" copy="$s1"/>
        <conditionalContent name="cc"><case condition="$b"><repeat name="rr" for="1 2 3" valueName="v"><text>a$v</text></repeat></case><else><repeat name="rr" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent>
        <conditionalContent name="cm"><case condition="$b"><math>1</math></case><else><math>2</math></else></conditionalContent><conditionalContent name="cm2" extend="$cm"/>
        <select name="se"><option><math>3</math></option></select><select name="se2" extend="$se"/>
        <option name="ow"><text>z</text></option>
        <repeat name="o4" for="1 2"><select><option copy="$ow"><text>y</text></option></select><repeat name="r" for="1 2 3" valueName="v"><text>a$v</text></repeat></repeat>
        <section name="s3"><select><option copy="$ow"><text>y</text></option></select><repeat name="rs3" for="1 2 3" valueName="v"><text>a$v</text></repeat></section><section name="s4" copy="$s3"/>
    </setup>
    <p name="q"><repeat extend="$r"/>|<repeat extend="$sec.rsec"/>|<repeat extend="$g.rg"/>|<repeat extend="$r3"/>|<repeat extend="$outer[$k].inner"/>|<repeat extend="$o2[1].go.r"/>|<repeat extend="$o3[1].r"/>|<repeat extend="$s2.rs1"/>|<repeat extend="$o4[1].r"/>|<repeat extend="$s4.rs3"/>|$cm2|$se2</p>
    <p name="q2">$cc.rr|$cc[2]|<text extend="$cc.rr[2]"/>|<sort><shuffle>$cc.rr</shuffle></sort></p>
expect:
    showsOf: [{ name: q, shows: "a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|i2, i7|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|2|3" }, { name: q2, shows: "b4, b5|b5|b5|b4, b5" }]
    diagnostics:
        - { level: info, marks: '<repeat extend="$outer[$k].inner"/>' }
steps:
    - { do: typeMath, name: k, value: "1", expect: { showsOf: [{ name: q, shows: "a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|i1, i7|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|2|3" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|i1, i7|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|1|3" }, { name: q2, shows: "a1, a2, a3|a2|a2|a1, a2, a3" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<repeat extend=\"$outer[$k].inner\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<repeat extend=\"$outer[$k].inner\"/>"'
```

```yaml case
name: an attribute deciding a substitute's content, or children, written inside its extend are an error, and so are children inside an extend of a function, a math input or a boolean input; a label inside one is its own
doenetML: |
    <setup><substitute name="s" type="math" match="x" replacement="y">x+1</substitute><function name="f">x^2</function></setup>
    <mathInput name="mi" prefill="q"><label>a</label></mathInput><booleanInput name="bi"><label>b</label></booleanInput>
    <p name="p"><substitute extend="$s" replacement="z"/>|<substitute extend="$s">x+2</substitute>|<function extend="$f">x^3</function>|<mathInput extend="$mi">x</mathInput>|<booleanInput extend="$bi">true</booleanInput>|<mathInput name="mil" extend="$mi"><label>c</label></mathInput> $mil.label|after</p>
expect:
    showsOf: [{ name: p, shows: "⟦e0056⟧|⟦e0057⟧|⟦e0057⟧|⟦e0057⟧|⟦e0057⟧|[q] c|after" }]
    diagnostics:
        - { level: error, marks: <substitute extend="$s" replacement="z"/>, code: doenet-e0056 }
        - { level: error, marks: <substitute extend="$s">x+2</substitute>, code: doenet-e0057 }
        - { level: error, marks: <function extend="$f">x^3</function>, code: doenet-e0057 }
        - { level: error, marks: <mathInput extend="$mi">x</mathInput>, code: doenet-e0057 }
        - { level: error, marks: <booleanInput extend="$bi">true</booleanInput>, code: doenet-e0057 }
```

```yaml case
principle: REFERENCES-2.2
name: a tag of each kind of collection, and a list, made by extend from one, is the same collection, with no diagnostic
doenetML: |
    <setup><list name="l">3 1 2</list><list name="lo"><point>(3,4)</point><point>(1,2)</point></list><list name="tl" type="text">c a b</list><list name="bl" type="boolean">true false</list><list name="il" type="interval">[3, 4] (1, 2)</list>
    <sequence name="sq" from="3" step="-1" length="3"/><sequence name="sq0" from="3" step="-1" length="0"/>
    <group name="g" hide><math>3</math><math>1</math></group><group name="g0" hide></group><collect name="c" componentType="math" from="$g"/><collect name="c0" componentType="math" from="$g0"/>
    <sort name="so">3 1 2</sort><sort name="so0"></sort><shuffle name="sh">3 1 2</shuffle><shuffle name="sh0"/>
    <repeat name="rp" for="3 1" valueName="v"><math name="m">$v</math></repeat>
    <select name="se" numToSelect="2"><option><math name="m">3</math></option><option><math name="m">1</math></option><option><math name="m">2</math></option></select>
    <point name="P" xs="3 1 2"/><polygon name="poly" vertices="(3,4) (1,2)"/>
    <conditionalContent name="cc"><case condition="true"><repeat name="r" for="3 1" valueName="v"><math>$v</math></repeat></case></conditionalContent><list name="le" extend="$cc.r"/>
    <list name="rl" extend="$l"/><list name="rlo" extend="$lo"/><sequence name="rsq" extend="$sq"/><collect name="rc" extend="$c"/><sort name="rso" extend="$so"/><shuffle name="rsh" extend="$sh"/><repeat name="rrp" extend="$rp"/><select name="rse" extend="$se"/><list name="rP" extend="$P.xs"/><list name="rpoly" extend="$poly.vertices"/><list name="rle" extend="$le"/></setup>
    <p name="q">$rl.numItems $rlo.numItems $tl.numItems $bl.numItems $il.numItems $rsq.numItems $sq0.numItems $rc.numItems $c0.numItems $rso.numItems $so0.numItems $rsh.numItems $sh0.numItems $rrp.numItems $rse.numItems $rP.numItems $rpoly.numItems $rle.numItems</p>
expect: { showsOf: [{ name: q, shows: "3 2 3 2 2 3 0 2 0 3 0 3 0 2 2 3 2 2" }] }
```

```yaml case
name: a math inside the extend of a math is an error, and an extend that changes the type or a setting, a copy and both forms of a reference show the value
doenetML: |
    <math name="m">1.5</math>
    <p name="p"><number extend="$m"/> <math extend="$m" displayDigits="1"/> <math copy="$m"/> $m <math extend="$m"/></p>
    <p>[<math extend="$m"><math>2</math></math>]</p>
expect:
    shows: "1.5 1.5 2 1.5 1.5 1.5 [⟦⟧]"
    diagnostics: [{ level: error, marks: '<math extend="$m"><math>2</math></math>' }]
```

```yaml case
name: an extend of a select in a module that writes a numToSelect is one error, and its box in each copy of the module, through a reload
doenetML: |
    <variantControl uniqueVariants="false"/><p><select name="s" type="number">0 1 2 3 4 5 6 7 8 9</select></p>
    <setup><module name="m"><moduleAttributes><integer name="k">2</integer></moduleAttributes><p name="p"><select extend="$s" numToSelect="$k"/></p></module></setup>
    <module name="m1" copy="$m"/><module name="mw" copyWithState="$m1" k="4"/><module name="mc" copy="$mw" k="5"/>
expect: &boxed
    showsOf: [{ name: m1.p, shows: "⟦⟧" }, { name: mw.p, shows: "⟦⟧" }, { name: mc.p, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: '<select extend="$s" numToSelect="$k"/>', quotes: [numToSelect] }
steps:
    - { do: reload, expect: *boxed }
```

```yaml case
name: a list made by extend from a sequence, a sort, a shuffle, a collect, a repeat or a property of several values adds the entries written in it, and a sequence's entry typed through it snaps back
doenetML: |
    <mathInput name="mi">$a[1]</mathInput> <mathInput name="free"/>
    <setup><sequence name="s" length="2"/><sort name="so">3 1 2</sort><shuffle name="sh">3 1 2</shuffle><p name="P"><math>1</math><math>2</math></p><collect name="c" from="$P" componentType="math"/><repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat><point name="Q">(1,2)</point></setup>
    <p name="p"><list name="a" extend="$s">3</list>|<list extend="$so">7</list>|<list extend="$c">7</list>|<list extend="$r">7</list></p>
    <p name="n"><numberList extend="$s">3</numberList></p>
    <p name="q"><sort><list name="d" extend="$sh">7</list></sort>|$d[4]</p>
    <p name="t"><list extend="$Q.xs">7</list></p>
    <p name="u"><list type="number">$s 3</list>|$s</p>
expect:
    showsOf:
        - { name: p, shows: "1, 2, 3|1, 2, 3, 7|1, 2, 7|1, 2, 7" }
        - { name: n, shows: "1, 2, 3" }
        - { name: q, shows: "1, 2, 3, 7|7" }
        - { name: t, shows: "1, 2, 7" }
        - { name: u, shows: "1, 2, 3|1, 2" }
    diagnostics: [{ level: warning, marks: '<numberList extend="$s">3</numberList>', code: doenet-w0267 }, { level: warning, marks: '<mathInput name="mi">$a[1]</mathInput>' }]
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect:
          showsOf: [{ name: mi, shows: "[1]" }, { name: p, shows: "1, 2, 3|1, 2, 3, 7|1, 2, 7|1, 2, 7" }, { name: u, shows: "1, 2, 3|1, 2" }]
          diagnostics: [{ level: warning, marks: '<numberList extend="$s">3</numberList>', code: doenet-w0267 }, { level: warning, marks: '<mathInput name="mi">$a[1]</mathInput>' }]
    - do: typeMath
      name: free
      value: "7"
      expect:
          showsOf: [{ name: free, shows: "[7]" }]
          diagnostics: [{ level: warning, marks: '<numberList extend="$s">3</numberList>', code: doenet-w0267 }, { level: warning, marks: '<mathInput name="mi">$a[1]</mathInput>' }]
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding"
        fails:
            - 'no warning at "<mathInput name=\"mi\">$a[1]</mathInput>"'
```

```yaml case
name: children written in an extend of a sequence or a collect as itself are an error at the extend
doenetML: |
    <setup><sequence name="s" length="2"/><p name="P"><math>1</math></p><collect name="c" from="$P" componentType="math"/></setup>
    <p><sequence extend="$s">3</sequence>|<collect extend="$c"><math>7</math></collect></p>
expect:
    shows: "⟦doenet-e0057⟧|⟦doenet-e0057⟧"
    diagnostics:
        - { level: error, marks: '<sequence extend="$s">3</sequence>', code: doenet-e0057, quotes: ["$s", "<sequence>"] }
        - { level: error, marks: '<collect extend="$c"><math>7</math></collect>', code: doenet-e0057, quotes: ["$c", "<collect>"] }
```

```yaml case
name: an extend of a repeat, a select, a selectFromSequence, a shuffle or a conditional, bare, plain, named or given only a look, shows what its source does, as does a copy of the named one
doenetML: |
    <p name="pr"><repeat name="r" for="1 2" valueName="v"><text name="y">a$v</text></repeat>|$r|<repeat extend="$r"/>|<repeat extend="$r" name="r2"/>|<repeat extend="$r" hide="false" styleNumber="2"/>|<repeat copy="$r2"/></p>
    <p name="pq"><repeatForSequence name="q" from="1" to="2" valueName="v"><text name="y">a$v</text></repeatForSequence>|$q|<repeatForSequence extend="$q"/>|<repeatForSequence extend="$q" name="q2"/>|<repeatForSequence extend="$q" hide="false" styleNumber="2"/>|<repeatForSequence copy="$q2"/></p>
    <p name="ps"><select name="s"><option><text name="y">a</text></option></select>|$s|<select extend="$s"/>|<select extend="$s" name="s2"/>|<select extend="$s" hide="false" styleNumber="2"/>|<select copy="$s2"/></p>
    <p name="pf"><selectFromSequence name="f" from="4" to="4"/>|$f|<selectFromSequence extend="$f"/>|<selectFromSequence extend="$f" name="f2"/>|<selectFromSequence extend="$f" hide="false" styleNumber="2"/>|<selectFromSequence copy="$f2"/></p>
    <p name="ph"><shuffle name="h"><text>a</text></shuffle>|$h|<shuffle extend="$h"/>|<shuffle extend="$h" name="h2"/>|<shuffle extend="$h" hide="false" styleNumber="2"/>|<shuffle copy="$h2"/></p>
    <p name="pc"><conditionalContent name="c"><case condition="false"><text>b</text></case><else><text>a</text></else></conditionalContent>|$c|<conditionalContent extend="$c"/>|<conditionalContent extend="$c" name="c2"/>|<conditionalContent extend="$c" hide="false" styleNumber="2"/>|<conditionalContent copy="$c2"/></p>
expect:
    showsOf:
        - { name: pr, shows: "a1, a2|a1, a2|a1, a2|a1, a2|a1, a2|a1, a2" }
        - { name: pq, shows: "a1, a2|a1, a2|a1, a2|a1, a2|a1, a2|a1, a2" }
        - { name: ps, shows: "a|a|a|a|a|a" }
        - { name: pf, shows: "4|4|4|4|4|4" }
        - { name: ph, shows: "a|a|a|a|a|a" }
        - { name: pc, shows: "a|a|a|a|a|a" }
```

```yaml case
name: an extend of a collect, a sort, a sortIndices, a sequence, a substitute, a split or an intersection, bare, plain, named or given only a look, shows what its source does, as does a copy of the named one
doenetML: |
    <setup><group name="g"><text>a</text><text>b</text></group></setup>
    <setup><line name="l1" through="(0,0) (1,1)"/><line name="l2" through="(0,1) (1,0)"/></setup>
    <p name="pk"><collect name="k" componentType="text" from="$g"/>|$k</p>
    <p name="pk2"><collect extend="$k"/>|<collect extend="$k" name="k2"/>|<collect extend="$k" hide="false" styleNumber="2"/>|<collect copy="$k2"/></p>
    <p name="po"><sort name="o"><number>2</number><number>1</number></sort>|$o|<sort extend="$o"/>|<sort extend="$o" name="o2"/>|<sort extend="$o" hide="false" styleNumber="2"/>|<sort copy="$o2"/></p>
    <p name="psi"><sortIndices name="si"><number>3</number><number>1</number><number>2</number></sortIndices>|$si|<sortIndices extend="$si"/>|<sortIndices extend="$si" name="si2"/>|<sortIndices extend="$si" hide="false" styleNumber="2"/>|<sortIndices copy="$si2"/></p>
    <p name="pn"><sequence name="n" from="1" to="3"/>|$n|<sequence extend="$n"/>|<sequence extend="$n" name="n2"/>|<sequence extend="$n" hide="false" styleNumber="2"/>|<sequence copy="$n2"/></p>
    <p name="pu"><substitute name="u" type="text" match="b" replacement="a">b</substitute>|$u</p>
    <p name="pu2"><substitute extend="$u"/>|<substitute extend="$u" name="u2"/>|<substitute extend="$u" hide="false" styleNumber="2"/>|<substitute copy="$u2"/></p>
    <p name="pt"><split name="t" splitBy="comma">a,b</split></p>
    <p name="pt2">$t|<split extend="$t"/>|<split extend="$t" name="t2"/>|<split extend="$t" hide="false" styleNumber="2"/>|<split copy="$t2"/></p>
    <p name="pi"><intersection name="i">$l1 $l2</intersection>|$i|<intersection extend="$i"/>|<intersection extend="$i" name="i2"/>|<intersection extend="$i" hide="false" styleNumber="2"/>|<intersection copy="$i2"/></p>
expect:
    showsOf:
        - { name: pk, shows: "a, b|a, b" }
        - { name: pk2, shows: "a, b|a, b|a, b|a, b" }
        - { name: po, shows: "1, 2|1, 2|1, 2|1, 2|1, 2|1, 2" }
        - { name: psi, shows: "2, 3, 1|2, 3, 1|2, 3, 1|2, 3, 1|2, 3, 1|2, 3, 1" }
        - { name: pn, shows: "1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3" }
        - { name: pu, shows: "a|a" }
        - { name: pu2, shows: "a|a|a|a" }
        - { name: pt, shows: "a, b" }
        - { name: pt2, shows: "a, b|a, b|a, b|a, b|a, b" }
        - { name: pi, shows: "(0.5, 0.5)|(0.5, 0.5)|(0.5, 0.5)|(0.5, 0.5)|(0.5, 0.5)|(0.5, 0.5)" }
```

```yaml case
name: an extend of a tag that picks or samples numbers, bare, plain, named or given only a look, shows what its source does, as does a copy of the named one
doenetML: |
    <p name="prn"><selectRandomNumbers name="rn" type="discreteUniform" from="4" to="4"/>|$rn|<selectRandomNumbers extend="$rn"/>|<selectRandomNumbers extend="$rn" name="rn2"/>|<selectRandomNumbers extend="$rn" hide="false" styleNumber="2"/>|<selectRandomNumbers copy="$rn2"/></p>
    <p name="ppn"><selectPrimeNumbers name="pn" from="5" to="5"/>|$pn|<selectPrimeNumbers extend="$pn"/>|<selectPrimeNumbers extend="$pn" name="pn2"/>|<selectPrimeNumbers extend="$pn" hide="false" styleNumber="2"/>|<selectPrimeNumbers copy="$pn2"/></p>
    <p name="psr"><sampleRandomNumbers name="sr" type="discreteUniform" from="4" to="4" numSamples="2"/>|$sr|<sampleRandomNumbers extend="$sr"/>|<sampleRandomNumbers extend="$sr" name="sr2"/>|<sampleRandomNumbers extend="$sr" hide="false" styleNumber="2"/>|<sampleRandomNumbers copy="$sr2"/></p>
    <p name="psp"><samplePrimeNumbers name="sp" from="5" to="5" numSamples="2"/>|$sp|<samplePrimeNumbers extend="$sp"/>|<samplePrimeNumbers extend="$sp" name="sp2"/>|<samplePrimeNumbers extend="$sp" hide="false" styleNumber="2"/>|<samplePrimeNumbers copy="$sp2"/></p>
    <p name="psm"><sampleMultivariateRandomNumber name="sm" type="hypergeometric" numInCategories="5 3 2" numDraws="10"/>|$sm|<sampleMultivariateRandomNumber extend="$sm"/>|<sampleMultivariateRandomNumber extend="$sm" name="sm2"/>|<sampleMultivariateRandomNumber extend="$sm" hide="false" styleNumber="2"/>|<sampleMultivariateRandomNumber copy="$sm2"/></p>
expect:
    showsOf:
        - { name: prn, shows: "4|4|4|4|4|4" }
        - { name: ppn, shows: "5|5|5|5|5|5" }
        - { name: psr, shows: "4, 4|4, 4|4, 4|4, 4|4, 4|4, 4" }
        - { name: psp, shows: "5, 5|5, 5|5, 5|5, 5|5, 5|5, 5" }
        - { name: psm, shows: "5, 3, 2|5, 3, 2|5, 3, 2|5, 3, 2|5, 3, 2|5, 3, 2" }
```

```yaml case
name: an extend of a tag that picks or samples numbers, bare, plain, named or given only a look, shows the numbers its source drew
variants: [1, 2]
doenetML: |
    <p name="prn"><selectRandomNumbers name="rn" type="discreteUniform" from="1" to="1000000"/>|$rn|<selectRandomNumbers extend="$rn"/>|<selectRandomNumbers extend="$rn" name="rn2"/>|<selectRandomNumbers extend="$rn" hide="false" styleNumber="2"/></p>
    <p name="psr"><sampleRandomNumbers name="sr" type="discreteUniform" from="1" to="1000000" numSamples="2"/>|$sr|<sampleRandomNumbers extend="$sr"/>|<sampleRandomNumbers extend="$sr" name="sr2"/>|<sampleRandomNumbers extend="$sr" hide="false" styleNumber="2"/></p>
    <p name="psp"><samplePrimeNumbers name="sp" to="1000000" numSamples="2"/>|$sp|<samplePrimeNumbers extend="$sp"/>|<samplePrimeNumbers extend="$sp" name="sp2"/>|<samplePrimeNumbers extend="$sp" hide="false" styleNumber="2"/></p>
    <p name="psm"><sampleMultivariateRandomNumber name="sm" type="hypergeometric" numInCategories="50000 30000 20000" numDraws="10000"/>|$sm|<sampleMultivariateRandomNumber extend="$sm"/>|<sampleMultivariateRandomNumber extend="$sm" name="sm2"/>|<sampleMultivariateRandomNumber extend="$sm" hide="false" styleNumber="2"/></p>
expect:
    showsOf:
        - { name: prn, shows: "«a»|«a»|«a»|«a»|«a»" }
        - { name: psr, shows: "«b»|«b»|«b»|«b»|«b»" }
        - { name: psp, shows: "«c»|«c»|«c»|«c»|«c»" }
        - { name: psm, shows: "«d»|«d»|«d»|«d»|«d»" }
```

```yaml case
name: a display setting on an extend of a sequence, a selectFromSequence, a sampleRandomNumbers or a sortIndices takes effect
doenetML: |
    <p name="pn"><sequence name="n" from="1.2345" to="2.2345"/>|<sequence extend="$n" displayDigits="2"/></p>
    <p name="pf"><selectFromSequence name="f" from="1.2345" to="1.2345"/>|<selectFromSequence extend="$f" displayDecimals="1"/></p>
    <p name="ps"><sampleRandomNumbers name="s" type="discreteUniform" from="1.2345" to="1.2345" numSamples="2"/>|<sampleRandomNumbers extend="$s" displayDigits="2"/></p>
    <p name="pi"><sortIndices name="i"><number>3</number><number>1</number><number>2</number></sortIndices>|<sortIndices extend="$i" padZeros displayDecimals="1"/></p>
expect: { showsOf: [{ name: pn, shows: "1.23, 2.23|1.2, 2.2" }, { name: pf, shows: "1.23|1.2" }, { name: ps, shows: "1.23, 1.23|1.2, 1.2" }, { name: pi, shows: "2, 3, 1|2.0, 3.0, 1.0" }] }
```

```yaml case
name: a named extend of a repeat or of a select reaches what is inside it
principle: REFERENCES-1.10
doenetML: |
    <p><repeat name="r" for="1 2" valueName="v"><text name="y">a$v</text></repeat> <select name="s"><option><text name="y">b</text></option></select></p>
    <p><repeat extend="$r" name="er"/> <select extend="$s" name="es"/></p>
    <p name="p">$er[2].y|$es.y</p>
expect: { showsOf: [{ name: p, shows: "a2|b" }] }
```

```yaml case
name: each attribute that decides what a repeat or a repeatForSequence repeats is an error on its extend, which the message names
doenetML: |
    <p name="pr"><repeat name="r" for="1 2" valueName="v"><text name="y">a$v</text></repeat>|<repeat extend="$r" for="3 4"/>|<repeat extend="$r" valueName="w"/>|<repeat extend="$r" indexName="i"/></p>
    <p name="pq"><repeatForSequence name="q" from="1" to="2" valueName="v"><text name="y">a$v</text></repeatForSequence>|<repeatForSequence extend="$q" length="3"/>|<repeatForSequence extend="$q" from="3"/>|<repeatForSequence extend="$q" to="3"/>|<repeatForSequence extend="$q" step="2"/></p>
expect:
    showsOf:
        - { name: pr, shows: "a1, a2|⟦⟧|⟦⟧|⟦⟧" }
        - { name: pq, shows: "a1, a2|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }
    diagnostics:
        - { level: error, marks: '<repeat extend="$r" for="3 4"/>', quotes: [for, "$r"], code: doenet-e0056 }
        - { level: error, marks: '<repeat extend="$r" valueName="w"/>', quotes: [valueName, "$r"], code: doenet-e0056 }
        - { level: error, marks: '<repeat extend="$r" indexName="i"/>', quotes: [indexName, "$r"], code: doenet-e0056 }
        - { level: error, marks: '<repeatForSequence extend="$q" length="3"/>', quotes: [length, "$q"], code: doenet-e0056 }
        - { level: error, marks: '<repeatForSequence extend="$q" from="3"/>', quotes: [from, "$q"], code: doenet-e0056 }
        - { level: error, marks: '<repeatForSequence extend="$q" to="3"/>', quotes: [to, "$q"], code: doenet-e0056 }
        - { level: error, marks: '<repeatForSequence extend="$q" step="2"/>', quotes: [step, "$q"], code: doenet-e0056 }
```

```yaml case
name: each attribute that decides what a select, a selectFromSequence, a shuffle or a conditional shows is an error on its extend, which the message names
doenetML: |
    <p name="ps"><select name="s"><option><text name="y">a</text></option></select>|<select extend="$s" numToSelect="2"/>|<select extend="$s" withReplacement="true"/></p>
    <p name="pf"><selectFromSequence name="f" from="4" to="4"/>|<selectFromSequence extend="$f" from="1"/>|<selectFromSequence extend="$f" exclude="4"/></p>
    <p name="ph"><shuffle name="h"><text>a</text></shuffle>|<shuffle extend="$h" type="math"/></p>
    <p name="pc"><conditionalContent name="c"><case condition="false"><text>b</text></case><else><text>a</text></else></conditionalContent>|<conditionalContent extend="$c" condition="true"/></p>
expect:
    showsOf:
        - { name: ps, shows: "a|⟦⟧|⟦⟧" }
        - { name: pf, shows: "4|⟦⟧|⟦⟧" }
        - { name: ph, shows: "a|⟦⟧" }
        - { name: pc, shows: "a|⟦⟧" }
    diagnostics:
        - { level: error, marks: '<select extend="$s" numToSelect="2"/>', quotes: [numToSelect, "$s"], code: doenet-e0056 }
        - { level: error, marks: '<select extend="$s" withReplacement="true"/>', quotes: [withReplacement, "$s"], code: doenet-e0056 }
        - { level: error, marks: '<selectFromSequence extend="$f" from="1"/>', quotes: [from, "$f"], code: doenet-e0056 }
        - { level: error, marks: '<selectFromSequence extend="$f" exclude="4"/>', quotes: [exclude, "$f"], code: doenet-e0056 }
        - { level: error, marks: '<shuffle extend="$h" type="math"/>', quotes: [type, "$h"], code: doenet-e0056 }
        - { level: error, marks: '<conditionalContent extend="$c" condition="true"/>', quotes: [condition, "$c"], code: doenet-e0056 }
```

```yaml case
name: each attribute that decides what a collect, a sort or a sortIndices gathers or orders is an error on its extend, which the message names
doenetML: |
    <setup><group name="g"><text>a</text><text>b</text></group><group name="h"><text>c</text></group></setup>
    <p name="pk"><collect name="k" componentType="text" from="$g"/>|<collect extend="$k" componentType="number"/>|<collect extend="$k" from="$h"/>|<collect extend="$k" maxNumber="1"/></p>
    <p name="po"><sort name="o"><number>2</number><number>1</number></sort>|<sort extend="$o" sortByProp="text"/>|<sort extend="$o" type="text"/></p>
    <p name="psi"><sortIndices name="si"><number>3</number><number>1</number><number>2</number></sortIndices>|<sortIndices extend="$si" sortByProp="text"/>|<sortIndices extend="$si" sortByComponent="1"/>|<sortIndices extend="$si" sortVectorsBy="magnitude"/>|<sortIndices extend="$si" type="text"/></p>
expect:
    showsOf:
        - { name: pk, shows: "a, b|⟦⟧|⟦⟧|⟦⟧" }
        - { name: po, shows: "1, 2|⟦⟧|⟦⟧" }
        - { name: psi, shows: "2, 3, 1|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }
    diagnostics:
        - { level: error, marks: '<collect extend="$k" componentType="number"/>', quotes: [componentType, "$k"], code: doenet-e0056 }
        - { level: error, marks: '<collect extend="$k" from="$h"/>', quotes: [from, "$k"], code: doenet-e0056 }
        - { level: error, marks: '<collect extend="$k" maxNumber="1"/>', quotes: [maxNumber, "$k"], code: doenet-e0056 }
        - { level: error, marks: '<sort extend="$o" sortByProp="text"/>', quotes: [sortByProp, "$o"], code: doenet-e0056 }
        - { level: error, marks: '<sort extend="$o" type="text"/>', quotes: [type, "$o"], code: doenet-e0056 }
        - { level: error, marks: '<sortIndices extend="$si" sortByProp="text"/>', quotes: [sortByProp, "$si"], code: doenet-e0056 }
        - { level: error, marks: '<sortIndices extend="$si" sortByComponent="1"/>', quotes: [sortByComponent, "$si"], code: doenet-e0056 }
        - { level: error, marks: '<sortIndices extend="$si" sortVectorsBy="magnitude"/>', quotes: [sortVectorsBy, "$si"], code: doenet-e0056 }
        - { level: error, marks: '<sortIndices extend="$si" type="text"/>', quotes: [type, "$si"], code: doenet-e0056 }
```

```yaml case
name: a sortByProp written with a reference on the extend of a sort is one error, at the extend
principle: TYPES-2.5
doenetML: |
    <setup><text name="t">y</text></setup><p>[<sort name="s" sortByProp="x"><point>(2,1)</point><point>(1,2)</point></sort>|<sort extend="$s" sortByProp="$t"/>]</p><p>after</p>
expect:
    shows: "[(1, 2), (2, 1)|⟦⟧] after"
    diagnostics:
        - { level: error, marks: '<sort extend="$s" sortByProp="$t"/>', quotes: [sortByProp, "$s"] }
expectedFailures:
    js:
        ref: "#5425"
        reason: "the error is at the attribute"
        fails:
            - 'after the load: no error at "<sort extend=\"$s\" sortByProp=\"$t\"/>" quoting ["sortByProp","$s"]'
            - 'after the load: unexpected error doenet-e0090 at "sortByProp=\"$t\""'
```

```yaml case
name: each attribute that decides what a sequence, a substitute or a split makes is an error on its extend, which the message names
doenetML: |
    <p name="pn"><sequence name="n" from="1" to="3"/>|<sequence extend="$n" from="2"/>|<sequence extend="$n" to="5"/>|<sequence extend="$n" step="2"/>|<sequence extend="$n" length="2"/>|<sequence extend="$n" exclude="2"/>|<sequence extend="$n" type="letters"/></p>
    <p name="pu"><substitute name="u" type="text" match="b" replacement="a">b</substitute>|<substitute extend="$u" match="c"/>|<substitute extend="$u" replacement="c"/>|<substitute extend="$u" type="math"/></p>
    <p name="pt"><split name="t" splitBy="comma">a,b</split>|<split extend="$t" splitBy="character"/></p>
expect:
    showsOf:
        - { name: pn, shows: "1, 2, 3|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }
        - { name: pu, shows: "a|⟦⟧|⟦⟧|⟦⟧" }
        - { name: pt, shows: "a, b|⟦⟧" }
    diagnostics:
        - { level: error, marks: '<sequence extend="$n" from="2"/>', quotes: [from, "$n"], code: doenet-e0056 }
        - { level: error, marks: '<sequence extend="$n" to="5"/>', quotes: [to, "$n"], code: doenet-e0056 }
        - { level: error, marks: '<sequence extend="$n" step="2"/>', quotes: [step, "$n"], code: doenet-e0056 }
        - { level: error, marks: '<sequence extend="$n" length="2"/>', quotes: [length, "$n"], code: doenet-e0056 }
        - { level: error, marks: '<sequence extend="$n" exclude="2"/>', quotes: [exclude, "$n"], code: doenet-e0056 }
        - { level: error, marks: '<sequence extend="$n" type="letters"/>', quotes: [type, "$n"], code: doenet-e0056 }
        - { level: error, marks: '<substitute extend="$u" match="c"/>', quotes: [match, "$u"], code: doenet-e0056 }
        - { level: error, marks: '<substitute extend="$u" replacement="c"/>', quotes: [replacement, "$u"], code: doenet-e0056 }
        - { level: error, marks: '<substitute extend="$u" type="math"/>', quotes: [type, "$u"], code: doenet-e0056 }
        - { level: error, marks: '<split extend="$t" splitBy="character"/>', quotes: [splitBy, "$t"], code: doenet-e0056 }
```

```yaml case
name: each attribute that decides what a tag picks or samples numbers from is an error on its extend, which the message names
doenetML: |
    <p name="prn"><selectRandomNumbers name="rn" type="discreteUniform" from="4" to="4"/>|<selectRandomNumbers extend="$rn" numToSelect="2"/>|<selectRandomNumbers extend="$rn" from="1"/>|<selectRandomNumbers extend="$rn" type="uniform"/></p>
    <p name="ppn"><selectPrimeNumbers name="pn" from="5" to="5"/>|<selectPrimeNumbers extend="$pn" numToSelect="2"/>|<selectPrimeNumbers extend="$pn" to="7"/>|<selectPrimeNumbers extend="$pn" withReplacement="true"/></p>
    <p name="psr"><sampleRandomNumbers name="sr" type="discreteUniform" from="4" to="4" numSamples="2"/>|<sampleRandomNumbers extend="$sr" numSamples="3"/>|<sampleRandomNumbers extend="$sr" type="gaussian"/>|<sampleRandomNumbers extend="$sr" to="5"/>|<sampleRandomNumbers extend="$sr" variantDeterminesSeed="true"/></p>
    <p name="psp"><samplePrimeNumbers name="sp" from="5" to="5" numSamples="2"/>|<samplePrimeNumbers extend="$sp" numSamples="3"/>|<samplePrimeNumbers extend="$sp" from="2"/>|<samplePrimeNumbers extend="$sp" exclude="5"/></p>
    <p name="psm"><sampleMultivariateRandomNumber name="sm" type="hypergeometric" numInCategories="5 3 2" numDraws="10"/>|<sampleMultivariateRandomNumber extend="$sm" numInCategories="1 1"/>|<sampleMultivariateRandomNumber extend="$sm" numDraws="2"/>|<sampleMultivariateRandomNumber extend="$sm" type="hypergeometric"/></p>
expect:
    showsOf:
        - { name: prn, shows: "4|⟦⟧|⟦⟧|⟦⟧" }
        - { name: ppn, shows: "5|⟦⟧|⟦⟧|⟦⟧" }
        - { name: psr, shows: "4, 4|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }
        - { name: psp, shows: "5, 5|⟦⟧|⟦⟧|⟦⟧" }
        - { name: psm, shows: "5, 3, 2|⟦⟧|⟦⟧|⟦⟧" }
    diagnostics:
        - { level: error, marks: '<selectRandomNumbers extend="$rn" numToSelect="2"/>', quotes: [numToSelect, "$rn"], code: doenet-e0056 }
        - { level: error, marks: '<selectRandomNumbers extend="$rn" from="1"/>', quotes: [from, "$rn"], code: doenet-e0056 }
        - { level: error, marks: '<selectRandomNumbers extend="$rn" type="uniform"/>', quotes: [type, "$rn"], code: doenet-e0056 }
        - { level: error, marks: '<selectPrimeNumbers extend="$pn" numToSelect="2"/>', quotes: [numToSelect, "$pn"], code: doenet-e0056 }
        - { level: error, marks: '<selectPrimeNumbers extend="$pn" to="7"/>', quotes: [to, "$pn"], code: doenet-e0056 }
        - { level: error, marks: '<selectPrimeNumbers extend="$pn" withReplacement="true"/>', quotes: [withReplacement, "$pn"], code: doenet-e0056 }
        - { level: error, marks: '<sampleRandomNumbers extend="$sr" numSamples="3"/>', quotes: [numSamples, "$sr"], code: doenet-e0056 }
        - { level: error, marks: '<sampleRandomNumbers extend="$sr" type="gaussian"/>', quotes: [type, "$sr"], code: doenet-e0056 }
        - { level: error, marks: '<sampleRandomNumbers extend="$sr" to="5"/>', quotes: [to, "$sr"], code: doenet-e0056 }
        - { level: error, marks: '<sampleRandomNumbers extend="$sr" variantDeterminesSeed="true"/>', quotes: [variantDeterminesSeed, "$sr"], code: doenet-e0056 }
        - { level: error, marks: '<samplePrimeNumbers extend="$sp" numSamples="3"/>', quotes: [numSamples, "$sp"], code: doenet-e0056 }
        - { level: error, marks: '<samplePrimeNumbers extend="$sp" from="2"/>', quotes: [from, "$sp"], code: doenet-e0056 }
        - { level: error, marks: '<samplePrimeNumbers extend="$sp" exclude="5"/>', quotes: [exclude, "$sp"], code: doenet-e0056 }
        - { level: error, marks: '<sampleMultivariateRandomNumber extend="$sm" numInCategories="1 1"/>', quotes: [numInCategories, "$sm"], code: doenet-e0056 }
        - { level: error, marks: '<sampleMultivariateRandomNumber extend="$sm" numDraws="2"/>', quotes: [numDraws, "$sm"], code: doenet-e0056 }
        - { level: error, marks: '<sampleMultivariateRandomNumber extend="$sm" type="hypergeometric"/>', quotes: [type, "$sm"], code: doenet-e0056 }
```

```yaml case
name: each attribute and the children written in one extend of a repeat or a sampler are an error of their own, with one error box
doenetML: |
    <setup><sampleRandomNumbers name="s" type="gaussian" numSamples="2" mean="0"/></setup>
    <p name="p"><repeat name="r" for="1 2" valueName="v"><text>a$v</text></repeat>|<repeat extend="$r" for="3" valueName="w"><text>b</text></repeat>|<sampleRandomNumbers extend="$s" numSamples="3" mean="5"/>|after</p>
expect:
    showsOf: [{ name: p, shows: "a1, a2|⟦⟧|⟦⟧|after" }]
    diagnostics:
        - { level: error, marks: '<repeat extend="$r" for="3" valueName="w"><text>b</text></repeat>', quotes: [for, "$r"], code: doenet-e0056 }
        - { level: error, marks: '<repeat extend="$r" for="3" valueName="w"><text>b</text></repeat>', quotes: [valueName, "$r"], code: doenet-e0056 }
        - { level: error, marks: '<repeat extend="$r" for="3" valueName="w"><text>b</text></repeat>', quotes: ["$r"], code: doenet-e0057 }
        - { level: error, marks: '<sampleRandomNumbers extend="$s" numSamples="3" mean="5"/>', quotes: [numSamples, "$s"], code: doenet-e0056 }
        - { level: error, marks: '<sampleRandomNumbers extend="$s" numSamples="3" mean="5"/>', quotes: [mean, "$s"], code: doenet-e0056 }
expectedFailures:
    cells:
        ref: "#4987, #4985"
        reason: "only the repeat's first problem is reported, and the sampler takes its attributes"
        fails:
            - 'after the load: no error at "<repeat extend=\"$r\" for=\"3\" valueName=\"w\"><text>b</text></repeat>"'
            - 'after the load: no error at "<sampleRandomNumbers extend=\"$s\" numSamples=\"3\" mean=\"5\"/>"'
```

```yaml case
name: a name an extend of a repeat tries to give its value names nothing in what is written there, one more error, with one error box
principle: DIAGNOSTICS-2.7
doenetML: |
    <p name="p"><repeat name="r" for="1 2" valueName="v"><text>a$v</text></repeat>|<repeat extend="$r" for="3" valueName="w"><text>$w</text></repeat></p>
expect:
    showsOf: [{ name: p, shows: "a1, a2|⟦⟧" }]
    diagnostics:
        - { level: error, marks: $w, code: doenet-e0104 }
        - { level: error, marks: '<repeat extend="$r" for="3" valueName="w"><text>$w</text></repeat>', quotes: [for, "$r"], code: doenet-e0056 }
        - { level: error, marks: '<repeat extend="$r" for="3" valueName="w"><text>$w</text></repeat>', quotes: [valueName, "$r"], code: doenet-e0056 }
        - { level: error, marks: '<repeat extend="$r" for="3" valueName="w"><text>$w</text></repeat>', quotes: ["$r"], code: doenet-e0057 }
expectedFailures:
    cells:
        ref: "#4987"
        reason: "only the first problem is reported"
        fails:
            - 'after the load: no error at "$w"'
            - 'after the load: no error at "<repeat extend=\"$r\" for=\"3\" valueName=\"w\"><text>$w</text></repeat>"'
```

```yaml case
name: children written in an extend of a repeat, a select, a conditional, a shuffle, a sort, a sortIndices, a substitute or an intersection are an error at it, which names what it extends
doenetML: |
    <setup><line name="l1" through="(0,0) (1,1)"/><line name="l2" through="(0,1) (1,0)"/><line name="l3" through="(0,0) (1,2)"/></setup>
    <p name="pr"><repeat name="r" for="1 2" valueName="v"><text name="y">a$v</text></repeat>|<repeat extend="$r"><text>b</text></repeat></p>
    <p name="ps"><select name="s"><option><text name="y">a</text></option></select>|<select extend="$s"><option><text>b</text></option></select></p>
    <p name="pc"><conditionalContent name="c"><case condition="false"><text>b</text></case><else><text>a</text></else></conditionalContent>|<conditionalContent extend="$c"><case condition="true"><text>b</text></case></conditionalContent>|<conditionalContent extend="$c"><text>b</text></conditionalContent></p>
    <p name="ph"><shuffle name="h"><text>a</text></shuffle>|<shuffle extend="$h"><text>b</text></shuffle></p>
    <p name="po"><sort name="o"><number>2</number><number>1</number></sort>|<sort extend="$o"><number>0</number></sort></p>
    <p name="psi"><sortIndices name="si"><number>3</number><number>1</number><number>2</number></sortIndices>|<sortIndices extend="$si"><number>0</number></sortIndices></p>
    <p name="pu"><substitute name="u" type="text" match="b" replacement="a">b</substitute>|<substitute extend="$u">c</substitute></p>
    <graph name="gi"><intersection name="i">$l1 $l2</intersection><intersection extend="$i">$l3</intersection></graph>
expect:
    showsOf:
        - { name: pr, shows: "a1, a2|⟦⟧" }
        - { name: ps, shows: "a|⟦⟧" }
        - { name: pc, shows: "a|⟦⟧|⟦⟧" }
        - { name: ph, shows: "a|⟦⟧" }
        - { name: po, shows: "1, 2|⟦⟧" }
        - { name: psi, shows: "2, 3, 1|⟦⟧" }
        - { name: pu, shows: "a|⟦⟧" }
        - { name: gi, shows: "[graph: point]⟦⟧" }
    diagnostics:
        - { level: error, marks: '<repeat extend="$r"><text>b</text></repeat>', quotes: ["$r"], code: doenet-e0057 }
        - { level: error, marks: '<select extend="$s"><option><text>b</text></option></select>', quotes: ["$s"], code: doenet-e0057 }
        - { level: error, marks: '<conditionalContent extend="$c"><case condition="true"><text>b</text></case></conditionalContent>', quotes: ["$c"], code: doenet-e0057 }
        - { level: error, marks: '<conditionalContent extend="$c"><text>b</text></conditionalContent>', quotes: ["$c"], code: doenet-e0057 }
        - { level: error, marks: '<shuffle extend="$h"><text>b</text></shuffle>', quotes: ["$h"], code: doenet-e0057 }
        - { level: error, marks: '<sort extend="$o"><number>0</number></sort>', quotes: ["$o"], code: doenet-e0057 }
        - { level: error, marks: '<sortIndices extend="$si"><number>0</number></sortIndices>', quotes: ["$si"], code: doenet-e0057 }
        - { level: error, marks: '<substitute extend="$u">c</substitute>', quotes: ["$u"], code: doenet-e0057 }
        - { level: error, marks: '<intersection extend="$i">$l3</intersection>', quotes: ["$i"], code: doenet-e0057 }
```

```yaml case
name: an extend in error stays the same error as its source's content, or the entry its index picks, changes, and through a reload
principle: DIAGNOSTICS-1.1
doenetML: |
    <number name="n">2</number><updateValue name="one" target="$n" newValue="1"/><updateValue name="two" target="$n" newValue="2"/>
    <repeat name="r" for="1 2" valueName="v"><sequence from="1" to="$v"/></repeat>
    <p name="p0"><repeatForSequence name="x" length="$n" valueName="v"><text>a$v</text></repeatForSequence></p>
    <p name="pr">$r[$n]</p>
    <p name="p1"><repeatForSequence extend="$x" length="3"/>|<repeatForSequence extend="$x"><text>z</text></repeatForSequence>|<sequence extend="$r[$n]" to="5"/>|after</p>
expect: &a
    showsOf: [{ name: p0, shows: "a1, a2" }, { name: pr, shows: "1, 2" }, { name: p1, shows: "⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics: &d
        - { level: error, marks: '<repeatForSequence extend="$x" length="3"/>', quotes: [length, "$x"], code: doenet-e0056 }
        - { level: error, marks: <repeatForSequence extend="$x"><text>z</text></repeatForSequence>, quotes: ["$x"], code: doenet-e0057 }
        - { level: error, marks: '<sequence extend="$r[$n]" to="5"/>', quotes: [to, "$r[$n]"], code: doenet-e0056 }
steps:
    - { do: click, name: one, expect: { showsOf: [{ name: p0, shows: "a1" }, { name: pr, shows: "1" }, { name: p1, shows: "⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *d } }
    - { do: reload, expect: { showsOf: [{ name: p0, shows: "a1" }, { name: pr, shows: "1" }, { name: p1, shows: "⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *d } }
    - { do: click, name: two, expect: *a }
```

```yaml case
name: an attribute written as a reference on an extend of a select or a conditional is one error, and nothing is said of its value
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="2"/>
    <p name="p"><select name="s"><option><text>a</text></option></select>|<select extend="$s" withReplacement="$b" numToSelect="$n"/></p>
    <p name="q"><conditionalContent name="c"><case condition="false"><text>b</text></case><else><text>a</text></else></conditionalContent>|<conditionalContent extend="$c" condition="$b"/></p>
expect:
    showsOf: [{ name: p, shows: "a|⟦⟧" }, { name: q, shows: "a|⟦⟧" }]
    diagnostics:
        - { level: error, marks: '<select extend="$s" withReplacement="$b" numToSelect="$n"/>', quotes: [withReplacement, "$s"], code: doenet-e0056 }
        - { level: error, marks: '<select extend="$s" withReplacement="$b" numToSelect="$n"/>', quotes: [numToSelect, "$s"], code: doenet-e0056 }
        - { level: error, marks: '<conditionalContent extend="$c" condition="$b"/>', quotes: [condition, "$c"], code: doenet-e0056 }
expectedFailures:
    cells:
        ref: "#4987"
        reason: "only the first attribute is reported"
        fails:
            - 'after the load: no error at "<select extend=\"$s\" withReplacement=\"$b\" numToSelect=\"$n\"/>"'
```

```yaml case
name: "`type` on an extend of a list with a type, of a copy of a list or of an extend of one is one error at the attribute, which suggests a copy"
principle: LISTS-2.8
doenetML: |
    <p name="p"><list name="a" type="math">1</list>|<list extend="$a" type="math"/></p>
    <p name="q"><list name="l">2</list>|<list name="b" copy="$l"/>|<list extend="$b" type="text"/></p>
    <p name="r"><list name="m" type="math">3</list>|<list name="c" extend="$m"/>|<list extend="$c" type="number"/></p>
expect:
    showsOf: [{ name: p, shows: "1|⟦⟧" }, { name: q, shows: "2|2|⟦⟧" }, { name: r, shows: "3|3|⟦⟧" }]
    diagnostics:
        - { level: error, marks: type="math", quotes: ["$a", copy], code: doenet-e0056 }
        - { level: error, marks: type="text", quotes: ["$b", copy], code: doenet-e0056 }
        - { level: error, marks: type="number", quotes: ["$c", copy], code: doenet-e0056 }
expectedFailures:
    cells:
        ref: "#4988"
        reason: "a type other than the source's is another error, at the tag"
        fails:
            - 'after the load: no error at "type=\"text\""'
            - 'after the load: no error at "type=\"number\""'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$b\" type=\"text\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$c\" type=\"number\"/>"'
```

```yaml case
name: a choice input and its extends, one named and one disabled, share one selection, which a bare reference shows too, through a reload
doenetML: |
    <choiceInput name="ci"><shortDescription>pick</shortDescription><choice>a</choice><choice>b</choice></choiceInput>
    <p name="b">$ci</p>
    <choiceInput extend="$ci" name="e"/>
    <choiceInput extend="$ci" name="d" disabled/>
    <p name="p">$ci.selectedIndex $ci.selectedValue|$e.selectedIndex $e.selectedValue|$ci.disabled $e.disabled $d.disabled</p>
    <p name="pd">$d.selectedIndex $d.selectedValue</p>
expect: { showsOf: [{ name: b, shows: "＿" }, { name: p, shows: "＿ ＿|＿ ＿|false false true" }, { name: pd, shows: "＿ ＿" }] }
steps:
    - { do: choose, name: e, index: 2, expect: { showsOf: [{ name: b, shows: "b" }, { name: p, shows: "2 b|2 b|false false true" }, { name: pd, shows: "2 b" }] } }
    - { do: reload, expect: { showsOf: [{ name: b, shows: "b" }, { name: p, shows: "2 b|2 b|false false true" }, { name: pd, shows: "2 b" }] } }
    - { do: choose, name: d, text: a, expect: { showsOf: [{ name: b, shows: "b" }, { name: p, shows: "2 b|2 b|false false true" }, { name: pd, shows: "2 b" }] } }
    - { do: choose, name: ci, text: a, expect: { showsOf: [{ name: b, shows: "a" }, { name: p, shows: "1 a|1 a|false false true" }, { name: pd, shows: "1 a" }] } }
```

```yaml case
name: choices or shuffleOrder in an extend of a choice input are an error that names it, and the choice input keeps its own choices
doenetML: |
    <choiceInput name="ci"><shortDescription>pick</shortDescription><choice>a</choice><choice>b</choice></choiceInput>
    <p name="p"><choiceInput extend="$ci"><choice>c</choice></choiceInput>|<choiceInput extend="$ci" shuffleOrder/>|$ci.numChoices|after</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|2|after" }]
    diagnostics:
        - { level: error, marks: '<choiceInput extend="$ci"><choice>c</choice></choiceInput>', quotes: ["$ci"], code: doenet-e0058 }
        - { level: error, marks: '<choiceInput extend="$ci" shuffleOrder/>', quotes: ["$ci", shuffleOrder], code: doenet-e0059 }
```

```yaml case
name: a case, an else or an option extended in a section, by its own tag or as a bare reference, is an error there, and the rest is shown
doenetML: |
    <p name="p"><conditionalContent><case name="c" condition="true"><text>a</text></case></conditionalContent>|<conditionalContent><case condition="false"><text>a</text></case><else name="e"><text>b</text></else></conditionalContent>|<select><option name="o"><text>c</text></option></select></p>
    <section name="s1"><case extend="$c"/></section>
    <section name="s2"><else extend="$e"/></section>
    <section name="s3"><option extend="$o"/></section>
    <section name="s4">$o</section>
    <p name="q">after</p>
expect:
    shows: "a|b|c ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ after"
    diagnostics:
        - { level: error, marks: '<case extend="$c"/>', quotes: [<case>, <conditionalContent>], code: doenet-e0061 }
        - { level: error, marks: '<else extend="$e"/>', quotes: [<else>, <conditionalContent>], code: doenet-e0061 }
        - { level: error, marks: '<option extend="$o"/>', quotes: [<option>, <select>], code: doenet-e0061 }
        - { level: error, marks: '$o', quotes: [<option>, <select>], code: doenet-e0061 }
expectedFailures:
    cells:
        ref: "#4990"
        reason: "an else is no tag, and an option's name is unknown"
        fails:
            - 'after the load: no error at "<else extend=\"$e\"/>"'
            - 'after the load: no error at "<option extend=\"$o\"/>"'
            - 'after the load: no error at "$o"'
            - 'after the load: unexpected error doenet-e0002 at "<else extend=\"$e\"/>"'
            - "after the load: unexpected error doenet-e0104 at \"$o\""
```

```yaml case
name: an extend of a paragraph by an index a button writes, with a child of its own, follows the index and keeps the child, through a reload
principle: REFERENCES-1.1
doenetML: |
    <number name="n">1</number><updateValue name="u" target="$n" newValue="2"/><repeat name="r" for="a b" valueName="v"><p>$v</p></repeat>
    <p name="p1" extend="$r[$n]">!</p>
expect: { showsOf: [{ name: p1, shows: "a!" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p1, shows: "b!" }] } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "b!" }] } }
```

```yaml case
name: content written in an extend of a value or an object is an error at the extend, a box in its place, beside a label or a description too, the same after a reload
doenetML: |
    <setup><math name="m">x</math><text name="t">hi</text><number name="n">2</number><boolean name="b">true</boolean><not name="nt">true</not><m name="e">x</m><point name="P">(1,2)</point><function name="f">x^2</function></setup>
    <p name="p"><math extend="$m">+1</math>|<text extend="$t"> there</text>|<number extend="$n">5</number>|<boolean extend="$b">false</boolean>|<not extend="$nt">false</not>|<and extend="$b">true</and>|<math extend="$n">+1</math>|<m extend="$e">+1</m>|<point extend="$P">(3,4)</point>|<function extend="$f">x^3</function></p>
    <p name="q"><number extend="$n"><label>L</label>5</number>|<text extend="$t"><label>L</label> there</text>|<point extend="$P"><label>L</label>(3,4)</point>|<point extend="$P"><shortDescription>S</shortDescription>(3,4)</point></p>
expect: &boxes
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: '<math extend="$m">+1</math>', quotes: [$m] }
        - { level: error, marks: '<text extend="$t"> there</text>', quotes: [$t] }
        - { level: error, marks: '<number extend="$n">5</number>', quotes: [$n] }
        - { level: error, marks: '<boolean extend="$b">false</boolean>', quotes: [$b] }
        - { level: error, marks: '<not extend="$nt">false</not>', quotes: [$nt] }
        - { level: error, marks: '<and extend="$b">true</and>', quotes: [$b] }
        - { level: error, marks: '<math extend="$n">+1</math>', quotes: [$n] }
        - { level: error, marks: '<m extend="$e">+1</m>', quotes: [$e] }
        - { level: error, marks: '<point extend="$P">(3,4)</point>', quotes: [$P] }
        - { level: error, marks: '<function extend="$f">x^3</function>', quotes: [$f] }
        - { level: error, marks: '<number extend="$n"><label>L</label>5</number>', quotes: [$n] }
        - { level: error, marks: '<text extend="$t"><label>L</label> there</text>', quotes: [$t] }
        - { level: error, marks: '<point extend="$P"><label>L</label>(3,4)</point>', quotes: [$P] }
        - { level: error, marks: '<point extend="$P"><shortDescription>S</shortDescription>(3,4)</point>', quotes: [$P] }
steps:
    - { do: reload, expect: *boxes }
```

```yaml case
name: content written in an extend of a mathInput is an error at the extend, a box in its place, the same after a reload
doenetML: |
    <mathInput name="s"/><mathInput extend="$s">y</mathInput>
expect: &a
    shows: "[] ⟦⟧"
    diagnostics: [{ level: error, marks: '<mathInput extend="$s">y</mathInput>', quotes: [$s] }]
steps:
    - { do: reload, expect: *a }
```

```yaml case
name: a label, a shortDescription or a description alone in an extend of a tag that takes none is an error at the extend, a box in its place, and a reference to it is a blank, the same after a reload
principle: DIAGNOSTICS-2.5
doenetML: |
    <setup><number name="n">2</number><text name="t">hi</text><math name="m">x</math><m name="e">x</m><boolean name="b">true</boolean><point name="P">(1,2)</point></setup>
    <p name="p"><number name="x1" extend="$n"><label>L</label></number>|<text extend="$t"> <label>L</label> </text>|<math extend="$m"><shortDescription>S</shortDescription></math>|<m extend="$e"><label>L</label></m>|<boolean extend="$b"><label>L</label></boolean>|<point extend="$P"><shortDescription>S</shortDescription></point>|<number extend="$n"><label>L</label><description>D</description></number></p>
    <p name="q">$x1|$n</p>
expect: &a
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "＿|2" }]
    diagnostics:
        - { level: error, marks: '<number name="x1" extend="$n"><label>L</label></number>', quotes: [$n, <label>] }
        - { level: error, marks: '<text extend="$t"> <label>L</label> </text>', quotes: [$t, <label>] }
        - { level: error, marks: '<math extend="$m"><shortDescription>S</shortDescription></math>', quotes: [$m, <shortDescription>] }
        - { level: error, marks: '<m extend="$e"><label>L</label></m>', quotes: [$e, <label>] }
        - { level: error, marks: '<boolean extend="$b"><label>L</label></boolean>', quotes: [$b, <label>] }
        - { level: error, marks: '<point extend="$P"><shortDescription>S</shortDescription></point>', quotes: [$P, <shortDescription>] }
        - { level: error, marks: '<number extend="$n"><label>L</label><description>D</description></number>', quotes: [$n, <label>, <description>] }
steps:
    - { do: reload, expect: *a }
```

```yaml case
name: content written in an extend of a property is an error at the extend, a box in its place, and a reference to it is a blank, the same after a reload
principle: DIAGNOSTICS-2.5
doenetML: |
    <setup><line name="l" through="(0,0) (1,2)"/></setup>
    <p name="p"><number name="x" extend="$l.slope">5</number>|$l.slope|<math>$x</math></p>
expect: &a
    showsOf: [{ name: p, shows: "⟦⟧|2|＿" }]
    diagnostics: [{ level: error, marks: '<number name="x" extend="$l.slope">5</number>', quotes: [$l.slope] }]
steps:
    - { do: reload, expect: *a }
```

```yaml case
name: content written in an extend of a list's entry or of a polygon's vertex is an error at the extend, a box in its place, and a reference to it is a blank, the same after a reload
principle: DIAGNOSTICS-2.5
doenetML: |
    <setup><list name="ml" type="math">a b</list><polygon name="g" vertices="(1,2) (3,4) (5,6)"/></setup>
    <p name="p"><math name="y" extend="$ml[1]">+1</math>|<point name="z" extend="$g.vertices[1]">(3,4)</point></p>
    <p name="q"><math>$y</math>|<math>$z</math></p>
expect: &a
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }, { name: q, shows: "＿|＿" }]
    diagnostics:
        - { level: error, marks: '<math name="y" extend="$ml[1]">+1</math>', quotes: ["$ml[1]"] }
        - { level: error, marks: '<point name="z" extend="$g.vertices[1]">(3,4)</point>', quotes: ["$g.vertices[1]"] }
steps:
    - { do: reload, expect: *a }
```

```yaml case
name: content written in an extend in a case not shown is an error at load, its box at the case's place from the start, through a reload
doenetML: |
    <booleanInput name="b"/><setup><line name="l" through="(0,0) (1,2)"/><math name="s">x</math></setup>
    <conditionalContent><case condition="$b"><number extend="$l.slope">5</number>|<math extend="$s">+1</math></case></conditionalContent>
expect:
    shows: "[false] ⟦⟧ ⟦⟧"
    diagnostics: &d
        - { level: error, marks: '<number extend="$l.slope">5</number>', quotes: [$l.slope] }
        - { level: error, marks: '<math extend="$s">+1</math>', quotes: [$s] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] ⟦⟧|⟦⟧", diagnostics: *d } }
    - { do: reload, expect: { shows: "[true] ⟦⟧|⟦⟧", diagnostics: *d } }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box in the case that isn't shown"
        fails:
            - "after the load: shows"
```

```yaml case
name: a label alone in an extend of a number, in a case not shown, is an error at load, its box at the case's place from the start
doenetML: |
    <booleanInput name="b"/><setup><number name="n">2</number></setup>
    <conditionalContent><case condition="$b"><number extend="$n"><label>L</label></number></case></conditionalContent>
expect:
    shows: "[false] ⟦⟧"
    diagnostics: &d
        - { level: error, marks: '<number extend="$n"><label>L</label></number>', quotes: [$n, <label>] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] ⟦⟧", diagnostics: *d } }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box in the case that isn't shown"
        fails:
            - "after the load: shows"
```

```yaml case
name: the forms to write in place of an extend with content make a new value or object, with no diagnostic
doenetML: |
    <setup><math name="m">x</math><text name="t">hi</text><m name="e">x</m><point name="P">(1,2)</point><number name="n">2</number><boolean name="b">true</boolean><not name="nt">true</not></setup>
    <p name="p"><math>$m+1</math>|<text>$t there</text>|<m>$e+1</m>|<number>$n 5</number>|<boolean>$b and false</boolean>|<not>$nt and false</not>|<and>$b true</and>|<point copy="$P">(3,4)</point>|$P</p>
expect: { showsOf: [{ name: p, shows: "x + 1|hi there|x+1|10|false|true|true|(3, 4)|(1, 2)" }] }
```

```yaml case
name: a label, a shortDescription or a description is allowed in an extend of a point, an input, an angle or a graph, which stays linked
doenetML: |
    <graph name="g"><shortDescription>A</shortDescription><point name="P">(1,2)</point><point name="P2" extend="$P"><label>Q</label></point></graph>
    <graph name="g2" extend="$g"><shortDescription>S</shortDescription></graph>
    <mathInput name="mi"><label>K</label></mathInput><mathInput name="mi2" extend="$mi"><label>L</label><shortDescription>T</shortDescription></mathInput>
    <angle name="A">pi/2</angle><angle name="A2" extend="$A"><label>An angle</label></angle>
    <textInput name="ti"><label>M</label></textInput><textInput name="ti2" extend="$ti"><description>D</description></textInput>
    <p name="p">$P2.label|$mi2.label|$mi2.shortDescription|$A2.label|$ti2.label|$g2.shortDescription|$g.shortDescription|$mi.label|[$P.label]</p>
    <p name="q">$P2|$g2.P|$ti2</p>
expect:
    showsOf: [{ name: p, shows: "Q|L|T|An angle|M|S|A|K|[]" }, { name: q, shows: "(1, 2)|(1, 2)|" }]
    renders: { ti2: { description: D } }
steps:
    - { do: drag, name: P, to: [3, 4], expect: { showsOf: [{ name: q, shows: "(3, 4)|(3, 4)|" }] } }
    - { do: typeText, name: ti, value: "hi", expect: { showsOf: [{ name: q, shows: "(3, 4)|(3, 4)|hi" }] } }
    - { do: typeMath, name: mi, value: "5", expect: { references: [{ ref: $mi2, value: 5 }], showsOf: [{ name: p, shows: "Q|L|T|An angle|M|S|A|K|[]" }] } }
```

```yaml case
name: an extend bare, named or given only a look shows its source, no error, and follows it
principle: INHERITANCE-1.5
doenetML: |
    <math name="m">x</math><updateValue name="u" target="$m" newValue="1.2345"/><point name="P">(1,2)</point>
    <p name="p"><math extend="$m"/>|<point name="P2" extend="$P" styleNumber="2"/>|$P2.styleNumber|$P.styleNumber</p><p name="q"><math name="m2" extend="$m" displayDigits="2"/></p>
expect: &a
    showsOf: [{ name: p, shows: "x|(1, 2)|2|1" }, { name: q, shows: "x" }]
    diagnostics: &d [{ level: info, marks: 'styleNumber="2"' }]
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "1.23|(1, 2)|2|1" }, { name: q, shows: "1.2" }], diagnostics: *d } }
```

```yaml case
name: a starting value on an extend of an input is ignored, with a warning, and the two stay one input
principle: DIAGNOSTICS-2.8
doenetML: |
    <mathInput name="o" prefill="3"/><mathInput name="e" extend="$o" prefill="4"/>
    <textInput name="t" prefill="a"/><textInput name="u" extend="$t" prefill="b"/>
    <booleanInput name="b"/><booleanInput name="d" extend="$b" prefill="true"/>
    <math name="m">9</math><mathInput name="f" extend="$o" bindValueTo="$m"/>
expect:
    shows: "[3] [3] [a] [a] [false] [false] 9 [3]"
    diagnostics: &d
        - { level: warning, marks: prefill="4" }
        - { level: warning, marks: prefill="b" }
        - { level: warning, marks: prefill="true" }
        - { level: warning, marks: bindValueTo="$m" }
steps:
    - { do: typeMath, name: e, value: "8", expect: { shows: "[8] [8] [a] [a] [false] [false] 9 [8]", diagnostics: *d } }
    - { do: typeText, name: u, value: c, expect: { shows: "[8] [8] [c] [c] [false] [false] 9 [8]", diagnostics: *d } }
expectedFailures:
    js:
        ref: "#4827"
        reason: "a starting value on an extend of these inputs is ignored, but with no warning"
        fails:
            - 'no warning at "prefill=\"4\""'
            - 'no warning at "prefill=\"b\""'
            - 'no warning at "prefill=\"true\""'
            - 'no warning at "bindValueTo=\"$m\""'
```

```yaml case
name: a starting value on an extend of a slider or a choice input is ignored, with a warning
principle: DIAGNOSTICS-2.8
doenetML: |
    <slider name="s" from="1" to="5" initialValue="3"/><slider name="t" extend="$s" initialValue="4"/>
    <choiceInput name="ci" preselectChoice="1"><choice>a</choice><choice>b</choice></choiceInput><choiceInput name="di" extend="$ci" preselectChoice="2"/>
    <p name="p">$s $t|$ci $di</p>
expect:
    showsOf: [{ name: p, shows: "3 3|a a" }]
    diagnostics: &d
        - { level: warning, marks: initialValue="4" }
        - { level: warning, marks: preselectChoice="2" }
steps:
    - { do: slide, name: t, to: 5, expect: { showsOf: [{ name: p, shows: "5 5|a a" }], diagnostics: *d } }
    - { do: choose, name: di, index: 2, expect: { showsOf: [{ name: p, shows: "5 5|b b" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#4827"
        reason: "a starting value on an extend is taken, with no warning"
        fails:
            - "after the load: p shows"
            - 'no warning at "initialValue=\"4\""'
            - 'no warning at "preselectChoice=\"2\""'
            - "after step 1 (slide): p shows"
```

```yaml case
name: an attribute that changes what an extend of an extend shows is an error at it, once in an iteration too, while the source follows an input
principle: DIAGNOSTICS-2.4
doenetML: |
    <mathInput name="n" prefill="3"/><setup><sequence name="s" to="$n"/><sequence name="e" extend="$s"/></setup>
    <p>[<sequence extend="$e" to="5"/>]</p><repeatForSequence length="2"><p>[<sequence extend="$s" to="6"/>]</p></repeatForSequence><p>$e</p>
expect:
    shows: "[3] [⟦⟧] [⟦⟧] [⟦⟧] 1, 2, 3"
    diagnostics:
        - { level: info, marks: 'to="$n"' }
        - { level: error, marks: '<sequence extend="$e" to="5"/>', quotes: ['to', '$e'] }
        - { level: error, marks: '<sequence extend="$s" to="6"/>', quotes: ['to', '$s'] }
steps:
    - { do: typeMath, name: n, value: "4", expect: { shows: "[4] [⟦⟧] [⟦⟧] [⟦⟧] 1, 2, 3, 4" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
name: an extend that changes only how its source shows, or a group's extend with more in it, and a copy that changes what it makes, have no diagnostic
principle: [COPIES-1.1, PLACEMENT-1.2]
doenetML: |
    <setup><sequence name="s" type="math" from="1.2345" to="3.2345"/><repeatForSequence name="r" from="1" to="2" valueName="v"><number>$v</number></repeatForSequence><group name="g"><text>a</text></group></setup>
    <p name="p1"><sequence extend="$s" displayWithCommas="false" displayDigits="2" hide="false" fixed/></p><p name="p2"><sequence copy="$s" to="5.2345"/></p>
    <p name="p3"><repeatForSequence extend="$r" displayWithCommas="false">  </repeatForSequence></p><p name="p4"><group extend="$g"><text>x</text></group></p><p name="p5"><number extend="$s[2]" displayDigits="3"/></p>
expect:
    showsOf:
        - { name: p1, shows: "1.2 2.2 3.2" }
        - { name: p2, shows: "1.23, 2.23, 3.23, 4.23, 5.23" }
        - { name: p3, shows: "1 2" }
        - { name: p4, shows: "a x" }
        - { name: p5, shows: "2.23" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is an attribute a sequence and a repeat don't have"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p3 shows'
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
principle: NAMES-1.3
name: a reference to an entry with an index past it, on a tag, is an error
doenetML: |
    <graph><point name="P"/><polyline name="pg" vertices="(1,2) (3,4)"/></graph><p name="p"><text extend="$P.styleDescription[1]"/> <math extend="$pg.vertices[1][1][1]"/> a</p>
expect:
    showsOf: [{ name: p, shows: "＿ ⟦⟧ ＿ ⟦⟧ a" }]
    diagnostics:
        - { level: error, marks: '$P.styleDescription[1]' }
        - { level: error, marks: '$pg.vertices[1][1][1]' }
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "a warning at the tag, with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$P.styleDescription[1]"'
            - 'after the load: no error at "$pg.vertices[1][1][1]"'
            - 'after the load: unexpected warning doenet-w0100 at "<text extend=\"$P.styleDescription[1]\"/>"'
            - 'after the load: unexpected warning doenet-w0100 at "<math extend=\"$pg.vertices[1][1][1]\"/>"'
```

```yaml case
name: an extend of a selection that writes a parameter is that error alone, though the parameter reads an input
principle: DIAGNOSTICS-2.4
doenetML: |
    <variantControl uniqueVariants="false"/><mathInput name="n" prefill="1"/><selectFromSequence name="a" from="5" to="5"/><p name="p"><selectFromSequence extend="$a" to="$n"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: '<selectFromSequence extend="$a" to="$n"/>' }
```

```yaml case
name: a button in an extend of a module adds a copy of a list to the section both show
doenetML: |
    <module name="m">
      <section name="g"><p>a</p></section>
      <list name="l" type="number">1 2</list>
      <updateValue name="u" target="$l" newValue="3 4"/>
      <callAction name="add" target="$g" actionName="addChildren"><label>add</label><list type="number" copyWithState="$l"/></callAction>
    </module>
    <module name="m2" extend="$m"/>
expect:
    showsOf: [{ name: m.g, shows: "a" }, { name: m2.g, shows: "a" }]
steps:
    - { do: click, name: m2.add, expect: { showsOf: [{ name: m.g, shows: "a 1, 2" }, { name: m2.g, shows: "a 1, 2" }] } }
expectedFailures:
    cells:
        ref: "#5602"
        reason: "the extend is refused"
        fails:
            - "after the load: showsOf m2.g: it does not resolve (notFound)"
            - 'after the load: unexpected error cells-uncopyable-type at "<module name=\"m2\" extend=\"$m\"/>'
            - 'after step 1 (click): Error: "m2.add" does not resolve: notFound'
```

```yaml case
name: an extend of a conditional or a select that holds an answer, or a choice input, in every branch is an extend of it, with the same errors, and showCorrectness on it is allowed
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><answer><mathInput/><award><when>true</when></award></answer></case><else><answer><mathInput/><award><when>true</when></award></answer></else></conditionalContent>
    <select name="s"><option><answer><mathInput/><award><when>true</when></award></answer></option></select>
    <select name="sc"><option><choiceInput><shortDescription>c</shortDescription><choice>a</choice></choiceInput></option></select>
    <answer name="e1" extend="$cc" weight="2"/><answer name="e2" extend="$cc"><textInput/></answer><answer name="e3" extend="$cc" showCorrectness="false"/><answer name="e4" extend="$s" weight="3"/>
    <choiceInput name="e5" extend="$sc"><choice>b</choice></choiceInput>
expect:
    diagnostics:
        - { level: error, marks: '<answer name="e1" extend="$cc" weight="2"/>', code: doenet-e0083 }
        - { level: error, marks: '<answer name="e2" extend="$cc"><textInput/></answer>', code: doenet-e0084 }
        - { level: error, marks: '<answer name="e4" extend="$s" weight="3"/>', code: doenet-e0083 }
        - { level: error, marks: '<choiceInput name="e5" extend="$sc"><choice>b</choice></choiceInput>', code: doenet-e0058 }
expectedFailures:
    cells:
        ref: "#5849"
        reason: "the extend with showCorrectness is refused"
        fails:
            - 'after the load: unexpected error cells-uncopyable-type at "<answer name=\"e3\" extend=\"$cc\" showCorrectness=\"false\"/>"'
```

```yaml case
principle: [REFERENCES-1.9, COPIES-1.1, LISTS-2.3]
name: a tag of its own kind made from each kind of collection, by extend and by copy, and a list made from it, hold its items, with no diagnostic
doenetML: |
    <setup>
        <list name="a">3 1 2</list><list name="b"><point>(3,4)</point><point>(1,2)</point></list><list name="c" type="text">c a b</list><list name="d" type="boolean">true false</list><list name="e" type="vector">(3,4) (1,2)</list><list name="f" type="interval">[3,4] (1,2)</list><sequence name="g" from="3" step="-1" length="3"/>
        <group name="G"><math>3</math><math>1</math></group><collect name="h" componentType="math" from="$G"/><sort name="i">3 1 2</sort><repeat name="j" for="3 1 2" valueName="v"><math>$v</math></repeat><point name="P" xs="3 1 2"/><polygon name="Q" vertices="(3,4) (1,2) (5,6)"/><conditionalContent name="cc"><case condition="true"><repeat name="r" for="3 1" valueName="v"><math>$v</math></repeat></case></conditionalContent>
    </setup>
    <p name="p"><list extend="$a"/>|<list extend="$b"/>|<list extend="$c"/>|<list extend="$d"/>|<list extend="$e"/>|<list extend="$f"/>|<sequence extend="$g"/>|<collect extend="$h"/>|<sort extend="$i"/>|<repeat extend="$j"/>|<list extend="$P.xs"/>|<list extend="$Q.vertices"/>|<list extend="$cc.r"/></p>
    <p name="q"><list copy="$a"/>|<list copy="$b"/>|<list copy="$c"/>|<list copy="$d"/>|<list copy="$e"/>|<list copy="$f"/>|<sequence copy="$g"/>|<collect copy="$h"/>|<sort copy="$i"/>|<repeat copy="$j"/>|<list copy="$P.xs"/>|<list copy="$Q.vertices"/></p>
    <p name="l"><list extend="$g"/>|<list extend="$h"/>|<list extend="$i"/>|<list extend="$j"/></p>
expect:
    showsOf:
        - { name: p, shows: "3, 1, 2|(3, 4), (1, 2)|c, a, b|true, false|(3, 4), (1, 2)|[3, 4], (1, 2)|3, 2, 1|3, 1|1, 2, 3|3, 1, 2|3, 1, 2|(3, 4), (1, 2), (5, 6)|3, 1" }
        - { name: q, shows: "3, 1, 2|(3, 4), (1, 2)|c, a, b|true, false|(3, 4), (1, 2)|[3, 4], (1, 2)|3, 2, 1|3, 1|1, 2, 3|3, 1, 2|3, 1, 2|(3, 4), (1, 2), (5, 6)" }
        - { name: l, shows: "3, 2, 1|3, 1|1, 2, 3|3, 1, 2" }
```

### REFERENCES-1.10: what an extend holds is reached through the extend's own name; a reference with no name makes no names

**Rule.** With `<p name="e" extend="$p"/>`, `$e.t` reaches e's own counterpart of p's `t`, linked to
it; the same holds for a list's extend and an extend of an extend. A reference with no name of its
own adds no names to the document, also when the path goes through an ancestor, whose name doesn't
help: name the reference to reach into it.

**Examples.**
| Written | Result |
|---|---|
| `<p name="p"><text name="t">hi</text></p><p name="e" extend="$p"/><p>$e.t</p>` | shows `hi hi hi` |
| `<list name="l"><math name="h">x</math> 2</list><list name="e" extend="$l"/><p>$e.h</p>` | shows `x, 2 x, 2 x` |
| `<p name="p"><text name="t">hi</text></p><section name="sec1">$p</section><p>$sec1.t</p>` | shows `hi hi`, then an error box; an error at `$sec1.t` |

**Exceptions.** An index into an extend of a `<group>`: LISTS-2.4. Names inside a copy:
COPIES-1.13. How a name is found: NAMES-1.4.

**Related.** NAMES-1.4, COPIES-1.13, REFERENCES-1.6.

**Status.** Known violations: #2674 (a path through a reference with no name is a blank, with no
error).

**Cases.**

```yaml case
name: what an extend holds is reached through its name
doenetML: <p name="p"><text name="t">hi</text></p><p name="e" extend="$p"/><p>$e.t</p>
expect: { shows: hi hi hi }
```

```yaml case
name: a name in a list is reached through the list's extend
doenetML: <list name="l"><math name="h">x</math> 2</list><list name="e" extend="$l"/><p>$e.h</p>
expect: { shows: "x, 2 x, 2 x" }
```

```yaml case
name: a reference with no name adds no names, even through an ancestor
doenetML: <p name="p"><text name="t">hi</text></p><section name="sec1">$p</section><p>$sec1.t</p>
expect:
    shows: hi hi ⟦e0104⟧
    diagnostics:
        - { level: error, marks: $sec1.t, code: doenet-e0104 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a blank, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$sec1.t"'
```

```yaml case
name: a point inside a graph's extend, reached through the extend's name, drags the original
doenetML: |
    <graph name="g1"><point name="P">(1,2)</point></graph>
    <graph name="g2" extend="$g1"/>
expect:
    references:
        - { ref: $P.coords, value: "(1,2)" }
        - { ref: $g2.P.coords, value: "(1,2)" }
steps:
    - do: drag
      name: g2.P
      to: [3, 4]
      expect:
          references:
              - { ref: $P.coords, value: "(3,4)" }
              - { ref: $g2.P.coords, value: "(3,4)" }
    - do: drag
      name: P
      to: [-5, 6]
      expect:
          references:
              - { ref: $P.coords, value: "(-5,6)" }
              - { ref: $g2.P.coords, value: "(-5,6)" }
```

```yaml case
name: groups extended inside groups that are extended are reached through each extend's name, and follow their source
doenetML: |
    <textInput name="animal" prefill="fox"/>
    <group name="g1">
      <p name="ap">The $animal.</p>
      <group name="g2">
        <p name="bp">A $animal.</p>
        <p extend="$ap" name="ap2"/>
        <group name="g3"><p extend="$bp" name="bp2"/></group>
        <group extend="$g3" name="g4"/>
      </group>
      <group extend="$g2" name="g5"/>
    </group>
    <group extend="$g1" name="g6"/>
expect:
    showsOf:
        - { name: g4.bp2, shows: "A fox." }
        - { name: g5.bp, shows: "A fox." }
        - { name: g5.ap2, shows: "The fox." }
        - { name: g5.g4.bp2, shows: "A fox." }
        - { name: g6.ap, shows: "The fox." }
        - { name: g6.bp, shows: "A fox." }
        - { name: g6.ap2, shows: "The fox." }
        - { name: g6.g4.bp2, shows: "A fox." }
        - { name: g6.g5.bp, shows: "A fox." }
        - { name: g6.g5.ap2, shows: "The fox." }
        - { name: g6.g5.g4.bp2, shows: "A fox." }
steps:
    - do: typeText
      name: animal
      value: beetle
      expect:
          showsOf:
              - { name: g4.bp2, shows: "A beetle." }
              - { name: g5.bp, shows: "A beetle." }
              - { name: g5.ap2, shows: "The beetle." }
              - { name: g5.g4.bp2, shows: "A beetle." }
              - { name: g6.ap, shows: "The beetle." }
              - { name: g6.bp, shows: "A beetle." }
              - { name: g6.ap2, shows: "The beetle." }
              - { name: g6.g4.bp2, shows: "A beetle." }
              - { name: g6.g5.bp, shows: "A beetle." }
              - { name: g6.g5.ap2, shows: "The beetle." }
              - { name: g6.g5.g4.bp2, shows: "A beetle." }
```

```yaml case
name: an extend of a container holding a repeat shares its iterations' state
doenetML: <p name="p"><repeatForSequence name="r" from="1" to="3"><math>x</math></repeatForSequence></p><p name="q" extend="$p" /><mathInput name="mi" bindValueTo="$q.r[3]" />
expect: { shows: "x, x, x x, x, x [x]" }
steps:
    - do: typeMath
      name: mi
      value: "30"
      expect: { shows: "x, x, 30 x, x, 30 [30]" }
```

---

```yaml case
principle: NAMES-1.4
name: names in an extend of a list of each type, and of an extend of it, are reached through its name, before it or after, and a change through one reaches the source
doenetML: |
    <mathInput name="mi" prefill="x"/>
    <p>$e2.h $ne.n $te.t $be.b $ie.i $pe.A $ve.v $tue.tu $Pe.m.h</p>
    <list name="l" type="math"><math name="h">$mi</math> 2</list>
    <list name="e" extend="$l"/>
    <list name="e2" extend="$e"/>
    <setup>
    <list name="nl" type="number"><number name="n">3</number> 4</list><list name="ne" extend="$nl"/>
    <list name="tl" type="text"><text name="t">a</text> b</list><list name="te" extend="$tl"/>
    <list name="bl" type="boolean"><boolean name="b">true</boolean> false</list><list name="be" extend="$bl"/>
    <list name="il" type="interval"><interval name="i">(1,2)</interval> [3,4]</list><list name="ie" extend="$il"/>
    <list name="pl" type="point"><point name="A">(1,2)</point></list><list name="pe" extend="$pl"/>
    <list name="vl" type="vector"><vector name="v">(7,8)</vector></list><list name="ve" extend="$vl"/>
    <list name="tul" type="math"><math name="tu">(5,6)</math></list><list name="tue" extend="$tul"/>
    </setup>
    <p name="P"><list name="m" type="math"><math name="h">$mi</math></list></p>
    <p name="Pe" extend="$P"/>
    <p>$e.h $e2.h $Pe.m.h</p>
    <mathInput name="me" bindValueTo="$e2.h"/>
expect:
    shows: "[x] x 3 a true (1, 2) (1, 2) (7, 8) (5, 6) x x, 2 x, 2 x, 2 x x x x x [x]"
steps:
    - do: typeMath
      name: mi
      value: "y"
      expect:
          shows: "[y] y 3 a true (1, 2) (1, 2) (7, 8) (5, 6) y y, 2 y, 2 y, 2 y y y y y [y]"
    - do: typeMath
      name: me
      value: "z"
      expect:
          shows: "[z] z 3 a true (1, 2) (1, 2) (7, 8) (5, 6) z z, 2 z, 2 z, 2 z z z z z [z]"
```

```yaml case
name: the names of a list that extends another are reached through an extend of a paragraph, a group, a conditional, a select or a module holding it, and a change through one reaches the source
doenetML: |
    <mathInput name="mi" prefill="x" />
    <p>$Pe.Q.h $Pe2.Q.h</p>
    <list type="math" name="m"><math name="h">$mi</math> 3</list>
    <p name="P"><list name="Q" extend="$m" /></p>
    <p name="Pe" extend="$P" />
    <p name="Pe2" extend="$Pe" />
    <p>$Pe.Q | $Pe2.Q</p>
    <mathInput name="me" bindValueTo="$Pe2.Q.h" />
    <p>$g2.Q.h $cc2.Q.h $s.Q.h $s2.Q.h $M2.Q.h</p>
    <group name="g2" extend="$g" />
    <group name="g"><list name="Q" extend="$m" /></group>
    <conditionalContent name="cc"><case condition="true"><list name="Q" extend="$m" /></case></conditionalContent>
    <conditionalContent name="cc2" extend="$cc" />
    <select name="s"><option><list name="Q" extend="$m" /></option></select>
    <select name="s2" extend="$s" />
    <module name="M"><list name="Q" extend="$m" /></module>
    <module name="M2" extend="$M" />
expect: { shows: "[x]\nx x\nx, 3\nx, 3\nx, 3\nx, 3\nx, 3 | x, 3\n[x]\nx x x x x\nx, 3\nx, 3\nx, 3\nx, 3\nx, 3\nx, 3\nx, 3\nx, 3" }
steps:
    - { do: typeMath, name: me, value: "y", expect: { shows: "[y]\ny y\ny, 3\ny, 3\ny, 3\ny, 3\ny, 3 | y, 3\n[y]\ny y y y y\ny, 3\ny, 3\ny, 3\ny, 3\ny, 3\ny, 3\ny, 3\ny, 3" } }
```

```yaml case
principle: NAMES-1.4
name: names in a list are reached through an extend of a group holding it, an extend with maxNumber, an extend of an extend as its entries change, and extends in a repeat's iterations
doenetML: |
    <mathInput name="mi" prefill="x"/><mathInput name="k" prefill="2"/>
    <group name="g"><list name="gl" type="math"><math name="h">$mi</math> 3</list></group>
    <group name="g2" extend="$g"/>
    <list name="l" type="math"><math name="h">$mi</math> 2</list>
    <list name="m" extend="$l" maxNumber="1"/>
    <list name="nl" type="number"><number name="n">1</number><sequence from="5" length="$k"/></list>
    <list name="ne" extend="$nl"/>
    <list name="ne2" extend="$ne"/>
    <setup><list name="nums" type="number">1 2</list></setup>
    <repeat name="rp" for="$nums" valueName="v">
      <list name="rl" type="math"><math name="h">$v$mi</math> 5</list>
      <list name="re" extend="$rl"/>
      <p name="q">$re.h</p>
    </repeat>
    <p>$g2.gl.h | $g2.gl | $m.h | $m | $ne2.n | $ne2 | $rp[2].re.h</p>
expect: { shows: "[x][2] x, 3 x, 3 x, 2 x 1, 5, 6 1, 5, 6 1, 5, 6 1 x, 5 1 x, 5 1 x2 x, 5 2 x, 5 2 x x | x, 3 | x | x | 1 | 1, 5, 6 | 2 x", diagnostics: [{ level: info, marks: 'length="$k"' }] }
steps:
    - { do: typeMath, name: k, value: "4", expect: { shows: "[x][4] x, 3 x, 3 x, 2 x 1, 5, 6, 7, 8 1, 5, 6, 7, 8 1, 5, 6, 7, 8 1 x, 5 1 x, 5 1 x2 x, 5 2 x, 5 2 x x | x, 3 | x | x | 1 | 1, 5, 6, 7, 8 | 2 x" } }
    - { do: typeMath, name: mi, value: "y", expect: { shows: "[y][4] y, 3 y, 3 y, 2 y 1, 5, 6, 7, 8 1, 5, 6, 7, 8 1, 5, 6, 7, 8 1 y, 5 1 y, 5 1 y2 y, 5 2 y, 5 2 y y | y, 3 | y | y | 1 | 1, 5, 6, 7, 8 | 2 y" } }
    - { do: typeMath, name: k, value: "0", expect: { shows: "[y][0] y, 3 y, 3 y, 2 y 1 1 1 1 y, 5 1 y, 5 1 y2 y, 5 2 y, 5 2 y y | y, 3 | y | y | 1 | 1 | 2 y" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$k\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$k\""'
```

```yaml case
principle: NAMES-1.4
name: a math written with extend or copy in a list is reached through the list's extend, and one in a list in a p through the p's extend
doenetML: |
    <mathInput name="mi" prefill="x"/>
    <math name="m">$mi</math>
    <p>$e.h $e.k $E.pl.h</p>
    <list name="l" type="math"><math name="h" extend="$m"/><math name="k" copy="$m"/> 2</list>
    <list name="e" extend="$l"/>
    <p name="P"><list name="pl" type="math"><math name="h" extend="$m"/></list></p>
    <p name="E" extend="$P"/>
    <p>$e.h $e.k $E.pl.h</p>
    <p>$e | $E.pl</p>
expect: { shows: "[x] x x x x x, x, 2 x, x, 2 x x x x x x, x, 2 | x" }
steps:
    - { do: typeMath, name: mi, value: "y", expect: { shows: "[y] y y y y y, y, 2 y, y, 2 y y y y y y, y, 2 | y" } }
```

```yaml case
principle: [NAMES-1.4, NAMES-1.3]
name: names beneath a group, a repeat and a nested list in a list are reached through the list's extend
doenetML: |
    <mathInput name="mi" prefill="x"/>
    <list name="l" type="math">
      <group><math name="h">$mi</math></group>
      <repeat name="r" for="1 2" valueName="v"><math name="k">$v$mi</math></repeat>
      <list name="inner" type="math"><math name="j">2$mi</math> 3</list>
    </list>
    <list name="e" extend="$l"/>
    <p>$e.h | $e.r[2].k | $e.inner.j | $e</p>
expect: { shows: "[x] x, 1 x, 2 x, 2 x, 3 x, 1 x, 2 x, 2 x, 3 x | 2 x | 2 x | x, 1 x, 2 x, 2 x, 3" }
steps:
    - { do: typeMath, name: mi, value: "y", expect: { shows: "[y] y, 1 y, 2 y, 2 y, 3 y, 1 y, 2 y, 2 y, 3 y | 2 y | 2 y | y, 1 y, 2 y, 2 y, 3" } }
```

```yaml case
name: names inside a paragraph are reached through its extends, bare or in a section, with the name of the group they are in or without it
doenetML: |
    <p name="p1">values: <group name="grp"><number name="n1">1</number> <number name="n2">2</number></group> <number name="n3">3</number></p>
    <section name="s"><p extend="$p1" name="p2"/></section>
    <p extend="$p2" name="p2a"/>
    <div name="bare">$p2</div>
    <section extend="$s" name="s1a"/>
    <div name="bares">$s</div>
    <p name="q">$p1.n1 $p1.grp.n2 $p1.n3|$p2.n1 $p2.n2 $p2.n3|$s.p2.n1 $s.p2.grp.n2 $s.p2.n3|$p2a.grp.n1 $p2a.n2 $p2a.n3|$s1a.p2.n1 $s1a.p2.n2 $s1a.p2.n3</p>
expect: { showsOf: [{ name: q, shows: "1 2 3|1 2 3|1 2 3|1 2 3|1 2 3" }, { name: p1, shows: "values: 1 2 3" }, { name: s, shows: "values: 1 2 3" }, { name: p2a, shows: "values: 1 2 3" }, { name: s1a, shows: "values: 1 2 3" }, { name: bare, shows: "values: 1 2 3" }, { name: bares, shows: "values: 1 2 3" }] }
```

```yaml case
name: names inside an extend of the iteration an input picks, in a paragraph, a section and an extend, follow the input
doenetML: |
    <mathInput name="n" prefill="1"/>
    <repeatForSequence name="r" length="2" valueName="v"><group name="g"><p name="p1">values: <group name="h"><number name="n1">3$v</number></group></p><section name="s"><p extend="$p1" name="p2"/></section></group></repeatForSequence>
    <group extend="$r[$n]" name="t"/>
    <p name="q">$t.p1.n1|$t.s.p2.n1|$t.g.p2.h.n1</p>
expect: { showsOf: [{ name: q, shows: "3|3|3" }], diagnostics: [{ level: info, marks: '<group extend="$r[$n]" name="t"/>' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: q, shows: "6|6|6" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: q, shows: "＿|＿|＿" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: q, shows: "3|3|3" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<group extend=\"$r[$n]\" name=\"t\"/>"'
```

```yaml case
name: names inside an iteration's group, in a paragraph, its extends and an extend of the section holding one, are each iteration's own
principle: NAMES-1.3
doenetML: |
    <repeatForSequence name="r" length="2" valueName="v"><group name="g"><p name="p1">values: <group name="h"><number name="n1">3$v-2</number> <number name="n2">3$v-1</number></group> <number name="n3">3$v</number></p><section name="s"><p extend="$p1" name="p2"/></section><p extend="$p2" name="p2a"/><section extend="$s" name="s1a"/></group></repeatForSequence>
    <p name="a">$r[1].g.n1 $r[1].g.p2.n2 $r[1].g.p2a.n3 $r[1].g.s.p2.n1 $r[1].g.s1a.p2.n2|$r[2].g.n1 $r[2].g.p2.n2 $r[2].g.p2a.n3 $r[2].g.s.p2.n1 $r[2].g.s1a.p2.n2</p>
expect: { showsOf: [{ name: a, shows: "1 2 3 1 2|4 5 6 4 5" }, { name: "r[1].g.p1", shows: "values: 1 2 3" }, { name: "r[2].g.p2a", shows: "values: 4 5 6" }, { name: "r[2].g.s1a", shows: "values: 4 5 6" }] }
```

```yaml case
name: an extend of the iteration an input picks shows its paragraphs, their extends and an extend of a section in it, whose names follow the input
doenetML: |
    <mathInput name="n" prefill="1"/>
    <repeatForSequence name="r" length="2" valueName="v"><group name="g"><p name="p1">values: <group name="h"><number name="n1">3$v-2</number> <number name="n2">3$v-1</number></group> <number name="n3">3$v</number></p><section name="s"><p extend="$p1" name="p2"/></section><p extend="$p2" name="p2a"/><section extend="$s" name="s1a"/></group></repeatForSequence>
    <div name="d"><group extend="$r[$n]" name="t"/></div>
    <p name="a">$t.g.n2|$t.g.n3|$t.g.p2a.n3|$t.g.s1a.p2.n1</p>
expect: { showsOf: [{ name: d, shows: "values: 1 2 3 values: 1 2 3 values: 1 2 3 values: 1 2 3" }, { name: a, shows: "2|3|3|1" }], diagnostics: [{ level: info, marks: '<group extend="$r[$n]" name="t"/>' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: d, shows: "values: 4 5 6 values: 4 5 6 values: 4 5 6 values: 4 5 6" }, { name: a, shows: "5|6|6|4" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: d, shows: "" }, { name: a, shows: "＿|＿|＿|＿" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: d, shows: "values: 1 2 3 values: 1 2 3 values: 1 2 3 values: 1 2 3" }, { name: a, shows: "2|3|3|1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<group extend=\"$r[$n]\" name=\"t\"/>"'
```

```yaml case
name: names in nested groups, one with no name, are reached through extends of the groups and extends of those
doenetML: |
    <setup><group name="a"><number name="n1">1</number><group name="b"><number name="n2">2</number><group><number name="n3">3</number></group></group></group>
    <group extend="$a" name="c"/><group extend="$c" name="d"/><group extend="$c.b" name="e"/><group extend="$d.b" name="f"/></setup>
    <p name="p">$a.n3 $a.b.n3 $c.n1 $c.n2 $c.n3 $c.b.n3 $d.n1 $d.b.n2 $d.n3 $e.n2 $e.n3 $f.n2 $f.n3</p>
    <p name="q"><group extend="$f"/></p>
expect: { showsOf: [{ name: p, shows: "3 3 1 2 3 3 1 2 3 2 3 2 3" }, { name: q, shows: "23" }] }
```

```yaml case
name: points of one name in two graphs, reached through three extends of each graph, stay apart as either is dragged
doenetML: |
    <graph name="g1"><point name="P">(1,2)</point></graph><graph name="g2"><point name="P">(3,4)</point></graph>
    <graph name="g3"><point name="Pa" extend="$g1.P"/></graph><graph name="g4"><point name="Pa" extend="$g2.P"/></graph>
    <graph name="g5" extend="$g1"/><graph name="g6" extend="$g2"/><graph name="g7" extend="$g3"/><graph name="g8" extend="$g4"/>
    <graph name="g9" extend="$g5"/><graph name="g10" extend="$g6"/><graph name="g11" extend="$g7"/><graph name="g12" extend="$g8"/>
    <p name="a">$g1.P.coords|$g3.Pa.coords|$g5.P.coords|$g7.Pa.coords|$g9.P.coords|$g11.Pa.coords</p><p name="b">$g2.P.coords|$g4.Pa.coords|$g6.P.coords|$g8.Pa.coords|$g10.P.coords|$g12.Pa.coords</p>
expect: { showsOf: [{ name: a, shows: "(1, 2)|(1, 2)|(1, 2)|(1, 2)|(1, 2)|(1, 2)" }, { name: b, shows: "(3, 4)|(3, 4)|(3, 4)|(3, 4)|(3, 4)|(3, 4)" }] }
steps:
    - { do: drag, name: g1.P, to: [-1, 0], expect: { showsOf: [{ name: a, shows: "(-1, 0)|(-1, 0)|(-1, 0)|(-1, 0)|(-1, 0)|(-1, 0)" }, { name: b, shows: "(3, 4)|(3, 4)|(3, 4)|(3, 4)|(3, 4)|(3, 4)" }] } }
    - { do: drag, name: g12.Pa, to: [8, 7], expect: { showsOf: [{ name: a, shows: "(-1, 0)|(-1, 0)|(-1, 0)|(-1, 0)|(-1, 0)|(-1, 0)" }, { name: b, shows: "(8, 7)|(8, 7)|(8, 7)|(8, 7)|(8, 7)|(8, 7)" }] } }
    - { do: drag, name: g9.P, to: [5, 6], expect: { showsOf: [{ name: a, shows: "(5, 6)|(5, 6)|(5, 6)|(5, 6)|(5, 6)|(5, 6)" }, { name: b, shows: "(8, 7)|(8, 7)|(8, 7)|(8, 7)|(8, 7)|(8, 7)" }] } }
    - { do: drag, name: g8.Pa, to: [2, 9], expect: { showsOf: [{ name: a, shows: "(5, 6)|(5, 6)|(5, 6)|(5, 6)|(5, 6)|(5, 6)" }, { name: b, shows: "(2, 9)|(2, 9)|(2, 9)|(2, 9)|(2, 9)|(2, 9)" }] } }
    - { do: drag, name: g3.Pa, to: [2, 0], expect: { showsOf: [{ name: a, shows: "(2, 0)|(2, 0)|(2, 0)|(2, 0)|(2, 0)|(2, 0)" }, { name: b, shows: "(2, 9)|(2, 9)|(2, 9)|(2, 9)|(2, 9)|(2, 9)" }] } }
    - { do: drag, name: g6.P, to: [4, 1], expect: { showsOf: [{ name: a, shows: "(2, 0)|(2, 0)|(2, 0)|(2, 0)|(2, 0)|(2, 0)" }, { name: b, shows: "(4, 1)|(4, 1)|(4, 1)|(4, 1)|(4, 1)|(4, 1)" }] } }
```

```yaml case
name: what is typed in an iteration's input is the same in a repeat, its extend and that extend's extend, an added iteration's too
doenetML: |
    <mathInput name="n" prefill="2"/><setup><sequence name="s" from="1" to="$n"/></setup>
    <div name="a"><repeat name="r1" for="$s" valueName="v"><p name="p"><number name="k" extend="$v"/> <mathInput name="x"/> <math name="m" extend="$x"/></p></repeat></div>
    <div name="b"><repeat name="r2" extend="$r1"/></div>
    <div name="c"><repeat name="r3" extend="$r2"/></div>
expect: { showsOf: [{ name: a, shows: "1 [] ＿ 2 [] ＿" }, { name: b, shows: "1 [] ＿ 2 [] ＿" }, { name: c, shows: "1 [] ＿ 2 [] ＿" }], diagnostics: [{ level: info, marks: 'to="$n"' }] }
steps:
    - { do: typeMath, name: "r1[1].p.x", value: x, expect: { showsOf: [{ name: a, shows: "1 [x] x 2 [] ＿" }, { name: b, shows: "1 [x] x 2 [] ＿" }, { name: c, shows: "1 [x] x 2 [] ＿" }] } }
    - { do: typeMath, name: "r3[2].p.x", value: y, expect: { showsOf: [{ name: a, shows: "1 [x] x 2 [y] y" }, { name: b, shows: "1 [x] x 2 [y] y" }, { name: c, shows: "1 [x] x 2 [y] y" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: a, shows: "1 [x] x 2 [y] y 3 [] ＿" }, { name: b, shows: "1 [x] x 2 [y] y 3 [] ＿" }, { name: c, shows: "1 [x] x 2 [y] y 3 [] ＿" }] } }
    - do: typeMath
      name: "r2[3].p.x"
      value: z
      expect:
          showsOf: [{ name: a, shows: "1 [x] x 2 [y] y 3 [z] z" }, { name: b, shows: "1 [x] x 2 [y] y 3 [z] z" }, { name: c, shows: "1 [x] x 2 [y] y 3 [z] z" }]
          references: [{ ref: "$r3[3].p.k", value: 3 }, { ref: "$r3[3].p.m", value: z }, { ref: "$r2[1].p.m", value: x }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
name: what is typed in an iteration's input is the same in a repeatForSequence, its extend and that extend's extend, an added iteration's too
doenetML: |
    <mathInput name="n" prefill="2"/>
    <div name="a"><repeatForSequence name="r1" from="1" to="$n" valueName="v"><p name="p"><number name="k" extend="$v"/> <mathInput name="x"/> <math name="m" extend="$x"/></p></repeatForSequence></div>
    <div name="b"><repeatForSequence name="r2" extend="$r1"/></div>
    <div name="c"><repeatForSequence name="r3" extend="$r2"/></div>
expect: { showsOf: [{ name: a, shows: "1 [] ＿ 2 [] ＿" }, { name: b, shows: "1 [] ＿ 2 [] ＿" }, { name: c, shows: "1 [] ＿ 2 [] ＿" }], diagnostics: [{ level: info, marks: 'to="$n"' }] }
steps:
    - { do: typeMath, name: "r1[1].p.x", value: x, expect: { showsOf: [{ name: a, shows: "1 [x] x 2 [] ＿" }, { name: b, shows: "1 [x] x 2 [] ＿" }, { name: c, shows: "1 [x] x 2 [] ＿" }] } }
    - { do: typeMath, name: "r3[2].p.x", value: y, expect: { showsOf: [{ name: a, shows: "1 [x] x 2 [y] y" }, { name: b, shows: "1 [x] x 2 [y] y" }, { name: c, shows: "1 [x] x 2 [y] y" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: a, shows: "1 [x] x 2 [y] y 3 [] ＿" }, { name: b, shows: "1 [x] x 2 [y] y 3 [] ＿" }, { name: c, shows: "1 [x] x 2 [y] y 3 [] ＿" }] } }
    - do: typeMath
      name: "r2[3].p.x"
      value: z
      expect:
          showsOf: [{ name: a, shows: "1 [x] x 2 [y] y 3 [z] z" }, { name: b, shows: "1 [x] x 2 [y] y 3 [z] z" }, { name: c, shows: "1 [x] x 2 [y] y 3 [z] z" }]
          references: [{ ref: "$r3[3].p.k", value: 3 }, { ref: "$r3[3].p.m", value: z }, { ref: "$r2[1].p.m", value: x }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
name: a name in a group is reached through an extend of the group, an extend of that and an extend of that, bare and on a tag
doenetML: |
    <group name="o"><text name="t">hello</text></group>
    <p name="p"><group extend="$o" name="a"/>|<group extend="$a" name="b"/>|<group extend="$b" name="c"/></p>
    <p name="q"><text extend="$a.t"/>|<text extend="$b.t"/>|<text extend="$c.t"/>|$a.t|$b.t|$c.t</p>
expect: { showsOf: [{ name: p, shows: "hello|hello|hello" }, { name: q, shows: "hello|hello|hello|hello|hello|hello" }] }
```

```yaml case
name: a paragraph shown by a reference with no name, in a section or a group in one, isn't reached by its name, a name in it or an index into the group
doenetML: |
    <p name="p"><text name="t">hi</text></p><section name="sec1">$p</section><section name="sec2"><group name="g">$p</group></section>
    <p name="a">$sec1.t|$sec1.p|$sec2.g.t|$sec2.g.p|$sec2.g[1].t|$sec2.g[1]</p>
expect:
    showsOf: [{ name: sec1, shows: hi }, { name: sec2, shows: hi }, { name: a, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: "$sec1.t" }
        - { level: error, marks: "$sec1.p" }
        - { level: error, marks: "$sec2.g.t" }
        - { level: error, marks: "$sec2.g.p" }
        - { level: error, marks: "$sec2.g[1].t" }
        - { level: error, marks: "$sec2.g[1]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "each is a blank, with no diagnostic or a warning"
        fails:
            - 'after the load: a shows'
            - 'after the load: no error at "$sec1.t"'
            - 'after the load: no error at "$sec1.p"'
            - 'after the load: no error at "$sec2.g.t"'
            - 'after the load: no error at "$sec2.g.p"'
            - 'after the load: no error at "$sec2.g[1].t"'
            - 'after the load: no error at "$sec2.g[1]"'
            - 'after the load: unexpected warning doenet-w0180 at "$sec2.g[1].t"'
            - 'after the load: unexpected warning doenet-w0180 at "$sec2.g[1]"'
```

## Making another tag

### REFERENCES-2.2: a different tag is allowed only between related types; any other pair is an error

**Rule.** `<T extend="$x"/>` with T other than x's tag asks for a T made from x. The same table
decides `copy` and `copyWithState` (COPIES-2.2). It is decided at load, from the DoenetML; only a
value conversion follows the value: while it fails the tag is missing (REFERENCES-1.1), and where a
value that can change could make it fail there is an info at the tag, at load (DIAGNOSTICS-2.9). The
allowed pairs:
- **between value types:** math, number and text among each other, and a text from a boolean (shown
  as the word); point, vector and coords among each other; a math from a point, vector or coords, as
  the tuple of its coordinates; a point, vector or coords from a math whose value is a tuple; a list
  from the matching single value or list;
- **from an input,** what its value allows: `<number extend="$mi"/>` and `<point extend="$mi"/>` of a
  `<mathInput>`;
- **into what a component stands in as, and no further:** a line's equation as a `<math>`, an ion's
  name or a label's text as a `<text>`, an `<m>`'s math or text, an atom's or an ion's symbol as a
  `<math>` (`<math>$i</math>` of `<ion name="i" symbol="Na" charge="1"/>` is `Na⁺`, and
  `<math extend="$a"/>` of `<atom name="a" symbol="H"/>` is `H`). A further conversion is an error
  naming the property meant (`$l.slope`, `<text>$l.equation</text>`): `<text extend="$l"/>` and
  `<number extend="$l"/>` are errors. In a text's content and in a label, a line is its equation
  (`<text>$l</text>` shows `0 = -x + y`), as a point there is its coordinates. A component with no
  value to show there, such as a circle, is an error, with a blank there (VALUES-1.4);
- **an `<angle>`** is a math: read as math's pairs allow, and made only from a math, number or text
  (a text as math); from a math that is not a measure it is missing;
- **a `<polygon>` from the other kinds of polygon,** a `<rectangle>`, a `<triangle>` or a
  `<regularPolygon>`, with its vertices; in that direction only, so a rectangle, a triangle or a
  regular polygon made from a `<polygon>`, or from one another, is an error;
- **from a composite the DoenetML guarantees stands for one component, of one type:** a
  `<conditionalContent>` each of whose cases and `<else>` holds at most one, all of one type; a
  selection with `numToSelect` left out or written `1`; a `<group>`, `<sort>` or `<shuffle>` holding
  at most one. A tag that is a value as an item of a list (LISTS-2.5: a
  `<number>`, a `<sum>`, a `<latex>`, an `<and>`) has its value's type, and any other part, an object
  such as an `<angle>` among them, its tag (TYPES-2.1): a `<number>` or a `<sum>` beside a `<math>` is
  one type, the math. While it holds none, the tag is missing (REFERENCES-1.1);
- **a list from what holds any number of components:** a `<group>`, a `<collect>`, a selection of
  several, a `<conditionalContent>` with no `<else>`. Its items are found as when the source is
  written in the list (LISTS-2.5): `<list extend="$g"/>` is `<list>$g</list>`, so a `<group>` of
  several is one item, the group, and a collection is its items.

Any other pair is an error at load at the tag, whose message gives the clearer form:
- **a boolean is not a number or a math**, and a number or a text is not a boolean: the error
  suggests `<number convertBoolean>$b</number>`, `<boolean>$n != 0</boolean>` or
  `<boolean>$t = true</boolean>` (VALUES-1.4);
- **an input from a value:** "to edit `$m`, write `<mathInput bindValueTo="$m"/>`; to start from its
  value, `prefill="$m"`";
- **a container as another tag:** "use `$p.text`";
- **a composite that can hold several components, or a type the branches decide differently,** as a
  single tag: "use `$x[1]`", or "wrap it: `<math>$cc</math>`";
- **a `<group>` from anything but a composite:** from a collection (a list, a repeat, a
  `<collect>`, a selection of several), which keeps its kind (LISTS-1.3): "write `<group>$r</group>`,
  or `<repeat extend="$r"/>`"; from one component that isn't a composite (a value, an input, an
  object, a container, a `<module>` among them, or a `<substitute>`, which makes one component):
  "write `<group>$m</group>`, or `<math extend="$m"/>`" (for a module, `<module extend="$mod"/>`).
  A chooser that makes its own values: `<selectFromSequence>`, `<selectPrimeNumbers>`,
  `<selectRandomNumbers>`, and the samplers (`<samplePrimeNumbers>`, `<sampleRandomNumbers>`; not
  `<sampleMultivariateRandomNumber>`, whose one sample is several numbers, so it is a collection).
  One that picks one is a value, and so is one of its picks when it picks several (`$sfs[2]`),
  where a `<select>` shows what its options hold. A `<group>` made from such a chooser that picks
  one, or from one of its picks, is an error; from a one-pick `<select>`, or a pick of a `<select>`,
  it isn't;
- **a `<label>` from a value:** "write `<label>$m</label>`";
- **a tag that makes its own content from anything but the very same tag** (`<repeat extend="$n"/>`,
  a property, an entry, a branch that can name different written tags): REFERENCES-1.9;
- **any other pair.**

The tag made is linked both ways where the conversion can run backward (REFERENCES-1.4).

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><p><text extend="$n"/></p>` | shows `3 3` |
| `<boolean name="b">true</boolean><p><text extend="$b"/></p>` | shows `true true` |
| `<point name="P">(1,2)</point><p><math extend="$P"/></p>` | shows `(1, 2) (1, 2)` |
| `<mathInput name="mi" prefill="3"/><p><number extend="$mi"/></p>` | shows `[3] 3`. Type `5` in `mi`: `[5] 5` |
| `<line name="l" through="(0,0) (1,1)"/><p><math extend="$l"/></p>` | shows `0 = -x + y 0 = -x + y`: the line, then the math |
| `<ion name="i" symbol="Na" charge="1"/><p><math name="m">$i</math> $m.text</p>` | shows `Na⁺ Na⁺ Na⁺`: the ion, then the math and its text |
| `<text name="t">x</text><p><angle extend="$t"/></p>` | shows `x x` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math></case><else><math>2</math></else></conditionalContent><p><math extend="$cc"/></p>` | shows `[false] 2 2`. Check `b`: `[true] 1 1` |
| `<group name="g"><math>x</math></group><p><math extend="$g"/></p>` | shows `x x` |
| `<group name="g"><math>1</math><math>x</math></group><p><list name="l" extend="$g"/></p><p>$l.numItems</p>` | shows `1 x 1 x 1`: one item, the group |
| `<p name="q"><math>1</math><math>x</math></p><p><collect name="c" from="$q" componentType="math"/></p><p><list name="l" extend="$c"/></p><p>$l.numItems</p>` | shows `1x 1, x 1, x 2`: the collection's items |
| `<text name="t">hello</text><p><number extend="$t"/></p>` | shows `hello ＿`, with an info at the `<number>` (today `i0053`) |
| `<text name="t">true</text><p><boolean extend="$t"/></p>` | shows `true`, then an error box; an error at the `<boolean>` (today `e0065`) |
| `<boolean name="b">true</boolean><p><math extend="$b"/></p>` | shows `true`, then an error box; an error at the `<math>` |
| `<number name="n">1</number><p><boolean extend="$n"/></p>` | shows `1`, then an error box; an error at the `<boolean>` |
| `<textInput name="ti" prefill="true"/><boolean extend="$ti"/>` | shows `[true]`, then an error box; an error at the `<boolean>` |
| `<math name="m">x</math><mathInput extend="$m"/>` | shows `x`, then an error box; an error at the `<mathInput>` (today `e0062`) |
| `<p name="p">hi</p><text extend="$p"/>` | shows `hi`, then an error box; an error at the `<text>` (today `e0063`) |
| `<group name="g"><math>1</math><math>2</math></group><p><math extend="$g"/></p>` | shows `1 2`, then an error box; an error at the `<math>` (today `e0064`) |
| `<select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select><math extend="$s"/>` | shows `1, 2`, then an error box; an error at the `<math>` |
| `<setup><line name="l1" through="(0,0) (1,1)"/><line name="l2" through="(0,1) (1,0)"/></setup><intersection name="i">$l1 $l2</intersection><point extend="$i"/>` | shows `(0.5, 0.5)`, then an error box; an error at the `<point>` |
| `<setup><line name="l" through="(0,0) (1,1)"/></setup><p><text>$l</text></p>` | shows `0 = -x + y` |
| `<setup><circle name="c"/></setup><p><text>$c</text></p>` | shows `＿` and an error box; an error at `$c` |
| `<setup><line name="l" through="(0,0) (1,1)"/></setup><number extend="$l"/>` | shows an error box; an error at the `<number>` |
| `<graph><rectangle name="r" vertices="(0,0) (2,3)"/><polygon name="p" extend="$r"/></graph>` | a polygon with the rectangle's vertices, (0, 0), (2, 0), (2, 3), (0, 3) |
| `<graph><polygon name="p" vertices="(0,0) (2,0) (2,3) (0,3)"/><rectangle extend="$p"/></graph>` | the graph is drawn with the polygon, then an error box; an error at the `<rectangle>` |
| `<point name="P">(1,2)</point><angle extend="$P"/>` | shows `(1, 2)`, then an error box; an error at the `<angle>` |
| `<math name="m">x</math><label extend="$m"/>` | shows `x`, then an error box; an error at the `<label>` |
| `<math name="m">x</math><group extend="$m"/>` | shows `x`, then an error box; an error at the `<group>` |
| `<module name="mod"><math>1</math></module><group extend="$mod"/>` | shows `1`, then an error box; an error at the `<group>` |
| `<selectFromSequence name="sfs" from="3" to="3"/><group extend="$sfs"/>` | shows `3`, then an error box; an error at the `<group>` |
| `<selectPrimeNumbers name="spn" from="3" to="5" numToSelect="2"/><group extend="$spn[2]"/>` | shows the two picks, then an error box; an error at the `<group>` |
| `<list name="l">1 2</list><group extend="$l"/>` | shows `1, 2`, then an error box; an error at the `<group>` |
| `<p><repeat name="r" for="1 2" valueName="v">$v</repeat></p><group extend="$r"/>` | shows `1, 2`, then an error box; an error at the `<group>` |
| `<number name="n">3</number><repeat extend="$n"/>` | shows `3`, then an error box; an error at the `<repeat>` (today `e0071`) |
| `<conditionalContent name="cc" condition="true"><repeat name="r" for="1 2" valueName="v">$v</repeat></conditionalContent><p><repeat extend="$cc.r"/></p>` | shows `1, 2`, then an error box; an error at the `<repeat>` |

**Exceptions.**
- Reading a value of another type inside a value tag (`<math>$b</math>`): VALUES-1.4.
- An index after a reference to a `<group>`'s extend passes to its one component: LISTS-2.4.
- Making a list from a list of another type, and lists of points and vectors: LISTS-2.5,
  LISTS-2.10.

**Why.** `<T extend="$x"/>` says "a T that behaves like x"; a default T made from an unrelated x
behaves like nothing. What the DoenetML can decide, it decides at load, so the type never changes
as the reader works.

**Related.** REFERENCES-1.1, REFERENCES-1.4, REFERENCES-1.9, COPIES-2.2, COPIES-2.4, TYPES-1.1,
TYPES-2.1, VALUES-1.4, LISTS-1.3, CHOICES-1.5.

**Status.** Known violations: #5847 (the cells core: a math made from an answer's list response is no error),
#5851 (the JavaScript core: nor from a list that holds an unknown tag), #2727 (a wrapper of one input is typed at load as the input, not its
value), #2646 (a composite holding a reference whose type the DoenetML doesn't decide still gets
`e0067`, not the error at the reference), #2854 (a composite written in place in a value tag isn't
judged), #4480 (the cells core refuses a point or a vector from a math input), #4522 (the JavaScript
core makes a number from a list of one entry), #4457 (the cells core refuses a tag made from a
`<conditionalContent>` with no `<else>`), #5108 (the JavaScript core makes a polygon from a
rectangle, a triangle or a regular polygon with no vertices, and a warning), #2825 (the JavaScript
core: no error box in a case that isn't shown), #5187 (both cores: a line in a text or a label is a
blank with a warning, not its equation), #5252 (the JavaScript core: a module made from a math
holding an error is no error).

**Cases.**

```yaml case
name: a text from a number
doenetML: <number name="n">3</number><p><text extend="$n"/></p>
expect: { shows: 3 3 }
```

```yaml case
name: a text from a boolean is the word
doenetML: <boolean name="b">true</boolean><p><text extend="$b"/></p>
expect: { shows: true true }
```

```yaml case
name: a math from a point is its tuple
doenetML: <point name="P">(1,2)</point><p><math extend="$P"/></p>
expect: { shows: "(1, 2) (1, 2)" }
```

```yaml case
name: a number from a math input is its value
doenetML: <mathInput name="mi" prefill="3"/><p><number extend="$mi"/></p>
expect: { shows: "[3] 3" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 5" }
```

```yaml case
name: a math from a line is its equation
doenetML: <line name="l" through="(0,0) (1,1)"/><p><math extend="$l"/></p>
expect: { shows: 0 = -x + y 0 = -x + y }
```

```yaml case
name: an angle from a text reads it as a math
doenetML: <text name="t">x</text><p><angle extend="$t"/></p>
expect: { shows: x x }
```

```yaml case
name: a math from a conditionalContent whose every branch holds one math
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math></case><else><math>2</math></else></conditionalContent><p><math extend="$cc"/></p>
expect: { shows: "[false] 2 2" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 1" }
```

```yaml case
name: a math from a group of one math
doenetML: <group name="g"><math>x</math></group><p><math extend="$g"/></p>
expect: { shows: x x }
```

```yaml case
name: a list from a group of several is one item, the group
doenetML: <group name="g"><math>1</math><math>x</math></group><p><list name="l" extend="$g"/></p><p>$l.numItems</p>
expect: { shows: "1 x 1 x 1" }
expectedFailures:
    cells:
        ref: "#5160"
        reason: "a group of several is its children, not one item"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<list name=\"l\" extend=\"$g\"/>"'
```

```yaml case
name: a list from a collection is its items
doenetML: <p name="q"><math>1</math><math>x</math></p><p><collect name="c" from="$q" componentType="math"/></p><p><list name="l" extend="$c"/></p><p>$l.numItems</p>
expect: { shows: "1x 1, x 1, x 2" }
```

```yaml case
name: a number from a text that isn't a number is missing, with an info
doenetML: <text name="t">hello</text><p><number extend="$t"/></p>
expect:
    shows: hello ＿
    diagnostics:
        - { level: info, marks: <number extend="$t"/>, code: doenet-i0053 }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing <number> as NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: a boolean from a text is an error
doenetML: <text name="t">true</text><p><boolean extend="$t"/></p>
expect:
    shows: true ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <boolean extend="$t"/>, code: doenet-e0065 }
```

```yaml case
name: a math from a boolean is an error
doenetML: <boolean name="b">true</boolean><p><math extend="$b"/></p>
expect:
    shows: true ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <math extend="$b"/>, code: doenet-e0065 }
```

```yaml case
name: a boolean from a number is an error
doenetML: <number name="n">1</number><p><boolean extend="$n"/></p>
expect:
    shows: 1 ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <boolean extend="$n"/>, code: doenet-e0065 }
```

```yaml case
name: a boolean from a text input is an error
doenetML: <textInput name="ti" prefill="true"/><boolean extend="$ti"/>
expect:
    shows: "[true] ⟦e0065⟧"
    diagnostics:
        - { level: error, marks: <boolean extend="$ti"/>, code: doenet-e0065 }
```

```yaml case
name: an input from a value is an error
doenetML: <math name="m">x</math><mathInput extend="$m"/>
expect:
    shows: x ⟦e0062⟧
    diagnostics:
        - { level: error, marks: <mathInput extend="$m"/>, code: doenet-e0062 }
```

```yaml case
name: a container as another tag is an error
doenetML: <p name="p">hi</p><text extend="$p"/>
expect:
    shows: hi ⟦e0063⟧
    diagnostics:
        - { level: error, marks: <text extend="$p"/>, code: doenet-e0063 }
```

```yaml case
name: a group of two as a single tag is an error
doenetML: <group name="g"><math>1</math><math>2</math></group><p><math extend="$g"/></p>
expect:
    shows: 1 2 ⟦e0064⟧
    diagnostics:
        - { level: error, marks: <math extend="$g"/>, code: doenet-e0064 }
```

```yaml case
name: a selection of two as a single tag is an error
doenetML: <select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select><math extend="$s"/>
expect:
    shows: 1, 2 ⟦e0064⟧
    diagnostics:
        - { level: error, marks: <math extend="$s"/>, code: doenet-e0064 }
```

```yaml case
name: a feedback from an answer's feedbacks, which can be several, is an error
doenetML: |
    <answer name="ans"><mathInput name="mi"/><award feedbackText="good"><math>x</math></award></answer>
    <feedback extend="$ans.feedbacks" name="f"/>
expect:
    diagnostics:
        - { level: error, marks: '<feedback extend="$ans.feedbacks" name="f"/>' }
expectedFailures:
    js:
        ref: "#4526"
        reason: "no error: the feedback shows the first of the answer's feedbacks"
        fails:
            - 'no error at "<feedback extend=\"$ans.feedbacks\" name=\"f\"/>"'
```

```yaml case
name: an intersection as a point is an error
doenetML: <setup><line name="l1" through="(0,0) (1,1)"/><line name="l2" through="(0,1) (1,0)"/></setup><intersection name="i">$l1 $l2</intersection><point extend="$i"/>
expect:
    shows: (0.5, 0.5) ⟦e0064⟧
    diagnostics:
        - { level: error, marks: <point extend="$i"/>, code: doenet-e0064 }
```

```yaml case
name: in a text's content, a component with no value to show there is an error, with a blank there
doenetML: <setup><circle name="c"/></setup><p><text>$c</text></p>
expect:
    shows: "＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $c }
expectedFailures:
    js:
        ref: "#3311, #5187"
        reason: "a warning, with no error box; nothing is shown, and the warning is at the text"
        fails:
            - 'after the load: shows'
            - 'no error at "$c"'
            - 'unexpected warning doenet-w0107 at "<text>$c</text>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$c"'
            - 'unexpected warning doenet-w0203 at "$c"'
```

```yaml case
name: a number from a line is an error
doenetML: <setup><line name="l" through="(0,0) (1,1)"/></setup><number extend="$l"/>
expect:
    shows: ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <number extend="$l"/>, code: doenet-e0065 }
```

```yaml case
name: an angle from a point is an error
doenetML: <point name="P">(1,2)</point><angle extend="$P"/>
expect:
    shows: (1, 2) ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <angle extend="$P"/>, code: doenet-e0065 }
```

```yaml case
name: a label from a value is an error
doenetML: <math name="m">x</math><label extend="$m"/>
expect:
    shows: x ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <label extend="$m"/>, code: doenet-e0065 }
```

```yaml case
name: a group from a value is an error
doenetML: <math name="m">x</math><group extend="$m"/>
expect:
    shows: x ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <group extend="$m"/>, code: doenet-e0065 }
```

```yaml case
name: a group from a list is an error
doenetML: <list name="l">1 2</list><group extend="$l"/>
expect:
    shows: 1, 2 ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <group extend="$l"/>, code: doenet-e0065 }
```

```yaml case
name: a group from a repeat is an error
doenetML: <p><repeat name="r" for="1 2" valueName="v">$v</repeat></p><group extend="$r"/>
expect:
    shows: 1, 2 ⟦e0065⟧
    diagnostics:
        - { level: error, marks: <group extend="$r"/>, code: doenet-e0065 }
```

```yaml case
name: a repeat from a number is an error
doenetML: <number name="n">3</number><repeat extend="$n"/>
expect:
    shows: 3 ⟦e0071⟧
    diagnostics:
        - { level: error, marks: <repeat extend="$n"/>, code: doenet-e0071 }
```

```yaml case
name: a repeat through a branch is an error
doenetML: <conditionalContent name="cc" condition="true"><repeat name="r" for="1 2" valueName="v">$v</repeat></conditionalContent><p><repeat extend="$cc.r"/></p>
expect:
    shows: 1, 2 ⟦e0071⟧
    diagnostics:
        - { level: error, marks: <repeat extend="$cc.r"/>, code: doenet-e0071 }
```

```yaml case
name: a single tag made from a list, a sort, a shuffle, a group, a collect or a select that holds several is an error at the tag, quoting the reference, whether or not an index would make the tag
principle: [LISTS-1.3, DIAGNOSTICS-2.3]
doenetML: |
    <setup><div name="d"><p>A</p><p>B</p></div><slider name="s1"/><slider name="s2"/></setup>
    <list name="l"><atom symbol="H"/><atom symbol="C"/></list>
    <list name="ps"><p>a</p><p>b</p></list>
    <list name="m">1 2</list>
    <sort name="s"><math>2</math><math>1</math></sort>
    <shuffle name="sh"><p>a</p><p>a</p></shuffle>
    <group name="g"><atom symbol="H"/><atom symbol="C"/></group>
    <list name="lg"><group><atom symbol="H"/><atom symbol="C"/></group></list>
    <list name="one"><group><atom symbol="H"/></group><atom symbol="C"/></list>
    <shuffle name="ss">$s1 $s2</shuffle>
    <list name="pd"><p>a</p><div>b</div></list>
    <collect name="c" componentType="p" from="$d"/>
    <select name="sel" numToSelect="2"><option><p>x</p></option><option><p>x</p></option></select>
    <list name="lp"><point>(1,2)</point><point>(3,4)</point></list>
    <p><atom extend="$l"/>|<p extend="$ps"/>|<math extend="$m"/>|<math extend="$s"/>|<math name="first" extend="$s[1]"/>|<p extend="$sh"/>|<atom extend="$g"/>|<atom extend="$lg"/>|<atom extend="$one"/>|<text extend="$ps"/>|<point extend="$l"/>|<number extend="$ss"/>|<text extend="$pd"/>|<text extend="$c"/>|<text extend="$sel"/>|<text extend="$lp"/>|<point extend="$m"/></p>
expect:
    shows: "\\text{H}, \\text{C} ab 1, 2 1, 2 aa \\text{H}\\text{C} \\text{H}\\text{C} \\text{H}, \\text{C} 0, 0 ab AB xx ( 1, 2 ), ( 3, 4 ) ⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|1|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧"
    diagnostics:
        - { level: error, marks: <atom extend="$l"/>, quotes: [$l, <atom>, <list>], code: doenet-e0064 }
        - { level: error, marks: <p extend="$ps"/>, quotes: [$ps, <p>, <list>], code: doenet-e0064 }
        - { level: error, marks: <math extend="$m"/>, quotes: [$m, <math>, <list>], code: doenet-e0064 }
        - { level: error, marks: <math extend="$s"/>, quotes: [$s, <math>, <sort>], code: doenet-e0064 }
        - { level: error, marks: <p extend="$sh"/>, quotes: [$sh, <p>, <shuffle>], code: doenet-e0064 }
        - { level: error, marks: <atom extend="$g"/>, quotes: [$g, <atom>, <group>], code: doenet-e0064 }
        - { level: error, marks: <atom extend="$lg"/>, quotes: [$lg, <atom>, <list>], code: doenet-e0064 }
        - { level: error, marks: <atom extend="$one"/>, quotes: [$one, <atom>, <list>], code: doenet-e0064 }
        - { level: error, marks: <text extend="$ps"/>, quotes: [$ps, <text>], code: doenet-e0064 }
        - { level: error, marks: <point extend="$l"/>, quotes: [$l, <point>], code: doenet-e0064 }
        - { level: error, marks: <number extend="$ss"/>, quotes: [$ss, <number>, <shuffle>], code: doenet-e0064 }
        - { level: error, marks: <text extend="$pd"/>, quotes: [$pd, <text>], code: doenet-e0064 }
        - { level: error, marks: <text extend="$c"/>, quotes: [$c, <text>], code: doenet-e0064 }
        - { level: error, marks: <text extend="$sel"/>, quotes: [$sel, <text>], code: doenet-e0064 }
        - { level: error, marks: <text extend="$lp"/>, quotes: [$lp, <text>], code: doenet-e0064 }
        - { level: error, marks: <point extend="$m"/>, quotes: [$m, <point>, <list>], code: doenet-e0064 }
steps:
    - do: load
      doenetML: |
          <setup><point name="A">(1,2)</point></setup>
          <list name="as"><atom symbol="H"/><atom symbol="C"/></list>
          <shuffle name="sd"><p>a</p><div>a</div></shuffle>
          <shuffle name="sg"><group><p>a</p><p>b</p></group><group><p>a</p><p>b</p></group></shuffle>
          <list name="pl" type="point">(1,2) (3,4)</list>
          <list name="pr" type="point">$A (3,4)</list>
          <p name="q"><math extend="$as"/>|<p extend="$sd"/>|<p extend="$sg"/>|<text extend="$pl"/>|<text extend="$pr"/></p>
      expect:
          showsOf: [{ name: q, shows: "⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧|⟦e0064⟧" }]
          diagnostics:
              - { level: error, marks: <math extend="$as"/>, quotes: [$as, <math>, <list>], code: doenet-e0064 }
              - { level: error, marks: <p extend="$sd"/>, quotes: [$sd, <p>, <shuffle>], code: doenet-e0064 }
              - { level: error, marks: <p extend="$sg"/>, quotes: [$sg, <p>, <shuffle>], code: doenet-e0064 }
              - { level: error, marks: <text extend="$pl"/>, quotes: [$pl, <text>], code: doenet-e0064 }
              - { level: error, marks: <text extend="$pr"/>, quotes: [$pr, <text>], code: doenet-e0064 }
```

```yaml case
name: a single tag made from a list of one is an error at the tag, as from a list of several
principle: LISTS-1.3
doenetML: |
    <list name="one"><atom symbol="O"/></list>
    <p><atom extend="$one"/></p>
expect:
    shows: "\\text{O} ⟦e0064⟧"
    diagnostics:
        - { level: error, marks: <atom extend="$one"/>, quotes: [$one, <atom>], code: doenet-e0064 }
expectedFailures:
    js:
        ref: "#4522"
        reason: "a tag made from a list of one is made from its entry, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<atom extend=\"$one\"/>" quoting ["$one","<atom>"]'
```

```yaml case
name: an atom or an ion in a math, or a math made from one, is its symbol, an entry of a list of atoms too
doenetML: |
    <setup><atom name="a" symbol="H"/><ion name="i" symbol="Na" charge="1"/><list name="as"><atom symbol="H"/><atom symbol="C"/></list></setup>
    <p><math name="m1">$a</math>|<math name="m2">$i</math></p>
    <p><math name="m3" extend="$a"/>|<math name="m4" extend="$i"/>|<math name="m5" extend="$as[1]"/></p>
    <p>$m1.text|$m2.text</p>
    <p>$m3.text|$m4.text|$m5.text</p>
expect:
    shows: "H|\\operatorname{Na}^{+} H|\\operatorname{Na}^{+}|H H|Na⁺ H|Na⁺|H"
```

```yaml case
name: a math or a text from what a component stands in as, a function's formula, an m's math or text, and a label's text
doenetML: |
    <setup><m name="e">x^2</m><label name="lb">hi</label><function name="f">x^2</function></setup>
    <p name="f1"><math extend="$f"/></p><p name="m1"><math extend="$e"/></p><p name="m2"><text extend="$e"/></p><p name="l1"><text extend="$lb"/></p>
expect: { showsOf: [{ name: f1, shows: "x^{2}" }, { name: m1, shows: "x^{2}" }, { name: m2, shows: "x²" }, { name: l1, shows: hi }] }
```

```yaml case
name: a text from an ion is its name, and a number or a boolean from one is an error
doenetML: |
    <setup><ion name="i" symbol="Na"/></setup>
    <p name="p"><text extend="$i"/>|<text>$i</text>|<number>$i.charge</number></p><p name="q"><number extend="$i"/>|<boolean extend="$i"/></p>
expect:
    showsOf: [{ name: p, shows: "Sodium|Sodium|1" }, { name: q, shows: "⟦e0065⟧|⟦e0065⟧" }]
    diagnostics: [{ level: error, marks: <number extend="$i"/> }, { level: error, marks: <boolean extend="$i"/> }]
```

```yaml case
name: a text from a line or a function, a number from a label or an me, a math from a label, and a boolean from a label or a choice input of texts are errors, before and after a reload
principle: [VALUES-1.4, DIAGNOSTICS-2.6]
doenetML: |
    <setup><line name="l" through="(0,0) (1,1)"/><function name="f">x^2</function><label name="lb">2</label><me name="e">2</me></setup>
    <choiceInput name="ci" preselectChoice="1"><choice>true</choice><choice>false</choice></choiceInput>
    <p name="p"><text extend="$l"/>|<text extend="$f"/>|<number extend="$lb"/>|<number extend="$e"/>|<math extend="$lb"/>|<boolean extend="$lb"/>|<boolean extend="$ci"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics: &d
        - { level: error, marks: <text extend="$l"/>, quotes: [$l] }
        - { level: error, marks: <text extend="$f"/>, quotes: [$f] }
        - { level: error, marks: <number extend="$lb"/>, quotes: [$lb] }
        - { level: error, marks: <number extend="$e"/>, quotes: [$e] }
        - { level: error, marks: <math extend="$lb"/>, quotes: [$lb] }
        - { level: error, marks: <boolean extend="$lb"/>, quotes: [$lb] }
        - { level: error, marks: <boolean extend="$ci"/>, quotes: [$ci] }
steps:
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
          diagnostics: *d
```

```yaml case
name: the property that is meant works where the component can't be read
doenetML: |
    <setup><line name="l" through="(0,0) (1,1)"/><function name="f">2x</function><label name="lb">2</label><point name="P">(1,2)<label>$l.slope</label></point></setup>
    <p><number>$l.slope</number>|<text>$l.equation</text>|<text>$f.formula</text>|<number>$lb.text</number>|$P.label</p>
expect: { shows: "1|0 = -x + y|2 x|2|1" }
```

```yaml case
name: in a value tag's content, a line, a function, a label or an m a tag can't read is an error, with a blank there, written there or by reference
principle: VALUES-1.3
doenetML: |
    <setup><line name="l" through="(0,0) (1,1)"/><function name="f">x^2</function><label name="lb">x</label><m name="e">x</m></setup>
    <p name="n"><number>$l</number>|<number><line through="(0,0) (1,1)"/></number>|<number>$f</number></p>
    <p name="m"><math>$lb</math></p><p name="b"><boolean>$l</boolean>|<boolean>$e</boolean></p>
expect:
    showsOf: [{ name: n, shows: "＿ ⟦⟧|＿ ⟦⟧|＿ ⟦⟧" }, { name: m, shows: "＿ ⟦⟧" }, { name: b, shows: "false ⟦⟧|false ⟦⟧" }]
    diagnostics:
        - { level: error, marks: $l }
        - { level: error, marks: '<line through="(0,0) (1,1)"/>' }
        - { level: error, marks: $f }
        - { level: error, marks: $lb }
        - { level: error, marks: $l }
        - { level: error, marks: $e }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; a number is NaN, not a blank, and the warnings of the booleans mark the whole <boolean>"
        fails:
            - 'after the load: n shows'
            - 'after the load: m shows'
            - 'after the load: b shows'
            - 'no error at "$l"'
            - 'no error at "<line through=\"(0,0) (1,1)\"/>"'
            - 'no error at "$f"'
            - 'no error at "$lb"'
            - 'no error at "$e"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected warning doenet-w0203 at "<line through=\"(0,0) (1,1)\"/>"'
            - 'unexpected warning doenet-w0203 at "$f"'
            - 'unexpected warning doenet-w0203 at "$lb"'
            - 'unexpected warning doenet-w0203 at "<boolean>$l</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$e</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: n shows'
            - 'after the load: m shows'
            - 'after the load: b shows'
            - 'no error at "$l"'
            - 'no error at "<line through=\"(0,0) (1,1)\"/>"'
            - 'no error at "$f"'
            - 'no error at "$lb"'
            - 'no error at "$e"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected warning doenet-w0203 at "<line through=\"(0,0) (1,1)\"/>"'
            - 'unexpected warning doenet-w0203 at "$f"'
            - 'unexpected warning doenet-w0203 at "$lb"'
            - 'unexpected warning doenet-w0203 at "$e"'
```

```yaml case
name: an ion in a number or a boolean is an error, with a blank there
principle: VALUES-1.3
doenetML: <setup><ion name="i" symbol="Na"/></setup><p name="p"><number>$i</number>|<boolean>$i</boolean></p>
expect:
    showsOf: [{ name: p, shows: "＿ ⟦⟧|false ⟦⟧" }]
    diagnostics: [{ level: error, marks: $i }, { level: error, marks: $i }]
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the number is NaN, not a blank, and the warning of the boolean marks the whole <boolean>"
        fails:
            - 'after the load: p shows'
            - 'no error at "$i"'
            - 'unexpected warning doenet-w0203 at "$i"'
            - 'unexpected warning doenet-w0203 at "<boolean>$i</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$i"'
            - 'unexpected warning doenet-w0203 at "$i"'
```

```yaml case
name: a line reached through a case, a group, a selection or an iteration is an error in a number, with a blank there, and its slope is read
doenetML: |
    <setup><conditionalContent name="cc"><case condition="true"><line through="(0,0) (1,2)"/></case></conditionalContent>
    <group name="g"><line through="(0,0) (1,2)"/></group><select name="s"><option><line through="(0,0) (1,2)"/></option></select>
    <repeat name="r" for="1 2"><line through="(0,0) (1,2)"/></repeat></setup>
    <p name="n"><number>$cc</number>|<number>$g</number>|<number>$s</number>|<number>$r[1]</number></p>
    <p name="v"><number>$cc.slope</number>|<number>$g.slope</number>|<number>$s.slope</number>|<number>$r[1].slope</number></p>
expect:
    showsOf: [{ name: n, shows: "＿ ⟦⟧|＿ ⟦⟧|＿ ⟦⟧|＿ ⟦⟧" }, { name: v, shows: "2|2|2|2" }]
    diagnostics:
        - { level: error, marks: $cc }
        - { level: error, marks: $g }
        - { level: error, marks: $s }
        - { level: error, marks: "$r[1]" }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the numbers are NaN, not blanks"
        fails:
            - 'after the load: n shows'
            - 'no error at "$cc"'
            - 'no error at "$g"'
            - 'no error at "$s"'
            - 'no error at "$r[1]"'
            - 'unexpected warning doenet-w0203 at "$cc"'
            - 'unexpected warning doenet-w0203 at "$g"'
            - 'unexpected warning doenet-w0203 at "$s"'
            - 'unexpected warning doenet-w0203 at "$r[1]"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: n shows'
            - 'no error at "$cc"'
            - 'no error at "$g"'
            - 'no error at "$s"'
            - 'no error at "$r[1]"'
            - 'unexpected warning doenet-w0203 at "$cc"'
            - 'unexpected warning doenet-w0203 at "$g"'
            - 'unexpected warning doenet-w0203 at "$s"'
            - 'unexpected warning doenet-w0203 at "$r[1]"'
```

```yaml case
name: a label shown by a conditionalContent is a text, a type mix in a boolean
principle: VALUES-1.4
doenetML: <setup><conditionalContent name="cc"><case condition="true"><label>true</label></case></conditionalContent></setup><p><boolean>$cc</boolean>|<boolean>$cc = true</boolean></p>
expect: { shows: "false ⟦⟧|true", diagnostics: [{ level: error, marks: $cc }] }
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole <boolean>"
        fails:
            - 'after the load: shows'
            - 'no error at "$cc"'
            - 'unexpected warning doenet-w0203 at "<boolean>$cc</boolean>"'
    cells:
        ref: "#3311, #4513"
        reason: "a warning, with no error box; a reference to the conditionalContent is an error in each boolean"
        fails:
            - 'after the load: shows'
            - 'no error at "$cc"'
            - 'unexpected warning doenet-w0203 at "$cc"'
            - 'unexpected error cells-unsupported at "<boolean>$cc = true</boolean>"'
```

```yaml case
name: a value tag's content reads what a component stands in as
doenetML: |
    <setup><line name="l" through="(0,0) (1,1)"/><m name="e">x</m><label name="lb">hi</label><angle name="a" radians="1"/><point name="P">(1,2)</point></setup>
    <p><math>$l</math>|<math>$e</math>|<text>$e</text>|<text>$lb</text>|<number>$a</number>|<text>$P</text></p>
expect: { shows: "0 = -x + y|x|x|hi|1|(1, 2)" }
```

```yaml case
name: an angle from a math, a number, a text, a math input, a coordinate or an angle has that measure and follows it, and a number or a text from an angle has its measure
doenetML: |
    <setup><math name="m">pi/2</math><number name="n">1</number><text name="t">2</text><text name="word">hello</text><point name="P">(3,4)</point><angle name="A">pi/3</angle></setup><mathInput name="mi" prefill="1"/>
    <setup><angle name="a1" extend="$m"/><angle name="a2" extend="$n"/><angle name="a3" extend="$t"/><angle name="a4" extend="$mi"/><angle name="a5" extend="$P.x"/><angle name="a6" extend="$A"/><angle name="a7"><math>pi</math></angle><angle name="a8" extend="$word"/></setup>
    <p name="p">$a1.degrees|$a2.radians|$a3.radians|$a4.radians|$a5.radians|$a6.radians|$a7.radians</p>
    <p name="w"><boolean>$a8.radians = <math extend="$word"/></boolean></p>
    <p name="q"><number extend="$a2"/>|<text extend="$a2"/></p>
expect: { showsOf: [{ name: p, shows: '90|1|2|1|3|\frac{\pi}{3}|\pi' }, { name: w, shows: "true" }, { name: q, shows: "1|1" }], diagnostics: [{ level: info, marks: '<angle name="a4" extend="$mi"/>' }] }
steps:
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: p, shows: '90|1|2|2|3|\frac{\pi}{3}|\pi' }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<angle name=\"a4\" extend=\"$mi\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<angle name=\"a4\" extend=\"$mi\"/>"'
```

```yaml case
name: an angle from a vector, coords, a matrix or a line, or a copy of a point as one, is an error, and a reference to it a blank, before and after a reload
principle: [COPIES-2.2, DIAGNOSTICS-2.6]
doenetML: |
    <setup><point name="P">(1,2)</point><vector name="v">(1,2)</vector><coords name="c">(1,2)</coords><matrix name="M"><row>1 2</row></matrix><line name="l">y=x</line></setup>
    <p name="p"><angle name="a" copy="$P"/>|<angle extend="$v"/>|<angle extend="$c"/>|<angle extend="$M"/>|<angle extend="$l"/></p><p name="q">$a</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "＿" }]
    diagnostics: &a
        - { level: error, marks: <angle name="a" copy="$P"/> }
        - { level: error, marks: <angle extend="$v"/> }
        - { level: error, marks: <angle extend="$c"/> }
        - { level: error, marks: <angle extend="$M"/> }
        - { level: error, marks: <angle extend="$l"/> }
steps:
    - { do: reload, expect: { showsOf: [{ name: q, shows: "＿" }], diagnostics: *a } }
```

```yaml case
name: an angle from a point in a case not shown is an error at load
principle: DIAGNOSTICS-1.1
doenetML: |
    <booleanInput name="bi"/><setup><point name="P">(1,2)</point></setup><conditionalContent><case condition="$bi"><angle extend="$P"/></case></conditionalContent>
expect: { diagnostics: [{ level: error, marks: <angle extend="$P"/> }] }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] ⟦e0065⟧", diagnostics: [{ level: error, marks: <angle extend="$P"/> }] } }
```

```yaml case
name: an angle from a math or a text whose value is a tuple, a vector or an interval is missing, with an info
principle: REFERENCES-1.1
doenetML: |
    <setup><math name="m1">⟨1,2⟩</math><math name="m2">(1,2)</math><math name="m3" createIntervals>(1,2]</math><text name="t">(1,2)</text></setup>
    <p><angle extend="$m1"/>|<angle extend="$m2"/>|<angle extend="$m3"/>|<angle extend="$t"/></p>
expect:
    shows: "＿|＿|＿|＿"
    diagnostics:
        - { level: info, marks: <angle extend="$m1"/> }
        - { level: info, marks: <angle extend="$m2"/> }
        - { level: info, marks: <angle extend="$m3"/> }
        - { level: info, marks: <angle extend="$t"/> }
```

```yaml case
name: a number from a text holding a spelling a number doesn't read, or only spaces, is missing, with an info
principle: [VALUES-2.8, REFERENCES-1.1]
doenetML: |
    <setup><text name="a">1e3</text><text name="b">   </text><text name="c">0x10</text><text name="d">3</text></setup>
    <p name="p"><number extend="$a"/>|<number extend="$b"/>|<number extend="$c"/></p><p name="q"><number extend="$d"/></p>
expect:
    showsOf: [{ name: p, shows: "＿|＿|＿" }, { name: q, shows: "3" }]
    diagnostics: [{ level: info, marks: <number extend="$a"/> }, { level: info, marks: <number extend="$b"/> }, { level: info, marks: <number extend="$c"/> }]
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing number as NaN"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a number from a text that is LaTeX reads it as LaTeX
principle: VALUES-2.7
doenetML: |
    <setup><text name="t" isLatex>\frac{1}{2}</text><math name="m">1/4</math></setup>
    <p name="p"><number extend="$t"/></p><p name="q"><number extend="$m.latex"/></p>
expect: { showsOf: [{ name: p, shows: "0.5" }, { name: q, shows: "0.25" }] }
```

```yaml case
name: a number from a latex tag reads it as LaTeX, and is missing for one that isn't a number
principle: VALUES-2.7
doenetML: <setup><latex name="a">2^{3}</latex><latex name="b">hello</latex></setup><p><number extend="$a"/>|<number extend="$b"/></p>
expect: { shows: "8|＿", diagnostics: [{ level: info, marks: <number extend="$b"/> }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing number as NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: a number from a text input, or from the one text a case or a group holds, follows it, through a reload
principle: REFERENCES-1.4
doenetML: |
    <textInput name="ti" prefill="5"/><setup><conditionalContent name="cc"><else><text>$ti</text></else></conditionalContent><group name="g"><text>$ti</text></group></setup>
    <p><number extend="$ti"/>|<number extend="$cc"/>|<number extend="$g"/></p>
expect: { shows: "[5] 5|5|5", diagnostics: [{ level: info, marks: '<number extend="$ti"/>' }, { level: info, marks: '<number extend="$cc"/>' }, { level: info, marks: '<number extend="$g"/>' }] }
steps:
    - { do: typeText, name: ti, value: "7", expect: { shows: "[7] 7|7|7" } }
    - { do: reload, expect: { shows: "[7] 7|7|7" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<number extend=\"$ti\"/>"'
            - 'no info at "<number extend=\"$cc\"/>"'
            - 'no info at "<number extend=\"$g\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<number extend=\"$ti\"/>"'
            - 'no info at "<number extend=\"$cc\"/>"'
            - 'no info at "<number extend=\"$g\"/>"'
```

```yaml case
name: a choice, boolean or math input from a value of another type, or from a point, is an error, before and after a reload
principle: DIAGNOSTICS-2.6
doenetML: |
    <setup><number name="n">2</number><math name="m">x</math><text name="t">hi</text><boolean name="b">true</boolean><point name="P">(1,2)</point></setup>
    <p name="p"><choiceInput extend="$t"/>|<booleanInput extend="$n"/>|<booleanInput extend="$m"/>|<booleanInput extend="$t"/>|<mathInput extend="$b"/>|<booleanInput extend="$P"/>|<mathInput extend="$P"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics: &d
        - { level: error, marks: <choiceInput extend="$t"/>, quotes: [$t] }
        - { level: error, marks: <booleanInput extend="$n"/>, quotes: [$n] }
        - { level: error, marks: <booleanInput extend="$m"/>, quotes: [$m] }
        - { level: error, marks: <booleanInput extend="$t"/>, quotes: [$t] }
        - { level: error, marks: <mathInput extend="$b"/>, quotes: [$b] }
        - { level: error, marks: <booleanInput extend="$P"/>, quotes: [$P] }
        - { level: error, marks: <mathInput extend="$P"/>, quotes: [$P] }
steps:
    - { do: reload, expect: { diagnostics: *d } }
```

```yaml case
name: a matrix input from a value is an error
doenetML: <setup><boolean name="b">true</boolean></setup><matrixInput extend="$b"/>
expect: { shows: "⟦⟧", diagnostics: [{ level: error, marks: <matrixInput extend="$b"/>, quotes: [$b] }] }
steps:
    - { do: reload, expect: { shows: "⟦⟧", diagnostics: [{ level: error, marks: <matrixInput extend="$b"/>, quotes: [$b] }] } }
```

```yaml case
name: a number from a list is an error, even of one entry
principle: LISTS-1.3
doenetML: <setup><list name="tl" type="text">5</list></setup><p><number extend="$tl"/></p>
expect: { shows: "⟦⟧", diagnostics: [{ level: error, marks: <number extend="$tl"/> }] }
expectedFailures:
    js:
        ref: "#4522"
        reason: "the number is made from the one entry, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<number extend=\"$tl\"/>"'
```

```yaml case
name: a number from a conditionalContent of texts follows the case shown
principle: REFERENCES-1.1
doenetML: |
    <textInput name="c" prefill="a"/><setup><conditionalContent name="cc"><case condition="$c = a"><text>5</text></case><else><text>2</text></else></conditionalContent></setup><p name="p"><number extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "5" }] }
steps:
    - { do: typeText, name: c, value: b, expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: typeText, name: c, value: a, expect: { showsOf: [{ name: p, shows: "5" }] } }
expectedFailures:
    js:
        ref: "#4523"
        reason: "the number is NaN once the case changes, and stays so when it changes back"
        fails:
            - "after step 1 (typeText): p shows"
            - "after step 2 (typeText): p shows"
```

```yaml case
name: a math or a number from a boolean or a boolean input, and a boolean from a number, a math or a label, are errors, by extend and by copy
principle: [COPIES-2.2, VALUES-1.4]
doenetML: |
    <setup><boolean name="b">true</boolean><number name="n">2</number><math name="m">x</math><label name="lb">true</label><text name="t" extend="$b"/></setup><booleanInput name="bi"/>
    <p name="p"><number copy="$b"/>|<math extend="$bi"/>|<number extend="$bi"/>|<boolean copy="$n"/>|<boolean extend="$m"/>|<boolean copy="$m"/>|<boolean copy="$lb"/>|<boolean extend="$t"/></p><p name="q">$t|<text copy="$lb"/></p>
expect:
    showsOf:
        - { name: p, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
        - { name: q, shows: 'true|true' }
    diagnostics:
        - { level: error, marks: '<number copy="$b"/>' }
        - { level: error, marks: '<math extend="$bi"/>' }
        - { level: error, marks: '<number extend="$bi"/>' }
        - { level: error, marks: '<boolean copy="$n"/>' }
        - { level: error, marks: '<boolean extend="$m"/>' }
        - { level: error, marks: '<boolean copy="$m"/>' }
        - { level: error, marks: '<boolean copy="$lb"/>' }
        - { level: error, marks: '<boolean extend="$t"/>' }
```

```yaml case
name: a module made from a math holding an error is a second error, as a module can't be made from a math
principle: DIAGNOSTICS-2.4
doenetML: |
    <math name="me"><bogus/></math><module extend="$me"/>
expect: { diagnostics: [{ level: error, marks: <bogus/> }, { level: error, marks: '<module extend="$me"/>' }] }
expectedFailures:
    js:
        ref: "#5252"
        reason: "no error at the module"
        fails:
            - 'after the load: no error at "<module extend=\"$me\"/>"'
```

```yaml case
name: a math made from a list that holds an unknown tag, alone or beside a math, is a second error, as a math can't be made from a list
doenetML: <list name="l"><math>1</math><bogus/></list><list name="m"><bogus/></list><p>[<math extend="$l"/>] [<math extend="$m"/>]</p>
expect:
    diagnostics: [{ level: error, marks: <bogus/> }, { level: error, marks: <bogus/> }, { level: error, marks: '<math extend="$l"/>' }, { level: error, marks: '<math extend="$m"/>' }]
expectedFailures:
    js:
        ref: "#5851"
        reason: "no error at the math"
        fails:
            - 'after the load: no error at "<math extend=\"$l\"/>"'
            - 'after the load: no error at "<math extend=\"$m\"/>"'
```

```yaml case
principle: [REFERENCES-2.2, LISTS-2.3]
name: a repeat made through a copy of a section from a property of a repeat in a branch or a pick, or from one in the one case of an unnamed conditional or of one in an iteration, is an error at load, and so is a name after the repeat, at the reference
doenetML: |
    <setup>
        <section name="sec"><conditionalContent name="cc"><case condition="true"><repeat name="r" for="1 2">a</repeat></case><else><repeat name="r" for="4 5">b</repeat></else></conditionalContent><select name="s" numToSelect="2"><option><repeat name="q" for="1 2">a</repeat></option><option><repeat name="q" for="4 5">b</repeat></option></select></section><section name="sec2" copy="$sec"/>
        <conditionalContent><case condition="true"><repeat name="ru" for="1 2">a</repeat></case></conditionalContent>
        <repeat name="outer" for="1 2"><conditionalContent name="ci"><case condition="true"><repeat name="ri" for="1 2">a</repeat></case></conditionalContent></repeat>
    </setup>
    <p name="p"><repeat extend="$sec2.cc.r.hidden"/>|<repeat extend="$sec2.s[2].q.hidden"/>|<repeat extend="$ru"/>|<repeat extend="$outer[1].ci.ri"/>|<repeat extend="$sec2.cc.r.x.y"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: <repeat extend="$sec2.cc.r.hidden"/>, quotes: [$sec2.cc.r.hidden, <repeat>] }
        - { level: error, marks: '<repeat extend="$sec2.s[2].q.hidden"/>', quotes: ['$sec2.s[2].q.hidden', <repeat>] }
        - { level: error, marks: <repeat extend="$ru"/>, quotes: [$ru, <repeat>] }
        - { level: error, marks: '<repeat extend="$outer[1].ci.ri"/>', quotes: ['$outer[1].ci.ri', <repeat>] }
        - { level: error, marks: $sec2.cc.r.x.y }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an info, not an error, at the name after the repeat"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$sec2.cc.r.x.y"'
            - 'after the load: unexpected info doenet-i0018 at "<repeat extend=\"$sec2.cc.r.x.y\"/>"'
```

---

```yaml case
name: a group made from a collection, by extend, copy or copyWithState, is an error at load, through a name, an index and a case not shown, the same after a reload
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <number name="n">1</number>
        <repeat name="r1" for="1 2" valueName="v"><math>$v</math></repeat>
        <repeatForSequence name="r2" length="2" valueName="v"><math>$v</math></repeatForSequence>
        <select name="r3" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select>
        <select name="r4" numToSelect="$n"><option><math>1</math></option><option><math>2</math></option></select>
        <selectFromSequence name="r5" to="5" numToSelect="2"/>
        <list name="r6">1 2</list>
        <list name="r7" type="point">(1,2) (3,4)</list>
        <sequence name="r8" to="3"/>
        <p name="pp"><math>1</math></p><collect name="r9" from="$pp" componentType="math"/>
        <sort name="r10"><math>2</math><math>1</math></sort>
        <shuffle name="r11"><math>2</math><math>1</math></shuffle>
        <repeat name="r12" extend="$r1"/>
        <section name="sec"><repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat></section>
        <repeat name="outer" for="1 2" valueName="i"><repeat name="r" for="1 2" valueName="j"><math>$j</math></repeat></repeat>
        <select name="s" numToSelect="2"><option><repeat name="r" for="1 2" valueName="j"><math>$j</math></repeat></option><option><repeat name="r" for="1 2" valueName="j"><math>$j</math></repeat></option></select>
    </setup>
    <p name="q"><group extend="$r1"/>|<group copy="$r1"/>|<group copyWithState="$r1"/>|<group extend="$r2"/>|<group copy="$r3"/>|<group copyWithState="$r4"/>|<group extend="$r5"/>|<group extend="$r6"/>|<group copy="$r6"/>|<group copyWithState="$r6"/>|<group copy="$r7"/>|<group copyWithState="$r8"/>|<group extend="$r9"/>|<group copy="$r10"/>|<group copyWithState="$r11"/>|<group extend="$r12"/>|<group extend="$sec.r"/>|<group extend="$outer[1].r"/>|<group extend="$s[1].r"/>|<conditionalContent><case condition="$b"><group copy="$r2"/></case></conditionalContent>|after</p>
expect:
    showsOf: &s1 [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics: &d1
        - { level: info, marks: '<select name="r4" numToSelect="$n"><option><math>1</math></option><option><math>2</math></option></select>' }
        - { level: error, marks: <group extend="$r1"/>, quotes: [$r1, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copy="$r1"/>, quotes: [$r1, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copyWithState="$r1"/>, quotes: [$r1, <group>], code: doenet-e0065 }
        - { level: error, marks: <group extend="$r2"/>, quotes: [$r2, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copy="$r3"/>, quotes: [$r3, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copyWithState="$r4"/>, quotes: [$r4, <group>], code: doenet-e0065 }
        - { level: error, marks: <group extend="$r5"/>, quotes: [$r5, <group>], code: doenet-e0065 }
        - { level: error, marks: <group extend="$r6"/>, quotes: [$r6, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copy="$r6"/>, quotes: [$r6, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copyWithState="$r6"/>, quotes: [$r6, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copy="$r7"/>, quotes: [$r7, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copyWithState="$r8"/>, quotes: [$r8, <group>], code: doenet-e0065 }
        - { level: error, marks: <group extend="$r9"/>, quotes: [$r9, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copy="$r10"/>, quotes: [$r10, <group>], code: doenet-e0065 }
        - { level: error, marks: <group copyWithState="$r11"/>, quotes: [$r11, <group>], code: doenet-e0065 }
        - { level: error, marks: <group extend="$r12"/>, quotes: [$r12, <group>], code: doenet-e0065 }
        - { level: error, marks: <group extend="$sec.r"/>, quotes: [$sec.r, <group>], code: doenet-e0065 }
        - { level: error, marks: '<group extend="$outer[1].r"/>', quotes: ['$outer[1].r', <group>], code: doenet-e0065 }
        - { level: error, marks: '<group extend="$s[1].r"/>', quotes: ['$s[1].r', <group>], code: doenet-e0065 }
        - { level: error, marks: <group copy="$r2"/>, quotes: [$r2, <group>], code: doenet-e0065 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
          diagnostics: *d1
    - do: reload
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
          diagnostics: *d1
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box in the case that isn't shown"
        fails:
            - "after the load: q shows"
```

```yaml case
name: a group made from one component that isn't a composite is an error at load, by extend, copy or copyWithState, through a name, with children inside, and in a case not shown, the same after a reload
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <math name="m1">x+1</math><number name="m2">3</number><text name="m3">hi</text><boolean name="m4">true</boolean>
        <point name="m5">(1,2)</point><mathInput name="m6" prefill="y"/>
        <choiceInput name="m7"><choice>a</choice><choice>b</choice></choiceInput><answer name="m8">x</answer>
        <p name="m9">hello <math>z</math></p><section name="m10"><title>T</title><p>in it</p></section>
        <math name="x">5</math><math name="m11" copy="$x"/>
        <section name="sec"><math name="m">q</math></section><group name="h"><math name="m">1</math></group>
        <repeat name="r" for="1 2" valueName="v"><math name="m">$v</math></repeat>
        <select name="s"><option><math name="m">1</math></option><option><math name="m">1</math></option></select>
        <repeat name="r2" for="a b" type="text" valueName="v"><text>$v</text></repeat>
        <point name="A">(1,2)</point><point name="B">(3,4)</point><repeat name="r3" for="$A $B" valueName="v"><p>$v</p></repeat>
        <repeatForSequence name="r4" length="2" valueName="v"><math>$v</math></repeatForSequence>
    </setup>
    <p name="q"><group extend="$m1"/>|<group copy="$m2"/>|<group copyWithState="$m3"/>|<group extend="$m4"/>|<group copy="$m5"/>|<group copyWithState="$m6"/>|<group extend="$m7"/>|<group extend="$m8"/>|<group copy="$m9"/>|<group copyWithState="$m10"/>|<group extend="$m11"/>|<group extend="$m1"><text>more</text></group>|<group extend="$sec.m"/>|<group extend="$h.m"/>|<group extend="$r[1].m"/>|<group extend="$s.m"/>|<group extend="$r[1].v"/>|<group extend="$r2[1].v"/>|<group extend="$r3[1].v"/>|<group extend="$r4[1].v"/>|<conditionalContent><case condition="$b"><group extend="$m1"/></case></conditionalContent>|after</p>
    <repeat name="r5" for="1 2" valueName="v"><p><group extend="$v"/></p></repeat>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics: &d2
        - { level: error, marks: '<group extend="$m1"/>', quotes: ['$m1', '<group>'] }
        - { level: error, marks: '<group copy="$m2"/>', quotes: ['$m2', '<group>'] }
        - { level: error, marks: '<group copyWithState="$m3"/>', quotes: ['$m3', '<group>'] }
        - { level: error, marks: '<group extend="$m4"/>', quotes: ['$m4', '<group>'] }
        - { level: error, marks: '<group copy="$m5"/>', quotes: ['$m5', '<group>'] }
        - { level: error, marks: '<group copyWithState="$m6"/>', quotes: ['$m6', '<group>'] }
        - { level: error, marks: '<group extend="$m7"/>', quotes: ['$m7', '<group>'] }
        - { level: error, marks: '<group extend="$m8"/>', quotes: ['$m8', '<group>'] }
        - { level: error, marks: '<group copy="$m9"/>', quotes: ['$m9', '<group>'] }
        - { level: error, marks: '<group copyWithState="$m10"/>', quotes: ['$m10', '<group>'] }
        - { level: error, marks: '<group extend="$m11"/>', quotes: ['$m11', '<group>'] }
        - { level: error, marks: '<group extend="$m1"><text>more</text></group>', quotes: ['$m1', '<group>'] }
        - { level: error, marks: '<group extend="$sec.m"/>', quotes: ['$sec.m', '<group>'] }
        - { level: error, marks: '<group extend="$h.m"/>', quotes: ['$h.m', '<group>'] }
        - { level: error, marks: '<group extend="$r[1].m"/>', quotes: ['$r[1].m', '<group>'] }
        - { level: error, marks: '<group extend="$s.m"/>', quotes: ['$s.m', '<group>'] }
        - { level: error, marks: '<group extend="$r[1].v"/>', quotes: ['$r[1].v', '<group>'] }
        - { level: error, marks: '<group extend="$r2[1].v"/>', quotes: ['$r2[1].v', '<group>'] }
        - { level: error, marks: '<group extend="$r3[1].v"/>', quotes: ['$r3[1].v', '<group>'] }
        - { level: error, marks: '<group extend="$r4[1].v"/>', quotes: ['$r4[1].v', '<group>'] }
        - { level: error, marks: '<group extend="$m1"/>', quotes: ['$m1', '<group>'] }
        - { level: error, marks: '<group extend="$v"/>', quotes: ['$v', '<group>'] }
steps:
    - do: reload
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
          diagnostics: *d2
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
          diagnostics: *d2
    - do: reload
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
          diagnostics: *d2
    - do: load
      doenetML: <math name="m">x+1</math><repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat><p name="p"><group>$m</group> <math extend="$m"/> <group>$r[2].v</group> <math extend="$r[2].v"/></p>
      expect: { showsOf: [{ name: p, shows: "x + 1 x + 1 2 2" }] }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box in the case that isn't shown"
        fails:
            - "after the load: q shows"
            - "after step 1 (reload): q shows"
```

```yaml case
name: a group made from a module or a substitute is an error at load, by extend, copy or copyWithState, the same after a reload; a group holding one, and a group made from a repeat's value that is a group, are not
doenetML: |
    <setup>
        <module name="mod"><math>1</math></module>
        <substitute name="sub" match="x" replacement="y"><math>x+1</math></substitute>
        <group name="h"><math>1</math><math>2</math></group>
        <repeat name="r" for="$h" valueName="v"><p>$v</p></repeat>
    </setup>
    <p name="q"><group extend="$mod"/>|<group copy="$mod"/>|<group copyWithState="$mod"/>|<group extend="$sub"/>|<group copy="$sub"/>|after</p>
    <p name="ok"><module extend="$mod"/>|<group>$mod</group>|<group>$sub</group>|<group extend="$r[1].v"/></p>
expect:
    showsOf: &m1 [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }, { name: ok, shows: "1|1|y + 1|12" }]
    diagnostics: &m1d
        - { level: error, marks: '<group extend="$mod"/>', quotes: ['$mod', '<group>', '<module>'] }
        - { level: error, marks: '<group copy="$mod"/>', quotes: ['$mod', '<group>', '<module>'] }
        - { level: error, marks: '<group copyWithState="$mod"/>', quotes: ['$mod', '<group>', '<module>'] }
        - { level: error, marks: '<group extend="$sub"/>', quotes: ['$sub', '<group>'] }
        - { level: error, marks: '<group copy="$sub"/>', quotes: ['$sub', '<group>'] }
steps:
    - { do: reload, expect: { showsOf: *m1, diagnostics: *m1d } }
expectedFailures:
    js:
        ref: "#4762"
        reason: "a group made from a module or a substitute is no error: it shows what they show"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "<group extend=\"$mod\"/>" quoting ["$mod","<group>","<module>"]'
            - 'after the load: no error at "<group copy=\"$mod\"/>" quoting ["$mod","<group>","<module>"]'
            - 'after the load: no error at "<group copyWithState=\"$mod\"/>" quoting ["$mod","<group>","<module>"]'
            - 'after the load: no error at "<group extend=\"$sub\"/>" quoting ["$sub","<group>"]'
            - 'after the load: no error at "<group copy=\"$sub\"/>" quoting ["$sub","<group>"]'
            - "after step 1 (reload): q shows"
            - 'after step 1 (reload): no error at "<group extend=\"$mod\"/>" quoting ["$mod","<group>","<module>"]'
            - 'after step 1 (reload): no error at "<group copy=\"$mod\"/>" quoting ["$mod","<group>","<module>"]'
            - 'after step 1 (reload): no error at "<group copyWithState=\"$mod\"/>" quoting ["$mod","<group>","<module>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$sub\"/>" quoting ["$sub","<group>"]'
            - 'after step 1 (reload): no error at "<group copy=\"$sub\"/>" quoting ["$sub","<group>"]'
    cells:
        ref: "#4732"
        reason: "a group made from a repeat's value that is a group is an error (e0065)"
        fails:
            - "after the load: ok shows"
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$r[1].v\"/>"'
            - "after step 1 (reload): ok shows"
            - 'after step 1 (reload): unexpected error doenet-e0065 at "<group extend=\"$r[1].v\"/>"'
```

```yaml case
name: a group made from a chooser that makes its values and picks one, or from one pick of one that picks several, is an error at load, in a case not shown too, the same after a reload; a group holding one is not
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <selectFromSequence name="sfs" from="3" to="3"/>
        <selectFromSequence name="sl" type="letters" from="c" to="c" numToSelect="1"/>
        <selectRandomNumbers name="srn"/>
        <sampleRandomNumbers name="san"/>
        <selectFromSequence name="t" copy="$sfs"/>
        <selectFromSequence name="sfs2" from="4" to="5" numToSelect="2"/>
        <selectPrimeNumbers name="spn" from="3" to="3"/>
        <selectPrimeNumbers name="spn2" from="3" to="5" numToSelect="2"/>
        <samplePrimeNumbers name="sap2" from="5" to="5" numSamples="2"/>
    </setup>
    <p name="q"><group extend="$sfs"/>|<group copy="$sl"/>|<group extend="$srn"/>|<group copyWithState="$san"/>|<group extend="$t"/>|<group extend="$sfs2[2]"/>|<group extend="$spn"/>|<group extend="$spn2[2]"/>|<group extend="$sap2[2]"/>|<conditionalContent><case condition="$b"><group extend="$sfs"/></case></conditionalContent>|after</p>
    <p name="ok"><group>$sfs</group>|<group>$sl</group></p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }, { name: ok, shows: "3|c" }]
    diagnostics: &c1
        - { level: error, marks: '<group extend="$sfs"/>', quotes: ['$sfs', '<group>'] }
        - { level: error, marks: '<group copy="$sl"/>', quotes: ['$sl', '<group>'] }
        - { level: error, marks: '<group extend="$srn"/>', quotes: ['$srn', '<group>'] }
        - { level: error, marks: '<group copyWithState="$san"/>', quotes: ['$san', '<group>'] }
        - { level: error, marks: '<group extend="$t"/>', quotes: ['$t', '<group>'] }
        - { level: error, marks: '<group extend="$sfs2[2]"/>', quotes: ['$sfs2[2]', '<group>'] }
        - { level: error, marks: '<group extend="$spn"/>', quotes: ['$spn', '<group>'] }
        - { level: error, marks: '<group extend="$spn2[2]"/>', quotes: ['$spn2[2]', '<group>'] }
        - { level: error, marks: '<group extend="$sap2[2]"/>', quotes: ['$sap2[2]', '<group>'] }
        - { level: error, marks: '<group extend="$sfs"/>', quotes: ['$sfs', '<group>'] }
steps:
    - { do: reload, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *c1 } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *c1 } }
expectedFailures:
    js:
        ref: "#4763"
        reason: "a group made from one pick of a chooser that picks several (a <selectFromSequence>, a <selectPrimeNumbers>, a <samplePrimeNumbers>) is no error: it shows the pick"
        fails:
            - "after the load: q shows"
            - 'no error at "<group extend=\"$sfs2[2]\"/>" quoting ["$sfs2[2]","<group>"]'
            - 'no error at "<group extend=\"$spn2[2]\"/>" quoting ["$spn2[2]","<group>"]'
            - 'no error at "<group extend=\"$sap2[2]\"/>" quoting ["$sap2[2]","<group>"]'
            - "after step 1 (reload): q shows"
            - "after step 2 (setBoolean): q shows"
```

```yaml case
name: a group made from a property, a coordinate, a vertex, or an entry of a list, a sequence, a collect, a sort or a shuffle is an error at load, in a case not shown too, the same after a reload
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <math name="m">x+1</math><textInput name="ti" prefill="a"/><list name="ml">a b</list><list name="pl" type="point">(1,2) (3,4)</list><number name="n">2</number>
        <sequence name="seq" length="3"/><section name="sec"><list name="ml2">a b</list><math name="m2">q</math></section>
        <repeat name="r" for="1 2" valueName="v"><math name="mr">$v</math></repeat>
        <group name="h"><math>3</math><math>1</math></group><collect name="c" componentType="math" from="$h"/>
        <sort name="s">3 1 2</sort><shuffle name="sh">3 3 3</shuffle><sort name="sp" sortByProp="x"><point>(3,4)</point><point>(1,2)</point></sort>
        <shuffle name="shp"><p>a</p><p>a</p></shuffle>
        <point name="P">(1,2)</point><polygon name="poly" vertices="(0,0) (1,0) (0,1)"/>
    </setup>
    <p name="q"><group extend="$m.value"/>|<group extend="$P.x"/>|<group extend="$P.xs[1]"/>|<group extend="$poly.vertices[1]"/>|<group extend="$ti.value"/>|<group copy="$ml[1]"/>|<group extend="$pl[1]"/>|<group copyWithState="$ml[$n]"/>|<group extend="$seq[1]"/>|<group extend="$sec.ml2[1]"/>|<group extend="$sec.m2.value"/>|<group extend="$r[1].mr.value"/>|<group extend="$c[2]"/>|<group extend="$s[2]"/>|<group extend="$sh[2]"/>|<group extend="$sp[1]"/>|<group extend="$shp[1]"/>|<group extend="$P.xs"/>|<group copy="$poly.vertices"/>|<conditionalContent><case condition="$b"><group extend="$m.value"/></case></conditionalContent>|after</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics: &d3
        - { level: error, marks: '<group extend="$m.value"/>', quotes: ['$m.value', '<group>'] }
        - { level: error, marks: '<group extend="$P.x"/>', quotes: ['$P.x', '<group>'] }
        - { level: error, marks: '<group extend="$P.xs[1]"/>', quotes: ['$P.xs[1]', '<group>'] }
        - { level: error, marks: '<group extend="$poly.vertices[1]"/>', quotes: ['$poly.vertices[1]', '<group>'] }
        - { level: error, marks: '<group extend="$ti.value"/>', quotes: ['$ti.value', '<group>'] }
        - { level: error, marks: '<group copy="$ml[1]"/>', quotes: ['$ml[1]', '<group>'] }
        - { level: error, marks: '<group extend="$pl[1]"/>', quotes: ['$pl[1]', '<group>'] }
        - { level: error, marks: '<group copyWithState="$ml[$n]"/>', quotes: ['$ml[$n]', '<group>'] }
        - { level: error, marks: '<group extend="$seq[1]"/>', quotes: ['$seq[1]', '<group>'] }
        - { level: error, marks: '<group extend="$sec.ml2[1]"/>', quotes: ['$sec.ml2[1]', '<group>'] }
        - { level: error, marks: '<group extend="$sec.m2.value"/>', quotes: ['$sec.m2.value', '<group>'] }
        - { level: error, marks: '<group extend="$r[1].mr.value"/>', quotes: ['$r[1].mr.value', '<group>'] }
        - { level: error, marks: '<group extend="$c[2]"/>', quotes: ['$c[2]', '<group>'] }
        - { level: error, marks: '<group extend="$s[2]"/>', quotes: ['$s[2]', '<group>'] }
        - { level: error, marks: '<group extend="$sh[2]"/>', quotes: ['$sh[2]', '<group>'] }
        - { level: error, marks: '<group extend="$sp[1]"/>', quotes: ['$sp[1]', '<group>'] }
        - { level: error, marks: '<group extend="$shp[1]"/>', quotes: ['$shp[1]', '<group>'] }
        - { level: error, marks: '<group extend="$P.xs"/>', quotes: ['$P.xs', '<group>'] }
        - { level: error, marks: '<group copy="$poly.vertices"/>', quotes: ['$poly.vertices', '<group>'] }
        - { level: error, marks: '<group extend="$m.value"/>', quotes: ['$m.value', '<group>'] }
steps:
    - do: reload
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
          diagnostics: *d3
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
          diagnostics: *d3
    - do: reload
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
          diagnostics: *d3
    - do: load
      doenetML: |
          <setup><point name="P">(1,2)</point><polygon name="poly" vertices="(0,0) (1,0) (0,1)"/><math name="m">x+1</math><list name="ml">a b</list></setup>
          <p name="p1"><group>$m.value</group> <math extend="$m.value"/></p>
          <p name="p2"><group>$ml[1]</group> <math copyWithState="$ml[1]"/></p>
          <p name="p3"><group>$P.xs</group> <list extend="$P.xs"/></p>
          <p name="p4"><list copy="$poly.vertices"/></p>
      expect:
          showsOf: [{ name: p1, shows: "x + 1 x + 1" }, { name: p2, shows: "a a" }, { name: p3, shows: "1, 2 1, 2" }, { name: p4, shows: "( 0, 0 ), ( 1, 0 ), ( 0, 1 )" }]
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box in the case that isn't shown"
        fails:
            - "after the load: q shows"
            - "after step 1 (reload): q shows"
```

```yaml case
name: a group made from a group, an iteration, a name in one, a pick, a one-pick select, a conditional or an item of a shuffle is no error
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <group name="h"><math>1</math><math>2</math></group>
        <repeat name="r" for="1 2" valueName="v"><group name="h"><math>$v</math></group></repeat>
        <group name="hr">$r</group>
        <select name="s2" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select>
        <select name="s1"><option><math>4</math></option><option><math>4</math></option></select>
        <select name="s1b" numToSelect="1"><option><math>5</math></option><option><math>5</math></option></select>
        <conditionalContent name="cc"><case condition="$b"><math>6</math></case><else><math>7</math></else></conditionalContent>
        <shuffle name="sh"><group><text>a</text><text>a</text></group><group><text>a</text><text>a</text></group></shuffle>
    </setup>
    <p name="q"><group extend="$h"/>|<group extend="$hr"/>|<group extend="$r[1]"/>|<group extend="$r[1].h"/>|<group extend="$s2[1]"/>|<group extend="$s1"/>|<group copy="$s1b"/>|<group extend="$cc"/>|<group extend="$sh[1]"/></p>
expect:
    showsOf: [{ name: q, shows: "12|1, 2|1|1|3|4|5|7|aa" }]
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: q, shows: "12|1, 2|1|1|3|4|5|6|aa" }]
```

```yaml case
name: a math made from an iteration, a group, a case or an option holding a list is an error at load, whatever the case shown, through a reload; an index into it is an entry, and a list made from iterations holding a list is their entries
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <list name="x">1 2 3</list>
        <repeat name="r" for="1" valueName="v">$x</repeat>
        <repeat name="r2" for="1" valueName="v"><list>1 2</list></repeat>
        <conditionalContent name="cc"><case condition="$b"><list name="y">1 2 3</list></case><else><list name="y">4 5</list></else></conditionalContent>
        <repeat name="r3" for="1" valueName="v">$cc.y</repeat>
        <group name="h">$x</group>
        <conditionalContent name="cc3"><case condition="true"><list>1 2</list></case></conditionalContent>
        <group name="g"><list>1 2 3</list><math>4</math></group>
        <repeat name="r6" for="1" valueName="v"><list>1 2</list><math>3</math></repeat>
        <group name="g1"><list>1</list><math>2</math></group>
        <conditionalContent name="cc2"><case condition="$b">$x</case><else><math>5</math></else></conditionalContent>
        <select name="s"><option>$x</option><option><math>5</math></option></select>
        <repeat name="rr" for="1 2" valueName="v">$x</repeat>
    </setup>
    <p name="q"><math extend="$r[1]"/>|<math extend="$r2[1]"/>|<math extend="$r3[1]"/>|<math extend="$h"/>|<math extend="$h[1]"/>|<math extend="$r2[1][2]"/>|<math extend="$cc3"/>|<math extend="$cc3[1]"/>|<math extend="$g"/>|<math extend="$r6[1]"/>|<math extend="$g1"/>|<math extend="$cc2"/>|<math extend="$s"/>|<math extend="$s[1]"/>|<list name="e" extend="$rr"/>|$e.numItems|<conditionalContent><case condition="$b"><repeat name="r4" for="1" valueName="v">$x</repeat><math extend="$r4[1]"/></case></conditionalContent>|after</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|1|2|⟦⟧|1|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|＿⟦⟧|1, 2, 3, 1, 2, 3|6|⟦⟧|after" }]
    diagnostics: &d7
        - { level: error, marks: '<math extend="$r[1]"/>', quotes: ['$r[1]', <math>] }
        - { level: error, marks: '<math extend="$r2[1]"/>', quotes: ['$r2[1]', <math>] }
        - { level: error, marks: '<math extend="$r3[1]"/>', quotes: ['$r3[1]', <math>] }
        - { level: error, marks: <math extend="$h"/>, quotes: [$h, <math>] }
        - { level: error, marks: <math extend="$cc3"/>, quotes: [$cc3, <math>] }
        - { level: error, marks: <math extend="$g"/>, quotes: [$g, <math>] }
        - { level: error, marks: '<math extend="$r6[1]"/>', quotes: ['$r6[1]', <math>] }
        - { level: error, marks: <math extend="$g1"/>, quotes: [$g1, <math>] }
        - { level: error, marks: <math extend="$cc2"/>, quotes: [$cc2, <math>] }
        - { level: error, marks: <math extend="$s"/>, quotes: [$s, <math>] }
        - { level: error, marks: '$s[1]', quotes: ['$s[1]', <math>] }
        - { level: error, marks: '<math extend="$r4[1]"/>', quotes: ['$r4[1]', <math>] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|1|2|⟦⟧|1|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|＿⟦⟧|1, 2, 3, 1, 2, 3|6|1, 2, 3⟦⟧|after" }]
          diagnostics: *d7
    - do: reload
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|1|2|⟦⟧|1|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|＿⟦⟧|1, 2, 3, 1, 2, 3|6|1, 2, 3⟦⟧|after" }]
          diagnostics: *d7
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error of `$s[1]` on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "$s[1]" quoting ["$s[1]","<math>"]'
            - 'after the load: unexpected error doenet-e0095 at "<math extend=\"$s[1]\"/>"'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 1 (setBoolean): no error at "$s[1]" quoting ["$s[1]","<math>"]'
            - 'after step 1 (setBoolean): unexpected error doenet-e0095 at "<math extend=\"$s[1]\"/>"'
            - 'after step 2 (reload): q shows'
            - 'after step 2 (reload): no error at "$s[1]" quoting ["$s[1]","<math>"]'
            - 'after step 2 (reload): unexpected error doenet-e0095 at "<math extend=\"$s[1]\"/>"'
```

```yaml case
principle: LISTS-1.3
name: a math made from an iteration, a case or a group holding a list is an error at load, whatever the list holds, one entry, none or a count an input decides, in a case not shown too, through a change and a reload
doenetML: |
    <mathInput name="n" prefill="3"/><booleanInput name="b"/>
    <setup>
        <list name="x">7</list><list name="ml3" maxNumber="1">1 2 3</list><list name="ml2">1 2</list><math name="a">1</math>
        <repeat name="r1" for="1">$x</repeat>
        <repeat name="r2" for="1"><list>$x</list></repeat>
        <repeat name="r3" for="1"><list extend="$x"/></repeat>
        <repeat name="r4" for="1"><list><sequence length="$n"/></list></repeat>
        <repeat name="r5" for="1"><list>$ml3</list></repeat>
        <repeat name="r6" for="1"><list maxNumber="1">$ml2</list></repeat>
        <repeat name="r7" for="1"><list>$a 2</list></repeat>
        <conditionalContent name="cc"><case condition="true"><list><sequence length="$n"/></list></case></conditionalContent>
        <group name="g"><list><sequence length="$n"/></list></group>
    </setup>
    <p name="q"><math extend="$r1[1]"/>|<math extend="$r2[1]"/>|<math extend="$r3[1]"/>|<math extend="$r4[1]"/>|<math extend="$r5[1]"/>|<math extend="$r6[1]"/>|<math extend="$r7[1]"/>|<math extend="$cc"/>|<math extend="$g"/>|<conditionalContent><case condition="$b"><repeat name="r8" for="1"><list>$ml2</list></repeat><math extend="$r8[1]"/></case></conditionalContent>|after</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics:
        - { level: error, marks: '<math extend="$r1[1]"/>', quotes: ['$r1[1]', <math>] }
        - { level: error, marks: '<math extend="$r2[1]"/>', quotes: ['$r2[1]', <math>] }
        - { level: error, marks: '<math extend="$r3[1]"/>', quotes: ['$r3[1]', <math>] }
        - { level: error, marks: '<math extend="$r4[1]"/>', quotes: ['$r4[1]', <math>] }
        - { level: error, marks: '<math extend="$r5[1]"/>', quotes: ['$r5[1]', <math>] }
        - { level: error, marks: '<math extend="$r6[1]"/>', quotes: ['$r6[1]', <math>] }
        - { level: error, marks: '<math extend="$r7[1]"/>', quotes: ['$r7[1]', <math>] }
        - { level: error, marks: <math extend="$cc"/>, quotes: [$cc, <math>] }
        - { level: error, marks: <math extend="$g"/>, quotes: [$g, <math>] }
        - { level: error, marks: '<math extend="$r8[1]"/>', quotes: ['$r8[1]', <math>] }
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|1, 2⟦⟧|after" }] } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|1, 2⟦⟧|after" }] } }
expectedFailures:
    js:
        ref: "#4522, #4741, #3949"
        reason: "a math made from an iteration, a case or a group holding a list of one entry is that entry, with no error; one whose count an input decides is a warning (e0064) and a blank while it holds other than one, and the entry while it holds one; no info at load where a reader could cause it"
        fails:
            - 'after the load: q shows'
            - 'after step 1 (typeMath): q shows'
            - 'after step 2 (typeMath): q shows'
            - 'after step 3 (setBoolean): q shows'
            - 'after step 4 (reload): q shows'
            - 'no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'no error at "<math extend=\"$cc\"/>" quoting ["$cc","<math>"]'
            - 'no error at "<math extend=\"$g\"/>" quoting ["$g","<math>"]'
            - 'no info at "length=\"$n\""'
            - 'unexpected warning doenet-e0064 at "<math extend=\"$r4[1]\"/>"'
            - 'unexpected warning doenet-e0064 at "<math extend=\"$r7[1]\"/>"'
            - 'unexpected warning doenet-e0064 at "<math extend=\"$cc\"/>"'
            - 'unexpected warning doenet-e0064 at "<math extend=\"$g\"/>"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a group made from a name after an index into a repeat in a case or a section is an error at load, in a case not shown too, the same after a reload; a group named there is no error
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <conditionalContent><case condition="true"><repeat name="r" for="1 2"><math name="m">x</math></repeat></case></conditionalContent>
        <conditionalContent name="cc"><case condition="true"><repeat name="rr" for="1 2"><list name="m">x y</list></repeat></case></conditionalContent>
        <section name="sec"><repeat name="r3" for="1 2"><math name="m">x</math></repeat></section>
        <conditionalContent><case condition="$b"><repeat name="r4" for="1 2"><math name="m">x</math></repeat></case></conditionalContent>
        <conditionalContent><case condition="true"><repeat name="r5" for="1 2"><group name="m"><math>x</math></group></repeat></case></conditionalContent>
    </setup>
    <p name="q"><group extend="$r[1].m"/>|<group copy="$cc.rr[1].m"/>|<group extend="$sec.r3[1].m"/>|<group extend="$r4[1].m"/>|<group extend="$r5[1].m"/>|after</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|x|after" }]
    diagnostics: &c2
        - { level: error, marks: '<group extend="$r[1].m"/>', quotes: ['$r[1].m', <group>] }
        - { level: error, marks: '<group copy="$cc.rr[1].m"/>', quotes: ['$cc.rr[1].m', <group>] }
        - { level: error, marks: '<group extend="$sec.r3[1].m"/>', quotes: ['$sec.r3[1].m', <group>] }
        - { level: error, marks: '<group extend="$r4[1].m"/>', quotes: ['$r4[1].m', <group>] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|x|after" }], diagnostics: *c2 } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|x|after" }], diagnostics: *c2 } }
```

```yaml case
name: a math made from a group holding a conditional beside another component, or from a conditional whose case holds two, is an error at load; from a conditional of one or none it is missing while none is shown
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <group name="g1"><conditionalContent><case condition="false"><math>1</math></case></conditionalContent><math>2</math></group>
        <group name="g2"><conditionalContent><case condition="false"><math>1</math></case><else/></conditionalContent><math>2</math><math>3</math></group>
        <group name="g3"><conditionalContent><case condition="false"><math>1</math></case><else><math>4</math></else></conditionalContent><math>2</math></group>
        <conditionalContent name="cc"><case condition="false"><math>1</math><math>2</math></case></conditionalContent>
        <conditionalContent name="cc2"><case condition="$b"><math>1</math></case><else/></conditionalContent>
    </setup>
    <p name="q"><math extend="$g1"/>|<math extend="$g2"/>|<math extend="$g3"/>|<math extend="$cc"/>|<math extend="$cc2"/>|after</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|＿|after" }]
    diagnostics:
        - { level: error, marks: <math extend="$g1"/>, quotes: [$g1, <math>] }
        - { level: error, marks: <math extend="$g2"/>, quotes: [$g2, <math>] }
        - { level: error, marks: <math extend="$g3"/>, quotes: [$g3, <math>] }
        - { level: error, marks: <math extend="$cc"/>, quotes: [$cc, <math>] }
        - { level: info, marks: <math extend="$cc2"/> }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|1|after" }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (setBoolean): no info at "<math extend=\"$cc2\"/>"'
```

```yaml case
name: a repeat made from a reference that can name different written repeats, or from a property, a wrapper or one branch, is an error at load, by extend, copy or copyWithState, in a case not shown too, the same after a change and a reload
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2 3" valueName="v"><text>a$v</text></repeat></case><else><repeat name="r" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent>
        <conditionalContent name="cc2" extend="$cc"/>
        <select name="s"><option><repeat name="rs" for="1 2 3" valueName="v"><text>a$v</text></repeat></option><option><repeat name="rs" for="4 5" valueName="v"><text>b$v</text></repeat></option></select>
        <select name="s2" numToSelect="2"><option><repeat name="rt" for="1 2 3" valueName="v"><text>a$v</text></repeat></option><option><repeat name="rt" for="4 5" valueName="v"><text>b$v</text></repeat></option></select>
        <repeat name="outer" for="1 2"><conditionalContent name="cc"><case condition="$b"><repeat name="ro" for="1 2 3" valueName="v"><text>a$v</text></repeat></case><else><repeat name="ro" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent></repeat>
        <section name="sec"><select name="ss"><option><repeat name="rq" for="1 2 3" valueName="v"><text>a$v</text></repeat></option><option><repeat name="rq" for="4 5" valueName="v"><text>b$v</text></repeat></option></select></section><section name="sec2" copy="$sec"/>
        <section name="sec3"><select name="ss2" numToSelect="2"><option><repeat name="rv" for="1 2 3" valueName="v"><text>a$v</text></repeat></option><option><repeat name="rv" for="4 5" valueName="v"><text>b$v</text></repeat></option></select></section><section name="sec4" copy="$sec3"/>
        <conditionalContent><case condition="true"><repeat name="ru" for="1 2 3" valueName="v"><text>a$v</text></repeat></case><else><repeat name="ru" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent>
        <repeat name="o2" for="1 2"><repeat name="inner" for="1 2"><conditionalContent><case condition="$b"><repeat name="ri" for="1 2 3" valueName="v"><text>a$v</text></repeat></case><else><repeat name="ri" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent></repeat></repeat>
        <conditionalContent name="c1"><case condition="true"><repeat name="r1" for="1 2" valueName="v"><text>a$v</text></repeat></case></conditionalContent>
        <select name="s1"><option><repeat name="r1s" for="1 2" valueName="v"><text>a$v</text></repeat></option></select>
        <option name="o"><repeat name="rc" for="1 2" valueName="v"><text>a$v</text></repeat></option>
        <select name="sc"><option copy="$o"><text>y</text></option><option><repeat name="rc" for="4 5" valueName="v"><text>b$v</text></repeat></option></select>
        <conditionalContent><case name="k1" condition="false"><repeat name="rk" for="1 2" valueName="v"><text>a$v</text></repeat></case></conditionalContent>
        <conditionalContent name="ck"><case copy="$k1" condition="true"/><else><repeat name="rk" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent>
        <group name="h"><repeat for="1 2" valueName="v"><text>a$v</text></repeat></group>
        <repeat name="o5" for="1"><repeat for="1 2">x</repeat></repeat>
    </setup>
    <p name="q"><repeat extend="$cc"/>|<repeat copy="$cc.r"/>|<repeat copyWithState="$cc2.r"/>|<repeat extend="$s.rs"/>|<repeat copy="$s2[2].rt"/>|<repeat extend="$outer[1].cc.ro"/>|<repeat extend="$outer[1].cc"/>|<repeat copyWithState="$sec2.ss.rq"/>|<repeat extend="$ru"/>|<repeat extend="$o2[1].inner[1].ri"/>|<repeat extend="$c1.r1"/>|<repeat extend="$s1.r1s"/>|<repeat extend="$sc.rc"/>|<repeat extend="$ck.rk"/>|<repeat extend="$h"/>|<repeat extend="$o5[1]"/>|<repeat extend="$cc.hidden"/>|<repeat extend="$s2[2].hidden"/>|<repeat extend="$cc.r.hidden"/>|<repeat extend="$sec4.ss2[2].rv"/>|<conditionalContent><case condition="$b"><repeat extend="$cc.r"/></case></conditionalContent>|after</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics: &c4
        - { level: error, marks: <repeat extend="$cc"/>, quotes: [$cc, <repeat>] }
        - { level: error, marks: <repeat copy="$cc.r"/>, quotes: [$cc.r, <repeat>] }
        - { level: error, marks: <repeat copyWithState="$cc2.r"/>, quotes: [$cc2.r, <repeat>] }
        - { level: error, marks: <repeat extend="$s.rs"/>, quotes: [$s.rs, <repeat>] }
        - { level: error, marks: '<repeat copy="$s2[2].rt"/>', quotes: ['$s2[2].rt', <repeat>] }
        - { level: error, marks: '<repeat extend="$outer[1].cc.ro"/>', quotes: ['$outer[1].cc.ro', <repeat>] }
        - { level: error, marks: '<repeat extend="$outer[1].cc"/>', quotes: ['$outer[1].cc', <repeat>] }
        - { level: error, marks: <repeat copyWithState="$sec2.ss.rq"/>, quotes: [$sec2.ss.rq, <repeat>] }
        - { level: error, marks: <repeat extend="$ru"/>, quotes: [$ru, <repeat>] }
        - { level: error, marks: '<repeat extend="$o2[1].inner[1].ri"/>', quotes: ['$o2[1].inner[1].ri', <repeat>] }
        - { level: error, marks: <repeat extend="$c1.r1"/>, quotes: [$c1.r1, <repeat>] }
        - { level: error, marks: <repeat extend="$s1.r1s"/>, quotes: [$s1.r1s, <repeat>] }
        - { level: error, marks: <repeat extend="$sc.rc"/>, quotes: [$sc.rc, <repeat>] }
        - { level: error, marks: <repeat extend="$ck.rk"/>, quotes: [$ck.rk, <repeat>] }
        - { level: error, marks: <repeat extend="$h"/>, quotes: [$h, <repeat>] }
        - { level: error, marks: '<repeat extend="$o5[1]"/>', quotes: ['$o5[1]', <repeat>] }
        - { level: error, marks: <repeat extend="$cc.hidden"/>, quotes: [$cc.hidden, <repeat>] }
        - { level: error, marks: '<repeat extend="$s2[2].hidden"/>', quotes: ['$s2[2].hidden', <repeat>] }
        - { level: error, marks: <repeat extend="$cc.r.hidden"/>, quotes: [$cc.r.hidden, <repeat>] }
        - { level: error, marks: '<repeat extend="$sec4.ss2[2].rv"/>', quotes: ['$sec4.ss2[2].rv', <repeat>] }
        - { level: error, marks: <repeat extend="$cc.r"/>, quotes: [$cc.r, <repeat>] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *c4 } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *c4 } }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box in the case that isn't shown"
        fails:
            - "after the load: q shows"
    cells:
        ref: "#4730"
        reason: "the error of a repeat made from a name after a pick is at the reference, an unknown reference, and doesn't quote the repeat"
        fails:
            - 'no error at "<repeat extend=\"$s2[2].hidden\"/>" quoting ["$s2[2].hidden","<repeat>"]'
            - 'unexpected error doenet-w0104 at "$s2[2].hidden"'
```

```yaml case
name: a collect, sort, shuffle, conditional, sequence or chooser made from what a branch shows is an error at load, through a case, an iteration and a copy of a section, the same after a change and a reload
doenetML: |
    <booleanInput name="b"/>
    <setup>
        <p name="q1"><text>x</text></p><p name="q2"><text>y</text></p>
        <conditionalContent name="ca"><case condition="$b"><collect name="c" componentType="text" from="$q1"/></case><else><collect name="c" componentType="text" from="$q2"/></else></conditionalContent>
        <conditionalContent name="cb"><case condition="$b"><sort name="c">3 1 2</sort></case><else><sort name="c">9 8</sort></else></conditionalContent>
        <conditionalContent name="cd"><case condition="$b"><shuffle name="c">3 1 2</shuffle></case><else><shuffle name="c">9 8</shuffle></else></conditionalContent>
        <conditionalContent name="ce"><case condition="$b"><conditionalContent name="c"><case condition="true"><math>1</math></case></conditionalContent></case><else><conditionalContent name="c"><case condition="true"><math>2</math></case></conditionalContent></else></conditionalContent>
        <conditionalContent name="cf"><case condition="$b"><sequence name="c" to="3"/></case><else><sequence name="c" to="5"/></else></conditionalContent>
        <conditionalContent name="cg"><case condition="$b"><selectFromSequence name="c" to="3"/></case><else><selectFromSequence name="c" to="5"/></else></conditionalContent>
        <repeat name="outer" for="1 2"><conditionalContent name="cc"><case condition="$b"><sequence to="3"/></case><else><sequence to="4"/></else></conditionalContent></repeat>
        <section name="sec"><select name="s"><option><sequence to="3"/></option><option><sequence to="5"/></option></select></section><section name="sec2" copy="$sec"/>
        <repeat name="o3" for="1 2"><select name="s"><option><selectFromSequence to="3"/></option></select></repeat>
    </setup>
    <p name="q"><collect extend="$ca.c"/>|<sort extend="$cb.c"/>|<shuffle extend="$cd.c"/>|<conditionalContent extend="$ce.c"/>|<sequence extend="$cf.c"/>|<selectFromSequence extend="$cg.c"/>|<sequence extend="$cf"/>|<sequence extend="$outer[1].cc"/>|<sequence extend="$sec2.s"/>|<selectFromSequence extend="$o3[1].s"/>|after</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics: &c5
        - { level: error, marks: <collect extend="$ca.c"/>, quotes: [$ca.c, <collect>] }
        - { level: error, marks: <sort extend="$cb.c"/>, quotes: [$cb.c, <sort>] }
        - { level: error, marks: <shuffle extend="$cd.c"/>, quotes: [$cd.c, <shuffle>] }
        - { level: error, marks: <conditionalContent extend="$ce.c"/>, quotes: [$ce.c, <conditionalContent>] }
        - { level: error, marks: <sequence extend="$cf.c"/>, quotes: [$cf.c, <sequence>] }
        - { level: error, marks: <selectFromSequence extend="$cg.c"/>, quotes: [$cg.c, <selectFromSequence>] }
        - { level: error, marks: <sequence extend="$cf"/>, quotes: [$cf, <sequence>] }
        - { level: error, marks: '<sequence extend="$outer[1].cc"/>', quotes: ['$outer[1].cc', <sequence>] }
        - { level: error, marks: <sequence extend="$sec2.s"/>, quotes: [$sec2.s, <sequence>] }
        - { level: error, marks: '<selectFromSequence extend="$o3[1].s"/>', quotes: ['$o3[1].s', <selectFromSequence>] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *c5 } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *c5 } }
```

```yaml case
principle: REFERENCES-1.9
name: a repeat made from a name a case shows, that also writes for or sits in that case, gets one error at load
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2 3" valueName="v"><text>a$v</text></repeat></case><else><repeat name="r" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent>
    <p name="p"><repeat name="r2" extend="$cc.r" for="7 8"/>|after</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|after" }]
    diagnostics:
        - { level: error, marks: '<repeat name="r2" extend="$cc.r" for="7 8"/>' }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="r" extend="$cc.r"/></case><else><repeat name="r" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent><p>after</p>
      expect:
          diagnostics:
              - { level: error, marks: '<repeat name="r" extend="$cc.r"/>' }
```

```yaml case
name: a text extending a conditional shows the text of the case that holds, one written in a case or one a case refers to
doenetML: |
    <setup><text name="jump">jump</text></setup><booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><text>skip</text></case><else>$jump</else></conditionalContent>
    <p name="p"><text extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "jump" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "skip" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "jump" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "skip" }] } }
```

```yaml case
name: a coords or a math made from a point, or from its coords, is its coordinates, letters too; a number made from a math input follows it, and is NaN for a letter
principle: VALUES-1.1
doenetML: |
    <setup><point name="P">(x,y)</point></setup><mathInput name="mi" prefill="2"/>
    <p name="p"><coords extend="$P"/>|<coords extend="$P.coords"/>|<math extend="$P"/>|<math extend="$P.coords"/></p>
    <p name="q"><math extend="$mi"/>|<number extend="$mi"/></p>
expect: { showsOf: [{ name: p, shows: "(x, y)|(x, y)|(x, y)|(x, y)" }, { name: q, shows: "2|2" }] }
steps:
    - { do: typeMath, name: mi, value: a, expect: { showsOf: [{ name: q, shows: "a|NaN" }] } }
```

```yaml case
name: a line shown by a conditional written in a number is an error, with a blank there, and the conditional's slope is read
doenetML: |
    <boolean name="b" hide>true</boolean>
    <setup><conditionalContent name="cc"><case condition="$b"><line through="(0,0) (1,2)"/></case></conditionalContent></setup>
    <p><number><conditionalContent><case condition="$b"><line through="(0,0) (1,3)"/></case></conditionalContent></number>|<number>$cc.slope</number></p>
expect:
    shows: "＿ ⟦⟧|2"
    diagnostics: [{ level: error, marks: '<line through="(0,0) (1,3)"/>' }]
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the blank is NaN, and the warning marks the whole conditional, not the line"
        fails:
            - 'after the load: shows'
            - 'no error at "<line through=\"(0,0) (1,3)\"/>"'
            - 'unexpected warning doenet-w0203 at "<conditionalContent><case condition=\"$b\"><line through=\"(0,0) (1,3)\"/></case></conditionalContent>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<line through=\"(0,0) (1,3)\"/>"'
            - 'unexpected warning doenet-w0203 at "<line through=\"(0,0) (1,3)\"/>"'
```

```yaml case
name: a label written in a group in a text is its text
doenetML: <p><text><group><label>hi</label></group></text></p>
expect: { shows: "hi" }
```

```yaml case
name: an angle from a text of LaTeX without isLatex is missing, as a math from it is, with an info, and with isLatex is its measure
doenetML: |
    <setup><text name="t">\frac{\pi}{2}</text><text name="u" isLatex>\frac{\pi}{2}</text></setup>
    <p><angle extend="$t"/>|<math extend="$t"/>|<angle name="a" extend="$u"/>|$a.radians</p>
expect:
    shows: "＿|＿|\\frac{\\pi}{2}|\\frac{\\pi}{2}"
    diagnostics:
        - { level: info, marks: '<angle extend="$t"/>', code: doenet-i0053 }
        - { level: info, marks: '<math extend="$t"/>', code: doenet-i0053 }
expectedFailures:
    cells:
        ref: "#4336, #4515"
        reason: "isLatex is refused, and there is no info"
        fails:
            - 'after the load: shows'
            - 'after the load: no info at "<angle extend=\"$t\"/>"'
            - 'after the load: no info at "<math extend=\"$t\"/>"'
    js:
        ref: "#2804"
        reason: "no info at the math"
        fails:
            - 'after the load: no info at "<math extend=\"$t\"/>"'
```

```yaml case
name: a value from another value or an angle, and a point, a vector or a math from another of them, from coords or from a tuple, holds what its source does
doenetML: |
    <setup><text name="t">5.0</text><math name="m">x+1</math><math name="tup">(5,6)</math><number name="n">3</number><boolean name="b">true</boolean><vector name="v">(1,2)</vector><point name="P">(3,4)</point><coords name="c">(7,8)</coords><angle name="a">pi/2</angle></setup>
    <p name="p"><number extend="$t"/>|<text name="tm" extend="$m"/>|<math name="mn" extend="$n"/>|<text name="tb" extend="$b"/>|<math name="ma" extend="$a"/></p>
    <p name="q"><point name="A" extend="$v"/>|<vector name="w" extend="$P"/>|<math name="mP" extend="$P"/>|<point name="B" extend="$tup"/>|<point name="C" extend="$c"/>|<math name="mc" extend="$c"/>|<point name="D" extend="$P.coords"/></p>
    <p name="r">$tm.numCharacters|$mn.numDimensions|$tb.numCharacters|$ma.numDimensions</p><p name="s">$A.coords|$w.magnitude|$mP.list|$B.coords|$C.coords|$mc.list|$D.coords</p>
expect: { showsOf: [{ name: p, shows: '5|x + 1|3|true|\frac{\pi}{2}' }, { name: q, shows: "(1, 2)|(3, 4)|(3, 4)|(5, 6)|(7, 8)|(7, 8)|(3, 4)" }, { name: r, shows: "5|1|4|1" }, { name: s, shows: "(1, 2)|5|3, 4|(5, 6)|(7, 8)|7, 8|(3, 4)" }] }
```

```yaml case
name: a coords from a vector, a point or a math whose value is a tuple holds its coordinates
doenetML: |
    <setup><math name="m">(5,6)</math><vector name="v">(1,2)</vector><point name="P">(3,4)</point></setup>
    <p name="p"><coords extend="$v"/>|<coords extend="$P"/>|<coords extend="$m"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2)|(3, 4)|(5, 6)" }] }
```

```yaml case
name: a coords from a math that is no tuple is missing, with an info, by extend and by copy
principle: [COPIES-2.2, REFERENCES-1.1]
doenetML: |
    <setup><math name="m">x+1</math></setup>
    <p name="p"><coords extend="$m"/>|<coords copy="$m"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }], diagnostics: [{ level: info, marks: <coords extend="$m"/> }, { level: info, marks: <coords copy="$m"/> }] }
```

```yaml case
name: a point or a vector from a math written with angle brackets has its coordinates, by extend and by copy
principle: COPIES-2.2
doenetML: |
    <setup><math name="m">⟨1,2⟩</math></setup>
    <p name="p"><point extend="$m"/>|<vector copy="$m"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2)|(1, 2)" }] }
```

```yaml case
name: a single tag from a group, a pick, an iteration, a substitute or a conditional that stands for one component is made from it
principle: LISTS-2.4
doenetML: |
    <setup><group name="g"><text>one</text></group><group name="h"><math>y</math></group><select name="s"><option><number>7</number></option></select><repeat name="r" for="1 2" valueName="i"><math>$i</math></repeat><substitute name="u" type="math" match="b" replacement="a">b+1</substitute><conditionalContent name="cc"><case condition="false"><math>1</math></case><else><math>2</math></else></conditionalContent></setup>
    <p name="p"><text extend="$g"/>|<math extend="$h"/>|<number extend="$s"/>|<math extend="$r[1]"/>|<math extend="$u"/>|<text extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "one|y|7|1|a + 1|2" }] }
```

```yaml case
name: a text from a charged ion, by extend or by copy, is its name
principle: COPIES-2.2
doenetML: |
    <setup><ion name="i" symbol="Na" charge="1"/></setup><p name="p"><text extend="$i"/>|<text copy="$i"/></p>
expect: { showsOf: [{ name: p, shows: "Sodium|Sodium" }] }
```

```yaml case
name: a number from a selectFromSequence that picks one is its pick
principle: CHOICES-1.8
doenetML: |
    <setup><selectFromSequence name="s" from="4" to="4"/></setup><p name="p"><number extend="$s"/></p>
expect: { showsOf: [{ name: p, shows: "4" }] }
```

```yaml case
name: a math from a sort or a shuffle holding one math is that math
doenetML: |
    <setup><sort name="s"><math>3</math></sort><shuffle name="t"><math>4</math></shuffle></setup><p name="p"><math extend="$s"/>|<math extend="$t"/></p>
expect: { showsOf: [{ name: p, shows: "3|4" }] }
```

```yaml case
name: a text from a paragraph, a graph, a div or a point, a math from a section or from an iteration holding a repeat, a point from a text and a number from a boolean are errors, in groups too, and the rest is shown
principle: [COPIES-2.2, DIAGNOSTICS-2.5]
doenetML: |
    <p name="before">before</p>
    <setup><p name="q">hello <math>x</math></p><section name="sec"><p>hi</p></section><graph name="G"><point>(1,2)</point></graph><div name="d"><p>hi</p></div><point name="P">(3,4)</point><text name="t">5</text><boolean name="b">true</boolean><boolean name="f">false</boolean><repeat name="rep" for="1 2" valueName="v"><repeatForSequence length="$v"><math>1</math></repeatForSequence></repeat><group name="gt"><text>one</text></group><group name="gP">$P</group><group name="ge"><math>(1,2)</math></group><group name="gx"><point extend="$ge"/></group></setup>
    <p name="p"><text copy="$q"/>|<math extend="$sec"/>|<text extend="$G"/>|<text copy="$d"/>|<text extend="$P"/>|<point extend="$t"/>|<number extend="$b"/>|<number copy="$f"/>|<math extend="$rep[1]"/></p>
    <p name="r"><point extend="$gt"/>|<text extend="$gP"/>|<text extend="$gx"/>|<boolean extend="$gx"/>|<collect copy="$gt"/></p>
    <p name="after">after</p>
expect: { showsOf: [{ name: before, shows: before }, { name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: r, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: after, shows: after }], diagnostics: [{ level: error, marks: '<text copy="$q"/>' }, { level: error, marks: '<math extend="$sec"/>' }, { level: error, marks: '<text extend="$G"/>' }, { level: error, marks: '<text copy="$d"/>' }, { level: error, marks: '<text extend="$P"/>' }, { level: error, marks: '<point extend="$t"/>' }, { level: error, marks: '<number extend="$b"/>' }, { level: error, marks: '<number copy="$f"/>' }, { level: error, marks: '<math extend="$rep[1]"/>' }, { level: error, marks: '<point extend="$gt"/>' }, { level: error, marks: '<text extend="$gP"/>' }, { level: error, marks: '<text extend="$gx"/>' }, { level: error, marks: '<boolean extend="$gx"/>' }, { level: error, marks: '<collect copy="$gt"/>' }] }
```

```yaml case
name: a text from a group holding a text and a missing point is an error, as from any group of two
principle: LISTS-2.4
doenetML: |
    <setup><math name="m">x</math><group name="g"><text>a</text><point extend="$m"/></group></setup><p name="p"><text extend="$g"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: '<text extend="$g"/>' }, { level: info, marks: '<point extend="$m"/>' }] }
```

```yaml case
name: a boolean from a math is an error whatever its value, by extend and by copy, and so is one from an interval or a list of them
principle: [COPIES-2.2, VALUES-1.4]
doenetML: |
    <setup><math name="half">1/2</math><math name="two">1+1</math><math name="zero">1-1</math><math name="inf" simplify>1/0</math><math name="x">x</math></setup><mathInput name="mi" prefill="(1,2)" fixed/>
    <setup><list name="il" type="interval"><interval>$mi</interval></list><interval name="i">$mi</interval></setup>
    <p name="p"><boolean extend="$half"/>|<boolean copy="$two"/>|<boolean extend="$zero"/>|<boolean extend="$inf"/>|<boolean extend="$x"/>|<boolean extend="$il"/>|<boolean extend="$i"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }], diagnostics: [{ level: error, marks: '<boolean extend="$half"/>' }, { level: error, marks: '<boolean copy="$two"/>' }, { level: error, marks: '<boolean extend="$zero"/>' }, { level: error, marks: '<boolean extend="$inf"/>' }, { level: error, marks: '<boolean extend="$x"/>' }, { level: error, marks: '<boolean extend="$il"/>' }, { level: error, marks: '<boolean extend="$i"/>' }] }
```

```yaml case
name: a collect copied from a conditional is an error, and a text or a conditional from it is made, a copied text keeping what it was made from, through a change and a reload
principle: COPIES-2.4
doenetML: |
    <booleanInput name="b"/>
    <group name="G"><conditionalContent name="cc"><case condition="$b"><text>yes</text></case><else><text>no</text></else></conditionalContent></group>
    <p name="p"><collect copy="$G.cc"/>|<text copy="$cc"/>|<conditionalContent copy="$G.cc"/>|<text extend="$G.cc"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|no|no|no" }], diagnostics: [{ level: error, marks: '<collect copy="$G.cc"/>' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "⟦⟧|no|yes|yes" }], diagnostics: [{ level: error, marks: '<collect copy="$G.cc"/>' }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "⟦⟧|no|yes|yes" }], diagnostics: [{ level: error, marks: '<collect copy="$G.cc"/>' }] } }
```

```yaml case
name: a point from a math that is no tuple, by extend or by copy, is missing, with an info
principle: [COPIES-2.2, REFERENCES-1.1]
doenetML: |
    <setup><math name="m">x+1</math></setup>
    <p name="p"><point extend="$m"/>|<point copy="$m"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }], diagnostics: [{ level: info, marks: '<point extend="$m"/>' }, { level: info, marks: '<point copy="$m"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a point or a vector from the tuple a math input or a choice input holds has its coordinates
doenetML: |
    <mathInput name="mi" prefill="(3,4)" fixed/><choiceInput name="ci" preselectChoice="2" fixed><choice><math>x</math></choice><choice><math>(6,8)</math></choice></choiceInput>
    <p name="p"><point name="A" extend="$mi"/></p><p name="q"><point name="B" extend="$ci"/>|<vector name="v" extend="$ci"/></p><p name="r">$A.coords|$B.coords|$v.magnitude</p>
expect: { showsOf: [{ name: p, shows: "(3, 4)" }, { name: q, shows: "(6, 8)|(6, 8)" }, { name: r, shows: "(3, 4)|(6, 8)|10" }] }
```

```yaml case
name: a text from a math input or a boolean input follows it, through a reload, and a math from a text input is its text read as a math
principle: REFERENCES-1.4
doenetML: |
    <mathInput name="mi" prefill="2"/><booleanInput name="bi" prefill="true"/><textInput name="ti" prefill="2x+x" fixed/>
    <p name="p"><text extend="$mi"/>|<text extend="$bi"/>|<math extend="$ti" simplify/></p>
expect: { showsOf: [{ name: p, shows: "2|true|3 x" }] }
steps:
    - { do: typeMath, name: mi, value: "x+1", expect: { showsOf: [{ name: p, shows: "x + 1|true|3 x" }] } }
    - { do: setBoolean, name: bi, value: false, expect: { showsOf: [{ name: p, shows: "x + 1|false|3 x" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "x + 1|false|3 x" }] } }
```

```yaml case
name: a point or a vector from a conditional or a group is made from the one math it holds through references, a conditional in it, or an extend
principle: LISTS-2.4
doenetML: |
    <setup><math name="m">(1,2)</math><conditionalContent name="a"><case condition="true">$m</case></conditionalContent><conditionalContent name="b"><case condition="true"><conditionalContent><case condition="true"><math>(3,4)</math></case></conditionalContent></case></conditionalContent><conditionalContent name="c"><case condition="true"><math>(5,6)</math></case></conditionalContent><group name="g">$c</group><group name="h"><point extend="$c"/></group></setup>
    <p name="p"><point extend="$a"/>|<point extend="$b"/>|<point extend="$g"/>|<vector extend="$h"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2)|(3, 4)|(5, 6)|(5, 6)" }] }
```

```yaml case
name: a math from a list of two maths is an error, by extend and by copy, and one from a group holding only a space is a blank
principle: [COPIES-2.2, LISTS-1.3, VALUES-1.2]
doenetML: |
    <setup><list name="l" type="math">1 2</list><group name="g"> </group></setup><p name="p"><math extend="$l"/>|<math copy="$l"/></p><p name="q"><math extend="$g"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }, { name: q, shows: "＿" }], diagnostics: [{ level: error, marks: '<math extend="$l"/>' }, { level: error, marks: '<math copy="$l"/>' }, { level: info, marks: '<math extend="$g"/>' }] }
```

```yaml case
name: a single tag from a group of two is an error, a setup beside them not counted, and one of the two in a group
principle: LISTS-2.4
doenetML: |
    <setup><math name="m">x</math><group name="g"><setup><math>5</math></setup><math>1</math><math>2</math></group><group name="h"><group>$m</group><text>t</text></group></setup>
    <p name="p"><math extend="$g"/>|<text extend="$g"/>|<math extend="$h"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧" }], diagnostics: [{ level: error, marks: '<math extend="$g"/>' }, { level: error, marks: '<text extend="$g"/>' }, { level: error, marks: '<math extend="$h"/>' }] }
```

```yaml case
name: a single tag from a group of two named through a select, or from a group holding a reference to it, is an error
principle: LISTS-2.4
doenetML: |
    <setup><select name="s"><option><group name="go"><text>a</text><text>b</text></group></option></select><group name="k">$s.go</group></setup>
    <p name="p"><text extend="$s.go"/>|<point extend="$k"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }], diagnostics: [{ level: error, marks: '<text extend="$s.go"/>' }, { level: error, marks: '<point extend="$k"/>' }] }
expectedFailures:
    cells:
        ref: "#3894"
        reason: "a reference to a group in a pick is refused, and a point from the group holding it is a blank with no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<point extend=\"$k\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "$s.go"'
```

```yaml case
name: a number from coords is an error
doenetML: |
    <setup><coords name="c">(3,4)</coords></setup><p name="p"><number extend="$c"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: '<number extend="$c"/>' }] }
```

```yaml case
name: a number from a text of an expression, or of a word, is missing, with an info
principle: REFERENCES-1.1
doenetML: |
    <setup><text name="t">x+1</text><text name="u">two</text></setup>
    <p name="p"><number extend="$t"/>|<number extend="$u"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }], diagnostics: [{ level: info, marks: '<number extend="$t"/>' }, { level: info, marks: '<number extend="$u"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing <number> as NaN"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a number from a text input that holds a word is missing, with an info
principle: REFERENCES-1.1
doenetML: |
    <textInput name="ti" prefill="yes" fixed/>
    <p name="p"><number extend="$ti"/></p>
expect: { showsOf: [{ name: p, shows: "＿" }], diagnostics: [{ level: info, marks: '<number extend="$ti"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing <number> as NaN"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a point from a math input or a choice input that holds no tuple is missing, with an info
principle: REFERENCES-1.1
doenetML: |
    <mathInput name="mi" prefill="x" fixed/><choiceInput name="ci" preselectChoice="1" fixed><choice><math>x</math></choice><choice><math>(1,2)</math></choice></choiceInput>
    <p name="p"><point extend="$mi"/>|<point extend="$ci"/></p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }], diagnostics: [{ level: info, marks: '<point extend="$mi"/>' }, { level: info, marks: '<point extend="$ci"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a point from a coordinate, which is one number, is missing, with an info
principle: REFERENCES-1.1
doenetML: |
    <setup><point name="P">(3,4)</point></setup><p name="p"><point extend="$P.x"/></p>
expect: { showsOf: [{ name: p, shows: "＿" }], diagnostics: [{ level: info, marks: '<point extend="$P.x"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a point from a math stays missing, with one info, while each value typed is no tuple, through a reload
principle: REFERENCES-1.1
doenetML: |
    <mathInput name="mi" prefill="x"/><math name="m">$mi</math>
    <p name="p"><point extend="$m"/></p><p name="q">$m</p>
expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "x" }], diagnostics: [{ level: info, marks: '<point extend="$m"/>' }] }
steps:
    - { do: typeMath, name: mi, value: "y", expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "y" }], diagnostics: [{ level: info, marks: '<point extend="$m"/>' }] } }
    - { do: typeMath, name: mi, value: "z", expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "z" }], diagnostics: [{ level: info, marks: '<point extend="$m"/>' }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "z" }], diagnostics: [{ level: info, marks: '<point extend="$m"/>' }] } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeMath): p shows'
            - 'after step 3 (reload): p shows'
```

```yaml case
name: a point from a list whose one entry is written from an input is an error at load, through a change and a reload
principle: [LISTS-1.3, DIAGNOSTICS-1.1]
doenetML: |
    <mathInput name="mi" prefill="x"/><setup><list name="l" type="math">$mi</list></setup><p name="p"><point extend="$l"/>|$mi.value</p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|x" }], diagnostics: [{ level: error, marks: '<point extend="$l"/>' }] }
steps:
    - { do: typeMath, name: mi, value: "(1,2)", expect: { showsOf: [{ name: p, shows: "⟦⟧|(1, 2)" }], diagnostics: [{ level: error, marks: '<point extend="$l"/>' }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "⟦⟧|(1, 2)" }], diagnostics: [{ level: error, marks: '<point extend="$l"/>' }] } }
expectedFailures:
    js:
        ref: "#4522"
        reason: "a tag made from a list of one is made from its entry: no error, an info while the entry is no tuple"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<point extend=\"$l\"/>"'
            - 'after the load: unexpected info doenet-i0053 at "<point extend=\"$l\"/>"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): no error at "<point extend=\"$l\"/>"'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): no error at "<point extend=\"$l\"/>"'
```

```yaml case
name: a math or a coords from a list whose count an input decides is an error at load, whatever the count, through a change and a reload
principle: [LISTS-1.3, DIAGNOSTICS-1.1]
doenetML: |
    <mathInput name="n" prefill="1"/><setup><list name="k" type="math" maxNumber="$n">1 2</list><list name="l" type="math" maxNumber="$n">(1,2) (7,8)</list></setup><p name="p"><math extend="$k"/>|<coords extend="$l"/>|$n.value</p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|1" }], diagnostics: [{ level: error, marks: '<math extend="$k"/>' }, { level: error, marks: '<coords extend="$l"/>' }, { level: info, marks: 'maxNumber="$n"' }, { level: info, marks: 'maxNumber="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|2" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|0" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|0" }] } }
expectedFailures:
    js:
        ref: "#4522, #4741, #4306"
        reason: "a tag made from a list of one is made from its entry, with no error, and while the list holds another count is a blank with an info (e0064); no info at load where a reader could cause it"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeMath): p shows'
            - 'after step 3 (reload): p shows'
            - 'no error at "<math extend=\"$k\"/>"'
            - 'no error at "<coords extend=\"$l\"/>"'
            - 'no info at "maxNumber=\"$n\""'
            - 'unexpected info doenet-e0064 at "<math extend=\"$k\"/>"'
            - 'unexpected info doenet-e0064 at "<coords extend=\"$l\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "maxNumber=\"$n\""'
```

```yaml case
name: a point from a group holding a text beside a repeat in error is an error at the point, beside the repeat's own
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
doenetML: |
    <setup><group name="h"><text>hi</text><repeat extend="$t"/></group><text name="t">a</text></setup><p name="q"><point extend="$h"/></p>
expect: { showsOf: [{ name: q, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: '<repeat extend="$t"/>' }, { level: error, marks: '<point extend="$h"/>' }] }
```

```yaml case
name: a math from a conditional with two maths in a case or a text in one, and a text from one with a point in a case, are errors whatever case is shown, and one with a number in each case follows it, through a reload
principle: CHOICES-1.8
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="two"><case condition="$b"><math>a</math><math>c</math></case><else><math>d</math></else></conditionalContent>
    <conditionalContent name="mixed"><case condition="$b"><math>1</math></case><else><text>2</text></else></conditionalContent>
    <conditionalContent name="unrelated"><case condition="$b"><point>(1,2)</point></case><else><text>no</text></else></conditionalContent>
    <conditionalContent name="one"><case condition="$b"><number>1</number></case><else><number>2</number></else></conditionalContent>
    <p name="p"><math extend="$two"/>|<math extend="$mixed"/>|<text extend="$unrelated"/>|<math extend="$one"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|2" }], diagnostics: &d1 [{ level: error, marks: '<math extend="$two"/>' }, { level: error, marks: '<math extend="$mixed"/>' }, { level: error, marks: '<text extend="$unrelated"/>' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|1" }], diagnostics: *d1 } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|1" }], diagnostics: *d1 } }
```

```yaml case
name: a math written around a conditional of a math or a text reads the one shown
principle: CHOICES-1.8
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="mixed"><case condition="$b"><math>1</math></case><else><text>2</text></else></conditionalContent>
    <p name="p"><math>$mixed</math></p>
expect: { showsOf: [{ name: p, shows: "2" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1" }] } }
```

```yaml case
name: a text from a conditional whose cases hold bare text is the text of the case shown
principle: CHOICES-1.8
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b">hi</case><else>bye</else></conditionalContent>
    <p name="p"><text extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "bye" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "hi" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "hi" }] } }
```

```yaml case
name: a math from a conditional whose case holds a reference to a number is that number, and one with bare text in the else is an error
principle: CHOICES-1.8
doenetML: |
    <booleanInput name="b"/><number name="n">5</number>
    <conditionalContent name="cc"><case condition="$b">$n</case><else><number>2</number></else></conditionalContent>
    <conditionalContent name="dd"><case condition="$b">$n</case><else>two</else></conditionalContent>
    <p name="p"><math extend="$cc"/></p><p name="q">[<math extend="$dd"/>]</p>
expect: { showsOf: [{ name: p, shows: "2" }, { name: q, shows: "[⟦⟧]" }], diagnostics: &d3 [{ level: error, marks: '<math extend="$dd"/>' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "5" }, { name: q, shows: "[⟦⟧]" }], diagnostics: *d3 } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "5" }, { name: q, shows: "[⟦⟧]" }], diagnostics: *d3 } }
```

```yaml case
name: a math from a group holding a reference to a math or to a coordinate is what the reference names
principle: LISTS-2.4
doenetML: |
    <setup><math name="y">x+1</math><point name="P">(1,2)</point><group name="g">$y</group><group name="h">$P.x</group></setup>
    <p name="p"><math extend="$g"/>|<math extend="$h"/></p>
expect: { showsOf: [{ name: p, shows: "x + 1|1" }] }
```

```yaml case
name: a text from a group holding bare text is that text
principle: LISTS-2.4
doenetML: |
    <group name="g">hello</group> <p name="p"><text extend="$g"/></p>
expect: { showsOf: [{ name: p, shows: "hello" }] }
```

```yaml case
name: a math from a pick holding a conditional follows the case shown, through a reload
principle: [CHOICES-1.8, LISTS-1.3]
doenetML: |
    <booleanInput name="b"/>
    <select name="s"><option><conditionalContent><case condition="$b"><math>1</math></case><else><math>3</math></else></conditionalContent></option></select>
    <p name="p"><math extend="$s"/></p>
expect: { showsOf: [{ name: p, shows: "3" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "1" }] } }
expectedFailures:
    cells:
        ref: "#5015"
        reason: "a math from a pick that holds a conditional is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$s\"/>"'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$s\"/>"'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<math extend=\"$s\"/>"'
```

```yaml case
name: a math from a group or a case holding a conditional follows the case shown, through a reload
principle: [CHOICES-1.8, LISTS-2.4]
doenetML: |
    <booleanInput name="b"/>
    <group name="g"><conditionalContent><case condition="$b"><math>1</math></case><else><math>2</math></else></conditionalContent></group>
    <conditionalContent name="cc"><case condition="true"><conditionalContent><case condition="$b"><math>3</math></case><else><math>4</math></else></conditionalContent></case></conditionalContent>
    <p name="p"><math extend="$g"/>|<math extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "2|4" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1|3" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "1|3" }] } }
```

```yaml case
name: a math from a pick holding a select that picks one is the pick within
principle: CHOICES-1.8
doenetML: |
    <select name="s"><option><select><option><math>5</math></option></select></option></select>
    <p name="p"><math extend="$s"/></p>
expect: { showsOf: [{ name: p, shows: "5" }] }
expectedFailures:
    cells:
        ref: "#5015"
        reason: "a math from a pick that holds a select is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$s\"/>"'
```

```yaml case
name: a math from a conditional whose case names a conditional in an extend of a module follows both, through a reload
principle: [REFERENCES-1.10, CHOICES-1.8]
doenetML: |
    <booleanInput name="b"/><booleanInput name="d"/>
    <module name="mod"><conditionalContent name="one"><case condition="$d"><math>1</math></case><else><math>2</math></else></conditionalContent></module>
    <module name="m2" extend="$mod"/>
    <conditionalContent name="cc"><case condition="$b">$m2.one</case><else><math>3</math></else></conditionalContent>
    <p name="p"><math extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "3" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: setBoolean, name: d, value: true, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "1" }] } }
```

```yaml case
name: a math from a conditional whose case names an extend, or an entry of a list, in an extend of a module is what the name gives
principle: REFERENCES-1.10
doenetML: |
    <booleanInput name="b"/><setup><math name="n">5</math></setup>
    <module name="mod"><math name="go" extend="$n"/></module><module name="m2" extend="$mod"/>
    <module name="ml"><list name="l" type="math">1 2</list></module><module name="ml2" extend="$ml"/>
    <conditionalContent name="cc"><case condition="$b">$m2.go</case><else><math>3</math></else></conditionalContent>
    <conditionalContent name="dd"><case condition="$b"><math>4</math></case><else>$ml2.l[1]</else></conditionalContent>
    <p name="p"><math extend="$cc"/>|<math extend="$dd"/></p>
expect: { showsOf: [{ name: p, shows: "3|1" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "5|4" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "5|4" }] } }
expectedFailures:
    cells:
        ref: "#4896"
        reason: "a math from a conditional whose case holds a reference is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$cc\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$dd\"/>"'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$cc\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$dd\"/>"'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<math extend=\"$cc\"/>"'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<math extend=\"$dd\"/>"'
```

```yaml case
name: a math from an extend of a group counts what the group holds and what the extend adds, so from one component it is made, and from two, or a case holding the two, are errors whatever case is shown
principle: [PLACEMENT-1.2, LISTS-2.4]
doenetML: |
    <booleanInput name="b"/>
    <group name="g"><math>1</math></group><group name="h" extend="$g"><math>2</math></group>
    <group name="e"/><group name="k" extend="$e"><math>7</math></group>
    <conditionalContent name="cc"><case condition="$b">$h</case><else><math>3</math></else></conditionalContent>
    <p name="p"><math extend="$h"/>|<math extend="$cc"/>|<math extend="$k"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|7" }], diagnostics: &d4 [{ level: error, marks: '<math extend="$h"/>' }, { level: error, marks: '<math extend="$cc"/>' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|7" }], diagnostics: *d4 } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|7" }], diagnostics: *d4 } }
```

```yaml case
name: a list from a group of a math and a text, or from an iteration of them, is one item and no error
principle: LISTS-2.4
doenetML: |
    <group name="g"><math>1</math><text>t</text></group>
    <repeat name="r" for="1 2" valueName="v"><math>$v</math><text>a</text></repeat>
    <p name="p"><list name="l" extend="$g"/>: $l.numItems</p><p name="q"><list name="m" extend="$r[1]"/>: $m.numItems</p>
expect: { showsOf: [{ name: p, shows: "1t: 1" }, { name: q, shows: "1a: 1" }] }
expectedFailures:
    js:
        ref: "#5019"
        reason: "an error at each list (e0066): its items are taken to be the math and the text, not the group"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: unexpected error doenet-e0066 at "<list name=\"l\" extend=\"$g\"/>"'
            - 'after the load: unexpected error doenet-e0066 at "<list name=\"m\" extend=\"$r[1]\"/>"'
    cells:
        ref: "#4747, #4586"
        reason: "a list from a group of several, and one from an iteration of several, are refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: unexpected error doenet-e0065 at "<list name=\"l\" extend=\"$g\"/>"'
            - 'after the load: unexpected error cells-ambiguous-iteration at "<list name=\"m\" extend=\"$r[1]\"/>"'
```

```yaml case
name: a math from a group, a case or an iteration that holds a case, a group or a pick of two maths is an error at load, whatever is shown, through a change and a reload
principle: [LISTS-2.4, CHOICES-1.8]
doenetML: |
    <booleanInput name="b"/>
    <group name="g"><conditionalContent><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></group>
    <conditionalContent name="cc"><case condition="$b"><group><math>1</math><math>2</math></group></case><else><math>3</math></else></conditionalContent>
    <conditionalContent name="dd"><case condition="$b"><select><option><math>1</math><math>2</math></option></select></case><else><math>3</math></else></conditionalContent>
    <repeat name="r" for="1 2" valueName="v"><math>$v</math><math>2$v</math></repeat>
    <repeatForSequence name="rs" length="2"><math>1</math><math>2</math></repeatForSequence>
    <p name="p"><math extend="$g"/>|<math extend="$cc"/>|<math extend="$dd"/>|<math extend="$r[1]"/>|<math extend="$rs[1]"/>|after</p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: &d5 [{ level: error, marks: '<math extend="$g"/>' }, { level: error, marks: '<math extend="$cc"/>' }, { level: error, marks: '<math extend="$dd"/>' }, { level: error, marks: '<math extend="$r[1]"/>' }, { level: error, marks: '<math extend="$rs[1]"/>' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *d5 } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *d5 } }
```

```yaml case
name: a list from a conditional with no else is empty while no case is shown, and holds the case's math while it is, through a reload
principle: VALUES-1.2
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math>x</math></case></conditionalContent>
    <p name="p">[<list name="l" extend="$cc"/>] $l.numItems</p>
expect: { showsOf: [{ name: p, shows: "[] 0" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[x] 1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[x] 1" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "[] 0" }] } }
expectedFailures:
    cells:
        ref: "#4457"
        reason: "a list from a conditional with no else is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0065 at "<list name=\"l\" extend=\"$cc\"/>"'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list name=\"l\" extend=\"$cc\"/>"'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<list name=\"l\" extend=\"$cc\"/>"'
            - 'after step 3 (setBoolean): p shows'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<list name=\"l\" extend=\"$cc\"/>"'
```

```yaml case
name: a list from a repeat or a collect of maths is its items
principle: LISTS-2.5
doenetML: |
    <setup><repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat><group name="g"><math>a</math><math>b</math></group><collect name="c" componentType="math" from="$g"/></setup>
    <p name="p"><list name="l" extend="$r"/>|<list name="m" extend="$c"/>|$l.numItems|$m.numItems</p>
expect: { showsOf: [{ name: p, shows: "1, 2|a, b|2|2" }] }
```

```yaml case
name: a list from a select whose numToSelect is a reference is its picks
principle: LISTS-2.5
doenetML: |
    <setup><number name="n">2</number></setup>
    <select name="s" numToSelect="$n"><option><math>p</math></option><option><math>p</math></option></select>
    <p name="p"><list name="l" extend="$s"/>|$l.numItems</p>
expect: { showsOf: [{ name: p, shows: "p, p|2" }], diagnostics: [{ level: info, marks: '<select name="s" numToSelect="$n"><option><math>p</math></option><option><math>p</math></option></select>' }] }
```

```yaml case
name: a number from a conditional of an integer or a number follows the case shown, through a reload
principle: LISTS-2.5
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><integer>3</integer></case><else><number>0.5</number></else></conditionalContent>
    <p name="p"><number extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "0.5" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "3" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "3" }] } }
```

```yaml case
name: an integer from a conditional of an integer or a number is the one shown, rounded, through a reload
principle: LISTS-2.5
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><integer>3</integer></case><else><number>0.5</number></else></conditionalContent>
    <p name="p"><integer extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "1" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "3" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "3" }] } }
```

```yaml case
name: a math from a conditional whose cases each name the next conditional, down to a group of one math, is that math, whatever case is shown
principle: CHOICES-1.8
doenetML: |
    <booleanInput name="b"/>
    <setup><group name="g3"><math>x</math></group></setup>
    <conditionalContent name="g2"><case condition="$b">$g3</case><else>$g3</else></conditionalContent>
    <conditionalContent name="g1"><case condition="$b">$g2</case><else>$g2</else></conditionalContent>
    <p name="p"><math extend="$g1"/></p>
expect: { showsOf: [{ name: p, shows: "x" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] x x x" } }
```

```yaml case
name: a math from a select whose options each name the next select is the innermost pick
principle: CHOICES-1.8
doenetML: |
    <setup><select name="s3"><option><math>x</math></option></select><select name="s2"><option>$s3</option><option>$s3</option></select><select name="s1"><option>$s2</option><option>$s2</option></select></setup>
    <p name="p"><math extend="$s1"/></p>
expect: { showsOf: [{ name: p, shows: "x" }] }
expectedFailures:
    cells:
        ref: "#5015"
        reason: "a math from a select whose options hold a reference is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0063 at "<math extend=\"$s1\"/>"'
```

```yaml case
name: a math from a group holding an empty group beside two maths, or beside a repeat, is an error
principle: LISTS-2.4
doenetML: |
    <setup><group name="g"><group/><math>7</math><math>8</math></group><group name="h"><group/><repeat for="1 2" valueName="v"><math>$v</math></repeat></group></setup>
    <p name="p"><math extend="$g"/>|<math extend="$h"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }], diagnostics: [{ level: error, marks: '<math extend="$g"/>' }, { level: error, marks: '<math extend="$h"/>' }] }
```

```yaml case
name: a math from a conditional of a math, a text and a coordinate is an error, whichever is shown
principle: CHOICES-1.8
doenetML: |
    <textInput name="t" prefill="a"/><setup><point name="P">(1,2)</point></setup>
    <conditionalContent name="cc"><case condition="$t = a"><math>1</math></case><case condition="$t = b"><text>a</text></case><else>$P.x</else></conditionalContent>
    <p name="p">[<math extend="$cc"/>]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: &d6 [{ level: error, marks: '<math extend="$cc"/>' }] }
steps:
    - { do: typeText, name: t, value: b, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: *d6 } }
    - { do: typeText, name: t, value: c, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: *d6 } }
```

```yaml case
name: a math from a conditional whose else is a copy of another's is made from it, and one from a conditional or a select with a copied case or option of text is an error
principle: CHOICES-1.8
doenetML: |
    <setup><conditionalContent name="c0"><case name="c" condition="false"><text>a</text></case><else name="e"><math>2</math></else></conditionalContent><select name="s0"><option name="o"><text>a</text></option></select></setup>
    <conditionalContent name="cc"><case condition="false"><math>1</math></case><else copy="$e"/></conditionalContent>
    <conditionalContent name="dd"><case copy="$c"/><else><math>2</math></else></conditionalContent>
    <select name="s"><option><math>1</math></option><option copy="$o"/></select>
    <p name="p"><math extend="$cc"/>|<math extend="$dd"/>|<math extend="$s"/></p>
expect: { showsOf: [{ name: p, shows: "2|⟦⟧|⟦⟧" }], diagnostics: [{ level: error, marks: '<math extend="$dd"/>' }, { level: error, marks: '<math extend="$s"/>' }] }
```

```yaml case
name: a math from an iteration of two, in an extend of a module, is an error at the math
principle: REFERENCES-1.10
doenetML: |
    <module name="m"><repeat name="r" for="1 2" valueName="v"><math>$v</math><math>2</math></repeat></module><module name="m2" extend="$m"/>
    <p name="p">[<math extend="$m2.r[1]"/>]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: [{ level: error, marks: '<math extend="$m2.r[1]"/>' }] }
```

```yaml case
name: a math and a text from a group holding an entry of a collect of maths are that entry
principle: LISTS-2.4
doenetML: |
    <setup><group name="g"><math>1</math><math>2</math></group><collect name="c" componentType="math" from="$g"/><group name="h">$c[1]</group></setup>
    <p name="p"><math extend="$h"/>|<text extend="$h"/></p>
expect: { showsOf: [{ name: p, shows: "1|1" }] }
```

```yaml case
name: a math from a group holding an entry of a collect of groups, a group of two maths, is an error
principle: LISTS-2.4
doenetML: |
    <setup><section name="sec"><group><math>2</math><math>3</math></group></section><collect name="c" componentType="group" from="$sec"/><group name="h">$c[1]</group></setup>
    <p name="p">[<math extend="$h"/>]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: [{ level: error, marks: '<math extend="$h"/>' }] }
expectedFailures:
    js:
        ref: "#5020"
        reason: "a blank with no diagnostic"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<math extend=\"$h\"/>"'
    cells:
        ref: "#4716"
        reason: "a collect of groups is refused, and so is the index after it; the math is an error too"
        fails:
            - 'after the load: unexpected error cells-not-indexable at "$c[1]"'
            - "after the load: p shows \"[＿]\", expected \"[⟦⟧]\""
            - "after the load: no error at \"<math extend=\\\"$h\\\"/>\""
            - "after the load: unexpected error doenet-w0073 at \"componentType=\\\"group\\\"\""
```

```yaml case
name: a point from a group or a conditional holding a math, and an extend of its paragraph, stay missing, with an info at the point, while each value typed is no tuple, through a reload
principle: REFERENCES-1.1
doenetML: |
    <mathInput name="mi" prefill="x"/><group name="g"><math>$mi</math></group><conditionalContent name="cc"><case condition="true"><math>$mi</math></case><else><math>5</math></else></conditionalContent>
    <p name="p1"><point extend="$g"/></p><p name="p3"><point extend="$cc"/></p><p name="p5" extend="$p1"/><p name="p7">$mi</p>
expect: { showsOf: [{ name: p1, shows: "＿" }, { name: p3, shows: "＿" }, { name: p5, shows: "＿" }, { name: p7, shows: "x" }], diagnostics: &d1 [{ level: info, marks: '<point extend="$g"/>' }, { level: info, marks: '<point extend="$cc"/>' }] }
steps:
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: p1, shows: "＿" }, { name: p3, shows: "＿" }, { name: p5, shows: "＿" }, { name: p7, shows: "1" }], diagnostics: *d1 } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "＿" }, { name: p3, shows: "＿" }, { name: p5, shows: "＿" }, { name: p7, shows: "1" }], diagnostics: *d1 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p3 shows'
            - 'after the load: p5 shows'
            - 'after step 1 (typeMath): p1 shows'
            - 'after step 1 (typeMath): p3 shows'
            - 'after step 1 (typeMath): p5 shows'
            - 'after step 2 (reload): p1 shows'
            - 'after step 2 (reload): p3 shows'
            - 'after step 2 (reload): p5 shows'
    cells:
        ref: "#4957"
        reason: "a point from a conditional has no info: which case is shown is decided as the document runs"
        fails:
            - 'after the load: no info at "<point extend=\"$cc\"/>"'
            - 'after step 1 (typeMath): no info at "<point extend=\"$cc\"/>"'
            - 'after step 2 (reload): no info at "<point extend=\"$cc\"/>"'
```

```yaml case
name: a point from a conditional of references, or from a group of it, stays missing, with an info at the point, while each value typed is no tuple, through a reload
principle: [REFERENCES-1.1, LISTS-2.4]
doenetML: |
    <mathInput name="mi" prefill="x"/><setup><math name="m">$mi</math><math name="m2">y</math><conditionalContent name="cc"><case condition="true">$m</case><else>$m2</else></conditionalContent><group name="g">$cc</group></setup>
    <p name="p1">[<point extend="$cc"/>]</p><p name="p2">[<point extend="$g"/>]</p><p name="p3">$mi</p>
expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: p2, shows: "[＿]" }, { name: p3, shows: "x" }], diagnostics: &dr [{ level: info, marks: '<point extend="$cc"/>' }, { level: info, marks: '<point extend="$g"/>' }] }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: p2, shows: "[＿]" }, { name: p3, shows: "5" }], diagnostics: *dr } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "[＿]" }, { name: p2, shows: "[＿]" }, { name: p3, shows: "5" }], diagnostics: *dr } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after step 1 (typeMath): p1 shows'
            - 'after step 1 (typeMath): p2 shows'
            - 'after step 2 (reload): p1 shows'
            - 'after step 2 (reload): p2 shows'
    cells:
        ref: "#4896"
        reason: "a point from a conditional whose cases hold references is refused"
        fails:
            - 'after the load: p2 shows'
            - 'after the load: no info at "<point extend=\"$cc\"/>"'
            - 'after the load: no info at "<point extend=\"$g\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$g\"/>"'
            - 'after step 1 (typeMath): p2 shows'
            - 'after step 1 (typeMath): no info at "<point extend=\"$cc\"/>"'
            - 'after step 1 (typeMath): no info at "<point extend=\"$g\"/>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0065 at "<point extend=\"$g\"/>"'
            - 'after step 2 (reload): p2 shows'
            - 'after step 2 (reload): no info at "<point extend=\"$cc\"/>"'
            - 'after step 2 (reload): no info at "<point extend=\"$g\"/>"'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<point extend=\"$g\"/>"'
```

```yaml case
name: a text from an iteration and a math from a list entry, by an index a button writes, follow the index, through a reload
principle: REFERENCES-1.1
doenetML: |
    <number name="n">1</number><updateValue name="u" target="$n" newValue="2"/><repeat name="r" for="a b" valueName="v"><text>$v</text></repeat><list name="ml">7 8</list>
    <p name="p1"><text extend="$r[$n]"/></p><p name="p2"><math extend="$ml[$n]"/></p>
expect: { showsOf: [{ name: p1, shows: "a" }, { name: p2, shows: "7" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p1, shows: "b" }, { name: p2, shows: "8" }] } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "b" }, { name: p2, shows: "8" }] } }
```

```yaml case
name: a math from an iteration of two by an index typed is an error at load, whether the index names an iteration or none, and nothing more
principle: DIAGNOSTICS-1.1
doenetML: |
    <mathInput name="k"/><repeat name="r" for="1 2" valueName="v"><math>$v</math><math>2</math></repeat>
    <p name="p">[<math extend="$r[$k]"/>]</p><p name="q">$k</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "＿" }], diagnostics: &d3 [{ level: error, marks: '<math extend="$r[$k]"/>' }] }
steps:
    - { do: typeMath, name: k, value: "1", expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "1" }], diagnostics: *d3 } }
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "2" }], diagnostics: *d3 } }
    - { do: typeMath, name: k, value: "0", expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "0" }], diagnostics: *d3 } }
    - { do: typeMath, name: k, value: "", expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "＿" }], diagnostics: *d3 } }
```

```yaml case
name: a point from a conditional of tuples and a math from it follow the case shown, a drag writes that case, and a copied point keeps the case it was made from, through a reload
principle: [REFERENCES-1.4, COPIES-1.1]
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent>
    <graph><point name="P" extend="$cc"/></graph><p name="p1">$P</p><p name="p3"><math extend="$cc"/></p><p name="p5"><point copy="$cc"/></p><p name="p7">$cc</p>
expect: { showsOf: [{ name: p1, shows: "(3, 4)" }, { name: p3, shows: "(3, 4)" }, { name: p5, shows: "(3, 4)" }, { name: p7, shows: "(3, 4)" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p1, shows: "(1, 2)" }, { name: p3, shows: "(1, 2)" }, { name: p5, shows: "(3, 4)" }, { name: p7, shows: "(1, 2)" }] } }
    - { do: drag, name: P, to: [5, 6], expect: { showsOf: [{ name: p1, shows: "(5, 6)" }, { name: p3, shows: "(5, 6)" }, { name: p5, shows: "(3, 4)" }, { name: p7, shows: "(5, 6)" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p1, shows: "(3, 4)" }, { name: p3, shows: "(3, 4)" }, { name: p5, shows: "(3, 4)" }, { name: p7, shows: "(3, 4)" }] } }
    - { do: drag, name: P, to: [7, 8], expect: { showsOf: [{ name: p1, shows: "(7, 8)" }, { name: p3, shows: "(7, 8)" }, { name: p5, shows: "(3, 4)" }, { name: p7, shows: "(7, 8)" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p1, shows: "(5, 6)" }, { name: p3, shows: "(5, 6)" }, { name: p5, shows: "(3, 4)" }, { name: p7, shows: "(5, 6)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "(5, 6)" }, { name: p3, shows: "(5, 6)" }, { name: p5, shows: "(3, 4)" }, { name: p7, shows: "(5, 6)" }] } }
```

```yaml case
name: a math from a conditional of numbers or of tuples, one with display digits of its own, and an extend of its paragraph follow the case shown, through a reload
principle: REFERENCES-1.9
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent><conditionalContent name="cc2"><case condition="$b"><number>3.14159</number></case><else><number>2</number></else></conditionalContent>
    <p name="p2"><math extend="$cc2" displayDigits="2"/></p><p name="p3"><math extend="$cc"/></p><p name="p6" extend="$p2"/>
expect: { showsOf: [{ name: p2, shows: "2" }, { name: p3, shows: "(3, 4)" }, { name: p6, shows: "2" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p2, shows: "3.1" }, { name: p3, shows: "(1, 2)" }, { name: p6, shows: "3.1" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p2, shows: "2" }, { name: p3, shows: "(3, 4)" }, { name: p6, shows: "2" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p2, shows: "3.1" }, { name: p3, shows: "(1, 2)" }, { name: p6, shows: "3.1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p2, shows: "3.1" }, { name: p3, shows: "(1, 2)" }, { name: p6, shows: "3.1" }] } }
```

```yaml case
name: a named text from a conditional shows the same after a reload, whichever case is shown, and its name gives what it shows
principle: SAVING-2.1
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><text>yes</text></case><else><text>no</text></else></conditionalContent>
    <p name="p1"><text name="t" extend="$cc"/>|$t</p>
expect: { showsOf: [{ name: p1, shows: "no|no" }] }
steps:
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "no|no" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p1, shows: "yes|yes" }] } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "yes|yes" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p1, shows: "no|no" }] } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "no|no" }] } }
```

```yaml case
name: a point from the value property of a math input has its coordinates, or is missing, with an info, while the value is no tuple
principle: REFERENCES-1.1
doenetML: |
    <mathInput name="mi" prefill="(1,2)" fixed/><mathInput name="mx" prefill="x" fixed/>
    <p name="p"><point name="A" extend="$mi.value"/>|$A.x</p><p name="q"><point extend="$mx.value"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2)|1" }, { name: q, shows: "＿" }], diagnostics: [{ level: info, marks: '<point extend="$mx.value"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: a point from a choice input whose choices are all tuples follows the choice made, through a reload
principle: REFERENCES-1.1
doenetML: |
    <choiceInput name="ci" preselectChoice="1"><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput>
    <graph><point extend="$ci" name="Q"/></graph><p name="p">$Q</p>
expect: { showsOf: [{ name: p, shows: "(1, 2)" }] }
steps:
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: p, shows: "(3, 4)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(3, 4)" }] } }
```

```yaml case
name: a point from a choice input stays missing, with an info, while each choice made is no tuple, though another is one, through a reload
principle: REFERENCES-1.1
doenetML: |
    <choiceInput name="ci" preselectChoice="1"><choice><math>x</math></choice><choice><math>(1,2)</math></choice><choice><math>y</math></choice></choiceInput>
    <p name="p"><point extend="$ci"/></p><p name="q">$ci</p>
expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "x" }], diagnostics: &d9 [{ level: info, marks: '<point extend="$ci"/>' }] }
steps:
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "y" }], diagnostics: *d9 } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "y" }], diagnostics: *d9 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (choose): p shows'
            - 'after step 2 (reload): p shows'
```

```yaml case
name: a boolean from a choice input of texts, or from its list of chosen values, is an error at load, whichever is chosen
principle: VALUES-1.4
doenetML: |
    <choiceInput name="ci" preselectChoice="1"><choice>true</choice><choice>maybe</choice><choice>false</choice></choiceInput>
    <p name="p1">[<boolean extend="$ci.selectedValues"/>|<boolean extend="$ci"/>]</p><p name="q">$ci</p>
expect: { showsOf: [{ name: p1, shows: "[⟦⟧|⟦⟧]" }, { name: q, shows: "true" }], diagnostics: &d13 [{ level: error, marks: '<boolean extend="$ci.selectedValues"/>' }, { level: error, marks: '<boolean extend="$ci"/>' }] }
steps:
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: p1, shows: "[⟦⟧|⟦⟧]" }, { name: q, shows: "false" }], diagnostics: *d13 } }
```

```yaml case
name: a point from a choice input with a text among its choices is an error at load, with nothing chosen and with a tuple chosen
principle: DIAGNOSTICS-1.1
doenetML: |
    <choiceInput name="ci"><choice>hi</choice><choice><math>(3,4)</math></choice></choiceInput>
    <p name="p">[<point extend="$ci"/>]</p><p name="q">$ci.selectedIndex</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "＿" }], diagnostics: &d14 [{ level: error, marks: '<point extend="$ci"/>' }] }
steps:
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "2" }], diagnostics: *d14 } }
```

```yaml case
name: a point from a choice input is missing, with an info, while the input has no choices yet and once it has some and none is chosen, through a reload
principle: REFERENCES-1.1
doenetML: |
    <number name="n">0</number><updateValue name="u" target="$n" newValue="2"/>
    <choiceInput name="ci"><repeatForSequence length="$n" valueName="v"><choice><math>($v,1)</math></choice></repeatForSequence></choiceInput>
    <p name="p"><point extend="$ci"/></p><p name="q">$ci.numChoices</p>
expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "0" }], diagnostics: &d15 [{ level: info, marks: '<point extend="$ci"/>' }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "2" }], diagnostics: *d15 } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "2" }], diagnostics: *d15 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (click): p shows'
            - 'after step 2 (reload): p shows'
    cells:
        ref: "#3694"
        reason: "a repeat among the choices is refused, and so is the point made from the input"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no info at "<point extend=\"$ci\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<choiceInput name=\"ci\"><repeatForSequence length=\"$n\" valueName=\"v\"><choice><math>($v,1)</math></choice></repeatForSequence></choiceInput>"'
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$ci\"/>"'
            - 'after step 1 (click): p shows'
            - 'after step 1 (click): q shows'
            - 'after step 1 (click): no info at "<point extend=\"$ci\"/>"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<choiceInput name=\"ci\"><repeatForSequence length=\"$n\" valueName=\"v\"><choice><math>($v,1)</math></choice></repeatForSequence></choiceInput>"'
            - 'after step 1 (click): unexpected error doenet-e0065 at "<point extend=\"$ci\"/>"'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): q shows'
            - 'after step 2 (reload): no info at "<point extend=\"$ci\"/>"'
            - 'after step 2 (reload): unexpected error cells-unsupported at "<choiceInput name=\"ci\"><repeatForSequence length=\"$n\" valueName=\"v\"><choice><math>($v,1)</math></choice></repeatForSequence></choiceInput>"'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<point extend=\"$ci\"/>"'
```

```yaml case
name: a point from a choice input whose choices a repeat makes follows the choice made, through a reload
principle: REFERENCES-1.1
doenetML: |
    <choiceInput name="ci" preselectChoice="1"><repeatForSequence length="2" valueName="v"><choice><math>($v,1)</math></choice></repeatForSequence></choiceInput>
    <p name="p"><point extend="$ci"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 1)" }] }
steps:
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: p, shows: "(2, 1)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(2, 1)" }] } }
```

```yaml case
name: a point from the submitted responses of an answer with one response is missing, with an info, before a submission, and one from its current responses is that response
principle: [ANSWERS-1.2, VALUES-1.2]
doenetML: |
    <mathInput name="mi" prefill="(1,2)" fixed/><answer name="a"><award><when>$mi=(1,2)</when></award></answer>
    <p name="p"><point extend="$a.submittedResponses"/></p><p name="q"><point extend="$a.currentResponses"/></p>
expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "(1, 2)" }], diagnostics: [{ level: info, marks: '<point extend="$a.submittedResponses"/>' }] }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing point as (0, 0)"
        fails:
            - 'after the load: p shows'
    cells:
        ref: "#4592, #4480"
        reason: "the missing point is shown as (＿, ＿), and there is no info"
        fails:
            - 'after the load: no info at "<point extend=\"$a.submittedResponses\"/>"'
```

```yaml case
name: a point from the categories of a tally of numbers, or of one with none, is an error at load, through a reload
principle: [TYPES-2.1, LISTS-1.3]
doenetML: |
    <setup><tally name="t" type="number">1 2 2</tally><tally name="e"></tally></setup>
    <p name="p">[<point extend="$t.categories"/>]</p><p name="q">[<point extend="$e.categories"/>]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[⟦⟧]" }], diagnostics: &d16 [{ level: error, marks: '<point extend="$t.categories"/>' }, { level: error, marks: '<point extend="$e.categories"/>' }] }
steps:
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[⟦⟧]" }], diagnostics: *d16 } }
```

```yaml case
name: a number from a text input stays missing, with an info, while each text typed is no number, through a reload
principle: REFERENCES-1.1
doenetML: |
    <textInput name="ti" prefill="maybe"/><p name="p"><number extend="$ti"/></p><p name="q">$ti</p>
expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "maybe" }], diagnostics: &d17 [{ level: info, marks: '<number extend="$ti"/>' }] }
steps:
    - { do: typeText, name: ti, value: "perhaps", expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "perhaps" }], diagnostics: *d17 } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "perhaps" }], diagnostics: *d17 } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing number as NaN"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeText): p shows'
            - 'after step 2 (reload): p shows'
```

```yaml case
name: a point from a conditional whose case holds another conditional of tuples follows both, through a reload
principle: CHOICES-1.8
doenetML: |
    <booleanInput name="b1" prefill="true"/><booleanInput name="b2" prefill="true"/>
    <conditionalContent name="cc"><case condition="$b1"><conditionalContent><case condition="$b2"><math>(1,2)</math></case><else><math>(9,9)</math></else></conditionalContent></case><else><math>(3,4)</math></else></conditionalContent>
    <p name="p"><point extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2)" }] }
steps:
    - { do: setBoolean, name: b2, value: false, expect: { showsOf: [{ name: p, shows: "(9, 9)" }] } }
    - { do: setBoolean, name: b1, value: false, expect: { showsOf: [{ name: p, shows: "(3, 4)" }] } }
    - { do: setBoolean, name: b1, value: true, expect: { showsOf: [{ name: p, shows: "(9, 9)" }] } }
    - { do: setBoolean, name: b2, value: true, expect: { showsOf: [{ name: p, shows: "(1, 2)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(1, 2)" }] } }
```

```yaml case
name: a text made from a variantControl is an error at the text
doenetML: <variantControl name="vc" numVariants="3"/><p>a <text extend="$vc"/> b</p>
expect: { shows: "a ⟦⟧ b", diagnostics: [{ level: error, marks: '<text extend="$vc"/>', quotes: ["$vc", "<text>", "<variantControl>"] }] }
```

```yaml case
name: a point or a vector from a conditional of references, from a group of it, or from a group holding a point made from it, follows the math the case names, and a drag writes that math, through a reload
principle: [REFERENCES-1.4, LISTS-2.4]
# a button writes the tuple, so the math never holds what is no tuple (#3949)
doenetML: |
    <booleanInput name="b1" prefill="true"/><math name="m0">(1,2)</math><math name="m">$m0</math><math name="m2">(5,6)</math><updateValue name="u" target="$m0" newValue="(7,8)"/>
    <conditionalContent name="cc"><case condition="$b1">$m</case><else>$m2</else></conditionalContent><group name="g">$cc</group><group name="h"><point extend="$cc"/></group>
    <graph><point extend="$cc" name="A"/><point extend="$g" name="C"/><vector extend="$h" name="D"/></graph>
    <p name="p">$A|$C|$D.displacement|$m0</p>
expect: { showsOf: [{ name: p, shows: "(1, 2)|(1, 2)|(1, 2)|(1, 2)" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "(7, 8)|(7, 8)|(7, 8)|(7, 8)" }] } }
    - { do: setBoolean, name: b1, value: false, expect: { showsOf: [{ name: p, shows: "(5, 6)|(5, 6)|(5, 6)|(7, 8)" }] } }
    - { do: setBoolean, name: b1, value: true, expect: { showsOf: [{ name: p, shows: "(7, 8)|(7, 8)|(7, 8)|(7, 8)" }] } }
    - { do: drag, name: C, to: [-3, 4], expect: { showsOf: [{ name: p, shows: "(-3, 4)|(-3, 4)|(-3, 4)|(-3, 4)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(-3, 4)|(-3, 4)|(-3, 4)|(-3, 4)" }] } }
expectedFailures:
    cells:
        ref: "#4896"
        reason: "a point from a conditional whose cases hold references is refused, and so is all that is made from it, so nothing can be dragged"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$g\" name=\"C\"/>"'
            - 'after step 1 (click): p shows'
            - 'after step 1 (click): unexpected error doenet-e0065 at "<point extend=\"$g\" name=\"C\"/>"'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<point extend=\"$g\" name=\"C\"/>"'
            - 'after step 3 (setBoolean): p shows'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<point extend=\"$g\" name=\"C\"/>"'
            - 'after step 4 (drag): Error: no drag for a <_error>'
```

```yaml case
name: a point from a math and one from its value property follow the tuples written to it, and a drag writes the math, through a reload
principle: REFERENCES-1.4
# a button writes the tuple, so the math never holds what is no tuple (#3949)
doenetML: |
    <math name="m">(1,2)</math><updateValue name="u" target="$m" newValue="(3,4)"/><graph><point extend="$m" name="Q"/></graph>
    <p name="p"><point extend="$m.value"/>|$m|$Q</p>
expect: { showsOf: [{ name: p, shows: "(1, 2)|(1, 2)|(1, 2)" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "(3, 4)|(3, 4)|(3, 4)" }] } }
    - { do: drag, name: Q, to: [-1, 5], expect: { showsOf: [{ name: p, shows: "(-1, 5)|(-1, 5)|(-1, 5)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(-1, 5)|(-1, 5)|(-1, 5)" }] } }
```

```yaml case
name: a point from a group or a conditional holding a math follows the tuples written to the math and the case shown, and a drag writes the math the case holds, through a reload
principle: REFERENCES-1.4
# a button writes the tuples, so the math never holds what is no tuple (#3949)
doenetML: |
    <booleanInput name="b"/><math name="m">(1,2)</math><updateValue name="u" target="$m" newValue="(3,4)"/><group name="g"><math>$m</math></group>
    <conditionalContent name="cc"><case condition="$b"><math>(5,6)</math></case><else><math>$m</math></else></conditionalContent>
    <graph><point name="Q" extend="$cc"/></graph>
    <p name="p1"><point extend="$g"/></p><p name="p3">$Q</p><p name="p5" extend="$p1"/><p name="p6">$m|$cc</p>
expect: { showsOf: [{ name: p1, shows: "(1, 2)" }, { name: p3, shows: "(1, 2)" }, { name: p5, shows: "(1, 2)" }, { name: p6, shows: "(1, 2)|(1, 2)" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p1, shows: "(3, 4)" }, { name: p3, shows: "(3, 4)" }, { name: p5, shows: "(3, 4)" }, { name: p6, shows: "(3, 4)|(3, 4)" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p1, shows: "(3, 4)" }, { name: p3, shows: "(5, 6)" }, { name: p5, shows: "(3, 4)" }, { name: p6, shows: "(3, 4)|(5, 6)" }] } }
    - { do: drag, name: Q, to: [7, 8], expect: { showsOf: [{ name: p1, shows: "(3, 4)" }, { name: p3, shows: "(7, 8)" }, { name: p5, shows: "(3, 4)" }, { name: p6, shows: "(3, 4)|(7, 8)" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p1, shows: "(3, 4)" }, { name: p3, shows: "(3, 4)" }, { name: p5, shows: "(3, 4)" }, { name: p6, shows: "(3, 4)|(3, 4)" }] } }
    - { do: drag, name: Q, to: [9, 1], expect: { showsOf: [{ name: p1, shows: "(9, 1)" }, { name: p3, shows: "(9, 1)" }, { name: p5, shows: "(9, 1)" }, { name: p6, shows: "(9, 1)|(9, 1)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p1, shows: "(9, 1)" }, { name: p3, shows: "(9, 1)" }, { name: p5, shows: "(9, 1)" }, { name: p6, shows: "(9, 1)|(9, 1)" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p1, shows: "(9, 1)" }, { name: p3, shows: "(7, 8)" }, { name: p5, shows: "(9, 1)" }, { name: p6, shows: "(9, 1)|(7, 8)" }] } }
```

```yaml case
name: a point from a conditional whose case holds a math's value follows the tuples written to the math, through a reload
principle: REFERENCES-1.1
# a button writes the tuples, so the math never holds what is no tuple (#3949)
doenetML: |
    <math name="m">(1,2)</math><updateValue name="u" target="$m" newValue="(3,4)"/>
    <setup><conditionalContent name="cc"><case condition="true">$m.value</case></conditionalContent></setup><p name="p"><point extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2)" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "(3, 4)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(3, 4)" }] } }
expectedFailures:
    cells:
        ref: "#4896"
        reason: "a point from a conditional whose case holds a reference is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$cc\"/>"'
            - 'after step 1 (click): p shows'
            - 'after step 1 (click): unexpected error doenet-e0065 at "<point extend=\"$cc\"/>"'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<point extend=\"$cc\"/>"'
```

```yaml case
name: a point from a group holding a point made from a math, a reference to the group and an extend of a paragraph holding such a point follow the tuples written to the math, through a reload
principle: REFERENCES-1.1
# a button writes the tuples, so the math never holds what is no tuple (#3949)
doenetML: |
    <math name="m">(1,2)</math><updateValue name="u" target="$m" newValue="(3,4)"/><group name="h"><point extend="$m"/></group>
    <p name="q"><point extend="$h"/>|$h</p><p name="r"><point extend="$m"/></p><p name="s" extend="$r"/>
expect: { showsOf: [{ name: q, shows: "(1, 2)|(1, 2)" }, { name: r, shows: "(1, 2)" }, { name: s, shows: "(1, 2)" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: q, shows: "(3, 4)|(3, 4)" }, { name: r, shows: "(3, 4)" }, { name: s, shows: "(3, 4)" }] } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "(3, 4)|(3, 4)" }, { name: r, shows: "(3, 4)" }, { name: s, shows: "(3, 4)" }] } }
```

```yaml case
name: a math from a group holding an entry of a list by index follows the entry the index names
principle: [LISTS-2.4, REFERENCES-1.1]
# a button writes the index, so it never names what is no entry (#3949)
doenetML: |
    <setup><number name="n">1</number><list name="l" type="math">7 8</list><group name="g">$l[$n]</group></setup><updateValue name="u" target="$n" newValue="2"/>
    <p name="p"><math extend="$g"/></p>
expect: { showsOf: [{ name: p, shows: "7" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "8" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "8" }] } }
```

```yaml case
name: the degrees of an angle from a math follow a measure written through its radians, exact for a multiple of π
# buttons write the measures, so the math never holds what is no measure (#3949)
doenetML: |
    <math name="m">pi/2</math> <angle name="a" extend="$m"/>
    <updateValue name="u" target="$a.radians" newValue="pi/3"/> <updateValue name="v" target="$a.radians" newValue="1"/>
    <p name="p"><number displayDigits="16">$a.degrees</number> $m</p>
expect: { showsOf: [{ name: p, shows: "90 \\frac{\\pi}{2}" }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "60 \\frac{\\pi}{3}" }] } }
    - { do: click, name: v, expect: { showsOf: [{ name: p, shows: "57.29577951308232 1" }] } }
```

```yaml case
name: a repeat, a select, a collect, a sort or a conditional made from a property, or from an entry of one or of a list, is an error that names both
principle: COPIES-2.4
doenetML: |
    <setup><number name="n">3</number><point name="P">(1,2)</point><list name="l" type="number">1 2</list></setup>
    <p name="p"><repeat extend="$P.xs"/>|<repeat copy="$P.xs"/>|<select extend="$n.value"/>|<collect extend="$P.xs"/>|<sort extend="$P.xs"/>|<conditionalContent extend="$P.coords"/>|<repeat extend="$l[2]"/>|<select copy="$P.xs[1]"/>|after</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }]
    diagnostics:
        - { level: error, marks: '<repeat extend="$P.xs"/>', quotes: [<repeat>, "$P.xs"], code: doenet-e0071 }
        - { level: error, marks: '<repeat copy="$P.xs"/>', quotes: [<repeat>, "$P.xs"], code: doenet-e0071 }
        - { level: error, marks: '<select extend="$n.value"/>', quotes: [<select>, "$n.value"], code: doenet-e0071 }
        - { level: error, marks: '<collect extend="$P.xs"/>', quotes: [<collect>, "$P.xs"], code: doenet-e0071 }
        - { level: error, marks: '<sort extend="$P.xs"/>', quotes: [<sort>, "$P.xs"], code: doenet-e0071 }
        - { level: error, marks: '<conditionalContent extend="$P.coords"/>', quotes: [<conditionalContent>, "$P.coords"], code: doenet-e0071 }
        - { level: error, marks: '<repeat extend="$l[2]"/>', quotes: [<repeat>, "$l[2]"], code: doenet-e0071 }
        - { level: error, marks: '<select copy="$P.xs[1]"/>', quotes: [<select>, "$P.xs[1]"], code: doenet-e0071 }
```

```yaml case
name: a polygon made from a rectangle, a triangle or a regular polygon has its vertices, and a whole drag moves its source
doenetML: |
    <graph>
      <rectangle name="r" vertices="(0,0) (2,3)"/>
      <polygon name="pr" extend="$r"/>
      <triangle name="t" vertices="(5,0) (9,0) (5,3)"/>
      <polygon name="pt" extend="$t"/>
      <regularPolygon name="rp" numVertices="4" center="(0,7)" circumRadius="1"/>
      <polygon name="pp" extend="$rp"/>
    </graph>
expect:
    renders:
        pr: { vertices: [[0, 0], [2, 0], [2, 3], [0, 3]] }
        pt: { vertices: [[5, 0], [9, 0], [5, 3]] }
        pp: { vertices: [[1, 7], [0, 8], [-1, 7], [0, 6]] }
steps:
    - do: drag
      name: pr
      to: [[1, 1], [3, 1], [3, 4], [1, 4]]
      expect:
          renders:
              r: { vertices: [[1, 1], [3, 1], [3, 4], [1, 4]] }
              pr: { vertices: [[1, 1], [3, 1], [3, 4], [1, 4]] }
    - do: drag
      name: pp
      to: [[2, 6], [1, 7], [0, 6], [1, 5]]
      expect:
          renders:
              rp: { vertices: [[2, 6], [1, 7], [0, 6], [1, 5]] }
    - do: reload
      expect:
          renders:
              r: { vertices: [[1, 1], [3, 1], [3, 4], [1, 4]] }
              pp: { vertices: [[2, 6], [1, 7], [0, 6], [1, 5]] }
expectedFailures:
    js:
        ref: "#5108"
        reason: "a polygon made from a rectangle, a triangle or a regular polygon has no vertices, with a warning about its children"
        fails:
            - "after the load: renders"
            - 'after the load: unexpected warning doenet-w0107 at "<polygon name=\"pr\" extend=\"$r\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<polygon name=\"pt\" extend=\"$t\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<polygon name=\"pp\" extend=\"$rp\"/>"'
            - "after step 1 (drag): renders"
            - 'after step 1 (drag): unexpected warning doenet-w0107 at "<polygon name=\"pr\" extend=\"$r\"/>"'
            - 'after step 1 (drag): unexpected warning doenet-w0107 at "<polygon name=\"pt\" extend=\"$t\"/>"'
            - 'after step 1 (drag): unexpected warning doenet-w0107 at "<polygon name=\"pp\" extend=\"$rp\"/>"'
            - "after step 2 (drag): renders"
            - 'after step 2 (drag): unexpected warning doenet-w0107 at "<polygon name=\"pr\" extend=\"$r\"/>"'
            - 'after step 2 (drag): unexpected warning doenet-w0107 at "<polygon name=\"pt\" extend=\"$t\"/>"'
            - 'after step 2 (drag): unexpected warning doenet-w0107 at "<polygon name=\"pp\" extend=\"$rp\"/>"'
            - "after step 3 (reload): renders"
            - 'after step 3 (reload): unexpected warning doenet-w0107 at "<polygon name=\"pr\" extend=\"$r\"/>"'
            - 'after step 3 (reload): unexpected warning doenet-w0107 at "<polygon name=\"pt\" extend=\"$t\"/>"'
            - 'after step 3 (reload): unexpected warning doenet-w0107 at "<polygon name=\"pp\" extend=\"$rp\"/>"'
```

```yaml case
name: a vertex of a polygon made from a triangle drags the triangle's vertex
doenetML: |
    <graph>
      <triangle name="t" vertices="(0,0) (4,0) (0,3)"/>
      <polygon name="pt" extend="$t"/>
    </graph>
expect:
    renders:
        pt: { vertices: [[0, 0], [4, 0], [0, 3]] }
steps:
    - do: drag
      name: pt
      part: 2
      to: [5, 1]
      expect:
          renders:
              t: { vertices: [[0, 0], [5, 1], [0, 3]] }
              pt: { vertices: [[0, 0], [5, 1], [0, 3]] }
expectedFailures:
    js:
        ref: "#5108"
        reason: "a polygon made from a rectangle, a triangle or a regular polygon has no vertices, with a warning about its children"
        fails:
            - "after the load: renders"
            - 'after the load: unexpected warning doenet-w0107 at "<polygon name=\"pt\" extend=\"$t\"/>"'
            - "after step 1 (drag): renders"
            - 'after step 1 (drag): unexpected warning doenet-w0107 at "<polygon name=\"pt\" extend=\"$t\"/>"'
```

```yaml case
name: a rectangle, a triangle or a regular polygon made from a polygon is an error at the tag
doenetML: |
    <graph name="g">
      <polygon name="p" vertices="(0,0) (2,0) (2,3) (0,3)"/>
      <rectangle extend="$p"/>
      <triangle extend="$p"/>
      <regularPolygon extend="$p"/>
    </graph>
    <graph><rectangle name="r"/><triangle extend="$r"/></graph>
expect:
    shows: "[graph: polygon]⟦⟧⟦⟧⟦⟧ [graph: rectangle]⟦⟧"
    diagnostics:
        - { level: error, marks: '<rectangle extend="$p"/>' }
        - { level: error, marks: '<triangle extend="$p"/>' }
        - { level: error, marks: '<regularPolygon extend="$p"/>' }
        - { level: error, marks: '<triangle extend="$r"/>' }
```

```yaml case
name: a polyline made from a polygon is an error at the tag
doenetML: |
    <graph name="g"><polygon name="pg" vertices="(1,2) (3,4) (5,1)"/></graph>
    <graph name="h"><polyline extend="$pg"/><point>(1,2)</point></graph>
expect:
    showsOf: [{ name: h, shows: "[graph: point]⟦⟧" }]
    diagnostics: [{ level: error, marks: '<polyline extend="$pg"/>', quotes: ["$pg"] }]
expectedFailures:
    js:
        ref: "#5004"
        reason: "the polyline is made, with a warning about its children"
        fails:
            - 'after the load: h shows'
            - 'after the load: no error at "<polyline extend=\"$pg\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<polyline extend=\"$pg\"/>"'
```

```yaml case
name: a module made from a repeat or a sequence, with an attribute of what it is made from, is one error at the module
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><repeat name="x" for="1 2" valueName="w"><text>$w</text></repeat><sequence name="q" to="3"/></setup>
    <p>[<module extend="$x" for="3"/>] [<module extend="$q" to="5"/>] c</p>
expect:
    shows: "[⟦⟧] [⟦⟧] c"
    diagnostics:
        - { level: error, marks: '<module extend="$x" for="3"/>' }
        - { level: error, marks: '<module extend="$q" to="5"/>' }
```

```yaml case
name: a line in a text's content is its equation as text, and follows the line; a circle there is an error, with a blank
principle: VALUES-1.4
doenetML: |
    <graph><line name="l" through="(0,0) (1,1)"/><circle name="c"/></graph><p name="p"><text>$l</text>|<text name="t">the line $l</text>|$t.text|<text>$c</text></p>
expect:
    showsOf: [{ name: p, shows: "0 = -x + y|the line 0 = -x + y|the line 0 = -x + y|＿ ⟦⟧" }]
    diagnostics: [{ level: error, marks: $c }]
expectedFailures:
    js:
        ref: "#3311, #5187"
        reason: "a warning, with no error box; the line is a blank with a warning, and the circle is nothing, with the warning at the text"
        fails:
            - 'after the load: p shows'
            - 'no error at "$c"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected warning doenet-w0107 at "<text>$c</text>"'
    cells:
        ref: "#3311, #5187"
        reason: "a warning, with no error box; the line is a blank with a warning"
        fails:
            - 'after the load: p shows'
            - 'no error at "$c"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected warning doenet-w0203 at "$c"'
```

```yaml case
name: a text from a conditional that shows a point in one case and a text in the other is an error at load, whichever is shown, through a reload
principle: DIAGNOSTICS-1.1
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><text>no</text></else></conditionalContent>
    <p name="p">[<text extend="$cc"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: '<text extend="$cc"/>' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }] } }
```

```yaml case
name: an input made from an answer is an error, alone, also with a choice holding an input, and the document runs
doenetML: |
    <answer name="a0" inline><choiceInput><choice credit="1">x</choice><choice>y</choice></choiceInput></answer><answer name="a1"><mathInput/><award>1</award></answer>
    <p name="p"><choiceInput copy="$a0"><choice><mathInput/></choice></choiceInput>|<choiceInput extend="$a0"/>|<choiceInput copy="$a1"/>|<mathInput copy="$a1"/>|<textInput extend="$a1"/></p><p name="after">after</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: after, shows: "after" }]
    diagnostics:
        - { level: error, marks: '<choiceInput copy="$a0"><choice><mathInput/></choice></choiceInput>' }
        - { level: error, marks: '<choiceInput extend="$a0"/>' }
        - { level: error, marks: '<choiceInput copy="$a1"/>' }
        - { level: error, marks: '<mathInput copy="$a1"/>' }
        - { level: error, marks: '<textInput extend="$a1"/>' }
```

```yaml case
name: a selectFromSequence made from a sampler or another kind of selection is an error at it, its source is shown, and the document runs
doenetML: |
    <variantControl uniqueVariants="false"/><p name="p"><selectRandomNumbers name="a" type="discreteUniform" from="4" to="4"/> <selectFromSequence extend="$a"/> <sampleRandomNumbers name="b" type="discreteUniform" from="5" to="5"/> <selectFromSequence extend="$b"/> <samplePrimeNumbers name="c" from="7" to="7"/> <selectFromSequence extend="$c"/> <selectPrimeNumbers name="d" from="7" to="7"/> <selectFromSequence extend="$d"/> e</p>
expect:
    showsOf: [{ name: p, shows: "4 ⟦⟧ 5 ⟦⟧ 7 ⟦⟧ 7 ⟦⟧ e" }]
    diagnostics:
        - { level: error, marks: '<selectFromSequence extend="$a"/>' }
        - { level: error, marks: '<selectFromSequence extend="$b"/>' }
        - { level: error, marks: '<selectFromSequence extend="$c"/>' }
        - { level: error, marks: '<selectFromSequence extend="$d"/>' }
```

## References inside an extend

### REFERENCES-1.8: a reference inside an extend means what it means in the source, or its counterpart in the extend

**Rule.** An extend is the same component again. A reference inside the extended content:
- **to something outside it** means what it means in the source, through any number of chained
  extends and copies;
- **to something inside it** means its counterpart in the extend, as in a copy (COPIES-1.4).

For values the two readings agree, since the counterpart is the same component again. They differ
where identity matters, or where the extend changes its own root: a `<label for>`, a legend label's
`forObject` and an input's `forAnswer` inside the content point to the extend's own input, object
or answer (one pointing outside is dropped, as REFERENCES-1.5 drops a label's `for`); a reference to
the root's own part sees what the extend gives it: an attribute written on it, a replaced title, an
added child.

**Examples.**
| Written | Result |
|---|---|
| `<section name="A"><number name="n">1</number><group name="g"><p name="p">$n</p></group></section><section name="T"><number name="n">2</number><group extend="$A.g" name="ge"/></section>` | shows `1 1 2 1` |
| `<section name="s"><title>Old</title><p>This section: $s.title</p></section><section extend="$s"><title>New</title></section>` | shows `Old This section: Old New This section: New` |
| `<section name="A"><number name="n">1</number><group name="g"><p>n is $n</p></group></section><section name="B"><number name="n">2</number><group name="gB" extend="$A.g"/></section><section name="C"><number name="n">3</number><group name="gC" extend="$B.gB"/></section><section name="D"><number name="n">4</number><group name="gD" copy="$C.gC"/></section><section name="E"><number name="n">6</number><group name="gE" extend="$D.gD"/></section>` | shows `1 n is 1 2 n is 1 3 n is 1 4 n is 1 6 n is 1` |

**Exceptions.** References inside a copy: COPIES-1.4, COPIES-1.6. Where a reference written on an
extend resolves: NAMES-1.5.

**Why.** Extend and copy then follow one rule for references, and differ only in whether they share
state.

**Related.** COPIES-1.4, COPIES-1.6, NAMES-1.5, REFERENCES-1.5, REFERENCES-1.7, INHERITANCE-1.9.

**Status.** Known violations: #3236 (the JavaScript core keeps every reference inside an extend bound
to the source; with #2537, #376, #2063).

**Cases.**

```yaml case
name: a reference to outside the extended content keeps its meaning
doenetML: <section name="A"><number name="n">1</number><group name="g"><p name="p">$n</p></group></section><section name="T"><number name="n">2</number><group extend="$A.g" name="ge"/></section>
expect: { shows: 1 1 2 1 }
```

```yaml case
name: a reference to the root's own part sees the extend's
doenetML: '<section name="s"><title>Old</title><p>This section: $s.title</p></section><section extend="$s"><title>New</title></section>'
expect: { shows: "Old This section: Old New This section: New" }
expectedFailures:
    js:
        ref: "#3236"
        reason: "the extend's $s.title is the source's"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3163"
        reason: "the extend's $s.title is the source's"
        fails:
            - "after the load: shows"
```

```yaml case
name: chains of extends and copies keep what a name meant
doenetML: <section name="A"><number name="n">1</number><group name="g"><p>n is $n</p></group></section><section name="B"><number name="n">2</number><group name="gB" extend="$A.g"/></section><section name="C"><number name="n">3</number><group name="gC" extend="$B.gB"/></section><section name="D"><number name="n">4</number><group name="gD" copy="$C.gC"/></section><section name="E"><number name="n">6</number><group name="gE" extend="$D.gD"/></section>
expect: { shows: 1 n is 1 2 n is 1 3 n is 1 4 n is 1 6 n is 1 }
```

```yaml case
name: an action in an extend of a group whose source is in a setup is the extend's own, and its case hides it
doenetML: |
    <section name="sec"><group extend="$grp" name="grp2"/>
    <setup><group name="grp"><p name="p"><boolean name="show">true</boolean></p><conditionalContent name="cc"><case condition="$show"><updateValue name="uv" target="$show" newValue="not $show"><label>Hide</label></updateValue></case></conditionalContent></group></setup></section>
expect:
    shows: "true Hide"
steps:
    - do: click
      name: grp2.cc.uv
      expect:
          shows: "false"
```

```yaml case
name: a math in a group's setup that extends the group is made from what the group holds, with no cycle
principle: NAMES-1.7
doenetML: <group name="g"><setup><math extend="$g" name="z"/></setup><math>1</math></group><p name="out">$z</p>
expect: { shows: "1 1" }
```

---

## Consistency

### REFERENCES-2.3: an extend shares state, not identity

**Rule.** A bare `$P` stands for P as a click target. A named extend or a copy is a component of its
own: a trigger on `$P` fires only for clicks on P, one on `$Q`, where Q extends P, only for clicks
on Q, and a click on a copy fires neither.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><number name="n">0</number><updateValue target="$n" newValue="$n+1" type="number" triggerWhenObjectsClicked="$P"/>` | shows `[graph] 0`. Click `Q`: the same. Click `P`: `[graph] 1` |
| `<graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><number name="n">0</number><updateValue target="$n" newValue="$n+1" type="number" triggerWhenObjectsClicked="$Q"/>` | shows `[graph] 0`. Click `P`: the same. Click `Q`: `[graph] 1` |

**Related.** REFERENCES-1.2, ACTIONS-1.1, SAVING-2.5.

**Status.** Holds.

**Cases.**

```yaml case
name: a click on an extend doesn't fire a trigger on its source
doenetML: <graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><number name="n">0</number><updateValue target="$n" newValue="$n+1" type="number" triggerWhenObjectsClicked="$P"/>
expect: { shows: "[graph] 0" }
steps:
    - do: click
      name: Q
      expect: { shows: "[graph] 0" }
    - do: click
      name: P
      expect: { shows: "[graph] 1" }
```

```yaml case
name: a text an action names is drawn as one to click, and an extend of it isn't
doenetML: <p><text name="t">a</text> <text name="u" extend="$t"/></p><number name="n">0</number><updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t"/>
expect: { renders: { t: { clickable: true }, u: { clickable: false } } }
```

```yaml case
name: a bare reference to a text an action names is drawn as one to click
doenetML: <setup><text name="t">a</text></setup><p name="p">$t <text name="u" extend="$t"/></p><number name="n">0</number><updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t"/>
expect: { renders: { p: { values: [{ clickable: true }, { clickable: false }] } } }
```

```yaml case
name: a trigger on a named extend fires only for clicks on it
doenetML: <graph><point name="P">(1,2)</point><point name="Q" extend="$P"/></graph><number name="n">0</number><updateValue target="$n" newValue="$n+1" type="number" triggerWhenObjectsClicked="$Q"/>
expect: { shows: "[graph] 0" }
steps:
    - do: click
      name: P
      expect: { shows: "[graph] 0" }
    - do: click
      name: Q
      expect: { shows: "[graph] 1" }
```

```yaml case
name: an extend of a container with a repeat of answers shares their state, its count too, through a reload
doenetML: |
    <div name="d1"><mathInput name="n" prefill="1"/><repeatForSequence valueName="v" length="$n" name="r"><answer name="ans">2$v</answer></repeatForSequence></div>
    <div name="d2" extend="$d1" />
expect: { shows: "[1] [answer] [1] [answer]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: d1.r[1].ans
      value: "2"
      expect: { shows: "[1] [answer] [1] [answer]" }
    - do: submit
      name: d1.r[1].ans
      expect: { references: [{ ref: "$d2.r[1].ans.creditAchieved", value: 1 }] }
    - do: typeMath
      name: d2.n
      value: "2"
      expect: { shows: "[2] [answer], [answer] [2] [answer], [answer]" }
    - do: reload
      expect:
          shows: "[2] [answer], [answer] [2] [answer], [answer]"
          references:
              - { ref: "$d1.r[1].ans.creditAchieved", value: 1 }
              - { ref: "$d2.r[1].ans.creditAchieved", value: 1 }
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
name: an extend of a repeat of answers, and an extend of what holds that extend, share their state, right and wrong, through a reload
doenetML: |
    <div name="d1"><mathInput name="n" prefill="1"/><repeatForSequence valueName="v" length="$n" name="r"><answer name="ans">2$v</answer></repeatForSequence></div>
    <div name="d2"><repeatForSequence extend="$d1.r" name="r"/></div>
    <div name="d3" extend="$d2"/>
expect: { shows: "[1] [answer] [answer] [answer]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: "d2.r[1].ans", value: "3", expect: {} }
    - do: submit
      name: d2.r[1].ans
      expect:
          references:
              - { ref: "$d1.r[1].ans.creditAchieved", value: 0 }
              - { ref: "$d3.r[1].ans.creditAchieved", value: 0 }
              - { ref: "$d1.r[1].ans.submittedResponse", value: 3 }
    - { do: typeMath, name: "d2.r[1].ans", value: "2", expect: {} }
    - do: submit
      name: d2.r[1].ans
      expect:
          references:
              - { ref: "$d1.r[1].ans.creditAchieved", value: 1 }
              - { ref: "$d3.r[1].ans.creditAchieved", value: 1 }
    - { do: typeMath, name: d1.n, value: "2", expect: { shows: "[2] [answer], [answer] [answer], [answer] [answer], [answer]" } }
    - { do: typeMath, name: "d3.r[2].ans", value: "4", expect: {} }
    - do: submit
      name: d3.r[2].ans
      expect:
          references:
              - { ref: "$d1.r[2].ans.creditAchieved", value: 1 }
              - { ref: "$d2.r[2].ans.creditAchieved", value: 1 }
    - do: reload
      expect:
          shows: "[2] [answer], [answer] [answer], [answer] [answer], [answer]"
          references:
              - { ref: "$d1.r[1].ans.creditAchieved", value: 1 }
              - { ref: "$d2.r[2].ans.creditAchieved", value: 1 }
              - { ref: "$d3.r[1].ans.creditAchieved", value: 1 }
              - { ref: "$d3.r[2].ans.submittedResponse", value: 4 }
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

### REFERENCES-2.4: an extend follows the source's definition; an extend of a property takes its value

**Rule.** An extend reads the source's content again with its own attributes: those that control
how the content is read (`simplify`, `splitSymbols`, …) apply to the extend's reading of the same
content. An extend of a property is the property's value.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" simplify>x+x</math><p><math extend="$m" simplify="none"/> <math extend="$m.value" simplify="none"/></p>` | shows `2x x + x 2x` |
| `<math name="m" splitSymbols="false" functionSymbols="h">xy + h(x)</math><p><math extend="$m"/> <math extend="$m" splitSymbols="true"/> <math extend="$m" functionSymbols="g"/> <math extend="$m.value"/></p>` | shows `xy + h(x) xy + h(x) x y + h(x) xy + h x xy + h(x)`: `xy` one symbol where `splitSymbols` is false |

**Why.** An extend means "the same definition, my attributes"; a property means "that value".

**Related.** REFERENCES-1.5, PROPERTIES-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: an extend reads the source's content with its own simplify; a property's extend is its value
doenetML: <math name="m" simplify>x+x</math><p><math extend="$m" simplify="none"/> <math extend="$m.value" simplify="none"/></p>
expect: { shows: 2x x + x 2x }
```

```yaml case
name: an extend of a math reads its content again with its own splitSymbols and functionSymbols; a property doesn't
doenetML: |
    <math name="m" splitSymbols="false" functionSymbols="h">xy + h(x)</math>
    <p><math extend="$m"/>|<math extend="$m" splitSymbols="true"/>|<math extend="$m" functionSymbols="g"/>|<math extend="$m.value"/></p>
expect: { shows: '\operatorname{xy} + h(x) \operatorname{xy} + h(x)|x y + h(x)|\operatorname{xy} + h x|\operatorname{xy} + h(x)' }
```

```yaml case
name: functionSymbols and splitSymbols written on an extend of a math that writes neither
doenetML: <setup><math name="m">f(x)+h(x)</math><math name="w">xyz</math></setup><p><math extend="$m" functionSymbols="h"/>|<math extend="$w" splitSymbols="false"/></p>
expect: { shows: 'f x + h(x)|\operatorname{xyz}' }
```

```yaml case
name: simplify written on an extend of a math's value
principle: REFERENCES-1.5
doenetML: <setup><math name="m">x+x</math></setup><p><math extend="$m.value"/>|<math extend="$m.value" simplify/></p>
expect: { shows: "x + x|2 x" }
```

---

## Tier 3

- **How the JavaScript core builds a reference.** Both forms become a `_copy` and, for a value, a
  `_ref` value reference (`ref_expand.rs` turns bare into extend; `unadornedExtendType` in
  `utils/dast/valueReferences.ts` plans both the same way); a test that asserts which internal kind a
  reference becomes pins this. Linking is shadowing (`StateVariableDefinitionFactory.ts`), and
  writes reach the source through `EssentialValueWriter.ts`. A bare reference reads a value for the
  classes with a `variableForImplicitProp`. Which attributes an extend applies is
  `attributesAnExtendApplies` and `extendChangesContentErrors` in `components/abstract/Copy.js`; the
  type table is `typeChangeRule` in `utils/typeChange.js`, decided at load by
  `utils/dast/typeChangeAtLoad.ts`. An attribute's two spellings are handled twice
  (`replacesOnReference` for copies, hand-written dependency lists for extends).
- **Cost.** A linked extend that follows content made as the document runs keeps watching the
  composite (`typeChangeContent`), though that no longer decides anything; it is about twice as slow
  as before the load-time check.
- **A missing tag** is a component of its type with `valueMissing` true, drawn by the shared `_blank`
  renderer; a group or list whose source is missing is a `_missing`, one blank.
- **One child of each kind** is picked per class today (`utils/label.ts` for a `<label>`, each class
  for its `<title>`); in the cells core it should be one mechanism, each component declaring which
  child groups take one child.
- **The typed list tags** (`<mathList>`, `<numberList>`, …), being phased out, name their type in
  the tag, so they are not `<list type="…">` under `extend`, where `type` is an error. A typed
  list extending a list of another kind takes its source's type, as list.typed-tags states
  (`<mathList extend="$tl"/>` shows the texts, with only the deprecation warning). Their deprecation rewrite to
  `<list>` drops the type for a tag with `extend` (`<mathList extend="$ml">` becomes `<list
  extend="$ml">`). `type` on a `<list>`'s extend is `e0056`, decided at load in
  `listTypesAtLoad.ts`.
- **Incidental behavior that tests pin**: a load-without-crashing check of an internal naming quirk
  in a copy of an extend (`essentialVarName` of a vector's `tail2`), two internal representations of
  expression attributes compared, module attributes named `constructor` or `toString`, and the
  `w0168`/`w0169` exemptions for `_copy`'s own attributes.
- **Diagnostic codes** today: `e0056`–`e0061`, `e0083`, `e0084` (what an extend can't change),
  `e0062`–`e0067`, `e0071` (a tag that can't be made from its source), `e0100` (an input written
  where it isn't shown), `e0090` (`inline` not literal), `i0053` (a value that doesn't convert),
  `i0054` (an index that names nothing now), `i0055` (a composite holding nothing now), `w0194` (a
  second `<math>` in a matrix).

## Coverage gaps

- REFERENCES-1.8's other examples need the cells core: a `<label for>`, a legend label's `forObject`
  and an input's `forAnswer` inside an extended group or graph, and a `<label for>` inside an
  iteration reached by `$r[1]`. The case runner can't yet read which input a label labels.
- Live references at depth three through extends, and modules nested three deep, are not tested.
- [testing-principles.md](testing-principles.md) §4 describes a sweep running every component
  through extend and copy at depths 1–3.
