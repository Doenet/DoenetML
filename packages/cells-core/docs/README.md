# The cells core's docs

This folder holds the cells core's decision records, guides, plans and
reports. Start with `../ARCHITECTURE.md` (the map) and `../GLOSSARY.md`
(the vocabulary). The table below says what each page here is for and
whether it is current.

**Status** says how to read a page:

- _current_ pages describe the core as it is, and are kept up to date;
- _generated_ pages are rewritten by a script, so edit the script instead;
- _done_ plans and _historical_ reports describe the core when they were
  written, and are kept as records. Where they disagree with the code or
  an ADR, the code and the ADR win.

## Decisions and guides

| Page               | Status  | What it is                                                                                                                                                                                                   |
| ------------------ | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [`adr/`](adr/)     | current | Architecture decision records, one per decision, by number. Each ADR's own status line says whether it is proposed, accepted or amended.                                                                     |
| [`guide/`](guide/) | current | The contributor guide, also published as the crate's rustdoc (`npm run doc`, the `_guide` module): drawing a document, adding a component type, changing the compile, and what happens in common situations. |

## Reports and plans

| Page                                                                         | Status     | What it is                                                                                                                                                                |
| ---------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`load-cost.md`](load-cost.md)                                               | current    | What a load costs, and how that cost changed as the compile took on more work. Updated when a change to the compile or the build is measured.                             |
| [`size-limits.md`](size-limits.md)                                           | current    | The sizes the core caps that an author or a reader can reach, and what a document past one does. Updated with a limit.                                                    |
| [`principles-alignment.md`](principles-alignment.md)                         | historical | A review of the core against the DoenetML principles (`docs/principles/` at the repository root), probed on the branch the core was developed on before it joined `main`. |
| [`math-expressions-requests.md`](math-expressions-requests.md)               | current    | Where the math-expressions engine differs from what DoenetML needs, and the workarounds in `sym/workarounds.rs`.                                                          |
| [`capabilities.md`](capabilities.md)                                         | generated  | What the engine's code is for, and which tests use each capability. Run `npm run coverage`; edit `scripts/capabilities.mjs`.                                              |
| [`property-probe.md`](property-probe.md)                                     | generated  | Which of the schema's public properties and attributes the core has on the tags both cores have (#2866). Run `npm run probe`; edit `crates/cells-bench/src/bin/probe.rs`. |
| [`rare-code.md`](rare-code.md)                                               | generated  | Which lines of the core few tests reach. Run `npm run coverage`.                                                                                                          |
| [`tick-design-decisions.md`](tick-design-decisions.md)                       | historical | Why the tick is fast: eleven design decisions, each measured against an alternative (2026-10-19).                                                                         |
| [`operators-data-vs-code.md`](operators-data-vs-code.md)                     | historical | Whether operators should be interpreted as data or called as code, measured natively and in wasm. Revisits the tick report's decision #2.                                 |
| [`composed-inverses.md`](composed-inverses.md)                               | historical | How far composed inverses can replace the other cores' handwritten ones. Led to ADR 0026.                                                                                 |
| [`rebuild-cycles-survey.md`](rebuild-cycles-survey.md)                       | historical | Which constructs could make a dependency cycle appear only after a rebuild (2026-10-16, after ADR 0012).                                                                  |
| [`seeded-selections-over-constants.md`](seeded-selections-over-constants.md) | historical | What changes if a select may read references. Led to ADR 0037, which supersedes it.                                                                                       |
| [`machinery-context.md`](machinery-context.md)                               | historical | A spike for ADR 0038: how much context the planning machinery would need if it moved to the components (2026-11-09).                                                      |
| [`list-plan.md`](list-plan.md)                                               | done       | The plan for one `<list>` tag for every list (D46 part 1, D79 to D85).                                                                                                    |
| [`math-entries-plan.md`](math-entries-plan.md)                               | done       | The plan for a `<math>` written as a tuple holding its entries (ADR 0076, step 8).                                                                                        |
| [`rustdoc-organization-plan.md`](rustdoc-organization-plan.md)               | done       | The plan that organized the crate's modules and rustdoc. Its lasting rules are in `../ARCHITECTURE.md`, "Keeping the shape".                                              |
