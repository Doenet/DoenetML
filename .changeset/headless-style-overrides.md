---
"@doenet/doenetml-headless": patch
---

Headless cores can draw a document with a reader's style overrides: `styleOverrides`, as `DoenetViewer` takes them, when a core is made, and `setStyleOverrides` to change or clear them later. `capabilities.styleOverrides` says whether a core has them; the JavaScript core does. They are the host's and are not in the saved state. Both are optional, so a core implementing `HeadlessCore` outside this repository needs no change, and a core made without them draws as before.
