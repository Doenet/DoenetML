# Screening: the tests of the words and numbers the core writes in the document's language

Where each of the JavaScript core's tests in `contentWordsLocale.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`contentWordsLocale.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/contentWordsLocale.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against `document.language` and the specs of the tags that write the words.

## [`contentWordsLocale.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/contentWordsLocale.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 51 | renders English by default | tag spec case | `boolean.properties: the text is the word the boolean is shown with`, `booleanInput.properties: the value is the boolean, the text its word, and prefill stays what was written` | The `text` of booleans and of a boolean input, in English. |  |
| 59 | renders the document's words when it declares a language | tag spec case | `boolean.text: a boolean's text is in the document's language, and its value isn't`, `booleanInput.properties: the text is in the document's language, and the value isn't` | The same in Spanish. |  |
| 67 | keeps `true`/`false` as the value, which is syntax rather than prose | tag spec case | `boolean.text: a boolean's text is in the document's language, and its value isn't` | The value is `true` or `false` whatever the language. |  |
| 80 | reads either spelling back through `text` | tag spec case | `boolean.change: an updateValue writes a boolean's text with either word, in the page's language or as DoenetML has it` | The same document. |  |
| 120 | still rejects a word with whitespace around it | tag spec case | `boolean.change: a text written to a boolean is taken as true or false in any case, and any other is refused` | A word with spaces around it written to a boolean's `text`. The test has it refused; reversed on purpose: the spaces are ignored, as in the boolean's content (`boolean.change`, #3543). |  |
| 145 | follows a `<booleanInput>` as the reader toggles it | tag spec case | `booleanInput.properties: the text is in the document's language, and the value isn't` | The text follows the input as the reader checks it. |  |
| 185 | renders English by default | tag spec case | `answer.submit-label: the button's label follows showCorrectness, and an authored one is used either way` | "Check Work" and "Submit Response". |  |
| 192 | renders the document's words when it declares a language | tag spec case | `answer.submit-label: the default labels are in the document's language, and an authored one stays as written, the English default too` | The same in Spanish. |  |
| 199 | passes an authored label through verbatim, in every language | tag spec case | `answer.submit-label: the button's label follows showCorrectness, and an authored one is used either way`, `answer.submit-label: the default labels are in the document's language, and an authored one stays as written, the English default too` | Labels as written, in English and in Spanish. |  |
| 216 | passes an authored label through even when it is the English default | tag spec case | `answer.submit-label: the default labels are in the document's language, and an authored one stays as written, the English default too` | A label written as "Check Work" stays so in Spanish. |  |
| 230 | keeps the pre-localization value out of an author's reach, an error at load (DIAGNOSTICS-2.1) | principle case | `DIAGNOSTICS-2.7: a property the component doesn't have is an error on a tag, as it is bare` | `submitLabelPreLocalize`, a name of the core's own, is a property an answer doesn't have: an error at the reference, as in the case. The message's words aren't specified. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.7, changed |
| 260 | labels a section-wide button too | tag spec case | `answer.submit-label: a container's button says the same, and an authored label is used either way`, `answer.submit-label: the default labels are in the document's language, and an authored one stays as written, the English default too` | A section's button, in English and in Spanish. |  |
| 276 | reads the root document's own `lang` for its own button | tag spec case | `answer.submit-label: the root document's own button is labeled in its lang` | The same document. The page's language is English, as in the case. |  |
| 296 | reads the root document's own `lang` for its own button when correctness is not shown | tag spec case | `answer.submit-label: the root document's own button is labeled in its lang` | The case's second document. |  |
| 315 | gives a nested <document> its own language, and its contents with it | tag spec case | `document.language: a document in a document has its own language, or that of the one around it, and so has what is in it` | A document in a document, each with an answer. |  |
| 362 | renders English by default | tag spec case | `intComma.groups: the whole part's digits grouped in threes`, `intComma.groups: the digits after the point are kept, and a minus sign stays in front`, `intComma.language: in a page's Spanish, the digits after the point, the zeros written and a text that isn't a number are kept` | The same numbers in English. The zeros written and a text that isn't a number are kept in Spanish, in the third case. |  |
| 375 | groups by the document's own conventions | tag spec case | `intComma.language: in a page's Spanish, the digits after the point, the zeros written and a text that isn't a number are kept`, `intComma.language: a document in Spanish groups with points and a decimal comma` | The same numbers in Spanish. |  |
| 386 | groups in twos where the locale does | tag spec case | `intComma.language: the digits stay 0 to 9 in a language that has its own, and a regional tag groups as its language does` | The case's second document. |  |
| 398 | counts in Latin digits under a locale that does not | tag spec case | `intComma.language: the digits stay 0 to 9 in a language that has its own, and a regional tag groups as its language does` | The same numbers in Bangla, whose own digits aren't used. |  |
| 416 | pluralizes in English | tag spec case | `pluralize.noun: one noun is made plural` | A noun in English. |  |
| 422 | leaves the text alone elsewhere, and says so | tag spec case | `pluralize.english-only: in a page's Spanish, pluralForm works, whatever number it is based on, and a regional English is English` | A noun with no `pluralForm` in Spanish: unchanged, with a warning. The message's words aren't specified. |  |
| 449 | uses an authored `pluralForm` in any language | tag spec case | `pluralize.english-only: in a page's Spanish, pluralForm works, whatever number it is based on, and a regional English is English` | The same three. |  |
| 482 | counts every dialect of English as English | tag spec case | `pluralize.english-only: in a page's Spanish, pluralForm works, whatever number it is based on, and a regional English is English` | The case's second document. |  |
| 512 | renders English by default | tag spec case | `piecewiseFunction.shown: pieces with one formula share a line, their numbers joined where they meet` | Two intervals joined by "or". |  |
| 518 | joins the intervals in the document's language | tag spec case | `piecewiseFunction.shown: the words among the cases are in the document's language` | The same in Spanish. |  |
| 535 | writes `if` and `otherwise` in English by default | tag spec case | `piecewiseFunction.shown: each kind of end, one number, and otherwise` | "if" and "otherwise". |  |
| 541 | writes `if` and `otherwise` in the document's language | tag spec case | `piecewiseFunction.shown: the words among the cases are in the document's language` | The same in Spanish. |  |
