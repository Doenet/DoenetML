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
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: typeMath, name: b, value: x, expect: {} }
    - { do: typeMath, name: c, value: x, expect: {} }
    - { do: typeMath, name: d, value: x, expect: {} }
    - { do: typeMath, name: e, value: x, expect: {} }
    - { do: typeMath, name: f, value: x+y, expect: {} }
    - { do: typeMath, name: g, value: x, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - { do: submit, name: g, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 1 0" } }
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
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: typeMath, name: b, value: x, expect: {} }
    - { do: typeMath, name: c, value: x+y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 0 0 1" } }
```

```yaml case
name: a component that computes a math is content
doenetML: <setup><function name="f">x^2</function></setup><answer name="a"><derivative>$f</derivative></answer><p>$a.creditAchieved</p>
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
may have several awards; each is compared on its own, with its `credit` (answer.credit), and a shortcut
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
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: typeMath, name: b, value: x, expect: {} }
    - { do: typeMath, name: c, value: x, expect: {} }
    - { do: typeMath, name: d, value: x, expect: {} }
    - { do: typeMath, name: e, value: x+y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: { shows: "[answer] [answer] [answer] [answer] [answer] 0 0 0 0 1" } }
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
    <answer name="k" type="text">$ht</answer>
    <answer name="l" type="text">$h there</answer>
    <answer name="m"><text>hello there</text></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved $k.creditAchieved $l.creditAchieved $m.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0 0 0 0" }
steps:
    - { do: typeText, name: a, value: " hello there ", expect: {} }
    - { do: typeText, name: b, value: " hello there ", expect: {} }
    - { do: typeText, name: c, value: " hello there ", expect: {} }
    - { do: typeText, name: d, value: " hello there ", expect: {} }
    - { do: typeText, name: e, value: " hello there ", expect: {} }
    - { do: typeText, name: f, value: " hello there ", expect: {} }
    - { do: typeText, name: g, value: " hello there ", expect: {} }
    - { do: typeText, name: k, value: " hello there ", expect: {} }
    - { do: typeText, name: l, value: " hello there ", expect: {} }
    - { do: typeText, name: m, value: " hello there ", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - { do: submit, name: g, expect: {} }
    - { do: submit, name: k, expect: {} }
    - { do: submit, name: l, expect: {} }
    - do: submit
      name: m
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 1 1 1 1 1 1"
          references:
              - { ref: $a.submittedResponse, value: " hello there " }
              - { ref: $k.submittedResponse, value: " hello there " }
              - { ref: $l.submittedResponse, value: " hello there " }
    - { do: typeText, name: a, value: "hellothere", expect: {} }
    - { do: typeText, name: b, value: "hellothere", expect: {} }
    - { do: typeText, name: c, value: "hellothere", expect: {} }
    - { do: typeText, name: d, value: "hellothere", expect: {} }
    - { do: typeText, name: e, value: "hellothere", expect: {} }
    - { do: typeText, name: f, value: "hellothere", expect: {} }
    - { do: typeText, name: g, value: "hellothere", expect: {} }
    - { do: typeText, name: k, value: "hellothere", expect: {} }
    - { do: typeText, name: l, value: "hellothere", expect: {} }
    - { do: typeText, name: m, value: "hellothere", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - { do: submit, name: g, expect: {} }
    - { do: submit, name: k, expect: {} }
    - { do: submit, name: l, expect: {} }
    - { do: submit, name: m, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0 0 0 0" } }
    - { do: typeText, name: a, value: "hello  there", expect: {} }
    - { do: typeText, name: b, value: "hello  there", expect: {} }
    - { do: typeText, name: c, value: "hello  there", expect: {} }
    - { do: typeText, name: d, value: "hello  there", expect: {} }
    - { do: typeText, name: e, value: "hello  there", expect: {} }
    - { do: typeText, name: f, value: "hello  there", expect: {} }
    - { do: typeText, name: g, value: "hello  there", expect: {} }
    - { do: typeText, name: k, value: "hello  there", expect: {} }
    - { do: typeText, name: l, value: "hello  there", expect: {} }
    - { do: typeText, name: m, value: "hello  there", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - { do: submit, name: g, expect: {} }
    - { do: submit, name: k, expect: {} }
    - { do: submit, name: l, expect: {} }
    - do: submit
      name: m
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 1 1 1 1 1 1"
          references:
              - { ref: $m.submittedResponse, value: "hello  there" }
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
    <answer name="l" type="boolean"><award>not <boolean>false</boolean></award></answer>
    <p>$a.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved $h.creditAchieved $i.creditAchieved $j.creditAchieved $k.creditAchieved $l.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0 0 0 0 0" }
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
    - { do: setBoolean, name: l, value: true, expect: {} }
    - { do: submit, name: a, expect: {} }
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
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 0 1 1 1 1 1 1 1 1"
          references:
              - { ref: $d.submittedResponse, value: false }
              - { ref: $k.submittedResponse, value: true }
    - { do: setBoolean, name: a, value: false, expect: {} }
    - { do: setBoolean, name: c, value: false, expect: {} }
    - { do: setBoolean, name: d, value: true, expect: {} }
    - { do: setBoolean, name: e, value: false, expect: {} }
    - { do: setBoolean, name: f, value: false, expect: {} }
    - { do: setBoolean, name: g, value: false, expect: {} }
    - { do: setBoolean, name: h, value: false, expect: {} }
    - { do: setBoolean, name: i, value: false, expect: {} }
    - { do: setBoolean, name: j, value: false, expect: {} }
    - { do: setBoolean, name: k, value: false, expect: {} }
    - { do: setBoolean, name: l, value: false, expect: {} }
    - { do: submit, name: a, expect: {} }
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
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 1 0 0 0 0 0 0 0 0"
          references:
              - { ref: $d.submittedResponse, value: true }
              - { ref: $k.submittedResponse, value: false }
expectedFailures:
    cells:
        ref: "#3666"
        reason: "an award with both a <boolean> and other content is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"j\"><award>not <boolean>'
            - 'unexpected error cells-unsupported at "<answer name=\"l\" type=\"boolean\"><award>not <boolean>'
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
    - { do: typeText, name: t, value: " hello there ", expect: {} }
    - { do: typeMath, name: s, value: x, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: t, expect: {} }
    - do: submit
      name: s
      expect: { shows: "[answer] [answer] [answer] 1 1 0.5" }
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: typeText, name: t, value: hellothere, expect: {} }
    - { do: typeMath, name: s, value: x+y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: t, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] [answer] 0 0 1" } }
    - { do: typeText, name: t, value: "hello  there", expect: {} }
    - { do: typeMath, name: s, value: y, expect: {} }
    - { do: submit, name: t, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] [answer] 0 1 0" } }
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
    - { do: typeText, name: c, value: " hello there ", expect: {} }
    - { do: typeText, name: d, value: " hello there ", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - do: submit
      name: d
      expect:
          shows: "[answer] [answer] [answer] [answer] 0.5 0.5 1 1"
          references:
              - { ref: $c.submittedResponse, value: " hello there " }
              - { ref: $d.submittedResponse, value: " hello there " }
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: typeText, name: d, value: y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] [answer] [answer] [answer] 0 0.5 1 0" } }
    - { do: typeMath, name: a, value: x+y, expect: {} }
    - { do: typeText, name: b, value: " hello there ", expect: {} }
    - { do: typeText, name: c, value: bye, expect: {} }
    - { do: typeText, name: d, value: bye, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - do: submit
      name: d
      expect:
          shows: "[answer] [answer] [answer] [answer] 1 1 0.5 0.5"
          references:
              - { ref: $b.submittedResponse, value: " hello there " }
    - { do: typeText, name: b, value: y, expect: {} }
    - { do: typeText, name: c, value: y, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] [answer] 1 0 0 0.5" } }
expectedFailures:
    cells:
        ref: "#3665"
        reason: "a <text> award in an answer with no input is cells-unsupported"
        fails:
            - 'after the load: shows'
            - 'unexpected error cells-unsupported at "<answer name=\"c\"><award><text>hello'
            - 'after step 3 (typeText): Error: the cells bridge has no renderer action _error.'
```

```yaml case
name: two inputs written in the answer are its responses, and each award compares them with its credit
doenetML: |
    <answer name="a">
        <mathInput name="mi1"/> <mathInput name="mi2"/>
        <award><when>$mi1+$mi2 = 3x</when></award>
        <award credit="0.5"><when>$mi1+$mi2 = 3</when></award>
    </answer>
    <p>$a.creditAchieved | $a.submittedResponses.mi1 | $a.submittedResponses.mi2</p>
expect: { shows: "[answer] 0 | ＿ | ＿" }
steps:
    - { do: typeMath, name: mi1, value: x+y, expect: {} }
    - { do: typeMath, name: mi2, value: 2x-y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1 | x + y | 2 x - y" } }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: 3-x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0.5 | x | 3 - x" } }
    - { do: typeMath, name: mi1, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0 | y | 3 - x" } }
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
    <answer name="e" type="text"><award><text>  hello there </text></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] 0 0 0 0 0" }
steps:
    - { do: typeText, name: a, value: " hello there ", expect: {} }
    - { do: typeText, name: b, value: "hello  there", expect: {} }
    - { do: typeText, name: c, value: hello there, expect: {} }
    - { do: typeText, name: d, value: hello there, expect: {} }
    - { do: typeText, name: e, value: " hello there ", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - do: submit
      name: e
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] 1 1 1 1 1"
          references:
              - { ref: $a.submittedResponse, value: " hello there " }
              - { ref: $b.submittedResponse, value: "hello  there" }
              - { ref: $e.submittedResponse, value: " hello there " }
    - { do: typeText, name: a, value: hellothere, expect: {} }
    - { do: typeText, name: b, value: hellothere, expect: {} }
    - { do: typeText, name: c, value: hellothere, expect: {} }
    - { do: typeText, name: d, value: hellothere, expect: {} }
    - { do: typeText, name: e, value: hellothere, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: { shows: "[answer] [answer] [answer] [answer] [answer] 0 0 0 0 0" } }
    - { do: typeText, name: a, value: "hello  there", expect: {} }
    - { do: typeText, name: b, value: " hello there ", expect: {} }
    - { do: typeText, name: c, value: " hello there ", expect: {} }
    - { do: typeText, name: d, value: "hello  there", expect: {} }
    - { do: typeText, name: e, value: "hello  there", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - do: submit
      name: e
      expect:
          shows: "[answer] [answer] [answer] [answer] [answer] 1 1 1 1 1"
          references:
              - { ref: $a.submittedResponse, value: "hello  there" }
              - { ref: $b.submittedResponse, value: " hello there " }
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
    - { do: typeText, name: d, value: " hello there ", expect: {} }
    - { do: submit, name: d, expect: { shows: "[answer] 1", references: [{ ref: $d.submittedResponse, value: " hello there " }] } }
expectedFailures:
    cells:
        ref: "#2991"
        reason: "expanded is not read on an <answer>: an error beside it, which the answer otherwise ignores"
        fails:
            - 'after the load: shows'
            - 'after step 2 (submit): shows'
            - 'after step 4 (submit): shows'
            - 'after step 6 (submit): shows'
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
    - { do: typeText, name: a, value: "hello,then", expect: {} }
    - { do: typeText, name: b, value: " hello  , there ", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0.5 1" } }
    - { do: typeText, name: a, value: there, expect: {} }
    - { do: typeText, name: b, value: hello there, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0.5 0" } }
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
    - do: submit
      name: b
      expect:
          shows: "[hello] [there] [answer] [answer] 1 1"
          references:
              - { ref: $a.numSubmittedResponses, value: 1 }
              - { ref: "$a.submittedResponse[2]", value: " there " }
              - { ref: $b.numSubmittedResponses, value: 2 }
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
the credit of choosing it (answer.choice-credit). The answer's `<label>` labels that input, and `$a.label` is the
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
      index: 3
      expect: {}
    - do: submit
      name: a
      expect: { shows: "[answer] 0" }
    - do: choose
      name: a
      index: 1
      expect: {}
    - do: submit
      name: a
      expect: { shows: "[answer] 0.5" }
```

```yaml case
name: an answer with choices and a short description gives the credit of the choice chosen, and names its choice input
doenetML: |
    The animal is a <answer name="a">
        <shortDescription>Which animal is a canine?</shortDescription>
        <choice credit="0.5">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
    </answer>
    <p>$a.creditAchieved</p>
expect:
    shows: "The animal is a [answer] 0"
    renders:
        a: { shortDescription: "Which animal is a canine?" }
steps:
    - { do: choose, name: a, text: dog, expect: {} }
    - { do: submit, name: a, expect: { shows: "The animal is a [answer] 1" } }
    - { do: choose, name: a, text: monkey, expect: {} }
    - { do: submit, name: a, expect: { shows: "The animal is a [answer] 0" } }
    - { do: choose, name: a, text: cat, expect: {} }
    - { do: submit, name: a, expect: { shows: "The animal is a [answer] 0.5" } }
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

```yaml case
name: shuffleOrder, preserveLastChoice and inline written on an answer with choices are its choice input's
variants: [1, 2, 3]
doenetML: |
    <answer name="a" shuffleOrder preserveLastChoice inline>
        <choice name="c1" credit="1">a</choice>
        <choice name="c2">b</choice>
        <choice name="c3">c</choice>
        <choice name="c4">d</choice>
        <choice name="c5">none of these</choice>
    </answer>
    <p>$a.shuffleOrder $a.preserveLastChoice $a.inline: $a.currentResponse $a.creditAchieved</p>
expect: { shows: "[answer] true true true: ＿ 0" }
steps:
    - { do: choose, name: a, index: 5, expect: { shows: "[answer] true true true: none of these 0" } }
    - { do: choose, name: a, text: a, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] true true true: a 1" } }
expectedFailures:
    cells:
        ref: "#2995"
        reason: "inline on an answer is cells-unsupported-attribute, and shuffleOrder, preserveLastChoice and inline are no properties; the response is the choice's place (#3762)"
        fails:
            - "after the load (variant 1): shows"
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"a\" shuffleOrder preserveLastChoice inline>'
            - 'unexpected error cells-unknown-prop at "$a.shuffleOrder"'
            - 'unexpected error cells-unknown-prop at "$a.preserveLastChoice"'
            - 'unexpected error cells-unknown-prop at "$a.inline"'
            - "after step 1 (choose) (variant 1): shows"
            - "after step 3 (submit) (variant 1): shows"
            - "after the load (variant 2): shows"
            - "after step 1 (choose) (variant 2): shows"
            - "after step 3 (submit) (variant 2): shows"
            - "after the load (variant 3): shows"
            - "after step 1 (choose) (variant 3): shows"
            - "after step 3 (submit) (variant 3): shows"
```

```yaml case
principle: CHOICES-2.10
name: preserveLastChoice written on an answer keeps its last choice last, and the two variants swap the others
doenetML: |
    <answer name="a" shuffleOrder preserveLastChoice><choice credit="1">a</choice><choice>b</choice><choice>c</choice></answer>
    <p name="p">$a.currentResponse</p>
expect: {}
steps:
    - { do: load, variant: 1, expect: {} }
    - { do: choose, name: a, index: 1, expect: { showsOf: [{ name: p, shows: "«x»" }] } }
    - { do: choose, name: a, index: 2, expect: { showsOf: [{ name: p, shows: "«y»" }] } }
    - { do: choose, name: a, index: 3, expect: { showsOf: [{ name: p, shows: "c" }] } }
    - { do: load, variant: 2, expect: {} }
    - { do: choose, name: a, index: 1, expect: { showsOf: [{ name: p, shows: "«y»" }] } }
    - { do: choose, name: a, index: 2, expect: { showsOf: [{ name: p, shows: "«x»" }] } }
    - { do: choose, name: a, index: 3, expect: { showsOf: [{ name: p, shows: "c" }] } }
expectedFailures:
    cells:
        ref: "#3762"
        reason: "the response is the choice's place, not its text"
        fails:
            - "after step 4 (choose): p shows"
            - "after step 6 (choose): p shows"
            - "after step 7 (choose): p shows"
            - "after step 8 (choose): p shows"
```

```yaml case
principle: CHOICES-2.10
name: preserveLastChoice="false" written on an answer with choices lets the last choice move
doenetML: |
    <answer name="a" shuffleOrder preserveLastChoice="false"><choice credit="1">a</choice><choice>b</choice></answer>
    <p name="p">$a.currentResponse</p>
expect: {}
steps:
    - { do: load, variant: 1, expect: {} }
    - { do: choose, name: a, index: 1, expect: { showsOf: [{ name: p, shows: "«x»" }] } }
    - { do: choose, name: a, index: 2, expect: { showsOf: [{ name: p, shows: "«y»" }] } }
    - { do: load, variant: 2, expect: {} }
    - { do: choose, name: a, index: 1, expect: { showsOf: [{ name: p, shows: "«y»" }] } }
    - { do: choose, name: a, index: 2, expect: { showsOf: [{ name: p, shows: "«x»" }] } }
expectedFailures:
    cells:
        ref: "#3762"
        reason: "the response is the choice's place, not its text"
        fails:
            - "after step 5 (choose): p shows"
            - "after step 6 (choose): p shows"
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
    - { do: typeMath, name: a, value: "x+2\\pi+3\\gamma+4\\mu+5\\xi+6\\eta", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 1 0" } }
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
    - { do: typeMath, name: a, value: "", expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: typeMath, name: b, value: "", expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: warning, marks: <answer name="a">x^</answer> }, { level: warning, marks: <answer name="b" symbolicEquality>x^</answer> }, { level: warning, marks: <answer name="d" matchBlanks>x^</answer> }] } }
    - do: submit
      name: b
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
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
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
    - { do: typeMath, name: mi, value: '\sqrt[3]{-2}', expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 0" }] } }
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0" }] } }
    - { do: typeMath, name: mi, value: '-\sqrt[3]{2}', expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: p, expect: {} }
    - { do: submit, name: n, expect: {} }
    - { do: submit, name: r, expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 0" }] } }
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
    - { do: typeMath, name: m1, value: "0.5", expect: {} }
    - { do: typeMath, name: m2, value: "0.5", expect: {} }
    - { do: typeMath, name: m3, value: "0.99", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 1 1 1" } }
    - { do: typeMath, name: m1, value: "-2", expect: {} }
    - { do: typeMath, name: m2, value: "x", expect: {} }
    - { do: typeMath, name: m3, value: "-2", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 0 0 0" } }
    - { do: typeMath, name: m1, value: "x", expect: {} }
    - { do: typeMath, name: m2, value: "x-x", expect: {} }
    - { do: typeMath, name: m3, value: "x-x", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 0 1 1" } }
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
    - { do: typeMath, name: mi3, value: "7", expect: {} }
    - { do: submit, name: a, expect: { shows: "[y] [y] [7] [answer] 1" } }
    - { do: typeMath, name: mi2, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[y] [z] [7] [answer] 0" } }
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
            - "after step 20 (submit): shows"
            - "after step 22 (submit): shows"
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
        ref: "#3780"
        reason: "the comma entry is a blank, as on the JavaScript core, but with no info"
        fails:
            - 'after step 3 (typeMath): no info at "<mathInput name=\"mi\"/>"'
            - 'after step 4 (submit): no info at "<mathInput name=\"mi\"/>"'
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
    - { do: typeMath, name: el, value: c, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "0" }] } }
    - { do: typeMath, name: s, value: "\\{a,b,c,d,e,f,g\\}", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "1" }] } }
    - { do: typeMath, name: el, value: g, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "1" }] } }
    - { do: typeMath, name: el, value: "2", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "0" }] } }
    - { do: typeMath, name: s, value: "\\{(x+y)/2, e^{x^2+y}, (1,2,3) \\}", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "0" }] } }
    - { do: typeMath, name: el, value: "(1,2,3)", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "1" }] } }
    - { do: typeMath, name: el, value: "e^{x^2+y}", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "1" }] } }
    - { do: typeMath, name: el, value: "e^{x^2}", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "0" }] } }
    - { do: typeMath, name: el, value: "x+2y-x/2-3y/2", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: cr, shows: "1" }] } }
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
  - { do: drag, name: A, to: [-3, 9], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [1] [2] [graph: point] [answer] 0.6" } }
  - { do: drag, name: A, to: [-3.5, 8], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) [1] [2] [graph: point] [answer] 1" } }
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
    - { do: typeMath, name: resp, value: '\sqrt{x^2-1}^2', expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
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
    - { do: typeMath, name: resp, value: "4x^2-4", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "(3x-3)(8x+8)/6", expect: {} }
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
    - { do: typeMath, name: resp, value: '4\sqrt{x^2+4x+4}^2', expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: resp, value: "4(x+2)^2", expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: resp, value: '\sqrt{4x^2+16x+16}^2', expect: {} }
    - { do: submit, name: check, expect: { references: [{ ref: $check.creditAchieved, value: 0 }] } }
expectedFailures:
    cells:
        ref: "#3717"
        reason: "isnumber() in a condition is false for a number, so 4(x+2)^2 takes the wrong case"
        fails:
            - "after step 10 (submit): $check.creditAchieved is"
            - "after step 16 (submit): $check.creditAchieved is"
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
credit (answer.match-partial). `simplifyOnCompare` and `expandOnCompare` act only under
`symbolicEquality`: where it doesn't apply, one written changes nothing and is a warning at it, as an
attribute that does nothing as written (DIAGNOSTICS-2.8). `matchByExactPositions` makes a comparison
ordered, with or without `matchPartial`: a response matches an `unordered` value only in the same
order, and an `unorderedCompare` written beside it is ignored, a warning at `unorderedCompare`.
Without `matchPartial`, and with nothing unordered to compare (no `unordered` value written, no
`unorderedCompare`), it changes nothing and is a warning at it (DIAGNOSTICS-2.8). A set's elements
have no positions, so a set compares as a set under it (ANSWERS-1.6), in whole or in part, and
where only sets are compared it changes nothing: a warning at it.

```yaml case
name: simplifyOnCompare and expandOnCompare without symbolicEquality change nothing, with a warning
doenetML: |
    <answer name="a" simplifyOnCompare="true">x^2+2x+1</answer>
    <answer name="b" expandOnCompare="true">x^2+2x+1</answer>
    <answer name="c" symbolicEquality simplifyOnCompare expandOnCompare>x^2+2x+1</answer>
    <answer name="d" symbolicEquality>x^2+2x+1</answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect:
    shows: "[answer] [answer] [answer] [answer] 0 0 0 0"
    diagnostics:
        - { level: warning, marks: 'simplifyOnCompare="true"' }
        - { level: warning, marks: 'expandOnCompare="true"' }
steps:
    - do: typeMath
      name: a
      value: (x+1)^2
      expect:
          diagnostics:
              - { level: warning, marks: 'simplifyOnCompare="true"' }
              - { level: warning, marks: 'expandOnCompare="true"' }
    - do: typeMath
      name: b
      value: (x+1)^2
      expect:
          diagnostics:
              - { level: warning, marks: 'simplifyOnCompare="true"' }
              - { level: warning, marks: 'expandOnCompare="true"' }
    - do: typeMath
      name: c
      value: (x+1)^2
      expect:
          diagnostics:
              - { level: warning, marks: 'simplifyOnCompare="true"' }
              - { level: warning, marks: 'expandOnCompare="true"' }
    - do: typeMath
      name: d
      value: (x+1)^2
      expect:
          diagnostics:
              - { level: warning, marks: 'simplifyOnCompare="true"' }
              - { level: warning, marks: 'expandOnCompare="true"' }
    - do: submit
      name: a
      expect:
          diagnostics:
              - { level: warning, marks: 'simplifyOnCompare="true"' }
              - { level: warning, marks: 'expandOnCompare="true"' }
    - do: submit
      name: b
      expect:
          diagnostics:
              - { level: warning, marks: 'simplifyOnCompare="true"' }
              - { level: warning, marks: 'expandOnCompare="true"' }
    - do: submit
      name: c
      expect:
          diagnostics:
              - { level: warning, marks: 'simplifyOnCompare="true"' }
              - { level: warning, marks: 'expandOnCompare="true"' }
    - do: submit
      name: d
      expect:
          shows: "[answer] [answer] [answer] [answer] 1 1 1 0"
          diagnostics:
              - { level: warning, marks: 'simplifyOnCompare="true"' }
              - { level: warning, marks: 'expandOnCompare="true"' }
expectedFailures:
    js:
        ref: "#3752"
        reason: "the warnings (w0071) mark the whole answer, not the attribute"
        fails:
            - 'no warning at "simplifyOnCompare'
            - 'no warning at "expandOnCompare'
            - 'unexpected warning doenet-w0071 at "<answer name=\"a\" simplifyOnCompare=\"true\">'
            - 'unexpected warning doenet-w0071 at "<answer name=\"b\" expandOnCompare=\"true\">x^2+2x+1</'
    cells:
        ref: "#3753"
        reason: "no warning at simplifyOnCompare; expandOnCompare on an answer is refused without symbolicEquality and not applied with it"
        fails:
            - "after the load: shows"
            - 'no warning at "simplifyOnCompare'
            - 'no warning at "expandOnCompare'
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"b\" expandOnCompare=\"true\">x^2+2x+1</'
            - "after step 8 (submit): shows"
```

```yaml case
name: matchByExactPositions makes a comparison ordered without matchPartial too, with a warning where it changes nothing
doenetML: |
    <setup><math name="u" unordered>(1,2,3)</math></setup>
    <mathInput name="resp"/>
    <answer name="a"><award matchByExactPositions><when>$resp = $u</when></award></answer>
    <answer name="b"><award matchByExactPositions unorderedCompare><when>$resp = (1,2,3)</when></award></answer>
    <answer name="c"><award matchByExactPositions="true"><when>$resp = (1,2,3)</when></award></answer>
    <answer name="d"><award><when>$resp = $u</when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect:
    shows: "[] [answer] [answer] [answer] [answer] 0 0 0 0"
    diagnostics:
        - { level: warning, marks: unorderedCompare }
        - { level: warning, marks: 'matchByExactPositions="true"' }
steps:
    - do: typeMath
      name: resp
      value: (3,1,2)
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
              - { level: warning, marks: 'matchByExactPositions="true"' }
    - do: submit
      name: a
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
              - { level: warning, marks: 'matchByExactPositions="true"' }
    - do: submit
      name: b
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
              - { level: warning, marks: 'matchByExactPositions="true"' }
    - do: submit
      name: c
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
              - { level: warning, marks: 'matchByExactPositions="true"' }
    - do: submit
      name: d
      expect:
          shows: "[(3,1,2)] [answer] [answer] [answer] [answer] 0 0 0 1"
          diagnostics:
              - { level: warning, marks: unorderedCompare }
              - { level: warning, marks: 'matchByExactPositions="true"' }
    - do: typeMath
      name: resp
      value: (1,2,3)
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
              - { level: warning, marks: 'matchByExactPositions="true"' }
    - do: submit
      name: a
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
              - { level: warning, marks: 'matchByExactPositions="true"' }
    - do: submit
      name: b
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
              - { level: warning, marks: 'matchByExactPositions="true"' }
    - do: submit
      name: c
      expect:
          shows: "[(1,2,3)] [answer] [answer] [answer] [answer] 1 1 1 1"
          diagnostics:
              - { level: warning, marks: unorderedCompare }
              - { level: warning, marks: 'matchByExactPositions="true"' }
expectedFailures:
    js:
        ref: "#3751"
        reason: "no warning at an unorderedCompare beside matchByExactPositions, nor at a matchByExactPositions that changes nothing"
        fails:
            - 'no warning at "unorderedCompare"'
            - 'no warning at "matchByExactPositions=\"true\""'
    cells:
        ref: "#3751"
        reason: "no warning at an unorderedCompare beside matchByExactPositions, nor at a matchByExactPositions that changes nothing"
        fails:
            - 'no warning at "unorderedCompare"'
            - 'no warning at "matchByExactPositions=\"true\""'
```

```yaml case
name: a set compares as a set under matchByExactPositions, which there is a warning
doenetML: |
    <answer name="a"><mathInput prefill="{3,1,2}"/><award matchByExactPositions="true">{1,2,3}</award></answer>
    <answer name="b"><mathInput prefill="{3,1,2}"/><award matchPartial matchByExactPositions="true">{1,2,4}</award></answer>
    <answer name="c"><mathInput prefill="{3,1,4}"/><award>{1,2,3}</award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect:
    shows: "[answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: warning, marks: matchByExactPositions="true" }
        - { level: warning, marks: matchByExactPositions="true" }
steps:
    - do: submit
      name: a
      expect:
          diagnostics:
              - { level: warning, marks: matchByExactPositions="true" }
              - { level: warning, marks: matchByExactPositions="true" }
    - do: submit
      name: b
      expect:
          diagnostics:
              - { level: warning, marks: matchByExactPositions="true" }
              - { level: warning, marks: matchByExactPositions="true" }
    - do: submit
      name: c
      expect:
          references:
              - { ref: $a.creditAchieved, value: 1 }
              - { ref: $b.creditAchieved, value: 0.6666666666666666 }
              - { ref: $c.creditAchieved, value: 0 }
          diagnostics:
              - { level: warning, marks: matchByExactPositions="true" }
              - { level: warning, marks: matchByExactPositions="true" }
expectedFailures:
    js:
        ref: "#3757"
        reason: "a set is compared in order under matchByExactPositions, with no warning"
        fails:
            - 'after the load: no warning at "matchByExactPositions=\"true\"'
            - 'after step 1 (submit): no warning at "matchByExactPositions=\"true\"'
            - 'after step 2 (submit): no warning at "matchByExactPositions=\"true\"'
            - "after step 3 (submit): $a.creditAchieved is"
            - "after step 3 (submit): $b.creditAchieved is"
            - 'after step 3 (submit): no warning at "matchByExactPositions=\"true\"'
    cells:
        ref: "#3757"
        reason: "a set is compared in order under matchByExactPositions, with no warning"
        fails:
            - 'after the load: no warning at "matchByExactPositions=\"true\"'
            - 'after step 1 (submit): no warning at "matchByExactPositions=\"true\"'
            - 'after step 2 (submit): no warning at "matchByExactPositions=\"true\"'
            - "after step 3 (submit): $a.creditAchieved is"
            - "after step 3 (submit): $b.creditAchieved is"
            - 'after step 3 (submit): no warning at "matchByExactPositions=\"true\"'
```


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
            - "after step 2 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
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
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
```

```yaml case
name: written content with a subscript and no base matches a blank base typed only under matchBlanks
doenetML: |
    <answer name="a">_6^14C</answer>
    <answer name="b" matchBlanks>_6^14C</answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: a, value: "_6^{14}C", expect: {} }
    - { do: typeMath, name: b, value: "_6^{14}C", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 1" } }
    - { do: typeMath, name: a, value: "C_6^{14}", expect: {} }
    - { do: typeMath, name: b, value: "C_6^{14}", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0 0" } }
expectedFailures:
    cells:
        ref: "#3700"
        reason: "the answers are refused: cells-bad-math"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-bad-math at "<answer name=\"a\">_6^14C</answer>'
            - 'unexpected error cells-bad-math at "<answer name=\"b\" matchBlanks>_6^14C</'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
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
    - { do: typeMath, name: resp, value: x^2+5+x^2+3x^2+11, expect: {} }
    - { do: submit, name: sc, expect: { showsOf: [{ name: cr, shows: "1" }] } }
    - { do: typeMath, name: resp, value: 1x^2+2-0x^2+3+3x^2+x^2+7+4, expect: {} }
    - { do: submit, name: sc, expect: { showsOf: [{ name: cr, shows: "0" }] } }
expectedFailures:
    cells:
        ref: "#3710"
        reason: "a <when>'s symbolicEquality and simplifyOnCompare aren't read: errors beside it, and it compares numerically"
        fails:
            - "after step 4 (submit): cr shows"
            - 'unexpected error cells-unsupported-attribute at "<when symbolicEquality'
            - "after step 8 (submit): cr shows"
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
    - { do: typeMath, name: resp2, value: '(2x-3)(4-x) + \sin(x)^2+\cos(x)^2', expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 1 1" }] } }
    - { do: typeMath, name: resp2, value: (2x-3)(4-x), expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 0 0" }] } }
    - { do: typeMath, name: resp2, value: '-2x^2+11x-12 + \sin(x)^2+\cos(x)^2', expect: {} }
    - { do: submit, name: s2, expect: {} }
    - { do: submit, name: n2, expect: { showsOf: [{ name: cr, shows: "0 1 1 1" }] } }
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
    - { do: typeMath, name: resp2, value: '-5\exp(-t)', expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: x, expect: {} }
    - { do: submit, name: es, expect: {} }
    - { do: submit, name: xs, expect: { showsOf: [{ name: cr, shows: "0 0 1 1 1 1" }] } }
    - { do: typeMath, name: resp2, value: 5e^(-t), expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: x, expect: {} }
    - { do: submit, name: es, expect: {} }
    - { do: submit, name: xs, expect: { showsOf: [{ name: cr, shows: "0 0 0 0 0 0" }] } }
    - { do: typeMath, name: resp2, value: '-5/\exp(t)', expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: x, expect: {} }
    - { do: submit, name: es, expect: {} }
    - { do: submit, name: xs, expect: { showsOf: [{ name: cr, shows: "0 0 1 1 1 1" }] } }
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
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansW, expect: {} }
    - { do: submit, name: ansF, expect: {} }
    - { do: submit, name: ansN, expect: { showsOf: [{ name: cr, shows: "0.75 0.75 0" }] } }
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
            - "after step 30 (submit): cr shows"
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
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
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
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "3", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.5 0" }] } }
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansS, expect: { showsOf: [{ name: cr, shows: "0.75 0" }] } }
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
            - "after step 20 (submit): cr shows"
            - "after step 24 (submit): cr shows"
```

```yaml case
name: an award with numSignErrorsMatched gives its credit to a sign error, recorded at the submission
doenetML: |
    <answer name="ans"><award name="aw1">x^2-2x+3</award><award name="aw2" credit="0.5" numSignErrorsMatched="1">x^2-2x+3</award></answer>
    <p>$ans.creditAchieved | $aw1.creditAchieved $aw2.creditAchieved | $aw1.fractionSatisfied $aw2.fractionSatisfied</p>
expect: { shows: "[answer] 0 | 0 0 | 0 0" }
steps:
    - { do: typeMath, name: ans, value: x^2-2x+3, expect: { shows: "[answer] 0 | 0 0 | 0 0" } }
    - { do: submit, name: ans, expect: { shows: "[answer] 1 | 1 0.5 | 1 1" } }
    - { do: typeMath, name: ans, value: x^2-2x-3, expect: { shows: "[answer] 1 | 1 0.5 | 1 1" } }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.5 | 0 0.5 | 0 1" } }
    - { do: typeMath, name: ans, value: x^2+2x-3, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0 | 0 0 | 0 0" } }
expectedFailures:
    cells:
        ref: "#2990, #3761"
        reason: "numSignErrorsMatched is refused on an award (#2990), and an award has no creditAchieved (#3761)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<award name=\"aw2\" credit=\"0.5\" numSignErrorsMatched=\"1'
            - 'unexpected error cells-unknown-prop at "$aw1.creditAchieved"'
            - 'unexpected error cells-unknown-prop at "$aw2.creditAchieved"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (submit): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
```

### answer.match-partial: `matchPartial` gives credit for the part of a response that matches

**Statement.** With `matchPartial`, written on the answer, an award or the award's `<when>`
(answer.compare-settings), an award that a response doesn't match whole credits the part of it that
matches, times the award's `credit`:

- **A tuple, an array or a list** earns the number of entries matched in order, over the larger of
  the two counts: against `(1,2,3)`, `(1,3)` earns 2/3, `(1,2,a,3)` 3/4 and `(3,2,1,3)` 1/2. With
  `matchByExactPositions` only an entry in its own place counts (`(1,3)` earns 1/3, `(3,1,2)`
  nothing), even against an `unordered` value; `unorderedCompare` written beside it is ignored, a
  warning at `unorderedCompare` (DIAGNOSTICS-2.8). Without it, against an `unordered` value or with
  `unorderedCompare`, order doesn't count (`(3,2,1,3)` earns 3/4). A tuple doesn't match an array or
  a list in part. Several inputs compared as a list in a `<when>` (of maths, texts or booleans) earn credit the same way, and with
  an allowed error each entry is compared with it (`boolean.allowed-error`).
- **A set** earns the number of its distinct elements matched, over the larger count
  (`{3,a,2,1}` earns 3/4 of `{1,2,3}`, `{2,1}` 2/3); a lone value earns nothing against a set
  (ANSWERS-1.6).
- **An interval** earns half for each end it matches when its brackets are the interval's (`(3,2)`
  earns 1/2 of `(1,2)`); one with other brackets, one whose ends are the award's swapped (`[2,1)`
  against `[1,2)`), and a lone number earn nothing. A tuple compared with an interval is read as an interval, as it is read as
  a vector when compared with a vector, so `(2,1)` against the open interval `(1,2)` matches in no
  place and earns nothing, whether it is typed as a tuple or an interval.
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
    - { do: typeMath, name: o, value: "(42, (32.04x+c)^3)", expect: {} }
    - { do: typeMath, name: u, value: "(42, (32.04x+c)^3)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 0.5 0.5" } }
    - { do: typeMath, name: o, value: "(42.3, (32.01x+c)^3)", expect: {} }
    - { do: typeMath, name: u, value: "(42.3, (32.01x+c)^3)", expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { shows: "[answer] [answer] 0.5 0.5" } }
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
    - { do: typeMath, name: mi1, value: "42", expect: {} }
    - { do: typeMath, name: mi2, value: (32.04x+c)^3, expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "0.5 0.5" }] } }
    - { do: typeMath, name: mi1, value: "42.3", expect: {} }
    - { do: typeMath, name: mi2, value: (32.01x+c)^3, expect: {} }
    - { do: submit, name: o, expect: {} }
    - { do: submit, name: u, expect: { showsOf: [{ name: cr, shows: "0.5 0.5" }] } }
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
    <answer name="ansBS"><award><when>$m1 = (1,2) and <boolean unorderedCompare>$m2 = (3,4)</boolean></when></award></answer>
    <p name="cr">$ansP.creditAchieved $ansB.creditAchieved $ansS.creditAchieved $ansBS.creditAchieved</p>
expect: { showsOf: [{ name: cr, shows: "0 0 0 0" }] }
steps:
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansBS, expect: { showsOf: [{ name: cr, shows: "1 1 1 1" }] } }
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansBS, expect: { showsOf: [{ name: cr, shows: "0.75 0.75 0 0" }] } }
    - { do: typeMath, name: m1, value: "2", expect: {} }
    - { do: typeMath, name: m2, value: "3", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansBS, expect: { showsOf: [{ name: cr, shows: "0.5 0.25 0 0" }] } }
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(3,4)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansBS, expect: { showsOf: [{ name: cr, shows: "0.75 0.75 0 0" }] } }
    - { do: typeMath, name: m1, value: "(2,1)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansBS, expect: { showsOf: [{ name: cr, shows: "0.75 0.75 0 0" }] } }
    - { do: typeMath, name: m1, value: "(1,2)", expect: {} }
    - { do: typeMath, name: m2, value: "(4,3)", expect: {} }
    - { do: submit, name: ansP, expect: {} }
    - { do: submit, name: ansB, expect: {} }
    - { do: submit, name: ansS, expect: {} }
    - { do: submit, name: ansBS, expect: { showsOf: [{ name: cr, shows: "1 1 1 1" }] } }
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
    - { do: typeMath, name: mi, value: '\langle 1,2 \rangle,\langle 3,4 \rangle', expect: {} }
    - { do: submit, name: a0, expect: {} }
    - { do: submit, name: b0, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: b1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: b2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: b3, expect: { showsOf: [{ name: cr, shows: "1 1 1 1 1 1 1 1" }] } }
    - { do: typeMath, name: mi, value: '\langle 1,2 \rangle', expect: {} }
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
  - { do: drag, name: A, to: [4.9, -1.1], expect: {} }
  - { do: drag, name: B, to: [-2.3, -3.4], expect: {} }
  - { do: submit, name: u, expect: {} }
  - { do: submit, name: o, expect: {} }
  - { do: submit, name: ul, expect: {} }
  - { do: submit, name: ol, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] [answer] [answer] [answer] 0 0 0 0" } }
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
  - { do: drag, name: A, to: [4.9, -1.1], expect: {} }
  - { do: drag, name: B, to: [-2.3, -3.4], expect: {} }
  - { do: submit, name: a, expect: { shows: "(-4.1,7.4) (6.8,9.1) [graph: point, point] [answer] 0" } }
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
  - { do: typeMath, name: n, value: "3", expect: {} }
  - { do: drag, name: "r[3].P", to: [-4, 7.6], expect: {} }
  - { do: submit, name: a, expect: { references: [ { ref: $a.creditAchieved, value: 0.6666666666666666 } ] } }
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

```yaml case
name: a list of maths made of the points of a repeat in a repeat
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
  <p><answer name="a"><award matchPartial unorderedCompare referencesAreResponses="$r"><when><list type="math">$r</list> = <list type="math">$goal1 $goal2</list></when></award></answer></p>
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
  - { do: drag, name: "r[1].P", to: [1, 1], expect: {} }
  - { do: submit, name: a, expect: { references: [ { ref: $a.creditAchieved, value: 0.5 } ] } }
  - { do: drag, name: "r[2].P", to: [2, 1], expect: {} }
  - { do: submit, name: a, expect: { references: [ { ref: $a.creditAchieved, value: 0 } ] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a <list> inside a <when> is cells-unsupported"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><award matchPartial unorderedCompare referencesAreResponses=\"$r\"><when><list'
            - "after step 3 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: matchByExactPositions counts entries in place, even against an unordered value, and unorderedCompare beside it is a warning
doenetML: |
    <setup><math name="u" unordered>(1,2,3)</math></setup>
    <mathInput name="resp"/>
    <answer name="a"><award matchPartial matchByExactPositions><when>$resp = $u</when></award></answer>
    <answer name="b"><award matchPartial matchByExactPositions unorderedCompare><when>$resp = (1,2,3)</when></award></answer>
    <answer name="c"><award matchPartial><when>$resp = $u</when></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect:
    shows: "[] [answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: warning, marks: unorderedCompare }
steps:
    - do: typeMath
      name: resp
      value: (3,1,2)
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
    - do: submit
      name: a
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
    - do: submit
      name: b
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
    - do: submit
      name: c
      expect:
          shows: "[(3,1,2)] [answer] [answer] [answer] 0 0 1"
          diagnostics:
              - { level: warning, marks: unorderedCompare }
    - do: typeMath
      name: resp
      value: (1,3,2)
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
    - do: submit
      name: a
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
    - do: submit
      name: b
      expect:
          diagnostics:
              - { level: warning, marks: unorderedCompare }
    - do: submit
      name: c
      expect:
          references:
              - { ref: $a.creditAchieved, value: 0.3333333333333333 }
              - { ref: $b.creditAchieved, value: 0.3333333333333333 }
              - { ref: $c.creditAchieved, value: 1 }
          diagnostics:
              - { level: warning, marks: unorderedCompare }
expectedFailures:
    js:
        ref: "#3751"
        reason: "no warning at unorderedCompare"
        fails:
            - 'after the load: no warning at "unorderedCompare'
            - 'after step 1 (typeMath): no warning at "unorderedCompare'
            - 'after step 2 (submit): no warning at "unorderedCompare'
            - 'after step 3 (submit): no warning at "unorderedCompare'
            - 'after step 4 (submit): no warning at "unorderedCompare'
            - 'after step 5 (typeMath): no warning at "unorderedCompare'
            - 'after step 6 (submit): no warning at "unorderedCompare'
            - 'after step 7 (submit): no warning at "unorderedCompare'
            - 'after step 8 (submit): no warning at "unorderedCompare'
    cells:
        ref: "#3751"
        reason: "no warning at unorderedCompare"
        fails:
            - 'after the load: no warning at "unorderedCompare'
            - 'after step 1 (typeMath): no warning at "unorderedCompare'
            - 'after step 2 (submit): no warning at "unorderedCompare'
            - 'after step 3 (submit): no warning at "unorderedCompare'
            - 'after step 4 (submit): no warning at "unorderedCompare'
            - 'after step 5 (typeMath): no warning at "unorderedCompare'
            - 'after step 6 (submit): no warning at "unorderedCompare'
            - 'after step 7 (submit): no warning at "unorderedCompare'
            - 'after step 8 (submit): no warning at "unorderedCompare'
```

```yaml case
name: a tuple against an interval is read as an interval, and matches by place
doenetML: |
    <mathInput name="resp"/>
    <answer name="i"><award matchPartial><when>$resp = <math createIntervals>(1,2)</math></when></award></answer>
    <p>$i.creditAchieved</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: typeMath, name: resp, value: "(2,1)", expect: {} }
    - { do: submit, name: i, expect: { shows: "[(2,1)] [answer] 0" } }
    - { do: typeMath, name: resp, value: "(3,2)", expect: {} }
    - { do: submit, name: i, expect: { shows: "[(3,2)] [answer] 0.5" } }
expectedFailures:
    cells:
        ref: "#3772"
        reason: "(2,1) earns half of the open interval (1,2)"
        fails:
            - "after step 2 (submit): shows"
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
    - { do: typeMath, name: b, value: xyz, expect: {} }
    - { do: typeMath, name: c, value: xyz, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 1 1 1" } }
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
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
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
            - "after step 3 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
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
    <answer name="g"><math>4E3</math></answer>
    <answer name="h"><award><math>4E3</math></award></answer>
    <p>$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved $e.creditAchieved $f.creditAchieved $g.creditAchieved $h.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0 0" }
steps:
    - { do: typeMath, name: a, value: "4000", expect: {} }
    - { do: typeMath, name: b, value: "4000", expect: {} }
    - { do: typeMath, name: c, value: "4000", expect: {} }
    - { do: typeMath, name: d, value: "4000", expect: {} }
    - { do: typeMath, name: e, value: "4000", expect: {} }
    - { do: typeMath, name: f, value: "4000", expect: {} }
    - { do: typeMath, name: g, value: "4000", expect: {} }
    - { do: typeMath, name: h, value: "4000", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - { do: submit, name: g, expect: {} }
    - { do: submit, name: h, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 1 1 1 1 0 0" } }
    - { do: typeMath, name: a, value: "4E3", expect: {} }
    - { do: typeMath, name: b, value: "4E3", expect: {} }
    - { do: typeMath, name: c, value: "4E3", expect: {} }
    - { do: typeMath, name: d, value: "4E3", expect: {} }
    - { do: typeMath, name: e, value: "4E3", expect: {} }
    - { do: typeMath, name: f, value: "4E3", expect: {} }
    - { do: typeMath, name: g, value: "4E3", expect: {} }
    - { do: typeMath, name: h, value: "4E3", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: e, expect: {} }
    - { do: submit, name: f, expect: {} }
    - { do: submit, name: g, expect: {} }
    - { do: submit, name: h, expect: { shows: "[answer] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 1 1 1 1 1 1 1" } }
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
            - "after step 16 (submit): shows"
            - "after step 32 (submit): shows"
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
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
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
  <setup><function name="f">cos(2*pi*x)</function></setup>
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
expect: { shows: "[0] [1] [1] 1 \\cos(\\frac{2 \\pi (x - 0)}{1}) [answer] 0" }
steps:
  - { do: typeMath, name: offset, value: "3", expect: {} }
  - { do: typeMath, name: period, value: "2", expect: {} }
  - { do: typeMath, name: magnitude, value: "0.5", expect: {} }
  - { do: typeMath, name: x, value: "7", expect: {} }
  - { do: submit, name: a, expect: { shows: "[3] [2] [0.5] 0.5 \\cos(\\frac{2 \\pi (x - 3)}{2}) [answer] 0.5" } }
  - { do: typeMath, name: magnitude, value: "2", expect: { shows: "[3] [2] [2] 2 \\cos(\\frac{2 \\pi (x - 3)}{2}) [answer] 0.5" } }
  - { do: submit, name: a, expect: { shows: "[3] [2] [2] 2 \\cos(\\frac{2 \\pi (x - 3)}{2}) [answer] 1" } }
  - { do: typeMath, name: x, value: "6", expect: {} }
  - { do: submit, name: a, expect: { shows: "[3] [2] [2] 2 \\cos(\\frac{2 \\pi (x - 3)}{2}) [answer] 0" } }
  - { do: typeMath, name: x, value: "10/3", expect: {} }
  - { do: submit, name: a, expect: { references: [ { ref: $a.creditAchieved, value: 1 } ] } }
expectedFailures:
    cells:
        ref: "#3719, #3645"
        reason: "$$f($x) of a function whose formula reads an input is cells-unsupported; a function in text shows a blank"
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

What an answer's responses are, and what a submission records. That an answer's responses are its
inputs, reached by name in a record, is ANSWERS-1.2's; that one with no input records the
references in its awards, ANSWERS-2.1's; that each response has a type decided at load, TYPES-2.2,
TYPES-2.3 and TYPES-2.4's; that credit records the last submission, ANSWERS-1.1's; and that an
award can only be copied, ANSWERS-2.2's. Their cases are under those principles. What is the
answer's own is stated here: how the author says which values are responses, `forAnswer`, the
current and the submitted response, `justSubmitted`, an award that reads its own answer's response,
`displayDigitsForResponses`, and an answer made with `extend` or `copy`.

### answer.designated-responses: `isResponse`, `referencesAreResponses` and `<considerAsResponses>` say which values are responses

**Statement.** An answer's responses are the inputs written in it or naming it with `forAnswer`
(ANSWERS-1.2), and, with none, every reference in its awards (ANSWERS-2.1). An author can say which
values are responses instead, three ways: `isResponse` on a component written in an award (a
`<math extend="$mi" isResponse/>`, `isResponse` written with no value being true);
`referencesAreResponses` on an award, naming references, each reference in the award that reaches
what one of them names being a response (answer.references-are-responses); and a
`<considerAsResponses>` written in the answer, each component in it being a response
(answer.consider-as-responses). Once any value is designated, only the designated values and the
answer's inputs are responses, and a reference that isn't one is no field of the record
(ANSWERS-1.2). Designating changes no credit: the awards compare what they compare.
`isResponse` designates only a component written in an award: on one written elsewhere, which an
award references, it designates nothing, and is a warning at the attribute (DIAGNOSTICS-2.1): it is ignored, so what it is
written on, and what that holds, reads `isResponse` as `false`, as with no `isResponse` (DIAGNOSTICS-2.8). On a
repeat written in an award, it designates each iteration.

```yaml case
name: components marked isResponse are the responses, and the other references are not
doenetML: |
    <mathInput name="mi1"/> <mathInput name="mi2"/>
    <answer name="a">
      <award><when><math><math extend="$mi1" isResponse />+<math extend="$mi2" isResponse /></math> = <math>3x</math></when></award>
      <award credit="0.5"><when><math>$mi1+$mi2</math> = <math>3</math></when></award>
    </answer>
    <p>$a.numSubmittedResponses $a.creditAchieved</p>
expect: { shows: "[] [] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: 3-x, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[x] [3 - x] [answer] 2 0.5" }
    - { do: typeMath, name: mi2, value: 2x, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[x] [2x] [answer] 2 1" }
    - { do: typeMath, name: mi1, value: y, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[y] [2x] [answer] 2 0" }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "isResponse is refused, so every reference is a response, and numSubmittedResponses is unknown (#2991)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<math extend=\"$mi1\" isResponse />'
            - 'unexpected error cells-unsupported-attribute at "<math extend=\"$mi2\" isResponse />'
            - 'unexpected error cells-unknown-prop at "$a.numSubmittedResponses'
            - "after step 3 (submit): shows"
            - "after step 5 (submit): shows"
            - "after step 7 (submit): shows"
```

```yaml case
name: texts marked isResponse are the responses
doenetML: |
    <textInput name="ti1"/> <textInput name="ti2"/>
    <answer name="a">
      <award><when><text><text extend="$ti1" isResponse /> <text extend="$ti2" isResponse /></text> = <text>rain snow</text></when></award>
      <award><when><text>$ti1 $ti2</text> = <text>snow rain</text></when></award>
      <award credit="0.5"><when>$ti1 = rain</when></award>
    </answer>
    <p>$a.numSubmittedResponses $a.creditAchieved</p>
expect: { shows: "[] [] [answer] 0 0" }
steps:
    - { do: typeText, name: ti1, value: rain, expect: {} }
    - { do: typeText, name: ti2, value: hail, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[rain] [hail] [answer] 2 0.5" }
    - { do: typeText, name: ti2, value: snow, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[rain] [snow] [answer] 2 1" }
    - { do: typeText, name: ti1, value: snow, expect: {} }
    - { do: typeText, name: ti2, value: rain, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[snow] [rain] [answer] 2 1" }
    - { do: typeText, name: ti1, value: fog, expect: {} }
    - { do: typeText, name: ti2, value: hail, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[fog] [hail] [answer] 2 0" }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "isResponse is refused, so every reference is a response, and numSubmittedResponses is unknown (#2991)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<text extend=\"$ti1\" isResponse />"'
            - 'unexpected error cells-unsupported-attribute at "<text extend=\"$ti2\" isResponse />"'
            - 'unexpected error cells-unknown-prop at "$a.numSubmittedResponses"'
            - "after step 3 (submit): shows"
            - "after step 5 (submit): shows"
            - "after step 8 (submit): shows"
            - "after step 11 (submit): shows"
```

```yaml case
name: booleans marked isResponse are the responses
doenetML: |
    <booleanInput name="bi1" /> <booleanInput name="bi2" />
    <boolean hide name="b">false</boolean>
    <answer name="a"><award><when><boolean extend="$bi1" isResponse /> = not $b and <boolean extend="$bi2" isResponse /> = $b</when></award></answer>
    <p>$a.numSubmittedResponses $a.creditAchieved</p>
expect: { shows: "[false] [false] [answer] 0 0" }
steps:
    - { do: setBoolean, name: bi1, value: true, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[true] [false] [answer] 2 1" }
    - { do: setBoolean, name: bi2, value: true, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[true] [true] [answer] 2 0" }
    - { do: setBoolean, name: bi1, value: false, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[false] [true] [answer] 2 0" }
    - { do: setBoolean, name: bi2, value: false, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[false] [false] [answer] 2 0" }
expectedFailures:
    cells:
        ref: "#3689"
        reason: "the booleans written in the <when> are left out of the comparison, a cells-bad-math at the answer; isResponse is refused too (#2982)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-bad-math at "<answer name=\"a\"><award><when><boolean'
            - 'unexpected error cells-unknown-prop at "$a.numSubmittedResponses'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: a subset of the reals marked isResponse is the one response, and earns nothing before a submission
doenetML: |
    <subsetOfReals name="sor">(0,1)</subsetOfReals>
    <answer name="a"><award><when><subsetOfReals extend="$sor" isResponse /> = (0,1)</when></award></answer>
    <p name="p">$a.creditAchieved $a.numResponses</p>
expect: { showsOf: [{ name: p, shows: "0 1" }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1 1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "1 1" }] } }
expectedFailures:
    cells:
        ref: "#4339"
        reason: "isResponse on a subsetOfReals is unsupported, and the answer has credit 1 before any submission; numResponses is unknown (#2991)"
        fails:
            - "after the load: p shows"
            - 'unexpected error cells-unsupported-attribute at "<subsetOfReals extend=\"$sor\" isResponse />"'
            - 'unexpected error cells-unknown-prop at "$a.numResponses"'
            - "after step 1 (submit): p shows"
            - "after step 2 (reload): p shows"
```

```yaml case
name: isResponse on a point's coordinate follows a drag
doenetML: |
    <mathInput name="mi" prefill="1" />
    <graph><point name="P">(0,0)</point></graph>
    <answer name="a"><award><when>$mi &lt; <math extend="$P.x" isResponse /></when></award></answer>
    <p>$a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[1] [graph] [answer] ＿ 0" }
steps:
    - { do: drag, name: P, to: [3, -3], expect: {} }
    - { do: submit, name: a, expect: { shows: "[1] [graph] [answer] 3 1" } }
    - { do: typeMath, name: mi, value: "4", expect: {} }
    - { do: submit, name: a, expect: { shows: "[4] [graph] [answer] 3 0" } }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "isResponse is refused, so every reference in the award is a response and the singular reads the first"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<math extend=\"$P.x\" isResponse />'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```

```yaml case
name: with nothing designated, every reference in the awards is a response
doenetML: |
    <mathInput name="min"/> <mathInput name="val"/>
    <answer name="a"><award><when>$val > $min</when></award></answer>
    <p>$a.submittedResponses.val $a.submittedResponses.min $a.creditAchieved</p>
expect: { shows: "[] [] [answer] ＿ ＿ 0" }
steps:
    - { do: typeMath, name: min, value: "2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[2] [] [answer] ＿ 2 0" } }
    - { do: typeMath, name: val, value: "3", expect: {} }
    - { do: submit, name: a, expect: { shows: "[2] [3] [answer] 3 2 1" } }
```

```yaml case
name: with referencesAreResponses, a reference it doesn't name is no response
doenetML: |
    <mathInput name="min"/> <mathInput name="val"/>
    <answer name="a"><award referencesAreResponses="$val"><when>$val > $min</when></award></answer>
    <p>$a.submittedResponse $a.creditAchieved</p>
    <p>$a.submittedResponses.min</p>
expect:
    shows: "[] [] [answer] ＿ 0 ⟦e0101⟧"
    diagnostics:
        - { level: error, marks: $a.submittedResponses.min, code: doenet-e0101 }
steps:
    - { do: typeMath, name: min, value: "2", expect: { diagnostics: [{ level: error, marks: $a.submittedResponses.min, code: doenet-e0101 }] } }
    - { do: typeMath, name: val, value: "3", expect: { diagnostics: [{ level: error, marks: $a.submittedResponses.min, code: doenet-e0101 }] } }
    - do: submit
      name: a
      expect:
          shows: "[2] [3] [answer] 3 1 ⟦e0101⟧"
          diagnostics:
              - { level: error, marks: $a.submittedResponses.min, code: doenet-e0101 }
    - { do: typeMath, name: val, value: "2", expect: { diagnostics: [{ level: error, marks: $a.submittedResponses.min, code: doenet-e0101 }] } }
    - do: submit
      name: a
      expect:
          shows: "[2] [2] [answer] 2 0 ⟦e0101⟧"
          diagnostics:
              - { level: error, marks: $a.submittedResponses.min, code: doenet-e0101 }
expectedFailures:
    cells:
        ref: "#3679"
        reason: "every reference stays a response: the singular is e0102 and the field of min is read"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$a.submittedResponses.min'
            - 'unexpected error doenet-e0102 at "$a.submittedResponse'
            - 'after step 1 (typeMath): no error at "$a.submittedResponses.min'
            - 'after step 2 (typeMath): no error at "$a.submittedResponses.min'
            - "after step 3 (submit): shows"
            - 'after step 3 (submit): no error at "$a.submittedResponses.min'
            - 'after step 4 (typeMath): no error at "$a.submittedResponses.min'
            - "after step 5 (submit): shows"
            - 'after step 5 (submit): no error at "$a.submittedResponses.min'
```

```yaml case
name: the inputs referencesAreResponses names, on one award or several, are the responses
doenetML: |
    <mathInput name="mi1"/><mathInput name="mi2"/><mathInput name="mi3"/>
    <answer name="a" numAwardsCredited="2">
      <award credit="0.4" referencesAreResponses="$mi1"><when>$mi1 > 3</when></award>
      <award credit="0.4" referencesAreResponses="$mi2"><when>$mi2 > 3</when></award>
      <award credit="0"><when>$mi3 > 3</when></award>
    </answer>
    <answer name="b"><award referencesAreResponses="$mi1 $mi2 $mi3" matchPartial><when>$mi1=x and $mi2=y and $mi3=z</when></award></answer>
    <p name="p">$a.submittedResponses.mi1 $a.submittedResponses.mi2 $a.creditAchieved | $b.submittedResponses.mi1 $b.submittedResponses.mi2 $b.submittedResponses.mi3 $b.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "＿ ＿ 0 | ＿ ＿ ＿ 0" }] }
steps:
    - { do: typeMath, name: mi1, value: "4", expect: {} }
    - { do: typeMath, name: mi2, value: "5", expect: {} }
    - { do: typeMath, name: mi3, value: z, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "4 5 0.8 | 4 5 z 0.333" }] } }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "x y 0 | x y z 1" }] } }
```

```yaml case
name: with considerAsResponses, the values it holds are the responses
doenetML: |
    <mathInput name="P"/> <mathInput name="Q"/>
    <answer name="a">
      <considerAsResponses>$P $Q</considerAsResponses>
      <award><when>$Q.x > $P.x and $Q.y > $P.y</when></award>
    </answer>
    <p>$a.submittedResponses.P $a.submittedResponses.Q $a.creditAchieved</p>
expect: { shows: "[] [] [answer] ＿ ＿ 0" }
steps:
    - { do: typeMath, name: P, value: "(2,3)", expect: {} }
    - { do: typeMath, name: Q, value: "(3,4)", expect: {} }
    - { do: submit, name: a, expect: { shows: "[(2,3)] [(3,4)] [answer] (2,3) (3,4) 1" } }
    - { do: typeMath, name: Q, value: "(3,1)", expect: {} }
    - { do: submit, name: a, expect: { shows: "[(2,3)] [(3,1)] [answer] (2,3) (3,1) 0" } }
expectedFailures:
    cells:
        ref: "#3702"
        reason: "a math input's y compared in the award is misread, so (3,1) earns 1; and the input's credit mark isn't kept through a save and reload (#3009)"
        fails:
            - "after step 5 (submit): shows"
            - "after a save and reload: <document> (the document's child 1)'s child 1 is {"
```

```yaml case
name: isResponse written with no value is true
doenetML: |
    <mathInput name="mi" prefill="x"/> <textInput name="ti" prefill="t"/> <number name="n">1</number>
    <answer name="a"><award><when><math extend="$mi" isResponse/> = x and <text isResponse>$ti</text> = t and $n = 1</when></award></answer>
    <p>$a.numSubmittedResponses $a.creditAchieved</p>
expect: { shows: "[x] [t] 1 [answer] 0 0" }
steps:
    - { do: submit, name: a, expect: { shows: "[x] [t] 1 [answer] 2 1" } }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "isResponse is refused, and numSubmittedResponses is unknown (#2991)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<math extend=\"$mi\" isResponse/>'
            - 'unexpected error cells-unsupported-attribute at "<text isResponse>$ti</text>'
            - 'unexpected error cells-unknown-prop at "$a.numSubmittedResponses'
            - "after step 1 (submit): shows"
```

```yaml case
name: isResponse written with no value on a collect makes what it collects responses
doenetML: |
    <mathInput name="mi" prefill="x"/><textInput name="ti" prefill="t"/><group name="g"><math>$mi</math></group>
    <answer name="a2"><award><when><collect from="$g" componentType="math" isResponse/> = x and <text isResponse>$ti</text> = t</when></award></answer>
    <p name="p">$a2.numSubmittedResponses $a2.creditAchieved</p>
expect: {}
steps:
    - { do: submit, name: a2, expect: { showsOf: [{ name: p, shows: "2 1" }] } }
expectedFailures:
    cells:
        ref: "#3668"
        reason: "a collect inside a when is refused, as one in an answer is, and numSubmittedResponses isn't a property (#2991)"
        fails:
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a2\"><award><when><collect'
            - 'after the load: unexpected error cells-unknown-prop at "$a2.numSubmittedResponses"'
            - "after step 1 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
name: isResponse on a repeat in an award designates each iteration
doenetML: |
    <mathInput name="mi"/>
    <answer name="a"><award><when>(<repeatForSequence length="2" valueName="v" isResponse><math>$mi + $v</math></repeatForSequence>) = (4, 5)</when></award></answer>
    <p>$a.numSubmittedResponses $a.creditAchieved</p>
expect: { shows: "[] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi, value: "3", expect: {} }
    - do: submit
      name: a
      expect: { shows: "[3] [answer] 2 1" }
expectedFailures:
    cells:
        ref: "#3715"
        reason: "a repeat inside a <when> is refused, so the answer is an error box (isResponse: #2982; numSubmittedResponses: #2991)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><award><when>(<repeatForSequence'
            - 'unexpected error cells-unknown-prop at "$a.numSubmittedResponses"'
            - "after step 2 (submit): Error:"
```

```yaml case
name: isResponse on a repeat outside every award designates nothing, a warning at it
doenetML: |
    <repeatForSequence isResponse valueName="v" length="2" name="r"><p name="p">hi $v</p></repeatForSequence>
    <repeatForSequence valueName="v" length="2" name="r2"><p name="p">bye $v</p></repeatForSequence>
expect:
    shows: "hi 1 hi 2 bye 1 bye 2"
    diagnostics:
        - { level: warning, marks: isResponse }
    references:
        - { ref: "$r[1].p.isResponse", value: false }
        - { ref: "$r[2].p.isResponse", value: false }
        - { ref: "$r2[1].p.isResponse", value: false }
expectedFailures:
    js:
        ref: "#3748"
        reason: "no warning at isResponse, and each iteration's content reads isResponse as true"
        fails:
            - "after the load: $r[1].p.isResponse is"
            - "after the load: $r[2].p.isResponse is"
            - 'after the load: no warning at "isResponse'
    cells:
        ref: "#3748, #2982"
        reason: "isResponse is refused with an error, not a warning, and a <p> has no isResponse property"
        fails:
            - "after the load: shows"
            - "after the load: $r[1].p.isResponse is"
            - "after the load: $r[2].p.isResponse is"
            - "after the load: $r2[1].p.isResponse is"
            - 'after the load: no warning at "isResponse'
            - 'after the load: unexpected error cells-unsupported-attribute at "<repeatForSequence isResponse'
```

```yaml case
name: isResponse on a component outside the awards designates nothing, a warning at it
doenetML: |
    <graph><point name="P" isResponse>(1,2)</point></graph> <mathInput name="mi"/>
    <answer name="a"><award><when>$P.x > 0 and $mi = 1</when></award></answer>
    <p>$a.submittedResponses.mi $a.creditAchieved</p><p>$a.submittedResponse</p>
expect:
    shows: "[graph] [] [answer] ＿ 0 ⟦e0102⟧"
    diagnostics:
        - { level: warning, marks: isResponse }
        - { level: error, marks: $a.submittedResponse, code: doenet-e0102 }
steps:
    - do: typeMath
      name: mi
      value: "1"
      expect:
          diagnostics:
              - { level: warning, marks: isResponse }
              - { level: error, marks: $a.submittedResponse, code: doenet-e0102 }
    - do: submit
      name: a
      expect:
          shows: "[graph] [1] [answer] 1 1 ⟦e0102⟧"
          diagnostics:
              - { level: warning, marks: isResponse }
              - { level: error, marks: $a.submittedResponse, code: doenet-e0102 }
expectedFailures:
    js:
        ref: "#3748"
        reason: "no warning at isResponse"
        fails:
            - 'after the load: no warning at "isResponse'
            - 'after step 1 (typeMath): no warning at "isResponse'
            - 'after step 2 (submit): no warning at "isResponse'
    cells:
        ref: "#3748"
        reason: "isResponse is refused with an error, not a warning, and the singular shows a blank with no error (#2982)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "isResponse'
            - 'after the load: no error at "$a.submittedResponse'
            - 'unexpected error cells-unsupported-attribute at "<point name=\"P\" isResponse>(1,2)</point>'
            - 'after step 1 (typeMath): no warning at "isResponse'
            - 'after step 1 (typeMath): no error at "$a.submittedResponse'
            - "after step 2 (submit): shows"
            - 'after step 2 (submit): no warning at "isResponse'
            - 'after step 2 (submit): no error at "$a.submittedResponse'
```

```yaml case
name: with a value designated, the answer's own input is still a response
doenetML: |
    <mathInput name="v"/>
    <answer name="a"><mathInput name="mi"/><considerAsResponses>$v</considerAsResponses><award><when>$mi = 1 and $v = 2</when></award></answer>
    <p>$a.submittedResponses.mi $a.submittedResponses.v $a.creditAchieved $a.numSubmittedResponses</p>
expect: { shows: "[] [answer] ＿ ＿ 0 0" }
steps:
    - { do: typeMath, name: mi, value: "1", expect: {} }
    - { do: typeMath, name: v, value: "2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[2] [answer] 1 2 1 2" } }
expectedFailures:
    cells:
        ref: "#2991"
        reason: "numSubmittedResponses is unknown"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$a.numSubmittedResponses'
            - "after step 3 (submit): shows"
```

```yaml case
name: a function marked isResponse is the response, recorded as its formula
doenetML: |
    <mathInput name="userFormula"/>
    <setup><function name="userFunction">$userFormula</function></setup>
    <answer name="a"><award><when><function extend="$userFunction" isResponse /> = <function>x^2</function></when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: typeMath, name: userFormula, value: x^2, expect: { shows: "[x^2] [answer] 0" } }
    - { do: submit, name: a, expect: { shows: "[x^2] [answer] 1", references: [{ ref: $a.submittedResponse, value: x^2 }] } }
    - { do: typeMath, name: userFormula, value: 3x^2, expect: {} }
    - { do: submit, name: a, expect: { shows: "[3x^2] [answer] 0", references: [{ ref: $a.submittedResponse, value: 3x^2 }] } }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "isResponse is refused on a function, so the response is a blank, and the credit follows before a submission (#3009)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<function extend=\"$userFunction\" isResponse />'
            - "after step 1 (typeMath): shows"
            - "after step 2 (submit): shows"
            - "after step 2 (submit): $a.submittedResponse is"
            - "after step 4 (submit): shows"
            - "after step 4 (submit): $a.submittedResponse is"
```

### answer.is-response-not-passed: a designation isn't passed on by a reference to what is designated

**Statement.** `isResponse`, and the mark `referencesAreResponses` puts on what it names, are on the
component they are written on or name, and a reference to that component doesn't carry them: in
`<math extend="$mi" isResponse name="v"/>`, `$v` written in another award is not a second response,
nor is a reference to a `<math extend="$mi" name="v"/>` or a `<math name="m">$mi</math>` that
`referencesAreResponses="$mi"` marked, or to its `value`. The answer has one response, and each award compares as written.

```yaml case
name: a reference to a component marked isResponse is no second response
doenetML: |
    <mathInput name="mi" />
    <answer name="a">
      <award><when><math extend="$mi" isResponse name="v" /> = x</when></award>
      <award credit="0.9"><when>$v = y</when></award>
      <award credit="0.8"><when>$v = z</when></award>
    </answer>
    <p>$a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[] [answer] ＿ 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [answer] x 1" } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[y] [answer] y 0.9" } }
    - { do: typeMath, name: mi, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[z] [answer] z 0.8" } }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "isResponse is refused, an error at the math it is written on"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<math extend=\"$mi\" isResponse name=\"v\" />'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
```

```yaml case
name: a reference to what referencesAreResponses marked is no second response
doenetML: |
    <mathInput name="mi" />
    <answer name="a">
      <award referencesAreResponses="$mi"><when><math name="m">$mi</math> = x</when></award>
      <award credit="0.9"><when>$m = y</when></award>
      <award credit="0.8"><when>$m.value = z</when></award>
    </answer>
    <p>$a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[] [answer] ＿ 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [answer] x 1" } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[y] [answer] y 0.9" } }
    - { do: typeMath, name: mi, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[z] [answer] z 0.8" } }
```

```yaml case
name: a reference to a math made with extend that referencesAreResponses marked is no second response
doenetML: |
    <mathInput name="mi" />
    <answer name="a">
      <award referencesAreResponses="$mi"><when><math extend="$mi" name="v" /> = x</when></award>
      <award credit="0.9"><when>$v = y</when></award>
      <award credit="0.8"><when>$v = z</when></award>
    </answer>
    <p>$a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[] [answer] ＿ 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [answer] x 1" } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[y] [answer] y 0.9" } }
    - { do: typeMath, name: mi, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[z] [answer] z 0.8" } }
expectedFailures:
    cells:
        ref: "#3679"
        reason: "a referencesAreResponses naming an input the <when> reads through a <math extend> is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\">\n  <award referencesAreResponses=\"$mi\"><when><math extend'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

### answer.references-are-responses: a reference is a response when it reaches what `referencesAreResponses` names

**Statement.** A reference in an award is one `referencesAreResponses` names when it reaches the
same component by the same path, however the path is written: an index that is itself a reference
(`$mis[$k]`), one reaching the same number by another path (`$mis[$holder.hk]` for `$mis[$hk]`), an
index written as an expression (`$mis[$j - 1]`), and a `<repeat>`'s iteration value, iteration by
iteration. Indices that name different components, or are written differently (`$k` and `$k + 1`,
`$j + 0` and `$j - 1`), are different references, though their values agree, and such a reference
is no response. What `referencesAreResponses` names on an award made by `copy`, or reached through
an `extend` of what holds it, is ANSWERS-2.1's.

```yaml case
name: an index that is a reference, or an expression, names the same reference however written
doenetML: |
    <p name="inputs"><mathInput name="mi1" /> <mathInput name="mi2" /></p>
    <setup>
      <collect name="mis" componentType="mathInput" from="$inputs" />
      <number name="k">1</number><number name="j">2</number>
      <group name="holder"><number name="hk">1</number></group>
    </setup>
    <answer name="a1"><award referencesAreResponses="$mis[$k]"><when>$mis[$k] = 1</when></award></answer>
    <answer name="a2"><award referencesAreResponses="$mis[$j - 1]"><when>$mis[$j - 1] = 1</when></award></answer>
    <answer name="a3"><award referencesAreResponses="$mis[$holder.hk]"><when>$mis[$hk] = 1</when></award></answer>
    <answer name="a4"><award referencesAreResponses="$mis[1]"><when>$mis[1] = 1</when></award></answer>
    <p>$a1.numSubmittedResponses $a2.numSubmittedResponses $a3.numSubmittedResponses $a4.numSubmittedResponses | $a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved</p>
expect: { shows: "[] [] [answer] [answer] [answer] [answer] 0 0 0 0 | 0 0 0 0" }
steps:
    - { do: typeMath, name: mi1, value: "1", expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: { shows: "[1] [] [answer] [answer] [answer] [answer] 1 1 1 1 | 1 1 1 1" } }
expectedFailures:
    cells:
        ref: "#3679"
        reason: "a referencesAreResponses naming an indexed reference is refused, and numSubmittedResponses is unknown (#2991)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a1\"><award referencesAreResponses=\"$mis[$k]'
            - 'unexpected error cells-dynamic-index at "<answer name=\"a2\"><award referencesAreResponses=\"$mis[$j'
            - 'unexpected error cells-unsupported at "<answer name=\"a3\"><award referencesAreResponses=\"$mis['
            - 'unexpected error cells-unsupported at "<answer name=\"a4\"><award referencesAreResponses=\"$mis[1]'
            - 'unexpected error cells-unknown-prop at "$a1.numSubmittedResponses"'
            - 'unexpected error cells-unknown-prop at "$a2.numSubmittedResponses"'
            - 'unexpected error cells-unknown-prop at "$a3.numSubmittedResponses"'
            - 'unexpected error cells-unknown-prop at "$a4.numSubmittedResponses"'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: a reference with a different index is no response, though its value is the same
doenetML: |
    <p name="inputs"><mathInput name="mi1" /> <mathInput name="mi2" /></p>
    <setup>
      <collect name="mis" componentType="mathInput" from="$inputs" />
      <number name="k">1</number><number name="j">2</number>
    </setup>
    <answer name="a1"><award referencesAreResponses="$mis[$j]"><when>$mis[$k] = 1</when></award></answer>
    <answer name="a2"><award referencesAreResponses="$mis[$k + 1]"><when>$mis[$k] = 1</when></award></answer>
    <answer name="a3"><award referencesAreResponses="$mis[$j + 0]"><when>$mis[$j - 1] = 1</when></award></answer>
    <p>$a1.numSubmittedResponses $a2.numSubmittedResponses $a3.numSubmittedResponses | $a1.creditAchieved $a2.creditAchieved $a3.creditAchieved</p>
expect: { shows: "[] [] [answer] [answer] [answer] 0 0 0 | 0 0 0" }
steps:
    - { do: typeMath, name: mi1, value: "1", expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: { shows: "[1] [] [answer] [answer] [answer] 0 0 0 | 1 1 1" } }
expectedFailures:
    cells:
        ref: "#3679"
        reason: "a referencesAreResponses naming an indexed reference is refused, and numSubmittedResponses is unknown (#2991)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a1\"><award'
            - 'unexpected error cells-dynamic-index at "<answer name=\"a2\"><award'
            - 'unexpected error cells-dynamic-index at "<answer name=\"a3\"><award'
            - 'unexpected error cells-unknown-prop at "$a1.numSubmittedResponses'
            - 'unexpected error cells-unknown-prop at "$a2.numSubmittedResponses'
            - 'unexpected error cells-unknown-prop at "$a3.numSubmittedResponses'
            - "after step 2 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: a repeat's iteration value as the index, in each iteration
doenetML: |
    <setup><group name="ig"><mathInput name="i1" /><mathInput name="i2" /></group><collect name="inputs" componentType="mathInput" from="$ig" /></setup>
    <repeat name="r" for="1 2" valueName="i">
      <answer name="ans"><award referencesAreResponses="$inputs[$i]"><when>$inputs[$i] = 1</when></award></answer>
    </repeat>
    <p>$r[1].ans.numSubmittedResponses $r[2].ans.numSubmittedResponses $r[1].ans.creditAchieved $r[2].ans.creditAchieved</p>
expect: { shows: "[answer], [answer] 0 0 0 0" }
steps:
    - { do: typeMath, name: i1, value: "1", expect: {} }
    - { do: typeMath, name: i2, value: "1", expect: {} }
    - { do: submit, name: "r[1].ans", expect: {} }
    - { do: submit, name: "r[2].ans", expect: { shows: "[answer], [answer] 1 1 1 1" } }
expectedFailures:
    cells:
        ref: "#3679"
        reason: "a referencesAreResponses naming an indexed reference is refused, and numSubmittedResponses is unknown (#2991)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ans\"><award'
            - 'unexpected error cells-unknown-prop at "$r[1].ans.numSubmittedResponses'
            - 'unexpected error cells-unknown-prop at "$r[2].ans.numSubmittedResponses'
            - "after step 3 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

### answer.consider-as-responses: each component a `<considerAsResponses>` holds is a response, kept as its kind of value

**Statement.** A `<considerAsResponses>` is written in an answer, and draws nothing. Each component
it holds, a reference or a component written there, is one response, reached by the name of the
component it reaches (ANSWERS-1.2). It may name an
input outside the answer, an input a `<repeat>` makes, by its iteration's path (`$r[2].mi`), or one
in a case not shown, a missing response until the case is shown (TYPES-2.2). A response keeps its
kind of value, through a submission and a reload: a `<label>` is its text, a matrix a matrix, an
angle its angle, a subset of the reals its subset, a point its coordinates. A `<mathInput list>` or
a `<choiceInput selectMultiple>` is one response holding a list (ANSWERS-1.2).

```yaml case
name: an input a repeat in the answer makes is a response, through its iteration
doenetML: |
    <answer name="a">
      <repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat>
      <considerAsResponses>$r[1].mi $r[2].mi</considerAsResponses>
      <award><when>$r[1].mi = 1 and $r[2].mi = 2</when></award>
    </answer>
    <p>$a.currentResponses.r[1].mi $a.submittedResponses.r[2].mi $a.creditAchieved</p>
expect: { shows: "[answer] ＿ ＿ 0" }
steps:
    - { do: typeMath, name: "r[1].mi", value: "1", expect: {} }
    - { do: typeMath, name: "r[2].mi", value: "2", expect: { shows: "[answer] 1 ＿ 0" } }
    - { do: submit, name: a, expect: { shows: "[answer] 1 2 1" } }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming an input a repeat makes is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\">\n  <repeat name=\"r\"'
            - 'after step 1 (typeMath): Error: "r[1].mi" does not resolve: notFound'
```

```yaml case
name: a field of an input a repeat in the answer makes is a math response, made into a math
doenetML: |
    <answer name="a"><repeat name="r" for="1 2" valueName="v"><mathInput name="mi"/></repeat><considerAsResponses>$r[1].mi $r[2].mi</considerAsResponses><award><when>$r[1].mi = 1 and $r[2].mi = 2</when></award></answer>
    <p name="p">$a.currentResponses.r[1].mi | <math extend="$a.currentResponses.r[2].mi"/></p>
expect: { showsOf: [{ name: p, shows: "＿ | ＿" }] }
steps:
    - { do: typeMath, name: "r[2].mi", value: "7", expect: { showsOf: [{ name: p, shows: "＿ | 7" }] } }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming an input in a repeat is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><repeat'
            - 'after the load: unexpected error doenet-e0101 at "<math extend=\"$a.currentResponses.r[2].mi\"/>"'
            - "after step 1 (typeMath): Error: \"r[2].mi\" does not resolve"
```

```yaml case
name: an input in a case not shown is a missing response until it is shown
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent><case condition="$b"><mathInput name="m2"/></case></conditionalContent>
    <answer name="a"><mathInput name="m1"/><considerAsResponses>$m2</considerAsResponses><award><when>$m1 = 1</when></award></answer>
    <p>$a.currentResponses.m2</p>
expect: { shows: "[false] [answer] ＿" }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [] [answer] ＿" } }
    - { do: typeMath, name: m2, value: "3", expect: { shows: "[true] [3] [answer] 3" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [answer] ＿" } }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming an input in a case is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><mathInput name=\"m1\"/><'
            - 'unexpected error doenet-w0104 at "$m2'
            - 'unexpected error doenet-e0101 at "$a.currentResponses.m2'
            - "after step 1 (setBoolean): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (setBoolean): shows"
```

```yaml case
name: the references a repeat in a considerAsResponses makes are responses of their own
doenetML: |
    <mathInput name="mi" list prefill="1,2"/>
    <answer name="a"><considerAsResponses><repeat for="1 2" valueName="v">$mi[$v]</repeat></considerAsResponses><award><when>true</when></award></answer>
    <p name="n">$a.numResponses</p>
expect: { showsOf: [{ name: n, shows: "2" }] }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses holding a repeat is refused, and numResponses isn't a property (#2991)"
        fails:
            - "after the load: n shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><considerAsResponses><repeat'
            - 'after the load: unexpected error cells-unknown-prop at "$a.numResponses"'
```

```yaml case
name: a list input in a case not shown is an empty list response, current and submitted
doenetML: |
    <booleanInput name="b"/><conditionalContent><case condition="$b"><mathInput name="ml" list/><choiceInput name="cl" selectMultiple><choice>p</choice><choice>q</choice></choiceInput></case></conditionalContent>
    <answer name="a"><mathInput name="m"/><considerAsResponses>$ml $cl</considerAsResponses><award><when>$m = 1</when></award></answer>
    <p name="p">[$a.currentResponses.ml] [$a.submittedResponses.cl]</p>
expect: {}
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "[] []" }] } }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming an input in a case is refused"
        fails:
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\"><mathInput name=\"m\"/><considerAsResponses>'
            - 'after the load: unexpected error doenet-w0104 at "$ml"'
            - 'after the load: unexpected error doenet-w0104 at "$cl"'
            - 'after the load: unexpected error doenet-e0101 at "$a.currentResponses.ml"'
            - 'after the load: unexpected error doenet-e0101 at "$a.submittedResponses.cl"'
            - "after step 1 (submit): Error: the cells bridge has no renderer action _error."
```

```yaml case
name: a label, a matrix and an angle are recorded as their kinds of value, through a reload
doenetML: |
    <label name="L">hello</label> <matrix name="M"><row>1 2</row></matrix> <angle name="A">pi/3</angle>
    <answer name="ans"><considerAsResponses>$L $M $A</considerAsResponses><award><when>true</when></award></answer>
    <p>$ans.submittedResponses.L | <text extend="$ans.submittedResponses.L"/> | $ans.submittedResponses.M | <math extend="$ans.submittedResponses.A"/></p>
expect: { shows: "hello \\begin{bmatrix} 1 & 2 \\end{bmatrix} \\frac{\\pi}{3} [answer] ＿ | ＿ | ＿ | ＿" }
steps:
    - do: submit
      name: ans
      expect: { shows: "hello \\begin{bmatrix} 1 & 2 \\end{bmatrix} \\frac{\\pi}{3} [answer] hello | hello | \\begin{bmatrix} 1 & 2 \\end{bmatrix} | \\frac{\\pi}{3}" }
    - do: reload
      expect: { shows: "hello \\begin{bmatrix} 1 & 2 \\end{bmatrix} \\frac{\\pi}{3} [answer] hello | hello | \\begin{bmatrix} 1 & 2 \\end{bmatrix} | \\frac{\\pi}{3}" }
expectedFailures:
    js:
        ref: "#3683"
        reason: "the label's field and the angle's read a blank"
        fails:
            - "after step 1 (submit): shows"
            - "after step 2 (reload): shows"
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming a label, a matrix or an angle is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ans\"><considerAsResponses>$L'
            - 'unexpected error doenet-e0101 at "$ans.submittedResponses.L'
            - 'unexpected error doenet-e0101 at "<text extend=\"$ans.submittedResponses.L\"/>'
            - 'unexpected error doenet-e0101 at "$ans.submittedResponses.M'
            - 'unexpected error doenet-e0101 at "<math extend=\"$ans.submittedResponses.A\"/>'
            - "after step 1 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: an angle response is read as that angle, through a reload
doenetML: |
    <angle name="A">pi/3</angle>
    <answer name="ans"><considerAsResponses>$A</considerAsResponses><award><when>true</when></award></answer>
    <p><boolean>$ans.submittedResponse = pi/3</boolean></p>
    <feedback condition="$ans.submittedResponse = pi/3">matched</feedback>
    <setup><math name="m">$ans.submittedResponse</math><angle name="A2" extend="$ans.submittedResponse"/></setup>
expect:
    shows: "\\frac{\\pi}{3} [answer] false"
steps:
    - do: submit
      name: ans
      expect:
          shows: "\\frac{\\pi}{3} [answer] true matched"
          references:
              - { ref: $m, value: pi/3 }
              - { ref: $A2.radians, value: pi/3 }
    - do: reload
      expect:
          shows: "\\frac{\\pi}{3} [answer] true matched"
          references:
              - { ref: $m, value: pi/3 }
              - { ref: $A2.radians, value: pi/3 }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "an angle alone in a considerAsResponses is taken with no diagnostic, but records nothing: the submitted response stays a blank"
        fails:
            - "after step 1 (submit): shows"
            - "after step 1 (submit): $m is"
            - "after step 1 (submit): $A2.radians is"
            - "after step 2 (reload): shows"
            - "after step 2 (reload): $m is"
            - "after step 2 (reload): $A2.radians is"
```

```yaml case
name: a subset of the reals, written or extended, is recorded as its subset
doenetML: |
    <subsetOfReals name="sor">(0,1)</subsetOfReals>
    <answer name="ans"><considerAsResponses><subsetOfReals name="s1">[2,3)</subsetOfReals><subsetOfReals name="s2" extend="$sor" /> $sor</considerAsResponses><award><when>true</when></award></answer>
    <p>$ans.submittedResponses.s1 | $ans.submittedResponses.s2 | $ans.submittedResponses.sor</p>
expect: { shows: "( 0, 1 ) [answer] ＿ | ＿ | ＿" }
steps:
    - { do: submit, name: ans, expect: { shows: "( 0, 1 ) [answer] [ 2, 3 ) | ( 0, 1 ) | ( 0, 1 )" } }
    - { do: reload, expect: { shows: "( 0, 1 ) [answer] [ 2, 3 ) | ( 0, 1 ) | ( 0, 1 )" } }
expectedFailures:
    js:
        ref: "#3683"
        reason: "a subset of the reals written as a response stops the load"
        fails:
            - "does not load: Error: subset.toMathExpression is not a function"
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming a subset of the reals is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ans\"><considerAsResponses><'
            - 'unexpected error doenet-e0101 at "$ans.submittedResponses.s1'
            - 'unexpected error doenet-e0101 at "$ans.submittedResponses.s2'
            - 'unexpected error doenet-e0101 at "$ans.submittedResponses.sor'
            - "after step 1 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
name: a point is recorded as its coordinates, through a reload
doenetML: |
    <graph><point name="P">(1,2)</point></graph>
    <answer name="ans"><considerAsResponses>$P</considerAsResponses><award><when>true</when></award></answer>
    <p>$ans.submittedResponse</p>
expect: { shows: "[graph] [answer] ＿" }
steps:
    - { do: drag, name: P, to: [3, -2], expect: {} }
    - { do: submit, name: ans, expect: { shows: "[graph] [answer] (3,-2)" } }
    - { do: reload, expect: { shows: "[graph] [answer] (3,-2)" } }
expectedFailures:
    cells:
        ref: "#3706"
        reason: "a submitted point response shows a blank (item 6)"
        fails:
            - "after step 2 (submit): shows"
            - "after step 3 (reload): shows"
```

```yaml case
name: a choice input is its value when it selects one, and a list when it may select several, whether or not the responses are typed at load
doenetML: |
    <choiceInput name="c1"><choice>p</choice><choice>q</choice></choiceInput>
    <choiceInput name="c2" selectMultiple><choice>p</choice><choice>q</choice></choiceInput>
    <answer name="a"><considerAsResponses>$c1</considerAsResponses><award><when>true</when></award></answer>
    <answer name="b"><considerAsResponses>$c2</considerAsResponses><award><when>true</when></award></answer>
    <text name="t">a b</text>
    <answer name="c"><considerAsResponses>$c1 $c2 <repeat for="$t" valueName="v" type="text">$v</repeat></considerAsResponses><award><when>true</when></award></answer>
    <p>$a.currentResponses.c1 | $b.currentResponses.c2 | $b.currentResponses.c2[1] | $c.currentResponses.c1 | $c.currentResponses.c2 | $c.currentResponses.c2[1]</p>
expect: { shows: "[] [] [answer] [answer] a b [answer] ＿ | | ＿ | ＿ | | ＿" }
steps:
    - { do: choose, name: c1, text: p, expect: {} }
    - do: choose
      name: c2
      text: [p]
      expect: { shows: "[p] [p] [answer] [answer] a b [answer] p | p | p | p | p | p" }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming a choice input is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><considerAsResponses>$c1</'
            - 'unexpected error cells-unsupported at "<answer name=\"b\"><considerAsResponses>$c2</'
            - 'unexpected error cells-unsupported at "<answer name=\"c\"><considerAsResponses>$c1 $'
            - 'unexpected error cells-unknown-prop at "$b.currentResponses.c2[1]'
            - 'unexpected error cells-unknown-prop at "$c.currentResponses.c2[1]'
            - "after step 2 (choose): shows"
```

```yaml case
name: a choice input that selects one, named by considerAsResponses, is a response with no entry, whether or not the responses are typed at load
doenetML: |
    <choiceInput name="c1"><choice>p</choice><choice>q</choice></choiceInput>
    <answer name="a"><considerAsResponses>$c1</considerAsResponses><award><when>true</when></award></answer>
    <text name="t">a b</text>
    <answer name="c"><considerAsResponses>$c1 <repeat for="$t" valueName="v" type="text">$v</repeat></considerAsResponses><award><when>true</when></award></answer>
    <p>$a.currentResponses.c1[1] $c.currentResponses.c1[1]</p>
expect:
    shows: "[] [answer] a b [answer] ⟦e0101⟧ ⟦e0101⟧"
    diagnostics:
        - { level: error, marks: "$a.currentResponses.c1[1]", code: doenet-e0101 }
        - { level: error, marks: "$c.currentResponses.c1[1]", code: doenet-e0101 }
expectedFailures:
    cells:
        ref: "#3680"
        reason: "a considerAsResponses naming a choice input is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\"><considerAsResponses>$c1</'
            - 'unexpected error cells-unsupported at "<answer name=\"c\"><considerAsResponses>$c1 <'
```

### answer.for-answer: an input written elsewhere with `forAnswer` is one of the answer's responses

**Statement.** An input written anywhere with `forAnswer` naming an answer is one of its responses
(ANSWERS-1.2), as an input written in it is, so one written in it with `forAnswer` naming it is no
second response. With several, each is a response, beside the references `referencesAreResponses`
names. An input with `forAnswer` in a case is a response while
the case is shown: the inputs shown now give the current responses, and the submitted ones stay as
submitted. A `forAnswer` naming something that isn't an answer does nothing: the input is for no
answer, and a warning at `forAnswer` says so (DIAGNOSTICS-2.1); one naming nothing is an error at
the reference (DIAGNOSTICS-2.7).

```yaml case
name: two inputs written outside the answer with forAnswer are its responses
doenetML: |
    <mathInput name="mi1" forAnswer="$a" /> <mathInput name="mi2" forAnswer="$a" />
    <answer name="a"><award><when>$mi1 = x and $mi2 = y</when></award></answer>
    <p>$a.currentResponses.mi1 $a.currentResponses.mi2 | $a.submittedResponses.mi1 $a.submittedResponses.mi2 $a.creditAchieved</p>
expect: { shows: "[] [] [answer] ＿ ＿ | ＿ ＿ 0" }
steps:
    - { do: typeMath, name: mi1, value: x, expect: { shows: "[x] [] [answer] x ＿ | ＿ ＿ 0" } }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [y] [answer] x y | x y 1" } }
```

```yaml case
name: forAnswer on an input written in the answer adds no response
doenetML: |
    <answer name="a"><mathInput name="mi1" forAnswer="$a" /><mathInput name="mi2" forAnswer="$a" /><award><when>$mi1 = x and $mi2 = y</when></award></answer>
    <p>$a.submittedResponses.mi1 $a.submittedResponses.mi2 $a.creditAchieved $a.numSubmittedResponses</p>
expect: { shows: "[answer] ＿ ＿ 0 0" }
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] x y 1 2" } }
expectedFailures:
    cells:
        ref: "#2991"
        reason: "numSubmittedResponses is unknown"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$a.numSubmittedResponses'
            - "after step 3 (submit): shows"
```

```yaml case
name: a forAnswer input beside a reference referencesAreResponses names
doenetML: |
    <mathInput name="mi1" forAnswer="$a" /> <mathInput name="mi2" />
    <answer name="a"><award referencesAreResponses="$mi2"><when>$mi1 = x and $mi2 = y</when></award></answer>
    <p>$a.submittedResponses.mi1 $a.submittedResponses.mi2 $a.creditAchieved</p>
expect: { shows: "[] [] [answer] ＿ ＿ 0" }
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[x] [y] [answer] x y 1" } }
```

```yaml case
name: forAnswer inputs in a case are the responses while it is shown
doenetML: |
    <booleanInput name="bi" />
    <conditionalContent name="cc">
      <case condition="$bi"><mathInput name="mi1" forAnswer="$a" /><mathInput name="mi2" forAnswer="$a" /></case>
      <else><mathInput name="mi1" forAnswer="$a" prefill="u" /><mathInput name="mi2" forAnswer="$a" prefill="v" /></else>
    </conditionalContent>
    <answer name="a"><award><when>$cc.mi1 = x and $cc.mi2 = y</when></award></answer>
    <p>$a.currentResponses.cc.mi1 $a.currentResponses.cc.mi2 | $a.submittedResponses.cc.mi1 $a.submittedResponses.cc.mi2 $a.creditAchieved</p>
expect: { shows: "[false] [u] [v] [answer] u v | ＿ ＿ 0" }
steps:
    - { do: submit, name: a, expect: { shows: "[false] [u] [v] [answer] u v | u v 0" } }
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] [] [] [answer] ＿ ＿ | u v 0" } }
    - { do: typeMath, name: cc.mi1, value: x, expect: {} }
    - { do: typeMath, name: cc.mi2, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[true] [x] [y] [answer] x y | x y 1" } }
    - { do: setBoolean, name: bi, value: false, expect: { shows: "[false] [u] [v] [answer] u v | x y 1" } }
expectedFailures:
    cells:
        ref: "#3681"
        reason: "a field through the conditionalContent names nothing"
        fails:
            - "after the load: shows"
            - 'unexpected error doenet-e0101 at "$a.currentResponses.cc.mi1'
            - 'unexpected error doenet-e0101 at "$a.currentResponses.cc.mi2'
            - 'unexpected error doenet-e0101 at "$a.submittedResponses.cc.mi1'
            - 'unexpected error doenet-e0101 at "$a.submittedResponses.cc.mi2'
            - "after step 1 (submit): shows"
            - "after step 2 (setBoolean): shows"
            - "after step 5 (submit): shows"
            - "after step 6 (setBoolean): shows"
```

```yaml case
name: a forAnswer naming what isn't an answer is a warning, and the input is for no answer
doenetML: |
    <mathInput name="mi1" forAnswer="$m" /> <mathInput name="mi2" forAnswer="$a" />
    <math name="m">x</math>
    <answer name="a"><award><when>$mi1 = x and $mi2 = y</when></award></answer>
    <p>$a.submittedResponse $a.creditAchieved</p>
expect:
    shows: "[] [] x [answer] ＿ 0"
    diagnostics:
        - { level: warning, marks: forAnswer="$m" }
steps:
    - { do: typeMath, name: mi1, value: x, expect: { diagnostics: [{ level: warning, marks: forAnswer="$m" }] } }
    - { do: typeMath, name: mi2, value: y, expect: { diagnostics: [{ level: warning, marks: forAnswer="$m" }] } }
    - do: submit
      name: a
      expect:
          shows: "[x] [y] x [answer] y 1"
          diagnostics:
              - { level: warning, marks: forAnswer="$m" }
expectedFailures:
    js:
        ref: "#3686"
        reason: "no warning at forAnswer"
        fails:
            - 'after the load: no warning at "forAnswer=\"$m\"'
            - 'after step 1 (typeMath): no warning at "forAnswer=\"$m\"'
            - 'after step 2 (typeMath): no warning at "forAnswer=\"$m\"'
            - 'after step 3 (submit): no warning at "forAnswer=\"$m\"'
    cells:
        ref: "#3686"
        reason: "no warning at forAnswer"
        fails:
            - 'after the load: no warning at "forAnswer=\"$m\"'
            - 'after step 1 (typeMath): no warning at "forAnswer=\"$m\"'
            - 'after step 2 (typeMath): no warning at "forAnswer=\"$m\"'
            - 'after step 3 (submit): no warning at "forAnswer=\"$m\"'
```

```yaml case
name: a forAnswer naming nothing is an error at the reference, and the input is made
doenetML: <mathInput name="mi" forAnswer="$nothing" /><p>end</p>
expect:
    shows: "[] ⟦e0104⟧ end"
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "[x] ⟦e0104⟧ end", diagnostics: [{ level: error, marks: $nothing, code: doenet-e0104 }] } }
```

### answer.current-response: the current response is what is entered now, and only an entry changes it

**Statement.** `$a.currentResponses`, and `$a.currentResponse` for an answer with one response,
hold each response as it is now: what is entered in its input (what is typed and not yet entered is
not, INTERACTION-1.8), or the designated value as it is. They, and the submitted responses, are read
by reference only: a submission is the only thing that writes the record. An input bound to one of
them (`bindValueTo`) can never write it, so the binding is a warning at load, at `bindValueTo`, as
for other bindings that can never write, and an entry in it snaps back. A response read through a
reference keeps its type: a math response is a math in an expression outside the answer, a text
response a text, a boolean response a boolean (TYPES-2.2).

```yaml case
name: the current response follows what is entered, the submitted one waits for a submission
doenetML: |
    <p><answer name="x"><mathInput name="mi"/>x</answer> <math extend="$x.submittedResponse" /> <math extend="$x.currentResponse" /></p>
    <p><answer name="hello" type="text"><textInput name="ti"/>hello</answer> <text extend="$hello.submittedResponse" />|<text extend="$hello.currentResponse" /></p>
    <p><answer name="b" type="boolean"><booleanInput name="bi"/>true</answer> <boolean extend="$b.submittedResponse" /> <boolean extend="$b.currentResponse" /></p>
expect: { shows: "[answer] ＿ ＿ [answer] ＿| [answer] false false" }
steps:
    - { do: editMath, name: mi, value: x, expect: { shows: "[answer] ＿ ＿ [answer] ＿| [answer] false false" } }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: typeText, name: ti, value: hello, expect: {} }
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[answer] ＿ x [answer] ＿|hello [answer] false true" } }
    - { do: submit, name: x, expect: {} }
    - { do: submit, name: hello, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] x x [answer] hello|hello [answer] true true" } }
expectedFailures:
    cells:
        ref: "#3743"
        reason: "a missing text response shows nothing, not \uff3f"
        fails:
            - "after the load: shows"
            - "after step 1 (editMath): shows"
            - "after step 4 (setBoolean): shows"
```

```yaml case
name: an input bound to the current or the submitted response is a warning, and an entry in it snaps back
doenetML: |
    <answer name="a"><mathInput name="mia" />x</answer>
    <p><math extend="$a.currentResponse" /> <math extend="$a.submittedResponse" /></p>
    <p><mathInput bindValueTo="$a.currentResponse" name="micr" /> <mathInput bindValueTo="$a.submittedResponse" name="misr" /> <mathInput name="free"/></p>
expect:
    shows: "[answer] ＿ ＿ [] [] []"
    diagnostics: [{ level: warning, marks: bindValueTo="$a.currentResponse" }, { level: warning, marks: bindValueTo="$a.submittedResponse" }]
steps:
    - { do: typeMath, name: micr, value: y, expect: { shows: "[answer] ＿ ＿ [] [] []", diagnostics: [{ level: warning, marks: bindValueTo="$a.currentResponse" }, { level: warning, marks: bindValueTo="$a.submittedResponse" }] } }
    - { do: typeMath, name: misr, value: z, expect: { shows: "[answer] ＿ ＿ [] [] []", diagnostics: [{ level: warning, marks: bindValueTo="$a.currentResponse" }, { level: warning, marks: bindValueTo="$a.submittedResponse" }] } }
    - { do: typeMath, name: free, value: w, expect: { shows: "[answer] ＿ ＿ [] [] [w]", diagnostics: [{ level: warning, marks: bindValueTo="$a.currentResponse" }, { level: warning, marks: bindValueTo="$a.submittedResponse" }] } }
    - { do: typeMath, name: mia, value: x, expect: { diagnostics: [{ level: warning, marks: bindValueTo="$a.currentResponse" }, { level: warning, marks: bindValueTo="$a.submittedResponse" }] } }
    - { do: submit, name: a, expect: { shows: "[answer] x x [x] [x] [w]", diagnostics: [{ level: warning, marks: bindValueTo="$a.currentResponse" }, { level: warning, marks: bindValueTo="$a.submittedResponse" }] } }
    - { do: typeMath, name: micr, value: y, expect: { shows: "[answer] x x [x] [x] [w]", diagnostics: [{ level: warning, marks: bindValueTo="$a.currentResponse" }, { level: warning, marks: bindValueTo="$a.submittedResponse" }] } }
    - { do: typeMath, name: misr, value: z, expect: { shows: "[answer] x x [x] [x] [w]", diagnostics: [{ level: warning, marks: bindValueTo="$a.currentResponse" }, { level: warning, marks: bindValueTo="$a.submittedResponse" }] } }
expectedFailures:
    js:
        ref: "#3735"
        reason: "no warning at either binding"
        fails:
            - 'after the load: no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after the load: no warning at "bindValueTo=\"$a.submittedResponse\"'
            - 'after step 1 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 1 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - 'after step 2 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 2 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - 'after step 3 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 3 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - 'after step 4 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 4 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - 'after step 5 (submit): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 5 (submit): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - 'after step 6 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 6 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - 'after step 7 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 7 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
    cells:
        ref: "#3735"
        reason: "no warning, and the bound inputs write the current and the submitted response"
        fails:
            - 'after the load: no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after the load: no warning at "bindValueTo=\"$a.submittedResponse\"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 1 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 2 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 3 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - 'after step 4 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 4 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - 'after step 5 (submit): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 5 (submit): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - "after step 6 (typeMath): shows"
            - 'after step 6 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 6 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
            - "after step 7 (typeMath): shows"
            - 'after step 7 (typeMath): no warning at "bindValueTo=\"$a.currentResponse\"'
            - 'after step 7 (typeMath): no warning at "bindValueTo=\"$a.submittedResponse\"'
```

```yaml case
name: a submitted math response is a math in expressions outside the answer, through a reload
doenetML: |
    <answer name="ans"><mathInput name="mi" /><award><when>$mi = x</when></award></answer>
    <feedback condition="$ans.submittedResponse = z">You typed z</feedback>
    <p><boolean>$ans.submittedResponse = z</boolean> <math>$ans.submittedResponse + 1</math></p>
expect: { shows: "[answer] false ＿ + 1" }
steps:
    - { do: typeMath, name: mi, value: z, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] You typed z true z + 1" } }
    - { do: reload, expect: { shows: "[answer] You typed z true z + 1" } }
```

```yaml case
name: a designated value's current response is the value as it is now
doenetML: |
    <graph><point name="P">(0,0)</point></graph>
    <answer name="a"><considerAsResponses>$P.x</considerAsResponses><award><when>$P.x > 1</when></award></answer>
    <p>$a.currentResponse | $a.submittedResponse</p>
expect: { shows: "[graph] [answer] 0 | ＿" }
steps:
    - { do: drag, name: P, to: [3, -3], expect: { shows: "[graph] [answer] 3 | ＿" } }
    - { do: submit, name: a, expect: { shows: "[graph] [answer] 3 | 3" } }
    - { do: drag, name: P, to: [2, -3], expect: { shows: "[graph] [answer] 2 | 3" } }
expectedFailures:
    cells:
        ref: "#3706"
        reason: "a response from a point's coordinate is NaN now and a blank once submitted"
        fails:
            - "after the load: shows"
            - "after step 1 (drag): shows"
            - "after step 2 (submit): shows"
            - "after step 3 (drag): shows"
```

### answer.submitted-response: a submission records the responses as they are, kept until the next

**Statement.** Submitting an answer records each response as it is at that moment, its submitted
response, with its type (TYPES-2.4); what is entered afterwards changes the current response only.
The record is kept through a reload, and the next submission replaces it, a blank or empty
response included. `$a.numSubmissions` counts the submissions, `$a.responseHasBeenSubmitted` is
whether there has been one, and `$a.numSubmittedResponses` is how many responses the last one
recorded (0 before any). Before the first submission every submitted response is missing
(ANSWERS-1.2).

```yaml case
name: the submitted responses are a snapshot, kept through a reload
doenetML: |
    <answer name="a"><mathInput name="mi"/><textInput name="ti"/><booleanInput name="bi"/><award><when>$mi = x and $ti = hi and $bi</when></award></answer>
    <p>$a.currentResponses.mi $a.currentResponses.ti $a.currentResponses.bi | $a.submittedResponses.mi <text extend="$a.submittedResponses.ti"/> <boolean extend="$a.submittedResponses.bi"/> $a.creditAchieved</p>
expect: { shows: "[answer] ＿ false | ＿ ＿ false 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: typeText, name: ti, value: hi, expect: {} }
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[answer] x hi true | ＿ ＿ false 0" } }
    - { do: submit, name: a, expect: { shows: "[answer] x hi true | x hi true 1" } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: setBoolean, name: bi, value: false, expect: { shows: "[answer] y hi false | x hi true 1" } }
    - { do: reload, expect: { shows: "[answer] y hi false | x hi true 1" } }
expectedFailures:
    cells:
        ref: "#3688"
        reason: "a text response's field is typed as a math, so the text made from it is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-value-does-not-fit at "<text extend=\"$a.submittedResponses.ti\"/>"'
            - "after step 3 (setBoolean): shows"
            - "after step 4 (submit): shows"
            - "after step 6 (setBoolean): shows"
            - "after step 7 (reload): shows"
```

```yaml case
name: the next submission replaces the record, a blank response included
doenetML: |
    <answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
    <p>$a.submittedResponse $a.creditAchieved</p>
expect: { shows: "[answer] ＿ 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] x 1" } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] y 0" } }
    - { do: typeMath, name: mi, value: "", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] ＿ 0" } }
    - { do: reload, expect: { shows: "[answer] ＿ 0" } }
```

```yaml case
name: numSubmissions, responseHasBeenSubmitted and numSubmittedResponses count submissions and what they record
doenetML: |
    <answer name="a"><mathInput name="m1"/><mathInput name="m2"/><award><when>$m1 = 1</when></award></answer>
    <p>$a.responseHasBeenSubmitted $a.numSubmissions $a.numSubmittedResponses</p>
expect: { shows: "[answer] false 0 0" }
steps:
    - { do: submit, name: a, expect: { shows: "[answer] true 1 2" } }
    - { do: submit, name: a, expect: { shows: "[answer] true 2 2" } }
    - { do: reload, expect: { shows: "[answer] true 2 2" } }
expectedFailures:
    cells:
        ref: "#2991"
        reason: "numSubmittedResponses is unknown"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$a.numSubmittedResponses'
            - "after step 1 (submit): shows"
            - "after step 2 (submit): shows"
            - "after step 3 (reload): shows"
```

### answer.just-submitted: `justSubmitted` is true from a submission until a change that can change the credit

**Statement.** `$a.justSubmitted` says whether the result shown is that of the answer as it is now:
false until the answer is submitted, and true from a submission until a change that could change
the credit. That is an edit in an input whose response an award reads, even one not entered, or
one that comes back to the value submitted; a value an award compares with changing (ANSWERS-1.1);
or a change in whether anything is entered (ANSWERS-1.9). A change to a response no award reads
leaves it true. The credit recorded stays. It is kept through a reload, and a condition can read
it. A submission whose award compares with a value that is not a number (`0/0`) is still a
submission.

```yaml case
name: justSubmitted is true from a submission until an edit, entered or not
doenetML: |
    <answer name="ans"><mathInput name="mi" /><award>1</award></answer>
    <p>$ans.justSubmitted $ans.creditAchieved</p>
expect: { shows: "[answer] false 0" }
steps:
    - { do: typeMath, name: mi, value: "1", expect: { shows: "[answer] false 0" } }
    - { do: submit, name: ans, expect: { shows: "[answer] true 1" } }
    - { do: editMath, name: mi, value: "0", expect: { shows: "[answer] false 1" } }
    - { do: editMath, name: mi, value: "1", expect: { shows: "[answer] false 1" } }
    - { do: typeMath, name: mi, value: "1", expect: { shows: "[answer] false 1" } }
    - { do: submit, name: ans, expect: { shows: "[answer] true 1" } }
    - { do: typeMath, name: mi, value: "2", expect: { shows: "[answer] false 1" } }
    - { do: typeMath, name: mi, value: "1", expect: { shows: "[answer] false 1" } }
```

```yaml case
name: a response no award reads changing leaves justSubmitted true, unless it changes whether anything is entered
doenetML: |
    <mathInput name="a"/> <mathInput name="b"/>
    <answer name="ans"><award><when>$a != 5</when></award><considerAsResponses>$a $b</considerAsResponses></answer>
    <p>$ans.creditAchieved $ans.justSubmitted</p>
expect: { shows: "[] [] [answer] 0 false" }
steps:
    - { do: submit, name: ans, expect: { shows: "[] [] [answer] 0 true" } }
    - { do: typeMath, name: b, value: "3", expect: { shows: "[] [3] [answer] 0 false" } }
    - { do: submit, name: ans, expect: { shows: "[] [3] [answer] 1 true" } }
    - { do: typeMath, name: b, value: "4", expect: { shows: "[] [4] [answer] 1 true" } }
    - { do: typeMath, name: b, value: "", expect: { shows: "[] [] [answer] 1 false" } }
    - { do: submit, name: ans, expect: { shows: "[] [] [answer] 0 true" } }
    - { do: typeMath, name: a, value: "6", expect: { shows: "[6] [] [answer] 0 false" } }
expectedFailures:
    cells:
        ref: "#3737, #3781"
        reason: "any change to a response turns justSubmitted false (#3737); an input emptied in its editor counts as an entry, so a submission with nothing entered earns credit (#3781)"
        fails:
            - "after step 4 (typeMath): shows"
            - "after step 6 (submit): shows"
            - "after step 7 (typeMath): shows"
```

```yaml case
name: a condition reads justSubmitted, through a reload
doenetML: |
    <answer name="ans"><mathInput name="mi" /><award>1</award></answer>
    <conditionalContent condition="$ans.justSubmitted"><p>Just submitted.</p></conditionalContent><p>end</p>
expect: { shows: "[answer] end" }
steps:
    - { do: submit, name: ans, expect: { shows: "[answer] Just submitted. end" } }
    - { do: typeMath, name: mi, value: "1", expect: { shows: "[answer] end" } }
    - { do: submit, name: ans, expect: { shows: "[answer] Just submitted. end" } }
    - { do: reload, expect: { shows: "[answer] Just submitted. end" } }
```

```yaml case
name: an award comparing with a value that isn't a number is still submitted
doenetML: |
    <answer name="a"><mathInput name="mi" /><award><math><number>0/0</number>+1</math></award></answer>
    <p>$a.justSubmitted $a.creditAchieved</p>
expect: { shows: "[answer] false 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] true 0" } }
```

### answer.own-response: an award reading its own answer's response is an error at load

**Statement.** An award can't read its own answer's responses, current or submitted (`$a`,
`$a.currentResponse`, `$a.submittedResponse`, the record or a field): the answer reads its awards to
find its responses, and its submission writes the record the award would read. Such a reference is
an error at load, at the reference, as a cycle is (NAMES-1.7); the award reads it as a blank, and the
rest of the document renders.

```yaml case
name: an award reading its own submitted response is an error at the reference, and earns nothing
doenetML: |
    <answer name="ans"><mathInput name="mi"/><award><when>$ans.submittedResponse = 5</when></award></answer>
    <p>$ans.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ 0"
    diagnostics: [{ level: error, marks: $ans.submittedResponse }]
steps:
    - { do: typeMath, name: ans, value: "5", expect: { diagnostics: [{ level: error, marks: $ans.submittedResponse }] } }
    - { do: submit, name: ans, expect: { shows: "[answer] ⟦⟧ 0", diagnostics: [{ level: error, marks: $ans.submittedResponse }] } }
    - { do: submit, name: ans, expect: { shows: "[answer] ⟦⟧ 0", diagnostics: [{ level: error, marks: $ans.submittedResponse }] } }
expectedFailures:
    js:
        ref: "#3736"
        reason: "a warning at the answer instead of the error, and the second submission earns credit"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$ans.submittedResponse'
            - 'unexpected warning doenet-w0069 at "<answer name=\"ans\"><mathInput name=\"mi\"/>'
            - 'after step 1 (typeMath): no error at "$ans.submittedResponse'
            - "after step 2 (submit): shows"
            - 'after step 2 (submit): no error at "$ans.submittedResponse'
            - "after step 3 (submit): shows"
            - 'after step 3 (submit): no error at "$ans.submittedResponse'
    cells:
        ref: "#3682"
        reason: "no error, though the answer earns nothing"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$ans.submittedResponse'
            - 'after step 1 (typeMath): no error at "$ans.submittedResponse'
            - "after step 2 (submit): shows"
            - 'after step 2 (submit): no error at "$ans.submittedResponse'
            - "after step 3 (submit): shows"
            - 'after step 3 (submit): no error at "$ans.submittedResponse'
```

```yaml case
name: an award reading its own current response is a cycle, an error at the reference
doenetML: |
    <answer name="ans"><mathInput name="mi" /><award><when>$ans.currentResponses.mi = 5</when></award></answer>
    <answer name="a1"><mathInput name="m1" /><award><when>$a1.currentResponse = 5</when></award></answer>
    <answer name="a2"><mathInput name="m2" /><award><when>$a2.currentResponses = 5</when></award></answer>
    <p>end</p>
expect:
    shows: "[answer] ⟦e0005⟧ [answer] ⟦e0005⟧ [answer] ⟦e0005⟧ end"
    diagnostics:
        - { level: error, marks: $ans.currentResponses.mi, code: doenet-e0005 }
        - { level: error, marks: $a1.currentResponse, code: doenet-e0005 }
        - { level: error, marks: $a2.currentResponses, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#3685"
        reason: "the error is given, but the answer isn't drawn as an answer"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3682"
        reason: "no cycle: no error, and the answer is graded"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$ans.currentResponses.mi'
            - 'after the load: no error at "$a1.currentResponse'
            - 'after the load: no error at "$a2.currentResponses'
```

```yaml case
name: an award reading its own answer as a bare reference, the record or a field is an error at each
doenetML: |
    <answer name="a1"><mathInput name="m1"/><award><when>$a1 = 5</when></award></answer>
    <answer name="a2"><mathInput name="m2"/><award><when>$a2.submittedResponses = 5</when></award></answer>
    <answer name="a3"><mathInput name="m3"/><award><when>$a3.submittedResponses.m3 = 5</when></award></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved</p>
expect:
    shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ 0 0 0"
    diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }]
steps:
    - { do: typeMath, name: m1, value: "5", expect: { diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }] } }
    - { do: typeMath, name: m2, value: "5", expect: { diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }] } }
    - { do: typeMath, name: m3, value: "5", expect: { diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }] } }
    - { do: submit, name: a1, expect: { diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }] } }
    - { do: submit, name: a2, expect: { diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }] } }
    - { do: submit, name: a3, expect: { shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ 0 0 0", diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }] } }
    - { do: submit, name: a1, expect: { diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }] } }
    - { do: submit, name: a2, expect: { diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }] } }
    - { do: submit, name: a3, expect: { shows: "[answer] ⟦⟧ [answer] ⟦⟧ [answer] ⟦⟧ 0 0 0", diagnostics: [{ level: error, marks: $a1 }, { level: error, marks: $a2.submittedResponses }, { level: error, marks: $a3.submittedResponses.m3 }] } }
expectedFailures:
    js:
        ref: "#3736"
        reason: "a warning at each answer instead of the error at the reference, and the second submission earns credit"
        fails:
            - "after the load: shows"
            - 'no error at "$a1"'
            - 'no error at "$a2.submittedResponses"'
            - 'no error at "$a3.submittedResponses.m3"'
            - 'unexpected warning doenet-w0069 at "<answer name=\"a1\"'
            - 'unexpected warning doenet-w0069 at "<answer name=\"a2\"'
            - 'unexpected warning doenet-w0069 at "<answer name=\"a3\"'
            - "after step 6 (submit): shows"
            - "after step 9 (submit): shows"
    cells:
        ref: "#3682"
        reason: "no error, though the answers earn nothing"
        fails:
            - "after the load: shows"
            - 'no error at "$a1"'
            - 'no error at "$a2.submittedResponses"'
            - 'no error at "$a3.submittedResponses.m3"'
            - "after step 6 (submit): shows"
            - "after step 9 (submit): shows"
```

### answer.display-digits-for-responses: a response read from the answer is shown with `displayDigitsForResponses`

**Statement.** A number in a response read from the answer, current or submitted, as a reference,
or in a `<math>` or `<number>` made from it, is shown to `displayDigitsForResponses` significant
digits, 10 by default; the response itself, and what is compared, is as entered.

```yaml case
name: a response is shown to 10 digits by default, and to displayDigitsForResponses
doenetML: |
    <answer name="d"><mathInput name="md" />1.23456789</answer>
    <answer name="s" displayDigitsForResponses="3"><mathInput name="ms" />1.23456789</answer>
    <p><math extend="$d.currentResponse"/> <math extend="$d.submittedResponse"/> | <math extend="$s.currentResponse"/> <number extend="$s.currentResponse"/> $s.submittedResponse $s.creditAchieved</p>
    <p name="n"><number extend="$d.currentResponse"/> <number extend="$d.submittedResponse"/> | <number extend="$s.submittedResponse"/></p>
expect: { shows: "[answer] [answer] ＿ ＿ | ＿ ＿ ＿ 0 ＿ ＿ | ＿" }
steps:
    - { do: typeMath, name: md, value: "1.23456789", expect: {} }
    - { do: typeMath, name: ms, value: "1.23456789", expect: { shows: "[answer] [answer] 1.23456789 ＿ | 1.23 1.23 ＿ 0 1.23456789 ＿ | ＿" } }
    - { do: submit, name: d, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 1.23456789 1.23456789 | 1.23 1.23 1.23 1 1.23456789 1.23456789 | 1.23" } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a number made from a blank response is NaN, not a blank (VALUES-2.3)"
        fails:
            - "after the load: shows"
            - "after step 2 (typeMath): shows"
    cells:
        ref: "#2991"
        reason: "displayDigitsForResponses is refused; a math made from a response shows a math's default digits"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"s\" displayDigitsForResponses='
            - "after step 2 (typeMath): shows"
            - "after step 4 (submit): shows"
```

### answer.extend-copy: an `extend` of an answer shares its submission; a `copy` is an answer of its own

**Statement.** An `<answer extend>` is the same answer again (REFERENCES-1.9): it shows the same
inputs, and shares their responses, its submissions, credit and `justSubmitted`, a submission of
either being a submission of both. So it can't change what is graded: an input, an award or another
response written in it is an error at load, as is a grading attribute (`weight`); a `<label>` and
appearance attributes are allowed. A `copy` is an answer of its own (COPIES-1.1), with its own
inputs, submissions and credit, and may write inputs and awards of its own; its responses are
reached by its source's names (ANSWERS-1.2). A `copyWithState` is a copy starting from its source's
state (COPIES-1.2). Each keeps its submissions through a reload.

```yaml case
name: an extend shares the answer's submission and a copy has its own, through a reload
doenetML: |
    <answer name="a1"><mathInput name="mi"/><award><when>$mi = x+y</when></award></answer>
    <answer extend="$a1" name="a2" /> <answer copy="$a1" name="a3" />
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a1.justSubmitted $a2.justSubmitted $a3.justSubmitted | $a1.submittedResponse $a2.submittedResponse $a3.submittedResponse</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0 false false false | ＿ ＿ ＿" }
steps:
    - { do: typeMath, name: a2.mi, value: x+y, expect: {} }
    - { do: submit, name: a2, expect: { shows: "[answer] [answer] [answer] 1 1 0 true true false | x + y x + y ＿" } }
    - { do: typeMath, name: a3.mi, value: x, expect: {} }
    - { do: submit, name: a3, expect: { shows: "[answer] [answer] [answer] 1 1 0 true true true | x + y x + y x" } }
    - { do: reload, expect: { shows: "[answer] [answer] [answer] 1 1 0 true true true | x + y x + y x" } }
expectedFailures:
    js:
        ref: "#3684"
        reason: "the copy's submission is lost at the reload"
        fails:
            - "after step 5 (reload): shows"
    cells:
        ref: "#3015"
        reason: "an extend or copy of an answer is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<answer extend=\"$a1\" name=\"a2\" />'
            - 'unexpected error cells-banned at "<answer copy=\"$a1\" name=\"a3\" />'
            - 'after step 1 (typeMath): Error: "a2.mi" does not resolve: notFound'
```

```yaml case
name: an extend of a shortcut answer shares a right and then a wrong submission, and its copy grades its own, right and wrong
doenetML: |
    <answer name="a1">x+y</answer>
    <answer extend="$a1" name="a2" /> <answer copy="$a1" name="a3" />
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a1.justSubmitted $a2.justSubmitted $a3.justSubmitted | $a1.currentResponse $a2.currentResponse $a3.currentResponse</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0 false false false | ＿ ＿ ＿" }
steps:
    - { do: typeMath, name: a1, value: x+y, expect: {} }
    - { do: submit, name: a1, expect: { shows: "[answer] [answer] [answer] 1 1 0 true true false | x + y x + y ＿" } }
    - { do: typeMath, name: a2, value: x, expect: { shows: "[answer] [answer] [answer] 1 1 0 false false false | x x ＿" } }
    - { do: submit, name: a2, expect: { shows: "[answer] [answer] [answer] 0 0 0 true true false | x x ＿" } }
    - { do: typeMath, name: a3, value: x+y, expect: {} }
    - { do: submit, name: a3, expect: { shows: "[answer] [answer] [answer] 0 0 1 true true true | x x x + y" } }
    - { do: typeMath, name: a3, value: x, expect: {} }
    - { do: submit, name: a3, expect: { shows: "[answer] [answer] [answer] 0 0 0 true true true | x x x" } }
    - { do: typeMath, name: a1, value: x+y, expect: {} }
    - { do: submit, name: a1, expect: { shows: "[answer] [answer] [answer] 1 1 0 true true true | x + y x + y x" } }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "an extend or copy of an answer is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<answer extend=\"$a1\" name=\"a2\" />"'
            - 'unexpected error cells-banned at "<answer copy=\"$a1\" name=\"a3\" />"'
            - "after step 2 (submit): shows"
            - "after step 3 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
```

```yaml case
name: an extend can't write inputs, awards or weight; a label is allowed, and a copy writes its own
doenetML: |
    <answer name="ans"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
    <answer name="e1" extend="$ans"><textInput/></answer>
    <answer name="e2" extend="$ans" weight="2"/>
    <answer name="e3" extend="$ans"><label>Again</label></answer>
    <answer name="c" copy="$ans"><textInput name="ti"/><award credit="0.5"><when>$ti = a</when></award></answer>
    <p>$c.creditAchieved $c.submittedResponses.mi $c.submittedResponses.ti</p>
expect:
    shows: "[answer] ⟦e0084⟧ ⟦e0083⟧ [answer] [answer] 0 ＿ ＿"
    diagnostics:
        - { level: error, marks: '<answer name="e1" extend="$ans"><textInput/></answer>', code: doenet-e0084 }
        - { level: error, marks: '<answer name="e2" extend="$ans" weight="2"/>', code: doenet-e0083 }
steps:
    - do: typeText
      name: c.ti
      value: a
      expect:
          diagnostics:
              - { level: error, marks: '<answer name="e1" extend="$ans"><textInput/></answer>', code: doenet-e0084 }
              - { level: error, marks: '<answer name="e2" extend="$ans" weight="2"/>', code: doenet-e0083 }
    - do: submit
      name: c
      expect:
          shows: "[answer] ⟦e0084⟧ ⟦e0083⟧ [answer] [answer] 0.5 ＿ a"
          diagnostics:
              - { level: error, marks: '<answer name="e1" extend="$ans"><textInput/></answer>', code: doenet-e0084 }
              - { level: error, marks: '<answer name="e2" extend="$ans" weight="2"/>', code: doenet-e0083 }
expectedFailures:
    js:
        ref: "#2756"
        reason: "the fields of a copy that writes content of its own name nothing (item 3)"
        fails:
            - 'unexpected warning doenet-w0104 at "$c.submittedResponses.mi'
            - 'unexpected warning doenet-w0104 at "$c.submittedResponses.ti'
            - "after step 2 (submit): shows"
    cells:
        ref: "#3015"
        reason: "an extend or copy of an answer is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<answer name=\"e3\" extend=\"$ans\"><label>'
            - 'unexpected error cells-banned at "<answer name=\"c\" copy=\"$ans\"><textInput'
            - 'after step 1 (typeText): Error: "c.ti" does not resolve: notFound'
```

```yaml case
name: an award in an answer's extend in a case not shown is an error at load; a label copy and hide are allowed; a copy of a text answer writing a math input records it
doenetML: |
    <booleanInput name="b"/>
    <answer name="ans"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
    <conditionalContent><case condition="$b"><answer extend="$ans"><award><when>true</when></award></answer></case></conditionalContent>
    <label name="l">Once more</label>
    <answer name="e3" extend="$ans" hide/><answer name="e4" extend="$ans"><label copy="$l"/></answer>
    <answer name="ans3" type="text">hello</answer><answer name="ans4" copy="$ans3"><mathInput name="mi2"/></answer>
    <p name="p">$ans4.submittedResponses $ans4.numResponses</p>
expect:
    diagnostics:
        - { level: error, marks: <answer extend="$ans"><award><when>true</when></award></answer>, code: doenet-e0084 }
steps:
    - { do: typeMath, name: ans4.mi2, value: z, expect: { diagnostics: [{ level: error, marks: <answer extend="$ans"><award><when>true</when></award></answer> }] } }
    - { do: submit, name: ans4, expect: { showsOf: [{ name: p, shows: "z 1" }], diagnostics: [{ level: error, marks: <answer extend="$ans"><award><when>true</when></award></answer> }] } }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "an extend or copy of an answer is cells-banned"
        fails:
            - 'after the load: unexpected error cells-banned at "<answer name=\"e3\" extend=\"$ans\" hide/>"'
            - 'after the load: unexpected error cells-banned at "<answer name=\"e4\" extend=\"$ans\">'
            - 'after the load: unexpected error cells-banned at "<answer name=\"ans4\" copy=\"$ans3\">'
            - 'after the load: unexpected error cells-unknown-prop at "$ans4.numResponses"'
            - "after step 1 (typeMath): Error: \"ans4.mi2\" does not resolve"
```

```yaml case
name: a copyWithState is an answer of its own, with its own credit
doenetML: |
    <answer name="ans"><mathInput name="mi" prefill="x"/><award><when>$mi = x</when></award></answer>
    <answer name="ans2" copyWithState="$ans"><textInput name="ti"/><award credit="0.5"><when>$ti = a</when></award></answer>
    <p>$ans.creditAchieved $ans2.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: submit, name: ans, expect: { shows: "[answer] [answer] 1 0" } }
    - { do: typeText, name: ans2.ti, value: a, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] [answer] 1 1" } }
    - { do: reload, expect: { shows: "[answer] [answer] 1 1" } }
expectedFailures:
    js:
        ref: "#3684"
        reason: "the copyWithState's submission is lost at the reload"
        fails:
            - "after step 4 (reload): shows"
    cells:
        ref: "#3015"
        reason: "a copyWithState of an answer is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<answer name=\"ans2\" copyWithState=\"$ans\">'
            - "after step 1 (submit): shows"
            - 'after step 2 (typeText): Error: "ans2.ti" does not resolve: notFound'
```

## D. Credit and choices

How an answer's credit is computed from its awards and its choices. That credit records the last
submission is ANSWERS-1.1's, and that nothing entered earns nothing, ANSWERS-1.9's; how an award
compares a response, and a credit computed from the responses, are part B's (`answer.compare`,
`answer.match-partial`, `answer.credit-formula`). What is the answer's own is stated here: an
award's and a choice's `credit`, how the credits of several awards make the answer's,
`numAwardsCredited`, a choice answer's credit and what its submission records, `creditByAttempt`,
`disableWrongChoices`, `colorInputsSeparately` and how the credit is shown. What a `<choiceInput>`
and its `<choice>`s do on their own (choosing, `selectMultiple`, `shuffleOrder`) is the
`<choiceInput>` spec's ([choiceInput.md](choiceInput.md)); the feedback an award or a choice gives
is the `<feedback>` spec's ([feedback.md](feedback.md)).

### answer.credit: an award's or a choice's `credit` is a number from 0 to 1, full credit when not written

**Statement.** An award's `credit` is the credit it gives when the answer uses it, 1 when it isn't
written; a choice's `credit` is the credit of choosing it, 0 when it isn't written. `$aw.credit` and
`$c.credit` are that credit as a number from 0 to 1: one written below 0 is 0, one above 1 is 1, and
one that isn't a number or is blank is 0, with the diagnostics `answer.credit-formula` states;
a credit computed from the responses is `answer.credit-formula`'s too. A boolean is a
credit too, 1 when true and 0 when false: `true`, a `<boolean>`, a boolean expression or a
`<booleanInput>`, with no diagnostic. A credit written as a reference or an expression follows what
it reads (ATTRIBUTES-1.2, ATTRIBUTES-1.3), and a write to `$aw.credit` or `$c.credit`, by an
`<updateValue>` or an input bound to it, changes it (PROPERTIES-1.2) and sets it as a number from 0 to 1, whatever type the write
gives (ACTIONS-1.3). A submission gives the credit as it is then (ANSWERS-1.1).

```yaml case
name: an award's and a choice's credit are numbers from 0 to 1
doenetML: |
    <answer name="a">
      <award name="aw1" credit="2"><when>true</when></award>
      <award name="aw2" credit="-1"><when>true</when></award>
      <award name="aw4" credit="0.4"><when>true</when></award>
      <award name="aw5"><when>true</when></award>
    </answer>
    <answer name="b"><award name="aw3" credit="abc"><when>true</when></award></answer>
    <choiceInput>
      <choice name="c1" credit="2">a</choice>
      <choice name="c2" credit="-1">b</choice>
      <choice name="c3" credit="0.4">c</choice>
      <choice name="c4">d</choice>
    </choiceInput>
    <p>$aw1.credit, $aw2.credit, $aw3.credit, $aw4.credit, $aw5.credit, $c1.credit, $c2.credit, $c3.credit, $c4.credit</p>
expect:
    shows: "[answer] [answer] [] 1, 0, 0, 0.4, 1, 1, 0, 0.4, 0"
    diagnostics:
        - { level: warning, marks: credit="abc" }
expectedFailures:
    js:
        ref: "#3733"
        reason: "no warning at a credit that isn't a number"
        fails:
            - 'no warning at "credit=\"abc\"'
    cells:
        ref: "#3734"
        reason: "the answer with credit=\"abc\" is refused, so its award's credit is a blank, with no warning"
        fails:
            - "after the load: shows"
            - 'no warning at "credit=\"abc\"'
            - 'unexpected error cells-bad-attribute-value at "<answer name=\"b\">'
```

```yaml case
name: a credit follows what it reads, and a write sets it, from 0 to 1
doenetML: |
    <mathInput name="mi" prefill="0.5"/>
    <answer name="ans"><mathInput name="x"/><award name="aw1" credit="$mi"><when>true</when></award></answer>
    <answer name="ans2"><mathInput name="y"/><award name="aw2"><when>true</when></award></answer>
    <updateValue name="uv1" target="$aw2.credit" newValue="2"/>
    <updateValue name="uv2" target="$aw2.credit" newValue="0.3"/>
    <choiceInput><choice name="c">a</choice></choiceInput>
    <mathInput name="bind" bindValueTo="$c.credit"/>
    <p>$aw1.credit, $aw2.credit, $c.credit</p>
expect: { shows: "[0.5] [answer] [answer] [] [0] 0.5, 1, 0" }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { shows: "[3] [answer] [answer] [] [0] 1, 1, 0" } }
    - { do: typeMath, name: mi, value: "0.2", expect: { shows: "[0.2] [answer] [answer] [] [0] 0.2, 1, 0" } }
    - { do: click, name: uv2, expect: { shows: "[0.2] [answer] [answer] [] [0] 0.2, 0.3, 0" } }
    - { do: click, name: uv1, expect: { shows: "[0.2] [answer] [answer] [] [0] 0.2, 1, 0" } }
    - { do: typeMath, name: bind, value: "4", expect: { shows: "[0.2] [answer] [answer] [] [1] 0.2, 1, 1" } }
    - { do: typeMath, name: bind, value: "0.5", expect: { shows: "[0.2] [answer] [answer] [] [0.5] 0.2, 1, 0.5" } }
    - { do: typeMath, name: x, value: "1", expect: {} }
    - { do: submit, name: ans, expect: { references: [{ ref: $ans.creditAchieved, value: 0.2 }] } }
    - { do: click, name: uv2, expect: { shows: "[0.2] [answer] [answer] [] [0.5] 0.2, 0.3, 0.5" } }
    - { do: typeMath, name: y, value: "1", expect: {} }
    - { do: submit, name: ans2, expect: { references: [{ ref: $ans2.creditAchieved, value: 0.3 }] } }
expectedFailures:
    cells:
        ref: "#3758"
        reason: "a write to an award's credit changes nothing, with a warning, and a choice's credit written through a bound input is lost at a reload"
        fails:
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv1\" target=\"$aw2.credit\" newValue='
            - "after step 3 (click): shows"
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv2\" target=\"$aw2.credit\" newValue='
            - "after step 9 (click): shows"
            - "after step 11 (submit): $ans2.creditAchieved is"
            - "after a save and reload"
```

```yaml case
principle: ACTIONS-1.3
name: a credit is written as a number, whatever type the write gives
doenetML: |
    <answer name="ans"><mathInput name="x"/><award name="aw"><when>true</when></award></answer>
    <updateValue name="uv0" target="$aw.credit" newValue="0"/>
    <updateValue name="uvBool" target="$aw.credit" newValue="1" type="boolean"/>
    <choiceInput><choice name="c">a</choice></choiceInput>
    <updateValue name="uvText" target="$c.credit" newValue="0.25" type="text"/>
    <p>$aw.credit, $c.credit</p>
expect:
    shows: "[answer] [] 1, 0"
    diagnostics:
        - { level: error, marks: type="boolean" }
        - { level: error, marks: type="text" }
steps:
    - { do: click, name: uv0, expect: { shows: "[answer] [] 0, 0", diagnostics: [{ level: error, marks: type="boolean" }, { level: error, marks: type="text" }] } }
    - { do: click, name: uvBool, expect: { shows: "[answer] [] 1, 0", diagnostics: [{ level: error, marks: type="boolean" }, { level: error, marks: type="text" }] } }
    - { do: click, name: uvText, expect: { shows: "[answer] [] 1, 0.25", diagnostics: [{ level: error, marks: type="boolean" }, { level: error, marks: type="text" }] } }
    - { do: typeMath, name: x, value: "1", expect: { diagnostics: [{ level: error, marks: type="boolean" }, { level: error, marks: type="text" }] } }
    - { do: submit, name: ans, expect: { references: [{ ref: $ans.creditAchieved, value: 1 }], diagnostics: [{ level: error, marks: type="boolean" }, { level: error, marks: type="text" }] } }
expectedFailures:
    cells:
        ref: "#3758"
        reason: "a write to an award's credit changes nothing, with a warning; the text 0.25 written to a choice's credit makes it 1, lost at a reload; no error at a type that disagrees"
        fails:
            - 'no error at "type=\"boolean\"'
            - 'no error at "type=\"text\"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv0\" target=\"$aw.credit\" newValue='
            - "after step 1 (click): shows"
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uvBool\" target=\"$aw.credit\" newValue='
            - "after step 3 (click): shows"
            - "after a save and reload"
```

```yaml case
name: a boolean credit is 1 when true and 0 when false
doenetML: |
    <boolean name="t">true</boolean><boolean name="f">false</boolean><number name="n">3</number>
    <booleanInput name="bi" prefill="true"/>
    <answer name="a1"><award credit="$t"><when>true</when></award></answer>
    <answer name="a2"><award credit="$f"><when>true</when></award></answer>
    <answer name="a3"><award credit="$n > 2"><when>true</when></award></answer>
    <answer name="a4"><award credit="$t and not $f"><when>true</when></award></answer>
    <answer name="a5"><award credit="true"><when>true</when></award></answer>
    <answer name="a6"><award credit="$bi"><when>true</when></award></answer>
    <answer name="a7"><choiceInput name="ci"><choice credit="$t">yes</choice><choice credit="$f">no</choice></choiceInput></answer>
    <p>$a1.creditAchieved $a2.creditAchieved $a3.creditAchieved $a4.creditAchieved $a5.creditAchieved $a6.creditAchieved $a7.creditAchieved</p>
expect: { shows: "true false 3 [true] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 0 0 0 0 0 0 0" }
steps:
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - { do: submit, name: a5, expect: {} }
    - { do: submit, name: a6, expect: { shows: "true false 3 [true] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 1 1 1 1 0" } }
    - { do: setBoolean, name: bi, value: false, expect: {} }
    - { do: submit, name: a6, expect: { shows: "true false 3 [false] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 1 1 1 0 0" } }
    - { do: choose, name: ci, text: "yes", expect: {} }
    - { do: submit, name: a7, expect: { shows: "true false 3 [false] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 1 1 1 0 1" } }
    - { do: choose, name: ci, text: "no", expect: {} }
    - { do: submit, name: a7, expect: { shows: "true false 3 [false] [answer] [answer] [answer] [answer] [answer] [answer] [answer] 1 0 1 1 1 0 0" } }
expectedFailures:
    cells:
        ref: "#3759"
        reason: "a boolean credit is a type-mix warning, a boolean expression NaN; credit shows before a submission (#3009)"
        fails:
            - "after the load: shows"
            - 'unexpected warning doenet-w0203 at "$t"'
            - 'unexpected warning doenet-w0203 at "$f"'
            - "after step 6 (submit): shows"
            - "after step 8 (submit): shows"
            - "after step 10 (submit): shows"
            - "after step 12 (submit): shows"
```

```yaml case
name: a credit from a comparison with a value that can change
doenetML: |
    <textInput name="animal" prefill="cat"/>
    <answer name="a">
      <choiceInput name="ci">
        <choice credit="$animal=cat">meow</choice>
        <choice credit="$animal=dog">woof</choice>
      </choiceInput>
    </answer>
    <answer name="b" type="text">
      <award credit="$animal=cat"><text>meow</text></award>
      <award credit="$animal=dog"><text>woof</text></award>
    </answer>
    <p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[cat] [answer] [answer] 0 0" }
steps:
    - { do: choose, name: ci, text: meow, expect: {} }
    - { do: typeText, name: b, value: meow, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[cat] [answer] [answer] 1 1" } }
    - { do: choose, name: ci, text: woof, expect: {} }
    - { do: typeText, name: b, value: woof, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[cat] [answer] [answer] 0 0" } }
    - { do: typeText, name: animal, value: dog, expect: { shows: "[dog] [answer] [answer] 0 0" } }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[dog] [answer] [answer] 1 1" } }
    - { do: choose, name: ci, text: meow, expect: {} }
    - { do: typeText, name: b, value: meow, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[dog] [answer] [answer] 0 0" } }
expectedFailures:
    cells:
        ref: "#3759"
        reason: "a boolean expression as a credit is NaN on an award and 0 on a choice"
        fails:
            - "after the load: shows"
            - "after step 4 (submit): shows"
            - "after step 8 (submit): shows"
            - "after step 9 (typeText): shows"
            - "after step 11 (submit): shows"
            - "after step 15 (submit): shows"
```

### answer.awards-credited: the answer's credit is the largest credit of its awards that hold, or the sum of `numAwardsCredited` of them

**Statement.** At a submission, an award holds when its condition is true of the responses (part B).
By default the answer uses one award, the one that holds with the largest credit, the first written
among equals, and its credit is the answer's. With `numAwardsCredited="n"` it uses up to `n` of them,
the largest credits first, and its credit is their sum, at most 1: credits that add up to 1, such as
six of `1/6`, give full credit. An award with `matchPartial` holds for the part of its condition
that is true, and its credit is that fraction of its `credit` (`answer.match-partial`). An award with
`credit="0"` that holds is used, when a place is left among the `n`, and gives nothing. `$aw.awarded`
is true for the awards the last submission used, and `$aw` written bare is `$aw.awarded`
(REFERENCES-1.3). Whether or not the answer used it, `$aw.fractionSatisfied` is the part of the
award's condition that held at the last submission (1 or 0 without `matchPartial`), and
`$aw.creditAchieved` that part of its credit; before a submission both are 0. `numAwardsCredited` may be a reference, read at the submission.

```yaml case
name: numAwardsCredited read from an input, 1 using the largest credit and more adding up the largest, at most 1
doenetML: |
    <mathInput name="nAwards" prefill="1"/><mathInput name="combined" prefill="1"/>
    <mathInput name="mi1"/><mathInput name="mi2"/>
    <answer numAwardsCredited="$nAwards" name="a">
      <award name="g1" credit="0.4" referencesAreResponses="$mi1"><when>$mi1 > 3</when></award>
      <award name="g2" credit="0.4" referencesAreResponses="$mi2"><when>$mi2 > 3</when></award>
      <award name="d" credit="$combined"><when>$mi1 > 3 and $mi2 > 3 and $mi1 != $mi2</when></award>
      <award name="n1" credit="0"><when><isNumber>$mi1</isNumber></when></award>
      <award name="n2" credit="0"><when>isnumber($mi2)</when></award>
    </answer>
    <p>$a.creditAchieved: $g1 $g2 $d $n1 $n2</p>
expect: { shows: "[1] [1] [] [] [answer] 0: false false false false false" }
steps:
    - { do: typeMath, name: mi2, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "[1] [1] [] [1] [answer] 0: false false false false true" } }
    - { do: typeMath, name: mi1, value: "0", expect: {} }
    - { do: submit, name: a, expect: { shows: "[1] [1] [0] [1] [answer] 0: false false false true false" } }
    - { do: typeMath, name: nAwards, value: "3", expect: { shows: "[3] [1] [0] [1] [answer] 0: false false false true false" } }
    - { do: submit, name: a, expect: { shows: "[3] [1] [0] [1] [answer] 0: false false false true true" } }
    - { do: typeMath, name: mi1, value: "4", expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [1] [4] [1] [answer] 0.4: true false false true true" } }
    - { do: typeMath, name: nAwards, value: "1", expect: { shows: "[1] [1] [4] [1] [answer] 0.4: true false false true true" } }
    - { do: submit, name: a, expect: { shows: "[1] [1] [4] [1] [answer] 0.4: true false false false false" } }
    - { do: typeMath, name: mi2, value: "4", expect: {} }
    - { do: submit, name: a, expect: { shows: "[1] [1] [4] [4] [answer] 0.4: true false false false false" } }
    - { do: typeMath, name: nAwards, value: "3", expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [1] [4] [4] [answer] 0.8: true true false true false" } }
    - { do: typeMath, name: mi2, value: "5", expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [1] [4] [5] [answer] 1: true true true false false" } }
    - { do: typeMath, name: nAwards, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "[1] [1] [4] [5] [answer] 1: false false true false false" } }
    - { do: typeMath, name: combined, value: "0.2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[1] [0.2] [4] [5] [answer] 0.4: true false false false false" } }
    - { do: typeMath, name: nAwards, value: "2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[2] [0.2] [4] [5] [answer] 0.8: true true false false false" } }
    - { do: typeMath, name: nAwards, value: "3", expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [0.2] [4] [5] [answer] 1: true true true false false" } }
expectedFailures:
    cells:
        ref: "#3760"
        reason: "numAwardsCredited given by reference makes the answer cells-unsupported"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer numAwardsCredited=\"$nAwards\" name=\"a\">'
            - "after step 2 (submit): Error: the"
```

```yaml case
name: by default one award, the largest credit, the first written among equals
doenetML: |
    <answer name="a"><mathInput name="mi"/><award name="g1" credit="0.5"><when>$mi > 0</when></award><award name="g2" credit="0.5"><when>$mi > 1</when></award><award name="g3" credit="0.3"><when>$mi > 2</when></award></answer>
    <answer name="b"><mathInput name="mj"/><award name="h3" credit="0.3"><when>$mj > 2</when></award><award name="h2" credit="0.5"><when>$mj > 1</when></award><award name="h1" credit="0.5"><when>$mj > 0</when></award></answer>
    <p>$a.creditAchieved: $g1 $g2 $g3 | $b.creditAchieved: $h1 $h2 $h3</p>
expect: { shows: "[answer] [answer] 0: false false false | 0: false false false" }
steps:
    - { do: typeMath, name: mi, value: "3", expect: {} }
    - { do: typeMath, name: mj, value: "3", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] 0.5: true false false | 0.5: false true false" } }
expectedFailures:
    cells:
        ref: "#3761"
        reason: "a used award of credit 0.5 shows false"
        fails:
            - "after step 4 (submit): shows"
```

```yaml case
name: three awards credited from nine, the largest first
doenetML: |
    <mathInput name="mi1"/><mathInput name="mi2"/><mathInput name="mi3"/>
    <answer numAwardsCredited="3" name="a">
      <award credit="0.2" referencesAreResponses="$mi1"><when>$mi1 > 0</when></award>
      <award credit="0.2" referencesAreResponses="$mi2"><when>$mi2 > 0</when></award>
      <award credit="0.2" referencesAreResponses="$mi3"><when>$mi3 > 0</when></award>
      <award credit="0.1"><when>$mi1 > $mi2</when></award>
      <award credit="0.1"><when>$mi1 > $mi3</when></award>
      <award credit="0.1"><when>$mi2 > $mi3</when></award>
      <award credit="0.35"><when>$mi1 + $mi2 > 5</when></award>
      <award credit="0.35"><when>$mi1 + $mi3 > 5</when></award>
      <award credit="0.35"><when>$mi2 + $mi3 > 5</when></award>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[] [] [] [answer] 0" }
steps:
    - { do: typeMath, name: mi1, value: "-5", expect: {} }
    - { do: typeMath, name: mi2, value: "-4", expect: {} }
    - { do: typeMath, name: mi3, value: "-5", expect: {} }
    - { do: submit, name: a, expect: { shows: "[-5] [-4] [-5] [answer] 0.1" } }
    - { do: typeMath, name: mi1, value: "-3", expect: {} }
    - { do: submit, name: a, expect: { shows: "[-3] [-4] [-5] [answer] 0.3" } }
    - { do: typeMath, name: mi1, value: "8", expect: {} }
    - { do: submit, name: a, expect: { shows: "[8] [-4] [-5] [answer] 0.4" } }
    - { do: typeMath, name: mi2, value: "-2", expect: {} }
    - { do: submit, name: a, expect: { shows: "[8] [-2] [-5] [answer] 0.65" } }
    - { do: typeMath, name: mi2, value: "9", expect: {} }
    - { do: submit, name: a, expect: { shows: "[8] [9] [-5] [answer] 0.75" } }
    - { do: typeMath, name: mi2, value: "11", expect: {} }
    - { do: submit, name: a, expect: { shows: "[8] [11] [-5] [answer] 0.9" } }
    - { do: typeMath, name: mi3, value: "-1", expect: {} }
    - { do: submit, name: a, expect: { shows: "[8] [11] [-1] [answer] 1" } }
```

```yaml case
name: numAwardsCredited larger than the number of awards adds up every award that holds
doenetML: |
    <answer name="a" numAwardsCredited="5"><mathInput name="mi"/><award credit="0.3"><when>$mi > 0</when></award><award credit="0.4"><when>$mi > 1</when></award></answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: mi, value: "3", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0.7" } }
    - { do: typeMath, name: mi, value: "0.5", expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0.3" } }
```

```yaml case
name: credits that add up to 1 give full credit
doenetML: |
    <booleanInput name="b1"/><booleanInput name="b2"/><booleanInput name="b3"/>
    <booleanInput name="b4"/><booleanInput name="b5"/><booleanInput name="b6"/>
    <answer name="a" numAwardsCredited="6">
      <award credit="1/6"><when>$b1</when></award>
      <award credit="1/6"><when>$b2</when></award>
      <award credit="1/6"><when>$b3</when></award>
      <award credit="1/6"><when>$b4</when></award>
      <award credit="1/6"><when>$b5</when></award>
      <award credit="1/6"><when>$b6</when></award>
    </answer>
expect: {}
steps:
    - { do: setBoolean, name: b1, value: true, expect: {} }
    - { do: setBoolean, name: b2, value: true, expect: {} }
    - { do: setBoolean, name: b3, value: true, expect: {} }
    - { do: setBoolean, name: b4, value: true, expect: {} }
    - { do: setBoolean, name: b5, value: true, expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0.8333333333333334 }] } }
    - { do: setBoolean, name: b6, value: true, expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 1 }] } }
```

```yaml case
name: awards of credit 0 that hold are used while places are left
doenetML: |
    <mathInput name="mi1"/><mathInput name="mi2"/><mathInput name="mi3"/>
    <answer numAwardsCredited="3" name="a">
      <award name="right" referencesAreResponses="$mi1 $mi2 $mi3" matchPartial><when>$mi1=x and $mi2=y and $mi3=z</when></award>
      <award credit="0" name="none"><when>$mi1!=x and $mi2!=y and $mi3!=z</when></award>
      <award credit="0" name="xw"><when>$mi2=x or $mi3=x</when></award>
      <award credit="0" name="yw"><when>$mi1=y or $mi3=y</when></award>
      <award credit="0" name="zw"><when>$mi1=z or $mi2=z</when></award>
    </answer>
    <p name="p">$a.creditAchieved: $right $none $xw $yw $zw</p>
expect: { shows: "[] [] [] [answer] 0: false false false false false" }
steps:
    - { do: typeMath, name: mi1, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[z] [] [] [answer] 0: false true false false true" } }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0.3333333333333333 }] } }
    - { do: typeMath, name: mi3, value: x, expect: { showsOf: [{ name: p, shows: "0.333: true false false false true" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0.333: true false true false true" }] } }
    - { do: typeMath, name: mi1, value: y, expect: {} }
    - { do: typeMath, name: mi2, value: z, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0: false true true true false" }] } }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0.333: true false true true false" }] } }
    - { do: typeMath, name: mi3, value: z, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0.667: true false false true false" }] } }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1: true false false false false" }] } }
expectedFailures:
    cells:
        ref: "#3761"
        reason: "a matchPartial award that partly holds isn't awarded, nor one of credit 0 (#3718)"
        fails:
            - "after step 2 (submit): shows"
            - "after step 5 (typeMath): p shows"
            - "after step 6 (submit): p shows"
            - "after step 9 (submit): p shows"
            - "after step 11 (submit): p shows"
            - "after step 13 (submit): p shows"
```

```yaml case
name: an award holding a math and one with a condition on a point, both credited
doenetML: |
    <graph><point name="P"/></graph>
    <answer numAwardsCredited="2" name="a">
      <mathInput name="mi"/>
      <award credit="0.6"><math>x^2</math></award>
      <award credit="0.4" referencesAreResponses="$P.x"><when>$P.x > 0</when></award>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[graph] [answer] 0" }
steps:
    - { do: typeMath, name: mi, value: x^2, expect: {} }
    - { do: submit, name: a, expect: { shows: "[graph] [answer] 0.6" } }
    - { do: drag, name: P, to: [2, -7], expect: {} }
    - { do: submit, name: a, expect: { shows: "[graph] [answer] 1" } }
    - { do: typeMath, name: mi, value: y^2, expect: {} }
    - { do: submit, name: a, expect: { shows: "[graph] [answer] 0.4" } }
```

```yaml case
name: each award records what it earned at the last submission, whether or not the answer used it
doenetML: |
    <answer name="a">
      <mathInput name="mi"/>
      <award name="aw1"><when>$mi > 1</when></award>
      <award name="aw2" credit="0.5"><when>$mi > 0</when></award>
      <award name="aw3" credit="0.4" matchPartial><when>$mi > 0 and $mi > 5</when></award>
    </answer>
    <p>$a.creditAchieved: $aw1 $aw2 $aw3 | $aw1.creditAchieved $aw2.creditAchieved $aw3.creditAchieved | $aw1.fractionSatisfied $aw2.fractionSatisfied $aw3.fractionSatisfied</p>
expect: { shows: "[answer] 0: false false false | 0 0 0 | 0 0 0" }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { shows: "[answer] 0: false false false | 0 0 0 | 0 0 0" } }
    - { do: submit, name: a, expect: { shows: "[answer] 1: true false false | 1 0.5 0.2 | 1 1 0.5" } }
    - { do: typeMath, name: mi, value: "0.5", expect: { shows: "[answer] 1: true false false | 1 0.5 0.2 | 1 1 0.5" } }
    - { do: submit, name: a, expect: { shows: "[answer] 0.5: false true false | 0 0.5 0.2 | 0 1 0.5" } }
expectedFailures:
    cells:
        ref: "#3761"
        reason: "an award has no creditAchieved, and a used award of credit 0.5 shows false"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$aw1.creditAchieved"'
            - 'unexpected error cells-unknown-prop at "$aw2.creditAchieved"'
            - 'unexpected error cells-unknown-prop at "$aw3.creditAchieved"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (submit): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (submit): shows"
```

### answer.choice-credit: a choice answer gives the credit of the choice chosen

**Statement.** An answer holding a `<choiceInput>` with no award, written in it or made from its
`<choice>` children (answer.choices), gives at a submission the credit of the choice chosen (its
`credit`, answer.credit), whatever order the choices are shown in, and 0 with none chosen. A credit
that follows a value, such as a choice made by a repeat whose credit reads an input, is read at the
submission. With `selectMultiple`, the right choices are those whose credit is 1 (a credit above 1
counts as 1): the answer gives 1 when exactly the right choices are chosen, and 0 otherwise; with
`matchPartial`, written on the answer or the choice input, it gives the right choices chosen over the
choices that are right or chosen. With none chosen it gives 0, with or without `matchPartial`, even
where no choice is right: nothing entered earns nothing (ANSWERS-1.9). An answer with an award of its own compares as its awards do,
and its choices' credits give nothing: a `credit` written on one of its choices is a warning at it
(DIAGNOSTICS-2.8). An award may compare the choice input's value with a choice's text.

```yaml case
name: the choices of a choice input written in the answer give their credit
doenetML: |
    <answer name="a">
      <choiceInput name="ci">
        <choice credit="0.5">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
      </choiceInput>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: choose, name: ci, text: dog, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: choose, name: ci, text: monkey, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: choose, name: ci, text: cat, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0.5" } }
```

```yaml case
name: a shuffled choice gives its credit wherever it is shown
variants: [1, 2, 3]
doenetML: |
    <answer name="a" shuffleOrder>
      <choice credit="0.5">cat</choice>
      <choice credit="1">dog</choice>
      <choice>monkey</choice>
      <choice>rabbit</choice>
      <choice>squirrel</choice>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: choose, name: a, text: dog, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1" } }
    - { do: choose, name: a, text: monkey, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0" } }
    - { do: choose, name: a, text: cat, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0.5" } }
```

```yaml case
name: a choice's credit above 1 counts as 1, and below 0 as 0
doenetML: |
    <answer name="a">
      <choiceInput name="ci"><choice credit="2">cat</choice><choice credit="-1">dog</choice><choice>monkey</choice></choiceInput>
    </answer>
    <answer name="m">
      <choiceInput name="cm" selectMultiple><choice credit="2">cat</choice><choice credit="1">dog</choice><choice>monkey</choice></choiceInput>
    </answer>
    <p>$a.creditAchieved $m.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: choose, name: ci, text: cat, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 1 0" } }
    - { do: choose, name: ci, text: dog, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: choose, name: cm, text: [dog], expect: {} }
    - { do: submit, name: m, expect: { shows: "[answer] [answer] 0 0" } }
    - { do: choose, name: cm, text: [cat, dog], expect: {} }
    - { do: submit, name: m, expect: { shows: "[answer] [answer] 0 1" } }
    - { do: choose, name: cm, text: [cat, dog, monkey], expect: {} }
    - { do: submit, name: m, expect: { shows: "[answer] [answer] 0 0" } }
```

```yaml case
name: with selectMultiple, exactly the right choices give 1, and with matchPartial a share
doenetML: |
    <answer name="a">
      <choiceInput name="ca" selectMultiple><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>monkey</choice></choiceInput>
    </answer>
    <answer name="b">
      <choiceInput name="cb" selectMultiple matchPartial><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>monkey</choice></choiceInput>
    </answer>
    <answer name="c" matchPartial>
      <choiceInput name="cc" selectMultiple><choice credit="1">cat</choice><choice credit="1">dog</choice><choice>monkey</choice></choiceInput>
    </answer>
    <answer name="d" selectMultiple matchPartial>
      <choice credit="1">cat</choice><choice credit="1">dog</choice><choice>monkey</choice>
    </answer>
    <p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved $d.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] [answer] 0 0 0 0" }
steps:
    - { do: choose, name: ca, text: [dog], expect: {} }
    - { do: choose, name: cb, text: [dog], expect: {} }
    - { do: choose, name: cc, text: [dog], expect: {} }
    - { do: choose, name: d, text: [dog], expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { showsOf: [{ name: p, shows: "0 0.5 0.5 0.5" }] } }
    - { do: choose, name: ca, text: [cat, dog], expect: {} }
    - { do: choose, name: cb, text: [cat, dog], expect: {} }
    - { do: choose, name: cc, text: [cat, dog], expect: {} }
    - { do: choose, name: d, text: [cat, dog], expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { showsOf: [{ name: p, shows: "1 1 1 1" }] } }
    - { do: choose, name: ca, text: [cat, dog, monkey], expect: {} }
    - { do: choose, name: cb, text: [cat, dog, monkey], expect: {} }
    - { do: choose, name: cc, text: [cat, dog, monkey], expect: {} }
    - { do: choose, name: d, text: [cat, dog, monkey], expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { showsOf: [{ name: p, shows: "0 0.667 0.667 0.667" }] } }
    - { do: choose, name: ca, text: [dog, monkey], expect: {} }
    - { do: choose, name: cb, text: [dog, monkey], expect: {} }
    - { do: choose, name: cc, text: [dog, monkey], expect: {} }
    - { do: choose, name: d, text: [dog, monkey], expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: {} }
    - { do: submit, name: d, expect: { showsOf: [{ name: p, shows: "0 0.333 0.333 0.333" }] } }
    - { do: choose, name: d, text: [monkey], expect: {} }
    - { do: submit, name: d, expect: { showsOf: [{ name: p, shows: "0 0.333 0.333 0" }] } }
```

```yaml case
name: with selectMultiple, none chosen gives 0, even where no choice is right
doenetML: |
    <answer name="a"><choiceInput name="ca" selectMultiple><choice credit="1">cat</choice><choice>dog</choice></choiceInput></answer>
    <answer name="b"><choiceInput name="cb" selectMultiple><choice>cat</choice><choice>dog</choice></choiceInput></answer>
    <answer name="c"><choiceInput name="cc" selectMultiple matchPartial><choice>cat</choice><choice>dog</choice></choiceInput></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect: { shows: "[answer] [answer] [answer] 0 0 0" }
steps:
    - { do: submit, name: a, expect: {} }
    - { do: submit, name: b, expect: {} }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "0 0 0" }] } }
    - { do: choose, name: ca, text: [cat], expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1 0 0" }] } }
    - { do: choose, name: ca, text: [], expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0 0 0" }] } }
expectedFailures:
    js:
        ref: "#3774"
        reason: "with no right choice, nothing chosen gives 1"
        fails:
            - "after step 3 (submit): p shows"
            - "after step 5 (submit): p shows"
            - "after step 7 (submit): p shows"
```

```yaml case
name: a choice's credit that follows an input is read at the submission
doenetML: |
    <mathInput name="catCredit" prefill="0.3"/>
    <textInput name="last" prefill="bird"/>
    <answer name="a">
      <choiceInput name="ci">
        <choice credit="$catCredit">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
        <choice>$last</choice>
      </choiceInput>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[0.3] [bird] [answer] 0" }
steps:
    - { do: choose, name: ci, text: cat, expect: {} }
    - { do: submit, name: a, expect: { shows: "[0.3] [bird] [answer] 0.3" } }
    - { do: typeMath, name: catCredit, value: "0.4", expect: { shows: "[0.4] [bird] [answer] 0.3" } }
    - { do: submit, name: a, expect: { shows: "[0.4] [bird] [answer] 0.4" } }
    - { do: choose, name: ci, text: bird, expect: {} }
    - { do: submit, name: a, expect: { shows: "[0.4] [bird] [answer] 0" } }
    - { do: typeText, name: last, value: mouse, expect: {} }
    - { do: choose, name: ci, text: mouse, expect: {} }
    - { do: submit, name: a, expect: { shows: "[0.4] [mouse] [answer] 0" } }
    - { do: typeMath, name: catCredit, value: "0.2", expect: {} }
    - { do: choose, name: ci, text: cat, expect: {} }
    - { do: submit, name: a, expect: { shows: "[0.2] [mouse] [answer] 0.2" } }
expectedFailures:
    cells:
        ref: "#3009"
        reason: "the credit follows the choice's credit before a submission"
        fails:
            - "after step 3 (typeMath): shows"
```

```yaml case
name: choices a repeat makes give the credit each one reads
variants: [1, 2]
doenetML: |
    <mathInput name="num" prefill="3"/>
    <answer name="a">
      <choiceInput name="ci" shuffleOrder>
        <repeatForSequence from="0" to="$num-1" valueName="m">
          <choice credit="$m/($num-1)">Get <number displayDigits="3">$m/($num-1)</number></choice>
        </repeatForSequence>
      </choiceInput>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[3] [answer] 0" }
steps:
    - { do: choose, name: ci, text: Get 1, expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 1" } }
    - { do: choose, name: ci, text: Get 0.5, expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 0.5" } }
    - { do: typeMath, name: num, value: "4", expect: {} }
    - { do: choose, name: ci, text: Get 0.667, expect: {} }
    - { do: submit, name: a, expect: { shows: "[4] [answer] 0.667" } }
    - { do: choose, name: ci, text: Get 0, expect: {} }
    - { do: submit, name: a, expect: { shows: "[4] [answer] 0" } }
    - { do: typeMath, name: num, value: "3", expect: {} }
    - { do: choose, name: ci, text: Get 0.5, expect: {} }
    - { do: submit, name: a, expect: { shows: "[3] [answer] 0.5" } }
    - { do: typeMath, name: num, value: "6", expect: {} }
    - { do: choose, name: ci, text: Get 0.2, expect: {} }
    - { do: submit, name: a, expect: { shows: "[6] [answer] 0.2" } }
    - { do: choose, name: ci, text: Get 0.8, expect: {} }
    - { do: submit, name: a, expect: { shows: "[6] [answer] 0.8" } }
    - { do: choose, name: ci, text: Get 1, expect: {} }
    - { do: submit, name: a, expect: { shows: "[6] [answer] 1" } }
expectedFailures:
    cells:
        ref: "#3694"
        reason: "a repeat among the choices is cells-unsupported"
        fails:
            - "after the load (variant 1): shows"
            - 'unexpected error cells-unsupported at "<answer name=\"a\">'
            - 'after step 1 (choose) (variant 1): Error: "ci"'
            - "after the load (variant 2): shows"
            - 'after step 1 (choose) (variant 2): Error: "ci"'
```

```yaml case
name: an award of the answer compares the choice input's value, and the choices' credits give nothing, a warning
doenetML: |
    <answer name="a">
      <choiceInput name="ci">
        <choice name="ca">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
      </choiceInput>
      <award><when>$ci = $ca.text</when></award>
    </answer>
    <p>$a.creditAchieved</p>
expect: { shows: "[answer] 0", diagnostics: [{ level: warning, marks: credit="1" }] }
steps:
    - { do: choose, name: ci, text: dog, expect: { diagnostics: [{ level: warning, marks: credit="1" }] } }
    - { do: submit, name: a, expect: { shows: "[answer] 0", diagnostics: [{ level: warning, marks: credit="1" }] } }
    - { do: choose, name: ci, text: cat, expect: { diagnostics: [{ level: warning, marks: credit="1" }] } }
    - { do: submit, name: a, expect: { shows: "[answer] 1", diagnostics: [{ level: warning, marks: credit="1" }] } }
expectedFailures:
    js:
        ref: "#3771"
        reason: "no warning at the choice's credit"
        fails:
            - 'no warning at "credit=\"1\"'
    cells:
        ref: "#3754"
        reason: "an answer holding a choice input and an award is refused"
        fails:
            - "after the load: shows"
            - 'no warning at "credit=\"1\"'
            - 'unexpected error cells-unsupported at "<answer name=\"a\">'
            - 'after step 1 (choose): Error: "ci"'
```

```yaml case
name: an award may compare a choice input written outside the answer
doenetML: |
    <problem>
      <choiceInput name="ci"><choice>1</choice><choice>2</choice><choice>3</choice><choice>4</choice></choiceInput>
      <answer name="a"><award><when>$ci.selectedValue = 4</when></award></answer>
      <p>$a.creditAchieved</p>
    </problem>
expect: {}
steps:
    - { do: choose, name: ci, text: "4", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 1 }] } }
    - { do: choose, name: ci, text: "3", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
```

### answer.choice-response: a choice answer's response is the text of the choice chosen

**Statement.** A choice answer has one response, its choice input (ANSWERS-1.2): the text of the
choice chosen, a blank with none chosen (#3722); with `selectMultiple`, the list of the texts
chosen, which shows nothing with none chosen (VALUES-1.2).
`$a.currentResponse` follows the choice, and a submission records it as `$a.submittedResponse`,
kept until the next submission and through a reload.

```yaml case
name: the response is the choice chosen, recorded at each submission, through a reload
doenetML: |
    <answer name="a">
      <choice credit="0.5">cat</choice>
      <choice credit="1">dog</choice>
      <choice>monkey</choice>
    </answer>
    <p>$a.currentResponse|$a.submittedResponse|$a.creditAchieved</p>
expect: { shows: "[answer] ＿|＿|0" }
steps:
    - { do: submit, name: a, expect: { shows: "[answer] ＿|＿|0" } }
    - { do: choose, name: a, text: dog, expect: { shows: "[answer] dog|＿|0" } }
    - { do: submit, name: a, expect: { shows: "[answer] dog|dog|1" } }
    - { do: choose, name: a, text: monkey, expect: { shows: "[answer] monkey|dog|1" } }
    - { do: submit, name: a, expect: { shows: "[answer] monkey|monkey|0" } }
    - { do: reload, expect: { shows: "[answer] monkey|monkey|0" } }
    - { do: choose, name: a, text: cat, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] cat|cat|0.5" } }
expectedFailures:
    cells:
        ref: "#3762"
        reason: "the response is the place of the choice, 0 before a submission"
        fails:
            - "after the load: shows"
            - "after step 2 (choose): shows"
            - "after step 3 (submit): shows"
            - "after step 4 (choose): shows"
            - "after step 5 (submit): shows"
            - "after step 6 (reload): shows"
            - "after step 8 (submit): shows"
```

```yaml case
name: with selectMultiple the response is the list of choices chosen
doenetML: |
    <answer name="a">
      <choiceInput name="ci" selectMultiple>
        <choice credit="1">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
      </choiceInput>
    </answer>
    <p>$a.currentResponse|$a.submittedResponse|$a.submittedResponses.ci|$a.creditAchieved</p>
expect: { shows: "[answer] |＿|＿|0" }
steps:
    - { do: choose, name: ci, text: [cat, monkey], expect: { shows: "[answer] cat, monkey|＿|＿|0" } }
    - { do: submit, name: a, expect: { shows: "[answer] cat, monkey|cat, monkey|cat, monkey|0" } }
    - { do: choose, name: ci, text: [cat, dog], expect: { shows: "[answer] cat, dog|cat, monkey|cat, monkey|0" } }
    - { do: submit, name: a, expect: { shows: "[answer] cat, dog|cat, dog|cat, dog|1" } }
expectedFailures:
    js:
        ref: "#3747"
        reason: "the list response shows nothing before the first submission"
        fails:
            - "after the load: shows"
            - "after step 1 (choose): shows"
    cells:
        ref: "#3762"
        reason: "the response is the place of the first choice chosen (#3691)"
        fails:
            - "after the load: shows"
            - "after step 1 (choose): shows"
            - "after step 2 (submit): shows"
            - "after step 3 (choose): shows"
            - "after step 4 (submit): shows"
```

### answer.credit-by-attempt: `creditByAttempt` lowers the credit after incorrect submissions

**Statement.** `creditByAttempt` is a list of factors, one per attempt (`"1 0.8 0.7"`). The credit a
submission gives is multiplied by the factor of the attempt it is, counting only incorrect
submissions before it: the first factor until an incorrect submission, the second after one, and so
on, the last one for every attempt after the list. A submission is incorrect when its response earns
less than full credit before the factor, partial credit included; one that earns full credit
doesn't count, even where the factor lowered what it gave, so a correct response submitted again
keeps its credit. With `disableAfterCorrect`, the answer is disabled
after a correct submission, whatever factor its credit took (answer.disable-after-correct).

```yaml case
name: each incorrect submission lowers the credit of the next, and a correct one again keeps it
doenetML: <answer name="ans" creditByAttempt="1 0.8 0.7">x</answer><p>$ans.creditAchieved $ans.numSubmissions</p>
expect: { shows: "[answer] 0 0" }
steps:
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1 1" } }
    - { do: typeMath, name: ans, value: y, expect: {} }
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1 2" } }
    - { do: typeMath, name: ans, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0 3" } }
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.8 4" } }
    - { do: typeMath, name: ans, value: z, expect: {} }
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.8 5" } }
    - { do: typeMath, name: ans, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0 6" } }
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.7 7" } }
    - { do: typeMath, name: ans, value: z, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0 8" } }
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.7 9" } }
    - { do: reload, expect: { shows: "[answer] 0.7 9" } }
    - { do: typeMath, name: ans, value: y, expect: {} }
    - { do: submit, name: ans, expect: {} }
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.7 11" } }
expectedFailures:
    cells:
        ref: "#3760"
        reason: "creditByAttempt is cells-unsupported-attribute: the credit is never lowered"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"ans\" creditByAttempt=\"1 0.8 0.7\">'
            - "after step 2 (submit): shows"
            - "after step 5 (submit): shows"
            - "after step 7 (submit): shows"
            - "after step 9 (submit): shows"
            - "after step 12 (submit): shows"
            - "after step 14 (submit): shows"
            - "after step 16 (submit): shows"
            - "after step 18 (submit): shows"
            - "after step 20 (submit): shows"
            - "after step 21 (reload): shows"
            - "after step 25 (submit): shows"
```

```yaml case
name: a partial credit is lowered by the factor too, and counts as an incorrect submission
doenetML: <answer name="a" creditByAttempt="1 0.5"><mathInput name="mi"/><award>x</award><award credit="0.5">y</award></answer><p>$a.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0.5" } }
    - { do: typeMath, name: mi, value: z, expect: {} }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0.25" } }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 0.5" } }
expectedFailures:
    cells:
        ref: "#3760"
        reason: "creditByAttempt is cells-unsupported-attribute: the credit is never lowered"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"a\" creditByAttempt=\"1 0.5\">'
            - "after step 2 (submit): shows"
            - "after step 5 (submit): shows"
            - "after step 7 (submit): shows"
```

```yaml case
name: with disableAfterCorrect, a correct submission at a lowered credit disables the answer
doenetML: <answer name="ans" disableAfterCorrect creditByAttempt="1 0.8 0.7">x</answer><p>$ans.creditAchieved $ans.disabled</p>
expect: { shows: "[answer] 0 false" }
steps:
    - { do: typeMath, name: ans, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0 false" } }
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.8 true" } }
expectedFailures:
    cells:
        ref: "#3760"
        reason: "creditByAttempt is cells-unsupported-attribute, and so is disableAfterCorrect (#2991)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"ans\" disableAfterCorrect creditByAttempt=\"1 0.8 0.7\">'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```

### answer.disable-wrong-choices: `disableWrongChoices` disables each choice submitted for less than full credit

**Statement.** With `disableWrongChoices`, a choice submitted for less than full credit is disabled
(`$c.disabled`) from that submission on, and can't be chosen again (choiceInput.choice-disabled);
a choice whose credit isn't a number counts as 0. A choice submitted for full credit, and a
submission with none chosen, disable nothing.

```yaml case
name: a choice submitted for less than full credit is disabled
doenetML: |
    <answer name="ans" disableWrongChoices>
      <choice name="cA">A</choice>
      <choice name="cB" credit="1">B</choice>
      <choice name="cC" credit="0.5">C</choice>
    </answer>
    <p>$ans.creditAchieved: $cA.disabled $cB.disabled $cC.disabled</p>
expect: { shows: "[answer] 0: false false false" }
steps:
    - { do: submit, name: ans, expect: { shows: "[answer] 0: false false false" } }
    - { do: choose, name: ans, text: B, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1: false false false" } }
    - { do: choose, name: ans, text: A, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0: true false false" } }
    - { do: choose, name: ans, text: B, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1: true false false" } }
    - { do: choose, name: ans, text: C, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.5: true false true" } }
    - { do: reload, expect: { shows: "[answer] 0.5: true false true" } }
    - { do: choose, name: ans, text: A, expect: { shows: "[answer] 0.5: true false true" } }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.5: true false true" } }
expectedFailures:
    js:
        ref: "#3724"
        reason: "choosing the disabled choice chooses it"
        fails:
            - "after step 12 (submit): shows"
    cells:
        ref: "#3760"
        reason: "disableWrongChoices is cells-unsupported-attribute; a choice has no disabled property (#3693)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"ans\" disableWrongChoices>'
            - 'unexpected error cells-unknown-prop at "$cA.disabled"'
            - 'unexpected error cells-unknown-prop at "$cB.disabled"'
            - 'unexpected error cells-unknown-prop at "$cC.disabled"'
            - "after step 1 (submit): shows"
            - "after step 3 (submit): shows"
            - "after step 5 (submit): shows"
            - "after step 7 (submit): shows"
            - "after step 9 (submit): shows"
            - "after step 10 (reload): shows"
            - "after step 11 (choose): shows"
            - "after step 12 (submit): shows"
```

```yaml case
name: a choice whose credit isn't a number is a wrong choice
doenetML: |
    <answer name="ans" disableWrongChoices>
      <choice name="cA" credit="abc">A</choice>
      <choice name="cB" credit="1">B</choice>
    </answer>
    <p>$ans.creditAchieved: $cA.disabled $cB.disabled</p>
expect:
    shows: "[answer] 0: false false"
    diagnostics:
        - { level: warning, marks: credit="abc" }
steps:
    - { do: choose, name: ans, text: A, expect: { diagnostics: [{ level: warning, marks: credit="abc" }] } }
    - do: submit
      name: ans
      expect:
          shows: "[answer] 0: true false"
          diagnostics:
              - { level: warning, marks: credit="abc" }
expectedFailures:
    js:
        ref: "#3733"
        reason: "no warning at a credit that isn't a number"
        fails:
            - 'no warning at "credit=\"abc\"'
    cells:
        ref: "#3760"
        reason: "the answer with credit=\"abc\" is refused (#3734); disableWrongChoices is cells-unsupported-attribute"
        fails:
            - "after the load: shows"
            - 'no warning at "credit=\"abc\"'
            - 'unexpected error cells-bad-attribute-value at "<answer name=\"ans\" disableWrongChoices>'
            - 'unexpected error cells-unknown-prop at "$cA.disabled"'
            - 'unexpected error cells-unknown-prop at "$cB.disabled"'
            - 'after step 1 (choose): Error: "ans"'
```

### answer.color-inputs-separately: `colorInputsSeparately` colors each input by the awards that read it

**Statement.** With `colorInputsSeparately`, each input of the answer is colored by the credit of the
awards that read it, not by the answer's credit: the credit of the award used that reads it, over the
largest credit an award reading it could give (an award's credit taken at most 1, a `matchPartial`
award's fraction satisfied). An input no award reads is colored by the answer's credit. Without it,
every input is colored by the answer's credit. An input shows full credit as correct, none as
incorrect, and any other as partial, where and while the answer colors its inputs
(answer.color-correctness); one written elsewhere with `forAnswer` naming the answer is colored as
one written in it. It changes no credit, nor what the answer's check-work button shows.

```yaml case
name: colorInputsSeparately changes no credit
doenetML: |
    <mathInput name="mi1" forAnswer="$ans"/>
    <mathInput name="mi2" forAnswer="$ans"/>
    <choiceInput name="ci" forAnswer="$ans"><choice>A</choice><choice>B</choice></choiceInput>
    <answer name="ans" numAwardsCredited="3" colorInputsSeparately>
      <award credit="0.4"><when>$mi1 = x</when></award>
      <award credit="0.2"><when>$mi1 = x^2</when></award>
      <award credit="0.3"><when>$mi2 = y</when></award>
      <award credit="0.3"><when>$ci = B</when></award>
    </answer>
    <p>$ans.creditAchieved</p>
expect: { shows: "[] [] [] [answer] 0" }
steps:
    - { do: typeMath, name: mi1, value: x^2, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: choose, name: ci, text: B, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[x^2] [y] [B] [answer] 0.8" } }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[x] [y] [B] [answer] 1" } }
expectedFailures:
    cells:
        ref: "#2995"
        reason: "forAnswer on a choice input is cells-unsupported-attribute"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<choiceInput name=\"ci\" forAnswer=\"$ans\">'
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
```

```yaml case
name: each input is colored by the credit of the awards that read it
doenetML: |
    <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
      <mathInput name="mi1"/>
      <mathInput name="mi2"/>
      <award credit="0.5"><when>$mi1 = x</when></award>
      <award credit="0.5"><when>$mi2 = y</when></award>
      <award credit="0"><when>$mi1 = z</when></award>
    </answer>
expect:
    renders:
        ans: { checkWork: { state: unsubmitted } }
        mi1: { correctness: none }
        mi2: { correctness: none }
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: correct } }
              mi1: { correctness: correct }
              mi2: { correctness: correct }
    - { do: typeMath, name: mi2, value: w, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: correct }
              mi2: { correctness: incorrect }
    - { do: typeMath, name: mi1, value: a, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: incorrect } }
              mi1: { correctness: incorrect }
              mi2: { correctness: incorrect }
    - { do: typeMath, name: mi1, value: z, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: incorrect }
              mi2: { correctness: correct }
```

```yaml case
name: an award's credit above 1 colors as full credit, and a matchPartial award by the fraction satisfied
doenetML: |
    <answer name="a" colorInputsSeparately>
      <mathInput name="mi"/>
      <award credit="2" referencesAreResponses="$mi"><when>$mi = x</when></award>
      <award credit="0.5" referencesAreResponses="$mi"><when>$mi = y</when></award>
    </answer>
    <answer name="b" colorInputsSeparately>
      <mathInput name="mj1"/>
      <mathInput name="mj2"/>
      <award credit="2" matchPartial><when>$mj1 = x and $mj2 = y</when></award>
    </answer>
expect: {}
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - do: submit
      name: a
      expect: { renders: { a: { checkWork: { state: correct } }, mi: { correctness: correct } } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - do: submit
      name: a
      expect: { renders: { a: { checkWork: { state: partial, percent: 50 } }, mi: { correctness: partial } } }
    - { do: typeMath, name: mi, value: z, expect: {} }
    - do: submit
      name: a
      expect: { renders: { a: { checkWork: { state: incorrect } }, mi: { correctness: incorrect } } }
    - { do: typeMath, name: mj1, value: x, expect: {} }
    - { do: typeMath, name: mj2, value: z, expect: {} }
    - do: submit
      name: b
      expect:
          renders:
              b: { checkWork: { state: partial, percent: 50 } }
              mj1: { correctness: partial }
              mj2: { correctness: partial }
```

```yaml case
name: an award whose credit isn't a number doesn't keep a later award from coloring its input
doenetML: |
    <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
      <mathInput name="mi1"/>
      <mathInput name="mi2"/>
      <award credit="abc"><when>$mi1 = x</when></award>
      <award credit="0.5"><when>$mi1 = y</when></award>
      <award credit="0.5"><when>$mi2 = z</when></award>
    </answer>
expect:
    diagnostics:
        - { level: warning, marks: credit="abc" }
steps:
    - { do: typeMath, name: mi1, value: y, expect: { diagnostics: [{ level: warning, marks: credit="abc" }] } }
    - { do: typeMath, name: mi2, value: w, expect: { diagnostics: [{ level: warning, marks: credit="abc" }] } }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: correct }
              mi2: { correctness: incorrect }
          diagnostics:
              - { level: warning, marks: credit="abc" }
expectedFailures:
    js:
        ref: "#3733"
        reason: "no warning at a credit that isn't a number"
        fails:
            - 'after the load: no warning at "credit=\"abc\"'
            - 'after step 1 (typeMath): no warning at "credit=\"abc\"'
            - 'after step 2 (typeMath): no warning at "credit=\"abc\"'
            - 'after step 3 (submit): no warning at "credit=\"abc\"'
    cells:
        ref: "#3734"
        reason: "the answer with credit=\"abc\" is refused, so there is no input to type in"
        fails:
            - 'after the load: no warning at "credit=\"abc\"'
            - 'after the load: unexpected error cells-bad-attribute-value at "<answer name=\"ans\"'
            - 'after step 1 (typeMath): Error: "mi1" does not resolve'
```

```yaml case
name: an input no award reads is colored by the answer's credit
doenetML: |
    <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
      <mathInput name="mi1"/>
      <mathInput name="mi2"/>
      <mathInput name="mi3"/>
      <award credit="0.5"><when>$mi1 = x</when></award>
      <award credit="0.5"><when>$mi2 = y</when></award>
    </answer>
expect: {}
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: typeMath, name: mi3, value: q, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: correct } }
              mi1: { correctness: correct }
              mi2: { correctness: correct }
              mi3: { correctness: correct }
    - { do: typeMath, name: mi2, value: w, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: correct }
              mi2: { correctness: incorrect }
              mi3: { correctness: partial }
```

```yaml case
name: an input two awards read is colored by the one used over the largest
doenetML: |
    <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
      <mathInput name="mi1"/>
      <mathInput name="mi2"/>
      <award credit="0.4"><when>$mi1 = x</when></award>
      <award credit="0.2"><when>$mi1 = x^2</when></award>
      <award credit="0.6"><when>$mi2 = y</when></award>
    </answer>
expect: {}
steps:
    - { do: typeMath, name: mi1, value: x^2, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: partial, percent: 80 } }
              mi1: { correctness: partial }
              mi2: { correctness: correct }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: w, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: partial, percent: 40 } }
              mi1: { correctness: correct }
              mi2: { correctness: incorrect }
```

```yaml case
name: an input an award reads inside a math in its when is one it reads
doenetML: |
    <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
      <mathInput name="mi1"/>
      <mathInput name="mi2"/>
      <award credit="0.5"><when><math>$mi1</math>=x</when></award>
      <award credit="0.5"><when><math>$mi2</math>=y</when></award>
    </answer>
expect: {}
steps:
    - { do: typeMath, name: mi1, value: z, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: incorrect }
              mi2: { correctness: correct }
```

```yaml case
name: a choice input is colored by the award that reads it
doenetML: |
    <choiceInput name="ci" forAnswer="$ans"><choice>A</choice><choice>B</choice></choiceInput>
    <mathInput name="mi" forAnswer="$ans"/>
    <answer name="ans" numAwardsCredited="2" colorInputsSeparately>
      <award credit="0.5"><when>$ci = B</when></award>
      <award credit="0.5"><when>$mi = x</when></award>
    </answer>
expect: {}
steps:
    - { do: choose, name: ci, text: B, expect: {} }
    - { do: typeMath, name: mi, value: z, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: partial, percent: 50 } }
              ci: { correctness: correct }
              mi: { correctness: incorrect }
expectedFailures:
    cells:
        ref: "#2995, #3879"
        reason: "forAnswer on a choice input is cells-unsupported-attribute, and an input outside its answer is never colored"
        fails:
            - 'unexpected error cells-unsupported-attribute at "<choiceInput name=\"ci\" forAnswer=\"$ans\">'
            - "after step 3 (submit): renders ci: correctness"
            - "after step 3 (submit): renders mi: correctness"
```

```yaml case
name: without colorInputsSeparately every input is colored by the answer's credit
doenetML: |
    <answer name="ans" numAwardsCredited="2">
      <mathInput name="mi1"/>
      <mathInput name="mi2"/>
      <award credit="0.5"><when>$mi1 = x</when></award>
      <award credit="0.5"><when>$mi2 = y</when></award>
    </answer>
expect: {}
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: z, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: partial }
              mi2: { correctness: partial }
```

### answer.resubmit: a check-work button submits what is entered, even when it is the last submission

**Statement.** While `justSubmitted` is true, nothing has changed since the submission and there is
no check-work button to press (answer.just-submitted). Once the reader changes a response,
`justSubmitted` is false, and changing it back to what was submitted doesn't make it true again.
The check-work button then submits what is entered, even when it equals the last submission: it is
a submission like any other, recorded, counted in `$a.numSubmissions` and as an attempt
(answer.max-attempts). A container's check-work button (answer.check-work) submits each answer in
it whose `justSubmitted` is false, one whose response equals its last submission included, and
leaves an answer whose `justSubmitted` is still true as it is.

```yaml case
name: a response changed and changed back is submitted again, and counts as an attempt
doenetML: <answer name="a" maxNumAttempts="3">x</answer><p>$a.numSubmissions $a.numAttemptsLeft $a.justSubmitted $a.creditAchieved</p>
expect: { shows: "[answer] 0 3 false 0" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1 2 true 1" } }
    - { do: typeMath, name: a, value: y, expect: { shows: "[answer] 1 2 false 1" } }
    - { do: typeMath, name: a, value: x, expect: { shows: "[answer] 1 2 false 1" } }
    - { do: submit, name: a, expect: { shows: "[answer] 2 1 true 1" } }
```

```yaml case
name: a container's button submits an answer changed and changed back, and not one left as submitted
doenetML: |
    <section name="s" sectionWideCheckWork>
        <answer name="a">x</answer> <answer name="b">y</answer>
    </section>
    <p>$a.numSubmissions $b.numSubmissions $a.justSubmitted $b.justSubmitted</p>
expect: { shows: "[answer] [answer] 0 0 false false" }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: typeMath, name: b, value: y, expect: {} }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 1 1 true true" } }
    - { do: typeMath, name: a, value: z, expect: {} }
    - { do: typeMath, name: a, value: x, expect: { shows: "[answer] [answer] 1 1 false true" } }
    - { do: submit, name: s, expect: { shows: "[answer] [answer] 2 1 true true" } }
```

### answer.credit-display: `$a.creditAchieved` is shown to `displayDigitsForCreditAchieved` digits

**Statement.** `$a.creditAchieved` is the credit at full precision, shown to 3 significant digits,
or to `displayDigitsForCreditAchieved`. `$a.displayDigitsForCreditAchieved` and
`$a.numAwardsCredited` are the attributes' values (PROPERTIES-2.1).

```yaml case
name: the credit is shown to 3 digits, or to displayDigitsForCreditAchieved
doenetML: |
    <answer name="d"><mathInput name="mi1"/><award>x</award><award credit="1/3">y</award></answer>
    <answer name="l" displayDigitsForCreditAchieved="8" numAwardsCredited="2"><mathInput name="mi2"/><award>x</award><award credit="1/3">y</award></answer>
    <p name="p">$d.creditAchieved $l.creditAchieved $l.displayDigitsForCreditAchieved $d.displayDigitsForCreditAchieved $d.numAwardsCredited $l.numAwardsCredited</p>
expect: { shows: "[answer] [answer] 0 0 8 3 1 2" }
steps:
    - { do: typeMath, name: mi1, value: y, expect: {} }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: submit, name: d, expect: {} }
    - do: submit
      name: l
      expect:
          shows: "[answer] [answer] 0.333 0.33333333 8 3 1 2"
          references:
              - { ref: $d.creditAchieved, value: 0.3333333333333333 }
expectedFailures:
    cells:
        ref: "#3760"
        reason: "displayDigitsForCreditAchieved is cells-unsupported-attribute, and neither it nor numAwardsCredited is a property"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<answer name=\"l\" displayDigitsForCreditAchieved=\"8\" numAwardsCredited=\"2\">'
            - 'unexpected error cells-unknown-prop at "$l.displayDigitsForCreditAchieved"'
            - 'unexpected error cells-unknown-prop at "$d.displayDigitsForCreditAchieved"'
            - 'unexpected error cells-unknown-prop at "$d.numAwardsCredited"'
            - 'unexpected error cells-unknown-prop at "$l.numAwardsCredited"'
            - "after step 4 (submit): shows"
```

## E. Attempts, correctness display, check work and the label

The statements of part E (#3664): how many submissions an answer takes, and what a host's flags
change of that; how an answer shows its correctness, and how a container's settings pass to it; a
container's check work, which submits every answer in it; and the answer's label and check-work
button. A host's flag is written as the case's `flags`, and a `submit` step that names a container
clicks the container's check-work button (the principles' README, "Cases" and "Steps").

What a check-work button and an input show of a submission's correctness, and the color of a
container's title, are read with `renders` (the principles' README, "Cases"). The `"submitted"`
event a host receives is not a property, and no case reads it yet (`the "submitted" event`).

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
name: when the last attempt has full credit, it stays, and the input takes no more typing
doenetML: |
    <answer name="a" maxNumAttempts="2"><mathInput name="mi"/><award><when>$mi = x</when></award></answer>
    <p>$mi $a.creditAchieved $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] ＿ 0 0 false" }
steps:
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] y 0 1 false" } }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] x 1 2 true" } }
    - { do: typeMath, name: mi, value: y, expect: { shows: "[answer] x 1 2 true" } }
    - { do: submit, name: a, expect: { shows: "[answer] x 1 2 true" } }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "disabled isn't enforced on the input: typing goes through"
        fails:
            - "after step 5 (typeMath): shows"
            - "after step 6 (submit): shows"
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
```

```yaml case
name: the smaller of the author's limit and the flag applies
flags: { maxNumAttempts: 2 }
doenetML: |
    <answer name="a" maxNumAttempts="1">x</answer>
    <answer name="b" maxNumAttempts="3">x</answer>
    <p>You have $b.maxNumAttempts attempts; $b.numAttemptsLeft left. $a.maxNumAttempts $a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] [answer] You have 2 attempts; 2 left. 1 1 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] You have 2 attempts; 2 left. 1 0 1 true" }
    - { do: typeMath, name: a, value: x, expect: {} }
    - do: submit
      name: a
      expect: { shows: "[answer] [answer] You have 2 attempts; 2 left. 1 0 1 true" }
```

```yaml case
name: a flag larger than the author's limit doesn't raise it
flags: { maxNumAttempts: 5 }
doenetML: <answer name="a" maxNumAttempts="3">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] 3 3 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: typeMath, name: a, value: z, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: typeMath, name: a, value: w, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 3 0 3 true" } }
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 3 0 3 true" } }
```

```yaml case
name: a null flag sets no cap
flags: { maxNumAttempts: null }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] ∞ ∞ 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: typeMath, name: a, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] ∞ ∞ 2 false" } }
```

```yaml case
name: an infinite flag sets no cap
flags: { maxNumAttempts: .inf }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] ∞ ∞ 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: typeMath, name: a, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] ∞ ∞ 2 false" } }
```

```yaml case
name: an empty flag sets no cap
flags: { maxNumAttempts: "" }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] ∞ ∞ 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: typeMath, name: a, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] ∞ ∞ 2 false" } }
```

```yaml case
name: a flag that is a word sets no cap
flags: { maxNumAttempts: abc }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] ∞ ∞ 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: typeMath, name: a, value: z, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] ∞ ∞ 2 false" } }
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
```

```yaml case
name: a fraction rounds down
flags: { maxNumAttempts: 1.7 }
doenetML: <answer name="a">x</answer><p>$a.maxNumAttempts $a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect: { shows: "[answer] 1 1 0 false" }
steps:
    - { do: typeMath, name: a, value: y, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1 0 1 true" } }
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] 1 0 1 true" } }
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
```

```yaml case
name: a maxNumAttempts that can't be read is as if not written, and the flag caps the answer
flags: { maxNumAttempts: 2 }
doenetML: <answer name="a" maxNumAttempts="x">x</answer><p name="p">$a.maxNumAttempts $a.numAttemptsLeft $a.numSubmissions $a.disabled</p>
expect:
    shows: "[answer] ⟦⟧ 2 2 0 false"
    diagnostics:
        - { level: error, marks: maxNumAttempts="x" }
steps:
    - { do: typeMath, name: a, value: y, expect: { diagnostics: [{ level: error, marks: maxNumAttempts="x" }] } }
    - { do: submit, name: a, expect: { diagnostics: [{ level: error, marks: maxNumAttempts="x" }] } }
    - { do: typeMath, name: a, value: z, expect: { diagnostics: [{ level: error, marks: maxNumAttempts="x" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "2 0 2 true" }], diagnostics: [{ level: error, marks: maxNumAttempts="x" }] } }
    - { do: typeMath, name: a, value: x, expect: { diagnostics: [{ level: error, marks: maxNumAttempts="x" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "2 0 2 true" }], diagnostics: [{ level: error, marks: maxNumAttempts="x" }] } }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an unreadable maxNumAttempts is no error, and draws no error box"
        fails:
            - "after the load: shows"
            - 'no error at "maxNumAttempts=\"x\""'
    cells:
        ref: "#3075"
        reason: "the unreadable value boxes the whole answer"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "maxNumAttempts=\"x\""'
            - 'unexpected error cells-bad-attribute-value at "<answer name=\"a\" maxNumAttempts=\"x\">x</answer>"'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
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
        ref: "#3678, #3786"
        reason: "a write to the maxNumAttempts of an answer with no attribute changes nothing (#3678); under the host's cap, a write to one written as a number isn't saved, so a reload loses it (#3786)"
        fails:
            - "after step 3 (click): shows"
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uvc\" target=\"$c.maxNumAttempts\" newValue=\"1\"/>"'
            - "after a save and reload: <document> (the document's child 1)'s child 3 is"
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
response. A container that tracks progress (one with `aggregateScores`, or a step of a `<cascade>`)
and is drawn boxed or collapsible shows it in its title's color, by default gray (`var(--mainGray)`)
until everything in it is complete, then green (`var(--lightGreen)`); an author can set the colors. An `inProgressColor` written shows
once some of what is in it is complete, but not all.
A hand-graded answer counts there once its response is submitted, so the title turns green when the
other answers are correct and the hand-graded one is submitted, though its credit stays 0. With
`completedColorRequiresCredit`, the title waits for the credit instead; it passes down from a
section to the sections in it, unless one writes its own.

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
name: a hand-graded answer earns nothing for the response its content, or its award's, names
doenetML: |
    <answer handGraded name="a"><text>hello</text></answer>
    <answer handGraded name="b"><award><text>hello</text></award></answer>
    <answer handGraded name="c"><mathInput name="mi"/><award><math>x</math></award></answer>
    <p>$a.creditAchieved $a.numSubmissions | $b.creditAchieved $b.numSubmissions | $c.creditAchieved $c.numSubmissions</p>
expect: { shows: "[answer] [answer] [answer] 0 0 | 0 0 | 0 0" }
steps:
    - { do: typeText, name: a, value: hello, expect: {} }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] [answer] 0 1 | 0 0 | 0 0" } }
    - { do: typeText, name: b, value: hello, expect: {} }
    - { do: submit, name: b, expect: { shows: "[answer] [answer] [answer] 0 1 | 0 1 | 0 0" } }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] [answer] 0 1 | 0 1 | 0 1" } }
expectedFailures:
    cells:
        ref: "#3665"
        reason: "a <text> award reads the answer as math: cells-unsupported"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer handGraded name=\"b\"><award><text>hello</text><'
            - "after step 2 (submit): shows"
            - "after step 3 (typeText): Error: the cells bridge has no renderer action"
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
    <p>$a.creditAchieved $a.numSubmissions | $b.creditAchieved $b.numSubmissions $b.submittedResponses.mi1 $b.submittedResponses.mi2</p>
expect: { shows: "[] [] [answer] [answer] 0 0 | 0 0 ＿ ＿" }
steps:
    - { do: typeMath, name: mj, value: x, expect: {} }
    - { do: typeText, name: tj, value: hello, expect: {} }
    - { do: submit, name: a, expect: { shows: "[] [] [answer] [answer] 0 1 | 0 0 ＿ ＿" } }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: typeMath, name: mi2, value: a, expect: {} }
    - do: submit
      name: b
      expect: { shows: "[x] [a] [answer] [answer] 0 1 | 0 1 x a" }
expectedFailures:
    cells:
        ref: "#3667"
        reason: "a text input beside a math input, and a considerAsResponses with no award, are cells-unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer handGraded name=\"a\">'
            - 'after the load: unexpected error cells-unsupported at "<answer handGraded name=\"b\">'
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

```yaml case
name: a boxed section's title turns green once its hand-graded answer is submitted and the rest is correct
doenetML: |
    <section name="s" boxed aggregateScores><title>Part</title>
        <answer name="a">x</answer>
        <answer name="h" handGraded type="text"/>
    </section>
expect: { renders: { s: { titleColor: "var(--mainGray)" } } }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - do: submit
      name: a
      expect: { renders: { s: { titleColor: "var(--mainGray)" } } }
    - { do: typeText, name: h, value: My reasoning, expect: {} }
    - do: submit
      name: h
      expect:
          renders: { s: { titleColor: "var(--lightGreen)" } }
          references:
              - { ref: $h.creditAchieved, value: 0 }
expectedFailures:
    cells:
        ref: "#3880"
        reason: "no title color is sent"
        fails:
            - "after the load: renders s: titleColor"
            - "after step 2 (submit): renders s: titleColor"
            - "after step 4 (submit): renders s: titleColor"
```

```yaml case
name: completedColorRequiresCredit passes down from a section, and false written inside turns it off
doenetML: |
    <section completedColorRequiresCredit>
        <exercise name="e" boxed><answer name="a" handGraded type="text"/></exercise>
        <exercise name="f" boxed completedColorRequiresCredit="false"><answer name="b" handGraded type="text"/></exercise>
    </section>
expect: { renders: { e: { titleColor: "var(--mainGray)" }, f: { titleColor: "var(--mainGray)" } } }
steps:
    - { do: typeText, name: a, value: Because, expect: {} }
    - { do: submit, name: a, expect: { renders: { e: { titleColor: "var(--mainGray)" } } } }
    - { do: typeText, name: b, value: Because, expect: {} }
    - { do: submit, name: b, expect: { renders: { f: { titleColor: "var(--lightGreen)" } } } }
expectedFailures:
    cells:
        ref: "#3880"
        reason: "no title color is sent"
        fails:
            - "after the load: renders e: titleColor"
            - "after the load: renders f: titleColor"
            - "after step 2 (submit): renders e: titleColor"
            - "after step 4 (submit): renders f: titleColor"
```

```yaml case
name: inProgressColor written shows once some of the credit is earned, and the default title stays gray until everything is complete
doenetML: |
    <exercise name="e" boxed notStartedColor="beige" inProgressColor="cyan" completedColor="lightblue"><answer name="a">2</answer><answer name="b">3</answer></exercise>
    <exercise name="f" boxed><answer name="c">2</answer><answer>3</answer></exercise>
expect: { renders: { e: { titleColor: beige }, f: { titleColor: "var(--mainGray)" } } }
steps:
    - { do: typeMath, name: a, value: "2", expect: {} }
    - { do: submit, name: a, expect: { renders: { e: { titleColor: cyan } } } }
    - { do: typeMath, name: b, value: "3", expect: {} }
    - { do: submit, name: b, expect: { renders: { e: { titleColor: lightblue } } } }
    - { do: typeMath, name: b, value: "4", expect: {} }
    - { do: submit, name: b, expect: { renders: { e: { titleColor: cyan } } } }
    - { do: typeMath, name: c, value: "2", expect: {} }
    - { do: submit, name: c, expect: { renders: { f: { titleColor: "var(--mainGray)" } } } }
expectedFailures:
    cells:
        ref: "#3880"
        reason: "no title color is sent"
        fails:
            - "after the load: renders e: titleColor"
            - "after the load: renders f: titleColor"
            - "after step 2 (submit): renders e: titleColor"
            - "after step 4 (submit): renders e: titleColor"
            - "after step 6 (submit): renders e: titleColor"
            - "after step 8 (submit): renders f: titleColor"
```

```yaml case
name: a hand-graded answer submitted moves a title from its not-started color to its in-progress and completed colors, and one submitted untouched doesn't
doenetML: <exercise name="e" boxed notStartedColor="beige" inProgressColor="cyan" completedColor="lightblue"><answer name="a">2</answer><answer name="h" handGraded type="text"/></exercise>
expect: { renders: { e: { titleColor: beige } } }
steps:
    - { do: submit, name: h, expect: { renders: { e: { titleColor: beige } } } }
    - { do: typeText, name: h, value: Because, expect: {} }
    - { do: submit, name: h, expect: { renders: { e: { titleColor: cyan } } } }
    - { do: typeMath, name: a, value: "2", expect: {} }
    - { do: submit, name: a, expect: { renders: { e: { titleColor: lightblue } } } }
expectedFailures:
    cells:
        ref: "#3880"
        reason: "no title color is sent"
        fails:
            - "after the load: renders e: titleColor"
            - "after step 1 (submit): renders e: titleColor"
            - "after step 3 (submit): renders e: titleColor"
            - "after step 5 (submit): renders e: titleColor"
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
(DIAGNOSTICS-2.1). Where it holds, each input of the answer shows the credit of the last submission,
correct, incorrect or partial, from the submission until a response changes (answer.just-submitted);
where it doesn't, no input is colored, and the answer's check-work button still shows the credit.
Where correctness isn't shown, the button shows only that a response was submitted. An input
written elsewhere with `forAnswer` naming the answer (answer.for-answer) is colored as one written in
it.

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
    <p><text extend="$a.colorCorrectnessPreliminary"/> <text extend="$a.showCorrectnessPreliminary"/></p>
expect:
    shows: "[answer] false false ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: <text extend="$a.colorCorrectnessPreliminary"/> }
        - { level: error, marks: <text extend="$a.showCorrectnessPreliminary"/> }
expectedFailures:
    cells:
        ref: "#3677"
        reason: "an answer has no colorCorrectness or showCorrectness property"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<text extend=\"$a.colorCorrectnessPreliminary\"/>"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.colorCorrectness"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.showCorrectness"'
            - 'after the load: no error at "<text extend=\"$a.showCorrectnessPreliminary\"/>"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.colorCorrectnessPreliminary"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.showCorrectnessPreliminary"'
```

```yaml case
name: an answer colors its input only where its colorCorrectness holds
doenetML: |
    <answer name="a1"><mathInput name="m1"/>x</answer>
    <div colorCorrectness="false">
        <answer name="a2"><mathInput name="m2"/>x</answer><answer name="a3" colorCorrectness="true"><mathInput name="m3"/>x</answer>
        <span colorCorrectness="true"><answer name="a4"><mathInput name="m4"/>x</answer><answer name="a5" colorCorrectness="false"><mathInput name="m5"/>x</answer></span>
    </div>
expect: {}
steps:
    - { do: typeMath, name: m1, value: x, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: typeMath, name: m2, value: x, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: typeMath, name: m3, value: x, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: typeMath, name: m4, value: x, expect: {} }
    - { do: submit, name: a4, expect: {} }
    - { do: typeMath, name: m5, value: x, expect: {} }
    - do: submit
      name: a5
      expect:
          renders:
              m1: { correctness: correct }
              m2: { correctness: none }
              m3: { correctness: correct }
              m4: { correctness: correct }
              m5: { correctness: none }
              a2: { checkWork: { state: correct } }
              a5: { checkWork: { state: correct } }
expectedFailures:
    cells:
        ref: "#3677"
        reason: "an answer's colorCorrectness=\"false\" isn't sent, so its input is colored"
        fails:
            - "after step 10 (submit): renders m2: correctness"
            - "after step 10 (submit): renders m5: correctness"
```

```yaml case
name: the document's colorCorrectness decides whether its answers color their inputs
doenetML: |
    <document colorCorrectness="false">
        <answer name="a1"><mathInput name="m1"/>x</answer><answer name="a2" colorCorrectness="true"><mathInput name="m2"/>x</answer>
        <section colorCorrectness="true"><answer name="a3"><mathInput name="m3"/>x</answer><answer name="a4" colorCorrectness="false"><mathInput name="m4"/>x</answer></section>
    </document>
expect: {}
steps:
    - { do: typeMath, name: m1, value: x, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: typeMath, name: m2, value: x, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: typeMath, name: m3, value: x, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: typeMath, name: m4, value: x, expect: {} }
    - do: submit
      name: a4
      expect:
          renders:
              m1: { correctness: none }
              m2: { correctness: correct }
              m3: { correctness: correct }
              m4: { correctness: none }
expectedFailures:
    cells:
        ref: "#3677"
        reason: "an answer's colorCorrectness=\"false\" isn't sent, so its input is colored"
        fails:
            - "after step 8 (submit): renders m1: correctness"
            - "after step 8 (submit): renders m4: correctness"
```

```yaml case
name: where correctness isn't shown, no input is colored and the button says it was submitted
doenetML: |
    <answer name="a1" showCorrectness="false"><mathInput name="m1"/>x</answer>
    <answer name="a2" showCorrectness="false" colorCorrectness="true"><mathInput name="m2"/>x</answer>
    <section showCorrectness="false"><answer name="a3"><mathInput name="m3"/>x</answer><answer name="a4" colorCorrectness="true"><mathInput name="m4"/>x</answer></section>
expect: {}
steps:
    - { do: typeMath, name: m1, value: x, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: typeMath, name: m2, value: x, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: typeMath, name: m3, value: x, expect: {} }
    - { do: submit, name: a3, expect: {} }
    - { do: typeMath, name: m4, value: x, expect: {} }
    - do: submit
      name: a4
      expect:
          renders:
              m1: { correctness: none }
              m2: { correctness: none }
              m3: { correctness: none }
              m4: { correctness: none }
              a1: { checkWork: { state: submitted } }
              a4: { checkWork: { state: submitted } }
expectedFailures:
    cells:
        ref: "#3677"
        reason: "an answer's showCorrectness=\"false\" isn't sent, so its button says Correct and its input is colored"
        fails:
            - "after step 8 (submit): renders m1: correctness"
            - "after step 8 (submit): renders m2: correctness"
            - "after step 8 (submit): renders m3: correctness"
            - "after step 8 (submit): renders m4: correctness"
            - "after step 8 (submit): renders a1: checkWork.state"
            - "after step 8 (submit): renders a4: checkWork.state"
```

```yaml case
name: an input written elsewhere with forAnswer is colored as one written in the answer
doenetML: |
    <mathInput name="mi1" forAnswer="$ans1"/>
    <answer name="ans1"><award><when>$mi1=x</when></award></answer>
    <mathInput name="mi2" forAnswer="$ans2"/>
    <answer name="ans2" colorCorrectness="false"><award><when>$mi2=x</when></award></answer>
    <mathInput name="mi3" forAnswer="$ans3"/>
    <answer name="ans3" showCorrectness="false"><award><when>$mi3=x</when></award></answer>
expect:
    renders:
        mi1: { correctness: none }
        mi2: { correctness: none }
        mi3: { correctness: none }
steps:
    - do: submit
      name: ans1
      expect:
          renders:
              ans1: { checkWork: { state: incorrect } }
              mi1: { correctness: incorrect }
              mi2: { correctness: none }
    - do: typeMath
      name: mi1
      value: x
      expect: { renders: { mi1: { correctness: none } } }
    - do: submit
      name: ans1
      expect: { renders: { ans1: { checkWork: { state: correct } }, mi1: { correctness: correct } } }
    - { do: typeMath, name: mi2, value: x, expect: {} }
    - { do: submit, name: ans2, expect: {} }
    - { do: typeMath, name: mi3, value: x, expect: {} }
    - do: submit
      name: ans3
      expect:
          renders:
              ans2: { checkWork: { state: correct } }
              mi2: { correctness: none }
              ans3: { checkWork: { state: submitted } }
              mi3: { correctness: none }
expectedFailures:
    cells:
        ref: "#3879, #3677"
        reason: "an input outside its answer is never colored, and an answer's showCorrectness=\"false\" isn't sent, so its button says Correct"
        fails:
            - "after step 1 (submit): renders mi1: correctness"
            - "after step 3 (submit): renders mi1: correctness"
            - "after step 7 (submit): renders ans3: checkWork.state"
```

```yaml case
name: an answer's input is colored from its submission until its response changes
doenetML: <answer name="ans"><mathInput name="mi"/>x</answer>
expect:
    renders:
        ans: { checkWork: { state: unsubmitted } }
        mi: { correctness: none }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - do: submit
      name: ans
      expect:
          renders:
              ans: { checkWork: { state: correct } }
              mi: { correctness: correct }
    - do: typeMath
      name: mi
      value: y
      expect:
          renders:
              ans: { checkWork: { state: unsubmitted } }
              mi: { correctness: none }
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
math in it as LaTeX in `\(…\)`; with `labelIsName`, and no `<label>`, the label is the answer's
name in words (INHERITANCE-1.9). The input an answer adds takes its label, one from `labelIsName`
too, on the side of the box its kind has it by default: before a math input, a text input or a
dropdown, after a boolean input, and above a list of buttons. The one input written in an answer,
with no label of its own, takes its `<label>` too (ANSWERS-1.7), whatever its type, where its own
`labelPosition` places it; a label from `labelIsName` is not a `<label>`, and labels no written
input. An input with a label of its own keeps it, and with several inputs none takes the answer's:
each is a warning at the `<label>` (ANSWERS-1.7). An answer with no input needs no label.

```yaml case
name: the label is the answer's, as written, or its name with labelIsName
doenetML: |
    <answer name="a1"><label>Enter x:</label><award>x</award></answer>
    <answer name="a2"><label>Enter <m>y</m>:</label><award>y</award></answer>
    <answer name="enter_z" labelIsName>z</answer>
    <p>$a1.label</p>
    <p>$a2.label</p>
    <p>$enter_z.label</p>
expect:
    shows: "[answer] [answer] [answer] Enter x: Enter y: enter z"
    references:
        - { ref: $a1.label, value: "Enter x:" }
        - { ref: $a2.label, value: 'Enter \(y\):' }
        - { ref: $enter_z.label, value: enter z }
expectedFailures:
    cells:
        ref: "#3677, #2984"
        reason: "a label that holds math reads NaN, and a label from labelIsName is not a property"
        fails:
            - "after the load: shows"
            - "after the load: $a2.label is"
            - "after the load: $enter_z.label is"
            - 'unexpected error cells-unknown-prop at "$enter_z.label"'
```

```yaml case
name: the one input written in the answer takes its label, not one from labelIsName
doenetML: |
    <answer name="a1"><mathInput name="mi1"/><label>Enter x:</label><award>x</award></answer>
    <answer name="a2"><mathInput name="mi2"/><label>Enter <m>y</m>:</label><award>y</award></answer>
    <answer name="enter_z" labelIsName><mathInput name="mi3"/>z</answer>
expect:
    shows: "[answer] [answer] [answer]"
    references:
        - { ref: $mi1.label, value: "Enter x:" }
        - { ref: $mi2.label, value: 'Enter \(y\):' }
        - { ref: $mi3.label, value: "" }
        - { ref: $enter_z.label, value: enter z }
expectedFailures:
    cells:
        ref: "#2984"
        reason: "an input's label, and a label from labelIsName, are not properties"
        fails:
            - "after the load: $mi1.label is"
            - "after the load: $mi2.label is"
            - "after the load: $mi3.label is"
            - "after the load: $enter_z.label is"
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
    <point name="P">(1,2)</point>
    <answer><award><when>$P.x > 0</when></award></answer>
    <p>$a.label</p>
expect: { shows: "[answer] [answer] (1,2) [answer] Hello!", accessibility: [] }
```

```yaml case
name: the input an answer makes has the answer's label, before a math or a text input's box and after a boolean input's
doenetML: |
    <answer name="am"><label>Enter <m>y</m>:</label>y</answer>
    <answer name="at" type="text"><label>Say hi:</label>hi</answer>
    <answer name="ab" type="boolean"><label>True?</label>true</answer>
    <answer name="enter_z" labelIsName>z</answer>
    <answer name="an">z</answer>
expect:
    renders:
        am: { label: 'Enter \(y\):', labelHasLatex: true, labelPosition: start }
        at: { label: "Say hi:", labelHasLatex: false, labelPosition: start }
        ab: { label: "True?", labelPosition: end }
        enter_z: { label: enter z, labelPosition: start }
        an: { label: "" }
expectedFailures:
    cells:
        ref: "#4193"
        reason: "the label is sent as after the box of a math and a text input"
        fails:
            - 'after the load: renders am: labelPosition is "end"'
            - 'after the load: renders at: labelPosition is "end"'
            - 'after the load: renders enter_z: labelPosition is "end"'
```

```yaml case
name: the choice input an answer makes has the answer's label, drawn as a list of buttons
doenetML: <answer name="ac"><label>Pick:</label><choice credit="1">yes</choice><choice>no</choice></answer>
expect:
    renders:
        ac: { inline: false, label: "Pick:", labelHasLatex: false }
```

```yaml case
name: the dropdown an answer makes has the answer's label, before its box
doenetML: <answer name="ac" inline><label>Pick:</label><choice credit="1">yes</choice><choice>no</choice></answer>
expect:
    renders:
        ac: { inline: true, label: "Pick:", labelHasLatex: false, labelPosition: start }
expectedFailures:
    cells:
        ref: "#2995"
        reason: "inline is an unsupported attribute on an answer, so its choices are a list of buttons"
        fails:
            - 'after the load: renders ac: inline is false'
            - 'after the load: renders ac: it is drawn as a list of buttons'
            - 'after the load: unexpected error cells-unsupported-attribute at "<answer name=\"ac\" inline>'
```

```yaml case
name: the one input written in the answer is drawn with its label, where its own labelPosition places it
doenetML: |
    <answer name="a1"><label>Enter <m>y</m>:</label><mathInput name="mi"/><award>y</award></answer>
    <answer name="a2"><label>Say hi:</label><textInput name="ti" labelPosition="end"/><award>hi</award></answer>
    <answer name="a3"><label>True?</label><booleanInput name="bi"/><award>true</award></answer>
    <answer name="a4"><label>Pick:</label><choiceInput name="ci" inline><choice credit="1">yes</choice><choice>no</choice></choiceInput></answer>
expect:
    renders:
        mi: { label: 'Enter \(y\):', labelHasLatex: true, labelPosition: start }
        ti: { label: "Say hi:", labelPosition: end }
        bi: { label: "True?", labelPosition: end }
        ci: { label: "Pick:", labelPosition: start }
        a1: { label: 'Enter \(y\):', labelPosition: start }
expectedFailures:
    cells:
        ref: "#4194"
        reason: "the input written in the answer isn't given its label"
        fails:
            - 'after the load: renders mi: label is ""'
            - 'after the load: renders mi: labelHasLatex is false'
            - 'after the load: renders ti: label is ""'
            - 'after the load: renders bi: label is ""'
            - 'after the load: renders ci: label is ""'
            - 'after the load: renders a1: label is ""'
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
clicks, and the container scores as one part, weighted by what it holds (ANSWERS-1.5): its
`aggregateScores` is true, and `aggregateScores="false"` written on it does nothing, with a warning
at it (DIAGNOSTICS-2.8). An answer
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

The container's button shows its credit as an answer's button shows the answer's (correct, incorrect,
or partial with its percent), and the answers in it draw no button of their own. Each input of the
answers in it is colored by the container's credit and submission, not its own answer's, where its
answer colors its inputs (answer.color-correctness): an input whose answer is correct shows partial
credit when another answer in the container is wrong, and once any response in the container
changes, no input is colored. With `colorAnswersSeparately` on the container, each input is colored
by its own answer's credit.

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
        ref: "#3678"
        reason: "no warning at the ignored maxNumAttempts"
        fails:
            - 'after the load: no warning at "maxNumAttempts=\"1\""'
            - 'after step 1 (typeMath): no warning at "maxNumAttempts=\"1\""'
            - 'after step 2 (submit): no warning at "maxNumAttempts=\"1\""'
            - 'after step 3 (typeMath): no warning at "maxNumAttempts=\"1\""'
            - 'after step 4 (submit): no warning at "maxNumAttempts=\"1\""'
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
        ref: "#3678"
        reason: "no warning at the ignored maxNumAttempts"
        fails:
            - 'after the load: no warning at "maxNumAttempts=\"5\""'
            - 'after step 1 (typeMath): no warning at "maxNumAttempts=\"5\""'
            - 'after step 2 (submit): no warning at "maxNumAttempts=\"5\""'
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
    <updateValue name="uv1" target="$withAttr.maxNumAttempts" newValue="1.5" type="number"/>
    <updateValue name="uv2" target="$noAttr.maxNumAttempts" newValue="2.5" type="number"/>
    <p>$withAttr.maxNumAttempts $withAttr.numAttemptsLeft $noAttr.maxNumAttempts $noAttr.numAttemptsLeft</p>
expect: { shows: "[answer] [answer] 3 3 ∞ ∞" }
steps:
    - { do: click, name: uv1, expect: { shows: "[answer] [answer] 2 2 ∞ ∞" } }
    - { do: click, name: uv2, expect: { shows: "[answer] [answer] 2 2 3 3" } }
expectedFailures:
    cells:
        ref: "#3678"
        reason: "a write to maxNumAttempts with no attribute changes nothing, with w0223, and one through the attribute isn't rounded"
        fails:
            - "after step 1 (click): shows"
            - "after step 2 (click): shows"
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv2\" target=\"$noAttr.maxNumAttempts\"'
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
```

```yaml case
name: a section's check work colors each input by the section's credit
doenetML: |
    <section name="sec" sectionWideCheckWork>
        <answer name="ans1"><mathInput name="mi1"/>x</answer>
        <answer name="ans2"><mathInput name="mi2"/>a</answer>
    </section>
expect:
    renders:
        sec: { checkWork: { state: unsubmitted } }
        ans1: { checkWork: null }
        ans2: { checkWork: null }
        mi1: { correctness: none }
        mi2: { correctness: none }
steps:
    - do: submit
      name: sec
      expect:
          renders:
              sec: { checkWork: { state: incorrect } }
              mi1: { correctness: incorrect }
              mi2: { correctness: incorrect }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - do: submit
      name: sec
      expect:
          renders:
              sec: { checkWork: { state: partial, percent: 50 } }
              ans1: { checkWork: null }
              ans2: { checkWork: null }
              mi1: { correctness: partial }
              mi2: { correctness: partial }
          references:
              - { ref: $ans1.creditAchieved, value: 1 }
              - { ref: $ans2.creditAchieved, value: 0 }
    - do: typeMath
      name: mi2
      value: b
      expect:
          renders:
              sec: { checkWork: { state: unsubmitted } }
              mi1: { correctness: none }
              mi2: { correctness: none }
expectedFailures:
    cells:
        ref: "#3877"
        reason: "each input is colored by its own answer's credit and submission, not the section's"
        fails:
            - "after step 3 (submit): renders mi1: correctness"
            - "after step 3 (submit): renders mi2: correctness"
            - "after step 4 (typeMath): renders mi1: correctness"
```

```yaml case
name: with colorAnswersSeparately, a section's check work colors each input by its own answer's credit
doenetML: |
    <section name="sec" sectionWideCheckWork colorAnswersSeparately>
        <answer name="ans1"><mathInput name="mi1"/>x</answer>
        <answer name="ans2"><mathInput name="mi2"/>a</answer>
    </section>
expect: {}
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - do: submit
      name: sec
      expect:
          renders:
              sec: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: correct }
              mi2: { correctness: incorrect }
```

```yaml case
name: the document's check work colors each input by the document's credit, or by its answer's
doenetML: |
    <document name="doc" sectionWideCheckWork>
        <answer name="ans1"><mathInput name="mi1"/>x</answer>
        <answer name="ans2"><mathInput name="mi2"/>a</answer>
    </document>
expect: {}
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - do: submit
      name: doc
      expect:
          renders:
              doc: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: partial }
              mi2: { correctness: partial }
    - do: load
      doenetML: |
          <document name="doc" sectionWideCheckWork colorAnswersSeparately>
              <answer name="ans1"><mathInput name="mi1"/>x</answer>
              <answer name="ans2"><mathInput name="mi2"/>a</answer>
          </document>
      expect: {}
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - do: submit
      name: doc
      expect:
          renders:
              doc: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: correct }
              mi2: { correctness: incorrect }
expectedFailures:
    cells:
        ref: "#3877"
        reason: "each input is colored by its own answer's credit, not the document's"
        fails:
            - "after step 2 (submit): renders mi1: correctness"
            - "after step 2 (submit): renders mi2: correctness"
```

```yaml case
name: an input written elsewhere with forAnswer is colored by its section's check work, or by its answer's
doenetML: |
    <section name="sec" sectionWideCheckWork>
        <answer name="ans1"><mathInput name="mi1"/>x</answer>
        <mathInput name="mi2" forAnswer="$ans2"/>
        <answer name="ans2"><award><when>$mi2=a</when></award></answer>
    </section>
expect: {}
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - do: submit
      name: sec
      expect:
          renders:
              sec: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: partial }
              mi2: { correctness: partial }
          references:
              - { ref: $ans1.creditAchieved, value: 1 }
              - { ref: $ans2.creditAchieved, value: 0 }
    - do: load
      doenetML: |
          <section name="sec" sectionWideCheckWork colorAnswersSeparately>
              <answer name="ans1"><mathInput name="mi1"/>x</answer>
              <mathInput name="mi2" forAnswer="$ans2"/>
              <answer name="ans2"><award><when>$mi2=a</when></award></answer>
          </section>
      expect: {}
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - do: submit
      name: sec
      expect:
          renders:
              sec: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: correct }
              mi2: { correctness: incorrect }
expectedFailures:
    cells:
        ref: "#3877, #3879"
        reason: "each input is colored by its own answer's credit, not the section's (#3877), and an input written elsewhere with forAnswer isn't colored (#3879)"
        fails:
            - "after step 2 (submit): renders mi1: correctness"
            - "after step 2 (submit): renders mi2: correctness"
            - "after step 5 (submit): renders mi2: correctness"
```

```yaml case
name: an input written elsewhere with forAnswer is colored by the document's check work, or by its answer's
doenetML: |
    <document name="doc" sectionWideCheckWork>
        <answer name="ans1"><mathInput name="mi1"/>x</answer>
        <mathInput name="mi2" forAnswer="$ans2"/>
        <answer name="ans2"><award><when>$mi2=a</when></award></answer>
    </document>
expect: {}
steps:
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - do: submit
      name: doc
      expect:
          renders:
              doc: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: partial }
              mi2: { correctness: partial }
          references:
              - { ref: $ans1.creditAchieved, value: 1 }
              - { ref: $ans2.creditAchieved, value: 0 }
    - do: load
      doenetML: |
          <document name="doc" sectionWideCheckWork colorAnswersSeparately>
              <answer name="ans1"><mathInput name="mi1"/>x</answer>
              <mathInput name="mi2" forAnswer="$ans2"/>
              <answer name="ans2"><award><when>$mi2=a</when></award></answer>
          </document>
      expect: {}
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - do: submit
      name: doc
      expect:
          renders:
              doc: { checkWork: { state: partial, percent: 50 } }
              mi1: { correctness: correct }
              mi2: { correctness: incorrect }
expectedFailures:
    cells:
        ref: "#3877, #3879"
        reason: "each input is colored by its own answer's credit, not the document's (#3877), and an input written elsewhere with forAnswer isn't colored (#3879)"
        fails:
            - "after step 2 (submit): renders mi1: correctness"
            - "after step 2 (submit): renders mi2: correctness"
            - "after step 5 (submit): renders mi2: correctness"
```

```yaml case
name: a section with sectionWideCheckWork aggregates, and its credit is what it holds
principle: ANSWERS-1.5
doenetML: <section name="s" sectionWideCheckWork><answer name="a">x</answer><answer name="b">y</answer></section><p name="p">$s.creditAchieved $s.aggregateScores $s.sectionWideCheckWork</p>
expect: { showsOf: [{ name: p, shows: "0 true true" }] }
steps:
    - { do: typeMath, name: a, value: x, expect: { showsOf: [{ name: p, shows: "0 true true" }] } }
    - { do: submit, name: s, expect: { showsOf: [{ name: p, shows: "0.5 true true" }] } }
expectedFailures:
    cells:
        ref: "#4347"
        reason: "aggregateScores is 1"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
            - "after step 2 (submit): p shows"
```

```yaml case
name: a section with sectionWideCheckWork reads aggregateScores as true
doenetML: <section name="s" sectionWideCheckWork><answer>2</answer></section><section name="t"><answer>2</answer></section><p name="p">$s.aggregateScores $t.aggregateScores</p>
expect: { showsOf: [{ name: p, shows: "true false" }] }
expectedFailures:
    cells:
        ref: "#4347"
        reason: "aggregateScores is 1 or 0"
        fails:
            - "after the load: p shows"
```

```yaml case
name: aggregateScores false with sectionWideCheckWork does nothing, with a warning
doenetML: <section name="s" sectionWideCheckWork aggregateScores="false"><answer>2</answer></section><p name="p">$s.aggregateScores</p>
expect:
    showsOf: [{ name: p, shows: "true" }]
    diagnostics: [{ level: warning, marks: aggregateScores="false" }]
expectedFailures:
    js:
        ref: "#4373"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "aggregateScores=\"false\""'
    cells:
        ref: "#4373, #4347"
        reason: "no warning, and aggregateScores is 1"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "aggregateScores=\"false\""'
```

### answer.weight: an answer's `weight` weighs its credit among the parts around it

**Statement.** An answer counts as one part of the score of the container around it that
aggregates, or of the document, weighted by its `weight`, 1 by default (ANSWERS-1.5): with weight
2 it counts twice as much as an answer of weight 1. An answer of weight 0 counts for nothing: a
container whose answers all weigh 0 has nothing to score, and full credit, whatever is submitted.
A container's check work (answer.check-work) shows its weighted credit, so an answer of weight 0
beside answers of positive weight counts for nothing there either: the button shows correct once
every answer of positive weight is correct. Only when every answer in the container weighs 0 does
its check work show the answers as if each counted the same, in its button and in its inputs'
colors, so that it doesn't show correct for wrong answers; the container's own credit is still 1.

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
    - do: submit
      name: p
      expect:
          shows: "1: [answer], 2: [answer] 1"
          renders: { p: { checkWork: { state: correct } } }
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
```

```yaml case
name: check work reports the answers as if they counted equally when every one weighs 0
doenetML: |
    <p name="p" sectionWideCheckWork>1: <answer name="a1" weight="0"><mathInput name="m1"/>1</answer>, 2: <answer name="a2" weight="0"><mathInput name="m2"/>2</answer></p>
    <p>$p.creditAchieved</p>
expect: { shows: "1: [answer], 2: [answer] 1" }
steps:
    - { do: typeMath, name: m1, value: "3", expect: {} }
    - { do: typeMath, name: m2, value: "4", expect: {} }
    - do: submit
      name: p
      expect:
          shows: "1: [answer], 2: [answer] 1"
          renders:
              p: { checkWork: { state: incorrect } }
              m1: { correctness: incorrect }
              m2: { correctness: incorrect }
    - { do: typeMath, name: m1, value: "1", expect: {} }
    - do: submit
      name: p
      expect:
          shows: "1: [answer], 2: [answer] 1"
          renders:
              p: { checkWork: { state: partial, percent: 50 } }
              m1: { correctness: partial }
              m2: { correctness: partial }
    - { do: typeMath, name: m2, value: "2", expect: {} }
    - do: submit
      name: p
      expect:
          shows: "1: [answer], 2: [answer] 1"
          renders:
              p: { checkWork: { state: correct } }
              m1: { correctness: correct }
              m2: { correctness: correct }
expectedFailures:
    cells:
        ref: "#3878"
        reason: "the button shows Correct whatever is submitted, and each input is colored by its own answer's credit (#3877)"
        fails:
            - "after step 3 (submit): renders p: checkWork.state"
            - "after step 5 (submit): renders p: checkWork.state"
            - "after step 5 (submit): renders p: checkWork.percent"
            - "after step 5 (submit): renders m1: correctness"
            - "after step 5 (submit): renders m2: correctness"
```

```yaml case
name: a document's check work reports a problem's answers that all weigh 0 as if they counted equally
doenetML: |
    <document name="d" sectionWideCheckWork>
        <problem name="prob">1: <answer name="a1" weight="0">1</answer>, 2: <answer name="a2" weight="0">2</answer></problem>
    </document>
expect: { renders: { d: { checkWork: { state: unsubmitted } } } }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: typeMath, name: a2, value: "999", expect: {} }
    - do: submit
      name: d
      expect:
          renders: { d: { checkWork: { state: partial, percent: 50 } } }
          references:
              - { ref: $d.creditAchieved, value: 1 }
expectedFailures:
    cells:
        ref: "#3878"
        reason: "the button shows Correct whatever is submitted"
        fails:
            - "after step 3 (submit): renders d: checkWork.state"
            - "after step 3 (submit): renders d: checkWork.percent"
```
