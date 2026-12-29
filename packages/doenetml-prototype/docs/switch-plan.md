# Switching `@doenet/doenetml` to the prototype viewer

> The order of work for 0.8.0-alpha.1, with the JavaScript core left
> out of every published package, is in
> [`docs/cells-cutover-plan.md`](../../../docs/cells-cutover-plan.md). Where the
> two pages differ, that one is the newer plan.

The decision: the prototype viewer (this package, on the cells core)
replaces the current viewer under the same name, `@doenet/doenetml`
([ADR 0147](../../cells-core/docs/adr/0147-the-prototype-viewer-is-the-product-viewer.md),
accepted 2026-12-29). The switch is as soon as possible: when the items
of §6's last table are done, not on a calendar date. 0.8 drops
`DoenetViewer` on the JavaScript core with no opt-in: the classic viewer
serves the 0.7 line only, and no 0.8 package offers it. It has not
happened yet. This page lists what is ready, the exact edits that
flip each consumer, what the package would export, and what to check
after. Until the switch nothing user-facing changes: every opt-in below
defaults to the current viewer, and no published package's exports, API
or defaults differ.

Contents:

1. [Opt-ins today](#1-opt-ins-today): how to run each consumer on the
   prototype now, and the check that shows it works.
2. [API parity](#2-api-parity): every prop, callback, export and entry
   point of `@doenet/doenetml` against the prototype's.
3. [The package at the switch](#3-the-package-at-the-switch): names,
   exports, the CSS that still lives in `packages/doenetml`, and the
   circular import to break.
4. [The flip, consumer by consumer](#4-the-flip-consumer-by-consumer): the
   edits, in order.
5. [Checks after the flip](#5-checks-after-the-flip).
6. [Dry run](#6-dry-run): every default flipped in a container, what broke.

## 1. Opt-ins today

Every consumer has an opt-in, and each defaults to the current viewer.

| Consumer                             | Opt-in                                                                                                                                                                                                                                                                                                           | Default                                                                 | End-to-end check                                                                                                                                                   |
| ------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `docs-nextra`                        | `NEXT_PUBLIC_DOENET_VIEWER=prototype` (`npm run dev:prototype`, `npm run build:prototype`): the iframe wrapper loads `public/bundle-prototype/`, the prototype's standalone bundle                                                                                                                               | `@doenet/standalone` (`/bundle/` in dev, the CDN's `dev` in production) | `test-cypress` `e2e/prototype/standaloneBundle.cy.js` draws `sum.mdx`'s examples with that bundle; the dry run builds the site with it (§6)                        |
| `@doenet/standalone` (PreTeXt pages) | Load the prototype's standalone bundle, `@doenet/doenetml-prototype`'s `dist-standalone/` (`npm run build:standalone -w @doenet/doenetml-prototype`), in its place: same globals (`renderDoenetViewerToContainer`, `renderDoenetEditorToContainer`, `getDoenetStylePalette(s)`), same `data-doenet-*` attributes | `@doenet/standalone`                                                    | `e2e/prototype/standaloneBundle.cy.js` (`public/prototype-standalone-page.html`); `test/standalone.test.ts` (attributes, worker URL, scoped CSS)                   |
| `@doenet/doenetml-iframe`            | `standaloneUrl` and `cssUrl` naming the prototype's standalone bundle                                                                                                                                                                                                                                            | `@doenet/standalone@<version>` from jsDelivr                            | `doenetml-iframe` `test/cypress/component/DoenetViewer.prototypeBundle.cy.tsx` (viewers and an editor on the cells core)                                           |
| `vscode-extension` preview           | Build with `VITE_DOENET_VIEWER=prototype` (after `npm run build -w @doenet/doenetml-prototype`): `src/preview-window/viewer.ts` resolves to `viewer-prototype.ts`, the prototype's single-file build                                                                                                             | `@doenet/doenetml/doenetml-inline-worker.js`                            | `test-cypress` `e2e/prototype/inlineWorker.cy.js` runs a document on the single-file build with no worker file served; the dry run builds the preview with it (§6) |
| `test-viewer`                        | `?viewer=prototype`, or a build with `VITE_DOENET_VIEWER=prototype`; the "Use DoenetML Prototype" checkbox switches                                                                                                                                                                                              | old viewer                                                              | manual (a development page)                                                                                                                                        |
| `test-cypress` (`CypressTest`)       | A message's `usePrototype: true` (what the `e2e/prototype/` specs send); `?viewer=prototype` or a build with `VITE_DOENET_VIEWER=prototype` makes it the default for every spec (`src/viewer-choice.ts`)                                                                                                         | old viewer                                                              | the `e2e/prototype/` specs; the dry run builds with the default flipped and runs the smoke specs (§6)                                                              |

The single-file build (`doenetml-inline-worker.js`) now carries the cells
core's worker and its WASM inlined, as it carried the JavaScript core's:
`src/index-inline-worker.ts` boots `cells-worker.js` from a blob URL and
hands it the WASM as a `data:` URL in `self.__doenetCellsWasmUrl`, the
cells file's rung of the WASM ladder in `@doenet/doenetml-worker`'s
`src/wasmLoading.ts`. It used to set the cells worker to `null`, so no
document could load from it.

## 2. API parity

### `DoenetViewer`'s props

The [README's table](../README.md#the-host-api-doenetviewers-props) says,
prop by prop, what the prototype does with each of `DoenetViewer`'s props
and names the issue for each gap. `DoenetML`'s prop type
(`DoenetMLProps`) takes every one of them by name, so a TypeScript host
that passes `DoenetViewer`'s props compiles against the prototype
(`test/exports.test.ts`). The ones that needed work, and those it takes and does not act on:

| Prop                                                                                    | Status                      | Why, and what it needs                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| --------------------------------------------------------------------------------------- | --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `forceDisable`, `forceShowCorrectness`, `forceShowSolution`, `forceUnsuppressCheckWork` | Done                        | Handed to the cells worker among the flags (`forceFlagsOf` in `src/DoenetML.tsx`), which draws by them in the bridge's display layer (`ForceFlags`, stream A), never the core, as `DocViewer` rewrites only its renderers' state (`forceRendererState`): inputs disabled, correctness shown, solutions shown. `forceUnsuppressCheckWork` is a no-op, since the cells core always shows check work (it takes no `suppressCheckWork`). `test/force-flags.test.tsx`. |
| `initializeCounters`                                                                    | Taken, not acted on (#2918) | The JavaScript core's starting counter values (numbering across a multi-document activity). The cells core has no counters to start; needed only if a host numbers across documents.                                                                                                                                                                                                                                                                              |
| `render`                                                                                | Done                        | `render={false}` runs the core, reporting to the host as ever, and draws nothing (`PageViewer`); `CypressTest` passes its "render" control to the prototype too. `test/page-viewer.test.tsx`, Cypress `prototype/docViewerAttributes.cy.js`.                                                                                                                                                                                                                      |
| `styleOverrides`                                                                        | Done (#2929)                | Handed to the cells worker at each load (`CoreInitializeOptions.styleOverrides`) and, when it changes, by `setStyleOverrides`, which the core resolves (CORE-REQUESTS row 115).                                                                                                                                                                                                                                                                                   |
| `setErrorsAndWarningsCallback`                                                          | Done                        | Deprecated in `DoenetViewer` for `setDiagnosticsCallback`; called beside it with its errors and warnings, as `DoenetViewer` does (`withErrorsAndWarnings` in `src/host.ts`, `test/host.test.ts`).                                                                                                                                                                                                                                                                 |

Behavior that differs although the prop is taken (from the README's
table): `generatedVariantCallback` is not called for documents whose
variants come from a `<problem>`, `<section>`, repeat, … (the cells core
reports only top-level selects); `initialState` from another core or
release is refused, with `DoenetViewer`'s notice (#1944).
`SPLICE.submitAllAnswers` is answered as `DoenetViewer` answers it: every
answer submitted, then `SPLICE.submitAllAnswers.response` (`src/host.ts`,
`test/host.test.ts`, Cypress `prototype/docViewerSubmitAllAnswers.cy.js`).

#### Gaps found porting `DocViewer`'s specs (stream C2)

Each is a `knownFailure` in the ported specs, naming its issue. All of
them are to close before the switch. Status, 2026-12-22: all five are
done in the prototype or the worker. That covers `lang` and `dir` on
`div.doenet-viewer` and on its frame; chrome that re-declares the
reader's language where its direction differs, as `DoenetViewer`'s
`useChromeLangDir`; localized `returnDiagnostics1`; and a random variant
when none is requested (`src/use-variant-index.ts`), safe since a
restored state keeps its own. It also covers `SPLICE.getState`
(`src/splice-get-state.ts`), restored only for the source its `cid`
names, and the worker's report at a fresh load (stream A). What remains:
the core passes a diagnostic's attribute list pre-joined in English
(`slope and length`), so that message isn't fully localized (stream L);
and `DocViewer`'s notice for a host that can't give the saved state,
with its hold on state reports until the reader gives that work up
(#2759).

| Gap                                                                                                                                                                                                                                                                                                                                            | Cases | Issue |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- | ----- |
| The viewer's wrapper has no `lang` and `dir`. `DoenetViewer` writes the content's language there, canonicalised (`ES-mx` → `es-MX`; a blank `lang` → `documentLocale`; none → `en`), and its direction. Repro: `<document lang="es-MX"><p name="p">hola</p></document>` → `.doenet-viewer[lang=es-MX]`; with `documentLocale` `ar`, `dir=rtl`. | 11    | #2930 |
| `window.returnDiagnostics1()` gives English messages under `uiLocale` `es`. Repro: `<graph><lineSegment endpoints="(1,2) (4,5)" slope="1" length="3"/></graph>`.                                                                                                                                                                               | 2     | #3997 |
| The pretzel's "Answer" label has no `dir`/`lang` when `uiLocale` is `en` and the document's language is right-to-left.                                                                                                                                                                                                                         | 1     | #2930 |
| Without `requestedVariantIndex`, every load draws the same variant (seed 0); `DoenetViewer` picks one at random (5 loads of `<selectFromSequence from="1" to="1000"/>` give 1 number, not ≥ 4).                                                                                                                                                | —     | #3996 |
| With `allowSaveState`, no `SPLICE.reportScoreAndState` is posted when the document loads (`DoenetViewer` reports at once, which arms its 60 s throttle); with `allowLoadState`, no `SPLICE.getState`. Restoring through `initialState` works.                                                                                                  | —     | #3996 |

### `DoenetEditor`'s props

The prototype's `DoenetEditor` (`src/doenet-editor.tsx`) is
`@doenet/doenetml`'s editor with the prototype's `DoenetML` as its
viewer, so it takes every prop and the ref of the current one but
`viewerComponent`; `test/exports.test.ts` checks the names, and
`test/viewer-props.test.ts` that `DoenetML` takes everything the editor
hands its viewer (`EditorEmbeddedViewerProps`). The editor-only props
(`width`, `height`, `viewerLocation`, `backgroundColor`, `showViewer`,
`doenetmlChangeCallback`, `immediateDoenetmlChangeCallback`,
`diagnosticsSummaryCallback`, `id`, `readOnly`, `showFormatter`,
`showDiagnostics`, `showErrorsWarnings`, `showResponses`, `showHelp`,
`border`, `initialDiagnostics`, `initialErrors`, `initialWarnings`,
`docsURL`, `initialOpenTab`) are the editor's own and work as they do.

### Exports and entry points

| `@doenet/doenetml`                                                                                                                                                                                                   | Prototype                                                                                                                                      |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `DoenetViewer`                                                                                                                                                                                                       | `DoenetViewer` (= `DoenetML`)                                                                                                                  |
| `DoenetEditor`, `DoenetEditorHandle`                                                                                                                                                                                 | the same names (`src/doenet-editor.tsx`)                                                                                                       |
| `DiagnosticsTabId`, `EditorEmbeddedViewerProps`                                                                                                                                                                      | re-exported from `@doenet/doenetml`                                                                                                            |
| the `@doenet/utils` re-exports (`getStylePalettes`, `getStylePalette`, `mathjaxConfig`, `cidFromText`, `retrieveTextFileForCid`, `serializedComponentsReplacer`/`Reviver`, the media-license functions, their types) | the same, from `@doenet/utils`                                                                                                                 |
| `setLocaleLoaders`, `fetchLocaleLoaders`, `LocaleLoader(s)`                                                                                                                                                          | the same, from the copy of `@doenet/i18n` the viewer reads (`@doenet/doenetml/i18n.js`)                                                        |
| entry `doenetml-inline-worker.js`                                                                                                                                                                                    | the same entry, now with the cells worker inlined                                                                                              |
| entry `doenetml-external-worker.js` (`setExternalCoreWorkerUrl`, `hostProvidedWorkerUrl`)                                                                                                                            | the same entry (`src/index-external-worker.ts`): `setExternalCoreWorkerUrl(…/index.js)` points the cells worker at `cells-worker.js` beside it |
| entry `codemirror.js`                                                                                                                                                                                                | the same (`export * from "@doenet/codemirror"`)                                                                                                |
| entry `i18n.js`, `source-navigation.js`                                                                                                                                                                              | the same names, re-exporting `@doenet/doenetml`'s for now (§3)                                                                                 |
| `style.css`                                                                                                                                                                                                          | `style.css` (the prototype's; see §3 for the editor's)                                                                                         |
| `fonts/`, `doenetml-worker/`                                                                                                                                                                                         | `doenetml-worker/` with `cells-worker.js` and `cells_wasm_bg.wasm` beside `index.js`; no `fonts/` yet (§3)                                     |

Only the prototype's own additions have no counterpart: `DoenetML`,
`EditorViewer`, `setCellsWorkerUrl`, `hostProvidedCellsWorkerUrl`.
`test/exports.test.ts` fails if `@doenet/doenetml` gains an export the
prototype lacks.

### The standalone API

The prototype's standalone bundle has `@doenet/standalone`'s globals and
reads the same `data-doenet-*` attributes (`viewerAttributes` in
`standalone/index.tsx`, which now passes `add-virtual-keyboard`,
`mathjax-url`, `use-existing-mathjax` and `ui-locale` through as
`@doenet/standalone` does; it dropped them before). What it does not have
yet, all of it `@doenet/standalone`'s own machinery rather than the
viewer's:

- (Done.) `renderDoenetEditorToContainer` draws `DoenetEditor`, the
  legacy editor around the prototype's viewer, and returns its handle,
  whose calls wait for the editor as `@doenet/standalone`'s do. The editor
  is a chunk of its own (`standalone/editor.tsx`), with its stylesheet
  (`editor-styles.css`) beside the bundle, both loaded when an editor is
  first drawn, so a page that only shows documents loads neither
  `@doenet/doenetml` nor its CSS. The bundle is now an ES module with
  chunks (an IIFE can't split), which hosts load as
  `<script type="module">`, as they load `@doenet/standalone`.
- Coordinated mode (`coordinator.js`, the parent-page boot queue and the
  shared core pool of `@doenet/doenetml-iframe`'s `shared-core-pool.ts`):
  stream M's 089474db starts the pool's `cells-worker.js` for a cells core
  (`createExternalCoreWorkerPort({ core: "cells" })`); the coordinator
  specs are still to run on the flipped bundle.
- Version pinning (`pinPackageVersion`, the pinned chunk URLs), the
  first-copy global (`installFirstCopyGlobal`) and the message catalogs
  served beside the bundle (`locales/`). Not needed here: this bundle is
  only served self-hosted (docs-nextra's `bundle-prototype/`, test-cypress,
  the iframe test server), where `pinPackageVersion` changes nothing, and
  the bundle that ships at the switch is `@doenet/standalone` built on the
  prototype's entry (§4, step 3), which has all three, with their specs as
  that step's gate.

### `CypressTest`'s controls

`CypressTest` now gives the prototype the same props it gives
`DoenetViewer` (one `viewerProps` object): `attemptNumber`,
`requestedVariantIndex`, `activityId`, `documentStructureCallback`,
`onSourcePositionClick`, `scrollToSourceOffset`, `fetchExternalDoenetML`,
`showAnswerResponseButton`/`answerResponseCounts`, `addVirtualKeyboard`,
`documentLocale` and `uiLocale` were the ones the prototype was not given.
`render` too, since #2918. With `showEditor`, the prototype's
`DoenetEditor` is drawn.

## 3. The package at the switch

### Names

- `packages/doenetml-prototype` takes the name `@doenet/doenetml` and its
  version line (0.8), loses `"private": true` in the published
  `dist/package.json` (it is already `private` in the source, as
  `packages/doenetml` is; `transformPackageJson` removes it), and gets
  `packages/doenetml`'s `publish` script.
- `packages/doenetml` takes a private, unpublished name,
  `@doenet/doenetml-classic`, and stays in the workspace as long as the
  prototype draws its editor and its stylesheets come from there.

### The circular import

The prototype imports three things from `@doenet/doenetml`, which it
leaves external in its build (`vite.config.ts`, `EXTERNAL_DEPS`):

- `@doenet/doenetml` — the editor (`DoenetEditor`, `src/doenet-editor.tsx`)
  and two types;
- `@doenet/doenetml/i18n.js` — the copy of `@doenet/i18n` the editor and
  the viewer share (`src/i18n.tsx`);
- `@doenet/doenetml/source-navigation.js` — click-to-navigate
  (`src/source-navigation.ts`).

After the rename these name the package itself. The switch commit
re-points them at `@doenet/doenetml-classic` and **bundles** it (remove
`@doenet/doenetml` from `EXTERNAL_DEPS` and `EXTERNAL_WITH_SUBPATHS`):
hosts will no longer install the old package beside the new one. One copy
of `@doenet/i18n` stays on the page, because only the bundled classic
editor and the viewer read it; `npm run check:i18n-instances` checks it.
The classic package's `style.css` (the editor's) is then imported by
`src/doenet-editor.tsx`, so `style.css` carries it.

### The CSS in `packages/doenetml`

The prototype imports 18 stylesheets from `packages/doenetml/src`, in 19
imports (the "19 CSS files" of the 17:50 audit counts the imports), by
relative path (the build's `files` list `../doenetml/src/Viewer/renderers/**/*.css`):

| Stylesheet (`packages/doenetml/src/…`)            | Imported by (`src/…`)                                                    |
| ------------------------------------------------- | ------------------------------------------------------------------------ |
| `viewer.css`                                      | `styles/layout.css` (`@import`)                                          |
| `Viewer/renderers/editMarkup.css`                 | `styles/layout.css` (`@import`)                                          |
| `Viewer/renderers/button.css`                     | `renderers/doenet/_button.tsx`                                           |
| `Viewer/renderers/booleanInput.css`               | `renderers/doenet/boolean-input.tsx`                                     |
| `Viewer/renderers/choiceInput.css`                | `renderers/doenet/choice-input.tsx`                                      |
| `Viewer/renderers/feedback.css`                   | `renderers/doenet/feedback.tsx`                                          |
| `Viewer/renderers/fractionInput.css`              | `renderers/doenet/fraction-input.tsx`                                    |
| `Viewer/renderers/hint.css`                       | `renderers/doenet/hint.tsx`                                              |
| `Viewer/renderers/list.css`                       | `renderers/doenet/li.tsx`                                                |
| `Viewer/renderers/math.css`                       | `renderers/doenet/m.tsx`                                                 |
| `Viewer/renderers/mathInput.css`                  | `renderers/doenet/math-input.tsx`, `renderers/doenet/fraction-input.tsx` |
| `Viewer/renderers/matrixInput.css`                | `renderers/doenet/matrix-input.tsx`                                      |
| `Viewer/renderers/section.css`                    | `renderers/doenet/division.tsx`                                          |
| `Viewer/renderers/solution.css`                   | `renderers/doenet/solution.tsx`                                          |
| `Viewer/renderers/textInput.css`                  | `renderers/doenet/text-input.tsx`                                        |
| `Viewer/renderers/utils/AnswerResponseButton.css` | `renderers/doenet/_answer-responses.tsx`                                 |
| `Viewer/renderers/utils/checkWork.css`            | `renderers/doenet/_check-work.tsx`                                       |
| `Viewer/renderers/utils/clickTarget.css`          | `renderers/doenet/_click-target.tsx`                                     |

(`mathInput.css` is imported twice; none of the 18 `@import`s another.)

Proposal: they do not move at the switch. While the classic package is in
the workspace, both viewers read one copy, and a fix to the shared look
reaches both. They move in the release after, when the classic viewer is
dropped:

1. `git mv` each into `src/styles/legacy/` with its directory structure
   (`legacy/Viewer/renderers/…`), so blame follows.
2. Rewrite the 19 imports (one `sed` over the paths above) and drop
   `../doenetml/src/Viewer/renderers/**/*.css` from the `files` of
   `build` and `build:standalone` in `package.json`.
3. Check: `npm run build` and `build:standalone`, then diff
   `dist/style.css` and `dist-standalone/style.css` against the build
   before the move: only the source-map paths change.

Moving them earlier would mean the classic viewer imports from the
prototype, the reverse of the dependency, or two copies that drift.

`fonts/` (the old package copies its fonts beside `style.css`): the
prototype's stylesheet loads none of those fonts itself; check at the
switch that no host reads `@doenet/doenetml/fonts/…` (the VS Code preview
and `test-cypress` copy them for the old viewer's stylesheet).

## 4. The flip, consumer by consumer

The switch commit, in this order. Each step is a few lines; the opt-ins of
§1 are what each becomes by default.

1. **Packages.** Rename as in §3: `packages/doenetml/package.json` `name`
   → `@doenet/doenetml-classic`; `packages/doenetml-prototype/package.json`
   `name` → `@doenet/doenetml`, `version` → the 0.8 line, drop
   `"private": true`, add the `publish` script. `@doenet/doenetml-classic`
   is not published in 0.8 (no opt-in, ADR 0147): it stays private, a
   build input of the new package until its CSS and renderers are moved,
   and the 0.7 line keeps publishing from its release branch. Update every workspace `dependencies` entry and every
   wireit `../doenetml:build` / `../doenetml-prototype:build` reference
   (`grep -rn '"\.\./doenetml\(-prototype\)\?:build' packages/*/package.json`).
2. **The prototype's build.** `vite.config.ts`: bundle
   `@doenet/doenetml-classic` (out of `EXTERNAL_DEPS`); in `src/`,
   `@doenet/doenetml` → `@doenet/doenetml-classic` in
   `doenet-editor.tsx`, `i18n.tsx`, `source-navigation.ts`,
   `i18n-entry.ts`, `source-navigation-entry.ts`, `index.ts`;
   `src/doenet-editor.tsx` imports `@doenet/doenetml-classic/style.css`.
3. **`@doenet/standalone`.** `src/index.tsx` already imports
   `DoenetViewer`, `DoenetEditor`, `setExternalCoreWorkerUrl`,
   `hostProvidedWorkerUrl`, `setLocaleLoaders`, `fetchLocaleLoaders` from
   `@doenet/doenetml/doenetml-external-worker.js`, which after step 1 is
   the prototype's entry with those names. Add the cells worker and its
   WASM to the `doenetml-worker/` it copies (`vite.config.ts`, from
   `@doenet/doenetml-worker/dist-cells/`), and drop coordinated mode's
   shared core pool for the cells core (§2, the standalone API).
   The standalone specs (`test-cypress`'s `cypress/e2e/standalone/`:
   the coordinator, boot failure, persistence host, chunk URL pinning,
   host MathJax priming, two copies) are not ported to the prototype:
   they run unchanged against `@doenet/standalone`, and are this step's
   gate (the user's decision, 2026-12-22).
4. **`@doenet/doenetml-iframe`.** No source change: it loads
   `@doenet/standalone@<version>`, which is the prototype from step 3.
   Its version gates (`src/version-gates.ts`) treat 0.8 as modern. Its
   test server (`serve-doenetml-worker-plugin.ts`) serves
   `/doenetml-worker/` from `@doenet/doenetml-worker`'s `dist/`, and
   `cells-worker.js` and `cells_wasm_bg.wasm` beside it from its
   `dist-cells/`, as a flipped bundle needs (done, 2026-12-23; the
   dry run's change, kept to each root). The bundle runs from a `blob:` URL there, so the
   `doenetml-external-worker` entry resolves its worker at the base URL's
   `/doenetml-worker/`, as the old entry does.
5. **`docs-nextra`.** No change needed once `@doenet/standalone` is the
   prototype; drop the `prototype` branch of `versionProps` and the
   `*:prototype` scripts.
6. **`vscode-extension`.** `src/preview-window/viewer.ts` already imports
   `@doenet/doenetml/doenetml-inline-worker.js`, the prototype's after
   step 1; delete `viewer-prototype.ts` and the alias in
   `vite.preview-window.config.mts`, and import
   `@doenet/doenetml/style.css` as before.
7. **`test-viewer`, `test-cypress`.** Flip `defaultUsePrototype` (or
   delete the old-viewer branch once the classic viewer goes): the
   `CypressTest` specs that test the old viewer's own behavior move to
   `@doenet/doenetml-classic`'s own Cypress suite or are retired with it.
8. **Changesets.** One changeset for the published packages that carry
   the change (see the `changesets` skill): `@doenet/doenetml`,
   `@doenet/standalone`, `@doenet/doenetml-iframe`, the VS Code
   extension — a minor (0.x) bump, with the API notes of §2.

To revert: revert the one commit. No opt-in is removed before the switch
has shipped.

## 5. Checks after the flip

- `npm run build:all`, then `tsc -p .` and `tsc -p test` in the new
  `@doenet/doenetml` (the export and prop checks of `test/exports.test.ts`
  hold for the classic package's names).
- `npm run check:i18n-instances` (one `@doenet/i18n` on a page with the
  editor), `npm run check:size -w @doenet/standalone` (the bundle now
  carries the cells WASM beside it, not inside).
- Vitest: `@doenet/doenetml` (the prototype's suite), `@doenet/standalone`,
  `@doenet/doenetml-worker`.
- Cypress: `test-cypress` groups 1–5 (every spec now on the prototype;
  the parity dashboard, `packages/test-cypress/parity`, says which are
  expected to fail), `doenetml-iframe`'s component specs, and the
  standalone e2e (`e2e/standalone/`).
- The docs site: `npm run build -w docs-nextra`, and its example checks
  (the `yaml expect` blocks).
- By hand: a PreTeXt page with `@doenet/standalone` from a local build
  (coordinated mode off and on), the VS Code preview (`F5` with the
  extension), doenet.org's activity viewer against a local bundle.

### After the switch: the other consumers' fallbacks

The PreTeXt export and the language server already run on the cells core by default
(exit criterion 3). Each keeps a fallback to an older core, which goes once the
JavaScript core and the legacy viewer are retired, not at the switch:

- **The PreTeXt export** (`@doenet/doenetml-to-pretext`): its `core: "javascript"`
  option (`src/index.ts`), which no caller in the repository passes, and with it
  `src/index-inline-worker.ts`, which inlines the whole `@doenet/doenetml-worker` bundle
  and its WASM (most of `dist/index.js`'s 33 MB; the Python package bundles the same
  file); the `javascript` vitest project (`vite.config.ts`); and the worker of
  `test/utils/dast-to-flat-dast.ts`. First, `test/knownFailures.ts` must have no
  `failsOnCells` left (#2952).
- **The language server** (`@doenet/lsp`): `src/rust-core.ts` and the `doenetWorkerUrl`
  path in `src/features/validate.ts`, used only by hosts that give no `cellsWasmUrl`
  (the legacy `EditorViewer`, `doenetml/src/EditorViewer/EditorViewer.tsx`, and the dev
  sites of `parser`, `v06-to-v07`, `lsp-tools`, `doenetml-to-pretext` and
  `doenetml-print`); `@doenet/codemirror`'s `setDoenetWorkerUrl`; and the VS Code
  extension's worker blob (`vscode-extension/src/extension/index.ts`), which passes
  both today.
- **Printing** (`@doenet/doenetml-print`) calls no core: it compiles the export's
  PreTeXt.

## 6. Dry run

Run on 2026-12-22 in a container, on `claude/cells-exit`, with every
default flipped and nothing committed: `@doenet/standalone`'s
`src/index.tsx` importing `@doenet/doenetml-prototype/doenetml-external-worker.js`
(and its stylesheet beside `@doenet/doenetml/style.css`) in place of the
old package's entry, which is what step 1 of §4 makes the old import
mean, and copying the cells worker into its `doenetml-worker/` (step 3);
the docs site loading that bundle in every build; the VS Code preview
built with `VITE_DOENET_VIEWER=prototype`; `test-cypress` built with it.

| What                                                                                                                                                               | Result                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `@doenet/standalone` build (both bundles)                                                                                                                          | Builds. `doenetml-worker/` carries `cells-worker.js` and `cells_wasm_bg.wasm` beside `index.js`.                                                                                                                                                                                                                                                                                                                                                                            |
| `@doenet/standalone` Vitest                                                                                                                                        | 121 passed (7 files).                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `@doenet/standalone` `check:size`                                                                                                                                  | **Fails.** The eager chunk is 8.57 MiB (budget 4.64 MiB) and `doenet-standalone-inline.js` 19.54 MiB (budget 11.80 MiB). The prototype's main entry loads its renderers and `math-expressions` (with its ~2.3 MiB of inlined Rust core) eagerly, where the old viewer loads its renderers and editor lazily. Needed before the switch: the renderers behind `React.lazy` as the old viewer's are, or new budgets agreed.                                                    |
| docs site, `next build` with every example on the flipped bundle                                                                                                   | Builds, 331 pages (after `git fetch --tags`, which the schema history needs in any clone).                                                                                                                                                                                                                                                                                                                                                                                  |
| docs site Vitest                                                                                                                                                   | 81 passed, 4 skipped (6 files).                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| docs site in a browser (`reference/sum.html`, served from `out/`)                                                                                                  | Every mounted example draws on the prototype (`.doenet-document`): the three examples' sums and lists, no console errors.                                                                                                                                                                                                                                                                                                                                                   |
| VS Code preview, `VITE_DOENET_VIEWER=prototype`                                                                                                                    | Builds: `index.js` 38.2 MB (23.8 MB for the default; the prototype's entry also bundles the legacy editor it imports, and both workers inlined). In a browser with a stub of the webview API, `setSource` draws the document and a typed input reaches the core, with no request for a worker or WASM file.                                                                                                                                                                 |
| `test-cypress` built with `VITE_DOENET_VIEWER=prototype`: six of the old viewer's specs (`tagSpecific/{textinput,booleaninput,hint,slider,text,sectioning}.cy.js`) | 28 of 63 pass. The failures are the old specs' own reach into the old viewer, not the switch's: name-based html ids (`#p1`; the prototype's ids are `prefixForIds` and the element's, `test/element-ids.test.tsx`), `win.returnAllStateVariables1` (the JavaScript core's state), and layout measured in the old viewer's pixels. This is what the ports in `e2e/prototype/` (streams C1, C2) replace; at the switch the old specs go with the classic viewer (§4, step 7). |
| `@doenet/doenetml-iframe` component specs (26), on the flipped standalone bundle                                                                                   | 21 of 26 pass (64 of 70 cases) once the entry resolves its worker from a `blob:` bundle (fixed in ac9b33c3c; before it, no viewer drew). The 5 failing: `flushState` and `pageHideFlush` (a host's flush doesn't push throttled work through `reportScoreAndState`), `sharedCoreWorker` (2: no shared core pool, §2), `windowedBootFailure` (no `coreStartFailedCallback` when the worker can't start), `propUpdatesLive` (1 of 4: `styleOverrides`, #2929).                |
| The 51 `e2e/prototype/` specs, with `CypressTest` giving the prototype every `DoenetViewer` prop                                                                   | 446 of 451 pass. The 5 failures fail the same on the branch without this change (a build of the commit before it): knownFailures that now pass (#3350, 3 in `a11ySectionTitleColorAccessibility.cy.js`; #2921, 1 in `legendTag.cy.js`) and `updateValueTag.cy.js`'s "action buttons are no taller…" (`#ca` never found). Reported to the orchestrator.                                                                                                                      |

### What the dry run leaves to do before the switch

| Item                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | Owner                                                                                                                                                                                                                 |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Size.** `@doenet/standalone`'s `check:size` budgets fail on the prototype's bundle (the math core is eager, not code-split). Either split it or set new budgets.                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | M (raises limits; the user approved raises as long as each is reported: the viewer page's brotli budget to 3,523,700 for the wasm growth, #4057). The final standalone budget at the switch is to report to the user. |
| **Coordinated mode and the shared core pool** for the cells core (`sharedCoreWorker`, the standalone coordinator specs, §2 "the standalone API").                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | M                                                                                                                                                                                                                     |
| **Compile the wasm once**: compile the cells core's `WebAssembly.Module` once and post it to each worker, for memory.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | A (the worker, 8d927eb0d6); R (the page, ee43106a0); M to measure                                                                                                                                                     |
| **Host flushes**: `SPLICE.flushState` and page-hide pushing throttled work through `reportScoreAndState` (`flushState`, `pageHideFlush`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | C2 (done: fbac6040; iframe `flushState` and `pageHideFlush` pass flipped with 1a017ab4, whose helpers read a cells state's `state`, not the JS core's `coreState`)                                                    |
| **Boot failure**: `coreStartFailedCallback` when the cells worker can't start (`windowedBootFailure`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | Y2 (done, 19b0b7c3 and dd4cc6a6; iframe `windowedBootFailure` passes on the flipped bundle at b28cf76a2)                                                                                                              |
| **`styleOverrides`** (#2929): wired through the cells worker; the iframe's `propUpdatesLive` spec not yet rerun.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | Y2                                                                                                                                                                                                                    |
| **The `DocViewer` gaps** (stream C2's table in §2): the core's pre-joined attribute list, and `DocViewer`'s notice and save hold when `SPLICE.getState` fails (#2759).                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | L (the list); C2 (#2759 done, 618eec52; #1944 done, 9743a530)                                                                                                                                                         |
| **`DoenetViewer` props the prototype ignores or only partly honours** (§2, "`DoenetViewer`'s props").                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | C2                                                                                                                                                                                                                    |
| **The iframe wrapper's test server** serving the cells worker (§4, step 4).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | R (done)                                                                                                                                                                                                              |
| **The standalone editor**: `renderDoenetEditorToContainer` draws `EditorViewer`, not `DoenetEditor` (§2).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | C2 (done, e6402ac2)                                                                                                                                                                                                   |
| **Headless grading of a cells state**: `@doenet/doenetml-headless`'s `gradeState` (`src/gradeState.ts`) takes only the JavaScript core's state (`coreState` and `coreInfo` strings) and rejects a state the cells core reported (its state is under `state`), so a host that grades saved work server-side would fail after the switch (found by C2).                                                                                                                                                                                                                                                                                         | A (done, be2ab48ab7; exit criterion 3)                                                                                                                                                                                |
| **Publishing the cells worker** (#2953): the published packages ship no `cells-worker.js` today. At the switch, the new `@doenet/doenetml`'s `dist/doenetml-worker/` carries `cells-worker.js`, its map and `cells_wasm_bg.wasm` (its `vite.config.ts` already copies them from `@doenet/doenetml-worker/dist-cells/`; check that `files` publishes them), and `@doenet/standalone` copies them beside `index.js` (§4, step 3). The prototype's standalone bundle already carries them (`vite.standalone.config.ts`), and `DoenetViewer.prototypeBundle` loads a document from it. Check: `npm pack --dry-run` of both lists the three files. | the switch commit                                                                                                                                                                                                     |
