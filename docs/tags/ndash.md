# `<ndash>`

What a `<ndash>` does: it draws an en dash, `–`. This is a tag spec ([README](README.md)): each statement has an id from what it says, `ndash.character`,
and under it the cases that check it, run on the JavaScript core and the cells core.

## Character

### ndash.character: a `<ndash/>` draws an en dash

**Statement.** A `<ndash/>` draws an en dash, `–`, where it is written.

```yaml case
name: it draws an en dash
doenetML: <p>a<ndash/>b</p>
expect: { shows: a–b }
```
