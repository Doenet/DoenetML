---
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

An activity scrolled out of view soon after it starts no longer loses its work when the host doesn't answer `SPLICE.getState`: the coordinator and the iframe viewer now wait up to 12 seconds, not 5, for it to acknowledge the flush before parking it.
