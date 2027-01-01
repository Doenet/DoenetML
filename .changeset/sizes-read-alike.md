---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In the cells core, a `width` or `height` that can't be read (`abc`, `-50px`) is an error at the attribute, read as not written, on a `<codeEditor>`, a `<slider>`, a `<spreadsheet>` and a `<tabular>` too, and an `em` is a length rather than a share of the space: `<graph width="0.5em"/>` is drawn at the size nearest it, and `<tabular width="2em">` twice the font size wide (#4020).
