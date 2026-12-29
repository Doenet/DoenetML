# `<aside>`

What an `<aside>` does: it draws supplementary content in a collapsible box, closed until the reader
opens it, under a heading with its title. This is a tag spec ([README](README.md)): each statement
has an id from what it says, `aside.depth`, and under it the cases that check it, run on the
JavaScript core and the cells core.

A result reads as the principle cases do. How deep its heading is, is read with `renders`' `depth`
(`docs/tags/README.md`), as a section's is.

## Heading

### aside.depth: its heading is one level below the division it is in, unless `level` says otherwise

**Statement.** An `<aside>` has a heading one level below the division it is in, as a `<section>`
does (`section.depth`): depth 1 at the top of the document, 2 in a section, 3 in a subsection. A
written `level` sets the depth instead.

```yaml case
name: its heading is one level below the division it is in
doenetML: <aside name="a"><title>A</title><p>x</p></aside><section><aside name="b"><title>B</title><p>y</p></aside><subsection><aside name="c"><title>C</title><p>z</p></aside></subsection></section>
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
doenetML: <section><aside name="a" level="5"><title>A</title><p>x</p></aside></section>
expect:
    renders:
        a: { depth: 5 }
expectedFailures:
    js:
        ref: "#4152"
        reason: "level is ignored: the heading is at depth 3"
        fails:
            - "after the load: renders a: depth"
```

## Opening

### aside.open: an `<aside>` starts closed, and opens and closes when its heading is clicked

**Statement.** An `<aside>` is collapsible, as a section with `collapsible` is (`section.collapsible`), but
starts closed. `$a.open` is whether it is open.

```yaml case
name: an aside starts closed, and opens and closes
doenetML: <aside name="a"><title>T</title><p>hi</p></aside><p name="p">$a.open</p>
expect: { showsOf: [{ name: a, shows: T }, { name: p, shows: "false" }] }
steps:
    - { do: open, name: a, expect: { showsOf: [{ name: a, shows: T hi }, { name: p, shows: "true" }] } }
    - { do: close, name: a, expect: { showsOf: [{ name: a, shows: T }, { name: p, shows: "false" }] } }
```

### aside.postpone: `postponeRendering` is deprecated, and changes no value

**Statement.** `postponeRendering` written on an `<aside>` or a `<proof>` is a warning at the
attribute that it is deprecated, as decided on #3250. It let a core wait until the aside is first
opened to make its content or send it to the page. It was for speed, and changes nothing a reader
can tell: a value inside, read elsewhere, is the same before and after. A core that is fast without
it need do nothing for it. It isn't what keeps a solution's
content out of the page: a `<solution>` takes no such attribute, and never sends its content before
it is opened (PLACEMENT-1.5).

The JavaScript core differs, and won't be changed (as decided on #3250): what is inside has no value
elsewhere until the aside is first opened.

```yaml case
name: postponeRendering changes no value read elsewhere
doenetML: <aside name="s" postponeRendering><title>T</title><number name="n">3</number><p name="p">hi</p></aside><proof postponeRendering><math name="m">x</math></proof><p name="q">$n|$n.value|$p|$m</p>
expect: { showsOf: [{ name: s, shows: T }, { name: q, shows: 3|3|hi|x }], diagnostics: [{ level: warning, marks: postponeRendering }, { level: warning, marks: postponeRendering }] }
expectedFailures:
    js:
        ref: "#3250 (decision of 2026-12-22), #5191"
        reason: "the content isn't made until the aside is first opened, which won't change, and there is no deprecation warning"
        fails:
            - 'after the load: q shows'
            - 'after the load: no warning at "postponeRendering"'
    cells:
        ref: "#5191"
        reason: "no deprecation warning"
        fails:
            - 'after the load: no warning at "postponeRendering"'
```

```yaml case
name: an aside and a proof with postponeRendering show their content once opened
doenetML: <aside name="s" postponeRendering><title>T</title><p>hi</p></aside><proof name="t" postponeRendering><title>U</title><p>ho</p></proof>
expect: { showsOf: [{ name: s, shows: T }, { name: t, shows: U }], diagnostics: [{ level: warning, marks: postponeRendering }, { level: warning, marks: postponeRendering }] }
steps:
    - { do: open, name: s, expect: { showsOf: [{ name: s, shows: T hi }] } }
    - { do: open, name: t, expect: { showsOf: [{ name: t, shows: U ho }] } }
expectedFailures:
    js:
        ref: "#5191"
        reason: "no deprecation warning"
        fails:
            - 'no warning at "postponeRendering"'
    cells:
        ref: "#5191"
        reason: "no deprecation warning"
        fails:
            - 'no warning at "postponeRendering"'
```

```yaml case
name: postponeRendering is a deprecation warning
principle: DIAGNOSTICS-2.1
doenetML: <aside name="s" postponeRendering><title>T</title><p>hi</p></aside><proof postponeRendering="false"><p>x</p></proof>
expect:
    showsOf: [{ name: s, shows: T }]
    diagnostics: [{ level: warning, marks: postponeRendering }, { level: warning, marks: postponeRendering="false" }]
expectedFailures:
    js:
        ref: "#5191"
        reason: "no deprecation warning"
        fails:
            - 'after the load: no warning at "postponeRendering"'
            - 'after the load: no warning at "postponeRendering=\"false\""'
    cells:
        ref: "#5191"
        reason: "no deprecation warning"
        fails:
            - 'after the load: no warning at "postponeRendering"'
            - 'after the load: no warning at "postponeRendering=\"false\""'
```
