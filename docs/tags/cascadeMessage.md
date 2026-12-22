# `<cascadeMessage>`

What a `<cascadeMessage>` does: in a `<cascade>`, it stands in for the next step while that step is
held back, a prompt such as "Solve the previous step to continue". This is a tag spec
([README](README.md)): each statement has an id from what it says, `cascadeMessage.next`, and under
it the cases that check it, run on the JavaScript core and the cells core.

What a cascade does with its steps is `cascade.steps`; `cascade.hide-future-sections` and
`cascade.reveal-all` change which messages show.

## The next step

### cascadeMessage.next: a message shows while the step it stands for is next, one at a time

**Statement.** A `<cascadeMessage>` written between a cascade's steps stands for the step after it,
and one at the end for the step before it; one written inside a step stands for that step, and wins
over the cascade's own for it. A message shows while the step it stands for is the next one held
back, and hides once that step is revealed, so a cascade shows at most one of its messages. A
nested cascade held back as the next step shows its own message. A `<cascadeMessage>` outside a
cascade isn't drawn.

```yaml case
name: a message between steps shows while the step after it is held back
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>keep going</cascadeMessage><section><title>Two</title><p>second</p></section></cascade>
expect: { shows: "first [answer] keep going Two" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] keep going Two" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] Two second" } }
```

```yaml case
name: only the next step's message shows
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>m1</cascadeMessage><section><p>second</p><answer name="q2"><mathInput name="mi2"/><award>y</award></answer></section><cascadeMessage>m2</cascadeMessage><section><p>third</p></section></cascade>
expect: { shows: "first [answer] m1" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] m1" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] second [answer] m2" } }
```

```yaml case
name: a message at the end shows until the last step is revealed
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><section><p>second</p></section><cascadeMessage>more</cascadeMessage></cascade>
expect: { shows: "first [answer] more" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] more" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] second" } }
```

```yaml case
name: a step's own message wins over the cascade's
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>outer</cascadeMessage><section><cascadeMessage>own</cascadeMessage><p>second</p></section></cascade>
expect: { shows: "first [answer] own" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] own" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] second" } }
```

```yaml case
name: a nested cascade held back shows its own message
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascade><section><p>i1</p><answer name="q2"><mathInput name="m2"/><award>y</award></answer></section><cascadeMessage>inner</cascadeMessage><section><p>i2</p></section></cascade></cascade>
expect: { shows: "first [answer] inner" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] inner" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] i1 [answer] inner" } }
```

```yaml case
name: a message outside a cascade isn't drawn
doenetML: <problem><cascadeMessage>lonely</cascadeMessage><p>x</p></problem>
expect: { shows: x }
```
