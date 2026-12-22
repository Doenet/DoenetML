# `<q>`

What a `<q>` does: it draws its content in double quotation marks. This is a tag spec ([README](README.md)): each statement has an id from what it says, `q.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

## Content

### q.content: a `<q>` draws its content between curly double quotes

**Statement.** A `<q>` draws what it holds inline, between “ and ”.

```yaml case
name: its content is drawn between curly quotes
doenetML: <p>She said <q>hello <em>there</em></q>.</p>
expect: { shows: She said “hello there”. }
```
