# Screening: the `<document>` tests

Where each of the JavaScript core's `<document>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`document.md`](../document.md), the [`<answer>`](../answer.md) spec, or under a principle; a
principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`document.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/document.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The credit tests are ANSWERS-1.5's and `document.credit`'s. Several are `internal` because they
find an answer's input through `inputChildren`, or read what the document weighs
(`componentCreditAchieved`, `scoredDescendants`, `componentNumberByAnswerName`) and the credit a
submission would record (`creditAchievedIfSubmit`), which the schema doesn't list; a case reads the
credit, `$d.creditAchieved`.

The language tests read the document's `locale`, which the schema lists, and `renderedLang`, which
it doesn't but the core sends the renderer, as the `lang` attribute drawn on a document; `renders`
has no field for it. Several load the document in a host's locale (`documentLocale`), which a case
can't set.
No statement states a document's `lang` or `locale`; the cells core refuses `lang` on a
`<document>` (#2994), and what `lang` changes is known to be partial (#3537, #4027).

The loop at line 1060, "a section with nothing to weigh behaves as weight 0", names its tests by a
variable, `it(label, …)`, which a record can't list: it isn't in the table until its name is
written as a template. Each of its seven tests loads a document twice, once with a section of
nothing to weigh and once with `weight="0"` on it, and checks that every credit comes out the same
(ANSWERS-1.5): the score, the check-work button's, the parts and their weights, and the items.

## [`document.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/document.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 12 | get 1 for document credit with nothing | tag spec case | `document.credit: a document with nothing to weigh has credit 1` | A document with nothing to weigh has credit 1, read through an extend of `$_document1.creditAchieved`. |  |
| 27 | document credit when have problem with nothing | principle case | `ANSWERS-1.5: a problem with nothing to score adds no weight` | A problem with nothing to score beside an answer: the document's credit is the answer's, 0 then 1. | internal |
| 75 | get document credit even when have composites as a siblings | tag statement, no case yet | `document.credit`, `document.credit: the document's credit follows its answers` | An answer whose award reads a math in a `<group>`, which reads one in a `<setup>`: the document's credit follows the answer, 0 then 1. `document.credit` states it; its case has no group or setup beside the answer. | internal |
| 124 | component credit achieved, don't skip weight 0 | tag statement, no case yet | `document.credit`, `answer.weight: an answer of weight 0 beside a weighted one counts for nothing`, `ANSWERS-1.5: a section counts with the weight it carries, and the answers of one that doesn't aggregate on their own` | Answers and problems in the document, one of each of weight 0: the document's credit is the weighted mean of the others, 1/3, 2/3, 1, and a weight-0 answer or problem submitted changes nothing. `document.credit` states it; no case weighs a weight-0 problem in the document (the cases check a weight-0 answer in a paragraph, and a problem's weight in the document). The test also reads the credit of each part, `componentCreditAchieved`, which isn't public. | internal |
| 297 | explicit document tag, ignore outer blank strings | JavaScript internals |  | A `<document>` written with blank lines around it is the only component, and holds only its text: it reads the core's components and the document's `activeChildren`. | internal |
| 336 | standalone <description> does not crash | tag spec case | `description.stray: a description directly in a document isn't drawn, with a warning at the document` | A `<description>` written alone, directly in the document, loads without crashing (it once crashed, #1147): the document doesn't take it, so it isn't drawn, with a warning at the document (`description.stray`, DIAGNOSTICS-2.1), which the case checks. The JavaScript core draws it with no warning (#4127); the cells core gives no warning (#4128). The test reads no diagnostics. |  |
| 381 | defaults to en | open: unstated, checkable now | #2994 | A document with no `lang`, in no host's locale, has the `locale` `en`. No statement states a document's `locale`; a case reads `$d.locale`. |  |
| 385 | uses the host locale when the document declares none | open: needs a format feature | `a load in a host's locale` | A document with no `lang` takes the host's locale, `es-MX`. |  |
| 389 | lets an authored lang override the host locale | open: needs a format feature | `a load in a host's locale` | `lang="fr"` is the locale, over the host's `es-MX`. |  |
| 398 | normalizes a hand-typed tag to canonical casing | open: unstated, checkable now | #2994, #3537 | `lang="ES-mx"` is the locale `es-MX`, in no host's locale. No statement states `lang`; a case could check `$d.locale`, which the cells core can't give while it refuses `lang` on a document. |  |
| 406 | matches the attribute name case-insensitively | open: unstated, checkable now | #2994 | `Lang="fr"` is read as `lang`: the locale is `fr`. The host's `es-MX` doesn't change the result (with no host, a core that ignored `Lang` would read `en`), so a case could check `$d.locale`; no statement states `lang`, and the cells core refuses it on a document. |  |
| 421 | ignores a blank lang and falls back | open: needs a format feature | `a load in a host's locale` | A blank `lang` is none: the locale is the host's, `de`. |  |
| 427 | lets a nested document inherit from its ancestor | open: unstated, checkable now | #2994 | A document with no `lang` inside one with `lang="fr"` is in French. The host's `es-MX` doesn't change the result (with no host, the wrong answer is `en`), so a case could check `$inner.locale`; no statement states `lang`, and the cells core refuses it on a document. |  |
| 434 | treats a blank lang on a nested document as absent | open: unstated, checkable now | #2994 | A blank `lang` on a nested document is none: it is in its ancestor's French. The host's `es-MX` doesn't change the result, as at line 427; unstated. |  |
| 439 | lets a nested document declare its own lang | open: unstated, checkable now | #2994 | A nested document's `lang="de"` is its locale, inside a French one. The host's `es-MX` doesn't change the result; unstated. |  |
| 461 | is null on the outermost document | open: needs a format feature | `a renders field` | `renderedLang`, which the core sends the renderer (it becomes the `lang` attribute drawn on the document), is null on the outermost document. `renders` has no field for it, and no statement states it. | internal |
| 476 | is null on a nested document that inherits | open: needs a format feature | `a renders field` | `renderedLang`, sent to the renderer, is null on a nested document with no `lang`. | internal |
| 487 | labels a nested document in another language | open: needs a format feature | `a renders field` | `renderedLang`, sent to the renderer, is a nested document's `lang` when it differs from the one around it. | internal |
| 498 | is null when a nested document restates the same language | open: needs a format feature | `a renders field` | `renderedLang`, sent to the renderer, is null on a nested document whose `lang` is its ancestor's in other letter case. | internal |
| 511 | is null when a nested document restates the host's locale | open: needs a format feature | `a renders field`, `a load in a host's locale` | `renderedLang`, sent to the renderer, is null on a nested document whose `lang` is the host's locale. | internal |
| 524 | is null when a nested document restates the default English | open: needs a format feature | `a renders field` | `renderedLang`, sent to the renderer, is null on a nested document whose `lang` is `en`, the default. | internal |
| 537 | labels a nested document in a language other than the host's | open: needs a format feature | `a renders field`, `a load in a host's locale` | `renderedLang`, sent to the renderer, is a nested document's `lang` when it differs from the host's locale. | internal |
| 548 | follows the language in effect through intervening documents | open: needs a format feature | `a renders field` | `renderedLang`, sent to the renderer, compares a nested document's `lang` with the language in effect through the documents between. | internal |
| 562 | labels a nested document that returns to an outer language | open: needs a format feature | `a renders field` | `renderedLang`, sent to the renderer, is set on a document that returns to the outermost one's language after a middle one changed it. | internal |
| 583 | an attribute a document doesn't have is an error at the attribute, and the document loads | principle, no case yet | `DIAGNOSTICS-2.8`, `DIAGNOSTICS-2.5`, `DIAGNOSTICS-2.8: an attribute the tag doesn't have is an error at the attribute; the tag is made, a box after it` | An attribute a `<document>` doesn't have (`foo`, `uniqueVariants`, `NAME`) is error `e0004` at the attribute, with no warning, and the document loads and shows its paragraph. DIAGNOSTICS-2.8 states the error, and DIAGNOSTICS-2.5 that the rest of the document is made; the case checks it on a `<math>`, and no case on a `<document>`, which the error can't replace (it once failed to load, #2614). The cells core marks an attribute it doesn't support at the whole tag (ADR 0021). | DIAGNOSTICS-2.4, DIAGNOSTICS-2.5, DIAGNOSTICS-2.8, internal |
| 666 | a document with no answers | tag spec case | `document.credit: a document with nothing to weigh has credit 1` | A document with no answers has credit 1. The test also reads `creditAchievedIfSubmit`, which isn't public. |  |
| 676 | a document whose answers all have weight 0 | tag spec case | `answer.weight: a container whose answers all weigh 0 has full credit, whatever is submitted` | A document whose answers all weigh 0 has credit 1, and a response typed, then submitted, doesn't change it; the case checks it after each typing and the submit. The checks after the typing, like the test's own, would pass with the typing left out: with every answer weighing 0, the credit is 1 whatever is typed. The test also reads `creditAchievedIfSubmit`. | internal |
| 714 | an empty problem beside a correct answer | principle, no case yet | `ANSWERS-1.5`, `ANSWERS-1.5: a problem with nothing to score adds no weight` | A problem with no answers has credit 1 of its own, which ANSWERS-1.5 states and no case reads; beside an answer, the document's credit is the answer's, 0 then 1 (the case). The test also reads `creditAchievedIfSubmit`, 1 once the correct response is typed, which isn't public. | internal |
| 767 | aggregating sections with no answers, or only weight-0 answers | principle, no case yet | `ANSWERS-1.5`, `answer.weight: a container whose answers all weigh 0 has full credit, whatever is submitted`, `ANSWERS-1.5: a problem with nothing to score adds no weight` | Aggregating sections with no answers, with only weight-0 answers, and a subsection with no answers in a section beside an answer: each empty one has credit 1 of its own and weighs nothing around it, so the section and the document follow the one answer, 0 then 1. That an empty section's own credit is 1, and an empty subsection weighs nothing in its section, is ANSWERS-1.5's, which no case checks; the weight-0 container and the empty problem in the document are the cases'. | internal |
| 835 | a part with nothing to weigh, nested or not, in the document's items | open: needs a format feature | `the "submitted" event`, `ANSWERS-1.5: a problem with nothing to score adds no weight` | Which parts are the document's items, and the item each answer is numbered by: a problem with no answers, or only an empty section, is not an item; one holding only weight-0 answers is, with weight 0. A host learns an answer's item through what a submission reports; the test reads the document's private state. The credit, 0, is the case's. | internal |
| 1060 | label | principle, no case yet | `ANSWERS-1.5`, `ANSWERS-1.5: a problem with nothing to score adds no weight` | One test per entry of the `cases` list ("a section with nothing to weigh behaves as weight 0"), each named by its `label`: a section, problem, paragraph or cascade step with no answers, or only weight-0 ones, gives the same score, check-work button, items and item numbers as the same container written with `weight="0"`, under section-wide check work, nested, and as cascade steps. ANSWERS-1.5 states that it adds no weight; no case compares the two forms. The test reads `componentCreditAchieved`, `componentNumberByAnswerName` and `creditAchievedForCheckWork`, which aren't all public. | internal |
