# Porting the Cypress specs to the prototype viewer

> A record of the porting before the switch. The specs classified here are
> now in `packages/doenetml-legacy/test/cypress/e2e`, except `standalone/`,
> and the prototype is `packages/doenetml`.

This classifies the Cypress specs in `packages/test-cypress/cypress/e2e` by
whether, and in what order, they can be ported to run against the prototype
viewer (#2934). It was checked on 2026-12-16; the test counts are counts of
`it(` and `it.skip(` lines at that date, so a test in a loop counts once.

There are 126 files and 914 such lines, 24 of them `it.skip`. The issue's
figure of about 794 is an older count.

Column legend:
- **SV** (core hooks): how much the file leans on `win.returnAllStateVariables1` /
  `resolvePath1` / `callAction1`. *none* = 0; *some* = a few per file; *most* = most tests assert
  on state variables or drive core directly.
- **Selectors**:
  - **N**: by author name (`#ti`, `#ti_input`, `#mi textarea`, `#ans_button`, `#g-container`)
  - **Q**: by a qualified name through `cesc` (`#s1.z`, `#r:1.a`, `#cc.pw`, `#editor::_id_0`)
  - **I**: by internal id, `#_id_<componentIdx>`, found through stateVariables
  - **C**: by class, `data-test` or structure (`.mq-editable-field`, `.jxgbox`, `.cm-content`, `[data-test=...]`)
  - **A**: by aria-label or role (`[aria-label="x coordinate for P"]`, `[role=alert]`)
- **Port?**:
  - **yes**: port now; it needs a browser
  - **later**: needs a prototype feature that does not exist yet
  - **no**: Vitest owns this, or it is tied to the DocViewer, editor or standalone wrapper

Most graph "drag" tests do not drag with the pointer. They move objects with
`win.callAction1(... movePoint ...)` (cobwebpolyline 48 calls, answer 26, math
12, text 12, pointlocation 10, line 8, pointvectorlists 8). Real pointer drags
occur only in slider, graphicControls, cardSort and matching.

## 1. Summary

| Category | Files | Tests | Port? | Reason |
|---|---|---|---|---|
| typing | 10 | 166 | **yes** (first) | MathQuill and text entry, check-work button states, keystroke races. Browser-only. Needs a MathQuill `mathInput` in the prototype (#2928) and name-based ids (#3352). |
| keyboard | 10 | 91 | **yes** | Focus, tab order, Space/Enter/arrow handling, disclosure toggles, keyboard sorting (cardSort, matching, parsons). Browser-only. |
| drag | 3 | 58 | **yes** | Slider pointer and keyboard stepping, graph control sliders, number-line clicks. |
| a11y | 13 | 125 | **later** (selected) | axe scans and aria wiring. Worth porting once the prototype renderers are stable. The editor dark-mode files (2) are **no**. |
| layout | 38 | 225 | **later** (selected) | MathJax and JSXGraph geometry, CSS sizing, list-marker alignment, colors. Port per renderer as each renderer reaches parity. Plain "renders this text" cases (valuelists, listsamplers, listoperators, collectsortshuffle, renderCommas, repeat, select) are cheap, but they overlap Vitest. |
| host | 29 | 152 | **later / no** | Flags, save/load state, events, variants and i18n wait on the prototype's host API (**later**). EditorViewer (5) and standalone (7) belong to other wrappers (**no**, until the prototype has an editor or a standalone build). |
| core-state | 7 | 53 | **no** | Asserts on stateVariables or drives core with `callAction` (animation timing, spreadsheet propIndex, paginator, bezier and componentsize, which are all skipped). Vitest owns this. |
| docviewer-dom | 4 | 11 | **no** | Implementation details of the DocViewer: offscreen update scheduling, the cycle-stop banner, action promise results, unentered-edit flushing. |
| prefigure | 12 | 33 | **later** | The prefigure renderer, build service, diagcess and sanitisation. The prototype has no prefigure graph renderer yet. |
| **Total** | **126** | **914** | | Roughly 315 yes, 380 later, 220 no, before trimming state-variable assertions out of the "yes" files. |

## 2. Full table

| Spec | Category | Tests | SV | Selectors | Note |
|---|---|---|---|---|---|
| DocViewer/actionResults.cy.js | docviewer-dom | 1 | some | N | A failed core action resolves to false (`callAction` promise). |
| DocViewer/clickToNavigate.cy.js | host | 10 | none | N,C | Cmd+click reports the source range; `scrollToSourceOffset` (editor integration callback). |
| DocViewer/docViewerAttributes.cy.js | host | 3 | some | N,C | Variant and component-count callbacks without rendering; `requestedVariantIndex`. |
| DocViewer/documentBuildFailure.cy.js | host | 3 | none | A,N | Build failure surfaces as `[role=alert]`, with no retry. |
| DocViewer/documentLang.cy.js | host | 5 | none | N,C | `<document lang>` becomes the container `lang`, with a locale fallback. |
| DocViewer/documentStopped.cy.js | docviewer-dom | 2 | none | A,N | Cycle detection shows a stop banner. |
| DocViewer/flushStateOnPageHide.cy.js | host | 1 | none | N | Saves state on pagehide inside the throttle window. |
| DocViewer/i18n.cy.js | host | 38 | none | C,N | `uiLocale`, translated chrome, RTL and pseudo-locale. Large; its value depends on the prototype's i18n. |
| DocViewer/offscreenUpdates.cy.js | docviewer-dom | 6 | none | N | Visibility-prioritised updates and MathJax queueing. |
| DocViewer/saveLoadState.cy.js | host | 2 | some | N | Reloads saved state; does not reload it when the DoenetML changed. |
| DocViewer/unenteredEdits.cy.js | docviewer-dom | 2 | some | Q | A drag (`callAction`) enters pending input edits. |
| DocViewer/variantSelector.cy.js | host | 5 | some | N,C | The `includeVariantSelector` flag UI. |
| DocViewer/viewerScrolling.cy.js | layout | 1 | none | C | The viewer is not vertically scrollable. |
| EditorViewer/autocompletion.cy.js | host | 2 | none | C | CodeMirror `$ref.` completion (editor). |
| EditorViewer/contextSensitiveHelp.cy.js | host | 11 | none | C | Editor help panel. |
| EditorViewer/editorViewer.cy.js | host | 5 | none | C,N | Update/reset/format buttons, diagnostics panel. |
| EditorViewer/editorViewerAccessibilityReport.cy.js | host | 17 | none | C,A | Diagnostics callback, WCAG report, tab strip (editor). |
| EditorViewer/editorViewerClickToNavigate.cy.js | host | 8 | none | C,N | Editor-to-viewer navigation. |
| accessibility/answerPendingAccessibility.cy.js | a11y | 2 | none | N | Both tests `it.skip`. |
| accessibility/basicTests.cy.js | a11y | 42 | some | N,C | axe over sections, lists, inputs, answers, graph, spreadsheet. The prime a11y port list. |
| accessibility/darkModeCodeEditorAccessibility.cy.js | a11y | 5 | none | C | codeEditor chrome in dark mode (editor-bound). |
| accessibility/darkModeEditorAccessibility.cy.js | a11y | 7 | none | C | EditorViewer in dark mode (no port). |
| accessibility/darkModeRendererAccessibility.cy.js | a11y | 15 | none | C,N | Looped axe contrast per renderer, virtual keyboard tray, check-work buttons. |
| accessibility/darkModeVisibilityRegressions.cy.js | layout | 6 | none | C | Computed colors: caret, focus outline, fraction bar. |
| accessibility/descriptionAccessibility.cy.js | a11y | 1 | none | C | Looped across variants and modes; the description disclosure. |
| accessibility/disclosureToggleAccessibility.cy.js | a11y | 8 | none | N,A | Collapsible section, aside, hint and solution toggles; tab stops; axe. |
| accessibility/graphControlsAccessibility.cy.js | a11y | 1 | none | A | Disclosure semantics on graph control lists. |
| accessibility/graphMathLabelTabOrder.cy.js | keyboard | 6 | none | N,C | MathJax labels inside a graph stay out of the tab order. |
| accessibility/listItemParagraphRoles.cy.js | a11y | 9 | none | N | Paragraph roles in list items, plus axe. |
| accessibility/mathInputAndroidKeyboard.cy.js | typing | 24 | none | N | Synthetic Android IME keydown/input sequences into MathQuill (`#mi textarea`). |
| accessibility/mathInputAriaLabelledby.cy.js | a11y | 5 | none | N,C | `aria-labelledby` composition on the MathQuill textarea. |
| accessibility/mathInputSystemKeyboard.cy.js | keyboard | 2 | none | N,C | `inputmode` versus the virtual keyboard. |
| accessibility/sectionTitleColorAccessibility.cy.js | a11y | 11 | none | N,C | Section heading colors: axe plus diagnostics. |
| accessibility/styleDefinitionAccessibility.cy.js | a11y | 14 | none | C | Contrast thresholds scanned by axe and the Doenet scanner. |
| accessibility/virtualKeyboardClosedFocus.cy.js | keyboard | 4 | none | C | Tab through and close the virtual keyboard tray. |
| accessibility/virtualKeyboardTouchTargets.cy.js | layout | 4 | none | C | Touch target sizes, short viewport. |
| answerValidation/pointlocation.cy.js | host | 1 | most | N | Moves a point with `callAction`, submits, reloads saved state. |
| answerValidation/videoProgress.cy.js | host | 1 | none | N | Credit for watching a (stubbed) YouTube video. |
| baseComponent/renderCommas.cy.js | layout | 11 | some | N,I | Commas around composites (`#_id_0` = document). Text-only; overlaps Vitest. |
| chemistry/atom.cy.js | layout | 1 | none | N | Electron configuration rendering. |
| dynamicalsystem/cobwebpolyline.cy.js | core-state | 2 | some | Q,N | Long applet driven by 48 `callAction` moves. |
| dynamicalsystem/odesystem.cy.js | layout | 1 | none | C,N | Plot path is drawn. |
| errorsAndWarnings/errors.cy.js | layout | 4 | some | N | Error display placement, including under a graph board. |
| events/submitEvents.cy.ts | host | 1 | none | Q,N | Response counts from submitted events (`#s1.z`, `#r:1.a`). |
| prefigure/chart.cy.js | prefigure | 3 | none | N,C | Mock build: bar chart mount. |
| prefigure/chartLive.cy.js | prefigure | 6 | none | N,C | Real prefigure charts, navigation. |
| prefigure/fieldLive.cy.js | prefigure | 4 | none | N,C | Field lattice. |
| prefigure/prefigureAnnotationsAccessibility.cy.js | prefigure | 3 | some | N | Annotation sanitising, diagcess re-init. |
| prefigure/prefigureDebounce.cy.js | prefigure | 4 | some | N | Coalesces builds after `callAction` moves. |
| prefigure/prefigureDiagcessScript.cy.js | prefigure | 1 | none | C | A single shared script tag. |
| prefigure/prefigureLiveAccessibility.cy.js | prefigure | 1 | none | N,C | Real diagcess plus axe. |
| prefigure/prefigureNoRuntimeOnNonPrefigurePage.cy.js | prefigure | 2 | none | N | No module or worker load without prefigure. |
| prefigure/prefigureSanitize.cy.js | prefigure | 4 | none | N | SVG sanitisation. |
| prefigure/prefigureThemeQueue.cy.js | prefigure | 1 | none | N,C | Dark-mode rebuild through the editor (Ctrl+S). |
| prefigure/prefigureViewport.cy.js | prefigure | 1 | none | N | viewBox scaling. |
| prefigure/prefigureWinner.cy.js | prefigure | 3 | none | N | Local WASM versus service race. |
| prototype/mRendering.cy.js | typing | 1 | none | C | Already targets the prototype (loop over cores). |
| prototype/sectionTitleUpdate.cy.js | typing | 1 | none | C | Already prototype; looped over cores. |
| prototype/textInput.cy.js | typing | 1 | none | C | Already prototype; structural selectors `.doenet-document .text-input input`. |
| standalone/chunkUrlPinning.cy.js | host | 1 | none | C | Standalone CDN chunk pinning. |
| standalone/coordinator.cy.js | host | 1 | none | N | Multi-activity boot coordinator. |
| standalone/coordinatorBootFailure.cy.js | host | 5 | none | N | Coordinator failure and retry. |
| standalone/coordinatorPersistenceHost.cy.js | host | 2 | none | N | Coordinator restoring state from the host. |
| standalone/hostMathJaxPriming.cy.js | host | 1 | none | N,C | Host-configured MathJax. |
| standalone/twoCopiesConcurrent.cy.js | host | 1 | none | C | Two bundle copies. |
| standalone/twoCopiesFirstWins.cy.js | host | 1 | none | C | Two bundle copies. |
| tagSpecific/animatefromsequence.cy.js | core-state | 18 | most | N | 401 state-variable reads; animation timing. Ported: `prototype/animatefromsequenceTag.cy.js` reads displayed values. |
| tagSpecific/answer.cy.js | typing | 34 | some | I,N | Typing into answer inputs and check-work states. Finds unnamed inputs via `#_id_<idx>` from stateVariables. 2 skipped. |
| tagSpecific/blockquote.cy.js | layout | 1 | none | N | `blockquote#bq`. |
| tagSpecific/booleaninput.cy.js | keyboard | 12 | most | N | Toggle, label click and Space, focus, no flash-back. Many state-variable checks to drop. |
| tagSpecific/cardSort.cy.js | keyboard | 10 | none | N,C,A | Keyboard-only sort, pointer drag, axe, 320px reflow. |
| tagSpecific/choiceinput.cy.js | keyboard | 29 | most | N | Menu interaction, embedded inputs, menu placement in the viewport, focus. |
| tagSpecific/circle.cy.js | layout | 4 | some | N,Q | Redraw on bounds change; reload of essential center. |
| tagSpecific/clickTarget.cy.js | keyboard | 7 | none | N,A | Click targets by mouse and keyboard, plus axe. |
| tagSpecific/codeeditor.cy.js | typing | 13 | most | N,Q,I,C | Typing into an embedded CodeMirror and the inner viewer (`#editor::_id_0`). 2 skipped. |
| tagSpecific/collectsortshuffle.cy.js | layout | 1 | none | N | Rendered values. Text-only. |
| tagSpecific/componentsize.cy.js | core-state | 4 | most | N | All 4 `it.skip`. |
| tagSpecific/curve.bezier.cy.js | core-state | 3 | most | N | All 3 `it.skip`. |
| tagSpecific/fractioninput.cy.js | typing | 4 | none | N | Typing into numerator and denominator, check work, bindValueTo. |
| tagSpecific/graph.cy.js | layout | 10 | some | N,C | Bounding box, ticks, navigation, description disclosure. |
| tagSpecific/graphicControls.cy.js | drag | 47 | none | A,C | Graph control sliders and inputs (`[aria-label=...]`), pointer and keyboard stepping. |
| tagSpecific/hint.cy.js | keyboard | 3 | none | N,C | Open and close hints, read-only mode. |
| tagSpecific/image.cy.js | layout | 20 | some | N,C | Description and attribution UI, `doenet:` URLs (`doenetImagesUrl` flag), image in graph. |
| tagSpecific/label.cy.js | layout | 6 | none | N | Markup in labels. |
| tagSpecific/labelMask.cy.js | layout | 6 | none | C | JSXGraph label backgrounds. |
| tagSpecific/legend.cy.js | layout | 23 | none | C | JSXGraph legend geometry and colors. |
| tagSpecific/line.cy.js | core-state | 1 | most | N | `callAction` moves, then reload. |
| tagSpecific/lineFamilyLabels.cy.js | layout | 2 | none | C | Label placement in bounds. |
| tagSpecific/linesegment.cy.js | layout | 1 | none | N | A complex endpoint does not crash. |
| tagSpecific/list.cy.js | layout | 20 | none | N,Q | List-marker alignment and margins (several loops). |
| tagSpecific/listoperators.cy.js | layout | 1 | none | N | Rendered values. Text-only. |
| tagSpecific/listsamplers.cy.js | layout | 2 | none | N | Rendered values. Text-only. |
| tagSpecific/matching.cy.js | keyboard | 16 | none | N,C,A | Keyboard matching, pointer drag, axe, 320px. |
| tagSpecific/math.cy.js | layout | 3 | most | N,I | Style color and anchors through `_id_` of copies; reload. |
| tagSpecific/mathEmbeddedInputs.cy.js | layout | 22 | none | Q,N | Inputs inside MathJax slots: geometry plus typing. |
| tagSpecific/mathdisplay.cy.js | layout | 6 | none | N,Q | Equation numbering, MathJax extensions. |
| tagSpecific/mathinput.cy.js | typing | 42 | some | N,C | MathQuill typing, preview lifecycle, Escape and focus, minWidth. |
| tagSpecific/matrixinput.cy.js | a11y | 5 | none | N,C | Description and labelling; reload of immediateValue. |
| tagSpecific/paginator.cy.js | core-state | 7 | most | I,N | Paginator with state reload; `_id_` from stateVariables. 3 skipped. |
| tagSpecific/paragraphmarkup.cy.js | layout | 9 | none | N | em, alert, del, ins, q and similar markup. |
| tagSpecific/parsons.cy.js | keyboard | 2 | none | N,C | Keyboard block moves are graded. |
| tagSpecific/pegboard.cy.js | layout | 4 | none | N,C | Follows the bounding box (typing into the bounds). |
| tagSpecific/point.cy.js | layout | 5 | some | N | Marker fill, redraw. 1 skipped. |
| tagSpecific/pointvectorlists.cy.js | layout | 2 | some | N | Draws the lists; moves via `callAction`. |
| tagSpecific/polygonBorders.cy.js | layout | 2 | none | N | Border and vertex rendering. |
| tagSpecific/pretzel.cy.js | host | 2 | some | C | State kept across reload. |
| tagSpecific/problem.cy.js | typing | 27 | some | I,N | Section- and document-wide check work after typing (`_id_` anchors); list numbering. |
| tagSpecific/ref.cy.js | layout | 10 | some | N | Links and buttons. 5 of 10 skipped. |
| tagSpecific/repeat.cy.js | layout | 2 | none | I | `#_id_0` = document; repeats with blocks do not render as lists. |
| tagSpecific/sampleprimenumbers.cy.js | host | 2 | most | N | Same or different values across reload with saved state. |
| tagSpecific/samplerandomnumbers.cy.js | host | 2 | most | N | Same as sampleprimenumbers. |
| tagSpecific/sectioning.cy.js | layout | 18 | none | N | Headings, numbering, postponed aside rendering. 1 skipped. |
| tagSpecific/select.cy.js | layout | 1 | none | N | Not rendered as a list when it holds paragraphs. |
| tagSpecific/selectfromsequence.cy.js | host | 2 | none | N | Reload consistency. |
| tagSpecific/slider.cy.js | drag | 9 | most | N,C | Pointer drag, snapping, tick click, controls. Drop the state-variable checks. |
| tagSpecific/slopefield.cy.js | layout | 3 | none | Q | JSXGraph path geometry. |
| tagSpecific/spreadsheet.cy.js | core-state | 18 | most | Q,N | propIndex copies. The 8 fixed-cell and header tests are layout or a11y and could be ported. |
| tagSpecific/subsetofrealsinput.cy.js | drag | 2 | none | N | Clicking the number line adds a point; reload. |
| tagSpecific/tabular.cy.js | layout | 5 | none | N | Column padding geometry. |
| tagSpecific/text.cy.js | layout | 2 | most | N,I | Style and anchor of copies. |
| tagSpecific/textinput.cy.js | typing | 19 | none | N | Typing and keystroke races, focus; expanded sizing (layout half). |
| tagSpecific/updatevalue.cy.js | layout | 4 | none | N | Button height; label click over a shape. 1 skipped. |
| tagSpecific/valuelists.cy.js | layout | 1 | none | N | Rendered values. Text-only. |
| tagSpecific/vennMeasure.cy.js | layout | 1 | none | C | Counts JSXGraph elements. |
| tagSpecific/video.cy.js | host | 15 | some | N,C | YouTube iframe API stubbing, actions, segments watched, description. |
| variants/specifysinglevariant.cy.js | host | 4 | most | N,I | Variants plus reload; `_id_` inputs. |

## 3. Selector contract by author name (#3352)

### How DoenetViewer does it today

- The core assigns every renderer an `id`, in
  `doenetml-worker-javascript/src/core/RendererInstructionBuilder.ts` `getRendererId` (about
  line 1243):
  - An author-named component gets its **root name**. Inside a scope that name is qualified, for
    example `s1.z`, `r:1.a`, `cc.pw` or `editor::_id_0`.
  - Every other component gets `_id_<componentIdx>`.
  - In shuffled contexts it gets `_oid_<random>`.
- The renderers in `doenetml-legacy/src/Viewer/renderers` put that id (`componentInstructions.id`,
  `useDoenetRenderer.tsx:81`) on their root.
- Inner parts follow fixed suffixes:
  - `${id}_input` for textInput and booleanInput
  - `#${id} textarea` and `.mq-editable-field` for MathQuill
  - `${id}_button` for check work
  - `${id}-container`, `${id}-description`, `${id}-preview`, `${id}_title > button`
  - `${id}_next` for paginator controls
- Specs escape dots and colons with `cesc` (`packages/utils/src/url/url.ts`, which wraps
  `cssesc`).
- Unnamed inputs that an `<answer>` creates for itself are reached by looking up their index in
  stateVariables and building `#_id_<idx>`. This happens in answer, problem, paginator,
  specifysinglevariant and math.

### What the prototype offers today

- `renderers/element.tsx` computes `htmlId = generateHtmlId(...)` (`renderers/utils.ts`). That id
  is **`doenet-id-<flat-dast numeric id>`**, and it is left out for duplicate (copied) subtrees.
  It is not stable across cores and has no tie to the author's name.
- The author's name never reaches the renderers:
  - The Rust core drops the recognised `name` attribute from `attributes`.
  - `doenetml-worker-javascript/src/flatDast/flatDastFromJS.ts` sets `attributes: {}` and
    discards `childInstruction.id`.
  - The cells bridge (`doenetml-worker/src/cells/bridge.ts`, about line 831) builds each element
    with `attributes: {}` and no name. Yet `table.name(c)` is available, and it is already used
    for `rootName` in events and for `componentName` in state dumps.
- About 37 renderers in `renderers/doenet/` do not put `htmlId` on any element. The list:
  - text and structure: `p`, `text`, `number`, `boolean`, `document`, `problem`, `title`, `ol`,
    `ul`, `em`, `xref`, `point`
  - graphs: `graph`, every `graph-*` JSXGraph renderer, `in-graph-control`
  - other: `animate-from-sequence`, `_check-work`, `_click-target`, `_header`, `_input-credit`
- Input renderers put the same `htmlId` on the outer `<span>` (`_labeled-input.tsx`). The inner
  `<input>` has no id.
- The prototype `mathInput` is a plain `<input type="text">` (`CommitField`), **not MathQuill**.
  The prototype has no virtual keyboard.
- The prototype specs work around all this with structural selectors, such as
  `.doenet-document .text-input input` and `cy.contains(".para", ...)`.
- The harness (`test-cypress/src/CypressTest.tsx`) took
  `prototypeCoreType: "rust" | "javascript"`; PR #3340 added `"cells"`. Since
  #3458 the prototype runs only the cells core, and the harness takes no core
  type. It exposes no `returnAllStateVariables` or `callAction` hooks for the
  prototype.

**Can an author-named element be found today? No.** Only structural or text selectors work.

### Proposal

This is tracked in #3352.

1. **Carry the name in flat DAST.** Add an optional `data.htmlId` (string) to `ElementData`.
   The cells bridge fills it with the same scheme as `getRendererId`:
   - the author name, qualified inside a scope (`s1.z`, `r:1.a`)
   - nothing for unnamed components, shuffled-order components and duplicates

   The JS-core path passes `childInstruction.id` through when it is not an `_id_` or `_oid_` id.
   The Rust core can follow later or leave the field unset.
2. **`generateHtmlId`** returns `data.htmlId` when it is present and otherwise falls back to
   `doenet-id-N`. Duplicate suppression stays as it is.
3. **Every renderer puts `htmlId` on its root element**, and inner parts get the DoenetViewer
   suffixes:

   | Renderer | Required ids |
   |---|---|
   | textInput, booleanInput, numberInput | `#${id}_input` on the native control |
   | mathInput (MathQuill) | `#${id} textarea`, `#${id} .mq-editable-field` |
   | check work (answer, input credit) | `#${id}_button` |
   | graph, image, video, mathInput preview | `#${id}-container`, `#${id}-description`, `#${id}-preview` |
   | disclosure (section, aside, hint, solution) | `#${id}_title > button` |
   | paginator | `#${id}_next`, `#${id}_previous` |

   With these in place, most selectors in the "yes" families carry over unchanged.
4. **Inputs an answer creates for itself**: address them through the answer's name. Use
   `#answer1 textarea` and `#answer1_button`, or a `data-input-of="answer1"` attribute. Ported
   specs then never need `_id_<idx>` from stateVariables.
5. **JSXGraph children** cannot carry DOM ids. Tests address the board as `#g` or
   `#g-container` and reach points through screen coordinates, keyboard focus, or the
   `aria-label` of graph controls, as graphicControls already does.
6. **Harness**: use the `prototypeCoreType: "cells"` option from PR #3340, and add a `#ready`
   or equivalent load-complete marker.

**Renderers that need changes**:
- Add `htmlId` (all the renderers listed above):
  - text and structure: p, text, number, boolean, document, problem, title, ol, ul, em, xref,
    point
  - graphs: graph and the graph-* renderers (container id only), in-graph-control
  - other: animate-from-sequence, _check-work, _click-target, _header
- Add inner suffix ids: _labeled-input / CommitField (text-input, math-input, number-input),
  boolean-input, choice-input, matrix-input, _button / _check-work, hint, solution, division
  (disclosure), paginator, media (container and description).
- Replace math-input with a MathQuill implementation.

## 4. Porting families, in order

A ported case that fails on the prototype for a recorded reason is a **known failure**:
`knownFailure(issue, reason, title, fn)` in `test-cypress/cypress/e2e/prototype/prototype.js`. It
runs, passes while it fails, and fails once it passes, so a fix must turn it back into an `it`,
as a spec case's `expectedFailures: cells:` marker works. Its title names the issue. Where only
one step of an original case fails, that step is a known failure of its own and the rest stays
an `it`.

Two helpers in `prototype/prototype.js` replace the original specs' core hooks:
`dragInGraph(board, from, to)` moves an object in a graph with a real pointer drag where the
original called `callAction1`, and `setRunnerFlag(flag)` turns on a test runner flag
(`allowLocalState`, `autoSubmit`, `readOnly`) as the originals do by hand. A reload case keeps
its state in the local store, as in the original.

Estimates count ported tests after dropping the state-variable-only assertions and the
reload/host cases, which move to family 7.

1. **Math input typing**, about 55 tests.
   - **Started** in `test-cypress/cypress/e2e/prototype/mathInputTag.cy.js`: natural input,
     the two commit/blur cases, and the fraction input's typing,
     prefill and `bindValueTo`. The spec's header lists what is not ported yet and why: the
     preview, `minWidth`, a description, function names, the virtual keyboard (#2928), the
     given-bar cases, which read the LaTeX the input holds (#3359), and `prefillLatex`, which
     the cells core does not have yet (#2996).
   - **Ported** in `prototype/mathInputUiTag.cy.js`: every `tagSpecific/mathinput.cy.js` case
     that runs as written (preview, Escape, minWidth, descriptions, function names, a math input
     in a graph), most as known failures; and `prototype/matrixInputTag.cy.js`. The cases that
     read the input's state now show it in the document instead (`$mi.rawRendererValue`,
     `$ans.creditAchieved`), and the moved-input case drags with `dragInGraph`.
   - Precondition: a MathQuill `mathInput` in the prototype (#2928), plus contract items 1
     to 3 (#3352). The prototype's `mathInput` is now a MathQuill field, and name-based ids are
     in (#3352); the preview and the virtual keyboard are not.
   - Specs:
     - `tagSpecific/mathinput.cy.js`, about 30: natural input, preview lifecycle, Escape and
       focus, minWidth
     - `tagSpecific/fractioninput.cy.js`, 4
     - `accessibility/mathInputAndroidKeyboard.cy.js`, about 20 (IME key sequences)
     - `prototype/mRendering.cy.js`, 1 (switch to name selectors)
2. **Text input, answers and check work**, about 75 tests.
   - **Started**: `test-cypress/cypress/e2e/prototype/textInputTag.cy.js` (a binding case) and
     `prototype/answerTag.cy.js` (the two text-answer check-work cases; Enter in an answer's
     input submits it, as in `DoenetViewer`). The math-answer cases wait on the prototype's
     math input sending what is typed before it is committed (#2928, #2996).
   - Specs:
     - `prototype/textInput.cy.js`, 1
     - `prototype/sectionTitleUpdate.cy.js`, 1
     - `tagSpecific/textinput.cy.js`, about 12: typing, keystroke races, focus. The expanded
       sizing cases go to family 6.
     - `tagSpecific/answer.cy.js`, about 25
     - `tagSpecific/problem.cy.js`, about 15: section- and document-wide check work
     - `tagSpecific/fractioninput.cy.js`: ported whole in `prototype/fractionInputTag.cy.js`
     - `tagSpecific/codeeditor.cy.js`: **ported** in `prototype/codeeditorTag.cy.js`. The
       results viewer's state is checked on what it draws (`#editor::p1`). Not ported: the
       two cases skipped in the original, and the Comlink keystroke race. A self-reference
       shows "Error: error", not a circular dependency: a known failure.
   - Needs contract item 4 (inputs an answer creates for itself).
   - **Ported** in `prototype/textInputUiTag.cy.js` and `prototype/answerChecksTag.cy.js`: the
     cases of `tagSpecific/textinput.cy.js` and `tagSpecific/answer.cy.js` that run as written,
     with only the loader changed. `textInputUiTag` also holds the two reload cases (local
     store); the three keystroke races of `textinput.cy.js` hold back `DoenetViewer`'s Comlink
     messages, which the cells worker doesn't use, so they stay with
     `doenetml/test/text-input.test.tsx`.
   - **Ported** in `prototype/answerTag.cy.js`: attempts and disable after correct for each
     kind of input, choices inline and in a block, submit labels, credit by attempt, and a
     press after validation. In `prototype/problemTag.cy.js`: section-, document- and outer
     section-wide check work, its attempts and its submit labels. Since then also: the math
     answer's integrated button (known failure, row 41), auto submit through the runner's flag
     (known failure: the buttons still draw), the reload cases of math and text answers and of a
     just-submitted answer (local store, the point moved with `dragInGraph`), and the
     document's credit through `<document name="doc">` (`$_document1` is CORE-REQUESTS row 51).
     `problemTag.cy.js` now also holds the list and layout cases, the reload of a problem's
     state, and document-wide check work superseding a section's (a known failure: the
     document's button stays unvalidated after the switch).
3. **Keyboard, focus and choice controls**, about 75 tests.
   - **Ported** whole in `test-cypress/cypress/e2e/prototype/hintTag.cy.js`: hints with and
     without a title (the hint's heading draws its title, sent as a section's is), the copied
     hint (by its qualified ids, `revised.title1`) and the read-only flag. The last two are
     known failures: a copied hint opens with its original (CORE-REQUESTS row 49), and the view
     doesn't disable an input under `readOnly`.
   - Specs:
     - `tagSpecific/booleaninput.cy.js`, about 8
     - `tagSpecific/choiceinput.cy.js`, about 20
     - `tagSpecific/clickTarget.cy.js`, 7
     - `tagSpecific/hint.cy.js`, 3
     - `accessibility/disclosureToggleAccessibility.cy.js`, 8
     - `accessibility/graphMathLabelTabOrder.cy.js`, 6
     - `tagSpecific/parsons.cy.js`, 2
     - `tagSpecific/cardSort.cy.js`, 10
     - `tagSpecific/matching.cy.js`, 16
   - **Ported** whole, each load sent to the prototype: the keyboard specs of
     `accessibility/`, as `prototype/keyboardVirtualClosedFocus.cy.js`,
     `keyboardVirtualTouchTargets.cy.js`, `keyboardMathInputSystem.cy.js` and
     `keyboardMathInputAndroid.cy.js` (34 cases, all passing).
   - **Ported** whole in `prototype/choiceInputTag.cy.js`: `tagSpecific/choiceinput.cy.js`,
     the menu placement cases too, with the viewer's scroll container `.doenet-viewer` read as
     `.doenet-document`. The non-inline focus case is a known failure (no `focused` prop,
     CORE-REQUESTS row 42).
   - **Ported** whole, with the original's reads of state variables left out:
     `prototype/booleanInputTag.cy.js` (`tagSpecific/booleaninput.cy.js`),
     `prototype/clickTargetTag.cy.js` (`tagSpecific/clickTarget.cy.js`; the prototype draws a
     click target as `DoenetViewer` does, a `span.doenet-click-target[role=button]` around it),
     `prototype/updateValueTag.cy.js` (`tagSpecific/updatevalue.cy.js` but its skipped
     read-only case), `prototype/a11yDisclosureToggleAccessibility.cy.js` and
     `prototype/parsonsTag.cy.js` (`tagSpecific/parsons.cy.js`).
   - **Ported** whole: `prototype/matchingTag.cy.js` and `prototype/cardSortTag.cy.js`.
     Matching passes 12 of 16. Known failures (#3349, CORE-REQUESTS rows 102–104): item feedback draws no marks, ids
     inside the items count up in the order written, a response keeps its runs of
     spaces in a select's option, and a matching's submission sends no `submitted` event.
     All 10 cardSort cases are known failures: the cells core doesn't support `<cardSort>`
     yet (#3349, CORE-REQUESTS row 101).
4. **Sliders and graph controls (drag)**, about 60 tests.
   - Specs:
     - `tagSpecific/slider.cy.js`, 9
     - `tagSpecific/graphicControls.cy.js`, about 45
     - `tagSpecific/subsetofrealsinput.cy.js`, 1 (number-line click; it loads beside the
       editor, so it waits on the prototype's editor wrapper)
     - `accessibility/graphControlsAccessibility.cy.js`, 1
   - **Ported** whole in `prototype/sliderTag.cy.js`: `tagSpecific/slider.cy.js`. The
     prototype's slider is a native range input whose value is the slider's value, not its
     index. The width case is a known failure: the slider ignores an authored width.
   - **Ported** whole: `prototype/graphicControlsTag.cy.js` (`tagSpecific/graphicControls.cy.js`;
     one case is a known failure: a regular polygon's radius control can't go to 0 and back, #5282;
     four of a graph drawn by PreFigure, #3345, were and pass now). `subsetofrealsinput.cy.js` is left
     for family 7, since it needs host flags and the editor.
   - Add a few new **real pointer drags of JSXGraph points**, because no existing spec covers
     them: the graph specs move objects with `win.callAction1`, not the pointer.
5. **Accessibility (axe and aria)**, about 100 tests.
   - `prototype/a11yBasicTests.cy.js` now holds every case of `accessibility/basicTests.cy.js`
     but the two that load `DoenetEditor`: the runner draws the prototype only as a viewer
     (#2919). The preview cases are known failures (#2928).
   - **Ported**: `prototype/a11yBasicTests.cy.js`, `prototype/a11yMathInputAriaLabelledby.cy.js`
     and `prototype/a11yGraphMathLabelTabOrder.cy.js`, whole files with each load sent to the
     prototype and axe scoped to `.doenet-document`; and
     `prototype/a11yStyleDefinitionAccessibility.cy.js`, which reads the core's diagnostics
     through `returnDiagnostics1`, given by the prototype's page viewer as `DoenetViewer` gives it.
   - **Ported** the same way: `prototype/a11yListItemParagraphRoles.cy.js`,
     `a11yDescriptionAccessibility.cy.js`, `a11yGraphControlsAccessibility.cy.js`,
     `a11ySectionTitleColorAccessibility.cy.js`, `a11yDarkModeRendererAccessibility.cy.js` and
     `a11yDarkModeVisibilityRegressions.cy.js`, axe and the theme checks scoped to
     `.doenet-document`. What the cells core's view doesn't send for them (an input's
     `<description>`, a `<label for>` written apart, a button's label content, a fixed click
     target) is asked for on #2927.
   - Specs:
     - `accessibility/basicTests.cy.js`, about 35
     - `accessibility/mathInputAriaLabelledby.cy.js`, 5
     - `accessibility/listItemParagraphRoles.cy.js`, 9
     - `accessibility/descriptionAccessibility.cy.js` (looped)
     - `accessibility/styleDefinitionAccessibility.cy.js`, 14
     - `accessibility/sectionTitleColorAccessibility.cy.js`, 11
     - `accessibility/darkModeRendererAccessibility.cy.js`, about 12
     - `tagSpecific/matrixinput.cy.js`, 4
     - the a11y parts of `tagSpecific/spreadsheet.cy.js` (fixed and header cells, about 8)
6. **Layout and rendering, per renderer as it reaches parity**, about 150 tests.
   - **Ported**: `prototype/layoutParagraphmarkup.cy.js`, `layoutBlockquote.cy.js`,
     `layoutSelect.cy.js` and `layoutRenderCommas.cy.js`, whole files. The two "test
     renderers" cases of `renderCommas` read the rendered text only, not each element's `text`
     state variable; both are known failures on CORE-REQUESTS row 23 (#3960).
   - **Ported** whole after all: `prototype/listTag.cy.js` (`tagSpecific/list.cy.js`,
     20 `it` sites, 37 tests with its loops, all pass on 2026-12-25). The renderer gaps
     first found here (list numbers off the first row, choice inputs with no label
     element) were fixed since.
   - **Ported**: `prototype/sectioningTag.cy.js` (`tagSpecific/sectioning.cy.js`, 10 of
     15 pass, its skipped theorem case kept skipped as in the original; the two
     postponeRendering cases aren't ported, an accepted difference: the cells core renders
     at load, so there's no Initializing state) and
     `prototype/labelTag.cy.js` (`tagSpecific/label.cy.js`, all 6 pass). Known failures: in
     sectioning, the `boxed` prop and a ref to an untitled section (CORE-REQUESTS
     rows 105 and 107).
   - **Ported** whole after all: `prototype/tabularTag.cy.js` (`tagSpecific/tabular.cy.js`,
     the cell padding, all 5 pass) and `prototype/mathdisplayTag.cy.js`
     (`tagSpecific/mathdisplay.cy.js`). In mathdisplay, the 4 numbered-equation cases are
     known failures: a ref to a numbered equation draws no text (CORE-REQUESTS row 105).
   - MathJax:
     - `tagSpecific/mathdisplay.cy.js`
     - `tagSpecific/mathEmbeddedInputs.cy.js`: **ported** whole in
       `prototype/mathEmbeddedInputsTag.cy.js`, with the same classes and ids. All 22
       pass.
     - `tagSpecific/paragraphmarkup.cy.js`
     - `tagSpecific/label.cy.js`
   - Structure:
     - `tagSpecific/list.cy.js`
     - `tagSpecific/sectioning.cy.js`
     - `tagSpecific/tabular.cy.js`
     - `tagSpecific/textinput.cy.js` (sizing)
     - `tagSpecific/updatevalue.cy.js`
     - `tagSpecific/image.cy.js`: **ported** whole in `prototype/imageTag.cy.js`, its reads
       of the internal `widthForGraph` left out. Known failures: an image in a graph (no
       `anchor`, and a width written with a reference reads ＿; CORE-REQUESTS row 72),
       including the graph image whose source is written with a reference.
     - `tagSpecific/ref.cy.js`: **ported** in `prototype/refTag.cy.js`, but for the five
       cases skipped in the original. Clicking a ref to a section doesn't set the URL's hash,
       a known failure.
     - `tagSpecific/blockquote.cy.js`
     - `chemistry/atom.cy.js`
   - JSXGraph. **Ported** whole, in `prototype/`: `graphTag`, `legendTag`, `labelMaskTag`,
     `lineFamilyLabelsTag`, `slopeFieldTag`, `pegboardTag`, `polygonBordersTag` and
     `lineSegmentTag` (`.cy.js`). `pointTag` and `circleTag` are ported whole (but a case
     skipped in the original): their reload cases move the object with a real pointer drag,
     `dragInGraph` in `prototype/prototype.js`, and reload from the local store
     (`allowLocalState`). `prototype/pointvectorlistsTag.cy.js` drags the list entries with
     `dragInGraph` where the original called `callAction1`; the vector list's case is a known
     failure (a vector list's copy draws as ＿). `vennMeasure.cy.js` is skipped in the original, so it isn't ported.
     - `tagSpecific/graph.cy.js`
     - `tagSpecific/legend.cy.js`
     - `tagSpecific/labelMask.cy.js`
     - `tagSpecific/lineFamilyLabels.cy.js`
     - `tagSpecific/slopefield.cy.js`
     - `tagSpecific/pegboard.cy.js`
     - `tagSpecific/point.cy.js`
     - `tagSpecific/circle.cy.js`
     - `tagSpecific/polygonBorders.cy.js`
     - `tagSpecific/pointvectorlists.cy.js`
     - `tagSpecific/linesegment.cy.js`
     - `dynamicalsystem/odesystem.cy.js`
     - `tagSpecific/vennMeasure.cy.js`
   - Colors:
     - `accessibility/darkModeVisibilityRegressions.cy.js`
     - `tagSpecific/math.cy.js` and `tagSpecific/text.cy.js` (style parts). **Ported** whole
       in `prototype/mathTag.cy.js` and `prototype/textTag.cy.js`. A copy made by a macro is
       found by the id the prototype gives it, its parent's name and its place (`p1:1`), an
       author-visible difference from `DoenetViewer`. The texts and maths are dragged with
       `dragInGraph`. Known failures: a text has no style or anchor props, a math has no
       `textStyleDescription`, and a math's value copied into a graph isn't drawn there. The
       math reload case passes.
   - Errors: `errorsAndWarnings/errors.cy.js`
   - Text-only rendering specs (port only as smoke tests, since Vitest covers them):
   - **Ported** whole in `prototype/`: `listsamplersTag`, `collectsortshuffleTag` and
     `repeatTag` (`.cy.js`). The repeat cases name the document (`<document name="doc">`),
     where the original read it as `#_id_0`: the prototype gives an unnamed document no
     id. Known failures, on CORE-REQUESTS rows 97–99 (row 96, a math sequence whose count
     follows a value, is fixed and passes): the wording of selectFromSequence's error, a bare copy of a collect, and a value
     written to a sorted entry. collectsortshuffle's last two are their own cases, so the
     rest of its case still runs.
     - `baseComponent/renderCommas.cy.js`
     - `tagSpecific/valuelists.cy.js`
     - `tagSpecific/listsamplers.cy.js`
     - `tagSpecific/listoperators.cy.js`
     - `tagSpecific/collectsortshuffle.cy.js`
     - `tagSpecific/repeat.cy.js`
     - `tagSpecific/select.cy.js`
7. **Host API (flags, saved state, events, variants)**, about 60 tests. These wait on the
   prototype's host API.
   - **Ported** (the prototype takes `DoenetViewer`'s props, #3996), in `prototype/`:
     - `docViewerVariantSelector.cy.js` (`DocViewer/variantSelector.cy.js`): the variant
       index is read from the picker's previous button, not `sharedParameters`;
     - `docViewerAttributes.cy.js` (`DocViewer/docViewerAttributes.cy.js`): all pass,
       `render={false}` (#2918) and a random variant without a requested index (#3996)
       included;
     - `docViewerSaveLoadState.cy.js` (`DocViewer/saveLoadState.cy.js` and
       `flushStateOnPageHide.cy.js`): the point is moved through a bound `<mathInput>`,
       not `callAction1`; one more case reloads through `initialState`. All pass: the cells
       worker throttles its reports to the host as the JavaScript core does, and the
       prototype hands the host what the throttle holds back when the page hides;
     - `docViewerFailedRestoreHold.cy.js` (`doenetml`'s component spec
       `DoenetViewer.failedRestoreHold.cy.tsx`, #2759): a host's error answer to
       `SPLICE.getState` is a notice in the document's status region, and the reports are held back until
       the reader replaces the saved work or a later answer restores it; saved work in a
       format the core can't read (#1944) is told of and held for in the same way;
     - `docViewerSubmitAllAnswers.cy.js` (the prototype's own; no `DocViewer` spec covers it):
       a host's `SPLICE.submitAllAnswers` submits every answer and is answered with
       `SPLICE.submitAllAnswers.response`;
     - `docViewerDocument.cy.js` (`DocViewer/documentLang.cy.js`, `viewerScrolling.cy.js`,
       `documentBuildFailure.cy.js`): `$doc.locale`
       passes now (CORE-REQUESTS row 55); no `__doenetTestCoreInitHook` seam (#3996);
     - `docViewerClickToNavigate.cy.js` (`DocViewer/clickToNavigate.cy.js`): Cmd+click on
       a point of a copied graph finds no source (CORE-REQUESTS row 85);
     - `docViewerI18n.cy.js` (`DocViewer/i18n.cy.js`): the Arabic check-work label
       (a catalog gap), math islands not pinned left-to-right (#2930), the lineSegment
       ignored-attribute warning untranslated for a Spanish reader (#3997), no math input
       preview (#2928). Its diagnostics cases assert the spec's warnings (code
       `cells-attribute-ignored`, one at each ignored attribute; docs/tags/lineSegment.md,
       #4071), not the JS core's info doenet-i0001;
     - `errorsTag.cy.js` (`errorsAndWarnings/errors.cy.js`): the graph's drawn points
       stand for `graphicalDescendants`; all 4 cases are known failures (CORE-REQUESTS rows 59–61, and
       the placement of an error in a graph).
     - `variantsSingle.cy.js` (`variants/specifysinglevariant.cy.js`): with local state, a
       reload restores the attempt's variant. What each variant selected is read from what
       is drawn (a choice input's choices in the order shown, a selected value), not from
       `choiceOrder` or `selectedIndices`. 3 of the 4 cases are known failures:
       CORE-REQUESTS rows 71, 75 and 79;
     - `atomTag.cy.js`, `odesystemTag.cy.js`, `submitEvents.cy.ts`, and `videoProgress.cy.js`
       (no video props, CORE-REQUESTS row 66);
     - `pointlocationValidation.cy.js` (`answerValidation/pointlocation.cy.js`): the point is
       dragged with `dragInGraph` and read from a `<math>` of its coords.
   - **Author-visible id**: the number a `<selectFromSequence name="s">` selects is
     `#s:1` in the prototype; `DoenetViewer` gives `#s`.
   - Specs:
     - `DocViewer/saveLoadState.cy.js`
     - `DocViewer/flushStateOnPageHide.cy.js`
     - `DocViewer/variantSelector.cy.js`
     - `DocViewer/docViewerAttributes.cy.js`
     - `DocViewer/documentLang.cy.js`
     - `DocViewer/documentBuildFailure.cy.js`
     - `DocViewer/clickToNavigate.cy.js`
     - `DocViewer/i18n.cy.js` (selected)
     - `events/submitEvents.cy.ts`
     - `variants/specifysinglevariant.cy.js`
     - `tagSpecific/sampleprimenumbers.cy.js`
     - `tagSpecific/samplerandomnumbers.cy.js`
     - `tagSpecific/selectfromsequence.cy.js` (as `selectfromsequenceTag.cy.js`)
     - `tagSpecific/subsetofrealsinput.cy.js` (as `subsetofrealsinputTag.cy.js`, its
       second case beside the prototype's editor)
     - `tagSpecific/pretzel.cy.js`
   - **Ported** whole in `prototype/`: `pretzelTag.cy.js` (the problem order the original
     read from state variables is read from the statements drawn), `sampleprimenumbersTag`
     and `samplerandomnumbersTag` (`.cy.js`; the samples are read from the numbers drawn, the
     random ones with `displayDigits="15"`). Both pass whole, the reload without saved state
     included (#3996).
     - `answerValidation/pointlocation.cy.js`
     - reload cases from mathinput, textinput and matrixinput
     - `answerValidation/videoProgress.cy.js` (YouTube API)
   - **Ported**: `prototype/videoTag.cy.js` holds all 15 cases of `tagSpecific/video.cy.js`.
     segmentsWatched is shown in the document and read in pairs. The 8 cases that read a
     video's state, time or duration (4 on youtube.com, 4 on a fake player) are known
     failures on CORE-REQUESTS row 66. The youtube.com cases need the network CI has;
     `SKIP_YOUTUBE_TESTS` leaves them out.
8. **Prefigure**, 33 tests, once the prototype has a prefigure graph renderer. The specs are
   mostly renderer-level and can move almost unchanged.
   - **Ported**, each load sent to the prototype: every spec of `prefigure/` but the opt-in
     `prefigureLiveAccessibility.cy.js`, as `prototype/prefigure*.cy.js`. The prototype has
     no PreFigure renderer (#2925), so each case that needs a build is a known failure; the
     cases that check nothing is built or loaded pass.

**Ported after all**: `prototype/paginatorTag.cy.js` holds the 4 cases of
`tagSpecific/paginator.cy.js` that aren't skipped. Its reads of state variables became
checks on the page, and `$_document1` became `$doc` on a named `<document>`. The document's
credit is a known failure: a duplicate name in the document drops an answer from it (row 52).
`prototype/lineTag.cy.js` holds `tagSpecific/line.cy.js`: the points are dragged with
`dragInGraph` and read from the page, and the line reloads from the local store.
`prototype/spreadsheetTag.cy.js` holds all of `tagSpecific/spreadsheet.cy.js`: the
extracted points case reads the table drawn and shows each point list in a paragraph.
The propIndex and pointsIn cases are known failures (#2970), and so are a fixed
spreadsheet, a cell fixed late and a row made a header late.
`prototype/animatefromsequenceTag.cy.js` holds all 18 cases of
`tagSpecific/animatefromsequence.cy.js`. Each animator's value, selectedIndex and
animationOn are shown in the document and read from the page, and a slider is dragged
where the original called changeValue. 3 cases are known failures on core gaps
(CORE-REQUESTS rows 89–91): a collect of paragraphs, a copied 3D point's xs, and invalid
targets reported as errors. Rows 86–88 are fixed (AF), and those cases pass.

**Do not port**:

- core-state (35 tests): `dynamicalsystem/cobwebpolyline.cy.js`, and
  `tagSpecific/componentsize.cy.js` and `tagSpecific/curve.bezier.cy.js` (all skipped).
- docviewer-dom (11 tests): `DocViewer/offscreenUpdates.cy.js`,
  `DocViewer/documentStopped.cy.js`, `DocViewer/actionResults.cy.js`,
  `DocViewer/unenteredEdits.cy.js`.
- `standalone/*`: keep them as they are. At the switch `@doenet/standalone` itself becomes
  the prototype, and they are the gate for that step.

The editor specs are **ported**, the prototype drawn inside `DoenetEditor` (the runner's
`showEditor` with `usePrototype`): `EditorViewer/*.cy.js` as
`prototype/editorViewer*.cy.js`, and `accessibility/darkModeEditorAccessibility.cy.js` and
`darkModeCodeEditorAccessibility.cy.js` as `prototype/a11yDarkModeEditorAccessibility.cy.js`
and `a11yDarkModeCodeEditorAccessibility.cy.js`. The known failures are diagnostics the
cells core doesn't give, or gives in other words.

## 5. The gap at the exit's criterion 3 (2026-12-24)

What is left of the old Cypress specs that no spec runs against the
prototype, checked on 66f689720. `standalone/*` stays unported (it is the
switch's gate), and the memory-benchmark JS pages are not ports.

### 5.1 The e2e specs

Of the 116 e2e specs outside `standalone/` and `prototype/`, 107 are the
source of a prototype spec. Where a port has fewer cases than its source
(answer, textinput, sectioning, codeeditor, the dark-mode codeEditor
scan), the cases it lacks are either named in its header as not ported
(`it.skip` cases; the Comlink keystroke races; JS's postponeRendering
"Initializing") or renamed (answer's attempts and disable cases, split by
input kind). The rest:

| spec | cases | status |
|---|---|---|
| `dynamicalsystem/cobwebpolyline.cy.js` | 2 | ported: `prototype/cobwebpolylineTag.cy.js`, both known failures on CORE-REQUESTS rows 212, 213 and 214, and a case that no id repeats with two copies of a `doenet:` module |
| `DocViewer/offscreenUpdates.cy.js` | 6 | ported: `prototype/docViewerOffscreenUpdates.cy.js`, what a reader sees (3 cases); the checks on DoenetViewer's update order, its typeset queue and its worker messages are not ported, each named in its header |
| `DocViewer/unenteredEdits.cy.js` | 2 | ported: `prototype/docViewerUnenteredEdits.cy.js` |
| `DocViewer/documentStopped.cy.js` | 2 | ported: `prototype/docViewerDocumentStopped.cy.js`; the first case checks the spec's outcome (e0005 at the cycle, the rest renders), a known failure on the cells core |
| `events/submitEvents.cy.ts` | 1 | ported earlier: `prototype/submitEvents.cy.ts` |
| `DocViewer/actionResults.cy.js` | 1 | covered: `callAction1` is the JS core's window API; the host's half, `SPLICE.submitAllAnswers.response` with `success` true and false, is checked in `test/host.test.ts` and `prototype/docViewerSubmitAllAnswers.cy.js` |
| `prefigure/prefigureLiveAccessibility.cy.js` | 1 | ported by stream PF1 (c0c253c0): `prototype/prefigureLiveAccessibility.cy.js`, under the original's `RUN_LIVE_PREFIGURE_ACCESSIBILITY` gate, a self-checking known failure on CORE-REQUESTS row 188 (the cells view gives the converter no authored annotations) |
| `tagSpecific/vennMeasure.cy.js` | 1 | not a port: a memory-workstream measurement of the JS page (#1441) |
| `tagSpecific/curve.bezier.cy.js` | 0 | nothing to port: every case is `it.skip` |
| `tagSpecific/componentsize.cy.js` | 0 | nothing to port: every case is `it.skip` |

### 5.3 Case by case (2026-12-25)

Every source case title outside `prototype/` and `standalone/` checked
against the prototype specs' text, on 87535495e. The sources have 875 `it`
sites (and 24 `it.skip`); the ports have 925 `it` and `knownFailure` sites.
34 titles had no match. This table is the record of what is left
(the orchestrator's decision, 2026-12-25), and it is all ported or settled:

| source | cases | status |
|---|---|---|
| `tagSpecific/list.cy.js` | 20 | **ported**: `prototype/listTag.cy.js`, all 37 tests pass |
| `tagSpecific/textinput.cy.js`, `mathinput.cy.js`, `codeeditor.cy.js`: "keeps every key when core replies before the renderer update" and two textinput cases on held-back updates | 6 | **ported**: `prototype/coreRepliesLate.cy.js`, all 6 pass. The core's replies are held and let through one at a time (`prototype/holdCoreReplies.js`), the cells core's form of the race. The replaced-core case found that an action sent to a replaced worker never settled, so the input kept its old text after a rebuild; fixed in the prototype (`startNewLoad`, `test/action-overtaken.test.ts`) |
| `tagSpecific/slider.cy.js` "computes values from its current from, step, and items" | 1 | settled: split in the port, the items half its own case, "a text slider takes its current items", once a known failure (#3348), which passes now |
| `tagSpecific/slider.cy.js` "snaps to core-constrained on mouseup" | 1 | **ported whole**: the port now has the original's title and its checks while the drag is held (the dragged handle stays at 5, the other slider shows 6) |
| `accessibility/listItemParagraphRoles.cy.js` "content pulled in by a composite claims the lead of its list item" | 1 | settled: ported as "content pulled in by a copy leads its list item like its own", a decided difference (a copy has no wrapper of its own, #4042) |
| `DocViewer/offscreenUpdates.cy.js` "a keystroke updates what is on screen before what is far away" | 1 | settled: named in the port's header (it checks the JS viewer's update order; the cells core sends every update at once) |
| `DocViewer/documentStopped.cy.js` "with no retry", `documentBuildFailure.cy.js` "the seam does not fail" | 2 | settled: named in the ports' headers |
| `DocViewer/actionResults.cy.js` | 1 | settled: covered, see 5.1 |
| `tagSpecific/vennMeasure.cy.js` | 1 | settled: not a port, see 5.1 |

### 5.2 The component specs

`packages/doenetml-legacy/test/cypress/component/*.cy.tsx` mount `DoenetViewer`
and `DoenetEditor` themselves. When the prototype takes `DoenetViewer`'s
name they are the product's, so they count. Each case against a prototype
test:

This map covers 35 specs and 153 `it` call sites (156 tests at run time, because one loop runs 4 times) in `packages/doenetml-legacy/test/cypress/component/`. Each one is checked against the prototype's tests (on 66f689720).

Path prefixes used below:
- `P/` = `packages/doenetml/test/` (vitest)
- `E/` = `packages/test-cypress/cypress/e2e/prototype/` (Cypress e2e on the prototype, `usePrototype`)
- `W/` = `packages/doenetml-worker/test/` (vitest)
- `S/` = `packages/doenetml/src/`

Verdicts:
- **covered**: a prototype test checks the same behaviour. "(partial)" means some of the original's assertions are missing, and the note says which.
- **port**: the behaviour exists, or must exist, in the prototype, but no prototype test checks it.
- **port (gap)**: as port, but the prototype does not do this today, so a ported test would fail.
- **JS-only**: the case tests a mechanism the prototype does not have.
- **keep**: the case does not mount a viewer. It tests a shared library (MathQuill in `@doenet/ui-components`, or the legacy editor's lazy seam), so the viewer swap does not affect it.
- **decision**: the prototype deliberately behaves differently, or the feature is absent. Someone has to choose between "port it" and "JS-only".

Background facts used throughout:
- The prototype's `DoenetEditor` *is* the legacy editor with the prototype's `DoenetML` as its viewer (`S/doenet-editor.tsx:2-5, 36-79`). All editor chrome (footer tabs, diagnostics panel, context help, ref handle, Update/Reset, Ctrl+S) is the same `@doenet/doenetml` code. So every DoenetEditor case is a "port": re-mount it on the prototype's `DoenetEditor`. `P/doenet-editor.test.tsx` checks only that it mounts (`:38`) and passes keyboard props (`:84`).
- The prototype's own `<codeEditor>` element has similar chrome (`S/renderers/doenet/code-editor.tsx`), tested in `P/code-editor-results.test.tsx`. That is a different component (a DoenetML tag, not the `DoenetEditor` API). I cite it only as an analog, never as coverage.
- Boot in the prototype: `S/state/redux-slices/dast/thunks.ts:136-223` (`setSourceAndStartWorker`).
  - Only the handshake is time-boxed (`S/state/boot.ts:118-135`), and a hung handshake is retried with a fresh worker.
  - A *rejected* handshake fails at once with no retry (`dast/thunks.ts:192-194`).
  - Stale loads are dropped by `loadGeneration` (`S/state/instance.ts:52-59`).
  - The load is started only from `PageViewer`'s effect keyed on `[source, flagsKey, attemptKey]` (`S/viewer/page-viewer.tsx:129-141`). `render` only gates drawing (`page-viewer.tsx:146-148`).
  - A failed load shows the `role=alert` pane with `loadError` only (`page-viewer.tsx:149-168`). There is no retry offer. The message is "This document could not be started. Please reload the page." (`boot.ts:28-29`).

---

## ChunkLoadErrorBoundary.cy.tsx (3)

| case | verdict | evidence |
|---|---|---|
| replaces a failed chunk fetch with the renderer-load-failed placeholder | keep | Mounts the legacy `ChunkLoadErrorBoundary` class directly (`packages/doenetml-editor/src/utils/lazyChunk.tsx`). It guards the shared editor's lazy chunk (`packages/doenetml-editor/src/EditorViewer/EditorViewerLazy.tsx`), which the prototype's `DoenetEditor` still renders (`S/doenet-editor.tsx:72`). The prototype has no chunk-only boundary of its own. Its `RendererErrorBoundary` (`S/renderers/renderer-error-boundary.tsx:10`) catches *every* render error, a different contract, tested in `P/renderer-error-boundary.test.tsx:55`. |
| re-throws anything that is not a chunk-load failure | keep | Same as above. The prototype's boundary deliberately does the opposite: it boxes everything (`P/renderer-error-boundary.test.tsx:109`). |
| renders its children when nothing throws | keep | Same as above. |

## DoenetEditor.chromeLocale.cy.tsx (6)

| case | verdict | evidence |
|---|---|---|
| renders the footer, the panel and the controls in Spanish | covered | `E/editorChromeLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| says where a diagnostic was found in the same language as the diagnostic | covered | `E/editorChromeLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| takes the language from a `<document lang>` the host never mentioned | covered | `E/editorChromeLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| keeps the link inside the heading a translation writes around it | covered | `E/editorChromeLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| renders it in English when nothing asks for another language | covered | `E/editorChromeLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| translates the update button when the word changes, not when it is stored | covered | `E/editorChromeLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |

## DoenetEditor.contextHelp.cy.tsx (7)

All seven are editor chrome plus LSP, viewer-independent code, but mounted through `DoenetEditor`. `E/editorViewerContextSensitiveHelp.cy.js` covers adjacent *cursor-on-name* cases only (`:72` tag name, `:106` attribute name, `:295` bare `$name`).

| case | verdict | evidence |
|---|---|---|
| keeps the simplify attribute help visible after typing `=` | covered | `E/editorContextHelp.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| keeps simplify help when whitespace follows `=` | covered | `E/editorContextHelp.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| falls back to element help on an unknown attribute | covered | `E/editorContextHelp.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| shows help for the highlighted element completion and follows arrow-key navigation | covered | `E/editorContextHelp.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| renders snippet description and template preview when a snippet row is highlighted | covered | `E/editorContextHelp.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| shows refName help for a highlighted `$name` reference completion | covered | `E/editorContextHelp.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| reverts to cursor-driven help when the autocomplete popup closes | covered | `E/editorContextHelp.cy.js`, ported: the same case on the prototype's `DoenetEditor` |

## DoenetEditor.contextHelpLocale.cy.tsx (4)

| case | verdict | evidence |
|---|---|---|
| translates the placeholder and keeps its code fragment marked up | covered | `E/editorContextHelpLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| translates a reference sentence around the names it quotes | covered | `E/editorContextHelpLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| translates an attribute's detail labels | covered | `E/editorContextHelpLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| renders the same English as before when nothing asks for another language | covered | `E/editorContextHelpLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |

## DoenetEditor.diagnosticHoverLocale.cy.tsx (4)

| case | verdict | evidence |
|---|---|---|
| renders a schema violation and its heading in Spanish | covered | `E/editorDiagnosticHoverLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| follows an authored `<document lang>` when the host sets no locale | covered | `E/editorDiagnosticHoverLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| renders the same violation in English when no locale is set | covered | `E/editorDiagnosticHoverLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| follows a language chosen after the editor is already up | covered | `E/editorDiagnosticHoverLocale.cy.js`, ported: the same case on the prototype's `DoenetEditor` |

## DoenetEditor.diagnosticsPanelInset.cy.tsx (2)

| case | verdict | evidence |
|---|---|---|
| scrolling element spans its container edge to edge | covered | `E/editorDiagnosticsPanelInset.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| insets the panel text without insetting the scrolling element | covered | `E/editorDiagnosticsPanelInset.cy.js`, ported: the same case on the prototype's `DoenetEditor` |

## DoenetEditor.diagnosticsPanelRef.cy.tsx (5)

| case | verdict | evidence |
|---|---|---|
| opens a tab via openDiagnosticsTab | covered | `E/editorDiagnosticsPanelRef.cy.js`, ported: the same case on the prototype's `DoenetEditor`, the handle called from the test app's window |
| closes the panel via closeDiagnosticsPanel | covered | `E/editorDiagnosticsPanelRef.cy.js`, ported: the same case on the prototype's `DoenetEditor`, the handle called from the test app's window |
| re-opens after the user closes the panel | covered | `E/editorDiagnosticsPanelRef.cy.js`, ported: the same case on the prototype's `DoenetEditor`, the handle called from the test app's window |
| switches between tabs | covered | `E/editorDiagnosticsPanelRef.cy.js`, ported: the same case on the prototype's `DoenetEditor`, the handle called from the test app's window |
| first click mounts the editor with the requested tab open; subsequent clicks switch tabs via ref | covered | `E/editorDiagnosticsPanelRef.cy.js`, ported: the same case on the prototype's `DoenetEditor`, the handle called from the test app's window |

## DoenetEditor.initialOpenTab.cy.tsx (8)

All eight are `DoenetEditor` props with no prototype test. Analog only: `P/code-editor-results.test.tsx:419` tests the `<codeEditor>` *element's* `initialOpenTab` attribute (warnings, none→closed, first→help, responses→help fallback).

| case | verdict | evidence |
|---|---|---|
| opens the diagnostics panel on the requested tab when initialOpenTab is set | covered | `E/editorInitialOpenTab.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| opens on errors when initialOpenTab='errors' | covered | `E/editorInitialOpenTab.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| falls back to default and warns when initialOpenTab refers to a disabled tab | covered | `E/editorInitialOpenTab.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| falls back to default and warns when initialOpenTab='responses' but showResponses={false} | covered | `E/editorInitialOpenTab.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| opens on errors when showHelp={false} and initialOpenTab is omitted | covered | `E/editorInitialOpenTab.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| does not render the help tab when showHelp={false} | covered | `E/editorInitialOpenTab.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| falls back to default and warns when initialOpenTab='help' but showHelp={false} | covered | `E/editorInitialOpenTab.cy.js`, ported: the same case on the prototype's `DoenetEditor` |
| stays closed at mount when initialOpenTab={null} | covered | `E/editorInitialOpenTab.cy.js`, ported: the same case on the prototype's `DoenetEditor` |

## DoenetEditor.refreshKeyboardShortcut.cy.tsx (4)

| case | verdict | evidence |
|---|---|---|
| refreshes the viewer (like Update) when fired from the rendered document and prevents the browser save dialog | covered | `E/editorViewerRefreshAndUpdate.cy.js` (ported). |
| does not reset the viewer when the rendered document has been interacted with but no code changes are pending | covered | `E/editorViewerRefreshAndUpdate.cy.js` (ported), with preventDefault and the summary-callback count. |
| does not refresh or prevent default for a plain 'S' keydown without the modifier | covered | `E/editorViewerRefreshAndUpdate.cy.js` (ported). |
| does not refresh or prevent default for Ctrl/Cmd+Shift+S (Save As) | covered | `E/editorViewerRefreshAndUpdate.cy.js` (ported). |

## DoenetEditor.updateRenderedViewRef.cy.tsx (3)

| case | verdict | evidence |
|---|---|---|
| flushes pending edits and fires diagnosticsSummaryCallback with the new source | covered | `E/editorViewerRefreshAndUpdate.cy.js` (ported), through the test app's editor handle (`window.updateRenderedView`). |
| is a no-op when nothing has changed | covered | `E/editorViewerRefreshAndUpdate.cy.js` (ported). |
| warns and does not throw when showViewer is false | keep | The legacy editor's own warning about a viewer it doesn't draw: the same code whichever viewer it would draw. Named in the port's header. |

## DoenetEditor.viewerRenderStall.cy.tsx (5)

| case | verdict | evidence |
|---|---|---|
| baseline: viewer renders without any injected fault | covered | `E/standaloneBundle.cy.js:84` (editor with prototype viewer beside it), `E/editorViewer.cy.js:43`. |
| recovers from a hung handshake (watchdog + retry) | covered | `P/boot.test.ts:127` "tries a hung handshake again with a fresh worker, and loads". This is viewer-level (fake workers via the `__doenetTestCoreInitHook` seam), not through the editor. |
| recovers from a rejected handshake (retry) | JS-only | The prototype deliberately does **not** retry a rejected handshake: `dast/thunks.ts:192-194` calls `failLoad` at once, and `P/boot.test.ts:193` "fails at once, without retrying, a handshake that fails rather than hangs" asserts the opposite of this case. The user's #1712 decision (2026-12-24) keeps it so: the automatic retries cover a hung handshake, and a rejected one gets the reload message. |
| surfaces a visible error when every handshake attempt fails | covered | `P/boot.test.ts:99` (`loadError === CORE_START_FAILED_MESSAGE`, host told once) and `P/page-viewer.test.tsx:100` (loadError drawn in place of the document). |
| does not abort a slow-but-alive evaluation | covered | `P/boot.test.ts` "does not abort an evaluation that is slow but alive" (ported): a `generate` six times the handshake budget loads, nothing ended. |

## DoenetViewer.bootLadderSingleFlight.cy.tsx (1)

| case | verdict | evidence |
|---|---|---|
| re-rendering during a slow boot does not start a second ladder | JS-only | The bug was a render-phase launch site at DocViewer's `"readyToCreateCore"` stage. The prototype launches a load only from `PageViewer`'s effect keyed on `[source, flagsKey, attemptKey]` (`S/viewer/page-viewer.tsx:129-141`), and `render` is not in that key, so a re-render cannot start a second load. (An optional cheap invariant test is possible.) |

## DoenetViewer.bootSupersession.cy.tsx (3)

| case | verdict | evidence |
|---|---|---|
| keeps the document when a rebuild supersedes a stalled boot | covered | `P/boot.test.ts:160` "a load that overtakes a hung one ends its retries, and the hung one tells the host nothing" (no failure, no terminate, not in error state). |
| keeps the document when a rebuild supersedes an evaluating boot | covered (partial) | `P/host.test.ts:716` "drops what a load another has overtaken reports": the first load's `returnDast` finishes after the second, and the second document stays with one `initializedCallback`. Not covered: the superseded evaluation *rejecting*. |
| keeps the document when a rebuild supersedes a failing state load | covered | `P/boot.test.ts` (ported): the overtaken load's state-load rejection leaves the rebuilt document, no error state, nothing told the host. |

## DoenetViewer.captionSeparatorLocale.cy.tsx (4)

The mechanism exists: the core's `titlePrefix` is drawn in `<strong>` (`S/renderers/doenet/table.tsx:12-15, 38-43`; `figure.tsx`). There are no prototype or e2e table/figure caption tests. `cells-core/tests/view.rs:293` checks *section* `titlePrefix` in English only.

| case | verdict | evidence |
|---|---|---|
| punctuates the join from the catalog in Spanish | covered | `P/document-locale.widgets.test.tsx` (ported); passes since the core's fix for CORE-REQUESTS row 217 (#4027). |
| renders the same text as before when the document declares no language | covered | `P/document-locale.widgets.test.tsx` (ported). |
| puts the separator inside the bold name | covered | `P/document-locale.widgets.test.tsx` (ported). |
| leaves the name bare when nothing follows it | covered | `P/document-locale.widgets.test.tsx` (ported). |

## DoenetViewer.checkWorkLocale.cy.tsx (8)

| case | verdict | evidence |
|---|---|---|
| stays Spanish through a submit, for an English reader | covered | `P/document-locale.widgets.test.tsx` (ported); passes since the core's fix for CORE-REQUESTS row 216. |
| names the button the same way the author's prose does | covered | `P/document-locale.widgets.test.tsx` (ported); passes since the core's fix for CORE-REQUESTS row 216. |
| keeps an authored label and the prose naming it in step | covered | `P/document-locale.widgets.test.tsx` (ported). |
| renders the same English as before when nothing declares a language | covered | `E/docViewerI18n.cy.js:57` "renders chrome in English by default" ("Check Work" → submit → "Incorrect"). |
| keeps the button English when only the reader declares a language | covered | `P/ui-locale.test.tsx:104` (uiLocale es → "Correct", "2 attempts remaining"). The disclosure label following the reader is `E/docViewerI18n.cy.js:77`. |
| follows the host's documentLocale when the document declares none | covered | `E/docViewerI18n.cy.js:132` "translates the check-work widget for the document's language" (`documentLocale` es, submit → "Incorrecto"). |
| leaves the error box in the reader's language | covered | `P/document-locale.widgets.test.tsx` (ported), and `P/error-locale.test.tsx`. |
| announces the verdict once, in one language | covered | `P/document-locale.widgets.test.tsx` (ported). The prototype's inputs gave the verdict in the reader's language; they now give it in the document's, as `DoenetViewer`'s (`tContent`). |

## DoenetViewer.coreStartFailed.cy.tsx (5)

| case | verdict | evidence |
|---|---|---|
| fires once when the core cannot be started, and not on the way there | covered | `P/boot.test.ts:99` (called once with `{activityId, docId}`); "not on the way" is `P/boot.test.ts:127` (retry succeeds, never called). Also `P/host.test.ts:565`. |
| fires when host-persisted state arrives malformed over SPLICE | JS-only | The old viewer parses the JS core's `coreInfo` JSON before booting. In the prototype, state whose `cid` matches goes to the worker, and one it can't restore starts the document fresh, with no failure, but with a notice and the saves held. This is asserted in `P/splice-get-state.test.tsx` ("of saved work the core can't restore"). |
| stays silent for a healthy boot | covered | `P/host.test.ts:565` (third load succeeds: the count stays at 2 and `initializedCallback` is called once). |
| reports again when a later attempt fails, so a rebuild is not silent | covered | `P/host.test.ts:565` (a second failing load is a second report). |
| boots normally when a rebuild follows a failed attempt | covered | `P/host.test.ts:531` "tells the host the error is over when the document reloads" and `:565` load 3. |

## DoenetViewer.coreStartRetry.cy.tsx (9)

The prototype has **no** reader-facing retry (#1712). `grep -i retry` in `S/` finds only boot internals. The failed pane is `page-viewer.tsx:149-168`, and the copy says to reload (`boot.ts:28-29`). The user decided against a reader retry (2026-12-24), so the cases about the offer are JS-only.

| case | verdict | evidence |
|---|---|---|
| puts the document on screen when the reader retries, without reloading anything | JS-only | JS-only: no reader "Try again" (#1712, the user's decision, 2026-12-24); the reload message stays, and the viewer's automatic retries (three handshakes with a watchdog and backoff, `S/boot.ts`) cover transient failures. Was: No retry offer exists. |
| falls back to the reload advice when the retry fails too, rather than looping | JS-only | JS-only: no reader "Try again" (#1712, the user's decision, 2026-12-24); the reload message stays, and the viewer's automatic retries (three handshakes with a watchdog and backoff, `S/boot.ts`) cover transient failures. Was: No retry offer exists. |
| keeps the offer when a host state error lands on the pane too | JS-only | JS-only: no reader "Try again" (#1712, the user's decision, 2026-12-24); the reload message stays, and the viewer's automatic retries (three handshakes with a watchdog and backoff, `S/boot.ts`) cover transient failures. Was: No offer, and the state notice is not drawn on the failure pane either (it lives in `S/renderers/doenet/document.tsx:69`). |
| offers a fresh retry once the document itself changes | JS-only | JS-only: no reader "Try again" (#1712, the user's decision, 2026-12-24); the reload message stays, and the viewer's automatic retries (three handshakes with a watchdog and backoff, `S/boot.ts`) cover transient failures. Was: No retry offer exists. |
| stays spent when the host answers the retry's own state request | JS-only | JS-only: no reader "Try again" (#1712, the user's decision, 2026-12-24); the reload message stays, and the viewer's automatic retries (three handshakes with a watchdog and backoff, `S/boot.ts`) cover transient failures. Was: No retry offer exists. |
| withdraws the offer while the host is not rendering the document | JS-only | JS-only: no reader "Try again" (#1712, the user's decision, 2026-12-24); the reload message stays, and the viewer's automatic retries (three handshakes with a watchdog and backoff, `S/boot.ts`) cover transient failures. Was: No retry offer exists. |
| shows the retry working instead of blanking the pane | JS-only | JS-only: no reader "Try again" (#1712, the user's decision, 2026-12-24); the reload message stays, and the viewer's automatic retries (three handshakes with a watchdog and backoff, `S/boot.ts`) cover transient failures. Was: No retry offer exists. |
| stays out of the way of a document that boots | covered | The "no button" half holds trivially. `coreStartFailedCallback` = 0 on a good boot is `P/host.test.ts:565`. |
| recovers from a host state error that preceded the give-up screen | JS-only | JS-only: no reader "Try again" (#1712, the user's decision, 2026-12-24); the reload message stays, and the viewer's automatic retries (three handshakes with a watchdog and backoff, `S/boot.ts`) cover transient failures. Was: No retry offer exists. |

## DoenetViewer.errorLocale.cy.tsx (5)

The prototype's box translates its heading and "Found on line", and, since the cells bridge gives it its diagnostic's code and args, its message too (`S/renderers/error.tsx`).

| case | verdict | evidence |
|---|---|---|
| renders a coded error in Spanish, location line and all | covered | `P/error-locale.test.tsx` (ported). The cells bridge gives the box its diagnostic's `code` and `args`, and the box says it in the chrome's language (`S/renderers/error.tsx`, `useFormatDiagnostic`). |
| renders the same error in English when no locale is set | covered | `P/error-renderer.test.tsx:29` ("Error: bad … Found on line 2."). The message text differs by core. |
| says so when the error spans more than one line | covered | `P/error-locale.test.tsx` (ported). |
| renders the box a `<select>` replaces itself with in Spanish too | covered | `P/error-locale.test.tsx` (ported). |
| falls back to the English on the record when the catalog has no answer | covered | `P/error-locale.test.tsx` (ported). The core's own `cells-` codes (80) have no catalog key, so their boxes are always the English on the record. |

## DoenetViewer.failedRestoreHold.cy.tsx (8)

| case | verdict | evidence |
|---|---|---|
| reports nothing after a host error until the reader replaces the saved work | covered | `P/splice-get-state.test.tsx:257`; `E/docViewerFailedRestoreHold.cy.js:118`. |
| lets a later usable answer end the hold | covered | `P/splice-get-state.test.tsx:308`; `E/docViewerFailedRestoreHold.cy.js:227`. |
| holds saves for state in an older format handed in as `initialState` | covered | `P/splice-get-state.test.tsx:392`; `E/docViewerFailedRestoreHold.cy.js:169`. |
| holds saves for state in an older format answered to `SPLICE.getState` | covered | `E/docViewerFailedRestoreHold.cy.js:198`. |
| does not hold on an LTI platform code, even one carrying a message | covered | `P/splice-get-state.test.tsx:335` (`{code:"unauthorized", message}`). |
| ends the hold on a rebuild that is not answered with an error | covered | `P/splice-get-state.test.tsx:363`. |
| holds every viewer with a request open on an unaddressed error | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported): two viewers, one unaddressed error, both held until the reader replaces the saved work. |
| offers no hold when the viewer saves no state | covered | `P/splice-get-state.test.tsx:353`. |

## DoenetViewer.fetchedCatalog.cy.tsx (3)

The prototype exports the same seam (`S/index.ts:56-57`, `setLocaleLoaders`/`fetchLocaleLoaders`) and loads through `loadLocaleResourcesFor` (`S/i18n.tsx:107-139`). No test installs custom loaders.

| case | verdict | evidence |
|---|---|---|
| requests the catalog for a language the document declares | covered | `P/document-locale.widgets.test.tsx` (ported): the host's loaders (`fetchLocaleLoaders`) are asked for `qq/content.ftl`, and the core's words follow it. |
| requests it for a language named by a prop | covered | `P/document-locale.widgets.test.tsx` (ported). |
| asks for nothing when the document renders in English | covered | `P/document-locale.widgets.test.tsx` (ported). |

## DoenetViewer.firstBootCensus.cy.tsx (1)

| case | verdict | evidence |
|---|---|---|
| attributes a first attempt to a busy page it has never cached a count for | JS-only | The prototype has no cross-realm Web Locks census and no "Several documents were starting at once" wording. Its contention scaling is an in-realm counter (`S/state/boot.ts:58-78`, `handshakesInFlight`). |

## DoenetViewer.flushState.cy.tsx (2)

| case | verdict | evidence |
|---|---|---|
| flushes throttle-stuck work through reportScoreAndState and restores it | covered | `P/host.test.ts:62` (`SPLICE.flushState` answered after the worker's `flushState`, `hadState: true`) plus `W/freshWorker.test.ts:68` (`flushState` reports the state, which restores as `initialState`). |
| acknowledges with hadState: false (still success) before any core exists | covered | `P/host.test.ts:62`, second half (no worker → `hadState: false`). |

## DoenetViewer.getStateError.cy.tsx (12 `it` sites; the code loop runs 4 times)

| case | verdict | evidence |
|---|---|---|
| surfaces an error that quotes the request's `message_id` | covered | `P/splice-get-state.test.tsx:257` (quoted error → notice text). |
| surfaces an error that carries no `message_id` | covered | `P/splice-get-state.test.tsx:324`. |
| surfaces an error whose `message_id` is an explicit null | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| ignores an error that quotes a different request | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| ignores state that carries no `message_id` | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| treats a reply carrying both state and an error as state | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| ignores an error owed to a document that has been rebuilt | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| surfaces an error carrying a message but no `code` | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| ignores a "${code}" answer from a page that does not speak SPLICE (×4 codes) | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| ignores a platform code even when it carries a message | covered | `P/splice-get-state.test.tsx:335`. |
| ignores an error the viewer cannot put on screen | covered | `P/splice-get-state.test.tsx:335` (`{code:500}`, no text). |
| leaves the request open, so a second answerer is still heard | covered | `P/splice-get-state.test.tsx:308`, and two successive error notices in "the answers a getState request heeds". |

## DoenetViewer.getStateFirstAnswerWins.cy.tsx (3)

| case | verdict | evidence |
|---|---|---|
| keeps the first answer's state when a later answer carries older work | covered | `P/splice-get-state.test.tsx:122`, end ("One request, one answer": a later state is ignored). |
| ignores a later answerer's error once state has been adopted | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| clears an earlier answerer's error once a later answer restores the document | covered | `P/splice-get-state.test.tsx:308`. |

## DoenetViewer.lateStateError.cy.tsx (7)

| case | verdict | evidence |
|---|---|---|
| leaves a working document — and the reader's work in it — alone | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| reports the loss as a notice rather than as an alert | covered | `P/splice-get-state.test.tsx:257`, and no `role=alert` in "the answers a getState request heeds". |
| tells the host nothing went wrong with the document | covered | `P/splice-get-state.test.tsx` "the answers a getState request heeds" (ported). |
| shows both failures when the host answers before the ladder gives up | covered (partial) | `P/splice-get-state.test.tsx` "shows both failures when the host answers before the boot gives up" (ported): the host's words (`StateLoadNotice`) beneath the failure pane's message, in its `role="alert"` (`S/viewer/page-viewer.tsx`). Fails with the notice taken out of the pane. The case's "Try again" is JS-only (#1712, the user's decision, 2026-12-24). |
| never puts the notice on the page in the same commit as its region | covered | `P/splice-get-state.test.tsx` (ported): a host answering as the request is posted; no `role="status"` node is inserted already holding text, read at insertion (`appendChild`/`insertBefore`). Fails with the region's own commit removed (`S/viewer/state-load-notice.tsx:62-63`). |
| survives an error whose message is not text | covered (partial) | `P/splice-get-state.test.tsx:335` exercises the same branch (non-string `message` → ignored, `splice-get-state.ts:154-155, 172-176`) with `{code:500}`. No object or number message is sent. |
| retires the notice when the document is rebuilt | covered | `P/splice-get-state.test.tsx:363`. |

## DoenetViewer.legendMathJaxLayout.cy.tsx (2)

| case | verdict | evidence |
|---|---|---|
| draws a legend with latex while MathJax is still loading | covered | `E/prototype/legendMathJaxLayout.cy.js` (ported): a staged MathJax config, no engine, before the page loads; no renderer error, and the legend laid out once the engine arrives. Fails if `graph-legend.tsx` reads `MathJax.startup.promise` unguarded. |
| ignores a layout pass whose graph limits are no longer current | covered | `E/prototype/legendMathJaxLayout.cy.js` (ported). The `live` guard is belt and braces: a stale pass lays out through `place.current`, which by then holds the current graph's layout, so the case also passes without it. |

## DoenetViewer.loadedLocale.cy.tsx (4)

| case | verdict | evidence |
|---|---|---|
| reaches the core once its catalog has loaded | covered | `P/host-load.test.tsx:146` "go to the core beside the host's, and reload it when they arrive". End to end: `E/docViewerI18n.cy.js:112`. |
| renders in English when nothing can load it | covered | `P/document-locale.widgets.test.tsx` (ported). |
| loads the catalog a nested document declares | decision | A decided divergence, not a gap: a nested `<document>` whose `lang` differs from its parent's is refused with a compile-stage diagnostic, because the bridge sends one word table and the core's words would show in the wrong language (#4057, "Decided", orchestrator 2026-12-23 01:18; per-subtree words deferred past 0.8 unless the maintainer wants them). The port is the known failure `E/docViewerI18n.cy.js:388` "labels a nested document with its own language", whose marker still cites #2930 (CORE-REQUESTS row 54). |
| keeps the reader's work when their language loads | covered | `E/docViewerI18n.cy.js:192` "retranslates in place when uiLocale changes" (typed answer survives), plus `P/host-load.test.tsx:137` (only content catalogs reach the core's reload key). |

## DoenetViewer.noRenderCoreWorker.cy.tsx (3)

| case | verdict | evidence |
|---|---|---|
| primes one core worker, however often it re-renders | JS-only | There is no "priming": with `render={false}` the prototype runs the whole load (`page-viewer.tsx:129-148`; `E/docViewerAttributes.cy.js:26` gets the document structure while not rendering). One worker per store is reused (`S/state/redux-slices/core/thunks.ts:134-137`). |
| renders with the worker it primed once `render` turns true | JS-only | `render` is not in the load's effect key (`page-viewer.tsx:141`), so flipping it cannot reload or replace the worker. (An optional cheap invariant test is possible.) |
| renders a source edited while it was not rendering | covered | `P/instances.test.tsx` "a document not rendering" (ported). |

## DoenetViewer.overlappingInitialization.cy.tsx (3)

| case | verdict | evidence |
|---|---|---|
| boots on the worker it has when a host answers getState before the first boot is through | covered | `P/splice-get-state.test.tsx` (ported): an answer during the first boot's initialize restarts on the same worker, and only the restored load is drawn. |
| boots on the worker it has when the document is rebuilt before the first boot is through | covered | `P/host.test.ts:716` (two overlapping loads on one worker; the second's document wins). |
| renders with the worker it primed when `render` turns true before the priming is through | JS-only | Same reason as noRenderCoreWorker: no priming stage, and `render` does not gate the load (`page-viewer.tsx:141,146`). |

## DoenetViewer.pageHideFlush.cy.tsx (4)

| case | verdict | evidence |
|---|---|---|
| reports throttle-stuck work on pagehide, and it restores | covered | `P/host.test.ts:199`; end to end with restore: `E/docViewerSaveLoadState.cy.js:152`. |
| reports throttle-stuck work when the tab is backgrounded | covered | `P/host.test.ts:199` (second half, `visibilitychange` hidden). |
| reports throttle-stuck work when the viewer unmounts | covered | `P/instances.test.tsx:162` "hands its host the state not yet reported when it unmounts"; also `P/host.test.ts:264`. |
| does not re-report the same work on a second hide | covered | `P/host.test.ts:199` ("an ordinary unload's second event finds nothing left"); `P/host.test.ts:246` (flush twice → one call). |

## DoenetViewer.paginatorLocale.cy.tsx (3)

| case | verdict | evidence |
|---|---|---|
| renders the status and both buttons in Spanish | covered | `P/document-locale.widgets.test.tsx` (ported). |
| renders it in English when the document declares no language | covered | `P/cells-prerender.test.tsx:217` "paginator controls are the current viewer's buttons…" ("Previous", "Page 1 of 2", "Next"). |
| keeps an authored label inside the translated sentence | covered | `P/document-locale.widgets.test.tsx` (ported). |

## DoenetViewer.sharedCoreWorker.cy.tsx (4)

| case | verdict | evidence |
|---|---|---|
| renders two viewers whose cores share a host worker | covered | `P/instances.test.tsx:321` "with useSharedCoreWorker, documents share a worker, up to its cap". |
| a surviving core keeps responding after a sibling on the same host is torn down | covered | `W/hosted.test.ts:70` (destroying one leaves the others answering), plus `P/instances.test.tsx:321` (unmount ends the core, not the worker). |
| recovers from a hung handshake: quarantine + retry on a fresh host | covered | `P/instances.test.tsx` "a hung handshake on a shared worker ends it as wedged, and the retry starts on a fresh one" (the gap, fixed in 3df1d9299: `killWedgedWorker` now ends the worker with `suspectWedge`). |
| a contended timeout leaves the shared host unquarantined and its healthy sibling running | covered (partial) | `P/boot.test.ts` "on a page running more handshakes than cores, ends a hung one as busy, not wedged (#1711)": a timeout while the page runs more handshakes than cores ends the worker with `suspectWedge` false, so its shared host goes on taking cores. Not checked: the JS failure's busy-page wording ("Several documents were starting at once"), which the prototype has no counterpart for (it says `CORE_START_FAILED_MESSAGE` either way). The JS case counts handshakes across tabs (its census); the prototype counts its own page's. |

## DoenetViewer.stateFormatVersion.cy.tsx (5)

| case | verdict | evidence |
|---|---|---|
| restores state written in the format this viewer reads | covered | `E/docViewerSaveLoadState.cy.js:90`; `W/freshWorker.test.ts:68`; `P/splice-get-state.test.tsx:430` ("restored" → no notice). |
| discards state written in an older format, and says so | covered | `E/docViewerFailedRestoreHold.cy.js:198` (older format via `SPLICE.getState` → notice and hold). |
| discards an older format handed in as `initialState` | covered | `P/splice-get-state.test.tsx:392`; `E/docViewerFailedRestoreHold.cy.js:169`. |
| restores the same `initialState` when it is in the format this viewer reads | covered | `E/docViewerSaveLoadState.cy.js:106` "successfully reload state passed as initialState". |
| lets a second answerer restore after the first answered in an older format | JS-only | The exit starts from a clean slate (`packages/cells-core/docs/exit-criteria.md`, decided 2026-12-16): the cells core loads no state saved in an older format, so there is no older-format answer to pass over. Also a documented divergence: the prototype adopts the first `cid`-matching state and leaves the refusal to the worker, so "the prototype has used up its request on that state by then" (`S/splice-get-state.ts:23-28`). |

## MathQuill.bracketLatex.cy.tsx (2)

| case | verdict | evidence |
|---|---|---|
| renders the delimiter pairs it can match and stays blank otherwise | keep | Mounts `@doenet/ui-components`' `EditableMathField` with no viewer. The prototype's math input uses the same component (`S/renderers/doenet/math-input.tsx:4-7`). Partial prototype coverage: 2 of the 14 inputs in `E/mathInputUiTag.cy.js:672`. |
| leaves an unmatched opening delimiter one-sided | covered | `E/mathInputUiTag.cy.js:672` (both `mq-bracket-l/r` exist, not `mq-ghost`, for `\langle 2, 3 \rangle`, which is what this case asserts). |

## MathQuill.font.cy.tsx (1)

| case | verdict | evidence |
|---|---|---|
| loads Symbola from the stylesheet's urls, and the field uses it | keep | Viewer-independent (`@doenet/ui-components/mathquill.css`). There is no prototype or e2e Symbola test. |

---

## Summary

| spec | cases | covered | port | JS-only | decision | keep |
|---|---|---|---|---|---|---|
| ChunkLoadErrorBoundary | 3 | 0 | 0 | 0 | 0 | 3 |
| DoenetEditor.chromeLocale | 6 | 6 | 0 | 0 | 0 | 0 |
| DoenetEditor.contextHelp | 7 | 7 | 0 | 0 | 0 | 0 |
| DoenetEditor.contextHelpLocale | 4 | 4 | 0 | 0 | 0 | 0 |
| DoenetEditor.diagnosticHoverLocale | 4 | 4 | 0 | 0 | 0 | 0 |
| DoenetEditor.diagnosticsPanelInset | 2 | 2 | 0 | 0 | 0 | 0 |
| DoenetEditor.diagnosticsPanelRef | 5 | 5 | 0 | 0 | 0 | 0 |
| DoenetEditor.initialOpenTab | 8 | 8 | 0 | 0 | 0 | 0 |
| DoenetEditor.refreshKeyboardShortcut | 4 | 4 | 0 | 0 | 0 | 0 |
| DoenetEditor.updateRenderedViewRef | 3 | 2 | 0 | 0 | 0 | 1 |
| DoenetEditor.viewerRenderStall | 5 | 4 | 0 | 1 | 0 | 0 |
| DoenetViewer.bootLadderSingleFlight | 1 | 0 | 0 | 1 | 0 | 0 |
| DoenetViewer.bootSupersession | 3 | 3 | 0 | 0 | 0 | 0 |
| DoenetViewer.captionSeparatorLocale | 4 | 4 | 0 | 0 | 0 | 0 |
| DoenetViewer.checkWorkLocale | 8 | 8 | 0 | 0 | 0 | 0 |
| DoenetViewer.coreStartFailed | 5 | 4 | 0 | 1 | 0 | 0 |
| DoenetViewer.coreStartRetry | 9 | 1 | 0 | 8 | 0 | 0 |
| DoenetViewer.errorLocale | 5 | 5 | 0 | 0 | 0 | 0 |
| DoenetViewer.failedRestoreHold | 8 | 8 | 0 | 0 | 0 | 0 |
| DoenetViewer.fetchedCatalog | 3 | 3 | 0 | 0 | 0 | 0 |
| DoenetViewer.firstBootCensus | 1 | 0 | 0 | 1 | 0 | 0 |
| DoenetViewer.flushState | 2 | 2 | 0 | 0 | 0 | 0 |
| DoenetViewer.getStateError | 12 | 12 | 0 | 0 | 0 | 0 |
| DoenetViewer.getStateFirstAnswerWins | 3 | 3 | 0 | 0 | 0 | 0 |
| DoenetViewer.lateStateError | 7 | 7 | 0 | 0 | 0 | 0 |
| DoenetViewer.legendMathJaxLayout | 2 | 2 | 0 | 0 | 0 | 0 |
| DoenetViewer.loadedLocale | 4 | 3 | 0 | 0 | 1 | 0 |
| DoenetViewer.noRenderCoreWorker | 3 | 1 | 0 | 2 | 0 | 0 |
| DoenetViewer.overlappingInitialization | 3 | 2 | 0 | 1 | 0 | 0 |
| DoenetViewer.pageHideFlush | 4 | 4 | 0 | 0 | 0 | 0 |
| DoenetViewer.paginatorLocale | 3 | 3 | 0 | 0 | 0 | 0 |
| DoenetViewer.sharedCoreWorker | 4 | 4 | 0 | 0 | 0 | 0 |
| DoenetViewer.stateFormatVersion | 5 | 4 | 0 | 1 | 0 | 0 |
| MathQuill.bracketLatex | 2 | 1 | 0 | 0 | 0 | 1 |
| MathQuill.font | 1 | 0 | 0 | 0 | 0 | 1 |
| **total** | **153** | **130** | **0** | **16** | **1** | **6** |

No case is left to port. The one `decision` is loadedLocale "loads the catalog a nested document declares", a decided divergence (#4057): its port is a known failure. It was counted as a blocked port, under #2930, until 2026-12-28.

The `covered` column includes the "(partial)" cases; the tables above name what each one lacks.

## Ports ranked by how much behaviour they protect

1. **sharedCoreWorker "recovers from a hung handshake: quarantine + retry on a fresh host"**: a real gap. A hung handshake never quarantines a shared or external host (`S/state/boot.ts:142-146` calls `terminate()` without `suspectWedge`), so a retry can land on the same wedged worker. Fix, then port. The companion case "contended timeout leaves the host unquarantined" comes with it.
2. **getStateError cluster** (7 ports: explicit-null id, other-request error ignored, unaddressed state ignored, state+error → state, late error after rebuild, message-without-code, the three untested platform codes), plus **getStateFirstAnswerWins "ignores a later answerer's error once state adopted"** and **failedRestoreHold "holds every viewer"**. All guard which SPLICE answers can show a notice or put a hold on a reader's saved work (`S/splice-get-state.ts:122-177`). Getting this wrong loses or blocks student work. These are cheap to add to `P/splice-get-state.test.tsx`.
3. **lateStateError "leaves a working document and the reader's work alone"** and **"tells the host nothing went wrong"**: they protect a mid-activity document from a late host error, and keep the host from taking a working activity down.
4. **DoenetEditor.updateRenderedViewRef (3)** and **refreshKeyboardShortcut (3)**: these are viewer-dependent editor contracts (`diagnosticsSummaryCallback` after the prototype viewer reloads, Ctrl+S from the viewer pane, preventDefault).
5. **bootSupersession "supersedes a failing state load"**, **overlappingInitialization "getState answered before first boot is through"**, **viewerRenderStall "does not abort a slow-but-alive evaluation"** and **noRenderCoreWorker "source edited while not rendering"**: boot-race behaviour in the prototype's own loader (`dast/thunks.ts:136-223`).
6. **checkWorkLocale (5)**, **errorLocale (4)**, **paginatorLocale (2)**, **captionSeparatorLocale (4)**, **fetchedCatalog (3)**, **loadedLocale "English when nothing can load"**: user-visible locale of document widgets. The document-vs-reader split for check work and the error box is the riskiest part. The caption separator and paginator are simple string checks.
7. **DoenetEditor chrome locale** (chromeLocale 6, contextHelpLocale 4, diagnosticHoverLocale 4): the same legacy editor code. The cases that depend on the prototype viewer's resolved locale (`<document lang>` with no host locale) are worth porting first.
8. **DoenetEditor initialOpenTab (8)**, **diagnosticsPanelRef (3)**, **contextHelp (7)**, **diagnosticsPanelInset (2)**: pure legacy editor chrome, unchanged by the viewer swap. Re-pointing the mount at the prototype's `DoenetEditor` is enough, and they are lowest priority.
9. **legendMathJaxLayout (2)**: a narrow race guard (`graph-legend.tsx:146-155`).

## Decisions needed (not ports yet)

None.

Decided since (the orchestrator, 2026-12-24):
- stateFormatVersion's last case is JS-shell only: the exit starts from a
  clean slate, so state in an older format isn't loaded
  (`S/splice-get-state.ts:23-28`).
- The shared-host quarantine gap is the prototype's to fix (a hung
  handshake ends the worker with `suspectWedge`), then sharedCoreWorker's
  case is ported: done, both of its cases above.
- No reader "Try again" (#1712, the user's decision): the 8 coreStartRetry
  cases about the offer and viewerRenderStall's rejected-handshake retry are
  JS-only. The reload message stays, and the automatic retries
  (`S/boot.ts`) cover transient failures. lateStateError's "shows both
  failures" is ported without its retry: the failure pane now shows the
  host's words beneath its message.
