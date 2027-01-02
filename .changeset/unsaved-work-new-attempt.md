---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

Work not yet reported is no longer lost when a viewer moves to another attempt, variant or source. The viewer reports at most once a minute between submissions, and what it held back was dropped when its props changed. It is now handed to the host first, with the ids, and through the callback, of the attempt it belongs to.

Changing only `flags` (making a document read-only, say) keeps what the reader has done on screen, where the document used to start again from the state the host first gave it.
