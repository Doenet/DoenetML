# Plan: publish the cells core and its viewer as 0.8.0-alpha.1

**Goal.** Publish `0.8.0-alpha.1` of `@doenet/doenetml`, `@doenet/standalone`,
`@doenet/doenetml-iframe` and `@doenet/doenetml-headless`, running only the
cells core. `packages/doenetml-prototype` becomes `@doenet/doenetml`.
`@doenet/v06-to-v07` is no longer published from `main`. The JavaScript core
and the legacy viewer ship in nothing, and still run locally.

**Status.** The five [decisions](#decisions) were made on 2026-12-29. PR 1
(#5641), PR 2 (#5642), PR 3 (#5702), PR 4 (#5880), PR 5 (#5893), PR 6 (#5889),
PR 7 (#5929) and PR 8 (#5895) are merged. PR 9 is #5938; after it comes [the release](#the-release-080-alpha1).

**Starting points.** Issues #2862, #2875, #2868, #2953 and #1962;
[ADR 0147](../packages/cells-core/docs/adr/0147-the-prototype-viewer-is-the-product-viewer.md);
and [`switch-plan.md`](../packages/doenetml/docs/switch-plan.md),
which stays the detailed reference for API parity and each consumer's opt-in.
Where the two pages differ, this one is the plan. They differ mainly on
these points:

| Earlier plan                                                                               | This plan                                                                                              |
| ------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------ |
| `switch-plan.md` §3: bundle the whole legacy package into the new one, for its editor      | Move the editor to an internal package first, so neither the legacy viewer nor the JS core comes along |
| `switch-plan.md` §5: the JS fallbacks go once the JS core is retired, not at the switch    | They go before the switch                                                                              |
| #3064 (host chooses the core) and #3066 (at first, "keep JS selectable for one release")   | Dropped, as ADR 0147 already says                                                                      |
| `switch-plan.md` §6: the cells worker is published as `cells-worker.js`, beside `index.js` | Published as `doenetml-worker/index.js` (see [Bundling](#bundling))                                    |

## Summary

1. **It works without the JS core.** In a trial flip, a viewer and an editor
   both ran from `@doenet/standalone` with no JS core in the bundle
   ([Trial flip](#trial-flip)).
2. **The switch as planned so far would still ship the JS core**, by eight
   routes. The largest is the legacy editor, whose language server starts the
   JS worker. Closing them is most of the work before the switch.
3. **The release workflow isn't ready for an alpha.** Releasing one today
   would run `npm run publish` with no dist-tag, so it would aim at `latest`.
4. **Don't release version PR #1970 as it stands.** It would produce a stable
   0.8.0.

The work is nine pull requests and a release. PRs 1–8 can land on `main` in any
order unless noted, and don't change what stable users get. Do PR 3 before
PR 7, which moves the same files. PR 9 is the switch, and the release follows
it.

## Bundling

### Is an inline worker still needed?

**Not for `@doenet/standalone` or a CDN page. Only for hosts that can't serve
files, such as the VS Code preview.**

The cells core has three parts:

| Part                                                 | Size                   | How it ships                                                         |
| ---------------------------------------------------- | ---------------------- | -------------------------------------------------------------------- |
| Core API (`packages/doenetml-core`, `src/cells`)     | part of the worker     | Bundled into each consumer. Private; no package of its own needed    |
| Worker (`cells-worker.js`), a thin host for that API | 217 kB                 | A file beside the bundle                                             |
| Core (`cells_wasm_bg.wasm`)                          | 9.2 MB (2.5 MB brotli) | A file beside the worker, never inlined except in the last row below |

The worker is already one self-contained classic script. The page compiles
the WASM once and shares it with every worker. Cross-origin loading from a CDN
and version pinning already work.

What each published artifact should carry:

| Artifact                                                | Core                                                                       |
| ------------------------------------------------------- | -------------------------------------------------------------------------- |
| `standalone`: `doenet-standalone.js` and its chunks     | `doenetml-worker/` beside it                                               |
| `standalone`: `doenet-standalone-inline.js`             | The same `doenetml-worker/`. "Inline" means its JS chunks, not the worker  |
| `doenetml`: main and `doenetml-external-worker` entries | `doenetml-worker/` in the package                                          |
| `doenetml`: `doenetml-inline-worker.js`                 | Worker and WASM inlined, for the VS Code preview and single-file hosts     |
| `doenetml-headless`                                     | No worker: the core API in process, with the WASM read from disk           |
| `doenetml-iframe`                                       | None: it loads `@doenet/standalone` at its own exact version from jsDelivr |

The language server needs no worker either. Given the WASM's URL, it runs the
core API in its own thread (`packages/lsp/src/cells-core.ts`).

### Publish the cells worker as `doenetml-worker/index.js`

A page on the 0.7 iframe wrapper can ask for a 0.8 bundle with
`doenetmlVersion`. With `useSharedCoreWorker`, that wrapper always loads
`doenetml-worker/index.js` beside the bundle, and nothing else.

I tested the published 0.7.31 wrapper against the trial bundle:

| `doenetml-worker/` contains    | Without `useSharedCoreWorker` | With it                      |
| ------------------------------ | ----------------------------- | ---------------------------- |
| `cells-worker.js` only         | Draws                         | **Blank: 404 on `index.js`** |
| the cells worker as `index.js` | Draws                         | Draws                        |

So the published packages should ship the cells worker under the name
`index.js`. A 0.8 viewer then no longer needs to ask the pool for a
`workerFile`.

Keep the _configuration_ key separate (`doenetCellsWorkerUrl`, not
`doenetWorkerUrl`). Two DoenetML versions on one page share
`window.doenetGlobalConfig`, and a 0.8 viewer must not pick up a 0.7 copy's JS
worker. For the same reason the prototype's `setExternalCoreWorkerUrl`
doesn't write `doenetWorkerUrl`. A host that sets `doenetWorkerUrl` itself has to change the
key, which belongs in the release notes.

### Where the JS core would still get in

| #   | Route                                                                                                           | Closed by |
| --- | --------------------------------------------------------------------------------------------------------------- | --------- |
| 1   | The legacy editor imports `DocViewer` and hands its language server the JS worker (`EditorViewer.tsx`)          | PR 3, 4   |
| 2   | The prototype's `vite.config.ts` copies all of `doenetml-worker/dist`                                           | PR 4      |
| 3   | The prototype's `index-inline-worker.ts` inlines both workers                                                   | PR 4      |
| 4   | `packages/standalone/vite.config.ts` copies `index.js` and `lib_doenetml_worker_bg.wasm`                        | PR 9      |
| 5   | Headless: `javascriptCoreFactory`, `--core javascript`, `DOENET_HEADLESS_CORE`, `DOENET_HEADLESS_RESOLVER_WASM` | PR 5      |
| 6   | PreTeXt export: `core: "javascript"`, which inlines the JS worker; the Python wheel carries it too              | PR 5      |
| 7   | The VS Code extension passes its language server both a JS worker blob and the cells WASM                       | PR 5      |
| 8   | The prototype's `<codeEditor>` gives its language server the JS worker, and no cells WASM (`code-editor.tsx`)   | PR 4      |

**A CI guard keeps it out** (PR 9). Two checks, because the cells worker itself
contains strings like `lib_doenetml_worker_bg`, so searching the output for
them gives false alarms:

- A Vite plugin in each published package's build that fails when the module
  graph reaches `doenetml-worker-javascript`, `doenetml-worker-rust`, the
  legacy viewer, or the JS core's built worker in `doenetml-worker/dist/`
  (`index.js` and `lib_doenetml_worker_bg.wasm`). Routes 3 and 6
  inline those built files, so the graph never reaches the first two packages.
- A check of each package's file list (`npm pack --dry-run --json`): the cells
  worker and WASM are where the table of artifacts above puts them,
  `lib_doenetml_worker_bg.wasm` is in none, and `doenetml-worker/index.js` is
  under 1 MB (the JS one is 8.7 MB).

## The work

### PR 1. Stop publishing `v06-to-v07`

- Remove it from the fixed group in `.changeset/config.json`; from the
  `publish` and `version` scripts in the root `package.json` (keep it in the
  build and test lists); from both build steps in `publish.yml`; and from
  `validate-tag-versions.mjs`.
- Update `docs/RELEASING.md`, `.changeset/README.md`, `AGENTS.md` (package
  counts) and the `changesets` skill.
- Fix the six pending changesets that name it. Delete the three that are only
  about it (`v06-to-v07-array-props-and-map-sources`,
  `v06-to-v07-external-and-nested-copies`, `v06-to-v07-followups`), and drop
  its line from `cycles-through-properties-at-load`,
  `index-never-selects-a-child` and `reference-cycles-at-load`. Left in, they
  would still version the package; and `ignore` errors on the mixed ones.

The `0.7` branch keeps publishing it from its own workflow. Two of the three
deleted changes are already released there, in 0.7.29 (#2074 as #2091, and #2076
as #2092). The third, #2274, is not on `0.7`.

### PR 2. Teach the release workflow about prereleases

- **Tag.** `production-release` publishes a version with a prerelease part
  under `--tag alpha`, never `latest`, and purges jsDelivr's `@alpha` instead
  of `@latest`.
- **Dev versions.** Once `main` is at `0.8.0-alpha.1`, today's format gives
  `0.8.0-alpha.1-dev.5`, which semver sorts _above_ `0.8.0-alpha.2`. Append
  `.dev.5` instead when the version is already a prerelease.
- **VS Code.** The Marketplace accepts only `X.Y.Z`, so skip the two stable
  extension steps for a prerelease. The daily `vscode-prerelease.yml` already
  ships `main` as a pre-release, so testers get cells there.
- **PyPI.** `publish-doenetml-to-pretext-python.yml` also runs on every GitHub
  release. `0.8.0-alpha.1` becomes `0.8.0a1`, which `pip` skips unless asked
  for. Let it publish, after PR 5.
- **Package versions.** Give the 13 private packages whose version is `*`, and
  `doenetml-to-pretext-python`, which has none, the version `0.0.0`.
  `changeset version` can't read `*` in prerelease mode, and crashes.
- Document the alpha channel in `docs/RELEASING.md`.

### PR 3. Move the editor to an internal package

Create `packages/doenetml-editor` (`@doenet/doenetml-editor`, private), used by
both viewers. It holds what the prototype now takes from `packages/doenetml`:

- `src/EditorViewer/`, the `DoenetEditor` component from `doenetml.tsx`, and
  the utilities they use, with `viewerComponent` **required**. The legacy
  package passes `DocViewer`, also from its `<codeEditor>` renderer, which mounts
  the editor; the new one passes its own viewer.
- `source-navigation.ts` and `mathjax-tab-order.ts`. (`i18n.ts` stays, since both
  packages import `@doenet/i18n` by name, and a bundler gives them one copy.)
  `mathjax-tab-order.ts` is used by four prototype renderers and is missing from
  `switch-plan.md`'s list of circular imports.
- The 18 shared stylesheets, plus `DoenetML.css` and its fonts. In the trial
  the fonts were left behind and returned 404.

This removes the circular dependency, and is the change that matters most:
without it, publishing the editor means publishing the legacy viewer.

**The viewer and the editor must not end up with separate copies of anything
that holds state.** The editor uses shared code outside `src/EditorViewer/`, and
some of that code, and some packages it imports, do:

| Holds state                                                                                                   | What a second copy breaks                                                              |
| ------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| `state` (the Redux store)                                                                                     | The keyboard writes to one store and the math inputs read the other                    |
| `utils/i18n` (three React contexts)                                                                           | A component reads the other copy's default, which is English                           |
| The three keyboard contexts in `doenetml.tsx`                                                                 | A math input reads the defaults, and gets no keys                                      |
| `global-config` (adopts `window.doenetGlobalConfig`, and notes at load whether the host set the worker's URL) | The second copy finds the first one's default URL, and takes it for the host's choice  |
| `Viewer/renderers/utils/DynamicMath`, which `utils/responses` imports (the queue for MathJax)                 | The Responses tab's math no longer waits behind the document's                         |
| `better-react-mathjax` (a React context)                                                                      | In the legacy package, `<MathJax>` in the editor's viewer finds no context, and throws |
| `@doenet/codemirror` (the page's one language server)                                                         | A `<codeEditor>` in the document starts a second language server                       |

`flags`, `utils/theme`, `utils/variants`, `utils/diagnostics`,
`utils/sourceNavigation`, `Viewer/sourcePosition` and
`Viewer/renderersLoadComponent` hold none, so a second copy of those costs only
size. `slots.tsx` is inside `src/EditorViewer/` and moves with it.

The legacy viewer shares all of these with the editor. The prototype's viewer has
its own store, contexts, keyboard and MathJax queue, and takes the editor's
settings as props; what it shares is the page's `doenetGlobalConfig` object,
`@doenet/codemirror`, and `@doenet/i18n`, whose loader registry is state too.

So give each stateful module one home, and import it from there everywhere else.
Don't copy one into the new package. To check, for both packages:

- **In the build.** `npm run check:i18n-instances` counts the copies of
  `@doenet/i18n` in each built script, by a string that survives minifying.
  `npm run check:state-instances` does the same for each module in the table,
  with a string of its own, over all the chunks of a build together. CI runs
  both.
- **In a browser**, on the built standalone bundle: an editor with `uiLocale`
  set to another language shows its controls and its viewer's in that language,
  the virtual keyboard types into a math input in the editor's viewer, that
  input's label shows its math, and a `<codeEditor>` in the document starts no
  second language server.

### PR 4. Take the JS core out of the prototype package

Needs PR 3.

- Give `CodeMirror` the `cellsWasmUrl` prop, not `doenetWorkerUrl`, in the editor
  and in `code-editor.tsx`. Read it from the prototype's own
  `doenetGlobalConfig.doenetCellsWasmUrl`. That is a getter in its
  `global-config.ts`, not a key of `window.doenetGlobalConfig`, so the shared
  editor has to be passed the URL. The legacy package passes it
  `doenetWorkerUrl` instead, as its language server still runs on the JS core.
  Each gives the shared editor its own through `getLanguageServerCore`
  (`EditorHostProps` in `packages/doenetml-editor`).
  Don't resolve the URL against the worker's: that fails when the worker's is a
  `blob:` (a CDN page or the single-file build).
- Drop the JS worker from `vite.config.ts`, `index-inline-worker.ts` and
  `index-external-worker.ts`.
- Keep the lazy editor from `claude/cells-exit` (`editors-lazy.tsx`). It is why
  the eager bundle fits its budget.

### PR 5. Take the JS core out of headless, the PreTeXt export and VS Code

- Headless: remove the four JS options in row 5 above and the resolver WASM.
  Pass `coreFactory` for a custom core, as now.
- PreTeXt export: remove `core: "javascript"` and `index-inline-worker.ts`.
  Its `javascript` test project goes with them, and so does the worker's
  ES-module build (`index.esm.js`), which only the export used.
- VS Code: remove the worker blob, and the JS worker from
  `build-doenetml-worker.mjs`. Keep that script's copy of `cells_wasm_bg.wasm`,
  which the extension gives its language server.
  The extension's preview still draws the legacy viewer, so its bundle holds the
  JS core until PR 9.
- Tests that compare the two cores import the JS factory from
  `doenetml-worker-javascript` directly.
- Headless's declarations imported `@doenet/i18n` and `@doenet/parser`, which
  aren't published. They are written into `index.d.ts` now, and the build fails
  if it imports a private package (`scripts/check-declarations.ts`, shared with
  the prototype).
- `gradeState` takes the state's word for the credit of an answer that is
  submitted and unchanged, out of attempts or disabled. The JavaScript core
  worked it out again from the inputs. Headless's README says so, and a test
  expects the failure. It stays so in the alpha (the maintainer, 2026-12-31),
  and is open for [after it](#after-the-alpha).

### PR 6. Make the prototype publishable

Needs PR 3: until then the built package imports `@doenet/doenetml`.

- **Bundle the private packages.** Nobody could install a package that imports
  one of them, so `packages/doenetml-prototype/dist` holds them all:
    - _Code._ `EXTERNAL_DEPS` in `vite.config.ts` names only `react`, `react-dom`
      and `math-expressions`, with every path in them (#3999). The editor stays a
      lazy chunk.
    - _Types._ `BUNDLED_TYPES` there lists the packages whose types are written
      into the declarations, and the build fails if a declaration still imports
      any other (#4001). `utils`, `codemirror`, `lsp-tools` and `parser` named
      each other by broken paths, so their builds changed too.
    - _Stylesheet._ `src/index.ts` imports the editor's stylesheets, so a host
      loads one `style.css`. Fonts are files in `dist/fonts/`, in WOFF2 only.
      At 367 KB it is still above the 300 KB #4002 asks for.
    - _The i18n check._ `test-viewer` and `test-cypress` draw both viewers, so
      they hold two copies of `@doenet/i18n`. They install no locale loaders, and
      `npm run check:i18n-instances` allows their own chunks one per viewer.
- `package.json` for npm comes from the shared `createPackageJsonTransformer`,
  with `math-expressions` a peer dependency at `^3.0.0-alpha.2`. The package has
  a `publish` script, which the root's doesn't call until PR 9. `README.npm.md`
  is the README npm shows.
- A second copy of the package on a page finds the WASM of the worker the first
  one chose, in `window.doenetGlobalConfig.doenetCellsWasm`.
- The prototype's own editor, `EditorViewer`, is no longer exported, from the
  package or the standalone bundle. It is kept for now: the dev page draws it.
- Removed, as the cells core doesn't need it: the PreTeXt render mode, which
  nothing turned on (the export has its own, in `doenetml-to-pretext`);
  renderers for `<embed>`, `<xref>`, `<asList>` and `<tuple>`, which the core
  refuses, and for names it sends as `division`; the analytics state; and the
  browser tests of the older cores.
- Check: install the packed tarball in an empty Vite app and type-check it.

The legacy viewer (`packages/doenetml-legacy` since PR 7) still bundles React
DOM's renderer (#3999) and inlines five formats of Symbola (#4002). It is not
published after PR 9.

### PR 7. Rename `packages/doenetml` to `packages/doenetml-legacy`

Directory only; it keeps its npm name until PR 9. Update the path references:
the root `package.json` (workspaces and scripts), wireit dependencies,
`publish.yml`, the screenshots path in `ci.yml`, `validate-tag-versions.mjs`,
`setup.py` in the Python package, `standalone`'s `transform-package-json.test.mjs`,
the sources and the bundle named in `scripts/check-state-instances.mjs` (and its
npm script), the fonts path in `docs-nextra`'s `package.json`, and the relative
imports in `doenetml-worker-javascript`, `benchmark`, `test-cypress`,
`docs-nextra` and `doenetml-iframe`.

**Do not combine it with PR 9's rename.** In a test repository, moving both
directories in one merge left other branches with modify/delete conflicts in
every file whose path exists in both packages, such as `src/index.ts`. Two
merges, with `main` merged into the branch in between, merged cleanly. This
matters for `claude/cells-exit` (#4042) and for at least ten open PRs that touch
these two directories.

### PR 8. Notes for people moving from 0.7

A docs page (`packages/docs-nextra/content/guides/moving-from-0-7.mdx`) and the
changeset text. The page lists what was checked to differ between the published
0.7 and the cells core. It covers:

- Saved work from 0.7 doesn't load in 0.8 (#2940).
- A variant number shows different values than in 0.7 (see
  [Decisions](#decisions)).
- What was removed: `doenetWorkerUrl` and the tags in
  [`removed-in-0.8.md`](../packages/cells-core/docs/removed-in-0.8.md).
  `postponeRendering` is deprecated, not removed (#4057, C57).
- What authors have to rewrite, and what gives a different result with no
  error, from the changesets marked breaking.

Headless's changes are left out, both its JS options and what `gradeState` reads
and returns
([PR 5](#pr-5-take-the-js-core-out-of-headless-the-pretext-export-and-vs-code)):
that package only ever had dev builds, and its README covers them.

Settle this before the release. If it is still open then, the guide's section
for embedding sites has to say so:

- The new viewer doesn't call `generatedVariantCallback` for many documents (#3995).

### PR 9. The switch

Needs PRs 1–7. Everything here lands together, so one revert undoes the code. It
doesn't undo what was published ([Rolling back](#rolling-back)).

1. **Packages.** `packages/doenetml-legacy` becomes `@doenet/doenetml-legacy`
   (private, no `publish` script). `packages/doenetml-prototype` moves to
   `packages/doenetml` and becomes `@doenet/doenetml`, with its version changed
   from `0.9.0-alpha1` to the group's, and its `description`, which npm shows,
   no longer that of a prototype. Point the paths PR 7 changed in the root
   `package.json`, `publish.yml`, `validate-tag-versions.mjs`, `setup.py` (and
   the `files` entry beside it, in the Python package's `package.json`) and
   `transform-package-json.test.mjs` back at `packages/doenetml`; otherwise the
   release builds the legacy package. Do the same for the wireit dependencies of
   what now uses the new package, and for `docs-nextra`'s fonts path. Leave
   `test:doenetml-cypress` and its screenshots path in `ci.yml` on the legacy
   package, which has those specs. The version must change before Changesets
   sees it: with 0.9 in the fixed group, the whole group became `0.9.0-alpha.0`
   in my test.
2. **Prerelease mode.** In one commit, run `npx changeset pre enter alpha`, set
   every package in the group to `0.8.0-alpha.0`, and update the lockfile
   (`docs/RELEASING.md`, "Cutting a prerelease"). Changesets numbers
   prereleases from 0; this makes the first real one `alpha.1`. It needs PR 2's
   package versions: without them `changeset version` crashes. It belongs in
   this PR because dev builds would otherwise ship cells under a 0.7.27 version.

    _Tested_ on 2026-12-30, by running `changeset version` in scratch copies of
    `main` with PRs 1 and 2 merged, once as they are and once with step 1's
    renames. Both gave `0.8.0-alpha.1`, then `alpha.2`, then `0.8.0` after
    `pre exit`. The version PR's workflow and the release workflow were not run.

3. **`standalone`.** Copy the cells worker (as `index.js`), its map and the
   WASM, and do the same in the new `packages/doenetml`. Change what asks for
   `cells-worker.js` to `index.js`: the viewer's `global-config.ts`,
   `index-external-worker.ts` and `README.npm.md`, and the pool requests in `coordinated-mode.ts` and
   the iframe's `iframe-viewer-index.ts`. Any left out gets a 404. Keep
   `packages/standalone` as the shipped bundle, since it has the version pinning,
   shared pool and locale handling. Its entry has to import
   `@doenet/doenetml-editor/styles/fonts.css` and its build put the font files
   in `fonts/files/`, as the prototype's `standalone/` does (#5910); move that
   build's font check (`check-standalone-size.mjs`) along. Delete the
   prototype's own `standalone/` build afterwards, and update what uses it:
   `ci.yml`, `scripts/typecheck.mjs`, `benchmark`, `docs-nextra`,
   `docs-cypress`, `test-cypress` and the iframe's tests. Update the size
   budgets.
   In `check:state-instances`, drop that build, and require the modules marked
   `legacyOnly` of the legacy package only: `standalone` and the new
   `packages/doenetml` won't hold them.
4. **`doenetml-iframe`.** In the test server, serve the cells worker as
   `index.js`, where the JS worker is now. Keep the pool's `index.js`
   default, which 0.7 bundles need.
5. **`docs-nextra`, `vscode-extension`, `test-viewer`, `test-cypress`,
   `demos`.** Remove the opt-ins. The old viewer's Cypress specs move to the
   legacy package.

    The development pages need more care. Both viewers now ask for
    `/doenetml-worker/index.js`, and where a page serves the JS worker there, the
    new viewer loads it with no error. Serve the cells worker and its WASM there
    instead in `test-viewer`, `test-cypress` (also at
    `standalone/doenetml-worker/`), `benchmark` (`browser/serve.mjs` and
    `browser/tti/serve.mjs`) and `memory-benchmark`. `test-viewer` and
    `test-cypress` (its parity lock) also show the legacy viewer, so serve the JS
    worker from another directory, and set `doenetWorkerUrl` to it before either
    viewer loads. The CI job `viewer-perf` takes its JS side from
    `packages/standalone/dist`, which becomes cells: give it a page that mounts
    the legacy package, or drop the job. `chunkUrlPinning.cy.js` expects
    `lib_doenetml_worker_bg.wasm`, which is no longer there.

6. **CI guard**, as described under [Bundling](#where-the-js-core-would-still-get-in).
7. **ADRs.** Mark ADR 0020's split as ended and record the `index.js` name.

**From this merge, the `dev` tag and the daily VS Code pre-release run cells.**
The docs site's examples load `dev`, so they switch too. Hosts on `dev` should
be told first.

Checks before merging, beyond CI:

- `switch-plan.md` §5's list, with `check:size` and the standalone and iframe
  Cypress specs run on the flipped bundle.
- The published 0.7.31 wrapper loads the new bundle, with and without
  `useSharedCoreWorker`; and the new wrapper still loads a 0.7 bundle.
- By hand: a PreTeXt page, the VS Code preview, and doenet.org against a local
  bundle.

### Rolling back

Dev builds and VS Code pre-releases go out as 0.8 from the first merge. A plain
revert puts `main` back at 0.7.27, below all of them:

- **VS Code.** `vscode-prerelease.yml` takes major.minor from the extension's
  manifest, so the next pre-release would be `0.7.<hours>`. That sorts below the
  `0.8.<hours>` already out, so testers would stay on the cells build.
- **npm.** The `dev` tag moves back, because each dev release sets it. But
  `0.7.27-dev.N` sorts below every `0.8.0-alpha.0.dev.N`, so a host with a range
  such as `^0.8.0-alpha.0` stays on the cells build.

So revert the code and keep the version:

1. Revert PR 9, but keep the group's version and `.changeset/pre.json`. The group
   is then the old packages, and `main` publishes the JS core as 0.8 again.
   Headless and VS Code's language server stay on cells, unless PR 5 is reverted
   too.
2. If `0.8.0-alpha.1` is out, deprecate it on npm, and release the next alpha
   from the reverted code. Add a changeset for the revert: without a new one,
   `changeset version` leaves the group at `alpha.1`.
3. Tell the hosts that use `dev`.

`latest` and the 0.7 releases aren't affected: a prerelease never moves
`latest`, and 0.7 is released from its own branch.

### The release: `0.8.0-alpha.1`

1. Run the maintainer's 70 course documents and the second set of 299 calculus
   documents on the built bundle, and compare with the last results in #4019.
   These are for the release notes: known failures don't hold the alpha back
   ([decision 1](#decisions)).
2. PR 9 makes version PR #1970 recompute to `0.8.0-alpha.1`. Merge it.
3. Push the tag `v0.8.0-alpha.1` (a tag alone publishes nothing) and run
   `publish.yml` by hand on it, with channel `production`, the tag in the `tag`
   input, and `dry_run`. The dry run only checks and builds, and keeps no files.
   To inspect the four packages, build them from the tag locally and run
   `npm pack` in each `dist/` (`dist/component` for the iframe).
4. Create the GitHub Release on that tag, marked as a pre-release. Link the known
   failures (#4019) in its notes.
5. Check that `latest` still points at 0.7 for all four packages, and `alpha`
   at the new version. Load a page from jsDelivr with the exact version.

Tell testers to pin the exact version. `@0.8` matches no prerelease, and
`^0.8.0-alpha.1` also matches dev builds.

## Running the JS core locally

| To do this                                    | Use                                                            |
| --------------------------------------------- | -------------------------------------------------------------- |
| Run the legacy viewer on the JS core          | `npm run dev -w @doenet/doenetml-legacy`                       |
| Compare the two side by side                  | `test-viewer`, whose checkbox stays, with the default reversed |
| Compare cores on the spec cases, parity, perf | The existing suites in `doenetml-worker-javascript`; unchanged |

A dependency on the legacy package is allowed only from private development
packages. The CI guard enforces that for the published ones.

**Fixes for 0.7** keep the upstream-first rule: fix on `main`, then cherry-pick.
Two things change. The viewer's files have moved, so check that a cherry-pick
landed in the right place. And a fix to only the JS core or legacy viewer needs
no changeset on `main`, where nothing published changes, but does need one
on `0.7`.

## After the alpha

- **Stable 0.8.0** waits for the six
  [exit criteria](../packages/cells-core/docs/exit-criteria.md), then
  `changeset pre exit`. In the same PR, empty `ignore` in
  `.changeset/config.json`, and put `@doenet/prefigure` back after the version
  PR merges. Otherwise Changesets raises `@doenet/prefigure`'s version, which
  publishes it. Those steps, and the usual line change (docs root path,
  `latest`), are in `docs/RELEASING.md`.
- **Open:** whether `gradeState` works out again the credit it now takes from the
  state (#5901).
- **Later:** a 0.7-to-0.8 converter package; removing the language server's JS
  route; retiring the JS core and legacy viewer once parity work no longer
  needs them.

## Decisions

Made by the maintainer on 2026-12-29:

1. **The alpha doesn't wait for the exit criteria.** Only stable 0.8.0 does.
2. **`dev` becomes cells as soon as PR 9 merges**, with notice to hosts that use
   it.
3. **The directories are renamed, not only the npm names**, in two separate
   merges (PR 7 and PR 9).
4. **The Python wheel is published for alphas**, so PreTeXt can test.
5. **Variants may show different values than in 0.7** (#4057). The cells core
   keeps its own random generator, and the release notes say so.

Still to do on GitHub: close #3064.

## Trial flip

Run on 2026-12-29 in a scratch copy of `main` at 585c2a7, with the lazy editor
from `claude/cells-exit`. The editor was cut from the legacy viewer, the
language server given the cells WASM, and every JS core file removed.
Nothing was committed.

| Measure                                     | 0.7 / before | JS core removed | Budget   |
| ------------------------------------------- | ------------ | --------------- | -------- |
| `standalone`, code parsed at load           | 4.80 MB      | 4.78 MB         | 4.87 MB  |
| `standalone`, `doenet-standalone-inline.js` | 12.17 MB     | 12.56 MB        | 12.37 MB |
| `standalone`, whole package without maps    | 65.7 MB      | 59.0 MB         | none     |
| `doenetml-inline-worker.js` (prototype's)   | 31.5 MB      | 12.5 MB         | none     |
| `doenetml-headless`, without maps           | 28.2 MB      | 10.2 MB         | none     |

- **In Chromium:** a viewer and an editor drew a document with an input, a
  graph and a bad reference. The editor underlined the bad reference, so its
  language server ran on cells. Neither requested a JS core file. The same
  held for the single-file build with no worker file served.
- **Headless:** `doenet-headless check` reported the bad reference.
- **Tests:** `standalone`'s 122 Vitest tests passed. `check:size` failed: the
  inline bundle is 1.6% over budget and needs a new ceiling.

Not tried: Cypress, declaration files, the VS Code extension, the PreTeXt
export, the docs site, or an install from packed tarballs. The measured size
problem in `switch-plan.md` §6 (an 8.57 MiB eager chunk) no longer occurs, because of the lazy
editor.
