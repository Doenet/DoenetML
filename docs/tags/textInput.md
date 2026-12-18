# `<textInput>`

What a `<textInput>` does: what it holds, what it shows and takes when it is bound to a text, a
number, a math or a boolean, and what its properties are, its characters, words and list items
among them. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`textInput.value`, and under it the cases that check it, run on the JavaScript core and the cells
core. What every input shares is stated by the principles, and checked there, with text inputs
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
runs: they are what was typed, and a `<text>`'s trimming is of what an author writes (VALUES-2.10,
#3624). A reload keeps what was entered (SAVING-2.1). A text input bound to a value shows that value instead
(INTERACTION-1.1, textInput.bound).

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
expectedFailures:
    cells:
        ref: "#2988"
        reason: "a text input has no numCharacters property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$ti.numCharacters"'
            - "after step 1 (typeText): shows"
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$ti.numCharacters"'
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
    cells:
        ref: "#3613"
        reason: "the input shows the number as an unrelated text, and an entry writes a meaningless number"
        fails:
            - "after the load: shows"
            - "after step 1 (typeText): shows"
            - "after step 1 (typeText): $n is"
            - "after step 2 (typeText): shows"
            - "after step 3 (typeText): shows"
            - "after step 4 (typeText): shows"
            - "after step 4 (typeText): $k is"
            - "after step 5 (typeText): shows"
            - "after step 5 (typeText): $n is"
            - "after step 6 (typeText): shows"
            - "after step 7 (typeText): shows"
            - "after a save and reload: <document> (the document's child 1)'s child 2 is"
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
expectedFailures:
    cells:
        ref: "#3613"
        reason: "the input shows nothing, its value is NaN, and an entry doesn't change the math"
        fails:
            - "after the load: shows"
            - "after the load: $ti is"
            - "after step 1 (typeText): shows"
            - "after step 1 (typeText): $m is"
            - "after step 2 (typeText): shows"
            - "after step 3 (typeText): shows"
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
expectedFailures:
    cells:
        ref: "#3611"
        reason: "a text input has no text or prefill property"
        fails:
            - "after the load: $ti.text is"
            - "after the load: $ti.prefill is"
            - "after the load: $e.text is"
            - "after the load: $e.prefill is"
            - "after step 1 (typeText): $ti.text is"
            - "after step 1 (typeText): $ti.prefill is"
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
expectedFailures:
    cells:
        ref: "#2988"
        reason: "a text input has no numCharacters or characters property"
        fails:
            - "after the load: shows"
            - "after the load: $ti.numCharacters is"
            - "after the load: $ti.characters[3] is"
            - "after the load: $ti.characters[4] is"
            - 'after the load: unexpected error cells-unknown-prop at "$ti.characters"'
            - "after step 1 (typeText): shows"
            - "after step 1 (typeText): $ti.numCharacters is"
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$ti.characters"'
            - "after step 2 (typeText): shows"
            - "after step 2 (typeText): $ti.numCharacters is"
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$ti.characters"'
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
expectedFailures:
    js:
        ref: "#3583"
        reason: "an empty input has one word: numWords is 1"
        fails:
            - "after the load: shows"
            - "after step 1 (typeText): shows"
    cells:
        ref: "#2988"
        reason: "a text input has no numWords or words property"
        fails:
            - "after the load: shows"
            - "after the load: $ti.words[1] is"
            - "after the load: $ti.words[2] is"
            - "after the load: $ti.words[3] is"
            - 'after the load: unexpected error cells-unknown-prop at "$ti.numWords"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.numWords"'
            - "after step 1 (typeText): shows"
            - "after step 1 (typeText): $ti.words[1] is"
            - "after step 1 (typeText): $ti.words[2] is"
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$ti.numWords"'
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$e.numWords"'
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
    cells:
        ref: "#2988"
        reason: "a text input has no numListItems or list property"
        fails:
            - "after the load: shows"
            - "after the load: $ti.list[1] is"
            - "after the load: $ti.list[2] is"
            - "after the load: $ti.list[3] is"
            - "after the load: $l.numItems is"
            - 'after the load: unexpected error cells-unknown-prop at "$ti.numListItems"'
            - 'after the load: unexpected error cells-unknown-prop at "$e.numListItems"'
            - 'after the load: unexpected error cells-unknown-prop at "$ti.list"'
            - "after step 1 (typeText): shows"
            - "after step 1 (typeText): $ti.list[1] is"
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$ti.numListItems"'
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$e.numListItems"'
            - 'after step 1 (typeText): unexpected error cells-unknown-prop at "$ti.list"'
            - "after step 2 (typeText): shows"
            - "after step 2 (typeText): $ti.list[1] is"
            - "after step 2 (typeText): $ti.list[2] is"
            - "after step 2 (typeText): $l.numItems is"
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$ti.numListItems"'
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$e.numListItems"'
            - 'after step 2 (typeText): unexpected error cells-unknown-prop at "$ti.list"'
```
