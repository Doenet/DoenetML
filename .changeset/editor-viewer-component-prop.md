---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Editor: `DoenetEditor` takes an optional `viewerComponent`, the viewer it renders the document with beside the code, typed by the newly exported `EditorEmbeddedViewerProps`. Leaving it out keeps the editor's own viewer, so nothing changes for current users. It lets the prototype's viewer, running the cells core, run inside the editor.

Part of #3967.
