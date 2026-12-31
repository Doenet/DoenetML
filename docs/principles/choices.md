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

**Status.** Known violation: #5046 (on the JavaScript core, a repeat over the list a condition shows
draws again when the condition switches).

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
doenetML: <mathInput name="mi" prefill="x"/><select><option><p>a $mi</p></option><option><p>b $mi</p></option></select><p><select numToSelect="3" withReplacement><option>$mi</option></select></p>
variants: [1, 2]
expect: { shows: "[x] «o» x x, x, x" }
steps:
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[y] «o» y y, y, y" }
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
```

```yaml case
principle: CHOICES-2.3
name: an extend of what holds a repeat of selects, and an extend of that, show the same picks as the iterations come and go
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><sequence length="$n" name="s"/></setup>
    <p name="p1"><repeat for="$s">|<select type="number">1 2 3 4 5 6 7 8 9 10 11 12</select></repeat></p>
    <p extend="$p1" name="p3"/>
    <p extend="$p3"/>
expect: { shows: "[1] |«a» |«a» |«a»", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b» |«a», |«b» |«a», |«b»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
principle: CHOICES-2.3
name: a reference to a repeat of selects, an extend of what holds it, and an extend of that, show the same picks as the iterations come and go
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><sequence length="$n" name="s"/></setup>
    <p><repeat name="r" for="$s">|<select type="number">1 2 3 4 5 6 7 8 9 10 11 12</select></repeat></p>
    <p name="p2">$r</p>
    <p extend="$p2" name="p4"/>
    <p extend="$p4"/>
expect: { shows: "[1] |«a» |«a» |«a» |«a»", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c» |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b» |«a», |«b» |«a», |«b» |«a», |«b»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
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
```

```yaml case
name: an extend of a select whose picks hold a repeat of selects shows the same picks
variants: [1, 2]
doenetML: |
    <select name="o" numToSelect="2" withReplacement>
      <option><p>|<repeat for="2 3" valueName="x"><select numToSelect="2"><option><number>$x^2</number></option><option><number>$x^3</number></option></select></repeat>|</p></option>
    </select>
    <select extend="$o"/>
expect: { shows: "|«a»||«b»| |«a»||«b»|" }
```

```yaml case
name: extends of a prime selection, of an extend and of a paragraph holding it show the same picks, sorted with replacement too
variants: [1, 2]
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p name="p1"><selectPrimeNumbers name="a" to="100"/> <selectPrimeNumbers name="b" to="100" numToSelect="20" withReplacement sort="increasing"/></p>
    <p><selectPrimeNumbers extend="$a" name="a2"/> <selectPrimeNumbers extend="$a2"/> <selectPrimeNumbers extend="$b"/></p>
    <p extend="$p1" name="p2"/>
    <p extend="$p2"/>
    <p><boolean>$b[1] &lt;= $b[2] and $b[2] &lt;= $b[3] and $b[3] &lt;= $b[4] and $b[4] &lt;= $b[5] and $b[5] &lt;= $b[6] and $b[6] &lt;= $b[7] and $b[7] &lt;= $b[8] and $b[8] &lt;= $b[9] and $b[9] &lt;= $b[10] and $b[10] &lt;= $b[11] and $b[11] &lt;= $b[12] and $b[12] &lt;= $b[13] and $b[13] &lt;= $b[14] and $b[14] &lt;= $b[15] and $b[15] &lt;= $b[16] and $b[16] &lt;= $b[17] and $b[17] &lt;= $b[18] and $b[18] &lt;= $b[19] and $b[19] &lt;= $b[20]</boolean></p>
expect: { shows: "«a» «b» «a» «a» «b» «a» «b» «a» «b» true" }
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
    diagnostics:
        - { level: info, marks: '<sampleRandomNumbers name="a" type="normalMixture" means="0 $ni" standardDeviations="0" numSamples="3"/>' }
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
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<sampleRandomNumbers name=\"a\" type=\"normalMixture\" means=\"0 $ni\" standardDeviations=\"0\" numSamples=\"3\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<sampleRandomNumbers name=\"a\" type=\"normalMixture\" means=\"0 $ni\" standardDeviations=\"0\" numSamples=\"3\"/>"'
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
    diagnostics:
        - { level: info, marks: '<sampleRandomNumbers name="a" type="logNormal" logMean="$m" logStandardDeviation="0" numSamples="2"/>' }
        - { level: info, marks: '<sampleRandomNumbers name="b" type="binomial" numTrials="$n" probability="0.5" numSamples="2"/>' }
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
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<sampleRandomNumbers name=\"a\" type=\"logNormal\" logMean=\"$m\" logStandardDeviation=\"0\" numSamples=\"2\"/>"'
            - 'no info at "<sampleRandomNumbers name=\"b\" type=\"binomial\" numTrials=\"$n\" probability=\"0.5\" numSamples=\"2\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<sampleRandomNumbers name=\"a\" type=\"logNormal\" logMean=\"$m\" logStandardDeviation=\"0\" numSamples=\"2\"/>"'
            - 'no info at "<sampleRandomNumbers name=\"b\" type=\"binomial\" numTrials=\"$n\" probability=\"0.5\" numSamples=\"2\"/>"'
```

```yaml case
name: a sampler draws again when what it reads changes, and a reload keeps the draws
doenetML: |
    <mathInput name="n" prefill="2"/><mathInput name="m" prefill="10"/>
    <p>|<sampleRandomNumbers name="s" to="$m" numSamples="$n"/>|</p>
    <p>$s.numItems <boolean><min>$s</min> >= 0 and <max>$s</max> < $m</boolean></p>
expect: { shows: "[2] [10] |«a»| 2 true", diagnostics: [{ level: info, marks: 'numSamples="$n"' }, { level: info, marks: '<min>$s</min>' }, { level: info, marks: '<max>$s</max>' }] }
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
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "numSamples=\"$n\""'
            - 'no info at "<min>$s</min>"'
            - 'no info at "<max>$s</max>"'
    cells:
        ref: "#5180, #4235"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numSamples=\"$n\""'
            - 'no info at "<min>$s</min>"'
            - 'no info at "<max>$s</max>"'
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

**Status.** Known violations: #2578, #5339 (the JavaScript core: a selection that reads the value of a
repeat over a `<selectFromSequence>` of one value is an error), #5345 (the cells core: no error for
some parameters that read what a reader can change), #5346 (the cells core: an error where a
parameter reads the value of a repeat over a written list, or a number a point outside a graph reads),
#5805 (the cells core: an option's `selectWeight` written as a reference is an error).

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
```

```yaml case
name: a selection can't read what a reader can drag
doenetML: <graph><point name="P">(3,2)</point></graph><selectFromSequence from="1" to="$P.x"/>
expect:
    shows: "[graph] ⟦e0070⟧"
    diagnostics:
        - { level: error, marks: to="$P.x", code: doenet-e0070 }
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
    shows: "[10] [0.5] ⟦e0070⟧ ⟦e0070⟧ ⟦e0070⟧ ⟦e0070⟧⟦e0070⟧⟦e0070⟧ ⟦e0070⟧ ⟦e0070⟧ ⟦e0070⟧⟦e0070⟧"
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
        reason: "only the first parameter that reads an input is an error, with the one box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "standardDeviations=\"0 $m\""'
            - 'after the load: no error at "weights=\"1 $m\""'
            - 'after the load: no error at "logStandardDeviation=\"$sd\""'
    cells:
        ref: "#3075"
        reason: "one error box for the errors of a selection that isn't made, however many they are"
        fails:
            - "after the load: shows"
```

```yaml case
name: the to of a selectRandomNumbers from an input is an error at to
doenetML: <mathInput prefill="10" name="m"/><p><selectRandomNumbers to="$m"/></p>
expect:
    shows: "[10] ⟦e0070⟧"
    diagnostics:
        - { level: error, marks: to="$m", code: doenet-e0070 }
```

```yaml case
name: the numToSelect of a selectRandomNumbers from an input is an error at numToSelect
doenetML: <mathInput prefill="2" name="n"/><p><selectRandomNumbers numToSelect="$n"/></p>
expect:
    shows: "[2] ⟦e0070⟧"
    diagnostics:
        - { level: error, marks: numToSelect="$n", code: doenet-e0070 }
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
    shows: "[2] [3] a⟦e0070⟧⟦e0070⟧b c⟦e0070⟧⟦e0070⟧d"
    diagnostics:
        - { level: error, marks: length="$m", code: doenet-e0070 }
        - { level: error, marks: numToSelect="$n", code: doenet-e0070 }
        - { level: error, marks: to="$m", code: doenet-e0070 }
        - { level: error, marks: numToSelect="$n", code: doenet-e0070 }
expectedFailures:
    js:
        ref: "#3919"
        reason: "an error at length and at to, none at numToSelect, so one box for each selection"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numToSelect=\"$n\""'
    cells:
        ref: "#3075"
        reason: "one error box for the two errors of a selection that isn't made"
        fails:
            - "after the load: shows"
```

```yaml case
name: a parameter that reads an input, a slider, a code editor or an orbital diagram input, by itself, through a number, an index or a value name, is an error at it, in every variant
doenetML: |
    <variantControl uniqueVariants="false"/><mathInput name="n" prefill="2"/><slider name="sl" from="10" to="20" step="1"/><codeEditor name="ce" prefill="3"/><orbitalDiagramInput name="o"/><setup><number name="m">$n + 1</number><list name="l" type="number">3 4 5</list></setup>
    <p name="p"><select numToSelect="$n">u v w</select><selectFromSequence to="$n.value"/><selectFromSequence to="10" exclude="$m"/><selectPrimeNumbers to="$sl"/><selectFromSequence to="$ce"/><selectFromSequence to="$o.numRows"/><selectFromSequence to="$l[$n]"/><select><option selectWeight="$n">u</option><option>v</option></select></p>
    <p name="q"><repeatForSequence from="$n" to="4" valueName="v"><selectFromSequence to="$v"/></repeatForSequence><repeat for="$n" valueName="w"><selectFromSequence to="$w"/></repeat></p>
variants: [1, 2]
expect:
    showsOf: [{ name: p, shows: "⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'numToSelect="$n"', quotes: ["$n", "`<mathInput>`"] }
        - { level: error, marks: 'to="$n.value"', quotes: ["$n.value", "`<mathInput>`"] }
        - { level: error, marks: 'exclude="$m"', quotes: ["$m", "`<mathInput>`"] }
        - { level: error, marks: 'to="$sl"', quotes: ["$sl", "`<slider>`"] }
        - { level: error, marks: 'to="$ce"', quotes: ["$ce", "`<codeEditor>`"] }
        - { level: error, marks: 'to="$o.numRows"', quotes: ["$o.numRows", "`<orbitalDiagramInput>`"] }
        - { level: error, marks: 'to="$l[$n]"', quotes: ["$l[$n]", "`<mathInput>`"] }
        - { level: error, marks: 'selectWeight="$n"', quotes: ["$n", "`<mathInput>`"] }
        - { level: error, marks: 'to="$v"', quotes: ["$v", "`<mathInput>`"] }
        - { level: error, marks: 'to="$w"', quotes: ["$w", "`<mathInput>`"] }
        - { level: info, marks: 'from="$n"' }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$n\""'
    cells:
        ref: "#3798, #3896, #5345"
        reason: "no info at load where a reader could cause it, the error for a selectWeight is at the whole select, and the one for an index quotes the list alone"
        fails:
            - 'no error at "to=\"$l[$n]\""'
            - 'no error at "selectWeight=\"$n\""'
            - 'no info at "from=\"$n\""'
            - 'unexpected error doenet-e0070 at "to=\"$l[$n]\""'
            - 'unexpected error cells-banned at "<select><option selectWeight=\"$n\">u</option><option>v</option></select>"'
```

```yaml case
name: a parameter that reads a number a dragged point, an input or an action writes, or an answer's credit, is an error at it
doenetML: |
    <setup><number name="a">3</number><number name="k">2</number><number name="u">3</number></setup><graph><point>($a, 2)</point><number name="g">3</number><point>($g, 2)</point><point name="P">(3, 4)</point><m>$P</m></graph><mathInput bindValueTo="$k"/><updateValue target="$u" newValue="$u+1"/><point name="Q">(3, 4)</point><graph>$Q</graph>
    <answer name="ans"><mathInput/><award>1</award></answer><section name="sec"><answer><mathInput/><award>1</award></answer></section>
    <p name="p"><selectRandomNumbers type="gaussian" mean="$a"/><selectRandomNumbers numToSelect="$k"/><selectFromSequence to="$u"/><selectFromSequence to="$g"/><selectFromSequence to="$P.x"/><selectFromSequence to="$Q.x"/><selectPrimeNumbers numToSelect="$ans.creditAchieved"/><selectFromSequence to="$sec.creditAchieved"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'mean="$a"', quotes: ["$a"] }
        - { level: error, marks: 'numToSelect="$k"', quotes: ["$k"] }
        - { level: error, marks: 'to="$u"', quotes: ["$u"] }
        - { level: error, marks: 'to="$g"', quotes: ["$g"] }
        - { level: error, marks: 'to="$P.x"', quotes: ["$P.x"] }
        - { level: error, marks: 'to="$Q.x"', quotes: ["$Q.x"] }
        - { level: error, marks: 'numToSelect="$ans.creditAchieved"', quotes: ["$ans.creditAchieved"] }
        - { level: error, marks: 'to="$sec.creditAchieved"', quotes: ["$sec.creditAchieved"] }
expectedFailures:
    cells:
        ref: "#5345"
        reason: "a numToSelect an input is bound to is no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "numToSelect=\"$k\""'
```

```yaml case
name: a parameter that reads the axis of a graph a reader pans, or of a fixed one whose limit an input gives or an extend of which is panned, is an error at it
doenetML: |
    <mathInput name="mi" prefill="7"/><graph name="g"/><graph name="f" fixAxes xMax="$mi"/><graph name="h" fixAxes xMax="7"/><graph extend="$h" fixAxes="false"/><graph name="e0" xMax="7"/><graph name="e" extend="$e0" fixAxes/><graph name="i" identicalAxisScales/>
    <p name="p"><selectFromSequence to="$g.xMax"/><selectFromSequence to="$f.xMax"/><selectRandomNumbers type="gaussian" mean="$h.xMax"/><selectRandomNumbers type="gaussian" mean="$e.xMax"/><selectRandomNumbers type="gaussian" mean="$i.aspectRatio"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧" }]
    diagnostics:
        - { level: info, marks: 'xMax="$mi"' }
        - { level: error, marks: 'to="$g.xMax"', quotes: ["$g.xMax", "`<graph>`"] }
        - { level: error, marks: 'to="$f.xMax"', quotes: ["$f.xMax"] }
        - { level: error, marks: 'mean="$h.xMax"', quotes: ["$h.xMax"] }
        - { level: error, marks: 'mean="$e.xMax"', quotes: ["$e.xMax"] }
        - { level: error, marks: 'mean="$i.aspectRatio"', quotes: ["$i.aspectRatio"] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "xMax=\"$mi\""'
    cells:
        ref: "#5345"
        reason: "the axis an extend pans is no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "mean=\"$h.xMax\""'
```

```yaml case
name: a parameter that reads a section's number an input can change is an error at it
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="2"/><section><repeatForSequence length="$n"><subsection/></repeatForSequence><subsection name="s3"/></section><div><conditionalContent condition="$b"><section/></conditionalContent></div><section name="s1"><subsection name="s2" includeParentNumber="$b"/></section><section><subsection name="s4" includeParentNumber/></section>
    <p name="p"><selectRandomNumbers type="gaussian" mean="$s1.sectionNumber"/><selectFromSequence to="$s2.sectionNumber"/><selectFromSequence to="$s3.sectionNumber"/><selectRandomNumbers type="gaussian" mean="$s4.sectionNumber"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧⟦⟧⟦⟧⟦⟧" }]
    diagnostics:
        - { level: info, marks: 'length="$n"' }
        - { level: error, marks: 'mean="$s1.sectionNumber"', quotes: ["$s1.sectionNumber"] }
        - { level: error, marks: 'to="$s2.sectionNumber"', quotes: ["$s2.sectionNumber"] }
        - { level: error, marks: 'to="$s3.sectionNumber"', quotes: ["$s3.sectionNumber"] }
        - { level: error, marks: 'mean="$s4.sectionNumber"', quotes: ["$s4.sectionNumber"] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "length=\"$n\""'
    cells:
        ref: "#3798, #5348"
        reason: "no info at load where a reader could cause it, and `includeParentNumber` from a value is refused"
        fails:
            - 'after the load: no info at "length=\"$n\""'
            - 'after the load: unexpected error cells-unsupported at "<subsection name=\"s2\" includeParentNumber=\"$b\"/>"'
```

```yaml case
name: a parameter that reads an anchor a reader drags, of a value, an input, a button or a math in a graph, or shared with one there, is an error at it
doenetML: |
    <setup><math name="q">(3, 0)</math><number name="n0">3</number><number name="n1" anchor="$q">1</number><math name="a">x</math><number name="t">3</number><math name="qt">(3, 0)</math></setup><number name="n4" extend="$n0"/>
    <graph><number name="n">3</number><number extend="$n4"/><number extend="$n1"/><mathInput name="mi"/><updateValue name="uv" target="$t" newValue="$t+1"/><m name="mm">x</m><list type="math">$a y</list><list name="ml" type="math"><math>x</math> y</list><text anchor="$qt">hi</text></graph><number name="n3" extend="$n"/>
    <p name="p"><selectRandomNumbers type="gaussian" mean="$n.anchor"/><selectRandomNumbers type="gaussian" mean="$n3.anchor"/><selectRandomNumbers type="gaussian" mean="$n0.anchor"/><selectFromSequence to="$q"/><selectRandomNumbers type="gaussian" mean="$mi.anchor"/><selectRandomNumbers type="gaussian" mean="$uv.anchor"/><selectRandomNumbers type="gaussian" mean="$mm.anchor"/><selectRandomNumbers type="gaussian" mean="$a.anchor"/><selectRandomNumbers type="gaussian" mean="$ml[1].anchor"/><selectFromSequence to="$qt"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'mean="$n.anchor"', quotes: ["$n.anchor"] }
        - { level: error, marks: 'mean="$n3.anchor"', quotes: ["$n3.anchor"] }
        - { level: error, marks: 'mean="$n0.anchor"', quotes: ["$n0.anchor"] }
        - { level: error, marks: 'to="$q"', quotes: ["$q"] }
        - { level: error, marks: 'mean="$mi.anchor"', quotes: ["$mi.anchor"] }
        - { level: error, marks: 'mean="$uv.anchor"', quotes: ["$uv.anchor"] }
        - { level: error, marks: 'mean="$mm.anchor"', quotes: ["$mm.anchor"] }
        - { level: error, marks: 'mean="$a.anchor"', quotes: ["$a.anchor"] }
        - { level: error, marks: 'mean="$ml[1].anchor"', quotes: ["$ml[1].anchor"] }
        - { level: error, marks: 'to="$qt"', quotes: ["$qt"] }
expectedFailures:
    cells:
        ref: "#5345"
        reason: "another error, at the whole tag"
        fails:
            - 'after the load: no error at "mean=\"$n.anchor\""'
            - 'after the load: no error at "mean=\"$n3.anchor\""'
            - 'after the load: no error at "mean=\"$n0.anchor\""'
            - 'after the load: no error at "mean=\"$mi.anchor\""'
            - 'after the load: no error at "mean=\"$uv.anchor\""'
            - 'after the load: no error at "mean=\"$mm.anchor\""'
            - 'after the load: no error at "mean=\"$a.anchor\""'
            - 'after the load: no error at "mean=\"$ml[1].anchor\""'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$n.anchor\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$n3.anchor\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$n0.anchor\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$mi.anchor\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$uv.anchor\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$mm.anchor\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$a.anchor\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$ml[1].anchor\"/>"'
```

```yaml case
name: a parameter that reads an anchor shared with one a reader drags through a copy, a list's entry, an iteration or an option is an error at it
doenetML: |
    <setup><math name="q">(3, 0)</math><number name="n0" anchor="$q">1</number><math name="q2">(3, 0)</math><repeat name="r" for="1"><number name="n">3</number></repeat><repeat name="r2" for="1"><number name="n" anchor="$q2">3</number></repeat></setup><graph><number copy="$n0"/><math name="a">x</math><number extend="$r[1].n"/><number extend="$r2[1].n"/></graph><setup><list name="ml" type="math">$a y</list></setup><select name="sl"><option><graph><number name="n">3</number></graph></option></select>
    <p name="p"><selectFromSequence to="$q"/><selectFromSequence to="$q2"/><selectRandomNumbers type="gaussian" mean="$ml[1].anchor"/><selectRandomNumbers type="gaussian" mean="$r[1].n.anchor"/><selectRandomNumbers type="gaussian" mean="$sl.n.anchor"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧⟦⟧⟦⟧⟦⟧⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'to="$q"', quotes: ["$q"] }
        - { level: error, marks: 'to="$q2"', quotes: ["$q2"] }
        - { level: error, marks: 'mean="$ml[1].anchor"', quotes: ["$ml[1].anchor"] }
        - { level: error, marks: 'mean="$r[1].n.anchor"', quotes: ["$r[1].n.anchor"] }
        - { level: error, marks: 'mean="$sl.n.anchor"', quotes: ["$sl.n.anchor"] }
expectedFailures:
    cells:
        ref: "#5345"
        reason: "another error, at the whole tag"
        fails:
            - 'after the load: no error at "mean=\"$ml[1].anchor\""'
            - 'after the load: no error at "mean=\"$r[1].n.anchor\""'
            - 'after the load: no error at "mean=\"$sl.n.anchor\""'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$ml[1].anchor\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$r[1].n.anchor\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<selectRandomNumbers type=\"gaussian\" mean=\"$sl.n.anchor\"/>"'
```

```yaml case
name: a parameter that reads a sampler, or a number made from one, is an error at it that names the sampler
doenetML: |
    <setup><sampleRandomNumbers name="r" from="1" to="10" numSamples="1"/><samplePrimeNumbers name="s" to="20"/><number name="m">$s + 1</number></setup>
    <p name="p"><selectFromSequence to="$r"/><select numToSelect="$m">a b c d e f</select></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'to="$r"', quotes: ["$r", "`<sampleRandomNumbers>`"] }
        - { level: error, marks: 'numToSelect="$m"', quotes: ["$m", "`<samplePrimeNumbers>`"] }
```

```yaml case
name: an extend or a copy of a selection in error has the source's error, reported once, and a reference to it or a property of it reports nothing more, before and after the input changes
principle: DIAGNOSTICS-2.4
doenetML: |
    <mathInput name="n" prefill="2"/><p name="p"><selectFromSequence name="a" to="$n"/>|<selectFromSequence extend="$a"/>|<selectFromSequence copy="$a"/>|<select name="s" numToSelect="$n">u v w</select></p><p name="q">$a|$a.value|$s|$s.numItems</p><p name="r"><number extend="$a"/>|<number extend="$a.value"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "＿|＿|＿|＿" }, { name: r, shows: "＿|＿" }]
    diagnostics:
        - { level: error, marks: 'to="$n"' }
        - { level: error, marks: 'numToSelect="$n"' }
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: n, shows: "[1]" }, { name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "＿|＿|＿|＿" }] } }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a number made from the selection in error shows NaN"
        fails:
            - 'after the load: r shows'
```

```yaml case
name: a parameter that reads an input is an error at load in a case not shown and in an option not picked, in every variant
principle: CHOICES-2.8
doenetML: |
    <variantControl uniqueVariants="false"/><mathInput name="n" prefill="2"/><booleanInput name="show"/><conditionalContent condition="$show"><select numToSelect="$n">u v w</select></conditionalContent><select><option>a</option><option><selectFromSequence to="$n"/></option></select><p name="after">after</p>
variants: [1, 2, 3, 4]
expect:
    showsOf: [{ name: after, shows: "after" }]
    diagnostics:
        - { level: error, marks: 'numToSelect="$n"' }
        - { level: error, marks: 'to="$n"' }
```

```yaml case
name: a parameter may read content that can't change, another selection, an iteration's index, or its value where the repeat's values can't change
doenetML: |
    <variantControl uniqueVariants="false"/><mathInput name="n" prefill="3"/><booleanInput name="b"/><setup><number name="k">3</number><selectFromSequence name="s0" from="3" to="3"/><number name="m">$s0 + 2</number></setup>
    <p name="p"><select numToSelect="$k" type="number">1 1 1</select>|<selectFromSequence from="5" to="$m"/>|<repeatForSequence to="$n" indexName="i"><selectFromSequence from="$i" to="$i"/></repeatForSequence>|<repeatForSequence from="2" to="$n" valueName="v"><selectFromSequence from="$v" to="$v"/></repeatForSequence></p><p name="q"><repeat for="2 3" valueName="v" hide="$b"><selectFromSequence from="$v" to="$v"/></repeat></p><p name="r"><repeat for="$s0" valueName="v"><selectFromSequence from="$v" to="$v"/></repeat></p><p name="s"><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="4" numDraws="$s0"/></p>
expect:
    showsOf: [{ name: p, shows: "1, 1, 1|5|1, 2, 3|2, 3" }, { name: q, shows: "2, 3" }, { name: r, shows: "3" }, { name: s, shows: "3" }]
    diagnostics:
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
expectedFailures:
    js:
        ref: "#3949, #5339"
        reason: "no info at load where a reader could cause it, and a repeat's value over a selection of one isn't read"
        fails:
            - 'after the load: r shows'
            - 'after the load: no info at "to=\"$n\""'
            - 'after the load: unexpected info doenet-i0014 at "<selectFromSequence from=\"$v\" to=\"$v\"/>"'
            - 'after the load: unexpected error doenet-e0036 at "<selectFromSequence from=\"$v\" to=\"$v\"/>"'
    cells:
        ref: "#3798, #5346"
        reason: "no info at load where a reader could cause it, and the value of a repeat over a written list is an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no info at "to=\"$n\""'
            - 'after the load: unexpected error doenet-e0074 at "from=\"$v\""'
```

```yaml case
name: a parameter may read a number that a prefill, a point outside a graph, a fixed point, a hide, a value placed in a graph, or a button's label or new value reads, and a text placed in a graph
doenetML: |
    <variantControl uniqueVariants="false"/><booleanInput name="b"/><setup><number name="k">3</number><number name="j">3</number></setup><mathInput prefill="$k"/><point>($j, 2)</point><number name="q">3</number><number name="h" hide="$b">3</number>
    <graph><point fixed>($k, 2)</point><number name="n">3</number><math>$k</math><text>$k</text><m>$k</m><md><mrow>$k</mrow></md><mathInput><label><number>$k</number></label></mathInput><updateValue target="$q" newValue="$k"><label>$k</label></updateValue><text name="tx">3</text></graph>
    <p name="p"><selectFromSequence from="3" to="$k"/> <selectFromSequence from="3" to="$j"/> <selectFromSequence from="3" to="$h"/> <selectFromSequence from="3" to="$n"/> <selectRandomNumbers type="discreteUniform" from="3" to="$tx"/></p>
expect: { showsOf: [{ name: p, shows: "3 3 3 3 3" }] }
expectedFailures:
    cells:
        ref: "#5342, #5346"
        reason: "a number a point outside a graph reads is an error, and a text is read as a wrong number"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0070 at "to=\"$j\""'
```

```yaml case
name: a parameter may read a graph's axis where its axes are fixed, by its own or its source's fixAxes or a fixed group, and a property no drag changes
doenetML: |
    <variantControl uniqueVariants="false"/><graph name="g0" fixAxes xMax="7"><point/></graph><graph name="g" extend="$g0"/><graph name="h" fixed yMin="-3"/><group fixed><graph name="i"/></group><graph name="j"><point/></graph>
    <p name="p"><selectRandomNumbers type="gaussian" mean="$g.xMax" standardDeviation="$g0.xMax"/> <selectRandomNumbers type="gaussian" mean="$h.yMin"/> <selectRandomNumbers type="gaussian" mean="$i.xMax"/> <selectRandomNumbers type="gaussian" mean="$j.aspectRatio"/></p>
expect: { diagnostics: [] }
```

```yaml case
name: a parameter may read an anchor no drag shares, of what a value in a graph gives its own anchor, reads a property or a list's entry of, or holds in a text
doenetML: |
    <variantControl uniqueVariants="false"/><setup><number name="n0" anchor="(5, 0)">3</number><math name="a" anchor="(5, 0)">x</math><math name="c" anchor="(5, 0)">x</math><list name="ml" type="math">x y</list></setup><graph><number extend="$n0" anchor="(1, 1)"/><math extend="$a.value"/><text><list type="math">$c y</list></text><math extend="$ml[1]"/><number name="n">3</number><text>x is <number name="inner" anchor="(5,0)">3</number></text></graph><setup><number name="n3" extend="$n" anchor="(1, 1)"/></setup>
    <p><selectRandomNumbers mean="$n0.anchor"/> <selectRandomNumbers mean="$a.anchor"/> <selectRandomNumbers mean="$c.anchor"/> <selectRandomNumbers mean="$ml[1].anchor"/> <selectRandomNumbers mean="$n3.anchor"/> <selectRandomNumbers mean="$inner.anchor"/></p>
expect:
    diagnostics:
        - { level: warning, marks: 'mean="$n0.anchor"' }
        - { level: warning, marks: 'mean="$a.anchor"' }
        - { level: warning, marks: 'mean="$c.anchor"' }
        - { level: warning, marks: 'mean="$ml[1].anchor"' }
        - { level: warning, marks: 'mean="$n3.anchor"' }
        - { level: warning, marks: 'mean="$inner.anchor"' }
expectedFailures:
    cells:
        ref: "#4378"
        reason: "an error at a property of a list's entry"
        fails:
            - 'after the load: unexpected error cells-path-too-deep at "$ml[1].anchor"'
```

```yaml case
name: a parameter may read a point whose label an input gives, a number placed in a graph in the same iteration, and an option may hold an input
doenetML: |
    <variantControl uniqueVariants="false"/><textInput name="t"/><graph><point name="P" fixed><label>$t</label>(3,1)</point></graph><repeat name="r" for="1" valueName="v"><graph><number name="k">3</number></graph><p name="q"><selectFromSequence from="3" to="$k"/></p></repeat>
    <p name="p"><select><option><mathInput prefill="1"/></option></select></p><p><selectRandomNumbers type="gaussian" mean="$P.x"/></p>
expect: { showsOf: [{ name: p, shows: "[1]" }, { name: "r[1].q", shows: "3" }] }
```

```yaml case
name: a selection's option takes no selectForVariants from a reference, an error at it, and the selection is made
principle: DIAGNOSTICS-2.8
doenetML: |
    <variantControl uniqueVariants="false"/><textInput name="t" prefill="a"/><p name="p"><select><option selectForVariants="$t">u</option><option>u</option></select></p>
expect:
    showsOf: [{ name: p, shows: "u ⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'selectForVariants="$t"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning, with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "selectForVariants=\"$t\""'
            - 'after the load: unexpected warning doenet-w0106 at "selectForVariants=\"$t\""'
    cells:
        ref: "#5234"
        reason: "no diagnostic"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "selectForVariants=\"$t\""'
```

```yaml case
name: a parameter may read a section's number that no input changes, whatever is in the section or how its title looks
doenetML: |
    <variantControl uniqueVariants="false"/><booleanInput name="b"/><section name="s1" includeAutoNumber="$b"><mathInput/></section><group><section/></group><conditionalContent condition="$b"><p>no section</p></conditionalContent><blockQuote><conditionalContent condition="$b"><section/></conditionalContent></blockQuote><section name="s2"/><conditionalContent condition="$b"><section/></conditionalContent>
    <p name="p"><selectRandomNumbers type="gaussian" mean="$s1.sectionNumber" standardDeviation="$s2.sectionNumber"/></p>
expect: { diagnostics: [] }
```

```yaml case
name: a parameter that reads a number an input or a spreadsheet's cell holds is an error at it
doenetML: |
    <setup><number name="n1">4</number><number name="n2">4</number><number name="n3">4</number></setup><mathInput>$n1</mathInput><mathInput><math>$n2</math></mathInput><spreadsheet><cell>$n3</cell></spreadsheet>
    <p><select numToSelect="$n1">u v w x y</select></p><p><select numToSelect="$n2">u v w x y</select></p><p><selectPrimeNumbers to="$n3"/></p>
expect:
    diagnostics:
        - { level: error, marks: 'numToSelect="$n1"' }
        - { level: error, marks: 'numToSelect="$n2"' }
        - { level: error, marks: 'to="$n3"' }
expectedFailures:
    cells:
        ref: "#5345"
        reason: "no error for the one a spreadsheet's cell holds"
        fails:
            - 'after the load: no error at "to=\"$n3\""'
            - 'after the load: unexpected info doenet-i0027 at "<selectPrimeNumbers to=\"$n3\"/>"'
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
expect: { shows: "[1] 7", diagnostics: [{ level: info, marks: 'to="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] 7, 7, 7" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
name: iterations an input adds later give no error where each can select over every index
principle: CHOICES-2.5
doenetML: |
    <variantControl uniqueVariants="false"/><mathInput name="n" prefill="0"/>
    <repeatForSequence name="r" to="$n" indexName="i"><selectFromSequence name="s" to="$i+1" numToSelect="2" hide/><p>$s.numItems</p></repeatForSequence>
expect:
    shows: "[0]"
    diagnostics:
        - { level: info, marks: 'to="$n"' }
steps:
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] 2 2 2" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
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

**Status.** Known violation: #5046 (on the JavaScript core, a repeat over the list a condition shows
draws again when the condition switches).

**Cases.**

```yaml case
principle: CHOICES-1.7
name: an iteration's selection depends only on its position
doenetML: <mathInput name="n" prefill="1"/><repeatForSequence to="$n">|<selectFromSequence from="1" to="1000"/></repeatForSequence>
expect: { shows: "[1] |«a»", diagnostics: [{ level: info, marks: 'to="$n"' }] }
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
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
principle: CHOICES-1.1
name: a selectRandomNumbers in an iteration keeps its values when the iteration is removed and made again
doenetML: |
    <mathInput name="n" prefill="0"/>
    <p name="p1"><repeatForSequence name="r" to="$n">|<selectRandomNumbers/></repeatForSequence></p>
    <p>$r</p>
expect: { shows: "[0]", diagnostics: [{ level: info, marks: 'to="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b» |«a», |«b»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: reload, expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
principle: CHOICES-1.1
name: a sampler in an iteration that reads nothing keeps its draw when the iteration is removed and made again
doenetML: |
    <mathInput name="n" prefill="0"/>
    <p name="p1"><repeatForSequence name="r" to="$n">|<sampleRandomNumbers/></repeatForSequence></p>
    <p>$r</p>
expect: { shows: "[0]", diagnostics: [{ level: info, marks: 'to="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b» |«a», |«b»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: reload, expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$n\""'
```

```yaml case
principle: CHOICES-1.1
name: a selectRandomNumbers and a sampler in an iteration of a repeat over a sequence keep their values when the iteration is removed and made again
doenetML: |
    <mathInput name="n" prefill="0"/>
    <setup><sequence name="seq" length="$n"/></setup>
    <p><repeat name="r" for="$seq">|<selectRandomNumbers/>/<sampleRandomNumbers/></repeat></p>
    <p>$r</p>
expect: { shows: "[0]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a»/«x» |«a»/«x»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a»/«x» |«a»/«x»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z»" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a»/«x», |«b»/«y» |«a»/«x», |«b»/«y»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z»" } }
    - { do: reload, expect: { shows: "[3] |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a select in an iteration keeps its pick as the iterations come and go
doenetML: |
    <mathInput name="n" prefill="1"/>
    <setup><sequence length="$n" name="s"/></setup>
    <p><repeat for="$s">|<select type="number">1 2 3 4 5 6 7 8 9 10 11 12</select></repeat></p>
expect: { shows: "[1] |«a»", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b»" } }
    - { do: typeMath, name: n, value: "4", expect: { shows: "[4] |«a», |«b», |«c», |«d»" } }
    - { do: reload, expect: { shows: "[4] |«a», |«b», |«c», |«d»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: selections in a repeat over a sequence from an input, a reference to it, and extends of extends keep their picks as the iterations come and go
doenetML: |
    <mathInput name="n" prefill="0"/>
    <setup><sequence length="$n" name="s"/></setup>
    <p name="p1"><repeat name="r" for="$s">|<selectFromSequence to="100"/></repeat></p>
    <p name="p2">$r</p>
    <p extend="$p1" name="p3"/>
    <p extend="$p2" name="p4"/>
    <p extend="$p3"/>
    <p extend="$p4"/>
expect: { shows: "[0]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a» |«a» |«a» |«a» |«a»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» |«a» |«a» |«a» |«a» |«a»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a», |«b», |«c» |«a», |«b», |«c» |«a», |«b», |«c» |«a», |«b», |«c» |«a», |«b», |«c» |«a», |«b», |«c»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a», |«b» |«a», |«b» |«a», |«b» |«a», |«b» |«a», |«b» |«a», |«b»" } }
    - { do: typeMath, name: n, value: "6", expect: { shows: "[6] |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "6", expect: { shows: "[6] |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f» |«a», |«b», |«c», |«d», |«e», |«f»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: selections in a group that read the iteration's index and value, and a sampler, are the same whichever way the iterations are made
variants: [1, 2]
doenetML: <variantControl uniqueVariants="false"/><mathInput name="n" prefill="1"/><p><repeatForSequence from="3" length="$n" valueName="v" indexName="i"><group>|<selectFromSequence from="1" to="$i+1000"/> <selectRandomNumbers from="0" to="$v"/> <select type="number">1 2 3 4 5 6 7 8 9 10 11 12</select> <sampleRandomNumbers variantDeterminesSeed/></group></repeatForSequence></p>
expect: { shows: "[1] |«a» «b» «c» «d»", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a» «b» «c» «d», |«e» «f» «g» «h»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a» «b» «c» «d», |«e» «f» «g» «h», |«i» «j» «k» «l»" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a» «b» «c» «d»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a» «b» «c» «d», |«e» «f» «g» «h», |«i» «j» «k» «l»" } }
    - { do: reload, expect: { shows: "[3] |«a» «b» «c» «d», |«e» «f» «g» «h», |«i» «j» «k» «l»" } }
    - do: load
      doenetML: <variantControl uniqueVariants="false"/><mathInput name="n" prefill="3"/><p><repeatForSequence from="3" length="$n" valueName="v" indexName="i"><group>|<selectFromSequence from="1" to="$i+1000"/> <selectRandomNumbers from="0" to="$v"/> <select type="number">1 2 3 4 5 6 7 8 9 10 11 12</select> <sampleRandomNumbers variantDeterminesSeed/></group></repeatForSequence></p>
      expect: { shows: "[3] |«a» «b» «c» «d», |«e» «f» «g» «h», |«i» «j» «k» «l»", diagnostics: [{ level: info, marks: 'length="$n"' }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a prime selection and a prime sampler in an iteration, a reference to the repeat and an extend of what holds it keep their values as the iterations come and go
doenetML: |
    <mathInput name="n" prefill="0"/>
    <setup><sequence name="seq" length="$n"/></setup>
    <p name="p1"><repeat for="$seq" name="r">|<selectPrimeNumbers to="100"/>/<samplePrimeNumbers to="1000"/></repeat></p>
    <p>$r</p>
    <p extend="$p1"/>
expect: { shows: "[0]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a»/«x» |«a»/«x» |«a»/«x»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a»/«x» |«a»/«x» |«a»/«x»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a»/«x», |«b»/«y» |«a»/«x», |«b»/«y» |«a»/«x», |«b»/«y»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: prime selections and samplers in a repeat over a sequence from an input, a reference to it, and extends of extends keep their values as the iterations come and go
doenetML: |
    <mathInput name="n" prefill="0"/>
    <setup><sequence name="seq" length="$n"/></setup>
    <p name="p1"><repeat for="$seq" name="r">|<selectPrimeNumbers to="100"/>/<samplePrimeNumbers to="1000"/></repeat></p>
    <p name="p2">$r</p>
    <p extend="$p1" name="p3"/>
    <p extend="$p2" name="p4"/>
    <p extend="$p3"/>
    <p extend="$p4"/>
expect: { shows: "[0]", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a»/«x» |«a»/«x» |«a»/«x» |«a»/«x» |«a»/«x» |«a»/«x»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] |«a»/«x» |«a»/«x» |«a»/«x» |«a»/«x» |«a»/«x» |«a»/«x»" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z» |«a»/«x», |«b»/«y», |«c»/«z»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] |«a»/«x», |«b»/«y» |«a»/«x», |«b»/«y» |«a»/«x», |«b»/«y» |«a»/«x», |«b»/«y» |«a»/«x», |«b»/«y» |«a»/«x», |«b»/«y»" } }
    - { do: typeMath, name: n, value: "6", expect: { shows: "[6] |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w»" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0]" } }
    - { do: typeMath, name: n, value: "6", expect: { shows: "[6] |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w» |«a»/«x», |«b»/«y», |«c»/«z», |«d»/«u», |«e»/«v», |«f»/«w»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: an iteration added in a group or an item of a shuffle draws the same after a load or a reload
doenetML: |
    <mathInput name="mi" prefill="2"/><setup><sequence name="seq" to="$mi"/></setup>
    <group><p name="a"><repeatForSequence from="1" to="$mi"><selectFromSequence from="1" to="1000"/></repeatForSequence></p><p>x</p></group>
    <shuffle><p name="b"><repeatForSequence from="1" to="$mi"><selectFromSequence from="1" to="1000"/></repeatForSequence></p><p>x</p></shuffle>
    <group><p name="c"><repeat for="$seq" valueName="v"><selectFromSequence from="1" to="1000"/></repeat></p><p>x</p></group>
    <shuffle><p name="d"><repeat for="$seq" valueName="v"><selectFromSequence from="1" to="1000"/></repeat></p><p>x</p></shuffle>
variants: [1, 2, 3]
expect: { shows: "[2] «all»", showsOf: [{ name: a, shows: "«a», «b»" }, { name: c, shows: "«e», «f»" }], diagnostics: [{ level: info, marks: 'to="$mi"' }, { level: info, marks: 'to="$mi"' }, { level: info, marks: 'to="$mi"' }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { shows: "[3] «grown»", showsOf: [{ name: a, shows: "«a», «b», «i»" }, { name: c, shows: "«e», «f», «k»" }] } }
    - { do: reload, expect: { shows: "[3] «grown»" } }
    - { do: load, expect: { shows: "[2] «all»" } }
    - { do: typeMath, name: mi, value: "3", expect: { shows: "[3] «grown»" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "to=\"$mi\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$mi\""'
```

```yaml case
principle: CHOICES-1.1
name: a repeat over the list of a condition keeps each position's selection when the condition switches to a list of other values
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><list type="number">3 4</list></case><else><list type="number">1 2</list></else></conditionalContent>
    <group><p name="p"><repeat for="$cc"><selectFromSequence from="1" to="1000"/></repeat></p></group>
    <p name="q">$cc</p>
variants: [1, 2, 3]
expect: { showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "1, 2" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "3, 4" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "1, 2" }] } }
expectedFailures:
    js:
        ref: "#5046"
        reason: "the numbers are drawn again each time the condition switches"
        fails:
            - "after step 1 (setBoolean) (variant 1): p shows"
            - "after step 2 (setBoolean) (variant 1): p shows"
            - "after step 1 (setBoolean) (variant 2): p shows"
            - "after step 2 (setBoolean) (variant 2): p shows"
            - "after step 1 (setBoolean) (variant 3): p shows"
            - "after step 2 (setBoolean) (variant 3): p shows"
```

### CHOICES-2.4: a selection never fails by chance

**Rule.** If a valid choice exists, the selection finds one, drawing among the valid choices
rather than retrying up to a limit. Each valid combination, in the order picked, is equally
likely, whatever `exclude`, `excludeCombinations` and `coprime` leave out; the options of a `<select>`
go by their `selectWeight` (select.option-select-weight). Which values a variant gets may change for this. A
choice with no valid combination at all (a `coprime` request whose values all share a factor) is an error
at load (CHOICES-2.5).

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="3" numToSelect="2" sort excludeCombinations="(1,2) (1,3) (2,1) (3,1)"/>` | shows `2, 3`, in every variant; an info at the tag that variants may repeat (CHOICES-2.10) |
| `<selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/>` | shows an error box; an error at the tag, in every variant, and no info that variants may repeat: the error says enough (CHOICES-2.10) |

**Related.** CHOICES-1.2, CHOICES-2.5.

**Status.** Known violations: #4635 (the JavaScript core: an error where `excludeCombinations` leave
out over 70% of the combinations, though one remains), #5447 (the cells core refuses an `exclude` of
more than 60 values).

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
```

```yaml case
name: a selection finds its one valid combination, though most combinations are left out
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence from="1" to="3" numToSelect="2" excludeCombinations="(1 2) (1 3) (2 1) (3 1) (3 2)"/></p>
    <p><selectPrimeNumbers numToSelect="2" to="5" excludeCombinations="(2 3) (2 5) (3 2) (5 2) (3 5)"/></p>
variants: [1, 2]
expect: { shows: "2, 3 5, 3" }
expectedFailures:
    js:
        ref: "#4635"
        reason: "over 70% of the combinations left out is an error at load (e0044, e0051), though one remains"
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - 'unexpected error doenet-e0044 at "<selectFromSequence from=\"1\"'
            - 'unexpected error doenet-e0051 at "<selectPrimeNumbers numToSelect=\"2\"'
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

```yaml case
name: coprime picks that are rare among very many are found in every variant
doenetML: |
    <variantControl uniqueVariants="false"/><setup><sequence name="odds" from="3" to="1999" step="2"/><selectFromSequence name="s" from="1" to="2000" exclude="$odds" numToSelect="2" coprime/><selectFromSequence name="t" from="1" to="2000" exclude="$odds" numToSelect="3" coprime/></setup>
    <p name="p"><boolean>$s[1] = 1 or $s[2] = 1</boolean>, <boolean>$t[1] = 1 or $t[2] = 1 or $t[3] = 1</boolean>, $s.numItems, $t.numItems</p>
variants: [1, 2, 3, 4]
expect:
    showsOf: [{ name: p, shows: "true, true, 2, 3" }]
    diagnostics: []
expectedFailures:
    cells:
        ref: "#5447"
        reason: "refused, for the number of values left out"
        fails:
            - "after the load (variant 1): p shows"
            - 'unexpected error cells-unsupported at "<selectFromSequence name=\"s\" from=\"1\" to=\"2000\" exclude=\"$odds\" numToSelect=\"2\" coprime/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence name=\"t\" from=\"1\" to=\"2000\" exclude=\"$odds\" numToSelect=\"3\" coprime/>"'
            - "after the load (variant 2): p shows"
            - "after the load (variant 3): p shows"
            - "after the load (variant 4): p shows"
```

```yaml case
name: the one combination of values or primes that others leave is found where another selection gives the range
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" from="3" to="3"/><selectFromSequence name="b" from="5" to="5"/></setup>
    <p name="p"><selectFromSequence to="$a" numToSelect="2" excludeCombinations="(1 2) (2 1) (1 3) (3 1) (2 3)"/></p>
    <p name="q"><selectPrimeNumbers to="$b" numToSelect="2" excludeCombinations="(2 3) (3 2) (2 5) (5 2) (3 5)"/></p>
variants: [1, 2]
expect:
    showsOf: [{ name: p, shows: "3, 2" }, { name: q, shows: "5, 3" }]
    diagnostics: []
expectedFailures:
    js:
        ref: "#4635"
        reason: "an error at each"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after the load (variant 2): p shows'
            - 'after the load (variant 1): q shows'
            - 'after the load (variant 2): q shows'
            - 'unexpected error doenet-e0044 at "<selectFromSequence to=\"$a\" numToSelect=\"2\" excludeCombinations=\"(1 2) (2 1) (1 3) (3 1) (2 3)\"/>"'
            - 'unexpected error doenet-e0051 at "<selectPrimeNumbers to=\"$b\" numToSelect=\"2\" excludeCombinations=\"(2 3) (3 2) (2 5) (5 2) (3 5)\"/>"'
```

```yaml case
name: "each valid combination is equally likely, with coprime, with replacement too, excludeCombinations and exclude: counted over 300 draws of each (by chance outside these ranges less than once in 100,000)"
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup><repeatForSequence name="r" length="300"><selectFromSequence name="a" from="1" to="6" exclude="3 5" numToSelect="2" coprime/><selectFromSequence name="d" from="1" to="6" exclude="3 5" numToSelect="2" withReplacement coprime/><selectFromSequence name="b" from="1" to="4" numToSelect="2" excludeCombinations="(1 2) (1 3)"/><selectFromSequence name="c" from="1" to="5" exclude="2 4" numToSelect="2"/></repeatForSequence>
    <sum name="na"><repeatForSequence length="300" indexName="i"><number convertBoolean>$r[$i].a[1] = 1</number></repeatForSequence></sum><sum name="nd"><repeatForSequence length="300" indexName="i"><number convertBoolean>$r[$i].d[1] = 1</number></repeatForSequence></sum><sum name="nb"><repeatForSequence length="300" indexName="i"><number convertBoolean>$r[$i].b[1] = 1</number></repeatForSequence></sum><sum name="nc"><repeatForSequence length="300" indexName="i"><number convertBoolean>$r[$i].c[1] = 1 and $r[$i].c[2] = 3</number></repeatForSequence></sum></setup>
    <p name="p"><boolean>107 &lt; $na &lt; 193</boolean> <boolean>4 &lt; $nb &lt; 58</boolean> <boolean>18 &lt; $nc &lt; 83</boolean> <boolean>128 &lt; $nd &lt; 215</boolean></p>
expect: { showsOf: [{ name: p, shows: "true true true true" }] }
```

### CHOICES-2.5: that a selection can be made is proven at load, over every value its parameters can take

**Rule.** The load finds the range of every parameter from the DoenetML, not by trying variants,
and checks that the selection can be made for every combination. If it can't for some combination,
or the load can't tell, the selection is an error in every variant, which names the failing value
or gives the ranges, and the selection selects nothing. An iteration index ranges over every
iteration that can exist: 1 to 10 for `to="10"`, and 1, 2, 3, … with no end when the count comes
from an input. So a failure is always an error, wherever it would happen. A `numToSelect` of
0 or below selects nothing.

- **A parameter that reads a number, and is given none** (`numToSelect="x"`), is an error at it, and
  nothing is selected: the error box shows alone. A selection can't be made as if the parameter
  weren't written, so this is an exception to DIAGNOSTICS-2.8.
- **A reference that names nothing in a parameter** (`to="$nothing"`) is one error, at the reference,
  also where the selection can't be made without it (DIAGNOSTICS-2.4).
- **A module whose copy gives its selection what it can't be made with** (`k="4"` for a
  `<select numToSelect="$k">` of three options): only that copy is in error. The module's own selection
  is made, and so are its other copies' (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5).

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
fails when it is made, in some variants only; false errors), #5296 (the cells core: no error for a
`<selectRandomNumbers>` that another selection makes impossible), #5445 (the JavaScript core: a copy
of a module that a selection can't be made in puts the module and its other copies in error), #5393,
#5394, #5395 (the cells core: a computed count that isn't whole picks nothing, except on a
`<select>`; no error for a selection that `coprime`, `excludeCombinations` or its options for
variants make impossible; and an error on many that can always be made), #5401 (both cores: the error
of a parameter that is no number is at the whole tag, on the cells core for some), #2857, #5398 (a
reference that names nothing: the JavaScript core adds an error at the selection, and the cells
core's is at the parameter or the tag, not at the reference).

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
    shows: "1, 1000000001 999000001 |⟦⟧| 0 |⟦⟧|"
    diagnostics:
        - { level: error, marks: "$h[1001]" }
        - { level: error, marks: "$f[9995]" }
    references:
        - { ref: $h.numItems, value: 1000 }
        - { ref: $f.numItems, value: 9994 }
        - { ref: "$f[1]", value: 1 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an index past a fixed end is a silent blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$h[1001]"'
            - 'after the load: no error at "$f[9995]"'
    cells:
        ref: "#4348"
        reason: "the last of $f is 1000.3 only within 2e-13, as a sequence's whose count follows a value is, and an index past its end is a silent blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$f[9995]"'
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
```

```yaml case
name: a selectRandomNumbers whose parameter another selection makes impossible is an error at the attribute, its pick a blank, after a reload too
principle: DIAGNOSTICS-2.6
doenetML: |
    <setup><selectFromSequence name="sd" from="-1" to="-1"/></setup>
    <p name="p"><selectRandomNumbers type="gaussian" standardDeviation="$sd"/></p><booleanInput name="b"/>
expect:
    showsOf: [{ name: p, shows: "＿ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'standardDeviation="$sd"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: {} }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "＿ ⟦⟧" }] } }
expectedFailures:
    js:
        ref: "#3918, #3938"
        reason: "the error is at the tag, and the pick shows NaN"
        fails:
            - 'after the load: p shows'
            - 'after step 2 (reload): p shows'
            - 'no error at "standardDeviation=\"$sd\""'
            - 'unexpected error doenet-w0126 at "<selectRandomNumbers type=\"gaussian\" standardDeviation=\"$sd\"/>"'
    cells:
        ref: "#5296"
        reason: "no error"
        fails:
            - 'after the load: p shows'
            - 'after step 2 (reload): p shows'
            - 'no error at "standardDeviation=\"$sd\""'
```

```yaml case
name: a parameter from another selection is checked over every value it can take, and one value that fails is an error in every variant
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="a1" from="5" to="10"/>
        <selectFromSequence name="a2" from="1" to="10"/>
        <selectFromSequence name="a3" to="10"/>
        <selectFromSequence name="a4" to="10"/>
        <selectPrimeNumbers name="a5" from="10" to="20"/>
        <selectPrimeNumbers name="a6" to="20"/>
        <selectFromSequence name="a7" from="3" to="4"/>
        <selectFromSequence name="a8" from="1" to="3"/>
        <selectFromSequence name="a9" from="0" to="2"/>
        <selectFromSequence name="a10" from="2" to="3"/>
        <selectFromSequence name="a11" from="1" to="3"/>
        <selectFromSequence name="a12" to="5"/>
        <selectFromSequence name="a13" to="3"/>
        <selectFromSequence name="a14" to="3"/>
    </setup>
    <p><selectFromSequence to="$a1" numToSelect="3" name="s1"/></p><p name="pp1">$s1.numItems</p>
    <p name="p2"><selectFromSequence to="$a2" numToSelect="3"/></p>
    <p><selectFromSequence to="10" exclude="$a3" numToSelect="9" name="s3"/></p><p name="pp3">$s3.numItems</p>
    <p name="p4"><selectFromSequence to="10" exclude="$a4" numToSelect="10"/></p>
    <p><selectPrimeNumbers to="$a5" numToSelect="3" name="s5"/></p><p name="pp5">$s5.numItems</p>
    <p name="p6"><selectPrimeNumbers to="$a6" numToSelect="3"/></p>
    <p name="p7"><select numToSelect="$a7">u v w</select></p>
    <p><selectFromSequence from="$a8" to="9" numToSelect="2" coprime name="s8"/></p><p name="pp8">$s8.numItems</p>
    <p name="p9"><selectFromSequence from="$a9" to="5" numToSelect="2" coprime/></p>
    <p><selectFromSequence to="$a10" numToSelect="2" withReplacement excludeCombinations="(1 1) (2 2)" name="s10"/></p><p name="pp10">$s10.numItems</p>
    <p name="p11"><selectFromSequence to="$a11" numToSelect="2" withReplacement excludeCombinations="(1 1) (2 2)"/></p>
    <p><selectFromSequence to="$a12" numToSelect="4" withReplacement name="s12"/></p><p name="pp12">$s12.numItems</p>
    <p><select numToSelect="$a13" name="s13">u v w</select></p><p name="pp13"><boolean>$s13.numItems = $a13</boolean></p>
    <p name="p14"><selectFromSequence from="2" to="4" exclude="$a14" numToSelect="2" coprime/></p>
variants: [1, 2, 3]
expect:
    showsOf:
        - { name: pp1, shows: "3" }
        - { name: p2, shows: "⟦⟧" }
        - { name: pp3, shows: "9" }
        - { name: p4, shows: "⟦⟧" }
        - { name: pp5, shows: "3" }
        - { name: p6, shows: "⟦⟧" }
        - { name: p7, shows: "⟦⟧" }
        - { name: pp8, shows: "2" }
        - { name: p9, shows: "⟦⟧" }
        - { name: pp10, shows: "2" }
        - { name: p11, shows: "⟦⟧" }
        - { name: pp12, shows: "4" }
        - { name: pp13, shows: "true" }
        - { name: p14, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="$a2" numToSelect="3"/>' }
        - { level: error, marks: '<selectFromSequence to="10" exclude="$a4" numToSelect="10"/>' }
        - { level: error, marks: '<selectPrimeNumbers to="$a6" numToSelect="3"/>' }
        - { level: error, marks: '<select numToSelect="$a7">u v w</select>' }
        - { level: error, marks: '<selectFromSequence from="$a9" to="5" numToSelect="2" coprime/>' }
        - { level: error, marks: '<selectFromSequence to="$a11" numToSelect="2" withReplacement excludeCombinations="(1 1) (2 2)"/>' }
        - { level: error, marks: '<selectFromSequence from="2" to="4" exclude="$a14" numToSelect="2" coprime/>' }
expectedFailures:
    cells:
        ref: "#5394, #5395"
        reason: "`coprime` and excludeCombinations a value makes impossible are no error, and a range from a prime selection is one"
        fails:
            - 'after the load (variant 1): pp5 shows'
            - 'after the load (variant 2): pp5 shows'
            - 'after the load (variant 3): pp5 shows'
            - 'after the load (variant 1): p9 shows'
            - 'after the load (variant 2): p9 shows'
            - 'after the load (variant 3): p9 shows'
            - 'after the load (variant 1): p11 shows'
            - 'after the load (variant 2): p11 shows'
            - 'after the load (variant 3): p11 shows'
            - 'after the load (variant 1): p14 shows'
            - 'after the load (variant 2): p14 shows'
            - 'after the load (variant 3): p14 shows'
            - 'no error at "<selectPrimeNumbers to=\"$a6\" numToSelect=\"3\"/>"'
            - 'no error at "<selectFromSequence from=\"$a9\" to=\"5\" numToSelect=\"2\" coprime/>"'
            - 'no error at "<selectFromSequence to=\"$a11\" numToSelect=\"2\" withReplacement excludeCombinations=\"(1 1) (2 2)\"/>"'
            - 'no error at "<selectFromSequence from=\"2\" to=\"4\" exclude=\"$a14\" numToSelect=\"2\" coprime/>"'
            - 'unexpected error doenet-e0074 at "to=\"$a5\""'
            - 'unexpected error doenet-e0074 at "to=\"$a6\""'
```

```yaml case
name: values that depend on each other are taken together, and entries of a selection without replacement are different
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="a1" to="5"/>
        <selectFromSequence name="b2" to="5"/><selectFromSequence name="a2" to="$b2"/>
        <selectFromSequence name="a3" to="3" numToSelect="2"/>
        <selectFromSequence name="a4" to="9" numToSelect="2"/><number name="d4">abs($a4[1]-$a4[2])</number>
        <selectFromSequence name="a5" to="9" numToSelect="2" withReplacement/><number name="d5">abs($a5[1]-$a5[2])</number>
        <selectFromSequence name="b6" from="20" to="30" numToSelect="2"/><selectFromSequence name="a6" from="3" to="4"/>
        <selectFromSequence name="b7" to="10" numToSelect="2"/><selectFromSequence name="a7" from="3" to="4"/>
        <selectFromSequence name="a8" to="3"/><selectFromSequence name="b8" to="3" exclude="$a8"/>
        <selectFromSequence name="a9" to="3"/><selectFromSequence name="b9" to="3" exclude="$a9"/>
        <selectFromSequence name="a10" to="1250"/><selectFromSequence name="b10" from="-1" to="1" exclude="0"/><selectFromSequence name="c10" to="8"/>
    </setup>
    <p><selectFromSequence from="$a1" to="$a1+2" numToSelect="3" name="s1"/></p><p name="pp1">$s1.numItems</p>
    <p><selectFromSequence from="$a2" to="$b2" name="s2"/></p><p name="pp2"><boolean>$s2 > 0</boolean></p>
    <p name="p3"><selectFromSequence to="$a3[1]" numToSelect="$a3[2]"/></p>
    <p><selectFromSequence to="$d4" name="s4"/></p><p name="pp4"><boolean>$s4 > 0</boolean></p>
    <p name="p5"><selectFromSequence to="$d5"/></p>
    <p name="p6"><selectFromSequence to="$a6" exclude="$b6" numToSelect="$a6-1"/></p>
    <p name="p7"><selectFromSequence to="$a7" exclude="$b7" numToSelect="$a7-1"/></p>
    <p><selectFromSequence to="3" exclude="$a8 $b8" name="s8"/></p><p name="pp8"><boolean>$s8 > 0</boolean></p>
    <p name="p9"><selectFromSequence to="3" exclude="$a9 $b9" numToSelect="2"/></p>
    <p><selectFromSequence from="$a10+$c10" to="$a10+$c10+40000*$b10/$b10" exclude="3 4 5 6 7 8 9" numToSelect="2" name="s10"/></p><p name="pp10">$s10.numItems</p>
variants: [1, 2]
expect:
    showsOf:
        - { name: pp1, shows: "3" }
        - { name: pp2, shows: "true" }
        - { name: p3, shows: "⟦⟧" }
        - { name: pp4, shows: "true" }
        - { name: p5, shows: "⟦⟧" }
        - { name: p7, shows: "⟦⟧" }
        - { name: pp8, shows: "true" }
        - { name: p9, shows: "⟦⟧" }
        - { name: pp10, shows: "2" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="$a3[1]" numToSelect="$a3[2]"/>' }
        - { level: error, marks: '<selectFromSequence to="$d5"/>' }
        - { level: error, marks: '<selectFromSequence to="$a7" exclude="$b7" numToSelect="$a7-1"/>' }
        - { level: error, marks: '<selectFromSequence to="3" exclude="$a9 $b9" numToSelect="2"/>' }
expectedFailures:
    cells:
        ref: "#5395"
        reason: "errors on the selections that can always be made, and at the parameter on those that can't"
        fails:
            - 'after the load (variant 1): pp1 shows'
            - 'after the load (variant 2): pp1 shows'
            - 'after the load (variant 1): pp2 shows'
            - 'after the load (variant 2): pp2 shows'
            - 'after the load (variant 1): pp4 shows'
            - 'after the load (variant 2): pp4 shows'
            - 'after the load (variant 1): pp10 shows'
            - 'after the load (variant 2): pp10 shows'
            - 'no error at "<selectFromSequence to=\"$d5\"/>"'
            - 'no error at "<selectFromSequence to=\"$a7\" exclude=\"$b7\" numToSelect=\"$a7-1\"/>"'
            - 'unexpected error doenet-e0073 at "<selectFromSequence from=\"$a1\" to=\"$a1+2\" numToSelect=\"3\" name=\"s1\"/>"'
            - 'unexpected error doenet-e0073 at "<selectFromSequence from=\"$a2\" to=\"$b2\" name=\"s2\"/>"'
            - 'unexpected error doenet-e0074 at "to=\"$d4\""'
            - 'unexpected error doenet-e0074 at "to=\"$d5\""'
            - 'unexpected error doenet-e0074 at "exclude=\"$b6\""'
            - 'unexpected error doenet-e0074 at "exclude=\"$b7\""'
            - 'unexpected error doenet-e0074 at "to=\"$a10+$c10+40000*$b10/$b10\""'
```

```yaml case
name: an entry a selection may not have is nothing, so a parameter that reads it fails, and one always there is read
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="a1" to="2"/><selectFromSequence name="b1" to="3" numToSelect="$a1"/>
        <selectFromSequence name="b2" to="5" numToSelect="2"/><selectFromSequence name="k2" to="3"/>
        <selectFromSequence name="a3" from="2" to="3"/><selectFromSequence name="b3" to="3" numToSelect="$a3"/>
        <selectFromSequence name="b4" to="5" numToSelect="2"/><selectFromSequence name="k4" to="2"/>
        <selectFromSequence name="b5" type="letters" to="e" numToSelect="2"/>
        <selectFromSequence name="a6" to="2"/><selectFromSequence name="b6" to="3" numToSelect="$a6"/>
        <selectFromSequence name="b7" to="5" numToSelect="3"/>
        <selectFromSequence name="a8" to="2"/><selectFromSequence name="b8" to="9" numToSelect="$a8"/>
        <selectFromSequence name="k9" to="2"/><list name="l9" type="number">1 2</list>
        <selectFromSequence name="k10" to="2"/><list name="l10" type="number">1 3</list>
    </setup>
    <p name="p1"><selectFromSequence to="$b1[2]+$a1" numToSelect="2"/></p>
    <p name="p2"><selectFromSequence to="$b2[$k2]"/></p>
    <p><selectFromSequence to="$b3[2]+1" numToSelect="2" name="s3"/></p><p name="pp3">$s3.numItems</p>
    <p><selectFromSequence to="$b4[$k4]" name="s4"/></p><p name="pp4"><boolean>$s4 > 0</boolean></p>
    <p name="p5"><selectFromSequence type="letters" to="$b5[3]"/></p>
    <p><selectFromSequence to="5" exclude="$b6[2]" numToSelect="4" name="s6"/></p><p name="pp6">$s6.numItems</p>
    <p name="p7"><repeat for="1 2 3" indexName="i7"><selectFromSequence to="$b7[$i7]+1" numToSelect="2"/></repeat></p>
    <p name="p8"><selectFromSequence from="$b8[2]" to="$b8[2]+3"/></p>
    <p name="p9"><select numToSelect="$l9[$k9]">a b</select></p>
    <p name="p10"><select numToSelect="$l10[$k10]">a b</select></p>
expect:
    showsOf:
        - { name: p1, shows: "⟦⟧" }
        - { name: p2, shows: "⟦⟧" }
        - { name: pp3, shows: "2" }
        - { name: pp4, shows: "true" }
        - { name: p5, shows: "⟦⟧" }
        - { name: pp6, shows: "4" }
        - { name: p8, shows: "⟦⟧" }
        - { name: p10, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="$b1[2]+$a1" numToSelect="2"/>' }
        - { level: error, marks: '<selectFromSequence to="$b2[$k2]"/>' }
        - { level: error, marks: '<selectFromSequence type="letters" to="$b5[3]"/>' }
        - { level: error, marks: '<selectFromSequence from="$b8[2]" to="$b8[2]+3"/>' }
        - { level: error, marks: '<select numToSelect="$l10[$k10]">a b</select>' }
        - { level: info, marks: '$b6[2]' }
expectedFailures:
    js:
        ref: "#3906"
        reason: "no info at an index past the count of some variants"
        fails:
            - 'after the load: no info at "$b6[2]"'
    cells:
        ref: "#5395, #3906"
        reason: "errors on the selections that can always be made, and at the parameter on those that can't, and no info at an index past the count of some variants"
        fails:
            - 'after the load: no info at "$b6[2]"'
            - 'after the load: pp3 shows'
            - 'after the load: pp4 shows'
            - 'after the load: pp6 shows'
            - 'after the load: no error at "<selectFromSequence to=\"$b1[2]+$a1\" numToSelect=\"2\"/>"'
            - 'after the load: no error at "<selectFromSequence to=\"$b2[$k2]\"/>"'
            - 'after the load: no error at "<selectFromSequence from=\"$b8[2]\" to=\"$b8[2]+3\"/>"'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$b1[2]+$a1\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$b2[$k2]\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$b3[2]+1\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$b4[$k4]\""'
            - 'after the load: unexpected error doenet-e0074 at "exclude=\"$b6[2]\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$b7[$i7]+1\""'
            - 'after the load: unexpected error doenet-e0074 at "from=\"$b8[2]\""'
            - 'after the load: unexpected error doenet-e0073 at "<select numToSelect=\"$l9[$k9]\">a b</select>"'
```

```yaml case
name: a math or letters sequence is checked over every value its parameters can take
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="a1" type="letters" from="a" to="c"/>
        <selectFromSequence name="a2" type="letters" from="c" to="e"/>
        <selectFromSequence name="a3" type="letters" from="c" to="e"/>
        <selectFromSequence name="a4" type="letters" to="c"/>
        <selectFromSequence name="a5" from="3" to="4"/>
        <selectFromSequence name="a6" from="1" to="2"/>
        <selectFromSequence name="a7" type="math" from="x" step="1" length="3"/>
        <selectFromSequence name="a8" type="math" from="x" step="1" length="3"/>
        <selectFromSequence name="a9" from="3" to="4"/>
        <selectFromSequence name="a10" to="2"/>
        <select name="b11"><option><math>x</math></option><option><number>1</number></option></select>
        <select name="b12"><option><math>x</math></option><option><number>1</number></option></select>
    </setup>
    <p name="p1"><selectFromSequence type="letters" from="a" to="$a1" numToSelect="2"/></p>
    <p><selectFromSequence type="letters" from="$a2" to="z" numToSelect="2" name="s2"/></p><p name="pp2">$s2.numItems</p>
    <p><selectFromSequence type="letters" from="a" to="$a3 " numToSelect="3" name="s3"/></p><p name="pp3">$s3.numItems</p>
    <p name="p4"><selectFromSequence type="letters" from="a" to="c" exclude="$a4" numToSelect="3"/></p>
    <p name="p5"><selectFromSequence type="letters" from="a" length="$a5" exclude="a b" numToSelect="$a5-1"/></p>
    <p name="p6"><selectFromSequence type="math" from="-10" step="0.1" length="102" exclude="$a6/10" numToSelect="102"/></p>
    <p><selectFromSequence type="math" from="$a7" step="1" length="2" numToSelect="2" name="s7"/></p><p name="pp7">$s7.numItems</p>
    <p name="p8"><selectFromSequence type="math" from="$a8" length="2" numToSelect="3"/></p>
    <p><selectFromSequence type="math" from="x" length="$a9" exclude="x+1 x+1" numToSelect="2" name="s9"/></p><p name="pp9">$s9.numItems</p>
    <p name="p10"><selectFromSequence type="letters" from="$a10" length="3"/></p>
    <p name="p11"><selectFromSequence type="letters" from="a" step="$b11" length="3"/></p>
    <p><selectFromSequence type="math" from="$b12" length="3" numToSelect="3" name="s12"/></p><p name="pp12">$s12.numItems</p>
variants: [1, 2]
expect:
    showsOf:
        - { name: p1, shows: "⟦⟧" }
        - { name: pp2, shows: "2" }
        - { name: pp3, shows: "3" }
        - { name: p4, shows: "⟦⟧" }
        - { name: p5, shows: "⟦⟧" }
        - { name: p6, shows: "⟦⟧" }
        - { name: pp7, shows: "2" }
        - { name: p8, shows: "⟦⟧" }
        - { name: pp9, shows: "2" }
        - { name: p10, shows: "⟦⟧" }
        - { name: p11, shows: "⟦⟧" }
        - { name: pp12, shows: "3" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence type="letters" from="a" to="$a1" numToSelect="2"/>' }
        - { level: error, marks: '<selectFromSequence type="letters" from="a" to="c" exclude="$a4" numToSelect="3"/>' }
        - { level: error, marks: '<selectFromSequence type="letters" from="a" length="$a5" exclude="a b" numToSelect="$a5-1"/>' }
        - { level: error, marks: '<selectFromSequence type="math" from="-10" step="0.1" length="102" exclude="$a6/10" numToSelect="102"/>' }
        - { level: error, marks: '<selectFromSequence type="math" from="$a8" length="2" numToSelect="3"/>' }
        - { level: error, marks: '<selectFromSequence type="letters" from="$a10" length="3"/>' }
        - { level: error, marks: '<selectFromSequence type="letters" from="a" step="$b11" length="3"/>' }
expectedFailures:
    cells:
        ref: "#5396"
        reason: "refused, those that can always be made too"
        fails:
            - 'after the load (variant 1): pp2 shows'
            - 'after the load (variant 2): pp2 shows'
            - 'after the load (variant 1): pp3 shows'
            - 'after the load (variant 2): pp3 shows'
            - 'after the load (variant 1): pp7 shows'
            - 'after the load (variant 2): pp7 shows'
            - 'after the load (variant 1): pp9 shows'
            - 'after the load (variant 2): pp9 shows'
            - 'after the load (variant 1): pp12 shows'
            - 'after the load (variant 2): pp12 shows'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"letters\" from=\"$a2\" to=\"z\" numToSelect=\"2\" name=\"s2\"/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"letters\" from=\"a\" to=\"$a3 \" numToSelect=\"3\" name=\"s3\"/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"$a7\" step=\"1\" length=\"2\" numToSelect=\"2\" name=\"s7\"/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"x\" length=\"$a9\" exclude=\"x+1 x+1\" numToSelect=\"2\" name=\"s9\"/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"$b12\" length=\"3\" numToSelect=\"3\" name=\"s12\"/>"'
```

```yaml case
name: a parameter that some pick makes no number is an error, also where the count of values does not read it
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <select name="b1"><option><math>x</math></option><option><number>1</number></option></select>
        <select name="b2"><option><math>x</math></option><option><number>1</number></option></select>
        <select name="b3"><option><math>x</math></option><option><number>1</number></option></select>
        <select name="b4"><option><math>x</math></option><option><number>1</number></option></select>
        <select name="b5"><option><math>x</math></option><option><number>1</number></option></select>
        <select name="b6"><option><math>x</math></option><option><number>1</number></option></select>
        <selectFromSequence name="a7" to="2"/><number name="m7">($a7-1)/($a7-1)</number>
        <selectFromSequence name="z8" from="0" to="1"/>
        <selectFromSequence name="k9" to="4"/><list name="l9" type="number">5 6 7</list>
        <selectFromSequence name="a10" from="1" to="3"/>
        <selectFromSequence name="a11" to="2"/><number name="m11">1/($a11-1)</number>
        <select name="a12"><option><number>1</number><number>2</number></option><option><number>3</number></option></select>
        <select name="a13" type="math">2i 3</select>
    </setup>
    <p name="p1"><selectFromSequence from="$b1" to="$b1+3"/></p>
    <p name="p2"><selectFromSequence from="0*$b2+1" to="0*$b2+4"/></p>
    <p name="p3"><selectFromSequence from="$b3" length="3"/></p>
    <p name="p4"><selectFromSequence step="$b4" length="3"/></p>
    <p name="p5"><select numToSelect="$b5" withReplacement>u v w</select></p>
    <p name="p6"><selectPrimeNumbers from="0*$b6+2" to="20"/></p>
    <p name="p7"><selectFromSequence from="$m7" to="$m7+3"/></p>
    <p name="p8"><select numToSelect="1/$z8" withReplacement>u v</select></p>
    <p name="p9"><selectFromSequence to="$l9[$k9]"/></p>
    <p><selectFromSequence from="1" to="+$a10" name="s10"/></p><p name="pp10"><boolean>$s10 > 0</boolean></p>
    <p name="p11"><selectFromSequence from="$m11" to="$m11+3"/></p>
    <p name="p12"><selectFromSequence to="$a12" numToSelect="2"/></p>
    <p name="p13"><selectFromSequence to="$a13" numToSelect="2"/></p>
variants: [1, 2]
expect:
    showsOf:
        - { name: p1, shows: "⟦⟧" }
        - { name: p2, shows: "⟦⟧" }
        - { name: p3, shows: "⟦⟧" }
        - { name: p4, shows: "⟦⟧" }
        - { name: p5, shows: "⟦⟧" }
        - { name: p6, shows: "⟦⟧" }
        - { name: p7, shows: "⟦⟧" }
        - { name: p8, shows: "⟦⟧" }
        - { name: p9, shows: "⟦⟧" }
        - { name: pp10, shows: "true" }
        - { name: p11, shows: "⟦⟧" }
        - { name: p12, shows: "⟦⟧" }
        - { name: p13, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence from="$b1" to="$b1+3"/>' }
        - { level: error, marks: '<selectFromSequence from="0*$b2+1" to="0*$b2+4"/>' }
        - { level: error, marks: '<selectFromSequence from="$b3" length="3"/>' }
        - { level: error, marks: '<selectFromSequence step="$b4" length="3"/>' }
        - { level: error, marks: '<select numToSelect="$b5" withReplacement>u v w</select>' }
        - { level: error, marks: '<selectPrimeNumbers from="0*$b6+2" to="20"/>' }
        - { level: error, marks: '<selectFromSequence from="$m7" to="$m7+3"/>' }
        - { level: error, marks: '<select numToSelect="1/$z8" withReplacement>u v</select>' }
        - { level: error, marks: '<selectFromSequence to="$l9[$k9]"/>' }
        - { level: error, marks: '<selectFromSequence from="$m11" to="$m11+3"/>' }
        - { level: error, marks: '<selectFromSequence to="$a12" numToSelect="2"/>' }
        - { level: error, marks: '<selectFromSequence to="$a13" numToSelect="2"/>' }
expectedFailures:
    cells:
        ref: "#5395"
        reason: "the errors are at the parameter"
        fails:
            - 'no error at "<selectFromSequence from=\"$b1\" to=\"$b1+3\"/>"'
            - 'no error at "<selectFromSequence from=\"0*$b2+1\" to=\"0*$b2+4\"/>"'
            - 'no error at "<selectFromSequence from=\"$b3\" length=\"3\"/>"'
            - 'no error at "<selectPrimeNumbers from=\"0*$b6+2\" to=\"20\"/>"'
            - 'no error at "<selectFromSequence from=\"$m7\" to=\"$m7+3\"/>"'
            - 'no error at "<selectFromSequence to=\"$l9[$k9]\"/>"'
            - 'no error at "<selectFromSequence from=\"$m11\" to=\"$m11+3\"/>"'
            - 'no error at "<selectFromSequence to=\"$a13\" numToSelect=\"2\"/>"'
            - 'unexpected error doenet-e0074 at "from=\"$b1\""'
            - 'unexpected error doenet-e0074 at "from=\"0*$b2+1\""'
            - 'unexpected error doenet-e0074 at "from=\"$b3\""'
            - 'unexpected error doenet-e0074 at "from=\"0*$b6+2\""'
            - 'unexpected error doenet-e0074 at "from=\"$m7\""'
            - 'unexpected error doenet-e0074 at "to=\"$l9[$k9]\""'
            - 'unexpected error doenet-e0074 at "from=\"$m11\""'
            - 'unexpected error doenet-e0074 at "to=\"$a13\""'
```

```yaml case
name: an exclusion from a sequence whose step can be 0 leaves out every value
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="b1" from="0" to="1"/>
        <selectFromSequence name="a2" from="1" to="2"/>
        <selectFromSequence name="b3" from="1" to="2"/>
    </setup>
    <p name="p1"><selectFromSequence from="3" step="$b1" length="5" exclude="3" numToSelect="2"/></p>
    <p name="p2"><selectFromSequence from="1" to="$a2" length="3" exclude="1"/></p>
    <p><selectFromSequence from="1" step="$b3" length="5" exclude="1" numToSelect="4" name="s3"/></p><p name="pp3">$s3.numItems</p>
expect:
    showsOf:
        - { name: p1, shows: "⟦⟧" }
        - { name: p2, shows: "⟦⟧" }
        - { name: pp3, shows: "4" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence from="3" step="$b1" length="5" exclude="3" numToSelect="2"/>' }
        - { level: error, marks: '<selectFromSequence from="1" to="$a2" length="3" exclude="1"/>' }
expectedFailures:
    cells:
        ref: "#5395"
        reason: "an error at `from`, on the one that can always be made too"
        fails:
            - 'after the load: pp3 shows'
            - 'after the load: no error at "<selectFromSequence from=\"3\" step=\"$b1\" length=\"5\" exclude=\"3\" numToSelect=\"2\"/>"'
            - 'after the load: no error at "<selectFromSequence from=\"1\" to=\"$a2\" length=\"3\" exclude=\"1\"/>"'
            - 'after the load: unexpected error doenet-e0074 at "from=\"3\""'
            - 'after the load: unexpected error doenet-e0074 at "from=\"1\""'
```

```yaml case
name: values counted back from to, in numbers and letters, are those the check reads
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="a1" type="letters" from="a" to="e"/>
        <selectFromSequence name="n2" from="1" to="5"/>
        <selectFromSequence name="a3" to="3" length="5"/>
        <selectFromSequence name="a4" to="2.6"/>
        <selectFromSequence name="t5" from="1000" to="1001"/>
        <selectFromSequence name="t6" from="1000" to="1001"/>
        <selectRandomNumbers name="a7" type="discreteUniform" from="0" to="1" step="0.1"/>
        <selectRandomNumbers name="a8" type="discreteUniform" to="1" step="0.3"/>
        <selectRandomNumbers name="a9" type="discreteUniform" step="2"/>
        <selectFromSequence name="a10" from="0" to="2.9999999999"/>
        <selectFromSequence name="a11" from="1" to="(0.1+0.7)*10"/>
    </setup>
    <p name="p1"><selectFromSequence type="letters" to="$a1" length="3" numToSelect="3"/></p>
    <p name="p2"><selectFromSequence type="letters" to="c" length="$n2" numToSelect="$n2"/></p>
    <p name="p3"><selectFromSequence from="1" to="$a3"/></p>
    <p name="p4"><selectFromSequence from="1" to="$a4" numToSelect="$a4"/></p>
    <p><selectFromSequence from="$t5" to="$t5+0.3" step="0.1" numToSelect="4" name="s5"/></p><p name="pp5">$s5.numItems</p>
    <p name="p6"><selectFromSequence from="$t6" to="$t6+0.25" step="0.1" numToSelect="4"/></p>
    <p name="p7"><selectFromSequence from="1" to="9" numToSelect="floor($a7*10)"/></p>
    <p name="p8"><selectFromSequence from="1" to="9" numToSelect="ceil($a8*10)"/></p>
    <p name="p9"><selectFromSequence from="1" to="1" numToSelect="$a9"/></p>
    <p name="p10"><selectFromSequence from="1" to="1" numToSelect="ceil($a10/2.9999999999)"/></p>
    <p name="p11"><selectFromSequence from="1" to="8" numToSelect="$a11"/></p>
expect:
    showsOf:
        - { name: p1, shows: "⟦⟧" }
        - { name: p2, shows: "⟦⟧" }
        - { name: p3, shows: "⟦⟧" }
        - { name: p4, shows: "⟦⟧" }
        - { name: pp5, shows: "4" }
        - { name: p6, shows: "⟦⟧" }
        - { name: p7, shows: "⟦⟧" }
        - { name: p8, shows: "⟦⟧" }
        - { name: p9, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence type="letters" to="$a1" length="3" numToSelect="3"/>' }
        - { level: error, marks: '<selectFromSequence type="letters" to="c" length="$n2" numToSelect="$n2"/>' }
        - { level: error, marks: '<selectFromSequence from="1" to="$a3"/>' }
        - { level: error, marks: '<selectFromSequence from="1" to="$a4" numToSelect="$a4"/>' }
        - { level: error, marks: '<selectFromSequence from="$t6" to="$t6+0.25" step="0.1" numToSelect="4"/>' }
        - { level: error, marks: '<selectFromSequence from="1" to="9" numToSelect="floor($a7*10)"/>' }
        - { level: error, marks: '<selectFromSequence from="1" to="9" numToSelect="ceil($a8*10)"/>' }
        - { level: error, marks: '<selectFromSequence from="1" to="1" numToSelect="$a9"/>' }
expectedFailures:
    cells:
        ref: "#5395"
        reason: "an error on the one that can always be made"
        fails:
            - 'after the load: pp5 shows'
            - 'after the load: unexpected error doenet-e0073 at "<selectFromSequence from=\"$t5\" to=\"$t5+0.3\" step=\"0.1\" numToSelect=\"4\" name=\"s5\"/>"'
```

```yaml case
name: with a count from an input, an index is checked over every iteration a reader could make, also one far along
doenetML: |
    <variantControl uniqueVariants="false"/><mathInput name="n" prefill="2"/>
    <p name="p1"><repeatForSequence to="$n" indexName="i1"><selectFromSequence to="$i1"/></repeatForSequence></p>
    <p name="p2"><repeatForSequence to="$n" indexName="i2"><selectFromSequence to="$i2" numToSelect="3"/></repeatForSequence></p>
    <p name="p3"><repeatForSequence to="$n" indexName="i3"><selectFromSequence from="$i3" to="$i3+5" numToSelect="3"/></repeatForSequence></p>
    <p name="p4"><repeatForSequence to="$n" indexName="i4"><selectFromSequence to="$i4" numToSelect="$i4"/></repeatForSequence></p>
    <p name="p5"><repeatForSequence to="$n" indexName="i5"><selectFromSequence from="$i5" to="1000000"/></repeatForSequence></p>
    <p name="p6"><repeatForSequence to="$n" indexName="i6"><select numToSelect="$i6">a b c</select></repeatForSequence></p>
    <p name="p7"><repeatForSequence to="$n" indexName="i7"><selectFromSequence to="$i7+1" numToSelect="2"/></repeatForSequence></p>
    <p name="p8"><repeatForSequence to="$n" indexName="i8"><selectFromSequence type="math" from="x" length="$i8" numToSelect="2"/></repeatForSequence></p>
    <p name="p9"><repeatForSequence to="$n" indexName="i9"><selectFromSequence type="math" from="$i9" to="$i9+3" numToSelect="4"/></repeatForSequence></p>
    <p name="p10"><repeatForSequence to="$n" indexName="i10"><selectFromSequence type="letters" from="a" to="z" length="$i10+1" numToSelect="$i10+1"/></repeatForSequence></p>
    <p name="p11"><repeatForSequence to="$n" indexName="i11"><selectFromSequence from="$i11" to="$i11+0.3" step="0.1" numToSelect="4"/></repeatForSequence></p>
expect:
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="$i2" numToSelect="3"/>' }
        - { level: error, marks: '<selectFromSequence from="$i5" to="1000000"/>' }
        - { level: error, marks: '<select numToSelect="$i6">a b c</select>' }
        - { level: error, marks: '<selectFromSequence type="math" from="x" length="$i8" numToSelect="2"/>' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
        - { level: info, marks: 'to="$n"' }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "to=\"$n\""'
    cells:
        ref: "#3798, #5395, #5396"
        reason: "no info at load where a reader could cause it, and errors on selections that can always be made"
        fails:
            - 'after the load: no info at "to=\"$n\""'
            - 'after the load: unexpected error doenet-e0073 at "<selectFromSequence from=\"$i3\" to=\"$i3+5\" numToSelect=\"3\"/>"'
            - 'after the load: unexpected error doenet-e0073 at "<selectFromSequence to=\"$i4\" numToSelect=\"$i4\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"$i9\" to=\"$i9+3\" numToSelect=\"4\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<selectFromSequence type=\"letters\" from=\"a\" to=\"z\" length=\"$i10+1\" numToSelect=\"$i10+1\"/>"'
            - 'after the load: unexpected error doenet-e0073 at "<selectFromSequence from=\"$i11\" to=\"$i11+0.3\" step=\"0.1\" numToSelect=\"4\"/>"'
```

```yaml case
name: a repeat's value is checked over the values it goes over, written, counted or selected
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="a4" from="1" to="9" numToSelect="2"/>
    </setup>
    <p name="p1"><repeat for="3 4 5" valueName="v1"><selectFromSequence to="$v1" numToSelect="3"/></repeat></p>
    <p name="p2"><repeat for="1 3 5" valueName="v2"><selectFromSequence to="$v2" numToSelect="3"/></repeat></p>
    <p name="p3"><repeatForSequence from="2" to="5" valueName="v3"><selectFromSequence to="$v3" numToSelect="3"/></repeatForSequence></p>
    <p name="p4"><repeat for="$a4" valueName="v4"><selectFromSequence to="$v4" numToSelect="2"/></repeat></p>
expect:
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="$v2" numToSelect="3"/>' }
        - { level: error, marks: '<selectFromSequence to="$v3" numToSelect="3"/>' }
        - { level: error, marks: '<selectFromSequence to="$v4" numToSelect="2"/>' }
expectedFailures:
    cells:
        ref: "#5346"
        reason: "each is an error at the parameter"
        fails:
            - 'after the load: no error at "<selectFromSequence to=\"$v2\" numToSelect=\"3\"/>"'
            - 'after the load: no error at "<selectFromSequence to=\"$v3\" numToSelect=\"3\"/>"'
            - 'after the load: no error at "<selectFromSequence to=\"$v4\" numToSelect=\"2\"/>"'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$v1\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$v2\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$v3\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$v4\""'
```

```yaml case
name: a selection that reads a selectRandomNumbers is checked over what it can draw
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectRandomNumbers name="r1" type="discreteUniform" from="3" to="5"/>
        <selectRandomNumbers name="r2" from="1" to="5"/>
        <selectRandomNumbers name="r3" from="1" to="5"/>
    </setup>
    <p><selectFromSequence to="$r1" numToSelect="3" name="s1"/></p><p name="pp1">$s1.numItems</p>
    <p><selectFromSequence to="$r2" name="s2"/></p><p name="pp2"><boolean>$s2 > 0</boolean></p>
    <p name="p3"><selectFromSequence to="$r3" numToSelect="2"/></p>
expect:
    showsOf:
        - { name: pp1, shows: "3" }
        - { name: pp2, shows: "true" }
        - { name: p3, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="$r3" numToSelect="2"/>' }
```

```yaml case
name: a withReplacement from another selection is checked for each of its values, and one computed from it is an error at the attribute
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <select name="b1" type="boolean">true false</select><selectFromSequence name="a1" to="3"/>
        <selectFromSequence name="x2" from="1" to="2"/><selectFromSequence name="a2" to="3"/>
    </setup>
    <p name="p1"><select numToSelect="$a1" withReplacement="$b1">u</select></p>
    <p name="p2"><select numToSelect="$a2" withReplacement="$x2 > 0">u</select></p>
expect:
    showsOf:
        - { name: p1, shows: "⟦⟧" }
        - { name: p2, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<select numToSelect="$a1" withReplacement="$b1">u</select>' }
        - { level: error, marks: 'withReplacement="$x2 > 0"', quotes: ['$x2 > 0'] }
expectedFailures:
    cells:
        ref: "#5347, #5397"
        reason: "any reference is an error at the attribute, which doesn't name the part"
        fails:
            - 'after the load: no error at "<select numToSelect=\"$a1\" withReplacement=\"$b1\">u</select>"'
            - 'after the load: no error at "withReplacement=\"$x2 > 0\""'
            - 'after the load: unexpected error doenet-e0090 at "withReplacement=\"$b1\""'
            - 'after the load: unexpected error doenet-e0090 at "withReplacement=\"$x2 > 0\""'
```

```yaml case
name: a parameter that isn't a number is an error at it, its box alone in the selection's place, and the rest shows
principle: DIAGNOSTICS-2.8
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><select numToSelect="x">u v</select></p>
    <p><selectFromSequence to="5" numToSelect="x"/></p>
    <p><selectPrimeNumbers to="20" numToSelect="x"/></p>
    <p><selectRandomNumbers numToSelect="x"/></p>
    <p><selectFromSequence from="x" length="3"/></p>
    <p><selectFromSequence step="x" length="3"/></p>
    <p><selectRandomNumbers type="uniform" from="x" to="1"/></p>
    <p><selectRandomNumbers type="discreteUniform" from="1" to="5" step="x"/></p><p name="z">A</p>
variants: [1, 2]
expect:
    shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ A"
    diagnostics:
        - { level: error, marks: 'numToSelect="x"' }
        - { level: error, marks: 'numToSelect="x"' }
        - { level: error, marks: 'numToSelect="x"' }
        - { level: error, marks: 'numToSelect="x"' }
        - { level: error, marks: 'from="x"' }
        - { level: error, marks: 'step="x"' }
        - { level: error, marks: 'from="x"' }
        - { level: error, marks: 'step="x"' }
expectedFailures:
    js:
        ref: "#5401, #3938"
        reason: "the errors are at the whole tags, with an info beside two of them"
        fails:
            - 'no error at "numToSelect=\"x\""'
            - 'no error at "from=\"x\""'
            - 'no error at "step=\"x\""'
            - 'unexpected error doenet-e0075 at "<select numToSelect=\"x\">u v</select>"'
            - 'unexpected error doenet-e0075 at "<selectFromSequence to=\"5\" numToSelect=\"x\"/>"'
            - 'unexpected error doenet-e0075 at "<selectPrimeNumbers to=\"20\" numToSelect=\"x\"/>"'
            - 'unexpected info doenet-i0014 at "<selectFromSequence from=\"x\" length=\"3\"/>"'
            - 'unexpected error doenet-e0075 at "<selectFromSequence from=\"x\" length=\"3\"/>"'
            - 'unexpected info doenet-i0013 at "<selectFromSequence step=\"x\" length=\"3\"/>"'
            - 'unexpected error doenet-e0075 at "<selectFromSequence step=\"x\" length=\"3\"/>"'
            - 'unexpected error doenet-e0075 at "<selectRandomNumbers numToSelect=\"x\"/>"'
            - 'unexpected error doenet-e0075 at "<selectRandomNumbers type=\"uniform\" from=\"x\" to=\"1\"/>"'
            - 'unexpected error doenet-e0075 at "<selectRandomNumbers type=\"discreteUniform\" from=\"1\" to=\"5\" step=\"x\"/>"'
    cells:
        ref: "#5401"
        reason: "the error for the step is at the whole tag, and a selectRandomNumbers shows a blank beside its box"
        fails:
            - "after the load (variant 1): shows"
            - 'no error at "step=\"x\""'
            - 'unexpected error doenet-e0074 at "<selectFromSequence step=\"x\" length=\"3\"/>"'
            - "after the load (variant 2): shows"
```

```yaml case
name: a module's copy that writes a count or a range its selection can't be made with is alone in error, and the module and its other copies select
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5]
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><module name="m"><moduleAttributes><integer name="k">2</integer></moduleAttributes><select numToSelect="$k" type="text">u u u</select></module>|<module copy="$m" k="3"/>|<module copy="$m" k="4"/></p>
    <p><module name="w"><moduleAttributes><text name="z">e</text></moduleAttributes><selectFromSequence type="letters" to="$z" length="3" numToSelect="3" sort/></module>|<module copy="$w" z="b"/></p>
expect:
    shows: "u, u|u, u, u|⟦⟧ c, d, e|⟦⟧"
    diagnostics:
        - { level: error, marks: '<module copy="$m" k="4"/>' }
        - { level: error, marks: '<module copy="$w" z="b"/>' }
expectedFailures:
    js:
        ref: "#5445"
        reason: "the module and every copy are in error, at the selection"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<module copy=\"$m\" k=\"4\"/>"'
            - 'after the load: no error at "<module copy=\"$w\" z=\"b\"/>"'
            - 'after the load: unexpected error doenet-e0073 at "<select numToSelect=\"$k\" type=\"text\">u u u</select>"'
            - 'after the load: unexpected error doenet-e0073 at "<selectFromSequence type=\"letters\" to=\"$z\" length=\"3\" numToSelect=\"3\" sort/>"'
    cells:
        ref: "#5426"
        reason: "a module's text that a copy writes isn't read"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<module copy=\"$w\" z=\"b\"/>"'
```

```yaml case
name: a reference that names nothing in a parameter a selection can't be made without is one error, at the reference
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.7]
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" to="3"/><number name="k">$n0</number></setup>
    <p>[<selectFromSequence to="$n1"/>|<selectFromSequence to="$n2.x+1"/>|<selectFromSequence from="$n3" to="5"/>|<selectFromSequence to="5" step="$n4"/>|<selectFromSequence length="$n5"/>|<selectFromSequence type="letters" to="$n6"/>]</p>
    <p>[<selectFromSequence to="5" numToSelect="$n7"/>|<selectPrimeNumbers to="$n8"/>|<select numToSelect="$n9">a b</select>|<selectFromSequence to="2" numToSelect="3" withReplacement="$n10"/>|<selectFromSequence from="$a" to="$n11"/>|<selectFromSequence to="$k"/>]</p>
variants: [1, 2]
expect:
    diagnostics:
        - { level: error, marks: $n0 }
        - { level: error, marks: $n1 }
        - { level: error, marks: $n2.x }
        - { level: error, marks: $n3 }
        - { level: error, marks: $n4 }
        - { level: error, marks: $n5 }
        - { level: error, marks: $n6 }
        - { level: error, marks: $n7 }
        - { level: error, marks: $n8 }
        - { level: error, marks: $n9 }
        - { level: error, marks: $n10 }
        - { level: error, marks: $n11 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "a second error at the selection, or an info"
        fails:
            - 'unexpected error doenet-e0073 at "<selectFromSequence from=\"$a\" to=\"$n11\"/>"'
            - 'unexpected error doenet-e0075 at "<select numToSelect=\"$n9\">a b</select>"'
            - 'unexpected info doenet-i0014 at "<selectFromSequence to=\"$n1\"/>"'
            - 'unexpected error doenet-e0036 at "<selectFromSequence to=\"$n1\"/>"'
            - 'unexpected info doenet-i0014 at "<selectFromSequence to=\"$n2.x+1\"/>"'
            - 'unexpected error doenet-e0036 at "<selectFromSequence to=\"$n2.x+1\"/>"'
            - 'unexpected info doenet-i0014 at "<selectFromSequence from=\"$n3\" to=\"5\"/>"'
            - 'unexpected error doenet-e0036 at "<selectFromSequence from=\"$n3\" to=\"5\"/>"'
            - 'unexpected info doenet-i0013 at "<selectFromSequence to=\"5\" step=\"$n4\"/>"'
            - 'unexpected error doenet-e0036 at "<selectFromSequence to=\"5\" step=\"$n4\"/>"'
            - 'unexpected info doenet-i0012 at "<selectFromSequence length=\"$n5\"/>"'
            - 'unexpected error doenet-e0036 at "<selectFromSequence length=\"$n5\"/>"'
            - 'unexpected info doenet-i0015 at "<selectFromSequence type=\"letters\" to=\"$n6\"/>"'
            - 'unexpected error doenet-e0036 at "<selectFromSequence type=\"letters\" to=\"$n6\"/>"'
            - 'unexpected error doenet-e0075 at "<selectFromSequence to=\"5\" numToSelect=\"$n7\"/>"'
            - 'unexpected error doenet-e0047 at "<selectPrimeNumbers to=\"$n8\"/>"'
            - 'unexpected error doenet-e0036 at "<selectFromSequence to=\"2\" numToSelect=\"3\" withReplacement=\"$n10\"/>"'
            - 'unexpected info doenet-i0014 at "<selectFromSequence to=\"$k\"/>"'
            - 'unexpected error doenet-e0036 at "<selectFromSequence to=\"$k\"/>"'
    cells:
        ref: "#5398"
        reason: "the error is at the parameter or the tag, and doesn't say that the name is wrong"
        fails:
            - 'no error at "$n1"'
            - 'no error at "$n2.x"'
            - 'no error at "$n3"'
            - 'no error at "$n4"'
            - 'no error at "$n5"'
            - 'no error at "$n6"'
            - 'no error at "$n7"'
            - 'no error at "$n8"'
            - 'no error at "$n9"'
            - 'no error at "$n10"'
            - 'no error at "$n11"'
            - 'unexpected error doenet-e0074 at "to=\"$n1\""'
            - 'unexpected error doenet-e0074 at "to=\"$n2.x+1\""'
            - 'unexpected error doenet-e0074 at "from=\"$n3\""'
            - 'unexpected error doenet-e0074 at "step=\"$n4\""'
            - 'unexpected error doenet-e0074 at "<selectFromSequence length=\"$n5\"/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"letters\" to=\"$n6\"/>"'
            - 'unexpected error doenet-e0073 at "<selectFromSequence to=\"5\" numToSelect=\"$n7\"/>"'
            - 'unexpected error doenet-e0074 at "to=\"$n8\""'
            - 'unexpected error doenet-e0073 at "<select numToSelect=\"$n9\">a b</select>"'
            - 'unexpected error doenet-e0090 at "withReplacement=\"$n10\""'
            - 'unexpected error doenet-e0074 at "to=\"$n11\""'
            - 'unexpected error doenet-e0074 at "to=\"$k\""'
```

```yaml case
name: a selection that can never be made as written, or through a value that can't change, is an error at it in every variant
principle: DIAGNOSTICS-1.1
doenetML: |
    <variantControl uniqueVariants="false"/><setup><number name="n1">4</number><number name="n2">$n1</number><number name="n3">4</number><number name="n4">4</number><number name="n5">4</number><repeat name="r" for="1" valueName="v"><number name="q">4</number></repeat><mathInput fixed>$n3</mathInput><spreadsheet><cell fixed>$n4</cell></spreadsheet><graph><group><point fixed>($n5,1)</point></group></graph></setup>
    <p><select numToSelect="4">u v w</select></p>
    <p><selectFromSequence to="2" numToSelect="3"/></p>
    <p><selectPrimeNumbers to="5" numToSelect="4"/></p>
    <p><selectFromSequence from="0" to="5" numToSelect="2" coprime/></p>
    <p><selectFromSequence from="2" to="2" numToSelect="2" withReplacement coprime/></p>
    <p><selectFromSequence from="6" to="15" exclude="7 8 9 11 12 13 14" numToSelect="2" coprime/></p>
    <p><select numToSelect="$n1">u v w</select></p>
    <p><selectFromSequence to="2" numToSelect="$n1"/></p>
    <p><selectPrimeNumbers to="$n1" numToSelect="5"/></p>
    <p><select numToSelect="$n2">u v w</select></p>
    <p><select numToSelect="$n3">u v w</select></p>
    <p><select numToSelect="$n4">u v w</select></p>
    <p><select numToSelect="$n5">u v w</select></p>
    <p><select numToSelect="$r[1].q">u v w</select></p><p name="z">A</p>
variants: [1, 2, 3]
expect:
    showsOf: [{ name: z, shows: A }]
    diagnostics:
        - { level: error, marks: '<select numToSelect="4">u v w</select>' }
        - { level: error, marks: '<selectFromSequence to="2" numToSelect="3"/>' }
        - { level: error, marks: '<selectPrimeNumbers to="5" numToSelect="4"/>' }
        - { level: error, marks: '<selectFromSequence from="0" to="5" numToSelect="2" coprime/>' }
        - { level: error, marks: '<selectFromSequence from="2" to="2" numToSelect="2" withReplacement coprime/>' }
        - { level: error, marks: '<selectFromSequence from="6" to="15" exclude="7 8 9 11 12 13 14" numToSelect="2" coprime/>' }
        - { level: error, marks: '<select numToSelect="$n1">u v w</select>' }
        - { level: error, marks: '<selectFromSequence to="2" numToSelect="$n1"/>' }
        - { level: error, marks: '<selectPrimeNumbers to="$n1" numToSelect="5"/>' }
        - { level: error, marks: '<select numToSelect="$n2">u v w</select>' }
        - { level: error, marks: '<select numToSelect="$n3">u v w</select>' }
        - { level: error, marks: '<select numToSelect="$n4">u v w</select>' }
        - { level: error, marks: '<select numToSelect="$n5">u v w</select>' }
        - { level: error, marks: '<select numToSelect="$r[1].q">u v w</select>' }
expectedFailures:
    cells:
        ref: "#5394"
        reason: "no error for a coprime of 6, 10 and 15"
        fails:
            - 'no error at "<selectFromSequence from=\"6\" to=\"15\" exclude=\"7 8 9 11 12 13 14\" numToSelect=\"2\" coprime/>"'
```

```yaml case
name: a uniform distribution from above to draws between them, as a discrete one does whose step goes down, and one that can draw nothing is an error
principle: DIAGNOSTICS-2.8
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectRandomNumbers name="s" type="uniform" from="5" to="4"/><selectRandomNumbers name="t" type="discreteUniform" from="5" to="4" step="-1"/></setup>
    <p name="p"><boolean>$s >= 4 and $s <= 5</boolean>, <boolean>$t = 4 or $t = 5</boolean></p>
    <p name="q">[<selectRandomNumbers type="gaussian" variance="-1" numToSelect="0"/>]</p>
    <p><selectRandomNumbers type="discreteUniform" from="1" to="3" exclude="1 2 3"/></p>
    <p><selectRandomNumbers type="gaussian" variance="-2"/></p>
variants: [1, 2]
expect:
    showsOf: [{ name: p, shows: "true, true" }]
    diagnostics:
        - { level: error, marks: 'variance="-1"' }
        - { level: error, marks: 'exclude="1 2 3"' }
        - { level: error, marks: 'variance="-2"' }
expectedFailures:
    js:
        ref: "#3918, #3938"
        reason: "the errors are at the whole tags, and there is none for a selection of nothing"
        fails:
            - 'no error at "variance=\"-1\""'
            - 'no error at "exclude=\"1 2 3\""'
            - 'no error at "variance=\"-2\""'
            - 'unexpected error doenet-e0036 at "<selectRandomNumbers type=\"discreteUniform\" from=\"1\" to=\"3\" exclude=\"1 2 3\"/>"'
            - 'unexpected error doenet-w0126 at "<selectRandomNumbers type=\"gaussian\" variance=\"-2\"/>"'
```

```yaml case
name: a select whose options name variants is an error where another selection may give a count below the options of a variant, or a variant has none
doenetML: |
    <variantControl numVariants="2" variantNames="a b" uniqueVariants="false"/><setup><selectFromSequence name="n" from="1" to="2"/><selectFromSequence name="z" from="0" to="1"/><selectFromSequence name="t" from="2" to="2"/></setup>
    <p><select numToSelect="$n"><option selectForVariants="a b">u</option><option selectForVariants="a b">v</option></select></p>
    <p><select numToSelect="$n"><option selectForVariants="a">w</option></select></p>
    <p><select numToSelect="$z"><option selectForVariants="a">x</option><option selectForVariants="b">y</option></select></p>
    <p name="p"><select numToSelect="$t"><option selectForVariants="a b">u</option><option selectForVariants="a b">u</option></select></p>
variants: [1, 2]
expect:
    showsOf: [{ name: p, shows: "u, u" }]
    diagnostics:
        - { level: error, marks: '<select numToSelect="$n"><option selectForVariants="a b">u</option><option selectForVariants="a b">v</option></select>' }
        - { level: error, marks: '<select numToSelect="$n"><option selectForVariants="a">w</option></select>' }
        - { level: error, marks: '<select numToSelect="$z"><option selectForVariants="a">x</option><option selectForVariants="b">y</option></select>' }
expectedFailures:
    cells:
        ref: "#5394"
        reason: "no error for the two whose count doesn't match the options"
        fails:
            - 'no error at "<select numToSelect=\"$n\"><option selectForVariants=\"a b\">u</option><option selectForVariants=\"a b\">v</option></select>"'
            - 'no error at "<select numToSelect=\"$z\"><option selectForVariants=\"a\">x</option><option selectForVariants=\"b\">y</option></select>"'
```

```yaml case
name: a select that copies an option by an index another selection gives is an error where its options name variants, since a variant may have none
principle: DIAGNOSTICS-2.5
doenetML: |
    <variantControl numVariants="2" variantNames="a b" uniqueVariants="false"/><setup><group name="o"><option selectForVariants="a">x</option><option>y</option></group><collect name="g" componentType="option" from="$o"/><selectFromSequence name="k" from="1" to="2"/></setup>
    <p name="p">A <select name="s"><option copy="$g[$k]"/><option selectForVariants="b">z</option></select> B</p><p name="q">C $s D</p>
variants: [1, 2, 3]
expect:
    showsOf: [{ name: p, shows: "A ⟦⟧ B" }, { name: q, shows: "C ＿ D" }]
    diagnostics:
        - { level: error, marks: '<select name="s"><option copy="$g[$k]"/><option selectForVariants="b">z</option></select>' }
expectedFailures:
    cells:
        ref: "#5403"
        reason: "errors at the collect and at the option's selectForVariants too"
        fails:
            - 'unexpected error cells-unsupported-attribute at "selectForVariants=\"a\""'
            - 'unexpected error doenet-w0073 at "componentType=\"option\""'
```

```yaml case
name: a select may copy an option by an index another selection gives where no option names a variant
doenetML: |
    <variantControl uniqueVariants="false"/><setup><group name="o"><option>x</option><option>x</option></group><collect name="g" componentType="option" from="$o"/><selectFromSequence name="k" from="1" to="2"/></setup>
    <p name="p">A <select><option copy="$g[$k]"/><option>x</option></select> B</p>
variants: [1, 2, 3]
expect:
    showsOf: [{ name: p, shows: "A x B" }]
    diagnostics: []
expectedFailures:
    cells:
        ref: "#5403"
        reason: "the select and the collect are refused"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after the load (variant 2): p shows'
            - 'after the load (variant 3): p shows'
            - 'unexpected error doenet-w0073 at "componentType=\"option\""'
            - 'unexpected error cells-unsupported at "<select><option copy=\"$g[$k]\"/><option>x</option></select>"'
```

### CHOICES-2.6: a selection's parameters are in a form the load can check

**Rule.** A parameter is one of:
- a literal;
- a reference CHOICES-2.1 allows whose range is known: another selection, a literal `<number>`, a
  repeat's index or value, a module attribute, an entry of a literal list at an index of these;
- a `<number>`, `<integer>` or `<math>` whose content is in these forms (`<number
  name="m">$a + 2</number>` and `numToSelect="$m"`), but not a `<number>` with `valueOnNaN` or a
  `<math>` with `simplify` that holds another selection's value;
- these combined with `+`, `−`, `×`, `/`, integer division, `min`, `max`, `abs`, `floor`, `ceil`
  and `round`;
- a part that reads nothing from the variant or an iteration, which is its value in any form
  (`$a + 2^3`).

A constant is read as any attribute reads it, in a number parameter and in a boolean one alike
(ATTRIBUTES-1.2, REFERENCES-2.2): a `<text>` that is a number is that number, a boolean is no
number, and a boolean parameter takes a `<boolean>`, whatever constants it reads, or an expression
of constants (`withReplacement="$n = 3"`).

Anything else is an error at the parameter that names the part that isn't analysable, and the
`<number>` it is in, if any. A boolean parameter (`withReplacement`, `coprime`) that isn't constant is
one reference to another selection. A parameter that can't keep a selection from being made, such
as `selectWeight`, isn't held to this rule. The list of forms may grow.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence name="a" from="1" to="5"/><selectFromSequence from="1" to="$a^2+5"/>` | shows `«a»` and an error box; an error at `to="$a^2+5"` that quotes `$a^2` |
| `<selectFromSequence name="a" from="3" to="3" hide/><number name="m">$a + 2</number><selectFromSequence from="1" to="$m" numToSelect="5" sort/>` | shows `5 1, 2, 3, 4, 5`; no error, and an info at the last tag that variants may repeat (CHOICES-2.10) |

**Why.** A selection that can't be analysed can't be proven at load (CHOICES-2.5).

**Related.** CHOICES-2.1, CHOICES-2.5.

**Status.** Known violations: #5347 (the cells core: `coprime` or `withReplacement` from another
selection, or from most constants, is an error, and an expression with no reference there is read as
false), #5402 (both cores: a parameter that reads a constant with `valueOnNaN` or `simplify`, or
holds a function of a constant, is an error, and on the JavaScript core one holding a power of a
constant beside another selection), #5426 (the cells core: a `<text>` that is a number is refused in
most number parameters, and a boolean counts as 1 in `numToSelect`), #5424 (the JavaScript core:
`sort` takes a value a reader can change), #5446 (both cores: a selection of `<group>`s of one
boolean isn't read as one of booleans), #5396, #5397, #5403 (the cells core: a letters or math
sequence whose range reads a value is refused, the error of a form the load can't check is at the
whole tag or doesn't name the part, and a `<select>` can't copy an option by an index).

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
```

```yaml case
principle: CHOICES-2.7
name: a numToSelect may read a chain of numbers and maths written after the selection
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectPrimeNumbers numToSelect="$n" withReplacement name="s" from="1020" to="1050" exclude="1031 1049"/></p>
    <p><selectFromSequence numToSelect="$n" withReplacement name="t" from="-4" to="4" step="2" exclude="0"/></p>
    <setup><number extend="$n3" name="n2"/><math extend="$num1" name="n"/><math name="num1">$n2+$num2+2</math><math name="num2">$n3+$num3</math><number extend="$num3" name="n3"/><number name="num3">1</number></setup>
    <p>$s.numItems $t.numItems</p>
variants: [1, 2]
expect: { shows: "«s» «t» 5 5" }
```

```yaml case
name: a number with valueOnNaN or a math with simplify, holding another selection's value, is an error at the parameter
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" to="2"/><number name="m" valueOnNaN="0">$a</number><math name="s" simplify>$a+1</math></setup>
    <p>[<selectFromSequence to="$m"/>|<selectFromSequence to="$s"/>]</p>
expect:
    shows: "[⟦⟧|⟦⟧]"
    diagnostics:
        - { level: error, marks: 'to="$m"', quotes: ["$m"] }
        - { level: error, marks: 'to="$s"', quotes: ["$s"] }
expectedFailures:
    cells:
        ref: "#5397"
        reason: "the number is read, and the error is at the whole tag"
        fails:
            - 'after the load: no error at "to=\"$m\"" quoting ["$m"]'
            - 'after the load: unexpected error doenet-e0073 at "<selectFromSequence to=\"$m\"/>"'
```

```yaml case
name: a selection whose options are each a group of one boolean gives a withReplacement, as one of booleans does
principle: CHOICES-1.5
doenetML: |
    <variantControl uniqueVariants="false"/><setup><select name="o"><option><group><boolean>true</boolean></group></option><option><group><boolean>true</boolean></group></option></select><selectFromSequence name="a" to="3"/></setup>
    <p name="p"><select numToSelect="2" withReplacement="$o" type="text">u</select></p><p name="q"><select name="s" numToSelect="$a" withReplacement="$o" type="text">u</select></p><p name="r"><boolean>$s.numItems = $a</boolean></p>
variants: [1, 2]
expect: { showsOf: [{ name: p, shows: "u, u" }, { name: r, shows: "true" }] }
expectedFailures:
    js:
        ref: "#5446"
        reason: "the group isn't read as its boolean"
        fails:
            - "after the load (variant 1): p shows"
            - "after the load (variant 1): r shows"
            - 'unexpected error doenet-e0073 at "<select numToSelect=\"2\" withReplacement=\"$o\" type=\"text\">u</select>"'
            - 'unexpected error doenet-e0073 at "<select name=\"s\" numToSelect=\"$a\" withReplacement=\"$o\" type=\"text\">u</select>"'
            - "after the load (variant 2): p shows"
            - "after the load (variant 2): r shows"
    cells:
        ref: "#5347, #5446"
        reason: "any selection is refused there"
        fails:
            - "after the load (variant 1): p shows"
            - "after the load (variant 1): r shows"
            - 'unexpected error doenet-e0090 at "withReplacement=\"$o\""'
            - "after the load (variant 2): p shows"
            - "after the load (variant 2): r shows"
```

```yaml case
name: a constant text that is a number is that number in every number parameter, and one that isn't is an error at it
principle: [ATTRIBUTES-1.2, REFERENCES-2.2]
doenetML: |
    <variantControl uniqueVariants="false"/><setup><text name="k">2</text><text name="w">1+1</text><text name="z">cat</text></setup>
    <p name="p"><selectFromSequence from="1" to="3" numToSelect="$k" exclude="$k" sort/>|<selectFromSequence from="$k" to="2"/>|<selectFromSequence from="2" to="$k"/>|<selectFromSequence from="1" step="$k" to="3" numToSelect="2" sort/>|<selectFromSequence from="1" to="3" length="$k" numToSelect="2" sort/>|<selectFromSequence from="$w" to="2"/></p>
    <p name="q"><select numToSelect="$k" type="text">u u</select>|<selectPrimeNumbers from="$k" to="3" numToSelect="$k" sort/>|<selectRandomNumbers type="discreteUniform" from="$k" to="$k" numToSelect="$k"/></p>
    <p name="r">[<selectFromSequence to="$z"/>]</p>
expect:
    showsOf: [{ name: p, shows: "1, 3|2|2|1, 3|1, 3|2" }, { name: q, shows: "u, u|2, 3|2, 2" }, { name: r, shows: "[⟦⟧]" }]
    diagnostics: [{ level: error, marks: 'to="$z"' }]
expectedFailures:
    js:
        ref: "#5401"
        reason: "the error is at the whole tag"
        fails:
            - 'after the load: no error at "to=\"$z\""'
            - 'after the load: unexpected info doenet-i0014 at "<selectFromSequence to=\"$z\"/>"'
            - 'after the load: unexpected error doenet-e0036 at "<selectFromSequence to=\"$z\"/>"'
    cells:
        ref: "#5426"
        reason: "a text is refused, or not read, in most number parameters"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: unexpected error doenet-e0074 at "exclude=\"$k\""'
            - 'after the load: unexpected error doenet-e0074 at "from=\"$k\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$k\""'
            - 'after the load: unexpected error doenet-e0074 at "step=\"$k\""'
            - 'after the load: unexpected error doenet-e0074 at "from=\"1\""'
            - 'after the load: unexpected error doenet-e0074 at "from=\"$w\""'
            - 'after the load: unexpected error doenet-e0073 at "<select numToSelect=\"$k\" type=\"text\">u u</select>"'
```

```yaml case
name: texts a selection picks, and a module's text, are read as numbers or letters in the parameters
principle: ATTRIBUTES-1.2
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
      <select name="a" type="text">2 2+1</select><number name="na">$a</number><selectFromSequence name="s" to="5" numToSelect="$a" exclude="$a"/>
      <module name="m"><moduleAttributes><text name="k">2</text></moduleAttributes><selectFromSequence name="t" to="$k+$a" numToSelect="$k"/></module><module name="m1" copy="$m"/><module name="m2" copy="$m" k="3"/>
      <module name="w"><moduleAttributes><text name="z">e</text></moduleAttributes><p name="p"><selectFromSequence type="letters" to="$z" length="3" numToSelect="3" sort/></p></module>
    </setup>
    <repeatForSequence name="r" length="1" indexName="i"><select name="b" type="text">c d</select><selectFromSequence name="u" type="letters" from="$b" length="$i+2"/></repeatForSequence>
    <p name="ps"><boolean>$s.numItems = $na</boolean> $m1.t.numItems $m2.t.numItems $r[1].u</p><module name="w1" copy="$w"/><module name="w2" copy="$w" z="d"/>
variants: [1, 2, 3]
expect: { showsOf: [{ name: ps, shows: "true 2 3 «u»" }, { name: w1.p, shows: "c, d, e" }, { name: w2.p, shows: "b, c, d" }] }
expectedFailures:
    cells:
        ref: "#5426, #5396"
        reason: "a text another selection picks is refused, a letters sequence's `to` keeps the module's own text, and one whose length reads an index is refused"
        fails:
            - "after the load (variant 1): ps shows"
            - "after the load (variant 1): w2.p shows"
            - 'unexpected error doenet-e0073 at "<selectFromSequence name=\"s\" to=\"5\" numToSelect=\"$a\" exclude=\"$a\"/>"'
            - 'unexpected error doenet-e0074 at "to=\"$k+$a\""'
            - 'unexpected error cells-unsupported at "<selectFromSequence name=\"u\" type=\"letters\" from=\"$b\" length=\"$i+2\"/>"'
            - "after the load (variant 2): ps shows"
            - "after the load (variant 2): w2.p shows"
            - "after the load (variant 3): ps shows"
            - "after the load (variant 3): w2.p shows"
```

```yaml case
name: a text a selection picks that may be no number, or no letters, is an error in every variant
principle: CHOICES-2.5
doenetML: |
    <variantControl uniqueVariants="false"/><setup><select name="x" type="text">x 1</select><select name="b" type="text">a %</select><select name="c" type="text">c %</select></setup>
    <p>[<selectFromSequence from="$x" to="$x+3"/>|<selectFromSequence type="letters" from="$b"/>|<selectFromSequence type="letters" to="$c" length="3"/>]</p>
variants: [1, 2]
expect:
    shows: "[⟦⟧|⟦⟧|⟦⟧]"
    diagnostics:
        - { level: error, marks: '<selectFromSequence from="$x" to="$x+3"/>' }
        - { level: error, marks: '<selectFromSequence type="letters" from="$b"/>' }
        - { level: error, marks: '<selectFromSequence type="letters" to="$c" length="3"/>' }
expectedFailures:
    cells:
        ref: "#5426"
        reason: "the error is at the attribute, for any text"
        fails:
            - 'no error at "<selectFromSequence from=\"$x\" to=\"$x+3\"/>"'
            - 'unexpected error doenet-e0074 at "from=\"$x\""'
```

```yaml case
name: a boolean is no number, one error, at the reference, as the whole of a parameter, and nothing is selected
principle: VALUES-1.4
doenetML: |
    <variantControl uniqueVariants="false"/><setup><boolean name="k">true</boolean></setup>
    <p name="p">[<selectFromSequence to="3" numToSelect="$k"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: "$k" }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning at the reference, and a second diagnostic, an error, at the attribute"
        fails:
            - 'no error at "$k"'
            - 'unexpected warning doenet-w0203 at "$k"'
            - 'unexpected error doenet-e0074 at "numToSelect=\"$k\""'
    cells:
        ref: "#3311, #5426"
        reason: "no error, and no error box; it is counted as 1, with no diagnostic"
        fails:
            - 'after the load: p shows'
            - 'no error at "$k"'
```

```yaml case
name: a boolean parameter takes any constant, a boolean through a chain, a comparison, an expression or a module's attribute
principle: ATTRIBUTES-1.2
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
      <boolean name="t">true</boolean><boolean name="c">$t</boolean><boolean name="f">false</boolean><number name="n">3</number><boolean name="cmp">$n=3</boolean>
      <module name="m"><moduleAttributes><boolean name="wr">true</boolean></moduleAttributes><p name="p"><select numToSelect="3" withReplacement="$wr" type="text">u u</select></p></module>
    </setup>
    <p name="ps"><select numToSelect="3" withReplacement="$t" type="text">u u</select>|<select numToSelect="3" withReplacement="$c" type="text">u u</select>|<select numToSelect="3" withReplacement="$cmp" type="text">u u</select>|<select numToSelect="3" withReplacement="$n > 1" type="text">u u</select>|<select numToSelect="3" withReplacement="1>0" type="text">u u</select></p>
    <p name="q"><selectFromSequence from="2" to="3" numToSelect="2" sort coprime="$t"/>|<selectFromSequence from="2" to="4" exclude="3" numToSelect="2" sort coprime="$f"/></p><module name="m1" copy="$m"/>
expect: { showsOf: [{ name: ps, shows: "u, u, u|u, u, u|u, u, u|u, u, u|u, u, u" }, { name: q, shows: "2, 3|2, 4" }, { name: m1.p, shows: "u, u, u" }] }
expectedFailures:
    cells:
        ref: "#5347"
        reason: "`withReplacement` takes only a boolean written `true` or `false`, `coprime` no reference, and an expression with no reference is read as false"
        fails:
            - "after the load: ps shows"
            - "after the load: q shows"
            - "after the load: showsOf m1.p"
            - 'after the load: unexpected error doenet-e0090 at "withReplacement=\"$c\""'
            - 'after the load: unexpected error doenet-e0090 at "withReplacement=\"$cmp\""'
            - 'after the load: unexpected error doenet-e0090 at "withReplacement=\"$n > 1\""'
            - 'after the load: unexpected error doenet-e0035 at "<select numToSelect=\"3\" withReplacement=\"1>0\" type=\"text\">u u</select>"'
            - 'after the load: unexpected error doenet-e0090 at "coprime=\"$t\""'
            - 'after the load: unexpected error doenet-e0090 at "coprime=\"$f\""'
            - 'after the load: unexpected error doenet-e0090 at "<module name=\"m1\" copy=\"$m\"/>"'
```

```yaml case
name: a withReplacement that a constant makes false is an error at a select of too few options, whatever another selection gives
principle: CHOICES-2.5
doenetML: |
    <variantControl uniqueVariants="false"/><setup><boolean name="f">false</boolean><boolean name="c">$f</boolean><number name="n">0</number><selectFromSequence name="a" to="3"/></setup>
    <p>[<select numToSelect="$a" withReplacement="$f">u</select>|<select numToSelect="$a" withReplacement="$c">u</select>|<select numToSelect="$a" withReplacement="$n > 1">u</select>|<select numToSelect="3" withReplacement="$f">u v</select>]</p>
expect:
    shows: "[⟦⟧|⟦⟧|⟦⟧|⟦⟧]"
    diagnostics:
        - { level: error, marks: '<select numToSelect="$a" withReplacement="$f">u</select>' }
        - { level: error, marks: '<select numToSelect="$a" withReplacement="$c">u</select>' }
        - { level: error, marks: '<select numToSelect="$a" withReplacement="$n > 1">u</select>' }
        - { level: error, marks: '<select numToSelect="3" withReplacement="$f">u v</select>' }
expectedFailures:
    cells:
        ref: "#5347"
        reason: "a constant is refused at the attribute"
        fails:
            - 'after the load: no error at "<select numToSelect=\"$a\" withReplacement=\"$c\">u</select>"'
            - 'after the load: no error at "<select numToSelect=\"$a\" withReplacement=\"$n > 1\">u</select>"'
            - 'after the load: unexpected error doenet-e0090 at "withReplacement=\"$c\""'
            - 'after the load: unexpected error doenet-e0090 at "withReplacement=\"$n > 1\""'
```

```yaml case
name: a number in a withReplacement is no boolean, an error at the reference, so the selection is made without replacement
principle: VALUES-1.4
doenetML: |
    <variantControl uniqueVariants="false"/><setup><number name="n">2</number><selectFromSequence name="x" from="1" to="2"/></setup>
    <p name="p"><select numToSelect="2" withReplacement="$n" type="text">u u</select>|<select numToSelect="2" withReplacement="$x" type="text">u u</select></p>
expect:
    showsOf: [{ name: p, shows: "u, u ⟦⟧|u, u ⟦⟧" }]
    diagnostics: [{ level: error, marks: "$n" }, { level: error, marks: "$x" }]
expectedFailures:
    js:
        ref: "#3311, #3210"
        reason: "a warning, with no error box; the warning marks the whole attribute"
        fails:
            - 'after the load: p shows'
            - 'no error at "$n"'
            - 'no error at "$x"'
            - 'unexpected warning doenet-w0203 at "withReplacement=\"$n\""'
            - 'unexpected warning doenet-w0203 at "withReplacement=\"$x\""'
    cells:
        ref: "#3311, #5347"
        reason: "no error, and no error box; it is refused at the attribute"
        fails:
            - 'after the load: p shows'
            - 'no error at "$n"'
            - 'no error at "$x"'
            - 'unexpected error doenet-e0090 at "withReplacement=\"$n\""'
            - 'unexpected error doenet-e0090 at "withReplacement=\"$x\""'
```

```yaml case
name: a boolean in a parameter is an error at the reference, and one counted by convertBoolean is read
principle: VALUES-1.4
doenetML: |
    <variantControl uniqueVariants="false"/><setup><boolean name="b">true</boolean><number name="nb" convertBoolean>$b</number></setup>
    <p name="p"><selectFromSequence from="0" to="$b + 2"/></p><p name="q"><selectFromSequence from="3" to="$nb + 2"/></p>
expect:
    showsOf:
        - { name: p, shows: '⟦⟧' }
        - { name: q, shows: '3' }
    diagnostics:
        - { level: error, marks: '$b' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning at the reference, and a second diagnostic, an error, at the attribute"
        fails:
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected error doenet-e0074 at "to=\"$b + 2\""'
    cells:
        ref: "#3311"
        reason: "a warning at the reference, and a second diagnostic, an error, at the attribute"
        fails:
            - 'no error at "$b"'
            - 'unexpected error doenet-e0074 at "to=\"$b + 2\""'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
name: a selection in a module that reads a point's coordinate is one error at it, however many copies the module has
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><module name="m"><moduleAttributes><integer name="k">2</integer></moduleAttributes><point name="P">($k, 0)</point><p name="p"><select numToSelect="$P.x" type="number">0 1 2 3 4 5 6 7 8 9</select></p></module></setup>
    <module name="m1" copy="$m"/><module name="mw" copyWithState="$m1" k="4"/>
expect:
    showsOf: [{ name: m1.p, shows: "⟦⟧" }, { name: mw.p, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'numToSelect="$P.x"', quotes: ["$P.x"] }
```

```yaml case
name: a coprime or a withReplacement may be another selection's boolean, and one a boolean input gives is an error at it
doenetML: |
    <variantControl uniqueVariants="false"/><booleanInput name="b"/><setup><select name="s" type="boolean">true true</select></setup>
    <p name="p1"><selectFromSequence from="2" to="3" numToSelect="2" sort coprime="$b"/></p>
    <p name="p2"><selectFromSequence from="2" to="3" numToSelect="2" sort withReplacement="$b"/></p>
    <p name="p3"><selectFromSequence from="2" to="3" numToSelect="2" sort coprime="$s"/></p>
    <p name="p4"><selectFromSequence from="2" to="2" numToSelect="2" sort withReplacement="$s"/></p>
expect:
    showsOf:
        - { name: p1, shows: "⟦⟧" }
        - { name: p2, shows: "⟦⟧" }
        - { name: p3, shows: "2, 3" }
        - { name: p4, shows: "2, 2" }
    diagnostics:
        - { level: error, marks: 'coprime="$b"' }
        - { level: error, marks: 'withReplacement="$b"' }
expectedFailures:
    cells:
        ref: "#5347"
        reason: "one from another selection is an error"
        fails:
            - 'after the load: p3 shows'
            - 'after the load: p4 shows'
            - 'after the load: unexpected error doenet-e0090 at "coprime=\"$s\""'
            - 'after the load: unexpected error doenet-e0090 at "withReplacement=\"$s\""'
```

```yaml case
name: a section's number or a fixed graph's axis can't change, but the load can't analyze it, so a sequence's to that reads one is an error at it
doenetML: |
    <section name="sec"/><graph name="g" fixAxes xMax="7"/><p name="p"><selectFromSequence to="$sec.sectionNumber"/><selectFromSequence to="$g.xMax"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧⟦⟧" }]
    diagnostics:
        - { level: error, marks: 'to="$sec.sectionNumber"' }
        - { level: error, marks: 'to="$g.xMax"' }
expectedFailures:
    cells:
        ref: "#5345"
        reason: "no error where the `to` reads a fixed graph's axis"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "to=\"$g.xMax\""'
            - 'after the load: unexpected info doenet-i0027 at "<selectFromSequence to=\"$g.xMax\"/>"'
```

```yaml case
name: a parameter may be arithmetic, min, max, abs, floor, ceil and round of values, in place or in a number, an integer or a math
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="a1" to="5"/>
        <selectFromSequence name="a2" to="5"/>
        <selectFromSequence name="a3" to="5"/>
        <selectFromSequence name="a4" to="5"/>
        <selectFromSequence name="a5" to="5"/>
        <selectFromSequence name="a6" to="5"/>
        <selectFromSequence name="a7" to="5"/>
        <selectFromSequence name="a8" to="5"/><number name="m8">$a8 + 2</number>
        <selectFromSequence name="a9" to="5"/><integer name="m9">max(2, $a9) - 1</integer>
        <selectFromSequence name="a10" from="2" to="3"/><integer name="k10">2.4</integer>
        <selectFromSequence name="a11" from="2" to="3"/><integer name="k11">$a11-0.6</integer>
        <number name="n212">2.4</number><integer name="k12" extend="$n212"/><selectFromSequence name="a12" from="2" to="3"/>
        <selectFromSequence name="a13" to="5"/><math name="m13">$a13 + 2</math>
        <selectFromSequence name="a14" to="3"/><math name="m14">$a14 + 2</math>
    </setup>
    <p name="p1"><selectFromSequence to="6" numToSelect="$a1 + 1"/></p>
    <p name="p2"><selectFromSequence to="6" numToSelect="2$a2"/></p>
    <p name="p3"><selectFromSequence to="6" numToSelect="min($a3, 2)"/></p>
    <p name="p4"><selectFromSequence to="6" numToSelect="abs($a4 - 3)"/></p>
    <p name="p5"><selectFromSequence to="6" numToSelect="floor($a5 / 2)"/></p>
    <p name="p6"><selectFromSequence to="6" numToSelect="ceil($a6 / 2)"/></p>
    <p name="p7"><selectFromSequence to="6" numToSelect="round($a7/2) + 4"/></p>
    <p name="p8"><selectFromSequence to="10" numToSelect="$m8"/></p>
    <p name="p9"><selectFromSequence to="3" numToSelect="$m9"/></p>
    <p name="p10"><selectFromSequence to="$a10" exclude="$k10" numToSelect="2"/></p>
    <p><selectFromSequence from="$k11" to="3" numToSelect="2" name="s11"/></p><p name="pp11">$s11.numItems</p>
    <p name="p12"><selectFromSequence to="$a12" exclude="$k12" numToSelect="2"/></p>
    <p name="p13"><selectFromSequence to="6" numToSelect="$m13"/></p>
    <p><selectFromSequence to="6" numToSelect="$m14" name="s14"/></p><p name="pp14"><boolean>$s14.numItems = $a14 + 2</boolean></p>
expect:
    showsOf:
        - { name: p2, shows: "⟦⟧" }
        - { name: p7, shows: "⟦⟧" }
        - { name: p9, shows: "⟦⟧" }
        - { name: p10, shows: "⟦⟧" }
        - { name: pp11, shows: "2" }
        - { name: p12, shows: "⟦⟧" }
        - { name: p13, shows: "⟦⟧" }
        - { name: pp14, shows: "true" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="6" numToSelect="2$a2"/>' }
        - { level: error, marks: '<selectFromSequence to="6" numToSelect="round($a7/2) + 4"/>' }
        - { level: error, marks: '<selectFromSequence to="3" numToSelect="$m9"/>' }
        - { level: error, marks: '<selectFromSequence to="$a10" exclude="$k10" numToSelect="2"/>' }
        - { level: error, marks: '<selectFromSequence to="$a12" exclude="$k12" numToSelect="2"/>' }
        - { level: error, marks: '<selectFromSequence to="6" numToSelect="$m13"/>' }
expectedFailures:
    cells:
        ref: "#5395"
        reason: "an error on the count from a `<math>` that can always be made"
        fails:
            - 'after the load: pp14 shows'
            - 'after the load: unexpected error doenet-e0073 at "<selectFromSequence to=\"6\" numToSelect=\"$m14\" name=\"s14\"/>"'
```

```yaml case
name: content that reads nothing from the variant is its value in any form, and a power or a function of a value that does, or an entry of a list a sequence fills, is an error at the parameter
doenetML: |
    <variantControl uniqueVariants="false"/>
    <setup>
        <selectFromSequence name="a1" to="3"/><number name="m1">pi</number>
        <selectFromSequence name="a2" to="3"/><number name="m2">3!</number>
        <selectFromSequence name="a3" to="3"/><number name="n3">2</number><number name="m3">$n3^2</number>
        <selectFromSequence name="a4" to="3"/><number name="m4">e</number>
        <selectFromSequence name="a5" to="2"/>
        <selectFromSequence name="a6" to="5"/><number name="m6">$a6^2</number>
        <selectFromSequence name="a7" to="5"/><function name="f7">x^2</function>
        <repeat name="r10" for="1" valueName="v10"><number name="n10">2</number></repeat>
        <number name="m11" valueOnNaN="3">x</number><selectFromSequence name="a11" to="3"/>
        <math name="m12" simplify>x-x+3</math><selectFromSequence name="a12" to="3"/>
        <number name="n13">3</number><selectFromSequence name="a13" to="2"/>
        <selectFromSequence name="a14" to="2"/><number name="m14"><number>$a14</number>^2</number>
        <list name="l15" type="number"><sequence from="5" to="7"/></list><selectFromSequence name="k15" to="2"/>
        <number extend="$n316" name="n216"/><math extend="$m116" name="n16"/><math name="m116">$n216+$m216</math><number name="m216">2</number><number name="n316">1</number>
        <sequence name="o17" from="1" to="9" step="2"/><selectFromSequence name="a17" to="2"/>
    </setup>
    <p name="p1"><selectFromSequence to="$m1" numToSelect="$a1"/></p>
    <p name="p2"><selectFromSequence to="$m2" numToSelect="$a2"/></p>
    <p name="p3"><selectFromSequence to="$m3" numToSelect="$a3"/></p>
    <p name="p4"><selectFromSequence to="$m4" numToSelect="$a4"/></p>
    <p><selectFromSequence to="$a5+2^3" numToSelect="9" name="s5"/></p><p name="pp5">$s5.numItems</p>
    <p name="p6"><selectFromSequence to="30" numToSelect="$m6"/></p>
    <p name="p7"><selectFromSequence to="$$f7($a7)"/></p>
    <p><select name="s10" numToSelect="$r10[1].n10">u v w</select></p><p name="pp10">$s10.numItems</p>
    <p name="p11"><selectFromSequence to="$m11" numToSelect="$a11"/></p>
    <p name="p12"><selectFromSequence to="$m12" numToSelect="$a12"/></p>
    <p><selectFromSequence to="$a13+$n13^2" numToSelect="10" name="s13"/></p><p name="pp13">$s13.numItems</p>
    <p name="p14"><selectFromSequence to="$m14"/></p>
    <p name="p15"><selectFromSequence to="$l15[$k15]"/></p>
    <p><select name="s16" numToSelect="$n16">u v w x</select></p><p name="pp16">$s16.numItems</p>
    <p name="p17"><selectFromSequence to="10" exclude="$o17" numToSelect="$a17+3"/></p>
expect:
    showsOf:
        - { name: p4, shows: "⟦⟧" }
        - { name: pp5, shows: "9" }
        - { name: p6, shows: "⟦⟧" }
        - { name: p7, shows: "⟦⟧" }
        - { name: pp10, shows: "2" }
        - { name: pp13, shows: "10" }
        - { name: p14, shows: "⟦⟧" }
        - { name: p15, shows: "⟦⟧" }
        - { name: pp16, shows: "3" }
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="$m4" numToSelect="$a4"/>' }
        - { level: error, marks: 'numToSelect="$m6"', quotes: ['$m6', '$a6^2'] }
        - { level: error, marks: 'to="$$f7($a7)"', quotes: ['$$f7($a7)'] }
        - { level: error, marks: 'to="$m14"', quotes: ['$m14', '<number>$a14</number>^2'] }
        - { level: error, marks: 'to="$l15[$k15]"' }
expectedFailures:
    js:
        ref: "#5402"
        reason: "an error where a constant number has valueOnNaN, a constant math simplify, or a power of a constant stands beside the pick"
        fails:
            - 'after the load: pp13 shows'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$m11\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$m12\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$a13+$n13^2\""'
    cells:
        ref: "#5397, #5402"
        reason: "an error where a constant number has valueOnNaN or a constant math simplify, and the errors for other forms are at the whole tag, or don't name the part"
        fails:
            - 'after the load: no error at "numToSelect=\"$m6\""'
            - 'after the load: no error at "to=\"$$f7($a7)\""'
            - 'after the load: no error at "to=\"$m14\""'
            - 'after the load: unexpected error doenet-e0073 at "<selectFromSequence to=\"30\" numToSelect=\"$m6\"/>"'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$$f7($a7)\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$m11\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$m12\""'
            - 'after the load: unexpected error doenet-e0074 at "to=\"$m14\""'
```

```yaml case
name: a count from a module's attribute is what the module or each copy of it writes, through a copy of a copy too, and may be another selection's
principle: CHOICES-2.5
doenetML: |
    <variantControl uniqueVariants="false"/><setup><module name="m"><moduleAttributes><integer name="k">2</integer></moduleAttributes><select name="s" numToSelect="$k">a b c</select></module><selectFromSequence name="a" from="1" to="3"/><module name="m1" copy="$m"/><module name="m2" copy="$m" k="3"/><module name="m3" copy="$m1" k="$a"/></setup>
    <p name="p">$m1.s.numItems, $m2.s.numItems, <boolean>$m3.s.numItems = $a</boolean></p>
variants: [1, 2]
expect:
    showsOf: [{ name: p, shows: "2, 3, true" }]
    diagnostics: []
```

```yaml case
name: a selection picks from what its parameters give for the values picked, in an attribute, a number, a letter, an iteration, a copy and an extend, and keeps it through a reload
principle: CHOICES-1.2
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" from="3" to="6"/><number name="m">$a + 1</number><selectFromSequence name="s" to="$a+2" numToSelect="$m" exclude="$a 11"/><selectFromSequence name="t" to="12" numToSelect="$a/2"/>
    <selectPrimeNumbers name="q" to="$a*10" numToSelect="$a"/><selectFromSequence name="l" type="letters" from="c" to="e"/><selectFromSequence name="u" type="letters" from="a" to="$l" numToSelect="3"/>
    <repeatForSequence name="r" to="3" indexName="i"><selectFromSequence name="v" to="$i+2" numToSelect="$i"/></repeatForSequence>
    <selectFromSequence name="x" to="$a+2" numToSelect="2"/><selectFromSequence name="y" copy="$x"/><selectFromSequence name="z" extend="$x"/></setup>
    <p name="p"><boolean>$s.numItems = $a+1</boolean>, <boolean>$t.numItems = round($a/2)</boolean>, <boolean>$q.numItems = $a</boolean></p>
    <p name="p2">$u.numItems, $r[1].v.numItems, $r[2].v.numItems, $r[3].v.numItems</p>
    <p name="p3">$y.numItems, <boolean>$z[1] = $x[1] and $z[2] = $x[2]</boolean>, <boolean>$y[1] <= $a+2</boolean></p>
    <p name="p4">$x|$z|$s</p>
variants: [1, 2, 3, 4]
expect:
    showsOf: [{ name: p, shows: "true, true, true" }, { name: p2, shows: "3, 1, 2, 3" }, { name: p3, shows: "2, true, true" }, { name: p4, shows: "«x»|«x»|«s»" }]
    diagnostics: []
steps:
    - { do: reload, expect: { showsOf: [{ name: p, shows: "true, true, true" }, { name: p4, shows: "«x»|«x»|«s»" }] } }
expectedFailures:
    cells:
        ref: "#5392, #5393, #5395, #5396"
        reason: "a selection whose range and count read the same pick is an error, a count of 1.5 picks nothing, the letters are refused, and a copy or an extend of a selection of two has no numItems and no second entry"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after step 1 (reload) (variant 1): p shows'
            - 'after the load (variant 2): p shows'
            - 'after step 1 (reload) (variant 2): p shows'
            - 'after the load (variant 3): p shows'
            - 'after step 1 (reload) (variant 3): p shows'
            - 'after the load (variant 4): p shows'
            - 'after step 1 (reload) (variant 4): p shows'
            - 'after the load (variant 1): p2 shows'
            - 'after the load (variant 2): p2 shows'
            - 'after the load (variant 3): p2 shows'
            - 'after the load (variant 4): p2 shows'
            - 'after the load (variant 1): p3 shows'
            - 'after the load (variant 2): p3 shows'
            - 'after the load (variant 3): p3 shows'
            - 'after the load (variant 4): p3 shows'
            - 'unexpected error doenet-e0073 at "<selectFromSequence name=\"s\" to=\"$a+2\" numToSelect=\"$m\" exclude=\"$a 11\"/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence name=\"u\" type=\"letters\" from=\"a\" to=\"$l\" numToSelect=\"3\"/>"'
            - 'unexpected error doenet-e0106 at "$y.numItems"'
            - 'unexpected error cells-no-entry at "$z[2]"'
```

```yaml case
name: a math sequence whose parameters combine what another selection picks with a fraction, a root or a symbol holds the maths as written
principle: VALUES-1.1
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" from="4" to="4"/><selectFromSequence name="b" type="math" from="sqrt(2)" step="1/2" length="1"/></setup>
    <p name="p"><selectFromSequence type="math" from="$a/3" step="1/3" length="1"/></p>
    <p name="q"><selectFromSequence type="math" from="pi" to="$a" /></p>
    <p name="r"><selectFromSequence type="math" from="$b" step="1/2" length="1"/></p>
    <p name="s"><selectFromSequence type="math" from="x+$a" step="1" length="2" exclude="x+$a"/></p>
    <p name="t"><selectFromSequence type="math" from="1" to="4" exclude="1 2 $a"/></p>
variants: [1, 2]
expect:
    showsOf: [{ name: p, shows: '\frac{4}{3}' }, { name: q, shows: '\pi' }, { name: r, shows: '\sqrt{2}' }, { name: s, shows: 'x + 5' }, { name: t, shows: "3" }]
    diagnostics: []
expectedFailures:
    cells:
        ref: "#5396"
        reason: "refused"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after the load (variant 2): p shows'
            - 'after the load (variant 1): q shows'
            - 'after the load (variant 2): q shows'
            - 'after the load (variant 1): r shows'
            - 'after the load (variant 2): r shows'
            - 'after the load (variant 1): s shows'
            - 'after the load (variant 2): s shows'
            - 'after the load (variant 1): t shows'
            - 'after the load (variant 2): t shows'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"$a/3\" step=\"1/3\" length=\"1\"/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"pi\" to=\"$a\" />"'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"$b\" step=\"1/2\" length=\"1\"/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"x+$a\" step=\"1\" length=\"2\" exclude=\"x+$a\"/>"'
            - 'unexpected error cells-unsupported at "<selectFromSequence type=\"math\" from=\"1\" to=\"4\" exclude=\"1 2 $a\"/>"'
```

### CHOICES-2.7: selections that read each other form an order, with no cycle

**Rule.** Selections that read each other form an order, and ranges flow forward through it: a
selection another reads is checked and made first, wherever it is written. A cycle among them is
an error at a component on it, and the rest renders (DIAGNOSTICS-2.5).

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="$a" numToSelect="3" sort/><selectFromSequence name="a" from="3" to="3"/>` | shows `1, 2, 3 3`; no error, and an info at the first tag that variants may repeat (CHOICES-2.10) |
| `<selectFromSequence name="a" from="1" to="$b"/><selectFromSequence name="b" from="1" to="$a"/>` | shows two error boxes; an error at `$b` and at `$a`, and no info that variants may repeat: the errors say enough (CHOICES-2.10) |

**Related.** CHOICES-2.5, DIAGNOSTICS-2.5, NAMES-1.7.

**Status.** Known violation: #3888 (the JavaScript core: an info beside the errors of a cycle).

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
```

```yaml case
name: selections reading each other in a cycle are an error
doenetML: <selectFromSequence name="a" from="1" to="$b"/><selectFromSequence name="b" from="1" to="$a"/>
expect:
    shows: ⟦e0005⟧ ⟦e0005⟧
    diagnostics:
        - { level: error, marks: $b, code: doenet-e0005 }
        - { level: error, marks: $a, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#3888"
        reason: "an info that variants may repeat at the first, though it is in error"
        fails:
            - 'after the load: unexpected info doenet-i0027 at "<selectFromSequence name=\"a\" from=\"1\" to=\"$b\"/>"'
```

```yaml case
name: a range goes through a chain of selections, in whatever order they are written
principle: CHOICES-2.5
doenetML: |
    <variantControl uniqueVariants="false"/><setup><selectFromSequence name="a" to="5"/><selectFromSequence name="b" to="$a"/></setup>
    <p><selectFromSequence to="3" numToSelect="$b"/></p>
    <p name="p">A <selectFromSequence to="3" numToSelect="$d" hide/></p><setup><selectFromSequence name="d" to="$c"/><selectFromSequence name="c" from="1" to="2"/></setup>
variants: [1, 2]
expect:
    showsOf: [{ name: p, shows: "A" }]
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="3" numToSelect="$b"/>' }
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

```yaml case
name: a warning written in a case, a repeat's template or an option is there at load, once, and stays as the case is shown and hidden and the iterations come and go
principle: [DIAGNOSTICS-1.1, DIAGNOSTICS-2.2]
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="0"/>
    <p name="p"><conditionalContent><case condition="$b"><tally categories="1 1">1</tally></case></conditionalContent></p>
    <p name="q"><repeatForSequence length="$n"><tally categories="2 2">2</tally></repeatForSequence></p>
    <p name="r"><select><option><tally categories="3 3">3</tally></option></select></p>
expect:
    showsOf: [{ name: p, shows: "" }, { name: q, shows: "" }, { name: r, shows: "1, 1" }]
    diagnostics:
        - { level: info, marks: 'length="$n"' }
        - { level: warning, marks: '<tally categories="1 1">1</tally>' }
        - { level: warning, marks: '<tally categories="2 2">2</tally>' }
        - { level: warning, marks: '<tally categories="3 3">3</tally>' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1, 1" }] } }
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: q, shows: "1, 1" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: q, shows: "" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "" }] } }
expectedFailures:
    js:
        ref: "#2506, #3949"
        reason: "a warning is there only once its content is made, and there is no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
            - 'after the load: no warning at "<tally categories=\"1 1\">1</tally>"'
            - 'after the load: no warning at "<tally categories=\"2 2\">2</tally>"'
            - 'after step 1 (setBoolean): no warning at "<tally categories=\"2 2\">2</tally>"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a selection in a case not shown that can't always be made is an error at load
principle: CHOICES-2.5
doenetML: |
    <variantControl uniqueVariants="false"/><booleanInput name="b"/><setup><selectFromSequence name="a" from="1" to="10"/></setup><conditionalContent condition="$b"><p><selectFromSequence to="$a" numToSelect="3"/></p></conditionalContent>
variants: [1, 2]
expect:
    diagnostics:
        - { level: error, marks: '<selectFromSequence to="$a" numToSelect="3"/>' }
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

```yaml case
name: a conditional whose cases hold a text and a reference to a text shows the one of the case that holds, switched both ways
doenetML: |
    <setup><text name="t">jump</text></setup><booleanInput name="b"/>
    <p name="p"><conditionalContent><case condition="$b"><text>skip</text></case><else>$t</else></conditionalContent></p>
expect: { showsOf: [{ name: p, shows: jump }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: skip }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: jump }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: skip }] } }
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
            <p>$l.points[1]</p>
            <updateValue triggerWhen="$l.points[1].x > 5" target="$b" newValue="false" type="boolean" />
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

```yaml case
name: what is typed in an input collected from a conditional stays with its case, through a reload
principle: SAVING-2.1
doenetML: |
    <booleanInput name="b"/>
    <section name="s"><conditionalContent><case condition="$b"><mathInput name="i"/></case><else><mathInput name="i"/></else></conditionalContent></section>
    <collect name="col" componentType="mathInput" from="$s"/>
    <p name="p">$col</p>
expect: { showsOf: [{ name: p, shows: "[]" }] }
steps:
    - { do: typeMath, name: "col[1]", value: "x+1", expect: { showsOf: [{ name: p, shows: "[x+1]" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[]" }] } }
    - { do: typeMath, name: "col[1]", value: "y", expect: { showsOf: [{ name: p, shows: "[y]" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "[x+1]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[x+1]" }] } }
```

### CHOICES-1.5: a name inside a choice is visible when every branch declares it, with one type

**Rule.** A name inside a `<conditionalContent>`, or inside a selection that picks one
(CHOICES-1.8), is visible outside it, as a `<group>`'s is: `$x` finds the `x` in the case shown or
the option picked, and `$cc.x` works too. It names something only if every branch declares it,
with one type. "Every branch" is each `<case>` and the `<else>` if there is one, or each option.
- **A branch with no `x`** makes `$x` an error at the reference, decided at load, bare or on a tag.
  With no `<else>`, `x` in every case is enough: while no case is shown, `$x` is a blank. Where a
  reader could leave no case shown, there is an info at the reference, at load, as there is at a tag
  made from it (DIAGNOSTICS-2.9).
- **Branches declaring `x` with different types** make `$x` an error at the reference, bare or on
  a tag (REFERENCES-1.2), decided at load. Tags whose values are of one type are of one type, as they
  are in a list (LISTS-2.5): a `<number>`, a `<sum>` and a `<math>` are maths, and a `<latex>` and a
  `<text>` texts. A property after the name must still be one that every branch's tag has; a
  `<group>` of one component is that component, so a selection whose options are each a `<group>` of one
  `<boolean>` is a selection of booleans; a collection's type is "a collection of T", not
  its tag, so a `<repeat>` of maths and a `<select>` of several maths match. A `<group>` of
  several components is content, which differs from a collection. So a reference's type,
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
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent><p>$x</p><math extend="$x"/>` | shows `[false] a`, an error box for `$x`, then `＿` and an error box for `<math extend="$x"/>`; an error at `$x` for each (today `e0094`) |
| `<booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case></conditionalContent><p>[$x]</p>` | shows `[false] [＿]`, with an info at `$x`. Check `b`: `[true] 1 [1]` |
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
JavaScript core marks the error of a name on a tag, `<math extend="$x"/>`, at the tag), #4709 (the
JavaScript core takes a group of several and a group made from an iteration holding a repeat as one
type), #3949 and #5180 (the JavaScript core and the cells core: no info at load at a name in a case that
may not be shown), #5514 (the cells core: an index after a choice, a branch of which holds nothing),
#5627 (the cells core refuses a reference to a graph, a span, a paragraph, a div or a table every option
names), #5615 (the JavaScript core takes a `<sum>` and a `<math>` as two types, and the cells core a
`<latex>` and a `<text>`), #5776 (the cells core: an extend of a name in a case, with an attribute of
its own, is refused), #5909 (the cells core: a trigger naming what a case holds never fires), #5918 (the cells core: an
`extend` of a table, a figure or a section every option names puts it inside another one), #3840 (the
cells core refuses an action named in every case). Open: whether an input in one branch and a value of its type in another are one
type.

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
name: a name the else lacks, written on a tag, is an error at the reference, the tag made with a blank and its error box after it
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc">
        <case condition="$n < 0"><text name="a">dog</text> <text name="c">optional</text></case>
        <else><text name="a">mouse</text></else>
    </conditionalContent></p>
    <p>c1: <text extend="$cc.c" /> a1: <text extend="$cc.a" /></p>
expect:
    shows: "[] mouse c1: ＿ ⟦e0093⟧ a1: mouse"
    diagnostics:
        - { level: error, marks: $cc.c, code: doenet-e0093 }
steps:
    - do: typeMath
      name: n
      value: "-1"
      expect:
          shows: "[-1] dog optional c1: ＿ ⟦e0093⟧ a1: dog"
          diagnostics:
              - { level: error, marks: $cc.c, code: doenet-e0093 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$cc.c"'
            - 'after the load: unexpected error doenet-e0093 at "<text extend=\"$cc.c\" />"'
            - 'after step 1 (typeMath): shows'
            - 'after step 1 (typeMath): no error at "$cc.c"'
            - 'after step 1 (typeMath): unexpected error doenet-e0093 at "<text extend=\"$cc.c\" />"'
```

```yaml case
name: a name of different types in the cases is an error, bare and on a tag, the tag made with a blank and its error box after it
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent><p>$x</p>
expect:
    shows: "[false] a ⟦e0094⟧"
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0094 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent><math extend="$x"/>
      expect:
          shows: "[false] a ＿ ⟦e0094⟧"
          diagnostics:
              - { level: error, marks: $x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$x"'
            - 'after step 1 (load): unexpected error doenet-e0094 at "<math extend=\"$x\"/>"'
```

```yaml case
name: with no else, the name is a blank while no case is shown
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case></conditionalContent><p>[$x]</p>
expect: { shows: "[false] [＿]", diagnostics: [{ level: info, marks: '$x' }] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$x"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$x"'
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
doenetML: <select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">1</math></option></select><p>|$x|$s[1].x|$s[2].x|</p>
expect:
    shows: 1, 1 |⟦e0104⟧|1|1|
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0104 }
```

```yaml case
name: in the single-case form, names inside are visible, and blank while it shows nothing
doenetML: |
    <mathInput name="n" />
    <p><conditionalContent name="cc" condition="$n > 0"><text name="a">dog</text> mouse <text name="b">cat</text></conditionalContent></p>
    <p>[$cc.a] [$cc.b]</p>
expect: { shows: "[] [＿] [＿]", diagnostics: [{ level: info, marks: '$cc.a' }, { level: info, marks: '$cc.b' }] }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] dog mouse cat [dog] [cat]" }
    - do: typeMath
      name: n
      value: "0"
      expect: { shows: "[0] [＿] [＿]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$cc.a"'
            - 'no info at "$cc.b"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc.a"'
            - 'no info at "$cc.b"'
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
principle: ACTIONS-1.1
name: a trigger naming a text every case declares fires at each click on the one shown, before and after its own action changes the case
doenetML: |
    <boolean name="b"/>
    <p name="p"><conditionalContent name="cc"><case condition="$b"><delete><text name="x">A</text></delete></case><else><text name="x">A</text></else></conditionalContent> $b</p>
    <updateValue triggerWhenObjectsClicked="$cc.x" type="boolean" target="$b" newValue="not $b"/>
expect: { showsOf: [{ name: p, shows: "A false" }] }
steps:
    - { do: click, name: cc.x, expect: { showsOf: [{ name: p, shows: "A true" }] } }
    - { do: click, name: cc.x, expect: { showsOf: [{ name: p, shows: "A false" }] } }
    - { do: click, name: cc.x, expect: { showsOf: [{ name: p, shows: "A true" }] } }
expectedFailures:
    cells:
        ref: "#5909"
        reason: "a trigger naming what a case holds never fires, and the text isn't drawn as one to click"
        fails:
            - "after step 1 (click): Error: no click on the text: clickable is false"
```

```yaml case
principle: ACTIONS-1.1
name: a trigger naming a text in the single-case form fires, whether it is written before the conditional or after it
doenetML: |
    <boolean name="b">true</boolean><p name="p"><number name="n">0</number> <number name="m">0</number></p>
    <updateValue triggerWhenObjectsClicked="$cc.x" target="$n" newValue="$n+1"/>
    <p><conditionalContent name="cc" condition="$b"><text name="x">A</text></conditionalContent></p>
    <updateValue triggerWhenObjectsClicked="$cc.x" target="$m" newValue="$m+1"/>
expect: { showsOf: [{ name: p, shows: 0 0 }] }
steps:
    - { do: click, name: cc.x, expect: { showsOf: [{ name: p, shows: 1 1 }] } }
expectedFailures:
    cells:
        ref: "#5909"
        reason: "a trigger naming what a case holds never fires, and the text isn't drawn as one to click"
        fails:
            - "after step 1 (click): Error: no click on the text: clickable is false"
```

```yaml case
principle: ACTIONS-1.1
name: a trigger naming a point every case declares fires at a click on the one the graph draws, before and after the case changes
doenetML: |
    <booleanInput name="b"/>
    <graph name="g"><conditionalContent name="cc"><case condition="$b"><point name="x">(1,2)</point></case><else><point name="x">(3,4)</point></else></conditionalContent></graph>
    <p name="p"><number name="n">0</number></p><updateValue triggerWhenObjectsClicked="$cc.x" target="$n" newValue="$n+1"/>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: click, name: "g/point[1]", expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: click, name: "g/point[1]", expect: { showsOf: [{ name: p, shows: "2" }] } }
expectedFailures:
    cells:
        ref: "#5909"
        reason: "a trigger naming what a case holds never fires"
        fails:
            - "after step 1 (click): p shows"
            - "after step 2 (setBoolean): p shows"
            - "after step 3 (click): p shows"
```

```yaml case
principle: ACTIONS-1.1
name: a trigger naming a text every case declares, through an iteration, fires for the iteration named alone
doenetML: |
    <booleanInput name="b"/>
    <p><repeatForSequence name="r" from="1" to="2"><conditionalContent name="cc"><case condition="$b"><text name="x">B</text></case><else><text name="x">A</text></else></conditionalContent></repeatForSequence></p>
    <p name="p"><number name="n">0</number> <number name="m">0</number></p>
    <updateValue triggerWhenObjectsClicked="$r[1].cc.x" target="$n" newValue="$n+1"/><updateValue triggerWhenObjectsClicked="$r[2].cc.x" target="$m" newValue="$m+1"/>
expect: { showsOf: [{ name: p, shows: 0 0 }] }
steps:
    - { do: click, name: "r[2].cc.x", expect: { showsOf: [{ name: p, shows: 0 1 }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: 0 1 }] } }
    - { do: click, name: "r[2].cc.x", expect: { showsOf: [{ name: p, shows: 0 2 }] } }
    - { do: click, name: "r[1].cc.x", expect: { showsOf: [{ name: p, shows: 1 2 }] } }
expectedFailures:
    cells:
        ref: "#5909"
        reason: "a trigger naming what a case holds never fires, and the text isn't drawn as one to click"
        fails:
            - "after step 1 (click): Error: no click on the text: clickable is false"
```

```yaml case
name: an extend or a copy of a table, a figure or a section every option names is the one picked, not one holding it
doenetML: |
    <select name="a"><option><table name="t"><title>one</title><tabular><row><cell>1</cell></row></tabular></table></option><option><table name="t"><title>one</title><tabular><row><cell>1</cell></row></tabular></table></option></select><table name="c" extend="$a.t"/><table name="k" copy="$a.t"/>
    <select name="b"><option><figure name="f"><caption>two</caption></figure></option><option><figure name="f"><caption>two</caption></figure></option></select><figure name="g" extend="$b.f"/><figure name="z"/>
    <select name="d"><option><section name="s"><title>three</title><p>x</p></section></option><option><section name="s"><title>three</title><p>x</p></section></option></select><section name="u" extend="$d.s"/>
    <p name="q">$c.title, $k.title, $g.caption, $u.title, $z.figureEnumeration</p>
expect: { showsOf: [{ name: q, shows: "one, one, two, three, 6" }] }
expectedFailures:
    cells:
        ref: "#5918"
        reason: "each is put inside another one, which has no title or caption of its own, and takes two numbers"
        fails: ["after the load: q"]
```

```yaml case
principle: ACTIONS-1.1
name: a triggerWith naming an updateValue every case declares fires after the one shown acts
doenetML: |
    <booleanInput name="b"/><p name="p"><number name="k">0</number> <number name="n">0</number></p>
    <conditionalContent name="cc"><case condition="$b"><updateValue name="x" target="$k" newValue="7"/></case><else><updateValue name="x" target="$k" newValue="5"/></else></conditionalContent>
    <updateValue triggerWith="$cc.x" target="$n" newValue="$n+1"/>
expect: { showsOf: [{ name: p, shows: 0 0 }] }
steps:
    - { do: click, name: cc.x, expect: { showsOf: [{ name: p, shows: 5 1 }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: 5 1 }] } }
    - { do: click, name: cc.x, expect: { showsOf: [{ name: p, shows: 7 2 }] } }
expectedFailures:
    cells:
        ref: "#3840"
        reason: "an updateValue named in every case is refused"
        fails:
            - "unexpected error cells-unsupported at"
            - "after step 1 (click): p shows"
            - "after step 2 (setBoolean): p shows"
            - "after step 3 (click): p shows"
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
```

```yaml case
principle: LISTS-2.4
name: "a group of one math and a text differ"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math></group></case><else><text name="x">a</text></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true 1 ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
steps:
  - do: load
    doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math></group></case><else><text name="x">a</text></else></conditionalContent><text extend="$cc.x"/>
    expect:
      shows: "true 1 ＿ ⟦e0094⟧"
      diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886, #2674"
    reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
    fails:
      - 'after step 1 (load): shows'
      - 'after step 1 (load): no error at "$cc.x"'
      - 'after step 1 (load): unexpected error doenet-e0094 at "<text extend=\"$cc.x\"'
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
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math><math>2</math></group></case><else><group name="x"><math>1</math></group></else></conditionalContent><p>$cc.x</p><p>$cc.x[1]</p>
expect:
  shows: "true 1 2 ⟦e0094⟧ ⟦e0094⟧"
  diagnostics:
    - { level: error, marks: $cc.x, code: doenet-e0094 }
    - { level: error, marks: "$cc.x[1]", code: doenet-e0094 }
steps:
  - do: load
    doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math><math>2</math></group></case><else><group name="x"><math>1</math></group></else></conditionalContent><math extend="$cc.x"/>
    expect:
      shows: "true 1 2 ＿ ⟦e0094⟧"
      diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
  js:
    ref: "#3886, #2674"
    reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
    fails:
      - 'after step 1 (load): shows'
      - 'after step 1 (load): no error at "$cc.x"'
      - 'after step 1 (load): unexpected error doenet-e0094 at "<math extend=\"$cc.x\"'
```

```yaml case
name: "a group of several in one case and a repeat in another differ: the name and an index after it are the every-branch error, whatever is shown; with a repeat in both they work"
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math><math>2</math></group></case><else><repeat name="x" for="3 4" valueName="v"><math>$v</math></repeat></else></conditionalContent><p name="p1">$cc.x</p><p name="p2">$cc.x[2]</p>
expect:
    showsOf: [{ name: p1, shows: "⟦e0094⟧" }, { name: p2, shows: "⟦e0094⟧" }]
    diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
        - { level: error, marks: "$cc.x[2]", code: doenet-e0094 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p1, shows: "⟦e0094⟧" }, { name: p2, shows: "⟦e0094⟧" }]
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
              - { level: error, marks: "$cc.x[2]", code: doenet-e0094 }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf: [{ name: p1, shows: "⟦e0094⟧" }, { name: p2, shows: "⟦e0094⟧" }]
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
              - { level: error, marks: "$cc.x[2]", code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><repeat name="x" for="3 4" valueName="v"><math>$v</math></repeat></else></conditionalContent><p name="p1">$cc.x</p><p name="p2">$cc.x[2]</p>
      expect:
          showsOf: [{ name: p1, shows: "3, 4" }, { name: p2, shows: "4" }]
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p1, shows: "1, 2" }, { name: p2, shows: "2" }]
```

```yaml case
principle: LISTS-2.4
name: "a group of several in one case and a group made from an iteration holding one repeat in another differ: a group made from the name holds nothing, and an index after it is a blank, whatever is shown and however long the iteration"
doenetML: |
    <booleanInput name="b"/>
    <repeat name="r" for="1 2" valueName="v"><repeat for="7 8 9" valueName="w"><math>$w</math></repeat></repeat>
    <conditionalContent name="cc">
      <case condition="$b"><group name="x"><math>a</math><math>b</math></group></case>
      <else><group name="x" extend="$r[1]"/></else>
    </conditionalContent>
    <group name="g" extend="$cc.x"/>
    <p name="p">[$g[2]]</p>
expect:
    showsOf: [{ name: p, shows: "[＿]" }]
    diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: |
          <booleanInput name="b" />
          <mathInput name="n" prefill="2" />
          <repeat name="r" for="1 2" valueName="v"><repeatForSequence length="$n" valueName="w"><math>$w</math></repeatForSequence></repeat>
          <conditionalContent name="cc">
            <case condition="$b"><group name="x"><math>a</math><math>b</math><math>c</math></group></case>
            <else><group name="x" extend="$r[1]"/></else>
          </conditionalContent>
          <group name="g" extend="$cc.x"/>
          <p name="p">[$g[3]]</p>
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: typeMath
      name: n
      value: "3"
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#4709"
        reason: "no error: the index follows the branch shown, 8 or a blank with a warning (w0188)"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$cc.x"'
            - 'after step 1 (setBoolean): no error at "$cc.x"'
            - 'after step 1 (setBoolean): unexpected warning doenet-w0188 at "$g[2]"'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 2 (setBoolean): no error at "$cc.x"'
            - 'after step 2 (setBoolean): unexpected warning doenet-w0188 at "$g[2]"'
            - 'after step 3 (load): no error at "$cc.x"'
            - 'after step 4 (setBoolean): no error at "$cc.x"'
            - 'after step 4 (setBoolean): unexpected warning doenet-w0188 at "$g[3]"'
            - 'after step 5 (setBoolean): no error at "$cc.x"'
            - 'after step 5 (setBoolean): unexpected warning doenet-w0188 at "$g[3]"'
            - 'after step 6 (typeMath): p shows'
            - 'after step 6 (typeMath): no error at "$cc.x"'
            - 'after step 6 (typeMath): unexpected warning doenet-w0188 at "$g[3]"'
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
```

```yaml case
principle: LISTS-2.4
name: "a conditional whose cases each show a one-pick select of a math matches a one-pick select of a math"
doenetML: <boolean name="b">true</boolean><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="true"><select name="x"><option><math>1</math></option></select></case><else><select name="x"><option><math>2</math></option></select></else></conditionalContent></case><else><select name="x"><option><math>5</math></option></select></else></conditionalContent><p>$cc.x</p>
expect:
  shows: "true 1 1"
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
expect: { shows: "[true] [graph: point, point, point, point] (1, 1), (2, 1) para 1 para 2 para 1 para 2 para 2, 2 \\text{H}, \\text{H} \\text{H}, \\text{H} 2: H H", diagnostics: [{ level: info, marks: "$paras[2].text" }, { level: info, marks: "$atoms[2].symbol" }] }
steps:
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[false] [graph: point, point] (7, 7) para 3 para 3 ＿, 1 \\text{O} \\text{O} 1: O ＿"
expectedFailures:
    js:
        ref: "#1499"
        reason: "an index past the end, decided by a value, has no info"
        fails:
            - 'no info at "$paras[2].text"'
            - 'no info at "$atoms[2].symbol"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$paras[2].text"'
            - 'no info at "$atoms[2].symbol"'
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
expect: { shows: "[true] [false] \\text{H}, \\text{He} \\text{H}, \\text{He} 2: \\text{H}, \\text{He} ＿ 1: ＿", diagnostics: [{ level: info, marks: '<list name="l" extend="$cc.r"/>' }, { level: info, marks: '<list name="l2" extend="$cc2.z"/>' }] }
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
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<list name=\"l\" extend=\"$cc.r\"/>"'
            - 'no info at "<list name=\"l2\" extend=\"$cc2.z\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<list name=\"l\" extend=\"$cc.r\"/>"'
            - 'no info at "<list name=\"l2\" extend=\"$cc2.z\"/>"'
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
```

```yaml case
name: in a list, a name of different tags through an iteration or a copy, and a name a branch lacks are each one error at the reference
principle: DIAGNOSTICS-2.4
doenetML: |
    <booleanInput name="b"/>
    <repeat name="r" for="1" valueName="k"><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent></repeat>
    <section name="sec"><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">a</text></else></conditionalContent></section>
    <section name="sec2" copy="$sec"/>
    <conditionalContent name="c2"><case condition="$b"><math name="x">1</math></case><else><text>a</text></else></conditionalContent>
    <p><list>$r[1].cc.x</list>|<list extend="$r[1].cc.x"/>|<list>$sec2.cc.x</list>|<list extend="$sec2.cc.x"/>|<list>$c2.x</list></p>
expect:
    diagnostics:
        - { level: error, marks: "$r[1].cc.x", code: doenet-e0094 }
        - { level: error, marks: "$r[1].cc.x", code: doenet-e0094 }
        - { level: error, marks: $sec2.cc.x, code: doenet-e0094 }
        - { level: error, marks: $sec2.cc.x, code: doenet-e0094 }
        - { level: error, marks: $c2.x, code: doenet-e0093 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error on a list made from the reference is marked at the tag"
        fails:
            - 'after the load: no error at "$r[1].cc.x"'
            - 'after the load: no error at "$sec2.cc.x"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$r[1].cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$sec2.cc.x\"/>"'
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
```

```yaml case
name: a name every branch declares as a list gives the shown list's items to a function, and a list of circles is an error, with a blank there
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
    shows: "[false] 3, 4 5, 6 7 | 7 | 11 | ＿ ⟦⟧ | ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$cc2.z", quotes: ["$cc2.z"] }
        - { level: error, marks: "$cc2.z", quotes: ["$cc2.z"] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1, 2 5, 6 3 | 3 | 11 | ＿ ⟦⟧ | ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc2.z", quotes: ["$cc2.z"] }
              - { level: error, marks: "$cc2.z", quotes: ["$cc2.z"] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$cc2.z"'
            - 'unexpected warning doenet-w0203 at "$cc2.z"'
            - 'after step 1 (setBoolean): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$cc2.z"'
            - 'unexpected warning doenet-w0203 at "$cc2.z"'
            - 'after step 1 (setBoolean): shows'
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
```

```yaml case
principle: DIAGNOSTICS-2.6
name: a name a branch lacks is an error, bare and on a tag, whatever case is shown and after a reload
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text>hi</text></else></conditionalContent><p>$cc.x</p>
expect:
    shows: "[false] hi ⟦⟧"
    diagnostics:
        - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
    - do: reload
      expect:
          shows: "[true] 1 ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text>hi</text></else></conditionalContent><math extend="$cc.x"/>
      expect:
          shows: "[false] hi ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
    - do: reload
      expect:
          shows: "[true] 1 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 3 (load): shows'
            - 'after step 3 (load): no error at "$cc.x"'
            - 'after step 3 (load): unexpected error doenet-e0093 at "<math extend=\"$cc.x\"/>"'
            - 'after step 4 (setBoolean): shows'
            - 'after step 4 (setBoolean): no error at "$cc.x"'
            - 'after step 4 (setBoolean): unexpected error doenet-e0093 at "<math extend=\"$cc.x\"/>"'
            - 'after step 5 (reload): shows'
            - 'after step 5 (reload): no error at "$cc.x"'
            - 'after step 5 (reload): unexpected error doenet-e0093 at "<math extend=\"$cc.x\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.6
name: an index after a conditional whose case holds several is an error, bare and on a tag, decided at load
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent><p>$cc[1]</p>
expect:
    shows: "[false] 3 ⟦⟧"
    diagnostics:
        - { level: error, marks: "$cc[1]", quotes: ["$cc[1]"], code: doenet-e0095 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc[1]", quotes: ["$cc[1]"], code: doenet-e0095 }
    - do: reload
      expect:
          shows: "[true] 1 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc[1]", quotes: ["$cc[1]"], code: doenet-e0095 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent><math extend="$cc[1]"/>
      expect:
          shows: "[false] 3 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc[1]", quotes: ["$cc[1]"], code: doenet-e0095 }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 2 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc[1]", quotes: ["$cc[1]"], code: doenet-e0095 }
    - do: reload
      expect:
          shows: "[true] 1 2 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc[1]", quotes: ["$cc[1]"], code: doenet-e0095 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 3 (load): shows'
            - 'after step 3 (load): no error at "$cc[1]"'
            - 'after step 3 (load): unexpected error doenet-e0095 at "<math extend=\"$cc[1]\"/>"'
            - 'after step 4 (setBoolean): shows'
            - 'after step 4 (setBoolean): no error at "$cc[1]"'
            - 'after step 4 (setBoolean): unexpected error doenet-e0095 at "<math extend=\"$cc[1]\"/>"'
            - 'after step 5 (reload): shows'
            - 'after step 5 (reload): no error at "$cc[1]"'
            - 'after step 5 (reload): unexpected error doenet-e0095 at "<math extend=\"$cc[1]\"/>"'
```

```yaml case
name: an index after a conditional whose cases hold different types is an error, bare and on a tag
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><text>hi</text></else></conditionalContent><p>$cc[2]</p>
expect:
    shows: "[false] hi ⟦⟧"
    diagnostics:
        - { level: error, marks: "$cc[2]", quotes: ["$cc[2]", "<math>", "<text>"], code: doenet-e0095 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><text>hi</text></else></conditionalContent><math extend="$cc[2]"/>
      expect:
          shows: "[false] hi ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc[2]", quotes: ["$cc[2]", "<math>", "<text>"], code: doenet-e0095 }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] ( 1, 2 ) ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc[2]", quotes: ["$cc[2]", "<math>", "<text>"], code: doenet-e0095 }
    - do: reload
      expect:
          shows: "[true] ( 1, 2 ) ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc[2]", quotes: ["$cc[2]", "<math>", "<text>"], code: doenet-e0095 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$cc[2]" quoting ["$cc[2]","<math>","<text>"]'
            - 'after step 1 (load): unexpected error doenet-e0095 at "<math extend=\"$cc[2]\"/>"'
            - 'after step 2 (setBoolean): shows'
            - 'after step 2 (setBoolean): no error at "$cc[2]" quoting ["$cc[2]","<math>","<text>"]'
            - 'after step 2 (setBoolean): unexpected error doenet-e0095 at "<math extend=\"$cc[2]\"/>"'
            - 'after step 3 (reload): shows'
            - 'after step 3 (reload): no error at "$cc[2]" quoting ["$cc[2]","<math>","<text>"]'
            - 'after step 3 (reload): unexpected error doenet-e0095 at "<math extend=\"$cc[2]\"/>"'
```

```yaml case
principle: CHOICES-1.8
name: an index after a one-pick select an option of which holds several is an error in every variant
variants:
    - 1
    - 2
    - 3
    - 4
doenetML: <select name="s"><option><math>(1,2)</math></option><option><math>3</math><math>4</math></option></select><p>$s[1]</p>
expect:
    shows: "«a» ⟦e0095⟧"
    diagnostics:
        - { level: error, marks: "$s[1]", quotes: ["$s[1]"], code: doenet-e0095 }
```

```yaml case
name: an index after a conditional named in each option, case or iteration is decided from all of them
doenetML: |
    <booleanInput name="b"/>
    <select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></option></select>
    <select name="s2" numToSelect="2"><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></option></select>
    <conditionalContent name="outer"><case condition="true"><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></case><else><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></else></conditionalContent>
    <repeat name="r" for="1 2"><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></repeat>
    <select name="t"><option><conditionalContent name="cc"><case condition="$b"><math>1</math></case><else><math>2</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><text>a</text></case><else><text>b</text></else></conditionalContent></option></select>
    <p>$s.cc[1]</p><p>$s2[2].cc[1]</p><p>$outer.cc[1]</p><p>$r[1].cc[1]</p><p>$t.cc[1]</p>
expect:
    shows: "[false] 3 3, 3 3 3, 3 «a» ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$s.cc[1]", quotes: ["$s.cc[1]"], code: doenet-e0095 }
        - { level: error, marks: "$s2[2].cc[1]", quotes: ["$s2[2].cc[1]"], code: doenet-e0095 }
        - { level: error, marks: "$outer.cc[1]", quotes: ["$outer.cc[1]"], code: doenet-e0095 }
        - { level: error, marks: "$r[1].cc[1]", quotes: ["$r[1].cc[1]"], code: doenet-e0095 }
        - { level: error, marks: "$t.cc[1]", quotes: ["$t.cc[1]", "<math>", "<text>"], code: doenet-e0095 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math></else></conditionalContent></option></select><math extend="$s.cc[1]"/>
      expect:
          shows: "[false] 3 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$s.cc[1]", quotes: ["$s.cc[1]"], code: doenet-e0095 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$s.cc[1]"'
            - 'after step 1 (load): unexpected error doenet-e0095 at "<math extend=\"$s.cc[1]\"/>"'
```

```yaml case
name: an index after a conditional named in an option copied into each option is decided from it
doenetML: <booleanInput name="b"/><setup><option name="o"><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>(3,4)</math></else></conditionalContent></option></setup><select name="s"><option copy="$o"/><option copy="$o"/></select><p>$s.cc[1]</p>
expect:
    shows: "[false] ( 3, 4 ) ⟦e0095⟧"
    diagnostics:
        - { level: error, marks: "$s.cc[1]", code: doenet-e0095 }
```

```yaml case
name: an index after a conditional named through another one-shown thing is decided from each of their branches
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="outer"><case condition="$b"><select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>(3,4)</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option></select></case><else><select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option></select></else></conditionalContent>
    <module name="m"><select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>(3,4)</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option></select></module>
    <module name="m2" extend="$m"/>
    <repeat name="r" for="1 2"><select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>(3,4)</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option></select></repeat>
    <select name="t" numToSelect="2"><option><select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>(3,4)</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option></select></option><option><select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option></select></option></select>
    <conditionalContent name="outer2"><case condition="$b"><select><option><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>(3,4)</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option></select></case><else><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></else></conditionalContent>
    <conditionalContent name="ok"><case condition="$b"><select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option></select></case><else><select name="s"><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option><option><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent></option></select></else></conditionalContent>
    <p>$outer.s.cc[1]</p><p>$m2.s.cc[1]</p><p>$r[1].s.cc[1]</p><p>$t[2].s.cc[1]</p><p>$outer2.cc[1]</p><p>|$ok.s.cc[1]|</p><p>|<math extend="$ok.s.cc[1]"/>|</p>
expect:
    shows: "[false] ( 3, 4 ) ( 3, 4 ) ( 3, 4 ) ( 3, 4 ), ( 3, 4 ) ( 3, 4 ), ( 3, 4 ) ( 3, 4 ) ( 3, 4 ) ⟦e0095⟧ ⟦e0095⟧ ⟦e0095⟧ ⟦e0095⟧ ⟦e0095⟧ | 3 | | 3 |"
    diagnostics:
        - { level: error, marks: "$outer.s.cc[1]", code: doenet-e0095 }
        - { level: error, marks: "$m2.s.cc[1]", code: doenet-e0095 }
        - { level: error, marks: "$r[1].s.cc[1]", code: doenet-e0095 }
        - { level: error, marks: "$t[2].s.cc[1]", code: doenet-e0095 }
        - { level: error, marks: "$outer2.cc[1]", code: doenet-e0095 }
```

```yaml case
name: an index after a conditional whose else is written with copy is decided at load
doenetML: <conditionalContent name="c0"><case condition="false"><math>1</math></case><else name="e"><math>1</math><math>2</math></else></conditionalContent><conditionalContent name="c1"><case condition="false"><math>1</math></case><else name="e2"><math>(5,6)</math></else></conditionalContent><conditionalContent name="cc"><case condition="false"><math>3</math></case><else copy="$e"/></conditionalContent><conditionalContent name="cc2"><case condition="false"><math>3</math></case><else copy="$e2"/></conditionalContent><p>$cc[1]</p><p>|$cc2[1]|</p><p>|<math extend="$cc2[1]"/>|</p>
expect:
    shows: "1 2 ( 5, 6 ) 1 2 ( 5, 6 ) ⟦e0095⟧ | 5 | | 5 |"
    diagnostics:
        - { level: error, marks: "$cc[1]", quotes: ["$cc[1]", "<else>"], code: doenet-e0095 }
```

```yaml case
principle: NAMES-1.7
name: a case or option that copies one it is in is a cycle, an error, and the rest loads
doenetML: <conditionalContent name="outer"><case name="k" condition="true"><conditionalContent><case condition="true"><conditionalContent name="cc"><case condition="true"><math>1</math></case></conditionalContent></case><case copy="$k"/></conditionalContent></case></conditionalContent><p>$outer.cc[1]</p>
expect:
    shows: "⟦e0005⟧ ＿"
    diagnostics:
        - { level: error, marks: $k, code: doenet-e0005 }
steps:
    - do: load
      doenetML: <select name="outer"><option name="k"><select><option><conditionalContent name="cc"><case condition="true"><math>1</math></case></conditionalContent></option><option copy="$k"/></select></option></select><p>$outer.cc[1]</p>
      expect:
          shows: "⟦e0005⟧ ＿"
          diagnostics:
              - { level: error, marks: $k, code: doenet-e0005 }
    - do: load
      doenetML: <conditionalContent name="outer"><case condition="false"><math>1</math></case><else name="e"><math>3</math><conditionalContent><case condition="false"><math>4</math></case><else copy="$e"/></conditionalContent></else></conditionalContent><math extend="$outer"/>
      expect:
          shows: "3 ⟦e0005⟧ 3"
          diagnostics:
              - { level: error, marks: $e, code: doenet-e0005 }
    - do: load
      doenetML: <select name="outer"><option name="k"><math>1</math><select><option><math>2</math></option><option copy="$k"/></select></option><option><math>5</math></option></select><math extend="$outer"/>
      expect:
          shows: "5 5"
          diagnostics:
              - { level: error, marks: $k, code: doenet-e0005 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the cycle is marked at the copying tag, not at the reference in its copy attribute"
        fails:
            - 'after the load: no error at "$k"'
            - 'after the load: unexpected error doenet-e0005 at "<case copy=\"$k\"/>"'
            - 'after step 1 (load): no error at "$k"'
            - 'after step 1 (load): unexpected error doenet-e0005 at "<option copy=\"$k\"/>"'
            - 'after step 2 (load): no error at "$e"'
            - 'after step 2 (load): unexpected error doenet-e0005 at "<else copy=\"$e\"/>"'
            - 'after step 3 (load): no error at "$k"'
            - 'after step 3 (load): unexpected error doenet-e0005 at "<option copy=\"$k\"/>"'
    cells:
        ref: "#3894"
        reason: "a branch that copies the one it is in is an error, but the whole choice is drawn as error boxes, and an index after $outer.cc or an extend of $outer reads none of it"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-w0104 at "$outer.cc[1]"'
            - 'after step 1 (load): shows'
            - 'after step 1 (load): unexpected error doenet-w0104 at "$outer.cc[1]"'
            - 'after step 2 (load): shows'
            - 'after step 2 (load): unexpected error doenet-e0065 at "<math extend=\"$outer\"/>"'
            - 'after step 3 (load): shows'
            - 'after step 3 (load): unexpected error cells-unsupported at "<math extend=\"$outer\"/>"'
```

```yaml case
principle: CHOICES-1.8
name: a name inside cases of one type, and an index into one type, work
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">(1,2)</math></case><else><math name="x">(3,4)</math></else></conditionalContent><p>$cc.x $cc[1]</p>
expect: { shows: "[false] ( 3, 4 ) ( 3, 4 ) 3" }
```

```yaml case
principle:
    - DIAGNOSTICS-2.5
    - NAMES-1.3
name: a reference through a selection inside a selection, each in a section, loads
doenetML: <select name="s2"><option><section name="s1"><select name="s"><option><section name="s0"><p>a</p><group name="cc"><math>x</math></group></section></option></select></section></option></select><p>|$s2.s1.cc|</p><p>|$s2.s1.s.s0.cc|</p>
expect: { shows: "a x | x | | x |" }
steps:
    - do: load
      doenetML: <select name="s2"><option><section name="s1"><select name="s"><option><section name="s0"><p>a</p><conditionalContent name="cc"><case condition="true"><math>x</math></case></conditionalContent></section></option></select></section></option></select><p>|$s2.s1.cc|</p><p>|$s2.s1.s.s0.cc|</p>
      expect: { shows: "a x | x | | x |" }
    - do: load
      doenetML: <select name="s2"><option><section name="s1"><select name="s"><option><section name="s0"><p>a</p><group name="cc"><math>x</math></group></section></option></select></section></option></select><p>|$s2.s1.cc[2]|</p><p>|$s2.s1.s.s0.cc[2]|</p>
      expect:
          shows: "a x | ⟦⟧ | | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: "$s2.s1.cc[2]" }
              - { level: error, marks: "$s2.s1.s.s0.cc[2]" }
    - do: load
      doenetML: <select name="s2"><option><section name="s1"><select name="s"><option><section name="s0"><p>a</p><conditionalContent name="cc"><case condition="true"><math>x</math></case></conditionalContent></section></option></select></section></option></select><p>|$s2.s1.cc[2]|</p><p>|$s2.s1.s.s0.cc[2]|</p>
      expect:
          shows: "a x | ⟦⟧ | | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: "$s2.s1.cc[2]" }
              - { level: error, marks: "$s2.s1.s.s0.cc[2]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an index past the one math is an info (w0100) and a blank, not an error"
        fails:
            - 'after step 2 (load): shows'
            - 'after step 2 (load): no error at "$s2.s1.cc[2]"'
            - 'after step 2 (load): no error at "$s2.s1.s.s0.cc[2]"'
            - 'after step 2 (load): unexpected info doenet-w0100 at "$s2.s1.cc[2]"'
            - 'after step 2 (load): unexpected info doenet-w0100 at "$s2.s1.s.s0.cc[2]"'
            - 'after step 3 (load): shows'
            - 'after step 3 (load): no error at "$s2.s1.cc[2]"'
            - 'after step 3 (load): no error at "$s2.s1.s.s0.cc[2]"'
            - 'after step 3 (load): unexpected info doenet-w0100 at "$s2.s1.cc[2]"'
            - 'after step 3 (load): unexpected info doenet-w0100 at "$s2.s1.s.s0.cc[2]"'
```

```yaml case
principle: REFERENCES-1.9
name: a repeat of maths and a select of several maths named alike are read alike, through a reload
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select></else></conditionalContent><p>$cc.x</p><p>$cc.x[2]</p><p><list name="ml" extend="$cc.x"/></p><math extend="$cc.x[2]"/><repeat name="r" extend="$cc.x"/>
expect:
    shows: "[false] 3, 3 3, 3 3 3, 3 3 ⟦e0071⟧"
    diagnostics:
        - { level: error, marks: <repeat name="r" extend="$cc.x"/>, code: doenet-e0071 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1, 2 1, 2 2 1, 2 2 ⟦e0071⟧"
          diagnostics:
              - { level: error, marks: <repeat name="r" extend="$cc.x"/>, code: doenet-e0071 }
    - do: reload
      expect:
          shows: "[true] 1, 2 1, 2 2 1, 2 2 ⟦e0071⟧"
          diagnostics:
              - { level: error, marks: <repeat name="r" extend="$cc.x"/>, code: doenet-e0071 }
```

```yaml case
name: a repeat of maths and a select of several texts differ
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select></else></conditionalContent><p>$cc.x</p>
expect:
    shows: "[false] «a», «b» ⟦e0094⟧"
    diagnostics:
        - { level: error, marks: $cc.x, quotes: ["$cc.x", "<math>", "<text>"], code: doenet-e0094 }
```

```yaml case
name: collections of one tag and different item types differ, while numItems works
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><repeat name="x" for="1 2" valueName="v"><text>t$v</text></repeat></else></conditionalContent><p>$cc.x</p><p>$cc.x[1]</p><p>$cc.x.numItems</p>
expect:
    shows: "[false] t1, t2 ⟦e0094⟧ ⟦e0094⟧ 2"
    diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
        - { level: error, marks: "$cc.x[1]", code: doenet-e0094 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1, 2 ⟦e0094⟧ ⟦e0094⟧ 2"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
              - { level: error, marks: "$cc.x[1]", code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><select name="x" numToSelect="2"><option><math>a</math></option><option><math>b</math></option></select></case><else><select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select></else></conditionalContent><p>$cc.x</p><p>$cc.x[1]</p><p>$cc.x.numItems</p>
      expect:
          shows: "[false] «a», «b» ⟦e0094⟧ ⟦e0094⟧ 2"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
              - { level: error, marks: "$cc.x[1]", code: doenet-e0094 }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] «c», «d» ⟦e0094⟧ ⟦e0094⟧ 2"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
              - { level: error, marks: "$cc.x[1]", code: doenet-e0094 }
```

```yaml case
principle: DIAGNOSTICS-2.7
name: of collections of different item types, a property of an item differs, and one the collection lacks is an error
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><repeat name="x" for="1 2" valueName="v"><text>t$v</text></repeat></else></conditionalContent><p>$cc.x[1].value</p><p>$cc.x.numItems</p>
expect:
    shows: "[false] t1, t2 ⟦⟧ 2"
    diagnostics:
        - { level: error, marks: "$cc.x[1].value", quotes: ["$cc.x[1].value", "<math>", "<text>"], code: doenet-e0094 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select></else></conditionalContent><p>$cc.x[1].value</p><p>$cc.x.numItems</p>
      expect:
          shows: "[false] «a», «b» ⟦⟧ 2"
          diagnostics:
              - { level: error, marks: "$cc.x[1].value", quotes: ["$cc.x[1].value", "<math>", "<text>"], code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><repeat name="x" for="1 2" valueName="v"><text>t$v</text></repeat></else></conditionalContent><math extend="$cc.x[1].value"/><p>$cc.x.value</p>
      expect:
          shows: "[false] t1, t2 ＿ ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc.x[1].value", quotes: ["$cc.x[1].value", "<math>", "<text>"], code: doenet-e0094 }
              - { level: error, marks: $cc.x.value, quotes: ["$cc.x.value"] }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></case><else><select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select></else></conditionalContent><math extend="$cc.x[1].value"/><p>$cc.x.value</p>
      expect:
          shows: "[false] «c», «d» ＿ ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$cc.x[1].value", quotes: ["$cc.x[1].value", "<math>", "<text>"], code: doenet-e0094 }
              - { level: error, marks: $cc.x.value, quotes: ["$cc.x.value"] }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error on the tag is marked at the tag, and $cc.x.value is a warning (w0200) and a blank, not an error"
        fails:
            - 'after step 2 (load): shows'
            - 'after step 2 (load): no error at "$cc.x[1].value"'
            - 'after step 2 (load): no error at "$cc.x.value"'
            - 'after step 2 (load): unexpected warning doenet-w0200 at "$cc.x.value"'
            - 'after step 2 (load): unexpected error doenet-e0094 at "<math extend=\"$cc.x[1].value\"/>"'
            - 'after step 3 (load): shows'
            - 'after step 3 (load): no error at "$cc.x[1].value"'
            - 'after step 3 (load): no error at "$cc.x.value"'
            - 'after step 3 (load): unexpected warning doenet-w0200 at "$cc.x.value"'
            - 'after step 3 (load): unexpected error doenet-e0094 at "<math extend=\"$cc.x[1].value\"/>"'
```

```yaml case
name: a property only some branches' tags have is an error, though numItems works
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><number>$v</number></repeat></case><else><selectFromSequence name="x" from="3" to="4" numToSelect="2"/></else></conditionalContent><p>$cc.x.numItems</p><p>$cc.x.displayDigits</p>
expect:
    shows: "[false] «a», «b»2 ⟦e0093⟧"
    diagnostics:
        - { level: error, marks: $cc.x.displayDigits, quotes: ["$cc.x.displayDigits", "<repeat>"], code: doenet-e0093 }
```

```yaml case
name: a graph every option names is drawn by its name
doenetML: |
    <select name="s" hide>
      <option><graph name="g"><shortDescription>one point</shortDescription><point>(1,2)</point></graph></option>
      <option><graph name="g"><shortDescription>one point</shortDescription><point>(3,4)</point></graph></option>
    </select>
    <div name="d">$s.g</div>
expect:
    showsOf: [{ name: d, shows: "[graph: point]" }]
expectedFailures:
    cells:
        ref: "#5627"
        reason: "a graph in an option can't be named"
        fails:
            - "after the load: d shows"
            - 'after the load: unexpected error cells-unsupported at "$s.g"'
```

```yaml case
name: a graph every option names is drawn by the pick and its name
doenetML: |
    <select name="s" numToSelect="2">
      <option><graph name="g"><shortDescription>one point</shortDescription><point>(1,2)</point></graph></option>
      <option><graph name="g"><shortDescription>one point</shortDescription><point>(3,4)</point></graph></option>
    </select>
    <div name="d">$s[1].g</div>
expect:
    showsOf: [{ name: d, shows: "[graph: point]" }]
expectedFailures:
    cells:
        ref: "#5627"
        reason: "a graph in an option can't be named"
        fails:
            - "after the load: d shows"
            - 'after the load: unexpected error cells-unsupported at "$s[1].g"'
```

```yaml case
name: a span every option names shows its words
doenetML: |
    <select name="t" hide><option><span name="o">hello</span></option><option><span name="o">hello</span></option></select>
    <p name="p">$t.o</p>
expect:
    showsOf: [{ name: p, shows: "hello" }]
expectedFailures:
    cells:
        ref: "#5627"
        reason: "a span in an option can't be named"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "$t.o"'
```

```yaml case
name: an extend of a span every option of a hidden select names shows its words
principle: INHERITANCE-2.4
doenetML: |
    <select name="t" hide><option><span name="o">hello</span></option><option><span name="o">hello</span></option></select>
    <p name="p"><span extend="$t.o"/></p>
expect:
    showsOf: [{ name: p, shows: "hello" }]
expectedFailures:
    cells:
        ref: "#5627"
        reason: "nothing is shown"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a paragraph every option names shows its words
doenetML: |
    <select><option><p name="q">hello</p></option><option><p name="q">hello</p></option></select>
    <div name="d">$q</div>
expect:
    showsOf: [{ name: d, shows: "hello" }]
expectedFailures:
    cells:
        ref: "#5627"
        reason: "a paragraph or a div in an option can't be named"
        fails:
            - "after the load: d shows"
            - 'after the load: unexpected error cells-unsupported at "$q"'
```

```yaml case
name: a div every option names shows its words
doenetML: |
    <select><option><div name="q">hello</div></option><option><div name="q">hello</div></option></select>
    <div name="d">$q</div>
expect:
    showsOf: [{ name: d, shows: "hello" }]
expectedFailures:
    cells:
        ref: "#5627"
        reason: "a paragraph or a div in an option can't be named"
        fails:
            - "after the load: d shows"
            - 'after the load: unexpected error cells-unsupported at "$q"'
```

```yaml case
name: a table every option names is drawn by its name
doenetML: |
    <select name="s">
      <option><table name="t"><tabular><row><cell>a</cell></row></tabular></table></option>
      <option><table name="t"><tabular><row><cell>a</cell></row></tabular></table></option>
    </select>
    <div name="d">$s.t</div>
expect:
    showsOf: [{ name: d, shows: "a" }]
expectedFailures:
    cells:
        ref: "#5627"
        reason: "a table in an option can't be named"
        fails:
            - "after the load: d shows"
            - 'after the load: unexpected error cells-unsupported at "$s.t"'
```

```yaml case
name: a name of different types is an error through an iteration and through a copy, bare and on a tag
doenetML: <booleanInput name="b"/><repeat name="outer" for="1" valueName="v"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><text name="r">t</text></else></conditionalContent></repeat><p>$outer[1].cc.r</p>
expect:
    shows: "[false] t ⟦⟧"
    diagnostics:
        - { level: error, marks: "$outer[1].cc.r", code: doenet-e0094 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 ⟦⟧"
          diagnostics:
              - { level: error, marks: "$outer[1].cc.r", code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><section name="sec"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><text name="r">t</text></else></conditionalContent></section><section name="sec2" copy="$sec"/><p>$sec2.cc.r</p>
      expect:
          shows: "[false] t t ⟦⟧"
          diagnostics:
              - { level: error, marks: $sec2.cc.r, code: doenet-e0094 }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 1 ⟦⟧"
          diagnostics:
              - { level: error, marks: $sec2.cc.r, code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><repeat name="outer" for="1" valueName="v"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><text name="r">t</text></else></conditionalContent></repeat><p><math extend="$outer[1].cc.r"/></p>
      expect:
          shows: "[false] t ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$outer[1].cc.r", code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><section name="sec"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><text name="r">t</text></else></conditionalContent></section><section name="sec2" copy="$sec"/><p><math extend="$sec2.cc.r"/></p>
      expect:
          shows: "[false] t t ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $sec2.cc.r, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 4 (load): shows'
            - 'after step 4 (load): no error at "$outer[1].cc.r"'
            - 'after step 4 (load): unexpected error doenet-e0094 at "<math extend=\"$outer[1].cc.r\"/>"'
            - 'after step 5 (load): shows'
            - 'after step 5 (load): no error at "$sec2.cc.r"'
            - 'after step 5 (load): unexpected error doenet-e0094 at "<math extend=\"$sec2.cc.r\"/>"'
```

```yaml case
name: a name a branch lacks is an error through an iteration and through a copy, on a tag too
doenetML: <booleanInput name="b"/><repeat name="outer" for="1" valueName="v"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><math name="q">2</math></else></conditionalContent></repeat><p>$outer[1].cc.r</p>
expect:
    shows: "[false] 2 ⟦⟧"
    diagnostics:
        - { level: error, marks: "$outer[1].cc.r", code: doenet-e0093 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><section name="sec"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><math name="q">2</math></else></conditionalContent></section><section name="sec2" copy="$sec"/><p>$sec2.cc.r</p>
      expect:
          shows: "[false] 2 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: $sec2.cc.r, code: doenet-e0093 }
    - do: load
      doenetML: <booleanInput name="b"/><repeat name="outer" for="1" valueName="v"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><math name="q">2</math></else></conditionalContent></repeat><p><math extend="$outer[1].cc.r"/></p>
      expect:
          shows: "[false] 2 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$outer[1].cc.r", code: doenet-e0093 }
    - do: load
      doenetML: <booleanInput name="b"/><section name="sec"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><math name="q">2</math></else></conditionalContent></section><section name="sec2" copy="$sec"/><p><math extend="$sec2.cc.r"/></p>
      expect:
          shows: "[false] 2 2 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $sec2.cc.r, code: doenet-e0093 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 2 (load): shows'
            - 'after step 2 (load): no error at "$outer[1].cc.r"'
            - 'after step 2 (load): unexpected error doenet-e0093 at "<math extend=\"$outer[1].cc.r\"/>"'
            - 'after step 3 (load): shows'
            - 'after step 3 (load): no error at "$sec2.cc.r"'
            - 'after step 3 (load): unexpected error doenet-e0093 at "<math extend=\"$sec2.cc.r\"/>"'
```

```yaml case
name: a name every case declares with one type is visible through an iteration and through a copy, bare and on a tag
doenetML: <booleanInput name="b"/><repeat name="outer" for="1" valueName="v"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><math name="r">2</math></else></conditionalContent></repeat><p>$outer[1].cc.r</p><p><math extend="$outer[1].cc.r"/></p>
expect: { shows: "[false] 2 2 2" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 1 1" }
    - do: load
      doenetML: <booleanInput name="b"/><section name="sec"><conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else><math name="r">2</math></else></conditionalContent></section><section name="sec2" copy="$sec"/><p>$sec2.cc.r</p><p><math extend="$sec2.cc.r"/></p>
      expect: { shows: "[false] 2 2 2 2" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 1 1 1" }
```

```yaml case
name: a name some option of a one-pick select lacks is an error through an iteration, bare and on a tag
doenetML: <repeat name="outer" for="1" valueName="v"><select name="s"><option><math name="r">1</math></option><option><math name="q">2</math></option></select></repeat><p>$outer[1].s.r</p>
expect:
    shows: "«a» ⟦⟧"
    diagnostics:
        - { level: error, marks: "$outer[1].s.r", code: doenet-e0093 }
steps:
    - do: load
      doenetML: <repeat name="outer" for="1" valueName="v"><select name="s"><option><math name="r">1</math></option><option><math name="q">2</math></option></select></repeat><p><math extend="$outer[1].s.r"/></p>
      expect:
          shows: "«b» ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$outer[1].s.r", code: doenet-e0093 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$outer[1].s.r"'
            - 'after step 1 (load): unexpected error doenet-e0093 at "<math extend=\"$outer[1].s.r\"/>"'
```

```yaml case
name: a name every case declares follows the case both ways, in a math too
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>[$x][$cc.x][<math>$x+1</math>]</p>
expect: { shows: "[false] 2 [2] [2] [2 + 1]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [1 + 1]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] 2 [2] [2] [2 + 1]" }
```

```yaml case
name: a property after a name every case declares follows the case
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><point name="P">(1,2)</point></case><else><point name="P">(3,4)</point></else></conditionalContent><p>[$P.x][$P.y]</p>
expect: { shows: "[false] ( 3, 4 ) [3] [4]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] ( 1, 2 ) [1] [2]" }
```

```yaml case
name: a case's own name is found from inside it
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math><p>[$x]</p></case><else><math name="x">2</math><p>[$x]</p></else></conditionalContent>
expect: { shows: "[false] 2 [2]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1]" }
```

```yaml case
name: with no else, the name and the name through the conditional are blanks while no case is shown, both ways
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case></conditionalContent><p>[$x][$cc.x]</p>
expect: { shows: "[false] [＿] [＿]", diagnostics: [{ level: info, marks: '$x' }, { level: info, marks: '$cc.x' }] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [＿] [＿]" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$x"'
            - 'no info at "$cc.x"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$x"'
            - 'no info at "$cc.x"'
```

```yaml case
principle: NAMES-1.2
name: a name beside the conditional makes the bare name ambiguous, and the name through the conditional still works
doenetML: <booleanInput name="b"/><math name="x">9</math><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>[$x][$cc.x]</p>
expect:
    shows: "[false] 9 2 [⟦e0105⟧] [2]"
    diagnostics:
        - { level: error, marks: $x, quotes: ["$x"], code: doenet-e0105 }
```

```yaml case
name: a name of different types is an error, bare and through the conditional, whatever case is shown
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent><p>[$x][$cc.x]</p>
expect:
    shows: "[false] t [⟦e0094⟧] [⟦e0094⟧]"
    diagnostics:
        - { level: error, marks: $x, quotes: ["$x", "<math>", "<text>"], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: ["$cc.x", "<math>", "<text>"], code: doenet-e0094 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 [⟦e0094⟧] [⟦e0094⟧]"
          diagnostics:
              - { level: error, marks: $x, quotes: ["$x", "<math>", "<text>"], code: doenet-e0094 }
              - { level: error, marks: $cc.x, quotes: ["$cc.x", "<math>", "<text>"], code: doenet-e0094 }
```

```yaml case
name: a name the else lacks is an error, bare and through the conditional, whatever case is shown
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="y">2</math></else></conditionalContent><p>[$x][$cc.x]</p>
expect:
    shows: "[false] 2 [⟦e0093⟧] [⟦e0093⟧]"
    diagnostics:
        - { level: error, marks: $x, quotes: ["$x", "<else>"], code: doenet-e0093 }
        - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 [⟦e0093⟧] [⟦e0093⟧]"
          diagnostics:
              - { level: error, marks: $x, quotes: ["$x", "<else>"], code: doenet-e0093 }
              - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
```

```yaml case
principle: DIAGNOSTICS-2.3
name: a name a middle case lacks is an error that names the conditional by its tag
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><case condition="true"><math name="y">1</math></case><else><math name="x">2</math></else></conditionalContent><p>[$x]</p>
expect:
    shows: "[false] 1 [⟦e0093⟧]"
    diagnostics:
        - { level: error, marks: $x, quotes: ["$x", "<conditionalContent>"], code: doenet-e0093 }
```

```yaml case
name: on a tag, a name of different types is an error at the reference, bare and through the conditional
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent><p><math extend="$cc.x"/><math extend="$x"/></p>
expect:
    shows: "[false] t ＿ ⟦⟧ ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
        - { level: error, marks: $x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$cc.x"'
            - 'after the load: no error at "$x"'
            - 'after the load: unexpected error doenet-e0094 at "<math extend=\"$cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<math extend=\"$x\"/>"'
```

```yaml case
name: on a tag, a name the else lacks is an error at the reference
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="y">2</math></else></conditionalContent><p><math extend="$cc.x"/></p>
expect:
    shows: "[false] 2 ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$cc.x"'
            - 'after the load: unexpected error doenet-e0093 at "<math extend=\"$cc.x\"/>"'
```

```yaml case
principle: REFERENCES-1.1
name: on a tag, with no else, a name is a blank while no case is shown
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case></conditionalContent><p><math extend="$cc.x"/><math extend="$x"/></p>
expect: { shows: "[false] ＿ ＿", diagnostics: [{ level: info, marks: '<math extend="$cc.x"/>' }, { level: info, marks: '<math extend="$x"/>' }] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 1 1" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<math extend=\"$cc.x\"/>"'
            - 'no info at "<math extend=\"$x\"/>"'
```

```yaml case
principle: REFERENCES-1.1
name: on a tag, with no else, a name is missing while no case is shown and made again each time one is, in a select in the case too
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><number name="x">1</number></case></conditionalContent><p>[<number extend="$x"/>][<number extend="$cc.x"/>][<math extend="$x"/>][$x]</p>
expect: { shows: "[false] [＿] [＿] [＿] [＿]", diagnostics: [{ level: info, marks: '<number extend="$x"/>' }, { level: info, marks: '<number extend="$cc.x"/>' }, { level: info, marks: '<math extend="$x"/>' }, { level: info, marks: '$x' }] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [1] [1]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [＿] [＿] [＿] [＿]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [1] [1]" }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><select name="s"><option><number name="x">1</number></option><option><number name="x">1</number></option></select></case></conditionalContent><p>[<number extend="$s.x"/>][<number extend="$x"/>][$s.x]</p>
      expect: { shows: "[false] [＿] [＿] [＿]", diagnostics: [{ level: info, marks: '<number extend="$s.x"/>' }, { level: info, marks: '<number extend="$x"/>' }] }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [1]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [＿] [＿] [＿]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [1]" }
expectedFailures:
    js:
        ref: "#3210, #3949"
        reason: "a <number> made from a name not there shows NaN, not a blank; an info comes and goes with the value, instead of being there from the load"
        fails:
            - "after the load: shows"
            - "after step 2 (setBoolean): shows"
            - "after step 4 (load): shows"
            - "after step 6 (setBoolean): shows"
            - 'no info at "<number extend=\"$x\"/>"'
            - 'after the load: no info at "<number extend=\"$cc.x\"/>"'
            - 'after step 1 (setBoolean): no info at "<number extend=\"$cc.x\"/>"'
            - 'after step 2 (setBoolean): no info at "<number extend=\"$cc.x\"/>"'
            - 'after step 3 (setBoolean): no info at "<number extend=\"$cc.x\"/>"'
            - 'after the load: no info at "<math extend=\"$x\"/>"'
            - 'after step 1 (setBoolean): no info at "<math extend=\"$x\"/>"'
            - 'after step 2 (setBoolean): no info at "<math extend=\"$x\"/>"'
            - 'after step 3 (setBoolean): no info at "<math extend=\"$x\"/>"'
            - 'after the load: no info at "$x"'
            - 'after step 1 (setBoolean): no info at "$x"'
            - 'after step 2 (setBoolean): no info at "$x"'
            - 'after step 3 (setBoolean): no info at "$x"'
            - 'after step 4 (load): no info at "<number extend=\"$s.x\"/>"'
            - 'after step 5 (setBoolean): no info at "<number extend=\"$s.x\"/>"'
            - 'after step 6 (setBoolean): no info at "<number extend=\"$s.x\"/>"'
            - 'after step 7 (setBoolean): no info at "<number extend=\"$s.x\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$x"'
            - 'after step 1 (setBoolean): no info at "$x"'
            - 'after step 2 (setBoolean): no info at "$x"'
            - 'after step 3 (setBoolean): no info at "$x"'
```

```yaml case
principle: COPIES-1.1
name: on a tag, a name every case declares follows the case both ways, and a copy keeps what it was made from
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><number name="x">1</number></case><else><number name="x">2</number></else></conditionalContent><p>[<number extend="$x"/>][<number extend="$cc.x"/>][<number copy="$x"/>]</p>
expect: { shows: "[false] 2 [2] [2] [2]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [2]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] 2 [2] [2] [2]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [2]" }
```

```yaml case
principle: REFERENCES-2.2
name: on a tag of a related type, a name every case declares is made from the case shown
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p><math extend="$x"/>, <number extend="$cc.x"/></p>
expect: { shows: "[false] 2 2, 2" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 1, 1" }
```

```yaml case
principle: REFERENCES-2.2
name: on a group tag, a name of different types is an error, in a conditional and in a one-pick select
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent><p>[<group extend="$x"/>][<group extend="$cc.x"/>][<group copy="$x"/>]</p>
expect:
    shows: "[false] t [⟦e0094⟧] [⟦e0094⟧] [⟦e0094⟧]"
    diagnostics:
        - { level: error, marks: $x, quotes: ["$x", "<math>", "<text>"], code: doenet-e0094 }
        - { level: error, marks: $cc.x, quotes: ["$cc.x", "<math>", "<text>"], code: doenet-e0094 }
        - { level: error, marks: $x, quotes: ["$x", "<math>", "<text>"], code: doenet-e0094 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 [⟦e0094⟧] [⟦e0094⟧] [⟦e0094⟧]"
          diagnostics:
              - { level: error, marks: $x, quotes: ["$x", "<math>", "<text>"], code: doenet-e0094 }
              - { level: error, marks: $cc.x, quotes: ["$cc.x", "<math>", "<text>"], code: doenet-e0094 }
              - { level: error, marks: $x, quotes: ["$x", "<math>", "<text>"], code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><select name="s"><option><math name="x">1</math></option><option><text name="x">t</text></option></select><p>[<group extend="$x"/>][<group extend="$s.x"/>]</p>
      expect:
          shows: "[false] «a» [⟦e0094⟧] [⟦e0094⟧]"
          diagnostics:
              - { level: error, marks: $x, quotes: ["$x", "<math>", "<text>"], code: doenet-e0094 }
              - { level: error, marks: $s.x, quotes: ["$s.x", "<math>", "<text>"], code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error of a reference on a tag is marked at the tag"
        fails:
            - 'after the load: no error at "$x"'
            - 'after the load: no error at "$cc.x"'
            - 'after the load: unexpected error doenet-e0094 at "<group extend=\"$x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<group extend=\"$cc.x\"/>"'
            - 'after the load: unexpected error doenet-e0094 at "<group copy=\"$x\"/>"'
            - 'after step 1 (setBoolean): no error at "$x"'
            - 'after step 1 (setBoolean): no error at "$cc.x"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "<group extend=\"$x\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "<group extend=\"$cc.x\"/>"'
            - 'after step 1 (setBoolean): unexpected error doenet-e0094 at "<group copy=\"$x\"/>"'
            - 'after step 2 (load): no error at "$x"'
            - 'after step 2 (load): no error at "$s.x"'
            - 'after step 2 (load): unexpected error doenet-e0094 at "<group extend=\"$x\"/>"'
            - 'after step 2 (load): unexpected error doenet-e0094 at "<group extend=\"$s.x\"/>"'
```

```yaml case
name: on a group tag, a name the else lacks is an error
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="y">2</math></else></conditionalContent><p>[<group extend="$x"/>][<group extend="$cc.x"/>]</p>
expect:
    shows: "[false] 2 [⟦e0093⟧] [⟦e0093⟧]"
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0093 }
        - { level: error, marks: $cc.x, code: doenet-e0093 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error of a reference on a tag is marked at the tag"
        fails:
            - 'after the load: no error at "$x"'
            - 'after the load: no error at "$cc.x"'
            - 'after the load: unexpected error doenet-e0093 at "<group extend=\"$x\"/>"'
            - 'after the load: unexpected error doenet-e0093 at "<group extend=\"$cc.x\"/>"'
```

```yaml case
principle: REFERENCES-2.2
name: on a group tag or a list tag, a group named in every case is made from the case shown
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math></group></case><else><group name="x"><math>2</math></group></else></conditionalContent><p>[<group extend="$x"/>][<group extend="$cc.x"/>][<list extend="$x"/>]</p>
expect: { shows: "[false] 2 [2] [2] [2]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [1]" }
```

```yaml case
name: on a group tag, a group named in every case follows the case both ways
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="x"><math>1</math></group></case><else><group name="x"><math>2</math></group></else></conditionalContent><p>[<group extend="$cc.x"/>][<group extend="$x"/>][<math extend="$cc.x"/>][$cc.x]</p>
expect: { shows: "[false] 2 [2] [2] [2] [2]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [1] [1]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] 2 [2] [2] [2] [2]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] [1] [1]" }
```

```yaml case
principle: REFERENCES-2.2
name: on a list tag, a name of different types is an error at the reference
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent><p>[<list extend="$x"/>]</p>
expect:
    shows: "[false] t [⟦e0094⟧]"
    diagnostics:
        - { level: error, marks: $x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error of a reference on a tag is marked at the tag"
        fails:
            - 'after the load: no error at "$x"'
            - 'after the load: unexpected error doenet-e0094 at "<list extend=\"$x\"/>"'
```

```yaml case
principle: LISTS-2.5
name: a list of numbers in one case and of maths in another are one type, bare, on a list tag and by index
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="x" type="number">1 2</list></case><else><list name="x" type="math">x y</list></else></conditionalContent><p>[$x][<list extend="$x"/>][<list extend="$cc.x"/>][$cc.x[1]][<math>$x[2]^2</math>]</p>
expect: { shows: "[false] x, y [x, y] [x, y] [x, y] [x] [y^{2}]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1, 2 [1, 2] [1, 2] [1, 2] [1] [2^{2}]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] x, y [x, y] [x, y] [x, y] [x] [y^{2}]" }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><list name="x">1 2</list></case><else><list name="x">x y</list></else></conditionalContent><p>[$x][<list extend="$x"/>][<list extend="$cc.x"/>][$cc.x[1]][<math>$x[2]^2</math>]</p>
      expect: { shows: "[false] x, y [x, y] [x, y] [x, y] [x] [y^{2}]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1, 2 [1, 2] [1, 2] [1, 2] [1] [2^{2}]" }
```

```yaml case
name: a name in a nested conditional that every branch declares is visible
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent></case><else><math name="x">3</math></else></conditionalContent><p>[$x][$cc.x]</p>
expect: { shows: "[false] 3 [3] [3]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1]" }
```

```yaml case
name: a name in a nested conditional follows both conditionals, and is found again when its branch is shown again
doenetML: <booleanInput name="b"/><booleanInput name="b2"/><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="$b2"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent></case><else><math name="x">3</math></else></conditionalContent><p>[$x][$cc.x]</p>
expect: { shows: "[false] [false] 3 [3] [3]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [false] 2 [2] [2]" }
    - do: setBoolean
      name: b2
      value: true
      expect: { shows: "[true] [true] 1 [1] [1]" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] [true] 3 [3] [3]" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] [true] 1 [1] [1]" }
```

```yaml case
name: a name of different types in a nested conditional is an error
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><conditionalContent name="inner"><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent></case><else><math name="x">3</math></else></conditionalContent><p>[$x]</p>
expect:
    shows: "[false] 3 [⟦e0094⟧]"
    diagnostics:
        - { level: error, marks: $x, quotes: ["$x", "<math>", "<text>"], code: doenet-e0094 }
```

```yaml case
name: a name every option of a select written with numToSelect 1 declares is visible; of different types, it is an error, bare and through the select
doenetML: <booleanInput name="b"/><select name="s" numToSelect="1"><option><math name="x">1</math></option><option><math name="x">1</math></option></select><p>[$x][$s.x]</p>
expect: { shows: "[false] 1 [1] [1]" }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><select name="s"><option><math name="x">1</math></option><option><text name="x">t</text></option></select><p>[$x][$s.x]</p>
      expect:
          shows: "[false] «a» [⟦e0094⟧] [⟦e0094⟧]"
          diagnostics:
              - { level: error, marks: $x, quotes: ["$x", "<math>", "<text>"], code: doenet-e0094 }
              - { level: error, marks: $s.x, quotes: ["$s.x", "<math>", "<text>"], code: doenet-e0094 }
```

```yaml case
name: a name after a one-pick select, or after an index into the picks of a select of several, that an option lacks is an error
doenetML: <booleanInput name="b"/><select name="s"><option><math name="x">1</math></option><option><math name="y">2</math></option></select><p>[$s.x]</p>
expect:
    shows: "[false] «a» [⟦e0093⟧]"
    diagnostics:
        - { level: error, marks: $s.x, quotes: ["$s.x"], code: doenet-e0093 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="y">2</math></option></select><p>[$s[1].x]</p>
      expect:
          shows: "[false] «b», «c» [⟦e0093⟧]"
          diagnostics:
              - { level: error, marks: "$s[1].x", quotes: ["$s[1].x"], code: doenet-e0093 }
```

```yaml case
principle: CHOICES-1.8
name: a name after a one-pick select, or after an index into its picks, is an error when options declare different types, after an extend of it too
doenetML: <booleanInput name="b"/><select name="s"><option><math name="x">1</math></option><option><text name="x">t</text></option></select><select name="s2" extend="$s"/><p>[$s.x][$s2[1].x]</p>
expect:
    shows: "[false] «a» «a» [⟦e0094⟧] [⟦e0095⟧]"
    diagnostics:
        - { level: error, marks: $s.x, quotes: ["$s.x", "<math>", "<text>"], code: doenet-e0094 }
        - { level: error, marks: "$s2[1].x", quotes: ["$s2[1].x", "<math>", "<text>"], code: doenet-e0095 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><text name="x">t</text></option></select><select name="s2" extend="$s"/><p>[$s[1].x][$s2[1].x]</p>
      expect:
          shows: "[false] «b», «c» «b», «c» [⟦e0094⟧] [⟦e0094⟧]"
          diagnostics:
              - { level: error, marks: "$s[1].x", quotes: ["$s[1].x", "<math>", "<text>"], code: doenet-e0094 }
              - { level: error, marks: "$s2[1].x", quotes: ["$s2[1].x", "<math>", "<text>"], code: doenet-e0094 }
```

```yaml case
name: a name after an index into a select's picks, every option declaring one type, is found, bare and on a tag
doenetML: <booleanInput name="b"/><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><group><math name="x">1</math></group></option></select><p>[$s[1].x][$s[2].x]<math extend="$s[2].x"/></p>
expect: { shows: "[false] 1, 1 [1] [1] 1" }
```

```yaml case
name: on a tag, a name after an index into a select's picks is an error when an option lacks it or types differ
doenetML: <booleanInput name="b"/><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="y">2</math></option></select><p><math extend="$s[1].x"/></p>
expect:
    shows: "[false] «a», «b» ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$s[1].x", code: doenet-e0093 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><text name="x">t</text></option></select><p><math extend="$s[1].x"/></p>
      expect:
          shows: "[false] «c», «d» ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$s[1].x", code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$s[1].x"'
            - 'after the load: unexpected error doenet-e0093 at "<math extend=\"$s[1].x\"/>"'
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$s[1].x"'
            - 'after step 1 (load): unexpected error doenet-e0094 at "<math extend=\"$s[1].x\"/>"'
```

```yaml case
principle: CHOICES-1.8
name: a name after a conditional is held to the every-case rule, bare and on a tag, and an index after it reaches into the case
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent><p>[$cc.x]</p>
expect:
    shows: "[false] t [⟦e0094⟧]"
    diagnostics:
        - { level: error, marks: $cc.x, quotes: ["$cc.x", "<math>", "<text>"], code: doenet-e0094 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent><p><math extend="$cc.x"/></p>
      expect:
          shows: "[false] t ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, quotes: ["$cc.x", "<math>", "<text>"], code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent><p>[$cc[1].x]</p>
      expect:
          shows: "[false] t [⟦e0095⟧]"
          diagnostics:
              - { level: error, marks: "$cc[1].x", quotes: ["$cc[1].x", "<math>", "<text>"], code: doenet-e0095 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>[$cc.x]<math extend="$cc.x"/></p>
      expect: { shows: "[false] 2 [2] 2" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] 1" }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$cc.x"'
            - 'after step 1 (load): unexpected error doenet-e0094 at "<math extend=\"$cc.x\"/>"'
```

```yaml case
name: a name after a name in the branches is held to the every-branch rule, a select's options included
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="h"><math name="x">1</math></group></case><else><group name="h"><text name="x">t</text></group></else></conditionalContent><p>[$h.x][$cc.h.x]</p>
expect:
    shows: "[false] t [⟦e0094⟧] [⟦e0094⟧]"
    diagnostics:
        - { level: error, marks: $h.x, quotes: ["$h.x", "<math>", "<text>"], code: doenet-e0094 }
        - { level: error, marks: $cc.h.x, quotes: ["$cc.h.x", "<math>", "<text>"], code: doenet-e0094 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 [⟦e0094⟧] [⟦e0094⟧]"
          diagnostics:
              - { level: error, marks: $h.x, quotes: ["$h.x", "<math>", "<text>"], code: doenet-e0094 }
              - { level: error, marks: $cc.h.x, quotes: ["$cc.h.x", "<math>", "<text>"], code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="h"><math name="x">1</math></group></case><else><group name="h"><math name="y">2</math></group></else></conditionalContent><p>[$h.x]</p>
      expect:
          shows: "[false] 2 [⟦⟧]"
          diagnostics:
              - { level: error, marks: $h.x, quotes: ["$h.x", "<else>"], code: doenet-e0093 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="h"><math name="x">1</math></group></case><else><group name="h"><math name="y">2</math></group></else></conditionalContent><p><math extend="$h.x"/></p>
      expect:
          shows: "[false] 2 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $h.x, quotes: ["$h.x", "<else>"], code: doenet-e0093 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><select name="t"><option><math name="x">1</math></option><option><text name="x">a</text></option></select></case><else><select name="t"><option><math name="x">1</math></option><option><math name="x">2</math></option></select></else></conditionalContent><p>[$t.x]</p>
      expect:
          shows: "[false] «a» [⟦e0094⟧]"
          diagnostics:
              - { level: error, marks: $t.x, quotes: ["$t.x", "<math>", "<text>"], code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="h"><math name="x">1</math></group></case><else><group name="h"><math name="x">2</math></group></else></conditionalContent><p>[$h.x][$h.x.value]<math extend="$h.x"/></p>
      expect: { shows: "[false] 2 [2] [2] 2" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 [1] [1] 1" }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 3 (load): shows'
            - 'after step 3 (load): no error at "$h.x"'
            - 'after step 3 (load): unexpected error doenet-e0093 at "<math extend=\"$h.x\"/>"'
```

```yaml case
name: a name after a name is held to the rule through a nested conditional
doenetML: <booleanInput name="b"/><math name="x">9</math><conditionalContent name="cc"><case condition="$b"><point name="P">(1,2)</point></case><else><conditionalContent><case condition="true"><point name="P">(5,6)</point></case><else><point name="P">(3,4)</point></else></conditionalContent></else></conditionalContent><p>[$P.x]</p>
expect: { shows: "[false] 9 ( 5, 6 ) [5]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 9 ( 1, 2 ) [1]" }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="h"><math name="x">1</math></group></case><else><conditionalContent><case condition="true"><group name="h"><math name="y">1</math></group></case><else><group name="h"><math name="y">2</math></group></else></conditionalContent></else></conditionalContent><p>[$h.x]</p>
      expect:
          shows: "[false] 1 [⟦e0093⟧]"
          diagnostics:
              - { level: error, marks: $h.x, quotes: ["$h.x", "<else>"], code: doenet-e0093 }
```

```yaml case
principle: NAMES-1.3
name: a property after a name in the branches is the property, though a component has the property's name
doenetML: <booleanInput name="b"/><math name="value">7</math><conditionalContent name="cc"><case condition="$b"><math name="h">1</math></case><else><math name="h">2</math></else></conditionalContent><p>[$h.value]</p>
expect: { shows: "[false] 7 2 [2]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 7 1 [1]" }
```

```yaml case
principle:
    - DIAGNOSTICS-2.7
    - CHOICES-1.8
name: a property after a conditional is its case's, and one no case has is an error
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math></case><else><math>2</math></else></conditionalContent><p>[$cc.value]</p>
expect: { shows: "[false] 2 [2]" }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>1</math></case><else><math>2</math></else></conditionalContent><p>[$cc.notThere]</p>
      expect:
          shows: "[false] 2 [⟦⟧]"
          diagnostics:
              - { level: error, marks: $cc.notThere, quotes: ["$cc.notThere"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "$cc.notThere is a warning (w0104) and a blank, not an error"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$cc.notThere"'
            - 'after step 1 (load): unexpected warning doenet-w0104 at "$cc.notThere"'
```

```yaml case
principle: DIAGNOSTICS-2.3
name: a branch lacking a name nearer the start is reported, though another lacks one after it
doenetML: <booleanInput name="b"/><math name="y">5</math><conditionalContent name="cc"><case condition="$b"><group name="h"><group name="x"><math name="z">1</math></group></group></case><else><group name="h"><math name="w">3</math></group></else></conditionalContent><p>[$h.x.y]</p>
expect:
    shows: "[false] 5 3 [⟦e0093⟧]"
    diagnostics:
        - { level: error, marks: $h.x.y, quotes: ["$h.x.y", "<else>"], code: doenet-e0093 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 5 1 [⟦e0093⟧]"
          diagnostics:
              - { level: error, marks: $h.x.y, quotes: ["$h.x.y", "<else>"], code: doenet-e0093 }
```

```yaml case
name: a case lacking a name is reported, though another declares it twice
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math><section><math name="x">2</math></section></case><case condition="true"><math>3</math></case></conditionalContent><p>[$cc.x]</p>
expect:
    shows: "[false] 3 [⟦e0093⟧]"
    diagnostics:
        - { level: error, marks: $cc.x, quotes: ["$cc.x"], code: doenet-e0093 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 2 [⟦e0093⟧]"
          diagnostics:
              - { level: error, marks: $cc.x, quotes: ["$cc.x"], code: doenet-e0093 }
```

```yaml case
name: an else written with copy is held to the rule as an else
doenetML: <booleanInput name="b"/><conditionalContent name="c0"><case condition="false"><math>1</math></case><else name="e"><math>2</math></else></conditionalContent><conditionalContent name="cc"><case condition="true"><math name="x">3</math></case><else copy="$e"/></conditionalContent><p>[$cc.x]</p>
expect:
    shows: "[false] 2 3 [⟦e0093⟧]"
    diagnostics:
        - { level: error, marks: $cc.x, quotes: ["$cc.x", "<else>"], code: doenet-e0093 }
```

```yaml case
principle: NAMES-1.3
name: a property after a name in the branches, one of them an extend, is the property
doenetML: <booleanInput name="b"/><math name="m">7</math><text name="value">v</text><conditionalContent name="cc"><case condition="$b"><math name="h" extend="$m"/></case><else><math name="h">2</math></else></conditionalContent><p>[$h.value]</p>
expect: { shows: "[false] 7 v 2 [2]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 7 v 7 [7]" }
```

```yaml case
principle: COPIES-1.1
name: a copy of a select is held to the rule with the options it adds
doenetML: <booleanInput name="b"/><select name="s"><option><math name="x">1</math></option></select><select name="t" copy="$s"><option><text name="x">t</text></option></select><p>[$t[1].x][$t.x]</p>
expect:
    shows: "[false] 1 «a» [⟦e0095⟧] [⟦e0094⟧]"
    diagnostics:
        - { level: error, marks: "$t[1].x", quotes: ["$t[1].x", "<math>", "<text>"], code: doenet-e0095 }
        - { level: error, marks: $t.x, quotes: ["$t.x", "<math>", "<text>"], code: doenet-e0094 }
```

```yaml case
principle: NAMES-1.4
name: on a tag, a name private to a repeat in a branch does not count
doenetML: <booleanInput name="b"/><select name="s"><option><math name="x">1</math><repeat for="1 2" valueName="v"><text name="x">a</text></repeat></option><option><math name="x">1</math></option></select><p><math extend="$s.x"/><math extend="$x"/></p>
expect: { shows: "[false] «a» 1 1" }
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a property after a name in the branches that its type lacks is an error, after an index into a select's picks too
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>[$x.nonexistent][$cc.x.nonexistent]</p>
expect:
    shows: "[false] 2 [⟦⟧] [⟦⟧]"
    diagnostics:
        - { level: error, marks: $x.nonexistent, quotes: ["$x.nonexistent"] }
        - { level: error, marks: $cc.x.nonexistent, quotes: ["$cc.x.nonexistent"] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 [⟦⟧] [⟦⟧]"
          diagnostics:
              - { level: error, marks: $x.nonexistent, quotes: ["$x.nonexistent"] }
              - { level: error, marks: $cc.x.nonexistent, quotes: ["$cc.x.nonexistent"] }
    - do: load
      doenetML: <booleanInput name="b"/><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p>[$s[1].x.nonexistent]</p>
      expect:
          shows: "[false] «a», «b» [⟦⟧]"
          diagnostics:
              - { level: error, marks: "$s[1].x.nonexistent", quotes: ["$s[1].x.nonexistent"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "warnings (w0104) and blanks, not errors"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$x.nonexistent"'
            - 'after the load: no error at "$cc.x.nonexistent"'
            - 'after the load: unexpected warning doenet-w0104 at "$x.nonexistent"'
            - 'after the load: unexpected warning doenet-w0104 at "$cc.x.nonexistent"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 1 (setBoolean): no error at "$x.nonexistent"'
            - 'after step 1 (setBoolean): no error at "$cc.x.nonexistent"'
            - 'after step 1 (setBoolean): unexpected warning doenet-w0104 at "$x.nonexistent"'
            - 'after step 1 (setBoolean): unexpected warning doenet-w0104 at "$cc.x.nonexistent"'
            - 'after step 2 (load): shows'
            - 'after step 2 (load): no error at "$s[1].x.nonexistent"'
            - 'after step 2 (load): unexpected warning doenet-w0104 at "$s[1].x.nonexistent"'
```

```yaml case
name: on a tag, a name a nested case without an else holds can be absent, whatever follows it
doenetML: <booleanInput name="b"/><math name="x">5</math><conditionalContent><case condition="$b"><conditionalContent><case condition="$b"><point name="P">(1,2)</point></case></conditionalContent></case><else><point name="P">(3,4)</point></else></conditionalContent><p><number extend="$P.x"/></p>
expect: { shows: "[false] 5 ( 3, 4 ) 3" }
```

```yaml case
name: on a tag, a select copied in each case is held to the rule in each
doenetML: <booleanInput name="b"/><select name="s"><option><math name="x">1</math></option><option><text name="x">t</text></option></select><conditionalContent><case condition="$b"><select name="t" copy="$s"/></case><else><select name="t" copy="$s"/></else></conditionalContent><p><math extend="$t.x"/></p>
expect:
    shows: "[false] «a» «b» ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $t.x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$t.x"'
            - 'after the load: unexpected error doenet-e0094 at "<math extend=\"$t.x\"/>"'
```

```yaml case
name: a name after a select in each case is held to the rule, bare and on a tag
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><select name="h"><option><math name="x">1</math></option><option><text name="x">t</text></option></select></case><else><select name="h"><option><math name="x">2</math></option><option><text name="x">u</text></option></select></else></conditionalContent><p>[$h.x]</p>
expect:
    shows: "[false] «a» [⟦e0094⟧]"
    diagnostics:
        - { level: error, marks: $h.x, quotes: ["$h.x", "<math>", "<text>"], code: doenet-e0094 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><select name="h"><option><math name="x">1</math></option><option><text name="x">t</text></option></select></case><else><select name="h"><option><math name="x">2</math></option><option><text name="x">u</text></option></select></else></conditionalContent><p><math extend="$h.x"/></p>
      expect:
          shows: "[false] «b» ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $h.x, quotes: ["$h.x", "<math>", "<text>"], code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$h.x"'
            - 'after step 1 (load): unexpected error doenet-e0094 at "<math extend=\"$h.x\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: on a tag, an index past what a select of several picks is an error, before the name after it
doenetML: <booleanInput name="b"/><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p><math extend="$s[3].x"/></p>
expect:
    shows: "[false] «a», «b» ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$s[3].x" }
expectedFailures:
    js:
        ref: "#3906, #3886"
        reason: "a warning (w0181) at the tag and a blank, not an error at the reference"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$s[3].x"'
            - 'after the load: unexpected warning doenet-w0181 at "<math extend=\"$s[3].x\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: on a tag, an index past what a select of several picks is an error, before an option lacking the name after it
doenetML: <booleanInput name="b"/><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="y">2</math></option></select><p><math extend="$s[3].x"/></p>
expect:
    shows: "[false] «a», «b» ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$s[3].x" }
expectedFailures:
    js:
        ref: "#3906, #3886"
        reason: "a warning (w0181) at the tag and a blank, not an error at the reference"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$s[3].x"'
            - 'after the load: unexpected warning doenet-w0181 at "<math extend=\"$s[3].x\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: on a tag, an index between names past what each select picks is an error, and one within is found
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><select name="h" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">3</math></option></select></case><else><select name="h" numToSelect="2"><option><math name="x">2</math></option><option><math name="x">4</math></option></select></else></conditionalContent><p><math extend="$h[3].x"/></p>
expect:
    shows: "[false] «a», «b» ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$h[3].x", quotes: ["$h[3].x"] }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><select name="h" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">3</math></option></select></case><else><select name="h" numToSelect="3"><option><math name="x">6</math></option><option><math name="x">2</math></option><option><math name="x">4</math></option></select></else></conditionalContent><p><math extend="$h[4].x"/></p>
      expect:
          shows: "[false] «c», «d», «e» ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$h[4].x", quotes: ["$h[4].x"] }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><select name="h" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">3</math></option></select></case><else><select name="h" numToSelect="2"><option><math name="x">2</math></option><option><math name="x">4</math></option></select></else></conditionalContent><p><math extend="$h[2].x"/></p>
      expect: { shows: "[false] «f», «g» «g»" }
expectedFailures:
    js:
        ref: "#3906, #3886"
        reason: "a warning (w0181) at the tag and a blank, not an error at the reference"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$h[3].x"'
            - 'after the load: unexpected warning doenet-w0181 at "<math extend=\"$h[3].x\"/>"'
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$h[4].x"'
            - 'after step 1 (load): unexpected warning doenet-w0181 at "<math extend=\"$h[4].x\"/>"'
```

```yaml case
name: a property after a name of different types is an error, bare and on a tag, though a component has the property's name
doenetML: <booleanInput name="b"/><text name="value">v</text><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">2</text></else></conditionalContent><p>[$x.value]</p>
expect:
    shows: "[false] v 2 [⟦e0094⟧]"
    diagnostics:
        - { level: error, marks: $x.value, quotes: ["$x.value", "<math>", "<text>", "<conditionalContent>"], code: doenet-e0094 }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><text name="value">v</text><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">2</text></else></conditionalContent><p><text extend="$x.value"/></p>
      expect:
          shows: "[false] v2 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $x.value, quotes: ["$x.value", "<math>", "<text>", "<conditionalContent>"], code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">2</text></else></conditionalContent><p>[$x.value]</p>
      expect:
          shows: "[false] 2 [⟦e0094⟧]"
          diagnostics:
              - { level: error, marks: $x.value, quotes: ["$x.value", "<math>", "<text>", "<conditionalContent>"], code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">2</text></else></conditionalContent><p><text extend="$x.value"/></p>
      expect:
          shows: "[false] 2 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $x.value, quotes: ["$x.value", "<math>", "<text>", "<conditionalContent>"], code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><text name="value">v</text><conditionalContent><case condition="$b"><math name="x">1</math></case><else><math name="x">2</math></else></conditionalContent><p>[$x.value]</p>
      expect: { shows: "[false] v 2 [2]" }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$x.value"'
            - 'after step 1 (load): unexpected error doenet-e0094 at "<text extend=\"$x.value\"/>"'
            - 'after step 3 (load): shows'
            - 'after step 3 (load): no error at "$x.value"'
            - 'after step 3 (load): unexpected error doenet-e0094 at "<text extend=\"$x.value\"/>"'
```

```yaml case
name: a name that is a number in one case and a math in another is one type, the math, bare, on a tag and by property
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><number name="x">2.5</number></case><else><math name="x">y</math></else></conditionalContent><p>[$cc.x]|[$x]|<math extend="$cc.x"/>|<number extend="$x"/>|[$x.value]|<math>2$cc.x</math></p>
expect: { shows: "[false] y [y] | [y] | y | NaN | [y] | 2 y" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 2.5 [2.5] | [2.5] | 2.5 | 2.5 | [2.5] | 2 2.5" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] y [y] | [y] | y | NaN | [y] | 2 y" }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">y</math></case><else><number name="x">2.5</number></else></conditionalContent><p>[$cc.x]|[$x]|<math extend="$cc.x"/>|<number extend="$x"/>|[$x.value]|<math>2$cc.x</math></p>
      expect: { shows: "[false] 2.5 [2.5] | [2.5] | 2.5 | 2.5 | [2.5] | 2 2.5" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] y [y] | [y] | y | NaN | [y] | 2 y" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] 2.5 [2.5] | [2.5] | 2.5 | 2.5 | [2.5] | 2 2.5" }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><number name="x">1</number></case><else><text name="x">a</text></else></conditionalContent><p>[$cc.x]</p>
      expect:
          shows: "[false] a [⟦⟧]"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><number name="x">1</number></case><else><text name="x">a</text></else></conditionalContent><p><number extend="$cc.x"/></p>
      expect:
          shows: "[false] a ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 7 (load): shows'
            - 'after step 7 (load): no error at "$cc.x"'
            - 'after step 7 (load): unexpected error doenet-e0094 at "<number extend=\"$cc.x\"/>"'
```

```yaml case
principle: LISTS-2.5
name: a name that is an integer in one case and a number in another is one type, its property too
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><integer name="x">1</integer></case><else><number name="x">2.5</number></else></conditionalContent><p><number extend="$x"/>|<number extend="$x.value"/>|<number extend="$cc.x.value"/>|[$x.value]|<math extend="$x.value"/>|<math extend="$x"/></p>
expect: { shows: "[false] 2.5 2.5 | 2.5 | 2.5 | [2.5] | 2.5 | 2.5" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 1 1 | 1 | 1 | [1] | 1 | 1" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] 2.5 2.5 | 2.5 | 2.5 | [2.5] | 2.5 | 2.5" }
    - do: load
      doenetML: <booleanInput name="b"/><text name="value">v</text><conditionalContent name="cc"><case condition="$b"><integer name="x">1</integer></case><else><number name="x">2.5</number></else></conditionalContent><p><number extend="$x"/>|<number extend="$x.value"/>|<number extend="$cc.x.value"/>|[$x.value]|<math extend="$x.value"/>|<math extend="$x"/></p>
      expect: { shows: "[false] v 2.5 2.5 | 2.5 | 2.5 | [2.5] | 2.5 | 2.5" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] v 1 1 | 1 | 1 | [1] | 1 | 1" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] v 2.5 2.5 | 2.5 | 2.5 | [2.5] | 2.5 | 2.5" }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><integer name="x">1</integer></case><case condition="true"><number name="x">2.5</number></case></conditionalContent><p><number extend="$x.value"/></p>
      expect: { shows: "[false] 2.5 2.5" }
```

```yaml case
principle: [NAMES-1.3, LISTS-2.4]
name: a name after a tag made from a select is its property; after a group made from one that picks one math, that math's property
doenetML: <booleanInput name="b"/><text name="value">v</text><select name="s"><option><math>2</math></option><option><math>2</math></option></select><math name="m" extend="$s"/><p>[$m.value]</p>
expect: { shows: "[false] v 2 2 [2]" }
steps:
    - do: load
      doenetML: <booleanInput name="b"/><text name="value">v</text><select name="s"><option><math>2</math></option><option><math>2</math></option></select><group name="m" extend="$s"/><p>[$m.value]</p>
      expect:
          shows: "[false] v 2 2 [2]"
expectedFailures:
    js:
        ref: "#4796"
        reason: "a name after a group made from a select is only ever a name in its options, so $m.value is an error"
        fails:
            - "after step 1 (load): shows"
            - 'after step 1 (load): unexpected error doenet-e0093 at "$m.value"'
```

```yaml case
principle: LISTS-1.3
name: a select written with numToSelect 01 keeps its names private
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><math name="x">1</math></case><else><select numToSelect="01"><option><math name="x">2</math></option></select></else></conditionalContent><p>[$x]</p>
expect:
    shows: "[false] 2 [⟦e0093⟧]"
    diagnostics:
        - { level: error, marks: $x, quotes: ["$x", "<else>", "<conditionalContent>"], code: doenet-e0093 }
```

```yaml case
principle: DIAGNOSTICS-2.7
name: on a repeat, an index past what a select of several picks, a name the component in the branches doesn't hold, a name after a collection, and a name a branch lacks are each an error at the reference, before and after a reload
doenetML: |
    <setup>
        <text name="y">t</text>
        <select name="s" numToSelect="2"><option><repeat name="r" for="1 2" valueName="v"><text>a$v</text></repeat></option><option><repeat name="r" for="4 5" valueName="v"><text>b$v</text></repeat></option></select>
        <section name="sec"><select name="ss" numToSelect="2"><option><repeat name="rq" for="1 2" valueName="v"><text>a$v</text></repeat></option><option><repeat name="rq" for="4 5" valueName="v"><text>b$v</text></repeat></option></select></section><section name="sec2" copy="$sec"/>
        <conditionalContent name="cx"><case condition="false"><section name="x"><repeat name="rx" for="1 2" valueName="v"><text>a$v</text></repeat></section></case><else><section name="x"><repeat name="rx" for="4 5" valueName="v"><text>b$v</text></repeat></section></else></conditionalContent>
        <conditionalContent name="cl"><case condition="false"><repeat name="rl" for="1 2" valueName="v"><text>a$v</text></repeat></case><else><math>1</math></else></conditionalContent>
        <conditionalContent name="cr"><case condition="false"><repeat name="rr" for="1 2" valueName="v"><text>a$v</text></repeat></case><else><repeat name="rr" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent>
        <option name="o"><text>w</text></option>
        <select name="su"><option copy="$o"><text>y</text></option><option><text>z</text></option></select>
    </setup>
    <p name="q"><repeat extend="$s[3].r"/>|<repeat extend="$sec2.ss[3].rq"/>|<repeat extend="$cx.x.y"/>|<repeat extend="$cr.rr.x.y"/>|<repeat extend="$cl.rl"/>|<repeat extend="$su.rr"/></p>
    <p name="z">after</p>
expect:
    showsOf: [{ name: z, shows: after }]
    diagnostics: &c7
        - { level: error, marks: '$s[3].r' }
        - { level: error, marks: '$sec2.ss[3].rq' }
        - { level: error, marks: $cx.x.y }
        - { level: error, marks: $cr.rr.x.y }
        - { level: error, marks: $cl.rl }
        - { level: error, marks: $su.rr }
steps:
    - { do: reload, expect: { showsOf: [{ name: z, shows: after }], diagnostics: *c7 } }
expectedFailures:
    js:
        ref: "#3906, #2674, #3886, #4744"
        reason: "an index past the picks and a name or property after a collection are warnings (w0181, w0104, w0200); a name a branch lacks is marked at the repeat; a name no option holds, where an option is a copy with children of its own, is no diagnostic"
        fails:
            - 'after the load: no error at "$s[3].r"'
            - 'after the load: no error at "$sec2.ss[3].rq"'
            - 'after the load: no error at "$cx.x.y"'
            - 'after the load: no error at "$cr.rr.x.y"'
            - 'after the load: no error at "$cl.rl"'
            - 'after the load: no error at "$su.rr"'
            - 'after the load: unexpected warning doenet-w0200 at "<repeat extend=\"$cr.rr.x.y\"/>"'
            - 'after the load: unexpected error doenet-e0093 at "<repeat extend=\"$cl.rl\"/>"'
            - 'after the load: unexpected warning doenet-w0181 at "<repeat extend=\"$s[3].r\"/>"'
            - 'after the load: unexpected warning doenet-w0181 at "<repeat extend=\"$sec2.ss[3].rq\"/>"'
            - 'after the load: unexpected warning doenet-w0104 at "<repeat extend=\"$cx.x.y\"/>"'
            - 'after step 1 (reload): no error at "$s[3].r"'
            - 'after step 1 (reload): no error at "$sec2.ss[3].rq"'
            - 'after step 1 (reload): no error at "$cx.x.y"'
            - 'after step 1 (reload): no error at "$cr.rr.x.y"'
            - 'after step 1 (reload): no error at "$cl.rl"'
            - 'after step 1 (reload): no error at "$su.rr"'
            - 'after step 1 (reload): unexpected warning doenet-w0200 at "<repeat extend=\"$cr.rr.x.y\"/>"'
            - 'after step 1 (reload): unexpected error doenet-e0093 at "<repeat extend=\"$cl.rl\"/>"'
            - 'after step 1 (reload): unexpected warning doenet-w0181 at "<repeat extend=\"$s[3].r\"/>"'
            - 'after step 1 (reload): unexpected warning doenet-w0181 at "<repeat extend=\"$sec2.ss[3].rq\"/>"'
            - 'after step 1 (reload): unexpected warning doenet-w0104 at "<repeat extend=\"$cx.x.y\"/>"'
```

```yaml case
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.7]
name: 'beside a collect with no componentType, a branch whose items are of another type is still the every-branch error'
doenetML: |
    <group name="g"><math>1</math><math>2</math></group><conditionalContent name="cc"><case condition="true"><collect name="x" from="$g"/></case><else><math name="x">1</math></else></conditionalContent><p name="p">$cc.x</p>
expect:
    showsOf:
        - { name: p, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<collect name="x" from="$g"/>', code: doenet-w0252 }
        - { level: error, marks: $cc.x, code: doenet-e0094 }
steps:
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><conditionalContent name="cc"><case condition="true"><conditionalContent><case condition="true"><repeat name="x" for="$q" valueName="v">$v</repeat></case><else><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></else></conditionalContent></case><else><list name="x" type="text">a</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          showsOf:
              - { name: p, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<collect name="q" from="$g"/>', code: doenet-w0252 }
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: |
          <group name="g"><math>1</math><math>2</math></group><collect name="q" from="$g"/><conditionalContent name="cc"><case condition="true"><repeat name="x" for="$q" valueName="v" type="math">$v</repeat></case><else><list name="x" type="text">a b</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          showsOf:
              - { name: p, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: '<collect name="q" from="$g"/>', code: doenet-w0252 }
              - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3872"
        reason: "a collect with no componentType is a warning (w0252), not an error"
        fails:
            - 'after the load: no error at "<collect name=\"x\" from=\"$g\"/>"'
            - 'after the load: unexpected warning doenet-w0252 at "<collect name=\"x\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 1 (load): no error at "<collect name=\"q\" from=\"$g\"/>"'
            - 'after step 1 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
            - 'after step 2 (load): no error at "<collect name=\"q\" from=\"$g\"/>"'
            - 'after step 2 (load): unexpected warning doenet-w0252 at "<collect name=\"q\" from=\"$g\"/>": This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.'
```

```yaml case
name: 'collections named in branches are compared by their items: a group holding a list or a sort, a wrapper of one, a sort or shuffle of a property, a repeat and a one-pick select of maths are one type with a list of maths'
doenetML: |
    <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><conditionalContent name="cc"><case condition="true"><group name="x">$ml</group></case><else><list name="x" type="math">3</list></else></conditionalContent><p name="p">$cc.x</p>
expect:
    shows: "1, 2 1, 2 1, 2 1, 2"
steps:
    - do: load
      doenetML: |
          <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><conditionalContent name="cc"><case condition="true"><group name="x">$s</group></case><else><list name="x" type="math">3</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "1, 2 1, 2 1, 2 1, 2"
    - do: load
      doenetML: |
          <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><group name="g">$ml</group><group name="g2">$g</group><select name="s1"><option><list type="math">1 2</list></option></select><conditionalContent name="c1"><case condition="true"><list type="math">1 2</list></case></conditionalContent><conditionalContent name="cc"><case condition="true"><group name="x">$g</group></case><else><list name="x" type="math">3</list></else></conditionalContent><p name="p">$cc.x</p><p name="p1"><math extend="$cc.x[1]"/></p>
      expect:
          shows: "1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1"
    - do: load
      doenetML: |
          <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><group name="g">$ml</group><group name="g2">$g</group><select name="s1"><option><list type="math">1 2</list></option></select><conditionalContent name="c1"><case condition="true"><list type="math">1 2</list></case></conditionalContent><conditionalContent name="cc"><case condition="true"><group name="x">$g2</group></case><else><list name="x" type="math">3</list></else></conditionalContent><p name="p">$cc.x</p><p name="p1"><math extend="$cc.x[1]"/></p>
      expect:
          shows: "1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1"
    - do: load
      doenetML: |
          <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><group name="g">$ml</group><group name="g2">$g</group><select name="s1"><option><list type="math">1 2</list></option></select><conditionalContent name="c1"><case condition="true"><list type="math">1 2</list></case></conditionalContent><conditionalContent name="cc"><case condition="true"><group name="x">$s1</group></case><else><list name="x" type="math">3</list></else></conditionalContent><p name="p">$cc.x</p><p name="p1"><math extend="$cc.x[1]"/></p>
      expect:
          shows: "1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1"
    - do: load
      doenetML: |
          <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><group name="g">$ml</group><group name="g2">$g</group><select name="s1"><option><list type="math">1 2</list></option></select><conditionalContent name="c1"><case condition="true"><list type="math">1 2</list></case></conditionalContent><conditionalContent name="cc"><case condition="true"><group name="x">$c1</group></case><else><list name="x" type="math">3</list></else></conditionalContent><p name="p">$cc.x</p><p name="p1"><math extend="$cc.x[1]"/></p>
      expect:
          shows: "1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1"
    - do: load
      doenetML: |
          <group name="g"><math>4</math></group><conditionalContent name="cc"><case condition="true"><group name="x">$g</group></case><else><math name="x">3</math></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "4 4 4"
    - do: load
      doenetML: |
          <point name="P">(1,2)</point><conditionalContent name="cc"><case condition="true"><sort name="x">$P.xs</sort></case><else><list name="x" type="math">3 4</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "(1, 2) 1, 2 1, 2"
    - do: load
      doenetML: |
          <point name="P">(1,1)</point><conditionalContent name="cc"><case condition="true"><shuffle name="x">$P.xs</shuffle></case><else><list name="x" type="math">3 4</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "(1, 1) 1, 1 1, 1"
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><repeat name="x" for="1 2" valueName="y"><math>$y</math></repeat></case><else><repeat name="x" for="3 4" valueName="v"><math name="y">$v</math></repeat></else></conditionalContent><p name="p">$cc.x[1].y</p>
      expect:
          shows: "1, 2 1"
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><select name="x"><option><math>1</math></option></select></case><else><math name="x">2</math></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "1 1"
```

```yaml case
principle: DIAGNOSTICS-2.7
name: 'collections named in branches whose items differ in type, or a name or property inside them that differs, are the every-branch error at the reference'
doenetML: |
    <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><conditionalContent name="cc"><case condition="true"><group name="x">$ml</group></case><else><list name="x" type="text">a</list></else></conditionalContent><p name="p">$cc.x</p>
expect:
    shows: "1, 2 1, 2 1, 2 ⟦⟧"
    diagnostics:
        - { level: error, marks: $cc.x, code: doenet-e0094 }
steps:
    - do: load
      doenetML: |
          <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><group name="g">$ml</group><group name="g2">$g</group><select name="s1"><option><list type="math">1 2</list></option></select><conditionalContent name="c1"><case condition="true"><list type="math">1 2</list></case></conditionalContent><conditionalContent name="cc"><case condition="true"><group name="x">$g</group></case><else><list name="x" type="text">a</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: |
          <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><group name="g">$ml</group><group name="g2">$g</group><select name="s1"><option><list type="math">1 2</list></option></select><conditionalContent name="c1"><case condition="true"><list type="math">1 2</list></case></conditionalContent><conditionalContent name="cc"><case condition="true"><group name="x">$g2</group></case><else><list name="x" type="text">a</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: |
          <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><group name="g">$ml</group><group name="g2">$g</group><select name="s1"><option><list type="math">1 2</list></option></select><conditionalContent name="c1"><case condition="true"><list type="math">1 2</list></case></conditionalContent><conditionalContent name="cc"><case condition="true"><group name="x">$s1</group></case><else><list name="x" type="text">a</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: |
          <list name="ml" type="math">1 2</list><sort name="s"><math>2</math><math>1</math></sort><group name="g">$ml</group><group name="g2">$g</group><select name="s1"><option><list type="math">1 2</list></option></select><conditionalContent name="c1"><case condition="true"><list type="math">1 2</list></case></conditionalContent><conditionalContent name="cc"><case condition="true"><group name="x">$c1</group></case><else><list name="x" type="text">a</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 1, 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: |
          <point name="P">(1,2)</point><conditionalContent name="cc"><case condition="true"><sort name="x">$P.xs</sort></case><else><list name="x" type="text">a b</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "(1, 2) 1, 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><repeat name="x" for="1 2" valueName="v"><math name="y">$v</math></repeat></case><else><repeat name="x" for="1 2" valueName="v"><text name="y">a</text></repeat></else></conditionalContent><p name="p">$cc.x[1].y</p>
      expect:
          shows: "1, 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: '$cc.x[1].y', code: doenet-e0094 }
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><repeat name="r" for="1 2"><point name="P">(1,2)</point></repeat></case><else><group name="r"><point name="P">(3,4)</point></group></else></conditionalContent><p name="p">$cc.r.P</p>
      expect:
          shows: "(1, 2), (1, 2) ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.r.P, code: doenet-e0094 }
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><repeat name="x" for="1 2" valueName="v"><math>$v</math><math>2</math></repeat></case><else><select name="x" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "1 2, 2 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><select name="x"><option><text>a</text></option></select></case><else><select name="x"><option><number>1</number></option></select></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "a ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><sampleRandomNumbers name="x" numSamples="2" from="1" to="1"/></case><else><repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat></else></conditionalContent><p name="p">$cc.x.from</p>
      expect:
          shows: "1, 1 ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x.from, code: doenet-e0093 }
    - do: load
      doenetML: |
          <group name="mt"><math>1</math><text>a</text></group><conditionalContent name="cc"><case condition="true"><repeat name="x" for="$mt" valueName="v">$v</repeat></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>
      expect:
          shows: "1 a 1 a ⟦⟧"
          diagnostics:
              - { level: error, marks: $cc.x, code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#4684"
        reason: "a repeat over a group of a math and a text is a warning that its type can't be read (w0224), shown, not the every-branch error"
        fails:
            - 'after step 11 (load): shows'
            - 'after step 11 (load): no error at "$cc.x"'
            - "after step 11 (load): unexpected warning doenet-w0224 at \"$cc.x\": `$cc.x`: the type of the items of `x` in case 1 of `cc` can't be read when the document loads, so it can't be checked to be the same in every case. Give the `<repeat>` items whose type is known: write `componentType` on a `<collect>` it reads, or name components of one type."
```

```yaml case
principle: DIAGNOSTICS-2.7
name: 'on a tag, an item of collections named in branches whose items differ in type is the every-branch error at the reference, the tag made with a blank and its error box after it'
doenetML: |
    <conditionalContent name="cc"><case condition="true"><repeat name="x" for="1 2" valueName="v"><math>$v</math><text>a</text></repeat></case><else><select name="x" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></else></conditionalContent><math name="m" extend="$cc.x[1]"/>
expect:
    shows: "1 a, 2 a ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: '$cc.x[1]', code: doenet-e0094 }
steps:
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><list name="x" type="math">1 2</list></case><else><list name="x" type="text">a b</list></else></conditionalContent><math name="m" extend="$cc.x[1]"/>
      expect:
          shows: "1, 2 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: '$cc.x[1]', code: doenet-e0094 }
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><select name="x" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></case><else><select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select></else></conditionalContent><text name="t" extend="$cc.x[1]"/>
      expect:
          shows: "1, 2 ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: '$cc.x[1]', code: doenet-e0094 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$cc.x[1]"'
            - "after the load: unexpected error doenet-e0094 at \"<math name=\\\"m\\\" extend=\\\"$cc.x[1]\\\"/>\": `$cc.x[1]` can't be used: `x` holds iterations that aren't one component in one case of `cc` and `<math>` items in another, so the type of its items would change with what is shown. Use the same type, or different names."
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$cc.x[1]"'
            - "after step 1 (load): unexpected error doenet-e0094 at \"<math name=\\\"m\\\" extend=\\\"$cc.x[1]\\\"/>\": `$cc.x[1]` can't be used: `x` holds `<math>` items in one case of `cc` and `<text>` items in another, so the type of its items would change with what is shown. Use the same type, or different names."
            - 'after step 2 (load): shows'
            - 'after step 2 (load): no error at "$cc.x[1]"'
            - "after step 2 (load): unexpected error doenet-e0094 at \"<text name=\\\"t\\\" extend=\\\"$cc.x[1]\\\"/>\": `$cc.x[1]` can't be used: `x` holds `<math>` items in one case of `cc` and `<text>` items in another, so the type of its items would change with what is shown. Use the same type, or different names."
```

```yaml case
principle: [DIAGNOSTICS-2.6, DIAGNOSTICS-1.1]
name: 'an index after a conditional or a one-pick select whose branches hold several is one error at load, whatever is shown, in every variant and after a reload'
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math><math>4</math></else></conditionalContent>
    <p name="p">[$cc[2]]</p>
expect:
    shows: "[false] 3 4 [⟦⟧]"
    diagnostics:
        - { level: error, marks: '$cc[2]', quotes: ['$cc[2]', 'case 1', '<else>'], code: doenet-e0095 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1 2 [⟦⟧]"
          diagnostics:
              - { level: error, marks: '$cc[2]', quotes: ['$cc[2]', 'case 1', '<else>'], code: doenet-e0095 }
    - do: reload
      expect:
          shows: "[true] 1 2 [⟦⟧]"
          diagnostics:
              - { level: error, marks: '$cc[2]', quotes: ['$cc[2]', 'case 1', '<else>'], code: doenet-e0095 }
    - do: load
      doenetML: |
          <select name="s"><option><math>1</math><math>2</math></option><option><math>3</math><math>4</math></option></select>
          <p name="p">[$s[2]]</p>
      variant: 1
      expect:
          diagnostics:
              - { level: error, marks: '$s[2]', code: doenet-e0095 }
    - do: load
      doenetML: |
          <select name="s"><option><math>1</math><math>2</math></option><option><math>3</math><math>4</math></option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          diagnostics:
              - { level: error, marks: '$s[2]', code: doenet-e0095 }
    - do: load
      doenetML: |
          <select name="s"><option><group><math>1</math><math>2</math></group></option><option><group><math>3</math><math>4</math></group></option></select>
          <p name="p">[$s[2]]</p>
      variant: 1
      expect:
          diagnostics:
              - { level: error, marks: '$s[2]', code: doenet-e0095 }
    - do: load
      doenetML: |
          <select name="s"><option><group><math>1</math><math>2</math></group></option><option><group><math>3</math><math>4</math></group></option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          diagnostics:
              - { level: error, marks: '$s[2]', code: doenet-e0095 }
    - do: load
      doenetML: |
          <booleanInput name="b"/>
          <conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point><point>(5,6)</point></else></conditionalContent>
          <p name="p">[$cc[2]]</p>
      expect:
          shows: "[false] (3, 4) (5, 6) [⟦⟧]"
          diagnostics:
              - { level: error, marks: '$cc[2]', quotes: ['$cc[2]', '<else>'], code: doenet-e0095 }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] (1, 2) [⟦⟧]"
          diagnostics:
              - { level: error, marks: '$cc[2]', quotes: ['$cc[2]', '<else>'], code: doenet-e0095 }
    - do: reload
      expect:
          shows: "[true] (1, 2) [⟦⟧]"
          diagnostics:
              - { level: error, marks: '$cc[2]', quotes: ['$cc[2]', '<else>'], code: doenet-e0095 }
```

```yaml case
principle: DIAGNOSTICS-1.1
name: 'an index after a branch holding several components, written as a group, an extend or a copy of a group of several, or a reference to one, is an error at load, in every variant and whatever is shown'
doenetML: |
    <select name="s"><option><math>(1,2)</math></option><option><math>3</math><math>4</math></option></select>
    <p name="p">[$s[2]]</p>
expect:
    showsOf:
        - { name: p, shows: "[⟦⟧]" }
    diagnostics:
        - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2'], code: doenet-e0095 }
steps:
    - do: load
      doenetML: |
          <select name="s"><option><math>(1,2)</math></option><option><math>3</math><math>4</math></option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2'], code: doenet-e0095 }
    - do: load
      doenetML: |
          <select name="s"><option><math>(1,2)</math></option><option><group><math>3</math><math>4</math></group></option></select>
          <p name="p">[$s[2]]</p>
      variant: 1
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2'], code: doenet-e0095 }
    - do: load
      doenetML: |
          <select name="s"><option><math>(1,2)</math></option><option><group><math>3</math><math>4</math></group></option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2'], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option><group extend="$g2"/></option></select>
          <p name="p">[$s[2]]</p>
      variant: 1
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g2], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option><group extend="$g2"/></option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g2], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option><group copy="$g2"/></option></select>
          <p name="p">[$s[2]]</p>
      variant: 1
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g2], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option><group copy="$g2"/></option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g2], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option><group><group extend="$g2"/></group></option></select>
          <p name="p">[$s[2]]</p>
      variant: 1
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g2], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option><group><group extend="$g2"/></group></option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g2], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option><group extend="$g1"/></option></select>
          <p name="p">[$s[2]]</p>
      variant: 1
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g1], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option><group extend="$g1"/></option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g1], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option>$g2</option></select>
          <p name="p">[$s[2]]</p>
      variant: 1
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g2], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup><select name="s"><option><math>(1,2)</math></option><option>$g2</option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[2]', quotes: ['$s[2]', 'option 2', $g2], code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group></setup><booleanInput name="b"/>
          <conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><group extend="$g2"/></else></conditionalContent>
          <p name="p">[$cc[2]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group></setup><booleanInput name="b"/>
          <conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><group copy="$g2"/></else></conditionalContent>
          <p name="p">[$cc[2]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group></setup><booleanInput name="b"/>
          <conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><group><math>3</math><math>4</math></group></else></conditionalContent>
          <p name="p">[$cc[2]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
    - do: load
      doenetML: |
          <setup><group name="g2"><math>3</math><math>4</math></group></setup><booleanInput name="b"/>
          <conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else>$g2</else></conditionalContent>
          <p name="p">[$cc[2]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
```

```yaml case
principle: DIAGNOSTICS-2.6
name: 'an index after a conditional whose case holds several is an error, through a group holding it too, and a reference to the conditional shows the case'
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math>(6,7)</math><math>(8,9)</math></case><else><math>(1,2)</math></else></conditionalContent>
    <group name="e"><conditionalContent><case condition="$b"><math>(6,7)</math><math>(8,9)</math></case><else><math>(1,2)</math></else></conditionalContent></group>
    <p name="p">[$cc[2]] [$e[2]]</p>
    <p name="q">[$cc]</p>
expect:
    showsOf:
        - { name: p, shows: "[⟦⟧] [⟦⟧]" }
        - { name: q, shows: "[(1, 2)]" }
    diagnostics:
        - { level: error, marks: '$cc[2]', code: doenet-e0095 }
        - { level: error, marks: '$e[2]', code: doenet-e0095 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧] [⟦⟧]" }
              - { name: q, shows: "[(6, 7) (8, 9)]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
              - { level: error, marks: '$e[2]', code: doenet-e0095 }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧] [⟦⟧]" }
              - { name: q, shows: "[(1, 2)]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
              - { level: error, marks: '$e[2]', code: doenet-e0095 }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧] [⟦⟧]" }
              - { name: q, shows: "[(1, 2)]" }
          diagnostics:
              - { level: error, marks: '$cc[2]', code: doenet-e0095 }
              - { level: error, marks: '$e[2]', code: doenet-e0095 }
```

```yaml case
name: 'an extend of an iteration holding a name the branches declare indexes the list of the case shown, as the iteration does, both ways and after a reload'
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><list name="x" type="math">1 2 3</list></case><else><list name="x" type="math">4 5</list></else></conditionalContent>
    <repeat name="r" for="1" valueName="v">$cc.x</repeat><group name="e" extend="$r[1]"/>
    <p name="p">[$e[2]] [$r[1][2]]</p>
expect:
    showsOf:
        - { name: p, shows: "[5] [5]" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: p, shows: "[2] [2]" }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf:
              - { name: p, shows: "[5] [5]" }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: p, shows: "[2] [2]" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "[2] [2]" }
```

```yaml case
principle: CHOICES-1.8
name: 'a property after an index into a one-pick select whose options hold a math and a text is an error at load, in every variant'
doenetML: |
    <select name="s"><option><math>x</math></option><option><text>hi</text></option></select>
    <p name="p">[$s[1].x]</p>
expect:
    shows: "«a» [⟦⟧]"
    diagnostics:
        - { level: error, marks: '$s[1].x', code: doenet-e0095 }
steps:
    - do: load
      doenetML: |
          <select name="s"><option><math>x</math></option><option><text>hi</text></option></select>
          <p name="p">[$s[1].x]</p>
      variant: 2
      expect:
          shows: "«b» [⟦⟧]"
          diagnostics:
              - { level: error, marks: '$s[1].x', code: doenet-e0095 }
```

```yaml case
name: a text copied from a name in a group in a case that the else's group lacks is an error, the same after the case changes and a reload
doenetML: |
    <mathInput name="n" prefill="1"/>
    <conditionalContent name="cc"><case condition="$n = 1"><group name="g"><text name="x">one</text> <text name="y">only one</text></group></case><else><group name="g"><text name="x">other</text></group></else></conditionalContent>
    <p name="q"><text copy="$cc.y"/></p>
expect: { showsOf: [{ name: q, shows: "＿ ⟦⟧" }], references: [{ ref: $cc.x, value: one }], diagnostics: &d [{ level: error, marks: $cc.y, code: doenet-e0093 }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: &e { showsOf: [{ name: q, shows: "＿ ⟦⟧" }], references: [{ ref: $cc.x, value: other }], diagnostics: *d } }
    - { do: reload, expect: *e }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error is at the whole tag, not at the reference, and only its box is shown, without the blank"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "$cc.y"'
            - 'after the load: unexpected error doenet-e0093 at "<text copy=\"$cc.y\"/>"'
            - 'after step 1 (typeMath): q shows'
            - 'after step 1 (typeMath): no error at "$cc.y"'
            - 'after step 1 (typeMath): unexpected error doenet-e0093 at "<text copy=\"$cc.y\"/>"'
            - 'after step 2 (reload): q shows'
            - 'after step 2 (reload): no error at "$cc.y"'
            - 'after step 2 (reload): unexpected error doenet-e0093 at "<text copy=\"$cc.y\"/>"'
```

```yaml case
name: a number from a name that is an integer in one case and a number in the other, by the name or through the conditional, follows the case shown whichever is the integer, through a reload
principle: LISTS-2.5
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><integer name="x">3</integer></case><else><number name="x">0.5</number></else></conditionalContent>
    <conditionalContent name="dd"><case condition="$b"><number name="y">0.5</number></case><else><integer name="y">3</integer></else></conditionalContent>
    <p name="p"><number extend="$cc.x"/>|<number extend="$x"/>|<number extend="$dd.y"/>|<number extend="$y"/></p>
expect: { showsOf: [{ name: p, shows: "0.5|0.5|3|3" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "3|3|0.5|0.5" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "0.5|0.5|3|3" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "3|3|0.5|0.5" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "3|3|0.5|0.5" }] } }
```

```yaml case
name: on a tag, a name that is a group of one math in one option and a group of two, or of a text, in the other is an error at the reference, in every variant
principle: DIAGNOSTICS-2.7
variants: [1, 2, 3, 4]
doenetML: |
    <select name="s"><option><group name="go"><math>1</math></group></option><option><group name="go"><math>1</math><math>2</math></group></option></select>
    <select name="t"><option><group name="gt"><math>1</math></group></option><option><group name="gt"><text>a</text></group></option></select>
    <p name="p">[<math extend="$s.go"/>]</p><p name="q">[<math extend="$t.gt"/>]</p>
expect: { showsOf: [{ name: p, shows: "[＿⟦⟧]" }, { name: q, shows: "[＿⟦⟧]" }], diagnostics: [{ level: error, marks: $s.go }, { level: error, marks: $t.gt }] }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "each error is at the tag, not at the reference, and a box is in its place, with no blank before it"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after the load (variant 1): q shows'
            - 'after the load (variant 2): p shows'
            - 'after the load (variant 2): q shows'
            - 'after the load (variant 3): p shows'
            - 'after the load (variant 3): q shows'
            - 'after the load (variant 4): p shows'
            - 'after the load (variant 4): q shows'
            - 'after the load (variant 1): no error at "$s.go"'
            - 'after the load (variant 1): unexpected error doenet-e0094 at "<math extend=\"$s.go\"/>"'
            - 'after the load (variant 1): no error at "$t.gt"'
            - 'after the load (variant 1): unexpected error doenet-e0094 at "<math extend=\"$t.gt\"/>"'
            - 'after the load (variant 2): no error at "$s.go"'
            - 'after the load (variant 2): unexpected error doenet-e0094 at "<math extend=\"$s.go\"/>"'
            - 'after the load (variant 2): no error at "$t.gt"'
            - 'after the load (variant 2): unexpected error doenet-e0094 at "<math extend=\"$t.gt\"/>"'
            - 'after the load (variant 3): no error at "$s.go"'
            - 'after the load (variant 3): unexpected error doenet-e0094 at "<math extend=\"$s.go\"/>"'
            - 'after the load (variant 3): no error at "$t.gt"'
            - 'after the load (variant 3): unexpected error doenet-e0094 at "<math extend=\"$t.gt\"/>"'
            - 'after the load (variant 4): no error at "$s.go"'
            - 'after the load (variant 4): unexpected error doenet-e0094 at "<math extend=\"$s.go\"/>"'
            - 'after the load (variant 4): no error at "$t.gt"'
            - 'after the load (variant 4): unexpected error doenet-e0094 at "<math extend=\"$t.gt\"/>"'
```

```yaml case
name: on a tag, a name that is a group of one math in one option and a group of two in an option copied from another select is an error at the reference, in every variant
principle: DIAGNOSTICS-2.7
variants: [1, 2]
doenetML: |
    <select name="s0"><option name="o"><group name="go"><math>1</math><math>2</math></group></option></select>
    <select name="s"><option><group name="go"><math>1</math></group></option><option copy="$o"/></select>
    <p name="p">[<math extend="$s.go"/>]</p>
expect: { showsOf: [{ name: p, shows: "[＿⟦⟧]" }], diagnostics: [{ level: error, marks: $s.go }] }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error is at the tag, not at the reference, and a box is in its place, with no blank before it"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after the load (variant 2): p shows'
            - 'after the load (variant 1): no error at "$s.go"'
            - 'after the load (variant 1): unexpected error doenet-e0094 at "<math extend=\"$s.go\"/>"'
            - 'after the load (variant 2): no error at "$s.go"'
            - 'after the load (variant 2): unexpected error doenet-e0094 at "<math extend=\"$s.go\"/>"'
```

```yaml case
name: on a tag, an index after a pick with an option of two maths, in an extend of a module, or after a pick with a copied option of text, is an error at the reference
principle: DIAGNOSTICS-2.7
doenetML: |
    <module name="m"><select name="s"><option><math>1</math><math>2</math></option></select></module><module name="m2" extend="$m"/>
    <select name="s0"><option name="o"><text>a</text></option></select><select name="t"><option><math>1</math></option><option copy="$o"/></select>
    <p name="p">[<math extend="$m2.s[1]"/>] [<math extend="$m2.s[2]"/>]</p><p name="q">[<math extend="$t[1]"/>]</p>
expect: { showsOf: [{ name: p, shows: "[＿⟦⟧] [＿⟦⟧]" }, { name: q, shows: "[＿⟦⟧]" }], diagnostics: [{ level: error, marks: '$m2.s[1]' }, { level: error, marks: '$m2.s[2]' }, { level: error, marks: '$t[1]' }] }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "each error is at the tag, not at the reference, and a box is in its place, with no blank before it"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: no error at "$m2.s[1]"'
            - 'after the load: no error at "$m2.s[2]"'
            - 'after the load: no error at "$t[1]"'
            - 'after the load: unexpected error doenet-e0095 at "<math extend=\"$m2.s[1]\"/>"'
            - 'after the load: unexpected error doenet-e0095 at "<math extend=\"$m2.s[2]\"/>"'
            - 'after the load: unexpected error doenet-e0095 at "<math extend=\"$t[1]\"/>"'
```

```yaml case
name: a math and a list from a name that is a math in one option and a number in the other, and a math from one that is a math in both, are made from the pick
principle: LISTS-2.5
variants: [1, 2]
doenetML: |
    <select name="s"><option><math name="go">1</math></option><option><number name="go">2</number></option></select>
    <select name="t"><option><math name="go">1</math></option><option><math name="go">2</math></option></select>
    <p name="p"><math extend="$s.go"/>|<list name="l" extend="$s.go"/>|<math extend="$t.go"/></p><p name="q">$s.go|$t.go|$l.numItems</p>
expect: { showsOf: [{ name: p, shows: "«a»|«a»|«b»" }, { name: q, shows: "«a»|«b»|1" }] }
```

```yaml case
name: a math from a name that is a math in one option and a number in the other is made from the pick, whichever is picked
principle: REFERENCES-2.2
variants: [1, 2]
doenetML: |
    <select name="s"><option><math name="go">1</math></option><option><number name="go">2</number></option></select>
    <p name="p"><math extend="$s.go"/></p><p name="q">$s.go</p>
expect: { showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "«a»" }] }
```

```yaml case
name: after an index into a repeat, a name every case of the conditional in it declares follows the case shown, with a property after it too, through a reload
principle: [LISTS-2.3, SAVING-2.1]
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <setup><repeat name="r" for="1 2" valueName="v"><conditionalContent><case condition="$b"><point name="P">($v,1)</point></case><else><point name="P">($v,5)</point></else></conditionalContent></repeat></setup>
    <p name="p">$r[1].P.y $r[2].P</p>
expect: { showsOf: [{ name: p, shows: "1 (2,1)" }] }
steps:
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "5 (2,5)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "5 (2,5)" }] } }
```

```yaml case
name: a name that is a repeat, or a select of several, in one case and one thing in the other, with a name or a property after it, is an error, as the name alone is; so is one only one of the inner cases has
principle: DIAGNOSTICS-1.1
doenetML: |
    <setup><conditionalContent name="d1"><case condition="true"><repeat name="r" for="1 2" valueName="v"><point name="P">($v,1)</point></repeat></case><else><math name="r">x</math></else></conditionalContent>
    <conditionalContent name="d2"><case condition="true"><repeat name="r" for="1 2" valueName="v"><point name="P">($v,1)</point></repeat></case><else><group name="r"><point name="P">(5,5)</point></group></else></conditionalContent>
    <conditionalContent name="d3"><case condition="true"><select name="s" numToSelect="2"><option><point>(1,1)</point></option><option><point>(2,2)</point></option></select></case><else><select name="s"><option><point>(3,3)</point></option></select></else></conditionalContent>
    <conditionalContent name="d4"><case condition="true"><conditionalContent><case condition="true"><repeat name="w" for="1 2" valueName="v"><point name="W">($v,1)</point></repeat></case><else>none</else></conditionalContent></case></conditionalContent></setup>
    <p name="p">[$d1.r.P] [$d2.r.P] [$d3.s.x] [$d4.w.W]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }]
    diagnostics: [{ level: error, marks: $d1.r.P }, { level: error, marks: $d2.r.P }, { level: error, marks: $d3.s.x }, { level: error, marks: $d4.w.W }]
```

```yaml case
name: a property after a select that picks one, or a conditional, of one point is the point's, on a tag too
principle: CHOICES-1.8
variants: [1, 2]
doenetML: |
    <setup><select name="s"><option><point name="P">(1,2)</point></option><option><point name="P">(1,4)</point></option></select><select name="s1" numToSelect="1"><option><point name="P">(1,2)</point></option></select><conditionalContent name="cc"><case condition="true"><point name="P">(5,6)</point></case></conditionalContent></setup>
    <p name="p"><math extend="$s.x"/> <math extend="$cc.x"/> $s.P.x $s1.P.x $cc.P.x $cc.x</p>
expect: { showsOf: [{ name: p, shows: "1 5 1 1 5 5" }] }
```

```yaml case
name: an extend of a sort, and a repeat of a property of several values, named in a case, are compared by their items
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><sort name="s"><math>3</math><math>1</math></sort><point name="P">(1,2)</point></setup><booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><sort name="x" extend="$s"/><sort name="y" extend="$s"/><repeat name="z" for="1 2">$P.xs</repeat></case><else><list name="x" type="text">a b</list><list name="y" type="math">5 6</list><list name="z" type="text">c d</list></else></conditionalContent>
    <p name="p">$cc.x|$cc.y|$cc.z</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|5, 6|⟦⟧" }]
    diagnostics: &d
        - { level: error, marks: $cc.x, code: doenet-e0094 }
        - { level: error, marks: $cc.z, code: doenet-e0094 }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "⟦⟧|1, 3|⟦⟧" }], diagnostics: *d } }
```

```yaml case
name: a name inside a group of several made by extend in an option is reached by both names, with a property after it too
principle: [NAMES-1.4, DIAGNOSTICS-2.3]
variants: [1, 2]
doenetML: |
    <setup><group name="g"><math name="P">1</math><math>2</math></group><group name="k"><point name="P">(1,2)</point><point>(3,4)</point></group></setup>
    <setup><select name="s"><option><group name="h" extend="$g"/></option><option><group name="h"><math name="P">1</math><math>4</math></group></option></select><select name="t"><option><group name="h" extend="$k"/></option><option><group name="h"><point name="P">(1,6)</point></group></option></select></setup>
    <p name="p">$s.h.P $t.h.P.x</p>
expect: { showsOf: [{ name: p, shows: 1 1 }] }
```

```yaml case
name: an index after a choice, a branch of which holds nothing, is a blank while that one is shown, with an info
principle: [DIAGNOSTICS-2.2, VALUES-1.7]
doenetML: <booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><group/></else></conditionalContent></setup><p name="p">[$cc[1]]</p>
expect: { showsOf: [{ name: p, shows: "[＿]" }], diagnostics: [{ level: info, marks: "$cc[1]" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[1]" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "the info goes once the index names an entry"
        fails:
            - 'no info at "$cc[1]"'
    cells:
        ref: "#5514"
        reason: "an error, which counts the empty branch as holding several"
        fails:
            - 'after the load: p shows'
            - 'no info at "$cc[1]"'
            - 'unexpected error doenet-e0095 at "$cc[1]"'
            - 'after step 1 (setBoolean): p shows'
```

```yaml case
name: an index after a select, an option of which holds nothing, has the same info in every variant, through a nested select too, and is an error where every option holds nothing
principle: [DIAGNOSTICS-1.1, DIAGNOSTICS-2.2, DIAGNOSTICS-2.7]
doenetML: &one <select name="s"><option><group/></option><option><math>(1,2)</math></option></select><p name="p">[$s[1]]</p>
expect: { diagnostics: &info [{ level: info, marks: "$s[1]" }] }
steps:
    - { do: load, variant: 2, expect: { diagnostics: *info } }
    - { do: load, doenetML: &two '<select name="s"><option><select><option/><option><math>(1,2)</math></option></select></option><option><math>(1,2)</math></option></select><p name="p">[$s[1]]</p>', expect: { diagnostics: *info } }
    - { do: load, variant: 2, doenetML: *two, expect: { diagnostics: *info } }
    - { do: load, variant: 3, doenetML: *two, expect: { diagnostics: *info } }
    - { do: load, doenetML: &three '<select name="s"><option><group/></option><option><select><option/><option><group/></option></select></option></select><p name="p">[$s[1]]</p>', expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: &err [{ level: error, marks: "$s[1]" }] } }
    - { do: load, variant: 2, doenetML: *three, expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: *err } }
expectedFailures:
    js:
        ref: "#3949, #2674"
        reason: "the info only in a variant that picks the empty option, and a warning where every option is empty"
        fails:
            - 'after the load: no info at "$s[1]"'
            - 'after step 2 (load): no info at "$s[1]"'
            - 'after step 3 (load): no info at "$s[1]"'
            - 'after step 5 (load): p shows'
            - 'after step 5 (load): no error at "$s[1]"'
            - 'after step 5 (load): unexpected warning doenet-w0188 at "$s[1]"'
            - 'after step 6 (load): p shows'
            - 'after step 6 (load): no error at "$s[1]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$s[1]"'
    cells:
        ref: "#5514"
        reason: "an error, which counts the empty option as holding several"
        fails:
            - 'after the load: no info at "$s[1]"'
            - 'after the load: unexpected error doenet-e0095 at "$s[1]"'
            - 'after step 1 (load): no info at "$s[1]"'
            - 'after step 1 (load): unexpected error doenet-e0095 at "$s[1]"'
            - 'after step 2 (load): no info at "$s[1]"'
            - 'after step 2 (load): unexpected error doenet-e0095 at "$s[1]"'
            - 'after step 3 (load): no info at "$s[1]"'
            - 'after step 3 (load): unexpected error doenet-e0095 at "$s[1]"'
            - 'after step 4 (load): no info at "$s[1]"'
            - 'after step 4 (load): unexpected error doenet-e0095 at "$s[1]"'
```

```yaml case
name: a name whose tags have values of one type, as in a list, is of that type, bare, in a list and on a tag, through a reload
principle: [REFERENCES-2.2, TYPES-2.1]
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent><case condition="$b"><sum name="m">1 2</sum><round name="n">2.4</round><pluralize name="t">cat</pluralize><not name="o">false</not><sum name="u">1 2</sum></case><else><math name="m">y</math><number name="n">7</number><text name="t">dog</text><boolean name="o">false</boolean><mean name="u">4 6</mean></else></conditionalContent></setup>
    <p name="p">$m|$n|$t|$o|$u</p><p name="q"><math>$m+1</math>|<list>$m 3</list></p><p name="r"><math extend="$m"/>|<number extend="$n"/>|<text extend="$t"/>|<boolean extend="$o"/></p>
expect: { showsOf: [{ name: p, shows: "y|7|dog|false|5" }, { name: q, shows: "y+1|y, 3" }, { name: r, shows: "y|7|dog|false" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "3|2|cats|true|3" }, { name: q, shows: "3+1|3, 3" }, { name: r, shows: "3|2|cats|true" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "3|2|cats|true|3" }, { name: q, shows: "3+1|3, 3" }, { name: r, shows: "3|2|cats|true" }] } }
expectedFailures:
    js:
        ref: "#5615"
        reason: "tags of two names are two types: an error at each"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'unexpected error doenet-e0094 at "$m"'
            - 'unexpected error doenet-e0094 at "$n"'
            - 'unexpected error doenet-e0094 at "$t"'
            - 'unexpected error doenet-e0094 at "$o"'
            - 'unexpected error doenet-e0094 at "$u"'
            - 'unexpected error doenet-e0094 at "<number extend=\"$n\"/>"'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 1 (setBoolean): r shows'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): q shows'
            - 'after step 2 (reload): r shows'
```

```yaml case
name: a latex and a text in the branches are one type, a text, by name and for a text made from the choice
principle: REFERENCES-2.2
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><latex name="x">a</latex></case><else><text name="x">b</text></else></conditionalContent></setup>
    <p name="p">$x</p><p name="q"><text extend="$x"/></p><p name="r"><text extend="$cc"/></p>
expect: { showsOf: [{ name: p, shows: b }, { name: q, shows: b }, { name: r, shows: b }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: a }, { name: q, shows: a }, { name: r, shows: a }] } }
expectedFailures:
    js:
        ref: "#5615"
        reason: "two types: an error by name"
        fails:
            - 'after the load: p shows'
            - 'unexpected error doenet-e0094 at "$x"'
            - 'after step 1 (setBoolean): p shows'
    cells:
        ref: "#5615"
        reason: "two types: an error at each"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'unexpected error doenet-e0094 at "$x"'
            - 'unexpected error doenet-e0065 at "<text extend=\"$cc\"/>"'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 1 (setBoolean): r shows'
```

```yaml case
name: a sum in one option of a select and a math in another are one type, by name in one pick and in one of several, and for a math made from the select
principle: REFERENCES-2.2
doenetML: |
    <setup><select name="s"><option><sum name="x">1 2</sum></option><option><math name="x">3</math></option></select><select name="k" numToSelect="2"><option><sum name="z">1 2</sum></option><option><math name="z">3</math></option></select></setup>
    <p name="p">$x|$s.x|$k[1].z|<math extend="$s"/></p>
variants: [1, 2]
expect: { showsOf: [{ name: p, shows: "3|3|3|3" }] }
expectedFailures:
    js:
        ref: "#5615"
        reason: "two types: an error at each name"
        fails:
            - 'after the load (variant 1): p shows'
            - 'unexpected error doenet-e0094 at "$x"'
            - 'unexpected error doenet-e0094 at "$s.x"'
            - 'unexpected error doenet-e0094 at "$k[1].z"'
            - 'after the load (variant 2): p shows'
```

```yaml case
name: a property that only one of the tags has is an error after the name, though their values are of one type, and one they share works
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent><case condition="$b"><pluralize name="t" basedOnNumber="2">cat</pluralize><round name="n" numDecimals="1">2.44</round></case><else><text name="t">mouse</text><number name="n">7</number></else></conditionalContent></setup>
    <p name="p">$t.numCharacters $n.value</p><p name="q">$t.basedOnNumber</p><p name="r">$n.numDecimals</p>
expect:
    showsOf: [{ name: p, shows: "5 7" }, { name: q, shows: "⟦⟧" }, { name: r, shows: "⟦⟧" }]
    diagnostics: [{ level: error, marks: $t.basedOnNumber }, { level: error, marks: $n.numDecimals }]
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "4 2.4" }, { name: q, shows: "⟦⟧" }, { name: r, shows: "⟦⟧" }] } }
expectedFailures:
    js:
        ref: "#5615"
        reason: "two types: an error at the shared properties too"
        fails:
            - 'after the load: p shows'
            - 'unexpected error doenet-e0094 at "$t.numCharacters"'
            - 'unexpected error doenet-e0094 at "$n.value"'
            - 'after step 1 (setBoolean): p shows'
```

```yaml case
name: a sum in one branch and a text or an angle in the other are two types, an error at the name
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent><case condition="$b"><sum name="x">1 2</sum><sum name="y">1 2</sum></case><else><text name="x">a</text><angle name="y">1</angle></else></conditionalContent></setup>
    <p name="p">$x|$y</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }]
    diagnostics: [{ level: error, marks: $x }, { level: error, marks: $y }]
```

```yaml case
principle: [CHOICES-1.5, REFERENCES-1.4]
name: an extend of a line a conditional names follows the line its case shows, a drag of it moves that line, and one that writes its first point shares the second
doenetML: |
    <booleanInput name="b"/>
    <graph>
      <conditionalContent name="cc"><case condition="$b"><line name="l" through="(1,2)"/></case><else><line name="l" through="(-5,9)"/></else></conditionalContent>
    </graph>
    <graph><line name="e" extend="$cc.l"/><line name="f" extend="$cc.l" through="(4,-2)"/></graph>
expect:
    renders: { cc.l: { points: [[-5, 9], [0, 0]] }, e: { points: [[-5, 9], [0, 0]] }, f: { points: [[4, -2], [0, 0]] } }
steps:
    - { do: drag, name: e, to: [[-4, 10], [1, 1]], expect: { renders: { cc.l: { points: [[-4, 10], [1, 1]] }, e: { points: [[-4, 10], [1, 1]] }, f: { points: [[4, -2], [1, 1]] } } } }
    - { do: setBoolean, name: b, value: true, expect: { renders: { cc.l: { points: [[1, 2], [0, 0]] }, e: { points: [[1, 2], [0, 0]] }, f: { points: [[4, -2], [0, 0]] } } } }
    - { do: drag, name: e, to: [[2, 4], [1, 2]], expect: { renders: { cc.l: { points: [[2, 4], [1, 2]] }, f: { points: [[4, -2], [1, 2]] } } } }
    - { do: setBoolean, name: b, value: false, expect: { renders: { cc.l: { points: [[-4, 10], [1, 1]] }, e: { points: [[-4, 10], [1, 1]] }, f: { points: [[4, -2], [1, 1]] } } } }
expectedFailures:
    cells:
        ref: "#5776"
        reason: "an extend with an attribute of its own is refused"
        fails:
            - "after the load: renders f: it is not drawn"
            - 'unexpected error cells-unsupported at "<line name=\"f\" extend=\"$cc.l\" through=\"(4,-2)\"/>"'
            - "after step 1 (drag): renders f: it is not drawn"
            - "after step 2 (setBoolean): renders f: it is not drawn"
            - "after step 3 (drag): renders f: it is not drawn"
            - "after step 4 (setBoolean): renders f: it is not drawn"
```

```yaml case
principle: [CHOICES-1.5, DIAGNOSTICS-2.7]
name: on a repeat, an index past the picks of a select in a case, through a copy and an iteration too, and a name no pick holds, are each an error at the reference
doenetML: |
    <setup>
        <text name="y">t</text><option name="o"><text>w</text></option><repeat name="r" for="1 2">a</repeat>
        <section name="sec"><conditionalContent name="cc"><case condition="true"><select name="s" numToSelect="2"><option><repeat name="q" for="1 2">a</repeat></option><option><repeat name="q" for="4 5">b</repeat></option></select></case><else><select name="s" numToSelect="2"><option><repeat name="q" for="4 5">b</repeat></option><option><repeat name="q" for="1 2">a</repeat></option></select></else></conditionalContent></section><section name="sec2" copy="$sec"/>
        <repeat name="outer" for="1 2"><conditionalContent name="cc"><case condition="true"><select name="s" numToSelect="2"><option><repeat name="q" for="1 2">a</repeat></option><option><repeat name="q" for="4 5">b</repeat></option></select></case></conditionalContent></repeat>
        <select name="sx" numToSelect="2"><option><section name="x"><repeat for="1 2">a</repeat></section></option><option><section name="x"><repeat for="4 5">b</repeat></section></option></select>
        <select name="su" numToSelect="2"><option copy="$o"><text>v</text></option><option><text>z</text></option></select>
        <conditionalContent><case name="k" condition="false"><text>w</text></case></conditionalContent><conditionalContent name="cu"><case copy="$k" condition="true"/><else><text>z</text></else></conditionalContent>
    </setup>
    <p><repeat extend="$sec.cc.s[3].q"/>|<repeat extend="$sec2.cc.s[3].q"/>|<repeat extend="$outer[1].cc.s[3].q"/>|<repeat extend="$sx[2].x.y"/>|<repeat extend="$su[1].r"/>|<repeat extend="$cu.r"/></p><p name="z">after</p>
expect:
    showsOf: [{ name: z, shows: after }]
    diagnostics:
        - { level: error, marks: '$sec.cc.s[3].q' }
        - { level: error, marks: '$sec2.cc.s[3].q' }
        - { level: error, marks: '$outer[1].cc.s[3].q' }
        - { level: error, marks: '$sx[2].x.y' }
        - { level: error, marks: '$su[1].r' }
        - { level: error, marks: $cu.r }
expectedFailures:
    js:
        ref: "#3906, #2674, #4744"
        reason: "warnings or nothing, not errors"
        fails:
            - 'after the load: no error at "$sec.cc.s[3].q"'
            - 'after the load: no error at "$sec2.cc.s[3].q"'
            - 'after the load: no error at "$outer[1].cc.s[3].q"'
            - 'after the load: no error at "$sx[2].x.y"'
            - 'after the load: no error at "$su[1].r"'
            - 'after the load: no error at "$cu.r"'
            - 'after the load: unexpected warning doenet-w0181 at "<repeat extend=\"$sec.cc.s[3].q\"/>"'
            - 'after the load: unexpected warning doenet-w0181 at "<repeat extend=\"$sec2.cc.s[3].q\"/>"'
            - 'after the load: unexpected warning doenet-w0181 at "<repeat extend=\"$outer[1].cc.s[3].q\"/>"'
            - 'after the load: unexpected warning doenet-w0104 at "<repeat extend=\"$sx[2].x.y\"/>"'
            - 'after the load: unexpected warning doenet-w0193 at "<repeat extend=\"$su[1].r\"/>"'
```

### CHOICES-1.8: a `<conditionalContent>` and a selection that picks one stand for what they show

**Rule.** A `<conditionalContent>`, and a selection written with no `numToSelect` or with
`numToSelect="1"`, is one shown thing: a reference to it is what it shows, and an index after it
reaches into that, as after a `<group>` of one (`$cc[2]` of a shown point `(1,2)` is `2`). Through
a branch holding several components an index is an error at load (CHOICES-1.5); through one
holding none, it names nothing. Bare text in a case is what it shows too: with `g` a
`<conditionalContent>` showing the text `20`, `<math>$g + 1</math>` is `20 + 1` and
`<when>$mi = $g</when>` compares with 20. It is not a collection, and has no `numItems` of its own:
a list it shows, or another collection, gives its own, as after a `<group>` holding one
(LISTS-2.4), so `$cc.numItems` follows what is shown. Where no branch's component has a `numItems`,
or a branch holds several components, it is an error; where every branch holds one and only some
have it, a warning, and a blank while one without it is shown (LISTS-2.4). A selection made with
`extend` or `copy` of one that picks one, writing no `numToSelect` of its own, picks one too. A
selection with any other `numToSelect`, a literal or a reference, is a collection of its picks
(LISTS-1.3). Which of these a tag is comes from what is written, never from how many things it shows
as the document runs.

A selection's options need not agree: a selection between unlike content works, and only a
reference that needs one type is checked (CHOICES-1.5, REFERENCES-2.2). A `<select>`'s `type`
only says how bare text becomes options.

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point></else></conditionalContent><p>$cc[2]</p>` | shows `[false] (3, 4) 4`. Check `b`: `[true] (1, 2) 2` |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case></conditionalContent><p>\|$cc[2]\|</p>` | shows `[false] \|＿\|`, with an info at `$cc[2]`. Check `b`: `[true] (1, 2) \|2\|`, and the info stays |
| `<select name="s"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select><p>\|$s[2]\|</p>` | shows `(«a», «b») \|«b»\|`, in every variant |
| `<select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(1,2)</point></option></select><p>\|$s[2]\|</p>` | shows `(1, 2), (1, 2) \|(1, 2)\|` |
| `<select name="s"><option><point>(1,2)</point></option><option><point>(1,2)</point></option></select><select name="t" extend="$s"/><p>\|$t[2]\|</p>` | shows `(1, 2) (1, 2) \|2\|` |
| `<conditionalContent name="cc" condition="true"><math>1</math></conditionalContent><p>$cc.numItems</p>` | shows `1` and an error box; an error at `$cc.numItems` |
| `<select><option><math>x</math></option><option><text>hi</text></option></select>` | shows `«a»`, with no diagnostic, in every variant |
| `<select name="s"><option><math>x</math></option><option><text>hi</text></option></select><math extend="$s"/>` | shows `«a»` and an error box; an error at `<math extend="$s"/>` |

**Related.** CHOICES-1.5, LISTS-1.3, LISTS-2.4, REFERENCES-2.2, VALUES-1.2.

**Status.** Known violations: #2674 (`$cc.numItems` is a warning and a blank), #5613 (the cells core:
`numItems` of a one-pick select that shows a list is an error; the JavaScript core: where only some
options hold one, the warning is only in the variants that pick another), #5628 (the cells
core: a reference to a conditional of written text has no value), #5217 (the cells core: an input
doesn't follow a conditional written in it), #5218 (the cells core refuses a conditional written in
an answer or an award), #5626 (the cells core refuses a conditional in a math when a case holds an
evaluation in an expression, or another conditional), #4876 (the cells core refuses a number that is
a `copy` of a sampler of one value), #5224 (the cells core: a selection from a sequence that picks
one has no `text`, `latex` or `math`), #5687 (the cells core: one number selected or sampled has no
`value` or `text`).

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
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (setBoolean): no info at "$cc[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$cc[2]"'
```

```yaml case
name: a collect from a conditional gathers what the case shown holds, and follows it
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><repeat name="r" for="1 2 3" valueName="v"><text>a$v</text></repeat></case><else><repeat name="r" for="4 5" valueName="v"><text>b$v</text></repeat></else></conditionalContent>
    <collect name="col" componentType="text" from="$cc"/>
    <p name="p">$col</p><p name="n"><count>$col</count></p>
expect: { showsOf: [{ name: p, shows: "b4, b5" }, { name: n, shows: "2" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "a1, a2, a3" }, { name: n, shows: "3" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "a1, a2, a3" }, { name: n, shows: "3" }] } }
```

```yaml case
name: an index after a select that picks one reaches into its pick
doenetML: <select name="s"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select><p>|$s[2]|</p>
variants: [1, 2]
expect: { shows: "(«a», «b») |«b»|" }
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
expect:
    shows: "[] a: The elephant trumpets. a1: The elephant trumpets."
    references:
        - { ref: $pa.text, value: "a: The elephant trumpets." }
        - { ref: $pa1.text, value: "a1: The elephant trumpets." }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] a: The fox jumps. a1: The fox jumps."
          references:
              - { ref: $pa.text, value: "a: The fox jumps." }
              - { ref: $pa1.text, value: "a1: The fox jumps." }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] a: The elephant trumpets. a1: The elephant trumpets."
          references:
              - { ref: $pa.text, value: "a: The elephant trumpets." }
              - { ref: $pa1.text, value: "a1: The elephant trumpets." }
    - do: load
      doenetML: |
          <setup><text name="animal1">fox</text><text name="verb1">jumps</text><text name="animal2">elephant</text><text name="verb2">trumpets</text></setup>
          <mathInput name="n" />
          <p name="pa">a: <conditionalContent name="cc"><case condition="$n > 0">The $animal1 $verb1.</case><else>The $animal2 $verb2.</else></conditionalContent></p>
          <p name="pb1">b1: <text extend="$cc[1]" /></p>
      expect:
          shows: "[] a: The elephant trumpets. b1: ＿ ⟦e0095⟧"
          references:
              - { ref: $pb1.text, value: "b1: ＿" }
          diagnostics:
              - { level: error, marks: "$cc[1]", code: doenet-e0095 }
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] a: The fox jumps. b1: ＿ ⟦e0095⟧"
          references:
              - { ref: $pb1.text, value: "b1: ＿" }
          diagnostics:
              - { level: error, marks: "$cc[1]", code: doenet-e0095 }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] a: The elephant trumpets. b1: ＿ ⟦e0095⟧"
          references:
              - { ref: $pb1.text, value: "b1: ＿" }
          diagnostics:
              - { level: error, marks: "$cc[1]", code: doenet-e0095 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it, so the text of the <p> holding it lacks the ＿"
        fails:
            - 'after step 3 (load): shows'
            - "after step 3 (load): $pb1.text is"
            - 'after step 3 (load): no error at "$cc[1]"'
            - 'after step 3 (load): unexpected error doenet-e0095 at "<text extend=\"$cc[1]\" />"'
            - 'after step 4 (typeMath): shows'
            - "after step 4 (typeMath): $pb1.text is"
            - 'after step 4 (typeMath): no error at "$cc[1]"'
            - 'after step 4 (typeMath): unexpected error doenet-e0095 at "<text extend=\"$cc[1]\" />"'
            - 'after step 5 (typeMath): shows'
            - "after step 5 (typeMath): $pb1.text is"
            - 'after step 5 (typeMath): no error at "$cc[1]"'
            - 'after step 5 (typeMath): unexpected error doenet-e0095 at "<text extend=\"$cc[1]\" />"'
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
```

```yaml case
name: content a conditional shows, beside another argument, is an error at the reference, with a blank there
principle: LISTS-1.7
doenetML: |
    <setup><function name="f" variables="x y">x+y</function></setup>
    <conditionalContent name="cc"><case condition="true"><p>hi</p></case></conditionalContent>
    <p>$$f($cc, 1) | <evaluate function="$f" input="$cc 1"/></p>
expect:
    shows: "hi ＿ + 1 ⟦⟧ | ＿ + 1 ⟦⟧"
    diagnostics:
        - { level: error, marks: "$cc", quotes: ["$cc"] }
        - { level: error, marks: "$cc", quotes: ["$cc"] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$cc"'
            - 'unexpected warning doenet-w0203 at "$cc"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$cc"'
            - 'unexpected warning doenet-w0203 at "$cc"'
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
        - { level: info, marks: "$$g($cc)", code: doenet-w0249 }
        - { level: info, marks: "<evaluate function=\"$g\" input=\"$cc\"/>", code: doenet-w0249 }
        - { level: info, marks: "$$f($cc, 7)", code: doenet-w0249 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true][false] 1, 2 3 | 3 | ＿ | ＿ | ＿"
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[false][false] 5 ＿ | ＿ | 6 | 6 | 12"
    - do: setBoolean
      name: c
      value: true
      expect:
          shows: "[false][true] ＿ | ＿ | ＿ | ＿ | ＿"
    - do: setBoolean
      name: c
      value: false
      expect:
          shows: "[false][false] 5 ＿ | ＿ | 6 | 6 | 12"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "$$g($cc)"'
            - 'no info at "<evaluate function=\"$g\" input=\"$cc\"/>"'
            - 'no info at "$$f($cc, 7)"'
            - 'after step 1 (setBoolean): no info at "$$f($cc)"'
            - 'after step 1 (setBoolean): no info at "<evaluate function=\"$f\" input=\"$cc\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$$f($cc)"'
            - 'no info at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'no info at "$$g($cc)"'
            - 'no info at "<evaluate function=\"$g\" input=\"$cc\"/>"'
            - 'no info at "$$f($cc, 7)"'
```

```yaml case
name: a conditional given to a function stands for what it shows when nested, through a reload; a case of several is an error, with a blank there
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
    shows: "[false][false] 3, 4 5 6 7 7 | 7 | ＿ ⟦⟧ | ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$mix", quotes: ["$mix"] }
        - { level: error, marks: "$mix", quotes: ["$mix"] }
        - { level: info, marks: "$$f2($cc)", code: doenet-w0249 }
        - { level: info, marks: "<evaluate function=\"$f2\" input=\"$cc\"/>", code: doenet-w0249 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true][false] 10 5 6 7 ＿ | ＿ | ＿ ⟦⟧ | ＿ ⟦⟧"
    - do: setBoolean
      name: c
      value: true
      expect:
          shows: "[true][true] 1, 2 12, 3 3 | 3 | ＿ ⟦⟧ | ＿ ⟦⟧"
    - do: reload
      expect:
          shows: "[true][true] 1, 2 12, 3 3 | 3 | ＿ ⟦⟧ | ＿ ⟦⟧"
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[false][true] 3, 4 12, 3 7 | 7 | ＿ ⟦⟧ | ＿ ⟦⟧"
expectedFailures:
    js:
        ref: "#3311, #3949"
        reason: "a warning, with no error box; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: shows'
            - 'no error at "$mix"'
            - 'no info at "$$f2($cc)"'
            - 'no info at "<evaluate function=\"$f2\" input=\"$cc\"/>"'
            - 'unexpected warning doenet-w0203 at "$mix"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (reload): shows'
            - 'after step 4 (setBoolean): shows'
    cells:
        ref: "#3311, #5180"
        reason: "a warning, with no error box; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'no error at "$mix"'
            - 'no info at "$$f2($cc)"'
            - 'no info at "<evaluate function=\"$f2\" input=\"$cc\"/>"'
            - 'unexpected warning doenet-w0203 at "$mix"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (setBoolean): shows'
            - 'after step 3 (reload): shows'
            - 'after step 4 (setBoolean): shows'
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
    shows: "1, 2 1, 2 3, 4 1, 2 12 12 q ＿ | ＿ | 3 | 7 | 7 | ＿ | ＿ ⟦⟧ | ＿ + 1 ⟦⟧ | ＿ ⟦⟧ | ＿ + 1 ⟦⟧ | ＿ + 1 ⟦⟧"
    diagnostics:
        - { level: error, marks: "$two", quotes: ["$two"] }
        - { level: error, marks: "$two", quotes: ["$two"] }
        - { level: error, marks: "$gtwo", quotes: ["$gtwo"] }
        - { level: error, marks: "$gtwo", quotes: ["$gtwo"] }
        - { level: error, marks: "$para", quotes: ["$para"] }
        - { level: warning, marks: "$$f($none, 4)", code: doenet-w0249 }
        - { level: warning, marks: "<evaluate function=\"$f\" input=\"$none 4\"/>", code: doenet-w0249 }
        - { level: warning, marks: "$$h($gr)", code: doenet-w0249 }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$two"'
            - 'no error at "$gtwo"'
            - 'no error at "$para"'
            - 'unexpected warning doenet-w0203 at "$two"'
            - 'unexpected warning doenet-w0203 at "$gtwo"'
            - 'unexpected warning doenet-w0203 at "$para"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$two"'
            - 'no error at "$gtwo"'
            - 'no error at "$para"'
            - 'unexpected warning doenet-w0203 at "$two"'
            - 'unexpected warning doenet-w0203 at "$gtwo"'
            - 'unexpected warning doenet-w0203 at "$para"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: an index after a conditional reaches into the case shown, on a tag too, through a reload; past the end the DoenetML fixes it is an error
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent><p>$cc[1]</p><p>$cc[2]</p><math extend="$cc[2]"/>
expect: { shows: "[false] ( 3, 4 ) 3 4 4" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] ( 1, 2 ) 1 2 2" }
    - do: reload
      expect: { shows: "[true] ( 1, 2 ) 1 2 2" }
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent><p>|$cc[3]|</p>
      expect:
          shows: "[false] ( 3, 4 ) | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: "$cc[3]" }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] ( 1, 2 ) | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: "$cc[3]" }
    - do: reload
      expect:
          shows: "[true] ( 1, 2 ) | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: "$cc[3]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "$cc[3], past the two coordinates every case writes, is a blank with no diagnostic"
        fails:
            - 'after step 3 (load): shows'
            - 'after step 3 (load): no error at "$cc[3]"'
            - 'after step 4 (setBoolean): shows'
            - 'after step 4 (setBoolean): no error at "$cc[3]"'
            - 'after step 5 (reload): shows'
            - 'after step 5 (reload): no error at "$cc[3]"'
```

```yaml case
name: an index after a select of one option, written with numToSelect 1 or without it, reaches into its pick
variants:
    - 1
doenetML: <select name="s" numToSelect="1"><option><point>(3,4)</point></option></select><p>$s</p><p>$s[1]</p><p>$s[2]</p>
expect: { shows: "( 3, 4 ) ( 3, 4 )34" }
steps:
    - do: load
      doenetML: <select name="s"><option><point>(3,4)</point></option></select><p>$s</p><p>$s[1]</p><p>$s[2]</p>
      expect: { shows: "( 3, 4 ) ( 3, 4 )34" }
```

```yaml case
principle: LISTS-1.3
name: a select of several is indexed by pick and has numItems
doenetML: <select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select><p>|$s[1]$s[2]|</p><p>$s.numItems</p>
expect: { shows: "«a», «b» | «a» «b» | 2" }
```

```yaml case
principle: LISTS-2.4
name: an index after a group holding a reference to a conditional or a one-pick select reaches into what it shows
doenetML: <conditionalContent name="cc"><case condition="true"><math>(1,2)</math></case></conditionalContent><select name="s"><option><math>(3,4)</math></option></select><group name="g">$cc</group><group name="h">$s</group><p>$g[1] $g[2] $h[1] $h[2]</p>
expect: { shows: "( 1, 2 ) ( 3, 4 ) ( 1, 2 ) ( 3, 4 ) 1 2 3 4" }
```

```yaml case
principle: REFERENCES-1.9
name: an index after a conditional whose case holds a repeat is an iteration, and a repeat cannot be made from it
doenetML: <conditionalContent name="cc"><case condition="true"><repeat for="5 6" valueName="v"><math>$v</math></repeat></case></conditionalContent><p>$cc[2]</p><repeat name="e" extend="$cc[1]"/>
expect:
    shows: "5, 6 6 ⟦e0071⟧"
    diagnostics:
        - { level: error, marks: '<repeat name="e" extend="$cc[1]"/>', quotes: ["$cc[1]", "<repeat>"], code: doenet-e0071 }
```

```yaml case
principle: REFERENCES-2.2
name: a list in a case is indexed by its entries, and a math cannot be made from the conditional
doenetML: <conditionalContent name="cc"><case condition="true"><list>1 2</list></case></conditionalContent><math extend="$cc"/><math extend="$cc[2]"/>
expect:
    shows: "1, 2 ⟦e0064⟧ 2"
    diagnostics:
        - { level: error, marks: <math extend="$cc"/>, quotes: ["$cc", "<math>"], code: doenet-e0064 }
```

```yaml case
name: a conditional of written numbers is its number in a math, a number, an award and a condition
principle: REFERENCES-1.3
doenetML: |
    <number name="n">2</number>
    <conditionalContent name="g" hide><case condition="$n > 1">20</case><else>30</else></conditionalContent>
    <p name="p"><math>$g + 1</math> <number>$g</number></p>
    <answer name="a1"><mathInput name="i1"/><award>$g</award></answer>
    <mathInput name="i2"/><answer name="a2"><award><when>$i2 = $g</when></award></answer>
    <p name="q">$a1.creditAchieved $a2.creditAchieved</p>
expect:
    showsOf: [{ name: p, shows: "20 + 1 20" }]
steps:
    - { do: typeMath, name: i1, value: "20", expect: {} }
    - { do: submit, name: a1, expect: { showsOf: [{ name: q, shows: "1 0" }] } }
    - { do: typeMath, name: i2, value: "20", expect: {} }
    - { do: submit, name: a2, expect: { showsOf: [{ name: q, shows: "1 1" }] } }
expectedFailures:
    cells:
        ref: "#5628"
        reason: "a reference to the conditional has no value"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning doenet-w0203 at "$g"'
            - 'after the load: unexpected error cells-no-default-prop at "<when>'
            - 'after step 1 (typeMath): unexpected warning doenet-w0203 at "$g"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<when>'
            - "after step 2 (submit): q shows"
            - 'after step 2 (submit): unexpected warning doenet-w0203 at "$g"'
            - 'after step 2 (submit): unexpected error cells-no-default-prop at "<when>'
            - 'after step 3 (typeMath): unexpected warning doenet-w0203 at "$g"'
            - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<when>'
            - "after step 4 (submit): Error: the cells bridge has no renderer action _error.submitAnswer"
```

```yaml case
principle:
    - REFERENCES-2.2
    - DIAGNOSTICS-2.6
name: a boolean made from an index after a conditional of maths is an error decided at load, kept after a change and a reload
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent><boolean extend="$cc[1]"/>
expect:
    shows: "[false] ( 3, 4 ) ⟦e0065⟧"
    diagnostics:
        - { level: error, marks: '<boolean extend="$cc[1]"/>', quotes: ["$cc[1]", "<boolean>"], code: doenet-e0065 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] ( 1, 2 ) ⟦e0065⟧"
          diagnostics:
              - { level: error, marks: '<boolean extend="$cc[1]"/>', quotes: ["$cc[1]", "<boolean>"], code: doenet-e0065 }
    - do: reload
      expect:
          shows: "[true] ( 1, 2 ) ⟦e0065⟧"
          diagnostics:
              - { level: error, marks: '<boolean extend="$cc[1]"/>', quotes: ["$cc[1]", "<boolean>"], code: doenet-e0065 }
```

```yaml case
principle:
    - LISTS-1.3
    - NAMES-1.3
name: "a one-pick chooser of values stands for its value: an index after it and its numItems are errors; one picking several is a collection"
doenetML: <selectFromSequence name="s" from="5" to="5"/><p>$s</p><p>|$s[1]|</p><p>|$s.numItems|</p>
expect:
    shows: "55 | ⟦⟧ | | ⟦⟧ |"
    diagnostics:
        - { level: error, marks: "$s[1]" }
        - { level: error, marks: $s.numItems }
steps:
    - do: load
      doenetML: <selectFromSequence name="s" from="5" to="6" numToSelect="2"/><p>$s[1]</p><p>$s.numItems</p>
      expect: { shows: "«a», «b» «a» 2" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "$s[1] and $s.numItems are warnings (w0100, w0104) and blanks, not errors"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$s[1]"'
            - 'after the load: no error at "$s.numItems"'
            - 'after the load: unexpected warning doenet-w0100 at "$s[1]"'
            - 'after the load: unexpected warning doenet-w0104 at "$s.numItems"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a conditional and a one-pick select have no numItems
doenetML: <conditionalContent name="cc"><case condition="true"><math>(1,2)</math></case></conditionalContent><select name="s"><option><math>3</math></option></select><p>|$cc.numItems|</p><p>|$s.numItems|</p>
expect:
    shows: "( 1, 2 ) 3 | ⟦⟧ | | ⟦⟧ |"
    diagnostics:
        - { level: error, marks: $cc.numItems }
        - { level: error, marks: $s.numItems }
expectedFailures:
    js:
        ref: "#2674"
        reason: "warnings (w0104) and blanks, not errors"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$cc.numItems"'
            - 'after the load: no error at "$s.numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$cc.numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$s.numItems"'
```

```yaml case
principle:
    - COPIES-1.1
    - LISTS-1.3
name: a copy of a select picks as many as its own numToSelect says, else as many as its source
doenetML: <select name="s"><option><math>1</math></option><option><math>2</math></option></select><select name="s2" copy="$s" numToSelect="2"/><selectFromSequence name="q" from="1" to="5"/><selectFromSequence name="q2" copy="$q" numToSelect="3"/><p>$s2.numItems</p><p>$q2.numItems</p><p>$q2[2]</p>
expect: { shows: "«a» «b», «c» «d» «e», «f», «g» 2 3 «f»" }
steps:
    - do: load
      doenetML: <select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select><select name="s2" copy="$s" numToSelect="1"/><p>|$s2.numItems|</p>
      expect:
          shows: "«h», «i» «j» | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: $s2.numItems }
    - do: load
      doenetML: <select name="s"><option><math>1</math></option></select><select name="s2" copy="$s"/><p>|$s2.numItems|</p>
      expect:
          shows: "11 | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: $s2.numItems }
expectedFailures:
    js:
        ref: "#2674"
        reason: "$s2.numItems of a copy that picks one is a warning (w0104) and a blank, not an error"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$s2.numItems"'
            - 'after step 1 (load): unexpected warning doenet-w0104 at "$s2.numItems"'
            - 'after step 2 (load): shows'
            - 'after step 2 (load): no error at "$s2.numItems"'
            - 'after step 2 (load): unexpected warning doenet-w0104 at "$s2.numItems"'
```

```yaml case
principle: LISTS-1.3
name: a copy of a select that picks one of its lists is that list where it is read, and one that picks several is a collection of lists
doenetML: |
    <setup><select name="s"><option><list>1 2</list></option><option><list>1 2</list></option></select><select name="c" copy="$s"/><select name="d" copy="$s" numToSelect="2"/></setup>
    <p name="p">$c[2]|<list name="l">$c 3</list>|$l.numItems|$d.numItems|$d[2]</p>
expect: { showsOf: [{ name: p, shows: "2|1, 2, 3|3|2|1, 2" }] }
```

```yaml case
principle:
    - REFERENCES-1.9
    - COPIES-1.1
name: an extend or a copy of a select that picks one picks one, and has no numItems, through a reload
doenetML: <select name="s"><option><point>(1,2)</point></option></select><select name="s2" extend="$s"/><select name="s3" copy="$s2"/><p>$s2</p><p>$s2[1]</p><p>$s2[2]</p><p>$s3[1]</p>
expect: { shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 ) ( 1, 2 ) 1 2 1" }
steps:
    - do: reload
      expect: { shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 ) ( 1, 2 ) 1 2 1" }
    - do: load
      doenetML: <select name="s"><option><point>(1,2)</point></option></select><select name="s2" copy="$s"/><select name="s3" copy="$s2"/><p>$s2</p><p>$s2[1]</p><p>$s2[2]</p><p>$s3[1]</p>
      expect: { shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 ) ( 1, 2 ) 1 2 1" }
    - do: reload
      expect: { shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 ) ( 1, 2 ) 1 2 1" }
    - do: load
      doenetML: <select name="s"><option><point>(1,2)</point></option></select><select name="s2" extend="$s"/><select name="s3" copy="$s2"/><p>|$s2.numItems|</p>
      expect:
          shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 ) | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: $s2.numItems }
    - do: reload
      expect:
          shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 ) | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: $s2.numItems }
    - do: load
      doenetML: <select name="s"><option><point>(1,2)</point></option></select><select name="s2" copy="$s"/><select name="s3" copy="$s2"/><p>|$s2.numItems|</p>
      expect:
          shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 ) | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: $s2.numItems }
    - do: reload
      expect:
          shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 ) | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: $s2.numItems }
expectedFailures:
    js:
        ref: "#2674"
        reason: "$s2.numItems is a warning (w0104) and a blank, not an error"
        fails:
            - 'after step 4 (load): shows'
            - 'after step 4 (load): no error at "$s2.numItems"'
            - 'after step 4 (load): unexpected warning doenet-w0104 at "$s2.numItems"'
            - 'after step 5 (reload): shows'
            - 'after step 5 (reload): no error at "$s2.numItems"'
            - 'after step 5 (reload): unexpected warning doenet-w0104 at "$s2.numItems"'
            - 'after step 6 (load): shows'
            - 'after step 6 (load): no error at "$s2.numItems"'
            - 'after step 6 (load): unexpected warning doenet-w0104 at "$s2.numItems"'
            - 'after step 7 (reload): shows'
            - 'after step 7 (reload): no error at "$s2.numItems"'
            - 'after step 7 (reload): unexpected warning doenet-w0104 at "$s2.numItems"'
```

```yaml case
principle:
    - REFERENCES-1.9
    - COPIES-1.1
    - NAMES-1.3
name: "an extend or a copy of a one-pick chooser of values stands for its value: an index after it is an error"
doenetML: <selectFromSequence name="a" from="5" to="5"/><selectFromSequence name="a2" extend="$a"/><selectFromSequence name="a3" copy="$a"/><p>$a2 $a3</p>
expect: { shows: "5 5 5 5 5" }
steps:
    - do: load
      doenetML: <selectFromSequence name="a" from="5" to="5"/><selectFromSequence name="a2" extend="$a"/><selectFromSequence name="a3" copy="$a"/><p>|$a2[1]|$a3[1]|</p>
      expect:
          shows: "5 5 5 | ⟦⟧ | ⟦⟧ |"
          diagnostics:
              - { level: error, marks: "$a2[1]" }
              - { level: error, marks: "$a3[1]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "warnings (w0100) and blanks, not errors"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$a2[1]"'
            - 'after step 1 (load): no error at "$a3[1]"'
            - 'after step 1 (load): unexpected warning doenet-w0100 at "$a2[1]"'
            - 'after step 1 (load): unexpected warning doenet-w0100 at "$a3[1]"'
```

```yaml case
principle:
    - CHOICES-1.5
    - REFERENCES-1.9
    - COPIES-1.1
name: an index after an extend or a copy of a select is decided at load from its source's options
doenetML: <select name="s"><option><point>(1,2)</point></option><option><text>hi</text></option></select><select name="s2" extend="$s"/><select name="s3" copy="$s"/><p>$s2[1]</p><p>$s3[1]</p>
expect:
    shows: "«a» «a» «b» ⟦e0095⟧ ⟦e0095⟧"
    diagnostics:
        - { level: error, marks: "$s2[1]", quotes: ["$s2[1]", "`s2`", "<point>", "<text>"], code: doenet-e0095 }
        - { level: error, marks: "$s3[1]", quotes: ["$s3[1]", "`s3`", "<point>", "<text>"], code: doenet-e0095 }
steps:
    - do: load
      doenetML: <select name="s"><option><point>(1,2)</point></option><option><text>hi</text></option></select><select name="s2" extend="$s"/><math extend="$s2[1]"/>
      expect:
          shows: "«c» «c» ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$s2[1]", quotes: ["$s2[1]", "`s2`", "<point>", "<text>"], code: doenet-e0095 }
    - do: load
      doenetML: <select name="s"><option><point>(1,2)</point></option><option><text>hi</text></option></select><select name="s2" copy="$s"/><math extend="$s2[1]"/>
      expect:
          shows: "«d» «e» ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$s2[1]", quotes: ["$s2[1]", "`s2`", "<point>", "<text>"], code: doenet-e0095 }
expectedFailures:
    js:
        ref: "#3886, #2674"
        reason: "the error of a reference on a tag is marked at the tag, and the tag is an error box, not a blank with the box after it"
        fails:
            - 'after step 1 (load): shows'
            - 'after step 1 (load): no error at "$s2[1]"'
            - 'after step 1 (load): unexpected error doenet-e0095 at "<math extend=\"$s2[1]\"/>"'
            - 'after step 2 (load): shows'
            - 'after step 2 (load): no error at "$s2[1]"'
            - 'after step 2 (load): unexpected error doenet-e0095 at "<math extend=\"$s2[1]\"/>"'
```

```yaml case
principle:
    - CHOICES-1.5
    - DIAGNOSTICS-2.3
name: a name some option lacks, or of different types, after an extend of a select, is named after the extend
doenetML: <select name="s"><option><math name="x">1</math><math name="y">2</math></option><option><text name="x">t</text></option></select><select name="s2" extend="$s"/><p>$s2.x</p><p>$s2.y</p>
expect:
    shows: "«a» «a» ⟦e0094⟧ ⟦e0093⟧"
    diagnostics:
        - { level: error, marks: $s2.x, quotes: ["$s2.x", "`s2`"], code: doenet-e0094 }
        - { level: error, marks: $s2.y, quotes: ["$s2.y", "`s2`"], code: doenet-e0093 }
```

```yaml case
principle:
    - CHOICES-1.5
    - DIAGNOSTICS-2.3
name: through a group holding a select or its extend, the message names the select or the extend
doenetML: <select name="s"><option><math name="x">1</math><math name="y">2</math></option><option><text name="x">t</text></option></select><select name="s2" extend="$s"/><group name="g">$s</group><group name="h"><group extend="$s2"/></group><p>$g.x</p><p>$g.y</p><p>$h.x</p>
expect:
    shows: "«a» «a» «a» «a» ⟦e0094⟧ ⟦e0093⟧ ⟦e0094⟧"
    diagnostics:
        - { level: error, marks: $g.x, quotes: ["$g.x", "`s`"], code: doenet-e0094 }
        - { level: error, marks: $g.y, quotes: ["$g.y", "`s`"], code: doenet-e0093 }
        - { level: error, marks: $h.x, quotes: ["$h.x", "`s2`"], code: doenet-e0094 }
```

```yaml case
principle:
    - COPIES-1.1
    - LISTS-1.3
name: a copy of a copy picking several is a collection
doenetML: <select name="s"><option><math>1</math></option><option><math>2</math></option></select><select name="s2" copy="$s" numToSelect="2"/><select name="s3" copy="$s2"/><p>$s3.numItems</p><p>|$s3[2]|</p>
expect: { shows: "«a» «b», «c» «d», «e» 2 | «e» |" }
```

```yaml case
principle:
    - CHOICES-1.5
    - DIAGNOSTICS-2.6
name: an index after a copy written with numToSelect 1 of a select of several is decided at load, through a reload
doenetML: <select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><text>hi</text></option></select><select name="s2" copy="$s" numToSelect="1"/><p>$s2[1]</p><point name="P" extend="$s2[1]"/>
expect:
    diagnostics:
        - { level: error, marks: "$s2[1]", code: doenet-e0095 }
        - { level: error, marks: "$s2[1]", code: doenet-e0095 }
steps:
    - do: reload
      expect:
          diagnostics:
              - { level: error, marks: "$s2[1]", code: doenet-e0095 }
              - { level: error, marks: "$s2[1]", code: doenet-e0095 }
expectedFailures:
    js:
        ref: "#3886"
        reason: "the error of a reference on a tag is marked at the tag"
        fails:
            - 'after the load: no error at "$s2[1]"'
            - 'after the load: unexpected error doenet-e0095 at "<point name=\"P\" extend=\"$s2[1]\"/>"'
            - 'after step 1 (reload): no error at "$s2[1]"'
            - 'after step 1 (reload): unexpected error doenet-e0095 at "<point name=\"P\" extend=\"$s2[1]\"/>"'
```

```yaml case
name: a tag made from a conditionalContent one of whose branches holds two components is an error, though another branch is empty
principle: REFERENCES-2.2
doenetML: |
    <setup><conditionalContent name="cc"><case condition="true"/><else><math>1</math><math>2</math></else></conditionalContent><conditionalContent name="cd"><case condition="true"><math>1</math><math>2</math></case><else/></conditionalContent></setup><p name="p"><math extend="$cc"/>|<math extend="$cd"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }], diagnostics: [{ level: error, marks: '<math extend="$cc"/>' }, { level: error, marks: '<math extend="$cd"/>' }] }
```

```yaml case
name: a literal index past the picks of a select whose count is written is an error, bare or on a tag
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">2</math></option></select></setup><p name="p">$s[3]|$s[3].x</p><p><math extend="$s[3]"/>|<math extend="$s[3].x"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }], diagnostics: [{ level: error, marks: "$s[3]" }, { level: error, marks: "$s[3]" }, { level: error, marks: "$s[3].x" }, { level: error, marks: "$s[3].x" }] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$s[3]"'
            - 'after the load: no error at "$s[3].x"'
            - 'after the load: unexpected warning doenet-w0181 at "<math extend=\"$s[3]\"/>"'
            - 'after the load: unexpected warning doenet-w0181 at "<math extend=\"$s[3].x\"/>"'
            - 'after the load: unexpected warning doenet-w0181 at "$s[3]"'
            - 'after the load: unexpected warning doenet-w0181 at "$s[3].x"'
```

```yaml case
name: an index after a selection or a sampler that picks one number or text is an index into it, an error, and a value typed into an input bound to one changes nothing
principle: [NAMES-1.3, DIAGNOSTICS-2.7]
doenetML: |
    <setup><selectFromSequence name="s1" from="4" to="4"/><selectFromSequence name="s2" type="letters" from="d" to="d"/><selectPrimeNumbers name="s3" from="7" to="7"/><selectRandomNumbers name="s4" type="discreteUniform" from="4" to="4"/><sampleRandomNumbers name="s5" type="discreteUniform" from="4" to="4"/><samplePrimeNumbers name="s6" from="7" to="7"/></setup>
    <p name="p">$s1|$s2|$s3|$s4|$s5|$s6</p><p name="q">$s1[1]|$s2[1]|$s3[1]|$s4[1]|$s5[1]|$s6[1]</p><mathInput name="w" bindValueTo="$s1[1]"/><mathInput name="free"/>
expect:
    showsOf:
        - { name: p, shows: '4|d|7|4|4|7' }
        - { name: q, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
    diagnostics: &d
        - { level: error, marks: '$s1[1]' }
        - { level: error, marks: '$s2[1]' }
        - { level: error, marks: '$s3[1]' }
        - { level: error, marks: '$s4[1]' }
        - { level: error, marks: '$s5[1]' }
        - { level: error, marks: '$s6[1]' }
        - { level: error, marks: '$s1[1]' }
steps:
    - { do: typeMath, name: w, value: '17', expect: { showsOf: [{ name: p, shows: '4|d|7|4|4|7' }], diagnostics: *d } }
    - { do: typeMath, name: free, value: '5', expect: { showsOf: [{ name: free, shows: '[5]' }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$s1[1]"'
            - 'after the load: no error at "$s2[1]"'
            - 'after the load: no error at "$s3[1]"'
            - 'after the load: no error at "$s4[1]"'
            - 'after the load: no error at "$s5[1]"'
            - 'after the load: no error at "$s6[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s1[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s2[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s3[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s4[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s5[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "$s6[1]"'
            - 'after step 1 (typeMath): no error at "$s1[1]"'
            - 'after step 1 (typeMath): no error at "$s2[1]"'
            - 'after step 1 (typeMath): no error at "$s3[1]"'
            - 'after step 1 (typeMath): no error at "$s4[1]"'
            - 'after step 1 (typeMath): no error at "$s5[1]"'
            - 'after step 1 (typeMath): no error at "$s6[1]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0100 at "$s1[1]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0100 at "$s2[1]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0100 at "$s3[1]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0100 at "$s4[1]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0100 at "$s5[1]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0100 at "$s6[1]"'
            - 'after step 2 (typeMath): no error at "$s1[1]"'
            - 'after step 2 (typeMath): no error at "$s2[1]"'
            - 'after step 2 (typeMath): no error at "$s3[1]"'
            - 'after step 2 (typeMath): no error at "$s4[1]"'
            - 'after step 2 (typeMath): no error at "$s5[1]"'
            - 'after step 2 (typeMath): no error at "$s6[1]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0100 at "$s1[1]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0100 at "$s2[1]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0100 at "$s3[1]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0100 at "$s4[1]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0100 at "$s5[1]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0100 at "$s6[1]"'
```

```yaml case
principle: REFERENCES-2.2
name: 'a copy of a select with a count of its own picks as many: one pick of a select of several makes a math, and several picks, or a pick of several components, make none'
doenetML: |
    <select name="s" numToSelect="2"><option><math>1</math></option><option><math>1</math></option><option><math>1</math></option></select><select name="t" copy="$s" numToSelect="1"/><math name="m" extend="$t"/>
expect:
    shows: "1, 1 1 1"
steps:
    - do: load
      doenetML: |
          <select name="s"><option><math>1</math></option><option><math>1</math></option></select><select name="t" copy="$s" numToSelect="2"/><math name="m" extend="$t"/>
      expect:
          shows: "1 1, 1 ⟦⟧"
          diagnostics:
              - { level: error, marks: '<math name="m" extend="$t"/>', code: doenet-e0064 }
    - do: load
      doenetML: |
          <select name="s" numToSelect="2"><option><math>1</math><math>1</math></option><option><math>1</math><math>1</math></option></select><select name="t" copy="$s" numToSelect="1"/><math name="m" extend="$t"/>
      expect:
          shows: "1 1, 1 1 1 1 ⟦⟧"
          diagnostics:
              - { level: error, marks: '<math name="m" extend="$t"/>', code: doenet-e0064 }
```

```yaml case
name: a tag made from a one-pick select or a conditional whose branch holds a setup and one component is made from that component
doenetML: |
    <select name="s"><option><setup><number name="n">3</number></setup><math>x+$n</math></option></select><math name="m" extend="$s"/>
expect:
    shows: "x + 3 x + 3"
steps:
    - do: load
      doenetML: |
          <conditionalContent name="s"><case condition="true"><setup><number name="n">3</number></setup><math>x+$n</math></case></conditionalContent><math name="m" extend="$s"/>
      expect:
          shows: "x + 3 x + 3"
```

```yaml case
name: 'an index after a one-pick select passes into an option that is an extend of a group holding one component; with unique variants, the two variants pick the two options'
doenetML: |
    <setup><group name="g2"><math>(3,4)</math></group></setup><select name="s"><option><math>(1,2)</math></option><option><group extend="$g2"/></option></select>
    <p name="p">[$s[2]]</p>
expect:
    shows: "(«a», «b») [«b»]"
steps:
    - do: load
      doenetML: |
          <setup><group name="g2"><math>(3,4)</math></group></setup><select name="s"><option><math>(1,2)</math></option><option><group extend="$g2"/></option></select>
          <p name="p">[$s[2]]</p>
      variant: 2
      expect:
          shows: "(«≠a», «c») [«c»]"
```

```yaml case
principle: DIAGNOSTICS-2.7
name: 'an index after a one-pick select or a conditional reaches into the one repeat or list its branch holds, written there, by reference, beside a setup or named through a composite; past an end the DoenetML fixes, an error'
doenetML: |
    <select name="s">
      <option><repeatForSequence length="3" valueName="v"><number>2$v</number></repeatForSequence></option>
    </select>
    <p name="p">[$s[2]] [$s[3]]</p>
expect:
    showsOf:
        - { name: p, shows: "[4] [6]" }
steps:
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list><repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat></setup><select name="s"><option><list extend="$nl"/></option></select><p name="p">[$s[1]] [$s[2]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[a] [b]" }
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list><repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat></setup><select name="s"><option>$nl</option></select><p name="p">[$s[1]] [$s[2]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[a] [b]" }
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list><repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat></setup><select name="s"><option>$rp</option></select><p name="p">[$s[1]] [$s[2]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[1] [2]" }
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list><repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat></setup><select name="s"><option>$nl</option></select><p name="p">[$s[4]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[4]' }
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list><repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat></setup><select name="s"><option>$rp</option></select><p name="p">[$s[3]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[3]', quotes: ['$s[3]', '<repeat>', '2 iterations'], code: doenet-w0181 }
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list></setup><select name="s"><option><setup><number name="n">5</number></setup>$nl</option></select><p name="p">[$s[1]] [$s[2]] [$s[4]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[a] [b] [⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[4]' }
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list></setup><select name="s"><option>$nl<setup><number name="n">5</number></setup></option></select><p name="p">[$s[2]] [$s[4]] [$s[4].n]</p>
      expect:
          showsOf:
              - { name: p, shows: "[b] [⟦⟧] [⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$s[4]' }
              - { level: error, marks: '$s[4].n' }
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list><repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat></setup><conditionalContent name="g"><case condition="true">$nl</case></conditionalContent><p name="p">[$g[2]] [$g[5]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[b] [⟦⟧]" }
          diagnostics:
              - { level: error, marks: '$g[5]' }
    - do: load
      doenetML: |
          <repeatForSequence name="ls" length="2" valueName="v"><list name="m" type="math">$v 7</list></repeatForSequence><select name="s"><option>$ls[2].m</option></select><p name="p">[$s[1]] [$s[2]]</p>
      expect:
          showsOf:
              - { name: p, shows: "[2] [7]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, or nothing, with a blank, where the DoenetML proves the reference names nothing: not an error"
        fails:
            - 'after step 4 (load): p shows'
            - 'after step 4 (load): no error at "$s[4]"'
            - 'after step 5 (load): p shows'
            - 'after step 5 (load): no error at "$s[3]" quoting ["$s[3]","<repeat>","2 iterations"]'
            - 'after step 5 (load): unexpected warning doenet-w0181 at "$s[3]": `$s[3]`: the `<repeat>` made only 2 iterations.'
            - 'after step 6 (load): p shows'
            - 'after step 6 (load): no error at "$s[4]"'
            - 'after step 7 (load): p shows'
            - 'after step 7 (load): no error at "$s[4]"'
            - 'after step 7 (load): no error at "$s[4].n"'
            - 'after step 8 (load): p shows'
            - 'after step 8 (load): no error at "$g[5]"'
```

```yaml case
name: numItems after a one-pick select, or after an extend or a copy of it, that shows a list is the list's, through a reload
doenetML: |
    <setup><select name="s"><option><list>1 2</list></option><option><list>3 4</list></option></select><select name="e" extend="$s"/><select name="c" copy="$s"/><select name="k"><option><select numToSelect="3"><option>a</option><option>b</option><option>c</option></select></option></select></setup>
    <p name="p">$s.numItems $e.numItems $c.numItems $k.numItems</p>
variants: [1, 2]
expect: { showsOf: [{ name: p, shows: "2 2 2 3" }] }
steps:
    - { do: reload, expect: { showsOf: [{ name: p, shows: "2 2 2 3" }] } }
expectedFailures:
    cells:
        ref: "#5613"
        reason: "an error at each"
        fails:
            - 'after the load (variant 1): p shows'
            - 'unexpected error doenet-e0106 at "$s.numItems"'
            - 'unexpected error doenet-e0106 at "$e.numItems"'
            - 'unexpected error doenet-e0106 at "$c.numItems"'
            - 'unexpected error doenet-e0106 at "$k.numItems"'
            - 'after step 1 (reload) (variant 1): p shows'
            - 'after the load (variant 2): p shows'
            - 'after step 1 (reload) (variant 2): p shows'
```

```yaml case
name: numItems after a conditional that shows a list, of any type, written there or by reference, or another collection, is that of what is shown, through a reload
principle: LISTS-2.4
doenetML: |
    <booleanInput name="b"/><setup><list name="l">1 2 3 4</list>
    <conditionalContent name="cc"><case condition="$b"><list>5 6</list></case><else><list type="text">a b c</list></else></conditionalContent>
    <conditionalContent name="dd"><case condition="$b"><repeat for="1 2" valueName="v"><math>$v</math></repeat></case><else><sequence length="5"/></else></conditionalContent>
    <conditionalContent name="ee"><case condition="$b">$l</case><else><list>7</list></else></conditionalContent></setup>
    <p name="p">$cc.numItems $dd.numItems</p><p name="q">$ee.numItems</p>
expect: { showsOf: [{ name: p, shows: "3 5" }, { name: q, shows: "1" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "2 2" }, { name: q, shows: "4" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "2 2" }, { name: q, shows: "4" }] } }
expectedFailures:
    cells:
        ref: "#5613"
        reason: "an error where a case holds a reference to a list"
        fails:
            - 'after the load: q shows'
            - 'unexpected error doenet-w0104 at "$ee.numItems"'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 2 (reload): q shows'
```

```yaml case
name: numItems where only some branches hold a list is a warning, and a blank while another is shown; after an iteration that holds a list it is the list's
principle: LISTS-2.4
doenetML: |
    <booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><list>5 6</list></case><else><math>7</math></else></conditionalContent>
    <repeat name="r" for="1" valueName="v"><list>1 2 3</list></repeat></setup>
    <p name="p">$cc.numItems</p><p name="q">$r.numItems $r[1].numItems</p>
expect:
    showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "1 3" }]
    diagnostics: [{ level: warning, marks: $cc.numItems }]
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "2" }, { name: q, shows: "1 3" }] } }
```

```yaml case
name: numItems after a one-pick select, only some options of which hold a list, is a warning in every variant, and a blank where another is picked
principle: [LISTS-2.4, DIAGNOSTICS-1.1]
doenetML: |
    <variantControl uniqueVariants="false" numVariants="2" variantNames="a b"/><setup><select name="s"><option selectForVariants="a"><list>1 2</list></option><option selectForVariants="b"><math>3</math></option></select></setup>
    <p name="p">$s.numItems</p>
expect:
    showsOf: [{ name: p, shows: "2" }]
    diagnostics: [{ level: warning, marks: $s.numItems }]
steps:
    - do: load
      variant: 2
      expect:
          showsOf: [{ name: p, shows: "＿" }]
          diagnostics: [{ level: warning, marks: $s.numItems }]
expectedFailures:
    js:
        ref: "#5613"
        reason: "no warning in the variant that picks the list"
        fails:
            - 'no warning at "$s.numItems"'
    cells:
        ref: "#5613"
        reason: "an error, whichever is picked"
        fails:
            - 'after the load: p shows'
            - 'no warning at "$s.numItems"'
            - 'unexpected error doenet-e0106 at "$s.numItems"'
            - 'after step 1 (load): p shows'
```

---

```yaml case
name: an index after a conditional whose cases hold texts is an error, bare and on a tag, through a change and a reload
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><text>hi</text></case><else><text>bye</text></else></conditionalContent><p>$cc[1]</p>
expect:
    shows: "[false] bye ⟦⟧"
    diagnostics: [{ level: error, marks: "$cc[1]", quotes: ["$cc[1]"] }]
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] hi ⟦⟧"
          diagnostics: [{ level: error, marks: "$cc[1]", quotes: ["$cc[1]"] }]
    - do: reload
      expect:
          shows: "[true] hi ⟦⟧"
          diagnostics: [{ level: error, marks: "$cc[1]", quotes: ["$cc[1]"] }]
    - do: load
      doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><text>hi</text></case><else><text>bye</text></else></conditionalContent><point extend="$cc[1]"/>
      expect:
          shows: "[false] bye ＿ ⟦⟧"
          diagnostics: [{ level: error, marks: "$cc[1]", quotes: ["$cc[1]"] }]
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "an index into a text is a warning, not an error, a blank, not an error box; on a point it is marked at the tag, and the point is (0, 0)"
        fails:
            - 'after the load: shows'
            - 'no error at "$cc[1]" quoting ["$cc[1]"]'
            - 'unexpected warning doenet-w0100 at "$cc[1]"'
            - 'after step 1 (setBoolean): shows'
            - 'after step 2 (reload): shows'
            - 'after step 3 (load): shows'
            - 'after step 3 (load): unexpected warning doenet-w0100 at "<point extend=\"$cc[1]\"/>"'
```

```yaml case
name: on a tag, an index past what a pick of one math holds is an error at the reference
principle: DIAGNOSTICS-2.7
doenetML: |
    <select name="s"><option><math>x</math></option></select>
    <p name="p">[<math extend="$s[2]"/>]</p>
expect: { showsOf: [{ name: p, shows: "[＿⟦⟧]" }], diagnostics: [{ level: error, marks: '$s[2]' }] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a blank with an info (w0100) at the tag, not an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$s[2]"'
            - 'after the load: unexpected info doenet-w0100 at "<math extend=\"$s[2]\"/>"'
```

```yaml case
principle: ANSWERS-1.1
name: an award that is a selection of numbers gives credit for the number selected, and not for it times a letter
doenetML: |
    <p><selectFromSequence name="s1" from="1" to="2000000000" exclude="2000000000 3000000000"/> <selectFromSequence name="s2" from="1" to="20" exclude="2 3 4 5 6 8 9 11 12 13 14 15 16 17 19"/></p>
    <p><answer name="a1"><mathInput name="mi1"/><award>$s1</award></answer> <answer name="a2"><mathInput name="mi2"/><award>$s2</award></answer></p>
    <updateValue name="f1" target="$mi1" newValue="$s1"/><updateValue name="f2" target="$mi2" newValue="$s2"/>
    <updateValue name="w1" target="$mi1" newValue="$s1 X"/><updateValue name="w2" target="$mi2" newValue="$s2 X"/>
    <p name="credit">$a1.creditAchieved $a2.creditAchieved</p><p name="entered">$mi1 | $mi2</p><p name="selected">$s1 | $s2</p>
variants: [1, 2, 3, 4]
expect: { showsOf: [{ name: credit, shows: "0 0" }, { name: selected, shows: "«m» | «n»" }] }
steps:
    - { do: click, name: f1, expect: {} }
    - { do: click, name: f2, expect: { showsOf: [{ name: entered, shows: "«m» | «n»" }] } }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: { showsOf: [{ name: credit, shows: "1 1" }] } }
    - { do: click, name: w1, expect: {} }
    - { do: click, name: w2, expect: { showsOf: [{ name: entered, shows: "«m» X | «n» X" }] } }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: { showsOf: [{ name: credit, shows: "0 0" }] } }
    - { do: click, name: f1, expect: {} }
    - { do: click, name: f2, expect: {} }
    - { do: submit, name: a1, expect: {} }
    - { do: submit, name: a2, expect: { showsOf: [{ name: credit, shows: "1 1" }] } }
```

```yaml case
name: a repeat over a conditional reads the values of the list shown, and follows a switch
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><list type="number">3 4</list></case><else><list type="number">1 2</list></else></conditionalContent>
    <p name="p"><repeat for="$cc" valueName="v">$v</repeat></p>
expect: { showsOf: [{ name: p, shows: "1, 2" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "3, 4" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "3, 4" }] } }
```

## Variants

### CHOICES-1.6: the same variant gives the same selections

**Rule.** A document loaded in a variant makes the same selections every time it is loaded in that
variant, on any device. What a variant shows, whether from a seed or as one of the document's unique
variants (CHOICES-2.10), stays the same through point releases, such as 0.8.1 to 0.8.2, and changes
only in a release such as 0.9.

**Examples.**
| Written | Result |
|---|---|
| `<selectFromSequence from="1" to="1000"/>` | shows `«a»`; loaded again in the same variant, `«a»` |

**Why.** An answer key or a printed copy made for a variant keeps matching it, and saved work that
holds a shuffle's seed and not its order shows the same order after an update (SAVING-2.3).

**Related.** CHOICES-1.1, CHOICES-1.7, SAVING-2.3.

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

```yaml case
name: each selection, and each sampler with variantDeterminesSeed, draws the same in the same variant on every load, and others in another variant (many draws from large ranges, so a repeat by chance is negligible)
doenetML: |
    <p name="a"><selectFromSequence from="1" to="100" numToSelect="5"/></p>
    <p name="b"><selectFromSequence type="letters" from="a" to="z" numToSelect="3"/></p>
    <p name="c"><selectFromSequence type="math" from="x" step="y" length="10" numToSelect="2"/></p>
    <p name="d"><selectRandomNumbers numToSelect="3" type="discreteUniform" from="1" to="1000"/></p>
    <p name="e"><sampleRandomNumbers numSamples="3" type="discreteUniform" from="1" to="1000" variantDeterminesSeed/></p>
    <p name="f"><selectPrimeNumbers numToSelect="3" to="1000"/></p>
    <p name="g"><samplePrimeNumbers numSamples="3" to="1000" variantDeterminesSeed/></p>
    <p name="h"><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="10 20 30" numDraws="12" variantDeterminesSeed/></p>
variants: [1]
expect: { shows: "«all»" }
steps:
    - { do: load, expect: { shows: "«all»" } }
    - { do: load, variant: 2, expect: { shows: "«≠all»" } }
    - { do: load, variant: 7, expect: { shows: "«≠all»" } }
```

```yaml case
name: selections in repeats inside the items of a shuffle or a group are the same in every load of a variant, and after a reload
doenetML: |
    <variantControl uniqueVariants="false"/>
    <shuffle><p>a <repeatForSequence from="1" to="2"><selectFromSequence from="1" to="1000"/></repeatForSequence></p><p>x</p></shuffle>
    <shuffle><p>b <repeat for="1 2"><selectFromSequence from="1" to="1000"/></repeat></p><p>c <repeat for="1 2"><selectFromSequence from="1" to="1000"/></repeat></p></shuffle>
    <shuffle><p>d <repeatForSequence from="1" to="2"><group><selectFromSequence from="1" to="1000"/></group></repeatForSequence></p><p>e <repeatForSequence from="1" to="2"><group><selectFromSequence from="1" to="1000"/></group></repeatForSequence></p></shuffle>
    <group><p>f <repeatForSequence from="1" to="2"><selectFromSequence from="1" to="1000"/></repeatForSequence></p><p>g <repeat for="1 2"><selectFromSequence from="1" to="1000"/></repeat></p><p>h <repeatForSequence from="1" to="2"><group><selectFromSequence from="1" to="1000"/></group></repeatForSequence></p></group>
variants: [1, 2, 3]
expect: { shows: "«all»" }
steps:
    - { do: reload, expect: { shows: "«all»" } }
    - { do: load, expect: { shows: "«all»" } }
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

```yaml case
name: a seed's draw stays the same when content that isn't random is added, among more combinations than are counted
doenetML: <variantControl numVariants="4" seeds="9026 ab32 0m3pf lm2hA"/><text>hi</text><p name="p"><selectFromSequence length="10000000000"/></p>
variants: [1, 2]
expect: { showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="4" seeds="9026 ab32 0m3pf lm2hA"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - do: load
      doenetML: |
          <variantControl numVariants="4" seeds="9026 ab32 0m3pf lm2hA"/>
          <mathInput name="mi"/><answer name="ans">1</answer><math simplify>$mi+$ans</math><text>bye!</text>
          <p name="p"><selectFromSequence length="10000000000"/></p>
      expect: { showsOf: [{ name: p, shows: "«a»" }] }
```

```yaml case
name: an input, an answer, a solution, a group, a repeat and sections added around selections change none of them
doenetML: |
    <p name="p"><selectFromSequence from="1" to="1000"/> <select>a b c d e f g h i j k l m n o p q r s t u v w x y z</select></p>
    <section><variantControl/><p name="q"><selectFromSequence to="1000"/></p></section>
variants: [1, 2, 3]
expect: { showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "«b»" }] }
steps:
    - do: load
      doenetML: |
          <text>hi</text><mathInput name="mi"/><answer name="ans">1</answer><math simplify>$mi+$ans</math>
          <p name="p"><selectFromSequence from="1" to="1000"/> <select>a b c d e f g h i j k l m n o p q r s t u v w x y z</select></p>
          <solution>Hello</solution>
          <group><p>one</p><p>two</p></group>
          <repeat for="1 2 3 4" valueName="v" indexName="i"><p>$i, $v</p></repeat>
          <section><variantControl/><title>Number</title><p name="q"><selectFromSequence to="1000"/></p></section>
          <section><title>New section</title><p>content</p></section>
      expect: { showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "«b»" }] }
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
- a name in `variantsToInclude` or `variantsToExclude` that no variant has is ignored, and the
  other names are used; the error quotes the names ignored;
- valid names that exclude every variant include every variant, as when `variantsToInclude`
  names none.

A `<variantControl>` made with `extend`, `copy` or `copyWithState` is an error at the tag, and the
whole of it is ignored (`variantControl.written-out`).

An empty `numVariants` isn't one of these: like any attribute of one value written empty, it is read
as not written, with a warning (DIAGNOSTICS-2.8). One written with no value is one of these: an
error at it, and read as not written (ATTRIBUTES-1.1). So are a `numVariants` out of range and too
few `seeds`. Names past the number of variants, and `seeds` that have no effect, have a warning
(`variantControl.num-variants-limits`, `variantControl.names`, `variantControl.seeds`).

**Examples.**
| Written | Result |
|---|---|
| `<variantControl numVariants="3" variantsToInclude=""/><p>hi</p>` | shows `hi`; an error at `variantsToInclude=""` |
| `<variantControl numVariants="3" variantNames="a b a" uniqueVariants="false"/><p>hi</p>` | shows `hi`; an error at `variantNames="a b a"` |
| `<variantControl numVariants="$n"/><number name="n">3</number><p>hi</p>` | shows `3 hi`; an error at `numVariants="$n"`: "references can't be read there" |

**Related.** DIAGNOSTICS-2.5, DIAGNOSTICS-2.8, CHOICES-2.10.

**Status.** Known violations: #5055 (the JavaScript core: an empty `numVariants` is an error, not a
warning), #2825 (the JavaScript core: an attribute in error shows no error box).

**Cases.**

```yaml case
name: an empty variantsToInclude is an error at it
doenetML: <variantControl numVariants="3" variantsToInclude=""/><p>hi</p>
expect:
    shows: "⟦⟧ hi"
    diagnostics:
        - { level: error, marks: variantsToInclude="", code: doenet-e0072 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: a variant name written twice is an error at variantNames
doenetML: <variantControl numVariants="3" variantNames="a b a" uniqueVariants="false"/><p>hi</p>
expect:
    shows: "⟦⟧ hi"
    diagnostics:
        - { level: error, marks: variantNames="a b a", code: doenet-e0086 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: a reference in numVariants is an error at it
doenetML: <variantControl numVariants="$n"/><number name="n">3</number><p>hi</p>
expect:
    shows: "⟦⟧ 3 hi"
    diagnostics:
        - { level: error, marks: numVariants="$n", code: doenet-e0085 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: an attribute in error leaves the variants the others give, and a name written twice stays where it is first written
doenetML: <variantControl numVariants="$n"/><number name="n">3</number><p name="p"><selectFromSequence to="1000"/></p>
expect: { numVariants: 100, diagnostics: [{ level: error, marks: 'numVariants="$n"' }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3" variantNames="$n"/><text name="n">cat</text><selectFromSequence to="1000"/>', expect: { variantNames: [a, b, c], diagnostics: [{ level: error, marks: 'variantNames="$n"' }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToInclude="$n" variantsToExclude="$n"/><text name="n">b</text><selectFromSequence to="1000"/>', expect: { variantNames: [a, b, c], diagnostics: [{ level: error, marks: 'variantsToInclude="$n"' }, { level: error, marks: 'variantsToExclude="$n"' }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToInclude=""/><selectFromSequence to="1000"/>', expect: { variantNames: [a, b, c], diagnostics: [{ level: error, marks: 'variantsToInclude=""' }] } }
    - { do: load, variant: 3, doenetML: '<variantControl numVariants="3" variantNames="b x B"/><selectFromSequence to="1000"/>', expect: { variantNames: [b, x, c], variant: c, diagnostics: [{ level: error, marks: 'variantNames="b x B"' }] } }
```

```yaml case
name: names that leave no variant include every variant, with an error at the attribute
doenetML: <variantControl numVariants="3" variantsToExclude="a b c"/><selectFromSequence to="1000"/>
expect: { variantNames: [a, b, c], diagnostics: [{ level: error, marks: 'variantsToExclude="a b c"' }] }
steps:
    - { do: load, variant: 3, doenetML: '<variantControl numVariants="3" variantsToInclude="q"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, b, c], variant: c, diagnostics: [{ level: error, marks: 'variantsToInclude="q"' }] } }
```

```yaml case
name: an unknown name in variantsToInclude or variantsToExclude is an error that quotes it, and the other names are used
doenetML: <variantControl numVariants="3" variantNames="apple banana cherry" variantsToInclude="apple grape cherry"/><selectFromSequence to="1000"/>
expect: { variantNames: [apple, cherry], diagnostics: [{ level: error, marks: 'variantsToInclude="apple grape cherry"', quotes: ["`grape`", "`variantsToInclude`"] }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToInclude="a d c"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToInclude="a d c"', quotes: ["`d`"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantNames="apple banana cherry" variantsToExclude="banana grape"/><selectFromSequence to="1000"/>', expect: { variantNames: [apple, cherry], diagnostics: [{ level: error, marks: 'variantsToExclude="banana grape"', quotes: ["`grape`", "`variantsToExclude`"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToExclude="b d"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToExclude="b d"', quotes: ["`d`"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="4" variantsToInclude="a b c x" variantsToExclude="b y"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToInclude="a b c x"', quotes: ["`x`"] }, { level: error, marks: 'variantsToExclude="b y"', quotes: ["`y`"] }] } }
    - { do: load, doenetML: '<variantControl variantsToInclude="b zzz"/><selectFromSequence to="1000"/>', expect: { variantNames: [b], diagnostics: [{ level: error, marks: 'variantsToInclude="b zzz"', quotes: ["`zzz`"] }] } }
```

```yaml case
name: several unknown names in one attribute are one error, which quotes each as first written
doenetML: <variantControl numVariants="3" variantNames="apple banana cherry" variantsToInclude="grape banana kiwi"/><selectFromSequence to="1000"/>
expect: { variantNames: [banana], diagnostics: [{ level: error, marks: 'variantsToInclude="grape banana kiwi"', quotes: ["`grape`", "`kiwi`"] }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToInclude="a Grape grape GRAPE c a"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToInclude="a Grape grape GRAPE c a"', quotes: ["`Grape`"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="2" variantNames="Apple Banana" variantsToInclude="Grape apple"/><selectFromSequence to="1000"/>', expect: { variantNames: [apple], diagnostics: [{ level: error, marks: 'variantsToInclude="Grape apple"', quotes: ["`Grape`"] }] } }
```

```yaml case
name: a variantsToExclude that names only unknown names excludes nothing, with an error at it
doenetML: <variantControl numVariants="3" variantNames="apple banana cherry" variantsToExclude="grape"/><selectFromSequence to="1000"/>
expect: { variantNames: [apple, banana, cherry], diagnostics: [{ level: error, marks: 'variantsToExclude="grape"', quotes: ["`grape`"] }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToExclude="d"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, b, c], diagnostics: [{ level: error, marks: 'variantsToExclude="d"', quotes: ["`d`"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="9" variantsToExclude="z"/><selectFromSequence to="1000"/>', expect: { numVariants: 9, diagnostics: [{ level: error, marks: 'variantsToExclude="z"', quotes: ["`z`"] }] } }
```

```yaml case
name: names that leave no variant include every variant, with names of their own, in one variant and with both attributes, an error for each cause
doenetML: <variantControl numVariants="3" variantNames="apple banana cherry" variantsToInclude="grape"/><selectFromSequence to="1000"/>
expect: { variantNames: [apple, banana, cherry], diagnostics: [{ level: error, marks: 'variantsToInclude="grape"', quotes: ["`grape`"] }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="1" variantsToInclude="z"/><selectFromSequence to="1000"/>', expect: { variantNames: [a], diagnostics: [{ level: error, marks: 'variantsToInclude="z"', quotes: ["`z`"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToInclude="a" variantsToExclude="A"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, b, c], diagnostics: [{ level: error, marks: 'variantsToExclude="A"' }] } }
    - { do: load, doenetML: '<variantControl numVariants="2" variantsToExclude="a b grape"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, b], diagnostics: [{ level: error, marks: 'variantsToExclude="a b grape"', quotes: ["`grape`"] }, { level: error, marks: 'variantsToExclude="a b grape"' }] } }
```

```yaml case
principle: CHOICES-2.10
name: a name past the variants the combinations give is unknown in variantsToInclude and variantsToExclude, and excluding all they give includes them all
doenetML: <variantControl numVariants="3" variantsToInclude="c"/><p name="p"><selectFromSequence to="2"/></p>
expect: { variantNames: [a, b], showsOf: [{ name: p, shows: "«a»" }], diagnostics: [{ level: error, marks: 'variantsToInclude="c"', quotes: ["`c`"] }] }
steps:
    - { do: load, variant: 2, expect: { variant: b, showsOf: [{ name: p, shows: "«≠a»" }], diagnostics: [{ level: error, marks: 'variantsToInclude="c"', quotes: ["`c`"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToExclude="c"/><p name="p"><selectFromSequence to="2"/></p>', expect: { variantNames: [a, b], diagnostics: [{ level: error, marks: 'variantsToExclude="c"', quotes: ["`c`"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToExclude="a b"/><p name="p"><selectFromSequence to="2"/></p>', expect: { variantNames: [a, b], diagnostics: [{ level: error, marks: 'variantsToExclude="a b"' }] } }
```

```yaml case
principle: LISTS-1.6
name: a name with a space in a variantsToInclude separated by commas is one unknown name
doenetML: <variantControl numVariants="3" variantsToInclude="a b,c"/><selectFromSequence to="1000"/>
expect: { variantNames: [c], diagnostics: [{ level: error, marks: 'variantsToInclude="a b,c"', quotes: ["`a b`"] }] }
```

```yaml case
name: a name repeated in variantNames, in any case, is ignored, and the names after it move up, with one error that quotes each repeat
doenetML: <variantControl numVariants="3" variantNames="x X y"/><selectFromSequence to="1000"/>
expect: { variantNames: [x, y, c], diagnostics: [{ level: error, marks: 'variantNames="x X y"', quotes: ["`X`"] }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3" variantNames="Apple banana APPLE Banana apple cherry"/><selectFromSequence to="1000"/>', expect: { variantNames: [apple, banana, cherry], diagnostics: [{ level: error, marks: 'variantNames="Apple banana APPLE Banana apple cherry"', quotes: ["`APPLE`", "`Banana`"] }] } }
    - { do: load, doenetML: '<variantControl numVariants="2" variantNames="x y X"/><selectFromSequence to="1000"/>', expect: { variantNames: [x, y], diagnostics: [{ level: error, marks: 'variantNames="x y X"', quotes: ["`X`"] }] } }
```

```yaml case
name: a name repeated in variantNames and an unknown one in variantsToInclude are an error each, and the names first written stay
doenetML: <variantControl numVariants="2" variantNames="Apple apple Banana" variantsToInclude="grape"/><selectFromSequence to="1000"/>
expect: { variantNames: [apple, banana], diagnostics: [{ level: error, marks: 'variantNames="Apple apple Banana"', quotes: ["`apple`"] }, { level: error, marks: 'variantsToInclude="grape"', quotes: ["`grape`"] }] }
```

```yaml case
name: a variantsToInclude that is empty or only spaces is ignored, and variantsToExclude is followed
doenetML: <variantControl numVariants="3" variantsToInclude="" variantsToExclude="b"/><selectFromSequence to="1000"/>
expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToInclude=""' }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="3" variantsToInclude="   " variantsToExclude="b"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToInclude="   "' }] } }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a numVariants that is empty or only spaces is read as not written, with a warning at it, and the other attributes are followed
doenetML: <variantControl numVariants="" uniqueVariants="false"/><selectFromSequence to="3"/>
expect: { numVariants: 100, variant: a, diagnostics: [{ level: warning, marks: 'numVariants=""' }] }
steps:
    - { do: load, variant: 1, doenetML: '<variantControl numVariants="   " variantsToExclude="a"/><selectFromSequence to="1000"/>', expect: { numVariants: 99, variant: b, diagnostics: [{ level: warning, marks: 'numVariants="   "' }] } }
    - { do: load, variant: 2, doenetML: '<variantControl numVariants="" variantsToInclude="d b"/><selectFromSequence to="1000"/>', expect: { variantNames: [d, b], variant: b, diagnostics: [{ level: warning, marks: 'numVariants=""' }] } }
    - { do: load, variant: 1, doenetML: '<problem><variantControl numVariants="" variantsToInclude="b c"/><p><selectFromSequence to="1000"/></p></problem>', expect: { variantNames: [b, c], diagnostics: [{ level: warning, marks: 'numVariants=""' }] } }
expectedFailures:
    js:
        ref: "#5055"
        reason: "an empty numVariants is an error, not a warning"
        fails:
            - 'after the load: no warning at "numVariants=\"\""'
            - 'after the load: unexpected error doenet-e0072 at "numVariants=\"\""'
            - 'after step 1 (load): no warning at "numVariants=\"   \""'
            - 'after step 1 (load): unexpected error doenet-e0072 at "numVariants=\"   \""'
            - 'after step 2 (load): no warning at "numVariants=\"\""'
            - 'after step 2 (load): unexpected error doenet-e0072 at "numVariants=\"\""'
            - 'after step 3 (load): no warning at "numVariants=\"\""'
            - 'after step 3 (load): unexpected error doenet-e0072 at "numVariants=\"\""'
```

```yaml case
principle: [ATTRIBUTES-1.1, DIAGNOSTICS-2.8]
name: a numVariants that is no number is an error at it, and the other attributes are followed
doenetML: <variantControl numVariants="abc" uniqueVariants="false"/><selectFromSequence to="3"/>
expect: { numVariants: 100, variant: a, diagnostics: [{ level: error, marks: 'numVariants="abc"' }] }
steps:
    - { do: load, variant: 1, doenetML: '<variantControl numVariants="3x" variantsToExclude="a"/><selectFromSequence to="1000"/>', expect: { numVariants: 99, variant: b, diagnostics: [{ level: error, marks: 'numVariants="3x"' }] } }
    - { do: load, variant: 2, doenetML: '<variantControl numVariants="Infinity" variantsToInclude="d b"/><selectFromSequence to="1000"/>', expect: { variantNames: [d, b], variant: b, diagnostics: [{ level: error, marks: 'numVariants="Infinity"' }] } }
    - { do: load, variant: 1, doenetML: '<variantControl numVariants="$" variantsToExclude="a"/><selectFromSequence to="1000"/>', expect: { numVariants: 99, variant: b, diagnostics: [{ level: error, marks: 'numVariants="$"' }] } }
    - { do: load, doenetML: '<variantControl numVariants="x$m"/><number name="m">3</number><selectFromSequence to="1000"/>', expect: { numVariants: 100, diagnostics: [{ level: error, marks: 'numVariants="x$m"' }, { level: error, marks: 'numVariants="x$m"' }] } }
```

```yaml case
principle: [ATTRIBUTES-1.1, DIAGNOSTICS-2.8]
name: a numVariants written with no value is an error at it, and the other attributes are followed
doenetML: <variantControl numVariants uniqueVariants="false"/><selectFromSequence to="3"/>
expect: { numVariants: 100, variant: a, diagnostics: [{ level: error, marks: numVariants }] }
steps:
    - { do: load, variant: 1, doenetML: '<variantControl numVariants variantsToExclude="a"/><selectFromSequence to="1000"/>', expect: { numVariants: 99, variant: b, diagnostics: [{ level: error, marks: numVariants }] } }
```

```yaml case
name: the names written beside references in a list of names are kept, with one error for each attribute that holds references
doenetML: <text name="v">b</text><variantControl numVariants="3" variantsToInclude="a $v c"/><selectFromSequence to="1000"/>
expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToInclude="a $v c"' }] }
steps:
    - { do: load, doenetML: '<text name="v">a</text><variantControl numVariants="3" variantsToExclude="b $v"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToExclude="b $v"' }] } }
    - { do: load, doenetML: '<text name="v">y</text><variantControl numVariants="3" variantNames="x $v"/><selectFromSequence to="1000"/>', expect: { variantNames: [x, b, c], diagnostics: [{ level: error, marks: 'variantNames="x $v"' }] } }
    - { do: load, doenetML: '<text name="v">a</text><text name="w">b</text><variantControl numVariants="3" variantsToInclude="$v $w c"/><selectFromSequence to="1000"/>', expect: { variantNames: [c], diagnostics: [{ level: error, marks: 'variantsToInclude="$v $w c"' }] } }
```

```yaml case
principle: LISTS-1.6
name: a name written beside a reference and a comma in variantsToExclude is kept
doenetML: <text name="v">a</text><variantControl numVariants="3" variantsToExclude="b, $v"/><selectFromSequence to="1000"/>
expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'variantsToExclude="b, $v"' }] }
```

```yaml case
name: a reference in one attribute is an error there, and the others are followed
doenetML: <number name="m">3</number><variantControl numVariants="$m" variantsToExclude="b"/><selectFromSequence to="1000"/>
expect: { numVariants: 99, variant: a, diagnostics: [{ level: error, marks: 'numVariants="$m"' }] }
steps:
    - { do: load, variant: 2, expect: { variant: c, diagnostics: [{ level: error, marks: 'numVariants="$m"' }] } }
    - { do: load, variant: 2, doenetML: '<text name="v">x</text><variantControl numVariants="3" variantNames="x y z" variantsToInclude="$v" variantsToExclude="y"/><selectFromSequence to="1000"/>', expect: { variantNames: [x, z], variant: z, diagnostics: [{ level: error, marks: 'variantsToInclude="$v"' }] } }
    - { do: load, doenetML: '<text name="v">x</text><text name="w">y</text><variantControl numVariants="3" variantNames="$v $w" variantsToInclude="$v"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, b, c], diagnostics: [{ level: error, marks: 'variantNames="$v $w"' }, { level: error, marks: 'variantsToInclude="$v"' }] } }
    - { do: load, doenetML: '<boolean name="b">false</boolean><variantControl numVariants="3" uniqueVariants="$b" variantsToInclude="a c"/><selectFromSequence to="1000"/>', expect: { variantNames: [a, c], diagnostics: [{ level: error, marks: 'uniqueVariants="$b"' }] } }
    # uniqueVariants is read as not written, true: no more variants than combinations
    - { do: load, doenetML: '<boolean name="b">false</boolean><variantControl numVariants="3" uniqueVariants="$b"/><selectFromSequence to="2"/>', expect: { numVariants: 2, diagnostics: [{ level: error, marks: 'uniqueVariants="$b"' }] } }
```

```yaml case
principle: variantControl.in-a-section
name: a module attribute named in the variantControl of a problem in the module is an error there, and the names beside it are kept
doenetML: <problem><variantControl numVariants="3"/><p name="p"><selectFromSequence to="1000"/></p></problem>
variants: [2]
expect: { variant: b, showsOf: [{ name: p, shows: "«b»" }] }
steps:
    # with the reference ignored, y is the second name
    - { do: load, variant: 1, doenetML: '<module name="m"><moduleAttributes><text name="nm">x</text></moduleAttributes><problem name="q"><variantControl numVariants="3" variantNames="$nm z y" variantsToInclude="y"/><p name="p"><selectFromSequence to="1000"/></p></problem></module>', expect: { numVariants: 1, showsOf: [{ name: m.q.p, shows: "«b»" }], diagnostics: [{ level: error, marks: 'variantNames="$nm z y"' }] } }
```

```yaml case
principle: variantControl.seeds
name: a seed written beside a reference is kept, with an error at seeds
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <variantControl numVariants="1" seeds="50283"/><p name="p"><selectFromSequence length="10000000000"/></p>
expect: { showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, doenetML: '<text name="v">7</text><variantControl numVariants="1" seeds="50283 $v"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«a»" }], diagnostics: [{ level: error, marks: 'seeds="50283 $v"' }] } }
```

```yaml case
principle: variantControl.seeds
name: a reference in seeds is an error at it, and a list of seeds that is one reference is as if it were not written
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <variantControl numVariants="1"/><p name="p"><selectFromSequence length="10000000000"/></p>
expect: { showsOf: [{ name: p, shows: "«a»" }] }
steps:
    # the one seed that $v would give, if it were read
    - { do: load, doenetML: '<variantControl numVariants="1" seeds="7"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«≠a»" }] } }
    - { do: load, doenetML: '<text name="v">7</text><variantControl numVariants="1" seeds="$v"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«a»" }], diagnostics: [{ level: error, marks: 'seeds="$v"' }] } }
```

```yaml case
principle: [DIAGNOSTICS-2.4, variantControl.seeds]
name: a seed left short by a reference beside it has only the error at seeds, and no warning for too few
# one of ten billion numbers, so a repeat by chance is negligible
doenetML: <text name="v">7</text><variantControl numVariants="2" seeds="5 $v"/><p name="p"><selectFromSequence length="10000000000"/></p>
variants: [1]
expect: { showsOf: [{ name: p, shows: "«a»" }], diagnostics: [{ level: error, marks: 'seeds="5 $v"' }] }
steps:
    - { do: load, doenetML: '<variantControl numVariants="2"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, doenetML: '<variantControl numVariants="2" seeds="5 7"/><p name="p"><selectFromSequence length="10000000000"/></p>', expect: { showsOf: [{ name: p, shows: "«≠a»" }] } }
```

### CHOICES-2.10: unique variants are different combinations of the document's selections

**Rule.** With unique variants (the default), each variant is a different combination of the
document's selections, and the document has as many variants as it has combinations, up to its
`numVariants`, 100 unless written (`variantControl.num-variants`). Where variants are named in
`variantNames` without `numVariants`, the names set that number, whether or not the combinations can be
counted and whether or not the variants are unique. The order any shuffle draws is counted as the picks of
a selection are: that of a `<shuffle>`, of a `<choiceInput shuffleOrder>`, with a label or without, of
the problems of a `<pretzel>`, of the items of a `<matching>`, of the cards of a `<cardSort>`, and of the
blocks of a `<parsons>` (`parsons.order`). Ideally a selection whose options or parameters
read another selection is counted with it, so that each variant is still a different combination.
Where the combinations can't be counted, or are too many to count, variants aren't claimed to be
unique.

A selection of nothing (a `numToSelect` of 0) is one combination, whatever else is written on it,
and so is a selection in error: the rest of the document keeps its own variants. What a `<lorem>`
writes is not a selection, and isn't counted (`lorem.words-from-variant`).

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
to match the list. Counting more is always an improvement, for a release that may change what a
variant shows (CHOICES-1.6).

**Examples.**
| Written | Result |
|---|---|
| `<variantControl variantNames="apple banana cherry"/><select><option selectForVariants="apple">a</option><option selectForVariants="banana">b</option><option selectForVariants="cherry">c</option></select>` | shows `«v»`, with no error, in every variant; an info at the `<select>` that variants may repeat |

**Related.** CHOICES-1.6, CHOICES-2.9, CHOICES-2.11.

**Status.** Known violations: #2653 (variants named without `numVariants` are 100, not as many as
the names, counted or not, so options pinned to the names are an error; a select whose options
depend on another selection claims more variants than it has), #3222 (the info's wording and link),
#3888 (one info in a document, at its first such selection only; an info for `sort` and for a
selection in error), #3932 (no info for a computed `numToSelect` on a `<selectRandomNumbers>` of a
discrete `type`), #5060 (a selection in error makes variants repeat: most on the JavaScript core,
one made by an `extend` that names nothing on the cells core), #5061 (on the JavaScript core, a
`<selectRandomNumbers>` of nothing or in error does), #5064 (there too, the order of a `<parsons>`
isn't counted) and #5069 (nor is that of a `<choiceInput>` with a label or a short description).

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
```

```yaml case
name: variants named without numVariants are as many as the names, where the selections are counted
doenetML: <variantControl variantNames="x y"/><selectFromSequence to="1000"/>
expect: { variantNames: [x, y], variant: x }
expectedFailures:
    js:
        ref: "#2653"
        reason: "there are 100 variants, not 2"
        fails:
            - "after the load: the variants are named"
```

```yaml case
name: the orders of a shuffle, of a pretzel's problems, of a matching's items and of a card sort's cards are counted
doenetML: <shuffle><math>a</math><math>b</math><math>c</math></shuffle>
expect: { numVariants: 6 }
steps:
    - { do: load, doenetML: '<pretzel><problem><statement>a</statement><givenAnswer>1</givenAnswer></problem><problem><statement>b</statement><givenAnswer>2</givenAnswer></problem><problem><statement>c</statement><givenAnswer>3</givenAnswer></problem></pretzel>', expect: { numVariants: 6 } }
    - { do: load, doenetML: '<shuffle type="math">a b c</shuffle>', expect: { numVariants: 6 } }
    # the premises and the responses are each shuffled
    - { do: load, doenetML: '<matching><label>M</label><match><premise>a</premise><response>1</response></match><match><premise>b</premise><response>2</response></match><match><premise>c</premise><response>3</response></match></matching>', expect: { numVariants: 36 } }
    - { do: load, doenetML: '<cardSort><label>M</label><pile><card>a</card><card>b</card></pile><card>c</card></cardSort>', expect: { numVariants: 6 } }
```

```yaml case
name: the order of a choiceInput's choices is counted with a label or a short description beside them
doenetML: <choiceInput shuffleOrder><label>L</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
expect: { numVariants: 6 }
steps:
    - { do: load, doenetML: '<choiceInput shuffleOrder><shortDescription>L</shortDescription><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>', expect: { numVariants: 6 } }
expectedFailures:
    js:
        ref: "#5069"
        reason: "the order isn't counted beside a label or a short description"
        fails:
            - "after the load: the document has 100 variants"
            - "after step 1 (load): the document has 100 variants"
```

```yaml case
name: variants named without numVariants are as many as the names, also where the combinations are too many to count, one can't be counted, or variants are not unique
doenetML: <variantControl variantNames="x y"/><selectFromSequence length="10000000000"/>
expect: { variantNames: [x, y], variant: x }
steps:
    - { do: load, variant: 2, doenetML: '<variantControl variantNames="x y"/><number name="k" hide>9</number><selectFromSequence to="$k"/>', expect: { variantNames: [x, y], variant: y, diagnostics: [{ level: info, marks: '<selectFromSequence to="$k"/>' }] } }
    - { do: load, variant: 1, doenetML: '<variantControl variantNames="x y" uniqueVariants="false"/><selectFromSequence to="1000"/>', expect: { variantNames: [x, y], variant: x } }
    # not unique, so there may be more variants than combinations
    - { do: load, variant: 3, doenetML: '<variantControl variantNames="x y z" uniqueVariants="false"/><select>u v</select>', expect: { variantNames: [x, y, z], variant: z } }
expectedFailures:
    js:
        ref: "#2653"
        reason: "there are 100 variants, not as many as the names"
        fails:
            - "after the load: the variants are named"
            - "after step 1 (load): the variants are named"
            - "after step 2 (load): the variants are named"
            - "after step 3 (load): the variants are named"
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
```

```yaml case
name: a select of one has a variant for each of its options, and goes around them again
doenetML: |
    <p name="p"><select name="s">u v w</select></p>
    <p name="q"><boolean>$s = u or $s = v or $s = w</boolean></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 5, expect: { variant: 2, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: 6, expect: { variant: 3, showsOf: [{ name: p, shows: "«c»" }] } }
```

```yaml case
name: a selection of one value from a sequence has a variant for each value, and goes around them again
doenetML: |
    <p name="p"><selectFromSequence name="s" length="3"/></p>
    <p name="q"><boolean>$s = 1 or $s = 2 or $s = 3</boolean></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 5, expect: { variant: 2, showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, variant: 6, expect: { variant: 3, showsOf: [{ name: p, shows: "«c»" }] } }
```

```yaml case
name: a value that exclude leaves out has no variant
doenetML: |
    <p name="p"><selectFromSequence name="s" type="letters" from="c" to="k" step="2" exclude="g k"/></p>
    <p name="q"><boolean><text>$s</text> = c or <text>$s</text> = e or <text>$s</text> = i</boolean></p>
expect: { numVariants: 3, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a select and a selection from a sequence have a variant for each pair of what they pick
doenetML: |
    <p name="p"><selectFromSequence type="letters" name="w" from="m" to="n"/> <select name="x">x y z</select></p>
    <p name="q"><boolean>(<text>$w</text> = m or <text>$w</text> = n) and ($x = x or $x = y or $x = z)</boolean></p>
expect: { numVariants: 6, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 7, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: picks of several options are counted in every order, each option once
doenetML: |
    <p name="p"><select name="s" numToSelect="2">x y z</select></p>
    <p name="q"><boolean>$s[1] != $s[2] and ($s[1] = x or $s[1] = y or $s[1] = z) and ($s[2] = x or $s[2] = y or $s[2] = z)</boolean></p>
expect: { numVariants: 6, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 7, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: with withReplacement, picks of the same option are counted too
doenetML: |
    <p name="p"><select name="s" numToSelect="2" withReplacement>x y</select></p>
    <p name="q"><boolean>($s[1] = x or $s[1] = y) and ($s[2] = x or $s[2] = y)</boolean></p>
expect: { numVariants: 4, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: several values from a sequence are counted in every order, each value once
doenetML: |
    <p name="p"><selectFromSequence name="s" from="1" to="3" numToSelect="2"/></p>
    <p name="q"><boolean>$s[1] != $s[2] and $s[1] >= 1 and $s[1] &lt;= 3 and $s[2] >= 1 and $s[2] &lt;= 3</boolean></p>
expect: { numVariants: 6, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 7, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: with withReplacement, a value drawn again from a sequence is counted too
doenetML: |
    <p name="p"><selectFromSequence name="s" from="1" to="2" numToSelect="2" withReplacement/></p>
    <p name="q"><boolean>($s[1] = 1 or $s[1] = 2) and ($s[2] = 1 or $s[2] = 2)</boolean></p>
expect: { numVariants: 4, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: several primes are counted in every order, each prime once
doenetML: |
    <p name="p"><selectPrimeNumbers name="s" from="2" to="5" numToSelect="2"/></p>
    <p name="q"><boolean>$s[1] != $s[2]</boolean></p>
expect: { numVariants: 6, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 7, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a select has a variant for each value a selection in each of its options may draw
doenetML: |
    <select name="x"><option><selectFromSequence name="n" from="1" to="2"/></option><option><selectFromSequence name="n" from="101" to="103"/></option></select>
    <p name="p">$x.n</p>
    <p name="q"><boolean>$x.n >= 1 and $x.n &lt;= 2 or $x.n >= 101 and $x.n &lt;= 103</boolean></p>
expect: { variantNames: [a, b, c, d, e], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 6, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a select has a variant for each option of the selects in its options
doenetML: |
    <p name="p"><select name="x"><option><select name="i">1 2</select><number name="v" hide>$i</number></option><option><select name="i">101 102 103</select><number name="v" hide>$i</number></option></select></p>
    <p name="q"><boolean>$x.v = 1 or $x.v = 2 or $x.v = 101 or $x.v = 102 or $x.v = 103</boolean></p>
expect: { variantNames: [a, b, c, d, e], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 6, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: selections in paragraphs in the options of a select are counted
doenetML: |
    <select name="x"><option><p name="p"><select name="i">1 2</select></p><number name="v" hide>$i</number></option><option><p name="p"><selectFromSequence name="i" from="101" to="103"/></p><number name="v" hide>$i</number></option></select>
    <p name="q"><boolean>$x.v = 1 or $x.v = 2 or $x.v = 101 or $x.v = 102 or $x.v = 103</boolean></p>
expect: { variantNames: [a, b, c, d, e], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 6, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: two picks of a select whose options hold selects have a variant for each pair they show, in both orders
doenetML: |
    <p name="p"><select name="x" numToSelect="2"><option><select name="i">1 2</select><number name="v" hide>$i</number></option><option><select name="i">101</select><number name="v" hide>$i</number></option></select></p>
    <p name="q"><boolean>($x[1].v = 101 and ($x[2].v = 1 or $x[2].v = 2)) or ($x[2].v = 101 and ($x[1].v = 1 or $x[1].v = 2))</boolean></p>
expect: { numVariants: 4, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: selections three deep in the options of a select are counted
doenetML: |
    <select>
      <option><p name="p">Small: <select name="k"><option><select name="i">1 2</select><number name="v" hide>$i</number></option><option><select name="i">3</select><number name="v" hide>$i</number></option></select></p><p name="q"><boolean>$k.v = 1 or $k.v = 2 or $k.v = 3</boolean></p></option>
      <option><p name="p">Large: <select name="k"><option><selectFromSequence name="i" from="1000" to="1001"/><number name="v" hide>$i</number></option><option><selectFromSequence name="i" from="-7" to="-7"/><number name="v" hide>$i</number></option></select></p><p name="q"><boolean>$k.v = 1000 or $k.v = 1001 or $k.v = -7</boolean></p></option>
    </select>
expect: { numVariants: 6, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 7, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: three selects in a problem have a variant for each combination of their options
doenetML: <problem><p name="p"><select name="x">1 2</select> <select name="y">3 4</select> <select name="z">5 6</select></p><p name="q"><boolean>($x = 1 or $x = 2) and ($y = 3 or $y = 4) and ($z = 5 or $z = 6)</boolean></p></problem>
expect: { numVariants: 8, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: p, shows: "«f»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 7, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: p, shows: "«≠f»" }, { name: p, shows: "«g»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 8, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: p, shows: "«≠f»" }, { name: p, shows: "«≠g»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 9, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a document that selects nothing has one variant
doenetML: <p name="p">hello</p>
expect: { variantNames: [a], showsOf: [{ name: p, shows: "hello" }] }
steps:
    - { do: load, variant: 2, expect: { variant: 1, showsOf: [{ name: p, shows: "hello" }] } }
```

```yaml case
name: a repeat with nothing random in it adds no variants, though a reader adds iterations
doenetML: |
    <p name="p"><selectFromSequence name="x" length="3"/></p><p name="q"><boolean>$x = 1 or $x = 2 or $x = 3</boolean></p>
    <setup><sequence name="seq" type="letters" length="$n"/></setup>
    <div name="r"><repeat for="$seq" valueName="v"><p>letter: $v</p></repeat></div>
    <div name="t"><repeatForSequence from="1" length="$n" valueName="v"><p>number: $v</p></repeatForSequence></div>
    <p>N: <mathInput name="n" prefill="1"/></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }, { name: r, shows: "letter: a" }, { name: t, shows: "number: 1" }], diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "3", expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: r, shows: "letter: a letter: b letter: c" }, { name: t, shows: "number: 1 number: 2 number: 3" }] } }
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "«a»" }, { name: r, shows: "letter: a letter: b letter: c letter: d" }, { name: t, shows: "number: 1 number: 2 number: 3 number: 4" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "true" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "«b»" }, { name: r, shows: "letter: a letter: b letter: c" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: q, shows: "true" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a selectFromSequence with numToSelect 0 adds no variants, with or without withReplacement
doenetML: |
    <p name="z">|<selectFromSequence numToSelect="0" from="1" to="5"/>|<selectFromSequence numToSelect="0" withReplacement from="1" to="5"/>|</p>
    <p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: z, shows: "|||" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: z, shows: "|||" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: z, shows: "|||" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a select with numToSelect 0 adds no variants, whatever its options hold
doenetML: |
    <p name="z">|<select numToSelect="0">a b</select>|<select numToSelect="0" withReplacement>a b</select>|<select numToSelect="0"><option><p>a</p></option><option><p>b</p></option></select>|<select numToSelect="0"><option><selectFromSequence to="2"/></option><option>c</option></select>|</p>
    <p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: z, shows: "|||||" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: z, shows: "|||||" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: z, shows: "|||||" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a selectFromSequence with numToSelect 0 and an empty range adds no variants
doenetML: |
    <p name="z">|<selectFromSequence numToSelect="0" from="1" to="3" exclude="1 2 3"/>|<selectFromSequence numToSelect="0" from="5" to="1"/>|<selectFromSequence numToSelect="0" withReplacement from="5" to="1"/>|</p>
    <p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: z, shows: "||||" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: z, shows: "||||" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: z, shows: "||||" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: an extend of a select with numToSelect 0, a reference to it and an extend of a group holding one add no variants
doenetML: |
    <p name="z">|<select name="z1" numToSelect="0">a b</select>|<select extend="$z1"/>|$z1|<group name="g"><select numToSelect="0">a b</select></group>|<group extend="$g"/>|</p>
    <p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: z, shows: "||||||" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: z, shows: "||||||" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: z, shows: "||||||" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a selection with numToSelect 0 adds no variants, and has no info, though it has a weight or reads a reference
doenetML: |
    <setup><number name="n">2</number><number name="m">30</number><boolean name="b">true</boolean></setup><p name="z">|<select numToSelect="0"><option selectWeight="2">a</option><option>b</option></select>|<select numToSelect="0"><option><selectFromSequence from="$n" to="5"/></option><option>c</option></select>|<selectFromSequence numToSelect="0" from="$n" to="5"/>|<selectPrimeNumbers numToSelect="0" to="$m"/>|<select numToSelect="0" withReplacement="$b">a b</select>|</p>
    <p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: z, shows: "||||||" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: z, shows: "||||||" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: z, shows: "||||||" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a selection from a sequence or of primes with numToSelect 0 adds no variants where withReplacement reads a boolean that cannot change
doenetML: |
    <setup><boolean name="b">true</boolean></setup><p name="z">|<selectFromSequence numToSelect="0" withReplacement="$b" from="1" to="5"/>|<selectPrimeNumbers numToSelect="0" withReplacement="$b" to="20"/>|</p>
    <p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: z, shows: "|||" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: z, shows: "|||" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: z, shows: "|||" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a selectPrimeNumbers with numToSelect 0 adds no variants, whatever its range
doenetML: |
    <p name="z">|<selectPrimeNumbers numToSelect="0" to="20"/>|<selectPrimeNumbers numToSelect="0" withReplacement to="20"/>|<selectPrimeNumbers numToSelect="0" from="24" to="28"/>|<selectPrimeNumbers numToSelect="0" withReplacement from="24" to="28"/>|</p>
    <p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: z, shows: "|||||" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: z, shows: "|||||" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: z, shows: "|||||" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a selection with a numToSelect below 0 adds no variants
doenetML: |
    <setup><number name="n">2</number></setup><p name="z">|<select numToSelect="-1">a b</select>|<select numToSelect="-2" withReplacement>a b</select>|<select numToSelect="-1"><option><select>c d</select></option><option>e</option></select>|<select numToSelect="-1"><option><selectFromSequence from="$n" to="5"/></option><option>c</option></select>|<selectFromSequence numToSelect="-1" from="1" to="5"/>|<selectFromSequence numToSelect="-1" from="5" to="1"/>|<selectPrimeNumbers numToSelect="-1" to="20"/>|<selectPrimeNumbers numToSelect="-1" from="24" to="28"/>|</p>
    <p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }, { name: z, shows: "|||||||||" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: z, shows: "|||||||||" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: z, shows: "|||||||||" }] } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a select with numToSelect 0 whose options name variants is in error, and adds no variants
doenetML: |
    <p name="z">|<select name="z1" numToSelect="0"><option selectForVariants="a">p</option><option selectForVariants="b c">q</option></select>|</p>
    <p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], diagnostics: &err [{ level: error, marks: '<select name="z1" numToSelect="0"><option selectForVariants="a">p</option><option selectForVariants="b c">q</option></select>' }], showsOf: [{ name: z, shows: "|⟦e0032⟧|" }, { name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { diagnostics: *err, showsOf: [{ name: z, shows: "|⟦e0032⟧|" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { diagnostics: *err, showsOf: [{ name: z, shows: "|⟦e0032⟧|" }, { name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }] } }
    - { do: load, variant: 4, expect: { diagnostics: *err, variant: 1, showsOf: [{ name: z, shows: "|⟦e0032⟧|" }, { name: p, shows: "«a»" }] } }
```

```yaml case
name: a selection in error adds no variants, so the rest of the document keeps its own
doenetML: <selectFromSequence from="1" to="3" numToSelect="5"/><p name="p"><select>u v w</select></p>
expect: { variantNames: [a, b, c], showsOf: [{ name: p, shows: "«a»" }], diagnostics: &err [{ level: error, marks: '<selectFromSequence from="1" to="3" numToSelect="5"/>' }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }], diagnostics: *err } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }], diagnostics: *err } }
    - { do: load, variant: 4, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }], diagnostics: *err } }
    - { do: load, variant: 1, doenetML: '<select numToSelect="5">a b</select><p name="p"><select>u v w</select></p>', expect: { numVariants: 3, diagnostics: [{ level: error, marks: '<select numToSelect="5">a b</select>' }] } }
    - { do: load, variant: 1, doenetML: '<selectFromSequence from="5" to="1"/><p name="p"><select>u v w</select></p>', expect: { numVariants: 3, diagnostics: [{ level: error, marks: '<selectFromSequence from="5" to="1"/>' }] } }
    - { do: load, variant: 1, doenetML: '<selectFromSequence from="1" to="3" exclude="1 2 3"/><p name="p"><select>u v w</select></p>', expect: { numVariants: 3, diagnostics: [{ level: error, marks: '<selectFromSequence from="1" to="3" exclude="1 2 3"/>' }] } }
    - { do: load, variant: 1, doenetML: '<selectPrimeNumbers from="24" to="28"/><p name="p"><select>u v w</select></p>', expect: { numVariants: 3, diagnostics: [{ level: error, marks: '<selectPrimeNumbers from="24" to="28"/>' }] } }
expectedFailures:
    js:
        ref: "#5060"
        reason: "there are 100 variants, not 3, so the letters repeat"
        fails:
            - "after the load: the variants are named"
            - "p shows"
            - "after step 3 (load): variant 4 is loaded, expected 1"
            - "the document has 100 variants"
```

```yaml case
name: a selectRandomNumbers of nothing, or in error, adds no variants
doenetML: <selectRandomNumbers numToSelect="0"/><p><select>u v w</select></p>
expect: { numVariants: 3 }
steps:
    - { do: load, doenetML: '<selectRandomNumbers type="gaussian" standardDeviation="-1"/><p><select>u v w</select></p>', expect: { numVariants: 3, diagnostics: [{ level: error, marks: 'standardDeviation="-1"' }] } }
expectedFailures:
    js:
        ref: "#5061, #3938"
        reason: "there are 100 variants, not 3 (#5061), and the error is at the tag, not the attribute (#3938)"
        fails:
            - "after the load: the document has 100 variants"
            - "after step 1 (load): the document has 100 variants"
            - 'after step 1 (load): no error at "standardDeviation=\"-1\""'
            - 'after step 1 (load): unexpected error doenet-w0126 at "<selectRandomNumbers type=\"gaussian\" standardDeviation=\"-1\"/>"'
```

```yaml case
name: a selection in error from a coprime that no two of its values can meet adds no variants
doenetML: <selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/><p><select>u v w</select></p>
expect: { numVariants: 3, diagnostics: [{ level: error, marks: '<selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/>' }] }
expectedFailures:
    js:
        ref: "#5060, #3888"
        reason: "there are 100 variants, not 3 (#5060), with an info that they may repeat (#3888)"
        fails:
            - "after the load: the document has 100 variants"
            - 'after the load: unexpected info doenet-i0026 at "<selectFromSequence from='
```

```yaml case
name: a sampler adds no variants, and with variantDeterminesSeed its draws give 100 variants
doenetML: <p name="p"><sampleRandomNumbers name="n" type="uniform" from="1" to="10"/></p><p name="q"><boolean>$n >= 1 and $n &lt;= 10</boolean></p>
expect: { variantNames: [a], showsOf: [{ name: q, shows: "true" }] }
steps:
    - { do: load, doenetML: '<p name="p"><samplePrimeNumbers name="n" from="1" to="10000"/> <selectFromSequence from="1" to="3"/></p><p name="q"><boolean>$n >= 1 and $n &lt;= 10000</boolean></p>', expect: { numVariants: 3, showsOf: [{ name: q, shows: "true" }] } }
    - { do: load, doenetML: '<p name="p"><sampleRandomNumbers name="n" type="uniform" from="1" to="10" variantDeterminesSeed/></p><p name="q"><boolean>$n >= 1 and $n &lt;= 10</boolean></p>', expect: { numVariants: 100, showsOf: [{ name: q, shows: "true" }] } }
    - { do: load, doenetML: '<p name="p"><samplePrimeNumbers name="n" from="1" to="10000" variantDeterminesSeed/></p><p name="q"><boolean>$n >= 1 and $n &lt;= 10000</boolean></p>', expect: { numVariants: 100, showsOf: [{ name: q, shows: "true" }] } }
```

```yaml case
name: a document with up to 100 combinations has a variant for each, and one with more has 100 of them, all different
doenetML: <p name="p"><selectFromSequence name="n" length="100"/></p><p name="q"><boolean>$n >= 1 and $n &lt;= 100</boolean></p>
expect: { numVariants: 100, showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 50, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }] } }
    - { do: load, variant: 100, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }] } }
    - { do: load, variant: 101, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, doenetML: '<p><selectFromSequence length="99"/></p>', expect: { numVariants: 99 } }
    - { do: load, doenetML: &more '<p name="p"><selectFromSequence name="n" length="101"/></p><p name="q"><boolean>$n >= 1 and $n &lt;= 101</boolean></p>', variant: 1, expect: { numVariants: 100, showsOf: [{ name: p, shows: "«d»" }, { name: q, shows: "true" }] } }
    - { do: load, doenetML: *more, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }] } }
    - { do: load, doenetML: *more, variant: 100, expect: { showsOf: [{ name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }] } }
    - { do: load, doenetML: *more, variant: 102, expect: { variant: 2, showsOf: [{ name: p, shows: "«e»" }] } }
```

```yaml case
name: a document of over eight million combinations loads, in a variant for one of them
doenetML: |
    <group name="g"><number name="n">$h.k+1</number></group>
    <group name="h"><number name="k">5</number><select name="sel">1 2 3 4 5 6 7 8 9</select></group>
    <p name="p">$g.n $h.sel | <selectFromSequence name="s" to="100" numToSelect="3"/></p>
    <p name="q"><boolean>$s[1] != $s[2] and $s[1] != $s[3] and $s[2] != $s[3] and $s[1] >= 1 and $s[1] &lt;= 100 and $s[2] >= 1 and $s[2] &lt;= 100 and $s[3] >= 1 and $s[3] &lt;= 100</boolean></p>
expect: { numVariants: 100, showsOf: [{ name: p, shows: "6 «a»" }, { name: q, shows: "true" }] }
steps:
    - { do: load, variant: 2, expect: { variant: 2, showsOf: [{ name: p, shows: "6 «≠a»" }, { name: q, shows: "true" }] } }
```

```yaml case
name: problems with no variantControl have a variant for each combination of their selections, and each answer gives credit for its own
doenetML: |
    <problem><p>Enter <selectFromSequence from="1" to="2" name="m"/>: <answer name="ans1">$m</answer></p></problem>
    <problem><p>Enter <selectFromSequence from="3" to="4" name="n"/>: <answer name="ans2">$n</answer></p></problem>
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
name: problems in the options of a select have a variant for each value their selections show, and the answer in each gives credit for it
doenetML: |
    <select name="s">
      <option><problem name="problem"><title>Favorite color</title>
        <p>I like <select type="text" name="l">red orange</select></p><p>Kind: <text name="t">Favorite color</text></p><p name="k"><boolean>$l = red or $l = orange</boolean></p>
        <p name="e">Enter $l: <answer name="ans" type="text"><textInput name="ti"/><award>$l</award></answer></p>
        <updateValue name="fill" type="text" target="$ti" newValue="$l"/><updateValue name="wrong" type="text" target="$ti" newValue="$(l)X"/>
        <p name="c">$ans.submittedResponse $ans.creditAchieved $ti</p>
      </problem></option>
      <option><problem name="problem"><title>Chosen letter</title>
        <p>Letter <selectFromSequence name="l" type="letters" from="a" to="b"/></p><p>Kind: <text name="t">Chosen letter</text></p><p name="k"><boolean><text>$l</text> = a or <text>$l</text> = b</boolean></p>
        <p name="e">Enter $l: <answer name="ans" type="text"><textInput name="ti"/><award>$l</award></answer></p>
        <updateValue name="fill" type="text" target="$ti" newValue="$l"/><updateValue name="wrong" type="text" target="$ti" newValue="$(l)X"/>
        <p name="c">$ans.submittedResponse $ans.creditAchieved $ti</p>
      </problem></option>
    </select>
    <p name="q">$s.problem.title</p><p name="m">$s.problem.t</p>
expect: { variantNames: [a, b, c, d], showsOf: [{ name: e, shows: "Enter «a»: [answer]" }, { name: q, shows: "«ta»" }, { name: k, shows: "true" }, { name: m, shows: "«ta»" }] }
steps:
    - { do: click, name: s.problem.fill, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«a» 1 «a»" }] } }
    - { do: click, name: s.problem.wrong, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«a»X 0 «a»X" }] } }
    - { do: click, name: s.problem.fill, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«a» 1 «a»" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: e, shows: "Enter «≠a»: [answer]" }, { name: e, shows: "Enter «b»: [answer]" }, { name: k, shows: "true" }, { name: q, shows: "«tb»" }, { name: m, shows: "«tb»" }] } }
    - { do: click, name: s.problem.fill, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«b» 1 «b»" }] } }
    - { do: click, name: s.problem.wrong, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«b»X 0 «b»X" }] } }
    - { do: click, name: s.problem.fill, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«b» 1 «b»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: e, shows: "Enter «≠a»: [answer]" }, { name: e, shows: "Enter «≠b»: [answer]" }, { name: e, shows: "Enter «c»: [answer]" }, { name: k, shows: "true" }, { name: q, shows: "«tc»" }, { name: m, shows: "«tc»" }] } }
    - { do: click, name: s.problem.fill, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«c» 1 «c»" }] } }
    - { do: click, name: s.problem.wrong, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«c»X 0 «c»X" }] } }
    - { do: click, name: s.problem.fill, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«c» 1 «c»" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: e, shows: "Enter «≠a»: [answer]" }, { name: e, shows: "Enter «≠b»: [answer]" }, { name: e, shows: "Enter «≠c»: [answer]" }, { name: e, shows: "Enter «d»: [answer]" }, { name: k, shows: "true" }, { name: q, shows: "«td»" }, { name: m, shows: "«td»" }] } }
    - { do: click, name: s.problem.fill, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«d» 1 «d»" }] } }
    - { do: click, name: s.problem.wrong, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«d»X 0 «d»X" }] } }
    - { do: click, name: s.problem.fill, expect: {} }
    - { do: submit, name: s.problem.ans, expect: { showsOf: [{ name: c, shows: "«d» 1 «d»" }] } }
    - { do: load, variant: 5, expect: { variant: 1, showsOf: [{ name: e, shows: "Enter «a»: [answer]" }, { name: q, shows: "«ta»" }] } }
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

**Status.** Holds. What `<variantControl>` itself does is in [its own
page](../tags/variantControl.md).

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

```yaml case
principle: CHOICES-2.10
name: an extend of the problem a select picks shows each variant of each problem once
doenetML: |
    <setup><select name="s">
      <option><problem name="problem"><title>Words</title><variantControl numVariants="3" variantNames="a b c"/><p>Word: <select><option selectForVariants="b"><text>bad</text></option><option selectForVariants="a"><text>angry</text></option><option selectForVariants="c"><text>churlish</text></option></select></p></problem></option>
      <option><problem name="problem"><title>Numbers</title><variantControl numVariants="2"/><p>Number: <selectFromSequence to="10"/></p></problem></option>
    </select></setup>
    <problem extend="$s.problem" name="p"/>
expect: { numVariants: 5, diagnostics: &info [{ level: info, marks: '<select><option selectForVariants="b"><text>bad</text></option><option selectForVariants="a"><text>angry</text></option><option selectForVariants="c"><text>churlish</text></option></select>' }], showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, expect: { diagnostics: *info, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 2, expect: { diagnostics: *info, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { diagnostics: *info, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }] } }
    - { do: load, variant: 4, expect: { diagnostics: *info, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }] } }
    - { do: load, variant: 5, expect: { diagnostics: *info, showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }] } }
```

```yaml case
name: a problem and extends of the two problems a select picks each show one of their own variants, the same in every load of a variant
variants: [1, 2, 3, 4, 5, 6]
doenetML: |
    <problem name="p0"><title>Number</title><variantControl numVariants="2"/><p>Number: <selectFromSequence name="n" to="10"/> <boolean>$n >= 1 and $n &lt;= 10</boolean></p></problem>
    <setup><select name="s" numToSelect="2" withReplacement>
      <option><problem name="problem"><title>Word</title><variantControl numVariants="3"/><p>Word: <select type="text" name="w">angry bad churlish</select> <boolean><indexOf type="text" target="$w">bad angry churlish</indexOf> >= 1</boolean></p></problem></option>
      <option><problem name="problem"><title>Number</title><variantControl numVariants="2"/><p>Number: <selectFromSequence name="n" to="10"/> <boolean>$n >= 1 and $n &lt;= 10</boolean></p></problem></option>
    </select></setup>
    <problem extend="$s[1].problem" name="p1"/>
    <problem extend="$s[2].problem" name="p2"/>
expect:
    numVariants: 50
    showsOf: [{ name: p0, shows: "NumberNumber: «x» true" }, { name: p1, shows: "«t»«t»: «y» true" }, { name: p2, shows: "«u»«u»: «z» true" }]
steps:
    - { do: load, expect: { showsOf: [{ name: p0, shows: "NumberNumber: «x» true" }, { name: p1, shows: "«t»«t»: «y» true" }, { name: p2, shows: "«u»«u»: «z» true" }] } }
```

```yaml case
principle: CHOICES-2.10
name: a problem with no variantControl among the options of a select counts each of its selections
doenetML: |
    <setup><select name="s">
      <option><problem name="problem"><title>Words</title><variantControl numVariants="2"/><p>Word: <select type="text">angry bad churlish</select></p></problem></option>
      <option><problem name="problem"><title>Numbers</title><p>Number: <selectFromSequence to="3"/></p></problem></option>
    </select></setup>
    <problem extend="$s.problem" name="p"/>
expect: { numVariants: 5, showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, expect: { showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }] } }
```

```yaml case
principle: CHOICES-2.10
name: problems written in the options of a select give a variant for each of theirs
doenetML: |
    <p>Do one:</p>
    <select><option><problem name="p"><title>Words</title><variantControl numVariants="3"/><p>Word: <select type="text">angry bad churlish</select></p></problem></option>
    <option><problem name="p"><title>Numbers</title><p>Number: <selectFromSequence to="2"/></p></problem></option></select>
expect: { numVariants: 5, showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }] } }
    - { do: load, variant: 6, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: a larger numVariants keeps the variants there were, and adds others after them
doenetML: <variantControl numVariants="2"/><p name="p"><selectFromSequence length="100"/></p>
expect: { numVariants: 2, showsOf: [{ name: p, shows: "«a»" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }] } }
    - { do: load, doenetML: &three '<variantControl numVariants="3"/><p name="p"><selectFromSequence length="100"/></p>', variant: 1, expect: { numVariants: 3, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, doenetML: *three, variant: 2, expect: { showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, doenetML: *three, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }] } }
    - { do: load, doenetML: &all '<p name="p"><selectFromSequence length="100"/></p>', variant: 1, expect: { numVariants: 100, showsOf: [{ name: p, shows: "«a»" }] } }
    - { do: load, doenetML: *all, variant: 2, expect: { showsOf: [{ name: p, shows: "«b»" }] } }
    - { do: load, doenetML: *all, variant: 3, expect: { showsOf: [{ name: p, shows: "«c»" }] } }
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
