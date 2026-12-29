# `<pre>`

What a `<pre>` makes: a block of its content, its spaces and line breaks kept as written. This is a
tag spec ([README](README.md)): each statement has an id from what it says, and under it the cases
that check it, run on the JavaScript core and the cells core.

## The block

### pre.content: its content as a block, its spaces and line breaks as written

**Statement.** A pre shows its content as a block of its own, in a fixed-width font, with its
spaces, indentation and line breaks as written. What is written inside, text, markup, math or a
reference, shows there as it would elsewhere. An extend of it shows it again (REFERENCES-1.2). In a
`<p>`, which doesn't take a block, it is shown, with a warning at it (DIAGNOSTICS-2.1). No case
checks the spaces and line breaks, which `shows` reads alike, nor the font.

```yaml case
name: its content shows, a reference and math included, and an extend shows it again
doenetML: |
    <pre name="pr">  A world
        of dew <em>x</em> $n <m>x^2</m> <math>y+1</math></pre>
    <number name="n">3</number>
    <pre extend="$pr"/>
expect: { shows: "A world of dew x 3 x^2 y + 1 3 A world of dew x 3 x^2 y + 1" }
```

```yaml case
name: a pre in a p is shown, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: <p>a <pre>b</pre> c</p>
expect: { shows: "a b c", diagnostics: [{ level: warning, marks: <pre>b</pre> }] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "<pre>b</pre>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>a <pre>b</pre> c</p>"'
    cells:
        ref: "#5232"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<pre>b</pre>"'
```
