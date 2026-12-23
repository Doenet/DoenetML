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

A sampler is not a selection. It draws again when what it reads changes and when it is
resampled, so it may read what the reader changes. With `variantDeterminesSeed` it draws from the
variant, so two loads in the same variant draw the same. Without it, different readers who get the
same variant get different samples: two fresh loads in the same variant, with no saved state, draw
differently. Either way, once its state is saved, a reload restores every draw. Selections always
choose from the variant.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="s" from="1" to="1000"/><p>\|$s\|<selectFromSequence extend="$s"/>\|<selectFromSequence copyWithState="$s"/>\|</p>` | shows `«a» \|«a»\|«a»\|«a»\|`, in every variant; after a reload, the same |
| `<mathInput name="mi" prefill="x"/><select><option><p>a $mi</p></option><option><p>b $mi</p></option></select>` | shows `[x] «o» x`, `«o»` the option's letter. Type `y` in `mi`: `[y] «o» y` |
| `<booleanInput name="b"/><conditionalContent condition="$b"><selectFromSequence from="1" to="1000"/></conditionalContent>` | shows `[false]`. Check `b`: `[true] «a»`. Uncheck it and check it again: `[true] «a»`; after a reload, the same |
| `<sampleRandomNumbers from="1" to="1000" type="discreteUniform"/>` | shows `«a»`; after a reload, the same |
| `<p><sampleRandomNumbers numSamples="5"/></p><p><sampleRandomNumbers numSamples="5" variantDeterminesSeed/></p>` | shows `«a» «b»`; loaded again in the same variant, with nothing saved: other draws in the first, `«b»` in the second; after a reload, the same as before it |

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
        reason: 'an extend of a <select> is refused (cells-banned), and so is an extend of a <p> holding one (cells-uncopyable-type: rebuilt, it would draw again, #3839)'
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - "after the load (variant 3): shows"
            - 'unexpected error cells-banned at "<select extend=\"$a\" name=\"a2\"/>"'
            - 'unexpected error cells-banned at "<select extend=\"$b\" name=\"b2\"/>"'
            - 'unexpected error cells-banned at "<select extend=\"$a2\"/>"'
            - 'unexpected error cells-banned at "<select extend=\"$b2\"/>"'
            - 'unexpected error cells-uncopyable-type at "<p extend=\"$p1\" name=\"p2\"/>"'
            - 'unexpected error cells-boxed-referent at "<p extend=\"$p2\"/>"'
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
        reason: "a repeat with a select or a sampler in its iterations, extended or referenced bare, is refused (cells-unsupported): rebuilt, it would draw again (ADR 0128)"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - 'after the load: unexpected error cells-unsupported at "<p extend=\"$p1\"/>'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<p extend=\"$p1\"/>'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<p extend=\"$p1\"/>'
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "<p extend=\"$p1\"/>'
```

```yaml case
principle: CHOICES-2.3
name: a reference to a repeat of selects, and an extend of what holds it, show the same picks as the iterations come and go
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><sequence length="$n" name="s"/></setup>
    <p><repeat name="r" for="$s">|<select type="number">1 2 3 4 5 6 7 8 9 10 11 12</select></repeat></p>
    <p name="p2">$r</p>
    <p extend="$p2"/>
expect: { shows: "[1] |«a» |«a» |«a»" }
steps:
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b» |«a», |«b» |«a», |«b»" } }
expectedFailures:
    cells:
        ref: "#3015"
        reason: "a repeat with a select or a sampler in its iterations, extended or referenced bare, is refused (cells-unsupported): rebuilt, it would draw again (ADR 0128); an extend of an extend of what holds it is cells-uncopyable-type"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-unsupported at "$r"'
            - 'after the load: unexpected error cells-uncopyable-type at "<p extend=\"$p2\"/>"'
            - 'after step 1 (typeMath): shows'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "$r"'
            - 'after step 1 (typeMath): unexpected error cells-uncopyable-type at "<p extend=\"$p2\"/>"'
            - 'after step 2 (typeMath): shows'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "$r"'
            - 'after step 2 (typeMath): unexpected error cells-uncopyable-type at "<p extend=\"$p2\"/>"'
            - 'after step 3 (typeMath): shows'
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "$r"'
            - 'after step 3 (typeMath): unexpected error cells-uncopyable-type at "<p extend=\"$p2\"/>"'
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

```yaml case
name: without variantDeterminesSeed a fresh load in the same variant draws again, with it the same, and a reload restores both (five draws from a continuous range each, so a repeat by chance is negligible)
doenetML: |
    <p name="p"><sampleRandomNumbers numSamples="5"/></p>
    <p name="q"><sampleRandomNumbers numSamples="5" variantDeterminesSeed/></p>
expect:
    showsOf:
        - { name: p, shows: "«a»" }
        - { name: q, shows: "«b»" }
steps:
    - do: load
      expect:
          showsOf:
              - { name: p, shows: "«≠a»" }
              - { name: p, shows: "«c»" }
              - { name: q, shows: "«b»" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "«c»" }
              - { name: q, shows: "«b»" }
expectedFailures:
    cells:
        ref: "#3931"
        reason: "a sampler without variantDeterminesSeed draws from the variant: a fresh load draws the same"
        fails:
            - "after step 1 (load): p shows"
```

```yaml case
name: a sampler draws again from what its parameters read now
doenetML: |
    <mathInput name="ni" prefill="10"/>
    <mathInput name="e" prefill="2"/>
    <p><sampleRandomNumbers name="a" type="normalMixture" means="0 $ni" standardDeviations="0" numSamples="3"/></p>
    <p><sampleRandomNumbers name="b" type="discreteUniform" from="1" to="2" exclude="$e" numSamples="3"/></p>
    <p><boolean>($a[1] = 0 or $a[1] = $ni) and ($a[2] = 0 or $a[2] = $ni) and ($a[3] = 0 or $a[3] = $ni)</boolean></p>
    <p>|$a.means|</p>
expect:
    shows: "[10] [2] «a» 1, 1, 1 true |0, 10|"
    references:
        - { ref: $a.mean, value: 5 }
        - { ref: $b.mean, value: 1 }
steps:
    - do: typeMath
      name: ni
      value: "100"
      expect:
          shows: "[100] [2] «c» 1, 1, 1 true |0, 100|"
          references:
              - { ref: $a.mean, value: 50 }
              - { ref: $a.variance, value: 2500 }
    - do: typeMath
      name: e
      value: "1"
      expect:
          shows: "[100] [1] «e» 2, 2, 2 true |0, 100|"
          references:
              - { ref: $b.mean, value: 2 }
              - { ref: $b.variance, value: 0 }
expectedFailures:
    cells:
        ref: "#3915"
        reason: "a sampleRandomNumbers has no means property: the reference is an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a.means"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$a.means"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$a.means"'
```

```yaml case
name: a sampler's distribution follows a parameter read from an input
doenetML: |
    <mathInput name="m" prefill="1"/>
    <mathInput name="n" prefill="10"/>
    <p><sampleRandomNumbers name="a" type="logNormal" logMean="$m" logStandardDeviation="0" numSamples="2"/></p>
    <p><sampleRandomNumbers name="b" type="binomial" numTrials="$n" probability="0.5" numSamples="2"/></p>
    <p><boolean>round($b[1]) = $b[1] and $b[1] >= 0 and $b[1] <= $n and round($b[2]) = $b[2] and $b[2] >= 0 and $b[2] <= $n</boolean></p>
expect:
    shows: "[1] [10] 2.72, 2.72 «b» true"
    references:
        - { ref: $a.logMean, value: 1 }
        - { ref: $b.mean, value: 5 }
steps:
    - do: typeMath
      name: m
      value: "4"
      expect:
          shows: "[4] [10] 54.6, 54.6 «c» true"
          references:
              - { ref: $a.logMean, value: 4 }
              - { ref: $a.mean, value: 54.598150033144236 }
    - do: typeMath
      name: n
      value: "40"
      expect:
          shows: "[4] [40] 54.6, 54.6 «d» true"
          references:
              - { ref: $b.numTrials, value: 40 }
              - { ref: $b.mean, value: 20 }
```

```yaml case
name: a sampler draws again when what it reads changes, and a reload keeps the draws
doenetML: |
    <mathInput name="n" prefill="2"/><mathInput name="m" prefill="10"/>
    <p>|<sampleRandomNumbers name="s" to="$m" numSamples="$n"/>|</p>
    <p>$s.numItems <boolean><min>$s</min> >= 0 and <max>$s</max> < $m</boolean></p>
expect: { shows: "[2] [10] |«a»| 2 true" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] [10] |«b»| 3 true" }
    - do: typeMath
      name: m
      value: "0.01"
      expect: { shows: "[3] [0.01] |«c»| 3 true" }
    - do: reload
      expect: { shows: "[3] [0.01] |«c»| 3 true" }
expectedFailures:
    cells:
        ref: "#3011"
        reason: "a numSamples from a reference is refused: an error box in place of the sampler"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-banned at "<sampleRandomNumbers name=\"s\"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-banned at "<sampleRandomNumbers name=\"s\"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-banned at "<sampleRandomNumbers name=\"s\"'
            - "after step 3 (reload): shows"
            - 'after step 3 (reload): unexpected error cells-banned at "<sampleRandomNumbers name=\"s\"'
```

```yaml case
principle: SAVING-2.1
name: a reload brings back a sampler's draws in every variant
doenetML: <p>|<sampleRandomNumbers numSamples="3"/>|</p><p>|<sampleRandomNumbers type="poisson" mean="4" numSamples="3"/>|</p>
variants: [1, 2, 3]
expect: { shows: "|«a»| |«b»|" }
steps:
    - do: reload
      expect: { shows: "|«a»| |«b»|" }
```

```yaml case
name: extends of a selection, of an extend and of a paragraph holding it show the same picks
doenetML: |
    <p name="p1"><selectFromSequence name="a" from="1" to="100"/> <selectFromSequence name="b" type="letters" from="a" to="z" numToSelect="2"/></p>
    <p><selectFromSequence extend="$a" name="a2"/> <selectFromSequence extend="$a2"/> $b</p>
    <p extend="$p1" name="p2"/>
    <p extend="$p2"/>
variants: [1, 2]
expect: { shows: "«a» «b» «a» «a» «b» «a» «b» «a» «b»" }
```

```yaml case
name: a resampled sampler draws again, and a reload brings back the new draws (five draws from a continuous range, so a repeat by chance is negligible)
doenetML: |
    <p name="p"><sampleRandomNumbers name="r" numSamples="5" from="0" to="1"/></p>
    <callAction name="again" target="$r" actionName="resample"><label>Resample</label></callAction>
expect:
    showsOf:
        - { name: p, shows: "«a»" }
steps:
    - do: click
      name: again
      expect:
          showsOf:
              - { name: p, shows: "«≠a»" }
              - { name: p, shows: "«b»" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "«b»" }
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
        reason: "the error is cells-choice-not-constant at the selection, not at the attribute that reads the sampler"
        fails:
            - 'after the load: no error at "to=\"$r\"" quoting ["$r"]'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectFromSequence from=\"1\" to=\"$r\"/>"'
```

```yaml case
name: a selectRandomNumbers can't read an input, in any parameter
doenetML: |
    <mathInput name="m" prefill="10"/>
    <mathInput name="sd" prefill="0.5"/>
    <p><selectRandomNumbers type="gaussian" mean="$m" numToSelect="2"/></p>
    <p><selectRandomNumbers type="gaussian" standardDeviation="$sd" numToSelect="2"/></p>
    <p><selectRandomNumbers type="poisson" mean="$m" numToSelect="2"/></p>
    <p><selectRandomNumbers type="normalMixture" means="0 $m" standardDeviations="0 $m" weights="1 $m" numToSelect="2"/></p>
    <p><selectRandomNumbers type="discreteUniform" from="1" to="5" exclude="$m" numToSelect="2"/></p>
    <p><selectRandomNumbers type="binomial" numTrials="$m" probability="0.5" numToSelect="2"/></p>
    <p><selectRandomNumbers type="logNormal" logMean="$m" logStandardDeviation="$sd" numToSelect="2"/></p>
expect:
    shows: "[10] [0.5] ⟦e0070⟧ ⟦e0070⟧ ⟦e0070⟧ ⟦e0070⟧ ⟦e0070⟧ ⟦e0070⟧ ⟦e0070⟧"
    diagnostics:
        - { level: error, marks: mean="$m", code: doenet-e0070 }
        - { level: error, marks: standardDeviation="$sd", code: doenet-e0070 }
        - { level: error, marks: mean="$m", code: doenet-e0070 }
        - { level: error, marks: means="0 $m", code: doenet-e0070 }
        - { level: error, marks: standardDeviations="0 $m", code: doenet-e0070 }
        - { level: error, marks: weights="1 $m", code: doenet-e0070 }
        - { level: error, marks: exclude="$m", code: doenet-e0070 }
        - { level: error, marks: numTrials="$m", code: doenet-e0070 }
        - { level: error, marks: logMean="$m", code: doenet-e0070 }
        - { level: error, marks: logStandardDeviation="$sd", code: doenet-e0070 }
expectedFailures:
    js:
        ref: "#3919"
        reason: "only the first parameter that reads an input is an error"
        fails:
            - 'after the load: no error at "standardDeviations=\"0 $m\""'
            - 'after the load: no error at "weights=\"1 $m\""'
            - 'after the load: no error at "logStandardDeviation=\"$sd\""'
    cells:
        ref: "#3075"
        reason: "the error marks the whole <selectRandomNumbers>, not the parameter"
        fails:
            - 'after the load: no error at "mean=\"$m\""'
            - 'after the load: no error at "standardDeviation=\"$sd\""'
            - 'after the load: no error at "means=\"0 $m\""'
            - 'after the load: no error at "standardDeviations=\"0 $m\""'
            - 'after the load: no error at "weights=\"1 $m\""'
            - 'after the load: no error at "exclude=\"$m\""'
            - 'after the load: no error at "numTrials=\"$m\""'
            - 'after the load: no error at "logMean=\"$m\""'
            - 'after the load: no error at "logStandardDeviation=\"$sd\""'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectRandomNumbers type=\"gaussian\"'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectRandomNumbers type=\"poisson\"'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectRandomNumbers type=\"normalMixture\"'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectRandomNumbers type=\"discreteUniform\"'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectRandomNumbers type=\"binomial\"'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectRandomNumbers type=\"logNormal\"'
```

```yaml case
name: the to of a selectRandomNumbers from an input is an error at to
doenetML: <mathInput prefill="10" name="m"/><p><selectRandomNumbers to="$m"/></p>
expect:
    shows: "[10] ⟦e0070⟧"
    diagnostics:
        - { level: error, marks: to="$m", code: doenet-e0070 }
expectedFailures:
    cells:
        ref: "#3075"
        reason: "the error marks the whole <selectRandomNumbers>, not to=\"$m\""
        fails:
            - 'after the load: no error at "to=\"$m\""'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectRandomNumbers to=\"$m\"/>"'
```

```yaml case
name: the numToSelect of a selectRandomNumbers from an input is an error at numToSelect
doenetML: <mathInput prefill="2" name="n"/><p><selectRandomNumbers numToSelect="$n"/></p>
expect:
    shows: "[2] ⟦e0070⟧"
    diagnostics:
        - { level: error, marks: numToSelect="$n", code: doenet-e0070 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the error marks the whole <selectRandomNumbers>, not numToSelect=\"$n\""
        fails:
            - 'after the load: no error at "numToSelect=\"$n\""'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectRandomNumbers numToSelect=\"$n\"/>'
```

```yaml case
name: a selection's numToSelect may read another selection
doenetML: |
    <variantControl uniqueVariants="false"/>
    <selectFromSequence name="n" from="1" to="3"/>
    <p><selectFromSequence name="s" from="1" to="10" numToSelect="$n"/></p>
    <p><boolean>$s.numItems = $n</boolean></p>
variants: [1, 2, 3]
expect: { shows: "«n» «s» true" }
```

```yaml case
name: each parameter of a selection that reads an input is an error, at that parameter
doenetML: |
    <variantControl uniqueVariants="false"/>
    <mathInput name="n" prefill="2"/><mathInput name="m" prefill="3"/>
    <p>a<selectFromSequence withReplacement length="$m" numToSelect="$n"/>b</p>
    <p>c<selectPrimeNumbers to="$m" numToSelect="$n"/>d</p>
expect:
    shows: "[2] [3] a⟦e0070⟧b c⟦e0070⟧d"
    diagnostics:
        - { level: error, marks: length="$m", code: doenet-e0070 }
        - { level: error, marks: numToSelect="$n", code: doenet-e0070 }
        - { level: error, marks: to="$m", code: doenet-e0070 }
        - { level: error, marks: numToSelect="$n", code: doenet-e0070 }
expectedFailures:
    js:
        ref: "#3919"
        reason: "an error at length and at to, none at numToSelect"
        fails:
            - 'after the load: no error at "numToSelect=\"$n\""'
    cells:
        ref: "#3896"
        reason: "one error per selection, at the whole tag; a length with no to that is no number is unsupported"
        fails:
            - 'after the load: no error at "length=\"$m\""'
            - 'after the load: no error at "numToSelect=\"$n\""'
            - 'after the load: no error at "to=\"$m\""'
            - 'after the load: unexpected error cells-unsupported at "<selectFromSequence withReplacement length=\"$m\" numToSelect=\"$n\"/>"'
            - 'after the load: unexpected error cells-choice-not-constant at "<selectPrimeNumbers to=\"$m\" numToSelect=\"$n\"/>'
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
principle: CHOICES-1.1
name: a selectRandomNumbers in an iteration keeps its values when the iteration is removed and made again
doenetML: |
    <mathInput name="n" prefill="0"/>
    <p name="p1"><repeatForSequence name="r" to="$n">|<selectRandomNumbers/></repeatForSequence></p>
    <p>$r</p>
expect: { shows: "[0]" }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b» |«a», |«b»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: reload, expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
```

```yaml case
principle: CHOICES-1.1
name: a sampler in an iteration that reads nothing keeps its draw when the iteration is removed and made again
doenetML: |
    <mathInput name="n" prefill="0"/>
    <p name="p1"><repeatForSequence name="r" to="$n">|<sampleRandomNumbers/></repeatForSequence></p>
    <p>$r</p>
expect: { shows: "[0]" }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b» |«a», |«b»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: reload, expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
```

```yaml case
principle: CHOICES-1.1
name: a selectRandomNumbers and a sampler in an iteration of a repeat over a sequence keep their values when the iteration is removed and made again
doenetML: |
    <mathInput name="n" prefill="0"/>
    <setup><sequence name="seq" length="$n"/></setup>
    <p><repeat name="r" for="$seq">|<selectRandomNumbers/>/<sampleRandomNumbers/></repeat></p>
    <p>$r</p>
expect: { shows: "[0]" }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a»/«x» |«a»/«x»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a»/«x» |«a»/«x»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z»" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a»/«x», |«b»/«y» |«a»/«x», |«b»/«y»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z»" } }
    - { do: reload, expect: { shows: "[3] |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z»" } }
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
| `<selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/>` | shows an error box; an error at the tag, in every variant, and no info that variants may repeat: the error says enough (CHOICES-2.10) |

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
expectedFailures:
    js:
        ref: "#3888"
        reason: "an info that variants may repeat, on a selection in error"
        fails:
            - 'after the load (variant 1): unexpected info doenet-i0026'
            - 'after the load (variant 2): unexpected info doenet-i0026'
```

```yaml case
principle: CHOICES-2.5
name: prime numbers whose combinations leave none are an error at load
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p>a<selectPrimeNumbers numToSelect="3" to="5" excludeCombinations="(2 _ _) (_ 2 _) (_ _ 2)"/>b</p>
variants: [1, 2]
expect:
    shows: "a⟦e0051⟧b"
    diagnostics:
        - level: error
          marks: <selectPrimeNumbers numToSelect="3" to="5" excludeCombinations="(2 _ _) (_ 2 _) (_ _ 2)"/>
          code: doenet-e0051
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
name: a selectRandomNumbers whose parameters describe no distribution is an error at the attribute, and its picks are blanks
doenetML: |
    <p><selectRandomNumbers name="a" type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4" numToSelect="3"/></p>
    <p><selectRandomNumbers name="b" type="discreteUniform" from="5" to="-3" numToSelect="3"/></p>
    <p>|$a.mean|$b.variance|</p>
variants: [1, 2]
expect:
    shows: "＿, ＿, ＿ ⟦⟧ ＿, ＿, ＿ ⟦⟧ |＿|＿|"
    diagnostics:
        - { level: error, marks: numSuccesses="11" }
        - { level: error, marks: to="-3" }
expectedFailures:
    js:
        ref: "#3918, #3938"
        reason: "the errors mark the tags; a's picks and mean show NaN, b shows only its box, and b's variance is -0.0833"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "numSuccesses=\"11\""'
            - 'after the load (variant 1): no error at "to=\"-3\""'
            - 'after the load (variant 1): unexpected error doenet-w0127 at "<selectRandomNumbers name=\"a\"'
            - 'after the load (variant 1): unexpected error doenet-e0036 at "<selectRandomNumbers name=\"b\"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "numSuccesses=\"11\""'
            - 'after the load (variant 2): no error at "to=\"-3\""'
            - 'after the load (variant 2): unexpected error doenet-w0127 at "<selectRandomNumbers name=\"a\"'
            - 'after the load (variant 2): unexpected error doenet-e0036 at "<selectRandomNumbers name=\"b\"'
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
```

```yaml case
name: a count not near a whole number is rounded down
doenetML: |
    <p><sequence from="1" to="1.25" step="0.1"/></p><p><sequence from="1000" to="1000.25" step="0.1"/></p><p><sequence from="1" to="3.999999"/></p>
    <p><sequence from="0" to="0.9999999999" step="1"/></p><p><sequence name="k" to="2.9999999999"/></p>
expect:
    shows: "1, 1.1, 1.2 1000, 1000.1, 1000.2 1, 2, 3 0 2, 3"
    references:
        - { ref: "$k[1]", value: 1.9999999999 }
        - { ref: "$k[2]", value: 2.9999999999 }
```

```yaml case
name: with large parameters, a count is rounded up only within their floating point, and ends at to
doenetML: |
    <p><sequence from="1" to="2000000000" step="1000000000"/></p>
    <sequence name="h" from="1" to="1000000000" step="1000000" hide/>
    <sequence name="f" to="1000+0.3" step="0.1" hide/>
    <p><number>$h[1000]</number> |$h[1001]| <number>10^14($f[9994]-1000.3)</number> |$f[9995]|</p>
expect:
    shows: "1, 1000000001 999000001 |＿| 0 |＿|"
    references:
        - { ref: $h.numItems, value: 1000 }
        - { ref: $f.numItems, value: 9994 }
        - { ref: "$f[1]", value: 1 }
expectedFailures:
    cells:
        ref: "#4348"
        reason: "a sequence of a few hundred values or more stops the core"
        fails:
            - "after the load: shows"
            - "after the load: $f.numItems is [null], expected 9994"
            - 'after the load: unexpected error cells-bad-index at "$h[1001]"'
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
    <p><sequence name="g" from="1000.3" to="1000" step="-0.1"/></p>
    <p><number>10^14($g[4]-1000)</number></p>
expect:
    shows: "0.2, 0.3, 0.4, 0.5 0.2, 0.3, 0.4, 0.5 1, 1.1, 1.2, 1.3, 1.4 1, 1.1, 1.2, 1.3, 1.4 0, 0.1, 0.2, 0.3 0 0 0 1000.3, 1000.2, 1000.1, 1000 0"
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
        reason: "the last value of from 0 to 0.3 by 0.1 is 0.3 plus round-off, not 0.3"
        fails:
            - "after the load: shows"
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
principle: CHOICES-2.10
name: an exclude may read a literal number, and the selection has an info that variants may repeat
doenetML: <number name="e">2</number><p><selectFromSequence name="s" from="1" to="3" exclude="$e"/> <boolean>$s = 1 or $s = 3</boolean></p>
variants: [1, 2, 3]
expect:
    shows: "2 «s» true"
    diagnostics:
        - level: info
          marks: <selectFromSequence name="s" from="1" to="3" exclude="$e"/>
          code: doenet-i0034
expectedFailures:
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<selectFromSequence name=\"s\"'
            - 'after the load (variant 2): no info at "<selectFromSequence name=\"s\"'
            - 'after the load (variant 3): no info at "<selectFromSequence name=\"s\"'
```

```yaml case
principle: CHOICES-2.7
name: a numToSelect may read a chain of numbers and maths written after the selection
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectPrimeNumbers numToSelect="$n" withReplacement name="s" from="1020" to="1050" exclude="1031 1049"/></p>
    <setup><number extend="$n3" name="n2"/><math extend="$num1" name="n"/><math name="num1">$n2+$num2+2</math><math name="num2">$n3+$num3</math><number extend="$num3" name="n3"/><number name="num3">1</number></setup>
    <p>$s.numItems</p>
variants: [1, 2]
expect: { shows: "«s» 5" }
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

```yaml case
principle: PLACEMENT-1.1
name: conditionals in a paragraph show the one whose condition holds, in its place
doenetML: |
    <mathInput name="n" />
    <p>You typed
      <conditionalContent condition="$n > 0">a positive number.</conditionalContent>
      <conditionalContent condition="$n < 0">a negative number.</conditionalContent>
      <conditionalContent condition="$n = 0">zero.</conditionalContent>
      <conditionalContent condition="not ($n > 0 or $n < 0 or $n = 0)">something else.</conditionalContent>
    </p>
expect: { shows: "[] You typed something else." }
steps:
    - do: typeMath
      name: n
      value: "10"
      expect: { shows: "[10] You typed a positive number." }
    - do: typeMath
      name: n
      value: "-5/9"
      expect: { shows: "[-5/9] You typed a negative number." }
    - do: typeMath
      name: n
      value: "5-5"
      expect: { shows: "[5-5] You typed zero." }
    - do: typeMath
      name: n
      value: x
      expect: { shows: "[x] You typed something else." }
```

```yaml case
name: a condition written with XML entities reads as with < and >
doenetML: |
    <mathInput name="n" />
    <p>You typed
      <conditionalContent condition="$n &gt; 0">a positive number.</conditionalContent>
      <conditionalContent condition="$n &lt; 0">a negative number.</conditionalContent>
      <conditionalContent condition="$n = 0">zero.</conditionalContent>
      <conditionalContent condition="not ($n &gt; 0 or $n &lt; 0 or $n = 0)">something else.</conditionalContent>
    </p>
expect: { shows: "[] You typed something else." }
steps:
    - do: typeMath
      name: n
      value: "10"
      expect: { shows: "[10] You typed a positive number." }
    - do: typeMath
      name: n
      value: "-5/9"
      expect: { shows: "[-5/9] You typed a negative number." }
    - do: typeMath
      name: n
      value: "5-5"
      expect: { shows: "[5-5] You typed zero." }
    - do: typeMath
      name: n
      value: x
      expect: { shows: "[x] You typed something else." }
```

```yaml case
name: conditionals of paragraphs in sections show the one whose condition holds
doenetML: |
    <mathInput name="n" />
    <section><conditionalContent condition="$n > 0"><p>You typed a positive number.</p></conditionalContent></section>
    <section><conditionalContent condition="$n < 0"><p>You typed a negative number.</p></conditionalContent></section>
    <section><conditionalContent condition="$n = 0"><p>You typed zero.</p></conditionalContent></section>
    <section><conditionalContent condition="not ($n > 0 or $n < 0 or $n = 0)"><p>You typed something else.</p></conditionalContent></section>
expect: { shows: "[] You typed something else." }
steps:
    - do: typeMath
      name: n
      value: "10"
      expect: { shows: "[10] You typed a positive number." }
    - do: typeMath
      name: n
      value: "-5/9"
      expect: { shows: "[-5/9] You typed a negative number." }
    - do: typeMath
      name: n
      value: "5-5"
      expect: { shows: "[5-5] You typed zero." }
    - do: typeMath
      name: n
      value: x
      expect: { shows: "[x] You typed something else." }
```

```yaml case
principle: PLACEMENT-1.1
name: the text and references a conditional shows keep the spaces between them
doenetML: |
    <setup><text name="animal">fox</text><text name="verb">jumps</text></setup>
    <booleanInput name="b" />
    <p name="p">[<conditionalContent condition="$b">The $animal $verb.</conditionalContent>]</p>
expect:
    shows: "[false] []"
    references:
        - { ref: $p.text, value: "[]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] [The fox jumps.]"
          references:
              - { ref: $p.text, value: "[The fox jumps.]" }
expectedFailures:
    cells:
        ref: "#3837"
        reason: "a <p> has no text property"
        fails:
            - "after the load: $p.text is"
            - "after step 1 (setBoolean): $p.text is"
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"p\">[<conditionalContent condition=\"$b\">The $animal $verb.</conditionalContent>]</p>"'
            - 'after step 1 (setBoolean): unexpected warning cells-unsupported at "<p name=\"p\">[<conditionalContent condition=\"$b\">The $animal $verb.</conditionalContent>]</p>"'
```

```yaml case
principle: PLACEMENT-1.1
name: a paragraph's text follows the case shown, from a case with text to an else without
doenetML: |
    <mathInput name="n" />
    <p name="p"><conditionalContent>
      <case condition="$n > 0"><text>dog</text> mouse <text>cat</text></case>
      <else><text>bird</text><text>fish</text></else>
    </conditionalContent></p>
    <p>[$p.text]</p>
expect:
    shows: "[] birdfish [birdfish]"
    references:
        - { ref: $p.text, value: birdfish }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] dog mouse cat [dog mouse cat]"
          references:
              - { ref: $p.text, value: dog mouse cat }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] birdfish [birdfish]"
          references:
              - { ref: $p.text, value: birdfish }
expectedFailures:
    cells:
        ref: "#3837"
        reason: "a <p>'s text through a conditional is not known before a build: a warning, and no text"
        fails:
            - "after the load: shows"
            - "after the load: $p.text is"
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): $p.text is"
            - "after step 2 (typeMath): shows"
            - "after step 2 (typeMath): $p.text is"
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"p\"><conditionalContent>\n  <case condition=\"$n >'
            - 'after step 1 (typeMath): unexpected warning cells-unsupported at "<p name=\"p\"><conditionalContent>\n  <case condition=\"$n >'
            - 'after step 2 (typeMath): unexpected warning cells-unsupported at "<p name=\"p\"><conditionalContent>\n  <case condition=\"$n >'
```

```yaml case
name: a group holding a conditional, shown again inside another conditional, follows it
doenetML: |
    <booleanInput name="hide" />
    <p><group name="g">Hidden: $hide. Greeting: <conditionalContent condition="not $hide">Hello!</conditionalContent></group></p>
    <booleanInput name="showCopy" />
    <p><conditionalContent condition="$showCopy">$g</conditionalContent></p>
expect: { shows: "[false] Hidden: false. Greeting: Hello! [false]" }
steps:
    - do: setBoolean
      name: hide
      value: true
      expect: { shows: "[true] Hidden: true. Greeting: [false]" }
    - do: setBoolean
      name: showCopy
      value: true
      expect: { shows: "[true] Hidden: true. Greeting: [true] Hidden: true. Greeting:" }
    - do: setBoolean
      name: hide
      value: false
      expect:
          {
              shows: "[false] Hidden: false. Greeting: Hello! [true] Hidden: false. Greeting: Hello!",
          }
```

```yaml case
name: named content in the single-case form and in cases shows by the conditions
doenetML: |
    <mathInput name="n" />
    <conditionalContent condition="$n > 0">
      <p name="p1">We have a <text name="winner1">first winner</text>!</p>
    </conditionalContent>
    <conditionalContent>
      <case condition="$n > 0 and $n <= 1"><p name="p2">Just emphasizing that we have that <text name="winner1b">first winner</text>!</p></case>
      <case condition="$n > 1 and $n <= 2"><p name="p3">We have a <text name="winner2">second winner</text>!</p></case>
      <case condition="$n > 2"><p name="p4">We have a <text name="winner3">third winner</text>!</p></case>
      <else><p name="p5">We have <text name="winner0">no winner</text>.</p></else>
    </conditionalContent>
expect: { shows: "[] We have no winner." }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          {
              shows: "[1] We have a first winner! Just emphasizing that we have that first winner!",
          }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] We have a first winner! We have a second winner!" }
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] We have a first winner! We have a third winner!" }
    - do: typeMath
      name: n
      value: x
      expect: { shows: "[x] We have no winner." }
```

```yaml case
name: an else holding an action aimed at the condition's input shows again when its case is left
doenetML: |
    <booleanInput name="bi" />
    <p><conditionalContent>
        <case condition="$bi">A</case>
        <else>B<updateValue target="$bi" newValue="true" type="boolean" /></else>
    </conditionalContent></p>
expect: { shows: "[false] B" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] A" }
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "[false] B" }
```

```yaml case
name: a case reading a list entry by an index shows the entry again when shown again
doenetML: |
    <number name="i">1</number>
    <list name="p" type="point">(3,4) (5,6)</list>
    <booleanInput name="b" />
    <p><conditionalContent>
        <case condition="$b"><text>hello</text></case>
        <case condition="not $b"><math>$p[$i].x</math></case>
    </conditionalContent></p>
expect: { shows: "1 (3, 4), (5, 6) [false] 3" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "1 (3, 4), (5, 6) [true] hello" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "1 (3, 4), (5, 6) [false] 3" }
```

```yaml case
name: a case reading a list entry by an index, switched away and back with nothing read between, shows the entry again
doenetML: |
    <number name="i">1</number>
    <list name="p" type="point">(3,4) (5,6)</list>
    <booleanInput name="b" />
    <p><conditionalContent>
        <case condition="$b"><text>hello</text></case>
        <case condition="not $b"><math>$p[$i].x</math></case>
    </conditionalContent></p>
expect: { shows: "1 (3, 4), (5, 6) [false] 3" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: {}
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "1 (3, 4), (5, 6) [false] 3" }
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

```yaml case
principle: SAVING-1.1
name: an answer's submission stays with its case, and only the case shown counts
doenetML: |
    <document name="d">
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b"><answer name="ans"><mathInput /><award>x</award></answer><p>$ans.creditAchieved $ans.numSubmissions $ans.justSubmitted</p></case>
        <else><answer name="ans"><mathInput /><award>y</award></answer><p>$ans.creditAchieved $ans.numSubmissions $ans.justSubmitted</p></else>
    </conditionalContent>
    <p>credit: $d.creditAchieved</p>
    </document>
expect: { shows: "[true] [answer] 0 0 false credit: 0" }
steps:
    - do: typeMath
      name: cc.ans
      value: x
      expect: { shows: "[true] [answer] 0 0 false credit: 0" }
    - do: submit
      name: cc.ans
      expect: { shows: "[true] [answer] 1 1 true credit: 1" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [answer] 0 0 false credit: 0" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [answer] 1 1 true credit: 1" }
    - do: reload
      expect: { shows: "[true] [answer] 1 1 true credit: 1" }
```

```yaml case
name: a submission that makes another case shown is kept
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b">
            <answer name="ans"><mathInput /><award>x</award></answer>
            <p>$ans.creditAchieved $ans.numSubmissions</p>
            <updateValue triggerWith="$ans" target="$b" newValue="false" type="boolean" />
        </case>
        <else><answer name="ans"><mathInput /><award>y</award></answer> done</else>
    </conditionalContent>
expect: { shows: "[true] [answer] 0 0" }
steps:
    - do: typeMath
      name: cc.ans
      value: x
      expect: { shows: "[true] [answer] 0 0" }
    - do: submit
      name: cc.ans
      expect: { shows: "[false] [answer] done" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [answer] 1 1" }
    - do: reload
      expect: { shows: "[true] [answer] 1 1" }
```

```yaml case
name: the first change to an input that makes another case shown is kept
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b">
            <booleanInput name="bi" />
            <updateValue triggerWhen="$bi" target="$b" newValue="false" type="boolean" />
        </case>
        <else><booleanInput name="bi" /> done</else>
    </conditionalContent>
expect: { shows: "[true] [false]" }
steps:
    - do: setBoolean
      name: cc.bi
      value: true
      expect: { shows: "[false] [false] done" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [true]" }
    - do: reload
      expect: { shows: "[true] [true]" }
```

```yaml case
principle: SAVING-2.1
name: a change that hides its case and shows it again in one update is kept
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b">
            <booleanInput name="bi" />
            <updateValue triggerWhen="$bi" target="$b" newValue="false" type="boolean" />
        </case>
        <else><booleanInput name="bi" /> done</else>
    </conditionalContent>
    <updateValue triggerWhen="not $b" target="$b" newValue="true" type="boolean" />
expect: { shows: "[true] [false]" }
steps:
    - do: setBoolean
      name: cc.bi
      value: true
      expect: { shows: "[true] [true]" }
    - do: reload
      expect: { shows: "[true] [true]" }
expectedFailures:
    js:
        ref: "#3830"
        reason: "after the reload the case's trigger fires again and the document shows the else"
        fails:
            - "after step 2 (reload): shows"
```

```yaml case
name: the move of a line that makes another case shown is kept
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b">
            <graph><line name="l" /></graph>
            <p>$l.point1</p>
            <updateValue triggerWhen="$l.point1.x > 5" target="$b" newValue="false" type="boolean" />
        </case>
        <else><graph><line name="l" /></graph> done</else>
    </conditionalContent>
expect: { shows: "[true] [graph: line] (1, 0)" }
steps:
    - do: drag
      name: cc.l
      to: [[2, 2], [1, 2]]
      expect: { shows: "[true] [graph: line] (2, 2)" }
    - do: drag
      name: cc.l
      to: [[6, 2], [5, 2]]
      expect: { shows: "[false] [graph: line] done" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [graph: line] (6, 2)" }
    - do: reload
      expect: { shows: "[true] [graph: line] (6, 2)" }
```

```yaml case
name: a math changed through an input, a change that makes another case shown, is kept
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b">
            <math name="m">1</math>
            <mathInput name="mi" bindValueTo="$m" />
            <updateValue triggerWhen="$m = 5" target="$b" newValue="false" type="boolean" />
        </case>
        <else><mathInput name="mi" /> done</else>
    </conditionalContent>
expect: { shows: "[true] 1 [1]" }
steps:
    - do: typeMath
      name: cc.mi
      value: "3"
      expect: { shows: "[true] 3 [3]" }
    - do: typeMath
      name: cc.mi
      value: "5"
      expect: { shows: "[false] [] done" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 5 [5]" }
    - do: reload
      expect: { shows: "[true] 5 [5]" }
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
`<repeat>` of lists compared by tag), #2796 (an index into branches of different shapes), #3886 (the
JavaScript core marks the error of a name on a tag, `<math extend="$x"/>`, at the tag).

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
principle: DIAGNOSTICS-2.7
name: a name the else lacks, written on a tag, is an error at the reference, with an error box in the tag's place
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc">
        <case condition="$n < 0"><text name="a">dog</text> <text name="c">optional</text></case>
        <else><text name="a">mouse</text></else>
    </conditionalContent></p>
    <p>c1: <text extend="$cc.c" /> a1: <text extend="$cc.a" /></p>
expect:
    shows: "[] mouse c1: ⟦e0093⟧ a1: mouse"
    diagnostics:
        - { level: error, marks: $cc.c, code: doenet-e0093 }
steps:
    - do: typeMath
      name: n
      value: "-1"
      expect:
          shows: "[-1] dog optional c1: ⟦e0093⟧ a1: dog"
          diagnostics:
              - { level: error, marks: $cc.c, code: doenet-e0093 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error on a tag made from a reference is marked at the tag"
        fails:
            - 'after the load: no error at "$cc.c"'
            - 'after the load: unexpected error doenet-e0093 at "<text extend=\"$cc.c\"'
            - 'after step 1 (typeMath): no error at "$cc.c"'
            - 'after step 1 (typeMath): unexpected error doenet-e0093 at "<text extend=\"$cc.c\"'
```

```yaml case
name: a name of different types in the cases is an error, bare and on a tag
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent><p>$x</p><math extend="$x"/>
expect:
    shows: "[false] a ⟦e0094⟧ ⟦e0094⟧"
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0094 }
        - { level: error, marks: $x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error on a tag made from a reference is marked at the tag"
        fails:
            - 'after the load: no error at "$x"'
            - 'after the load: unexpected error doenet-e0094 at "<math extend=\"$x\"'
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
        reason: "a repeat and a select are compared by tag, not as collections of maths: e0094 at $x[2]"
        fails:
            - "after the load: shows"
            - "after step 1 (setBoolean): shows"
            - 'after the load: unexpected error cells-banned at "$x[2]"'
            - 'after step 1 (setBoolean): unexpected error cells-banned at "$x[2]"'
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
name: a name no branch declares, after cases holding several components, is an error at the reference, bare and on a tag
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc">
        <case condition="$n < 0"><text name="a">dog</text> <math name="b">x</math></case>
        <else><text name="a">mouse</text> <math name="b">z</math></else>
    </conditionalContent></p>
    <p>$cc.d|$cc.a</p>
    <p><text extend="$cc.d" /></p>
expect:
    shows: "[] mouse z ⟦⟧|mouse ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $cc.d }
        - { level: error, marks: $cc.d }
steps:
    - do: typeMath
      name: n
      value: "-1"
      expect:
          shows: "[-1] dog x ⟦⟧|dog ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.d }
              - { level: error, marks: $cc.d }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a property after a wrapper of several is warning w0191 and a blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$cc.d"'
            - 'after the load: unexpected warning doenet-w0191 at "$cc.d"'
            - 'after the load: unexpected warning doenet-w0191 at "<text extend=\"$cc.d\" />"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no error at "$cc.d"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0191 at "$cc.d"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0191 at "<text extend=\"$cc.d\" />"'
```

```yaml case
principle: NAMES-1.2
name: a name beside the conditional makes it ambiguous
doenetML: <math name="x">3</math><booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>$x</p>
expect:
    shows: 3 [false] 2 ⟦e0105⟧
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0105 }
```

```yaml case
name: a name every option of a one-pick select declares is visible
doenetML: <select name="s"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p>|$x|$s.x|</p>
variants: [1, 2]
expect: { shows: «a» |«a»|«a»| }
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
name: in the single-case form, names inside are visible, and blank while it shows nothing
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc" condition="$n > 0"><text name="a">dog</text> mouse <text name="b">cat</text></conditionalContent></p>
    <p>[$cc.a] [$cc.b]</p>
expect: { shows: "[] [＿] [＿]" }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] dog mouse cat [dog] [cat]" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0] [＿] [＿]" }
```

```yaml case
principle: NAMES-1.5
name: what a case's content reads resolves where it is written, before or after the conditional
doenetML: |
    <text name="x1">dog</text><text name="x2">cat</text>
    <mathInput name="n" />
    <p><conditionalContent name="cc">
      <case condition="$n < 0"><text name="animal" extend="$x1" /> <text name="plant" extend="$y1" /> <math name="p" simplify>3<math name="a1">x</math><math name="b1">a</math> + $a1$b1</math></case>
      <else><text name="animal" extend="$x2" /> <text name="plant" extend="$y2" /> <math name="p" simplify>4<math name="a2">y</math><math name="b2">b</math> + $a2$b2</math></else>
    </conditionalContent></p>
    <text name="y1">tree</text><text name="y2">shrub</text>
    <p><text extend="$cc.animal" /> <text extend="$cc.plant" /> <math extend="$cc.p" /></p>
expect: { shows: "dog cat [] cat shrub 5 b y tree shrub cat shrub 5 b y" }
steps:
    - do: typeMath
      name: n
      value: "-1"
      expect: { shows: "dog cat [-1] dog tree 4 a x tree shrub dog tree 4 a x" }
    - do: typeMath
      name: n
      value: "10"
      expect: { shows: "dog cat [10] cat shrub 5 b y tree shrub cat shrub 5 b y" }
```

```yaml case
principle: CHOICES-1.4
name: a reference to an input every case declares follows the case shown, and what is entered in it
doenetML: |
    <mathInput name="n" prefill="1" />
    <conditionalContent name="cc">
      <case condition="$n < 0"><p>Favorite animal? <textInput name="response" /></p><p>I like $response, too.</p></case>
      <else><p>Name? <textInput name="response" /></p><p>Hello, $response!</p></else>
    </conditionalContent>
    <p>The response: $cc.response</p>
expect: { shows: "[1] Name? [] Hello, ! The response:" }
steps:
    - do: typeText
      name: cc.response
      value: Fred
      expect: { shows: "[1] Name? [Fred] Hello, Fred! The response: Fred" }
    - do: typeMath
      name: n
      value: "-1"
      expect: { shows: "[-1] Favorite animal? [] I like , too. The response:" }
    - do: typeText
      name: cc.response
      value: dogs
      expect:
          {
              shows: "[-1] Favorite animal? [dogs] I like dogs, too. The response: dogs",
          }
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] Name? [Fred] Hello, Fred! The response: Fred" }
```

```yaml case
name: names reach the pieces of a case written among text
doenetML: |
    <setup><text name="animal1">fox</text><text name="verb1">jumps</text><text name="animal2">elephant</text><text name="verb2">trumpets</text></setup>
    <mathInput name="n" />
    <p><conditionalContent name="cc">
      <case condition="$n > 0">The <text name="animal" extend="$animal1" /> <text name="verb" extend="$verb1" />.</case>
      <else>The <text name="animal" extend="$animal2" /> <text name="verb" extend="$verb2" />.</else>
    </conditionalContent></p>
    <p>c1: <text extend="$cc.animal" /></p>
    <p>d1: $cc.verb</p>
expect: { shows: "[] The elephant trumpets. c1: elephant d1: trumpets" }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] The fox jumps. c1: fox d1: jumps" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0] The elephant trumpets. c1: elephant d1: trumpets" }
```

```yaml case
principle: CHOICES-1.4
name: an input made from a name every case declares acts on the case shown
doenetML: |
    <booleanInput name="b" prefill="true" />
    <conditionalContent name="cc">
        <case condition="$b"><mathInput name="a" prefill="1" /></case>
        <else><mathInput name="a" prefill="2" /></else>
    </conditionalContent>
    <mathInput extend="$cc.a" name="x" />
    <math>$cc.a</math>
expect: { shows: "[true] [1] [1] 1" }
steps:
    - do: typeMath
      name: x
      value: "5"
      expect: { shows: "[true] [5] [5] 5" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [2] [2] 2" }
    - do: typeMath
      name: x
      value: "6"
      expect: { shows: "[false] [6] [6] 6" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [5] [5] 5" }
    - do: reload
      expect: { shows: "[true] [5] [5] 5" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [6] [6] 6" }
```

```yaml case
principle: DIAGNOSTICS-2.7
name: collections of different item types are of different types, while numItems works
doenetML: |
    <booleanInput name="b" />
    <conditionalContent name="cc">
        <case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case>
        <else><repeat name="x" for="a b" valueName="v" type="text"><text>$v</text></repeat></else>
    </conditionalContent>
    <p>$cc.x</p>
    <p>$cc.x[2]</p>
    <p>$cc.x.numItems</p>
expect:
    shows: "[false] a, b ⟦e0094⟧ ⟦e0094⟧ 2"
    diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
        - { level: error, marks: "$cc.x[2]", code: doenet-e0094 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1, 2 ⟦e0094⟧ ⟦e0094⟧ 2"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
              - { level: error, marks: "$cc.x[2]", code: doenet-e0094 }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "a <repeat> named in every branch is refused, an error at the <conditionalContent>"
        fails:
            - "after the load: shows"
            - "after step 1 (setBoolean): shows"
            - 'after the load: unexpected error cells-unsupported at "$cc.x.numItems"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "$cc.x.numItems"'
```

```yaml case
name: a name one branch lacks is an error through a copy and through an iteration
doenetML: |
    <section name="sec"><booleanInput name="b" /><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text>no</text></else></conditionalContent></section>
    <section copy="$sec" name="sec2" />
    <repeat name="outer" for="1" valueName="v"><conditionalContent name="cc"><case condition="$v > 0"><math name="x">1</math></case><else><text>no</text></else></conditionalContent></repeat>
    <p>$sec2.cc.x</p>
    <p>$outer[1].cc.x</p>
expect:
    shows: "[false] no [false] no 1 ⟦e0093⟧ ⟦e0093⟧"
    diagnostics:
        - { level: error, marks: $sec2.cc.x, code: doenet-e0093 }
        - { level: error, marks: "$outer[1].cc.x", code: doenet-e0093 }
```

```yaml case
principle: LISTS-1.3
name: "a group of one math in one case and a repeat of maths in another differ, in a list holding the name and one made from it"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math></group></case><else><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></else></conditionalContent><list>$cc.x</list><list extend="$cc.x"/>
expect:
  shows: "true 1 ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886"
    reason: "the error on a tag made from a reference is marked at the tag"
    fails:
      - 'after the load: no error at "$cc.x"'
      - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$cc.x\"'
```

```yaml case
principle: LISTS-1.3
name: "a select of several atoms and a group of one atom differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><select name="x" numToSelect="2"><option><atom symbol="H"/></option><option><atom symbol="C"/></option></select></case><else><group name="x"><atom symbol="O"/></group></else></conditionalContent><list>$cc.x</list><list extend="$cc.x"/>
expect:
  shows: "true «a» ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886"
    reason: "the error on a tag made from a reference is marked at the tag"
    fails:
      - 'after the load: no error at "$cc.x"'
      - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$cc.x\"'
```

```yaml case
principle: LISTS-1.3
name: "a conditional of a list of texts and a list of maths differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><conditionalContent name="x"><case condition="true"><list type="text">a b</list></case></conditionalContent></case><else><list name="x">1 2</list></else></conditionalContent><list>$cc.x</list><list extend="$cc.x"/>
expect:
  shows: "true a, b ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886"
    reason: "the error on a tag made from a reference is marked at the tag"
    fails:
      - 'after the load: no error at "$cc.x"'
      - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$cc.x\"'
```

```yaml case
principle: LISTS-1.3
name: "a select of several maths and a list of maths are alike"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><select name="x" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></case><else><list name="x">3 4</list></else></conditionalContent><p><list>$cc.x</list></p><p><list extend="$cc.x"/></p>
variants: [1, 2]
expect:
  shows: "true «a», «b» «a», «b» «a», «b»"
expectedFailures:
  cells:
    ref: "#3840"
    reason: "a <select> or <conditionalContent> in a branch is not compared as the one component it shows: doenet-e0094 at the reference"
    fails:
      - 'after the load (variant 1): shows'
      - 'after the load (variant 1): unexpected error doenet-e0094 at "$cc.x"'
      - 'after the load (variant 2): shows'
      - 'after the load (variant 2): unexpected error doenet-e0094 at "$cc.x"'
```

```yaml case
principle: LISTS-1.3
name: "a group of a list of texts and a sequence differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><list type="text">a b</list></group></case><else><sequence name="x" length="2"/></else></conditionalContent><list>$cc.x</list><list extend="$cc.x"/>
expect:
  shows: "true a, b ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886"
    reason: "the error on a tag made from a reference is marked at the tag"
    fails:
      - 'after the load: no error at "$cc.x"'
      - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$cc.x\"'
```

```yaml case
principle: LISTS-1.3
name: "a one-pick select of a list of maths or a math and a list of maths differ"
variants: [1, 2]
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><select name="x"><option><list>1</list></option><option><math>1</math></option></select></case><else><list name="x">1 2</list></else></conditionalContent><list>$cc.x</list><list extend="$cc.x"/>
expect:
  shows: "true 1 ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886"
    reason: "the error on a tag made from a reference is marked at the tag"
    fails:
      - 'after the load (variant 1): no error at "$cc.x"'
      - 'after the load (variant 1): unexpected error doenet-e0094 at "<list extend=\"$cc.x\"'
      - 'after the load (variant 2): no error at "$cc.x"'
      - 'after the load (variant 2): unexpected error doenet-e0094 at "<list extend=\"$cc.x\"'
```

```yaml case
principle: LISTS-2.4
name: "a group of one math, written beside a comment and a setup, matches a math, bare and in a tag made from it"
doenetML: |
  <boolean name="b">true</boolean>
  <conditionalContent name="cc"><case condition="$b"><group name="x">
    <!-- one math -->
    <setup><number name="n">1</number></setup>
    <math>1</math>
  </group></case><else><math name="x">2</math></else></conditionalContent>
  <p>$cc.x</p><math extend="$cc.x"/>
expect:
  shows: "true 1 1 1"
```

```yaml case
principle: LISTS-2.4
name: "a group of a group of one math matches a math"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><group><math>1</math></group></group></case><else><math name="x">2</math></else></conditionalContent><p>$cc.x</p><math extend="$cc.x"/>
expect:
  shows: "true 1 1 1"
```

```yaml case
principle: LISTS-2.4
name: "a one-pick select of maths matches a math"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><select name="x"><option><math>1</math></option><option><math>1</math></option></select></case><else><math name="x">2</math></else></conditionalContent><p>$cc.x</p><math extend="$cc.x"/>
expect:
  shows: "true 1 1 1"
```

```yaml case
principle: LISTS-2.4
name: "a conditional whose every case shows a math matches a group of one math"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><conditionalContent name="x"><case condition="true"><math>1</math></case><else><math>1</math></else></conditionalContent></case><else><group name="x"><math>2</math></group></else></conditionalContent><p>$cc.x</p><math extend="$cc.x"/>
expect:
  shows: "true 1 1 1"
```

```yaml case
principle: LISTS-2.4
name: "a group, a conditional and a one-pick select of one list stand for the list"
doenetML: |
  <boolean name="b">true</boolean>
  <conditionalContent name="c1"><case condition="$b"><group name="x"><list>1 2</list></group></case><else><list name="x">3 4</list></else></conditionalContent>
  <conditionalContent name="c2"><case condition="$b"><conditionalContent name="y"><case condition="true"><list>1 2</list></case></conditionalContent></case><else><list name="y">3 4</list></else></conditionalContent>
  <conditionalContent name="c3"><case condition="$b"><select name="z"><option><list>1 2</list></option></select></case><else><list name="z">3 4</list></else></conditionalContent>
  <p><list>$c1.x</list>|<list extend="$c1.x"/>|<list>$c2.y</list>|<list extend="$c2.y"/>|<list>$c3.z</list>|<list extend="$c3.z"/></p>
expect:
  shows: "true 1, 2 1, 2 1, 2 1, 2|1, 2|1, 2|1, 2|1, 2|1, 2"
expectedFailures:
  cells:
    ref: "#3840"
    reason: "an extend of a list through a branch interface shows its positions (0, 1), not its items"
    fails:
      - 'after the load: shows'
```

```yaml case
principle: LISTS-2.4
name: "a group of one math and a text differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math></group></case><else><text name="x">a</text></else></conditionalContent><p>$cc.x</p><text extend="$cc.x"/>
expect:
  shows: "true 1 ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886"
    reason: "the error on a tag made from a reference is marked at the tag"
    fails:
      - 'after the load: no error at "$cc.x"'
      - 'after the load: unexpected error doenet-e0094 at "<text extend=\"$cc.x\"'
```

```yaml case
principle: LISTS-2.4
name: "a group of two maths and a math differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math><math>2</math></group></case><else><math name="x">1</math></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true 1 2 ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
```

```yaml case
principle: LISTS-2.4
name: "a one-pick select of a math or a text and a math differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><select name="x"><option><math>1</math></option><option><text>a</text></option></select></case><else><math name="x">1</math></else></conditionalContent><p>$cc.x</p>
variants: [1, 2]
expect:
  shows: "true «a» ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
```

```yaml case
principle: LISTS-2.4
name: "a group of one math and a group of two differ, bare, by index and in a tag made from it"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math><math>2</math></group></case><else><group name="x"><math>1</math></group></else></conditionalContent><p>$cc.x</p><p>$cc.x[1]</p><math extend="$cc.x"/>
expect:
  shows: "true 1 2 ⟦e0094⟧ ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: "$cc.x[1]", code: doenet-e0094 }
    - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886"
    reason: "the error on a tag made from a reference is marked at the tag"
    fails:
      - 'after the load: no error at "$cc.x"'
      - 'after the load: unexpected error doenet-e0094 at "<math extend=\"$cc.x\"'
```

```yaml case
principle: LISTS-2.4
name: "a one-pick select of a point and a select of several points differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><select name="x"><option><point>(1,2)</point></option></select></case><else><select name="x" numToSelect="2"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select></else></conditionalContent><p>$cc.x</p><p>$cc.x[1]</p><list extend="$cc.x"/>
expect:
  shows: "true (1, 2) ⟦e0094⟧ ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: "$cc.x[1]", code: doenet-e0094 }
    - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886"
    reason: "the error on a tag made from a reference is marked at the tag"
    fails:
      - 'after the load: no error at "$cc.x"'
      - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$cc.x\"'
```

```yaml case
principle: LISTS-2.4
name: "a one-pick select of a text and one of a number differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><select name="x"><option><text>a</text></option></select></case><else><select name="x"><option><number>1</number></option></select></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true a ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
```

```yaml case
principle: LISTS-2.4
name: "a one-pick select of a math or a text and a one-pick select of a number differ"
variants: [1, 2]
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><select name="x"><option><text>a</text></option><option><math>2</math></option></select></case><else><select name="x"><option><number>1</number></option></select></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true «s» ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
```

```yaml case
principle: LISTS-2.4
name: "a conditional whose cases each show a one-pick select of a math matches a math"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="true"><select name="x"><option><math>1</math></option></select></case><else><select name="x"><option><math>2</math></option></select></else></conditionalContent></case><else><math name="x">5</math></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true 1 1"
expectedFailures:
  cells:
    ref: "#3840"
    reason: "a <select> or <conditionalContent> in a branch is not compared as the one component it shows: doenet-e0094 at the reference"
    fails:
      - "after the load: shows"
      - 'after the load: unexpected error doenet-e0093 at "$cc.x"'
```

```yaml case
principle: LISTS-2.4
name: "a conditional whose cases each show a one-pick select of a math matches a one-pick select of a math"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="true"><select name="x"><option><math>1</math></option></select></case><else><select name="x"><option><math>2</math></option></select></else></conditionalContent></case><else><select name="x"><option><math>5</math></option></select></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true 1 1"
expectedFailures:
  cells:
    ref: "#3840"
    reason: "names in branches are compared by tag (cells-not-in-interface), and a group or select in a branch is unsupported"
    fails:
      - "after the load: shows"
      - 'after the load: unexpected error doenet-e0093 at "$cc.x"'
```

```yaml case
principle: LISTS-2.4
name: "a conditional whose cases each show a one-pick select of a math and a one-pick select of a text differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="true"><select name="x"><option><math>1</math></option></select></case><else><select name="x"><option><math>2</math></option></select></else></conditionalContent></case><else><select name="x"><option><text>a</text></option></select></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true 1 ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
```

```yaml case
principle: LISTS-2.4
name: "a conditional whose cases show one-pick selects of a math and of a text differs from a math"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="true"><select name="x"><option><math>1</math></option></select></case><else><select name="x"><option><text>b</text></option></select></else></conditionalContent></case><else><math name="x">5</math></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true 1 ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
```

```yaml case
principle: LISTS-2.4
name: "a conditional whose cases show a one-pick select of a math and a math differs from a one-pick select of a text"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="true"><select name="x"><option><math>1</math></option></select></case><else><math name="x">2</math></else></conditionalContent></case><else><select name="x"><option><text>a</text></option></select></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true 1 ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
```

```yaml case
principle: LISTS-2.4
name: "a conditional whose case shows a group of two matches a group of two, not a math"
doenetML: |
  <boolean name="b">true</boolean>
  <conditionalContent name="c1"><case condition="$b"><conditionalContent name="x"><case condition="true"><group><math>1</math><math>2</math></group></case></conditionalContent></case><else><group name="x"><math>3</math><math>4</math></group></else></conditionalContent>
  <conditionalContent name="c2"><case condition="$b"><conditionalContent name="y"><case condition="true"><group><math>1</math><math>2</math></group></case></conditionalContent></case><else><math name="y">3</math></else></conditionalContent>
  <p>$c1.x|$c2.y</p>
expect:
  shows: "true 1 2 1 2 1 2|⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $c2.y, code: doenet-e0094 }
expectedFailures:
  cells:
    ref: "#3840"
    reason: "a <group> in a branch interface is cells-unsupported: an error box at the conditional"
    fails:
      - 'after the load: shows'
      - 'after the load: unexpected error cells-unsupported at "<conditionalContent name=\"c1\"><case condition=\"$b\"><'
```

```yaml case
principle: LISTS-1.3
name: "a repeat of points and a one-pick select of a point differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><point>($v, 1)</point></repeat></case><else><select name="x"><option><point>(7, 7)</point></option></select></else></conditionalContent><list>$cc.x</list><list extend="$cc.x"/>
expect:
  shows: "true (1, 1), (2, 1) ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886"
    reason: "the error on a tag made from a reference is marked at the tag"
    fails:
      - 'after the load: no error at "$cc.x"'
      - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$cc.x\"'
```

```yaml case
principle: LISTS-1.3
name: "a one-pick select of a list of maths or of texts and a one-pick select of a list of maths differ; two of lists of maths match"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><select name="x"><option><list>1</list></option><option><list type="text">a</list></option></select></case><else><select name="x"><option><list>2</list></option></select></else></conditionalContent><conditionalContent name="dd"><case condition="$b"><select name="y"><option><list>1</list></option><option><list>3 4</list></option></select></case><else><select name="y"><option><list>2</list></option></select></else></conditionalContent><list>$cc.x</list><p><list>$dd.y</list></p>
variants: [1, 2]
expect:
  shows: "true «a» «b» ⟦e0094⟧ «b»"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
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

```yaml case
principle: REFERENCES-2.2
name: a list made from, or holding, a name a repeat declares in one case and a select of several in the other follows the case shown, a list of maths, and a repeat made from it is an error
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc">
      <case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case>
      <else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select></else>
    </conditionalContent>
    <p><list name="l" extend="$cc.x"/></p>
    <p><list>$cc.x</list> | <list>$cc.x 5/4</list></p>
    <p><repeat extend="$cc.x"/></p>
expect:
    shows: "[false] 3, 3 3, 3 3, 3 | 3, 3, \\frac{5}{4} ⟦e0071⟧"
    diagnostics:
        - { level: error, marks: <repeat extend="$cc.x"/>, code: doenet-e0071 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1, 2 1, 2 1, 2 | 1, 2, \\frac{5}{4} ⟦e0071⟧"
          diagnostics:
              - { level: error, marks: <repeat extend="$cc.x"/>, code: doenet-e0071 }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "a repeat in one case and a select in the other are refused (cells-not-in-interface)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0094 at "$cc.x"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$cc.x"'
```

```yaml case
principle: [REFERENCES-2.2, LISTS-1.8]
name: a list made from a name the branches declare takes the type they hold, points, paragraphs or atoms, as the case shown changes
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <graph>
      <conditionalContent name="cc">
        <case condition="$b"><repeat name="x" for="1 2" valueName="v"><point>($v, 1)</point></repeat></case>
        <else><repeat name="x" for="7" valueName="v"><point>($v, 7)</point></repeat></else>
      </conditionalContent>
      <list name="pts" extend="$cc.x"/>
    </graph>
    <p>$pts</p>
    <conditionalContent name="cc2">
      <case condition="$b"><repeat name="y" for="1 2" valueName="v"><p>para $v</p></repeat></case>
      <else><repeat name="y" for="3" valueName="v"><p>para $v</p></repeat></else>
    </conditionalContent>
    <list name="paras" extend="$cc2.y"/>
    <p>$paras[2].text, $paras.numItems</p>
    <conditionalContent name="cc3">
      <case condition="$b"><select name="z" numToSelect="2"><option><atom symbol="H"/></option><option><atom symbol="H"/></option></select></case>
      <else><repeat name="z" for="1"><atom symbol="O"/></repeat></else>
    </conditionalContent>
    <list name="atoms" extend="$cc3.z"/>
    <p>$atoms.numItems: $atoms[1].symbol $atoms[2].symbol</p>
expect: { shows: "[true] [graph: point, point, point, point] (1, 1), (2, 1) para 1 para 2 para 1 para 2 para 2, 2 \\text{H}, \\text{H} \\text{H}, \\text{H} 2: H H" }
steps:
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[false] [graph: point, point] (7, 7) para 3 para 3 ＿, 1 \\text{O} \\text{O} 1: O ＿"
          diagnostics:
              - { level: info, marks: "$paras[2].text" }
              - { level: info, marks: "$atoms[2].symbol" }
expectedFailures:
    js:
        ref: "#1499"
        reason: "an index past the end, decided by a value, has no info"
        fails:
            - 'after step 1 (setBoolean): no info at "$paras[2].text"'
            - 'after step 1 (setBoolean): no info at "$atoms[2].symbol"'
    cells:
        ref: "#3840"
        reason: "a repeat or a select named in the branches is refused, and the lists made from them are empty"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<list name=\"pts\" extend=\"$cc.x\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<list name=\"paras\" extend=\"$cc2.y\"/>"'
            - 'after the load: unexpected error cells-path-too-deep at "$paras[2].text"'
            - 'after the load: unexpected error doenet-e0094 at "$cc3.z"'
            - 'after the load: unexpected error cells-boxed-referent at "<p>$atoms.numItems: $atoms[1].symbol $atoms[2].symbol</p>"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): no info at "$paras[2].text"'
            - 'after step 1 (setBoolean): no info at "$atoms[2].symbol"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<list name=\"pts\" extend=\"$cc.x\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<list name=\"paras\" extend=\"$cc2.y\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-path-too-deep at "$paras[2].text"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$cc3.z"'
            - 'after step 1 (setBoolean): unexpected error cells-boxed-referent at "<p>$atoms.numItems: $atoms[1].symbol $atoms[2].symbol</p>"'
```

```yaml case
name: with no else, a list made from a name in the case is one blank entry while no case is shown, and the case's items while it is
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <booleanInput name="c"/>
    <conditionalContent name="cc">
      <case condition="$b"><repeat name="r" for="1 2" valueName="v"><atom atomicNumber="$v"/></repeat></case>
    </conditionalContent>
    <list name="l" extend="$cc.r"/>
    <p>$l.numItems: $l</p>
    <conditionalContent name="cc2">
      <case condition="$c"><list name="z"><atom symbol="C"/><atom symbol="O"/></list></case>
    </conditionalContent>
    <list name="l2" extend="$cc2.z"/>
    <p>$l2.numItems: $l2</p>
expect: { shows: "[true] [false] \\text{H}, \\text{He} \\text{H}, \\text{He} 2: \\text{H}, \\text{He} ＿ 1: ＿" }
steps:
    - { do: setBoolean, name: c, value: true, expect: { shows: "[true] [true] \\text{H}, \\text{He} \\text{H}, \\text{He} 2: \\text{H}, \\text{He} \\text{C}, \\text{O} \\text{C}, \\text{O} 2: \\text{C}, \\text{O}" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [true] ＿ 1: ＿ \\text{C}, \\text{O} \\text{C}, \\text{O} 2: \\text{C}, \\text{O}" } }
    - { do: setBoolean, name: c, value: false, expect: { shows: "[false] [false] ＿ 1: ＿ ＿ 1: ＿" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [false] \\text{H}, \\text{He} \\text{H}, \\text{He} 2: \\text{H}, \\text{He} ＿ 1: ＿" } }
    - do: load
      doenetML: |
          <conditionalContent name="cc">
            <case condition="true"><repeat name="r" for="1 2" valueName="v"><atom atomicNumber="$v"/></repeat></case>
          </conditionalContent>
          <list name="l" extend="$cc.r"/>
          <p>$l.numItems: $l[2].name</p>
      expect: { shows: "\\text{H}, \\text{He} \\text{H}, \\text{He} 2: Helium" }
expectedFailures:
    cells:
        ref: "#3840, #4378"
        reason: "a name in a conditional with no else is refused (cells-not-in-interface), and a property after an index into the list is refused as too deep"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<list name=\"l\" extend=\"$cc.r\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<list name=\"l2\" extend=\"$cc2.z\"/>"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<list name=\"l\" extend=\"$cc.r\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<list name=\"l2\" extend=\"$cc2.z\"/>"'
            - "after step 2 (setBoolean): shows"
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<list name=\"l\" extend=\"$cc.r\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<list name=\"l2\" extend=\"$cc2.z\"/>"'
            - "after step 3 (setBoolean): shows"
            - 'after step 3 (setBoolean): unexpected error cells-unsupported at "<list name=\"l\" extend=\"$cc.r\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-unsupported at "<list name=\"l2\" extend=\"$cc2.z\"/>"'
            - "after step 4 (setBoolean): shows"
            - 'after step 4 (setBoolean): unexpected error cells-unsupported at "<list name=\"l\" extend=\"$cc.r\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-unsupported at "<list name=\"l2\" extend=\"$cc2.z\"/>"'
            - "after step 5 (load): shows"
            - 'after step 5 (load): unexpected error cells-unsupported at "<list name=\"l\" extend=\"$cc.r\"/>"'
            - 'after step 5 (load): unexpected error cells-path-too-deep at "$l[2].name"'
```

```yaml case
name: a name the branches declare with different tags, read in a list, a typed list or a list made from it, is the every-branch error at the reference, and nothing else
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent>
    <select name="s"><option><math name="y">1</math></option><option><text name="y">a</text></option></select>
    <conditionalContent name="c3"><case condition="$b"><repeat name="w" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="w" numToSelect="2"><option><text>c</text></option><option><text>c</text></option></select></else></conditionalContent>
    <p><list>$cc.x</list>|<list>$cc.x <math>2</math></list>|<list type="math">$cc.x</list>|<list type="text">$cc.x</list>|<list><list>$cc.x</list> 2</list>|<list>$s.y</list>|<list>$c3.w</list>|<mathList>$cc.x</mathList></p>
    <p><list extend="$cc.x"/>|<list copy="$cc.x"/>|<list extend="$s.y"/>|<list extend="$c3.w"/>|<mathList extend="$cc.x"/>|<textList extend="$cc.x"/></p>
expect:
    diagnostics:
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $s.y, quotes: [$s.y], code: doenet-e0094 }
        - { level: error, marks: $c3.w, quotes: [$c3.w], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $s.y, quotes: [$s.y], code: doenet-e0094 }
        - { level: error, marks: $c3.w, quotes: [$c3.w], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: warning, marks: <mathList>$cc.x</mathList>, code: doenet-w0267 }
        - { level: warning, marks: <mathList extend="$cc.x"/>, code: doenet-w0267 }
        - { level: warning, marks: <textList extend="$cc.x"/>, code: doenet-w0267 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error on a list made from the reference is marked at the tag"
        fails:
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$s.y" quoting ["$s.y"]'
            - 'after the load: no error at "$c3.w" quoting ["$c3.w"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<list copy=\"$cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$s.y\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$c3.w\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<mathList extend=\"$cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<textList extend=\"$cc.x\"/>"'
    cells:
        ref: "#4625, #4597"
        reason: "the every-branch error doesn't quote the reference, and a list made from the name is e0065 at the tag with a warning at the reference"
        fails:
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$s.y" quoting ["$s.y"]'
            - 'after the load: no error at "$c3.w" quoting ["$c3.w"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$s.y" quoting ["$s.y"]'
            - 'after the load: no error at "$c3.w" quoting ["$c3.w"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: unexpected error doenet-e0094 at "$cc.x"'
            - 'after the load: unexpected error doenet-e0094 at "$s.y"'
            - 'after the load: unexpected error doenet-e0094 at "$c3.w"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$cc.x\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "$cc.x"'
            - 'after the load: unexpected error doenet-e0065 at "<list copy=\"$cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$s.y\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "$s.y"'
            - 'after the load: unexpected error doenet-e0065 at "<mathList extend=\"$cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<textList extend=\"$cc.x\"/>"'
```

```yaml case
name: a name the branches declare as an empty list and as a list or a repeat of another type is the every-branch error at the reference, in a list and in a list made from it
principle: DIAGNOSTICS-2.7
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="c1"><case condition="$b"><list name="x" type="text"/></case><else><list name="x" type="math">1</list></else></conditionalContent>
    <conditionalContent name="c2"><case condition="$b"><list name="x" type="text"/></case><else><list name="x" type="math"/></else></conditionalContent>
    <conditionalContent name="c3"><case condition="$b"><list name="x" type="text"/></case><else><repeat name="x" for="1 2" valueName="v">$v</repeat></else></conditionalContent>
    <conditionalContent name="c4"><case condition="$b"><list name="x"/></case><else><list name="x" type="text">a</list></else></conditionalContent>
    <p><list>$c1.x</list>|<list extend="$c1.x"/>|<list>$c2.x</list>|<list extend="$c2.x"/>|<list>$c3.x</list>|<list extend="$c3.x"/>|<list>$c4.x</list>|<list extend="$c4.x"/></p>
expect:
    diagnostics:
        - { level: error, marks: $c1.x, code: doenet-e0094 }
        - { level: error, marks: $c1.x, code: doenet-e0094 }
        - { level: error, marks: $c2.x, code: doenet-e0094 }
        - { level: error, marks: $c2.x, code: doenet-e0094 }
        - { level: error, marks: $c3.x, code: doenet-e0094 }
        - { level: error, marks: $c3.x, code: doenet-e0094 }
        - { level: error, marks: $c4.x, code: doenet-e0094 }
        - { level: error, marks: $c4.x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error on a list made from the reference is marked at the tag"
        fails:
            - 'after the load: no error at "$c1.x"'
            - 'after the load: no error at "$c2.x"'
            - 'after the load: no error at "$c3.x"'
            - 'after the load: no error at "$c4.x"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$c1.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$c2.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$c3.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$c4.x\"/>"'
    cells:
        ref: "#4597"
        reason: "a list made from the name is e0065 at the tag with a warning at the reference, not the every-branch error"
        fails:
            - 'after the load: no error at "$c1.x"'
            - 'after the load: no error at "$c2.x"'
            - 'after the load: no error at "$c3.x"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$c1.x\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "$c1.x"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$c2.x\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "$c2.x"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$c3.x\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "$c3.x"'
```

```yaml case
name: in a list, a name of different tags through an iteration or a copy, a name a branch lacks and an input its choices don't type are each one error at the reference
principle: [DIAGNOSTICS-2.4, TYPES-2.1]
doenetML: |
    <booleanInput name="b"/>
    <repeat name="r" for="1" valueName="k"><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent></repeat>
    <section name="sec"><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent></section>
    <section name="sec2" copy="$sec"/>
    <conditionalContent name="c2"><case condition="$b"><math name="x">1</math></case><else><text>a</text></else></conditionalContent>
    <list name="t" type="text">a b</list>
    <choiceInput name="ci"><choice>$t[1]</choice></choiceInput>
    <p><list>$r[1].cc.x</list>|<list extend="$r[1].cc.x"/>|<list>$sec2.cc.x</list>|<list extend="$sec2.cc.x"/>|<list>$c2.x</list>|<list>$ci</list></p>
expect:
    diagnostics:
        - { level: error, marks: "$r[1].cc.x", code: doenet-e0094 }
        - { level: error, marks: "$r[1].cc.x", code: doenet-e0094 }
        - { level: error, marks: $sec2.cc.x, code: doenet-e0094 }
        - { level: error, marks: $sec2.cc.x, code: doenet-e0094 }
        - { level: error, marks: $c2.x, code: doenet-e0093 }
        - { level: error, marks: $ci, code: doenet-e0091 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error on a list made from the reference is marked at the tag"
        fails:
            - 'after the load: no error at "$r[1].cc.x"'
            - 'after the load: no error at "$sec2.cc.x"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$r[1].cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$sec2.cc.x\"/>"'
    cells:
        ref: "#4597, #4626"
        reason: "a list made from the name is e0065 at the tag with a warning at the reference, and a choice input whose choices don't type it is no error"
        fails:
            - 'after the load: no error at "$r[1].cc.x"'
            - 'after the load: no error at "$sec2.cc.x"'
            - 'after the load: no error at "$ci"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$r[1].cc.x\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "$r[1].cc.x"'
            - 'after the load: unexpected error doenet-e0065 at "<list extend=\"$sec2.cc.x\"/>"'
```

```yaml case
name: a list of numbers in one case and of maths in another is one type, of maths, in a list, a list made from it, a group, by index and in a math, as the case shown changes
principle: LISTS-2.5
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><list name="x" type="number">1 2</list></case><else><list name="x" type="math">x y</list></else></conditionalContent>
    <p><list extend="$cc.x"/>|<list>$cc.x</list>|<mathList extend="$cc.x"/>|<mathList>$cc.x</mathList>|<group>$cc.x</group>|$cc.x[1]|<math>$cc.x[1] + $cc.x[2]</math></p>
expect:
    shows: "[false] x, y x, y|x, y|x, y|x, y|x, y|x|x + y"
    diagnostics:
        - { level: warning, marks: "<mathList extend=\"$cc.x\"/>", code: doenet-w0267 }
        - { level: warning, marks: "<mathList>$cc.x</mathList>", code: doenet-w0267 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1, 2 1, 2|1, 2|1, 2|1, 2|1, 2|1|1 + 2"
          diagnostics:
              - { level: warning, marks: "<mathList extend=\"$cc.x\"/>", code: doenet-w0267 }
              - { level: warning, marks: "<mathList>$cc.x</mathList>", code: doenet-w0267 }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "the branches' lists of numbers and of maths are compared as two tags: the every-branch error at each reference, and the lists are boxes"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0094 at "$cc.x"'
            - 'after the load: unexpected error doenet-e0094 at "$cc.x[1]"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$cc.x"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$cc.x[1]"'
```

```yaml case
name: a list of numbers in one case and of texts in another differ, so a list made from it is the error at the reference; a number and a math are one type
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cl"><case condition="$b"><list name="x" type="number">1 2</list></case><else><list name="x" type="text">x y</list></else></conditionalContent>
    <conditionalContent name="cs"><case condition="$b"><number name="y">1</number></case><else><math name="y">x</math></else></conditionalContent>
    <p><list extend="$cl.x"/></p>
    <p>$cs.y</p>
expect:
    diagnostics:
        - { level: error, marks: $cl.x, quotes: [$cl.x], code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error on a list made from the reference is marked at the tag"
        fails:
            - 'after the load: no error at "$cl.x" quoting ["$cl.x"]'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$cl.x\"/>"'
    cells:
        ref: "#4625"
        reason: "the every-branch error doesn't quote the reference"
        fails:
            - 'after the load: no error at "$cl.x" quoting ["$cl.x"]'
            - 'after the load: unexpected error doenet-e0094 at "$cl.x"'
```

```yaml case
name: a scalar tag made from a name the branches declare with different tags is the error at the reference, after a path and an iteration too
principle: [REFERENCES-2.2, DIAGNOSTICS-2.3]
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent>
    <repeat name="r" for="1" valueName="k"><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent></repeat>
    <p><math extend="$cc.x"/>|<text extend="$cc.x"/>|<math extend="$r[1].cc.x"/></p>
expect:
    diagnostics:
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: [$cc.x], code: doenet-e0094 }
        - { level: error, marks: "$r[1].cc.x", quotes: ["$r[1].cc.x"], code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error on a tag made from the reference is marked at the tag"
        fails:
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$r[1].cc.x" quoting ["$r[1].cc.x"]'
            - 'after the load: unexpected error doenet-e0094 at "<math extend=\"$cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<text extend=\"$cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<math extend=\"$r[1].cc.x\"/>"'
    cells:
        ref: "#4625"
        reason: "the every-branch error doesn't quote the reference"
        fails:
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no error at "$r[1].cc.x" quoting ["$r[1].cc.x"]'
            - 'after the load: unexpected error doenet-e0094 at "$cc.x"'
            - 'after the load: unexpected error doenet-e0094 at "$r[1].cc.x"'
```

```yaml case
name: a name every branch declares as a list gives the shown list's items to a function, and a list of circles is a blank with a warning
principle: LISTS-1.7
doenetML: |
    <setup><function name="f" variables="x y">x+y</function></setup>
    <booleanInput name="b"/>
    <conditionalContent name="cc">
      <case condition="$b"><list name="x" type="number">1 2</list></case>
      <else><p><list name="x" type="math">3 4</list></p></else>
    </conditionalContent>
    <select name="s"><option><list name="y" type="math">5 6</list></option></select>
    <conditionalContent name="cc2">
      <case condition="$b"><list name="z"><circle/><circle/></list></case>
      <else><list name="z"><circle/></list></else>
    </conditionalContent>
    <p>$$f($cc.x) | <evaluate function="$f" input="$cc.x"/> | $$f($s.y) | $$f($cc2.z) | <evaluate function="$f" input="$cc2.z"/></p>
expect:
    shows: "[false] 3, 4 5, 6 7 | 7 | 11 | ＿ | ＿"
    diagnostics:
        - { level: warning, marks: "$cc2.z", quotes: ["$cc2.z"], code: doenet-w0203 }
        - { level: warning, marks: "$cc2.z", quotes: ["$cc2.z"], code: doenet-w0203 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1, 2 5, 6 3 | 3 | 11 | ＿ | ＿"
          diagnostics:
              - { level: warning, marks: "$cc2.z", quotes: ["$cc2.z"], code: doenet-w0203 }
              - { level: warning, marks: "$cc2.z", quotes: ["$cc2.z"], code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#3840, #4581"
        reason: "the branches' lists of numbers and of maths are compared as two tags, the every-branch error, and a function given a name of lists of circles is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$cc2.z" quoting ["$cc2.z"]'
            - 'after the load: no warning at "$cc2.z" quoting ["$cc2.z"]'
            - 'after the load: unexpected error doenet-e0094 at "$cc.x"'
            - 'after the load: unexpected error cells-unsupported at "$$f($cc2.z)"'
            - 'after the load: unexpected error cells-unsupported at "<evaluate function=\"$f\" input=\"$cc2.z\"/>"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 1 (setBoolean): no warning at "$cc2.z" quoting ["$cc2.z"]'
            - 'after step 1 (setBoolean): no warning at "$cc2.z" quoting ["$cc2.z"]'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "$cc.x"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "$$f($cc2.z)"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<evaluate function=\"$f\" input=\"$cc2.z\"/>"'
```

```yaml case
name: a name the branches declare as lists of different item types, given to a function, is the every-branch error at the reference
principle: LISTS-1.7
doenetML: |
    <setup><function name="f" variables="x y">x+y</function></setup>
    <conditionalContent name="cc">
      <case condition="true"><list name="x" type="math">1 2</list></case>
      <else><list name="x"><circle/><circle/></list></else>
    </conditionalContent>
    <p>$$f($cc.x)</p>
    <p>$cc.x</p>
expect:
    shows: "1, 2 ⟦⟧ ⟦e0094⟧"
    diagnostics:
        - { level: error, marks: "$cc.x", code: doenet-e0094 }
        - { level: error, marks: "$cc.x", code: doenet-e0094 }
```

```yaml case
name: a name a case declares only inside a nested conditional gives the shown list's items to a function
principle: CHOICES-1.8
doenetML: |
    <setup><function name="f" variables="x y">x+y</function></setup>
    <booleanInput name="b"/>
    <conditionalContent name="cc">
      <case condition="$b">
        <conditionalContent>
          <case condition="true"><list name="x" type="math">1 2</list></case>
        </conditionalContent>
      </case>
      <else><list name="x" type="math">3 4</list></else>
    </conditionalContent>
    <p>$$f($cc.x) | <evaluate function="$f" input="$cc.x"/></p>
expect:
    shows: "[false] 3, 4 7 | 7"
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1, 2 3 | 3"
expectedFailures:
    cells:
        ref: "#4598"
        reason: "a name a nested conditional holds is not counted for the branch holding it: e0093 at the reference"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0093 at "$cc.x"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 1 (setBoolean): unexpected error doenet-e0093 at "$cc.x"'
```

### CHOICES-1.8: a `<conditionalContent>` and a selection that picks one stand for what they show

**Rule.** A `<conditionalContent>`, and a selection written with no `numToSelect` or with
`numToSelect="1"`, is one shown thing: a reference to it is what it shows, and an index after it
reaches into that, as after a `<group>` of one (`$cc[2]` of a shown point `(1,2)` is `2`). Through
a branch holding several components an index is an error at load (CHOICES-1.5); through one
holding none, it names nothing. It is not a collection, and has no `numItems`. A selection made
with `extend` or `copy` of one that picks one, writing no `numToSelect` of its own, picks one too.
A selection with any other `numToSelect`, a literal or a reference, is a collection of its picks
(LISTS-1.3). Which of these a tag is comes from what is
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

**Status.** Known violations: #2674 (`$cc.numItems` is a warning and a blank), #4447 (the cells core
refuses a `<conditionalContent>` among a `<choiceInput>`'s choices).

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

```yaml case
principle: PLACEMENT-1.1
name: a reference to a conditional shows what it shows, text and references included
doenetML: |
    <setup><text name="animal1">fox</text><text name="verb1">jumps</text><text name="animal2">elephant</text><text name="verb2">trumpets</text></setup>
    <mathInput name="n" />
    <p name="pa">a: <conditionalContent name="cc"><case condition="$n > 0">The $animal1 $verb1.</case><else>The $animal2 $verb2.</else></conditionalContent></p>
    <p name="pa1">a1: $cc</p>
    <p name="pb1">b1: <text extend="$cc[1]" /></p>
expect:
    shows: "[] a: The elephant trumpets. a1: The elephant trumpets. b1: ⟦e0095⟧"
    references:
        - { ref: $pa.text, value: "a: The elephant trumpets." }
        - { ref: $pa1.text, value: "a1: The elephant trumpets." }
        - { ref: $pb1.text, value: "b1: " }
    diagnostics:
        - { level: error, marks: "$cc[1]", code: doenet-e0095 }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] a: The fox jumps. a1: The fox jumps. b1: ⟦e0095⟧"
          references:
              - { ref: $pa.text, value: "a: The fox jumps." }
              - { ref: $pa1.text, value: "a1: The fox jumps." }
              - { ref: $pb1.text, value: "b1: " }
          diagnostics:
              - { level: error, marks: "$cc[1]", code: doenet-e0095 }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] a: The elephant trumpets. a1: The elephant trumpets. b1: ⟦e0095⟧"
          references:
              - { ref: $pa.text, value: "a: The elephant trumpets." }
              - { ref: $pa1.text, value: "a1: The elephant trumpets." }
              - { ref: $pb1.text, value: "b1: " }
          diagnostics:
              - { level: error, marks: "$cc[1]", code: doenet-e0095 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error on a tag made from a reference is marked at the tag"
        fails:
            - 'after the load: no error at "$cc[1]"'
            - 'after the load: unexpected error doenet-e0095 at "<text extend=\"$cc[1]\" />"'
            - 'after step 1 (typeMath): no error at "$cc[1]"'
            - 'after step 1 (typeMath): unexpected error doenet-e0095 at "<text extend=\"$cc[1]\" />"'
            - 'after step 2 (typeMath): no error at "$cc[1]"'
            - 'after step 2 (typeMath): unexpected error doenet-e0095 at "<text extend=\"$cc[1]\" />"'
    cells:
        ref: "#3015, #3837"
        reason: "a bare reference to a <conditionalContent> is refused, and a <p> has no text property"
        fails:
            - "after the load: shows"
            - "after the load: $pa.text is"
            - "after the load: $pa1.text is"
            - "after the load: $pb1.text is"
            - 'after the load: unexpected error cells-banned at "$cc"'
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): $pa.text is"
            - "after step 1 (typeMath): $pa1.text is"
            - "after step 1 (typeMath): $pb1.text is"
            - 'after step 1 (typeMath): unexpected error cells-banned at "$cc"'
            - "after step 2 (typeMath): shows"
            - "after step 2 (typeMath): $pa.text is"
            - "after step 2 (typeMath): $pa1.text is"
            - "after step 2 (typeMath): $pb1.text is"
            - 'after step 2 (typeMath): unexpected error cells-banned at "$cc"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"pa\">a: <conditionalContent name=\"cc\"><case condition=\"$n > 0\">The $animal1 $verb1.</case><else>The $animal2 $verb2.</else></conditionalContent></p>"'
            - 'after step 1 (typeMath): unexpected warning cells-unsupported at "<p name=\"pa\">a: <conditionalContent name=\"cc\"><case condition=\"$n > 0\">The $animal1 $verb1.</case><else>The $animal2 $verb2.</else></conditionalContent></p>"'
            - 'after step 2 (typeMath): unexpected warning cells-unsupported at "<p name=\"pa\">a: <conditionalContent name=\"cc\"><case condition=\"$n > 0\">The $animal1 $verb1.</case><else>The $animal2 $verb2.</else></conditionalContent></p>"'
```

```yaml case
principle: LISTS-1.3
name: "numToSelect written as 01 is a collection, so a math made from it is an error"
doenetML: <select name="s" numToSelect="01"><option><math>1</math></option><option><math>1</math></option></select><math extend="$s"/><selectFromSequence name="t" numToSelect="01" from="1" to="1"/><math extend="$t"/>
expect:
  shows: "1 ⟦e0064⟧ 1 ⟦e0064⟧"
  diagnostics:
    - { level: error, marks: <math extend="$s"/>, code: doenet-e0064 }
    - { level: error, marks: <math extend="$t"/>, code: doenet-e0064 }
expectedFailures:
  cells:
    ref: "#3860"
    reason: 'numToSelect="01" picks one: the math made from it takes the pick, with no error'
    fails:
      - "after the load: shows"
      - 'after the load: no error at "<math extend=\"$s\"/>"'
```

```yaml case
principle: LISTS-1.3
name: "numToSelect written as 1 with blanks picks one"
doenetML: <select name="s" numToSelect=" 1 "><option><math>1</math></option></select><math extend="$s"/>
expect:
  shows: "1 1"
```

```yaml case
principle: LISTS-1.3
name: "a selectFromSequence with no numToSelect, and a copy of it, pick one"
doenetML: <selectFromSequence name="s" from="1" to="1"/><math extend="$s"/><selectFromSequence name="t" copy="$s"/><math extend="$t"/>
expect:
  shows: "1 1 1 1"
expectedFailures:
  cells:
    ref: "#3861"
    reason: "a math made from a <selectFromSequence> is an error (e0065)"
    fails:
      - "after the load: shows"
      - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$s\"/>"'
      - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$t\"/>"'
```

```yaml case
name: content a conditional shows, beside another argument, is a blank with a warning at the reference
principle: LISTS-1.7
doenetML: |
    <setup><function name="f" variables="x y">x+y</function></setup>
    <conditionalContent name="cc"><case condition="true"><p>hi</p></case></conditionalContent>
    <p>$$f($cc, 1) | <evaluate function="$f" input="$cc 1"/></p>
expect:
    shows: "hi ＿ + 1 | ＿ + 1"
    diagnostics:
        - { level: warning, marks: "$cc", quotes: ["$cc"], code: doenet-w0203 }
        - { level: warning, marks: "$cc", quotes: ["$cc"], code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4581"
        reason: "a function given a conditionalContent is refused (cells-no-default-prop)"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$cc" quoting ["$cc"]'
            - 'after the load: no warning at "$cc" quoting ["$cc"]'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cc, 1)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$cc 1\"/>"'
```

```yaml case
name: a conditional given to a function stands for what it shows, as in an evaluate, as it changes
principle: LISTS-1.7
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="g">x+1</function></setup>
    <booleanInput name="b"/><booleanInput name="c"/>
    <conditionalContent name="cc">
      <case condition="$b"><list>1 2</list></case>
      <case condition="$c"></case>
      <else><math>5</math></else>
    </conditionalContent>
    <p>$$f($cc) | <evaluate function="$f" input="$cc"/> | $$g($cc) | <evaluate function="$g" input="$cc"/> | $$f($cc, 7)</p>
expect:
    shows: "[false][false] 5 ＿ | ＿ | 6 | 6 | 12"
    diagnostics:
        - { level: info, marks: "$$f($cc)", code: doenet-w0249 }
        - { level: info, marks: "<evaluate function=\"$f\" input=\"$cc\"/>", code: doenet-w0249 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true][false] 1, 2 3 | 3 | ＿ | ＿ | ＿"
          diagnostics:
              - { level: info, marks: "$$g($cc)", code: doenet-w0249 }
              - { level: info, marks: "<evaluate function=\"$g\" input=\"$cc\"/>", code: doenet-w0249 }
              - { level: info, marks: "$$f($cc, 7)", code: doenet-w0249 }
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[false][false] 5 ＿ | ＿ | 6 | 6 | 12"
          diagnostics:
              - { level: info, marks: "$$f($cc)", code: doenet-w0249 }
              - { level: info, marks: "<evaluate function=\"$f\" input=\"$cc\"/>", code: doenet-w0249 }
    - do: setBoolean
      name: c
      value: true
      expect:
          shows: "[false][true] ＿ | ＿ | ＿ | ＿ | ＿"
          diagnostics:
              - { level: info, marks: "$$f($cc)", code: doenet-w0249 }
              - { level: info, marks: "<evaluate function=\"$f\" input=\"$cc\"/>", code: doenet-w0249 }
              - { level: info, marks: "$$g($cc)", code: doenet-w0249 }
              - { level: info, marks: "<evaluate function=\"$g\" input=\"$cc\"/>", code: doenet-w0249 }
              - { level: info, marks: "$$f($cc, 7)", code: doenet-w0249 }
    - do: setBoolean
      name: c
      value: false
      expect:
          shows: "[false][false] 5 ＿ | ＿ | 6 | 6 | 12"
          diagnostics:
              - { level: info, marks: "$$f($cc)", code: doenet-w0249 }
              - { level: info, marks: "<evaluate function=\"$f\" input=\"$cc\"/>", code: doenet-w0249 }
expectedFailures:
    cells:
        ref: "#4581"
        reason: "a function given a conditionalContent is refused (cells-no-default-prop)"
        fails:
            - 'after the load: shows'
            - 'after the load: no info at "$$f($cc)"'
            - 'after the load: no info at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cc)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$g($cc)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$g\" input=\"$cc\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cc, 7)"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 1 (setBoolean): no info at "$$g($cc)"'
            - 'after step 1 (setBoolean): no info at "<evaluate function=\"$g\" input=\"$cc\"/>"'
            - 'after step 1 (setBoolean): no info at "$$f($cc, 7)"'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "$$f($cc)"'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "$$g($cc)"'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$g\" input=\"$cc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "$$f($cc, 7)"'
            - 'after step 2 (setBoolean): shows'
            - 'after step 2 (setBoolean): no info at "$$f($cc)"'
            - 'after step 2 (setBoolean): no info at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-no-default-prop at "$$f($cc)"'
            - 'after step 2 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-no-default-prop at "$$g($cc)"'
            - 'after step 2 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$g\" input=\"$cc\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-no-default-prop at "$$f($cc, 7)"'
            - 'after step 3 (setBoolean): shows'
            - 'after step 3 (setBoolean): no info at "$$f($cc)"'
            - 'after step 3 (setBoolean): no info at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after step 3 (setBoolean): no info at "$$g($cc)"'
            - 'after step 3 (setBoolean): no info at "<evaluate function=\"$g\" input=\"$cc\"/>"'
            - 'after step 3 (setBoolean): no info at "$$f($cc, 7)"'
            - 'after step 3 (setBoolean): unexpected error cells-no-default-prop at "$$f($cc)"'
            - 'after step 3 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-no-default-prop at "$$g($cc)"'
            - 'after step 3 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$g\" input=\"$cc\"/>"'
            - 'after step 3 (setBoolean): unexpected error cells-no-default-prop at "$$f($cc, 7)"'
            - 'after step 4 (setBoolean): shows'
            - 'after step 4 (setBoolean): no info at "$$f($cc)"'
            - 'after step 4 (setBoolean): no info at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-no-default-prop at "$$f($cc)"'
            - 'after step 4 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-no-default-prop at "$$g($cc)"'
            - 'after step 4 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$g\" input=\"$cc\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-no-default-prop at "$$f($cc, 7)"'
```

```yaml case
name: a conditional given to a function stands for what it shows when nested, through a reload; a case of several is a blank with a warning
principle: [LISTS-1.7, LISTS-2.4]
doenetML: |
    <setup><function name="f2" variables="x y">x+y</function><function name="f3" variables="x y z">x+y+z</function></setup>
    <booleanInput name="b"/><booleanInput name="c"/>
    <conditionalContent name="cc">
      <case condition="$b">
        <conditionalContent>
          <case condition="$c"><list>1 2</list></case>
          <else><math>10</math></else>
        </conditionalContent>
      </case>
      <else><list type="math">3 4</list></else>
    </conditionalContent>
    <conditionalContent name="mix">
      <case condition="$c"><math>1</math><list>2 3</list></case>
      <else><math>5</math> <math>6</math> <math>7</math></else>
    </conditionalContent>
    <p>$$f2($cc) | <evaluate function="$f2" input="$cc"/> | $$f3($mix) | <evaluate function="$f3" input="$mix"/></p>
expect:
    shows: "[false][false] 3, 4 5 6 7 7 | 7 | ＿ | ＿"
    diagnostics:
        - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
        - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true][false] 10 5 6 7 ＿ | ＿ | ＿ | ＿"
          diagnostics:
              - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
              - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
              - { level: info, marks: "$$f2($cc)", code: doenet-w0249 }
              - { level: info, marks: "<evaluate function=\"$f2\" input=\"$cc\"/>", code: doenet-w0249 }
    - do: setBoolean
      name: c
      value: true
      expect:
          shows: "[true][true] 1, 2 12, 3 3 | 3 | ＿ | ＿"
          diagnostics:
              - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
              - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
    - do: reload
      expect:
          shows: "[true][true] 1, 2 12, 3 3 | 3 | ＿ | ＿"
          diagnostics:
              - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
              - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[false][true] 3, 4 12, 3 7 | 7 | ＿ | ＿"
          diagnostics:
              - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
              - { level: warning, marks: "$mix", quotes: ["$mix"], code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4581"
        reason: "a function given a conditionalContent is refused (cells-no-default-prop)"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$mix" quoting ["$mix"]'
            - 'after the load: no warning at "$mix" quoting ["$mix"]'
            - 'after the load: unexpected error cells-no-default-prop at "$$f2($cc)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$f2\" input=\"$cc\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f3($mix)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$f3\" input=\"$mix\"/>"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 1 (setBoolean): no warning at "$mix" quoting ["$mix"]'
            - 'after step 1 (setBoolean): no warning at "$mix" quoting ["$mix"]'
            - 'after step 1 (setBoolean): no info at "$$f2($cc)"'
            - 'after step 1 (setBoolean): no info at "<evaluate function=\"$f2\" input=\"$cc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "$$f2($cc)"'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f2\" input=\"$cc\"/>"'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "$$f3($mix)"'
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f3\" input=\"$mix\"/>"'
            - 'after step 2 (setBoolean): shows'
            - 'after step 2 (setBoolean): no warning at "$mix" quoting ["$mix"]'
            - 'after step 2 (setBoolean): no warning at "$mix" quoting ["$mix"]'
            - 'after step 2 (setBoolean): unexpected error cells-no-default-prop at "$$f2($cc)"'
            - 'after step 2 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f2\" input=\"$cc\"/>"'
            - 'after step 2 (setBoolean): unexpected error cells-no-default-prop at "$$f3($mix)"'
            - 'after step 2 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f3\" input=\"$mix\"/>"'
            - 'after step 3 (reload): shows'
            - 'after step 3 (reload): no warning at "$mix" quoting ["$mix"]'
            - 'after step 3 (reload): no warning at "$mix" quoting ["$mix"]'
            - 'after step 3 (reload): unexpected error cells-no-default-prop at "$$f2($cc)"'
            - 'after step 3 (reload): unexpected error cells-no-default-prop at "<evaluate function=\"$f2\" input=\"$cc\"/>"'
            - 'after step 3 (reload): unexpected error cells-no-default-prop at "$$f3($mix)"'
            - 'after step 3 (reload): unexpected error cells-no-default-prop at "<evaluate function=\"$f3\" input=\"$mix\"/>"'
            - 'after step 4 (setBoolean): shows'
            - 'after step 4 (setBoolean): no warning at "$mix" quoting ["$mix"]'
            - 'after step 4 (setBoolean): no warning at "$mix" quoting ["$mix"]'
            - 'after step 4 (setBoolean): unexpected error cells-no-default-prop at "$$f2($cc)"'
            - 'after step 4 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f2\" input=\"$cc\"/>"'
            - 'after step 4 (setBoolean): unexpected error cells-no-default-prop at "$$f3($mix)"'
            - 'after step 4 (setBoolean): unexpected error cells-no-default-prop at "<evaluate function=\"$f3\" input=\"$mix\"/>"'
```

```yaml case
name: a conditional showing nothing gives no argument, one copied stands for what it shows, a one-pick select for its pick, a group of one list for the list; several shown are a blank
principle: [LISTS-1.7, LISTS-2.4, DIAGNOSTICS-2.1]
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="h" variables="x">x+1</function></setup>
    <conditionalContent name="none"><case condition="false"><math>1</math></case></conditionalContent>
    <conditionalContent name="cc"><case condition="true"><list>1 2</list></case></conditionalContent>
    <conditionalContent name="cc2" extend="$cc"/>
    <select name="s"><option><list>3 4</list></option></select>
    <group name="gr"><list>1 2</list></group>
    <conditionalContent name="two"><else><math>1</math><math>2</math></else></conditionalContent>
    <conditionalContent name="gtwo"><else><group><math>1</math><math>2</math></group></else></conditionalContent>
    <conditionalContent name="para"><else><p>q</p></else></conditionalContent>
    <p>$$f($none, 4) | <evaluate function="$f" input="$none 4"/> | $$f($cc2) | $$f($s) | <evaluate function="$f" input="$s"/> | $$h($gr) | $$f($two) | $$h($two) | $$f($gtwo) | $$h($gtwo) | $$f($para, 1)</p>
expect:
    shows: "1, 2 1, 2 3, 4 1, 2 12 12 q ＿ | ＿ | 3 | 7 | 7 | ＿ | ＿ | ＿ + 1 | ＿ | ＿ + 1 | ＿ + 1"
    diagnostics:
        - { level: warning, marks: "$two", quotes: ["$two"], code: doenet-w0203 }
        - { level: warning, marks: "$two", quotes: ["$two"], code: doenet-w0203 }
        - { level: warning, marks: "$gtwo", quotes: ["$gtwo"], code: doenet-w0203 }
        - { level: warning, marks: "$gtwo", quotes: ["$gtwo"], code: doenet-w0203 }
        - { level: warning, marks: "$para", quotes: ["$para"], code: doenet-w0203 }
        - { level: warning, marks: "$$f($none, 4)", code: doenet-w0249 }
        - { level: warning, marks: "<evaluate function=\"$f\" input=\"$none 4\"/>", code: doenet-w0249 }
        - { level: warning, marks: "$$h($gr)", code: doenet-w0249 }
expectedFailures:
    cells:
        ref: "#4534, #4581"
        reason: "a function given a conditionalContent, a group or a select is refused, and a conditionalContent with only an else is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$two" quoting ["$two"]'
            - 'after the load: no warning at "$two" quoting ["$two"]'
            - 'after the load: no warning at "$gtwo" quoting ["$gtwo"]'
            - 'after the load: no warning at "$gtwo" quoting ["$gtwo"]'
            - 'after the load: no warning at "$para" quoting ["$para"]'
            - 'after the load: no warning at "$$f($none, 4)"'
            - 'after the load: no warning at "<evaluate function=\"$f\" input=\"$none 4\"/>"'
            - 'after the load: no warning at "$$h($gr)"'
            - 'after the load: unexpected error cells-banned at "<conditionalContent name=\"cc2\" extend=\"$cc\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($none, 4)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$none 4\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$h($gr)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($two)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$h($two)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($gtwo)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$h($gtwo)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($para, 1)"'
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
Ideally a selection whose options or parameters read another selection is counted with it, so
that each variant is still a different combination. Where the combinations can't be counted,
variants aren't claimed to be unique, and naming variants then needs `numVariants`.

Today the count stops at these parameters: a reference in `to`, `from`, `numToSelect` or
`exclude`, even one that reads another selection; `excludeCombinations`, `selectWeight`,
`selectForVariants` and `coprime`, except a `coprime` that does nothing because every count the load
proves possible is 1. On a `<selectRandomNumbers>`, a reference in `numToSelect`
stops the count only for a discrete `type` (`discreteUniform`, `binomial`, `poisson`,
`hypergeometric`), whose values may repeat: a continuous `type` has no info. A selection whose parameter stops the count has an info at that selection, in plain words: some variants may repeat, quoting the parameter, with a link to the
page on unique variants (DIAGNOSTICS-2.1). Each such selection has its own info. `sort` doesn't stop
the count: sorted picks are combinations, which can be counted. A selection in error has no such
info: its error says enough.

Ideally nothing stops the count. The list says only where counting the combinations isn't built
yet: a stopped count, and its info, are not behavior to aim for, and no core should stop counting
to match the list. Counting more is always an improvement.

**Examples.**
| Written | Result |
|---|---|
| `<variantControl variantNames="apple banana cherry"/><select><option selectForVariants="apple">a</option><option selectForVariants="banana">b</option><option selectForVariants="cherry">c</option></select>` | shows `«v»`, with no error, in every variant; an info at the `<select>` that variants may repeat |

**Related.** CHOICES-1.6, CHOICES-2.9, CHOICES-2.11.

**Status.** Known violations: #2653 (variants named without `numVariants` are an error; a select
whose options depend on another selection claims more variants than it has), #3222 (the info's
wording and link), #3888 (one info in a document, at its first such selection only; an info for
`sort` and for a selection in error), #3932 (no info for a computed `numToSelect` on a
`<selectRandomNumbers>` of a discrete `type`).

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

```yaml case
name: sort doesn't stop the count, so a sorted selection has no info
doenetML: <selectFromSequence name="s" from="1" to="20" numToSelect="3" sort/>
variants: [1, 2]
expect: { shows: "«a»" }
expectedFailures:
    js:
        ref: "#3888"
        reason: "an info at the sorted selection that variants may repeat"
        fails:
            - 'after the load (variant 1): unexpected info doenet-i0031 at "<selectFromSequence name=\"s\"'
            - 'after the load (variant 2): unexpected info doenet-i0031 at "<selectFromSequence name=\"s\"'
```

```yaml case
name: coprime stops the count, and each selection with it has its own info
doenetML: <selectFromSequence name="s" from="2" to="20" numToSelect="2" coprime/><selectFromSequence name="t" from="30" to="60" numToSelect="2" coprime/>
variants: [1, 2]
expect:
    shows: "«a» «b»"
    diagnostics:
        - { level: info, marks: '<selectFromSequence name="s" from="2" to="20" numToSelect="2" coprime/>' }
        - { level: info, marks: '<selectFromSequence name="t" from="30" to="60" numToSelect="2" coprime/>' }
expectedFailures:
    js:
        ref: "#3888"
        reason: "one info in the document, at its first such selection only"
        fails:
            - 'after the load (variant 1): no info at "<selectFromSequence name=\"t\"'
            - 'after the load (variant 2): no info at "<selectFromSequence name=\"t\"'
    cells:
        ref: "#3222"
        reason: "no info that some variants may repeat"
        fails:
            - 'after the load (variant 1): no info at "<selectFromSequence name=\"s\"'
            - 'after the load (variant 1): no info at "<selectFromSequence name=\"t\"'
            - 'after the load (variant 2): no info at "<selectFromSequence name=\"s\"'
            - 'after the load (variant 2): no info at "<selectFromSequence name=\"t\"'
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
- Samplers and `resample()`: a case states that draws changed with `«≠a»` (see the README),
  only where a repeat of the text shown is negligible by chance (several draws, or draws from a
  continuous range shown to enough digits) or impossible by a principle, such as unique variants.
