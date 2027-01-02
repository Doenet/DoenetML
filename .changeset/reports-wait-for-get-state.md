---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

Saved work is no longer overwritten when a host is slow to answer `SPLICE.getState`: the viewer sends no score or state until the host has answered and any restored document has loaded, or for 10 seconds if no answer comes, and longer while the student has done nothing.

**Hosts should now always answer `SPLICE.getState`**, with `state: null` when nothing is saved. Without an answer, the first report arrives about 10 seconds after the request at the earliest, and only once the student has done something, `SPLICE.flushState` is acknowledged only then, and work done on a page that closes before then isn't saved.
