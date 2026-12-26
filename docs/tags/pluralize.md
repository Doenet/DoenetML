# `<pluralize>`

What a `<pluralize>` makes: its text, with a noun made plural when it should be. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

It is a text (VALUES-1.4): what it shares with other texts, and with a reference in its content,
is the principles' (VALUES-1.1). Which words are nouns, and their plurals, come from an English
word list, so a case keeps to common nouns.

## Plurals

### pluralize.noun: one noun is made plural, irregular plurals included

**Statement.** A pluralize of one noun shows its plural, with the common irregular plurals of
English (`mouse` is `mice`, `goose` is `geese`, `pony` is `ponies`).

```yaml case
name: one noun is made plural
doenetML: <p><pluralize>dog</pluralize>|<pluralize>mouse</pluralize>|<pluralize>bus</pluralize>|<pluralize>goose</pluralize>|<pluralize>pony</pluralize></p>
expect: { shows: "dogs|mice|buses|geese|ponies" }
```

### pluralize.count: a count and a noun: the noun is plural unless the count is 1

**Statement.** When its text is a count and then a noun, the noun is made plural unless the count is
`1`: `1 dog` and `one dog` stay, and `2 dog`, `zero dog`, `0.5 bus`, `-1 goose` and
`one thousand bus` are plural. A count is written in digits or in words. A count from a reference is
read as if written there (VALUES-1.1), and the plural follows it.

```yaml case
name: a count other than 1, in digits or words, makes the noun plural
doenetML: |
    <p><pluralize>one dog</pluralize>|<pluralize>two dog</pluralize>|<pluralize>zero dog</pluralize>|<pluralize>1 mouse</pluralize>|<pluralize>2 mouse</pluralize>|<pluralize>0 mouse</pluralize></p>
    <p><pluralize>one thousand bus</pluralize>|<pluralize>0.5 bus</pluralize>|<pluralize>1 bus</pluralize>|<pluralize>-1 goose</pluralize></p>
expect: { shows: "one dog|two dogs|zero dogs|1 mouse|2 mice|0 mice one thousand buses|0.5 buses|1 bus|-1 geese" }
```

```yaml case
principle: VALUES-1.1
name: a count from a reference is read as written, and followed
doenetML: |
    <textInput name="t" prefill="3"/>
    <p><pluralize>$t goose</pluralize></p>
expect: { shows: "[3] 3 geese" }
steps:
    - do: typeText
      name: t
      value: "1"
      expect: { shows: "[1] 1 goose" }
    - do: typeText
      name: t
      value: "three"
      expect: { shows: "[three] three geese" }
expectedFailures:
    cells:
        ref: "#3005"
        reason: "content that is not literal text is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<pluralize>$t goose</pluralize>"'
            - "after step 1 (typeText): shows"
            - 'after step 1 (typeText): unexpected error cells-unsupported at "<pluralize>$t goose</pluralize>"'
            - "after step 2 (typeText): shows"
            - 'after step 2 (typeText): unexpected error cells-unsupported at "<pluralize>$t goose</pluralize>"'
```

### pluralize.based-on-number: `basedOnNumber` decides instead of the count

**Statement.** With `basedOnNumber`, the noun is plural unless that number is `1`, whatever count
the text holds: `<pluralize basedOnNumber="3">1 mouse</pluralize>` is `1 mice`, and
`<pluralize basedOnNumber="1">2 mouse</pluralize>` is `2 mouse`. Read from a value, it follows it
(ATTRIBUTES-1.2).

```yaml case
name: basedOnNumber decides, whatever the count
doenetML: |
    <p><pluralize basedOnNumber="7">dog</pluralize>|<pluralize basedOnNumber="1">dog</pluralize>|<pluralize basedOnNumber="1.6">mouse</pluralize>|<pluralize basedOnNumber="0">bus</pluralize>|<pluralize basedOnNumber="-1">pony</pluralize></p>
    <p><pluralize basedOnNumber="3">one dog</pluralize>|<pluralize basedOnNumber="1">two dog</pluralize>|<pluralize basedOnNumber="3">1 mouse</pluralize>|<pluralize basedOnNumber="1">0 mouse</pluralize>|<pluralize basedOnNumber="2">0.5 bus</pluralize></p>
expect: { shows: "dogs|dog|mice|buses|ponies one dogs|two dog|1 mice|0 mouse|0.5 buses" }
```

```yaml case
principle: ATTRIBUTES-1.2
name: basedOnNumber from an input follows it, also after a reload
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p>$n <pluralize basedOnNumber="$n">cat</pluralize></p>
expect: { shows: "[1] 1 cat" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] 3 cats" }
    - do: reload
      expect: { shows: "[3] 3 cats" }
```

### pluralize.plural-form: `pluralForm` is the plural, put in place of the noun

**Statement.** With `pluralForm`, a noun that is to be plural is replaced by it, as written; one
that is to stay singular is kept. Its properties `pluralForm`, `basedOnNumber` and `value` are as
written and as shown.

```yaml case
name: pluralForm replaces a noun that is to be plural
doenetML: |
    <p><pluralize pluralForm="cheetahs">dog</pluralize>|<pluralize pluralForm="cheetahs">goose</pluralize>|<pluralize pluralForm="cheetahs">one dog</pluralize>|<pluralize pluralForm="cheetahs">two dog</pluralize>|<pluralize pluralForm="cheetahs">0.5 bus</pluralize>|<pluralize pluralForm="cheetahs">1 bus</pluralize></p>
    <p><pluralize basedOnNumber="1" pluralForm="x">dog</pluralize>|<pluralize basedOnNumber="1" pluralForm="cheetahs">two dog</pluralize>|<pluralize name="pz" basedOnNumber="2" pluralForm="rodents">mouse</pluralize> $pz.basedOnNumber $pz.pluralForm $pz.value</p>
expect: { shows: "cheetahs|cheetahs|one dog|two cheetahs|0.5 cheetahs|1 bus dog|two dog|rodents 2 rodents rodents" }
```

## Languages

### pluralize.english-only: in a document in another language, only `pluralForm` makes a plural

**Statement.** In a document written in another language than English (`lang` on its
`<document>`), a pluralize with no `pluralForm` shows its text unchanged, with a warning at it. With
`pluralForm`, a pluralize of one word shows `pluralForm`, or its text when `basedOnNumber` is 1.

```yaml case
name: in Spanish, the text is unchanged, with a warning, and pluralForm still works
doenetML: |
    <document lang="es"><p><pluralize>perro</pluralize>|<pluralize pluralForm="perros">perro</pluralize>|<pluralize pluralForm="perros" basedOnNumber="1">perro</pluralize></p></document>
expect:
    shows: "perro|perros|perro"
    diagnostics:
        - { level: warning, marks: "<pluralize>perro</pluralize>", code: doenet-w0111 }
expectedFailures:
    cells:
        ref: "#4935"
        reason: "the English plural is made in any language, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<pluralize>perro</pluralize>"'
```

## Open items

- **A word that isn't a noun**: not stated. Alone, or with `basedOnNumber` other than 1,
  `<pluralize>only</pluralize>` is `only` on the JavaScript core and `onlies` on the cells core.
  With `pluralForm`, both cores replace it.
- **A phrase of several counts and nouns**: not stated. The reference page describes one noun, or a
  count and a noun. The JavaScript core makes each noun plural by the count before it
  (`one dog three cat` is `one dog three cats`); the cells core refuses any text but one word or a
  count and a word (#3005).
- **A count and a word in another language, with `pluralForm`**: not stated. In a document with
  `lang="es"`, `<pluralize pluralForm="perros">1 perro</pluralize>` is `perros` on the JavaScript
  core, the count ignored, and `1 perro` on the cells core.
