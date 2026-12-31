# `<paragraphs>`

What a `<paragraphs>` does: it draws a run of paragraphs under a heading with its title. This is a
tag spec ([README](README.md)): each statement has an id from what it says, `paragraphs.depth`, and
under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do. How deep its heading is, is read with `renders`' `depth`
(`docs/tags/README.md`), as a section's is.

## Heading

### paragraphs.depth: its heading is one level below the division it is in, unless `level` says otherwise

**Statement.** A `<paragraphs>` has a heading one level below the division it is in, as a
`<section>` does (`section.depth`): depth 1 at the top of the document, 2 in a section, 3 in a
subsection. A written `level` sets the depth instead.

```yaml case
name: its heading is one level below the division it is in
doenetML: <paragraphs name="a"><title>A</title><p>x</p></paragraphs><section><paragraphs name="b"><title>B</title><p>y</p></paragraphs><subsection><paragraphs name="c"><title>C</title><p>z</p></paragraphs></subsection></section>
expect:
    renders:
        a: { depth: 1 }
        b: { depth: 2 }
        c: { depth: 3 }
expectedFailures:
    js:
        ref: "#4152"
        reason: "the heading is always at depth 4"
        fails:
            - "after the load: renders a: depth"
            - "after the load: renders b: depth"
            - "after the load: renders c: depth"
```

```yaml case
name: level sets the depth
doenetML: <section><paragraphs name="a" level="5"><title>A</title><p>x</p></paragraphs></section>
expect:
    renders:
        a: { depth: 5 }
expectedFailures:
    js:
        ref: "#4152"
        reason: "level is ignored: the heading is at depth 4"
        fails:
            - "after the load: renders a: depth"
```

### paragraphs.title: it is headed as a section is, by its `<title>` or its name and number, over what it holds

**Statement.** A `<paragraphs>` is headed as a `<section>` is (`section.heading`): by its `<title>` alone, with
its number and its name only where `includeAutoNumber` and `includeAutoName` ask for them, or, with no
`<title>`, by "Paragraphs" and its number, which counts the sections beside it (PROPERTIES-2.2). Its
paragraphs follow. `$ps.title` is its title.

```yaml case
name: its heading is its title, its paragraphs follow, and title reads it
doenetML: |
    <section/><paragraphs name="ps"><title>Some paragraphs</title><p>Paragraph 1</p><p>Paragraph 2</p></paragraphs><p>$ps.title</p>
expect:
    shows: "Some paragraphs Paragraph 1 Paragraph 2 Some paragraphs"
    renders: { ps: { heading: Some paragraphs } }
```

```yaml case
name: an untitled one is headed by its name and number, and a titled one has them only where asked
doenetML: |
    <section/><paragraphs name="a"><title>A</title></paragraphs><paragraphs name="b"><p>x</p></paragraphs><paragraphs name="c" includeAutoNumber><title>C</title></paragraphs><paragraphs name="d" includeAutoName includeAutoNumber><title>D</title></paragraphs><p name="p">$a.title, $b.title</p>
expect:
    showsOf: [{ name: p, shows: "A, Paragraphs 3" }]
    renders: { a: { heading: A }, b: { heading: Paragraphs 3 }, c: { heading: 4. C }, d: { heading: "Paragraphs 5: D" } }
```
