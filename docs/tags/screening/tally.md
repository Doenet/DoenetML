# Screening: the `<tally>` tests

Where each of the JavaScript core's `<tally>` and `<binCounts>` tests went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case in the tag
spec, [`tally.md`](../tally.md), or under a principle; a principle or a tag statement with no case
yet; the JavaScript core's internals; a duplicate of another test; or open, with why. A test that
checks several things is sorted by the part least covered, and the cases that check the rest are
named beside it. `src/test/principles/screening.test.ts` checks the record against the tests and
the spec files.

**Covers:**

- [`countoperators.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/countoperators.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The file tests `<tally>` and `<binCounts>`, which has no spec yet: its tests are open. The tests
read what a `<p>` shows, as a case does, and write their items as typed lists (`<numberList>`,
`<textList>`, …), which act as a `<list>` of their type (LISTS' Tier 3). The tests of a value that
matches no declared category wait on a pending decision: whether such values are reported, and at
what level. A `<number>` with no value (`NaN`) among the items is unstated: whether it is a blank.

## [`countoperators.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/countoperators.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 47 | counts the distinct values when no categories are named | tag spec case | `tally.counts: a count for each distinct value, in ascending order`, `tally.counts: booleans and texts` | Words of a list of texts, tallied with `type="text"`: a count for each distinct word, in the order a sort puts them, and `$t.categories` lists them, which the first case checks with maths (`$t.categories[3]`), the second with words. Its `<textList>` is a `<list type="text">` (LISTS' Tier 3). |  |
| 73 | counts declared categories, in the order they were declared | tag spec case | `tally.categories: a count for each category written, in its order`, `tally.categories: the categories read back in the order written, as the items' type` | Declared categories `4 3 2 1`: a count for each in the order written, `0` for one no item equals, which the first case checks; `$t.categories` reads them back in that order, the second. |  |
| 97 | a declared category nothing matches still gets a 0 | tag spec case | `tally.categories: a count for each category written, in its order` | A declared category no item equals counts `0`, in its place: the case's category `4`. |  |
| 116 | the result is an ordinary list | tag spec case | `tally.counts: the counts are numbers, read by an index and a sum` | The counts are numbers: `$t[2]`, their `<sum>` and `<max>`, and a list of numbers made from them. The case reads an index and a sum, which the cells core fails (#4180); the test reads the list's `numbers` from its state. | internal |
| 163 | counts booleans, ordered false before true | tag spec case | `tally.counts: booleans and texts`, `tally.categories: the categories read back in the order written, as the items' type` | Booleans tallied: `false` before `true`, as a sort puts them, which the first case's counts show; `$t.categories` reads them as booleans, the second. |  |
| 187 | an empty list has nothing to count | tag spec case | `tally.counts: no items gives no counts` | A tally of an empty list shows nothing: the case writes no items. |  |
| 203 | values matching no declared category are reported as info | open: unstated, checkable now | `tally.categories` | Values no declared category equals are an info at the tally, with no warning. Pending decision: the info for values matching no declared category. No statement says whether they are reported, nor at what level; the cells core gives none. |  |
| 217 | nothing is reported when every value falls in a category | tag spec case | `tally.categories: a count for each category written, in its order` | With every value in a declared category, nothing is reported: the case's values all fall in its categories, and a case fails on any diagnostic it doesn't list. |  |
| 227 | inferred categories compare the way the list does | open: unstated, checkable now | `tally.counts: plain text is maths, equal and ordered by value` | `2/2` and `1` are one category, counted three times, with no info, which the case checks (`2/2 1` among its items). The test also checks that the category reads back as `2/2`, the first of the equal values written; no statement says which of them names the category. |  |
| 262 | categories are read to match the values, with no type to declare | tag spec case | `tally.categories: the categories read back in the order written, as the items' type`, `tally.categories: a count for each category written, in its order` | Declared categories are read as the items' type with no `type` written: words for a list of texts, booleans for a list of booleans, counted and read back, with no diagnostic. The first case declares categories for texts, booleans and maths, and reads them back; the second counts booleans. |  |
| 306 | bare string children are maths, and words with type text | tag spec case | `tally.counts: plain text is maths, equal and ordered by value`, `tally.counts: booleans and texts` | Plain text is maths, so `10 2 10` gives the categories `2, 10`, ordered by value, which the first case checks; words with `type="text"` are texts, the second. `<tally>apple fig apple</tally>` (maths, products of letters) has no warning. |  |
| 340 | a category written as an expression names the number it evaluates to | open: unstated, checkable now | `tally.categories: a count for each category written, in its order` | `categories="1/2 1"` counts the values `0.5` as halves, which the case checks; the test also checks that `$t.categories` reads back `1/2, 1`, as written, not the numbers `0.5, 1` the categories are read as (`tally.categories` says only how they count). |  |
| 369 | an infinite category counts what an infinite value is | tag statement, no case yet | `tally.categories` | A category written `1/0` or `Infinity` counts an infinite number among the items: the categories are read as the items' type (numbers), which `tally.categories` states; no case writes an infinite category. |  |
| 392 | a complex category counts the complex values equal to it | tag statement, no case yet | `tally.categories`, `tally.categories: a category named twice counts in each place, with a warning` | A category `i` counts the maths equal to `i`, and `i i` counts them in each place with a warning, which the case checks with numbers; a complex category, read as the items' type and equal to the items equal to it, is `tally.categories`'s, with no case. |  |
| 430 | categories given as components keep every digit they have | open: unstated, checkable now | `tally.categories: a count for each category written, in its order` | `categories="$cats"`, a reference to a list of numbers `1/3` and `2/3`, counts the items equal to them by value, not to their rounded display. No statement says what a reference in `categories` is read as. |  |
| 451 | declared categories read back as the type they were written as | tag spec case | `tally.categories: the categories read back in the order written, as the items' type` | Declared categories `true false` with `type="boolean"`, and `x y` with `type="math"`, read back as written, with the counts: the case's booleans and maths. |  |
| 488 | an explicit type reaches the categories however it is spelled | principle case | `NAMES-1.1: an attribute in another case is applied with a warning, for one release`, `tally.categories: the categories read back in the order written, as the items' type` | `Type` and `TYPE` are applied, with warning `w0197`, which the first case checks with another attribute; the tally then counts and reads back its boolean categories as `type` does, the second. |  |
| 532 | a value that is not a number is no category at all | open: unstated, checkable now | `tally.counts` | `<number>x</number>`, a number with no value (`NaN`), is no category and isn't counted, with no diagnostic. `tally.counts` makes a blank no category (LISTS-2.5); no statement says whether a number with no value is a blank, or a value equal to another such number. |  |
| 567 | a value that is not a number matches no declared category | open: unstated, checkable now | `tally.categories` | A number with no value matches no declared category, and is reported as the values matching none are. Pending decision: the info for values matching no declared category. Whether such a number is a blank is unstated too (line 532). |  |
| 596 | recounts when the values change | tag spec case | `tally.follows: the counts follow how many items there are` | Items a repeat makes, more as an input changes, counted into declared categories again: the case's sequence. The case fails on both cores (#4182, #4176). |  |
| 630 | gains and loses counts as the inferred categories change | tag spec case | `tally.follows: a category no item equals any more is dropped, with its count, and comes back`, `tally.follows: the counts follow how many items there are` | Inferred categories, and their counts, are dropped and come back as the items change, which the first case checks; more items, the second. The test reads `$t.categories` whole, which the cells core shows as its first entry only (reported, no issue yet). |  |
| 689 | counts into left-closed bins, with the last bin closed | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 708 | reads bare numbers as values, with no type to declare | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 731 | counts into right-closed bins, with the first bin closed | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 749 | the cumulative-boundary pattern | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 769 | values outside the outermost cut points are not counted | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 795 | an empty sample gives a zero for every bin | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 814 | the result is an ordinary list | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 839 | recounts when the sample changes | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 874 | gains and loses bins as the cut points change | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 944 | omitting bins is a warning | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 959 | fewer than two cut points is a warning | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 971 | non-numeric values are a warning | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 985 | a decreasing cut point is a warning and gives no counts | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 1014 | a cut point that is not a number is a warning and gives no counts | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 1043 | two equal cut points name an empty bin | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 1066 | a value that is not a number lands in no bin | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 1085 | draws to subpopulations to counts | open: another spec | `<cumulativeSum>`, `searchSorted.targets: one place for each target`, `tally.categories: a count for each category written, in its order` | A `<cumulativeSum>` of weights, which has no spec, a `<searchSorted>` of draws in it, one place for each target (the second case), and a tally of the places into declared categories (the third), whose `<sum>` is the number of draws. |  |
| 1125 | binCounts reaches the same answer without the intermediate indices | open: another spec | `<binCounts>` | A `<binCounts>` of the draws into the cumulative weights: `<binCounts>` and `<cumulativeSum>` have no spec. |  |
| 1147 | reads back the cut points, so counts can be labeled | open: another spec | `<binCounts>` | A `<binCounts>`'s `binEdges`, which has no spec. |  |
| 1178 | is empty when no bins were given | open: another spec | `<binCounts>` | A `<binCounts>`'s `binEdges` with no `bins`, which has no spec. |  |
| 1196 | each repeated category counts its own values, and it is a warning | tag spec case | `tally.categories: a category named twice counts in each place, with a warning` | A category named twice is a warning at the tally: the case's. |  |
| 1209 | counts the repeated category the same in each slot | tag spec case | `tally.categories: a category named twice counts in each place, with a warning` | A category named twice counts the same in each of its places: `2, 2, 1`, the case's. |  |
| 1227 | distinct categories raise nothing | tag spec case | `tally.categories: a count for each category written, in its order` | Distinct declared categories are no warning: the case's, which fails on any diagnostic it doesn't list. |  |
| 1240 | inferred categories cannot repeat, so nothing is raised | tag spec case | `tally.counts: a count for each distinct value, in ascending order` | Inferred categories are no warning: the case's, with no diagnostic. |  |
| 1251 | a number beside a text is an error at load, so no list of them is compared as text (TYPES-2.6) | principle case | `TYPES-2.6: a number beside a text in a tally is an error at the tally` | A `<number>` beside `<text>`s is error `e0076` at the tally, which shows an error box in its place: the case's. The test reads the error box through the `<p>`'s children and pins the message's text (Tier 3). | TYPES-2.6, internal |
| 1288 | a declared category spelled NaN does not catch a malformed number | open: unstated, checkable now | `tally.categories` | A declared category `NaN` doesn't count a number with no value. Whether such a number is a blank, or equal to a category read as one, is unstated (line 532). |  |
| 1303 | a genuine text NaN is still counted | tag spec case | `tally.categories: the categories read back in the order written, as the items' type` | A `<text>NaN</text>` counts toward a declared category `NaN`, as any text toward its own: the case's texts. |  |
| 1320 | a zero-width bin at the end still takes the outermost cut point | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 1344 | a zero-width bin between other bins is empty | open: another spec | `<binCounts>` | A `<binCounts>`, which has no spec. |  |
| 1361 | tally declares the number renderer with no children | JavaScript internals |  | It checks only the renderers the core lists for the document (`rendererTypesInDocument`), so that counts appearing later are drawn: a case reads them as shown. | internal |
| 1382 | binCounts declares the number renderer with no children | JavaScript internals |  | It checks only the renderers the core lists for a `<binCounts>` (`rendererTypesInDocument`). | internal |
| 1400 | a count indexes a list, so it is usable as a path index | tag spec case | `tally.counts: the counts are numbers, read by an index and a sum` | A count read as an index into a list of names (`$names[$counts[1]]`): the counts are numbers, read where a number is, which the case checks by an index and a sum; it fails on the cells core (#4180). |  |
