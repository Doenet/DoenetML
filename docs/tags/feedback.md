# `<feedback>`

What a `<feedback>` does: it shows its content while its `condition` is true, and nothing
otherwise; what a condition reads from an answer, an award or a choice; `updateWith`, which shows
or hides it only when a target is submitted or entered; the host's `showFeedback` flag; a feedback
referenced, copied or shuffled; and the feedback an award or a choice defines with `feedbackText`
and `feedbackCodes`, with the `<feedbackDefinition>`s that give codes their text, shown through
`$aw.feedback`, `$ans.feedbacks` and `$ci.feedbacks`. This is a tag spec ([README](README.md)):
each statement has an id from what it says, `feedback.condition`, and under it the cases that check
it, run on the JavaScript core and the cells core. `<feedbackDefinition>` only gives a code its
text, so it is stated here, in `feedback.codes`.

What credit an answer gets, and which of its awards is awarded (the award of the highest credit
whose condition holds, or `numAwardsCredited` of them), is the `<answer>` spec's, in the answer
spec's credit statements ([answer.md](answer.md), part D). A statement here says only what a
feedback does with it; a case that needs a credit shows it beside the feedback.

What feedback shares with other tags is stated by the principles, and checked there; a statement
here names the principle:

- credit records the last submission, not what is typed (ANSWERS-1.1), so a condition that reads
  the credit or the submitted response changes only when the answer is submitted;
- a bare `$aw` is whether the award was awarded, and a bare `$choice` whether the choice was
  submitted (REFERENCES-1.3);
- a feedback is a container: its extend shows the same content again, still linked
  (REFERENCES-1.9), and an attribute written on the extend replaces the source's (REFERENCES-1.5);
- a `copy` is its source's DoenetML written again (COPIES-1.1), an attribute on it replacing the
  source's (COPIES-1.9); a copy of an extend of a property holds the value it had when copied
  (COPIES-2.1, COPIES-1.5);
- an entry of a property is reached by an index, `$ans.feedbacks[1]`, not by a name made by rule
  (`$ans.feedback1`, PROPERTIES-1.5);
- a reload restores what the reader saw (SAVING-2.1).

A result reads as the principle cases do: `shows` is what the document shows, where an answer shows
as `[answer]` and a feedback shows its content, or the text an award or a choice gives it, and
nothing while hidden. The host's flag is written as the case's `flags`. A step that types into an
answer (`name: ans`) acts on its own input (the principles' README, "Steps").

## Showing

### feedback.condition: a feedback shows its content while its condition is true, and nothing otherwise

**Statement.** A `<feedback>` with a `condition` shows its content while the condition is true and
shows nothing while it is false; `$f.hidden` is true while it shows nothing. The condition is read live: it can read anything a boolean can (an
input, an answer, an award, a choice), and the feedback shows or hides as soon as what it reads
changes, its content's references as live as anywhere. A reload restores what was shown. A feedback
in a `<shuffle>` is an item of it like any other, shown by its own condition, and one in a shuffled
`<problem>` reads that problem's answer.

```yaml case
name: a feedback follows its condition, through a reload
doenetML: |
    <booleanInput name="bi"/>
    <feedback condition="$bi"><p>Shown</p></feedback>
    <p>end</p>
expect: { shows: "[false] end" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] Shown end" } }
    - { do: reload, expect: { shows: "[true] Shown end" } }
    - { do: setBoolean, name: bi, value: false, expect: { shows: "[false] end" } }
```

```yaml case
name: the feedback's content reads what the condition reads, live
doenetML: |
    <p><answer name="ans" type="text">hello there</answer></p>
    <feedback condition="$ans.creditAchieved != 1 and $ans.responseHasBeenSubmitted">
      <p>Your response <em>$ans.submittedResponse</em> is incorrect.</p>
    </feedback>
expect: { shows: "[answer]" }
steps:
    - { do: typeText, name: ans, value: wrong, expect: { shows: "[answer]" } }
    - { do: submit, name: ans, expect: { shows: "[answer] Your response wrong is incorrect." } }
    - { do: typeText, name: ans, value: hello there, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer]" } }
    - { do: typeText, name: ans, value: "", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Your response is incorrect." } }
    - { do: typeText, name: ans, value: bye, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Your response bye is incorrect." } }
```

```yaml case
name: in a shuffle, each feedback is shown by its own condition
doenetML: |
    <div><shuffle>
      <feedback condition="true"><p>shown</p></feedback>
      <feedback condition="false"><p>hidden</p></feedback>
    </shuffle></div>
expect: { shows: "shown" }
expectedFailures:
    cells:
        ref: "#3764"
        reason: "a feedback as an item of a shuffle is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-no-default-prop at "<shuffle>\n  <feedback condition=\"true\"><p>shown</p></'
```

```yaml case
name: in shuffled problems, each feedback reads its own problem's answer
doenetML: |
    <shuffle>
      <problem><answer name="a1">x</answer><feedback name="f1" condition="$a1.responseHasBeenSubmitted"><p>done 1</p></feedback></problem>
      <problem><answer name="a2">y</answer><feedback name="f2" condition="$a2.responseHasBeenSubmitted"><p>done 2</p></feedback></problem>
    </shuffle>
    <p>end</p>
variants: [1, 2, 3, 4]
expect:
    shows: "[answer] [answer] end"
    references:
        - { ref: $f1.hidden, value: true }
        - { ref: $f2.hidden, value: true }
steps:
    - do: submit
      name: a1
      expect:
          shows: "«a» done 1 «b»"
          references:
              - { ref: $f1.hidden, value: false }
              - { ref: $f2.hidden, value: true }
    - do: submit
      name: a2
      expect:
          shows: "[answer] done «x» [answer] done «y» end"
          references:
              - { ref: $f1.hidden, value: false }
              - { ref: $f2.hidden, value: false }
    - do: reload
      expect:
          shows: "[answer] done «x» [answer] done «y» end"
          references:
              - { ref: $f1.hidden, value: false }
              - { ref: $f2.hidden, value: false }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "a feedback has no hidden property"
        fails:
            - "after the load (variant 1): $f1.hidden is"
            - "after the load (variant 1): $f2.hidden is"
            - "after step 1 (submit) (variant 1): $f1.hidden is"
            - "after step 1 (submit) (variant 1): $f2.hidden is"
            - "after step 2 (submit) (variant 1): $f1.hidden is"
            - "after step 2 (submit) (variant 1): $f2.hidden is"
            - "after step 3 (reload) (variant 1): $f1.hidden is"
            - "after step 3 (reload) (variant 1): $f2.hidden is"
            - "after the load (variant 2): $f1.hidden is"
            - "after the load (variant 2): $f2.hidden is"
            - "after step 1 (submit) (variant 2): $f1.hidden is"
            - "after step 1 (submit) (variant 2): $f2.hidden is"
            - "after step 2 (submit) (variant 2): $f1.hidden is"
            - "after step 2 (submit) (variant 2): $f2.hidden is"
            - "after step 3 (reload) (variant 2): $f1.hidden is"
            - "after step 3 (reload) (variant 2): $f2.hidden is"
            - "after the load (variant 3): $f1.hidden is"
            - "after the load (variant 3): $f2.hidden is"
            - "after step 1 (submit) (variant 3): $f1.hidden is"
            - "after step 1 (submit) (variant 3): $f2.hidden is"
            - "after step 2 (submit) (variant 3): $f1.hidden is"
            - "after step 2 (submit) (variant 3): $f2.hidden is"
            - "after step 3 (reload) (variant 3): $f1.hidden is"
            - "after step 3 (reload) (variant 3): $f2.hidden is"
            - "after the load (variant 4): $f1.hidden is"
            - "after the load (variant 4): $f2.hidden is"
            - "after step 1 (submit) (variant 4): $f1.hidden is"
            - "after step 1 (submit) (variant 4): $f2.hidden is"
            - "after step 2 (submit) (variant 4): $f1.hidden is"
            - "after step 2 (submit) (variant 4): $f2.hidden is"
            - "after step 3 (reload) (variant 4): $f1.hidden is"
            - "after step 3 (reload) (variant 4): $f2.hidden is"
```

### feedback.no-condition: a feedback with no condition is always shown

**Statement.** A `<feedback>` with no `condition` shows its content, as if its condition were
always true (unless the host hides feedback, `feedback.host-flag`).

```yaml case
name: a feedback with no condition shows its content
doenetML: <feedback><p>Good job!</p></feedback><p>end</p>
expect: { shows: "Good job! end" }
expectedFailures:
    cells:
        ref: "#3765"
        reason: "a feedback with no condition is refused: its children must be cases"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<feedback><p>Good job!</p></feedback>"'
```

### feedback.update-with: with `updateWith`, a feedback shows or hides only when a target is submitted or entered

**Statement.** With `updateWith` naming answers or inputs, a feedback reads its condition only when
one of them is submitted (an answer) or entered (an input), and shows or hides by the condition at
that moment; in between, it keeps what it showed, even as the condition changes. Before the first
of those, it is hidden, whatever its condition. What it shows is kept through a reload. With no
`condition`, the feedback shows from the first submission or entry on.

```yaml case
name: the feedback changes only when the answer is submitted
doenetML: |
    <mathInput name="mi" />
    <answer name="ans"><award><when>$mi = x</when></award></answer>
    <feedback condition="$mi = y" updateWith="$ans"><p>You typed y!</p></feedback>
    <p>$ans.creditAchieved</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: typeMath, name: mi, value: y, expect: { shows: "[y] [answer] 0" } }
    - { do: submit, name: ans, expect: { shows: "[y] [answer] You typed y! 0" } }
    - { do: typeMath, name: mi, value: x, expect: { shows: "[x] [answer] You typed y! 0" } }
    - { do: reload, expect: { shows: "[x] [answer] You typed y! 0" } }
    - { do: submit, name: ans, expect: { shows: "[x] [answer] 1" } }
expectedFailures:
    cells:
        ref: "#3766"
        reason: "updateWith is refused, so the feedback follows its condition live"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<feedback condition=\"$mi = y\" updateWith=\"$ans\"><p>You '
            - "after step 1 (typeMath): shows"
            - "after step 2 (submit): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (reload): shows"
            - "after step 5 (submit): shows"
```

```yaml case
name: a condition true at load waits for the first submission
doenetML: |
    <answer name="ans">x</answer>
    <feedback condition="true" updateWith="$ans"><p>Checked</p></feedback>
    <p>end</p>
expect: { shows: "[answer] end" }
steps:
    - { do: submit, name: ans, expect: { shows: "[answer] Checked end" } }
expectedFailures:
    cells:
        ref: "#3766"
        reason: "updateWith is refused, so the feedback follows its condition live"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<feedback condition=\"true\" updateWith=\"$ans\"><p>Checked<'
            - "after step 1 (submit): shows"
```

```yaml case
name: an updateWith feedback beside one with no updateWith, reading the same booleans
doenetML: |
    <mathInput name="m1" />
    <mathInput name="m2" />
    <boolean name="got1">$m1 = x</boolean>
    <boolean name="got2">$m2 = y</boolean>
    <answer name="ans">
      <award><when>$got1 and $got2</when></award>
      <considerAsResponses>$m1 $m2</considerAsResponses>
    </answer>
    <feedback condition="$got1 and not $got2" updateWith="$ans"><p>u1</p></feedback>
    <feedback condition="$got2 and not $got1" updateWith="$ans"><p>u2</p></feedback>
    <feedback condition="$got1 and not $got2"><p>d1</p></feedback>
    <feedback condition="$got2 and not $got1"><p>d2</p></feedback>
    <p>$ans.creditAchieved</p>
expect: { shows: "[] [] false false [answer] 0" }
steps:
    - { do: submit, name: ans, expect: { shows: "[] [] false false [answer] 0" } }
    - { do: typeMath, name: m2, value: y, expect: { shows: "[] [y] false true [answer] d2 0" } }
    - { do: submit, name: ans, expect: { shows: "[] [y] false true [answer] u2 d2 0" } }
    - { do: typeMath, name: m1, value: x, expect: { shows: "[x] [y] true true [answer] u2 0" } }
    - { do: submit, name: ans, expect: { shows: "[x] [y] true true [answer] 1" } }
    - { do: typeMath, name: m2, value: "", expect: { shows: "[x] [] true false [answer] d1 1" } }
    - { do: submit, name: ans, expect: { shows: "[x] [] true false [answer] u1 d1 0" } }
expectedFailures:
    cells:
        ref: "#3766"
        reason: "updateWith is refused, so the feedback follows its condition live"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<feedback condition=\"$got1 and not $got2\" updateWith=\"$'
            - 'unexpected error cells-unsupported-attribute at "<feedback condition=\"$got2 and not $got1\" updateWith=\"$'
            - "after step 1 (submit): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (submit): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (submit): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (submit): shows"
```

```yaml case
name: an input as the target updates the feedback when an entry is made
doenetML: |
    <mathInput name="mi"/>
    <feedback condition="$mi = x" updateWith="$mi"><p>x!</p></feedback>
    <feedback updateWith="$mi"><p>You typed something!</p></feedback>
    <p>end</p>
expect: { shows: "[] end" }
steps:
    - { do: editMath, name: mi, value: x, expect: { shows: "[x] end" } }
    - { do: typeMath, name: mi, value: x, expect: { shows: "[x] x! You typed something! end" } }
    - { do: reload, expect: { shows: "[x] x! You typed something! end" } }
    - { do: editMath, name: mi, value: y, expect: { shows: "[y] x! You typed something! end" } }
    - { do: typeMath, name: mi, value: y, expect: { shows: "[y] You typed something! end" } }
expectedFailures:
    cells:
        ref: "#3766, #3765"
        reason: "updateWith is refused, and a feedback with no condition too"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<feedback condition=\"$mi = x\" updateWith=\"$mi\"><p>x!</p>'
            - 'unexpected error cells-unsupported at "<feedback updateWith=\"$mi\"><p>You typed something!</p></'
            - "after step 1 (editMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (reload): shows"
            - "after step 4 (editMath): shows"
            - "after step 5 (typeMath): shows"
```

### feedback.host-flag: the host's `showFeedback` flag set false hides every feedback

**Statement.** When the host sets `showFeedback` to false, no feedback is shown, whatever its
condition: one with a condition that holds, one with no condition, one with `updateWith`, and the
feedback an award or a choice defines (`$aw.feedback`, `$ans.feedbacks`). The answers are graded
as before.

```yaml case
name: with showFeedback false, a feedback whose condition holds is hidden
flags: { showFeedback: false }
doenetML: |
    <p><answer name="ans">x+y</answer></p>
    <feedback condition="$ans.creditAchieved = 1"><p>You got full credit!</p></feedback>
    <feedback condition="$ans = x+y"><p>You typed the right answer!</p></feedback>
    <p>$ans.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: ans, value: x+y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1" } }
```

```yaml case
name: with showFeedback false, a feedback with no condition is hidden
flags: { showFeedback: false }
doenetML: <feedback><p>Good job!</p></feedback><p>end</p>
expect: { shows: "end" }
expectedFailures:
    cells:
        ref: "#3765"
        reason: "a feedback with no condition is refused: its children must be cases"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<feedback><p>Good job!</p></feedback>"'
```

```yaml case
name: with showFeedback false, an updateWith feedback is hidden after the submission
flags: { showFeedback: false }
doenetML: |
    <mathInput name="mi" />
    <answer name="ans"><award><when>$mi = x</when></award></answer>
    <feedback condition="$mi = y" updateWith="$ans"><p>You typed y!</p></feedback>
    <p>$ans.creditAchieved</p>
expect: { shows: "[] [answer] 0" }
steps:
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[y] [answer] 0" } }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[x] [answer] 1" } }
expectedFailures:
    cells:
        ref: "#3766"
        reason: "updateWith is refused, so the feedback follows its condition live"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<feedback condition=\"$mi = y\" updateWith=\"$ans\"><p>You '
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```

```yaml case
name: with showFeedback false, an award's feedback is hidden
flags: { showFeedback: false }
doenetML: |
    <answer name="ans">
      <mathInput name="mi" />
      <award feedbackText="Well done" name="aw">x</award>
    </answer>
    <div>$ans.feedbacks</div>
    <feedback extend="$aw.feedback"/>
    <p>$ans.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1" } }
expectedFailures:
    cells:
        ref: "#2991, #3767"
        reason: "an answer has no feedbacks, and an extend of a feedback is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$ans.feedbacks"'
            - 'unexpected error cells-banned at "<feedback extend=\"$aw.feedback\"/>"'
            - "after step 2 (submit): shows"
```

```yaml case
name: with showFeedback false, a choice's feedback is hidden
flags: { showFeedback: false }
doenetML: |
    <answer name="ans"><choiceInput name="ci"><choice credit="1" feedbackText="meow">cat</choice><choice>dog</choice></choiceInput></answer>
    <div>$ans.feedbacks</div><div>$ci.feedbacks</div>
    <p>$ans.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: choose, name: ci, text: cat, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1" } }
expectedFailures:
    cells:
        ref: "#2993, #2991, #2995"
        reason: "a choice has no feedbackText, and an answer and a choice input no feedbacks"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<choice credit=\"1\" feedbackText=\"meow\">cat</choice>"'
            - 'unexpected error cells-unknown-prop at "$ans.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$ci.feedbacks"'
            - "after step 2 (submit): shows"
```

## What a condition reads

### feedback.answer-condition: a condition reading an answer changes when the answer is submitted

**Statement.** A condition reads an answer's results: its credit (`$ans.creditAchieved`), its
submitted response (`$ans`, ANSWERS-1.2), `$ans.numSubmissions` and
`$ans.responseHasBeenSubmitted`. These record the last submission (ANSWERS-1.1), so a feedback
reading them changes when the answer is submitted, and not while the reader types. Several
feedbacks may read one answer, each shown by its own condition.

```yaml case
name: feedbacks reading the credit and the submitted response change at each submission
doenetML: |
    <p><answer name="ans">x+y</answer></p>
    <feedback condition="$ans.creditAchieved = 1"><p>You got full credit!</p></feedback>
    <feedback condition="$ans = x+y"><p>You typed the right answer!</p></feedback>
    <feedback condition="$ans = x"><p>That's a bad answer.</p></feedback>
expect: { shows: "[answer]" }
steps:
    - { do: typeMath, name: ans, value: x+y, expect: { shows: "[answer]" } }
    - do: submit
      name: ans
      expect: { shows: "[answer] You got full credit! You typed the right answer!" }
    - do: typeMath
      name: ans
      value: x
      expect: { shows: "[answer] You got full credit! You typed the right answer!" }
    - { do: submit, name: ans, expect: { shows: "[answer] That's a bad answer." } }
    - { do: typeMath, name: ans, value: y, expect: { shows: "[answer] That's a bad answer." } }
    - { do: submit, name: ans, expect: { shows: "[answer]" } }
```

```yaml case
name: a feedback reading numSubmissions shows from the second submission on
doenetML: |
    <p><answer name="ans">x</answer></p>
    <feedback condition="$ans.numSubmissions > 1"><p>You answered more than once!</p></feedback>
    <p>$ans.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: ans, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] You answered more than once! 0" } }
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] You answered more than once! 1" } }
```

```yaml case
name: a feedback in a list item beside the answer it reads
doenetML: |
    <text>a</text>
    <div>
      <ul>
        <li>x: <answer name="ans"><mathInput name="mi" />x</answer>
          <feedback condition="$ans.numSubmissions > 1">You answered at least twice</feedback>
        </li>
        <li><p>$ans.submittedResponse</p></li>
      </ul>
    </div>
expect: { shows: "a x: [answer] ＿" }
steps:
    - { do: submit, name: ans, expect: { shows: "a x: [answer] ＿" } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "a x: [answer] You answered at least twice y" } }
```

```yaml case
name: a feedback in a list item, in a paragraph that also holds a graph, follows the answer it reads
doenetML: |
    <text>a</text><p><graph /><ul><li>x: <answer name="ans"><mathInput name="mi" />x</answer> <feedback condition="$ans.numSubmissions > 1">You answered at least twice</feedback></li><li><p>$ans.submittedResponse</p></li></ul></p>
expect: { shows: "a [graph] x: [answer] ＿", diagnostics: [{ level: warning, marks: '<p><graph /><ul><li>x: <answer name="ans"><mathInput name="mi" />x</answer> <feedback condition="$ans.numSubmissions > 1">You answered at least twice</feedback></li><li><p>$ans.submittedResponse</p></li></ul></p>' }] }
steps:
    - { do: submit, name: ans, expect: { shows: "a [graph] x: [answer] ＿", diagnostics: [{ level: warning, marks: '<p><graph /><ul><li>x: <answer name="ans"><mathInput name="mi" />x</answer> <feedback condition="$ans.numSubmissions > 1">You answered at least twice</feedback></li><li><p>$ans.submittedResponse</p></li></ul></p>' }] } }
    - { do: typeMath, name: mi, value: y, expect: { diagnostics: [{ level: warning, marks: '<p><graph /><ul><li>x: <answer name="ans"><mathInput name="mi" />x</answer> <feedback condition="$ans.numSubmissions > 1">You answered at least twice</feedback></li><li><p>$ans.submittedResponse</p></li></ul></p>' }] } }
    - { do: submit, name: ans, expect: { shows: "a [graph] x: [answer] You answered at least twice y", diagnostics: [{ level: warning, marks: '<p><graph /><ul><li>x: <answer name="ans"><mathInput name="mi" />x</answer> <feedback condition="$ans.numSubmissions > 1">You answered at least twice</feedback></li><li><p>$ans.submittedResponse</p></li></ul></p>' }] } }
expectedFailures:
    cells:
        ref: "#4061"
        reason: "no warning for the graph in the paragraph (graph.in-paragraph)"
        fails:
            - 'no warning at "<p><graph /><ul><li>x: <answer name=\"ans\"><mathInput '
```

### feedback.award-condition: a condition reading an award changes with what the award was awarded

**Statement.** A condition reads an award by name: `$aw` alone is whether it was awarded at the last
submission, the same as `$aw.awarded` (REFERENCES-1.3); `$aw.creditAchieved` is the credit it earned
and `$aw.fractionSatisfied` the part of its condition the response satisfied, at the last
submission, whether or not the answer used it (`answer.awards-credited`). So a feedback for
each award shows the feedback of the award awarded, and none before the first submission. Which
award is awarded is the answer's (the answer spec's credit statements, answer.md, part D); an award
copied into another answer (ANSWERS-2.2) is awarded in that answer, by its own credit there.

```yaml case
name: $aw alone, $aw.awarded and $aw.creditAchieved
doenetML: |
    <p><answer name="ans">
        <award name="award1"><math>x+y</math></award>
        <award name="award2" credit="0.5"><math>x</math></award>
    </answer></p>
    <feedback condition="$award1"><p>You got full credit!</p></feedback>
    <feedback condition="$award1.creditAchieved = 1"><p>You typed the right answer!</p></feedback>
    <feedback condition="$award2.awarded"><p>That's a bad answer.</p></feedback>
expect: { shows: "[answer]" }
steps:
    - { do: typeMath, name: ans, value: x+y, expect: { shows: "[answer]" } }
    - do: submit
      name: ans
      expect: { shows: "[answer] You got full credit! You typed the right answer!" }
    - { do: typeMath, name: ans, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] That's a bad answer." } }
    - { do: typeMath, name: ans, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer]" } }
expectedFailures:
    cells:
        ref: "#3761"
        reason: "an award has no creditAchieved"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$award1.creditAchieved"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
```

```yaml case
name: one feedback for each award shows the awarded award's
doenetML: |
    <p><answer name="ans">
      <mathInput name="mi" />
      <award name="award1" credit="0.1"><when>$mi > 1</when></award>
      <award name="award2"><when>$mi > 10</when></award>
      <award name="award3" credit="0.2"><when>$mi > 2</when></award>
      <award name="award4" credit="0.1"><when>$mi > 0.9</when></award>
      <award name="award5" credit="0"><when>$mi < 0</when></award>
    </answer></p>
    <p>Credit achieved: $ans.creditAchieved</p>
    <feedback condition="$award1"><p>Larger than 1</p></feedback>
    <feedback condition="$award2.awarded"><p>Larger than 10</p></feedback>
    <feedback condition="$award3"><p>Larger than 2</p></feedback>
    <feedback condition="$award4.awarded"><p>Larger than 0.9</p></feedback>
    <feedback condition="$award5"><p>A negative number?</p></feedback>
expect: { shows: "[answer] Credit achieved: 0" }
steps:
    - { do: typeMath, name: mi, value: "11", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 1 Larger than 10" } }
    - { do: typeMath, name: mi, value: "10", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0.2 Larger than 2" } }
    - { do: typeMath, name: mi, value: "2", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0.1 Larger than 1" } }
    - { do: typeMath, name: mi, value: "1", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0.1 Larger than 0.9" } }
    - { do: typeMath, name: mi, value: "0", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0" } }
    - { do: typeMath, name: mi, value: "-1", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0 A negative number?" } }
expectedFailures:
    cells:
        ref: "#3761, #3718"
        reason: "every award whose condition holds is awarded, and one of credit 0 none"
        fails:
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
            - "after step 12 (submit): shows"
```

```yaml case
name: an award copied into another answer is awarded there, with its own credit
doenetML: |
    <p><answer name="ans1">
        <mathInput name="mi1" />
        <award name="xy"><math>x+y</math></award>
        <award name="x" credit="0.5"><math>x</math></award>
    </answer></p>
    <feedback condition="$xy"><p>f1</p></feedback>
    <feedback condition="$x.awarded"><p>f2</p></feedback>
    <p><answer name="ans2">
        <mathInput name="mi2" />
        <award copy="$xy" name="xy2" credit="0.5" />
        <award copy="$x" name="x2" credit="1"/>
    </answer></p>
    <feedback condition="$xy2"><p>f3</p></feedback>
    <feedback condition="$x2.awarded"><p>f4</p></feedback>
    <p>$ans1.creditAchieved $ans2.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi1, value: x+y, expect: {} }
    - { do: submit, name: ans1, expect: { shows: "[answer] f1 [answer] 1 0" } }
    - { do: typeMath, name: mi1, value: x, expect: {} }
    - { do: submit, name: ans1, expect: { shows: "[answer] f2 [answer] 0.5 0" } }
    - { do: typeMath, name: mi2, value: x+y, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] f2 [answer] f3 0.5 0.5" } }
    - { do: typeMath, name: mi2, value: x, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] f2 [answer] f4 0.5 1" } }
    - { do: typeMath, name: mi1, value: y, expect: {} }
    - { do: submit, name: ans1, expect: { shows: "[answer] [answer] f4 0 1" } }
    - { do: typeMath, name: mi2, value: y, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] [answer] 0 0" } }
```

```yaml case
name: feedbacks reading the fractionSatisfied and creditAchieved of partly matched awards
doenetML: |
    <p><answer matchPartial name="ans">
      <mathInput name="mi1" /> <mathInput name="mi2" />
      <award name="small"><when>$mi1 < 1 and $mi2 < 1</when></award>
      <award name="medium" credit="0.5"><when>$mi1 < 2 and $mi2 < 2</when></award>
      <award name="large" credit="0"><when>$mi1 < 3 and $mi2 < 3</when></award>
    </answer></p>
    <p>$ans.creditAchieved</p>
    <feedback condition="$(medium.creditAchieved) > $(small.creditAchieved)"><p>close</p></feedback>
    <feedback condition="$(medium.fractionSatisfied) > $(small.fractionSatisfied) and $(small.fractionSatisfied) > 0"><p>goodAndClose</p></feedback>
    <feedback condition="$(large.fractionSatisfied) > 0 and $(medium.fractionSatisfied) = 0"><p>startingClose</p></feedback>
    <feedback condition="$(large.fractionSatisfied) > $(medium.fractionSatisfied) and $(medium.fractionSatisfied) > $(small.fractionSatisfied)"><p>closeStartingClose</p></feedback>
    <feedback condition="$(large.fractionSatisfied) > $(small.fractionSatisfied) and $(small.fractionSatisfied) > 0 and $(small.fractionSatisfied) = $(medium.fractionSatisfied)"><p>goodStartingClose</p></feedback>
    <feedback condition="1 > $(small.fractionSatisfied) and $(small.fractionSatisfied) > 0 and $(small.fractionSatisfied) = $(medium.fractionSatisfied) and $(medium.fractionSatisfied) = $(large.fractionSatisfied)"><p>good</p></feedback>
expect: { shows: "[answer] 0" }
steps:
    - { do: submit, name: ans, expect: { shows: "[answer] 0" } }
    - { do: typeMath, name: mi1, value: "2", expect: { shows: "[answer] 0" } }
    - { do: submit, name: ans, expect: { shows: "[answer] 0 startingClose" } }
    - { do: typeMath, name: mi1, value: "1", expect: { shows: "[answer] 0 startingClose" } }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.25 close" } }
    - { do: typeMath, name: mi1, value: "0", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.5 good" } }
    - { do: typeMath, name: mi2, value: "2", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.5 goodStartingClose" } }
    - { do: typeMath, name: mi2, value: "1", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.5 goodAndClose" } }
    - { do: typeMath, name: mi2, value: "0", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1" } }
    - { do: typeMath, name: mi1, value: "1", expect: {} }
    - { do: typeMath, name: mi2, value: "1", expect: { shows: "[answer] 1" } }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.5 close" } }
    - { do: typeMath, name: mi1, value: "2", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.25 close closeStartingClose" } }
expectedFailures:
    cells:
        ref: "#3761"
        reason: "an award has no creditAchieved"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$(medium.creditAchieved)"'
            - 'unexpected error cells-unknown-prop at "$(small.creditAchieved)"'
            - "after step 1 (submit): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (submit): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (submit): shows"
            - "after step 7 (submit): shows"
            - "after step 9 (submit): shows"
            - "after step 11 (submit): shows"
            - "after step 13 (submit): shows"
            - "after step 15 (typeMath): shows"
            - "after step 16 (submit): shows"
            - "after step 18 (submit): shows"
```

### feedback.choice-condition: a condition reading a choice changes when the choice is submitted

**Statement.** A condition reads a choice of a choice answer by name: `$choice` alone is whether it
was chosen at the last submission, the same as `$choice.submitted` (REFERENCES-1.3). Choosing it
without submitting changes nothing. So a feedback for each choice shows the feedback of the choice
submitted, wherever the choice is drawn (shuffled, in a `<shuffle>` among the choices, or copied
into another choice input, where it is that input's choice, ANSWERS-2.2).

```yaml case
name: one feedback for each choice of a shuffled choice input
doenetML: |
    <p><answer name="ans">
      <choiceInput shuffleOrder name="ci">
        <choice name="choice1" credit="0.1">cat</choice>
        <choice name="choice2" credit="1">dog</choice>
        <choice name="choice3" credit="0.2">cow</choice>
        <choice name="choice4" credit="0.1">mouse</choice>
        <choice name="choice5">banana</choice>
      </choiceInput>
    </answer></p>
    <p>Credit achieved: $ans.creditAchieved</p>
    <feedback condition="$choice1"><p>Meow</p></feedback>
    <feedback condition="$choice2.submitted"><p>Ruff</p></feedback>
    <feedback condition="$choice3"><p>Moo</p></feedback>
    <feedback condition="$choice4.submitted"><p>Squeak</p></feedback>
    <feedback condition="$choice5"><p>Huh?</p></feedback>
expect: { shows: "[answer] Credit achieved: 0" }
steps:
    - { do: choose, name: ci, text: dog, expect: { shows: "[answer] Credit achieved: 0" } }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 1 Ruff" } }
    - { do: choose, name: ci, text: cow, expect: { shows: "[answer] Credit achieved: 1 Ruff" } }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0.2 Moo" } }
    - { do: choose, name: ci, text: cat, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0.1 Meow" } }
    - { do: choose, name: ci, text: mouse, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0.1 Squeak" } }
    - { do: choose, name: ci, text: banana, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0 Huh?" } }
expectedFailures:
    cells:
        ref: "#3755"
        reason: "a choice has no submitted, and a bare $choice no value"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-no-default-prop at "<feedback condition=\"$choice1\"><p>Meow</p></feedback>"'
            - 'unexpected error cells-unknown-prop at "$choice2.submitted"'
            - 'unexpected error cells-no-default-prop at "<feedback condition=\"$choice3\"><p>Moo</p></feedback>"'
            - 'unexpected error cells-unknown-prop at "$choice4.submitted"'
            - 'unexpected error cells-no-default-prop at "<feedback condition=\"$choice5\"><p>Huh?</p></feedback>"'
            - "after step 1 (choose): shows"
            - "after step 2 (submit): shows"
            - "after step 3 (choose): shows"
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
            - "after step 8 (submit): shows"
            - "after step 10 (submit): shows"
```

```yaml case
name: choices in a shuffle among the choices
doenetML: |
    <p><answer name="ans">
      <choiceInput name="ci">
        <choice name="choice1" credit="0.1">cat</choice>
        <shuffle>
          <choice name="choice2" credit="1">dog</choice>
          <choice name="choice3" credit="0.2">cow</choice>
        </shuffle>
        <choice name="choice4">banana</choice>
      </choiceInput>
    </answer></p>
    <p>Credit achieved: $ans.creditAchieved</p>
    <feedback condition="$choice1"><p>Meow</p></feedback>
    <feedback condition="$choice2.submitted"><p>Ruff</p></feedback>
    <feedback condition="$choice3"><p>Moo</p></feedback>
    <feedback condition="$choice4"><p>Huh?</p></feedback>
expect: { shows: "[answer] Credit achieved: 0" }
steps:
    - { do: choose, name: ci, text: dog, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 1 Ruff" } }
    - { do: choose, name: ci, text: cow, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0.2 Moo" } }
    - { do: choose, name: ci, text: banana, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Credit achieved: 0 Huh?" } }
expectedFailures:
    cells:
        ref: "#3694, #3755"
        reason: "a shuffle among the choices is refused, and a choice has no submitted"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ans\">\n  <choiceInput name=\"ci\">\n    <'
            - 'unexpected error cells-unknown-prop at "$choice2.submitted"'
            - "after step 1 (choose): Error:"
```

```yaml case
name: a choice copied into another choice input is submitted there, not in its source
doenetML: |
    <p><answer name="ans1">
      <choiceInput name="ci1">
        <choice name="cat1" credit="0.1">cat</choice>
        <choice credit="1" name="dog1">dog</choice>
        <choice name="cow1">cow</choice>
      </choiceInput>
    </answer></p>
    <feedback condition="$cat1"><p>Meow1</p></feedback>
    <feedback condition="$dog1.submitted"><p>Ruff1</p></feedback>
    <p><answer name="ans2">
      <choiceInput name="ci2">
        <choice copy="$dog1" name="dog2" credit="0.1"/>
        <choice copy="$cow1" name="cow2" />
        <choice copy="$cat1" name="cat2" credit="1" />
      </choiceInput>
    </answer></p>
    <feedback condition="$dog2"><p>Ruff2</p></feedback>
    <feedback condition="$cat2.submitted"><p>Meow2</p></feedback>
    <p>$ans1.creditAchieved $ans2.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: choose, name: ci1, text: dog, expect: {} }
    - { do: submit, name: ans1, expect: { shows: "[answer] Ruff1 [answer] 1 0" } }
    - { do: choose, name: ci2, text: dog, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] Ruff1 [answer] Ruff2 1 0.1" } }
    - { do: choose, name: ci2, text: cat, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] Ruff1 [answer] Meow2 1 1" } }
    - { do: choose, name: ci1, text: cat, expect: {} }
    - { do: submit, name: ans1, expect: { shows: "[answer] Meow1 [answer] Meow2 0.1 1" } }
    - { do: choose, name: ci2, text: cow, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] Meow1 [answer] 0.1 0" } }
expectedFailures:
    cells:
        ref: "#3755"
        reason: "a choice has no submitted, and a bare $choice no value"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-no-default-prop at "<feedback condition=\"$cat1\"><p>Meow1</p></feedback>"'
            - 'unexpected error cells-unknown-prop at "$dog1.submitted"'
            - 'unexpected error cells-no-default-prop at "<feedback condition=\"$dog2\"><p>Ruff2</p></feedback>"'
            - 'unexpected error cells-unknown-prop at "$cat2.submitted"'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
            - "after step 8 (submit): shows"
            - "after step 10 (submit): shows"
```

```yaml case
name: a choice copied into a shuffle among another input's choices is submitted there
variants: [1, 2]
doenetML: |
    <p><answer name="ans1"><choiceInput name="ci1"><choice name="cat1" credit="0.1">cat</choice><shuffle><choice credit="1" name="dog1">dog</choice><choice name="cow1">cow</choice></shuffle></choiceInput></answer></p>
    <feedback condition="$cow1"><p>Moo1</p></feedback>
    <p><answer name="ans2"><choiceInput name="ci2"><choice copy="$dog1" name="dog2" credit="0.1"/><shuffle><choice copy="$cow1" name="cow2"/><choice copy="$cat1" name="cat2" credit="1"/></shuffle></choiceInput></answer></p>
    <feedback condition="$cat2.submitted"><p>Meow2</p></feedback>
    <feedback condition="$cow2"><p>Moo2</p></feedback>
    <p>$ans1.creditAchieved $ans2.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: choose, name: ci1, text: cow, expect: {} }
    - { do: submit, name: ans1, expect: { shows: "[answer] Moo1 [answer] 0 0" } }
    - { do: choose, name: ci2, text: cat, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] Moo1 [answer] Meow2 0 1" } }
    - { do: choose, name: ci2, text: cow, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] Moo1 [answer] Moo2 0 0" } }
    - { do: choose, name: ci2, text: dog, expect: {} }
    - { do: submit, name: ans2, expect: { shows: "[answer] Moo1 [answer] 0 0.1" } }
expectedFailures:
    cells:
        ref: "#3694"
        reason: "a <shuffle> among the choices is an error, and there is no choice input; a choice has no submitted (#3755)"
        fails:
            - "after the load (variant 1): shows"
            - 'unexpected error cells-unsupported at "<answer name=\"ans1\"><choiceInput name=\"ci1\"><choice '
            - 'unexpected error cells-unsupported at "<answer name=\"ans2\"><choiceInput name=\"ci2\"><choice '
            - 'unexpected error cells-unknown-prop at "$cat2.submitted"'
            - 'after step 1 (choose) (variant 1): Error: "ci1" does not resolve: notFound'
            - "after the load (variant 2): shows"
            - 'after step 1 (choose) (variant 2): Error: "ci1" does not resolve: notFound'
```

## References and copies

### feedback.extend: an extend of a feedback shows and hides with its source

**Statement.** `<feedback extend="$fb"/>`, and `$fb` where content is shown, show the source's
content again, shown while the source is and hidden while it is (REFERENCES-1.9), through any chain
of extends, in a `<shuffle>` too. The same holds of an extend of the feedback an award defines
(`<feedback extend="$aw.feedback"/>`, `feedback.award-feedback`): hidden while the award gives
none. A shuffle holding such extends keeps its order as they show and hide, and an index into it,
`$sh[2]`, is always the item shown in that place.

```yaml case
name: an extend of a feedback follows its source
doenetML: |
    <booleanInput name="bi" />
    <feedback name="fb" condition="$bi"><p>fb</p></feedback>
    <feedback extend="$fb" name="fb2" />
    <div>$fb2</div>
    <p>end</p>
expect: { shows: "[false] end" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] fb fb fb end" } }
    - { do: setBoolean, name: bi, value: false, expect: { shows: "[false] end" } }
expectedFailures:
    cells:
        ref: "#3767"
        reason: "an extend or a copy of a feedback is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<feedback extend=\"$fb\" name=\"fb2\" />"'
            - "after step 1 (setBoolean): shows"
            - "after step 2 (setBoolean): shows"
```

```yaml case
name: extends of an award's feedback hide while the award gives none
doenetML: |
    <p><answer name="ans">
      <mathInput name="mi" />
      <award name="award1" feedbackText="good"><math>x</math></award>
      <award credit="0.5"><math>y</math></award>
    </answer></p>
    <feedback extend="$award1.feedback" name="f1" />
    <feedback extend="$f1" name="f2" />
    <feedback extend="$f2" name="f3" />
    <div>$f1</div>
    <div><shuffle><feedback extend="$f1" /></shuffle></div>
    <p>$ans.creditAchieved</p>
expect: { shows: "[answer] 0" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] good good good good good 1" } }
    - { do: reload, expect: { shows: "[answer] good good good good good 1" } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 0.5" } }
expectedFailures:
    cells:
        ref: "#3767"
        reason: "an extend or a copy of a feedback is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<feedback extend=\"$award1.feedback\" name=\"f1\" />"'
            - 'unexpected error cells-banned at "<feedback extend=\"$f1\" name=\"f2\" />"'
            - 'unexpected error cells-banned at "<feedback extend=\"$f2\" name=\"f3\" />"'
            - 'unexpected error cells-boxed-referent at "<shuffle><feedback extend=\"$f1\" /></shuffle>"'
            - "after step 2 (submit): shows"
            - "after step 3 (reload): shows"
            - "after step 5 (submit): shows"
```

```yaml case
name: an extend of an award's feedback is hidden, and its hidden is true, while the award gives none
doenetML: |
    <answer name="ans"><mathInput name="mi"/><award name="aw" feedbackText="good"><math>x</math></award></answer>
    <feedback extend="$aw.feedback" name="f"/>
    <p>$f.hidden</p>
expect: { shows: "[answer] true" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] good false" } }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] true" } }
expectedFailures:
    js:
        ref: "#4525"
        reason: "$f.hidden reads ＿ while the award gives none"
        fails:
            - "after the load: shows"
            - "after step 4 (submit): shows"
    cells:
        ref: "#3767"
        reason: "an extend or a copy of a feedback is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<feedback extend=\"$aw.feedback\" name=\"f\"/>"'
            - 'unexpected error cells-unknown-prop at "$f.hidden"'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```

```yaml case
name: a shuffle of extends of an award's feedback keeps its order, and its indices follow it
doenetML: |
    <p><answer name="ans">
      <mathInput name="mi" />
      <award name="award1" feedbackText="good"><math>x</math></award>
    </answer></p>
    <div><shuffle name="sh">
      <p>A</p>
      <feedback extend="$award1.feedback" />
      <p>B</p>
      <group><feedback extend="$award1.feedback" /></group>
      <p>C</p>
    </shuffle></div>
    <div><shuffle name="sh2" extend="$sh" /></div>
    <div>| $sh[1] | $sh[2] | $sh[3] | $sh[4] | $sh[5] |</div>
    <div>| $sh2[1] | $sh2[2] | $sh2[3] | $sh2[4] | $sh2[5] |</div>
expect: {}
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - do: submit
      name: ans
      expect: { shows: "[answer] «a»«b»«c»«d»«e» «a»«b»«c»«d»«e» | «a» | «b» | «c» | «d» | «e» | | «a» | «b» | «c» | «d» | «e» |" }
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: ans, expect: {} }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - do: submit
      name: ans
      expect: { shows: "[answer] «a»«b»«c»«d»«e» «a»«b»«c»«d»«e» | «a» | «b» | «c» | «d» | «e» | | «a» | «b» | «c» | «d» | «e» |" }
expectedFailures:
    cells:
        ref: "#3767"
        reason: "an extend or a copy of a feedback is refused"
        fails:
            - 'unexpected error cells-boxed-referent at "<shuffle name=\"sh\">\n  <p>A</p>\n  <feedback extend=\"$'
            - 'unexpected error cells-boxed-referent at "<shuffle name=\"sh2\" extend=\"$sh\" />"'
            - "after step 2 (submit): shows"
            - "after step 6 (submit): shows"
```

Each of `«a»` to `«e»` is one item shown, `A`, `B`, `C` or `good` (one of them a `<group>` holding
the extend); after the second submission of `x` they are the same as after the first, so the order
was kept while the feedbacks were hidden, and the indices into the shuffle and into its extend give
the same items.

### feedback.copy: a copy of a feedback is made again from what is written

**Statement.** `<feedback copy="$fb"/>` is the feedback written again (COPIES-1.1): it shows by its
own condition, read anew, or a `condition` written on the copy, which replaces the source's
(COPIES-1.9); a copy of a feedback with no condition is shown. A copy of an extend of an award's
feedback holds what that feedback was when copied (COPIES-2.1, COPIES-1.5): copied before the award
gave any, it stays hidden.

```yaml case
name: a copy reads its condition anew, or the one written on it
doenetML: |
    <booleanInput name="bi" />
    <feedback name="fb" condition="$bi"><p>fb</p></feedback>
    <feedback copy="$fb" />
    <feedback copy="$fb" condition="not $bi"><p>not</p></feedback>
    <feedback name="shown"><p>Shown</p></feedback>
    <feedback copy="$shown" />
expect: { shows: "[false] fb not Shown Shown" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] fb fb Shown Shown" } }
expectedFailures:
    cells:
        ref: "#3767, #3765"
        reason: "a copy of a feedback is refused, and a feedback with no condition too"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<feedback copy=\"$fb\" />"'
            - 'unexpected error cells-banned at "<feedback copy=\"$fb\" condition=\"not $bi\"><p>not</p></'
            - 'unexpected error cells-unsupported at "<feedback name=\"shown\"><p>Shown</p></feedback>"'
            - 'unexpected error cells-banned at "<feedback copy=\"$shown\" />"'
            - "after step 1 (setBoolean): shows"
```

```yaml case
name: a copy of an award's feedback holds what it was when copied
doenetML: |
    <p><answer name="ans">
      <mathInput name="mi" />
      <award name="award1" feedbackText="good"><math>x</math></award>
    </answer></p>
    <feedback extend="$award1.feedback" name="f1" />
    <feedback copy="$f1" name="f2" />
    <feedback copy="$f2" name="f3" />
    <p>end</p>
expect: { shows: "[answer] end" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] good end" } }
    - { do: reload, expect: { shows: "[answer] good end" } }
expectedFailures:
    js:
        ref: "#3768"
        reason: "after a reload, an extend of an award's feedback that is copied is hidden"
        fails:
            - "after step 3 (reload): shows"
    cells:
        ref: "#3767"
        reason: "an extend or a copy of a feedback is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<feedback extend=\"$award1.feedback\" name=\"f1\" />"'
            - 'unexpected error cells-banned at "<feedback copy=\"$f1\" name=\"f2\" />"'
            - 'unexpected error cells-banned at "<feedback copy=\"$f2\" name=\"f3\" />"'
            - "after step 2 (submit): shows"
            - "after step 3 (reload): shows"
```

## Feedback defined in awards and choices

### feedback.award-feedback: an award's `feedbackText` and codes are its feedback, shown while it is awarded

**Statement.** An award's feedback is its `feedbackText` and the text of each code its
`feedbackCodes` names (`feedback.codes`). While the award is awarded (at the last
submission), `$aw.feedbacks` shows them, each as a feedback, `$aw.feedback` shows the first, and
`$aw.numFeedbacks` counts them; while it isn't, it gives none: `$aw.feedbacks` shows nothing,
`$aw.numFeedbacks` is 0, and a bare `$aw.feedback` is missing, `＿` (REFERENCES-1.1), while
`<feedback extend="$aw.feedback"/>` is hidden (`feedback.extend`). An award of credit 0 that is
awarded gives its feedback too (ANSWERS-1.9). An award or a choice with both gives the texts of its codes first, in the order
`feedbackCodes` names them, then its `feedbackText` (decided on #3664).

```yaml case
name: an award's feedback while it is awarded, and none otherwise
doenetML: |
    <answer name="ans">
      <mathInput name="mi" />
      <award name="aw1" feedbackText="good job!">x</award>
      <award name="aw2" credit="0.5" feedbackText="Not quite">y</award>
    </answer>
    <div>$aw1.feedback | $aw2.feedbacks | $aw1.numFeedbacks $aw2.numFeedbacks</div>
expect: { shows: "[answer] ＿ | | 0 0" }
steps:
    - { do: typeMath, name: mi, value: y, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] ＿ | Not quite | 0 1" } }
    - { do: reload, expect: { shows: "[answer] ＿ | Not quite | 0 1" } }
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] good job! | | 1 0" } }
expectedFailures:
    cells:
        ref: "#2993"
        reason: "an award has no feedbacks, and a bare $aw.feedback with none is empty, not missing"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$aw2.feedbacks"'
            - "after step 2 (submit): shows"
            - "after step 3 (reload): shows"
            - "after step 5 (submit): shows"
```

```yaml case
name: an extend of each award's feedback shows the awarded award's
doenetML: |
    <p><answer name="ans">
      <mathInput name="mi" />
      <award name="award1" feedbackCodes="goodjob"><math>sin(pi x)</math></award>
      <award name="award2" credit="0.7" feedbackText="Close, but wrong trigonometric function"><math>cos(pi x)</math></award>
      <award name="award3" credit="0.3" feedbackText="You lost pi"><math>sin(x)</math></award>
    </answer></p>
    <p>Award 1 feedback:</p>
    <feedback extend="$award1.feedback" />
    <p>Award 2 feedback:</p>
    <feedback extend="$award2.feedback" />
    <p>Award 3 feedback:</p>
    <feedback extend="$award3.feedback" />
    <p>$ans.creditAchieved</p>
expect: { shows: "[answer] Award 1 feedback: Award 2 feedback: Award 3 feedback: 0" }
steps:
    - do: submit
      name: ans
      expect: { shows: "[answer] Award 1 feedback: Award 2 feedback: Award 3 feedback: 0" }
    - do: typeMath
      name: mi
      value: "\\sin(\\pi x)"
      expect: { shows: "[answer] Award 1 feedback: Award 2 feedback: Award 3 feedback: 0" }
    - do: submit
      name: ans
      expect: { shows: "[answer] Award 1 feedback: Good job! Award 2 feedback: Award 3 feedback: 1" }
    - do: typeMath
      name: mi
      value: "\\cos(\\pi x)"
      expect: { shows: "[answer] Award 1 feedback: Good job! Award 2 feedback: Award 3 feedback: 1" }
    - do: submit
      name: ans
      expect:
          shows: "[answer] Award 1 feedback: Award 2 feedback: Close, but wrong trigonometric function Award 3 feedback: 0.7"
    - { do: typeMath, name: mi, value: x, expect: {} }
    - do: submit
      name: ans
      expect: { shows: "[answer] Award 1 feedback: Award 2 feedback: Award 3 feedback: 0" }
    - { do: typeMath, name: mi, value: "\\sin(x)", expect: {} }
    - do: submit
      name: ans
      expect: { shows: "[answer] Award 1 feedback: Award 2 feedback: Award 3 feedback: You lost pi 0.3" }
expectedFailures:
    cells:
        ref: "#3767"
        reason: "an extend or a copy of a feedback is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-banned at "<feedback extend=\"$award1.feedback\" />"'
            - 'unexpected error cells-banned at "<feedback extend=\"$award2.feedback\" />"'
            - 'unexpected error cells-banned at "<feedback extend=\"$award3.feedback\" />"'
            - "after step 1 (submit): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (submit): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (submit): shows"
            - "after step 7 (submit): shows"
            - "after step 9 (submit): shows"
```

```yaml case
name: an awarded award of credit 0 gives its feedback
doenetML: |
    <answer name="ans" symbolicEquality>
      <mathInput name="mi" />
      <award>1/2</award>
      <award name="nf" credit="0" feedbackText="Simplify further.">4/8</award>
    </answer>
    <div>$nf.feedbacks</div>
    <p>$ans.creditAchieved $nf</p>
expect: { shows: "[answer] 0 false" }
steps:
    - { do: typeMath, name: mi, value: 4/8, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Simplify further. 0 true" } }
    - { do: typeMath, name: mi, value: 1/2, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] 1 false" } }
expectedFailures:
    cells:
        ref: "#2993, #3718"
        reason: "an award has no feedbacks, and one of credit 0 isn't awarded"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$nf.feedbacks"'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```

```yaml case
name: the texts of the codes come first, then the feedbackText
doenetML: |
    <answer name="ans">
      <mathInput name="mi" />
      <award name="aw" feedbackText="Nice." feedbackCodes="goodJob"><math>x</math></award>
    </answer>
    <answer name="c">
      <choice name="ch" credit="1" feedbackText="Nice." feedbackCodes="goodJob">yes</choice>
      <choice>no</choice>
    </answer>
    <div>$aw.feedbacks | $aw.feedback | $c.feedbacks</div>
expect: { shows: "[answer] [answer] | ＿ |" }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: ans, expect: {} }
    - { do: choose, name: c, text: "yes", expect: {} }
    - { do: submit, name: c, expect: { shows: "[answer] [answer] Good job!Nice. | Good job! | Good job!Nice." } }
expectedFailures:
    cells:
        ref: "#2993"
        reason: "feedbackText and feedbackCodes on a choice are unsupported attributes, and an award or an answer has no feedbacks"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<choice name=\"ch\" credit=\"1\" feedbackText=\"Nice.\" '
            - 'unexpected error cells-unknown-prop at "$aw.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$c.feedbacks"'
            - "after step 4 (submit): shows"
```

### feedback.answer-feedbacks: `$ans.feedbacks` is the feedback of what was awarded at the last submission

**Statement.** `$ans.feedbacks` shows the feedback of every award (or choice,
`feedback.choice-feedback`) awarded at the last submission, in the order the awards are written,
each as a feedback, and `$ans.numFeedbacks` counts them: none before the first submission, and with
`numAwardsCredited`, those of each award credited. An entry is reached by an index,
`$ans.feedbacks[1]`, missing while there is none (PROPERTIES-1.5).

```yaml case
name: the answer's feedbacks follow the award awarded
doenetML: |
    <answer name="ans">
      <mathInput name="mi" />
      <award feedbackCodes="goodjob"><math>sin(pi x)</math></award>
      <award credit="0.7" feedbackText="Close"><math>cos(pi x)</math></award>
      <award credit="0.3"><math>sin(x)</math></award>
    </answer>
    <div>all: $ans.feedbacks | n: $ans.numFeedbacks | first: $ans.feedbacks[1]</div>
expect: { shows: "[answer] all: | n: 0 | first: ＿" }
steps:
    - { do: typeMath, name: mi, value: "\\sin(\\pi x)", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] all: Good job! | n: 1 | first: Good job!" } }
    - { do: typeMath, name: mi, value: "\\cos(\\pi x)", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] all: Close | n: 1 | first: Close" } }
    - { do: reload, expect: { shows: "[answer] all: Close | n: 1 | first: Close" } }
    - { do: typeMath, name: mi, value: "\\sin(x)", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] all: | n: 0 | first: ＿" } }
expectedFailures:
    cells:
        ref: "#2991"
        reason: "an answer has no feedbacks"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$ans.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$ans.feedbacks[1]"'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
            - "after step 5 (reload): shows"
            - "after step 7 (submit): shows"
```

```yaml case
name: with numAwardsCredited, the feedback of each award credited
doenetML: |
    <answer name="ans" numAwardsCredited="2">
      <mathInput name="mi" />
      <award credit="0.4" feedbackText="A"><when>$mi > 1</when></award>
      <award credit="0.6" feedbackText="B"><when>$mi > 2</when></award>
      <award credit="0" feedbackText="C"><when>$mi > 3</when></award>
    </answer>
    <div>all: $ans.feedbacks | n: $ans.numFeedbacks | $ans.creditAchieved</div>
expect: { shows: "[answer] all: | n: 0 | 0" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] all: A B | n: 2 | 1" } }
    - { do: typeMath, name: mi, value: "1.5", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] all: A | n: 1 | 0.4" } }
expectedFailures:
    cells:
        ref: "#2991"
        reason: "an answer has no feedbacks"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$ans.feedbacks"'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```

### feedback.codes: `feedbackCodes` names texts given by `<feedbackDefinition>`s or built in

**Statement.** `feedbackCodes` on an award or a choice is a list of codes, separated by spaces, each
naming a text, in any case (`goodJob`, `GOODJOB`, `goodjob`). A `<feedbackDefinition code text>`
gives a code its text, written anywhere in the document, in a `<setup>` or not; four codes are
built in: `goodJob` ("Good job!"), `numericalError` ("Credit reduced because numbers in your answer
weren't quite right.  Did you round too much?"), `oneSignError` ("Credit reduced because it
appears that you made a sign error.") and `twoSignErrors` ("Credit reduced because it appears that
you made two sign errors."). A code takes the text of the definition nearest around the award or
choice: one in a section (or its `<setup>`) wins inside that section over one in the document, and
one in the document over a built-in code; a sibling section doesn't see it. A code that names no
text gives none, and is a warning at `feedbackCodes`: it does nothing (DIAGNOSTICS-2.1).

```yaml case
name: codes defined in the document, in a setup or not, in any case
doenetML: |
    <setup>
      <feedbackDefinition code="wrongTrig" text="Close, but wrong trigonometric function" />
    </setup>
    <feedbackDefinition code="lostPI" text="You lost pi" />
    <answer name="ans">
      <mathInput name="mi" />
      <award name="award1" feedbackCodes="goodJob"><math>sin(pi x)</math></award>
      <award name="award2" credit="0.7" feedbackCodes="wrongTRIG"><math>cos(pi x)</math></award>
      <award name="award3" credit="0.3" feedbackCodes="lostpi"><math>sin(x)</math></award>
    </answer>
    <div>$award1.feedbacks $award2.feedbacks $award3.feedbacks</div>
expect: { shows: "[answer]" }
steps:
    - { do: typeMath, name: mi, value: "\\sin(\\pi x)", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Good job!" } }
    - { do: typeMath, name: mi, value: "\\cos(\\pi x)", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] Close, but wrong trigonometric function" } }
    - { do: typeMath, name: mi, value: "\\sin(x)", expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] You lost pi" } }
expectedFailures:
    cells:
        ref: "#2993"
        reason: "an award has no feedbacks"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$award1.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$award2.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$award3.feedbacks"'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
```

```yaml case
name: the text of each code the award names, built in or defined
doenetML: |
    <setup><feedbackDefinition code="lostPI" text="You lost pi" /></setup>
    <answer name="a1"><mathInput name="m1" /><award name="w1" feedbackCodes="GOODJOB numericalerror">x</award></answer>
    <answer name="a2"><mathInput name="m2" /><award name="w2" feedbackCodes="oneSignError twoSignErrors">x</award></answer>
    <answer name="a3"><mathInput name="m3" /><award name="w3" feedbackCodes="LostPi">x</award></answer>
    <div>$w1.feedbacks | $w2.feedbacks | $w3.feedbacks</div>
expect: { shows: "[answer] [answer] [answer] | |" }
steps:
    - { do: typeMath, name: m1, value: x, expect: {} }
    - do: submit
      name: a1
      expect:
          shows: "[answer] [answer] [answer] Good job! Credit reduced because numbers in your answer weren't quite right.  Did you round too much? | |"
    - { do: typeMath, name: m2, value: x, expect: {} }
    - { do: submit, name: a2, expect: {} }
    - { do: typeMath, name: m3, value: x, expect: {} }
    - do: submit
      name: a3
      expect:
          shows: "[answer] [answer] [answer] Good job! Credit reduced because numbers in your answer weren't quite right.  Did you round too much? | Credit reduced because it appears that you made a sign error. Credit reduced because it appears that you made two sign errors. | You lost pi"
expectedFailures:
    cells:
        ref: "#2993"
        reason: "an award has no feedbacks"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$w1.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$w2.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$w3.feedbacks"'
            - "after step 2 (submit): shows"
            - "after step 6 (submit): shows"
```

```yaml case
name: the nearest definition wins, and a sibling section doesn't see it
doenetML: |
    <setup>
      <feedbackDefinition code="wrongTrig" text="typo here" />
      <feedbackDefinition code="goodJob" text="Well done" />
    </setup>
    <section>
      <setup><feedbackDefinition code="wrongTrig" text="Close" /></setup>
      <answer name="a1"><mathInput name="m1" /><award name="w1" feedbackCodes="wrongtrig">x</award></answer>
    </section>
    <section>
      <answer name="a2"><mathInput name="m2" /><award name="w2" feedbackCodes="wrongTrig goodjob">x</award></answer>
    </section>
    <div>$w1.feedbacks | $w2.feedbacks</div>
expect: { shows: "[answer] [answer] |" }
steps:
    - { do: typeMath, name: m1, value: x, expect: {} }
    - { do: submit, name: a1, expect: { shows: "[answer] [answer] Close |" } }
    - { do: typeMath, name: m2, value: x, expect: {} }
    - { do: submit, name: a2, expect: { shows: "[answer] [answer] Close | typo here Well done" } }
expectedFailures:
    cells:
        ref: "#2993"
        reason: "an award has no feedbacks"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$w1.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$w2.feedbacks"'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```

```yaml case
name: a code naming no text gives none, and is a warning
doenetML: |
    <setup><feedbackDefinition code="lostPI" text="You lost pi" /></setup>
    <answer name="ans">
      <mathInput name="mi" />
      <award name="aw" feedbackCodes="lostpiBAD goodJob"><math>x</math></award>
    </answer>
    <div>$aw.feedbacks | $aw.numFeedbacks</div>
expect:
    shows: "[answer] | 0"
    diagnostics:
        - { level: warning, marks: 'feedbackCodes="lostpiBAD goodJob"' }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - do: submit
      name: ans
      expect:
          shows: "[answer] Good job! | 1"
          diagnostics:
              - { level: warning, marks: 'feedbackCodes="lostpiBAD goodJob"' }
expectedFailures:
    js:
        ref: "#3769"
        reason: "a code naming no text gets no warning"
        fails:
            - 'after the load: no warning at "feedbackCodes=\"lostpiBAD goodJob\""'
            - 'after step 2 (submit): no warning at "feedbackCodes=\"lostpiBAD goodJob\""'
    cells:
        ref: "#3769, #2993"
        reason: "a code naming no text gets no warning, and an award has no feedbacks"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "feedbackCodes=\"lostpiBAD goodJob\""'
            - 'unexpected error cells-unknown-prop at "$aw.feedbacks"'
            - "after step 2 (submit): shows"
            - 'after step 2 (submit): no warning at "feedbackCodes=\"lostpiBAD goodJob\""'
```

```yaml case
name: an awarded award whose only code names no text gives no feedback, and an extend of its feedback is hidden
doenetML: |
    <answer name="ans"><mathInput name="mi"/><award name="aw" credit="0.7" feedbackCodes="noSuchCode"><math>x</math></award></answer>
    <feedback extend="$aw.feedback" name="f"/>
    <p>$aw.numFeedbacks $ans.numFeedbacks $ans.creditAchieved</p>
expect: { shows: "[answer] 0 0 0", diagnostics: [{ level: warning, marks: 'feedbackCodes="noSuchCode"' }] }
steps:
    - { do: typeMath, name: mi, value: x, expect: { diagnostics: [{ level: warning, marks: 'feedbackCodes="noSuchCode"' }] } }
    - { do: submit, name: ans, expect: { shows: "[answer] 0 0 0.7", diagnostics: [{ level: warning, marks: 'feedbackCodes="noSuchCode"' }] } }
expectedFailures:
    js:
        ref: "#3769"
        reason: "a code naming no text gets no warning"
        fails:
            - 'no warning at "feedbackCodes=\"noSuchCode\""'
    cells:
        ref: "#3767"
        reason: "an extend of a feedback is refused, and a code naming no text gets no warning (#3769)"
        fails:
            - "after the load: shows"
            - 'no warning at "feedbackCodes=\"noSuchCode\""'
            - 'unexpected error cells-banned at "<feedback extend=\"$aw.feedback\" name=\"f\"/>"'
            - "after step 2 (submit): shows"
```

### feedback.choice-feedback: a submitted choice's `feedbackText` and codes are the answer's feedback

**Statement.** A `<choice>`'s `feedbackText` and the texts its `feedbackCodes` name
(`feedback.codes`) are its feedback. While the choice is submitted, its answer's `$ans.feedbacks`
and its choice input's `$ci.feedbacks` show them, and `numFeedbacks` counts them, whatever the
choice's credit, a negative credit included; a choice submitted with none gives none.

```yaml case
name: the submitted choice's feedback, from its text or its codes
doenetML: |
    <setup>
      <feedbackDefinition code="catSays" text="Meow" />
      <feedbackDefinition code="dogSays" text="Woof" />
    </setup>
    <section>
      <feedbackDefinition code="dogAlsoSays" text="Grrr" />
      <answer name="ans">
        <choiceInput shuffleOrder name="ci">
          <choice feedbackCodes="catsays" credit="0.5">cat</choice>
          <choice feedbackCodes="DogSays dogalsosays" credit="1">dog</choice>
          <choice feedbackText="eek">mouse</choice>
          <choice>monkey</choice>
        </choiceInput>
      </answer>
      <div>ans: $ans.feedbacks | ci: $ci.feedbacks | $ans.numFeedbacks $ci.numFeedbacks | $ans.creditAchieved</div>
    </section>
expect: { shows: "[answer] ans: | ci: | 0 0 | 0" }
steps:
    - { do: choose, name: ci, text: dog, expect: { shows: "[answer] ans: | ci: | 0 0 | 0" } }
    - { do: submit, name: ans, expect: { shows: "[answer] ans: Woof Grrr | ci: Woof Grrr | 2 2 | 1" } }
    - do: choose
      name: ci
      text: cat
      expect: { shows: "[answer] ans: Woof Grrr | ci: Woof Grrr | 2 2 | 1" }
    - { do: submit, name: ans, expect: { shows: "[answer] ans: Meow | ci: Meow | 1 1 | 0.5" } }
    - { do: choose, name: ci, text: mouse, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] ans: eek | ci: eek | 1 1 | 0" } }
    - { do: choose, name: ci, text: monkey, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] ans: | ci: | 0 0 | 0" } }
expectedFailures:
    cells:
        ref: "#2993 #2991 #2995"
        reason: "a choice has no feedbackText or feedbackCodes, and an answer and a choice input no feedbacks"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<choice feedbackCodes=\"catsays\" credit=\"0.5\">cat</'
            - 'unexpected error cells-unsupported-attribute at "<choice feedbackCodes=\"DogSays dogalsosays\" credit=\"1\">'
            - 'unexpected error cells-unsupported-attribute at "<choice feedbackText=\"eek\">mouse</choice>"'
            - 'unexpected error cells-unknown-prop at "$ans.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$ci.feedbacks"'
            - 'unexpected error cells-unknown-prop at "$ci.numFeedbacks"'
            - "after step 1 (choose): shows"
            - "after step 2 (submit): shows"
            - "after step 3 (choose): shows"
            - "after step 4 (submit): shows"
            - "after step 6 (submit): shows"
            - "after step 8 (submit): shows"
```

```yaml case
name: a choice of negative credit shows its feedback when submitted
doenetML: |
    <answer name="ans">
      <choiceInput name="ci">
        <choice feedbackText="meow" credit="0.5">cat</choice>
        <choice feedbackText="grr" credit="-1">dog</choice>
      </choiceInput>
    </answer>
    <div>$ans.feedbacks | $ans.creditAchieved</div>
expect: { shows: "[answer] | 0" }
steps:
    - { do: choose, name: ci, text: cat, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] meow | 0.5" } }
    - { do: choose, name: ci, text: dog, expect: {} }
    - { do: submit, name: ans, expect: { shows: "[answer] grr | 0" } }
expectedFailures:
    cells:
        ref: "#2993, #2991"
        reason: "a choice has no feedbackText, and an answer no feedbacks"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<choice feedbackText=\"meow\" credit=\"0.5\">cat</choice>"'
            - 'unexpected error cells-unsupported-attribute at "<choice feedbackText=\"grr\" credit=\"-1\">dog</choice>"'
            - 'unexpected error cells-unknown-prop at "$ans.feedbacks"'
            - "after step 2 (submit): shows"
            - "after step 4 (submit): shows"
```
