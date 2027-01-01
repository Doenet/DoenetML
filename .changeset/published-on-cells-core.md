---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

**Breaking: the viewer and the editor's preview run on the new engine**, and the 0.7 viewer and its JavaScript core are no longer in any package. A host changes nothing if it uses `DoenetViewer`, `DoenetEditor`, `renderDoenetViewerToContainer` or `renderDoenetEditorToContainer`. What to check:

- `doenetml-worker/` keeps its name and its `index.js`, but holds the new engine, with `cells_wasm_bg.wasm` in place of `lib_doenetml_worker_bg.wasm`. If you copy the folder to your own site, copy it whole, from the same version as the package.
- A page that names the worker sets `doenetCellsWorkerUrl` in `window.doenetGlobalConfig`. `doenetWorkerUrl` is not read any more.
- Saved work the viewer can't restore, for any reason, is kept: the reader sees a notice, and nothing is saved over the work unless they choose to replace it. An empty object (`{}`) counts as no saved work.
- `initializeCounters` has no effect yet, and `generatedVariantCallback` is not called for every document.
