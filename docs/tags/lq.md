# `<lq>`

What an `<lq>`, an `<rq>`, an `<lsq>` and an `<rsq>` do: each draws one curly quotation mark, for a
quotation that a `<q>` or an `<sq>` can't hold, such as one that opens in one paragraph and closes in
another. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`lq.characters`, and under it the cases that check it, run on the JavaScript core and the cells core.

## Characters

### lq.characters: `<lq/>`, `<rq/>`, `<lsq/>` and `<rsq/>` draw “, ”, ‘ and ’

**Statement.** Each draws its mark where it is written: `<lq/>` a left double quote, `<rq/>` a right
double quote, `<lsq/>` a left single quote and `<rsq/>` a right single quote. The mark is in the text
of what holds it.

```yaml case
name: each draws its mark
doenetML: <p name="p"><rq/>a<lq/>b<rsq/>c<lsq/></p><p>[$p.text]</p>
expect: { shows: "”a“b’c‘ [”a“b’c‘]" }
```
