# `<li>`

What an `<li>` does: it is an item of the `<ol>` or `<ul>` it is in, drawing its content, and its
`text` is that content's text. This is a tag spec ([README](README.md)): each statement has an id
from what it says, `li.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

Its marker is its list's (`ol.marker`, `ul.marker`). What a container's text is, with what is
hidden in it, is stated by INHERITANCE-1.12, and checked there.

## Content

### li.content: a list item draws its content, and its `text` is that content's text

**Statement.** An `<li>` draws what it holds: text, markup, values, and other lists, nested.
`$item.text` is the text of what it draws, its markup and values included.

```yaml case
name: an item draws its content, a nested list included
doenetML: <ol><li>a <em>b</em> <math>x+1</math><ul><li>c</li></ul></li></ol>
expect: { shows: a b x + 1 c }
```

```yaml case
name: an item's text is its content's text
doenetML: <ol><li name="i">a <em>b</em> <number>3</number></li></ol><p>[$i.text]</p>
expect: { shows: "a b 3 [a b 3]" }
expectedFailures:
    cells:
        ref: "#3837"
        reason: "an <li> has no text property: an error at the reference"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$i.text"'
```
