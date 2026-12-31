---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
---

**Breaking: activities run on a new engine.** The guide [Moving from DoenetML 0.7 to 0.8](https://docs.doenet.org/0.8/guides/moving-from-0-7) lists what to rewrite and what gives a different result without an error. In short:

- Work a reader saved with 0.7 isn't loaded: the activity opens fresh. Credit a site has already recorded isn't touched.
- A `copy` makes its own random choices. Write `copyWithState` to keep those of what it copies, as `copy` did in 0.7.
- A variant shows different random values than the variant with the same number did in 0.7.
- A page that sets `doenetWorkerUrl` in `window.doenetGlobalConfig` sets `doenetCellsWorkerUrl` instead, to the address of the 0.8 worker.
- The undocumented tags `<dataFrame>`, `<embed>`, `<extrema>`, `<extremum>`, `<h>`, `<idx>`, `<markers>`, `<maxima>`, `<minima>`, `<textListFromString>` and `<topic>` are removed, as is `<asList>`: write `<group displayWithCommas>`. `postponeRendering` has no effect.
