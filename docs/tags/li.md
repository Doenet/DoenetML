# `<li>`

What an `<li>` does: it is an item of the `<ol>` or `<ul>` it is in, drawing its content, and its
`text` is that content's text. This is a tag spec ([README](README.md)): each statement has an id
from what it says, `li.content`,
and under it the cases that check it, run on the JavaScript core and the cells core.

Its marker is its list's (`ol.marker`, `ul.marker`); where the marker sits is here. What a container's text is, with what is
hidden in it, is stated by INHERITANCE-1.12, and checked there.

## Content

### li.content: a list item draws its content, and its `text` is that content's text

**Statement.** An `<li>` draws what it holds: text, markup, values, and other lists, nested.
`$item.text` is the text of what it draws, its markup and values included.

```yaml case
name: an item draws its content, a nested list included
doenetML: <ol><li>a <em>b</em> <math>x+1</math><ul><li>c</li></ul></li></ol>
expect: { shows: a b x + 1 c }
```

```yaml case
name: an item's text is its content's text
doenetML: <ol><li name="i">a <em>b</em> <number>3</number></li></ol><p>[$i.text]</p>
expect: { shows: "a b 3 [a b 3]" }
```

## Its number

### li.number-place: an item's number is on its first line, or at its top when it starts with a block that has no line

**Statement.** The number or bullet of an item is on the first line of text it draws. An item that starts
with a block that has no first line of text (a graph, an image, a tabular, a spreadsheet, a choice input drawn
as a list of choices) has it at the top of that block. What an item starts with is the first thing a reader
sees in it: what is hidden, or draws nothing, is passed over, and the number moves as that changes. A
`<div>`, a `<blockQuote>` or an `<answer>` starts with what is first in it; a `<sideBySide>`, with its first
panel; a `<figure>`, with what it holds and not its caption. The same holds for a section or a problem drawn
as an item of a list.

```yaml case
name: the number is on the first line of a text, a paragraph or an input
doenetML: <ol><li name="a">text</li><li name="b"><p>paragraph</p></li><li name="c"><matrixInput><label>M</label></matrixInput></li><li name="d">text <graph/></li></ol>
expect: { renders: { a: { markerAt: firstLine }, b: { markerAt: firstLine }, c: { markerAt: firstLine }, d: { markerAt: firstLine } } }
```

```yaml case
name: the number is at the top of a graph, an image, a tabular, a spreadsheet or a figure
doenetML: |
    <ol><li name="a"><graph/></li><li name="b"><image source="a.png" decorative/></li><li name="c"><tabular><row><cell>x</cell></row></tabular></li><li name="d"><spreadsheet/></li>
    <li name="e"><figure><graph/><caption>G</caption></figure></li><li name="f"><figure><caption>G</caption><graph/></figure></li></ol>
expect: { renders: { a: { markerAt: top }, b: { markerAt: top }, c: { markerAt: top }, d: { markerAt: top }, e: { markerAt: top }, f: { markerAt: top } } }
```

```yaml case
name: the number is at the top of a choice input's choices, in an answer, a div, a quotation or a panel, and on the line of an inline one
doenetML: |
    <ol><li name="a"><choiceInput><choice>x</choice></choiceInput></li><li name="b"><answer><choiceInput><choice credit="1">x</choice></choiceInput></answer></li><li name="c"><div><choiceInput><choice>x</choice></choiceInput></div></li>
    <li name="d"><blockQuote><choiceInput><choice>x</choice></choiceInput></blockQuote></li><li name="e"><sideBySide><div><choiceInput><choice>x</choice></choiceInput></div><p>y</p></sideBySide></li><li name="f"><answer><choiceInput inline><choice credit="1">x</choice></choiceInput></answer></li></ol>
expect: { renders: { a: { markerAt: top }, b: { markerAt: top }, c: { markerAt: top }, d: { markerAt: top }, e: { markerAt: top }, f: { markerAt: firstLine } } }
```

```yaml case
name: what is hidden at the start of an item is passed over, and the number moves as it is hidden and shown
doenetML: |
    <booleanInput name="b"/><ol><li name="a"><p hide="$b">x</p><graph/></li><li name="c"><div><p hide="$b">x</p><graph/></div></li><li name="d"><sideBySide><p hide="$b">x</p><graph/></sideBySide></li><li name="e"><repeat hide="$b" for="1 2" valueName="v"><p>$v</p></repeat><graph/></li>
    <li name="f"><conditionalContent hide="$b" condition="true"><p>x</p></conditionalContent><graph/></li><li name="g"><graph/><p hide="$b">x</p></li></ol>
expect: { renders: { a: { markerAt: firstLine }, c: { markerAt: firstLine }, d: { markerAt: firstLine }, e: { markerAt: firstLine }, f: { markerAt: firstLine }, g: { markerAt: top } } }
steps:
    - { do: setBoolean, name: b, value: true, expect: { renders: { a: { markerAt: top }, c: { markerAt: top }, d: { markerAt: top }, e: { markerAt: top }, f: { markerAt: top }, g: { markerAt: top } } } }
    - { do: setBoolean, name: b, value: false, expect: { renders: { a: { markerAt: firstLine }, c: { markerAt: firstLine }, d: { markerAt: firstLine }, e: { markerAt: firstLine }, f: { markerAt: firstLine }, g: { markerAt: top } } } }
expectedFailures:
    cells:
        ref: "#5808"
        reason: "the number is as if a hidden repeat's or conditional's content were drawn"
        fails:
            - 'after step 1 (setBoolean): renders e: markerAt'
            - 'after step 1 (setBoolean): renders f: markerAt'
```

```yaml case
name: what draws nothing at the start of a div is passed over
doenetML: <ol><li name="a"><div><animateFromSequence target="$P.x" from="1" to="5"/><graph><point name="P">(1,2)</point></graph></div></li></ol>
expect: { renders: { a: { markerAt: top } } }
expectedFailures:
    cells:
        ref: "#5808"
        reason: "the number is as if the animateFromSequence were drawn"
        fails:
            - 'after the load: renders a: markerAt'
```

```yaml case
name: a label at the start of a div that labels nothing is drawn there, and the number is on its line
doenetML: <ol><li name="a"><div><label>x</label><graph/></div></li></ol>
expect: { shows: "x [graph]", renders: { a: { markerAt: firstLine } }, diagnostics: [{ level: warning, marks: <label>x</label> }] }
expectedFailures:
    js:
        ref: "#5810, #4127"
        reason: "the number is at the top of the graph, and there is no warning"
        fails:
            - 'after the load: renders a: markerAt'
            - 'after the load: no warning at "<label>x</label>"'
    cells:
        ref: "#5810"
        reason: "the number is at the top of the graph"
        fails:
            - 'after the load: renders a: markerAt'
```

```yaml case
name: a part drawn as an item has its number so, passing over what is hidden
doenetML: |
    <problem><part name="a"><p>x</p><graph/></part><part name="b"><p hide>x</p><graph/></part><part name="c"><div><graph/></div></part><part name="d"><answer><choiceInput hide><choice credit="1">x</choice></choiceInput></answer></part><part name="e"><answer><choiceInput><choice credit="1">x</choice></choiceInput></answer></part></problem>
expect: { renders: { a: { markerAt: firstLine }, b: { markerAt: top }, c: { markerAt: top }, d: { markerAt: firstLine }, e: { markerAt: top } } }
```

```yaml case
name: a step held back has its number on the line of its message, and once shown where its content starts
doenetML: |
    <problems><cascade><problem name="a"><p>1+1? <answer name="x">2</answer></p></problem><problem name="b"><cascadeMessage>Later</cascadeMessage><graph/></problem></cascade></problems>
expect: { renders: { a: { markerAt: firstLine }, b: { markerAt: firstLine } } }
steps:
    - { do: typeMath, name: x, value: "2", expect: { renders: { b: { markerAt: firstLine } } } }
    - { do: submit, name: x, expect: { renders: { a: { markerAt: firstLine }, b: { markerAt: top } } } }
```
