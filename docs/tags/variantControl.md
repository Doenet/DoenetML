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
- an attribute that can't be followed (a reference, an empty list, a name written twice, names that
  exclude every variant) is an error at it, and the document loads (CHOICES-2.9);
- how a list of names is split: LISTS-1.6. Which option a variant's name picks:
  `select.option-select-for-variants`.

What a case checks of the variants, their number, their names and the one loaded, is what the core
tells the page that shows the document. A selection of one of a thousand numbers is written `«a»`.
With unique variants, two variants never draw the same, so `«≠a»` in another variant is certain.

## How many variants

### variantControl.num-variants: `numVariants` is how many variants there are, 100 unless written

**Statement.** `numVariants="5"` gives a document five variants, or as many as there are combinations
of its selections, when those are fewer (CHOICES-2.10): `numVariants="10"` for a letter from `x` to
`z` gives three. With no `numVariants`, or no `<variantControl>`, it is 100, except where the variants
are named: then CHOICES-2.10 says how many there are.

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

### variantControl.num-variants-limits: `numVariants` is rounded to a whole number from 1 to 1000

**Statement.** A `numVariants` that isn't whole is rounded to the nearest whole number
(ATTRIBUTES-1.1). Below 1 it is 1, and above 1000 it is 1000: whether a diagnostic says so is an open
item.

```yaml case
name: numVariants that isn't whole is rounded
doenetML: <variantControl numVariants="3.5"/><selectFromSequence length="10000000000"/>
expect: { variantNames: [a, b, c, d] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3.4"/><selectFromSequence length="10000000000"/>', expect: { numVariants: 3 } }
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
loads it whatever number is asked for.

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
four variants `cat`, `c`, `d` and `e`. Names past the number of variants are not used.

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
left keeps its name and shows what it showed without them, and they are numbered again from 1.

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

## Seeds

### variantControl.seeds: variants with the same seed draw the same

**Statement.** `seeds` lists a seed for each variant, in order. What a variant draws from its seed,
rather than as one of the document's combinations, is what that seed gives, whatever the variant's
number: the selections of a document whose variants aren't unique (`uniqueVariants="false"`, or more
combinations than are counted), and a sampler with `variantDeterminesSeed`.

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

## Open items

- **A variant asked for by what isn't a whole number**: not stated. A page may ask for 2.5 or for
  what is no number. Both cores round the one and load the first variant for the other; the
  JavaScript core also gives an info, with no place in the DoenetML, and the cells core none.
- **A `numVariants` below 1 or above 1000**: whether it has a diagnostic is not stated, so no case
  shows one. Both cores give none.
- **More `variantNames` than variants**: whether the names left over have a diagnostic is not stated, so
  no case shows any. Both cores give none, for `numVariants="2" variantNames="cat dog cow"` and
  also where the combinations are what makes there be fewer variants than names, as with
  `variantNames="cat dog cow"` and a number from 1 to 2.
- **Fewer `seeds` than variants**: not stated. Both cores ignore every seed written, with no
  diagnostic.
- **`variantsToInclude` in another order**: not stated. Both cores number the variants in the order
  `variantsToInclude` names them.
