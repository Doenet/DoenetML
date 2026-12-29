# What the two cores show

Loads every case of `docs/principles` and `docs/tags`, and every docs-nextra
example, in the JavaScript core and the cells core, through the core-neutral
`HeadlessCore`, and compares:

- what each **shows** (the case runner's `shows`: the rendered text), after
  the load and after each of the case's steps;
- the **credit** of the document at the end;
- the **kinds** of the elements drawn (the flat DAST's element names);
- the errors and warnings reported (kept only to set aside a document that
  differs in nothing else).

A case is loaded in its first variant (or none), with its flags and the
reader's style overrides left out; a case that sets style overrides in a
step stops there. The cells core is loaded as its `HeadlessCore` loads it,
unpruned: stream 19 found a pruned load the same in everything a reader
sees (`packages/cells-core/docs/known-tip-reds.md`).

Set aside, and counted in `results.md` but not listed:

- a difference in what shows where either side shows an error box (`⟦…⟧`:
  a loud refusal of the cells core, or an error of either core);
- a difference in a document that draws at random (`<select>`, the
  `sample*` and `select*` tags, shuffles, `pretzel`, `cardSort`, `matching`,
  `parsons`, …): each core draws its own way;
- a difference only in diagnostics.

Listed in `results.md`: what shows differs (the first point, load or step,
at which it differs), a step that fails on one core, credit that differs,
kinds that differ, and documents one core does not load.

## Running

Build both cores first (`npm run build:rust -w @doenet/cells-core`, then
`npm run test:before -w @doenet/doenetml-worker-javascript`), then:

    node packages/test-cypress/parity/core-compare/run.mjs

`SHARDS=n` sets the number of vitest processes (default 3). It writes
`results.md` (committed) and `out/differences.jsonl` (each difference with
what each core shows and the document; not committed). `--classify`
reclassifies the last run's raw output without loading anything.
