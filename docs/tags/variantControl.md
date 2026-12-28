# `<variantControl>`

What a `<variantControl>` does: it says how many variants a document, a problem or a section has, what
they are called, and which of them there are. This is a tag spec ([README](README.md)): each statement
has an id from what it says, `variantControl.num-variants` or `variantControl.names`, and under it the
cases that check it, run on the JavaScript core and the cells core.

A `<variantControl>` shows nothing. What a variant is, and what holds with or without a
`<variantControl>`, is stated by the principles, and isn't repeated here:
- a document loaded in a variant makes the same selections every time (CHOICES-1.6), and content that
  isn't random changes none of them (CHOICES-1.7);
- unique variants, the default, are different combinations of the document's selections, and the
  document has no more variants than combinations; what stops the count, and its info
  (CHOICES-2.10);
- which combination each variant gets, and a section with its own `<variantControl>` as one digit of
  the document's (CHOICES-2.11);
- an attribute that can't be followed (a reference, an empty `variantsToInclude`, a name written twice,
  a name that no variant has, names that exclude every variant) is an error at it, and the document
  loads (CHOICES-2.9), and an empty `numVariants` is read as not written, with a warning
  (DIAGNOSTICS-2.8);
- how a list of names is split: LISTS-1.6. Which option a variant's name picks:
  `select.option-select-for-variants`.

What a case checks of the variants, their number, their names and the one loaded, is what the core
tells the page that shows the document. A selection of one of a thousand numbers is written `«a»`.
With unique variants, two variants never draw the same, so `«≠a»` in another variant is certain.

## How many variants

### variantControl.num-variants: `numVariants` is how many variants there are, 100 unless it or `variantNames` is written

**Statement.** `numVariants="5"` gives a document five variants, or as many as there are combinations
of its selections, when those are fewer (CHOICES-2.10): `numVariants="10"` for a letter from `x` to
`z` gives three. With no `numVariants`, or no `<variantControl>`, it is 100, unless `variantNames` is
written: then it is the number of names, whether or not the combinations are counted (CHOICES-2.10). It
is read as any number is (ATTRIBUTES-1.1): `2+2` is 4, and a digit written as a character reference
(`&#51;`) is that digit. Written with no value, it is `true`, which is no number: an error at it, and
read as not written (CHOICES-2.9).

```yaml case
principle: CHOICES-2.10
name: numVariants gives that many variants, all different
doenetML: |
    <variantControl numVariants="3"/>
    <p name="p"><selectFromSequence from="1" to="1000"/></p>
expect: { numVariants: 3, variant: 1, shows: "«a»" }
steps:
    - { do: load, variant: 2, expect: { numVariants: 3, variant: 2, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { numVariants: 3, variant: 3, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }] } }
```

```yaml case
principle: CHOICES-2.10
name: there are no more variants than combinations, whatever numVariants asks for
doenetML: |
    <variantControl numVariants="10"/>
    <p name="p"><selectFromSequence type="letters" from="x" to="z"/></p>
expect: { numVariants: 3, variant: 1, shows: "«a»" }
steps:
    - { do: load, variant: 2, expect: { variant: 2, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { variant: 3, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }] } }
```

```yaml case
name: with no numVariants there are 100 variants, for combinations that are counted and for ten billion that aren't
doenetML: <p name="p"><selectFromSequence length="10000000000"/></p>
expect: { numVariants: 100, variant: 1, shows: "«a»" }
steps:
    # one of ten billion numbers, so a repeat by chance is negligible
    - { do: load, variant: 2, expect: { variant: 2, showsOf: [{ name: p, shows: "«≠a»" }] } }
    - { do: load, variant: 100, expect: { variant: 100 } }
    - { do: load, doenetML: '<p name="p"><selectFromSequence to="1000"/></p>', expect: { numVariants: 100 } }
    - { do: load, doenetML: '<variantControl/><p name="p"><selectFromSequence to="1000"/></p>', variant: 100, expect: { numVariants: 100, variant: 100 } }
```

```yaml case
principle: ATTRIBUTES-1.1
name: spaces around the number in numVariants do not count
doenetML: <variantControl numVariants=" 3 "/><selectFromSequence to="1000"/>
expect: { variantNames: [a, b, c] }
```

```yaml case
principle: ATTRIBUTES-1.1
name: a digit of numVariants written as a character reference is that digit
doenetML: <variantControl numVariants="&#x33;"/><selectFromSequence to="1000"/>
expect: { variantNames: [a, b, c] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="&#51;"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, b, c] } }
```

```yaml case
principle: ATTRIBUTES-1.1
name: a numVariants written as a sum is its value
doenetML: <variantControl numVariants="2+2"/><selectFromSequence to="1000"/>
expect: { numVariants: 4 }
expectedFailures:
    js:
        ref: "#5062"
        reason: "the attribute is ignored, with an error, so there are 100 variants"
        fails:
            - "after the load: the document has 100 variants"
            - 'after the load: unexpected error doenet-e0089 at "numVariants=\"2+2\""'
    cells:
        ref: "#5062"
        reason: "the attribute is ignored, so there are 100 variants"
        fails:
            - "after the load: the document has 100 variants"
```

### variantControl.num-variants-limits: `numVariants` is rounded to a whole number from 1 to 1000

**Statement.** A `numVariants` that isn't whole is rounded to the nearest whole number
(ATTRIBUTES-1.1). Below 1 it is 1, and above 1000 it is 1000, with a warning at the attribute.

```yaml case
name: numVariants that isn't whole is rounded
doenetML: <variantControl numVariants="3.5"/><selectFromSequence length="10000000000"/>
expect: { variantNames: [a, b, c, d] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3.4"/><selectFromSequence length="10000000000"/>', expect: { numVariants: 3 } }
```

```yaml case
name: a numVariants below 1 is 1 and one above 1000 is 1000, with a warning at it
doenetML: <variantControl numVariants="0"/><selectFromSequence length="10000000000"/>
expect: { variantNames: [a], diagnostics: [{ level: warning, marks: 'numVariants="0"' }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="-3.5"/><selectFromSequence length="10000000000"/>', expect: { variantNames: [a], diagnostics: [{ level: warning, marks: 'numVariants="-3.5"' }] } }
    - { do: load, doenetML: '<variantControl numVariants="10000"/><selectFromSequence length="10000000000"/>', expect: { numVariants: 1000, diagnostics: [{ level: warning, marks: 'numVariants="10000"' }] } }
    - { do: load, doenetML: '<variantControl numVariants="1"/><selectFromSequence length="10000000000"/>', expect: { numVariants: 1 } }
    - { do: load, doenetML: '<variantControl numVariants="1000"/><selectFromSequence length="10000000000"/>', expect: { numVariants: 1000 } }
expectedFailures:
    js:
        ref: "#5059"
        reason: "the number of variants is right, and there is no warning"
        fails: &nowarnFails
            - 'after the load: no warning at "numVariants=\"0\""'
            - 'after step 1 (load): no warning at "numVariants=\"-3.5\""'
            - 'after step 2 (load): no warning at "numVariants=\"10000\""'
    cells:
        ref: "#5059"
        reason: "the number of variants is right, and there is no warning"
        fails: *nowarnFails
```

### variantControl.unique-variants: with `uniqueVariants="false"` each variant draws on its own

**Statement.** With `uniqueVariants="false"` the document has `numVariants` variants, however few
combinations there are, so some may be alike. Written `uniqueVariants` or `uniqueVariants="true"`, it is
the default.

```yaml case
name: with uniqueVariants false there are more variants than combinations, and as many as combinations with it true or not written
doenetML: <variantControl numVariants="4" uniqueVariants="false"/><p><selectFromSequence from="5" to="5"/></p>
variants: [1, 4]
expect: { numVariants: 4, shows: "5" }
steps:
    - { do: load, doenetML: '<variantControl numVariants="4"/><p><selectFromSequence from="5" to="5"/></p>', expect: { numVariants: 1, shows: "5" } }
    - { do: load, doenetML: '<variantControl numVariants="4" uniqueVariants/><p><selectFromSequence from="5" to="5"/></p>', expect: { numVariants: 1, shows: "5" } }
    - { do: load, doenetML: '<variantControl uniqueVariants="false"/><p><selectFromSequence from="5" to="5"/></p>', expect: { numVariants: 100, shows: "5" } }
```

## The variant loaded

### variantControl.number-asked: a number past the variants there are goes around them again

**Statement.** The page that shows a document asks for a variant by its number, from 1. A number past
the last variant counts on from the first, and one below 1 counts back from the last: of five
variants, 6 and 101 are the first, 0 is the fifth and -52 the third. A document with one variant
loads it whatever number is asked for. A number that isn't whole is first rounded to the nearest, so
2.5 is the third, and what isn't a number loads the first. None of this has a diagnostic: what a page
asks for isn't something the document's author wrote.

```yaml case
name: a number past the variants goes around them, up or down
doenetML: |
    <variantControl numVariants="5"/>
    <p><selectFromSequence from="1" to="1000"/></p>
variants: [3, 103, -52]
expect: { variant: 3, shows: "«a»" }
steps:
    - { do: load, variant: 3, expect: { variant: 3, shows: "«a»" } }
    - { do: load, variant: 0, expect: { variant: 5, shows: "«≠a»" } }
```

```yaml case
name: among more combinations than are counted, a number past the variants goes around them, up or down, and each variant has its own draw
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <p name="p"><selectFromSequence length="10000000000"/></p>
variants: [1]
expect: { showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { variant: 2, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 12402, expect: { variant: 2, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: -2098, expect: { variant: 2, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: 7703, expect: { variant: 3, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }] } }
    - { do: load, variant: -326096, expect: { variant: 4, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }] } }
```

```yaml case
name: a number asked for that isn't whole is rounded to the nearest, and then goes around, with no diagnostic
doenetML: |
    <variantControl numVariants="5"/>
    <p><selectFromSequence from="1" to="1000"/></p>
variants: [3]
expect: { variant: 3, shows: "«c»" }
steps:
    - { do: load, variant: 2, expect: { variant: 2, shows: "«b»" } }
    - { do: load, variant: 2.5, expect: { variant: 3, shows: "«c»" } }
    - { do: load, variant: 2.48, expect: { variant: 2, shows: "«b»" } }
    - { do: load, variant: 2607.48, expect: { variant: 2, shows: "«b»" } }
expectedFailures:
    js:
        ref: "#5058"
        reason: "the number of the variant is right, but its draw is another one's, and there is an info that the number must be whole"
        fails:
            - 'after step 2 (load) (variant 3): shows'
            - 'after step 2 (load) (variant 3): unexpected info doenet-i0011 at ""'
            - 'after step 3 (load) (variant 3): shows'
            - 'after step 3 (load) (variant 3): unexpected info doenet-i0011 at ""'
            - 'after step 4 (load) (variant 3): shows'
            - 'after step 4 (load) (variant 3): unexpected info doenet-i0011 at ""'
```

```yaml case
name: among more combinations than are counted, a number asked for that isn't whole draws as the nearest whole one, and what isn't a number as the first
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <p name="p"><selectFromSequence length="10000000000"/></p>
variants: [1]
expect: { showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 52102.48, expect: { variant: 2, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: .nan, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
expectedFailures:
    js:
        ref: "#5058"
        reason: "there is an info that what is asked for must be a whole number, or a number"
        fails:
            - 'after step 2 (load) (variant 1): unexpected info doenet-i0011 at ""'
            - 'after step 3 (load) (variant 1): unexpected info doenet-i0010 at ""'
```

```yaml case
name: a named variant picks its option, asked for by a number that isn't whole or by what isn't a number
doenetML: |
    <variantControl numVariants="5" variantNames="avocado broccoli carrot dill eggplant" uniqueVariants="false"/>
    <p><select name="s">
      <option selectForVariants="dill"><math name="x">d</math></option>
      <option selectForVariants="carrot"><math name="x">c</math></option>
      <option selectForVariants="eggplant"><math name="x">e</math></option>
      <option selectForVariants="avocado"><math name="x">a</math></option>
      <option selectForVariants="broccoli"><math name="x">b</math></option>
    </select></p>
variants: [3]
expect: { variant: carrot, shows: "c" }
steps:
    - { do: load, variant: 4.5, expect: { variant: eggplant, shows: "e" } }
    - { do: load, variant: .nan, expect: { variant: avocado, shows: "a" } }
expectedFailures:
    js:
        ref: "#5058"
        reason: "there is an info that what is asked for must be a whole number, or a number"
        fails:
            - 'after step 1 (load) (variant 3): unexpected info doenet-i0011 at ""'
            - 'after step 2 (load) (variant 3): unexpected info doenet-i0010 at ""'
```

```yaml case
name: asked for what isn't a number, a document loads its first variant, with no diagnostic
doenetML: |
    <variantControl numVariants="5"/>
    <p><selectFromSequence from="1" to="1000"/></p>
variants: [1]
expect: { variant: 1, shows: "«a»" }
steps:
    - { do: load, variant: 3, expect: { variant: 3, shows: "«≠a»" } }
    - { do: load, variant: .nan, expect: { variant: 1, shows: "«a»" } }
expectedFailures:
    js:
        ref: "#5058"
        reason: "the number of the variant is 1, but its draw is another one's, and there is an info that what is asked for must be a number"
        fails:
            - 'after step 2 (load) (variant 1): shows'
            - 'after step 2 (load) (variant 1): unexpected info doenet-i0010 at ""'
```

```yaml case
name: a document with one variant loads it whatever number is asked for
doenetML: |
    <variantControl numVariants="1"/>
    <p><selectFromSequence from="1" to="1000"/></p>
expect: { numVariants: 1, variant: 1, shows: "«a»" }
steps:
    - { do: load, variant: 2, expect: { variantNames: [a], variant: 1, shows: "«a»" } }
    - { do: load, variant: 128, expect: { variant: 1, shows: "«a»" } }
    - { do: load, variant: -52, expect: { variant: 1, shows: "«a»" } }
```

## Names

### variantControl.names: `variantNames` names the variants in order, and the rest are named by letters

**Statement.** The names in `variantNames` are the first variants', in the order written, compared
without case and told to the page in lowercase. A variant given no name is named by a letter, `a` for
the first, `b` for the second, then `aa`, `ab` and so on after `z`; a letter that is already one of
`variantNames` is passed over, and the variants after it take the letters that follow: `cat c` names
four variants `cat`, `c`, `d` and `e`. Names past the number of variants are not used, with a warning
at `variantNames`, also when it is the combinations that are fewer than the names.

```yaml case
name: variants are named by letters, a to z and then aa
doenetML: <variantControl numVariants="4"/><selectFromSequence to="100000"/>
expect: { variantNames: [a, b, c, d], variant: a }
steps:
    - { do: load, variant: 3, expect: { variant: c } }
    - { do: load, doenetML: '<selectFromSequence to="100000"/>', variant: 28, expect: { variant: ab } }
    - { do: load, doenetML: '<variantControl numVariants="1000"/><selectFromSequence to="100000"/>', variant: 1000, expect: { variant: all } }
```

```yaml case
name: variantNames names the variants in order, and one with no name takes the letter of its place, or the next one free
doenetML: <variantControl numVariants="4" variantNames="hi bye d 1"/><selectFromSequence to="1000"/>
expect: { variantNames: [hi, bye, d, "1"], variant: hi }
steps:
    - { do: load, variant: 4, expect: { variant: "1" } }
    - { do: load, doenetML: '<variantControl numVariants="4" variantNames="Cat dOg"/><selectFromSequence to="1000"/>', variant: 2, expect: { variantNames: [cat, dog, c, d], variant: dog } }
    - { do: load, doenetML: '<variantControl numVariants="4" variantNames="cat c"/><selectFromSequence to="1000"/>', variant: 3, expect: { variantNames: [cat, c, d, e], variant: d } }
```

```yaml case
name: names past the number of variants are not used, with a warning at variantNames, where numVariants or the combinations are fewer
doenetML: <variantControl numVariants="2" variantNames="cat dog cow"/><selectFromSequence to="1000"/>
expect: { variantNames: [cat, dog], diagnostics: [{ level: warning, marks: 'variantNames="cat dog cow"' }] }
steps:
    - { do: load, doenetML: '<variantControl variantNames="cat dog cow"/><selectFromSequence to="2"/>', expect: { variantNames: [cat, dog], diagnostics: [{ level: warning, marks: 'variantNames="cat dog cow"' }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantNames="cat dog cow"/><selectFromSequence to="2"/>', expect: { variantNames: [cat, dog], diagnostics: [{ level: warning, marks: 'variantNames="cat dog cow"' }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantNames="cat dog cow"/><selectFromSequence to="3"/>', expect: { variantNames: [cat, dog, cow] } }
expectedFailures:
    js:
        ref: "#5059"
        reason: "the names are right, and there is no warning"
        fails: &nameFails
            - 'after the load: no warning at "variantNames=\"cat dog cow\""'
            - 'after step 1 (load): no warning at "variantNames=\"cat dog cow\""'
            - 'after step 2 (load): no warning at "variantNames=\"cat dog cow\""'
    cells:
        ref: "#5059"
        reason: "the names are right, and there is no warning"
        fails: *nameFails
```

```yaml case
principle: LISTS-1.6
name: names separated by commas may hold spaces
doenetML: <variantControl numVariants="3" variantNames="big cat, dog, cow"/><selectFromSequence to="1000"/>
expect: { variantNames: [big cat, dog, cow], variant: big cat }
expectedFailures:
    cells:
        ref: "#5045"
        reason: "the names are split at spaces, and keep the commas"
        fails:
            - "after the load: the variants are named"
            - 'after the load: variant "big" is loaded'
```

```yaml case
principle: select.option-select-for-variants
name: a named variant picks the option that names it, matched without case, for every number that comes around to it
doenetML: |
    <variantControl numVariants="5" variantNames="avocado  broccoli   cArrot  dill Eggplant" uniqueVariants="false"/>
    <p><select name="s">
      <option selectForVariants="Dill"><math name="x">d</math></option>
      <option selectForVariants="carrot"><math name="x">c</math></option>
      <option selectForVariants="eggplant"><math name="x">e</math></option>
      <option selectForVariants="avocado"><math name="x">a</math></option>
      <option selectForVariants="broccoli"><math name="x">b</math></option>
    </select> $s.x <math extend="$s.x"/> <math extend="$s"/></p>
expect: { variantNames: [avocado, broccoli, carrot, dill, eggplant], variant: avocado, shows: "a a a a" }
steps:
    - { do: load, variant: 3, expect: { variant: carrot, shows: "c c c c" } }
    - { do: load, variant: 20582310, expect: { variant: eggplant, shows: "e e e e" } }
    - { do: load, variant: -20582308, expect: { variant: broccoli, shows: "b b b b" } }
```

### variantControl.include-exclude: `variantsToInclude` and `variantsToExclude` choose which variants there are

**Statement.** With `variantsToInclude`, the document has only the variants it names, and with
`variantsToExclude`, all but those it names; with both, those included and not excluded. Each variant
left keeps its name and shows what it showed without them, and they are numbered again from 1. With
`variantsToInclude`, they are in the order it names them: with `variantsToInclude="d b"`, variant 1 is
`d`.

```yaml case
name: the variants included, or not excluded, keep their names and what they show, and are numbered from 1
doenetML: <variantControl numVariants="5"/><p name="p"><selectFromSequence to="1000"/></p>
variants: [2]
expect: { variantNames: [a, b, c, d, e], variant: b, shows: "«b»" }
steps:
    - { do: load, variant: 5, expect: { variant: e, showsOf: [{ name: p, shows: "«≠b»" }, { name: p, shows: "«e»" }] } }
    - { do: load, doenetML: &in '<variantControl numVariants="5" variantsToInclude="b e"/><p name="p"><selectFromSequence to="1000"/></p>', variant: 1, expect: { numVariants: 2, variantNames: [b, e], variant: b, shows: "«b»" } }
    - { do: load, doenetML: *in, variant: 2, expect: { variant: e, shows: "«e»" } }
    - { do: load, doenetML: &out '<variantControl numVariants="5" variantsToExclude="a d"/><p name="p"><selectFromSequence to="1000"/></p>', variant: 1, expect: { numVariants: 3, variantNames: [b, c, e], variant: b, shows: "«b»" } }
    - { do: load, doenetML: *out, variant: 3, expect: { variant: e, shows: "«e»" } }
    - { do: load, doenetML: &both '<variantControl numVariants="5" variantsToInclude="a b d e" variantsToExclude="a c d"/><p name="p"><selectFromSequence to="1000"/></p>', variant: 1, expect: { numVariants: 2, variantNames: [b, e], variant: b, shows: "«b»" } }
    - { do: load, doenetML: *both, variant: 2, expect: { variant: e, shows: "«e»" } }
```

```yaml case
name: the variants included are in the order variantsToInclude names them, each showing what it showed
doenetML: <variantControl numVariants="5"/><p><selectFromSequence to="1000"/></p>
variants: [4]
expect: { variant: d, shows: "«d»" }
steps:
    - { do: load, variant: 2, expect: { variant: b, shows: "«b»" } }
    - { do: load, variant: 1, doenetML: &two '<variantControl numVariants="5" variantsToInclude="d b"/><p><selectFromSequence to="1000"/></p>', expect: { variantNames: [d, b], variant: d, shows: "«d»" } }
    - { do: load, variant: 2, doenetML: *two, expect: { variant: b, shows: "«b»" } }
    - { do: load, variant: 2, doenetML: '<variantControl numVariants="5" variantsToInclude="d a b" variantsToExclude="a"/><p><selectFromSequence to="1000"/></p>', expect: { variantNames: [d, b], variant: b, shows: "«b»" } }
```

```yaml case
name: names in variantsToInclude and variantsToExclude are compared without case, and the spaces around them do not count
doenetML: <variantControl numVariants="4" variantNames="Apple banana cherry" variantsToInclude="APPLE Cherry D" variantsToExclude="CHERRY"/><selectFromSequence to="1000"/>
expect: { variantNames: [apple, d] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="4" variantsToInclude=" a ,  c , d " variantsToExclude="  d  "/><selectFromSequence to="1000"/>', expect: { variantNames: [a, c] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantNames="Apple banana cherry" variantsToExclude="  BANANA  "/><selectFromSequence to="1000"/>', expect: { variantNames: [apple, cherry] } }
```

## Seeds

### variantControl.seeds: where combinations aren't counted a variant draws from its seed, the `seeds` written or `1`, `2`, `3` and so on

**Statement.** `seeds` lists a seed for each variant, in order. It is followed where the document's
combinations aren't counted (CHOICES-2.10): with `uniqueVariants="false"`, with more combinations than
are counted, or beside a selection that can't be counted or a sampler with `variantDeterminesSeed`. There
every selection, such a sampler and the words of a `<lorem>` are what the variant's seed gives,
whatever the variant's number.

Where the combinations are counted, so that the variants are unique, `seeds` does nothing: the seeds are
`1`, `2`, `3` and so on, whatever is written, so the words of a `<lorem>` still differ from one variant to
another (`lorem.words-from-variant`), and `seeds` doesn't change them. It has a warning, at `seeds`,
that it has no effect because the variants are unique, which suggests `uniqueVariants="false"`. That is
the only warning, also with too few seeds.

With no `seeds`, the seeds are `1`, `2`, `3` and so on, by each variant's place before
`variantsToInclude` and `variantsToExclude` choose among them. So `seeds="1 20 3"` changes the second
variant and leaves the others as they were with none written.

Where `seeds` is followed, there must be a seed for every variant there is before `variantsToInclude` and
`variantsToExclude` choose among them (`variantControl.num-variants`): with fewer, none of those written is used, with a warning at `seeds` that says how many are needed. Where
there are too few because a reference beside them is
ignored, the error at the reference is enough (DIAGNOSTICS-2.4).

The `seeds` of a problem or a section are those of its own variants, in their order.

```yaml case
name: the seeds written in another order give the draws in that order
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <variantControl numVariants="3" seeds="50283 ab32 0m3pf"/><p name="p"><selectFromSequence length="10000000000"/></p>
expect: { numVariants: 3, shows: "«a»" }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }] } }
    - { do: load, doenetML: &turned '<variantControl numVariants="3" seeds="0m3pf 50283 ab32"/><p name="p"><selectFromSequence length="10000000000"/></p>', variant: 1, expect: { shows: "«c»" } }
    - { do: load, doenetML: *turned, variant: 2, expect: { shows: "«a»" } }
    - { do: load, doenetML: *turned, variant: 3, expect: { shows: "«b»" } }
```

```yaml case
name: a seed decides the draws with uniqueVariants false, and a sampler's with variantDeterminesSeed
# three draws compared together, so a repeat by chance is negligible
doenetML: |
    <variantControl numVariants="2" seeds="50283 ab32" uniqueVariants="false"/>
    <p name="p"><selectFromSequence to="1000000" numToSelect="3"/></p>
    <p name="q"><sampleRandomNumbers numSamples="3" variantDeterminesSeed/></p>
expect: { showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "«b»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: q, shows: "«≠b»" }] } }
    - do: load
      variant: 2
      doenetML: |
          <variantControl numVariants="2" seeds="ab32 50283" uniqueVariants="false"/>
          <p name="p"><selectFromSequence to="1000000" numToSelect="3"/></p>
          <p name="q"><sampleRandomNumbers numSamples="3" variantDeterminesSeed/></p>
      expect: { showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "«b»" }] }
```

```yaml case
name: with no seeds, the seeds are 1, 2, 3 and so on, so writing them changes nothing, and writing another for the second variant changes only it
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <variantControl numVariants="3"/><p name="p"><selectFromSequence length="10000000000"/></p>
variants: [1, 2, 3]
expect: { showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3" seeds="1 2 3"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 1, expect: { showsOf: [{ name: p, shows: "«v1»" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«v2»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«v3»" }] } }
    - { do: load, variant: 1, doenetML: &one '<variantControl numVariants="3" seeds="1 20 3"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«v1»" }] } }
    - { do: load, variant: 2, doenetML: *one, expect: { showsOf: [{ name: p, shows: "«≠v2»" }] } }
    - { do: load, variant: 3, doenetML: *one, expect: { showsOf: [{ name: p, shows: "«v3»" }] } }
```

```yaml case
name: a seed written for the second variant changes only it, with uniqueVariants false and for a sampler with variantDeterminesSeed
# three draws compared together, so a repeat by chance is negligible
doenetML: |
    <variantControl numVariants="3" uniqueVariants="false"/>
    <p name="p"><selectFromSequence to="1000000" numToSelect="3"/></p>
    <p name="q"><sampleRandomNumbers numSamples="3" variantDeterminesSeed/></p>
variants: [1]
expect: { showsOf: [{ name: p, shows: "«p1»" }, { name: q, shows: "«q1»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«p2»" }, { name: q, shows: "«q2»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«p3»" }, { name: q, shows: "«q3»" }] } }
    - do: load
      variant: 1
      doenetML: &one |
          <variantControl numVariants="3" uniqueVariants="false" seeds="1 20 3"/>
          <p name="p"><selectFromSequence to="1000000" numToSelect="3"/></p>
          <p name="q"><sampleRandomNumbers numSamples="3" variantDeterminesSeed/></p>
      expect: { showsOf: [{ name: p, shows: "«p1»" }, { name: q, shows: "«q1»" }] }
    - { do: load, variant: 2, doenetML: *one, expect: { showsOf: [{ name: p, shows: "«≠p2»" }, { name: q, shows: "«≠q2»" }] } }
    - { do: load, variant: 3, doenetML: *one, expect: { showsOf: [{ name: p, shows: "«p3»" }, { name: q, shows: "«q3»" }] } }
```

```yaml case
name: the variants left by variantsToExclude or variantsToInclude keep the seeds of their places
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <variantControl numVariants="3"/><p name="p"><selectFromSequence length="10000000000"/></p>
variants: [1]
expect: { showsOf: [{ name: p, shows: "«v1»" }] }
steps:
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«v3»" }] } }
    - { do: load, variant: 2, doenetML: '<variantControl numVariants="3" variantsToExclude="b"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { variant: c, showsOf: [{ name: p, shows: "«v3»" }] } }
    - { do: load, variant: 2, doenetML: '<variantControl numVariants="3" seeds="1 20 3" variantsToExclude="b"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { variant: c, showsOf: [{ name: p, shows: "«v3»" }] } }
    - { do: load, variant: 2, doenetML: '<variantControl numVariants="3" seeds="1 2 30" variantsToExclude="b"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { variant: c, showsOf: [{ name: p, shows: "«≠v3»" }] } }
    - { do: load, variant: 1, doenetML: '<variantControl numVariants="3" seeds="1 20 3" variantsToInclude="c a"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { variant: c, showsOf: [{ name: p, shows: "«v3»" }] } }
    - { do: load, variant: 2, doenetML: '<variantControl numVariants="3" seeds="1 20 3" variantsToInclude="c a"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { variant: a, showsOf: [{ name: p, shows: "«v1»" }] } }
```

```yaml case
name: beside a selection that cannot be counted, every selection draws from the seed
# two draws compared together, so a repeat by chance is negligible
doenetML: <variantControl numVariants="3"/><number name="k" hide>1000000</number><p name="p"><selectFromSequence to="1000"/> <selectFromSequence to="$k"/></p>
variants: [1]
expect: { showsOf: [{ name: p, shows: "«v1» «w1»" }], diagnostics: &i [{ level: info, marks: '<selectFromSequence to="$k"/>' }] }
steps:
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«v3» «w3»" }], diagnostics: *i } }
    - { do: load, variant: 1, doenetML: &swap '<variantControl numVariants="3" seeds="3 20 1"/><number name="k" hide>1000000</number><p name="p"><selectFromSequence to="1000"/> <selectFromSequence to="$k"/></p>', expect: { showsOf: [{ name: p, shows: "«v3» «w3»" }], diagnostics: *i } }
    - { do: load, variant: 3, doenetML: *swap, expect: { showsOf: [{ name: p, shows: "«v1» «w1»" }, { name: p, shows: "«v1» «≠w3»" }], diagnostics: *i } }
```

```yaml case
name: where the combinations are counted, seeds changes no draw, with one warning at it that suggests uniqueVariants false, also with too few
doenetML: <variantControl numVariants="3"/><p name="p"><selectFromSequence to="1000"/></p>
variants: [1, 2, 3]
expect: { showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3" seeds="7 8 9"/><p name="p"><selectFromSequence to="1000"/></p>', expect: { showsOf: [{ name: p, shows: "«a»" }], diagnostics: [{ level: warning, marks: 'seeds="7 8 9"', quotes: ["uniqueVariants"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" seeds="7"/><p name="p"><selectFromSequence to="1000"/></p>', expect: { showsOf: [{ name: p, shows: "«a»" }], diagnostics: [{ level: warning, marks: 'seeds="7"', quotes: ["uniqueVariants"] }] } }
expectedFailures:
    js: &f6
        ref: "#5059"
        reason: "no draw changes, and there is no warning"
        fails:
            - 'after step 1 (load) (variant 1): no warning at "seeds=\"7 8 9\"" quoting ["uniqueVariants"]'
            - 'after step 2 (load) (variant 1): no warning at "seeds=\"7\"" quoting ["uniqueVariants"]'
            - 'after step 1 (load) (variant 2): no warning at "seeds=\"7 8 9\"" quoting ["uniqueVariants"]'
            - 'after step 2 (load) (variant 2): no warning at "seeds=\"7\"" quoting ["uniqueVariants"]'
            - 'after step 1 (load) (variant 3): no warning at "seeds=\"7 8 9\"" quoting ["uniqueVariants"]'
            - 'after step 2 (load) (variant 3): no warning at "seeds=\"7\"" quoting ["uniqueVariants"]'
    cells: *f6
```

```yaml case
name: seeds has no effect, with a warning, where nothing is drawn or uniqueVariants is written true, and none where uniqueVariants is true but the combinations are too many to count
doenetML: <variantControl seeds="7 8 9"/><p>hi</p>
expect: { numVariants: 1, diagnostics: [{ level: warning, marks: 'seeds="7 8 9"', quotes: ["uniqueVariants"] }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3" uniqueVariants="true" seeds="7 8 9"/><selectFromSequence to="1000"/>', expect: { numVariants: 3, diagnostics: [{ level: warning, marks: 'seeds="7 8 9"', quotes: ["uniqueVariants"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" uniqueVariants="true" seeds="7 8 9"/><selectFromSequence length="10000000000"/>', expect: { numVariants: 3 } }
    - { do: load, doenetML: '<problem><variantControl numVariants="3" seeds="7 8 9"/><selectFromSequence to="1000"/></problem>', expect: { numVariants: 3, diagnostics: [{ level: warning, marks: 'seeds="7 8 9"', quotes: ["uniqueVariants"] }] } }
expectedFailures:
    js: &f7
        ref: "#5059"
        reason: "there is no warning"
        fails:
            - 'after the load: no warning at "seeds=\"7 8 9\"" quoting ["uniqueVariants"]'
            - 'after step 1 (load): no warning at "seeds=\"7 8 9\"" quoting ["uniqueVariants"]'
            - 'after step 3 (load): no warning at "seeds=\"7 8 9\"" quoting ["uniqueVariants"]'
    cells: *f7
```

```yaml case
name: with fewer seeds than variants none is used, with a warning at seeds that says how many are needed
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <variantControl numVariants="3" seeds="50 20"/><p name="p"><selectFromSequence length="10000000000"/></p>
variants: [1, 2]
expect: { numVariants: 3, showsOf: [{ name: p, shows: "«a»" }], diagnostics: [{ level: warning, marks: 'seeds="50 20"', quotes: ["3"] }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" seeds="50 20 70"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«≠a»" }] } }
expectedFailures:
    js:
        ref: "#5059"
        reason: "the seeds are not used, and there is no warning"
        fails: &seedFails
            - 'after the load (variant 1): no warning at "seeds=\"50 20\"" quoting ["3"]'
            - 'after the load (variant 2): no warning at "seeds=\"50 20\"" quoting ["3"]'
    cells:
        ref: "#5059"
        reason: "the seeds are not used, and there is no warning"
        fails: *seedFails
```

```yaml case
name: with no numVariants, as many seeds are needed as there are names, and 100 where none is named
doenetML: <variantControl seeds="50 20"/><selectFromSequence length="10000000000"/>
expect: { numVariants: 100, diagnostics: [{ level: warning, marks: 'seeds="50 20"', quotes: ["100"] }] }
steps:
    - { do: load, variant: 2, doenetML: '<variantControl numVariants="2" uniqueVariants="false" seeds="50 20"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 2, doenetML: '<variantControl variantNames="x y" uniqueVariants="false" seeds="50 20"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { variantNames: [x, y], variant: y, showsOf: [{ name: p, shows: "«a»" }] } }
expectedFailures:
    js: &seedsForNames
        ref: "#5059, #2653"
        reason: "no warning, and 100 variants beside two names, so that two seeds are too few"
        fails:
            - 'after the load: no warning at "seeds=\"50 20\"" quoting ["100"]'
            - "after step 2 (load): p shows"
            - "after step 2 (load): the variants are named"
    cells: *seedsForNames
```

```yaml case
name: a problem's seeds are those of its own variants, alone and beside other content
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <problem><variantControl numVariants="3"/><p name="p"><selectFromSequence length="10000000000"/></p></problem>
variants: [1]
expect: { showsOf: [{ name: p, shows: "«v1»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«v2»" }] } }
    - { do: load, variant: 1, doenetML: &alone '<problem><variantControl numVariants="3" seeds="1 20 3"/><p name="p"><selectFromSequence length="10000000000"/></p></problem>', expect: { showsOf: [{ name: p, shows: "«v1»" }] } }
    - { do: load, variant: 2, doenetML: *alone, expect: { showsOf: [{ name: p, shows: "«≠v2»" }, { name: p, shows: "«new»" }] } }
    # beside other content, a problem with one variant left shows that one
    - { do: load, variant: 1, doenetML: '<p>hi</p><problem><variantControl numVariants="3" seeds="1 20 3" variantsToInclude="a"/><p name="p"><selectFromSequence length="10000000000"/></p></problem>', expect: { showsOf: [{ name: p, shows: "«v1»" }] } }
    - { do: load, variant: 1, doenetML: '<p>hi</p><problem><variantControl numVariants="3" seeds="1 20 3" variantsToInclude="b"/><p name="p"><selectFromSequence length="10000000000"/></p></problem>', expect: { showsOf: [{ name: p, shows: "«new»" }] } }
    - { do: load, variant: 1, doenetML: '<p>hi</p><problem><variantControl numVariants="3" variantsToInclude="b"/><p name="p"><selectFromSequence length="10000000000"/></p></problem>', expect: { showsOf: [{ name: p, shows: "«v2»" }] } }
```

## Written out

### variantControl.written-out: a `<variantControl>` made with `extend`, `copy` or `copyWithState` is an error at the tag, and is ignored

**Statement.** A document's variants are decided before any reference in it is read, so a
`<variantControl>` can't be made from another. One made with `extend`, `copy` or `copyWithState` is one
error, at the tag, and the whole of it is ignored, with the attributes written on it: a reference in one
of those has no error of its own. The `<variantControl>` written out beside it is followed, whichever
comes first; with none, the variants are what they are with no `<variantControl>`. A reference that
names nothing is an error of its own (DIAGNOSTICS-2.7).

```yaml case
name: a variantControl made from another is one error at the tag, and the one written out is followed, whichever comes first
doenetML: <variantControl name="vc" numVariants="2"/><variantControl extend="$vc" numVariants="$m"/><number name="m">3</number><selectFromSequence to="1000"/>
expect: { variantNames: [a, b], diagnostics: [{ level: error, marks: '<variantControl extend="$vc" numVariants="$m"/>' }] }
steps:
    - { do: load, doenetML: '<variantControl name="vc" numVariants="2"/><variantControl copy="$vc" numVariants="$m"/><number name="m">3</number><selectFromSequence to="1000"/>', expect: { variantNames: [a, b], diagnostics: [{ level: error, marks: '<variantControl copy="$vc" numVariants="$m"/>' }] } }
    - { do: load, doenetML: '<variantControl name="vc" numVariants="2"/><variantControl copyWithState="$vc" numVariants="$m"/><number name="m">3</number><selectFromSequence to="1000"/>', expect: { variantNames: [a, b], diagnostics: [{ level: error, marks: '<variantControl copyWithState="$vc" numVariants="$m"/>' }] } }
    - { do: load, doenetML: '<variantControl extend="$vc"/><variantControl name="vc" numVariants="2"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, b], diagnostics: [{ level: error, marks: '<variantControl extend="$vc"/>' }] } }
expectedFailures:
    cells:
        ref: "#5067"
        reason: "the errors are at the attributes, not one at the tag, and one written out after it is ignored"
        fails:
            - 'after the load: no error at "<variantControl extend=\"$vc\" numVariants=\"$m\"/>"'
            - 'after the load: unexpected error doenet-e0085 at "extend=\"$vc\""'
            - 'after the load: unexpected error doenet-e0085 at "numVariants=\"$m\""'
            - 'after step 1 (load): no error at "<variantControl copy=\"$vc\" numVariants=\"$m\"/>"'
            - 'after step 1 (load): unexpected error doenet-e0085 at "copy=\"$vc\""'
            - 'after step 1 (load): unexpected error doenet-e0085 at "numVariants=\"$m\""'
            - 'after step 2 (load): no error at "<variantControl copyWithState=\"$vc\" numVariants=\"$m\"/>"'
            - 'after step 2 (load): unexpected error doenet-e0085 at "copyWithState=\"$vc\""'
            - 'after step 2 (load): unexpected error doenet-e0085 at "numVariants=\"$m\""'
            - 'after step 3 (load): the variants are named'
            - 'after step 3 (load): no error at "<variantControl extend=\"$vc\"/>"'
            - 'after step 3 (load): unexpected error doenet-e0085 at "extend=\"$vc\""'
```

```yaml case
name: a variantControl made from a section's sets nothing, and the document has the variants of its one section
doenetML: <variantControl extend="$vc"/><section><variantControl name="vc" numVariants="2"/><selectFromSequence to="1000"/></section>
expect: { variantNames: [a, b], diagnostics: [{ level: error, marks: '<variantControl extend="$vc"/>' }] }
expectedFailures:
    cells:
        ref: "#5067"
        reason: "the error is at the attribute, not the tag"
        fails:
            - 'after the load: no error at "<variantControl extend=\"$vc\"/>"'
            - 'after the load: unexpected error doenet-e0085 at "extend=\"$vc\""'
```

```yaml case
name: a problem whose variantControl is made from another problem's has the variants of one with none, and the attributes written on it are ignored
# the first problem has one variant, so the document has as many as the second
doenetML: <problem><variantControl name="vc" numVariants="1"/><select>x y</select></problem><problem><variantControl extend="$vc"/><select>u v w</select></problem>
expect: { numVariants: 3, diagnostics: [{ level: error, marks: '<variantControl extend="$vc"/>' }] }
steps:
    - { do: load, doenetML: '<problem><variantControl name="vc" numVariants="1"/><select>x y</select></problem><problem><variantControl extend="$vc" numVariants="2"/><select>u v w</select></problem>', expect: { numVariants: 3, diagnostics: [{ level: error, marks: '<variantControl extend="$vc" numVariants="2"/>' }] } }
expectedFailures:
    cells:
        ref: "#5067"
        reason: "the error is at the attribute, not the tag, and the numVariants beside it is followed"
        fails:
            - 'after the load: no error at "<variantControl extend=\"$vc\"/>"'
            - 'after the load: unexpected error doenet-e0085 at "extend=\"$vc\""'
            - 'after step 1 (load): the document has 2 variants'
            - 'after step 1 (load): no error at "<variantControl extend=\"$vc\" numVariants=\"2\"/>"'
            - 'after step 1 (load): unexpected error doenet-e0085 at "extend=\"$vc\""'
```

```yaml case
name: a variantControl extending what nothing is named is an error at the reference and one at the tag
doenetML: <variantControl extend="$nothing"/><selectFromSequence to="1000"/>
expect: { numVariants: 100, diagnostics: [{ level: error, marks: $nothing }, { level: error, marks: '<variantControl extend="$nothing"/>' }] }
expectedFailures:
    cells:
        ref: "#5067"
        reason: "the second error is at the attribute, not the tag"
        fails:
            - 'after the load: no error at "<variantControl extend=\"$nothing\"/>"'
            - 'after the load: unexpected error doenet-e0085 at "extend=\"$nothing\""'
```

## In a problem or a section

### variantControl.in-a-section: a `<variantControl>` in a problem or a section sets its variants

**Statement.** A `<variantControl>` written in a `<problem>`, a `<section>` or another sectioning tag
sets the variants of that division, as one in the document sets the document's. A document that is
one such division, and has no `<variantControl>` of its own, has its variants: as many, with the
same names, in the same order. In a document that holds more, each division's variants are combined
with the rest of the document's (CHOICES-2.11): two problems of two variants give four.

```yaml case
name: a document that is one problem has the problem's variants, by number and name, with a named variant's option picked
doenetML: |
    <problem><variantControl numVariants="2" variantNames="apple orange" uniqueVariants="false"/>
      <setup><select name="fruit"><option selectForVariants="orange"><text>orange</text></option><option selectForVariants="apple"><text>apple</text></option></select></setup>
      <p name="p">Enter $fruit: <answer name="ans" type="text">$fruit</answer></p>
      <p name="credit">$ans.creditAchieved</p>
      <p name="response">$ans.submittedResponses</p>
    </problem>
expect: { variantNames: [apple, orange], variant: apple, showsOf: [{ name: p, shows: "Enter apple: [answer]" }] }
steps:
    - { do: load, variant: 2, expect: { variant: orange, showsOf: [{ name: p, shows: "Enter orange: [answer]" }] } }
    - { do: typeText, name: ans, value: orange, expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: credit, shows: "1" }, { name: response, shows: "orange" }] } }
    - { do: load, variant: 3, expect: { variant: apple, showsOf: [{ name: p, shows: "Enter apple: [answer]" }] } }
    - { do: typeText, name: ans, value: apple, expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: credit, shows: "1" }, { name: response, shows: "apple" }] } }
    - { do: typeText, name: ans, value: apples, expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: credit, shows: "0" }, { name: response, shows: "apples" }] } }
    - { do: typeText, name: ans, value: apple, expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: credit, shows: "1" }, { name: response, shows: "apple" }] } }
```

```yaml case
principle: variantControl.include-exclude
name: a document that is one problem has the variants the problem includes or doesn't exclude, with their names
doenetML: <problem><text>Hello!</text><variantControl numVariants="5"/><p name="p"><selectFromSequence to="1000"/></p></problem>
variants: [2]
expect: { variantNames: [a, b, c, d, e], variant: b, showsOf: [{ name: p, shows: "«b»" }] }
steps:
    - { do: load, variant: 5, expect: { variant: e, showsOf: [{ name: p, shows: "«≠b»" }, { name: p, shows: "«e»" }] } }
    - { do: load, doenetML: &in '<problem><text>Hello!</text><variantControl numVariants="5" variantsToInclude="b e"/><p name="p"><selectFromSequence to="1000"/></p></problem>', variant: 1, expect: { numVariants: 2, variantNames: [b, e], variant: b, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, doenetML: *in, variant: 2, expect: { variant: e, showsOf: [{ name: p, shows: "«e»" }] } }
    - { do: load, doenetML: &out '<problem><text>Hello!</text><variantControl numVariants="5" variantsToExclude="a d"/><p name="p"><selectFromSequence to="1000"/></p></problem>', variant: 1, expect: { numVariants: 3, variantNames: [b, c, e], variant: b, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, doenetML: *out, variant: 3, expect: { variant: e, showsOf: [{ name: p, shows: "«e»" }] } }
    - { do: load, doenetML: &both '<problem><text>Hello!</text><variantControl numVariants="5" variantsToInclude="a b d e" variantsToExclude="a c d"/><p name="p"><selectFromSequence to="1000"/></p></problem>', variant: 1, expect: { numVariants: 2, variantNames: [b, e], variant: b, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, doenetML: *both, variant: 2, expect: { variant: e, showsOf: [{ name: p, shows: "«e»" }] } }
```

```yaml case
principle: CHOICES-2.11
name: beside other content, a problem's included and excluded variants decide how many the document has, and one left shows what it showed alone
doenetML: <problem><variantControl numVariants="5"/><p name="p"><selectFromSequence to="1000"/></p></problem>
variants: [4]
expect: { variant: d, showsOf: [{ name: p, shows: "«d»" }] }
steps:
    - { do: load, doenetML: '<text>Hello!</text><problem><variantControl numVariants="5"/><p name="p"><selectFromSequence to="1000"/></p></problem>', expect: { numVariants: 5, variantNames: [a, b, c, d, e] } }
    - { do: load, doenetML: '<text>Hello!</text><problem><variantControl numVariants="5" variantsToInclude="b e"/><p name="p"><selectFromSequence to="1000"/></p></problem>', variant: 2, expect: { numVariants: 2, variantNames: [a, b], variant: b } }
    - { do: load, doenetML: '<text>Hello!</text><problem><variantControl numVariants="5" variantsToExclude="a c"/><p name="p"><selectFromSequence to="1000"/></p></problem>', variant: 3, expect: { numVariants: 3, variantNames: [a, b, c], variant: c } }
    - { do: load, doenetML: '<text>Hello!</text><problem><variantControl numVariants="5" variantsToInclude="d"/><p name="p"><selectFromSequence to="1000"/></p></problem>', variant: 1, expect: { numVariants: 1, variant: a, showsOf: [{ name: p, shows: "«d»" }] } }
    - { do: load, doenetML: '<text>Hello!</text><problem><variantControl numVariants="5" variantsToInclude="a c d" variantsToExclude="a c"/><p name="p"><selectFromSequence to="1000"/></p></problem>', variant: 1, expect: { numVariants: 1, variant: a, showsOf: [{ name: p, shows: "«d»" }] } }
```

```yaml case
principle: CHOICES-2.11
name: a section, an exercise, a theorem or a part with a variantControl has its variants, with their names when it is the whole document
doenetML: <section><variantControl numVariants="2" variantNames="cat dog"/><p name="p"><selectFromSequence to="1000"/></p></section>
expect: { variantNames: [cat, dog], showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { variant: dog, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 2, doenetML: '<exercise><variantControl numVariants="2" variantNames="cat dog"/><p name="p"><selectFromSequence to="1000"/></p></exercise>', expect: { variantNames: [cat, dog], variant: dog, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: 2, doenetML: '<theorem><variantControl numVariants="2" variantNames="cat dog"/><p name="p"><selectFromSequence to="1000"/></p></theorem>', expect: { variantNames: [cat, dog], variant: dog, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: 2, doenetML: '<part><variantControl numVariants="2" variantNames="cat dog"/><p name="p"><selectFromSequence to="1000"/></p></part>', expect: { variantNames: [cat, dog], variant: dog, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, doenetML: '<exercise><variantControl numVariants="2"/><p><selectFromSequence to="1000"/></p></exercise><theorem><variantControl numVariants="3"/><p><selectFromSequence to="1000"/></p></theorem>', expect: { numVariants: 6 } }
```

```yaml case
principle: CHOICES-2.11
name: an aside or a proof with a variantControl has its variants, with their names when it is the whole document
doenetML: <aside><variantControl numVariants="2" variantNames="cat dog"/><p name="p"><selectFromSequence to="1000"/></p></aside>
expect: { variantNames: [cat, dog], showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { variant: dog, showsOf: [{ name: p, shows: "«≠a»" }] } }
    - { do: load, variant: 2, doenetML: '<proof><variantControl numVariants="2" variantNames="cat dog"/><p name="p"><selectFromSequence to="1000"/></p></proof>', expect: { variantNames: [cat, dog], variant: dog } }
expectedFailures:
    cells:
        ref: "#5050"
        reason: "the variantControl is ignored: there are 100 variants, from a, not cat and dog"
        fails:
            - "after the load: the variants are named"
            - 'after step 1 (load): variant "b" is loaded'
            - "after step 2 (load): the variants are named"
            - 'after step 2 (load): variant "b" is loaded'
```

```yaml case
principle: CHOICES-2.11
name: two problems of two variants each give the document four, all different
doenetML: |
    <problem name="A"><variantControl numVariants="2"/><p name="p"><selectFromSequence name="s" from="1" to="1000"/></p></problem>
    <section name="B"><variantControl numVariants="2"/><p name="q"><selectFromSequence name="t" from="1" to="1000"/></p></section>
    <p name="r">$A.s $B.t</p>
expect: { numVariants: 4, showsOf: [{ name: r, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: r, shows: "«≠a»" }, { name: r, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: r, shows: "«≠a»" }, { name: r, shows: "«≠b»" }, { name: r, shows: "«c»" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: r, shows: "«≠a»" }, { name: r, shows: "«≠b»" }, { name: r, shows: "«≠c»" }] } }
```

```yaml case
principle: CHOICES-2.11
name: problems with a variantControl that writes nothing have a variant of the document for each combination of theirs, and each answer gives credit for its own
doenetML: |
    <problem><variantControl/><p>Enter <selectFromSequence from="1" to="2" name="m"/>: <answer name="ans1">$m</answer></p></problem>
    <problem><variantControl/><p>Enter <selectFromSequence from="3" to="4" name="n"/>: <answer name="ans2">$n</answer></p></problem>
    <p name="p">$m $n</p><p name="q"><boolean>($m = 1 or $m = 2) and ($n = 3 or $n = 4)</boolean></p>
    <p name="r"><boolean>$ans1.submittedResponse = $m</boolean> <boolean>$ans1.creditAchieved = 1</boolean> $ans1.submittedResponse</p>
    <p name="t"><boolean>$ans2.submittedResponse = $n</boolean> <boolean>$ans2.creditAchieved = 1</boolean> $ans2.submittedResponse</p>
expect: { variantNames: [a, b, c, d], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: ans1, value: "1", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v2r1» «v2r1» 1" }] } }
    - { do: typeMath, name: ans1, value: "2", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v2r2» «v2r2» 2" }] } }
    - { do: typeMath, name: ans2, value: "3", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v2r3» «v2r3» 3" }] } }
    - { do: typeMath, name: ans2, value: "4", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v2r4» «v2r4» 4" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: ans1, value: "1", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v3r1» «v3r1» 1" }] } }
    - { do: typeMath, name: ans1, value: "2", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v3r2» «v3r2» 2" }] } }
    - { do: typeMath, name: ans2, value: "3", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v3r3» «v3r3» 3" }] } }
    - { do: typeMath, name: ans2, value: "4", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v3r4» «v3r4» 4" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: ans1, value: "1", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v4r1» «v4r1» 1" }] } }
    - { do: typeMath, name: ans1, value: "2", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v4r2» «v4r2» 2" }] } }
    - { do: typeMath, name: ans2, value: "3", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v4r3» «v4r3» 3" }] } }
    - { do: typeMath, name: ans2, value: "4", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v4r4» «v4r4» 4" }] } }
    - { do: load, variant: 5, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: typeMath, name: ans1, value: "1", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«r1» «r1» 1" }] } }
    - { do: typeMath, name: ans1, value: "2", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«r2» «r2» 2" }] } }
    - { do: typeMath, name: ans1, value: "11", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "false false 11" }] } }
    - { do: typeMath, name: ans2, value: "3", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«r4» «r4» 3" }] } }
    - { do: typeMath, name: ans2, value: "4", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«r5» «r5» 4" }] } }
    - { do: typeMath, name: ans2, value: "31", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "false false 31" }] } }
```

```yaml case
principle: CHOICES-2.11
name: with uniqueVariants written in the document and in its problems, there is a variant for each combination, and each answer gives credit for its own
doenetML: |
    <variantControl uniqueVariants/>
    <problem><variantControl uniqueVariants/><p>Enter <selectFromSequence from="1" to="2" name="m"/>: <answer name="ans1">$m</answer></p></problem>
    <problem><variantControl uniqueVariants/><p>Enter <selectFromSequence from="3" to="4" name="n"/>: <answer name="ans2">$n</answer></p></problem>
    <p name="p">$m $n</p><p name="q"><boolean>($m = 1 or $m = 2) and ($n = 3 or $n = 4)</boolean></p>
    <p name="r"><boolean>$ans1.submittedResponse = $m</boolean> <boolean>$ans1.creditAchieved = 1</boolean> $ans1.submittedResponse</p>
    <p name="t"><boolean>$ans2.submittedResponse = $n</boolean> <boolean>$ans2.creditAchieved = 1</boolean> $ans2.submittedResponse</p>
expect: { variantNames: [a, b, c, d], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: ans1, value: "1", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v2r1» «v2r1» 1" }] } }
    - { do: typeMath, name: ans1, value: "2", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v2r2» «v2r2» 2" }] } }
    - { do: typeMath, name: ans2, value: "3", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v2r3» «v2r3» 3" }] } }
    - { do: typeMath, name: ans2, value: "4", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v2r4» «v2r4» 4" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: ans1, value: "1", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v3r1» «v3r1» 1" }] } }
    - { do: typeMath, name: ans1, value: "2", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v3r2» «v3r2» 2" }] } }
    - { do: typeMath, name: ans2, value: "3", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v3r3» «v3r3» 3" }] } }
    - { do: typeMath, name: ans2, value: "4", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v3r4» «v3r4» 4" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: ans1, value: "1", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v4r1» «v4r1» 1" }] } }
    - { do: typeMath, name: ans1, value: "2", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«v4r2» «v4r2» 2" }] } }
    - { do: typeMath, name: ans2, value: "3", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v4r3» «v4r3» 3" }] } }
    - { do: typeMath, name: ans2, value: "4", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«v4r4» «v4r4» 4" }] } }
    - { do: load, variant: 5, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: typeMath, name: ans1, value: "1", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«r1» «r1» 1" }] } }
    - { do: typeMath, name: ans1, value: "2", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "«r2» «r2» 2" }] } }
    - { do: typeMath, name: ans1, value: "11", expect: {} }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: r, shows: "false false 11" }] } }
    - { do: typeMath, name: ans2, value: "3", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«r4» «r4» 3" }] } }
    - { do: typeMath, name: ans2, value: "4", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "«r5» «r5» 4" }] } }
    - { do: typeMath, name: ans2, value: "31", expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: t, shows: "false false 31" }] } }
```

```yaml case
principle: CHOICES-2.10
name: a document that is one problem with named variants and no numVariants has a variant for each name, all different, and its answer gives credit for the number drawn
doenetML: |
    <problem><variantControl variantNames="first second third"/>
      <p>Enter <selectFromSequence from="5" to="7" name="m"/>: <answer name="ans">$m</answer></p>
      <p name="p">$m</p><p name="q"><boolean>$m = 5 or $m = 6 or $m = 7</boolean></p><p name="r"><boolean>$ans.submittedResponse = $m</boolean> <boolean>$ans.creditAchieved = 1</boolean> $ans.submittedResponse</p>
    </problem>
expect: { variantNames: [first, second, third], variant: first, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { variant: second, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: ans, value: "5", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "«v2r1» «v2r1» 5" }] } }
    - { do: typeMath, name: ans, value: "6", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "«v2r2» «v2r2» 6" }] } }
    - { do: typeMath, name: ans, value: "7", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "«v2r3» «v2r3» 7" }] } }
    - { do: load, variant: 3, expect: { variant: third, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: ans, value: "5", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "«v3r1» «v3r1» 5" }] } }
    - { do: typeMath, name: ans, value: "6", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "«v3r2» «v3r2» 6" }] } }
    - { do: typeMath, name: ans, value: "7", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "«v3r3» «v3r3» 7" }] } }
    - { do: load, variant: 4, expect: { variant: first, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: typeMath, name: ans, value: "5", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "«r1» «r1» 5" }] } }
    - { do: typeMath, name: ans, value: "6", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "«r2» «r2» 6" }] } }
    - { do: typeMath, name: ans, value: "7", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "«r3» «r3» 7" }] } }
    - { do: typeMath, name: ans, value: "51", expect: {} }
    - { do: submit, name: ans, expect: { showsOf: [{ name: r, shows: "false false 51" }] } }
```

```yaml case
principle: CHOICES-2.9
name: a variantControl in a problem that is the whole document has the same errors, at its attribute, and leaves the same variants
doenetML: <problem><variantControl numVariants="3" variantsToInclude="a d c"/><p><selectFromSequence to="1000"/></p></problem>
expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToInclude="a d c"', quotes: ["`d`"] }] }
steps:
    - { do: load, doenetML: '<problem><variantControl numVariants="3" variantsToInclude="d"/><p><selectFromSequence to="1000"/></p></problem>', expect: { variantNames: [a, b, c], diagnostics: [{ level: error, marks: 'variantsToInclude="d"', quotes: ["`d`"] }] } }
    - { do: load, doenetML: '<problem><variantControl numVariants="3" variantsToExclude="b d"/><p><selectFromSequence to="1000"/></p></problem>', expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToExclude="b d"', quotes: ["`d`"] }] } }
expectedFailures:
    cells:
        ref: "#5051"
        reason: "an unknown name gives no error, and names that leave no variant leave one, a"
        fails:
            - 'after the load: no error at "variantsToInclude=\"a d c\""'
            - "after step 1 (load): the variants are named"
            - 'after step 1 (load): no error at "variantsToInclude=\"d\""'
            - 'after step 2 (load): no error at "variantsToExclude=\"b d\""'
```

```yaml case
principle: [CHOICES-2.9, CHOICES-2.11]
name: beside other content, a problem or a section with an unknown name in its variantControl has one error at it, and the variants its other names leave
doenetML: <problem><variantControl numVariants="3"/><p name="p"><selectFromSequence to="1000"/></p></problem>
expect: { numVariants: 3, showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, doenetML: '<p>Hello!</p><problem><variantControl numVariants="3" variantNames="x y z" variantsToInclude="x w"/><p name="p"><selectFromSequence to="1000"/></p></problem>', variant: 1, expect: { numVariants: 1, showsOf: [{ name: p, shows: "«a»" }], diagnostics: [{ level: error, marks: 'variantsToInclude="x w"', quotes: ["`w`"] }] } }
    - { do: load, doenetML: '<p>Hello!</p><problem><variantControl numVariants="3" variantsToInclude="b q"/><p name="p"><selectFromSequence to="1000"/></p></problem>', variant: 1, expect: { numVariants: 1, showsOf: [{ name: p, shows: "«b»" }], diagnostics: [{ level: error, marks: 'variantsToInclude="b q"', quotes: ["`q`"] }] } }
    - { do: load, doenetML: &s '<p>Hello!</p><section><variantControl numVariants="3" variantsToExclude="b q"/><p name="p"><selectFromSequence to="1000"/></p></section>', variant: 1, expect: { numVariants: 2, showsOf: [{ name: p, shows: "«≠b»" }, { name: p, shows: "«s»" }], diagnostics: [{ level: error, marks: 'variantsToExclude="b q"', quotes: ["`q`"] }] } }
    - { do: load, doenetML: *s, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠b»" }, { name: p, shows: "«≠s»" }], diagnostics: [{ level: error, marks: 'variantsToExclude="b q"', quotes: ["`q`"] }] } }
expectedFailures:
    cells:
        ref: "#5051"
        reason: "an unknown name gives no error"
        fails:
            - 'after step 2 (load): no error at "variantsToInclude=\"x w\""'
            - 'after step 3 (load): no error at "variantsToInclude=\"b q\""'
            - 'after step 4 (load): no error at "variantsToExclude=\"b q\""'
            - 'after step 5 (load): no error at "variantsToExclude=\"b q\""'
```

```yaml case
principle: CHOICES-2.9
name: beside other content, a problem whose variantsToExclude names every variant has them all, with an error at it
doenetML: <p>Hello!</p><problem><variantControl numVariants="2" variantsToExclude="a b"/><p name="p"><selectFromSequence to="1000"/></p></problem>
expect: { numVariants: 2, showsOf: [{ name: p, shows: "«a»" }], diagnostics: [{ level: error, marks: 'variantsToExclude="a b"' }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }], diagnostics: [{ level: error, marks: 'variantsToExclude="a b"' }] } }
expectedFailures:
    cells:
        ref: "#5051"
        reason: "names that exclude every variant leave one, a, with no error"
        fails:
            - "after the load: the document has 1 variants"
            - 'after the load: no error at "variantsToExclude=\"a b\""'
            - "after step 1 (load): p shows"
            - 'after step 1 (load): no error at "variantsToExclude=\"a b\""'
```

```yaml case
principle: CHOICES-2.9
name: a reference in a problem's variantControl is an error at it, and the name beside it is kept
doenetML: <problem><variantControl numVariants="3"/><p name="p"><selectFromSequence to="1000"/></p></problem>
variants: [3]
expect: { variant: c, showsOf: [{ name: p, shows: "«c»" }] }
steps:
    - { do: load, variant: 1, doenetML: '<p>Hello!</p><problem><variantControl numVariants="3" variantsToInclude="$v c"/><p name="p"><selectFromSequence to="1000"/></p></problem><text name="v">a</text>', expect: { numVariants: 1, showsOf: [{ name: p, shows: "«c»" }], diagnostics: [{ level: error, marks: 'variantsToInclude="$v c"' }] } }
expectedFailures:
    cells:
        ref: "#5054"
        reason: "the name written beside a reference is ignored with it, so the problem has all three variants"
        fails:
            - "after step 1 (load) (variant 3): p shows"
            - "after step 1 (load) (variant 3): the document has 3 variants"
```

```yaml case
principle: CHOICES-2.11
name: a problem's variantControl is followed where the variants around it are not unique, and each of its variants shows what it shows alone
doenetML: <problem name="P"><variantControl numVariants="3"/><p name="p"><selectFromSequence to="1000"/></p></problem>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }] } }
    # uniqueVariants="false" in the document
    - { do: load, variant: 1, doenetML: &da '<variantControl numVariants="30" uniqueVariants="false"/><p><selectFromSequence to="2"/></p><problem><variantControl numVariants="3" variantsToInclude="a"/><p name="p"><selectFromSequence to="1000"/></p></problem>', expect: { numVariants: 30, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 2, doenetML: *da, expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 4, doenetML: *da, expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 1, doenetML: &db '<variantControl numVariants="30" uniqueVariants="false"/><p><selectFromSequence to="2"/></p><problem><variantControl numVariants="3" variantsToInclude="b"/><p name="p"><selectFromSequence to="1000"/></p></problem>', expect: { showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: 2, doenetML: *db, expect: { showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: 4, doenetML: *db, expect: { showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: 1, doenetML: &dc '<variantControl numVariants="30" uniqueVariants="false"/><p><selectFromSequence to="2"/></p><problem><variantControl numVariants="3" variantsToExclude="a b"/><p name="p"><selectFromSequence to="1000"/></p></problem>', expect: { showsOf: [{ name: p, shows: "«c»" }] } }
    - { do: load, variant: 2, doenetML: *dc, expect: { showsOf: [{ name: p, shows: "«c»" }] } }
    - { do: load, variant: 8, doenetML: *dc, expect: { showsOf: [{ name: p, shows: "«c»" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "«c»" }] } }
    # uniqueVariants="false" in a section, in a document whose variants are unique
    - { do: load, variant: 1, doenetML: &sa '<section><variantControl numVariants="4" uniqueVariants="false"/><problem name="Q"><variantControl numVariants="3" variantsToExclude="b c"/><p name="p"><selectFromSequence to="1000"/></p></problem></section>', expect: { numVariants: 4, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 2, doenetML: *sa, expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 3, doenetML: *sa, expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 4, doenetML: *sa, expect: { showsOf: [{ name: p, shows: "«a»" }] } }
expectedFailures:
    cells:
        ref: "#5056"
        reason: "the problem's variant draws another number than it does alone"
        fails:
            - "after step 3 (load): p shows"
            - "after step 4 (load): p shows"
            - "after step 5 (load): p shows"
            - "after step 6 (load): p shows"
            - "after step 7 (load): p shows"
            - "after step 8 (load): p shows"
            - "after step 9 (load): p shows"
            - "after step 10 (load): p shows"
            - "after step 11 (load): p shows"
            - "after step 12 (reload): p shows"
            - "after step 13 (load): p shows"
            - "after step 14 (load): p shows"
            - "after step 15 (load): p shows"
            - "after step 16 (load): p shows"
```

```yaml case
principle: CHOICES-2.11
name: a problem's variantControl is followed where a selection beside it cannot be counted, before it, after it or in its section
doenetML: <problem name="P"><variantControl numVariants="3"/><p name="p"><selectFromSequence to="1000"/></p></problem>
variants: [3]
expect: { variant: c, showsOf: [{ name: p, shows: "«c»" }] }
steps:
    - { do: load, variant: 1, doenetML: &before '<number name="k">5</number><p><selectFromSequence to="$k"/></p><problem><variantControl numVariants="3" variantsToInclude="c"/><p name="p"><selectFromSequence to="1000"/></p></problem>', expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: &i [{ level: info, marks: '<selectFromSequence to="$k"/>' }] } }
    - { do: load, variant: 2, doenetML: *before, expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: *i } }
    - { do: load, variant: 3, doenetML: *before, expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: *i } }
    - { do: load, variant: 1, doenetML: &after '<problem><variantControl numVariants="3" variantsToInclude="c"/><p name="p"><selectFromSequence to="1000"/></p></problem><number name="k">5</number><p><selectFromSequence to="$k"/></p>', expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: *i } }
    - { do: load, variant: 2, doenetML: *after, expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: *i } }
    - { do: load, variant: 1, doenetML: &in '<section><variantControl numVariants="4"/><number name="k">5</number><p><selectFromSequence to="$k"/></p><problem name="Q"><variantControl numVariants="3" variantsToInclude="c"/><p name="p"><selectFromSequence to="1000"/></p></problem></section>', expect: { numVariants: 4, showsOf: [{ name: p, shows: "«c»" }], diagnostics: *i } }
    - { do: load, variant: 2, doenetML: *in, expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: *i } }
    - { do: load, variant: 3, doenetML: *in, expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: *i } }
    - { do: load, variant: 4, doenetML: *in, expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: *i } }
    # more combinations than are counted
    - { do: load, variant: 1, doenetML: &many '<p><selectFromSequence length="100000"/></p><p><selectFromSequence length="100000"/></p><problem><variantControl numVariants="3" variantsToInclude="c"/><p name="p"><selectFromSequence to="1000"/></p></problem>', expect: { showsOf: [{ name: p, shows: "«c»" }] } }
    - { do: load, variant: 2, doenetML: *many, expect: { showsOf: [{ name: p, shows: "«c»" }] } }
expectedFailures:
    cells:
        ref: "#5056"
        reason: "the problem's variant draws another number than it does alone"
        fails:
            - "after step 1 (load) (variant 3): p shows"
            - "after step 2 (load) (variant 3): p shows"
            - "after step 3 (load) (variant 3): p shows"
            - "after step 4 (load) (variant 3): p shows"
            - "after step 5 (load) (variant 3): p shows"
            - "after step 6 (load) (variant 3): p shows"
            - "after step 7 (load) (variant 3): p shows"
            - "after step 8 (load) (variant 3): p shows"
            - "after step 9 (load) (variant 3): p shows"
            - "after step 10 (load) (variant 3): p shows"
            - "after step 11 (load) (variant 3): p shows"
```

```yaml case
principle: [CHOICES-2.9, CHOICES-2.11]
name: where the variants around it are not unique, a variantControl with a name repeated and one unknown has an error for each, and the variant its other name leaves
doenetML: <section><variantControl numVariants="3"/><p name="p"><selectFromSequence to="1000"/></p></section>
variants: [3]
expect: { showsOf: [{ name: p, shows: "«c»" }] }
steps:
    - { do: load, variant: 1, doenetML: &x '<variantControl numVariants="30" uniqueVariants="false"/><p><selectFromSequence to="2"/></p><section><variantControl numVariants="3" variantNames="x X z y" variantsToInclude="y q"/><p name="p"><selectFromSequence to="1000"/></p></section>', expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: &e [{ level: error, marks: 'variantNames="x X z y"' }, { level: error, marks: 'variantsToInclude="y q"' }] } }
    - { do: load, variant: 2, doenetML: *x, expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: *e } }
    - { do: load, variant: 1, doenetML: '<number name="k">5</number><p><selectFromSequence to="$k"/></p><problem><variantControl numVariants="3" variantsToInclude="c q"/><p name="p"><selectFromSequence to="1000"/></p></problem>', expect: { showsOf: [{ name: p, shows: "«c»" }], diagnostics: [{ level: info, marks: '<selectFromSequence to="$k"/>' }, { level: error, marks: 'variantsToInclude="c q"' }] } }
expectedFailures:
    cells:
        ref: "#5056, #5051"
        reason: "the variant draws another number than it does alone, and the unknown name gives no error"
        fails:
            - "after step 1 (load) (variant 3): p shows"
            - 'after step 1 (load) (variant 3): no error at "variantsToInclude=\"y q\""'
            - "after step 2 (load) (variant 3): p shows"
            - 'after step 2 (load) (variant 3): no error at "variantsToInclude=\"y q\""'
            - "after step 3 (load) (variant 3): p shows"
            - 'after step 3 (load) (variant 3): no error at "variantsToInclude=\"c q\""'
```

```yaml case
principle: CHOICES-2.9
name: in a document whose variants are not unique, a problem whose variantsToInclude names no variant isn't left with one, and has an error at it
# two problems of a thousand variants each, so a repeat by chance is negligible
doenetML: |
    <variantControl numVariants="30" uniqueVariants="false"/>
    <problem name="A"><variantControl numVariants="1000" variantsToInclude="kiwi"/><p><selectFromSequence name="n" to="1000000"/></p></problem>
    <problem name="B"><variantControl numVariants="1000" variantsToInclude="grape"/><p><selectFromSequence name="n" to="1000000"/></p></problem>
    <p name="p">$A.n $B.n</p>
expect: { showsOf: [{ name: p, shows: "«a»" }], diagnostics: &d [{ level: error, marks: 'variantsToInclude="kiwi"', quotes: ["`kiwi`"] }, { level: error, marks: 'variantsToInclude="grape"', quotes: ["`grape`"] }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }], diagnostics: *d } }
expectedFailures:
    cells:
        ref: "#5051"
        reason: "an unknown name gives no error, and leaves each problem one variant, so both show the same in every variant of the document"
        fails:
            - 'after the load: no error at "variantsToInclude=\"kiwi\""'
            - 'after the load: no error at "variantsToInclude=\"grape\""'
            - "after step 1 (load): p shows"
            - 'after step 1 (load): no error at "variantsToInclude=\"kiwi\""'
            - 'after step 1 (load): no error at "variantsToInclude=\"grape\""'
```

```yaml case
principle: CHOICES-2.11
name: four problems of the same three variants show at most three numbers between them, in a document whose variants are not unique
# of four problems alike, two are in the same one of their three variants, so they show the same number
doenetML: <variantControl numVariants="30" uniqueVariants="false"/><problem name="A"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><problem name="B"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><problem name="C"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><problem name="D"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><p name="t"><boolean>$A.n = $B.n or $A.n = $C.n or $A.n = $D.n or $B.n = $C.n or $B.n = $D.n or $C.n = $D.n</boolean></p>
variants: [1, 2, 3]
expect: { numVariants: 30, showsOf: [{ name: t, shows: "true" }] }
steps:
    - { do: load, doenetML: '<p><selectFromSequence length="100000"/></p><p><selectFromSequence length="100000"/></p><problem name="A"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><problem name="B"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><problem name="C"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><problem name="D"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><p name="t"><boolean>$A.n = $B.n or $A.n = $C.n or $A.n = $D.n or $B.n = $C.n or $B.n = $D.n or $C.n = $D.n</boolean></p>', expect: { numVariants: 100, showsOf: [{ name: t, shows: "true" }] } }
    - { do: load, doenetML: '<problem name="A"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><problem name="B"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><problem name="C"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><problem name="D"><variantControl numVariants="3"/><p><selectFromSequence name="n" to="1000"/></p></problem><p name="t"><boolean>$A.n = $B.n or $A.n = $C.n or $A.n = $D.n or $B.n = $C.n or $B.n = $D.n or $C.n = $D.n</boolean></p><number name="k">5</number><p><selectFromSequence to="$k"/></p>', expect: { numVariants: 100, showsOf: [{ name: t, shows: "true" }], diagnostics: [{ level: info, marks: '<selectFromSequence to="$k"/>' }] } }
expectedFailures:
    cells:
        ref: "#5056"
        reason: "problems alike draw different numbers in the same one of their variants"
        fails:
            - "after the load (variant 1): t shows"
            - "after step 1 (load) (variant 1): t shows"
            - "after step 2 (load) (variant 1): t shows"
            - "after the load (variant 2): t shows"
            - "after step 1 (load) (variant 2): t shows"
            - "after step 2 (load) (variant 2): t shows"
            - "after the load (variant 3): t shows"
            - "after step 1 (load) (variant 3): t shows"
            - "after step 2 (load) (variant 3): t shows"
```

```yaml case
principle: variantControl.unique-variants
name: where the variants around them are not unique, problems are not in the same ones of their variants in every variant of the document
# two problems of a thousand variants each, so a repeat by chance is negligible
doenetML: |
    <variantControl numVariants="30" uniqueVariants="false"/>
    <problem name="A"><variantControl numVariants="1000"/><p><selectFromSequence name="n" to="1000000"/></p></problem>
    <problem name="B"><variantControl numVariants="1000"/><p><selectFromSequence name="n" to="1000000"/></p></problem>
    <p name="p">$A.n $B.n</p>
expect: { showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }] } }
    # more combinations than are counted
    - { do: load, variant: 1, doenetML: &many '<p><selectFromSequence length="100000"/></p><p><selectFromSequence length="100000"/></p><problem name="A"><variantControl numVariants="1000"/><p><selectFromSequence name="n" to="1000000"/></p></problem><problem name="B"><variantControl numVariants="1000"/><p><selectFromSequence name="n" to="1000000"/></p></problem><p name="p">$A.n $B.n</p>', expect: { showsOf: [{ name: p, shows: "«m»" }] } }
    - { do: load, variant: 2, doenetML: *many, expect: { showsOf: [{ name: p, shows: "«≠m»" }] } }
    # a selection that can't be counted
    - { do: load, variant: 1, doenetML: &after '<problem name="A"><variantControl numVariants="1000"/><p><selectFromSequence name="n" to="1000000"/></p></problem><problem name="B"><variantControl numVariants="1000"/><p><selectFromSequence name="n" to="1000000"/></p></problem><p name="p">$A.n $B.n</p><number name="k">5</number><p><selectFromSequence to="$k"/></p>', expect: { showsOf: [{ name: p, shows: "«k»" }], diagnostics: &i [{ level: info, marks: '<selectFromSequence to="$k"/>' }] } }
    - { do: load, variant: 2, doenetML: *after, expect: { showsOf: [{ name: p, shows: "«≠k»" }], diagnostics: *i } }
```

```yaml case
principle: CHOICES-2.11
name: problems whose own variants are not unique have a variant of the document for each combination of them, and each answer gives credit for its own
# numbers of over a million each, so a repeat by chance is negligible
doenetML: |
    <problem><variantControl numVariants="2" uniqueVariants="false"/><p>Enter <selectFromSequence from="1000000" to="2000000" name="m"/>: <answer name="ans1"><mathInput name="mi1"/><award>$m</award></answer></p></problem>
    <problem><variantControl numVariants="2" uniqueVariants="false"/><p>Enter <selectFromSequence from="3000000" to="5000000" name="n"/>: <answer name="ans2"><mathInput name="mi2"/><award>$n</award></answer></p></problem>
    <triggerSet name="fill"><updateValue target="$mi1" newValue="$m"/><updateValue target="$mi2" newValue="$n"/></triggerSet>
    <triggerSet name="wrong"><updateValue target="$mi1" newValue="$m+1"/><updateValue target="$mi2" newValue="$n+1"/></triggerSet>
    <p name="p">$m $n</p><p name="q"><boolean>$m >= 1000000 and $m &lt;= 2000000 and $n >= 3000000 and $n &lt;= 5000000</boolean></p>
    <p name="pm">$m</p><p name="pn">$n</p>
    <p name="cm">$ans1.submittedResponse</p><p name="cn">$ans2.submittedResponse</p><p name="c">$ans1.creditAchieved $ans2.creditAchieved</p>
expect: { variantNames: [a, b, c, d], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: pm, shows: "«m2»" }, { name: pn, shows: "«n2»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: click, name: fill, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«m2»" }, { name: cn, shows: "«n2»" }, { name: c, shows: "1 1" }] } }
    - { do: click, name: wrong, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«≠m2»" }, { name: cn, shows: "«≠n2»" }, { name: c, shows: "0 0" }] } }
    - { do: click, name: fill, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«m2»" }, { name: cn, shows: "«n2»" }, { name: c, shows: "1 1" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: pm, shows: "«m3»" }, { name: pn, shows: "«n3»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: click, name: fill, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«m3»" }, { name: cn, shows: "«n3»" }, { name: c, shows: "1 1" }] } }
    - { do: click, name: wrong, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«≠m3»" }, { name: cn, shows: "«≠n3»" }, { name: c, shows: "0 0" }] } }
    - { do: click, name: fill, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«m3»" }, { name: cn, shows: "«n3»" }, { name: c, shows: "1 1" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: pm, shows: "«m4»" }, { name: pn, shows: "«n4»" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: q, shows: "true" }] } }
    - { do: click, name: fill, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«m4»" }, { name: cn, shows: "«n4»" }, { name: c, shows: "1 1" }] } }
    - { do: click, name: wrong, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«≠m4»" }, { name: cn, shows: "«≠n4»" }, { name: c, shows: "0 0" }] } }
    - { do: click, name: fill, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«m4»" }, { name: cn, shows: "«n4»" }, { name: c, shows: "1 1" }] } }
    - { do: load, variant: 5, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }, { name: pm, shows: "«m1»" }, { name: pn, shows: "«n1»" }] } }
    - { do: click, name: fill, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«m1»" }, { name: cn, shows: "«n1»" }, { name: c, shows: "1 1" }] } }
    - { do: click, name: wrong, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«≠m1»" }, { name: cn, shows: "«≠n1»" }, { name: c, shows: "0 0" }] } }
    - { do: click, name: fill, expect: {} }
    - { do: submit, name: ans1, expect: {} }
    - { do: submit, name: ans2, expect: { showsOf: [{ name: cm, shows: "«m1»" }, { name: cn, shows: "«n1»" }, { name: c, shows: "1 1" }] } }
```
