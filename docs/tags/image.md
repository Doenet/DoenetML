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
a percentage of the full width, is drawn at the size nearest it, and one over `100%` is an error at
the attribute, read as not written (DIAGNOSTICS-2.8). A width with no unit is in pixels, and one
halfway between two sizes is drawn at the smaller, as a graph's is (graph.size). `$i.width` is the
width it is drawn at, as a graph's is: `255px`. A reader can't change either through an input bound
to it: the change is refused, as for a graph (ATTRIBUTES-2.1).

```yaml case
name: an image's width and size aren't changed through an input
principle: ATTRIBUTES-2.1
doenetML: |
    <image name="i" width="255px" source="https://example.com/a.png" decorative/>
    <textInput name="w" bindValueTo="$i.width"/><textInput name="z" bindValueTo="$i.size"/>
expect: { showsOf: [{ name: w, shows: "[255px]" }, { name: z, shows: "[small]" }], renders: { i: { width: 255px } } }
steps:
    - { do: typeText, name: w, value: 595px, expect: { showsOf: [{ name: w, shows: "[255px]" }, { name: z, shows: "[small]" }], renders: { i: { width: 255px } } } }
    - { do: typeText, name: z, value: large, expect: { showsOf: [{ name: w, shows: "[255px]" }, { name: z, shows: "[small]" }], renders: { i: { width: 255px } } } }
expectedFailures:
    js:
        ref: "#4057"
        reason: "a text input doesn't take the width, and the image takes the reader's size"
        fails:
            - 'after the load: w shows'
            - 'after the load: unexpected warning doenet-w0106'
            - 'after step 1 (typeText)'
            - 'after step 2 (typeText)'
    cells:
        ref: "#4057"
        reason: "the width is a number, which a text input doesn't take"
        fails:
            - 'after the load: w shows'
            - 'after the load: unexpected error cells-value-does-not-fit'
            - 'after step 1 (typeText): Error: the cells bridge has no renderer action _error.updateImmediateValue that the core API'
```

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

```yaml case
name: a width that can't be read is an error at it, and the image is drawn at the default, or on an extend at its source's
principle: DIAGNOSTICS-2.8
doenetML: |
    <image name="i" source="a.png" width="255px"><shortDescription>s</shortDescription></image>
    <image name="i1" source="a.png" width="wide"><shortDescription>s</shortDescription></image>
    <image name="i2" source="a.png" width="-20px"><shortDescription>s</shortDescription></image>
    <image name="i3" extend="$i" width="900 furlongs"/>
expect:
    renders:
        i1: { width: 425px }
        i2: { width: 425px }
        i3: { width: 255px }
    diagnostics:
        - { level: error, marks: width="wide" }
        - { level: error, marks: width="-20px" }
        - { level: error, marks: width="900 furlongs" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "a warning at each, not an error"
        fails:
            - 'after the load: no error at "width=\"wide\""'
            - 'after the load: no error at "width=\"-20px\""'
            - 'after the load: no error at "width=\"900 furlongs\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"900 furlongs\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"wide\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"-20px\""'
    cells:
        ref: "#5092"
        reason: "a negative width and one with an unknown unit are read as pixels, neither with a diagnostic"
        fails:
            - 'after the load: renders i2: width'
            - 'after the load: renders i3: width'
            - 'after the load: no error at "width=\"-20px\""'
            - 'after the load: no error at "width=\"900 furlongs\""'
```

```yaml case
name: a width over 100% is an error at it, read as not written
principle: DIAGNOSTICS-2.8
doenetML: <image name="i" source="a.png" width="150%"><shortDescription>s</shortDescription></image>
expect:
    renders: { i: { width: 425px } }
    diagnostics: [{ level: error, marks: 'width="150%"' }]
expectedFailures:
    js:
        ref: "#5234"
        reason: "read as 100%, with a warning"
        fails:
            - "after the load: renders i: width"
            - 'after the load: no error at "width=\"150%\""'
            - 'after the load: unexpected warning doenet-w0220 at "width=\"150%\""'
```

```yaml case
name: a width with no unit is in pixels, and one halfway between two sizes is drawn at the smaller, for an image and a video
principle: [image.size, video.size]
doenetML: |
    <image name="a" source="a.png" width="100"><shortDescription>a</shortDescription></image><image name="b" source="a.png" width="40%"><shortDescription>b</shortDescription></image><image name="c" source="a.png" width="60%"><shortDescription>c</shortDescription></image>
    <video name="v" youtube="B7UmUX68KtE" width="40%"><shortDescription>v</shortDescription></video><video name="w" youtube="B7UmUX68KtE" width="100"><shortDescription>w</shortDescription></video>
expect: { renders: { a: { width: 70px }, b: { width: 255px }, c: { width: 425px }, v: { width: 255px }, w: { width: 70px } } }
```

### image.placement: an image is a centered block unless `horizontalAlign` or `displayMode` says otherwise

**Statement.** `horizontalAlign` is `center`, the default, `left` or `right`, and `displayMode` is
`block`, the default, or `inline`, as for a graph (graph.layout). `$i.horizontalAlign` and `$i.displayMode` read
them. Another word is an error at the attribute, read as not written (DIAGNOSTICS-2.8). A video's are the same.

```yaml case
name: horizontalAlign and displayMode of an image and a video are center and block unless written, and another word is an error at the attribute
doenetML: |
    <setup><image name="a"/><image name="b" horizontalAlign="left" displayMode="inline"/><image name="c" horizontalAlign="RIGHT" displayMode="block"/><image name="d" horizontalAlign="up" displayMode="wide"/></setup>
    <setup><video name="v"/><video name="w" horizontalAlign="right" displayMode="inline"/><video name="x" horizontalAlign="down" displayMode="tall"/></setup>
    <p name="p">$a.horizontalAlign $b.horizontalAlign $c.horizontalAlign $d.horizontalAlign|$a.displayMode $b.displayMode $c.displayMode $d.displayMode</p>
    <p name="q">$v.horizontalAlign $w.horizontalAlign $x.horizontalAlign|$v.displayMode $w.displayMode $x.displayMode</p>
expect:
    showsOf: [{ name: p, shows: "center left right center|block inline block block" }, { name: q, shows: "center right center|block inline block" }]
    diagnostics: [{ level: error, marks: horizontalAlign="up" }, { level: error, marks: displayMode="wide" }, { level: error, marks: horizontalAlign="down" }, { level: error, marks: displayMode="tall" }]
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the tag, not an error at the attribute"
        fails:
            - 'after the load: no error at "horizontalAlign=\"up\""'
            - 'after the load: no error at "displayMode=\"wide\""'
            - 'after the load: no error at "horizontalAlign=\"down\""'
            - 'after the load: no error at "displayMode=\"tall\""'
            - 'after the load: unexpected info doenet-i0048 at "<image name=\"d\" horizontalAlign=\"up\" displayMode=\"wide\"/>"'
            - 'after the load: unexpected info doenet-i0048 at "<video name=\"x\" horizontalAlign=\"down\" displayMode=\"tall\"/>"'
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
```

## Source

### image.uploaded: a `source` of `doenet:` and an id draws the image uploaded to Doenet with that id

**Statement.** An image whose `source` is `doenet:` and an id, the prefix read in any case of letters, draws the
image uploaded to Doenet with that id. With no id after the prefix, or the old form `doenet:cid=…`, it names no
image. Any other `source` is the address of the image, as written.

```yaml case
name: a doenet source names an uploaded image by its id, and one with no id, or a cid, and an address name none
doenetML: |
    <image name="a" source="doenet:abcDEF123" decorative/><image name="b" source="DOENET:xyz789" decorative/><image name="c" source="doenet:" decorative/><image name="d" source="./some.png" decorative/><image name="e" source="doenet:cid=bafkreiabc123" decorative/><image name="f" decorative/>
expect: { renders: { a: { imageId: abcDEF123 }, b: { imageId: xyz789 }, c: { imageId: null }, d: { imageId: null }, e: { imageId: null }, f: { imageId: null } } }
```

## License

### image.license: `licenseCodes` gives an image's license names and links

**Statement.** `licenseCodes` names an image's licenses by code, one or more, read without case
(ATTRIBUTES-1.1). From each code, `$i.licenseNames` is the license's name and `$i.licenseUrls` the
link to its deed: `CC-BY` is "Creative Commons Attribution", `CC0` is "CC0 1.0 Public Domain
Dedication". A versioned license links to its version 4.0, or to the version `licenseVersion` names;
with only licenses that have no versions (`MIT`, `CC0`) it does nothing, with a warning at it (DIAGNOSTICS-2.8).
What a `licenseVersion` that isn't a version does is open. A code that isn't a license code is an
error at `licenseCodes`, and the image is made as if the attribute weren't written. With no codes,
`licenseName` and `licenseUrl` give one license, in the same two lists: a name with no link has an empty one, and a link with
no name is no license, with a warning at the link. With codes, neither is used, with a warning at each
(DIAGNOSTICS-2.8).

What `$i.licenseCodes` reads back as, in which case, and the credit sentence the viewer draws in the
image's description are open: the sentence needs a `renders` field.

```yaml case
name: CC-BY and CC0 give their names and links
doenetML: |
    <image name="i" source="a.png" licenseCodes="CC-BY"><shortDescription>d</shortDescription></image>
    <image name="j" source="a.png" licenseCodes="CC0"><shortDescription>d</shortDescription></image>
    <p>[$i.licenseNames] [$i.licenseUrls]</p>
    <p>[$j.licenseNames] [$j.licenseUrls]</p>
expect:
    shows: "[Creative Commons Attribution] [https://creativecommons.org/licenses/by/4.0/] [CC0 1.0 Public Domain Dedication] [https://creativecommons.org/publicdomain/zero/1.0/]"
```

```yaml case
name: a code is read without case, and licenseVersion picks the version linked
doenetML: |
    <image name="i" source="a.png" licenseCodes="cc-By" licenseVersion="3.0"><shortDescription>d</shortDescription></image>
    <p>[$i.licenseNames] [$i.licenseUrls]</p>
expect:
    shows: "[Creative Commons Attribution] [https://creativecommons.org/licenses/by/3.0/]"
```

```yaml case
name: a code that isn't a license code is an error, and the image has no license
doenetML: |
    <image name="i" source="a.png" licenseCodes="CC-BY bogus"><shortDescription>d</shortDescription></image>
    <p>[$i.licenseNames]</p>
expect:
    shows: "⟦⟧ []"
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
```

```yaml case
name: two codes give two licenses, and with no codes licenseName and licenseUrl are the one license, its link empty with no licenseUrl
doenetML: |
    <setup><image name="a" licenseCodes="CC-BY-SA CC0" licenseVersion="3.0"/><image name="b" licenseName="Mine" licenseUrl="https://example.com/l"/><image name="c" licenseName="Mine"/></setup>
    <p name="p">[$a.licenseNames] [$b.licenseNames] [$c.licenseNames]</p><p name="q">[$a.licenseUrls] [$b.licenseUrls] [$c.licenseUrls]</p>
expect:
    showsOf:
        - { name: p, shows: "[Creative Commons Attribution-ShareAlike, CC0 1.0 Public Domain Dedication] [Mine] [Mine]" }
        - { name: q, shows: "[https://creativecommons.org/licenses/by-sa/3.0/, https://creativecommons.org/publicdomain/zero/1.0/] [https://example.com/l] []" }
```

```yaml case
name: a licenseVersion with a license that has no versions, a licenseName and a licenseUrl beside a code, and a licenseUrl with no name do nothing, with a warning at each
principle: [image.license, DIAGNOSTICS-2.8]
doenetML: |
    <setup><image name="a" licenseCodes="MIT" licenseVersion="3.0"/><image name="b" licenseCodes="CC-BY" licenseName="Mine" licenseUrl="https://example.com/b"/><image name="c" licenseUrl="https://example.com/c"/></setup>
    <p name="p">[$a.licenseNames] [$b.licenseNames] [$c.licenseNames]</p><p name="q">[$a.licenseUrls] [$b.licenseUrls] [$c.licenseUrls]</p>
expect:
    showsOf: [{ name: p, shows: "[MIT License] [Creative Commons Attribution] []" }, { name: q, shows: "[https://opensource.org/license/mit] [https://creativecommons.org/licenses/by/4.0/] []" }]
    diagnostics: [{ level: warning, marks: licenseVersion="3.0" }, { level: warning, marks: licenseName="Mine" }, { level: warning, marks: licenseUrl="https://example.com/b" }, { level: warning, marks: licenseUrl="https://example.com/c" }]
expectedFailures:
    js:
        ref: "#5875"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "licenseVersion=\"3.0\""'
            - 'after the load: no warning at "licenseName=\"Mine\""'
            - 'after the load: no warning at "licenseUrl=\"https://example.com/b\""'
            - 'after the load: no warning at "licenseUrl=\"https://example.com/c\""'
    cells:
        ref: "#5875"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "licenseVersion=\"3.0\""'
            - 'after the load: no warning at "licenseName=\"Mine\""'
            - 'after the load: no warning at "licenseUrl=\"https://example.com/b\""'
            - 'after the load: no warning at "licenseUrl=\"https://example.com/c\""'
```

```yaml case
name: with licenseCodes that aren't license codes, licenseName and licenseUrl are the license
doenetML: |
    <setup><image name="a" licenseCodes="bogus" licenseName="Mine" licenseUrl="https://example.com/l"/></setup><p name="p">[$a.licenseNames] [$a.licenseUrls]</p>
expect: { showsOf: [{ name: p, shows: "[Mine] [https://example.com/l]" }], diagnostics: [{ level: error, marks: licenseCodes="bogus" }] }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the tag, not an error at the attribute"
        fails:
            - 'after the load: no error at "licenseCodes=\"bogus\""'
            - 'after the load: unexpected info doenet-i0021 at "<image name=\"a\" licenseCodes=\"bogus\" licenseName=\"Mine\" licenseUrl=\"https://example.com/l\"/>"'
```
