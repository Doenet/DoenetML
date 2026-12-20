# `<answer>`

What an `<answer>` does, with the `<award>` and `<considerAsResponses>` written in it: what its
content becomes and its type, how a response is compared, what its responses are and what a
submission records, how credit is computed, and when submission stops and how correctness is shown.
This is a tag spec ([README](README.md)): each statement has an id from what it says,
`answer.content-award`, and under it the cases that check it, run on the JavaScript core and the
cells core. `<feedback>` has its own spec, and `<choice>` goes with a later `<choiceInput>` spec.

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
label, as with any input the answer adds (ANSWERS-1.7); a `<shortDescription>` describes it. What
`<choice>` and `<choiceInput>` do is their own spec's.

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

How an award compares a response with what it holds is how `=` compares two values in a
`<boolean>`, and the comparison settings mean what they mean there (`boolean.compare`,
`boolean.compare-text`, `boolean.lists`, `boolean.symbolic-equality`, `boolean.case-insensitive`,
`boolean.match-blanks`, `boolean.allowed-error`, `boolean.sign-errors`; sets, ANSWERS-1.6). What is
the answer's own: an award's condition, where the settings are written and how they pass down, the
partial credit `matchPartial` gives, how an answer reads the text it is written with, and a credit
computed from the responses.

### answer.compare: an award credits a response equal to its content, as `=` compares them

**Statement.** An award with content credits a response that equals the content as `=` in a
`<boolean>` compares them (`boolean.compare`): two maths are equal as expressions, whatever form
each is written in (`1+2x+x^2` matches `x^2+2x+1`), in any notation a math reads (`2pi` or `2π`,
`gamma` or `γ`), and an odd root of a negative number is the real root, however it is written
(`cbrt(-2)`, `(-2)^(1/3)`, `nthroot(-2,3)`, `\sqrt[3]{-2}` in LaTeX and `-1.2599…` are one
number). Texts compare as texts
(`boolean.compare-text`, answer.text-response), and lists entry by entry (`boolean.lists`,
ANSWERS-1.8). Content with an operator missing its operand (`x^`, with nothing after the `^`)
holds a blank (`math.display-blanks`), which equals nothing (VALUES-1.3), so no response matches it,
with `symbolicEquality` or without; only `matchBlanks` lets `x^` typed match it
(`boolean.match-blanks`). It is a warning at load, as for a `<math>` written so
(`boolean.written-blanks`).


```yaml case
name: a response equal as an expression, written in any notation, earns the award
doenetML: |
    <answer name="a">x+2pi+3gamma+4mu+5xi+6eta</answer>
    <answer name="b">x^2+2x+1</answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: a, value: "x+2π+3γ+4μ+5ξ+6η", expect: {} }
    - { do: typeMath, name: b, value: "1+2x+x^2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: a, value: "x+2π+3γ+4μ+5ξ+6", expect: {} }
    - { do: typeMath, name: b, value: "(x+1)^2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 1" } }
    - { do: typeMath, name: b, value: "x^2+2x", expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 0" } }
```

```yaml case
name: content with an operator missing its operand matches nothing but itself under matchBlanks, with a warning
doenetML: |
    <answer name="a">x^</answer>
    <answer name="b" symbolicEquality>x^</answer>
    <answer name="c">x^2</answer>
    <answer name="d" matchBlanks>x^</answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect:
    shows: "[answer] [answer] [answer] [answer] 0 0 0 0"
    diagnostics:
        - { level: warning, marks: <answer name="a">x^</answer> }
        - { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }
        - { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }
steps:
    - { do: typeMath, name: a, value: "x^", expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: typeMath, name: b, value: "x^", expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: typeMath, name: c, value: "x^2", expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: typeMath, name: d, value: "x^", expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: submit, name: c, expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - do: submit
      name: d
      expect:
          shows: "[answer] [answer] [answer] [answer] 0 0 1 1"
          diagnostics:
              - { level: warning, marks: <answer name="a">x^</answer> }
              - { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }
              - { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }
    - { do: typeMath, name: a, value: "x^2", expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: typeMath, name: b, value: "x^2", expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: typeMath, name: d, value: "x^2", expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - do: submit
      name: d
      expect:
          shows: "[answer] [answer] [answer] [answer] 0 0 1 0"
          diagnostics:
              - { level: warning, marks: <answer name="a">x^</answer> }
              - { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }
              - { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning at the missing operand"
        fails:
            - 'no warning at "<answer name=\"a\">x^</answer>'
            - 'no warning at "<answer name=\"b\" symbolicEquality>x^</answer>'
            - 'no warning at "<answer name=\"d\" matchBlanks>x^</answer>'
    cells:
        ref: "#3700"
        reason: "the answers are refused: cells-bad-math"
        fails:
            - "after the load: shows"
            - 'no warning at "<answer name=\"a\">x^</answer>'
            - 'no warning at "<answer name=\"b\" symbolicEquality>x^</answer>'
            - 'no warning at "<answer name=\"d\" matchBlanks>x^</answer>'
            - 'unexpected error cells-bad-math at "<answer name=\"a\">x^</answer>'
            - 'unexpected error cells-bad-math at "<answer name=\"b\" symbolicEquality>x^</'
            - 'unexpected error cells-bad-math at "<answer name=\"d\" matchBlanks>x^</'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateValue"
```

```yaml case
name: "an odd root of a negative number is the real root, however it is written"
doenetML: |
    <mathInput name="mi"/>
    <answer name="c"><award><when>$mi = cbrt(-2)</when></award></answer>
    <answer name="p"><award><when>$mi = (-2)^(1/3)</when></award></answer>
    <answer name="n"><award><when>$mi = nthroot(-2,3)</when></award></answer>
    <answer name="r"><award><when>$mi = <math format="latex">\sqrt[3]{-2}</math></when></award></answer>
    <answer name="e"><award><when>$mi = (-8)^(1/3)</when></award></answer>
    <p name="cr">$c.creditAchieved $p.creditAchieved $n.creditAchieved $r.creditAchieved $e.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: mi, value: (-2)^(1/3), expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 0" }] } }
    - { do: typeMath, name: mi, value: "-1.2599210498948732", expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 0" }] } }
    - { do: typeMath, name: mi, value: "-2^(1/3)", expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 0" }] } }
    - { do: typeMath, name: mi, value: "1.2599210498948732", expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] } }
    - { do: typeMath, name: mi, value: "-2", expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 1" }] } }
    - { do: typeMath, name: mi, value: (-2)^(1/3)*4^(1/3), expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 1" }] } }
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] } }
```

### answer.conditions: an award's `<when>` may be any condition on the responses

**Statement.** An award whose condition is a `<when>` credits while the condition holds
(ANSWERS-1.9), and the condition may be anything a `<boolean>` computes: an inequality, a chain of
them (`-1 <= $m <= 1`, `1 > $m >= -1`), `and`, `or` and `not` with brackets (`boolean.logic`),
membership in a set written or typed (`$m ∈ $s`, ANSWERS-1.6), a function compared with a function,
conditions on a point's coordinates, and conditions on values the document computes from the
responses, however many steps away (`<extractMath>`, `<conditionalContent>`). A point's coordinates
read in a condition are where the point is, after any attraction or constraint has placed it. Each
`<when>` and each award is compared on its own.


```yaml case
name: an inequality, with a side written as an expression
doenetML: |
    <answer name="a">
        <mathInput name="m" />
        <award><when>$m > 5</when></award>
        <award><when>$m < <math>2</math></when></award>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: m, value: "6", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: m, value: "5", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: m, value: "-3", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: m, value: "x", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: m, value: "5xy-5xy+9", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
expectedFailures:
    cells:
        ref: "#3698"
        reason: "5xy-5xy+9 > 5 is false"
        fails:
            - "after step 10 (submit): shows"
```

```yaml case
name: a chain of inequalities
doenetML: |
    <answer name="a"><mathInput name="m1" /><award><when>-1 <= $m1 <= 1</when></award></answer>
    <answer name="b"><mathInput name="m2" /><award><when>-1 < $m2 < 1</when></award></answer>
    <answer name="c"><mathInput name="m3" /><award><when>1 > $m3 >= -1</when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0" }
steps:
    - { do: typeMath, name: m1, value: "1", expect: {} }
    - { do: typeMath, name: m2, value: "1", expect: {} }
    - { do: typeMath, name: m3, value: "1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 1 0 0" } }
    - { do: typeMath, name: m1, value: "-1", expect: {} }
    - { do: typeMath, name: m2, value: "-1", expect: {} }
    - { do: typeMath, name: m3, value: "-1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 1 0 1" } }
    - { do: typeMath, name: m1, value: "x-x", expect: {} }
    - { do: typeMath, name: m2, value: "0.99", expect: {} }
    - { do: typeMath, name: m3, value: "0.5", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 1 1 1" } }
    - { do: typeMath, name: m1, value: "1.1", expect: {} }
    - { do: typeMath, name: m2, value: "-2", expect: {} }
    - { do: typeMath, name: m3, value: "x", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 0 0 0" } }
expectedFailures:
    cells:
        ref: "#3699"
        reason: "a chain of inequalities doesn't parse: the answers are refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-bad-math at "<answer name=\"a\"><mathInput name=\"m1\" />'
            - 'unexpected error cells-bad-math at "<answer name=\"b\"><mathInput name=\"m2\" />'
            - 'unexpected error cells-bad-math at "<answer name=\"c\"><mathInput name=\"m3\" />'
            - 'after step 1 (typeMath): Error: "m1" does not resolve: notFound'
```

```yaml case
name: and, or and not, with brackets
doenetML: |
    <mathInput name="mi1"/> <mathInput name="mi2"/> <mathInput name="mi3"/>
    <answer name="a"><award><when>
        ((<math extend="$mi1" isResponse /> = x and <math extend="$mi2" isResponse /> != $mi1)
        or ($mi1 = <math>y</math> and $mi2 != z and $mi2 != q))
        and <math extend="$mi3" isResponse /> > 5
    </when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[] [] [] [answer] 0" }
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: z, expect: {} }
    - { do: typeMath, name: mi3, value: "6", expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [z] [6] [answer] 1" } }
    - { do: typeMath, name: mi2, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [x] [6] [answer] 0" } }
    - { do: typeMath, name: mi2, value: z, expect: {} }
    - { do: typeMath, name: mi3, value: "5", expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [z] [5] [answer] 0" } }
    - { do: typeMath, name: mi1, value: y, expect: {} }
    - { do: typeMath, name: mi2, value: y^2, expect: {} }
    - { do: typeMath, name: mi3, value: "7", expect: {} }
    - { do: submit, name: a, expect: { shows: "[y] [y^2] [7] [answer] 1" } }
    - { do: typeMath, name: mi2, value: q, expect: {} }
    - { do: submit, name: a, expect: { shows: "[y] [q] [7] [answer] 0" } }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: typeMath, name: mi3, value: a, expect: {} }
    - { do: submit, name: a, expect: { shows: "[y] [y] [a] [answer] 0" } }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "isResponse on a <math> is refused, an error box beside the answer"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<math extend=\"$mi1\" isResponse />'
            - 'unexpected error cells-unsupported-attribute at "<math extend=\"$mi2\" isResponse />'
            - 'unexpected error cells-unsupported-attribute at "<math extend=\"$mi3\" isResponse />'
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
            - "after step 9 (submit): shows"
            - "after step 13 (submit): shows"
            - "after step 15 (submit): shows"
            - "after step 18 (submit): shows"
```

```yaml case
name: membership in a set written in the condition
doenetML: |
    <answer name="a">
        <mathInput name="mi"/>
        <award><when>$mi elementof {a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t,u,v,w,x,y,z,A,B,C,D,E,F,G,H,I,J,K,L,M,N,O,P,Q,R,S,T,U,V,W,X,Y,Z}</when></award>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: mi, value: a, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - do: typeMath
      name: mi
      value: c,d
      expect:
          diagnostics:
              - { level: info, marks: <mathInput name="mi"/> }
    - do: submit
      name: a
      expect:
          shows: "[answer] 0"
          diagnostics:
              - { level: info, marks: <mathInput name="mi"/> }
    - { do: typeMath, name: mi, value: q, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: mi, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: mi, value: R, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
expectedFailures:
    cells:
        ref: "#3597"
        reason: "the comma entry is refused: the input snaps back to a, with no info"
        fails:
            - 'after step 3 (typeMath): no info at "<mathInput name=\"mi\"/>'
            - "after step 4 (submit): shows"
            - 'after step 4 (submit): no info at "<mathInput name=\"mi\"/>'
```

```yaml case
name: membership in a set that changes
doenetML: |
    <setup><math name="set">{1,2,3}</math></setup>
    <updateValue name="u1" target="$set" newValue="{a,b,c,d,e,f,g}" type="math"/>
    <updateValue name="u2" target="$set" newValue="{(x+y)/2, e^(x^2+y), (1,2,3)}" type="math"/>
    <answer name="a"><mathInput name="el"/><award><when>$el elementof $set</when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: el, value: "2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: el, value: c, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: click, name: u1, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: el, value: "2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: click, name: u2, expect: {} }
    - { do: typeMath, name: el, value: "(1,2,3)", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: el, value: "x+2y-x/2-3y/2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: el, value: "e^(x^2)", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
```

```yaml case
name: membership in a set typed
doenetML: |
    <mathInput name="s" prefill="{1,2,3}"/>
    <answer name="a"><mathInput name="el"/><award><when>$el elementof $s</when></award></answer>
    <p name="cr">$a.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0" }] }
steps:
    - { do: typeMath, name: el, value: "2", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "1" }] } }
    - { do: typeMath, name: el, value: "4", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "0" }] } }
```

```yaml case
name: a function compared with a function
doenetML: |
    <setup><function name="correctFunction">x^2</function><function name="userFunction">$userFormula</function></setup>
    <p><mathInput name="userFormula"/></p>
    <answer name="a"><award><when>$userFunction = $correctFunction</when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: typeMath, name: userFormula, value: x^2, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x^2] [answer] 1" } }
    - { do: typeMath, name: userFormula, value: 3x^2, expect: {} }
    - { do: submit, name: a, expect: { shows: "[3x^2] [answer] 0" } }
```

```yaml case
name: a point's coordinates in a condition
principle: ANSWERS-1.1
doenetML: |
  <graph><point name="P">(-3.9,4.5)</point></graph>
  <p><answer name="a"><award><when>$P.x > 0 and $P.y > 0</when></award></answer></p>
  <p>$a.creditAchieved $a.justSubmitted</p>
expect: { shows: "[graph: point] [answer] 0 false" }
steps:
  - { do: submit, name: a, expect: { shows: "[graph: point] [answer] 0 true" } }
  - { do: drag, name: P, to: [5.9, 3.5], expect: { shows: "[graph: point] [answer] 0 false" } }
  - { do: submit, name: a, expect: { shows: "[graph: point] [answer] 1 true" } }
  - { do: drag, name: P, to: [-8.8, 1.3], expect: {} }
  - { do: submit, name: a, expect: { shows: "[graph: point] [answer] 0 true" } }
  - { do: drag, name: P, to: [4.2, -2.9], expect: {} }
  - { do: submit, name: a, expect: { shows: "[graph: point] [answer] 0 true" } }
  - { do: drag, name: P, to: [4.6, 0.1], expect: {} }
  - { do: submit, name: a, expect: { shows: "[graph: point] [answer] 1 true" } }
```

```yaml case
name: a point attracted to its goal meets a condition of equal coordinates
doenetML: |
  <point name="goal">(-4.1, 7.4)</point>
  <graph><point name="A" x="4.9" y="-1.1"><attractTo>$goal</attractTo></point></graph>
  <p><answer name="a"><award><when>$A.x = $goal.x and $A.y = $goal.y</when></award></answer></p>
  <p>$a.creditAchieved</p>
expect: { shows: "(-4.1,7.4) [graph: point] [answer] 0" }
steps:
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [graph: point] [answer] 0" } }
  - { do: drag, name: A, to: [-4, 7.6], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [graph: point] [answer] 1" } }
  - { do: drag, name: A, to: [-3.7, 7], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [graph: point] [answer] 0" } }
  - { do: drag, name: A, to: [-3.8, 7.1], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [graph: point] [answer] 1" } }
```

```yaml case
name: a point constrained to a grid meets a condition where the constraint places it
doenetML: |
  <graph><point name="A" x="4.9" y="-1.1"><constrainToGrid/></point></graph>
  <p><answer name="a"><award><when>$A.x = 1 and $A.y = 3</when></award></answer></p>
  <p>$a.creditAchieved</p>
expect: { shows: "[graph: point] [answer] 0" }
steps:
  - { do: submit, name: a, expect: { shows: "[graph: point] [answer] 0" } }
  - { do: drag, name: A, to: [1.2, 2.9], expect: {} }
  - { do: submit, name: a, expect: { shows: "[graph: point] [answer] 1" } }
  - { do: drag, name: A, to: [1.6, 2.9], expect: {} }
  - { do: submit, name: a, expect: { shows: "[graph: point] [answer] 0" } }
```

```yaml case
name: a distance computed from a point, against criteria a reader types
doenetML: |
  <point name="goal">(-4.1, 7.4)</point>
  <p><mathInput name="criterion" prefill="2"/> <mathInput name="partialCriterion" prefill="3"/></p>
  <number hide name="criterion2">$criterion.value^2</number>
  <number hide name="partialCriterion2">$partialCriterion.value^2</number>
  <number hide name="distance2">($A.x - $goal.x)^2 + ($A.y - $goal.y)^2</number>
  <graph><point name="A">(4.9, -1.1)</point></graph>
  <p><answer name="a">
    <award><when>$distance2 < $criterion2</when></award>
    <award credit="0.6"><when>$distance2 < $partialCriterion2</when></award>
    <considerAsResponses>$A</considerAsResponses>
  </answer></p>
  <p>$a.creditAchieved</p>
expect: { shows: "(-4.1,7.4) [2] [3] [graph: point] [answer] 0" }
steps:
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [2] [3] [graph: point] [answer] 0" } }
  - { do: drag, name: A, to: [-5, 6], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [2] [3] [graph: point] [answer] 1" } }
  - { do: typeMath, name: criterion, value: "1", expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [1] [3] [graph: point] [answer] 0.6" } }
  - { do: drag, name: A, to: [-5, 7], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [1] [3] [graph: point] [answer] 1" } }
  - { do: drag, name: A, to: [-2.8, 9], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [1] [3] [graph: point] [answer] 0.6" } }
  - { do: typeMath, name: partialCriterion, value: "2", expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [1] [2] [graph: point] [answer] 0" } }
```

```yaml case
name: "a factoring check built from extracted operators and conditional content, x^2-1"
doenetML: |
    <setup>
    <math name="poly">x^2-1</math>
    <math name="polyExpandSimplify" simplify expand>$poly</math>
    <math name="respSimplify" simplify>$resp</math>
    <math name="respExpandSimplify" simplify expand>$resp</math>
    <extractMathOperator name="originalOperator">$respSimplify</extractMathOperator>
    <text name="minus">-</text>
    <text name="mult">*</text>
    <text name="div">/</text>
    <text name="pow">^</text>
    <text name="add">+</text>
    <conditionalContent name="cc1">
      <case condition="$originalOperator=$minus">
        <math name="respNoMinus"><extractMath type="operand" operandNumber="1">$respSimplify</extractMath></math>
        <text name="postMinusOperator"><extractMathOperator>$respNoMinus</extractMathOperator></text>
      </case>
      <else>
        <math name="respNoMinus" extend="$respSimplify" />
        <text name="postMinusOperator" extend="$originalOperator" />
        </else>
    </conditionalContent>
    <conditionalContent name="cc2">
      <case condition="$cc1.postMinusOperator=$div">
        <math name="numerator"><extractMath type="operand" operandNumber="1">$cc1.respNoMinus</extractMath></math>
        <math name="denominator"><extractMath type="operand" operandNumber="2">$cc1.respNoMinus</extractMath></math>
        <text name="numeratorOperator"><extractMathOperator>$numerator</extractMathOperator></text>
      </case>
      <else>
        <math name="numerator" extend="$cc1.respNoMinus" />
        <math name="denominator">1</math>
        <text name="numeratorOperator" extend="$cc1.postMinusOperator" />
      </else>
    </conditionalContent>
    <extractMath type="operand" operandNumber="1" name="numeratorOperand1">$cc2.numerator</extractMath>
    <extractMath type="numOperands" name="numeratorNumOperands">$cc2.numerator</extractMath>
    <conditionalContent name="cc3">
      <case condition="$cc2.numeratorOperator=$mult and isnumber($numeratorOperand1) and $numeratorNumOperands = 2" >
        <math name="innerPiece"><extractMath type="operand" operandNumber="2">$cc2.numerator</extractMath></math>
        <text name="innerOperator"><extractMathOperator>$innerPiece</extractMathOperator></text>
      </case>
      <else>
        <math name="innerPiece" extend="$cc2.numerator" />
        <text name="innerOperator" extend="$cc2.numeratorOperator" />
      </else>
    </conditionalContent>
      </setup>

      <p>Question: Factor the polynomial $polyExpandSimplify.</p>
      
      <p>Answer <mathInput name="resp" /></p>

      <answer name="check" symbolicEquality>
    <award>
      <when>
        $respExpandSimplify = $polyExpandSimplify
        and
        (
          (
            $cc3.innerOperator = $pow 
            and
            <extractMathOperator><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></extractMathOperator> = $add
          )
          or
          $cc3.innerOperator = $mult
          and
          <isNumber>$cc2.denominator</isNumber>
          and
          (
            <extractMath type="numOperands">$cc3.innerPiece</extractMath> = 3
            or 
            not <isNumber><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></isNumber>
          )
        )
      </when>
    </award>
      </answer>
expect:
    references:
        - { ref: $check.creditAchieved, value: 0 }
steps:
    - { do: typeMath, name: resp, value: "x^2-1", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "(x-1)(x+1)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "(1-x)(x+1)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "-(1-x)(x+1)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "(1-x)(x+1)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "-(1-x)(x+1)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "(1-x)(-1-x)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "-(1-x)(-1-x)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "(x^2-1)x/x", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "(2x-2)(x+1)/2", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
```

```yaml case
name: "a factoring check built from extracted operators and conditional content, 4x^2-4"
doenetML: |
    <setup>
    <math name="poly">4x^2-4</math>
    <math name="polyExpandSimplify" simplify expand>$poly</math>
    <math name="respSimplify" simplify>$resp</math>
    <math name="respExpandSimplify" simplify expand>$resp</math>
    <extractMathOperator name="originalOperator">$respSimplify</extractMathOperator>
    <text name="minus">-</text>
    <text name="mult">*</text>
    <text name="div">/</text>
    <text name="pow">^</text>
    <text name="add">+</text>
    <conditionalContent name="cc1">
      <case condition="$originalOperator=$minus">
        <math name="respNoMinus"><extractMath type="operand" operandNumber="1">$respSimplify</extractMath></math>
        <text name="postMinusOperator"><extractMathOperator>$respNoMinus</extractMathOperator></text>
      </case>
      <else>
        <math name="respNoMinus" extend="$respSimplify" />
        <text name="postMinusOperator" extend="$originalOperator" />
        </else>
    </conditionalContent>
    <conditionalContent name="cc2">
      <case condition="$cc1.postMinusOperator=$div">
        <math name="numerator"><extractMath type="operand" operandNumber="1">$cc1.respNoMinus</extractMath></math>
        <math name="denominator"><extractMath type="operand" operandNumber="2">$cc1.respNoMinus</extractMath></math>
        <text name="numeratorOperator"><extractMathOperator>$numerator</extractMathOperator></text>
      </case>
      <else>
        <math name="numerator" extend="$cc1.respNoMinus" />
        <math name="denominator">1</math>
        <text name="numeratorOperator" extend="$cc1.postMinusOperator" />
      </else>
    </conditionalContent>
    <extractMath type="operand" operandNumber="1" name="numeratorOperand1">$cc2.numerator</extractMath>
    <extractMath type="numOperands" name="numeratorNumOperands">$cc2.numerator</extractMath>
    <conditionalContent name="cc3">
      <case condition="$cc2.numeratorOperator=$mult and isnumber($numeratorOperand1) and $numeratorNumOperands = 2" >
        <math name="innerPiece"><extractMath type="operand" operandNumber="2">$cc2.numerator</extractMath></math>
        <text name="innerOperator"><extractMathOperator>$innerPiece</extractMathOperator></text>
      </case>
      <else>
        <math name="innerPiece" extend="$cc2.numerator" />
        <text name="innerOperator" extend="$cc2.numeratorOperator" />
      </else>
    </conditionalContent>
      </setup>

      <p>Question: Factor the polynomial $polyExpandSimplify.</p>
      
      <p>Answer <mathInput name="resp" /></p>

      <answer name="check" symbolicEquality>
    <award>
      <when>
        $respExpandSimplify = $polyExpandSimplify
        and
        (
          (
            $cc3.innerOperator = $pow 
            and
            <extractMathOperator><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></extractMathOperator> = $add
          )
          or
          $cc3.innerOperator = $mult
          and
          <isNumber>$cc2.denominator</isNumber>
          and
          (
            <extractMath type="numOperands">$cc3.innerPiece</extractMath> = 3
            or 
            not <isNumber><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></isNumber>
          )
        )
      </when>
    </award>
      </answer>
expect:
    references:
        - { ref: $check.creditAchieved, value: 0 }
steps:
    - { do: typeMath, name: resp, value: "4x^2-4", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "4(x-1)(x+1)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "4(1-x)(x+1)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "2(1-x)(1+x)(-2)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "(6x-6)(8x+8)/6", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "0.5(6x-6)(4x+4)/3", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
```

```yaml case
name: "a factoring check built from extracted operators and conditional content, (6z-4)(5z+10)"
doenetML: |
    <setup>
    <math name="poly">(6z-4)(5z+10)</math>
    <math name="polyExpandSimplify" simplify expand>$poly</math>
    <math name="respSimplify" simplify>$resp</math>
    <math name="respExpandSimplify" simplify expand>$resp</math>
    <extractMathOperator name="originalOperator">$respSimplify</extractMathOperator>
    <text name="minus">-</text>
    <text name="mult">*</text>
    <text name="div">/</text>
    <text name="pow">^</text>
    <text name="add">+</text>
    <conditionalContent name="cc1">
      <case condition="$originalOperator=$minus">
        <math name="respNoMinus"><extractMath type="operand" operandNumber="1">$respSimplify</extractMath></math>
        <text name="postMinusOperator"><extractMathOperator>$respNoMinus</extractMathOperator></text>
      </case>
      <else>
        <math name="respNoMinus" extend="$respSimplify" />
        <text name="postMinusOperator" extend="$originalOperator" />
        </else>
    </conditionalContent>
    <conditionalContent name="cc2">
      <case condition="$cc1.postMinusOperator=$div">
        <math name="numerator"><extractMath type="operand" operandNumber="1">$cc1.respNoMinus</extractMath></math>
        <math name="denominator"><extractMath type="operand" operandNumber="2">$cc1.respNoMinus</extractMath></math>
        <text name="numeratorOperator"><extractMathOperator>$numerator</extractMathOperator></text>
      </case>
      <else>
        <math name="numerator" extend="$cc1.respNoMinus" />
        <math name="denominator">1</math>
        <text name="numeratorOperator" extend="$cc1.postMinusOperator" />
      </else>
    </conditionalContent>
    <extractMath type="operand" operandNumber="1" name="numeratorOperand1">$cc2.numerator</extractMath>
    <extractMath type="numOperands" name="numeratorNumOperands">$cc2.numerator</extractMath>
    <conditionalContent name="cc3">
      <case condition="$cc2.numeratorOperator=$mult and isnumber($numeratorOperand1) and $numeratorNumOperands = 2" >
        <math name="innerPiece"><extractMath type="operand" operandNumber="2">$cc2.numerator</extractMath></math>
        <text name="innerOperator"><extractMathOperator>$innerPiece</extractMathOperator></text>
      </case>
      <else>
        <math name="innerPiece" extend="$cc2.numerator" />
        <text name="innerOperator" extend="$cc2.numeratorOperator" />
      </else>
    </conditionalContent>
      </setup>

      <p>Question: Factor the polynomial $polyExpandSimplify.</p>
      
      <p>Answer <mathInput name="resp" /></p>

      <answer name="check" symbolicEquality>
    <award>
      <when>
        $respExpandSimplify = $polyExpandSimplify
        and
        (
          (
            $cc3.innerOperator = $pow 
            and
            <extractMathOperator><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></extractMathOperator> = $add
          )
          or
          $cc3.innerOperator = $mult
          and
          <isNumber>$cc2.denominator</isNumber>
          and
          (
            <extractMath type="numOperands">$cc3.innerPiece</extractMath> = 3
            or 
            not <isNumber><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></isNumber>
          )
        )
      </when>
    </award>
      </answer>
expect:
    references:
        - { ref: $check.creditAchieved, value: 0 }
steps:
    - { do: typeMath, name: resp, value: "30z^2+40z-40", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "5(6z-4)(z+2)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "5(4-6z)(z+2)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "15(2-3z)3(z+2)(-2)/9", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
```

```yaml case
name: "a factoring check built from extracted operators and conditional content, (3q+2r)(6s+8t)"
doenetML: |
    <setup>
    <math name="poly">(3q+2r)(6s+8t)</math>
    <math name="polyExpandSimplify" simplify expand>$poly</math>
    <math name="respSimplify" simplify>$resp</math>
    <math name="respExpandSimplify" simplify expand>$resp</math>
    <extractMathOperator name="originalOperator">$respSimplify</extractMathOperator>
    <text name="minus">-</text>
    <text name="mult">*</text>
    <text name="div">/</text>
    <text name="pow">^</text>
    <text name="add">+</text>
    <conditionalContent name="cc1">
      <case condition="$originalOperator=$minus">
        <math name="respNoMinus"><extractMath type="operand" operandNumber="1">$respSimplify</extractMath></math>
        <text name="postMinusOperator"><extractMathOperator>$respNoMinus</extractMathOperator></text>
      </case>
      <else>
        <math name="respNoMinus" extend="$respSimplify" />
        <text name="postMinusOperator" extend="$originalOperator" />
        </else>
    </conditionalContent>
    <conditionalContent name="cc2">
      <case condition="$cc1.postMinusOperator=$div">
        <math name="numerator"><extractMath type="operand" operandNumber="1">$cc1.respNoMinus</extractMath></math>
        <math name="denominator"><extractMath type="operand" operandNumber="2">$cc1.respNoMinus</extractMath></math>
        <text name="numeratorOperator"><extractMathOperator>$numerator</extractMathOperator></text>
      </case>
      <else>
        <math name="numerator" extend="$cc1.respNoMinus" />
        <math name="denominator">1</math>
        <text name="numeratorOperator" extend="$cc1.postMinusOperator" />
      </else>
    </conditionalContent>
    <extractMath type="operand" operandNumber="1" name="numeratorOperand1">$cc2.numerator</extractMath>
    <extractMath type="numOperands" name="numeratorNumOperands">$cc2.numerator</extractMath>
    <conditionalContent name="cc3">
      <case condition="$cc2.numeratorOperator=$mult and isnumber($numeratorOperand1) and $numeratorNumOperands = 2" >
        <math name="innerPiece"><extractMath type="operand" operandNumber="2">$cc2.numerator</extractMath></math>
        <text name="innerOperator"><extractMathOperator>$innerPiece</extractMathOperator></text>
      </case>
      <else>
        <math name="innerPiece" extend="$cc2.numerator" />
        <text name="innerOperator" extend="$cc2.numeratorOperator" />
      </else>
    </conditionalContent>
      </setup>

      <p>Question: Factor the polynomial $polyExpandSimplify.</p>
      
      <p>Answer <mathInput name="resp" /></p>

      <answer name="check" symbolicEquality>
    <award>
      <when>
        $respExpandSimplify = $polyExpandSimplify
        and
        (
          (
            $cc3.innerOperator = $pow 
            and
            <extractMathOperator><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></extractMathOperator> = $add
          )
          or
          $cc3.innerOperator = $mult
          and
          <isNumber>$cc2.denominator</isNumber>
          and
          (
            <extractMath type="numOperands">$cc3.innerPiece</extractMath> = 3
            or 
            not <isNumber><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></isNumber>
          )
        )
      </when>
    </award>
      </answer>
expect:
    references:
        - { ref: $check.creditAchieved, value: 0 }
steps:
    - { do: typeMath, name: resp, value: "18qs+24qt+12rs+16rt", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "3q(6s+8t)+2r(6s+8t)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "(8t+6s)(2r+q+q+q)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "(4t+3s)2(2r+3q)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
```

```yaml case
name: "a factoring check built from extracted operators and conditional content, (2x+4)^2"
doenetML: |
    <setup>
    <math name="poly">(2x+4)^2</math>
    <math name="polyExpandSimplify" simplify expand>$poly</math>
    <math name="respSimplify" simplify>$resp</math>
    <math name="respExpandSimplify" simplify expand>$resp</math>
    <extractMathOperator name="originalOperator">$respSimplify</extractMathOperator>
    <text name="minus">-</text>
    <text name="mult">*</text>
    <text name="div">/</text>
    <text name="pow">^</text>
    <text name="add">+</text>
    <conditionalContent name="cc1">
      <case condition="$originalOperator=$minus">
        <math name="respNoMinus"><extractMath type="operand" operandNumber="1">$respSimplify</extractMath></math>
        <text name="postMinusOperator"><extractMathOperator>$respNoMinus</extractMathOperator></text>
      </case>
      <else>
        <math name="respNoMinus" extend="$respSimplify" />
        <text name="postMinusOperator" extend="$originalOperator" />
        </else>
    </conditionalContent>
    <conditionalContent name="cc2">
      <case condition="$cc1.postMinusOperator=$div">
        <math name="numerator"><extractMath type="operand" operandNumber="1">$cc1.respNoMinus</extractMath></math>
        <math name="denominator"><extractMath type="operand" operandNumber="2">$cc1.respNoMinus</extractMath></math>
        <text name="numeratorOperator"><extractMathOperator>$numerator</extractMathOperator></text>
      </case>
      <else>
        <math name="numerator" extend="$cc1.respNoMinus" />
        <math name="denominator">1</math>
        <text name="numeratorOperator" extend="$cc1.postMinusOperator" />
      </else>
    </conditionalContent>
    <extractMath type="operand" operandNumber="1" name="numeratorOperand1">$cc2.numerator</extractMath>
    <extractMath type="numOperands" name="numeratorNumOperands">$cc2.numerator</extractMath>
    <conditionalContent name="cc3">
      <case condition="$cc2.numeratorOperator=$mult and isnumber($numeratorOperand1) and $numeratorNumOperands = 2" >
        <math name="innerPiece"><extractMath type="operand" operandNumber="2">$cc2.numerator</extractMath></math>
        <text name="innerOperator"><extractMathOperator>$innerPiece</extractMathOperator></text>
      </case>
      <else>
        <math name="innerPiece" extend="$cc2.numerator" />
        <text name="innerOperator" extend="$cc2.numeratorOperator" />
      </else>
    </conditionalContent>
      </setup>

      <p>Question: Factor the polynomial $polyExpandSimplify.</p>
      
      <p>Answer <mathInput name="resp" /></p>

      <answer name="check" symbolicEquality>
    <award>
      <when>
        $respExpandSimplify = $polyExpandSimplify
        and
        (
          (
            $cc3.innerOperator = $pow 
            and
            <extractMathOperator><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></extractMathOperator> = $add
          )
          or
          $cc3.innerOperator = $mult
          and
          <isNumber>$cc2.denominator</isNumber>
          and
          (
            <extractMath type="numOperands">$cc3.innerPiece</extractMath> = 3
            or 
            not <isNumber><extractMath type="operand" operandNumber="1">$cc3.innerPiece</extractMath></isNumber>
          )
        )
      </when>
    </award>
      </answer>
expect:
    references:
        - { ref: $check.creditAchieved, value: 0 }
steps:
    - { do: typeMath, name: resp, value: "4x^2+16x+16", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "4(x^2+4x+4)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "(2x+4)^2", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "(x+4+x)^2", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "4(x+2)(x+2)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: "(4x+8)(x+2)", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
expectedFailures:
    cells:
        ref: "#3717"
        reason: "isnumber() in a condition is false for a number, so 4(x+2)^2 takes the wrong case"
        fails:
            - "after step 10 (submit): $check.creditAchieved is"
```

### answer.compare-settings: a comparison setting is written on the answer, an award or a `<when>`, and passes down

**Statement.** The comparison settings (`symbolicEquality`, `simplifyOnCompare`, `expandOnCompare`,
`unorderedCompare`, `matchByExactPositions`, `allowedErrorInNumbers`, `allowedErrorIsAbsolute`,
`includeErrorInNumberExponents`, `numSignErrorsMatched`, `caseInsensitiveMatch`, `matchBlanks` and
`matchPartial`) may be written on an `<answer>`, an `<award>` or a `<when>`. One written on the
answer applies to each of its awards, a shortcut award or a written one, and one written on an award
to its content's comparison and its `<when>`, unless written again nearer: the `<when>`'s replaces
the award's, and the award's the answer's. A `<when>` inside another `<when>` takes the outer one's
settings unless it writes its own. A copied award (`<award copy="$aw" credit="0.8"
allowedErrorInNumbers="0.0001"/>`) takes its source's settings, those written on the copy replacing
them (COPIES-1.9). Each means what it means for a `<boolean>`
(`boolean.symbolic-equality`, `boolean.allowed-error`, `boolean.case-insensitive`,
`boolean.match-blanks`, `boolean.sign-errors`, `boolean.lists`), and `matchPartial` gives partial
credit (answer.match-partial).


```yaml case
name: a setting on the answer applies to an award written in it
doenetML: |
    <answer name="a" symbolicEquality><award>x^2 + 2x + 1</award></answer>
    <answer name="b" allowedErrorInNumbers="0.01"><award>100</award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: a, value: x^2+2x+1, expect: {} }
    - { do: typeMath, name: b, value: "100.5", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: a, value: 1+2x+x^2, expect: {} }
    - { do: typeMath, name: b, value: "102", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: a, value: (x+1)^2, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 0 0" } }
```

```yaml case
name: caseInsensitiveMatch on the answer, an award or a when, in a math answer
doenetML: |
    <answer name="a">x+Y</answer>
    <answer name="b" caseInsensitiveMatch>x+Y</answer>
    <answer name="c"><award>x+Y</award><award caseInsensitiveMatch credit="0.5">x+Y</award></answer>
    <answer name="d">
        <mathInput name="mi" />
        <award><when>$mi = x+Y</when></award>
        <award credit="0.5"><when caseInsensitiveMatch>$mi = x+Y</when></award>
    </answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: X+y, expect: {} }
    - { do: typeMath, name: b, value: X+y, expect: {} }
    - { do: typeMath, name: c, value: X+y, expect: {} }
    - { do: typeMath, name: d, value: X+y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0 1 0.5 0.5" } }
    - { do: typeMath, name: a, value: x+Y, expect: {} }
    - { do: typeMath, name: b, value: x+Y, expect: {} }
    - { do: typeMath, name: c, value: x+Y, expect: {} }
    - { do: typeMath, name: d, value: x+Y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 1 1 1 1" } }
    - { do: typeMath, name: b, value: X, expect: {} }
    - { do: typeMath, name: c, value: X, expect: {} }
    - { do: typeMath, name: d, value: X, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 1 0 0 0" } }
expectedFailures:
    cells:
        ref: "#3640"
        reason: "caseInsensitiveMatch on a math answer or an award is refused, and isn't read on a <when> (#3710)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"b\" caseInsensitiveMatch>x+Y</'
            - 'unexpected error cells-unsupported at "<answer name=\"c\"><award>x+Y</award><award '
            - 'unexpected error cells-unsupported-attribute at "<when caseInsensitiveMatch>$mi = x+Y</when>'
            - "after step 2 (typeMath): Error: the cells bridge has no renderer action _error.updateValue"
```

```yaml case
name: caseInsensitiveMatch on the answer, an award or a when, in a text answer
doenetML: |
    <answer type="text" name="a">Hello there!</answer>
    <answer type="text" caseInsensitiveMatch name="b">Hello there!</answer>
    <answer type="text" name="c"><award>Hello there!</award><award caseInsensitiveMatch credit="0.5">Hello there!</award></answer>
    <answer name="d">
        <textInput name="ti" />
        <award><when>$ti = <text>Hello there!</text></when></award>
        <award credit="0.5"><when caseInsensitiveMatch>$ti = <text>Hello there!</text></when></award>
    </answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeText, name: a, value: hello There!, expect: {} }
    - { do: typeText, name: b, value: hello There!, expect: {} }
    - { do: typeText, name: c, value: hello There!, expect: {} }
    - { do: typeText, name: d, value: hello There!, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0 1 0.5 0.5" } }
    - { do: typeText, name: a, value: Hello there!, expect: {} }
    - { do: typeText, name: b, value: Hello there!, expect: {} }
    - { do: typeText, name: c, value: Hello there!, expect: {} }
    - { do: typeText, name: d, value: Hello there!, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 1 1 1 1" } }
    - { do: typeText, name: b, value: Hello, expect: {} }
    - { do: typeText, name: c, value: Hello, expect: {} }
    - { do: typeText, name: d, value: Hello, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 1 0 0 0" } }
expectedFailures:
    cells:
        ref: "#3640"
        reason: "caseInsensitiveMatch on an award is refused, and isn't read on a <when> (#3710)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer type=\"text\" name=\"c\"><award>'
            - 'unexpected error cells-unsupported-attribute at "<when caseInsensitiveMatch>$ti = <text>Hello '
            - "after step 3 (typeText): Error: the cells bridge has no renderer action _error.updateImmediateValue"
```

```yaml case
name: matchBlanks on the answer, its award or a when lets a blank match a blank
doenetML: |
    <answer name="a">()_6^14C</answer>
    <answer name="b" matchBlanks>()_6^14C</answer>
    <answer name="c" matchBlanks><award>()_6^14C</award></answer>
    <answer name="d"><award matchBlanks>()_6^14C</award></answer>
    <answer name="e"><mathInput name="mi" /><award><when>$mi = ()_6^14C</when></award></answer>
    <answer name="f"><mathInput name="mj" /><award><when matchBlanks>$mj = ()_6^14C</when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: "_6^{14}C", expect: {} }
    - { do: typeMath, name: b, value: "_6^{14}C", expect: {} }
    - { do: typeMath, name: c, value: "_6^{14}C", expect: {} }
    - { do: typeMath, name: d, value: "_6^{14}C", expect: {} }
    - { do: typeMath, name: e, value: "_6^{14}C", expect: {} }
    - { do: typeMath, name: f, value: "_6^{14}C", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 0 1 1 1 0 1" } }
    - { do: typeMath, name: b, value: "C_6^{14}", expect: {} }
    - { do: typeMath, name: c, value: "C_6^{14}", expect: {} }
    - { do: typeMath, name: d, value: "C_6^{14}", expect: {} }
    - { do: typeMath, name: f, value: "C_6^{14}", expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0" } }
expectedFailures:
    cells:
        ref: "#3700"
        reason: "the content ()_6^14C is refused, and matchBlanks isn't read on a <when> (#3710)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-bad-math at "<answer name=\"a\">()_6^14C</answer>'
            - 'unexpected error cells-bad-math at "<answer name=\"b\" matchBlanks>()_6^14C</'
            - 'unexpected error cells-bad-math at "<answer name=\"c\" matchBlanks><award>'
            - 'unexpected error cells-bad-math at "<answer name=\"d\"><award matchBlanks>'
            - 'unexpected error cells-unsupported-attribute at "<when matchBlanks>$mj = ()_6^14C</when>'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateValue"
```

```yaml case
name: two empty lists are equal in a when, whatever its settings
doenetML: |
    <answer name="a1"><award><when><list/> = <list/></when></award></answer>
    <answer name="a2"><award><when unorderedCompare><list/> = <list/></when></award></answer>
    <answer name="a3"><award><when matchPartial><list/> = <list/></when></award></answer>
    <answer name="a4"><award><when unorderedCompare matchPartial><list/> = <list/></when></award></answer>
    <answer name="a5"><award><when><list/> = <list>1</list></when></award></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved $a5.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] 0 0 0 0 0" }
steps:
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - { do: submit, name: a5, expect: { shows: "[answer] [answer] [answer] [answer] [answer] 1 1 1 1 0" } }
expectedFailures:
    js:
        ref: "#3556"
        reason: "two empty lists aren't equal"
        fails:
            - "after step 5 (submit): shows"
    cells:
        ref: "#3536"
        reason: "a list in a <when> is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a1\"><award><when><list/> = '
            - 'unexpected error cells-unsupported at "<answer name=\"a2\"><award><when '
            - 'unexpected error cells-unsupported at "<answer name=\"a3\"><award><when '
            - 'unexpected error cells-unsupported at "<answer name=\"a4\"><award><when '
            - 'unexpected error cells-unsupported at "<answer name=\"a5\"><award><when><list/> = '
            - "after step 1 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: "symbolicEquality on an award compares the response as written: 1+3 is neither 3+1 nor 4"
doenetML: |
    <mathInput name="resp"/><setup><math name="m1">1+3</math><math name="m2">3+1</math></setup>
    <answer name="s1"><award symbolicEquality="true"><when>$resp=$m1</when></award></answer><answer name="s2"><award symbolicEquality="true"><when>$resp=$m2</when></award></answer><answer name="n1"><award><when>$resp=$m1</when></award></answer><answer name="n2"><award><when>$resp=$m2</when></award></answer>
    <p name="cr">$s1.creditAchieved $s2.creditAchieved $n1.creditAchieved $n2.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: "4", expect: {} }
    - { do: submit, name: s1, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n1, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 0 1 1" }] } }
    - { do: typeMath, name: resp, value: 3+1, expect: {} }
    - { do: submit, name: s1, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n1, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 1 1" }] } }
    - { do: typeMath, name: resp, value: 1+3, expect: {} }
    - { do: submit, name: s1, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n1, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "1 0 1 1" }] } }
    - { do: typeMath, name: resp, value: 1+1+1+1, expect: {} }
    - { do: submit, name: s1, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n1, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 0 1 1" }] } }
```

```yaml case
# Pinning: no statement decides whether `+-3s`, `+(-3s)` and `-3s`, or `-0y` and `+0y`, are
# written the same under symbolicEquality. Both cores agree; the case marks what they do, so that a
# change shows.
name: "under symbolicEquality a term with 1 or 0 written counts, and + - is -"
doenetML: |
    <mathInput name="resp"/><setup><math name="m">1x-0y+-3s</math></setup><answer name="s"><award symbolicEquality="true"><when>$resp=$m</when></award></answer><answer name="n"><award><when>$resp=$m</when></award></answer>
    <p name="cr">$s.creditAchieved $n.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0" }] }
steps:
    - { do: typeMath, name: resp, value: 1x-0y+-3s, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: resp, value: 1x-0y-3s, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: resp, value: 1x-0y+(-3s), expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: resp, value: 1x+0y-3s, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: resp, value: 1x-3s, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "0 1" }] } }
    - { do: typeMath, name: resp, value: x-0y-3s, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "0 1" }] } }
    - { do: typeMath, name: resp, value: "-0y+1x-3s", expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "0 1" }] } }
```

```yaml case
name: "under symbolicEquality a number or a math written inside the award's math is its value written there"
doenetML: |
    <mathInput name="resp"/><setup><math name="m1">z-<number>5</number>x-<number>3</number></math><math name="m2">z-<math>5</math>x-<math>3</math></math><math name="m3">z+<number>-5</number>x+<number>-3</number></math><math name="m4">z+<math>-5</math>x+<math>-3</math></math><math name="m5">z-<math>5x</math>-3</math><math name="m6">z+<math>-5x</math>-3</math></setup>
    <answer name="s1"><award symbolicEquality><when>$resp=$m1</when></award></answer><answer name="s2"><award symbolicEquality><when>$resp=$m2</when></award></answer><answer name="s3"><award symbolicEquality><when>$resp=$m3</when></award></answer><answer name="s4"><award symbolicEquality><when>$resp=$m4</when></award></answer><answer name="s5"><award symbolicEquality><when>$resp=$m5</when></award></answer><answer name="s6"><award symbolicEquality><when>$resp=$m6</when></award></answer><answer name="n1"><award><when>$resp=$m1</when></award></answer>
    <p name="cr">$s1.creditAchieved $s2.creditAchieved $s3.creditAchieved $s4.creditAchieved $s5.creditAchieved $s6.creditAchieved $n1.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: z-5x-3, expect: {} }
    - { do: submit, name: s1, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: s3, expect: {} }
    - { do: submit, name: s4, expect: {} }
    - { do: submit, name: s5, expect: {} }
    - { do: submit, name: s6, expect: {} }
    - { do: submit, name: n1, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: z+-5x+-3, expect: {} }
    - { do: submit, name: s1, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: s3, expect: {} }
    - { do: submit, name: s4, expect: {} }
    - { do: submit, name: s5, expect: {} }
    - { do: submit, name: s6, expect: {} }
    - { do: submit, name: n1, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: z-(5x)+-(3), expect: {} }
    - { do: submit, name: s1, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: s3, expect: {} }
    - { do: submit, name: s4, expect: {} }
    - { do: submit, name: s5, expect: {} }
    - { do: submit, name: s6, expect: {} }
    - { do: submit, name: n1, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: z-1(5x)-3, expect: {} }
    - { do: submit, name: s1, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: s3, expect: {} }
    - { do: submit, name: s4, expect: {} }
    - { do: submit, name: s5, expect: {} }
    - { do: submit, name: s6, expect: {} }
    - { do: submit, name: n1, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 1" }] } }
```

```yaml case
name: "simplifyOnCompare numbersPreserveOrder, written on the award or on the answer, combines numbers and keeps the order"
doenetML: |
    <mathInput name="resp"/><setup><math name="m">1x^2+2-0x^2+3+x^2+3x^2+7+4</math></setup>
    <answer name="sa"><award symbolicEquality="true" simplifyOnCompare="numbersPreserveOrder"><when>$resp=$m</when></award></answer>
    <answer name="sb" symbolicEquality="true" simplifyOnCompare="numbersPreserveOrder"><award><when>$resp=$m</when></award></answer>
    <answer name="n"><award><when>$resp=$m</when></award></answer>
    <p name="cr">$sa.creditAchieved $sb.creditAchieved $n.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: 1x^2+2-0x^2+3+x^2+3x^2+7+4, expect: {} }
    - { do: submit, name: sa, expect: {} }
    - { do: submit, name: sb, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1 1" }] } }
    - { do: typeMath, name: resp, value: x^2+5+x^2+3x^2+11, expect: {} }
    - { do: submit, name: sa, expect: {} }
    - { do: submit, name: sb, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1 1" }] } }
    - { do: typeMath, name: resp, value: 1x^2+2-0x^2+3+x^2+3x^2+4+7, expect: {} }
    - { do: submit, name: sa, expect: {} }
    - { do: submit, name: sb, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1 1" }] } }
    - { do: typeMath, name: resp, value: 1x^2+2-0x^2+3+3x^2+x^2+7+4, expect: {} }
    - { do: submit, name: sa, expect: {} }
    - { do: submit, name: sb, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "0 0 1" }] } }
    - { do: typeMath, name: resp, value: 1x^2+2-0x^2+3+4x^2+7+4, expect: {} }
    - { do: submit, name: sa, expect: {} }
    - { do: submit, name: sb, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "0 0 1" }] } }
    - { do: typeMath, name: resp, value: 1x^2-0x^2+x^2+3x^2+16, expect: {} }
    - { do: submit, name: sa, expect: {} }
    - { do: submit, name: sb, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "0 0 1" }] } }
    - { do: typeMath, name: resp, value: 5x^2+16, expect: {} }
    - { do: submit, name: sa, expect: {} }
    - { do: submit, name: sb, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "0 0 1" }] } }
```

```yaml case
name: "symbolicEquality and simplifyOnCompare written on the when"
doenetML: |
    <mathInput name="resp"/><setup><math name="m">1x^2+2-0x^2+3+x^2+3x^2+7+4</math></setup>
    <answer name="sc"><award><when symbolicEquality simplifyOnCompare="numbersPreserveOrder">$resp=$m</when></award></answer>
    <p name="cr">$sc.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0" }] }
steps:
    - { do: typeMath, name: resp, value: x^2+5+x^2+3x^2+11, expect: {} }
    - { do: submit, name: sc, expect: { showsOf: [{ name: cr, shows: "1" }] } }
    - { do: typeMath, name: resp, value: 5x^2+16, expect: {} }
    - { do: submit, name: sc, expect: { showsOf: [{ name: cr, shows: "0" }] } }
expectedFailures:
    cells:
        ref: "#3710"
        reason: "a <when>'s symbolicEquality and simplifyOnCompare aren't read: errors beside it, and it compares numerically"
        fails:
            - "after step 4 (submit): cr shows"
            - 'unexpected error cells-unsupported-attribute at "<when symbolicEquality'
```

```yaml case
name: "simplifyOnCompare numbers combines numbers and puts terms in order, but doesn't combine like terms"
doenetML: |
    <mathInput name="resp"/><setup><math name="m">1x^2+2-0x^2+3+x^2+3x^2+7+4</math></setup><answer name="s"><award symbolicEquality simplifyOnCompare="numbers"><when>$resp=$m</when></award></answer><answer name="n"><award><when>$resp=$m</when></award></answer>
    <p name="cr">$s.creditAchieved $n.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0" }] }
steps:
    - { do: typeMath, name: resp, value: 1x^2+2-0x^2+3+x^2+3x^2+7+4, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: resp, value: x^2-0x^2+x^2+3x^2+16, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: resp, value: 7+1x^2-0x^2+3+3x^2+4+2+x^2, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: resp, value: 1x^2+2-0x^2+3+4x^2+7+4, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "0 1" }] } }
    - { do: typeMath, name: resp, value: 5x^2+16, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: { showsOf: [{ name: cr, shows: "0 1" }] } }
```

```yaml case
name: "simplifyOnCompare normalizeOrder only puts terms and factors in order, negative numbers included"
doenetML: |
    <mathInput name="resp"/><mathInput name="resp2"/><setup><math name="m">1x^2+2-0x^2+3+x^2+3x^2+7+4</math><math name="a">1</math><math name="m2">(x-$a)(x+$a)</math></setup><answer name="s"><award symbolicEquality simplifyOnCompare="normalizeOrder"><when>$resp=$m</when></award></answer><answer name="n"><award><when>$resp=$m</when></award></answer><answer name="s2"><award symbolicEquality simplifyOnCompare="normalizeOrder"><when>$resp2=$m2</when></award></answer><answer name="n2"><award><when>$resp2=$m2</when></award></answer>
    <p name="cr">$s.creditAchieved $n.creditAchieved $s2.creditAchieved $n2.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: 1x^2+2-0x^2+3+x^2+3x^2+7+4, expect: {} }
    - { do: typeMath, name: resp2, value: (x-1)(x+1), expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: 4-0x^2 +7+ (x^2)1+3+x^2+2+(x^2)3, expect: {} }
    - { do: typeMath, name: resp2, value: (x+1)(x-1), expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: 1x^2+2-0x^2+3+x^2+3x^2+11, expect: {} }
    - { do: typeMath, name: resp2, value: x^2-1, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 0 1" }] } }
    - { do: typeMath, name: resp, value: 1x^2+2+3+x^2+3x^2+7+4, expect: {} }
    - { do: typeMath, name: resp2, value: x^2-1, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 0 1" }] } }
    - { do: typeMath, name: resp, value: x^2+2-0x^2+3+x^2+3x^2+7+4, expect: {} }
    - { do: typeMath, name: resp2, value: x^2-1, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 0 1" }] } }
```

```yaml case
name: "simplifyOnCompare full simplifies both sides, without expanding unless expandOnCompare"
doenetML: |
    <mathInput name="resp"/><mathInput name="resp2"/><setup><math name="m">6x^2 -3x +8x-4 + (2x-3)(4-x)</math><math name="m2">(2x-3)(4-x) + sin(x)^2+cos(x)^2</math></setup><answer name="s"><award symbolicEquality simplifyOnCompare><when>$resp=$m</when></award></answer><answer name="n"><award><when>$resp=$m</when></award></answer><answer name="s2"><award symbolicEquality simplifyOnCompare expandOnCompare><when>$resp2=$m2</when></award></answer><answer name="n2"><award><when>$resp2=$m2</when></award></answer>
    <p name="cr">$s.creditAchieved $n.creditAchieved $s2.creditAchieved $n2.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: 6x^2 -3x +8x -4 + (2x-3)(4-x), expect: {} }
    - { do: typeMath, name: resp2, value: (2x-3)(4-x) + 1, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: 6x^2 +5x -4 + (2x-3)(4-x), expect: {} }
    - { do: typeMath, name: resp2, value: "-2x^2+11x-12 + 1", expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: "-4 + 6x^2 + (4-x)(-3+2x) + 5x", expect: {} }
    - { do: typeMath, name: resp2, value: "-2x^2+11x-11", expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: 6x^2 +5x -4 -2x^2+11x-12, expect: {} }
    - { do: typeMath, name: resp2, value: (2x-3)(4-x) + 2, expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 0 0" }] } }
    - { do: typeMath, name: resp, value: 4x^2 +16x -16, expect: {} }
    - { do: typeMath, name: resp2, value: (2x-3)(4-x), expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 0 0" }] } }
    - { do: typeMath, name: resp, value: (3x+4)(2x -1) + (2x-3)(4-x), expect: {} }
    - { do: typeMath, name: resp2, value: (2x-3)(4-x), expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 0 0" }] } }
```

```yaml case
name: "under symbolicEquality, a simplified math in the award is compared simplified, an exponential in either form"
doenetML: |
    <mathInput name="resp"/><mathInput name="resp2"/><setup><math name="expr">-3-4</math><math name='eAns'>-5 *e^(-t)</math><math name='expAns'>-5 *exp(-t)</math></setup><answer name="s"><award symbolicEquality><when>$resp=<math extend="$expr" simplify /></when></award></answer><answer name="n"><award><when>$resp=<math extend="$expr" simplify /></when></award></answer>
    <answer symbolicEquality simplifyOnCompare name="e"><award><when>$resp2=$eAns</when></award></answer>
    <answer symbolicEquality simplifyOnCompare name="x"><award><when>$resp2=$expAns</when></award></answer>
    <answer symbolicEquality simplifyOnCompare name="es"><award><when>$resp2=<math extend="$eAns" simplify /></when></award></answer>
    <answer symbolicEquality simplifyOnCompare name="xs"><award><when>$resp2=<math extend="$expAns" simplify /></when></award></answer>
    <p name="cr">$s.creditAchieved $n.creditAchieved $e.creditAchieved $x.creditAchieved $es.creditAchieved $xs.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: "-7", expect: {} }
    - { do: typeMath, name: resp2, value: "-5e^(-t)", expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: x, expect: {} }
    - { do: submit, name: es, expect: {} }
    - { do: submit, name: xs, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: "-3-4", expect: {} }
    - { do: typeMath, name: resp2, value: "-5/e^t", expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: x, expect: {} }
    - { do: submit, name: es, expect: {} }
    - { do: submit, name: xs, expect: { showsOf: [{ name: cr, shows: "0 1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: "-6", expect: {} }
    - { do: typeMath, name: resp2, value: 5e^(-t), expect: {} }
    - { do: submit, name: s, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: x, expect: {} }
    - { do: submit, name: es, expect: {} }
    - { do: submit, name: xs, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0" }] } }
```

```yaml case
name: "allowedErrorInNumbers is a part of each number, awards of decreasing credit allowing more, numeric or symbolic"
doenetML: |
    <answer name="r"><award allowedErrorInNumbers="0.00001" name="awr">(32x+c)^3</award><award copy="$awr" credit="0.8" allowedErrorInNumbers="0.0001"/><award copy="$awr" credit="0.6" allowedErrorInNumbers="0.001"/></answer><answer name="s"><award symbolicEquality allowedErrorInNumbers="0.00001" name="aws">(32x+c)^3</award><award copy="$aws" credit="0.8" allowedErrorInNumbers="0.0001"/><award copy="$aws" credit="0.6" allowedErrorInNumbers="0.001"/></answer>
    <p name="cr">$r.creditAchieved $s.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: r, value: (32x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: r, value: (32.04x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32.04x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: r, value: (32.01x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32.01x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0.6 0.6" } }
    - { do: typeMath, name: r, value: (32.001x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32.001x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0.8 0.8" } }
    - { do: typeMath, name: r, value: (32.0001x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32.0001x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: r, value: (31.9999x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (31.9999x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: r, value: (31.999x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (31.999x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0.8 0.8" } }
    - { do: typeMath, name: r, value: (31.99x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (31.99x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0.6 0.6" } }
    - { do: typeMath, name: r, value: (31.9x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (31.9x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0 0" } }
```

```yaml case
name: "allowedErrorIsAbsolute makes the allowed error an amount, numeric or symbolic"
doenetML: |
    <answer name="r"><award allowedErrorInNumbers="0.00001" allowedErrorIsAbsolute name="awr">(32x+c)^3</award><award copy="$awr" credit="0.8" allowedErrorInNumbers="0.0001"/><award copy="$awr" credit="0.6" allowedErrorInNumbers="0.001"/></answer><answer name="s"><award symbolicEquality allowedErrorInNumbers="0.00001" allowedErrorIsAbsolute name="aws">(32x+c)^3</award><award copy="$aws" credit="0.8" allowedErrorInNumbers="0.0001"/><award copy="$aws" credit="0.6" allowedErrorInNumbers="0.001"/></answer>
    <p name="cr">$r.creditAchieved $s.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: r, value: (32x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: r, value: (32.002x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32.002x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: r, value: (32.0005x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32.0005x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0.6 0.6" } }
    - { do: typeMath, name: r, value: (32.00005x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32.00005x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0.8 0.8" } }
    - { do: typeMath, name: r, value: (32.000005x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (32.000005x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: r, value: (31.999995x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (31.999995x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: r, value: (31.99995x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (31.99995x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0.8 0.8" } }
    - { do: typeMath, name: r, value: (31.9995x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (31.9995x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0.6 0.6" } }
    - { do: typeMath, name: r, value: (31.995x+c)^3, expect: {} }
    - { do: typeMath, name: s, value: (31.995x+c)^3, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 0 0" } }
```

```yaml case
name: "the numbers in an exponent match exactly unless includeErrorInNumberExponents"
doenetML: |
    <answer name="a"><award allowedErrorInNumbers="0.0001">10x^2-4</award></answer><answer name="b"><award allowedErrorInNumbers="0.0001" includeErrorInNumberExponents>10x^2-4</award></answer>
    <p name="cr">$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: a, value: 10x^2-4, expect: {} }
    - { do: typeMath, name: b, value: 10x^2-4, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: a, value: 10.002x^(2.0004)-4.0008, expect: {} }
    - { do: typeMath, name: b, value: 10.002x^(2.0004)-4.0008, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: a, value: 10.002x^(2.0002)-4.0008, expect: {} }
    - { do: typeMath, name: b, value: 10.002x^(2.0002)-4.0008, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: a, value: 10.001x^(2.00005)-4.0004, expect: {} }
    - { do: typeMath, name: b, value: 10.001x^(2.00005)-4.0004, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 1" } }
expectedFailures:
    js:
        ref: "#3744"
        reason: "compared numerically, 10.002 matches 10 within 0.0001 under includeErrorInNumberExponents, and an exponent of 2.00005 matches 2 without it"
        fails:
            - "after step 12 (submit): shows"
            - "after step 16 (submit): shows"
    cells:
        ref: "#3744"
        reason: "compared numerically, 10.002 matches 10 within 0.0001 under includeErrorInNumberExponents, and an exponent of 2.00005 matches 2 without it"
        fails:
            - "after step 12 (submit): shows"
            - "after step 16 (submit): shows"
```

```yaml case
name: "under symbolicEquality too, the numbers in an exponent match exactly unless includeErrorInNumberExponents"
doenetML: |
    <answer name="a"><award symbolicEquality allowedErrorInNumbers="0.0001">10x^2-4</award></answer><answer name="b"><award symbolicEquality allowedErrorInNumbers="0.0001" includeErrorInNumberExponents>10x^2-4</award></answer>
    <p name="cr">$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: a, value: 10x^2-4, expect: {} }
    - { do: typeMath, name: b, value: 10x^2-4, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: a, value: 10x^(2.0004)-4, expect: {} }
    - { do: typeMath, name: b, value: 10x^(2.0004)-4, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: a, value: 10x^(2.0001)-4, expect: {} }
    - { do: typeMath, name: b, value: 10x^(2.0001)-4, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 1" } }
    - { do: typeMath, name: a, value: 10.0002x^2-4.00008, expect: {} }
    - { do: typeMath, name: b, value: 10.0002x^2-4.00008, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1 1" } }
```

```yaml case
name: "settings written on the answer pass to its awards, each award's allowed error its own, relative or absolute"
doenetML: |
    <answer name="r" symbolicEquality simplifyOnCompare><award allowedErrorInNumbers="0.0000001" name="awr">10000 e^(7x^2/(0.00003-y))</award><award copy="$awr" credit="0.8" allowedErrorInNumbers="0.000001"/><award copy="$awr" credit="0.6" allowedErrorInNumbers="0.00001"/></answer>
    <answer name="a" symbolicEquality allowedErrorIsAbsolute simplifyOnCompare><award allowedErrorInNumbers="0.0000001" name="awa">10000 e^(7x^2/(0.00003-y))</award><award copy="$awa" credit="0.8" allowedErrorInNumbers="0.000001"/><award copy="$awa" credit="0.6" allowedErrorInNumbers="0.00001"/></answer>
    <p name="cr">$r.creditAchieved $a.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: r, value: 10000 e^(7x^2/(0.00003-y)), expect: {} }
    - { do: typeMath, name: a, value: 10000 e^(7x^2/(0.00003-y)), expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: r, value: 9999 e^(7x^2/(0.00003-y)), expect: {} }
    - { do: typeMath, name: a, value: 9999 e^(7x^2/(0.00003-y)), expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: r, value: 10000 e^(7.0001x^2/(0.00003-y)), expect: {} }
    - { do: typeMath, name: a, value: 10000 e^(7.0001x^2/(0.00003-y)), expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: r, value: 9999.91 e^(7.00005x^2/(0.0000300002-y)), expect: {} }
    - { do: typeMath, name: a, value: 9999.91 e^(7.00005x^2/(0.0000300002-y)), expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 0.6 0" } }
    - { do: typeMath, name: r, value: 9999.991 e^(7.000005x^2/(0.00003000002-y)), expect: {} }
    - { do: typeMath, name: a, value: 9999.991 e^(7.000005x^2/(0.00003000002-y)), expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 0.8 0" } }
    - { do: typeMath, name: r, value: 9999.9991 e^(7.0000005x^2/(0.000030000002-y)), expect: {} }
    - { do: typeMath, name: a, value: 9999.9991 e^(7.0000005x^2/(0.000030000002-y)), expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 1 0" } }
    - { do: typeMath, name: r, value: 9999.999991 e^(7.000005x^2/(0.000032-y)), expect: {} }
    - { do: typeMath, name: a, value: 9999.999991 e^(7.000005x^2/(0.000032-y)), expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 0 0.6" } }
    - { do: typeMath, name: r, value: 9999.9999991 e^(7.0000005x^2/(0.0000302-y)), expect: {} }
    - { do: typeMath, name: a, value: 9999.9999991 e^(7.0000005x^2/(0.0000302-y)), expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 0 0.8" } }
    - { do: typeMath, name: r, value: 9999.99999991 e^(7.00000005x^2/(0.00003002-y)), expect: {} }
    - { do: typeMath, name: a, value: 9999.99999991 e^(7.00000005x^2/(0.00003002-y)), expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 0 1" } }
```

```yaml case
name: "under symbolicEquality with an allowed error, numbers may be rounded but not reordered or evaluated"
doenetML: |
    <answer name="a" symbolicEquality allowedErrorInNumbers="0.001">2.15234262pi+e*25.602348230</answer>
    <p name="cr">$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: a, value: "2.15234262π+e 25.602348230", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: a, value: "π 2.15234262+e*25.602348230", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: a, value: "e 25.602348230 + 2.15234262π", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: a, value: ".35618172248981", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: a, value: "2.16π+e 25.602348230", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: a, value: "2.15234262π+2.73 25.602348230", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: a, value: 2.152 3.142+2.718 25.6, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
```

```yaml case
name: "with an allowed error, simplifyOnCompare evaluates numbers: keeping the order, putting it in order, or simplifying fully"
doenetML: |
    <answer name="p" symbolicEquality allowedErrorInNumbers="0.001" simplifyOnCompare="numbersPreserveOrder">(2pi+1x+4x+pi+6)^3</answer><answer name="n" symbolicEquality allowedErrorInNumbers="0.001" simplifyOnCompare="numbers">(2pi+1x+4x+pi+6)^3</answer><answer name="f" symbolicEquality allowedErrorInNumbers="0.001" simplifyOnCompare>(2pi+1x+4x+pi+6)^3</answer>
    <p name="cr">$p.creditAchieved $n.creditAchieved $f.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0" }
steps:
    - { do: typeMath, name: p, value: "(2π+1x+4x+π+6)^3", expect: {} }
    - { do: typeMath, name: n, value: "(2π+1x+4x+π+6)^3", expect: {} }
    - { do: typeMath, name: f, value: "(2π+1x+4x+π+6)^3", expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] 1 1 1" } }
    - { do: typeMath, name: p, value: "(2π+π+1x+x*4+6)^3", expect: {} }
    - { do: typeMath, name: n, value: "(2π+π+1x+x*4+6)^3", expect: {} }
    - { do: typeMath, name: f, value: "(2π+π+1x+x*4+6)^3", expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] 0 1 1" } }
    - { do: typeMath, name: p, value: "(2π+5x+π+6)^3", expect: {} }
    - { do: typeMath, name: n, value: "(2π+5x+π+6)^3", expect: {} }
    - { do: typeMath, name: f, value: "(2π+5x+π+6)^3", expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] 0 0 1" } }
    - { do: typeMath, name: p, value: (6.28318+x+4x+9.14159)^3, expect: {} }
    - { do: typeMath, name: n, value: (6.28318+x+4x+9.14159)^3, expect: {} }
    - { do: typeMath, name: f, value: (6.28318+x+4x+9.14159)^3, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] 1 1 1" } }
    - { do: typeMath, name: p, value: (6.28318+x+4x+9.13)^3, expect: {} }
    - { do: typeMath, name: n, value: (6.28318+x+4x+9.13)^3, expect: {} }
    - { do: typeMath, name: f, value: (6.28318+x+4x+9.13)^3, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] 0 1 1" } }
    - { do: typeMath, name: p, value: (x+15.42478+4x)^3, expect: {} }
    - { do: typeMath, name: n, value: (x+15.42478+4x)^3, expect: {} }
    - { do: typeMath, name: f, value: (x+15.42478+4x)^3, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] 0 1 1" } }
    - { do: typeMath, name: p, value: (x+15.4+4x)^3, expect: {} }
    - { do: typeMath, name: n, value: (x+15.4+4x)^3, expect: {} }
    - { do: typeMath, name: f, value: (x+15.4+4x)^3, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] 0 0 0" } }
expectedFailures:
    cells:
        ref: "#3712"
        reason: "simplifyOnCompare isn't applied to an award's content compared with the response: only the response as written earns credit"
        fails:
            - "after step 12 (submit): shows"
            - "after step 18 (submit): shows"
            - "after step 24 (submit): shows"
            - "after step 30 (submit): shows"
            - "after step 36 (submit): shows"
```

```yaml case
name: unorderedCompare written on an award passes to its when, with matchPartial or without
doenetML: |
    <mathInput name="resp"/>
    <answer name="ansP"><award matchPartial><when>$resp = (1,2,3)</when></award></answer>
    <answer name="ansPEP"><award matchPartial matchByExactPositions><when>$resp = (1,2,3)</when></award></answer>
    <answer name="ansPU"><award matchPartial unorderedCompare><when>$resp = (1,2,3)</when></award></answer>
    <answer name="ansS"><award><when>$resp = (1,2,3)</when></award></answer>
    <answer name="ansU"><award unorderedCompare><when>$resp = (1,2,3)</when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansPEP.creditAchieved $ansPU.creditAchieved $ansS.creditAchieved $ansU.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: "(1,2,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: "(1,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 0.667 0 0" }] } }
    - { do: typeMath, name: resp, value: (2), expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.333 0 0" }] } }
    - { do: typeMath, name: resp, value: "(1,2,a,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.75 0.5 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "(3,1,2)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "(3,2,1)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0.333 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "(3,2,1,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.5 0.25 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "(3,1,1)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.667 0 0" }] } }
```

```yaml case
name: unorderedCompare written on the answer passes to its awards' whens
doenetML: |
    <mathInput name="resp"/>
    <answer name="ansP"><award matchPartial><when>$resp = <math>(1,2,3)</math></when></award></answer>
    <answer name="ansPEP"><award matchPartial matchByExactPositions><when>$resp = <math>(1,2,3)</math></when></award></answer>
    <answer name="ansPU" unorderedCompare><award matchPartial><when>$resp = <math>(1,2,3)</math></when></award></answer>
    <answer name="ansS"><award><when>$resp = <math>(1,2,3)</math></when></award></answer>
    <answer name="ansU" unorderedCompare><award><when>$resp = <math>(1,2,3)</math></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansPEP.creditAchieved $ansPU.creditAchieved $ansS.creditAchieved $ansU.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: "(1,2,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: "(1,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 0.667 0 0" }] } }
    - { do: typeMath, name: resp, value: (2), expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.333 0 0" }] } }
    - { do: typeMath, name: resp, value: "(1,2,a,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.75 0.5 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "(3,1,2)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "(3,2,1)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0.333 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "(3,2,1,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.5 0.25 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "(3,1,1)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.667 0 0" }] } }
```

```yaml case
principle: answer.match-partial
name: "a when inside a when takes its own settings: matchPartial passes in unless it says false, and only the outer award's matchPartial gives partial credit"
doenetML: |
    <mathInput name="m1"/><mathInput name="m2"/>
    <answer name="ansW"><award matchPartial><when>$m1 = (1,2) and <when unorderedCompare>$m2 = (3,4)</when></when></award></answer>
    <answer name="ansF"><award matchPartial><when>$m1 = (1,2) and <when unorderedCompare matchPartial="false">$m2 = (3,4)</when></when></award></answer>
    <answer name="ansN"><award><when>$m1 = (1,2) and <when unorderedCompare matchPartial>$m2 = (3,4)</when></when></award></answer>
    <p name="cr">$ansW.creditAchieved $ansF.creditAchieved $ansN.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0" }] }
steps:
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansW, expect: {} }
    - { do: submit, name: ansF, expect: {} }
    - { do: submit, name: ansN, expect: { showsOf: [{ name: cr, shows: "1 1 1" }] } }
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansW, expect: {} }
    - { do: submit, name: ansF, expect: {} }
    - { do: submit, name: ansN, expect: { showsOf: [{ name: cr, shows: "0.75 0.75 0" }] } }
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "3", expect: {} }
    - { do: submit, name: ansW, expect: {} }
    - { do: submit, name: ansF, expect: {} }
    - { do: submit, name: ansN, expect: { showsOf: [{ name: cr, shows: "0.5 0.25 0" }] } }
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansW, expect: {} }
    - { do: submit, name: ansF, expect: {} }
    - { do: submit, name: ansN, expect: { showsOf: [{ name: cr, shows: "0.75 0.75 0" }] } }
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansW, expect: {} }
    - { do: submit, name: ansF, expect: {} }
    - { do: submit, name: ansN, expect: { showsOf: [{ name: cr, shows: "1 1 1" }] } }
expectedFailures:
    cells:
        ref: "#3667"
        reason: "a <when> inside a <when> is refused (a <when> outside an <award>)"
        fails:
            - 'unexpected error cells-unsupported at "<when unorderedCompare>$m2 = (3,4)</when>"'
            - 'unexpected error cells-unsupported at "<when unorderedCompare matchPartial=\"false\">$m2 = (3,'
            - 'unexpected error cells-unsupported at "<when unorderedCompare matchPartial>$m2 = (3,4)</when>"'
            - "after step 5 (submit): cr shows"
            - "after step 10 (submit): cr shows"
            - "after step 15 (submit): cr shows"
            - "after step 20 (submit): cr shows"
            - "after step 25 (submit): cr shows"
```

```yaml case
principle: answer.match-partial
name: unorderedCompare="false" on a when compares in order, even a math written unordered
doenetML: |
    <mathInput name="m1"/><mathInput name="m2"/>
    <answer name="ansP"><award matchPartial><when unorderedCompare="false">$m1 = (1,2) and $m2 = <math unordered>(3,4)</math></when></award></answer>
    <answer name="ansS"><award><when unorderedCompare="false">$m1 = (1,2) and $m2 = <math unordered>(3,4)</math></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansS.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0" }] }
steps:
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0" }] } }
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "3", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.5 0" }] } }
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.5 0" }] } }
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0" }] } }
expectedFailures:
    cells:
        ref: "#3710"
        reason: "unorderedCompare isn't read on a <when>, so the comparison stays as the math says"
        fails:
            - 'unexpected error cells-unsupported-attribute at "<when unorderedCompare=\"false\">$m1 = (1,2) and $m2 = '
            - "after step 16 (submit): cr shows"
            - "after step 20 (submit): cr shows"
```

```yaml case
principle: answer.match-partial
name: an inner when that says unorderedCompare compares in any order, though the outer when says false
doenetML: |
    <mathInput name="m1"/><mathInput name="m2"/>
    <answer name="ansP"><award matchPartial><when unorderedCompare="false">$m1 = (1,2) and <when unorderedCompare>$m2 = (3,4)</when></when></award></answer>
    <answer name="ansS"><award><when unorderedCompare="false">$m1 = (1,2) and <when unorderedCompare>$m2 = (3,4)</when></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansS.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0" }] }
steps:
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0" }] } }
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0" }] } }
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
expectedFailures:
    cells:
        ref: "#3667"
        reason: "a <when> inside a <when> is refused, and unorderedCompare isn't read on a <when> (#3710)"
        fails:
            - 'unexpected error cells-unsupported-attribute at "<when unorderedCompare=\"false\">$m1 = (1,2) and <when '
            - 'unexpected error cells-unsupported at "<when unorderedCompare>$m2 = (3,4)</when>"'
            - "after step 4 (submit): cr shows"
            - "after step 8 (submit): cr shows"
            - "after step 12 (submit): cr shows"
            - "after step 16 (submit): cr shows"
```

### answer.match-partial: `matchPartial` gives credit for the part of a response that matches

**Statement.** With `matchPartial`, written on the answer, an award or the award's `<when>`
(answer.compare-settings), an award that a response doesn't match whole credits the part of it that
matches, times the award's `credit`:

- **A tuple, an array or a list** earns the number of entries matched in order, over the larger of
  the two counts: against `(1,2,3)`, `(1,3)` earns 2/3, `(1,2,a,3)` 3/4 and `(3,2,1,3)` 1/2. With
  `matchByExactPositions` only an entry in its own place counts (`(1,3)` earns 1/3, `(3,1,2)`
  nothing). Against an `unordered` value, or with `unorderedCompare`, order doesn't count
  (`(3,2,1,3)` earns 3/4). A tuple doesn't match an array or a list in part. Several inputs
  compared as a list in a `<when>` (of maths, texts or booleans) earn credit the same way, and with
  an allowed error each entry is compared with it (`boolean.allowed-error`).
- **A set** earns the number of its distinct elements matched, over the larger count
  (`{3,a,2,1}` earns 3/4 of `{1,2,3}`, `{2,1}` 2/3); a lone value earns nothing against a set
  (ANSWERS-1.6).
- **An interval** earns half for each end it matches when its brackets are the interval's (`(3,2)`
  earns 1/2 of `(1,2)`); one with other brackets, one whose ends are the award's swapped (`[2,1)`
  against `[1,2)`), and a lone number earn nothing.
- **A list of tuples, vectors or intervals** earns the part of its entries matched, each entry
  compared whole: partial credit and `unorderedCompare` don't reach inside an entry.
- **Conditions joined with `and`** earn the mean of their parts' credit, each part its own partial
  credit. A `<when>` inside the condition takes the outer `matchPartial` unless it says
  `matchPartial="false"`, which makes its part all or nothing, as a `<boolean>` there is. A
  `matchPartial` written only on an inner `<when>` gives no partial credit.


```yaml case
name: a condition joined with and earns credit for each part that holds, times the award's credit
doenetML: |
    <p><mathInput name="mi"/> <textInput name="ti"/></p>
    <answer name="a"><award matchPartial><when>$mi > 1 and $ti = hello</when></award></answer>
    <answer name="b" matchPartial><award><when>$mi > 1 and $ti = hello</when></award></answer>
    <answer name="c"><award><when>$mi > 1 and $ti = hello</when></award></answer>
    <answer name="d"><award matchPartial credit="0.5"><when>$mi > 1 and $ti = hello</when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[] [] [answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[2] [] [answer] [answer] [answer] [answer] 0.5 0.5 0 0.25" } }
    - { do: typeText, name: ti, value: hello, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[2] [hello] [answer] [answer] [answer] [answer] 1 1 1 0.5" } }
    - { do: typeMath, name: mi, value: "0", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[0] [hello] [answer] [answer] [answer] [answer] 0.5 0.5 0 0.25" } }
    - { do: typeText, name: ti, value: bye, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[0] [bye] [answer] [answer] [answer] [answer] 0 0 0 0" } }
```

```yaml case
name: "with an allowed error, matchPartial credits each entry of a tuple that matches, in order unless the content is unordered"
doenetML: |
    <answer name="o" allowedErrorInNumbers="0.001" matchPartial>((32x+c)^3, 42)</answer><answer name="u" allowedErrorInNumbers="0.001" matchPartial><math unordered>((32x+c)^3, 42)</math></answer>
    <p name="cr">$o.creditAchieved $u.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: o, value: "((32x+c)^3, 42)", expect: {} }
    - { do: typeMath, name: u, value: "((32x+c)^3, 42)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: o, value: "((32.04x+c)^3, 42)", expect: {} }
    - { do: typeMath, name: u, value: "((32.04x+c)^3, 42)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: o, value: "((32.04x+c)^3, 42.3)", expect: {} }
    - { do: typeMath, name: u, value: "((32.04x+c)^3, 42.3)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: o, value: "((32.01x+c)^3, 42.3)", expect: {} }
    - { do: typeMath, name: u, value: "((32.01x+c)^3, 42.3)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: o, value: "((32.01x+c)^3, 42.03)", expect: {} }
    - { do: typeMath, name: u, value: "((32.01x+c)^3, 42.03)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: o, value: "(42, (32x+c)^3)", expect: {} }
    - { do: typeMath, name: u, value: "(42, (32x+c)^3)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 0.5 1" } }
    - { do: typeMath, name: o, value: "(42.3, (32.04x+c)^3)", expect: {} }
    - { do: typeMath, name: u, value: "(42.3, (32.04x+c)^3)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: typeMath, name: o, value: "(42.03, (32.01x+c)^3)", expect: {} }
    - { do: typeMath, name: u, value: "(42.03, (32.01x+c)^3)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 0.5 1" } }
expectedFailures:
    cells:
        ref: "#3713"
        reason: "a <math unordered> as an answer's content is compared in order"
        fails:
            - "after step 24 (submit): shows"
            - "after step 32 (submit): shows"
```

```yaml case
name: "with an allowed error, matchPartial credits each entry of a list that matches, in order unless a list is unordered"
doenetML: |
    <mathInput name="mi1"/><mathInput name="mi2"/>
    <answer name="o" matchPartial allowedErrorInNumbers="0.001"><award><when><list>$mi1 $mi2</list> = <list>(32x+c)^3 42</list></when></award></answer>
    <answer name="u" matchPartial allowedErrorInNumbers="0.001"><award><when><list>$mi1 $mi2</list> = <list unordered>(32x+c)^3 42</list></when></award></answer>
    <p name="cr">$o.creditAchieved $u.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0" }] }
steps:
    - { do: typeMath, name: mi1, value: (32x+c)^3, expect: {} }
    - { do: typeMath, name: mi2, value: "42", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: mi1, value: (32.04x+c)^3, expect: {} }
    - { do: typeMath, name: mi2, value: "42", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "0.5 0.5" }] } }
    - { do: typeMath, name: mi1, value: (32.04x+c)^3, expect: {} }
    - { do: typeMath, name: mi2, value: "42.3", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "0 0" }] } }
    - { do: typeMath, name: mi1, value: (32.01x+c)^3, expect: {} }
    - { do: typeMath, name: mi2, value: "42.3", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "0.5 0.5" }] } }
    - { do: typeMath, name: mi1, value: (32.01x+c)^3, expect: {} }
    - { do: typeMath, name: mi2, value: "42.03", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: mi1, value: "42", expect: {} }
    - { do: typeMath, name: mi2, value: (32x+c)^3, expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "0.5 1" }] } }
    - { do: typeMath, name: mi1, value: "42.3", expect: {} }
    - { do: typeMath, name: mi2, value: (32.04x+c)^3, expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "0 0" }] } }
    - { do: typeMath, name: mi1, value: "42.03", expect: {} }
    - { do: typeMath, name: mi2, value: (32.01x+c)^3, expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "0.5 1" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> inside a <when> is cells-unsupported"
        fails:
            - "after the load: cr shows"
            - 'unexpected error cells-unsupported at "<answer name=\"o\" matchPartial'
            - 'unexpected error cells-unsupported at "<answer name=\"u\" matchPartial'
            - "after step 3 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: a tuple earns the part of its entries matched in order, or in any order when unordered, or in place with matchByExactPositions
doenetML: |
    <setup><math name="ordered">(1,2,3)</math><math name="unordered" unordered>(1,2,3)</math></setup>
    <mathInput name="resp"/>
    <answer name="ansP"><award matchPartial><when>$resp = $ordered</when></award></answer>
    <answer name="ansPEP"><award matchPartial matchByExactPositions><when>$resp = $ordered</when></award></answer>
    <answer name="ansPU"><award matchPartial><when>$resp = $unordered</when></award></answer>
    <answer name="ansS"><award><when>$resp = $ordered</when></award></answer>
    <answer name="ansU"><award><when>$resp = $unordered</when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansPEP.creditAchieved $ansPU.creditAchieved $ansS.creditAchieved $ansU.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: "(1,2,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: "(1,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 0.667 0 0" }] } }
    - { do: typeMath, name: resp, value: (2), expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.333 0 0" }] } }
    - { do: typeMath, name: resp, value: "(1,2,a,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.75 0.5 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "(3,1,2)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "(3,2,1)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0.333 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "(3,2,1,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.5 0.25 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "(3,1,1)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.667 0 0" }] } }
    - { do: typeMath, name: resp, value: "[1,2,3]", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] } }
```

```yaml case
name: an array earns credit as a tuple does
doenetML: |
    <setup><math name="ordered">[1,2,3]</math><math name="unordered" unordered>[1,2,3]</math></setup>
    <mathInput name="resp"/>
    <answer name="ansP"><award matchPartial><when>$resp = $ordered</when></award></answer>
    <answer name="ansPEP"><award matchPartial matchByExactPositions><when>$resp = $ordered</when></award></answer>
    <answer name="ansPU"><award matchPartial><when>$resp = $unordered</when></award></answer>
    <answer name="ansS"><award><when>$resp = $ordered</when></award></answer>
    <answer name="ansU"><award><when>$resp = $unordered</when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansPEP.creditAchieved $ansPU.creditAchieved $ansS.creditAchieved $ansU.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: "[1,2,3]", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: "[1,3]", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 0.667 0 0" }] } }
    - { do: typeMath, name: resp, value: "[2]", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.333 0 0" }] } }
    - { do: typeMath, name: resp, value: "[1,2,a,3]", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.75 0.5 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "[3,1,2]", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "[3,2,1]", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0.333 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "[3,2,1,3]", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.5 0.25 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "[3,1,1]", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.667 0 0" }] } }
    - { do: typeMath, name: resp, value: "(1,2,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] } }
```

```yaml case
name: a list earns credit as a tuple does
doenetML: |
    <setup><list name="ordered">1,2,3</list><list name="unordered" unordered>1,2,3</list></setup>
    <mathInput list name="resp"/>
    <answer name="ansP"><award matchPartial><when>$resp = $ordered</when></award></answer>
    <answer name="ansPEP"><award matchPartial matchByExactPositions><when>$resp = $ordered</when></award></answer>
    <answer name="ansPU"><award matchPartial><when>$resp = $unordered</when></award></answer>
    <answer name="ansS"><award><when>$resp = $ordered</when></award></answer>
    <answer name="ansU"><award><when>$resp = $unordered</when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansPEP.creditAchieved $ansPU.creditAchieved $ansS.creditAchieved $ansU.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: "1,2,3", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1" }] } }
    - { do: typeMath, name: resp, value: "1,3", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 0.667 0 0" }] } }
    - { do: typeMath, name: resp, value: "2", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.333 0 0" }] } }
    - { do: typeMath, name: resp, value: "1,2,a,3", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.75 0.5 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "3,1,2", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "3,2,1", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0.333 1 0 1" }] } }
    - { do: typeMath, name: resp, value: "3,2,1,3", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.5 0.25 0.75 0 0" }] } }
    - { do: typeMath, name: resp, value: "3,1,1", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.667 0 0" }] } }
    - { do: typeMath, name: resp, value: "(1,2,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> referenced or written in a <when> is refused, so the answers are errors"
        fails:
            - "after the load: cr shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ansP\"><award matchPartial><when>$resp ='
            - 'unexpected error cells-bad-math at "<when>$resp = $ordered</when>"'
            - 'unexpected error cells-unsupported at "<answer name=\"ansPEP\"><award matchPartial '
            - 'unexpected error cells-unsupported at "<answer name=\"ansPU\"><award matchPartial><when>$resp '
            - 'unexpected error cells-bad-math at "<when>$resp = $unordered</when>"'
            - 'unexpected error cells-unsupported at "<answer name=\"ansS\"><award><when>$resp = $ordered</'
            - 'unexpected error cells-unsupported at "<answer name=\"ansU\"><award><when>$resp = $unordered</'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
principle: ANSWERS-1.6
name: a set earns the part of its distinct elements matched, a lone value nothing
doenetML: |
    <answer name="p0"><mathInput name="mp0" prefill="{1,2,3}"/><award matchPartial><when>$mp0 = {1,2,3}</when></award></answer>
    <answer name="s0"><mathInput name="ms0" prefill="{1,2,3}"/><award><when>$ms0 = {1,2,3}</when></award></answer>
    <answer name="p1"><mathInput name="mp1" prefill="{3,2,1}"/><award matchPartial><when>$mp1 = {1,2,3}</when></award></answer>
    <answer name="s1"><mathInput name="ms1" prefill="{3,2,1}"/><award><when>$ms1 = {1,2,3}</when></award></answer>
    <answer name="p2"><mathInput name="mp2" prefill="{3,a,2,1}"/><award matchPartial><when>$mp2 = {1,2,3}</when></award></answer>
    <answer name="s2"><mathInput name="ms2" prefill="{3,a,2,1}"/><award><when>$ms2 = {1,2,3}</when></award></answer>
    <answer name="p3"><mathInput name="mp3" prefill="{3,a,2,b,1}"/><award matchPartial><when>$mp3 = {1,2,3}</when></award></answer>
    <answer name="s3"><mathInput name="ms3" prefill="{3,a,2,b,1}"/><award><when>$ms3 = {1,2,3}</when></award></answer>
    <answer name="p4"><mathInput name="mp4" prefill="{3,2,3,1,1}"/><award matchPartial><when>$mp4 = {1,2,3}</when></award></answer>
    <answer name="s4"><mathInput name="ms4" prefill="{3,2,3,1,1}"/><award><when>$ms4 = {1,2,3}</when></award></answer>
    <answer name="p5"><mathInput name="mp5" prefill="{3,2,3,a,1,1}"/><award matchPartial><when>$mp5 = {1,2,3}</when></award></answer>
    <answer name="s5"><mathInput name="ms5" prefill="{3,2,3,a,1,1}"/><award><when>$ms5 = {1,2,3}</when></award></answer>
    <answer name="p6"><mathInput name="mp6" prefill="3"/><award matchPartial><when>$mp6 = {1,2,3}</when></award></answer>
    <answer name="s6"><mathInput name="ms6" prefill="3"/><award><when>$ms6 = {1,2,3}</when></award></answer>
    <answer name="p7"><mathInput name="mp7" prefill="{2,1}"/><award matchPartial><when>$mp7 = {1,2,3}</when></award></answer>
    <answer name="s7"><mathInput name="ms7" prefill="{2,1}"/><award><when>$ms7 = {1,2,3}</when></award></answer>
    <p name="cr">$p0.creditAchieved $s0.creditAchieved $p1.creditAchieved $s1.creditAchieved $p2.creditAchieved $s2.creditAchieved $p3.creditAchieved $s3.creditAchieved $p4.creditAchieved $s4.creditAchieved $p5.creditAchieved $s5.creditAchieved $p6.creditAchieved $s6.creditAchieved $p7.creditAchieved $s7.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0" }] }
steps:
    - { do: submit, name: p0, expect: {} }
    - { do: submit, name: s0, expect: {} }
    - { do: submit, name: p1, expect: {} }
    - { do: submit, name: s1, expect: {} }
    - { do: submit, name: p2, expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: p3, expect: {} }
    - { do: submit, name: s3, expect: {} }
    - { do: submit, name: p4, expect: {} }
    - { do: submit, name: s4, expect: {} }
    - { do: submit, name: p5, expect: {} }
    - { do: submit, name: s5, expect: {} }
    - { do: submit, name: p6, expect: {} }
    - { do: submit, name: s6, expect: {} }
    - { do: submit, name: p7, expect: {} }
    - { do: submit, name: s7, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 0.75 0 0.6 0 1 1 0.75 0 0 0 0.667 0" }] } }
```

```yaml case
name: an interval earns half for each end it matches, its brackets the same
doenetML: |
    <mathInput name="resp"/>
    <answer name="OP"><award matchPartial><when>$resp = <math createIntervals>(1,2)</math></when></award></answer>
    <answer name="OS"><award><when>$resp = <math createIntervals>(1,2)</math></when></award></answer>
    <answer name="CP"><award matchPartial><when>$resp = <math createIntervals>[1,2]</math></when></award></answer>
    <answer name="CS"><award><when>$resp = <math createIntervals>[1,2]</math></when></award></answer>
    <answer name="LP"><award matchPartial><when>$resp = <math>(1,2]</math></when></award></answer>
    <answer name="LS"><award><when>$resp = <math>(1,2]</math></when></award></answer>
    <answer name="RP"><award matchPartial><when>$resp = <math>[1,2)</math></when></award></answer>
    <answer name="RS"><award><when>$resp = <math>[1,2)</math></when></award></answer>
    <p name="cr">$OP.creditAchieved $OS.creditAchieved $CP.creditAchieved $CS.creditAchieved $LP.creditAchieved $LS.creditAchieved $RP.creditAchieved $RS.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: resp, value: "(1,2)", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "1 1 0 0 0 0 0 0" }] } }
    - { do: typeMath, name: resp, value: "(3,2)", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0.5 0 0 0 0 0 0 0" }] } }
    - { do: typeMath, name: resp, value: "[1,2]", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0 0 1 1 0 0 0 0" }] } }
    - { do: typeMath, name: resp, value: "[1,3]", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0 0 0.5 0 0 0 0 0" }] } }
    - { do: typeMath, name: resp, value: "[2,1]", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0 0" }] } }
    - { do: typeMath, name: resp, value: "(1,2]", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 1 1 0 0" }] } }
    - { do: typeMath, name: resp, value: "(1,3]", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0.5 0 0 0" }] } }
    - { do: typeMath, name: resp, value: "(2,1]", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0 0" }] } }
    - { do: typeMath, name: resp, value: "[1,2)", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 1 1" }] } }
    - { do: typeMath, name: resp, value: "[1,3)", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0.5 0" }] } }
    - { do: typeMath, name: resp, value: "1", expect: {} }
    - { do: submit, name: OP, expect: {} }
    - { do: submit, name: OS, expect: {} }
    - { do: submit, name: CP, expect: {} }
    - { do: submit, name: CS, expect: {} }
    - { do: submit, name: LP, expect: {} }
    - { do: submit, name: LS, expect: {} }
    - { do: submit, name: RP, expect: {} }
    - { do: submit, name: RS, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0 0" }] } }
expectedFailures:
    cells:
        ref: "#3711"
        reason: "a lone number typed earns half credit against an open interval under matchPartial"
        fails:
            - "after step 99 (submit): cr shows"
```

```yaml case
name: an interval with its ends swapped earns nothing
doenetML: |
    <mathInput name="resp"/>
    <answer name="a"><award matchPartial><when>$resp = <math>[1,2)</math></when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: typeMath, name: resp, value: "[1,3)", expect: {} }
    - { do: submit, name: a, expect: { shows: "[[1,3)] [answer] 0.5" } }
    - { do: typeMath, name: resp, value: "[2,1)", expect: {} }
    - { do: submit, name: a, expect: { shows: "[[2,1)] [answer] 0" } }
```

```yaml case
name: several math inputs compared as a list earn credit as a list does
doenetML: |
    <mathInput name="x"/><mathInput name="y"/><mathInput name="z"/>
    <answer name="ansP"><award><when matchPartial><list>$x, $y, $z</list> = <list>x, y, z</list></when></award></answer>
    <answer name="ansPEP"><award><when matchPartial matchByExactPositions><list>$x, $y, $z</list> = <list>x, y, z</list></when></award></answer>
    <answer name="ansPU"><award><when matchPartial><list unordered>$x, $y, $z</list> = <list>x, y, z</list></when></award></answer>
    <answer name="ansS"><award><when><list>$x, $y, $z</list> = <list>x, y, z</list></when></award></answer>
    <answer name="ansU"><award><when><list unordered>$x, $y, $z</list> = <list>x, y, z</list></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansPEP.creditAchieved $ansPU.creditAchieved $ansS.creditAchieved $ansU.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: x, value: x, expect: {} }
    - { do: typeMath, name: y, value: y, expect: {} }
    - { do: typeMath, name: z, value: z, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1" }] } }
    - { do: typeMath, name: x, value: x, expect: {} }
    - { do: typeMath, name: y, value: z, expect: {} }
    - { do: typeMath, name: z, value: "", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 0.667 0 0" }] } }
    - { do: typeMath, name: x, value: z, expect: {} }
    - { do: typeMath, name: y, value: x, expect: {} }
    - { do: typeMath, name: z, value: y, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0 1 0 1" }] } }
    - { do: typeMath, name: x, value: z, expect: {} }
    - { do: typeMath, name: y, value: y, expect: {} }
    - { do: typeMath, name: z, value: x, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0.333 1 0 1" }] } }
    - { do: typeMath, name: x, value: z, expect: {} }
    - { do: typeMath, name: y, value: x, expect: {} }
    - { do: typeMath, name: z, value: x, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.667 0 0" }] } }
    - { do: typeMath, name: x, value: x, expect: {} }
    - { do: typeMath, name: y, value: x, expect: {} }
    - { do: typeMath, name: z, value: y, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 0.667 0 0" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> referenced or written in a <when> is refused, so the answers are errors"
        fails:
            - "after the load: cr shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ansP\"><award><when matchPartial><list>$'
            - 'unexpected error cells-unsupported at "<answer name=\"ansPEP\"><award><when matchPartial '
            - 'unexpected error cells-unsupported at "<answer name=\"ansPU\"><award><when matchPartial><list '
            - 'unexpected error cells-unsupported at "<answer name=\"ansS\"><award><when><list>$x, $y, $z</'
            - 'unexpected error cells-unsupported at "<answer name=\"ansU\"><award><when><list unordered>$x, '
            - "after step 4 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
name: several text inputs compared as a list of texts earn credit the same way
doenetML: |
    <textInput name="x"/><textInput name="y"/><textInput name="z"/>
    <answer name="ansP"><award><when matchPartial><list type="text">$x $y $z</list> = <list type="text">x y z</list></when></award></answer>
    <answer name="ansPEP"><award><when matchPartial matchByExactPositions><list type="text">$x $y $z</list> = <list type="text">x y z</list></when></award></answer>
    <answer name="ansPU"><award><when matchPartial><list type="text" unordered>$x $y $z</list> = <list type="text">x y z</list></when></award></answer>
    <answer name="ansS"><award><when><list type="text">$x $y $z</list> = <list type="text">x y z</list></when></award></answer>
    <answer name="ansU"><award><when><list type="text" unordered>$x $y $z</list> = <list type="text">x y z</list></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansPEP.creditAchieved $ansPU.creditAchieved $ansS.creditAchieved $ansU.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] }
steps:
    - { do: typeText, name: x, value: x, expect: {} }
    - { do: typeText, name: y, value: y, expect: {} }
    - { do: typeText, name: z, value: z, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1" }] } }
    - { do: typeText, name: x, value: x, expect: {} }
    - { do: typeText, name: y, value: z, expect: {} }
    - { do: typeText, name: z, value: "", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 0.667 0 0" }] } }
    - { do: typeText, name: x, value: z, expect: {} }
    - { do: typeText, name: y, value: x, expect: {} }
    - { do: typeText, name: z, value: y, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0 1 0 1" }] } }
    - { do: typeText, name: x, value: z, expect: {} }
    - { do: typeText, name: y, value: y, expect: {} }
    - { do: typeText, name: z, value: x, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0.333 1 0 1" }] } }
    - { do: typeText, name: x, value: z, expect: {} }
    - { do: typeText, name: y, value: x, expect: {} }
    - { do: typeText, name: z, value: x, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.667 0 0" }] } }
    - { do: typeText, name: x, value: x, expect: {} }
    - { do: typeText, name: y, value: x, expect: {} }
    - { do: typeText, name: z, value: y, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 0.667 0 0" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> referenced or written in a <when> is refused, so the answers are errors"
        fails:
            - "after the load: cr shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ansP\"><award><when matchPartial><list '
            - 'unexpected error cells-unsupported at "<answer name=\"ansPEP\"><award><when matchPartial '
            - 'unexpected error cells-unsupported at "<answer name=\"ansPU\"><award><when matchPartial><list '
            - 'unexpected error cells-unsupported at "<answer name=\"ansS\"><award><when><list type=\"text\">'
            - 'unexpected error cells-unsupported at "<answer name=\"ansU\"><award><when><list type=\"text\" '
            - "after step 4 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
name: several boolean inputs compared as a list of booleans earn credit the same way
doenetML: |
    <booleanInput name="x"/><booleanInput name="y"/><booleanInput name="z"/>
    <answer name="ansP"><award><when matchPartial><list type="boolean">$x $y $z</list> = <list type="boolean">false true true</list></when></award></answer>
    <answer name="ansPEP"><award><when matchPartial matchByExactPositions><list type="boolean">$x $y $z</list> = <list type="boolean">false true true</list></when></award></answer>
    <answer name="ansPU"><award><when matchPartial><list type="boolean" unordered>$x $y $z</list> = <list type="boolean">false true true</list></when></award></answer>
    <answer name="ansS"><award><when><list type="boolean">$x $y $z</list> = <list type="boolean">false true true</list></when></award></answer>
    <answer name="ansU"><award><when><list type="boolean" unordered>$x $y $z</list> = <list type="boolean">false true true</list></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansPEP.creditAchieved $ansPU.creditAchieved $ansS.creditAchieved $ansU.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] }
steps:
    - { do: setBoolean, name: x, value: false, expect: {} }
    - { do: setBoolean, name: y, value: true, expect: {} }
    - { do: setBoolean, name: z, value: true, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1" }] } }
    - { do: setBoolean, name: x, value: true, expect: {} }
    - { do: setBoolean, name: y, value: true, expect: {} }
    - { do: setBoolean, name: z, value: true, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.667 0.667 0 0" }] } }
    - { do: setBoolean, name: x, value: true, expect: {} }
    - { do: setBoolean, name: y, value: false, expect: {} }
    - { do: setBoolean, name: z, value: true, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.667 0.333 1 0 1" }] } }
    - { do: setBoolean, name: x, value: true, expect: {} }
    - { do: setBoolean, name: y, value: false, expect: {} }
    - { do: setBoolean, name: z, value: false, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0 0.667 0 0" }] } }
    - { do: setBoolean, name: x, value: false, expect: {} }
    - { do: setBoolean, name: y, value: false, expect: {} }
    - { do: setBoolean, name: z, value: false, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPEP, expect: {} }
    - { do: submit, name: ansPU, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansU, expect: { showsOf: [{ name: cr, shows: "0.333 0.333 0.333 0 0" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> referenced or written in a <when> is refused, so the answers are errors"
        fails:
            - "after the load: cr shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ansP\"><award><when matchPartial><list '
            - 'unexpected error cells-unsupported at "<answer name=\"ansPEP\"><award><when matchPartial '
            - 'unexpected error cells-unsupported at "<answer name=\"ansPU\"><award><when matchPartial><list '
            - 'unexpected error cells-unsupported at "<answer name=\"ansS\"><award><when><list type=\"'
            - 'unexpected error cells-unsupported at "<answer name=\"ansU\"><award><when><list type=\"'
            - "after step 4 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
name: conditions joined with and earn the mean of their parts' credit; a boolean's part is all or nothing
doenetML: |
    <mathInput name="m1"/><mathInput name="m2"/>
    <answer name="ansP"><award matchPartial><when>$m1 = (1,2) and $m2 = <math unordered>(3,4)</math></when></award></answer>
    <answer name="ansB"><award matchPartial><when>$m1 = (1,2) and <boolean unorderedCompare>$m2 = (3,4)</boolean></when></award></answer>
    <answer name="ansS"><award><when>$m1 = (1,2) and $m2 = <math unordered>(3,4)</math></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansB.creditAchieved $ansS.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0" }] }
steps:
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "1 1 1" }] } }
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0.75 0" }] } }
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "3", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.5 0.25 0" }] } }
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0.75 0" }] } }
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0.75 0" }] } }
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "1 1 1" }] } }
```

```yaml case
name: lists of booleans joined with and, one unordered, earn the mean of their parts
doenetML: |
    <booleanInput name="u"/><booleanInput name="v"/><booleanInput name="x"/><booleanInput name="y"/>
    <answer name="ansP"><award><when matchPartial><list type="boolean">$u $v</list> = <list type="boolean">true false</list> and <list type="boolean">$x $y</list> = <list type="boolean" unordered>true false</list></when></award></answer>
    <answer name="ansS"><award><when><list type="boolean">$u $v</list> = <list type="boolean">true false</list> and <list type="boolean">$x $y</list> = <list type="boolean" unordered>true false</list></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansS.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0" }] }
steps:
    - { do: setBoolean, name: u, value: true, expect: {} }
    - { do: setBoolean, name: v, value: false, expect: {} }
    - { do: setBoolean, name: x, value: true, expect: {} }
    - { do: setBoolean, name: y, value: false, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: setBoolean, name: u, value: true, expect: {} }
    - { do: setBoolean, name: v, value: true, expect: {} }
    - { do: setBoolean, name: x, value: true, expect: {} }
    - { do: setBoolean, name: y, value: false, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0" }] } }
    - { do: setBoolean, name: u, value: true, expect: {} }
    - { do: setBoolean, name: v, value: true, expect: {} }
    - { do: setBoolean, name: x, value: true, expect: {} }
    - { do: setBoolean, name: y, value: true, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.5 0" }] } }
    - { do: setBoolean, name: u, value: false, expect: {} }
    - { do: setBoolean, name: v, value: true, expect: {} }
    - { do: setBoolean, name: x, value: true, expect: {} }
    - { do: setBoolean, name: y, value: true, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.5 0" }] } }
    - { do: setBoolean, name: u, value: false, expect: {} }
    - { do: setBoolean, name: v, value: true, expect: {} }
    - { do: setBoolean, name: x, value: false, expect: {} }
    - { do: setBoolean, name: y, value: true, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0" }] } }
    - { do: setBoolean, name: u, value: true, expect: {} }
    - { do: setBoolean, name: v, value: false, expect: {} }
    - { do: setBoolean, name: x, value: false, expect: {} }
    - { do: setBoolean, name: y, value: true, expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> referenced or written in a <when> is refused, so the answers are errors"
        fails:
            - "after the load: cr shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ansP\"><award><when matchPartial><list '
            - 'unexpected error cells-unsupported at "<answer name=\"ansS\"><award><when><list type=\"'
            - "after step 5 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
name: a list of tuples or vectors earns the part of its entries matched, a tuple and a vector alike
doenetML: |
    <mathInput list name="mi"/>
    <answer name="a0"><award referencesAreResponses="$mi"><when matchPartial>$mi = <list><math>(1,2)</math><math>(3,4)</math></list></when></award></answer>
    <answer name="b0"><award referencesAreResponses="$mi"><when matchPartial><list><math>(1,2)</math><math>(3,4)</math></list> = $mi</when></award></answer>
    <answer name="a1"><award referencesAreResponses="$mi"><when matchPartial>$mi = <list><math createVectors>(1,2)</math><math createVectors>(3,4)</math></list></when></award></answer>
    <answer name="b1"><award referencesAreResponses="$mi"><when matchPartial><list><math createVectors>(1,2)</math><math createVectors>(3,4)</math></list> = $mi</when></award></answer>
    <answer name="a2"><award referencesAreResponses="$mi"><when matchPartial><math createVectors>$mi.value</math> = <list><math>(1,2)</math><math>(3,4)</math></list></when></award></answer>
    <answer name="b2"><award referencesAreResponses="$mi"><when matchPartial><list><math>(1,2)</math><math>(3,4)</math></list> = <math createVectors>$mi.value</math></when></award></answer>
    <answer name="a3"><award referencesAreResponses="$mi"><when matchPartial><math createVectors>$mi.value</math> = <list><math createVectors>(1,2)</math><math createVectors>(3,4)</math></list></when></award></answer>
    <answer name="b3"><award referencesAreResponses="$mi"><when matchPartial><list><math createVectors>(1,2)</math><math createVectors>(3,4)</math></list> = <math createVectors>$mi.value</math></when></award></answer>
    <p name="cr">$a0.creditAchieved $b0.creditAchieved $a1.creditAchieved $b1.creditAchieved $a2.creditAchieved $b2.creditAchieved $a3.creditAchieved $b3.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0 0 0" }] }
steps:
    - { do: typeMath, name: mi, value: "(1,2)", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: b2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: b3, expect: { showsOf: [{ name: cr, shows: "0.5 0.5 0.5 0.5 0.5 0.5 0.5 0.5" }] } }
    - { do: typeMath, name: mi, value: "(1,2),(3,4)", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: b2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: b3, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1 1 1 1" }] } }
    - { do: typeMath, name: mi, value: "(3,4)", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: b2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: b3, expect: { showsOf: [{ name: cr, shows: "0.5 0.5 0.5 0.5 0.5 0.5 0.5 0.5" }] } }
    - { do: typeMath, name: mi, value: "(3,4),(1,2)", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: b2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: b3, expect: { showsOf: [{ name: cr, shows: "0.5 0.5 0.5 0.5 0.5 0.5 0.5 0.5" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> referenced or written in a <when> is refused, so the answers are errors"
        fails:
            - "after the load: cr shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a0\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"b0\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"a1\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"b1\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"a2\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"b2\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"a3\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"b3\"><award referencesAreResponses=\"$'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
name: a list of intervals earns the part of its entries matched
doenetML: |
    <mathInput list name="mi"/>
    <answer name="a0"><award referencesAreResponses="$mi"><when matchPartial>$mi = <list><math>[1,2)</math><math>(3,4]</math></list></when></award></answer>
    <answer name="b0"><award referencesAreResponses="$mi"><when matchPartial><list><math>[1,2)</math><math>(3,4]</math></list> = $mi</when></award></answer>
    <answer name="a1"><award referencesAreResponses="$mi"><when matchPartial>$mi = <list><math>[1,2]</math><math>[3,4]</math></list></when></award></answer>
    <answer name="b1"><award referencesAreResponses="$mi"><when matchPartial><list><math>[1,2]</math><math>[3,4]</math></list> = $mi</when></award></answer>
    <p name="cr">$a0.creditAchieved $b0.creditAchieved $a1.creditAchieved $b1.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0" }] }
steps:
    - { do: typeMath, name: mi, value: "[1,2)", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: { showsOf: [{ name: cr, shows: "0.5 0.5 0 0" }] } }
    - { do: typeMath, name: mi, value: "[1,2),(3,4]", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: { showsOf: [{ name: cr, shows: "1 1 0 0" }] } }
    - { do: typeMath, name: mi, value: "(3,4]", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: { showsOf: [{ name: cr, shows: "0.5 0.5 0 0" }] } }
    - { do: typeMath, name: mi, value: "[1,2]", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: { showsOf: [{ name: cr, shows: "0 0 0.5 0.5" }] } }
    - { do: typeMath, name: mi, value: "[1,2],[3,4]", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: { showsOf: [{ name: cr, shows: "0 0 1 1" }] } }
    - { do: typeMath, name: mi, value: "[3,4]", expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: { showsOf: [{ name: cr, shows: "0 0 0.5 0.5" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> referenced or written in a <when> is refused, so the answers are errors"
        fails:
            - "after the load: cr shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a0\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"b0\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"a1\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"b1\"><award referencesAreResponses=\"$'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
name: "in a list, an entry that is a tuple matches whole: neither partial credit nor unorderedCompare reaches inside it"
doenetML: |
    <mathInput list name="mi"/>
    <answer name="ansP"><award referencesAreResponses="$mi"><when matchPartial>$mi = <list>(1,2) (3,4)</list></when></award></answer>
    <answer name="ansPU"><award referencesAreResponses="$mi"><when matchPartial unorderedCompare>$mi = <list>(1,2) (3,4)</list></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansPU.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0" }] }
steps:
    - { do: typeMath, name: mi, value: "(1,2),(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPU, expect: { showsOf: [{ name: cr, shows: "1 1" }] } }
    - { do: typeMath, name: mi, value: "(1,-2),(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPU, expect: { showsOf: [{ name: cr, shows: "0.5 0.5" }] } }
    - { do: typeMath, name: mi, value: "(3,4),(1,2)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPU, expect: { showsOf: [{ name: cr, shows: "0.5 1" }] } }
    - { do: typeMath, name: mi, value: "(1,2),(4,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansPU, expect: { showsOf: [{ name: cr, shows: "0.5 0.5" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> referenced or written in a <when> is refused, so the answers are errors"
        fails:
            - "after the load: cr shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ansP\"><award referencesAreResponses=\"$'
            - 'unexpected error cells-unsupported at "<answer name=\"ansPU\"><award referencesAreResponses=\"'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
name: two points compared as a tuple of points, each point a part, in order or not
doenetML: |
  <point name="goal1">(-4.1, 7.4)</point><point name="goal2">(6.8, 9.1)</point>
  <graph>
    <point name="A" x="4.9" y="-1.1"><attractTo>$goal1</attractTo><attractTo>$goal2</attractTo></point>
    <point name="B" x="-2.3" y="-3.4"><attractTo>$goal1</attractTo><attractTo>$goal2</attractTo></point>
  </graph>
  <p><answer name="u"><award matchPartial unorderedCompare referencesAreResponses="$A $B"><when>($A, $B) = ($goal1, $goal2)</when></award></answer></p>
  <p><answer name="o"><award matchPartial referencesAreResponses="$A $B"><when>($A, $B) = ($goal1, $goal2)</when></award></answer></p>
  <p><answer name="ul"><award matchPartial unorderedCompare referencesAreResponses="$A $B"><when>($A, $B) = ((-4.1, 7.4), (6.8, 9.1))</when></award></answer></p>
  <p><answer name="ol"><award matchPartial referencesAreResponses="$A $B"><when>($A, $B) = ((-4.1, 7.4), (6.8, 9.1))</when></award></answer></p>
  <p>$u.creditAchieved $o.creditAchieved $ul.creditAchieved $ol.creditAchieved</p>
expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
  - { do: drag, name: A, to: [-4, 7.6], expect: {} }
  - { do: submit, name: u, expect: {} }
  - { do: submit, name: o, expect: {} }
  - { do: submit, name: ul, expect: {} }
  - { do: submit, name: ol, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] [answer] [answer] [answer] 0.5 0.5 0.5 0.5" } }
  - { do: drag, name: B, to: [-3.8, 7.1], expect: {} }
  - { do: submit, name: u, expect: {} }
  - { do: submit, name: o, expect: {} }
  - { do: submit, name: ul, expect: {} }
  - { do: submit, name: ol, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] [answer] [answer] [answer] 0.5 0.5 0.5 0.5" } }
  - { do: drag, name: A, to: [6.9, 9], expect: {} }
  - { do: submit, name: u, expect: {} }
  - { do: submit, name: o, expect: {} }
  - { do: submit, name: ul, expect: {} }
  - { do: submit, name: ol, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] [answer] [answer] [answer] 1 0.5 1 0.5" } }
  - { do: drag, name: B, to: [6.7, 9], expect: {} }
  - { do: submit, name: u, expect: {} }
  - { do: submit, name: o, expect: {} }
  - { do: submit, name: ul, expect: {} }
  - { do: submit, name: ol, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] [answer] [answer] [answer] 0.5 0.5 0.5 0.5" } }
  - { do: drag, name: A, to: [-3.8, 7.6], expect: {} }
  - { do: submit, name: u, expect: {} }
  - { do: submit, name: o, expect: {} }
  - { do: submit, name: ul, expect: {} }
  - { do: submit, name: ol, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] [answer] [answer] [answer] 1 1 1 1" } }
```

```yaml case
name: points compared as a list of points, each point a part
doenetML: |
  <point name="goal1">(-4.1, 7.4)</point><point name="goal2">(6.8, 9.1)</point>
  <graph>
    <point name="A" x="4.9" y="-1.1"><attractTo>$goal1</attractTo><attractTo>$goal2</attractTo></point>
    <point name="B" x="-2.3" y="-3.4"><attractTo>$goal1</attractTo><attractTo>$goal2</attractTo></point>
  </graph>
  <p><answer name="a"><award matchPartial unorderedCompare referencesAreResponses="$A $B"><when><list>$A $B</list> = <list>$goal1 $goal2</list></when></award></answer></p>
  <p>$a.creditAchieved</p>
expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] 0" }
steps:
  - { do: drag, name: A, to: [-4, 7.6], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] 0.5" } }
  - { do: drag, name: B, to: [-3.8, 7.1], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] 0.5" } }
  - { do: drag, name: A, to: [6.9, 9], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] 1" } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> inside a <when> is cells-unsupported"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><award matchPartial unorderedCompare referencesAreResponses=\"$A $B\"><when><list'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: a list of points from a repeat, however many, each point a part
doenetML: |
  <point name="goal1">(-4.1, 7.4)</point><point name="goal2">(6.8, 9.1)</point>
  <p><mathInput prefill="0" name="n" /></p>
  <graph>
    <setup><sequence fixed="false" from="1" to="$n" name="seq" /></setup>
    <repeat name="r" for="$seq" valueName="i">
      <point x="$i" y="1" name="P"><attractTo>$goal1</attractTo><attractTo>$goal2</attractTo></point>
    </repeat>
  </graph>
  <p><answer name="a"><award matchPartial unorderedCompare referencesAreResponses="$r"><when><list>$r</list> = <list>$goal1 $goal2</list></when></award></answer></p>
  <p>$a.creditAchieved</p>
expect: { shows: "(-4.1,7.4) (6.8,9.1) [0] [graph:] [answer] 0" }
steps:
  - { do: typeMath, name: n, value: "1", expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [1] [graph: point] [answer] 0" } }
  - { do: drag, name: "r[1].P", to: [-4, 7.6], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [1] [graph: point] [answer] 0.5" } }
  - { do: typeMath, name: n, value: "2", expect: {} }
  - { do: drag, name: "r[2].P", to: [6.7, 9], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [2] [graph: point, point] [answer] 1" } }
  - { do: typeMath, name: n, value: "3", expect: {} }
  - { do: submit, name: a, expect: { references: [ { ref: $a.creditAchieved, value: 0.6666666666666666 } ] } }
  - { do: typeMath, name: n, value: "2", expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [2] [graph: point, point] [answer] 1" } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> inside a <when> is cells-unsupported; an <attractTo> in a repeat naming a point outside it is refused too (#3720)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<point x=\"$i\" y=\"1\" name=\"P\"><attractTo>'
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><award matchPartial unorderedCompare referencesAreResponses=\"$r\"><when><list'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: a list of points from a repeat in a repeat
doenetML: |
  <point name="goal1">(-4.1, 7.4)</point><point name="goal2">(6.8, 9.1)</point>
  <p><mathInput prefill="0" name="n" /> <mathInput prefill="0" name="m" /></p>
  <graph>
    <setup><sequence name="seq1" fixed="false" from="1" to="$n" /></setup>
    <repeat name="r" for="$seq1" valueName="i">
      <point x="$i" y="1" name="P"/>
      <setup><sequence name="seq2" fixed="false" from="1" to="$m" /></setup>
      <repeat name="r2" for="$seq2" valueName="j"><point x="$j" y="2" name="Q"/></repeat>
    </repeat>
  </graph>
  <p><answer name="a"><award matchPartial unorderedCompare referencesAreResponses="$r"><when><list>$r</list> = <list>$goal1 $goal2</list></when></award></answer></p>
  <p>$a.creditAchieved</p>
expect: { shows: "(-4.1,7.4) (6.8,9.1) [0] [0] [graph:] [answer] 0" }
steps:
  - { do: typeMath, name: n, value: "1", expect: {} }
  - { do: drag, name: "r[1].P", to: [-4.1, 7.4], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [1] [0] [graph: point] [answer] 0.5" } }
  - { do: typeMath, name: m, value: "1", expect: {} }
  - { do: drag, name: "r[1].r2[1].Q", to: [6.8, 9.1], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [1] [1] [graph: point, point] [answer] 1" } }
  - { do: typeMath, name: n, value: "2", expect: {} }
  - { do: drag, name: "r[2].P", to: [6.8, 9.1], expect: {} }
  - { do: submit, name: a, expect: { references: [ { ref: $a.creditAchieved, value: 0.5 } ] } }
  - { do: typeMath, name: m, value: "0", expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [2] [0] [graph: point, point] [answer] 1" } }
expectedFailures:
    js:
        ref: "#3732"
        reason: "an untyped list over a repeat holding a repeat isn't a list of its points"
        fails:
            - "after step 6 (submit): shows"
            - "after step 9 (submit): $a.creditAchieved is"
            - "after step 11 (submit): shows"
    cells:
        ref: "#3668"
        reason: "a <list> inside a <when> is cells-unsupported"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><award matchPartial unorderedCompare referencesAreResponses=\"$r\"><when><list'
            - "after step 3 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

### answer.reading-settings: `splitSymbols` and `parseScientificNotation` say how an answer reads its text

**Statement.** An answer's `splitSymbols` and `parseScientificNotation` say how the text written in
it, in its content or its awards, is read as a math, as a `<math>`'s do (`math.split-symbols`,
`math.scientific-notation`), and how the input the answer adds reads what is typed, as a
`<mathInput>`'s do (`mathInput.reading-settings`); a `<math>` or a `<mathInput>` written in the
answer takes the answer's, unless it writes its own. An award's own `splitSymbols` and
`parseScientificNotation` read the text written in that award only; the input the answer adds still
reads what is typed with the answer's. By default a word is the product of its letters, so `xyz` and
`x y z` match, and `4E3` is `4 E 3`, not 4000. Like a `<math>`'s, they are written literally, on an
answer or an award (TYPES-2.5): a reference there is an error at the attribute, and the answer is
read without it.


```yaml case
name: a word is the product of its letters by default, in the content, an award and the input
doenetML: |
    <answer name="a">xyz</answer>
    <answer name="b"><award>xyz</award></answer>
    <answer name="c"><mathInput name="mi" /><award><math>xyz</math></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0" }
steps:
    - { do: typeMath, name: a, value: x y z, expect: {} }
    - { do: typeMath, name: b, value: x y z, expect: {} }
    - { do: typeMath, name: c, value: x y z, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 1 1 1" } }
    - { do: typeMath, name: a, value: xyza, expect: {} }
    - { do: typeMath, name: b, value: xyza, expect: {} }
    - { do: typeMath, name: c, value: xyza, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 0 0 0" } }
    - { do: typeMath, name: a, value: xyz, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] [answer] 1 0 0" } }
```

```yaml case
name: splitSymbols false keeps a word one symbol, in the content and the input, and a math and an input written in the answer take it
doenetML: |
    <answer name="a" splitSymbols="false">xyz</answer>
    <answer name="b" splitSymbols="false"><award>xyz</award></answer>
    <answer name="c"><mathInput name="mi" splitSymbols="false" /><award><math splitSymbols="false">xyz</math></award></answer>
    <answer name="d" splitSymbols="false"><mathInput name="mj" /><award><math>xyz</math></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: xyz, expect: {} }
    - { do: typeMath, name: b, value: xyz, expect: {} }
    - { do: typeMath, name: c, value: xyz, expect: {} }
    - { do: typeMath, name: d, value: xyz, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 1 1 1 1" } }
    - { do: typeMath, name: a, value: x y z, expect: {} }
    - { do: typeMath, name: b, value: x y z, expect: {} }
    - { do: typeMath, name: c, value: x y z, expect: {} }
    - { do: typeMath, name: d, value: x y z, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" } }
expectedFailures:
    cells:
        ref: "#3740"
        reason: "a <mathInput> and a <math> written in the answer don't take its splitSymbols, and a <math splitSymbols=\"false\"> in an award is compared split (#3704)"
        fails:
            - "after step 8 (submit): shows"
            - "after step 16 (submit): shows"
```

```yaml case
name: a math and an input written in the answer that write their own setting keep it
doenetML: |
    <answer name="e" splitSymbols="false"><mathInput name="mk" splitSymbols="true" /><award><math splitSymbols="true">xyz</math></award></answer>
    <answer name="f" parseScientificNotation><mathInput name="ml" parseScientificNotation="false" /><award><math parseScientificNotation="false">4E3</math></award></answer>
    <p>$e.creditAchieved $f.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: mk, value: x y z, expect: {} }
    - { do: typeMath, name: ml, value: "4E3", expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: mk, value: xyz, expect: {} }
    - { do: typeMath, name: ml, value: "4000", expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] 1 0" } }
expectedFailures:
    cells:
        ref: "#3704"
        reason: "a <math> written in an award is compared with the answer's splitSymbols, not its own; parseScientificNotation isn't read on an answer or a <mathInput> (#2986)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"f\" parseScientificNotation>'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"ml\" parseScientificNotation=\"false\" />'
            - "after step 4 (submit): shows"
            - "after step 8 (submit): shows"
```

```yaml case
principle: TYPES-2.5
name: splitSymbols written with a reference is an error, and the answer reads as without it
doenetML: |
    <booleanInput name="split" />
    <answer splitSymbols="$split" name="a">xyz</answer>
    <answer splitSymbols="$split" name="b"><award>xyz</award></answer>
    <answer splitSymbols="$split" name="c"><mathInput name="mi" /><award><math>xyz</math></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect:
    shows: "[false] [answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: error, marks: splitSymbols="$split" }
        - { level: error, marks: splitSymbols="$split" }
        - { level: error, marks: splitSymbols="$split" }
steps:
    - { do: typeMath, name: a, value: x y z, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: typeMath, name: b, value: x y z, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: typeMath, name: c, value: x y z, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - do: submit
      name: c
      expect:
          shows: "[false] [answer] [answer] [answer] 1 1 1"
          diagnostics:
              - { level: error, marks: splitSymbols="$split" }
              - { level: error, marks: splitSymbols="$split" }
              - { level: error, marks: splitSymbols="$split" }
    - { do: setBoolean, name: split, value: true, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: typeMath, name: a, value: xyza, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: typeMath, name: b, value: xyza, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: typeMath, name: c, value: xyza, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }, { level: error, marks: splitSymbols="$split" }] } }
    - do: submit
      name: c
      expect:
          shows: "[true] [answer] [answer] [answer] 0 0 0"
          diagnostics:
              - { level: error, marks: splitSymbols="$split" }
              - { level: error, marks: splitSymbols="$split" }
              - { level: error, marks: splitSymbols="$split" }
expectedFailures:
    js:
        ref: "#3482"
        reason: "splitSymbols follows the reference, with no error"
        fails:
            - 'no error at "splitSymbols=\"$split\"'
            - "after step 6 (submit): shows"
    cells:
        ref: "#2990"
        reason: "the answers are refused, not made without the attribute"
        fails:
            - "after the load: shows"
            - 'no error at "splitSymbols=\"$split\"'
            - 'unexpected error cells-unsupported at "<answer splitSymbols=\"$split\" name=\"a\">'
            - 'unexpected error cells-unsupported at "<answer splitSymbols=\"$split\" name=\"b\">'
            - 'unexpected error cells-unsupported at "<answer splitSymbols=\"$split\" name=\"c\">'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateValue"
```

```yaml case
principle: TYPES-2.5
name: parseScientificNotation written with a reference, on an answer or an award, and an award's splitSymbols are errors, and each is read as without it
doenetML: |
    <booleanInput name="sci" prefill="true" /><booleanInput name="split" />
    <answer parseScientificNotation="$sci" name="p">4E3</answer>
    <answer name="q"><award parseScientificNotation="$sci">4E3</award></answer>
    <answer name="d"><award splitSymbols="$split">xyz</award></answer>
    <p>$p.creditAchieved $q.creditAchieved $d.creditAchieved</p>
expect:
    shows: "[true] [false] [answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: error, marks: parseScientificNotation="$sci" }
        - { level: error, marks: parseScientificNotation="$sci" }
        - { level: error, marks: splitSymbols="$split" }
steps:
    - { do: typeMath, name: p, value: "4E3", expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: typeMath, name: q, value: "4E3", expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: typeMath, name: d, value: x y z, expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: submit, name: p, expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: submit, name: q, expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - do: submit
      name: d
      expect:
          shows: "[true] [false] [answer] [answer] [answer] 1 1 1"
          diagnostics:
              - { level: error, marks: parseScientificNotation="$sci" }
              - { level: error, marks: parseScientificNotation="$sci" }
              - { level: error, marks: splitSymbols="$split" }
    - { do: typeMath, name: p, value: "4000", expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: typeMath, name: q, value: "4000", expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: typeMath, name: d, value: xyz, expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: submit, name: p, expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - { do: submit, name: q, expect: { diagnostics: [{ level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: parseScientificNotation="$sci" }, { level: error, marks: splitSymbols="$split" }] } }
    - do: submit
      name: d
      expect:
          shows: "[true] [false] [answer] [answer] [answer] 0 0 1"
          diagnostics:
              - { level: error, marks: parseScientificNotation="$sci" }
              - { level: error, marks: parseScientificNotation="$sci" }
              - { level: error, marks: splitSymbols="$split" }
expectedFailures:
    js:
        ref: "#3482"
        reason: "parseScientificNotation and an award's splitSymbols follow the reference, with no error"
        fails:
            - 'no error at "parseScientificNotation=\"$sci\"'
            - 'no error at "splitSymbols=\"$split\"'
            - "after step 6 (submit): shows"
            - "after step 12 (submit): shows"
    cells:
        ref: "#3749"
        reason: "an award's splitSymbols is refused, and parseScientificNotation isn't read on an answer (#2986) or an award"
        fails:
            - "after the load: shows"
            - 'no error at "parseScientificNotation=\"$sci\"'
            - 'no error at "splitSymbols=\"$split\"'
            - 'unexpected error cells-unsupported-attribute at "<answer parseScientificNotation=\"$sci\" name=\"p\">'
            - 'unexpected error cells-unsupported-attribute at "<award parseScientificNotation=\"$sci\">'
            - 'unexpected error cells-unsupported at "<answer name=\"d\"><award splitSymbols=\"$split\">'
            - "after step 3 (typeMath): Error: the cells bridge has no renderer action _error.updateValue"
```

```yaml case
name: parseScientificNotation reads 4E3 as 4000, in the content, an award and the input
doenetML: |
    <answer name="a">4E3</answer>
    <answer name="b"><mathInput name="mi" /><award><when><math>4E3</math> = $mi</when></award></answer>
    <answer name="c" parseScientificNotation>4E3</answer>
    <answer name="d" parseScientificNotation><math>4E3</math></answer>
    <answer name="e" parseScientificNotation><award><math>4E3</math></award></answer>
    <answer name="f" parseScientificNotation><mathInput name="mj" /><award><when><math parseScientificNotation>4E3</math> = $mj</when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: "4000", expect: {} }
    - { do: typeMath, name: b, value: "4000", expect: {} }
    - { do: typeMath, name: c, value: "4000", expect: {} }
    - { do: typeMath, name: d, value: "4000", expect: {} }
    - { do: typeMath, name: e, value: "4000", expect: {} }
    - { do: typeMath, name: f, value: "4000", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 0 0 1 1 1 1" } }
    - { do: typeMath, name: a, value: "4E3", expect: {} }
    - { do: typeMath, name: b, value: "4E3", expect: {} }
    - { do: typeMath, name: c, value: "4E3", expect: {} }
    - { do: typeMath, name: d, value: "4E3", expect: {} }
    - { do: typeMath, name: e, value: "4E3", expect: {} }
    - { do: typeMath, name: f, value: "4E3", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 1 1" } }
expectedFailures:
    cells:
        ref: "#2986"
        reason: "parseScientificNotation isn't read on an answer"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"c\" parseScientificNotation>'
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"d\" parseScientificNotation>'
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"e\" parseScientificNotation>'
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"f\" parseScientificNotation>'
            - "after step 12 (submit): shows"
            - "after step 24 (submit): shows"
```

```yaml case
name: an award's own reading settings read its content only, not what is typed
doenetML: |
    <answer name="a"><mathInput name="mi" splitSymbols="false" /><award splitSymbols="false">xyz</award></answer>
    <answer name="b"><award parseScientificNotation>4E3</award></answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: a, value: xyz, expect: {} }
    - { do: typeMath, name: b, value: "4000", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: typeMath, name: a, value: x y z, expect: {} }
    - { do: typeMath, name: b, value: "4E3", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 0" } }
expectedFailures:
    cells:
        ref: "#3749"
        reason: "an award's splitSymbols is refused and its parseScientificNotation isn't read"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><mathInput name=\"mi\" '
            - 'unexpected error cells-unsupported-attribute at "<award parseScientificNotation>4E3</award>'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateValue"
```

### answer.credit-formula: an award's `credit` may be computed from the responses

**Statement.** An award's `credit` may be a formula of the responses (`credit="$$f($x)"`), computed
when the answer is submitted, from the responses then (ANSWERS-1.1). A credit below 0 counts as 0,
one above 1 as 1, and one that is blank or isn't a number as 0. A credit the DoenetML alone shows is
never a number (`credit="y"`, or a blank written on purpose, `()`, given by reference) is a warning at
the attribute; one that isn't a
number because of a value that can change, such as a formula of a response, is an info there while
it isn't (DIAGNOSTICS-2.2, DIAGNOSTICS-2.9).

```yaml case
name: a credit computed from the response, at submission, counted between 0 and 1
doenetML: |
  <function name="f">cos(2*pi*x)</function>
  <answer name="a"><mathInput name="x"/><award credit="$$f($x)"><when>true</when></award></answer>
  <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
  - { do: submit, name: a, expect: { shows: "[answer] 0" } }
  - { do: typeMath, name: x, value: "-14", expect: { shows: "[answer] 0" } }
  - { do: submit, name: a, expect: { shows: "[answer] 1" } }
  - { do: typeMath, name: x, value: "9.5", expect: {} }
  - { do: submit, name: a, expect: { shows: "[answer] 0" } }
  - do: typeMath
    name: x
    value: "x^2"
    expect:
        diagnostics:
            - { level: info, marks: credit="$$f($x)" }
  - do: submit
    name: a
    expect:
        shows: "[answer] 0"
        diagnostics:
            - { level: info, marks: credit="$$f($x)" }
  - { do: typeMath, name: x, value: "11.9", expect: { shows: "[answer] 0" } }
  - { do: submit, name: a, expect: { references: [ { ref: $a.creditAchieved, value: 0.8090169943749475 } ] } }
expectedFailures:
    js:
        ref: "#3733"
        reason: "no info while the credit isn't a number"
        fails:
            - 'after step 6 (typeMath): no info at "credit=\"$$f($x)\"'
            - 'after step 7 (submit): no info at "credit=\"$$f($x)\"'
    cells:
        ref: "#3009"
        reason: "credit follows the response before a submission, a blank before any response; NaN for one that isn't a number, with no info (#3734)"
        fails:
            - "after the load: shows"
            - "after step 1 (submit): shows"
            - "after step 2 (typeMath): shows"
            - 'after step 6 (typeMath): no info at "credit=\"$$f($x)\"'
            - "after step 7 (submit): shows"
            - 'after step 7 (submit): no info at "credit=\"$$f($x)\"'
            - "after step 8 (typeMath): shows"
```

```yaml case
name: a credit from a function whose formula reads inputs
doenetML: |
  <mathInput name="offset" prefill="0"/><mathInput name="period" prefill="1"/><mathInput name="magnitude" prefill="1"/>
  <function name="f">$magnitude cos(2*pi*(x-$offset)/$period)</function>
  <answer name="a"><mathInput name="x"/><award credit="$$f($x)"><when>true</when></award></answer>
  <p>$a.creditAchieved</p>
expect: { shows: "[0] [1] [1] [answer] 0" }
steps:
  - { do: typeMath, name: offset, value: "3", expect: {} }
  - { do: typeMath, name: period, value: "2", expect: {} }
  - { do: typeMath, name: magnitude, value: "0.5", expect: {} }
  - { do: typeMath, name: x, value: "7", expect: {} }
  - { do: submit, name: a, expect: { shows: "[3] [2] [0.5] [answer] 0.5" } }
  - { do: typeMath, name: magnitude, value: "2", expect: { shows: "[3] [2] [2] [answer] 0.5" } }
  - { do: submit, name: a, expect: { shows: "[3] [2] [2] [answer] 1" } }
  - { do: typeMath, name: x, value: "6", expect: {} }
  - { do: submit, name: a, expect: { shows: "[3] [2] [2] [answer] 0" } }
  - { do: typeMath, name: x, value: "10/3", expect: {} }
  - { do: submit, name: a, expect: { references: [ { ref: $a.creditAchieved, value: 1 } ] } }
expectedFailures:
    cells:
        ref: "#3719"
        reason: "$$f($x) of a function whose formula reads an input is cells-unsupported"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><mathInput name=\"x\"/><award credit='
            - 'after step 4 (typeMath): Error: "x" does not resolve'
```

```yaml case
name: a credit that isn't a number counts as 0, with a warning where it is written so
doenetML: |
    <answer name="a"><award credit="y"><when>true</when></award></answer>
    <answer name="b"><award credit="2"><when>true</when></award></answer>
    <answer name="c"><award credit="-1"><when>true</when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect:
    shows: "[answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: warning, marks: credit="y" }
steps:
    - { do: submit, name: a, expect: { diagnostics: [{ level: warning, marks: credit="y" }] } }
    - { do: submit, name: b, expect: { diagnostics: [{ level: warning, marks: credit="y" }] } }
    - do: submit
      name: c
      expect:
          shows: "[answer] [answer] [answer] 0 1 0"
          diagnostics:
              - { level: warning, marks: credit="y" }
expectedFailures:
    js:
        ref: "#3733"
        reason: "no warning"
        fails:
            - 'no warning at "credit=\"y\"'
    cells:
        ref: "#3734"
        reason: "the answer with credit=\"y\" is refused"
        fails:
            - "after the load: shows"
            - 'no warning at "credit=\"y\"'
            - 'unexpected error cells-bad-attribute-value at "<answer name=\"a\"><award credit=\"y\"><when>'
            - "after step 1 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: a credit computed from a response that isn't a number counts as 0, with an info while it isn't
doenetML: |
    <setup><function name="f">cos(2*pi*x)</function></setup>
    <answer name="a"><mathInput name="x"/><award credit="$$f($x)"><when>true</when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: x, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - do: typeMath
      name: x
      value: x^2
      expect:
          diagnostics:
              - { level: info, marks: credit="$$f($x)" }
    - do: submit
      name: a
      expect:
          shows: "[answer] 0"
          diagnostics:
              - { level: info, marks: credit="$$f($x)" }
    - { do: typeMath, name: x, value: "2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
expectedFailures:
    js:
        ref: "#3733"
        reason: "no info"
        fails:
            - 'after step 3 (typeMath): no info at "credit=\"$$f($x)\"'
            - 'after step 4 (submit): no info at "credit=\"$$f($x)\"'
    cells:
        ref: "#3734"
        reason: "the credit is NaN, with no info; it shows a blank before a submission (#3701)"
        fails:
            - "after the load: shows"
            - 'after step 3 (typeMath): no info at "credit=\"$$f($x)\"'
            - "after step 4 (submit): shows"
            - 'after step 4 (submit): no info at "credit=\"$$f($x)\"'
```

```yaml case
principle: [VALUES-1.4, VALUES-1.3]
name: a blank credit counts as 0, and a boolean credit as 1 or 0
doenetML: |
    <setup><math name="z">()</math></setup><boolean name="b">true</boolean><boolean name="bm">not $z</boolean>
    <answer name="a1"><award credit="$z"><when>true</when></award></answer>
    <answer name="a2"><award credit="$bm"><when>true</when></award></answer>
    <answer name="a3"><award credit="$b"><when>true</when></award></answer>
    <answer name="a4"><award><when>true</when></award></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved</p>
expect:
    shows: "true true [answer] [answer] [answer] [answer] 0 0 0 0"
    diagnostics:
        - { level: warning, marks: $z }
        - { level: warning, marks: credit="$z" }
steps:
    - { do: submit, name: a1, expect: { diagnostics: [{ level: warning, marks: $z }, { level: warning, marks: credit="$z" }] } }
    - { do: submit, name: a2, expect: { diagnostics: [{ level: warning, marks: $z }, { level: warning, marks: credit="$z" }] } }
    - { do: submit, name: a3, expect: { diagnostics: [{ level: warning, marks: $z }, { level: warning, marks: credit="$z" }] } }
    - do: submit
      name: a4
      expect:
          shows: "true true [answer] [answer] [answer] [answer] 0 1 1 1"
          diagnostics:
              - { level: warning, marks: $z }
              - { level: warning, marks: credit="$z" }
expectedFailures:
    js:
        ref: "#3733"
        reason: "no warning at a blank credit; the type-mix warning marks the whole <boolean> (#3210)"
        fails:
            - 'no warning at "$z'
            - 'no warning at "credit=\"$z\"'
            - 'unexpected warning doenet-w0203 at "<boolean name=\"bm\">not $z</boolean>'
    cells:
        ref: "#3701"
        reason: "a blank credit is a blank, with no warning (#3734), and credit shows before any submission (#3009)"
        fails:
            - "after the load: shows"
            - 'no warning at "credit=\"$z\"'
            - "after step 4 (submit): shows"
```

## C. Responses and submission

The statements of part C (#3664) go here.

## D. Credit and choices

The statements of part D (#3664) go here.

## E. Attempts, correctness display, check work and the label

The statements of part E (#3664) go here.
