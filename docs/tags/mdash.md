# `<mdash>`

What a `<mdash>` does: it draws an em dash, `—`. This is a tag spec ([README](README.md)): each statement has an id from what it says, `mdash.character`,
and under it the cases that check it, run on the JavaScript core and the cells core.

## Character

### mdash.character: a `<mdash/>` draws an em dash

**Statement.** A `<mdash/>` draws an em dash, `—`, where it is written.

```yaml case
name: it draws an em dash
doenetML: <p>a<mdash/>b</p>
expect: { shows: a—b }
```
