# `<ref>`

What a `<ref>` does: it draws a link, to a component of the document or to a web address, with its
content as the link's text. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `ref.text`, and under it the cases that check it, run on the JavaScript core and the
cells core.

A result reads as the principle cases do: `shows` is what the document shows, a ref's link text
where it is written. `shows` leaves out the heading a section draws for itself ("Section 1"), so a
case reads a section's title where it has one.

## Where it leads

### ref.link: a ref leads to what its `to` names, a component, a web address or another activity

**Statement.** A `<ref>` whose `to` is a reference leads to what the reference names, in the document:
following it scrolls there. That may be an entry of a list. One whose `to` is a web address leads to that
address, and one whose `to` is `doenet:` and an activity's id leads to that activity, with what is written
after the id, a hash or parameters. What it leads to doesn't depend on its content.

Its address, written after `#` here and in a web address, is the component's name. An item is its tag's
name, a colon and its number, counted from 1 (`#pl:2` is `$pl[2]`), and a name inside an iteration of a
repeat follows it after a period (`#r:2.item` is `$r[2].item`). That is its address also where it is
all its iteration holds, so that adding to the repeat breaks no link; the iteration's own address,
`#r:2`, leads there too. A name inside a container such as a section is its address alone: `#q` for `$s.q`, unless several components have that name, as in a copied section: then the names before it that tell them apart are in its address (`#h.a` for `$h.a`, `#r:2.a` in a repeat). A name in a case follows the name of what chooses it: `#cc.b` for `$cc.b`.

A `<ref>` to a component that isn't shown now, one hidden or in a case not shown, leads nowhere: it is
drawn as its text, not as a link, and is a link again once what it names is shown.

```yaml case
name: a ref leads to the component named, a list's entry too
doenetML: <p name="p">x</p><p><list type="point" name="pl">(1,2) (3,4)</list></p><p><ref name="r" to="$p">here</ref> <ref name="s" to="$pl[2]">there</ref></p>
expect: { renders: { r: { link: "#p" }, s: { link: "#pl:2" } } }
```

```yaml case
name: a ref leads to the web address written, with content or none
doenetML: <p><ref name="r" to="https://doenet.org">Doenet</ref> <ref name="s" to="https://doenet.org"/></p>
expect: { shows: Doenet https://doenet.org, renders: { r: { link: "https://doenet.org" }, s: { link: "https://doenet.org" } } }
```

```yaml case
name: a ref leads to another activity, with the hash or the parameters written
doenetML: <p><ref name="r" to="doenet:abc">a</ref> <ref name="s" to="doenet:abc#p">b</ref> <ref name="t" to="doenet:abc?cid=def">c</ref></p>
expect: { shows: a b c, renders: { r: { link: "doenet:abc" }, s: { link: "doenet:abc#p" }, t: { link: "doenet:abc?cid=def" } } }
```

## Link text

### ref.text: a ref with no content shows what the reader sees on its target

**Statement.** A `<ref>` with content shows its content. One with none shows what the reader sees on
its target: for a section or other division (a problem, an example, an aside, a proof) whose heading
shows its name and number, "Section 2" or "Problem 1", with or without a title; for any other
section or division, its title; for a figure or a table, its name, "Figure 1" or "Table 1", even
with a title; for an equation, its number, "(1)"; for a web address, the address as written; for
anything else, "???", with a warning at the `<ref>` to write the link's text.

```yaml case
name: a ref with content shows its content
doenetML: <section name="s"><p>x</p></section><p><ref to="$s">see</ref></p>
expect: { shows: x see }
```

```yaml case
name: a ref to an untitled section shows its name and number
doenetML: <section><p>a</p></section><section name="s"><p>x</p></section><p><ref to="$s"/></p>
expect: { shows: a x Section 2 }
```

```yaml case
name: a ref to a titled section shows its title
doenetML: <section name="s"><title>Intro</title><p>x</p></section><p><ref to="$s"/></p>
expect: { shows: Intro x Intro }
```

```yaml case
name: a ref to a titled section whose heading shows its name and number shows them
doenetML: <section><p>a</p></section><section name="s" includeAutoName includeAutoNumber><title>Intro</title><p>x</p></section><p><ref to="$s"/></p>
expect: { shows: a Intro x Section 2 }
expectedFailures:
    js:
        ref: "#4151"
        reason: "the ref shows the title"
        fails:
            - "after the load: shows"
```

```yaml case
name: a ref to another division shows what a ref to a section does
doenetML: <problem name="p1"><p>a</p></problem><problem name="p2"><title>Q</title><p>b</p></problem><p><ref to="$p1"/> <ref to="$p2"/></p>
expect: { shows: a Q b Problem 1 Q }
```

```yaml case
name: a ref to a figure or a table shows its name, even with a title
doenetML: |
    <figure name="f"><p>a</p><caption>Cap</caption></figure>
    <table name="t"><title>T</title><tabular><row><cell>1</cell></row></tabular></table>
    <p><ref to="$f"/> <ref to="$t"/></p>
expect: { shows: "a Figure 1: Cap T 1 Figure 1 Table 2" }
expectedFailures:
    js:
        ref: "#4151"
        reason: "the ref to the figure shows ???, and the ref to the table its title"
        fails:
            - "after the load: shows"
```

```yaml case
name: a ref to an equation shows its number
doenetML: <men name="e">x</men><p><ref to="$e"/></p>
expect: { shows: x (1) }
```

```yaml case
name: a ref to a web address shows the address
doenetML: <p><ref to="https://doenet.org"/></p>
expect: { shows: "https://doenet.org" }
```

```yaml case
name: a ref to anything else shows ??? with a warning
doenetML: <p name="p">x</p><p><ref to="$p"/></p>
expect:
    shows: x ???
    diagnostics:
        - { level: warning, marks: '<ref to="$p"/>' }
expectedFailures:
    js:
        ref: "#4151"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<ref to=\"$p\"/>"'
```

```yaml case
name: a ref to a subsection or a problem a cascade holds back, untitled, shows its name and its whole number, which stay as the steps reveal
principle: [section.number, problem.number, cascade.steps]
doenetML: |
    <section><title>S</title><subsection/><cascade name="c"><subsection><answer name="a">1</answer></subsection><cascadeMessage>m</cascadeMessage><subsection name="d"><p>d</p></subsection><example name="x"><p>x</p></example></cascade><subsection name="e"/></section>
    <problems><problem/><cascade><problem><answer name="b">1</answer></problem><problem name="q"><cascadeMessage>n</cascadeMessage><p>q</p></problem></cascade><problem name="r"/></problems>
    <p name="p"><ref to="$d"/>, <ref to="$q"/>|$d.title, $q.title|$d.sectionNumber $x.sectionNumber $e.sectionNumber $q.sectionNumber $r.sectionNumber|$c.numCompleted</p>
expect: { showsOf: [{ name: p, shows: "Section 1.3, Problem 3|Section 1.3, Problem 3|1.3 1 1.4 3 4|0" }] }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "Section 1.3, Problem 3|Section 1.3, Problem 3|1.3 1 1.4 3 4|3" }] } }
    - { do: typeMath, name: b, value: "1", expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "Section 1.3, Problem 3|Section 1.3, Problem 3|1.3 1 1.4 3 4|3" }, { name: q, shows: q }] } }
```

### ref.in-ref: a ref inside another is part of its text

**Statement.** A `<ref>` inside another `<ref>`, at any depth, is drawn as the text it would show, not as
a link or a button of its own: a click on it leads where the outermost one leads, and nowhere if that one
leads nowhere. HTML allows no link inside a link. The viewer decides this, not the core, which sends each ref
with its own address: the cases check the text, and the prototype viewer's
`test/ref-activity-link.test.tsx` that no link is drawn. `DoenetViewer` draws both links, and follows the
inner one.

```yaml case
name: a ref inside another shows its text there, with content or none
doenetML: <section><p>a</p></section><section name="s"><p>b</p></section><p name="p"><ref to="https://doenet.org">see <ref to="$s">here</ref> or <em><ref to="$s"/></em></ref></p>
expect: { showsOf: [{ name: p, shows: see here or Section 2 }] }
```

### ref.url: `url` is where a ref leads, and `linkText` what it shows

**Statement.** `$r.url` is the address a `<ref>` leads to: as written, for a web address or another
document (`doenet:abc`), and `#` and the name, for a component of this document reached by its name alone.
`$r.linkText` is the text it shows. An extend of a ref has both.

For a name inside another tag, or an item, it is the address ref.link gives: `#q` for `$s.q`, and
`#r:2.z` for `$r[2].z`.

```yaml case
name: a ref to what is hidden, inside something hidden, or in a case not shown leads nowhere until it is shown
principle: ref.link
doenetML: |
    <booleanInput name="h" prefill="true"/><section name="a" hide="$h"><title>A</title><p name="in">x</p></section>
    <conditionalContent name="cc" condition="not $h"><p name="b">y</p></conditionalContent>
    <p name="p"><ref name="r" to="$a">one</ref> <ref name="s" to="$in">two</ref> <ref name="t" to="$cc.b">three</ref></p>
expect:
    showsOf: [{ name: p, shows: one two three }]
    renders: { r: { link: null }, s: { link: null }, t: { link: null } }
steps:
    - do: setBoolean
      name: h
      value: false
      expect: { showsOf: [{ name: p, shows: one two three }], renders: { r: { link: "#a" }, s: { link: "#in" }, t: { link: "#cc.b" } } }
expectedFailures:
    js:
        ref: "#5973"
        reason: "a link to what isn't shown, or to #"
        fails:
            - 'after the load: renders r: link'
            - 'after the load: renders s: link'
            - 'after the load: renders t: link'
```

```yaml case
name: a ref in a copied section or in a repeat names its own copy's component, and its url says which
doenetML: |
    <section name="g"><p name="a">x</p><p><ref name="s" to="$a">go</ref></p></section><section name="h" copy="$g"/>
    <repeat name="r" for="1 2" valueName="v"><p name="b">$v</p><p><ref name="u" to="$b">up</ref></p></repeat>
    <p name="p">$h.s.url|$r[1].u.url|$r[2].u.url</p>
expect:
    showsOf: [{ name: p, shows: "#h.a|#r:1.b|#r:2.b" }]
    renders: { h.s: { link: "#h.a" }, "r[2].u": { link: "#r:2.b" } }
expectedFailures:
    cells:
        ref: "#6043"
        reason: "the address is the name alone in every copy"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: the address of an iteration, of a name inside one, alone in it or not, and of a name inside a section
principle: ref.link
doenetML: |
    <repeatForSequence name="r" length="3" valueName="v"><p name="item">$v</p></repeatForSequence>
    <repeatForSequence name="s" length="3" valueName="v"><p name="item">$v</p><p name="other">$v</p></repeatForSequence>
    <section name="t"><p name="q">x</p></section>
    <p><ref name="r1" to="$r[2]">a</ref> <ref name="r2" to="$r[2].item">b</ref> <ref name="r3" to="$s[2].item">c</ref> <ref name="r4" to="$t.q">d</ref></p>
    <p name="p">$r1.url|$r2.url|$r3.url|$r4.url</p>
expect:
    renders: { r1: { link: "#r:2" }, r2: { link: "#r:2.item" }, r3: { link: "#s:2.item" }, r4: { link: "#q" } }
    showsOf: [{ name: p, shows: "#r:2|#r:2.item|#s:2.item|#q" }]
```

```yaml case
name: url and linkText of refs to a web address, a component and another document, and of an extend of each
doenetML: |
    <p name="a"><ref name="r" to="https://doenet.org"/> <ref name="s" to="$a">here</ref> <ref name="t" to="doenet:abc">there</ref></p>
    <p name="b"><ref name="r2" extend="$r"/> <ref name="s2" extend="$s"/> <ref name="t2" extend="$t"/></p>
    <p name="p">$r.url|$s.url|$t.url|$r.linkText|$s.linkText|$t.linkText</p><p name="q">$r2.url|$s2.url|$t2.url|$r2.linkText|$s2.linkText|$t2.linkText</p>
expect:
    showsOf:
        - { name: b, shows: "https://doenet.org here there" }
        - { name: p, shows: "https://doenet.org|#a|doenet:abc|https://doenet.org|here|there" }
        - { name: q, shows: "https://doenet.org|#a|doenet:abc|https://doenet.org|here|there" }
```

## Open

What these refs show is left open, so no case pins it. The decision reads "any other section" as
showing its title, but for the first two rows the reader sees the heading's name or number, so the
letter of the rule and "what the reader sees on its target" part ways. A `<part>` or a `<task>` is
drawn as a numbered list item, not with a heading. A ref whose content is all hidden is drawn by the
JavaScript core with its hidden content's text, which INHERITANCE-1.12 rules out (#4154). What each
core shows today:

| Target | JavaScript | cells |
|---|---|---|
| A titled section whose heading shows only its name (`includeAutoName`) or only its number (`includeAutoNumber`) before its title | its title, "Intro" | its title, "Intro" |
| An untitled section with `includeAutoName="false"` or `includeAutoNumber="false"` | "Section 2" | "Section 2" |
| A figure with `suppressFigureNameInCaption` | "???" | its name, "Figure 1" |
| A table with `suppressTableNameInTitle` | its title | its name, "Table 1" |
| A `<part>` or a `<task>` | "Part 1" untitled, its title when titled | "Part 1" untitled, its title when titled |
| A ref whose content is all hidden, `<ref to="$s"><text hide>q</text></ref>` | the hidden text, "q" (#4154) | the hidden text, "q" (#4154) |
