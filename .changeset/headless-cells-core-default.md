---
"@doenet/doenetml-headless": patch
---

Headless grading runs on the cells core by default. `createHeadlessCore`, `check` and `gradeState` use it when no `coreFactory` is given; the JavaScript core stays one option away: `javascriptCoreFactory` as the `coreFactory`, `--core javascript` on the CLI, or `DOENET_HEADLESS_CORE=javascript` for a whole process. The cells core's WASM ships beside `dist/` (`DOENET_HEADLESS_CELLS_WASM` names another file).

Breaking: `defaultCoreFactory` is removed; use `loadDefaultCoreFactory()`, or `javascriptCoreFactory` for the previous default.
