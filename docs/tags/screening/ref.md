# Screening: the `<ref>` tests

Where each of the JavaScript core's `<ref>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in a tag spec or under a principle;
a principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. `src/test/principles/screening.test.ts` checks the record against
the tests and the spec files.

**Covers:**

- [`ref.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/ref.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

No tag spec states what a `<ref>` does. The tests read its `url` and `linkText`, which the schema
lists and a case can read as `$ref.url` and `$ref.linkText`, beside `activityId` and
`activityUrlPostfix`, which it doesn't list: so they are open, unstated, not internals. What a ref
with no content shows is pending (#3250): on the JavaScript core its target's URL, on the cells
core nothing.

## [`ref.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/ref.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 9 | reference to internal component | open: unstated, checkable now | | A ref to a paragraph of the document: its `url` is `#p` and its `linkText` its content; it names no activity (`activityId` and `activityUrlPostfix` empty, which the schema doesn't list). | internal |
| 40 | reference to external doenetml | open: unstated, checkable now | | A ref to `doenet:abc`: its `url` is as written and its `linkText` its content; `activityId` is `abc`, which the schema doesn't list. | internal |
| 70 | reference to external doenetml with hash | open: unstated, checkable now | | The test at line 40 with `#p` after the activity: the `url` keeps it, and `activityUrlPostfix`, which the schema doesn't list, is `#p`. | internal |
| 103 | reference to external doenetml with parameters | open: unstated, checkable now | | The test at line 40 with `?cid=def` after the activity: the `url` keeps it, and `activityUrlPostfix` is `?cid=def`. | internal |
| 136 | reference to url | open: unstated, checkable now | | A ref to `https://doenet.org` with content: its `url` is as written, its `linkText` its content, and it names no activity. | internal |
| 166 | reference to url with no link text | open: pending a decision | #3250 | A ref to a URL with no content: its `linkText` is the URL on the JavaScript core; what a ref with no content shows waits on #3250 (on the cells core, nothing). | internal |
| 204 | referencing refs | open: pending a decision | #3250 | Refs to a URL, a paragraph and an activity, each shown again by an extend (REFERENCES-1.5) and read as `$ref.url` and `$ref.linkText` in a paragraph. The ref to the URL has no content and shows the URL, which waits on #3250; the rest is unstated. | |
