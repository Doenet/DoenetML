# `<select>`

What a `<select>` does on its own: how many of its options it picks and whether they differ, what
`numToSelect` may read, how its picks and what is in them are reached, which of its children are
options, what an `<option>` holds and what is made of bare text, and what an option's
`selectForVariants` and `selectWeight` do. This is a tag spec ([README](README.md)): each statement
has an id from what it says, `select.picks`, `<option>`'s as `select.option-content`, and under it
the cases that check it, run on the JavaScript core and the cells core.

What every selection does is stated by the principles, and checked there, with selects among their
cases; a statement here names the principle:

- a select picks once, from the variant, and never again: not on a reload, not when it is hidden
  and shown again; an extend of it shows the same picks; what a picked option holds stays live
  (CHOICES-1.1, CHOICES-1.6); a select in an iteration added later picks then, and keeps its pick
  (CHOICES-2.3);
- every select that can appear can be made, proven at load, or it is an error in every variant
  (CHOICES-1.2, CHOICES-2.5); its parameters read only what can't change (CHOICES-2.1), in forms
  the load can check (CHOICES-2.6);
- a select that picks one stands for its pick, and a name every option declares is reached through
  it (CHOICES-1.5, CHOICES-1.8); a select of several is a collection of its picks (LISTS-1.3);
- the document's variants are different combinations of its selections, with an info at a select
  whose combinations can't be counted (CHOICES-2.10);
- its picks, when each is one value, show separated by commas, unless `displayWithCommas="false"`
  (LISTS-1.1); an index after a pick holding several components is an error (LISTS-2.4);
- `hide` on a select carries to every reference to it (INHERITANCE-2.4).

A result reads as the principle cases do: `shows` is what the document shows, which ignores spaces,
and a value left to chance is a `«name»`.

## Picking

### select.picks: a select picks `numToSelect` of its options, different ones, and shows what each holds

**Statement.** A `<select>` picks `numToSelect` of its `<option>`s, one when it isn't written, and
shows in its place what each picked option holds. Without `withReplacement` the picks are different
options, in an order drawn from the variant, so asking for more picks than there are options is an
error at the select, in every variant, and it picks nothing (CHOICES-1.2). A select with no options
is an error at the select in the same way, since it has nothing to pick from; only
`numToSelect="0"` picks nothing silently (CHOICES-2.5). A select of several is a collection of its
picks (LISTS-1.3): `$s[2]` is the second pick, `$s[2].x` a name in it, and `$s` shows the picks
again (REFERENCES-1.3).

```yaml case
name: one pick is one of the options, its names reached through the select
variants: [1, 2, 3]
doenetML: |
    <select name="sel">
      <option><math name="x">u</math></option>
      <option><math name="x">v</math></option>
      <option><math name="x">w</math></option>
    </select>
    <p>|$sel.x|<boolean>$sel.x = u or $sel.x = v or $sel.x = w</boolean></p>
expect: { shows: "«a» |«a»|true" }
```

```yaml case
name: several picks without withReplacement are different options
variants: [1, 2, 3]
doenetML: |
    <select name="sel" numToSelect="3">
      <option><math name="x">u</math></option>
      <option><math name="x">v</math></option>
      <option><math name="x">w</math></option>
    </select>
    <p>|$sel[1]|$sel[2].x|<boolean>$sel[1] + $sel[2] + $sel[3] = u + v + w</boolean></p>
expect: { shows: "«a», «b», «c» |«a»|«b»|true" }
```

```yaml case
name: three of six options
variants: [1, 2, 3]
doenetML: |
    <select name="sel" numToSelect="3">
      <option><math>u</math></option><option><math>v</math></option><option><math>w</math></option>
      <option><math>x</math></option><option><math>y</math></option><option><math>z</math></option>
    </select>
    <p><boolean>$sel[1] != $sel[2] and $sel[1] != $sel[3] and $sel[2] != $sel[3]</boolean></p>
expect: { shows: "«a», «b», «c» true" }
```

```yaml case
principle: REFERENCES-1.3
name: a reference to a select of several shows its picks again
variants: [1, 2]
doenetML: |
    <select name="s" numToSelect="2"><option><p>1</p></option><option><p>2</p></option></select>
    <section>$s</section>
expect: { shows: "«a» «b» «a» «b»" }
expectedFailures:
    cells:
        ref: "#3015"
        reason: 'a bare $s of a select of several is refused (cells-banned: it needs an index)'
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - 'unexpected error cells-banned at "$s"'
```

```yaml case
principle: CHOICES-1.2
name: more picks than options, in a graph, is an error at the select in every variant
variants: [1, 2]
doenetML: |
    <graph><select numToSelect="3"><option><point>(3,4)</point></option><option><point>(5,6)</point></option></select></graph>
expect:
    shows: "[graph] ⟦e0035⟧"
    diagnostics:
        - level: error
          marks: <select numToSelect="3"><option><point>(3,4)</point></option><option><point>(5,6)</point></option></select>
          code: doenet-e0035
```

```yaml case
principle: CHOICES-1.2
name: a select with no options is an error
variants: [1, 2]
doenetML: |
    <p>a<select/>b</p>
    <p>c<select numToSelect="2"/>d</p>
expect:
    shows: "a ⟦⟧ b c ⟦⟧ d"
    diagnostics:
        - { level: error, marks: <select/> }
        - { level: error, marks: <select numToSelect="2"/> }
expectedFailures:
    js:
        ref: "#3903"
        reason: "no error: the select shows nothing, with no diagnostic"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "<select/>"'
            - 'after the load (variant 1): no error at "<select numToSelect=\"2\"/>"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "<select/>"'
            - 'after the load (variant 2): no error at "<select numToSelect=\"2\"/>"'
    cells:
        ref: "#3903"
        reason: "no error: the select shows nothing, with no diagnostic"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "<select/>"'
            - 'after the load (variant 1): no error at "<select numToSelect=\"2\"/>"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "<select/>"'
            - 'after the load (variant 2): no error at "<select numToSelect=\"2\"/>"'
```

### select.with-replacement: with `withReplacement` an option may be picked more than once

**Statement.** With `withReplacement`, each pick is drawn from all the options, so an option may be
picked more than once, and `numToSelect` may be more than the number of options.

```yaml case
name: with withReplacement an option may be picked more times than there are options
doenetML: <select numToSelect="3" withReplacement><option><math>u</math></option></select>
expect: { shows: "u, u, u" }
```

```yaml case
name: picks with replacement are options
variants: [1, 2, 3]
doenetML: |
    <select name="sel" numToSelect="3" withReplacement><option><math>u</math></option><option><math>v</math></option></select>
    <p><boolean>($sel[1] = u or $sel[1] = v) and ($sel[2] = u or $sel[2] = v) and ($sel[3] = u or $sel[3] = v)</boolean></p>
expect: { shows: "«a», «b», «c» true" }
```

### select.num-to-select: `numToSelect` may read another selection, and an index past the picks is decided by its range

**Statement.** `numToSelect` may read another selection (CHOICES-2.1): the select makes as many
picks as that selection drew, and, since its count can't be known, an info at the select says some
variants may repeat (CHOICES-2.10). An index past the picks is decided by the range the load
proves for `numToSelect`, as CHOICES-2.5 does for parameters: an index past every count the range
allows is an error at load, at the reference; one within the range but past this variant's count
is a blank with an info, which depends on the draw and so is checked by no case.

```yaml case
principle: CHOICES-2.1
name: numToSelect may read another selection
variants: [1, 2, 3, 4, 5]
doenetML: |
    <selectFromSequence from="1" to="5" name="n"/>
    <select type="text" name="v" numToSelect="$n">u v w x y z</select>
    <p><boolean>$v.numItems = $n</boolean></p>
expect:
    shows: "«n» «v» true"
    diagnostics:
        - level: info
          marks: <select type="text" name="v" numToSelect="$n">u v w x y z</select>
          code: doenet-i0023
expectedFailures:
    cells:
        ref: "#3004"
        reason: "a numToSelect from a reference is refused (cells-choice-domain)"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no info at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - 'after the load (variant 1): unexpected error cells-choice-domain at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no info at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - 'after the load (variant 2): unexpected error cells-choice-domain at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): no info at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - 'after the load (variant 3): unexpected error cells-choice-domain at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - "after the load (variant 4): shows"
            - 'after the load (variant 4): no info at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - 'after the load (variant 4): unexpected error cells-choice-domain at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - "after the load (variant 5): shows"
            - 'after the load (variant 5): no info at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - 'after the load (variant 5): unexpected error cells-choice-domain at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
```

```yaml case
principle: CHOICES-2.5
name: an index past every count numToSelect can take is an error
variants: [1, 2, 3]
doenetML: |
    <selectFromSequence from="1" to="5" name="n"/>
    <select type="text" name="v" numToSelect="$n">u v w x y z</select>
    <p>|$v[6]|</p>
expect:
    shows: "«n» «v» |⟦⟧|"
    diagnostics:
        - level: info
          marks: <select type="text" name="v" numToSelect="$n">u v w x y z</select>
          code: doenet-i0023
        - { level: error, marks: "$v[6]" }
expectedFailures:
    js:
        ref: "#3906"
        reason: "an info w0181 at $v[6] and a blank, not an error"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "$v[6]"'
            - 'after the load (variant 1): unexpected info doenet-w0181 at "$v[6]"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "$v[6]"'
            - 'after the load (variant 2): unexpected info doenet-w0181 at "$v[6]"'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): no error at "$v[6]"'
            - 'after the load (variant 3): unexpected info doenet-w0181 at "$v[6]"'
    cells:
        ref: "#3004"
        reason: "a numToSelect from a reference is refused (cells-choice-domain)"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no info at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - 'after the load (variant 1): no error at "$v[6]"'
            - 'after the load (variant 1): unexpected error cells-choice-domain at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no info at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - 'after the load (variant 2): no error at "$v[6]"'
            - 'after the load (variant 2): unexpected error cells-choice-domain at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): no info at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
            - 'after the load (variant 3): no error at "$v[6]"'
            - 'after the load (variant 3): unexpected error cells-choice-domain at "<select type=\"text\" name=\"v\" numToSelect=\"$n\">'
```

### select.pick-paths: a pick, and what is in it, is reached by a path through the select

**Statement.** In a select of several, `$s[k]` is the k-th pick, what that option holds, and a name
inside it is `$s[k].x` (CHOICES-1.5). A path walks on through a select, a repeat or another select
inside a pick, by name and index (`$o[1].s[2]`, `$o[1].p[2].s[1]`, `$o[1].r[2].s[1].p`;
NAMES-1.3). A tag made from a pick (`<p extend="$o[2]"/>`, `<group extend="$o[1]"/>`) shows what
the pick shows, the draws of selections inside it included (CHOICES-1.1), and what it holds is
reached through its own name (`$g.s[2]`, REFERENCES-1.10).

```yaml case
name: a pick of several is reached by index, its names after it, and an extend of it shows the same draws
variants: [1, 2]
doenetML: |
    <select name="o" numToSelect="3" withReplacement>
      <option><p>|<text name="q">a</text>-<text name="r">b</text>|</p></option>
      <option><p>|<setup><select name="s" type="text" numToSelect="2">e i o u</select></setup><text extend="$s[1]" name="q"/>-<text extend="$s[2]" name="r"/>|</p></option>
    </select>
    <p extend="$o[2]" name="e"/>
    <p>$o[2].q $e.r</p>
expect: { shows: "|«q1»-«r1»||«q2»-«r2»||«q3»-«r3»| |«q2»-«r2»| «q2» «r2»" }
expectedFailures:
    cells:
        ref: "#3894"
        reason: "an extend of a pick of several (<p extend=\"$o[2]\"/>) is cells-uncopyable-type, so $e.r is an unknown prop"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-uncopyable-type at "<p extend=\"$o[2]\" name=\"e\"/>"'
            - 'after the load (variant 1): unexpected error cells-unknown-prop at "$e.r"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-uncopyable-type at "<p extend=\"$o[2]\" name=\"e\"/>"'
            - 'after the load (variant 2): unexpected error cells-unknown-prop at "$e.r"'
```

```yaml case
principle: REFERENCES-1.10
name: a select inside a pick is reached by index after its name, also through a group made from the pick
variants: [1, 2]
doenetML: |
    <select name="o" numToSelect="2" withReplacement>
      <option><select name="s" numToSelect="2" type="text">a e i o u</select></option>
      <option><selectFromSequence type="letters" name="s" numToSelect="2" from="a" to="z"/></option>
    </select>
    <p>|<group extend="$o[2]" name="g"/>|$o[2].s[1]|$g.s[2]|</p>
expect: { shows: "«a», «b», «c», «d» |«c», «d»|«c»|«d»|" }
expectedFailures:
    cells:
        ref: "#3894"
        reason: "an extend of a pick is cells-uncopyable-type, and an index after a name in a pick ($o[2].s[1]) is cells-banned"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-uncopyable-type at "<group extend=\"$o[2]\" name=\"g\"/>"'
            - 'after the load (variant 1): unexpected error cells-banned at "$o[2].s[1]"'
            - 'after the load (variant 1): unexpected error cells-unknown-prop at "$g.s[2]"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-uncopyable-type at "<group extend=\"$o[2]\" name=\"g\"/>"'
            - 'after the load (variant 2): unexpected error cells-banned at "$o[2].s[1]"'
            - 'after the load (variant 2): unexpected error cells-unknown-prop at "$g.s[2]"'
```

```yaml case
name: picks of picks of a select, three deep, are reached by indices and names
variants: [1, 2]
doenetML: |
    <select name="o" numToSelect="2" withReplacement>
      <option><select name="p" numToSelect="2" withReplacement>
        <option><select type="text" name="s" numToSelect="2">a e i o u</select></option>
      </select></option>
    </select>
    <p>|<group extend="$o[2].p[1]"/>|$o[2].p[1].s[2]|</p>
expect: { shows: "«a», «b», «c», «d», «e», «f», «g», «h» |«e», «f»|«f»|" }
expectedFailures:
    cells:
        ref: "#3894"
        reason: "an index after a name in a pick ($o[2].p[1]) is cells-banned, as an extend's path and as a reference"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-banned at "<group extend=\"$o[2].p[1]\"/>"'
            - 'after the load (variant 1): unexpected error cells-banned at "$o[2].p[1].s[2]"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-banned at "<group extend=\"$o[2].p[1]\"/>"'
            - 'after the load (variant 2): unexpected error cells-banned at "$o[2].p[1].s[2]"'
```

```yaml case
principle: NAMES-1.3
name: a path through a pick, an iteration of a repeat in it and a select in that
variants: [1, 2]
doenetML: |
    <select name="o" numToSelect="2" withReplacement>
      <option><repeat name="r" for="2 3" valueName="x">
        <select numToSelect="2" name="s">
          <option><number name="p">$x^2</number></option>
          <option><number name="p">$x^3</number></option>
        </select>
      </repeat></option>
    </select>
    <p>$o[2].r</p>
    <p>|$o[2].r[2].s[1].p|</p>
expect: { shows: "«a», «b» «b» |«c»|" }
expectedFailures:
    cells:
        ref: "#3901"
        reason: "a <repeat> named in an option is refused (\"a <repeat> in a branch interface\"), so the select is an error box and every path through it a blank"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-unsupported at "<select name=\"o\" numToSelect=\"2\" withReplacement>'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-unsupported at "<select name=\"o\" numToSelect=\"2\" withReplacement>'
```

## Options

### select.children: a select picks among its options; any other child adds none

**Statement.** A select picks among its `<option>` children, written there or with `copy`
(`select.option-copy`), or, from bare text, the options its `type` makes (`select.text-options`).
A `<setup>` among the options adds no option, and what it holds can be referenced, from inside the
options too (PLACEMENT-1.4). Any other child, a `<sort>` or a `<collect>`, is a warning at that
child and does nothing, as a tag placed where no parent uses it is (DIAGNOSTICS-2.1). A bare
reference to an `<option>` among the options (`$o1`) is an error at the reference
(REFERENCES-1.9) and is never an option, so the select counts its written options for unique
variants, with no info.

```yaml case
principle: PLACEMENT-1.4
name: a setup among the options adds no option, and its content can be referenced
variants: [1, 2]
doenetML: |
    <select name="s"><setup><number name="n">5</number></setup><option><math>$n</math></option><option><math>1</math></option></select>
    <p><boolean>$s = 5 or $s = 1</boolean></p>
expect: { shows: "«a» true" }
expectedFailures:
    cells:
        ref: "#3899"
        reason: "the select is refused: \"the children of <select> must be <option> elements\""
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-unsupported at "<select name=\"s\"><setup>'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-unsupported at "<select name=\"s\"><setup>'
```

```yaml case
principle: DIAGNOSTICS-2.1
name: a child that is not an option is a warning and does nothing
variants: [1, 2]
doenetML: |
    <p name="src"><math>9</math></p>
    <select name="t"><sort>3 1 2</sort><option><math>1</math></option><collect from="$src" componentType="math"/><option><math>2</math></option></select>
    <p><boolean>$t = 1 or $t = 2</boolean></p>
expect:
    shows: "9 «a» true"
    diagnostics:
        - { level: warning, marks: <sort>3 1 2</sort> }
        - { level: warning, marks: <collect from="$src" componentType="math"/> }
expectedFailures:
    js:
        ref: "#3904"
        reason: "no warning at the sort or the collect"
        fails:
            - 'after the load (variant 1): no warning at "<sort>3 1 2</sort>"'
            - 'after the load (variant 1): no warning at "<collect from=\"$src\" componentType=\"math\"/>"'
            - 'after the load (variant 2): no warning at "<sort>3 1 2</sort>"'
            - 'after the load (variant 2): no warning at "<collect from=\"$src\" componentType=\"math\"/>"'
    cells:
        ref: "#3899"
        reason: 'the select is refused: "the children of <select> must be <option> elements"'
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 1): no warning"
            - 'after the load (variant 1): unexpected error cells-unsupported at "<select name=\"t\">'
            - "after the load (variant 2): shows"
            - "after the load (variant 2): no warning"
            - 'after the load (variant 2): unexpected error cells-unsupported at "<select name=\"t\">'
```

```yaml case
principle: REFERENCES-1.9
name: a bare reference to an option among the options is an error and no option
variants: [1, 2]
doenetML: |
    <select name="s1"><option name="a"><math>x</math></option></select>
    <select name="s">$s1.a<option><math>y</math></option></select>
expect:
    shows: "x ⟦⟧ y"
    diagnostics:
        - { level: error, marks: $s1.a }
expectedFailures:
    js:
        ref: "#3905"
        reason: "an info i0056 at the select that unique variants can't be counted"
        fails:
            - 'after the load (variant 1): unexpected info doenet-i0056 at "<select name=\"s\">'
            - 'after the load (variant 2): unexpected info doenet-i0056 at "<select name=\"s\">'
    cells:
        ref: "#3899"
        reason: 'the select is refused: "the children of <select> must be <option> elements"'
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "$s1.a"'
            - 'after the load (variant 1): unexpected error cells-unsupported at "<select name=\"s\">'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "$s1.a"'
            - 'after the load (variant 2): unexpected error cells-unsupported at "<select name=\"s\">'
```

### select.option-content: an option holds any content, all of which a pick shows, and its names are its own

**Statement.** An `<option>` holds any content: one component, several, or text. A pick shows all
of it. A name written in an option is that option's own: a reference inside the option means it,
and from outside it is reached through the select (`$s.x` for a select that picks one, CHOICES-1.5;
`$s[2].x` for one of several). A reference in an option to a name outside the select resolves as it
would where the select is written, to a component written before the select or after it.

```yaml case
name: a pick shows all its option holds, and each name in it is reached through the select
variants: [1, 2, 3]
doenetML: |
    <select name="sel">
      <option><math name="a">1</math> <math name="b">10</math></option>
      <option><math name="a">2</math> <math name="b">20</math></option>
      <option><math name="a">3</math> <math name="b">30</math></option>
    </select>
    <p>|$sel.a|$sel.b|<boolean>$sel.b = 10 $sel.a</boolean></p>
expect: { shows: "«a» «a»0 |«a»|«a»0|true" }
```

```yaml case
name: each of several picks shows all its option holds
variants: [1, 2, 3]
doenetML: |
    <select name="sel" numToSelect="2">
      <option><math name="a">1</math> <math name="b">10</math></option>
      <option><math name="a">2</math> <math name="b">20</math></option>
      <option><math name="a">3</math> <math name="b">30</math></option>
    </select>
    <p>|$sel[1].a|$sel[2].b|<boolean>$sel[1].b = 10 $sel[1].a and $sel[2].b = 10 $sel[2].a and $sel[1].a != $sel[2].a</boolean></p>
expect: { shows: "«a» «a»0, «b» «b»0 |«a»|«b»0|true" }
```

```yaml case
name: an option reads names outside the select, written before it or after it
doenetML: |
    <math hide name="x1">x</math>
    <select name="sel" numToSelect="2" withReplacement>
      <option><p>1: <math>3$x1$y1</math></p></option>
    </select>
    <math hide name="y1">a</math>
    <p extend="$sel[2]"/>
expect: { shows: "1: 3 x a 1: 3 x a 1: 3 x a" }
expectedFailures:
    cells:
        ref: "#3894"
        reason: 'an extend of a pick of a select of several is refused (cells-uncopyable-type)'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "<p extend=\"$sel[2]\"/>"'
```

```yaml case
name: a name in an option is that option's own, inside it and through the pick
variants: [1, 2, 3]
doenetML: |
    <select name="s" numToSelect="2">
      <option><p>1: <math name="x">u</math> <math>2$x</math></p></option>
      <option><p>2: <math name="x">v</math> <math>2$x</math></p></option>
    </select>
    <p>|$s[1].x|$s[2].x|<math extend="$s[1].x"/>|</p>
expect: { shows: "«n»: «a» 2 «a» «m»: «b» 2 «b» |«a»|«b»|«a»|" }
```

### select.text-options: plain text in a select is its options, one value of `type` each

**Statement.** Text written directly in a `<select>`, with no `<option>`s, is cut into pieces as a
list written as text is (LISTS-1.6), and each piece is an option holding one value of the select's
`type`: `math` (the default, TYPES-2.6), `text`, `number` or `boolean`. A reference written inside a
piece is part of that piece (`$a$v^2` is one math, `ipsum$d` one text). A `type` that names none of
these is an error at it, and the pieces are maths (DIAGNOSTICS-2.8).

```yaml case
name: plain text is options of maths, with no type or type math
principle: TYPES-2.6
variants: [1, 2, 3]
doenetML: |
    <select numToSelect="2" name="sel">x^2  x/y</select>
    <select type="math" numToSelect="2" name="sel2">x^2  x/y</select>
    <p><boolean>$sel[1] + $sel[2] = x^2 + x/y</boolean> <boolean>$sel2[1] + $sel2[2] = x^2 + x/y</boolean></p>
expect: { shows: "«a», «b» «c», «d» true true" }
```

```yaml case
name: a reference in a piece is part of it
variants: [1, 2, 3]
doenetML: |
    <setup><number name="a">7</number><math name="v">x</math><math name="b">-3</math></setup>
    <select numToSelect="3" name="sel">$a$v^2  u-$b $v-c</select>
    <p><boolean>$sel[1] + $sel[2] + $sel[3] = 7x^2 + u + 3 + x - c</boolean></p>
expect: { shows: "«a», «b», «c» true" }
```

```yaml case
name: type number makes numbers, a reference in a piece evaluated with it
variants: [1, 2, 3]
doenetML: |
    <setup><number name="a">5</number><math name="b">-7</math><math name="c">6+2</math></setup>
    <select type="number" numToSelect="3" name="sel">1/2 $a+$b 3-$c</select>
    <p><number>$sel[1] + $sel[2] + $sel[3]</number></p>
    <p><select type="number" numToSelect="2" withReplacement>1/4</select></p>
expect: { shows: "«a», «b», «c» -6.5 0.25, 0.25" }
```

```yaml case
name: type boolean makes booleans, from words or references
variants: [1, 2, 3]
doenetML: |
    <setup><boolean name="t">true</boolean><boolean name="f">false</boolean></setup>
    <select type="boolean" numToSelect="2" name="sel">true false</select>
    <select type="boolean" numToSelect="2" name="sel2">$t $f</select>
    <p><boolean>($sel[1] or $sel[2]) and not ($sel[1] and $sel[2])</boolean> <boolean>($sel2[1] or $sel2[2]) and not ($sel2[1] and $sel2[2])</boolean></p>
expect: { shows: "«a», «b» «c», «d» true true" }
```

```yaml case
name: one piece of each type
doenetML: <p><select type="text">apple</select> <select type="math">x+x</select> <select type="number">1/2</select> <select type="boolean">true</select></p>
expect: { shows: "apple x + x 0.5 true" }
```

```yaml case
name: words make texts with type text, a reference's text joined to its piece
doenetML: |
    <setup><text name="d"> dolor</text><text name="c">sit </text></setup>
    <p><select type="text">ipsum$d</select>|<select type="text">$c</select>|</p>
expect: { shows: "ipsum dolor|sit |" }
```

```yaml case
name: type text makes texts
variants: [1, 2, 3]
doenetML: |
    <setup><text name="l">lorem</text><text name="i">ipsum</text></setup>
    <select type="text" numToSelect="2" name="sel">lorem  ipsum</select>
    <p><boolean>$sel[1] = $l or $sel[2] = $l</boolean> <boolean>$sel[1] = $i or $sel[2] = $i</boolean></p>
expect: { shows: "«a», «b» true true" }
expectedFailures:
    cells:
        ref: "#3895"
        reason: 'a pick of a type text select compared with a text in a <boolean> is refused, read as a number'
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - "after the load (variant 3): shows"
            - 'unexpected error cells-unsupported at "<boolean>$sel[1] = $l'
            - 'unexpected error cells-unsupported at "<boolean>$sel[1] = $i'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a type that names no type is an error at it, and the pieces are maths
variants: [1, 2]
doenetML: |
    <select type="nothing" numToSelect="2" name="sel">x^2  x/y</select>
    <p><boolean>$sel[1] + $sel[2] = x^2 + x/y</boolean></p>
expect:
    shows: "«a», «b» ⟦e0099⟧ true"
    diagnostics:
        - { level: error, marks: type="nothing", code: doenet-e0099 }
expectedFailures:
    js:
        ref: "#3072"
        reason: 'warning w0145 at type="nothing", not an error, and no error box'
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - 'no error at "type=\"nothing\""'
            - 'unexpected warning doenet-w0145 at "type=\"nothing\""'
    cells:
        ref: "#3072"
        reason: 'warning w0145 at type="nothing", not an error, and no error box'
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - 'no error at "type=\"nothing\""'
            - 'unexpected warning doenet-w0145 at "type=\"nothing\""'
```

### select.option-copy: an option may be written with `copy` of an option elsewhere

**Statement.** `<option copy="$o"/>` of an `<option>` written elsewhere (in a `<setup>`, or a named
option of another select, `$s1.a`) is an option of the select as if written there (COPIES-1.1): it
is picked as a written one is, with its own `selectWeight`, and counted as one option, so the
document's variants stay unique, with no info (CHOICES-2.10). The pick is the same in the same
variant and through a reload (CHOICES-1.1, CHOICES-1.6), and too few options for `numToSelect` is
an error at the select, however they are written.

```yaml case
principle: [CHOICES-1.1, CHOICES-1.6, CHOICES-2.10]
name: options all written with copy are counted, one is picked, the same through a reload and in the same variant
variants: [1, 2, 3]
doenetML: |
    <setup><option name="o1"><math>x</math></option><option name="o2"><math>y</math></option></setup>
    <select name="s"><option copy="$o1"/><option copy="$o2"/></select>
    <p><boolean>$s = x or $s = y</boolean></p>
expect: { shows: "«a» true" }
steps:
    - { do: reload, expect: { shows: "«a» true" } }
    - { do: load, expect: { shows: "«a» true" } }
expectedFailures:
    cells:
        ref: "#3900"
        reason: "an <option> in a <setup> is an unknown tag and <option copy> is refused, so the select picks nothing"
        fails:
            - "shows"
            - 'unexpected error doenet-e0002 at "<option name=\"o1\"><math>x</math></option>"'
            - 'unexpected error doenet-e0002 at "<option name=\"o2\"><math>y</math></option>"'
            - 'unexpected error cells-unsupported-attribute at "<option copy=\"$o1\"/>"'
            - 'unexpected error cells-unsupported-attribute at "<option copy=\"$o2\"/>"'
            - 'unexpected error cells-bad-math at "<boolean>$s = x or $s = y</boolean>"'
```

```yaml case
name: an option written with copy beside a written one is one of the options
variants: [1, 2]
doenetML: |
    <setup><option name="o1"><math>x</math></option></setup>
    <select name="s"><option copy="$o1"/><option><math>y</math></option></select>
    <p><boolean>$s = x or $s = y</boolean></p>
expect: { shows: "«a» true" }
expectedFailures:
    cells:
        ref: "#3900"
        reason: "an <option> in a <setup> is an unknown tag and <option copy> is refused; in variant 2 the document does not load"
        fails:
            - 'after the load (variant 1): unexpected error doenet-e0002 at "<option name=\"o1\"><math>x</math></option>"'
            - 'after the load (variant 1): unexpected error cells-unsupported-attribute at "<option copy=\"$o1\"/>"'
            - "does not load (variant 2)"
```

```yaml case
name: options copied from another select's options
variants: [1, 2, 3]
doenetML: |
    <select name="s1"><option name="a"><math>x</math></option><option name="b"><math>y</math></option></select>
    <select name="s"><option copy="$s1.a"/><option copy="$s1.b"/><option><math>z</math></option></select>
    <p><boolean>$s = x or $s = y or $s = z</boolean></p>
expect: { shows: "«a» «b» true" }
expectedFailures:
    cells:
        ref: "#3900"
        reason: "<option copy> is refused, and the document does not load (a build after the load finds an error the load did not report)"
        fails:
            - "does not load (variant 1)"
            - "does not load (variant 2)"
            - "does not load (variant 3)"
```

```yaml case
name: two picks among options written with copy are two different options
variants: [1, 2, 3]
doenetML: |
    <setup><option name="o1"><math>x</math></option><option name="o2"><math>y</math></option><option name="o3"><math>z</math></option></setup>
    <select name="s" numToSelect="2"><option copy="$o1"/><option copy="$o2"/><option copy="$o3"/></select>
    <p><boolean>$s[1] != $s[2] and ($s[1] = x or $s[1] = y or $s[1] = z) and ($s[2] = x or $s[2] = y or $s[2] = z)</boolean></p>
expect: { shows: "«a», «b» true" }
expectedFailures:
    cells:
        ref: "#3900"
        reason: "an <option> in a <setup> is an unknown tag and <option copy> is refused"
        fails:
            - "shows"
            - 'unexpected error doenet-e0002 at "<option name=\"o1\"><math>x</math></option>"'
            - 'unexpected error doenet-e0002 at "<option name=\"o2\"><math>y</math></option>"'
            - 'unexpected error doenet-e0002 at "<option name=\"o3\"><math>z</math></option>"'
            - 'unexpected error cells-unsupported-attribute at "<option copy=\"$o1\"/>"'
            - 'unexpected error cells-unsupported-attribute at "<option copy=\"$o2\"/>"'
            - 'unexpected error cells-unsupported-attribute at "<option copy=\"$o3\"/>"'
            - "unexpected error cells-bad-math at \"<boolean>$s[1] != $s[2]"
```

```yaml case
name: an option written with copy keeps its selectWeight
variants: [1, 2, 3, 4, 5, 6]
doenetML: |
    <setup><option name="o1" selectWeight="0"><math>x</math></option></setup>
    <select><option copy="$o1"/><option><math>y</math></option></select>
expect: { shows: "y" }
expectedFailures:
    cells:
        ref: "#3900"
        reason: "an <option> in a <setup> is an unknown tag and <option copy> is refused"
        fails:
            - "shows"
            - 'unexpected error doenet-e0002 at "<option name=\"o1\" selectWeight=\"0\"><math>x</math></option>"'
            - 'unexpected error cells-unsupported-attribute at "<option copy=\"$o1\"/>"'
```

```yaml case
principle: CHOICES-1.2
name: too few options, some written with copy, is an error at the select in every variant
variants: [1, 2, 3]
doenetML: |
    <setup><option name="o1"><math>x</math></option></setup>
    <select numToSelect="3"><option copy="$o1"/><option><math>y</math></option></select>
expect:
    shows: "⟦e0035⟧"
    diagnostics:
        - level: error
          marks: <select numToSelect="3"><option copy="$o1"/><option><math>y</math></option></select>
          code: doenet-e0035
expectedFailures:
    cells:
        ref: "#3900"
        reason: "an <option> in a <setup> is an unknown tag"
        fails:
            - "shows"
            - 'unexpected error doenet-e0002 at "<option name=\"o1\"><math>x</math></option>"'
```

### select.option-select-for-variants: `selectForVariants` names the variants in which an option is picked

**Statement.** `selectForVariants` on an option lists names from the document's `variantNames`,
matched without regard to case: in a variant it names, the option is picked. Each time a variant's
name is written counts as one pick: with `numToSelect` several, the options that name the variant
are the picks, in an order drawn from the variant, and an option that names it twice is picked
twice. Once any option names variants, a variant's name written by no option, or written more times
than `numToSelect`, or a name in `selectForVariants` that is no variant's, is an error at the
select, in every variant, and it picks nothing. `selectForVariants` stops the count of unique
variants, with an info (CHOICES-2.10).

```yaml case
name: an option is picked in the variants its selectForVariants names, matched without case
doenetML: |
    <variantControl numVariants="5" variantNames="aVocado  broCColi   carrot  Dill eggplanT"/>
    <p><select name="s1">
      <option selectForVariants="dill"><math>d</math></option>
      <option selectForVariants="Carrot"><math>c</math></option>
      <option selectForVariants="eggPlant"><math>e</math></option>
      <option selectForVariants="avocadO"><math>a</math></option>
      <option selectForVariants="broccOli"><math>b</math></option>
    </select></p>
    <p><math extend="$s1"/></p>
expect:
    shows: "a a"
    diagnostics:
        - level: info
          marks: |-
              <select name="s1">
                <option selectForVariants="dill"><math>d</math></option>
                <option selectForVariants="Carrot"><math>c</math></option>
                <option selectForVariants="eggPlant"><math>e</math></option>
                <option selectForVariants="avocadO"><math>a</math></option>
                <option selectForVariants="broccOli"><math>b</math></option>
              </select>
          code: doenet-i0025
steps:
    - do: load
      variant: 2
      expect:
          shows: "b b"
          diagnostics:
              - level: info
                marks: |-
                    <select name="s1">
                      <option selectForVariants="dill"><math>d</math></option>
                      <option selectForVariants="Carrot"><math>c</math></option>
                      <option selectForVariants="eggPlant"><math>e</math></option>
                      <option selectForVariants="avocadO"><math>a</math></option>
                      <option selectForVariants="broccOli"><math>b</math></option>
                    </select>
                code: doenet-i0025
    - do: load
      variant: 4
      expect:
          shows: "d d"
          diagnostics:
              - level: info
                marks: |-
                    <select name="s1">
                      <option selectForVariants="dill"><math>d</math></option>
                      <option selectForVariants="Carrot"><math>c</math></option>
                      <option selectForVariants="eggPlant"><math>e</math></option>
                      <option selectForVariants="avocadO"><math>a</math></option>
                      <option selectForVariants="broccOli"><math>b</math></option>
                    </select>
                code: doenet-i0025
expectedFailures:
    cells:
        ref: "#3222"
        reason: 'no info that some variants may repeat'
        fails:
            - 'after the load: no info at "<select name=\"s1\">'
            - 'after step 1 (load): no info at "<select name=\"s1\">'
            - 'after step 2 (load): no info at "<select name=\"s1\">'
```

```yaml case
name: with several picks, the options that name the variant are picked
doenetML: |
    <variantControl numVariants="5" variantNames="avocado  brOccoli   carrot  dill    eggPlant  "/>
    <select name="s1" numToSelect="3">
      <option selectForVariants="dill  carrot  avocado"><math>d</math></option>
      <option selectForVariants="cArrOt eggplant eggplant"><math>c</math></option>
      <option selectForVariants="eggplant  broccoli  dilL"><math>e</math></option>
      <option selectForVariants="aVocado   avocado   broccoli"><math>a</math></option>
      <option selectForVariants="  broccoli     caRRot     dill    "><math>b</math></option>
    </select>
    <p><boolean>$s1[1] + $s1[2] + $s1[3] = b + c + d</boolean></p>
variants: [3]
expect:
    shows: "«x», «y», «z» true"
    diagnostics:
        - level: info
          marks: |-
              <select name="s1" numToSelect="3">
                <option selectForVariants="dill  carrot  avocado"><math>d</math></option>
                <option selectForVariants="cArrOt eggplant eggplant"><math>c</math></option>
                <option selectForVariants="eggplant  broccoli  dilL"><math>e</math></option>
                <option selectForVariants="aVocado   avocado   broccoli"><math>a</math></option>
                <option selectForVariants="  broccoli     caRRot     dill    "><math>b</math></option>
              </select>
          code: doenet-i0025
expectedFailures:
    cells:
        ref: "#3222"
        reason: 'no info that some variants may repeat'
        fails:
            - 'after the load (variant 3): no info at "<select name=\"s1\" numToSelect=\"3\">'
```

```yaml case
name: a variant name no option names is an error at the select
variants: [1, 2, 3]
doenetML: |
    <variantControl variantNames="apple banana cherry" numVariants="3"/>
    <p>We have a <text><select><option selectForVariants="apple">apple</option><option selectForVariants="cherry">cherry</option></select></text>!</p>
expect:
    shows: "We have a ⟦e0033⟧!"
    diagnostics:
        - level: error
          marks: <select><option selectForVariants="apple">apple</option><option selectForVariants="cherry">cherry</option></select>
          code: doenet-e0033
        - level: info
          marks: <select><option selectForVariants="apple">apple</option><option selectForVariants="cherry">cherry</option></select>
          code: doenet-i0025
expectedFailures:
    cells:
        ref: "#3898"
        reason: "no error box for the select's error inside the <text>; no info that variants may repeat (#3222)"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no info at "<select><option selectForVariants=\"apple\">'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no info at "<select><option selectForVariants=\"apple\">'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): no info at "<select><option selectForVariants=\"apple\">'
```

```yaml case
name: a variant name in more options than numToSelect is an error at the select
variants: [1, 2, 3]
doenetML: |
    <variantControl variantNames="apple banana cherry" numVariants="3"/>
    <p>We have a <select><option selectForVariants="apple">apple</option><option selectForVariants="apple">cherry</option></select>!</p>
expect:
    shows: "We have a ⟦e0032⟧!"
    diagnostics:
        - level: error
          marks: <select><option selectForVariants="apple">apple</option><option selectForVariants="apple">cherry</option></select>
          code: doenet-e0032
        - level: info
          marks: <select><option selectForVariants="apple">apple</option><option selectForVariants="apple">cherry</option></select>
          code: doenet-i0025
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<select><option selectForVariants=\"apple\">'
            - 'after the load (variant 2): no info at "<select><option selectForVariants=\"apple\">'
            - 'after the load (variant 3): no info at "<select><option selectForVariants=\"apple\">'
```

```yaml case
name: a name in selectForVariants that isn't a variant's is an error at the select
variants: [1, 2]
doenetML: |
    <variantControl variantNames="apple banana" numVariants="2"/>
    We have a <select><option selectForVariants="apple">apple</option><option selectForVariants="banana">banana</option><option selectForVariants="donut">donut</option></select>!
expect:
    shows: "We have a ⟦e0034⟧!"
    diagnostics:
        - level: error
          marks: <select><option selectForVariants="apple">apple</option><option selectForVariants="banana">banana</option><option selectForVariants="donut">donut</option></select>
          code: doenet-e0034
        - level: info
          marks: <select><option selectForVariants="apple">apple</option><option selectForVariants="banana">banana</option><option selectForVariants="donut">donut</option></select>
          code: doenet-i0025
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<select><option selectForVariants=\"apple\">'
            - 'after the load (variant 2): no info at "<select><option selectForVariants=\"apple\">'
```

```yaml case
name: an option that names a variant twice is picked twice in it
doenetML: |
    <variantControl numVariants="2" variantNames="avocado broccoli"/>
    <select name="s" numToSelect="2">
      <option selectForVariants="avocado avocado broccoli"><math>a</math></option>
      <option selectForVariants="broccoli"><math>b</math></option>
    </select>
    <p><math simplify>$s[1] + $s[2]</math></p>
expect:
    shows: "a, a 2a"
    diagnostics:
        - level: info
          marks: |-
              <select name="s" numToSelect="2">
                <option selectForVariants="avocado avocado broccoli"><math>a</math></option>
                <option selectForVariants="broccoli"><math>b</math></option>
              </select>
          code: doenet-i0025
steps:
    - do: load
      variant: 2
      expect:
          shows: "«x», «y» a + b"
          diagnostics:
              - level: info
                marks: |-
                    <select name="s" numToSelect="2">
                      <option selectForVariants="avocado avocado broccoli"><math>a</math></option>
                      <option selectForVariants="broccoli"><math>b</math></option>
                    </select>
                code: doenet-i0025
expectedFailures:
    cells:
        ref: "#3902"
        reason: "the option is picked once in avocado: one pick of a select of two; no info (#3222)"
        fails:
            - "after the load: shows"
            - 'no info at "<select name=\"s\" numToSelect=\"2\">'
```

### select.option-select-weight: `selectWeight` makes an option more or less likely to be picked

**Statement.** `selectWeight` on an option, 1 when not written, makes it that many times as likely
to be picked as an option of weight 1; an option of weight 0 is never picked. A weight stops the
count of unique variants, with an info (CHOICES-2.10). How often each option is picked over many
draws is checked by no case (`statistics over draws`).

```yaml case
principle: CHOICES-2.10
name: an option of selectWeight 0 is never picked, and the weight stops the count of variants
variants: [1, 2, 3]
doenetML: <select><option selectWeight="0"><text>x</text></option><option><text>y</text></option></select>
expect:
    shows: "y"
    diagnostics:
        - level: info
          marks: <select><option selectWeight="0"><text>x</text></option><option><text>y</text></option></select>
          code: doenet-i0025
expectedFailures:
    cells:
        ref: "#3222"
        reason: 'no info that some variants may repeat'
        fails:
            - 'after the load (variant 1): no info at "<select><option selectWeight=\"0\">'
            - 'after the load (variant 2): no info at "<select><option selectWeight=\"0\">'
            - 'after the load (variant 3): no info at "<select><option selectWeight=\"0\">'
```
