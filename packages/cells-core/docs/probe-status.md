# Property probe status: exit criterion 2

Where [exit criterion 2](exit-criteria.md#2-nothing-an-author-can-write-is-silently-missing)'s
property and attribute check stands on `claude/cells-exit` at 8e44a5c9 (2026-12-22).
It is a read-only audit (#2981). The numbers come from `npm run probe -w @doenet/cells-core`, whose
regenerated report is [property-probe.md](property-probe.md) (and `.json`). The
explanations come from `schema-gaps.txt`, which `tests/schema.rs` keeps exact; that
test passes. Rerun both before relying on a number here: the probe changes as streams
land.

## Summary

|                                         |                 now |  report of 7ed3b80c |
| --------------------------------------- | ------------------: | ------------------: |
| tags probed                             |                 266 |                 263 |
| properties missing                      | 3,554 / 6,372 (56%) | 4,668 / 6,321 (74%) |
| … meta                                  |               1,416 |               1,541 |
| … computed                              |               1,422 |               1,663 |
| … attribute echo                        |                 424 |               1,149 |
| … style                                 |                 292 |                 315 |
| attributes refused                      | 1,288 / 4,832 (27%) | 1,763 / 4,793 (37%) |
| property references failing otherwise   |                  27 |                  29 |
| attributes failing at the probe's value |                  21 |                   9 |

Schema tags the cells core doesn't have: `else`, `asList`, `response`, `cardSort`, `card`, `pile`.

## What explains the gaps

Of the 4,842 properties missing and attributes refused, every one but 25 has a line in
`schema-gaps.txt` that cites an issue:

| issue |  gaps | what it is                                                                                          |
| ----- | ----: | --------------------------------------------------------------------------------------------------- |
| #2866 | 3,473 | every public property and attribute of the shared tags (open to-do)                                 |
| #2982 | 1,333 | `hide`, `disabled`, `isResponse` on every type; `hidden`, `disabled`, `doenetML` props (open to-do) |
| #3349 |     9 | matching and cardSort                                                                               |
| #3900 |     2 | `<option>` outside a `<select>`                                                                     |
| none  |    25 | see [Unexplained](#unexplained)                                                                     |

All four issues are open to-dos. Criterion 2 asks for each gap to be closed, or to be an
**accepted divergence** (an ADR or a recorded maintainer decision), or to be listed in
[removed-in-0.8.md](removed-in-0.8.md). By that measure almost none of the 4,842 is
explained yet. The work is to burn down or split #2866 and #2982 ([proposed split](#a-proposed-split-of-2866-and-2982)).

## The 30 most common missing properties

The "meta" kind is mostly six names that every type has in the current core.

|   # | property                  | tags missing it | kind           |
| --: | ------------------------- | --------------: | -------------- |
|   1 | `doenetML`                |             251 | meta           |
|   2 | `styleNumber`             |             247 | meta           |
|   3 | `isResponse`              |             244 | meta           |
|   4 | `hidden`                  |             241 | meta           |
|   5 | `hide`                    |             149 | meta           |
|   6 | `disabled`                |             137 | meta           |
|   7 | `text`                    |              95 | computed       |
|   8 | `layer`                   |              83 | meta           |
|   9 | `textColor`               |              66 | style          |
|  10 | `backgroundColor`         |              66 | style          |
|  11 | `textStyleDescription`    |              66 | style          |
|  12 | `draggable`               |              64 | meta           |
|  13 | `displayDigits`           |              59 | computed       |
|  14 | `displayDecimals`         |              59 | computed       |
|  15 | `displaySmallAsZero`      |              59 | computed       |
|  16 | `padZeros`                |              59 | computed       |
|  17 | `avoidScientificNotation` |              59 | computed       |
|  18 | `anchor`                  |              53 | computed       |
|  19 | `latex`                   |              52 | computed       |
|  20 | `numDimensions`           |              44 | computed       |
|  21 | `list`                    |              40 | computed       |
|  22 | `numListItems`            |              38 | computed       |
|  23 | `functionSymbols`         |              36 | attribute echo |
|  24 | `rows`                    |              36 | computed       |
|  25 | `columns`                 |              36 | computed       |
|  26 | `matrix`                  |              35 | computed       |
|  27 | `number`                  |              34 | computed       |
|  28 | `assumptions`             |              33 | attribute echo |
|  29 | `vector`                  |              33 | computed       |
|  30 | `matrixSize`              |              33 | computed       |

261 distinct property names are missing somewhere. The refused attributes are led by
`hide` (157 tags) and `disabled` (154), then the math-parsing and display attributes
(`displayDigitsForCreditAchieved` 32, `parseScientificNotation` 31, `renderMode`,
`unordered`, `functionSymbols`, `splitSymbols`, `assumptions` 30 each, `format`,
`createVectors`, `createIntervals` 29, `referencesAreFunctionSymbols` 28, `maskLabel` 28).

## A proposed split of #2866 and #2982

Each gap is sorted by a rule, so the counts are reproducible. "Elsewhere" means the
probe finds the same name working on at least one other tag, so the core already has the
behaviour and the work is wiring it to more types. That is a heuristic: `text` on a
new type still needs that type's text.

| bucket                                                                                          | properties | attributes | total | the bulk of it                                                                                                                                                                                                                                                                                                                                                                                                           |
| ----------------------------------------------------------------------------------------------- | ---------: | ---------: | ----: | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Mechanical: echo** (an attribute read back as written; `echo` in `component!`)                |        424 |          — |   424 | `functionSymbols` 36, `assumptions` 33, `positionFromAnchor` 25, `format`, `simplify`, `expand`, `renderMode`, `createVectors`, `createIntervals`, `splitSymbols`, `parseScientificNotation` (18 each)                                                                                                                                                                                                                   |
| **Mechanical: the core has it elsewhere** (a table or a shared declaration per family of types) |      1,447 |        799 | 2,246 | `styleNumber` 247, `text` 95, `draggable` 64, the five display settings (`displayDigits`, `displayDecimals`, `displaySmallAsZero`, `padZeros`, `avoidScientificNotation`) 59 each, `anchor` 53, `latex` 52; attributes `displayDigitsForCreditAchieved`, `parseScientificNotation`, `renderMode`, `unordered`, `functionSymbols`, `splitSymbols`, `assumptions`, `format`, …                                             |
| **#2982: one mechanism for every type**                                                         |        771 |        311 | 1,082 | `isResponse` 244, `hidden` 241, `hide` 149 + 157 refused, `disabled` 137 + 154 refused                                                                                                                                                                                                                                                                                                                                   |
| **Candidates to drop from the 0.8 schema** (maintainer decision)                                |        334 |          — |   334 | `doenetML` as a property (251 tags; the cells core serves it on 11): an element's source text, which the editor has; `layer` as a property (83; on no tag yet): a drawing order an author sets, rarely read back                                                                                                                                                                                                         |
| **Real work** (no tag has it yet)                                                               |        578 |        178 |   756 | the style descriptions `textColor`, `backgroundColor`, `textStyleDescription` (66 each), `styleDescription`, `styleDescriptionWithNoun` (28); list and matrix views of a value (`list` 40, `columns` 36, `matrix` 35); `completedColorRequiresCredit` 20, `boxed` 19; attributes `maskLabel` 28, `expandOnCompare`, `numSignErrorsMatched`, `numPeriodicSetMatchesRequired` 16 each, `addControls` 11, `controlOrder` 10 |

So roughly 55% of the gaps (2,670) are wiring of what exists, 22% (1,082) is #2982's single
mechanism, 7% (334) can be settled by a decision, and 16% (756) is new behaviour. The style
descriptions alone are 254 of the real-work gaps and are one feature (a style's words for
an author).

## Unexplained

The gaps that `schema-gaps.txt` does not list (25), and the probe errors behind no line
(20). The exported schema claims each of these, which is why the schema test passes, but
the core disagrees.

1. **`fixed` and `fixLocation` refused** on the ten constraint and control tags
   (`attractTo`, `attractToConstraint`, `attractToGrid`, `bezierControls`,
   `constrainTo`, `constrainToGraph`, `constrainToGrid`, `constrainToInterior`,
   `constraintUnion`, `controlVectors`) and on `<case>`: 22. The export says they are
   accepted; a load refuses them. A real mismatch: it needs an issue.
2. **`.numItems` missing** on `selectRandomNumbers`, `selectFromSequence` and
   `selectPrimeNumbers`: 3. The export lists it; a reference fails. Real.
3. **`<case>`'s `.fixed`, `.fixLocation`**: a reference finds no referent
   (`doenet-w0104`), like the case's other properties, which are listed: 2. Real.
4. **`<angle betweenLines>`**: `cells-unknown-prop`: 1. Real.
5. **`<module rendered>`, `<module asList>`**: `doenet-e0004` (attribute invalid for
   component): 2. Probably by design (a module's attributes are its declared ones), but
   unlisted: a decision or a line.
6. **Probe artifacts, not gaps:** `sampleRandomNumbers` and `selectRandomNumbers`'s
   `standardDeviations`, `variances`, `weights`, `numTotal`, `numSuccesses`,
   `numDraws`, `probability` (14) give the distribution warnings
   `doenet-w0166`/`w0127`/`w0129`: the attribute is read, but the probe's value does
   not fit the default distribution. `<choiceInput bindValueTo>` (1) gives
   `cells-bad-attribute-value` at the probe's value.

So 28 real unexplained gaps (items 1–4, plus item 5 pending a decision) and 15 probe
artifacts. Items 1 and 2 are mismatches between the exported schema and the core.

## By tag

Every probed tag has at least one gap, and only 4 have nothing but #2982's. The largest:

| tag                    | properties missing | attributes refused |
| ---------------------- | -----------------: | -----------------: |
| `wrapFunctionPeriodic` |              50/55 |              21/35 |
| `clampFunction`        |              50/55 |              21/35 |
| `argMin`               |              47/50 |              14/29 |
| `argMax`               |              47/50 |              14/29 |
| `sign`                 |              45/51 |              14/28 |
| `floor`                |              45/51 |              14/28 |
| `ceil`                 |              45/51 |              14/28 |
| `abs`                  |              45/51 |              14/28 |
| `variance`             |              41/54 |              12/31 |
| `sum`                  |              41/53 |              12/30 |
| `standardDeviation`    |              41/54 |              12/31 |
| `product`              |              41/53 |              12/30 |
| `mod`                  |              41/53 |              12/30 |
| `min`                  |              41/53 |              12/30 |
| `median`               |              41/53 |              12/30 |
| `mean`                 |              41/53 |              12/30 |
| `max`                  |              41/53 |              12/30 |
| `lcm`                  |              41/53 |              12/30 |
| `gcd`                  |              41/53 |              12/30 |
| `count`                |              41/53 |              12/30 |
| `wrapNumberPeriodic`   |              38/53 |              14/30 |
| `clampNumber`          |              38/53 |              14/30 |
| `setSmallToZero`       |              35/52 |              14/29 |
| `round`                |              35/53 |              14/30 |
| `extractMath`          |              35/53 |              14/31 |

The operator tags dominate: about 45 missing each, mostly the display settings and the
echoes of math-parsing attributes, which the mechanical buckets cover. The full table is in
[property-probe.md](property-probe.md).
