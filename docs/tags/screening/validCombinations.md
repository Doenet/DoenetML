# Screening: how a selection finds a valid combination

Where each of the JavaScript core's tests in `validCombinations.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`validCombinations.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/validCombinations.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests call the module of the JavaScript core that draws a combination: the numbers of a
`coprime` selection, or those `excludeCombinations` leaves. That a selection finds one where there is
one, and is an error where there is none, is CHOICES-2.4. That each valid combination is as likely as
any other is stated there too, and a case checks it by counting the draws of a few hundred selections
in one document.

The file's `describe` gives every test its tags, `CHOICES-2.4` and `internal`; the check reads only
those written on a test, so the last column is empty.

## [`validCombinations.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/validCombinations.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 29 | finds that a combination exists without looking at every value | JavaScript internals | `CHOICES-2.4: coprime picks that are rare among very many are found in every variant` | How few values are looked at. That one is found among a million pairs is much as in the case. |  |
| 45 | finds that none exists: 6, 10 and 15, two at a time, without a common factor | principle case | `CHOICES-2.5: a selection that can never be made as written, or through a value that can't change, is an error at it in every variant` | The test's numbers, 6, 10 and 15. |  |
| 60 | leaves out excluded values, and repeats only with replacement | tag spec case | `selectFromSequence.exclude-combinations: combinations listed are never drawn, in the order written`, `selectFromSequence.num-to-select: with withReplacement a value may be drawn again` | Values left out are never drawn (the first case leaves out 0), and one is drawn twice only with replacement. |  |
| 86 | draws each valid combination with the same chance | principle case | `CHOICES-2.4: each valid combination is equally likely, with coprime, excludeCombinations and exclude: of 300 draws of each, the pairs counted, half, a tenth and a sixth of the valid ones, come up about that often (by chance outside these ranges less than once in 100 000)`, `selectFromSequence.coprime: the numbers drawn have no common factor, though two may share one, with or without replacement` | The coprime pairs of 1 to 6 are drawn alike. The case counts how often one of the pairs of 1, 2, 4 and 6 comes up; that only coprime ones are drawn is the other's. |  |
| 116 | gives the indices of the values drawn | JavaScript internals |  | The places of the values drawn, which the function gives beside them. |  |
| 130 | counts coprime combinations, and draws each with the same chance | principle case | `CHOICES-2.4: each valid combination is equally likely, with coprime, excludeCombinations and exclude: of 300 draws of each, the pairs counted, half, a tenth and a sixth of the valid ones, come up about that often (by chance outside these ranges less than once in 100 000)`, `selectFromSequence.coprime: the numbers drawn have no common factor, though two may share one, with or without replacement` | Every coprime triple of ten numbers can be drawn, and nothing else, with replacement and without. The cases check pairs and four numbers at a time. |  |
| 181 | draws each coprime combination with the chance its count gives | principle case | `CHOICES-2.4: each valid combination is equally likely, with coprime, excludeCombinations and exclude: of 300 draws of each, the pairs counted, half, a tenth and a sixth of the valid ones, come up about that often (by chance outside these ranges less than once in 100 000)` | Among 1, 2, 4 and 6, half of the coprime pairs begin with 1, so half of the draws do: the case's first selection. |  |
| 204 | finds none when the values have no coprime combination | principle case | `CHOICES-2.5: a selection that can never be made as written, or through a value that can't change, is an error at it in every variant` | The test's numbers, 6, 10 and 15, found another way. |  |
| 214 | draws quickly when coprime combinations are rare among very many | principle case | `CHOICES-2.4: coprime picks that are rare among very many are found in every variant` | Three numbers from 1 and the even numbers to 2000: the second selection of the case. How long it takes is internal. |  |
| 232 | draws quickly from a great many values, all but one even | JavaScript internals | `CHOICES-2.4: coprime picks that are rare among very many are found in every variant` | The same to 400 000, for how long it takes. |  |
| 248 | draws below a bound larger than one number from the generator holds | JavaScript internals |  | How a random whole number is made from the generator's. |  |
| 264 | draws again rather than favour the results below the left-over part | JavaScript internals |  | The same, so that none is favored. |  |
