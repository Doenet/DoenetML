# `<c>`

What a `<c>` does: it marks its content as code, drawn in a fixed-width font. This is a tag spec
([README](README.md)): each statement has an id from what it says, `c.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

How it is styled is the viewer's; the spec checks that its content is drawn, in its place.

## Content

### c.content: a `<c>` draws its content inline, in its place

**Statement.** A `<c>` draws what it holds, text, markup and values, inline where it is written.

```yaml case
name: its content is drawn in its place
doenetML: <p>An <c>inline <math>x</math></c> part.</p>
expect: { shows: An inline x part. }
```
