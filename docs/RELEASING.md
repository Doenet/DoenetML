# Releasing

How DoenetML ships, how the two release lines relate, and how to open the next one.

Nothing in this repo creates a git tag or a GitHub Release. A person does, and that
is what starts a production release.

## The line model

At any time there is one **current line**, developed on `main`, and at most one
**maintenance line**, on a branch named after it.

| | current line | maintenance line |
|---|---|---|
| branch | `main` | `0.7` |
| takes | everything | patch-only backports |
| stable tag | `latest` | `0.7-stable` |
| prerelease tag | `dev`, on every green CI run; `alpha`, `beta` or `rc`, on a prerelease | `0.7-dev`, on demand only |
| VS Code extension | published | **not** published |
| PyPI `doenetml-to-pretext` | published | published |
| `@doenet/prefigure` | published from here | never |
| docs site | deployed at `/0.8/` | deployed at `/0.7/`; the site's root redirects there |

Pre-1.0, a **minor** bump is the breaking-change marker: `0.7` → `0.8` is what
`1.0` → `2.0` will be later. Breaking changes accumulate on `main` and ship
together when a line opens, rather than each opening one of its own.

The older `0.6` line still exists as a branch and holds the `legacy` dist-tag. It
is not maintained.

## What triggers a release

| event | runs | publishes |
|---|---|---|
| push to `main`, CI green | `publish.yml` → `dev-release` | `X.Y.Z-dev.<run>` under `dev` (`X.Y.Z-alpha.N.dev.<run>` while `main` is on an alpha) |
| a `dev-release` publish on `main` | `purge-jsdelivr-dev.yml` | nothing; moves jsDelivr's `@dev` URLs to that release once npm serves it |
| daily, 07:17 UTC | `vscode-prerelease.yml` | a Marketplace and Open VSX **pre-release** of `main`'s tip, versioned `X.Y.<hours since the Unix epoch>` — only when its build differs from the last one published |
| GitHub Release on `main` | `publish.yml` → `production-release` | `X.Y.Z` under `latest`, plus the stable extension on both registries |
| GitHub Release of `X.Y.Z-alpha.N` on `main` | `publish.yml` → `production-release` | `X.Y.Z-alpha.N` under `alpha`; no extension |
| GitHub Release on `0.7` | `publish.yml` → `production-release` | `0.7.Z` under `0.7-stable`; no extension |
| GitHub Release on either | `publish-doenetml-to-pretext-python.yml` | the PyPI wheel |
| `packages/prefigure/package.json` version changes on `main` | `publish-prefigure.yml` | `@doenet/prefigure` under `latest` |
| manual dispatch on `0.7` | `publish.yml` → `dev-release` | `0.7.Z-dev.<run>` under `0.7-dev` |

**Which branch's workflow file runs is not obvious, and it differs by event.**

- A **`release`** event runs the workflow file **from the tagged commit**. This is
  why the `0.7` branch can own its own `publish.yml` and have it be what executes
  for a `v0.7.x` tag. (Confirmed on real runs: a `release`-triggered run reports
  `head_branch` as the tag name and `head_sha` as the tagged commit.)
- A **`workflow_run`** event always runs the workflow file from the **default
  branch**, whatever branch the triggering run was on. This is why the maintenance
  line's dev channel is dispatch-only: a `workflow_run` copy on that branch could
  never be the thing that executes.

## npm dist-tags

`latest` and `dev` always belong to the **current** line. A maintenance line gets
qualified tags. When a new line opens, `latest`/`dev` move to it and the outgoing
line takes its own pair.

**npm refuses any dist-tag name that parses as a semver range.** `0.7`, `v0.7` and
`0.7.x` are all ranges (`semver.validRange("0.7")` is `>=0.7.0 <0.8.0`), so none of
them can ever be a dist-tag. That is why the maintenance tags carry a suffix:
`0.7-stable`, `0.7-dev`.

### How consumers should pin

Tell people to pin with a **semver range**, not a dist-tag:

```
https://cdn.jsdelivr.net/npm/@doenet/standalone@0.7/doenet-standalone.js
```

npm and jsDelivr both resolve `@0.7` to the newest 0.7.x. It works for any line,
needs no dist-tag, and is what `doenetmlVersion="0.7"` generates in
`@doenet/doenetml-iframe`. The dist-tags exist for the release machinery — so a
publish can never fall through to `latest` — and to name prerelease channels,
which ranges cannot address.

Every floating form is its own CDN cache entry with a 12-hour TTL, so a release
must purge each one it wants fresh. `purge-jsdelivr.sh <dist-tag> [version]
[extra-spec…]` waits on the registry dist-tag and then purges the tag plus each
extra spec; `production-release` derives the line from the version it is
publishing and passes it. A **prerelease** version gets its own dist-tag alone
(`alpha`) — no semver range matches a prerelease, so no range URL tracks one.

On `main`, `dev-release` does not purge in its own job. It starts
`purge-jsdelivr-dev.yml` with the version it published and finishes. That
workflow waits up to three hours for npm to serve the version under `dev`,
because @doenet/standalone has taken well over an hour to appear on npm after a
dev publish. Starting a run cancels any run still in progress on the same
branch, whatever version either is for, so a newer dev release replaces the
purge for an older one. If a run gives up and no newer one is in progress, run
it again from the Actions tab with the version npm now serves under `dev`
(`npm view @doenet/standalone dist-tags.dev`).

## Cutting a stable release

1. Merge the open **"chore: version packages"** PR. That is what applies the
   accumulated changesets, bumps the six fixed-group manifests and writes the
   CHANGELOGs.
2. Create a **GitHub Release** tagged `vX.Y.Z` on that merge commit, targeting the
   right branch. Nothing automates this. Choose **Latest** for a release of the
   newest line that has shipped a stable release, and **None** for any older line.
   So `v0.7.x` releases get Latest until 0.8.0 ships, and None from then on.
   This radio button only sets what the repo's Releases page shows as latest.
   It is independent of the npm dist-tags, and the release workflows ignore it.
3. Watch `publish.yml` → `production-release`. It is gated on the `production`
   environment, so it waits for an approval; the step clock starts when the step
   starts, not when the job is queued, so a slow approval does not eat a timeout.

4. **Record the release for the snapshot check**, in a PR, before any other
   change to the cells core lands. A student's stored work has to restore under
   every later patch of this minor release ([ADR 0148](../packages/cells-core/docs/adr/0148-a-snapshot-restores-under-every-patch-of-its-minor-release.md)),
   and the core's tests check that against this record. With no uncommitted
   changes, on the release's commit, run in `packages/cells-core`:

   ```bash
   RELEASE_BASELINE=1 cargo test -p cells-core --test release_contract
   ```

   then format and commit `crates/cells-core/tests/release-baseline.json`
   (`npx prettier --write`). Its `release`
   must be the version just released, with no `.dirty`. A patch release's tests
   fail while the record is of an earlier minor release.

Guards that run before anything is published, and what they mean if they fail:

| guard | means |
|---|---|
| `verify-ci.mjs` | CI has not succeeded for that exact commit. It waits out a run still in progress, so a genuine failure here is a red or absent CI run. |
| `validate-tag-versions.mjs` | the tag does not match all **six** manifests (four npm packages plus both VS Code manifests) |
| "tag commit is on `<branch>`" | the tag was cut from somewhere that branch cannot reach |

## Cutting a prerelease

An alpha, beta or release candidate of the next version, such as `0.8.0-alpha.1`.
The steps are those of a stable release, with these differences:

1. **Put Changesets in prerelease mode first**, in a PR. In one commit:
   - run `npx changeset pre enter alpha`;
   - set every package of the fixed group to `X.Y.0-alpha.0`;
   - run `npm install --package-lock-only`.

   Changesets numbers prereleases from 0, so the version PR then makes
   `alpha.1`, and `alpha.2` after that release.
2. **Mark the GitHub Release as a pre-release.**
3. **The dist-tag comes from the version.** `release-channel.mjs` turns
   `0.8.0-alpha.1` into `alpha`, and accepts only `alpha`, `beta` and `rc`.
   `latest` doesn't move.
4. **The VS Code extension isn't published**, because the Marketplace accepts only
   `X.Y.Z`. Open VSX is kept the same. The daily pre-release already ships `main`
   to both.
5. **The PyPI wheel is published**, as `0.8.0a1`. `pip` skips it unless asked for
   a prerelease.

Tell testers to pin the exact version. `@0.8` matches no prerelease, and
`^0.8.0-alpha.1` also matches dev builds.

In prerelease mode `changeset version` reads the version of every workspace
package, private ones included, and crashes on one that isn't a version, such as
`*` ("Cannot read properties of null (reading 'prerelease')"). A package that
needs no version of its own takes `0.0.0`.

### Leaving prerelease mode

1. In one PR, run `npx changeset pre exit` and empty the `ignore` list in
   `.changeset/config.json`.
2. Check that the version PR makes the stable `X.Y.0` and doesn't touch
   `packages/prefigure`, and merge it.
3. Put `@doenet/prefigure` back in `ignore`.

The `ignore` step works around a bug in Changesets 2: on leaving prerelease mode
it gives a patch release to every package it otherwise skips. An ignored
`@doenet/prefigure` would go up a version, and `publish-prefigure.yml` publishes
any new version that reaches `main`. A package with no version at all would get
`null`, so give each one a version. Changesets 3 has the fix
(`@changesets/assemble-release-plan` 7.0.0).

## Backporting to the maintenance line

**Upstream-first, always.** Land the fix on `main`, then cherry-pick to `0.7`.
Never fix on the maintenance line and merge forward — that is how a bug gets fixed
in 0.7 and regresses in the current line. The only exception is a fix that
genuinely does not apply to `main`.

**What qualifies:** crashes, data loss or corruption, security issues, and
regressions that break live course content. Not features, not refactors, not
performance work.

**How:**

1. Label the `main` PR `backport-0.7`.
2. After it merges, `git cherry-pick -x <sha>` onto a branch off `0.7` and open a
   PR **into `0.7`**. `-x` records the source SHA, which makes "is this in 0.7?"
   answerable with `git log --grep`.
3. The cherry-pick brings the original `.changeset/*.md` with it. **Its bump type
   is the one part that stops being true on the way across** — a `minor` on `main`
   must become `patch` here. CI enforces this (`check-changeset-bumps.mjs`); a
   `minor` on the maintenance line would compute the next line's version and
   collide with `main`.

   A fix to `@doenet/v06-to-v07` has no changeset on `main`, which doesn't publish
   it. Write one in the backport PR.
4. Merge, let the `changeset-release/0.7` version PR accumulate, and release when
   there is enough to warrant one.

**Backport the docs with the fix.** The maintenance line's docs are published
from the `0.7` branch (see [The docs site](#the-docs-site)), so a backport that
changes documented behaviour brings its edit to `packages/docs-nextra` with it.
If the `main` PR's docs edit does not apply to 0.7's pages, write the 0.7
version in the backport PR.

## Opening a new line

When `main` accumulates breaking changes and you decide to ship them:

1. **Release the current line one last time** from `main`, the ordinary way.
2. **Cut the maintenance branch** from `main` at that point — not from the release
   tag, if `main` has moved on only in ways that do not ship (release plumbing,
   CI). Cutting from `main` lets the branch inherit those fixes instead of needing
   cherry-picks. Name it for the line (`0.8`), with **no slash**: `ci.yml`'s
   `pull_request: branches: ["*"]` glob does not match `/`, so **no pull request
   into a branch named `release/0.8` would run CI** and every backport would land
   unreviewed by it. Pushes to the branch would still be covered, since the
   `push:` list names it literally — which is exactly what makes the gap easy to
   miss.
3. **Protect the branch** like `main`.
4. **Add the branch to the `production` environment's deployment branch policy**
   (Settings → Environments → production → Deployment branches). The policy is a
   list of refs allowed to deploy, and a new branch is not on it. Without this,
   a `workflow_dispatch` production run from the branch is **rejected before any
   step runs** — the job reports `failure` with zero steps, so there is no job
   log to read. The reason is an annotation on the run summary page: *Branch
   "0.8" is not allowed to deploy to production due to environment protection
   rules.* Look there first; a stepless failure is not an unexplained one.

   Real releases are unaffected either way: a `release` event runs on
   `refs/tags/vX.Y.Z`, which the policy's `v*` tag entry already matches. So this
   only costs you the ability to rehearse, which is exactly when you want it.
5. **Apply the branch-local changes** (below) in a PR into the new branch.
6. **Land the `minor` on `main`.** Usually this rides along with the first breaking
   PR rather than being its own changeset.
7. **Point `main`'s software and docs at the next line.** In the same PR as
   the `minor`, so that nothing built from `main` links to the line it has
   left:
   - `DEFAULT_DOCS_URL` in `packages/doenetml-editor/src/EditorViewer/EditorViewer.tsx`
     becomes the next line's path (`https://docs.doenet.org/0.9`), which is
     where context help and diagnostics link. The new branch keeps its own
     (`…/0.8`).
   - In `gh-pages-docs.yml`: add a `build` matrix entry for the new branch at
     its line's path (`/0.8`), move `main`'s entry to the next path (`/0.9`),
     list every version in `DOCS_VERSIONS`, and update the deploy job's
     downloads, trims, `--alias` and checks to match. Once the new line's first
     stable release is out, point `ROOT_VERSION_PATH` at it and drop
     `prerelease` from its entry (see [The docs site](#the-docs-site)).
   - Give the new branch the `trigger-docs-deploy.yml` from the old one, with
     its branch name.
8. **Retire the oldest line** — stop backporting, say so, and drop its branch
   from the `production` environment's policy, so the list added to in step 4
   does not accumulate branches nobody releases from.

### The version collision, which is easy to miss

Between cutting the branch and landing the `minor` on `main`, **both lines compute
the same next version**. If both publish it, the second gets npm's "cannot publish
over" refusal — which `npm-publish-with-retry.mjs` treats as already-published and
reports as **success**, then points its dist-tag at whichever tree landed first. A
maintenance-line tag would end up serving `main`'s code, with a green step.

So: **do not cut a release from `main` between the branch cut and the `minor`
landing.** The window closes for good once `main` is on the new line's numbers.

### What a maintenance branch changes

These live only on the maintenance branch. They are never merged back, and a
cherry-picked backport touches none of them, so the lines do not contend.

- **Each of the npm line packages pins `--tag <line>-stable`** in its
  `publish` script, and a parallel `publish:dev` pins `<line>-dev`; the root
  `publish:dev` fans out to all of them (on `0.7` that
  includes `@doenet/v06-to-v07`, which `main` no longer publishes). This is the primary guard: a bare
  `npm publish` applies `latest`, so without it a backport could move `latest`
  from a laptop as easily as from CI.
- **`packages/prefigure`'s `publish` script is replaced by a refusal** that
  prints why and exits 1, rather than being pinned. The line never raises
  prefigure, so there is no maintenance-line version to tag — the script route
  is closed instead of redirected.
- `.changeset/config.json` → `"baseBranch": "<line>"`.
- `ci.yml` → `push: branches: ["<line>"]`, plus the patch-only changeset guard.
- `changesets-version-pr.yml` → pushes on that branch; its concurrency group must
  be keyed on `github.ref` or a push to one branch cancels the other's version PR.
- `publish.yml` → no `workflow_run` trigger, no VS Code extension jobs or steps,
  the branch's own name in the "tag commit is on" guard, and its own dist-tags.
  The dev build also drops the `VITE_PREFIGURE_MODULE_URL: …@latest` override,
  which would otherwise pull a current-line prefigure into an old-line bundle.
- `purge-jsdelivr-dev.yml` → `<line>-dev` in place of `dev`. The dev purge's
  dist-tag lives here, not in `publish.yml`.
- `publish-doenetml-to-pretext-python.yml` → the branch's name in its guard.
- `publish-prefigure.yml` → **deleted**. Nothing on the line releases prefigure,
  and a dispatch of it here starts from the wrong footing: the job's condition
  begins `github.event_name == 'workflow_dispatch' ||`, which skips the
  `check-version-changed` job (and with it the comparison against `main`'s
  prefigure version) entirely, and its `npm_tag` input defaults to `latest`. Its
  "Verify target still matches main" step would still stop the run — on the
  dispatch path that step requires `HEAD` to be reachable from `origin/main`,
  which a maintenance-branch commit is not — so deleting the file removes a
  confusing button rather than the only thing standing in the way.
- `vscode-prerelease.yml` → **deleted**. The line publishes no extension, and the
  workflow always builds and publishes `main`'s tip, whichever branch runs it.
- `gh-pages-docs.yml` → **deleted**. The site is deployed by `main`'s copy of
  the workflow, which builds this branch's docs too; this branch's copy would
  deploy its docs alone, replacing the whole site.
- `trigger-docs-deploy.yml` → **added**. A push here that touches what the docs
  build from dispatches `main`'s `gh-pages-docs.yml`, which rebuilds the site.
- `packages/docs-nextra`: examples load the line's own engine
  (`doenetmlVersion: "<line>"`, not `"dev"`), and "Edit this page" links point
  at the branch.
- `DEFAULT_DOCS_URL` in `packages/doenetml-editor/src/EditorViewer/EditorViewer.tsx`
  names the line's own docs path (`https://docs.doenet.org/<line>`).
- The branch also carries its own copies of `AGENTS.md`, this repo's changesets
  skill and `packages/vscode-extension/README.md`, each amended to say what is
  different here. Read those on the branch rather than `main`'s.
- The VS Code manifests stay in the changesets `fixed` group even though nothing
  publishes them, because `validate-tag-versions.mjs` requires them to match
  the tag.

## Things that surprise people

- **`npm run publish -- --tag X` from the repo root does not put `--tag X` in the
  package script's argv.** `npm run` appends the arguments to the script's command
  line, and the root `publish` script *is* an `npm run` — so the inner npm consumes
  `--tag X` as configuration instead of passing it on, and it arrives as
  `npm_config_tag`. (Run directly in a package, where the script is not itself an
  npm command, the same flag does land in argv and `npm_config_tag` is unset.)
  `getExplicitPublishTag` in `npm-publish-with-retry.mjs` reads the environment
  only as a starting value and lets an explicit argv `--tag` override it — so a
  script that pins a tag wins over the flag you thought you passed through the
  root. Give each channel its own script instead. Relatedly, npm omits
  `npm_config_tag` entirely when the value equals its own default, so `--tag latest`
  is indistinguishable from passing nothing.
- **The VS Code Marketplace and Open VSX carry two independent streams**, stable
  and pre-release, each ascending on its own. The *stable* stream is why an old
  line cannot publish the extension after a newer line has: the version would be
  lower. Until the newer line's first stable release, though, an old-line version
  is still ascending and would be accepted.
- **npm will not imply `latest`** when a published version is higher than *or equal
  to* the one being sent (`semver.gte`, not `gt`), and refuses outright to publish
  over a version already on the registry. Both are useful backstops, but neither
  is a substitute for pinning the tag.
- **`@doenet/prefigure` versions independently** of everything else and is pinned
  by exact CDN URL in `packages/utils/src/prefigure/runtime/prefigureConfig.ts`.
  A line that needs a newer one bumps the pin to a version already published from
  `main`; it never mints a prefigure release of its own.
- **A release adds nothing for anyone to regenerate.** The docs know which
  release each schema element, attribute, property and enumerated attribute
  value first appeared in, but that index is derived at docs build time by
  reading the committed schema at every release tag — so cutting a tag is the
  only action needed, with nothing to regenerate or commit afterwards. Note when
  it becomes visible, though: the Pages deploy runs on pushes (see
  [The docs site](#the-docs-site)), and the tag is cut in step 2, *after* the
  version PR merges in step 1 — so the deploy that merge triggered predates the
  tag. The new release reaches the docs on the next deploy (a push to `main` or
  `0.7`), or right away by running the Pages workflow manually from the Actions
  tab. To see what a release changed, run
  `npm run report:schema-changes -w packages/docs-nextra -- <version>`.

## The docs site

docs.doenet.org serves one build of the docs per line, each at a path named
for the line. The versioned URLs are the canonical ones:

| path | built from | examples run | notes |
|---|---|---|---|
| `/0.7/` | the `0.7` branch | `doenetmlVersion="0.7"`, the newest 0.7.x | |
| `/0.8/` | `main` | the `dev` dist-tag | a banner says it is unreleased; marked `noindex` for search engines |
| `/demos/` | `main` | | |
| `/` | — | | redirects to the current release: `/reference/math` → `/0.7/reference/math` |
| `/dev/` | — | | redirects to `/0.8/`, where `main` was served at first |

Each line of DoenetML links to its own path: context help and diagnostics
build their links from `DEFAULT_DOCS_URL` in
`packages/doenetml-editor/src/EditorViewer/EditorViewer.tsx` (a host can override it
with the `docsURL` prop). So a 0.7 install keeps landing on the 0.7 docs after
0.8 is released, while links to the root follow whichever line is current.
0.7 releases from before the `0.7` branch had its own `DEFAULT_DOCS_URL`
(0.7.29 and earlier) link to the root.

`gh-pages-docs.yml` on `main` builds every version (one `build` matrix entry
each) and deploys them as one Pages artifact, since each Pages deploy replaces
the whole site. `DOCS_VERSIONS` in its `env` lists every version for the
switcher in each site's navbar; `packages/docs-nextra/docs-versions.mjs` reads
it on both branches, and each build's base path comes from `DOCS_BASE_PATH`.
CI and local builds set neither, and build an unversioned site at the root
with no switcher. GitHub Pages has no server-side redirects, so the deploy
writes them as pages: `packages/docs-nextra/scripts/write-redirects.mjs` adds a
small page at the root (and under `/dev/`) for every page of the version it
redirects to, which sends the reader on with the query and hash kept, and the
site's `404.html`.

It runs on a push to `main`, and on a push to `0.7` (other than changesets and
changelogs) through that branch's `trigger-docs-deploy.yml`, which dispatches
it on `main`: a workflow started by a push to `0.7` would run `0.7`'s copy of
the file, and the `github-pages` environment should accept deploys only from
`main`. The 0.7 build is cached by its commit, so a push to `main` normally
rebuilds only `main`'s docs.

Consequences worth knowing:

- **A page that exists in one version only** (a component added on `main`)
  is a 404 in the other. The version switcher checks first and goes to the
  other version's home page instead. The site's 404 page, which GitHub Pages
  most likely serves for a missing path under any version (it documents a
  custom 404 page only at the root of a site), says which version lacks the
  page and links to the same page in the versions that have it. A root path
  the release has no page for, such as `/reference/col`, goes through the 404
  page to the release (`/0.7/reference/col`), and from there to that message.
- **The schema badges come from `main` only.** "In development" badges mark
  schema items in no release, on `/0.8/`. The 0.7 branch has no schema
  history and shows no badges.

## Where things are

| | |
|---|---|
| release workflow | `.github/workflows/publish.yml` |
| CI gate | `.github/scripts/verify-ci.mjs` |
| dist-tag for a version | `.github/scripts/release-channel.mjs` |
| tag/version check | `.github/scripts/validate-tag-versions.mjs` |
| publish wrapper | `.github/scripts/npm-publish-with-retry.mjs` |
| CDN purge | `.github/scripts/purge-jsdelivr.sh`, `jsdelivr-purge-lib.sh`; for dev releases, `.github/workflows/purge-jsdelivr-dev.yml` |
| changeset rules | [`.claude/skills/changesets/SKILL.md`](../.claude/skills/changesets/SKILL.md) |
