# `<alert>`

What a `<alert>` does: it alerts the reader to its content, drawn in bold. This is a tag spec ([README](README.md)): each statement has an id from what it says, `alert.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

How it is styled is the viewer's; the spec checks that its content is drawn, in its place.

## Content

### alert.content: a `<alert>` draws its content inline, in its place

**Statement.** A `<alert>` draws what it holds, text, markup and values, inline where it is written.

```yaml case
name: its content is drawn in its place
doenetML: <p>An <alert>inline <math>x</math></alert> part.</p>
expect: { shows: An inline x part. }
```
