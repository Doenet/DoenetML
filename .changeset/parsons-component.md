---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Add `<parsons>`, a Parsons problem: the reader arranges candidate `<block>`s into a solution area in the right order and leaves the distractors unused.

```xml
<parsons name="p" solutionLabel="Correct steps" unusedLabel="Unused steps">
  <label>Simplify the expression</label>
  <statement><m>[a-(b-c)] \div d</m></statement>
  <block><m>…</m></block>
  <block><m>…</m></block>
  <block isDistractor><m>…</m></block>
</parsons>
```

The correct order is the document order of the non-distractor blocks, and a `<statement>` is the fixed first row of the solution. The unused pile is shuffled per variant (`shuffleOrder`, on by default), and each order of the blocks counts as a unique variant, as for a shuffled `<choiceInput>`.

Blocks move by pointer drag, by the Move to solution, Move up, Move down and Remove from solution buttons on each block, or from the keyboard on a focused block: Enter or Space switches area, Option (on Apple devices) or Alt with an arrow reorders, the arrows alone move focus, and Escape abandons a drag. A collapsed "Keyboard shortcuts" button under the problem lists the keys. Every move is announced to a screen reader.

Grading is all-or-nothing in this version: full credit needs exactly the correct blocks in order, and `matchPartial` is accepted but has no effect yet. Blocks with the same content, written inside their own tags, are interchangeable, so two identical closing lines may be swapped; a reference to a block, or a block that extends or copies one, is interchangeable with it. Spacing inside the content counts, so `<pre>` lines indented differently are different lines. A block whose drawing is not decided by what is written inside it is never interchangeable: one with an attribute other than `name`, `isDistractor` and `hide`, one holding anything random, a composite, a `copy` attribute or a numbered equation or figure, one made by a composite, and a copy of such a block; a distractor with the same content as a correct block is reported. A hidden block is not expected in the solution; a `<parsons>` whose correct blocks are all hidden, so that an empty solution earns full credit, is reported. The page knows blocks only by their place in the shuffled pile, and unnamed blocks and the unnamed content inside them get random ids, so the answer cannot be read from the page's markup unless the author's own names give it away; scripts in the page can still read the document's state, as for any problem. The scoring attributes of `<answer>` (`weight`, `maxNumAttempts`, `disableAfterCorrect`, `handGraded`, `showCorrectness`, `colorCorrectness`, `submitLabel`) apply, `solutionLabel` and `unusedLabel` rename the two areas, and a `<parsons>` with no `<label>` or `<shortDescription>` is reported as an accessibility violation.
