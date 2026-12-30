# Tag specs

Each file here states what one tag does, `<tag>.md` for `<tag>` ([point.md](point.md) is the
first), as statements with, under each, the cases that check it. The case runner runs
every case on the JavaScript core and the cells core (run through the core API), the same runner
as the principle cases'
(`packages/doenetml-worker-javascript/src/test/principles/cases.test.ts`, under
`Principle cases > <core> core > tags/<tag>.md`). The plan is #3250.

What one tag does is stated here; what every tag of a kind does (`fixed`, a drag passing back, a
reference) is stated by the [principles](../principles/README.md), and a tag spec names the
principle rather than restating it.

Tag specs are for testing: they state what the cores are checked against. They are independent of
the author docs (`packages/docs-nextra`), which say what authors are told, with examples: a
statement here is not what authors are told, nor a promise that the docs say it, and the docs
aren't checked against it.

How to decide where a statement goes, a principle, a tag spec or a docs example's expectation,
and how to write its cases, is in [the spec-file guide](../principles/spec-files.md).

## A statement

```markdown
## Coordinates

### point.attribute-order: `x`, `y` and `z` come first, then `coords` or `xs`, then the content

**Statement.** One paragraph, in the words an author uses, saying what can be relied on.
```

- **Id: `tag.slug`.** The tag as an author writes it (`point`, `lineSegment`), which is also the
  file's name, then a dot and a slug that says what the statement is about: short, broad, and in
  lowercase words joined by hyphens (`point.coordinates`, `point.drag-saved`). The id comes from
  the statement's meaning, not from its place, so statements can be reordered and regrouped
  without renaming them. The tag starts with a lowercase letter and is followed by a dot, so an id
  never looks like a principle's (`INTERACTION-1.4`). A heading that starts like an id but isn't
  one, such as the numbered form tag statements had before (`tag-t.n`), is an error.
- **No tiers.** Unlike a principle, a tag statement has no tier: every statement is something the
  cores are checked against, and naming one in a test adds no `tierN` tag.
- **Groups.** Statements sit under ordinary `##` headings that group them (`## Coordinates`,
  `## Dragging`). A group heading carries no id; it is for the reader, and the statements under it
  can move to another group freely.
- **Statement:** says nothing about any core, so either can be checked against it. Where it rests
  on a principle, it names the principle's id.

The registry (`src/test/principles/registry.ts`) reads the headings, so a statement's id is a
Vitest tag at once, and a JavaScript test may name it, `{ tags: principle("point.attribute-order") }`.
The registry test checks that each id appears once, in its tag's file, and that no heading looks
like an id without being one; `principle()` refuses an id that names no statement.

## A case

A case is YAML, in a fence whose info string is `yaml case`, anywhere below its statement's
heading and above the next heading:

````markdown
```yaml case
name: x overrides the content's first coordinate
doenetML: <point name="P" x="3">(5,6)</point>
expect:
    shows: "(3,6)"
    references:
        - { ref: $P.x, value: 3 }
```
````

It is the format of the principle cases, written under the principles in `docs/principles/*.md`
and described in the principles' README ([Cases](../principles/README.md#cases)): `name`,
`doenetML`, `expect`, `steps`, `variants` and `expectedFailures` mean what they mean there, and a
case moves between a principle file and a tag spec mechanically. In short:

- **The id comes from the heading.** The case checks the `###` statement it sits under, whose id
  is its first. `principle`, if given, names more ids it checks too (`principle: INTERACTION-1.2`).
  A case under no statement heading is an error, and so is one between a `##` group heading and
  the group's first statement: any heading that isn't a statement's ends the statement above it.
- **Quote what YAML would read otherwise.** `shows: [graph]` is a YAML list and `shows: true` a
  boolean: write `shows: "[graph]"` (or `"[graph: point]"`). The runner refuses a `shows` that
  isn't text, and any key it doesn't know.
- **Write a document of more than one line as a block**, `doenetML: |`, indented. Its trailing
  line break changes nothing a case checks.
- **A refused change has a control.** A case that checks that a change was refused (a drag that
  leaves a fixed point where it is, a typed value that snaps back, a click that does nothing) also
  changes something movable in the same document, in a step of its own, the same kind of step if
  it can (a point dragged, a value typed, a button clicked), and checks that it changed. Without
  it, the case would pass just as well if the refused step were never sent. A case whose other
  steps already change something has its control. The control is named `free` where the case
  adds one for no other reason.

- **Accessibility diagnostics only where asked.** A case's `diagnostics` leave out the `doenet-a…`
  diagnostics. A case that checks them writes `accessibility`, a list of `{ level, marks }`: the
  level the cores give (`1` for a component with no name, DIAGNOSTICS-1.3; `2` for an advisory),
  and the opening tag's name it marks (`<graph`, `<textInput`) or `<shortDescription`. Written, it
  must list every one the document reports; left out, they aren't checked
  ([Checks](../principles/README.md#checks)):

  ```yaml
  expect:
      accessibility:
          - { level: 1, marks: "<graph", code: doenet-a0001 }
  ```

`steps` are a list, each with its own `expect`:

```yaml
steps:
    - do: drag
      name: P
      to: [3, -4]
      expect: { shows: "[graph: point]" }
    - do: reload
      expect: { shows: "[graph: point]" }
```

`expectedFailures` name a core that fails the case, with the issue that explains it and what
fails: `fails` lists pieces of the failure lines the runner reports, each naming the moment, the
check and the component ([What fails](../principles/README.md#what-fails-fails)). The runner fails
a listed case that passes, one that fails in a way `fails` doesn't name, and one where an entry of
`fails` no longer fails:

```yaml
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: three are refused"
        fails:
            - "after the load: shows"
            - "after the load: $P.z is"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\">(1,2,3)</point>"'
```

### Checks of one component

`showsOf` lists what single drawn components show, each `{ name, shows }`: `name` is a path from
the root, as a step's (`p`, `sec.p`, `r[2].m`), and `shows` is read as a case's `shows` is, from
that component's part of the document:

```yaml
expect:
    shows: "(2,3) 2, 3"
    showsOf:
        - { name: xs, shows: "2, 3" }
```

A component the document draws no element for fails the check: one in a `<setup>`, hidden, or
inside something hidden, and one that draws only its children (a `<group>`: check what is in it,
or the element it is in). A component inside a graph is read from what its element is sent with,
which the cores don't send alike (the cells core sends a point there its `x` and `y` only, read as
a blank): check its `value` with a reference check, or what it `renders`, instead.

`renders` checks what components drawn in a graph render, by name, each with the fields of its
description the case is about: the others aren't compared. A point's are `kind`, `coords`,
`label`, `labelHasLatex`, `labelPosition`, `movable` and `style` (its resolved colors, marker shape
and size, whether it is filled, its opacity and its label's color), described in the principles'
README ([Checks](../principles/README.md#checks)). A vector's are `kind`, `tail`, `head`,
`label`, `labelHasLatex`, `labelPosition`, `movable`, `headMovable`, `tailMovable` and `style`
(its line's resolved colors, width, dash and opacity, and its label's color). A `<function>`'s,
drawn as a `curve`, are `kind`, `label`, `labelHasLatex`, `labelPosition`, `style` (as a vector's),
`extent`, the `x` range it is drawn over, `[0, 2]`, `null` for an end at or past the graph's edge,
or `null` when it is drawn over none of the graph, and `passesThrough`, points `[x, y]` it is drawn
through, compared to within 1e-2, `y` `null` where it isn't drawn
(`passesThrough: [[1, 2], [3, null]]`). A `<curve>`'s are the same, with no `extent` for one that isn't the graph of a function of
`x`, and with `handles` for one through points, which of each point's controls a reader can drag
(`handles: [next, both, previous]`). An `<angle>`'s are `kind`, `vertex`, `arc`, the directions of its
two sides in degrees, its arc counterclockwise from the first to the second (`arc: [0, 90]`), `null`
when it isn't drawn, `radius`, `square`, `label`, `labelHasLatex` and `style`. A `<legend>`'s are `kind`, `position`, `boxed` and `entries`,
one per label drawn, each with its `swatch` (`line`, `marker` or `rectangle`), `label`,
`labelHasLatex` and `style` (the swatch's colors, width, dash, marker shape and size, fill). A
`<graph>` drawn outside a graph is described itself: `kind`, its
bounds `xMin`, `xMax`, `yMin`, `yMax`, `xAxis`, `yAxis`, `xAxisPortion`, `yAxisPortion`, `xTicks`, `yTicks`, `xTickLabels`,
`yTickLabels`, `xLabel`, `yLabel` (`""` on an axis not drawn) with `xLabelHasLatex`,
`yLabelHasLatex`, `xLabelPosition`, `yLabelPosition`, `yLabelAlignment`, `grid`, `renderer`, `border`,
`navigable` (not with `fixAxes`, nor when PreFigure draws it), `navigationBar`, `width` (`425px`), `aspectRatio`,
`displayMode`, `horizontalAlign`, `description`, `shortDescription` and `decorative` (below); a
graph drawn in a graph, by its `kind` alone. A
`navigate` step pans or zooms a graph to new bounds, `to: [xMin, xMax, yMin, yMax]`; one the core
refuses (`fixAxes`, `fixed`) leaves the bounds as they were. A `drag` step takes
a vector by its `part`: `head` (the default), `tail`, or `whole`, by the arrow, to a tail and a
head (`to: [[1, 2], [3, 4]]`) that keep its displacement, as a reader's drag of the arrow does;
a polygon (and a triangle, a rectangle, a regular polygon), a polyline, a segment or a line
whole, to every vertex or endpoint (a line's two points; `to: [[0, 0], [2, 0], [0, 2]]`), each
moved as the first is, as a reader's drag of the shape moves them, or by its `part` a number, from 1,
that vertex or endpoint alone (`part: 2`, `to: [3, 1]`); a ray whole, to its endpoint and the point it goes through; and a curve through points by its `part`, a
number for a point it goes through, or a pair for a control of one (`part: [2, 1]`), dragged until its
control vector is `to`. For example, a point's fields:

```yaml
expect:
    shows: "[graph: point]"
    renders:
        P: { coords: [1, 2], label: A, movable: false, style: { markerStyle: square } }
```

A `navigate` step, and the bounds it leaves:

```yaml
steps:
    - do: navigate
      name: g
      to: [-5, 15, -8, 12]
      expect:
          renders:
              g: { xMin: -5, xMax: 15, yMin: -8, yMax: 12, navigable: true }
```

`shows` lists a graph's kinds, `[graph: point, circle]`; `[graph]` matches any graph.

Outside a graph, `renders` checks how a component shows a submission's correctness, and how an
input is presented (`src/test/principles/correctness.ts`): an `<answer>`'s `checkWork`, and a
container's with section-wide check work, with its `titleColor` and `titleColorDarkMode` when it is
boxed or collapsible; an input's `correctness` (`correct`, `incorrect`, `partial` or `none`), and
its `label`, `labelHasLatex` and `labelPosition` (`start` or `end`), and a choice input's `inline`,
which an answer's description has for the one input in it. `checkWork` is `null` where the
component draws no button of its own, else its `state` (`unsubmitted`, `correct`, `incorrect`,
`partial` with its `percent`, or `submitted` where correctness isn't shown), `label` and
`disabled`:

```yaml
renders:
    a: { checkWork: { state: partial, percent: 50 } }
    mi: { correctness: partial }
```

A list item's description has its `marker`, the text before it: a number and a period (`1.`, `b.`,
`ii.`, `C.`, `IV.`) in an `<ol>`, a bullet (`•`, `◦`, `▪`) in a `<ul>`
(`src/test/principles/listItems.ts`):

```yaml
renders:
    item2: { marker: "2." }
```

Outside a graph, `renders` also checks what a division, a solution and a hint draw around their
content (`src/test/principles/divisions.ts`). A division's (a `<section>`, a `<problem>`, a
`<part>`, …) are `division`, its kind, the tag written (`section`, `subsection`, `problem`, `part`,
…); `heading`, the words of
its heading, read as `shows` reads text; `depth`, its heading's level; and `boxed`, `collapsible`
and `open`. A solution's and a hint's are `heading` (a solution's "Solution", a hint's title, else
"Hint") and `open`; a `<givenAnswer>` is a solution headed "Answer". A step `open` or `close` is a reader's click on the heading of a solution, a hint
or a collapsible division, which opens it or closes it:

```yaml
steps:
    - { do: open, name: sol, expect: { renders: { sol: { heading: Solution, open: true } } } }
```

An image's, a video's, a graph's, a chart's, an input's and an answer's (its input's) description
has its `description`, the text of the `<description>` it is drawn with, read as `shows` reads text,
`""` when it has none (an input or an answer with none has no such field) (`src/test/principles/descriptions.ts`):

```yaml
renders:
    i: { description: A long description }
```

What an image, a video, a graph, a chart, an input and an answer (its first input) are named by,
their accessible name, is their `shortDescription`: the text of the `<shortDescription>` they are
drawn with, its spaces collapsed and trimmed as a browser reads an accessible name, `""` with
none. One a core doesn't send at all fails a check as not sent (`shortDescription is not sent,
expected "A"`), apart from one sent empty. A graph's, an image's and a chart's `decorative` says
whether it is drawn as decoration, `false` when a core doesn't send it. A `<matrixInput>`'s and a
`<fractionInput>`'s `boxesNamed` says whether each of its boxes is sent a name of its own, none
blank and no two the same; their words aren't compared
(`src/test/principles/descriptions.ts`):

```yaml
renders:
    g: { shortDescription: A parabola, decorative: false }
    mx: { boxesNamed: true }
```

A `<slider>` drawn outside a graph is described by what it draws (`value`, `valueShown`, `label`,
`labelHasLatex`, `ticks`, `width`) and by its `shortDescription`, read as an input's is.

An input's description also says how it is presented, each size as the CSS length its renderer
draws it at: a `<textInput>`'s `expanded`, its `width` and, when it is expanded, its `height`
(`300px`, `50%`, `10em`); a `<mathInput>`'s `minWidth` (`120px`); a `<matrixInput>`'s and a
`<fractionInput>`'s `boxWidths`, the least width of each box; and a `<matrixInput>`'s `sizeControls`,
whether they are drawn. Each box's `correctness` is in `boxCorrectness`. A size a core doesn't send
fails the check as not sent:

```yaml
renders:
    ti: { expanded: true, width: "50%", height: "200px" }
    mi: { minWidth: "120px" }
```

A `<chart>`'s drawing is described where the check says `kind: chart`: its axes (`xRange`, `yRange`,
`xNumbers`, `yNumbers`, `xNames`, `xLabel`, `yLabel`), its `bars`, `points`, `lines`, `slices` and `boxes`, each
with its `color`, the values `printed`, its `legend`, its `title`, its `width` and `aspectRatio`, and
what a screen reader says at each mark (`spoken`), described in the principles' README
([Checks](../principles/README.md#checks)) (`src/test/principles/charts.ts`):

```yaml
renders:
    c: { kind: chart, yRange: [0, 80], xNames: [North, South], bars: [{ y: [0, 41] }, { y: [0, 63] }] }
```

What PreFigure draws for a `<graph renderer="prefigure">` is described where the check says `kind:
prefigure`: its `width` and `aspectRatio`, its `xRange` and `yRange`, its axes, their labels and its
`grid`, the objects it `draws`, each with where it is and its style, and what a screen reader says as a
reader steps through it (`spoken`), described in the principles' README
([Checks](../principles/README.md#checks)) (`src/test/principles/prefigureGraphs.ts`):

```yaml
renders:
    g: { kind: prefigure, draws: [{ kind: point, at: [1, 2] }], spoken: { about: 1, text: A point } }
```

A `<sideBySide>` is described by its layout, as percentages of the width: `widths` (one per
panel) and `margins` (the margin before and after each panel), `valigns` (`top`, `middle` or
`bottom`, one per panel) and `gapWidth`, the space left between the panels. An `<image>` and a
`<video>` are described by the CSS length they are drawn at, `width` (`425px`), their `source`
(`null` with none) and a video's `youtube` (`src/test/principles/layout.ts`), and by their
`shortDescription` (above):

```yaml
renders:
    s: { widths: [30, 50], margins: [5, 5], valigns: [top, top], gapWidth: 0 }
    i: { width: 425px, source: a.png, shortDescription: d }
```

### Reference checks

An `expect`, after the load or after a step, may list `references`: a reference's exact value,
written where the document doesn't have it.

```yaml
expect:
    references:
        - { ref: $P.x, value: 2 }
        - { ref: $P.coords, value: "(2,3)" }
        - { ref: $x, at: $sec2, value: 5 }
```

- `ref`: the reference, as an author writes it.
- `at` (optional): where it is written, a path from the root (`$sec2`, `$r[2]`): it means the same
  as writing the reference as the last child of that component, so one case can check that `$x` is
  one thing in one scope and another in another. Without it, the reference is written at the
  document's end. In a repeat (`$r[2]`), it is written in the template, so in every iteration, and
  the check reads the iteration the path names.
- `value`: what it is, exactly: a number at full precision; a math, written as text, compared as
  math through math-expressions (a coordinate that is a number to within a number's tolerance, so a
  rounding error near 0 doesn't count); a boolean or a text as it is; a list, entry by entry.

Before the case's document is loaded, the runner writes each of its reference checks into the
source, in a `<setup>` that is the last child of the element `at` names (or at the document's
end): `<setup><span name="referenceCheck_1">$P.x</span></setup>`. The core loads that source, and
the check reads the span's content after the load and after each step, as live as any reference
in the document. A setup isn't drawn and doesn't change the scope of its parent's other
children, so where `at` names a container (a section, a `<p>`, a graph, a repeat) or is left
out, the document shows what it would without it. The diagnostics the injected text
causes are left out of the case's `diagnostics`, and the others are marked in the case's own
source.

### Limits

- A reference check has no `shows`: what is in a `<setup>` isn't drawn. To check what a reference
  shows, write it in the document and check `shows` or `showsOf`; the runner refuses a reference
  check with `shows`.
- The injected `<setup>` is part of the source the core loads. A document can't use the names
  `referenceCheck_…`; and the document's saved state, on a `reload`, is the state of that source.
- `at` names an element written in the document, a container. A setup in a component made from
  its content may change it, with no diagnostic: on the cells core a `<text>`'s value takes in
  the setup's text, and on the JavaScript core a self-closing `<point>` given a setup loses its
  coordinates. The cells core refuses a setup in a `<math>`, or in a `<point>` with content, with
  an error.
- A reference read in an error (`$P.nonexistent`) draws its error box at the setup's place, so
  the document's `shows` has it there too.
- A math is compared as math-expressions reads text, a word as the product of its letters: `xy`
  and `x y` compare equal. To check that a word is one symbol, check what it shows
  (`\operatorname{xy}`) instead.
- A math with a unit is compared through math-expressions too, but only with a math with the
  same units: write it as math, `value: "$5"` or `value: "5%"`. A number never matches a math with
  a unit, nor a unit a number, so `value: 5` checks that a `$` was taken out, and `value: "0.05"`
  doesn't match `5%`.
- A math shown as LaTeX the comparison can't read (a `\frac`) and a label held only in a property
  (`labelIsName`) aren't seen by `shows`: check a `value` instead. A label that holds a math has
  LaTeX as its `value` (`\(1\)`): check what it shows instead.
- A point's `value` is its coordinates (`coords`), a vector's its displacement, and a list's value is read entry by entry, so
  a list property with no value of its own (the JavaScript core's `$P.xs`) is checked through
  its entries (`$P.xs[1]`, `$P.xs[2]`), or by what it shows.
- Outside a graph, `renders` checks only how a submission's correctness is shown, how a text input
  and a math input are presented, how an input, or the one input in an answer, is labeled, what a
  `<slider>` draws, a list item's marker, what a division, a solution and a hint draw around their
  content, the description a component is drawn with and what it is named by, a side by side's
  layout, an image's and a video's size and source, an `<orbitalDiagram>`'s rows, a
  `<summaryStatistics>`' columns, what a `<chart>` draws, and a `<graph>` itself (its `description`
  among its fields). In a graph, what is rendered is checked, through `renders`, only for a
  `<point>`, a `<vector>`, a `<line>`, a `<lineSegment>`, a `<ray>`, a `<circle>`, a `<polygon>`
  (with a `<triangle>`, a `<rectangle>` and a `<regularPolygon>`), a `<polyline>`, a `<function>`
  (its curve), a `<curve>`, a `<legend>` and what is placed at an anchor (a text, a math, a number,
  a label, an input, a button, an image), an `<angle>`, a `<pegboard>`, a `<slopeField>`, a
  `<vectorField>`, a `<cobwebPolyline>`, and an `<equilibriumPoint>`, an `<equilibriumLine>` and an
  `<equilibriumCurve>`, each as the point, line or curve it is drawn as. A graph drawn in a graph is described by its kind alone, and an off-graph indicator isn't
  described. A graph's tick scale factors aren't described. A few fields are read on their own, in a graph or not
  (`clickable`, `values`, `link`, a graph's `controls`, …), as the principles' README lists them. Grading isn't checked yet.
- `renders` reads what a core sends. A vertex or an endpoint with a coordinate that is blank or
  isn't a number (`(a,4)`) isn't drawn; it is sent with `null` for that coordinate and the other
  kept (`[null, 4]`), as a point's `coords` are. The JavaScript core sends such a vertex of a
  polygon or a polyline as `[null, null]` (#4408). A case checks such a vertex's value with a reference check too.
- A line written as an equation is drawn through two points a core picks, and the cores pick
  different ones, after a drag too: a case checks such a line's `slope`, `equation` and intercepts,
  never the `points` it `renders` or `$l.points`.

## Running them

The cases run with the principle cases (see `TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md` for the
build first):

```bash
cd packages/doenetml-worker-javascript
npx vitest --run src/test/principles/cases.test.ts -t "tags/point.md"
```

`src/test/principles/specCases.test.ts` checks that every case in every spec file parses, and
that each id it names is known.

## The screening records

[screening/](screening/) holds, per tag, where each of the JavaScript core's tests of the tag
went (`screening/<tag>.md`, [point](screening/point.md) the first). A record changes no test: it
says, for each test, whether the spec files check what it checks, and if not, why not.

### A record

Its header names the test files it covers, as a list of links after a `**Covers:**` line (a space
in a file's name is written `%20` in the link):

```markdown
**Covers:**

- [`point.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/point.test.ts)
```

Each covered file has a section, a `##` heading that is the same link, and under it a table with
one row per test of the file, by the line its `it(` is on (for an `it.each(table)(…)`,
`test.for(table)(…)`, `it.skipIf(condition)(…)` or `it.runIf(condition)(…)`, the line it starts
on):

```markdown
| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 102 | point sugar a copy | tag spec case | `point.coordinates: a reference to another point's coordinates`, `INTERACTION-1.2: a coordinate copied from another point passes a drag back to it` | The same document, dragged both ways. | point.coordinates, point.drag |
```

- **Test** is the test's name, exactly, as its source writes it:
  - a string: its text;
  - a template with substitutions, as a loop's test has: its source between the backticks,
    `${…}` kept as written;
  - a variable (an identifier), as in `for (const name of names) it(name, …)`: its name as
    written, so the row's Test is `name`, also where it is written with a type
    (`name as string`);
  - a variable's property, names and dots only, as in `for (const row of rows) it(row.name, …)`:
    as written, so the row's Test is `row.name` (an index, a call or `?.` is no name);
  - an `it.each(table)(name, …)` (or `test.each`, `it.skip.each`, `test.for`, or with a tagged
    template table): one row for the whole `each`, whose name is `name` as written, a string with
    its `%s` or `$var` placeholders, or a template as above;
  - an `it.skipIf(condition)(name, …)` or `it.runIf`: `name`, as for an `it(`;
  - a conditional whose two branches are each one of these, as in
    `` it(gap ? `${title} [gap: ${gap}]` : title, …) ``: the conditional as written, so the row's
    Test is `` gap ? `${title} [gap: ${gap}]` : title ``.

  A line break in the source, with the indentation around it, is written as one space, and a `|`
  as `\|`, so the row stays one row. Spaces at either end of the name are left out. The loop at
  `answer.test.ts:5647`, whose name is
  `` `flag ${typeof flagValue === "string" ? `"${flagValue}"` : String(flagValue)} means no cap` ``,
  is the row:

  ```markdown
  | 5647 | flag ${typeof flagValue === "string" ? `"${flagValue}"` : String(flagValue)} means no cap | … | … | … | internal |
  ```

- **Sorted as** is one of the categories below.
- **Where** names, each in a code span, what the category needs: a case, as the id it checks and
  its name (`` `point.coordinates: a reference to another point's coordinates` ``, or
  `` `INTERACTION-2.4: a drag writing one value twice: the first write wins` ``); a principle or a
  tag statement, by its id (`` `INTERACTION-1.6` ``, `` `point.constraints` ``); another test of the file, by its line and name
  (`` `3411: point constrained to union of lines and attracted to intersections` ``, or, for a name
  with a backtick in it, in a code span of two backticks with a space inside each end:
  ``` `` 5647: flag ${typeof flagValue === "string" ? `"${flagValue}"` : String(flagValue)} means no cap `` ```); a format
  feature from the list below; another spec (`` `<graph>` ``); an issue, written as `#3284`. It may
  name more, such as the cases that check the rest of a test that is open.
- **Why** says, in words, what the test checks and why it is sorted so.
- **Tagged with** is the test's tags, exactly: the ids its `principle(…)` names and the tags written
  beside it (`internal`), not the tier. A test's tags say what it checks; they don't change with its
  category (the suite is frozen). Tags written in the options as anything else are the expression
  as written (see "The check").

### The categories

- **tag spec case**: a case in the tag spec checks it. Name the case.
- **principle case**: a case under a principle checks it. Name the case.
- **principle, no case yet**: a principle states it, but no case checks it. Name the principle.
- **tag statement, no case yet**: a statement of the tag spec states it, but no case checks it.
  Name the statement, by its id (`` `point.constraints` ``).
- **JavaScript internals**: it checks only state that isn't public (a state variable the schema
  doesn't list, the core's components). Check with `npm run trace:internal` where in doubt
  ([AGENTS.md](../../AGENTS.md), "Tagging tests by principle"). A test that also checks something
  public is sorted by that. State a core sends to the renderer (`forRenderer`) isn't internal,
  even where the schema doesn't list it, since what the renderer gets is what a reader gets: a test
  that reads it is sorted by whether `shows` or `renders` can read it, or as needing a format
  feature.
- **duplicate**: it checks nothing another test of the file doesn't. Name that test.
- **open: unstated, checkable now**: no spec states it, and today's case format could check it.
- **open: needs a format feature**: a case can't check it until the format has a feature. Name
  the feature.
- **open: another spec**: it belongs to another tag's spec, or to a principle not yet written.
  Name which.
- **open: pending a decision**: it waits on a decision. Name the issue.

A test that checks several things is sorted by the part least covered, so that a test sorted as a
case is one the cases replace whole: open before a principle or a tag statement with no case, and
those before a case
(among the open: a format feature, then a decision, then another spec, then unstated). The cases
that check the rest are named beside it. A case covers a part when it checks the same behavior,
not necessarily with the same numbers.

### Format features

The features of the case format a row may name, as `open: needs a format feature`:

- `theme`: loading a document in the dark theme.
- `a step that focuses a point`: a focus, which `triggerWhenObjectsFocused` counts.
- `a step that focuses an input`: a focus and a blur of an input, which its `focused` reports.
- `the "submitted" event`: the event a host receives when an answer, a pretzel or a container's
  check work is submitted, with its credit and attempts.
- `accessibility diagnostics`: the `doenet-a…` diagnostics. A case checks them now with
  `accessibility` (a component with no name, DIAGNOSTICS-1.3, and math in a short description,
  `shortDescription.math`); the rows that still name this wait on what no spec states yet, not on
  the format.
- `a drag with a third coordinate`: a drag that gives a point a `z`.
- `a drag of an <endpoint>`: a drag step for that tag, which today drags only a `<point>` and the
  other objects it lists.
- `a renders field`: a field of a drawn component's description that `renders` doesn't compare yet.
- `a drag by one coordinate`: a move that gives only an `x` or only a `y`, which no renderer sends.
- `a drag of one end of a ray`: a move that gives only a ray's endpoint or only its through point,
  which no renderer sends (a reader drags a ray whole).
- `a step that opens a hint`: opening a `<hint>`, as a reader does, which its `open` reports and a
  read-only document still allows.
- `a step that drags a point a circle goes through`: a reader's drag of one of a circle's `through` points
  by itself, which turns or resizes the circle.
- `a step that switches an endpoint`: a reader's click that opens or closes an `<endpoint>` written
  with `switchable`, which its `open` reports.
- `statistics over draws`: a check of how values drawn at random are distributed, over many
  variants or many draws. A case can count how often a pick comes up among a few hundred
  selections of one document, within a range that chance leaves less than once in 100,000
  (CHOICES-2.4); the rows that still name this wait to be screened again, or need more draws.
- `a drag of one vertex of a polygon or an endpoint of a segment`: a drag step that moves one
  vertex of a `<polygon>` or `<polyline>`, or one endpoint of a `<lineSegment>`. The `drag` step
  now has it (`part` a vertex's number, from 1); it stays listed while screening records name it,
  until they are screened again.
- `a path to an unnamed list entry`: a step's or a check's `name` that reaches an entry a list
  made without a name (an entry of a `<collect>` or `<sort>` holding a point), to drag it or read
  what it renders. A name can now go on from a graph to what it draws, `g/point[2]` (the principles'
  README, "A name for what a graph draws"); most rows that still name this
  have an entry drawn outside a graph, by its list, which nothing reaches; those with one in a graph wait on another feature
  they name, and are to be screened again.
- `a check of a value's type`: which type a value has where nothing shown or read tells it
  apart (a number typed `math`), which a reference check compares by value.
- `a document at a URI`: a document that another one copies by its URI (`copy="doenet:abc"`), which a case
  has no place to give.
- `the contrast of a drawn color`: whether text can be read on a color a component is drawn in, such as a
  title's in the dark theme, where no statement says which color it is.
- `a load with a host's initial counters`: a load with the counters a hosting page starts the
  document's numbering at (`initializeCounters`), which the case's `flags` can't set.
- `a load from the variant a document reports`: a `load` step in the variant an earlier load
  reported to its host (its `generatedVariantInfo`), not by index.
- `a step that reports a video's playback`: what a video's player reports to the core as it plays
  (ready with a duration, started, a segment watched, paused, ended, a new source), which no step
  makes, so a case can't read a video's `time`, `duration`, `secondsWatched` or `fractionWatched`
  after it.
- `a step for <matching>`: matching a premise of a `<matching>` to a response, or unmatching it,
  by dragging it or with its controls, and its **Reset**.
- `a step for <cardSort>`: moving a card of a `<cardSort>` onto a pile, onto another card, into a
  new pile or back to the pool, and its **Reset**.
- `a step for <parsons>`: moving a block of a `<parsons>` into its solution column or back, to a
  row, at an indentation, by dragging it or with the keyboard, and its **Reset**.
- `an element's id in the page's markup`: the id a component's element is given in the page, which
  for an unnamed premise, response or card of a `<matching>` or a `<cardSort>`, and what is inside
  it, is a random one, so that the markup doesn't tell the order the items were written in; no
  check reads an element's id.
- `the "answered" event`: the event a host receives when a value is entered in an input, by the
  reader or by the core entering an edit for them, with the response.
- `a reload with other flags`: a `reload` whose host gives other flags than the load's (a document
  made `readOnly` after the reader worked in it); a case's `flags` are the same at every load.
- `a drag of a <boolean> in a graph`: a drag of a `<boolean>` drawn in a graph, by its anchor,
  which the `drag` step doesn't take.
- `a click on a text, or on a bare reference`: a click on a math, an interval or a vector, which the `click`
  step doesn't take; or on what a bare reference draws outside a graph, which has no name for a step to give
  (in a graph, `g/point[2]` names it).
- `one click that reaches two objects`: one gesture of a reader over two objects drawn at one place, which
  sends a click to each; the `click` step clicks one.
- `the whitespace between a container's children`: a space written between two children of a
  container that has no `text` to read (a `<blockQuote>`), which the core sends the renderer as a
  string between them; `shows` reads whitespace alike, space or none, and no `renders` field
  describes such a container.
- `what a document saves`: a check of the saved state itself, what it holds and how large it is, where a
  `reload` step shows only what comes back from it.
- `that something isn't drawn`: a check that a component isn't drawn at all, such as a solution the host
  hides, which `shows` reads as it reads a closed one.
- `every property of every tag`: one check over all the schema lists, that nothing shown holds a word such as
  `null`; a case checks one document.

### The check

`src/test/principles/screening.test.ts` reads every record and fails when:

- a row's line doesn't start a test of that name in its file;
- a row's "Tagged with" isn't the test's tags;
- a test of a covered file isn't listed, or is listed twice, or its name is neither a string, a
  template, a variable nor a variable's property (an expression such as `names[0]`, which a record
  can't list);
- a covered file has no section, or a section names a file the header doesn't cover;
- a row's category isn't one of the above, or doesn't name what it needs;
- what it names doesn't exist: an id the registry doesn't have, a case that doesn't check that id,
  another test that isn't on that line, a feature not in the list.

It reads the test files' source with the TypeScript parser and the spec files' cases, and loads no
core:

```bash
cd packages/doenetml-worker-javascript
npx vitest run src/test/principles/screening.test.ts
```

A test's tags are read from its options (the argument after its name, an `it.each`'s included):
the `tags` written there, or in an object spread into them, the last one written winning
(`{ ...DIAG4, tags: DIAG4.tags }`). The tags are `principle(…)` with ids written as strings, and
strings beside it in an array. A name in either, or the options themselves, may be a `const` of
the same file whose name the file binds nowhere else, in any scope (not as another variable, a
loop's `const`, a parameter, a destructured name, a `catch` variable, a function, a class, an
`enum`, a `namespace` or an import), or a property written in one (`DIAG4.tags`, with
`const DIAG4 = { tags: principle("DIAGNOSTICS-2.4") }`), and is read through it. Tags written any
other way (`listType === "intervalList" ? [] : ["internal"]`) aren't read: the row's "Tagged with"
is then the `tags` value as written (or the options, when no `tags` can be found in them), in the
form of a name above, and is compared whole. A number written in place of the options
(`it(name, 1000, fn)`, a timeout) is no tags. Tags on a `describe` aren't read.

### Every test is screened

Every JavaScript test of a document is listed in a record, so that none is dropped silently on the
way to the cells core. The rule covers each `*.test.ts` and `*.test.tsx` under
`packages/doenetml-worker-javascript/src/test/` (the package's unit tests elsewhere, such as
`src/flatDast/`, aren't), except the files `NOT_SCREENED` in `src/test/principles/screening.ts`
names, each with why:

- `principles/` and `docsExamples/`: the runners of the spec files' cases and of the docs
  examples, and their self-tests;
- `cellsApi/`, `headless/` and `pretext/`: the cells core through the core API, the JavaScript
  core's `HeadlessCore` the cases run through, and the PreTeXt export, which no case checks;
- `perf/`, `drag-bench.test.ts` and `memory-bench.test.ts`: costs, not behavior;
- the files that load no document, testing a module of the JavaScript core (or math-expressions)
  directly, such as `utils/copy.test.ts`: all they check is the JavaScript core's internals. A file
  that loads no document but checks what the cells core must do too (`utils/math.test.ts`,
  `utils/cardSort.test.ts`), or whose tests a principle tags (`utils/oneShownAtLoad.test.ts`), is
  screened like the rest, even if its cases need another harness.

A new test file is covered unless it is added there. Each covered file is either on the allowlist
of files not yet screened, [screening/not-yet-screened.txt](screening/not-yet-screened.txt), one
path from `src/test/` per line, or covered by a record. The same check (`screening.test.ts`) fails
when:

- a covered file is neither on the allowlist nor covered by a record;
- a test of a covered file is listed in no record, or in two (a file's tests may be split among
  sub-tables of its one section, as [answer.md](screening/answer.md) does, but not among records);
- a line of the allowlist names a file that has a record, a file that isn't there, a file
  `NOT_SCREENED` leaves out, or a file listed already;
- a record covers a file `NOT_SCREENED` leaves out, or `NOT_SCREENED` names nothing.

The test's name gives the allowlist's size, which is how many files are left:

```bash
cd packages/doenetml-worker-javascript
npx vitest run src/test/principles/screening.test.ts --reporter=verbose
```

A tag-spec PR that writes a record for a file removes the file's line from the allowlist in the
same PR; the check fails until it does. Two PRs that each remove lines keep both removals when
they merge.
