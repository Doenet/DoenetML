# Screening: the `<summaryStatistics>` tests

Where each of the JavaScript core's `<summaryStatistics>` tests went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case in a tag spec or
under a principle; a principle or a tag statement with no case yet; the JavaScript core's
internals; a duplicate of another test; or open, with why. A test that checks several things is
sorted by the part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`summarystatistics.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/summarystatistics.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

`<summaryStatistics>` has no spec, so each test that reads a statistic is open for one, even where
the value is the one a tag of the same name gives ([`mean.md`](../mean.md),
[`median.md`](../median.md), [`variance.md`](../variance.md),
[`standardDeviation.md`](../standardDeviation.md), [`sum.md`](../sum.md), [`min.md`](../min.md),
[`max.md`](../max.md)): those cases are named beside it. Its rules differ from those tags' in
places, which its spec will have to state: an item with no numerical value, or an infinite one, is
left out rather than kept in an expression, and the sample variance of one value is `0`, not
`NaN`. Its statistics (`mean`, `count`, `statisticsToDisplay`, …) are public; `summaryStatistics`,
the strings the table draws, is not, and the tests that read only it are internals.

## [`summarystatistics.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/summarystatistics.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 24 | summarizes number children | open: another spec | `<summaryStatistics>`, `mean.value: numbers give a number`, `median.middle: the middle value, or the mean of the two middle ones, whatever the order written`, `min.value: the smallest of numbers`, `max.value: the largest of numbers`, `sum.value: numbers give a number, shown with the default rounding` | The count, sum, mean, minimum, maximum, median and range of four numbers, read as the table's properties. Each value is the one the tag of the same name gives (the cases named), but these are properties of a `<summaryStatistics>`, which has no spec. |  |
| 40 | summarizes math children by their numeric value | open: another spec | `<summaryStatistics>` | Maths with a numerical value (`1+1`, `3^2`) summarized by it: its count, sum and maximum. |  |
| 52 | summarizes a referenced list | open: another spec | `<summaryStatistics>`, `LISTS-2.5` | A list among the items is its entries (LISTS-2.5, which names the tags that compute over a list), here for the table's count and mean. |  |
| 62 | summarizes the output of a counting operator | open: another spec | `<summaryStatistics>` | The counts a `<tally>` gives, summarized: count, sum, minimum and maximum of them. |  |
| 78 | recomputes when the values change | open: another spec | `<summaryStatistics>` | The count and sum follow a `<repeatForSequence>` whose length follows an input. |  |
| 107 | treats a non-numeric value as missing | open: another spec | `<summaryStatistics>`, `mean.value: items with no numerical value give an expression, a blank included` | An item with no numerical value (`x`) is left out of the count and the sum, where a `<sum>` or `<mean>` gives an expression of it: the table's own rule, which no spec states. |  |
| 121 | counts a text child only when it reads as a number | open: another spec | `<summaryStatistics>` | A `<text>` among the numbers is counted only when it reads as a number, with no warning either way. That conflicts with LISTS-2.5, which makes items of two types an error at load at a tag that computes over a list; a `<summaryStatistics>` spec would state it so. |  |
| 154 | uses the sample formulas for variance, stdev and stderr | open: another spec | `<summaryStatistics>`, `variance.sample: the sample variance, or the population's`, `standardDeviation.sample: the sample standard deviation, or the population's` | The table's variance and standard deviation are a sample's, as `<variance>` and `<standardDeviation>` give (the cases named), and its standard error, which no tag gives. |  |
| 171 | reports nothing for an empty list rather than failing | open: another spec | `<summaryStatistics>`, `VALUES-2.3` | No items: a count of 0 and every other statistic `null`. VALUES-2.3 makes a property with no value a blank, which a reference shows (the test at line 640); what `<sum>`, `<mean>` and the rest give with no items is decided (`sum.value`, `mean.value`: `0` for a sum, a blank for the others), and a summary's own rule is its spec's to state. |  |
| 196 | ignores a value that is not finite | open: another spec | `<summaryStatistics>` | An infinite item (`1/0`) is left out of the count, the maximum and the mean. |  |
| 212 | summarizes a single value | open: another spec | `<summaryStatistics>`, `variance.sample: one item has no sample variance, and a population variance of 0` | Every statistic of one value. Its sample variance, standard deviation and standard error are `0`, where `<variance>` and `<standardDeviation>` of one item give `NaN` (the case named): the table's own rule, which no spec states. |  |
| 234 | summarizes values that are all the same | open: another spec | `<summaryStatistics>` | The mean, median, range and spreads of three equal values. |  |
| 249 | takes the median and quartiles of an even count between values | open: another spec | `<summaryStatistics>`, `median.middle: the middle value, or the mean of the two middle ones, whatever the order written` | The median of an even count is the mean of the middle two, as a `<median>`'s (the case named); the quartiles, which no tag gives, are interpolated. |  |
| 261 | takes the median of an odd count at a value | open: another spec | `<summaryStatistics>`, `median.middle: the middle value, or the mean of the two middle ones, whatever the order written` | The median and quartiles of an odd count, at values. |  |
| 273 | takes the median of a column at the top of the double range | open: another spec | `<summaryStatistics>` | The median of two values whose sum overflows a double is still halfway between them. |  |
| 285 | takes the median of a column at the bottom of the double range | open: another spec | `<summaryStatistics>` | The median of two copies of the smallest double is that double, not `0`. |  |
| 299 | takes the median of readings that agree to twelve digits | open: another spec | `<summaryStatistics>` | Values that differ past the twelfth digit are ordered by value, not judged equal, for the median. |  |
| 312 | does not depend on the order the values are given in | open: another spec | `<summaryStatistics>`, `median.middle: the middle value, or the mean of the two middle ones, whatever the order written` | The median, a quartile, the minimum and the maximum of values written out of order. |  |
| 327 | shows a default selection | open: another spec | `<summaryStatistics>` | The statistics a table shows with no `statisticsToDisplay`, read from its public `statisticsToDisplay`. |  |
| 344 | honors a named selection, in the canonical order | open: another spec | `<summaryStatistics>` | A `statisticsToDisplay` of two, kept in the table's own order: the public `statisticsToDisplay`, and the keys of `summaryStatistics`, the table's private display strings. | internal |
| 368 | adds to the default selection rather than replacing it | open: another spec | `<summaryStatistics>` | `default` beside another statistic shows both. |  |
| 390 | selects the five-number summary by name | open: another spec | `<summaryStatistics>` | `fiveNumberSummary` names the five statistics a box plot draws. |  |
| 410 | combines the five-number summary with a statistic named beside it | open: another spec | `<summaryStatistics>` | `fiveNumberSummary` beside `mean`, in the table's order. |  |
| 430 | shows every statistic for `all` | open: another spec | `<summaryStatistics>` | `all` selects every statistic; the sum and range are read as public properties as well as from `summaryStatistics`, the private display strings. | internal |
| 454 | rounds the displayed values but not the count | open: another spec | `<summaryStatistics>` | `displayDigits` rounds the displayed mean, read from the private `summaryStatistics`; the public `mean` keeps every digit. | internal |
| 472 | never rounds the count | JavaScript internals |  | It reads only `summaryStatistics.count`, the table's private display value: the test at line 608 checks a reference to the count, which is public. | internal |
| 484 | honors displayDecimals as well as displayDigits | JavaScript internals |  | It reads only `summaryStatistics`, the table's private display strings. | internal |
| 498 | pads the displayed values when asked to | JavaScript internals |  | It reads only `summaryStatistics`, the table's private display strings. | internal |
| 516 | writes a small value out in full when asked to | JavaScript internals |  | It reads only `summaryStatistics`, the table's private display strings. | internal |
| 530 | shows a small value as zero when asked to | JavaScript internals |  | It reads only `summaryStatistics`, the table's private display strings. | internal |
| 550 | are readable from elsewhere in the document | open: another spec | `<summaryStatistics>` | `$s.mean` and `$s.count` shown in a `<p>`. |  |
| 575 | carry the display setting the table carries | open: another spec | `<summaryStatistics>` | A reference to the mean is rounded by the table's `displayDigits`; one to the count is a whole number. |  |
| 608 | does not round a referenced count either | open: another spec | `<summaryStatistics>` | A reference to a count of 123 isn't rounded by `displayDigits="2"`. |  |
| 640 | read as missing where there is no value | open: another spec | `<summaryStatistics>`, `VALUES-2.3` | A reference to the mean of no items shows a blank, as VALUES-2.3 makes a property with no value; the count of none is `0`, which no spec states. |  |
| 669 | summarizes bare numbers | open: another spec | `<summaryStatistics>`, `LISTS-2.5` | Plain numbers written as the items, found as a `<list>`'s are (LISTS-2.5): the mean, count, minimum and maximum. |  |
| 682 | evaluates a bare fraction rather than dropping it | open: another spec | `<summaryStatistics>` | Plain `1/2 3/2` as the items: their mean and count. |  |
| 695 | mixes bare numbers with element children | open: another spec | `<summaryStatistics>`, `LISTS-2.5` | Plain numbers beside a `<number>` are items with it (LISTS-2.5): their mean and count. |  |
