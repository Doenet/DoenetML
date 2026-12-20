# `<answer>`

What an `<answer>` does, with the `<award>` and `<considerAsResponses>` written in it: what its
content becomes and its type, how a response is compared, what its responses are and what a
submission records, how credit is computed, and when submission stops and how correctness is shown.
This is a tag spec ([README](README.md)): each statement has an id from what it says,
`answer.content-award`, and under it the cases that check it, run on the JavaScript core and the
cells core. `<feedback>` has its own spec, and `<choice>` is stated with `<choiceInput>`, in
[choiceInput.md](choiceInput.md).

What answers share with each other is stated by the ANSWERS principles, and checked there; a
statement here names the principle:

- an award's content is compared with the input written in the answer, so that input's type is the
  answer's type; with none, the awards' typed content or a reference's type decides it, and so the
  input the answer adds; `type` is written only when nothing else decides, and the diagnostics when
  they disagree (ANSWERS-1.3);
- an award whose content is a list compares with a list input the answer adds, in order unless
  told otherwise (ANSWERS-1.8);
- credit records the last submission (ANSWERS-1.1); an answer's responses are its inputs, reached
  by name (ANSWERS-1.2), and with no input, the references in its awards (ANSWERS-2.1);
- `maxNumAttempts` and `disableAfterCorrect` stop submission (ANSWERS-1.4); a part with nothing to
  weigh carries no weight (ANSWERS-1.5); a lone value never matches a set (ANSWERS-1.6); an
  answer's `<label>` labels its one written input (ANSWERS-1.7); nothing entered earns no credit
  (ANSWERS-1.9); an award or a choice can only be copied (ANSWERS-2.2).

The statements are in five groups, one for each part of the work that writes them (#3664): A, what
an answer's content becomes and its type; B, comparing a response; C, responses and submission; D,
credit and choices; E, attempts, correctness display, check work and the answer's label.

A result reads as the principle cases do: `shows` is what the document shows, where an answer shows
as `[answer]`, whatever its input shows, and a reference check is a reference's exact `value`. Credit
is read as `$a.creditAchieved`, after a `submit` step. A step that types into, or sets, an input and
names the answer (`name: a`) acts on the answer's own input, the one it adds or the one written in
it (the principles' README, "Steps").

## A. What an answer's content becomes, and its type

### answer.content-award: content written in an answer is the shortcut for one award holding it

**Statement.** Content written directly in an `<answer>`, beside its inputs and awards, is the
shortcut for one `<award>` holding it, compared with the answer's input as the award's content
(answer.award-content): plain text, references, components that hold a value (`<math>`, `<m>`,
`<me>`, `<text>`, `<boolean>`, a `<derivative>`, a list), and these side by side. The shortcut
takes one run of content, up to the next `<award>`, input or `<considerAsResponses>`; what is
written after that run is not compared, and doesn't decide the type (ANSWERS-1.3). Spaces alone,
before or after the run, are no content, so an answer written over several lines, its input on
one, reads the content on the next. The answer's `<label>`, `<shortDescription>` and
`<description>` are its own wherever they are written, never content. With no input written in it
or naming it, the answer adds one (answer.added-input). A `<when>` written directly in the answer
is the condition of the award the shortcut makes, not content (answer.when-condition).

```yaml case
name: plain text, a reference, a math, an m and an me are each the award's content
doenetML: |
    <setup><math name="xy">x+y</math><m name="mxy">x+y</m><me name="mexy">x+y</me></setup>
    <answer name="a">x+y</answer>
    <answer name="b">$xy</answer>
    <answer name="c"><math>x+y</math></answer>
    <answer name="d"><m>x+y</m></answer>
    <answer name="e">$mxy</answer>
    <answer name="f"><me>x+y</me></answer>
    <answer name="g">$mexy</answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: x+y, expect: {} }
    - { do: typeMath, name: b, value: y+x, expect: {} }
    - { do: typeMath, name: c, value: x+y, expect: {} }
    - { do: typeMath, name: d, value: x+y, expect: {} }
    - { do: typeMath, name: e, value: x+y, expect: {} }
    - { do: typeMath, name: f, value: x, expect: {} }
    - do: typeMath
      name: g
      value: x+y
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0"
          references:
              - { ref: $g.currentResponse, value: x+y }
              - { ref: $g.numSubmissions, value: 0 }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - do: submit
      name: g
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 1 0 1"
          references:
              - { ref: $g.submittedResponse, value: x+y }
              - { ref: $g.numSubmissions, value: 1 }
expectedFailures:
    cells:
        ref: "#3666"
        reason: "an <m> or <me> in an answer, or a bare reference to an <m>, is refused"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"d\"><m>x+y</m></answer>'
            - 'unexpected error cells-no-default-prop at "<answer name=\"e\">$mxy</answer>'
            - 'unexpected error cells-unsupported at "<answer name=\"f\"><me>x+y</me></answer>'
            - 'unexpected error cells-no-default-prop at "<answer name=\"g\">$mexy</answer>'
            - 'after step 4 (typeMath): Error: the cells bridge has no renderer action _error.'
```

```yaml case
name: maths, references and text side by side are one math
doenetML: |
    <setup><math name="x">x</math><math name="y">y</math></setup>
    <answer name="a"><math>$x+$y</math></answer>
    <answer name="b"><math>x</math>+<math>y</math></answer>
    <answer name="c"><math>x</math>+$y</answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0" }
steps:
    - { do: typeMath, name: a, value: x+y, expect: {} }
    - { do: typeMath, name: b, value: x+y, expect: {} }
    - { do: typeMath, name: c, value: x, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - do: submit
      name: c
      expect: { shows: "[answer] [answer] [answer] 1 1 0" }
```

```yaml case
name: a component that computes a math is content
doenetML: <function name="f">x^2</function><answer name="a"><derivative>$f</derivative></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: a, value: 2x/2, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: a, value: 2x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

```yaml case
name: spaces before an input written on its own line are no content
doenetML: |
    <p><answer name="ans">
    <mathInput name="mi"><label>x</label></mathInput>
    x
    </answer></p>
    <p>$ans.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1" } }
```

```yaml case
name: a label and a description are the answer's own, not content
doenetML: |
    <p><answer name="a">
        <label>Hi</label>
        x
        <description><p>Hello!</p></description>
    </answer></p>
    <p name="p">$a.label $a.creditAchieved</p>
expect: { shows: "[answer] Hi 0" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] Hi 1" } }
```

```yaml case
name: a reference to a point in its own label is its coordinates, read as the point moves
doenetML: <graph><point name="P">(2,3)<label><answer name="a">$P</answer></label></point></graph><p>$a.creditAchieved</p>
expect: { shows: "[graph: point] 0" }
steps:
    - { do: typeMath, name: a, value: "(2,3)", expect: {} }
    - { do: submit, name: a, expect: { shows: "[graph: point] 1" } }
    - { do: drag, name: P, to: [5, -1], expect: {} }
    - { do: submit, name: a, expect: { shows: "[graph: point] 0" } }
```

### answer.award-content: an award's content is one value of the answer's type

**Statement.** An `<award>` with no `<when>` holds content, and the award credits a response equal
to it: the response is compared with the content as one value of the answer's type (ANSWERS-1.3).
The content is read as a component of that type with the same children would be: plain text,
references and typed components side by side are joined as written, a math's
(`$x+<math>y</math>` is `x+y`), a text's (`$h there` is `hello there`, the space kept) or a
boolean's (`not <boolean>false</boolean>` is `true`). A reference that resolves only as the
document is built (to a component written after the answer) is read once it resolves. An answer
may have several awards; each is compared on its own, with its `credit` (part D), and a shortcut
award and a written one are the same.

```yaml case
name: an award's text and references are one math
doenetML: |
    <setup><math name="x">x</math><math name="xy">x+y</math></setup>
    <answer name="a"><award>x+y</award></answer>
    <answer name="b"><award>$xy</award></answer>
    <answer name="c"><award>$x+y</award></answer>
    <answer name="d"><award>$x+<math>y</math></award></answer>
    <answer name="e"><award><math>x+y</math></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] 0 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: x+y, expect: {} }
    - { do: typeMath, name: b, value: x+y, expect: {} }
    - { do: typeMath, name: c, value: x+y, expect: {} }
    - { do: typeMath, name: d, value: x+y, expect: {} }
    - { do: typeMath, name: e, value: x, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - do: submit
      name: e
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] 1 1 1 1 0" }
expectedFailures:
    cells:
        ref: "#3666"
        reason: "an award with both a <math> and text is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"d\"><award>$x+<math>y</'
            - 'after step 4 (typeMath): Error: the cells bridge has no renderer action _error.'
```

```yaml case
name: texts and references side by side are one text, their spaces kept
doenetML: |
    <setup><text name="h">hello</text><text name="t">there</text><text name="ht">hello there</text></setup>
    <answer name="a"><text>hello</text> there</answer>
    <answer name="b" type="text">$h $t</answer>
    <answer name="c">$h <text>there</text></answer>
    <answer name="d" type="text"><award>$h there</award></answer>
    <answer name="e"><award>$h <text>there</text></award></answer>
    <answer name="f"><award><text>hello</text> there</award></answer>
    <answer name="g"><text extend="$ht"/></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0" }
steps:
    - { do: typeText, name: a, value: hello there, expect: {} }
    - { do: typeText, name: b, value: hello there, expect: {} }
    - { do: typeText, name: c, value: hello there, expect: {} }
    - { do: typeText, name: d, value: hello there, expect: {} }
    - { do: typeText, name: e, value: hello there, expect: {} }
    - { do: typeText, name: f, value: hello there, expect: {} }
    - { do: typeText, name: g, value: hello there, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - do: submit
      name: g
      expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 1 1 1" }
    - { do: typeText, name: d, value: hellothere, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 0 1 1 1" } }
expectedFailures:
    cells:
        ref: "#3666"
        reason: "an award with both a <text> and text is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"e\"><award>$h <text>'
            - 'unexpected error cells-unsupported at "<answer name=\"f\"><award><text>hello</'
            - 'after step 5 (typeText): Error: the cells bridge has no renderer action _error.'
```

```yaml case
name: a boolean's content, with a reference and a boolean beside text
doenetML: |
    <setup><boolean name="b">false</boolean></setup>
    <answer name="a" type="boolean">true</answer>
    <answer name="c" type="boolean">not false</answer>
    <answer name="d"><boolean>true</boolean></answer>
    <answer name="e" type="boolean">not $b</answer>
    <answer name="f">not <boolean>false</boolean></answer>
    <answer name="g" type="boolean"><award>not $b</award></answer>
    <answer name="h" type="boolean"><award>not false</award></answer>
    <answer name="i" type="boolean"><award><boolean>true</boolean></award></answer>
    <answer name="j"><award>not <boolean>false</boolean></award></answer>
    <answer name="k"><award><boolean>true</boolean></award></answer>
    <p>$a.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved $h.creditAchieved $i.creditAchieved $j.creditAchieved $k.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0 0 0 0" }
steps:
    - { do: setBoolean, name: a, value: true, expect: {} }
    - { do: setBoolean, name: c, value: true, expect: {} }
    - { do: setBoolean, name: d, value: false, expect: {} }
    - { do: setBoolean, name: e, value: true, expect: {} }
    - { do: setBoolean, name: f, value: true, expect: {} }
    - { do: setBoolean, name: g, value: true, expect: {} }
    - { do: setBoolean, name: h, value: true, expect: {} }
    - { do: setBoolean, name: i, value: true, expect: {} }
    - { do: setBoolean, name: j, value: true, expect: {} }
    - { do: setBoolean, name: k, value: true, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - { do: submit, name: g, expect: {} }
    - { do: submit, name: h, expect: {} }
    - { do: submit, name: i, expect: {} }
    - { do: submit, name: j, expect: {} }
    - do: submit
      name: k
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 0 1 1 1 1 1 1 1"
          references:
              - { ref: $d.submittedResponse, value: false }
              - { ref: $k.submittedResponse, value: true }
expectedFailures:
    cells:
        ref: "#3666"
        reason: "an award with both a <boolean> and other content is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"j\"><award>not <boolean>'
            - 'after step 9 (setBoolean): Error: the cells bridge has no renderer action _error.'
```

```yaml case
name: references that resolve as the document is built are read once they resolve
doenetML: |
    <answer name="a"><award><math>x+y-3+$n</math></award></answer>
    <answer name="t"><award><text>$m</text></award></answer>
    <answer name="s"><award><math>$right</math></award><award credit="0.5"><math>x-3+$n</math></award></answer>
    <setup>
        <math name="right">x+y-3+$n</math>
        <number extend="$n3" name="n2" />
        <math extend="$num1" name="n" />
        <math name="num1">$n2+$num2</math>
        <math name="num2">$n3+$num3</math>
        <number extend="$num3" name="n3" />
        <number name="num3">1</number>
        <text extend="$text1" name="m"/><text name="text1">$h $text2</text>
        <text name="text2">$n4</text><text extend="$text4" name="n4"/><text name="text4">there</text>
        <text extend="$text3" name="h"/><text name="text3">hello</text>
    </setup>
    <p>$a.creditAchieved $t.creditAchieved $s.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0" }
steps:
    - { do: typeMath, name: a, value: x+y, expect: {} }
    - { do: typeText, name: t, value: hello there, expect: {} }
    - { do: typeMath, name: s, value: x, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: t, expect: {} }
    - do: submit
      name: s
      expect: { shows: "[answer] [answer] [answer] 1 1 0.5" }
expectedFailures:
    cells:
        ref: "#3665"
        reason: "a <text> award in an answer with no input is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"t\"><award><text>$m</'
            - 'after step 2 (typeText): Error: the cells bridge has no renderer action _error.'
```

```yaml case
name: several awards, each with its credit
doenetML: |
    <answer name="a"><award><math>x+y</math></award><award credit="0.5"><math>x</math></award></answer>
    <answer name="b" type="text"><award>hello there</award><award credit="0.5">bye</award></answer>
    <answer name="c"><award><text>hello there</text></award><award credit="0.5"><text>bye</text></award></answer>
    <answer name="d" type="text"><award><text>hello there</text></award><award credit="0.5"><text>bye</text></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: typeText, name: b, value: bye, expect: {} }
    - { do: typeText, name: c, value: hello there, expect: {} }
    - { do: typeText, name: d, value: hello there, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - do: submit
      name: d
      expect: { shows: "[answer] [answer] [answer] [answer] 0.5 0.5 1 1" }
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: typeText, name: d, value: y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0 0.5 1 0" } }
expectedFailures:
    cells:
        ref: "#3665"
        reason: "a <text> award in an answer with no input is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"c\"><award><text>hello'
            - 'after step 3 (typeText): Error: the cells bridge has no renderer action _error.'
```

### answer.text-response: a text answer compares the response trimmed, its runs of spaces one space

**Statement.** In a text answer, the response is compared with the award's text as a text's value
is read (VALUES-2.10): spaces at its ends are dropped and each run of spaces is one space, so
` hello there ` and `hello  there` both match `hello there`, the award's own spaces read the same
way. Spaces aren't added or taken away inside it: `hellothere` doesn't match `hello there`. What the
reader typed is kept in the input and the response as typed (#3624). An answer written
`expanded`, whose text input spans the width available, compares the same way.

```yaml case
name: spaces at the ends, and runs of spaces, in the response or the award, don't change a text response's credit; a space taken out does
doenetML: |
    <answer name="a" type="text">hello there</answer>
    <answer name="b"><award><text>  hello there </text></award></answer>
    <answer name="c" type="text"><award>  hello there </award></answer>
    <answer name="d" type="text"><award>hello   there</award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeText, name: a, value: " hello there ", expect: {} }
    - { do: typeText, name: b, value: "hello  there", expect: {} }
    - { do: typeText, name: c, value: hello there, expect: {} }
    - { do: typeText, name: d, value: hello there, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - do: submit
      name: d
      expect:
          shows: "[answer] [answer] [answer] [answer] 1 1 1 1"
          references:
              - { ref: $a.submittedResponse, value: " hello there " }
    - { do: typeText, name: a, value: hellothere, expect: {} }
    - { do: typeText, name: b, value: hellothere, expect: {} }
    - { do: typeText, name: c, value: hellothere, expect: {} }
    - { do: typeText, name: d, value: hellothere, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" } }
expectedFailures:
    cells:
        ref: "#3665"
        reason: "a <text> award in an answer with no input is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"b\"><award><text>  hello'
            - 'after step 2 (typeText): Error: the cells bridge has no renderer action _error.'
```

```yaml case
name: an expanded text answer compares the same
doenetML: <answer name="d" type="text" expanded>hello there</answer><p>$d.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeText, name: d, value: "hello  there", expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] 1" } }
    - { do: typeText, name: d, value: hellothere, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] 0" } }
expectedFailures:
    cells:
        ref: "#2991"
        reason: "expanded is not read on an <answer>: an error beside it, which the answer otherwise ignores"
        fails:
            - 'after the load: shows'
            - 'after step 2 (submit): shows'
            - 'after step 4 (submit): shows'
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"d\" type=\"text\" expanded>'
```

### answer.text-list: an award holding a list of texts compares with a list of texts typed

**Statement.** An award whose content is a list of texts, by what is written (a `<list
type="text">`, or a reference to one), compares with a list of texts the reader types, as a list of
maths compares with a `<mathInput list>` (ANSWERS-1.8): the answer adds a `<textInput list>`
(#3586), whose entry is split at commas outside matching brackets, each entry trimmed and never
split at spaces (#3585), and the list is compared entry by entry, in order unless told otherwise,
with per-entry credit under `matchPartial`. Each entry is compared as a text response is
(answer.text-response). Two texts compared in a `<when>` as lists of texts are compared the same
way, each text one entry, a comma in it kept.

```yaml case
name: a list of texts as the answer's content or an award's compares entry by entry
doenetML: |
    <answer name="a" matchPartial><list type="text">hello there</list></answer>
    <answer name="b"><award matchPartial><list type="text">  hello there </list></award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeText, name: a, value: " hello  , there ", expect: {} }
    - { do: typeText, name: b, value: "hello,then", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1 0.5" } }
    - { do: typeText, name: a, value: hello there, expect: {} }
    - { do: typeText, name: b, value: there, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 0.5" } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a list of texts in an answer or an award is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\" matchPartial><list'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"b\"><award matchPartial><'
            - 'after step 1 (typeText): Error: the cells bridge has no renderer action _error.'
```

```yaml case
name: texts compared in a when as lists of texts, with partial credit per entry
doenetML: |
    <textInput name="ti1"/><textInput name="ti2"/>
    <answer name="a"><award matchPartial><when><list type="text" isResponse>$ti1 $ti2</list> = <list type="text">hello there</list></when></award></answer>
    <answer name="b"><award matchPartial><when><list type="text">$ti1 $ti2</list> = <list type="text">hello there</list></when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[] [] [answer] [answer] 0 0" }
steps:
    - { do: typeText, name: ti1, value: hello, expect: {} }
    - { do: typeText, name: ti2, value: then, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[hello] [then] [answer] [answer] 0.5 0.5" } }
    - { do: typeText, name: ti2, value: " there ", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[hello] [there] [answer] [answer] 1 1" } }
    - { do: typeText, name: ti1, value: "hello,there", expect: {} }
    - { do: typeText, name: ti2, value: "", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[hello,there] [] [answer] [answer] 0 0" } }
    - { do: typeText, name: ti1, value: there, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[there] [] [answer] [answer] 0.5 0.5" } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> inside a <when> is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><award matchPartial><'
            - 'unexpected error cells-unsupported at "<answer name=\"b\"><award matchPartial><'
            - 'after step 3 (submit): Error: the cells bridge has no renderer action _error.'
```

### answer.added-input: an answer with no input adds one of its type

**Statement.** An answer with no input written in it, and none naming it with `forAnswer`, adds
one input, with no name, which the reader types into: a `<mathInput>` for a math answer, a
`<textInput>` for a text answer, a `<booleanInput>` for a boolean answer, a `<mathInput list>`
for an award holding a list (ANSWERS-1.8), and a `<choiceInput>` for `<choice>` children
(answer.choices). Which, is the answer's type (ANSWERS-1.3), decided at load. An answer nothing
types (plain text alone, with no `type`) is a math answer. The answer's `<label>` labels the input
it adds (ANSWERS-1.7).

```yaml case
name: plain text with nothing to decide its type is a math
doenetML: <answer name="a">x+1</answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: a, value: 1+x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

```yaml case
name: the input added is reached by the answer, and what is typed in it is the response, as typed
doenetML: <answer name="a" type="text">hello there</answer><text extend="$a.submittedResponses" name="sr"/>
expect:
    references:
        - { ref: $a.creditAchieved, value: 0 }
steps:
    - { do: typeText, name: a, value: " hello there ", expect: {} }
    - do: submit
      name: a
      expect:
          references:
              - { ref: $a.creditAchieved, value: 1 }
              - { ref: $sr, value: " hello there " }
```

### answer.choices: `<choice>` children make the answer a choice input

**Statement.** `<choice>` children written in an answer, with no input written in it, are the
choices of a `<choiceInput>` the answer adds (answer.added-input), and each choice's `credit` is
the credit of choosing it (part D). The answer's `<label>` labels that input, and `$a.label` is the
label, as with any input the answer adds (ANSWERS-1.7); a `<shortDescription>` describes it.
`selectMultiple`, `inline`, `shuffleOrder` and `preserveLastChoice` written on the answer are that
input's (choiceInput.select-multiple, choiceInput.inline, choiceInput.shuffle). What
`<choice>` and `<choiceInput>` do on their own is the `<choiceInput>` spec's
([choiceInput.md](choiceInput.md)).

```yaml case
name: the label of an answer with choices is the answer's label
doenetML: |
    <answer name="a">
        <label>Which animal is a canine?</label>
        <choice credit="0.5">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
    </answer>
    <p>$a.label $a.creditAchieved</p>
expect: { shows: "[answer] Which animal is a canine? 0" }
```

```yaml case
name: the choices of an answer are chosen in the choice input it adds, and a submission gives the credit of the choice chosen
doenetML: |
    <answer name="a">
        <label>Which animal is a canine?</label>
        <choice credit="0.5">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - do: choose
      name: a
      text: dog
      expect: { shows: "[answer] 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1" }
    - do: choose
      name: a
      text: monkey
      expect: {}
    - do: submit
      name: a
      expect: { shows: "[answer] 0" }
    - do: choose
      name: a
      text: cat
      expect: {}
    - do: submit
      name: a
      expect: { shows: "[answer] 0.5" }
```

```yaml case
name: selectMultiple written on an answer with choices lets the reader choose several
doenetML: |
    <answer name="a" selectMultiple>
        <choice credit="1">2</choice>
        <choice credit="1">3</choice>
        <choice>4</choice>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - do: choose
      name: a
      text: ["2", "3"]
      expect: { shows: "[answer] 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 1" }
```

### answer.when-condition: a `<when>` written in an answer, or in an award alone, is the award's condition

**Statement.** A `<when>` written directly in an answer, or as an award's only content, is that
award's condition, not content compared with an input: the award credits while the condition is
true, whatever the inputs (ANSWERS-1.9 for an answer with nothing entered). So is a `<when>` that
a composite written there holds and shows (a `<group>`, a `<conditionalContent>`), and a
reference to such a composite. A `<when>` with other content beside it is content, read as the
answer's type, and a composite that shows no `<when>` is content too. A reference to a `<when>`
itself is its value, a boolean, which is content.

The cases are under ANSWERS-1.3, whose diagnostics they check, and name this statement too.

## B. Comparing a response

The statements of part B (#3664) go here.

## C. Responses and submission

The statements of part C (#3664) go here.

## D. Credit and choices

The statements of part D (#3664) go here.

## E. Attempts, correctness display, check work and the label

The statements of part E (#3664): how many submissions an answer takes, and what a host's flags
change of that; how an answer shows its correctness, and how a container's settings pass to it; a
container's check work, which submits every answer in it; and the answer's label and check-work
button. A host's flag is written as the case's `flags`, and a `submit` step that names a container
clicks the container's check-work button (the principles' README, "Cases" and "Steps").

What each of these presents to a reader, the color of an input or of a check-work button, and the
`"submitted"` event a host receives, is not a property, and no case reads it yet.

### answer.max-attempts: `maxNumAttempts` counts the submissions an answer takes

**Statement.** An answer with `maxNumAttempts` takes that many submissions (ANSWERS-1.4).
`$a.numAttemptsLeft` counts down from `$a.maxNumAttempts` with each one, and never goes below 0,
even when the limit is lowered below the submissions already made. After the last one the answer
is disabled (`$a.disabled`), with its input (INHERITANCE-1.10), and a submission changes nothing:
not the credit, not the count. With no `maxNumAttempts`, both are infinite. A write to
`$a.maxNumAttempts` goes to the attribute, or to the `<number>` it references; with no attribute,
to a stored value rounded to an integer, kept when the document is saved and loaded again
(ANSWERS-1.4).

```yaml case
name: the attempts count down, and the last one disables the answer
doenetML: |
    <answer name="a" maxNumAttempts="2">x</answer>
    <p>You have $a.maxNumAttempts attempts; $a.numAttemptsLeft left. $a.creditAchieved $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] You have 2 attempts; 2 left. 0 0 false" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[answer] You have 2 attempts; 1 left. 1 1 false" }
    - { do: typeMath, name: a, value: y, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[answer] You have 2 attempts; 0 left. 0 2 true" }
    - { do: typeMath, name: a, value: x, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[answer] You have 2 attempts; 0 left. 0 2 true" }
    - do: reload
      expect: { shows: "[answer] You have 2 attempts; 0 left. 0 2 true" }
```

```yaml case
name: a limit lowered below the submissions made leaves none, not fewer
doenetML: |
    <mathInput name="limit" prefill="3"/>
    <answer name="a" maxNumAttempts="$limit">x</answer>
    <p>$a.numAttemptsLeft $a.numSubmissions</p>
expect: { shows: "[3] [answer] 3 0" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 2 1" } }
    - { do: typeMath, name: a, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 1 2" } }
    - do: typeMath
      name: limit
      value: "1"
      expect: { shows: "[1] [answer] 0 2" }
```

```yaml case
name: with no maxNumAttempts, the limit and the attempts left are infinite
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft</p>
expect: { shows: "[answer] ∞ ∞" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] ∞ ∞" } }
```

```yaml case
name: a write to maxNumAttempts goes to the number the attribute references
doenetML: |
    <number name="n">3</number>
    <answer name="a" maxNumAttempts="$n">x</answer>
    <updateValue name="uv" target="$a.maxNumAttempts" newValue="1"/>
    <p>$a.maxNumAttempts $a.numAttemptsLeft</p>
expect: { shows: "3 [answer] 3 3" }
steps:
    - { do: click, name: uv, expect: { shows: "1 [answer] 1 1" } }
```

```yaml case
name: with no attribute, a write is stored, rounded, and kept after a reload
doenetML: |
    <answer name="a">x</answer>
    <answer name="b" maxNumAttempts="5">x</answer>
    <updateValue name="uv" target="$a.maxNumAttempts" newValue="2.5" type="number"/>
    <updateValue name="uvb" target="$b.maxNumAttempts" newValue="2.5" type="number"/>
    <p>$a.maxNumAttempts $a.numAttemptsLeft | $b.maxNumAttempts $b.numAttemptsLeft</p>
expect: { shows: "[answer] [answer] ∞ ∞ | 5 5" }
steps:
    - { do: click, name: uv, expect: { shows: "[answer] [answer] 3 3 | 5 5" } }
    - { do: click, name: uvb, expect: { shows: "[answer] [answer] 3 3 | 3 3" } }
    - { do: reload, expect: { shows: "[answer] [answer] 3 3 | 3 3" } }
expectedFailures:
    cells:
        ref: "#3678"
        reason: "a write with no attribute changes nothing, with w0223, and one through the attribute isn't rounded"
        fails:
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$a.maxNumAttempts\" newValue=\"2.5\" type=\"number\"/>"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$a.maxNumAttempts\" newValue=\"2.5\" type=\"number\"/>"'
            - "after step 3 (reload): shows"
```

### answer.host-attempts: the host's `maxNumAttempts` flag only lowers the limit

**Statement.** A host's `maxNumAttempts` flag caps every answer: an answer takes the smaller of
its own `maxNumAttempts` and the flag, so the flag never raises a limit, and caps an answer with
none (ANSWERS-1.4). `$a.maxNumAttempts` is the limit that applies, and `$a.numAttemptsLeft` counts
down from it. A flag that is no number (`null`, positive infinity, an empty or unreadable text) sets no
cap; a number written as text is a number; a fraction rounds down; a flag of 0, or below, allows no
submission. A `maxNumAttempts` that can't be read is an error at it, and the answer is made as if
it weren't written (ATTRIBUTES-1.1), so the flag caps it. A write can't raise the limit above the
flag, and the cap holds after the document is saved and loaded again. The flag raises no
diagnostic. A container's check work under the flag is `answer.check-work`'s.

```yaml case
name: the flag caps an answer with no limit of its own, after a reload too
flags: { maxNumAttempts: 2 }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] 2 2 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 2 1 1 false" } }
    - { do: reload, expect: { shows: "[answer] 2 1 1 false" } }
    - { do: typeMath, name: a, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 2 0 2 true" } }
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 2 0 2 true" } }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter drops the host's maxNumAttempts flag"
        fails:
            - "after the load: shows"
            - "after step 2 (submit): shows"
            - "after step 3 (reload): shows"
            - "after step 5 (submit): shows"
            - "after step 7 (submit): shows"
```

```yaml case
name: the smaller of the author's limit and the flag applies
flags: { maxNumAttempts: 2 }
doenetML: |
    <answer name="a" maxNumAttempts="1">x</answer>
    <answer name="b" maxNumAttempts="3">x</answer>
    <p>You have $b.maxNumAttempts attempts; $b.numAttemptsLeft left. $a.maxNumAttempts $a.numSubmissions</p>
expect: { shows: "[answer] [answer] You have 2 attempts; 2 left. 1 0" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] You have 2 attempts; 2 left. 1 1" }
    - { do: typeMath, name: a, value: x, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] You have 2 attempts; 2 left. 1 1" }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter drops the host's maxNumAttempts flag"
        fails:
            - "after the load: shows"
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```

```yaml case
name: a flag larger than the author's limit doesn't raise it
flags: { maxNumAttempts: 5 }
doenetML: <answer name="a" maxNumAttempts="3">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft</p>
expect: { shows: "[answer] 3 3" }
```

```yaml case
name: a null flag sets no cap
flags: { maxNumAttempts: null }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft</p>
expect: { shows: "[answer] ∞ ∞" }
```

```yaml case
name: an infinite flag sets no cap
flags: { maxNumAttempts: .inf }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft</p>
expect: { shows: "[answer] ∞ ∞" }
```

```yaml case
name: an empty flag sets no cap
flags: { maxNumAttempts: "" }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft</p>
expect: { shows: "[answer] ∞ ∞" }
```

```yaml case
name: a flag that is a word sets no cap
flags: { maxNumAttempts: abc }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft</p>
expect: { shows: "[answer] ∞ ∞" }
```

```yaml case
name: a number written as text is a cap
flags: { maxNumAttempts: "1" }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] 1 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1 1 true" } }
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1 1 true" } }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter drops the host's maxNumAttempts flag"
        fails:
            - "after the load: shows"
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```

```yaml case
name: a fraction rounds down
flags: { maxNumAttempts: 1.7 }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft</p>
expect: { shows: "[answer] 1 1" }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter drops the host's maxNumAttempts flag"
        fails:
            - "after the load: shows"
```

```yaml case
name: a flag of 0 allows no submission
flags: { maxNumAttempts: 0 }
doenetML: |
    <answer name="a">x</answer><mathInput name="free"/>
    <p>$a.maxNumAttempts $a.numAttemptsLeft $a.creditAchieved $a.numSubmissions $a.disabled $free</p>
expect: { shows: "[answer] [] 0 0 0 0 true ＿" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [] 0 0 0 0 true ＿" } }
    - { do: typeMath, name: free, value: y, expect: { shows: "[answer] [y] 0 0 0 0 true y" } }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter drops the host's maxNumAttempts flag"
        fails:
            - "after the load: shows"
            - "after step 2 (submit): shows"
            - "after step 3 (typeMath): shows"
```

```yaml case
name: a flag below 0 allows no submission
flags: { maxNumAttempts: -.inf }
doenetML: |
    <answer name="a">x</answer><mathInput name="free"/>
    <p>$a.maxNumAttempts $a.numSubmissions $a.disabled $free</p>
expect: { shows: "[answer] [] 0 0 true ＿" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [] 0 0 true ＿" } }
    - { do: typeMath, name: free, value: y, expect: { shows: "[answer] [y] 0 0 true y" } }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter drops the host's maxNumAttempts flag"
        fails:
            - "after the load: shows"
            - "after step 2 (submit): shows"
            - "after step 3 (typeMath): shows"
```

```yaml case
name: a maxNumAttempts that can't be read is as if not written, and the flag caps the answer
flags: { maxNumAttempts: 2 }
doenetML: <answer name="a" maxNumAttempts="x">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft</p>
expect:
    shows: "[answer] ⟦⟧ 2 2"
    diagnostics:
        - { level: error, marks: maxNumAttempts="x" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an unreadable maxNumAttempts is read as no limit, with no error and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "maxNumAttempts=\"x\""'
    cells:
        ref: "#3075, #3675"
        reason: "the unreadable value boxes the whole answer, and the adapter drops the flag"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "maxNumAttempts=\"x\""'
            - 'after the load: unexpected error cells-bad-attribute-value at "<answer name=\"a\" maxNumAttempts=\"x\">'
```

```yaml case
name: a write can't raise the limit above the flag, and can lower it
flags: { maxNumAttempts: 2 }
doenetML: |
    <number name="n">3</number>
    <answer name="a" maxNumAttempts="1">x</answer>
    <answer name="b" maxNumAttempts="$n">x</answer>
    <answer name="c">x</answer>
    <updateValue name="uv" target="$a.maxNumAttempts" newValue="5"/>
    <updateValue name="uvb" target="$b.maxNumAttempts" newValue="1"/>
    <updateValue name="uvc" target="$c.maxNumAttempts" newValue="1"/>
    <p>$a.maxNumAttempts $a.numAttemptsLeft | $b.maxNumAttempts $b.numAttemptsLeft $n | $c.maxNumAttempts $c.numAttemptsLeft</p>
expect: { shows: "3 [answer] [answer] [answer] 1 1 | 2 2 3 | 2 2" }
steps:
    - { do: click, name: uv, expect: { shows: "3 [answer] [answer] [answer] 2 2 | 2 2 3 | 2 2" } }
    - { do: click, name: uvb, expect: { shows: "1 [answer] [answer] [answer] 2 2 | 1 1 1 | 2 2" } }
    - { do: click, name: uvc, expect: { shows: "1 [answer] [answer] [answer] 2 2 | 1 1 1 | 1 1" } }
expectedFailures:
    cells:
        ref: "#3675, #3678"
        reason: "the adapter drops the host's maxNumAttempts flag, and a write with no attribute changes nothing"
        fails:
            - "after the load: shows"
            - "after step 1 (click): shows"
            - "after step 2 (click): shows"
            - "after step 3 (click): shows"
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uvc\" target=\"$c.maxNumAttempts\" newValue=\"1\"/>"'
```

### answer.disable-after-correct: `disableAfterCorrect` stops submission after full credit

**Statement.** An answer with `disableAfterCorrect` takes no submission after one with full credit
(ANSWERS-1.4): it is disabled, with its input (INHERITANCE-1.10), and its credit stays 1. A
submission with less credit doesn't disable it.

```yaml case
name: the answer is disabled after full credit, and not before
doenetML: <answer name="a" disableAfterCorrect>x</answer><p>$a.creditAchieved $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] 0 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0 1 false" } }
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1 2 true" } }
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1 2 true" } }
expectedFailures:
    cells:
        ref: "#2991"
        reason: "disableAfterCorrect is cells-unsupported-attribute, and a later submission regrades"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - "after step 2 (submit): shows"
            - 'after step 2 (submit): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - "after step 4 (submit): shows"
            - 'after step 4 (submit): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - 'after step 5 (typeMath): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
            - "after step 6 (submit): shows"
            - 'after step 6 (submit): unexpected error cells-unsupported-attribute at "<answer name=\"a\" disableAfterCorrect>'
```

### answer.hand-graded: a hand-graded answer records what is submitted, for a person to grade

**Statement.** An answer with `handGraded` is graded later, by a person: its awards credit nothing,
so its credit stays 0 whatever is submitted, but each submission is counted and recorded
(`$a.numSubmissions`, `$a.submittedResponse`). With nothing to compare, it adds a math input, or
the input its `type` or its content names (answer.added-input). It doesn't show correctness unless
told to: `$a.showCorrectness` is `false` by default, and `true` where `showCorrectness="true"` is
written on it; its check-work button says what one that doesn't show correctness says
(answer.submit-label). Its progress doesn't wait for the grade: it is complete once a response that
isn't blank is submitted, so a `<cascade>` moves on past it (ANSWERS-1.5). Submitting an input left
untouched doesn't complete it, but for a boolean input, where an unchecked box is itself a
response.

```yaml case
name: a hand-graded answer records what is submitted and earns nothing
doenetML: |
    <answer handGraded name="a"/>
    <answer handGraded name="b">x</answer>
    <answer handGraded name="c" type="text"/>
    <p>$a.creditAchieved $a.numSubmissions $a.submittedResponse | $b.creditAchieved $b.numSubmissions | $c.creditAchieved $c.numSubmissions</p>
expect: { shows: "[answer] [answer] [answer] 0 0 ＿ | 0 0 | 0 0" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] [answer] 0 1 x | 0 0 | 0 0" }
    - { do: typeMath, name: b, value: x, expect: {} }
    - do: submit
      name: b
      expect: { shows: "[answer] [answer] [answer] 0 1 x | 0 1 | 0 0" }
    - { do: typeText, name: c, value: hello, expect: {} }
    - do: submit
      name: c
      expect:
          shows: "[answer] [answer] [answer] 0 1 x | 0 1 | 0 1"
          references:
              - { ref: $c.submittedResponse, value: hello }
```

```yaml case
name: a hand-graded answer is complete once a response that isn't blank is submitted
doenetML: |
    <cascade><p><answer handGraded type="text" name="a"/></p><p>Next.</p></cascade>
    <cascade><p><answer handGraded type="boolean" name="b"/></p><p>Then.</p></cascade>
expect: { shows: "[answer] [answer]" }
steps:
    - { do: submit, name: a, expect: { shows: "[answer] [answer]" } }
    - { do: typeText, name: a, value: hi, expect: { shows: "[answer] [answer]" } }
    - { do: submit, name: a, expect: { shows: "[answer] Next. [answer]" } }
    - { do: submit, name: b, expect: { shows: "[answer] Next. [answer] Then." } }
expectedFailures:
    cells:
        ref: "#3716"
        reason: "a hand-graded boolean answer with no content is cells-unsupported, and the answer is boxed"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer handGraded type=\"boolean\" name=\"b\"/>"'
            - "after step 1 (submit): shows"
            - 'after step 1 (submit): unexpected error cells-unsupported at "<answer handGraded type=\"boolean\" name=\"b\"/>"'
            - "after step 2 (typeText): shows"
            - 'after step 2 (typeText): unexpected error cells-unsupported at "<answer handGraded type=\"boolean\" name=\"b\"/>"'
            - "after step 3 (submit): shows"
            - 'after step 3 (submit): unexpected error cells-unsupported at "<answer handGraded type=\"boolean\" name=\"b\"/>"'
            - "after step 4 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: with several inputs, or responses it names, a hand-graded answer earns nothing
doenetML: |
    <mathInput name="mi1"/><mathInput name="mi2"/>
    <answer handGraded name="a"><mathInput name="mj"/><textInput name="tj"/></answer>
    <answer handGraded name="b"><considerAsResponses>$mi1$mi2</considerAsResponses></answer>
    <p>$a.creditAchieved $a.numSubmissions | $b.creditAchieved $b.numSubmissions $b.submittedResponses</p>
expect: { shows: "[] [] [answer] [answer] 0 0 | 0 0" }
steps:
    - { do: typeMath, name: mj, value: x, expect: {} }
    - { do: typeText, name: tj, value: hello, expect: {} }
    - { do: submit, name: a, expect: { shows: "[] [] [answer] [answer] 0 1 | 0 0" } }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: a, expect: {} }
    - do: submit
      name: b
      expect: { shows: "[x] [a] [answer] [answer] 0 1 | 0 1 x, a" }
expectedFailures:
    cells:
        ref: "#3667"
        reason: "a text input beside a math input, and a considerAsResponses with no award, are cells-unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer handGraded name=\"a\">'
            - 'after the load: unexpected error cells-unsupported at "<answer handGraded name=\"b\">'
            - 'after the load: unexpected error doenet-e0102 at "$b.submittedResponses"'
            - 'after step 1 (typeMath): Error: "mj" does not resolve: notFound'
```

```yaml case
name: a hand-graded answer doesn't show correctness unless told to
doenetML: |
    <answer handGraded name="a">x</answer>
    <answer handGraded name="b" showCorrectness="true">x</answer>
    <answer handGraded name="c" showCorrectness="false">x</answer>
expect:
    shows: "[answer] [answer] [answer]"
    references:
        - { ref: $a.showCorrectness, value: false }
        - { ref: $b.showCorrectness, value: true }
        - { ref: $c.showCorrectness, value: false }
        - { ref: $a.submitLabel, value: Submit Response }
expectedFailures:
    cells:
        ref: "#3677, #2991"
        reason: "an answer has no showCorrectness or submitLabel property"
        fails:
            - "after the load: $a.showCorrectness is"
            - "after the load: $b.showCorrectness is"
            - "after the load: $c.showCorrectness is"
            - "after the load: $a.submitLabel is"
```

### answer.show-correctness: whether an answer shows its correctness passes down from its containers

**Statement.** `showCorrectness` says whether an answer shows a reader if a submission was
correct. Written on a container (a `<section>`, a `<p>`, an `<li>`, the `<document>`, …), it applies
to every answer inside it, at any level, unless an answer, or a container nearer to it, writes its
own (INHERITANCE-1.5); with none written, it is `true`. `$a.showCorrectness` is the value that
applies, and so is a container's. A host's `showCorrectness` flag set to `false` hides correctness
everywhere in the document: an author's `showCorrectness="true"` can't undo it, as the host's
`maxNumAttempts` only lowers a limit (answer.host-attempts).

```yaml case
name: a section's and a paragraph's showCorrectness pass to the answers in them
doenetML: |
    <section name="s1" showCorrectness="false">
        <p><answer name="a1">x</answer><answer name="a2" showCorrectness="true">x</answer></p>
        <p name="p2" showCorrectness="true"><answer name="a3">x</answer><answer name="a4" showCorrectness="false">x</answer></p>
    </section>
    <section name="s2">
        <p><answer name="a5">x</answer></p>
        <p showCorrectness="false"><answer name="a6">x</answer><answer name="a7" showCorrectness="true">x</answer></p>
    </section>
expect:
    shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer]"
    references:
        - { ref: $a1.showCorrectness, value: false }
        - { ref: $a2.showCorrectness, value: true }
        - { ref: $a3.showCorrectness, value: true }
        - { ref: $a4.showCorrectness, value: false }
        - { ref: $a5.showCorrectness, value: true }
        - { ref: $a6.showCorrectness, value: false }
        - { ref: $a7.showCorrectness, value: true }
        - { ref: $s1.showCorrectness, value: false }
        - { ref: $p2.showCorrectness, value: true }
        - { ref: $s2.showCorrectness, value: true }
expectedFailures:
    cells:
        ref: "#3677, #2994"
        reason: "an answer and a container have no showCorrectness property"
        fails:
            - "after the load: $a1.showCorrectness is"
            - "after the load: $a2.showCorrectness is"
            - "after the load: $a3.showCorrectness is"
            - "after the load: $a4.showCorrectness is"
            - "after the load: $a5.showCorrectness is"
            - "after the load: $a6.showCorrectness is"
            - "after the load: $a7.showCorrectness is"
            - "after the load: $s1.showCorrectness is"
            - "after the load: $p2.showCorrectness is"
            - "after the load: $s2.showCorrectness is"
```

```yaml case
name: the document's showCorrectness passes through a section and a list item
doenetML: |
    <document name="d" showCorrectness="false">
        <section name="s1" showCorrectness="true">
            <ol><li><answer name="a1">x</answer></li><li showCorrectness="false"><answer name="a2">x</answer><answer name="a3" showCorrectness="true">x</answer></li></ol>
        </section>
        <section name="s2">
            <ol><li><answer name="a4">x</answer></li><li showCorrectness="true"><answer name="a5">x</answer></li></ol>
        </section>
    </document>
expect:
    shows: "[answer] [answer] [answer] [answer] [answer]"
    references:
        - { ref: $a1.showCorrectness, value: true }
        - { ref: $a2.showCorrectness, value: false }
        - { ref: $a3.showCorrectness, value: true }
        - { ref: $a4.showCorrectness, value: false }
        - { ref: $a5.showCorrectness, value: true }
        - { ref: $s1.showCorrectness, value: true }
        - { ref: $s2.showCorrectness, value: false }
        - { ref: $d.showCorrectness, value: false }
expectedFailures:
    cells:
        ref: "#3677, #2994"
        reason: "an answer and a container have no showCorrectness property"
        fails:
            - "after the load: $a1.showCorrectness is"
            - "after the load: $a2.showCorrectness is"
            - "after the load: $a3.showCorrectness is"
            - "after the load: $a4.showCorrectness is"
            - "after the load: $a5.showCorrectness is"
            - "after the load: $s1.showCorrectness is"
            - "after the load: $s2.showCorrectness is"
            - "after the load: $d.showCorrectness is"
```

```yaml case
name: the host's flag hides correctness, whatever the author writes
flags: { showCorrectness: false }
doenetML: |
    <section name="s1" showCorrectness="true"><answer name="a1">x</answer><answer name="a2" showCorrectness="true">x</answer></section>
    <section name="s2"><answer name="a3">x</answer><answer name="a4" showCorrectness="false">x</answer></section>
expect:
    shows: "[answer] [answer] [answer] [answer]"
    references:
        - { ref: $a1.showCorrectness, value: false }
        - { ref: $a2.showCorrectness, value: false }
        - { ref: $a3.showCorrectness, value: false }
        - { ref: $a4.showCorrectness, value: false }
        - { ref: $s1.showCorrectness, value: false }
        - { ref: $s2.showCorrectness, value: false }
expectedFailures:
    js:
        ref: "#3676"
        reason: "an author's showCorrectness=\"true\" undoes the host's false flag"
        fails:
            - "after the load: $a1.showCorrectness is"
            - "after the load: $a2.showCorrectness is"
            - "after the load: $s1.showCorrectness is"
    cells:
        ref: "#3677"
        reason: "an answer and a section have no showCorrectness property"
        fails:
            - "after the load: $a1.showCorrectness is"
            - "after the load: $a2.showCorrectness is"
            - "after the load: $a3.showCorrectness is"
            - "after the load: $a4.showCorrectness is"
            - "after the load: $s1.showCorrectness is"
            - "after the load: $s2.showCorrectness is"
```

### answer.color-correctness: whether an answer colors its inputs passes down, and is off when correctness isn't shown

**Statement.** `colorCorrectness` says whether an answer colors its inputs by the credit of the
last submission. Written on a container, it applies to every answer inside it, unless the answer, or
a container nearer to it, writes its own (INHERITANCE-1.5); with none written, it is `true`. Where
correctness isn't shown (answer.show-correctness), it is `false`, whatever is written.
`$a.colorCorrectness` and `$a.showCorrectness` are the values that apply; the core's own records
of what was written aren't properties, so a reference to one names nothing, an error
(DIAGNOSTICS-2.1).

```yaml case
name: a div's and a span's colorCorrectness pass to the answers in them
doenetML: |
    <answer name="a1">x</answer>
    <div name="div" colorCorrectness="false">
        <answer name="a2">x</answer><answer name="a3" colorCorrectness="true">x</answer>
        <span name="span" colorCorrectness="true"><answer name="a4">x</answer><answer name="a5" colorCorrectness="false">x</answer></span>
    </div>
expect:
    shows: "[answer] [answer] [answer] [answer] [answer]"
    references:
        - { ref: $a1.colorCorrectness, value: true }
        - { ref: $a2.colorCorrectness, value: false }
        - { ref: $a3.colorCorrectness, value: true }
        - { ref: $a4.colorCorrectness, value: true }
        - { ref: $a5.colorCorrectness, value: false }
        - { ref: $div.colorCorrectness, value: false }
        - { ref: $span.colorCorrectness, value: true }
expectedFailures:
    cells:
        ref: "#3677, #2994"
        reason: "an answer and a container have no colorCorrectness property"
        fails:
            - "after the load: $a1.colorCorrectness is"
            - "after the load: $a2.colorCorrectness is"
            - "after the load: $a3.colorCorrectness is"
            - "after the load: $a4.colorCorrectness is"
            - "after the load: $a5.colorCorrectness is"
            - "after the load: $div.colorCorrectness is"
            - "after the load: $span.colorCorrectness is"
```

```yaml case
name: the document's colorCorrectness passes to the answers in it
doenetML: |
    <document name="d" colorCorrectness="false">
        <answer name="a1">x</answer><answer name="a2" colorCorrectness="true">x</answer>
        <section name="s" colorCorrectness="true"><answer name="a3">x</answer><answer name="a4" colorCorrectness="false">x</answer></section>
    </document>
expect:
    shows: "[answer] [answer] [answer] [answer]"
    references:
        - { ref: $a1.colorCorrectness, value: false }
        - { ref: $a2.colorCorrectness, value: true }
        - { ref: $a3.colorCorrectness, value: true }
        - { ref: $a4.colorCorrectness, value: false }
        - { ref: $s.colorCorrectness, value: true }
        - { ref: $d.colorCorrectness, value: false }
expectedFailures:
    cells:
        ref: "#3677, #2994"
        reason: "an answer and a container have no colorCorrectness property"
        fails:
            - "after the load: $a1.colorCorrectness is"
            - "after the load: $a2.colorCorrectness is"
            - "after the load: $a3.colorCorrectness is"
            - "after the load: $a4.colorCorrectness is"
            - "after the load: $s.colorCorrectness is"
            - "after the load: $d.colorCorrectness is"
```

```yaml case
name: where correctness isn't shown, no answer colors its inputs
doenetML: |
    <answer name="a1" showCorrectness="false">x</answer>
    <answer name="a2" showCorrectness="false" colorCorrectness="true">x</answer>
    <section name="s" showCorrectness="false"><answer name="a3">x</answer><answer name="a4" colorCorrectness="true">x</answer></section>
expect:
    shows: "[answer] [answer] [answer] [answer]"
    references:
        - { ref: $a1.colorCorrectness, value: false }
        - { ref: $a2.colorCorrectness, value: false }
        - { ref: $a3.colorCorrectness, value: false }
        - { ref: $a4.colorCorrectness, value: false }
        - { ref: $s.colorCorrectness, value: false }
expectedFailures:
    cells:
        ref: "#3677, #2994"
        reason: "an answer and a container have no colorCorrectness property"
        fails:
            - "after the load: $a1.colorCorrectness is"
            - "after the load: $a2.colorCorrectness is"
            - "after the load: $a3.colorCorrectness is"
            - "after the load: $a4.colorCorrectness is"
            - "after the load: $s.colorCorrectness is"
```

```yaml case
name: the settings that apply are properties, and what was written isn't
doenetML: |
    <answer name="a" colorCorrectness="false" showCorrectness="false">x</answer>
    <p><text extend="$a.colorCorrectness"/> <text extend="$a.showCorrectness"/></p>
    <p><text extend="$a.colorCorrectnessPreliminary"/></p>
expect:
    shows: "[answer] false false ⟦⟧"
    diagnostics:
        - { level: error, marks: <text extend="$a.colorCorrectnessPreliminary"/> }
expectedFailures:
    cells:
        ref: "#3677"
        reason: "an answer has no colorCorrectness or showCorrectness property"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<text extend=\"$a.colorCorrectnessPreliminary\"/>"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.colorCorrectness"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.showCorrectness"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.colorCorrectnessPreliminary"'
```

### answer.submit-label: the check-work button says "Check Work", or "Submit Response" where correctness isn't shown

**Statement.** An answer's check-work button, and a container's, says `Check Work` where
correctness is shown, and `Submit Response` where it isn't (answer.show-correctness): a
hand-graded answer's, say. `submitLabel` gives it a label of its own, used either way, and
`$a.submitLabel` is the label it has. `submitLabelNoCorrectness` is an older spelling of
`submitLabel`: it means the same, with a warning at it that it is deprecated.

```yaml case
name: the button's label follows showCorrectness, and an authored one is used either way
doenetML: |
    <answer name="a1">x</answer>
    <answer name="a2" showCorrectness="false">x</answer>
    <answer name="a3" submitLabel="Go">x</answer>
    <answer name="a4" submitLabel="Go" showCorrectness="false">x</answer>
    <problem name="prob" sectionWideCheckWork showCorrectness="false"><answer>x</answer></problem>
    <p>$a1.submitLabel|$a2.submitLabel|$a3.submitLabel|$a4.submitLabel|$prob.submitLabel</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] Check Work|Submit Response|Go|Go|Submit Response" }
expectedFailures:
    cells:
        ref: "#2991, #2994"
        reason: "an answer and a problem have no submitLabel property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a1.submitLabel"'
            - 'after the load: unexpected error cells-unknown-prop at "$a2.submitLabel"'
            - 'after the load: unexpected error cells-unknown-prop at "$a3.submitLabel"'
            - 'after the load: unexpected error cells-unknown-prop at "$a4.submitLabel"'
            - 'after the load: unexpected error cells-unknown-prop at "$prob.submitLabel"'
```

```yaml case
name: a container's button says the same, and an authored label is used either way
doenetML: |
    <section name="s1" sectionWideCheckWork><answer>x</answer></section>
    <section name="s2" sectionWideCheckWork showCorrectness="false"><answer>x</answer></section>
    <section name="s3" sectionWideCheckWork submitLabel="Go" showCorrectness="false"><answer>x</answer></section>
    <p>$s1.submitLabel|$s2.submitLabel|$s3.submitLabel</p>
expect: { shows: "[answer] [answer] [answer] Check Work|Submit Response|Go" }
expectedFailures:
    cells:
        ref: "#2994"
        reason: "a section has no submitLabel property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$s1.submitLabel"'
            - 'after the load: unexpected error cells-unknown-prop at "$s2.submitLabel"'
            - 'after the load: unexpected error cells-unknown-prop at "$s3.submitLabel"'
```

```yaml case
name: submitLabelNoCorrectness is read as submitLabel, with a warning
doenetML: <answer name="a" submitLabelNoCorrectness="Guess" showCorrectness="false">x</answer><p>$a.submitLabel</p>
expect:
    shows: "[answer] Guess"
    diagnostics:
        - { level: warning, marks: submitLabelNoCorrectness="Guess", code: doenet-w0108 }
expectedFailures:
    cells:
        ref: "#2991"
        reason: "an answer has no submitLabel property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a.submitLabel"'
```

### answer.label: an answer's `<label>` labels the answer, and its one input

**Statement.** A `<label>` written in an answer is the answer's label, `$a.label`, as written, the
math in it as LaTeX in `\(…\)`; with `labelIsName`, and no `<label>`, the label is the answer's name
in words (INHERITANCE-1.9). The input an answer adds takes its label, which no case reads yet: that
input has no name to read it by. The one input written in an
answer, with no label of its own, takes its `<label>` too (ANSWERS-1.7), whatever its type; a
label from `labelIsName` is not a `<label>`, and labels no input. An input with a label of its own
keeps it, and with several inputs none takes the answer's: each is a warning at the `<label>`
(ANSWERS-1.7). An answer with no input needs no label.

```yaml case
name: the label is the answer's, as written, or its name with labelIsName
doenetML: |
    <answer name="a1"><label>Enter x:</label><award>x</award></answer>
    <answer name="a2"><label>Enter <m>y</m>:</label><award>y</award></answer>
    <answer name="enterZ" labelIsName>z</answer>
    <p>$a1.label</p>
expect:
    shows: "[answer] [answer] [answer] Enter x:"
    references:
        - { ref: $a1.label, value: "Enter x:" }
        - { ref: $a2.label, value: 'Enter \(y\):' }
        - { ref: $enterZ.label, value: enter z }
expectedFailures:
    cells:
        ref: "#3677, #2984"
        reason: "a label that holds math reads NaN, and a label from labelIsName is not a property"
        fails:
            - "after the load: $a2.label is"
            - "after the load: $enterZ.label is"
```

```yaml case
name: the one input written in the answer takes its label, not one from labelIsName
doenetML: |
    <answer name="a1"><mathInput name="mi1"/><label>Enter x:</label><award>x</award></answer>
    <answer name="a2"><mathInput name="mi2"/><label>Enter <m>y</m>:</label><award>y</award></answer>
    <answer name="enterZ" labelIsName><mathInput name="mi3"/>z</answer>
expect:
    shows: "[answer] [answer] [answer]"
    references:
        - { ref: $mi1.label, value: "Enter x:" }
        - { ref: $mi2.label, value: 'Enter \(y\):' }
        - { ref: $mi3.label, value: "" }
        - { ref: $enterZ.label, value: enter z }
expectedFailures:
    cells:
        ref: "#2984"
        reason: "an input's label, and a label from labelIsName, are not properties"
        fails:
            - "after the load: $mi1.label is"
            - "after the load: $mi2.label is"
            - "after the load: $mi3.label is"
            - "after the load: $enterZ.label is"
```

```yaml case
name: a written input of each type takes the answer's label
doenetML: |
    <answer name="a1"><label>first</label><mathInput name="in1"/><award>2</award></answer>
    <answer name="a2"><label>second</label><mathInput name="in2"/></answer>
    <answer name="a3"><label>third</label><textInput name="in3"/><award>hello</award></answer>
    <answer name="a4"><label>fourth</label><choiceInput name="in4"><choice credit="1">A</choice><choice>B</choice></choiceInput></answer>
expect:
    shows: "[answer] [answer] [answer] [answer]"
    references:
        - { ref: $in1.label, value: first }
        - { ref: $in2.label, value: second }
        - { ref: $in3.label, value: third }
        - { ref: $in4.label, value: fourth }
expectedFailures:
    cells:
        ref: "#2984"
        reason: "an input's label is not a property"
        fails:
            - "after the load: shows"
            - "after the load: $in1.label is"
            - "after the load: $in2.label is"
            - "after the load: $in3.label is"
            - "after the load: $in4.label is"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a2\">'
```

```yaml case
name: an input with a label of its own keeps it, and with several inputs none takes the answer's
doenetML: |
    <answer><label>the label</label><mathInput name="in"><label>own</label></mathInput><award>2</award></answer>
    <answer><label>Speed</label><mathInput name="in1"/><mathInput name="in2"/><award><when>$in1 = $in2</when></award></answer>
expect:
    shows: "[answer] [answer]"
    references:
        - { ref: $in.label, value: own }
        - { ref: $in1.label, value: "" }
        - { ref: $in2.label, value: "" }
    diagnostics:
        - { level: warning, marks: <label>the label</label>, code: doenet-w0209 }
        - { level: warning, marks: <label>Speed</label>, code: doenet-w0209 }
expectedFailures:
    cells:
        ref: "#2984"
        reason: "an input's label is not a property"
        fails:
            - "after the load: $in1.label is"
            - "after the load: $in2.label is"
```

```yaml case
name: an answer with no input needs no label
doenetML: |
    <answer name="a"><label>Hello!</label><award><when>true</when></award></answer>
    <answer><award><when>true</when></award></answer>
    <p>$a.label</p>
expect: { shows: "[answer] [answer] Hello!" }
```

### answer.focused: an answer is focused while one of its inputs is

**Statement.** `$a.focused` is `true` while one of the answer's inputs has the reader's focus: the
input it adds, one written in it, or one written elsewhere with `forAnswer` naming it; and `false`
otherwise, so always for an answer with no input. That an input's focus makes it `true` isn't
checked yet (a format feature, `a step that focuses an input`).

```yaml case
name: an answer with no input is never focused
doenetML: <answer name="a"><award><when>true</when></award></answer><p>$a.focused</p>
expect: { shows: "[answer] false" }
expectedFailures:
    cells:
        ref: "#3677"
        reason: "an answer has no focused property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a.focused"'
```

### answer.check-work: a container's check work submits every answer in it

**Statement.** A container with `sectionWideCheckWork` (a `<section>`, a `<problem>`, a `<p>`, an
`<li>`, an `<ol>` or a `<ul>`, a `<div>`, a `<span>`, the `<document>`) has one check-work button,
which submits every answer in it, at any level, and only those. `$s.numSubmissions` counts its
clicks, and the container scores as one part, weighted by what it holds (ANSWERS-1.5). An answer
in it can still be submitted on its own, by a `<callAction>`, say, and so can a container with check
work nested in it: such a submission uses none of the container's attempts.

The container's `maxNumAttempts` limits its button: `$s.numAttemptsLeft` counts down from it, the
answers in it report the same attempts left, and once none is left they are disabled
(INHERITANCE-1.10) and a click changes nothing. The container counts the attempts, so an answer's
own `maxNumAttempts` inside it is ignored, with a warning at it, and so is a nested check-work
container's, with a warning at it: the outer one counts (ANSWERS-1.4). A top-level container's
`maxNumAttempts` is no warning. A write to the container's `maxNumAttempts` goes where an answer's
does (answer.max-attempts). The host's `maxNumAttempts` flag caps the button as it caps an answer
(answer.host-attempts); a container without check work keeps its own limit, and each answer in it
is capped on its own. On the `<document>`, `documentWideCheckWork` is an older spelling of
`sectionWideCheckWork`: it means the same, with a warning at it that it is deprecated.

```yaml case
name: a paragraph's check work submits the answers in it, and only those
doenetML: |
    <document name="d">
        <p name="p1">1: <answer name="a1">1</answer>, 2: <answer name="a2">2</answer></p>
        <p name="p2" sectionWideCheckWork>3: <answer name="a3">3</answer>, 4: <answer name="a4">4</answer></p>
        <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved $p2.numSubmissions</p>
    </document>
expect:
    shows: "1: [answer], 2: [answer] 3: [answer], 4: [answer] 0 0 0 0 0"
    references:
        - { ref: $d.creditAchieved, value: 0 }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a2, value: "2", expect: {} }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: typeMath, name: a4, value: "4", expect: {} }
    - do: submit
      name: a1
      expect:
          shows: "1: [answer], 2: [answer] 3: [answer], 4: [answer] 1 0 0 0 0"
          references:
              - { ref: $d.creditAchieved, value: 0.3333333333333333 }
    - do: submit
      name: p2
      expect:
          shows: "1: [answer], 2: [answer] 3: [answer], 4: [answer] 1 0 1 1 1"
          references:
              - { ref: $d.creditAchieved, value: 0.6666666666666666 }
    - do: submit
      name: a2
      expect:
          shows: "1: [answer], 2: [answer] 3: [answer], 4: [answer] 1 1 1 1 1"
          references:
              - { ref: $d.creditAchieved, value: 1 }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate a container's check-work button"
        fails:
            - "after step 6 (submit): Error: the cells bridge has no renderer action p.submitAllAnswers"
```

```yaml case
name: a list item's check work submits the answers in it, and only those
doenetML: |
    <ol>
        <li>1: <answer name="a1">1</answer></li>
        <li name="li" sectionWideCheckWork>3: <answer name="a3">3</answer>, 4: <answer name="a4">4</answer></li>
    </ol>
    <p>$a1.creditAchieved $a3.creditAchieved $a4.creditAchieved $li.numSubmissions</p>
expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: typeMath, name: a4, value: "4", expect: {} }
    - do: submit
      name: li
      expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 1 1 1" }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate a container's check-work button"
        fails:
            - "after step 4 (submit): Error: the cells bridge has no renderer action li.submitAllAnswers"
```

```yaml case
name: an ordered list's check work submits the answers in it, and only those
doenetML: |
    <ol><li>1: <answer name="a1">1</answer></li></ol>
    <ol name="ol" sectionWideCheckWork><li>3: <answer name="a3">3</answer>, 4: <answer name="a4">4</answer></li></ol>
    <p>$a1.creditAchieved $a3.creditAchieved $a4.creditAchieved $ol.numSubmissions</p>
expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: typeMath, name: a4, value: "4", expect: {} }
    - do: submit
      name: ol
      expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 1 1 1" }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate a container's check-work button"
        fails:
            - "after step 4 (submit): Error: the cells bridge has no renderer action ol.submitAllAnswers"
```

```yaml case
name: an unordered list's check work submits the answers in it, and only those
doenetML: |
    <ul><li>1: <answer name="a1">1</answer></li></ul>
    <ul name="ul" sectionWideCheckWork><li>3: <answer name="a3">3</answer>, 4: <answer name="a4">4</answer></li></ul>
    <p>$a1.creditAchieved $a3.creditAchieved $a4.creditAchieved $ul.numSubmissions</p>
expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: typeMath, name: a4, value: "4", expect: {} }
    - do: submit
      name: ul
      expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 1 1 1" }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate a container's check-work button"
        fails:
            - "after step 4 (submit): Error: the cells bridge has no renderer action ul.submitAllAnswers"
```

```yaml case
name: a span's check work submits the answers in it, and only those
doenetML: |
    <p><span>1: <answer name="a1">1</answer></span> <span name="sp" sectionWideCheckWork>3: <answer name="a3">3</answer>, 4: <answer name="a4">4</answer></span></p>
    <p>$a1.creditAchieved $a3.creditAchieved $a4.creditAchieved $sp.numSubmissions</p>
expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: typeMath, name: a4, value: "4", expect: {} }
    - do: submit
      name: sp
      expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 1 1 1" }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate a container's check-work button"
        fails:
            - "after step 4 (submit): Error: the cells bridge has no renderer action span.submitAllAnswers"
```

```yaml case
name: a div's check work submits the answers in it, and only those
doenetML: |
    <div>1: <answer name="a1">1</answer></div>
    <div name="dv" sectionWideCheckWork>3: <answer name="a3">3</answer>, 4: <answer name="a4">4</answer></div>
    <p>$a1.creditAchieved $a3.creditAchieved $a4.creditAchieved $dv.numSubmissions</p>
expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: typeMath, name: a4, value: "4", expect: {} }
    - do: submit
      name: dv
      expect: { shows: "1: [answer] 3: [answer], 4: [answer] 0 1 1 1" }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate a container's check-work button"
        fails:
            - "after step 4 (submit): Error: the cells bridge has no renderer action div.submitAllAnswers"
```

```yaml case
name: a problem's check work submits the answers in it, and only those
doenetML: |
    <problem name="prob" sectionWideCheckWork>1: <answer name="a1">1</answer>, 2: <answer name="a2">2</answer></problem>
    <p>3: <answer name="a3">3</answer></p>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $prob.numSubmissions</p>
expect: { shows: "1: [answer], 2: [answer] 3: [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - do: submit
      name: prob
      expect: { shows: "1: [answer], 2: [answer] 3: [answer] 1 0 0 1" }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate a container's check-work button"
        fails:
            - "after step 3 (submit): Error: the cells bridge has no renderer action section.submitAllAnswers"
```

```yaml case
name: an answer in it submitted on its own uses none of the container's attempts
doenetML: |
    <section name="s" sectionWideCheckWork maxNumAttempts="1"><answer name="a">x</answer><answer name="b">y</answer></section>
    <callAction name="submitA" target="$a" actionName="submitAnswer"/>
    <p>$a.creditAchieved $a.numSubmissions $b.numSubmissions | $s.numSubmissions $s.numAttemptsLeft $a.numAttemptsLeft</p>
expect: { shows: "[answer] [answer] 0 0 0 | 0 1 1" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: click, name: submitA, expect: { shows: "[answer] [answer] 1 1 0 | 0 1 1" } }
```

```yaml case
name: a check work nested in it, submitted on its own, uses none of its attempts
doenetML: |
    <section name="outer" sectionWideCheckWork maxNumAttempts="2"><section name="inner" sectionWideCheckWork><answer name="a">x</answer></section></section>
    <callAction name="submitInner" target="$inner" actionName="submitAllAnswers"/>
    <p>$a.creditAchieved $inner.numSubmissions $outer.numSubmissions | $outer.numAttemptsLeft $inner.numAttemptsLeft $a.numAttemptsLeft</p>
expect: { shows: "[answer] 0 0 0 | 2 2 2" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - do: click
      name: submitInner
      expect: { shows: "[answer] 1 1 0 | 2 2 2" }
```

```yaml case
name: the container's maxNumAttempts limits its button, and disables its answers when none is left
doenetML: |
    <section name="s" sectionWideCheckWork maxNumAttempts="2"><answer name="a1">1</answer><answer name="a2">2</answer></section>
    <p>$s.numAttemptsLeft $a1.numAttemptsLeft $a2.numAttemptsLeft $s.numSubmissions $a1.creditAchieved $a1.disabled $a2.disabled</p>
expect: { shows: "[answer] [answer] 2 2 2 0 0 false false" }
steps:
    - { do: typeMath, name: a1, value: "3", expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 1 1 1 1 0 false false" } }
    - { do: typeMath, name: a1, value: "4", expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0 0 0 2 0 true true" } }
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0 0 0 2 0 true true" } }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate a container's check-work button"
        fails:
            - "after step 2 (submit): Error: the cells bridge has no renderer action section.submitAllAnswers"
```

```yaml case
name: an answer's own maxNumAttempts inside check work is ignored, with a warning at it
doenetML: |
    <section name="s" sectionWideCheckWork><section><answer name="a" maxNumAttempts="1">x</answer></section></section>
    <p>$a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect:
    shows: "[answer] ∞ 0 false"
    diagnostics:
        - { level: warning, marks: maxNumAttempts="1", code: doenet-w0070 }
steps:
    - do: typeMath
      name: a
      value: y
      expect:
          diagnostics:
              - { level: warning, marks: maxNumAttempts="1", code: doenet-w0070 }
    - do: submit
      name: s
      expect:
          diagnostics:
              - { level: warning, marks: maxNumAttempts="1", code: doenet-w0070 }
    - do: typeMath
      name: a
      value: z
      expect:
          diagnostics:
              - { level: warning, marks: maxNumAttempts="1", code: doenet-w0070 }
    - do: submit
      name: s
      expect:
          shows: "[answer] ∞ 2 false"
          diagnostics:
              - { level: warning, marks: maxNumAttempts="1", code: doenet-w0070 }
expectedFailures:
    cells:
        ref: "#3678, #3675"
        reason: "no warning at the ignored maxNumAttempts, and the adapter doesn't translate the container's button"
        fails:
            - 'after the load: no warning at "maxNumAttempts=\"1\""'
            - 'after step 1 (typeMath): no warning at "maxNumAttempts=\"1\""'
            - "after step 2 (submit): Error: the cells bridge has no renderer action section.submitAllAnswers"
```

```yaml case
name: a nested check work's maxNumAttempts is ignored, with a warning at it, and the outer one counts
doenetML: |
    <section name="outer" sectionWideCheckWork maxNumAttempts="2"><section name="inner" sectionWideCheckWork maxNumAttempts="5"><answer name="a">x</answer></section></section>
    <p>$outer.numAttemptsLeft $inner.numAttemptsLeft $a.numAttemptsLeft</p>
expect:
    shows: "[answer] 2 2 2"
    diagnostics:
        - { level: warning, marks: maxNumAttempts="5", code: doenet-w0081 }
steps:
    - do: typeMath
      name: a
      value: y
      expect:
          diagnostics:
              - { level: warning, marks: maxNumAttempts="5", code: doenet-w0081 }
    - do: submit
      name: outer
      expect:
          shows: "[answer] 1 1 1"
          diagnostics:
              - { level: warning, marks: maxNumAttempts="5", code: doenet-w0081 }
expectedFailures:
    cells:
        ref: "#3678, #3675"
        reason: "no warning at the ignored maxNumAttempts, and the adapter doesn't translate the container's button"
        fails:
            - 'after the load: no warning at "maxNumAttempts=\"5\""'
            - 'after step 1 (typeMath): no warning at "maxNumAttempts=\"5\""'
            - "after step 2 (submit): Error: the cells bridge has no renderer action section.submitAllAnswers"
```

```yaml case
name: a top-level container's maxNumAttempts is no warning
doenetML: <section name="s" sectionWideCheckWork maxNumAttempts="3"><answer>1</answer></section><p>$s.numAttemptsLeft</p>
expect: { shows: "[answer] 3" }
```

```yaml case
name: a write to a container's maxNumAttempts goes to its attribute, or is stored
doenetML: |
    <section name="withAttr" sectionWideCheckWork maxNumAttempts="3"><answer>1</answer></section>
    <section name="noAttr" sectionWideCheckWork><answer>1</answer></section>
    <updateValue name="uv1" target="$withAttr.maxNumAttempts" newValue="1"/>
    <updateValue name="uv2" target="$noAttr.maxNumAttempts" newValue="2.5" type="number"/>
    <p>$withAttr.maxNumAttempts $withAttr.numAttemptsLeft $noAttr.maxNumAttempts $noAttr.numAttemptsLeft</p>
expect: { shows: "[answer] [answer] 3 3 ∞ ∞" }
steps:
    - { do: click, name: uv1, expect: { shows: "[answer] [answer] 1 1 ∞ ∞" } }
    - { do: click, name: uv2, expect: { shows: "[answer] [answer] 1 1 3 3" } }
expectedFailures:
    cells:
        ref: "#3678"
        reason: "a write to maxNumAttempts with no attribute changes nothing, with w0223"
        fails:
            - "after step 2 (click): shows"
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv2\" target=\"$noAttr.maxNumAttempts\" newValue=\"2.5\" type=\"number\"/>"'
```

```yaml case
name: the host's flag caps a container's check work, and an answer outside one on its own
flags: { maxNumAttempts: 2 }
doenetML: |
    <section name="s" sectionWideCheckWork><answer name="a1">1</answer><answer name="a2">2</answer></section>
    <section name="capped" sectionWideCheckWork maxNumAttempts="1"><answer name="b">1</answer></section>
    <section name="plain"><answer name="c">1</answer></section>
    <p>$s.maxNumAttempts $s.numAttemptsLeft $a1.numAttemptsLeft | $capped.maxNumAttempts $b.numAttemptsLeft | $plain.maxNumAttempts $plain.numAttemptsLeft $c.numAttemptsLeft | $s.numSubmissions $a1.disabled $a2.disabled</p>
expect: { shows: "[answer] [answer] [answer] [answer] 2 2 2 | 1 1 | ∞ ∞ 2 | 0 false false" }
steps:
    - { do: typeMath, name: a1, value: "3", expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: typeMath, name: a1, value: "4", expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: typeMath, name: a1, value: "5", expect: {} }
    - do: submit
      name: s
      expect: { shows: "[answer] [answer] [answer] [answer] 2 0 0 | 1 1 | ∞ ∞ 2 | 2 true true" }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter drops the host's maxNumAttempts flag and doesn't translate a container's check-work button"
        fails:
            - "after the load: shows"
            - "after step 2 (submit): Error: the cells bridge has no renderer action section.submitAllAnswers"
```

```yaml case
name: documentWideCheckWork is read as sectionWideCheckWork, with a warning
doenetML: <document name="d" documentWideCheckWork><answer name="a1">1</answer><answer name="a2">2</answer><p>$d.sectionWideCheckWork $d.numSubmissions $a1.creditAchieved $a2.creditAchieved</p></document>
expect:
    shows: "[answer] [answer] true 0 0 0"
    diagnostics:
        - { level: warning, marks: documentWideCheckWork, code: doenet-w0108 }
steps:
    - do: typeMath
      name: a1
      value: "1"
      expect:
          diagnostics:
              - { level: warning, marks: documentWideCheckWork, code: doenet-w0108 }
    - do: submit
      name: d
      expect:
          shows: "[answer] [answer] true 1 1 0"
          diagnostics:
              - { level: warning, marks: documentWideCheckWork, code: doenet-w0108 }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate the document's check-work button"
        fails:
            - "after step 2 (submit): Error: the cells bridge has no renderer action document.submitAllAnswers"
```

### answer.weight: an answer's `weight` weighs its credit among the parts around it

**Statement.** An answer counts as one part of the score of the container around it that
aggregates, or of the document, weighted by its `weight`, 1 by default (ANSWERS-1.5): with weight
2 it counts twice as much as an answer of weight 1. An answer of weight 0 counts for nothing: a
container whose answers all weigh 0 has nothing to score, and full credit, whatever is submitted.

```yaml case
name: an answer of weight 2 counts twice as much
doenetML: |
    <document name="d">
        <answer name="a1" weight="2">2</answer>
        <answer name="a2">3</answer>
        <p>$a1.creditAchieved $a2.creditAchieved $d.creditAchieved</p>
    </document>
expect: { shows: "[answer] [answer] 0 0 0" }
steps:
    - { do: typeMath, name: a2, value: "3", expect: {} }
    - do: submit
      name: a2
      expect: { shows: "[answer] [answer] 0 1 0.333" }
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "[answer] [answer] 1 1 1" } }
```

```yaml case
name: an answer of weight 0 beside a weighted one counts for nothing
doenetML: |
    <p name="p" sectionWideCheckWork>1: <answer name="a1">1</answer>, 2: <answer name="a2" weight="0">2</answer></p>
    <p>$p.creditAchieved</p>
expect: { shows: "1: [answer], 2: [answer] 0" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a2, value: "999", expect: {} }
    - { do: submit, name: p, expect: { shows: "1: [answer], 2: [answer] 1" } }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate a container's check-work button"
        fails:
            - "after step 3 (submit): Error: the cells bridge has no renderer action p.submitAllAnswers"
```

```yaml case
name: a container whose answers all weigh 0 has full credit, whatever is submitted
doenetML: |
    <document name="d" sectionWideCheckWork>
        <problem name="prob">1: <answer name="a1" weight="0">1</answer>, 2: <answer name="a2" weight="0">2</answer></problem>
        <p>$prob.creditAchieved $d.creditAchieved</p>
    </document>
expect: { shows: "1: [answer], 2: [answer] 1 1" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a2, value: "999", expect: {} }
    - { do: submit, name: d, expect: { shows: "1: [answer], 2: [answer] 1 1" } }
expectedFailures:
    cells:
        ref: "#3675"
        reason: "the core API's adapter doesn't translate the document's check-work button"
        fails:
            - "after step 3 (submit): Error: the cells bridge has no renderer action document.submitAllAnswers"
```
