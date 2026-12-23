# Tags removed in 0.8

The author-facing tags the JavaScript core has that the cells core does not
implement, on purpose, each with its reason. Exit criterion 2
([exit-criteria.md](exit-criteria.md)) counts a tag as covered when it is
supported or listed here. A tag that is merely missing belongs in
[`schema-gaps.txt`](../schema-gaps.txt) with the issue that tracks it, not here.

| Tag | JavaScript class | Reason |
| --- | --- | --- |
| `<idx>` | `Indexing.js` | Schema-hidden in the JS core; not part of 0.8 (user decision 2026-12-17, #2980). |
| `<h>` | `Indexing.js` | Schema-hidden in the JS core; not part of 0.8 (user decision 2026-12-17, #2980). |
| `<topic>` | `Aliases.js` | Schema-hidden in the JS core; not part of 0.8 (user decision 2026-12-17, #2980). |
| `<markers>` | `Markers.js` | Schema-hidden in the JS core; not part of 0.8 (user decision 2026-12-17, #2980). |
| `<textListFromString>` | `TextListFromString.js` | Schema-hidden in the JS core; not part of 0.8 (user decision 2026-12-17, #2980). |
| `<dataFrame>` | `DataFrame.js` | Schema-hidden in the JS core; not part of 0.8 (user decision 2026-12-17, #2980). |
| `<embed>` | `Embed.js` | Schema-hidden in the JS core; not part of 0.8 (user decision 2026-12-17, #2980). |
| `<extrema>`, `<extremum>`, `<maxima>`, `<minima>` | `Extrema.js` | Schema-hidden in the JS core; not part of 0.8 (user decision 2026-12-17, #2980). Only the tags: a function's `extrema`, `maxima` and `minima` properties (`$f.maxima`) stay. |
| `<asList>` | `AsList.js` | Retired by LISTS-1.1: write `<group displayWithCommas>`. Loading `<asList>` is `doenet-e0002`, and its message says what to write (#2957). The JS core still reads it, so the schema lists it (`schema-gaps.txt`). |
