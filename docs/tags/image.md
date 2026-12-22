# `<image>`

What an `<image>` does outside a graph: it draws its `source` at one of five sizes, with its short
description, and names its license. This is a tag spec ([README](README.md)): each statement has an
id from what it says, `image.size` or `image.license`, and under it the cases that check it, run on
the JavaScript core and the cells core.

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

## License

### image.license: `licenseCodes` gives an image's license names and links

**Statement.** `licenseCodes` names an image's licenses by code, one or more, read without case
(ATTRIBUTES-1.1). From each code, `$i.licenseNames` is the license's name and `$i.licenseUrls` the
link to its deed: `CC-BY` is "Creative Commons Attribution", `CC0` is "CC0 1.0 Public Domain
Dedication". A versioned license links to its version 4.0, or to the version `licenseVersion` names;
what a `licenseVersion` that isn't a version does is open. A code that isn't a license code is an
error at `licenseCodes`, and the image is made as if the attribute weren't written.

What `$i.licenseCodes` reads back as (JavaScript lowercases it) and the credit sentence the viewer
draws in the image's description are open: the sentence needs a `renders` field.

```yaml case
name: CC-BY and CC0 give their names and links
doenetML: |
    <image name="i" source="a.png" licenseCodes="CC-BY"><shortDescription>d</shortDescription></image>
    <image name="j" source="a.png" licenseCodes="CC0"><shortDescription>d</shortDescription></image>
    <p>[$i.licenseNames] [$i.licenseUrls]</p>
    <p>[$j.licenseNames] [$j.licenseUrls]</p>
expect:
    shows: "[Creative Commons Attribution] [https://creativecommons.org/licenses/by/4.0/] [CC0 1.0 Public Domain Dedication] [https://creativecommons.org/publicdomain/zero/1.0/]"
expectedFailures:
    cells:
        ref: "#3002"
        reason: "licenseCodes is refused and an image has no license properties: an error at each"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<image name=\"i\" source=\"a.png\" licenseCodes=\"CC-BY\"><shortDescription>d</shortDescription></image>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<image name=\"j\" source=\"a.png\" licenseCodes=\"CC0\"><shortDescription>d</shortDescription></image>"'
            - 'after the load: unexpected error cells-unknown-prop at "$i.licenseNames"'
            - 'after the load: unexpected error cells-unknown-prop at "$i.licenseUrls"'
            - 'after the load: unexpected error cells-unknown-prop at "$j.licenseNames"'
            - 'after the load: unexpected error cells-unknown-prop at "$j.licenseUrls"'
```

```yaml case
name: a code is read without case, and licenseVersion picks the version linked
doenetML: |
    <image name="i" source="a.png" licenseCodes="cc-By" licenseVersion="3.0"><shortDescription>d</shortDescription></image>
    <p>[$i.licenseNames] [$i.licenseUrls]</p>
expect:
    shows: "[Creative Commons Attribution] [https://creativecommons.org/licenses/by/3.0/]"
expectedFailures:
    cells:
        ref: "#3002"
        reason: "licenseCodes and licenseVersion are refused and an image has no license properties"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<image name=\"i\" source=\"a.png\" licenseCodes=\"cc-By\" licenseVersion=\"3.0\"><shortDescription>d</shortDescription></image>"'
            - 'after the load: unexpected error cells-unknown-prop at "$i.licenseNames"'
            - 'after the load: unexpected error cells-unknown-prop at "$i.licenseUrls"'
```

```yaml case
name: a code that isn't a license code is an error, and the image has no license
doenetML: |
    <image name="i" source="a.png" licenseCodes="CC-BY bogus"><shortDescription>d</shortDescription></image>
    <p>[$i.licenseNames]</p>
expect:
    shows: "[]"
    diagnostics:
        - { level: error, marks: licenseCodes="CC-BY bogus" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "only bogus is dropped, with an info, and CC-BY is kept"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "licenseCodes=\"CC-BY bogus\""'
            - "after the load: unexpected info doenet-i0021"
    cells:
        ref: "#3002"
        reason: "licenseCodes is refused for any value, with the error at the image, and an image has no license properties"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "licenseCodes=\"CC-BY bogus\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "<image name=\"i\" source=\"a.png\" licenseCodes=\"CC-BY bogus\"><shortDescription>d</shortDescription></image>"'
            - 'after the load: unexpected error cells-unknown-prop at "$i.licenseNames"'
```
