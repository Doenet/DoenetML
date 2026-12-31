---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Math on a page's first load is the size of the text around it. MathJax sizes math to the text's font as it typesets it, and when Open Sans had not loaded yet, the math stayed about 14% too small. Math now waits for the font, for at most a second once MathJax is ready.

Closes #5911.
