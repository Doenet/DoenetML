# `<objectives>`

What an `<objectives>` does: it draws a list of learning objectives, under a heading with its title. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `objectives.depth`, and under it the cases that check it, run on the JavaScript core and the
cells core.

A result reads as the principle cases do. How deep its heading is, is read with `renders`' `depth`
(`docs/tags/README.md`), as a section's is.

## Heading

### objectives.depth: its heading is one level below the division it is in, unless `level` says otherwise

**Statement.** An `<objectives>` has a heading one level below the division it is in, as a `<section>`
does (`section.depth`): depth 1 at the top of the document, 2 in a section, 3 in a subsection. A
written `level` sets the depth instead.

```yaml case
name: its heading is one level below the division it is in
doenetML: <objectives name="a"><title>A</title><p>x</p></objectives><section><objectives name="b"><title>B</title><p>y</p></objectives><subsection><objectives name="c"><title>C</title><p>z</p></objectives></subsection></section>
expect:
    renders:
        a: { depth: 1 }
        b: { depth: 2 }
        c: { depth: 3 }
expectedFailures:
    js:
        ref: "#4152"
        reason: "the heading is always at depth 3"
        fails:
            - "after the load: renders a: depth"
            - "after the load: renders b: depth"
```

```yaml case
name: level sets the depth
doenetML: <section><objectives name="a" level="5"><title>A</title><p>x</p></objectives></section>
expect:
    renders:
        a: { depth: 5 }
expectedFailures:
    js:
        ref: "#4152"
        reason: "level is ignored: the heading is at depth 3"
        fails:
            - "after the load: renders a: depth"
    cells:
        ref: "#2994"
        reason: "level is refused: an error, and the heading goes by nesting, depth 2"
        fails:
            - "after the load: renders a: depth"
            - 'after the load: unexpected error cells-unsupported-attribute at "<objectives name=\"a\" level=\"5\"><title>A</title><p>x</p></objectives>"'
```
