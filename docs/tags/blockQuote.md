# `<blockQuote>`

What a `<blockQuote>` does: it draws its content as a quotation set off from the text around it.
This is a tag spec ([README](README.md)): each statement has an id from what it says,
`blockQuote.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

## Content

### blockQuote.content: a block quote draws its content in order

**Statement.** A `<blockQuote>` draws what it holds, paragraphs and inline content, in order, the
spaces between inline children kept.

```yaml case
name: a block quote draws its content
doenetML: <blockQuote><p>quoted <em>words</em></p><p>more</p></blockQuote>
expect: { shows: quoted words more }
```

```yaml case
name: a block quote keeps the spaces between its children
doenetML: <blockQuote><text>hello</text> <text>there</text></blockQuote>
expect: { shows: hello there }
```
