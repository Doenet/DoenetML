# Tag specs

Each file here states what one tag does, `<tag>.md` for `<tag>` ([point.md](point.md) is the
first), as numbered statements with, under each, the cases that check it. The case runner runs
every case on the JavaScript core and the cells core, the same runner as the principle cases'
(`packages/doenetml-worker-javascript/src/test/principles/cases.test.ts`, under
`Principle cases > <core> core > tags/<tag>.md`). The plan is #3250.

What one tag does is stated here; what every tag of a kind does (`fixed`, a drag passing back, a
reference) is stated by the [principles](../principles/README.md), and a tag spec names the
principle rather than restating it. The author docs (`packages/docs-nextra`) say what authors are
told, with examples; the edge cases are here, not there.

## A statement

```markdown
### point-1.3: `x`, `y` and `z` come first, then `coords` or `xs`, then the content

**Statement.** One paragraph, in the words an author uses, saying what can be relied on.
```

- **Id: `tag-t.n`.** The tag as an author writes it (`point`, `lineSegment`), which is also the
  file's name; the tier `t`; and the statement's number among the tag's statements of that tier,
  from 1. A new statement takes the next free number. The tag starts with a lowercase letter, so
  an id never looks like a principle's (`INTERACTION-1.4`).
- **Tier 1** is what authors are told: what a reference page says or should say. **Tier 2** is an
  invariant that follows from tier 1 and the principles, which authors aren't told in so many
  words. As for the principles, a new core must pass tier 1 and should hold tier 2.
- **Statement:** says nothing about any core, so either can be checked against it. Where it rests
  on a principle, it names the principle's id.

The registry (`src/test/principles/registry.ts`) reads the headings, so a statement's id is a
Vitest tag at once, and a JavaScript test may name it, `{ tags: principle("point-1.3") }`. The
registry test checks that each id appears once, in its tag's file, numbered 1, 2, 3, … per tier,
and that no heading looks like an id without being one.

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

It is the format of the principle cases ([cases/README.md](../principles/cases/README.md)), written
as YAML: `name`, `doenetML`, `expect`, `steps`, `variants` and `expectedFailures` mean what they
mean there, and a case moves between the two mechanically. What differs:

- **The id comes from the heading.** The case checks the statement it sits under, whose id is its
  first. `principle`, if given, names more ids it checks too (`principle: INTERACTION-1.2`). A
  case under no statement heading is an error.
- **Quote what YAML would read otherwise.** `shows: [graph]` is a YAML list and `shows: true` a
  boolean: write `shows: "[graph]"`. The runner refuses a `shows` that isn't text, and any key it
  doesn't know.
- **Write a document of more than one line as a block**, `doenetML: |`, indented. Its trailing
  line break changes nothing a case checks.

`steps` are a list, each with its own `expect`:

```yaml
steps:
    - do: drag
      name: P
      to: [3, -4]
      expect: { shows: "[graph]" }
    - do: reload
      expect: { shows: "[graph]" }
```

`expectedFailures` name a core that fails the case, with the issue that explains it; the runner
fails a listed case that passes:

```yaml
expectedFailures:
    cells: { ref: "#3163", reason: "a point has two coordinates: three are refused" }
```

### Reference checks

An `expect`, after the load or after a step, may list `references`: what a reference shows, or
its exact value, written where the document doesn't have it.

```yaml
expect:
    references:
        - { ref: $P.x, shows: "2", value: 2 }
        - { ref: $P.coords, value: "(2,3)" }
        - { ref: $x, at: $sec2, shows: "5" }
```

- `ref`: the reference, as an author writes it.
- `at` (optional): where it is written, a path from the root (`$sec2`, `$r[2]`): it means the same
  as writing the reference as the last child of that component, so one case can check that `$x` is
  one thing in one scope and another in another. Without it, the reference is written at the
  document's end. `at` names a component whose content may hold a `<span>`.
- `shows`: what it shows, compared as a case's `shows` is.
- `value`: what it is, exactly: a number at full precision; a math, written as text, compared as
  math through math-expressions; a boolean or a text as it is; a list, entry by entry.

The check doesn't change the document: the core reads it through `HeadlessCore.showReference`,
which writes the reference into the source, in a `<span name="showReference_">`, and loads that
in a second core from the first one's saved state. So a reference check sees the document as a
reload would restore it: an edit typed and not entered reads as entered (SAVING-2.4), even while
the document doesn't show it entered. On the JavaScript core, after an `editText` of `ti` to
`hello`, the document's `<p>$ti</p>` shows nothing while a reference check of `$ti` shows `hello`.
What the document shows before the edit is entered is checked with `shows`.

### Limits

- A reference check costs a load: each one makes a second core. Keep them to what `shows` can't
  say.
- With `at` in a repeat (`at: $r[2]`), the reference is written in the repeat's template, so in
  every iteration, and on the JavaScript core the second core loses what was done in the
  iterations after the first (a drag of `$r[2].P` reads as not done). The cells core keeps it.
- `shows` reads the text a component shows. Math shown as LaTeX the comparison can't read (a
  `\frac`) and a label held only in a property (`labelIsName`) aren't seen: check a `value`
  instead.
- A point's `value` is its coordinates (`coords`), and a list's value is read entry by entry, so
  a list property with no value of its own (the JavaScript core's `$P.xs`) is checked through
  its entries (`$P.x1`, `$P.x2`).
- What is rendered (a label's position, a style, an off-graph indicator) and grading aren't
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
