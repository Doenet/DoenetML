# `<description>`

What a `<description>` written where nothing takes it does: it isn't drawn, and it is a warning. A
description inside an input, a graph, a figure or an image describes it, and is that tag's
statement. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`description.stray`, and under it the cases that check it, run on the JavaScript core and the cells
core.

## Placement

### description.stray: a description written where nothing takes it isn't drawn, with a warning

**Statement.** A `<description>` written directly in a `<p>`, a `<div>` or the document, where
nothing takes it, is a child that isn't taken: it isn't drawn, with a warning at the tag it is in
(DIAGNOSTICS-2.1).

```yaml case
name: a description in a paragraph isn't drawn, with a warning at the paragraph
doenetML: <p>And <description>A desc</description> here.</p>
expect:
    shows: And here.
    diagnostics:
        - { level: warning, marks: "<p>And <description>A desc</description> here.</p>", code: doenet-w0107 }
expectedFailures:
    js:
        ref: "#4127"
        reason: "the description is drawn"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4128"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<p>And <description>A desc</description> here.</p>"'
```
