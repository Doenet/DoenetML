# Rules for the cells-core streams

Every stream reads this file before it starts and follows it. The orchestrator keeps it current; if it changes, the orchestrator says so.

## Goal

Finish the cells core (`packages/cells-core`, Rust compiled to wasm) so that an alpha release can use it within days. Integration branch: `claude/cells-exit` (PR #4042). Tracking issue: #2862. Ranked failures: #4019. Decisions left to the maintainer: #4057. The switch of the app to the cells core is someone else's work: don't do any of it.

## Order of work

The maintainer's order, restated on 2026-12-31:

1. **Working documents before diagnostics.** First comes anything that makes a document render or behave wrongly: wrong or missing output, broken interaction, crashes, and refusals of things that should work. A missing, extra or misplaced diagnostic in a document that already works comes after all of it.
2. **Within that, the most common first, by #4019.** Take issues in order of the number of documents #4019 gives: the count out of the 70 priority documents first, then the count in the second set of 299. An issue that #4019 doesn't list yet, but that was found in a real course document, ranks with those that affect 1 document.
3. **Between issues with the same count** (most have 0), a silent wrong value comes before a loud refusal.

Reorder your queue by this rule, whatever order it was given in. Finish the item you are on first, unless it is diagnostic-only and barely started. Fix a crash; never mark it.

Performance comes second to parity (limit: a load no slower than 1.2 times the JavaScript core's). Performance and cost budgets may be raised, with the reason in the commit message.

## Tests

- **Never change a test in `docs/`:** the case files (`principles/*.md`, `tags/*.md`) are the spec. You may remove a `cells` marker, or re-record one to match what cells does now. If a case looks wrong, report it to the orchestrator and move on.
- **Tests and test runners outside `docs/`** (the maintainer's decision of 2026-12-31), such as `visibility.test.ts`, `events.test.ts`, `runCase.test.ts`, `inputBoxes.test.ts` and `pretext-export.test.ts`, may be corrected without asking, where the test and not the code is wrong: it contradicts a spec case or principle, or its document breaks a newer rule. Keep the change as small as possible, name the spec case or principle in the commit message, and tell the orchestrator what the test expected before and after. If you are not sure that the test is wrong, ask first.
- **Cells-internal tests** (`tests/*.rs`, `*.spec.rs`, `snapshots/*.cost`, counted guards such as `PLAN_CTX_METHODS`, performance counts, and bridge tests written for cells, such as `packages/doenetml-core/test/bridgeAsView.test.ts`) may change only for a real reason, given in the commit message with the spec case or issue.
- Never loosen, skip, disable or quarantine a test to get green.

## Behavior

- Follow the spec over the JavaScript core. Where the spec is silent, follow the JavaScript core and tell the orchestrator that a spec issue is needed.
- Before calling a diagnostic's level wrong, cite the spec case. VALUES-1.4 makes every type mix (w0203) an error.
- Add no author-visible property that the JavaScript core lacks.
- Diagnostics are made only in compile (DIAGNOSTICS-2.9). Click-time messages go to `refusedRequests`.
- Random draws don't have to match the JavaScript core's for the same seed.

## Off limits, except to a stream whose queue says otherwise

Spec cases and spec prose (`docs/principles/*.md` Status text included); math parse and display files; `packages/parser`; `animateFromSequence`; `math-expressions`. The TypeScript bridge and the prototype renderer belong to stream P1.

## Git

- Work on `claude/cells-exit`. Before each push, `git fetch origin claude/cells-exit` and rebase your unpushed commits onto it. Never force-push. This replaces any general advice to merge when a push is rejected.
- The repo's settings send `git reset --hard`, `git clean` and any force-push to a person for approval, and nobody is watching, so such a command stalls your stream until someone answers. Don't run them, and don't look for another way to discard work or rewrite a pushed branch. A fresh clone is already at the branch tip; to move forward, commit your work, then fetch and rebase.
- Push small, finished pieces often. Containers are reclaimed, and unpushed work is lost: that has already happened once.
- End commit messages with the attribution trailers your session gives you. Name no model anywhere in commits, comments or code.
- Create no PR, merge nothing, close no issue or PR, publish nothing. Don't post on GitHub: the orchestrator posts the status comments.
- **A rename from main (#5929):** `packages/doenetml` is now `packages/doenetml-legacy`; the npm name is still `@doenet/doenetml`. Once you have rebased over it, run `npm install` so that the workspace link follows, and write the new path in anything you add.

## Checks

- Before a push, run only the checks your change can affect: the cases of the pages and tags you touched, the native tests of the modules you changed, and the package tests that read them. Don't run the whole principles directory, the whole native suite or every package "to be safe". Two streams are the exception and do run everything: T in its passes, and I before each checkpoint. If you touch diagnostics, that includes the docs examples and the i18n tests (`cellsDiagnosticArgs`, `cellsDiagnosticCodes`). Always run `cargo fmt` and clippy on what you changed.
- Rebuild before trusting a failure: `@doenet/i18n` (a stale `dist` fails the i18n tests), the parser, and the wasm. See AGENTS.md on what is read from `dist/`.
- Compare a failure with the tip without your change before calling it yours or someone else's. If it is new on the tip, find the commit if that is quick, and tell the orchestrator.
- The whole native suite, when you need it: `node scripts/test-all.mjs` in `packages/cells-core` builds the 800 test files as one binary (about 12 minutes). `node scripts/test-all.mjs diagnostics:: line::` runs the named files alone.
- **Disk:** run cargo tests with `CARGO_PROFILE_DEV_DEBUG=0`. A full test build otherwise takes about 50 GB. A full disk silently voids test runs, so check `df` if results look odd. `cargo clean` is blocked by a hook; deleting files in your own checkout's `packages/cells-core/target/debug/deps` or `incremental` is fine.
- **Setup:** the container starts with no `node_modules`, no wasm target and no `wasm-pack`. AGENTS.md and `packages/cells-core/README.md` say what to build. The wasm build's download of binaryen from GitHub releases is blocked here: install the npm package `binaryen` outside the repo and put its `wasm-opt` on the PATH.

A red that isn't yours is reported only after a fresh build: pull, rebuild what the test reads (`npm run build:rust -w @doenet/cells-core` for `pkg/`, which the spec cases load, `npm run build:rust:test -w @doenet/cells-core` for the test wasm, the `dist` of the `@doenet/*` packages it imports, `@doenet/i18n` among them), and run that one test again. Two false alarms on 2026-12-31 were stale builds.

## Waiting and calls

Each tool call reads the whole context again, and that is about half of what a session costs. So (the maintainer's decision of 2026-12-31):

- Start a build or a test run that takes minutes in the background and act when you are told that it has finished. Don't look at it in between, and don't `sleep` in a loop to watch it. Go on with other work, or end your turn if there is none.
- If you must wait in the foreground, wait once, for the whole job, with a condition that ends it.
- Put commands that don't depend on each other in one call, and print only the lines you need.

## The count of planning methods

`PLAN_CTX_METHODS` in `components/mod.rs` is a limit with room since 34da334b4 (the maintainer's decision of 2026-12-31). Don't change it, and don't add a note to the comment above it: say what a method is for in the method's own comment. If the test fails, ask stream T, who raises it at a checkpoint.

## Working with the orchestrator

- Work unattended. Don't stop to ask: if something needs the maintainer's decision, report it and take the next item.
- **Join your reports** (the maintainer's decision of 2026-12-31, to lower cost): report when your queue is empty, or after about three pushes, not after each push. Report at once only a crash, lost or wrongly graded student work, a new red on the tip, a refused permission, or something the next checkpoint waits for.
- A report goes to the orchestrator (`mcp__claude-code-remote__send_message`, to the session id in your prompt) as one short message with: the commit ids, copied from `git log`; for each issue, fixed, or partly fixed and what is still open; the marker change; internal tests changed and why; the checks run and their results, failures included; anything found and not fixed.
- Report only what you checked. Say so when something was not run.
- When your queue is empty, say so and wait for the next one.
