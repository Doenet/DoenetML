# `<hr>`

What an `<hr>` does: it draws a horizontal rule between blocks. This is a tag spec ([README](README.md)): each
statement has an id from what it says, and under it the cases that check it, run on the JavaScript core and
the cells core. How thick the rule is, and its color, are the viewer's.

### hr.rule: a rule across the page, where it is written, with no text

**Statement.** An `<hr>` is a block: it is written between paragraphs and other blocks, in the document or in what holds
blocks. It has no text, so `shows` gives nothing for it, and it takes no content: what is written in it isn't
drawn, with a warning at it (DIAGNOSTICS-2.1). In a `<p>`, which holds no blocks, it is a misplaced child,
with a warning at it.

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
