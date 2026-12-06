---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

A part of a document that has nothing to weigh no longer gives the reader credit they did not earn.

A container that aggregates scores (a `<problem>`, a section with `aggregateScores`, or any step of a `<cascade>`, which makes each step score itself) has full credit of its own when it holds no answers, or only answers with `weight="0"`, since nothing in it can be lost. That full credit used to count, at the container's own `weight`, in the credit of the section or document around it. A `<cascade>` made this common: every step of prose, every list, and even the `<cascadeMessage>` started the document off at full marks for that step, so a document could open with a quarter or more of its credit already achieved.

Now such a container carries no weight in the container around it. One with no answers at all is not a scored part, so it is not counted among the document's items either; one whose answers all have `weight="0"` stays a scored part with weight 0. Its own `creditAchieved` is unchanged, so a `<cascade>` still moves past it as soon as it is shown.

**This changes the credit of existing documents** that hold such a part: a document with one answer and an empty `<problem>` now starts at 0 rather than 0.5.
