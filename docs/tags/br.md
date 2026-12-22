# `<br>`

What a `<br>` does: it breaks the line. This is a tag spec ([README](README.md)): each statement has
an id from what it says, `br.line-break`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` is what the document shows, where a line break
compares as a space does, so a case reads that the text on both sides is drawn.

## Line break

### br.line-break: a `<br/>` breaks the line where it is written

**Statement.** A `<br/>` ends the line where it is written; what follows is drawn on the next line,
in the same paragraph. The cases check that the text on both sides is drawn; where the line breaks
isn't read by `shows`, which compares a line break as a space.

```yaml case
name: the text on both sides of a line break is drawn
doenetML: <p>first<br/>second</p>
expect: { shows: first second }
```
