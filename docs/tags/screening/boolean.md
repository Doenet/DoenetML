# Screening: the `<boolean>` tests

Where each of the JavaScript core's `<boolean>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`boolean.md`](../boolean.md), or under a principle; a principle or a tag statement with no case
yet; the JavaScript core's internals; a duplicate of another test; or open, with why. A test that
checks several things is sorted by the part least covered, and the cases that check the rest are
named beside it. `src/test/principles/screening.test.ts` checks the record against the tests and
the spec files.

**Covers:**

- [`boolean.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/boolean.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

What a number is beyond the clear cases, infinities, `NaN` and complex values among them, is open
(#3501), and the tests that check it are sorted as pending it. The four questions decided on #3540,
#3541, #3542 and #3543 are stated, with cases: where a decision went against what a test expects,
its row says so.

Not covered: the tests of the tags that compute booleans,
[`booleanoperators.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleanoperators.test.ts)
(`<not>`, `<and>`, `<or>`, `<xor>` and the rest) and
[`booleanoperatorsonmath.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleanoperatorsonmath.test.ts)
(`<isInteger>`, `<isNumber>`, `<isBetween>`), are other tags' specs;
[`booleanlist.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleanlist.test.ts)
is `<booleanList>`'s and
[`booleaninput.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleaninput.test.ts)
`<booleanInput>`'s;
[`afterBooleansAndCycles.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/afterBooleansAndCycles.test.ts)
tests cycles and references across many tags, not `<boolean>`.

## [`boolean.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/boolean.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 16 | basic boolean evaluation (VALUES-1.2, VALUES-1.3) | open: pending a decision | #3501, `boolean.content: true and false in any case, with spaces around them`, `boolean.content: a boolean with no content is false, and one written as the whole content is its value`, `boolean.logic: not, and, or and brackets`, `boolean.compare: maths are equal when they are equal as expressions`, `boolean.compare-text: a text compares as text, and plain text beside it is a text`, `VALUES-1.4: a literal number in a boolean is a type mix`, `VALUES-1.4: a word or a symbol in a boolean is a type mix` | Sixty-eight booleans: the keywords in any case and with spaces, logic, comparisons of maths, texts and numbers, and the empty boolean, which the cases named check. Words and symbols written as the whole content (`hello`, `t`, `x`, `not x`) are a type mix (VALUES-1.4), `false` with a warning, which the case named checks; the test reads only their values. It also compares `NaN` and infinities (`0/0 = 0/0`, `3/-0 = 3/0`), on which the cores differ and which #3501 leaves open. A literal number as the content (`<boolean>1</boolean>`) is a type mix, `false` (VALUES-1.4). | VALUES-1.2, changed |
| 156 | boolean based on math is a type mix (VALUES-1.2, VALUES-1.3) | principle case | `VALUES-1.4: a math in a boolean is a type mix; a comparison decides one` | A math input read as a boolean is a type mix, `false` with a warning, and `$mi != 0` decides one, as the input changes. The test also reads `valueMissing`, which isn't public. | VALUES-1.2, changed, internal |
| 213 | boolean based on complex numbers | open: pending a decision | #3501, `VALUES-2.9` | `isnumber`, `isinteger`, `re`, `im` and `abs` of complex numbers, and a complex number's real part read as a boolean. What a number is, complex values among them, is open (#3501); how `isnumber()` reads is VALUES-2.9's. A number read as a boolean is a type mix, `false` (VALUES-1.4), so the test's `<boolean>re($a)</boolean>` being `true` goes against it (#3553). |  |
| 260 | boolean from computation | tag spec case | `boolean.compare: a comparison follows the values it reads` | `mod`, `abs`, `cos`, `floor` and `ceil` of an input, compared, as the input changes. |  |
| 345 | boolean with lists and sequences | open: unstated, checkable now | `boolean.lists: lists compare entry by entry, in order unless one is unordered`, `boolean.compare-text: a text is never split at commas, so it equals a list only of that one text` | Lists of maths, numbers, texts and booleans, ordered and unordered, and a sequence, compared, which the first case checks with `<list>`, and texts compared with lists of texts, which the second checks. No spec states how a list of maths compares with one math or number (`<mathList>1</mathList> = <math>1</math>` is `true` in the test), what an empty list equals (`<mathList></mathList> = <math></math>` is `false`), or how a list compares with maths side by side, a tuple or a comma list (`(1, 2) = <mathList>1 2</mathList>` and `1, 2 = <mathList>1 2</mathList>` are `false`). The decision on #3541 went against the test's `<text>a, b</text> = <textList>a b</textList>` (and `<text>a,b</text>`, and an unordered list) being `true`: a text is never split at commas, so the case has it `false`. |  |
| 422 | element of list, set, composite, or string | open: unstated, checkable now | `ANSWERS-1.6: a boolean compares sets as sets, and a lone value never as a set`, `boolean.intervals: an interval is the set of the reals in it`, `boolean.compare-text: a text isn't a set, so membership in a text is false`, `boolean.case-insensitive: caseInsensitiveMatch ignores letter case in maths and texts` | `elementof` and `notelementof` over lists, sets, sequences, intervals and texts, with and without `caseInsensitiveMatch`. Sets, intervals and texts are the cases named. No spec states membership in a list or a sequence (`1 ∈ <mathList>1 2</mathList>`, `b ∈ <textList>abc</textList>`). The decision on #3541 went against the test's `b ∈ <text>abc</text>` being `true`: a text isn't a set, so the case has it `false`. |  |
| 898 | subset or superset of list or set | open: unstated, checkable now | `ANSWERS-1.6: a boolean compares sets as sets, and a lone value never as a set`, `boolean.intervals: an interval is the set of the reals in it` | `subset`, `superset` and their negations over lists, sets and intervals, with and without `caseInsensitiveMatch`. Sets and intervals are the cases named; no spec states containment of a list. |  |
| 1262 | boolean with texts | tag spec case | `boolean.compare-text: texts written side by side are one text, joined as written`, `boolean.compare-text: a text is never split at commas, so it equals a list only of that one text`, `boolean.compare-text: a text compares as text, and plain text beside it is a text`, `VALUES-2.10: a text compares by its trimmed value` | Texts compared with plain text, with texts side by side and with text lists, which the cases named check, and the trimming and runs of spaces, VALUES-2.10's. The decision on #3541 went against two of the test's expectations: `<text>hello</text><text>there</text>` is `hellothere`, so it doesn't equal `hello there` (the test has `true`), and a text is never split at commas, so a list of `hello` and `there` doesn't equal `hello, there` (the test has `true`). |  |
| 1305 | math errors and invalid targets are not equal, so they are unequal (VALUES-1.2, VALUES-1.3) | principle case | `VALUES-1.3: an empty math, or one that doesn't parse, equals nothing`, `DIAGNOSTICS-2.7: a literal index past an end the DoenetML fixes is an error` | Empty maths and maths that don't parse equal nothing, so `=` is `false` and `!=` `true`. The test also compares an index past the end of a list, an error in its place (DIAGNOSTICS-2.7). | VALUES-1.2, changed |
| 1356 | boolean with number strings for text | open: needs a format feature | `a step for <choiceInput>`, `boolean.compare-text: a text compares as text, and plain text beside it is a text` | A choice input compared with texts as each choice is chosen. A text compared with plain text is the case named. |  |
| 1479 | boolean adapts to text | tag spec case | `boolean.change: a text written to a boolean is taken as true or false in any case, and any other is refused`, `VALUES-1.4: a boolean shows as a word in a text` | A text input bound to a boolean input, with words typed into it (`tRuE`, `0`, `1=0`, `f`, `FALSE`): `true` and `false` in any case are taken and the others refused, which the first case checks. A boolean shows as its word in a text (VALUES-1.4). |  |
| 1652 | boolean does not adapt while number adapts | tag spec case | `boolean.compare: maths are equal when they are equal as expressions` | A number compared with a number and with a math, joined with a boolean by `and`. |  |
| 1669 | overwrite properties when copying | principle case | `REFERENCES-1.5: along a chain of extends of a boolean each link's own comparison setting wins` | `symbolicEquality` and `simplifyOnCompare` written on a chain of extends. |  |
| 1708 | verify fix of boolean simplifyOnCompare bug | tag spec case | `boolean.symbolic-equality: simplifyOnCompare compares a math with its simplified copy` | A math compared with its simplified copy under `symbolicEquality`, with and without `simplifyOnCompare`. |  |
| 1729 | case insensitive match | tag spec case | `boolean.case-insensitive: caseInsensitiveMatch ignores letter case in maths and texts` | Maths and texts differing in letter case, with and without `caseInsensitiveMatch`. |  |
| 1762 | match blanks | tag spec case | `boolean.match-blanks: matchBlanks matches blanks written in place`, `boolean.written-blanks: an operator written with nothing on one side is a warning; empty brackets are a blank on purpose` | `matchBlanks` on maths with blanks written in place (`/a = /a`, `_6^14C`), in the boolean and in `<math>`s. The test reads only the values; the cases named check them, and the warning at an operator written with nothing on one side. |  |
| 1803 | match blanks, symbolicEquality | tag spec case | `boolean.match-blanks: matchBlanks matches blanks written in place` | The test at line 1762 under `symbolicEquality`, which the case named checks too. |  |
| 1844 | boolean with symbolic functions | tag spec case | `boolean.compare: a symbol written with arguments is a function` | Expressions with `f(a)`, `g_2(b)` and `f^3(a)`, equal and not. |  |
| 1894 | symbolicEquality correctly matches negative numbers | tag spec case | `boolean.symbolic-equality: under symbolicEquality a reference is its value written there, signs included` | Negatives built from references to maths, compared under `symbolicEquality`. |  |
