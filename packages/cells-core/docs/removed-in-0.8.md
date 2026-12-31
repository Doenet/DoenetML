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
| `<edgeConstraints>`, `<vertexConstraints>`, `<attractSegmentTo>` | `EdgeConstraints.js`, `VertexConstraints.js`, `AttractSegmentTo.js` | Unknown tags in the JS core too (`doenet-e0002`): their classes aren't registered, and what `Polyline.js` did with them is commented out. Not part of 0.8 (decided 2026-12-28, #4008). |
| `<asList>` | `AsList.js` | Retired by LISTS-1.1: write `<group displayWithCommas>`. Loading `<asList>` is `doenet-e0002`, and its message says what to write (#2957). The JS core still reads it, so the schema lists it (`schema-gaps.txt`). |

## Attributes and properties

Attributes and properties of tags that stay, which the cells core doesn't have, on purpose. A gap that
is only missing belongs in [`schema-gaps.txt`](../schema-gaps.txt).

| Attribute or property | Reason |
| --- | --- |
| The properties `effectiveRenderer`, `hasAuthorAnnotations` and `prefigureXML` | How a graph or a chart is drawn, for the renderer: nothing an author reads (decided 2026-12-28, #4057). |
| The properties `f` and `fs` of a `<curve>` and an `<equilibriumCurve>` | The JS core's own function objects, which show 0 on a page (decided 2026-12-28, #4057). |
| `simplify`, `expand`, `format`, `unordered`, `createIntervals`, `createVectors` and `assumptions` of a `<periodicSet>` | Inherited from `<math>`; the set comes from its offsets and its period (decided 2026-12-28, #4057). |
| `format` and `assumptions` of a `<wrapNumberPeriodic>` | It makes a number, so they can change nothing (decided 2026-12-28, #4057). |
| `styleNumber` of a `<case>` | A case isn't drawn (decided 2026-12-28, #4057). |
| `throughSlopes` of a `<piecewiseFunction>` | It has no through points (decided 2026-12-28, #4057). |
| `assumptions` and `functionSymbols` on the tags that compute with maths (`<sum>`, `<round>`, …) | The cells core's operators don't simplify under assumptions, so accepting them would hide the gap: refused in 0.8, a difference from the JS core (decided 2026-12-28, #4057). |
| `renderedName`, `staticName` and `viewerRatio` of a `<codeEditor>` | Both cores accept them, and nothing reads them in either (#4217; decided 2026-12-28, #3250). |
| `removeEmptyArrayEntries` of a `<list>` and the typed list tags | It left the blank entries out of a list made from `pointsInCells`, so a place in the list was no longer the cell's. A list keeps a blank for each cell with no point (decided 2026-12-28, #3250). |
