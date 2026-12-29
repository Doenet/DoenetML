# `<page>`

What a `<page>` does: it marks the content of one printed page. On screen it is a block around its
children. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`page.transparent`, and under it the cases that check it, run on the JavaScript core and the cells
core.

A `<page>` is no page of a `<paginator>`, whose pages are its children ([paginator.md](paginator.md)).

## On screen

### page.transparent: on screen, what a page holds is as it would be without the page

**Statement.** A page shows its children where it is written, and has no heading, number or score of
its own. The sections and problems in it are numbered, and headed, with those beside the page
(PROPERTIES-2.2), and its answers count in the score around it as if they were written there
(ANSWERS-1.5). In a `<problems>`, the problems on a page are items of the list (section.as-list), also when the page is in a
`<cascade>`, and what such a list doesn't show, a paragraph or other content beside its problems, isn't shown on a
page in it either, with a warning at it (DIAGNOSTICS-2.1). `$p.asList` is whether its parent lays its sections out as a list.

```yaml case
name: a page shows its children, text included
doenetML: <page>text <p>a</p></page><page><p>b</p></page>
expect: { shows: text a b }
```

```yaml case
name: sections on pages are numbered and headed with those beside the pages
principle: PROPERTIES-2.2
doenetML: |
    <page><section name="a"><p>a</p></section></page><page><section name="b"><p>b</p></section></page><section name="c"><p>c</p></section>
    <section><page name="pg"><problem name="d"><p>d</p></problem></page></section>
    <p name="n">$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber $pg.asList</p>
expect:
    showsOf: [{ name: n, shows: 1 2 3 1 false }]
    renders:
        a: { heading: Section 1, depth: 1 }
        b: { heading: Section 2, depth: 1 }
        d: { heading: Problem 1, depth: 2 }
```

```yaml case
name: in a problems, the problems on pages are items of its list, numbered with those beside the pages, in a cascade too
principle: [PROPERTIES-2.2, section.as-list]
doenetML: |
    <problems><problem name="a"><p>a</p></problem><page name="pg"><problem name="b"><p>b</p></problem><problem name="c"><p>c</p></problem></page><problem name="d"><p>d</p></problem></problems>
    <problems><cascade><page><problem name="e"><p>e</p></problem></page><page><problem name="f"><p>f</p></problem></page></cascade></problems>
    <p name="n">$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber|$e.sectionNumber $f.sectionNumber|$pg.asList</p>
expect: { shows: a b c d e f 1 2 3 4|1 2|true }
```

```yaml case
name: in a problems, the problems on pages, in a cascade too, are drawn as numbered items
principle: section.as-list
doenetML: |
    <problems><problem name="a"><p>a</p></problem><page><problem name="b"><p>b</p></problem><problem name="c"><p>c</p></problem></page><problem name="d"><p>d</p></problem></problems>
    <problems><cascade><page><problem name="e"><p>e</p></problem></page><page><problem name="f"><p>f</p></problem></page></cascade></problems>
expect:
    renders:
        a: { heading: "1." }
        b: { heading: "2." }
        c: { heading: "3." }
        d: { heading: "4." }
        e: { heading: "1." }
        f: { heading: "2." }
expectedFailures:
    cells:
        ref: "#4091"
        reason: "an item of the list has no number drawn"
        fails:
            - 'after the load: renders a: heading'
            - 'after the load: renders b: heading'
            - 'after the load: renders c: heading'
            - 'after the load: renders d: heading'
            - 'after the load: renders e: heading'
            - 'after the load: renders f: heading'
```

```yaml case
name: a paragraph or a math beside the problems of a list isn't shown, on a page in the list too, and one on a page elsewhere is
principle: section.as-list
doenetML: |
    <problems><p>stray</p><introduction>I</introduction><problem><p>a</p></problem></problems>
    <problems><page><p>loose</p><math>x</math><introduction>J</introduction><problem><p>b</p></problem></page></problems>
    <page><p>c</p><problem><p>d</p></problem></page>
expect: { shows: I a J b c d, diagnostics: [{ level: warning, marks: <p>stray</p> }, { level: warning, marks: <p>loose</p> }, { level: warning, marks: <math>x</math> }] }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<p>stray</p>"'
            - 'no warning at "<p>loose</p>"'
            - 'no warning at "<math>x</math>"'
    cells:
        ref: "#5503, #5558"
        reason: "the paragraph and the math on the page are shown, and there is no warning at what is left out"
        fails:
            - 'after the load: shows'
            - 'no warning at "<p>stray</p>"'
            - 'no warning at "<p>loose</p>"'
            - 'no warning at "<math>x</math>"'
```

```yaml case
name: an answer on a page counts in the score of what holds the page
principle: ANSWERS-1.5
doenetML: |
    <problems name="ps" aggregateScores><page><problem><p><answer name="a1">1</answer></p></problem></page><page><problem><p><answer name="a2">2</answer></p></problem></page></problems>
    <p name="c">$ps.creditAchieved</p>
expect: { showsOf: [{ name: c, shows: "0" }] }
steps:
    - { do: typeMath, name: a1, value: "1", expect: { showsOf: [{ name: c, shows: "0" }] } }
    - { do: submit, name: a1, expect: { showsOf: [{ name: c, shows: "0.5" }] } }
```

## Open items

- **What a page is in a PreTeXt export**: the case format has no step that exports a document.
