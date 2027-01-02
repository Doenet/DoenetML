---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

Documents start in Vite's development server with no settings, when `@doenet/doenetml` and `math-expressions` are in the app's own `node_modules`. If a WebAssembly file can't be loaded, the document stops with a message that names the file.

The types of `@doenet/standalone` and `@doenet/doenetml-iframe` no longer point to files that aren't in the packages, where they were read as `any`.
