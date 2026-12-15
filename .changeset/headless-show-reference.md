---
"@doenet/doenetml-headless": patch
---

A headless core has `showReference(ref, at?)`: what a reference such as `$P.x` would show if an author wrote it at the end of the document, or inside the component `at` names, in the document as it stands, without changing the document. It reads the document as a reload would restore it, so an edit typed and not entered reads as entered, even while the document doesn't show it entered. It gives the flat DAST the reference renders and the components it makes, each with its `value`. A core that implements `HeadlessCore` needs the new method.

On the JavaScript core, a value reference (`$P.x` inside a `<math>`) is now given by `getChildren` (and among an answer's `inputs`) as a component of the type it stands for (`math`), not as the core's internal `_ref`, and `readProperties` reads its `value`.
