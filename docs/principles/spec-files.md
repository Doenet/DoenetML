# Writing spec files

The spec files state what DoenetML does, and under each statement hold the cases that check it,
run on the JavaScript core and the cells core. This guide says where a statement and its cases
go, and how to write them. The format itself is described in [README.md](README.md#cases) (the
case format and its checks) and [../tags/README.md](../tags/README.md) (tag specs). The plan is
#3250.

## Three places, three jobs

| What | Where | Holds |
|---|---|---|
| A **principle** | `docs/principles/<family>.md` | a rule that cuts across tags (`fixed`, a reference, a reload), with an id `FAMILY-t.n` and a tier |
| A **tag statement** | `docs/tags/<tag>.md` | what one tag does: its attributes, properties, actions and edge cases, with an id `<tag>.<slug>` and no tier |
| A **docs expectation** | after an example in `packages/docs-nextra/content` | what the page says that one example shows, and nothing more |

The spec files, principles and tag specs, are the specification: a statement and every case
that checks it, edge cases included, are in one place, and the cores are judged against them. The
author docs are not: they teach authors, with examples, and are independent of the spec files.
A docs page neither restates nor cites a statement, and no statement needs a docs page.

## Where a statement goes

- **Every tag of a kind does it** (every graphical object treats `fixed` the same way; every
  reference to an input is its value): a principle. A tag spec names the principle and doesn't
  restate it.
- **One tag does it** (a `<point>`'s `x` overrides its content's first coordinate): a statement in
  that tag's spec.
- **A docs page says it about an example** ("the point can't be dragged"): the example's
  expectation checks it. If the behavior matters beyond that example, it is also a statement in a
  spec file, with its own cases.

A JavaScript test that checks public behavior no statement states is a gap in the spec. Fill it by
writing the statement, in the words an author uses, and cases that check it. Don't copy what the
JavaScript core does into a case: a case is written from the statement, and a core that disagrees
with it fails it.

## Writing a statement and its cases

- **The statement first.** One paragraph that says what can be relied on, and nothing about how a
  core does it. A case checks the statement it sits under; a case with nothing to check under it
  means the statement is missing.
- **Edge cases belong here.** The odd inputs, the interactions with other tags, what a reload
  keeps: these are cases under the statement, never examples on a docs page.
- **Check what a reader can see.** `shows` for the document's text, `showsOf` for one component,
  `renders` for what a graph draws (style included), `references` for an exact value, steps for
  what a reader does. Name a component (`name="P"`) only where a check or a step needs it.
- **One idiom for where a point is.** `renders` (`coords`) for where a graph draws it, a
  reference check for its exact value. Don't add a `<p>$P</p>` only to read its coordinates
  through `shows`: the case's document is then not the one it means to test. Keep such a readout
  where the case is about what the reference shows.
- **A refused change has a control.** A case that checks that a change was refused (a drag that
  leaves a fixed point where it is, a typed value that snaps back, a click that does nothing) also
  changes something movable in the same document, in a step of its own, of the same kind where it
  can be, and checks that it changed; otherwise it would pass if the refused step were never sent.
  A case whose other steps already change something has its control.
- **A statement says what its cases check.** A case that checks more than its statement says
  (a label's color under a statement about the label's text) belongs under the statement that
  says it, or the statement says it too.
- **A core that fails a case** is listed under the case's `expectedFailures`, with the issue that
  tracks the gap and one line on how it fails. What a core doesn't send its renderers is a gap in
  the core, not something to work around in the case: list it.
- **Run them.** `npx vitest run src/test/principles` in `packages/doenetml-worker-javascript`
  runs every case on both cores; `specCases.test.ts` checks that each case is well formed and
  names known ids.

## Docs expectations

A docs example carries an expectation, a fenced `yaml expect` block right after it, when its page
says what the example shows: its coordinates, its label, its style, what a drag does, what a
reference displays. The block is a case without `doenetML` and `name`, which come from the
example, and without `principle` and `expectedFailures`:

````markdown
```doenet-example
<graph>
  <shortDescription>A point that can't be dragged</shortDescription>
  <point name="P" draggable="false">(1,2)</point>
</graph>
```

```yaml expect
expect:
    shows: "[graph: point]"
    renders:
        P: { coords: [1, 2], movable: false }
```
````

- The docs drop the block from the built page, so readers never see it.
- It checks only what the page says. An example the page says nothing particular about needs
  none: it is still loaded on both cores, and fails on an error.
- A core's known failures of an expectation are listed in the docs-example runner,
  `packages/doenetml-worker-javascript/src/test/docsExamples/knownFailures/expectations/<core>/<page>.json`, with
  the issue and a reason, not on the page: a fix in a core doesn't change a docs page, and a
  reader of the MDX doesn't see failing or edge cases as patterns.
- An animated example is checked at its first state, and after a `wait` step that lets its
  animation run. A reference check is written into the document in an injected `<setup>` for now,
  as in the spec files (#3288).

The docs-authoring skill (`.claude/skills/doenetml-docs-authoring/SKILL.md`) has the rules for
writing one; `npx vitest run src/test/docsExamples/` runs the examples and their expectations.
