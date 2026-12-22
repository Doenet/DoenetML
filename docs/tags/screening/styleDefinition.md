# Screening: the `<styleDefinition>` tests

Where each of the JavaScript core's `<styleDefinition>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`styleDefinition.md`](../styleDefinition.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`styledefinition.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/styledefinition.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Every test reads what a definition changes through the point's `styleDescription`, a word made
from the style's colors, which no spec states yet: the descriptions and their words are for a
later spec. That the definition applies where the test writes it is checked by the cases named
beside each.

## [`styledefinition.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/styledefinition.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 9 | child of document | open: another spec | `styleDescription`, the style descriptions, a spec to write; `styleDefinition.scope: a definition styles its division, before or after it, and the divisions in it, which may change it again; not outside` | Reads `$P.styleDescription` ("green") after a definition written directly in the document. That a definition there applies is checked by the scope case; the word isn't. | |
| 24 | In setup | open: another spec | `styleDescription`, the style descriptions, a spec to write; `styleDefinition.scope: a definition styles its division, before or after it, and the divisions in it, which may change it again; not outside` | The same, the definition in a `<setup>`. | |
| 41 | Section overrides document | open: another spec | `styleDescription`, the style descriptions, a spec to write; `styleDefinition.scope: a definition styles its division, before or after it, and the divisions in it, which may change it again; not outside`; `styleDefinition.values: text that is no color is an error, and the style keeps its own color` | A section's definition changes style 1 in it, a sibling section keeps the document's, a section's setup definition applies; read through the description word. The third section writes `markerColor="yello"`, which is no color: the test expects it repeated as the word, where `styleDefinition.values` makes it an error. | |
| 81 | Last wins | open: another spec | `styleDescription`, the style descriptions, a spec to write; `styleDefinition.order: definitions of one style apply in document order, each over the last, a setup's before or after` | Two definitions of style 1 in a setup: the later's color, read through the description word. | |
| 99 | obtain color word from hex value | open: another spec | `styleDescription`, the style descriptions, a spec to write | The description word made from a hex color (`#dd7f14` is orange). | |
| 114 | override color word from hex value | open: another spec | `styleDescription`, the style descriptions, a spec to write | A `markerColorWord` written replaces the word made from the color. | |
