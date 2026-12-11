# Principle cases

Each file here holds one family's principles as cases: documents, the steps a reader takes, and
what must hold after each, written from the principles in `docs/principles/` and not from what
either core does. Both cores run the same file:

- the JavaScript core: `packages/doenetml-worker-javascript/src/test/principles/cases.test.ts`, one
  Vitest test per case, tagged with its principles, not `internal`: a case states only public
  behavior, and the runner is the core's driver layer (`npx vitest run src/test/principles/`);
- the cells core: `packages/cells-core/crates/cells-core/tests/principle_cases.rs`, one Cargo test
  that runs every case and prints each result
  (`cargo test -p cells-core --test principle_cases -- --nocapture`).

A case passes when every check holds. A case that a core is known to fail is listed under that
core in `expectedFailures`, with the issue or ADR that explains it. Each runner fails on a case
that fails unlisted, **and on a listed case that passes**, so the lists stay true.

`diagnostics.json` is the first file, for DIAGNOSTICS.

## A case

```json
{
    "principle": ["DIAGNOSTICS-2.2", "DIAGNOSTICS-2.9"],
    "name": "an index from an input out of range is an info that follows the value",
    "doenetML": "<mathList name=\"l\">1 2 3</mathList><mathInput name=\"i\" prefill=\"0\"/><p>$l[$i]</p>",
    "expect": {
        "shows": "1, 2, 3 [0] ＿",
        "diagnostics": [{ "level": "info", "marks": "$l[$i]", "code": "doenet-w0104" }]
    },
    "steps": [
        { "do": "typeMath", "name": "i", "value": "2", "expect": { "shows": "1, 2, 3 [2] 2" } }
    ],
    "expectedFailures": {
        "cells": { "ref": "principles-alignment.md §6.4", "reason": "`<mathList>` is an unknown tag" }
    }
}
```

- `principle`: the id of the principle the case checks, or a list of ids when one document is the
  example of several. The JavaScript runner tags the test with them.
- `name`: what the case shows, in a few words.
- `doenetML`: the document, as the principle writes it.
- `variants` (optional): run the whole case once per variant index listed, as a principle that
  says "in every variant" asks. The JavaScript core takes it as `requestedVariantIndex`, the cells
  core as `LoadOptions::variant`. Without it, each core loads its default variant.
- `expect`: what must hold after the load.
- `steps` (optional): what the reader does next, each followed by its own `expect`.
- `expectedFailures` (optional): `{ "js": { "ref", "reason" }, "cells": { "ref", "reason" } }`,
  a core's known failure of the case: `ref` the issue (`#2825`), ADR (`ADR 0021`) or document
  section that explains it, `reason` one line on how it fails.

### Steps

| `do` | With | What a reader does |
|---|---|---|
| `typeMath` | `name`, `value` (text) | types `value` into the math input `name` and enters it |
| `setBoolean` | `name`, `value` (`true`, `false`) | checks or unchecks the boolean input `name` |
| `reload` | | the document is saved, and loaded again from what was saved |

A name is resolved from the document's root, as `$name` would be.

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
  left out on both sides: no case says anything about them.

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
  note for readers: every box compares as `⟦⟧`, so a case checks where a box is, not which code it
  shows.
- A box is where the document draws it: in place of a child in error, before content that isn't
  shown, after a tag. A box the core draws inside a value, an input, a graph or an answer shows
  right after it, since none of them shows a box among its own content.
- Content not shown (hidden, a `<setup>`, a case not chosen) shows nothing, but a box drawn at its
  place shows there.

So `<p>a <bogus/> b</p><p>c</p>` shows `a ⟦e0002⟧ b c`, and
`<math>1 + $nothing</math><p>c</p>` shows `1 + ＿ ⟦e0104⟧ c`.

Each runner computes this from what its core gives a viewer: the JavaScript core's renderer
instructions and state, the cells core's component table, `rendered_text` and `error_boxes`. A
`shows` states the whole document, so a case states what the rest of the document shows as well,
and a principle that speaks of one part (DIAGNOSTICS-2.4's "the `<p>` shows `＿`") has its other
parts filled in from the principles that cover them.
