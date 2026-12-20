# Screening: the `<answer>` tests of `answer.test.ts`

Where each of the JavaScript core's tests in `answer.test.ts` went, by the line it starts on, sorted
into the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`answer.md`](../answer.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`answer.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/answer.test.ts)

The `<answer>` spec is written in five parts, and the file's tests are split among them (#3664):
each part screens the rows of its own sub-table below, and a row a later part hasn't screened yet is
sorted `open: unstated, checkable now`, its Why naming the part. The other files the parts screen
whole have records of their own: part A's, `answerTypeFromInput.test.ts` and `listAwards.test.ts`,
are in [answer-type.md](answer-type.md); part E's, `sectionWideCheckWork.test.ts`,
`submittedEvents.test.ts`, `sectionWeight.test.ts` and `answersInputsActions.test.ts`, in
[answer-attempts.md](answer-attempts.md).

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Most of these tests find the input an answer adds through the private `inputChildren`, and so are
tagged `internal`; what they check of it, the credit of what is typed and submitted, is public, and
the cases reach that input by a step that names the answer (the principles' README, "Steps"). The
cases write `<list>`, or `<list type>`, where a test writes a typed list tag, deprecated since
(`w0267`).

## [`answer.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/answer.test.ts)

### Part A: what an answer's content becomes, and its type

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 1135 | answer sugar from one string | tag spec case | `answer.content-award: plain text, a reference, a math, an m and an me are each the award's content` | Plain text written in an answer is the award's content, compared with the math input the answer adds: `x+y` earns 1 and `x` nothing. The helper also reads, after each entry and each submission, the current and submitted response, the number of submissions and the credit, unchanged by typing, which the case reads too; it finds the added input through `inputChildren`, which the case's step into the answer replaces. | internal |
| 1147 | answer sugar from one macro | tag spec case | `answer.content-award: plain text, a reference, a math, an m and an me are each the award's content` | A reference to a math as the answer's content, the case's `$xy`. | internal |
| 1161 | answer sugar from one math | tag spec case | `answer.content-award: plain text, a reference, a math, an m and an me are each the award's content` | A `<math>` as the answer's content. | internal |
| 1174 | answer sugar from one m | tag spec case | `answer.content-award: plain text, a reference, a math, an m and an me are each the award's content` | An `<m>` as the answer's content. | internal |
| 1187 | answer sugar from one macro of an m | tag spec case | `answer.content-award: plain text, a reference, a math, an m and an me are each the award's content` | A reference to an `<m>` as the answer's content, the case's `$mxy`. | internal |
| 1205 | answer sugar from one me | tag spec case | `answer.content-award: plain text, a reference, a math, an m and an me are each the award's content` | An `<me>` as the answer's content. | internal |
| 1218 | answer sugar from one macro of an me | tag spec case | `answer.content-award: plain text, a reference, a math, an m and an me are each the award's content` | A reference to an `<me>` as the answer's content, the case's `$mexy`, whose response and number of submissions the case reads. | internal |
| 1236 | answer sugar from macros and string | tag spec case | `answer.content-award: maths, references and text side by side are one math` | `<math>$x+$y</math>` as the answer's content is `x+y`. | internal |
| 1255 | answer sugar from maths and string | tag spec case | `answer.content-award: maths, references and text side by side are one math` | `<math>x</math>+<math>y</math>` is one math, `x+y`. | internal |
| 1272 | answer sugar from math, macro, and string | tag spec case | `answer.content-award: maths, references and text side by side are one math` | `<math>x</math>+$y` is one math, `x+y`. | internal |
| 1291 | answer sugar from one string, set to text | tag spec case | `answer.text-response: spaces at the ends, and runs of spaces, in the response or the award, don't change a text response's credit; a space taken out does`, `answer.added-input: the input added is reached by the answer, and what is typed in it is the response, as typed` | A text answer written with `type`: ` hello there ` and `hello  there` earn 1, `hellothere` nothing, and the response is what was typed, spaces kept. | internal |
| 1310 | answer sugar from one string, set to text, expanded | tag spec case | `answer.text-response: an expanded text answer compares the same` | The test at line 1291 with `expanded`, which changes how the input is drawn, not what it compares: the case's answer. | internal |
| 1329 | answer sugar from one macro, set to text | tag spec case | `answer.award-content: texts and references side by side are one text, their spaces kept` | A reference to a text as a text answer's content; the case writes `$h $t`. | internal |
| 1349 | answer sugar from one text | principle case | `ANSWERS-1.3: a type that agrees with the input or with typed content is allowed, and none is needed where they decide`, `answer.text-response: spaces at the ends, and runs of spaces, in the response or the award, don't change a text response's credit; a space taken out does` | A `<text>` as the answer's content makes a text answer, with no `type`; the spaces are the second case's. | internal |
| 1364 | answer sugar from text with copySource | tag spec case | `answer.award-content: texts and references side by side are one text, their spaces kept` | `<text extend="$h"/>` as the answer's content: the case's answer `g`. | internal |
| 1384 | answer sugar from macro and string, set to text | tag spec case | `answer.award-content: texts and references side by side are one text, their spaces kept` | `$h there` with `type="text"`: a reference and text are one text, as the case's `$h $t` and `<award>$h there</award>` are. | internal |
| 1404 | answer sugar from text and string | tag spec case | `answer.award-content: texts and references side by side are one text, their spaces kept` | `<text>hello</text> there` is one text. | internal |
| 1423 | answer sugar from macros and string, does not ignore blank string, set to text | tag spec case | `answer.award-content: texts and references side by side are one text, their spaces kept` | `$h $t` with `type="text"`: the space between the references is kept. | internal |
| 1443 | answer sugar from macro, text, and string, does not ignore blank string | tag spec case | `answer.award-content: texts and references side by side are one text, their spaces kept` | `$h <text>there</text>`: the space is kept, and the typed text decides a text answer. | internal |
| 1464 | answer sugar from one string, set to text, copy all responses | tag spec case | `answer.added-input: the input added is reached by the answer, and what is typed in it is the response, as typed` | A text extending `$answer1.submittedResponses` is the text typed, ` hello there `, spaces kept; the rest is the test at line 1291. | internal |
| 1514 | answer sugar from one string, set to boolean | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | `true` with `type="boolean"` adds a boolean input: checked earns 1, unchecked nothing. | internal |
| 1532 | answer sugar from one string, set to boolean 2 | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | `not false` with `type="boolean"`. | internal |
| 1550 | answer sugar from one boolean | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | A `<boolean>` as the answer's content makes a boolean answer; unchecked earns nothing, and the case reads the response. | internal |
| 1564 | answer sugar from macro and string, set to boolean | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | `not $b` with `type="boolean"`. | internal |
| 1583 | answer sugar from boolean and string | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | `not <boolean>false</boolean>` is one boolean. | internal |
| 1601 | warning for sugar with invalid type | principle case | `ANSWERS-1.3: a type that names no type is a warning at type, and the input or content decides` | `type="bad"` is a warning at `type`, and the content decides a math answer that earns 1 for `x`. The JavaScript core also gives an info at the whole answer (#3670), which the test doesn't read. | internal |
| 1805 | answer award with math | tag spec case | `answer.award-content: an award's text and references are one math` | `<award><math>x+y</math></award>`. | internal |
| 1819 | answer award with sugared string | tag spec case | `answer.award-content: an award's text and references are one math` | `<award>x+y</award>`. | internal |
| 1833 | answer award with sugared macro | tag spec case | `answer.award-content: an award's text and references are one math` | `<award>$xy</award>`. | internal |
| 1848 | answer award with sugared macros and string | tag spec case | `answer.award-content: an award's text and references are one math` | `<award>$x+$y</award>`; the case writes `$x+y`. | internal |
| 1867 | answer award with sugared macro, math, and string | tag spec case | `answer.award-content: an award's text and references are one math` | `<award>$x+<math>y</math></award>`. | internal |
| 1886 | answer award with math, initially unresolved | tag spec case | `answer.award-content: references that resolve as the document is built are read once they resolve` | An award's math reading references written after the answer, through a chain of extends. | internal |
| 1913 | answer sugar from mathList | principle case | `ANSWERS-1.8: a list answer's entries are compared as maths, unordered or with partial credit as asked`, `ANSWERS-1.8: an award written as a list, by a comma or a list tag, compares with a list input, in order` | A list as the answer's content, with `matchPartial`: per-entry credit, by position. The test writes `<mathList>`, a typed list tag now deprecated (`w0267`, #2678); the cases write `<list>` and a comma. | internal |
| 1932 | answer award with mathList | principle case | `ANSWERS-1.8: a list answer's entries are compared as maths, unordered or with partial credit as asked`, `ANSWERS-1.8: an award written as a list, by a comma or a list tag, compares with a list input, in order` | The test at line 1913 with the list in an award. | internal |
| 1951 | answer from mathList | principle case | `ANSWERS-1.8: lists compared in a when compare in order, with partial credit per entry` | Two math inputs gathered in a list with `isResponse`, compared in a `<when>` with `matchPartial`: half credit for each entry matched in order, and one response holding the list. The test writes `<mathList>`; the case writes `<list>`. |  |
| 1981 | answer from mathList, no response indicated | principle case | `ANSWERS-1.8: lists compared in a when compare in order, with partial credit per entry` | The test at line 1951 with no `isResponse`: the same credit, and the two references are the responses (ANSWERS-2.1), the case's answer `b`. |  |
| 2010 | answer sugar from numberList | principle case | `ANSWERS-1.8: a list answer's entries are compared as maths, unordered or with partial credit as asked`, `ANSWERS-1.8: an award written as a list, by a comma or a list tag, compares with a list input, in order` | A list of numbers as the answer's content, with `matchPartial`: compared as maths, entry by entry. The test writes `<numberList>` (deprecated, `w0267`). | internal |
| 2028 | answer award with numberList | principle case | `ANSWERS-1.8: a list answer's entries are compared as maths, unordered or with partial credit as asked`, `ANSWERS-1.8: an award written as a list, by a comma or a list tag, compares with a list input, in order` | The test at line 2010 with the list in an award. | internal |
| 2046 | answer from numberList | principle case | `ANSWERS-1.8: lists compared in a when compare in order, with partial credit per entry` | The test at line 1951 with lists of numbers. |  |
| 2076 | answer from numberList, no response indicated | principle case | `ANSWERS-1.8: lists compared in a when compare in order, with partial credit per entry` | The test at line 1981 with lists of numbers. |  |
| 2105 | answer award with text | tag spec case | `answer.text-response: spaces at the ends, and runs of spaces, in the response or the award, don't change a text response's credit; a space taken out does` | `<award><text>  hello there </text></award>`: the award's spaces and the response's are read alike. | internal |
| 2121 | answer set to text, award with text | tag spec case | `answer.award-content: several awards, each with its credit`, `answer.text-response: spaces at the ends, and runs of spaces, in the response or the award, don't change a text response's credit; a space taken out does` | `type="text"` with `<award><text>  hello there </text></award>`: the case's answer `d`, which also has a second award; the award's spaces and the response's are the second case's. | internal |
| 2141 | answer set to text, award with sugared string | tag spec case | `answer.text-response: spaces at the ends, and runs of spaces, in the response or the award, don't change a text response's credit; a space taken out does` | `type="text"` with `<award>  hello there </award>`: the case's answer `c`. | internal |
| 2161 | answer set to text, award with sugared macro and string | tag spec case | `answer.award-content: texts and references side by side are one text, their spaces kept` | `<award>$h there</award>` with `type="text"`: the case's answer `d`, `hello there` earning 1 and `hellothere` nothing. | internal |
| 2182 | answer award with text and string | tag spec case | `answer.award-content: texts and references side by side are one text, their spaces kept` | `<award><text>hello</text> there</award>`. | internal |
| 2202 | answer award with text, macro, and string, does not ignore blank string | tag spec case | `answer.award-content: texts and references side by side are one text, their spaces kept` | `<award>$h <text>there</text></award>`. | internal |
| 2223 | answer award with text, initially unresolved | tag spec case | `answer.award-content: references that resolve as the document is built are read once they resolve` | An award's text reading texts written after the answer, through a chain of extends. | internal |
| 2251 | answer sugar from textList | tag spec case | `answer.text-list: a list of texts as the answer's content or an award's compares entry by entry` | A list of texts as a text answer's content, with `matchPartial`: what is typed is split at commas and compared entry by entry, so ` hello  , there ` earns 1, `hello,then` 0.5, and `hello there`, one entry, nothing. The test writes `<textList>` (deprecated, `w0267`); the case writes `<list type="text">`. | internal |
| 2268 | answer award with textList | tag spec case | `answer.text-list: a list of texts as the answer's content or an award's compares entry by entry` | The test at line 2251 with the list in an award. | internal |
| 2285 | answer from textList | tag spec case | `answer.text-list: texts compared in a when as lists of texts, with partial credit per entry` | Two text inputs gathered in a list of texts with `isResponse`, compared in a `<when>` with `matchPartial`: half credit for each entry matched in order, so `there` first earns half; full credit with ` there `, trimmed; and nothing for `hello,there` in one input, one entry with its comma. The test writes `<textList>`; the case writes `<list type="text">`. |  |
| 2310 | answer from textList, no response indicated | tag spec case | `answer.text-list: texts compared in a when as lists of texts, with partial credit per entry` | The test at line 2285 with no `isResponse`: the same credit, the case's answer `b`. |  |
| 2334 | answer award with boolean | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | `<award><boolean>true</boolean></award>` decides a boolean answer: the case's answer `k`. | internal |
| 2348 | answer set to boolean, award with boolean | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | `type="boolean"` with `<award><boolean>true</boolean></award>`: the case's answer `i`. | internal |
| 2366 | answer set to boolean, award with sugared macro and string | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | `type="boolean"` with `<award>not $b</award>`: the case's answer `g`. | internal |
| 2385 | answer set to boolean, award with sugared string | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | `type="boolean"` with `<award>not false</award>`: the case's answer `h`. | internal |
| 2403 | answer award with sugared boolean and string | tag spec case | `answer.award-content: a boolean's content, with a reference and a boolean beside text` | `<award>not <boolean>false</boolean></award>`, with `type="boolean"`; the case's answer `j` has no `type`, the boolean deciding. | internal |
| 2422 | answer from booleanList | principle case | `ANSWERS-1.8: lists compared in a when compare in order, with partial credit per entry` | Two boolean inputs gathered in a list with `isResponse`, compared in a `<when>` with `matchPartial`: the case's answer `c`. The test writes `<booleanList>`; the case writes `<list type="boolean">`. |  |
| 2447 | answer from booleanList, no response indicated | principle case | `ANSWERS-1.8: lists compared in a when compare in order, with partial credit per entry` | The test at line 2422 with no `isResponse`: the same credit. |  |
| 2497 | answer multiple shortcut awards | tag spec case | `answer.award-content: several awards, each with its credit` | Two math awards, the second with `credit="0.5"`: the case's answer `a`. | internal |
| 2512 | answer multiple shortcut awards, initially unresolved | tag spec case | `answer.award-content: references that resolve as the document is built are read once they resolve` | Two math awards reading references written after the answer: the case's answer `s`. | internal |
| 2539 | answer multiple text awards | tag spec case | `answer.award-content: several awards, each with its credit` | Two text awards decide a text answer: the case's answer `c`. | internal |
| 2555 | answer multiple awards, set to text | tag spec case | `answer.award-content: several awards, each with its credit` | The test at line 2539 with `type="text"`: the case's answer `d`. | internal |
| 2575 | answer multiple string awards, set to text | tag spec case | `answer.award-content: several awards, each with its credit` | Two plain-text awards with `type="text"`: the case's answer `b`. | internal |
| 3608 | answer with choices sugars choiceInput even with label | principle, no case yet | `ANSWERS-1.2`, `answer.choices: the label of an answer with choices is the answer's label`, `answer.choices: the choices of an answer are chosen in the choice input it adds, and a submission gives the credit of the choice chosen` | Choices in an answer make a choice input, labeled by the answer's `<label>`, which the first case checks as `$a.label`; each choice chosen and submitted gives its credit, which the second checks, a `choose` step naming the answer choosing in the choice input it adds. That the input added is a choice input is what lets the step choose in it; the input's own `label`, which the test also reads, can't be read, the input having no name. The test also reads, after each choice and submission, the answer's `currentResponses`, `submittedResponses` and `numSubmissions` (`test_choice_answer`): what ANSWERS-1.2 states the responses are, which no case checks of a choice answer. | internal |
| 3657 | answer with choices sugars choiceInput even with short description | tag statement, no case yet | `answer.choices`, `ANSWERS-1.2`, `answer.choices: the choices of an answer are chosen in the choice input it adds, and a submission gives the credit of the choice chosen` | The test at line 3608 with a `<shortDescription>`, which describes the choice input, as `answer.choices` states; no case checks it: the input the answer adds has no name, and on the JavaScript core an answer has no `shortDescription` property. The credit of each choice is the case named; the responses recorded at each submission, as at line 3608, are ANSWERS-1.2's, with no case of a choice answer. | internal |
| 7671 | derivative works without award | tag spec case | `answer.content-award: a component that computes a math is content` | A `<derivative>` as the answer's content: `2x` earns 1, `2x/2` nothing. | internal |
| 9829 | ignore initial blank string in answer sugar | tag spec case | `answer.content-award: spaces before an input written on its own line are no content` | An answer written over several lines: the spaces before its input are no content, and `x` after it is the award's. |  |
| 9905 | answer sugar is OK reordering children | JavaScript internals | `answer.content-award: a label and a description are the answer's own, not content` | It reads only the answer's `activeChildren` and their order, which aren't public. What can be seen of a like document, that a label and a description are the answer's and not content, is the case's. | internal |

### Part B: comparing a response

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 2700 | answer inequalities | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 2721 | answer extended inequalities | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 2786 | compound logic | open: unstated, checkable now |  | Not screened yet (part B). |  |
| 3703 | answer, any letter | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 3729 | answer element of user defined set | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 3779 | answer based on math and text | open: unstated, checkable now |  | Not screened yet (part B). |  |
| 3810 | answer based on math and text, match partial in answer | open: unstated, checkable now |  | Not screened yet (part B). |  |
| 3893 | answer with unicode | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 4826 | a boolean answer whose award holds a type mix compares a blank in its place (VALUES-1.2, VALUES-1.3) | open: unstated, checkable now |  | Not screened yet (part B). | VALUES-1.2, changed |
| 4890 | a blank credit gives no credit, and a boolean computed from a blank is two-valued (VALUES-1.2, VALUES-1.3) | open: unstated, checkable now |  | Not screened yet (part B). | VALUES-1.2, changed |
| 5981 | error expressions are not matched | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6005 | answer-level symbolicEquality propagates to an explicit award | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6030 | answer-level allowedErrorInNumbers propagates to an explicit award | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6053 | default is to split symbols, sugared answer | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6074 | default is to split symbols, shortcut award, sugared math | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6095 | default is to split symbols, explicit mathInput and math | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6119 | with split symbols, specified directly on mathInput and math | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6164 | with split symbols, sugared answer | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6205 | with split symbols, shortcut award, sugared math | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6248 | with split symbols, explicit mathInput and math, but inferred split symbols | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 6484 | empty mathLists always equal | open: unstated, checkable now |  | Not screened yet (part B). |  |
| 7685 | case-insensitive match, math | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 7744 | case-insensitive match, text | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 7803 | match blanks | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 8003 | parse scientific notation | open: unstated, checkable now |  | Not screened yet (part B). | internal |
| 8131 | a function defined by formula uses formula for a response | open: unstated, checkable now |  | Not screened yet (part B). |  |

### Part C: responses and submission

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 1650 | warning for award depending on submitted response | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 1781 | award depending on current response is an error at load | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 2471 | answer with multiple booleans | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 2595 | full answer tag | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 2618 | full answer tag, two inputs inside answer, shorter form | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 2643 | full answer tag, copied in awards, shorter form | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 2671 | full answer tag, text inputs | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 2824 | answer inside repeat | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 3841 | answer based on point, nonstandard case for isResponse | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 3906 | mark references as responses | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 3944 | consider as responses | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 3970 | isResponse is not copied | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 3997 | isResponse from referencesAreResponses is not copied | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 4031 | referencesAreResponses recognizes an index that is itself a reference | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 4099 | referencesAreResponses recognizes an index reference written two ways | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 4131 | referencesAreResponses does not recognize a different reference index | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 4201 | referencesAreResponses recognizes a repeat's iteration value as an index | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 4242 | isResponse from referencesAreResponses is not recursively copied | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 4390 | a value reference to an input | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 4410 | a value reference to a number | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 4430 | a number read inside a math | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 4450 | a whole point read through its adapter | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 4475 | a copy made at build time | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 4495 | copies made at run time, before and after one is remade | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 4550 | a path through a group, and the math of a select | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 4612 | only the named reference, when the source award's references are potential responses | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 4646 | all composites are responses if no responses indicated | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 6292 | justSubmitted with expression containing NaN | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 6323 | copy justSubmitted attribute | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 6554 | cannot change submitted or changed response | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 6644 | answer award with sugared string, copy award and overwrite properties | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 6668 | answer award with full award, copy award and overwrite properties | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 6693 | copied answer mirrors original | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 6923 | copy answer with no link | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 7329 | credit achieved not calculated before submit | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 7867 | submitted responses from copy source | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 8077 | submitted response from matrixInput | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 8665 | display digits for responses | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 8749 | display digits for responses, turn math to number | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 8840 | conditional text used as correct answer | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 8990 | conditional math used as correct answer | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 9047 | bugfix: answer with select in award | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 10420 | responses determined by forAnswer on input | open: unstated, checkable now |  | Not screened yet (part C). | ANSWERS-1.2 |
| 10488 | responses determined by forAnswer on input, change dynamically | open: unstated, checkable now |  | Not screened yet (part C). | ANSWERS-1.2 |
| 10648 | responses determined by forAnswer on input plus referencesAreResponses | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 10710 | responses determined by forAnswer on inputs, redundant since children | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 10772 | invalid forAnswer ignored (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5) | open: unstated, checkable now |  | Not screened yet (part C). | DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, DIAGNOSTICS-2.7, changed |
| 11757 | a math response is read as a math by expressions outside the answer | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 11791 | responses of each type come back as they were submitted | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 11851 | a label, a subset, a matrix and an angle response keep their kinds of value | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 11902 | a subsetOfReals written or extended as a response is recorded as its subset | open: unstated, checkable now |  | Not screened yet (part C). | internal |
| 11965 | a submitted angle response is read as that angle through a reference | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 11995 | an angle extending a submitted angle response draws it unless its attributes, points or lines give the angle | open: unstated, checkable now |  | Not screened yet (part C). |  |
| 12080 | a copy of an angle extending a submitted angle response keeps the response for when its points drop below three | open: unstated, checkable now |  | Not screened yet (part C). |  |

### Part D: credit and choices

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 2859 | answer with shuffled choiceInput | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 2880 | answer with shuffled sugared choices | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 2903 | answer with shuffled sugared choices, preserve last choice | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 2929 | answer with shuffled sugared choices, preserveLastChoice='false' does not preserve last choice | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 2963 | answer with choiceInput, fixed order | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 2993 | answer with sugared choices, fixed order | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3021 | answer with sugared choices, fixed order specified with attribute | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3049 | answer with select-multiple choiceInput, fixed order | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3081 | answer with select-multiple choiceInput, fixed order, match partial | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3113 | award and choice credit state variables are capped to 0 to 1 | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 3158 | award and choice credit follow changes and writes, capped to 0 to 1 | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 3254 | award and choice credit are set as numbers, whatever type is written (ACTIONS-1.3) | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 3318 | answer with choiceInput, choice credit outside 0 to 1 is capped | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3348 | answer with select-multiple choiceInput, choice credit above 1 counts as correct | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3378 | answer with select-multiple sugared choices, fixed order | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3408 | answer with select-multiple choiceInput, fixed order, match partial in answer | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3440 | answer with choiceInput, no bug when submit first | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3471 | answer with variable number of choices | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 3538 | answer with user-defined choice and credit | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 4670 | choiceInput credit from boolean | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 4755 | credit takes a boolean, a boolean expression, true, or a booleanInput | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 4924 | award credit from boolean | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 4999 | number of awards credited | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 5132 | number of awards credited 2 | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 5268 | award credits adding up to 1 give full credit despite round-off | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 5330 | number of awards credited, zero credits are triggered | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 5415 | answer with choiceInput inside invalid child logic | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 5953 | award based on choice text | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 7617 | short award and full award combined | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 8602 | display digits for credit achieved | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 9079 | credit by attempt | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 9291 | credit by attempt, disable after correct | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 9370 | disable wrong choices disables a choice with non-numeric credit | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 9415 | disable wrong choices | open: unstated, checkable now |  | Not screened yet (part D). | internal |
| 11336 | colorInputsSeparately with two mathInputs and separate awards | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 11447 | colorInputsSeparately: award credit above 1 is capped for per-input credit | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 11478 | colorInputsSeparately: award credit above 1 with matchPartial gives each input the fraction satisfied | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 11504 | colorInputsSeparately: award with non-numeric credit does not block a later award's per-input credit | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 11534 | colorInputsSeparately: input with no covering award falls back to overall credit | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 11569 | colorInputsSeparately: partial credit per input with multiple awards covering one input | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 11608 | colorInputsSeparately: input reference nested inside <math> inside <when> is still detected | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 11648 | colorInputsSeparately works for choiceInput implicit values | open: unstated, checkable now |  | Not screened yet (part D). |  |
| 11686 | without colorInputsSeparately all linked inputs use overall credit | open: unstated, checkable now |  | Not screened yet (part D). |  |

### Part E: attempts, correctness display, check work and the label

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 5455 | maximum number of attempts | tag spec case | `answer.max-attempts: the attempts count down, and the last one disables the answer` | `maxNumAttempts="2"` on an answer written as the shortcut: two submissions are taken, and after them a submission changes neither the credit nor the count; the case submits `x`, `y`, then `x` refused. The test also starts with `y`, which counts the same. | ANSWERS-1.4, internal |
| 5483 | numAttemptsLeft does not go negative when maxNumAttempts is reduced | tag spec case | `answer.max-attempts: a limit lowered below the submissions made leaves none, not fewer` | A limit from an input, lowered to 1 after two submissions: the attempts left are 0, not -1. | ANSWERS-1.4, internal |
| 5594 | caps an answer with no maxNumAttempts | tag spec case | `answer.host-attempts: the flag caps an answer with no limit of its own, after a reload too` | The host's flag of 2 caps an answer with no `maxNumAttempts`: the third submission is refused, the answer and its input are disabled, and `$a.maxNumAttempts` is 2. The input's `disabled` is read from the core's state; the case reads the answer's, which INHERITANCE-1.10 makes the input's. | internal |
| 5614 | the author's smaller maxNumAttempts wins over the flag | tag spec case | `answer.host-attempts: the smaller of the author's limit and the flag applies` | The author's 1 under a flag of 2: one submission. | internal |
| 5630 | a larger flag does not raise the author's maxNumAttempts | tag spec case | `answer.host-attempts: a flag larger than the author's limit doesn't raise it` | The author's 3 under a flag of 5: three, not five. | internal |
| 5647 | flag ${typeof flagValue === "string" ? `"${flagValue}"` : String(flagValue)} means no cap | tag spec case | `answer.host-attempts: a null flag sets no cap`, `answer.host-attempts: an infinite flag sets no cap`, `answer.host-attempts: an empty flag sets no cap`, `answer.host-attempts: a flag that is a word sets no cap`, `answer.max-attempts: with no maxNumAttempts, the limit and the attempts left are infinite` | A flag of `null`, an infinity, `""` or `"abc"` sets no cap, a case each; a flag left out (`undefined`) is a case with no `flags`, the case of an answer with no limit. | internal |
| 5663 | a numeric string flag is a cap; a fraction rounds down | tag spec case | `answer.host-attempts: a number written as text is a cap`, `answer.host-attempts: a fraction rounds down` | A flag of `"1"` caps at one submission; one of 1.7 rounds down to 1. | internal |
| 5685 | a flag of 0 allows no submissions | tag spec case | `answer.host-attempts: a flag of 0 allows no submission` | A flag of 0: no submission, and the answer is disabled from the load. | internal |
| 5700 | a flag of -Infinity allows no submissions | tag spec case | `answer.host-attempts: a flag below 0 allows no submission` | A flag of `-Infinity`: `$a.maxNumAttempts` is 0, and no submission is taken. | internal |
| 5715 | caps an answer whose maxNumAttempts is not a number | tag spec case | `answer.host-attempts: a maxNumAttempts that can't be read is as if not written, and the flag caps the answer` | `maxNumAttempts="x"` sets no limit, so the flag caps the answer at 2. The case adds what ATTRIBUTES-1.1 says of the unreadable value, an error at it (the JavaScript core's expected failure, #3072). | internal |
| 5746 | an updateValue can change maxNumAttempts (attribute "${attr}", flags ${JSON.stringify(flags)}) | tag spec case | `answer.max-attempts: a write to maxNumAttempts goes to the number the attribute references`, `answer.max-attempts: with no attribute, a write is stored, rounded, and kept after a reload`, `answer.host-attempts: a write can't raise the limit above the flag, and can lower it` | An `<updateValue>` sets `$ans.maxNumAttempts` to 1, with and without the attribute (`$n`), with and without a flag of 2: the limit is 1 each time, and a write through `$n` reaches `n`. The flag's two loops are the third case's answers `b` and `c`. |  |
| 5779 | an updateValue cannot raise maxNumAttempts above the flag | tag spec case | `answer.host-attempts: a write can't raise the limit above the flag, and can lower it` | A write of 5 under a flag of 2 leaves the limit 2. |  |
| 5806 | an updateValue to a fraction rounds maxNumAttempts (attribute "${attr}") | tag spec case | `answer.max-attempts: with no attribute, a write is stored, rounded, and kept after a reload`, `answer.check-work: a write to a container's maxNumAttempts goes to its attribute, or is stored` | A write of 2.5 is rounded to 3, with and without the attribute, on an answer and on a section with check work; `<p>$ans.maxNumAttempts</p>` shows it. |  |
| 5847 | $ans.maxNumAttempts reports the limit that applies (flags ${JSON.stringify(flags)}) | tag spec case | `answer.host-attempts: the smaller of the author's limit and the flag applies`, `answer.max-attempts: the attempts count down, and the last one disables the answer` | "You have $ans.maxNumAttempts attempts; $ans.numAttemptsLeft left." reads the limit that applies: 2 under a flag of 2 (the second case's `b`), and the author's own with no flag (the first case). |  |
| 5869 | a maxNumAttempts changed by an updateValue survives a reload | tag spec case | `answer.max-attempts: with no attribute, a write is stored, rounded, and kept after a reload` | A limit stored by a write with no attribute is kept after a save and a reload. |  |
| 5897 | the cap still holds after reloading saved state | tag spec case | `answer.host-attempts: the flag caps an answer with no limit of its own, after a reload too` | The cap still holds after a reload: one submission before it; after it, one more is taken and the next refused. | internal |
| 5925 | disable after correct | tag spec case | `answer.disable-after-correct: the answer is disabled after full credit, and not before` | `disableAfterCorrect` on the shortcut: after full credit, every later submission is refused, and the credit stays 1; a submission with no credit before it doesn't disable the answer. | INHERITANCE-1.10, internal |
| 8155 | hand-graded answers | tag spec case | `answer.hand-graded: a hand-graded answer records what is submitted and earns nothing`, `answer.hand-graded: with several inputs, or responses it names, a hand-graded answer earns nothing` | A hand-graded answer earns 0 whatever is submitted: with no content (a math input added), `type="math"` or `"text"`, a written input, content or an award, several inputs, and responses named by `<considerAsResponses>`. The cases take one of each kind of input it adds or is given, and read the number of submissions and the responses besides. | internal |
| 8316 | hand-graded answers have showCorrectness false by default | tag spec case | `answer.hand-graded: a hand-graded answer doesn't show correctness unless told to` | `$a.showCorrectness` of a hand-graded answer is `false`, and what is written on it, `true` or `false`, otherwise. |  |
| 8342 | show correctness propagates from section to paragraph to answer | tag spec case | `answer.show-correctness: a section's and a paragraph's showCorrectness pass to the answers in them` | `showCorrectness` from a section to a paragraph to an answer, each level's written value winning; the document is `true`. |  |
| 8439 | show correctness propagates from document section to li to answer | tag spec case | `answer.show-correctness: the document's showCorrectness passes through a section and a list item` | `showCorrectness` from the document through a section and a list item. |  |
| 8542 | show correctness propagates from flag | tag spec case | `answer.show-correctness: the host's flag hides correctness, whatever the author writes` | Under a host's flag of `false`, the test reads `true` where an author writes `showCorrectness="true"` on the section or the answer. The maintainer decided otherwise (#3676): the flag hides correctness everywhere. The case states that, and the JavaScript core fails it, citing #3676. |  |
| 9516 | answer label is applied to sugared input and retained by answer | tag statement, no case yet | `answer.label`, `answer.label: the label is the answer's, as written, or its name with labelIsName` | `$a.label` is the `<label>` as written, its math as `\(y\)`, and the name in words with `labelIsName`; a `<p>` shows it (the case). The test also reads the label of the input the answer adds, from the core's state: `answer.label` states it, but the input has no name, and no case can read it. | internal |
| 9599 | answer label is applied to its one explicit input (ANSWERS-1.7) | tag spec case | `answer.label: the one input written in the answer takes its label, not one from labelIsName` | The one written input takes the answer's `<label>`, its math as LaTeX; a label from `labelIsName` is not a `<label>`, and leaves the input unlabeled. | internal |
| 9679 | accessibility diagnostics if no short description or label when generates input | open: needs a format feature | `accessibility diagnostics` | Every answer that adds an input, with no label or short description, is an accessibility diagnostic at its line; a case leaves those out on both cores. |  |
| 9766 | regression: input accessibility diagnostic climbs to displayable ancestor | open: needs a format feature | `accessibility diagnostics` | The accessibility diagnostic of an answer in a `<p>` draws no error box in the answer. A case leaves accessibility diagnostics out. | internal |
| 9809 | with no inputs, a label is optional | tag spec case | `answer.label: an answer with no input needs no label` | An answer with no input, with or without a `<label>`, gives no error or warning. |  |
| 9861 | description, not label, added to sugared input | JavaScript internals |  | The answer's children are read from the core's state (`activeChildren`): the `<description>` moves into the input the answer adds, and the `<label>` stays with the answer. Where a description is held isn't public, and the input has no name to read it by. | internal |
| 9940 | exposes the resolved correctness settings, not the raw attribute values (DIAGNOSTICS-2.1) | tag spec case | `answer.color-correctness: the settings that apply are properties, and what was written isn't` | `<text extend="$ans.colorCorrectness"/>` and `$ans.showCorrectness` read the resolved `false`; the core's records of what was written aren't properties, so a reference to one is an error. The test names two; the case one. | DIAGNOSTICS-2.1, changed |
| 9982 | color correctness set on sugared inputs | open: needs a format feature | `a correctness display`, `answer.color-correctness: a div's and a span's colorCorrectness pass to the answers in them` | The answers' `colorCorrectness` passes from a `<div>` and a `<span>` (the case); the test also reads the input each answer adds, whether it colors, from the core's state, which is what its renderer reads. | internal |
| 10120 | color correctness set on sugared inputs, influenced by document | open: needs a format feature | `a correctness display`, `answer.color-correctness: the document's colorCorrectness passes to the answers in it` | The document's `colorCorrectness` passes to the answers (the case) and to the inputs they add, read from the core's state. | internal |
| 10219 | color correctness turned off when show correctness is false | open: needs a format feature | `a correctness display`, `answer.color-correctness: where correctness isn't shown, no answer colors its inputs` | With `showCorrectness` false, `colorCorrectness` is false on the answers (the case) and on the inputs they add, read from the core's state. | internal |
| 10316 | correctness state variables propagated when forAnswer set on input | open: needs a format feature | `a correctness display` | An input with `forAnswer` takes the answer's `showCorrectness`, `colorCorrectness`, `justSubmitted` and credit, which its renderer reads to color it: none is a property of the input. |  |
| 10875 | answer coloring based on section-wide check work by default | open: needs a format feature | `a correctness display`, `answer.check-work: a paragraph's check work submits the answers in it, and only those` | In a section with check work, each input shows the section's credit, 0.5, not its answer's: what the input shows, read from the core's state. The credit of the section and its answers is the check-work case's. |  |
| 10944 | force individual answer coloring  with section-wide check work | open: needs a format feature | `a correctness display`, `answer.check-work: a paragraph's check work submits the answers in it, and only those` | With `colorAnswersSeparately`, each input shows its own answer's credit, read from the core's state. |  |
| 11009 | answer coloring based on document-wide check work by default | open: needs a format feature | `a correctness display`, `answer.check-work: documentWideCheckWork is read as sectionWideCheckWork, with a warning` | The same on the `<document>`: each input shows the document's credit. |  |
| 11078 | force individual answer coloring  with document-wide check work | open: needs a format feature | `a correctness display`, `answer.check-work: documentWideCheckWork is read as sectionWideCheckWork, with a warning` | The same on the `<document>`, with `colorAnswersSeparately`. |  |
| 11143 | focused state variable: implicit math input | open: needs a format feature | `a step that focuses an input`, `answer.focused: an answer with no input is never focused` | `$ans.focused` while the math input the answer adds has focus, and not after it loses it. | internal |
| 11185 | focused state variable: implicit text input | open: needs a format feature | `a step that focuses an input`, `answer.focused: an answer with no input is never focused` | The same for the text input a text answer adds. | internal |
| 11227 | focused state variable: explicit inputs via forAnswer | open: needs a format feature | `a step that focuses an input`, `answer.focused: an answer with no input is never focused` | The same for two inputs written elsewhere with `forAnswer`: focused while either has focus. |  |
| 11277 | focused state variable: implicit choice input | open: needs a format feature | `a step that focuses an input`, `answer.focused: an answer with no input is never focused` | The same for the choice input an answer of choices adds. | internal |
| 11322 | focused state variable: answer with no inputs | tag spec case | `answer.focused: an answer with no input is never focused` | An answer with no input is not focused. |  |
