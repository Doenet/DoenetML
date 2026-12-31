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
English (`mouse` is `mice`, `goose` is `geese`, `pony` is `ponies`). A word that isn't a noun, such as
`only`, stays as it is, with a count or `basedOnNumber` too.

```yaml case
name: one noun is made plural
doenetML: <p><pluralize>dog</pluralize>|<pluralize>mouse</pluralize>|<pluralize>bus</pluralize>|<pluralize>goose</pluralize>|<pluralize>pony</pluralize></p>
expect: { shows: "dogs|mice|buses|geese|ponies" }
```

```yaml case
name: a word that isn't a noun stays as it is
principle: [pluralize.count, pluralize.based-on-number]
doenetML: <p><pluralize>only</pluralize>, <pluralize basedOnNumber="2">only</pluralize>, <pluralize>2 only</pluralize></p>
expect: { shows: "only, only, 2 only" }
expectedFailures:
    cells:
        ref: "#5248, #3005"
        reason: "any word is made plural"
        fails:
            - "after the load: shows"
```

### pluralize.count: a count and a noun: the noun is plural unless the count is 1

**Statement.** When its text is a count and then a noun, the noun is made plural unless the count is
`1`: `1 dog` and `one dog` stay, and `2 dog`, `zero dog`, `0.5 bus`, `-1 goose` and
`one thousand bus` are plural. A count is written in digits or in words. A count from a reference is
read as if written there (VALUES-1.1), and the plural follows it. With several counts and nouns, each
noun follows the count before it: `one dog three cat` is `one dog three cats`.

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
```

```yaml case
name: of several counts and nouns, each noun follows the count before it
doenetML: <p><pluralize>one dog three cat</pluralize>, <pluralize>2 dog 1 cat</pluralize></p>
expect: { shows: "one dog three cats, 2 dogs 1 cat" }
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
expect: { shows: "[1] 1 cat", diagnostics: [{ level: info, marks: 'basedOnNumber="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] 3 cats" }
    - do: reload
      expect: { shows: "[3] 3 cats" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "basedOnNumber=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "basedOnNumber=\"$n\""'
```

### pluralize.plural-form: `pluralForm` is the plural, put in place of the noun

**Statement.** With `pluralForm`, a noun that is to be plural is replaced by it, as written; one
that is to stay singular is kept. A word alone that isn't a noun, such as `only`, is replaced too. Its
properties `pluralForm`, `basedOnNumber` and `value` are as written and as shown.

```yaml case
name: pluralForm replaces a noun that is to be plural
doenetML: |
    <p><pluralize pluralForm="cheetahs">dog</pluralize>|<pluralize pluralForm="cheetahs">goose</pluralize>|<pluralize pluralForm="cheetahs">one dog</pluralize>|<pluralize pluralForm="cheetahs">two dog</pluralize>|<pluralize pluralForm="cheetahs">0.5 bus</pluralize>|<pluralize pluralForm="cheetahs">1 bus</pluralize></p>
    <p><pluralize basedOnNumber="1" pluralForm="x">dog</pluralize>|<pluralize basedOnNumber="1" pluralForm="cheetahs">two dog</pluralize>|<pluralize name="pz" basedOnNumber="2" pluralForm="rodents">mouse</pluralize> $pz.basedOnNumber $pz.pluralForm $pz.value</p>
expect: { shows: "cheetahs|cheetahs|one dog|two cheetahs|0.5 cheetahs|1 bus dog|two dog|rodents 2 rodents rodents" }
```

```yaml case
# Pinned: both cores agree, and no principle decides it.
name: pluralForm replaces a word that isn't a noun too
doenetML: <p><pluralize pluralForm="ones">only</pluralize></p>
expect: { shows: ones }
```

## Languages

### pluralize.english-only: in a document in another language, only `pluralForm` makes a plural

**Statement.** In a document written in another language than English (`lang` on its
`<document>`), a pluralize with no `pluralForm` shows its text unchanged, with a warning at it. With
`pluralForm`, a pluralize of one word shows `pluralForm`, or its text when `basedOnNumber` is 1, and one of
a count and a word reads the count, as in English: `1 perro` stays, and `3 perro` is `3 perros`.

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

```yaml case
name: pluralForm in another language reads the count
doenetML: |
    <document lang="es"><p><pluralize pluralForm="perros">1 perro</pluralize>, <pluralize pluralForm="perros">3 perro</pluralize></p></document>
expect: { shows: "1 perro, 3 perros" }
expectedFailures:
    js:
        ref: "#5248"
        reason: "the count is ignored"
        fails:
            - "after the load: shows"
```

```yaml case
name: in a page's Spanish, pluralForm works, whatever number it is based on, and a regional English is English
locale: es
doenetML: <p><pluralize>gato</pluralize>|<pluralize pluralForm="lápices">lápiz</pluralize>|<pluralize pluralForm="lápices" basedOnNumber="3">lápiz</pluralize>|<pluralize pluralForm="lápices" basedOnNumber="1">lápiz</pluralize></p>
expect:
    shows: gato|lápices|lápices|lápiz
    diagnostics: [{ level: warning, marks: <pluralize>gato</pluralize>, code: doenet-w0111 }]
steps:
    - { do: load, doenetML: '<document lang="en-GB"><p><pluralize>cat</pluralize></p></document>', expect: { shows: cats, diagnostics: [] } }
expectedFailures:
    cells:
        ref: "#4935"
        reason: "the English plural is made in any language, with no warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<pluralize>gato</pluralize>"'
```
