# `<proof>`

What a `<proof>` does: it draws a proof in a collapsible box, closed until the reader opens it,
unnumbered, under a heading with its title. This is a tag spec ([README](README.md)): each statement
has an id from what it says, `proof.depth`, and under it the cases that check it, run on the
JavaScript core and the cells core.

A result reads as the principle cases do. How deep its heading is, is read with `renders`' `depth`
(`docs/tags/README.md`), as a section's is.

## Heading

### proof.depth: its heading is one level below the division it is in, unless `level` says otherwise

**Statement.** A `<proof>` has a heading one level below the division it is in, as a `<section>`
does (`section.depth`): depth 1 at the top of the document, 2 in a section, 3 in a subsection. A
written `level` sets the depth instead.

```yaml case
name: its heading is one level below the division it is in
doenetML: <proof name="a"><title>A</title><p>x</p></proof><section><proof name="b"><title>B</title><p>y</p></proof><subsection><proof name="c"><title>C</title><p>z</p></proof></subsection></section>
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
doenetML: <section><proof name="a" level="5"><title>A</title><p>x</p></proof></section>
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
            - 'after the load: unexpected error cells-unsupported-attribute at "<proof name=\"a\" level=\"5\"><title>A</title><p>x</p></proof>"'
```

## Opening

### proof.open: a `<proof>` starts closed, and opens and closes when its heading is clicked

**Statement.** A `<proof>` is collapsible, as a section with `collapsible` is (`section.collapsible`), but
starts closed. `$p.open` is whether it is open.

```yaml case
name: a proof starts closed, and opens and closes
doenetML: <proof name="a"><title>T</title><p>hi</p></proof><p name="p">$a.open</p>
expect: { showsOf: [{ name: a, shows: T }, { name: p, shows: "false" }] }
steps:
    - { do: open, name: a, expect: { showsOf: [{ name: a, shows: T hi }, { name: p, shows: "true" }] } }
    - { do: close, name: a, expect: { showsOf: [{ name: a, shows: T }, { name: p, shows: "false" }] } }
expectedFailures:
    cells:
        ref: "#4085, #4084"
        reason: "open is 0 or 1, and no step opens it"
        fails:
            - "after the load: p shows"
            - "after step 1 (open): Error"
```
