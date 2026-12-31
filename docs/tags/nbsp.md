# `<nbsp>`

What an `<nbsp>` does: it draws a space the line doesn't break at. This is a tag spec
([README](README.md)): each statement has an id from what it says, `nbsp.character`,
and under it the cases that check it, run on the JavaScript core and the cells core.

## Character

### nbsp.character: an `<nbsp/>` draws a no-break space

**Statement.** An `<nbsp/>` draws a no-break space where it is written, which keeps the words
around it on one line.

```yaml case
name: it draws a no-break space
doenetML: <p name="p">a<nbsp/>b</p><p>[$p.text]</p>
expect: { shows: "a\u00a0b [a\u00a0b]" }
```
