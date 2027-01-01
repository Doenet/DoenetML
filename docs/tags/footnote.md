# `<footnote>`

What a `<footnote>` does: it draws a numbered marker, `[1]`, where it is written, and shows its text
when the reader asks for it. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `footnote.marker`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` is what the document shows, where a footnote
shows as its marker.

## Marker

### footnote.marker: footnotes are numbered in order, and a footnote's `text` is its content

**Statement.** The footnotes of a document are numbered 1, 2, 3, … in the order written, each
drawn as its number in brackets, `[1]`, where it is written; its content is shown when the reader
asks for it, which no step does yet, so no case checks it. `$f.text` is its content's text, which
is no part of the text of what it is written in (`$p.text`, a choice's text): it is a note on that, not
in it. A
footnote in a `<setup>` takes no number (PROPERTIES-2.4).

```yaml case
name: footnotes are numbered in order, and drawn as their markers
doenetML: <p>Text<footnote>Note one</footnote> more<footnote>Note two</footnote>.</p>
expect: { shows: "Text[1] more[2]." }
```

```yaml case
name: a footnote's text is its content
doenetML: <p>Text<footnote name="f">Note one</footnote>.</p><p>[$f.text]</p>
expect: { shows: "Text[1]. [Note one]" }
```

```yaml case
name: a footnote's text is no part of the text of a paragraph, a list item or an emphasis it is written in
doenetML: |
    <p name="q">Text<footnote>Note one</footnote>.</p><ol><li name="l">one<footnote>N</footnote></li></ol><p><em name="e">x<footnote>N</footnote></em></p>
    <p name="p">$q.text|$l.text|$e.text</p>
expect: { showsOf: [{ name: p, shows: "Text.|one|x" }] }
expectedFailures:
    cells:
        ref: "#5973"
        reason: "the footnote's text is counted in a paragraph and a list item, and the emphasis has no text"
        fails:
            - 'after the load: p shows'
    js:
        ref: "#5973"
        reason: "the footnote's text is counted"
        fails:
            - 'after the load: p shows'
```
