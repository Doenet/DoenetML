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
| `<list name="l">1 2</list><mathInput name="i" prefill="3"/><p><math extend="$l[$i]"/></p>` | shows `1, 2 [3] ＿`, with an info at the `<math>` (today `i0054`). Type `1` in `i`: `1, 2 [1] 1`, and no info |
| `<list name="l" type="number">1 2</list><mathInput name="i" prefill="3"/><p><number extend="$l[$i]"/></p>` | shows `1, 2 [3] ＿`, with an info at the `<number>` |
| `<repeat name="r" for="1 2" valueName="v"><p>$v</p></repeat><mathInput name="i" prefill="3"/><p extend="$r[$i]">note</p><p>end</p>` | shows `1 2 [3] ＿ end`, with an info at the `<p>`. Type `1` in `i`: `1 2 [1] 1note end` |
| `<repeat name="r" for="1 2"><mathInput name="mi"/></repeat><mathInput name="i" prefill="3"/><p><mathInput extend="$r[$i].mi"/></p>` | shows `[], [] [3] ＿`, with an info at the extend. Type `2` in `i`: `[], [] [2] []` |
| `<mathInput name="mi" prefill="(1,2)"/><graph><point name="P" extend="$mi"/></graph><p>$P.x</p>` | shows `[(1, 2)] [graph] 1`. Type `x` in `mi`: `[x] [graph] ＿`, P not drawn, with an info at the `<point>` (today `i0053`) |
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
name: a tag of an index that names nothing now is missing, with an info, until it names one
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
          diagnostics: []
expectedFailures:
    cells:
        ref: "#3949 (decided 2026-12-21; ADR 0013)"
        reason: "the info at an index from an input is decided at compile and stays; the case expects it to go"
        fails:
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "<math extend=\"$l[$i]\"/>'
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
          diagnostics: []
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing <p> as nothing"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3163"
        reason: "a <p> extend through an index is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<p extend=\"$r[$i]\">note</p>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<p extend=\"$r[$i]\">note</p>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-uncopyable-type at "<p extend=\"$r[$i]\">note</p>"'
```

```yaml case
name: a missing input has no box
doenetML: <repeat name="r" for="1 2"><mathInput name="mi"/></repeat><mathInput name="i" prefill="3"/><p><mathInput extend="$r[$i].mi"/></p>
expect:
    shows: "[], [] [3] ＿"
    diagnostics:
        - { level: info, marks: '<mathInput extend="$r[$i].mi"/>', code: doenet-i0054 }
steps:
    - do: typeMath
      name: i
      value: "2"
      expect:
          shows: "[], [] [2] []"
          diagnostics: []
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows the missing input as a box"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3163"
        reason: "an input extend through an index is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<mathInput extend=\"$r[$i].mi\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput extend=\"$r[$i].mi\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<mathInput extend=\"$r[$i].mi\"/>"'
```

```yaml case
name: a point from a value that isn't a tuple is missing, with an info, and not drawn
doenetML: <mathInput name="mi" prefill="(1,2)"/><graph><point name="P" extend="$mi"/></graph><p>$P.x</p>
expect:
    shows: "[(1, 2)] [graph] 1"
    diagnostics: []
steps:
    - do: typeMath
      name: mi
      value: x
      expect:
          shows: "[x] [graph] ＿"
          diagnostics:
              - { level: info, marks: <point name="P" extend="$mi"/>, code: doenet-i0053 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <point> from a <mathInput> is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<point name=\"P\" extend=\"$mi\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<point name=\"P\" extend=\"$mi\"/>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0065 at "<point name=\"P\" extend=\"$mi\"/>"'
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
          diagnostics: []
expectedFailures:
    cells:
        ref: "#4457"
        reason: "a <math> from a <conditionalContent> is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<math extend=\"$cc\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$cc\"/>"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$cc\"/>"'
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
name: each kind of tag made from what a case holds is missing, with an info, while the case isn't shown, unlike the tag written empty
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><math name="m">1</math><number name="n">2</number><text name="t">a</text><boolean name="B">true</boolean><point name="P">(3,4)</point></case></conditionalContent></setup>
    <p name="e">[<text/>][<number/>][<boolean/>][<point/>]</p>
    <p name="p">$cc.m|$cc.n|$cc.t|$cc.B|$cc.P</p><p name="q"><math extend="$cc.m"/>|<number extend="$cc.n"/>|<text extend="$cc.t"/>|<math extend="$cc.n"/>|<text extend="$cc.n"/>|<number extend="$cc.n.value"/>|<math extend="$cc.P.x"/></p><p name="r"><boolean extend="$cc.B"/></p><p name="s"><point extend="$cc.P"/></p>
expect: { showsOf: [{ name: e, shows: "[][NaN][false][(0, 0)]" }, { name: p, shows: "＿|＿|＿|＿|＿" }, { name: q, shows: "＿|＿|＿|＿|＿|＿|＿" }, { name: r, shows: "false" }, { name: s, shows: "＿" }], diagnostics: [{ level: info, marks: '<math extend="$cc.m"/>' }, { level: info, marks: '<number extend="$cc.n"/>' }, { level: info, marks: '<text extend="$cc.t"/>' }, { level: info, marks: '<math extend="$cc.n"/>' }, { level: info, marks: '<text extend="$cc.n"/>' }, { level: info, marks: '<number extend="$cc.n.value"/>' }, { level: info, marks: '<math extend="$cc.P.x"/>' }, { level: info, marks: '<boolean extend="$cc.B"/>' }, { level: info, marks: '<point extend="$cc.P"/>' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1|2|a|true|(3, 4)" }, { name: q, shows: "1|2|a|2|2|2|3" }, { name: r, shows: "true" }, { name: s, shows: "(3, 4)" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿|＿" }, { name: q, shows: "＿|＿|＿|＿|＿|＿|＿" }], diagnostics: [{ level: info, marks: '<math extend="$cc.m"/>' }, { level: info, marks: '<number extend="$cc.n"/>' }, { level: info, marks: '<text extend="$cc.t"/>' }, { level: info, marks: '<math extend="$cc.n"/>' }, { level: info, marks: '<text extend="$cc.n"/>' }, { level: info, marks: '<number extend="$cc.n.value"/>' }, { level: info, marks: '<math extend="$cc.P.x"/>' }, { level: info, marks: '<boolean extend="$cc.B"/>' }, { level: info, marks: '<point extend="$cc.P"/>' }] } }
expectedFailures:
    js:
        ref: "#3235"
        reason: "the flat document shows a missing number as NaN, a missing text as nothing and a missing point as (0, 0), and a tag made from a name in a case not shown has no info"
        fails:
            - "after the load: q shows"
            - "after the load: s shows"
            - 'after the load: no info at "<math extend=\"$cc.m\"/>"'
            - 'after the load: no info at "<number extend=\"$cc.n\"/>"'
            - 'after the load: no info at "<text extend=\"$cc.t\"/>"'
            - 'after the load: no info at "<math extend=\"$cc.n\"/>"'
            - 'after the load: no info at "<text extend=\"$cc.n\"/>"'
            - 'after the load: no info at "<number extend=\"$cc.n.value\"/>"'
            - 'after the load: no info at "<math extend=\"$cc.P.x\"/>"'
            - 'after the load: no info at "<boolean extend=\"$cc.B\"/>"'
            - 'after the load: no info at "<point extend=\"$cc.P\"/>"'
            - "after step 2 (setBoolean): q shows"
            - 'after step 2 (setBoolean): no info at "<math extend=\"$cc.m\"/>"'
            - 'after step 2 (setBoolean): no info at "<number extend=\"$cc.n\"/>"'
            - 'after step 2 (setBoolean): no info at "<text extend=\"$cc.t\"/>"'
            - 'after step 2 (setBoolean): no info at "<math extend=\"$cc.n\"/>"'
            - 'after step 2 (setBoolean): no info at "<text extend=\"$cc.n\"/>"'
            - 'after step 2 (setBoolean): no info at "<number extend=\"$cc.n.value\"/>"'
            - 'after step 2 (setBoolean): no info at "<math extend=\"$cc.P.x\"/>"'
            - 'after step 2 (setBoolean): no info at "<boolean extend=\"$cc.B\"/>"'
            - 'after step 2 (setBoolean): no info at "<point extend=\"$cc.P\"/>"'
    cells:
        ref: "#3075, #4455, #4592"
        reason: "a tag made from a name in a conditionalContent with no else has no info; a missing boolean is a blank, not false, and a missing point (＿, ＿)"
        fails:
            - "after the load: r shows"
            - "after the load: s shows"
            - 'after the load: no info at "<math extend=\"$cc.m\"/>"'
            - 'after the load: no info at "<number extend=\"$cc.n\"/>"'
            - 'after the load: no info at "<text extend=\"$cc.t\"/>"'
            - 'after the load: no info at "<math extend=\"$cc.n\"/>"'
            - 'after the load: no info at "<text extend=\"$cc.n\"/>"'
            - 'after the load: no info at "<number extend=\"$cc.n.value\"/>"'
            - 'after the load: no info at "<math extend=\"$cc.P.x\"/>"'
            - 'after the load: no info at "<boolean extend=\"$cc.B\"/>"'
            - 'after the load: no info at "<point extend=\"$cc.P\"/>"'
            - 'after step 2 (setBoolean): no info at "<math extend=\"$cc.m\"/>"'
            - 'after step 2 (setBoolean): no info at "<number extend=\"$cc.n\"/>"'
            - 'after step 2 (setBoolean): no info at "<text extend=\"$cc.t\"/>"'
            - 'after step 2 (setBoolean): no info at "<math extend=\"$cc.n\"/>"'
            - 'after step 2 (setBoolean): no info at "<text extend=\"$cc.n\"/>"'
            - 'after step 2 (setBoolean): no info at "<number extend=\"$cc.n.value\"/>"'
            - 'after step 2 (setBoolean): no info at "<math extend=\"$cc.P.x\"/>"'
            - 'after step 2 (setBoolean): no info at "<boolean extend=\"$cc.B\"/>"'
            - 'after step 2 (setBoolean): no info at "<point extend=\"$cc.P\"/>"'
            - "after the load: p shows"
            - "after step 2 (setBoolean): p shows"
```

```yaml case
name: each kind of tag extending or copying what names nothing is one error, at the reference, whatever it adds
principle: DIAGNOSTICS-2.7
doenetML: |
    <p name="p">[<math extend="$nothing">+1</math>][<text extend="$nothing">hi</text>][<mathInput extend="$nothing"/>][<number extend="$nothing"/>][<boolean extend="$nothing"/>][<point extend="$nothing"/>][<group extend="$nothing">hi</group>][<math copy="$nothing"/>]</p>
expect: { diagnostics: [{ level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }, { level: error, marks: $nothing }] }
expectedFailures:
    cells:
        ref: "#3075"
        reason: "the copy has a second error, at the tag"
        fails:
            - 'after the load: unexpected error cells-unsupported at "<math copy=\"$nothing\"/>"'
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
    cells:
        ref: "#4480"
        reason: "a point from a math input is refused"
        fails:
            - 'after the load: no info at "<point name=\"P\" extend=\"$mi\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<point name=\"P\" extend=\"$mi\"/>"'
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
    cells:
        ref: "#3722"
        reason: "with nothing chosen, selectedValue is an empty text, not a blank"
        fails:
            - "after the load: p shows"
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
          diagnostics: []
expectedFailures:
    js:
        ref: "#1499"
        reason: "a bare index past an end that can change has no info"
        fails:
            - 'after the load: no info at "$l[$i]"'
    cells:
        ref: "#3949 (decided 2026-12-21; ADR 0013)"
        reason: "the info at an index from an input is decided at compile and stays; the case expects it to go"
        fails:
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$l[$i]'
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

### REFERENCES-2.1: `$x` and `<T extend="$x"/>` agree on every property

**Rule.** The two forms are built the same way, so they agree on every property and behave the
same in every container: in a `fixed` one, as an operand (`<math>$m+1</math>`), in a `<text>`, and
before and after the source is hidden.

**Examples.**
| Written | Result |
|---|---|
| `<math name="m">x</math><p><math>$m+1</math> <math><math extend="$m"/>+1</math></p>` | shows `x x + 1 x + 1` |
| `<number name="n" displayDigits="2">3.14159</number><p>$n <number extend="$n"/></p>` | shows `3.1 3.1 3.1` |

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
expect: { shows: "[0]" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] 1, 4, 9 1, 4, 9 1, 4, 9" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1 1 1" }
```

```yaml case
name: a reference to a repeat whose iterations name their own parts, and an extend of a paragraph holding the reference, follow its length
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p><repeatForSequence name="r" from="3" length="$n" valueName="v" indexName="j"><math simplify><number extend="$v" name="b"/> + <number extend="$j" name="i"/> + $a + <math name="q">z</math> + $q + $b + $i</math> and <math>x</math></repeatForSequence></p>
    <math name="a">x</math>
    <p name="p2">$r</p>
    <p extend="$p2"/>
expect: { shows: "[1] x + 2 z + 8 and x x x + 2 z + 8 and x x + 2 z + 8 and x" }
steps:
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] x + 2 z + 8 and x, x + 2 z + 12 and x x x + 2 z + 8 and x, x + 2 z + 12 and x x + 2 z + 8 and x, x + 2 z + 12 and x" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] x + 2 z + 8 and x x x + 2 z + 8 and x x + 2 z + 8 and x" } }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "an extend of a paragraph holding a bare reference to the repeat is refused: an error box"
        fails:
            - "shows"
            - 'unexpected error cells-uncopyable-type at "<p extend=\"$p2\"/>"'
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
   content there: a type mismatch (VALUES-1.4), except that a `<group>` of several in the content of a
   `<math>`, a `<number>`, an `<integer>`, a `<text>` or a `<boolean>` is read as its content, and that a wrapper of several as an item of a list, a sort or a shuffle is
   decided by the exception below. So no linked input lands where a
   value is read.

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

**Status.** Open: #3192, #3311 (whether a mismatch decided at load is an error), #4514 (the cells
core: a property of the one component a wrapper holds is unknown). Known violations: #2727 (a
`<label>`, `<title>`, `<shortDescription>`, `<choice>` or `<ref>` shows the linked input for `$g`
where it should read its value; a wrapper of one isn't typed at load as its input's value; a wrapper
of several is read, not a mismatch, in an attribute that takes one value, and also as an item of a
list that is read for its value (`<math>($l)</math>`, `<point xs="$l"/>`; in a `<sum>`, #4190); what
a wrapper holds is counted as the document runs; a wrapper of one input in a `<sort>` is sorted as a
linked input), #3015 (the cells core: a bare reference to a group is an error, and an extend of one
in a math or a number is nothing, in a text or a boolean an error), #3163 (the cells core: a list
holding a group of several, read where a value is read, and a wrapper of one input in a list or a
sort, are an error for another reason, at the tag that reads it).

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
    shows: 1 x ＿
    diagnostics:
        - { level: warning, marks: $l, code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#2727"
        reason: "the group's maths are read: 1 x, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$l"'
    cells:
        ref: "#3163"
        reason: "an error at the <math>, for another reason: `l` has no default prop"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$l"'
            - 'after the load: unexpected error cells-no-default-prop at "<math>($l)</math>"'
```

```yaml case
name: a list holding a group of several, in a point's xs, is a type mismatch
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><p><point xs="$l"/></p>
expect:
    shows: 1 x ＿
    diagnostics:
        - { level: warning, marks: $l, code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#2727"
        reason: "the group's maths are read: (1, x), with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$l"'
    cells:
        ref: "#3163"
        reason: "an error at the <point>, for another reason: a list of no default prop can't give xs"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$l"'
            - 'after the load: unexpected error cells-no-default-prop at "<point xs=\"$l\"/>"'
```

```yaml case
name: a group of several in a number or an integer is read as its content, by a reference, by an extend and written there
principle: PLACEMENT-1.1
doenetML: |
    <setup><group name="n"><number>3</number><number>4</number></group><group name="s"><number>3</number> + <number>4</number></group></setup>
    <p><number>$n</number>|<number>2$s</number>|<number>$n+1</number>|<integer>$n+0.6</integer></p><p><number><group extend="$n"/></number>|<number>2<group extend="$n"/></number>|<integer><group extend="$n"/></integer></p>
    <p><number>2<group><number>3</number><number>4</number></group></number>|<integer><group><number>3</number><number>4</number></group></integer></p>
expect: { shows: "12|10|13|13 12|24|12 24|12" }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "a bare reference to a group is an error, and an extend of one is nothing"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<number>$n</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>2$s</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$n+1</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<integer>$n+0.6</integer>"'
```

```yaml case
name: a group of several in a text or a boolean is read as its content, by a reference, by an extend and written there
principle: PLACEMENT-1.1
doenetML: |
    <setup><group name="n"><number>3</number><number>4</number></group><group name="t"><text>ab</text> <text>cd</text></group><group name="g"><math>x</math><math>y</math></group><group name="b"><boolean>true</boolean> and <boolean>false</boolean></group></setup>
    <p><text>a $t b</text>|<text>$g</text>|<text>a <group extend="$t"/> b</text>|<text>a <group><text>ab</text> <text>cd</text></group> b</text></p>
    <p><boolean>$n = 12</boolean>|<boolean>$g = xy</boolean>|<boolean>$b</boolean>|<boolean>not ($b)</boolean>|<boolean><group extend="$n"/> = 12</boolean>|<boolean><group><number>3</number><number>4</number></group> = 12</boolean></p>
expect: { shows: "a ab cd b|xy|a ab cd b|a ab cd b true|true|false|true|true|true" }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "a bare reference to a group, and a group written there or extended, is an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<text>a $t b</text>'
            - 'after the load: unexpected warning doenet-w0203 at "$g'
            - 'after the load: unexpected error cells-unsupported at "<text>a <group extend=\"$t\"/> b</text>'
            - 'after the load: unexpected error cells-no-default-prop at "<boolean>$n = 12</boolean>'
            - 'after the load: unexpected error cells-no-default-prop at "<boolean>$g = xy</boolean>'
            - 'after the load: unexpected error cells-no-default-prop at "<boolean>$b</boolean>'
            - 'after the load: unexpected error cells-no-default-prop at "<boolean>not ($b)</boolean>'
            - 'after the load: unexpected error cells-unsupported at "<boolean><group extend=\"$n\"/> = 12</boolean>'
            - 'after the load: unexpected error cells-unsupported at "<boolean><group><number>3</number><number>4</number></group>'
            - 'after the load: unexpected error cells-unsupported at "<text>a <group><text>ab</text> <text>cd</text></group> b</text>"'
```

```yaml case
name: a group of several in a one-value attribute is a type mismatch
principle: VALUES-1.4
doenetML: |
    <setup><group name="n"><number>3</number><number>4</number></group><group name="g"><math>x</math><math>y</math></group></setup>
    <graph><point name="P" x="$g" y="1"/></graph><mathInput prefill="$g"/><p name="p">$P|<number displayDigits="$n">1.23456789</number></p>
expect:
    showsOf: [{ name: p, shows: "(＿, 1)|1.23" }]
    diagnostics:
        - { level: warning, marks: $g, code: doenet-w0203 }
        - { level: warning, marks: $g, code: doenet-w0203 }
        - { level: warning, marks: $n, code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#2727"
        reason: "the group is read as its content, with no warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "$g"'
            - 'after the load: no warning at "$n"'
    cells:
        ref: "#3015"
        reason: "a bare reference to a group is an error"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "$g"'
            - 'after the load: no warning at "$n"'
            - 'after the load: unexpected error cells-no-default-prop at "<point name=\"P\" x=\"$g\" y=\"1\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "<mathInput prefill=\"$g\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number displayDigits=\"$n\">1.23456789</number>"'
```

```yaml case
name: a group of one math, or a conditionalContent showing one, is its value in a number and a math, and a group of a line and a math is shown by reference
doenetML: |
    <setup><group name="g"><math>2</math></group><conditionalContent name="cc"><case condition="true"><math>3</math></case></conditionalContent><group name="g2"><point>(1,2)</point><math>1</math></group></setup>
    <p><number>$g</number>|<math>$g+1</math>|<number>$cc</number></p><p>$g2</p>
expect: { shows: "2|2 + 1|3 (1, 2)1" }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "a bare reference to a group or a conditionalContent in a number is an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<number>$g</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$cc</number>"'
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
| `<tally><group><mathInput/> <math>4</math></group></tally>` | shows an error box, then `1`; an error at `<mathInput/>` |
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
shows its error box in the item's place, not `＿` with the box after the list).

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
expectedFailures:
    cells:
        ref: "#3075"
        reason: "the error is at the input now, but the math shows a blank, `＿`, beside its box"
        fails:
            - "after the load: shows"
```

```yaml case
name: an input under a tag that reads its children is an error at any depth
doenetML: <tally><group><mathInput/> <math>4</math></group></tally>
expect:
    shows: ⟦e0100⟧ 1
    diagnostics:
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
expectedFailures:
    cells:
        ref: "#3075"
        reason: "an error at the <tally>"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: unexpected error cells-no-default-prop at "<tally><group><mathInput/>'
```

```yaml case
name: an input written in a math input's content is an error at the input
doenetML: <mathInput name="mi"><mathInput/></mathInput><p>c</p>
expect:
    shows: ⟦e0100⟧ c
    diagnostics:
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
expectedFailures:
    cells:
        ref: "#3075"
        reason: "the error is at the inner input now, but the outer <mathInput> is shown beside its box"
        fails:
            - "after the load: shows"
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
            - 'after the load: unexpected error cells-no-default-prop at "<shuffle><group><mathInput/>'
```

```yaml case
name: an input in a choice of an inline choice input is an error
doenetML: <choiceInput inline><choice><textInput prefill="alpha"/></choice><choice>dog</choice></choiceInput>
expect:
    diagnostics:
        - { level: error, marks: <textInput prefill="alpha"/>, code: doenet-e0100 }
expectedFailures:
    cells:
        ref: "#3075"
        reason: "no error"
        fails:
            - 'after the load: no error at "<textInput prefill=\"alpha\"/>"'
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
expectedFailures:
    cells:
        ref: "#3075"
        reason: "the error is at the copy now, but the math shows a blank, `＿`, beside its box"
        fails:
            - "after the load: shows"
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
        - { name: p5, shows: "[]b1a" }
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
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: p4 shows'
    cells:
        ref: "#4575"
        reason: "the input is shown with no error, or the list is a type mix (e0076 at the list)"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: p4 shows'
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: no error at "<mathInput/>"'
            - 'after the load: no error at "<textInput/>"'
            - 'after the load: no error at "<slider/>"'
            - 'after the load: unexpected error doenet-e0076 at "<list><conditionalContent><case condition=\"true\"><textInput/></case></conditionalContent> <text>a</text></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list><list><slider/></list> <text>a</text></list>"'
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
expectedFailures:
    cells:
        ref: "#2999"
        reason: "variables and the coefficients of the variables have no value"
        fails:
            - "after the load: $g3.l.coeffVar1 is"
            - "after the load: $g3.l.coeffVar2 is"
            - "after the load: $g3.l.variables is"
            - "after step 1 (drag): $g1.l.coeffVar1 is"
            - "after step 1 (drag): $g1.l.coeffVar2 is"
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
REFERENCES-1.9. What a reference takes from where its source sits: INHERITANCE-2.4. `labelIsName`:
INHERITANCE-1.9. On a copy: COPIES-1.9.

**Why.** `name` and `for` say what a component is, not what it shows.

**Related.** REFERENCES-2.5, REFERENCES-1.9, COPIES-1.9, INHERITANCE-1.9, INHERITANCE-2.4.

**Status.** Known violations: #2845 (the JavaScript core: `displayWithCommas` isn't a name yet, so an
extend of a repeat can't write it), #3369 (the cells core: a drag of one end of a vector not
written with both ends keeps the displacement, not the other end), #4649 (the cells core: a `<label for>` in a
`<setup>` labels its input, so it isn't reported).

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
expectedFailures:
    cells:
        ref: "#3369"
        reason: "a drag of one end of a vector not written with both ends keeps the displacement, not the other end"
        fails:
            - 'after step 1 (drag): renders g0.v0: head is'
            - 'after step 1 (drag): renders g0.v3: head is'
            - 'after step 1 (drag): renders g1.v0: head is'
            - 'after step 8 (drag): renders g0.v0: head is'
            - 'after step 8 (drag): renders g0.v3: head is'
            - 'after step 8 (drag): renders g1.v3: head is'
            - 'after step 9 (drag): renders g0.v0: head is'
            - 'after step 9 (drag): renders g0.v3: head is'
            - 'after step 9 (drag): renders g0.v4: head is'
            - 'after step 9 (drag): renders g1.v4: head is'
            - 'after step 10 (drag): renders g0.v0: head is'
            - 'after step 10 (drag): renders g0.v3: head is'
            - 'after step 11 (drag): renders g0.v0: head is'
            - 'after step 11 (drag): renders g0.v3: head is'
            - 'after step 12 (drag): renders g0.v0: head is'
            - 'after step 12 (drag): renders g0.v3: head is'
            - 'after step 12 (drag): renders g0.v5: head is'
            - 'after step 12 (drag): renders g0.v6: tail is'
            - 'after step 12 (drag): renders g1.v5: head is'
            - 'after step 13 (drag): renders g0.v0: head is'
            - 'after step 13 (drag): renders g0.v3: head is'
            - 'after step 14 (drag): renders g0.v0: head is'
            - 'after step 14 (drag): renders g0.v3: head is'
            - 'after step 14 (drag): renders g0.v5: head is'
            - 'after step 14 (drag): renders g0.v6: tail is'
            - 'after step 14 (drag): renders g1.v6: tail is'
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
expectedFailures:
    cells:
        ref: "#4649"
        reason: "the label in the <setup> still labels the input, so it isn't reported"
        fails:
            - 'after the load: no accessibility level 1 at "<mathInput"'
```

```yaml case
name: display settings written on an extend, of a number or of a property and along a chain of extends, win over the ones taken, which follow an input
doenetML: |
    <mathInput name="k" prefill="4"/><setup><number name="n" displayDigits="$k">1.234567</number><point name="P" displayDigits="4">(1.23456,2)</point>
    <math extend="$P.x" name="c"/><math extend="$c" name="e" displayDecimals="1"/></setup>
    <p name="p">$n|<number extend="$n" displayDigits="5"/>|<number extend="$n"/>|<number extend="$n" displayDecimals="1"/></p>
    <p name="q">$c|<math extend="$P.x" displayDigits="5"/>|<math extend="$P.x" displayDecimals="1"/>|<math extend="$c" displayDigits="5"/>|$e|<math extend="$c"/>|<math extend="$e"/></p>
expect: { showsOf: [{ name: p, shows: "1.235|1.2346|1.235|1.2" }, { name: q, shows: "1.235|1.2346|1.2|1.2346|1.2|1.235|1.2" }] }
steps:
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: p, shows: "1.2|1.2346|1.2|1.2" }] } }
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
        ref: "#3204"
        reason: "fixed=\"false\" on the extend of a fixed list reports false"
        fails:
            - 'after the load: v shows'
            - 'after step 1 (setBoolean): v shows'
            - 'after step 2 (typeMath): v shows'
            - 'after step 3 (typeMath): v shows'
    cells:
        ref: "#2982, #4597, #4747, #4748"
        reason: "disabled and styleNumber on a list or a point are unsupported, and a list has no hidden, disabled or styleNumber property; a list made from a point is refused (e0065), and one extending a list through an index an input decides (cells-unsupported)"
        fails:
            - 'after the load: p3 shows'
            - 'after the load: v shows'
            - 'after the load: unexpected error cells-unsupported-attribute at "<list name=\"md\" type=\"math\" disabled styleNumber=\"2\">1 2</list>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<point name=\"P\" hide disabled styleNumber=\"3\">(1,2)</point>"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$P\" name=\"eP\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<list extend=\"$r2[$i].ml\" name=\"f2\"/>"'
            - 'after the load: unexpected error cells-unknown-prop at "$e1.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$e2.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.disabled"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.styleNumber"'
            - 'after the load: unexpected error cells-unknown-prop at "$eP.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$eP.disabled"'
            - 'after the load: unexpected error cells-unknown-prop at "$eP.styleNumber"'
            - 'after the load: unexpected error cells-unknown-prop at "$f.hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$cf.hidden"'
            - 'after step 1 (setBoolean): p3 shows'
            - 'after step 1 (setBoolean): v shows'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<list name=\"md\" type=\"math\" disabled styleNumber=\"2\">1 2</list>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<point name=\"P\" hide disabled styleNumber=\"3\">(1,2)</point>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list extend=\"$P\" name=\"eP\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<list extend=\"$r2[$i].ml\" name=\"f2\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$e1.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$e2.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$e.disabled"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$e.styleNumber"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$eP.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$eP.disabled"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$eP.styleNumber"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$f.hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$cf.hidden"'
            - 'after step 2 (typeMath): p3 shows'
            - 'after step 2 (typeMath): v shows'
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<list name=\"md\" type=\"math\" disabled styleNumber=\"2\">1 2</list>"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<point name=\"P\" hide disabled styleNumber=\"3\">(1,2)</point>"'
            - 'after step 2 (typeMath): unexpected error doenet-e0065 at "<list extend=\"$P\" name=\"eP\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<list extend=\"$r2[$i].ml\" name=\"f2\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$e1.hidden"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$e2.hidden"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$e.disabled"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$e.styleNumber"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$eP.hidden"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$eP.disabled"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$eP.styleNumber"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$f.hidden"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$cf.hidden"'
            - 'after step 3 (typeMath): p3 shows'
            - 'after step 3 (typeMath): v shows'
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<list name=\"md\" type=\"math\" disabled styleNumber=\"2\">1 2</list>"'
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<point name=\"P\" hide disabled styleNumber=\"3\">(1,2)</point>"'
            - 'after step 3 (typeMath): unexpected error doenet-e0065 at "<list extend=\"$P\" name=\"eP\"/>"'
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "<list extend=\"$r2[$i].ml\" name=\"f2\"/>"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$e1.hidden"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$e2.hidden"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$e.disabled"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$e.styleNumber"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$eP.hidden"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$eP.disabled"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$eP.styleNumber"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$f.hidden"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$cf.hidden"'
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
is read as it would be written inside the tag on its own.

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
isn't recognized as its formula).

**Cases.**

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

### REFERENCES-1.7: of a child a tag uses only one of, the last written wins

**Rule.** A component uses only one `<label>`, `<title>` or `<shortDescription>` (a `<table>`'s
and a `<document>`'s `<title>` included), a `<figure>` one `<caption>`, an `<award>` one `<when>`.
When more than one is written, the last is used. A `<matrix>` uses its last `<math>` too, and warns
that the others are unused. Children written inside an `extend` come after the source's
(REFERENCES-1.6), so one written there replaces the source's: the same rule an author meets writing
two directly, not an exception. A `<legend>` takes one `<label>` per item, and is not such a child.

**Examples.**
| Written | Result |
|---|---|
| `<point name="P"><label>A</label><label>B</label>(1,2)</point><p>$P.label</p>` | shows `(1, 2) B` |
| `<graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"><label>B</label></point></graph><p>$P.label $Q.label</p>` | shows `[graph] A B` |
| `<hint name="h"><title>A</title><title>B</title><p>x</p></hint><p>$h.title</p>` | shows `B B`: the closed hint shows its title |
| `<graph name="g"><shortDescription>A</shortDescription><shortDescription>B</shortDescription></graph><p>$g.shortDescription</p>` | shows `[graph] B` |
| `<section name="s"><title>Old</title><p>x</p></section><section name="s2" extend="$s"><title>New</title></section><p>$s.title $s2.title</p>` | shows `Old x New x Old New` |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when><when>$mi = y</when></award></answer><p>$a.creditAchieved</p>` | type `y` in `mi`, submit `a`: `[answer] 1` |
| `<table name="t"><title>A</title><title>B</title><tabular><row><cell>1</cell></row></tabular></table><p>$t.title</p>` | shows `B 1 B` |
| `<table name="t"><title>Old</title><tabular><row><cell>1</cell></row></tabular></table><table name="t2" extend="$t"><title>New</title></table><p>$t.title $t2.title</p>` | shows `Old 1 New 1 Old New` |
| `<figure name="f"><caption>A</caption><caption>B</caption><p>x</p></figure><p>$f.caption</p>` | shows `B x B` |
| `<matrix name="M"><math format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math format="latex">\begin{bmatrix}5 & 6\\7 & 8\end{bmatrix}</math></matrix>` | shows the matrix `[[5, 6], [7, 8]]`, with a warning at the `<matrix>` (today `w0194`) |

**Related.** REFERENCES-1.6, COPIES-1.10, COPIES-1.11.

**Status.** Known violations: #2580 (an `<award>` uses its first `<when>`), #3245 (a `<table>`,
`<figure>` and `<document>` take their first `<title>`/`<caption>`).

**Cases.**

```yaml case
name: of two labels, the last is used
doenetML: <point name="P"><label>A</label><label>B</label>(1,2)</point><p>$P.label</p>
expect: { shows: "(1, 2) B" }
```

```yaml case
name: a label written inside an extend replaces the source's
doenetML: <graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"><label>B</label></point></graph><p>$P.label $Q.label</p>
expect: { shows: "[graph] A B" }
```

```yaml case
name: of two titles, the last is used
doenetML: <hint name="h"><title>A</title><title>B</title><p>x</p></hint><p>$h.title</p>
expect: { shows: B B }
```

```yaml case
name: of two short descriptions, the last is used
doenetML: <graph name="g"><shortDescription>A</shortDescription><shortDescription>B</shortDescription></graph><p>$g.shortDescription</p>
expect: { shows: "[graph] B" }
```

```yaml case
name: a title written inside a section's extend replaces the source's
doenetML: <section name="s"><title>Old</title><p>x</p></section><section name="s2" extend="$s"><title>New</title></section><p>$s.title $s2.title</p>
expect: { shows: Old x New x Old New }
```

```yaml case
name: of two whens in an award, the last is used
doenetML: <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when><when>$mi = y</when></award></answer><p>$a.creditAchieved</p>
expect: {}
steps:
    - do: typeMath
      name: mi
      value: y
      expect: {}
    - do: submit
      name: a
      expect:
          shows: "[answer] 1"
          diagnostics: []
expectedFailures:
    js:
        ref: "#2580"
        reason: "the first <when> is used, with a stray w0203 at each"
        fails:
            - 'after the load: unexpected warning doenet-w0203 at "<when>$mi = x</when>"'
            - 'after the load: unexpected warning doenet-w0203 at "<when>$mi = y</when>"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0203 at "<when>$mi = x</when>"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0203 at "<when>$mi = y</when>"'
            - "after step 2 (submit): shows"
            - 'after step 2 (submit): unexpected warning doenet-w0203 at "<when>$mi = x</when>"'
            - 'after step 2 (submit): unexpected warning doenet-w0203 at "<when>$mi = y</when>"'
```

```yaml case
name: of two titles in a table, the last is used
doenetML: <table name="t"><title>A</title><title>B</title><tabular><row><cell>1</cell></row></tabular></table><p>$t.title</p>
expect:
    shows: B 1 B
    renders:
        t: { heading: "Table 1: B", title: B }
expectedFailures:
    js:
        ref: "#3245"
        reason: "draws A in its heading, then the second title B, before its tabular; `$t.title` is A"
        fails:
            - "after the load: shows"
            - "after the load: renders t: heading is"
            - "after the load: renders t: title is"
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
expect: { shows: B x B }
expectedFailures:
    js:
        ref: "#3245"
        reason: "draws B, but `$f.caption` is A"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3163"
        reason: "no caption is drawn"
        fails:
            - "after the load: shows"
```

```yaml case
name: of two maths in a matrix, the last is used, with a warning
doenetML: <matrix name="M"><math format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math format="latex">\begin{bmatrix}5 & 6\\7 & 8\end{bmatrix}</math></matrix>
expect:
    shows: \begin{bmatrix} 5 & 6 \ 7 & 8 \end{bmatrix}
    diagnostics:
        - level: warning
          code: doenet-w0194
          marks: <matrix name="M"><math format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math format="latex">\begin{bmatrix}5 & 6\\7 & 8\end{bmatrix}</math></matrix>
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
  is made only from a reference that always names the same written tag of its kind (COPIES-2.4).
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
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci"><choice>c</choice></choiceInput>` | shows `[]`, then an error box; an error at the extend (today `e0058`) |
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci" shuffleOrder/>` | shows `[]`, then an error box; an error at the extend (today `e0059`) |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a" weight="2"/>` | shows `[answer]`, then an error box; an error at the extend (today `e0083`) |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a"><award><when>$mi = y</when></award></answer>` | shows `[answer]`, then an error box; an error at the extend (today `e0084`) |
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer extend="$a" showCorrectness="false"/>` | shows `[answer] [answer]` |
| `<conditionalContent><case name="c" condition="true">a</case></conditionalContent><case extend="$c"/>` | shows `a`, then an error box; an error at the extend (today `e0061`) |
| `<list name="ml" type="math"><math>1</math></list><list name="e" extend="$ml" type="math">3</list><p>$e</p>` | shows `1`, an error box, then `＿`; an error at `type="math"` (today `e0056`) |

**Exceptions.** What a copy may change instead: COPIES-1.12. An attribute no tag has: DIAGNOSTICS-2.8.

**Why.** A value has a written form that adds to it (`<math>$m+1</math>`); a container doesn't
(`<section>$s</section>` nests a section), so an extend is the only way to present a linked container
differently. A tag that makes its content would make other content, and then it is not the same
thing again: that is a `copy`.

**Related.** REFERENCES-1.2, REFERENCES-1.6, REFERENCES-1.7, COPIES-1.12, COPIES-2.4, PLACEMENT-1.2,
PLACEMENT-1.3, ANSWERS-2.2, DIAGNOSTICS-2.5.

**Status.** Known violations: #2764 (`list="false"` on an extend), #2686 (an extend of a tag that
makes its content, through a copy or an index into what a case shows), #3075 (the cells core: `type`
on a `<list>`'s extend is no error), #2701 (the JavaScript core: rows written inside a
`<spreadsheet>`'s extend are error `e0057`, and a copy's rows replace its source's), #4132 (the
JavaScript core: an extended solution or collapsible section shares its source's `open`), #4133 (the
cells core: an extended hint or solution shares it), #4517 (the cells core refuses an extend of a
`<matrixInput>`), #4518 (and takes text inside the extend of a slider).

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
expectedFailures:
    cells:
        ref: "#3075"
        reason: "no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "type=\"math\""'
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
expectedFailures:
    cells:
        ref: "#3015"
        reason: "an extend of a repeat of points (what a reader drags) is refused: a rebuild would give them state of their own"
        fails:
            - 'after the load: shows'
            - 'after the load: $rc[2].s[2].P is [null], expected "(7,0)"'
            - 'after the load: $rc[1].s[1].P is [null], expected "(-9,0)"'
            - 'after the load: unexpected error cells-unsupported at "<repeat extend=\"$r\" name=\"rc\"/>"'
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
expect: { shows: "[1] [2] [0]" }
steps:
    - { do: typeMath, name: count, value: "1", expect: { shows: "1 [1] [2] [1] 1 1 1" } }
    - { do: typeMath, name: count, value: "0", expect: { shows: "[1] [2] [0]" } }
    - { do: typeMath, name: count, value: "2", expect: { shows: "1, 4 [1] [2] [2] 1, 4 1, 4 1, 4" } }
    - { do: typeMath, name: to, value: "5", expect: { shows: "1, 25 [1] [5] [2] 1, 25 1, 25 1, 25" } }
    - { do: typeMath, name: count, value: "3", expect: { shows: "1, 9, 25 [1] [5] [3] 1, 9, 25 1, 9, 25 1, 9, 25" } }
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
expect: { shows: "[1] [2] [0]" }
steps:
    - { do: typeMath, name: count, value: "1", expect: { shows: "1 [1] [2] [1] 1 1 1 1 1" } }
    - { do: typeMath, name: count, value: "0", expect: { shows: "[1] [2] [0]" } }
    - { do: typeMath, name: count, value: "2", expect: { shows: "1, 4 [1] [2] [2] 1, 4 1, 4 1, 4 1, 4 1, 4" } }
    - { do: typeMath, name: from, value: "3", expect: {} }
    - { do: typeMath, name: to, value: "5", expect: { shows: "9, 25 [3] [5] [2] 9, 25 9, 25 9, 25 9, 25 9, 25" } }
    - { do: typeMath, name: count, value: "0", expect: { shows: "[3] [5] [0]" } }
    - { do: typeMath, name: count, value: "3", expect: { shows: "9, 16, 25 [3] [5] [3] 9, 16, 25 9, 16, 25 9, 16, 25 9, 16, 25 9, 16, 25" } }
expectedFailures:
    cells:
        ref: "#3015, #3793"
        reason: "an extend of an extend of a paragraph holding the repeat is refused, and the next extend names it (error boxes); to is ignored, so from 3 to 5 in 2 shows 9, 16"
        fails:
            - "shows"
            - 'unexpected error cells-uncopyable-type at "<p extend=\"$p4\" name=\"p5\"/>"'
            - 'unexpected error cells-boxed-referent at "<p extend=\"$p5\"/>"'
```

```yaml case
name: extends of two repeats that read each other follow them from no items
doenetML: |
    <setup><sequence name="s" from="1" to="2" length="$count"/></setup>
    <graph><repeat name="r1" for="$s" valueName="n"><point name="P">(-$n, $n($r2[1].P.x))</point></repeat><repeat name="r2" for="$s" valueName="n"><point name="P">($n, $n($r1[1].P.x))</point></repeat></graph>
    <mathInput name="count" prefill="0"/>
    <graph><repeat name="c1" extend="$r1" /><repeat name="c2" extend="$r2" /></graph>
expect: { shows: "[graph:] [0] [graph:]" }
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
          diagnostics:
              - { level: info, marks: "$r2[1].P.x" }
              - { level: info, marks: "$r1[1].P.x" }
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
          diagnostics:
              - { level: info, marks: "$r2[1].P.x" }
              - { level: info, marks: "$r1[1].P.x" }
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
        ref: "#1499"
        reason: "no info: an index past an end that can change is silent"
        fails:
            - 'no info at "$r2[1].P.x"'
            - 'no info at "$r1[1].P.x"'
    cells:
        ref: "#3949, #3793, #4646"
        reason: "the infos stay once the repeats have items; to is ignored, so from 3 to 5 in 2 gives 3, 4; $g4.r1 names the second repeat's points"
        fails:
            - 'unexpected info doenet-i0054 at "$r2[1].P.x"'
            - 'unexpected info doenet-i0054 at "$r1[1].P.x"'
            - "after step 5 (typeMath): $r1[2].P is"
            - "after step 5 (typeMath): $c1[2].P is"
            - "after step 5 (typeMath): $d2[2].P is"
            - "after step 5 (typeMath): $g4.r1[2].P is"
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
expect: { shows: "[3] 1, 4, 9 1, 4, 9 1, 4, 9 1, 4, 9" }
steps:
    - do: typeMath
      name: to
      value: "4"
      expect: { shows: "[4] 1, 4, 9, 16 1, 4, 9, 16 1, 4, 9, 16 1, 4, 9, 16" }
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
expectedFailures:
    cells:
        ref: "#4518"
        reason: "the extend of the slider and of the hasSameFactoring is no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<slider extend=\"$s\">x</slider>" quoting ["$s"]'
            - 'after the load: no error at "<hasSameFactoring extend=\"$f\">x</hasSameFactoring>" quoting ["$f"]'
```

```yaml case
name: text inside the extend of a code editor or a subset of the reals input is an error
doenetML: <codeEditor name="c"/><codeEditor extend="$c">x</codeEditor><subsetOfRealsInput name="r"/><subsetOfRealsInput extend="$r">x</subsetOfRealsInput>
expect:
    diagnostics:
        - { level: error, marks: <codeEditor extend="$c">x</codeEditor>, quotes: [$c] }
        - { level: error, marks: <subsetOfRealsInput extend="$r">x</subsetOfRealsInput>, quotes: [$r] }
expectedFailures:
    cells:
        ref: "#4518"
        reason: "no error"
        fails:
            - 'after the load: no error at "<codeEditor extend=\"$c\">x</codeEditor>" quoting ["$c"]'
            - 'after the load: no error at "<subsetOfRealsInput extend=\"$r\">x</subsetOfRealsInput>" quoting ["$r"]'
```

```yaml case
name: a label written inside a matrix input's extend is the extend's own
principle: REFERENCES-1.7
doenetML: <matrixInput name="mi"><label>A</label></matrixInput><matrixInput name="m2" extend="$mi"><label>L</label></matrixInput><p name="p">$mi.label $m2.label</p>
expect: { showsOf: [{ name: p, shows: "A L" }] }
expectedFailures:
    cells:
        ref: "#4517"
        reason: "an extend of a matrix input is refused, and it has no label property"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-banned at "<matrixInput name=\"m2\"'
            - 'after the load: unexpected error cells-unknown-prop at "$mi.label"'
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
    <p name="q2">$cc.rr|$cc[2]|<text extend="$cc.rr[2]"/>|<collect componentType="text" from="$cc"/>|<sort><shuffle>$cc.rr</shuffle></sort></p>
expect:
    showsOf: [{ name: q, shows: "a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|i2, i7|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|2|3" }, { name: q2, shows: "b4, b5|b5|b5|b4, b5|b4, b5" }]
steps:
    - { do: typeMath, name: k, value: "1", expect: { showsOf: [{ name: q, shows: "a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|i1, i7|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|2|3" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|i1, i7|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|a1, a2, a3|1|3" }, { name: q2, shows: "a1, a2, a3|a2|a2|a1, a2, a3|a1, a2, a3" }] } }
expectedFailures:
    cells:
        ref: "#3881, #3893, #4584, #4742, #4745"
        reason: "an extend of a conditional or a select, a copy of a section holding a select, and a repeat made through an index, an iteration or a name in a group in one are refused; a name every branch declares is unsupported, an index after the conditional is not indexable, and a collect of it gathers both cases"
        fails:
            - 'after the load: q shows'
            - 'after the load: q2 shows'
            - 'after the load: unexpected error cells-uncopyable-type at "<section name=\"s2\" copy=\"$s1\"/>"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent name=\"cm2\" extend=\"$cm\"/>"'
            - 'after the load: unexpected error cells-banned at "<select name=\"se2\" extend=\"$se\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<section name=\"s4\" copy=\"$s3\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$outer[$k].inner\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$o2[1].go.r\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$o3[1].r\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$s2.rs1\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$o4[1].r\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$s4.rs3\"/>"'
            - 'after the load: unexpected error cells-unsupported at "$cc.rr"'
            - 'after the load: unexpected error cells-not-indexable at "$cc[2]"'
            - 'after the load: unexpected error cells-banned at "<text extend=\"$cc.rr[2]\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<sort><shuffle>$cc.rr</shuffle></sort>"'
            - 'after step 1 (typeMath): q shows'
            - 'after step 1 (typeMath): unexpected error cells-uncopyable-type at "<section name=\"s2\" copy=\"$s1\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<conditionalContent name=\"cm2\" extend=\"$cm\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<select name=\"se2\" extend=\"$se\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-uncopyable-type at "<section name=\"s4\" copy=\"$s3\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat extend=\"$outer[$k].inner\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat extend=\"$o2[1].go.r\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat extend=\"$o3[1].r\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat extend=\"$s2.rs1\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat extend=\"$o4[1].r\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<repeat extend=\"$s4.rs3\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "$cc.rr"'
            - 'after step 1 (typeMath): unexpected error cells-not-indexable at "$cc[2]"'
            - 'after step 1 (typeMath): unexpected error cells-banned at "<text extend=\"$cc.rr[2]\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<sort><shuffle>$cc.rr</shuffle></sort>"'
            - 'after step 2 (setBoolean): q shows'
            - 'after step 2 (setBoolean): q2 shows'
            - 'after step 2 (setBoolean): unexpected error cells-uncopyable-type at "<section name=\"s2\" copy=\"$s1\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<conditionalContent name=\"cm2\" extend=\"$cm\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<select name=\"se2\" extend=\"$se\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-uncopyable-type at "<section name=\"s4\" copy=\"$s3\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$outer[$k].inner\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$o2[1].go.r\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$o3[1].r\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$s2.rs1\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$o4[1].r\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$s4.rs3\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "$cc.rr"'
            - 'after step 2 (setBoolean): unexpected error cells-not-indexable at "$cc[2]"'
            - 'after step 2 (setBoolean): unexpected error cells-banned at "<text extend=\"$cc.rr[2]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-boxed-referent at "<sort><shuffle>$cc.rr</shuffle></sort>"'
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
expectedFailures:
    cells:
        ref: "#4754"
        reason: "the extend of the substitute with a replacement, and of the math input with content, are no error; the boolean input's is unsupported"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<substitute extend=\"$s\" replacement=\"z\"/>"'
            - 'after the load: no error at "<mathInput extend=\"$mi\">x</mathInput>"'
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
expectedFailures:
    cells:
        ref: "#4755"
        reason: "an extend of a collect, a select, and a list made from a repeat in a case are refused; a list made from a polygon's vertices counts NaN"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-unsupported at "<list name=\"le\" extend=\"$cc.r\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect name=\"rc\" extend=\"$c\"/>"'
            - 'after the load: unexpected error cells-banned at "<select name=\"rse\" extend=\"$se\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<list name=\"rle\" extend=\"$le\"/>"'
            - 'after the load: unexpected error cells-unknown-prop at "$rse.numItems"'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "$e.h is an unknown property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$e.h"'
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
expectedFailures:
    cells:
        ref: "#4437, #3445"
        reason: "a name inside an extend of a list is an unknown property, and a list of vectors is unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$e2.h"'
            - 'after the load: unexpected error cells-unknown-prop at "$ne.n"'
            - 'after the load: unexpected error cells-unknown-prop at "$te.t"'
            - 'after the load: unexpected error cells-unknown-prop at "$be.b"'
            - 'after the load: unexpected error cells-unknown-prop at "$ie.i"'
            - 'after the load: unexpected error cells-unknown-prop at "$pe.A"'
            - 'after the load: unexpected error cells-unknown-prop at "$ve.v"'
            - 'after the load: unexpected error cells-unknown-prop at "$tue.tu"'
            - 'after the load: unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\"><vector name=\"v\">(7,8)</vector></'
            - 'after the load: unexpected error cells-unsupported at "<list name=\"ve\" extend=\"$vl\"/>"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.h"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$e2.h"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$ne.n"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$te.t"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$be.b"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$ie.i"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$pe.A"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$ve.v"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$tue.tu"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\"><vector name=\"v\">(7,8)</vector></'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<list name=\"ve\" extend=\"$vl\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$e.h"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$e2.h"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$ne.n"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$te.t"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$be.b"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$ie.i"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$pe.A"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$ve.v"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$tue.tu"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\"><vector name=\"v\">(7,8)</vector></'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<list name=\"ve\" extend=\"$vl\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$e.h"'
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
expectedFailures:
    cells:
        ref: "#4437, #3893"
        reason: "a name inside an extend of a list is an unknown property (#4437), and an extend of a conditional or a select is refused (cells-banned, #3893)"
        fails:
            - "after the load: shows"
            - "after the load: unexpected error cells-unknown-prop"
            - "after the load: unexpected error cells-path-too-deep"
            - "after the load: unexpected error cells-banned"
            - "after step 1 (typeMath)"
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
expect: { shows: "[x][2] x, 3 x, 3 x, 2 x 1, 5, 6 1, 5, 6 1, 5, 6 1 x, 5 1 x, 5 1 x2 x, 5 2 x, 5 2 x x | x, 3 | x | x | 1 | 1, 5, 6 | 2 x" }
steps:
    - { do: typeMath, name: k, value: "4", expect: { shows: "[x][4] x, 3 x, 3 x, 2 x 1, 5, 6, 7, 8 1, 5, 6, 7, 8 1, 5, 6, 7, 8 1 x, 5 1 x, 5 1 x2 x, 5 2 x, 5 2 x x | x, 3 | x | x | 1 | 1, 5, 6, 7, 8 | 2 x" } }
    - { do: typeMath, name: mi, value: "y", expect: { shows: "[y][4] y, 3 y, 3 y, 2 y 1, 5, 6, 7, 8 1, 5, 6, 7, 8 1, 5, 6, 7, 8 1 y, 5 1 y, 5 1 y2 y, 5 2 y, 5 2 y y | y, 3 | y | y | 1 | 1, 5, 6, 7, 8 | 2 y" } }
    - { do: typeMath, name: k, value: "0", expect: { shows: "[y][0] y, 3 y, 3 y, 2 y 1 1 1 1 y, 5 1 y, 5 1 y2 y, 5 2 y, 5 2 y y | y, 3 | y | y | 1 | 1 | 2 y" } }
expectedFailures:
    cells:
        ref: "#4176, #4437"
        reason: "the sequence whose length an input gives is refused among the list's items, and a name inside an extend of a list is an unknown property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<list name=\"nl\" type=\"number\"><number name=\"n\">1</'
            - 'after the load: unexpected error cells-unknown-prop at "$re.h"'
            - 'after the load: unexpected error cells-unknown-prop at "$m.h"'
            - 'after the load: unexpected error cells-unknown-prop at "$ne2.n"'
            - 'after the load: unexpected error cells-unknown-prop at "$rp[2].re.h"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<list name=\"nl\" type=\"number\"><number name=\"n\">1</'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$re.h"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$m.h"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$ne2.n"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$rp[2].re.h"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<list name=\"nl\" type=\"number\"><number name=\"n\">1</'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$re.h"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$m.h"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$ne2.n"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$rp[2].re.h"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<list name=\"nl\" type=\"number\"><number name=\"n\">1</'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$re.h"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$m.h"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$ne2.n"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$rp[2].re.h"'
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
expectedFailures:
    cells:
        ref: "#4437"
        reason: "a name inside an extend of a list is an unknown property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$e.h"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.k"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$e.h"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$e.k"'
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
expectedFailures:
    cells:
        ref: "#3822, #4437"
        reason: "the repeat in the list is refused (cells-no-default-prop), and a name inside an extend of a list is an unknown property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<list name=\"l\" type=\"math\">\n  <group><math name=\"h\">'
            - 'after the load: unexpected error cells-unknown-prop at "$e.h"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.r[2].k"'
            - 'after the load: unexpected error cells-path-too-deep at "$e.inner.j"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<list name=\"l\" type=\"math\">\n  <group><math name=\"h\">'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$e.h"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$e.r[2].k"'
            - 'after step 1 (typeMath): unexpected error cells-path-too-deep at "$e.inner.j"'
```

## Making another tag

### REFERENCES-2.2: a different tag is allowed only between related types; any other pair is an error

**Rule.** `<T extend="$x"/>` with T other than x's tag asks for a T made from x. The same table
decides `copy` and `copyWithState` (COPIES-2.2). It is decided at load, from the DoenetML; only a
value conversion is checked as values change, and while it fails the tag is missing, with an info
(REFERENCES-1.1). The allowed pairs:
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
  naming the property meant (`$l.slope`, `<text>$l.equation</text>`). In a value tag's content
  the same reading is a blank, with a warning naming the property (`<text>$l</text>`), as a type
  mix is (VALUES-1.4);
- **an `<angle>`** is a math: read as math's pairs allow, and made only from a math, number or text
  (a text as math); from a math that is not a measure it is missing;
- **from a composite the DoenetML guarantees stands for one component, of one type:** a
  `<conditionalContent>` each of whose cases and `<else>` holds at most one, all of one type; a
  selection with `numToSelect` left out or written `1`; a `<group>`, `<sort>` or `<shuffle>` holding
  at most one. A part's type is its tag (TYPES-2.1); a `<number>` beside a `<math>` is one type, the
  math. While it holds none, the tag is missing (REFERENCES-1.1);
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
| `<setup><line name="l" through="(0,0) (1,1)"/></setup><p><text>$l</text></p>` | shows `＿`, with a warning at `$l` (today `w0203`) |
| `<setup><line name="l" through="(0,0) (1,1)"/></setup><number extend="$l"/>` | shows an error box; an error at the `<number>` |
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

**Status.** Known violations: #2727 (a wrapper of one input is typed at load as the input, not its
value), #2646 (a composite holding a reference whose type the DoenetML doesn't decide still gets
`e0067`, not the error at the reference), #2854 (a composite written in place in a value tag isn't
judged), #4480 (the cells core refuses a point or a vector from a math input), #4494 (and an
integer), #4511 (the cells core refuses a math from a function, and a math or a text from an `<m>`),
#4515 (and makes an angle from coords or a tuple), #4520 (and refuses a number copied from a text),
#4522 (the JavaScript core makes a number from a list of one entry),
#4425 (the cells core: a `<text>` made from an entry of a `<sort>` or of a tally's categories shows a
tag name), #4457 (the cells core refuses a tag made from a `<conditionalContent>` with no `<else>`),
#4654 (the cells core refuses an atom or an ion in a `<math>`, and a `<math>` made from one).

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
        ref: "#3163"
        reason: "a <list> from a <group> is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<list name=\"l\" extend=\"$g\"/>"'
```

```yaml case
name: a list from a collection is its items
doenetML: <p name="q"><math>1</math><math>x</math></p><p><collect name="c" from="$q" componentType="math"/></p><p><list name="l" extend="$c"/></p><p>$l.numItems</p>
expect: { shows: "1x 1, x 1, x 2" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <list> from a <collect> is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0065 at "<list name=\"l\" extend=\"$c\"/>"'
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
    cells:
        ref: "#3075"
        reason: "no info"
        fails:
            - 'after the load: no info at "<number extend=\"$t\"/>"'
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
name: in a value tag's content, a component read past what it stands in as is a blank with a warning
doenetML: <setup><line name="l" through="(0,0) (1,1)"/></setup><p><text>$l</text></p>
expect:
    shows: ＿
    diagnostics:
        - { level: warning, marks: $l, code: doenet-w0203 }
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
expectedFailures:
    cells:
        ref: "#3846, #4583, #4176"
        reason: "a collect of paragraphs is refused, a tag made from a sort or a select of several is refused (cells-boxed-referent, cells-banned), a shuffle of groups of several is refused, and the other errors name the list a `<group>`, a `<mathList>` or a `<pointList>`, not the `<list>` written"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<atom extend=\"$l\"/>" quoting ["$l","<atom>","<list>"]'
            - 'after the load: no error at "<p extend=\"$ps\"/>" quoting ["$ps","<p>","<list>"]'
            - 'after the load: no error at "<math extend=\"$m\"/>" quoting ["$m","<math>","<list>"]'
            - 'after the load: no error at "<atom extend=\"$lg\"/>" quoting ["$lg","<atom>","<list>"]'
            - 'after the load: no error at "<atom extend=\"$one\"/>" quoting ["$one","<atom>","<list>"]'
            - 'after the load: no error at "<text extend=\"$c\"/>" quoting ["$c","<text>"]'
            - 'after the load: no error at "<text extend=\"$sel\"/>" quoting ["$sel","<text>"]'
            - 'after the load: no error at "<point extend=\"$m\"/>" quoting ["$m","<point>","<list>"]'
            - 'after the load: unexpected error cells-bad-collect-type at "<collect name=\"c\" componentType=\"p\" from=\"$d\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<atom extend=\"$l\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<p extend=\"$ps\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$m\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<atom extend=\"$lg\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<atom extend=\"$one\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<text extend=\"$c\"/>"'
            - 'after the load: unexpected error cells-banned at "<text extend=\"$sel\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$m\"/>"'
            - 'after step 1 (load): no error at "<math extend=\"$as\"/>" quoting ["$as","<math>","<list>"]'
            - 'after step 1 (load): no error at "<p extend=\"$sg\"/>" quoting ["$sg","<p>","<shuffle>"]'
            - 'after step 1 (load): unexpected error cells-no-default-prop at "<shuffle name=\"sg\"><group>'
            - 'after step 1 (load): unexpected error doenet-e0065 at "<math extend=\"$as\"/>"'
            - 'after step 1 (load): unexpected error cells-boxed-referent at "<p extend=\"$sg\"/>"'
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
expectedFailures:
    cells:
        ref: "#4654"
        reason: "an atom or an ion in a math is refused (cells-no-default-prop), and a math made from one is an error (e0065)"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-no-default-prop at "<math name=\"m1\">$a</math>"'
            - 'after the load: unexpected error cells-no-default-prop at "<math name=\"m2\">$i</math>"'
            - 'after the load: unexpected error doenet-e0065 at "<math name=\"m3\" extend=\"$a\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math name=\"m4\" extend=\"$i\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math name=\"m5\" extend=\"$as[1]\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<p>$m1.text|$m2.text</p>"'
```

```yaml case
name: a math or a text from what a component stands in as, a function's formula, an m's math or text, and a label's text
doenetML: |
    <setup><m name="e">x^2</m><label name="lb">hi</label><function name="f">x^2</function></setup>
    <p name="f1"><math extend="$f"/></p><p name="m1"><math extend="$e"/></p><p name="m2"><text extend="$e"/></p><p name="l1"><text extend="$lb"/></p>
expect: { showsOf: [{ name: f1, shows: "x^{2}" }, { name: m1, shows: "x^{2}" }, { name: m2, shows: "x²" }, { name: l1, shows: hi }] }
expectedFailures:
    cells:
        ref: "#4511"
        reason: "a math from a function, and a math or a text from an m, are refused"
        fails:
            - "after the load: f1 shows"
            - "after the load: m1 shows"
            - "after the load: m2 shows"
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$f\"/>"'
            - 'after the load: unexpected error doenet-e0063 at "<math extend=\"$e\"/>"'
            - 'after the load: unexpected error doenet-e0063 at "<text extend=\"$e\"/>"'
```

```yaml case
name: a text from an ion is its name, and a number or a boolean from one is an error
doenetML: |
    <setup><ion name="i" symbol="Na"/></setup>
    <p name="p"><text extend="$i"/>|<text>$i</text>|<number>$i.charge</number></p><p name="q"><number extend="$i"/>|<boolean extend="$i"/></p>
expect:
    showsOf: [{ name: p, shows: "Sodium|Sodium|1" }, { name: q, shows: "⟦e0065⟧|⟦e0065⟧" }]
    diagnostics: [{ level: error, marks: <number extend="$i"/> }, { level: error, marks: <boolean extend="$i"/> }]
expectedFailures:
    cells:
        ref: "#4512"
        reason: "a reference to an ion in a text is a blank, not its name"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning doenet-w0203 at "$i"'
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
expectedFailures:
    cells:
        ref: "#4614"
        reason: "a label has no text property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$lb.text"'
```

```yaml case
name: in a value tag's content, a line, a function, a label or an m a tag can't read is a blank with a warning, written there or by reference
principle: VALUES-1.3
doenetML: |
    <setup><line name="l" through="(0,0) (1,1)"/><function name="f">x^2</function><label name="lb">x</label><m name="e">x</m></setup>
    <p name="n"><number>$l</number>|<number><line through="(0,0) (1,1)"/></number>|<number>$f</number></p>
    <p name="m"><math>$lb</math></p><p name="b"><boolean>$l</boolean>|<boolean>$e</boolean></p>
expect:
    showsOf: [{ name: n, shows: "＿|＿|＿" }, { name: m, shows: "＿" }, { name: b, shows: "false|false" }]
    diagnostics:
        - { level: warning, marks: $l }
        - { level: warning, marks: '<line through="(0,0) (1,1)"/>' }
        - { level: warning, marks: $f }
        - { level: warning, marks: $lb }
        - { level: warning, marks: $l }
        - { level: warning, marks: $e }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a number is NaN, not a blank, and the warnings of the booleans mark the whole <boolean>"
        fails:
            - "after the load: n shows"
            - 'after the load: no warning at "$l"'
            - 'after the load: no warning at "$e"'
            - 'after the load: unexpected warning doenet-w0203 at "<boolean>$l</boolean>"'
            - 'after the load: unexpected warning doenet-w0203 at "<boolean>$e</boolean>"'
    cells:
        ref: "#4513"
        reason: "a line, an m or a function is an error box or NaN with no warning, and a label is read as a math"
        fails:
            - "after the load: n shows"
            - "after the load: m shows"
            - "after the load: b shows"
            - 'after the load: no warning at "$l"'
            - 'after the load: no warning at "<line through=\"(0,0) (1,1)\"/>"'
            - 'after the load: no warning at "$f"'
            - 'after the load: no warning at "$lb"'
            - 'after the load: no warning at "$e"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$l</number>"'
            - 'after the load: unexpected error cells-unsupported at "<number><line through=\"(0,0) (1,1)\"/></number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<boolean>$l</boolean>"'
            - 'after the load: unexpected error cells-no-default-prop at "<boolean>$e</boolean>"'
```

```yaml case
name: an ion in a number or a boolean is a blank with a warning
principle: VALUES-1.3
doenetML: <setup><ion name="i" symbol="Na"/></setup><p name="p"><number>$i</number>|<boolean>$i</boolean></p>
expect:
    showsOf: [{ name: p, shows: "＿|false" }]
    diagnostics: [{ level: warning, marks: $i }, { level: warning, marks: $i }]
expectedFailures:
    js:
        ref: "#3210"
        reason: "the number is NaN, not a blank, and the warning of the boolean marks the whole <boolean>"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "$i"'
            - 'after the load: unexpected warning doenet-w0203 at "<boolean>$i</boolean>"'
    cells:
        ref: "#4513"
        reason: "each is an error, with an error box"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "$i"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$i</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<boolean>$i</boolean>"'
```

```yaml case
name: a line reached through a case, a group, a selection or an iteration is a blank in a number, with a warning, and its slope is read
doenetML: |
    <setup><conditionalContent name="cc"><case condition="true"><line through="(0,0) (1,2)"/></case></conditionalContent>
    <group name="g"><line through="(0,0) (1,2)"/></group><select name="s"><option><line through="(0,0) (1,2)"/></option></select>
    <repeat name="r" for="1 2"><line through="(0,0) (1,2)"/></repeat></setup>
    <p name="n"><number>$cc</number>|<number>$g</number>|<number>$s</number>|<number>$r[1]</number></p>
    <p name="v"><number>$cc.slope</number>|<number>$g.slope</number>|<number>$s.slope</number>|<number>$r[1].slope</number></p>
expect:
    showsOf: [{ name: n, shows: "＿|＿|＿|＿" }, { name: v, shows: "2|2|2|2" }]
    diagnostics:
        - { level: warning, marks: $cc }
        - { level: warning, marks: $g }
        - { level: warning, marks: $s }
        - { level: warning, marks: "$r[1]" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "the numbers are NaN, not blanks"
        fails:
            - "after the load: n shows"
    cells:
        ref: "#4513, #4514"
        reason: "the line is an error, not a warning, and its slope an unknown property"
        fails:
            - "after the load: n shows"
            - "after the load: v shows"
            - 'after the load: no warning at "$cc"'
            - 'after the load: no warning at "$g"'
            - 'after the load: no warning at "$s"'
            - 'after the load: no warning at "$r[1]"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$cc</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$g</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$s</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$r[1]</number>"'
            - 'after the load: unexpected error doenet-w0104 at "$cc.slope"'
            - 'after the load: unexpected error cells-unknown-prop at "$g.slope"'
            - 'after the load: unexpected error doenet-w0104 at "$s.slope"'
            - 'after the load: unexpected error doenet-w0104 at "$r[1].slope"'
```

```yaml case
name: a label shown by a conditionalContent is a text, a type mix in a boolean
principle: VALUES-1.4
doenetML: <setup><conditionalContent name="cc"><case condition="true"><label>true</label></case></conditionalContent></setup><p><boolean>$cc</boolean>|<boolean>$cc = true</boolean></p>
expect: { shows: "false|true", diagnostics: [{ level: warning, marks: $cc }] }
expectedFailures:
    js:
        ref: "#3210"
        reason: "the warning marks the whole <boolean>"
        fails:
            - 'after the load: no warning at "$cc"'
            - 'after the load: unexpected warning doenet-w0203 at "<boolean>$cc</boolean>"'
    cells:
        ref: "#4513"
        reason: "a reference to the conditionalContent is an error in each boolean"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$cc"'
            - 'after the load: unexpected error cells-value-does-not-fit at "<boolean>$cc</boolean>"'
            - 'after the load: unexpected error cells-no-default-prop at "<boolean>$cc = true</boolean>"'
```

```yaml case
name: a value tag's content reads what a component stands in as
doenetML: |
    <setup><line name="l" through="(0,0) (1,1)"/><m name="e">x</m><label name="lb">hi</label><angle name="a" radians="1"/><point name="P">(1,2)</point></setup>
    <p><math>$l</math>|<math>$e</math>|<text>$e</text>|<text>$lb</text>|<number>$a</number>|<text>$P</text></p>
expect: { shows: "0 = -x + y|x|x|hi|1|(1, 2)" }
expectedFailures:
    cells:
        ref: "#4166, #4267"
        reason: "a line or an m where a math is read is an error, and an m in a text a blank"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<math>$l</math>"'
            - 'after the load: unexpected error cells-no-default-prop at "<math>$e</math>"'
            - 'after the load: unexpected warning doenet-w0203 at "$e"'
```

```yaml case
name: an angle from a math, a number, a text, a math input, a coordinate or an angle has that measure and follows it, and a number or a text from an angle has its measure
doenetML: |
    <setup><math name="m">pi/2</math><number name="n">1</number><text name="t">2</text><text name="word">hello</text><point name="P">(3,4)</point><angle name="A">pi/3</angle></setup><mathInput name="mi" prefill="1"/>
    <setup><angle name="a1" extend="$m"/><angle name="a2" extend="$n"/><angle name="a3" extend="$t"/><angle name="a4" extend="$mi"/><angle name="a5" extend="$P.x"/><angle name="a6" extend="$A"/><angle name="a7"><math>pi</math></angle><angle name="a8" extend="$word"/></setup>
    <p name="p">$a1.degrees|$a2.radians|$a3.radians|$a4.radians|$a5.radians|$a6.radians|$a7.radians</p>
    <p name="w"><boolean>$a8.radians = <math extend="$word"/></boolean></p>
    <p name="q"><number extend="$a2"/>|<text extend="$a2"/></p>
expect: { showsOf: [{ name: p, shows: '90|1|2|1|3|\frac{\pi}{3}|\pi' }, { name: w, shows: "true" }, { name: q, shows: "1|1" }] }
steps:
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: p, shows: '90|1|2|2|3|\frac{\pi}{3}|\pi' }] } }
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
expectedFailures:
    cells:
        ref: "#4515"
        reason: "an angle from coords or a matrix is made, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<angle extend=\"$c\"/>"'
            - 'after the load: no error at "<angle extend=\"$M\"/>"'
            - 'after step 1 (reload): no error at "<angle extend=\"$c\"/>"'
            - 'after step 1 (reload): no error at "<angle extend=\"$M\"/>"'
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
expectedFailures:
    cells:
        ref: "#4515"
        reason: "the angle holds the tuple, the vector or the interval, with no info"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<angle extend=\"$m1\"/>"'
            - 'after the load: no info at "<angle extend=\"$m2\"/>"'
            - 'after the load: no info at "<angle extend=\"$m3\"/>"'
            - 'after the load: no info at "<angle extend=\"$t\"/>"'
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
    cells:
        ref: "#3075"
        reason: "no info"
        fails:
            - 'after the load: no info at "<number extend=\"$a\"/>"'
            - 'after the load: no info at "<number extend=\"$b\"/>"'
            - 'after the load: no info at "<number extend=\"$c\"/>"'
```

```yaml case
name: a number from a text that is LaTeX reads it as LaTeX
principle: VALUES-2.7
doenetML: |
    <setup><text name="t" isLatex>\frac{1}{2}</text><math name="m">1/4</math></setup>
    <p name="p"><number extend="$t"/></p><p name="q"><number extend="$m.latex"/></p>
expect: { showsOf: [{ name: p, shows: "0.5" }, { name: q, shows: "0.25" }] }
expectedFailures:
    cells:
        ref: "#4336"
        reason: "a number made from a text ignores its isLatex, and is a blank"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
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
    cells:
        ref: "#4516"
        reason: "a latex tag is not read as a value"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<number extend=\"$b\"/>"'
            - 'after the load: unexpected error doenet-e0063 at "<number extend=\"$a\"/>"'
            - 'after the load: unexpected error doenet-e0063 at "<number extend=\"$b\"/>"'
```

```yaml case
name: a number from a text input, or from the one text a case or a group holds, follows it, through a reload
principle: REFERENCES-1.4
doenetML: |
    <textInput name="ti" prefill="5"/><setup><conditionalContent name="cc"><else><text>$ti</text></else></conditionalContent><group name="g"><text>$ti</text></group></setup>
    <p><number extend="$ti"/>|<number extend="$cc"/>|<number extend="$g"/></p>
expect: { shows: "[5] 5|5|5" }
steps:
    - { do: typeText, name: ti, value: "7", expect: { shows: "[7] 7|7|7" } }
    - { do: reload, expect: { shows: "[7] 7|7|7" } }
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
expectedFailures:
    cells:
        ref: "#4517"
        reason: "the error is that an extend of a matrix input is not allowed, and does not quote $b"
        fails:
            - 'after the load: no error at "<matrixInput extend=\"$b\"/>" quoting ["$b"]'
            - 'after the load: unexpected error cells-banned at "<matrixInput extend=\"$b\"/>"'
            - 'after step 1 (reload): no error at "<matrixInput extend=\"$b\"/>" quoting ["$b"]'
            - 'after step 1 (reload): unexpected error cells-banned at "<matrixInput extend=\"$b\"/>"'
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
    showsOf: &s1 [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }]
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
    cells:
        ref: "#4594, #3893, #3894, #4730"
        reason: "a group in error in a case not shown is drawn as an error box; a group made from a select of several is refused (cells-banned) and one from a name in a pick (cells-unsupported), messages that do not quote the group; the error for `$outer[1].r` quotes `$outer.r`; no unique-variants info at a select whose numToSelect is a reference"
        fails:
            - 'after the load: q shows'
            - 'after the load: no info at "<select name=\"r4\" numToSelect=\"$n\"><option><math>1</math></option><option><math>2</math></option></select>"'
            - 'after the load: no error at "<group copy=\"$r3\"/>" quoting ["$r3","<group>"]'
            - 'after the load: no error at "<group copyWithState=\"$r4\"/>" quoting ["$r4","<group>"]'
            - 'after the load: no error at "<group extend=\"$outer[1].r\"/>" quoting ["$outer[1].r","<group>"]'
            - 'after the load: no error at "<group extend=\"$s[1].r\"/>" quoting ["$s[1].r","<group>"]'
            - 'after the load: unexpected error cells-banned at "<group copy=\"$r3\"/>"'
            - 'after the load: unexpected error cells-banned at "<group copyWithState=\"$r4\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$outer[1].r\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<group extend=\"$s[1].r\"/>"'
            - 'after step 1 (setBoolean): no info at "<select name=\"r4\" numToSelect=\"$n\"><option><math>1</math></option><option><math>2</math></option></select>"'
            - 'after step 1 (setBoolean): no error at "<group copy=\"$r3\"/>" quoting ["$r3","<group>"]'
            - 'after step 1 (setBoolean): no error at "<group copyWithState=\"$r4\"/>" quoting ["$r4","<group>"]'
            - 'after step 1 (setBoolean): no error at "<group extend=\"$outer[1].r\"/>" quoting ["$outer[1].r","<group>"]'
            - 'after step 1 (setBoolean): no error at "<group extend=\"$s[1].r\"/>" quoting ["$s[1].r","<group>"]'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<group copy=\"$r3\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<group copyWithState=\"$r4\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$outer[1].r\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<group extend=\"$s[1].r\"/>"'
            - 'after step 2 (reload): no info at "<select name=\"r4\" numToSelect=\"$n\"><option><math>1</math></option><option><math>2</math></option></select>"'
            - 'after step 2 (reload): no error at "<group copy=\"$r3\"/>" quoting ["$r3","<group>"]'
            - 'after step 2 (reload): no error at "<group copyWithState=\"$r4\"/>" quoting ["$r4","<group>"]'
            - 'after step 2 (reload): no error at "<group extend=\"$outer[1].r\"/>" quoting ["$outer[1].r","<group>"]'
            - 'after step 2 (reload): no error at "<group extend=\"$s[1].r\"/>" quoting ["$s[1].r","<group>"]'
            - 'after step 2 (reload): unexpected error cells-banned at "<group copy=\"$r3\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<group copyWithState=\"$r4\"/>"'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<group extend=\"$outer[1].r\"/>"'
            - 'after step 2 (reload): unexpected error cells-unsupported at "<group extend=\"$s[1].r\"/>"'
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
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }]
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
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }]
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
    cells:
        ref: "#4594, #3894, #4730"
        reason: "a group in error in a case not shown is drawn as an error box; a name in a pick is refused (cells-uncopyable-type); the errors for a name after an index quote it without the index (`$r.m` for `$r[1].m`)"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<group extend=\"$r[1].m\"/>" quoting ["$r[1].m","<group>"]'
            - 'after the load: no error at "<group extend=\"$s.m\"/>" quoting ["$s.m","<group>"]'
            - 'after the load: no error at "<group extend=\"$r[1].v\"/>" quoting ["$r[1].v","<group>"]'
            - 'after the load: no error at "<group extend=\"$r2[1].v\"/>" quoting ["$r2[1].v","<group>"]'
            - 'after the load: no error at "<group extend=\"$r3[1].v\"/>" quoting ["$r3[1].v","<group>"]'
            - 'after the load: no error at "<group extend=\"$r4[1].v\"/>" quoting ["$r4[1].v","<group>"]'
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$r[1].m\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<group extend=\"$s.m\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$r[1].v\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$r2[1].v\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$r3[1].v\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$r4[1].v\"/>"'
            - 'after step 1 (reload): q shows'
            - 'after step 1 (reload): no error at "<group extend=\"$r[1].m\"/>" quoting ["$r[1].m","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$s.m\"/>" quoting ["$s.m","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$r[1].v\"/>" quoting ["$r[1].v","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$r2[1].v\"/>" quoting ["$r2[1].v","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$r3[1].v\"/>" quoting ["$r3[1].v","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$r4[1].v\"/>" quoting ["$r4[1].v","<group>"]'
            - 'after step 1 (reload): unexpected error doenet-e0065 at "<group extend=\"$r[1].m\"/>"'
            - 'after step 1 (reload): unexpected error cells-uncopyable-type at "<group extend=\"$s.m\"/>"'
            - 'after step 1 (reload): unexpected error doenet-e0065 at "<group extend=\"$r[1].v\"/>"'
            - 'after step 1 (reload): unexpected error doenet-e0065 at "<group extend=\"$r2[1].v\"/>"'
            - 'after step 1 (reload): unexpected error doenet-e0065 at "<group extend=\"$r3[1].v\"/>"'
            - 'after step 1 (reload): unexpected error doenet-e0065 at "<group extend=\"$r4[1].v\"/>"'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$r[1].m\"/>" quoting ["$r[1].m","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$s.m\"/>" quoting ["$s.m","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$r[1].v\"/>" quoting ["$r[1].v","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$r2[1].v\"/>" quoting ["$r2[1].v","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$r3[1].v\"/>" quoting ["$r3[1].v","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$r4[1].v\"/>" quoting ["$r4[1].v","<group>"]'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$r[1].m\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-uncopyable-type at "<group extend=\"$s.m\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$r[1].v\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$r2[1].v\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$r3[1].v\"/>"'
            - 'after step 2 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$r4[1].v\"/>"'
            - 'after step 3 (reload): no error at "<group extend=\"$r[1].m\"/>" quoting ["$r[1].m","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$s.m\"/>" quoting ["$s.m","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$r[1].v\"/>" quoting ["$r[1].v","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$r2[1].v\"/>" quoting ["$r2[1].v","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$r3[1].v\"/>" quoting ["$r3[1].v","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$r4[1].v\"/>" quoting ["$r4[1].v","<group>"]'
            - 'after step 3 (reload): unexpected error doenet-e0065 at "<group extend=\"$r[1].m\"/>"'
            - 'after step 3 (reload): unexpected error cells-uncopyable-type at "<group extend=\"$s.m\"/>"'
            - 'after step 3 (reload): unexpected error doenet-e0065 at "<group extend=\"$r[1].v\"/>"'
            - 'after step 3 (reload): unexpected error doenet-e0065 at "<group extend=\"$r2[1].v\"/>"'
            - 'after step 3 (reload): unexpected error doenet-e0065 at "<group extend=\"$r3[1].v\"/>"'
            - 'after step 3 (reload): unexpected error doenet-e0065 at "<group extend=\"$r4[1].v\"/>"'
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
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }, { name: ok, shows: "3|c" }]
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
    - { do: reload, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }], diagnostics: *c1 } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }], diagnostics: *c1 } }
expectedFailures:
    js:
        ref: "#4763"
        reason: "a group made from one pick of a chooser that picks several (a <selectFromSequence>, a <selectPrimeNumbers>, a <samplePrimeNumbers>) is no error: it shows the pick"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "<group extend=\"$sfs2[2]\"/>" quoting ["$sfs2[2]","<group>"]'
            - 'after the load: no error at "<group extend=\"$spn2[2]\"/>" quoting ["$spn2[2]","<group>"]'
            - 'after the load: no error at "<group extend=\"$sap2[2]\"/>" quoting ["$sap2[2]","<group>"]'
            - "after step 1 (reload): q shows"
            - 'after step 1 (reload): no error at "<group extend=\"$sfs2[2]\"/>" quoting ["$sfs2[2]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$spn2[2]\"/>" quoting ["$spn2[2]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$sap2[2]\"/>" quoting ["$sap2[2]","<group>"]'
            - "after step 2 (setBoolean): q shows"
            - 'after step 2 (setBoolean): no error at "<group extend=\"$sfs2[2]\"/>" quoting ["$sfs2[2]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$spn2[2]\"/>" quoting ["$spn2[2]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$sap2[2]\"/>" quoting ["$sap2[2]","<group>"]'
    cells:
        ref: "#3894, #4594"
        reason: "an extend of a pick is refused (cells-path-too-deep); a group in error in a case not shown is drawn as an error box"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "<group extend=\"$sfs2[2]\"/>" quoting ["$sfs2[2]","<group>"]'
            - 'after the load: no error at "<group extend=\"$spn2[2]\"/>" quoting ["$spn2[2]","<group>"]'
            - 'after the load: no error at "<group extend=\"$sap2[2]\"/>" quoting ["$sap2[2]","<group>"]'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$sfs2[2]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$spn2[2]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$sap2[2]\"/>"'
            - "after step 1 (reload): q shows"
            - 'after step 1 (reload): no error at "<group extend=\"$sfs2[2]\"/>" quoting ["$sfs2[2]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$spn2[2]\"/>" quoting ["$spn2[2]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$sap2[2]\"/>" quoting ["$sap2[2]","<group>"]'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sfs2[2]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$spn2[2]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sap2[2]\"/>"'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$sfs2[2]\"/>" quoting ["$sfs2[2]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$spn2[2]\"/>" quoting ["$spn2[2]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$sap2[2]\"/>" quoting ["$sap2[2]","<group>"]'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$sfs2[2]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$spn2[2]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$sap2[2]\"/>"'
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
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }]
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
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }]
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
    cells:
        ref: "#4594, #4444, #4730, #4731"
        reason: "a group in error in a case not shown is drawn as an error box; a group made from a property or an entry is refused (cells-path-too-deep, cells-uncopyable-type, cells-unsupported) by messages that quote neither the reference nor the group; a math copied with state from a list entry, and a list copied from a polygon vertices, are refused"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<group extend=\"$m.value\"/>" quoting ["$m.value","<group>"]'
            - 'after the load: no error at "<group extend=\"$P.x\"/>" quoting ["$P.x","<group>"]'
            - 'after the load: no error at "<group extend=\"$P.xs[1]\"/>" quoting ["$P.xs[1]","<group>"]'
            - 'after the load: no error at "<group extend=\"$poly.vertices[1]\"/>" quoting ["$poly.vertices[1]","<group>"]'
            - 'after the load: no error at "<group extend=\"$ti.value\"/>" quoting ["$ti.value","<group>"]'
            - 'after the load: no error at "<group copy=\"$ml[1]\"/>" quoting ["$ml[1]","<group>"]'
            - 'after the load: no error at "<group extend=\"$pl[1]\"/>" quoting ["$pl[1]","<group>"]'
            - 'after the load: no error at "<group copyWithState=\"$ml[$n]\"/>" quoting ["$ml[$n]","<group>"]'
            - 'after the load: no error at "<group extend=\"$seq[1]\"/>" quoting ["$seq[1]","<group>"]'
            - 'after the load: no error at "<group extend=\"$sec.ml2[1]\"/>" quoting ["$sec.ml2[1]","<group>"]'
            - 'after the load: no error at "<group extend=\"$sec.m2.value\"/>" quoting ["$sec.m2.value","<group>"]'
            - 'after the load: no error at "<group extend=\"$r[1].mr.value\"/>" quoting ["$r[1].mr.value","<group>"]'
            - 'after the load: no error at "<group extend=\"$c[2]\"/>" quoting ["$c[2]","<group>"]'
            - 'after the load: no error at "<group extend=\"$s[2]\"/>" quoting ["$s[2]","<group>"]'
            - 'after the load: no error at "<group extend=\"$sh[2]\"/>" quoting ["$sh[2]","<group>"]'
            - 'after the load: no error at "<group extend=\"$sp[1]\"/>" quoting ["$sp[1]","<group>"]'
            - 'after the load: no error at "<group extend=\"$shp[1]\"/>" quoting ["$shp[1]","<group>"]'
            - 'after the load: no error at "<group extend=\"$P.xs\"/>" quoting ["$P.xs","<group>"]'
            - 'after the load: no error at "<group extend=\"$m.value\"/>" quoting ["$m.value","<group>"]'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$m.value\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$P.x\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$P.xs[1]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$poly.vertices[1]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$ti.value\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<group copy=\"$ml[1]\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<group extend=\"$pl[1]\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<group copyWithState=\"$ml[$n]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$seq[1]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$sec.ml2[1]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$sec.m2.value\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$r[1].mr.value\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<group extend=\"$c[2]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$s[2]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$sh[2]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$sp[1]\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<group extend=\"$shp[1]\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$P.xs\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "<group extend=\"$m.value\"/>"'
            - 'after step 1 (reload): q shows'
            - 'after step 1 (reload): no error at "<group extend=\"$m.value\"/>" quoting ["$m.value","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$P.x\"/>" quoting ["$P.x","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$P.xs[1]\"/>" quoting ["$P.xs[1]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$poly.vertices[1]\"/>" quoting ["$poly.vertices[1]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$ti.value\"/>" quoting ["$ti.value","<group>"]'
            - 'after step 1 (reload): no error at "<group copy=\"$ml[1]\"/>" quoting ["$ml[1]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$pl[1]\"/>" quoting ["$pl[1]","<group>"]'
            - 'after step 1 (reload): no error at "<group copyWithState=\"$ml[$n]\"/>" quoting ["$ml[$n]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$seq[1]\"/>" quoting ["$seq[1]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$sec.ml2[1]\"/>" quoting ["$sec.ml2[1]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$sec.m2.value\"/>" quoting ["$sec.m2.value","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$r[1].mr.value\"/>" quoting ["$r[1].mr.value","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$c[2]\"/>" quoting ["$c[2]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$s[2]\"/>" quoting ["$s[2]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$sh[2]\"/>" quoting ["$sh[2]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$sp[1]\"/>" quoting ["$sp[1]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$shp[1]\"/>" quoting ["$shp[1]","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$P.xs\"/>" quoting ["$P.xs","<group>"]'
            - 'after step 1 (reload): no error at "<group extend=\"$m.value\"/>" quoting ["$m.value","<group>"]'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$m.value\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$P.x\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$P.xs[1]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$poly.vertices[1]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$ti.value\"/>"'
            - 'after step 1 (reload): unexpected error cells-unsupported at "<group copy=\"$ml[1]\"/>"'
            - 'after step 1 (reload): unexpected error cells-uncopyable-type at "<group extend=\"$pl[1]\"/>"'
            - 'after step 1 (reload): unexpected error cells-unsupported at "<group copyWithState=\"$ml[$n]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$seq[1]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sec.ml2[1]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sec.m2.value\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$r[1].mr.value\"/>"'
            - 'after step 1 (reload): unexpected error cells-uncopyable-type at "<group extend=\"$c[2]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$s[2]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sh[2]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sp[1]\"/>"'
            - 'after step 1 (reload): unexpected error cells-uncopyable-type at "<group extend=\"$shp[1]\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$P.xs\"/>"'
            - 'after step 1 (reload): unexpected error cells-path-too-deep at "<group extend=\"$m.value\"/>"'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$m.value\"/>" quoting ["$m.value","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$P.x\"/>" quoting ["$P.x","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$P.xs[1]\"/>" quoting ["$P.xs[1]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$poly.vertices[1]\"/>" quoting ["$poly.vertices[1]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$ti.value\"/>" quoting ["$ti.value","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group copy=\"$ml[1]\"/>" quoting ["$ml[1]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$pl[1]\"/>" quoting ["$pl[1]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group copyWithState=\"$ml[$n]\"/>" quoting ["$ml[$n]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$seq[1]\"/>" quoting ["$seq[1]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$sec.ml2[1]\"/>" quoting ["$sec.ml2[1]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$sec.m2.value\"/>" quoting ["$sec.m2.value","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$r[1].mr.value\"/>" quoting ["$r[1].mr.value","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$c[2]\"/>" quoting ["$c[2]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$s[2]\"/>" quoting ["$s[2]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$sh[2]\"/>" quoting ["$sh[2]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$sp[1]\"/>" quoting ["$sp[1]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$shp[1]\"/>" quoting ["$shp[1]","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$P.xs\"/>" quoting ["$P.xs","<group>"]'
            - 'after step 2 (setBoolean): no error at "<group extend=\"$m.value\"/>" quoting ["$m.value","<group>"]'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$m.value\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$P.x\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$P.xs[1]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$poly.vertices[1]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$ti.value\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<group copy=\"$ml[1]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-uncopyable-type at "<group extend=\"$pl[1]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<group copyWithState=\"$ml[$n]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$seq[1]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$sec.ml2[1]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$sec.m2.value\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$r[1].mr.value\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-uncopyable-type at "<group extend=\"$c[2]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$s[2]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$sh[2]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$sp[1]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-uncopyable-type at "<group extend=\"$shp[1]\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$P.xs\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-path-too-deep at "<group extend=\"$m.value\"/>"'
            - 'after step 3 (reload): no error at "<group extend=\"$m.value\"/>" quoting ["$m.value","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$P.x\"/>" quoting ["$P.x","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$P.xs[1]\"/>" quoting ["$P.xs[1]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$poly.vertices[1]\"/>" quoting ["$poly.vertices[1]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$ti.value\"/>" quoting ["$ti.value","<group>"]'
            - 'after step 3 (reload): no error at "<group copy=\"$ml[1]\"/>" quoting ["$ml[1]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$pl[1]\"/>" quoting ["$pl[1]","<group>"]'
            - 'after step 3 (reload): no error at "<group copyWithState=\"$ml[$n]\"/>" quoting ["$ml[$n]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$seq[1]\"/>" quoting ["$seq[1]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$sec.ml2[1]\"/>" quoting ["$sec.ml2[1]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$sec.m2.value\"/>" quoting ["$sec.m2.value","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$r[1].mr.value\"/>" quoting ["$r[1].mr.value","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$c[2]\"/>" quoting ["$c[2]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$s[2]\"/>" quoting ["$s[2]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$sh[2]\"/>" quoting ["$sh[2]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$sp[1]\"/>" quoting ["$sp[1]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$shp[1]\"/>" quoting ["$shp[1]","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$P.xs\"/>" quoting ["$P.xs","<group>"]'
            - 'after step 3 (reload): no error at "<group extend=\"$m.value\"/>" quoting ["$m.value","<group>"]'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$m.value\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$P.x\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$P.xs[1]\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$poly.vertices[1]\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$ti.value\"/>"'
            - 'after step 3 (reload): unexpected error cells-unsupported at "<group copy=\"$ml[1]\"/>"'
            - 'after step 3 (reload): unexpected error cells-uncopyable-type at "<group extend=\"$pl[1]\"/>"'
            - 'after step 3 (reload): unexpected error cells-unsupported at "<group copyWithState=\"$ml[$n]\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$seq[1]\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sec.ml2[1]\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sec.m2.value\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$r[1].mr.value\"/>"'
            - 'after step 3 (reload): unexpected error cells-uncopyable-type at "<group extend=\"$c[2]\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$s[2]\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sh[2]\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$sp[1]\"/>"'
            - 'after step 3 (reload): unexpected error cells-uncopyable-type at "<group extend=\"$shp[1]\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$P.xs\"/>"'
            - 'after step 3 (reload): unexpected error cells-path-too-deep at "<group extend=\"$m.value\"/>"'
            - 'after step 4 (load): p2 shows'
            - 'after step 4 (load): p3 shows'
            - 'after step 4 (load): p4 shows'
            - 'after step 4 (load): unexpected error cells-unsupported at "<math copyWithState=\"$ml[1]\"/>"'
            - 'after step 4 (load): unexpected error cells-unsupported at "<list copy=\"$poly.vertices\"/>"'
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
expectedFailures:
    cells:
        ref: "#3811, #3853, #3893, #3894, #4176, #4732"
        reason: "a group made from an iteration, a group holding a repeat, a pick or a whole select is refused (cells-uncopyable-type), a shuffle of groups of several is refused, and a group made from a conditional is an error (e0065)"
        fails:
            - 'after the load: q shows'
            - 'after the load: unexpected error cells-no-default-prop at "<shuffle name=\"sh\"><group><text>a</text><text>a</text></group><group><text>a</text><text>a</text></group></shuffle>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<group extend=\"$hr\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<group extend=\"$r[1]\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<group extend=\"$s2[1]\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<group extend=\"$s1\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<group copy=\"$s1b\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$cc\"/>"'
            - 'after the load: unexpected error cells-boxed-referent at "<group extend=\"$sh[1]\"/>"'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "<shuffle name=\"sh\"><group><text>a</text><text>a</text></group><group><text>a</text><text>a</text></group></shuffle>"'
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "<group extend=\"$hr\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "<group extend=\"$r[1]\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "<group extend=\"$s2[1]\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "<group extend=\"$s1\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "<group copy=\"$s1b\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$cc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-boxed-referent at "<group extend=\"$sh[1]\"/>"'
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
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|1|2|⟦⟧|1|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|＿⟦⟧|1, 2, 3, 1, 2, 3|6||after" }]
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
    cells:
        ref: "#3853, #4584, #4713, #3893, #4730, #4733"
        reason: "an index into a group holding a list, into a list in an iteration and into a list a case holds is refused (cells-not-indexable); a math from a select is refused; an iteration holding a list and a math is cells-ambiguous-iteration; a list made from iterations holding a list is an error; the errors for an index quote it without the index"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<math extend=\"$r[1]\"/>" quoting ["$r[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$s\"/>" quoting ["$s","<math>"]'
            - 'after the load: no error at "$s[1]" quoting ["$s[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after the load: unexpected error doenet-e0063 at "<math extend=\"$r[1]\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$r2[1]\"/>"'
            - 'after the load: unexpected error doenet-e0063 at "<math extend=\"$r3[1]\"/>"'
            - 'after the load: unexpected error cells-not-indexable at "$h[1]"'
            - 'after the load: unexpected error cells-not-indexable at "$r2[1][2]"'
            - 'after the load: unexpected error cells-not-indexable at "$cc3[1]"'
            - 'after the load: unexpected error cells-ambiguous-iteration at "<math extend=\"$r6[1]\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<math extend=\"$s\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<math extend=\"$s[1]\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<list name=\"e\" extend=\"$rr\"/>"'
            - 'after the load: unexpected error doenet-e0063 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 1 (setBoolean): no error at "<math extend=\"$r[1]\"/>" quoting ["$r[1]","<math>"]'
            - 'after step 1 (setBoolean): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 1 (setBoolean): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 1 (setBoolean): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 1 (setBoolean): no error at "<math extend=\"$s\"/>" quoting ["$s","<math>"]'
            - 'after step 1 (setBoolean): no error at "$s[1]" quoting ["$s[1]","<math>"]'
            - 'after step 1 (setBoolean): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 1 (setBoolean): unexpected error doenet-e0063 at "<math extend=\"$r[1]\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$r2[1]\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0063 at "<math extend=\"$r3[1]\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-not-indexable at "$h[1]"'
            - 'after step 1 (setBoolean): unexpected error cells-not-indexable at "$r2[1][2]"'
            - 'after step 1 (setBoolean): unexpected error cells-not-indexable at "$cc3[1]"'
            - 'after step 1 (setBoolean): unexpected error cells-ambiguous-iteration at "<math extend=\"$r6[1]\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<math extend=\"$s\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<math extend=\"$s[1]\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<list name=\"e\" extend=\"$rr\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0063 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 2 (reload): q shows'
            - 'after step 2 (reload): no error at "<math extend=\"$r[1]\"/>" quoting ["$r[1]","<math>"]'
            - 'after step 2 (reload): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 2 (reload): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 2 (reload): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 2 (reload): no error at "<math extend=\"$s\"/>" quoting ["$s","<math>"]'
            - 'after step 2 (reload): no error at "$s[1]" quoting ["$s[1]","<math>"]'
            - 'after step 2 (reload): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 2 (reload): unexpected error doenet-e0063 at "<math extend=\"$r[1]\"/>"'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<math extend=\"$r2[1]\"/>"'
            - 'after step 2 (reload): unexpected error doenet-e0063 at "<math extend=\"$r3[1]\"/>"'
            - 'after step 2 (reload): unexpected error cells-not-indexable at "$h[1]"'
            - 'after step 2 (reload): unexpected error cells-not-indexable at "$r2[1][2]"'
            - 'after step 2 (reload): unexpected error cells-not-indexable at "$cc3[1]"'
            - 'after step 2 (reload): unexpected error cells-ambiguous-iteration at "<math extend=\"$r6[1]\"/>"'
            - 'after step 2 (reload): unexpected error cells-unsupported at "<math extend=\"$s\"/>"'
            - 'after step 2 (reload): unexpected error cells-unsupported at "<math extend=\"$s[1]\"/>"'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<list name=\"e\" extend=\"$rr\"/>"'
            - 'after step 2 (reload): unexpected error doenet-e0063 at "<math extend=\"$r4[1]\"/>"'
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
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }]
    diagnostics: &c1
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
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }], diagnostics: *c1 } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }], diagnostics: *c1 } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|1, 2⟦⟧|after" }], diagnostics: *c1 } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|1, 2⟦⟧|after" }], diagnostics: *c1 } }
expectedFailures:
    js:
        ref: "#4522, #4741"
        reason: "a math made from an iteration, a case or a group holding a list of one entry is that entry, with no error; one whose count an input decides is a warning (e0064) and a blank while it holds other than one, and the entry while it holds one"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$cc\"/>" quoting ["$cc","<math>"]'
            - 'after the load: no error at "<math extend=\"$g\"/>" quoting ["$g","<math>"]'
            - 'after the load: unexpected warning doenet-e0064 at "<math extend=\"$r4[1]\"/>"'
            - 'after the load: unexpected warning doenet-e0064 at "<math extend=\"$r7[1]\"/>"'
            - 'after the load: unexpected warning doenet-e0064 at "<math extend=\"$cc\"/>"'
            - 'after the load: unexpected warning doenet-e0064 at "<math extend=\"$g\"/>"'
            - 'after step 1 (typeMath): q shows'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$cc\"/>" quoting ["$cc","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$g\"/>" quoting ["$g","<math>"]'
            - 'after step 1 (typeMath): unexpected warning doenet-e0064 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 1 (typeMath): unexpected warning doenet-e0064 at "<math extend=\"$r7[1]\"/>"'
            - 'after step 1 (typeMath): unexpected warning doenet-e0064 at "<math extend=\"$cc\"/>"'
            - 'after step 1 (typeMath): unexpected warning doenet-e0064 at "<math extend=\"$g\"/>"'
            - 'after step 2 (typeMath): q shows'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$cc\"/>" quoting ["$cc","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$g\"/>" quoting ["$g","<math>"]'
            - 'after step 2 (typeMath): unexpected warning doenet-e0064 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 2 (typeMath): unexpected warning doenet-e0064 at "<math extend=\"$r7[1]\"/>"'
            - 'after step 2 (typeMath): unexpected warning doenet-e0064 at "<math extend=\"$cc\"/>"'
            - 'after step 2 (typeMath): unexpected warning doenet-e0064 at "<math extend=\"$g\"/>"'
            - 'after step 3 (setBoolean): q shows'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$cc\"/>" quoting ["$cc","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$g\"/>" quoting ["$g","<math>"]'
            - 'after step 3 (setBoolean): unexpected warning doenet-e0064 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 3 (setBoolean): unexpected warning doenet-e0064 at "<math extend=\"$r7[1]\"/>"'
            - 'after step 3 (setBoolean): unexpected warning doenet-e0064 at "<math extend=\"$cc\"/>"'
            - 'after step 3 (setBoolean): unexpected warning doenet-e0064 at "<math extend=\"$g\"/>"'
            - 'after step 4 (reload): q shows'
            - 'after step 4 (reload): no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$cc\"/>" quoting ["$cc","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$g\"/>" quoting ["$g","<math>"]'
            - 'after step 4 (reload): unexpected warning doenet-e0064 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 4 (reload): unexpected warning doenet-e0064 at "<math extend=\"$r7[1]\"/>"'
            - 'after step 4 (reload): unexpected warning doenet-e0064 at "<math extend=\"$cc\"/>"'
            - 'after step 4 (reload): unexpected warning doenet-e0064 at "<math extend=\"$g\"/>"'
    cells:
        ref: "#4594, #4730"
        reason: "a math in error in a case not shown is drawn as an error box; the errors (e0063, e0065) quote the reference without its index"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after the load: no error at "<math extend=\"$r8[1]\"/>" quoting ["$r8[1]","<math>"]'
            - 'after the load: unexpected error doenet-e0063 at "<math extend=\"$r1[1]\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$r2[1]\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$r3[1]\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$r4[1]\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$r5[1]\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$r6[1]\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$r7[1]\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$r8[1]\"/>"'
            - 'after step 1 (typeMath): q shows'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after step 1 (typeMath): no error at "<math extend=\"$r8[1]\"/>" quoting ["$r8[1]","<math>"]'
            - 'after step 1 (typeMath): unexpected error doenet-e0063 at "<math extend=\"$r1[1]\"/>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r2[1]\"/>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r3[1]\"/>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r5[1]\"/>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r6[1]\"/>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r7[1]\"/>"'
            - 'after step 1 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r8[1]\"/>"'
            - 'after step 2 (typeMath): q shows'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after step 2 (typeMath): no error at "<math extend=\"$r8[1]\"/>" quoting ["$r8[1]","<math>"]'
            - 'after step 2 (typeMath): unexpected error doenet-e0063 at "<math extend=\"$r1[1]\"/>"'
            - 'after step 2 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r2[1]\"/>"'
            - 'after step 2 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r3[1]\"/>"'
            - 'after step 2 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 2 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r5[1]\"/>"'
            - 'after step 2 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r6[1]\"/>"'
            - 'after step 2 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r7[1]\"/>"'
            - 'after step 2 (typeMath): unexpected error doenet-e0065 at "<math extend=\"$r8[1]\"/>"'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after step 3 (setBoolean): no error at "<math extend=\"$r8[1]\"/>" quoting ["$r8[1]","<math>"]'
            - 'after step 3 (setBoolean): unexpected error doenet-e0063 at "<math extend=\"$r1[1]\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$r2[1]\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$r3[1]\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$r5[1]\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$r6[1]\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$r7[1]\"/>"'
            - 'after step 3 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$r8[1]\"/>"'
            - 'after step 4 (reload): no error at "<math extend=\"$r1[1]\"/>" quoting ["$r1[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r2[1]\"/>" quoting ["$r2[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r3[1]\"/>" quoting ["$r3[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r4[1]\"/>" quoting ["$r4[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r5[1]\"/>" quoting ["$r5[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r6[1]\"/>" quoting ["$r6[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r7[1]\"/>" quoting ["$r7[1]","<math>"]'
            - 'after step 4 (reload): no error at "<math extend=\"$r8[1]\"/>" quoting ["$r8[1]","<math>"]'
            - 'after step 4 (reload): unexpected error doenet-e0063 at "<math extend=\"$r1[1]\"/>"'
            - 'after step 4 (reload): unexpected error doenet-e0065 at "<math extend=\"$r2[1]\"/>"'
            - 'after step 4 (reload): unexpected error doenet-e0065 at "<math extend=\"$r3[1]\"/>"'
            - 'after step 4 (reload): unexpected error doenet-e0065 at "<math extend=\"$r4[1]\"/>"'
            - 'after step 4 (reload): unexpected error doenet-e0065 at "<math extend=\"$r5[1]\"/>"'
            - 'after step 4 (reload): unexpected error doenet-e0065 at "<math extend=\"$r6[1]\"/>"'
            - 'after step 4 (reload): unexpected error doenet-e0065 at "<math extend=\"$r7[1]\"/>"'
            - 'after step 4 (reload): unexpected error doenet-e0065 at "<math extend=\"$r8[1]\"/>"'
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
expectedFailures:
    cells:
        ref: "#4596, #4730"
        reason: "a group made from a name after an index in a case is refused (cells-banned), a message that quotes neither the reference nor the group, and so is one made from a group named there; the error for `$sec.r3[1].m` quotes it without the index"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<group extend=\"$r[1].m\"/>" quoting ["$r[1].m","<group>"]'
            - 'after the load: no error at "<group copy=\"$cc.rr[1].m\"/>" quoting ["$cc.rr[1].m","<group>"]'
            - 'after the load: no error at "<group extend=\"$sec.r3[1].m\"/>" quoting ["$sec.r3[1].m","<group>"]'
            - 'after the load: no error at "<group extend=\"$r4[1].m\"/>" quoting ["$r4[1].m","<group>"]'
            - 'after the load: unexpected error cells-banned at "<group extend=\"$r[1].m\"/>"'
            - 'after the load: unexpected error cells-banned at "<group copy=\"$cc.rr[1].m\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<group extend=\"$sec.r3[1].m\"/>"'
            - 'after the load: unexpected error cells-banned at "<group extend=\"$r4[1].m\"/>"'
            - 'after the load: unexpected error cells-banned at "<group extend=\"$r5[1].m\"/>"'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 1 (setBoolean): no error at "<group extend=\"$r[1].m\"/>" quoting ["$r[1].m","<group>"]'
            - 'after step 1 (setBoolean): no error at "<group copy=\"$cc.rr[1].m\"/>" quoting ["$cc.rr[1].m","<group>"]'
            - 'after step 1 (setBoolean): no error at "<group extend=\"$sec.r3[1].m\"/>" quoting ["$sec.r3[1].m","<group>"]'
            - 'after step 1 (setBoolean): no error at "<group extend=\"$r4[1].m\"/>" quoting ["$r4[1].m","<group>"]'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<group extend=\"$r[1].m\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<group copy=\"$cc.rr[1].m\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<group extend=\"$sec.r3[1].m\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<group extend=\"$r4[1].m\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<group extend=\"$r5[1].m\"/>"'
            - 'after step 2 (reload): q shows'
            - 'after step 2 (reload): no error at "<group extend=\"$r[1].m\"/>" quoting ["$r[1].m","<group>"]'
            - 'after step 2 (reload): no error at "<group copy=\"$cc.rr[1].m\"/>" quoting ["$cc.rr[1].m","<group>"]'
            - 'after step 2 (reload): no error at "<group extend=\"$sec.r3[1].m\"/>" quoting ["$sec.r3[1].m","<group>"]'
            - 'after step 2 (reload): no error at "<group extend=\"$r4[1].m\"/>" quoting ["$r4[1].m","<group>"]'
            - 'after step 2 (reload): unexpected error cells-banned at "<group extend=\"$r[1].m\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<group copy=\"$cc.rr[1].m\"/>"'
            - 'after step 2 (reload): unexpected error doenet-e0065 at "<group extend=\"$sec.r3[1].m\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<group extend=\"$r4[1].m\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<group extend=\"$r5[1].m\"/>"'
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
          diagnostics:
              - { level: error, marks: <math extend="$g1"/>, quotes: [$g1, <math>] }
              - { level: error, marks: <math extend="$g2"/>, quotes: [$g2, <math>] }
              - { level: error, marks: <math extend="$g3"/>, quotes: [$g3, <math>] }
              - { level: error, marks: <math extend="$cc"/>, quotes: [$cc, <math>] }
expectedFailures:
    cells:
        ref: "#4457"
        reason: "a math made from a conditional whose else is empty is an error (e0065), not missing with an info while no case is shown"
        fails:
            - 'after the load: q shows'
            - 'after the load: no info at "<math extend=\"$cc2\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$cc2\"/>"'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 1 (setBoolean): unexpected error doenet-e0065 at "<math extend=\"$cc2\"/>"'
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
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧||after" }]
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
    cells:
        ref: "#3881, #4730, #4742, #4745"
        reason: "an extend of a conditional, a copy of a section holding a select and a case made by copy are refused; each repeat is refused (cells-banned) by a message that quotes neither the reference nor the repeat"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<repeat extend=\"$cc\"/>" quoting ["$cc","<repeat>"]'
            - 'after the load: no error at "<repeat copy=\"$cc.r\"/>" quoting ["$cc.r","<repeat>"]'
            - 'after the load: no error at "<repeat copyWithState=\"$cc2.r\"/>" quoting ["$cc2.r","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$s.rs\"/>" quoting ["$s.rs","<repeat>"]'
            - 'after the load: no error at "<repeat copy=\"$s2[2].rt\"/>" quoting ["$s2[2].rt","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$outer[1].cc.ro\"/>" quoting ["$outer[1].cc.ro","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$outer[1].cc\"/>" quoting ["$outer[1].cc","<repeat>"]'
            - 'after the load: no error at "<repeat copyWithState=\"$sec2.ss.rq\"/>" quoting ["$sec2.ss.rq","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$ru\"/>" quoting ["$ru","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$o2[1].inner[1].ri\"/>" quoting ["$o2[1].inner[1].ri","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$c1.r1\"/>" quoting ["$c1.r1","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$s1.r1s\"/>" quoting ["$s1.r1s","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$sc.rc\"/>" quoting ["$sc.rc","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$ck.rk\"/>" quoting ["$ck.rk","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$h\"/>" quoting ["$h","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$o5[1]\"/>" quoting ["$o5[1]","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$cc.hidden\"/>" quoting ["$cc.hidden","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$s2[2].hidden\"/>" quoting ["$s2[2].hidden","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$cc.r.hidden\"/>" quoting ["$cc.r.hidden","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$sec4.ss2[2].rv\"/>" quoting ["$sec4.ss2[2].rv","<repeat>"]'
            - 'after the load: no error at "<repeat extend=\"$cc.r\"/>" quoting ["$cc.r","<repeat>"]'
            - 'after the load: unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<section name=\"sec2\" copy=\"$sec\"/>"'
            - 'after the load: unexpected error cells-uncopyable-type at "<section name=\"sec4\" copy=\"$sec3\"/>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<case copy=\"$k1\" condition=\"true\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$cc\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copy=\"$cc.r\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$cc2.r\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$s.rs\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copy=\"$s2[2].rt\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$outer[1].cc.ro\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$outer[1].cc\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat copyWithState=\"$sec2.ss.rq\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$ru\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$o2[1].inner[1].ri\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$c1.r1\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$s1.r1s\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$sc.rc\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$ck.rk\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$h\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$o5[1]\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$cc.hidden\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$s2[2].hidden\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$cc.r.hidden\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$sec4.ss2[2].rv\"/>"'
            - 'after the load: unexpected error cells-banned at "<repeat extend=\"$cc.r\"/>"'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$cc\"/>" quoting ["$cc","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat copy=\"$cc.r\"/>" quoting ["$cc.r","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat copyWithState=\"$cc2.r\"/>" quoting ["$cc2.r","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$s.rs\"/>" quoting ["$s.rs","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat copy=\"$s2[2].rt\"/>" quoting ["$s2[2].rt","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$outer[1].cc.ro\"/>" quoting ["$outer[1].cc.ro","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$outer[1].cc\"/>" quoting ["$outer[1].cc","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat copyWithState=\"$sec2.ss.rq\"/>" quoting ["$sec2.ss.rq","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$ru\"/>" quoting ["$ru","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$o2[1].inner[1].ri\"/>" quoting ["$o2[1].inner[1].ri","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$c1.r1\"/>" quoting ["$c1.r1","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$s1.r1s\"/>" quoting ["$s1.r1s","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$sc.rc\"/>" quoting ["$sc.rc","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$ck.rk\"/>" quoting ["$ck.rk","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$h\"/>" quoting ["$h","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$o5[1]\"/>" quoting ["$o5[1]","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$cc.hidden\"/>" quoting ["$cc.hidden","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$s2[2].hidden\"/>" quoting ["$s2[2].hidden","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$cc.r.hidden\"/>" quoting ["$cc.r.hidden","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$sec4.ss2[2].rv\"/>" quoting ["$sec4.ss2[2].rv","<repeat>"]'
            - 'after step 1 (setBoolean): no error at "<repeat extend=\"$cc.r\"/>" quoting ["$cc.r","<repeat>"]'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "<section name=\"sec2\" copy=\"$sec\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "<section name=\"sec4\" copy=\"$sec3\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported-attribute at "<case copy=\"$k1\" condition=\"true\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$cc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat copy=\"$cc.r\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat copyWithState=\"$cc2.r\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$s.rs\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat copy=\"$s2[2].rt\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$outer[1].cc.ro\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$outer[1].cc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat copyWithState=\"$sec2.ss.rq\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$ru\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$o2[1].inner[1].ri\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$c1.r1\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$s1.r1s\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$sc.rc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$ck.rk\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$h\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$o5[1]\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$cc.hidden\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$s2[2].hidden\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$cc.r.hidden\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$sec4.ss2[2].rv\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<repeat extend=\"$cc.r\"/>"'
            - 'after step 2 (reload): no error at "<repeat extend=\"$cc\"/>" quoting ["$cc","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat copy=\"$cc.r\"/>" quoting ["$cc.r","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat copyWithState=\"$cc2.r\"/>" quoting ["$cc2.r","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$s.rs\"/>" quoting ["$s.rs","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat copy=\"$s2[2].rt\"/>" quoting ["$s2[2].rt","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$outer[1].cc.ro\"/>" quoting ["$outer[1].cc.ro","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$outer[1].cc\"/>" quoting ["$outer[1].cc","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat copyWithState=\"$sec2.ss.rq\"/>" quoting ["$sec2.ss.rq","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$ru\"/>" quoting ["$ru","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$o2[1].inner[1].ri\"/>" quoting ["$o2[1].inner[1].ri","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$c1.r1\"/>" quoting ["$c1.r1","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$s1.r1s\"/>" quoting ["$s1.r1s","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$sc.rc\"/>" quoting ["$sc.rc","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$ck.rk\"/>" quoting ["$ck.rk","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$h\"/>" quoting ["$h","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$o5[1]\"/>" quoting ["$o5[1]","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$cc.hidden\"/>" quoting ["$cc.hidden","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$s2[2].hidden\"/>" quoting ["$s2[2].hidden","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$cc.r.hidden\"/>" quoting ["$cc.r.hidden","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$sec4.ss2[2].rv\"/>" quoting ["$sec4.ss2[2].rv","<repeat>"]'
            - 'after step 2 (reload): no error at "<repeat extend=\"$cc.r\"/>" quoting ["$cc.r","<repeat>"]'
            - 'after step 2 (reload): unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\"/>"'
            - 'after step 2 (reload): unexpected error cells-uncopyable-type at "<section name=\"sec2\" copy=\"$sec\"/>"'
            - 'after step 2 (reload): unexpected error cells-uncopyable-type at "<section name=\"sec4\" copy=\"$sec3\"/>"'
            - 'after step 2 (reload): unexpected error cells-unsupported-attribute at "<case copy=\"$k1\" condition=\"true\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$cc\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat copy=\"$cc.r\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat copyWithState=\"$cc2.r\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$s.rs\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat copy=\"$s2[2].rt\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$outer[1].cc.ro\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$outer[1].cc\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat copyWithState=\"$sec2.ss.rq\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$ru\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$o2[1].inner[1].ri\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$c1.r1\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$s1.r1s\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$sc.rc\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$ck.rk\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$h\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$o5[1]\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$cc.hidden\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$s2[2].hidden\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$cc.r.hidden\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$sec4.ss2[2].rv\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<repeat extend=\"$cc.r\"/>"'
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
expectedFailures:
    cells:
        ref: "#3881, #4742, #4743"
        reason: "a sort, a shuffle, a sequence or a chooser made from what a branch shows is no error and shows another list; a collect made so is cells-bad-collect, a conditional made so is refused, and a copy of a section holding a select is refused"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<collect extend=\"$ca.c\"/>" quoting ["$ca.c","<collect>"]'
            - 'after the load: no error at "<sort extend=\"$cb.c\"/>" quoting ["$cb.c","<sort>"]'
            - 'after the load: no error at "<shuffle extend=\"$cd.c\"/>" quoting ["$cd.c","<shuffle>"]'
            - 'after the load: no error at "<conditionalContent extend=\"$ce.c\"/>" quoting ["$ce.c","<conditionalContent>"]'
            - 'after the load: no error at "<sequence extend=\"$cf.c\"/>" quoting ["$cf.c","<sequence>"]'
            - 'after the load: no error at "<selectFromSequence extend=\"$cg.c\"/>" quoting ["$cg.c","<selectFromSequence>"]'
            - 'after the load: no error at "<sequence extend=\"$cf\"/>" quoting ["$cf","<sequence>"]'
            - 'after the load: no error at "<sequence extend=\"$outer[1].cc\"/>" quoting ["$outer[1].cc","<sequence>"]'
            - 'after the load: no error at "<sequence extend=\"$sec2.s\"/>" quoting ["$sec2.s","<sequence>"]'
            - 'after the load: no error at "<selectFromSequence extend=\"$o3[1].s\"/>" quoting ["$o3[1].s","<selectFromSequence>"]'
            - 'after the load: unexpected error cells-uncopyable-type at "<section name=\"sec2\" copy=\"$sec\"/>"'
            - 'after the load: unexpected error cells-bad-collect at "<collect extend=\"$ca.c\"/>"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent extend=\"$ce.c\"/>"'
            - 'after the load: unexpected error cells-unknown-prop at "$sec2.s"'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 1 (setBoolean): no error at "<collect extend=\"$ca.c\"/>" quoting ["$ca.c","<collect>"]'
            - 'after step 1 (setBoolean): no error at "<sort extend=\"$cb.c\"/>" quoting ["$cb.c","<sort>"]'
            - 'after step 1 (setBoolean): no error at "<shuffle extend=\"$cd.c\"/>" quoting ["$cd.c","<shuffle>"]'
            - 'after step 1 (setBoolean): no error at "<conditionalContent extend=\"$ce.c\"/>" quoting ["$ce.c","<conditionalContent>"]'
            - 'after step 1 (setBoolean): no error at "<sequence extend=\"$cf.c\"/>" quoting ["$cf.c","<sequence>"]'
            - 'after step 1 (setBoolean): no error at "<selectFromSequence extend=\"$cg.c\"/>" quoting ["$cg.c","<selectFromSequence>"]'
            - 'after step 1 (setBoolean): no error at "<sequence extend=\"$cf\"/>" quoting ["$cf","<sequence>"]'
            - 'after step 1 (setBoolean): no error at "<sequence extend=\"$outer[1].cc\"/>" quoting ["$outer[1].cc","<sequence>"]'
            - 'after step 1 (setBoolean): no error at "<sequence extend=\"$sec2.s\"/>" quoting ["$sec2.s","<sequence>"]'
            - 'after step 1 (setBoolean): no error at "<selectFromSequence extend=\"$o3[1].s\"/>" quoting ["$o3[1].s","<selectFromSequence>"]'
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "<section name=\"sec2\" copy=\"$sec\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-bad-collect at "<collect extend=\"$ca.c\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "<conditionalContent extend=\"$ce.c\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$sec2.s"'
            - 'after step 2 (reload): q shows'
            - 'after step 2 (reload): no error at "<collect extend=\"$ca.c\"/>" quoting ["$ca.c","<collect>"]'
            - 'after step 2 (reload): no error at "<sort extend=\"$cb.c\"/>" quoting ["$cb.c","<sort>"]'
            - 'after step 2 (reload): no error at "<shuffle extend=\"$cd.c\"/>" quoting ["$cd.c","<shuffle>"]'
            - 'after step 2 (reload): no error at "<conditionalContent extend=\"$ce.c\"/>" quoting ["$ce.c","<conditionalContent>"]'
            - 'after step 2 (reload): no error at "<sequence extend=\"$cf.c\"/>" quoting ["$cf.c","<sequence>"]'
            - 'after step 2 (reload): no error at "<selectFromSequence extend=\"$cg.c\"/>" quoting ["$cg.c","<selectFromSequence>"]'
            - 'after step 2 (reload): no error at "<sequence extend=\"$cf\"/>" quoting ["$cf","<sequence>"]'
            - 'after step 2 (reload): no error at "<sequence extend=\"$outer[1].cc\"/>" quoting ["$outer[1].cc","<sequence>"]'
            - 'after step 2 (reload): no error at "<sequence extend=\"$sec2.s\"/>" quoting ["$sec2.s","<sequence>"]'
            - 'after step 2 (reload): no error at "<selectFromSequence extend=\"$o3[1].s\"/>" quoting ["$o3[1].s","<selectFromSequence>"]'
            - 'after step 2 (reload): unexpected error cells-uncopyable-type at "<section name=\"sec2\" copy=\"$sec\"/>"'
            - 'after step 2 (reload): unexpected error cells-bad-collect at "<collect extend=\"$ca.c\"/>"'
            - 'after step 2 (reload): unexpected error cells-banned at "<conditionalContent extend=\"$ce.c\"/>"'
            - 'after step 2 (reload): unexpected error cells-unknown-prop at "$sec2.s"'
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
| `<section name="s"><title>Old</title><p>This section: $s.title</p></section><section extend="$s"><title>New</title></section>` | shows `This section: Old This section: New` |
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
expect: { shows: "This section: Old This section: New" }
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
expectedFailures:
    cells:
        ref: "#4334"
        reason: "the extend leaves out its conditionalContent: no button is drawn, and grp2.cc.uv names nothing"
        fails:
            - "after the load: shows"
            - 'after step 1 (click): Error: "grp2.cc.uv" does not resolve'
            - 'after the load: unexpected error cells-unsupported at "<group extend=\"$grp\" name=\"grp2\"/>'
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
expect: { shows: "[1] [answer] [1] [answer]" }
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
```

```yaml case
name: an extend of a repeat of answers, and an extend of what holds that extend, share their state, right and wrong, through a reload
doenetML: |
    <div name="d1"><mathInput name="n" prefill="1"/><repeatForSequence valueName="v" length="$n" name="r"><answer name="ans">2$v</answer></repeatForSequence></div>
    <div name="d2"><repeatForSequence extend="$d1.r" name="r"/></div>
    <div name="d3" extend="$d2"/>
expect: { shows: "[1] [answer] [answer] [answer]" }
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
    cells:
        ref: "#3015"
        reason: "an extend of what holds an extend of the repeat is refused, and the extend's answer has no input: typing into it throws"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "<div name=\"d3\" extend=\"$d2\"/>"'
            - 'after step 1 (typeMath): Error: the answer "d2.r[1].ans" has no input'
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
expectedFailures:
    cells:
        ref: "#3472"
        reason: "an extend keeps the source's reading, whatever splitSymbols it writes"
        fails:
            - "after the load: shows"
```

```yaml case
name: functionSymbols and splitSymbols written on an extend of a math that writes neither
doenetML: <setup><math name="m">f(x)+h(x)</math><math name="w">xyz</math></setup><p><math extend="$m" functionSymbols="h"/>|<math extend="$w" splitSymbols="false"/></p>
expect: { shows: 'f x + h(x)|\operatorname{xyz}' }
expectedFailures:
    cells:
        ref: "#3472"
        reason: "an extend keeps the source's reading, whatever it writes"
        fails:
            - "after the load: shows"
```

```yaml case
name: simplify written on an extend of a math's value
principle: REFERENCES-1.5
doenetML: <setup><math name="m">x+x</math></setup><p><math extend="$m.value"/>|<math extend="$m.value" simplify/></p>
expect: { shows: "x + x|2 x" }
expectedFailures:
    cells:
        ref: "#4316"
        reason: "the simplify written on it does nothing"
        fails:
            - "after the load: shows"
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
