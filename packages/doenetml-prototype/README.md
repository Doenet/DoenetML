# @doenet/doenetml-prototype

The prototype viewer: renderers driven by flat DAST (elements, element updates
and named actions), from the Rust core, the JavaScript core
(`flatDastFromJS.ts`) or the cells core (`packages/doenetml-worker/src/cells`).
Its `DoenetML` component is meant to take the place of `DoenetViewer`
(`packages/doenetml/src/doenetml.tsx`), so it takes `DoenetViewer`'s props
with the same names and types.

## The host API: `DoenetViewer`'s props

Both hosts in this repository pass every `DoenetViewer` prop through:
`@doenet/doenetml-iframe` (`DoenetViewerIframeProps`) and `@doenet/standalone`
(its `config` and `data-doenet-*` attributes). Which of them doenet.org uses
is not recorded here, since its source is in another repository.

"Yes" means the prototype takes the prop and it works with every core unless
the notes say otherwise. Everything else names the issue that tracks it.

| Prop                                                                                    | Prototype | Notes                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| --------------------------------------------------------------------------------------- | --------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `doenetML`                                                                              | Yes       |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `flags`                                                                                 | Yes       | The same `DoenetMLFlags`. The cells core takes all of them but `saveRendererState`, which it does not read (#2937); `messageParent` is the prototype's own (`src/host.ts`). The Rust and JavaScript cores take what `CoreWorker` does.                                                                                                                                                                                                                                                                                              |
| `activityId`, `docId`, `attemptNumber`                                                  | Yes       | Name the attempt to the core, in its reports, and in the SPLICE messages.                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `userId`                                                                                | Yes       | Only in `SPLICE.requestSolutionView`. `DoenetViewer` also sends it in `SPLICE.getState`, which the prototype does not post (see `initialState`).                                                                                                                                                                                                                                                                                                                                                                                    |
| `requestedVariantIndex`                                                                 | Yes       | Cells core and the JavaScript core's flat path; the Rust core ignores it. Without one, the cells core loads at seed 0, the same every time, and the JavaScript core's flat path loads variant 1, where `DoenetViewer` picks a random index.                                                                                                                                                                                                                                                                                         |
| `initialState`                                                                          | Yes       | Cells core: its own reports only; another core's or release's is refused and the document loads fresh, with no notice and no hold on saving, so its first report replaces the stored state (#2940). The JavaScript core's flat path does not restore one yet. Without `initialState`, `DoenetViewer` asks the host with `SPLICE.getState`; the prototype does not ask, and loads fresh. A new `initialState` alone does not reload, as in `DoenetViewer`.                                                                           |
| `reportScoreAndStateCallback`                                                           | Yes       | Without it, `SPLICE.reportScoreAndState` is posted. Cells core and the JavaScript core's flat path.                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `generatedVariantCallback`, `documentStructureCallback`                                 | Yes       | Cells core and the JavaScript core's flat path; the Rust core reports neither. The cells core reports no generated variant, so `generatedVariantCallback` is not called, for a load without `requestedVariantIndex`, or for a document holding a `<problem>`, `<section>`, `<group>`, repeat, `<conditionalContent>`, `<feedback>` or `<choiceInput shuffleOrder>`, with or without a variant component inside it: it reports only selects, `<selectFromSequence>`s and `<shuffle>`s outside those. `DoenetViewer` always calls it. |
| `initializedCallback`                                                                   | Yes       | Called once the document has loaded.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `setIsInErrorState`                                                                     | Yes       | Called with `true` when the core fails, and with `false` as the document then reloads.                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `darkMode`                                                                              | No        | Taken but not read: the prototype follows the OS's preference whatever it says. #2929                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `styleOverrides`                                                                        | No        | #2929                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `addVirtualKeyboard`, `externalVirtualKeyboardProvided`                                 | No        | #2928                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `documentLocale`, `localeResources`                                                     | Yes       | Cells core: section names and title templates (#2945); a `<document lang>` wins. The prototype loads no catalogs: a host passes them in `localeResources`.                                                                                                                                                                                                                                                                                                                                                                          |
| `uiLocale`                                                                              | No        | #2930                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `requestScrollTo`                                                                       | No        | #2947                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `onSourcePositionClick`, `scrollToSourceOffset`                                         | No        | #2919 (the editor)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `setDiagnosticsCallback`, `setErrorsAndWarningsCallback` (deprecated)                   | No        | #2918. The cells worker has `diagnostics()`; the prototype does not hand them to a host yet.                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `coreStartFailedCallback`                                                               | No        | #2918                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `forceDisable`, `forceShowCorrectness`, `forceShowSolution`, `forceUnsuppressCheckWork` | No        | #2918                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `showAnswerResponseButton`, `answerResponseCounts`                                      | No        | #2918                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `includeVariantSelector`                                                                | No        | #2918                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `fetchExternalDoenetML`                                                                 | No        | #2918                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `initializeCounters`, `prefixForIds`, `render`                                          | No        | #2918                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `doenetViewerUrl`, `doenetImagesUrl`, `mathjaxUrl`, `useExistingMathjax`, `onInit`      | No        | #2918                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |

Events and requests to view a solution have no `DoenetViewer` prop: both go
out as SPLICE messages (`SPLICE.sendEvent`, `SPLICE.requestSolutionView`),
which the prototype posts as `DoenetViewer` does (`src/host.ts`).

The prototype also takes `coreType` (`"rust"`, `"javascript"` or `"cells"`),
which `DoenetViewer` does not have.

## Renderers against DoenetViewer's

This compares `DoenetViewer`'s renderers (`packages/doenetml/src/Viewer/renderers`)
with the prototype's (`src/renderers/doenet`), reading the props each prototype
renderer gets from the cells core's contracts
(`packages/doenetml-worker/src/cells/contracts.ts`). It was checked on
2026-12-16. "present" means equivalent for normal use; "partial" means a
renderer exists but ignores props or behaviors `DoenetViewer`'s honors;
"missing" means there is no renderer, or nothing is drawn.

Some facts hold across the prototype:

- The bridge leaves hidden components out (`hiddenByHide` in `bridge.ts`), so
  `hidden` is not a gap anywhere.
- Every graph element has one fixed look (`doenet/jsxgraph/look.ts`): no style
  numbers, palettes or `layer`.
- No graph object has a label (`withLabel: false`), and the contracts send no
  label text for graphical components.
- No fallback renderer is registered: an element with no renderer draws nothing
  and logs `No component for element <x>` (`get-component.ts`), and a component
  type with no contract arrives with no props.
- Inputs in a graph go through `inGraphControl`, into a strip in the board's
  corner, with no `anchor`, `positionFromAnchor` or dragging.

The Cypress specs are classified for porting to the prototype in
[docs/cypress-specs.md](docs/cypress-specs.md).

| DoenetViewer renderer (element names) | Prototype renderer | Status | What the prototype lacks | Interactive? | Issue |
| --- | --- | --- | --- | --- | --- |
| `answer.tsx` | `answer.tsx` | partial | The answer's own `label`, the `<description>` popover, the check-work component (icons, correct/partial/incorrect states, attempts left, translated text, pending delay), the in-input check-work button (`showCheckWork`) and the answer-response button. The button is a plain "Submit" plus a percentage. | yes | #3342, #2927 |
| `mathInput.tsx` (mathInput, matrix/fraction cells, mathListInput) | `math-input.tsx` | partial | It is a plain `<input type=text>` that commits on blur/Enter: no MathQuill, `showPreview`, `minWidth`, `disabled`, unparsable marking, immediate value while typing, virtual keyboard, `colorCorrectness`, or in-graph `anchor`/drag. The contract sends only `text` and label props. | yes | #2928, #3277, #3347 |
| `textInput.tsx` | `text-input.tsx` | partial | `width`/`height`, `disabled`, in-input check work (`showCheckWork`), `colorCorrectness`, in-graph `anchor`/drag, `focusChanged`. The contract hard-codes `validationState: "unvalidated"`. | yes | #3348, #3342, #3347 |
| `booleanInput.tsx` | `boolean-input.tsx` | partial | The renderer reads `disabled` but the contract never sends it. Missing: in-input check work, in-graph `anchor`/drag (`moveInput`), `focusChanged`. `asToggleButton` is only a CSS class. | yes | #3348, #3342, #3347 |
| `choiceInput.tsx` | `choice-input.tsx` | partial | `inline` (dropdown `<select>`) is sent but ignored, so every choiceInput renders as radio buttons or checkboxes. Missing: `placeHolder`, `colorCorrectness` per choice, whole-input `disabled` (the contract sends all-false `choicesDisabled`), `description`, `focusChanged`, `renderInlineForListItem`. | yes | #3343, #2927 |
| `matrixInput.tsx` | `matrix-input.tsx` | present | Entries inherit the mathInput gaps. Missing `disabled`. | yes | #2928 |
| `fractionInput.tsx` | `fraction-input.tsx` | present | Entries inherit the mathInput gaps. Missing `description`. | yes | #2928, #2927 |
| `slider.tsx` | `slider.tsx` | partial | It is a native `<input type=range>`. Missing: ticks (`showTicks`, `rotateTickLabels`), text-valued sliders (`type="text"`, `items`), prev/next `showControls`, `showValue=false`, `width`, `disabled`. | yes | #3348 |
| `button.tsx` (callAction, triggerSet, updateValue) | `_button.tsx` | partial | In-graph `anchor`/drag (`moveButton`), `selectedStyle` color. | yes | #3347, #2921 |
| `subsetOfRealsInput.tsx` | `subset-of-reals-input.tsx` | present | None found (`label`, `fixed`, all 7 actions present). | yes | — |
| `orbitalDiagramInput.tsx` | `orbital-diagram-input.tsx` | present | None found (row/box/arrow actions, labels present). | yes | — |
| `codeEditor.tsx` | `code-editor.tsx` | partial | `showResults` shows only a note ("results not available"), so there is no live DoenetML preview. Missing `showFormatter`, `initialOpenTab`, `recordVisibilityChange`. | yes | #2923 |
| `matching.tsx` (matching, cardSort) | — | missing | Not in either renderer map, no contract, and the cells core has no `matching`/`cardSort`. | yes | #3349 |
| `spreadsheet.tsx` | `tabular.tsx` (contract renames it) | partial | It is a static table. No Handsontable editing (`onChange`), no `rowHeaders`/`columnHeaders`, `fixedRowsTop`/`fixedColumnsLeft`, `hiddenRows`/`hiddenColumns`, `columnWidths`, `cellsFixed`, `disabled`. | yes | #2923 |
| `parsons.tsx` | `parsons.tsx` | present | None found (it reads the same props: `blocks`, `layout`, `maxIndent`, `indentationGraded`, …). | yes | — |
| `pretzel.tsx` | `pretzel.tsx` (+ `_pretzelResponse`) | present | None found. | yes | — |
| `paginatorControls.tsx` | `paginator.tsx` (`PaginatorControls`) | present | None found. | yes | — |
| `ref.tsx` | `ref.tsx` (+ `xref.tsx`) | partial | `createButton` (ref drawn as a button), activity links (`activityId`, `activityUrlPostfix`), `disabled`, `linkText` fallback. | yes | #3350 |
| `hint.tsx` | `hint.tsx` | partial | A custom `<title>` (`titleChildName`), so the summary is always the English "Hint". | yes | #3350 |
| `solution.tsx` | `solution.tsx` | present | Name word i18n via the contract's words. | yes | — |
| `section.tsx` (section, subsection, aside, example, …) | `division.tsx` | partial | `titleColor`/`titleColorDarkMode`, `renderedLang` (`lang`), list-item grid layout (`isListItem`, `useListItemGridLayout`, `firstChildListItemAlignment`). Collapsible and boxed sections and section-wide check work are present. | yes (collapsible) | #3350 |
| `footnote.tsx` | `footnote.tsx` | partial | Click-to-reveal text with `aria-live` and the show/hide tooltip. The prototype only sets a `title` attribute (not reachable by keyboard or touch). | yes | #3350, #2927 |
| `video.tsx` | `media.tsx` (`Video`) | partial | Watch tracking (`recordVideoStarted/Watched/Paused/Completed/Skipped/Ready`, `setTime`) via the YouTube API and `videoWatchTracker`. The contract sends a constant `state`/`time`. | yes | #2920 |
| `image.tsx` | `media.tsx` (`Image`) | partial | `doenet:` sources (an empty placeholder is shown), images in a graph (`anchor`, `widthForGraph`, `layer`, `rotate`), `rotate` (sent, ignored), the attribution and license block, the description popover. | yes (clickTarget) | #2920, #3347, #2927 |
| `embed.tsx` (GeoGebra) | — | missing | Not mapped, no contract. | yes | #2920 |
| `graph.tsx` + `GraphFrame.tsx` + `JSXGraphRenderer.tsx` | `graph.tsx` | partial | The contract sends only `xMin/xMax/yMin/yMax`. Missing: size and alignment, `showBorder`, `grid`, axis and tick toggles, tick scale factors, axis labels, `fixAxes` (pan/zoom always on), `showNavigation`, the `addControls` panel, `shortDescription`/`description`/`decorative`, `renderer="prefigure"`. The nav button titles are English. | yes | #3345, #3344, #2927, #2925, #2930 |
| `prefigure.tsx` (graph `renderer="prefigure"`) | — | missing | No PreFigure path. | no | #2925 |
| `point.tsx` (point, endpoint, equilibriumPoint) | `graph-point.tsx` / `point.tsx` (text) | partial | Label (`labelPosition` is sent but unused), style/`layer`, `showCoordsWhenDragging`, the off-board indicator, `pointClicked`/`pointFocused`, Enter-as-click and focus-out commit, transient vs. final moves. `open`/`switchable`/`draggable` are present. | yes | #3344, #2921, #3346 |
| `line.tsx` (line, bestFitLine, equilibriumLine) | `graph-line.tsx` (text: `M` equation) | partial | Label, style/`layer`, `fixed`/`draggable` (not sent, so a drag is drawn then snapped back), `lineClicked`/`lineFocused`. `dashed`/`switchable` are present. | yes | #3344, #2921, #3346 |
| `lineSegment.tsx` | `graph-line-segment.tsx` | partial | Label, style/`layer`, `showCoordsWhenDragging`, `fixLocation`, clicked/focused. `draggable`/`endpointsDraggable` are present. | yes | #3344, #2921, #3346 |
| `ray.tsx` | `graph-ray.tsx` | partial | Label, style/`layer`, `fixed`/`draggable` (not sent), clicked/focused. | yes | #3344, #2921, #3346 |
| `vector.tsx` | `graph-vector.tsx` (text: `M`) | partial | Label, style/`layer`, `showCoordsWhenDragging`, clicked/focused. Head/tail/whole draggable are present. | yes | #3344, #2921, #3346 |
| `circle.tsx` | `graph-circle.tsx` | partial | Label, style/`layer`, `fixed`/`draggable` (not sent), off-board indicator, `circleClicked`/`circleFocused`. `filled` is present. | yes | #3344, #2921, #3346 |
| `polygon.tsx` (polygon, triangle, rectangle, regularPolygon) | `graph-polygon.tsx` | partial | Label, style/`layer`, `vertexIndicesDraggable`, `fixLocation`, `showCoordsWhenDragging`, clicked/focused. `filled`/`draggable`/`verticesDraggable` are present. | yes | #3344, #2921, #3346 |
| `polyline.tsx` | `graph-polygon.tsx` (`OpenPolygonInGraph`, via `graph-polyline.tsx`) | partial | Same as polygon. | yes | #3344, #2921, #3346 |
| `curve.tsx` (curve, parabola, equilibriumCurve; function graphs) | `graph-polyline.tsx` (contract sends curves as `polyline`) | partial | Label, style/`layer`, `bezierControlsAlwaysVisible`, `hiddenControls`, `showCoordsWhenDragging`, `curveClicked`/`curveFocused`. Sampled by the core over the graph's x-range, so no resampling while panning. Through points, control vectors, `switchable` and `dashed` are present. | yes | #3344, #2921, #3346 |
| `angle.tsx` | `graph-angle.tsx` / `angle.tsx` (text) | partial | Label (`labelForGraph`, `maskLabel`), style/`layer`. Text measure is present. | no | #3344, #2921 |
| `regionBetweenCurves.tsx` | `graph-region.tsx` | partial | Label, style/`layer`, `dashed` boundary (the contract sends only an outline). | no | #3344, #2921 |
| `regionBetweenCurveXAxis.tsx` | `graph-region.tsx` | partial | Label, style/`layer`. | no | #3344, #2921 |
| `cobwebPolyline.tsx` | `graph-cobweb-polyline.tsx` | present | Style/`layer` (uses fixed green/look colors). Vertex labels and snapping are present. | yes | #2921 |
| `pegboard.tsx` | `graph-pegboard.tsx` | present | `layer`. | no | #2921 |
| `slopeField.tsx` | `graph-field.tsx` | present | Style. | no | #2921 |
| `vectorField.tsx` | `graph-field.tsx` | present | Style (`normalize` is present). | no | #2921 |
| `legend.tsx` | `graph-legend.tsx` | partial | Swatch colors, markers and fills from the curves' styles (`legendElements` is always `swatchType: "line"`, with no colors), `position`, `boxed`, `layer`. It is drawn as an HTML list under the board, not inside it. | no | #2921 |
| `label.tsx` (label, xLabel, yLabel) | — (label is `TRANSPARENT`; xLabel `OMITTED`) | partial | Fine inside inputs and buttons. Missing: a standalone `<label>` placed in a graph (`anchor`, `positionFromAnchor`, drag, `labelClicked`), and axis labels. | yes (in graph) | #3344 |
| `math.tsx` (math, m/me/men/md/mdn, operators, …) | `m.tsx`; in graph `graph-value.tsx` | partial | Inputs embedded in math (`latexTemplate`, `embeddedInputComponentIndices`, `utils/mathInputSlots`), `<mrow>` children referenced in `<md>` (`mrowChildRendererIds`). In a graph: `layer`, `textStyleWhereDrawn`. | no | #3351, #2921 |
| `text.tsx` | `text.tsx`; in graph `graph-value.tsx` | present | In a graph: `layer`, `selectedStyle`, clickTarget. | no | #2921 |
| `number.tsx` (number, integer) | `number.tsx`; in graph `graph-value.tsx` | present | `renderAsMath` (always plain text). In a graph: `layer`, style, clickTarget. | no | #2921 |
| `boolean.tsx` (boolean + boolean operators) | `boolean.tsx` | present | — | no | — |
| `summaryStatistics.tsx` | `summary-statistics.tsx` | present | — | no | — |
| `orbitalDiagram.tsx` | `orbital-diagram.tsx` | present | — | no | — |
| `chart.tsx` | `chart.tsx` | partial | No plot: it draws a data table with a caption. `DoenetViewer` draws `prefigureXML` through PreFigure. | no | #2925 |
| `list.tsx` (ol, ul) | `ol.tsx`/`ul.tsx`/`li.tsx` | partial | `marker` (a, A, i, I, disc/circle/square), `level`-based marker cycling. `listDepth` is sent but unused, and the contract numbers items "1." only. | no | #3350 |
| `table.tsx` | `table.tsx` | present | — | no | — |
| `tabular.tsx` | `tabular.tsx` | present | — | no | — |
| `row.tsx` | `row.tsx` | present | — | no | — |
| `cell.tsx` | `cell.tsx` | present | — | no | — |
| `sideBySide.tsx` | `side-by-side.tsx` | present | `listItemInlineAlignment`. | no | #3350 |
| `figure.tsx` | `figure.tsx` | present | — | no | — |
| `feedback.tsx` | `feedback.tsx` | present | — | no | — |
| `p.tsx` | `p.tsx` | present | — | no | — |
| `containerBlock.tsx` (div, page, column, cascade, paginator, description, …) | `_pass-through-with-tag` (div), `paginator.tsx`, `stack.tsx` | present | Section check work is present. `description` is `OMITTED`. | no | #2927 |
| `containerInline.tsx` (span, choice, caption, stickyGroup, bezierControls, …) | `_pass-through-with-tag` (span) / `_fragment` | present | — | no | — |
| `blockQuote.tsx` | `block-quote.tsx` | present | — | no | — |
| `pre.tsx` | `pre` pass-through | present | — | no | — |
| `asList.tsx` | `as-list.tsx` | present | — | no | — |
| `alert.tsx` (alert, term) | `strong` pass-through | present | — | no | — |
| `em.tsx` | `em.tsx` | present | — | no | — |
| `c.tsx` (c, attr) | `code` pass-through | present | — | no | — |
| `tag.tsx` (tag, tagc, tage) | `tag.tsx`, `tagc.tsx` | present | — | no | — |
| `q.tsx`, `sq.tsx` | `q.tsx`, `sq.tsx` | present | — | no | — |
| `lq`/`rq`/`lsq`/`rsq`/`mdash`/`ndash`/`nbsp`/`ellipsis`.tsx | `renderAs(...)` | present | — | no | — |
| `br.tsx`, `hr.tsx` | `_PassThroughWithTag` | present | — | no | — |
| `insert.tsx`, `delete.tsx` | `ins`/`del` pass-through | present | — | no | — |
| `_error.tsx` | `renderers/error.tsx` (`DastErrorComponent`) | present | — | no | — |
| `_blank.tsx` | none (hidden and empty components are not sent) | present | — | no | — |

`DoenetViewer`'s support code carries some of these features without a row of
its own: `GraphFrame.tsx` (size, border, alignment, accessibility),
`JSXGraphRenderer.tsx` (axes, grid, `fixAxes`, keyboard routing to graph
elements), `graphControls/` (the `addControls` panel) and `utils/`
(`checkWork.tsx`, `Description.tsx`, `mathInputSlots.tsx`,
`offGraphIndicators.ts`, `labelWithLatex.tsx`, `videoWatchTracker.ts`,
`prefigure*.ts`).

### Prototype renderers with no DoenetViewer counterpart

- Structure that `DoenetViewer` folds into `section.tsx` or `containerBlock`:
  `document.tsx`, `problem.tsx`, `title.tsx`, `paginator.tsx` (`Paginator`),
  and `division.tsx` for `proof`, `exercise`, `theorem`, `note` and the like.
- Split where `DoenetViewer` has one renderer: `ol.tsx`/`ul.tsx`/`li.tsx`
  (`list.tsx`), `tagc.tsx` (`tag.tsx`), `stack.tsx` (`stack`, `sbsGroup`).
- New elements: `xref.tsx` (PreTeXt cross-references), `lorem.tsx`,
  `number-input.tsx` (`numberInput`, cells core only), and
  `animate-from-sequence.tsx`, which draws nothing.
- Graph plumbing (`graph-value.tsx`, `in-graph-control.tsx`, `graph-field.tsx`,
  `graph-region.tsx`, `jsxgraph/*`) and helpers (`_button`, `_check-work`,
  `_click-target`, `_labeled-input`, `_pass-through-with-*` and others).

### Gaps by rank

Interactive and commonly used elements come first: inputs, answers, graphs,
images.

1. [#2928](https://github.com/Doenet/DoenetML/issues/2928): math input editor (MathQuill, preview, width, disabled, unparsable marking, virtual keyboard)
2. [#3342](https://github.com/Doenet/DoenetML/issues/3342): answer check-work UI
3. [#3343](https://github.com/Doenet/DoenetML/issues/3343): inline (dropdown) `choiceInput` and correctness display
4. [#3344](https://github.com/Doenet/DoenetML/issues/3344): labels on graph objects and axes (core side: [#3292](https://github.com/Doenet/DoenetML/issues/3292))
5. [#2920](https://github.com/Doenet/DoenetML/issues/2920): image, video and embed
6. [#3345](https://github.com/Doenet/DoenetML/issues/3345): graph size, axes, grid, `fixAxes`, navigation and controls
7. [#2921](https://github.com/Doenet/DoenetML/issues/2921): graph styling
8. [#3346](https://github.com/Doenet/DoenetML/issues/3346): graph object interaction: `fixed`, clicks, keyboard, transient drags (core side of `fixed`: [#3292](https://github.com/Doenet/DoenetML/issues/3292))
9. [#3347](https://github.com/Doenet/DoenetML/issues/3347): inputs, buttons and images placed in a graph
10. [#3348](https://github.com/Doenet/DoenetML/issues/3348): `slider`, `textInput` and `booleanInput` attributes
11. [#3349](https://github.com/Doenet/DoenetML/issues/3349): `matching` and `cardSort`
12. [#3350](https://github.com/Doenet/DoenetML/issues/3350): lists, hints, footnotes, sections and refs
13. [#3351](https://github.com/Doenet/DoenetML/issues/3351): inputs embedded in math, `<mrow>` references
14. [#2923](https://github.com/Doenet/DoenetML/issues/2923): editable spreadsheet
15. [#2923](https://github.com/Doenet/DoenetML/issues/2923): `codeEditor` results preview
16. [#2925](https://github.com/Doenet/DoenetML/issues/2925): PreFigure graphs and chart plots
17. [#2927](https://github.com/Doenet/DoenetML/issues/2927): descriptions and graph accessibility

Porting `DoenetViewer`'s Cypress specs to the prototype first needs
[#3352](https://github.com/Doenet/DoenetML/issues/3352): finding an element by
its author name (an `htmlId` in the flat DAST and a selector contract). Related
issues: [#3277](https://github.com/Doenet/DoenetML/issues/3277) (inputs keep no
separate immediate value in the cells core),
[#2930](https://github.com/Doenet/DoenetML/issues/2930) (UI strings and i18n)
and [#2929](https://github.com/Doenet/DoenetML/issues/2929) (dark mode and
theming).
