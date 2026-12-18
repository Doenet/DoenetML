# Exit criteria: when the cells core replaces the JavaScript core in 0.8

Draft for review (#2879). Each criterion is checkable on evidence, so #2862 can be
closed on evidence. A criterion is met when its check is green on `main`.

## 1. The specification holds (the gate)

The cross-core specification cases are the primary measure: the `yaml case` blocks
in `docs/principles/*.md` and `docs/tags/*.md`, run on both cores by
`packages/doenetml-worker-javascript/src/test/principles/cases.test.ts`.

- **Every case passes on the cells core**, or carries a `cells` expected-failure
  marker whose `ref` is an **accepted divergence**: an ADR or a recorded maintainer
  decision saying the cells core behaves differently on purpose. A marker whose `ref`
  is a bug or a to-do issue does not count.
- **The case set covers every author-facing tag** in the 0.8 schema: each tag has a
  `docs/tags` page with cases, or is listed as removed in 0.8.
- **Divergences are listed in one place,** each with its reason, and the maintainer
  has reviewed the list.

*Today (main 1f7646d47):* about 1,000 cases; 515 `cells` markers, almost all citing
to-do issues (#3163, #3075, #3292, …), not accepted divergences.

*Check:* a script counting markers by kind, with CI failing if a to-do marker is
added once the count reaches zero.

## 2. Nothing an author can write is silently missing

- **Tags:** every author-facing tag in the 0.8 schema is supported, or listed as
  removed in 0.8 with a reason (#2865, #2980), in [removed-in-0.8.md](removed-in-0.8.md).
- **Properties and attributes:** the property/attribute probe (#2981) reports no
  unexplained gap. Each schema property and attribute of a supported tag exists in
  the cells core with the same meaning, or is an accepted divergence from (1).
- **Docs examples:** every example in docs-nextra loads on the cells core with no
  error box that the JS core doesn't also show (the docs-examples test group,
  run on cells).

## 3. Every consumer runs on the cells core through the core API

ADR 0120's migration is complete except retiring the JS core:

- the viewer (the prototype viewer as the product viewer, #2868), including every
  host capability doenet.org uses today (#2918);
- headless grading, PreTeXt export and printing, and the language server;
- the docs site and the editor (`DoenetEditor` equivalent, #2919).

*Check:* the viewer's Cypress specs pass on the cells core (#2933, #2934), and each
consumer has one test that loads a real document through the API.

## 4. Students' work is safe

- State saved by the cells core reloads to the same document state, on every case
  and docs example (a save/reload round trip in the case runner).
- **Clean slate (decided 2026-12-16):** state saved by the JS core is not loaded by
  the cells core. No migration and no compatibility layer.

## 5. No known crash from author input

- No open `bug` issue that crashes the core from author input.
- The nightly fuzzer has run clean for two weeks.

## 6. Not worse for students than the JS core

Kept deliberately coarse while the performance stream is paused: on the
real-document corpus (`packages/benchmark`), the cells viewer is no slower than the
JS viewer to first render and to respond to a keystroke or a drag, and the page stays
within its bundle budget. Finer budgets can come later.

## Not criteria

- **The ported JS test suite (#2864).** The specification cases replace it as the
  measure of behaviour. Ported tests are useful as regression tests where they cover
  something the cases don't, but their pass rate is not a gate (decided 2026-12-16).
- **Matching the JS core's quirks.** Where the JS core behaves in a way the
  principles don't want, the cells core follows the principles and the case records
  it.
- **0.7 content.** The cells core does not run 0.7 documents (#2862).
