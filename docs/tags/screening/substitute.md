# Screening: `<substitute>`

Where each test of `substitute.test.ts` went, by the line it starts on, sorted into the categories of the
[README](../README.md#the-categories): a case in a tag spec or under a principle; a principle or a
tag statement with no case yet; the JavaScript core's internals; a duplicate of another test; or
open, with why. A test that checks several things is sorted by the part least covered, and the
cases that check the rest are named beside it. `src/test/principles/screening.test.ts` checks the
record against the tests and the spec files.

**Covers:**

- [`substitute.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/substitute.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests read both `one`, the `<substitute>`, and `one[1]`, the component it makes, which are the same
value; the cases read what it shows.

## [`substitute.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/substitute.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 41 | substitute into string sugared to math | tag spec case | `substitute.math: every place of a symbol, in text, in a math and in a substitute` | Text in a substitute, and a substitute in a substitute, read as maths. |  |
| 58 | substitute into string sugared to math, explicit type | tag spec case | `substitute.math: every place of a symbol, in text, in a math and in a substitute` | The same with `type="math"` written. |  |
| 75 | substitute into math | tag spec case | `substitute.math: every place of a symbol, in text, in a math and in a substitute` | The same with a `<math>` in it. |  |
| 92 | change simplify | tag spec case | `substitute.follows: a math follows its content, match, replacement and simplify`, `substitute.display: simplify is none unless written, and full with no value` | `simplify` from a text input, `none`, `full` and `false`. |  |
| 147 | substitute with math, is global substitution | tag spec case | `substitute.math: every place of a symbol, in text, in a math and in a substitute` | Every place each symbol is in is replaced. |  |
| 165 | dynamically change parameters, in math | tag spec case | `substitute.follows: a math follows its content, match, replacement and simplify` | The content, the match and the replacement from math inputs, the match gone and back. |  |
| 259 | substitute does not change numbers in math | tag spec case | `substitute.math: a match that isn't one symbol is an error at it, a number, a power, a product, a sum or a reference to one`, `substitute.math: every place of a symbol, in text, in a math and in a substitute` | The test pins that `match="1"` replaces nothing; it is an error at `match`, since it is no symbol: the first (#5420). That a number beside the symbol stays is the second. |  |
| 290 | substitute into string sugared to text | tag spec case | `substitute.text: every place of a text, in any case and inside a word, a space counted` | Text in a text substitute, in any case, and one in another. |  |
| 330 | substitute into text | tag spec case | `substitute.text: every place of a text, in any case and inside a word, a space counted` | The same with a `<text>` in it. |  |
| 364 | substitute into text, match case | tag spec case | `substitute.case: matchCase replaces only the case written` | `matchCase`. |  |
| 396 | substitute into text, preserve case | tag spec case | `substitute.case: preserveCase gives the replacement the case of what it replaces` | `preserveCase`, with three replacements. |  |
| 440 | substitute into text, match whole word | tag spec case | `substitute.whole-word: a match inside a word isn't replaced, and one with spaces is where words are beside them` | `matchWholeWord`. |  |
| 472 | substitute into text, match whole word with spaces | tag spec case | `substitute.whole-word: a match inside a word isn't replaced, and one with spaces is where words are beside them` | `matchWholeWord` with spaces at the ends of the match. |  |
| 504 | substitute into text, is global substitution | tag spec case | `substitute.text: every place of a text, in any case and inside a word, a space counted` | Every place the match is in, inside words too. |  |
| 526 | change pattern and replaces in text | tag spec case | `substitute.follows: a text follows its content, match and replacement` | The content, the match and the replacement from text inputs. |  |
| 625 | modify in inverse direction, math | tag spec case | `substitute.change: a value typed into an input bound to a math substitute goes to its content, unless the replacement was there already, isn't one symbol, or the value holds the match` | A change to what a math substitute makes goes back to its content, and each way it is refused: the replacement already in the content, a replacement that isn't one symbol, and a new value that holds the match; with subscripts too. |  |
| 1014 | modify in inverse direction, text | tag spec case | `substitute.change: a value typed into an input bound to a text substitute goes to its content, unless the replacement was there already or the value holds the match`, `substitute.change: with matchWholeWord, matchCase and preserveCase, a change goes back only where each still tells the match and the replacement apart` | The same for a text, with `matchWholeWord`, `matchCase` and `preserveCase` turned on. |  |
| 1702 | substitute with incomplete attributes does nothing | tag spec case | `substitute.missing: a substitute with no match, no replacement or neither is an error at it, of a math or a text` | The test pins that a substitute with no `match` or no `replacement` shows its content; it is an error at the tag, one it can't work without (DIAGNOSTICS-2.1; #5361). |  |
| 1740 | rounding with math | tag spec case | `substitute.display: it rounds as its content does unless it writes its own, and a math made from it may write its own` | Each display setting on the content, on the substitute and on a math made from it, `padZeros` carried through. The test reads the LaTeX, the case what is shown. |  |
| 1982 | renders, and says once what the type was treated as | tag spec case | `substitute.type: an empty type is one warning at type, one that is neither is one error, and the substitute is a math`, `DIAGNOSTICS-2.8: a type a slider or a substitute doesn't take is an error at it, and the tag is made as with none` | The test pins an info at the tag for `type="banana"`; it is an error at `type` (DIAGNOSTICS-2.8). It is the one diagnostic. |  |
| 2002 | leaves a type the component does accept alone | tag spec case | `substitute.math: every place of a symbol, in text, in a math and in a substitute`, `substitute.text: every place of a text, in any case and inside a word, a space counted` | No diagnostic with a type a substitute takes, or none. |  |
| 2020 | reads an accepted type written in any spelling the same way | tag spec case | `substitute.type: a type in another case or with spaces around it is that type` | A type in capitals or with spaces around it. |  |
| 2054 | treats an empty type as the default, everywhere | tag spec case | `substitute.type: an empty type is one warning at type, one that is neither is one error, and the substitute is a math` | The test pins an info for `type=""`; it is a warning at `type` (DIAGNOSTICS-2.8). The substitute is a math's. |  |
