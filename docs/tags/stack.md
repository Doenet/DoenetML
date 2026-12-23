# `<stack>`

What a `<stack>` does: it draws its children one above another, as one panel of a `<sideBySide>`
or on its own. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`stack.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

## Content

### stack.content: a stack draws its children in order, one above another

**Statement.** A `<stack>` draws what it holds, in order, one above the other: block components
and anything else, such as an `<answer>`, an input, a `<math>` or loose text. In a `<sideBySide>`
it is one panel, so what a `<sideBySide>` doesn't take directly goes in a `<stack>`
(`sideBySide.panels`).

```yaml case
name: a stack in a side by side is one panel
doenetML: <sideBySide name="s"><stack><p>top</p><p>bottom</p></stack><p>right</p></sideBySide>
expect:
    shows: top bottom right
    renders:
        s: { widths: [50, 50] }
```
