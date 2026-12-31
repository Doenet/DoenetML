# Viewer parity harness

Renders the same DoenetML in the **JavaScript viewer** (`DoenetViewer`, JS core,
renderers in `packages/doenetml-legacy/src/Viewer/renderers`) and in the **prototype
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

**Errors masked.** The report leads with the documents that are the same with errors
masked: no visible difference, or no markup or style difference left once the
prototype's error boxes are set aside (the box it draws where the cells core refuses
an attribute or a reference, its "Error" and "Found on line" lines, the banner, and
`_error`). Every attribute is to be supported before students see the viewer, so this
is the number that tracks the renderers; the unmasked count follows it. Renderers are
ranked on the same masked differences, and a document's pixels count toward a renderer
only when it holds no error box (`maskedSame` in `report.mjs`).

## Accepted differences

Where DoenetViewer and the spec (docs/principles, docs/tags) disagree, the spec wins (the
user's standing rule); these differences are expected and not reported as gaps:

- **Unnamed composite spans.** DoenetViewer wraps every composite in text (a list, a
  `repeat`, each repeat iteration, a copy of a composite) in an id-only `<span>`; the
  prototype wraps only one its author names (`data.props.wraps` marks it). The extra spans are
  invisible to layout, CSS and the accessibility tree, and no author reference can target
  one, so `extract.js` unwraps them on both sides.
- **SAVING-2.4.** DoenetViewer keeps an edit typed and not entered at a reload and when its
  input is hidden; the spec and the cells core enter it. (Disabled, and shown again after
  being withheld, agree: both enter it.)
- **Random draws.** The spec asks for the same draw within a variant and through a reload, not
  the JavaScript core's values (CHOICES-1.6): a document whose only difference is the value drawn
  is counted apart (`randomDrawOnly`), and the report gives the score with and without it.
- **Anonymous wrapper spans left after unwrapping** (`anonWrapperOnly`): counted apart in the
  same way.
- **An aside's heading level.** It follows the aside's depth (docs/tags/aside.md, aside.depth);
  DoenetViewer always draws an `h4`. Its disclosure button's font size follows the heading.
- **A footnote's `aria-expanded`.** The prototype's footnote button carries it, as a show/hide
  button should; DoenetViewer's doesn't (accepted by Y2, the footnote renderer's owner).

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

## Crash scan

`crash.mjs` renders documents in the prototype viewer alone and lists the
ones that look like a crash, for "no crash from author input". It isn't run
in CI.

```bash
# every document of the three sources, loaded
npm run parity:crash -w @doenet/test-cypress
# a sample with inputs or graphs, acted on, plus the dropdown fixtures
npm run parity:crash -w @doenet/test-cypress -- --interact --sample 100 --fixtures
# the same with malformed typing (unbalanced brackets, `1/0`, markup, `\`)
npm run parity:crash -w @doenet/test-cypress -- --interact --harsh --sample 100 --seed 11
```

A document is **flagged** when it does not load in 20 s, or shows the
prototype's "could not load" pane. It is also flagged when the page or the
worker logs an uncaught error, a renderer error boundary's message, a panic
or a wasm `unreachable`. `--interact` then acts on what loaded: it types into
text inputs and MathQuill fields and presses Enter, toggles checkboxes,
clicks radios, opens dropdowns and picks a choice, steps sliders, drags graph
points 12 px, and clicks buttons. It flags any of the above after an action,
an action that fails other than for being hidden or covered, a page that
doesn't answer within 8 s, and a document that disappears. Each issue names
the step it followed (`math#0`, `drag#3`). A document that draws nothing is
listed under `blank`, not flagged: an invalid `<sequence>` draws nothing and
gives a diagnostic. `--fixtures` adds small documents for paths the corpus
rarely reaches: the inline `<choiceInput>` dropdown. The result is
`out-crash/crash.json` (`--out`), apart from `run.mjs`'s `out/`. The exit code is 1 when anything is flagged.
`--sources`, `--sample`, `--seed`, `--only`, `--jobs`, `--url` and `--dist`
are as above.

### Round trip

`--roundtrip` checks that saved state reloads to the same document state,
for every document of the sources (not only interactive ones: a random
choice must come back too). After the `--interact` actions, it does what
a host does. It keeps the last `state` the page reports
(`SPLICE.reportScoreAndState`, sent because no `reportScoreAndStateCallback`
is given), asks for any state held back (`SPLICE.flushState`), and loads the
document in a fresh page with that state as `initialState`. The Cypress page
passes a message's `initialState` to the viewer. A document is flagged
(`roundtrip`) when the reloaded one differs from the one before. The
comparison covers what is drawn (`extract.js`'s elements and their own
text) and each control's value: a field's text, a box's checked state, a
MathQuill field's content. It is also flagged when the worker says it did
not restore the state (`notrestored`). A page that reports no state is
fine: nothing changed, and the reload starts afresh. Each look waits for
math to be typeset, and a page that changes by itself between two looks a
second apart (an animation) is listed under `unstable`, not compared.
Controls named by an id React's `useId` made, by an opaque `_oid_` id the
cells core gives a component that hides its authored order (a matching's
selects), or by the `_id_<n>` of a component with no name (`n` counts the
components made so far), each of which differs from one load to the next, are named by their
place. `--recheck FILE` scans only the
documents an earlier result flagged (by their text, so a moved line still
matches), and `--shard k/n` every n-th document
from the k-th, so a long scan can run in parts.
The page before is compared after a blur, once its state is taken: a reload
enters an edit not entered (SAVING-2.4), and nothing on it has focus. A board's labels are compared as a set: after a pan one comes last, or twice,
where a fresh board draws each once, in order. `--fixtures` adds a typed math answer and a typed text answer.

```bash
npm run parity:crash -w @doenet/test-cypress -- --roundtrip --sources docs --fixtures
# also type into each field last and leave it, with no Enter or blur
npm run parity:crash -w @doenet/test-cypress -- --unentered --sources docs
# keep the state in IndexedDB (`allowLocalState`) rather than through the host
npm run parity:crash -w @doenet/test-cypress -- --roundtrip --local --only answer
```
