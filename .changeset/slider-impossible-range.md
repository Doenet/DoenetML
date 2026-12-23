---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a `<slider>` checks its range. A step written as 0 or less is an error, and the slider's step is 1; a `from` written above `to` is an error, and the slider is not made. A range or a step that a value read from elsewhere makes impossible holds the slider at `from` and refuses a move, until it is possible again.
