# `<hr>`

What an `<hr>` does: it draws a horizontal rule between blocks. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript core and
the cells core. How thick the rule is, and its color, are the viewer's.

### hr.rule: a rule across the page, where it is written, with no text

**Statement.** An `<hr>` is a block: it is written between paragraphs and other blocks, in the document or in what holds
blocks. It has no text, so `shows` gives nothing for it, and it takes no content: what is written in it isn't
drawn, with a warning at it, or at the `<hr>` for loose text (DIAGNOSTICS-2.1). A `<setup>` in it, which shows nothing anywhere
(PLACEMENT-1.4), has no warning, and an error in it is one as anywhere, with its box (DIAGNOSTICS-1.2). In a `<p>`, which holds
only what is drawn within its lines, it is a misplaced child: it is drawn where it is, with a warning at it. In a
`<sideBySide>` it is a panel, as any block is (`sideBySide.panels`).
`$h`, an extend and a copy draw the rule again.

```yaml case
name: a rule between paragraphs, in a section and hidden, adds no text and has no diagnostic
doenetML: <p>a</p><hr/><p>b</p><section><title>S</title><p>c</p><hr/><p>d</p></section><hr hide/><p>e</p>
expect: { shows: a b S c d e }
```

```yaml case
name: what is written in it isn't drawn, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: <hr><p>x</p></hr><p>c</p>
expect: { shows: c, diagnostics: [{ level: warning, marks: <p>x</p> }] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the hr"
        fails:
            - 'after the load: no warning at "<p>x</p>"'
            - 'after the load: unexpected warning doenet-w0107 at "<hr><p>x</p></hr>"'
    cells:
        ref: "#5232"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<p>x</p>"'
```

```yaml case
name: a rule in a paragraph is a warning at the rule
principle: DIAGNOSTICS-2.1
doenetML: <p>a<hr/>b</p>
expect: { shows: ab, diagnostics: [{ level: warning, marks: <hr/> }] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "<hr/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>a<hr/>b</p>"'
    cells:
        ref: "#5232"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<hr/>"'
```

```yaml case
name: loose text written in it isn't drawn, with a warning at the rule
principle: DIAGNOSTICS-2.1
doenetML: <hr>text</hr><p>c</p>
expect: { shows: c, diagnostics: [{ level: warning, marks: <hr>text</hr> }] }
expectedFailures:
    cells:
        ref: "#5232"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<hr>text</hr>"'
```

```yaml case
name: an unknown tag written in it is an error at that tag, with its box
principle: [DIAGNOSTICS-1.2, DIAGNOSTICS-2.1]
doenetML: <hr><foo/></hr><p>c</p>
expect: { shows: ⟦⟧ c, diagnostics: [{ level: error, marks: <foo/> }] }
expectedFailures:
    cells:
        ref: "#5758"
        reason: "no error, and no box"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<foo/>"'
```

```yaml case
name: a setup written in it shows nothing, with no warning
principle: PLACEMENT-1.4
doenetML: <hr><setup><p>x</p></setup></hr><p>c</p>
expect: { shows: c }
```

```yaml case
name: a rule in a side by side is a panel
principle: sideBySide.panels
doenetML: <sideBySide name="s"><p>a</p><hr/><p>b</p></sideBySide><sideBySide name="t"><stack><p>c</p><hr/></stack><p>d</p></sideBySide>
expect:
    shows: a b c d
    renders: { s: { widths: [33.333333333333336, 33.333333333333336, 33.333333333333336] }, t: { widths: [50, 50] } }
```

```yaml case
name: a reference to a rule, an extend and a copy have no diagnostic, and show no text
principle: REFERENCES-1.2
doenetML: <hr name="h"/><p>a</p>$h<p>b</p><hr extend="$h"/><hr copy="$h"/><p>c</p>
expect: { shows: a b c }
expectedFailures:
    cells:
        ref: "#5759"
        reason: "a bare reference to a rule is an error"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-uncopyable-type at "$h"'
```
