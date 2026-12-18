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
  the input instead. When the responses share a type, `<list extend="$a.submittedResponses"/>` is a
  list of them.
- **Before the first submission,** every response is a blank, `＿`, in every form: `$a`,
  `$a.submittedResponse`, and each field. A response whose input has no name, beside another
  response, can't be reached by name: name the input.
- A host is sent each submission's responses in order, each with the path of its input.

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>` | shows `＿ 0`. Type `x` in `mi`, submit `a`: `x 1` |
| the same answer, with `<p>$a</p>` | shows `＿`. Type `x` in `mi`, submit `a`: `x` |
| `<mathInput name="mi" forAnswer="$a"/><answer name="a"><award><when>$mi = x</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>` | shows `[] ＿ 0`. Type `x` in `mi`, submit `a`: `[x] x 1` |
| `<answer name="a"><mathInput name="mi"/><textInput name="ti"/><award><when>$mi = x and $ti = hello</when></award></answer><p>$a.submittedResponses.mi $a.submittedResponses.ti</p>` | shows `＿ ＿`. Type `x` in `mi` and `hello` in `ti`, submit `a`: `x hello` |
| `<answer name="a"><repeatForSequence name="r" from="1" to="2"><mathInput name="ri"/></repeatForSequence><award><when>$r[1].ri = x and $r[2].ri = y</when></award></answer><p>$a.submittedResponses.r[2].ri $a.creditAchieved</p>` | shows `＿ 0`. Type `x` and `y` in the two inputs, submit `a`: `y 1` |
| `<answer name="a"><mathInput name="m1"/><mathInput name="m2"/><award><when>$m1 = x and $m2 = y</when></award></answer><p>$a.submittedResponse</p>` | an error at `$a.submittedResponse` (today `e0102`), an error box in its place |
| the same answer, with `<p>$a.submittedResponses[1]</p>` | an error at `$a.submittedResponses[1]` (today `w0188` at error level), an error box in its place |

**Exceptions.** What a bare `$a`, or the whole record, gives for an answer with several responses,
and what the record is: open, #3192. An answer with no inputs: ANSWERS-2.1. Each response's type:
TYPES-2.2.

**Related.** ANSWERS-2.1, TYPES-2.2, NAMES-1.2, REFERENCES-1.3, LISTS-2.4, VALUES-1.2.

**Status.** Known violations: #2756 (an input in a repeat or case in the answer isn't a response,
and the fields of an extended or copied answer with content of its own name nothing). Open: #3192.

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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a bare $a is a copy of the answer, not its response"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (submit): shows"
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a text response before the first submission is an empty text, not ＿"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeText): shows"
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

### ANSWERS-1.3: an answer's type comes from its input

**Rule.** An award's content is compared with the input written in the answer, so that input's
type is the answer's type, and plain text in every award of the answer, a copied award included,
is read as that type. With no input in the answer, the awards' typed content decides it,
references included, and so decides the input the answer adds. Whether the answer adds an input,
and which, is decided at load from what is written, never from a value as the document runs, so
the input never comes or goes. Authors write `type` only when nothing else decides it; it is
matched exactly, after trimming.
- A written `type` that disagrees with the input is an error at load, at `type`, and is ignored.
  A `type` that names no type is a warning at `type`.
- Award content of another type than the input can never earn credit: a warning at load at the
  content. Where the same content is also a boolean–number mix, this is the one warning. A
  warning about a reference names its value ("`$t` gives a text").
- With several inputs, an award with content and no `<when>` is compared with nothing: a warning
  at load at the award, suggesting a `<when>`.
- A `forAnswer` input is reached only through a `<when>`. An answer with one, whose award has
  content and no `<when>`, adds an input of its own: a warning at load at the award, suggesting
  moving the input inside or a `<when>`.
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
| `<answer><textInput/><award><math>2</math></award></answer>` | a warning at `<math>2</math>` (today `w0205`) |
| `<textInput name="t"/><answer><mathInput/><award>$t</award></answer>` | a warning at `$t` quoting `$t` (today `w0205`) |
| `<answer><mathInput/><mathInput/><award>x</award></answer>` | a warning at `<award>x</award>` (today `w0206`) |
| `<mathInput forAnswer="$a"/><answer name="a"><award>x</award></answer>` | shows `[]`, a warning at `<award>x</award>` (today `w0207`) |

**Exceptions.** A list award: ANSWERS-1.8. What an answer records: ANSWERS-1.2, ANSWERS-2.1.

**Related.** TYPES-1.1, TYPES-2.1, TYPES-2.6, ANSWERS-1.2, ANSWERS-1.8, DIAGNOSTICS-2.3,
DIAGNOSTICS-2.4.

**Status.** Known violations: #2764 (an answer whose award is a point past the end of a list, or in
error, has no input), #2580 (an answer adds a `<mathInput>` for a copied award whose source isn't
known at load), #2647 (`type` in another case has no `w0197` yet).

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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an <award> outside an <answer> is cells-unsupported, so its copy is boxed"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<award name=\"aw\">hello</award>"'
            - 'after the load: unexpected error cells-boxed-referent at "<answer name=\"a\"><textInput'
            - 'after step 1 (typeText): Error: "ti" does not resolve: notFound'
```

```yaml case
name: typed award content decides, and plain text follows it
doenetML: <answer><award><text>hello</text></award><award credit="0.5">hi</award></answer>
expect: { shows: "[answer]" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <text> award reads the answer as math: cells-unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer><award><text>hello</text></'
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
    shows: "[answer]"
    diagnostics:
        - { level: error, marks: type="math", code: doenet-e0092 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "cells-unsupported at the whole answer, not an error at type"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "type=\"math\""'
            - 'after the load: unexpected error cells-unsupported at "<answer type=\"math\"><textInput/>hello'
```

```yaml case
name: award content of another type is a warning
doenetML: <answer><textInput/><award><math>2</math></award></answer>
expect:
    shows: "[answer]"
    diagnostics:
        - { level: warning, marks: <math>2</math>, code: doenet-w0205 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<math>2</math>"'
```

```yaml case
name: a warning about a reference names it
doenetML: <textInput name="t"/><answer><mathInput/><award>$t</award></answer>
expect:
    shows: "[] [answer]"
    diagnostics:
        - level: warning
          marks: $t
          quotes: [$t]
          code: doenet-w0205
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "$t"'
```

```yaml case
name: with several inputs, award content is compared with nothing
doenetML: <answer><mathInput/><mathInput/><award>x</award></answer>
expect:
    shows: "[answer]"
    diagnostics:
        - { level: warning, marks: <award>x</award>, code: doenet-w0206 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "cells-unsupported at the whole answer, not a warning at the award"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<award>x</award>"'
            - 'after the load: unexpected error cells-unsupported at "<answer><mathInput/><mathInput/><award>'
```

```yaml case
name: with a forAnswer input, award content gets an input of its own
doenetML: <mathInput forAnswer="$a"/><answer name="a"><award>x</award></answer>
expect:
    shows: "[] [answer]"
    diagnostics:
        - { level: warning, marks: <award>x</award>, code: doenet-w0207 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<award>x</award>"'
```

### ANSWERS-1.4: `maxNumAttempts` and `disableAfterCorrect` stop submission

**Rule.** An answer with `maxNumAttempts` takes that many submissions; one with
`disableAfterCorrect` takes none after one with full credit. After that, a submission changes
nothing, and the credit stays the last one recorded (ANSWERS-1.1). A container's own
`maxNumAttempts` and `disableAfterCorrect` pass to every answer in it, at any level, unless the
answer writes its own (INHERITANCE-1.10); a section's `maxNumAttempts` also still limits its
section-wide check work.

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

**Exceptions.** `$a.maxNumAttempts` under a host's cap is the limit that applies, not the attribute
written: an exception to PROPERTIES-1.1 and ATTRIBUTES-1.2, which this principle covers. Where a
write lands: INTERACTION-1.2, ATTRIBUTES-1.2, ATTRIBUTES-2.4. The warnings for an ignored
`maxNumAttempts`: DIAGNOSTICS-2.2, DIAGNOSTICS-2.4.

**Related.** ANSWERS-1.1, INHERITANCE-1.10, PROPERTIES-1.1.

**Status.** Known violation: #3221 (JavaScript: `disableAfterCorrect` is an invalid attribute on
`<section>` and `<problem>`, and a section's `maxNumAttempts` limits only its own check work, not
the answers in it).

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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "disableAfterCorrect is cells-unsupported-attribute, and a later submission regrades"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - "after step 2 (submit): shows"
            - 'after step 2 (submit): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - "after step 4 (submit): shows"
            - 'after step 4 (submit): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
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
    cells:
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
    cells:
        ref: "#3221"
        reason: "disableAfterCorrect is cells-unsupported-attribute on <problem>, and the answer takes the next submission"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<problem disableAfterCorrect><answer'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<problem disableAfterCorrect><answer'
            - "after step 2 (submit): shows"
            - 'after step 2 (submit): unexpected error cells-unsupported-attribute at "<problem disableAfterCorrect><answer'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<problem disableAfterCorrect><answer'
            - "after step 4 (submit): shows"
            - 'after step 4 (submit): unexpected error cells-unsupported-attribute at "<problem disableAfterCorrect><answer'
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
  container, an info when a value decides `aggregateScores` or `sectionWideCheckWork`
  (DIAGNOSTICS-2.2), withdrawn when it comes to aggregate. An aggregating container with nothing
  to weigh gets no diagnostic.
- **A section's `creditAchieved` reports its credit whether or not it aggregates:** the weighted
  credit of what it holds. `weight` says whether it counts as one part of the score around it.
- **A `<cascade>` reveals its steps without changing how the document is scored.** A step
  aggregates only when its author says so (`aggregateScores`, `sectionWideCheckWork`, a
  `<problem>`); otherwise its answers count individually. A step completes when its answers'
  weighted progress does, a prose step when it is shown, and a `weight="0"` answer doesn't count
  toward completion.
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

**Why.** A cascade's prose steps, scored, gave an activity credit before any input; a section with
nothing to answer shouldn't change the score around it.

**Related.** ANSWERS-1.4, DIAGNOSTICS-2.2, DIAGNOSTICS-2.8, INHERITANCE-1.10.

**Status.** Known violations: #2811 (a section that doesn't aggregate reads `creditAchieved` `0`),
#2757 (`colorCorrectness="false"` doesn't turn off a section title's completion color).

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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an empty problem is a part: the document starts at 0.5"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a document with nothing to score has full credit
doenetML: <document name="d"><p>Read this. $d.creditAchieved</p></document>
expect: { shows: Read this. 1 }
```

```yaml case
name: weight reports the weight carried
doenetML: <section name="s"><p>hi</p></section><problem name="p"><p>text</p></problem><p>$s.weight $p.weight</p>
expect: { shows: hi text 0 0 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "weight reads 1 for a section that doesn't aggregate and a problem with nothing to weigh"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<section weight=\"2\"><answer><'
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
    cells:
        ref: "#3163"
        reason: "a section that doesn't aggregate reads creditAchieved 0"
        fails:
            - "after step 2 (submit): shows"
```

### ANSWERS-1.6: a value compares as written: a lone value never matches a set

**Rule.** A value compares as written, in any comparison of maths: an award, a `<when>`, `=` and
`≠`, and membership and containment. A lone value never matches a set: `{x}` is a set of one,
distinct from `x`. Round, square and angle brackets around one value are only grouping, so
`(x)`, `[x]` and `⟨x⟩` are `x`. Sets compare as sets: order and repeated elements don't matter,
except under `symbolicEquality`, where each element counts as often as it is written. A relation
that needs a set on one side (`∈`, `⊂`, `⊆`, …) and gets a lone value there is false, and its
negation true, so `x ∈ x` is false.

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

**Status.** Known violations: #2830 (membership and containment still read a lone value as a set
of one, and `∋`, `⊆`, `⊇` aren't evaluated), #2818 (under `symbolicEquality`,
`numSignErrorsMatched` makes `x = x` false).

**Cases.**

```yaml case
name: a lone value never matches a set; brackets only group
doenetML: <answer name="a"><mathInput name="mi" prefill="{x}"/><award>{x}</award></answer><answer name="b"><mathInput name="mj" prefill="{x}"/><award>x</award></answer><answer name="c"><mathInput name="mk" prefill="(x)"/><award>x</award></answer><answer name="d"><mathInput name="ml" prefill="x"/><award>{x}</award></answer><p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] [answer] [answer] 1 0 0 0" }
    - do: submit
      name: b
      expect: { shows: "[answer] [answer] [answer] [answer] 1 0 0 0" }
    - do: submit
      name: c
      expect: { shows: "[answer] [answer] [answer] [answer] 1 0 1 0" }
    - do: submit
      name: d
      expect: { shows: "[answer] [answer] [answer] [answer] 1 0 1 0" }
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

### ANSWERS-1.7: an answer's `<label>` labels its one written input

**Rule.** A `<label>` written in an answer labels the one input written in it, when that input has
no label of its own. With several inputs, or an input with a label of its own, it labels none: a
warning at load at the `<label>`. A copied or extended answer's own `<label>` labels its input.

**Examples.**
| Written | Result |
|---|---|
| `<answer><label>Speed</label><mathInput/><mathInput/><award><when>true</when></award></answer>` | a warning at `<label>Speed</label>` (today `w0209`) |
| `<answer><label>Speed</label><mathInput><label>v</label></mathInput><award><when>true</when></award></answer>` | a warning at `<label>Speed</label>` (today `w0209`) |

**Related.** ANSWERS-1.3, DIAGNOSTICS-2.1.

**Status.** Known violations: #2580 (an input written inside a `<group>` in the answer, or with
`copy`, doesn't take the label, with no warning), #2754 (a copy's own hidden `<label>` falls
through to the source's).

**Cases.**

```yaml case
name: with several inputs, the answer's label labels none
doenetML: <answer><label>Speed</label><mathInput/><mathInput/><award><when>true</when></award></answer>
expect:
    shows: "[answer]"
    diagnostics:
        - { level: warning, marks: <label>Speed</label>, code: doenet-w0209 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<label>Speed</label>"'
```

```yaml case
name: an input with a label of its own isn't labeled by the answer
doenetML: <answer><label>Speed</label><mathInput><label>v</label></mathInput><award><when>true</when></award></answer>
expect:
    shows: "[answer]"
    diagnostics:
        - { level: warning, marks: <label>Speed</label>, code: doenet-w0209 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<label>Speed</label>"'
```

### ANSWERS-1.8: a list answer compares in order, unless told otherwise

**Rule.** An award whose content is a list, by what is written (a `<list>`, a collection, a
reference to one, whatever its count), compares with a list input: the answer adds a `<mathInput
list>`, and the reader's list is one response. Lists, and systems of equations, are compared in
order by default; `unorderedCompare` (or `unordered`) compares them as multisets, and
`matchPartial` gives per-entry credit, also for another count. A plain input written beside a list
award is a warning at load.

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a"><mathInput name="mi" list/><award><list>1 2</list></award></answer><answer name="b" unorderedCompare><mathInput name="mj" list/><award><list>1 2</list></award></answer><p>$a.creditAchieved $b.creditAchieved</p>` | type `2, 1` in `mi`, submit `a`: `0 0`. Type `2, 1` in `mj`, submit `b`: `0 1`. Type `1, 2` in `mi`, submit `a`: `1 1` |

**Related.** ANSWERS-1.3, ANSWERS-1.6, LISTS-1.6.

**Status.** Holds.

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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a <list> in an <award> is cells-unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><mathInput'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"b\" unorderedCompare><'
            - 'after step 1 (typeMath): Error: "mi" does not resolve: notFound'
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

**Status.** Holds.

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
expectedFailures:
    cells:
        ref: "#3009"
        reason: "credit is derived, not recorded: 1 before any submission"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#3009"
        reason: "credit is derived, not recorded: 1 for the matchBlanks answer before it is submitted"
        fails:
            - "after the load: shows"
            - "after step 1 (submit): shows"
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

### ANSWERS-2.1: with no inputs, its responses are the references inside its awards

**Rule.** An answer with no input of its own records, as its responses, the references in its
awards. `<considerAsResponses>` and `referencesAreResponses` select them explicitly; with
`referencesAreResponses`, only those named are responses. `referencesAreResponses` holds on an
award made by `copy`, on one reached through an `extend` of what holds it, and through a path
(`$g.gp.x`) and the math of a `<select>`, from load and after an update.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="mi"/><answer name="a"><award><when>$mi = x</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>` | shows `[] ＿ 0`. Type `x` in `mi`, submit `a`: `[x] x 1` |
| `<mathInput name="mi"/><mathInput name="m2"/><answer name="a"><award referencesAreResponses="$mi"><when>$mi = x and $m2 = y</when></award></answer><p>$a.submittedResponse $a.creditAchieved</p>` | type `x` in `mi` and `y` in `m2`, submit `a`: `[x] [y] x 1` |

**Related.** ANSWERS-1.2, ANSWERS-1.3.

**Status.** Holds.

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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "every reference in the award is a response, so the singular is e0102"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0102 at "$a.submittedResponse"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error doenet-e0102 at "$a.submittedResponse"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error doenet-e0102 at "$a.submittedResponse"'
            - "after step 3 (submit): shows"
            - 'after step 3 (submit): unexpected error doenet-e0102 at "$a.submittedResponse"'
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

**Status.** Holds.

**Cases.**

```yaml case
name: an award can't be extended
doenetML: <answer><mathInput name="mi"/><award name="aw"><when>$mi = x</when></award></answer><answer><mathInput/><award extend="$aw"/></answer>
expect:
    shows: "[answer] ⟦e0078⟧ [answer]"
    diagnostics:
        - { level: error, marks: <award extend="$aw"/>, code: doenet-e0078 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "cells-unsupported at the answer holding it, not e0078 at the award"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<award extend=\"$aw\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<answer><mathInput/><award'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no error: the extended choice is made"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<choice extend=\"$c\"/>"'
```

---

## Tier 3

- **The check-work button has one label,** `submitLabel`, whose default depends on
  `showCorrectness`; `submitLabelNoCorrectness` is retired.
- **Counting a set's elements** (a math holding a set has `numDimensions` 1, whatever its
  elements) waits until authors need it.
- **A `"submitted"` event's `timestamp`** is ISO 8601 UTC, and the event `version` is `0.2.0`.
