# `<image>`

What an `<image>` does outside a graph: it draws its `source` at one of five sizes, with its short
description. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`image.size`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: an image shows nothing in `shows`. What it draws is read
with `renders` (`docs/tags/README.md`): its `width`, the CSS length it is drawn at, its `source`, its
`shortDescription`, and its `description` (`description.md`).

## Size

### image.size: an image is drawn at one of five sizes

**Statement.** An image is drawn at one of five sizes: `tiny` (70px), `small` (255px), `medium`
(425px, the default), `large` (595px) and `full` (850px). `size` names one; `width`, as a length or
a percentage of the full width, is drawn at the size nearest it.

```yaml case
name: an image is drawn at a named size, or at the size nearest its width
doenetML: |
    <image name="d" source="a.png"><shortDescription>d</shortDescription></image>
    <image name="t" source="a.png" size="tiny"><shortDescription>t</shortDescription></image>
    <image name="l" source="a.png" size="large"><shortDescription>l</shortDescription></image>
    <image name="w" source="b.png" width="200px"><shortDescription>w</shortDescription></image>
    <image name="p" source="b.png" width="90%"><shortDescription>p</shortDescription></image>
expect:
    renders:
        d: { width: 425px, source: a.png, shortDescription: d }
        t: { width: 70px }
        l: { width: 595px }
        w: { width: 255px, source: b.png }
        p: { width: 850px }
```

## Description

### image.description: an image is described by its `<description>`

**Statement.** An image is drawn with its `<shortDescription>` as its alternative text and with
the `<description>` written in it as its long description, which isn't drawn with the content
around the image (`description.md`).

```yaml case
name: a description written in an image describes it
doenetML: <image name="i" source="a.png"><shortDescription>d</shortDescription><description><p>Long</p></description></image>
expect:
    shows: ""
    renders:
        i: { description: Long, shortDescription: d }
expectedFailures:
    cells:
        ref: "#4134"
        reason: "no description is sent for the image"
        fails:
            - "after the load: renders i: description"
```
