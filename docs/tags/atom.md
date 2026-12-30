# `<atom>`

What an `<atom>` does: how it names an element, what it shows, the properties it reads from the
periodic table, and what it is when nothing names an element. This is a tag spec
([README](README.md)): each statement has an id from what it says, `atom.element`, and under it the
cases that check it, run on the JavaScript core and the cells core. What a list or a sort does
with atoms is stated by the principles (LISTS-1.8, LISTS-2.5), and an atom with a charge is an
[`<ion>`](ion.md). Its `name`, and what it shows with no element, are in
the document's language (document.language).

A result reads as the principle cases do: `shows` is what the document shows, an atom its symbol as
upright text, `\text{Cl}`; a reference check is a reference's exact `value`.

## The element

### atom.element: `symbol` or `atomicNumber` names the element

**Statement.** An `<atom>` is the element whose chemical symbol is `symbol`, written in any case,
with any spaces around it ignored, or whose atomic number is `atomicNumber`. The attribute follows
what it reads: an atom whose `symbol` is a text input's value, or whose `atomicNumber` is a math
input's, is another element when the reader enters another. An `atomicNumber` that isn't whole is
rounded, as every attribute that takes an integer is (ATTRIBUTES-1.1). With both written, `symbol`
names the element, and `atomicNumber` is ignored, with a warning at it (DIAGNOSTICS-2.8).

```yaml case
name: by symbol, in any case, and by atomic number
doenetML: |
    <p name="p"><atom symbol="Cl"/> <atom symbol="cl"/> <atom symbol="CL"/> <atom atomicNumber="17"/></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Cl} \\text{Cl} \\text{Cl} \\text{Cl}" }
```

```yaml case
name: the first and the last element, by either
doenetML: |
    <atom name="a" atomicNumber="1"/><atom name="b" symbol="Og"/>
    <p name="p">$a.name $a.symbol | $b.name $b.atomicNumber</p>
expect:
    showsOf:
        - { name: p, shows: "Hydrogen H | Oganesson 118" }
```

```yaml case
name: spaces around a symbol, written or typed, are ignored
doenetML: |
    <textInput name="ti" prefill="Au "/>
    <p name="p"><atom symbol=" Cl "/> <atom name="a" symbol="$ti"/> $a.symbol</p>
expect:
    showsOf: [{ name: p, shows: "\\text{Cl} \\text{Au} Au" }]
    diagnostics: [{ level: info, marks: 'symbol="$ti"' }]
steps:
    - { do: typeText, name: ti, value: " he", expect: { showsOf: [{ name: p, shows: "\\text{Cl} \\text{He} He" }] } }
expectedFailures:
    js:
        ref: "#5586, #3949"
        reason: "a symbol with spaces around it names no element; no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "symbol=\"$ti\""'
            - "after step 1 (typeText): p shows"
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "symbol=\"$ti\""'
```

```yaml case
principle: ATTRIBUTES-1.1
name: an atomic number that isn't whole is rounded
doenetML: <p name="p"><atom atomicNumber="1.5"/></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{He}" }
expectedFailures:
    cells:
        ref: "#5524"
        reason: "the atomic number is not rounded"
        fails:
            - "after the load: p shows"
```

```yaml case
principle: DIAGNOSTICS-2.8
name: with both written, the symbol names the element and the atomic number is ignored, with a warning
doenetML: <p name="p"><atom symbol="He" atomicNumber="3"/></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{He}" }
    diagnostics:
        - { level: warning, marks: 'atomicNumber="3"' }
expectedFailures:
    js:
        ref: "#5521"
        reason: "no warning at the attribute it ignores"
        fails:
            - 'after the load: no warning at "atomicNumber=\"3\""'
    cells:
        ref: "#5521"
        reason: "no warning at the attribute it ignores"
        fails:
            - 'after the load: no warning at "atomicNumber=\"3\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: an empty symbol is read as not written, with a warning
doenetML: <p name="p"><atom symbol="" atomicNumber="2"/></p>
expect:
    showsOf: [{ name: p, shows: "\\text{He}" }]
    diagnostics: [{ level: warning, marks: 'symbol=""' }]
expectedFailures:
    js:
        ref: "#5521"
        reason: "the atom is of no element, with no warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "symbol=\"\""'
    cells:
        ref: "#5521"
        reason: "the atom is of no element, with no warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "symbol=\"\""'
```

```yaml case
principle: [ATTRIBUTES-1.2, DIAGNOSTICS-2.9, SAVING-2.1]
name: an atom named by a text input follows it, and is kept by a reload
doenetML: |
    <textInput name="ti" prefill="Au"/>
    <setup><atom name="a" symbol="$ti"/></setup>
    <p name="p">$a $a.name $a.atomicNumber</p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Au} Gold 79" }
    diagnostics:
        - { level: info, marks: 'symbol="$ti"' }
steps:
    - do: typeText
      name: ti
      value: zn
      expect:
          showsOf:
              - { name: p, shows: "\\text{Zn} Zinc 30" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "\\text{Zn} Zinc 30" }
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

### atom.no-element: with no element named it has no properties

**Statement.** An `<atom>` with neither `symbol` nor `atomicNumber` is an error at the tag, as every
tag without an attribute it can't work without is (DIAGNOSTICS-2.1), and one whose `symbol` or
`atomicNumber`, as written, names no element (`symbol="Xx"`, `atomicNumber="0"`) is an error at the
attribute (DIAGNOSTICS-2.8). With no element named, its error box is all that is shown for it. Where
the value can change, there is an info at the attribute at load (DIAGNOSTICS-2.9); while it names no
element the atom shows `[Invalid Chemical Symbol]`, its `text` and `latex` say the same, in the
document's language (document.language), and its
other properties are blanks (VALUES-1.2), as is a math or a text made from it.

```yaml case
name: an atom with no attribute is an error at the tag, and its name is a blank
doenetML: <atom name="a"/><p name="p">[$a.name]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿]" }
    diagnostics:
        - { level: error, marks: '<atom name="a"/>' }
expectedFailures:
    js:
        ref: "#5521"
        reason: "no error at an atom that names no element"
        fails:
            - 'after the load: no error at "<atom name=\"a\"/>"'
    cells:
        ref: "#5521"
        reason: "no error at an atom that names no element"
        fails:
            - 'after the load: no error at "<atom name=\"a\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a symbol or an atomic number of no element is an error at the attribute
doenetML: |
    <atom name="a" symbol="Xx"/><atom name="b" atomicNumber="0"/><atom name="c" atomicNumber="119"/><atom name="d" atomicNumber="x"/>
    <p name="p">[$a.name] [$b.name] [$c.name] [$d.name]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿] [＿] [＿] [＿]" }
    diagnostics:
        - { level: error, marks: 'symbol="Xx"' }
        - { level: error, marks: 'atomicNumber="0"' }
        - { level: error, marks: 'atomicNumber="119"' }
        - { level: error, marks: 'atomicNumber="x"' }
expectedFailures:
    js:
        ref: "#5521"
        reason: "no error at an attribute that names no element"
        fails:
            - 'after the load: no error at "symbol=\"Xx\""'
            - 'after the load: no error at "atomicNumber=\"0\""'
            - 'after the load: no error at "atomicNumber=\"119\""'
            - 'after the load: no error at "atomicNumber=\"x\""'
    cells:
        ref: "#5521"
        reason: "no error at an attribute that names no element"
        fails:
            - 'after the load: no error at "symbol=\"Xx\""'
            - 'after the load: no error at "atomicNumber=\"0\""'
            - 'after the load: no error at "atomicNumber=\"119\""'
            - 'after the load: no error at "atomicNumber=\"x\""'
```

```yaml case
principle: DIAGNOSTICS-1.2
name: one in error shows its error box alone
doenetML: <p name="p">a <atom/> b <atom symbol="Xx"/> c</p>
expect:
    showsOf: [{ name: p, shows: "a ⟦⟧ b ⟦⟧ c" }]
    diagnostics: [{ level: error, marks: <atom/> }, { level: error, marks: 'symbol="Xx"' }]
expectedFailures:
    js:
        ref: "#5521"
        reason: "it has no error, and says it is invalid"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<atom/>"'
            - 'after the load: no error at "symbol=\"Xx\""'
    cells:
        ref: "#5521"
        reason: "it has no error, and says it is invalid"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<atom/>"'
            - 'after the load: no error at "symbol=\"Xx\""'
```

```yaml case
principle: [VALUES-1.2, VALUES-2.3, DIAGNOSTICS-2.9]
name: while what an input holds names no element, the atom says so, and its properties are blanks
doenetML: |
    <mathInput name="n" prefill="200"/>
    <setup><atom name="a" atomicNumber="$n"/></setup>
    <p name="p">$a | $a.text | $a.latex</p>
    <p name="q">$a.name $a.symbol $a.atomicNumber $a.atomicMass $a.groupName $a.electronConfiguration $a.math</p>
    <p name="r"><math>$a+1</math> <text>$a</text></p>
expect:
    showsOf:
        - { name: p, shows: "[\\text{Invalid Chemical Symbol}] | [Invalid Chemical Symbol] | [\\text{Invalid Chemical Symbol}]" }
        - { name: q, shows: "＿ ＿ ＿ ＿ ＿ ＿ ＿" }
        - { name: r, shows: "＿+1 ＿" }
    diagnostics:
        - { level: info, marks: 'atomicNumber="$n"' }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect:
          showsOf:
              - { name: p, shows: "\\text{He} | He | \\text{He}" }
              - { name: r, shows: "\\operatorname{He}+1 Helium" }
    - do: typeMath
      name: n
      value: ""
      expect:
          showsOf:
              - { name: p, shows: "[\\text{Invalid Chemical Symbol}] | [Invalid Chemical Symbol] | [\\text{Invalid Chemical Symbol}]" }
              - { name: q, shows: "＿ ＿ ＿ ＿ ＿ ＿ ＿" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "atomicNumber=\"$n\""'
    cells:
        ref: "#5524, #5180"
        reason: "the atomic number is what the input holds, and the atomic mass NaN; no info at load where a reader could cause it"
        fails:
            - "after the load: q shows"
            - 'no info at "atomicNumber=\"$n\""'
            - "after step 2 (typeMath): q shows"
```

```yaml case
name: what it shows with no element is in the document's language, the brackets outside the words in LaTeX
principle: document.language
locale: es
doenetML: <textInput name="ti" prefill="Xx"/><setup><atom name="a" symbol="$ti"/><ion name="i" symbol="$ti" charge="1"/></setup><p name="p">$a|$a.text|$a.latex</p><p name="q">$i.text|$i.latex</p>
expect:
    showsOf:
        - { name: p, shows: "[\\text{Símbolo químico no válido}]|[Símbolo químico no válido]|[\\text{Símbolo químico no válido}]" }
        - { name: q, shows: "[Símbolo químico no válido]|[\\text{Símbolo químico no válido}]" }
    diagnostics: [{ level: info, marks: 'symbol="$ti"' }, { level: info, marks: 'symbol="$ti"' }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "symbol=\"$ti\""'
    cells:
        ref: "#5573, #5180"
        reason: "the words are in English; no info at load where a reader could cause it"
        fails:
            - 'p shows'
            - 'q shows'
            - 'no info at "symbol=\"$ti\""'
```

### atom.content: it takes no content

**Statement.** An element is named by an attribute, never by content: what is written in an `<atom>`
is ignored, with a warning at the tag (DIAGNOSTICS-2.1).

```yaml case
principle: DIAGNOSTICS-2.1
name: a symbol written as the content is ignored, with a warning
doenetML: <p name="p"><atom symbol="He">Li</atom></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{He}" }
    diagnostics:
        - { level: warning, marks: <atom symbol="He">Li</atom> }
expectedFailures:
    cells:
        ref: "#5525"
        reason: "text in the atom has no warning"
        fails:
            - 'after the load: no warning at "<atom symbol=\"He\">'
```

## What it shows

### atom.shows: it shows its symbol, a text of it is its name, and a math its symbol

**Statement.** An `<atom>` shows its symbol, as a reference to it does, in a paragraph and in
typeset math. Its `text` is its symbol, its `latex` the symbol as upright text, and its `math` the
symbol as one variable, whatever its letters. In a text it is its `name`; in a `<math>` it is its
`math`, written there or by reference.

```yaml case
name: in a paragraph, in typeset math, in a math and in a text
doenetML: |
    <atom name="a" symbol="Cl"/>
    <p name="p">$a | <m>2$a</m> | <math>$a+1</math> | <text>$a gas</text></p>
    <p name="q">$a.symbol | $a.text | $a.latex</p>
expect:
    showsOf:
        - { name: p, shows: "\\text{Cl} | 2\\text{Cl} | \\operatorname{Cl}+1 | Chlorine gas" }
        - { name: q, shows: "Cl | Cl | \\text{Cl}" }
```

```yaml case
principle: REFERENCES-2.2
name: a math or a text made from an atom
doenetML: <atom name="a" symbol="Cl"/><p name="p"><math extend="$a"/> | <text extend="$a"/> | <atom extend="$a"/></p>
expect:
    showsOf:
        - { name: p, shows: "\\operatorname{Cl} | Chlorine | \\text{Cl}" }
```

```yaml case
name: an atom written in a math or in a text
doenetML: <math name="m"><atom symbol="Cl"/>+1</math><text name="t"><atom symbol="Cl"/> gas</text>
expect:
    showsOf:
        - { name: m, shows: "\\operatorname{Cl}+1" }
        - { name: t, shows: "Chlorine gas" }
expectedFailures:
    cells:
        ref: "#5526"
        reason: "the atom is a blank in the math, with a warning"
        fails:
            - 'after the load: m shows'
            - 'after the load: unexpected warning doenet-w0203 at "<atom symbol=\"Cl\"/>"'
            - 'after the load: t shows "Cl gas", expected "Chlorine gas"'
```

## Properties

### atom.properties: what the periodic table says of its element

**Statement.** An `<atom>`'s properties are its element's:

- texts: `symbol`, `name`, which is in the document's language (document.language), and, the same in
  every language, `groupName`, `phaseAtSTP` (`Solid`, `Liquid`, `Gas` or `Synthetic`) and
  `metalCategory` (`Metal`, `Non Metal` or `Metalloid`);
- numbers: `atomicNumber`, `group`, `period`, `atomicMass`, `chargeOfCommonIon`,
  `ionizationEnergy`, `meltingPoint`, `boilingPoint`, `atomicRadius`, `density` and
  `electronegativity`, each at its full precision, shown rounded as every number is;
- `electronConfiguration`, an [`<electronConfiguration>`](electronConfiguration.md), and
  `orbitalDiagram`, an [`<orbitalDiagram>`](orbitalDiagram.md).

One the table has nothing for (helium's `meltingPoint`, `chargeOfCommonIon` and
`electronegativity`, or the `groupName` of an element in a group with no name) is a blank, a
property with no value (VALUES-2.3).

```yaml case
name: hydrogen, then helium, magnesium and tellurium, by an input
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><atom name="a" atomicNumber="$n"/></setup>
    <p name="texts">$a.name, $a.symbol, $a.phaseAtSTP, $a.metalCategory</p>
    <p name="numbers">$a.atomicNumber, $a.group, $a.period, $a.atomicRadius</p>
expect:
    showsOf:
        - { name: texts, shows: "Hydrogen, H, Gas, Non Metal" }
        - { name: numbers, shows: "1, 1, 1, 53" }
    references:
        - { ref: $a.atomicMass, value: 1.00794 }
        - { ref: $a.chargeOfCommonIon, value: 1 }
        - { ref: $a.ionizationEnergy, value: 13.5984 }
        - { ref: $a.meltingPoint, value: -259.14 }
        - { ref: $a.boilingPoint, value: -252.87 }
        - { ref: $a.density, value: 0.0899 }
        - { ref: $a.electronegativity, value: 2.2 }
    diagnostics:
        - { level: info, marks: 'atomicNumber="$n"' }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect:
          showsOf:
              - { name: texts, shows: "Helium, He, Gas, Non Metal" }
              - { name: numbers, shows: "2, 18, 1, 31" }
          references:
              - { ref: $a.groupName, value: Noble Gas }
              - { ref: $a.atomicMass, value: 4.002602 }
              - { ref: $a.ionizationEnergy, value: 24.5874 }
              - { ref: $a.boilingPoint, value: -268.93 }
              - { ref: $a.density, value: 0.1785 }
    - do: typeMath
      name: n
      value: "12"
      expect:
          showsOf:
              - { name: texts, shows: "Magnesium, Mg, Solid, Metal" }
              - { name: numbers, shows: "12, 2, 3, 145" }
          references:
              - { ref: $a.groupName, value: Alkaline Earth Metal }
              - { ref: $a.atomicMass, value: 24.305 }
              - { ref: $a.chargeOfCommonIon, value: 2 }
              - { ref: $a.ionizationEnergy, value: 7.6462 }
              - { ref: $a.meltingPoint, value: 650 }
              - { ref: $a.boilingPoint, value: 1090 }
              - { ref: $a.density, value: 1.738 }
              - { ref: $a.electronegativity, value: 1.31 }
    - do: typeMath
      name: n
      value: "52"
      expect:
          showsOf:
              - { name: texts, shows: "Tellurium, Te, Solid, Metalloid" }
              - { name: numbers, shows: "52, 16, 5, 123" }
          references:
              - { ref: $a.atomicMass, value: 127.6 }
              - { ref: $a.ionizationEnergy, value: 9.0096 }
              - { ref: $a.meltingPoint, value: 449.51 }
              - { ref: $a.boilingPoint, value: 988 }
              - { ref: $a.density, value: 6.24 }
              - { ref: $a.electronegativity, value: 2.1 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "atomicNumber=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "atomicNumber=\"$n\""'
```

```yaml case
name: an element that is a liquid, and one that is synthetic
doenetML: |
    <setup><atom name="a" symbol="Br"/><atom name="b" symbol="Tc"/></setup>
    <p name="p">$a.phaseAtSTP, $b.phaseAtSTP</p>
expect:
    showsOf:
        - { name: p, shows: "Liquid, Synthetic" }
```

```yaml case
name: its name is in the document's language, and its symbol, its group's name, its phase and its category, which an answer may compare, are the same in every language
principle: document.language
locale: es
doenetML: |
    <setup><atom name="h" symbol="H"/><atom name="fe" symbol="Fe"/><atom name="au" symbol="Au"/><atom name="w" symbol="W"/><atom name="he" symbol="He"/></setup>
    <p name="n">$h.name|$fe.name|$au.name|$w.name|<text>$fe</text></p><p name="g">$h.symbol|$fe.symbol|$fe.groupName|$he.groupName|$fe.phaseAtSTP|$he.phaseAtSTP|$fe.metalCategory|$he.metalCategory</p>
expect: { showsOf: [{ name: n, shows: Hidrógeno|Hierro|Oro|Wolframio|Hierro }, { name: g, shows: H|Fe|Transition Metal|Noble Gas|Solid|Gas|Metal|Non Metal }] }
steps:
    - { do: load, doenetML: '<document lang="fr"><atom name="fe" symbol="Fe"/><p name="n">$fe.name|$fe.groupName</p></document>', expect: { showsOf: [{ name: n, shows: Fer|Transition Metal }] } }
expectedFailures:
    cells:
        ref: "#5573"
        reason: "its name is in English"
        fails:
            - 'after the load: n shows'
            - 'after step 1 (load): n shows'
```

```yaml case
principle: VALUES-2.3
name: a property the table has nothing for is a blank
doenetML: |
    <setup><atom name="he" symbol="He"/><atom name="h" symbol="H"/><atom name="te" symbol="Te"/></setup>
    <p name="p">[$he.meltingPoint] [$he.chargeOfCommonIon] [$he.electronegativity] [$te.chargeOfCommonIon]</p>
    <p name="q">[$h.groupName] [$te.groupName]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿] [＿] [＿] [＿]" }
        - { name: q, shows: "[＿] [＿]" }
expectedFailures:
    js:
        ref: "#5523"
        reason: "a number the table lacks is NaN, and a group with no name an empty text"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
    cells:
        ref: "#5523"
        reason: "a number the table lacks is NaN, and a group with no name an empty text"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```

```yaml case
name: its electron configuration and its orbital diagram
doenetML: |
    <setup><atom name="a" symbol="Mg"/></setup>
    <p name="p">$a.electronConfiguration</p>
    <electronConfiguration name="c" extend="$a.electronConfiguration"/>
    <orbitalDiagram name="d" extend="$a.orbitalDiagram"/>
expect:
    showsOf:
        - { name: p, shows: "1s^{2}~2s^{2}~2p^{6}~3s^{2}" }
        - { name: c, shows: "1s^{2}~2s^{2}~2p^{6}~3s^{2}" }
    references:
        - { ref: $c.text, value: "1s² 2s² 2p⁶ 3s²" }
        - { ref: $c, value: "1s^2 2s^2 2p^6 3s^2" }
    renders:
        d:
            orbitals:
                - { label: 1s, boxes: [UD] }
                - { label: 2s, boxes: [UD] }
                - { label: 2p, boxes: [UD, UD, UD] }
                - { label: 3s, boxes: [UD] }
```

```yaml case
name: the electron configuration of hydrogen, with one electron, and of tellurium, with counts of ten
doenetML: |
    <setup><atom name="h" symbol="H"/><atom name="te" symbol="Te"/></setup>
    <electronConfiguration name="c" extend="$h.electronConfiguration"/><electronConfiguration name="d" extend="$te.electronConfiguration"/>
    <p name="p">$c.text | $d.text</p>
expect:
    showsOf:
        - { name: c, shows: "1s^{1}" }
        - { name: d, shows: "1s^{2}~2s^{2}~2p^{6}~3s^{2}~3p^{6}~3d^{10}~4s^{2}~4p^{6}~4d^{10}~5s^{2}~5p^{4}" }
        - { name: p, shows: "1s¹ | 1s² 2s² 2p⁶ 3s² 3p⁶ 3d¹⁰ 4s² 4p⁶ 4d¹⁰ 5s² 5p⁴" }
```

```yaml case
principle: PROPERTIES-1.3
name: the text and the latex of its electron configuration, a property after a property
doenetML: |
    <setup><atom name="a" symbol="Mg"/></setup>
    <p name="p">$a.electronConfiguration.text</p>
    <p name="q">$a.electronConfiguration.latex</p>
expect:
    showsOf:
        - { name: p, shows: "1s² 2s² 2p⁶ 3s²" }
        - { name: q, shows: "1s^{2}~2s^{2}~2p^{6}~3s^{2}" }
expectedFailures:
    cells:
        ref: "#5527"
        reason: "they are those of a plain math"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```

### atom.display-digits: its display attributes say how its numbers show

**Statement.** `displayDigits`, `displayDecimals` and the other display attributes written on an
`<atom>` say how its numbers show, as on a `<number>` (INHERITANCE-1.8); a tag made from one may
write its own.

```yaml case
principle: INHERITANCE-1.8
name: an atom's displayDigits or displayDecimals, and a number made from its mass with its own
doenetML: |
    <setup><atom name="a" symbol="Mg"/><atom name="b" symbol="Mg" displayDigits="2"/><atom name="c" symbol="Mg" displayDecimals="1"/></setup>
    <p name="p">$a.atomicMass $b.atomicMass $b.density $c.atomicMass <number extend="$b.atomicMass" displayDigits="5"/></p>
expect:
    showsOf:
        - { name: p, shows: "24.31 24 1.7 24.3 24.305" }
```

### atom.sort: atoms are sorted by a property

**Statement.** A `<sort>` with `sortByProp` puts atoms in the order of any of their properties
(LISTS-2.5), atoms a `<collect>` gathers from a group among them.

```yaml case
principle: LISTS-2.5
name: atoms sorted by atomic number, by radius and by ionization energy
doenetML: |
    <p name="p"><sort sortByProp="atomicNumber"><atom symbol="C"/><atom symbol="He"/><atom symbol="as"/><atom symbol="o"/></sort></p>
    <p name="q"><sort sortByProp="atomicRadius"><atom symbol="C"/><atom symbol="He"/><atom symbol="as"/><atom symbol="o"/></sort></p>
    <p name="r"><sort sortByProp="ionizationEnergy"><atom symbol="C"/><atom symbol="He"/><atom symbol="as"/><atom symbol="o"/></sort></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{He}, \\text{C}, \\text{O}, \\text{As}" }
        - { name: q, shows: "\\text{He}, \\text{O}, \\text{C}, \\text{As}" }
        - { name: r, shows: "\\text{As}, \\text{C}, \\text{O}, \\text{He}" }
```

```yaml case
principle: LISTS-2.5
name: atoms sorted by symbol and by name, beside texts sorted by their text
doenetML: |
    <p name="p"><sort sortByProp="symbol"><atom symbol="O"/><atom symbol="C"/></sort></p>
    <p name="q"><sort sortByProp="name"><atom symbol="Na"/><atom symbol="K"/></sort></p>
    <p name="r"><sort sortByProp="text"><text>b</text><text>a</text></sort></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{C}, \\text{O}" }
        - { name: q, shows: "\\text{K}, \\text{Na}" }
        - { name: r, shows: "a, b" }
expectedFailures:
    cells:
        ref: "#5566"
        reason: "a warning at each sort of atoms"
        fails:
            - 'after the load: unexpected warning doenet-w0203 at "<sort sortByProp=\"symbol\">'
            - 'after the load: unexpected warning doenet-w0203 at "<sort sortByProp=\"name\">'
```

```yaml case
principle: LISTS-2.5
name: the atoms a collect gathers from a group, sorted
doenetML: |
    <setup><group name="g"><atom symbol="C"/><atom symbol="He"/><atom symbol="as"/><atom symbol="o"/></group></setup>
    <p name="p"><sort sortByProp="atomicNumber"><collect componentType="atom" from="$g"/></sort></p>
expect:
    showsOf:
        - { name: p, shows: "\\text{He}, \\text{C}, \\text{O}, \\text{As}" }
expectedFailures:
    cells:
        ref: "#5528"
        reason: "a collect of atoms in a sort is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-no-default-prop at "<sort sortByProp=\"atomicNumber\">'
```
