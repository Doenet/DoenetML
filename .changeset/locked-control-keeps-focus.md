---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

A control that becomes disabled while it has the keyboard's focus keeps the focus until the reader moves on: a check-work button, a math input or a text input whose answer locks as it is submitted (`disableAfterCorrect`, or the last of `maxNumAttempts`), and the buttons of a `<paginator>` and a `<parsons>`. A reader using the keyboard or a screen reader used to lose their place on the page. Until the focus moves on, the control is announced as unavailable and does nothing.

Part of #2577.
