---
"@doenet/doenetml-headless": patch
---

Headless cores can say what a reference shows and is, written where the document doesn't have it: `showReference(ref, at)` resolves a reference such as `$P.x` as if an author had written it inside the component `at` names, from the live document, and gives what it draws (as flat DAST), its value and the diagnostics it causes, without changing the document. `capabilities.showReference` says whether a core supports it, and `HeadlessCoreOptions.references` declares, at load, the references a caller will ask about, for a core that needs them. The cells core supports it, for the references declared.

A core implementing `HeadlessCore` outside this repository now needs a `showReference` member and a `capabilities.showReference` flag; one that does not support it can reject.
