---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

`<chart>`: `yMin`, `yMax`, `xMin` or `xMax` written alone past the data is kept, and the other end of the axis follows it: `yMin="6"` over a bar of 4 gives an axis from 6 to 7, where it was ignored. An infinite bound no longer makes the chart ignore the bound written beside it.

A bar, a histogram's bar or a box wholly past a bound no longer has its value printed or read by a screen reader, and a series with nothing in view has no legend entry. The value of a bar cut off at a bound is printed at that edge, inside the chart. A labeled series with no values gives a histogram no legend.

Part of #5585.
