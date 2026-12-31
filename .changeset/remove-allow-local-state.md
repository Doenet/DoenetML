---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

Breaking: the `allowLocalState` flag is removed. The viewer no longer keeps a copy of a reader's work in the browser (IndexedDB), and no longer restores one.

The flag was off by default. A host that still passes it gets no error; it does nothing. To restore a reader's work, save the state the viewer reports (`allowSaveState`) and give it back with `initialState` or in answer to `SPLICE.getState` (`allowLoadState`). In `@doenet/doenetml-iframe`, an off-screen viewer under a windowed `mountPolicy` is now parked only with `allowSaveState`.
