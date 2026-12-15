---
"@doenet/doenetml-headless": patch
---

On the JavaScript core, a value reference (`$P.x` inside a `<math>`, `$t` where only a text's value is read) is now given by `getChildren` (and among an answer's `inputs`) as a component of the type it stands for (`math`, `text`), not as the core's internal `_ref`, and `readProperties` reads its `value`.
