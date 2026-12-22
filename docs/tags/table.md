# `<table>`

What a `<table>` does: what it holds and draws, its title, its number and the name drawn with it
("Table 2"), and what a copy of it is. A table is a numbered, titled block around a `<tabular>`, an
image, a graph or other content; how a `<tabular>` lays out its rows and cells is
[tabular.md](tabular.md)'s. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `table.number`, and under it the cases that check it, run on the JavaScript core and
the cells core.

What a table shares with other tags is stated by the principles, and checked there; a statement
here names the principle:

- of two `<title>`s, the last is the table's, and a title written inside an extend replaces the
  source's (REFERENCES-1.7);
- `$t.title`, `$t.tableName` and `$t.tableEnumeration` are new values, not the table
  (PROPERTIES-1.1);
- `extend` and `copy` (REFERENCES-1.6, COPIES-1.1, COPIES-1.9, COPIES-1.10), with what is the
  table's own in `table.copies`;
- `hide` (INHERITANCE-1.12), which changes nothing but what is drawn, so a hidden table keeps its
  number (`table.number`);
- a sectioning tag inside a table is numbered as PROPERTIES-2.2 says, with what is the table's own
  in `table.number-sections`;
- `number` written as text other than `true` or `false`, or with no value (ATTRIBUTES-1.1);
- a diagnostic's level (DIAGNOSTICS-2.1), and that a table in a `<p>` is a warning there.

A result reads as the principle cases do: `shows` is what the document shows, and a reference check
is a reference's exact `value`. `shows` reads a table's title before its content, but not the name
drawn before it ("Table 2: "), so a case that checks `shows` draws no name: its table has
`suppressTableNameInTitle` and no title. `renders` reads what a named table draws above its content,
its `heading` (its name and number, then its title: "Table 2: Results") and its `title`; a case
about the name drawn checks that, and `$t.tableName` for the name as a value. It also reads the
`tabular` a table draws in its content, described as a named tabular is, and its `caption`, the
text of a `<caption>` drawn in its content outside the tabular; a case about where rows and a
caption are drawn (`table.rows`) checks those.

Open, and stated nowhere here: `disabled`, `fixed`, `fixLocation`, `styleNumber` and `isResponse`
on a table, which nothing in it reads, and its `doenetML` property.

## What it holds

### table.content: a table draws its content in order, a tabular, an image, a graph or anything else, after its title

**Statement.** A table draws its title (`table.title`) and then its content, everything written in
it but the title, in the order written: usually one `<tabular>`, but an image, a graph, a paragraph,
text, several of these, or nothing at all are drawn the same way, with no diagnostic.

```yaml case
name: a table draws text, a paragraph and a graph in the order written
doenetML: <table suppressTableNameInTitle>See <p>hi</p><graph><point>(1,2)</point></graph></table><p>b</p>
expect:
    shows: "See hi [graph: point] b"
```

```yaml case
name: a table with nothing in it is no error
doenetML: <p>a</p><table suppressTableNameInTitle/><p>b</p>
expect:
    shows: "a b"
```

### table.rows: `<row>`s written directly in a table are one `<tabular>`, and its title stays the table's

**Statement.** `<row>`s written directly in a `<table>`, with no `<tabular>` around them, are read as
one `<tabular>` holding them in the order written, with no diagnostic (#1335). A `<title>` or a
`<caption>` written beside them stays the table's: it is not part of the tabular.

```yaml case
name: rows written in a table make one tabular, and the title stays the table's
doenetML: |
    <table name="t"><title>F</title><row><cell>A</cell></row><row><cell>B</cell><cell>C</cell></row></table>
    <collect name="cl" from="$t" componentType="tabular"/>
    <p name="q">$cl[1].numColumns $t.title</p>
expect:
    showsOf:
        - { name: q, shows: "2 F" }
expectedFailures:
    js:
        ref: "#1335"
        reason: "the rows are a warning at the table, and no tabular is made, so the collect has none"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected warning doenet-w0181 at "$cl[1].numColumns"'
            - 'after the load: unexpected warning doenet-w0107 at "<table name=\"t\"><title>F</title><row>'
    cells:
        ref: "#1335, #3846"
        reason: "no tabular is made (the rows are drawn as the table's children), and a collect of tabulars is cells-bad-collect-type"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-bad-collect-type at "<collect name=\"cl\"'
            - 'after the load: unexpected error cells-not-indexable at "$cl[1].numColumns"'
```

```yaml case
name: rows written in a titled table are drawn as one tabular, in order, below the title
doenetML: <table name="t"><title>F</title><row><cell>A</cell></row><row><cell>B</cell><cell>C</cell></row></table>
expect:
    renders:
        t:
            heading: "Table 1: F"
            tabular:
                numColumns: 2
                rows:
                    - cells: [{ text: A }]
                    - cells: [{ text: B }, { text: C }]
expectedFailures:
    js:
        ref: "#1335"
        reason: "the rows are a warning at the table, and are drawn bare in it, with no tabular"
        fails:
            - "after the load: renders t: tabular:"
            - 'after the load: unexpected warning doenet-w0107 at "<table name=\"t\"><title>F</title><row>'
    cells:
        ref: "#1335"
        reason: "no tabular is made: the rows are drawn bare in the table"
        fails:
            - "after the load: renders t: tabular:"
```

```yaml case
name: a caption written beside the rows is drawn as the table's, not as a row or in the tabular
doenetML: <table name="t"><title>F</title><caption>Bird counts</caption><row><cell>A</cell></row><row><cell>B</cell></row></table>
expect:
    renders:
        t:
            heading: "Table 1: F"
            caption: Bird counts
            tabular:
                rows:
                    - cells: [{ text: A }]
                    - cells: [{ text: B }]
expectedFailures:
    js:
        ref: "#1335"
        reason: "the rows are a warning at the table, and are drawn bare in it, with no tabular"
        fails:
            - "after the load: renders t: tabular:"
            - 'after the load: unexpected warning doenet-w0107 at "<table name=\"t\"><title>F</title><caption>'
    cells:
        ref: "#1335"
        reason: "no tabular is made: the rows are drawn bare in the table"
        fails:
            - "after the load: renders t: tabular:"
```

## The title

### table.title: a table's `<title>` is drawn after its name, and `$t.title` is the title's text, blank without one

**Statement.** A `<title>` written in a table is its title: it is drawn above the content, after
the table's name and a colon, "Table 2: Results" (`table.number`), or alone with
`suppressTableNameInTitle` (`table.suppress-name`). `$t.title` is the title's text, and follows it
as it changes. A table with no title draws its name alone, "Table 2", and its `title` is blank. Of
two titles, the last is used (REFERENCES-1.7).

```yaml case
name: the title property is the title's text, and follows it
doenetML: <textInput name="ti" prefill="Data"/><table name="t"><title>$ti</title><tabular><row><cell>1</cell></row></tabular></table>
expect:
    references:
        - { ref: $t.title, value: Data }
steps:
    - do: typeText
      name: ti
      value: Results
      expect:
          references:
              - { ref: $t.title, value: Results }
```

```yaml case
name: a table with no title has a blank title
doenetML: <table name="t"><tabular><row><cell>1</cell></row></tabular></table><p name="p">[$t.title]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿]" }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "a table with no title has no title property: an error box"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$t.title"'
```

```yaml case
name: a titled table draws its name, a colon and its title, and one with no title its name alone
doenetML: |
    <table name="t"><title>Data</title><p>x</p></table>
    <table name="u"><p>y</p></table>
expect:
    renders:
        t: { heading: "Table 1: Data", title: Data }
        u: { heading: "Table 2", title: null }
```

```yaml case
name: the title drawn follows the title as it changes
doenetML: <textInput name="ti" prefill="Data"/><table name="t"><title>$ti</title><p>1</p></table>
expect:
    renders:
        t: { heading: "Table 1: Data" }
steps:
    - do: typeText
      name: ti
      value: Results
      expect:
          renders:
              t: { heading: "Table 1: Results" }
```

## Its number

### table.number: tables are numbered 1, 2, 3, … through the document, sharing the count with the figures; `tableName` is "Table 2", `tableEnumeration` "2"

**Statement.** Each table takes the next number in one count that runs through the whole document,
in the order the tables are drawn, and that the figures share: a table after a table and a figure
is Table 3. A table in a repeat takes a number in each iteration. `$t.tableEnumeration` is the
number, a text (`2`), and `$t.tableName` the name drawn with it, `Table 2`, without the colon
drawn before a title. The name is in the language of the document: `Tabla 2` in a
`<document lang="es">`, where the number stays `2`. A hidden table keeps its number, so the numbers
don't shift as content is hidden or shown: hiding changes nothing but what is drawn
(INHERITANCE-1.12).

```yaml case
name: tables are numbered in order, with a figure between them taking its place in the count
doenetML: |
    <table name="a"><tabular><row><cell>1</cell></row></tabular></table>
    <figure><p>x</p></figure>
    <table name="b"><title>B</title><tabular><row><cell>2</cell></row></tabular></table>
expect:
    references:
        - { ref: $a.tableName, value: Table 1 }
        - { ref: $a.tableEnumeration, value: "1" }
        - { ref: $b.tableName, value: Table 3 }
        - { ref: $b.tableEnumeration, value: "3" }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "a table has no tableName or tableEnumeration property"
        fails:
            - "after the load: $a.tableName is"
            - "after the load: $a.tableEnumeration is"
            - "after the load: $b.tableName is"
            - "after the load: $b.tableEnumeration is"
```

```yaml case
name: a table in a repeat is numbered in each iteration
doenetML: |
    <repeatForSequence name="r" from="1" to="2" valueName="v">
      <table name="t"><title>T$v</title><tabular><row><cell>$v</cell></row></tabular></table>
    </repeatForSequence>
expect:
    references:
        - { ref: "$r[1].t.tableName", value: Table 1 }
        - { ref: "$r[2].t.tableName", value: Table 2 }
        - { ref: "$r[2].t.title", value: T2 }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "a table has no tableName property"
        fails:
            - "after the load: $r[1].t.tableName is"
            - "after the load: $r[2].t.tableName is"
```

```yaml case
name: the name is in the document's language, and the number isn't
doenetML: <document lang="es"><table name="t"><tabular><row><cell>1</cell></row></tabular></table><p name="p">$t.tableName|$t.tableEnumeration</p></document>
expect:
    showsOf:
        - { name: p, shows: "Tabla 1|1" }
expectedFailures:
    js:
        ref: "#4027"
        reason: "the name stays English: the language a document declares is not loaded where the case runs"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#3001"
        reason: "a table has no tableName or tableEnumeration property; lang is not read on a document (#3537)"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$t.tableName"'
            - 'after the load: unexpected error cells-unknown-prop at "$t.tableEnumeration"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<document lang=\"es\">'
```

```yaml case
name: a hidden table keeps its number
principle: INHERITANCE-1.12
doenetML: |
    <table name="a" hide><tabular><row><cell>1</cell></row></tabular></table>
    <table name="b"><tabular><row><cell>2</cell></row></tabular></table>
expect:
    renders:
        b: { heading: "Table 2" }
    references:
        - { ref: $b.tableName, value: Table 2 }
expectedFailures:
    cells:
        ref: "#2982, #3001"
        reason: "hide is cells-unsupported-attribute on a table; a table has no tableName property"
        fails:
            - "after the load: $b.tableName is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<table name=\"a\" hide>'
```

```yaml case
name: the name drawn carries the table's number, a figure before it taking its place in the count
doenetML: |
    <table name="a"><p>1</p></table>
    <figure><p>x</p></figure>
    <table name="b"><title>B</title><p>2</p></table>
    <section><table name="c"><p>3</p></table></section>
expect:
    renders:
        a: { heading: "Table 1" }
        b: { heading: "Table 3: B" }
        c: { heading: "Table 4" }
```

```yaml case
name: a table in a repeat draws its own number in each iteration
doenetML: |
    <repeatForSequence name="r" from="1" to="2" valueName="v">
      <table name="t"><title>T$v</title><p>$v</p></table>
    </repeatForSequence>
expect:
    renders:
        "r[1].t": { heading: "Table 1: T1" }
        "r[2].t": { heading: "Table 2: T2" }
```

### table.number-sections: a table's number is apart from the sections and titled blocks, and sections inside a table are numbered among themselves

**Statement.** A table takes no place among the sections, nor among the titled blocks of its
section (PROPERTIES-2.2): a `<definition>` before a table and an `<example>` after it are numbered
1 and 2. Its own count doesn't start again in each section: a table in section 2 after one in
section 1 is Table 2. A section written inside a table is numbered among the sections inside that
table, from 1, and the sections after the table go on from those before it.

```yaml case
name: tables count through the sections, apart from the titled blocks
doenetML: |
    <section><definition name="d">x</definition><table name="t"><tabular><row><cell>1</cell></row></tabular></table><example name="e">y</example></section>
    <section><table name="u"><tabular><row><cell>2</cell></row></tabular></table><example name="e2">z</example></section>
expect:
    references:
        - { ref: $d.sectionNumber, value: "1" }
        - { ref: $e.sectionNumber, value: "2" }
        - { ref: $e2.sectionNumber, value: "1" }
        - { ref: $t.tableName, value: Table 1 }
        - { ref: $u.tableName, value: Table 2 }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "a table has no tableName property"
        fails:
            - "after the load: $t.tableName is"
            - "after the load: $u.tableName is"
```

```yaml case
name: a section inside a table is numbered from 1, and the sections around it go on
doenetML: <section name="a"/><table suppressTableNameInTitle><section name="b"/></table><section name="c"/>
expect:
    references:
        - { ref: $a.sectionNumber, value: "1" }
        - { ref: $b.sectionNumber, value: "1" }
        - { ref: $c.sectionNumber, value: "2" }
```

### table.number-false: with `number="false"` a table has no number, is named "Table", and takes no place in the count

**Statement.** `number="false"` leaves a table unnumbered: it draws the name `Table` (before its
title, "Table: Results"), its `tableName` is `Table` and its `tableEnumeration` blank, and the
next table takes the number it would have taken. `number` is `true` when it isn't written, and may
be a reference to a boolean, which the number follows as it changes (ATTRIBUTES-1.2).

```yaml case
name: an unnumbered table is named Table, and the next table takes its number
doenetML: |
    <table name="a"><tabular><row><cell>1</cell></row></tabular></table>
    <table name="b" number="false"><tabular><row><cell>2</cell></row></tabular></table>
    <table name="c"><tabular><row><cell>3</cell></row></tabular></table>
    <p name="p">[$b.tableEnumeration]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿]" }
    references:
        - { ref: $a.tableName, value: Table 1 }
        - { ref: $b.tableName, value: Table }
        - { ref: $c.tableName, value: Table 2 }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "a table has no tableName or tableEnumeration property"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$b.tableEnumeration"'
            - "after the load: $a.tableName is"
            - "after the load: $b.tableName is"
            - "after the load: $c.tableName is"
```

```yaml case
name: number follows a boolean it references
principle: ATTRIBUTES-1.2
doenetML: <booleanInput name="bi"/><table name="t" number="$bi"><tabular><row><cell>1</cell></row></tabular></table>
expect:
    references:
        - { ref: $t.tableName, value: Table }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          references:
              - { ref: $t.tableName, value: Table 1 }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "a table has no tableName property"
        fails:
            - "after the load: $t.tableName is"
            - "after step 1 (setBoolean): $t.tableName is"
```

```yaml case
name: an unnumbered table draws Table, with a colon before a title, and the next table takes its number
doenetML: <table name="a" number="false"><title>A</title><p>a</p></table><table name="b" number="false"><p>b</p></table><table name="c"><p>c</p></table>
expect:
    renders:
        a: { heading: "Table: A" }
        b: { heading: Table }
        c: { heading: "Table 1" }
```

```yaml case
name: the name drawn follows a number that references a boolean
principle: ATTRIBUTES-1.2
doenetML: <booleanInput name="bi"/><table name="t" number="$bi"><title>X</title><p>1</p></table>
expect:
    renders:
        t: { heading: "Table: X" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          renders:
              t: { heading: "Table 1: X" }
```

### table.suppress-name: `suppressTableNameInTitle` draws the title without the name, and the table keeps its number

**Statement.** With `suppressTableNameInTitle`, a table draws its title alone, without its name,
and a table with no title draws nothing above its content. The table is still numbered: its
`tableName` and `tableEnumeration` are what they would be without it, and the next table's number
follows it.

```yaml case
name: a table with its name suppressed keeps its number
doenetML: |
    <table name="t" suppressTableNameInTitle><title>Data</title><tabular><row><cell>1</cell></row></tabular></table>
    <table name="u"><tabular><row><cell>2</cell></row></tabular></table>
expect:
    references:
        - { ref: $t.title, value: Data }
        - { ref: $t.tableName, value: Table 1 }
        - { ref: $u.tableName, value: Table 2 }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "a table has no tableName property"
        fails:
            - "after the load: $t.tableName is"
            - "after the load: $u.tableName is"
```

```yaml case
name: with its name suppressed, a table draws its title alone, or nothing, and the next table's number follows it
doenetML: |
    <table name="a" suppressTableNameInTitle><p>c</p></table>
    <table name="b" suppressTableNameInTitle><title>D</title><p>d</p></table>
    <table name="c"><p>e</p></table>
expect:
    renders:
        a: { heading: "", title: null }
        b: { heading: D, title: D }
        c: { heading: "Table 3" }
```

## Copies

### table.copies: a copy or extend of a table has the source's title and content, and a number of its own where it is drawn

**Statement.** A table written with `extend` or `copy`, and `$t` written as content, draw the
source's title and content (REFERENCES-1.2, REFERENCES-1.9, COPIES-1.1), and each is a table of
its own in the count: it takes the number of its own place (`table.number`), not the source's.

```yaml case
name: an extend, a copy and a reference of a table keep its title and take numbers of their own
doenetML: |
    <table name="t"><title>Data</title><tabular><row><cell>1</cell></row></tabular></table>
    <table name="u" extend="$t"/>
    <table name="w" copy="$t"/>
    $t
    <table name="v"><tabular><row><cell>2</cell></row></tabular></table>
expect:
    references:
        - { ref: $t.tableName, value: Table 1 }
        - { ref: $u.title, value: Data }
        - { ref: $u.tableName, value: Table 2 }
        - { ref: $w.title, value: Data }
        - { ref: $w.tableName, value: Table 3 }
        - { ref: $v.tableName, value: Table 5 }
expectedFailures:
    cells:
        ref: "#3001"
        reason: "a table has no tableName property, and an extend or a copy of one no title property"
        fails:
            - "after the load: $t.tableName is"
            - "after the load: $u.title is"
            - "after the load: $u.tableName is"
            - "after the load: $w.title is"
            - "after the load: $w.tableName is"
            - "after the load: $v.tableName is"
```

```yaml case
name: an extend and a copy draw the source's title under numbers of their own
doenetML: |
    <table name="t"><title>Data</title><p>x</p></table>
    <table name="u" extend="$t"/>
    <table name="w" copy="$t"/>
expect:
    renders:
        t: { heading: "Table 1: Data" }
        u: { heading: "Table 2: Data" }
        w: { heading: "Table 3: Data" }
```

```yaml case
name: an extend written before its source draws the number of its own place
doenetML: <table name="x" extend="$x0"/><table name="x0"><title>F</title><p>f</p></table>
expect:
    renders:
        x: { heading: "Table 1: F" }
        x0: { heading: "Table 2: F" }
```
