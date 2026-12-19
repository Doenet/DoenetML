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

The statements of part E (#3664) go here.
