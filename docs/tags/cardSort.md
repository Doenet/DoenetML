# `<cardSort>`

What a `<cardSort>` does, with its parts `<pile>` and `<card>`: what the answer key is, how the
cards are ordered, what the reader does, how a submission is graded, what is saved, its properties
and its warnings. This is a tag spec ([README](README.md)): each statement has an id from what it
says, `cardSort.key`, and under it the cases that check it, run on the JavaScript core and the
cells core. A `<pile>` and a `<card>` are part of a card sort, and are stated here.

A card sort is an open sort: the reader makes their own piles. In a closed sort the groups are
given, which is a [`<matching>`](matching.md). What the principles state of something a reader
answers holds of a card sort, graded as one answer, as it does of a matching:

- its credit is the credit of its last submission, not a live grade (ANSWERS-1.1), and a submission
  with every card in the pool earns none (ANSWERS-1.9); in a container with section-wide check work
  it is one of the answers its button submits, weighted by its `weight`;
- `maxNumAttempts` and `disableAfterCorrect` stop submission as they do an answer's (ANSWERS-1.4);
- the order the cards are shown in is a selection, made once from the variant (CHOICES-1.1), the
  same in the same variant (CHOICES-1.6);
- a reload restores the reader's piles and the last submission (SAVING-2.1), keyed by what is
  written (SAVING-2.3);
- it is named for a screen reader by its `<label>` or `<shortDescription>`, and one with neither is
  reported (DIAGNOSTICS-1.3).

No step of a case moves a card yet (the format feature `a step for <cardSort>`), so the cases check
what holds before the reader moves anything: the properties, the order, a submission with every
card in the pool, and the warnings. A result reads from a paragraph showing the card sort's
properties: `shows` doesn't read the card sort itself alike on the two cores.

## The answer key

### cardSort.key: each `<pile>` holds cards that belong together, and a card outside every pile belongs alone

**Statement.** A `<cardSort>` holds `<card>`s, which the reader sorts. Its answer key, which the
reader never sees, is its `<pile>`s: the cards in a pile belong together, and a card written outside
every pile belongs in a pile by itself. A card belongs to the pile it is written in, however it got
there: written directly, or made by a `<repeat>`, a `<group>`, a `<conditionalContent>` or a
reference inside it. A card written outside every pile belongs alone, even an extend of one that is
inside a pile. The key has exactly one correct sorting. Two cards with the same text are still two
cards, graded apart. A hidden card takes no part: it isn't shown, can't be moved, and is left out
of the key and the credit; it keeps its pile, and is back in it when it is shown again.

No case checks the key yet beyond its warnings (cardSort.diagnostics): no step moves a card
(`a step for <cardSort>`).

## The order

### cardSort.order: the cards are shuffled per variant, unless `shuffleOrder` is false

**Statement.** The cards are shown in one pool, in an order drawn from the variant (CHOICES-1.1):
the same in the same variant and at a reload (CHOICES-1.6, SAVING-2.1). With
`shuffleOrder="false"` they are shown in the order written, which shows the answer.
`$c.premiseOrder` is the order shown, each card by its place in the order written, from 1.

```yaml case
name: the order is drawn from the variant, the same at a reload
doenetML: |
    <cardSort name="c">
        <label>Sort</label>
        <pile><card>a1</card><card>a2</card></pile>
        <pile><card>b1</card><card>b2</card></pile>
        <card>c</card>
    </cardSort>
    <p name="p">$c.premiseOrder</p>
expect: { showsOf: [{ name: p, shows: "«o»" }] }
steps:
    - { do: reload, expect: { showsOf: [{ name: p, shows: "«o»" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠o»" }] } }
```

## What the reader does

### cardSort.reader: the reader puts cards in piles of their own making, numbered from 1

**Statement.** The cards not in a pile are in the pool. The reader moves a card onto one of their
piles, onto another card (into that card's pile, or, if that card is in the pool, into a new pile
of the two), into a new pile, or back to the pool. A pile with no cards is gone; the others keep
their numbers, and a new pile takes the smallest number not in use. **Reset** puts every card back
in the pool. A `disabled` or `fixed` card sort takes no move. `$c.currentResponses` is, for each card
in the order written, the number of the pile it is in now, `0` for a card in the pool or a hidden
one, and `$c.numPilesMade` is how many piles the reader has made.

No case checks a move yet (`a step for <cardSort>`); the properties case checks the pool at the
start.

## Grading

### cardSort.credit: all or nothing by default; with `matchPartial`, the share of cards that would not have to move

**Statement.** A submission is graded against the key. The reader's piles are paired with the key's
in the way that leaves the most cards in place, whatever the piles' numbers or order. A card earns
credit when it is in a pile paired with its own, except that a card alone in a pile earns credit
only when the key says it belongs alone; a card in the pool earns none. By default the credit is 1
when the piles are exactly the key's, and 0 otherwise. With `matchPartial`, it is the share of the
shown cards that earn credit (one card in the wrong pile among twelve earns 11/12). A card sort with
no card earns 0, with `matchPartial` or without. The credit is
that of the last submission (ANSWERS-1.1), a submission with every card in the pool earns none
(ANSWERS-1.9), and a reload keeps it (SAVING-2.1). `$c.submittedResponses` is, for each card in the
order written, the number of its pile at the last submission, `0` for one in the pool or hidden. In
a container with section-wide check work, the card sort is one of the answers its button submits,
weighted by its `weight`.

```yaml case
name: every card in the pool earns no credit, with matchPartial too, and the record holds the pool's 0
doenetML: |
    <section name="s" sectionWideCheckWork>
        <cardSort name="c" matchPartial>
            <label>Sort</label>
            <pile><card>a1</card><card>a2</card></pile>
            <card>c</card>
        </cardSort>
        <answer name="a"><mathInput prefill="1"/><award>1</award></answer>
    </section>
    <p name="p">$c.creditAchieved $c.numSubmissions|$c.submittedResponses|$s.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0 0||0" }] }
steps:
    - { do: submit, name: s, expect: { showsOf: [{ name: p, shows: "0 1|0, 0, 0|0.5" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "0 1|0, 0, 0|0.5" }] } }
```

```yaml case
name: a card sort with no card earns no credit, with matchPartial or without
doenetML: |
    <section name="s" sectionWideCheckWork>
        <cardSort name="c"><label>Sort</label></cardSort>
        <cardSort name="d" matchPartial><label>Sort</label></cardSort>
        <answer name="a"><mathInput prefill="1"/><award>1</award></answer>
    </section>
    <p name="p">$c.creditAchieved $c.numSubmissions|$d.creditAchieved $d.numSubmissions|$s.creditAchieved</p>
expect:
    showsOf: [{ name: p, shows: "0 0|0 0|0" }]
    diagnostics: &nocard
        - { level: warning, marks: '<cardSort name="c"><label>Sort</label></cardSort>', code: doenet-w0243 }
        - { level: warning, marks: '<cardSort name="d" matchPartial><label>Sort</label></cardSort>', code: doenet-w0243 }
steps:
    - do: submit
      name: s
      expect: { showsOf: [{ name: p, shows: "0 1|0 1|0.333" }], diagnostics: *nocard }
```

### cardSort.feedback: with `showItemFeedback`, a card in a pile that would have to move is marked after a check

**Statement.** With `showItemFeedback`, after a submission each card in a pile that would have to
move is marked "Check this card", without saying where it goes. A card in the pool is never marked.
Any move clears every mark. Marks show only while `showCorrectness` is true and `handGraded` is
false. With `showNumPiles`, the reader is told how many piles the key has.

No case checks this yet: no step moves a card (`a step for <cardSort>`), and the marks and the
number of piles are drawn in nothing `renders` describes (`a renders field`).

## What is saved

### cardSort.saving: the piles and the last submission are saved by the order written, and survive the shuffle

**Statement.** A reload restores the reader's piles, with their numbers, and the last submission
(SAVING-2.1). They are saved by the order the cards are written in, so each card is back in its
pile in any variant, whatever order the cards are shown in there (SAVING-2.3).

No case checks this yet beyond a submission with every card in the pool (`cardSort.credit`): no
step moves a card (`a step for <cardSort>`).

## Properties

### cardSort.properties: the piles made, each card's pile, the credit, and the attributes as written or their defaults

**Statement.** Beside `premiseOrder` (cardSort.order), `currentResponses` and `numPilesMade`
(cardSort.reader), and `submittedResponses` (cardSort.credit), a card sort has `creditAchieved`,
`numSubmissions`, `numSubmittedResponses` and `responseHasBeenSubmitted`, as an answer does, and
`numPremises`, the number of cards, a hidden one counted too (LISTS-1.5). Before the reader moves a card,
every card is in the pool: `currentResponses` is `0` for each card, and `numPilesMade` is `0`.
`poolLabel` and `pilesLabel` are the headings of the pool and of the piles, `Cards` and `Piles`
unless written. `matchPartial`, `showNumPiles` and `showItemFeedback` are `false` unless written.
`label` is its `<label>`.

```yaml case
name: the properties of a card sort, written and by default
doenetML: |
    <cardSort name="c" shuffleOrder="false">
        <label>Sort</label>
        <pile><card>a1</card><card>a2</card></pile>
        <card>c</card>
    </cardSort>
    <cardSort name="w" shuffleOrder="false" poolLabel="Deck" pilesLabel="Groups" matchPartial showNumPiles showItemFeedback>
        <shortDescription>Sort</shortDescription>
        <pile><card>a1</card><card>a2</card></pile>
    </cardSort>
    <p name="p">$c.premiseOrder|$c.currentResponses|$c.numPilesMade|$c.poolLabel $c.pilesLabel|$c.matchPartial $c.showNumPiles $c.showItemFeedback|$c.creditAchieved $c.numSubmissions|$c.label</p>
    <p name="q">$w.poolLabel $w.pilesLabel|$w.matchPartial $w.showNumPiles $w.showItemFeedback</p>
expect:
    showsOf:
        - { name: p, shows: "1, 2, 3|0, 0, 0|0|Cards Piles|false false false|0 0|Sort" }
        - { name: q, shows: "Deck Groups|true true true" }
steps:
    - do: reload
      expect: { showsOf: [{ name: p, shows: "1, 2, 3|0, 0, 0|0|Cards Piles|false false false|0 0|Sort" }] }
```

```yaml case
name: numPremises counts the cards, a hidden one too, and numSubmittedResponses is 0 before a submission
doenetML: |
    <cardSort name="c"><label>b</label><pile><card>p</card><card>q</card></pile><card hide>r</card></cardSort><p name="p">$c.numPremises $c.numSubmittedResponses</p>
expect: { showsOf: [{ name: p, shows: "3 0" }] }
steps:
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "3 3" }] } }
expectedFailures:
    cells:
        ref: "#5245"
        reason: "no property numSubmittedResponses"
        fails:
            - "after the load: p shows"
            - "after step 1 (submit): p shows"
            - 'unexpected error doenet-e0106 at "$c.numSubmittedResponses"'
```

## Warnings

### cardSort.diagnostics: a card sort with nothing to sort, a key with no pile of two, look-alike cards, and an empty pile are warnings

**Statement.** Each of these is a warning (DIAGNOSTICS-2.1), at the tag where it is written
(DIAGNOSTICS-2.4):

- a card sort with no card, at the card sort;
- a card sort no pile of which has more than one shown card, at the card sort: the only correct
  sorting puts every card alone;
- two cards with the same text, read with white space collapsed, in different piles, at the card
  sort: a reader can't tell them apart. Two such cards in one pile are no warning;
- a pile with no card, at the pile: it adds nothing to the key;
- a pile inside a pile, at the inner one: it is a pile of its own in the key;
- something other than a card in a pile (a `<p>`, a `<response>`), at each: it is ignored.

```yaml case
name: no card, no pile of two cards, and look-alike cards in different piles are warnings at the card sort
doenetML: |
    <cardSort><label>a</label></cardSort>
    <cardSort><label>b</label><pile><card>p</card></pile><card>r</card></cardSort>
    <cardSort><label>c</label><pile><card>s  t</card><card>u</card></pile><pile><card>s
        t</card><card>v</card></pile></cardSort>
    <cardSort><label>d</label><pile><card>w</card><card>w</card></pile><card>x</card></cardSort>
expect:
    diagnostics:
        - { level: warning, marks: "<cardSort><label>a</label></cardSort>", code: doenet-w0243 }
        - { level: warning, marks: "<cardSort><label>b</label><pile><card>p</card></pile><card>r</card></cardSort>", code: doenet-w0244 }
        - level: warning
          marks: "<cardSort><label>c</label><pile><card>s  t</card><card>u</card></pile><pile><card>s\n    t</card><card>v</card></pile></cardSort>"
          code: doenet-w0248
```

```yaml case
name: a pile with no card is a warning at the pile
doenetML: |
    <cardSort><label>a</label><pile><card>p</card><card>q</card></pile><pile></pile></cardSort>
expect:
    diagnostics:
        - { level: warning, marks: "<pile></pile>", code: doenet-w0245 }
```

```yaml case
name: a pile inside a pile is a pile of its own, with a warning at the inner one
doenetML: |
    <cardSort name="c"><label>a</label><pile><card>p</card><card>q</card><pile><card>r</card><card>s</card></pile></pile></cardSort>
expect: { diagnostics: [{ level: warning, marks: "<pile><card>r</card><card>s</card></pile>" }] }
expectedFailures:
    js:
        ref: "#5243"
        reason: "the warning is at the outer pile"
        fails:
            - 'after the load: no warning at "<pile><card>r</card><card>s</card></pile>"'
            - 'after the load: unexpected warning doenet-w0247 at "<pile><card>p</card><card>q</card><pile><card>r</card><card>s</card></pile></pile>"'
    cells:
        ref: "#5243"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<pile><card>r</card><card>s</card></pile>"'
```

```yaml case
name: something other than a card in a pile is one warning at it
doenetML: |
    <cardSort name="c"><label>a</label><pile><card>p</card><card>q</card><p>x</p><response>y</response></pile></cardSort>
expect: { diagnostics: [{ level: warning, marks: "<p>x</p>" }, { level: warning, marks: "<response>y</response>" }] }
expectedFailures:
    js:
        ref: "#5243"
        reason: "two warnings for each, at the pile and at the card sort"
        fails:
            - 'after the load: no warning at "<p>x</p>"'
            - 'after the load: no warning at "<response>y</response>"'
            - 'after the load: unexpected warning doenet-w0250 at "<pile><card>p</card><card>q</card><p>x</p><response>y</response></pile>"'
            - 'after the load: unexpected warning doenet-w0246 at "<pile><card>p</card><card>q</card><p>x</p><response>y</response></pile>"'
            - 'after the load: unexpected info doenet-i0007 at "<cardSort name=\"c\"><label>a</label><pile><card>p</card><card>q</card><p>x</p><response>y</response></pile></cardSort>"'
            - 'after the load: unexpected warning doenet-w0107 at "<cardSort name=\"c\"><label>a</label><pile><card>p</card><card>q</card><p>x</p><response>y</response></pile></cardSort>"'
    cells:
        ref: "#5243"
        reason: "no warning at the paragraph, and a <response> there is an unknown tag"
        fails:
            - 'after the load: no warning at "<p>x</p>"'
            - 'after the load: no warning at "<response>y</response>"'
            - 'after the load: unexpected error doenet-e0002 at "<response>y</response>"'
```

```yaml case
name: a pile of two cards, one hidden, is no pile of two, and nor are cards all hidden, or an info where an input hides one
doenetML: |
    <booleanInput name="h"/>
    <cardSort name="a"><label>a</label><pile><card>p</card><card hide>q</card></pile><card>r</card></cardSort>
    <cardSort name="b"><label>b</label><pile><card hide>p</card><card hide>q</card></pile></cardSort>
    <cardSort name="c"><label>c</label><pile><card>p</card><card hide="$h">q</card></pile></cardSort>
expect:
    diagnostics:
        - { level: warning, marks: <cardSort name="a"><label>a</label><pile><card>p</card><card hide>q</card></pile><card>r</card></cardSort> }
        - { level: warning, marks: <cardSort name="b"><label>b</label><pile><card hide>p</card><card hide>q</card></pile></cardSort> }
        - { level: info, marks: <cardSort name="c"><label>c</label><pile><card>p</card><card hide="$h">q</card></pile></cardSort> }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "<cardSort name=\"c\"><label>c</label><pile><card>p</card><card hide=\"$h\">q</card></pile></cardSort>"'
    cells:
        ref: "#5856, #5180"
        reason: "no warning, and no info at load"
        fails:
            - 'after the load: no warning at "<cardSort name=\"a\"><label>a</label><pile><card>p</card><card hide>q</card></pile><card>r</card></cardSort>"'
            - 'after the load: no warning at "<cardSort name=\"b\"><label>b</label><pile><card hide>p</card><card hide>q</card></pile></cardSort>"'
            - 'after the load: no info at "<cardSort name=\"c\"><label>c</label><pile><card>p</card><card hide=\"$h\">q</card></pile></cardSort>"'
```

## Open items

- **Every card hidden**: not stated. The JavaScript core warns that every card is hidden (`w0241`),
  the cells core that no pile has two cards (`w0244`). A diagnostic that depends on a value (`hide`
  may be one) would be an info at load (DIAGNOSTICS-2.9).
- **What `shows` reads of the card sort itself**: not stated. The JavaScript core reads its label
  and its cards, the cells core its cards without the label.
- **The record a host receives at a submission**, each card's pile and text: not checked;
  `the "submitted" event`.
- **What the page's markup names the cards by** (their displayed place, and a random id for an
  unnamed card): not checked; no case reads the markup (`an element's id in the page's markup`).
