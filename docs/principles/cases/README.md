# Principle cases

Each file here holds one family's principles as cases: documents, the steps a reader takes, and
what must hold after each, written from the principles in `docs/principles/` and not from what
either core does. Both cores run the same file, through one runner:
`packages/doenetml-worker-javascript/src/test/principles/cases.test.ts`
(`npx vitest run src/test/principles/` in that package). It reaches each core only through the
core-neutral `HeadlessCore` interface of `@doenet/utils`, the JavaScript core's
(`doenetml-worker-javascript/src/headless`) and the cells core's
(`doenetml-worker/src/cells/headless.ts`), and runs every case on each as one Vitest test, under
`Principle cases > <core> core > <file>`, tagged with its principles, not `internal`: a case
states only public behavior.

A case passes when every check holds. A case that a core is known to fail is listed under that
core in `expectedFailures`, with the issue or ADR that explains it. The runner fails on a case
that fails unlisted, **and on a listed case that passes**, so the lists stay true. A core that throws while the
case loads it, reads it or takes a step fails the case, as a check that doesn't hold does. Set
`PRINCIPLE_CASES_REPORT` to a file path to have the runner append each case's result, per core,
to it.

`diagnostics.json` is the first file, for DIAGNOSTICS; `types.json` is TYPES',
`attributes.json` ATTRIBUTES', `properties.json` PROPERTIES', `placement.json` PLACEMENT', `repeats.json` REPEATS', `actions.json` ACTIONS', `answers.json` ANSWERS', `saving.json` SAVING', `interaction.json` INTERACTION', `inheritance.json` INHERITANCE', `values.json` VALUES', `choices.json` CHOICES', `lists.json` LISTS', `copies.json` COPIES', `names.json` NAMES', and `references.json` REFERENCES'.

## Cases in spec files

A case can also be written in a spec file, a tag spec `docs/tags/<tag>.md` or a principle file
`docs/principles/<family>.md`, as YAML in a fence whose info string is `yaml case`, under the
statement it checks. The same runner reads it, in the same format as here written as YAML, and
takes the id of the statement heading above it (`### point-1.2: …`, `### INTERACTION-1.4: …`) as
the case's first id, so the YAML names only other ids it checks, in `principle`. The JSON cases
here haven't moved yet (#3250).

## A case

```json
{
    "principle": ["DIAGNOSTICS-2.2", "DIAGNOSTICS-2.9"],
    "name": "an index from an input out of range is an info that follows the value",
    "doenetML": "<list name=\"l\">1 2 3</list><mathInput name=\"i\" prefill=\"0\"/><p>$l[$i]</p>",
    "expect": {
        "shows": "1, 2, 3 [0] ＿",
        "diagnostics": [{ "level": "info", "marks": "$l[$i]", "code": "doenet-w0104" }]
    },
    "steps": [
        { "do": "typeMath", "name": "i", "value": "2", "expect": { "shows": "1, 2, 3 [2] 2" } }
    ],
    "expectedFailures": {
        "cells": { "ref": "principles-alignment.md §4.3", "reason": "no value-driven diagnostic" }
    }
}
```

- `principle`: the id of the principle the case checks, or a list of ids when one document is the
  example of several. The JavaScript runner tags the test with them.
- `name`: what the case shows, in a few words.
- `doenetML`: the document, as the principle writes it.
- `variants` (optional): run the whole case once per variant index listed, as a principle that
  says "in every variant" asks. Each core is created with it as `variantIndex`. Without it, each
  core loads its default variant.
- `expect`: what must hold after the load.
- `steps` (optional): what the reader does next, each followed by its own `expect`.
- `expectedFailures` (optional): `{ "js": { "ref", "reason" }, "cells": { "ref", "reason" } }`,
  a core's known failure of the case: `ref` the issue (`#2825`), ADR (`ADR 0021`) or document
  section that explains it, `reason` one line on how it fails.

### Steps

| `do` | With | What a reader does |
|---|---|---|
| `typeMath` | `name`, `value` (text) | types `value` into the math input `name` and enters it |
| `typeText` | `name`, `value` (text) | types `value` into the text input `name` and enters it |
| `editText` | `name`, `value` (text) | types `value` into the text input `name` and doesn't enter it: no Enter, and the input keeps focus |
| `setBoolean` | `name`, `value` (`true`, `false`) | checks or unchecks the boolean input `name` |
| `click` | `name` | clicks the button `name` (an `<updateValue>`, `<callAction>` or `<triggerSet>`), or the point `name` |
| `submit` | `name` | clicks the check-work button of the answer `name` |
| `drag` | `name`, `to` | drags the object `name` and lets go: a point to `to`, `[x, y]`; a vector by its head to `to`; a circle by its center to `to`; a whole line or segment until its two points are `to`, `[[x1, y1], [x2, y2]]`; a whole polygon until its vertices are `to`, every one |
| `reload` | | the document is saved, and loaded again from what was saved |
| `load` | `doenetML`, `variant` (both optional) | the document is loaded again with nothing saved: as the case writes it, or as `doenetML`, an edit the author made; in the same variant, or in variant `variant`. Later steps read that DoenetML. A `«name»` bound before keeps its value, so a load in another variant can say what stays the same |

A name is resolved from the document's root, as `$name` would be (`resolvePath`). Each step is
the action a core's own renderer sends for it (`dispatchAction`): for `typeMath`, the JavaScript
core's `updateRawValue` with the LaTeX and then `updateValue`, the cells core's `updateValue`
with the text; for `typeText`, `updateImmediateValue` with the text and then `updateValue` on both; for `editText`, `updateImmediateValue` with the text alone on both; for `setBoolean`, `updateBoolean` on both; for `click`, the button's own action on both
(`updateValue`, `callAction`, `triggerActions`), or a point's `pointClicked`; for `submit`, `submitAnswer` on both; for `drag`, a point's `movePoint` (the cells core's `move`) with `x` and `y`, and on both `moveVector` with `headcoords`, `moveCircle` with `center`, `moveLine` or `moveLineSegment` with `point1coords` and `point2coords`, `movePolygon` with `pointCoords`, as a renderer sends at the end of a drag. `reload` is `serializeState`, then a
new core created with that as its `savedState`; `load` is a new core created with no `savedState`.

### Checks

An `expect` has any of:

- `shows`: what the rendered document shows, in the form below. Left out, it isn't checked.
- `diagnostics`: every diagnostic the document reports now, in any order. Each is
  `{ "level", "marks" }`, with `"quotes"` where the case checks DIAGNOSTICS-2.3:
    - `level`: `error`, `warning` or `info`.
    - `marks`: the exact source text the diagnostic is attached to: a reference (`$l[$i]`), an
      attribute (`foo="1"`), or a whole tag, its content included.
    - `quotes` (optional): text the message must contain, only what DIAGNOSTICS-2.3 asks for: the
      reference as the author wrote it (`$l[0]`, `$$f(2)`) and the author's tag or attribute
      (`<repeat>`). A message's other wording is not checked.
    - `code` (optional): today's code for the situation, a note for readers. **No runner compares
      it**: which code a situation gets, and a message's wording, can change without failing a
      case.

  Left out, or empty, the document must report none. Accessibility diagnostics (`doenet-a…`) are
  left out on both sides: no case says anything about them. A diagnostic's `marks` is the source
  text between the offsets of the `position` the core reports with it (`getDiagnostics`).

- `showsOf`: what single drawn components show, each `{ "name", "shows" }`: `name` the
  component, a path from the root as a step's name is (`p`, `sec.p`, `r[2].m`); `shows` what that
  component's part of the document shows, in the form below. A component the document draws no
  element for (in a `<setup>`, hidden, inside something hidden, or drawing only its children, as
  a `<group>` does) fails the check. A component inside a graph is read from what its element is
  sent with, which the cores don't send alike: check its value instead.

- `references`: what references are, written where the document doesn't have them, each
  `{ "ref", "at", "value" }`:
    - `ref`: the reference, as an author writes it (`$P.x`, `$m.x[3].y`).
    - `at` (optional): where it is written, a path from the root (`$sec2`, `$r[2]`). It means
      the same as writing the reference as the last child of that component, so one case can
      check that `$x` is one thing in one scope and another in another. Without it, the reference
      is written at the end of the document. `at` names an element written in the document, a
      container (a section, a `<p>`, a graph, a repeat): a setup in a component made from its
      content may change it with no diagnostic (on the cells core a `<text>`'s value takes in the
      setup's text; on the JavaScript core a self-closing `<point>` loses its coordinates). In a
      repeat, the reference is written in the template and read
      in the iteration the path names.
    - `value`: what it is, exactly, compared in a form both cores share: a number at
      full precision (`32.252609`, where `shows` would read `32`); a math, written as text,
      compared as math through math-expressions (`"(2,3)"`); a boolean or a text as it is; a
      list, entry by entry (`[2, 3]`).

  Before the document is loaded, the runner writes each of the case's reference checks into the
  source, in a `<setup>` that is the last child of the element `at` names, or at the document's
  end (`<setup><span name="referenceCheck_1">$P.x</span></setup>`), and loads that source; a check
  reads the values of what the span holds (`getChildren`, `readProperties`), after the load and
  after each step. A setup isn't drawn, so a reference check has no `shows` (the runner refuses
  one): write the reference in the document and check `shows` or `showsOf`. The injected setup is
  part of the source the core loads: what it saves on a `reload` is that source's state, a
  reference in error draws its error box at the setup's place, and the diagnostics the injected
  text causes are left out of `diagnostics`, the others marked in the case's own source.

### `shows`

The rendered document as one line of text, in document order:

- Text is as written. **Whitespace and commas are ignored** when comparing, so `1, 2, 3 [0] ＿`
  is `123[0]＿`: how a list separates its entries, or how a math spaces its terms, is not what
  these cases check.
- A value (a math, a number, a text, a list) shows its text, `＿` for a blank.
- An input shows its value in brackets: `[2]`, `[]` when empty, `[true]` for a checked boolean
  input.
- A `<graph>` and an `<answer>` show as `[graph]` and `[answer]`: a reader works with them, and
  their content is not text.
- An error box shows as `⟦` its code, without `doenet-`, `⟧`: `⟦e0104⟧`, or `⟦⟧`. The code is a
  note for readers: every error box compares as `⟦⟧`, so a case checks where an error box is, not which code it
  shows.
- An error box is where the document draws it: in place of a child in error, before content that isn't
  shown, after a tag. An error box the core draws inside a value, an input, a graph or an answer shows
  right after it, since none of them shows an error box among its own content.
- Content not shown (hidden, a `<setup>`, a case not chosen) shows nothing, but an error box drawn at its
  place shows there.

- A value the DoenetML leaves to chance, such as a random draw, is written `«a»` (any word
  between `«` and `»`): it stands for any text, the same text wherever `«a»` appears in the case's checks, after
  the load and after every step, in one variant. So `«a» |«a»|` holds for `595 |595|` and not for
  `595 |596|`.

So `<p>a <bogus/> b</p><p>c</p>` shows `a ⟦e0002⟧ b c`, and
`<math>1 + $nothing</math><p>c</p>` shows `1 + ＿ ⟦e0104⟧ c`.

The runner computes this the same way for both cores, by one function (`shows.ts`, beside the
runner), from what each core gives its renderers: the document as flat DAST (`getFlatDast`). A
`shows` states the whole document, so a case states what the rest of the document shows as well,
and a principle that speaks of one part (DIAGNOSTICS-2.4's "the `<p>` shows `＿`") has its other
parts filled in from the principles that cover them.
