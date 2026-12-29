# `<split>`

What a `<split>` makes: the pieces of the text it is given, each a text, shown separated by commas.
This is a tag spec ([README](README.md)): each statement has an id from what it says, and under it
the cases that check it, run on the JavaScript core and the cells core.

What it shares with other tags is the principles': its pieces are shown with commas unless
`displayWithCommas` is false, `asList` being the old name (LISTS-1.1); an index reads one piece
(LISTS-1.2); `$s` and an extend of it are the same pieces again (REFERENCES-1.2, REFERENCES-1.9).

## The pieces

### split.pieces: by letter, by word or by comma, as `splitBy` says

**Statement.** A split cuts its text into pieces, each a text. By default, and with
`splitBy="letter"`, each character is a piece, a space and a punctuation mark included. With
`splitBy="word"` it drops the spaces at the ends and cuts at each run of spaces, so a piece is a word
with its punctuation (`abc,def`), and none is empty. With `splitBy="comma"` it cuts at each comma, and the spaces around a comma are
dropped. The pieces are shown separated by commas (LISTS-1.1), and `$s[2]` is the second piece
(LISTS-1.2).

```yaml case
name: by letter by default, by word, or by comma
doenetML: |
    <p><split>abc,def ghi</split></p>
    <p><split splitBy="letter">abc,def ghi</split></p>
    <p><split splitBy="word">abc,def ghi</split></p>
    <p><split name="c" splitBy="comma">abc, def ghi</split></p>
expect:
    shows: "a, b, c, ,, d, e, f, , g, h, i a, b, c, ,, d, e, f, , g, h, i abc,def, ghi abc, def ghi"
    references:
        - { ref: "$c[1]", value: "abc" }
        - { ref: "$c[2]", value: "def ghi" }
```

```yaml case
principle: LISTS-1.2
name: an index reads one piece
doenetML: <p><split name="s" splitBy="word">x y</split> $s[2]</p>
expect: { shows: "x, y y" }
```

```yaml case
name: by word, spaces at the ends make no piece
doenetML: |
    <p>[<split name="s" splitBy="word">  a   b  </split>] $s[2]</p>
expect: { shows: "[a, b] b" }
expectedFailures:
    js:
        ref: "#5248"
        reason: "an empty piece at each end"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5248"
        reason: "an empty piece at each end"
        fails:
            - "after the load: shows"
```

### split.follows: it splits the text of what it is given, and follows it

**Statement.** A split of a reference splits the text of what the reference names, and follows it
as it changes: a text input's value, or a number's or a math's text, where a decimal point is a
piece of its own (`3.142` is `3, ., 1, 4, 2`). A tag written inside it is split by its text the
same way (`<split><number>12</number></split>` is `1, 2`).

```yaml case
name: it follows a text input, also after a reload
doenetML: |
    <textInput name="ti" prefill="hello"/>
    <p><split name="s">$ti</split> $s[1]</p>
expect: { shows: "[hello] h, e, l, l, o h", diagnostics: [{ level: info, marks: '$s[1]' }] }
steps:
    - do: typeText
      name: ti
      value: "bye"
      expect: { shows: "[bye] b, y, e b" }
    - do: reload
      expect: { shows: "[bye] b, y, e b" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$s[1]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$s[1]"'
```

```yaml case
name: a number is split by its text, the point a piece of its own
doenetML: |
    <mathInput name="n" prefill="3.142"/>
    <p><split>$n</split></p>
expect: { shows: "[3.142] 3, ., 1, 4, 2" }
steps:
    - do: typeMath
      name: n
      value: "27"
      expect: { shows: "[27] 2, 7" }
```

```yaml case
name: a tag written inside is split by its text
doenetML: <p><split><number>12</number></split>|<split><text>ab</text></split></p>
expect: { shows: "1, 2|a, b" }
expectedFailures:
    cells:
        ref: "#4931"
        reason: "a tag written inside is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<split><number>12</number></split>"'
            - 'after the load: unexpected error cells-unsupported at "<split><text>ab</text></split>"'
```

## How it is shown

### split.display: with `displayWithCommas="false"` the pieces are shown with nothing between them

**Statement.** `displayWithCommas="false"` shows the pieces with nothing between them, and changes
nothing else. `asList` is its old name, still read, with a deprecation warning at it (LISTS-1.1).

```yaml case
principle: LISTS-1.1
name: displayWithCommas false, or asList false with a warning, shows the pieces with nothing between them
doenetML: |
    <p><split displayWithCommas="false">abc</split></p>
    <p><split asList="false">abc</split></p>
expect:
    shows: "abc abc"
    diagnostics:
        - { level: warning, marks: asList="false", code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is unknown, and asList gives no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

## References

### split.references: `$s` and an extend of it are the same pieces again

**Statement.** `$s` shows the same pieces as the split it names, and so does
`<split extend="$s"/>`, made from a reference that always names that one split
(REFERENCES-1.2, REFERENCES-1.9).

```yaml case
principle: REFERENCES-1.2
name: a reference and an extend show the same pieces
doenetML: |
    <p><split name="s">abc</split></p>
    <p>$s</p>
    <p><split extend="$s"/></p>
expect: { shows: "a, b, c a, b, c a, b, c" }
```

## Diagnostics

### split.diagnostics: a `splitBy` it doesn't take is an error at the attribute

**Statement.** A `splitBy` that is none of `letter`, `word` and `comma` is an error at the
attribute: the split is made as if it weren't written, by letter, and an error box follows it
(DIAGNOSTICS-2.8).

```yaml case
principle: DIAGNOSTICS-2.8
name: an unknown splitBy is an error, and the split is by letter
doenetML: <p><split splitBy="dot">a.b</split></p>
expect:
    shows: "a, ., b ⟦⟧"
    diagnostics:
        - { level: error, marks: splitBy="dot" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole tag, and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "splitBy=\"dot\""'
            - 'after the load: unexpected info doenet-i0048 at "<split splitBy=\"dot\">a.b</split>"'
```
