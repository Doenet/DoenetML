# Screening: the `<p>` tests

Where each of the JavaScript core's `<p>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`p.md`](../p.md), or under a principle; a principle or a tag statement with no case yet; the
JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`p.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/p.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests read a paragraph's `text`, which the schema lists; a case reads it through `$p.text`.
`p.content` states that the text is the text of what the paragraph draws, values included, but its
case writes only text and an `<em>`: a math's text in it, and a space written between two tags, are
the statement's with no case yet.

## [`p.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/p.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | two paragraphs | tag spec case | `p.content: a paragraph's text is its content's text` | Each of two paragraphs of text has that text as its `text`. | |
| 28 | paragraph with math | tag statement, no case yet | `p.content`, `p.content: a paragraph draws its content in order` | A paragraph's `text` includes the text of a `<math simplify>` in it, `2 x` for `x+x`. The statement says the text is that of what the paragraph draws, values included; the case of its text has no math in it, and the case that draws a math reads what is shown, not the text. | |
| 41 | spaces preserved between tags | tag statement, no case yet | `p.content`, `p.content: a paragraph's text is its content's text` | A space written between a `<text>` and a `<math>`, with nothing else between them, is kept in the paragraph's `text`: `Hello x`. The case's space is part of a string beside a tag, not a string of only a space between two tags. | |
| 54 | paragraphs with brs inside an hr between | open: another spec | `<hr>`, `br.line-break: the text on both sides of a line break is drawn` | Two paragraphs with a `<br/>` in each and an `<hr/>` between them load with no error and no warning, and a `<br/>` is a space in the paragraph's `text`. No spec states `<hr>`; the text on both sides of a line break being drawn is the `<br>` case's, which reads what is shown, not the `text`. | |
