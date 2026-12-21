# Choices: selections, conditional content and variants

What a selection chooses and when, what a `<conditionalContent>` shows, names inside a choice,
and what a variant decides.

Part of the [DoenetML principles](README.md). `CHOICES-1.n` are Tier 1, author guarantees;
`CHOICES-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core and
the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a blank; an
input shows its value in brackets, `[x]`. A value the DoenetML
leaves to chance is written `«a»`: whatever the selection draws, the same wherever `«a»` appears
in one example. "In every variant" means the result holds whichever variant is loaded. A
diagnostic is given by its level and the text it marks; its code and words are today's
(DIAGNOSTICS' Tier 3 note).

A **selection** is a `<select>`, `<selectFromSequence>`, `<selectPrimeNumbers>`,
`<selectRandomNumbers>`, `<shuffle>`, `<pretzel>` or a `<choiceInput shuffleOrder>`. A
**sampler** is a `<sampleRandomNumbers>`, `<samplePrimeNumbers>` or
`<sampleMultivariateRandomNumber>`.

---

## Selections

### CHOICES-1.1: a selection is made once, from the variant, and never again

**Rule.** A selection chooses once, from the document's variant, and never chooses again: not
when content it is in is hidden and shown again, not on a reload, not when a requested or saved
variant would not choose it now, and not to recover from a problem (a selection that can't be
made is an error, CHOICES-2.5). An `extend` and a `copyWithState` of a selection show the same
picks, however deeply the selection is nested in what they reach. What a picked option holds
stays live: the pick is fixed, not its content.

A sampler is not a selection. It draws from the variant too, but it draws again when what it
reads changes and when it is resampled, so it may read what the reader changes. A reload still
brings back the draws it had.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="s" from="1" to="1000"/><p>\|$s\|<selectFromSequence extend="$s"/>\|<selectFromSequence copyWithState="$s"/>\|</p>` | shows `«a» \|«a»\|«a»\|«a»\|`, in every variant; after a reload, the same |
| `<mathInput name="mi" prefill="x"/><select><option><p>a $mi</p></option><option><p>b $mi</p></option></select>` | shows `[x] «o» x`, `«o»` the option's letter. Type `y` in `mi`: `[y] «o» y` |
| `<booleanInput name="b"/><conditionalContent condition="$b"><selectFromSequence from="1" to="1000"/></conditionalContent>` | shows `[false]`. Check `b`: `[true] «a»`. Uncheck it and check it again: `[true] «a»`; after a reload, the same |
| `<sampleRandomNumbers from="1" to="1000" type="discreteUniform"/>` | shows `«a»`; after a reload, the same |

**Exceptions.**
- A `copy` is a new selection, written again, which chooses for itself: COPIES-1.1. A
  `copyWithState` keeps the source's choices: COPIES-1.3.
- What a selection may read: CHOICES-2.1. A choice made in an iteration: CHOICES-2.3.
- A requested or saved variant from another version of the DoenetML: taken as given (Tier 3).

**Why.** A reader's problem must not change under them, and a reload must show what they saw.

**Related.** CHOICES-1.2, CHOICES-1.6, CHOICES-2.1, CHOICES-2.3, COPIES-1.3, SAVING-1.1.

**Status.** Holds.

**Cases.**

```yaml case
name: an extend and a copyWithState show the same pick, and a reload keeps it
doenetML: <selectFromSequence name="s" from="1" to="1000"/><p>|$s|<selectFromSequence extend="$s"/>|<selectFromSequence copyWithState="$s"/>|</p>
variants: [1, 2]
expect: { shows: «a» |«a»|«a»|«a»| }
steps:
    - do: reload
      expect: { shows: «a» |«a»|«a»|«a»| }
```

```yaml case
name: what a picked option holds stays live
doenetML: <mathInput name="mi" prefill="x"/><select><option><p>a $mi</p></option><option><p>b $mi</p></option></select>
variants: [1, 2]
expect: { shows: "[x] «o» x" }
steps:
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[y] «o» y" }
```

```yaml case
principle: CHOICES-2.2
name: a selection in a case hidden and shown again is not made again
doenetML: <booleanInput name="b"/><conditionalContent condition="$b"><selectFromSequence from="1" to="1000"/></conditionalContent>
expect: { shows: "[false]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] «a»" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] «a»" }
    - do: reload
      expect: { shows: "[true] «a»" }
```

```yaml case
name: a reload brings back a sampler's draws
doenetML: <sampleRandomNumbers from="1" to="1000" type="discreteUniform"/>
expect: { shows: «a» }
steps:
    - do: reload
      expect: { shows: «a» }
```

```yaml case
name: an extend of a select, an extend of that, and an extend of what holds it show the same pick
variants: [1, 2, 3]
doenetML: |
    <p name="p1"><select name="a" type="number">1 2 3 4 5 6 7</select> <select name="b" type="number">1 2 3 4 5 6 7</select></p>
    <p><select extend="$a" name="a2"/> <select extend="$b" name="b2"/> <select extend="$a2"/> <select extend="$b2"/></p>
    <p extend="$p1" name="p2"/>
    <p extend="$p2"/>
expect: { shows: "«a» «b» «a» «b» «a» «b» «a» «b» «a» «b»" }
expectedFailures:
    cells:
        ref: "#3893"
        reason: 'an extend of a <select> is refused (cells-banned), and an extend of a <p> holding one shows nothing'
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - "after the load (variant 3): shows"
            - 'unexpected error cells-banned at "<select extend=\"$a\" name=\"a2\"/>"'
            - 'unexpected error cells-banned at "<select extend=\"$b\" name=\"b2\"/>"'
            - 'unexpected error cells-banned at "<select extend=\"$a2\"/>"'
            - 'unexpected error cells-banned at "<select extend=\"$b2\"/>"'
```

```yaml case
principle: CHOICES-2.3
name: an extend of what holds a repeat of selects shows the same picks as the iterations come and go
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><sequence length="$n" name="s"/></setup>
    <p name="p1"><repeat for="$s">|<select type="number">1 2 3 4 5 6 7 8 9 10 11 12</select></repeat></p>
    <p extend="$p1"/>
expect: { shows: "[1] |«a» |«a»" }
steps:
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b» |«a», |«b»" } }
expectedFailures:
    cells:
        ref: "#3868"
        reason: 'an extend of a <p> holding a repeat is refused (cells-uncopyable-type)'
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - 'unexpected error cells-uncopyable-type at "<p extend=\"$p1\"/>"'
```

```yaml case
name: an extend of a select of several shows the same picks, nested selections included
variants: [1, 2]
doenetML: |
    <select name="o" numToSelect="2" withReplacement>
      <option><p>|<select numToSelect="2"><option><number>1</number></option><option><number>2</number></option><option><number>3</number></option></select>|</p></option>
      <option><p>|<selectFromSequence from="4" to="9" numToSelect="2"/>|</p></option>
    </select>
    <select extend="$o"/>
expect: { shows: "|«a»||«b»| |«a»||«b»|" }
expectedFailures:
    cells:
        ref: "#3893"
        reason: "an extend of a <select> is cells-banned"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-banned at "<select extend=\"$o\"/>"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-banned at "<select extend=\"$o\"/>"'
```

### CHOICES-1.2: the reader decides whether a selection appears, never what it chooses from, and every selection can be made

**Rule.** What a selection chooses from comes from what the author wrote, never from what the
reader enters or does. The reader can make a selection appear (a case shown, iterations added),
and a selection that appears later is made then, but nothing a reader does changes what an
existing or future selection draws from. **Every selection that can appear can be made as
written**: if DoenetML can't show that, the document has an error, the same in every variant.
The guarantee covers every variant the DoenetML allows, not only the ones today's algorithm
makes, so checking today's variants is a regression aid, never the guarantee.

Outside the guarantee are values that are valid but make later content degenerate, such as a
random 0 in a denominator, which the author excludes (`exclude`), and constraints on derived values,
such as `$b^2 - 4$a$c > 0`: a wanted extension, once such a constraint can be proven or rejected at
load like any other. How the guarantee is checked is Tier 2 (CHOICES-2.1 to CHOICES-2.8), and can
grow, with more forms and more sources the load can analyse, without changing this rule.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="3"/><selectFromSequence from="1" to="$n"/>` | shows `[3]` and an error box; an error at `to="$n"` (today `e0070`: "reaches a `<mathInput>` that a reader can change") |
| `<booleanInput name="b"/><conditionalContent condition="$b"><selectFromSequence from="5" to="5"/></conditionalContent>` | shows `[false]`. Check `b`: `[true] 5` |
| `<selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a" numToSelect="3"/>` | shows `«a»` and an error box, in every variant; an error at the second tag (today `e0073`: "when `$a` = 1, it has 1 value to select 3 from") |

**Exceptions.** Samplers, which are not selections, and a requested or saved variant from another
version of the DoenetML: CHOICES-1.1. How the guarantee is checked: CHOICES-2.1 to CHOICES-2.8.

**Why.** A student should never get a variant the author didn't know was broken. A selection that
selects nothing, or values that contradict what the author wrote, breaks the activity as surely as
an error does.

**Related.** CHOICES-1.1, CHOICES-2.1, CHOICES-2.2, CHOICES-2.5, DIAGNOSTICS-1.1.

**Status.** Known violations: #2563 (failures still an error in some variants only, and false
errors), #2578 (what counts as changeable by a reader), #2506 (a warning decided once content is
made).

**Cases.**

```yaml case
principle: CHOICES-2.1
name: a selection can't read an input
doenetML: <mathInput name="n" prefill="3"/><selectFromSequence from="1" to="$n"/>
expect:
    shows: "[3] ⟦e0070⟧"
    diagnostics:
        - { level: error, marks: to="$n", code: doenet-e0070 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: 'the error marks the whole <selectFromSequence>, not to="$n"'
        fails:
            - 'after the load: no error at "to=\"$n\""'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectFromSequence from=\"1\"'
```

```yaml case
principle: CHOICES-2.2
name: a reader can make a selection appear
doenetML: <booleanInput name="b"/><conditionalContent condition="$b"><selectFromSequence from="5" to="5"/></conditionalContent>
expect: { shows: "[false]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 5" }
```

```yaml case
principle: CHOICES-2.5
name: a selection that can't always be made is an error in every variant
doenetML: <selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a" numToSelect="3"/>
variants: [1, 2, 3]
expect:
    shows: «a» ⟦e0073⟧
    diagnostics:
        - level: error
          marks: <selectFromSequence from="1" to="$a" numToSelect="3"/>
          code: doenet-e0073
```

### CHOICES-2.1: what a selection chooses from comes from the DoenetML, the variant and its position

**Rule.** A selection's parameters (`numToSelect`, ranges, `step`, `exclude`, `withReplacement`,
`coprime`, excluded combinations, weights, the options) may read:
- literals, content that can't change, and other selections (`exclude="$a"` keeps two numbers
  apart; a `<select>`'s options may read another selection);
- the iteration they are in: a repeat's `indexName`, always;
- a repeat's `valueName`, when what the repeat iterates over is itself one of these (a
  `<repeatForSequence>` whose `from` and `step` are, or a `<repeat for>` of a literal list or a
  selection).

A parameter that reaches anything that can change is an error at load, at the parameter, even
where its effect could be worked out, and the selection selects nothing:
- what a reader can change: an input (even its prefill), an answer, a slider, a draggable
  component or a value one depends on (`a` in `<point>($a, 2)</point>`), a target of `bindValueTo`,
  `<updateValue>` or another action;
- a sampler, whatever its own parameters read, since it can be resampled;
- anything reading these, including a `valueName` of a sequence whose `from` reads an input.

`selectForVariants` takes no reference, and `<shuffle>`, `<pretzel>` and `shuffleOrder` take only
literals. Where the load can't tell whether a parameter can change, it allows it: a false error is
worse than a missed one.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="a" from="1" to="2" hide/><selectFromSequence name="b" from="1" to="2" exclude="$a" hide/><number>$a+$b</number>` | shows `3`, in every variant; an info at the second tag that its variants may repeat (CHOICES-2.10) |
| `<repeatForSequence from="1" to="3" indexName="i"><selectFromSequence from="$i" to="$i"/></repeatForSequence>` | shows `1, 2, 3`; an info at the `<selectFromSequence>` that variants may repeat (CHOICES-2.10) |
| `<graph><point name="P">(3,2)</point></graph><selectFromSequence from="1" to="$P.x"/>` | shows `[graph]` and an error box; an error at `to="$P.x"` (today `e0070`) |
| `<sampleRandomNumbers name="r" from="1" to="5" type="discreteUniform"/><selectFromSequence from="1" to="$r"/>` | shows `«r»` and an error box; an error at `to="$r"`: "a sampler, which draws again" |

**Exceptions.** Whether a selection exists may depend on the reader: CHOICES-2.2. The forms a
parameter may take: CHOICES-2.6. What "can change by a reader" means is DIAGNOSTICS-2.2's.

**Related.** CHOICES-1.2, CHOICES-2.2, CHOICES-2.6, DIAGNOSTICS-2.2, INTERACTION-1.2.

**Status.** Known violations: #2578.

**Cases.**

```yaml case
name: a selection may exclude what another selected
doenetML: <selectFromSequence name="a" from="1" to="2" hide/><selectFromSequence name="b" from="1" to="2" exclude="$a" hide/><number>$a+$b</number>
variants: [1, 2, 3]
expect:
    shows: "3"
    diagnostics:
        - level: info
          marks: <selectFromSequence name="b" from="1" to="2" exclude="$a" hide/>
          code: doenet-i0034
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<selectFromSequence name=\"b\"'
            - 'after the load (variant 2): no info at "<selectFromSequence name=\"b\"'
            - 'after the load (variant 3): no info at "<selectFromSequence name=\"b\"'
```

```yaml case
name: a selection may read the iteration's index
doenetML: <repeatForSequence from="1" to="3" indexName="i"><selectFromSequence from="$i" to="$i"/></repeatForSequence>
expect:
    shows: 1, 2, 3
    diagnostics:
        - level: info
          marks: <selectFromSequence from="$i" to="$i"/>
          code: doenet-i0027
expectedFailures:
    cells:
        ref: "#3012"
        reason: 'an index in from and to: "its sequence can be empty", an error in each iteration'
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<selectFromSequence from=\"$i\"'
            - 'after the load: unexpected error cells-choice-domain at "<selectFromSequence from=\"$i\"'
```

```yaml case
name: a selection can't read what a reader can drag
doenetML: <graph><point name="P">(3,2)</point></graph><selectFromSequence from="1" to="$P.x"/>
expect:
    shows: "[graph] ⟦e0070⟧"
    diagnostics:
        - { level: error, marks: to="$P.x", code: doenet-e0070 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: 'the error marks the whole <selectFromSequence>, not to="$P.x"'
        fails:
            - 'after the load: no error at "to=\"$P.x\""'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectFromSequence from=\"1\"'
```

```yaml case
name: a selection can't read a sampler
doenetML: <sampleRandomNumbers name="r" from="1" to="5" type="discreteUniform"/><selectFromSequence from="1" to="$r"/>
expect:
    shows: «r» ⟦e0070⟧
    diagnostics:
        - level: error
          marks: to="$r"
          quotes: [$r]
          code: doenet-e0070
expectedFailures:
    cells:
        ref: "#3011"
        reason: "no error: the selection reads the sampler's draw"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "to=\"$r\""'
```

```yaml case
name: a select's numToSelect can't read an input
doenetML: |
    <mathInput prefill="2" name="n"/>
    <select numToSelect="$n">a b c</select>
expect:
    shows: "[2] ⟦e0070⟧"
    diagnostics:
        - { level: error, marks: numToSelect="$n", code: doenet-e0070 }
expectedFailures:
    cells:
        ref: "#3896"
        reason: 'the error marks the whole <select>, not numToSelect="$n"'
        fails:
            - 'after the load: no error at "numToSelect=\"$n\""'
            - 'after the load: unexpected error cells-choice-not-constant at "<select numToSelect=\"$n\">'
```

### CHOICES-2.2: whether a selection exists may depend on the reader

**Rule.** A selection in a case whose condition reads an input, or in an iteration of a
`<repeatForSequence to="$n">` whose `n` comes from an input, is made when the reader causes it.
The condition and the count are not parameters of the selection.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="1"/><repeatForSequence to="$n"><selectFromSequence from="7" to="7"/></repeatForSequence>` | shows `[1] 7`. Type `3` in `n`: `[3] 7 7 7` |

**Related.** CHOICES-1.2, CHOICES-2.3.

**Status.** Holds.

**Cases.**

```yaml case
name: iterations an input adds make their selections
doenetML: <mathInput name="n" prefill="1"/><repeatForSequence to="$n"><selectFromSequence from="7" to="7"/></repeatForSequence>
expect: { shows: "[1] 7" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] 7, 7, 7" }
```

### CHOICES-2.3: a selection made later is the one its position gives

**Rule.** The selection in iteration *k* depends only on the variant and *k*, never on when or in
what order the iteration was made: a reader going from 1 iteration to 5 sees the same iteration 5
as one going 1, 3, 5, and as a reload. Removing iterations and adding them back brings their
selections back; they are never made again (CHOICES-1.1). A sampler reading the iteration's
`valueName` draws again when its iteration is removed and made again, since its parameter
changed, as a sampler should.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="1"/><repeatForSequence to="$n">\|<selectFromSequence from="1" to="1000"/></repeatForSequence>` | shows `[1] \|«a»`. Type `3` in `n`: `[3] \|«a»\|«b»\|«c»`. Type `1`: `[1] \|«a»`. Type `3`: `[3] \|«a»\|«b»\|«c»`; after a reload, the same. Loaded again with `prefill="3"`: `[3] \|«a»\|«b»\|«c»` |

**Related.** CHOICES-1.1, CHOICES-2.2, REPEATS-1.3, SAVING-1.1.

**Status.** Holds.

**Cases.**

```yaml case
principle: CHOICES-1.7
name: an iteration's selection depends only on its position
doenetML: <mathInput name="n" prefill="1"/><repeatForSequence to="$n">|<selectFromSequence from="1" to="1000"/></repeatForSequence>
expect: { shows: "[1] |«a»" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] |«a», |«b», |«c»" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] |«a»" }
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] |«a», |«b», |«c»" }
    - do: reload
      expect: { shows: "[3] |«a», |«b», |«c»" }
    - do: load
      doenetML: <mathInput name="n" prefill="3"/><repeatForSequence to="$n">|<selectFromSequence from="1" to="1000"/></repeatForSequence>
      expect: { shows: "[3] |«a», |«b», |«c»" }
```

```yaml case
name: a select in an iteration keeps its pick as the iterations come and go
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><sequence length="$n" name="s"/></setup>
    <p><repeat for="$s">|<select type="number">1 2 3 4 5 6 7 8 9 10 11 12</select></repeat></p>
expect: { shows: "[1] |«a»" }
steps:
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b»" } }
    - { do: typeMath, name: n, value: "4", expect: { shows: "[4] |«a», |«b», |«c», |«d»" } }
    - { do: reload, expect: { shows: "[4] |«a», |«b», |«c», |«d»" } }
```

### CHOICES-2.4: a selection never fails by chance

**Rule.** If a valid choice exists, the selection finds one, drawing among the valid choices
rather than retrying up to a limit. Which values a variant gets may change for this. A choice
with no valid combination at all (a `coprime` request whose values all share a factor) is an error
at load (CHOICES-2.5).

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="3" numToSelect="2" sort excludeCombinations="(1,2) (1,3) (2,1) (3,1)"/>` | shows `2, 3`, in every variant; an info at the tag that variants may repeat (CHOICES-2.10) |
| `<selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/>` | shows an error box; an error at the tag, in every variant, and an info there that variants may repeat (CHOICES-2.10) |

**Related.** CHOICES-1.2, CHOICES-2.5.

**Status.** Holds.

**Cases.**

```yaml case
name: a selection finds its one valid combination
doenetML: <selectFromSequence from="1" to="3" numToSelect="2" sort excludeCombinations="(1,2) (1,3) (2,1) (3,1)"/>
variants: [1, 2, 3, 4]
expect:
    shows: 2, 3
    diagnostics:
        - level: info
          marks: <selectFromSequence from="1" to="3" numToSelect="2" sort excludeCombinations="(1,2) (1,3) (2,1) (3,1)"/>
          code: doenet-i0032
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<selectFromSequence from=\"1\"'
            - 'after the load (variant 2): no info at "<selectFromSequence from=\"1\"'
            - 'after the load (variant 3): no info at "<selectFromSequence from=\"1\"'
            - 'after the load (variant 4): no info at "<selectFromSequence from=\"1\"'
```

```yaml case
principle: CHOICES-2.5
name: a coprime request with no coprime values is an error at load
doenetML: <selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/>
variants: [1, 2]
expect:
    shows: ⟦e0042⟧
    diagnostics:
        - level: error
          marks: <selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/>
          code: doenet-e0042
        - level: info
          marks: <selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/>
          code: doenet-i0026
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<selectFromSequence from=\"2\"'
            - 'after the load (variant 2): no info at "<selectFromSequence from=\"2\"'
```

### CHOICES-2.5: that a selection can be made is proven at load, over every value its parameters can take

**Rule.** The load finds the range of every parameter from the DoenetML, not by trying variants,
and checks that the selection can be made for every combination. If it can't for some combination,
or the load can't tell, the selection is an error in every variant, which names the failing value
or gives the ranges, and the selection selects nothing. An iteration index ranges over every
iteration that can exist: 1 to 10 for `to="10"`, and 1, 2, 3, … with no end when the count comes
from an input. So a failure is always an error, wherever it would happen. A `numToSelect` that
isn't a number is an error too; one of 0 or below selects nothing.

Every sequence counts its values one way (`<sequence>`, `<selectFromSequence>`,
`<repeatForSequence>`, `<animateFromSequence>`): a count that floating point leaves just below a
whole number is that number (`from="1000" to="1000.3" step="0.1"` has 4 values), and a count
rounded up ends at `to` exactly.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="a" from="5" to="10"/><selectFromSequence from="1" to="$a" numToSelect="3"/>` | no error, in every variant; an info at the second tag that variants may repeat (CHOICES-2.10) |
| `<repeatForSequence from="1" to="10" indexName="i"><selectFromSequence from="1" to="$i" numToSelect="3"/></repeatForSequence>` | an error at the `<selectFromSequence>` (today `e0073`: "when `$i` = 1, it has 1 value to select 3 from") |
| `<repeatForSequence from="1" to="10" indexName="i"><selectFromSequence from="1" to="$i"/></repeatForSequence>` | no error; an info at the `<selectFromSequence>` that variants may repeat (CHOICES-2.10) |
| `<sequence from="1000" to="1000.3" step="0.1"/>` | shows `1000, 1000.1, 1000.2, 1000.3`: the count, 3.99999999999954 in floating point, is 4 |
| `<sequence from="1" to="1.25" step="0.1"/>` | shows `1, 1.1, 1.2`: a count not near a whole number is rounded down |

**Related.** CHOICES-1.2, CHOICES-2.6, CHOICES-2.7, DIAGNOSTICS-1.1.

**Status.** Known violations: #2563 (a `<selectRandomNumbers>`'s parameters aren't checked; a
selection whose parameters read nothing from the variant, or a `copy` with parameters of its own,
fails when it is made, in some variants only; false errors).

**Cases.**

```yaml case
name: a selection proven possible over the range it reads
doenetML: <selectFromSequence name="a" from="5" to="10"/><selectFromSequence from="1" to="$a" numToSelect="3"/>
variants: [1, 2, 3]
expect:
    diagnostics:
        - level: info
          marks: <selectFromSequence from="1" to="$a" numToSelect="3"/>
          code: doenet-i0027
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<selectFromSequence from=\"1\"'
            - 'after the load (variant 2): no info at "<selectFromSequence from=\"1\"'
            - 'after the load (variant 3): no info at "<selectFromSequence from=\"1\"'
```

```yaml case
name: an iteration index ranges over every iteration
doenetML: <repeatForSequence from="1" to="10" indexName="i"><selectFromSequence from="1" to="$i" numToSelect="3"/></repeatForSequence>
expect:
    diagnostics:
        - level: error
          marks: <selectFromSequence from="1" to="$i" numToSelect="3"/>
          code: doenet-e0073
```

```yaml case
name: one value from 1 to the index can always be drawn
doenetML: <repeatForSequence from="1" to="10" indexName="i"><selectFromSequence from="1" to="$i"/></repeatForSequence>
expect:
    diagnostics:
        - level: info
          marks: <selectFromSequence from="1" to="$i"/>
          code: doenet-i0027
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load: no info at "<selectFromSequence from=\"1\"'
```

```yaml case
name: a count floating point leaves just short of a whole number is that number
doenetML: |
    <p><sequence from="1000" to="1000.3" step="0.1"/></p>
    <p><sequence type="math" from="1000" to="1000.3" step="0.1"/></p>
    <p><sequence from="127+1/3" to="128+1/3" step="1/3"/></p>
    <p><sequence to="1000.3" step="0.1" length="4"/></p>
    <p><sequence from="0.1" to="0.3" step="0.1"/></p>
    <p><sequence from="1" to="(0.1+0.7)*10"/></p>
    <p><sequence type="math" from="1" to="(0.1+0.7)*10"/></p>
expect:
    shows: |
        1000, 1000.1, 1000.2, 1000.3 1000, 1000.1, 1000.2, 1000.3 127.33, 127.67, 128, 128.33
        1000, 1000.1, 1000.2, 1000.3 0.1, 0.2, 0.3 1, 2, 3, 4, 5, 6, 7, 8 1, 2, 3, 4, 5, 6, 7, 8
expectedFailures:
    cells:
        ref: "#3799"
        reason: "from 1000 to 1000.3 by 0.1 has three values, ending at 1000.2"
        fails:
            - "after the load: shows"
```

```yaml case
name: a count not near a whole number is rounded down
doenetML: <p><sequence from="1" to="1.25" step="0.1"/></p><p><sequence from="1000" to="1000.25" step="0.1"/></p><p><sequence from="1" to="3.999999"/></p>
expect: { shows: "1, 1.1, 1.2 1000, 1000.1, 1000.2 1, 2, 3" }
```

```yaml case
name: a count rounded up ends at to, counted from from or back from to
doenetML: |
    <sequence name="a" from="0.2" to="0.5" step="0.1"/>
    <sequence name="b" type="math" from="0.2" to="0.5" step="0.1"/>
    <sequence name="c" to="1.4" step="0.1"/>
    <sequence name="d" type="math" to="1.4" step="0.1"/>
    <sequence name="e" from="0" to="0.3" step="0.1"/>
    <p><number>10^17($a[4]-0.5)</number> <number>10^17($c[5]-1.4)</number> <number>10^17($e[4]-0.3)</number></p>
expect:
    shows: "0.2, 0.3, 0.4, 0.5 0.2, 0.3, 0.4, 0.5 1, 1.1, 1.2, 1.3, 1.4 1, 1.1, 1.2, 1.3, 1.4 0, 0.1, 0.2, 0.3 0 0 0"
    references:
        - { ref: "$a[4]", value: 0.5 }
        - { ref: "$b[4]", value: 0.5 }
        - { ref: "$c[1]", value: 1 }
        - { ref: "$c[5]", value: 1.4 }
        - { ref: "$d[1]", value: 1 }
        - { ref: "$d[5]", value: 1.4 }
expectedFailures:
    cells:
        ref: "#3799"
        reason: "an entry of a math sequence read through a reference has no value, and the last value of from 0 to 0.3 by 0.1 is 0.3 plus round-off, not 0.3"
        fails:
            - "after the load: shows"
            - "after the load: $b[4] is"
            - "after the load: $d[1] is"
            - "after the load: $d[5] is"
```

### CHOICES-2.6: a selection's parameters are in a form the load can check

**Rule.** A parameter is one of:
- a literal;
- a reference CHOICES-2.1 allows whose range is known: another selection, a literal `<number>`, a
  repeat's index or value, a module attribute, an entry of a literal list at an index of these;
- a `<number>`, `<integer>` or `<math>` whose content is in these forms (`<number
  name="m">$a + 2</number>` and `numToSelect="$m"`);
- these combined with `+`, `−`, `×`, `/`, integer division, `min`, `max`, `abs`, `floor`, `ceil`
  and `round`;
- a part that reads nothing from the variant or an iteration, which is its value in any form
  (`$a + 2^3`).

Anything else is an error at the parameter that names the part that isn't analysable, and the
`<number>` it is in, if any. A boolean parameter (`withReplacement`, `coprime`) is a constant, or
one reference to another selection. A parameter that can't keep a selection from being made, such
as `selectWeight`, isn't held to this rule. The list of forms may grow.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a^2+5"/>` | shows `«a»` and an error box; an error at `to="$a^2+5"` that quotes `$a^2` |
| `<selectFromSequence name="a" from="3" to="3" hide/><number name="m">$a + 2</number><selectFromSequence from="1" to="$m" numToSelect="5" sort/>` | shows `5 1, 2, 3, 4, 5`; no error, and an info at the last tag that variants may repeat (CHOICES-2.10) |

**Why.** A selection that can't be analysed can't be proven at load (CHOICES-2.5).

**Related.** CHOICES-2.1, CHOICES-2.5.

**Status.** Holds.

**Cases.**

```yaml case
name: a parameter the load can't analyse is an error at it
doenetML: <selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a^2+5"/>
expect:
    shows: «a» ⟦e0074⟧
    diagnostics:
        - level: error
          marks: to="$a^2+5"
          quotes: [$a^2]
          code: doenet-e0074
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the error marks the whole <selectFromSequence>, and doesn't quote $a^2"
        fails:
            - 'after the load: no error at "to=\"$a^2+5\""'
            - 'after the load: unexpected error cells-choice-domain at "<selectFromSequence from=\"1\"'
```

```yaml case
name: a parameter may read a number holding analysable content
doenetML: <selectFromSequence name="a" from="3" to="3" hide/><number name="m">$a + 2</number><selectFromSequence from="1" to="$m" numToSelect="5" sort/>
expect:
    shows: 5 1, 2, 3, 4, 5
    diagnostics:
        - level: info
          marks: <selectFromSequence from="1" to="$m" numToSelect="5" sort/>
          code: doenet-i0027
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load: no info at "<selectFromSequence from=\"1\"'
```

```yaml case
name: a numToSelect may read references that end at a literal number
variants: [1, 2, 3]
doenetML: |
    <select name="sel" numToSelect="$n">
      <option><math>u</math></option>
      <option><math>v</math></option>
      <option><math>w</math></option>
    </select>
    <setup>
      <number extend="$n3" name="n2"/>
      <math extend="$num1" name="n"/>
      <math name="num1">$n2+$num2</math>
      <math name="num2">$n3+$num3</math>
      <number extend="$num3" name="n3"/>
      <number name="num3">1</number>
    </setup>
    <p><boolean>$sel[1] + $sel[2] + $sel[3] = u + v + w</boolean></p>
expect:
    shows: "«a», «b», «c» true"
    diagnostics:
        - level: info
          marks: |-
              <select name="sel" numToSelect="$n">
                <option><math>u</math></option>
                <option><math>v</math></option>
                <option><math>w</math></option>
              </select>
          code: doenet-i0023
expectedFailures:
    cells:
        ref: "#3222"
        reason: 'no info that some variants may repeat'
        fails:
            - 'after the load (variant 1): no info at "<select name=\"sel\" numToSelect=\"$n\">'
            - 'after the load (variant 2): no info at "<select name=\"sel\" numToSelect=\"$n\">'
            - 'after the load (variant 3): no info at "<select name=\"sel\" numToSelect=\"$n\">'
```

### CHOICES-2.7: selections that read each other form an order, with no cycle

**Rule.** Selections that read each other form an order, and ranges flow forward through it: a
selection another reads is checked and made first, wherever it is written. A cycle among them is
an error at a component on it, and the rest renders (DIAGNOSTICS-2.5).

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="$a" numToSelect="3" sort/><selectFromSequence name="a" from="3" to="3"/>` | shows `1, 2, 3 3`; no error, and an info at the first tag that variants may repeat (CHOICES-2.10) |
| `<selectFromSequence name="a" from="1" to="$b"/><selectFromSequence name="b" from="1" to="$a"/>` | shows two error boxes; an error at `$b` and at `$a`, and an info at the first tag that variants may repeat (CHOICES-2.10) |

**Related.** CHOICES-2.5, DIAGNOSTICS-2.5, NAMES-1.7.

**Status.** Holds.

**Cases.**

```yaml case
name: a selection may read one written after it
doenetML: <selectFromSequence from="1" to="$a" numToSelect="3" sort/><selectFromSequence name="a" from="3" to="3"/>
expect:
    shows: 1, 2, 3 3
    diagnostics:
        - level: info
          marks: <selectFromSequence from="1" to="$a" numToSelect="3" sort/>
          code: doenet-i0027
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load: no info at "<selectFromSequence from=\"1\"'
```

```yaml case
name: selections reading each other in a cycle are an error
doenetML: <selectFromSequence name="a" from="1" to="$b"/><selectFromSequence name="b" from="1" to="$a"/>
expect:
    shows: ⟦e0005⟧ ⟦e0005⟧
    diagnostics:
        - { level: error, marks: $b, code: doenet-e0005 }
        - { level: error, marks: $a, code: doenet-e0005 }
        - level: info
          marks: <selectFromSequence name="a" from="1" to="$b"/>
          code: doenet-i0027
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load: no info at "<selectFromSequence name=\"a\"'
```

### CHOICES-2.8: every option, case and template is checked, picked or not

**Rule.** The errors and warnings of every option of a selection, every case of a
`<conditionalContent>` and every iteration template are reported at load, each at its place,
whichever is picked or shown, in every variant.

**Examples.**
| Written | Result |
|---|---|
| `<select><option><p>$nothing</p></option><option><p>b</p></option></select>` | an error at `$nothing`, in every variant |
| `<select><option><p><math simplify simplify="none">x+x</math></p></option><option><p>b</p></option></select>` | a warning at `simplify="none"`, in every variant |

**Why.** An author who tests one variant must see what another variant would show.

**Related.** DIAGNOSTICS-1.1, DIAGNOSTICS-2.4.

**Status.** Known violations: #2506 (a warning a component decides is reported only once its
content is made).

**Cases.**

```yaml case
name: an error in an option not picked is reported
doenetML: <select><option><p>$nothing</p></option><option><p>b</p></option></select>
variants: [1, 2]
expect:
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
```

```yaml case
name: a warning in an option not picked is reported
doenetML: <select><option><p><math simplify simplify="none">x+x</math></p></option><option><p>b</p></option></select>
variants: [1, 2]
expect:
    diagnostics:
        - { level: warning, marks: simplify="none", code: doenet-w0201 }
```

---

## Conditional content and names in a choice

### CHOICES-1.3: `<conditionalContent>` shows the first case whose condition is true, else the `<else>`

**Rule.** A `<conditionalContent>` shows the content of the first `<case>` whose condition is
true, or of its `<else>` when none is, or nothing. Written with `condition` and no cases, it shows
its children while the condition is true, and nothing otherwise. Which case is shown follows the
condition as it changes.

**Examples.**
| Written | Result |
|---|---|
| `<mathInput name="n" prefill="2"/><conditionalContent><case condition="$n > 1">big</case><case condition="$n > 0">positive</case><else>other</else></conditionalContent>` | shows `[2] big`. Type `1` in `n`: `[1] positive`. Type `-1`: `[-1] other` |
| `<booleanInput name="b"/><conditionalContent condition="$b"><p>shown</p></conditionalContent>` | shows `[false]`. Check `b`: `[true] shown` |

**Related.** CHOICES-1.4, CHOICES-1.8, VALUES-1.2.

**Status.** Holds.

**Cases.**

```yaml case
name: the first case whose condition is true is shown, else the else
doenetML: <mathInput name="n" prefill="2"/><conditionalContent><case condition="$n > 1">big</case><case condition="$n > 0">positive</case><else>other</else></conditionalContent>
expect: { shows: "[2] big" }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] positive" }
    - do: typeMath
      name: n
      value: "-1"
      expect: { shows: "[-1] other" }
```

```yaml case
name: the single-case form shows its children or nothing
doenetML: <booleanInput name="b"/><conditionalContent condition="$b"><p>shown</p></conditionalContent>
expect: { shows: "[false]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] shown" }
```

### CHOICES-1.4: what a reader entered in a case stays with that case, through switches and reloads

**Rule.** A case that is hidden and shown again comes back with what the reader entered in it,
and so does each case after a reload. Its selections are the ones it made (CHOICES-1.1).

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><mathInput name="m"/></case><else><mathInput name="m"/></else></conditionalContent>` | shows `[false] []`. Type `x` in `m`: `[false] [x]`. Check `b`: `[true] []`. Type `y`: `[true] [y]`. Uncheck `b`: `[false] [x]`; after a reload, the same. Check `b`: `[true] [y]` |

**Related.** CHOICES-1.1, SAVING-1.1, SAVING-2.1.

**Status.** Holds.

**Cases.**

```yaml case
name: what was entered in a case comes back with it, and after a reload
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><mathInput name="m"/></case><else><mathInput name="m"/></else></conditionalContent>
expect: { shows: "[false] []" }
steps:
    - do: typeMath
      name: m
      value: x
      expect: { shows: "[false] [x]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] []" }
    - do: typeMath
      name: m
      value: y
      expect: { shows: "[true] [y]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [x]" }
    - do: reload
      expect: { shows: "[false] [x]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [y]" }
```

### CHOICES-1.5: a name inside a choice is visible when every branch declares it, with one type

**Rule.** A name inside a `<conditionalContent>`, or inside a selection that picks one
(CHOICES-1.8), is visible outside it, as a `<group>`'s is: `$x` finds the `x` in the case shown or
the option picked, and `$cc.x` works too. It names something only if every branch declares it,
with one type. "Every branch" is each `<case>` and the `<else>` if there is one, or each option.
- **A branch with no `x`** makes `$x` an error at the reference, decided at load, bare or on a tag.
  With no `<else>`, `x` in every case is enough: while no case is shown, `$x` is a blank.
- **Branches declaring `x` with different types** make `$x` an error at the reference, bare or on
  a tag (REFERENCES-1.2), decided at load. A `<number>` and a `<math>` are one type, the math; a
  `<group>` of one component is that component; a collection's type is "a collection of T", not
  its tag, so a `<repeat>` of maths and a `<select>` of several maths match. So a reference's type,
  and whether a parent takes it as a child, never change with the branch shown.
- **An index after the choice** (`$cc[2]`) reaches into what is shown only if every branch holds at
  most one component, all of one type; otherwise it is an error at the reference, decided at load.
- **The same holds after the name**: a name or index after `$x`, and through an iteration or a copy
  (`$r[1].cc.x`, `$copy.cc.x`).
- **Two branches declaring `x` don't make it ambiguous**, since only one is shown. An `x` beside the
  choice does (NAMES-1.2).
- **A selection that picks several** keeps its names private, as a repeat does: `$s[2].x`, under the
  same every-option, one-type rule.

Branches need not agree on anything else: only a reference that needs one type is checked.

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>$x $cc.x</p>` | shows `[false] 2 2 2`. Check `b`: `[true] 1 1 1` |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text>no</text></else></conditionalContent><p>$x</p>` | shows `[false] no` and an error box; an error at `$x` (today `e0093`: "the `<else>` … has no `x`") |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent><p>$x</p><math extend="$x"/>` | shows `[false] a` and two error boxes; an error at `$x` and at `<math extend="$x"/>` (today `e0094`) |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case></conditionalContent><p>[$x]</p>` | shows `[false] [＿]`. Check `b`: `[true] 1 [1]` |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><number name="x">1</number></case><else><math name="x">y</math></else></conditionalContent><p>$x</p>` | shows `[false] y y`. Check `b`: `[true] 1 1` |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><group name="x"><math>1</math></group></case><else><math name="x">2</math></else></conditionalContent><p>\|$x\|</p>` | shows `[false] 2 \|2\|`. Check `b`: `[true] 1 \|1\|` |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select></else></conditionalContent><p>$x[2]</p>` | shows `[false] 3, 3 3`. Check `b`: `[true] 1, 2 2` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent><p>$cc[1]</p>` | shows `[false] 3` and an error box; an error at `$cc[1]` |
| `<math name="x">3</math><booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>$x</p>` | shows `3 [false] 2` and an error box; an error at `$x` |
| `<select name="s"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p>\|$x\|$s.x\|</p>` | shows `«a» \|«a»\|«a»\|`, in every variant |
| `<select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">1</math></option></select><p>\|$x\|$s[2].x\|</p>` | shows `1, 1 \|` an error box `\|1\|`; an error at `$x` |

**Exceptions.**
- Which names a `<case>` or an option itself can be reached by: an extend of a `case`, `else` or
  `option` is an error (REFERENCES-1.9).
- An index after a choice of what it shows: CHOICES-1.8. A tag made from the choice itself:
  REFERENCES-2.2.

**Why.** Authors think of a `<conditionalContent>` as "this or that content, shown here", so its
names join the page as a group's do. A name whose meaning or type changed with the branch shown
would have no meaning the author can rely on: `<math>$x+1</math>` would become `h i + 1` when a
branch holds a text.

**Related.** CHOICES-1.8, NAMES-1.2, NAMES-1.4, REFERENCES-1.2, TYPES-1.1, DIAGNOSTICS-2.7, LISTS-1.3.

**Status.** Known violations: #2686 (a container reached through a case, `$cc[1].r`), #2851 (a
`<repeat>` of lists compared by tag), #2796 (an index into branches of different shapes).

**Cases.**

```yaml case
name: a name every case declares is visible, bare and through the conditional
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>$x $cc.x</p>
expect: { shows: "[false] 2 2 2" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 1 1" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "names inside a choice are private there: $x is an error (unknown reference)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$x"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error doenet-w0104 at "$x"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a name the else lacks is an error at the reference
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text>no</text></else></conditionalContent><p>$x</p>
expect:
    shows: "[false] no ⟦e0093⟧"
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0093 }
```

```yaml case
name: a name of different types in the cases is an error, bare and on a tag
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent><p>$x</p><math extend="$x"/>
expect:
    shows: "[false] a ⟦e0094⟧ ⟦e0094⟧"
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0094 }
        - { level: error, marks: <math extend="$x"/>, code: doenet-e0094 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "names inside a choice are private there: both are an unknown reference, the tag's marked at $x"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<math extend=\"$x\"/>"'
            - 'after the load: unexpected error doenet-w0104 at "$x"'
```

```yaml case
name: with no else, the name is a blank while no case is shown
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case></conditionalContent><p>[$x]</p>
expect: { shows: "[false] [＿]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1]" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "names inside a choice are private there: $x is an error (unknown reference)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$x"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error doenet-w0104 at "$x"'
```

```yaml case
name: a number in one case and a math in another are one type
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><number name="x">1</number></case><else><math name="x">y</math></else></conditionalContent><p>$x</p>
expect: { shows: "[false] y y" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 1" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "names inside a choice are private there: $x is an error (unknown reference)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$x"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error doenet-w0104 at "$x"'
```

```yaml case
name: a group of one math in one case and a math in another match
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><group name="x"><math>1</math></group></case><else><math name="x">2</math></else></conditionalContent><p>|$x|</p>
expect: { shows: "[false] 2 |2|" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 |1|" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "names inside a choice are private there: $x is an error (unknown reference)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$x"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error doenet-w0104 at "$x"'
```

```yaml case
name: a repeat of maths and a select of several maths are both a collection of maths
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select></else></conditionalContent><p>$x[2]</p>
expect: { shows: "[false] 3, 3 3" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1, 2 2" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "names inside a choice are private there: $x is an error (unknown reference)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$x[2]"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error doenet-w0104 at "$x[2]"'
```

```yaml case
name: an index into cases holding several components is an error
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent><p>$cc[1]</p>
expect:
    shows: "[false] 3 ⟦e0095⟧"
    diagnostics:
        - { level: error, marks: "$cc[1]", code: doenet-e0095 }
```

```yaml case
principle: NAMES-1.2
name: a name beside the conditional makes it ambiguous
doenetML: <math name="x">3</math><booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>$x</p>
expect:
    shows: 3 [false] 2 ⟦e0105⟧
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0105 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "names inside a choice are private there: $x is the x beside it, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$x"'
```

```yaml case
name: a name every option of a one-pick select declares is visible
doenetML: <select name="s"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p>|$x|$s.x|</p>
variants: [1, 2]
expect: { shows: «a» |«a»|«a»| }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "names inside a choice are private there: $x is an error (unknown reference)"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error doenet-w0104 at "$x"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error doenet-w0104 at "$x"'
```

```yaml case
name: names in a select of several stay private
doenetML: <select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">1</math></option></select><p>|$x|$s[2].x|</p>
expect:
    shows: 1, 1 |⟦e0104⟧|1|
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0104 }
```

```yaml case
principle: NAMES-1.3
name: a name nested inside a one-pick select's option is reached through the select, from outside it and from inside the option
variants: [1, 2]
doenetML: |
    <setup><select name="o">
      <option><math name="a"><math name="w">x</math><math>y</math></math><math name="b" simplify><math name="q">z</math> + 2<math extend="$q" name="v"/></math><math extend="$o.w" name="c"/></option>
      <option><math name="a"><math name="w">u</math><math>v</math></math><math name="b" simplify><math name="q">t</math> + 2<math extend="$q" name="v"/></math><math extend="$o.w" name="c"/></option>
    </select></setup>
    <p>|$o.a|$o.b|$o.c|$o.w|$o.v|$o.a.w|$o.b.v|</p>
expect: { shows: "|«w» «y»|3 «t»|«w»|«w»|«t»|«w»|«t»|" }
```

```yaml case
name: a name in a one-pick select is reached from inside the option of a select around it
doenetML: |
    <select>
      <option>
        <p>q,r = <select name="s"><option><text name="q">a</text><text name="r">b</text></option></select></p>
        <p>q2 = $s.q</p>
        <p>r2 = $s.r</p>
      </option>
    </select>
expect: { shows: "q,r = ab q2 = a r2 = b" }
```

```yaml case
principle: [CHOICES-1.8, DIAGNOSTICS-2.7]
name: an index after a one-pick select whose option holds several is an error
doenetML: |
    <select>
      <option>
        <p>q,r = <select name="s"><option><text name="q">a</text><text>b</text></option></select></p>
        <p>q2 = $s[1]</p>
        <p>r2 = $s[2]</p>
      </option>
    </select>
expect:
    shows: "q,r = ab q2 = ⟦e0095⟧ r2 = ⟦e0095⟧"
    diagnostics:
        - { level: error, marks: "$s[1]", code: doenet-e0095 }
        - { level: error, marks: "$s[2]", code: doenet-e0095 }
```

### CHOICES-1.8: a `<conditionalContent>` and a selection that picks one stand for what they show

**Rule.** A `<conditionalContent>`, and a selection written with no `numToSelect` or with
`numToSelect="1"`, is one shown thing: a reference to it is what it shows, and an index after it
reaches into that, as after a `<group>` of one (`$cc[2]` of a shown point `(1,2)` is `2`). Through
a branch holding several components an index is an error at load (CHOICES-1.5); through one
holding none, it names nothing. It is not a collection, and has no `numItems`. A selection made
with `extend` or `copy` of one that picks one, writing no `numToSelect` of its own, picks one too. A selection with any other `numToSelect`, a literal or a
reference, is a collection of its picks (LISTS-1.3). Which of these a tag is comes from what is
written, never from how many things it shows as the document runs.

A selection's options need not agree: a selection between unlike content works, and only a
reference that needs one type is checked (CHOICES-1.5, REFERENCES-2.2). A `<select>`'s `type`
only says how bare text becomes options.

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point></else></conditionalContent><p>$cc[2]</p>` | shows `[false] (3, 4) 4`. Check `b`: `[true] (1, 2) 2` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case></conditionalContent><p>\|$cc[2]\|</p>` | shows `[false] \|＿\|`, with an info at `$cc[2]`. Check `b`: `[true] (1, 2) \|2\|`, and the info goes |
| `<select name="s"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select><p>\|$s[2]\|</p>` | shows `(«a», «b») \|«b»\|`, in every variant |
| `<select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(1,2)</point></option></select><p>\|$s[2]\|</p>` | shows `(1, 2), (1, 2) \|(1, 2)\|` |
| `<select name="s"><option><point>(1,2)</point></option><option><point>(1,2)</point></option></select><select name="t" extend="$s"/><p>\|$t[2]\|</p>` | shows `(1, 2) (1, 2) \|2\|` |
| `<conditionalContent name="cc" condition="true"><math>1</math></conditionalContent><p>$cc.numItems</p>` | shows `1` and an error box; an error at `$cc.numItems` |
| `<select><option><math>x</math></option><option><text>hi</text></option></select>` | shows `«a»`, with no diagnostic, in every variant |
| `<select name="s"><option><math>x</math></option><option><text>hi</text></option></select><math extend="$s"/>` | shows `«a»` and an error box; an error at `<math extend="$s"/>` |

**Related.** CHOICES-1.5, LISTS-1.3, LISTS-2.4, REFERENCES-2.2, VALUES-1.2.

**Status.** Known violations: #2674 (`$cc.numItems` is a warning and a blank).

**Cases.**

```yaml case
name: an index after a conditional reaches into what it shows
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point></else></conditionalContent><p>$cc[2]</p>
expect: { shows: "[false] (3, 4) 4" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] (1, 2) 2" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an index after a <conditionalContent> is an error (cells-not-indexable)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-not-indexable at "$cc[2]"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-not-indexable at "$cc[2]"'
```

```yaml case
name: an index after a conditional showing nothing is a blank
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case></conditionalContent><p>|$cc[2]|</p>
expect:
    shows: "[false] |＿|"
    diagnostics:
        - { level: info, marks: "$cc[2]", code: doenet-w0104 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] (1, 2) |2|" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an index after a <conditionalContent> is an error (cells-not-indexable)"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$cc[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$cc[2]"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-not-indexable at "$cc[2]"'
```

```yaml case
name: an index after a select that picks one reaches into its pick
doenetML: <select name="s"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select><p>|$s[2]|</p>
variants: [1, 2]
expect: { shows: "(«a», «b») |«b»|" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an index after a one-pick select is a blank"
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
```

```yaml case
name: an index after a select of several picks an item
doenetML: <select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(1,2)</point></option></select><p>|$s[2]|</p>
expect: { shows: "(1, 2), (1, 2) |(1, 2)|" }
```

```yaml case
name: an extend of a select that picks one picks one
doenetML: <select name="s"><option><point>(1,2)</point></option><option><point>(1,2)</point></option></select><select name="t" extend="$s"/><p>|$t[2]|</p>
expect: { shows: "(1, 2) (1, 2) |2|" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an extend of a <select> is refused (cells-banned)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<select name=\"t\" extend=\"$s\"/>"'
            - 'after the load: unexpected error cells-not-indexable at "$t[2]"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a conditional has no numItems
doenetML: <conditionalContent name="cc" condition="true"><math>1</math></conditionalContent><p>$cc.numItems</p>
expect:
    shows: 1 ⟦e0106⟧
    diagnostics:
        - { level: error, marks: $cc.numItems, code: doenet-e0106 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning w0104 and a blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$cc.numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$cc.numItems"'
```

```yaml case
name: a select between unlike options works
doenetML: <select><option><math>x</math></option><option><text>hi</text></option></select>
variants: [1, 2]
expect: { shows: «a» }
```

```yaml case
principle: REFERENCES-2.2
name: a tag made from a select of unlike options is an error
doenetML: <select name="s"><option><math>x</math></option><option><text>hi</text></option></select><math extend="$s"/>
variants: [1, 2]
expect:
    shows: «a» ⟦e0066⟧
    diagnostics:
        - { level: error, marks: <math extend="$s"/>, code: doenet-e0066 }
```

---

## Variants

### CHOICES-1.6: the same variant gives the same selections

**Rule.** A document loaded in a variant makes the same selections every time it is loaded in that
variant, on any device.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="1000"/>` | shows `«a»`; loaded again in the same variant, `«a»` |

**Related.** CHOICES-1.1, CHOICES-1.7.

**Status.** Holds.

**Cases.**

```yaml case
name: the same variant gives the same selection
doenetML: <selectFromSequence from="1" to="1000"/>
variants: [1, 2, 3]
expect: { shows: «a» }
steps:
    - do: load
      expect: { shows: «a» }
```

### CHOICES-1.7: adding content that isn't random doesn't change a variant's selections

**Rule.** Adding, removing or changing content that makes no random choice, anywhere in the
document, leaves every selection of every variant as it was.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="1000"/>` | shows `«a»`. Loaded again in the same variant as `<p>new</p><selectFromSequence from="1" to="1000"/>`: `new «a»`; as `<selectFromSequence from="1" to="1000"/><p>new</p>`: `«a» new` |

**Exceptions.** Adding a random component can change every variant's selections (CHOICES-2.11).

**Why.** An author fixes a typo or adds a hint without changing what each student was given.

**Related.** CHOICES-1.6, CHOICES-2.11.

**Status.** Holds.

**Cases.**

```yaml case
name: content that isn't random, added before or after, keeps the selection
doenetML: <selectFromSequence from="1" to="1000"/>
variants: [1, 2, 3]
expect: { shows: «a» }
steps:
    - do: load
      doenetML: <p>new</p><selectFromSequence from="1" to="1000"/>
      expect: { shows: new «a» }
    - do: load
      doenetML: <selectFromSequence from="1" to="1000"/><p>new</p>
      expect: { shows: «a» new }
```

```yaml case
principle: LISTS-2.2
name: a repeat's template, changed, leaves the draws after it
variants: [1, 2, 3]
doenetML: |
    <selectRandomNumbers numToSelect="3" from="1" to="1000"/>
    <repeatForSequence from="1" to="4" indexName="i"><p>$i</p></repeatForSequence>
    <selectRandomNumbers numToSelect="3" from="1" to="1000"/>
expect: { shows: "«a» 1 2 3 4 «b»" }
steps:
    - do: load
      doenetML: |
          <selectRandomNumbers numToSelect="3" from="1" to="1000"/>
          <repeatForSequence from="1" to="4" indexName="i"><number>$i^2</number></repeatForSequence>
          <selectRandomNumbers numToSelect="3" from="1" to="1000"/>
      expect: { shows: "«a» 1, 4, 9, 16 «b»" }
    - do: load
      doenetML: |
          <selectRandomNumbers numToSelect="3" from="1" to="1000"/>
          <repeatForSequence from="1" to="4" indexName="i"><point>($i, 2$i)</point></repeatForSequence>
          <selectRandomNumbers numToSelect="3" from="1" to="1000"/>
      expect: { shows: "«a» (1,2), (2,4), (3,6), (4,8) «b»" }
```

### CHOICES-2.9: a `<variantControl>` that can't be honored is an error at its attribute, and the document still loads

**Rule.** A document's variants are decided before anything else in it, from what its
`<variantControl>` writes. An attribute there that can't be honored is an error at that attribute,
and the document loads with a fallback:
- a reference in `numVariants`, `variantNames`, `variantsToInclude`, `variantsToExclude` or
  `seeds` is ignored;
- an empty `variantsToInclude` is ignored;
- a name written twice in `variantNames` (compared without case) is kept where it is first
  written;
- valid names that exclude every variant include every variant, as when `variantsToInclude`
  names none.

**Examples.**
| Written | Result |
|---|---|
| `<variantControl numVariants="3" variantsToInclude=""/><p>hi</p>` | shows `hi`; an error at `variantsToInclude=""` |
| `<variantControl numVariants="3" variantNames="a b a"/><p>hi</p>` | shows `hi`; an error at `variantNames="a b a"` |
| `<variantControl numVariants="$n"/><number name="n">3</number><p>hi</p>` | shows `3 hi`; an error at `numVariants="$n"`: "references can't be read there" |

**Related.** DIAGNOSTICS-2.5, DIAGNOSTICS-2.8, CHOICES-2.10.

**Status.** Holds.

**Cases.**

```yaml case
name: an empty variantsToInclude is an error at it
doenetML: <variantControl numVariants="3" variantsToInclude=""/><p>hi</p>
expect:
    shows: hi
    diagnostics:
        - { level: error, marks: variantsToInclude="", code: doenet-e0072 }
```

```yaml case
name: a variant name written twice is an error at variantNames
doenetML: <variantControl numVariants="3" variantNames="a b a"/><p>hi</p>
expect:
    shows: hi
    diagnostics:
        - { level: error, marks: variantNames="a b a", code: doenet-e0086 }
```

```yaml case
name: a reference in numVariants is an error at it
doenetML: <variantControl numVariants="$n"/><number name="n">3</number><p>hi</p>
expect:
    shows: 3 hi
    diagnostics:
        - { level: error, marks: numVariants="$n", code: doenet-e0085 }
```

### CHOICES-2.10: unique variants are different combinations of the document's selections

**Rule.** With unique variants (the default), each variant is a different combination of the
document's selections, and the document has as many variants as it has combinations. Variants
named in `variantNames` without `numVariants` take that many combinations, as unique variants do.
A selection whose options or parameters read another selection is counted with it, so that each
variant is still a different combination. Where the combinations can't be counted, variants aren't
claimed to be unique, and naming variants then needs `numVariants`.

A selection whose parameter stops the count (a reference in `to`, `from`, `numToSelect` or
`exclude`, `excludeCombinations`, `selectWeight`, `selectForVariants`) has an info at that
selection, in plain words: some variants may repeat, quoting the parameter, with a link to the
page on unique variants (DIAGNOSTICS-2.1).

**Examples.**
| Written | Result |
|---|---|
| `<variantControl variantNames="apple banana cherry"/><select><option selectForVariants="apple">a</option><option selectForVariants="banana">b</option><option selectForVariants="cherry">c</option></select>` | shows `«v»`, with no error, in every variant; an info at the `<select>` that variants may repeat |

**Related.** CHOICES-1.6, CHOICES-2.9, CHOICES-2.11.

**Status.** Known violations: #2653 (variants named without `numVariants` are an error; a select
whose options depend on another selection claims more variants than it has), #3222 (the info's
wording and link).

**Cases.**

```yaml case
name: variants named without numVariants
doenetML: <variantControl variantNames="apple banana cherry"/><select><option selectForVariants="apple">a</option><option selectForVariants="banana">b</option><option selectForVariants="cherry">c</option></select>
variants: [1, 2, 3]
expect:
    shows: «v»
    diagnostics:
        - level: info
          marks: <select><option selectForVariants="apple">a</option><option selectForVariants="banana">b</option><option selectForVariants="cherry">c</option></select>
          code: doenet-i0025
expectedFailures:
    js:
        ref: "#2653"
        reason: "error e0033 (no options for a fourth variant name)"
        fails:
            - 'after the load (variant 1): unexpected error doenet-e0033 at "<select><option selectForVariants=\"'
            - 'after the load (variant 2): unexpected error doenet-e0033 at "<select><option selectForVariants=\"'
            - 'after the load (variant 3): unexpected error doenet-e0033 at "<select><option selectForVariants=\"'
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<select><option selectForVariants=\"'
            - 'after the load (variant 1): unexpected error doenet-e0033 at "<select><option selectForVariants=\"'
            - 'after the load (variant 2): no info at "<select><option selectForVariants=\"'
            - 'after the load (variant 2): unexpected error doenet-e0033 at "<select><option selectForVariants=\"'
            - 'after the load (variant 3): no info at "<select><option selectForVariants=\"'
            - 'after the load (variant 3): unexpected error doenet-e0033 at "<select><option selectForVariants=\"'
```

### CHOICES-2.11: unique variants are the combinations in a fixed shuffled order, and a section with its own `<variantControl>` is one digit of them

**Rule.** With unique variants, the document's combinations are put in one fixed shuffled order,
and variant n is the n-th of them. A combination is read as a number whose digits are the
document's random components, each with as many values as it has variants. So each unique variant
is equally likely. Adding content that isn't random changes no variant (CHOICES-1.7); adding a
random component changes how many combinations there are, and can change every variant's
selections.

A section, or another sectioning component, decides its own variants only when it has a
`<variantControl>` child. It is then one digit of its parent's number, with as many values as its
own variants. What each of its own variants selects doesn't depend on anything outside it. Which
of its variants a variant of the document gets can change when anything random outside it changes:
a section isn't kept apart from the rest of the document.

**Examples.**
| Written | Result |
|---|---|
| `<section><variantControl numVariants="1"/><p>\|<selectFromSequence from="1" to="1000"/>\|</p></section><selectFromSequence from="1" to="1000"/>` | shows `\|«a»\| «b»`; in variant 2, `\|«a»\| «c»`; in variant 3, `\|«a»\| «d»` |
| `<section><variantControl numVariants="1"/><p>\|<selectFromSequence from="1" to="1000"/>\|</p></section>` | shows `\|«a»\|`. Loaded again in the same variant with `<selectFromSequence from="1" to="1000"/>` written before it: `«b» \|«a»\|` |

**Exceptions.** None.

**Why.** Each student is as likely to get any combination, and a teacher who names or numbers a
section's variants can rely on what each of them is, wherever the section is used.

**Related.** CHOICES-1.6, CHOICES-1.7, CHOICES-2.10.

**Status.** Holds on the JavaScript core. Known violations: #3163 (the cells core ignores
`<variantControl>` and reports one variant; it seeds each selection from the variant and the
selection's stable key, which isn't this scheme).

**Cases.**

```yaml case
name: a section with its own one variant makes the same selection in every document variant
doenetML: <section><variantControl numVariants="1"/><p>|<selectFromSequence from="1" to="1000"/>|</p></section><selectFromSequence from="1" to="1000"/>
expect: { shows: "|«a»| «b»" }
steps:
    - do: load
      variant: 2
      expect: { shows: "|«a»| «c»" }
    - do: load
      variant: 3
      expect: { shows: "|«a»| «d»" }
```

```yaml case
name: adding a random component outside a section with its own variants keeps the section's selection
doenetML: <section><variantControl numVariants="1"/><p>|<selectFromSequence from="1" to="1000"/>|</p></section>
variants: [1, 2, 3]
expect: { shows: "|«a»|" }
steps:
    - do: load
      doenetML: <selectFromSequence from="1" to="1000"/><section><variantControl numVariants="1"/><p>|<selectFromSequence from="1" to="1000"/>|</p></section>
      expect: { shows: «b» |«a»| }
```

---

## Tier 3

- **Which combination each variant number gets** (CHOICES-2.11): the shuffle (Fisher–Yates with
  seed `"0"`) and the order of the digits (`W/utils/variants.ts`, `W/` being
  `packages/doenetml-worker-javascript/src/`), and so the exact value tables in
  `uniqueVariants.test.ts`. The first `numVariants` variants are a random sample of the
  combinations, not spread evenly over each component's values; spreading them evenly is a
  potential enhancement (#3223).
- **A requested or saved variant from another version of the DoenetML.** Its choices are taken as
  given, even if the current DoenetML would not choose them. That is only possible while the
  DoenetML is edited; doenet.org does not let assigned content change.
- **How a selection is kept.** The JavaScript core stores its picks and the values that decided
  them; the cells core derives picks from the seed. Stable ids on shuffled and sorted items keep
  saved state on the right item (SAVING-2.1), but their format (`shuffle.test.ts`, `sort.test.ts`,
  `collect.test.ts`) is incidental.
- **The cells core's ban on a `numToSelect` that is a reference** (its ADR 0009) is a flaw to fix
  (#3012), not a change to DoenetML: CHOICES-2.1 allows a reference to another selection or to
  content that can't change, read once, when the choice is made. The tests of it stay binding.
- **How a case keeps what was entered.** The JavaScript core deletes a hidden case, stashes its
  saved state and applies it again when the case is shown; the format of the stashed keys
  (`conditionalcontent_case_state.test.ts`) is incidental. One test there pins an evaluation-order
  artifact: a copy is still a `<mathInput>` after its source switched to a `<textInput>` case. A
  core in which every branch is built can't reproduce that, and shouldn't.
- **Forms the every-branch rule (CHOICES-1.5) rejects**, and tests that a plain `$x` from outside a
  choice finds nothing: tests of the behavior before CHOICES-1.5, to rewrite against it
  (`conditionalcontent.test.ts`, `select.test.ts`).
- **Tests that state their own behavior is undesired** (`select.test.ts`, encoding #246), and
  **crash regressions** in `conditionalcontent.test.ts`: keep them only as "loads without error"
  checks.
- **Diagnostic codes and texts** of the selection checks (`e0070`, `e0073`, `e0074` and the rest).

## Coverage gaps

- A selection or `<shuffle>` inside a case, and nested choices: a case inside a case, or a case
  inside a repeat inside a case.
- Attributes on a copy of a choice (`condition`, `numToSelect`).
- The extend warnings for `<selectFromSequence>` and `<conditionalContent>`.
- Samplers and `resample()`: no case draws again, since a case can't state that two draws differ.
