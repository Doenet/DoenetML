# `<ellipsis>`

What a `<ellipsis>` does: it draws an ellipsis, `…`. This is a tag spec ([README](README.md)): each statement has an id from what it says, `ellipsis.character`,
and under it the cases that check it, run on the JavaScript core and the cells core.

## Character

### ellipsis.character: a `<ellipsis/>` draws an ellipsis

**Statement.** A `<ellipsis/>` draws an ellipsis, `…`, where it is written.

```yaml case
name: it draws an ellipsis
doenetML: <p>a<ellipsis/>b</p>
expect: { shows: a…b }
```
