# `<electronConfiguration>`

What an `<electronConfiguration>` does: a math that is written as chemists write the electrons of an
atom. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`electronConfiguration.shows`, and under it the cases that check it, run on the JavaScript core and
the cells core. An atom's own is its `electronConfiguration` (atom.properties); how text is read as
a math is the [`<math>`](math.md) spec's.

### electronConfiguration.shows: a product with no multiplication signs, its sublevels spaced apart

**Statement.** The content of an `<electronConfiguration>` is read as a math: a product of sublevels,
each a number, a letter and a power, `1s^2 2s^2 2p^2`. It shows with no multiplication sign and a
space between one sublevel and the next, `1s^{2}~2s^{2}~2p^{2}`, which is its `latex`; its `text` has
the counts as superscript characters, `1s² 2s² 2p²`, and is what a text made from it is. Nothing
simplifies it. With nothing written it is a blank.

```yaml case
name: written by hand, its latex and its text
doenetML: |
    <electronConfiguration name="c">1s^2 2s^2 2p^2</electronConfiguration>
    <p name="p">$c | $c.latex</p>
    <p name="q">$c.text | <text>$c</text></p>
expect:
    showsOf:
        - { name: c, shows: "1s^{2}~2s^{2}~2p^{2}" }
        - { name: p, shows: "1s^{2}~2s^{2}~2p^{2} | 1s^{2}~2s^{2}~2p^{2}" }
        - { name: q, shows: "1s² 2s² 2p² | 1s² 2s² 2p²" }
    references:
        - { ref: $c, value: "1s^2 2s^2 2p^2" }
```

```yaml case
name: a count of two digits
doenetML: <electronConfiguration name="c">3d^10 4s^2</electronConfiguration><p name="p">$c.text</p>
expect:
    showsOf:
        - { name: c, shows: "3d^{10}~4s^{2}" }
        - { name: p, shows: "3d¹⁰ 4s²" }
```

```yaml case
name: a sublevel written twice, and out of order, stays as written
doenetML: <electronConfiguration name="c">2p^2 1s^2 1s^2</electronConfiguration>
expect:
    showsOf:
        - { name: c, shows: "2p^{2}~1s^{2}~1s^{2}" }
```

```yaml case
principle: VALUES-1.2
name: with nothing written it is a blank
doenetML: <p name="p">[<electronConfiguration/>]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿]" }
```

### electronConfiguration.compare: it equals a math that is the same product

**Statement.** An electron configuration is compared as the math it is: a configuration typed in a
`<mathInput>` equals it when the products are the same, in whatever order the sublevels are written.

```yaml case
name: a typed configuration, against one written and an atom's
doenetML: |
    <mathInput name="mi"/>
    <setup><electronConfiguration name="c">1s^2 2s^2 2p^2</electronConfiguration><atom name="a" symbol="C"/></setup>
    <p name="p"><boolean>$mi = $c</boolean> <boolean>$mi = $a.electronConfiguration</boolean></p>
expect:
    showsOf:
        - { name: p, shows: "false false" }
steps:
    - do: typeMath
      name: mi
      value: "1s^22s^22p^2"
      expect:
          showsOf:
              - { name: p, shows: "true true" }
    - do: typeMath
      name: mi
      value: "1s^22s^22p^3"
      expect:
          showsOf:
              - { name: p, shows: "false false" }
    - do: typeMath
      name: mi
      value: "2p^21s^22s^2"
      expect:
          showsOf:
              - { name: p, shows: "true true" }
```
