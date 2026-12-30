# `<parsons>`

What a `<parsons>` does, with its parts `<block>` and `<anyOrder>`: which blocks it holds, how they
start, what the reader does, when the solution is correct and what partial credit it gives, what
is saved, its properties and its warnings. This is a tag spec ([README](README.md)): each statement
has an id from what it says, `parsons.blocks`, and under it the cases that check it, run on the
JavaScript core and the cells core. A `<block>` and an `<anyOrder>` are part of a Parsons problem,
and are stated here.

A Parsons problem is an input the reader answers by arranging blocks, graded by an `<answer>` that
reads it (`$p.correct`, `$p.partialCredit`). What the principles state of an input and an answer
holds of it:

- the answer's credit is the credit of its last submission, not a live grade (ANSWERS-1.1), so it
  follows the arrangement only when the answer is submitted;
- the order the blocks start in is a selection, made once from the variant (CHOICES-1.1), the same
  in the same variant (CHOICES-1.6);
- a reload restores the reader's arrangement (SAVING-2.1), keyed by what is written (SAVING-2.3);
- blocks a `<repeat>` or a `<group>` makes inside it are its blocks, as if written there
  (PLACEMENT-1.1).

No step of a case arranges blocks yet (the format feature `a step for <parsons>`), so the cases
check what holds before the reader places anything: the properties, an answer submitted with an
empty solution, and the warnings. A result reads from a paragraph showing the problem's properties:
`shows` doesn't read the problem itself alike on the two cores.

## The blocks

### parsons.blocks: the blocks are written in a correct order, and a `distractor` belongs in no solution

**Statement.** A `<parsons>` holds `<block>`s, the pieces the reader arranges, written in a correct
order. A block's content is any inline content; `$b`, a bare reference to a block, shows that content
again, with no diagnostic, and `$b.text` is it as text. A block with `distractor`
belongs in no solution. Blocks inside an `<anyOrder>` must be placed together, in any order among
themselves; a distractor in an `<anyOrder>` is an ordinary distractor. A block's `indent` is its
correct indentation level, an integer from 0, `0` unless written. `$p.numBlocks` counts the blocks,
distractors included, and `$p.numBlocksNeeded` the blocks that aren't distractors. A problem holds
any number of blocks.

```yaml case
name: a block's text, indent and distractor
doenetML: |
    <parsons shuffle="false">
        <shortDescription>Blocks</shortDescription>
        <block name="b1" indent="1">x = <number>3</number></block>
        <block name="b2" distractor>y</block>
        <block>z</block>
    </parsons>
    <p name="q">$b1.text|$b1.indent $b1.distractor|$b2.indent $b2.distractor</p>
expect: { showsOf: [{ name: q, shows: "x = 3|1 false|0 true" }] }
```

```yaml case
name: blocks a repeat makes are blocks of the problem
doenetML: |
    <parsons name="p" shuffle="false">
        <shortDescription>Count</shortDescription>
        <repeatForSequence from="1" to="3" valueName="v"><block>$v</block></repeatForSequence>
    </parsons>
    <p name="q">$p.numBlocks $p.numBlocksNeeded</p>
expect: { showsOf: [{ name: q, shows: "3 3" }] }
```

```yaml case
name: a problem of eleven blocks
doenetML: |
    <parsons name="p">
        <shortDescription>Eleven</shortDescription>
        <block>b1</block><block>b2</block><block>b3</block><block>b4</block><block>b5</block><block>b6</block>
        <block>b7</block><block>b8</block><block>b9</block><block>b10</block><block>b11</block>
    </parsons>
    <p name="q">$p.numBlocks $p.numBlocksNeeded</p>
expect: { showsOf: [{ name: q, shows: "11 11" }] }
```

```yaml case
name: a bare reference to a block shows its content
doenetML: |
    <parsons name="a" shuffle="false"><label>a</label><block name="b">x = <number>3</number></block><block>q</block></parsons><p name="p">$b|$b.text</p>
expect: { showsOf: [{ name: p, shows: "x = 3|x = 3" }] }
expectedFailures:
    js:
        ref: "#5244"
        reason: "a warning at the reference, that a block must be in a parsons"
        fails:
            - 'after the load: unexpected warning doenet-w0259 at "$b"'
```

## The order

### parsons.order: the blocks start shuffled per variant, unless `shuffle` is false

**Statement.** The blocks start in a column of their own, in an order drawn from the variant
(CHOICES-1.1): the same in the same variant and at a reload (CHOICES-1.6, SAVING-2.1). With
`shuffle="false"` they start in the order written. `$p.initialOrder` is the order they start in, each by
its place in the order written, from 1.

The orders are counted among the document's combinations, as those of a `<shuffle>` are (CHOICES-2.10): a
document whose only selection is a problem of three blocks has six variants, one for each order its blocks
start in, distractors included, and one of four blocks has 24. With `shuffle="false"` there is one order.
Where the orders are too many to count, the variants aren't unique.

No case checks the order itself yet: it is what the problem draws, which no `renders` field describes
(`a renders field`), and no property shows it on both cores. The cases check how many variants there are.

```yaml case
principle: CHOICES-2.10
name: the orders of a problem's blocks are counted among the variants, distractors included, alone and with another selection
doenetML: <parsons><shortDescription>S</shortDescription><block>a</block><block>b</block><block>c</block></parsons>
expect: { numVariants: 6 }
steps:
    - { do: load, doenetML: '<parsons><shortDescription>S</shortDescription><block>a</block><block>b</block><block>c</block><block distractor>d</block></parsons>', expect: { numVariants: 24 } }
    - { do: load, doenetML: '<parsons><shortDescription>S</shortDescription><block>a</block><block>b</block></parsons><p><select>u v w</select></p>', expect: { numVariants: 6 } }
expectedFailures:
    js:
        ref: "#5064"
        reason: "the orders aren't counted"
        fails:
            - 'after the load: the document has 1 variants'
            - 'after step 1 (load): the document has 1 variants'
            - 'after step 2 (load): the document has 3 variants'
```

```yaml case
principle: CHOICES-2.10
name: a problem that isn't shuffled adds no variants
doenetML: <parsons shuffle="false"><shortDescription>S</shortDescription><block>a</block><block>b</block><block>c</block></parsons>
expect: { numVariants: 1 }
steps:
    - { do: load, doenetML: '<parsons shuffle="false"><shortDescription>S</shortDescription><block>a</block><block>b</block><block>c</block></parsons><p><select>u v w</select></p>', expect: { numVariants: 3 } }
```

```yaml case
principle: CHOICES-2.10
name: where the orders of the blocks are too many to count there are numVariants variants, 100 unless written, and seeds is followed
# two problems of nine blocks have more than a hundred billion orders
doenetML: |
    <parsons><shortDescription>S</shortDescription><block>a1</block><block>a2</block><block>a3</block><block>a4</block><block>a5</block><block>a6</block><block>a7</block><block>a8</block><block>a9</block></parsons>
    <parsons><shortDescription>T</shortDescription><block>b1</block><block>b2</block><block>b3</block><block>b4</block><block>b5</block><block>b6</block><block>b7</block><block>b8</block><block>b9</block></parsons>
expect: { numVariants: 100 }
steps:
    # no warning that seeds has no effect, as there is where the variants are unique (variantControl.seeds)
    - { do: load, doenetML: '<variantControl numVariants="3" seeds="7 8 9"/><parsons><shortDescription>S</shortDescription><block>a1</block><block>a2</block><block>a3</block><block>a4</block><block>a5</block><block>a6</block><block>a7</block><block>a8</block><block>a9</block></parsons><parsons><shortDescription>T</shortDescription><block>b1</block><block>b2</block><block>b3</block><block>b4</block><block>b5</block><block>b6</block><block>b7</block><block>b8</block><block>b9</block></parsons>', expect: { numVariants: 3 } }
expectedFailures:
    js:
        ref: "#5064"
        reason: "the orders aren't counted, so there is one variant"
        fails:
            - 'after the load: the document has 1 variants'
            - 'after step 1 (load): the document has 1 variants'
```

```yaml case
name: initialOrder is the order the blocks start in
doenetML: |
    <parsons name="a" shuffle="false"><label>a</label><block>o</block><block>q</block><block>r</block></parsons><p name="p">$a.initialOrder; $a.initialOrder[2]</p>
expect: { showsOf: [{ name: p, shows: "1, 2, 3; 2" }] }
expectedFailures:
    js:
        ref: "#5244"
        reason: "no property initialOrder"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0106 at "$a.initialOrder"'
            - 'after the load: unexpected error doenet-e0106 at "$a.initialOrder[2]"'
```

```yaml case
name: a shuffled problem's initialOrder is each block once, the same at a reload
doenetML: |
    <parsons name="a"><label>a</label><block>o</block><block>q</block></parsons><p name="p">$a.initialOrder</p>
variants: [1, 2]
expect: { showsOf: [{ name: p, shows: "«o»" }] }
steps:
    - { do: reload, expect: { showsOf: [{ name: p, shows: "«o»" }] } }
expectedFailures:
    js:
        ref: "#5244"
        reason: "no property initialOrder"
        fails:
            - 'unexpected error doenet-e0106 at "$a.initialOrder"'
```

## What the reader does

### parsons.reader: the reader moves blocks into a solution column, places them in rows, and indents them

**Statement.** The reader moves a block into the solution column, or back, by dragging it or with
the keyboard. In the solution column, each block is in a row, and rows may be left empty between
them; empty rows below the last block aren't kept. In a vertical layout the reader indents a block
from 0 to `maxIndent`. **Reset** returns every block to the starting column. A `disabled` problem
takes no change. `$p.solutionOrder` is the blocks in the solution column, top to bottom, each by
its place in the order written, from 1, without the empty rows, and `$p.solutionIndents` their
indentation; before the reader places a block, both are empty. `$p.numBlocksInSolution` counts the
blocks in the solution column.

```yaml case
name: before the reader places a block, the solution column is empty
doenetML: |
    <parsons name="p" shuffle="false">
        <shortDescription>Steps</shortDescription>
        <block indent="0">a</block><block indent="1">b</block><block>c</block>
    </parsons>
    <p name="q">$p.numBlocksInSolution|$p.solutionOrder|$p.solutionIndents</p>
expect: { showsOf: [{ name: q, shows: "0||" }] }
```

Beyond the empty solution column, no case checks this yet (`a step for <parsons>`).

## Grading

### parsons.correct: correct when the solution column holds exactly the needed blocks, in a correct order and indentation

**Statement.** `$p.correct` is true when the solution column holds exactly the blocks that aren't
distractors, in the order written, the blocks of each `<anyOrder>` together in any order among
themselves, each at its `indent` when indentation is graded. Empty rows are ignored. A distractor in
the solution column makes it not correct. Indentation is graded when some block writes `indent` and
the layout is vertical; `$p.indentationGraded` says whether it is. A problem with no block that
belongs in the solution is never correct. `$p.solutionTooShort` and `$p.solutionTooLong` say whether
the solution column holds fewer or more blocks than `numBlocksNeeded`.

An `<answer>` awarding credit when `$p.correct` is true grades the problem; its credit is that of
its last submission (ANSWERS-1.1), and a reload keeps it (SAVING-2.1). Its `submittedResponses` for an
empty solution column is a blank.

```yaml case
name: an answer submitted with an empty solution earns no credit, and keeps it at a reload
doenetML: |
    <parsons name="p" shuffle="false">
        <shortDescription>Steps</shortDescription>
        <block>a</block><block>b</block>
    </parsons>
    <answer name="a"><award><when>$p.correct</when></award></answer>
    <answer name="c"><award credit="$p.partialCredit"><when>true</when></award></answer>
    <p name="q">$p.correct $p.partialCredit|$a.creditAchieved $a.numSubmissions|$c.creditAchieved $c.numSubmissions</p>
expect: { showsOf: [{ name: q, shows: "false 0|0 0|0 0" }] }
steps:
    - { do: submit, name: a, expect: { showsOf: [{ name: q, shows: "false 0|0 1|0 0" }] } }
    - { do: submit, name: c, expect: { showsOf: [{ name: q, shows: "false 0|0 1|0 1" }] } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "false 0|0 1|0 1" }] } }
```

```yaml case
name: a problem with no needed block isn't correct, even with its solution column empty
doenetML: |
    <parsons name="p"><shortDescription>None</shortDescription><block distractor>a</block></parsons>
    <p name="q">$p.numBlocksNeeded $p.numBlocksInSolution|$p.correct|$p.solutionTooShort $p.solutionTooLong</p>
expect:
    showsOf: [{ name: q, shows: "0 0|false|false false" }]
    diagnostics:
        - level: warning
          marks: '<parsons name="p"><shortDescription>None</shortDescription><block distractor>a</block></parsons>'
          code: doenet-w0255
```

Beyond an empty solution, no case checks this yet (`a step for <parsons>`).

```yaml case
name: an answer's submittedResponses for an empty solution column is a blank
doenetML: |
    <answer name="ans"><parsons name="a"><label>a</label><block>o</block><block>q</block></parsons><award><when>$a.correct</when></award></answer><p name="p">[$ans.submittedResponses] $ans.numSubmissions</p>
expect: { showsOf: [{ name: p, shows: "[] 0" }] }
steps:
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "[＿] 1" }] } }
expectedFailures:
    js:
        ref: "#5244"
        reason: "nothing, not a blank"
        fails:
            - "after step 1 (submit): p shows"
    cells:
        ref: "#5244"
        reason: "a parsons inside an answer is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"ans\"><parsons name=\"a\"><label>a</label><block>o</block><block>q</block></parsons><award><when>$a.correct</when></award></answer>"'
            - "after step 1 (submit): Error: the cells bridge has no renderer action _error.submitAnswer that the core API's adapter translates"
```

### parsons.partial-credit: the longest run of blocks in a right order, over the blocks needed

**Statement.** `$p.partialCredit` is a number from 0 to 1: the length of the longest run of blocks
in the solution column that are in a right order relative to each other, others between them
allowed, divided by `numBlocksNeeded`. A block at the wrong indent counts half when indentation is
graded, the blocks of an `<anyOrder>` count together in any order among themselves, and each
distractor in the solution column takes off one block, never below 0. It is 0 for an empty
solution, and 1 exactly when `correct` is true. An `<award>` with `credit="$p.partialCredit"` gives
it as partial credit.

Beyond an empty solution (`parsons.correct`), no case checks this yet (`a step for <parsons>`).

## What is saved

### parsons.saving: the arrangement is saved, empty rows included, by the order the blocks are written in

**Statement.** A reload restores the reader's arrangement, each block in its row with its
indentation, the empty rows between blocks included (SAVING-2.1). It is saved by the place each
block is written at, so it is restored to the same blocks whatever order they start in
(SAVING-2.3).

No case checks this yet beyond an answer's submission (`parsons.correct`): no step arranges blocks
(`a step for <parsons>`).

## Properties

### parsons.properties: the counts, the grade, and the attributes as written or their defaults

**Statement.** Beside the properties stated above, a problem has `shuffle`, `true` unless written;
`layout`, `vertical` or `horizontal`, `vertical` unless written; `horizontalAlign`, how each block's
content is aligned, `left`, `center` or `right`, `left` unless written; and `maxIndent`, the deepest
indentation the reader can give a block, one more than the largest `indent` written unless written
itself. A `maxIndent` that isn't whole is rounded (`2.5` is 3), with no diagnostic, `0` means the
reader can't indent, and a negative one is an error at the attribute, read as not written
(DIAGNOSTICS-2.8). A problem has no `creditAchieved`: the answer that grades it does. `layout` and
`horizontalAlign` are read in any letter case and are lowercase. `label` is its `<label>`.

```yaml case
name: the properties of a problem, written and by default
doenetML: |
    <parsons name="p" shuffle="false">
        <label>Order</label>
        <block indent="0">a</block>
        <block indent="1">b</block>
        <anyOrder><block>c</block><block>d</block></anyOrder>
        <block distractor>e</block>
    </parsons>
    <parsons name="h" layout="HORIZONTAL" horizontalAlign="Right" maxIndent="4">
        <shortDescription>Pieces</shortDescription>
        <block>a</block><block>b</block>
    </parsons>
    <parsons name="t">
        <shortDescription>Tea</shortDescription>
        <block>a</block><block>b</block>
    </parsons>
    <p name="q">$p.numBlocks $p.numBlocksNeeded $p.numBlocksInSolution|$p.correct $p.partialCredit|$p.solutionTooShort $p.solutionTooLong|$p.indentationGraded $p.maxIndent|$p.shuffle $p.layout $p.horizontalAlign|$p.label</p>
    <p name="r">$h.shuffle $h.layout $h.horizontalAlign $h.indentationGraded $h.maxIndent|$t.indentationGraded $t.maxIndent</p>
expect:
    showsOf:
        - { name: q, shows: "5 4 0|false 0|true false|true 2|false vertical left|Order" }
        - { name: r, shows: "true horizontal right false 4|false 1" }
```

```yaml case
name: maxIndent is rounded to a whole number, 0 means no indenting, and a negative one is an error
principle: DIAGNOSTICS-2.8
doenetML: |
    <parsons name="a" maxIndent="2.5"><label>a</label><block>o</block><block>q</block></parsons>
    <parsons name="b" maxIndent="0"><label>a</label><block>o</block><block>q</block></parsons>
    <parsons name="c" maxIndent="-1"><label>a</label><block>o</block><block>q</block></parsons>
    <p name="p">$a.maxIndent $b.maxIndent $c.maxIndent</p>
expect: { showsOf: [{ name: p, shows: "3 0 1" }], diagnostics: [{ level: error, marks: 'maxIndent="-1"' }] }
expectedFailures:
    js:
        ref: "#5244, #5234"
        reason: "a maxIndent of 0 is 1, and there is no error at a negative one"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "maxIndent=\"-1\""'
    cells:
        ref: "#5244, #5234"
        reason: "a maxIndent of 0 or 2.5 is 1, and there is no error at a negative one"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "maxIndent=\"-1\""'
```

```yaml case
name: a problem has no creditAchieved
principle: DIAGNOSTICS-2.7
doenetML: |
    <parsons name="a"><label>a</label><block>o</block><block>q</block></parsons><p name="p">[$a.creditAchieved]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: [{ level: error, marks: $a.creditAchieved }] }
```

## Warnings

### parsons.diagnostics: a problem the reader can't solve or can't tell apart, and a misplaced part, are warnings, and an `indent` the reader can't give an error

**Statement.** A block's `indent` larger than `maxIndent`, which no reader can give it, is an error at
`indent` (DIAGNOSTICS-2.8). Each of these is a warning (DIAGNOSTICS-2.1), at the block, the
`<anyOrder>` or the child it is about, and not at the problem unless it is about the whole of it:

- a problem with no block that belongs in the solution, or only one, at the problem: it can't be
  solved, or there is nothing to order;
- a horizontal problem with a block that writes `indent`, at the problem: the indentation is
  ignored;
- a `<block>` outside a `<parsons>`, or outside an `<anyOrder>` in one, at the block;
- a child a `<parsons>` doesn't take (a `<p>`), at the child;
- an empty block;
- two blocks with the same content, which a reader can't tell apart, at the later one. Two such blocks
  side by side in one `<anyOrder>` are no warning: they are interchangeable;
- a block of more than 40 characters in a horizontal problem;
- an `<anyOrder>` with fewer than two blocks that belong in the solution, and an `<anyOrder>`
  inside another, at the inner one;
- a distractor in an `<anyOrder>`, at the distractor.

An `<anyOrder>` says only which blocks go together. It isn't a `<group>`, so it has no `rendered` and
no `asList`: each is an unknown attribute there, an error at it (DIAGNOSTICS-2.7), and does nothing.

A problem with no label and no short description gets the accessibility diagnostic of
DIAGNOSTICS-1.3.

```yaml case
name: no needed block, one, indents in a horizontal problem, and a block outside a problem are warnings
doenetML: |
    <parsons><shortDescription>a</shortDescription><block distractor>a</block></parsons>
    <parsons><shortDescription>b</shortDescription><block>a</block><block distractor>b</block></parsons>
    <parsons layout="horizontal"><shortDescription>c</shortDescription><block>a</block><block indent="1">b</block></parsons>
    <p><block>a</block></p>
    <parsons><shortDescription>d</shortDescription><block>a</block><anyOrder><block>i++</block><block>i++</block></anyOrder></parsons>
expect:
    diagnostics:
        - level: warning
          marks: "<parsons><shortDescription>a</shortDescription><block distractor>a</block></parsons>"
          code: doenet-w0255
        - level: warning
          marks: "<parsons><shortDescription>b</shortDescription><block>a</block><block distractor>b</block></parsons>"
          code: doenet-w0263
        - level: warning
          marks: '<parsons layout="horizontal"><shortDescription>c</shortDescription><block>a</block><block indent="1">b</block></parsons>'
          code: doenet-w0260
        - { level: warning, marks: "<block>a</block>", code: doenet-w0259 }
```

```yaml case
name: a warning about one block or one anyOrder is at it
doenetML: |
    <parsons><shortDescription>a</shortDescription><block>a</block><block></block><block>b</block></parsons>
    <parsons><shortDescription>b</shortDescription><block>c</block><block>d</block><anyOrder><block>e</block></anyOrder></parsons>
    <parsons><shortDescription>c</shortDescription><block>f</block><anyOrder><block>g</block><block>h</block><anyOrder><block>i</block><block>j</block></anyOrder></anyOrder></parsons>
    <parsons><shortDescription>d</shortDescription><block>k</block><anyOrder><block>l</block><block>m</block><block distractor>n</block></anyOrder></parsons>
    <parsons><shortDescription>e</shortDescription><block>o</block><p>x</p><block>p</block></parsons>
expect:
    diagnostics:
        - { level: warning, marks: <block></block> }
        - { level: warning, marks: <anyOrder><block>e</block></anyOrder> }
        - { level: warning, marks: <anyOrder><block>i</block><block>j</block></anyOrder> }
        - { level: warning, marks: <block distractor>n</block> }
        - { level: warning, marks: <p>x</p> }
expectedFailures:
    js:
        ref: "#5243"
        reason: "the warnings are at the problem, or at the outer <anyOrder>"
        fails:
            - 'after the load: no warning at "<block></block>"'
            - 'after the load: no warning at "<anyOrder><block>e</block></anyOrder>"'
            - 'after the load: no warning at "<anyOrder><block>i</block><block>j</block></anyOrder>"'
            - 'after the load: no warning at "<block distractor>n</block>"'
            - 'after the load: no warning at "<p>x</p>"'
            - 'after the load: unexpected warning doenet-w0258 at "<anyOrder><block>g</block><block>h</block><anyOrder><block>i</block><block>j</block></anyOrder></anyOrder>"'
            - 'after the load: unexpected warning doenet-w0264 at "<parsons><shortDescription>a</shortDescription><block>a</block><block></block><block>b</block></parsons>"'
            - 'after the load: unexpected warning doenet-w0262 at "<parsons><shortDescription>b</shortDescription><block>c</block><block>d</block><anyOrder><block>e</block></anyOrder></parsons>"'
            - 'after the load: unexpected warning doenet-w0256 at "<parsons><shortDescription>d</shortDescription><block>k</block><anyOrder><block>l</block><block>m</block><block distractor>n</block></anyOrder></parsons>"'
            - 'after the load: unexpected warning doenet-w0107 at "<parsons><shortDescription>e</shortDescription><block>o</block><p>x</p><block>p</block></parsons>"'
    cells:
        ref: "#5243, #4928"
        reason: "the warnings are at the problem, and there is none for a child a parsons doesn't take"
        fails:
            - 'after the load: no warning at "<anyOrder><block>e</block></anyOrder>"'
            - 'after the load: no warning at "<anyOrder><block>i</block><block>j</block></anyOrder>"'
            - 'after the load: no warning at "<block distractor>n</block>"'
            - 'after the load: no warning at "<p>x</p>"'
            - 'after the load: unexpected warning doenet-w0262 at "<parsons><shortDescription>b</shortDescription><block>c</block><block>d</block><anyOrder><block>e</block></anyOrder></parsons>"'
            - 'after the load: unexpected warning doenet-w0258 at "<parsons><shortDescription>c</shortDescription><block>f</block><anyOrder><block>g</block><block>h</block><anyOrder><block>i</block><block>j</block></anyOrder></anyOrder></parsons>"'
            - 'after the load: unexpected warning doenet-w0256 at "<parsons><shortDescription>d</shortDescription><block>k</block><anyOrder><block>l</block><block>m</block><block distractor>n</block></anyOrder></parsons>"'
            - 'after the load: unexpected warning doenet-w0107 at "<parsons><shortDescription>e</shortDescription><block>o</block><p>x</p><block>p</block></parsons>"'
```

```yaml case
name: rendered and asList on an anyOrder are unknown attributes, and its blocks stay in the problem
doenetML: |
    <parsons name="p"><shortDescription>d</shortDescription><block>a</block><anyOrder rendered="false"><block>b</block><block>c</block></anyOrder><anyOrder asList="false"><block>d</block><block>e</block></anyOrder></parsons>
    <p name="n">$p.numBlocks</p>
expect:
    showsOf: [{ name: n, shows: "5" }]
    diagnostics: [{ level: error, marks: 'rendered="false"' }, { level: error, marks: 'asList="false"' }]
expectedFailures:
    js:
        ref: "#5886"
        reason: "an <anyOrder> is made as a <group>, so rendered takes its blocks out and asList is accepted"
        fails:
            - "after the load: n shows"
            - 'after the load: no error at "rendered=\"false\""'
            - 'after the load: no error at "asList=\"false\""'
```

```yaml case
name: a long block of a horizontal problem is a warning at it, and two with the same content one at the later
doenetML: |
    <parsons layout="horizontal"><shortDescription>f</shortDescription><block>o</block><block>a block of more than forty characters, this one</block></parsons>
    <parsons><shortDescription>g</shortDescription><block>o</block><block name="b2">o</block><block>q</block></parsons>
expect:
    diagnostics:
        - { level: warning, marks: "<block>a block of more than forty characters, this one</block>" }
        - { level: warning, marks: '<block name="b2">o</block>' }
expectedFailures:
    js:
        ref: "#5243"
        reason: "the warnings are at the problem, or at the outer <anyOrder>"
        fails:
            - 'after the load: no warning at "<block>a block of more than forty characters, this one</block>"'
            - 'after the load: no warning at "<block name=\"b2\">o</block>"'
            - 'after the load: unexpected warning doenet-w0261 at "<parsons layout=\"horizontal\"><shortDescription>f</shortDescription><block>o</block><block>a block of more than forty characters, this one</block></parsons>"'
            - 'after the load: unexpected warning doenet-w0265 at "<parsons><shortDescription>g</shortDescription><block>o</block><block name=\"b2\">o</block><block>q</block></parsons>"'
    cells:
        ref: "#4928"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<block>a block of more than forty characters, this one</block>"'
            - 'after the load: no warning at "<block name=\"b2\">o</block>"'
```

```yaml case
name: an indent larger than maxIndent is an error at indent
principle: DIAGNOSTICS-2.8
doenetML: |
    <parsons name="p" maxIndent="1"><shortDescription>f</shortDescription><block>o</block><block name="b" indent="2">q</block></parsons><p name="q">$b.indent</p>
expect:
    showsOf: [{ name: q, shows: "0" }]
    diagnostics: [{ level: error, marks: 'indent="2"' }]
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the problem"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "indent=\"2\""'
            - 'after the load: unexpected warning doenet-w0257 at "<parsons name=\"p\" maxIndent=\"1\"><shortDescription>f</shortDescription><block>o</block><block name=\"b\" indent=\"2\">q</block></parsons>"'
    cells:
        ref: "#5234, #4928"
        reason: "no diagnostic"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "indent=\"2\""'
```

## Open items

- **What `shows` reads of the problem itself**: not stated. The JavaScript core reads its blocks in
  the order written, whatever order they start in; the cells core reads nothing.
- **What a host receives as the reader arranges** (the arrangement, with the answer it is in): not
  checked; no case reads the events a host receives.
- **An arrangement no renderer sends** (a block twice, a place out of range, rows and indents of
  different lengths, too many rows): not stated. Both cores ignore it, but what an action takes is
  between a core and its renderer.
