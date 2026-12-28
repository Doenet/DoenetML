# `<lorem>`

What a `<lorem>` does: it writes filler text, random words, sentences or paragraphs, as many as it is
told. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`lorem.words-from-variant`, and under it the cases that check it, run on the JavaScript core and the
cells core. That the value of a choice holding a `<lorem>` is a text is in a case of TYPES-2.1.

Which words a variant gives isn't stated, and a case compares them with `«≠a»` only where several are
drawn, so that a repeat by chance is negligible.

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
    js: &f3
        ref: "#5066, #5059"
        reason: "the words come from the seeds written, and there is no warning"
        fails:
            - 'after step 2 (load) (variant 1): w shows'
            - 'after step 2 (load) (variant 1): no warning at "seeds=\"50 20 30\"" quoting ["uniqueVariants"]'
            - 'after step 3 (load) (variant 1): w shows'
            - 'after step 3 (load) (variant 1): no warning at "seeds=\"50 20 30\"" quoting ["uniqueVariants"]'
    cells: *f3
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
