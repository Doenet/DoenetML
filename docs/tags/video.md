# `<video>`

What a `<video>` does: it draws a player for its `source` or its `youtube` video, at one of five
sizes (`full` by default), with its short description. This is a tag spec ([README](README.md)):
each statement has an id from what it says, `video.size`,
and under it the cases that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: a video shows nothing in `shows`. What it draws is read
with `renders`: its `width`, its `source`, its `youtube` and its `shortDescription`.

## Size

### video.size: a video is drawn at one of five sizes, as an image is

**Statement.** A video is drawn at the sizes an image is (`image.size`), but `full`, 850px, by
default; `size` names one, and `width` is drawn at the size nearest it.

```yaml case
name: a youtube video is drawn at the default size, or the size nearest its width
doenetML: |
    <video name="v" youtube="tJ4ypc5L6uU"><shortDescription>sd</shortDescription></video>
    <video name="s" youtube="tJ4ypc5L6uU" size="small"><shortDescription>sd</shortDescription></video>
    <video name="w" youtube="tJ4ypc5L6uU" width="200px"><shortDescription>sd</shortDescription></video>
expect:
    renders:
        v: { width: 850px, youtube: tJ4ypc5L6uU, source: null, shortDescription: sd }
        s: { width: 255px }
        w: { width: 255px }
```

```yaml case
name: a width over 100% is an error at it, read as not written
principle: DIAGNOSTICS-2.8
doenetML: <video name="i" source="a.mp4" width="150%"><shortDescription>s</shortDescription></video>
expect:
    renders: { i: { width: 850px } }
    diagnostics: [{ level: error, marks: 'width="150%"' }]
expectedFailures:
    js:
        ref: "#5234"
        reason: "read as 100%, with a warning"
        fails:
            - 'after the load: no error at "width=\"150%\""'
            - 'after the load: unexpected warning doenet-w0220 at "width=\"150%\""'
    cells:
        ref: "#5234"
        reason: "read as 100%, with no diagnostic"
        fails:
            - 'after the load: no error at "width=\"150%\""'
```

### video.aspect-ratio: a video is 16 by 9 unless `aspectRatio` says otherwise

**Statement.** `aspectRatio` is the video's width over its height, 16/9 unless written, a number or a
fraction (`4/3`). `$v.aspectRatio` is that number. One that isn't a number above 0 is an error at the
attribute, read as not written (DIAGNOSTICS-2.8), as a graph's is.

```yaml case
name: a video's aspectRatio is 16/9, or as written, a number that a number can be made from
doenetML: |
    <setup><video name="v"/><video name="w" aspectRatio="4/3"/></setup><p name="p">$v.aspectRatio $w.aspectRatio <number extend="$v.aspectRatio" displayDigits="5"/></p>
expect: { showsOf: [{ name: p, shows: "1.78 1.33 1.7778" }] }
```

```yaml case
name: an aspectRatio that isn't a number above 0 is an error at it, read as not written
doenetML: <setup><video name="v" aspectRatio="abc"/><video name="w" aspectRatio="-1"/></setup><p name="p">$v.aspectRatio $w.aspectRatio</p>
expect: { showsOf: [{ name: p, shows: "1.78 1.78" }], diagnostics: [{ level: error, marks: aspectRatio="abc" }, { level: error, marks: aspectRatio="-1" }] }
expectedFailures:
    js:
        ref: "#5854"
        reason: "it is 1, or as written, with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "aspectRatio=\"abc\""'
            - 'after the load: no error at "aspectRatio=\"-1\""'
    cells:
        ref: "#5854"
        reason: "it is 1, or as written, with no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "aspectRatio=\"abc\""'
            - 'after the load: no error at "aspectRatio=\"-1\""'
```
