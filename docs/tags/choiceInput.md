# `<choiceInput>`

What a `<choiceInput>` and its `<choice>`s do on their own: the choices it shows and the ones
chosen, `selectMultiple`, the order of its choices (`shuffleOrder`, `preserveLastChoice`, a
`<shuffle>` or `<sort>` of them), `preselectChoice` and `preSelect`, `inline`, what it is bound to
(`bindValueTo`) and what is written to it, its properties, and what a `<choice>` holds. This is a
tag spec ([README](README.md)): each statement has an id from what it says, `choiceInput.choose`,
and under it the cases that check it, run on the JavaScript core and the cells core. A `<choice>`
is always a choice of a choice input, so it is stated here, as `choiceInput.choice-…`.

What exists only in an answer is the `<answer>` spec's ([answer.md](answer.md)): a choice's
`credit`, `disableWrongChoices`, credit with `selectMultiple` (`matchPartial`), and what a choice
answer's submission records (`answer.choice-credit`, `answer.disable-wrong-choices`,
`answer.choice-response`). An answer with `<choice>` children makes the choice input
for them (`answer.choices`), and what is said here holds of it.

What every input shares is stated by the principles, and checked there, with choice inputs among
their cases; a statement here names the principle:

- a choice input binds only with `bindValueTo`, since its children are its choices; it shows the
  value it is bound to, and choosing asks that value to change; a binding that can never write is a
  warning at the input (INTERACTION-1.1); a change travels back to what the author or reader set
  (INTERACTION-1.2);
- choosing enters its value, and `valueChanged` says whether the reader did; a choice the same as
  the one it has isn't a change (INTERACTION-1.8);
- a bare reference to it is its value, and `<choiceInput extend="$ci"/>` is the input again, its
  choices, their order and what is chosen shared (REFERENCES-1.3); choices or `shuffleOrder` written
  on the extend are an error (REFERENCES-1.9); an attribute written on it, `inline` or a label,
  replaces the source's (REFERENCES-1.5);
- a shuffled order is a selection: made once, from the variant, the same in the same variant
  (CHOICES-1.1, CHOICES-1.6);
- its values are maths when every choice holds one math, texts otherwise (TYPES-2.1);
- `disabled` and `fixed` take no choice (INHERITANCE-1.4), and pass down from containers
  (INHERITANCE-1.5); its label is its `<label>` child, or its name with `labelIsName`
  (INHERITANCE-1.9);
- an `<updateValue>` sets it as an input would, its `newValue` the text of a choice (ACTIONS-1.2,
  ACTIONS-1.3), and `triggerWith="$ci"` fires each time the reader chooses (ACTIONS-1.1); a reload
  keeps what was chosen (SAVING-2.1);
- `inline` and `selectMultiple` are written literally (REFERENCES-1.11, TYPES-2.5); an input in a
  choice of an inline choice input is an error (REFERENCES-1.11);
- in an answer, it makes a choice answer, whose response is what is chosen (ANSWERS-1.2,
  ANSWERS-1.3); an award or a choice can only be copied (ANSWERS-2.2).

A result reads as the principle cases do: `shows` is what the document shows, where a choice input
shows the texts of the choices chosen, `[dog]` or `[cat, dog]`, and `[]` with none, whatever form it
is drawn in; a reference check is a reference's exact `value`. A `choose` step chooses as a reader
does, by a choice's text or its place as shown (the principles' README, "Steps"). A list property
the JavaScript core gives no value of its own (`$ci.selectedIndices`) is checked by its entries
(`$ci.selectedIndices[1]`), or by what it shows.

## Choosing

### choiceInput.choose: a choice input shows its choices, and the reader chooses one

**Statement.** A `<choiceInput>` shows its `<choice>` children as choices, drawn as a list of
buttons, with nothing chosen (unless one is preselected, choiceInput.preselect). The reader chooses
one; choosing another replaces it. `$ci` and `$ci.selectedValue` are the chosen choice's value, its
text (or its math, TYPES-2.1), and a blank `＿` while nothing is chosen (#3722). `$ci.selectedIndex`
is its place among the choices as shown, from 1, and a blank while nothing is chosen.
`$ci.selectedValues` and `$ci.selectedIndices` are the same as lists, of one entry or none, and
`$c.selected` says whether the choice `c` is the one chosen. Inside an answer, `$c.submitted` says
whether the answer's last submission chose `c`, false before a submission, and a bare `$c`, in text
or in a condition such as `<feedback condition="$c">`, is `$c.submitted` (#3979, #3755). A reload
keeps what was chosen (SAVING-2.1).

```yaml case
name: the reader chooses one choice, and every reference follows
doenetML: |
    <choiceInput name="ci">
      <choice name="c1">cat</choice>
      <choice name="c2">dog</choice>
      <choice name="c3">monkey</choice>
    </choiceInput>
    <p name="p">$ci|$ci.selectedValue|$ci.selectedIndex|$ci.selectedValues|$ci.selectedIndices|$c1.selected $c2.selected $c3.selected</p>
expect:
    shows: "[] ＿|＿|＿|||false false false"
    references:
        - { ref: $ci.inline, value: false }
        - { ref: $ci.shuffleOrder, value: false }
        - { ref: $ci.preserveLastChoice, value: false }
        - { ref: $ci.selectMultiple, value: false }
steps:
    - do: choose
      name: ci
      text: cat
      expect:
          shows: "[cat] cat|cat|1|cat|1|true false false"
          references:
              - { ref: $ci.selectedValue, value: cat }
              - { ref: "$ci.selectedIndices[1]", value: 1 }
              - { ref: "$ci.selectedValues[1]", value: cat }
    - do: choose
      name: ci
      text: monkey
      expect:
          shows: "[monkey] monkey|monkey|3|monkey|3|false false true"
          references:
              - { ref: $ci.selectedIndex, value: 3 }
              - { ref: "$ci.selectedValues[1]", value: monkey }
    - do: choose
      name: ci
      index: 2
      expect: { shows: "[dog] dog|dog|2|dog|2|false true false" }
    - do: reload
      expect: { shows: "[dog] dog|dog|2|dog|2|false true false" }
```

### choiceInput.select-multiple: with `selectMultiple` the reader chooses several

**Statement.** With `selectMultiple`, the reader chooses any number of the choices, drawn as
checkboxes: checking one adds it, unchecking it takes it away. `$ci.selectedValues` and
`$ci.selectedIndices` list the choices chosen, in the order the reader's choice sends them: as shown,
for checkboxes, and in the order picked, for a dropdown that takes several (`inline`). `$ci` is the
list of values chosen (REFERENCES-1.3; a choice answer's response is that list, ANSWERS-1.2), and
`$ci.selectedValue` and `$ci.selectedIndex` the first of them. A reload keeps them, in their order
(SAVING-2.1). A tag of one value, such as a `<point>`, made from `$ci`, or from any choice input's
`selectedValues`, is an error at load, as from any list, whatever is chosen (LISTS-1.3,
REFERENCES-2.2); one made from an entry, `$ci.selectedValues[1]`, isn't.

```yaml case
name: checking and unchecking choices, listed in the order shown
doenetML: |
    <choiceInput name="ci" selectMultiple>
      <choice name="c1">cat</choice>
      <choice name="c2">dog</choice>
      <choice name="c3">monkey</choice>
    </choiceInput>
    <p name="p">$ci|$ci.selectedValues|$ci.selectedIndices|$ci.selectedValue|$c1.selected $c2.selected $c3.selected</p>
expect:
    showsOf:
        - { name: ci, shows: "[]" }
steps:
    - do: choose
      name: ci
      text: [monkey]
      expect: { shows: "[monkey] monkey|monkey|3|monkey|false false true" }
    - do: choose
      name: ci
      text: [cat, monkey]
      expect:
          shows: "[cat, monkey] cat, monkey|cat, monkey|1, 3|cat|true false true"
          references:
              - { ref: "$ci.selectedValues[2]", value: monkey }
              - { ref: "$ci.selectedIndices[2]", value: 3 }
              - { ref: $ci.selectedIndex, value: 1 }
    - do: reload
      expect: { shows: "[cat, monkey] cat, monkey|cat, monkey|1, 3|cat|true false true" }
    - do: choose
      name: ci
      text: [monkey]
      expect: { shows: "[monkey] monkey|monkey|3|monkey|false false true" }
    - do: choose
      name: ci
      text: []
      expect:
          showsOf:
              - { name: ci, shows: "[]" }
```

```yaml case
name: a shuffled choice input with selectMultiple lists the choices chosen in the order shown
variants: [1, 2, 3]
doenetML: |
    <choiceInput name="ci" shuffleOrder selectMultiple><choice name="c1">cat</choice><choice name="c2">dog</choice><choice name="c3">monkey</choice><choice name="c4">mouse</choice></choiceInput>
    <p name="p">$ci.selectedIndices|$c1.selected $c2.selected $c3.selected $c4.selected|<boolean>$ci.selectedValues = $ci.choiceTexts</boolean></p>
    <p name="q"><boolean>$ci.selectedIndices[1] &lt; $ci.selectedIndices[2]</boolean> <boolean><indexOf type="text" target="$ci.selectedValues">$ci.choiceTexts</indexOf> = $ci.selectedIndices</boolean></p>
expect: { showsOf: [{ name: p, shows: "|false false false false|false" }], diagnostics: [{ level: info, marks: '$ci.selectedIndices[1]' }, { level: info, marks: '$ci.selectedIndices[2]' }] }
steps:
    - do: choose
      name: ci
      text: [cat, dog, monkey, mouse]
      expect: { showsOf: [{ name: p, shows: "1, 2, 3, 4|true true true true|true" }] }
    - do: choose
      name: ci
      text: [cat, mouse]
      expect: { showsOf: [{ name: p, shows: "«x», «y»|true false false true|false" }, { name: q, shows: "true true" }] }
    - do: reload
      expect: { showsOf: [{ name: p, shows: "«x», «y»|true false false true|false" }, { name: q, shows: "true true" }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$ci.selectedIndices[1]"'
            - 'no info at "$ci.selectedIndices[2]"'
```

```yaml case
name: a dropdown that takes several lists them in the order picked
doenetML: |
    <choiceInput name="ci" selectMultiple inline>
      <choice>cat</choice>
      <choice>dog</choice>
      <choice>monkey</choice>
    </choiceInput>
    <p name="p">$ci.selectedValues|$ci.selectedIndices</p>
expect:
    showsOf:
        - { name: ci, shows: "[]" }
steps:
    - do: choose
      name: ci
      text: [monkey, cat]
      expect: { shows: "[monkey, cat] monkey, cat|3, 1" }
    - do: reload
      expect: { shows: "[monkey, cat] monkey, cat|3, 1" }
```

```yaml case
name: a tag of one value made from a choice input with selectMultiple, or from any selectedValues, is an error at load, whatever is chosen, and one made from an entry of it isn't
principle: [LISTS-1.3, REFERENCES-2.2]
doenetML: |
    <choiceInput name="ci" selectMultiple><choice><math>(1,2)</math></choice><choice><math>(3,4)</math></choice></choiceInput>
    <choiceInput name="c1"><choice><math>(5,6)</math></choice><choice><math>(7,8)</math></choice></choiceInput>
    <p name="p">[<point extend="$ci"/>] [<math extend="$ci"/>] [<point copy="$ci.selectedValues"/>] [<point extend="$c1.selectedValues"/>]</p>
    <p name="q">[<point extend="$ci.selectedValues[1]"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }, { name: q, shows: "[＿]" }]
    diagnostics:
        - { level: error, marks: '<point extend="$ci"/>' }
        - { level: error, marks: '<math extend="$ci"/>' }
        - { level: error, marks: '<point copy="$ci.selectedValues"/>' }
        - { level: error, marks: '<point extend="$c1.selectedValues"/>' }
        - { level: info, marks: '<point extend="$ci.selectedValues[1]"/>' }
steps:
    - { do: choose, name: ci, index: [2], expect: { showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }, { name: q, shows: "[(3,4)]" }] } }
    - { do: choose, name: c1, index: 1, expect: { showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }] } }
expectedFailures:
    js:
        ref: "#5021, #3949"
        reason: "missing unless exactly one choice is chosen, with an info that comes and goes"
        fails:
            - "after the load: p shows"
            - "after step 1 (choose): p shows"
            - "after step 2 (choose): p shows"
            - "after the load: q shows"
            - 'no error at "<point extend=\"$ci\"/>"'
            - 'no error at "<math extend=\"$ci\"/>"'
            - 'no error at "<point copy=\"$ci.selectedValues\"/>"'
            - 'no error at "<point extend=\"$c1.selectedValues\"/>"'
            - 'after the load: unexpected info doenet-i0061 at "<point extend=\"$ci\"/>"'
            - 'unexpected info doenet-i0061 at "<point copy=\"$ci.selectedValues\"/>"'
            - 'after the load: unexpected info doenet-i0061 at "<point extend=\"$c1.selectedValues\"/>"'
            - 'after step 1 (choose): unexpected info doenet-i0061 at "<point extend=\"$c1.selectedValues\"/>"'
            - 'after step 1 (choose): no info at "<point extend=\"$ci.selectedValues[1]\"/>"'
            - 'after step 2 (choose): no info at "<point extend=\"$ci.selectedValues[1]\"/>"'
```

### choiceInput.inline: `inline` draws a dropdown, which chooses the same way

**Statement.** With `inline`, a choice input is drawn as a dropdown, which shows its `placeHolder`
while nothing is chosen. Nothing else changes: the reader chooses the same way, it holds the same
values, and everything said of a choice input holds of it. `$ci.inline` says which form it has,
`false` where it isn't written (PROPERTIES-2.1). An extend has its source's `inline`, the one written
on the source, not one an `<answer>` holding the source gives it, or one it writes, a dropdown of the
source's choices or a list of buttons of a dropdown's (REFERENCES-1.5). A dropdown shows its choices
as text, so an inline extend of a source with an input in a choice is an error at the extend
(REFERENCES-1.11).

```yaml case
name: a dropdown chooses as a list of buttons does, and an extend may change the form
doenetML: |
    <choiceInput name="ci" inline placeHolder="Choose an animal">
      <choice>cat</choice>
      <choice>dog</choice>
    </choiceInput>
    <choiceInput name="cb" extend="$ci" inline="false"/>
    <choiceInput name="cc" extend="$ci"/>
    <p name="p">$ci|$cb|$ci.inline $cb.inline $cc.inline</p>
expect:
    shows: "[] [] [] ＿|＿|true false true"
steps:
    - do: choose
      name: ci
      text: dog
      expect: { shows: "[dog] [dog] [dog] dog|dog|true false true" }
    - do: choose
      name: cb
      text: cat
      expect: { shows: "[cat] [cat] [cat] cat|cat|true false true" }
```

```yaml case
name: an extend takes the inline written on its source, and an inline extend of a source with an input in a choice is an error
doenetML: |
    <answer name="a" inline><choiceInput name="ci"><choice credit="1">cat</choice><choice>dog</choice></choiceInput></answer>
    <choiceInput name="cx" extend="$ci"/>
    <choiceInput name="l"><choice><textInput prefill="alpha"/></choice><choice>dog</choice></choiceInput>
    <choiceInput name="lx" extend="$l" inline/>
    <p name="p">$ci.inline $cx.inline</p>
expect:
    shows: "[answer] [] [] ⟦e0100⟧ true false"
    diagnostics:
        - { level: error, marks: '<choiceInput name="lx" extend="$l" inline/>' }
```

## The order of the choices

### choiceInput.order: the choices are shown in the order their children give them

**Statement.** A choice input's choices are its `<choice>` children, and those its other children
give, in the order given: a `<shuffle>` of choices gives them in an order drawn from the variant
(CHOICES-1.1), a `<sort>` sorted, a repeat one choice an iteration. A place, in `selectedIndex` and in
what the reader's choice sends, counts the choices in that order.

```yaml case
name: a shuffle of all but the last, and a sort, give the order shown
doenetML: |
    <choiceInput name="ci">
      <shuffle>
        <choice>cat</choice>
        <choice>dog</choice>
        <choice>monkey</choice>
      </shuffle>
      <choice>none of the above</choice>
    </choiceInput>
    <choiceInput name="s">
      <sort sortByProp="text">
        <choice>mouse</choice>
        <choice>dog</choice>
        <choice>cat</choice>
      </sort>
    </choiceInput>
    <p name="p">$ci|$ci.selectedIndex|$s|$s.selectedIndex</p>
expect:
    shows: "[] [] ＿|＿|＿|＿"
steps:
    - do: choose
      name: ci
      text: none of the above
      expect: { shows: "[none of the above] [] none of the above|4|＿|＿" }
    - do: choose
      name: s
      index: 1
      expect: { shows: "[none of the above] [cat] none of the above|4|cat|1" }
    - do: choose
      name: s
      text: mouse
      expect: { shows: "[none of the above] [mouse] none of the above|4|mouse|3" }
```

```yaml case
name: in a shuffle or a sort among the choices, selectedIndex is the place shown and each choice's selected follows it
variants: [1, 2, 3]
doenetML: |
    <choiceInput name="sh"><shuffle><choice name="e1">cat</choice><choice name="e2">dog</choice><choice name="e3">monkey</choice></shuffle><choice name="e4">none of the above</choice></choiceInput>
    <choiceInput name="so"><sort sortByProp="text"><choice name="f1">mouse</choice><choice name="f2">dog</choice><choice name="f3">cat</choice></sort></choiceInput>
    <p name="p">$e1.selected $e2.selected $e3.selected $e4.selected|$so.selectedIndex $f1.selected $f2.selected $f3.selected</p>
    <p name="q"><boolean><indexOf type="text" target="$sh">$sh.choiceTexts</indexOf> = $sh.selectedIndex</boolean></p>
expect: { showsOf: [{ name: p, shows: "false false false false|＿ false false false" }] }
steps:
    - do: choose
      name: sh
      text: monkey
      expect: { showsOf: [{ name: p, shows: "false false true false|＿ false false false" }, { name: q, shows: "true" }] }
    - do: choose
      name: so
      text: dog
      expect: { showsOf: [{ name: p, shows: "false false true false|2 false true false" }] }
    - do: choose
      name: so
      text: mouse
      expect: { showsOf: [{ name: p, shows: "false false true false|3 true false false" }] }
```

```yaml case
name: a repeat gives one choice an iteration, in its order, before a choice written after it
doenetML: |
    <choiceInput name="r">
      <repeat for="mouse dog cat" type="text" valueName="v"><choice>$v</choice></repeat>
      <choice>none</choice>
    </choiceInput>
    <p name="p">$r.choiceTexts|$r.selectedIndex|$r</p>
expect:
    shows: "[] mouse, dog, cat, none|＿|＿"
steps:
    - do: choose
      name: r
      text: cat
      expect: { shows: "[cat] mouse, dog, cat, none|3|cat" }
```

### choiceInput.shuffle: `shuffleOrder` shows the choices in an order drawn from the variant, kept through a reload

**Statement.** With `shuffleOrder`, a choice input shows its choices in an order drawn from the
document's variant (CHOICES-1.1), with `preserveLastChoice` all but the last, which stays last.
Each variant is a different order where the shuffle is the document's only selection (CHOICES-2.10):
two choices are shown in one order in one variant and the other order in the other, so without
`preserveLastChoice` the last choice moves. The order is drawn once, for all the choices written,
those in a `<conditionalContent>` too: a choice that comes or goes leaves the others in the order
they were in. The order is the
same through a reload (SAVING-2.1), and an extend shows the same order, its `shuffleOrder` the source's (REFERENCES-1.3). A choice's
place, `$ci.selectedIndex`, is where it is shown, and `$ci.choiceTexts` lists the choices' texts in
the order shown. `$ci.shuffleOrder` and `$ci.preserveLastChoice` are the attributes' values, `false`
where they aren't written (PROPERTIES-2.1).

```yaml case
name: a shuffled choice input chooses the choice drawn, and keeps its order through a reload
variants: [1, 2, 3]
doenetML: |
    <choiceInput name="ci" shuffleOrder>
      <choice>a</choice>
      <choice>b</choice>
      <choice>c</choice>
      <choice>d</choice>
      <choice>e</choice>
    </choiceInput>
    <choiceInput name="cx" extend="$ci"/>
    <p name="p">$ci|$ci.choiceTexts|$cx.choiceTexts</p>
expect:
    shows: "[] [] ＿|«order»|«order»"
    references:
        - { ref: $ci.shuffleOrder, value: true }
        - { ref: $ci.preserveLastChoice, value: false }
        - { ref: $cx.shuffleOrder, value: true }
steps:
    - do: choose
      name: ci
      text: c
      expect: { shows: "[c] [c] c|«order»|«order»" }
    - do: reload
      expect: { shows: "[c] [c] c|«order»|«order»" }
    - do: choose
      name: cx
      text: e
      expect: { shows: "[e] [e] e|«order»|«order»" }
```

```yaml case
name: a shuffled choice input's selectedIndex is the place shown, each choice's selected follows it, and its extends agree
variants: [1, 2, 3]
doenetML: |
    <choiceInput name="ci" inline shuffleOrder>
      <choice name="c1">cat</choice><choice name="c2">dog</choice><choice name="c3">monkey</choice><choice name="c4">mouse</choice>
    </choiceInput>
    <choiceInput name="cx" extend="$ci" inline="false"/>
    <choiceInput name="cy" extend="$cx"/>
    <p name="p">$ci.selectedIndex $cx.selectedIndex $cy.selectedIndex $c1.selected $c2.selected $c3.selected $c4.selected $cy.inline $cy.shuffleOrder</p>
    <p name="q"><boolean><indexOf type="text" target="$ci">$ci.choiceTexts</indexOf> = $ci.selectedIndex</boolean></p>
expect: { showsOf: [{ name: p, shows: "＿ ＿ ＿ false false false false false true" }] }
steps:
    - do: choose
      name: ci
      text: dog
      expect: { showsOf: [{ name: p, shows: "«i» «i» «i» false true false false false true" }, { name: q, shows: "true" }] }
    - do: choose
      name: cy
      text: mouse
      expect: { showsOf: [{ name: p, shows: "«j» «j» «j» false false false true false true" }, { name: q, shows: "true" }] }
    - do: reload
      expect: { showsOf: [{ name: p, shows: "«j» «j» «j» false false false true false true" }, { name: q, shows: "true" }] }
```

```yaml case
name: a shuffle of ten choices shows each choice once, in an order other than the written one
variants: [1, 2, 3, 4, 5]
doenetML: |
    <choiceInput name="ci" shuffleOrder>
      <choice>a</choice><choice>b</choice><choice>c</choice><choice>d</choice><choice>e</choice>
      <choice>f</choice><choice>g</choice><choice>h</choice><choice>i</choice><choice>j</choice>
    </choiceInput>
    <p name="p"><sort>$ci.choiceTexts</sort> | $ci.numChoices | <boolean>$ci.choiceTexts[1] = a and $ci.choiceTexts[2] = b and $ci.choiceTexts[3] = c and $ci.choiceTexts[4] = d and $ci.choiceTexts[5] = e and $ci.choiceTexts[6] = f and $ci.choiceTexts[7] = g and $ci.choiceTexts[8] = h and $ci.choiceTexts[9] = i and $ci.choiceTexts[10] = j</boolean></p>
expect: { shows: "[] a, b, c, d, e, f, g, h, i, j | 10 | false" }
```

```yaml case
principle: CHOICES-2.10
name: two shuffled choices are shown in one order in one variant and the other in the other, the last moving
doenetML: |
    <choiceInput name="ci" shuffleOrder preserveLastChoice="false"><choice>a</choice><choice>b</choice></choiceInput>
    <p name="p">$ci.choiceTexts | <sort>$ci.choiceTexts</sort></p>
expect: {}
steps:
    - { do: load, variant: 1, expect: { showsOf: [{ name: p, shows: "«x», «y» | a, b" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«y», «x» | a, b" }] } }
```

```yaml case
principle: CHOICES-2.10
name: with preserveLastChoice the last stays last, and the two variants show the others in both orders
doenetML: |
    <choiceInput name="ci" shuffleOrder preserveLastChoice><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
    <p name="p">$ci.choiceTexts | <sort>$ci.choiceTexts</sort></p>
expect: {}
steps:
    - { do: load, variant: 1, expect: { showsOf: [{ name: p, shows: "«x», «y», c | a, b, c" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«y», «x», c | a, b, c" }] } }
```

```yaml case
name: preserveLastChoice keeps the last choice last
variants: [1, 2, 3]
doenetML: |
    <choiceInput name="ci" shuffleOrder preserveLastChoice>
      <choice>a</choice>
      <choice>b</choice>
      <choice>c</choice>
      <choice>none of these</choice>
    </choiceInput>
    <p name="p">$ci.choiceTexts</p>
expect:
    shows: "[] «first», none of these"
    references:
        - { ref: $ci.preserveLastChoice, value: true }
steps:
    - do: choose
      name: ci
      index: 4
      expect:
          shows: "[none of these] «first», none of these"
          references:
              - { ref: $ci.selectedIndex, value: 4 }
```

```yaml case
principle: CHOICES-2.10
name: two shuffled choice inputs give four variants, all different, and choice inputs that aren't shuffled add none
doenetML: |
    <choiceInput name="c1" shuffleOrder><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput name="c2" shuffleOrder inline><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput name="c3"><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput name="c4" inline><choice>a</choice><choice>b</choice></choiceInput>
    <p name="p">$c1.choiceTexts | $c2.choiceTexts</p><p name="q">$c3.choiceTexts | $c4.choiceTexts</p>
expect: { numVariants: 4, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "a, b | a, b" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "a, b | a, b" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "a, b | a, b" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: q, shows: "a, b | a, b" }] } }
```

```yaml case
principle: CHOICES-2.10
name: a shuffled choice input of three choices has a variant for each of their six orders, and each place chooses the choice shown there
doenetML: |
    <choiceInput name="ci" shuffleOrder><choice>red</choice><choice>blue</choice><choice>green</choice></choiceInput>
    <p name="p">$ci.choiceTexts</p><p name="q"><sort>$ci.choiceTexts</sort></p><p name="v">$ci</p>
expect: { variantNames: [a, b, c, d, e, f], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "blue, green, red" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«x2», «y2», «z2»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x2»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y2»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z2»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«x3», «y3», «z3»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x3»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y3»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z3»" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«x4», «y4», «z4»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x4»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y4»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z4»" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«x5», «y5», «z5»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x5»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y5»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z5»" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«x6», «y6», «z6»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x6»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y6»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z6»" }] } }
    - { do: load, variant: 7, expect: { variant: 1, showsOf: [{ name: p, shows: "«x», «y», «z»" }, { name: p, shows: "«a»" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z»" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x»" }] } }
```

```yaml case
principle: CHOICES-2.10
name: choices written with copy are shuffled and counted as written ones
doenetML: |
    <choice name="red">red</choice><choice name="blue">blue</choice><choice name="green">green</choice>
    <choiceInput name="ci" shuffleOrder><choice copy="$red"/><choice copy="$blue"/><choice copy="$green"/></choiceInput>
    <p name="p">$ci.choiceTexts</p><p name="q"><sort>$ci.choiceTexts</sort></p><p name="v">$ci</p>
expect: { variantNames: [a, b, c, d, e, f], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "blue, green, red" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«x2», «y2», «z2»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x2»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y2»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z2»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«x3», «y3», «z3»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x3»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y3»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z3»" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«x4», «y4», «z4»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x4»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y4»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z4»" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«x5», «y5», «z5»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x5»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y5»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z5»" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«x6», «y6», «z6»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x6»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y6»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z6»" }] } }
    - { do: load, variant: 7, expect: { variant: 1, showsOf: [{ name: p, shows: "«x», «y», «z»" }, { name: p, shows: "«a»" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y»" }] } }
    - { do: choose, name: ci, index: 3, expect: { showsOf: [{ name: v, shows: "«z»" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x»" }] } }
```

```yaml case
principle: CHOICES-2.10
name: selections in the choices of a shuffled choice input are counted with its orders
doenetML: |
    <choiceInput name="ci" shuffleOrder><choice><selectFromSequence from="1" to="2" name="n"/></choice><choice>a</choice></choiceInput>
    <p name="p">$ci.choiceTexts</p><p name="q"><boolean>$n = 1 or $n = 2</boolean></p><p name="v">$ci</p>
expect: { variantNames: [a, b, c, d], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«x2», «y2»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x2»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y2»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«x3», «y3»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x3»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y3»" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«x4», «y4»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: q, shows: "true" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x4»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y4»" }] } }
    - { do: load, variant: 5, expect: { variant: 1, showsOf: [{ name: p, shows: "«x», «y»" }, { name: p, shows: "«a»" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x»" }] } }
    - { do: choose, name: ci, index: 2, expect: { showsOf: [{ name: v, shows: "«y»" }] } }
    - { do: choose, name: ci, index: 1, expect: { showsOf: [{ name: v, shows: "«x»" }] } }
```

```yaml case
# «o» is which of each two of a, c, d and e comes first: it stays as x comes and goes.
name: a choice in a conditionalContent that comes and goes leaves the other shuffled choices in their order
principle: CHOICES-1.1
variants: [1, 2, 3, 4]
doenetML: |
    <booleanInput name="b"/>
    <choiceInput name="ci" shuffleOrder><choice>a</choice><choice>c</choice><choice>d</choice><choice>e</choice><conditionalContent condition="$b"><choice>x</choice></conditionalContent></choiceInput>
    <setup><list name="l" type="text">$ci.choiceTexts</list></setup>
    <p name="n">$ci.numChoices</p>
    <p name="p"><boolean><indexOf target="a">$l</indexOf> < <indexOf target="c">$l</indexOf></boolean> <boolean><indexOf target="a">$l</indexOf> < <indexOf target="d">$l</indexOf></boolean> <boolean><indexOf target="a">$l</indexOf> < <indexOf target="e">$l</indexOf></boolean> <boolean><indexOf target="c">$l</indexOf> < <indexOf target="d">$l</indexOf></boolean> <boolean><indexOf target="c">$l</indexOf> < <indexOf target="e">$l</indexOf></boolean> <boolean><indexOf target="d">$l</indexOf> < <indexOf target="e">$l</indexOf></boolean></p>
expect: { showsOf: [{ name: n, shows: "4" }, { name: p, shows: "«o»" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: n, shows: "5" }, { name: p, shows: "«o»" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: n, shows: "4" }, { name: p, shows: "«o»" }] } }
expectedFailures:
    js:
        ref: "#4821"
        reason: "all the choices are shuffled again"
        fails:
            - "after step 1 (setBoolean) (variant 1): p shows"
            - "after step 1 (setBoolean) (variant 3): p shows"
            - "after step 1 (setBoolean) (variant 4): p shows"
```

## Starting chosen

### choiceInput.preselect: `preselectChoice` and `preSelect` choose a choice to start from

**Statement.** `preselectChoice="n"` starts the choice input with its `n`-th choice as shown chosen;
an `n` that names no choice chooses none. A `<choice preSelect>` starts chosen instead, winning over
`preselectChoice`; of several, in an input that chooses one, the first as shown, and with
`selectMultiple`, every one (#3725). What is ignored is a warning at the ignored attribute
(DIAGNOSTICS-2.8): a `preselectChoice` a `preSelect` wins over, a `preSelect` after the first shown
in an input that chooses one (each of them where the input is shuffled, for which is shown first
differs by variant, and the diagnostics don't: the warning says that only the first shown counts),
and a `preselectChoice` or `preSelect` in an input with `bindValueTo`, whose binding decides what is
chosen (choiceInput.bind). A `preselectChoice` written as an `n` that names no choice is an error at
it (DIAGNOSTICS-2.8), and one whose value can change an info (DIAGNOSTICS-2.9). What starts chosen
isn't an entry: `valueChanged` is `false` until the reader chooses (INTERACTION-1.8). The reader's
choice replaces it, and a reload keeps the reader's choice (SAVING-2.1).

```yaml case
name: preselectChoice and preSelect start a choice chosen, and the reader's choice replaces it
doenetML: |
    <choiceInput name="a" preselectChoice="2"><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>
    <choiceInput name="b"><choice>cat</choice><choice>dog</choice><choice preSelect>monkey</choice></choiceInput>
    <p name="p">$a $a.valueChanged|$b</p>
expect:
    shows: "[dog] [monkey] dog false|monkey"
steps:
    - do: choose
      name: a
      text: cat
      expect: { shows: "[cat] [monkey] cat true|monkey" }
    - do: reload
      expect: { shows: "[cat] [monkey] cat true|monkey" }
```

```yaml case
name: a preSelect wins over preselectChoice, and the first of several preSelect choices, each ignored one a warning
doenetML: |
    <choiceInput name="c" preselectChoice="1"><choice>cat</choice><choice preSelect>dog</choice><choice>monkey</choice></choiceInput>
    <choiceInput name="d"><choice>cat</choice><choice preSelect>dog</choice><choice preSelect="true">monkey</choice></choiceInput>
    <p name="p">$c|$d</p>
expect:
    shows: "[dog] [dog] dog|dog"
    diagnostics:
        - { level: warning, marks: 'preselectChoice="1"' }
        - { level: warning, marks: 'preSelect="true"' }
expectedFailures:
    js:
        ref: "#3750"
        reason: "no warning at the ignored preselectChoice or preSelect"
        fails:
            - 'after the load: no warning at "preselectChoice=\"1\""'
            - 'after the load: no warning at "preSelect=\"true\""'
```

```yaml case
name: in a shuffled input, preselectChoice counts places as shown, and of several preSelect choices the first shown starts chosen, with a warning at each
variants: [1, 2, 3]
doenetML: |
    <choiceInput name="a" shuffleOrder preselectChoice="2"><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>
    <choiceInput name="b" shuffleOrder><choice preSelect>cat</choice><choice preSelect>dog</choice></choiceInput>
    <p name="p">$a.choiceTexts|$a.selectedIndex|$b.choiceTexts|$b.selectedIndex</p>
expect:
    shows: "[«a2»] [«b1»] «a1», «a2», «a3»|2|«b1», «b2»|1"
    diagnostics:
        - { level: warning, marks: preSelect }
        - { level: warning, marks: preSelect }
expectedFailures:
    js:
        ref: "#3750"
        reason: "no warning at the ignored preSelect"
        fails:
            - 'after the load (variant 1): no warning at "preSelect"'
            - 'after the load (variant 2): no warning at "preSelect"'
            - 'after the load (variant 3): no warning at "preSelect"'
    cells:
        ref: "#5180"
        reason: "which preSelect is ignored follows the order drawn at the load, and there is no warning (the choice made is right)"
        fails:
            - 'no warning at "preSelect"'
```

```yaml case
name: preselectChoice naming no choice chooses none, an error at it
doenetML: |
    <choiceInput name="e" preselectChoice="5"><choice>cat</choice><choice>dog</choice></choiceInput>
    <p name="p">$e.selectedIndex</p>
expect:
    shows: "[] ⟦⟧ ＿"
    diagnostics:
        - { level: error, marks: 'preselectChoice="5"' }
steps:
    - do: choose
      name: e
      text: dog
      expect:
          shows: "[dog] ⟦⟧ 2"
          diagnostics:
              - { level: error, marks: 'preselectChoice="5"' }
expectedFailures:
    js:
        ref: "#5234, #3727"
        reason: "selectedIndex is 5, and no diagnostic"
        fails:
            - "after the load: shows"
            - "after step 1 (choose): shows"
            - 'no error at "preselectChoice=\"5\""'
```

```yaml case
name: preselectChoice from a value that can change, naming no choice, is an info
doenetML: |
    <mathInput name="n" prefill="7"/>
    <choiceInput name="e" preselectChoice="$n"><choice>cat</choice><choice>dog</choice></choiceInput>
    <p name="p">$e.selectedIndex</p>
expect:
    shows: "[7] [] ＿"
    diagnostics:
        - { level: info, marks: preselectChoice="$n" }
expectedFailures:
    js:
        ref: "#3727"
        reason: "selectedIndex is 7 though nothing is chosen, and no info (#3750)"
        fails:
            - "after the load: shows"
            - 'no info at "preselectChoice=\"$n\"'
```

```yaml case
name: with bindValueTo, the binding decides, and a preselectChoice or preSelect is a warning
doenetML: |
    <textInput name="t" prefill="dog"/>
    <choiceInput name="e" bindValueTo="$t" preselectChoice="1"><choice>cat</choice><choice>dog</choice></choiceInput>
    <choiceInput name="f" bindValueTo="$t"><choice preSelect>cat</choice><choice>dog</choice></choiceInput>
expect:
    shows: "[dog] [dog] [dog]"
    diagnostics:
        - { level: warning, marks: preselectChoice="1" }
        - { level: warning, marks: preSelect }
steps:
    - do: choose
      name: e
      text: cat
      expect:
          shows: "[cat] [cat] [cat]"
          diagnostics:
              - { level: warning, marks: preselectChoice="1" }
              - { level: warning, marks: preSelect }
expectedFailures:
    js:
        ref: "#3750"
        reason: "no warning at the ignored preselectChoice or preSelect"
        fails:
            - 'no warning at "preselectChoice=\"1\"'
            - 'no warning at "preSelect"'
```

```yaml case
name: with selectMultiple, every preSelect choice starts chosen
doenetML: |
    <choiceInput name="ci" selectMultiple><choice preSelect>cat</choice><choice>dog</choice><choice preSelect>monkey</choice></choiceInput>
    <p name="p">$ci.selectedValues</p>
expect:
    shows: "[cat, monkey] cat, monkey"
steps:
    - do: choose
      name: ci
      text: [dog]
      expect: { shows: "[dog] dog" }
expectedFailures:
    js:
        ref: "#3725"
        reason: "only the first preSelect choice starts chosen"
        fails:
            - "after the load: shows"
```

## Disabled choices

### choiceInput.choice-disabled: a disabled choice can't be chosen

**Statement.** A `<choice disabled>` is drawn disabled, and the reader can't choose it: a choice of
it changes nothing, and the choice chosen before stays chosen (#3724). The other choices are chosen
as ever. `$c.disabled` says whether the choice is disabled. A choice input that is itself
`disabled` or `fixed` takes no choice at all (INHERITANCE-1.4).

```yaml case
name: choosing a disabled choice changes nothing
doenetML: |
    <choiceInput name="ci" inline placeHolder="Choose an animal">
      <choice name="c1">cat</choice>
      <choice name="c2">dog</choice>
      <choice name="c3" disabled>monkey</choice>
    </choiceInput>
    <p name="p">$ci|$c1.disabled $c3.disabled</p>
expect:
    shows: "[] ＿|false true"
steps:
    - do: choose
      name: ci
      text: dog
      expect: { shows: "[dog] dog|false true" }
    - do: choose
      name: ci
      text: monkey
      expect: { shows: "[dog] dog|false true" }
    - do: choose
      name: ci
      text: cat
      expect: { shows: "[cat] cat|false true" }
expectedFailures:
    js:
        ref: "#3724"
        reason: "choosing the disabled choice clears the selection"
        fails:
            - "after step 2 (choose): shows"
```

```yaml case
name: a choice disabled by a reference, or by a comparison, follows it
principle: [ATTRIBUTES-1.2, ATTRIBUTES-1.3]
doenetML: |
    <booleanInput name="z"/><number name="n">1</number>
    <choiceInput name="ci"><choice name="c" disabled="$z">p</choice><choice>q</choice></choiceInput>
    <choiceInput name="cj"><choice name="d" disabled="$n = 1">p</choice><choice>q</choice></choiceInput>
    <p name="p">$ci|$cj|$c.disabled $d.disabled</p>
expect:
    showsOf: [{ name: p, shows: "＿|＿|false true" }]
steps:
    - { do: choose, name: ci, text: p, expect: { showsOf: [{ name: p, shows: "p|＿|false true" }] } }
    - { do: choose, name: ci, text: q, expect: { showsOf: [{ name: p, shows: "q|＿|false true" }] } }
    - { do: setBoolean, name: z, value: true, expect: { showsOf: [{ name: p, shows: "q|＿|true true" }] } }
    - { do: choose, name: ci, text: p, expect: { showsOf: [{ name: p, shows: "q|＿|true true" }] } }
expectedFailures:
    js:
        ref: "#3724"
        reason: "choosing the disabled choice clears the selection"
        fails:
            - "after step 4 (choose): p shows"
```

## Binding and writing

### choiceInput.bind: bound to a value, a choice input shows the choice that value names

**Statement.** A choice input bound to a value with `bindValueTo` (INTERACTION-1.1) shows chosen the
choice that value names, and choosing writes that choice's value to it. A text names the choice
whose text is the same, letter case and the spaces around it ignored (#3695): a text naming no
choice shows none chosen, and the value keeps it. Choosing writes the choice's text. A math names
the choice a math choice equals, or a text choice whose text is the math's text, and choosing
writes the choice's math, or its text read as a math. With `selectMultiple`, a text is split at its
commas, and each item names a choice so: an item naming none is passed over, a choice named
twice is chosen once, and the choices named are chosen in the order shown; choosing writes the texts of the choices chosen, in the order shown, with
`, ` between them. Bound to another choice input with `selectMultiple`, or to its
`selectedValues`, the two hold the same choices: one chosen or unchosen in either is so in both, and
unchoosing everything clears both. A choice input bound to a value that can't change, a `fixed` one, is a warning at
load (INTERACTION-1.1): choosing snaps back to the choice the value names.

```yaml case
name: a choice input with selectMultiple bound to another holds the same choices, and unchoosing everything in either clears both
doenetML: |
    <choiceInput name="c" selectMultiple><choice>red</choice><choice>blue</choice></choiceInput>
    <choiceInput name="d" selectMultiple bindValueTo="$c"><choice>red</choice><choice>blue</choice></choiceInput>
    <choiceInput name="e" selectMultiple bindValueTo="$c.selectedValues"><choice>red</choice><choice>blue</choice></choiceInput>
    <p name="p">$c.selectedIndices|$d.selectedIndices|$e.selectedIndices</p>
expect: { showsOf: [{ name: p, shows: "||" }] }
steps:
    - { do: choose, name: c, index: [1, 2], expect: { showsOf: [{ name: p, shows: "1, 2|1, 2|1, 2" }] } }
    - { do: choose, name: d, index: [2], expect: { showsOf: [{ name: p, shows: "2|2|2" }] } }
    - { do: choose, name: d, index: [], expect: { showsOf: [{ name: p, shows: "||" }] } }
    - { do: choose, name: e, index: [1], expect: { showsOf: [{ name: p, shows: "1|1|1" }] } }
    - { do: choose, name: e, index: [], expect: { showsOf: [{ name: p, shows: "||" }] } }
    - { do: choose, name: d, index: [1], expect: { showsOf: [{ name: p, shows: "1|1|1" }] } }
    - { do: choose, name: c, index: [], expect: { showsOf: [{ name: p, shows: "||" }] } }
expectedFailures:
    js:
        ref: "#5965"
        reason: "unchoosing everything is refused, and unchoosing one of two is undone"
        fails:
            - "after step"
    cells:
        ref: "#5965"
        reason: "a choice input bound to another with selectMultiple is refused"
        fails:
            - "after the load"
            - "after step"
```

```yaml case
name: bound to a text input, matching its text in any case
doenetML: |
    <choiceInput name="ci" bindValueTo="$ti">
      <choice>caT</choice>
      <choice>  dog </choice>
      <choice><text>Monkey</text></choice>
    </choiceInput>
    <textInput name="ti" prefill="monkey"/>
    <p name="p">$ci</p>
expect:
    shows: "[Monkey] [monkey] Monkey"
steps:
    - do: choose
      name: ci
      text: caT
      expect: { shows: "[caT] [caT] caT" }
    - do: typeText
      name: ti
      value: Dog
      expect: { shows: "[dog] [Dog] dog" }
    - do: typeText
      name: ti
      value: no cat
      expect: { shows: "[] [no cat] ＿" }
    - do: typeText
      name: ti
      value: "  monKey   "
      expect: { shows: "[Monkey] [  monKey   ] Monkey" }
    - do: reload
      expect: { shows: "[Monkey] [  monKey   ] Monkey" }
```

```yaml case
name: with selectMultiple, bound to a text of items separated by commas
doenetML: |
    <choiceInput name="ci" bindValueTo="$ti" selectMultiple>
      <choice>caT</choice>
      <choice>dog</choice>
      <choice>Monkey</choice>
    </choiceInput>
    <textInput name="ti" prefill="monkey"/>
expect:
    shows: "[Monkey] [monkey]"
steps:
    - do: choose
      name: ci
      text: [caT, Monkey]
      expect: { shows: "[caT, Monkey] [caT, Monkey]" }
    - do: typeText
      name: ti
      value: "cat   ,DOG"
      expect: { shows: "[caT, dog] [cat   ,DOG]" }
    - do: typeText
      name: ti
      value: dog, no monkey,   CAT
      expect: { shows: "[caT, dog] [dog, no monkey,   CAT]" }
    - do: typeText
      name: ti
      value: dog,  DOG
      expect: { shows: "[dog] [dog,  DOG]" }
```

```yaml case
name: bound and shuffled, the choices a text names are chosen, and written, in the order shown
# The first variant is the one the visibility check (#3307) loads: in it neither input's drawn order is the written one or its reverse, which that check cannot tell from a leak.
variants: [3, 7, 9]
doenetML: |
    <p name="o">$ci.choiceTexts</p>
    <choiceInput name="ci" bindValueTo="$ti" shuffleOrder selectMultiple><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>
    <textInput name="ti" prefill="monkey"/>
    <choiceInput name="cs" bindValueTo="$ts" shuffleOrder><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>
    <textInput name="ts" prefill="monkey"/>
    <choiceInput name="cx" extend="$cs" inline/>
    <p name="q"><boolean>$ci.selectedIndices[1] &lt; $ci.selectedIndices[2]</boolean> <boolean><indexOf type="text" target="$cs">$cs.choiceTexts</indexOf> = $cs.selectedIndex</boolean> <boolean>$cx.selectedIndex = $cs.selectedIndex</boolean></p>
expect: { showsOf: [{ name: o, shows: "«a», «b», «c»" }, { name: ti, shows: "[monkey]" }], diagnostics: [{ level: info, marks: '$ci.selectedIndices[1]' }, { level: info, marks: '$ci.selectedIndices[2]' }] }
steps:
    - do: choose
      name: ci
      text: [cat, dog, monkey]
      expect: { showsOf: [{ name: o, shows: "«a», «b», «c»" }, { name: ti, shows: "[«a», «b», «c»]" }] }
    - do: typeText
      name: ti
      value: dog, cat
      expect: { showsOf: [{ name: q, shows: "true true true" }] }
    - do: typeText
      name: ts
      value: dog
      expect: { showsOf: [{ name: cs, shows: "[dog]" }, { name: q, shows: "true true true" }] }
    - do: choose
      name: cx
      text: cat
      expect: { showsOf: [{ name: ts, shows: "[cat]" }, { name: q, shows: "true true true" }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$ci.selectedIndices[1]"'
            - 'no info at "$ci.selectedIndices[2]"'
    cells:
        ref: "#2995, #5180"
        reason: "parked, feature work: selectMultiple with bindValueTo and shuffled choices is refused loudly (choice_input.rs `bound_chosen`, cells-unsupported); TextItemsNamed and its inverse read the choices as written, not as shown; no info at load where a reader could cause it"
        fails:
            - 'after the load (variant 3): o shows'
            - 'after step 1 (choose) (variant 3): Error: "ci" is a <_error>: a choose step chooses in a choice input'
            - 'after the load (variant 7): o shows'
            - 'after step 1 (choose) (variant 7): Error: "ci" is a <_error>: a choose step chooses in a choice input'
            - 'after the load (variant 9): o shows'
            - 'after step 1 (choose) (variant 9): Error: "ci" is a <_error>: a choose step chooses in a choice input'
            - 'unexpected error cells-unsupported at "<choiceInput name=\"ci\" bindValueTo=\"$ti\" shuffleOrder selectMultiple><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>"'
```

```yaml case
name: bound to a math input, a math names a math choice or a text choice with its text
doenetML: |
    <choiceInput name="ci" bindValueTo="$mi">
      <choice><math>x^2/2</math></choice>
      <choice><m>y</m></choice>
      <choice>3</choice>
      <choice><text>1/e^x</text></choice>
    </choiceInput>
    <mathInput name="mi" prefill="y"/>
    <p name="p">$ci.selectedIndex</p>
expect:
    shows: "[y] [y] 2"
steps:
    - do: choose
      name: ci
      index: 1
      expect:
          showsOf:
              - { name: ci, shows: "[x²/2]" }
              - { name: p, shows: "1" }
          references:
              - { ref: $mi, value: "x^2/2" }
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "[3] [3] 3" }
    - do: typeMath
      name: mi
      value: "e^{-x}"
      expect:
          showsOf:
              - { name: ci, shows: "[]" }
              - { name: p, shows: "＿" }
    - do: typeMath
      name: mi
      value: "1/e^x"
      expect:
          showsOf:
              - { name: ci, shows: "[1/e^x]" }
              - { name: p, shows: "4" }
    - do: choose
      name: ci
      index: 2
      expect:
          showsOf:
              - { name: ci, shows: "[y]" }
              - { name: p, shows: "2" }
          references:
              - { ref: $mi, value: y }
```

```yaml case
name: bound to a fixed text, a warning, and choosing snaps back
doenetML: |
    <choiceInput name="ci" bindValueTo="$t">
      <choice>cat</choice>
      <choice>dog</choice>
      <choice>monkey</choice>
    </choiceInput>
    <text name="t" fixed>monkey</text>
    <choiceInput name="free"><choice>a</choice><choice>b</choice></choiceInput>
expect:
    shows: "[monkey] monkey []"
    diagnostics:
        - { level: warning, marks: 'bindValueTo="$t"' }
steps:
    - do: choose
      name: ci
      text: cat
      expect:
          shows: "[monkey] monkey []"
          diagnostics:
              - { level: warning, marks: 'bindValueTo="$t"' }
    - do: choose
      name: free
      text: b
      expect:
          shows: "[monkey] monkey [b]"
          diagnostics:
              - { level: warning, marks: 'bindValueTo="$t"' }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding: choosing snaps back silently"
        fails:
            - 'after the load: no warning at "bindValueTo=\"$t\""'
            - 'after step 1 (choose): no warning at "bindValueTo=\"$t\""'
            - 'after step 2 (choose): no warning at "bindValueTo=\"$t\""'
```

### choiceInput.write: a value written to a choice input from elsewhere chooses the choice it names

**Statement.** A value written to a choice input from elsewhere, by an entry in an input bound to
`$ci`, `$ci.selectedValue` or an entry of `$ci.selectedValues`, or by an `<updateValue>`
(ACTIONS-1.3), chooses the choice whose text it is, as a bound value names one (choiceInput.bind).
One naming no choice is refused: the entry snaps back and nothing changes, with no diagnostic
(INTERACTION-1.1, #3695). An `<updateValue>` naming no choice can never act when the DoenetML fixes
the choices and its `newValue` is written: an error at load, at it, with an error box in its place;
when the choices or a choice's text can change, it is an info at it, at load, and a click while it
names none changes nothing (ACTIONS-1.3). A place written to `$ci.selectedIndex` or an entry of
`$ci.selectedIndices` chooses the choice shown there, and a place naming no choice is refused the
same way (#3721). With `selectMultiple`, an entry replaces the choice it held, the choices chosen
listed in the order shown, and an entry naming a choice already chosen leaves it chosen once.

```yaml case
name: a text or a place written to a choice input chooses the choice it names, and one naming none is refused
doenetML: |
    <choiceInput name="ci"><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
    <textInput name="a">$ci</textInput>
    <textInput name="b">$ci.selectedValue</textInput>
    <mathInput name="c">$ci.selectedIndex</mathInput>
    <mathInput name="d" list>$ci.selectedIndices</mathInput>
    <p name="p">$ci</p>
expect:
    shows: "[] [] [] [] [] ＿"
steps:
    - do: typeText
      name: a
      value: maybe
      expect: { shows: "[maybe] [maybe] [maybe] [3] [3] maybe" }
    - do: typeText
      name: a
      value: nothing
      expect: { shows: "[maybe] [maybe] [maybe] [3] [3] maybe" }
    - do: typeText
      name: b
      value: NO
      expect: { shows: "[no] [no] [no] [2] [2] no" }
    - do: typeMath
      name: c
      value: "4"
      expect: { shows: "[no] [no] [no] [2] [2] no" }
    - do: typeMath
      name: c
      value: "1"
      expect: { shows: "[yes] [yes] [yes] [1] [1] yes" }
    - do: typeMath
      name: d
      value: "3"
      expect: { shows: "[maybe] [maybe] [maybe] [3] [3] maybe" }
expectedFailures:
    js:
        ref: "#3721"
        reason: "a place naming no choice, written to selectedIndex, chooses none"
        fails:
            - "after step 4 (typeMath): shows"
```

```yaml case
name: an updateValue naming no choice, where a choice's text can change, is an info at load, and chooses it once it is there
doenetML: <textInput name="t" prefill="x"/><choiceInput name="ci"><choice>a</choice><choice>$t</choice></choiceInput><p>$ci</p><updateValue name="uv" target="$ci" newValue="c"/>
expect: { shows: "[x] [] ＿", diagnostics: [{ level: info, marks: <updateValue name="uv" target="$ci" newValue="c"/> }] }
steps:
    - do: click
      name: uv
      expect:
          shows: "[x] [] ＿"
    - do: typeText
      name: t
      value: c
      expect: { shows: "[c] [] ＿" }
    - do: click
      name: uv
      expect: { shows: "[c] [c] c" }
expectedFailures:
    js:
        ref: "#2706, #3949"
        reason: "a choice input target is ignored, with a warning that it has no value (w0044); no info at load where a reader could cause it"
        fails:
            - 'after step 3 (click): shows'
            - 'no info at "<updateValue name=\"uv\" target=\"$ci\" newValue=\"c\"/>"'
            - 'unexpected warning doenet-w0044 at "<updateValue name=\"uv\" target=\"$ci\" newValue=\"c\"/>"'
```

```yaml case
name: with selectMultiple, an entry of the lists replaces the choice it held
doenetML: |
    <choiceInput name="ci" selectMultiple><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
    <textInput name="a">$ci.selectedValues[1]</textInput>
    <textInput name="b">$ci.selectedValues[2]</textInput>
    <mathInput name="d">$ci.selectedIndices[2]</mathInput>
    <p name="p">$ci.selectedValues</p>
expect:
    shows: "[] [] [] [] "
    diagnostics:
        - { level: info, marks: '$ci.selectedValues[1]' }
        - { level: info, marks: '$ci.selectedValues[2]' }
        - { level: info, marks: '$ci.selectedIndices[2]' }
steps:
    - do: typeText
      name: a
      value: maybe
      expect: { shows: "[maybe] [maybe] [] [] maybe" }
    - do: typeText
      name: b
      value: "no"
      expect: { shows: "[no, maybe] [no] [maybe] [3] no, maybe" }
    - do: typeText
      name: b
      value: bad
      expect: { shows: "[no, maybe] [no] [maybe] [3] no, maybe" }
    - do: typeText
      name: b
      value: "no"
      expect: { shows: "[no] [no] [] [] no" }
    - do: typeMath
      name: d
      value: "1"
      expect: { shows: "[yes, no] [yes] [no] [2] yes, no" }
    - do: typeMath
      name: d
      value: "4"
      expect: { shows: "[yes, no] [yes] [no] [2] yes, no" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$ci.selectedValues[1]"'
            - 'no info at "$ci.selectedValues[2]"'
            - 'no info at "$ci.selectedIndices[2]"'
```

```yaml case
name: a math written to a choice input of math choices chooses the choice it equals
doenetML: |
    <choiceInput name="ci"><choice><math>x</math></choice><choice><math>y</math></choice><choice><math>z</math></choice></choiceInput>
    <mathInput name="m">$ci</mathInput>
    <mathInput name="n">$ci.selectedValue</mathInput>
expect:
    shows: "[] [] []"
steps:
    - do: typeMath
      name: m
      value: z
      expect: { shows: "[z] [z] [z]" }
    - do: typeMath
      name: n
      value: y
      expect: { shows: "[y] [y] [y]" }
    - do: typeMath
      name: n
      value: a
      expect: { shows: "[y] [y] [y]" }
```

## Properties

### choiceInput.properties: what a choice input tells about its choices

**Statement.** `$ci.numChoices` is the number of its choices, and `$ci.choiceTexts` their texts, in
the order shown. `$ci.values` is `$ci.selectedValues`. `$ci.selectMultiple` and `$ci.inline` are the
attributes' values, `false` where they aren't written (PROPERTIES-2.1). `valueChanged` is
INTERACTION-1.8's, and `label` INHERITANCE-1.9's.

```yaml case
name: the number of choices, their texts, and the values chosen
doenetML: |
    <choiceInput name="ci" selectMultiple><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
    <p name="p">$ci.numChoices|$ci.choiceTexts|$ci.values|$ci.selectMultiple $ci.inline</p>
expect:
    shows: "[] 3|a, b, c||true false"
steps:
    - do: choose
      name: ci
      text: [c, a]
      expect: { shows: "[a, c] 3|a, b, c|a, c|true false" }
```

### choiceInput.label-position: `labelPosition` places the label of a dropdown, and is a warning on a list of buttons

**Statement.** `labelPosition` says which side of the box the label of an inline choice input, a
dropdown, is on: `start` (the default), before it, or `end`, after it, read in any letter case
(ATTRIBUTES-1.1). Before is to its left in a left-to-right document, and to its right in a
right-to-left one. A value from a reference is followed as it changes (ATTRIBUTES-1.2). Another
value is an error at `labelPosition`, which is read as not written, and so is one that a value that
can change gives, with an info at `labelPosition`, at load (DIAGNOSTICS-2.8). A choice input drawn
as a list of buttons places its label above them, so `labelPosition` written on one is a warning at
the attribute, and changes nothing. `$ci.labelPosition` is the position used (PROPERTIES-2.1).

```yaml case
name: labelPosition on a dropdown, and a warning on a list of buttons
doenetML: |
    <choiceInput name="ci" inline labelPosition="end"><label>Pick</label><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput name="cb" labelPosition="start"><label>Pick</label><choice>a</choice><choice>b</choice></choiceInput>
    <p name="p">$ci.labelPosition</p>
expect:
    shows: "[] [] end"
    diagnostics:
        - { level: warning, marks: 'labelPosition="start"' }
```

```yaml case
name: the label is before the dropdown unless labelPosition places it, in any letter case
doenetML: |
    <choiceInput name="ci" inline><label>Side <m>x</m></label><choice>a</choice></choiceInput>
    <choiceInput name="ciS" inline labelPosition="start"><label>L</label><choice>a</choice></choiceInput>
    <choiceInput name="ciE" inline labelPosition="End"><label>L</label><choice>a</choice></choiceInput>
    <p name="p">$ci.labelPosition $ciS.labelPosition $ciE.labelPosition</p>
expect:
    showsOf:
        - { name: p, shows: "start start end" }
    renders:
        ci: { label: 'Side \(x\)', labelHasLatex: true, labelPosition: start }
        ciS: { label: L, labelHasLatex: false, labelPosition: start }
        ciE: { label: L, labelPosition: end }
```

```yaml case
principle: ATTRIBUTES-1.2
name: a labelPosition read from a text input follows it
doenetML: |
    <textInput name="ti" prefill="end"/>
    <choiceInput name="ci" inline labelPosition="$ti"><label>L</label><choice>a</choice></choiceInput>
expect:
    renders:
        ci: { label: L, labelPosition: end }
    diagnostics:
        - { level: info, marks: 'labelPosition="$ti"' }
steps:
    - do: typeText
      name: ti
      value: start
      expect:
          renders:
              ci: { labelPosition: start }
    - do: typeText
      name: ti
      value: end
      expect:
          renders:
              ci: { labelPosition: end }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "labelPosition=\"$ti\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a labelPosition that isn't one is an error at it, and is read as not written
doenetML: <choiceInput name="ci" inline labelPosition="middle"><label>L</label><choice>a</choice></choiceInput>
expect:
    shows: "[] ⟦⟧"
    renders:
        ci: { label: L, labelPosition: start }
    diagnostics:
        - { level: error, marks: labelPosition="middle" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"middle\""'
            - 'after the load: unexpected info doenet-i0048 at "<choiceInput name=\"ci\"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a labelPosition read from a text input is read as not written while it isn't one, with an info at load
doenetML: |
    <textInput name="ti" prefill="end"/>
    <choiceInput name="ci" inline labelPosition="$ti"><label>L</label><choice>a</choice></choiceInput>
expect:
    renders:
        ci: { label: L, labelPosition: end }
    diagnostics:
        - { level: info, marks: 'labelPosition="$ti"' }
steps:
    - do: typeText
      name: ti
      value: middle
      expect:
          renders:
              ci: { labelPosition: start }
    - do: typeText
      name: ti
      value: end
      expect:
          renders:
              ci: { labelPosition: end }
expectedFailures:
    js:
        ref: "#4210"
        reason: "the info is at the whole tag, and stays once the value is a position"
        fails:
            - 'no info at "labelPosition=\"$ti\""'
            - 'unexpected info doenet-i0048 at "<choiceInput name=\"ci\" inline labelPosition=\"$ti\"><label>L</label><choice>a</choice></choiceInput>"'
```

## The choices

### choiceInput.choice-reference: a bare `$c` of a choice is whether it was submitted, so among a choice input's children it adds no choice, with a warning

**Statement.** A bare reference to a `<choice>`, `$c`, is whether the choice was submitted, `true` or
`false`, not the choice (REFERENCES-1.3; ANSWERS-2.2 makes a choice only by `copy`). So `$c`
written among a choice input's children adds no choice: the input has the choices written in it
and those made by `copy`. It is a warning at `$c` saying to write `<choice copy="$c"/>` (#2097).

```yaml case
name: a bare reference to a choice is whether it was submitted, and among a choice input's children adds no choice, with a warning
doenetML: |
    <choice name="c1" credit="1">cat</choice> <choice name="c2">dog</choice>
    <answer name="a"><choiceInput name="ci">$c1 $c2<choice name="c3">cow</choice><choice copy="$c1" name="c4"/></choiceInput></answer>
    <p name="p">$ci.choiceTexts|$c3 $c4 $c1|$a.creditAchieved</p>
expect:
    showsOf: [{ name: p, shows: "cow, cat|false false false|0" }]
    diagnostics:
        - { level: warning, marks: $c1 }
        - { level: warning, marks: $c2 }
steps:
    - do: choose
      name: ci
      text: cat
      expect:
          showsOf: [{ name: p, shows: "cow, cat|false false false|0" }]
          diagnostics:
              - { level: warning, marks: $c1 }
              - { level: warning, marks: $c2 }
    - do: submit
      name: a
      expect:
          showsOf: [{ name: p, shows: "cow, cat|false true false|1" }]
          diagnostics:
              - { level: warning, marks: $c1 }
              - { level: warning, marks: $c2 }
    - do: choose
      name: ci
      text: cow
      expect:
          diagnostics:
              - { level: warning, marks: $c1 }
              - { level: warning, marks: $c2 }
    - do: submit
      name: a
      expect:
          showsOf: [{ name: p, shows: "cow, cat|true false false|0" }]
          diagnostics:
              - { level: warning, marks: $c1 }
              - { level: warning, marks: $c2 }
```

### choiceInput.choice-content: a choice shows its content, and its text is the content's text

**Statement.** A `<choice>` shows what is written in it, as inline content: text, maths, references
and what they give, a `<conditionalContent>`. `$c.text` is that content's text, a math in it written
as shown, a `<p>`'s and a `<title>`'s text among it, but not a footnote's, which is a note on the
choice that a reader opens, not part of it; and the choice input's `choiceTexts` are its choices'
texts; a choice is chosen by that text (choiceInput.bind). A choice whose content is one math and
nothing else, a `<math>`, a `<number>`, an `<m>`, an `<me>` or a `<men>` (TYPES-2.1, #3723), has
that math as `$c.math`; another has a blank. `$c.selected` is whether it is chosen. Content of a
choice may read the choice's own `selected`, and follows it.

```yaml case
name: a choice's text, its math, and whether it is chosen
doenetML: |
    <choiceInput name="ci">
      <choice name="c1">cat <math>x^2</math></choice>
      <choice name="c2"><math>y</math></choice>
      <choice name="c3"><m>z+z</m></choice>
    </choiceInput>
    <p name="p">$c1.text|$c2.text|$c1.math|$c1.selected $c2.selected</p>
expect:
    shows: "[] cat x²|y|＿|false false"
    references:
        - { ref: $c2.math, value: y }
        - { ref: $c3.math, value: "z+z" }
steps:
    - do: choose
      name: ci
      index: 2
      expect:
          shows: "[y] cat x²|y|＿|false true"
          references:
              - { ref: $ci.selectedValue, value: y }
```

```yaml case
name: a paragraph and a title in a choice are part of its text, and a footnote isn't
doenetML: |
    <choiceInput name="ci"><choice name="a"><p>one</p> two<footnote>f</footnote></choice><choice name="b"><title>T</title> four</choice></choiceInput>
    <p name="p">$a.text|$b.text|$ci.choiceTexts</p>
expect: { showsOf: [{ name: p, shows: "one two|T four|one two, T four" }] }
expectedFailures:
    cells:
        ref: "#5970"
        reason: "the footnote's text is counted"
        fails:
            - 'after the load: p shows'
    js:
        ref: "#5970"
        reason: "the footnote's text is counted"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a choice's text writes its maths as shown, and what a reference in it gives
doenetML: |
    <choiceInput name="ci">
      <choice>The function is <m>f(\xi)=\sin(\xi)</m>.</choice>
      <choice>The sum of <math name="l">lambda^2</math> and <math name="t">2 lambda^2</math> is <math simplify>$l+$t</math>.</choice>
      <choice>The sequence is <sequence from="1" to="5"/>.</choice>
    </choiceInput>
    <p name="p">$ci.selectedValue</p>
expect:
    shows: "[] ＿"
steps:
    - do: choose
      name: ci
      index: 1
      expect:
          {
              shows: "[The function is f(ξ) = sin(ξ).] The function is f(ξ) = sin(ξ).",
          }
    - do: choose
      name: ci
      index: 2
      expect:
          {
              shows: "[The sum of λ² and 2 λ² is 3 λ².] The sum of λ² and 2 λ² is 3 λ².",
          }
    - do: choose
      name: ci
      text: The sequence is 1, 2, 3, 4, 5.
      expect:
          {
              shows: "[The sequence is 1, 2, 3, 4, 5.] The sequence is 1, 2, 3, 4, 5.",
          }
```

```yaml case
name: a choice's content reads whether it is chosen, and follows it
doenetML: |
    <choiceInput name="ci">
      <choice name="c1">$c1.selected</choice>
      <choice name="c2">cat</choice>
    </choiceInput>
    <choiceInput name="cj">
      <choice name="d1">The expression <conditionalContent><case condition="$d1.selected">factors</case><else>stays</else></conditionalContent></choice>
      <choice>other</choice>
    </choiceInput>
    <p name="p">$c1.text|$d1.text</p>
expect:
    shows: "[] [] false|The expression stays"
steps:
    - do: choose
      name: ci
      index: 1
      expect: { shows: "[true] [] true|The expression stays" }
    - do: choose
      name: ci
      text: cat
      expect: { shows: "[cat] [] false|The expression stays" }
    - do: choose
      name: cj
      index: 1
      expect: { shows: "[cat] [The expression factors] false|The expression factors" }
```
