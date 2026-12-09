---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

A `<cascade>` no longer changes how a document is scored.

**Breaking:** a cascade used to turn on `aggregateScores` for each of its steps, so that it could tell when a step was complete. That also made each step count as one part of the score, weighed by its `weight`, so wrapping answers in a cascade changed the score: a step with two answers counted the same as a step with one. Now each step only keeps track of its own progress, the credit of the answers inside it, which is all the cascade needs. Its answers are scored individually, exactly as they would be without the cascade.

- A document whose cascade's steps hold different numbers of answers gets a different score. To keep each step as one part of the score, add `aggregateScores` to the steps, or use `<problem>`s.
- Each answer in such a step is now its own item of the document, as it would be without the cascade, so a host sees more items (`componentCreditAchieved`, and the item number a submission reports) than before.
- A step's own `creditAchieved` is now 0 unless the step aggregates, as for any section that does not aggregate. Its heading bar still shows its progress, `completedColorRequiresCredit` still holds it back until a hand-graded answer is graded, and the cascade reveals the next step exactly as before.
- A `weight` on a step that does not aggregate is now ignored, with the warning `doenet-w0254`, and `$step.weight` reads 0.
