# `<matching>`

What a `<matching>` does, with its parts `<match>`, `<premise>` and `<response>`: what the answer key
is, how the items are ordered, what the reader does, how a submission is graded, what is saved, its
properties and its warnings. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `matching.key`, and under it the cases that check it, run on the JavaScript core and
the cells core. A `<match>`, a `<premise>` and a `<response>` are part of a matching, and are stated
here.

What the principles state of something a reader answers holds of a matching, graded as one answer:

- its credit is the credit of its last submission, not a live grade (ANSWERS-1.1), and a submission
  with nothing matched earns none (ANSWERS-1.9); in a container with section-wide check work it is
  one of the answers its button submits, weighted by its `weight`;
- `maxNumAttempts` and `disableAfterCorrect` stop submission as they do an answer's (ANSWERS-1.4);
- the order the items are shown in is a selection, made once from the variant (CHOICES-1.1), the
  same in the same variant (CHOICES-1.6);
- a reload restores the reader's matches and the last submission (SAVING-2.1), keyed by what is
  written (SAVING-2.3);
- it is named for a screen reader by its `<label>` or `<shortDescription>`, and one with neither is
  reported (DIAGNOSTICS-1.3).

No step of a case matches a premise to a response yet (the format feature
`a step for <matching>`), so the cases check what holds before the reader matches anything: the
properties, the order, a submission with nothing matched, and the warnings. A result reads as the
principle cases do, from a paragraph showing the matching's properties: `shows` doesn't read the
matching itself alike on the two cores.

## The answer key

### matching.key: a `<match>` pairs its premises with its response, and `matches` names a premise's responses

**Statement.** A `<matching>` holds `<premise>`s, the items the reader matches, and `<response>`s,
what they are matched to. Its answer key is written in either of two ways, which may be mixed:

- a `<match>` holding premises and one response: each of its premises is correctly matched to that
  response (many to one). A premise or a response belongs to the match it is written in, however it
  got there: written directly, or made by a `<repeat>`, a `<group>`, a `<conditionalContent>` or a
  reference inside it. A premise or a response written outside every match is in no match, even an
  extend of one that is inside a match;
- a premise's `matches`, which names its correct responses (`matches="$jack $heart"`).

A response that is no premise's correct response is a distractor, and so is one in a `<match>` with
no premise. A premise with no correct response, written outside every match, in a `<match>` with no
response, or whose only correct response is hidden, is a distractor premise: it is right when it is
left unmatched. A hidden premise or response takes no part: it isn't shown, and isn't matched or
graded. `$m.numPremises` and
`$m.numResponses` count the premises and the responses written, a hidden one too, as a list counts a
hidden entry (LISTS-1.5).

```yaml case
name: the premises and responses of matches and loose ones are counted
doenetML: |
    <matching name="m" shuffleOrder="false">
        <label>Match each event with its year</label>
        <match><premise>Louisiana Purchase</premise><response>1803</response></match>
        <match><premise>Battle of Gettysburg</premise><premise>Pickett's Charge</premise><response>1863</response></match>
        <match><response>1776</response></match>
        <premise>The Moon landing</premise>
    </matching>
    <p name="p">$m.numPremises $m.numResponses</p>
expect: { showsOf: [{ name: p, shows: "4 3" }] }
```

```yaml case
name: numPremises and numResponses count hidden items
principle: LISTS-1.5
doenetML: |
    <matching name="m"><label>a</label><match><premise>p</premise><response>r</response></match><match><premise hide>q</premise><response hide>s</response></match></matching>
    <p name="p">$m.numPremises $m.numResponses</p>
expect: { showsOf: [{ name: p, shows: "2 2" }] }
```

## The order

### matching.order: the premises and the responses are each shuffled per variant, unless `shuffleOrder` is false

**Statement.** The premises are shown in an order drawn from the variant, and the responses in
another (CHOICES-1.1): the same in the same variant and at a reload (CHOICES-1.6, SAVING-2.1). With
`shuffleOrder="false"` both are shown in the order written. `$m.premiseOrder` and
`$m.responseOrder` are the orders shown, each item by its place in the order written, from 1.

```yaml case
name: the orders are drawn from the variant, the same at a reload
doenetML: |
    <matching name="m">
        <label>Match</label>
        <match><premise>a</premise><response>1</response></match>
        <match><premise>b</premise><response>2</response></match>
        <match><premise>c</premise><response>3</response></match>
        <match><premise>d</premise><response>4</response></match>
    </matching>
    <p name="p">$m.premiseOrder|$m.responseOrder</p>
expect: { showsOf: [{ name: p, shows: "«o»" }] }
steps:
    - { do: reload, expect: { showsOf: [{ name: p, shows: "«o»" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠o»" }] } }
```

```yaml case
name: among millions of unique variants each variant has its own orders, and a number past the thousand a document has goes around them
# six premises beside one with a select of two, and six responses: 7! x 6! x 2 = 7,257,600 combinations
principle: [CHOICES-2.11, variantControl.number-asked]
doenetML: |
    <variantControl numVariants="1000"/>
    <matching name="m">
        <label>Match each</label>
        <match><premise>a</premise><response>1</response></match><match><premise>b</premise><response>2</response></match><match><premise>c</premise><response>3</response></match>
        <match><premise>d</premise><response>4</response></match><match><premise>e</premise><response>5</response></match><match><premise>f</premise><response>6</response></match>
        <premise><select type="number">7 8</select></premise>
    </matching>
    <p name="p">$m.premiseOrder|$m.responseOrder</p>
variants: [1]
expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 1000, expect: { variant: 1000, showsOf: [{ name: p, shows: "«≠a»" }] } }
    - { do: load, variant: 1001, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

## What the reader does

### matching.reader: the reader matches each premise to one response, or to several with `allowMultipleMatches`

**Statement.** The reader matches a premise to a response, by dragging it onto the response or with
the controls on the premise. By default a premise is matched to at most one response: matching it
to another moves it there. With `allowMultipleMatches`, a premise may be matched to any of the
responses, each added or removed on its own. The reader can unmatch a premise, and **Reset**
clears every match. A `disabled` or `fixed` matching takes no change.
`$m.currentResponses` is, for each premise in the order written, the responses it is matched to now,
each by its place in the order written.

No case checks this yet (`a step for <matching>`).

## Grading

### matching.credit: each premise earns an equal share, the overlap of its matches with its correct responses

**Statement.** A submission is graded by premise, each shown premise earning an equal share of the
credit: the number of responses that are both matched to it and correct for it, divided by the
number that are either. With one match per premise, this is right or wrong. A distractor premise
earns its share when it is left unmatched, once anything is matched: a submission with nothing
matched earns no credit, even when some premises are distractors (ANSWERS-1.9). With
`matchPartial="false"`, the credit is 1 when every premise is right, and 0 otherwise; `matchPartial`
is true unless written. The credit is that of the last submission (ANSWERS-1.1), and a reload keeps
it (SAVING-2.1). A submission of a `fixed` matching is refused. In a container with section-wide
check work, the matching is one of the answers
its button submits, weighted by its `weight`.

```yaml case
name: nothing matched earns no credit, even with a distractor premise; it is weighted in its section
doenetML: |
    <section name="s" sectionWideCheckWork>
        <matching name="m" weight="2">
            <label>Match</label>
            <match><premise>a</premise><response>1</response></match>
            <match><premise>b</premise><response>2</response></match>
            <premise>c</premise>
        </matching>
        <answer name="a"><mathInput prefill="1"/><award>1</award></answer>
    </section>
    <p name="p">$m.creditAchieved $m.numSubmissions $m.responseHasBeenSubmitted|$s.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0 0 false|0" }] }
steps:
    - { do: submit, name: s, expect: { showsOf: [{ name: p, shows: "0 1 true|0.333" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "0 1 true|0.333" }] } }
```

```yaml case
name: a submission of a fixed matching is refused
principle: INHERITANCE-1.1
doenetML: |
    <matching name="m" fixed><label>a</label><match><premise>p</premise><response>r</response></match></matching>
    <matching name="free"><label>a</label><match><premise>p</premise><response>r</response></match></matching>
    <p name="p">$m.numSubmissions $free.numSubmissions</p>
expect: { showsOf: [{ name: p, shows: "0 0" }] }
steps:
    - { do: submit, name: m, expect: { showsOf: [{ name: p, shows: "0 0" }] } }
    - { do: submit, name: free, expect: { showsOf: [{ name: p, shows: "0 1" }] } }
```

### matching.feedback: with `showItemFeedback`, a matched premise that isn't right is marked after a check

**Statement.** With `showItemFeedback`, after a submission each matched premise whose share is
below 1 is marked "Check this item", without saying where it goes. A premise left unmatched is
never marked. Any change to the matches clears every mark. Marks show only while `showCorrectness`
is true and `handGraded` is false.

No case checks this yet: no step matches (`a step for <matching>`), and the marks are drawn in
nothing `renders` describes (`a renders field`).

## What is saved

### matching.saving: the matches and the last submission are saved by the order written, and survive the shuffle

**Statement.** A reload restores the reader's matches and the last submission (SAVING-2.1). They
are saved by the order the items are written in, so they are restored to the same items in any
variant, whatever order the items are shown in there (SAVING-2.3). `$m.submittedResponses` is, for
each premise in the order written, the responses it was matched to at the last submission, each by
its place in the order written, as `$m.currentResponses` is now; it stays while the matches change.

No case checks this yet beyond a submission with nothing matched (`matching.credit`): no step
matches (`a step for <matching>`).

## Properties

### matching.properties: the counts, the orders, the credit, and the attributes as written or their defaults

**Statement.** Beside `numPremises` and `numResponses` (matching.key), `premiseOrder` and
`responseOrder` (matching.order), and `currentResponses` and `submittedResponses` (matching.reader,
matching.saving), a matching has `creditAchieved`, `numSubmissions`, `numSubmittedResponses` and
`responseHasBeenSubmitted`, as an answer does. `premisesLabel` and `responsesLabel` are the headings
of the two columns, `Items` and `Matches` unless written. `matchPartial` is `true` unless written,
and `allowMultipleMatches` and `showItemFeedback` `false`. `label` is its `<label>`.

```yaml case
name: the properties of a matching, written and by default
doenetML: |
    <matching name="m" shuffleOrder="false">
        <label>Match</label>
        <match><premise>a</premise><response>1</response></match>
        <match><premise>b</premise><response>2</response></match>
        <response>3</response>
    </matching>
    <matching name="w" shuffleOrder="false" premisesLabel="Events" responsesLabel="Years" matchPartial="false" allowMultipleMatches showItemFeedback>
        <shortDescription>Dates</shortDescription>
        <match><premise>a</premise><response>1</response></match>
        <match><premise>b</premise><response>2</response></match>
    </matching>
    <p name="p">$m.premiseOrder|$m.responseOrder|$m.premisesLabel $m.responsesLabel|$m.matchPartial $m.allowMultipleMatches $m.showItemFeedback|$m.creditAchieved $m.numSubmissions|$m.label</p>
    <p name="q">$w.premisesLabel $w.responsesLabel|$w.matchPartial $w.allowMultipleMatches $w.showItemFeedback</p>
expect:
    showsOf:
        - { name: p, shows: "1, 2|1, 2, 3|Items Matches|true false false|0 0|Match" }
        - { name: q, shows: "Events Years|false true true" }
```

```yaml case
name: numSubmittedResponses is 0 before a submission, and then a response for each premise
doenetML: |
    <matching name="m"><label>a</label><match><premise>p</premise><response>r</response></match></matching><p name="p">$m.numSubmittedResponses</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: submit, name: m, expect: { showsOf: [{ name: p, shows: "1" }] } }
expectedFailures:
    cells:
        ref: "#5245"
        reason: "no property numSubmittedResponses"
        fails:
            - "after the load: p shows"
            - "after step 1 (submit): p shows"
            - 'unexpected error doenet-e0106 at "$m.numSubmittedResponses"'
```

## Warnings

### matching.diagnostics: a matching with nothing to match, and a key part of which is ignored, are warnings; a `matches` that names no response is an error

**Statement.** A premise whose `matches` names something that is no response of its matching is an
error at `matches` (DIAGNOSTICS-2.8): that reference is ignored. Each of these is a warning
(DIAGNOSTICS-2.1), at the text that causes it (DIAGNOSTICS-2.4):

- a matching with no premise, or with no response, at the matching;
- a matching whose every premise is hidden, at the matching, since nothing is left to match; an info at load
  where a value that can change hides them (DIAGNOSTICS-2.9);
- a `matches` that names several responses in a matching without `allowMultipleMatches`, at
  `matches`: only the first is kept, and the others are ignored;
- a `<match>` with more than one response, at the match: the first is the match for its premises,
  and the rest are distractors;
- a `<match>` inside another `<match>`, at the inner one: its premises and response go together,
  apart from the outer one's.

```yaml case
name: a matching with no premise, or with no response, is a warning at the matching
doenetML: |
    <matching><label>x</label><response>a</response></matching>
    <matching><label>y</label><premise>a</premise></matching>
expect:
    diagnostics:
        - { level: warning, marks: "<matching><label>x</label><response>a</response></matching>", code: doenet-w0242 }
        - { level: warning, marks: "<matching><label>y</label><premise>a</premise></matching>", code: doenet-w0228 }
```

```yaml case
name: a match with more than one response, or inside another match, is a warning at that match
doenetML: |
    <matching><label>a</label><match><premise>a</premise><response>1</response><response>2</response></match></matching>
    <matching><label>b</label><match><premise>p1</premise><response>r1</response><match><premise>p2</premise><response>r2</response></match></match></matching>
expect:
    diagnostics:
        - { level: warning, marks: "<match><premise>a</premise><response>1</response><response>2</response></match>", code: doenet-w0231 }
        - { level: warning, marks: "<match><premise>p2</premise><response>r2</response></match>", code: doenet-w0240 }
```

```yaml case
name: a premise's matches naming something that is no response of its matching is an error at it, and several responses without allowMultipleMatches a warning
doenetML: |
    <math name="x">x</math>
    <matching name="m"><label>a</label><premise matches="$x">p</premise><premise matches="$r1 $r2">q</premise><response name="r1">r</response><response name="r2">s</response></matching>
    <matching allowMultipleMatches><label>b</label><premise matches="$q1 $q2">q</premise><response name="q1">r</response><response name="q2">s</response></matching>
expect: { diagnostics: [{ level: error, marks: 'matches="$x"' }, { level: warning, marks: 'matches="$r1 $r2"' }] }
expectedFailures:
    js:
        ref: "#5234, #5243"
        reason: "each is a warning, at the premise"
        fails:
            - 'after the load: no error at "matches=\"$x\""'
            - 'after the load: no warning at "matches=\"$r1 $r2\""'
            - 'after the load: unexpected warning doenet-w0229 at "<premise matches=\"$x\">p</premise>"'
            - 'after the load: unexpected warning doenet-w0230 at "<premise matches=\"$r1 $r2\">q</premise>"'
    cells:
        ref: "#4909, #5234"
        reason: "each is a warning, at the whole matching"
        fails:
            - 'after the load: no error at "matches=\"$x\""'
            - 'after the load: no warning at "matches=\"$r1 $r2\""'
            - 'after the load: unexpected warning doenet-w0229 at "<matching name=\"m\"><label>a</label><premise matches=\"$x\">p</premise><premise matches=\"$r1 $r2\">q</premise><response name=\"r1\">r</response><response name=\"r2\">s</response></matching>"'
            - 'after the load: unexpected warning doenet-w0230 at "<matching name=\"m\"><label>a</label><premise matches=\"$x\">p</premise><premise matches=\"$r1 $r2\">q</premise><response name=\"r1\">r</response><response name=\"r2\">s</response></matching>"'
```

```yaml case
name: a matching whose every premise is hidden is a warning at it, and one that an input hides an info at load
principle: [matching.diagnostics, DIAGNOSTICS-2.1, DIAGNOSTICS-2.9]
doenetML: |
    <matching name="m"><label>x</label><premise hide>a</premise><response>1</response></matching>
    <booleanInput name="b"/><matching name="n"><label>y</label><premise hide="$b">a</premise><response>1</response></matching>
expect: { diagnostics: [{ level: warning, marks: '<matching name="m"><label>x</label><premise hide>a</premise><response>1</response></matching>' }, { level: info, marks: '<matching name="n"><label>y</label><premise hide="$b">a</premise><response>1</response></matching>' }] }
expectedFailures:
    js:
        ref: "#5869"
        reason: "no info at load"
        fails:
            - 'after the load: no info at "<matching name=\"n\"><label>y</label><premise hide=\"$b\">a</premise><response>1</response></matching>"'
    cells:
        ref: "#5869"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "<matching name=\"m\"><label>x</label><premise hide>a</premise><response>1</response></matching>"'
            - 'after the load: no info at "<matching name=\"n\"><label>y</label><premise hide=\"$b\">a</premise><response>1</response></matching>"'
```

## References to it

### matching.reference: a bare reference to a matching is the matching again

**Statement.** `$m` shows the matching again, linked to the one it names, as a reference to any
component that isn't read as a value does (REFERENCES-1.3): what the reader does in one is done in the
other. The same holds of a `<cardSort>` and a `<parsons>`. What each draws isn't read by `shows` alike
on the two cores, so the case checks that there is no diagnostic.

```yaml case
name: a bare reference to a matching, a card sort or a Parsons problem is the widget again, with no diagnostic
principle: REFERENCES-1.3
doenetML: |
    <matching name="m"><label>a</label><match><premise>p</premise><response>r</response></match></matching>
    <cardSort name="c"><label>b</label><pile><card>p</card><card>q</card></pile></cardSort>
    <parsons name="q"><label>c</label><block>d</block><block>e</block></parsons>
    <section name="s">$m $c $q</section>
expect: { diagnostics: [] }
```

## Open items

- **Every premise hidden**: not stated. The JavaScript core warns (`w0241`), the cells core doesn't.
  A diagnostic that depends on a value (`hide` may be one) would be an info at load
  (DIAGNOSTICS-2.9).
- **What `shows` reads of the matching itself**: not stated. The JavaScript core reads its label and
  its items in the order written, the cells core its premises in the order shown, then its
  responses, without the label.
- **The record a host receives at a submission** (each response's text, or the letter of a response
  with no text): not checked; `the "submitted" event`.
- **What the page's markup names the items by** (their displayed place, and a random id for an
  unnamed item): not checked; no case reads the markup (`an element's id in the page's markup`).
