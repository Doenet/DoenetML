---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

`<parsons>` accepts more than one correct order and can grade indentation.

```xml
<parsons name="p" indentation>
  <label>Return the largest value in xs</label>
  <block name="ga">def largest(xs):</block>
  <block name="gb" indent="1" dependsOn="$ga">best = xs[0]</block>
  <block name="gc" indent="1" dependsOn="$ga">for x in xs:</block>
  <block indent="2" dependsOn="$gb $gc">if x > best:</block>
</parsons>
```

`<block dependsOn="$a $b">` lists the blocks that must come somewhere before this one. Once any block has `dependsOn`, every order that keeps the `dependsOn` lists earns full credit, and the order the blocks are written in no longer matters. A correct block that is neither constrained nor depended on gets a warning (`dependsOn=""` says it may go anywhere). A mistake in the lists never loosens grading: a reference to a distractor, a hidden block or anything that is not a block of this `<parsons>`, or text that is not a reference, leaves one accepted order (the one the working references give) with a warning, and a cycle makes the problem unsolvable, with a warning. A `dependsOn` on a distractor is ignored, with a warning. `correctOrderIsUnique` says whether `correctOrder` is the only order.

`<parsons indentation>` has the reader also indent each solution block, with Indent and Outdent buttons, Option (on Apple devices) or Alt with the right arrow to indent and the left arrow to outdent (mirrored in a right-to-left document), or by dragging sideways; levels are announced to a screen reader. `<block indent="n">` is the level a block belongs at, counting from 0; levels are absolute, every block arrives at level 0, and `maxIndent` (by default one more than the deepest correct level) is the deepest a reader can reach. An `indent` that is not a whole number from 0 to `maxIndent` gets a warning and makes the problem unsolvable; an `indent` without `indentation` is ignored, with a warning. `submittedIndents` and the `submitted` event record each submitted block's level.

Grading stays all-or-nothing over order and level, and `matchPartial` on a `<parsons>` now gives a warning. `dependsOn` and `indent` do not stop blocks that read the same from being interchangeable; with them, identical blocks are interchangeable only at the same level and in a way that keeps every dependency.
