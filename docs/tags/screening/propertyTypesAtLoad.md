# Screening: the tests of a property's type at load

Where each of the JavaScript core's tests in [`property_types_at_load.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/property_types_at_load.test.ts) went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories). A test that checks several
things is sorted by the part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`property_types_at_load.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/property_types_at_load.test.ts)

Most of these tests make a tag from a property and read whether it is an error at load, which says
the type the property was given then (TYPES-2.1): a `<point>` can be made from a math, and not from a
number or a text. The others check mainly items that must be of one type, a property a graph doesn't have,
and what a `<select>` does with its `type`.

The last column is the tags each test carries, which don't follow its category (the suite is
frozen).

## [`property_types_at_load.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/property_types_at_load.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 67 | a property its component declares a type for is checked at load, also in a case not shown | principle case | `TYPES-2.1: a tag that can't be made from a property is an error at load in a case not shown yet, and a property has its type through a group and a number` | A `<point>` made from a number's `value` in a case not shown is an error at load, and stays one error when the case is shown; a point's `x` is read through a group and as a number. | TYPES-2.1, REFERENCES-2.2, DIAGNOSTICS-1.1 |
| 97 | a choiceInput's values are maths when every choice holds one math, else texts | principle case | `TYPES-2.1: a choice input of words can't make a point, whole or by an entry of its selected values; one of maths can` | A choice input of words, bare or by an entry of `selectedValues`, can't make a `<point>`, also in a case not shown; one whose choices each hold one math can. | TYPES-2.1 |
| 121 | the choices a repeat makes are typed by its value, before there are any (#2594 item 8) | principle case | `TYPES-2.1: choices a repeat makes from an empty list have the list's type, a text that can't make a point, or a math that may later` | Choices made by a repeat over an empty list: an error for a list of texts, an info for one of maths. | TYPES-2.1, DIAGNOSTICS-1.1 |
| 143 | a copy of a choiceInput is typed by the choices it copies and those written in it | principle case | `TYPES-2.1: a choice of words added to a copy of a choice input of maths makes the copy's values texts` | A copy of a choice input of maths, with a choice of words added, has text values, and the one it copies still has maths. | TYPES-2.1 |
| 172 | a choiceInput is typed by the choices it holds, as it reads them | open: unstated, checkable now | `choiceInput.order`, `TYPES-2.1: a math with space around it in a choice makes the values texts, and the choice shows what it holds` | A choice holding a math with space around it is a text, which the case checks. A bare reference to a `<choice>` among a choice input's children adds no choice, with a warning at it (`w0210`), and doesn't change the values' type: no spec says so. | TYPES-2.1 |
| 198 | a choiceInput whose choices hold a lorem is a text, as a lorem makes only texts or paragraphs | principle case | `TYPES-2.1: choices that hold a lorem have text values` | Choices that hold a `<lorem>` have text values, and the one chosen is its three words. The words drawn are the core's own. | TYPES-2.1, internal |
| 223 | a choiceInput of maths whose choice's LaTeX doesn't parse has a blank math for it | principle case | `TYPES-2.1: a choice of math whose LaTeX doesn't parse is a math, a blank` | A choice holding an `<m>` whose LaTeX doesn't parse is a math, a blank. | TYPES-2.1, internal |
| 242 | a slider's value is of its type, also before it is shown | principle case | `TYPES-2.1: a slider's value and items are texts with type text and numbers without, and an animation's letters are texts` | A slider's `value` and `items` have its `type`, also in a case not shown. | TYPES-2.1 |
| 267 | an animateFromSequence of letters has a text value | principle case | `TYPES-2.1: a slider's value and items are texts with type text and numbers without, and an animation's letters are texts` | The value of an `<animateFromSequence>` of letters is a text. | TYPES-2.1 |
| 281 | a tally's categories are of its values' type: numbers, else maths, else texts | principle case | `TYPES-2.1: the categories a tally finds have its items' type, also when it has no items` | The categories of a tally have its items' type: for numbers, for maths, for pieces written as text (maths) and for an empty list of maths. The tag that holds the categories is the core's own. | TYPES-2.1, internal |
| 328 | a mix of numbers and texts is an error at load in a tally and in markers (TYPES-2.6) | principle case | `LISTS-2.5: a number beside a text is an error in a tally and in a slider's markers, written there or in a group; words among the numbers of a tally written as text are maths` | A number beside a text in a `<tally>` or `<markers>` is an error; `1 2 apple` written as text is three maths. | TYPES-2.6 |
| 347 | each component of a group in a tally or markers counts toward the one type (#2606 item 6) | principle case | `LISTS-2.5: a number beside a text is an error in a tally and in a slider's markers, written there or in a group; words among the numbers of a tally written as text are maths`, `LISTS-2.5: a group of several is one item, which can't be compared: an error at the tally` | The same with the number and the text in a group, or one of them. A group of two numbers beside a number is counted in the test as three numbers, where a group of several is one item, which a tally can't compare: an error, which the JavaScript core's case fails. | internal |
| 379 | a reference to a slider or a choiceInput is a value of its type in a sort, a shuffle and a repeat's for | principle case | `LISTS-2.5: an input among a sort's or a shuffle's items, or a repeat's, is an item of its value's type` | A choice input or a slider among the items of a `<sort>`, a `<shuffle>` or a repeat's `for` is an item of its value's type, so a choice of words beside a number is an error. | TYPES-2.1, LISTS-2.5, REPEATS-2.1 |
| 402 | a graph's grid is not a property (TYPES-2.1) | principle case | `TYPES-2.1: a graph's grid is not a property` | `$g.grid` of a graph names nothing: an error at load. | TYPES-2.1 |
| 418 | a select whose type names no type is an error at it, and reads the text as math (TYPES-2.5) | tag spec case | `select.text-options: a type that names no type is an error at it, and the pieces are maths` | A `<select>` whose `type` names no type is an error at the attribute (`doenet-e0099`, TYPES-2.5), and reads its text as maths, as the test pins. | TYPES-2.5 |
| 438 | a select of options, which its type doesn't change, is not reported for it | principle case | `DIAGNOSTICS-2.8: a select's type that names no type is an error at it, also when its options are written`, `select.picks: a select with no options is an error at it, in every variant, with no info` | The same with `<option>`s written, and with none: the test pins no warning, where a value the DoenetML shows is invalid is an error at it, the first case, and a select with no options is an error too, the second. |  |
