# `<ion>`

What an `<ion>` does: which element it is of, its charge, how it is written, and its name in words.
This is a tag spec ([README](README.md)): each statement has an id from what it says, `ion.charge`,
and under it the cases that check it, run on the JavaScript core and the cells core. An ion is an
[`<atom>`](atom.md) with a charge; the compound two ions make is an
[`<ionicCompound>`](ionicCompound.md). Its `name`, and what it shows with no element,
are in the document's language (document.language).

A result reads as the principle cases do: `shows` is what the document shows, an ion its symbol as
upright text with its charge as a superscript, `\text{Fe}^{2+}`; a reference check is a reference's
exact `value`.

## The element

### ion.element: `symbol`, `atomicNumber`, or an `<atom>` in it or that it is made from, names the element

**Statement.** An `<ion>` is of the element its `symbol`, in any case and with any spaces around it,
or its `atomicNumber` names, as an atom is (atom.element), or of the element of the `<atom>` written
in it, there or by reference, or of the one it is made from (`<ion extend="$a"/>`). A reference to a
text input or a math input is followed.

```yaml case
name: by symbol, by atomic number, by an atom in it, and made from an atom
doenetML: |
    <setup><atom name="a" symbol="Cl"/></setup>
    <p name="p"><ion symbol="Cl"/> <ion symbol="cl"/> <ion atomicNumber="17"/> <ion>$a</ion> <ion><atom symbol="Cl"/></ion> <ion extend="$a"/></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Cl}^- \\text{Cl}^- \\text{Cl}^- \\text{Cl}^- \\text{Cl}^- \\text{Cl}^-" }
```

```yaml case
name: spaces around its symbol are ignored
doenetML: <p name="p"><ion symbol=" na "/></p>
expect: { showsOf: [{ name: p, shows: "\\text{Na}^+" }] }
expectedFailures:
    js:
        ref: "#5586"
        reason: "a symbol with spaces around it names no element"
        fails:
            - "after the load: p shows"
```

```yaml case
principle: [ATTRIBUTES-1.2, DIAGNOSTICS-2.9, SAVING-2.1]
name: an ion whose symbol and charge are inputs follows them, and is kept by a reload
doenetML: |
    <textInput name="ti" prefill="Ca"/><mathInput name="mi" prefill="2"/>
    <setup><ion name="i" symbol="$ti" charge="$mi"/></setup>
    <p name="p">$i $i.name $i.charge</p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Ca}^{2+} Calcium 2" }
    diagnostics:
        - { level: info, marks: 'symbol="$ti"' }
        - { level: info, marks: 'charge="$mi"' }
steps:
    - do: typeText
      name: ti
      value: Fe
      expect:
          showsOf:
              - { name: p, shows: "\\text{Fe}^{2+} Iron (II) 2" }
    - do: typeMath
      name: mi
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "\\text{Fe}^{3+} Iron (III) 3" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "\\text{Fe}^{3+} Iron (III) 3" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "symbol=\"$ti\""'
            - 'no info at "charge=\"$mi\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "symbol=\"$ti\""'
            - 'no info at "charge=\"$mi\""'
```

### ion.one-element: of two things that name the element, one is used

**Statement.** Of two `<atom>`s written in an ion, the last names the element (REFERENCES-1.7), with
an info at the one it replaces (DIAGNOSTICS-2.1). An atom written in an ion comes before the ion's
`symbol` or `atomicNumber`, and `symbol` before `atomicNumber`; the attribute ignored has a warning
at it (DIAGNOSTICS-2.8). Text written in an ion is ignored, with a warning at the tag.

```yaml case
principle: REFERENCES-1.7
name: of two atoms in an ion the last is used
doenetML: <p name="p"><ion><atom symbol="Na"/><atom symbol="Cl"/></ion></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Cl}^-" }
    diagnostics:
        - { level: info, marks: <atom symbol="Na"/> }
expectedFailures:
    js:
        ref: "#5522"
        reason: "the first atom is used, with no info"
        fails:
            - "after the load: p shows"
            - 'after the load: no info at "<atom symbol=\"Na\"/>"'
    cells:
        ref: "#5522"
        reason: "the first atom is used, with no info"
        fails:
            - "after the load: p shows"
            - 'after the load: no info at "<atom symbol=\"Na\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: an atom comes before the symbol or the atomic number, and the symbol before the atomic number, each with a warning
doenetML: <p name="p"><ion symbol="Na"><atom symbol="Cl"/></ion> <ion symbol="Na" atomicNumber="17"/> <ion atomicNumber="11"><atom symbol="Cl"/></ion></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Cl}^- \\text{Na}^+ \\text{Cl}^-" }
    diagnostics:
        - { level: warning, marks: symbol="Na" }
        - { level: warning, marks: atomicNumber="17" }
        - { level: warning, marks: atomicNumber="11" }
expectedFailures:
    js:
        ref: "#5521"
        reason: "no warning at the attribute it ignores"
        fails:
            - 'after the load: no warning at "symbol=\"Na\""'
            - 'after the load: no warning at "atomicNumber=\"17\""'
            - 'after the load: no warning at "atomicNumber=\"11\""'
    cells:
        ref: "#5521"
        reason: "no warning at the attribute it ignores"
        fails:
            - 'after the load: no warning at "symbol=\"Na\""'
            - 'after the load: no warning at "atomicNumber=\"17\""'
            - 'after the load: no warning at "atomicNumber=\"11\""'
```

```yaml case
principle: DIAGNOSTICS-2.1
name: text in an ion is ignored, with a warning at the tag
doenetML: <p name="p"><ion symbol="Na">Cl</ion></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Na}^+" }
    diagnostics:
        - { level: warning, marks: <ion symbol="Na">Cl</ion> }
expectedFailures:
    cells:
        ref: "#5525"
        reason: "the ion is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "<ion symbol=\"Na\">'
            - 'after the load: unexpected error cells-unsupported at "<ion symbol=\"Na\">'
```

### ion.no-element: with no element named it is no ion

**Statement.** An `<ion>` that nothing names an element of is an error at the tag, and one whose
attribute, as written, names none an error at the attribute, as an atom's, and its error box is all
that is shown for it (atom.no-element). While what its attribute reads names none, it shows
`[Invalid Chemical Symbol]`, and its `name`, `symbol` and `math` are blanks.

```yaml case
name: no element, and a symbol of no element, are errors
doenetML: <ion name="i"/><ion name="j" symbol="Xx"/><p name="p">[$i.name] [$j.name]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿] [＿]" }
    diagnostics:
        - { level: error, marks: '<ion name="i"/>' }
        - { level: error, marks: 'symbol="Xx"' }
expectedFailures:
    js:
        ref: "#5521"
        reason: "no error at an ion that names no element"
        fails:
            - 'after the load: no error at "<ion name=\"i\"/>"'
            - 'after the load: no error at "symbol=\"Xx\""'
    cells:
        ref: "#5521"
        reason: "no error at an ion that names no element"
        fails:
            - 'after the load: no error at "<ion name=\"i\"/>"'
            - 'after the load: no error at "symbol=\"Xx\""'
```

```yaml case
principle: DIAGNOSTICS-1.2
name: one in error shows its error box alone
doenetML: <p name="p">a <ion/> b <ion atomicNumber="0"/> c</p>
expect:
    showsOf: [{ name: p, shows: "a ⟦⟧ b ⟦⟧ c" }]
    diagnostics: [{ level: error, marks: <ion/> }, { level: error, marks: 'atomicNumber="0"' }]
expectedFailures:
    js:
        ref: "#5521"
        reason: "it has no error, and says it is invalid"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<ion/>"'
            - 'after the load: no error at "atomicNumber=\"0\""'
    cells:
        ref: "#5521"
        reason: "it has no error, and says it is invalid"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<ion/>"'
            - 'after the load: no error at "atomicNumber=\"0\""'
```

```yaml case
principle: DIAGNOSTICS-2.9
name: while an input names no element
doenetML: |
    <textInput name="ti" prefill="Q"/>
    <setup><ion name="i" symbol="$ti" charge="2"/></setup>
    <p name="p">$i [$i.name] [$i.symbol] [$i.math]</p>
expect:
    showsOf:
        - { name: p, shows: "[\\text{Invalid Chemical Symbol}] [＿] [＿] [＿]" }
    diagnostics:
        - { level: info, marks: 'symbol="$ti"' }
steps:
    - do: typeText
      name: ti
      value: Mg
      expect:
          showsOf:
              - { name: p, shows: "\\text{Mg}^{2+} [Magnesium] [Mg] [\\operatorname{Mg}^{\\operatorname{2+}}]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "symbol=\"$ti\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "symbol=\"$ti\""'
```

## The charge

### ion.charge: `charge` is its charge, or else the charge of the element's common ion

**Statement.** `charge` is the ion's charge, a whole number, positive for a cation and negative for
an anion; one that isn't whole is rounded (ATTRIBUTES-1.1). With no `charge` it is the charge of the
element's most common ion (`chargeOfCommonIon`, atom.properties), or 0 for an element the table has
none for, such as iron or helium. Text that is no number is an error at the attribute, and an empty
`charge` a warning, each read as not written (DIAGNOSTICS-2.8). While the value `charge` reads is a
blank, the ion has no charge: it is 0.

```yaml case
name: with no charge written, the common ion's, or 0
doenetML: |
    <setup><ion name="a" symbol="H"/><ion name="b" symbol="Cl"/><ion name="c" symbol="Mg"/><ion name="d" symbol="P"/><ion name="e" symbol="Fe"/><ion name="f" symbol="He"/></setup>
    <p name="p">$a.charge $b.charge $c.charge $d.charge $e.charge $f.charge</p>
expect:
    showsOf:
        - { name: p, shows: "1 -1 2 -3 0 0" }
```

```yaml case
name: a charge written, whatever the common ion's
doenetML: |
    <setup><atom name="h" symbol="H"/><ion name="a" charge="-1">$h</ion><ion name="b" atomicNumber="1" charge="10"/><ion name="c" symbol="Cl" charge="1"/><ion name="d" symbol="Na" charge="0"/></setup>
    <p name="p">$a.charge $b.charge $c.charge $d.charge</p>
expect:
    showsOf:
        - { name: p, shows: "-1 10 1 0" }
```

```yaml case
principle: ATTRIBUTES-1.1
name: a charge that isn't whole is rounded
doenetML: <setup><ion name="a" symbol="Fe" charge="1.7"/></setup><p name="p">$a $a.charge</p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Fe}^{2+} 2" }
expectedFailures:
    cells:
        ref: "#5524"
        reason: "the charge is not rounded"
        fails:
            - "after the load: p shows"
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a charge that is no number, or empty, is read as not written
doenetML: <p name="p"><ion symbol="Mg" charge="x"/></p><p name="q"><ion symbol="Mg" charge=""/></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Mg}^{2+}⟦⟧" }
        - { name: q, shows: "\\text{Mg}^{2+}" }
    diagnostics:
        - { level: error, marks: 'charge="x"' }
        - { level: warning, marks: 'charge=""' }
expectedFailures:
    js:
        ref: "#5521"
        reason: "the charge is 0, with no diagnostic"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: no error at "charge=\"x\""'
            - 'after the load: no warning at "charge=\"\""'
    cells:
        ref: "#5521"
        reason: "the charge that is no number is 0, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "charge=\"x\""'
```

```yaml case
# Pinning: no principle says what a blank charge is. Both cores agree that it is 0.
principle: DIAGNOSTICS-2.9
name: a charge from an empty input is 0
doenetML: |
    <mathInput name="mi" prefill="2"/>
    <setup><ion name="i" symbol="Fe" charge="$mi"/></setup>
    <p name="p">$i $i.charge</p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Fe}^{2+} 2" }
    diagnostics:
        - { level: info, marks: 'charge="$mi"' }
steps:
    - do: typeMath
      name: mi
      value: ""
      expect:
          showsOf:
              - { name: p, shows: "\\text{Fe} 0" }
    - do: typeMath
      name: mi
      value: "-1"
      expect:
          showsOf:
              - { name: p, shows: "\\text{Fe}^- -1" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "charge=\"$mi\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "charge=\"$mi\""'
```

## What it shows

### ion.shows: its symbol with its charge as a superscript

**Statement.** An `<ion>` shows its symbol with its charge above it: `+` or `-` for a charge of one,
the number then the sign for a larger one (`2+`, `3-`), and nothing for 0. Its `latex` is that with
the symbol upright. Its `text` is `H^+` and `Fe^(2+)`, or the symbol alone with no charge. Its
`math` is the symbol, one variable, to the power of the charge as written, `2+` one symbol of its
own; it has no value to compute with.

```yaml case
name: a charge of one, of more, and of none
doenetML: |
    <p name="p"><ion name="a" symbol="H"/> <ion name="b" symbol="H" charge="-1"/> <ion name="c" symbol="H" charge="10"/> <ion name="d" symbol="P"/> <ion name="e" symbol="Fe"/></p>
    <p name="q">$a.text, $b.text, $c.text, $d.text, $e.text</p>
    <p name="r">$a.math, $b.math, $c.math, $d.math, $e.math</p>
    <p name="s">$a.latex, $c.latex, $e.latex</p>
    <p name="t"><number>$a.math</number></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{H}^+ \\text{H}^- \\text{H}^{10+} \\text{P}^{3-} \\text{Fe}" }
        - { name: q, shows: "H^+, H^-, H^(10+), P^(3-), Fe" }
        - { name: r, shows: "H^{+}, H^{-}, H^{\\operatorname{10+}}, P^{\\operatorname{3-}}, \\operatorname{Fe}" }
        - { name: s, shows: "\\text{H}^+, \\text{H}^{10+}, \\text{Fe}" }
        - { name: t, shows: "NaN" }
```

```yaml case
name: a reference in a paragraph, in typeset math and in a math shows it, and a text of it is its name
doenetML: |
    <setup><ion name="i" symbol="Fe" charge="2"/></setup>
    <p name="p">$i | <m>2$i</m> | <math>$i</math> | <math extend="$i"/></p>
    <p name="q"><text>$i</text> | <text extend="$i"/></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Fe}^{2+} | 2\\text{Fe}^{2+} | \\operatorname{Fe}^{\\operatorname{2+}} | \\operatorname{Fe}^{\\operatorname{2+}}" }
        - { name: q, shows: "Iron (II) | Iron (II)" }
```

### ion.name: many metals are named with a Roman numeral, an anion with -ide

**Statement.** An ion's `name` is in the document's language (document.language), and its
`groupName` and `metalCategory` are the same in every language (atom.properties). The name is its element's name, but for:

- an anion of an element with an anion's name of its own: hydrogen's is Hydride, and carbon,
  nitrogen, oxygen, fluorine, phosphorus, sulfur, chlorine, bromine, iodine, astatine and
  tennessine give Carbide, Nitride, Oxide, Fluoride, Phosphide, Sulfide, Chloride, Bromide, Iodide,
  Astatide and Tennesside;
- a cation, of charge 1 to 8, of a metal in groups 3 to 12, of a lanthanide or an actinide, or of
  aluminum, gallium, indium, tin, thallium, lead, bismuth or polonium, which has its charge after it
  as a Roman numeral, Iron (II). It has one even where the metal has one common charge, Zinc (II).

Sodium, calcium and silicon have no numeral, nor does a cation of charge 9 or more, nor an anion of a
metal (Iron, of charge -1).

```yaml case
name: anions
doenetML: |
    <setup><ion name="H" symbol="H" charge="-1"/><ion name="C" symbol="C" charge="-1"/><ion name="N" symbol="N" charge="-1"/><ion name="O" symbol="O" charge="-1"/><ion name="F" symbol="F" charge="-1"/><ion name="P" symbol="P" charge="-1"/><ion name="S" symbol="S" charge="-1"/><ion name="Cl" symbol="Cl" charge="-1"/><ion name="Br" symbol="Br" charge="-1"/><ion name="I" symbol="I" charge="-1"/><ion name="At" symbol="At" charge="-1"/><ion name="Ts" symbol="Ts" charge="-1"/><ion name="Fe" symbol="Fe" charge="-1"/><ion name="o2" symbol="O" charge="-2"/></setup>
    <p name="p">$H.name, $C.name, $N.name, $O.name, $F.name, $P.name, $S.name</p>
    <p name="q">$Cl.name, $Br.name, $I.name, $At.name, $Ts.name, $Fe.name, $o2.name</p>
expect:
    showsOf:
        - { name: p, shows: "Hydride, Carbide, Nitride, Oxide, Fluoride, Phosphide, Sulfide" }
        - { name: q, shows: "Chloride, Bromide, Iodide, Astatide, Tennesside, Iron, Oxide" }
```

```yaml case
name: cations of one element, from no charge to 9
doenetML: |
    <setup><atom name="a" symbol="Fe"/><ion name="i0">$a</ion><ion name="i1" charge="1">$a</ion><ion name="i2" charge="2">$a</ion><ion name="i3" charge="3">$a</ion><ion name="i4" charge="4">$a</ion><ion name="i5" charge="5">$a</ion><ion name="i6" charge="6">$a</ion><ion name="i7" charge="7">$a</ion><ion name="i8" charge="8">$a</ion><ion name="i9" charge="9">$a</ion></setup>
    <p name="p">$i0.name, $i1.name, $i2.name, $i3.name, $i4.name</p>
    <p name="q">$i5.name, $i6.name, $i7.name, $i8.name, $i9.name</p>
expect:
    showsOf:
        - { name: p, shows: "Iron, Iron (I), Iron (II), Iron (III), Iron (IV)" }
        - { name: q, shows: "Iron (V), Iron (VI), Iron (VII), Iron (VIII), Iron" }
```

```yaml case
name: which metals have a numeral
doenetML: |
    <setup><ion name="Sc" symbol="Sc" charge="1"/><ion name="Ti" symbol="Ti" charge="2"/><ion name="V" symbol="V" charge="3"/><ion name="Cr" symbol="Cr" charge="4"/><ion name="Mn" symbol="Mn" charge="5"/><ion name="Co" symbol="Co" charge="7"/><ion name="Ni" symbol="Ni" charge="8"/><ion name="Cu" symbol="Cu" charge="1"/><ion name="Zn" symbol="Zn" charge="2"/></setup>
    <setup><ion name="Al" symbol="Al" charge="3"/><ion name="Ga" symbol="Ga" charge="4"/><ion name="In" symbol="In" charge="5"/><ion name="Sn" symbol="Sn" charge="6"/><ion name="Tl" symbol="Tl" charge="7"/><ion name="Pb" symbol="Pb" charge="8"/><ion name="Bi" symbol="Bi" charge="1"/><ion name="Po" symbol="Po" charge="2"/></setup>
    <setup><ion name="Ce" symbol="Ce" charge="3"/><ion name="Tm" symbol="Tm" charge="4"/><ion name="Lu" symbol="Lu" charge="5"/><ion name="Th" symbol="Th" charge="6"/><ion name="Es" symbol="Es" charge="7"/><ion name="Lr" symbol="Lr" charge="8"/></setup>
    <setup><ion name="H" symbol="H" charge="10"/><ion name="Na" symbol="Na"/><ion name="Ca" symbol="Ca" charge="2"/><ion name="Si" symbol="Si" charge="2"/><ion name="Cl" symbol="Cl" charge="1"/></setup>
    <p name="p">$Sc.name, $Ti.name, $V.name, $Cr.name, $Mn.name, $Co.name, $Ni.name, $Cu.name, $Zn.name</p>
    <p name="q">$Al.name, $Ga.name, $In.name, $Sn.name, $Tl.name, $Pb.name, $Bi.name, $Po.name</p>
    <p name="r">$Ce.name, $Tm.name, $Lu.name, $Th.name, $Es.name, $Lr.name</p>
    <p name="s">$H.name, $Na.name, $Ca.name, $Si.name, $Cl.name</p>
expect:
    showsOf:
        - { name: p, shows: "Scandium (I), Titanium (II), Vanadium (III), Chromium (IV), Manganese (V), Cobalt (VII), Nickel (VIII), Copper (I), Zinc (II)" }
        - { name: q, shows: "Aluminum (III), Gallium (IV), Indium (V), Tin (VI), Thallium (VII), Lead (VIII), Bismuth (I), Polonium (II)" }
        - { name: r, shows: "Cerium (III), Thulium (IV), Lutetium (V), Thorium (VI), Einsteinium (VII), Lawrencium (VIII)" }
        - { name: s, shows: "Hydrogen, Sodium, Calcium, Silicon, Chlorine" }
```

```yaml case
name: its name is in the document's language, an anion's its own there, with the numeral as it is
principle: document.language
locale: es
doenetML: |
    <setup><ion name="cl" symbol="Cl" charge="-1"/><ion name="o" symbol="O" charge="-2"/><ion name="na" symbol="Na" charge="1"/><ion name="i2" symbol="Fe" charge="2"/><ion name="i3" symbol="Fe" charge="3"/><ion name="im" symbol="Fe" charge="-2"/></setup>
    <p name="p">$cl.name|$o.name|$na.name|$i2.name|$i3.name|$im.name</p><p name="q">$i2.groupName|$na.metalCategory</p>
expect: { showsOf: [{ name: p, shows: Cloruro|Óxido|Sodio|Hierro (II)|Hierro (III)|Hierro }, { name: q, shows: Transition Metal|Metal }] }
expectedFailures:
    cells:
        ref: "#5573"
        reason: "its name is in English"
        fails:
            - 'after the load: p shows'
```

### ion.properties: its element's `symbol`, `atomicNumber`, `group`, `groupName`, `period` and `metalCategory`

**Statement.** Besides its `charge` and `name`, an ion's properties are its element's `symbol`,
`atomicNumber`, `group`, `groupName`, `period` and `metalCategory`, as an atom's (atom.properties).
The rest of what an atom has, such as `atomicMass`, an ion doesn't: a reference to one is an error
(DIAGNOSTICS-2.7).

```yaml case
name: copper's
doenetML: |
    <setup><ion name="i" symbol="cu" charge="2"/></setup>
    <p name="p">$i.symbol, $i.atomicNumber, $i.group, $i.groupName, $i.period, $i.metalCategory</p>
    <p name="q">$i.atomicMass</p>
expect:
    showsOf:
        - { name: p, shows: "Cu, 29, 11, Transition Metal, 4, Metal" }
        - { name: q, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: $i.atomicMass }
```

## In an answer

### ion.answer: an answer that is an ion takes its symbol with its charge

**Statement.** An ion is the right response of an `<answer>` that holds it: written there, or in a
`<math>` in it, made from an atom, or by its `math`. With `splitSymbols="false"`, so that a symbol of
two letters is one variable, `Cl^-` and `Mg^{2+}` are right, and the symbol with no charge, or with
another, is wrong.

```yaml case
name: an ion in a math in an answer, by an atom in it and made from one
doenetML: |
    <setup><atom name="Cl" symbol="Cl"/><atom name="H" symbol="H"/></setup>
    <p><answer name="a" splitSymbols="false"><math><ion>$Cl</ion></math></answer></p>
    <p><answer name="b" splitSymbols="false"><math><ion extend="$H"/></math></answer></p>
expect: { shows: "[answer] [answer]" }
steps:
    - { do: typeMath, name: a, value: "Cl", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: a, value: "Cl^-", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: b, value: "H", expect: {} }
    - { do: submit, name: b, expect: { references: [{ ref: $b.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: b, value: "H^+", expect: {} }
    - { do: submit, name: b, expect: { references: [{ ref: $b.creditAchieved, value: 1 }] } }
expectedFailures:
    cells:
        ref: "#5526"
        reason: "the ion is a blank in the math, with a warning"
        fails:
            - 'unexpected warning doenet-w0203 at "<ion>'
            - 'unexpected warning doenet-w0203 at "<ion extend=\"$H\"/>"'
            - "after step 4 (submit): $a.creditAchieved is"
            - "after step 8 (submit): $b.creditAchieved is"
```

```yaml case
name: an ion's math as the answer
doenetML: |
    <setup><atom name="Mg" symbol="Mg"/><ion name="i" extend="$Mg"/></setup>
    <p><answer name="a" splitSymbols="false">$i.math</answer></p>
expect: { shows: "[answer]" }
steps:
    - { do: typeMath, name: a, value: "Mg", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: a, value: "Mg^{2+}", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: a, value: "Mg^{+}", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
```

```yaml case
name: an ion written in an answer, by an atom in it and made from one
doenetML: |
    <setup><atom name="P" symbol="P"/><atom name="S" symbol="S"/></setup>
    <p><answer name="a" splitSymbols="false"><ion>$P</ion></answer></p>
    <p><answer name="b" splitSymbols="false"><ion extend="$S"/></answer></p>
expect: { shows: "[answer] [answer]" }
steps:
    - { do: typeMath, name: a, value: "P", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: a, value: "P^{3-}", expect: {} }
    - { do: submit, name: a, expect: { references: [{ ref: $a.creditAchieved, value: 1 }] } }
    - { do: typeMath, name: b, value: "S", expect: {} }
    - { do: submit, name: b, expect: { references: [{ ref: $b.creditAchieved, value: 0 }] } }
    - { do: typeMath, name: b, value: "S^{2-}", expect: {} }
    - { do: submit, name: b, expect: { references: [{ ref: $b.creditAchieved, value: 1 }] } }
expectedFailures:
    cells:
        ref: "#5526"
        reason: "the answer is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"a\" splitSymbols=\"false\">'
            - 'after the load: unexpected error cells-unsupported at "<answer name=\"b\" splitSymbols=\"false\">'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue that the core API's adapter translates"
```
