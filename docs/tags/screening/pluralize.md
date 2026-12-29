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
| 56 | single word | tag spec case | `pluralize.noun: one noun is made plural`, `pluralize.noun: a word that isn't a noun stays as it is` | Five nouns made plural, irregulars included: the case. The sixth word, `only`, isn't a noun and is kept: the second case (the cells core makes it `onlies`, #5248). |  |
| 90 | number followed by noun with plural form | tag spec case | `pluralize.plural-form: pluralForm replaces a noun that is to be plural` | `pluralForm` put in place of a noun after a count other than 1, and not after `1` or `one`: the case. |  |
| 136 | single word, with plural form | open: unstated, checkable now | `pluralize.plural-form: pluralForm replaces a noun that is to be plural`, `pluralize.noun: a word that isn't a noun stays as it is` | Five nouns replaced by `pluralForm`: the case, with two nouns. The sixth word, `only`, isn't a noun; both cores replace it too, though a word that isn't a noun stays as it is without `pluralForm` (the second case); what `pluralForm` does to one isn't stated. |  |
| 170 | number followed by noun, based on number | tag spec case | `pluralize.based-on-number: basedOnNumber decides, whatever the count` | `basedOnNumber` decides over the count in the text: the case. |  |
| 216 | single word, based on number | tag spec case | `pluralize.based-on-number: basedOnNumber decides, whatever the count`, `pluralize.noun: a word that isn't a noun stays as it is` | One noun with `basedOnNumber` `1` kept, and another number (`1.6`, `0`, `0.5`, `-1`) plural: the case. `only` with `basedOnNumber="3"` is kept, as the second case has it for a word that isn't a noun. |  |
| 274 | phrases | tag spec case | `pluralize.count: of several counts and nouns, each noun follows the count before it` | Phrases of several counts and nouns, each noun plural by the count before it: the case, which the cells core refuses (#3005). |  |
| 293 | dynamic | tag spec case | `pluralize.count: of several counts and nouns, each noun follows the count before it`, `pluralize.count: a count from a reference is read as written, and followed` | A phrase of two counts from text inputs and two nouns, followed as the counts change, `-1` and `-2` plural: a phrase, and a count from a reference followed, are the cases. |  |
