# `<section>`

What a `<section>` does, with its `<subsection>` and `<subsubsection>`: how deep each is, its
number, its title and the property that reads it, a box around it, opening and closing a
collapsible one, an `<introduction>` and a `<conclusion>`, and where a section may be written. This
is a tag spec ([README](README.md)): each statement has an id from what it says, `section.title`,
and under it the cases that check it, run on the JavaScript core and the cells core. A
`<subsection>` and a `<subsubsection>` are sections one and two levels down, so their statements
are here.

What sections share with other tags is stated by the principles, and checked there; a statement
here names the principle:

- sections are numbered among themselves, and titled blocks on a counter of their own
  (PROPERTIES-2.2); `sectionNumber` is the number shown, a text, and `ownNumber` a section's own
  place, a number (PROPERTIES-1.4);
- a hidden section keeps its number (INHERITANCE-1.12);
- the last of several `<title>`s is the title (REFERENCES-1.7);
- a section's credit, and its check work, are the `<answer>` spec's and ANSWERS-1.5's;
- a reload restores what the reader opened (SAVING-2.1).

A result reads as the principle cases do: `shows` is what the document shows, a section's title
first, then its content. What a section draws around its content is read with `renders`
(`docs/tags/README.md`, "Checks of one component"): its kind (`division`), how deep its heading is
(`depth`), whether it is `boxed`, `collapsible` and `open`. A step `open` or `close` is a reader's
click on the heading of a collapsible section.

## Depth

### section.depth: a section's heading is one level down for each section it is in

**Statement.** A `<section>` at the top of the document has a heading of depth 1, a `<subsection>`
in it depth 2, and a `<subsubsection>` in that depth 3; a `<section>` written inside a section is
one level down too. `level` sets the depth instead.

```yaml case
name: a section, a subsection in it and a subsubsection in that are depths 1, 2 and 3
doenetML: <section name="s"><subsection name="t"><subsubsection name="u"><p>x</p></subsubsection></subsection></section>
expect:
    shows: x
    renders:
        s: { division: section, depth: 1 }
        t: { division: subsection, depth: 2 }
        u: { division: subsubsection, depth: 3 }
```

```yaml case
name: a section inside a section is one level down
doenetML: <section name="s"><section name="t"><p>x</p></section></section>
expect:
    shows: x
    renders:
        s: { depth: 1 }
        t: { depth: 2 }
```

```yaml case
name: level sets the depth
doenetML: <section name="s" level="3"><p>x</p></section>
expect:
    shows: x
    renders:
        s: { depth: 3 }
expectedFailures:
    cells:
        ref: "#2994"
        reason: "level is refused: an error, and the heading is depth 1"
        fails:
            - "after the load: shows"
            - "after the load: renders s: depth"
            - 'after the load: unexpected error cells-unsupported-attribute at "<section name=\"s\" level=\"3\"><p>x</p></section>"'
```

## Number

### section.number: a section is numbered among the sections around it, a subsection after its section's number

**Statement.** The sections of the document are numbered 1, 2, 3, … in the order shown; the
subsections of a section are numbered after its number, `1.1`, `1.2`, and their subsubsections
`1.1.1`; `$s.sectionNumber` is that number (PROPERTIES-1.4). A hidden section keeps its place
(INHERITANCE-1.12). A section a `<conditionalContent>` shows takes its place while it is shown, and
the sections after it are numbered after it.

```yaml case
name: sections, subsections and subsubsections are numbered within their section
doenetML: |
    <section name="a"><subsection name="b"><p>x</p></subsection><subsection name="c"><subsubsection name="d"><p>y</p></subsubsection></subsection></section>
    <section name="e"><p>z</p></section>
    <p>$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber $e.sectionNumber</p>
expect: { shows: x y z 1 1.1 1.2 1.2.1 2 }
```

```yaml case
name: a hidden section keeps its number
doenetML: <section hide><p>a</p></section><section name="s2"><p>b</p></section><p>$s2.sectionNumber</p>
expect: { shows: b 2 }
```

```yaml case
name: a section a conditional content shows renumbers the sections after it
doenetML: |
    <booleanInput name="bi"/>
    <conditionalContent condition="$bi"><section><p>c</p></section></conditionalContent>
    <section name="s"><p>d</p></section>
    <p>$s.sectionNumber</p>
expect: { shows: "[false] d 1" }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { shows: "[true] c d 2" } }
    - { do: reload, expect: { shows: "[true] c d 2" } }
```

## Title

### section.title: a section's title is its `<title>`, else "Section" and its number

**Statement.** A section's title is the text of its `<title>` child, wherever among its children
it is written, the last if there are several (REFERENCES-1.7); a title may hold references and
math, read as text. A section with no `<title>` has an automatic title, the word for its kind and
its number: "Section 2", "Section 1.1" for a subsection. `$s.title` is the title. Of the
attributes that change the automatic title, `noAutoTitle` leaves an untitled section with none,
`includeAutoNumberIfNoTitle="false"` leaves out its number ("Section"), and
`includeAutoNameIfNoTitle="false"` its word ("5"); `includeAutoName` and `includeAutoNumber`
don't change the title of a section with a `<title>`.

```yaml case
name: the title is the title child, and an untitled section is titled by its kind and number
doenetML: |
    <section name="a"><title>Intro</title><p>x</p></section>
    <section name="b"><subsection name="c"><p>y</p></subsection></section>
    <p>[$a.title] [$b.title] [$c.title]</p>
expect: { shows: "Intro x y [Intro] [Section 2] [Section 2.1]" }
```

```yaml case
name: a title written after the content is still the title
doenetML: <section name="s"><p>x</p><title>Late</title></section><p>[$s.title]</p>
expect: { shows: "Late x [Late]" }
```

```yaml case
name: a title holding a reference
doenetML: <repeatForSequence length="2" valueName="v"><section><title>S$v</title><p>x</p></section></repeatForSequence>
expect: { shows: S1 x S2 x }
```

```yaml case
name: a title holding math is read as text
doenetML: <section name="s"><title>The <m>x^2</m> title</title><p>a</p></section><p>[$s.title]</p>
expect: { shows: "The x^2 title a [The x² title]" }
expectedFailures:
    cells:
        ref: "#4086"
        reason: "the title property is empty: []"
        fails:
            - "after the load: shows"
```

```yaml case
name: the attributes that change the automatic title
doenetML: |
    <section name="s1" includeAutoNumber><title>T</title><p>a</p></section>
    <section name="s2" includeAutoName includeAutoNumber><title>U</title><p>b</p></section>
    <section name="s3" noAutoTitle><p>c</p></section>
    <section name="s4" includeAutoNumberIfNoTitle="false"><p>d</p></section>
    <section name="s5" includeAutoNameIfNoTitle="false"><p>e</p></section>
    <p>[$s1.title][$s2.title][$s3.title][$s4.title][$s5.title]</p>
expect: { shows: "T a U b c d e [T][U][][Section][5]" }
```

## Box and collapsing

### section.boxed: `boxed` draws a section in a box

**Statement.** A section with `boxed` is drawn in a box, its title in the box's bar; one without is
not.

```yaml case
name: boxed draws the section in a box
doenetML: <section name="s" boxed><title>Box</title><p>a</p></section><section name="t"><p>b</p></section>
expect:
    shows: Box a b
    renders:
        s: { boxed: true }
        t: { boxed: false }
```

### section.collapsible: a collapsible section opens and closes when its heading is clicked

**Statement.** A section with `collapsible` is drawn with a heading the reader clicks to close it
and to open it again; it starts open, or closed with `startOpen="false"`. `startOpen` changes only a
collapsible section: one that isn't collapsible is always open. A reload keeps what the reader
opened or closed (SAVING-2.1). `$s.open` is whether it is open.

```yaml case
name: a collapsible section starts open, or closed with startOpen false
doenetML: |
    <section name="c" collapsible><title>C</title><p>a</p></section>
    <section name="d" collapsible startOpen="false"><p>b</p></section>
    <section name="e" startOpen="false"><p>e</p></section>
expect:
    shows: C a b e
    renders:
        c: { collapsible: true, open: true }
        d: { collapsible: true, open: false }
        e: { collapsible: false, open: true }
```

```yaml case
name: a reader opens and closes a collapsible section, and a reload keeps it
doenetML: <section name="s" collapsible startOpen="false"><title>C</title><p>a</p></section>
expect:
    shows: C a
    renders:
        s: { open: false }
steps:
    - { do: open, name: s, expect: { renders: { s: { open: true } } } }
    - { do: reload, expect: { renders: { s: { open: true } } } }
    - { do: close, name: s, expect: { renders: { s: { open: false } } } }
expectedFailures:
    cells:
        ref: "#4084"
        reason: "a collapsible section can't be opened: the core API has no request for it"
        fails:
            - "after step 1 (open): Error: the cells bridge has no renderer action"
```

```yaml case
name: the open property says whether it is open
doenetML: <section name="s" collapsible startOpen="false"><p>a</p></section><p>[$s.open]</p>
expect: { shows: "a [false]" }
expectedFailures:
    cells:
        ref: "#4085"
        reason: "the open property shows as 0"
        fails:
            - "after the load: shows"
```

## Content

### section.introduction: an `<introduction>` and a `<conclusion>` show where they are written

**Statement.** A section's `<introduction>` and `<conclusion>` show their content where they are
written, like a `<div>`: the introduction before the section's other content, the conclusion
after it, when written there.

```yaml case
name: an introduction and a conclusion show in their place
doenetML: <section><introduction><p>i</p></introduction><p>b</p><conclusion><p>c</p></conclusion></section>
expect: { shows: i b c }
```

### section.placement: a section belongs in the document or a division, not in a paragraph

**Statement.** A section is written in the document, or in another section or division. A section
written inside a `<p>` is a misplaced child: its content still shows, with a warning at the `<p>`
(DIAGNOSTICS-2.1).

```yaml case
name: a section in a paragraph is a warning at the paragraph
doenetML: <p><section><p>x</p></section></p>
expect:
    shows: x
    diagnostics:
        - { level: warning, marks: "<p><section><p>x</p></section></p>", code: doenet-w0107 }
expectedFailures:
    cells:
        ref: "#4087"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<p><section><p>x</p></section></p>"'
```
