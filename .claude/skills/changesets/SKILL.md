---
name: changesets
description: Rules for creating and editing changeset files in .changeset/ — which @doenet/* packages to list, packages that must never appear, one-directional propagation, the private-flag trap, and changeset file format. Use whenever adding or editing a .changeset/*.md file.
---

# Changesets Skill

Use this skill when **creating or editing files in `.changeset/`** (typically `.changeset/<some-name>.md`). It covers which `@doenet/*` packages a changeset should list, how version propagation works, and which packages must never appear.

Configuration lives in `.changeset/config.json`. The version-packages PR (`changeset-release/main` branch) is maintained by `.github/workflows/changesets-version-pr.yml`; npm publication is handled separately by `.github/workflows/publish.yml`.

## Fixed Group (synchronized versioning)

Six packages version together:

- `@doenet/doenetml`
- `@doenet/standalone`
- `@doenet/doenetml-iframe`
- `@doenet/doenetml-headless`
- `@doenet/vscode-extension`
- `doenet-vscode-extension`

Bump any one of these and Changesets bumps all six. Listing or omitting a fixed-group member only controls which package's CHANGELOG the entry lands in — not whether it gets a version bump.

## Independent Versioning

`@doenet/prefigure` is published but **never listed in any changeset**. Its npm
version is manually pinned to match the bundled `prefig` Python wheel version
(e.g. `0.6.7`) so consumers can see which upstream Python runtime they are
running. It lives in the `ignore` list in `.changeset/config.json`. When
bumping the prefig wheel, update `packages/prefigure/package.json` directly
following the instructions in `packages/prefigure/README.md`.

## Never Versioned

Most `@doenet/*` packages are **internal**: the source of most of them is bundled into `@doenet/doenetml`, so a change to one of those rides out under `@doenet/doenetml`'s version. **Never list an internal package in a changeset** — not even when the files that changed are its own.

Rather than enumerate them — the list grows — invert it. **Exactly six packages are published from `main`**, and every other `@doenet/*` package is internal:

- `@doenet/doenetml`
- `@doenet/standalone`
- `@doenet/doenetml-iframe`
- `@doenet/doenetml-headless` (bundles the cells core to run it in Node)
- `@doenet/vscode-extension` / `doenet-vscode-extension`
- `@doenet/prefigure` (published, but never listed in a changeset — see above)

So `@doenet/i18n`, `@doenet/utils`, `@doenet/parser`, `@doenet/ui-components`, `@doenet/static-assets`, `@doenet/lsp-tools`, `@doenet/lsp`, `@doenet/codemirror`, `@doenet/virtual-keyboard`, `@doenet/doenetml-worker`, `@doenet/doenetml-worker-javascript`, `@doenet/debug-hooks` and the rest never appear in a changeset. A change to any that `@doenet/doenetml` bundles is a change to `@doenet/doenetml` — and, when it is a change to what the core computes (credit, diagnostics, saved state), to `@doenet/doenetml-headless` as well, which bundles the cells core; list it when its users would notice. A change to the JavaScript core alone does not reach it.

Don't infer "never published" from `"private": true` alone, and don't infer "published" from its absence. Most packages in this repo — including every published npm one (`@doenet/doenetml`, `@doenet/standalone`, `@doenet/doenetml-iframe`, `@doenet/doenetml-headless`, `@doenet/prefigure`) — carry `"private": true` at the root and are published anyway, because their Vite build runs `scripts/transform-package-json.ts` to emit a `dist/package.json` with no `private` flag at all.

**The reliable signal** is where the package is published from. It appears in the publish targets in `.github/workflows/publish.yml` (`npm run build -w packages/doenetml-legacy -w packages/standalone -w packages/doenetml-iframe -w packages/doenetml-headless`, plus `@doenet/vscode-extension`, which publishes `doenet-vscode-extension`), or has a publish workflow of its own (`publish-prefigure.yml`).

`publish-doenetml-to-pretext-python.yml` is the exception. It publishes a Python wheel to PyPI, versioned from `@doenet/doenetml`, so `doenetml-to-pretext-python` is never listed.

A build step isn't a signal. Every published npm package's `vite.config.ts` runs `scripts/transform-package-json.ts`, but so do those of `@doenet/v06-to-v07`, which `main` no longer publishes, and `@doenet/doenetml-prototype`, which nothing publishes yet.

Check the workflows before adding an unfamiliar package to a changeset — the enumeration above is a convenience, and new packages land as internal by default.

`@doenet/v06-to-v07` is no longer published from `main` and is not in the group. The `0.7` branch still publishes it, so a converter fix needs a changeset only there. Nothing on `main` bundles it, so don't list `@doenet/doenetml` for one either.

## Which packages to list

Propagation is **one-directional — forward to consumers that re-bundle or re-render the change, never back to dependencies of the changed package.** Include a package iff:

1. Its own source changed in this branch (and the package is published), OR
2. It bundles, re-exports, or embeds the changed source, and the change is something that package's users will notice. Example: a change in `packages/doenetml-legacy/src` is visible to `@doenet/standalone` (bundles `@doenet/doenetml`), `@doenet/doenetml-iframe` (bundles `@doenet/standalone`), and `@doenet/vscode-extension` / `doenet-vscode-extension` (embed the editor) — list those alongside `@doenet/doenetml`. Look at recent changesets in the same area for the conventional set.

### The doenetml → standalone → doenetml-iframe chain (always propagate)

`@doenet/standalone` incorporates all of `@doenet/doenetml`, and `@doenet/doenetml-iframe` users see `@doenet/standalone` as the product. So any change that lands in one of these flows forward down the chain — never list an upstream member without its downstream consumers:

- A changeset listing **`@doenet/doenetml`** must also list **`@doenet/standalone`** and **`@doenet/doenetml-iframe`**.
- A changeset listing **`@doenet/standalone`** must also list **`@doenet/doenetml-iframe`**.

This applies whether the change is to `packages/doenetml-legacy/src` directly or to something `@doenet/doenetml` bundles — if it surfaces in `@doenet/doenetml`, it surfaces in `@doenet/standalone` and `@doenet/doenetml-iframe` too.

Do **not** include a package just because the changed code imports from it. `@doenet/doenetml` depends on `@doenet/lsp-tools` and `@doenet/static-assets`, which makes them tempting to add to an editor changeset — but they're covered by the rule above: never listed.

Fixed-group members all version together regardless of whether they're listed, but listing controls which package's CHANGELOG the entry lands in — list a fixed-group member only when its users would care to read the entry. For example, a change only to the editor skips `@doenet/doenetml-headless`, even though it versions along with the group.

## Bump type

**Default to `patch`** — even for new API or larger-feeling changes.

Use `minor` only to **open a new release line**. While the repo is < 1.0 a minor bump is the breaking-change marker: `0.7` → `0.8` is what `1.0` → `2.0` will be later. The first backward-incompatible change after a stable release carries the `minor`; every further breaking change in the same unreleased cycle stays `patch`, because they all ship in the line that first one opened. That is what keeps breaking changes batched into a line instead of each spawning one of its own — and it matters, because each line that opens is a line someone has to maintain.

Say so in the body when a change is breaking, whatever the bump type. `minor` marks the release; the body is what tells a reader which change did it.

Never use `major` before 1.0.

**On a maintenance branch, `patch` is the only bump allowed**, and CI enforces it (`.github/scripts/check-changeset-bumps.mjs` on that branch). This is a cherry-pick hazard rather than an authoring one: a backport brings the original changeset file with it, and the bump type is the one part that stops being true on the way across. A `minor` there would compute the *next* line's version from the wrong branch and collide with `main`. See [`docs/RELEASING.md`](../../../docs/RELEASING.md) for the backport flow.

## File format

Each changeset is a Markdown file in `.changeset/` with YAML frontmatter listing the packages and bump types, followed by the body text that goes into the CHANGELOG:

```markdown
---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Editor: <one-line summary of the user-visible change>.

<Optional longer prose: why, what changed, edge cases.>

Closes #1234.
```

Filename is conventionally a short kebab-case slug of the change (e.g. `context-help-array-index-aliases.md`).
