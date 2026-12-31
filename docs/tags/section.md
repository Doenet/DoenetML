# `<section>`

What a `<section>` does, with its `<subsection>` and `<subsubsection>`: how deep each is, its
number, its title and the property that reads it, its heading, `asList`, a box around it, opening and closing a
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
- a hidden section keeps its number (INHERITANCE-1.12), and one in a `<setup>` takes none (PROPERTIES-2.4);
- the last of several `<title>`s is the title (REFERENCES-1.7);
- a section's credit, and its check work, are the `<answer>` spec's and ANSWERS-1.5's;
- a reload restores what the reader opened (SAVING-2.1).

A result reads as the principle cases do: `shows` is what the document shows, a section's title
first, then its content. What a section draws around its content is read with `renders`
(`docs/tags/README.md`, "Checks of one component"): its kind (`division`), the words of its
heading (`heading`), how deep its heading is (`depth`), whether it is `boxed`, `collapsible` and
`open`. A step `open` or `close` is a reader's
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
```

```yaml case
name: a cascade adds no depth to the sections in it, nor one nested in it
doenetML: |
    <section><subsection name="a"/><cascade><subsection name="b"/><cascade><subsection name="c"/></cascade></cascade></section><cascade><section name="d"/></cascade>
expect: { renders: { a: { depth: 2 }, b: { depth: 2 }, c: { depth: 2 }, d: { depth: 1 } } }
```

## Number

### section.number: a section is numbered among the sections around it, a subsection after its section's number

**Statement.** The sections of the document are numbered 1, 2, 3, … in the order shown; the
subsections of a section are numbered after its number, `1.1`, `1.2`, and their subsubsections
`1.1.1`; `$s.sectionNumber` is that number (PROPERTIES-1.4). A hidden section keeps its place
(INHERITANCE-1.12). A section a `<conditionalContent>` shows takes its place while it is shown, and
the sections after it are numbered after it. A section made from another, by an extend, a copy or a
`<collect>` that gathers it, is a section where it is made: it has the number of its own place, not
its source's, and the sections after it count it. A subsection with `includeParentNumber="false"` is
numbered without its section's number: `1`, not `2.1`. A `<problems>` and an `<exercises>` are numbered among the
sections, and with `includeParentNumber` take their section's number too.

```yaml case
name: sections, subsections and subsubsections are numbered within their section
doenetML: |
    <section name="a"><subsection name="b"><p>x</p></subsection><subsection name="c"><subsubsection name="d"><p>y</p></subsubsection></subsection></section>
    <section name="e"><p>z</p></section>
    <p>$a.sectionNumber $b.sectionNumber $c.sectionNumber $d.sectionNumber $e.sectionNumber</p>
expect: { shows: x y z 1 1.1 1.2 1.2.1 2 }
```

```yaml case
name: a problems and an exercises with includeParentNumber take their section's number
doenetML: |
    <section><title>First</title></section><section><title>Second</title><problems name="a" includeParentNumber renameTo="Drill"><problem><p>a</p></problem></problems><exercises name="b" includeParentNumber><exercise><p>b</p></exercise></exercises><subsection name="c"/></section>
    <p name="p">$a.title, $b.title, $c.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "Drill 2.1, Exercises 2.2, 2.3" }] }
```

```yaml case
name: a subsection with includeParentNumber false is numbered without its section's number
doenetML: <section><p>a</p></section><section><subsection name="b" includeParentNumber="false"><p>b</p></subsection></section><p>$b.sectionNumber</p>
expect: { shows: a b 1 }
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

```yaml case
name: a section inside one with includeParentNumber off takes its shortened number, and ownNumber is the place among all the sections beside it
principle: [PROPERTIES-1.4, PROPERTIES-2.2]
doenetML: |
    <section/><section><subsection/><subsection name="b" includeParentNumber="false" includeAutoName includeAutoNumber><title>B</title><subsubsection name="c" includeAutoName includeAutoNumber><title>C</title></subsubsection></subsection></section><example name="e"/>
    <p name="p">$b.sectionNumber $b.ownNumber $c.sectionNumber $e.ownNumber</p>
expect:
    showsOf: [{ name: p, shows: "2 2 2.1 1" }]
    renders: { b: { heading: "Section 2: B" }, c: { heading: "Section 2.1: C" } }
```

```yaml case
name: sections a select picks or a shuffle orders are numbered in the order shown, and the sections after them go on
doenetML: |
    <section/><div name="d"><shuffle><section name="x"><title>X</title><p>$x.sectionNumber</p></section><section name="y"><title>X</title><p>$y.sectionNumber</p></section><section name="z"><title>X</title><p>$z.sectionNumber</p></section></shuffle></div>
    <div name="e"><select numToSelect="2"><option><section name="u"><title>X</title><p>$u.sectionNumber</p></section></option><option><section name="v"><title>X</title><p>$v.sectionNumber</p></section></option></select></div>
    <section name="s"/><p name="p">$s.sectionNumber</p>
expect: { showsOf: [{ name: d, shows: X 2 X 3 X 4 }, { name: e, shows: X 5 X 6 }, { name: p, shows: "7" }] }
expectedFailures:
    js:
        ref: "#5786"
        reason: "a section in a shuffle, read by its name, has its place in the order written, from 1"
        fails:
            - "after the load: d shows"
    cells:
        ref: "#5786, #5787"
        reason: "a section in a shuffle, read by its name, has its place in the order written, from 1, and the sections after the shuffle don't count those in it"
        fails:
            - "after the load: d shows"
            - "after the load: e shows"
            - "after the load: p shows"
```

```yaml case
name: sections a repeat makes in a cascade, a div and a nested cascade renumber the ones after them as the count and a condition change
principle: PROPERTIES-2.2
doenetML: |
    <mathInput name="n" prefill="2"/><booleanInput name="b"/>
    <section name="a"/><cascade><section name="c"/><repeatForSequence name="r" length="$n"><section name="x"/></repeatForSequence><cascade><section name="e"/></cascade></cascade>
    <div><repeatForSequence length="$n"><section/></repeatForSequence><conditionalContent condition="$b"><section name="k"/></conditionalContent></div><section name="f"/>
    <p name="p">$a.sectionNumber $c.sectionNumber $e.sectionNumber $f.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1 2 5 8" }], diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "1 2 7 12" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1 2 7 13" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "1 2 4 7" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: sections a collect gathers are numbered by their own place, and the sections after the collect count them
principle: PROPERTIES-2.2
doenetML: |
    <section name="a"/><section name="b"/><div name="g"><section includeAutoName includeAutoNumber><title>R</title></section><section includeAutoName includeAutoNumber><title>T</title></section></div>
    <div name="d"><collect from="$g" componentType="section"/></div><section name="z"/>
    <p name="p">$a.sectionNumber $b.sectionNumber $z.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "1 2 7" }, { name: g, shows: "R T" }, { name: d, shows: "R T" }] }
expectedFailures:
    cells:
        ref: "#5890"
        reason: "a collect of sections is refused"
        fails:
            - "after the load: p shows"
            - "after the load: d shows"
            - 'after the load: unexpected error doenet-w0073 at "componentType=\"section\""'
```

```yaml case
name: sections collected before the ones they come from are numbered first
principle: PROPERTIES-2.2
doenetML: |
    <collect from="$r" componentType="section"/>
    <section name="s"/><repeatForSequence name="r" to="2"><section><title>R</title></section></repeatForSequence><section name="z"/>
    <p name="p">$s.sectionNumber $z.sectionNumber</p>
expect: { showsOf: [{ name: p, shows: "3 6" }] }
expectedFailures:
    cells:
        ref: "#5890"
        reason: "a collect of sections is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-w0073 at "componentType=\"section\""'
```

```yaml case
name: a condition that reads a section's number agrees with it as a section is added before it, through a reload
principle: SAVING-2.1
doenetML: |
    <booleanInput name="b"/><conditionalContent condition="$b"><section/></conditionalContent><group><section/><section/></group><section name="s"/>
    <p name="p">$s.sectionNumber<conditionalContent condition="$s.sectionNumber = 3"> three</conditionalContent><conditionalContent><case condition="$s.sectionNumber = 3"> three</case><else> other</else></conditionalContent> <boolean>$s.sectionNumber = 3</boolean></p>
expect: { showsOf: [{ name: p, shows: 3 three three true }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: 4 other false }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: 4 other false }] } }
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
don't change the title of a section with a `<title>`. `renameTo`, which a `<problems>` and an `<exercises>` take, gives the
word of their automatic title: "Drill 2".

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

```yaml case
name: renameTo on a problems or an exercises is the word of its automatic title, and doesn't change a title written
doenetML: |
    <section><title>Intro</title></section><problems name="a" renameTo="Lección"><problem><p>x</p></problem></problems><exercises name="b" renameTo="Drill"><title>T</title><exercise><p>y</p></exercise></exercises>
    <p name="p">$a.title|$b.title</p>
expect:
    showsOf: [{ name: p, shows: Lección 2|T }]
    renders: { a: { heading: Lección 2 }, b: { heading: T } }
```

### section.heading: a section's heading is its title, with its name and number only where asked

**Statement.** A section is drawn with a heading. A section with a `<title>` is headed by its title
alone; `includeAutoNumber` puts its number before the title ("1. Intro"), `includeAutoName` its
name ("Section: Intro"), and the two together both ("Section 2: Intro"). A section with no `<title>` is headed by its automatic
title (`section.title`): "Section 2", with no period; `noAutoTitle` leaves it with no heading,
`includeAutoNumberIfNoTitle="false"` heads it "Section", and `includeAutoNameIfNoTitle="false"` by
its number alone. A subsection is headed the same way ("Section 1.1").

```yaml case
name: a titled section is headed by its title, an untitled one by its name and number
doenetML: |
    <section name="a"><title>Intro</title><p>x</p></section>
    <section name="b"><subsection name="c"><p>y</p></subsection></section>
expect:
    shows: Intro x y
    renders:
        a: { heading: Intro }
        b: { heading: Section 2 }
        c: { heading: Section 2.1 }
```

```yaml case
name: the name in a heading is in the document's language, and a title and a number aren't
principle: document.language
locale: es
doenetML: |
    <section name="a"><p>x</p><subsection name="b"><p>y</p></subsection></section><section name="c"><title>Intro</title><p>x</p></section><section name="d" includeAutoName includeAutoNumber><title>Section</title><p>x</p></section><section name="e" includeAutoNumber><title>T</title><p>x</p></section>
    <p name="p">$a.title|$b.sectionNumber|$c.title</p>
expect:
    showsOf: [{ name: p, shows: Sección 1|1.1|Intro }]
    renders: { a: { heading: Sección 1 }, b: { heading: Sección 1.1 }, c: { heading: Intro }, d: { heading: "Sección 3: Section" }, e: { heading: 4. T } }
```

```yaml case
name: the attributes that ask for the name and number in the heading
doenetML: |
    <section name="s1" includeAutoNumber><title>T</title><p>a</p></section>
    <section name="s2" includeAutoName includeAutoNumber><title>U</title><p>b</p></section>
    <section name="s3" noAutoTitle><p>c</p></section>
    <section name="s4" includeAutoNumberIfNoTitle="false"><p>d</p></section>
    <section name="s5" includeAutoNameIfNoTitle="false"><p>e</p></section>
expect:
    shows: T a U b c d e
    renders:
        s1: { heading: 1. T }
        s2: { heading: "Section 2: U" }
        s3: { heading: "" }
        s4: { heading: Section }
        s5: { heading: "5" }
```

```yaml case
name: includeAutoName alone puts the name before the title
doenetML: <section name="s" includeAutoName><title>T</title><p>a</p></section>
expect:
    shows: T a
    renders:
        s: { heading: "Section: T" }
```

```yaml case
name: an extend of a section with its own title is headed by that title, after its own number
principle: [REFERENCES-1.7, PROPERTIES-2.2]
doenetML: |
    <section name="s" includeAutoName includeAutoNumber><title>A title</title><p>Hello</p></section>
    <section name="t" extend="$s" includeAutoName includeAutoNumber><title>A better title</title><p>Good day!</p></section>
    <p name="p">$s.title, $t.title, $s.sectionNumber, $t.sectionNumber</p>
expect:
    showsOf: [{ name: p, shows: "A title, A better title, 1, 2" }]
    renders: { s: { heading: "Section 1: A title" }, t: { heading: "Section 2: A better title" } }
```

### section.as-list: `asList` lays a section's sections out as a list

**Statement.** A section with `asList`, which a `<problems>` and an `<exercises>` have unless they write `asList="false"`, shows the sections and problems in
it as the items of a list, with its title, its `<introduction>` and its `<conclusion>`. Another
titled block, such as an `<aside>`, a `<definition>` or an `<objectives>`, is an item too, numbered
with the problems (PROPERTIES-2.2), and so is a `<proof>`, which has no number elsewhere
(PROPERTIES-1.4). So is a section or a block that a `<group>`, a `<repeat>`, a `<select>` or a
`<conditionalContent>` puts there, or one in a `<page>` or a `<cascade>` there. Other content in it
isn't drawn, with a warning at it (DIAGNOSTICS-2.1), such as a paragraph, a graph, a list, a math or
a reference to one; for loose text, the warning is at the tag it is in. That holds on a `<page>`
(page.transparent) and in a `<cascade>` there too, and for content that is hidden anyway: the
warning doesn't depend on `hide`. A tag that may stand in any section and never draws there has no
warning: a `<setup>`, a `<styleDefinition>`, a `<variantControl>`, an action that something
triggers. In a `<cascade>` there, content the list doesn't draw, such as a paragraph with an answer,
is no step, and holds nothing back (cascade.steps). A `<cascadeMessage>` in it shows, as in any
cascade (cascadeMessage.next). `asList` is the section's own attribute, not the one
`displayWithCommas` replaced (LISTS-1.1), and gives no warning.

```yaml case
name: a list of problems shows its introduction and its conclusion
doenetML: <problems><introduction><p>i</p></introduction><problem><p>a</p></problem><conclusion><p>c</p></conclusion></problems>
expect: { shows: i a c }
```

```yaml case
name: an exercises is a list too, unless asList is false
doenetML: |
    <exercises name="a"><introduction><p>i</p></introduction><exercise name="x"><p>a</p></exercise><problem name="y"><p>b</p></problem><conclusion><p>c</p></conclusion></exercises>
    <exercises name="b" asList="false"><p>p</p><exercise><p>d</p></exercise></exercises><p name="p">$a.title, $b.title, $a.asList $b.asList</p>
expect:
    showsOf: [{ name: a, shows: i a b c }, { name: b, shows: p d }, { name: p, shows: "Exercises 1, Exercises 2, true false" }]
    renders: { x: { heading: "1." }, y: { heading: "2." } }
expectedFailures:
    cells:
        ref: "#4091, #4092"
        reason: "an item has no number, and asList is a warning"
        fails:
            - 'after the load: renders x: heading is "", expected "1."'
            - 'after the load: renders y: heading is "", expected "2."'
            - 'after the load: unexpected warning doenet-w0108 at "asList=\"false\""'
```

```yaml case
name: a graph, a list, a math, a reference and what a group holds, beside the problems of a list, aren't drawn, with a warning at each
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><p name="q">Q</p></setup>
    <problems name="s"><introduction>I</introduction><graph><point>(1,2)</point></graph><ol><li>o</li></ol><math>x</math><problem><p>a</p></problem>$q<group><p>g</p></group><conclusion>C</conclusion></problems>
expect:
    showsOf: [{ name: s, shows: I a C }]
    diagnostics:
        - { level: warning, marks: '<graph><point>(1,2)</point></graph>' }
        - { level: warning, marks: '<ol><li>o</li></ol>' }
        - { level: warning, marks: '<math>x</math>' }
        - { level: warning, marks: '$q' }
        - { level: warning, marks: '<p>g</p>' }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<graph><point>(1,2)</point></graph>"'
            - 'no warning at "<ol><li>o</li></ol>"'
            - 'no warning at "<math>x</math>"'
            - 'no warning at "$q"'
            - 'no warning at "<p>g</p>"'
    cells:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<graph><point>(1,2)</point></graph>"'
            - 'no warning at "<ol><li>o</li></ol>"'
            - 'no warning at "<math>x</math>"'
            - 'no warning at "$q"'
            - 'no warning at "<p>g</p>"'
```

```yaml case
name: loose text beside the problems of a list isn't drawn, with a warning at the list
principle: DIAGNOSTICS-2.1
doenetML: '<problems name="t">loose<problem><p>a</p></problem></problems>'
expect: { shows: a, diagnostics: [{ level: warning, marks: '<problems name="t">loose<problem><p>a</p></problem></problems>' }] }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<problems name=\"t\">loose<problem><p>a</p></problem></problems>"'
    cells:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<problems name=\"t\">loose<problem><p>a</p></problem></problems>"'
```

```yaml case
name: in a section with asList, a paragraph, a graph and a math beside its sections aren't drawn, with a warning at each
principle: DIAGNOSTICS-2.1
doenetML: <section name="s" asList><p>stray</p><section><p>a</p></section><graph><point>(1,2)</point></graph><math>x</math><section><p>b</p></section></section>
expect:
    showsOf: [{ name: s, shows: a b }]
    diagnostics:
        - { level: warning, marks: '<p>stray</p>' }
        - { level: warning, marks: '<graph><point>(1,2)</point></graph>' }
        - { level: warning, marks: '<math>x</math>' }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<p>stray</p>"'
            - 'no warning at "<graph><point>(1,2)</point></graph>"'
            - 'no warning at "<math>x</math>"'
    cells:
        ref: "#5558, #4092"
        reason: "no warning at what is left out, and a deprecation warning meant for displayWithCommas"
        fails:
            - 'no warning at "<p>stray</p>"'
            - 'no warning at "<graph><point>(1,2)</point></graph>"'
            - 'no warning at "<math>x</math>"'
            - 'unexpected warning doenet-w0108 at "asList"'
```

```yaml case
name: loose text beside the sections of a section with asList isn't drawn, with a warning at the section
principle: DIAGNOSTICS-2.1
doenetML: '<section name="t" asList>loose<section><p>a</p></section></section>'
expect: { showsOf: [{ name: t, shows: a }], diagnostics: [{ level: warning, marks: '<section name="t" asList>loose<section><p>a</p></section></section>' }] }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<section name=\"t\" asList>loose<section><p>a</p></section></section>"'
    cells:
        ref: "#5558, #4092"
        reason: "no warning at what is left out, and a deprecation warning meant for displayWithCommas"
        fails:
            - 'no warning at "<section name=\"t\" asList>loose<section><p>a</p></section></section>"'
            - 'unexpected warning doenet-w0108 at "asList"'
```

```yaml case
name: an aside in a list of problems is a numbered item, which opens
principle: PROPERTIES-2.2
doenetML: <problems name="s"><problem><p>a</p></problem><aside name="w"><title>T</title><p>h</p></aside><problem name="z"><p>b</p></problem></problems>
expect: { showsOf: [{ name: s, shows: a T b }], renders: { w: { heading: "2. T" }, z: { heading: "3." } } }
steps:
    - { do: open, name: w, expect: { showsOf: [{ name: s, shows: a T h b }] } }
expectedFailures:
    cells:
        ref: "#5657, #4091"
        reason: "the aside is not drawn, and an item has no number"
        fails:
            - 's shows'
            - 'renders w'
            - 'renders z: heading'
            - 'step 1'
```

```yaml case
name: a definition, an example, a theorem, a note and an objectives in a list are items, counted with its problems
principle: PROPERTIES-2.2
doenetML: |
    <problems name="s"><definition><p>d</p></definition><example><p>e</p></example><theorem><p>t</p></theorem><note><p>n</p></note><objectives><p>o</p></objectives><problem name="z"><p>a</p></problem></problems>
    <p name="p">$z.sectionNumber</p>
expect: { showsOf: [{ name: s, shows: d e t n o a }, { name: p, shows: "6" }] }
```

```yaml case
name: a proof in a list of problems is a numbered item, which opens
principle: [PROPERTIES-1.4, PROPERTIES-2.2]
doenetML: |
    <problems name="s"><problem><p>a</p></problem><proof name="w"><title>T</title><p>h</p></proof><problem name="z"><p>b</p></problem></problems>
    <p name="p">$w.sectionNumber $w.ownNumber $z.sectionNumber</p>
expect: { showsOf: [{ name: s, shows: a T b }, { name: p, shows: 2 2 3 }], renders: { w: { heading: "2. T" }, z: { heading: "3." } } }
steps:
    - { do: open, name: w, expect: { showsOf: [{ name: s, shows: a T h b }] } }
expectedFailures:
    js:
        ref: "#5683"
        reason: "the proof has no number"
        fails:
            - 'p shows'
            - 'renders w: heading'
    cells:
        ref: "#5683, #4091"
        reason: "the proof is not drawn, and an item has no number"
        fails:
            - 's shows'
            - 'p shows'
            - 'renders w'
            - 'renders z: heading'
            - 'step 1'
```

```yaml case
name: what isn't drawn in a cascade in a list is no step, and holds nothing back
principle: [DIAGNOSTICS-2.1, cascade.steps]
doenetML: |
    <problems name="s"><cascade><p><answer>1</answer></p><problem><title>S</title><p>a</p></problem></cascade></problems>
    <problems name="t"><cascade><problem><p>c</p><answer name="q"><mathInput name="mi"/><award>x</award></answer></problem><p><answer>2</answer></p><problem><title>T</title><p>b</p></problem></cascade></problems>
expect:
    showsOf: [{ name: s, shows: S a }, { name: t, shows: "c [answer] T" }]
    diagnostics:
        - { level: warning, marks: '<p><answer>1</answer></p>' }
        - { level: warning, marks: '<p><answer>2</answer></p>' }
steps:
    - { do: typeMath, name: mi, value: x, expect: { showsOf: [{ name: t, shows: "c [answer] T" }] } }
    - { do: submit, name: q, expect: { showsOf: [{ name: t, shows: "c [answer] T b" }] } }
expectedFailures:
    js:
        ref: "#5681, #5558"
        reason: "a paragraph that is not drawn holds back the next problem, with no warning at it"
        fails:
            - 's shows'
            - 'no warning at "<p><answer>1</answer></p>"'
            - 'no warning at "<p><answer>2</answer></p>"'
            - 'after step 2 (submit): t shows'
    cells:
        ref: "#5658, #5558"
        reason: "the paragraphs are drawn, as steps, with no warning"
        fails:
            - 's shows'
            - 'no warning at "<p><answer>1</answer></p>"'
            - 'no warning at "<p><answer>2</answer></p>"'
            - 'after step 2 (submit): t shows'
```

```yaml case
name: a cascadeMessage in a cascade in a list shows, as in any cascade
principle: cascadeMessage.next
doenetML: |
    <problems name="s"><cascade><problem><p>a</p><answer name="q"><mathInput name="mi"/><award>x</award></answer></problem><cascadeMessage>m</cascadeMessage><problem><title>T</title><p>b</p></problem></cascade></problems>
    <problems name="t"><cascade><problem><p>c</p><answer name="r"><mathInput name="mr"/><award>x</award></answer></problem><problem><title>U</title><cascadeMessage>n</cascadeMessage><p>d</p></problem></cascade></problems>
expect: { showsOf: [{ name: s, shows: "a [answer] m T" }, { name: t, shows: "c [answer] U n" }], diagnostics: [] }
steps:
    - { do: typeMath, name: mi, value: x, expect: {} }
    - { do: submit, name: q, expect: { showsOf: [{ name: s, shows: "a [answer] T b" }] } }
expectedFailures:
    js:
        ref: "#5682"
        reason: "the message between the problems is not shown"
        fails:
            - 's shows'
```

```yaml case
name: a titled block in a group, a page or a cascade in a list is an item too
principle: PROPERTIES-2.2
doenetML: |
    <problems name="s"><group><definition><p>d</p></definition></group><page><example><p>e</p></example></page><cascade><theorem><p>t</p></theorem></cascade><problem name="z"><p>a</p></problem></problems>
    <p name="p">$z.sectionNumber</p>
expect: { showsOf: [{ name: s, shows: d e t a }, { name: p, shows: "4" }] }
expectedFailures:
    cells:
        ref: "#5633"
        reason: "what a group puts in the list is not shown"
        fails:
            - 's shows'
```

```yaml case
name: a paragraph and a math in a cascade in a list aren't drawn, with a warning at each
principle: DIAGNOSTICS-2.1
doenetML: <problems name="s"><cascade><p>q</p><problem><p>a</p></problem><math>x</math></cascade></problems>
expect:
    showsOf: [{ name: s, shows: a }]
    diagnostics:
        - { level: warning, marks: '<p>q</p>' }
        - { level: warning, marks: '<math>x</math>' }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<p>q</p>"'
            - 'no warning at "<math>x</math>"'
    cells:
        ref: "#5658, #5558"
        reason: "what should be left out is drawn, with no warning"
        fails:
            - 's shows'
            - 'no warning at "<p>q</p>"'
            - 'no warning at "<math>x</math>"'
```

```yaml case
name: hidden content beside the problems of a list has the warning too, whether hide is written or comes from a value
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><boolean name="b">true</boolean></setup>
    <problems name="s"><p hide>h</p><graph hide><point>(1,2)</point></graph><problem><p>a</p></problem><p hide="$b">k</p></problems>
expect:
    showsOf: [{ name: s, shows: a }]
    diagnostics:
        - { level: warning, marks: '<p hide>h</p>' }
        - { level: warning, marks: '<graph hide><point>(1,2)</point></graph>' }
        - { level: warning, marks: '<p hide="$b">k</p>' }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<p hide>h</p>"'
            - 'no warning at "<graph hide><point>(1,2)</point></graph>"'
            - 'no warning at "<p hide=\"$b\">k</p>"'
    cells:
        ref: "#5558"
        reason: "no warning at what is left out"
        fails:
            - 'no warning at "<p hide>h</p>"'
            - 'no warning at "<graph hide><point>(1,2)</point></graph>"'
            - 'no warning at "<p hide=\"$b\">k</p>"'
```

```yaml case
name: a title, and what draws nothing where it is written, have no warning in a list of problems
doenetML: |
    <setup><boolean name="b">false</boolean><number name="n">1</number></setup>
    <problems name="s"><title>T</title><setup><number name="m">1</number></setup><styleDefinition styleNumber="4" lineColor="red"/><variantControl numVariants="3"/>
      <!-- a comment -->
      <problem><p>a</p></problem>
      <updateValue target="$n" newValue="2" triggerWhen="$b"/><triggerSet triggerWhen="$b"><updateValue target="$m" newValue="2"/></triggerSet>
    </problems>
expect: { showsOf: [{ name: s, shows: T a }], diagnostics: [] }
```

```yaml case
name: problems that a repeat, a select, a conditional or a group makes are items of the list
doenetML: |
    <problems name="s"><repeatForSequence to="2"><problem><p>x</p></problem></repeatForSequence><select><option><problem><p>s</p></problem></option></select><conditionalContent condition="true"><problem><p>c</p></problem></conditionalContent><group><problem><p>g</p></problem></group><problem name="p"><p>y</p></problem></problems>
expect: { showsOf: [{ name: s, shows: x x s c g y }], renders: { p: { heading: "6." } } }
expectedFailures:
    cells:
        ref: "#5633"
        reason: "only the problem written in the list is shown"
        fails:
            - 's shows'
            - 'renders p: heading'
```

```yaml case
name: asList on a section is no deprecated attribute
doenetML: <section asList><section name="a"><title>A</title><p>a</p></section><section name="b"><title>B</title><p>b</p></section></section>
expect:
    shows: A a B b
    diagnostics: []
    renders:
        a: { heading: 1. A }
        b: { heading: 2. B }
expectedFailures:
    cells:
        ref: "#4092"
        reason: "a deprecation warning meant for displayWithCommas; and its sections are drawn as divisions headed Section 1. A, not as numbered items (#4091)"
        fails:
            - "after the load: unexpected warning doenet-w0108"
            - "after the load: renders a: heading"
            - "after the load: renders b: heading"
```

```yaml case
name: problems in a cascade in a list are its items, counted with those after it, and ones in a cascade in a section aren't
principle: PROPERTIES-2.2
doenetML: <problems><cascade><problem name="a"/><problem name="b"/></cascade><problem name="c"/></problems><section><cascade><problem name="d"/></cascade></section>
expect: { renders: { a: { heading: "1." }, b: { heading: "2." }, c: { heading: "3." }, d: { heading: Problem 1 } } }
expectedFailures:
    cells:
        ref: "#4091"
        reason: "an item has no number"
        fails:
            - "after the load: renders a: heading"
            - "after the load: renders b: heading"
            - "after the load: renders c: heading"
```

## Box and collapsing

### section.boxed: `boxed` draws a section in a box

**Statement.** A section with `boxed` is drawn in a box; one without is not, unless it is
collapsible (`section.collapsible`), which is drawn in a box too.

```yaml case
name: boxed draws the section in a box
doenetML: <section name="s" boxed><title>Box</title><p>a</p></section><section name="t"><p>b</p></section>
expect:
    shows: Box a b
    renders:
        s: { boxed: true }
        t: { boxed: false }
```

### section.title-contrast: a title color with too little contrast with the heading is reported

**Statement.** Each title color written for a boxed or collapsible section, `notStartedColor`,
`inProgressColor` or `completedColor`, or one for the dark theme (`notStartedColorDarkMode`, …), that
has a contrast below 4.5 to 1 with the text of the heading gets an accessibility diagnostic of level
1 at the opening tag of the section. A translucent color is judged as it looks over the page; a style
variable (`var(--mainGray)`) isn't judged. The default colors are readable. A color written for the
light theme alone is drawn in the dark theme as a color the heading can be read on; which one isn't
stated. A color on a section that is neither boxed nor collapsible gives nothing there, since no
title bar is drawn. A color that passes down to the sections inside is reported at each one with a
title bar, but not again inside one that already has it.

```yaml case
name: each title color with too little contrast in a boxed problem is reported, and a readable one isn't
doenetML: <problem boxed notStartedColor="black" inProgressColor="black" completedColor="black"><p>a</p></problem><section boxed notStartedColor="lightyellow" completedColor="lightblue" notStartedColorDarkMode="#2a2a2a"><p>b</p></section>
expect:
    accessibility: [{ level: 1, marks: <problem }, { level: 1, marks: <problem }, { level: 1, marks: <problem }]
```

```yaml case
name: a dark-mode title color with too little contrast is reported
doenetML: <problem boxed notStartedColorDarkMode="white"><p>a</p></problem>
expect: { accessibility: [{ level: 1, marks: <problem }] }
```

```yaml case
name: a title color is not reported where no title bar is drawn, or for the default colors
doenetML: <section notStartedColor="black"><p>a</p></section><problem boxed><p>b</p></problem>
expect: { accessibility: [] }
```

```yaml case
name: a title color a boxed section takes from the section around it is reported once
doenetML: <section notStartedColor="black"><problem boxed><p>a</p></problem></section><exercise boxed notStartedColor="black"><section boxed><p>b</p></section></exercise>
expect: { accessibility: [{ level: 1, marks: <problem }, { level: 1, marks: <exercise }] }
```

```yaml case
name: a translucent title color is judged as it looks over the page
doenetML: <section boxed notStartedColor="rgba(0,0,0,0.5)"><p>a</p></section><problem boxed notStartedColor="rgba(0,0,0,0.9)"><p>b</p></problem>
expect: { accessibility: [{ level: 1, marks: <problem }] }
```

```yaml case
name: a title color is reported once through a section between that isn't boxed
doenetML: <section boxed notStartedColor="black"><section><problem boxed><p>a</p></problem></section></section>
expect: { accessibility: [{ level: 1, marks: <section }] }
```

```yaml case
name: a collapsible section's title color with too little contrast is reported
doenetML: <aside notStartedColor="black"><p>a</p></aside><section collapsible notStartedColor="black"><p>a</p></section>
expect: { accessibility: [{ level: 1, marks: <aside }, { level: 1, marks: <section }] }
```

```yaml case
name: a title color two boxed sections take from the section around them is reported at each
doenetML: <section notStartedColor="black"><problem boxed><p>a</p></problem><exercise boxed><p>b</p></exercise></section>
expect: { accessibility: [{ level: 1, marks: <problem }, { level: 1, marks: <exercise }] }
```

```yaml case
name: a title color written as a style variable is not judged
doenetML: <problem boxed notStartedColor="var(--canvasText)"><p>a</p></problem>
expect: { accessibility: [] }
```

```yaml case
name: a title color written for the light theme alone is not reported for the dark theme
doenetML: <problem boxed notStartedColor="lightyellow"><p>a</p></problem>
expect: { accessibility: [] }
```

### section.collapsible: a collapsible section opens and closes when its heading is clicked

**Statement.** A section with `collapsible` is drawn with a heading the reader clicks to close it
and to open it again; it starts open, or closed with `startOpen="false"`. `startOpen` changes only a
collapsible section: one that isn't collapsible is always open, and `startOpen` written on it does
nothing, with a warning (DIAGNOSTICS-2.8), or an info where a value that can change decides whether
it is collapsible (DIAGNOSTICS-2.9). Closed, a section shows its `<title>` only, if it has one. A
reload keeps what the reader opened or closed (SAVING-2.1). `$s.open` is whether it is open.

```yaml case
name: a collapsible section starts open, or closed with startOpen false
doenetML: |
    <section name="c" collapsible><title>C</title><p>a</p></section>
    <section name="d" collapsible startOpen="false"><p>b</p></section>
    <section name="e"><p>e</p></section>
expect:
    shows: C a e
    renders:
        c: { collapsible: true, open: true }
        d: { collapsible: true, open: false }
        e: { collapsible: false, open: true }
```

```yaml case
name: startOpen on a section that isn't collapsible does nothing, with a warning
doenetML: <section name="e" startOpen="false"><p>e</p></section>
expect:
    shows: e
    renders:
        e: { collapsible: false, open: true }
    diagnostics:
        - { level: warning, marks: startOpen="false", code: doenet-w0217 }
expectedFailures:
    js:
        ref: "#4115"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "startOpen=\"false\""'
```

```yaml case
name: a reader opens and closes a collapsible section, and a reload keeps it
doenetML: <section name="s" collapsible startOpen="false"><title>C</title><p>a</p></section>
expect:
    shows: C
    renders:
        s: { open: false }
steps:
    - { do: open, name: s, expect: { shows: C a, renders: { s: { open: true } } } }
    - { do: reload, expect: { shows: C a, renders: { s: { open: true } } } }
    - { do: close, name: s, expect: { shows: C, renders: { s: { open: false } } } }
```

```yaml case
name: collapsible can change, and a section that stops being collapsible is open
doenetML: |
    <booleanInput name="b"/>
    <section name="s" collapsible="$b" startOpen="false"><p>x</p></section>
expect:
    shows: "[false] x"
    renders:
        s: { collapsible: false, open: true }
    diagnostics:
        - { level: info, marks: startOpen="false" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { renders: { s: { collapsible: true, open: false } } }
    - do: setBoolean
      name: b
      value: false
      expect:
          renders: { s: { collapsible: false, open: true } }
expectedFailures:
    js:
        ref: "#4115"
        reason: "no info while startOpen does nothing"
        fails:
            - 'no info at "startOpen=\"false\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "startOpen=\"false\""'
```

```yaml case
name: the open property says whether it is open
doenetML: <section name="s" collapsible startOpen="false"><p>a</p></section><p>[$s.open]</p>
expect: { shows: "[false]" }
steps:
    - { do: open, name: s, expect: { shows: "a [true]" } }
```

```yaml case
name: a collapsible example starts open, as a section does
doenetML: <example name="e" collapsible><title>E</title><p>a</p></example>
expect: { shows: "E a", renders: { e: { collapsible: true, open: true } } }
```

```yaml case
name: a section, an example and a theorem aren't collapsible unless told to be, and are open
doenetML: <section name="s"/><example name="e"/><theorem name="t"/><p name="p">$s.collapsible $e.collapsible $t.collapsible|$s.open $e.open $t.open</p>
expect: { showsOf: [{ name: p, shows: "false false false|true true true" }] }
```

### section.extend: a collapsible section made by `extend` opens and closes on its own, sharing its content

**Statement.** A collapsible section made by `extend` shows its source's content again, the
reader's work in it shared, but is opened and closed on its own: closing it doesn't close its
source, nor the other way, and a reload keeps each as the reader left it (REFERENCES-1.9,
SAVING-2.2). It starts as its own `startOpen` says, else as its source is written to start, and
`startOpen` on it keeps applying to it after a click on either. So does a collapsible section shown
again inside an extended container.

```yaml case
name: closing an extended section leaves its source open, and a reload keeps each
doenetML: <section name="s" collapsible><title>C</title><p>x</p></section><section name="t" extend="$s"/>
expect:
    shows: C x C x
    renders:
        s: { open: true }
        t: { open: true }
steps:
    - { do: close, name: t, expect: { shows: C x C, renders: { s: { open: true }, t: { open: false } } } }
    - { do: reload, expect: { shows: C x C, renders: { s: { open: true }, t: { open: false } } } }
expectedFailures:
    js:
        ref: "#4132"
        reason: "the extend shares its source's open: closing t closes s"
        fails:
            - "after step 1 (close): shows"
            - "after step 1 (close): renders s: open"
            - "after step 2 (reload): shows"
            - "after step 2 (reload): renders s: open"
```

```yaml case
name: closing the source of an extended section leaves the extend open
doenetML: <section name="s" collapsible><title>C</title><p>x</p></section><section name="t" extend="$s"/>
expect:
    shows: C x C x
steps:
    - { do: close, name: s, expect: { shows: C C x, renders: { s: { open: false }, t: { open: true } } } }
expectedFailures:
    js:
        ref: "#4132"
        reason: "the extend shares its source's open: closing s closes t"
        fails:
            - "after step 1 (close): shows"
            - "after step 1 (close): renders t: open"
```

```yaml case
name: an extend starts as its source is written to start
doenetML: <section name="s" collapsible startOpen="false"><title>C</title><p>x</p></section><section name="t" extend="$s"/>
expect:
    shows: C C
    renders:
        s: { open: false }
        t: { open: false }
```

```yaml case
name: startOpen on the extend applies to it, through clicks on either
doenetML: <section name="s" collapsible><title>C</title><p>x</p></section><section name="t" extend="$s" startOpen="false"/>
expect:
    shows: C x C
    renders:
        s: { open: true }
        t: { open: false }
steps:
    - { do: close, name: s, expect: { shows: C C, renders: { s: { open: false }, t: { open: false } } } }
    - { do: open, name: t, expect: { shows: C C x, renders: { s: { open: false }, t: { open: true } } } }
    - { do: reload, expect: { shows: C C x, renders: { s: { open: false }, t: { open: true } } } }
expectedFailures:
    js:
        ref: "#4132"
        reason: "after a click the two are tied: opening t opens s"
        fails:
            - "after step 2 (open): shows"
            - "after step 2 (open): renders s: open"
            - "after step 3 (reload): shows"
            - "after step 3 (reload): renders s: open"
```

```yaml case
name: work entered in an extended section shows in both, whichever is open
doenetML: <section name="s" collapsible><title>C</title><mathInput name="mi"/></section><section name="t" extend="$s"/><p>$mi</p>
expect: { shows: "C [] C [] ＿" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "C [x] C [x] x" } }
    - { do: close, name: t, expect: { shows: "C [x] C x", renders: { s: { open: true }, t: { open: false } } } }
    - { do: reload, expect: { shows: "C [x] C x", renders: { s: { open: true }, t: { open: false } } } }
expectedFailures:
    js:
        ref: "#4132"
        reason: "the extend shares its source's open: closing t closes s"
        fails:
            - "after step 2 (close): shows"
            - "after step 2 (close): renders s: open"
            - "after step 3 (reload): shows"
            - "after step 3 (reload): renders s: open"
```

## Content

### section.content: a section draws its content in the order written

**Statement.** A section draws, under its heading, what it holds, in the order written: all of it but what is
hidden (INHERITANCE-1.12), what a section with `asList` leaves out (`section.as-list`) and a child it
doesn't take (`section.placement`); a closed one draws none (`section.collapsible`). A tag that only sets
something for it, such as a `<stylePalette>`, a `<styleDefinition>` or a `<feedbackDefinition>`, draws
nothing, wherever in the section it is written, and changes nothing of what else is drawn.

```yaml case
name: a palette, a style definition and a feedback definition draw nothing, and all the rest of the section is drawn
principle: [stylePalette.palettes, PLACEMENT-1.1]
doenetML: |
    <section><stylePalette palette="okabeito"/><p>First</p><styleDefinition styleNumber="2" lineOpacity="1"/><feedbackDefinition code="lostPI" text="You lost pi"/><graph name="g"/><p>Second</p><graph name="h" copy="$g"/><p>Third</p></section>
expect: { shows: "First [graph] Second [graph] Third", renders: { g: { width: 425px }, h: { width: 425px } } }
```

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
written inside a `<p>` is a misplaced child: its content still shows, with a warning at the section
(DIAGNOSTICS-2.1). A section takes no `<shortDescription>`: one written directly in it is a child it
doesn't take, dropped with a warning at it (DIAGNOSTICS-2.1).

```yaml case
name: a section in a paragraph is a warning at the section
doenetML: <p><section><p>x</p></section></p>
expect:
    shows: x
    diagnostics:
        - { level: warning, marks: <section><p>x</p></section> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<section><p>x</p></section>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p><section><p>x</p></section></p>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<section><p>x</p></section>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p><section><p>x</p></section></p>"'
```

```yaml case
name: a short description directly in a section is dropped, with a warning at it
doenetML: <section><shortDescription>sd</shortDescription><p>x</p></section>
expect:
    shows: x
    diagnostics:
        - { level: warning, marks: <shortDescription>sd</shortDescription> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<shortDescription>sd</shortDescription>"'
            - 'after the load: unexpected warning doenet-w0107 at "<section><shortDescription>sd</shortDescription><p>x</p></section>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<shortDescription>sd</shortDescription>"'
            - 'after the load: unexpected warning doenet-w0107 at "<section><shortDescription>sd</shortDescription><p>x</p></section>"'
```
