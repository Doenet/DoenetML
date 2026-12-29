# `<lorem>`

What a `<lorem>` does: it writes filler text, random words, sentences or paragraphs, as many as it is
told. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`lorem.words-from-variant`, and under it the cases that check it, run on the JavaScript core and the
cells core. That the value of a choice holding a `<lorem>` is a text is in a case of TYPES-2.1.

Which words a variant gives isn't stated, nor whether its words so far stay when it is told to write more or fewer, and a case compares them with `«≠a»` only where several are
drawn, so that a repeat by chance is negligible.

## How much

### lorem.count: `generateWords`, `generateSentences` or `generateParagraphs` is how many it writes

**Statement.** A `<lorem>` writes that many words or sentences where it is written, or that many paragraphs. The number may come
from an input, or from a section's number (PROPERTIES-1.4) before or after the section, and the lorem
writes as many as it is now, none for 0. Text written for one of them that isn't a number is an error at the attribute, and nothing is written (ATTRIBUTES-1.1). While the numbers it reads stay as they are, so do its words.
An index after it picks a word, a sentence or a paragraph. With none of the three it is an error at it (DIAGNOSTICS-2.1).

```yaml case
name: a lorem writes as many words and sentences as an input says, and none for 0
doenetML: |
    <mathInput name="n" prefill="3"/>
    <setup><text name="w"><lorem generateWords="$n"/></text><text name="t"><lorem generateSentences="$n" minWordsPerSentence="2" maxWordsPerSentence="2"/></text></setup>
    <p name="c">$w.numWords $t.numWords</p><p name="z">[<lorem generateWords="$n"/>]</p>
expect: { showsOf: [{ name: c, shows: 3 6 }] }
steps:
    - { do: typeMath, name: n, value: "5", expect: { showsOf: [{ name: c, shows: 5 10 }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: c, shows: 2 4 }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: z, shows: "[]" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: c, shows: 1 2 }] } }
    - { do: reload, expect: { showsOf: [{ name: c, shows: 1 2 }] } }
```

```yaml case
name: a lorem writes as many paragraphs as an input says, which a collect gathers
principle: collect.follows
doenetML: <mathInput name="n" prefill="3"/><section name="s"><title>T</title><lorem generateParagraphs="$n"/></section><setup><collect name="ps" from="$s" componentType="p"/></setup><p name="c">$ps.numItems</p>
expect: { showsOf: [{ name: c, shows: "3" }] }
steps:
    - { do: typeMath, name: n, value: "5", expect: { showsOf: [{ name: c, shows: "5" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: c, shows: "0" }] } }
expectedFailures:
    cells:
        ref: "#5507"
        reason: "the collect gathers none of them"
        fails:
            - 'after the load: c shows'
            - 'after step 1 (typeMath): c shows'
```

```yaml case
name: a section's number says how much, read before or after the section, and through a number
principle: PROPERTIES-1.4
doenetML: |
    <setup><text name="a"><lorem generateWords="$s.ownNumber"/></text></setup>
    <section><title>A</title></section><section name="s"><title>B</title></section>
    <setup><text name="b"><lorem generateWords="$s.sectionNumber"/></text><number name="k">$s.sectionNumber</number><text name="c"><lorem generateSentences="$k" minWordsPerSentence="3" maxWordsPerSentence="3"/></text></setup>
    <p name="n">$a.numWords $b.numWords $c.numWords</p>
expect: { showsOf: [{ name: n, shows: 2 2 6 }] }
```

```yaml case
name: a lorem told nothing is an error at it
principle: DIAGNOSTICS-2.1
doenetML: <p>[<lorem/>]</p>
expect: { shows: "[⟦⟧]", diagnostics: [{ level: error, marks: <lorem/> }] }
expectedFailures:
    js:
        ref: "#5557"
        reason: "nothing is written, with no error and no box"
        fails:
            - 'shows'
            - 'no error at "<lorem/>"'
    cells:
        ref: "#5557"
        reason: "nothing is written, with no error and no box"
        fails:
            - 'shows'
            - 'no error at "<lorem/>"'
```

```yaml case
name: a number of words that isn't a number is an error at it, and nothing is written
principle: [ATTRIBUTES-1.1, DIAGNOSTICS-2.8]
doenetML: <p>[<lorem generateWords="x"/>]</p>
expect: { shows: "[⟦⟧]", diagnostics: [{ level: error, marks: 'generateWords="x"' }] }
expectedFailures:
    js:
        ref: "#3072"
        reason: "nothing is written, with no error and no box"
        fails:
            - 'shows'
            - 'no error at "generateWords=\"x\""'
    cells:
        ref: "#5549"
        reason: "nothing is written, with no error and no box"
        fails:
            - 'shows'
            - 'no error at "generateWords=\"x\""'
```

```yaml case
name: the words stay when a value they don't read changes, or the same number is entered again, through a reload, and an index picks one of them
doenetML: |
    <mathInput name="n" prefill="6"/><mathInput name="k" prefill="1"/><p name="w"><lorem name="l" generateWords="$n"/></p><p name="i"><lorem name="m" generateWords="1"/>|$m[1]</p>
    <p name="j"><lorem name="o" generateSentences="2"/></p><p name="j2">$o[1] $o[2]</p><div name="d"><lorem name="q" generateParagraphs="2"/></div><div name="d2">$q[1]$q[2]</div>
expect: { showsOf: [{ name: w, shows: "«a»" }, { name: i, shows: "«i»|«i»" }, { name: j, shows: "«j»" }, { name: j2, shows: "«j»" }, { name: d, shows: "«d»" }, { name: d2, shows: "«d»" }] }
steps:
    - { do: typeMath, name: n, value: "6", expect: { showsOf: [{ name: w, shows: "«a»" }] } }
    - { do: typeMath, name: k, value: "2", expect: { showsOf: [{ name: w, shows: "«a»" }] } }
    - { do: reload, expect: { showsOf: [{ name: w, shows: "«a»" }, { name: i, shows: "«i»|«i»" }] } }
```

## Variants

### lorem.words-from-variant: the words come from the variant, and don't add to the variants there are

**Statement.** The words of a `<lorem>` come from the variant: they are the same in every load of it, and
stay when content that isn't random is added (CHOICES-1.7). They aren't a selection, so they don't add
to how many variants a document has (CHOICES-2.10): a document whose only random content is a `<lorem>`
has one. A variant's words come from its seed: the `seeds` written where the combinations aren't counted,
and `1`, `2`, `3` and so on where they are, so that `seeds` doesn't change them there
(`variantControl.seeds`).

```yaml case
name: a lorem alone gives one variant, and the same words, sentences and paragraphs in every load
doenetML: <p><lorem generateWords="6"/></p><p><lorem generateSentences="2"/></p><lorem generateParagraphs="2"/>
expect: { numVariants: 1, shows: "«a»" }
steps:
    - { do: load, expect: { shows: "«a»" } }
    - { do: load, variant: 2, expect: { variant: 1, shows: "«a»" } }
```

```yaml case
name: beside a select of three, a lorem adds no variants, and each variant has its own words
doenetML: <p name="w"><lorem generateWords="6"/></p><p name="p"><select>u v w</select></p>
expect: { numVariants: 3, showsOf: [{ name: w, shows: "«a»" }, { name: p, shows: "«p»" }] }
steps:
    - { do: load, expect: { showsOf: [{ name: w, shows: "«a»" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: w, shows: "«≠a»" }, { name: p, shows: "«≠p»" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: w, shows: "«a»" }] } }
```

```yaml case
principle: variantControl.seeds
name: a seed decides a lorem's words where the variants are not unique
doenetML: <variantControl numVariants="3" uniqueVariants="false" seeds="50 20 30"/><select>u v w</select><p name="w"><lorem generateWords="6"/></p>
variants: [1]
expect: { numVariants: 3, showsOf: [{ name: w, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, doenetML: '<variantControl numVariants="3" uniqueVariants="false" seeds="20 50 30"/><select>u v w</select><p name="w"><lorem generateWords="6"/></p>', expect: { showsOf: [{ name: w, shows: "«a»" }] } }
    - { do: load, variant: 1, doenetML: '<variantControl numVariants="3" uniqueVariants="false"/><select>u v w</select><p name="w"><lorem generateWords="6"/></p>', expect: { showsOf: [{ name: w, shows: "«≠a»" }] } }
```

```yaml case
principle: variantControl.seeds
name: where the combinations are counted, seeds doesn't change a lorem's words, which still differ from one variant to another
doenetML: <variantControl numVariants="3"/><select>u v w</select><p name="w"><lorem generateWords="6"/></p>
variants: [1]
expect: { numVariants: 3, showsOf: [{ name: w, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: w, shows: "«≠a»" }, { name: w, shows: "«b»" }] } }
    - { do: load, variant: 1, doenetML: &seeded '<variantControl numVariants="3" seeds="50 20 30"/><select>u v w</select><p name="w"><lorem generateWords="6"/></p>', expect: { showsOf: [{ name: w, shows: "«a»" }], diagnostics: &w [{ level: warning, marks: 'seeds="50 20 30"', quotes: ["uniqueVariants"] }] } }
    - { do: load, variant: 2, doenetML: *seeded, expect: { showsOf: [{ name: w, shows: "«b»" }], diagnostics: *w } }
expectedFailures:
    js:
        ref: "#5066, #5059"
        reason: "the words come from the seeds written, and there is no warning"
        fails:
            - 'after step 2 (load) (variant 1): w shows'
            - 'after step 2 (load) (variant 1): no warning at "seeds=\"50 20 30\"" quoting ["uniqueVariants"]'
            - 'after step 3 (load) (variant 1): w shows'
            - 'after step 3 (load) (variant 1): no warning at "seeds=\"50 20 30\"" quoting ["uniqueVariants"]'
```

```yaml case
principle: CHOICES-1.7
name: a solution, a group, a repeat and a section added around a lorem and selections change neither the words nor the selections
doenetML: |
    <p name="p"><selectFromSequence to="1000"/> <select>a b c d e f g h i j k l m n o p q r s t u v w x y z</select></p>
    <p name="w"><lorem generateWords="6"/></p>
    <section><variantControl/><p name="q"><selectFromSequence to="4"/></p></section>
variants: [1, 2]
expect: { showsOf: [{ name: p, shows: "«a»" }, { name: w, shows: "«b»" }, { name: q, shows: "«c»" }] }
steps:
    - do: load
      doenetML: |
          <solution>Hello</solution>
          <p name="p"><selectFromSequence to="1000"/> <select>a b c d e f g h i j k l m n o p q r s t u v w x y z</select></p>
          <group><p>one</p><p>two</p></group>
          <p name="w"><lorem generateWords="6"/></p>
          <repeat for="1 2 3 4" valueName="v" indexName="i"><p>$i, $v</p></repeat>
          <section><variantControl/><p name="q"><selectFromSequence to="4"/></p></section>
          <section><title>New section</title><p>content</p></section>
      expect: { showsOf: [{ name: p, shows: "«a»" }, { name: w, shows: "«b»" }, { name: q, shows: "«c»" }] }
```
