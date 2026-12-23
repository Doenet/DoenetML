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

`ref.md` states a ref's link text: its content, else what the reader sees on its target. The tests
also read its `url` and `linkText`, which the schema lists and a case can read as `$ref.url` and
`$ref.linkText`, though no statement says what `url` is, and `activityId` and
`activityUrlPostfix`, which the schema doesn't list but the core sends to the renderer
(`forRenderer`), which builds the link from them. Those are what a reader gets, not internals, and
`renders` has no field for them yet, so the tests that read them need one (`a renders field`).

## [`ref.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/ref.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 9 | reference to internal component | open: needs a format feature | `a renders field` | A ref to a paragraph of the document: its `url` is `#p` and its `linkText` its content; it names no activity (`activityId` and `activityUrlPostfix` empty). `renders` has no field for `activityId` and `activityUrlPostfix`; `url` is unstated. | internal |
| 40 | reference to external doenetml | open: needs a format feature | `a renders field` | A ref to `doenet:abc`: its `url` is as written and its `linkText` its content; `activityId` is `abc`. `renders` has no field for `activityId` and `activityUrlPostfix`; `url` is unstated. | internal |
| 70 | reference to external doenetml with hash | open: needs a format feature | `a renders field` | The test at line 40 with `#p` after the activity: the `url` keeps it, and `activityUrlPostfix` is `#p`. `renders` has no field for `activityId` and `activityUrlPostfix`; `url` is unstated. | internal |
| 103 | reference to external doenetml with parameters | open: needs a format feature | `a renders field` | The test at line 40 with `?cid=def` after the activity: the `url` keeps it, and `activityUrlPostfix` is `?cid=def`. `renders` has no field for `activityId` and `activityUrlPostfix`; `url` is unstated. | internal |
| 136 | reference to url | open: needs a format feature | `a renders field` | A ref to `https://doenet.org` with content: its `url` is as written, its `linkText` its content, and it names no activity. `renders` has no field for `activityId` and `activityUrlPostfix`; `url` is unstated. | internal |
| 166 | reference to url with no link text | open: needs a format feature | `a renders field`, `ref.text: a ref to a web address shows the address` | A ref to a URL with no content shows the URL, which the case checks (the cells core shows nothing, #4150); the test reads it as `linkText`. It also reads its `url`, `https://doenet.org`, and its empty `activityId` and `activityUrlPostfix`, which no case checks. `renders` has no field for `activityId` and `activityUrlPostfix`; `url` is unstated. | internal |
| 204 | referencing refs | open: unstated, checkable now | `ref.text: a ref to a web address shows the address`, `REFERENCES-1.5` | Refs to a URL, a paragraph and an activity, each shown again by an extend (REFERENCES-1.5) and read as `$ref.url` and `$ref.linkText` in a paragraph. The ref to the URL has no content and shows the URL, as `ref.text` says; what `url` is no statement says. | |
