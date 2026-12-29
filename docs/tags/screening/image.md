# Screening: the `<image>` tests

Where each of the JavaScript core's `<image>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`image.md`](../image.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`image.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/image.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

`image.md` states the size an image is drawn at, its description, and the license names and links
`licenseCodes` gives. Its `horizontalAlign` and `displayMode`, and the `licenseName` and
`licenseUrl` attributes, are listed in the schema, so a case can read them (`$i.horizontalAlign`);
no statement says what they are, and those tests are open, unstated. An image in a graph, placed at
an anchor, dragged or rotated, is the graph specs'.

## [`image.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/image.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 33 | image sizes | open: unstated, checkable now | `image.size: an image is drawn at a named size, or at the size nearest its width`, `ATTRIBUTES-1.1` | Each named size, and widths in pixels and in percents, drawn at the size nearest, which the case checks with fewer widths. A width with no unit is pixels; a width halfway between two sizes (40%, 60%) is drawn at the smaller, which "nearest" leaves open; an unknown `size` and a `width` that isn't a length are the default, medium, as ATTRIBUTES-1.1 makes them (an error at the attribute, which the test doesn't read). | |
| 122 | horizontal align | open: unstated, checkable now | `ATTRIBUTES-1.1` | `horizontalAlign` is `center` by default, and `left`, `right` or `center` as written; an unknown value is the default (ATTRIBUTES-1.1). No statement says what it is. | |
| 159 | displayMode | open: unstated, checkable now | `ATTRIBUTES-1.1` | `displayMode` is `block` by default, or `inline` as written; an unknown value is the default. Unstated. | |
| 189 | image in graph | tag spec case | `graph.anchor: an image placed at an anchor is dragged by it`, `graph.anchor: an anchor, a position and the settings that hold an image, from inputs, and an anchor and draggable changed by inputs bound to them`, `graph.anchor: an image held by fixLocation or fixed follows the input its anchor is written from, and refuses one bound to it` | An image in a graph at its anchor, moved, made draggable, fixed and fixed in location (`test_in_graph`): its anchor, position and `draggable` from inputs and from inputs bound to them, `draggable="false"` refusing a drag, and `fixLocation` and `fixed` refusing the bound inputs, `fixed` a bound `disabled` too (INHERITANCE-1.1), while the image follows the inputs it is written from. The cells core takes none of these on an image (#4253). |  |
| 200 | rotate image in graph | open: another spec | `<graph>` | An image's `rotate` in a graph, from an input and changed through `$image1.rotate`: the graph specs'. | |
| 246 | image in graph, handle bad anchor coordinates | tag spec case | `math.anchor: an anchor whose value isn't a point is an info, and the last point is kept` | An image's anchor from a math input whose value isn't a point, then is: an info at the anchor, and it keeps its last point, as `math.anchor` states. The test pins the JavaScript core's old behavior, the anchor taking the value that isn't a point with no info, which `math.anchor` reverses on purpose (#3488). |  |
| 303 | accessibility diagnostic if no short description specified and decorative is not set | principle case | `DIAGNOSTICS-1.3: a graph, an image and a video with no short description, or an empty or blank one, are each reported at the opening tag` | An image with no short description and not `decorative` gets a level-1 accessibility diagnostic at `<image`, and no other diagnostic; the case's `i5` is, as the test's, an image with no source at all, which gets no warning on either core. The message's words aren't the rule (Tier 3). | |
| 328 | with description | tag spec case | `image.description: a description written in an image describes it` | A `<description>` written in an image is drawn as its long description, which the case reads with `renders`' `description`. The test also reads `childIndicesToRender` and `activeChildren`, which aren't public. | internal |
| 358 | deprecated `description` attribute still becomes the short description, with a warning | tag spec case | `shortDescription.description-attribute: an image's description attribute is its short description, with a deprecation warning` | The attribute `description`, from version 0.6, is the image's short description, with the deprecation warning `w0120` at the attribute and no accessibility diagnostic. | |
| 394 | license codes derive names and urls | open: unstated, checkable now | `image.license: CC-BY and CC0 give their names and links`, `image.license: a code is read without case, and licenseVersion picks the version linked` | `licenseCodes` give `licenseNames` and `licenseUrls`, one entry per code, matched without case, with `licenseVersion` in a Creative Commons URL, which the cases check for one code at a time. Two codes at once (CC-BY-SA with CC0), MIT, and `licenseVersion` ignored for a license that isn't versioned are unstated. | |
| 460 | license names and urls fall back to preliminary attributes only when no codes are given | open: unstated, checkable now | | With no codes, `licenseName` and `licenseUrl` are the lists' one entry; codes win over them; a name with no URL has an empty URL, and a URL with no name gives empty lists. Unstated. | |
| 525 | unknown license codes are dropped with a diagnostic | tag spec case | `image.license: a code that isn't a license code is an error, and the image has no license` | The test pins the old behavior: an unknown code is dropped from `licenseCodes` and the known ones still give their names. ATTRIBUTES-1.1 reverses it on purpose: the unknown code is an error at the attribute and the image is made with no codes, which the case states (the JavaScript core fails it, #3072). | |
| 548 | when all license codes are unknown, fall back to preliminary attributes or empty lists | open: unstated, checkable now | `image.license` | With every code unknown, the lists are empty, or `licenseName` and `licenseUrl`: as `image.license` makes the image, as if `licenseCodes` weren't written. What `licenseName` and `licenseUrl` give is unstated. | |
| 585 | imageId is derived from a doenet: source | open: needs a format feature | `a renders field` | `imageId`, the id after `doenet:` in a source, matched without case, and none for an empty or legacy form. The schema doesn't list it, but the core sends it to the renderer (`forRenderer`), which builds the image's address from it, so it is what a reader gets; `renders` doesn't compare it yet. | internal |
