# `<em>`

What a `<em>` does: it emphasizes its content, drawn in italics. This is a tag spec
([README](README.md)): each statement has an id from what it says, `em.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

How it is styled is the viewer's; the spec checks that its content is drawn, in its place.

## Content

### em.content: a `<em>` draws its content inline, in its place

**Statement.** A `<em>` draws what it holds, text, markup and values, inline where it is written.

```yaml case
name: its content is drawn in its place
doenetML: <p>An <em>inline <math>x</math></em> part.</p>
expect: { shows: An inline x part. }
```
