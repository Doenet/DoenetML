---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

Components that stopped the document no longer do, and a diagnostic a composite decides as its content changes goes away with its cause.

- `<constrainToAngles>` and `<attractToAngles>` work again: a point moves to the nearest of the angles (with an optional `center`), or, for `<attractToAngles>`, only within its `threshold`. Before, any use of either stopped the document from loading.
- `<collaborateGroups>`, `<collaborateGroupSetup>`, `<randomizedTextList>` and the inputs' `collaborateGroups` attribute are removed. None of them did anything, and each stopped the document. Now an unknown tag (`doenet-e0002`) or attribute (`doenet-e0004`), and the rest of the document loads.
- A `<sum>`, `<product>`, `<mean>` or other operator of `<number>`s, one of them complex (`<number>2+3i</number>`), computes as it does for the same `<math>`s, rather than showing `[object Object]` or `NaN`, or stopping the document.
- An `<intersection>` of more than two items (`doenet-w0055`) is reported only while it has them: an info when an item comes and goes with a value (in a case shown by an input, or from a repeat whose length is from an input), and a warning when they are written.
