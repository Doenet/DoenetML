---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

The prototype viewer on the cells core sends the `isVisible` events that report how long each component is on screen, at the same times as before: a minute after the document is first shown and every minute after, paused after three minutes with no activity or while the page is hidden.
