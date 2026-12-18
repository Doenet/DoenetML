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

Four questions about what a boolean reads are open, and the tests that check them are sorted as
pending them: what a boolean is whose content is a word, a symbol or a blank written in place, or
doesn't parse (#3540); how texts side by side, a text against a list, and membership in a text
compare (#3541); whether an interval is a set in a membership or a containment (#3542); and which
texts a boolean takes when a text is written to it (#3543). What a number is beyond the clear
cases, infinities, `NaN` and complex values among them, is open too (#3501).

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
| 16 | basic boolean evaluation (VALUES-1.2, VALUES-1.3) | open: pending a decision | #3540, #3501, `boolean.content: true and false in any case, with spaces around them`, `boolean.content: a boolean with no content is false, and one written as the whole content is its value`, `boolean.logic: not, and, or and brackets`, `boolean.compare: maths are equal when they are equal as expressions`, `boolean.compare-text: a text compares as text, and plain text beside it is a text`, `VALUES-1.4: a literal number in a boolean is a type mix` | Sixty-eight booleans: the keywords in any case and with spaces, logic, comparisons of maths, texts and numbers, and the empty boolean, which the cases named check. It also reads words and symbols written as the whole content (`hello`, `t`, `x`, `not x`), which #3540 leaves open, and compares `NaN` and infinities (`0/0 = 0/0`, `3/-0 = 3/0`), on which the cores differ and which #3501 leaves open. A literal number as the content (`<boolean>1</boolean>`) is a type mix, `false` (VALUES-1.4). | VALUES-1.2, changed |
| 156 | boolean based on math is a type mix (VALUES-1.2, VALUES-1.3) | principle case | `VALUES-1.4: a math in a boolean is a type mix; a comparison decides one` | A math input read as a boolean is a type mix, `false` with a warning, and `$mi != 0` decides one, as the input changes. The test also reads `valueMissing`, which isn't public. | VALUES-1.2, changed, internal |
| 213 | boolean based on complex numbers | open: pending a decision | #3501, `VALUES-2.9` | `isnumber`, `isinteger`, `re`, `im` and `abs` of complex numbers, and a complex number's real part read as a boolean. What a number is, complex values among them, is open (#3501); how `isnumber()` reads is VALUES-2.9's. |  |
| 260 | boolean from computation | tag spec case | `boolean.compare: a comparison follows the values it reads` | `mod`, `abs`, `cos`, `floor` and `ceil` of an input, compared, as the input changes. |  |
| 345 | boolean with lists and sequences | open: pending a decision | #3541, `boolean.lists: lists compare entry by entry, in order unless one is unordered` | Lists of maths, numbers, texts and booleans, ordered and unordered, and a sequence, compared, which the case named checks with `<list>`. The test also compares texts with lists of texts (`<text>a, b</text> = <textList>a b</textList>`), which #3541 leaves open. |  |
| 422 | element of list, set, composite, or string | open: pending a decision | #3542, #3541, `ANSWERS-1.6: a boolean compares sets as sets, and a lone value never as a set`, `boolean.case-insensitive: caseInsensitiveMatch ignores letter case in maths and texts` | `elementof` and `notelementof` over lists, sets, sequences, intervals and texts, with and without `caseInsensitiveMatch`. Whether an interval is a set there is open (#3542), and so is membership in a text (#3541). |  |
| 898 | subset or superset of list or set | open: pending a decision | #3542, `ANSWERS-1.6: a boolean compares sets as sets, and a lone value never as a set` | `subset`, `superset` and their negations over lists, sets and intervals, with and without `caseInsensitiveMatch`. Whether an interval is a set there is open (#3542). |  |
| 1262 | boolean with texts | open: pending a decision | #3541, `boolean.compare-text: a text compares as text, and plain text beside it is a text` | Texts compared with plain text, with texts side by side and with text lists. Texts side by side and a text against a list are open (#3541); the trimming and runs of spaces are VALUES-2.10's. |  |
| 1305 | math errors and invalid targets are not equal, so they are unequal (VALUES-1.2, VALUES-1.3) | principle case | `VALUES-1.3: an empty math, or one that doesn't parse, equals nothing`, `DIAGNOSTICS-2.7: a literal index past an end the DoenetML fixes is an error` | Empty maths and maths that don't parse equal nothing, so `=` is `false` and `!=` `true`. The test also compares an index past the end of a list, an error in its place (DIAGNOSTICS-2.7). | VALUES-1.2, changed |
| 1356 | boolean with number strings for text | open: needs a format feature | `a step for <choiceInput>`, `boolean.compare-text: a text compares as text, and plain text beside it is a text` | A choice input compared with texts as each choice is chosen. A text compared with plain text is the case named. |  |
| 1479 | boolean adapts to text | open: pending a decision | #3543, `VALUES-1.4: a boolean shows as a word in a text` | A text input bound to a boolean input, with words typed into it (`tRuE`, `0`, `1=0`, `f`, `FALSE`). Which texts a boolean takes is open (#3543). A boolean shows as its word in a text (VALUES-1.4). |  |
| 1652 | boolean does not adapt while number adapts | tag spec case | `boolean.compare: maths are equal when they are equal as expressions` | A number compared with a number and with a math, joined with a boolean by `and`. |  |
| 1669 | overwrite properties when copying | principle case | `REFERENCES-1.5: along a chain of extends of a boolean each link's own comparison setting wins` | `symbolicEquality` and `simplifyOnCompare` written on a chain of extends. |  |
| 1708 | verify fix of boolean simplifyOnCompare bug | tag spec case | `boolean.symbolic-equality: simplifyOnCompare compares a math with its simplified copy` | A math compared with its simplified copy under `symbolicEquality`, with and without `simplifyOnCompare`. |  |
| 1729 | case insensitive match | tag spec case | `boolean.case-insensitive: caseInsensitiveMatch ignores letter case in maths and texts` | Maths and texts differing in letter case, with and without `caseInsensitiveMatch`. |  |
| 1762 | match blanks | open: pending a decision | #3540, `boolean.match-blanks: matchBlanks lets a blank match a blank` | `matchBlanks` on maths with blanks written in place (`/a = /a`). A blank written in a comparison is open (#3540); `matchBlanks` on blanks typed into inputs is the case named. |  |
| 1803 | match blanks, symbolicEquality | open: pending a decision | #3540, `boolean.match-blanks: matchBlanks lets a blank match a blank` | The test at line 1762 under `symbolicEquality`. |  |
| 1844 | boolean with symbolic functions | tag spec case | `boolean.compare: a symbol written with arguments is a function` | Expressions with `f(a)`, `g_2(b)` and `f^3(a)`, equal and not. |  |
| 1894 | symbolicEquality correctly matches negative numbers | tag spec case | `boolean.symbolic-equality: under symbolicEquality a reference is its value written there, signs included` | Negatives built from references to maths, compared under `symbolicEquality`. |  |
