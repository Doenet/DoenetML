# Porting the Cypress specs to the prototype viewer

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
- The renderers in `doenetml/src/Viewer/renderers` put that id (`componentInstructions.id`,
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
     `doenetml-prototype/test/text-input.test.tsx`.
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
     the cells core refuses `addControls` yet, #2985). `subsetofrealsinput.cy.js` is left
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
   - **Tried, not yet worth porting** (most cases fail on renderer parity, so they would be
     almost all known failures):
     - `tagSpecific/list.cy.js`: list numbers don't line up with the first row, and choice
       inputs draw no label element;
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
       `cells-ignored-attribute`, one at each ignored attribute; docs/tags/lineSegment.md,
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
