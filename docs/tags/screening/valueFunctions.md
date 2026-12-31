# Screening: the functions that work out a value, a number's display and a reference's text

Where each of the JavaScript core's tests in `valueFunctions.test.ts`, `numberDisplay.test.ts`, `repeatTemplate.test.ts`, `math.test.ts`, `rootNames.test.ts` and `sourceLocation.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`valueFunctions.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/valueFunctions.test.ts)
- [`numberDisplay.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/numberDisplay.test.ts)
- [`repeatTemplate.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/repeatTemplate.test.ts)
- [`math.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/math.test.ts)
- [`rootNames.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/rootNames.test.ts)
- [`sourceLocation.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/sourceLocation.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

All but the one in `rootNames.test.ts`, which loads a document, check the JavaScript core's own
functions, with content already taken apart: the pieces of a `<math>` and the values between them,
the attributes a list passes to its entries, a repeat's template. Where what a function
gives is what a document shows, or what an entry changes, the row names the case; the rest is how the core goes about it.

## [`valueFunctions.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/valueFunctions.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 63 | a math template parsed once and evaluated at each index | principle case | `REPEATS-1.1: the value and index read in a formula, an index, an attribute and a condition`, `math.simplify: the levels of simplify` | A repeat of a math that reads the repeat's value, and is simplified. That the content is read once is internal. | internal |
| 100 | a code prefix that a string already contains is extended | tag spec case | `math.split-symbols: a word that is one symbol stays itself beside a value, whatever letters and digits it has` | The names the core gives the values among a math's words. That they never meet a word written there, `math0`, is the case's. | internal |
| 109 | no content means the value comes from elsewhere; empty content is a blank | tag spec case | `math.content: a math with no content is a blank`, `SAVING-2.1: a math with no content, changed through an input, reloads changed` | A math with no content is a blank, and takes a change. | internal |
| 118 | a write through ($l[$i], 1) goes to the list entry and the literal | tag spec case | `repeat.write-through-template: a drag writes the entry the template reads and its iteration's literal, kept through a reload`, `INTERACTION-1.3: a coordinate written as a constant beside a reference takes what is typed or dragged, in text and in LaTeX` | A drag of `($l[$i], 1)` in a repeat writes the list's entry and the constant. | internal |
| 166 | a write through ($i, $c) goes to c only, as $i is fixed | principle case | `INHERITANCE-2.3: a repeatForSequence's value and index are fixed: a drag moves only the coordinates that don't read them`, `INTERACTION-1.3: a dragged point writes the coordinates that run backward` | A drag of `($i, $c)` writes `$c` only, as a repeat's index is fixed. | internal |
| 206 | a nonlinear expression cannot be written | principle case | `INTERACTION-2.2: a square doesn't run backward: a warning, and typing snaps back` | The square of a value takes no change. | internal |
| 223 | a number for display | tag spec case | `number.display: a number is rounded for display, and its value isn't` | A number shown to three digits. | internal |
| 242 | a desired text split among the children of a list | tag spec case | `text.change: a text that is one list, or a reference to one, passes each item its part, split at the commas outside brackets, and an entry of another count snaps back, through a reload`, `text.change: a text that is one text or a reference to one passes the change on`, `INTERACTION-2.2: a text of several pieces doesn't run backward` | A text written to a list of two, each taking its part, and to one text, which takes it whole: the second case, with no comma. That two texts side by side take nothing is the third's. | internal |
| 270 | a math with no math children is written whole | principle case | `INTERACTION-1.1: an input changes the math it is bound to, not another written the same`, `INTERACTION-1.1: a binding to a fixed value is a warning, and typing snaps back`, `SAVING-2.1: a math with no content, changed through an input, reloads changed` | A math that reads no value is replaced by what is typed, written with content or empty, and a fixed one refuses it. | internal |
| 332 | an inverse leaves a skipped child alone and refuses a value that does not match | principle case | `INTERACTION-1.3: a pair typed for two values read by reference writes each, and one value or three snap back`, `INTERACTION-1.3: a tuple writes the coordinates that run backward` | A single value entered for `($a, $b)` is refused, and a pair writes each. That one of the two can be passed over is internal. | internal |
| 377 | in LaTeX the codes beside a string piece are operator names | principle case | `INTERACTION-1.3: a coordinate written as a constant beside a reference takes what is typed or dragged, in text and in LaTeX` | How the values are named in LaTeX. That a math written in LaTeX with a value beside a constant takes an entry is the case's. | internal |
| 409 | a number from its children's values by code | tag spec case | `number.content: a number is its content evaluated`, `number.content: a math or a number written inside a number is an operand, and a number inside a math is its value`, `number.content: a percent, a degree and a dollar in a number are its share, its radians and its amount` | A number worked out from the values in it; a `$` counts for nothing, and a letter leaves it no number. | internal |
| 444 | a number from a string, and from a desired value or text | principle case | `VALUES-2.8: a number reads text as math does`, `VALUES-2.8: a number has no JavaScript literals`, `number.content: a number is its content evaluated`, `number.content: a number with no content is NaN`, `number.value-on-nan: valueOnNaN replaces NaN and a blank; valueOnBlank takes the blank`, `number.value-on-nan: an input bound to a number showing its valueOnNaN changes it, and is refused what isn't a number`, `textInput.bound: bound to a number, it takes an entry read as a number's content, and refuses any other; an integer takes one rounded`, `INTERACTION-1.1: a number made from a text, or reading one, passes a typed number to the text, and refuses an entry that isn't a number` | What text a number reads, written or typed, and what stands for one that isn't a number. The test reads `1e3` as 1000; reversed on purpose: `E` is a letter unless `parseScientificNotation` (VALUES-2.8, #1849). | internal |
| 466 | a text read as math and written from math | tag spec case | `text.properties: math and number read the text as a math, as LaTeX with isLatex`, `text.properties: a math typed into an input bound to a text's math is written to the text in its own notation, through a reload`, `VALUES-2.7: what a reader types in a text input has no notation of its own, so a math reads it as text notation, not LaTeX` | A text read as a math, in text notation or in LaTeX, and a math written to one. One that can't be read, `(` in the test and LaTeX read as text in the last case, is a blank. | internal |
| 488 | a boolean whose content did not parse is false | tag spec case | `boolean.content: content that doesn't parse is false, with a warning at the boolean` | A boolean whose content can't be read is `false`. | internal |

## [`numberDisplay.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/numberDisplay.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 9 | returns expected formatter params | tag spec case | `math.pad-zeros: padZeros pads to the setting that keeps more digits`, `math.scientific-display: scientific notation, unless avoidScientificNotation` | What `padZeros` and `avoidScientificNotation` do, with both settings of how many digits. | internal |
| 33 | collects unresolved number-display attributes from list source chain | principle case | `LISTS-1.5: a list's padZeros reaches an entry writing its own displayDigits, and an extend or a copy writing displayDigits keeps the source's padZeros and not its displayDecimals` | An extend of a list keeps the display settings of its source beside its own. The test leaves out the source's `displayDecimals`, as the extend writes `displayDigits`. | internal |
| 87 | adds shadow attributes from source public SV descriptions | principle case | `LISTS-1.5: a list's padZeros reaches an entry writing its own displayDigits, and an extend or a copy writing displayDigits keeps the source's padZeros and not its displayDecimals` | An entry of a list takes the list's display settings beside its own, but not its `displayDecimals` when the entry writes `displayDigits`. | internal |

## [`repeatTemplate.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/repeatTemplate.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 30 | ${label} takes a complex number as its text, as a <number> does | open: pending a decision | #3501, `LISTS-2.2: a repeat of values is indexed and counted as its items` | Two tests: a number in an iteration that is given `2+3i` holds it. On the JavaScript core a `<number>` takes `2+3i` in a repeat and out of one, and on the cells core neither does. Whether a number may be complex is open; that a repeat changes nothing is LISTS-2.2. | internal |

## [`math.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/math.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 21 | keeps its invisible private-use-area prefix | JavaScript internals |  | The mark the core uses for a coordinate a change leaves out, and that it is no word an author could write. | internal |

## [`rootNames.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/rootNames.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | root names patched from the resolver match a full recalculation as a document changes | JavaScript internals | `REPEATS-1.2: a name in an iteration, a property after it and a collect follow the repeat as its length changes, through a reload` | The names the core keeps for its components, compared with those worked out anew, as a repeat's length changes. That a reference by name follows is the case's. | internal |

## [`sourceLocation.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/sourceLocation.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 29 | spans the first part's start to the last part's end | principle case | `DIAGNOSTICS-2.2: an index below 1 from a number the DoenetML fixes is a warning, and from an input an info, into a list or after a property, quoting the reference whole` | A message quotes a reference whole, its property and index included. That it is cut from the source by its first and last parts is internal. | internal |
| 50 | reads from the document the reference's first part names | JavaScript internals |  | Which source a quote is cut from, where the core holds several. | internal |
| 68 | says nothing when there is no path | JavaScript internals |  | Nothing is quoted with no reference. | internal |
| 74 | says nothing when an end of the path carries no position | JavaScript internals |  | Nor with one that has no place in the source. | internal |
| 90 | says nothing when the source it names is not there | JavaScript internals |  | Nor when the source isn't there. | internal |
