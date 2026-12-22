---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Two attributes that do nothing as written are now warnings at the attribute (DIAGNOSTICS-2.8), not silence:

- **A percentage `height` on an expanded `<textInput>`**, or a percentage `width` on one that writes `expanded="false"`, is `doenet-w0269` and is ignored. An expanded input grows to fit what it holds, and a one-line input's line closes around it, so the percentage is a share of nothing. A width on a `<textInput>` that doesn't write `expanded` is not warned of, as it can be expanded by its `<answer>`.
- **`labelPosition` on a `<booleanInput asToggleButton>`** is `doenet-w0217`, as the toggle button's label is in the button (#4212).
