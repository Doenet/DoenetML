# `<document>`

What a `<document>` does, the tag around everything a document holds, written or not: its title,
and the credit it holds. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `document.title`, and under it the cases that check it, run on the JavaScript core
and the cells core.

What a document shares with other tags is stated by the principles, and checked there; a statement
here names the principle:

- the last of several `<title>`s is the title (REFERENCES-1.7);
- which words of a style follow the language (INHERITANCE-1.14);
- the document's credit is the weighted mean of what it holds, and a part with nothing to weigh
  carries no weight (ANSWERS-1.5).

A result reads as the principle cases do: `shows` is what the document shows, where an answer shows
as `[answer]`.

## Title

### document.title: a document's title is its `<title>`, shown first

**Statement.** A `<document>`'s `<title>` child is its title, shown at its top, before its content;
`$d.title` is its text. A document with no `<title>` has none.

```yaml case
name: the title shows first, and the title property reads it
doenetML: <document name="d"><title>Games of chance</title><p>[$d.title]</p></document>
expect: { shows: "Games of chance [Games of chance]" }
```

```yaml case
name: a document with no title has none
doenetML: <document name="d"><p>[$d.title]</p></document>
expect: { shows: "[]" }
```

## Language

### document.language: the words written for the author are in the document's `lang`, else the page's language

**Statement.** The words the core writes itself, such as "Section", "Table", "Check Work" and a
boolean's `text`, are in the language of the document they are in. That is the document's `lang`, a
language tag; for a document with no `lang`, or a blank one, it is the language of the document
around it, and for the outermost one the language the page gives, or English. A regional tag is
served by its language where it has no words of its own (`es-MX` by Spanish, `zh-TW` by Traditional
Chinese), and a language with no words by English. `$d.locale` is the
language, its tag in the usual case (`es-MX` for `lang="ES-mx"`). What the author writes stays as
written, a label that is the English default too. A few words are the same in every language, and the
tag's spec says so: a boolean where it is shown (boolean.text), an atom's `groupName` (atom.properties).

```yaml case
name: a document's language is its lang, else the page's
locale: es-MX
doenetML: <document name="d"><p name="p">$d.locale</p></document>
expect: { shows: es-MX }
steps:
    - { do: load, doenetML: '<document name="d" lang="fr"><p name="p">$d.locale</p></document>', expect: { shows: fr } }
    - { do: load, doenetML: '<document name="d" lang="  "><p name="p">$d.locale</p></document>', expect: { shows: es-MX } }
    - { do: reload, expect: { shows: es-MX } }
```

```yaml case
name: with no language given it is English, and a tag is written in the usual case
doenetML: <document name="d"><p>$d.locale</p></document>
expect: { shows: en }
steps:
    - { do: load, doenetML: '<document name="d" lang="ES-mx"><p>$d.locale</p></document>', expect: { shows: es-MX } }
```

```yaml case
name: a document in a document has its own language, or that of the one around it, and so has what is in it
doenetML: |
    <document name="d" lang="es" sectionWideCheckWork><answer name="a">1</answer><document name="i" lang="de" sectionWideCheckWork><answer name="b">1</answer></document><document name="j"/><document name="k" lang=""/>
    <p name="p">$d.locale|$i.locale|$j.locale|$k.locale</p><p name="q">$d.submitLabel|$a.submitLabel|$i.submitLabel|$b.submitLabel</p></document>
expect: { showsOf: [{ name: p, shows: es|de|es|es }, { name: q, shows: Revisar|Revisar|Prüfen|Prüfen }] }
expectedFailures:
    cells:
        ref: "#5574"
        reason: "the inner document is refused, and one with no lang has no locale"
        fails:
            - 'p shows'
            - 'q shows'
            - 'unexpected error cells-unsupported at "<document name=\"i\" lang=\"de\" sectionWideCheckWork><answer name=\"b\">1</answer></document>"'
            - 'unexpected error doenet-e0106 at "$j.locale"'
            - 'unexpected error doenet-e0106 at "$k.locale"'
            - 'unexpected error doenet-e0104 at "$b.submitLabel"'
```

### document.marked-language: a document in another language than what is around it is marked as in that language

**Statement.** What a document draws is marked as in the document's language, so that a screen reader reads it in that
language (no case reads the mark of the outermost document). A document in a document
whose language isn't the one around it is marked with its own; one in the same language, whether it writes it, in any case of letters, or not, isn't marked again.

```yaml case
name: a document in a document is marked when its language isn't the one around it
locale: es-MX
doenetML: |
    <document name="d" lang="fr"><document name="a"/><document name="b" lang="de"/><document name="c" lang="FR"/><document name="e" lang="de"><document name="f"/><document name="g" lang="fr"/></document></document>
expect: { renders: { d: { markedLang: null }, a: { markedLang: null }, b: { markedLang: de }, c: { markedLang: null }, e: { markedLang: de }, f: { markedLang: null }, g: { markedLang: fr } } }
steps:
    - do: load
      doenetML: '<document name="d"><document name="a" lang="es-MX"/><document name="b" lang="fr"/></document>'
      expect: { renders: { d: { markedLang: null }, a: { markedLang: null }, b: { markedLang: fr } } }
expectedFailures:
    cells:
        ref: "#5574"
        reason: "a document in a document with a lang is refused, and one with none is drawn as a span"
        fails:
            - 'after the load: renders d: markedLang'
            - 'after the load: renders a: a <span> has no markedLang'
            - 'after the load: renders b: an error has no markedLang'
            - 'after the load: renders c: a <span> has no markedLang'
            - 'after the load: renders e: an error has no markedLang'
            - 'after the load: renders f: it does not resolve (notFound)'
            - 'after the load: renders g: it does not resolve (notFound)'
            - 'after the load: unexpected error cells-unsupported at "<document name=\"b\" lang=\"de\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<document name=\"e\" lang=\"de\"><document name=\"f\"/><document name=\"g\" lang=\"fr\"/></document>"'
            - 'after step 1 (load): renders d: markedLang'
            - 'after step 1 (load): renders a: an error has no markedLang'
            - 'after step 1 (load): renders b: an error has no markedLang'
            - 'after step 1 (load): unexpected error cells-unsupported at "<document name=\"a\" lang=\"es-MX\"/>"'
            - 'after step 1 (load): unexpected error cells-unsupported at "<document name=\"b\" lang=\"fr\"/>"'
```

```yaml case
name: a document in a document that writes English, in one with no language, isn't marked
doenetML: <document name="d"><document name="a" lang="en"/></document>
expect: { renders: { a: { markedLang: null } } }
expectedFailures:
    cells:
        ref: "#5574"
        reason: "it is refused"
        fails:
            - 'after the load: renders a: an error has no markedLang'
            - 'after the load: unexpected error cells-unsupported at "<document name=\"a\" lang=\"en\"/>"'
```

## Credit

### document.credit: a document holds the weighted credit of what is in it

**Statement.** A document's `creditAchieved` is the weighted mean of the credit of the answers and
problems in it, as last submitted (ANSWERS-1.5). A document with nothing to weigh has credit 1.

```yaml case
name: the document's credit follows its answers
doenetML: <document name="d"><answer name="a"><mathInput name="mi"/><award>x</award></answer><answer name="b"><mathInput name="mj"/><award>y</award></answer><p>[$d.creditAchieved]</p></document>
expect: { shows: "[answer] [answer] [0]" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "[answer] [answer] [0]" } }
    - { do: submit, name: a, expect: { shows: "[answer] [answer] [0.5]" } }
```

```yaml case
name: a document with nothing to weigh has credit 1
doenetML: <document name="d"><p>[$d.creditAchieved]</p></document>
expect: { shows: "[1]" }
```

```yaml case
name: a problem of weight 0 counts for nothing in the document, beside answers and problems that weigh
doenetML: |
    <document name="d"><answer name="x">1</answer><answer weight="0">1</answer><problem><answer name="y">1</answer></problem><problem name="p0" weight="0"><answer name="b">1</answer></problem><problem><answer>1</answer></problem>
    <p name="p">$d.creditAchieved $p0.creditAchieved</p></document>
expect: { showsOf: [{ name: p, shows: "0 0" }] }
steps:
    - { do: typeMath, name: b, value: "1", expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "0 1" }] } }
    - { do: typeMath, name: x, value: "1", expect: {} }
    - { do: submit, name: x, expect: { showsOf: [{ name: p, shows: "0.333 1" }] } }
    - { do: typeMath, name: y, value: "1", expect: {} }
    - { do: submit, name: y, expect: { showsOf: [{ name: p, shows: "0.667 1" }] } }
```

```yaml case
name: the document's credit follows an answer beside a group and a setup its award reads from
doenetML: |
    <document name="d"><setup><math name="m1">x</math></setup><group><math name="m2">$m1</math></group><answer name="a"><award>$m2</award></answer><p name="p">$d.creditAchieved</p></document>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: typeMath, name: a, value: x, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1" }] } }
```

## Content

### document.short-description: a document takes no `<shortDescription>`

**Statement.** A `<shortDescription>` describes an input, a graph, an image and the like, written
in it. One written directly in a `<document>` is a child the document doesn't take: it is dropped,
with a warning at the `<shortDescription>` (DIAGNOSTICS-2.1).

```yaml case
name: a short description directly in a document is dropped, with a warning
doenetML: <document><title>T</title><shortDescription>Short</shortDescription><p>b</p></document>
expect:
    shows: T b
    diagnostics:
        - { level: warning, marks: <shortDescription>Short</shortDescription> }
expectedFailures:
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<shortDescription>Short</shortDescription>"'
            - 'after the load: unexpected warning doenet-w0107 at "<document><title>T</title><shortDescription>Short</shortDescription><p>b</p></document>"'
```
