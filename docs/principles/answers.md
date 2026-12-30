# Answers

An answer's responses, its type, its credit, and when submission stops.

Part of the [DoenetML principles](README.md). `ANSWERS-1.n` are Tier 1, author guarantees;
`ANSWERS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core
and the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a
blank. An answer shows nothing in a result: what it holds is reached
through its properties (`$a.creditAchieved`). "Type `x` in `mi`" is a reader entering `x` in the
input `mi`, and "submit `a`" is a reader clicking the check-work button of the answer `a`. A
diagnostic is given by its level and the text it marks; its code is today's (DIAGNOSTICS' Tier 3
note).

---

### ANSWERS-1.1: credit records the last submission; it is not a live grade

**Rule.** An answer's credit is set when a reader submits it, from the responses and the awards as
they are at that moment, and changes only at the next submission. If what is correct changes
afterwards (a value an award compares with, a reload, a reload into an edited document), the
recorded credit stays; only "just submitted" turns false. An answer that submits itself (a
`<answer type="videoWatched">`, each time a watched segment is recorded) follows the same rule:
credit saved before a change to how watching is counted isn't re-graded on reload, and catches up
at its next submission.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="m" prefill="x"/><answer name="a"><mathInput name="mi"/><award><when>$mi = $m</when></award></answer><p>$a.creditAchieved $a.justSubmitted</p>` | shows `0 false`. Type `x` in `mi`, submit `a`: `1 true`. Type `y` in `m`: `1 false`. A reload: `1 false` |

**Exceptions.** What a submission compares, and when it earns nothing: ANSWERS-1.3, ANSWERS-1.9.
When submission stops: ANSWERS-1.4.

**Why.** Gradebooks rely on it: a student's recorded score doesn't move when no one has submitted.

**Related.** ANSWERS-1.4, ANSWERS-1.9, SAVING-2.1.

**Status.** Known violations: #2581 (an HTML5 `<video source>` records no viewing, so its
`videoWatched` answer can never give credit).

**Cases.**

```yaml case
name: credit stays after what is correct changes, and through a reload
doenetML: <mathInput name="m" prefill="x"/><answer name="a"><mathInput name="mi"/><award><when>$mi = $m</when></award></answer><p>$a.creditAchieved $a.justSubmitted</p>
expect: { shows: "[x] [answer] 0 false" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[x] [answer] 0 false" }
    - do: submit
      name: a
      expect: { shows: "[x] [answer] 1 true" }
    - do: typeMath
      name: m
      value: y
      expect: { shows: "[y] [answer] 1 false" }
    - do: reload
      expect: { shows: "[y] [answer] 1 false" }
```

```yaml case
name: a value from the case a condition shows now is what is correct at the submission
doenetML: |
    <booleanInput name="pos"/>
    <answer name="a"><mathInput name="x" /><award><when>$x = <math><conditionalContent condition="$pos">x > 0</conditionalContent><conditionalContent condition="not $pos">x &lt; 0</conditionalContent></math></when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[false] [answer] 0" }
steps:
    - { do: typeMath, name: x, value: "x>0", expect: {} }
    - { do: submit, name: a, expect: { shows: "[false] [answer] 0" } }
    - { do: setBoolean, name: pos, value: true, expect: { shows: "[true] [answer] 0" } }
    - { do: submit, name: a, expect: { shows: "[true] [answer] 1" } }
    - { do: setBoolean, name: pos, value: false, expect: { shows: "[false] [answer] 1" } }
```

```yaml case
name: a text from the case a condition shows now is what is correct at the submission
doenetML: |
    <mathInput name="m" />
    <answer name="a"><textInput name="t"/><award><when>$t = <text><conditionalContent condition="abs($m) &lt; 1">stable</conditionalContent><conditionalContent condition="abs($m) > 1">unstable</conditionalContent></text></when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: typeText, name: t, value: unstable, expect: {} }
    - { do: submit, name: a, expect: { shows: "[] [answer] 0" } }
    - { do: typeMath, name: m, value: "3", expect: { shows: "[3] [answer] 0" } }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 1" } }
    - { do: typeMath, name: m, value: "1/3", expect: { shows: "[1/3] [answer] 1" } }
    - { do: submit, name: a, expect: { shows: "[1/3] [answer] 0" } }
```

```yaml case
name: a value a select picks is what an award compares with
doenetML: |
    <select name="c">30</select> <mathInput name="userAns" />
    <answer name="ans"><award><when>$userAns = $c</when></award></answer><p>$ans.creditAchieved</p>
expect: { shows: "30 [] [answer] 0" }
steps:
    - { do: typeMath, name: userAns, value: "30", expect: {} }
    - { do: submit, name: ans, expect: { shows: "30 [30] [answer] 1" } }
```

```yaml case
name: a text the case shown now gives is what a chosen choice is compared with at the submission
doenetML: |
    <mathInput name="m" />
    <answer name="a"><choiceInput name="ci"><choice>stable</choice><choice>unstable</choice></choiceInput>
    <award><when>$ci.selectedValue = <text><conditionalContent condition="abs($m) &lt; 1">stable</conditionalContent><conditionalContent condition="abs($m) > 1">unstable</conditionalContent></text></when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: choose, name: ci, text: unstable, expect: {} }
    - { do: submit, name: a, expect: { shows: "[] [answer] 0" } }
    - { do: typeMath, name: m, value: "3", expect: { shows: "[3] [answer] 0" } }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 1" } }
    - { do: choose, name: ci, text: stable, expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 0" } }
    - { do: typeMath, name: m, value: "-0.8", expect: { shows: "[-0.8] [answer] 0" } }
    - { do: submit, name: a, expect: { shows: "[-0.8] [answer] 1" } }
    - { do: choose, name: ci, text: unstable, expect: {} }
    - { do: submit, name: a, expect: { shows: "[-0.8] [answer] 0" } }
```

```yaml case
name: a choice made outside the answer decides what is correct at the submission
doenetML: |
    <choiceInput name="c"><choice>positive</choice><choice>negative</choice></choiceInput>
    <answer name="a"><mathInput name="x" /><award><when>$x = <math><conditionalContent condition="$c = positive">x > 0</conditionalContent><conditionalContent condition="$c = negative">x &lt; 0</conditionalContent></math></when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: typeMath, name: x, value: "x>0", expect: {} }
    - { do: submit, name: a, expect: { shows: "[] [answer] 0" } }
    - { do: choose, name: c, text: positive, expect: { shows: "[positive] [answer] 0" } }
    - { do: submit, name: a, expect: { shows: "[positive] [answer] 1" } }
    - { do: choose, name: c, text: negative, expect: { shows: "[negative] [answer] 1" } }
    - { do: submit, name: a, expect: { shows: "[negative] [answer] 0" } }
    - { do: typeMath, name: x, value: "x<0", expect: {} }
    - { do: submit, name: a, expect: { shows: "[negative] [answer] 1" } }
```

### ANSWERS-1.2: an answer's responses are its inputs, reached by name

**Rule.** An answer's responses are the inputs written in it, wherever something inside the answer
shows them (a `<repeat>`, a case), and the inputs written elsewhere with `forAnswer` naming it.
They are recorded when the reader submits. `$a.submittedResponses` (and `$a.currentResponses`,
which works alike for what is entered now) holds them, each reached by the path that reaches its
input, resolved as a reference is: `$a.submittedResponses.mi` for `<mathInput name="mi">`,
`$a.submittedResponses.r[2].ri` for an input in a repeat `r`. A response with several values (a
`<choiceInput selectMultiple>`) is one response holding a list.
- **An answer with one response:** `$a.submittedResponse` is that response, and so are
  `$a.submittedResponses` and a bare `$a`.
- **With several responses:** `$a.submittedResponse` is an error at load that suggests naming the
  input. An index right after the record (`$a.submittedResponses[2]`) is an error at load: name
  the input instead.
- **Before the first submission,** every response is a blank, `＿`, in every form: `$a`,
  `$a.submittedResponse`, and each field, a response holding a list among them. A boolean response
  is one too: a boolean value is never blank (VALUES-1.3), but a response not yet submitted is
  missing, so it is `＿`, and a `<boolean>` made from it is `false`. Once submitted, a
  list response holding nothing shows nothing (VALUES-1.2). A response whose input has no name, beside another
  response, can't be reached by name: name the input.
- **`$a.numResponses`** is how many responses the answer has (ANSWERS-2.1), the same before a
  submission and after.
- **An input is one response,** however many ways it is named: written in the answer or naming it
  with `forAnswer`, and named in an award's `referencesAreResponses` too, it is still one response.
- A host is sent each submission's responses, each with the path of its input.

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>` | shows `＿ 0`. Type `x` in `mi`, submit `a`: `x 1` |
| the same answer, with `<p>$a</p>` | shows `＿`. Type `x` in `mi`, submit `a`: `x` |
| `<answer name="b"><booleanInput name="bi"/><award><when>$bi</when></award></answer><p>$b.submittedResponse <boolean extend="$b.submittedResponse"/></p>` | shows `＿ false`. Check `bi`, submit `b`: `true true` |
| `<mathInput name="mi" forAnswer="$a"/><answer name="a"><mathInput name="mj"/><award><when>$mi = x and $mj = y</when></award></answer><p>$a.numResponses</p>` | shows `[] 2`, and `2` after a submission |
| `<mathInput name="mi" forAnswer="$a"/><answer name="a"><award><when>$mi = x</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>` | shows `[] ＿ 0`. Type `x` in `mi`, submit `a`: `[x] x 1` |
| `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hello</when></award></answer><p>$a.submittedResponses.mi $a.submittedResponses.ti</p>` | shows `＿ ＿`. Type `x` in `mi` and `hello` in `ti`, submit `a`: `x hello` |
| `<answer name="a"><repeatForSequence name="r" from="1" to="2"><mathInput name="ri"/></repeatForSequence><award><when>$r[1].ri = x and $r[2].ri = y</when></award></answer><p>$a.submittedResponses.r[2].ri $a.creditAchieved</p>` | shows `＿ 0`. Type `x` and `y` in the two inputs, submit `a`: `y 1` |
| `<answer name="a"><mathInput name="m1"/><mathInput name="m2"/><award><when>$m1 = x and $m2 = y</when></award></answer><p>$a.submittedResponse</p>` | an error at `$a.submittedResponse` (today `e0102`), an error box in its place |
| the same answer, with `<p>$a.submittedResponses[1]</p>` | an error at `$a.submittedResponses[1]` (today `w0188` at error level), an error box in its place |

**Exceptions.** What a bare `$a`, or the whole record, gives for an answer with several responses (in what order, and whether a `<list>` can be made from it),
and what the record is: open, #3192. An answer with no inputs: ANSWERS-2.1. Each response's type:
TYPES-2.2.

**Related.** ANSWERS-2.1, TYPES-2.2, NAMES-1.2, REFERENCES-1.3, LISTS-2.4, VALUES-1.2, VALUES-1.3.

**Status.** Known violations: #2756 (an input in a repeat or case in the answer isn't a response,
and the fields of an extended or copied answer with content of its own name nothing), #4330 (the
JavaScript core: before the first submission, the record of one response shows nothing, and a
boolean response `false`), #4383 (the JavaScript core: an input named also by
`referencesAreResponses`, or read twice by the awards, counts twice), #4482 (the JavaScript core: an
input's name is no error when the response is its entry), #3886 (the JavaScript core: an error in
the reference of an `extend` is marked at the tag), #5234 (both cores: a warning, or nothing, where
the diagnostic is an error at the attribute), #5182 (the cells core: a bare `$a` of a choice answer
isn't its response), #5663 and #5670 (the JavaScript core: a list in a `<considerAsResponses>` is a
response for each entry, and a sequence there makes `submittedResponse` an error). Open: #3192.
`numResponses`, a boolean response before a submission, and an input as one response: decided on
#3250.

**Cases.**

```yaml case
name: the one response, before and after a submission
doenetML: <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[answer] ＿ 0" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] ＿ 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] x 1" }
```

```yaml case
name: a bare $a of an answer with one response is the response
doenetML: <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a</p>
expect: { shows: "[answer] ＿" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] ＿" }
    - do: submit
      name: a
      expect: { shows: "[answer] x" }
```

```yaml case
name: before the first submission, the record of one response is a blank, and so is an answer made into a math or a text; made into a boolean it is false
doenetML: |
    <answer name="x"><mathInput name="mi"/>x</answer>
    <answer name="hello" type="text"><textInput name="ti"/>hello</answer>
    <answer name="b" type="boolean"><booleanInput name="bi"/>true</answer>
    <p name="pm">$x.submittedResponses <math extend="$x" /></p>
    <p name="pt">$hello.submittedResponses|<text extend="$hello" />|</p>
    <p name="pb"><boolean extend="$b" /></p>
expect: { showsOf: [{ name: pm, shows: "＿ ＿" }, { name: pt, shows: "＿|＿|" }, { name: pb, shows: "false" }] }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: typeText, name: ti, value: hello, expect: {} }
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: pm, shows: "＿ ＿" }, { name: pt, shows: "＿|＿|" }, { name: pb, shows: "false" }] } }
    - { do: submit, name: x, expect: {} }
    - { do: submit, name: hello, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: pm, shows: "x x" }, { name: pt, shows: "hello|hello|" }, { name: pb, shows: "true" }] } }
expectedFailures:
    js:
        ref: "#4330"
        reason: "the record of one response, and a text made from a text answer, show nothing before the first submission"
        fails:
            - "after the load: pm shows"
            - "after the load: pt shows"
            - "after step 3 (setBoolean): pm shows"
            - "after step 3 (setBoolean): pt shows"
```

```yaml case
name: before the first submission, a boolean response is a blank, and a boolean made from it is false
doenetML: |
    <answer name="b"><booleanInput name="bi"/><award><when>$bi</when></award></answer>
    <p name="p">$b.submittedResponse|$b.submittedResponses|$b.submittedResponses.bi|<boolean extend="$b.submittedResponse" />|<boolean extend="$b" /></p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿|false|false" }] }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: p, shows: "＿|＿|＿|false|false" }] } }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "true|true|true|true|true" }] } }
    - { do: setBoolean, name: bi, value: false, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "false|false|false|false|false" }] } }
expectedFailures:
    js:
        ref: "#4330"
        reason: "before the first submission, a boolean response shows false, and the record of it nothing"
        fails:
            - "after the load: p shows"
            - "after step 1 (setBoolean): p shows"
```

```yaml case
name: a forAnswer input is a response
doenetML: <mathInput name="mi" forAnswer="$a"/><answer name="a"><award><when>$mi = x</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[] [answer] ＿ 0" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[x] [answer] ＿ 0" }
    - do: submit
      name: a
      expect: { shows: "[x] [answer] x 1" }
```

```yaml case
name: numResponses is how many responses an answer has, the same before a submission and after
doenetML: |
    <answer name="o"><mathInput name="oi"/><award><when>$oi = x</when></award></answer>
    <answer name="w"><mathInput name="wm"/><textInput name="wt"/><award><when>$wm = x and $wt = hello</when></award></answer>
    <mathInput name="f1" forAnswer="$f" /> <mathInput name="f2" forAnswer="$f" />
    <answer name="f"><award><when>$f1 = x and $f2 = y</when></award></answer>
    <answer name="d"><mathInput name="d1" forAnswer="$d" /><mathInput name="d2" forAnswer="$d" /><award><when>$d1 = x and $d2 = y</when></award></answer>
    <mathInput name="r1" forAnswer="$r" /> <mathInput name="r2" />
    <answer name="r"><award referencesAreResponses="$r2"><when>$r1 = x and $r2 = y</when></award></answer>
    <mathInput name="v1" forAnswer="$m" /> <mathInput name="v2" forAnswer="$v" />
    <math name="m">x</math>
    <answer name="v"><award><when>$v1 = x and $v2 = y</when></award></answer>
    <booleanInput name="bi" />
    <conditionalContent name="cc">
      <case condition="$bi"><mathInput name="c1" forAnswer="$c" /><mathInput name="c2" forAnswer="$c" /></case>
      <else><mathInput name="c1" forAnswer="$c" prefill="u" /><mathInput name="c2" forAnswer="$c" prefill="v" /></else>
    </conditionalContent>
    <answer name="c"><award><when>$cc.c1 = u and $cc.c2 = v</when></award></answer>
    <p name="n">$o.numResponses $w.numResponses $f.numResponses $d.numResponses $r.numResponses $v.numResponses $c.numResponses</p>
expect:
    showsOf: [{ name: n, shows: "1 2 2 2 2 1 2" }]
    diagnostics:
        - { level: error, marks: 'forAnswer="$m"' }
steps:
    - { do: typeMath, name: oi, value: x, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: submit, name: o, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: typeMath, name: wm, value: x, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: submit, name: w, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: typeMath, name: f1, value: x, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: submit, name: f, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: typeMath, name: d1, value: x, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: submit, name: d, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: typeMath, name: r2, value: y, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: submit, name: r, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: typeMath, name: v2, value: y, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: submit, name: v, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - { do: submit, name: c, expect: { diagnostics: [{ level: error, marks: 'forAnswer="$m"' }] } }
    - do: setBoolean
      name: bi
      value: true
      expect:
          showsOf: [{ name: n, shows: "1 2 2 2 2 1 2" }]
          diagnostics:
              - { level: error, marks: 'forAnswer="$m"' }
    - do: submit
      name: c
      expect:
          showsOf: [{ name: n, shows: "1 2 2 2 2 1 2" }]
          diagnostics:
              - { level: error, marks: 'forAnswer="$m"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "forAnswer=\"$m\""'
            - 'unexpected warning doenet-w0270 at "forAnswer=\"$m\""'
    cells:
        ref: "#5234"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "forAnswer=\"$m\""'
            - 'unexpected warning doenet-w0270 at "forAnswer=\"$m\""'
```

```yaml case
name: an input named also by referencesAreResponses is one response
doenetML: |
    <mathInput name="r1" forAnswer="$r" />
    <answer name="r"><award referencesAreResponses="$r1"><when>$r1 = x</when></award></answer>
    <answer name="a"><mathInput name="mi"/><award referencesAreResponses="$mi"><when>$mi = x</when></award><award referencesAreResponses="$mi" credit="0.5"><when>$mi = y</when></award></answer>
    <p name="n">$r.numResponses $a.numResponses</p>
    <p name="s">$r.submittedResponse | $a.submittedResponse</p>
expect:
    showsOf: [{ name: n, shows: "1 1" }, { name: s, shows: "＿ | ＿" }]
steps:
    - { do: typeMath, name: r1, value: x, expect: {} }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: r, expect: { showsOf: [{ name: s, shows: "x | ＿" }] } }
    - do: submit
      name: a
      expect: { showsOf: [{ name: n, shows: "1 1" }, { name: s, shows: "x | y" }] }
expectedFailures:
    js:
        ref: "#4383"
        reason: "the input is counted once for each way it is named"
        fails:
            - "after the load: n shows"
            - "after the load: s shows"
            - 'unexpected error doenet-e0102 at "$r.submittedResponse"'
            - 'unexpected error doenet-e0102 at "$a.submittedResponse"'
            - "after step 3 (submit): s shows"
            - "after step 4 (submit): n shows"
            - "after step 4 (submit): s shows"
```

```yaml case
name: each response is reached by its input's name
doenetML: <answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hello</when></award></answer><p>$a.submittedResponses.mi $a.submittedResponses.ti</p>
expect: { shows: "[answer] ＿ ＿" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] ＿ ＿" }
    - do: typeText
      name: ti
      value: hello
      expect: { shows: "[answer] ＿ ＿" }
    - do: submit
      name: a
      expect: { shows: "[answer] x hello" }
```

```yaml case
name: an input in a repeat in the answer is a response, reached by its path
doenetML: <answer name="a"><repeatForSequence name="r" from="1" to="2"><mathInput name="ri"/></repeatForSequence><award><when>$r[1].ri = x and $r[2].ri = y</when></award></answer><p>$a.submittedResponses.r[2].ri $a.creditAchieved</p>
expect: { shows: "[answer] ＿ 0" }
steps:
    - do: typeMath
      name: r[1].ri
      value: x
      expect: { shows: "[answer] ＿ 0" }
    - do: typeMath
      name: r[2].ri
      value: y
      expect: { shows: "[answer] ＿ 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] y 1" }
expectedFailures:
    js:
        ref: "#2756"
        reason: "an input in a repeat in the answer is not a response: its field reads ＿ and the answer earns nothing"
        fails:
            - "after step 3 (submit): shows"
```

```yaml case
name: the singular with several responses is an error
doenetML: <answer name="a"><mathInput name="m1"/><mathInput name="m2"/><award><when>$m1 = x and $m2 = y</when></award></answer><p>$a.submittedResponse</p>
expect:
    shows: "[answer] ⟦e0102⟧"
    diagnostics:
        - { level: error, marks: $a.submittedResponse, code: doenet-e0102 }
```

```yaml case
name: an index right after the record is an error
doenetML: <answer name="a"><mathInput name="m1"/><mathInput name="m2"/><award><when>$m1 = x and $m2 = y</when></award></answer><p>$a.submittedResponses[1]</p>
expect:
    shows: "[answer] ⟦w0188⟧"
    diagnostics:
        - { level: error, marks: "$a.submittedResponses[1]", code: doenet-w0188 }
```

```yaml case
name: an index right after the record is an error made into a tag, on the current record, and for an input with no name
doenetML: |
    <answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hi</when></award></answer>
    <p>$a.currentResponses[2]</p>
    <answer name="b"><mathInput/><mathInput name="n"/><award><when>true</when></award></answer><p>$b.currentResponses[1]</p>
expect:
    shows: "[answer] ⟦w0188⟧ [answer] ⟦w0188⟧"
    diagnostics:
        - { level: error, marks: "$a.currentResponses[2]", code: doenet-w0188 }
        - { level: error, marks: "$b.currentResponses[1]", code: doenet-w0188 }
steps:
    - do: load
      doenetML: |
          <answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hi</when></award></answer>
          <p><math extend="$a.submittedResponses[1]"/></p>
      expect:
          shows: "[answer] ＿ ⟦w0188⟧"
          diagnostics:
              - { level: error, marks: "$a.submittedResponses[1]", code: doenet-w0188 }
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "a box in place of the math, not the math as `＿` with its box after it, and the error is marked at the tag"
        fails:
            - "after step 1 (load): shows"
            - 'after step 1 (load): no error at "$a.submittedResponses[1]"'
            - 'after step 1 (load): unexpected error doenet-w0188 at "<math extend=\"$a.submittedResponses[1]\"/>"'
```

```yaml case
name: a name two responses share is reached by its path, and alone is an error
doenetML: |
    <section name="sec1"><mathInput name="m"/></section><section name="sec2"><mathInput name="m"/></section>
    <answer name="a"><award><when>$sec1.m = 1 and $sec2.m = 2</when></award></answer>
    <p>$a.currentResponses.sec1.m $a.submittedResponses.sec2.m</p><p>$a.currentResponses.m</p>
expect:
    shows: "[] [] [answer] ＿ ＿ ⟦e0101⟧"
    diagnostics: [{ level: error, marks: $a.currentResponses.m, code: doenet-e0101 }]
steps:
    - { do: typeMath, name: sec1.m, value: "1", expect: { diagnostics: [{ level: error, marks: $a.currentResponses.m }] } }
    - { do: typeMath, name: sec2.m, value: "2", expect: { diagnostics: [{ level: error, marks: $a.currentResponses.m }] } }
    - { do: submit, name: a, expect: { shows: "[1] [2] [answer] 1 2 ⟦e0101⟧", diagnostics: [{ level: error, marks: $a.currentResponses.m }] } }
```

```yaml case
name: what is no response of the answer is no field, and a response of one value has no entry
doenetML: |
    <mathInput name="other"/>
    <answer name="a"><mathInput name="mi"/><choiceInput name="ci"><choice>x</choice><choice>y</choice></choiceInput><award><when>$mi = 1</when></award></answer>
    <p>$a.currentResponses.other</p><p>$a.currentResponses.mi.value</p><p>$a.currentResponses.nothing</p><p>$a.currentResponses.ci[2]</p>
expect:
    shows: "[] [answer] ⟦e0101⟧ ⟦e0101⟧ ⟦e0101⟧ ⟦e0101⟧"
    diagnostics:
        - { level: error, marks: $a.currentResponses.other, code: doenet-e0101 }
        - { level: error, marks: $a.currentResponses.mi.value, code: doenet-e0101 }
        - { level: error, marks: $a.currentResponses.nothing, code: doenet-e0101 }
        - { level: error, marks: "$a.currentResponses.ci[2]", code: doenet-e0101 }
```

```yaml case
name: "with an entry of a list input as the response, the input's name is no field, as an index that names none is no entry"
doenetML: |
    <text name="t">a b</text><mathInput name="mi" list prefill="3"/>
    <answer name="a"><considerAsResponses>$mi[1] <repeat for="$t" valueName="v" type="text">$v</repeat></considerAsResponses><award><when>true</when></award></answer>
    <answer name="b"><considerAsResponses>$mi[1]</considerAsResponses><award><when>true</when></award></answer>
    <p>$a.currentResponses.mi</p><p>$a.submittedResponses.mi</p><p>$b.currentResponses.mi</p><p name="p">$b.currentResponse</p>
expect:
    shows: "a b [3] [answer] [answer] ⟦e0101⟧ ⟦e0101⟧ ⟦e0101⟧ 3"
    diagnostics: &entryNotField
        - { level: error, marks: $a.currentResponses.mi, code: doenet-e0101 }
        - { level: error, marks: $a.submittedResponses.mi, code: doenet-e0101 }
        - { level: error, marks: $b.currentResponses.mi, code: doenet-e0101 }
        - { level: info, marks: '$mi[1]' }
        - { level: info, marks: '$mi[1]' }
steps:
    - { do: submit, name: a, expect: { diagnostics: *entryNotField } }
expectedFailures:
    js:
        ref: "#4482, #3949"
        reason: "the input's name reads nothing, with no error; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'no error at "$a.currentResponses.mi"'
            - 'no error at "$a.submittedResponses.mi"'
            - 'no error at "$b.currentResponses.mi"'
            - 'no info at "$mi[1]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$mi[1]"'
```

```yaml case
name: a list input is one field holding a list, with its entries
doenetML: |
    <answer name="a"><mathInput name="mi" list/><award><when>true</when></award></answer>
    <p>$a.submittedResponses.mi | $a.submittedResponse | $a.submittedResponses.mi[2]</p>
expect: { shows: "[answer] ＿ | ＿ | ＿", diagnostics: [{ level: info, marks: '$a.submittedResponses.mi[2]' }] }
steps:
    - { do: typeMath, name: a, value: "1,2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1, 2 | 1, 2 | 2" } }
expectedFailures:
    js:
        ref: "#3747, #3949"
        reason: "the list response shows nothing before the first submission; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'no info at "$a.submittedResponses.mi[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$a.submittedResponses.mi[2]"'
```

```yaml case
name: a list response is a blank before the first submission, and holds nothing once submitted empty
doenetML: |
    <answer name="a" matchBlanks><mathInput name="mi" list/><choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice></choiceInput><award><when>true</when></award></answer>
    <p>[$a.submittedResponses.mi] [$a.submittedResponses.ci]</p>
expect: { shows: "[answer] [＿] [＿]" }
steps:
    - { do: submit, name: a, expect: { shows: "[answer] [] []" } }
expectedFailures:
    js:
        ref: "#3747"
        reason: "the list responses show nothing before the first submission"
        fails:
            - "after the load: shows"
```

```yaml case
name: a list input of one entry, or none, recorded through considerAsResponses
doenetML: |
    <mathInput name="mi" list/><answer name="a"><considerAsResponses>$mi</considerAsResponses><award><when>true</when></award></answer>
    <p>$a.currentResponses.mi | $a.submittedResponses.mi | $a.currentResponse</p>
expect: {}
steps:
    - { do: typeMath, name: mi, value: "3", expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 3 | 3 | 3" } }
    - { do: typeMath, name: mi, value: "3,4", expect: {} }
    - { do: submit, name: a, expect: { shows: "[3,4] [answer] 3, 4 | 3, 4 | 3, 4" } }
    - { do: typeMath, name: mi, value: "", expect: {} }
    - { do: submit, name: a, expect: { shows: "[] [answer] | |" } }
```

```yaml case
name: a list input of one entry read whole, beside responses typed only as the document runs, is one field holding a list
doenetML: |
    <text name="t">a b</text><mathInput name="mi" list prefill="3"/>
    <answer name="a"><considerAsResponses>$mi <repeat for="$t" valueName="v" type="text">$v</repeat></considerAsResponses><award><when>true</when></award></answer>
    <p name="p">$a.currentResponses.mi | $a.submittedResponses.mi | $a.currentResponses.mi[1]</p>
expect: { diagnostics: [{ level: info, marks: '$a.currentResponses.mi[1]' }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "3 | 3 | 3" }] } }
    - { do: typeMath, name: mi, value: "3,4", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "3, 4 | 3, 4 | 3" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$a.currentResponses.mi[1]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$a.currentResponses.mi[1]"'
```

```yaml case
name: the singular and the record of one response are that response, and a name by position is an error
doenetML: |
    <answer name="one"><mathInput name="m1"/><award><when>$m1 = 1</when></award></answer>
    <p>$one.currentResponse $one.currentResponses</p><p>$one.submittedResponse1</p>
expect:
    shows: "[answer] ＿ ＿ ⟦e0102⟧"
    diagnostics: [{ level: error, marks: $one.submittedResponse1, code: doenet-e0102 }]
steps:
    - { do: typeMath, name: m1, value: "5", expect: { shows: "[answer] 5 5 ⟦e0102⟧", diagnostics: [{ level: error, marks: $one.submittedResponse1 }] } }
```

```yaml case
name: a name by position in an award of its own answer is that error, not a cycle
doenetML: <answer name="two"><mathInput name="m2"/><award><when>$two.currentResponse1 = 5</when></award></answer><p>end</p>
expect:
    shows: "[answer] ⟦e0102⟧ end"
    diagnostics:
        - { level: error, marks: $two.currentResponse1, code: doenet-e0102 }
expectedFailures:
    js:
        ref: "#3685"
        reason: "the error is given, but the answer isn't drawn as an answer"
        fails:
            - "after the load: shows"
```

```yaml case
name: an index that is no position is an error, and one past the end a blank
doenetML: |
    <answer name="a"><choiceInput name="ci" selectMultiple><choice credit="1">x</choice><choice>y</choice></choiceInput></answer>
    <p>$a.submittedResponses.ci[0]</p><p>$a.currentResponses.ci[3]</p>
expect:
    shows: "[answer] ⟦e0101⟧ ＿"
    diagnostics: [{ level: error, marks: "$a.submittedResponses.ci[0]", code: doenet-e0101 }]
```

```yaml case
name: an index that is no whole number is an error made into a tag, and one past the end of a list of two a blank
doenetML: |
    <answer name="a"><choiceInput name="ci" selectMultiple><choice credit="1">x</choice><choice>y</choice></choiceInput></answer>
    <p><text extend="$a.currentResponses.ci[1.5]"/></p><p name="p3">$a.currentResponses.ci[3]</p>
expect:
    diagnostics: [{ level: error, marks: '<text extend="$a.currentResponses.ci[1.5]"/>', code: doenet-e0101 }]
steps:
    - do: choose
      name: ci
      text: [x, y]
      expect: { showsOf: [{ name: p3, shows: "＿" }], diagnostics: [{ level: error, marks: '<text extend="$a.currentResponses.ci[1.5]"/>' }] }
```

```yaml case
name: the names before an index the document decides are checked, and the index follows its value
doenetML: |
    <mathInput name="i" prefill="1"/>
    <answer name="a"><repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat><considerAsResponses>$r[1].mi $r[2].mi</considerAsResponses><award><when>true</when></award></answer>
    <p>$a.currentResponses.r[$i].mi</p><p>$a.currentResponses.rr[$i].mi</p>
expect:
    shows: "[1] [answer] ＿ ⟦e0101⟧"
    diagnostics:
        - { level: error, marks: "$a.currentResponses.rr[$i].mi", code: doenet-e0101 }
        - { level: info, marks: '$a.currentResponses.r[$i].mi' }
steps:
    - { do: typeMath, name: "r[2].mi", value: "7", expect: {} }
    - { do: typeMath, name: i, value: "2", expect: { shows: "[2] [answer] 7 ⟦e0101⟧" } }
expectedFailures:
    js:
        ref: "#2756, #3949"
        reason: "a field path with an index decided as the document runs names nothing, with a warning (item 4); no info at load where a reader could cause it"
        fails:
            - 'after step 2 (typeMath): shows'
            - 'no info at "$a.currentResponses.r[$i].mi"'
            - 'unexpected warning doenet-w0104 at "$a.currentResponses.r[$i].mi"'
```

```yaml case
name: an answer made with extend or copy has fields named as its source's, through a reload
doenetML: |
    <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
    <answer name="a2" extend="$a"/><answer name="a3" copy="$a"/><answer name="a4" extend="$a2"/>
    <p>$a2.currentResponses.mi $a3.currentResponses.mi $a4.submittedResponses.mi $a3.submittedResponses.mi</p>
expect: { shows: "[answer] [answer] [answer] [answer] ＿ ＿ ＿ ＿" }
steps:
    - { do: typeMath, name: a2.mi, value: y, expect: {} }
    - { do: typeMath, name: a3.mi, value: z, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: typeMath, name: a.mi, value: w, expect: { shows: "[answer] [answer] [answer] [answer] w z y z" } }
    - { do: reload, expect: { shows: "[answer] [answer] [answer] [answer] w z y z" } }
```

```yaml case
name: a name no response has, and a name by position, are errors on an extend and a copy of an answer
doenetML: |
    <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
    <answer name="a2" extend="$a"/><answer name="a3" copy="$a"/>
    <p>$a2.currentResponses.nothing</p><p>$a3.submittedResponse1</p>
expect:
    shows: "[answer] [answer] [answer] ⟦e0101⟧ ⟦e0102⟧"
    diagnostics:
        - { level: error, marks: $a2.currentResponses.nothing, code: doenet-e0101 }
        - { level: error, marks: $a3.submittedResponse1, code: doenet-e0102 }
```

```yaml case
name: a choice input selecting several is one field holding a list, with its entries
doenetML: |
    <answer name="a"><choiceInput name="ci" selectMultiple><choice credit="1">x</choice><choice>y</choice><choice>z</choice></choiceInput></answer>
    <p>$a.submittedResponses.ci | $a.submittedResponses.ci[2] | $a.submittedResponse | $a.numResponses</p>
expect: { shows: "[answer] ＿ | ＿ | ＿ | 1", diagnostics: [{ level: info, marks: '$a.submittedResponses.ci[2]' }] }
steps:
    - { do: choose, name: ci, text: [x, z], expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] x, z | z | x, z | 1" } }
expectedFailures:
    js:
        ref: "#3747, #3949"
        reason: "the list response shows nothing before the first submission; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'no info at "$a.submittedResponses.ci[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$a.submittedResponses.ci[2]"'
```

```yaml case
name: submitted fields, a list among them, are kept through a reload
doenetML: |
    <answer name="a"><mathInput name="mi"/><choiceInput name="ci" selectMultiple><choice>p</choice><choice>q</choice></choiceInput><award><when>$mi = x</when></award></answer>
    <p>$a.submittedResponses.mi | $a.submittedResponses.ci</p>
expect: { shows: "[answer] ＿ | ＿" }
steps:
    - { do: typeMath, name: mi, value: x+1, expect: {} }
    - { do: choose, name: ci, text: [p, q], expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: typeMath, name: mi, value: y, expect: { shows: "[answer] x + 1 | p, q" } }
    - { do: reload, expect: { shows: "[answer] x + 1 | p, q" } }
expectedFailures:
    js:
        ref: "#3747"
        reason: "the list response shows nothing before the first submission"
        fails:
            - "after the load: shows"
```

```yaml case
name: a math made from the one response, however it is reached, is a blank until a value is submitted, and again after a blank submission
principle: VALUES-2.5
doenetML: |
    <answer name="a"><mathInput name="mi"/>1</answer>
    <p name="s"><math>$a.submittedResponse</math>|<math name="m" extend="$a.submittedResponse"/>|<math>$a.submittedResponses.mi</math>|<math>$a.currentResponse</math></p>
    <p name="i"><isBlank>$a.submittedResponse</isBlank>|<isBlank>$a.submittedResponses.mi</isBlank>|<isBlank>$a.currentResponse</isBlank></p>
    <p name="b"><math>$a</math>|<isBlank>$a</isBlank>|<boolean>$m = $m</boolean></p>
expect: { showsOf: [{ name: s, shows: "＿|＿|＿|＿" }, { name: i, shows: "true|true|true" }, { name: b, shows: "＿|true|false" }] }
steps:
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: s, shows: "＿|＿|＿|1" }, { name: i, shows: "true|true|false" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: s, shows: "1|1|1|1" }, { name: i, shows: "false|false|false" }, { name: b, shows: "1|false|true" }] } }
    - { do: typeMath, name: mi, value: "", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: s, shows: "＿|＿|＿|＿" }, { name: i, shows: "true|true|true" }, { name: b, shows: "＿|true|false" }] } }
```

```yaml case
name: modules given an answer's response compare it as a blank until it is submitted, after a blank submission, and through a reload
principle: [VALUES-1.3, module.attributes, SAVING-2.1]
doenetML: |
    <setup><module name="door">
      <moduleAttributes><number name="num">1</number><number name="chosen"/></moduleAttributes>
      <boolean name="sel">$num = $chosen</boolean>
      <p name="p"><boolean>not $sel</boolean></p><p name="mark" hide="not $sel">chosen</p>
    </module></setup>
    <answer name="a"><mathInput name="mi"/>1</answer>
    <div name="d"><module name="d1" copy="$door" num="1" chosen="$a"/><module name="d2" copy="$door" num="2" chosen="$a"/></div>
expect: { showsOf: [{ name: d, shows: "false true false true" }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: d, shows: "false true false true" }] } }
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: d, shows: "false true true false chosen" }] } }
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: d, shows: "false true true false chosen" }] } }
    - { do: reload, expect: { showsOf: [{ name: d, shows: "false true true false chosen" }] } }
    - { do: typeMath, name: mi, value: "", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: d, shows: "false true false true" }] } }
    - { do: typeMath, name: mi, value: "1", expect: {} }
    - { do: reload, expect: { showsOf: [{ name: d, shows: "false true false true" }] } }
```

```yaml case
name: an index after the one response selects an entry of its value, a tuple's, entered now or submitted; a text response has none, an error
principle: [NAMES-1.3, TYPES-2.1]
doenetML: |
    <answer name="a"><mathInput name="mi" prefill="(5,6)"/><award>(1,2)</award></answer><answer name="t"><textInput name="ti"/><award><text>ab</text></award></answer>
    <p name="c">$a.currentResponse[1]|$a.currentResponse[2]|$a.currentResponse</p><p name="s">$a.submittedResponse[1]|$a.submittedResponse[2]</p>
    <p name="t1">$t.submittedResponse[1]|$t.currentResponse[1]</p>
expect:
    showsOf:
        - { name: c, shows: '5|6|(5, 6)' }
        - { name: s, shows: '＿|＿' }
        - { name: t1, shows: '⟦⟧|⟦⟧' }
    diagnostics: &d
        - { level: error, marks: '$t.submittedResponse[1]' }
        - { level: error, marks: '$t.currentResponse[1]' }
        - { level: info, marks: '$a.currentResponse[1]' }
        - { level: info, marks: '$a.currentResponse[2]' }
        - { level: info, marks: '$a.submittedResponse[1]' }
        - { level: info, marks: '$a.submittedResponse[2]' }
steps:
    - { do: typeMath, name: mi, value: '(1,2)', expect: { showsOf: [{ name: c, shows: '1|2|(1, 2)' }, { name: s, shows: '＿|＿' }], diagnostics: *d } }
    - { do: submit, name: a, expect: { showsOf: [{ name: s, shows: '1|2' }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#2674, #3949"
        reason: "a warning or silent, and a blank, not an error; no info at load where a reader could cause it"
        fails:
            - 'after the load: t1 shows'
            - 'no error at "$t.submittedResponse[1]"'
            - 'no error at "$t.currentResponse[1]"'
            - 'no info at "$a.currentResponse[1]"'
            - 'no info at "$a.currentResponse[2]"'
            - 'no info at "$a.submittedResponse[1]"'
            - 'no info at "$a.submittedResponse[2]"'
            - 'unexpected warning doenet-w0100 at "$t.submittedResponse[1]"'
            - 'unexpected warning doenet-w0100 at "$t.currentResponse[1]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$a.currentResponse[1]"'
            - 'no info at "$a.currentResponse[2]"'
            - 'no info at "$a.submittedResponse[1]"'
            - 'no info at "$a.submittedResponse[2]"'
```

```yaml case
name: an index after the one response selects an entry of the choices selected, now or submitted, kept through a reload; a second index is an error
principle: [NAMES-1.3, TYPES-2.1]
doenetML: |
    <answer name="a"><choiceInput name="ci" selectMultiple><choice credit="1">x</choice><choice preSelect>y</choice><choice>z</choice></choiceInput></answer>
    <p name="c">$a.currentResponse[1]|<text extend="$a.currentResponse[1]"/></p><p name="s">$a.submittedResponse[2]</p><p name="e">$a.submittedResponse[2][1]</p>
expect:
    showsOf:
        - { name: c, shows: 'y|y' }
        - { name: s, shows: '＿' }
        - { name: e, shows: '⟦⟧' }
    diagnostics: &d
        - { level: error, marks: '$a.submittedResponse[2][1]' }
        - { level: info, marks: '$a.currentResponse[1]' }
        - { level: info, marks: '<text extend="$a.currentResponse[1]"/>' }
        - { level: info, marks: '$a.submittedResponse[2]' }
steps:
    - { do: choose, name: ci, text: [x, z], expect: { showsOf: [{ name: c, shows: 'x|x' }, { name: s, shows: '＿' }], diagnostics: *d } }
    - { do: submit, name: a, expect: { showsOf: [{ name: c, shows: 'x|x' }, { name: s, shows: 'z' }], diagnostics: *d } }
    - { do: reload, expect: { showsOf: [{ name: c, shows: 'x|x' }, { name: s, shows: 'z' }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#2674, #3949"
        reason: "a warning or silent, and a blank, not an error; no info at load where a reader could cause it"
        fails:
            - 'after the load: e shows'
            - 'no error at "$a.submittedResponse[2][1]"'
            - 'no info at "$a.currentResponse[1]"'
            - 'no info at "<text extend=\"$a.currentResponse[1]\"/>"'
            - 'no info at "$a.submittedResponse[2]"'
            - 'unexpected warning doenet-w0100 at "$a.submittedResponse[2][1]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$a.currentResponse[1]"'
            - 'no info at "<text extend=\"$a.currentResponse[1]\"/>"'
            - 'no info at "$a.submittedResponse[2]"'
```

```yaml case
name: an input the awards read twice is one response, in one award or in two
principle: [ANSWERS-2.1]
doenetML: |
    <mathInput name="mi"/><answer name="a"><award><when>$mi = 1</when></award><award credit="0.5"><when>$mi = 2</when></award></answer><answer name="b"><award><when>$mi = 1 or $mi = 2</when></award></answer>
    <p name="p">$a.submittedResponse $a.creditAchieved $b.submittedResponse $b.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "＿ 0 ＿ 0" }] }
steps:
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "2 0.5 2 1" }] } }
expectedFailures:
    js:
        ref: "#4383"
        reason: "the input is two responses, so `submittedResponse` names nothing"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0102 at "$a.submittedResponse"'
            - 'after the load: unexpected error doenet-e0102 at "$b.submittedResponse"'
            - 'after step 1 (typeMath): unexpected error doenet-e0102 at "$a.submittedResponse"'
            - 'after step 1 (typeMath): unexpected error doenet-e0102 at "$b.submittedResponse"'
            - 'after step 2 (submit): unexpected error doenet-e0102 at "$a.submittedResponse"'
            - 'after step 2 (submit): unexpected error doenet-e0102 at "$b.submittedResponse"'
            - "after step 3 (submit): p shows"
            - 'after step 3 (submit): unexpected error doenet-e0102 at "$a.submittedResponse"'
            - 'after step 3 (submit): unexpected error doenet-e0102 at "$b.submittedResponse"'
```

```yaml case
name: a number made from an answer's submitted response is a blank before the first submission, and the last response submitted after it
doenetML: <answer name="ans">47</answer><p name="p"><number extend="$ans.submittedResponse"/></p>
expect: { showsOf: [{ name: p, shows: "＿" }] }
steps:
    - { do: typeMath, name: ans, value: "4", expect: { showsOf: [{ name: p, shows: "＿" }] } }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "4" }] } }
    - { do: typeMath, name: ans, value: "47", expect: { showsOf: [{ name: p, shows: "4" }] } }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "47" }] } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a number of a response not yet made is NaN"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
```

```yaml case
name: a bare $a of an answer with a choice input in it is the text of the choice submitted
principle: REFERENCES-1.3
doenetML: |
    <answer name="a"><choiceInput name="ci"><choice credit="1">red</choice><choice>blue</choice></choiceInput></answer>
    <text name="t">red</text>
    <p name="p">$a, <text>$a</text>, <text extend="$a"/></p>
    <p name="q"><boolean>$a = red</boolean> <boolean>$a = <text>red</text></boolean> <boolean>$a = $t</boolean></p>
expect: {}
steps:
    - { do: choose, name: ci, text: red, expect: {} }
    - do: submit
      name: a
      expect:
          showsOf:
              - { name: p, shows: "red, red, red" }
              - { name: q, shows: "true true true" }
expectedFailures:
    cells:
        ref: "#5182"
        reason: "a bare `$a` isn't the response"
        fails:
            - "after step 2 (submit): p shows"
            - "after step 2 (submit): q shows"
```

```yaml case
name: a bare $a of an answer with choices written in it is the choice submitted
principle: REFERENCES-1.3
doenetML: |
    <answer name="a"><choice credit="1"><text name="t1">red</text></choice><choice><text>blue</text></choice></answer>
    <answer name="b"><choice credit="1"><math>x</math></choice><choice><math>y</math></choice></answer>
    <p name="p">$a, <boolean>$a = red</boolean> <boolean>$a = $t1</boolean></p>
    <p name="q">$b</p>
expect:
    showsOf: [{ name: p, shows: "＿, false false" }, { name: q, shows: "＿" }]
steps:
    - { do: choose, name: a, text: red, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "red, true true" }] } }
    - { do: choose, name: b, index: 1, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: q, shows: "x" }] } }
expectedFailures:
    cells:
        ref: "#5182"
        reason: "a bare `$a` isn't the response"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after step 2 (submit): p shows"
            - "after step 4 (submit): q shows"
```

```yaml case
name: a math, a text and a boolean made from an answer hold the response submitted
principle: REFERENCES-1.3
doenetML: |
    <answer name="x"><mathInput name="mi"/><award>x</award></answer>
    <answer name="h" type="text"><textInput name="ti"/><award>hello</award></answer>
    <answer name="b" type="boolean"><booleanInput name="bi"/><award>true</award></answer>
    <p name="p">$x|$h|$b|<math extend="$x"/>|<text extend="$h"/>|<boolean extend="$b"/></p>
expect: {}
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: x, expect: {} }
    - { do: typeText, name: ti, value: hello, expect: {} }
    - { do: submit, name: h, expect: {} }
    - { do: setBoolean, name: bi, value: true, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "x|hello|true|x|hello|true" }] } }
```

### ANSWERS-1.3: an answer's type comes from its input

**Rule.** An award's content is compared with the input written in the answer, so that input's
type is the answer's type, and plain text in every award of the answer, a copied award included,
is read as that type. With no input in the answer, the awards' typed content decides it,
references included, and so decides the input the answer adds. Whether the answer adds an input,
and which, is decided at load from what is written, never from a value as the document runs, so
the input never comes or goes. Authors write `type` only when nothing else decides it; it is
matched exactly, after trimming, as a name is (NAMES-1.1): for one release, a type written in
another case is read as the type it names, with a warning at `type`.
- A written `type` that disagrees with the input is an error at load, at `type`, and is ignored.
  So is a
  `type` that names no type (DIAGNOSTICS-2.8).
- Award content of another type than the input can never earn credit: an error at load at the
  content, with an error box after the answer (VALUES-1.4). So is a collection whose entries are all
  of such a type, as a `<collect>` of texts beside a math input. Where the content itself holds a
  type mismatch, as a boolean read in a `<number>` is, that error is the one diagnostic
  (VALUES-1.4). The message about a reference names its value ("`$t` gives a text").
- With several inputs, or with none, as when `<considerAsResponses>` records a `forAnswer` input, an
  award with content and no `<when>` is compared with nothing, so it can never earn credit either: an
  error at load at the award, suggesting a `<when>`.
- A `forAnswer` input is reached only through a `<when>`. An answer with one, whose award has
  content and no `<when>`, adds an input of its own, which can earn its credit: a warning at load at
  the award, suggesting moving the input inside or a `<when>`.
- `<considerAsResponses>` and `referencesAreResponses` decide what is recorded and what a
  `<when>` reads; they don't decide the type. A `<when>` reads its literal text by detection
  (TYPES-2.6).
- An `<award>` inside something in the answer (a group, an option, a case, an iteration) is the
  answer's award (PLACEMENT-1.1).

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a"><textInput name="ti"/>hello there</answer><p>$a.creditAchieved</p>` | type `hello there` in `ti`, submit `a`: `1` |
| `<answer name="a"><booleanInput name="bi"/>true</answer><p>$a.creditAchieved</p>` | check `bi`, submit `a`: `1` |
| `<setup><award name="aw">hello</award></setup><answer name="a"><textInput name="ti"/><award copy="$aw"/></answer><p>$a.creditAchieved</p>` | type `hello` in `ti`, submit `a`: `1` |
| `<answer><award><text>hello</text></award><award credit="0.5">hi</award></answer>` | no diagnostic: a text answer, `hi` a text too |
| `<text name="t">hello</text><answer>$t</answer>` | shows `hello`, no diagnostic: a text answer, since `$t` is a text |
| `<answer type="text">hello there</answer>` | no diagnostic: nothing else decides, so `type` is needed |
| `<answer type="math"><textInput/>hello</answer>` | an error at `type="math"` (today `e0092`) |
| `<answer><textInput/><award><math>2</math></award></answer>` | an error at `<math>2</math>`, and an error box after the answer |
| `<textInput name="t"/><answer><mathInput/><award>$t</award></answer>` | an error at `$t` quoting `$t`, and an error box after the answer |
| `<setup><group name="g"><text>a</text><text>b</text></group></setup><answer><mathInput/><award><collect from="$g" componentType="text"/></award></answer>` | an error at the `<collect>`, and an error box after the answer |
| `<answer><mathInput/><mathInput/><award>x</award></answer>` | an error at `<award>x</award>`, and an error box after the answer |
| `<mathInput forAnswer="$a"/><answer name="a"><award>x</award></answer>` | shows `[]`, a warning at `<award>x</award>` (today `w0207`) |

**Exceptions.** A list award: ANSWERS-1.8. What an answer records: ANSWERS-1.2, ANSWERS-2.1.

**Related.** TYPES-1.1, TYPES-2.1, TYPES-2.6, ANSWERS-1.2, ANSWERS-1.8, DIAGNOSTICS-2.3,
DIAGNOSTICS-2.4.

**Status.** Known violations: #3311 (both cores: an award that can never earn credit is a warning,
with no error box), #2764 (an answer whose award is a point past the end of a list, or in error, has
no input), #2580 (an answer adds a `<mathInput>` for a copied award whose source isn't known at
load), #2647 (`type` in another case has no `w0197` yet), #3670 (a `type` that names no type is also
an info at the whole answer when the answer adds a math input), #2825 (no error box after an answer
whose `type` is in error), #5234 (both cores: a warning, or nothing, where the diagnostic is an
error at the attribute), #5232 (both cores: the warning for a misplaced tag is at what holds it, not
at the tag).

**Cases.**

```yaml case
name: a textInput makes a text answer
doenetML: <answer name="a"><textInput name="ti"/>hello there</answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - do: typeText
      name: ti
      value: hello there
      expect: { shows: "[answer] 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1" }
```

```yaml case
name: a booleanInput makes a boolean answer
doenetML: <answer name="a"><booleanInput name="bi"/>true</answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[answer] 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1" }
```

```yaml case
name: a copied award's plain text is read as the answer's type
doenetML: <setup><award name="aw">hello</award></setup><answer name="a"><textInput name="ti"/><award copy="$aw"/></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - do: typeText
      name: ti
      value: hello
      expect: { shows: "[answer] 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1" }
```

```yaml case
name: typed award content decides, and plain text follows it
doenetML: <answer><award><text>hello</text></award><award credit="0.5">hi</award></answer>
expect: { shows: "[answer]" }
```

```yaml case
name: a reference's type decides
doenetML: <text name="t">hello</text><answer>$t</answer>
expect: { shows: "hello [answer]" }
```

```yaml case
name: type is written when nothing else decides
doenetML: <answer type="text">hello there</answer>
expect: { shows: "[answer]" }
```

```yaml case
name: a type that disagrees with the input is an error at type
doenetML: <answer type="math"><textInput/>hello</answer>
expect:
    shows: "[answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: type="math", code: doenet-e0092 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
    cells:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: award content of another type is an error
doenetML: <answer><textInput/><award><math>2</math></award></answer>
expect:
    shows: "[answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: <math>2</math> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<math>2</math>"'
            - 'unexpected warning doenet-w0205 at "<math>2</math>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<math>2</math>"'
            - 'unexpected warning doenet-w0205 at "<math>2</math>"'
```

```yaml case
name: an error about award content that is a reference names it
doenetML: <textInput name="t"/><answer><mathInput/><award>$t</award></answer>
expect:
    shows: "[] [answer] ⟦⟧"
    diagnostics:
        - level: error
          marks: $t
          quotes: [$t]
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0205 at "$t"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$t"'
            - 'unexpected warning doenet-w0205 at "$t"'
```

```yaml case
name: with several inputs, award content is compared with nothing
doenetML: <answer><mathInput/><mathInput/><award>x</award></answer>
expect:
    shows: "[answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: <award>x</award> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award>x</award>"'
            - 'unexpected warning doenet-w0206 at "<award>x</award>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award>x</award>"'
            - 'unexpected warning doenet-w0206 at "<award>x</award>"'
```

```yaml case
name: with a forAnswer input, award content gets an input of its own
doenetML: <mathInput forAnswer="$a"/><answer name="a"><award>x</award></answer>
expect:
    shows: "[] [answer]"
    diagnostics:
        - { level: warning, marks: <award>x</award>, code: doenet-w0207 }
```

```yaml case
name: a text input's answer reads text content and an award's text as text, and a different text earns nothing
doenetML: |
    <answer name="a"><textInput name="ti"/>hello there</answer>
    <answer name="b"><textInput name="tj"/><award>hello there</award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeText, name: ti, value: hello, expect: {} }
    - { do: typeText, name: tj, value: hello there, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 1" } }
    - { do: typeText, name: ti, value: hello there, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 1 1" } }
```

```yaml case
name: a boolean input's answer earns nothing for the other value
doenetML: <answer name="a"><booleanInput name="bi"/>true</answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: setBoolean, name: bi, value: false, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: setBoolean, name: bi, value: true, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

```yaml case
name: one award's typed content makes every award's plain text that type, and adds a text input
doenetML: <answer name="a"><award><text>hello</text></award><award credit="0.5">hi</award></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeText, name: a, value: hi, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0.5" } }
    - { do: typeText, name: a, value: hello, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

```yaml case
name: a reference's type decides the input added, a text input's among them
doenetML: |
    <setup><text name="t">hello</text><boolean name="b">true</boolean><math name="m">x+1</math></setup>
    <textInput name="ti" prefill="hello"/>
    <answer name="a1">$t</answer>
    <answer name="a2"><award>$t</award></answer>
    <answer name="a3">$b</answer>
    <answer name="a4">$ti</answer>
    <answer name="a5">$m</answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved $a5.creditAchieved</p>
expect: { shows: "[hello] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0" }
steps:
    - { do: typeText, name: a1, value: hello, expect: {} }
    - { do: typeText, name: a2, value: hello, expect: {} }
    - { do: setBoolean, name: a3, value: true, expect: {} }
    - { do: typeText, name: a4, value: hello, expect: {} }
    - { do: typeMath, name: a5, value: x+1, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - do: submit
      name: a5
      expect: { shows: "[hello] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 1" }
```

```yaml case
name: a type that agrees with the input or with typed content is allowed, and none is needed where they decide
doenetML: |
    <answer name="a" type="text"><textInput name="ti"/>hello there</answer>
    <answer name="b" type="text">hello there</answer>
    <answer name="c"><text>hello there</text></answer>
    <answer name="d"><textInput name="tj"/><award><text>hello there</text></award></answer>
    <answer name="e" type="text"><text>hello there</text></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] 0 0 0 0 0" }
steps:
    - { do: typeText, name: ti, value: hello there, expect: {} }
    - { do: typeText, name: b, value: hello there, expect: {} }
    - { do: typeText, name: c, value: hello there, expect: {} }
    - { do: typeText, name: tj, value: hello there, expect: {} }
    - { do: typeText, name: e, value: hello there, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: { shows: "[answer] [answer] [answer] [answer] [answer] 1 1 1 1 1" } }
```

```yaml case
name: a type that disagrees with the input is ignored, and the input's type compares
doenetML: <answer name="a" type="math"><textInput name="ti"/>hello there</answer><p>$a.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ 0"
    diagnostics:
        - { level: error, marks: type="math", quotes: ['type="math"'] }
steps:
    - do: typeText
      name: ti
      value: hello there
      expect:
          diagnostics:
              - { level: error, marks: type="math" }
    - do: submit
      name: a
      expect:
          shows: "[answer] ⟦⟧ 1"
          diagnostics:
              - { level: error, marks: type="math" }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
            - "after step 2 (submit): shows"
    cells:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
            - "after step 2 (submit): shows"
```

```yaml case
name: the error quotes the type as written, and is at a type with spaces around it too
doenetML: <answer type="Math"><textInput/>x</answer><answer type=" math"><textInput/>hello</answer>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: type="Math", quotes: ['type="Math"'] }
        - { level: warning, marks: type="Math" }
        - { level: error, marks: type=" math" }
expectedFailures:
    js:
        ref: "#2647, #2825"
        reason: "a type in another case is applied with no warning; and no error box after the tag"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "type=\"Math\""'
    cells:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: a type in another case is the type it names, with a warning at type
doenetML: |
    <answer name="a" type="Text"><textInput name="ti"/>hello</answer>
    <answer name="b" type="TEXT">hello<textInput name="tj"/></answer>
    <answer name="c" type="TEXT">hello</answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect:
    shows: "[answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: warning, marks: type="Text" }
        - { level: warning, marks: type="TEXT" }
        - { level: warning, marks: type="TEXT" }
steps:
    - { do: typeText, name: ti, value: hello, expect: { diagnostics: [{ level: warning, marks: type="Text" }, { level: warning, marks: type="TEXT" }, { level: warning, marks: type="TEXT" }] } }
    - { do: typeText, name: tj, value: hello, expect: { diagnostics: [{ level: warning, marks: type="Text" }, { level: warning, marks: type="TEXT" }, { level: warning, marks: type="TEXT" }] } }
    - { do: typeText, name: c, value: hello, expect: { diagnostics: [{ level: warning, marks: type="Text" }, { level: warning, marks: type="TEXT" }, { level: warning, marks: type="TEXT" }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: warning, marks: type="Text" }, { level: warning, marks: type="TEXT" }, { level: warning, marks: type="TEXT" }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: warning, marks: type="Text" }, { level: warning, marks: type="TEXT" }, { level: warning, marks: type="TEXT" }] } }
    - do: submit
      name: c
      expect:
          shows: "[answer] [answer] [answer] 1 1 1"
          diagnostics:
              - { level: warning, marks: type="Text" }
              - { level: warning, marks: type="TEXT" }
              - { level: warning, marks: type="TEXT" }
expectedFailures:
    js:
        ref: "#2647"
        reason: "a type in another case is applied with no warning"
        fails:
            - 'no warning at "type=\"Text\""'
            - 'no warning at "type=\"TEXT\""'
```

```yaml case
name: a type with spaces around it is the type it names, with no diagnostic
doenetML: |
    <answer name="a" type="text "><textInput name="ti"/>hello</answer>
    <answer name="b" type=" text ">hello</answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeText, name: ti, value: hello, expect: {} }
    - { do: typeText, name: b, value: hello, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1 1" } }
```

```yaml case
name: a type that names no type is an error at type, and the input or content decides
doenetML: |
    <answer name="a" type="bogus"><textInput name="ti"/>hello</answer>
    <answer name="b" type="bad"><shortDescription>bad type</shortDescription>x</answer>
    <answer name="c" type="banana"><choice credit="1">x</choice></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ 0 0"
    diagnostics:
        - { level: error, marks: 'type="bogus"' }
        - { level: error, marks: 'type="bad"' }
        - { level: error, marks: 'type="banana"' }
steps:
    - { do: typeText, name: ti, value: hello, expect: { diagnostics: [{ level: error, marks: 'type="bogus"' }, { level: error, marks: 'type="bad"' }, { level: error, marks: 'type="banana"' }] } }
    - { do: typeMath, name: b, value: x, expect: { diagnostics: [{ level: error, marks: 'type="bogus"' }, { level: error, marks: 'type="bad"' }, { level: error, marks: 'type="banana"' }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: error, marks: 'type="bogus"' }, { level: error, marks: 'type="bad"' }, { level: error, marks: 'type="banana"' }] } }
    - do: submit
      name: b
      expect:
          shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ 1 1"
          diagnostics:
              - { level: error, marks: 'type="bogus"' }
              - { level: error, marks: 'type="bad"' }
              - { level: error, marks: 'type="banana"' }
expectedFailures:
    js:
        ref: "#5234, #3670"
        reason: "a warning, with no error box, and an info at the whole answer when it adds a math input"
        fails:
            - "after the load: shows"
            - "after step 4 (submit): shows"
            - 'no error at "type=\"bogus\""'
            - 'no error at "type=\"bad\""'
            - 'no error at "type=\"banana\""'
            - 'unexpected warning doenet-w0078 at "type=\"bogus\""'
            - 'unexpected warning doenet-w0078 at "type=\"bad\""'
            - 'unexpected warning doenet-w0078 at "type=\"banana\""'
            - 'unexpected info doenet-i0051 at "<answer name=\"b\" type=\"bad\"><shortDescription>bad type</shortDescription>x</answer>"'
    cells:
        ref: "#5234"
        reason: "a warning, with no error box"
        fails:
            - "after the load: shows"
            - "after step 4 (submit): shows"
            - 'no error at "type=\"bogus\""'
            - 'no error at "type=\"bad\""'
            - 'no error at "type=\"banana\""'
            - 'unexpected warning doenet-w0078 at "type=\"bogus\""'
            - 'unexpected warning doenet-w0078 at "type=\"bad\""'
            - 'unexpected warning doenet-w0078 at "type=\"banana\""'
```

```yaml case
name: with several inputs, a type in another case still gets its warning only
doenetML: <answer type="Text"><textInput name="t1"/><textInput name="t2"/><award><when>$t1 = $t2</when></award></answer>
expect:
    shows: "[answer]"
    diagnostics:
        - { level: warning, marks: type="Text" }
expectedFailures:
    js:
        ref: "#2647"
        reason: "a type in another case is applied with no warning"
        fails:
            - 'after the load: no warning at "type=\"Text\""'
```

```yaml case
name: a reference to an input is content, not an input written in the answer
doenetML: |
    <textInput name="ti"/>
    <answer type="math">$ti</answer>
    <answer><mathInput/>$ti</answer>
expect:
    shows: "[] [answer] ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: $ti, quotes: [$ti] }
        - { level: error, marks: $ti, quotes: [$ti] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$ti"'
            - 'unexpected warning doenet-w0205 at "$ti"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$ti"'
            - 'unexpected warning doenet-w0205 at "$ti"'
```

```yaml case
name: beside a reference to another input, the input written in the answer decides
doenetML: <booleanInput name="b"/><answer name="a"><booleanInput name="bi"/>$b</answer><p>$a.creditAchieved</p>
expect: { shows: "[false] [answer] 0" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: {} }
    - { do: submit, name: a, expect: { shows: "[false] [answer] 0" } }
    - { do: setBoolean, name: bi, value: false, expect: {} }
    - { do: submit, name: a, expect: { shows: "[false] [answer] 1" } }
```

```yaml case
name: a reference to a text property of a math is a text
doenetML: |
    <setup><math name="m">x</math></setup>
    <answer name="a">$m.latex</answer>
    <answer><mathInput/><award>$m.latex</award></answer>
    <p>$a.creditAchieved</p>
expect:
    shows: "[answer] [answer] ⟦⟧ 0"
    diagnostics:
        - { level: error, marks: $m.latex, quotes: [$m.latex] }
steps:
    - do: typeText
      name: a
      value: x
      expect:
          diagnostics:
              - { level: error, marks: $m.latex }
    - do: submit
      name: a
      expect:
          shows: "[answer] [answer] ⟦⟧ 1"
          diagnostics:
              - { level: error, marks: $m.latex }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$m.latex"'
            - 'unexpected warning doenet-w0205 at "$m.latex"'
            - 'after step 2 (submit): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$m.latex"'
            - 'unexpected warning doenet-w0205 at "$m.latex"'
            - 'after step 2 (submit): shows'
```

```yaml case
name: content of another type than the input earns nothing, also for an input added and a reference
doenetML: |
    <setup><text name="t">hi</text></setup>
    <answer name="a"><textInput name="ti"/><math>2</math></answer>
    <answer name="b" type="math"><award><number>2</number></award><award>$t</award></answer>
    <answer name="c"><booleanInput/><award><number>1</number></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ 0 0 0"
    diagnostics:
        - { level: error, marks: <math>2</math> }
        - { level: error, marks: $t, quotes: [$t] }
        - { level: error, marks: <number>1</number> }
steps:
    - { do: typeText, name: ti, value: "2", expect: { diagnostics: [{ level: error, marks: <math>2</math> }, { level: error, marks: $t }, { level: error, marks: <number>1</number> }] } }
    - { do: typeMath, name: b, value: hi, expect: { diagnostics: [{ level: error, marks: <math>2</math> }, { level: error, marks: $t }, { level: error, marks: <number>1</number> }] } }
    - { do: setBoolean, name: c, value: true, expect: { diagnostics: [{ level: error, marks: <math>2</math> }, { level: error, marks: $t }, { level: error, marks: <number>1</number> }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: error, marks: <math>2</math> }, { level: error, marks: $t }, { level: error, marks: <number>1</number> }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: error, marks: <math>2</math> }, { level: error, marks: $t }, { level: error, marks: <number>1</number> }] } }
    - do: submit
      name: c
      expect:
          shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ 0 0 0"
          diagnostics:
              - { level: error, marks: <math>2</math> }
              - { level: error, marks: $t }
              - { level: error, marks: <number>1</number> }
    - { do: typeMath, name: b, value: "2", expect: { diagnostics: [{ level: error, marks: <math>2</math> }, { level: error, marks: $t }, { level: error, marks: <number>1</number> }] } }
    - do: submit
      name: b
      expect:
          shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ 0 1 0"
          diagnostics:
              - { level: error, marks: <math>2</math> }
              - { level: error, marks: $t }
              - { level: error, marks: <number>1</number> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<math>2</math>"'
            - 'no error at "$t"'
            - 'no error at "<number>1</number>"'
            - 'unexpected warning doenet-w0205 at "<math>2</math>"'
            - 'unexpected warning doenet-w0205 at "$t"'
            - 'unexpected warning doenet-w0205 at "<number>1</number>"'
            - 'after step 6 (submit): shows'
            - 'after step 8 (submit): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<math>2</math>"'
            - 'no error at "$t"'
            - 'no error at "<number>1</number>"'
            - 'unexpected warning doenet-w0205 at "<math>2</math>"'
            - 'unexpected warning doenet-w0205 at "$t"'
            - 'unexpected warning doenet-w0203 at "<number>1</number>"'
            - 'after step 6 (submit): shows'
            - 'after step 8 (submit): shows'
```

```yaml case
name: a typed component beside other content is read as the answer's type, with no warning
doenetML: |
    <answer name="a"><mathInput name="mi"/><award><text>x</text>y</award></answer>
    <answer name="b"><textInput name="ti"/><math>x</math> y</answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi, value: xy, expect: {} }
    - { do: typeText, name: ti, value: x y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1 1" } }
```

```yaml case
name: only the run the shortcut wraps is compared, and decides the type; what follows is an invalid child
doenetML: |
    <answer><textInput/> <award><text>hello</text></award> <math>x</math></answer>
    <answer><textInput/> <math>x</math> <award><text>hello</text></award> <math>y</math></answer>
    <answer name="c"><text>hello</text><award><text>hi</text></award><math>y</math></answer>
    <p>$c.creditAchieved</p>
expect:
    shows: "[answer] [answer] ⟦⟧ [answer] 0"
    diagnostics: [{ level: warning, marks: <math>x</math> }, { level: error, marks: <math>x</math> }, { level: warning, marks: <math>y</math> }, { level: warning, marks: <math>y</math> }]
steps:
    - { do: typeText, name: c, value: hi, expect: { diagnostics: [{ level: warning, marks: <math>x</math> }, { level: error, marks: <math>x</math> }, { level: warning, marks: <math>y</math> }, { level: warning, marks: <math>y</math> }] } }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] ⟦⟧ [answer] 1", diagnostics: [{ level: warning, marks: <math>x</math> }, { level: error, marks: <math>x</math> }, { level: warning, marks: <math>y</math> }, { level: warning, marks: <math>y</math> }] } }
expectedFailures:
    js:
        ref: "#3311, #5232"
        reason: "a warning, with no error box; the warning is at the answer that holds the misplaced math, not at it"
        fails:
            - 'after the load: shows'
            - 'no error at "<math>x</math>"'
            - 'no warning at "<math>y</math>"'
            - 'unexpected warning doenet-w0107 at "<answer><textInput/> <award><text>hello</text></award> <math>x</math></answer>"'
            - 'unexpected warning doenet-w0107 at "<answer><textInput/> <math>x</math> <award><text>hello</text></award> <math>y</math></answer>"'
            - 'unexpected warning doenet-w0107 at "<answer name=\"c\"><text>hello</text><award><text>hi</text></award><math>y</math></answer>"'
            - 'after step 2 (submit): shows'
    cells:
        ref: "#3311, #5232"
        reason: "a warning, with no error box; the warning is at the answer that holds the misplaced math, not at it"
        fails:
            - 'after the load: shows'
            - 'no error at "<math>x</math>"'
            - 'no warning at "<math>y</math>"'
            - 'unexpected warning doenet-w0107 at "<answer><textInput/> <award><text>hello</text></award> <math>x</math></answer>"'
            - 'unexpected warning doenet-w0107 at "<answer><textInput/> <math>x</math> <award><text>hello</text></award> <math>y</math></answer>"'
            - 'unexpected warning doenet-w0107 at "<answer name=\"c\"><text>hello</text><award><text>hi</text></award><math>y</math></answer>"'
            - 'after step 2 (submit): shows'
```

```yaml case
name: with several inputs, content in an award or in the answer earns nothing, an error at it
doenetML: |
    <answer name="a"><textInput name="ti"/><mathInput/><award>hello</award></answer>
    <answer name="b"><textInput name="tb"/><mathInput/>hello</answer>
    <answer><textInput name="tj"/><mathInput name="mj"/><award><when>$tj = hello and $mj = x</when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] 0 0"
    diagnostics:
        - { level: error, marks: <award>hello</award> }
        - { level: error, marks: <answer name="b"><textInput name="tb"/><mathInput/>hello</answer> }
steps:
    - { do: typeText, name: ti, value: hello, expect: { diagnostics: [{ level: error, marks: <award>hello</award> }, { level: error, marks: <answer name="b"><textInput name="tb"/><mathInput/>hello</answer> }] } }
    - { do: typeText, name: tb, value: hello, expect: { diagnostics: [{ level: error, marks: <award>hello</award> }, { level: error, marks: <answer name="b"><textInput name="tb"/><mathInput/>hello</answer> }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: error, marks: <award>hello</award> }, { level: error, marks: <answer name="b"><textInput name="tb"/><mathInput/>hello</answer> }] } }
    - do: submit
      name: b
      expect:
          shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] 0 0"
          diagnostics:
              - { level: error, marks: <award>hello</award> }
              - { level: error, marks: <answer name="b"><textInput name="tb"/><mathInput/>hello</answer> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award>hello</award>"'
            - 'no error at "<answer name=\"b\"><textInput name=\"tb\"/><mathInput/>hello</answer>"'
            - 'unexpected warning doenet-w0206 at "<award>hello</award>"'
            - 'unexpected warning doenet-w0206 at "<answer name=\"b\"><textInput name=\"tb\"/><mathInput/>hello</answer>"'
            - 'after step 4 (submit): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award>hello</award>"'
            - 'no error at "<answer name=\"b\"><textInput name=\"tb\"/><mathInput/>hello</answer>"'
            - 'unexpected warning doenet-w0206 at "<award>hello</award>"'
            - 'unexpected warning doenet-w0206 at "<answer name=\"b\"><textInput name=\"tb\"/><mathInput/>hello</answer>"'
            - 'after step 4 (submit): shows'
```

```yaml case
name: content beside a forAnswer input is compared with an input the answer adds, a warning at it
doenetML: |
    <textInput name="ti" forAnswer="$a"/>
    <answer name="a">hello</answer>
    <textInput name="ti2" forAnswer="$b"/>
    <answer name="b"><award><when>$ti2 = hello</when></award></answer>
    <textInput name="ti3" forAnswer="$c"/>
    <answer name="c"><award><text>hello</text></award></answer>
expect:
    shows: "[] [answer] [] [answer] [] [answer]"
    diagnostics:
        - { level: warning, marks: <answer name="a">hello</answer> }
        - { level: warning, marks: <award><text>hello</text></award> }
```

```yaml case
name: with considerAsResponses and no input added, the content is compared with nothing, an error that names no input
doenetML: |
    <mathInput name="mi" forAnswer="$a"/>
    <answer name="a"><considerAsResponses>$mi</considerAsResponses><award>1</award></answer>
    <mathInput name="mi2" forAnswer="$b"/>
    <answer name="b"><considerAsResponses>$mi2</considerAsResponses>1</answer>
expect:
    shows: "[] [answer] ⟦⟧ [] [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: <award>1</award>, quotes: [no input] }
        - level: error
          marks: <answer name="b"><considerAsResponses>$mi2</considerAsResponses>1</answer>
          quotes: [no input]
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award>1</award>"'
            - 'no error at "<answer name=\"b\"><considerAsResponses>$mi2</considerAsResponses>1</answer>"'
            - 'unexpected warning doenet-w0207 at "<award>1</award>"'
            - 'unexpected warning doenet-w0207 at "<answer name=\"b\"><considerAsResponses>$mi2</considerAsResponses>1</answer>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award>1</award>"'
            - 'no error at "<answer name=\"b\"><considerAsResponses>$mi2</considerAsResponses>1</answer>"'
            - 'unexpected warning doenet-w0207 at "<award>1</award>"'
            - 'unexpected warning doenet-w0207 at "<answer name=\"b\"><considerAsResponses>$mi2</considerAsResponses>1</answer>"'
```

```yaml case
name: a when written in the answer is its award's condition, beside several inputs or a forAnswer input
principle: answer.when-condition
doenetML: |
    <answer name="a"><mathInput name="mi"/><mathInput/><when>$mi = x</when></answer>
    <mathInput name="mf" forAnswer="$b"/><answer name="b"><when>$mf = x</when></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: typeMath, name: mf, value: x, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [x] [answer] 1 1" } }
```

```yaml case
name: a when with other content beside it is content, compared with neither input
principle: answer.when-condition
doenetML: <answer name="a"><mathInput name="mi"/><mathInput/><award><when>$mi = x</when> y</award></answer><p>$a.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ 0"
    diagnostics:
        - { level: error, marks: <award><when>$mi = x</when> y</award> }
steps:
    - do: typeMath
      name: mi
      value: x
      expect:
          diagnostics:
              - { level: error, marks: <award><when>$mi = x</when> y</award> }
    - do: submit
      name: a
      expect:
          shows: "[answer] ⟦⟧ 0"
          diagnostics:
              - { level: error, marks: <award><when>$mi = x</when> y</award> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award><when>$mi = x</when> y</award>"'
            - 'unexpected warning doenet-w0206 at "<award><when>$mi = x</when> y</award>"'
            - 'after step 2 (submit): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award><when>$mi = x</when> y</award>"'
            - 'unexpected warning doenet-w0206 at "<award><when>$mi = x</when> y</award>"'
            - 'after step 2 (submit): shows'
```

```yaml case
name: a when a composite shows is the condition, and a composite with no when is content
principle: answer.when-condition
doenetML: |
    <group name="g"><when>$i4 = x</when></group>
    <answer name="a1"><mathInput name="i1"/><mathInput/><award><group><when>$i1 = x</when></group></award></answer>
    <answer name="a2"><mathInput name="i2"/><mathInput/><group><when>$i2 = x</when></group></answer>
    <answer name="a3"><mathInput name="i3"/><mathInput/><award><conditionalContent condition="true"><when>$i3 = x</when></conditionalContent></award></answer>
    <answer name="a4"><mathInput name="i4"/><mathInput/><award>$g</award></answer>
    <mathInput name="i5" forAnswer="$a5"/><answer name="a5"><award><group><when>$i5 = x</when></group></award></answer>
    <answer name="a6"><mathInput name="i6"/><mathInput/><award><group><math>x</math></group></award></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved $a5.creditAchieved $a6.creditAchieved</p>
expect:
    diagnostics:
        - { level: error, marks: <award><group><math>x</math></group></award> }
steps:
    - { do: typeMath, name: i1, value: x, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: typeMath, name: i2, value: x, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: typeMath, name: i3, value: x, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: typeMath, name: i4, value: x, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: typeMath, name: i5, value: x, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: typeMath, name: i6, value: x, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: submit, name: a1, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: submit, name: a2, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: submit, name: a3, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: submit, name: a4, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - { do: submit, name: a5, expect: { diagnostics: [{ level: error, marks: <award><group><math>x</math></group></award> }] } }
    - do: submit
      name: a6
      expect:
          references:
              - { ref: $a1.creditAchieved, value: 1 }
              - { ref: $a2.creditAchieved, value: 1 }
              - { ref: $a3.creditAchieved, value: 1 }
              - { ref: $a4.creditAchieved, value: 1 }
              - { ref: $a5.creditAchieved, value: 1 }
              - { ref: $a6.creditAchieved, value: 0 }
          diagnostics:
              - { level: error, marks: <award><group><math>x</math></group></award> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "<award><group><math>x</math></group></award>"'
            - 'unexpected warning doenet-w0206 at "<award><group><math>x</math></group></award>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "<award><group><math>x</math></group></award>"'
            - 'unexpected warning doenet-w0206 at "<award><group><math>x</math></group></award>"'
```

```yaml case
name: a copy of a composite with no when, or a when inside a p, is content; a copy of one holding a when is a condition
principle: answer.when-condition
doenetML: |
    <group name="g"><math>1</math></group>
    <group name="h"><when>$mi1 = 1</when></group>
    <answer><mathInput/><mathInput/><award><group copy="$g"/></award></answer>
    <answer><mathInput/><mathInput/><award><group><p><when>true</when></p></group></award></answer>
    <answer><mathInput name="mi1"/><mathInput/><award><group copy="$h"/></award></answer>
expect:
    diagnostics:
        - { level: error, marks: <award><group copy="$g"/></award> }
        - { level: error, marks: <award><group><p><when>true</when></p></group></award> }
        - { level: warning, marks: <p><when>true</when></p> }
        - { level: warning, marks: <when>true</when> }
expectedFailures:
    js:
        ref: "#3311, #5232"
        reason: "a warning, with no error box; the warning for a misplaced tag is at the tag that holds it, not at it"
        fails:
            - 'no error at "<award><group copy=\"$g\"/></award>"'
            - 'no error at "<award><group><p><when>true</when></p></group></award>"'
            - 'no warning at "<when>true</when>"'
            - 'unexpected warning doenet-w0206 at "<award><group copy=\"$g\"/></award>"'
            - 'unexpected warning doenet-w0206 at "<award><group><p><when>true</when></p></group></award>"'
            - 'unexpected warning doenet-w0107 at "<award><group><p><when>true</when></p></group></award>"'
    cells:
        ref: "#3311, #5232"
        reason: "a warning, with no error box; the warning for a misplaced tag is at the tag that holds it, not at it"
        fails:
            - 'no error at "<award><group copy=\"$g\"/></award>"'
            - 'no error at "<award><group><p><when>true</when></p></group></award>"'
            - 'no warning at "<when>true</when>"'
            - 'unexpected warning doenet-w0206 at "<award><group copy=\"$g\"/></award>"'
            - 'unexpected warning doenet-w0107 at "<award><group><p><when>true</when></p></group></award>"'
            - 'unexpected warning doenet-w0206 at "<award><group><p><when>true</when></p></group></award>"'
```

```yaml case
name: an indexed reference to a repeat of whens is a condition
principle: answer.when-condition
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><when>$mi1 = $v</when></repeat>
    <answer><mathInput name="mi1"/><mathInput/><award>$r[1]</award></answer>
expect: { shows: "[answer]" }
```

```yaml case
name: a reference to a when is its boolean value, content of a boolean answer
principle: answer.when-condition
doenetML: |
    <setup><number name="n">1</number><when name="w">$n = 1</when></setup>
    <answer name="a">$w</answer>
    <answer name="b"><textInput name="ti"/><award>$w</award></answer>
    <answer name="c"><mathInput name="mi"/><mathInput/><award>$w</award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect:
    shows: "[answer] [answer] ⟦⟧ [answer] ⟦⟧ 0 0 0"
    diagnostics:
        - { level: error, marks: $w, quotes: [$w] }
        - { level: error, marks: <award>$w</award> }
steps:
    - do: setBoolean
      name: a
      value: true
      expect:
          diagnostics:
              - { level: error, marks: $w }
              - { level: error, marks: <award>$w</award> }
    - do: typeText
      name: ti
      value: "true"
      expect:
          diagnostics:
              - { level: error, marks: $w }
              - { level: error, marks: <award>$w</award> }
    - do: typeMath
      name: mi
      value: x
      expect:
          diagnostics:
              - { level: error, marks: $w }
              - { level: error, marks: <award>$w</award> }
    - do: submit
      name: a
      expect:
          diagnostics:
              - { level: error, marks: $w }
              - { level: error, marks: <award>$w</award> }
    - do: submit
      name: b
      expect:
          diagnostics:
              - { level: error, marks: $w }
              - { level: error, marks: <award>$w</award> }
    - do: submit
      name: c
      expect:
          shows: "[answer] [answer] ⟦⟧ [answer] ⟦⟧ 1 0 0"
          diagnostics:
              - { level: error, marks: $w }
              - { level: error, marks: <award>$w</award> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$w"'
            - 'no error at "<award>$w</award>"'
            - 'unexpected warning doenet-w0205 at "$w"'
            - 'unexpected warning doenet-w0206 at "<award>$w</award>"'
            - 'after step 6 (submit): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$w"'
            - 'no error at "<award>$w</award>"'
            - 'unexpected warning doenet-w0206 at "<award>$w</award>"'
            - 'unexpected warning doenet-w0203 at "$w"'
            - 'after step 6 (submit): shows'
```

```yaml case
name: a choice answer, and a videoWatched answer whose type has spaces around it, get no diagnostic
doenetML: |
    <answer><choice credit="1">yes</choice><choice>no</choice></answer>
    <video name="v" youtube="tJ4ypc5L6uU" />
    <answer type=" videoWatched " video="$v" />
expect: { shows: "[answer] Video credit achieved: 0%" }
```

```yaml case
name: an award copied into a text answer, from inside it or outside it, reads its text as text
doenetML: |
    <setup><award name="out">hello</award><award name="sum">x+x</award></setup>
    <answer name="a"><textInput name="ti"/><award name="aw">hello</award><award copy="$aw" credit="0.5"/></answer>
    <answer name="b"><textInput name="tj"/><award copy="$out"/></answer>
    <answer name="c"><mathInput name="mi"/><award copy="$sum"/></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0" }
steps:
    - { do: typeText, name: ti, value: hello, expect: {} }
    - { do: typeText, name: tj, value: hello, expect: {} }
    - { do: typeMath, name: mi, value: 2x, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 1 1 1" } }
```

```yaml case
name: a boolean-number mix in content of another type than the input is one error, at what is mixed
doenetML: <setup><boolean name="b">true</boolean></setup><answer><booleanInput/><number>$b</number></answer>
expect:
    shows: "[answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0205 at "<number>$b</number>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "<number>$b</number>"'
```

```yaml case
name: content of another type inside a composite is an error at it
doenetML: <answer><textInput/><group><math>x</math></group></answer>
expect:
    shows: "[answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: <math>x</math> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<math>x</math>"'
            - 'unexpected warning doenet-w0205 at "<math>x</math>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<math>x</math>"'
            - 'unexpected warning doenet-w0205 at "<math>x</math>"'
```

```yaml case
name: an answer copy with an award of its own compares it with its source's input
doenetML: |
    <answer name="s1"><textInput/><award>hi</award></answer>
    <answer name="a" copy="$s1"><award>yo</award></answer>
    <answer name="s2"><award>1</award></answer>
    <answer name="b" copy="$s2"><award>2</award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0" }
steps:
    - { do: typeText, name: a, value: yo, expect: {} }
    - { do: typeMath, name: b, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] [answer] [answer] 1 1" } }
```

```yaml case
name: a boolean-number mix in an answer's own content is an error at the reference
doenetML: <setup><number name="n">1</number></setup><answer><booleanInput/>$n and true</answer>
expect:
    shows: "[answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: $n }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$n"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$n"'
```

```yaml case
name: text alone is located between the components written around it, or at the answer
doenetML: |
    <answer><booleanInput/><label>L</label>1 and true<award><when>true</when></award></answer>
    <answer>2 and true<label>M</label><booleanInput/></answer>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: 1 and true }
        - { level: error, marks: <answer>2 and true<label>M</label><booleanInput/></answer> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "1 and true"'
            - 'no error at "<answer>2 and true<label>M</label><booleanInput/></answer>"'
            - 'unexpected warning doenet-w0203 at "1 and true"'
            - 'unexpected warning doenet-w0203 at "<answer>2 and true<label>M</label><booleanInput/></answer>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "1 and true"'
            - 'no error at "<answer>2 and true<label>M</label><booleanInput/></answer>"'
            - 'unexpected warning doenet-w0203 at "1 and true"'
            - 'unexpected warning doenet-w0203 at "<answer>2 and true<label>M</label><booleanInput/></answer>"'
```

```yaml case
name: a when comparing a text input written in the answer credits its text, and a different text earns nothing
doenetML: <answer name="a"><textInput name="ti"/><award><when>$ti = hello</when></award></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeText, name: ti, value: hi, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeText, name: ti, value: hello, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

### ANSWERS-1.4: `maxNumAttempts` and `disableAfterCorrect` stop submission

**Rule.** An answer with `maxNumAttempts` takes that many submissions; one with
`disableAfterCorrect` takes none after one with full credit. After that, a submission changes
nothing, and the credit stays the last one recorded (ANSWERS-1.1). A container's own
`maxNumAttempts` and `disableAfterCorrect` pass to every answer in it, at any level, unless the
answer writes its own (INHERITANCE-1.10); a section's `maxNumAttempts` also still limits its
section-wide check work. An extend of an answer in another container takes that container's settings
where the answer writes none (INHERITANCE-1.5), so each stops at its own limit, though the two share
one count of submissions.

**The host can lower the limit.** A host page sets the flag `maxNumAttempts` without editing the
document:
- an answer allows the smaller of the author's `maxNumAttempts` and the flag. The flag only lowers
  a limit, never raises it;
- inside a `sectionWideCheckWork` container, the flag caps the container's check-work button; a
  container without `sectionWideCheckWork` keeps the author's value;
- `$a.maxNumAttempts` is the limit that applies, so "You have $a.maxNumAttempts attempts" stays
  true under a cap;
- a write to `maxNumAttempts` goes to the attribute, or to the `<number>` it references, or, with
  no attribute, to a stored value rounded to an integer. The capped value is never stored;
- the flag raises no diagnostic. The warnings that `maxNumAttempts` is ignored fire only for an
  attribute the author wrote.

A `"submitted"` event from an answer, a pretzel or a section-wide check work carries
`numSubmissions`, `maxNumAttempts` and `numAttemptsLeft` in its `result`.

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a" maxNumAttempts="1"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a.numAttemptsLeft $a.creditAchieved</p>` | shows `1 0`. Type `y` in `mi`, submit `a`: `0 0`. Type `x`, submit `a`: `0 0` |
| `<answer name="a" disableAfterCorrect><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a.creditAchieved</p>` | type `x` in `mi`, submit `a`: `1`. Type `y`, submit `a`: `1` |
| `<section maxNumAttempts="1"><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></section><p>$a.numSubmissions $a.creditAchieved</p>` | type `y` in `mi`, submit `a`: `1 0`. Type `z`, submit `a`: `1 0` |
| `<problem disableAfterCorrect><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></problem><p>$a.numSubmissions $a.creditAchieved</p>` | type `x` in `mi`, submit `a`: `1 1`. Type `y`, submit `a`: `1 1` |
| `<section maxNumAttempts="1"><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></section><section maxNumAttempts="3"><answer name="e" extend="$a"/></section><p>$a.numAttemptsLeft $e.numAttemptsLeft</p>` | shows `1 3`. Type `y` in `mi`, submit `a`: `0 2`. Submit `e`: `0 1` |

**Exceptions.** `$a.maxNumAttempts` under a host's cap is the limit that applies, not the attribute
written: an exception to PROPERTIES-1.1 and ATTRIBUTES-1.2, which this principle covers. Where a
write lands: INTERACTION-1.2, ATTRIBUTES-1.2, ATTRIBUTES-2.4. The warnings for an ignored
`maxNumAttempts`: DIAGNOSTICS-2.2, DIAGNOSTICS-2.4.

**Related.** ANSWERS-1.1, INHERITANCE-1.10, PROPERTIES-1.1.

**Status.** Known violation: #3221 (JavaScript: `disableAfterCorrect` is an invalid attribute on
`<section>` and `<problem>`, and a section's `maxNumAttempts` limits only its own check work, not
the answers in it; the cells core: an extend of an answer takes the `maxNumAttempts` of its source's
section, not of its own).

**Cases.**

```yaml case
name: maxNumAttempts stops submission
doenetML: <answer name="a" maxNumAttempts="1"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a.numAttemptsLeft $a.creditAchieved</p>
expect: { shows: "[answer] 1 0" }
steps:
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[answer] 1 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 0 0" }
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] 0 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 0 0" }
```

```yaml case
name: disableAfterCorrect stops submission after full credit
doenetML: <answer name="a" disableAfterCorrect><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1" }
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[answer] 1" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1" }
```

```yaml case
name: a section's maxNumAttempts passes to the answers in it
doenetML: <section maxNumAttempts="1"><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></section><p>$a.numSubmissions $a.creditAchieved</p>
expect: { shows: "[answer] 0 0" }
steps:
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[answer] 0 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1 0" }
    - do: typeMath
      name: mi
      value: z
      expect: { shows: "[answer] 1 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1 0" }
expectedFailures:
    js:
        ref: "#3221"
        reason: "the section's maxNumAttempts limits only its own check work: the second submission is taken"
        fails:
            - "after step 4 (submit): shows"
```

```yaml case
name: a problem's disableAfterCorrect passes to the answers in it
doenetML: <problem disableAfterCorrect><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></problem><p>$a.numSubmissions $a.creditAchieved</p>
expect: { shows: "[answer] 0 0" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] 0 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1 1" }
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[answer] 1 1" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1 1" }
expectedFailures:
    js:
        ref: "#3221"
        reason: "disableAfterCorrect is an invalid attribute on <problem> (an error), and the answer takes the next submission"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "disableAfterCorrect"'
            - 'after step 1 (typeMath): unexpected error doenet-e0004 at "disableAfterCorrect"'
            - 'after step 2 (submit): unexpected error doenet-e0004 at "disableAfterCorrect"'
            - 'after step 3 (typeMath): unexpected error doenet-e0004 at "disableAfterCorrect"'
            - "after step 4 (submit): shows"
            - 'after step 4 (submit): unexpected error doenet-e0004 at "disableAfterCorrect"'
```

```yaml case
name: an extend of an answer in another section stops at that section's maxNumAttempts, the two sharing one count
principle: INHERITANCE-1.5
doenetML: |
    <section maxNumAttempts="1"><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></section>
    <section maxNumAttempts="3"><answer name="e" extend="$a"/></section>
    <p name="p">$a.numAttemptsLeft $e.numAttemptsLeft $a.numSubmissions $e.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "1 3 0 0" }] }
steps:
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0 2 1 0" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0 2 1 0" }] } }
    - { do: submit, name: e, expect: { showsOf: [{ name: p, shows: "0 1 2 0" }] } }
expectedFailures:
    js:
        ref: "#3221"
        reason: "a section's maxNumAttempts doesn't pass down to the answers in it"
        fails:
            - "after the load: p shows"
            - "after step 2 (submit): p shows"
            - "after step 3 (submit): p shows"
            - "after step 4 (submit): p shows"
    cells:
        ref: "#3221"
        reason: "the extend stops at its source's section's maxNumAttempts, not at its own section's"
        fails:
            - "after the load: p shows"
            - "after step 2 (submit): p shows"
            - "after step 3 (submit): p shows"
            - "after step 4 (submit): p shows"
```

```yaml case
name: a section's disableAfterCorrect passes to the answers in it, at any level, and an answer's own false wins
principle: INHERITANCE-1.5
doenetML: |
    <section disableAfterCorrect>
      <div><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></div>
      <answer name="b" disableAfterCorrect="false"><mathInput name="mj"/><award><when>$mj = x</when></award></answer>
    </section>
    <p name="p">$a.disabled $a.numSubmissions $a.creditAchieved|$b.disabled $b.numSubmissions $b.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "false 0 0|false 0 0" }] }
steps:
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "false 1 0|false 0 0" }] } }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "true 2 1|false 0 0" }] } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "true 2 1|false 0 0" }] } }
    - { do: typeMath, name: mj, value: x, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "true 2 1|false 1 1" }] } }
    - { do: typeMath, name: mj, value: y, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "true 2 1|false 2 0" }] } }
expectedFailures:
    js:
        ref: "#3221"
        reason: "a section takes no disableAfterCorrect"
        fails:
            - 'unexpected error doenet-e0004 at "disableAfterCorrect"'
            - "after step 4 (submit): p shows"
            - "after step 6 (submit): p shows"
            - "after step 8 (submit): p shows"
            - "after step 10 (submit): p shows"
```

```yaml case
name: disableAfterCorrect on other divisions, a list, a div and a paragraph passes to the answers in them
principle: INHERITANCE-1.5
doenetML: |
    <subsection disableAfterCorrect><answer name="a1"><mathInput/><award>x</award></answer></subsection>
    <exercise disableAfterCorrect><answer name="a2"><mathInput/><award>x</award></answer></exercise>
    <ol disableAfterCorrect><li><answer name="a3"><mathInput/><award>x</award></answer></li></ol>
    <div disableAfterCorrect><answer name="a4"><mathInput/><award>x</award></answer></div>
    <p disableAfterCorrect><answer name="a5"><mathInput/><award>x</award></answer></p>
    <p><answer name="a6"><mathInput/><award>x</award></answer></p>
    <p name="p">$a1.disabled $a2.disabled $a3.disabled $a4.disabled $a5.disabled $a6.disabled</p>
expect: { showsOf: [{ name: p, shows: "false false false false false false" }] }
steps:
    - { do: typeMath, name: a1, value: x, expect: {} }
    - { do: typeMath, name: a2, value: x, expect: {} }
    - { do: typeMath, name: a3, value: x, expect: {} }
    - { do: typeMath, name: a4, value: x, expect: {} }
    - { do: typeMath, name: a5, value: x, expect: {} }
    - { do: typeMath, name: a6, value: x, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - { do: submit, name: a5, expect: {} }
    - { do: submit, name: a6, expect: { showsOf: [{ name: p, shows: "true true true true true false" }] } }
expectedFailures:
    js:
        ref: "#3221"
        reason: "these tags take no disableAfterCorrect, or don't pass it down"
        fails:
            - 'unexpected error doenet-e0004 at "disableAfterCorrect"'
            - "after step 12 (submit): p shows"
```

### ANSWERS-1.5: a part with nothing to weigh carries no weight

**Rule.** A scored section with no answers, or with only `weight="0"` answers, behaves exactly as
though it had `weight="0"`. Its own credit is unchanged (a section, or a whole document, with
nothing to score is complete and has full credit), but it adds nothing to the credit of the
container around it: one with no scored descendants is left out of its parent's parts and is not
one of the document's items; one whose scored descendants weigh nothing is a part of weight 0. The
rule composes: a container holding only empty containers is empty itself.
- **`weight` reports the weight a section carries:** 0 when it doesn't aggregate or has nothing to
  weigh. A `weight` written on a container that doesn't aggregate does nothing: a warning at the
  container, an info, at load, when a value decides `aggregateScores` or `sectionWideCheckWork`
  (DIAGNOSTICS-2.9). An aggregating container with nothing to weigh gets no diagnostic.
- **A section's `creditAchieved` reports its credit whether or not it aggregates:** the weighted
  credit of what it holds. `weight` says whether it counts as one part of the score around it.
- **A `<cascade>` reveals its steps without changing how the document is scored.** A step
  aggregates only when its author says so (`aggregateScores`, `sectionWideCheckWork`, a
  `<problem>`); otherwise its answers count individually. A step completes when its answers'
  weighted progress does, a prose step when it is shown, and a `weight="0"` answer doesn't count
  toward completion.
- **An answer the author's mistake breaks is left out.** An answer that an error in its DoenetML
  leaves with nothing to submit (`<answer extend="$nothing"/>`, or one holding only an unknown tag)
  isn't one of the parts of the container around it, nor one of the document's items: the rest is
  scored as if it weren't written. An answer that still works beside an error in it (DIAGNOSTICS-2.5)
  counts as any answer does.
- **An answer inside a `<solution>` is left out of the document's credit,** opened or not: it is part
  of what the author shows, not of what is asked.
- **A section with nothing to score is complete,** its title in the completed color, unless it
  has `colorCorrectness="false"`, which turns off its title's completion color as it turns off
  the correctness colors of the answers in it.

**Examples.**
| Written | Result |
|---|---|
| `<document name="d"><problem><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></problem><problem><p>Read this.</p></problem><p>$d.creditAchieved</p></document>` | shows `Read this. 0`. Type `x` in `mi`, submit `a`: `Read this. 1` |
| `<document name="d"><p>Read this. $d.creditAchieved</p></document>` | shows `Read this. 1` |
| `<section name="s"><p>hi</p></section><problem name="p"><p>text</p></problem><p>$s.weight $p.weight</p>` | shows `hi text 0 0` |
| `<section weight="2"><answer><mathInput/><award><when>true</when></award></answer></section>` | a warning at the `<section>` (today `w0254`) |
| `<section name="s"><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer name="b"><mathInput name="mj"/><award><when>$mj = y</when></award></answer></section><p>$s.creditAchieved</p>` | type `x` in `mi`, submit `a`: `0.5` |

**Why.** A student shouldn't lose credit for a mistake of the author's, who sees the error anyway. A
cascade's prose steps, scored, gave an activity credit before any input; a section with
nothing to answer shouldn't change the score around it.

**Related.** ANSWERS-1.4, DIAGNOSTICS-2.2, DIAGNOSTICS-2.8, INHERITANCE-1.10.

**Status.** Known violations: #2811 (a section that doesn't aggregate reads `creditAchieved` `0`),
#2757 (`colorCorrectness="false"` doesn't turn off a section title's completion color), #4818 (the
cells core: beside an answer broken by an error, the document's credit is 1 until another is
submitted), #5236 (both cores: an answer in a `<solution>` counts).

**Cases.**

```yaml case
name: a problem with nothing to score adds no weight
doenetML: <document name="d"><problem><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer></problem><problem><p>Read this.</p></problem><p>$d.creditAchieved</p></document>
expect: { shows: "[answer] Read this. 0" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] Read this. 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] Read this. 1" }
```

```yaml case
name: a document with nothing to score has full credit
doenetML: <document name="d"><p>Read this. $d.creditAchieved</p></document>
expect: { shows: Read this. 1 }
```

```yaml case
name: a paragraph with check work and nothing to score has full credit
doenetML: <p name="p" sectionWideCheckWork>no answers here</p><p>$p.creditAchieved</p>
expect: { shows: "no answers here 1" }
```

```yaml case
name: weight reports the weight carried
doenetML: <section name="s"><p>hi</p></section><problem name="p"><p>text</p></problem><p>$s.weight $p.weight</p>
expect: { shows: hi text 0 0 }
```

```yaml case
name: a weight on a container that doesn't aggregate is a warning
doenetML: <section weight="2"><answer><mathInput/><award><when>true</when></award></answer></section>
expect:
    shows: "[answer]"
    diagnostics:
        - level: warning
          marks: <section weight="2"><answer><mathInput/><award><when>true</when></award></answer></section>
          code: doenet-w0254
```

```yaml case
name: a section's creditAchieved whether or not it aggregates
doenetML: <section name="s"><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer name="b"><mathInput name="mj"/><award><when>$mj = y</when></award></answer></section><p>$s.creditAchieved</p>
expect: { shows: "[answer] [answer] 0" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] [answer] 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] 0.5" }
expectedFailures:
    js:
        ref: "#2811"
        reason: "a section that doesn't aggregate reads creditAchieved 0"
        fails:
            - "after step 2 (submit): shows"
```

```yaml case
name: a section's weight is the weight it carries
doenetML: |
    <problem name="weighted" weight="3"><answer>x</answer></problem>
    <problem name="defaulted"><answer>x</answer></problem>
    <problem name="empty" weight="3"><p>No answers.</p></problem>
    <problem name="allZero" weight="3"><answer weight="0">x</answer></problem>
    <problem name="nested" weight="3"><section aggregateScores><p>No answers.</p></section></problem>
    <section name="plain"><answer>x</answer></section>
    <section name="aggregating" aggregateScores weight="2"><answer>x</answer></section>
    <p>$weighted.weight $defaulted.weight $empty.weight $allZero.weight $nested.weight $plain.weight $aggregating.weight</p>
expect: { shows: "[answer] [answer] No answers. [answer] No answers. [answer] [answer] 3 1 0 0 0 0 2" }
```

```yaml case
principle: DIAGNOSTICS-2.4
name: every weight on a container that doesn't aggregate is ignored, with a warning, weight 0 too
doenetML: |
    <section name="s" weight="3"><answer>x</answer></section>
    <p name="p" weight="2"><answer>y</answer></p>
    <div name="d" weight="0"><answer>z</answer></div>
    <p>$s.weight $p.weight $d.weight</p>
expect:
    shows: "[answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: warning, marks: <section name="s" weight="3"><answer>x</answer></section>, code: doenet-w0254 }
        - { level: warning, marks: <p name="p" weight="2"><answer>y</answer></p>, code: doenet-w0254 }
        - { level: warning, marks: <div name="d" weight="0"><answer>z</answer></div>, code: doenet-w0254 }
```

```yaml case
name: a section counts with the weight it carries, and the answers of one that doesn't aggregate on their own
doenetML: |
    <document name="doc">
        <section weight="5"><answer name="a1">1</answer></section>
        <problem weight="3"><answer name="a2">2</answer></problem>
        <answer name="a3">3</answer>
    </document>
expect:
    shows: "[answer] [answer] [answer]"
    references:
        - { ref: $doc.creditAchieved, value: 0 }
    diagnostics:
        - &ignored { level: warning, marks: <section weight="5"><answer name="a1">1</answer></section>, code: doenet-w0254 }
steps:
    - { do: typeMath, name: a1, value: "1", expect: { diagnostics: [*ignored] } }
    - do: submit
      name: a1
      expect:
          references:
              - { ref: $doc.creditAchieved, value: 0.2 }
          diagnostics: [*ignored]
    - { do: typeMath, name: a2, value: "2", expect: { diagnostics: [*ignored] } }
    - do: submit
      name: a2
      expect:
          references:
              - { ref: $doc.creditAchieved, value: 0.8 }
          diagnostics: [*ignored]
```

```yaml case
name: a step a cascade holds back counts in the document's score
doenetML: |
    <document name="d">
        <cascade>
            <p><answer name="a"><mathInput name="ma"/><award><when>$ma = x</when></award></answer></p>
            <p><answer name="b"><mathInput name="mb"/><award><when>$mb = y</when></award></answer></p>
            <p><answer name="c"><mathInput name="mc"/><award><when>$mc = z</when></award></answer></p>
        </cascade>
    </document>
expect:
    references:
        - { ref: $d.creditAchieved, value: 0 }
steps:
    - { do: typeMath, name: ma, value: x, expect: { references: [{ ref: $d.creditAchieved, value: 0 }] } }
    - do: submit
      name: a
      expect:
          references:
              - { ref: $d.creditAchieved, value: 0.3333333333333333 }
```

```yaml case
principle: DIAGNOSTICS-2.4
name: a cascade's steps don't aggregate, so a weight on one needs aggregateScores
doenetML: |
    <section aggregateScores>
        <cascade>
            <p name="step1" weight="3"><answer>1</answer></p>
            <p name="step2"><answer>2</answer></p>
            <p name="step3" weight="3" aggregateScores><answer>3</answer></p>
            <p name="prose" weight="2" aggregateScores>Some prose.</p>
        </cascade>
    </section>
expect:
    shows: "[answer]"
    references:
        - { ref: $step1.weight, value: 0 }
        - { ref: $step2.weight, value: 0 }
        - { ref: $step3.weight, value: 3 }
        - { ref: $prose.weight, value: 0 }
    diagnostics:
        - { level: warning, marks: <p name="step1" weight="3"><answer>1</answer></p>, code: doenet-w0254 }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: a weight that may be ignored, as an input decides aggregateScores, is an info at load, which stays when it aggregates
doenetML: |
    <booleanInput name="agg"/>
    <section name="s" weight="3" aggregateScores="$agg"><answer>x</answer></section>
    <p>$s.weight</p>
expect:
    shows: "[false] [answer] 0"
    diagnostics:
        - &info { level: info, marks: <section name="s" weight="3" aggregateScores="$agg"><answer>x</answer></section>, code: doenet-w0254 }
steps:
    - { do: setBoolean, name: agg, value: true, expect: { shows: "[true] [answer] 3" } }
    - do: setBoolean
      name: agg
      value: false
      expect: { shows: "[false] [answer] 0" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (setBoolean): no info at "<section name=\"s\" weight=\"3\" aggregateScores=\"$agg\"><answer>x</answer></section>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<section name=\"s\" weight=\"3\" aggregateScores=\"$agg\"><answer>x</answer></section>"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: an ignored weight is a warning when aggregateScores references a value written in the document
doenetML: |
    <boolean name="agg">false</boolean>
    <section name="s" weight="3" aggregateScores="$agg"><answer>x</answer></section>
    <p>$s.weight</p>
expect:
    shows: "false [answer] 0"
    diagnostics:
        - { level: warning, marks: <section name="s" weight="3" aggregateScores="$agg"><answer>x</answer></section>, code: doenet-w0254 }
```

```yaml case
name: the weight follows the answers as they appear
doenetML: |
    <booleanInput name="show"/>
    <problem name="prob" weight="3"><conditionalContent condition="$show"><answer>x</answer></conditionalContent></problem>
    <p>$prob.weight</p>
expect: { shows: "[false] 0" }
steps:
    - { do: setBoolean, name: show, value: true, expect: { shows: "[true] [answer] 3" } }
```

```yaml case
name: a reference to the weight reads the weight carried
doenetML: |
    <problem name="prob" weight="3"><answer weight="0">x</answer></problem>
    <section name="sec" weight="2"><answer>y</answer></section>
    <number>$prob.weight</number> <number>$sec.weight</number>
expect:
    shows: "[answer] [answer] 0 0"
    diagnostics:
        - { level: warning, marks: <section name="sec" weight="2"><answer>y</answer></section>, code: doenet-w0254 }
```

```yaml case
principle: NAMES-1.7
name: an answer weighted by its own section's weight is circular
doenetML: <problem name="prob" weight="3"><answer weight="$prob.weight">x</answer></problem>
expect:
    diagnostics:
        - { level: error, marks: $prob.weight, code: doenet-e0005 }
```

```yaml case
name: a document's credit counts each answer in sections that don't aggregate, however deep, by its own weight
principle: answer.weight
doenetML: |
    <document name="d"><section><answer name="a">1</answer><answer name="b" weight="2">2</answer><subsection><answer name="c">3</answer></subsection></section><answer name="e">4</answer><p name="p">$d.creditAchieved $d.percentCreditAchieved</p></document>
expect: { showsOf: [{ name: p, shows: "0 0" }] }
steps:
    - { do: typeMath, name: b, value: "2", expect: { showsOf: [{ name: p, shows: "0 0" }] } }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "0.4 40" }] } }
    - { do: typeMath, name: c, value: "3", expect: { showsOf: [{ name: p, shows: "0.4 40" }] } }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "0.6 60" }] } }
```

```yaml case
name: an answer broken by an error in it is left out of the score of its section and of the document
principle: DIAGNOSTICS-2.5
doenetML: |
    <document name="d">
      <problem name="pr"><answer><foo/></answer><answer extend="$nothing"/><answer name="b"><mathInput name="m"/><award>1</award></answer></problem>
      <p name="p">$pr.creditAchieved $d.creditAchieved</p>
    </document>
expect:
    showsOf: [{ name: p, shows: "0 0" }]
    diagnostics: &d
        - { level: error, marks: <foo/> }
        - { level: error, marks: $nothing }
steps:
    - { do: typeMath, name: m, value: "1", expect: { diagnostics: *d } }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "1 1" }], diagnostics: *d } }
expectedFailures:
    cells:
        ref: "#4818"
        reason: "the document's credit is 1 at the load, before the answer that isn't broken is submitted"
        fails:
            - "after the load: p shows"
```

```yaml case
name: an answer inside a solution is left out of the document's credit
doenetML: |
    <document name="d"><answer name="a"><mathInput name="ma"/><award>1</award></answer><solution name="s"><answer name="b"><mathInput name="mb"/><award>2</award></answer></solution><p name="p">$d.creditAchieved</p></document>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: typeMath, name: ma, value: "1", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: open, name: s, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "1" }] } }
expectedFailures:
    js:
        ref: "#5236"
        reason: "the answer in the solution counts in the credit once the solution is opened"
        fails:
            - "after step 3 (open): p shows"
            - "after step 4 (submit): p shows"
    cells:
        ref: "#5236"
        reason: "the answer in the solution counts in the credit"
        fails:
            - "after step 2 (submit): p shows"
            - "after step 3 (open): p shows"
            - "after step 4 (submit): p shows"
```

```yaml case
name: the answers in a cascade, and in one nested in it, count one each for the section around it, as without the cascade, and a step with nothing to weigh adds nothing
principle: cascade.num-completed
doenetML: |
    <document name="d"><section name="s" aggregateScores><cascade name="c"><p>prose</p><p><answer name="a1">1</answer></p><cascadeMessage>m</cascadeMessage><ul><li>more</li></ul><p><answer weight="0">0</answer></p><cascade><p><answer name="a2">2</answer></p><p><answer name="a3">3</answer></p></cascade></cascade><p><answer name="a4">4</answer></p></section>
    <p name="p">$s.creditAchieved $d.creditAchieved|$c.numCompleted</p></document>
expect: { showsOf: [{ name: p, shows: "0 0|1" }] }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: submit, name: a1, expect: { showsOf: [{ name: p, shows: "0.25 0.25|4" }] } }
    - { do: typeMath, name: a2, value: "2", expect: {} }
    - { do: submit, name: a2, expect: { showsOf: [{ name: p, shows: "0.5 0.5|4" }] } }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: submit, name: a3, expect: { showsOf: [{ name: p, shows: "0.75 0.75|5" }] } }
    - { do: typeMath, name: a4, value: "4", expect: {} }
    - { do: submit, name: a4, expect: { showsOf: [{ name: p, shows: "1 1|5" }] } }
```

```yaml case
name: a cascade's steps with aggregateScores count as one part each for the section, or the document, around the cascade
doenetML: |
    <document name="d"><section name="s" aggregateScores><cascade><section name="t" aggregateScores><answer name="a1">1</answer><answer name="a2">2</answer></section><section aggregateScores><answer name="a3">3</answer></section></cascade><answer name="a4">4</answer></section>
    <cascade><section aggregateScores><answer name="b1">1</answer><answer name="b2">2</answer></section></cascade><p name="p">$t.creditAchieved $s.creditAchieved $d.creditAchieved</p></document>
expect: { showsOf: [{ name: p, shows: "0 0 0" }] }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: submit, name: a1, expect: { showsOf: [{ name: p, shows: "0.5 0.167 0.0833" }] } }
    - { do: typeMath, name: a2, value: "2", expect: {} }
    - { do: submit, name: a2, expect: { showsOf: [{ name: p, shows: "1 0.333 0.167" }] } }
    - { do: typeMath, name: b1, value: "1", expect: {} }
    - { do: submit, name: b1, expect: { showsOf: [{ name: p, shows: "1 0.333 0.417" }] } }
```

```yaml case
name: an aggregating section or problem with nothing to score has full credit of its own, and adds nothing to the section or the document around it
doenetML: |
    <document name="d"><problem name="e"/><section name="z" aggregateScores><answer weight="0">1</answer></section>
    <section name="s" aggregateScores><answer name="a">1</answer><subsection name="t" aggregateScores><p>hi</p></subsection></section>
    <p name="p">$d.creditAchieved $e.creditAchieved $z.creditAchieved $t.creditAchieved $s.creditAchieved</p></document>
expect: { showsOf: [{ name: p, shows: "0 1 1 1 0" }] }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1 1 1 1 1" }] } }
```

```yaml case
name: a problem whose answers weigh nothing counts in a check work, a section and a cascade as one written with weight 0 does
doenetML: |
    <section name="s" sectionWideCheckWork><answer name="a">1</answer><problem name="z"><answer name="b" weight="0">1</answer></problem></section>
    <section name="t" sectionWideCheckWork><answer name="c">1</answer><problem name="y" weight="0"><answer name="e">1</answer></problem></section>
    <section name="u" aggregateScores><cascade><p>Read.</p><problem><answer name="f">1</answer></problem><problem><answer name="g" weight="0">1</answer></problem><p><answer name="h">1</answer></p></cascade></section>
    <p name="p">$s.creditAchieved $t.creditAchieved $u.creditAchieved $z.weight $y.weight</p>
expect: { showsOf: [{ name: p, shows: "0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: typeMath, name: b, value: "2", expect: {} }
    - { do: submit, name: s, expect: { showsOf: [{ name: p, shows: "1 0 0 0 0" }], renders: { s: { checkWork: { state: correct } } } } }
    - { do: typeMath, name: c, value: "1", expect: {} }
    - { do: typeMath, name: e, value: "2", expect: {} }
    - { do: submit, name: t, expect: { showsOf: [{ name: p, shows: "1 1 0 0 0" }], renders: { t: { checkWork: { state: correct } } } } }
    - { do: typeMath, name: f, value: "1", expect: {} }
    - { do: submit, name: f, expect: { showsOf: [{ name: p, shows: "1 1 0.5 0 0" }] } }
    - { do: typeMath, name: g, value: "2", expect: {} }
    - { do: submit, name: g, expect: { showsOf: [{ name: p, shows: "1 1 0.5 0 0" }] } }
```

### ANSWERS-1.6: a value compares as written: a lone value never matches a set

**Rule.** A value compares as written, in any comparison of maths: an award, a `<when>`, `=` and
`≠`, and membership and containment. A lone value never matches a set: `{x}` is a set of one,
distinct from `x`. Round, square and angle brackets around one value are only grouping, so
`(x)`, `[x]` and `⟨x⟩` are `x`. Sets compare as sets: order and repeated elements don't matter,
except under `symbolicEquality`, where each element counts as often as it is written. A relation
that needs a set on one side (`∈`, `⊂`, `⊆`, …) and gets a lone value there is false, and its
negation true, so `x ∈ x` is false. `NaN`, a number with no value, equals nothing, another `NaN`
included (decided on #3250): an award or a `<when>` that compares a `NaN` response with a `NaN`
earns nothing.

**Examples.**
| Response | Award `x` | Award `{x}` |
|---|---|---|
| `x` | match | no match |
| `(x)`, `[x]`, `⟨x⟩` | match | no match |
| `{x}` | no match | match |

| Written | Result |
|---|---|
| `<answer name="a"><mathInput name="mi" prefill="{x}"/><award>{x}</award></answer><answer name="b"><mathInput name="mj" prefill="{x}"/><award>x</award></answer><answer name="c"><mathInput name="mk" prefill="(x)"/><award>x</award></answer><answer name="d"><mathInput name="ml" prefill="x"/><award>{x}</award></answer><p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>` | submit each: `1 0 1 0` |
| `<answer name="a"><mathInput name="mi" prefill="{HT, TH, TH}"/><award>{HT, TH}</award></answer><answer name="b" symbolicEquality><mathInput name="mj" prefill="{HT, TH, TH}"/><award>{HT, TH}</award></answer><p>$a.creditAchieved $b.creditAchieved</p>` | submit each: `1 0` |

**Related.** ANSWERS-1.3, ANSWERS-1.8, VALUES-1.3.

**Status.** Known violations: #2830 (membership and containment still read a lone value as a set of
one, and `∋`, `⊆`, `⊇` aren't evaluated), #2818 (under `symbolicEquality`, `numSignErrorsMatched`
makes `x = x` false), #3757 (the JavaScript core: under `matchByExactPositions` a set is compared in
order).

**Cases.**

```yaml case
name: a lone value never matches a set; brackets only group
doenetML: <answer name="a"><mathInput name="mi" prefill="{x}"/><award>{x}</award></answer><answer name="b"><mathInput name="mj" prefill="{x}"/><award>x</award></answer><answer name="c"><mathInput name="mk" prefill="(x)"/><award>x</award></answer><answer name="d"><mathInput name="ml" prefill="x"/><award>{x}</award></answer><answer name="e"><mathInput name="mm" prefill="(x)"/><award>{x}</award></answer><answer name="f"><mathInput name="mn" prefill="[x]"/><award>{x}</award></answer><answer name="g"><mathInput name="mo" prefill="⟨x⟩"/><award>{x}</award></answer><p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0" }
steps:
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 0 0 0 0 0" }
    - do: submit
      name: b
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 0 0 0 0 0" }
    - do: submit
      name: c
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 1 0 0 0 0" }
    - do: submit
      name: d
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 1 0 0 0 0" }
    - do: submit
      name: e
      expect: {}
    - do: submit
      name: f
      expect: {}
    - do: submit
      name: g
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 1 0 0 0 0" }
```

```yaml case
name: a NaN response compared with a NaN award earns nothing
doenetML: <mathInput name="mi" prefill="0/0"/><answer name="a"><award><when><number>$mi</number> = <number>0/0</number></when></award></answer><answer name="b"><mathInput name="mj" prefill="0/0"/><award><number>0/0</number></award></answer><p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[\\frac{0}{0}] [answer] [answer] 0 0" }
steps:
    - { do: submit, name: a, expect: { shows: "[\\frac{0}{0}] [answer] [answer] 0 0" } }
    - { do: submit, name: b, expect: { shows: "[\\frac{0}{0}] [answer] [answer] 0 0" } }
expectedFailures:
    js:
        ref: "#5124"
        reason: "NaN equals NaN: each answer earns 1"
        fails:
            - "after step 1 (submit): shows"
            - "after step 2 (submit): shows"
```

```yaml case
name: sets compare as sets, except under symbolicEquality
doenetML: <answer name="a"><mathInput name="mi" prefill="{HT, TH, TH}"/><award>{HT, TH}</award></answer><answer name="b" symbolicEquality><mathInput name="mj" prefill="{HT, TH, TH}"/><award>{HT, TH}</award></answer><p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] 1 0" }
    - do: submit
      name: b
      expect: { shows: "[answer] [answer] 1 0" }
```

```yaml case
name: a boolean compares sets as sets, and a lone value never as a set
doenetML: <p><boolean>{1, 2, 2} = {2, 1}</boolean>|<boolean symbolicEquality>{1, 2, 2} = {2, 1}</boolean>|<boolean>x = {x}</boolean>|<boolean>x != {x}</boolean>|<boolean>(x) = x</boolean>|<boolean>(x) = {x}</boolean>|<boolean>[x] = x</boolean></p>
expect: { shows: "true|false|false|true|true|false|true" }
```

```yaml case
name: an award for a lone value isn't an award for a set of one, with or without symbolicEquality
doenetML: |
  <answer name="a"><mathInput prefill="HT"/><award name="a1">{HT}</award><award credit="0" name="a0">HT</award></answer>
  <answer name="b"><mathInput prefill="{HT}"/><award name="b1">{HT}</award><award credit="0" name="b0">HT</award></answer>
  <answer name="c" symbolicEquality><mathInput prefill="HT"/><award name="c1">{HT}</award><award credit="0" name="c0">HT</award></answer>
  <answer name="d" symbolicEquality><mathInput prefill="{HT}"/><award name="d1">{HT}</award><award credit="0" name="d0">HT</award></answer>
  <p>$a.creditAchieved $a1 $a0|$b.creditAchieved $b1 $b0|$c.creditAchieved $c1 $c0|$d.creditAchieved $d1 $d0</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 false false|0 false false|0 false false|0 false false" }
steps:
  - { do: submit, name: a, expect: {} }
  - { do: submit, name: b, expect: {} }
  - { do: submit, name: c, expect: {} }
  - do: submit
    name: d
    expect: { shows: "[answer] [answer] [answer] [answer] 0 false true|1 true false|0 false true|1 true false" }
```

```yaml case
name: brackets only group, and a lone value never matches a set, under symbolicEquality too
doenetML: |
  <answer name="a"><mathInput prefill="[x]"/>x</answer>
  <answer name="b"><mathInput prefill="⟨x⟩"/>x</answer>
  <answer name="c" symbolicEquality><mathInput prefill="x"/>x</answer>
  <answer name="d" symbolicEquality><mathInput prefill="(x)"/>x</answer>
  <answer name="e" symbolicEquality><mathInput prefill="[x]"/>x</answer>
  <answer name="f" symbolicEquality><mathInput prefill="⟨x⟩"/>x</answer>
  <answer name="g" symbolicEquality><mathInput prefill="{x}"/>x</answer>
  <answer name="h" symbolicEquality><mathInput prefill="x"/>{x}</answer>
  <answer name="i" symbolicEquality><mathInput prefill="[x]"/>{x}</answer>
  <answer name="j" symbolicEquality><mathInput prefill="{x}"/>{x}</answer>
  <answer name="k" symbolicEquality><mathInput prefill="(x)"/>{x}</answer>
  <answer name="l" symbolicEquality><mathInput prefill="⟨x⟩"/>{x}</answer>
  <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved $h.creditAchieved $i.creditAchieved $j.creditAchieved $k.creditAchieved $l.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0 0 0 0 0 0" }
steps:
  - { do: submit, name: a, expect: {} }
  - { do: submit, name: b, expect: {} }
  - { do: submit, name: c, expect: {} }
  - { do: submit, name: d, expect: {} }
  - { do: submit, name: e, expect: {} }
  - { do: submit, name: f, expect: {} }
  - { do: submit, name: g, expect: {} }
  - { do: submit, name: h, expect: {} }
  - { do: submit, name: i, expect: {} }
  - { do: submit, name: j, expect: {} }
  - { do: submit, name: k, expect: {} }
  - do: submit
    name: l
    expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 1 1 0 0 0 1 0 0" }
```

```yaml case
name: a lone value gets no partial credit against a set, and a set in a when doesn't match it
doenetML: |
  <answer name="a" matchPartial><mathInput prefill="x"/>{x, y}</answer>
  <answer name="b" matchPartial><mathInput prefill="{x}"/>{x, y}</answer>
  <answer name="c" matchPartial><mathInput prefill="{y,x}"/>{x, y}</answer>
  <answer name="d" matchPartial symbolicEquality><mathInput prefill="x"/>{x, y}</answer>
  <answer name="e" matchPartial symbolicEquality><mathInput prefill="{x}"/>{x, y}</answer>
  <answer name="f" matchPartial symbolicEquality><mathInput prefill="{y,x}"/>{x, y}</answer>
  <answer name="g"><mathInput name="mg" prefill="HT"/><award><when>$mg = {HT}</when></award></answer>
  <answer name="h"><mathInput name="mh" prefill="{HT}"/><award><when>$mh = {HT}</when></award></answer>
  <answer name="i" symbolicEquality><mathInput name="mi" prefill="HT"/><award><when>$mi = {HT}</when></award></answer>
  <answer name="j" symbolicEquality><mathInput name="mj" prefill="{HT}"/><award><when>$mj = {HT}</when></award></answer>
  <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved $h.creditAchieved $i.creditAchieved $j.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0 0 0 0" }
steps:
  - { do: submit, name: a, expect: {} }
  - { do: submit, name: b, expect: {} }
  - { do: submit, name: c, expect: {} }
  - { do: submit, name: d, expect: {} }
  - { do: submit, name: e, expect: {} }
  - { do: submit, name: f, expect: {} }
  - { do: submit, name: g, expect: {} }
  - { do: submit, name: h, expect: {} }
  - { do: submit, name: i, expect: {} }
  - do: submit
    name: j
    expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0.5 1 0 0.5 1 0 1 0 1" }
```

```yaml case
name: repeated elements count only under symbolicEquality, in the award and the response
doenetML: |
  <answer name="a"><mathInput prefill="{TH,HT}"/>{HT, TH}</answer>
  <answer name="b"><mathInput prefill="{HT,TH,TH}"/>{HT, TH}</answer>
  <answer name="c"><mathInput prefill="{HT}"/>{HT, TH}</answer>
  <answer name="d"><mathInput prefill="{2,1,1,2}"/>{1, 2, 2}</answer>
  <answer name="e"><mathInput prefill="{1}"/>{1, 2, 2}</answer>
  <answer name="f" symbolicEquality><mathInput prefill="{TH,HT}"/>{HT, TH}</answer>
  <answer name="g" symbolicEquality><mathInput prefill="{HT,TH,TH}"/>{HT, TH}</answer>
  <answer name="h" symbolicEquality><mathInput prefill="{HT,HT}"/>{HT, TH}</answer>
  <answer name="i" symbolicEquality><mathInput prefill="{2,2,1}"/>{1, 2, 2}</answer>
  <answer name="j" symbolicEquality><mathInput prefill="{1,2}"/>{1, 2, 2}</answer>
  <answer name="k" symbolicEquality><mathInput prefill="{1,2,2,2}"/>{1, 2, 2}</answer>
  <answer name="l"><mathInput prefill="HT"/>{HT, TH}</answer>
  <answer name="m"><mathInput prefill="{1,1,2}"/>{1, 2, 2}</answer>
  <answer name="n" symbolicEquality><mathInput prefill="{1,1,2}"/>{1, 2, 2}</answer>
  <answer name="o" symbolicEquality><mathInput prefill="{HT}"/>{HT, TH}</answer>
  <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved|$f.creditAchieved $g.creditAchieved $h.creditAchieved $i.creditAchieved $j.creditAchieved $k.creditAchieved|$l.creditAchieved $m.creditAchieved $n.creditAchieved $o.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0|0 0 0 0 0 0|0 0 0 0" }
steps:
  - { do: submit, name: a, expect: {} }
  - { do: submit, name: b, expect: {} }
  - { do: submit, name: c, expect: {} }
  - { do: submit, name: d, expect: {} }
  - { do: submit, name: e, expect: {} }
  - { do: submit, name: f, expect: {} }
  - { do: submit, name: g, expect: {} }
  - { do: submit, name: h, expect: {} }
  - { do: submit, name: i, expect: {} }
  - { do: submit, name: j, expect: {} }
  - { do: submit, name: k, expect: {} }
  - { do: submit, name: l, expect: {} }
  - { do: submit, name: m, expect: {} }
  - { do: submit, name: n, expect: {} }
  - do: submit
    name: o
    expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 0|1 0 0 1 0 0|0 1 0 0" }
```

```yaml case
name: under symbolicEquality repeated elements count in partial credit, and after simplifying
doenetML: |
  <answer name="a" matchPartial symbolicEquality><mathInput prefill="{2,1,2}"/>{1, 2, 2}</answer>
  <answer name="b" matchPartial symbolicEquality><mathInput prefill="{1,2}"/>{1, 2, 2}</answer>
  <answer name="c" matchPartial symbolicEquality><mathInput prefill="{1,1,2,2}"/>{1, 2, 2}</answer>
  <answer name="d" matchPartial symbolicEquality><mathInput prefill="{2,2,2,2}"/>{1, 2, 2}</answer>
  <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
  <p><boolean symbolicEquality simplifyOnCompare="full">{2, 1+1} = {2}</boolean>|<boolean symbolicEquality simplifyOnCompare="full">{2, 1+1} = {2, 2}</boolean>|<boolean symbolicEquality>{1, 2, 2} = {2, 1, 2}</boolean>|<boolean>{1, 2, 2} != {2, 1}</boolean>|<boolean symbolicEquality>{1, 2, 2} != {2, 1}</boolean></p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0 false|true|true|false|true" }
steps:
  - { do: submit, name: a, expect: {} }
  - { do: submit, name: b, expect: {} }
  - { do: submit, name: c, expect: {} }
  - do: submit
    name: d
    expect:
        shows: "[answer] [answer] [answer] [answer] 1 0.667 0.75 0.5 false|true|true|false|true"
        references:
            - { ref: $b.creditAchieved, value: 0.6666666666666666 }
```

```yaml case
name: matched blanks in a set count as often as written under symbolicEquality
principle: VALUES-1.3
doenetML: |
  <answer name="a" matchBlanks><mathInput prefill="{x,}"/>{x, ()}</answer>
  <answer name="b" matchBlanks><mathInput prefill="{x,,}"/>{x, ()}</answer>
  <answer name="c" matchBlanks symbolicEquality><mathInput prefill="{x,}"/>{x, ()}</answer>
  <answer name="d" matchBlanks symbolicEquality><mathInput prefill="{x,,}"/>{x, ()}</answer>
  <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
  - { do: submit, name: a, expect: {} }
  - { do: submit, name: b, expect: {} }
  - { do: submit, name: c, expect: {} }
  - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 1 1 1 0" } }
```

```yaml case
name: a lone value never equals a set in a boolean, in a set or a tuple either
doenetML: |
  <p><boolean>{x} = {x}</boolean>|<boolean>{x} = x</boolean>|<boolean symbolicEquality>x = {x}</boolean>|<boolean>{{x}} = {x}</boolean>|<boolean>{{x}, {x}} = {{x}}</boolean>|<boolean>({1, 2}, 3) = ({2, 1}, 3)</boolean>|<boolean>(1, 3) = ({1}, 3)</boolean>|<boolean>{1} = [[1]]</boolean></p>
expect: { shows: "true|false|false|false|true|true|false|false" }
```

```yaml case
name: membership and containment compare a set's elements as equality does
doenetML: |
  <p><boolean>x elementof {{x}, y}</boolean>|<boolean>x notelementof {{x}, y}</boolean>|<boolean symbolicEquality>x elementof {{x}, y}</boolean>|<boolean>{x} subset {{x}, y}</boolean>|<boolean>{{x}} subset {x, y}</boolean>|<boolean>{x} elementof {{x}, y}</boolean></p>
expect: { shows: "false|true|false|false|false|true" }
```

```yaml case
name: membership and containment need a set, and a lone value isn't one
doenetML: |
  <p><boolean>x elementof x</boolean>|<boolean>x subset {x, y}</boolean>|<boolean>{x} elementof {{x}, y}</boolean>|<boolean>{x} subset {x, y}</boolean></p>
expect: { shows: "false|false|true|true" }
expectedFailures:
    js:
        ref: "#2830"
        reason: "a lone value on the right of ∈, or the left of ⊂, is read as a set of one: x ∈ x and x ⊂ {x, y} are true"
        fails:
            - "after the load: shows"
```

```yaml case
name: a set with a blank element is compared by value, its blank equal to nothing
principle: VALUES-1.3
doenetML: |
  <answer name="a"><mathInput prefill="{x,}"/>{x}</answer>
  <answer name="b"><mathInput prefill="{x,x,}"/>{x}</answer>
  <answer name="c" matchPartial><mathInput prefill="{x,}"/>{x, y}</answer>
  <answer name="d" matchPartial><mathInput prefill="{,}"/>{x, y}</answer>
  <answer name="e" matchBlanks><mathInput prefill="{,x}"/>{x, ()}</answer>
  <answer name="f" symbolicEquality><mathInput prefill="{x,}"/>{x, y}</answer>
  <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0" }
steps:
  - { do: submit, name: a, expect: {} }
  - { do: submit, name: b, expect: {} }
  - { do: submit, name: c, expect: {} }
  - { do: submit, name: d, expect: {} }
  - { do: submit, name: e, expect: {} }
  - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 0 0 0.5 0 1 0" } }
```

### ANSWERS-1.7: an answer's `<label>`, `<shortDescription>` and `<description>` go to its one written input

**Rule.** A `<label>` written in an answer labels the one input written in it, when that input has
no label of its own. With several inputs, or an input with a label of its own, it labels none: a
warning at load at the `<label>`. A copied or extended answer's own `<label>` labels its input.

A `<shortDescription>` written in an answer goes to that input the same way: it names the one input
written in it, when that input has no short description of its own. With several inputs, or an
input with a short description of its own, it names none: a warning at load at the
`<shortDescription>`. (In an answer that makes its own input, it names that input:
`shortDescription.names`.)

A `<description>` written in an answer goes to that input the same way: it describes the one input
written in it, when that input has no description of its own. With several inputs, or an input with
a description of its own, it describes none: a warning at load at the `<description>`. (In an
answer that makes its own input, it describes that input: `description.written`.)

**Examples.**
| Written | Result |
|---|---|
| `<answer><label>Speed</label><mathInput/><mathInput/><award><when>true</when></award></answer>` | a warning at `<label>Speed</label>` (today `w0209`) |
| `<answer><label>Speed</label><mathInput><label>v</label></mathInput><award><when>true</when></award></answer>` | a warning at `<label>Speed</label>` (today `w0209`) |
| `<answer><shortDescription>Speed</shortDescription><mathInput/><award>x</award></answer>` | the math input is named "Speed" |
| `<answer><shortDescription>Speed</shortDescription><mathInput/><mathInput/><award><when>true</when></award></answer>` | a warning at `<shortDescription>Speed</shortDescription>` |
| `<answer><description><p>Use m/s.</p></description><mathInput/><award>x</award></answer>` | the math input is described by "Use m/s." |
| `<answer><description><p>Use m/s.</p></description><mathInput/><mathInput/><award><when>true</when></award></answer>` | a warning at `<description><p>Use m/s.</p></description>` |

**Related.** ANSWERS-1.3, DIAGNOSTICS-2.1, DIAGNOSTICS-1.3.

**Status.** Known violations: #2580 (an input written inside a `<group>` in the answer, or with
`copy`, doesn't take the label, with no warning), #2754 (a copy's own hidden `<label>` falls
through to the source's), #4249 (an answer's `<shortDescription>` and `<description>` go to no
input written in it, with no warning).

**Cases.**

```yaml case
name: with several inputs, the answer's label labels none
doenetML: <answer><label>Speed</label><mathInput/><mathInput/><award><when>true</when></award></answer>
expect:
    shows: "[answer]"
    diagnostics:
        - { level: warning, marks: <label>Speed</label>, code: doenet-w0209 }
```

```yaml case
name: an input with a label of its own isn't labeled by the answer
doenetML: <answer><label>Speed</label><mathInput><label>v</label></mathInput><award><when>true</when></award></answer>
expect:
    shows: "[answer]"
    diagnostics:
        - { level: warning, marks: <label>Speed</label>, code: doenet-w0209 }
```

```yaml case
name: an answer's short description names its one written input
principle: DIAGNOSTICS-1.3
doenetML: <answer name="a"><shortDescription>Speed</shortDescription><mathInput name="mi"/><award>x</award></answer>
expect:
    shows: "[answer]"
    renders:
        mi: { shortDescription: Speed }
        a: { shortDescription: Speed }
    accessibility: []
expectedFailures:
    js:
        ref: "#4249"
        reason: "the short description goes nowhere: the input is named by nothing, and reported"
        fails:
            - "after the load: renders mi: shortDescription"
            - "after the load: renders a: shortDescription"
            - 'after the load: unexpected accessibility level 1 doenet-a0003 at "<mathInput"'
```

```yaml case
name: with several inputs, the answer's short description names none, with a warning
doenetML: <answer><shortDescription>Speed</shortDescription><mathInput name="m1"/><mathInput name="m2"/><award><when>true</when></award></answer>
expect:
    shows: "[answer]"
    renders:
        m1: { shortDescription: "" }
        m2: { shortDescription: "" }
    diagnostics:
        - { level: warning, marks: <shortDescription>Speed</shortDescription> }
    accessibility:
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
        - { level: 1, marks: "<mathInput", code: doenet-a0003 }
```

```yaml case
name: an input with a short description of its own isn't named by the answer's, with a warning
doenetML: <answer><shortDescription>Speed</shortDescription><mathInput name="mi"><shortDescription>v</shortDescription></mathInput><award>x</award></answer>
expect:
    shows: "[answer]"
    renders:
        mi: { shortDescription: v }
    diagnostics:
        - { level: warning, marks: <shortDescription>Speed</shortDescription> }
    accessibility: []
```

```yaml case
name: an answer's description describes its one written input
doenetML: <answer><description><p>Use m/s.</p></description><mathInput name="mi"/><award>x</award></answer>
expect:
    shows: "[answer]"
    renders:
        mi: { description: Use m/s. }
expectedFailures:
    js:
        ref: "#4249"
        reason: "the description goes to no input: the math input has none"
        fails:
            - "after the load: renders mi: it is drawn as a mathInput, which has no description"
```

```yaml case
name: with several inputs, the answer's description describes none, with a warning
doenetML: <answer><description><p>Use m/s.</p></description><mathInput/><mathInput/><award><when>true</when></award></answer>
expect:
    shows: "[answer]"
    diagnostics:
        - { level: warning, marks: "<description><p>Use m/s.</p></description>" }
```

```yaml case
name: an input with a description of its own isn't described by the answer's, with a warning
doenetML: <answer><description><p>Use m/s.</p></description><mathInput name="mi"><description><p>In meters.</p></description></mathInput><award>x</award></answer>
expect:
    shows: "[answer]"
    renders:
        mi: { description: In meters. }
    diagnostics:
        - { level: warning, marks: "<description><p>Use m/s.</p></description>" }
```

### ANSWERS-1.8: a list answer compares in order, unless told otherwise

**Rule.** An award whose content is a list, by what is written (a `<list>`, a collection, a
reference to one, whatever its count), compares with a list input: the answer adds a
`<mathInput list>`, and the reader's list is one response. Lists, and systems of equations, are
compared in order by default; `unorderedCompare` (or `unordered`) compares them as multisets, and
`matchPartial` gives per-entry credit, also for another count. A plain input written beside a list
award is one value compared with a list, reported at the award as LISTS-1.7 says: an error where the
list is written with no items or holds several, which suggests `<mathInput list>`, or, with
`matchPartial`, a warning, or an info where another award can give full credit; an info where the
list's count can change and may be one; and nothing where it holds one.

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a"><mathInput name="mi" list/><award><list>1 2</list></award></answer><answer name="b" unorderedCompare><mathInput name="mj" list/><award><list>1 2</list></award></answer><p>$a.creditAchieved $b.creditAchieved</p>` | type `2, 1` in `mi`, submit `a`: `0 0`. Type `2, 1` in `mj`, submit `b`: `0 1`. Type `1, 2` in `mi`, submit `a`: `1 1` |

**Related.** ANSWERS-1.3, ANSWERS-1.6, LISTS-1.6, LISTS-1.7.

**Status.** Known violations: #3311 (both cores: a plain input beside a list is a warning, whatever
the list holds), #2825 (the JavaScript core: a `<collect>` with no `componentType` in an award is a
warning, not an error).

**Cases.**

```yaml case
name: a list answer compares in order, unless unorderedCompare
doenetML: <answer name="a"><mathInput name="mi" list/><award><list>1 2</list></award></answer><answer name="b" unorderedCompare><mathInput name="mj" list/><award><list>1 2</list></award></answer><p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - do: typeMath
      name: mi
      value: 2, 1
      expect: { shows: "[answer] [answer] 0 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] 0 0" }
    - do: typeMath
      name: mj
      value: 2, 1
      expect: { shows: "[answer] [answer] 0 0" }
    - do: submit
      name: b
      expect: { shows: "[answer] [answer] 0 1" }
    - do: typeMath
      name: mi
      value: 1, 2
      expect: { shows: "[answer] [answer] 0 1" }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] 1 1" }
```

```yaml case
name: an award written as a list, by a comma or a list tag, compares with a list input, in order
doenetML: |
    <setup><list name="l">1 2</list><sequence name="s" length="2"/><point name="P">(1,2)</point><math name="m1">1</math><math name="m2">2</math><list name="ml" type="math">1 2</list><group name="g"><math>1</math><math>2</math></group></setup>
    <answer name="a1">1, 2</answer>
    <answer name="a2"><award>1, 2</award></answer>
    <answer name="a3"><list>1 2</list></answer>
    <answer name="a4">$l</answer>
    <answer name="a5"><award>$l</award></answer>
    <answer name="a6"><sequence length="2"/></answer>
    <answer name="a7">$s</answer>
    <answer name="a8">$P.xs</answer>
    <answer name="a9">$m1, $m2</answer>
    <answer name="a10"><group><award>1, 2</award></group></answer>
    <answer name="a11"><award><list>$ml</list></award></answer>
    <answer name="a12"><list extend="$ml"/></answer>
    <answer name="a13"><sequence length="1"/></answer>
    <answer name="a14"><collect componentType="math" from="$g"/></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved $a5.creditAchieved $a6.creditAchieved $a7.creditAchieved $a8.creditAchieved $a9.creditAchieved $a10.creditAchieved $a11.creditAchieved $a12.creditAchieved $a13.creditAchieved $a14.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0 0 0 0 0 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1, 2", expect: {} }
    - { do: typeMath, name: a2, value: "2, 1", expect: {} }
    - { do: typeMath, name: a3, value: "1, 2", expect: {} }
    - { do: typeMath, name: a4, value: "1, 2", expect: {} }
    - { do: typeMath, name: a5, value: "1", expect: {} }
    - { do: typeMath, name: a6, value: "1, 2", expect: {} }
    - { do: typeMath, name: a7, value: "1, 2", expect: {} }
    - { do: typeMath, name: a8, value: "2, 1", expect: {} }
    - { do: typeMath, name: a9, value: "1, 2", expect: {} }
    - { do: typeMath, name: a10, value: "1, 2", expect: {} }
    - { do: typeMath, name: a11, value: "1, 2", expect: {} }
    - { do: typeMath, name: a12, value: "2, 1", expect: {} }
    - { do: typeMath, name: a13, value: "1", expect: {} }
    - { do: typeMath, name: a14, value: "1, 2", expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - { do: submit, name: a5, expect: {} }
    - { do: submit, name: a6, expect: {} }
    - { do: submit, name: a7, expect: {} }
    - { do: submit, name: a8, expect: {} }
    - { do: submit, name: a9, expect: {} }
    - { do: submit, name: a10, expect: {} }
    - { do: submit, name: a11, expect: {} }
    - { do: submit, name: a12, expect: {} }
    - { do: submit, name: a13, expect: {} }
    - do: submit
      name: a14
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 1 1 0 1 1 0 1 1 1 0 1 1" }
```

```yaml case
name: a list answer's entries are compared as maths, unordered or with partial credit as asked
doenetML: |
    <answer name="a" matchPartial>1, 2</answer>
    <answer name="b" unorderedCompare matchPartial>1, 2</answer>
    <answer name="c"><list unordered>1 2</list></answer>
    <answer name="d">x+1, 2x</answer>
    <answer name="e" symbolicEquality>x+1, 2x</answer>
    <answer name="f"><award allowedErrorInNumbers="0.01">1, 2</award></answer>
    <answer name="g"><award>1, 2</award><award credit="0.5">1</award></answer>
    <answer name="h" matchPartial><mathInput name="mi" list/><award>1, 2</award></answer>
    <answer name="i" unorderedCompare matchPartial><award>2, -5</award></answer>
    <answer name="j"><award matchPartial>1,2,3,4</award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved $h.creditAchieved $i.creditAchieved $j.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: "1, 2, 3", expect: {} }
    - { do: typeMath, name: b, value: "2, 1", expect: {} }
    - { do: typeMath, name: c, value: "2, 1", expect: {} }
    - { do: typeMath, name: d, value: "1+x, 2 x", expect: {} }
    - { do: typeMath, name: e, value: "1+x, 2x", expect: {} }
    - { do: typeMath, name: f, value: "1.001, 2", expect: {} }
    - { do: typeMath, name: g, value: "1", expect: {} }
    - { do: typeMath, name: mi, value: "2, 1", expect: {} }
    - { do: typeMath, name: i, value: "-5, 2", expect: {} }
    - { do: typeMath, name: j, value: "2, 1, 3, 4", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - { do: submit, name: g, expect: {} }
    - { do: submit, name: h, expect: {} }
    - { do: submit, name: i, expect: {} }
    - do: submit
      name: j
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0.667 1 1 1 0 1 0.5 0.5 1 0.75"
          references:
              - { ref: $a.creditAchieved, value: 0.6666666666666666 }
```

```yaml case
name: a list tag of maths or of numbers, as the answer's content or an award's, earns per-entry credit under matchPartial, in order, also when the response has another number of entries
doenetML: |
    <answer name="a" matchPartial><list>x+y z</list></answer>
    <answer name="b" matchPartial><award><list>x+y z</list></award></answer>
    <answer name="c" matchPartial><list type="number">1 2</list></answer>
    <answer name="d" matchPartial><award><list type="number">1 2</list></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: "x, z", expect: {} }
    - { do: typeMath, name: b, value: "x", expect: {} }
    - { do: typeMath, name: c, value: "1,2", expect: {} }
    - { do: typeMath, name: d, value: "31,2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0.5 0 1 0.5" } }
    - { do: typeMath, name: a, value: "z", expect: {} }
    - { do: typeMath, name: b, value: "z, x+y", expect: {} }
    - { do: typeMath, name: c, value: "31", expect: {} }
    - { do: typeMath, name: d, value: "1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0.5 0.5 0 0.5" } }
    - { do: typeMath, name: a, value: "abc, x+y", expect: {} }
    - { do: typeMath, name: b, value: "x+y, z", expect: {} }
    - { do: typeMath, name: c, value: "2, 1", expect: {} }
    - { do: typeMath, name: d, value: "1,2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0.5 1 0.5 1" } }
    - { do: typeMath, name: a, value: "x", expect: {} }
    - { do: typeMath, name: b, value: "x, z", expect: {} }
    - { do: typeMath, name: c, value: "1", expect: {} }
    - { do: typeMath, name: d, value: "2, 1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0 0.5 0.5 0.5" } }
    - { do: typeMath, name: a, value: "x+y, z", expect: {} }
    - { do: typeMath, name: b, value: "abc, x+y", expect: {} }
    - { do: typeMath, name: c, value: "31,2", expect: {} }
    - { do: typeMath, name: d, value: "31", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - do: submit
      name: d
      expect:
          shows: "[answer] [answer] [answer] [answer] 1 0.5 0.5 0"
          references:
              - { ref: $a.numSubmittedResponses, value: 1 }
              - { ref: $c.numSubmittedResponses, value: 1 }
```

```yaml case
name: a tuple, an interval, an expression with a comma inside, or an equation can be an entry
doenetML: |
    <answer name="a">(1,2), 3</answer>
    <answer name="b">[1,2), 3</answer>
    <answer name="c">f(1,2), 3</answer>
    <answer name="d">((1,2),3), 4</answer>
    <answer name="e">x=1, y=2</answer>
    <answer name="f" unorderedCompare>x=1, y=2</answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: "(1,2), 3", expect: {} }
    - { do: typeMath, name: b, value: "[1,2), 3", expect: {} }
    - { do: typeMath, name: c, value: "f(1,2), 3", expect: {} }
    - { do: typeMath, name: d, value: "((1,2),3), 4", expect: {} }
    - { do: typeMath, name: e, value: "y=2, x=1", expect: {} }
    - { do: typeMath, name: f, value: "y=2, x=1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - do: submit
      name: f
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 0 1" }
```

```yaml case
name: each written list award compares with the list input entry by entry, right, wrong and partial, as asked
doenetML: |
    <setup><list name="l1">1 2</list><list name="l2">1 2</list><list type="math" name="ml1">1 2</list><list type="math" name="ml2">1 2</list><sequence name="s1" length="2"/><group name="g1"><math>1</math><math>2</math></group><point name="P">(1,2)</point><math name="ma">1</math><math name="mb">2</math><math name="mc">3</math></setup>
    <answer name="q1">1, 2</answer>
    <answer name="q2" matchPartial>1, 2</answer>
    <answer name="q3" unorderedCompare matchPartial>1, 2</answer>
    <answer name="q4"><award>1, 2</award></answer>
    <answer name="q5"><list>1 2</list></answer>
    <answer name="q6"><list unordered>1 2</list></answer>
    <answer name="q7"><list type="math" unordered>1 2</list></answer>
    <answer name="q8" matchPartial><list type="number">1 2</list></answer>
    <answer name="q9">$l1</answer>
    <answer name="q10"><award>$l2</award></answer>
    <answer name="q11" matchPartial><award><list>$ml1</list></award></answer>
    <answer name="q12"><list extend="$ml2"/></answer>
    <answer name="q13"><sequence length="2"/></answer>
    <answer name="q14">$s1</answer>
    <answer name="q15"><sequence length="1"/></answer>
    <answer name="q16"><collect componentType="math" from="$g1"/></answer>
    <answer name="q17">$P.xs</answer>
    <answer name="q18">$ma, $mb</answer>
    <answer name="q19">$mc + 1, 2</answer>
    <answer name="q20">(1,2), 3</answer>
    <answer name="q21">[1,2), 3</answer>
    <answer name="q22">x+1, 2x</answer>
    <answer name="q23" symbolicEquality>x+1, 2x</answer>
    <answer name="q24"><award allowedErrorInNumbers="0.01">1, 2</award></answer>
    <answer name="q25"><group><award>1, 2</award></group></answer>
    <answer name="q26"><award>1, 2</award><award credit="0.5">1</award></answer>
    <answer name="q27" matchPartial><mathInput name="q27i" list/><award>1, 2</award></answer>
    <answer name="q28">x=1, y=2</answer>
    <answer name="q29" unorderedCompare>x=1, y=2</answer>
    <answer name="q30"><award><list type="math" unordered>x=1 y=2</list></award></answer>
    <answer name="q31" unorderedCompare matchPartial><award>2, -5</award></answer>
    <answer name="q32"><award matchPartial>1,2,3,4</award></answer>
expect: {}
steps:
    - { do: typeMath, name: q1, value: "1,2", expect: {} }
    - { do: submit, name: q1, expect: { references: [{ ref: $q1.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q1, value: "2,1", expect: {} }
    - { do: submit, name: q1, expect: { references: [{ ref: $q1.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q1, value: "1", expect: {} }
    - { do: submit, name: q1, expect: { references: [{ ref: $q1.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q1, value: "1,2,3", expect: {} }
    - { do: submit, name: q1, expect: { references: [{ ref: $q1.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q2, value: "1,2", expect: {} }
    - { do: submit, name: q2, expect: { references: [{ ref: $q2.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q2, value: "2,1", expect: {} }
    - { do: submit, name: q2, expect: { references: [{ ref: $q2.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q2, value: "1", expect: {} }
    - { do: submit, name: q2, expect: { references: [{ ref: $q2.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q2, value: "1,2,3", expect: {} }
    - { do: submit, name: q2, expect: { references: [{ ref: $q2.creditAchieved, value: 0.6666666666666666 }] } }
    - { do: typeMath, name: q2, value: "1, 3", expect: {} }
    - { do: submit, name: q2, expect: { references: [{ ref: $q2.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q3, value: "1,2", expect: {} }
    - { do: submit, name: q3, expect: { references: [{ ref: $q3.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q3, value: "2,1", expect: {} }
    - { do: submit, name: q3, expect: { references: [{ ref: $q3.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q3, value: "1", expect: {} }
    - { do: submit, name: q3, expect: { references: [{ ref: $q3.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q3, value: "1,2,3", expect: {} }
    - { do: submit, name: q3, expect: { references: [{ ref: $q3.creditAchieved, value: 0.6666666666666666 }] } }
    - { do: typeMath, name: q4, value: "1,2", expect: {} }
    - { do: submit, name: q4, expect: { references: [{ ref: $q4.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q4, value: "2,1", expect: {} }
    - { do: submit, name: q4, expect: { references: [{ ref: $q4.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q5, value: "1,2", expect: {} }
    - { do: submit, name: q5, expect: { references: [{ ref: $q5.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q5, value: "2,1", expect: {} }
    - { do: submit, name: q5, expect: { references: [{ ref: $q5.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q6, value: "1,2", expect: {} }
    - { do: submit, name: q6, expect: { references: [{ ref: $q6.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q6, value: "2,1", expect: {} }
    - { do: submit, name: q6, expect: { references: [{ ref: $q6.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q6, value: "1", expect: {} }
    - { do: submit, name: q6, expect: { references: [{ ref: $q6.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q7, value: "2,1", expect: {} }
    - { do: submit, name: q7, expect: { references: [{ ref: $q7.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q7, value: "1,2,3", expect: {} }
    - { do: submit, name: q7, expect: { references: [{ ref: $q7.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q8, value: "1,2", expect: {} }
    - { do: submit, name: q8, expect: { references: [{ ref: $q8.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q8, value: "2,1", expect: {} }
    - { do: submit, name: q8, expect: { references: [{ ref: $q8.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q8, value: "1,2,3", expect: {} }
    - { do: submit, name: q8, expect: { references: [{ ref: $q8.creditAchieved, value: 0.6666666666666666 }] } }
    - { do: typeMath, name: q9, value: "1,2", expect: {} }
    - { do: submit, name: q9, expect: { references: [{ ref: $q9.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q9, value: "2,1", expect: {} }
    - { do: submit, name: q9, expect: { references: [{ ref: $q9.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q10, value: "1,2", expect: {} }
    - { do: submit, name: q10, expect: { references: [{ ref: $q10.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q10, value: "1", expect: {} }
    - { do: submit, name: q10, expect: { references: [{ ref: $q10.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q11, value: "1,2", expect: {} }
    - { do: submit, name: q11, expect: { references: [{ ref: $q11.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q11, value: "2,1", expect: {} }
    - { do: submit, name: q11, expect: { references: [{ ref: $q11.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q11, value: "1", expect: {} }
    - { do: submit, name: q11, expect: { references: [{ ref: $q11.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q12, value: "1,2", expect: {} }
    - { do: submit, name: q12, expect: { references: [{ ref: $q12.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q12, value: "2,1", expect: {} }
    - { do: submit, name: q12, expect: { references: [{ ref: $q12.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q13, value: "1,2", expect: {} }
    - { do: submit, name: q13, expect: { references: [{ ref: $q13.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q13, value: "2,1", expect: {} }
    - { do: submit, name: q13, expect: { references: [{ ref: $q13.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q14, value: "1,2", expect: {} }
    - { do: submit, name: q14, expect: { references: [{ ref: $q14.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q15, value: "1", expect: {} }
    - { do: submit, name: q15, expect: { references: [{ ref: $q15.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q15, value: "1,2", expect: {} }
    - { do: submit, name: q15, expect: { references: [{ ref: $q15.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q16, value: "1,2", expect: {} }
    - { do: submit, name: q16, expect: { references: [{ ref: $q16.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q16, value: "2,1", expect: {} }
    - { do: submit, name: q16, expect: { references: [{ ref: $q16.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q17, value: "1,2", expect: {} }
    - { do: submit, name: q17, expect: { references: [{ ref: $q17.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q17, value: "2,1", expect: {} }
    - { do: submit, name: q17, expect: { references: [{ ref: $q17.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q18, value: "1,2", expect: {} }
    - { do: submit, name: q18, expect: { references: [{ ref: $q18.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q18, value: "2,1", expect: {} }
    - { do: submit, name: q18, expect: { references: [{ ref: $q18.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q19, value: "4,2", expect: {} }
    - { do: submit, name: q19, expect: { references: [{ ref: $q19.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q19, value: "2,4", expect: {} }
    - { do: submit, name: q19, expect: { references: [{ ref: $q19.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q20, value: "(1,2),3", expect: {} }
    - { do: submit, name: q20, expect: { references: [{ ref: $q20.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q20, value: "3,(1,2)", expect: {} }
    - { do: submit, name: q20, expect: { references: [{ ref: $q20.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q20, value: "(1,2)", expect: {} }
    - { do: submit, name: q20, expect: { references: [{ ref: $q20.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q21, value: "[1,2),3", expect: {} }
    - { do: submit, name: q21, expect: { references: [{ ref: $q21.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q22, value: "1+x, 2 x", expect: {} }
    - { do: submit, name: q22, expect: { references: [{ ref: $q22.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q22, value: "2x, x+1", expect: {} }
    - { do: submit, name: q22, expect: { references: [{ ref: $q22.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q23, value: "x+1, 2x", expect: {} }
    - { do: submit, name: q23, expect: { references: [{ ref: $q23.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q23, value: "1+x, 2x", expect: {} }
    - { do: submit, name: q23, expect: { references: [{ ref: $q23.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q24, value: "1.001,2", expect: {} }
    - { do: submit, name: q24, expect: { references: [{ ref: $q24.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q24, value: "1.1,2", expect: {} }
    - { do: submit, name: q24, expect: { references: [{ ref: $q24.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q25, value: "1,2", expect: {} }
    - { do: submit, name: q25, expect: { references: [{ ref: $q25.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q25, value: "2,1", expect: {} }
    - { do: submit, name: q25, expect: { references: [{ ref: $q25.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q26, value: "1,2", expect: {} }
    - { do: submit, name: q26, expect: { references: [{ ref: $q26.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q26, value: "1", expect: {} }
    - { do: submit, name: q26, expect: { references: [{ ref: $q26.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q26, value: "2,1", expect: {} }
    - { do: submit, name: q26, expect: { references: [{ ref: $q26.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q27, value: "1,2", expect: {} }
    - { do: submit, name: q27, expect: { references: [{ ref: $q27.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q27, value: "2,1", expect: {} }
    - { do: submit, name: q27, expect: { references: [{ ref: $q27.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q27, value: "1", expect: {} }
    - { do: submit, name: q27, expect: { references: [{ ref: $q27.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q27, value: "1,2,3", expect: {} }
    - { do: submit, name: q27, expect: { references: [{ ref: $q27.creditAchieved, value: 0.6666666666666666 }] } }
    - { do: typeMath, name: q28, value: "x=1,y=2", expect: {} }
    - { do: submit, name: q28, expect: { references: [{ ref: $q28.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q28, value: "y=2,x=1", expect: {} }
    - { do: submit, name: q28, expect: { references: [{ ref: $q28.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q28, value: "x=1", expect: {} }
    - { do: submit, name: q28, expect: { references: [{ ref: $q28.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q29, value: "x=1,y=2", expect: {} }
    - { do: submit, name: q29, expect: { references: [{ ref: $q29.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q29, value: "y=2,x=1", expect: {} }
    - { do: submit, name: q29, expect: { references: [{ ref: $q29.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q30, value: "x=1,y=2", expect: {} }
    - { do: submit, name: q30, expect: { references: [{ ref: $q30.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q30, value: "y=2,x=1", expect: {} }
    - { do: submit, name: q30, expect: { references: [{ ref: $q30.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q30, value: "x=1", expect: {} }
    - { do: submit, name: q30, expect: { references: [{ ref: $q30.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: q31, value: "2,-5", expect: {} }
    - { do: submit, name: q31, expect: { references: [{ ref: $q31.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q31, value: "-5,2", expect: {} }
    - { do: submit, name: q31, expect: { references: [{ ref: $q31.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q31, value: "2", expect: {} }
    - { do: submit, name: q31, expect: { references: [{ ref: $q31.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q32, value: "1,2,3,4", expect: {} }
    - { do: submit, name: q32, expect: { references: [{ ref: $q32.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: q32, value: "1,2", expect: {} }
    - { do: submit, name: q32, expect: { references: [{ ref: $q32.creditAchieved, value: 0.5 }] } }
    - { do: typeMath, name: q32, value: "2,1,3,4", expect: {} }
    - { do: submit, name: q32, expect: { references: [{ ref: $q32.creditAchieved, value: 0.75 }] } }
    - { do: typeMath, name: q32, value: "4,3,2,1", expect: {} }
    - { do: submit, name: q32, expect: { references: [{ ref: $q32.creditAchieved, value: 0.25 }] } }
    - { do: typeMath, name: q32, value: "1,2,3,4,5", expect: {} }
    - { do: submit, name: q32, expect: { references: [{ ref: $q32.creditAchieved, value: 0.8 }] } }
```

```yaml case
name: one value, a tuple, a set, a vector, an index or a chooser not known to give a list is not a list, and refuses a list entered
doenetML: |
    <setup><list name="l">1 2</list><math name="m">(1,2)</math><select name="mixed"><option><list>1 2</list></option><option><math>3</math></option></select></setup>
    <answer name="a1">x</answer>
    <answer name="a2">(1,2)</answer>
    <answer name="a3">f(1,2)</answer>
    <answer name="a4">$l[2]</answer>
    <answer name="a5">$m</answer>
    <answer name="a6"><select type="math">1 2</select></answer>
    <answer name="a7">[1,2)</answer>
    <answer name="a8">{1,2}</answer>
    <answer name="a9"><vector>(1,2)</vector></answer>
    <answer name="a10">$mixed</answer>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer]" }
steps:
    - { do: typeMath, name: a1, value: "1, 2", expect: {} }
    - { do: typeMath, name: a2, value: "1, 2", expect: {} }
    - { do: typeMath, name: a3, value: "1, 2", expect: {} }
    - { do: typeMath, name: a4, value: "1, 2", expect: {} }
    - { do: typeMath, name: a5, value: "1, 2", expect: {} }
    - { do: typeMath, name: a6, value: "1, 2", expect: {} }
    - { do: typeMath, name: a7, value: "1, 2", expect: {} }
    - { do: typeMath, name: a8, value: "1, 2", expect: {} }
    - { do: typeMath, name: a9, value: "1, 2", expect: {} }
    - { do: typeMath, name: a10, value: "1, 2", expect: {} }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes when a list is typed into a plain input"
        fails:
            - 'unexpected info doenet-i0066 at "<answer name=\"a1\">x</answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a2\">(1,2)</answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a3\">f(1,2)</answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a4\">$l[2]</answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a5\">$m</answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a6\"><select type=\"math\">1 2</select></answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a7\">[1,2)</answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a8\">{1,2}</answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a9\"><vector>(1,2)</vector></answer>"'
            - 'after step 10 (typeMath): unexpected info doenet-i0066 at "<answer name=\"a10\">$mixed</answer>"'
    cells:
        ref: "#3668"
        reason: "a select of maths in an answer, or a mixed list, is not read as its content"
        fails:
            - 'after the load: shows'
            - "after step 10 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue that the core API's adapter translates"
            - 'unexpected error cells-bad-math at "<answer name=\"a10\">$mixed</answer>"'
```

```yaml case
name: a tuple of tuples, and a set or a tuple written in LaTeX, are not lists, and refuse a list entered
doenetML: |
    <answer name="a1">((1,2),(3,4))</answer>
    <answer name="a2"><award><math format="latex">\{1,2\}</math></award></answer>
    <answer name="a3"><award><math format="latex">\left(1,2\right)</math></award></answer>
expect: { shows: "[answer] [answer] [answer]" }
steps:
    - { do: typeMath, name: a1, value: "1, 2", expect: {} }
    - { do: typeMath, name: a2, value: "1, 2", expect: {} }
    - { do: typeMath, name: a3, value: "1, 2", expect: {} }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes when a list is typed into a plain input"
        fails:
            - 'unexpected info doenet-i0066 at "<answer name=\"a1\">((1,2),(3,4))</answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a2\"><award><math format=\"latex\">\\{1,2\\}</math></award></answer>"'
            - 'after step 3 (typeMath): unexpected info doenet-i0066 at "<answer name=\"a3\"><award><math format=\"latex\">\\left(1,2\\right)</math></award></answer>"'
```

```yaml case
name: a chooser of several, and an answer in each iteration of a repeat, are lists
doenetML: |
    <answer name="a" unorderedCompare><select numToSelect="2" type="math">1 2</select></answer>
    <repeat name="r" for="1 2" valueName="v"><answer name="ra">$v, 2</answer></repeat>
    <p>$r[1].ra.creditAchieved $r[2].ra.creditAchieved $a.creditAchieved</p>
expect: { shows: "[answer] [answer], [answer] 0 0 0" }
steps:
    - { do: typeMath, name: "r[1].ra", value: "2, 2", expect: {} }
    - { do: typeMath, name: "r[2].ra", value: "2, 2", expect: {} }
    - { do: typeMath, name: a, value: "1, 2", expect: {} }
    - { do: submit, name: "r[1].ra", expect: {} }
    - { do: submit, name: "r[2].ra", expect: {} }
    - do: submit
      name: a
      expect:
          shows: "[answer] [answer], [answer] 0 1 1"
```

```yaml case
name: a chooser of several from a sequence is a list, and takes a list entered
doenetML: <answer name="a"><selectFromSequence numToSelect="2" to="5"/></answer><p>$a.submittedResponse</p>
expect: {}
steps:
    - { do: typeMath, name: a, value: "1, 2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1, 2" } }
```

```yaml case
name: a select of one whose options are lists, or a composite holding a list, is a list
doenetML: |
    <setup>
        <select name="s1"><option><list>1 2</list></option></select>
        <select name="s2"><option>1, 2</option><option>1, 2</option></select>
        <group name="g1"><list>1 2</list></group>
        <group name="g2">1, 2</group>
        <boolean name="b">true</boolean>
        <conditionalContent name="c"><case condition="$b"><list>1 2</list></case></conditionalContent>
        <p name="p"><math>1</math><math>2</math></p>
        <group name="g3"><collect componentType="math" from="$p"/></group>
    </setup>
    <answer name="a1">$s1</answer>
    <answer name="a2">$s2</answer>
    <answer name="a3">$g1</answer>
    <answer name="a4">$g2</answer>
    <answer name="a5">$c</answer>
    <answer name="a6">$g3</answer>
    <answer name="a7"><award><group><group><collect componentType="math" from="$p"/></group></group></award></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved $a5.creditAchieved $a6.creditAchieved $a7.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1, 2", expect: {} }
    - { do: typeMath, name: a2, value: "1, 2", expect: {} }
    - { do: typeMath, name: a3, value: "1, 2", expect: {} }
    - { do: typeMath, name: a4, value: "1, 2", expect: {} }
    - { do: typeMath, name: a5, value: "1, 2", expect: {} }
    - { do: typeMath, name: a6, value: "1, 2", expect: {} }
    - { do: typeMath, name: a7, value: "1, 2", expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - { do: submit, name: a5, expect: {} }
    - { do: submit, name: a6, expect: {} }
    - do: submit
      name: a7
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 1 1 1" }
```

```yaml case
name: a group holding a reference to a select of a list, and an award's one group of a collection, are lists
doenetML: |
    <setup><select name="s"><option><list>1 2</list></option></select><group name="g">$s</group><p name="p"><math>1</math><math>2</math></p></setup>
    <answer name="a1">$g</answer>
    <answer name="a2"><award><group><collect componentType="math" from="$p"/></group></award></answer>
    <p>$a1.creditAchieved $a2.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1, 2", expect: {} }
    - { do: typeMath, name: a2, value: "1, 2", expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: { shows: "[answer] [answer] 1 1" } }
```

```yaml case
name: references in a cycle in an award are the cycle's error
doenetML: <group name="g">$h</group><group name="h">$g</group><answer><award>$g</award></answer>
expect:
    shows: "⟦e0005⟧ ⟦e0005⟧ [answer]"
    diagnostics:
        - { level: error, marks: $h }
        - { level: error, marks: $g }
```

```yaml case
name: a math written with a comma in an award is an error, and the answer gets a plain input
doenetML: |
    <setup><math name="m">1, 2</math></setup>
    <answer name="a"><award><math>1,2</math></award></answer>
    <answer name="b"><award>$m</award></answer>
    <p>$a.creditAchieved $b.creditAchieved $a.submittedResponse</p>
expect:
    shows: "⟦⟧ [answer] ⟦⟧ [answer] 0 0 ＿"
    diagnostics:
        - { level: error, marks: '<math>1,2</math>' }
        - { level: error, marks: '<math name="m">1, 2</math>' }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: typeMath, name: b, value: "1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - do: submit
      name: b
      expect:
          shows: "⟦⟧ [answer] ⟦⟧ [answer] 0 0 1"
    - { do: typeMath, name: a, value: "1, 2", expect: {} }
    - { do: typeMath, name: b, value: "1, 2", expect: {} }
expectedFailures:
    js:
        ref: "#2825, #3949"
        reason: "no error box for the error in the setup, or after the answer; an info comes when a list is typed into a plain input"
        fails:
            - 'after the load: shows'
            - 'after step 4 (submit): shows'
            - 'unexpected info doenet-i0066 at "<answer name=\"a\"><award><math>1,2</math></award></answer>"'
            - 'after step 6 (typeMath): unexpected info doenet-i0066 at "<answer name=\"b\"><award>$m</award></answer>"'
```

```yaml case
name: a math with a comma in an award is an error however it is written or read, and the answer gets a plain input
doenetML: |
    <setup><math name="m6">1, 2</math></setup>
    <select name="s"><option><math>1, 3</math></option></select>
    <group name="g"><math>1, 4</math></group><group copy="$g" name="c"/>
    <answer name="a2"><award><math unordered>1,2</math></award></answer>
    <answer name="a3"><award><math unordered>x=1, y=2</math></award></answer>
    <answer name="a4"><award><math format="latex">\{1,2\}, 3</math></award></answer>
    <answer name="a5"><award><math format="latex">\left(1,2\right), 3</math></award></answer>
    <answer name="a6"><award><math copy="$m6"/></award></answer>
    <answer name="a7"><award>$s</award></answer>
    <answer name="a8">$c</answer>
    <p name="cr">$a2.creditAchieved $a3.creditAchieved $a4.creditAchieved $a5.creditAchieved $a6.creditAchieved $a7.creditAchieved $a8.creditAchieved</p>
expect:
    showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0" }]
    diagnostics: &errs484
        - { level: error, marks: '<math unordered>1,2</math>' }
        - { level: error, marks: '<math unordered>x=1, y=2</math>' }
        - { level: error, marks: '<math format="latex">\{1,2\}, 3</math>' }
        - { level: error, marks: '<math format="latex">\left(1,2\right), 3</math>' }
        - { level: error, marks: '<math name="m6">1, 2</math>' }
        - { level: error, marks: '<math>1, 3</math>' }
        - { level: error, marks: '<math>1, 4</math>' }
steps:
    - { do: typeMath, name: a2, value: "1", expect: {} }
    - { do: typeMath, name: a3, value: "1", expect: {} }
    - { do: typeMath, name: a4, value: "1", expect: {} }
    - { do: typeMath, name: a5, value: "1", expect: {} }
    - { do: typeMath, name: a6, value: "1", expect: {} }
    - { do: typeMath, name: a7, value: "1", expect: {} }
    - { do: typeMath, name: a8, value: "1", expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - { do: submit, name: a5, expect: {} }
    - { do: submit, name: a6, expect: {} }
    - { do: submit, name: a7, expect: {} }
    - { do: submit, name: a8, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0" }] } }
    - do: typeMath
      name: a2
      value: "1, 2"
      expect: {}
    - do: typeMath
      name: a3
      value: "1, 2"
      expect: {}
    - do: typeMath
      name: a4
      value: "1, 2"
      expect: {}
    - do: typeMath
      name: a5
      value: "1, 2"
      expect: {}
    - do: typeMath
      name: a6
      value: "1, 2"
      expect: {}
    - do: typeMath
      name: a7
      value: "1, 2"
      expect: {}
    - do: typeMath
      name: a8
      value: "1, 2"
      expect: {}
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes when a list is typed into a plain input"
        fails:
            - 'unexpected info doenet-i0066 at "<answer name=\"a2\"><award><math unordered>1,2</math></award></answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a3\"><award><math unordered>x=1, y=2</math></award></answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a4\"><award><math format=\"latex\">\\{1,2\\}, 3</math></award></answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a5\"><award><math format=\"latex\">\\left(1,2\\right), 3</math></award></answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a6\"><award><math copy=\"$m6\"/></award></answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"a7\"><award>$s</award></answer>"'
            - 'after step 21 (typeMath): unexpected info doenet-i0066 at "<answer name=\"a8\">$c</answer>"'
```

```yaml case
name: a reference to a math in error is missing, its error reported once
doenetML: |
    <math name="m">1, 2</math>
    <math copy="$m" name="c"/>
    <answer name="a">$m</answer>
    <answer name="b">$c</answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect:
    shows: "⟦e0098⟧ ＿ [answer] [answer] 0 0"
    diagnostics:
        - { level: error, marks: '<math name="m">1, 2</math>' }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: typeMath, name: b, value: "1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - do: submit
      name: b
      expect:
          shows: "⟦e0098⟧ ＿ [answer] [answer] 0 0"
    - { do: typeMath, name: a, value: "1, 2", expect: {} }
    - { do: typeMath, name: b, value: "1, 2", expect: {} }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes when a list is typed into a plain input"
        fails:
            - 'unexpected info doenet-i0066 at "<answer name=\"a\">$m</answer>"'
            - 'after step 6 (typeMath): unexpected info doenet-i0066 at "<answer name=\"b\">$c</answer>"'
```

```yaml case
name: a reference to a math in error is missing through a chooser, a copy in an award or a chain of copies, and the answer gets a plain input
doenetML: |
    <math name="m2">1, 2</math><select name="s2"><option>$m2</option><option>$m2</option></select>
    <math name="m3">1, 3</math><group name="p3">$m3</group>
    <math name="m4">1, 4</math>
    <math name="m5">1, 5</math><math copy="$m5" name="c51"/><math copy="$c51" name="c52"/>
    <answer name="b2">$s2</answer>
    <answer name="b3"><select><option>$m3</option><option>$p3</option></select></answer>
    <answer name="b4"><award><math copy="$m4"/></award></answer>
    <answer name="b5">$c52</answer>
    <p name="cr">$b2.creditAchieved $b3.creditAchieved $b4.creditAchieved $b5.creditAchieved</p>
expect:
    showsOf: [{ name: cr, shows: "0 0 0 0" }]
    diagnostics: &errs514
        - { level: error, marks: '<math name="m2">1, 2</math>' }
        - { level: error, marks: '<math name="m3">1, 3</math>' }
        - { level: error, marks: '<math name="m4">1, 4</math>' }
        - { level: error, marks: '<math name="m5">1, 5</math>' }
steps:
    - { do: typeMath, name: b2, value: "1", expect: {} }
    - { do: typeMath, name: b3, value: "1", expect: {} }
    - { do: typeMath, name: b4, value: "1", expect: {} }
    - { do: typeMath, name: b5, value: "1", expect: {} }
    - { do: submit, name: b2, expect: {} }
    - { do: submit, name: b3, expect: {} }
    - { do: submit, name: b4, expect: {} }
    - { do: submit, name: b5, expect: { showsOf: [{ name: cr, shows: "0 0 0 0" }] } }
    - do: typeMath
      name: b2
      value: "1, 2"
      expect: {}
    - do: typeMath
      name: b3
      value: "1, 2"
      expect: {}
    - do: typeMath
      name: b4
      value: "1, 2"
      expect: {}
    - do: typeMath
      name: b5
      value: "1, 2"
      expect: {}
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes when a list is typed into a plain input"
        fails:
            - 'unexpected info doenet-i0066 at "<answer name=\"b2\">$s2</answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"b3\"><select><option>$m3</option><option>$p3</option></select></answer>"'
            - 'unexpected info doenet-i0066 at "<answer name=\"b4\"><award><math copy=\"$m4\"/></award></answer>"'
            - 'after step 12 (typeMath): unexpected info doenet-i0066 at "<answer name=\"b5\">$c52</answer>"'
```

```yaml case
name: a copy of a list answer adds a list input too
doenetML: <answer name="a">1, 2</answer><answer name="b" copy="$a"/><p>$b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0" }
steps:
    - { do: typeMath, name: b, value: "1, 2", expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1" } }
```

```yaml case
name: a text answer's comma is text, not a list
doenetML: <answer name="a" type="text">a, b</answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeText, name: a, value: "a, b", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

```yaml case
name: the response is one response holding the list, kept through a reload
doenetML: <answer name="a" matchPartial>1, 2</answer><p name="p">$a.submittedResponse $a.creditAchieved</p>
expect: {}
steps:
    - { do: typeMath, name: a, value: "2, 1", expect: {} }
    - do: submit
      name: a
      expect:
          shows: "[answer] 2, 1 0.5"
          references:
              - { ref: $a.numSubmittedResponses, value: 1 }
    - { do: reload, expect: { shows: "[answer] 2, 1 0.5" } }
```

```yaml case
name: a list of several compared with a plain math input written in the answer is an error, and earns nothing
doenetML: |
    <answer name="a"><mathInput name="m1"/><award>1, 2</award></answer>
    <answer name="b"><mathInput name="m2" list/><award>1, 2</award></answer>
    <answer><mathInput/>1, 2</answer>
    <answer><mathInput/><award><list>1 2</list></award></answer>
    <answer><mathInput/><award>(1, 2)</award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ [answer] [answer] ⟦⟧ [answer] ⟦⟧ [answer] 0 0"
    diagnostics:
        - { level: error, marks: '<award>1, 2</award>', quotes: [<mathInput list>] }
        - { level: error, marks: "<answer><mathInput/>1, 2</answer>" }
        - { level: error, marks: <award><list>1 2</list></award> }
steps:
    - { do: typeMath, name: m1, value: "1, 2", expect: {} }
    - { do: typeMath, name: m2, value: "1, 2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - do: submit
      name: b
      expect:
          shows: "[answer] ⟦⟧ [answer] [answer] ⟦⟧ [answer] ⟦⟧ [answer] 0 1"
expectedFailures:
    js:
        ref: "#3311, #3949"
        reason: "a warning, with no error box; an info comes when a list is typed into a plain input"
        fails:
            - 'after the load: shows'
            - 'no error at "<award>1, 2</award>"'
            - 'no error at "<answer><mathInput/>1, 2</answer>"'
            - 'no error at "<award><list>1 2</list></award>"'
            - 'unexpected warning doenet-w0221 at "<award>1, 2</award>"'
            - 'unexpected warning doenet-w0221 at "<answer><mathInput/>1, 2</answer>"'
            - 'unexpected warning doenet-w0221 at "<award><list>1 2</list></award>"'
            - 'unexpected info doenet-i0066 at "<mathInput name=\"m1\"/>"'
            - 'after step 4 (submit): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award>1, 2</award>"'
            - 'no error at "<answer><mathInput/>1, 2</answer>"'
            - 'no error at "<award><list>1 2</list></award>"'
            - 'unexpected warning doenet-w0221 at "<award>1, 2</award>"'
            - 'unexpected warning doenet-w0221 at "<answer><mathInput/>1, 2</answer>"'
            - 'unexpected warning doenet-w0221 at "<award><list>1 2</list></award>"'
            - 'after step 4 (submit): shows'
```

```yaml case
name: a plain input beside a list award of one item works, and beside one of several with matchPartial it is a warning, or an info where another award can give full credit
principle: LISTS-1.7
doenetML: |
    <answer name="a"><mathInput name="m1"/><award><list>4</list></award></answer>
    <answer name="b" matchPartial><mathInput name="m2"/><award>1, 2</award></answer>
    <answer name="c"><mathInput name="m3"/><award matchPartial>1, 3</award><award>7</award></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect:
    shows: "[answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: warning, marks: "<award>1, 2</award>", quotes: [<mathInput list>] }
        - { level: info, marks: "<award matchPartial>1, 3</award>" }
steps:
    - { do: typeMath, name: m1, value: "4", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1 0 0" }] } }
    - { do: typeMath, name: m2, value: "1", expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "1 0.5 0" }] } }
    - { do: typeMath, name: m3, value: "7", expect: {} }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "1 0.5 1" }] } }
expectedFailures:
    js:
        ref: "#3311"
        reason: "the same warning at every list award: for a list of one item too, and in place of the info"
        fails:
            - 'no info at "<award matchPartial>1, 3</award>"'
            - 'unexpected warning doenet-w0221 at "<award><list>4</list></award>"'
            - 'unexpected warning doenet-w0221 at "<award matchPartial>1, 3</award>"'
    cells:
        ref: "#3311"
        reason: "the same warning at every list award: for a list of one item too, and in place of the info"
        fails:
            - 'no info at "<award matchPartial>1, 3</award>"'
            - 'unexpected warning doenet-w0221 at "<award><list>4</list></award>"'
            - 'unexpected warning doenet-w0221 at "<award matchPartial>1, 3</award>"'
```

```yaml case
name: a list of texts beside a math input can never earn credit, and neither can a list of several numbers, an error at each
doenetML: |
    <answer><mathInput/><award><list type="text">a b</list></award></answer>
    <answer><mathInput/><award><list type="number">1 2</list></award></answer>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: <list type="text">a b</list> }
        - { level: error, marks: <award><list type="number">1 2</list></award> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list type=\"text\">a b</list>"'
            - 'no error at "<award><list type=\"number\">1 2</list></award>"'
            - 'unexpected warning doenet-w0205 at "<list type=\"text\">a b</list>"'
            - 'unexpected warning doenet-w0221 at "<award><list type=\"number\">1 2</list></award>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list type=\"text\">a b</list>"'
            - 'no error at "<award><list type=\"number\">1 2</list></award>"'
            - 'unexpected warning doenet-w0205 at "<list type=\"text\">a b</list>"'
            - 'unexpected warning doenet-w0221 at "<award><list type=\"number\">1 2</list></award>"'
```

```yaml case
name: a list of texts or booleans in the award of a math answer, or a select of one whose options hold texts, is one error, that it can never earn credit, and none about a list
doenetML: |
    <setup>
        <group name="g"><text>a</text><text>b</text></group>
        <collect name="c" from="$g" componentType="text"/>
        <select name="s" numToSelect="2"><option><text>p</text></option><option><text>q</text></option></select>
        <repeat name="r" for="a b" valueName="v"><text>$v</text></repeat>
        <group name="gc"><collect from="$g" componentType="text"/></group>
        <select name="s1"><option><list type="text">a b</list></option></select>
    </setup>
    <answer><mathInput/><award><collect from="$g" componentType="text"/></award></answer>
    <answer><mathInput/><award>$c</award></answer>
    <answer><mathInput/><award>$s</award></answer>
    <answer><mathInput/><award>$r</award></answer>
    <answer><mathInput/><award><sequence type="letters" length="2"/></award></answer>
    <answer><mathInput/><award><select numToSelect="2"><option><boolean>true</boolean></option><option><boolean>false</boolean></option></select></award></answer>
    <answer><mathInput/><award>$gc</award></answer>
    <answer><mathInput/><award><group><sequence type="letters" length="2"/></group></award></answer>
    <answer><mathInput/><award>$s1</award></answer>
    <answer><mathInput/><award><select numToSelect="01"><option><text>a</text></option><option><text>b</text></option></select></award></answer>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: <collect from="$g" componentType="text"/> }
        - { level: error, marks: $c }
        - { level: error, marks: $s }
        - { level: error, marks: $r }
        - { level: error, marks: <sequence type="letters" length="2"/> }
        - { level: error, marks: <select numToSelect="2"><option><boolean>true</boolean></option><option><boolean>false</boolean></option></select> }
        - { level: error, marks: $gc }
        - { level: error, marks: <sequence type="letters" length="2"/> }
        - { level: error, marks: $s1 }
        - { level: error, marks: <select numToSelect="01"><option><text>a</text></option><option><text>b</text></option></select> }
expectedFailures:
    js:
        ref: "#3311, #4785"
        reason: "no error, and no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<collect from=\"$g\" componentType=\"text\"/>"'
            - 'no error at "$c"'
            - 'no error at "$s"'
            - 'no error at "$r"'
            - 'no error at "<sequence type=\"letters\" length=\"2\"/>"'
            - 'no error at "<select numToSelect=\"2\"><option><boolean>true</boolean></option><option><boolean>false</boolean></option></select>"'
            - 'no error at "$gc"'
            - 'no error at "$s1"'
            - 'no error at "<select numToSelect=\"01\"><option><text>a</text></option><option><text>b</text></option></select>"'
    cells:
        ref: "#3311, #4785"
        reason: "no error, and no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<collect from=\"$g\" componentType=\"text\"/>"'
            - 'no error at "$c"'
            - 'no error at "$s"'
            - 'no error at "$r"'
            - 'no error at "<sequence type=\"letters\" length=\"2\"/>"'
            - 'no error at "<select numToSelect=\"2\"><option><boolean>true</boolean></option><option><boolean>false</boolean></option></select>"'
            - 'no error at "$gc"'
            - 'no error at "$s1"'
            - 'no error at "<select numToSelect=\"01\"><option><text>a</text></option><option><text>b</text></option></select>"'
```

```yaml case
name: no error about a list for a group holding a reference to a text collection, or two groups of one; a text list in a group or a select in an award is one error, of its type
doenetML: |
    <setup>
        <group name="g"><text>a</text><text>b</text></group>
        <collect name="c" from="$g" componentType="text"/>
        <group name="gr">$c</group>
    </setup>
    <answer><mathInput/><award>$gr</award></answer>
    <answer><mathInput/><award><group><group><collect from="$g" componentType="text"/></group></group></award></answer>
    <answer><mathInput/><award><group><list type="text">a b</list></group></award></answer>
    <answer><mathInput/><award><select><option><list type="text">c d</list></option></select></award></answer>
    <answer><mathInput/><award><group><select><option><list type="text">e f</list></option></select></group></award></answer>
expect:
    shows: "[answer] [answer] [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: <list type="text">a b</list> }
        - { level: error, marks: <list type="text">c d</list> }
        - { level: error, marks: <list type="text">e f</list> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list type=\"text\">a b</list>"'
            - 'no error at "<list type=\"text\">c d</list>"'
            - 'no error at "<list type=\"text\">e f</list>"'
            - 'unexpected warning doenet-w0205 at "<list type=\"text\">a b</list>"'
            - 'unexpected warning doenet-w0205 at "<list type=\"text\">c d</list>"'
            - 'unexpected warning doenet-w0205 at "<list type=\"text\">e f</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list type=\"text\">a b</list>"'
            - 'no error at "<list type=\"text\">c d</list>"'
            - 'no error at "<list type=\"text\">e f</list>"'
            - 'unexpected warning doenet-w0205 at "<list type=\"text\">a b</list>"'
            - 'unexpected warning doenet-w0205 at "<list type=\"text\">c d</list>"'
            - 'unexpected warning doenet-w0205 at "<list type=\"text\">e f</list>"'
```

```yaml case
name: a list of several written to hold maths, or whose entries aren't known, is an error beside a plain input
doenetML: |
    <setup>
        <group name="g"><math>1</math><math>2</math></group>
        <select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select>
    </setup>
    <answer><mathInput/><award><collect from="$g" componentType="math"/></award></answer>
    <answer><mathInput/><award>$s</award></answer>
    <answer><mathInput/><award><sequence length="2"/></award></answer>
    <answer><mathInput/><award><list type="point">(1,2) (3,4)</list></award></answer>
    <answer><mathInput/><award><group><collect from="$g" componentType="math"/></group></award></answer>
    <answer><mathInput/><award><select><option><list>1 2</list></option></select></award></answer>
    <answer><mathInput/><award><group><select><option><list>1 2</list></option></select></group></award></answer>
    <answer><mathInput/><award><collect from="$g"/></award></answer>
    <answer><mathInput/><award><group><collect from="$g"/></group></award></answer>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧"
    diagnostics:
        - { level: error, marks: <award><collect from="$g" componentType="math"/></award> }
        - { level: error, marks: <award>$s</award> }
        - { level: error, marks: <award><sequence length="2"/></award> }
        - { level: error, marks: '<award><list type="point">(1,2) (3,4)</list></award>' }
        - { level: error, marks: <award><group><collect from="$g" componentType="math"/></group></award> }
        - { level: error, marks: <award><select><option><list>1 2</list></option></select></award> }
        - { level: error, marks: <award><group><select><option><list>1 2</list></option></select></group></award> }
        - { level: error, marks: <collect from="$g"/> }
        - { level: error, marks: <collect from="$g"/> }
expectedFailures:
    js:
        ref: "#3311, #3872, #2825"
        reason: "a warning, with no error box; a <collect> with no componentType is warning w0252, not an error, so no box follows its answer"
        fails:
            - 'after the load: shows'
            - 'no error at "<award><collect from=\"$g\" componentType=\"math\"/></award>"'
            - 'no error at "<award>$s</award>"'
            - 'no error at "<award><sequence length=\"2\"/></award>"'
            - 'no error at "<award><list type=\"point\">(1,2) (3,4)</list></award>"'
            - 'no error at "<award><group><collect from=\"$g\" componentType=\"math\"/></group></award>"'
            - 'no error at "<award><select><option><list>1 2</list></option></select></award>"'
            - 'no error at "<award><group><select><option><list>1 2</list></option></select></group></award>"'
            - 'no error at "<collect from=\"$g\"/>"'
            - 'unexpected warning doenet-w0252 at "<collect from=\"$g\"/>"'
            - 'unexpected warning doenet-w0221 at "<award><collect from=\"$g\" componentType=\"math\"/></award>"'
            - 'unexpected warning doenet-w0221 at "<award>$s</award>"'
            - 'unexpected warning doenet-w0221 at "<award><sequence length=\"2\"/></award>"'
            - 'unexpected warning doenet-w0221 at "<award><list type=\"point\">(1,2) (3,4)</list></award>"'
            - 'unexpected warning doenet-w0221 at "<award><group><collect from=\"$g\" componentType=\"math\"/></group></award>"'
            - 'unexpected warning doenet-w0221 at "<award><select><option><list>1 2</list></option></select></award>"'
            - 'unexpected warning doenet-w0221 at "<award><group><select><option><list>1 2</list></option></select></group></award>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<award><collect from=\"$g\" componentType=\"math\"/></award>"'
            - 'no error at "<award>$s</award>"'
            - 'no error at "<award><sequence length=\"2\"/></award>"'
            - 'no error at "<award><list type=\"point\">(1,2) (3,4)</list></award>"'
            - 'no error at "<award><group><collect from=\"$g\" componentType=\"math\"/></group></award>"'
            - 'no error at "<award><select><option><list>1 2</list></option></select></award>"'
            - 'no error at "<award><group><select><option><list>1 2</list></option></select></group></award>"'
            - 'unexpected warning doenet-w0221 at "<award><collect from=\"$g\" componentType=\"math\"/></award>"'
            - 'unexpected warning doenet-w0221 at "<award>$s</award>"'
            - 'unexpected warning doenet-w0221 at "<award><sequence length=\"2\"/></award>"'
            - 'unexpected warning doenet-w0221 at "<award><list type=\"point\">(1,2) (3,4)</list></award>"'
            - 'unexpected warning doenet-w0221 at "<award><group><collect from=\"$g\" componentType=\"math\"/></group></award>"'
            - 'unexpected warning doenet-w0221 at "<award><select><option><list>1 2</list></option></select></award>"'
            - 'unexpected warning doenet-w0221 at "<award><group><select><option><list>1 2</list></option></select></group></award>"'
```

```yaml case
name: lists compared in a when compare in order, with partial credit per entry
doenetML: |
    <mathInput name="mi1"/><mathInput name="mi2"/>
    <answer matchPartial name="a"><award><when><list isResponse>$mi1 $mi2</list> = <list>x+y z</list></when></award></answer>
    <answer matchPartial name="b"><award><when><list>$mi1 $mi2</list> = <list>x+y z</list></when></award></answer>
    <booleanInput name="bi1"/><booleanInput name="bi2"/>
    <answer name="c"><award matchPartial matchByExactPositions><when><list type="boolean" isResponse>$bi1 $bi2</list> = <list type="boolean">false true</list></when></award></answer>
    <answer name="d"><award matchPartial matchByExactPositions><when><list type="boolean">$bi1 $bi2</list> = <list type="boolean">false true</list></when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[] [] [answer] [answer] [false] [false] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: mi1, value: "z", expect: {} }
    - { do: setBoolean, name: bi1, value: true, expect: {} }
    - { do: setBoolean, name: bi2, value: true, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[z] [] [answer] [answer] [true] [true] [answer] [answer] 0.5 0.5 0.5 0.5" } }
    - { do: typeMath, name: mi1, value: "x+y", expect: {} }
    - { do: typeMath, name: mi2, value: "z", expect: {} }
    - { do: setBoolean, name: bi1, value: false, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - do: submit
      name: d
      expect:
          shows: "[x + y] [z] [answer] [answer] [false] [true] [answer] [answer] 1 1 1 1"
          references:
              - { ref: $a.numSubmittedResponses, value: 1 }
              - { ref: "$a.submittedResponse[1]", value: x+y }
              - { ref: "$a.submittedResponse[2]", value: z }
              - { ref: $b.numSubmittedResponses, value: 2 }
              - { ref: "$c.submittedResponse[2]", value: true }
              - { ref: $d.numSubmittedResponses, value: 2 }
    - { do: typeMath, name: mi1, value: "x", expect: {} }
    - { do: setBoolean, name: bi1, value: true, expect: {} }
    - { do: setBoolean, name: bi2, value: false, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[x] [z] [answer] [answer] [true] [false] [answer] [answer] 0.5 0.5 0 0" } }
    - { do: typeMath, name: mi2, value: "", expect: {} }
    - { do: setBoolean, name: bi1, value: false, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[x] [] [answer] [answer] [false] [false] [answer] [answer] 0 0 0.5 0.5" } }
    - { do: typeMath, name: mi1, value: "", expect: {} }
    - { do: typeMath, name: mi2, value: "z", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[] [z] [answer] [answer] [false] [false] [answer] [answer] 0.5 0.5 0.5 0.5" } }
    - { do: typeMath, name: mi2, value: "x", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[] [x] [answer] [answer] [false] [false] [answer] [answer] 0 0 0.5 0.5" } }
    - { do: typeMath, name: mi2, value: "x+y", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[] [x + y] [answer] [answer] [false] [false] [answer] [answer] 0.5 0.5 0.5 0.5" } }
    - { do: typeMath, name: mi1, value: "x+y", expect: {} }
    - { do: typeMath, name: mi2, value: "", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[x + y] [] [answer] [answer] [false] [false] [answer] [answer] 0.5 0.5 0.5 0.5" } }
    - { do: typeMath, name: mi1, value: "z", expect: {} }
    - { do: typeMath, name: mi2, value: "x+y", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[z] [x + y] [answer] [answer] [false] [false] [answer] [answer] 0.5 0.5 0.5 0.5" } }
```

```yaml case
name: lists of numbers compared in a when compare in order, with partial credit per entry
doenetML: |
    <mathInput name="mi1"/><mathInput name="mi2"/>
    <answer matchPartial name="a"><award><when><list type="number" isResponse>$mi1 $mi2</list> = <list type="number">1 2</list></when></award></answer>
    <answer matchPartial name="b"><award><when><list type="number">$mi1 $mi2</list> = <list type="number">1 2</list></when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[] [] [answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi1, value: "3", expect: {} }
    - { do: typeMath, name: mi2, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[3] [2] [answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: mi2, value: "", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[3] [] [answer] [answer] 0 0" } }
    - { do: typeMath, name: mi1, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[2] [] [answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: mi1, value: "", expect: {} }
    - { do: typeMath, name: mi2, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[] [2] [answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: mi2, value: "3", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[] [3] [answer] [answer] 0 0" } }
    - { do: typeMath, name: mi2, value: "1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[] [1] [answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: mi1, value: "1", expect: {} }
    - { do: typeMath, name: mi2, value: "", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[1] [] [answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: mi1, value: "2", expect: {} }
    - { do: typeMath, name: mi2, value: "1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[2] [1] [answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: mi1, value: "1", expect: {} }
    - { do: typeMath, name: mi2, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - do: submit
      name: b
      expect:
          shows: "[1] [2] [answer] [answer] 1 1"
          references:
              - { ref: $a.numSubmittedResponses, value: 1 }
              - { ref: "$a.submittedResponse[2]", value: 2 }
              - { ref: $b.numSubmittedResponses, value: 2 }
```

### ANSWERS-1.9: an answer with nothing entered earns no credit

**Rule.** An award credits exactly when its condition is true, the same value the condition shows
anywhere else. But an answer with nothing entered (every response wholly blank: empty inputs, or
the response before the first submission; an empty text counts) earns no credit, unless it has
`matchBlanks`. Its `credit="0"` awards still fire, so their feedback shows. A response only partly
blank (one of two inputs empty, `x + ＿`) earns credit only from a condition that is true of it.

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a"><mathInput name="mi"/><award><when>$mi != 1</when></award></answer><boolean>$mi != 1</boolean><p>$a.creditAchieved</p>` | shows `true 0`. Submit `a`: `true 0`. Type `2` in `mi`, submit `a`: `true 1` |
| `<answer name="a" matchBlanks><mathInput name="mi"/><award><when>$mi != 1</when></award></answer><p>$a.creditAchieved</p>` | shows `0`. Submit `a`: `1` |

**Related.** ANSWERS-1.1, VALUES-1.3.

**Status.** Known violations: #3509 (the JavaScript core gives no warning at a math that doesn't
parse), #4606 (and credits an answer with nothing entered whose condition has a math input alone
under `not` or beside `or`), #3210 (and marks the whole `<when>` in a type-mix warning, not the
reference).

**Cases.**

```yaml case
name: nothing entered earns no credit, though the condition is true
doenetML: <answer name="a"><mathInput name="mi"/><award><when>$mi != 1</when></award></answer><boolean>$mi != 1</boolean><p>$a.creditAchieved</p>
expect: { shows: "[answer] true 0" }
steps:
    - do: submit
      name: a
      expect: { shows: "[answer] true 0" }
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "[answer] true 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] true 1" }
```

```yaml case
name: matchBlanks credits a blank
doenetML: <answer name="a" matchBlanks><mathInput name="mi"/><award><when>$mi != 1</when></award></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - do: submit
      name: a
      expect: { shows: "[answer] 1" }
```

```yaml case
name: an empty text input is nothing entered, unless the answer has matchBlanks
doenetML: |
    <answer name="a"><textInput name="ti"/><award><when>$ti != hello</when></award></answer>
    <answer name="b" matchBlanks><textInput name="tb"/><award><when>$tb != hello</when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] 0 0" }
    - do: submit
      name: b
      expect: { shows: "[answer] [answer] 0 1" }
    - do: typeText
      name: ti
      value: bye
      expect: { shows: "[answer] [answer] 0 1" }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] 1 1" }
```

```yaml case
name: a response partly blank earns credit only from a condition true of it
doenetML: <answer name="a"><mathInput name="x"/><mathInput name="y"/><award><when>$x = 1 or $y = 1</when></award></answer><answer name="b"><mathInput name="t"/><award><when>$t != 1</when></award></answer><answer name="c"><mathInput name="u"/><award><when>$u = (1,2)</when></award></answer><p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0" }
steps:
    - do: typeMath
      name: x
      value: "1"
      expect: { shows: "[answer] [answer] [answer] 0 0 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] [answer] 1 0 0" }
    - do: typeMath
      name: t
      value: "(1,)"
      expect: { shows: "[answer] [answer] [answer] 1 0 0" }
    - do: submit
      name: b
      expect: { shows: "[answer] [answer] [answer] 1 1 0" }
    - do: typeMath
      name: u
      value: "(1,)"
      expect: { shows: "[answer] [answer] [answer] 1 1 0" }
    - do: submit
      name: c
      expect: { shows: "[answer] [answer] [answer] 1 1 0" }
```

```yaml case
name: an answer whose correct text is empty credits an empty text input only with matchBlanks
doenetML: |
    <answer name="a"><textInput name="ta"/><award><text></text></award></answer>
    <answer name="b" matchBlanks><textInput name="tb"/><award><text></text></award></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0 0" }] }
steps:
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "0 1" }] } }
    - { do: typeText, name: tb, value: hi, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "0 0" }] } }
```

```yaml case
name: nothing entered earns no credit from a condition written with not or in a boolean elsewhere, and a response partly blank earns it
doenetML: |
    <setup><boolean name="b">$m2 != 1</boolean></setup>
    <answer name="n"><mathInput name="m1"/><award><when>not ($m1 = 1)</when></award></answer>
    <answer name="e"><mathInput name="m2"/><award><when>$b</when></award></answer>
    <p name="p">$n.creditAchieved $e.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0 0" }] }
steps:
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: p, shows: "0 0" }] } }
    - { do: typeMath, name: m1, value: "(1,)", expect: {} }
    - { do: typeMath, name: m2, value: "(1,)", expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: p, shows: "1 1" }] } }
```

```yaml case
name: with nothing entered, an award of credit 0 whose condition is true gives its feedback
principle: feedback.award-feedback
doenetML: |
    <answer name="a"><mathInput name="mi"/>
      <award name="right"><when>$mi = 2</when></award>
      <award name="empty" credit="0" feedbackText="Enter something."><when>isblank($mi)</when></award></answer>
    <div name="f">$a.feedbacks</div>
    <p name="p">$a.creditAchieved $empty $right</p>
expect: { showsOf: [{ name: p, shows: "0 false false" }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: f, shows: "Enter something." }, { name: p, shows: "0 true false" }] } }
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1 false true" }] } }
```

```yaml case
name: with one of two inputs filled an award credits as its condition says, and a blank it compares with takes nothing away
doenetML: |
    <setup><math name="u">@</math></setup>
    <answer name="a"><mathInput name="a1"/><mathInput name="a2"/><award><when>$a1 != 5</when></award></answer>
    <answer name="b" matchPartial><mathInput name="b1"/><mathInput name="b2"/><award><when>$b1 = 1 and $b2 = 2</when></award></answer>
    <answer name="c"><mathInput name="c1"/><award><when>$c1 = 2 or $c1 = $u</when></award></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
    <p name="q"><boolean>$c1 = 2 or $c1 = $u</boolean></p>
expect: { showsOf: [{ name: p, shows: "0 0 0" }, { name: q, shows: "false" }], diagnostics: [{ level: warning, marks: <math name="u">@</math> }] }
steps:
    - { do: submit, name: a, expect: { diagnostics: [{ level: warning, marks: <math name="u">@</math> }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: warning, marks: <math name="u">@</math> }] } }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "0 0 0" }], diagnostics: [{ level: warning, marks: <math name="u">@</math> }] } }
    - { do: typeMath, name: a2, value: "3", expect: { diagnostics: [{ level: warning, marks: <math name="u">@</math> }] } }
    - { do: typeMath, name: b1, value: "1", expect: { diagnostics: [{ level: warning, marks: <math name="u">@</math> }] } }
    - { do: typeMath, name: c1, value: "2", expect: { showsOf: [{ name: q, shows: "true" }], diagnostics: [{ level: warning, marks: <math name="u">@</math> }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: warning, marks: <math name="u">@</math> }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: warning, marks: <math name="u">@</math> }] } }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "1 0.5 1" }], diagnostics: [{ level: warning, marks: <math name="u">@</math> }] } }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning at a math written that doesn't parse"
        fails:
            - 'after the load: no warning at "<math name=\"u\">@</math>"'
            - 'after step 1 (submit): no warning at "<math name=\"u\">@</math>"'
            - 'after step 2 (submit): no warning at "<math name=\"u\">@</math>"'
            - 'after step 3 (submit): no warning at "<math name=\"u\">@</math>"'
            - 'after step 4 (typeMath): no warning at "<math name=\"u\">@</math>"'
            - 'after step 5 (typeMath): no warning at "<math name=\"u\">@</math>"'
            - 'after step 6 (typeMath): no warning at "<math name=\"u\">@</math>"'
            - 'after step 7 (submit): no warning at "<math name=\"u\">@</math>"'
            - 'after step 8 (submit): no warning at "<math name=\"u\">@</math>"'
            - 'after step 9 (submit): no warning at "<math name=\"u\">@</math>"'
```

```yaml case
name: a condition or a credit written with != earns nothing with nothing entered, a choice not made included; a boolean compared outside is a response that isn't blank
principle: VALUES-1.3
doenetML: |
    <mathInput name="mo"/><setup><isNumber name="i">$mo</isNumber></setup>
    <answer name="a1"><mathInput name="m1"/><award credit="$m1 != 5"><when>true</when></award></answer>
    <answer name="a2"><choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><award><when>$ci.selectedIndex != 1</when></award></answer>
    <answer name="a3"><award><when>$mo != 1</when></award></answer>
    <answer name="a4"><award><when>not $i</when></award></answer>
    <p name="p">$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: '0 0 0 0' }] }
steps:
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: { showsOf: [{ name: p, shows: '0 0 0 1' }] } }
    - { do: typeMath, name: m1, value: '3', expect: {} }
    - { do: choose, name: ci, text: b, expect: {} }
    - { do: typeMath, name: mo, value: '3', expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: { showsOf: [{ name: p, shows: '1 1 1 1' }] } }
```

```yaml case
name: an award that is a blank, or whose condition is one, earns no credit from a response, until it has a value
principle: VALUES-1.3
doenetML: |
    <mathInput name="mi"/><setup><math name="m">$mi</math></setup><answer name="c"><booleanInput name="bi"/>true</answer>
    <answer name="a"><mathInput name="ai"/><award>$m</award></answer><answer name="b"><mathInput name="bb"/><award><when>$c.submittedResponse</when></award></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0 0" }] }
steps:
    - { do: typeMath, name: ai, value: "1", expect: {} }
    - { do: typeMath, name: bb, value: "1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "0 0" }] } }
    - { do: typeMath, name: mi, value: "1", expect: {} }
    - { do: setBoolean, name: bi, value: true, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "1 1" }] } }
```

```yaml case
name: an answer whose input is missing has one blank response, and earns no credit though its condition is true
principle: [REFERENCES-1.1, ANSWERS-1.2]
doenetML: |
    <booleanInput name="show"/><conditionalContent name="cc"><case condition="$show"><mathInput prefill="x"/></case></conditionalContent><setup><number name="n">3</number></setup>
    <answer name="a"><mathInput name="mi" extend="$cc"/><award><when>$n = 3</when></award></answer>
    <p name="p">$a.submittedResponse $a.creditAchieved</p><p name="s">$a.numSubmittedResponses</p>
expect: { diagnostics: &d [{ level: info, marks: '<mathInput name="mi" extend="$cc"/>' }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "＿ 0" }, { name: s, shows: "1" }], diagnostics: *d } }
```

```yaml case
name: with no input of its own, an answer with nothing entered earns no credit from a condition of the input alone, under not or beside true
principle: [ANSWERS-2.1, VALUES-1.4]
doenetML: |
    <mathInput name="mi"/><answer name="a"><award><when>not $mi</when></award></answer><answer name="b"><award><when>$mi or true</when></award></answer><answer name="c"><award><when>$mi != 1</when></award></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0 0 0" }], diagnostics: [{ level: error, marks: $mi }, { level: error, marks: $mi }] }
steps:
    - { do: submit, name: a, expect: { diagnostics: [{ level: error, marks: $mi }, { level: error, marks: $mi }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: error, marks: $mi }, { level: error, marks: $mi }] } }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "0 0 0" }], diagnostics: [{ level: error, marks: $mi }, { level: error, marks: $mi }] } }
expectedFailures:
    js:
        ref: "#3311, #4606, #3210"
        reason: "a warning, with no error box; an input that is a whole operand of not or or is no response, so the answer earns credit, and the warning is at the whole condition"
        fails:
            - 'no error at "$mi"'
            - 'unexpected warning doenet-w0203 at "<when>not $mi</when>"'
            - 'unexpected warning doenet-w0203 at "<when>$mi or true</when>"'
            - 'after step 3 (submit): p shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "$mi"'
            - 'unexpected warning doenet-w0203 at "$mi"'
```

```yaml case
name: a repeat of inputs submitted partly filled in earns credit from a condition true of the blanks, and with every input blank earns none
doenetML: |
    <repeatForSequence name="r" length="2"><mathInput name="mi"/></repeatForSequence>
    <answer name="a"><award><when>$r[1].mi != 5 and $r[2].mi != 5</when></award></answer>
    <p name="p">$a.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: typeMath, name: "r[1].mi", value: "3", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: typeMath, name: "r[2].mi", value: "5", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0" }] } }
```

### ANSWERS-2.1: with no inputs, its responses are the references inside its awards

**Rule.** An answer with no input of its own records, as its responses, the references in its
awards. A component they read more than once, in one award or in several, is one response, as an
input is (ANSWERS-1.2). `<considerAsResponses>` and `referencesAreResponses` select them explicitly; with
`referencesAreResponses`, only those named are responses. `referencesAreResponses` holds on an
award made by `copy`, on one reached through an `extend` of what holds it, and through a path
(`$g.gp.x`) and the math of a `<select>`, from load and after an update.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi"/><answer name="a"><award><when>$mi = x</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>` | shows `[] ＿ 0`. Type `x` in `mi`, submit `a`: `[x] x 1` |
| `<mathInput name="mi"/><mathInput name="m2"/><answer name="a"><award referencesAreResponses="$mi"><when>$mi = x and $m2 = y</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>` | type `x` in `mi` and `y` in `m2`, submit `a`: `[x] [y] x 1` |

**Related.** ANSWERS-1.2, ANSWERS-1.3.

**Status.** Known violations: #4383 (the JavaScript core: a component the awards read twice, or
`<considerAsResponses>` names twice, is two responses), #4454 (and in a repeat's first iteration it
counts one response, not two), #5411 (the cells core doesn't record a reference to a whole
`<group>` as a response).

**Cases.**

```yaml case
name: with no input, a reference in an award is the response
doenetML: <mathInput name="mi"/><answer name="a"><award><when>$mi = x</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[] [answer] ＿ 0" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[x] [answer] ＿ 0" }
    - do: submit
      name: a
      expect: { shows: "[x] [answer] x 1" }
```

```yaml case
name: with no input, a reference in an award a group holds is the response
doenetML: <mathInput name="mi"/><answer name="a"><group><award><when>$mi = 2</when></award></group></answer><p>$a.numSubmittedResponses $a.creditAchieved</p>
expect: { shows: "[] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi, value: "3", expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 1 0" } }
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[2] [answer] 1 1" } }
```

```yaml case
name: two references that name nothing now are different references, and neither is the other's response
doenetML: |
    <list name="l" type="math">1 2</list><mathInput name="i" prefill="3"/><mathInput name="j" prefill="4"/>
    <answer name="a"><award referencesAreResponses="$l[$i]"><when>$l[$j] = 1</when></award></answer>
    <p>$a.numSubmittedResponses $a.creditAchieved</p>
expect:
    shows: "1, 2 [3] [4] [answer] 0 0"
    diagnostics:
        - { level: info, marks: "$l[$i]" }
        - { level: info, marks: "$l[$j]" }
steps:
    - do: submit
      name: a
      expect:
          shows: "1, 2 [3] [4] [answer] 0 0"
          diagnostics:
              - { level: info, marks: "$l[$i]" }
              - { level: info, marks: "$l[$j]" }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info at an index that names nothing now"
        fails:
            - 'no info at "$l[$i]"'
            - 'no info at "$l[$j]"'
```

```yaml case
name: an award reading a choice input's selectedValue records it as the response
doenetML: |
    <choiceInput name="ci"><choice>3</choice><choice>4</choice></choiceInput>
    <answer name="a"><award><when>$ci.selectedValue = 4</when></award></answer>
    <p name="p">$a.submittedResponse $a.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "＿ 0" }] }
steps:
    - { do: choose, name: ci, text: "4", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "4 1" }] } }
    - { do: choose, name: ci, text: "3", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "3 0" }] } }
```

```yaml case
name: referencesAreResponses selects the responses
doenetML: <mathInput name="mi"/><mathInput name="m2"/><answer name="a"><award referencesAreResponses="$mi"><when>$mi = x and $m2 = y</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[] [] [answer] ＿ 0" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[x] [] [answer] ＿ 0" }
    - do: typeMath
      name: m2
      value: y
      expect: { shows: "[x] [y] [answer] ＿ 0" }
    - do: submit
      name: a
      expect: { shows: "[x] [y] [answer] x 1" }
```

```yaml case
name: referencesAreResponses holds on an award made by copy and on one an extend of its answer shows
doenetML: |
    <number name="n">3</number> <mathInput name="mi" /> <point name="P">(1,2)</point>
    <answer name="a1"><mathInput name="dummy" /><award name="aw"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
    <answer name="a2"><award copy="$aw" referencesAreResponses="$mi" /></answer>
    <setup><answer name="a3s"><award referencesAreResponses="$P"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer></setup>
    <answer name="a3" extend="$a3s" />
    <p>$a2.submittedResponse $a2.creditAchieved | $a3.submittedResponse $a3.creditAchieved</p>
expect: { shows: "3 [] (1,2) [answer] [answer] [answer] ＿ 0 | ＿ 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: { shows: "3 [x] (1,2) [answer] [answer] [answer] x 1 | (1,2) 1" } }
```

```yaml case
name: referencesAreResponses holds on an award a section's extend shows
doenetML: |
    <number name="n">3</number> <mathInput name="mi" /> <point name="P">(1,2)</point>
    <setup><section name="sec"><answer name="a2"><award referencesAreResponses="$mi"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer></section></setup>
    <section name="sec2" extend="$sec" />
    <p>$sec2.a2.submittedResponse $sec2.a2.creditAchieved</p>
expect: { shows: "3 [] (1,2) [answer] ＿ 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: sec2.a2, expect: { shows: "3 [x] (1,2) [answer] x 1" } }
```

```yaml case
name: a reference through an index from an input is a response as the index changes
doenetML: |
    <mathInput name="i" prefill="1" />
    <repeatForSequence name="r" length="3" valueName="v"><point name="q">($v,2)</point></repeatForSequence>
    <answer name="a2"><award referencesAreResponses="$r[$i].q.x"><when>$r[$i].q.x = 1</when></award></answer>
    <p>$a2.creditAchieved $a2.numSubmittedResponses</p>
expect: { shows: "[1] (1,2), (2,2), (3,2) [answer] 0 0", diagnostics: [{ level: info, marks: '$r[$i].q.x' }, { level: info, marks: '$r[$i].q.x' }] }
steps:
    - { do: submit, name: a2, expect: { shows: "[1] (1,2), (2,2), (3,2) [answer] 1 1" } }
    - { do: typeMath, name: i, value: "2", expect: {} }
    - { do: submit, name: a2, expect: { shows: "[2] (1,2), (2,2), (3,2) [answer] 0 1" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$r[$i].q.x"'
```

```yaml case
name: the references of a copied award in an answer with no input are its responses, and its source's referencesAreResponses holds, naming here no reference it holds
doenetML: |
    <setup><award name="when"><when>$mi = 2</when></award><award name="src" referencesAreResponses="$mi2"><when>$mi = 2</when></award></setup>
    <mathInput name="mi"/> <mathInput name="mi2"/>
    <answer name="a"><award copy="$when"/></answer>
    <answer name="b"><award copy="$src"/></answer>
    <p>$a.numSubmittedResponses $a.creditAchieved | $b.numSubmittedResponses $b.creditAchieved</p>
expect: { shows: "[] [] [answer] [answer] 0 0 | 0 0" }
steps:
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[2] [] [answer] [answer] 1 1 | 0 1" } }
```

```yaml case
name: referencesAreResponses written on a copied award naming no reference it holds leaves it no response
doenetML: |
    <mathInput name="mi"/><mathInput name="mi2"/>
    <setup><award name="plain"><when>$mi = 2</when></award></setup>
    <answer name="c"><award copy="$plain" referencesAreResponses="$mi2"/></answer>
    <answer name="w"><award referencesAreResponses="$mi2"><when>$mi = 2</when></award></answer>
    <p name="p">$c.numResponses $c.creditAchieved | $w.numResponses $w.creditAchieved</p>
expect: {}
steps:
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: w, expect: { showsOf: [{ name: p, shows: "0 1 | 0 1" }] } }
```

```yaml case
name: the reference in a copied award is the response, with its value, as written out
doenetML: |
    <setup><award name="when"><when>$mi = 2</when></award></setup><mathInput name="mi"/>
    <answer name="a"><award copy="$when"/></answer><answer name="w"><award><when>$mi = 2</when></award></answer>
    <p name="p">$a.submittedResponse $a.numResponses $a.creditAchieved | $w.submittedResponse $w.numResponses $w.creditAchieved</p>
expect: {}
steps:
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: w, expect: { showsOf: [{ name: p, shows: "2 1 1 | 2 1 1" }] } }
    - { do: typeMath, name: mi, value: "3", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: w, expect: { showsOf: [{ name: p, shows: "3 1 0 | 3 1 0" }] } }
expectedFailures:
    js:
        ref: "#4415"
        reason: "the response of a copied award is e0091 where the award written out is typed"
        fails:
            - 'unexpected error doenet-e0091 at "$a.submittedResponse"'
            - "after step 3 (submit): p shows"
            - "after step 6 (submit): p shows"
```

```yaml case
name: copied awards keep their source's referencesAreResponses, naming references they hold, and their credit
doenetML: |
    <setup>
        <award name="aw1" referencesAreResponses="$mi1 $mi2"><when>$mi1+$mi2 = 3x</when></award>
        <award name="aw2" credit="0.5"><when>$mi1+$mi2 = 3</when></award>
    </setup>
    <mathInput name="mi1" /> <mathInput name="mi2"/>
    <answer name="a"><award copy="$aw1" /><award copy="$aw2" /></answer>
    <p>$a.numSubmittedResponses $a.creditAchieved</p>
expect: { shows: "[] [] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi1, value: x+y, expect: {} }
    - { do: typeMath, name: mi2, value: 2x-y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x + y] [2 x - y] [answer] 2 1" } }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: 3-x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [3 - x] [answer] 2 0.5" } }
    - { do: typeMath, name: mi1, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[y] [3 - x] [answer] 2 0" } }
```

```yaml case
name: a copied award with referencesAreResponses beside one without makes only the input it names a response, and both give their credit
doenetML: |
    <setup>
        <award name="s1" referencesAreResponses="$mi1"><when>$mi1 = x</when></award>
        <award name="s2" credit="0.5"><when>$mi2 = y</when></award>
    </setup>
    <mathInput name="mi1"/> <mathInput name="mi2"/>
    <answer name="a"><award copy="$s1"/><award copy="$s2"/></answer>
    <p>$a.numSubmittedResponses $a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[] [] [answer] 0 ＿ 0" }
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [z] [answer] 1 x 1" } }
    - { do: typeMath, name: mi1, value: w, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[w] [y] [answer] 1 w 0.5" } }
```
```yaml case
name: referencesAreResponses naming an input, a number or a point, alone or inside a math, holds written out, copied and in an extend of its answer or section
doenetML: |
    <number name="n">3</number> <mathInput name="mi" /> <point name="P">(1,2)</point>
    <answer name="src"><mathInput name="dummy" />
      <award name="aw1"><when>$n = 3 and $mi = x and $P = (1,2)</when></award>
      <award name="aw2"><when>$n = 3 and $mi = x and $P = (1,2)</when></award>
      <award name="aw3"><when><math>$n</math> = 3 and $mi = x</when></award>
      <award name="aw4"><when>$n = 3 and $mi = x and $P = (1,2)</when></award>
      <award name="aw5"><when><math>$P</math> = (1,2)</when></award>
      <award name="aw6"><when><math extend="$mi" simplify /> = x</when></award>
    </answer>
    <answer name="w1"><award referencesAreResponses="$mi"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
    <answer name="c1"><award copy="$aw1" referencesAreResponses="$mi" /></answer>
    <answer name="w2"><award referencesAreResponses="$n"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
    <answer name="c2"><award copy="$aw2" referencesAreResponses="$n" /></answer>
    <answer name="w3"><award referencesAreResponses="$n"><when><math>$n</math> = 3 and $mi = x</when></award></answer>
    <answer name="c3"><award copy="$aw3" referencesAreResponses="$n" /></answer>
    <answer name="w4"><award referencesAreResponses="$P"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
    <answer name="c4"><award copy="$aw4" referencesAreResponses="$P" /></answer>
    <answer name="w5"><award referencesAreResponses="$P"><when><math>$P</math> = (1,2)</when></award></answer>
    <answer name="c5"><award copy="$aw5" referencesAreResponses="$P" /></answer>
    <answer name="w6"><award referencesAreResponses="$mi"><when><math extend="$mi" simplify /> = x</when></award></answer>
    <answer name="c6"><award copy="$aw6" referencesAreResponses="$mi" /></answer>
    <setup>
      <answer name="e1s"><award referencesAreResponses="$mi"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
      <answer name="e2s"><award referencesAreResponses="$n"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
      <answer name="e3s"><award referencesAreResponses="$n"><when><math>$n</math> = 3 and $mi = x</when></award></answer>
      <answer name="e4s"><award referencesAreResponses="$P"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
      <answer name="e5s"><award referencesAreResponses="$P"><when><math>$P</math> = (1,2)</when></award></answer>
      <answer name="e6s"><award referencesAreResponses="$mi"><when><math extend="$mi" simplify /> = x</when></award></answer>
      <section name="sec">
        <answer name="s1"><award referencesAreResponses="$mi"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
        <answer name="s2"><award referencesAreResponses="$n"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
        <answer name="s3"><award referencesAreResponses="$n"><when><math>$n</math> = 3 and $mi = x</when></award></answer>
        <answer name="s4"><award referencesAreResponses="$P"><when>$n = 3 and $mi = x and $P = (1,2)</when></award></answer>
        <answer name="s5"><award referencesAreResponses="$P"><when><math>$P</math> = (1,2)</when></award></answer>
        <answer name="s6"><award referencesAreResponses="$mi"><when><math extend="$mi" simplify /> = x</when></award></answer>
      </section>
    </setup>
    <answer name="e1" extend="$e1s" />
    <answer name="e2" extend="$e2s" />
    <answer name="e3" extend="$e3s" />
    <answer name="e4" extend="$e4s" />
    <answer name="e5" extend="$e5s" />
    <answer name="e6" extend="$e6s" />
    <section name="sec2" extend="$sec" />
    <p name="p1">$w1.submittedResponse $w1.numSubmittedResponses $w1.creditAchieved | $c1.submittedResponse $c1.numSubmittedResponses $c1.creditAchieved | $e1.submittedResponse $e1.numSubmittedResponses $e1.creditAchieved | $sec2.s1.submittedResponse $sec2.s1.numSubmittedResponses $sec2.s1.creditAchieved</p>
    <p name="p2">$w2.submittedResponse $w2.numSubmittedResponses $w2.creditAchieved | $c2.submittedResponse $c2.numSubmittedResponses $c2.creditAchieved | $e2.submittedResponse $e2.numSubmittedResponses $e2.creditAchieved | $sec2.s2.submittedResponse $sec2.s2.numSubmittedResponses $sec2.s2.creditAchieved</p>
    <p name="p3">$w3.submittedResponse $w3.numSubmittedResponses $w3.creditAchieved | $c3.submittedResponse $c3.numSubmittedResponses $c3.creditAchieved | $e3.submittedResponse $e3.numSubmittedResponses $e3.creditAchieved | $sec2.s3.submittedResponse $sec2.s3.numSubmittedResponses $sec2.s3.creditAchieved</p>
    <p name="p4">$w4.submittedResponse $w4.numSubmittedResponses $w4.creditAchieved | $c4.submittedResponse $c4.numSubmittedResponses $c4.creditAchieved | $e4.submittedResponse $e4.numSubmittedResponses $e4.creditAchieved | $sec2.s4.submittedResponse $sec2.s4.numSubmittedResponses $sec2.s4.creditAchieved</p>
    <p name="p5">$w5.submittedResponse $w5.numSubmittedResponses $w5.creditAchieved | $c5.submittedResponse $c5.numSubmittedResponses $c5.creditAchieved | $e5.submittedResponse $e5.numSubmittedResponses $e5.creditAchieved | $sec2.s5.submittedResponse $sec2.s5.numSubmittedResponses $sec2.s5.creditAchieved</p>
    <p name="p6">$w6.submittedResponse $w6.numSubmittedResponses $w6.creditAchieved | $c6.submittedResponse $c6.numSubmittedResponses $c6.creditAchieved | $e6.submittedResponse $e6.numSubmittedResponses $e6.creditAchieved | $sec2.s6.submittedResponse $sec2.s6.numSubmittedResponses $sec2.s6.creditAchieved</p>
    <p name="nr">$w1.numResponses $c1.numResponses $e1.numResponses $sec2.s1.numResponses $w2.numResponses $c2.numResponses $e2.numResponses $sec2.s2.numResponses $w3.numResponses $c3.numResponses $e3.numResponses $sec2.s3.numResponses $w4.numResponses $c4.numResponses $e4.numResponses $sec2.s4.numResponses $w5.numResponses $c5.numResponses $e5.numResponses $sec2.s5.numResponses $w6.numResponses $c6.numResponses $e6.numResponses $sec2.s6.numResponses</p>
expect: { showsOf: [{ name: nr, shows: "1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1" }] }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: w1, expect: {} }
    - { do: submit, name: c1, expect: {} }
    - { do: submit, name: e1, expect: {} }
    - { do: submit, name: sec2.s1, expect: {} }
    - { do: submit, name: w2, expect: {} }
    - { do: submit, name: c2, expect: {} }
    - { do: submit, name: e2, expect: {} }
    - { do: submit, name: sec2.s2, expect: {} }
    - { do: submit, name: w3, expect: {} }
    - { do: submit, name: c3, expect: {} }
    - { do: submit, name: e3, expect: {} }
    - { do: submit, name: sec2.s3, expect: {} }
    - { do: submit, name: w4, expect: {} }
    - { do: submit, name: c4, expect: {} }
    - { do: submit, name: e4, expect: {} }
    - { do: submit, name: sec2.s4, expect: {} }
    - { do: submit, name: w5, expect: {} }
    - { do: submit, name: c5, expect: {} }
    - { do: submit, name: e5, expect: {} }
    - { do: submit, name: sec2.s5, expect: {} }
    - { do: submit, name: w6, expect: {} }
    - { do: submit, name: c6, expect: {} }
    - { do: submit, name: e6, expect: {} }
    - { do: submit, name: sec2.s6, expect: { showsOf: [{ name: p1, shows: "x 1 1 | x 1 1 | x 1 1 | x 1 1" }, { name: p2, shows: "3 1 1 | 3 1 1 | 3 1 1 | 3 1 1" }, { name: p3, shows: "3 1 1 | 3 1 1 | 3 1 1 | 3 1 1" }, { name: p4, shows: "(1,2) 1 1 | (1,2) 1 1 | (1,2) 1 1 | (1,2) 1 1" }, { name: p5, shows: "(1,2) 1 1 | (1,2) 1 1 | (1,2) 1 1 | (1,2) 1 1" }, { name: p6, shows: "x 1 1 | x 1 1 | x 1 1 | x 1 1" }, { name: nr, shows: "1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1" }] } }
```

```yaml case
name: referencesAreResponses naming a copy a repeat makes, by a number or by an index that changes, holds written out, copied and in an extend
doenetML: |
    <mathInput name="i" prefill="1" />
    <repeatForSequence name="r" length="3" valueName="v"><point name="q">($v,2)</point></repeatForSequence>
    <answer name="src"><mathInput name="dummy" />
      <award name="aw1"><when>$r[1].q.x = 1</when></award>
      <award name="aw2"><when>$r[$i].q.x = 1</when></award>
    </answer>
    <answer name="w1"><award referencesAreResponses="$r[1].q.x"><when>$r[1].q.x = 1</when></award></answer>
    <answer name="c1"><award copy="$aw1" referencesAreResponses="$r[1].q.x" /></answer>
    <answer name="w2"><award referencesAreResponses="$r[$i].q.x"><when>$r[$i].q.x = 1</when></award></answer>
    <answer name="c2"><award copy="$aw2" referencesAreResponses="$r[$i].q.x" /></answer>
    <setup>
      <answer name="e1s"><award referencesAreResponses="$r[1].q.x"><when>$r[1].q.x = 1</when></award></answer>
      <answer name="e2s"><award referencesAreResponses="$r[$i].q.x"><when>$r[$i].q.x = 1</when></award></answer>
      <section name="sec">
        <answer name="s1"><award referencesAreResponses="$r[1].q.x"><when>$r[1].q.x = 1</when></award></answer>
        <answer name="s2"><award referencesAreResponses="$r[$i].q.x"><when>$r[$i].q.x = 1</when></award></answer>
      </section>
    </setup>
    <answer name="e1" extend="$e1s" />
    <answer name="e2" extend="$e2s" />
    <section name="sec2" extend="$sec" />
    <p name="p1">$w1.numSubmittedResponses $w1.creditAchieved | $c1.numSubmittedResponses $c1.creditAchieved | $e1.numSubmittedResponses $e1.creditAchieved | $sec2.s1.numSubmittedResponses $sec2.s1.creditAchieved</p>
    <p name="p2">$w2.numSubmittedResponses $w2.creditAchieved | $c2.numSubmittedResponses $c2.creditAchieved | $e2.numSubmittedResponses $e2.creditAchieved | $sec2.s2.numSubmittedResponses $sec2.s2.creditAchieved</p>
    <p name="nr">$w1.numResponses $c1.numResponses $e1.numResponses $sec2.s1.numResponses $w2.numResponses $c2.numResponses $e2.numResponses $sec2.s2.numResponses</p>
expect: { showsOf: [{ name: nr, shows: "1 1 1 1 1 1 1 1" }], diagnostics: [{ level: info, marks: '$r[$i].q.x' }, { level: info, marks: '$r[$i].q.x' }, { level: info, marks: '$r[$i].q.x' }, { level: info, marks: '$r[$i].q.x' }, { level: info, marks: '$r[$i].q.x' }, { level: info, marks: '$r[$i].q.x' }, { level: info, marks: '$r[$i].q.x' }, { level: info, marks: '$r[$i].q.x' }] }
steps:
    - { do: submit, name: w1, expect: {} }
    - { do: submit, name: c1, expect: {} }
    - { do: submit, name: e1, expect: {} }
    - { do: submit, name: sec2.s1, expect: {} }
    - { do: submit, name: w2, expect: {} }
    - { do: submit, name: c2, expect: {} }
    - { do: submit, name: e2, expect: {} }
    - { do: submit, name: sec2.s2, expect: { showsOf: [{ name: p1, shows: "1 1 | 1 1 | 1 1 | 1 1" }, { name: p2, shows: "1 1 | 1 1 | 1 1 | 1 1" }] } }
    - { do: typeMath, name: i, value: "2", expect: {} }
    - { do: submit, name: w1, expect: {} }
    - { do: submit, name: c1, expect: {} }
    - { do: submit, name: e1, expect: {} }
    - { do: submit, name: sec2.s1, expect: {} }
    - { do: submit, name: w2, expect: {} }
    - { do: submit, name: c2, expect: {} }
    - { do: submit, name: e2, expect: {} }
    - { do: submit, name: sec2.s2, expect: { showsOf: [{ name: p1, shows: "1 1 | 1 1 | 1 1 | 1 1" }, { name: p2, shows: "1 0 | 1 0 | 1 0 | 1 0" }, { name: nr, shows: "1 1 1 1 1 1 1 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$r[$i].q.x"'
```

```yaml case
name: referencesAreResponses naming a coordinate of a select's one pick holds written out, copied and in an extend
doenetML: |
    <select name="s"><option><point>(1,2)</point></option></select>
    <answer name="src"><mathInput name="dummy" />
      <award name="aw"><when>$s.x = 1</when></award>
    </answer>
    <answer name="w"><award referencesAreResponses="$s.x"><when>$s.x = 1</when></award></answer>
    <answer name="c"><award copy="$aw" referencesAreResponses="$s.x" /></answer>
    <setup>
      <answer name="es"><award referencesAreResponses="$s.x"><when>$s.x = 1</when></award></answer>
      <section name="sec">
        <answer name="t"><award referencesAreResponses="$s.x"><when>$s.x = 1</when></award></answer>
      </section>
    </setup>
    <answer name="e" extend="$es" />
    <section name="sec2" extend="$sec" />
    <p name="p">$w.numResponses $w.numSubmittedResponses $w.creditAchieved | $c.numResponses $c.numSubmittedResponses $c.creditAchieved | $e.numResponses $e.numSubmittedResponses $e.creditAchieved | $sec2.t.numResponses $sec2.t.numSubmittedResponses $sec2.t.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "1 0 0 | 1 0 0 | 1 0 0 | 1 0 0" }] }
steps:
    - { do: submit, name: w, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: sec2.t, expect: { showsOf: [{ name: p, shows: "1 1 1 | 1 1 1 | 1 1 1 | 1 1 1" }] } }
```

```yaml case
name: referencesAreResponses naming a path through a group, or a select's math, holds written out, copied from an answer with or without an input, and in an extend
doenetML: |
    <number name="n">3</number>
    <group name="g"><text>a</text><point name="gp">(1,2)</point></group>
    <group name="g2" extend="$g" />
    <select name="sl"><option><math>x</math></option></select>
    <answer name="src"><mathInput name="dummy" />
      <award name="aw1"><when>$g.gp.x = 1 and $n = 3</when></award>
      <award name="aw2"><when>$g2.gp.x = 1 and $n = 3</when></award>
      <award name="aw3"><when><math>$g.gp.x + 1</math> = 2 and $n = 3</when></award>
      <award name="aw4"><when>$sl = x and $n = 3</when></award>
      <award name="aw5"><when><math>$sl</math> = x and $n = 3</when></award>
      <award name="aw6"><when><math>$sl + 1</math> = x + 1 and $n = 3</when></award>
    </answer>
    <answer name="srcn">
      <award name="bw1"><when>$g.gp.x = 1 and $n = 3</when></award>
      <award name="bw2"><when>$g2.gp.x = 1 and $n = 3</when></award>
      <award name="bw3"><when><math>$g.gp.x + 1</math> = 2 and $n = 3</when></award>
      <award name="bw4"><when>$sl = x and $n = 3</when></award>
      <award name="bw5"><when><math>$sl</math> = x and $n = 3</when></award>
      <award name="bw6"><when><math>$sl + 1</math> = x + 1 and $n = 3</when></award>
    </answer>
    <answer name="w1"><award referencesAreResponses="$g.gp.x"><when>$g.gp.x = 1 and $n = 3</when></award></answer>
    <answer name="c1"><award copy="$aw1" referencesAreResponses="$g.gp.x" /></answer>
    <answer name="d1"><award copy="$bw1" referencesAreResponses="$g.gp.x" /></answer>
    <answer name="w2"><award referencesAreResponses="$g2.gp.x"><when>$g2.gp.x = 1 and $n = 3</when></award></answer>
    <answer name="c2"><award copy="$aw2" referencesAreResponses="$g2.gp.x" /></answer>
    <answer name="d2"><award copy="$bw2" referencesAreResponses="$g2.gp.x" /></answer>
    <answer name="w3"><award referencesAreResponses="$g.gp.x"><when><math>$g.gp.x + 1</math> = 2 and $n = 3</when></award></answer>
    <answer name="c3"><award copy="$aw3" referencesAreResponses="$g.gp.x" /></answer>
    <answer name="d3"><award copy="$bw3" referencesAreResponses="$g.gp.x" /></answer>
    <answer name="w4"><award referencesAreResponses="$sl"><when>$sl = x and $n = 3</when></award></answer>
    <answer name="c4"><award copy="$aw4" referencesAreResponses="$sl" /></answer>
    <answer name="d4"><award copy="$bw4" referencesAreResponses="$sl" /></answer>
    <answer name="w5"><award referencesAreResponses="$sl"><when><math>$sl</math> = x and $n = 3</when></award></answer>
    <answer name="c5"><award copy="$aw5" referencesAreResponses="$sl" /></answer>
    <answer name="d5"><award copy="$bw5" referencesAreResponses="$sl" /></answer>
    <answer name="w6"><award referencesAreResponses="$sl"><when><math>$sl + 1</math> = x + 1 and $n = 3</when></award></answer>
    <answer name="c6"><award copy="$aw6" referencesAreResponses="$sl" /></answer>
    <answer name="d6"><award copy="$bw6" referencesAreResponses="$sl" /></answer>
    <setup>
      <answer name="e1s"><award referencesAreResponses="$g.gp.x"><when>$g.gp.x = 1 and $n = 3</when></award></answer>
      <answer name="e2s"><award referencesAreResponses="$g2.gp.x"><when>$g2.gp.x = 1 and $n = 3</when></award></answer>
      <answer name="e3s"><award referencesAreResponses="$g.gp.x"><when><math>$g.gp.x + 1</math> = 2 and $n = 3</when></award></answer>
      <answer name="e4s"><award referencesAreResponses="$sl"><when>$sl = x and $n = 3</when></award></answer>
      <answer name="e5s"><award referencesAreResponses="$sl"><when><math>$sl</math> = x and $n = 3</when></award></answer>
      <answer name="e6s"><award referencesAreResponses="$sl"><when><math>$sl + 1</math> = x + 1 and $n = 3</when></award></answer>
      <section name="sec">
        <answer name="s1"><award referencesAreResponses="$g.gp.x"><when>$g.gp.x = 1 and $n = 3</when></award></answer>
        <answer name="s2"><award referencesAreResponses="$g2.gp.x"><when>$g2.gp.x = 1 and $n = 3</when></award></answer>
        <answer name="s3"><award referencesAreResponses="$g.gp.x"><when><math>$g.gp.x + 1</math> = 2 and $n = 3</when></award></answer>
        <answer name="s4"><award referencesAreResponses="$sl"><when>$sl = x and $n = 3</when></award></answer>
        <answer name="s5"><award referencesAreResponses="$sl"><when><math>$sl</math> = x and $n = 3</when></award></answer>
        <answer name="s6"><award referencesAreResponses="$sl"><when><math>$sl + 1</math> = x + 1 and $n = 3</when></award></answer>
      </section>
    </setup>
    <answer name="e1" extend="$e1s" />
    <answer name="e2" extend="$e2s" />
    <answer name="e3" extend="$e3s" />
    <answer name="e4" extend="$e4s" />
    <answer name="e5" extend="$e5s" />
    <answer name="e6" extend="$e6s" />
    <section name="sec2" extend="$sec" />
    <p name="p1">$w1.submittedResponse $w1.numSubmittedResponses $w1.creditAchieved | $c1.submittedResponse $c1.numSubmittedResponses $c1.creditAchieved | $d1.submittedResponse $d1.numSubmittedResponses $d1.creditAchieved | $e1.submittedResponse $e1.numSubmittedResponses $e1.creditAchieved | $sec2.s1.submittedResponse $sec2.s1.numSubmittedResponses $sec2.s1.creditAchieved</p>
    <p name="p2">$w2.numSubmittedResponses $w2.creditAchieved | $c2.numSubmittedResponses $c2.creditAchieved | $d2.numSubmittedResponses $d2.creditAchieved | $e2.numSubmittedResponses $e2.creditAchieved | $sec2.s2.numSubmittedResponses $sec2.s2.creditAchieved</p>
    <p name="p3">$w3.submittedResponse $w3.numSubmittedResponses $w3.creditAchieved | $c3.submittedResponse $c3.numSubmittedResponses $c3.creditAchieved | $d3.submittedResponse $d3.numSubmittedResponses $d3.creditAchieved | $e3.submittedResponse $e3.numSubmittedResponses $e3.creditAchieved | $sec2.s3.submittedResponse $sec2.s3.numSubmittedResponses $sec2.s3.creditAchieved</p>
    <p name="p4">$w4.numSubmittedResponses $w4.creditAchieved | $c4.numSubmittedResponses $c4.creditAchieved | $d4.numSubmittedResponses $d4.creditAchieved | $e4.numSubmittedResponses $e4.creditAchieved | $sec2.s4.numSubmittedResponses $sec2.s4.creditAchieved</p>
    <p name="p5">$w5.numSubmittedResponses $w5.creditAchieved | $c5.numSubmittedResponses $c5.creditAchieved | $d5.numSubmittedResponses $d5.creditAchieved | $e5.numSubmittedResponses $e5.creditAchieved | $sec2.s5.numSubmittedResponses $sec2.s5.creditAchieved</p>
    <p name="p6">$w6.numSubmittedResponses $w6.creditAchieved | $c6.numSubmittedResponses $c6.creditAchieved | $d6.numSubmittedResponses $d6.creditAchieved | $e6.numSubmittedResponses $e6.creditAchieved | $sec2.s6.numSubmittedResponses $sec2.s6.creditAchieved</p>
    <p name="nr">$w1.numResponses $c1.numResponses $d1.numResponses $e1.numResponses $sec2.s1.numResponses $w2.numResponses $c2.numResponses $d2.numResponses $e2.numResponses $sec2.s2.numResponses $w3.numResponses $c3.numResponses $d3.numResponses $e3.numResponses $sec2.s3.numResponses $w4.numResponses $c4.numResponses $d4.numResponses $e4.numResponses $sec2.s4.numResponses $w5.numResponses $c5.numResponses $d5.numResponses $e5.numResponses $sec2.s5.numResponses $w6.numResponses $c6.numResponses $d6.numResponses $e6.numResponses $sec2.s6.numResponses</p>
expect: { showsOf: [{ name: nr, shows: "1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1" }] }
steps:
    - { do: submit, name: w1, expect: {} }
    - { do: submit, name: c1, expect: {} }
    - { do: submit, name: d1, expect: {} }
    - { do: submit, name: e1, expect: {} }
    - { do: submit, name: sec2.s1, expect: {} }
    - { do: submit, name: w2, expect: {} }
    - { do: submit, name: c2, expect: {} }
    - { do: submit, name: d2, expect: {} }
    - { do: submit, name: e2, expect: {} }
    - { do: submit, name: sec2.s2, expect: {} }
    - { do: submit, name: w3, expect: {} }
    - { do: submit, name: c3, expect: {} }
    - { do: submit, name: d3, expect: {} }
    - { do: submit, name: e3, expect: {} }
    - { do: submit, name: sec2.s3, expect: {} }
    - { do: submit, name: w4, expect: {} }
    - { do: submit, name: c4, expect: {} }
    - { do: submit, name: d4, expect: {} }
    - { do: submit, name: e4, expect: {} }
    - { do: submit, name: sec2.s4, expect: {} }
    - { do: submit, name: w5, expect: {} }
    - { do: submit, name: c5, expect: {} }
    - { do: submit, name: d5, expect: {} }
    - { do: submit, name: e5, expect: {} }
    - { do: submit, name: sec2.s5, expect: {} }
    - { do: submit, name: w6, expect: {} }
    - { do: submit, name: c6, expect: {} }
    - { do: submit, name: d6, expect: {} }
    - { do: submit, name: e6, expect: {} }
    - { do: submit, name: sec2.s6, expect: { showsOf: [{ name: p1, shows: "1 1 1 | 1 1 1 | 1 1 1 | 1 1 1 | 1 1 1" }, { name: p2, shows: "1 1 | 1 1 | 1 1 | 1 1 | 1 1" }, { name: p3, shows: "1 1 1 | 1 1 1 | 1 1 1 | 1 1 1 | 1 1 1" }, { name: p4, shows: "1 1 | 1 1 | 1 1 | 1 1 | 1 1" }, { name: p5, shows: "1 1 | 1 1 | 1 1 | 1 1 | 1 1" }, { name: p6, shows: "1 1 | 1 1 | 1 1 | 1 1 | 1 1" }, { name: nr, shows: "1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1" }] } }
```

```yaml case
name: referencesAreResponses keeps only the reference it names, copied from an answer with no input, after its index changes
doenetML: |
    <list name="l" type="number">4 5 6</list>
    <mathInput name="i" prefill="1" />
    <mathInput name="m" />
    <answer name="srcn">
      <award name="bw1"><when>$l[$i] = $m</when></award>
    </answer>
    <answer name="w1"><award referencesAreResponses="$l[$i]"><when>$l[$i] = $m</when></award></answer>
    <answer name="d1"><award copy="$bw1" referencesAreResponses="$l[$i]" /></answer>
    <setup>
      <answer name="e1s"><award referencesAreResponses="$l[$i]"><when>$l[$i] = $m</when></award></answer>
      <section name="sec">
        <answer name="s1"><award referencesAreResponses="$l[$i]"><when>$l[$i] = $m</when></award></answer>
      </section>
    </setup>
    <answer name="e1" extend="$e1s" />
    <section name="sec2" extend="$sec" />
    <p name="p1">$w1.submittedResponse $w1.numSubmittedResponses $w1.creditAchieved | $d1.submittedResponse $d1.numSubmittedResponses $d1.creditAchieved | $e1.submittedResponse $e1.numSubmittedResponses $e1.creditAchieved | $sec2.s1.submittedResponse $sec2.s1.numSubmittedResponses $sec2.s1.creditAchieved</p>
    <p name="nr">$w1.numResponses $d1.numResponses $e1.numResponses $sec2.s1.numResponses</p>
expect: { showsOf: [{ name: nr, shows: "1 1 1 1" }], diagnostics: [{ level: info, marks: '$l[$i]' }, { level: info, marks: '$l[$i]' }, { level: info, marks: '$l[$i]' }, { level: info, marks: '$l[$i]' }, { level: info, marks: '$l[$i]' }, { level: info, marks: '$l[$i]' }, { level: info, marks: '$l[$i]' }, { level: info, marks: '$l[$i]' }] }
steps:
    - { do: submit, name: w1, expect: {} }
    - { do: submit, name: d1, expect: {} }
    - { do: submit, name: e1, expect: {} }
    - { do: submit, name: sec2.s1, expect: { showsOf: [{ name: p1, shows: "4 1 0 | 4 1 0 | 4 1 0 | 4 1 0" }] } }
    - { do: typeMath, name: i, value: "2", expect: {} }
    - { do: submit, name: w1, expect: {} }
    - { do: submit, name: d1, expect: {} }
    - { do: submit, name: e1, expect: {} }
    - { do: submit, name: sec2.s1, expect: { showsOf: [{ name: p1, shows: "5 1 0 | 5 1 0 | 5 1 0 | 5 1 0" }, { name: nr, shows: "1 1 1 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[$i]"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a response naming no property of its component is an error at load
doenetML: |
    <text name="t">hi</text> <point name="P">(1,2)</point>
    <answer name="a"><considerAsResponses>$t.foo $P.X $t</considerAsResponses><award><when>true</when></award></answer>
    <p>$a.currentResponses.t</p>
expect:
    shows: "hi (1,2) [answer] ⟦e0106⟧ ⟦e0106⟧ hi"
    diagnostics:
        - { level: error, marks: $t.foo, code: doenet-e0106 }
        - { level: error, marks: $P.X, code: doenet-e0106 }
```

```yaml case
name: a math the awards read twice is one response, in one award or in two
doenetML: |
    <mathInput name="mi"/><math name="m">$mi+1</math><answer name="a"><award><when>$m = 1+1</when></award><award credit="0.5"><when>$m = 2+1</when></award></answer><answer name="b"><award><when>$m = 1+1 or $m = 2+1</when></award></answer>
    <p name="p">$a.submittedResponse|$a.creditAchieved|$b.submittedResponse|$b.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "＿|0|＿|0" }] }
steps:
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "2+1|0.5|2+1|1" }] } }
expectedFailures:
    js:
        ref: "#4383"
        reason: "the math is two responses, so `submittedResponse` names nothing"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0102 at "$a.submittedResponse"'
            - 'after the load: unexpected error doenet-e0102 at "$b.submittedResponse"'
            - 'after step 1 (typeMath): unexpected error doenet-e0102 at "$a.submittedResponse"'
            - 'after step 1 (typeMath): unexpected error doenet-e0102 at "$b.submittedResponse"'
            - 'after step 2 (submit): unexpected error doenet-e0102 at "$a.submittedResponse"'
            - 'after step 2 (submit): unexpected error doenet-e0102 at "$b.submittedResponse"'
            - "after step 3 (submit): p shows"
            - 'after step 3 (submit): unexpected error doenet-e0102 at "$a.submittedResponse"'
            - 'after step 3 (submit): unexpected error doenet-e0102 at "$b.submittedResponse"'
```

```yaml case
name: with no input, a math, a text and a boolean input read in one award are three responses, each recorded as what it is
principle: [TYPES-2.2, ANSWERS-1.2]
doenetML: |
    <mathInput name="mi"/><textInput name="ti"/><booleanInput name="bi"/>
    <answer name="a"><award><when>$mi = x and $ti = hello and $bi</when></award></answer>
    <p name="p">$a.submittedResponses.mi|$a.submittedResponses.ti|<boolean extend="$a.submittedResponses.bi"/>|$a.creditAchieved</p><p name="n">$a.numResponses</p>
expect: { showsOf: [{ name: p, shows: "＿|＿|false|0" }, { name: n, shows: "3" }] }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: typeText, name: ti, value: hello, expect: {} }
    - { do: setBoolean, name: bi, value: true, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "x|hello|true|1" }, { name: n, shows: "3" }] } }
    - { do: typeText, name: ti, value: bye, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "x|bye|true|0" }, { name: n, shows: "3" }] } }
```

```yaml case
name: an answer in a repeat records the item its award reads
principle: REPEATS-1.1
doenetML: |
    <setup><list name="l" type="number">1 2</list></setup>
    <repeat for="$l" valueName="v" name="r"><answer name="a"><award><when>$v = 1</when></award></answer></repeat>
    <p name="p">$r[1].a.submittedResponse $r[1].a.creditAchieved|$r[2].a.submittedResponse $r[2].a.creditAchieved</p>
expect: {}
steps:
    - { do: submit, name: "r[1].a", expect: {} }
    - { do: submit, name: "r[2].a", expect: { showsOf: [{ name: p, shows: "1 1|2 0" }] } }
```

```yaml case
name: a number `<considerAsResponses>` names twice is one response
principle: ANSWERS-1.2
doenetML: |
    <number name="n">3</number><answer name="a"><considerAsResponses>$n $n</considerAsResponses><award><when>$n = 3</when></award></answer>
    <p name="p">$a.submittedResponse|$a.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "＿|0" }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "3|1" }] } }
expectedFailures:
    js:
        ref: "#4383"
        reason: "the number is two responses, so `submittedResponse` names nothing"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0102 at "$a.submittedResponse"'
            - "after step 1 (submit): p shows"
            - 'after step 1 (submit): unexpected error doenet-e0102 at "$a.submittedResponse"'
```

```yaml case
name: a referencesAreResponses written with no $ is an error at it, and the answer works as if it weren't written
principle: DIAGNOSTICS-2.8
doenetML: |
    <mathInput name="n1"/> <mathInput name="n2"/> <answer name="a"><award referencesAreResponses="n1 n2"><when>$n1+$n2=3</when></award></answer> <p name="p">$a.creditAchieved</p>
expect:
    shows: "[] [] [answer] ⟦⟧ 0"
    diagnostics:
        - { level: error, marks: 'referencesAreResponses="n1 n2"' }
steps:
    - { do: typeMath, name: n1, value: "1", expect: {} }
    - { do: typeMath, name: n2, value: "2", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1" }] } }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "referencesAreResponses=\"n1 n2\""'
            - 'unexpected warning doenet-w0077 at "referencesAreResponses=\"n1 n2\""'
    cells:
        ref: "#5234"
        reason: "the answer is refused, an error box in its place"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "referencesAreResponses=\"n1 n2\""'
            - 'after step 1 (typeMath): no error at "referencesAreResponses=\"n1 n2\""'
            - 'after step 2 (typeMath): no error at "referencesAreResponses=\"n1 n2\""'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><award referencesAreResponses=\"n1 n2\"><when>$n1+$n2=3</when></award></answer>"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<answer name=\"a\"><award referencesAreResponses=\"n1 n2\"><when>$n1+$n2=3</when></award></answer>"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<answer name=\"a\"><award referencesAreResponses=\"n1 n2\"><when>$n1+$n2=3</when></award></answer>"'
            - 'after step 3 (submit): Error: the cells bridge has no renderer action _error.submitAnswer that'
```

### ANSWERS-2.2: an award or a choice can only be copied

**Rule.** An `<award>` records the submissions of the answer holding it, and a `<choice>` those
of its choice input, so neither can be made with `extend` or `copyWithState`: an error at load
that suggests `copy`. A `copy` writes the award or choice again, a new one of the answer or input
it is in: a tolerance ladder in one answer, or an award defined in a `<setup>` and copied into
several. An award or choice outside an answer or choice input gets no warning. A bare `$aw` or
`$c` is its value (REFERENCES-1.3); `<answer extend>` is two answers sharing state, and is
allowed.

**Examples.**
| Written | Result |
|---|---|
| `<answer><mathInput name="mi"/><award name="aw"><when>$mi = x</when></award></answer><answer><mathInput/><award extend="$aw"/></answer>` | an error at `<award extend="$aw"/>` (today `e0078`), an error box in its place |
| `<answer name="a"><mathInput name="mi"/><award name="aw">x</award></answer><answer name="b"><mathInput name="mj"/><award copy="$aw"/></answer><p>$a.creditAchieved $b.creditAchieved</p>` | type `x` in `mj`, submit `b`: `0 1` |
| `<choiceInput><choice name="c">a</choice><choice>b</choice></choiceInput><choiceInput><choice extend="$c"/><choice>d</choice></choiceInput>` | an error at `<choice extend="$c"/>` (today `e0078`), an error box in its place |

**Related.** ANSWERS-1.1, REFERENCES-1.3, REFERENCES-2.3, COPIES-1.1.

**Status.** Known violations: #5071 (the JavaScript core warns at an award outside an answer that nothing copies).

**Cases.**

```yaml case
name: an award can't be extended
doenetML: <answer><mathInput name="mi"/><award name="aw"><when>$mi = x</when></award></answer><answer><mathInput/><award extend="$aw"/></answer>
expect:
    shows: "[answer] ⟦e0078⟧ [answer]"
    diagnostics:
        - { level: error, marks: <award extend="$aw"/>, code: doenet-e0078 }
```

```yaml case
name: a copied award is the new answer's own
doenetML: <answer name="a"><mathInput name="mi"/><award name="aw">x</award></answer><answer name="b"><mathInput name="mj"/><award copy="$aw"/></answer><p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - do: typeMath
      name: mj
      value: x
      expect: { shows: "[answer] [answer] 0 0" }
    - do: submit
      name: b
      expect: { shows: "[answer] [answer] 0 1" }
```

```yaml case
name: a choice can't be extended
doenetML: <choiceInput><choice name="c">a</choice><choice>b</choice></choiceInput><choiceInput><choice extend="$c"/><choice>d</choice></choiceInput>
expect:
    shows: "[] ⟦e0078⟧ []"
    diagnostics:
        - { level: error, marks: <choice extend="$c"/>, code: doenet-e0078 }
```

```yaml case
name: a choice made with extend or copyWithState is no choice of its input
doenetML: |
    <choiceInput name="ci"><choice name="c">a</choice><choice extend="$c"/><choice>b</choice></choiceInput>
    <choiceInput name="cj"><choice name="d">a</choice><choice copyWithState="$d"/><choice>b</choice></choiceInput>
    <p name="p">$ci.choiceTexts | $cj.choiceTexts</p>
expect:
    showsOf: [{ name: p, shows: "a, b | a, b" }]
    diagnostics:
        - { level: error, marks: <choice extend="$c"/>, code: doenet-e0078 }
        - { level: error, marks: <choice copyWithState="$d"/>, code: doenet-e0078 }
```

```yaml case
name: a copyWithState of an award or a choice is an error too
doenetML: |
    <setup><award name="aw"><when>$mi = 2</when></award></setup><mathInput name="mi"/>
    <answer name="ans"><award name="aw2" copyWithState="$aw"/></answer>
    <choiceInput name="ci"><choice name="c">a</choice><choice copyWithState="$c"/><choice>b</choice></choiceInput>
expect:
    shows: "[] ⟦e0078⟧ [answer] ⟦e0078⟧ []"
    diagnostics:
        - { level: error, marks: <award name="aw2" copyWithState="$aw"/>, code: doenet-e0078 }
        - { level: error, marks: <choice copyWithState="$c"/>, code: doenet-e0078 }
```

```yaml case
name: an extend written as an award is an error when what it names is known only as the document runs
doenetML: <mathInput name="mi"/><repeatForSequence name="r" length="2" valueName="v"><award name="aw"><when>$mi = $v</when></award></repeatForSequence><answer><award extend="$r[1].aw"/></answer>
expect:
    shows: "[] ⟦e0078⟧ [answer]"
    diagnostics:
        - { level: error, marks: '<award extend="$r[1].aw"/>', code: doenet-e0078 }
```

```yaml case
principle: NAMES-1.1
name: an Award in another case is an unknown tag, not an award
doenetML: <setup><award name="aw"><when>$mi = 2</when></award></setup><mathInput name="mi"/><answer name="ans"><Award name="aw2" copy="$aw"/></answer><answer name="ans2"><Award name="aw3" extend="$aw"/></answer><answer name="ans3"><Award name="aw4" copyWithState="$aw"/></answer>
expect:
    shows: "[] [] ⟦e0002⟧ [] ⟦e0002⟧ [] ⟦e0002⟧"
    diagnostics:
        - { level: error, marks: <Award name="aw2" copy="$aw"/>, code: doenet-e0002 }
        - { level: error, marks: <Award name="aw3" extend="$aw"/>, code: doenet-e0002 }
        - { level: error, marks: <Award name="aw4" copyWithState="$aw"/>, code: doenet-e0002 }
expectedFailures:
    cells:
        ref: "ADR 0130"
        reason: "an answer whose awards are all unknown tags draws as an answer with its button, where the JavaScript core draws only its input"
        fails:
            - "after the load: shows"
```

```yaml case
name: a copy, a bare reference, an extend of an answer and of what holds an award are no error
doenetML: |
    <setup><award name="aw"><when>$mi = 2</when></award></setup><mathInput name="mi"/>
    <answer name="a1"><award copy="$aw" credit="0.5"/></answer><p>$aw</p>
    <section name="s"><answer name="a2"><award><when>$mi = 2</when></award></answer></section><section extend="$s"/>
    <choiceInput><choice name="c">a</choice><choice copy="$c"/></choiceInput>
    <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput extend="$ci"/>
expect: { shows: "[] [answer] false [answer] [answer] [] [] []" }
```

```yaml case
principle: COPIES-1.1
name: a copied award gives credit from its own answer's submission
doenetML: |
    <mathInput name="mi"/>
    <answer name="a1"><award name="aw1"><when>$mi = 2</when></award></answer><answer name="a2"><award copy="$aw1"/></answer>
    <p>$a1.creditAchieved $a2.creditAchieved</p>
expect: { shows: "[] [answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "[2] [answer] [answer] 1 0" } }
    - { do: submit, name: a2, expect: { shows: "[2] [answer] [answer] 1 1" } }
```

```yaml case
principle: COPIES-1.1
name: an answer holding a copied award adds the input the written-out award gets
doenetML: |
    <setup><award name="text"><text>hi</text></award><award name="boolean"><boolean>true</boolean></award><award name="when"><when>$mi = 2</when></award></setup><mathInput name="mi"/>
    <answer name="t"><award copy="$text"/></answer> <answer name="b"><award copy="$boolean"/></answer> <answer name="w"><award copy="$when"><text>hi</text></award></answer>
    <p>$t.creditAchieved $b.creditAchieved $w.creditAchieved</p>
expect: { shows: "[] [answer] [answer] [answer] 0 0 0" }
steps:
    - { do: typeText, name: t, value: hi, expect: {} }
    - { do: setBoolean, name: b, value: true, expect: {} }
    - { do: typeText, name: w, value: hi, expect: {} }
    - { do: submit, name: t, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: w, expect: { shows: "[] [answer] [answer] [answer] 1 1 1" } }
```

```yaml case
name: a copied award takes the attributes written on it
doenetML: |
    <answer name="an"><mathInput name="mi" /><award name="aw"><when>$mi = 1.1</when></award><award copy="$aw" credit="0.5" allowedErrorInNumbers="0.001" /></answer>
    <answer name="sg"><award name="aws">1.1</award><award copy="$aws" credit="0.5" allowedErrorInNumbers="0.001" /></answer>
    <p>$an.creditAchieved $sg.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi, value: "1.101", expect: {} }
    - { do: typeMath, name: sg, value: "1.101", expect: {} }
    - { do: submit, name: an, expect: {} }
    - { do: submit, name: sg, expect: { shows: "[answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: mi, value: "1.11", expect: {} }
    - { do: typeMath, name: sg, value: "1.11", expect: {} }
    - { do: submit, name: an, expect: {} }
    - { do: submit, name: sg, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: mi, value: "1.1", expect: {} }
    - { do: typeMath, name: sg, value: "1.1", expect: {} }
    - { do: submit, name: an, expect: {} }
    - { do: submit, name: sg, expect: { shows: "[answer] [answer] 1 1" } }
```

```yaml case
name: a copied choice is a choice of the input it is copied into, chosen there and not in its source's
doenetML: |
    <setup><choice name="cat0">cat</choice></setup>
    <choiceInput name="ci1"><choice copy="$cat0" name="cat1"/><choice name="dog1">dog</choice></choiceInput>
    <choiceInput name="ci2"><choice copy="$cat1" name="cat2"/><choice copy="$dog1" name="dog2"/><choice>monkey</choice></choiceInput>
    <p name="p">$cat0.selected $cat1.selected $cat2.selected $dog1.selected $dog2.selected</p>
expect: { shows: "[] [] false false false false false" }
steps:
    - do: choose
      name: ci1
      text: cat
      expect: { shows: "[cat] [] false true false false false" }
    - do: choose
      name: ci2
      text: dog
      expect: { shows: "[cat] [dog] false true false false true" }
    - do: choose
      name: ci2
      text: cat
      expect: { shows: "[cat] [cat] false true true false false" }
```

```yaml case
name: a choice copied from outside any choice input is a choice of the input, with its source's credit
doenetML: |
    <choice name="c1" credit="1">cat</choice>
    <answer name="a"><choiceInput name="ci"><choice copy="$c1"/><choice>dog</choice></choiceInput></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "cat [answer] 0" }
steps:
    - { do: choose, name: ci, text: dog, expect: {} }
    - { do: submit, name: a, expect: { shows: "cat [answer] 0" } }
    - { do: choose, name: ci, text: cat, expect: {} }
    - { do: submit, name: a, expect: { shows: "cat [answer] 1" } }
```

```yaml case
principle: COPIES-1.1
name: a copied choice is chosen and submitted in its own answer, with the credit written on it
doenetML: |
    <answer name="a1"><choiceInput name="ci1"><choice name="cat" credit="1">meow</choice><choice>woof</choice></choiceInput></answer>
    <answer name="a2"><choiceInput name="ci2"><choice>woof</choice><choice copy="$cat" credit="0.5"/></choiceInput></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $cat.submitted</p>
expect: { shows: "[answer] [answer] 0 0 false" }
steps:
    - { do: choose, name: ci2, index: 2, expect: {} }
    - { do: submit, name: a2, expect: { shows: "[answer] [answer] 0 0.5 false" } }
```

```yaml case
name: an award outside an answer gets no warning, at the top level, in a document tag, in a repeat, and with a property of it read
doenetML: |
    <p>a</p>
    <award><when>true</when></award>
expect: { shows: a }
steps:
    - do: load
      doenetML: |
          <document><p>a</p>
          <award><when>true</when></award></document>
      expect: { shows: a }
    - do: load
      doenetML: |
          <award name="aw"><when>true</when></award><p>$aw.awarded</p>
      expect: { shows: "false" }
    - do: load
      doenetML: |
          <p>$r[1].aw.awarded</p>
          <repeat name="r" for="1 2" valueName="v"><award name="aw"><when>true</when></award></repeat>
      expect: { shows: "false" }
expectedFailures:
    js:
        ref: "#5071"
        reason: "a warning (w0107) at the award"
        fails:
            - 'after the load: unexpected warning doenet-w0107 at "<award><when>true</when></award>"'
            - 'after step 1 (load): unexpected warning doenet-w0107 at "<award><when>true</when></award>"'
            - 'after step 2 (load): unexpected warning doenet-w0107 at "<award name=\"aw\"><when>true</when></award>"'
            - 'after step 3 (load): unexpected warning doenet-w0107 at "<award name=\"aw\"><when>true</when></award>"'
```

```yaml case
name: an award written in an iteration, of a repeat or of a repeat in one, is copied into an answer by index, with no diagnostic
principle: NAMES-1.3
doenetML: |
    <answer name="ans"><mathInput name="mi"/><award copy="$r[1].aw"/></answer>
    <repeat name="r" for="1 2" valueName="v"><award name="aw"><when>true</when></award></repeat>
    <p name="p">$ans.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - do: load
      doenetML: |
          <answer name="ans"><mathInput name="mi"/><award copy="$r[1].q[2].aw"/></answer>
          <repeat name="r" for="1 2" valueName="v"><repeat name="q" for="1 2" valueName="w"><award name="aw"><when>true</when></award></repeat></repeat>
          <p name="p">$ans.creditAchieved</p>
      expect: { showsOf: [{ name: p, shows: "0" }] }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "1" }] } }
expectedFailures:
    cells:
        ref: "#5078"
        reason: "an award copied from an iteration is refused, and the whole answer with it"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"ans\"><mathInput name=\"mi\"/><award copy=\"$r[1].aw\"/></answer>"'
            - 'after step 1 (typeMath): Error: "mi" does not resolve: notFound'
```

```yaml case
name: an award that reads an input written in an answer in a case is copied into that answer, shown or not, with an info at the award's reference
doenetML: |
    <booleanInput name="b"/>
    <award name="aw"><when>$mi = x</when></award>
    <conditionalContent><case condition="$b"><answer name="ans"><mathInput name="mi"/><award copy="$aw"/></answer><p name="p">$ans.creditAchieved</p></case></conditionalContent>
expect: { shows: "[false]", diagnostics: [{ level: info, marks: '$mi' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$mi"'
    cells:
        ref: "#5078, #5180"
        reason: "an award reading an input written in a case is refused, and the answer copying it; no info at load where a reader could cause it"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$mi"'
            - 'after step 1 (setBoolean): no info at "$mi"'
            - 'after the load: unexpected error cells-unsupported at "<when>$mi = x</when>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<when>$mi = x</when>"'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"ans\"><mathInput name=\"mi\"/><award copy=\"$aw\"/></answer>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<answer name=\"ans\"><mathInput name=\"mi\"/><award copy=\"$aw\"/></answer>"'
            - "after step 1 (setBoolean): p shows"
            - 'after step 2 (typeMath): Error: "mi" does not resolve: notFound'
```

```yaml case
name: an award in a section, copied into an answer elsewhere, reads the answer's input, with no diagnostic
doenetML: |
    <section><award name="aw"><when>$mi=x</when></award></section><answer name="a"><mathInput name="mi"/><award copy="$aw"/></answer>
    <p name="p">$a.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1" }] } }
```

---

## Tier 3

- **The check-work button has one label,** `submitLabel`, whose default depends on
  `showCorrectness`; `submitLabelNoCorrectness` is a deprecated spelling of it, with a warning
  (`answer.submit-label`).
- **Counting a set's elements** (a math holding a set has `numDimensions` 1, whatever its
  elements) waits until authors need it.
- **A `"submitted"` event's `timestamp`** is ISO 8601 UTC, and the event `version` is `0.2.0`.
