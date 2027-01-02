---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A graph with the PreFigure renderer draws a power with an odd denominator, such as `x^(1/3)`, where its base is negative too. The curve was missing altogether when it began at a negative number, and a field was drawn wrong there.

Closes #5674.
