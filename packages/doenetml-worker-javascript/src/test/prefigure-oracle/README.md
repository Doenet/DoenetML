# PreFigure oracle (#2925)

Compares the JS core's `prefigureXML` (and its PreFigure warnings) with what
`graphToPrefigure` (`@doenet/utils/prefigure`, `cells/`) makes of the cells
core's view of the same DoenetML. It is a measurement, not a test: it writes a
report and passes. It is not part of `npm test`; it has its own configs.

## Corpus

1. The DoenetML that the JS core's graph PreFigure tests load
   (`src/test/prefigure/*.test.ts`, except the `chart-*` and field tests).
   `record.config.ts` runs those tests unchanged, with `record.setup.ts`
   wrapping `createTestCore` to append each DoenetML, with its theme, to
   `$PREFIGURE_ORACLE_CORPUS`:

    ```sh
    PREFIGURE_ORACLE_CORPUS=/tmp/corpus.jsonl \
      npx vitest run --config src/test/prefigure-oracle/record.config.ts
    ```

2. Every docs example that holds a `<graph>`, its graphs drawn with
   `renderer="prefigure"`. Set `PREFIGURE_ORACLE_DOCS=0` to leave them out.

## Run

```sh
PREFIGURE_ORACLE_CORPUS=/tmp/corpus.jsonl PREFIGURE_ORACLE_REPORT=/tmp/report.json \
  npx vitest run --config src/test/prefigure-oracle/oracle.config.ts
```

The cells side reads `packages/cells-core/pkg/cells_wasm_bg.wasm`, and
`@doenet/utils/prefigure` from `packages/utils/dist`: build both first.

## Comparison (`compare.ts`)

- Both sides get the same normalization: whitespace between tags is dropped,
  and each decimal is written to 10 significant digits.
- A document's graphs (those not inside a graph) are compared in document
  order.
- Warnings are those with a PreFigure code (`PREFIGURE_CODES`), compared by
  code and arguments. Positions are not compared: the flat DAST carries a
  node, not a source position.
- Each difference is sorted by cause: an element tag missing, extra or with
  other attributes, a warning code missing or extra, and so on. The summary
  counts identical cases out of those compared, and the causes by frequency.
