---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A closed virtual keyboard no longer takes Tab stops. The closed tray was only slid below the bottom of the window, so its close button and every key stayed in the Tab order, and a keyboard user tabbing on from a math input passed through several dozen controls that could not be seen. The closed tray's keys and close button are now inert; the tab that opens the tray is still reachable, and once the tray is open its keys are Tab stops as before. Closing the tray while focus is on one of its keys or its Close button now moves focus to that tab, rather than leaving it on a control that is no longer shown.
