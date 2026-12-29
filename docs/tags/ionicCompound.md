# `<ionicCompound>`

What an `<ionicCompound>` does: the formula two ions make, how it is written, and what other
content gives. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`ionicCompound.formula`, and under it the cases that check it, run on the JavaScript core and the
cells core. An ion's element and charge are the [`<ion>`](ion.md) spec's.

A result reads as the principle cases do: `shows` is what the document shows, a compound its symbols
as upright text, `\text{Li}_{2} \text{O}`; a reference check is a reference's exact `value`.

## The formula

### ionicCompound.formula: the fewest of each ion that together have no charge

**Statement.** An `<ionicCompound>` holds two ions, one of positive charge and one of negative, each
an `<ion>` or an `<atom>`, written in it or by reference; an atom stands for its element's common
ion (ion.charge). Its formula has the fewest of each that together have no charge, in the order
written: two lithium and one oxygen, one magnesium and one sulfur, not two of each. A charge that
changes changes it.

```yaml case
name: from atoms, from ions, from one of each, and from ions by reference
doenetML: |
    <setup><atom name="Li" symbol="Li"/><atom name="O" symbol="O"/><atom name="Ca" symbol="Ca"/><atom name="P" symbol="P"/><atom name="Mg" symbol="Mg"/><atom name="S" symbol="S"/><atom name="Na" symbol="Na"/><atom name="Cl" symbol="Cl"/><ion name="i" symbol="Fe" charge="3"/><ion name="j" symbol="O"/></setup>
    <p name="p"><ionicCompound>$Li$O</ionicCompound></p>
    <p name="q"><ionicCompound>$Ca<ion>$P</ion></ionicCompound></p>
    <p name="r"><ionicCompound><ion>$Mg</ion><ion>$S</ion></ionicCompound></p>
    <p name="s"><ionicCompound><ion>$Na</ion>$Cl</ionicCompound></p>
    <p name="t"><ionicCompound>$i$j</ionicCompound></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Li}_{2} \\text{O}" }
        - { name: q, shows: "\\text{Ca}_{3} \\text{P}_{2}" }
        - { name: r, shows: "\\text{Mg} \\text{S}" }
        - { name: s, shows: "\\text{Na} \\text{Cl}" }
        - { name: t, shows: "\\text{Fe}_{2} \\text{O}_{3}" }
```

```yaml case
name: in the order written, the anion first too, and with the charges written
doenetML: |
    <p name="p"><ionicCompound><atom symbol="O"/><atom symbol="Li"/></ionicCompound></p>
    <p name="q"><ionicCompound><ion symbol="Al" charge="3"/><ion symbol="O" charge="-2"/></ionicCompound></p>
    <p name="r"><ionicCompound><ion symbol="Pb" charge="4"/><ion symbol="O" charge="-2"/></ionicCompound></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{O} \\text{Li}_{2}" }
        - { name: q, shows: "\\text{Al}_{2} \\text{O}_{3}" }
        - { name: r, shows: "\\text{Pb} \\text{O}_{2}" }
```

### ionicCompound.shows: symbols with subscripts, and a product as a math

**Statement.** The compound shows its two symbols, each with how many of it as a subscript when
there is more than one. Its `latex` is that, its `text` is `Li_2 O`, and its `math` the product of
the two, each symbol one variable. In a `<math>` it is its `math`.

```yaml case
name: its latex, its text and its math, and a reference to it
doenetML: |
    <setup><ionicCompound name="c"><ion symbol="Li"/><ion symbol="O"/></ionicCompound></setup>
    <p name="p">$c | $c.latex | <m>$c</m></p>
    <p name="q">$c.math | <math>$c</math> | <math extend="$c"/></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Li}_{2} \\text{O} | \\text{Li}_{2} \\text{O} | \\text{Li}_{2} \\text{O}" }
        - { name: q, shows: "\\operatorname{Li}_{2} O | \\operatorname{Li}_{2} O | \\operatorname{Li}_{2} O" }
    references:
        - { ref: $c.text, value: Li_2 O }
```

### ionicCompound.answer: an answer that is a compound takes its formula

**Statement.** An ionic compound is the right response of an `<answer>` that holds it, written there
or in a `<math>` in it. With `splitSymbols="false"` the symbols are written apart, `Mg S`, unless a
subscript parts them, `Li_2O`: `MgS` is one variable, and wrong. A formula with other counts is
wrong.

```yaml case
name: written in an answer, and in a math in one
doenetML: |
    <setup><atom name="Li" symbol="Li"/><atom name="O" symbol="O"/><atom name="Ca" symbol="Ca"/><atom name="P" symbol="P"/></setup>
    <p><answer name="a" splitSymbols="false"><ionicCompound>$Li$O</ionicCompound></answer></p>
    <p><answer name="b" splitSymbols="false"><math><ionicCompound>$Ca<ion>$P</ion></ionicCompound></math></answer></p>
expect: { shows: "[answer] [answer]" }
steps:
    - { do: typeMath, name: a, value: "LiO", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: a, value: "Li O", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: a, value: "Li_2O", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: b, value: "Ca_3P", expect: {} }
    - { do: submit, name: b, expect: { references: [{ ref: $b.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: b, value: "Ca_3P_2", expect: {} }
    - { do: submit, name: b, expect: { references: [{ ref: $b.creditAchieved, value: 1 }] } }
```

```yaml case
name: two symbols with no subscript between them are written apart
doenetML: |
    <setup><atom name="Mg" symbol="Mg"/><atom name="S" symbol="S"/><atom name="Sr" symbol="Sr"/><atom name="I" symbol="I"/></setup>
    <p><answer name="a" splitSymbols="false"><ionicCompound><ion>$Mg</ion><ion>$S</ion></ionicCompound></answer></p>
    <p><answer name="b" splitSymbols="false"><ionicCompound><ion>$Sr</ion>$I</ionicCompound></answer></p>
expect: { shows: "[answer] [answer]" }
steps:
    - { do: typeMath, name: a, value: "MgS", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: a, value: "Mg S", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: b, value: "SrI_2", expect: {} }
    - { do: submit, name: b, expect: { references: [{ ref: $b.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: b, value: "Sr I_2", expect: {} }
    - { do: submit, name: b, expect: { references: [{ ref: $b.creditAchieved, value: 1 }] } }
```

## Other content

### ionicCompound.two-ions: other than one cation and one anion make no compound

**Statement.** An `<ionicCompound>` of other than two ions, or of two that aren't one of positive
charge and one of negative, is no compound: it shows `[Invalid Ionic Compound]`, in the document's
language (document.language), its `text` and `latex` say the same, and its `math` is a blank. As written, that is a warning at the tag
(DIAGNOSTICS-2.1); where a charge can change, there is an info at the tag at load, and it stays
(DIAGNOSTICS-2.2, DIAGNOSTICS-2.9). An ion that names no element is no ion (ion.no-element), so
there is no compound with one either; where it is an error, that error is the one diagnostic
(DIAGNOSTICS-2.4). Text in it is ignored, with a warning at the tag.

```yaml case
name: three ions, one, or none
doenetML: |
    <p name="p"><ionicCompound name="a"><ion symbol="Li"/><ion symbol="O"/><ion symbol="Ca"/></ionicCompound> <ionicCompound name="b"><ion symbol="Li"/></ionicCompound> <ionicCompound name="c"/></p>
    <p name="q">$a.text $a.latex [$a.math]</p>
expect:
    showsOf:
        - { name: p, shows: "[\\text{Invalid Ionic Compound}] [\\text{Invalid Ionic Compound}] [\\text{Invalid Ionic Compound}]" }
        - { name: q, shows: "[Invalid Ionic Compound] [\\text{Invalid Ionic Compound}] [＿]" }
    diagnostics:
        - { level: warning, marks: '<ionicCompound name="a"><ion symbol="Li"/><ion symbol="O"/><ion symbol="Ca"/></ionicCompound>' }
        - { level: warning, marks: '<ionicCompound name="b"><ion symbol="Li"/></ionicCompound>' }
        - { level: warning, marks: '<ionicCompound name="c"/>' }
```

```yaml case
name: two cations, or an ion with no charge
doenetML: |
    <setup><atom name="Li" symbol="Li"/><atom name="Ca" symbol="Ca"/></setup>
    <p name="p"><ionicCompound name="a">$Li$Ca</ionicCompound> <ionicCompound name="b">$Li<ion symbol="He"/></ionicCompound></p>
    <p name="q">$a.text $a.latex [$a.math]</p>
expect:
    showsOf:
        - { name: p, shows: "[\\text{Invalid Ionic Compound}] [\\text{Invalid Ionic Compound}]" }
        - { name: q, shows: "[Invalid Ionic Compound] [\\text{Invalid Ionic Compound}] [＿]" }
    diagnostics:
        - { level: warning, marks: '<ionicCompound name="a">$Li$Ca</ionicCompound>' }
        - { level: warning, marks: '<ionicCompound name="b">$Li<ion symbol="He"/></ionicCompound>' }
expectedFailures:
    cells:
        ref: "#5529"
        reason: "no warning at two ions that make no compound"
        fails:
            - 'after the load: no warning at "<ionicCompound name=\"a\">'
            - 'after the load: no warning at "<ionicCompound name=\"b\">'
```

```yaml case
name: what it shows as no compound is in the document's language
principle: document.language
locale: es
doenetML: <p name="p"><ionicCompound name="a"><atom symbol="Li"/><atom symbol="Ca"/></ionicCompound></p><p name="q">$a.text</p>
expect:
    showsOf: [{ name: p, shows: "[\\text{Compuesto iónico no válido}]" }, { name: q, shows: "[Compuesto iónico no válido]" }]
    diagnostics: [{ level: warning, marks: '<ionicCompound name="a"><atom symbol="Li"/><atom symbol="Ca"/></ionicCompound>' }]
expectedFailures:
    cells:
        ref: "#5529, #5573"
        reason: "the words are in English, with no warning"
        fails:
            - 'p shows'
            - 'q shows'
            - 'no warning at "<ionicCompound name=\"a\"><atom symbol=\"Li\"/><atom symbol=\"Ca\"/></ionicCompound>"'
```

```yaml case
principle: [DIAGNOSTICS-2.2, DIAGNOSTICS-2.9]
name: charges from inputs change the formula, and there is an info at load that stays
doenetML: |
    <mathInput name="c1" prefill="1"/><mathInput name="c2" prefill="-2"/>
    <p name="p"><ionicCompound name="a"><ion symbol="Fe" charge="$c1"/><ion symbol="O" charge="$c2"/></ionicCompound></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Fe}_{2} \\text{O}" }
    diagnostics:
        - { level: info, marks: 'charge="$c1"' }
        - { level: info, marks: 'charge="$c2"' }
        - { level: info, marks: '<ionicCompound name="a"><ion symbol="Fe" charge="$c1"/><ion symbol="O" charge="$c2"/></ionicCompound>' }
steps:
    - do: typeMath
      name: c1
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "\\text{Fe}_{2} \\text{O}_{3}" }
    - do: typeMath
      name: c2
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "[\\text{Invalid Ionic Compound}]" }
    - do: typeMath
      name: c2
      value: "-3"
      expect:
          showsOf:
              - { name: p, shows: "\\text{Fe} \\text{O}" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "charge=\"$c1\""'
            - 'no info at "charge=\"$c2\""'
            - 'after the load: no info at "<ionicCompound name=\"a\">'
            - 'after step 1 (typeMath): no info at "<ionicCompound name=\"a\">'
            - 'after step 3 (typeMath): no info at "<ionicCompound name=\"a\">'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "charge=\"$c1\""'
            - 'no info at "charge=\"$c2\""'
            - 'no info at "<ionicCompound name=\"a\">'
```

```yaml case
principle: DIAGNOSTICS-2.1
name: text beside the two ions is ignored, with a warning
doenetML: <p name="p"><ionicCompound><ion symbol="Li"/> and <ion symbol="O"/></ionicCompound></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Li}_{2} \\text{O}" }
    diagnostics:
        - { level: warning, marks: <ionicCompound><ion symbol="Li"/> and <ion symbol="O"/></ionicCompound> }
expectedFailures:
    cells:
        ref: "#5525"
        reason: "the compound is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "<ionicCompound>'
            - 'after the load: unexpected error cells-unsupported at "<ionicCompound>'
```

```yaml case
principle: DIAGNOSTICS-2.5
name: an ion of no element makes no compound, and the rest of the document is shown
doenetML: |
    <p name="p"><ionicCompound name="c"><ion symbol="Xx" charge="2"/><ion symbol="O"/></ionicCompound></p>
    <p name="q">$c.math b</p>
expect:
    showsOf: [{ name: q, shows: "＿ b" }]
    diagnostics: [{ level: error, marks: 'symbol="Xx"' }]
expectedFailures:
    js:
        ref: "#5570"
        reason: "the document does not load"
        fails:
            - "does not load: Error: unexpected value null"
    cells:
        ref: "#5521"
        reason: "no error at a symbol of no element"
        fails:
            - 'after the load: no error at "symbol=\"Xx\""'
```

### ionicCompound.no-attributes: it has no `symbol`, `atomicNumber` or `charge`

**Statement.** A compound's ions are written in it. A `symbol`, an `atomicNumber` or a `charge` on
the `<ionicCompound>` itself is an attribute the tag doesn't have (DIAGNOSTICS-2.8).

```yaml case
principle: DIAGNOSTICS-2.8
name: a symbol, an atomic number and a charge on the compound are errors
doenetML: <p name="p"><ionicCompound symbol="Li" atomicNumber="3" charge="1"><ion symbol="Li"/><ion symbol="O"/></ionicCompound></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Li}_{2} \\text{O} ⟦⟧⟦⟧⟦⟧" }
    diagnostics:
        - { level: error, marks: symbol="Li" }
        - { level: error, marks: atomicNumber="3" }
        - { level: error, marks: charge="1" }
expectedFailures:
    js:
        ref: "#5530"
        reason: "the attributes are taken, and do nothing"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "symbol=\"Li\""'
            - 'after the load: no error at "atomicNumber=\"3\""'
            - 'after the load: no error at "charge=\"1\""'
```
