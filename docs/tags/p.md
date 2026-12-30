# `<p>`

What a `<p>` does: it draws its content as a paragraph, and its `text` is that content's text.
This is a tag spec ([README](README.md)): each statement has an id from what it says, `p.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

What a container's text is, with what is hidden in it, is stated by INHERITANCE-1.12, and checked
there; a child written in a `<p>` where it can't be is a warning (DIAGNOSTICS-2.1).

## Content

### p.content: a paragraph draws its content, and its `text` is that content's text

**Statement.** A `<p>` draws what it holds, in order: text, inline markup, values, inputs, and a
list. `$p.text` is the text of what it draws, where a line break (`<br/>`) is a space.

```yaml case
name: a paragraph draws its content in order
doenetML: <p>One <em>two</em> <math>3</math> <text>four</text> <mathInput/> <ul><li>six</li></ul></p><p>Five</p>
expect: { shows: "One two 3 four [] six Five" }
```

```yaml case
name: a paragraph's text is its content's text
doenetML: <p name="p1">Hello <em>there</em></p><p>[$p1.text]</p>
expect: { shows: "Hello there [Hello there]" }
```

```yaml case
name: a paragraph's text includes the text of a math in it
doenetML: "<p name=\"p\">math in paragraph: <math simplify>x+x</math></p>"
expect:
    shows: "math in paragraph: 2 x"
    references:
        - { ref: $p.text, value: "math in paragraph: 2 x" }
```

```yaml case
name: a space written between two tags is kept in a paragraph's text
doenetML: <p name="p"><text>Hello</text> <math>x</math></p>
expect:
    shows: Hello x
    references:
        - { ref: $p.text, value: Hello x }
```

```yaml case
name: a line break in a paragraph is a space in its text
doenetML: <p name="a">Hello<br/>there</p><p name="p">$a.text</p>
expect: { showsOf: [{ name: p, shows: Hello there }] }
expectedFailures:
    cells:
        ref: "#3837"
        reason: "the text isn't known, with a warning"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"a\">Hello<br/>there</p>"'
```
