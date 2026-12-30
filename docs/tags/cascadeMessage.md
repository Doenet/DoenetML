# `<cascadeMessage>`

What a `<cascadeMessage>` does: in a `<cascade>`, it stands in for the next step while that step is
held back, a prompt such as "Solve the previous step to continue". This is a tag spec
([README](README.md)): each statement has an id from what it says, `cascadeMessage.next` or
`cascadeMessage.placement`, and under it the cases that check it, run on the JavaScript core and the
cells core.

What a cascade does with its steps is `cascade.steps`; `cascade.hide-future-sections` and
`cascade.reveal-all` change which messages show.

## The next step

### cascadeMessage.next: a cascade holding a step back shows one message, the next step's own or the next one written

**Statement.** While a cascade holds a step back, it shows one message: the next step's own, if it
has one: a `<cascadeMessage>` directly in it when it is a division (a section, a problem), or, when
it is a nested cascade, the first of its own messages that comes after the last step it would show once
reached, if it would hold a step back then (one of prose wouldn't); else the first of the
cascade's own messages (those written between or after its steps) that comes after the last step
shown. So a message between steps shows while the step after it is next, and one at the end shows
while any step is held back with no other message after the last step shown. Once every step is
revealed, no message shows. A nested cascade further down shows none (`cascade.steps`), and
`cascade.hide-future-sections` changes which show. Where a message may be written is
`cascadeMessage.placement`. A message written before a cascade's first step is never shown, and is a
warning at load (DIAGNOSTICS-2.1).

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
name: a message at the end shows while any step is held back
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><section><p>second</p><answer name="q2"><mathInput name="mi2"/><award>y</award></answer></section><section><p>third</p></section><cascadeMessage>more</cascadeMessage></cascade>
expect: { shows: "first [answer] more" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] more" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] second [answer] more" } }
    - { do: typeMath, name: mi2, value: y, expect: { shows: "first [answer] second [answer] more" } }
    - { do: submit, name: q2, expect: { shows: "first [answer] second [answer] third" } }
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
name: a nested cascade as the next step shows its message, not the cascade's
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>outer</cascadeMessage><cascade><section><p>i1</p><answer name="q2"><mathInput name="m2"/><award>y</award></answer></section><cascadeMessage>inner</cascadeMessage><section><p>i2</p></section></cascade></cascade>
expect: { shows: "first [answer] inner" }
```

```yaml case
name: a message inside a step of a nested cascade isn't the nested cascade's to show
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>outer</cascadeMessage><cascade><section><p>i1</p><answer name="q2"><mathInput name="m2"/><award>y</award></answer></section><section><cascadeMessage>i2own</cascadeMessage><p>i2</p></section></cascade></cascade>
expect: { shows: "first [answer] outer" }
```

```yaml case
name: a message before the first step is never shown, with a warning
doenetML: <cascade><cascadeMessage>early</cascadeMessage><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><section><p>second</p></section></cascade>
expect:
    shows: "first [answer]"
    diagnostics:
        - { level: warning, marks: <cascadeMessage>early</cascadeMessage> }
expectedFailures:
    js:
        ref: "#4171"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<cascadeMessage>early</cascadeMessage>"'
```

```yaml case
name: a step's own message shows while it is next, again after a wrong answer takes it back, and the cascade's after it
principle: cascade.num-completed
doenetML: <cascade name="w"><problem><p>q1 <answer name="a1">2</answer></p></problem><problem><cascadeMessage>finish 1</cascadeMessage><p>q2 <answer name="a2">7</answer></p></problem><cascadeMessage>keep going</cascadeMessage><problem><p>q3 <answer name="a3">-1</answer></p></problem></cascade><p>$w.numCompleted</p>
expect: { shows: "q1 [answer] finish 1 0" }
steps:
    - { do: typeMath, name: a1, value: "2", expect: { shows: "q1 [answer] finish 1 0" } }
    - { do: submit, name: a1, expect: { shows: "q1 [answer] q2 [answer] keep going 1" } }
    - { do: typeMath, name: a2, value: "7", expect: { shows: "q1 [answer] q2 [answer] keep going 1" } }
    - { do: submit, name: a2, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] 2" } }
    - { do: typeMath, name: a3, value: "-1", expect: { shows: "q1 [answer] q2 [answer] q3 [answer] 2" } }
    - { do: submit, name: a3, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] 3" } }
    - { do: typeMath, name: a1, value: "3", expect: { shows: "q1 [answer] q2 [answer] q3 [answer] 3" } }
    - { do: submit, name: a1, expect: { shows: "q1 [answer] finish 1 0" } }
```

```yaml case
name: each step's own message shows while it is next, one at a time, going back with a wrong answer
principle: [cascade.num-completed, answer.hand-graded]
doenetML: |
    <cascade name="w">
    <section boxed name="s1"><title>One</title><p>q1 <answer name="a1">2</answer></p><p>q2 <answer name="a2">0</answer></p><cascadeMessage>never</cascadeMessage></section>
    <section boxed name="s2"><title>Two</title><p>q3 <answer name="a3">7</answer></p><cascadeMessage>finish one</cascadeMessage></section>
    <section boxed name="s3"><title>Three</title><cascadeMessage>finish two</cascadeMessage><p>q4 <answer name="a4">-1</answer></p></section>
    </cascade>
    <p>$w.numCompleted of 3</p>
expect: { shows: "One q1 [answer] q2 [answer] Two finish one Three 0 of 3", renders: { s1: { titleColor: "var(--mainGray)" }, s2: { titleColor: "var(--mainGray)" }, s3: { titleColor: "var(--mainGray)" } } }
steps:
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] Two finish one Three 0 of 3", renders: { s1: { titleColor: "var(--mainGray)" }, s2: { titleColor: "var(--mainGray)" }, s3: { titleColor: "var(--mainGray)" } } } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three finish two 1 of 3", renders: { s1: { titleColor: "var(--lightGreen)" }, s2: { titleColor: "var(--mainGray)" }, s3: { titleColor: "var(--mainGray)" } } } }
    - { do: typeMath, name: a1, value: "3", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] Two finish one Three 0 of 3", renders: { s1: { titleColor: "var(--mainGray)" }, s2: { titleColor: "var(--mainGray)" }, s3: { titleColor: "var(--mainGray)" } } } }
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three finish two 1 of 3", renders: { s1: { titleColor: "var(--lightGreen)" }, s2: { titleColor: "var(--mainGray)" }, s3: { titleColor: "var(--mainGray)" } } } }
    - { do: typeMath, name: a3, value: "7", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 2 of 3", renders: { s1: { titleColor: "var(--lightGreen)" }, s2: { titleColor: "var(--lightGreen)" }, s3: { titleColor: "var(--mainGray)" } } } }
    - { do: typeMath, name: a2, value: "-1", expect: {} }
    - do: submit
      name: a2
      expect:
          shows: "One q1 [answer] q2 [answer] Two finish one Three 0 of 3"
          renders: { s1: { titleColor: "var(--mainGray)" }, s2: { titleColor: "var(--lightGreen)" }, s3: { titleColor: "var(--mainGray)" } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 2 of 3", renders: { s1: { titleColor: "var(--lightGreen)" }, s2: { titleColor: "var(--lightGreen)" }, s3: { titleColor: "var(--mainGray)" } } } }
    - { do: typeMath, name: a4, value: "-1", expect: {} }
    - { do: submit, name: a4, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 3 of 3", renders: { s1: { titleColor: "var(--lightGreen)" }, s2: { titleColor: "var(--lightGreen)" }, s3: { titleColor: "var(--lightGreen)" } } } }
    - { do: typeMath, name: a3, value: "11", expect: {} }
    - do: submit
      name: a3
      expect:
          shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three finish two 1 of 3"
          renders: { s1: { titleColor: "var(--lightGreen)" }, s2: { titleColor: "var(--mainGray)" }, s3: { titleColor: "var(--lightGreen)" } }
    - { do: typeMath, name: a3, value: "7", expect: {} }
    - { do: submit, name: a3, expect: { shows: "One q1 [answer] q2 [answer] Two q3 [answer] Three q4 [answer] 3 of 3", renders: { s1: { titleColor: "var(--lightGreen)" }, s2: { titleColor: "var(--lightGreen)" }, s3: { titleColor: "var(--lightGreen)" } } } }
```

```yaml case
name: a message at the end comes back when a wrong answer holds a step back, a step of two answers completing once both are right
principle: [cascade.steps, cascade.num-completed]
doenetML: |
    <cascade name="w">
    <div><p>q1 <answer name="a1">2</answer></p><p>q2 <answer name="a2">0</answer></p></div>
    <p>q3 <answer name="a3">7</answer></p>
    <p>q4 <answer name="a4">-1</answer></p>
    <cascadeMessage>continued</cascadeMessage>
    </cascade>
    <p>$w.numCompleted of 3</p>
expect: { shows: "q1 [answer] q2 [answer] continued 0 of 3" }
steps:
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "q1 [answer] q2 [answer] continued 0 of 3" } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] continued 1 of 3" } }
    - { do: typeMath, name: a1, value: "3", expect: {} }
    - { do: submit, name: a1, expect: { shows: "q1 [answer] q2 [answer] continued 0 of 3" } }
    - { do: typeMath, name: a1, value: "2", expect: {} }
    - { do: submit, name: a1, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] continued 1 of 3" } }
    - { do: typeMath, name: a3, value: "7", expect: {} }
    - { do: submit, name: a3, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] q4 [answer] 2 of 3" } }
    - { do: typeMath, name: a2, value: "-1", expect: {} }
    - { do: submit, name: a2, expect: { shows: "q1 [answer] q2 [answer] continued 0 of 3" } }
    - { do: typeMath, name: a2, value: "0", expect: {} }
    - { do: submit, name: a2, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] q4 [answer] 2 of 3" } }
    - { do: typeMath, name: a4, value: "-1", expect: {} }
    - { do: submit, name: a4, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] q4 [answer] 3 of 3" } }
    - { do: typeMath, name: a3, value: "11", expect: {} }
    - { do: submit, name: a3, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] continued 1 of 3" } }
    - { do: typeMath, name: a3, value: "7", expect: {} }
    - { do: submit, name: a3, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] q4 [answer] 3 of 3" } }
```

```yaml case
name: of cascades one after another, the one reached and the next show their own messages, a cascade in the next one with it, and one further down none
doenetML: |
    <cascade><cascade><p>q1 <answer name="a1">1</answer></p><cascadeMessage>m1</cascadeMessage><p>q2 <answer name="a2">2</answer></p></cascade>
    <cascade><cascade><p>q3 <answer name="a3">3</answer></p><cascadeMessage>m2a</cascadeMessage><p>q4 <answer name="a4">4</answer></p></cascade><cascadeMessage>m2</cascadeMessage><p>q5 <answer name="a5">5</answer></p></cascade>
    <cascade><p>q6 <answer>6</answer></p><cascadeMessage>m3</cascadeMessage><p>q7</p></cascade></cascade>
expect: { shows: "q1 [answer] m1 m2" }
steps:
    - { do: typeMath, name: a1, value: "1", expect: {} }
    - { do: submit, name: a1, expect: { shows: "q1 [answer] q2 [answer] m2" } }
    - { do: typeMath, name: a2, value: "2", expect: {} }
    - { do: submit, name: a2, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] m2a m2 m3" } }
    - { do: typeMath, name: a3, value: "3", expect: {} }
    - { do: submit, name: a3, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] q4 [answer] m2 m3" } }
    - { do: typeMath, name: a4, value: "4", expect: {} }
    - { do: submit, name: a4, expect: { shows: "q1 [answer] q2 [answer] q3 [answer] q4 [answer] q5 [answer] m3" } }
```

```yaml case
name: a nested cascade whose only message comes before its first step has none to show, so the outer one's shows
doenetML: <cascade><p>q1 <answer name="a">1</answer></p><cascadeMessage>m</cascadeMessage><cascade><cascadeMessage>never</cascadeMessage><p>q2</p></cascade></cascade>
expect: { shows: "q1 [answer] m", diagnostics: [{ level: warning, marks: <cascadeMessage>never</cascadeMessage> }] }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "q1 [answer] q2" } }
expectedFailures:
    js:
        ref: "#4171"
        reason: "no warning"
        fails:
            - 'no warning at "<cascadeMessage>never</cascadeMessage>"'
```

```yaml case
name: a message at the end, after a message between the last two steps, never shows
doenetML: <cascade><p>q1 <answer name="a">1</answer></p><cascadeMessage>m1</cascadeMessage><p>q2 <answer name="b">2</answer></p><cascadeMessage>m2</cascadeMessage><p>q3 <answer>3</answer></p><cascadeMessage>m3</cascadeMessage></cascade>
expect: { shows: "q1 [answer] m1" }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "q1 [answer] q2 [answer] m2" } }
    - { do: typeMath, name: b, value: "2", expect: {} }
    - { do: submit, name: b, expect: { shows: "q1 [answer] q2 [answer] q3 [answer]" } }
```

```yaml case
name: a nested cascade of prose, which would hold nothing back, shows no message of its own, and the outer cascade's shows
doenetML: <cascade><p>q1 <answer name="a">1</answer></p><cascadeMessage>m</cascadeMessage><cascade><p>q2</p><cascadeMessage>n</cascadeMessage><p>q3</p></cascade></cascade>
expect: { shows: "q1 [answer] m" }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "q1 [answer] q2 q3" } }
```

```yaml case
name: a nested cascade's own message is the one after the last step it would show once reached, and with none there, the outer cascade's shows
doenetML: |
    <cascade><p>q1 <answer name="a">1</answer></p><cascadeMessage>m</cascadeMessage><cascade><p>q2</p><cascadeMessage>n</cascadeMessage><p>q3 <answer name="b">3</answer></p><cascadeMessage>o</cascadeMessage><p>q4 <answer name="c">4</answer></p><p>q5</p></cascade></cascade>
expect: { shows: "q1 [answer] o" }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { shows: "q1 [answer] q2 q3 [answer] o" } }
    - { do: typeMath, name: b, value: "3", expect: {} }
    - { do: submit, name: b, expect: { shows: "q1 [answer] q2 q3 [answer] q4 [answer]" } }
    - { do: typeMath, name: a, value: "2", expect: {} }
    - { do: submit, name: a, expect: { shows: "q1 [answer] m" } }
```

## Placement

### cascadeMessage.placement: a message anywhere but in a cascade or directly in a step of one isn't drawn, with a warning

**Statement.** A `<cascadeMessage>` serves only a cascade. Written anywhere but directly in a
cascade or directly in a division step of one (at the top of a document, in a `<div>`, in a `<p>`,
in a section that isn't a step, or deeper in a step), it isn't drawn, with a warning at it
(DIAGNOSTICS-2.1). A `<group>`, a `<repeat>` or a shown `<case>` is transparent: a message it puts
directly in a cascade or a step is in its place, and one it puts elsewhere is misplaced. Written in
a `<setup>`, it gives no warning, and a reference to it acts as the message written where the
reference is; a step referenced into a cascade keeps its own message. What a message in a section
written outside a cascade and referenced into one as a step does where it is written is open.

```yaml case
name: a message at the top of a document isn't drawn, with a warning
doenetML: <cascadeMessage>lonely</cascadeMessage><p>x</p>
expect:
    shows: x
    diagnostics:
        - { level: warning, marks: <cascadeMessage>lonely</cascadeMessage> }
expectedFailures:
    js:
        ref: "#4171"
        reason: "the message is drawn, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<cascadeMessage>lonely</cascadeMessage>"'
```

```yaml case
name: a message in a paragraph isn't drawn, with a warning at the message
doenetML: <p>a <cascadeMessage>inp</cascadeMessage></p>
expect:
    shows: a
    diagnostics:
        - { level: warning, marks: <cascadeMessage>inp</cascadeMessage> }
expectedFailures:
    js:
        ref: "#4171, #5232"
        reason: "the message is drawn, and the warning is at the paragraph"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<cascadeMessage>inp</cascadeMessage>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>a <cascadeMessage>inp</cascadeMessage></p>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<cascadeMessage>inp</cascadeMessage>"'
            - 'after the load: unexpected warning cells-misplaced-cascade-message at "<p>a <cascadeMessage>inp</cascadeMessage></p>"'
```

```yaml case
name: a message in a section that isn't a step isn't drawn, with a warning at the message
doenetML: <section><cascadeMessage>lonely</cascadeMessage><p>x</p></section>
expect:
    shows: x
    diagnostics:
        - { level: warning, marks: <cascadeMessage>lonely</cascadeMessage> }
expectedFailures:
    js:
        ref: "#4171"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<cascadeMessage>lonely</cascadeMessage>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<cascadeMessage>lonely</cascadeMessage>"'
            - 'after the load: unexpected warning cells-misplaced-cascade-message at "<section><cascadeMessage>lonely</cascadeMessage><p>x</p></section>"'
```

```yaml case
name: a message deeper in a step isn't drawn, with a warning, and the cascade's own shows
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>outer</cascadeMessage><section><div name="d"><cascadeMessage>deep</cascadeMessage></div><p>second</p></section></cascade>
expect:
    shows: "first [answer] outer"
    diagnostics:
        - { level: warning, marks: <cascadeMessage>deep</cascadeMessage> }
expectedFailures:
    js:
        ref: "#4171"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<cascadeMessage>deep</cascadeMessage>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<cascadeMessage>deep</cascadeMessage>"'
            - 'after the load: unexpected warning cells-misplaced-cascade-message at "<div name=\"d\"><cascadeMessage>deep</cascadeMessage></div>"'
```

```yaml case
name: a group puts a message in its place
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><group><cascadeMessage>grouped</cascadeMessage></group><section><p>second</p></section></cascade>
expect: { shows: "first [answer] grouped" }
```

```yaml case
name: a message in a setup gives no warning, and a reference in a cascade is one of its messages
doenetML: <setup><cascadeMessage name="m">keep going</cascadeMessage></setup><cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section>$m<section><p>second</p></section></cascade>
expect: { shows: "first [answer] keep going" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "first [answer] keep going" } }
    - { do: submit, name: q1, expect: { shows: "first [answer] second" } }
```

```yaml case
name: a reference to a message in a paragraph isn't drawn, with a warning at the reference
doenetML: <setup><cascadeMessage name="m">keep going</cascadeMessage></setup><p>a $m</p>
expect:
    shows: a
    diagnostics:
        - { level: warning, marks: $m }
expectedFailures:
    js:
        ref: "#4171"
        reason: "the message is drawn, and the warning is at the paragraph"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$m"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>a $m</p>"'
```

```yaml case
name: a section in a setup, referenced as a step, keeps its message
doenetML: <setup><section name="s"><cascadeMessage>own</cascadeMessage><p>second</p></section></setup><cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section>$s</cascade>
expect: { shows: "first [answer] own" }
```

```yaml case
name: a group puts a message in a step in its place
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>outer</cascadeMessage><section><group><cascadeMessage>own</cascadeMessage></group><p>second</p></section></cascade>
expect: { shows: "first [answer] own" }
```

```yaml case
name: a repeat puts a message in a cascade in its place
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><repeat for="1"><cascadeMessage>repeated</cascadeMessage></repeat><section><p>second</p></section></cascade>
expect: { shows: "first [answer] repeated" }
```

```yaml case
name: a group putting a message in a paragraph isn't drawn, with a warning at the message
doenetML: <p>a <group><cascadeMessage>g</cascadeMessage></group></p>
expect:
    shows: a
    diagnostics:
        - { level: warning, marks: <cascadeMessage>g</cascadeMessage> }
expectedFailures:
    js:
        ref: "#4171, #5232"
        reason: "the message is drawn, and the warning is at the paragraph"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<cascadeMessage>g</cascadeMessage>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>a <group><cascadeMessage>g</cascadeMessage></group></p>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<cascadeMessage>g</cascadeMessage>"'
            - 'after the load: unexpected warning cells-misplaced-cascade-message at "<p>a <group><cascadeMessage>g</cascadeMessage></group></p>"'
```

```yaml case
name: a message in a paragraph step isn't its own, with a warning at the message
doenetML: <cascade><section><p>first</p><answer name="q1"><mathInput name="mi"/><award>x</award></answer></section><cascadeMessage>outer</cascadeMessage><p name="p2"><cascadeMessage>own</cascadeMessage>second</p></cascade>
expect:
    shows: "first [answer] outer"
    diagnostics:
        - { level: warning, marks: <cascadeMessage>own</cascadeMessage> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<cascadeMessage>own</cascadeMessage>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p2\"><cascadeMessage>own</cascadeMessage>second</p>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<cascadeMessage>own</cascadeMessage>"'
            - 'after the load: unexpected warning cells-misplaced-cascade-message at "<p name=\"p2\"><cascadeMessage>own</cascadeMessage>second</p>"'
```
