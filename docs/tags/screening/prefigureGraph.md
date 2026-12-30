# Screening: the tests of graphs drawn by PreFigure

Where each of the JavaScript core's tests of `<graph renderer="prefigure">` in these files went, by
the line it starts on, sorted into the categories of the [README](../README.md#the-categories): a case
in a tag spec or under a principle; a principle or a tag statement with no case yet; the JavaScript
core's internals; a duplicate of another test; or open, with why. A test that checks several things is
sorted by the part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`graph-prefigure-core.test.ts`](../../../packages/doenetml-worker-javascript/src/test/prefigure/graph-prefigure-core.test.ts)
- [`graph-prefigure-text.test.ts`](../../../packages/doenetml-worker-javascript/src/test/prefigure/graph-prefigure-text.test.ts)
- [`grid.test.ts`](../../../packages/doenetml-worker-javascript/src/test/prefigure/grid.test.ts)
- [`style.test.ts`](../../../packages/doenetml-worker-javascript/src/test/prefigure/style.test.ts)

The last column is the tags each test carries. The suite is frozen, so a test's tags don't follow
its category here.

The tests are screened against the [`<graph>`](../graph.md) spec, under "Drawn by PreFigure", and the
[`<annotations>`](../annotations.md) spec. Most read the PreFigure XML the graph is drawn from
(`prefigureXML`). A case reads what that diagram draws, on both cores, with `renders` and `kind:
prefigure`: the region, the axes, the grid, the objects with their styles and labels, and what a screen
reader says. How the XML is written, its tags, its attributes and the names it gives the objects, is how
the JavaScript core gets PreFigure to draw the graph, not something the spec states: a test of that
alone is sorted as its internals.

## [`graph-prefigure-core.test.ts`](../../../packages/doenetml-worker-javascript/src/test/prefigure/graph-prefigure-core.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 51 | renderer=doenet leaves prefigureXML null | tag spec case | `graph.prefigure: a graph is drawn by PreFigure only where it says so` | A graph with no `renderer` isn't drawn by PreFigure. |  |
| 60 | renderer=prefigure emits prefigureXML payload | tag spec case | `graph.prefigure: a graph is drawn by PreFigure only where it says so`, `graph.prefigure: a graph with nothing written has the size, region and axes any graph has` | A graph with `renderer="prefigure"` is. |  |
| 76 | renderer=prefigure empty graph has exact XML baseline | tag spec case | `graph.prefigure: a graph with nothing written has the size, region and axes any graph has` | The size, the region and the axes of a graph with nothing written. |  |
| 84 | renderer=prefigure xMin updates bbox with computed defaults | tag spec case | `graph.prefigure: its size, aspect ratio and bounds are the graph's` | `xMin="0"` is where the region starts, and the bounds not written stay. |  |
| 94 | renderer=prefigure size and aspectRatio control dimensions | tag spec case | `graph.prefigure: its size, aspect ratio and bounds are the graph's` | A graph of `size="full"` and `aspectRatio="2"` is 850 by 425 pixels. |  |
| 104 | renderer=prefigure maps axis visibility to horizontal/vertical axes | tag spec case | `graph.prefigure: an axis turned off isn't drawn, nor is its label` | One axis is drawn without the other. |  |
| 128 | renderer=prefigure with both axes hidden emits no axes element | tag spec case | `graph.prefigure: an axis turned off isn't drawn, nor is its label` | Neither axis is drawn. |  |
| 140 | renderer=prefigure warns for unsupported graph axis label positions | tag spec case | `graph.prefigure: an axis label placed at the left or the bottom is drawn at the usual end, with a warning at the attribute` | A label at the left or the bottom is drawn at the usual end, with a warning. The test doesn't check where the warnings are: the spec has them at the attributes, where the JavaScript core's are at the graph (#5645). (Which end of its axis PreFigure puts a label at isn't described.) |  |
| 178 | renderer=prefigure descendant warning includes position | tag spec case | `graph.prefigure-objects: a triangle marker is drawn as a diamond, with a warning at the point` | The warning about a triangle marker has a place, the point. |  |
| 200 | renderer=prefigure triangle marker warning has exact position | tag spec case | `graph.prefigure-objects: a triangle marker is drawn as a diamond, with a warning at the point` | The warning is at the point. (Its code and its arguments are the wording of the message.) |  |
| 235 | renderer=prefigure maps graph axis labels with latex to m tags | tag spec case | `graph.prefigure: math in an axis label is typeset` | The math in both axis labels is typeset. |  |
| 253 | renderer=prefigure axis labels snapshot | tag spec case | `graph.prefigure: math in an axis label is typeset` | As at 235. (The diagram's exact XML is the JavaScript core's own.) |  |
| 265 | renderer=prefigure maps point marker style and marker attributes | tag spec case | `graph.prefigure-objects: a point is drawn in its marker's shape, size, color and opacity` | A point is drawn in its marker's shape, size, color and opacity. (How thick the marker's own outline is isn't described.) |  |
| 278 | renderer=prefigure uses fill-pattern for patterned polygon fills | tag spec case | `graph.prefigure-objects: a filled shape has its fill's color, pattern and opacity` | A polygon's pattern, its color and its opacity, `fillPatternOpacity` in place of `fillOpacity`, with no warning. |  |
| 298 | renderer=prefigure maps endpoint and equilibriumPoint as points | tag spec case | `graph.prefigure-objects: an endpoint and an equilibrium point are drawn as points, not filled when open or unstable` | Each is drawn as a point. |  |
| 312 | renderer=prefigure open endpoint/equilibriumPoint are unfilled | tag spec case | `graph.prefigure-objects: an endpoint and an equilibrium point are drawn as points, not filled when open or unstable`, `graph.prefigure-objects: a point is drawn in its marker's shape, size, color and opacity` | An open endpoint and an unstable equilibrium point aren't filled. The color and the opacity of a marker are the second case's. |  |
| 336 | renderer=prefigure maps triangle marker styles to diamond with warning | tag spec case | `graph.prefigure-objects: a triangle marker is drawn as a diamond, with a warning at the point` | A triangle is drawn as a diamond. |  |
| 348 | extended graph preserves point marker mapping in prefigure renderer | tag spec case | `graph.prefigure: an extend of a graph is drawn by PreFigure where it says so, with what its source holds` | An extend that writes `renderer="prefigure"` draws its source's point in its style. |  |
| 369 | renderer=prefigure maps point label and labelPosition | tag spec case | `graph.prefigure-objects: a point's label is on the side its labelPosition says, its math typeset` | A point's label is at the upper left. |  |
| 381 | renderer=prefigure maps point latex label to m tag | tag spec case | `graph.prefigure-objects: a point's label is on the side its labelPosition says, its math typeset` | The math in a point's label is typeset. |  |
| 394 | nested graph inherits prefigure renderer from parent | tag spec case | `graph.prefigure: a graph in it is drawn in it, and a renderer written on it is a warning` | A graph in a graph is drawn in it, by PreFigure, though it says `renderer="doenet"`; the spec has a warning at that (#5651). |  |
| 421 | emits authored annotations block for graph annotations child | tag spec case | `annotations.ref: a ref names the graph, a point, a text or a function's curve, one drawn in pieces too` | An annotation of a point is read, about the point. |  |
| 438 | generated annotations-skeleton text resolves for all supported component types | tag spec case | `annotations.text: a text may give what each kind of object has, as the texts the editor offers do` | The references in the texts the editor offers for each kind of object give its coordinates, its radius, its number of vertices and its size. The case has them in shorter sentences. (The kinds whose text has no reference, such as a line or a function, have nothing more to check; what the editor writes is tested with the editor.) | internal |
| 517 | serializes speech, sonify, and circular annotation attributes | tag spec case | `annotations.steps: an annotation, its parts in the order written, and theirs`, `annotations.steps: the speech of an annotation, and one that can be heard as a sound` | A group that is `circular`, and in it an annotation with `speech` and `sonify`. |  |
| 536 | uses only the last annotations child under graph | tag spec case | `annotations.steps: of two annotations in a graph the last is read, with an info at the first` | The last `<annotations>` is read, with an info at the other. |  |
| 559 | preserves nested annotation order | tag spec case | `annotations.steps: an annotation, its parts in the order written, and theirs` | The parts are read in the order written. |  |
| 573 | missing or empty text emits empty text with warning | tag spec case | `annotations.text: an annotation with no text is an error at it` | An annotation with no text. The test has a warning, the spec an error at it (DIAGNOSTICS-2.1, #5643), so whether it is still a step, with nothing said, isn't specified. |  |
| 589 | a ref naming nothing omits the annotation and is the error at load (DIAGNOSTICS-2.1) | tag spec case | `annotations.ref: a ref that names nothing is one error, at the reference` | The reference is the error, once. The test has a warning beside it, which the spec doesn't (DIAGNOSTICS-2.4, #5643); whether the annotation is read isn't specified (DIAGNOSTICS-2.5). | DIAGNOSTICS-2.1, DIAGNOSTICS-2.7, changed |
| 620 | ref outside graph subtree omits annotation and emits warning | tag spec case | `annotations.ref: a ref to what is outside the graph, or isn't drawn by PreFigure, is an error at ref, and the annotation is read without it` | The test has a warning, and an annotation left out; the spec has an error at `ref`, and reads the annotation without it (DIAGNOSTICS-2.8, #5643). |  |
| 640 | ref to function resolves through adapted curve handle | tag spec case | `annotations.ref: a ref names the graph, a point, a text or a function's curve, one drawn in pieces too` | An annotation of a function is about its curve. |  |
| 659 | ref to multi-piece function resolves to grouped curve handle | tag spec case | `annotations.ref: a ref names the graph, a point, a text or a function's curve, one drawn in pieces too` | An annotation of a function drawn in pieces is about the whole curve. |  |
| 676 | ref to function outside graph subtree omits annotation and emits warning | tag spec case | `annotations.ref: a ref to what is outside the graph, or isn't drawn by PreFigure, is an error at ref, and the annotation is read without it` | As at 620, of a function outside the graph. |  |
| 696 | ref to unsupported graph child omits annotation and emits warning | tag spec case | `annotations.ref: a ref to what is outside the graph, or isn't drawn by PreFigure, is an error at ref, and the annotation is read without it` | As at 620, of an input in the graph. |  |
| 715 | ref to graph emits figure ref | tag spec case | `annotations.steps: an annotation, its parts in the order written, and theirs` | An annotation of the graph itself. |  |
| 725 | raw string ref falls back to conceptual ref and emits invalid attribute warning | tag spec case | `annotations.ref: a ref that is no reference, or names two things, is an error at ref, and the annotation is read without it` | A `ref` that is no reference is read as none. The test has a warning, the spec an error at `ref` (DIAGNOSTICS-2.8, #5643). |  |
| 742 | missing ref auto-generates conceptual refs in order | tag spec case | `annotations.steps: an annotation after the first can't be reached, with a warning at it`, `annotations.steps: an annotation, its parts in the order written, and theirs` | An annotation with no `ref` is about nothing in particular. The second of the test's two can't be reached, which the spec has a warning for (#5643); the names the diagram gives them are the JavaScript core's own. |  |
| 753 | multiple ref tokens uses first resolved target with warning | tag spec case | `annotations.ref: a ref that is no reference, or names two things, is an error at ref, and the annotation is read without it` | The test has a warning, and an annotation of the first of two; the spec has an error at `ref`, and reads the annotation without it (DIAGNOSTICS-2.8, #5643). |  |
| 771 | keeps valid annotation siblings when one sibling ref is invalid (DIAGNOSTICS-2.5) | tag spec case | `annotations.ref: a ref that names nothing is one error, at the reference`, `annotations.ref: a ref to what is outside the graph, or isn't drawn by PreFigure, is an error at ref, and the annotation is read without it` | The annotations beside one in error are read: the second case has one beside three. | DIAGNOSTICS-2.5, DIAGNOSTICS-2.7 |
| 806 | conceptual ref generation skips collisions | JavaScript internals |  | How the diagram names an annotation with no `ref`. | internal |
| 821 | annotations on non-prefigure graph emit info and are not rendered | tag spec case | `annotations.renderer: annotations in a graph PreFigure doesn't draw are a warning at them` | The annotations of a graph PreFigure doesn't draw do nothing. The test has an info, the spec a warning at them (DIAGNOSTICS-2.1, #5643). |  |
| 837 | hidden point is excluded from prefigure XML | tag spec case | `graph.prefigure-objects: a hidden point and a hidden line aren't drawn, and one hidden by a value follows it` | A hidden point isn't drawn. |  |
| 846 | hidden line is excluded from prefigure XML | tag spec case | `graph.prefigure-objects: a hidden point and a hidden line aren't drawn, and one hidden by a value follows it` | A hidden line isn't drawn. |  |
| 854 | visible point is included while hidden point is excluded | tag spec case | `graph.prefigure-objects: a hidden point and a hidden line aren't drawn, and one hidden by a value follows it` | A point beside a hidden one is drawn. |  |
| 865 | hiding one of two points does not affect handle of the visible point | JavaScript internals |  | How the diagram names a point beside a hidden one. That it alone is drawn is `graph.prefigure-objects`. |  |
| 877 | hidden component referenced by annotation produces target-not-found warning | tag spec case | `annotations.ref: an annotation of what the DoenetML hides isn't read, with a warning at it` | The annotation isn't read, with a warning: the spec has it at the annotation (#5643). |  |

## [`graph-prefigure-text.test.ts`](../../../packages/doenetml-worker-javascript/src/test/prefigure/graph-prefigure-text.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 14 | draws each text-like child as a label at its anchor | tag spec case | `graph.prefigure-text: a text, a number, a math, an m and a label are drawn at their anchors, in the page's color` | A text, a number, a math, an m and a label, each at its anchor, centered, in the page's color. |  |
| 33 | draws an md as aligned rows, without the align environment's \notag | tag spec case | `graph.prefigure-text: an md keeps its rows aligned, and a numbered row is drawn without its number` | The rows of an md stay aligned. |  |
| 45 | draws a numbered md row without its \tag, which aligned does not allow | tag spec case | `graph.prefigure-text: an md keeps its rows aligned, and a numbered row is drawn without its number` | A numbered row is drawn without its number. |  |
| 57 | draws components that inherit from a text-like type as that type | tag spec case | `graph.prefigure-text: an integer, a value of a function, an me and an mdn are drawn as the kind each is` | An integer, an mdn, an me and an evaluate. |  |
| 74 | skips a component that inherits from math but has no renderer | tag spec case | `graph.prefigure-text: what a graph can't show as words, such as a periodic set, isn't drawn` | A periodic set isn't drawn, and the text beside it is. |  |
| 86 | lets an annotation refer to a drawn text | tag spec case | `annotations.ref: a ref names the graph, a point, a text or a function's curve, one drawn in pieces too` | An annotation of a text is about the text. |  |
| 98 | maps positionFromAnchor to alignment | tag spec case | `graph.prefigure-text: positionFromAnchor is the side of the anchor a text is drawn on` | Each of the nine positions. |  |
| 128 | escapes text content | tag spec case | `graph.prefigure-text: a text, a number, a math, an m and a label are drawn at their anchors, in the page's color` | A text with `<` and `&` shows them. |  |
| 136 | skips hidden and empty texts without a warning | tag spec case | `graph.prefigure-text: a hidden or empty text, an empty m and an empty md aren't drawn, and an empty math is its blank` | A hidden text and an empty one aren't drawn, with no warning. |  |
| 151 | draws an empty math as its placeholder, and skips an empty m and md | tag spec case | `graph.prefigure-text: a hidden or empty text, an empty m and an empty md aren't drawn, and an empty math is its blank` | An empty math is its blank, and an empty m and md aren't drawn. |  |
| 164 | draws a point's label once, as part of the point, and not a shortDescription | tag spec case | `graph.prefigure-text: a point's label is drawn with the point, not again as a text, and a short description isn't drawn` | A label is drawn with its point alone, and a short description isn't drawn. |  |
| 176 | draws text from a repeat, a reference, and a nested graph | tag spec case | `graph.prefigure-text: a text of a repeat, one from a reference and one in a graph inside are drawn` | Texts from a repeat, a reference and a graph inside. |  |
| 194 | places a text whose anchor does not evaluate at the origin | tag spec case | `graph.prefigure-text: a text whose anchor has a coordinate that isn't a number isn't drawn` | The test has the text at the origin of the coordinate that isn't a number; the spec doesn't draw it (`graph.anchor`, #5644). |  |
| 202 | keeps an author's text color, and its dark-mode variant | open: needs a format feature | `theme`, `graph.prefigure-text: a text is drawn in its style's text color, white too` | The author's text color in the light theme is the case's; in the dark theme it is `textColorDarkMode`. |  |
| 221 | keeps an author's white in light mode and black in dark mode | open: needs a format feature | `theme`, `graph.prefigure-text: a text is drawn in its style's text color, white too` | White in the light theme is the case's; black in the dark theme. |  |
| 239 | draws each entry of a text, number, or math list | tag spec case | `graph.prefigure-text: each entry of a list of texts, numbers or maths is drawn once, at its own anchor` | Each entry of the lists, at its own anchor, once. The lists are written `<list type="text">`, as `<textList>` is deprecated, and a text in a graph inside is the case of `graph.prefigure-text` that has one. (That each has its own name in the diagram is checked of every diagram.) |  |

## [`grid.test.ts`](../../../packages/doenetml-worker-javascript/src/test/prefigure/grid.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 14 | no grid attribute emits no grid element | tag spec case | `graph.prefigure-grid: no grid unless written, and the one that PreFigure spaces` | No grid unless one is written. |  |
| 20 | grid="none" emits no grid element | tag spec case | `graph.prefigure-grid: no grid unless written, and the one that PreFigure spaces` | `grid="none"` is no grid. |  |
| 28 | bare grid attribute uses PreFigure's own bbox-derived spacing | tag spec case | `graph.prefigure-grid: no grid unless written, and the one that PreFigure spaces` | A bare `grid` has the spacing PreFigure picks. |  |
| 39 | grid="medium" matches the bare grid attribute | tag spec case | `graph.prefigure-grid: no grid unless written, and the one that PreFigure spaces` | `grid="medium"` is a bare `grid`. |  |
| 47 | the grid is drawn behind the axes and the graph contents | tag spec case | `graph.prefigure-grid: no grid unless written, and the one that PreFigure spaces` | The grid is behind the axes and the point: a description of one that isn't fails every check. |  |
| 59 | grid="dense" subdivides the spacing PreFigure would pick on its own | tag spec case | `graph.prefigure-grid: a dense grid has five spaces to each of the spacing picked from the bounds` | A dense grid has five spaces to each of 2.5. |  |
| 71 | grid="dense" follows the axis limits | tag spec case | `graph.prefigure-grid: a dense grid has five spaces to each of the spacing picked from the bounds` | A dense grid over a range of 2 and of 200. |  |
| 85 | grid="dense" breaks a spacing tie the way PreFigure does | tag spec case | `graph.prefigure-grid: a dense grid has five spaces to each of the spacing picked from the bounds` | A dense grid over a range of 12.5, whose spacing PreFigure picks as 1. |  |
| 101 | an empty axis range emits no grid element | tag spec case | `graph.crossed-bounds: equal bounds are an error at the graph, an error box in its place` | Equal bounds are an error at the graph, with an error box in its place, so no grid is drawn; the test has the graph drawn with no grid. |  |
| 111 | an axis range too wide to subtract emits no grid element | tag spec case | `graph.prefigure-grid: a graph whose ends are further apart than the largest number has no grid` | A dense grid in a graph too wide to space it. |  |
| 125 | a bare grid on an unusable axis range emits no grid element | tag spec case | `graph.prefigure-grid: a graph whose ends are further apart than the largest number has no grid` | A grid of the spacing PreFigure picks, in a graph too wide. |  |
| 135 | two numbers set the x and y spacing explicitly | tag spec case | `graph.prefigure-grid: two numbers are the spacings, with lines at their multiples, and none for one with no multiple in the graph` | The spacings are the two numbers. |  |
| 145 | explicit spacings run between multiples of the spacing, not the bounds | tag spec case | `graph.prefigure-grid: two numbers are the spacings, with lines at their multiples, and none for one with no multiple in the graph` | The lines are at the multiples of each spacing: a description of a grid whose aren't fails every check. |  |
| 159 | an axis with no multiple of its spacing in range contributes no lines | tag spec case | `graph.prefigure-grid: two numbers are the spacings, with lines at their multiples, and none for one with no multiple in the graph` | A spacing with no multiple in the graph draws no line. |  |
| 175 | dark mode dims the grid stroke | open: needs a format feature | `theme` | A grid's color in the dark theme. |  |
| 187 | a spacing whose grid positions overflow emits no grid element | tag spec case | `graph.prefigure-grid: a spacing near the largest number, with no multiple in the graph, draws no line, and the other its own` | The test has the whole grid left out; the spec has the lines of the spacing that has some in the graph, 1 (#5649). |  |
| 201 | a spacing too fine for the axis limits drops the grid with a warning | tag spec case | `graph.prefigure-grid: a grid too fine to draw is left out, with a warning at grid`, `graph.grid: a grid PreFigure leaves out for being too fine is a warning at it, or an info at load when a value a reader can change decides it` | A grid too fine to draw is left out, with a warning: the spec has it at `grid` (#5409). |  |

## [`style.test.ts`](../../../packages/doenetml-worker-javascript/src/test/prefigure/style.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 6 | emits fill-pattern for supported fillStyle value %s | tag spec case | `graph.prefigure-objects: each pattern of a fill`, `graph.prefigure-objects: a filled shape has its fill's color, pattern and opacity` | Each pattern is drawn, in its color. The opacity of a pattern is the second case's. | internal |
| 40 | warns and falls back to solid fill for unsupported fillStyle value | JavaScript internals |  | A fill style PreFigure doesn't have, given to the converter itself. An author who writes one has an error at `fillStyle`, a value the attribute can't use, read as not written (DIAGNOSTICS-2.8), so that the converter would never be given it. | internal |
| 66 | keeps solid fills warning-free | tag spec case | `graph.prefigure-objects: a filled shape has its fill's color, pattern and opacity` | A solid fill has `fillOpacity`, with no pattern and no warning. | internal |
