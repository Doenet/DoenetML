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
step: a section, a problem, a paragraph, a nested cascade. A cascade shows its first step, and each
next step once the one before is complete: its answers' credit, as last submitted, is full, or it
has no answers to weigh. Until then, a step not yet reached that is a division (a section, a
problem) shows only its heading, a nested cascade nothing but, as the next step, its message
(`cascadeMessage.next`), and any other step nothing. Steps of prose are complete when shown, so all
of them show. A reload keeps what was shown.

```yaml case
name: the next step shows once the step's answer is correct, through a reload, and hides again after a wrong one
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><section name="s2"><p>second</p></section></cascade>
expect:
    shows: "first [answer]"
    renders:
        s2: { heading: Section 2 }
expectedFailures:
    cells:
        ref: "#4090"
        reason: "the heading always shows the word and number with a period: Section 2."
        fails:
            - "after the load: renders s2: heading"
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
name: with hideFutureSections, the step's own message is hidden and the cascade's shows
doenetML: <cascade hideFutureSections><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>outer</cascadeMessage><section><cascadeMessage>own</cascadeMessage><p>second</p></section></cascade>
expect: { shows: "first [answer] outer" }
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

### cascade.reveal-all: with `revealAll`, every step shows and no message does

**Statement.** With `revealAll`, every step shows from the start, whatever the reader has done,
those of cascades nested in it too, and no `<cascadeMessage>` shows. What `revealAll` does on a
cascade that is itself a step held back by the cascade around it is open.

```yaml case
name: with revealAll, every step shows and no message does
doenetML: <cascade revealAll><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>msg</cascadeMessage><section><title>Two</title><p>second</p></section></cascade>
expect: { shows: "first [answer] Two second" }
```

```yaml case
name: with revealAll, the steps of a nested cascade show too, and no message
doenetML: <cascade revealAll><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascade><section><p>i1</p><answer name="q2"><mathInput name="m2"/><award>y</award></answer></section><cascadeMessage>inner</cascadeMessage><section><title>In2</title><p>i2</p></section></cascade></cascade>
expect: { shows: "first [answer] i1 [answer] In2 i2" }
```
