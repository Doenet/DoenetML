# Screening: the pluralize tests

Where each of the JavaScript core's `<pluralize>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in a tag spec or under a
principle; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`pluralize.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/pluralize.test.ts)

The last column is the tags each test carries; none carries any. The tests are screened against the
[`<pluralize>`](../pluralize.md) spec. Two things they check are its open items: a word that
isn't a noun (`only`), and a phrase of several counts and nouns, which the reference page doesn't
describe and the cores treat differently.

## [`pluralize.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/pluralize.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | number followed by noun | tag spec case | `pluralize.count: a count other than 1, in digits or words, makes the noun plural` | Counts in words and digits, `0.5` and `one thousand`, before a noun: the case, the same nine. |  |
| 56 | single word | open: unstated, checkable now | `pluralize.noun: one noun is made plural` | Five nouns made plural, irregulars included: the case. The sixth word, `only`, isn't a noun and is kept; the cells core makes it `onlies`, and the spec leaves a word that isn't a noun open. |  |
| 90 | number followed by noun with plural form | tag spec case | `pluralize.plural-form: pluralForm replaces a noun that is to be plural` | `pluralForm` put in place of a noun after a count other than 1, and not after `1` or `one`: the case. |  |
| 136 | single word, with plural form | open: unstated, checkable now | `pluralize.plural-form: pluralForm replaces a noun that is to be plural` | Five nouns replaced by `pluralForm`: the case, with two nouns. The sixth word, `only`, isn't a noun; both cores replace it too, but the spec leaves a word that isn't a noun open. |  |
| 170 | number followed by noun, based on number | tag spec case | `pluralize.based-on-number: basedOnNumber decides, whatever the count` | `basedOnNumber` decides over the count in the text: the case. |  |
| 216 | single word, based on number | open: unstated, checkable now | `pluralize.based-on-number: basedOnNumber decides, whatever the count` | One noun with `basedOnNumber` `1` kept, and another number (`1.6`, `0`, `0.5`, `-1`) plural: the case. `only` with `basedOnNumber="3"` is kept on the JavaScript core and `onlies` on the cells core, an open item. |  |
| 274 | phrases | open: unstated, checkable now | #3005 | Phrases of several counts and nouns, each noun plural by the count before it. The reference page describes one noun, or a count and a noun; the cells core refuses a phrase (#3005), and the spec leaves it open. |  |
| 293 | dynamic | open: unstated, checkable now | #3005, `pluralize.count: a count from a reference is read as written, and followed` | A phrase of two counts from text inputs and two nouns, followed as the counts change, `-1` and `-2` plural. A count from a reference followed is the case; a phrase is an open item, as at 274. |  |
