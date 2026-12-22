---
"@doenet/doenetml-headless": patch
---

A headless core's `readProperties` now reads public properties only: a state variable the core keeps for itself (such as a `<choiceInput>`'s `choicesDisabled`) is absent from the result, as an unknown name is. A new `getFlatDast()` gives the document as its renderers draw it, computed only when called, and `capabilities.grading` says whether a core grades.

`setValue` on a `<choiceInput>` now reads which choices are disabled from what the input draws, so a disabled choice is still refused at the position the reader sees it in when the choices are shuffled.

A document whose load stops on a circular dependency the load-time checks do not predict now loads in the headless core as it does in the viewer: the cycle is reported as a `doenet-e0005` error, and the rest of the document loads and can be graded. Before, creating the core, and so `gradeState` and `check`, threw "Circular dependency".
