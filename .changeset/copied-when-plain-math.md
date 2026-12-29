---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a copy of an `<award>` whose `<when>` holds a plain `<math>` (`<math>$n</math> = 3`, `<math extend="$mi" simplify/>`) is no longer refused: the math is read as its content under the copy, so the copy grades its own answer's submission. An answer in an extend of a section that reads its input only through such an attribute records it at its own submit (#3705).
