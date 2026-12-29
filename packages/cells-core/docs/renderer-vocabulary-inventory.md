# Inventory: what the core sends renderers, toward a rendering vocabulary

Measured 2026-12-28 on `claude/cells-exit` at `84dd1273`, as the first step
toward a rendering vocabulary: element types defined by what is drawn, not by
the author's component (the maintainer's decisions of 2026-12-28: describe
meaning, not pixels; specialized widgets stay their own types; renderers do
not see the author's component type). This is evidence for that vocabulary's
ADR, not the ADR.

## How it was measured

Every DoenetML source in three places was run through the core's view
(`crates/cells-core/src/view`, `View::flat_dast`) with the default flags,
and each element reached from the root (or named by an `…ElementId`
property) was recorded as: the author's component tag, the element type the
view sends (`name`), whether it is inside a graph, and the names and JSON
kinds of its properties.

| Corpus | Documents |
| --- | --- |
| Principle cases (`docs/principles`, `yaml case` blocks) | 3,524 |
| Tag cases (`docs/tags`) | 3,083 |
| Docs-site examples (`packages/docs-nextra/content`, `doenet` fences) | 1,866 |
| Benchmark documents (`packages/benchmark/fixtures`) | 19 |
| **Total** | **8,492** (8,490 loaded; 2 did not) |

The scripts (a throwaway Rust test over the view and Python to group the
rows) were not committed. Static contracts were not read: what is reported
is what the view actually sent on this corpus.

## Headline numbers

| | Count |
| --- | --- |
| Author component tags seen | 225 (of the schema's 272 elements; see [Not seen](#not-seen)) |
| Element types (`name`) the view sends | 164 |
| (tag, element type, in a graph or not) combinations | 275 |
| Distinct property names | 309 |
| Distinct property signatures (the set of properties most instances carry) | 90 |
| A draft meaning-level vocabulary covering every combination | **78 types**, likely ~65 after the merges below |

So the core already sends far fewer *kinds* of thing than it has
components, but under 164 names, and the renderers have to know them all:
the prototype's registry (`doenetml-prototype/src/renderers/renderers.ts`)
maps about 257 tag names onto about 90 renderer components, 51 of them onto
`M` alone.

## Findings

### 1. The same rendering is sent under many names

| Signature | Rows | What they are | Sent as |
| --- | --- | --- | --- |
| `{latex, renderMode}` | 51 | every math-valued component in text: `math`, `number` (in some contexts), `abs`, `ceil`, `floor`, `round`, `max`, `min`, `mean`, `median`, `gcd`, `lcm`, `mod`, `count`, `evaluate`, `derivative`, `function`, `line` (as its equation), `interval`, `matrix`, `tuple`, `ion`, … | 38 different element names |
| `{value}` | 17 | every boolean: `boolean`, `and`, `or`, `not`, `xor`, `implies`, `iff`, `isNumber`, `isInteger`, `isBlank`, `isBetween`, `matchesPattern`, `hasSameFactoring`, … | 15 names |
| none, as children | 36 | composites drawn as their children in a span: `collect`, `group`, `intersection`, `cumulativeSum`, `differences`, `booleanList`, `binCounts`, … | already one name, `span` |
| `{text}` | 5 | numbers and words drawn as text: `integer`, `intComma`, `pluralize`, `latex`, `extractMathOperator` | 5 names |
| `{draggable, latex, numericalAnchor, positionFromAnchor, renderMode}` | 11 | a math value placed in a graph | 10 names |

The core already collapses some: functions, derivatives and parabolas in a
graph are all `polyline`; `bestFitLine` is `line`; `endpoint` and
`equilibriumPoint` are `point`; composites are `span`.

### 2. Context changes what a component is sent as

44 tags are sent differently in a graph and out of one: a `function` is
`function` with `{latex}` in text and a sampled `polyline` in a graph; a
`math` is `{latex, renderMode}` in text and an anchored, draggable value in
a graph; a `<point>` is `{coordsLatex}` in text and `{x, y, selectedStyle}`
in a graph. Some vary even outside graphs: a `number` is sent as `number`
with `{text}` in 2,507 documents and as `math` with `{latex}` in 105; a
`text` is sent as `text`, `label` or `orbitalDiagram`; a
`conditionalContent` as `span` or `feedback`. A vocabulary in which the
element type alone decides the properties removes all of this: a `<point>`
in text is a `math`, in a graph a `point`.

### 3. A draft vocabulary

Mapping every combination by what it draws gives 78 types. Rows are
(tag, type, context) combinations; "uses" is the number of documents that
send it.

| Family | Types (rows · uses) |
| --- | --- |
| Values in text | `math` (53 · 3,908), `text` (10 · 3,822), `boolean` (13 · 892) |
| Document structure | `document`, `paragraph` (4 · 6,089), `block` (5), `section` (3 · 640: every division kind), `title`, `caption`, `description`, `footnote`, `figure`, `tableFigure`, `blockQuote`, `preformatted`, `rule`, `lineBreak` |
| Inline meaning | `inline` (36 · 2,380), `emphasis`, `strong` (`alert`, `term`), `code` (`c`, `attr`, `tag`, `tage`), `quote`, `inserted`, `deleted`, `link` (`ref`) |
| Lists and tables | `list`, `listItem`, `table` (`tabular`, `summaryStatistics`), `tableRow`, `tableCell`, `sideBySide`, `stack` |
| Revealable | `disclosure` (`hint`, `solution`, `givenAnswer`), `feedbackBox` |
| Graph | `graph`, `point` (5 · 1,641), `line`, `segment`, `ray`, `vector`, `circle`, `polygon` (`polygon`, `rectangle`, `triangle`, `regularPolygon`), `polyline`, `curve` (8: every function-like), `region`, `angleMark`, `field` (slope and vector fields), `cobweb`, `pegboard`, `legend`, `graphImage`, `graphText` (15: values and labels placed in a graph) |
| Inputs and controls | `textInput`, `mathInput` (incl. the fraction and matrix inputs' boxes), `toggle` (`booleanInput`), `choiceInput`, `choice`, `slider`, `matrixInput`, `fractionInput`, `numberLineInput` (`subsetOfRealsInput`), `codeEditor`, `button` (`callAction`, `triggerSet`, `updateValue`), `answer`, `animationControl`, `paginator`, `paginatorControls` |
| Media | `image`, `video`, `chart` |
| Specialized widgets | `matching` (`matching`, `cardSort`), `matchingItem`, `parsons`, `pretzel`, `spreadsheet`, `orbitalDiagram`, `orbitalDiagramInput` |
| Labels | `label` |

Likely merges, toward ~65: `graphImage` into `image` and `graphText` into
`label` or the value types (a placement property, not a type), `tableFigure`
into `figure`, `segment` and `ray` into `line` only if a renderer never
needs to tell them apart (meaning says keep them), `stack` into
`sideBySide`, `paginator` with `paginatorControls`.

14 combinations did not map, and most are findings in themselves:

- **Characters sent as elements.** `nbsp`, `ndash`, `mdash`, `lq`, `rq`,
  `lsq`, `rsq` are elements with no properties. They are text, and the core
  should send the characters. (`sq`, a single-quoted span, is a `quote`.)
- **Probable gaps.** A `clampFunction` in text is sent with no properties,
  and a `mathValue` in a graph with no anchor.
- **Unclear.** `block`, `statement`, `option`, `tagc` (to classify when the
  vocabulary is written).

### 4. Properties that work against the decisions

Of 309 property names, about 30 are renderer implementation or pixels
rather than meaning:

- **The author's component type is sent.** 13 elements carry a
  `componentType` property (every `polyline` made from a function, `line`,
  `bestFitLine`, `endpoint`, `equilibriumPoint`, `equilibriumLine`,
  `equilibriumCurve`), against the decision that renderers do not see it.
- **Today's React renderer's switches:** `forceFullCheckWorkButton`,
  `forceSmallCheckWorkButton`, `delegateCheckWork`,
  `delegateCheckWorkToInput`, `rawRendererValue`, `typesetByParent`,
  `renderMode`, `containerTag`, `firstVisibleChildAdjustedForListItem`,
  `descriptionChildInd`.
- **Pixels:** 15 `numerical…` properties (`numericalVertices`,
  `numericalAnchor`, `numericalEndpoints`, …), and curves sent as sampled
  vertices. ADR 0120 Decision 3 already names the sampled curve as falling
  short: a `curve` should carry what it is (its formula and domain), with
  samples as a convenience.
- **Flags standing in for content:** `labelHasLatex` and `hasLatex` say how
  to read a `label` string. A label is content: math or text, or an
  element.
- **Styles resolved to one renderer's needs:** `selectedStyle`, a nested
  object of about 40 fields, with dark-mode and color-word variants
  (`titleColorDarkMode`, `…Word`).

### 5. Properties many types share

The most common names: `latex` (68 rows), `renderMode` (63), `selectedStyle`
(57), `labelHasLatex` (50), `draggable` (37), `labelPosition` (32),
`disabled` (27), `labelForGraph` (27), `movable` (26), `label` (25),
`shortDescription` (24), and the list-item pair `listItemInlineAlignment`
and `renderInlineForListItem`. They suggest a few shared parts, each
defined once: **style**, **label** (content and position), **drag** (what
may move, which belongs with A8's `writableProperties`), **placement in a
graph** (anchor and offset), **list-item layout**, **disabled** and
**short description**.

### Not seen

60 schema elements never reached the view as an element of their own. Most
are expected: components that draw nothing (`setup`, `award`, `when`,
`considerAsResponses`, the constraints, `styleDefinition`, `stylePalette`,
`variantControl`, `moduleAttributes`, `feedbackDefinition`), ones that stand
as their children (`case`, `else`, `asList`, `stickyGroup`, `cellBlock`,
`module`), and division kinds that arrive as `section` (`problem`,
`exercise`, `theorem`, `subsection`, `example`, `note`, `question`,
`part`, …). A few are worth checking against the vocabulary when it is
written: `pile`, `paragraphs`, `regionHalfPlane`, `series`, `xLabel`,
`yLabel`, `bezierControls`, `controlVectors`, `annotation(s)`,
`definition`, `objectives`, `periodicSet`, `eigenDecomposition`,
`solveEquations`, `match`, `response`, `me`.

## What the vocabulary ADR has to decide

1. **The type list**, from the draft above: which merges, and the names.
2. **The shared parts** (style, label, drag, placement, list-item layout)
   and their types.
3. **Value encodings**: math (LaTeX, and a numeric value where there is
   one), text, booleans (localized words, or a value the renderer words).
4. **Curves and other computed geometry**: what each carries so that a
   visual renderer, PreFigure, print and a screen reader all have what they
   need (formula and domain, samples as a convenience).
5. **What leaves the elements**: `componentType`, the renderer switches,
   the `numerical…` duplicates, `labelHasLatex`, characters as elements.
6. **Styles**: resolved colors with their variants, or style meaning (a
   style number and its definition) resolved by the renderer.

It lands with the typed properties (a serde struct per type, generated into
TypeScript) and after ADR 0120's A1–A4 rename, since all three rewrite the
same contracts and renderers.
