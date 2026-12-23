/**
 * A docs example that a core is known to fail (`../docsExamples.ts`): `ref`,
 * the issue that tracks it (`#3163`), and `reason`, one line on how it fails.
 * Its test must fail: if it passes, the test fails, so the entry is removed.
 *
 * Each core's list (`js.ts`, `cells.ts`), one JSON file per docs page
 * under `js/` and `cells/` (`./load.ts`), is keyed by `exampleKey`: the
 * example's file, relative to the docs' `content`, and a short hash of its
 * source (`reference/point.mdx#0123456789`). A test's name gives the file,
 * the line and the hash, so an entry is found from a failing test and an
 * example from an entry.
 *
 * To update the lists after the docs or a core changed, in
 * `packages/doenetml-worker-javascript`:
 *
 *     DOCS_EXAMPLES_REPORT=/tmp/docs-examples.jsonl npx vitest run src/test/docsExamples/
 *     npx vite-node scripts/update-docs-examples-known-failures.ts /tmp/docs-examples.jsonl
 *     npx prettier --write src/test/docsExamples/knownFailures
 *
 * (delete the report first: the runner appends to it). The script drops the
 * entries of examples that now pass or are no longer in the docs, keeps the
 * `ref` and `reason` of those still failing, and adds each new failure with
 * its group as its `reason` and the core's catch-all issue as its `ref`
 * (`#3163` for the cells core): give it a better one by hand where one fits.
 * A JavaScript failure gets an issue of its own.
 */
export type KnownFailure = { ref: string; reason: string };
