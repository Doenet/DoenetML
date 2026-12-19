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
are in [answer-type.md](answer-type.md), and part B's, ten files of `answerValidation/`, are in
[answer-compare.md](answer-compare.md).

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
| 3608 | answer with choices sugars choiceInput even with label | open: needs a format feature | `a step for <choiceInput>`, `answer.choices: the label of an answer with choices is the answer's label` | Choices in an answer make a choice input, labeled by the answer's `<label>`, which the case checks as `$a.label`. That the input added is a choice input, and the credit of choosing each choice, need a step that chooses; the input's own label can't be read, the input having no name. | internal |
| 3657 | answer with choices sugars choiceInput even with short description | open: needs a format feature | `a step for <choiceInput>`, `answer.choices` | The test at line 3608 with a `<shortDescription>`, which describes the choice input; the input's short description can't be read, the input the answer adds having no name, and the credit needs a step that chooses. | internal |
| 7671 | derivative works without award | tag spec case | `answer.content-award: a component that computes a math is content` | A `<derivative>` as the answer's content: `2x` earns 1, `2x/2` nothing. | internal |
| 9829 | ignore initial blank string in answer sugar | tag spec case | `answer.content-award: spaces before an input written on its own line are no content` | An answer written over several lines: the spaces before its input are no content, and `x` after it is the award's. |  |
| 9905 | answer sugar is OK reordering children | JavaScript internals | `answer.content-award: a label and a description are the answer's own, not content` | It reads only the answer's `activeChildren` and their order, which aren't public. What can be seen of a like document, that a label and a description are the answer's and not content, is the case's. | internal |

### Part B: comparing a response

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 2700 | answer inequalities | tag spec case | `answer.conditions: an inequality, with a side written as an expression` | Two awards, `$m > 5` and `$m < <math>2</math>`: `6` and `-3` earn 1, `5` nothing, and `5xy-5xy+9`, which is 9, earns 1. The helper also reads the responses and the number of submissions, which ANSWERS-1.2's cases read, and finds the input through `inputChildren`, which the case names directly. | internal |
| 2721 | answer extended inequalities | tag spec case | `answer.conditions: a chain of inequalities` | Three chains, inclusive, exclusive and written with `>`: the ends `1` and `-1`, `0.5`, `0.99`, `x-x`, `1.1`, `-2` and `x`, each with the credit its chain gives. | internal |
| 2786 | compound logic | open: unstated, checkable now | `answer.conditions: and, or and not, with brackets`, `ANSWERS-2.1: with no input, a reference in an award is the response` | The credit of each of the eight responses is the case's. The helper also reads the answer's current and submitted responses, which the three `<math extend isResponse>` decide; what `isResponse` makes a response is part C's (#3664), not yet stated. | |
| 3703 | answer, any letter | tag spec case | `answer.conditions: membership in a set written in the condition`, `LISTS-1.7: a comma entry in a plain math input is a blank, with an info` | A letter is an element of the set of letters written in the `<when>`; `1` isn't; `c,d` in a plain input is a blank, its response `＿`, and earns nothing. | internal |
| 3729 | answer element of user defined set | tag spec case | `answer.conditions: membership in a set that changes` | Membership in a set the reader changes: the test types it into an input, the case writes it with `<updateValue>`, since braces typed are read as grouping by one core and as a set by the other. The same responses earn the same credit, `x+2y-x/2-3y/2` being `(x+y)/2`. | internal |
| 3779 | answer based on math and text | tag spec case | `answer.match-partial: a condition joined with and earns credit for each part that holds, times the award's credit`, `ANSWERS-2.1: with no input, a reference in an award is the response` | `matchPartial` on the award: each half of `$mi > 1 and $ti = hello` earns 0.5. The responses are the two references (ANSWERS-2.1). | |
| 3810 | answer based on math and text, match partial in answer | tag spec case | `answer.match-partial: a condition joined with and earns credit for each part that holds, times the award's credit`, `ANSWERS-2.1: with no input, a reference in an award is the response` | The test at line 3779 with `matchPartial` on the answer, the case's answer `b`. | |
| 3893 | answer with unicode | tag spec case | `answer.compare: a response equal as an expression, written in any notation, earns the award` | `x+2pi+3gamma+…` written as words matches the response typed with Greek letters. The test types them as LaTeX commands too, `\pi`, which is how the JavaScript core's editor sends them; the cells core reads typed text, so the case types `π`, which both read. | internal |
| 4826 | a boolean answer whose award holds a type mix compares a blank in its place (VALUES-1.2, VALUES-1.3) | principle case | `VALUES-1.4: a boolean answer whose award holds a type mix compares the blank in its place`, `VALUES-1.4: a boolean input compared with a negated comparison that holds a type mix` | A boolean compared with a number, or a number read as a boolean, is a blank, so the award is `false` and an unchecked input earns it; `$b = true` asks properly; a `<when>` holding the mix credits as its condition says. The test expects `$bi4 = not ($b = 1)` never to credit, which #3565 records as a JavaScript core error: the second case expects credit for a checked input. | VALUES-1.2, changed |
| 4890 | a blank credit gives no credit, and a boolean computed from a blank is two-valued (VALUES-1.2, VALUES-1.3) | tag spec case | `answer.credit-formula: a blank credit counts as 0, and a boolean credit as 1 or 0` | A blank `credit` gives 0 (answer.credit-formula), `not` of a blank is `true` and gives full credit, and so does `credit="$b"`. The test's blank is an index past the end of a written list; the case writes one on purpose, `()`, since whether that index is an error (DIAGNOSTICS-2.7) isn't part B's to decide. | VALUES-1.2, changed |
| 5981 | error expressions are not matched | tag spec case | `answer.compare: content with an operator missing its operand matches nothing but itself under matchBlanks, with a warning` | `x^` as the content, with and without `symbolicEquality`: nothing matches it, `x^` and `x^2` typed included; under `matchBlanks`, in an answer the case adds, `x^` typed matches it (`boolean.match-blanks`). The case adds the warning a missing operand written in the DoenetML gets (`math.display-blanks`). | internal |
| 6005 | answer-level symbolicEquality propagates to an explicit award | tag spec case | `answer.compare-settings: a setting on the answer applies to an award written in it` | `symbolicEquality` on the answer reaches the written award: `1+2x+x^2` and `(x+1)^2` earn nothing. | internal |
| 6030 | answer-level allowedErrorInNumbers propagates to an explicit award | tag spec case | `answer.compare-settings: a setting on the answer applies to an award written in it` | `allowedErrorInNumbers="0.01"` on the answer reaches the written award: `100.5` earns 1, `102` nothing. | internal |
| 6053 | default is to split symbols, sugared answer | tag spec case | `answer.reading-settings: a word is the product of its letters by default, in the content, an award and the input` | `xyz` as the content matches `xyz` and `x y z`, not `xyza`. | internal |
| 6074 | default is to split symbols, shortcut award, sugared math | tag spec case | `answer.reading-settings: a word is the product of its letters by default, in the content, an award and the input` | The same in an `<award>`, the case's answer `b`. | internal |
| 6095 | default is to split symbols, explicit mathInput and math | tag spec case | `answer.reading-settings: a word is the product of its letters by default, in the content, an award and the input` | The same with a written `<mathInput>` and `<math>`, the case's answer `c`. | internal |
| 6119 | with split symbols, specified directly on mathInput and math | principle case | `TYPES-2.5: how a math reads its content, written with a reference, is an error at the attribute`, `mathInput.reading-settings: a reading setting written with a reference is an error at the attribute`, `answer.reading-settings: splitSymbols false keeps a word one symbol, in the content and the input, and a math and an input written in the answer take it` | The test writes `splitSymbols` on a `<math>` and a `<mathInput>` with references, and expects them to follow a boolean input. They are written literally (TYPES-2.5): each reference is an error at the attribute, and the math and the input read as without it. What `splitSymbols="false"` does on both is the third case's. | internal |
| 6164 | with split symbols, sugared answer | tag spec case | `answer.reading-settings: splitSymbols written with a reference is an error, and the answer reads as without it`, `answer.reading-settings: splitSymbols false keeps a word one symbol, in the content and the input, and a math and an input written in the answer take it` | The test expects an answer's `splitSymbols="$split"` to follow a boolean input; written literally (TYPES-2.5, decided on #3664), the reference is an error and the answer splits, the case's answer `a`. `splitSymbols="false"` written as text is the second case's. | internal |
| 6205 | with split symbols, shortcut award, sugared math | tag spec case | `answer.reading-settings: splitSymbols written with a reference is an error, and the answer reads as without it`, `answer.reading-settings: splitSymbols false keeps a word one symbol, in the content and the input, and a math and an input written in the answer take it` | The test at line 6164 with the content in an `<award>`, the cases' answers `b`. | internal |
| 6248 | with split symbols, explicit mathInput and math, but inferred split symbols | tag spec case | `answer.reading-settings: splitSymbols written with a reference is an error, and the answer reads as without it`, `answer.reading-settings: splitSymbols false keeps a word one symbol, in the content and the input, and a math and an input written in the answer take it` | The test at line 6164 with a written `<mathInput>` and `<math>`, which take the answer's setting: the first case's answer `c`, and the second's answer `d`, with `splitSymbols="false"` written as text. | internal |
| 6484 | empty mathLists always equal | tag spec case | `answer.compare-settings: two empty lists are equal in a when, whatever its settings` | Skipped (`it.skip`). Two empty lists in a `<when>`, with `unorderedCompare`, `matchPartial` or both, are equal, so each answer earns 1; the case adds a list of one, which isn't. | |
| 7685 | case-insensitive match, math | tag spec case | `answer.compare-settings: caseInsensitiveMatch on the answer, an award or a when, in a math answer` | `caseInsensitiveMatch` on the answer, on a shortcut award of credit 0.5, and on a `<when>`: `X+y` earns 0, 1, 0.5 and 0.5; `x+Y` everything; `X` nothing. | internal |
| 7744 | case-insensitive match, text | tag spec case | `answer.compare-settings: caseInsensitiveMatch on the answer, an award or a when, in a text answer` | The same in a text answer, with `Hello there!`. | internal |
| 7803 | match blanks | tag spec case | `answer.compare-settings: matchBlanks on the answer, its award or a when lets a blank match a blank` | `_6^14C`, a blank before the subscript, matches `_6^{14}C` typed only under `matchBlanks`, on the answer, reaching its award, or on a `<when>`; `C_6^{14}` never. The case writes the blank as empty brackets, `()_6^14C`, a blank written on purpose, where the test's `_6^14C`, an operator with nothing before it, is a warning (`math.display-blanks`); it adds `matchBlanks` written on an award. | internal |
| 8003 | parse scientific notation | tag spec case | `answer.reading-settings: parseScientificNotation reads 4E3 as 4000, in the content, an award and the input` | Without `parseScientificNotation`, `4E3` matches only `4E3`; with it, on the answer and on a `<math>` in a `<when>`, `4000` too. | internal |
| 8131 | a function defined by formula uses formula for a response | open: unstated, checkable now | `answer.conditions: a function compared with a function` | The credit is the case's: a function made from the typed formula equals `x^2` when `x^2` is typed. The test's subject is the response: a `<function extend isResponse>` is recorded as the formula typed, which part C (#3664) states, not yet. | |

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
| 5455 | maximum number of attempts | open: unstated, checkable now |  | Not screened yet (part E). | ANSWERS-1.4, internal |
| 5483 | numAttemptsLeft does not go negative when maxNumAttempts is reduced | open: unstated, checkable now |  | Not screened yet (part E). | ANSWERS-1.4, internal |
| 5594 | caps an answer with no maxNumAttempts | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 5614 | the author's smaller maxNumAttempts wins over the flag | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 5630 | a larger flag does not raise the author's maxNumAttempts | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 5647 | flag ${typeof flagValue === "string" ? `"${flagValue}"` : String(flagValue)} means no cap | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 5663 | a numeric string flag is a cap; a fraction rounds down | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 5685 | a flag of 0 allows no submissions | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 5700 | a flag of -Infinity allows no submissions | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 5715 | caps an answer whose maxNumAttempts is not a number | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 5746 | an updateValue can change maxNumAttempts (attribute "${attr}", flags ${JSON.stringify(flags)}) | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 5779 | an updateValue cannot raise maxNumAttempts above the flag | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 5806 | an updateValue to a fraction rounds maxNumAttempts (attribute "${attr}") | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 5847 | $ans.maxNumAttempts reports the limit that applies (flags ${JSON.stringify(flags)}) | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 5869 | a maxNumAttempts changed by an updateValue survives a reload | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 5897 | the cap still holds after reloading saved state | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 5925 | disable after correct | open: unstated, checkable now |  | Not screened yet (part E). | INHERITANCE-1.10, internal |
| 8155 | hand-graded answers | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 8316 | hand-graded answers have showCorrectness false by default | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 8342 | show correctness propagates from section to paragraph to answer | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 8439 | show correctness propagates from document section to li to answer | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 8542 | show correctness propagates from flag | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 9516 | answer label is applied to sugared input and retained by answer | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 9599 | answer label is applied to its one explicit input (ANSWERS-1.7) | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 9679 | accessibility diagnostics if no short description or label when generates input | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 9766 | regression: input accessibility diagnostic climbs to displayable ancestor | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 9809 | with no inputs, a label is optional | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 9861 | description, not label, added to sugared input | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 9940 | exposes the resolved correctness settings, not the raw attribute values (DIAGNOSTICS-2.1) | open: unstated, checkable now |  | Not screened yet (part E). | DIAGNOSTICS-2.1, changed |
| 9982 | color correctness set on sugared inputs | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 10120 | color correctness set on sugared inputs, influenced by document | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 10219 | color correctness turned off when show correctness is false | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 10316 | correctness state variables propagated when forAnswer set on input | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 10875 | answer coloring based on section-wide check work by default | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 10944 | force individual answer coloring  with section-wide check work | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 11009 | answer coloring based on document-wide check work by default | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 11078 | force individual answer coloring  with document-wide check work | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 11143 | focused state variable: implicit math input | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 11185 | focused state variable: implicit text input | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 11227 | focused state variable: explicit inputs via forAnswer | open: unstated, checkable now |  | Not screened yet (part E). |  |
| 11277 | focused state variable: implicit choice input | open: unstated, checkable now |  | Not screened yet (part E). | internal |
| 11322 | focused state variable: answer with no inputs | open: unstated, checkable now |  | Not screened yet (part E). |  |
