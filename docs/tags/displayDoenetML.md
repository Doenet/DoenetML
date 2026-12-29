# `<displayDoenetML>`

What a `<displayDoenetML>` does: it shows the DoenetML written in it, as text. This is a tag spec
([README](README.md)): each statement has an id from what it says, `displayDoenetML.content`, and
under it the cases that check it, run on the JavaScript core and the cells core. The DoenetML of a
component that is in the document is its `doenetML` property (PROPERTIES-2.3).

## Content

### displayDoenetML.content: what is written in it is shown as written, and does nothing

**Statement.** A `<displayDoenetML>` shows its content as the DoenetML it is written in: tags,
attributes and references as their characters. None of it is made, so a reference in it needs nothing
to name and a tag in it needn't exist, with no diagnostic. A line break at its start is
dropped, and one at its end with the spaces after it, and so is the indentation its lines share: the first line starts at the left, and each
other keeps its place under it. `$d.text` is that DoenetML.

```yaml case
name: tags, attributes and references in it are shown as their characters, and report nothing
doenetML: |
    <p name="p">a <displayDoenetML name="d"><math name="m" displayDigits="2">1/3</math></displayDoenetML> b <c><displayDoenetML>$f</displayDoenetML></c> c <displayDoenetML>no tag <bogus/> $nothing</displayDoenetML></p>
    <p name="q">[$d] [$d.text]</p>
expect:
    showsOf:
        - { name: p, shows: 'a <math name="m" displayDigits="2">1/3</math> b $f c no tag <bogus/> $nothing' }
        - { name: q, shows: '[<math name="m" displayDigits="2">1/3</math>] [<math name="m" displayDigits="2">1/3</math>]' }
expectedFailures:
    js:
        ref: "#5508"
        reason: "a reference or an unknown tag in it is an error, with a box after a reference's"
        fails:
            - 'after the load: p shows'
            - 'unexpected error doenet-e0104 at "$f"'
            - 'unexpected error doenet-e0104 at "$nothing"'
            - 'unexpected error doenet-e0002 at "<bogus/>"'
```

```yaml case
name: the indentation its lines share, and the line breaks at its start and its end, are dropped
doenetML: |
    <pre>
        A:
        <displayDoenetML name="d">
          <p>A graph</p>

          <graph>
            <point name="P">(3,4)</point>
          </graph>

          A string by itself!
        </displayDoenetML>
        </pre>
expect:
    references:
        - { ref: $d.text, value: "<p>A graph</p>\n\n<graph>\n  <point name=\"P\">(3,4)</point>\n</graph>\n\nA string by itself!" }
```

```yaml case
name: the indentation short lines share is dropped, and each line keeps its place under the first
doenetML: |
    <displayDoenetML name="d">
          x
            y
        </displayDoenetML><displayDoenetML name="e">
          xx
            yy
        </displayDoenetML>
expect:
    references: [{ ref: $d.text, value: "x\n  y" }, { ref: $e.text, value: "xx\n  yy" }]
expectedFailures:
    js:
        ref: "#5572"
        reason: "lines of one character, and the first line, aren't looked at"
        fails:
            - '$d.text is'
            - '$e.text is'
    cells:
        ref: "#5572"
        reason: "lines of one character, and the first line, aren't looked at"
        fails:
            - '$d.text is'
            - '$e.text is'
```

```yaml case
name: a reference to it, an extend, a copy and its text show the same, from an extend and a copy of what holds it too
principle: [REFERENCES-1.2, COPIES-1.1]
doenetML: |
    <section name="s"><title>S</title><pre><displayDoenetML name="d">
        <text>hi</text>
    </displayDoenetML></pre></section><section name="t" extend="$s"/><section name="u" copy="$s"/>
    <p name="p">$s.d|<displayDoenetML extend="$s.d"/>|<displayDoenetML copy="$s.d"/>|$s.d.text|<text copy="$s.d.text"/></p>
    <p name="q">$t.d|<displayDoenetML copy="$t.d"/>|$t.d.text|$u.d|<displayDoenetML copy="$u.d"/>|$u.d.text</p>
expect:
    showsOf:
        - { name: p, shows: "<text>hi</text>|<text>hi</text>|<text>hi</text>|<text>hi</text>|<text>hi</text>" }
        - { name: q, shows: "<text>hi</text>|<text>hi</text>|<text>hi</text>|<text>hi</text>|<text>hi</text>|<text>hi</text>" }
```
