# Screening: the tests of `<lorem>`

Where each of the JavaScript core's tests in `lorem.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`lorem.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/lorem.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against the [`<lorem>`](../lorem.md) spec. They read the words through the
components a `<lorem>` makes, which aren't public; what they check of them, how many there are and that
they stay, is.

## [`lorem.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/lorem.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 12 | paragraphs, sentences, and words | tag spec case | `lorem.count: a lorem writes as many words and sentences as an input says, and none for 0`, `lorem.count: a lorem writes as many paragraphs as an input says, which a collect gathers`, `lorem.count: the words stay when a value they don't read changes, or the same number is entered again, through a reload, and an index picks one of them` | How many words, sentences and paragraphs there are, as inputs change, and an index into each of the three. | internal |
| 153 | changes only with variant | tag spec case | `lorem.words-from-variant: beside a select of three, a lorem adds no variants, and each variant has its own words`, `CHOICES-1.7: a solution, a group, a repeat and a section added around a lorem and selections change neither the words nor the selections` | The same words in every load of a variant, others in another, and the same with a text added before. | internal |
| 348 | $s.${property} after the section | tag spec case | `lorem.count: a section's number says how much, read before or after the section, and through a number`, `lorem.count: a lorem writes as many paragraphs as an input says, which a collect gathers` | How many paragraphs, from a section's number, a text, and its own number, after the section. The case counts words. | internal |
| 363 | $s.${property} before the section | tag spec case | `lorem.count: a section's number says how much, read before or after the section, and through a number` | The same before the section. | internal |
| 380 | words and sentences too, and through a number | tag spec case | `lorem.count: a section's number says how much, read before or after the section, and through a number`, `lorem.count: a number of words that isn't a number is an error at it, and nothing is written` | Words and sentences from a section's number, and through a number. The test also asks that the title of a section is no error there: a text that isn't a number is an error (ATTRIBUTES-1.1), as the second case has it for one written. | internal |
| 397 | the text is kept until a parameter changes | tag spec case | `lorem.count: the words stay when a value they don't read changes, or the same number is entered again, through a reload, and an index picks one of them`, `lorem.count: a lorem writes as many paragraphs as an input says, which a collect gathers` | The words stay when the same number is entered again. A new number gives as many as it says; that all of them are new isn't specified. | internal |
