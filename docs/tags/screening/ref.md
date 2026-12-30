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

`ref.md` states a ref's link text (its content, else what the reader sees on its target) and where it
leads. The tests read `url` and `linkText`, and `activityId` and `activityUrlPostfix`, which the schema
doesn't list but the core sends to the renderer (`forRenderer`), which builds the link from them: the
cases read the link through `renders`' `link`.

## [`ref.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/ref.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 9 | reference to internal component | tag spec case | `ref.link: a ref leads to the component named, a list's entry too` | A ref to a paragraph leads to it, and shows its content. | internal |
| 40 | reference to external doenetml | tag spec case | `ref.link: a ref leads to another activity, with the hash or the parameters written` | A ref to `doenet:abc` leads to that activity, and shows its content. | internal |
| 70 | reference to external doenetml with hash | tag spec case | `ref.link: a ref leads to another activity, with the hash or the parameters written` | The same with `#p` after the activity. | internal |
| 103 | reference to external doenetml with parameters | tag spec case | `ref.link: a ref leads to another activity, with the hash or the parameters written` | The same with `?cid=def` after the activity. | internal |
| 136 | reference to url | tag spec case | `ref.link: a ref leads to the web address written, with content or none` | A ref to a web address leads to it, and shows its content. | internal |
| 166 | reference to url with no link text | tag spec case | `ref.link: a ref leads to the web address written, with content or none`, `ref.text: a ref to a web address shows the address` | A ref to a web address with no content leads to it, and shows it. | internal |
| 204 | referencing refs | open: unstated, checkable now | `ref.text: a ref to a web address shows the address`, `REFERENCES-1.5` | Refs to a URL, a paragraph and an activity, each shown again by an extend (REFERENCES-1.5) and read as `$ref.url` and `$ref.linkText` in a paragraph. The ref to the URL has no content and shows the URL, as `ref.text` says; what `url` is no statement says. | |
