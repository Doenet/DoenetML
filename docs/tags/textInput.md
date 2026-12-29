# `<textInput>`

What a `<textInput>` does: what it holds, what it shows and takes when it is bound to a text, a
number, a math or a boolean, what its properties are, its characters, words and list items
among them, and how it is drawn: `expanded`, `width` and `height`. This is a tag spec
([README](README.md)): each statement has an id from what it says, `textInput.value`, and under it
the cases that check it, run on the JavaScript core and the cells core. What every input shares is stated by the principles, and checked there, with text inputs
among their cases; a statement here names the principle:

- an input shows the value it is bound to, by a reference child or `bindValueTo` (both work; a child
  wins), or by text written as its content, a value written in place (#3620),
  and what the reader enters asks that value to change; an input bound to nothing follows its
  `prefill` until the reader enters a value, and a bound input's `prefill` isn't used; a
  binding that can never write is a warning at the input; a value refuses an entry it can't hold,
  and the input snaps back with no diagnostic (INTERACTION-1.1); a change travels back to what the
  author or reader set (INTERACTION-1.2), and a text of several pieces snaps back (INTERACTION-2.2);
- what is typed is its `immediateValue`, and becomes its `value` when the reader enters it; an
  entry the value refuses snaps back what is typed too; `valueChanged` and `immediateValueChanged`
  say whether the reader entered or typed (INTERACTION-1.8); an edit not entered is entered once
  the input can't be edited, at a reload among those times (SAVING-2.4);
- a bare reference to it is its value, and `<textInput extend="$ti"/>` is the input again
  (REFERENCES-1.3), with the same edit (INTERACTION-1.8);
- `disabled` and `fixed` take nothing the reader enters (INHERITANCE-1.4), and pass down from
  containers (INHERITANCE-1.5); its label is its `<label>` child, or its name with `labelIsName`
  (INHERITANCE-1.9);
- an `<updateValue>` sets it as an input would, `newValue` read as a text (ACTIONS-1.2,
  ACTIONS-1.3); a reload keeps what was entered (SAVING-2.1);
- an empty text input is the empty text, not a blank (VALUES-2.4); a text read as math keeps its
  own notation (VALUES-2.7), and a number reads it as a math does (VALUES-2.8);
- in an answer, it makes a text answer (ANSWERS-1.3), and nothing entered earns no credit
  (ANSWERS-1.9).

Open, and stated nowhere here: what a number is beyond the clear cases (#3501).

A result reads as the principle cases do: `shows` is what the document shows, where an input shows
its value in brackets, `[hello]`, and spaces aren't compared, and a reference check is a reference's
exact `value`, a text compared character by character.

## The value

### textInput.value: a text input holds a text, the empty text unless `prefill` gives one

**Statement.** A `<textInput>` bound to nothing holds a text: what the reader entered (the empty
text, when they clear it and enter that), starting from its `prefill`, which it follows until the
reader enters a value (INTERACTION-1.1), or the empty text when it has none (VALUES-2.4). `$ti` and `$ti.value` are that
text (REFERENCES-1.3). What the reader types is held as a text, so characters DoenetML would read
as markup (`<`, `&`) are only characters. The spaces the reader types are kept, at its ends and in
runs: they are what was typed, and the one space a `<text>` has for a run is of what an author writes (VALUES-2.10,
#3624). A reload keeps what was entered (SAVING-2.1). A text input bound to a value shows that value instead
(INTERACTION-1.1, textInput.bound). A `<math>` or a `<number>` reading it reads what it holds as
text written there: a `<number>` is `NaN` while that isn't a number, with no diagnostic
(VALUES-2.8), and a blank while a math reads it as one, as it reads the empty text and LaTeX
(VALUES-2.3, VALUES-2.7).

```yaml case
name: a text input starts from its prefill, or empty, and holds what is entered
doenetML: <textInput name="ti" prefill="hello"/><textInput name="e"/><p name="p">$ti|$e|</p>
expect:
    shows: "[hello] [] hello||"
    references:
        - { ref: $ti, value: hello }
        - { ref: $ti.value, value: hello }
        - { ref: $e, value: "" }
steps:
    - do: typeText
      name: e
      value: Hi, there!
      expect:
          shows: "[hello] [Hi, there!] hello|Hi, there!|"
          references:
              - { ref: $e.value, value: "Hi, there!" }
    - do: typeText
      name: ti
      value: "#1 & 2 <a>"
      expect:
          shows: "[#1 & 2 <a>] [Hi, there!] #1 & 2 <a>|Hi, there!|"
          references:
              - { ref: $ti, value: "#1 & 2 <a>" }
    - do: reload
      expect:
          shows: "[#1 & 2 <a>] [Hi, there!] #1 & 2 <a>|Hi, there!|"
    - do: typeText
      name: e
      value: ""
      expect:
          shows: "[#1 & 2 <a>] [] #1 & 2 <a>||"
          references:
              - { ref: $e, value: "" }
```

```yaml case
name: the spaces a reader types are kept in the value
doenetML: <textInput name="ti"/><p name="p">$ti.numCharacters</p>
expect: { shows: "[] 0" }
steps:
    - do: typeText
      name: ti
      value: "  a   b  "
      expect:
          shows: "[a b] 9"
          references:
              - { ref: $ti, value: "  a   b  " }
```

```yaml case
name: an extend of a text input holds the same value, and an empty entry in it empties both
principle: [INTERACTION-1.8]
doenetML: <textInput name="ti" prefill="abcd"/><textInput name="tc" extend="$ti"/><p name="p">$ti|$tc|</p>
expect: { shows: "[abcd] [abcd] abcd|abcd|" }
steps:
    - do: editText
      name: ti
      value: abc
      expect:
          shows: "[abc] [abc] abcd|abcd|"
          references:
              - { ref: $tc.value, value: abcd }
    - do: typeText
      name: ti
      value: abc
      expect:
          shows: "[abc] [abc] abc|abc|"
          references:
              - { ref: $tc.value, value: abc }
    - do: editText
      name: tc
      value: ""
      expect:
          shows: "[] [] abc|abc|"
          references:
              - { ref: $ti.immediateValue, value: "" }
              - { ref: $ti, value: abc }
    - do: typeText
      name: tc
      value: ""
      expect:
          shows: "[] [] ||"
          references:
              - { ref: $ti, value: "" }
              - { ref: $tc.value, value: "" }
```

```yaml case
name: a number and a math read what a text input holds as text written there
principle: [VALUES-2.8]
doenetML: <textInput name="ti" prefill="4/2"/><p name="p"><math>$ti</math>|<number>$ti</number></p>
expect: { shows: "[4/2] \\frac{4}{2}|2" }
steps:
    - do: typeText
      name: ti
      value: 1/4
      expect: { shows: "[1/4] \\frac{1}{4}|0.25" }
    - do: typeText
      name: ti
      value: 2^3
      expect: { shows: "[2^3] 2^{3}|8" }
    - do: typeText
      name: ti
      value: xy
      expect: { shows: "[xy] x y|NaN" }
    - do: typeText
      name: ti
      value: \frac{6}{2}
      expect: { shows: "[\\frac{6}{2}] ＿|＿" }
    - do: typeText
      name: ti
      value: ""
      expect: { shows: "[] ＿|＿" }
expectedFailures:
    js:
        ref: "#4365"
        reason: "an info i0053 at the <number> while the input holds a text that isn't a number, or is empty; and NaN, not a blank, for a text a math reads as a blank, LaTeX or the empty text (#3210)"
        fails:
            - 'after step 3 (typeText): unexpected info doenet-i0053 at "<number>$ti</number>"'
            - "after step 4 (typeText): shows"
            - 'after step 4 (typeText): unexpected info doenet-i0053 at "<number>$ti</number>"'
            - "after step 5 (typeText): shows"
            - 'after step 5 (typeText): unexpected info doenet-i0053 at "<number>$ti</number>"'
```

```yaml case
name: what a text input holds is read as LaTeX through a text with isLatex, by a math and a number
principle: [VALUES-2.7, VALUES-2.8]
doenetML: <textInput name="ti" prefill="\frac{6}{2}"/><p name="p"><math><text extend="$ti.value" isLatex/></math>|<number><text extend="$ti.value" isLatex/></number></p>
expect: { shows: "[\\frac{6}{2}] \\frac{6}{2}|3" }
steps:
    - do: typeText
      name: ti
      value: \frac{1}{4}
      expect: { shows: "[\\frac{1}{4}] \\frac{1}{4}|0.25" }
    - do: typeText
      name: ti
      value: xy
      expect: { shows: "[xy] x y|NaN" }
expectedFailures:
    js:
        ref: "#4365"
        reason: "NaN for xy, with an info i0053 at the <number>"
        fails:
            - 'after step 2 (typeText): unexpected info doenet-i0053 at "<number><text extend=\"$ti.value\" isLatex/></number>"'
```

### textInput.bound: bound to a number, a math or a boolean, it shows the value as a text and writes what is entered back as that type

**Statement.** A text input bound to a text shows it and changes it (INTERACTION-1.1). Bound to a
`<number>` or an `<integer>`, it shows the number as a text, and an entry is read as the number's
content would be written (#3624): one that is a number sets it, `2/4` as `0.5`; an `<integer>` takes
a number that isn't an integer rounded to the nearest integer, and the input shows it rounded; an
entry that isn't a number, the empty entry, one that doesn't parse and one in LaTeX among them, is
refused: the input snaps back, with no diagnostic (INTERACTION-1.1). Bound to a `<math>`, it shows
the math as its `text` (math.latex-text), and an entry is read as the math's content is, in text
notation (math.notation); one that doesn't parse, or is LaTeX, a math input's notation, is refused. Bound to a `<boolean>`, it shows the word `true` or `false`, and takes the texts a
boolean takes (boolean.change).

```yaml case
name: bound to a text by bindValueTo, or by a child beside a bindValueTo, it and an extend of it show the text, and an entry in either changes it
principle: [INTERACTION-1.1]
doenetML: |
    <text name="t">hello there</text><textInput name="b" bindValueTo="$t"/><textInput name="bc" extend="$b"/>
    <text name="k">ignore me</text><text name="u">hi</text><textInput name="w" bindValueTo="$k">$u</textInput><textInput name="wc" extend="$w"/>
expect: { shows: "hello there [hello there] [hello there] ignore me hi [hi] [hi]" }
steps:
    - do: typeText
      name: bc
      value: bye now
      expect: { shows: "bye now [bye now] [bye now] ignore me hi [hi] [hi]" }
    - do: typeText
      name: b
      value: again
      expect: { shows: "again [again] [again] ignore me hi [hi] [hi]" }
    - do: typeText
      name: wc
      value: yo
      expect: { shows: "again [again] [again] ignore me yo [yo] [yo]" }
    - do: typeText
      name: w
      value: so
      expect: { shows: "again [again] [again] ignore me so [so] [so]" }
```

```yaml case
name: bound by bindValueTo to a text of several pieces, what is typed is its immediate value until entered, and the entry snaps back
principle: [INTERACTION-1.8, INTERACTION-2.2]
doenetML: <text name="t">can't <text>update</text> <text>me</text></text><textInput name="ti" bindValueTo="$t"/>
expect:
    shows: "can't update me [can't update me]"
    diagnostics:
        - { level: warning, marks: <textInput name="ti" bindValueTo="$t"/>, quotes: [$t] }
steps:
    - do: editText
      name: ti
      value: disappear
      expect:
          shows: "can't update me [disappear]"
          references:
              - { ref: $ti, value: "can't update me" }
              - { ref: $t, value: "can't update me" }
          diagnostics:
              - { level: warning, marks: <textInput name="ti" bindValueTo="$t"/>, quotes: [$t] }
    - do: typeText
      name: ti
      value: disappear
      expect:
          shows: "can't update me [can't update me]"
          references:
              - { ref: $ti.immediateValue, value: "can't update me" }
              - { ref: $t, value: "can't update me" }
          diagnostics:
              - { level: warning, marks: <textInput name="ti" bindValueTo="$t"/>, quotes: [$t] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding: the input snaps back silently"
        fails:
            - 'after the load: no warning at "<textInput name=\"ti\" bindValueTo=\"$t\"/>"'
            - 'after step 1 (editText): no warning at "<textInput name=\"ti\" bindValueTo=\"$t\"/>"'
            - 'after step 2 (typeText): no warning at "<textInput name=\"ti\" bindValueTo=\"$t\"/>"'
```

```yaml case
name: bound to a number, it takes an entry read as a number's content, and refuses any other; an integer takes one rounded
doenetML: <number name="n">3</number><textInput name="ti">$n</textInput><integer name="k">3</integer><textInput name="tk">$k</textInput>
expect: { shows: "3 [3] 3 [3]" }
steps:
    - do: typeText
      name: ti
      value: "5"
      expect:
          shows: "5 [5] 3 [3]"
          references:
              - { ref: $n, value: 5 }
    - do: typeText
      name: ti
      value: x
      expect: { shows: "5 [5] 3 [3]" }
    - do: typeText
      name: ti
      value: ""
      expect: { shows: "5 [5] 3 [3]" }
    - do: typeText
      name: tk
      value: "5.5"
      expect:
          shows: "5 [5] 6 [6]"
          references:
              - { ref: $k, value: 6 }
    - do: typeText
      name: ti
      value: "2/4"
      expect:
          shows: "0.5 [0.5] 6 [6]"
          references:
              - { ref: $n, value: 0.5 }
    - do: typeText
      name: ti
      value: "(1"
      expect: { shows: "0.5 [0.5] 6 [6]" }
    - do: typeText
      name: ti
      value: \frac{1}{4}
      expect: { shows: "0.5 [0.5] 6 [6]" }
expectedFailures:
    js:
        ref: "#3202"
        reason: "the empty entry is taken as 0"
        fails:
            - "after step 3 (typeText): shows"
            - "after step 4 (typeText): shows"
```

```yaml case
name: bound to a math, it shows the math's text, an entry is read in text notation, and one that doesn't parse or is LaTeX is refused
doenetML: <math name="m">x+1</math><textInput name="ti">$m</textInput>
expect:
    shows: "x + 1 [x + 1]"
    references:
        - { ref: $ti, value: "x + 1" }
steps:
    - do: typeText
      name: ti
      value: y+2z
      expect:
          shows: "y + 2 z [y + 2 z]"
          references:
              - { ref: $m, value: y+2z }
    - do: typeText
      name: ti
      value: "(1,2"
      expect: { shows: "y + 2 z [y + 2 z]" }
    - do: typeText
      name: ti
      value: \frac{a}{b}
      expect: { shows: "y + 2 z [y + 2 z]" }
```

## Properties

### textInput.properties: `value`, `text` and `immediateValue` are texts, and `prefill` is the text it starts from

**Statement.** `$ti.value` and `$ti.text` are the text the input holds, and `$ti.immediateValue` what
is in it as the reader types (INTERACTION-1.8). `$ti.prefill` is its `prefill`, the empty text where
it isn't written (PROPERTIES-2.1), whatever the reader enters. `valueChanged` and
`immediateValueChanged` are INTERACTION-1.8's; `label` is INHERITANCE-1.9's.

```yaml case
name: value and text are the text, and prefill stays what was written
doenetML: <textInput name="ti" prefill="hi"/><textInput name="e"/>
expect:
    shows: "[hi] []"
    references:
        - { ref: $ti.value, value: hi }
        - { ref: $ti.text, value: hi }
        - { ref: $ti.immediateValue, value: hi }
        - { ref: $ti.prefill, value: hi }
        - { ref: $e.text, value: "" }
        - { ref: $e.prefill, value: "" }
steps:
    - do: typeText
      name: ti
      value: yo
      expect:
          shows: "[yo] []"
          references:
              - { ref: $ti.value, value: yo }
              - { ref: $ti.text, value: yo }
              - { ref: $ti.prefill, value: hi }
```

```yaml case
name: an input that follows another as it is typed into or entered isn't marked changed, and what is typed in it reaches the other only when entered
principle: [INTERACTION-1.8]
doenetML: <textInput name="a"/><textInput name="c" bindValueTo="$a"/><textInput name="p" prefill="apple"/><textInput name="q">$p.immediateValue</textInput>
expect: { shows: "[] [] [apple] [apple]" }
steps:
    - do: editText
      name: p
      value: cherry
      expect:
          shows: "[] [] [cherry] [cherry]"
          references:
              - { ref: $q, value: cherry }
              - { ref: $q.valueChanged, value: false }
              - { ref: $q.immediateValueChanged, value: false }
    - do: typeText
      name: a
      value: banana
      expect:
          shows: "[banana] [banana] [cherry] [cherry]"
          references:
              - { ref: $c, value: banana }
              - { ref: $c.valueChanged, value: false }
              - { ref: $c.immediateValueChanged, value: false }
    - do: editText
      name: q
      value: eggplant
      expect:
          shows: "[banana] [banana] [cherry] [eggplant]"
          references:
              - { ref: $p, value: apple }
              - { ref: $p.immediateValue, value: cherry }
              - { ref: $q, value: cherry }
```

### textInput.characters: `numCharacters` and `characters` count what a reader sees as characters

**Statement.** `$ti.characters` is the list of the characters of the text the input holds, as a
reader sees them: a letter, a space, a punctuation mark, an emoji with its modifiers (`👍🏽` is one).
`$ti.numCharacters` counts them; an empty input has none. They follow what the reader enters. Each
entry is reached by its index (PROPERTIES-1.5), and the list shows as a list does (LISTS-1.1).

```yaml case
name: the characters of what a text input holds, a space and an emoji among them
doenetML: <textInput name="ti" prefill="Hi 👍🏽"/><p name="p">$ti.characters</p>
expect:
    shows: "[Hi 👍🏽] H, i, , 👍🏽"
    references:
        - { ref: $ti.numCharacters, value: 4 }
        - { ref: "$ti.characters[3]", value: " " }
        - { ref: "$ti.characters[4]", value: 👍🏽 }
steps:
    - do: typeText
      name: ti
      value: ab
      expect:
          shows: "[ab] a, b"
          references:
              - { ref: $ti.numCharacters, value: 2 }
    - do: typeText
      name: ti
      value: ""
      expect:
          shows: "[]"
          references:
              - { ref: $ti.numCharacters, value: 0 }
```

### textInput.words: `numWords` and `words` are the words spaces separate

**Statement.** `$ti.words` is the list of the words of the text the input holds, which the spaces in
it separate, and `$ti.numWords` counts them: `Hello there now` has the words `Hello`, `there` and
`now`. A word keeps the punctuation written in it: `Hi, you!` has the words `Hi,` and `you!`. An
empty input has no words: `numWords` is `0` (#3583). They follow what the reader enters. Each entry
is reached by its index (PROPERTIES-1.5).

```yaml case
name: the words of what a text input holds, punctuation kept, and an empty input has none
doenetML: <textInput name="ti" prefill="Hello there now"/><textInput name="e"/><p name="p">$ti.numWords $e.numWords</p>
expect:
    shows: "[Hello there now] [] 3 0"
    references:
        - { ref: "$ti.words[1]", value: Hello }
        - { ref: "$ti.words[2]", value: there }
        - { ref: "$ti.words[3]", value: now }
steps:
    - do: typeText
      name: ti
      value: Hi, you!
      expect:
          shows: "[Hi, you!] [] 2 0"
          references:
              - { ref: "$ti.words[1]", value: "Hi," }
              - { ref: "$ti.words[2]", value: you! }
    - do: typeText
      name: ti
      value: "great big   red dog"
      expect:
          shows: "[great big   red dog] [] 4 0"
          references:
              - { ref: "$ti.words[3]", value: red }
              - { ref: "$ti.words[4]", value: dog }
expectedFailures:
    js:
        ref: "#3583"
        reason: "an empty input has one word: numWords is 1"
        fails:
            - "after the load: shows"
            - "after step 1 (typeText): shows"
            - "after step 2 (typeText): shows"
```

### textInput.list: `numListItems` and `list` are the items commas outside brackets separate

**Statement.** `$ti.list` is the list of the items of the text the input holds, which the commas
outside matching brackets in it separate, each with the spaces around it trimmed, and
`$ti.numListItems` counts them: `black cat, green goblin` has the items `black cat` and
`green goblin`. Brackets keep what is in them together: `(great, big) red dog` is one item. The
brackets are LISTS-1.6's, any closer closing any opener: `[1, 2), (3, 4]` has two items. Spaces never separate items: `a b`, with no
comma, is one item. An empty input has no items: `numListItems` is `0` (#3583, #3585). They follow
what the reader enters. Each entry is reached by its index (PROPERTIES-1.5), the list shows as a list
does (LISTS-1.1), and a `<list>` of texts that reads it has its items as entries.

```yaml case
name: the list items of what a text input holds, split at commas outside brackets, any closer closing any opener, never at spaces
doenetML: |
    <textInput name="ti" prefill="black cat, green goblin, (great, big) red dog"/><textInput name="e"/>
    <p name="p">$ti.numListItems $e.numListItems</p><list type="text" name="l">$ti.list</list>
expect:
    shows: "[black cat, green goblin, (great, big) red dog] [] 3 0 black cat, green goblin, (great, big) red dog"
    references:
        - { ref: "$ti.list[1]", value: black cat }
        - { ref: "$ti.list[2]", value: green goblin }
        - { ref: "$ti.list[3]", value: "(great, big) red dog" }
        - { ref: $l.numItems, value: 3 }
steps:
    - do: typeText
      name: ti
      value: a b
      expect:
          shows: "[a b] [] 1 0 a b"
          references:
              - { ref: "$ti.list[1]", value: a b }
              - { ref: $l.numItems, value: 1 }
    - do: typeText
      name: ti
      value: "[1, 2), (3, 4]"
      expect:
          shows: "[[1, 2), (3, 4]] [] 2 0 [1, 2), (3, 4]"
          references:
              - { ref: "$ti.list[1]", value: "[1, 2)" }
              - { ref: "$ti.list[2]", value: "(3, 4]" }
              - { ref: $l.numItems, value: 2 }
    - do: typeText
      name: ti
      value: "black cat,   green  goblin,great big   red dog"
      expect:
          shows: "[black cat,   green  goblin,great big   red dog] [] 3 0 black cat, green  goblin, great big   red dog"
          references:
              - { ref: "$ti.list[1]", value: black cat }
              - { ref: "$ti.list[2]", value: green  goblin }
              - { ref: "$ti.list[3]", value: great big   red dog }
              - { ref: $l.numItems, value: 3 }
expectedFailures:
    js:
        ref: "#3583"
        reason: "split at every comma, brackets or not: four items, the third `(great`; an empty input has one item"
        fails:
            - "after the load: shows"
            - "after the load: $ti.list[3] is"
            - "after the load: $l.numItems is"
            - "after step 1 (typeText): shows"
            - "after step 2 (typeText): shows"
            - "after step 2 (typeText): $ti.list[1] is"
            - "after step 2 (typeText): $ti.list[2] is"
            - "after step 2 (typeText): $l.numItems is"
            - "after step 3 (typeText): shows"
```

## Presentation

How a text input is drawn is read through what it `renders` ([README](README.md)): whether it is
`expanded`, and its `width` and `height`, each as the length it is drawn at (`300px`, `50%`,
`10em`). How a size is read, its defaults among them, is as decided on #2995.

### textInput.expanded: `expanded` draws a box of several lines, which takes text the same way

**Statement.** With `expanded`, a text input is drawn as a box of several lines, room for a longer
response such as an essay; without it, it is a one-line field. Nothing else changes: the reader types
and enters the same way, what is typed, its line breaks among them, is the text it holds, and
everything said of a text input holds of it. `$ti.expanded` says which form it has, `false` where
it isn't written (PROPERTIES-2.1). An `<answer expanded>` makes the text input written in it
expanded, unless the input writes its own `expanded`, and the answer's `expanded` property is
`true`; the input an answer adds has no name a case can reach, so how it is drawn isn't checked
here. An extend or a copy has its source's `expanded`, and one written on it replaces it
(REFERENCES-1.5, COPIES-1.9).

```yaml case
name: an expanded input is a box of several lines, holds what is typed, line breaks and all, and an extend may change its form
doenetML: |
    <textInput name="ti" expanded/><textInput name="e"/>
    <textInput name="x" extend="$ti"/><textInput name="y" extend="$ti" expanded="false"/>
    <p name="p">$ti.expanded $e.expanded $x.expanded $y.expanded</p>
expect:
    shows: "[] [] [] [] true false true false"
    renders:
        ti: { expanded: true }
        e: { expanded: false }
        x: { expanded: true }
        y: { expanded: false }
steps:
    - do: typeText
      name: ti
      value: "First line.\nSecond line."
      expect:
          shows: "[First line.\nSecond line.] [] [First line.\nSecond line.] [First line.\nSecond line.] true false true false"
          references:
              - { ref: $ti, value: "First line.\nSecond line." }
```

```yaml case
name: an expanded answer's text input is expanded, unless the input says otherwise, and the answer's expanded is true
doenetML: |
    <answer name="a" type="text" expanded>hello there</answer>
    <answer name="b" expanded><textInput name="t"/><award><when>$t = hi</when></award></answer>
    <answer name="c" expanded><textInput name="u" expanded="false"/><award><when>$u = hi</when></award></answer>
expect:
    shows: "[answer] [answer] [answer]"
    renders:
        t: { expanded: true }
        u: { expanded: false }
    references:
        - { ref: $a.expanded, value: true }
        - { ref: $t.expanded, value: true }
        - { ref: $u.expanded, value: false }
```

### textInput.size: `width` sets how wide the box is, and `height` how tall an expanded one is

**Statement.** `width` sets the width the input's box is drawn at: a length, or, for an expanded
input, a share of the width available to it, written `50%`. `height` sets the height of an expanded
input's box, a length. As decided on #2995:

- Where none is written, a one-line input is 100px wide, and an expanded one is 100% wide and
  120px tall.
- A length is a number of pixels, written `300px` or as a bare number, `300`. One in `in`, `cm`,
  `mm` or `pt` is converted to pixels at CSS's ratios (`2in` is `192px`, `2.54cm` is `96px`), and
  one in `em` is a multiple of the font size, as in CSS.
- A size that can't be used is an error at the attribute, and the input is made as if it weren't
  written (ATTRIBUTES-1.1, DIAGNOSTICS-2.8): one that isn't a size (`abc`), a negative one (`-20px`), a
  percentage over 100%, or a percentage `height`, which a page that grows to fit its content gives
  nothing to be a share of. One a reference fixes (`$neg px`, with `neg` always -20) is a warning
  there instead (DIAGNOSTICS-2.2).
- A size that does nothing as written is a warning at the attribute that says what reads it
  (DIAGNOSTICS-2.8): a `height` on a one-line input, which is drawn one line tall whatever its
  `height`; and a percentage `width` on a one-line input, whose line closes around the input,
  so the share would be of a box whose width depends on the input.
- `$ti.width` and `$ti.height` show the size in its normal form (`300px`, `50%`), and their value
  is that text, so one can be written into another size (PROPERTIES-2.1).

An extend or a copy has its source's sizes, and one written on it replaces its source's
(REFERENCES-1.5, COPIES-1.9).

```yaml case
name: an expanded input is drawn at the width and height written, in pixels or as a share of the width
doenetML: |
    <textInput name="a" expanded width="600px" height="200px"/>
    <textInput name="b" expanded width="50%" height="300px"/>
    <textInput name="c" width="250px"/>
expect:
    shows: "[] [] []"
    renders:
        a: { expanded: true, width: "600px", height: "200px" }
        b: { expanded: true, width: "50%", height: "300px" }
        c: { expanded: false, width: "250px" }
```

```yaml case
name: an extend or a copy has its source's sizes, and a size written on it replaces its source's
doenetML: |
    <textInput name="a" expanded width="400px" height="200px"/>
    <textInput name="x" extend="$a"/>
    <textInput name="y" copy="$a"/>
    <textInput name="z" extend="$a" width="60%" height="80px"/>
expect:
    shows: "[] [] [] []"
    renders:
        x: { expanded: true, width: "400px", height: "200px" }
        y: { expanded: true, width: "400px", height: "200px" }
        z: { expanded: true, width: "60%", height: "80px" }
```

```yaml case
name: a one-line input is one line tall, its height a warning
doenetML: <textInput name="a" width="200px" height="200px"/>
expect:
    shows: "[]"
    renders:
        a: { expanded: false, width: "200px" }
    diagnostics:
        - { level: warning, marks: height="200px" }
expectedFailures:
    js:
        ref: "#3976"
        reason: "height on a one-line input is read by nothing, with no warning"
        fails:
            - 'after the load: no warning at "height=\"200px\""'
```

```yaml case
name: where no size is written, a one-line input is 100px wide, and an expanded one 100% wide and 120px tall
doenetML: <textInput name="a"/><textInput name="b" expanded/>
expect:
    shows: "[] []"
    renders:
        a: { expanded: false, width: "100px" }
        b: { expanded: true, width: "100%", height: "120px" }
```

```yaml case
name: a bare number is pixels, and inches are converted to pixels
doenetML: <textInput name="a" width="300"/><textInput name="b" width="2in"/><textInput name="c" expanded height="1.5in"/>
expect:
    shows: "[] [] []"
    renders:
        a: { width: "300px" }
        b: { width: "192px" }
        c: { height: "144px" }
```

```yaml case
name: centimeters, millimeters and points are converted to pixels at CSS's ratios
doenetML: |
    <textInput name="a" expanded width="2.54cm" height="254mm"/>
    <textInput name="b" width="36pt"/>
expect:
    shows: "[] []"
    renders:
        a: { width: "96px", height: "960px" }
        b: { width: "48px" }
expectedFailures:
    js:
        ref: "#4007"
        reason: "cm, mm and pt are converted with rounded factors: 96.00005184px, 960.0005184px, 47.999999999988px"
        fails:
            - "after the load: renders a: width"
            - "after the load: renders a: height"
            - "after the load: renders b: width"
```

```yaml case
name: a size in em is a multiple of the font size, with no diagnostic
doenetML: <textInput name="t" expanded width="10em" height="3em"/>
expect:
    shows: "[]"
    renders:
        t: { width: "10em", height: "3em" }
expectedFailures:
    js:
        ref: "#1788"
        reason: "em is read as a multiple of 100%, so 10em and 3em are past 100% and capped there, with warnings"
        fails:
            - "after the load: renders t: width"
            - "after the load: renders t: height"
            - 'after the load: unexpected warning doenet-w0220 at "width=\"10em\""'
            - 'after the load: unexpected warning doenet-w0220 at "height=\"3em\""'
```

```yaml case
name: a size that can't be read is an error at the attribute, and the input is drawn as if it weren't written
doenetML: <textInput name="t" width="-20px"/><textInput name="u" width="abc"/><textInput name="v" expanded height="abc"/>
expect:
    shows: "[] ⟦⟧ [] ⟦⟧ [] ⟦⟧"
    renders:
        t: { width: "100px" }
        u: { width: "100px" }
        v: { width: "100%", height: "120px" }
    diagnostics:
        - { level: error, marks: width="-20px" }
        - { level: error, marks: width="abc" }
        - { level: error, marks: height="abc" }
expectedFailures:
    js:
        ref: "#3072, #2825"
        reason: "a size that can't be read is a warning, not an error; the input is drawn at its default; so no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "width=\"-20px\""'
            - 'after the load: no error at "width=\"abc\""'
            - 'after the load: no error at "height=\"abc\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"-20px\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"abc\""'
            - 'after the load: unexpected warning doenet-w0218 at "height=\"abc\""'
    cells:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: a percentage over 100% is an error at it, read as not written
doenetML: <textInput name="a" expanded width="150%"/>
expect:
    shows: "[] ⟦⟧"
    renders:
        a: { expanded: true, width: "100%" }
    diagnostics:
        - { level: error, marks: 'width="150%"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "read as 100% or ignored, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "width=\"150%\""'
            - 'after the load: unexpected warning doenet-w0220 at "width=\"150%\""'
    cells:
        ref: "#5234"
        reason: "read as 100% or ignored, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "width=\"150%\""'
            - 'after the load: unexpected warning doenet-w0220 at "width=\"150%\""'
```

```yaml case
name: a percentage height is an error at it, read as not written
doenetML: <textInput name="a" expanded height="50%"/>
expect:
    shows: "[] ⟦⟧"
    renders:
        a: { expanded: true }
    diagnostics:
        - { level: error, marks: 'height="50%"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "read as 100% or ignored, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "height=\"50%\""'
            - 'after the load: unexpected warning doenet-w0269 at "height=\"50%\""'
    cells:
        ref: "#5234"
        reason: "read as 100% or ignored, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "height=\"50%\""'
            - 'after the load: unexpected warning doenet-w0269 at "height=\"50%\""'
```

```yaml case
name: a percentage width on a one-line input is a warning
doenetML: <textInput name="a" width="50%"/>
expect:
    shows: "[]"
    renders:
        a: { expanded: false }
    diagnostics:
        - { level: warning, marks: width="50%" }
expectedFailures:
    js:
        ref: "#1791"
        reason: 'warned of only where expanded="false" is written: one not written can come from an <answer>'
        fails:
            - 'after the load: no warning at "width=\"50%\""'
```

```yaml case
name: a size shows in its normal form, and its value is that text, which another size can take
doenetML: |
    <textInput name="t" expanded width="300" height="2in"/>
    <textInput name="u" expanded width="$t.width" height="$t.height"/>
    <p name="p">$t.width $t.height $u.width</p>
expect:
    shows: "[] [] 300px 192px 300px"
    renders:
        u: { width: "300px", height: "192px" }
    references:
        - { ref: $t.width, value: 300px }
        - { ref: $t.height, value: 192px }
expectedFailures:
    js:
        ref: "#4006"
        reason: "a size property is a <componentSize>, which shows nothing; written into another size, it is read"
        fails:
            - "after the load: shows"
            - "after the load: $t.width is"
            - "after the load: $t.height is"
```

```yaml case
name: a size that can't be read, written on an extend, a copy or a copyWithState, is an error at it, and the size is the source's
principle: [DIAGNOSTICS-2.8, REFERENCES-1.5]
doenetML: |
    <textInput name="t" expanded width="300px"/>
    <textInput name="t1" extend="$t" width="wide"/>
    <textInput name="t2" copy="$t" width="-20px"/>
    <textInput name="t3" copyWithState="$t" width="300 furlongs"/>
expect:
    renders:
        t: { width: "300px" }
        t1: { width: "300px" }
        t2: { width: "300px" }
        t3: { width: "300px" }
    diagnostics:
        - { level: error, marks: width="wide" }
        - { level: error, marks: width="-20px" }
        - { level: error, marks: width="300 furlongs" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "a warning at each, not an error"
        fails:
            - 'after the load: no error at "width=\"wide\""'
            - 'after the load: no error at "width=\"-20px\""'
            - 'after the load: no error at "width=\"300 furlongs\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"wide\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"-20px\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"300 furlongs\""'
    cells:
        ref: "#5092"
        reason: "each is drawn at the default width, not the source's"
        fails:
            - 'after the load: renders t1: width'
            - 'after the load: renders t2: width'
            - 'after the load: renders t3: width'
```

```yaml case
name: a percentage over 100% written on an extend is an error at it, and the width is the source's
doenetML: |
    <textInput name="t" expanded width="300px"/>
    <textInput name="t1" extend="$t" width="150%"/>
expect:
    renders: { t1: { width: "300px" } }
    diagnostics: [{ level: error, marks: 'width="150%"' }]
expectedFailures:
    js:
        ref: "#5234"
        reason: "read as 100% or ignored, with a warning"
        fails:
            - "after the load: renders t1: width"
            - 'after the load: no error at "width=\"150%\""'
            - 'after the load: unexpected warning doenet-w0220 at "width=\"150%\""'
    cells:
        ref: "#5234"
        reason: "read as 100% or ignored, with a warning"
        fails:
            - "after the load: renders t1: width"
            - 'after the load: no error at "width=\"150%\""'
            - 'after the load: unexpected warning doenet-w0220 at "width=\"150%\""'
```

```yaml case
name: a size takes a number in scientific notation, a unit in any letter case and spaces before it, and a math holding a percentage or a number
doenetML: |
    <setup><math name="m">50%</math><math name="n">120</math></setup>
    <textInput name="t1" expanded width="1e2px"/><textInput name="t2" expanded width="2.5E1%"/>
    <textInput name="t3" expanded width="5 PX" height="1 In"/><textInput name="t4" expanded width="50 %" height="1 IN"/>
    <textInput name="t5" expanded width="$m"/><textInput name="t6" expanded width="$n"/>
expect:
    renders:
        t1: { width: "100px" }
        t2: { width: "25%" }
        t3: { width: "5px", height: "96px" }
        t4: { width: "50%", height: "96px" }
        t5: { width: "50%" }
        t6: { width: "120px" }
```

```yaml case
name: a size that reads an input, before a unit in any letter case or as a whole text, follows what is typed
principle: VALUES-1.1
doenetML: |
    <mathInput name="mi" prefill="6"/><textInput name="ti" prefill="5px"/>
    <textInput name="a" expanded width="$mi%"/><textInput name="b" expanded width="$mi PX" height="$mi In"/><textInput name="c" expanded width="$ti"/>
expect: { renders: { a: { width: "6%" }, b: { width: "6px", height: "576px" }, c: { width: "5px" } }, diagnostics: [{ level: info, marks: 'width="$mi%"' }, { level: info, marks: 'width="$mi PX"' }, { level: info, marks: 'height="$mi In"' }, { level: info, marks: 'width="$ti"' }] }
steps:
    - { do: typeMath, name: mi, value: "0.5", expect: { renders: { a: { width: "0.5%" }, b: { width: "0.5px", height: "48px" } } } }
    - { do: typeText, name: ti, value: "40%", expect: { renders: { c: { width: "40%" } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "width=\"$mi%\""'
            - 'no info at "width=\"$mi PX\""'
            - 'no info at "height=\"$mi In\""'
            - 'no info at "width=\"$ti\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "width=\"$mi%\""'
            - 'no info at "width=\"$mi PX\""'
            - 'no info at "height=\"$mi In\""'
            - 'no info at "width=\"$ti\""'
```

```yaml case
name: a width fixed through a reference that can't be used is a warning, and one written an error
principle: DIAGNOSTICS-2.2
doenetML: |
    <setup><number name="neg">-20</number></setup><textInput name="a" width="$neg px"/><textInput name="b" width="-20px"/>
expect: { renders: { a: { width: "100px" }, b: { width: "100px" } }, diagnostics: [{ level: warning, marks: 'width="$neg px"' }, { level: error, marks: 'width="-20px"' }] }
expectedFailures:
    js:
        ref: "#5252, #5234, #4043"
        reason: "no diagnostic for the size from a reference, and a warning for the one written"
        fails:
            - 'after the load: no warning at "width=\"$neg px\""'
            - 'after the load: no error at "width=\"-20px\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"-20px\""'
    cells:
        ref: "#5253"
        reason: "no warning for the size from a reference"
        fails:
            - 'after the load: no warning at "width=\"$neg px\""'
```

### textInput.label-position: `labelPosition` places the label before or after the box, before it by default

**Statement.** `labelPosition` says which side of its box a text input's label is on: `start` (the
default), before it, or `end`, after it, read in any letter case (ATTRIBUTES-1.1). Before is to its
left in a left-to-right document, and to its right in a right-to-left one; for an expanded box that
fills the width it is in, it is above, and after is below. A value from a reference is followed as
it changes (ATTRIBUTES-1.2). Another value is an error at `labelPosition`, which is read as not
written, and so is one that a value that can change gives, with an info at `labelPosition`, at load
(DIAGNOSTICS-2.8). `$tb.labelPosition` is the position used (PROPERTIES-2.1).

```yaml case
name: the label is before the box unless labelPosition places it, in any letter case
doenetML: |
    <textInput name="tb"><label>Side <m>x</m></label></textInput>
    <textInput name="tbS" labelPosition="start"><label>L</label></textInput>
    <textInput name="tbE" labelPosition="End"><label>L</label></textInput>
    <textInput name="tm"><label>Hello <math>a/b</math></label></textInput>
    <p name="p">$tb.labelPosition $tbS.labelPosition $tbE.labelPosition</p>
expect:
    showsOf:
        - { name: p, shows: "start start end" }
    renders:
        tb: { label: 'Side \(x\)', labelHasLatex: true, labelPosition: start }
        tbS: { label: L, labelHasLatex: false, labelPosition: start }
        tbE: { label: L, labelPosition: end }
        tm: { label: 'Hello \(\frac{a}{b}\)', labelHasLatex: true, labelPosition: start }
```

```yaml case
principle: ATTRIBUTES-1.2
name: a labelPosition read from a text input follows it
doenetML: |
    <textInput name="ti" prefill="end"/>
    <textInput name="tb" labelPosition="$ti"><label>L</label></textInput>
expect:
    renders:
        tb: { label: L, labelPosition: end }
    diagnostics:
        - { level: info, marks: 'labelPosition="$ti"' }
steps:
    - do: typeText
      name: ti
      value: start
      expect:
          renders:
              tb: { labelPosition: start }
    - do: typeText
      name: ti
      value: end
      expect:
          renders:
              tb: { labelPosition: end }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "labelPosition=\"$ti\""'
    cells:
        ref: "#4210"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "labelPosition=\"$ti\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a labelPosition that isn't one is an error at it, and is read as not written
doenetML: <textInput name="tb" labelPosition="middle"><label>L</label></textInput>
expect:
    shows: "[] ⟦⟧"
    renders:
        tb: { label: L, labelPosition: start }
    diagnostics:
        - { level: error, marks: labelPosition="middle" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"middle\""'
            - 'after the load: unexpected info doenet-i0048 at "<textInput name=\"tb\"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a labelPosition read from a text input is read as not written while it isn't one, with an info at load
doenetML: |
    <textInput name="ti" prefill="end"/>
    <textInput name="tb" labelPosition="$ti"><label>L</label></textInput>
expect:
    renders:
        tb: { label: L, labelPosition: end }
    diagnostics:
        - { level: info, marks: 'labelPosition="$ti"' }
steps:
    - do: typeText
      name: ti
      value: middle
      expect:
          renders:
              tb: { labelPosition: start }
    - do: typeText
      name: ti
      value: end
      expect:
          renders:
              tb: { labelPosition: end }
expectedFailures:
    js:
        ref: "#4210"
        reason: "the info is at the whole tag, and stays once the value is a position"
        fails:
            - 'no info at "labelPosition=\"$ti\""'
            - 'unexpected info doenet-i0048 at "<textInput name=\"tb\" labelPosition=\"$ti\"><label>L</label></textInput>"'
    cells:
        ref: "#4210"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "labelPosition=\"$ti\""'
```
