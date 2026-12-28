# PreFigure oracle (#2925)

Compares the JS core's `prefigureXML` (and its PreFigure warnings) with what
`graphToPrefigure` (`@doenet/utils/prefigure`, `cells/`) makes of the cells
core's view of the same DoenetML. It is a measurement, not a test: it writes a
report and passes. It is not part of `npm test`; it has its own configs.

## Corpus

1. The DoenetML that the JS core's PreFigure tests load
   (`src/test/prefigure/*.test.ts`, except the live validation), graphs,
   charts and fields alike. Each line records its test file, the summary's
   `families` split.
   `record.config.ts` runs those tests unchanged, with `record.setup.ts`
   wrapping `createTestCore` to append each DoenetML, with its theme, to
   `$PREFIGURE_ORACLE_CORPUS`:

    ```sh
    PREFIGURE_ORACLE_CORPUS=/tmp/corpus.jsonl \
      npx vitest run --config src/test/prefigure-oracle/record.config.ts
    ```

2. Every docs example that holds a `<graph>` or a `<chart>`, its graphs drawn
   with `renderer="prefigure"`. Set `PREFIGURE_ORACLE_DOCS=0` to leave them
   out.

To add cases, add a test to `src/test/prefigure/` (or a docs example) and
record again: nothing here names a case.

## Run

```sh
PREFIGURE_ORACLE_CORPUS=/tmp/corpus.jsonl PREFIGURE_ORACLE_REPORT=/tmp/report.json \
  npx vitest run --config src/test/prefigure-oracle/oracle.config.ts
```

The cells side reads `packages/cells-core/pkg/cells_wasm_bg.wasm`, and
`@doenet/utils/prefigure` from `packages/utils/dist`: build both first.

## Comparison (`compare.ts`)

- Both sides get the same normalization: whitespace between tags is dropped,
  and each decimal is written to 10 significant digits (and one under 1e-12
  as 0, rounding noise).
- `xmlIdenticalButHandles` also counts drawings that differ only in how their
  handles are numbered (`canonicalHandles`, cause "xml: handle numbering
  only"): the cores number them by component index, which the cells view
  does not share for what it leaves out (a hidden point).
- A document's graphs (those not inside a graph) and charts are compared in
  document order, with `hasAuthorAnnotations`. A hidden one is left out on
  the JS side, as the cells view leaves it out: it renders nothing. The cells side calls
  `graphToPrefigure`, which sends a chart to `chartToPrefigure`.
- Warnings are those with a PreFigure code (`PREFIGURE_CODES`), compared by
  code and arguments. Positions are not compared: the flat DAST carries a
  node, not a source position.
- Each difference is sorted by cause: an element tag missing, extra or with
  other attributes, a warning code missing or extra, a load error (an
  unsupported attribute or unknown prop by name), and so on.
- The summary counts the cases identical in all, in their XML and in their
  warnings, out of those compared, overall, by source and by test file
  (`families`), and the causes by frequency: `causes` for the XML and the
  load, `warningCauses` apart. The warnings are the oracle's data only: a
  document's diagnostics come from the core.

## Known JS differences

Where the JS core's PreFigure output is wrong and the cells one right, the
case is classified, not counted as a difference (`xmlMatched` in the
summary). The JS PreFigure path is being replaced, so these are not reported
upstream.

- **JS extra shapes** (cause "JS extra shapes (known JS difference)"): the
  JS core draws the targets inside a constraint (`<attractTo>$line1</attractTo>`,
  `<constrainTo>`) again, as shapes of their own, so its drawing holds a shape
  twice. Its graph renderer draws them once, as the cells core does. Found by
  `withoutRepeatedShapes`: a case matches once each repeated self-closing
  shape is dropped from the JS side, a repeat being the same shape but for
  its handle and its stroke and fill: the JS core draws the target again in
  the style of the point the constraint is on (`styleNumber="2"`).
- **Scientific notation in an attribute** (cause "scientific notation in an
  attribute (known JS difference, VALUES-2.8, #1849)"): the JS core reads an
  attribute such as `dx="1e-20"` as 10 to the power, where VALUES-2.8 reads
  `1e-20` as `1·e − 20`, as number text is read, for numeric attributes too.
  The case is run unchanged on both sides; `asCellsReadsScientific` spells
  each such attribute as the spec reads it (`1*e-20`) for one more JS run,
  and the case is classified only when that run's XML matches the cells
  side's.
