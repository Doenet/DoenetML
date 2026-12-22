# `<text>`

What a `<text>` does: how its content becomes one text, how the values written in it are written
into it, what its properties are, where it is drawn in a graph, and how it takes a change. This is
a tag spec ([README](README.md)): each statement has an id from what it says, `text.content`, and
under it the cases that check it, run on the JavaScript core and the cells core. What every value
shares is stated by the principles, and checked there, with texts among their cases; a statement
here names the principle:

- a text's value is trimmed, and each run of spaces and line breaks in it is one space; its
  properties, a comparison and a reference read that value (VALUES-2.10); an empty text is the
  empty string, not a blank, and a text is `＿` only when it has no usable value (VALUES-2.4);
  `valueOnBlank` and `isblank()` (VALUES-2.5);
- a reference read in its content acts as its value written there (VALUES-1.1), and what is written
  inside it is part of its value (VALUES-1.5); a number or a math that is its whole content, written
  there or a reference, keeps its display settings (VALUES-2.1);
- a boolean, a number and a text don't turn into each other where a value is read: a text in a
  boolean is a type mix, and a boolean in a text is its word (VALUES-1.4); a text read as math keeps
  its own notation, `isLatex` among it (VALUES-2.7);
- a text made from a number, a math or a boolean by `extend`, and a number, a math or an angle made
  from a text, are allowed; a boolean made from a text is an error (REFERENCES-2.2); a reference to
  a text is the same text, and an attribute written on it replaces the source's (REFERENCES-1.2,
  REFERENCES-1.5);
- a property is a new value (PROPERTIES-1.1); an entry of a list property is reached by an index
  (PROPERTIES-1.5);
- how a text compares in a `<boolean>` is the boolean's (boolean.compare-text);
- a text in a graph is placed at its anchor as a math is (math.anchor), dragged unless something
  written holds it (INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3), and drawn in the text color
  of its style (INHERITANCE-1.5);
- an input bound to a text shows it and changes it (INTERACTION-1.1), a change travels back to what
  the author or reader set (INTERACTION-1.2), a text of several pieces snaps back (INTERACTION-2.2),
  and an `<updateValue>` sets it as an input would, a math written to it as its text (ACTIONS-1.2,
  ACTIONS-1.3); a reload keeps the change (SAVING-2.1).

A result reads as the principle cases do: `shows` is what the document shows, which ignores
spaces, and a reference check is a reference's exact `value`, a text compared character by
character. What a text holds, its spaces among it, is checked by a reference.

## The value

### text.content: a text is its content, joined as written

**Statement.** The content of a `<text>` is one text: the characters written, and the texts and
references to texts written among them, joined in the order written, with the spaces written
between them and nothing else. `<text><text>Hello</text> <text>there</text>!</text>` is
`Hello there!`, and `<text><text>Hello</text><text>there</text></text>` is `Hellothere`. A
`<text>` with no content is the empty text (VALUES-2.4). A `<group>` in it is read as its content
(REFERENCES-1.3). A `$` written as `&dollar;` or `&#36;`
is a `$` in the value: it starts no reference, and nothing else is added to the value, as decided
on #2637.
How spaces at the ends and runs of spaces are read: VALUES-2.10.

```yaml case
name: texts and references written in a text are joined as written
doenetML: |
    <text name="b">there</text>
    <text name="t"><text>Hello</text> <text>there</text>!</text>
    <text name="u"><text>Hello</text><text>there</text></text>
    <text name="w">We <text>could</text> be $b.</text>
    <text name="e"/><text name="f"></text>
expect:
    shows: "there Hello there! Hellothere We could be there."
    references:
        - { ref: $t, value: Hello there! }
        - { ref: $u, value: Hellothere }
        - { ref: $w, value: We could be there. }
        - { ref: $e, value: "" }
        - { ref: $f, value: "" }
```

```yaml case
name: a $ written as &dollar; or &#36; is a $ in the value
doenetML: |
    <text name="t1">&dollar;x</text>|<text name="t2">&#36;(x)</text>|<text name="t3" extend="$t1"/>
expect:
    shows: "$x|$(x)|$x"
    references:
        - { ref: $t1, value: $x }
        - { ref: $t2, value: $(x) }
        - { ref: $t3, value: $x }
expectedFailures:
    cells:
        ref: "#3580"
        reason: "the value keeps the parser's zero-width space after the $"
        fails:
            - "after the load: shows"
            - "after the load: $t1 is"
            - "after the load: $t2 is"
            - "after the load: $t3 is"
```

### text.markup: markup written in a text is its text

**Statement.** Markup written in a text is the text it shows: `<em>`, `<alert>`, `<term>`, `<c>`
and `<attr>` are their content; `<q>` is its content in double quotes (`"Hello,"`) and `<sq>` in
single ones (`'Bye,'`); `<tag>text</tag>` is `<text>`, `<tage>text</tage>` is `<text/>` and
`<tagc>text</tagc>` is `</text>`. A character tag is its character: `<lsq/>` `‘`, `<rsq/>` `’`,
`<lq/>` `“`, `<rq/>` `”`, `<ndash/>` `–`, `<mdash/>` `—`, `<ellipsis/>` `…`, and `<nbsp/>` a
space that doesn't break.

```yaml case
name: markup in a text is its text
doenetML: |
    <text name="t"><q>Hello,</q> said the <em>cow</em>. <sq>Bye,</sq> came the <alert>reply</alert>. The <attr>text</attr> attribute of <tag>text</tag> or <tage>text</tage> (or <tagc>text</tagc>?) doesn't <term>do</term> <c>much</c>.</text>
expect:
    references:
        - ref: $t
          value: "\"Hello,\" said the cow. 'Bye,' came the reply. The text attribute of <text> or <text/> (or </text>?) doesn't do much."
```

```yaml case
name: a character tag in a text is its character
doenetML: |
    <text name="t">Pick a <lsq/>number<rsq/> from 1 <ndash/> 2 <mdash/> no, <lq/>maybe<rq/> from<nbsp/>3<ellipsis/></text>
expect:
    references:
        - { ref: $t, value: "Pick a ‘number’ from 1 – 2 — no, “maybe” from\u00a03…" }
```

### text.values: a boolean, a number or a math in a text is written as its text

**Statement.** A value written in a text, or read there by reference, is written into it as text:
a boolean as its word, `true` or `false`, whatever the document's language (VALUES-1.4,
boolean.text), a number as its digits (`<text><number>5-2</number></text>` is `3`), a math as its
expression in text notation (`<text><math>5-2</math></text>` is `5 - 2`, `<math simplify>x+x</math>`
`2 x`), a point as its coordinates and a vector as its displacement (VALUES-1.1). A number or a math that is the
whole content keeps its display settings (VALUES-2.1). Beside other content too, a number or a math
is written as it is shown (#3582): a number with its display rounding (`a <number>1/3</number>` is
`a 0.333`, and with `displayDecimals="1"` `0.6666` is `0.7`), and a math as its `text`, the same as
`$m.text` (math.latex-text): `x²/3`, `x₂`, `0.12` for `0.12345` with `displayDigits="2"`. A text
holds what the reader sees.

```yaml case
name: a boolean, a number and a math in a text are written as their text
doenetML: |
    <text name="b"><boolean>true</boolean></text>
    <text name="n"><number>5-2</number></text>
    <text name="m"><math>5-2</math></text>
    <text name="s"><math simplify>x+x</math></text>
    <text name="all">a <math>x+1</math> b <number>2</number> c <boolean>false</boolean></text>
expect:
    shows: "true 3 5 - 2 2 x a x + 1 b 2 c false"
    references:
        - { ref: $b, value: "true" }
        - { ref: $n, value: "3" }
        - { ref: $m, value: 5 - 2 }
        - { ref: $s, value: 2 x }
        - { ref: $all, value: a x + 1 b 2 c false }
```

```yaml case
name: a number or a math beside other content is written as shown
doenetML: |
    <text name="a">a <number>1/3</number></text>
    <text name="b">b <number displayDecimals="1">0.6666</number></text>
    <text name="c">c <math>x^2/3</math> <math>x_2</math> <math displayDigits="2">0.12345</math></text>
    <math name="m">x^2/3</math><number name="n">1/3</number>
    <text name="r">r $m $n</text>
expect:
    references:
        - { ref: $a, value: a 0.333 }
        - { ref: $b, value: b 0.7 }
        - { ref: $c, value: c x²/3 x₂ 0.12 }
        - { ref: $r, value: r x²/3 0.333 }
expectedFailures:
    cells:
        ref: "#3582"
        reason: "written at full precision and in plain notation: a 0.3333333333, b 0.6666, c x^2/3 x_2 0.12345"
        fails:
            - "after the load: $a is"
            - "after the load: $b is"
            - "after the load: $c is"
            - "after the load: $r is"
```

## Properties

### text.properties: `value` and `text` are the text; `math` and `number` read it as a math

**Statement.** `$t.value` and `$t.text` are the text. `$t.math` is the text read as a `<math>`
reads its content in text notation (math.notation), or as LaTeX when the text has `isLatex`
(VALUES-2.7); `$t.isLatex` says which. `$t.number` is that math's value as a number, and `NaN`
when it has none (math.number).

```yaml case
name: value and text are the text
doenetML: <text name="t">Hello there, friend!</text>
expect:
    shows: "Hello there, friend!"
    references:
        - { ref: $t.value, value: "Hello there, friend!" }
        - { ref: $t.text, value: "Hello there, friend!" }
expectedFailures:
    cells:
        ref: "#2988"
        reason: "a text has no text property"
        fails:
            - "after the load: $t.text is"
```

```yaml case
name: math and number read the text as a math, as LaTeX with isLatex
doenetML: |
    <setup><text name="n">4/2</text><text name="l" isLatex>\frac{4}{2}</text><text name="nl">\frac{4}{2}</text><text name="x">sin(2x)</text></setup>
    <p name="p">$nl.number|$x.number</p>
expect:
    shows: "NaN|NaN"
    references:
        - { ref: $n.math, value: 4/2 }
        - { ref: $n.number, value: 2 }
        - { ref: $n.isLatex, value: false }
        - { ref: $l.math, value: 4/2 }
        - { ref: $l.number, value: 2 }
        - { ref: $l.isLatex, value: true }
        - { ref: $x.math, value: sin(2x) }
expectedFailures:
    cells:
        ref: "#2988"
        reason: "a text has no math, number or isLatex property, and isLatex isn't read: an error"
        fails:
            - "after the load: $n.math is"
            - "after the load: $n.number is"
            - "after the load: $n.isLatex is"
            - "after the load: $l.math is"
            - "after the load: $l.number is"
            - "after the load: $l.isLatex is"
            - "after the load: shows"
            - "after the load: $x.math is"
            - 'after the load: unexpected error cells-unknown-prop at "$nl.number"'
            - 'after the load: unexpected error cells-unknown-prop at "$x.number"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<text name=\"l\" isLatex>'
```

### text.characters: `numCharacters` and `characters` count what a reader sees as characters

**Statement.** `$t.characters` is the list of the text's characters, as a reader sees them: a
letter, a space, a punctuation mark, an emoji with its modifiers (`👍🏽` is one). `$t.numCharacters`
counts them. Each entry is reached by its index (PROPERTIES-1.5), and the list shows as a list
does (LISTS-1.1).

```yaml case
name: the characters of a text, a space and an emoji among them
doenetML: <text name="t">Hello there</text><text name="g">👍🏽a</text><p name="p">$t.characters</p>
expect:
    shows: "Hello there 👍🏽a H, e, l, l, o, , t, h, e, r, e"
    references:
        - { ref: $t.numCharacters, value: 11 }
        - { ref: "$t.characters[1]", value: H }
        - { ref: "$t.characters[6]", value: " " }
        - { ref: "$t.characters[11]", value: e }
        - { ref: $g.numCharacters, value: 2 }
        - { ref: "$g.characters[1]", value: 👍🏽 }
        - { ref: "$g.characters[2]", value: a }
expectedFailures:
    cells:
        ref: "#2988"
        reason: "a text has no numCharacters or characters property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$t.characters"'
            - "after the load: $t.numCharacters is"
            - "after the load: $t.characters[1] is"
            - "after the load: $t.characters[6] is"
            - "after the load: $t.characters[11] is"
            - "after the load: $g.numCharacters is"
            - "after the load: $g.characters[1] is"
            - "after the load: $g.characters[2] is"
```

### text.words: `numWords` and `words` are the words spaces separate

**Statement.** `$t.words` is the list of the text's words, which the spaces in it separate, and
`$t.numWords` counts them: `Hello there now` has the words `Hello`, `there` and `now`. A word keeps
the punctuation written in it: `Hello, world!` has the words `Hello,` and `world!`. An empty text
has no words: `numWords` is `0` (#3583). Each entry is reached by its index (PROPERTIES-1.5), and
the list shows as a list does (LISTS-1.1).

```yaml case
name: the words of a text
doenetML: <text name="t">Hello there now</text><p name="p">$t.words</p>
expect:
    shows: "Hello there now Hello, there, now"
    references:
        - { ref: $t.numWords, value: 3 }
        - { ref: "$t.words[1]", value: Hello }
        - { ref: "$t.words[2]", value: there }
        - { ref: "$t.words[3]", value: now }
expectedFailures:
    cells:
        ref: "#2988"
        reason: "a text has no numWords or words property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$t.words"'
            - "after the load: $t.numWords is"
            - "after the load: $t.words[1] is"
            - "after the load: $t.words[2] is"
            - "after the load: $t.words[3] is"
```

```yaml case
name: a word keeps its punctuation, and an empty text has no words
doenetML: <text name="t">Hello, world!</text><text name="e"/><p name="p">[$e.words]</p>
expect:
    shows: "Hello, world! []"
    references:
        - { ref: $t.numWords, value: 2 }
        - { ref: "$t.words[1]", value: "Hello," }
        - { ref: "$t.words[2]", value: world! }
        - { ref: $e.numWords, value: 0 }
expectedFailures:
    js:
        ref: "#3583"
        reason: "an empty text has one word: numWords is 1"
        fails:
            - "after the load: $e.numWords is"
    cells:
        ref: "#2988"
        reason: "a text has no numWords or words property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$e.words"'
            - "after the load: $t.numWords is"
            - "after the load: $t.words[1] is"
            - "after the load: $t.words[2] is"
            - "after the load: $e.numWords is"
```

### text.list: `numListItems` and `list` are the items commas separate

**Statement.** `$t.list` is the list of the text's items, which the commas outside matching
brackets in it separate, each with the spaces around it trimmed, and `$t.numListItems` counts them:
`Hello there, friend!` has the items `Hello there` and `friend!`. Brackets keep what is in them
together: `(a, b), c` has two items, `(a, b)` and `c`. The brackets are LISTS-1.6's, `( [ {` and
`) ] }`, and `⟨ ⟩`, any closer closing any opener: `[1, 2), (3, 4]` has two items. Spaces never separate items: `a b, c` has two,
`a b` and `c`, and `a b`, with no comma, is one item. An empty text has no items: `numListItems` is
`0` (#3583, #3585). Each entry is reached by its index (PROPERTIES-1.5), the list shows as a list
does (LISTS-1.1), and a `<list>` of texts that reads it has its items as entries. A text's `list`
is the only way to split a text at its commas: a comma in a reference's value never separates the
entries of a list it is read in (LISTS-1.6). Brackets that don't balance are ignored for the whole
text, so every comma in it separates items: `(a, b` has the items `(a` and `b`, and `(a, b), c)` has
three, `(a`, `b)` and `c)`. An empty item between two commas is an item: `a,,b` has three, the
middle one empty. Reading `list` or `numListItems` gives no diagnostic.

```yaml case
name: the list items of a text
doenetML: <text name="t">Hello there, friend!</text><p name="p">$t.list</p><list type="text" name="l">$t.list</list>
expect:
    shows: "Hello there, friend! Hello there, friend! Hello there, friend!"
    references:
        - { ref: $t.numListItems, value: 2 }
        - { ref: "$t.list[1]", value: Hello there }
        - { ref: "$t.list[2]", value: friend! }
        - { ref: $l.numItems, value: 2 }
        - { ref: "$l[2]", value: friend! }
expectedFailures:
    cells:
        ref: "#2988"
        reason: "a text has no numListItems or list property"
        fails:
            - "after the load: shows"
            - "after the load: $t.numListItems is"
            - "after the load: $t.list[1] is"
            - "after the load: $t.list[2] is"
            - "after the load: $l.numItems is"
            - "after the load: $l[2] is"
            - 'after the load: unexpected error cells-unknown-prop at "$t.list"'
```

```yaml case
name: a text's list splits at commas outside brackets, never at spaces, and an empty text has none
doenetML: |
    <text name="b">(a, b), c</text><text name="n">f(x, [y, z]), {p, q}, w</text>
    <text name="s">a b, c</text><text name="o">a b</text><text name="e"/>
    <text name="i">[1, 2), (3, 4]</text>
    <p name="p">[$e.list]</p>
expect:
    shows: "(a, b), c f(x, [y, z]), {p, q}, w a b, c a b [1, 2), (3, 4] []"
    references:
        - { ref: $b.numListItems, value: 2 }
        - { ref: "$b.list[1]", value: "(a, b)" }
        - { ref: "$b.list[2]", value: c }
        - { ref: $n.numListItems, value: 3 }
        - { ref: "$n.list[1]", value: "f(x, [y, z])" }
        - { ref: "$n.list[2]", value: "{p, q}" }
        - { ref: "$n.list[3]", value: w }
        - { ref: $s.numListItems, value: 2 }
        - { ref: "$s.list[1]", value: a b }
        - { ref: "$s.list[2]", value: c }
        - { ref: $o.numListItems, value: 1 }
        - { ref: "$o.list[1]", value: a b }
        - { ref: $e.numListItems, value: 0 }
        - { ref: $i.numListItems, value: 2 }
        - { ref: "$i.list[1]", value: "[1, 2)" }
        - { ref: "$i.list[2]", value: "(3, 4]" }
expectedFailures:
    js:
        ref: "#3583"
        reason: "split at every comma, brackets or not: `(a, b), c` is three items, `(a`, `b)` and `c`; an empty text has one item"
        fails:
            - "after the load: $b.numListItems is"
            - "after the load: $b.list[1] is"
            - "after the load: $b.list[2] is"
            - "after the load: $n.numListItems is"
            - "after the load: $n.list[1] is"
            - "after the load: $n.list[2] is"
            - "after the load: $n.list[3] is"
            - "after the load: $e.numListItems is"
            - "after the load: $i.numListItems is"
            - "after the load: $i.list[1] is"
            - "after the load: $i.list[2] is"
    cells:
        ref: "#2988"
        reason: "a text has no numListItems or list property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$e.list"'
            - "after the load: $b.numListItems is"
            - "after the load: $b.list[1] is"
            - "after the load: $b.list[2] is"
            - "after the load: $n.numListItems is"
            - "after the load: $n.list[1] is"
            - "after the load: $n.list[2] is"
            - "after the load: $n.list[3] is"
            - "after the load: $s.numListItems is"
            - "after the load: $s.list[1] is"
            - "after the load: $s.list[2] is"
            - "after the load: $o.numListItems is"
            - "after the load: $o.list[1] is"
            - "after the load: $e.numListItems is"
            - "after the load: $i.numListItems is"
            - "after the load: $i.list[1] is"
            - "after the load: $i.list[2] is"
```

```yaml case
name: brackets that don't balance are ignored for the whole text, and an empty item is an item
doenetML: |
    <text name="u">(a, b</text><text name="w">(a, b), c)</text><text name="a">a,,b</text>
    <p name="p">[$a.list]</p>
expect:
    shows: "(a, b(a, b), c)a,,b [a, , b]"
    references:
        - { ref: $u.numListItems, value: 2 }
        - { ref: "$u.list[1]", value: "(a" }
        - { ref: "$u.list[2]", value: b }
        - { ref: $w.numListItems, value: 3 }
        - { ref: "$w.list[1]", value: "(a" }
        - { ref: "$w.list[2]", value: b) }
        - { ref: "$w.list[3]", value: c) }
        - { ref: $a.numListItems, value: 3 }
        - { ref: "$a.list[2]", value: "" }
        - { ref: "$a.list[3]", value: b }
expectedFailures:
    cells:
        ref: "#2988"
        reason: "a text has no numListItems or list property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a.list"'
            - "after the load: $u.numListItems is"
            - "after the load: $u.list[1] is"
            - "after the load: $u.list[2] is"
            - "after the load: $w.numListItems is"
            - "after the load: $w.list[1] is"
            - "after the load: $w.list[2] is"
            - "after the load: $w.list[3] is"
            - "after the load: $a.numListItems is"
            - "after the load: $a.list[2] is"
            - "after the load: $a.list[3] is"
```

## In a graph

### text.graph: a text in a graph is drawn at its anchor

**Statement.** A `<text>` in a `<graph>` is drawn there at its `anchor`, the origin unless written,
placed beside it as `positionFromAnchor` says, as a math is (math.anchor, which states an anchor
whose value isn't a point). `$t.anchor`, `$t.positionFromAnchor` and `$t.draggable` are those
values; a reader can drag it unless `draggable="false"`, `fixed` or `fixLocation` holds it
(graph.anchor, INHERITANCE-1.3, INHERITANCE-1.1, INHERITANCE-1.2).

```yaml case
name: a text in a graph and its anchor
doenetML: |
    <graph><text name="t" anchor="(3,4)" positionFromAnchor="left">hi</text><text name="k" draggable="false">bye</text></graph>
expect:
    shows: "[graph: text, text]"
    references:
        - { ref: $t.anchor, value: "(3,4)" }
        - { ref: $k.anchor, value: "(0,0)" }
        - { ref: $t.positionFromAnchor, value: left }
        - { ref: $t.draggable, value: true }
        - { ref: $k.draggable, value: false }
expectedFailures:
    cells:
        ref: "#3579"
        reason: "a text's anchor, positionFromAnchor and draggable have no value"
        fails:
            - "after the load: $t.anchor is"
            - "after the load: $k.anchor is"
            - "after the load: $t.positionFromAnchor is"
            - "after the load: $t.draggable is"
            - "after the load: $k.draggable is"
```

```yaml case
name: draggable, fixLocation and fixed changed by inputs bound to them hold a text, and a fixed text's position follows what it is written from
principle: [INTERACTION-1.1, INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <graph>
        <text name="t" anchor="(1,3)" positionFromAnchor="$pos" fixed>t</text>
        <text name="u">u</text>
    </graph>
    <textInput name="pos" prefill="top"/>
    <mathInput name="ba" bindValueTo="$u.anchor"/><textInput name="bpos" bindValueTo="$u.positionFromAnchor"/>
    <booleanInput name="bd" bindValueTo="$u.draggable"/><booleanInput name="bfl" bindValueTo="$u.fixLocation"/><booleanInput name="bf" bindValueTo="$u.fixed"/>
expect:
    renders:
        t: { anchor: [1, 3], positionFromAnchor: top, movable: false }
        u: { anchor: [0, 0], positionFromAnchor: center, movable: true }
    references:
        - { ref: $u.positionFromAnchor, value: center }
        - { ref: $u.fixLocation, value: false }
        - { ref: $u.fixed, value: false }
steps:
    - do: typeText
      name: pos
      value: right
      expect:
          renders:
              t: { positionFromAnchor: right }
    - do: setBoolean
      name: bd
      value: false
      expect:
          renders:
              u: { movable: false }
    - do: drag
      name: u
      to: [3, 3]
      expect:
          renders:
              u: { anchor: [0, 0] }
    - do: setBoolean
      name: bd
      value: true
      expect:
          renders:
              u: { movable: true }
    - do: setBoolean
      name: bfl
      value: true
      expect:
          renders:
              u: { movable: false }
          references:
              - { ref: $u.fixLocation, value: true }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [0, 0] }
    - do: drag
      name: u
      to: [3, 3]
      expect:
          renders:
              u: { anchor: [0, 0] }
    - do: setBoolean
      name: bfl
      value: false
      expect:
          renders:
              u: { movable: true }
    - do: typeMath
      name: ba
      value: "(2,2)"
      expect:
          renders:
              u: { anchor: [2, 2] }
    - do: setBoolean
      name: bf
      value: true
      expect:
          renders:
              u: { movable: false }
          references:
              - { ref: $u.fixed, value: true }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [2, 2] }
    - do: typeText
      name: bpos
      value: left
      expect:
          renders:
              u: { positionFromAnchor: center }
    - do: setBoolean
      name: bf
      value: false
      expect:
          renders:
              u: { movable: true }
    - do: typeMath
      name: ba
      value: "(5,6)"
      expect:
          renders:
              u: { anchor: [5, 6] }
expectedFailures:
    cells:
        ref: "#3579, #4237"
        reason: "a text's anchor, positionFromAnchor and draggable have no value, a position from an input isn't taken, and fixed and draggable aren't sent"
        fails:
            - "after the load: $u.positionFromAnchor is"
            - "renders t: movable"
            - "renders t: positionFromAnchor"
            - "renders u: movable"
            - "renders u: anchor"
            - 'unexpected error cells-unknown-prop at "$u.anchor"'
            - 'unexpected error cells-unknown-prop at "$u.draggable"'
            - 'unexpected error cells-unknown-prop at "$u.positionFromAnchor"'
```

## Changes

### text.change: a text written in place takes a change; one that is one text or a reference passes it on

**Statement.** A text whose content is written characters, or nothing, takes a change: an input
bound to it sets it (INTERACTION-1.1), as an `<updateValue>` does (ACTIONS-1.2), and a reload keeps
it (SAVING-2.1). A text whose whole content is one text, written there or a reference to one,
passes the change on to it (INTERACTION-1.2). A text of several pieces takes no change and snaps
back (INTERACTION-2.2), and so does a `fixed` one (INHERITANCE-1.1).

```yaml case
name: a text written in place or empty takes a change, and a reload keeps it
doenetML: |
    <text name="t">hello</text><textInput name="ti">$t</textInput>
    <text name="e"/><textInput name="te">$e</textInput>
    <updateValue name="uv" target="$t" newValue="hi"/>
expect: { shows: "hello [hello] []" }
steps:
    - do: typeText
      name: ti
      value: bye
      expect: { shows: "bye [bye] []" }
    - do: typeText
      name: te
      value: new
      expect: { shows: "bye [bye] new [new]" }
    - do: click
      name: uv
      expect: { shows: "hi [hi] new [new]" }
    - do: reload
      expect:
          shows: "hi [hi] new [new]"
          references:
              - { ref: $t, value: hi }
              - { ref: $e, value: new }
expectedFailures:
    cells:
        ref: "#3592"
        reason: "the updateValue empties the text: newValue isn't read as a text"
        fails:
            - "after step 3 (click): shows"
            - "after step 4 (reload): shows"
            - "after step 4 (reload): $t is"
```

```yaml case
name: a text that is one text or a reference to one passes the change on
doenetML: |
    <textInput name="src" prefill="a"/><text name="r">$src</text><textInput name="ri">$r</textInput>
    <text name="w"><text name="inner">in</text></text><textInput name="wi">$w</textInput>
expect: { shows: "[a] a [a] in [in]" }
steps:
    - do: typeText
      name: ri
      value: b
      expect: { shows: "[b] b [b] in [in]" }
    - do: typeText
      name: wi
      value: out
      expect:
          shows: "[b] b [b] out [out]"
          references:
              - { ref: $inner, value: out }
expectedFailures:
    cells:
        ref: "#3581"
        reason: "a text whose whole content is one text takes no change: the input snaps back"
        fails:
            - "after step 2 (typeText): shows"
            - "after step 2 (typeText): $inner is"
```
