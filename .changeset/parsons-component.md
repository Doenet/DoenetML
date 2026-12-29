---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

New `<parsons>` component for Parsons problems: students drag (or move with the keyboard) shuffled `<block>`s into a solution column, in order and, optionally, with indentation. `<anyOrder>` groups blocks that may come in any order, and `distractor` blocks must be left out. Grade with `$p.correct`, or give partial credit with `$p.partialCredit`, the longest run of blocks in the right order as a fraction of the blocks needed. `solutionTooShort` and `solutionTooLong` drive length feedback, and authors are warned about problems that cannot be solved.
