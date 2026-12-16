# Tag specs

Each file here states what one tag does, `<tag>.md` for `<tag>` ([point.md](point.md) is the
first), as statements with, under each, the cases that check it. The case runner runs
every case on the JavaScript core and the cells core, the same runner as the principle cases'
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
README ([Checks](../principles/README.md#checks)):

```yaml
expect:
    shows: "[graph: point]"
    renders:
        P: { coords: [1, 2], label: A, movable: false, style: { markerStyle: square } }
```

`shows` lists a graph's kinds, `[graph: point, circle]`; `[graph]` matches any graph.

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
  math through math-expressions; a boolean or a text as it is; a list, entry by entry.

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
- A math shown as LaTeX the comparison can't read (a `\frac`) and a label held only in a property
  (`labelIsName`) aren't seen by `shows`: check a `value` instead. A label that holds a math has
  LaTeX as its `value` (`\(1\)`): check what it shows instead.
- A point's `value` is its coordinates (`coords`), and a list's value is read entry by entry, so
  a list property with no value of its own (the JavaScript core's `$P.xs`) is checked through
  its entries (`$P.xs[1]`, `$P.xs[2]`), or by what it shows.
- What is rendered is checked, through `renders`, only for a `<point>`: another graphical
  object has no description yet, and an off-graph indicator isn't described. Grading isn't
  checked yet.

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
went: a case here, a principle case, a gap in a spec filled by a new statement, the JavaScript
core's internals, a duplicate of another test, or open, when nothing states it yet. A record
changes no test.
