# `<term>`

What a `<term>` does: it marks its content as a term being defined, drawn as an `<alert>` is. This is a tag spec ([README](README.md)): each statement has an id from what it says, `term.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

How it is styled is the viewer's; the spec checks that its content is drawn, in its place.

## Content

### term.content: a `<term>` draws its content inline, in its place

**Statement.** A `<term>` draws what it holds, text, markup and values, inline where it is written.

```yaml case
name: its content is drawn in its place
doenetML: <p>An <term>inline <math>x</math></term> part.</p>
expect: { shows: An inline x part. }
```
