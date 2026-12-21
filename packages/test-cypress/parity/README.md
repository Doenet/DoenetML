# Viewer parity harness

Renders the same DoenetML in the **JavaScript viewer** (`DoenetViewer`, JS core,
renderers in `packages/doenetml/src/Viewer/renderers`) and in the **prototype
viewer** (`@doenet/doenetml-prototype`, cells core, renderers in
`packages/doenetml-prototype/src/renderers/doenet`), compares the two, and writes a
ranked report of what differs and which renderer drew it.

```bash
# build the host page and both viewers, then run on the default sample
npm run parity -w @doenet/test-cypress

# without rebuilding, on 20 documents per source
npm run parity:run -w @doenet/test-cypress -- --sample 20

# add a directory of .doenet files (always run whole); keep private ones
# out of the repository, and their report too
npm run parity:run -w @doenet/test-cypress -- --dir ~/courses --sources none --out /tmp/parity-courses
```

Output (in `parity/out/` by default, ignored by git): `report.md`, `report.json`,
`results.json` (one entry per document), and `diffs/` (for each document with a
visible difference: the diff image, and both renders unless the document is
private).

## Why it lives here

The Cypress host page (`src/CypressTest.tsx`) already renders either viewer from a
`postMessage({ doenetML, usePrototype })`, with both workers, the fonts and the
prototype's stylesheet loaded the way the Cypress specs see them. The harness drives
the same built page (`vite preview` of `dist/`) with Playwright, so what it measures
is what the prototype's Cypress specs run against, and it needs no second host.

## What it compares

For each document, each viewer renders in a fresh page (1000×800 viewport,
deviceScaleFactor 1, light scheme, en-US, UTC), the host's header hidden. The harness
waits until the viewer's root is there, the DOM has been still for 700 ms, MathJax has
typeset and fonts have loaded. Then:

1. **DOM** (`extract.js`): a pre-order list of drawn elements (`display: none` left
   out): tag, classes (generated ones dropped), role, `aria-*`, a few semantic
   attributes (an id reference becomes `→tag` of its target, or `→missing`), and the
   element's own text. MathJax output is one `math` element whose text is its
   assistive MathML; MathQuill fields and JSXGraph boards aren't descended into past
   their text and labels. The two lists are diffed as sequences, depth ignored, so
   one extra wrapper is one difference.
2. **Styles**: on each pair of elements the DOM diff matched, the computed font
   family (first), size, weight, style, line height, colors, margins, paddings,
   borders, display, position, float, vertical-align, text-align, list style and
   white-space (px values within 0.6 px are equal).
3. **Pixels**: the screenshots of the viewer region; a pixel differs when a channel
   differs by more than 40/255, and a document shows **no visible difference** when at
   most 0.1% of the pixels differ (`compare.mjs`).

Each difference is attributed to the **component** that drew the element: the harness
walks the element's React fiber up to the nearest renderer
(`componentInstructions.componentType` in the JS viewer, the flat DAST element's
`node.name` in the prototype). Differing pixels go to the smallest element box that
holds them. `(page)` is chrome outside any component; it and `document` are reported
as page-level.

## Corpus

`corpus.mjs` gathers, deduplicated by DoenetML:

- `docs`: the docs-nextra examples (`doenet-example`, `doenet-editor`,
  `doenet-editor-horiz`, `doenet-viewer` fences);
- `spec`: the `doenetML` of the `yaml case` blocks in `docs/principles` and `docs/tags`;
- `cypress`: each `doenetML` template literal without `${…}` in the Cypress specs
  (the initial render only, not the spec's steps);
- `dir`: every `.doenet` file under each `--dir`.

`--sample N` (default 60) takes a fixed, seeded sample of N per source (`--sample 0`
for all, about 4,800 documents); `--dir` documents are always all run.

A render is cached under `out/cache/<viewer>/<fingerprint>/`, keyed by the document's
hash; the fingerprint is the built assets' content-hashed names (the JS viewer's
ignores the prototype's chunk and the cells worker), so after a prototype-only change
only the prototype renders again. `--no-cache` renders everything.

MathJax is served from `node_modules/@mathjax/src` and `@mathjax/mathjax-newcm-font`
(the version the viewers request from the CDN), and every other off-origin request is
refused and listed at the end of the report, so a run doesn't depend on the network.

## Options

| option          | default               |                                             |
| --------------- | --------------------- | ------------------------------------------- |
| `--sources a,b` | `docs,spec,cypress`   | `none` for only `--dir`                     |
| `--dir DIR`     |                       | repeatable                                  |
| `--sample N`    | 60                    | per source; 0 = all                         |
| `--seed S`      | 1                     | sample seed                                 |
| `--jobs J`      | 4                     | parallel pages                              |
| `--only TEXT`   |                       | documents whose key or origin contains TEXT |
| `--out DIR`     | `parity/out`          |                                             |
| `--url URL`     | starts `vite preview` | an already running host                     |
| `--no-cache`    |                       |                                             |

`PARITY_CHROMIUM=/path/to/chrome` launches that Chromium instead of the one
Playwright downloaded (a container that pre-installs another revision).
