# Screening: the `<problem>` tests

Where each of the JavaScript core's `<problem>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`problem.md`](../problem.md), the [`<answer>`](../answer.md) spec, or under a principle; a
principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`problem.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/problem.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The file's tests are about two things. The first two weigh the credit of nested problems
(`problem.credit`, ANSWERS-1.5). The rest are about a container's check work, which is the
`<answer>` spec's (`answer.check-work`, `answer.submit-label`, `answer.show-correctness`): they turn
a problem's, a section's or the document's `sectionWideCheckWork` on and off through a
`<booleanInput>`, after the answers in it were submitted on their own, and read what the container
then reports. Most are `internal` because they find an answer's input through `inputChildren`, and
read whether an answer hands its button to the container (`delegateCheckWork`,
`delegateCheckWorkToAncestor`, `delegateCheckWorkToInput`), whether the container draws its own
(`createSubmitAllButton`) and the container's `justSubmitted`, none of which the schema lists; a
case reads the buttons drawn with `renders` (`checkWork`, `null` where a component draws none).

## [`problem.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/problem.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 159 | problems default to weight 1 | open: unstated, checkable now | `problem.credit: a problem's credit is the weighted mean of its answers' credit`, `ANSWERS-1.5: a section counts with the weight it carries, and the answers of one that doesn't aggregate on their own`, `document.title: the title shows first, and the title property reads it` | Problems nested three deep, each of weight 1, beside an answer in the document: each problem's credit is the weighted mean of its answers and the problems in it, through nine submissions, which `problem.credit` states (the first case checks one level; the second, a problem's weight in the document's credit). What no statement states is `percentCreditAchieved`, read beside each credit as 100 times it (the `answer.weight` case of a document's credit in sections that don't aggregate reads a document's, but no statement says what it is). `$doc.title` reads the document's title (the third case). | internal |
| 304 | problems with weights | open: unstated, checkable now | `problem.credit: a problem's credit is the weighted mean of its answers' credit`, `ANSWERS-1.5: a section counts with the weight it carries, and the answers of one that doesn't aggregate on their own` | The document of the test at line 159, with a `weight` on each problem (0.5 to 5): each weighs in the problem around it, and in the document, by its weight, which `problem.credit` states; no case nests weighted problems. `percentCreditAchieved`, read beside each credit, is stated nowhere. | internal |
| 670 | section wide checkWork in problem | open: unstated, checkable now | `answer.check-work: a problem's check work submits the answers in it, and only those`, `answer.just-submitted: justSubmitted is true from a submission until an edit, entered or not`, `ATTRIBUTES-1.2: a hide that is one reference follows it` | A problem's `sectionWideCheckWork` given by a `<booleanInput>`: off, each answer has its own button and the problem's credit follows them (0.25 to 1); turned on after all four were submitted, the problem draws its button, the answers none, and it reports them just submitted with credit 1, until an input changes; its button then submits all (0.75, 0.5); turned off, the answers have their own buttons again and the credit stays. No statement says what a container's check work shows when it is switched on after its answers were submitted, or off again; the button is the first case's, a reference attribute following its source the third's. | internal |
| 709 | section wide checkWork in section | open: unstated, checkable now | `answer.check-work: a paragraph's check work submits the answers in it, and only those`, `ATTRIBUTES-1.2: a hide that is one reference follows it` | The test at line 670 with an aggregating `<section>` in place of the problem, and the choice input's order shuffled: the same switching on and off, unstated. | internal |
| 748 | document wide checkWork | open: unstated, checkable now | `answer.check-work: documentWideCheckWork is read as sectionWideCheckWork, with a warning`, `answer.check-work: the document's check work colors each input by the document's credit, or by its answer's` | The test at line 670 with the document's `sectionWideCheckWork` given by a `<booleanInput>` inside it: the same switching on and off, unstated; the document's check work is the cases'. | internal |
| 787 | section wide checkWork, show correctness turned off | open: unstated, checkable now | `answer.show-correctness: a section's and a paragraph's showCorrectness pass to the answers in them`, `answer.submit-label: the button's label follows showCorrectness, and an authored one is used either way` | The test at line 670 with `showCorrectness="false"` on the problem, which the problem reports: the switching on and off is unstated; the correctness not shown is the cases'. | internal |
| 831 | document wide checkWork, show correctness turned off | open: unstated, checkable now | `answer.show-correctness: the document's showCorrectness passes through a section and a list item` | The test at line 748 with `showCorrectness="false"` on the document: the switching on and off is unstated; the correctness not shown is the case's. | internal |
| 1150 | outer section wide checkWork supersedes inner section | open: unstated, checkable now | `answer.check-work: a check work nested in it, submitted on its own, uses none of its attempts`, `answer.check-work: a paragraph's check work submits the answers in it, and only those` | A subsection with check work in a section whose `sectionWideCheckWork` a `<booleanInput>` turns on: off, the subsection's button submits its two answers and the outer ones have their own; on, the outer section's button submits all four and the subsection draws none; off again, the subsection's comes back. That a container's check work takes over one nested in it, so the inner draws no button, is stated nowhere: `answer.check-work` states only that the nested one may still be submitted on its own (the first case). | internal |
| 1195 | document wide checkWork supersedes section | open: unstated, checkable now | `answer.check-work: a check work nested in it, submitted on its own, uses none of its attempts` | The test at line 1150 with the document's check work over a section's, after a `<text>` written before the `<document>`: unstated, as there. | internal |
| 1242 | section wide checkWork, submit label | open: unstated, checkable now | `answer.submit-label: a container's button says the same, and an authored label is used either way`, `answer.submit-label: submitLabelNoCorrectness is read as submitLabel, with a warning` | Problems' check-work labels: `Check Work` by default, `Submit Response` with `showCorrectness="false"`, and `submitLabel` (the first case, with sections); `submitLabelNoCorrectness` alone is the label (the second, on an answer). Which wins when both are written, `submitLabel` here, `answer.submit-label` doesn't say. The test reads no diagnostics. |  |
| 1276 | document wide checkWork, submit label | open: unstated, checkable now | `answer.submit-label: a container's button says the same, and an authored label is used either way` | The document's `submitLabel` and `submitLabelNoCorrectness` both written: `submitLabel` is the label, which no statement says. |  |
