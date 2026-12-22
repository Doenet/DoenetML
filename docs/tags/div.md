# `<div>`

What a `<div>` does: it draws its content as a block, and is no section: it has no heading and no
number. This is a tag spec ([README](README.md)): each statement has an id from what it says, `div.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

That a `<div>` doesn't interrupt the numbering of the sections and blocks around it is
PROPERTIES-2.2's, and checked there.

## Content

### div.content: a div draws its content as a block

**Statement.** A `<div>` draws what it holds, paragraphs, lists and other blocks, in order, with no
heading of its own.

```yaml case
name: a div draws its content
doenetML: <div><p>in div</p><ul><li>item</li></ul></div><p>after</p>
expect: { shows: in div item after }
```
