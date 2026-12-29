# Plan: publish the cells core and its viewer as 0.8.0-alpha.1

**Goal.** Publish `0.8.0-alpha.1` of `@doenet/doenetml`, `@doenet/standalone`,
`@doenet/doenetml-iframe` and `@doenet/doenetml-headless`, running only the
cells core. `packages/doenetml-prototype` becomes `@doenet/doenetml`.
`@doenet/v06-to-v07` is no longer published from `main`. The JavaScript core
and the legacy viewer ship in nothing, and still run locally.

**Status.** Proposed, 2026-12-29. Nothing here is implemented.

**Starting points.** Issues #2862, #2875, #2868, #2953 and #1962;
[ADR 0147](../packages/cells-core/docs/adr/0147-the-prototype-viewer-is-the-product-viewer.md);
and [`switch-plan.md`](../packages/doenetml-prototype/docs/switch-plan.md),
which stays the detailed reference for API parity and each consumer's opt-in.
Where the two pages differ, this one is the proposal. They differ mainly on
these points:

| Earlier plan                                                                            | This plan                                                                                              |
| --------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `switch-plan.md` §3: bundle the whole legacy package into the new one, for its editor   | Move the editor to an internal package first, so neither the legacy viewer nor the JS core comes along |
| `switch-plan.md` §5: the JS fallbacks go once the JS core is retired, not at the switch | They go before the switch                                                                              |
| #3064 (host chooses the core) and #3066 ("keep JS selectable for one release")          | Dropped, as ADR 0147 already says                                                                      |
| ADR 0020: the cells worker stays in `dist-cells/`, published as `cells-worker.js`       | Published as `doenetml-worker/index.js` (see [Bundling](#bundling))                                    |

## Summary

1. **It works without the JS core.** In a trial flip, a viewer and an editor
   both ran from `@doenet/standalone` with no JS core in the bundle
   ([Trial flip](#trial-flip)).
2. **The switch as planned so far would still ship the JS core**, by seven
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
worker. For the same reason `setExternalCoreWorkerUrl` must stop writing
`doenetWorkerUrl`. A host that sets `doenetWorkerUrl` itself has to change the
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

**A CI guard keeps it out** (PR 9). Two checks, because the cells worker itself
contains strings like `lib_doenetml_worker_bg`, so searching the output for
them gives false alarms:

- A Vite plugin in each published package's build that fails when the module
  graph reaches `doenetml-worker-javascript`, `doenetml-worker-rust`, or the
  legacy viewer.
- A check of each package's file list (`npm pack --dry-run --json`): the cells
  worker and WASM are there, `lib_doenetml_worker_bg.wasm` is not, and
  `doenetml-worker/index.js` is under 1 MB (the JS one is 8.7 MB).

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

The `0.7` branch keeps publishing it from its own workflow. Any of the three
deleted changes that 0.7 users need must be backported there.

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
  for. I recommend letting it publish, after PR 5.
- Document the alpha channel in `docs/RELEASING.md`.

### PR 3. Move the editor to an internal package

Create `packages/doenetml-editor` (`@doenet/doenetml-editor`, private), used by
both viewers. It holds what the prototype now takes from `packages/doenetml`:

- `src/EditorViewer/`, the `DoenetEditor` component from `doenetml.tsx`, and
  the utilities they use, with `viewerComponent` **required**. The legacy
  package passes `DocViewer`; the new one passes its own viewer.
- `i18n.ts`, `source-navigation.ts` and `mathjax-tab-order.ts`. The last is
  used by four prototype renderers and is missing from `switch-plan.md`'s list
  of circular imports.
- The 18 shared stylesheets, plus `DoenetML.css` and its fonts. In the trial
  the fonts were left behind and returned 404.

This removes the circular dependency, and is the change that matters most:
without it, publishing the editor means publishing the legacy viewer.

### PR 4. Take the JS core out of the prototype package

Needs PR 3.

- Give `CodeMirror` the `cellsWasmUrl` prop, read from
  `doenetGlobalConfig.doenetCellsWasmUrl`. The existing `cellsWasmUrl()` helper
  in `editor-viewer.tsx` resolves against the worker's URL, which fails when
  that is a `blob:` (a CDN page or the single-file build).
- Drop the JS worker from `vite.config.ts`, `index-inline-worker.ts` and
  `index-external-worker.ts`.
- Keep the lazy editor from `claude/cells-exit` (`editors-lazy.tsx`). It is why
  the eager bundle fits its budget.

### PR 5. Take the JS core out of headless, the PreTeXt export and VS Code

- Headless: remove the four JS options in row 5 above and the resolver WASM.
  Pass `coreFactory` for a custom core, as now.
- PreTeXt export: remove `core: "javascript"` and `index-inline-worker.ts`.
  `switch-plan.md`'s precondition is met: no test uses `failsOnCells` now.
- VS Code: remove the worker blob and `build-doenetml-worker.mjs`.
- Tests that compare the two cores import the JS factory from
  `doenetml-worker-javascript` directly.

### PR 6. Make the prototype publishable

- `package.json`: use the shared `createPackageJsonTransformer`. The
  prototype's own copy writes externals to `devDependencies`, and would publish
  `math-expressions` as `file:../math`. Publish it as a peer dependency with
  range `^3.0.0-alpha.2`, as the legacy package does.
- Add the `publish` script, a README for npm, a CHANGELOG and the `repository`
  object.
- Check whether #3999 (`react-dom` subpaths bundled), #4001 (broken `.d.ts`
  paths) and #4002 (a font inlined in `style.css`) apply to the prototype, and
  fix those that do.
- Install the packed tarball in an empty Vite app and type-check it.

### PR 7. Rename `packages/doenetml` to `packages/doenetml-legacy`

Directory only; it keeps its npm name until PR 9. Update the path references:
wireit dependencies, `publish.yml`, `validate-tag-versions.mjs`, `setup.py` in
the Python package, and the relative imports in `doenetml-worker-javascript`,
`benchmark`, `test-cypress`, `docs-nextra` and `doenetml-iframe`.

**Do not combine it with PR 9's rename.** In a test repository, moving both
directories in one merge left other branches with modify/delete conflicts in
every file whose path exists in both packages, such as `src/index.ts`. Two
merges, with `main` merged into the branch in between, merged cleanly. This
matters for `claude/cells-exit` (#4042) and for at least ten open PRs that touch
these two directories.

### PR 8. Notes for people moving from 0.7

A docs page and the changeset text. Include:

- Saved work from 0.7 doesn't load in 0.8 (#2940).
- A variant number shows different values than in 0.7 (see
  [Decisions](#decisions-needed)).
- What was removed: headless's JS options, `doenetWorkerUrl`, and the
  attributes listed in #4057 (C56, C57).

### PR 9. The switch

Needs PRs 1–7. Everything here lands together, so one revert undoes it.

1. **Packages.** `packages/doenetml-legacy` becomes `@doenet/doenetml-legacy`
   (private, no `publish` script). `packages/doenetml-prototype` moves to
   `packages/doenetml` and becomes `@doenet/doenetml`, with its version changed
   from `0.9.0-alpha1` to the group's. This must happen before Changesets sees
   it: with 0.9 in the fixed group, the whole group became `0.9.0-alpha.0` in
   my test.
2. **Prerelease mode.** Run `changeset pre enter alpha`, and set every package
   in the group to `0.8.0-alpha.0` in the same commit. Changesets numbers
   prereleases from 0; this makes the first real one `alpha.1`. I tested this:
   it gives `0.8.0-alpha.1`, then `alpha.2`, then `0.8.0` after `pre exit`. It
   belongs in this PR because dev builds would otherwise ship cells under a
   0.7.27 version.
3. **`standalone`.** Copy the cells worker (as `index.js`), its map and the
   WASM. Keep `packages/standalone` as the shipped bundle, since it has the
   version pinning, shared pool and locale handling. Delete the prototype's own
   `standalone/` build afterwards. Update the size budgets.
4. **`doenetml-iframe`.** Serve the cells files in the test server. Keep the
   pool's `index.js` default, which 0.7 bundles need.
5. **`docs-nextra`, `vscode-extension`, `test-viewer`, `test-cypress`,
   `demos`.** Remove the opt-ins. The old viewer's Cypress specs move to the
   legacy package.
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

### The release: `0.8.0-alpha.1`

1. PR 9 makes version PR #1970 recompute to `0.8.0-alpha.1`. Merge it.
2. Push the tag `v0.8.0-alpha.1` (a tag alone publishes nothing), run
   `publish.yml` by hand on it with `dry_run`, and inspect the four packages.
3. Create the GitHub Release on that tag, marked as a pre-release.
4. Check that `latest` still points at 0.7 for all four packages, and `alpha`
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
  `changeset pre exit`. The usual line change (docs root path, `latest`) is in
  `docs/RELEASING.md`.
- **Later:** a 0.7-to-0.8 converter package; removing the language server's JS
  route; retiring the JS core and legacy viewer once parity work no longer
  needs them.

## Decisions needed

| #   | Question                                                                                                      | Recommendation                                                                     |
| --- | ------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| 1   | Must the exit criteria be met before the alpha? Criterion 5 alone asks for two clean weeks of fuzzing         | No, only before stable 0.8.0. An alpha is how we find what they miss               |
| 2   | Is it fine for `dev` to become cells as soon as PR 9 merges?                                                  | Yes, with notice. The alternative is a long-lived release branch                   |
| 3   | Rename the directories, or only the npm names?                                                                | Rename. A `packages/doenetml` that isn't `@doenet/doenetml` would mislead everyone |
| 4   | Publish the Python wheel for alphas?                                                                          | Yes, so PreTeXt can test                                                           |
| 5   | Accept that variants show different values than in 0.7 (#4057)? Matching JS later would change them all again | Accept, unless courses need their existing variants kept. Decide before the alpha  |

Once agreed, #3064 can close, and #3066 and #2875 need their text updated.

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
