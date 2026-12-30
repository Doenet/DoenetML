---
"@doenet/doenetml-headless": patch
---

Headless grading runs on the cells core. `createHeadlessCore`, `check` and `gradeState` use it when no `coreFactory` is given. Its WASM ships beside the package's code (`DOENET_HEADLESS_CELLS_WASM` names another file).

Breaking: the JavaScript core is no longer in the package. `defaultCoreFactory` is removed; use `loadDefaultCoreFactory()`. A state the JavaScript core saved is refused with `dataFormatVersion`, so grade it with an earlier release of this package that reads its format.
