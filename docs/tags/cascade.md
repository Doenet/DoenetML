# `<cascade>`

What a `<cascade>` does: it shows its children one step at a time, the next once the reader has
completed the one before. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `cascade.steps`,
and under it the cases that check it, run on the JavaScript core and the cells core.

What a cascade shares with other tags is stated by the principles: a cascade reveals its steps
without changing how the document is scored (ANSWERS-1.5); a reload restores what the reader saw
(SAVING-2.1).

`shows` leaves out the heading a section draws for itself, "Section 2" (`docs/principles/README.md`), so
a held-back untitled section shows nothing there; its heading is read with `renders`.

## Steps

### cascade.steps: a cascade shows its next step once the reader completes the one before

**Statement.** Each child of a `<cascade>` but a `<title>`, a `<setup>` or a `<cascadeMessage>` is a
step: a section, a problem, a paragraph, a nested cascade. A step is a tag: text written directly in
a cascade, between its steps, is no step, and it isn't held back. A cascade shows its first step,
and each next step once the one before is complete: its answers' credit, as last submitted, is full,
or it has no answers to weigh. Until then, a step not yet reached that is a division (a section, a
problem) shows only its heading, a nested cascade nothing but, as the next step, its message
(`cascadeMessage.next`), and any other step nothing. Steps of prose are complete when shown, so all
of them show. A reload keeps what was shown. In a section with `asList`, such as a `<problems>`, a
paragraph or other content the list doesn't draw is no step, and holds nothing back
(section.as-list).

```yaml case
name: the next step shows once the step's answer is correct, through a reload, and hides again after a wrong one
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><section name="s2"><p>second</p></section></cascade>
expect:
    shows: "first [answer]"
    renders:
        s2: { heading: Section 2 }
steps:
    - { do: typeMath, name: mi, value: y, expect: { shows: "first [answer]" } }
    - { do: submit, name: q1, expect: { shows: "first [answer]" } }
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer]" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] second" } }
    - { do: reload, expect: { shows: "first [answer] second" } }
    - { do: typeMath, name: mi, value: y, expect: { shows: "first [answer] second" } }
    - { do: submit, name: q1, expect: { shows: "first [answer]" } }
```

```yaml case
name: a step not yet reached shows only its heading
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><section><title>Two</title><p>second</p></section></cascade>
expect: { shows: "first [answer] Two" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] Two" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] Two second" } }
```

```yaml case
name: a step that isn't a division shows nothing until it is reached
doenetML: <cascade><p name="p1">first <answer name="q1"><mathInput name="mi"/><award>x</award></answer></p><p>second</p><section><title>T</title><p>third</p></section></cascade>
expect: { shows: "first [answer] T" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] T" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] second T third" } }
```

```yaml case
name: a nested cascade not yet reached shows nothing
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascade><section><title>In</title><p>inner</p></section></cascade></cascade>
expect: { shows: "first [answer]" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer]" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] In inner" } }
```

```yaml case
name: steps of prose all show
doenetML: <cascade><section><p>first</p></section><section><p>second</p></section><section><p>third</p></section></cascade>
expect: { shows: first second third }
```

```yaml case
name: text written directly in a step not yet reached is held back with its content
doenetML: |
    <cascade><section><title>One</title>What is 1+1? <answer name="a1">2</answer></section>
    <section><title>Two</title><stylePalette palette="okabeito"/><styleDefinition styleNumber="2" lineOpacity="1"/>What is 3+4? <p>more</p><answer name="a2">7</answer></section></cascade>
expect: { shows: "One What is 1+1? [answer] Two" }
steps:
    - { do: typeMath, name: a1, value: "2", expect: { shows: "One What is 1+1? [answer] Two" } }
    - { do: submit, name: a1, expect: { shows: "One What is 1+1? [answer] Two What is 3+4? more [answer]" } }
```

```yaml case
name: a choice answer completes its step once the right choice is submitted, and a wrong one takes it back
principle: ANSWERS-1.1
doenetML: |
    <cascade><section><answer name="ans1"><choiceInput name="ci1"><choice credit="1">correct</choice><choice>wrong</choice></choiceInput></answer></section>
    <section><p>next</p><answer name="ans2"><choiceInput name="ci2"><choice>incorrect</choice><choice credit="1">right</choice></choiceInput></answer></section></cascade>
    <p>$ans1.creditAchieved $ans2.creditAchieved</p>
expect: { shows: "[answer] 0 0" }
steps:
    - { do: choose, name: ci1, text: correct, expect: { shows: "[answer] 0 0" } }
    - do: submit
      name: ans1
      expect: { shows: "[answer] next [answer] 1 0", renders: { ci1: { correctness: correct }, ci2: { correctness: none } } }
    - { do: choose, name: ci1, text: wrong, expect: { shows: "[answer] next [answer] 1 0" } }
    - { do: submit, name: ans1, expect: { shows: "[answer] 0 0", renders: { ci1: { correctness: incorrect } } } }
    - { do: choose, name: ci1, text: correct, expect: { shows: "[answer] 0 0" } }
    - do: submit
      name: ans1
      expect: { shows: "[answer] next [answer] 1 0", renders: { ci1: { correctness: correct }, ci2: { correctness: none } } }
    - { do: choose, name: ci2, text: right, expect: { shows: "[answer] next [answer] 1 0" } }
    - do: submit
      name: ans2
      expect: { shows: "[answer] next [answer] 1 1", renders: { ci1: { correctness: correct }, ci2: { correctness: correct } } }
```

```yaml case
name: steps that hold cascades are complete when the cascades in them are, and what a cascade in a step not yet reached holds shows nothing
principle: cascade.num-completed
doenetML: |
    <cascade name="c"><section><title>One</title><cascade name="d"><p>a <answer name="a1">1</answer></p><div><p>b <answer name="a2">2</answer></p><p>c <answer name="a3">3</answer></p></div></cascade></section>
    <section><title>Two</title><cascade name="e"><p>d <answer name="a4">4</answer></p><p>e <answer name="a5">5</answer></p></cascade></section></cascade><p>$c.numCompleted $d.numCompleted $e.numCompleted</p>
expect: { shows: "One a [answer] Two 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One a [answer] b [answer] c [answer] Two 0 1 0" } }
    - { do: typeMath, name: a2, value: "2", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One a [answer] b [answer] c [answer] Two 0 1 0" } }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One a [answer] b [answer] c [answer] Two d [answer] 1 2 0" } }
    - { do: typeMath, name: a4, value: "4", expect: {} }
    - { do: submit, name: a4, expect: { shows: "One a [answer] b [answer] c [answer] Two d [answer] e [answer] 1 2 1" } }
    - { do: typeMath, name: a1, value: "0", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One a [answer] Two 0 0 1" } }
```

```yaml case
name: a setup in a cascade is no step, and what a setup in a step not yet reached defines is read
principle: PLACEMENT-1.4
doenetML: |
    <cascade name="c"><section><p>one <answer name="a">1</answer></p></section><setup><number name="n">7</number></setup><section><title>Two</title><variantControl numVariants="2"/><setup><p name="q">Add <number name="m">8</number></p></setup><p>$n</p></section></cascade><p>$n $m $q.text|$c.numCompleted</p>
expect: { shows: "one [answer] Two 7 8 Add 8|0" }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "one [answer] Two 7 7 8 Add 8|2" } }
```

```yaml case
name: a hand-graded step is complete once a response is submitted, not by an empty math input, and a reload keeps each
principle: [SAVING-2.1, answer.hand-graded]
doenetML: |
    <cascade name="c"><section><p>show <answer name="a" handGraded/></p></section><section><title>Two</title><p>two</p></section></cascade><p>$c.numCompleted $a.creditAchieved</p>
expect: { shows: "show [answer] Two 0 0" }
steps:
    - { do: submit, name: a, expect: { shows: "show [answer] Two 0 0" } }
    - { do: reload, expect: { shows: "show [answer] Two 0 0" } }
    - { do: typeMath, name: a, value: x+1, expect: {} }
    - { do: submit, name: a, expect: { shows: "show [answer] Two two 2 0" } }
    - { do: reload, expect: { shows: "show [answer] Two two 2 0" } }
```

```yaml case
name: a title in a cascade is a warning at it, and is no step
principle: DIAGNOSTICS-2.1
doenetML: |
    <cascade name="c"><title>Steps</title><section><p>a</p></section><section><p>b</p></section></cascade><p name="p">$c.numCompleted</p>
expect:
    shows: "a b 2"
    diagnostics: [{ level: warning, marks: <title>Steps</title> }]
expectedFailures:
    cells:
        ref: "#5232"
        reason: "the warning is at the whole cascade"
        fails:
            - 'after the load: no warning at "<title>Steps</title>"'
            - 'after the load: unexpected warning doenet-w0167 at "<cascade name=\"c\"><title>Steps</title><section><p>a</p></section><section><p>b</p></section></cascade>"'
```

### cascade.num-completed: `numCompleted` counts the steps complete, from the first, up to one that isn't

**Statement.** `$c.numCompleted` is the number of a cascade's steps (`cascade.steps`) that are
complete, counted from the first and stopping at the first step that isn't: 0 while the first step
isn't complete, and the number of steps once every one is. A step complete after one that isn't
isn't counted, so a submission that leaves an earlier step incomplete takes the count back to the
steps before it, and one that completes it again counts the complete steps after it too. A step of
prose, or one whose answers all have `weight="0"` (ANSWERS-1.5), is complete; a nested cascade is
complete once all its steps are. A `<title>`, a `<setup>` and a `<cascadeMessage>` aren't steps, so
they aren't counted. `revealAll` and `hideFutureSections` change what shows, not the count, and a
reload keeps it. Text written directly in a cascade is no step
(`cascade.steps`), so it isn't counted.

```yaml case
name: numCompleted counts the steps complete from the first, a step of two answers once both are right, and goes back with a wrong answer
principle: [cascade.steps, answer.hand-graded]
doenetML: |
    <cascade name="w">
    <section boxed name="s1"><title>One</title><p>q1 <answer name="a1">2</answer></p><p>q2 <answer name="a2">0</answer></p></section>
    <section boxed name="s2"><title>Two</title><p>q3 <answer name="a3">7</answer></p></section>
    <section boxed name="s3"><title>Three</title><p>q4 <answer name="a4">-1</answer></p></section>
    </cascade>
    <p>$w.numCompleted of 3</p>
expect:
    shows: "One q1 [answer] q2 [answer] Two Three 0 of 3"
    renders: { s1: { titleColor: "var(--mainGray)" }, s2: { titleColor: "var(--mainGray)" }, s3: { titleColor: "var(--mainGray)" } }
steps:
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] Two Three 0 of 3" } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three 1 of 3" } }
    - { do: typeMath, name: a1, value: "3", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] Two Three 0 of 3" } }
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three 1 of 3" } }
    - { do: typeMath, name: a3, value: "7", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 2 of 3" } }
    - { do: typeMath, name: a2, value: "-1", expect: {} }
    - do: submit
      name: a2
      expect:
          shows: "One q1 [answer] q2 [answer] Two Three 0 of 3"
          renders: { s1: { titleColor: "var(--mainGray)" }, s2: { titleColor: "var(--lightGreen)" }, s3: { titleColor: "var(--mainGray)" } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 2 of 3" } }
    - { do: typeMath, name: a4, value: "-1", expect: {} }
    - { do: submit, name: a4, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 3 of 3" } }
    - { do: typeMath, name: a3, value: "11", expect: {} }
    - do: submit
      name: a3
      expect:
          shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three 1 of 3"
          renders: { s1: { titleColor: "var(--lightGreen)" }, s2: { titleColor: "var(--mainGray)" }, s3: { titleColor: "var(--lightGreen)" } }
    - { do: typeMath, name: a3, value: "7", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 3 of 3" } }
```

```yaml case
name: a setup and a message aren't counted, and a nested cascade counts once all its steps are complete
doenetML: <cascade name="c"><setup><number name="k">5</number></setup><p>pr</p><cascadeMessage>m0</cascadeMessage><p>x <answer name="q1"><mathInput name="m1"/><award>1</award></answer></p><cascade name="in"><p>i1 <answer name="q2"><mathInput name="m2"/><award>2</award></answer></p><p>i2</p></cascade><cascadeMessage>m1</cascadeMessage><section><p>last</p></section></cascade><p>$c.numCompleted $in.numCompleted $k</p>
expect: { shows: "pr x [answer] m1 1 0 5" }
steps:
    - { do: typeMath, name: m1, value: "1", expect: { shows: "pr x [answer] m1 1 0 5" } }
    - { do: submit, name: q1, expect: { shows: "pr x [answer] i1 [answer] m1 2 0 5" } }
    - { do: typeMath, name: m2, value: "2", expect: { shows: "pr x [answer] i1 [answer] m1 2 0 5" } }
    - { do: submit, name: q2, expect: { shows: "pr x [answer] i1 [answer] i2 last 4 2 5" } }
    - { do: typeMath, name: m1, value: "3", expect: { shows: "pr x [answer] i1 [answer] i2 last 4 2 5" } }
    - { do: submit, name: q1, expect: { shows: "pr x [answer] m1 1 2 5" } }
```

```yaml case
name: text written directly in a cascade isn't counted, and shows throughout
principle: cascade.steps
doenetML: <cascade name="c"><p>a</p>hello<p>b <answer name="q1">1</answer></p>bye<p>c</p></cascade><p name="n">$c.numCompleted</p>
expect: { shows: "a hello b [answer] bye 1" }
steps:
    - { do: typeMath, name: q1, value: "1", expect: { shows: "a hello b [answer] bye 1" } }
    - { do: submit, name: q1, expect: { shows: "a hello b [answer] bye c 3" } }
expectedFailures:
    js:
        ref: "#4429"
        reason: "each piece of text is counted as a step: 2, then 5"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (submit): shows"
```

```yaml case
name: a step whose answers all have weight 0 is complete from the load, through a wrong answer and a reload
principle: ANSWERS-1.5
doenetML: <cascade name="c"><section><answer name="q0" weight="0">5</answer></section><section><answer name="q1">1</answer></section><section><p>z</p></section></cascade><p>$c.numCompleted</p>
expect: { shows: "[answer] [answer] 1" }
steps:
    - { do: typeMath, name: q0, value: "9", expect: { shows: "[answer] [answer] 1" } }
    - { do: submit, name: q0, expect: { shows: "[answer] [answer] 1" } }
    - { do: typeMath, name: q1, value: "1", expect: { shows: "[answer] [answer] 1" } }
    - { do: submit, name: q1, expect: { shows: "[answer] [answer] z 3" } }
    - { do: reload, expect: { shows: "[answer] [answer] z 3" } }
```

## Attributes

### cascade.hide-future-sections: with `hideFutureSections`, a step not yet reached shows nothing

**Statement.** With `hideFutureSections`, a step not yet reached shows nothing, its heading and any
message of its own included, and a nested cascade not yet reached shows no message either; a message
of the cascade's own, between or after its steps, still shows (`cascadeMessage.next`).

```yaml case
name: with hideFutureSections, a step not yet reached shows nothing, heading included
doenetML: <cascade hideFutureSections><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><section><title>Two</title><p>second</p></section></cascade>
expect: { shows: "first [answer]" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer]" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] Two second" } }
```

```yaml case
name: with hideFutureSections, the step's own message is hidden and the cascade's shows, and neither once the step is revealed
doenetML: <cascade hideFutureSections><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>outer</cascadeMessage><section><title>Two</title><cascadeMessage>own</cascadeMessage><p>second</p></section></cascade>
expect: { shows: "first [answer] outer" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] outer" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] Two second" } }
```

```yaml case
name: with hideFutureSections, a message at the end still shows
doenetML: <cascade hideFutureSections><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><section><title>Two</title><p>second</p></section><cascadeMessage>more</cascadeMessage></cascade>
expect: { shows: "first [answer] more" }
```

```yaml case
name: with hideFutureSections, a nested cascade not yet reached shows no message
doenetML: <cascade hideFutureSections><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascade><section><p>i1</p></section><cascadeMessage>inner</cascadeMessage><section><p>i2</p></section></cascade></cascade>
expect: { shows: "first [answer]" }
```

```yaml case
name: with hideFutureSections, a step held back again after a wrong answer is hidden whole, and numCompleted counts as without it
principle: [cascade.steps, cascade.num-completed]
doenetML: |
    <cascade name="w" hideFutureSections>
    <section boxed name="s1"><title>One</title><p>q1 <answer name="a1">2</answer></p><p>q2 <answer name="a2">0</answer></p></section>
    <section boxed name="s2"><title>Two</title><p>q3 <answer name="a3">7</answer></p></section>
    <section boxed name="s3"><title>Three</title><p>q4 <answer name="a4">-1</answer></p></section>
    </cascade>
    <p>$w.numCompleted of 3</p>
expect: { shows: "One q1 [answer] q2 [answer] 0 of 3" }
steps:
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] 0 of 3" } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] 1 of 3" } }
    - { do: typeMath, name: a1, value: "3", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] 0 of 3" } }
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] 1 of 3" } }
    - { do: typeMath, name: a3, value: "7", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 2 of 3" } }
    - { do: typeMath, name: a2, value: "-1", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] 0 of 3" } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 2 of 3" } }
    - { do: typeMath, name: a4, value: "-1", expect: {} }
    - { do: submit, name: a4, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 3 of 3" } }
    - { do: typeMath, name: a3, value: "11", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] 1 of 3" } }
    - { do: typeMath, name: a3, value: "7", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 3 of 3" } }
```

### cascade.box-all: `boxAll` draws each step that is a division in a box

**Statement.** With `boxAll`, each step of the cascade that is a division (a section, a problem, an `<aside>`)
is drawn in a box, as if `boxed` (`section.boxed`) were written on it, but one that writes
`boxed="false"`. A section inside a step isn't, nor one in a nested cascade.

```yaml case
name: boxAll boxes the steps that are divisions, one a group puts there too, not a section in one or in a nested cascade, nor one with boxed false
doenetML: |
    <cascade boxAll><section name="a"><title>A</title><section name="in"><title>In</title></section></section><problem name="b"><title>B</title></problem><section name="c" boxed="false"><title>C</title></section><group><aside name="d"><title>D</title></aside></group><cascade><section name="e"><title>E</title></section></cascade></cascade>
expect: { renders: { a: { boxed: true }, in: { boxed: false }, b: { boxed: true }, c: { boxed: false }, d: { boxed: true }, e: { boxed: false } } }
```

### cascade.reveal-all: with `revealAll`, every step shows and no message does

**Statement.** With `revealAll`, every step shows from the start, whatever the reader has done, and
those of cascades nested in it too, unless one sets `revealAll` itself, and no `<cascadeMessage>`
shows. A nested cascade with its own `revealAll` stays hidden until the cascade around it reaches
it; from then on all its steps show, and none of its messages.

```yaml case
name: with revealAll, every step shows and no message does, a step's own included, whatever is submitted
doenetML: <cascade revealAll><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>msg</cascadeMessage><section><title>Two</title><cascadeMessage>own</cascadeMessage><p>second</p></section></cascade>
expect: { shows: "first [answer] Two second" }
steps:
    - { do: typeMath, name: mi, value: y, expect: { shows: "first [answer] Two second" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] Two second" } }
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] Two second" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] Two second" } }
```

```yaml case
name: with revealAll, the steps of a nested cascade show too, and no message
doenetML: <cascade revealAll><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascade><section><p>i1</p><answer name="q2"><mathInput name="m2"/><award>y</award></answer></section><cascadeMessage>inner</cascadeMessage><section><title>In2</title><p>i2</p></section></cascade></cascade>
expect: { shows: "first [answer] i1 [answer] In2 i2" }
```

```yaml case
name: with revealAll, the steps of cascades nested in its steps show whatever is submitted, and each cascade's numCompleted counts its own
principle: cascade.num-completed
doenetML: |
    <cascade name="w1" revealAll>
    <section boxed name="s1"><title>One</title><cascade name="w2"><p>q1 <answer name="a1">2</answer></p><div><p>q2 <answer name="a2">0</answer></p><p>q3 <answer name="a3">4</answer></p></div><cascadeMessage>inner</cascadeMessage></cascade></section>
    <cascadeMessage>outer</cascadeMessage>
    <section boxed name="s2"><title>Two</title><cascade name="w3"><p>q4 <answer name="a4">7</answer></p><p>q5 <answer name="a5">-1</answer></p></cascade></section>
    </cascade>
    <p>$w1.numCompleted $w2.numCompleted $w3.numCompleted</p>
expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 0 0 0" }
steps:
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 0 1 0" } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 0 1 0" } }
    - { do: typeMath, name: a3, value: "4", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 1 2 0" } }
    - { do: typeMath, name: a1, value: "3", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 0 0 0" } }
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 1 2 0" } }
    - { do: typeMath, name: a4, value: "7", expect: {} }
    - { do: submit, name: a4, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 1 2 1" } }
    - { do: typeMath, name: a2, value: "-1", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 0 1 1" } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 1 2 1" } }
    - { do: typeMath, name: a5, value: "-1", expect: {} }
    - { do: submit, name: a5, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 2 2 2" } }
    - { do: typeMath, name: a3, value: "11", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 0 1 2" } }
    - { do: typeMath, name: a3, value: "4", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] q3 [answer] Two q4 [answer] q5 [answer] 2 2 2" } }
```

```yaml case
name: a nested cascade's own revealAll="false" keeps it a cascade
doenetML: <cascade revealAll><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascade revealAll="false"><section><p>i1</p><answer name="q2"><mathInput name="m2"/><award>y</award></answer></section><cascadeMessage>inner</cascadeMessage><section><title>In2</title><p>i2</p></section></cascade><section><p>third</p></section></cascade>
expect: { shows: "first [answer] i1 [answer] inner In2 third" }
```

```yaml case
name: a nested cascade's own revealAll shows all its steps once it is reached
doenetML: <cascade><section><p>first</p></section><cascade revealAll><section><p>i1</p><answer name="q2"><mathInput name="m2"/><award>y</award></answer></section><cascadeMessage>inner</cascadeMessage><section><title>In2</title><p>i2</p></section></cascade></cascade>
expect: { shows: "first i1 [answer] In2 i2" }
```

```yaml case
name: a nested cascade with its own revealAll stays hidden until it is reached
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascade revealAll><section><title>In</title><p>i1</p><answer name="q2"><mathInput name="m2"/><award>y</award></answer></section><cascadeMessage>inner</cascadeMessage><section><title>In2</title><p>i2</p></section></cascade></cascade>
expect: { shows: "first [answer]" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer]" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] In i1 [answer] In2 i2" } }
expectedFailures:
    js:
        ref: "#4205"
        reason: "the nested cascade shows all its steps from the load"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a nested cascade with its own revealAll, held back, leaves the outer message to show
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascade revealAll><section><title>In</title><p>i1</p><answer name="q2"><mathInput name="m2"/><award>y</award></answer></section><cascadeMessage>inner</cascadeMessage><section><title>In2</title><p>i2</p></section></cascade><cascadeMessage>outer</cascadeMessage></cascade>
expect: { shows: "first [answer] outer" }
expectedFailures:
    js:
        ref: "#4205"
        reason: "the nested cascade shows all its steps from the load"
        fails:
            - "after the load: shows"
```
