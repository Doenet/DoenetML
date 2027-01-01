---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

A student's saved work is no longer overwritten when a host is slow to answer `SPLICE.getState`. Until the host answers, the document can be read but not changed, and the viewer sends no score or state. After 5 seconds a message offers a "Start without saved work" button; once it is pressed, a later answer is ignored.

**Hosts must now always answer `SPLICE.getState`**, with `state: null` when nothing is saved. Without an answer, students have to press that button each time the activity loads, before they can do anything in it. Viewers given `initialState`, or without `allowLoadState`, don't ask and are not affected.
