# `<cascade>`

What a `<cascade>` does: it shows its sections one step at a time, the next once the reader has
completed the one before. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `cascade.steps`,
and under it the cases that check it, run on the JavaScript core and the cells core.

What a cascade shares with other tags is stated by the principles: a cascade reveals its steps
without changing how the document is scored (ANSWERS-1.5); a reload restores what the reader saw
(SAVING-2.1).

## Steps

### cascade.steps: a cascade shows its next section once the reader completes the one before

**Statement.** A `<cascade>` shows its first section, and each next section once the one before is
complete: its answers' credit, as last submitted, is full, or it has no answers to weigh. Until
then, a section not yet reached shows only its heading. Sections of prose are complete when shown,
so all of them show. A reload keeps what was shown.

```yaml case
name: the next step shows once the step's answer is correct, through a reload, and hides again after a wrong one
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><section><p>second</p></section></cascade>
expect: { shows: "first [answer]" }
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
name: steps of prose all show
doenetML: <cascade><section><p>first</p></section><section><p>second</p></section><section><p>third</p></section></cascade>
expect: { shows: first second third }
```
