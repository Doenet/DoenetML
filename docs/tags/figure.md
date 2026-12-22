# `<figure>`

What a `<figure>` does: it draws its content with a caption, named "Figure" and its number.
This is a tag spec ([README](README.md)): each statement has an id from what it says,
`figure.caption`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` is what the document shows, a figure's content
and then its caption.

## Caption

### figure.caption: figures are numbered in order, and the caption follows the content

**Statement.** The figures of a document are numbered 1, 2, 3, … in the order shown, apart from the
sections. A figure draws its content, then its caption: "Figure 1: " and its `<caption>`, or "Figure
2" when it has none.

```yaml case
name: a figure draws its content and then its caption
doenetML: <figure><p>content</p><caption>Cap</caption></figure><figure><p>x</p></figure>
expect: { shows: "content Figure 1: Cap x Figure 2" }
```
