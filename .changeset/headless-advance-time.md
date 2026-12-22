---
"@doenet/doenetml-headless": patch
---

Headless cores have a clock: `advanceTime(ms)` lets that much time pass for the document, so each running `<animateFromSequence>` takes the steps due in it. Time passes only in that call: a core whose caller never makes it behaves, and saves its state, as before. `capabilities.clock` says whether a core has one. Both are optional, so a core implementing `HeadlessCore` outside this repository needs no change.
