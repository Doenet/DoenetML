# Lists and collections

`<list>`, what a tag repeats, picks or gathers seen as a list, `<sort>` and `<shuffle>`, the type
of a list's items, list entries, and a list written as text.

Part of the [DoenetML principles](README.md). `LISTS-1.n` are Tier 1, author guarantees;
`LISTS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core and the
cells core, except LISTS-2.6's (Coverage gaps). A result reads "shows" for what the rendered
document shows, and `＿` for a blank; an input shows its value in brackets, `[x]`, and a graph shows
as `[graph]`.
A math shows its LaTeX (`\{1, 2\}`). "Type `x` in `mi`" is a reader entering `x` in the input
`mi`. A diagnostic is given by its level and the text it marks; its code and words are today's
(DIAGNOSTICS' Tier 3 note). The cases compare text without its spaces, so where a
result's spacing is the point, the example states it and the case checks the rest.

Every list is written with `<list>`. The typed list tags (`<mathList>`, `<numberList>`,
`<pointList>`, …) are being phased out; until they are removed, each acts as a `<list>` of its type
(Tier 3).

---

## Lists, and how they show

### LISTS-1.1: several items a tag repeats, picks or gathers show separated by commas; a `<group>` only with `displayWithCommas`

**Rule.** The items of a `<list>`, a `<sequence>`, a `<repeat>` or `<repeatForSequence>`, a
selection of several, a `<collect>`, a `<sort>` or a `<shuffle>` are shown separated by commas: in
text, on screen, inside a `<math>`, and inside `<m>`, `<me>` and `<md>`. `displayWithCommas="false"`
shows them with nothing between them instead, on screen and in a `<text>`'s value; inside `<m>`,
`<me>` and `<md>` they keep spaces between them. It only changes how the items are shown, never what
they are, and in a `<math>` it has no effect: in brackets a list is its items written there, shown
with commas either way (LISTS-2.9), and outside brackets it is a type mismatch (LISTS-1.7).

A `<group>` and a `<module>` are never lists. Their value is their content, so in a `<math>` the
items of a `<group>` multiply. `displayWithCommas` on a group puts commas between its items when
shown, and changes nothing else. A `<conditionalContent>` has no `displayWithCommas`.

An `<m>`, `<me>` or `<md>` shows LaTeX and computes nothing, so a list there is shown as if its
items were written there, with commas (spaces under `displayWithCommas="false"`), and is never
judged as a type: `<m>$l + 1</m>` shows the items and then `+ 1`, with no diagnostic. An empty
list shows nothing.

`displayWithCommas` was written `asList` before; `asList` is still read, with a deprecation
warning, until the cells core. The `<asList>` tag is gone: write `<group displayWithCommas>`.

**Examples.**

| Written                                                                | Result                      |
| ---------------------------------------------------------------------- | --------------------------- |
| `<math>(<repeat for="2 3" valueName="v">$v</repeat>)</math>`           | shows `(2, 3)`              |
| `<math simplify>(<group><math>2</math><math>3</math></group>)</math>`  | shows `6`                   |
| `<math>(<sequence from="2" to="3" displayWithCommas="false"/>)</math>` | shows `(2, 3)`              |
| `<list type="text" displayWithCommas="false">0x 2 A</list>`            | shows `0x2A`                |
| `<p><group displayWithCommas><text>a</text><text>b</text></group></p>` | shows `a, b`                |
| `<list name="l">1 2 3</list><m>$l + 1</m>`                             | shows `1, 2, 3 1, 2, 3 + 1` |

**Exceptions.**

- A list alone in a `<math>`, outside brackets, is a type mismatch: LISTS-1.7.
- Commas in nested lists, and around items that can't be in a list: LISTS-2.1.
- A `<group>` holding one component stands for it: LISTS-2.4.
- In an `<ol>` or a `<ul>`, the `<li>`s a `<repeat>`, a selection or any other composite makes are
  the list's own items: drawn with its markers and numbered among its other items, with no commas
  between them (`ol.marker`).

**Why.** An author who repeats or gathers values means several values; one who writes a group
means its content.

**Related.** LISTS-2.1, LISTS-2.9, LISTS-1.7, PLACEMENT-1.1, VALUES-2.7.

**Status.** Known violations: #2845 (`displayWithCommas` is not a name yet: it is an error, and
`asList` is read with no warning), #2747 (`asList` makes a `<group>` in a `<math>` a list).

**Cases.**

```yaml case
name: a repeat in brackets is a tuple of its items
doenetML: <math>(<repeat for="2 3" valueName="v">$v</repeat>)</math>
expect: { shows: "(2, 3)" }
```

```yaml case
name: "a group in a math is its content: its items multiply"
doenetML: <math simplify>(<group><math>2</math><math>3</math></group>)</math>
expect: { shows: "6" }
```

```yaml case
principle: LISTS-2.9
name: displayWithCommas off changes only how items show
doenetML: <math>(<sequence from="2" to="3" displayWithCommas="false"/>)</math>
expect: { shows: "(2, 3)" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
name: displayWithCommas on a group puts commas between its items
doenetML: <p><group displayWithCommas><text>a</text><text>b</text></group></p>
expect: { shows: "a, b" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas"'
```

```yaml case
name: a list in an m shows its items, with no diagnostic
doenetML: <list name="l">1 2 3</list><m>$l + 1</m>
expect: { shows: "1, 2, 3 1, 2, 3 + 1" }
```

```yaml case
name: a collect's displayWithCommas="false", written asList before, shows its entries with nothing between them
doenetML: |
    <p name="p">An <text>apple</text>, a <text>banana</text>.</p>
    <p name="pd"><collect componentType="text" from="$p"/></p>
    <p name="pw"><collect componentType="text" from="$p" displayWithCommas="false"/></p>
    <p name="pa"><collect componentType="text" from="$p" asList="false"/></p>
expect:
    shows: "An apple, a banana. apple, banana apple banana apple banana"
    # shows ignores spaces; the paragraphs' text is read exactly
    references:
        - { ref: $pd.text, value: "apple, banana" }
        - { ref: $pw.text, value: "applebanana" }
        - { ref: $pa.text, value: "applebanana" }
    diagnostics:
        - { level: warning, marks: asList="false", code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas on a collect is ignored, and asList is read with no warning"
        fails:
            - "after the load: shows"
            - "after the load: $pw.text is"
            - 'after the load: no warning at "asList=\"false\""'
```

```yaml case
name: a repeat's iterations show with nothing between them under displayWithCommas="false"
doenetML: |
    <p><repeat for="1 2 3" valueName="v"><number>$v^2</number></repeat></p>
    <p><repeat displayWithCommas="false" for="1 2 3" valueName="v"><number>$v^2</number></repeat></p>
expect: { shows: "1, 4, 9 1 4 9" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004, and the commas stay"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
name: a repeatForSequence shows commas, and nothing between its iterations with displayWithCommas false
doenetML: |
    <p><repeatForSequence to="3" valueName="v"><number>$v^2</number>x</repeatForSequence></p>
    <p><repeatForSequence to="3" valueName="v" displayWithCommas="false"><number>$v^2</number>x</repeatForSequence></p>
expect: { shows: "1x, 4x, 9x 1x4x9x" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: an error, and the items keep their commas"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
name: under displayWithCommas="false" a text holds the items with nothing between them
doenetML: |
    <p><list name="l" type="text" displayWithCommas="false">0x 2 A</list>|<sequence name="s" from="1" to="3" displayWithCommas="false"/></p>
    <p><text name="t">$l</text>|<text name="u">$s</text></p>
expect:
    shows: "0x2A|123 0x2A|123"
    # shows ignores spaces; the reference checks read each text exactly
    references:
        - { ref: $t.value, value: "0x2A" }
        - { ref: $u.value, value: "123" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004, and the commas stay"
        fails:
            - "after the load: shows"
            - "after the load: $t.value is"
            - "after the load: $u.value is"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
name: an iteration of several components is one item
doenetML: |
    <p><repeat for="1 2 3" valueName="v"><number>$v^2</number> x</repeat></p>
    <p><repeat for="1 2" valueName="v"><number>$v^2</number> <math>x</math></repeat></p>
expect: { shows: "1 x, 4 x, 9 x 1 x, 4 x" }
```

```yaml case
name: display settings on an extend of a repeat, and on a reference to it
doenetML: |
    <p name="p1"><repeat name="d" for="1 2 3" valueName="v"><number>$v^2</number></repeat></p>
    <p><repeat name="nc" displayWithCommas="false" for="1 2 3" valueName="v"><number>$v^2</number></repeat></p>
    <p>$d</p><p>$nc</p>
    <p><repeat extend="$d" displayWithCommas="false"/></p><p><repeat extend="$nc" displayWithCommas/></p>
    <p extend="$p1"/>
expect: { shows: "1, 4, 9 1 4 9 1, 4, 9 1 4 9 1 4 9 1, 4, 9 1, 4, 9" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004, and the commas stay"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas"'
```

```yaml case
name: points and vectors a repeat writes in text show separated by commas
doenetML: |
    <p><repeat for="1 2 3" valueName="v"><point>($v, $v+1)</point></repeat></p>
    <p><repeat for="1 2 3" valueName="v"><vector>($v, $v+1)</vector></repeat></p>
expect: { shows: "(1,2), (2,3), (3,4) (1,2), (2,3), (3,4)" }
```

```yaml case
name: asList on a repeat is still read, with a deprecation warning
doenetML: <p><repeatForSequence to="3" valueName="v" asList="false"><number>$v</number></repeatForSequence></p>
expect:
    shows: "123"
    diagnostics:
        - { level: warning, marks: asList="false" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
```

```yaml case
name: asList on a repeat, on an extend of it, through a reference to it and on an extend of its paragraph, is still read
doenetML: |
    <p name="p1"><repeat name="d" for="1 2 3" valueName="v"><number>$v^2</number></repeat></p>
    <p name="p2"><repeat name="nc" asList="false" for="1 2 3" valueName="v"><number>$v^2</number></repeat></p>
    <p>$d</p><p>$nc</p>
    <p><repeat extend="$d" asList="false"/></p><p><repeat extend="$nc" asList/></p>
    <p extend="$p2"/>
    <p name="p3"><repeat name="two" asList="false" for="1 2" valueName="v"><number>$v^2</number> x</repeat></p><p>$two</p>
expect:
    shows: "1, 4, 9 149 1, 4, 9 149 149 1, 4, 9 149 1 x4 x 1 x4 x"
    diagnostics:
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList'
    cells:
        ref: "#4643"
        reason: "an extend of the paragraph shows the iterations with commas"
        fails:
            - "after the load: shows"
```

```yaml case
name: asList on a repeatForSequence of several components, on an extend of it, through a reference to it and on an extend of its paragraph, is still read
doenetML: |
    <p><repeatForSequence to="2" valueName="v"><number>$v^2</number> <math>x</math></repeatForSequence></p>
    <p name="p1"><repeatForSequence name="nc" to="3" valueName="v" asList="false"><number>$v^2</number> x</repeatForSequence></p>
    <p name="p2"><repeatForSequence name="wc" to="3" valueName="v" asList><number>$v^2</number> <math>x</math></repeatForSequence></p>
    <p name="p3">$nc</p>
    <p>$wc</p>
    <p><repeatForSequence extend="$wc" asList="false"/></p>
    <p><repeatForSequence extend="$nc" asList="true"/></p>
    <p extend="$p1"/>
    <p extend="$p3"/>
expect:
    shows: "1 x, 4 x 1 x4 x9 x 1 x, 4 x, 9 x 1 x4 x9 x 1 x, 4 x, 9 x 1 x4 x9 x 1 x, 4 x, 9 x 1 x4 x9 x 1 x4 x9 x"
    diagnostics:
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="true" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList'
```

```yaml case
name: a select's picks show with nothing between them under displayWithCommas="false"
doenetML: <p><select numToSelect="2" type="number">5 5</select></p><p><select numToSelect="2" type="number" displayWithCommas="false">5 5</select></p>
expect: { shows: "5, 5 5 5" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004, and the picks show with commas"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
name: an extend of a select of several with displayWithCommas false shows its picks with nothing between them
variants: [1, 2]
doenetML: |
    <p><select name="s" numToSelect="2" type="number">1 2 3 4 5 6 7</select></p>
    <p><select extend="$s" displayWithCommas="false"/></p>
expect: { shows: "«a», «b» «a» «b»" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004, and the picks show with commas"
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - 'unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
name: asList false on an extend of a select of several is still read, with a deprecation warning
variants: [1, 2]
doenetML: |
    <p><select name="s" numToSelect="3" type="number">175 176 177 178 179 180 181</select></p>
    <p><select extend="$s" asList="false"/></p>
expect:
    shows: "«a», «b», «c» «a» «b» «c»"
    diagnostics:
        - { level: warning, marks: asList="false", code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'no warning at "asList=\"false\""'
```

```yaml case
name: asList false on a selectRandomNumbers and on a sampler is read, with a deprecation warning
doenetML: |
    <p>|<selectRandomNumbers name="s" from="175" to="205" numToSelect="3"/>|</p>
    <p>|<selectRandomNumbers extend="$s" asList="false"/>|</p>
    <p>|<sampleRandomNumbers name="t" from="175" to="205" numSamples="3"/>|</p>
    <p>|<sampleRandomNumbers extend="$t" asList="false"/>|</p>
expect:
    shows: "|«a», «b», «c»| |«a» «b» «c»| |«d», «e», «f»| |«d» «e» «f»|"
    diagnostics:
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
```

```yaml case
name: a sampler's displayWithCommas="false", written asList before, shows its numbers with nothing between them
doenetML: |
    <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2" numDraws="10"/></p>
    <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2" numDraws="10" displayWithCommas="false"/></p>
    <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2" numDraws="10" asList="false"/></p>
expect:
    shows: "5, 3, 2 5 3 2 5 3 2"
    diagnostics:
        - { level: warning, marks: asList="false", code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is an attribute the tag doesn't have, and asList is read with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
name: asList on an extend of a selection or a sampler is still read, with a deprecation warning
doenetML: |
    <variantControl uniqueVariants="false"/>
    <p><selectFromSequence name="s" from="1" to="3" numToSelect="3" sort/></p>
    <p><selectFromSequence extend="$s" asList="false"/></p>
    <p><selectPrimeNumbers name="u" from="2" to="5" numToSelect="3" sort/></p>
    <p><selectPrimeNumbers extend="$u" asList="false"/></p>
    <p><samplePrimeNumbers name="t" from="2" to="2" numSamples="3"/></p>
    <p><samplePrimeNumbers extend="$t" asList="false"/></p>
expect:
    shows: "1, 2, 3 1 2 3 2, 3, 5 2 3 5 2, 2, 2 2 2 2"
    diagnostics:
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
```

```yaml case
name: displayWithCommas of false on a list a math reads changes nothing
doenetML: |
    <p><math simplify>sum(<sequence to="4" displayWithCommas="false"/>)</math>|<math>(<repeat for="1 2" valueName="v" displayWithCommas="false"><number>$v</number></repeat>)</math></p>
expect: { shows: "10|(1, 2)" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
principle: LISTS-1.8
name: asList on a list is still read, with a deprecation warning, on a list of values, of objects and of content
doenetML: |
    <p><list asList="false">1 2 3</list>|<list type="text" asList="false">a b</list>|<list asList="false"><number>1</number><number>2</number></list>|<list asList="false"><point>(1,2)</point><point>(3,4)</point></list>|<list>1 2 3</list>|<list asList><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></list>|<mathList asList="false">x y</mathList></p>
expect:
    shows: "123|ab|12|(1, 2)(3, 4)|1, 2, 3|1 2, 3 4|xy"
    diagnostics:
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: <mathList asList="false">x y</mathList>, code: doenet-w0267 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: no warning at "asList"'
```

```yaml case
name: asList="false" changes only how a list shows, still read with a deprecation warning; in brackets and given to a function the items are the same
principle: [LISTS-1.7, LISTS-2.9]
doenetML: |
    <setup><list type="math" name="l" asList="false">3 4</list><function name="f" variables="a b">a - b</function></setup>
    <p><math>(<sequence length="3" asList="false"/>)</math>|<math simplify>sum(<sequence length="3" asList="false"/>)</math>|<math>($l)</math>|<math>$$f($l)</math>|<math>$l + 1</math>|<math><sequence length="2" asList="false"/> + 1</math>|<math>(<repeatForSequence length="2" valueName="v" asList="false">$v</repeatForSequence>)</math>|$l</p>
expect:
    shows: "(1, 2, 3)|6|(3, 4)|-1|＿ + 1 ⟦⟧|＿ + 1 ⟦⟧|(1, 2)|34"
    diagnostics:
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: error, marks: $l }
        - { level: error, marks: <sequence length="2" asList="false"/> }
expectedFailures:
    js:
        ref: "#3311, #2845"
        reason: "a warning, with no error box; asList is read with no warning"
        fails:
            - 'after the load: shows'
            - 'no warning at "asList=\"false\""'
            - 'no error at "$l"'
            - 'no error at "<sequence length=\"2\" asList=\"false\"/>"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"2\" asList=\"false\"/>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'no error at "<sequence length=\"2\" asList=\"false\"/>"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"2\" asList=\"false\"/>"'
```

```yaml case
name: a sort's displayWithCommas="false", written asList before, shows its items with nothing between them
doenetML: <p name="p"><sort name="s">3 1 2</sort>|<sort extend="$s" asList="false"/></p><p name="q"><sort extend="$s" displayWithCommas="false"/></p>
expect: { showsOf: [{ name: p, shows: "1, 2, 3|123" }, { name: q, shows: "123" }], diagnostics: [{ level: warning, marks: asList="false" }] }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004, and asList is read with no warning"
        fails:
            - "after the load: q shows"
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
name: a list in an m, an me or an md, alone, in brackets or in a sum, shows its items, with commas or without as it says, and nothing when it has none
doenetML: |
    <setup><list name="l">1 2 3</list><list name="f" displayWithCommas="false">1 2 3</list><list name="e"/><sequence name="s" from="1" to="3" displayWithCommas="false"/></setup>
    <p name="p"><m>$l</m>|<m>($l)</m>|<m>$f + 1</m>|<m>$e</m>|<m>($e)</m>|<m>$e + 1</m>|<m>$s</m></p><p name="q">{<me>($l) + 1</me>|<me>$f</me>|<me>$e</me>}</p><md name="d"><mrow>$l + 1</mrow><mrow>($f)</mrow></md>
expect:
    showsOf:
        - { name: p, shows: "1, 2, 3|(1, 2, 3)|1 2 3 + 1||()|+ 1|1 2 3" }
        - { name: q, shows: "{(1, 2, 3) + 1|1 2 3|}" }
        - { name: d, shows: '\notag 1, 2, 3 + 1\\\notag (1 2 3)' }
expectedFailures:
    js:
        ref: "#2845"
        reason: "the core has no displayWithCommas, so the commas stay and it is an error"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: d shows"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

### LISTS-2.1: in nested lists the innermost decides its commas, and each item of the outer list is one item

**Rule.** Where lists and groups nest, each list puts commas between its own items:

- the innermost tag decides for what it holds; a list inside a `<group>` keeps its commas, and a
  group's items stay without them;
- an inner list, and each iteration of a repeat, is one item of the outer list: a repeat whose
  template holds a list of two shows `1, 9, 2, 9`;
- one item that can't sit in a list (a block such as a `<p>`) turns the list's commas off. In an
  iteration of a repeat, an error box is inline when what it marks is, so in an inline iteration
  it leaves the commas on. An item of a `<list>`, a `<sort>` or a `<shuffle>` never holds an error
  box: an item in error shows `＿`, and the box follows the list (DIAGNOSTICS-2.5);
- an empty item and a hidden item are skipped, so no comma is doubled;
- whitespace between items becomes the comma;
- a reference to a list keeps its commas;
- inside a `<math>`, a list in brackets is its items (LISTS-2.9); outside them it is an error,
  with a blank there (LISTS-1.7).

`hide` decides what is shown, never what a list holds (LISTS-1.5).

**Examples.**

| Written                                                                                         | Result             |
| ----------------------------------------------------------------------------------------------- | ------------------ |
| `<p><group><list>1 2</list><list>3 4</list></group></p>`                                        | shows `1, 23, 4`   |
| `<p><repeatForSequence from="1" to="2" valueName="v"><list>$v 9</list></repeatForSequence></p>` | shows `1, 9, 2, 9` |
| `<p><list><number hide>1</number><number>2</number><number>3</number></list></p>`               | shows `2, 3`       |

**Related.** LISTS-1.1, LISTS-1.5.

**Status.** Known violations: #3303 (the JavaScript core: an error box in an item turns the
list's commas off).

**Cases.**

```yaml case
name: a list inside a group keeps its commas
doenetML: <p><group><list>1 2</list><list>3 4</list></group></p>
expect: { shows: "1, 23, 4" }
```

```yaml case
name: each iteration is one item of the outer list
doenetML: <p><repeatForSequence from="1" to="2" valueName="v"><list>$v 9</list></repeatForSequence></p>
expect: { shows: "1, 9, 2, 9" }
```

```yaml case
principle: LISTS-1.5
name: a hidden item is skipped
doenetML: <p><list><number hide>1</number><number>2</number><number>3</number></list></p>
expect: { shows: "2, 3" }
```

```yaml case
name: an error box is inline where what it marks is, so the commas stay
doenetML: <repeat for="1 2" valueName="v"><bogus/>$v</repeat>
expect:
    shows: ⟦e0002⟧ 1, ⟦e0002⟧ 2
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
expectedFailures:
    js:
        ref: "#3303"
        reason: "the error box turns the commas off: `⟦e0002⟧1⟦e0002⟧2`"
        fails:
            - "after the load: shows"
```

```yaml case
name: points and vectors in a repeat keep their commas in a paragraph
doenetML: |
    <p><repeatForSequence to="2" valueName="v"><point>($v, 2$v)</point></repeatForSequence></p>
    <p><repeatForSequence to="2" valueName="v"><vector>($v, 2$v)</vector></repeatForSequence></p>
    <p><repeatForSequence to="3" valueName="v"><angle>$v</angle></repeatForSequence></p>
expect: { shows: "(1, 2), (2, 4) (1, 2), (2, 4) 1, 2, 3" }
```

```yaml case
name: lines in a repeat keep their commas in a paragraph
doenetML: <p><repeatForSequence to="3" valueName="v"><line>y=$v</line></repeatForSequence></p>
expect: { shows: "y = 1, y = 2, y = 3" }
```

```yaml case
name: lines and angles a repeat writes in a paragraph keep their commas
doenetML: |
    <p><repeat for="1 2 3" valueName="v"><line>y=$v</line></repeat></p>
    <p><repeat for="1 2 3" valueName="v"><angle>$v</angle></repeat></p>
expect: { shows: "y = 1, y = 2, y = 3 1, 2, 3" }
```

```yaml case
name: rows and cells a repeat makes are rows and cells, with no commas between them
principle: PLACEMENT-1.1
doenetML: |
    <tabular>
      <row><cell>H1</cell><cell>H2</cell></row>
      <repeat for="5 7" valueName="v" indexName="i"><row><cell>$i</cell><cell>$v</cell></row></repeat>
    </tabular>
    <tabular><row><cell>N</cell><repeat for="5 7" valueName="v"><cell>$v</cell></repeat><cell>end</cell></row></tabular>
expect: { shows: "H1 H2 1 5 2 7 N 5 7 end" }
```

```yaml case
name: rows a repeatForSequence or a select makes have no commas between them
principle: PLACEMENT-1.1
doenetML: |
    <tabular><repeatForSequence from="1" to="2" valueName="i"><row><cell>$i</cell></row></repeatForSequence></tabular>
    <tabular><select numToSelect="2"><option><row><cell>a</cell></row></option><option><row><cell>a</cell></row></option></select></tabular>
expect: { shows: "1 2 a a" }
```

```yaml case
name: a group with asList puts commas between its items, the innermost tag deciding, a group or an iteration inside is one item, in what is shown and in the text
doenetML: |
    <p name="a"><list>1 2 3 4</list>|<list>1</list>|Values: <list>1 2</list>.</p>
    <p name="b"><group asList><number>1</number><number>2</number></group>|<group><number>1</number><number>2</number></group>|<group asList="false"><list>1 2 3</list></group>|<group asList><list asList="false">1 2 3</list></group></p>
    <p name="c"><group asList><group><number>1</number><number>2</number></group><number>3</number></group>|<group asList><group asList><number>1</number><number>2</number></group><group asList><number>3</number><number>4</number></group></group></p>
    <p name="d"><repeatForSequence from="1" to="2" valueName="v"><list>$v 9</list></repeatForSequence>|<repeatForSequence asList="false" from="1" to="3" valueName="v"><number>$v</number></repeatForSequence></p>
expect:
    shows: "1, 2, 3, 4|1|Values: 1, 2. 1, 2|12|1, 2, 3|123 12, 3|1, 2, 3, 4 1, 9, 2, 9|123"
    references:
        - { ref: $a.text, value: "1, 2, 3, 4|1|Values: 1, 2." }
        - { ref: $b.text, value: "1, 2|12|1, 2, 3|123" }
        - { ref: $c.text, value: "12, 3|1, 2, 3, 4" }
        - { ref: $d.text, value: "1, 9, 2, 9|123" }
    diagnostics:
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList="false", code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList"'
            - 'after the load: no warning at "asList=\"false\""'
```

```yaml case
name: an empty item, an empty reference, a blank group and a hidden item are skipped, a reference with items is one item, and a hidden list shows nothing, in what is shown and in the text
doenetML: |
    <setup><sequence name="s" length="0"/><sequence name="s2" length="0"/><sequence name="s3" from="7" to="8"/></setup>
    <p name="a"><group asList><number>1</number><sequence length="0"/><number>2</number></group>|<group asList><sequence length="0"/><number>1</number><number>2</number></group>|<group asList><number>1</number><number>2</number><sequence length="0"/></group></p>
    <p name="b"><group asList><number hide>1</number><number>2</number><number>3</number></group>|<list hide>1 2 3</list>after</p>
    <p name="c"><group asList><number>1</number> <number>2</number> $s $s2 <number>3</number></group>|<group asList><number>1</number><group> </group><number>2</number></group>|<group asList><number>1</number> <number>2</number> $s3 <number>3</number></group>|<group asList><number>1</number> <number>2</number> <number>3</number></group></p>
expect:
    shows: "1, 2|1, 2|1, 2 2, 3|after 1, 2, 3|1, 2|1, 2, 7, 8, 3|1, 2, 3"
    references:
        - { ref: $a.text, value: "1, 2|1, 2|1, 2" }
        - { ref: $b.text, value: "2, 3|after" }
        - { ref: $c.text, value: "1, 2, 3|1, 2|1, 2, 7, 8, 3|1, 2, 3" }
    diagnostics:
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList"'
```

```yaml case
name: a display math among the items turns a group's commas off, wherever the group is, and a list inside keeps its own, in what is shown and in the text
doenetML: |
    <p name="a"><group asList><number>1</number><number>2</number><me>x</me></group></p>
    <p name="b"><group asList><list>1 2</list><me>x</me></group></p>
    <p name="c">lead <group asList><list>1 2</list><me>x</me></group></p>
expect:
    shows: "12x 1, 2x lead 1, 2x"
    references:
        - { ref: $a.text, value: "12x" }
        - { ref: $b.text, value: "1, 2x" }
        - { ref: $c.text, value: "lead 1, 2x" }
    diagnostics:
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
        - { level: warning, marks: asList, code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList"'
```

```yaml case
name: a reference to a list, an extend of it, a reference to a repeat, to an iteration, to one holding a repeat and to a group keep their commas, as does a list operator in a group, in what is shown and in the text
doenetML: |
    <setup><list name="nl">1 2 3</list><list name="nl4">1 2 3 4</list><repeatForSequence name="r" from="1" to="2">$nl4</repeatForSequence>
    <repeatForSequence from="1" to="2" name="rr" valueName="x"><repeatForSequence from="5" to="7" step="2" valueName="y"><number>$x+$y</number></repeatForSequence></repeatForSequence>
    <group name="g"><list>1 2 3</list></group><list name="nl3">3 1 2</list><cumulativeSum name="cs">$nl3</cumulativeSum></setup>
    <p name="a">$nl|<list extend="$nl"/>|$nl $nl</p>
    <p name="b">$r|$r[1]|$rr[1]</p>
    <p name="c">$g|<group extend="$g"/>|<list extend="$cs"/>|<group asList><differences>1 4 9</differences> <text>x</text></group></p>
expect:
    shows: "1, 2, 3|1, 2, 3|1, 2, 3 1, 2, 3 1, 2, 3, 4, 1, 2, 3, 4|1, 2, 3, 4|6, 8 1, 2, 3|1, 2, 3|3, 4, 6|3, 5, x"
    references:
        - { ref: $a.text, value: "1, 2, 3|1, 2, 3|1, 2, 3 1, 2, 3" }
        - { ref: $b.text, value: "1, 2, 3, 4, 1, 2, 3, 4|1, 2, 3, 4|6, 8" }
        - { ref: $c.text, value: "1, 2, 3|1, 2, 3|3, 4, 6|3, 5, x" }
    diagnostics:
        - { level: warning, marks: asList, code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList"'
    cells:
        ref: "#3837"
        reason: "the text of a paragraph that shows an iteration holding a repeat isn't known"
        fails:
            - 'after the load: $b.text is'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"b\">$r|$r[1]|$rr[1]</p>"'
```

```yaml case
name: a list made from the texts of a choice input's choices shows its commas or none as the list says, in a group that says otherwise too, and so do extends of its paragraph and of the group
doenetML: |
    <choiceInput name="ci"><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
    <p name="a">$ci.choiceTexts</p><p name="b"><list extend="$ci.choiceTexts" displayWithCommas="false"/></p><p name="c"><list extend="$ci.choiceTexts" displayWithCommas/></p>
    <p name="a2" extend="$a"/><p name="b2" extend="$b"/><p name="c2" extend="$c"/>
    <p name="d"><group name="nc" displayWithCommas><list extend="$ci.choiceTexts" displayWithCommas="false"/></group></p><p name="e"><group extend="$nc"/></p>
expect:
    showsOf: [{ name: a, shows: "yes, no, maybe" }, { name: b, shows: "yesnomaybe" }, { name: c, shows: "yes, no, maybe" }, { name: a2, shows: "yes, no, maybe" }, { name: b2, shows: "yesnomaybe" }, { name: c2, shows: "yes, no, maybe" }, { name: d, shows: "yesnomaybe" }, { name: e, shows: "yesnomaybe" }]
expectedFailures:
    js:
        ref: "#2845"
        reason: "the core has no displayWithCommas, so the commas stay and it is an error"
        fails:
            - 'after the load: b shows'
            - 'after the load: b2 shows'
            - 'after the load: d shows'
            - 'after the load: e shows'
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas"'
```

```yaml case
name: a group with commas holding text and a reference to a sequence puts them between the text and the terms, as terms are added and all taken away
doenetML: |
    <mathInput name="n" prefill="1"/><setup><sequence name="s" length="$n"/></setup>
    <p name="p"><group displayWithCommas>-6 $s-8</group></p>
expect: { showsOf: [{ name: p, shows: "-6, 1, -8" }], diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "-6, 1, 2, -8" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "-6, -8" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "-6, 1, 2, -8" }] } }
expectedFailures:
    js:
        ref: "#2845, #3949"
        reason: "the core has no displayWithCommas, so there are no commas beside the text and it is an error; no info at load where a reader could cause it"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeMath): p shows'
            - 'after step 3 (typeMath): p shows'
            - 'no info at "length=\"$n\""'
            - 'unexpected error doenet-e0004 at "displayWithCommas"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

### LISTS-1.2: a list is read, shown and indexed as its entries

**Rule.** Any tag that reads a list reads one child per entry, whether the list is written, a
`<sequence>`, or a `<collect>`, `<sort>` or `<shuffle>` of values. `$l[2]` is the second entry, and
`$l.numItems` the number of entries. A change written to an entry goes to where the entry comes
from: an input bound to `$s[1]` of `<sort>5 3 1</sort>` changes the `1`, and the sort sorts again. A
drag stays with the point it started on: when one drag of a sorted point, from press to release,
takes it past its neighbor, the point grabbed keeps moving and the neighbor doesn't, though the sort
reorders; once it is let go, `$s[1]` is whichever point is now first.

**Examples.**

| Written                                                                         | Result                                               |
| ------------------------------------------------------------------------------- | ---------------------------------------------------- |
| `<list name="l">5 3 1</list><p>$l[2] $l.numItems</p>`                           | shows `5, 3, 1 3 3`                                  |
| `<list name="l">1 2 3</list><list name="m" type="number">$l</list><p>$m[2]</p>` | shows `1, 2, 3 1, 2, 3 2`                            |
| `<sort name="s">5 3 1</sort><mathInput name="mi">$s[1]</mathInput>`             | shows `1, 3, 5 [1]`. Type `7` in `mi`: `3, 5, 7 [3]` |

**Exceptions.** An index past the end: VALUES-1.2. An index after a tag that is one thing:
LISTS-1.3. A list in a `<considerAsResponses>` is one response, not one for each entry:
answer.consider-as-responses.

**Related.** LISTS-1.3, LISTS-2.3, LISTS-1.4, INTERACTION-1.2.

**Status.** Known violations: #4314 (both cores: once one drag of a sorted point passes its
neighbor, the rest of the drag moves the neighbor), #3178 (the JavaScript core: no warning at an
input bound to a collected entry that is fixed), #5313 (both cores: a change to the tail of an entry
that is a vector written with its head moves the vector whole, or does nothing), #4856, #4920 and
#5307 (the cells core: a drag of an entry of a list of vectors written as text or given by reference
does nothing, one given by reference has no tail, neither of these has a magnitude, and one that is
a repeat's value has no head, tail or magnitude), #4872 (the cells core: the list a `<round>` makes
of a tuple is one entry in another list).

**Cases.**

```yaml case
name: an index is an entry, numItems the count
doenetML: <list name="l">5 3 1</list><p>$l[2] $l.numItems</p>
expect: { shows: "5, 3, 1 3 3" }
```

```yaml case
name: an index into an extend of a list, both in a setup, is its entry
principle: REFERENCES-1.2
doenetML: <setup><list name="l" type="math">a b c</list><list extend="$l" name="m"/></setup><p>$m[2]</p>
expect: { shows: b }
```

```yaml case
name: a list read by a list is its entries
doenetML: <list name="l">1 2 3</list><list name="m" type="number">$l</list><p>$m[2]</p>
expect: { shows: "1, 2, 3 1, 2, 3 2" }
```

```yaml case
name: a change to a sort's entry goes to its source, and it sorts again
doenetML: <sort name="s">5 3 1</sort><mathInput name="mi">$s[1]</mathInput>
expect: { shows: "1, 3, 5 [1]" }
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect: { shows: "3, 5, 7 [3]" }
```

```yaml case
principle: LISTS-1.4
name: what is typed in a collected input, or in an extend of one, goes to its source
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p><repeatForSequence length="$n" name="r"><mathInput name="mi"/></repeatForSequence></p>
    <p><collect name="col" componentType="mathInput" from="$r"/></p>
    <p><mathInput name="e" extend="$col[1]"/></p>
expect: { shows: "[1] [] [] []", diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: '<mathInput name="e" extend="$col[1]"/>' }] }
steps:
    - {
          do: typeMath,
          name: n,
          value: "2",
          expect: { shows: "[2] [], [] [], [] []" },
      }
    - {
          do: typeMath,
          name: "col[2]",
          value: "y",
          expect: { shows: "[2] [], [y] [], [y] []" },
      }
    - {
          do: typeMath,
          name: e,
          value: "x",
          expect: { shows: "[2] [x], [y] [x], [y] [x]" },
      }
    - {
          do: typeMath,
          name: "r[2].mi",
          value: "z",
          expect: { shows: "[2] [x], [z] [x], [z] [x]" },
      }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "<mathInput name=\"e\" extend=\"$col[1]\"/>"'
    cells:
        ref: "#3798, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "<mathInput name=\"e\" extend=\"$col[1]\"/>"'
```

```yaml case
name: what is typed in an entry of a reference to a collect of inputs goes to its source, as the count changes
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p><repeatForSequence length="$n" name="r"><mathInput name="mi"/></repeatForSequence></p>
    <p><collect name="col" componentType="mathInput" from="$r"/></p>
    <p><group name="gc">$col</group></p>
    <p>v: <repeat for="$col" valueName="v">$v.value</repeat></p>
expect: { shows: "[1] [] [] [] v: ＿", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: "gc[1]", value: "x", expect: { shows: "[1] [x] [x] [x] v: x" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] [x], [], [] [x], [], [] [x], [], [] v: x, ＿, ＿" } }
    - { do: typeMath, name: "gc[3]", value: "z", expect: { shows: "[3] [x], [], [z] [x], [], [z] [x], [], [z] v: x, ＿, z" } }
    - { do: typeMath, name: "col[2]", value: "y", expect: { shows: "[3] [x], [y], [z] [x], [y], [z] [x], [y], [z] v: x, y, z" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] v:" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] [x], [y] [x], [y] [x], [y] v: x, y" } }
    - do: typeMath
      name: "gc[1]"
      value: "u"
      expect: { references: [{ ref: "$r[1].mi", value: "u" }] }
    - { do: typeMath, name: "gc[2]", value: "w", expect: { shows: "[2] [u], [w] [u], [w] [u], [w] v: u, w" } }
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
name: what is typed in an entry of a reference to a group holding a collect of inputs, or a reference to one, goes to its source, and references to its values follow
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p><repeatForSequence length="$n" name="r"><mathInput name="mi"/></repeatForSequence></p>
    <group name="g3"><collect name="col" componentType="mathInput" from="$r"/></group>
    <group name="g3a">$col</group>
    <p><group name="w">$g3</group></p>
    <p><group name="w2">$g3a</group></p>
    <group name="al1"><list type="math" name="values1"><repeat for="$col" valueName="v">$v.value</repeat></list></group>
    <p>1a: <group name="al1a"><list name="values1a" extend="$values1"/></group></p>
    <p>1b: <group name="al1b" extend="$al1"/></p>
    <p>1c: <group>$values1a</group></p>
    <p>1d: $al1a</p>
    <p>1e: $al1b</p>
expect: { shows: "[1] [] [] [] [] [] ＿ 1a: ＿ 1b: ＿ 1c: ＿ 1d: ＿ 1e: ＿", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: "r[1].mi", value: "x", expect: { shows: "[1] [x] [x] [x] [x] [x] x 1a: x 1b: x 1c: x 1d: x 1e: x" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] [x], [], [] [x], [], [] [x], [], [] [x], [], [] [x], [], [] x, ＿, ＿ 1a: x, ＿, ＿ 1b: x, ＿, ＿ 1c: x, ＿, ＿ 1d: x, ＿, ＿ 1e: x, ＿, ＿" } }
    - { do: typeMath, name: "w[2]", value: "y", expect: { shows: "[3] [x], [y], [] [x], [y], [] [x], [y], [] [x], [y], [] [x], [y], [] x, y, ＿ 1a: x, y, ＿ 1b: x, y, ＿ 1c: x, y, ＿ 1d: x, y, ＿ 1e: x, y, ＿" } }
    - { do: typeMath, name: "w2[3]", value: "z", expect: { shows: "[3] [x], [y], [z] [x], [y], [z] [x], [y], [z] [x], [y], [z] [x], [y], [z] x, y, z 1a: x, y, z 1b: x, y, z 1c: x, y, z 1d: x, y, z 1e: x, y, z" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] 1a: 1b: 1c: 1d: 1e:" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] [x], [y] [x], [y] [x], [y] [x], [y] [x], [y] x, y 1a: x, y 1b: x, y 1c: x, y 1d: x, y 1e: x, y" } }
    - { do: typeMath, name: "w[1]", value: "u", expect: { shows: "[2] [u], [y] [u], [y] [u], [y] [u], [y] [u], [y] u, y 1a: u, y 1b: u, y 1c: u, y 1d: u, y 1e: u, y" } }
    - { do: typeMath, name: "w2[2]", value: "v", expect: { shows: "[2] [u], [v] [u], [v] [u], [v] [u], [v] [u], [v] u, v 1a: u, v 1b: u, v 1c: u, v 1d: u, v 1e: u, v" } }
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
principle: LISTS-2.2
name: a polygon's vertices read a collect of points as its entries
doenetML: |
    <graph name="g"><point>(1,2)</point><point>(3,4)</point><point>(5,0)</point></graph>
    <collect name="c" from="$g" componentType="point"/>
    <graph><polygon name="poly" vertices="$c"/></graph>
    <p>$poly.numVertices</p>
expect:
    shows: "[graph: point, point, point] (1, 2), (3, 4), (5, 0) [graph: polygon] 3"
    references:
        - { ref: "$poly.vertices[3]", value: "(5,0)" }
```

```yaml case
name: "a collect of values is read as its entries by each kind of parent"
doenetML: |
    <mathInput name="mi" prefill="x" />
    <section name="s">
      <math>$mi+1</math><number>3</number><text>apple</text><math displayDigits="5">3.14159265</math>
      <boolean>true</boolean><number>4.5</number><text>fig</text><boolean>false</boolean>
    </section>
    <p><collect componentType="math" from="$s" name="cm" /></p>
    <p><collect componentType="number" from="$s" name="cn" /></p>
    <p><collect componentType="text" from="$s" name="ct" /></p>
    <p><collect componentType="boolean" from="$s" name="cb" /></p>
    <math>($cm)</math>
    <math>$cm + 1</math>
    <p><sum>$cn</sum>|<count>$ct</count>|<text>$ct</text></p>
    <p><list>$cn 7</list>|<list>$cm z</list>|<list>$ct kiwi</list>|<list>$cb true</list></p>
    <p>$cm[2]|$cn[2]|$ct[1]|$cm</p>
    <math>$cm[1]^2</math>
expect:
    shows: "[x] x + 1 3 apple 3.1416 true 4.5 fig false x + 1, 3.1416 3, 4.5 apple, fig true, false (x + 1, 3.14) ＿ + 1 ⟦⟧ 7.5|2|apple, fig 3, 4.5, 7|x + 1, 3.1416, z|apple, fig, kiwi|true, false, true 3.1416|4.5|apple|x + 1, 3.1416 (x + 1)^{2}"
    diagnostics:
        - { level: error, marks: $cm }
steps:
    - do: typeMath
      name: mi
      value: y
      expect:
          shows: "[y] y + 1 3 apple 3.1416 true 4.5 fig false y + 1, 3.1416 3, 4.5 apple, fig true, false (y + 1, 3.14) ＿ + 1 ⟦⟧ 7.5|2|apple, fig 3, 4.5, 7|y + 1, 3.1416, z|apple, fig, kiwi|true, false, true 3.1416|4.5|apple|y + 1, 3.1416 (y + 1)^{2}"
          diagnostics:
              - { level: error, marks: $cm }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$cm"'
            - 'unexpected warning doenet-w0203 at "$cm"'
            - 'after step 1 (typeMath): shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$cm"'
            - 'unexpected warning doenet-w0203 at "$cm"'
            - 'after step 1 (typeMath): shows'
```

```yaml case
principle: INTERACTION-1.2
name: "a value written to a collected entry goes to its source"
doenetML: |
    <section name="s">
      <math>x</math>
      <number>3</number>
      <text>apple</text>
      <boolean>true</boolean>
      <math fixed>z</math>
    </section>
    <p><collect componentType="math" from="$s" name="cm" /></p>
    <collect componentType="number" from="$s" name="cn" hide />
    <collect componentType="text" from="$s" name="ct" hide />
    <collect componentType="boolean" from="$s" name="cb" hide />
    <mathInput name="mi" bindValueTo="$cm[1]" />
    <mathInput name="miFixed" bindValueTo="$cm[2]" />
    <mathInput name="ni" bindValueTo="$cn[1]" />
    <textInput name="ti" bindValueTo="$ct[1]" />
    <booleanInput name="bi" bindValueTo="$cb[1]" />
expect:
    diagnostics: &d [{ level: warning, marks: '<mathInput name="miFixed" bindValueTo="$cm[2]" />' }]
    shows: "x 3 apple true z x, z [x] [z] [3] [apple] [true]"
steps:
    - do: typeMath
      name: mi
      value: y
      expect:
          diagnostics: *d
          shows: "y 3 apple true z y, z [y] [z] [3] [apple] [true]"
    - do: typeMath
      name: miFixed
      value: w
      expect:
          diagnostics: *d
          shows: "y 3 apple true z y, z [y] [z] [3] [apple] [true]"
    - do: typeMath
      name: ni
      value: "5"
      expect:
          diagnostics: *d
          shows: "y 5 apple true z y, z [y] [z] [5] [apple] [true]"
    - do: typeText
      name: ti
      value: kiwi
      expect:
          diagnostics: *d
          shows: "y 5 kiwi true z y, z [y] [z] [5] [kiwi] [true]"
    - do: setBoolean
      name: bi
      value: false
      expect:
          diagnostics: *d
          shows: "y 5 kiwi false z y, z [y] [z] [5] [kiwi] [false]"
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the input bound to the fixed entry"
        fails:
            - 'no warning at "<mathInput name=\"miFixed\" bindValueTo=\"$cm[2]\" />"'
```

```yaml case
name: one drag of a sorted point past its neighbor keeps moving the point it started on
doenetML: |
  <setup><point name="A">(1,1)</point><point name="B">(3,1)</point><sort name="s" sortByComponent="1">$A $B</sort></setup>
  <graph><point name="P" extend="$s[1]"/></graph>
  <p>$A $B $s</p>
expect:
  shows: "[graph: point] (1, 1) (3, 1) (1, 1), (3, 1)"
steps:
  - do: drag
    name: P
    path: [[2, 5], [4, 5]]
    to: [5, 5]
    expect:
      shows: "[graph: point] (5, 5) (3, 1) (3, 1), (5, 5)"
expectedFailures:
  js:
    ref: "#4314"
    reason: "once the point grabbed passes its neighbor, the rest of the drag moves the neighbor"
    fails:
      - "after step 1 (drag): shows"
  cells:
    ref: "#4314"
    reason: "as on the JavaScript core: once the point grabbed passes its neighbor, the rest of the drag moves the neighbor"
    fails:
      - "after step 1 (drag): shows"
```

```yaml case
principle: INTERACTION-1.2
name: "a value written to a sorted entry goes to its source, a reference or a list's entry, and the sort sorts again"
doenetML: |
    <number name="a">5</number>
    <number name="b">1</number>
    <p><list name="nl">3 8</list></p>
    <p><sort name="s">$a $b $nl</sort></p>
    <mathInput name="mi1" bindValueTo="$s[1]" />
    <mathInput name="mi4" bindValueTo="$s[4]" />
expect:
    shows: "5 1 3, 8 1, 3, 5, 8 [1] [8]"
steps:
    - do: typeMath
      name: mi1
      value: "9"
      expect:
          shows: "5 9 3, 8 3, 5, 8, 9 [3] [9]"
    - do: typeMath
      name: mi4
      value: "4"
      expect:
          shows: "5 4 3, 8 3, 4, 5, 8 [3] [8]"
```

```yaml case
principle: INTERACTION-1.2
name: a value written to a shuffled entry goes to its source, a reference or a list's entry
variants: [1, 2, 3]
doenetML: |
    <number name="a">5</number>
    <p><list name="nl" type="number">5 5</list></p>
    <p name="ps"><shuffle name="s">$a $nl</shuffle></p>
    <p name="pt"><sort>$a $nl</sort></p>
    <mathInput name="mi" bindValueTo="$s[1]"/>
expect:
    showsOf:
        - { name: ps, shows: "5, 5, 5" }
        - { name: pt, shows: "5, 5, 5" }
steps:
    - do: typeMath
      name: mi
      value: "11"
      expect:
          showsOf:
              - { name: ps, shows: "11, 5, 5" }
              - { name: pt, shows: "5, 5, 11" }
```

```yaml case
principle: LISTS-2.11
name: a boolean set in an input bound to an entry of a list of booleans goes to its source, a piece or a boolean, in the list or a list nested in it
doenetML: |
    <p><list name="l" type="boolean">true <list name="m" type="boolean">true false</list> <boolean>true</boolean> <list name="n" type="boolean"><list name="o" type="boolean"><boolean>false</boolean> false</list></list></list></p>
    <booleanInput name="a">$l[1]</booleanInput><booleanInput name="b">$l[2]</booleanInput><booleanInput name="c">$l[4]</booleanInput><booleanInput name="d">$l[5]</booleanInput><booleanInput name="e">$l[6]</booleanInput>
    <p>$m | $n | $o | $l.numItems</p>
expect: { shows: "true, true, false, true, false, false [true][true][true][false][false] true, false | false, false | false, false | 6" }
steps:
    - do: setBoolean
      name: a
      value: false
      expect: { shows: "false, true, false, true, false, false [false][true][true][false][false] true, false | false, false | false, false | 6" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "false, false, false, true, false, false [false][false][true][false][false] false, false | false, false | false, false | 6" }
    - do: setBoolean
      name: c
      value: false
      expect: { shows: "false, false, false, false, false, false [false][false][false][false][false] false, false | false, false | false, false | 6" }
    - do: setBoolean
      name: d
      value: true
      expect: { shows: "false, false, false, false, true, false [false][false][false][true][false] false, false | true, false | true, false | 6" }
    - do: setBoolean
      name: e
      value: true
      expect: { shows: "false, false, false, false, true, true [false][false][false][true][true] false, false | true, true | true, true | 6" }
```

```yaml case
name: a list of each type is read as its entries by a math, a text, a sum, a count, a list, an index, a point and a boolean
doenetML: |
    <list name="nl" type="number">1 2.5 3</list>
    <list name="ml" type="math">x y+1 (a,b)</list>
    <list name="tl" type="text">a b c</list>
    <list name="bl" type="boolean">true false true</list>
    <list name="il" type="interval">(1,2) [3,4]</list>
    <p><math>$ml + 1</math> <text>$tl</text> <sum>$nl</sum> <count>$tl</count></p>
    <p><list type="number">$nl 4</list> | <list type="math">$ml z</list> | <list type="text">$tl d</list> | <list type="boolean">$bl false</list></p>
    <p>$nl[2] $ml[3] $tl[1] $bl[2] $il[2] $tl[$nl[1]] <point>($nl[1], $ml[1])</point> <boolean>$bl[1] and $bl[3]</boolean></p>
expect:
    shows: "1, 2.5, 3 x, y + 1, (a, b) a, b, c true, false, true (1, 2), [3, 4] ＿ + 1 ⟦⟧ a, b, c 6.5 3 1, 2.5, 3, 4 | x, y + 1, (a, b), z | a, b, c, d | true, false, true, false 2.5 (a, b) a false [3, 4] a (1, x) true"
    diagnostics:
        - { level: error, marks: $ml }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$ml"'
            - 'unexpected warning doenet-w0203 at "$ml"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$ml"'
            - 'unexpected warning doenet-w0203 at "$ml"'
```

```yaml case
name: a value typed into an entry of a list of each type goes to its source, a piece, a component written in it or a reference, and is kept through a reload
doenetML: |
    <math name="a">q</math>
    <list name="nl" type="number">1 2 3</list>
    <list name="ml" type="math">x <math>y</math> $a</list>
    <list name="tl" type="text">a b c</list>
    <list name="bl" type="boolean">true false</list>
    <mathInput name="mn" bindValueTo="$nl[2]"/><mathInput name="mm1" bindValueTo="$ml[1]"/><mathInput name="mm2" bindValueTo="$ml[2]"/><mathInput name="mm3" bindValueTo="$ml[3]"/><textInput name="ti" bindValueTo="$tl[3]"/><booleanInput name="bi" bindValueTo="$bl[2]"/>
expect: { shows: "q 1, 2, 3 x, y, q a, b, c true, false [2][x][y][q][c][false]" }
steps:
    - { do: typeMath, name: mn, value: "9", expect: { shows: "q 1, 9, 3 x, y, q a, b, c true, false [9][x][y][q][c][false]" } }
    - { do: typeMath, name: mm1, value: "u", expect: { shows: "q 1, 9, 3 u, y, q a, b, c true, false [9][u][y][q][c][false]" } }
    - { do: typeMath, name: mm2, value: "v", expect: { shows: "q 1, 9, 3 u, v, q a, b, c true, false [9][u][v][q][c][false]" } }
    - { do: typeMath, name: mm3, value: "w", expect: { shows: "w 1, 9, 3 u, v, w a, b, c true, false [9][u][v][w][c][false]" } }
    - { do: typeText, name: ti, value: "zz", expect: { shows: "w 1, 9, 3 u, v, w a, b, zz true, false [9][u][v][w][zz][false]" } }
    - { do: setBoolean, name: bi, value: true, expect: { shows: "w 1, 9, 3 u, v, w a, b, zz true, true [9][u][v][w][zz][true]" } }
    - { do: reload, expect: { shows: "w 1, 9, 3 u, v, w a, b, zz true, true [9][u][v][w][zz][true]" } }
```

```yaml case
principle: LISTS-1.8
name: pieces, components written in it and references are a list's entries, in lists of each value type, and follow their sources
doenetML: |
    <math name="a">q</math><number name="n">5</number><text name="t">hi</text><boolean name="bo">false</boolean>
    <p><list name="ml" type="math">x <math>y</math> $a $n z</list> | <list name="nl" type="number">1 <number>2</number> $n <math>3+1</math> 6</list> | <list name="tl" type="text">a <text>b</text> $t c</list> | <list name="bl" type="boolean">true <boolean>false</boolean> $bo</list></p>
    <p>$ml[2] $ml[3] $nl[3] $tl[3] $bl[3]</p>
    <mathInput name="ma" bindValueTo="$a"/><mathInput name="mn" bindValueTo="$n"/>
expect: { shows: "q 5 hi false x, y, q, 5, z | 1, 2, 5, 4, 6 | a, b, hi, c | true, false, false y q 5 hi false [q][5]" }
steps:
    - { do: typeMath, name: ma, value: "r", expect: { shows: "r 5 hi false x, y, r, 5, z | 1, 2, 5, 4, 6 | a, b, hi, c | true, false, false y r 5 hi false [r][5]" } }
    - { do: typeMath, name: mn, value: "9", expect: { shows: "r 9 hi false x, y, r, 9, z | 1, 2, 9, 4, 6 | a, b, hi, c | true, false, false y r 9 hi false [r][9]" } }
```

```yaml case
name: a list operator's results are read as its entries by each kind of parent, as their number changes
doenetML: |
    <mathInput name="n" prefill="3"/>
    <setup><list name="pop">30 45 12 60</list><cumulativeSum name="cum">$pop</cumulativeSum><sequence name="draws" from="40" step="40" length="$n"/><searchSorted name="which" target="$draws">$cum</searchSorted><sortIndices name="perm">$pop</sortIndices></setup>
    <p name="p1">$which|The draws are in $which.</p>
    <p name="p2"><math>($which)</math>|<math>$which + 1</math>|<math>($perm)</math>|<text>$cum</text>|<text>$perm</text></p>
    <p name="p3"><sum>$which</sum>|<count>$which</count></p><p name="p5"><list type="number">$which</list>|<list type="math">$cum</list></p>
    <p name="p4">$which[2]|$pop[$perm[1]]|<cumulativeSum>$which</cumulativeSum>|<sort>$perm</sort>|<point>($cum[1], $cum[2])</point>|<number><indexOf target="45">$pop</indexOf></number></p>
expect:
    shows: "[3] 2, 3, 4|The draws are in 2, 3, 4. (2, 3, 4)|＿ + 1 ⟦⟧|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 9|3 2, 3, 4|30, 75, 87, 147 3|12|2, 5, 9|1, 2, 3, 4|(30, 75)|2"
    diagnostics:
        - { level: error, marks: $which }
        - { level: info, marks: "$which[2]" }
        - { level: info, marks: $which, code: doenet-i0064 }
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "5"
      expect:
          shows: "[5] 2, 3, 4, 5, 5|The draws are in 2, 3, 4, 5, 5. (2, 3, 4, 5, 5)|＿ + 1 ⟦⟧|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 19|5 2, 3, 4, 5, 5|30, 75, 87, 147 3|12|2, 5, 9, 14, 19|1, 2, 3, 4|(30, 75)|2"
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] 2|The draws are in 2. 2|＿ + 1 ⟦⟧|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 2|1 2|30, 75, 87, 147 ＿|12|2|1, 2, 3, 4|(30, 75)|2"
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] |The draws are in . ＿|＿ + 1 ⟦⟧|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 0|0 |30, 75, 87, 147 ＿|12||1, 2, 3, 4|(30, 75)|2"
          showsOf:
              - { name: p1, shows: "|The draws are in ." }
              - { name: p2, shows: "＿|＿ + 1 ⟦⟧|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4" }
              - { name: p3, shows: "0|0" }
              - { name: p5, shows: "|30, 75, 87, 147" }
              - { name: p4, shows: "＿|12||1, 2, 3, 4|(30, 75)|2" }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] 2, 3|The draws are in 2, 3. (2, 3)|＿ + 1 ⟦⟧|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 5|2 2, 3|30, 75, 87, 147 3|12|2, 5|1, 2, 3, 4|(30, 75)|2"
expectedFailures:
    js:
        ref: "#3311, #1499, #3949"
        reason: "a warning, with no error box; an index past an end that can change has no info; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after the load: shows'
            - 'no error at "$which"'
            - 'no info at "$which[2]"'
            - 'no info at "$which"'
            - 'no info at "length=\"$n\""'
            - 'unexpected warning doenet-w0203 at "$which"'
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
            - 'after step 3 (typeMath): shows'
            - 'after step 3 (typeMath): p2 shows'
            - 'after step 4 (typeMath): shows'
    cells:
        ref: "#3311, #5180, #3798"
        reason: "a warning, with no error box; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'no error at "$which"'
            - 'no info at "$which[2]"'
            - 'no info at "$which"'
            - 'no info at "length=\"$n\""'
            - 'unexpected warning doenet-w0203 at "$which"'
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
            - 'after step 3 (typeMath): shows'
            - 'after step 3 (typeMath): p2 shows'
            - 'after step 4 (typeMath): shows'
```

```yaml case
name: a repeat goes over a list operator's results, and a collect gathers them, as their number changes
doenetML: |
    <mathInput name="n" prefill="3"/>
    <setup><sequence name="sq" length="$n"/></setup>
    <section name="sec"><cumulativeSum name="cum">$sq</cumulativeSum><math>x</math></section>
    <p><repeat for="$cum" valueName="c" indexName="i"><text>$i:$c</text></repeat>|<repeat for="$cum" valueName="c"><math>2$c</math></repeat>|<collect componentType="math" from="$sec"/></p>
expect:
    shows: "[3] 1, 3, 6 x 1:1, 2:3, 3:6|2 1, 2 3, 2 6|1, 3, 6, x"
    diagnostics:
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: typeMath, name: n, value: "4", expect: { shows: "[4] 1, 3, 6, 10 x 1:1, 2:3, 3:6, 4:10|2 1, 2 3, 2 6, 2 10|1, 3, 6, 10, x" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] x ||x" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] 1, 3 x 1:1, 2:3|2 1, 2 3|1, 3, x" } }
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
principle: PLACEMENT-1.1
name: a list operator's results are drawn where it is written, before what follows it, in a graph too, as their number changes
doenetML: |
    <mathInput name="n" prefill="2"/>
    <setup><sequence name="sq" length="$n"/></setup>
    <p>Sums: <cumulativeSum>$sq</cumulativeSum>.</p>
    <section><cumulativeSum>$sq</cumulativeSum><p>A</p><p>B</p></section>
    <graph name="g"><cumulativeSum>$sq</cumulativeSum><point>(1,2)</point><description>D</description></graph>
    <section><sortIndices>$sq</sortIndices><repeat for="1 2"><mathInput/></repeat></section>
    <p><sortIndices>30 10 20</sortIndices></p>
expect:
    shows: "[2] Sums: 1, 3. 1, 3 A B [graph: math, math, point] 1, 2 [], [] 2, 3, 1"
    renders: { g: { description: D } }
    diagnostics:
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] Sums: . A B [graph: point] [], [] 2, 3, 1" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] Sums: 1. 1 A B [graph: math, point] 1 [], [] 2, 3, 1" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] Sums: 1, 3, 6. 1, 3, 6 A B [graph: math, math, math, point] 1, 2, 3 [], [] 2, 3, 1" } }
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
name: a list of points is read as its points by a paragraph, a math in brackets, a list, a repeat, a comparison and maxNumber
doenetML: |
    <list name="pl" type="point">(1,2) (3,4) (5,6)</list>
    <list name="pl2" type="point">$pl (7,8)</list>
    <list name="same" type="point">(1,2) (3,4) (5,6)</list><list name="shorter" type="point">(1,2) (3,4)</list>
    <p name="p">$pl | <math>($pl)</math> | $pl[2] $pl[2].x $pl[3].y | $pl[1].coords $pl[2].coords[1] $pl[1].numDimensions</p>
    <p name="q"><repeat for="$pl" valueName="v">$v.xs</repeat> | $pl.numItems $pl2.numItems | <boolean>$pl = $same</boolean> <boolean>$pl = $shorter</boolean></p>
    <p name="m"><list type="point" maxNumber="2">(1,2) (3,4) (5,6)</list></p>
    <graph><repeat for="$pl" valueName="v" name="r"><point name="P">($v.x+10, $v.y)</point></repeat></graph>
expect:
    showsOf:
        - { name: pl2, shows: "(1, 2), (3, 4), (5, 6), (7, 8)" }
        - { name: p, shows: "(1, 2), (3, 4), (5, 6) | ( ( 1, 2 ), ( 3, 4 ), ( 5, 6 ) ) | (3, 4) 3 6 | (1, 2) 3 2" }
        - { name: q, shows: "1, 2, 3, 4, 5, 6 | 3 4 | true false" }
        - { name: m, shows: "(1, 2), (3, 4)" }
    renders: { "r[1].P": { coords: [11, 2] }, "r[3].P": { coords: [15, 6] } }
```

```yaml case
principle: SAVING-2.1
name: a list of points in a graph is drawn as its points, a reference to it and an extend draw them again, and a drag of an entry in any moves it in all, kept through a reload
doenetML: |
    <graph name="g"><list name="pl" type="point">(1,2) (3,4) (5,6)</list></graph>
    <graph name="g2">$pl</graph><graph name="g3"><list name="pl3" extend="$pl"/></graph><graph name="g4">$pl[2]</graph>
    <p name="p">$pl | $pl3 | $pl[2].x</p>
expect:
    shows: "[graph: point, point, point] [graph: point, point, point] [graph: point, point, point] [graph: point] (1, 2), (3, 4), (5, 6) | (1, 2), (3, 4), (5, 6) | 3"
steps:
    - { do: drag, name: "pl[1]", to: [-1, -2], expect: { showsOf: [{ name: p, shows: "(-1, -2), (3, 4), (5, 6) | (-1, -2), (3, 4), (5, 6) | 3" }] } }
    - { do: drag, name: "pl3[2]", to: [7, 8], expect: { showsOf: [{ name: p, shows: "(-1, -2), (7, 8), (5, 6) | (-1, -2), (7, 8), (5, 6) | 7" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(-1, -2), (7, 8), (5, 6) | (-1, -2), (7, 8), (5, 6) | 7" }] } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the case runner can't name an entry of a list on this core"
        fails:
            - 'after step 1 (drag): Error: "pl[1]" does not resolve: notFound'
```

```yaml case
principle: SAVING-2.1
name: a point extending an entry of a list of points, or in a list of them, is dragged as what the entry comes from, a piece, a point or a reference, kept through a reload
doenetML: |
    <point name="P">(9,10)</point>
    <graph name="g"><list name="pl" type="point"><point name="A">(1,2)</point>(3,4) $P</list></graph>
    <graph><point name="E1" extend="$pl[1]"/><point name="E2" extend="$pl[2]"/><point name="E3" extend="$pl[3]"/></graph>
    <p name="p">$pl | $A | $P</p><mathInput name="mi" bindValueTo="$pl[2]"/>
expect:
    renders: { E1: { coords: [1, 2] }, E2: { coords: [3, 4] }, E3: { coords: [9, 10] } }
    showsOf: [{ name: p, shows: "(1, 2), (3, 4), (9, 10) | (1, 2) | (9, 10)" }, { name: mi, shows: "[(3,4)]" }]
steps:
    - { do: drag, name: E1, to: [-1, -2], expect: { showsOf: [{ name: p, shows: "(-1, -2), (3, 4), (9, 10) | (-1, -2) | (9, 10)" }] } }
    - { do: drag, name: E2, to: [-3, -4], expect: { showsOf: [{ name: p, shows: "(-1, -2), (-3, -4), (9, 10) | (-1, -2) | (9, 10)" }, { name: mi, shows: "[(-3,-4)]" }] } }
    - { do: drag, name: E3, to: [-9, -10], expect: { showsOf: [{ name: p, shows: "(-1, -2), (-3, -4), (-9, -10) | (-1, -2) | (-9, -10)" }] } }
    - { do: typeMath, name: mi, value: "(7,8)", expect: { renders: { E2: { coords: [7, 8] } }, showsOf: [{ name: p, shows: "(-1, -2), (7, 8), (-9, -10) | (-1, -2) | (-9, -10)" }] } }
    - { do: reload, expect: { renders: { E2: { coords: [7, 8] } }, showsOf: [{ name: p, shows: "(-1, -2), (7, 8), (-9, -10) | (-1, -2) | (-9, -10)" }] } }
```

```yaml case
principle: SAVING-2.1
name: a list of vectors in a graph is drawn as its vectors, and a drag of an entry's head, tail or whole moves it, kept through a reload
doenetML: |
    <graph name="g"><list name="vl" type="vector">(1,2) (3,4) <vector name="v" tail="(1,1)" head="(4,5)"/></list></graph><graph name="g2">$vl</graph>
    <p name="p">$vl</p><p name="t">$vl[1].tail $vl[2].tail $vl[3].tail</p><p name="h">$vl[1].head $vl[2].head $vl[3].head</p><p name="q">$v.tail $v.head</p>
expect:
    shows: "[graph: vector, vector, vector] [graph: vector, vector, vector] (1, 2), (3, 4), (3, 4) (0, 0) (0, 0) (1, 1) (1, 2) (3, 4) (4, 5) (1, 1) (4, 5)"
steps:
    - { do: drag, name: "vl[3]", part: tail, to: [2, 3], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (2, 2)" }, { name: q, shows: "(2, 3) (4, 5)" }] } }
    - { do: drag, name: "vl[1]", to: [7, 7], expect: { showsOf: [{ name: p, shows: "(7, 7), (3, 4), (2, 2)" }] } }
    - { do: drag, name: "vl[2]", part: whole, to: [[1, 1], [4, 5]], expect: { showsOf: [{ name: p, shows: "(7, 7), (3, 4), (2, 2)" }, { name: t, shows: "(0, 0) (1, 1) (2, 3)" }, { name: h, shows: "(7, 7) (4, 5) (4, 5)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(7, 7), (3, 4), (2, 2)" }, { name: t, shows: "(0, 0) (1, 1) (2, 3)" }, { name: q, shows: "(2, 3) (4, 5)" }] } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the case runner can't name an entry of a list on this core"
        fails:
            - 'after step 1 (drag): Error: "vl[3]" does not resolve: notFound'
    cells:
        ref: "#4856"
        reason: "a drag of an entry written as text does nothing"
        fails:
            - "after step 2 (drag): p shows"
            - "after step 3 (drag): p shows"
            - "after step 3 (drag): t shows"
            - "after step 3 (drag): h shows"
            - "after step 4 (reload): p shows"
            - "after step 4 (reload): t shows"
```

```yaml case
principle: SAVING-2.1
name: a vector extending an entry of a list of vectors has its tail, and a drag of it, whole or by an end, moves the entry and what it comes from, kept through a reload
doenetML: |
    <vector name="v" tail="(2,1)" head="(3,3)"/>
    <graph><list name="vl" type="vector">(1,2) <vector tail="(1,1)" head="(3,3)"/> $v</list></graph>
    <graph><vector name="w1" extend="$vl[1]"/><vector name="w2" extend="$vl[2]"/><vector name="w3" extend="$vl[3]"/></graph>
    <p name="t">$vl[1].tail, $vl[2].tail, $vl[3].tail</p><p name="h">$vl[1].head, $vl[2].head, $vl[3].head</p><p name="q">$v.tail $v.head</p>
expect:
    renders: { w1: { tail: [0, 0], head: [1, 2] }, w2: { tail: [1, 1], head: [3, 3] }, w3: { tail: [2, 1], head: [3, 3] } }
    showsOf: [{ name: t, shows: "(0, 0), (1, 1), (2, 1)" }, { name: h, shows: "(1, 2), (3, 3), (3, 3)" }]
steps:
    - do: drag
      name: w1
      part: whole
      to: [[0, -1], [1, 1]]
      expect: { showsOf: [{ name: t, shows: "(0, -1), (1, 1), (2, 1)" }, { name: h, shows: "(1, 1), (3, 3), (3, 3)" }] }
    - do: drag
      name: w2
      part: tail
      to: [0, 0]
      expect: { showsOf: [{ name: t, shows: "(0, -1), (0, 0), (2, 1)" }, { name: h, shows: "(1, 1), (3, 3), (3, 3)" }] }
    - do: drag
      name: w3
      part: head
      to: [5, 5]
      expect: { showsOf: [{ name: h, shows: "(1, 1), (3, 3), (5, 5)" }, { name: q, shows: "(2, 1) (5, 5)" }] }
    - do: reload
      expect: { renders: { w1: { tail: [0, -1], head: [1, 1] } }, showsOf: [{ name: t, shows: "(0, -1), (0, 0), (2, 1)" }, { name: h, shows: "(1, 1), (3, 3), (5, 5)" }, { name: q, shows: "(2, 1) (5, 5)" }] }
expectedFailures:
    cells:
        ref: "#4856, #4920"
        reason: "an entry given by reference has no tail, and a drag of one, or of an entry written as text, does nothing"
        fails:
            - "after the load: t shows"
            - "after the load: h shows"
            - "after the load: renders w3: tail"
            - "after the load: renders w3: head"
            - "after step 1 (drag): t shows"
            - "after step 1 (drag): h shows"
            - "after step 2 (drag): t shows"
            - "after step 2 (drag): h shows"
            - "after step 3 (drag): h shows"
            - "after step 3 (drag): q shows"
            - "after step 4 (reload): t shows"
            - "after step 4 (reload): h shows"
            - "after step 4 (reload): q shows"
            - "after step 4 (reload): renders w1: tail"
            - "after step 4 (reload): renders w1: head"
```

```yaml case
principle: vector.properties
name: an entry of a list of vectors has a vector's displacement, magnitude, head and tail, by index and as a repeat's value
doenetML: |
    <list name="vl" type="vector">(3,4) <vector tail="(1,1)" head="(4,5)"/> (a,b)</list>
    <p name="p">$vl[2].displacement $vl[1].magnitude $vl[2].magnitude $vl[2].head $vl[2].head[2] $vl[2].tail[2] $vl[2].x</p>
    <p name="q"><repeat for="$vl" valueName="w">$w.displacement</repeat> | <repeat for="$vl" valueName="w">$w.magnitude</repeat> | <repeat for="$vl" valueName="w">$w.tail</repeat> | <repeat for="$vl" valueName="w">$w.head[1]</repeat></p>
expect:
    showsOf:
        - { name: p, shows: "(3, 4) 5 5 (4, 5) 5 1 3" }
        - { name: q, shows: "(3, 4), (3, 4), (a, b) | 5, 5, \\sqrt{a^{2} + b^{2}} | (0, 0), (1, 1), (0, 0) | 3, 4, a" }
expectedFailures:
    cells:
        ref: "#5307"
        reason: "an entry written as text has no magnitude, and a repeat's value has no head, tail or magnitude"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```

```yaml case
principle: [vector.change, vector.properties]
name: a change to the head, the tail or the magnitude of an entry of a list of vectors written as text goes to the entry as to a vector
doenetML: |
    <list name="vl" type="vector">(3,4) (1,1)</list><p name="q">$vl[1].tail $vl[1].head | $vl[2].tail $vl[2].head</p>
    <p><mathInput name="hx" bindValueTo="$vl[1].head[1]"/><mathInput name="ty" bindValueTo="$vl[1].tail[2]"/><mathInput name="mg" bindValueTo="$vl[1].magnitude"/><mathInput name="d" bindValueTo="$vl[2].displacement"/></p>
expect: { showsOf: [{ name: q, shows: "(0, 0) (3, 4) | (0, 0) (1, 1)" }] }
steps:
    - { do: typeMath, name: d, value: "(7,8)", expect: { showsOf: [{ name: q, shows: "(0, 0) (3, 4) | (0, 0) (7, 8)" }] } }
    - { do: typeMath, name: hx, value: "9", expect: { showsOf: [{ name: q, shows: "(0, 0) (9, 4) | (0, 0) (7, 8)" }] } }
    - { do: typeMath, name: hx, value: "3", expect: { showsOf: [{ name: q, shows: "(0, 0) (3, 4) | (0, 0) (7, 8)" }] } }
    - { do: typeMath, name: ty, value: "7", expect: { showsOf: [{ name: q, shows: "(0, 7) (3, 11) | (0, 0) (7, 8)" }] } }
    - { do: typeMath, name: mg, value: "10", expect: { showsOf: [{ name: q, shows: "(0, 7) (6, 15) | (0, 0) (7, 8)" }] } }
expectedFailures:
    cells:
        ref: "#5313"
        reason: "only a change to the displacement is taken"
        fails:
            - "after step 2 (typeMath): q shows"
            - "after step 4 (typeMath): q shows"
            - "after step 5 (typeMath): q shows"
```

```yaml case
principle: [vector.change, LISTS-1.4]
name: a change to the head, tail or displacement of an entry that is a vector changes the vector as a change to its own does
doenetML: |
    <vector name="w" tail="(1,1)" head="(4,5)"/><list name="vl" type="vector">(3,4) <vector name="v" tail="(1,1)" head="(4,5)"/></list><p name="q">$w.tail $w.head | $v.tail $v.head</p>
    <p><mathInput name="wh" bindValueTo="$w.head"/><mathInput name="vh" bindValueTo="$vl[2].head"/><mathInput name="wd" bindValueTo="$w.displacement"/><mathInput name="vd" bindValueTo="$vl[2].displacement"/><mathInput name="wt" bindValueTo="$w.tail"/><mathInput name="vt" bindValueTo="$vl[2].tail"/></p>
expect: { showsOf: [{ name: q, shows: "(1, 1) (4, 5) | (1, 1) (4, 5)" }] }
steps:
    - { do: typeMath, name: wh, value: "(4,8)", expect: { showsOf: [{ name: q, shows: "(1, 1) (4, 8) | (1, 1) (4, 5)" }] } }
    - { do: typeMath, name: vh, value: "(4,8)", expect: { showsOf: [{ name: q, shows: "(1, 1) (4, 8) | (1, 1) (4, 8)" }] } }
    - { do: typeMath, name: wd, value: "(5,5)", expect: { showsOf: [{ name: q, shows: "(1, 1) (6, 6) | (1, 1) (4, 8)" }] } }
    - { do: typeMath, name: vd, value: "(5,5)", expect: { showsOf: [{ name: q, shows: "(1, 1) (6, 6) | (1, 1) (6, 6)" }] } }
    - { do: typeMath, name: wt, value: "(3,3)", expect: { showsOf: [{ name: q, shows: "(3, 3) (6, 6) | (1, 1) (6, 6)" }] } }
    - { do: typeMath, name: vt, value: "(3,3)", expect: { showsOf: [{ name: q, shows: "(3, 3) (6, 6) | (3, 3) (6, 6)" }] } }
expectedFailures:
    js:
        ref: "#5313"
        reason: "a change to the tail moves the vector whole"
        fails:
            - "after step 6 (typeMath): q shows"
    cells:
        ref: "#5313"
        reason: "only a change to the displacement is taken"
        fails:
            - "after step 2 (typeMath): q shows"
            - "after step 3 (typeMath): q shows"
            - "after step 6 (typeMath): q shows"
```

```yaml case
principle: COPIES-1.1
name: a change to an entry of a list of vectors made from another list's goes to that list's entry; one of a copy stays with the copy
doenetML: |
    <list name="vl" type="vector">(1,2) <vector tail="(1,1)" head="(4,5)"/></list>
    <list name="w" type="vector">$vl (5,6)</list><list name="c" copy="$vl"/>
    <p name="p">$vl | $w | $c</p><p name="t">$vl[2].tail $vl[2].head | $w[2].tail $w[2].head | $c[2].tail $c[2].head</p>
    <p><mathInput name="i1" bindValueTo="$w[1]"/><mathInput name="i2" bindValueTo="$w[2].head"/><mathInput name="i3" bindValueTo="$c[1].head[1]"/><mathInput name="i4" bindValueTo="$c[2].magnitude"/></p>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4), (5, 6) | (1, 2), (3, 4)" }
        - { name: t, shows: "(1, 1) (4, 5) | (1, 1) (4, 5) | (1, 1) (4, 5)" }
steps:
    - { do: typeMath, name: i1, value: "(7,8)", expect: { showsOf: [{ name: p, shows: "(7, 8), (3, 4) | (7, 8), (3, 4), (5, 6) | (1, 2), (3, 4)" }] } }
    - { do: typeMath, name: i2, value: "(7,8)", expect: { showsOf: [{ name: p, shows: "(7, 8), (6, 7) | (7, 8), (6, 7), (5, 6) | (1, 2), (3, 4)" }, { name: t, shows: "(1, 1) (7, 8) | (1, 1) (7, 8) | (1, 1) (4, 5)" }] } }
    - { do: typeMath, name: i3, value: "9", expect: { showsOf: [{ name: p, shows: "(7, 8), (6, 7) | (7, 8), (6, 7), (5, 6) | (9, 2), (3, 4)" }] } }
    - { do: typeMath, name: i4, value: "10", expect: { showsOf: [{ name: p, shows: "(7, 8), (6, 7) | (7, 8), (6, 7), (5, 6) | (9, 2), (6, 8)" }, { name: t, shows: "(1, 1) (7, 8) | (1, 1) (7, 8) | (1, 1) (7, 9)" }] } }
expectedFailures:
    cells:
        ref: "#4920, #5313"
        reason: "an entry given by reference has no tail, and takes no change to its head, nor does a copy's entry"
        fails:
            - "after the load: t shows"
            - "after step 2 (typeMath): p shows"
            - "after step 2 (typeMath): t shows"
            - "after step 3 (typeMath): p shows"
            - "after step 4 (typeMath): p shows"
            - "after step 4 (typeMath): t shows"
```

```yaml case
principle: REFERENCES-1.2
name: a change to an entry of a list of vectors holding a list written in it goes to that list's entry, and so does one through an extend of the entry
doenetML: |
    <list name="w" type="vector"><list name="vl" type="vector">(1,2) <vector tail="(1,1)" head="(4,5)"/></list> (5,6)</list><vector name="v" extend="$vl[2]"/>
    <p name="p">$vl | $w</p><p name="t">$vl[2].tail $vl[2].head | $w[2].tail $w[2].head</p>
    <p><mathInput name="i1" bindValueTo="$w[1]"/><mathInput name="i2" bindValueTo="$w[2].head"/><mathInput name="i3" bindValueTo="$v.head[1]"/></p>
expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4) | (1, 2), (3, 4), (5, 6)" }, { name: t, shows: "(1, 1) (4, 5) | (1, 1) (4, 5)" }] }
steps:
    - { do: typeMath, name: i1, value: "(7,8)", expect: { showsOf: [{ name: p, shows: "(7, 8), (3, 4) | (7, 8), (3, 4), (5, 6)" }] } }
    - { do: typeMath, name: i2, value: "(7,8)", expect: { showsOf: [{ name: p, shows: "(7, 8), (6, 7) | (7, 8), (6, 7), (5, 6)" }, { name: t, shows: "(1, 1) (7, 8) | (1, 1) (7, 8)" }] } }
    - { do: typeMath, name: i3, value: "8", expect: { showsOf: [{ name: p, shows: "(7, 8), (7, 7) | (7, 8), (7, 7), (5, 6)" }, { name: t, shows: "(1, 1) (8, 8) | (1, 1) (8, 8)" }] } }
expectedFailures:
    cells:
        ref: "#4920, #5313"
        reason: "an entry that comes from another list has no tail, and takes no change to its head"
        fails:
            - "after the load: t shows"
            - "after step 2 (typeMath): p shows"
            - "after step 2 (typeMath): t shows"
            - "after step 3 (typeMath): p shows"
            - "after step 3 (typeMath): t shows"
```

```yaml case
principle: vector.change
name: an entry of a list of vectors is drawn from its new tail when an input changes it
doenetML: <graph><list name="vl" type="vector">(1,2)</list></graph><graph><vector name="X" extend="$vl[1]"/></graph><mathInput name="t" bindValueTo="$vl[1].tail"/>
expect: { renders: { X: { tail: [0, 0], head: [1, 2] } } }
steps: [{ do: typeMath, name: t, value: "(2,2)", expect: { renders: { X: { tail: [2, 2], head: [3, 4] } } } }]
expectedFailures:
    cells:
        ref: "#5313"
        reason: "a change to the tail does nothing"
        fails:
            - "after step 1 (typeMath): renders X: tail"
            - "after step 1 (typeMath): renders X: head"
```

```yaml case
name: a list a round makes of a tuple, joined into a list, has its entries
principle: LISTS-1.8
doenetML: |
    <round name="r">(1.4, 2.2)</round>
    <list type="number" name="l">$r.list 3</list>
    <p name="p">$l.numItems; $l[1]; $l[2]; $l[3]</p>
expect:
    showsOf: [{ name: p, shows: "3; 1; 2; 3" }]
expectedFailures:
    cells:
        ref: "#4872"
        reason: "the round's list is one entry"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-no-entry at "$l[3]"'
```

```yaml case
name: each entry of a list is drawn as its type is, a number, a text and a boolean as text and a math typeset
doenetML: |
    <p name="p"><list type="number"><number displayDigits="1">3.14</number> 4</list> <list type="text">a b</list> <list type="boolean">true</list> <list type="math">x y</list> <list type="interval">(1,2)</list></p>
    <p name="q"><list type="number" name="l"><number hide>1</number> 2</list>, $l, $l[2]</p><p name="r"><group displayWithCommas><number hide>1</number><number>2</number></group></p>
expect:
    showsOf: [{ name: p, shows: "3, 4 a, b true x, y ( 1, 2 )" }]
    renders: { p: { values: [text, text, text, text, text, inline, inline, inline] }, q: { values: [text, text, text] }, r: { values: [text] } }
expectedFailures:
    js:
        ref: "#2845"
        reason: "it has no displayWithCommas, only asList"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas"'
```

```yaml case
name: a list operator's results are drawn as numbers where it picks places and as maths where it adds
# Pinning: that a total is typeset as a math and a place is text; no principle decides, and both cores agree.
doenetML: <p name="p"><sortIndices>30 10 20</sortIndices></p><p name="q"><cumulativeSum>1 2</cumulativeSum></p>
expect: { renders: { p: { values: [text, text, text] }, q: { values: [inline, inline] } } }
```

```yaml case
principle: [LISTS-1.2, NAMES-1.7]
name: a value typed into an entry that extends another entry of its list goes to that one, and both follow
doenetML: |
    <p name="p"><list name="l"><math>p</math><math extend="$l[1]"/><math>r</math></list></p><mathInput name="a" bindValueTo="$l[1]"/><mathInput name="b" bindValueTo="$l[2]"/>
expect: { showsOf: [{ name: p, shows: "p, p, r" }] }
steps:
    - { do: typeMath, name: b, value: q, expect: { showsOf: [{ name: p, shows: "q, q, r" }] } }
    - { do: typeMath, name: a, value: s, expect: { showsOf: [{ name: p, shows: "s, s, r" }] } }
expectedFailures:
    js:
        ref: "#4281"
        reason: "an extend of an entry of its own list is a false cycle, an error"
        fails:
            - "after the load: p shows"
            - 'unexpected error doenet-e0005 at "<math extend=\"$l[1]\"/>"'
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
principle: [LISTS-1.2, SAVING-2.1]
name: a value typed for an entry of a list that reads another list, or a repeat's maths, or dragged in a point of two, goes to what the entry comes from, through a reload
doenetML: |
    <p name="p"><list name="ml"><math>1/2</math> <math>4</math></list>|<list name="nl" type="number">$ml</list></p><mathInput name="a" bindValueTo="$nl[1]"/><graph><point name="P">($nl[1],$nl[2])</point></graph>
    <mathInput name="n" prefill="1"/><p name="q"><list name="l"><repeatForSequence length="$n" valueName="v"><math>$v <math>x</math></math></repeatForSequence></list></p><mathInput name="b" bindValueTo="$l[1]"/>
expect: { showsOf: [{ name: p, shows: '\frac{1}{2}, 4|0.5, 4' }, { name: q, shows: "1 x" }], diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: "$l[1]" }] }
steps:
    - { do: typeMath, name: a, value: "7", expect: { showsOf: [{ name: p, shows: "7, 4|7, 4" }] } }
    - { do: drag, name: P, to: [3, 5], expect: { showsOf: [{ name: p, shows: "3, 5|3, 5" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: q, shows: "1 x, 2 x, 3 x" }] } }
    - { do: typeMath, name: b, value: y, expect: { showsOf: [{ name: q, shows: "1 y, 2 x, 3 x" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "3, 5|3, 5" }, { name: q, shows: "1 y, 2 x, 3 x" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "$l[1]"'
    cells:
        ref: "#5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "$l[1]"'
```

```yaml case
name: a sequence of numbers, maths or letters is its values in a paragraph, a math in brackets, a text, a sum, a count, a list of its type, an index and a point's coordinates
principle: [LISTS-1.2, LISTS-2.9]
doenetML: |
    <setup><sequence name="n" from="2" to="5"/><sequence name="m" type="math" from="x" step="y" length="3"/><sequence name="l" type="letters" from="b" to="d"/></setup><p name="p">$n|$m|$l</p>
    <p name="q"><math>($n)</math>|<text>$l</text>|<sum>$n</sum>|<count>$l</count>|<list type="number">$n</list>|<list type="math">$m</list>|<list type="text">$l</list></p><p name="r">$n[2] $m[3] $l[1]|$l[$n[1]]|<point>($n[1], $m[2])</point></p>
expect:
    showsOf:
        - { name: p, shows: "2, 3, 4, 5|x, x + y, x + 2 y|b, c, d" }
        - { name: q, shows: "(2, 3, 4, 5)|b, c, d|14|3|2, 3, 4, 5|x, x + y, x + 2 y|b, c, d" }
        - { name: r, shows: "3 x + 2 y b|c|(2, x + y)" }
```

### LISTS-2.2: how a list is built never shows

**Rule.** A repeat, a collect, a sort or a shuffle may be built as one list or as its items, and
nothing an author can observe depends on which: values, text and commas, drags and saved state,
variants and the random draws after it, and what an index, a name or a property after it reaches.
A `<sort>` or `<shuffle>` only reorders its items and never changes one: a point keeps its own
dimension beside points of another.

**Examples.**

| Written                                                                                             | Result                            |
| --------------------------------------------------------------------------------------------------- | --------------------------------- |
| `<repeat name="r" for="1 2 3" valueName="v"><number>$v^2</number></repeat><p>$r[2] $r.numItems</p>` | shows `1, 4, 9 4 3`               |
| `<sort><point>(1,2)</point><point>(3,4,5)</point><point>(0,1)</point></sort>`                       | shows `(0, 1), (1, 2), (3, 4, 5)` |

**Related.** LISTS-1.3, LISTS-2.5.

**Status.** Known violations: #2569 (`<collect fixed|disabled|hide>` passes them to what it
collects in one build; a name after a collect differs between the builds), #5357 (the cells core:
`$p.vertices` names nothing where a polygon's vertices are a repeat of points or a list of points of
three coordinates), #5777 (the cells core: a repeat whose count follows a value, as a line's `through`,
is an error), #5779 (the cells core: a list of a math input's list gives a shape no vertices).

**Cases.**

```yaml case
name: a repeat of values is indexed and counted as its items
doenetML: <repeat name="r" for="1 2 3" valueName="v"><number>$v^2</number></repeat><p>$r[2] $r.numItems</p>
expect: { shows: "1, 4, 9 4 3" }
```

```yaml case
principle: LISTS-2.5
name: a sort keeps each point's dimension
doenetML: <sort><point>(1,2)</point><point>(3,4,5)</point><point>(0,1)</point></sort>
expect: { shows: "(0, 1), (1, 2), (3, 4, 5)" }
```

```yaml case
name: a polygon's and a polyline's vertices read a list of points as its entries
doenetML: |
    <list type="point" name="l">(1,2) (3,4) (5,0)</list>
    <graph>
      <polygon name="pg" vertices="$l"/>
      <polyline name="c" vertices="$l"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[1, 2], [3, 4], [5, 0]] }
        c: { vertices: [[1, 2], [3, 4], [5, 0]] }
    references:
        - { ref: $pg.numVertices, value: 3 }
        - { ref: $c.numVertices, value: 3 }
```

```yaml case
name: a polygon's and a polyline's vertices read the points of a repeat, and follow it as it grows
doenetML: |
    <mathInput name="n" prefill="2"/>
    <graph>
      <repeatForSequence name="r" from="1" length="$n" valueName="x"><point>($x, 2$x)</point></repeatForSequence>
      <polygon name="pg" vertices="$r"/>
      <polyline name="c" vertices="$r"/>
    </graph>
    <p>$pg.numVertices $c.numVertices</p>
expect:
    shows: "[2] [graph: point, point, polygon, polyline] 2 2"
    renders:
        pg: { vertices: [[1, 2], [2, 4]] }
        c: { vertices: [[1, 2], [2, 4]] }
    diagnostics:
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect:
          shows: "[4] [graph: point, point, point, point, polygon, polyline] 4 4"
          renders:
              pg: { vertices: [[1, 2], [2, 4], [3, 6], [4, 8]] }
              c: { vertices: [[1, 2], [2, 4], [3, 6], [4, 8]] }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] [graph: polygon, polyline] 0 0"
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
name: a line segment's endpoints read a list of two points as its entries
doenetML: |
    <list type="point" name="l">(1,2) (3,4)</list>
    <graph><lineSegment name="s" endpoints="$l"/></graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [3, 4]] }
```

```yaml case
name: a list is indexed as its entries whether it is written, computed or a row or a column of a matrix
principle: LISTS-1.2
doenetML: |
    <setup>
      <sortIndices name="si">30 10 20</sortIndices><tally name="ta">1 2 2 3</tally><binCounts name="bc" bins="0 1 2">0 1/2 1 3/2 2</binCounts>
      <indexOf name="io" target="5 6 7">6 7</indexOf><searchSorted name="ss" target="1 3 5">2 4</searchSorted>
      <cumulativeSum name="cs">1 2 3</cumulativeSum><cumulativeProduct name="cp">1 2 3</cumulativeProduct>
      <cumulativeMin name="cn">3 1 2</cumulativeMin><cumulativeMax name="cx">1 3 2</cumulativeMax><differences name="df">1 4 9</differences>
      <sequence name="sq" from="1" to="3"/><function name="f">x+1</function><functionIterates name="fi" function="$f" initialValue="0" numIterates="3"/>
      <list name="ln" type="number">1 2 3</list><list name="lm">x y z</list><list name="lu">(1,2) (3,4)</list><list name="lt" type="text">a b c</list>
      <list name="lb" type="boolean">true false</list><list name="lv" type="interval">(1,2) [3,4]</list>
      <matrix><row name="rw">x y z</row></matrix><matrix><column name="cl">x y z</column></matrix>
    </setup>
    <p name="p1">$si|$si[2]</p><p name="p2">$ta|$ta[2]</p><p name="p3">$bc|$bc[2]</p><p name="p4">$io|$io[2]</p><p name="p5">$ss|$ss[2]</p>
    <p name="p6">$cs|$cs[2]</p><p name="p7">$cp|$cp[2]</p><p name="p8">$cn|$cn[2]</p><p name="p9">$cx|$cx[2]</p><p name="p10">$df|$df[2]</p>
    <p name="p11">$sq|$sq[2]</p><p name="p12">$fi|$fi[2]</p><p name="p13">$ln|$ln[2]</p><p name="p14">$lm|$lm[2]</p><p name="p15">$lu|$lu[2]</p>
    <p name="p16">$lt|$lt[2]</p><p name="p17">$lb|$lb[2]</p><p name="p18">$lv|$lv[2]</p><p name="p19">$rw[2]</p><p name="p20">$cl[2]</p>
expect:
    showsOf:
        - { name: p1, shows: "2, 3, 1|3" }
        - { name: p2, shows: "1, 2, 1|2" }
        - { name: p3, shows: "2, 3|3" }
        - { name: p4, shows: "0, 1, 2|1" }
        - { name: p5, shows: "1, 2, 3|2" }
        - { name: p6, shows: "1, 3, 6|3" }
        - { name: p7, shows: "1, 2, 6|2" }
        - { name: p8, shows: "3, 1, 1|1" }
        - { name: p9, shows: "1, 3, 3|3" }
        - { name: p10, shows: "3, 5|5" }
        - { name: p11, shows: "1, 2, 3|2" }
        - { name: p12, shows: "1, 2, 3|2" }
        - { name: p13, shows: "1, 2, 3|2" }
        - { name: p14, shows: "x, y, z|y" }
        - { name: p15, shows: "(1, 2), (3, 4)|(3, 4)" }
        - { name: p16, shows: "a, b, c|b" }
        - { name: p17, shows: "true, false|false" }
        - { name: p18, shows: "(1, 2), [3, 4]|[3, 4]" }
        - { name: p19, shows: "y" }
        - { name: p20, shows: "y" }
```

```yaml case
name: a list drawn at random is indexed as the entries it shows
principle: LISTS-1.2
doenetML: |
    <setup>
      <selectFromSequence name="sf" numToSelect="3"/><sampleRandomNumbers name="sr" numSamples="3"/><selectRandomNumbers name="er" numToSelect="3"/>
      <samplePrimeNumbers name="sp" numSamples="3" to="100"/><selectPrimeNumbers name="ep" numToSelect="3" to="100"/>
      <sampleMultivariateRandomNumber name="sm" type="hypergeometric" numInCategories="3 4 5" numDraws="5"/>
    </setup>
    <p>$sf|$sf[2]</p><p>$sr|$sr[2]</p><p>$er|$er[2]</p><p>$sp|$sp[2]</p><p>$ep|$ep[2]</p><p>$sm|$sm[2]</p>
expect:
    shows: "«a», «b», «c»|«b» «d», «e», «f»|«e» «g», «h», «i»|«h» «j», «k», «l»|«k» «m», «n», «o»|«n» «p», «q», «r»|«q»"
```

```yaml case
name: a polygon and a polyline whose vertices are one list of points move its entries, dragged whole or by a vertex, and their vertices may be a list and a point beside it, a list of points of three coordinates, or an empty one
principle: INTERACTION-1.2
doenetML: |
    <graph><list name="l" type="point">(1,2) (3,4) (5,1)</list><polygon name="pg" vertices="$l"/><polyline name="pl" vertices="$l"/></graph>
    <setup><list name="l3" type="point">(1,2,3) (3,4,5)</list><polyline name="t" vertices="$l3"/><point name="A">(7,7)</point><polyline name="o" vertices="$l $A"/><list name="l0" type="point"/><polyline name="z" vertices="$l0"/></setup>
    <p name="p">$l|$pl.vertices</p><p name="q">$t.vertices|$o.vertices|[$z.vertices]|$z.numVertices</p>
expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (5, 1)|(1, 2), (3, 4), (5, 1)" }, { name: q, shows: "(1, 2, 3), (3, 4, 5)|(1, 2), (3, 4), (5, 1), (7, 7)|[]|0" }] }
steps:
    - { do: drag, name: pg, to: [[2, 3], [4, 5], [6, 2]], expect: { showsOf: [{ name: p, shows: "(2, 3), (4, 5), (6, 2)|(2, 3), (4, 5), (6, 2)" }] } }
    - { do: drag, name: pl, part: 2, to: [7, 8], expect: { showsOf: [{ name: p, shows: "(2, 3), (7, 8), (6, 2)|(2, 3), (7, 8), (6, 2)" }] } }
expectedFailures:
    cells:
        ref: "#5357"
        reason: "$t.vertices, of points of three coordinates from a list, names nothing"
        fails:
            - "after the load: q shows"
            - 'unexpected error doenet-w0200 at "$t.vertices"'
```

```yaml case
name: a polyline whose vertices are a repeat of points follows it as it grows and shrinks, and one whose vertices are a collect moves the points collected
principle: INTERACTION-1.2
doenetML: |
    <mathInput name="mi" prefill="3"/><graph name="g"><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
    <graph><repeatForSequence name="r" from="1" to="$mi" valueName="v"><point>($v, $v^2)</point></repeatForSequence><polyline name="pl" vertices="$r"/><collect name="c" componentType="point" from="$g"/><polyline name="pc" vertices="$c"/></graph>
    <p name="p">$pl.vertices|$pc.vertices|$A $B</p>
expect: { showsOf: [{ name: p, shows: "(1, 1), (2, 4), (3, 9)|(1, 2), (3, 4)|(1, 2) (3, 4)" }], diagnostics: [{ level: info, marks: 'to="$mi"' }] }
steps:
    - { do: typeMath, name: mi, value: "4", expect: { showsOf: [{ name: p, shows: "(1, 1), (2, 4), (3, 9), (4, 16)|(1, 2), (3, 4)|(1, 2) (3, 4)" }] } }
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: p, shows: "(1, 1)|(1, 2), (3, 4)|(1, 2) (3, 4)" }] } }
    - { do: drag, name: pc, to: [[5, 6], [7, 8]], expect: { showsOf: [{ name: p, shows: "(1, 1)|(5, 6), (7, 8)|(5, 6) (7, 8)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "to=\"$mi\""'
    cells:
        ref: "#5357, #5180"
        reason: "$pl.vertices names nothing; no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "to=\"$mi\""'
            - 'unexpected error doenet-w0200 at "$pl.vertices"'
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (drag): p shows"
```

```yaml case
name: a polyline through points a repeat makes from a value, and a spreadsheet's cells, follow the value as a drag or an input changes it
principle: [INTERACTION-1.2, VALUES-1.1]
doenetML: |
    <setup><math name="a">1</math><repeatForSequence name="r" from="1" to="3" valueName="i"><point>($i, $a $i)</point></repeatForSequence></setup>
    <graph><polyline name="pl" vertices="$r"/><point name="A" x="0" y="$a"/></graph>
    <spreadsheet name="s"><row><cell><number>$a</number></cell><cell><number>$a+1</number></cell></row><row><cell><number>2$a</number></cell></row></spreadsheet><mathInput name="ai" bindValueTo="$a"/>
    <p name="p">$s.cells[1][1] $s.cells[1][2] $s.cells[2][1]</p>
expect: { renders: { pl: { vertices: [[1, 1], [2, 2], [3, 3]] } }, showsOf: [{ name: p, shows: 1 2 2 }] }
steps:
    - { do: drag, name: A, to: [0, 3], expect: { renders: { pl: { vertices: [[1, 3], [2, 6], [3, 9]] } }, showsOf: [{ name: p, shows: 3 4 6 }] } }
    - { do: typeMath, name: ai, value: "-2", expect: { renders: { pl: { vertices: [[1, -2], [2, -4], [3, -6]] } }, showsOf: [{ name: p, shows: -2 -1 -4 }] } }
```

```yaml case
principle: [INTERACTION-1.3, INTERACTION-1.4, LISTS-2.2]
name: a polyline through a repeat's points is dragged, whole or by a vertex and through its extend, where the points can be, and stays where they come from the repeat's value alone
doenetML: |
    <setup><sequence name="s" from="1" to="3"/></setup>
    <repeat name="r" for="$s" valueName="v" hide><point>($v,2$v)</point></repeat>
    <repeat name="q" for="$s" valueName="v" hide><point>($v+<math>0</math>,2$v+<math>0</math>)</point></repeat>
    <graph><polyline name="a" vertices="$r"/><polyline name="b" vertices="$q"/></graph><graph><polyline name="c" extend="$a"/><polyline name="d" extend="$b"/></graph>
expect:
    renders: { a: { vertices: [[1, 2], [2, 4], [3, 6]] }, b: { vertices: [[1, 2], [2, 4], [3, 6]] } }
steps:
    - { do: drag, name: a, to: [[2, 3], [3, 5], [4, 7]], expect: { renders: { a: { vertices: [[1, 2], [2, 4], [3, 6]] } } } }
    - { do: drag, name: a, part: 1, to: [5, 5], expect: { renders: { a: { vertices: [[1, 2], [2, 4], [3, 6]] } } } }
    - { do: drag, name: c, to: [[2, 3], [3, 5], [4, 7]], expect: { renders: { a: { vertices: [[1, 2], [2, 4], [3, 6]] } } } }
    - { do: drag, name: b, part: 1, to: [5, 5], expect: { renders: { b: { vertices: [[5, 5], [2, 4], [3, 6]] }, d: { vertices: [[5, 5], [2, 4], [3, 6]] } } } }
    - { do: drag, name: d, to: [[6, 5], [3, 4], [4, 6]], expect: { renders: { b: { vertices: [[6, 5], [3, 4], [4, 6]] } } } }
```

### LISTS-1.3: one thing or many things

**Rule.** What an index, a name or a property after a tag reaches depends on what the tag is to
an author, never on how it is built or on how many items it holds as the document runs.

- **One thing** (a point, a vector, a matrix, a math holding a tuple, a math or matrix input,
  `<solveEquations>`) has its own properties. An index reaches an entry of its value.
- **Many things**, a collection (a `<list>`, a `<sequence>`, a `<collect>`, a `<sort>` or
  `<shuffle>`, a `<repeat>` or `<repeatForSequence>`, `<functionIterates>`, the list operators
  (`<indexOf>` and `<searchSorted>` as below), a selection or sampler of several): an index picks an item; a name or a property after it is the
  tag's own (LISTS-2.3). To reach into an item, index it: `$r[2].P`, `$l[1].x`. This holds even
  when it holds one item.
- **One shown thing** (a `<conditionalContent>`, and a selection that picks one) stands for what it
  shows: CHOICES-1.8. So does a `<sampleRandomNumbers>` or a `<samplePrimeNumbers>` written with no
  `numSamples` or with `numSamples="1"`: its number's properties work on it, such as `$w.value` and
  `$w.text`, and so do its own, such as `$w.mean`.
- **`<indexOf>` and `<searchSorted>`** follow how their `target` is written, as a selection follows
  `numToSelect`: a `target` written as one value (`target="20"`, or a reference to one value) gives
  one number, which a math or a boolean reads, and after which an index or `numItems` names
  nothing; a `target` of several values, or a reference to a collection, gives a list, whatever its
  count, and an empty `target=""` an empty list.
- **A `<group>`** holding one component stands for it; holding several, it only holds them
  (LISTS-2.4).

Which of these a tag is comes from the tag as written. A selection is many things when
`numToSelect` (or `numSamples`) is written as anything but a literal `1`. A set would be one thing,
with no index.

**Coordinates.** `.x`, `.y` and `.z` are coordinates, and exist only on a tuple or vector, one
written transposed (`(1, 2)'`) included, as its first, second and third entries. On a scalar, or on any matrix (a row or column matrix too), they
name nothing, as does a coordinate past the last (`.z` of `(1, 2)`): the result is a blank with the
index diagnostic, an error when the DoenetML proves it can never name anything and an info when the
value may change (NAMES-1.3, DIAGNOSTICS-2.7). An index into a matrix gives a row: `$M[1]` is its
first row, a vector (NAMES-1.3). The value's shape decides, not the tag it came from, so a `<math>` holding a matrix and
a `<matrix>` behave the same.

**Examples.**

| Written                                                                                                                           | Result                                                                                                |
| --------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `<point name="P">(1,2)</point><p>$P[2] $P.x</p>`                                                                                  | shows `(1, 2) 2 1`                                                                                    |
| `<list name="l" type="point">(1,2) (3,4)</list><p>$l[2].x $l.numItems</p>`                                                        | shows `(1, 2), (3, 4) 3 2`                                                                            |
| `<list name="l" type="point">(1,2)</list><p>$l.x</p>`                                                                             | shows `(1, 2)` and an error box; an error at `$l.x` (today `w0200`, suggesting `$l[1].x`)                    |
| `<setup><indexOf name="i" target="20">10 20 30</indexOf></setup><p>$i[1]</p><p>$i.numItems</p>` | shows two error boxes; an error at `$i[1]` and at `$i.numItems`: one target gives one number |
| `<solveEquations name="s">x^2=1</solveEquations><p>$s[1]</p>`                                                                     | shows `＿`, with a warning at `$s[1]` (today `w0182`, suggesting `$s.solutions[1]`)                   |
| `<math name="m">x+1</math><p>$m.x</p>`                                                                                            | shows `x + 1` and an error box; an error at `$m.x`                                                           |
| `<math name="v">(1,2)</math><p>$v.z</p>`                                                                                          | shows `(1, 2)` and an error box; an error at `$v.z`                                                          |
| `<math name="M" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math name="i" createIntervals>(1,2)</math><p>$M.x</p><p><boolean>$M[1] = ⟨1,2⟩</boolean> <boolean>$M[1] = $i</boolean></p>` | shows the matrix, `(1, 2)`, an error box, then `true false`: its first row is the vector `⟨1, 2⟩`, which doesn't equal an interval; an error at `$M.x` |
| `<matrix name="M"><row><cell>1</cell><cell>2</cell></row><row><cell>3</cell><cell>4</cell></row></matrix><math name="i" createIntervals>(1,2)</math><p>$M.x</p><p><boolean>$M[1] = ⟨1,2⟩</boolean> <boolean>$M[1] = $i</boolean></p>` | the same |

**Exceptions.** A one-shown thing: CHOICES-1.8. A tag made from a collection keeps its kind:
REFERENCES-2.2.

**Why.** `.x` after a tag must always mean the same thing. If it reached into the items of some
collections and not others, or changed with the number of items, an author could not tell what
it reaches. For the same reason an author reading `$M.x` shouldn't have to know whether the matrix
came from a `<math>` or a `<matrix>`: one rule, coordinates only on a tuple or vector, applies
everywhere.

**Related.** LISTS-2.3, LISTS-2.4, CHOICES-1.8, NAMES-1.3, DIAGNOSTICS-2.7.

**Status.** Known violations: #2674 (a name or property after a collection is a warning, or an error
with no error box), #4191 (an `<indexOf>` or `<searchSorted>` of one target is a list of one on the
JavaScript core), #3241 (`.x` of a scalar, on the JavaScript core, or of a matrix is the whole
value, or a matrix's first row, with no error; `.z` past the last coordinate is a silent blank; a
matrix's row is a 1×n matrix in JavaScript, not a vector), #5155 (the cells core: `.x` of a
transposed vector is the whole vector), #5687 (the cells core: `$w.value` of a sampler of one value
names nothing), #5693
(the cells core: its `numItems` is 1).

**Cases.**

```yaml case
name: an indexOf or searchSorted of one target is one number, read by a math, a boolean and an index
doenetML: |
    <list type="number" name="l">10 20 30</list>
    <setup><indexOf name="i" target="20">$l</indexOf><searchSorted name="s" target="25">$l</searchSorted></setup>
    <p><number>$i + 1</number> <number>$s * 2</number> <boolean>$i = 2</boolean> $l[$i]</p>
expect: { shows: "10, 20, 30 3 6 true 20" }
expectedFailures:
    js:
        ref: "#4191"
        reason: "the result is a list of one: a blank in a math, with w0203"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0203 at "$i"'
            - 'after the load: unexpected warning doenet-w0203 at "$s"'
```

```yaml case
name: after an indexOf of one target, an index or numItems names nothing
doenetML: <setup><indexOf name="i" target="20">10 20 30</indexOf></setup><p>$i[1]</p><p>$i.numItems</p>
expect:
    shows: "⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$i[1]" }
        - { level: error, marks: $i.numItems }
expectedFailures:
    js:
        ref: "#4191"
        reason: "the result is a list of one: $i[1] is 2 and $i.numItems 1"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$i[1]"'
            - 'after the load: no error at "$i.numItems"'
```

```yaml case
name: an indexOf of a list target is a list, whatever its count
doenetML: <list name="t">20</list><setup><indexOf name="i" target="$t">10 20 30</indexOf></setup><p>$i[1] $i.numItems</p>
expect: { shows: "20 2 1" }
```

```yaml case
name: "a point is one thing: an index reaches an entry, a property is its own"
doenetML: <point name="P">(1,2)</point><p>$P[2] $P.x</p>
expect: { shows: "(1, 2) 2 1" }
```

```yaml case
name: "a list of points is many things: an index picks an item"
doenetML: <list name="l" type="point">(1,2) (3,4)</list><p>$l[2].x $l.numItems</p>
expect: { shows: "(1, 2), (3, 4) 3 2" }
```

```yaml case
principle: LISTS-2.3
name: a property after a list of one doesn't reach its item
doenetML: <list name="l" type="point">(1,2)</list><p>$l.x</p>
expect:
    shows: (1, 2) ⟦w0200⟧
    diagnostics:
        - { level: error, marks: $l.x, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the error shows no box"
        fails:
            - "after the load: shows"
```

```yaml case
name: an index after a solveEquations names nothing
doenetML: <solveEquations name="s">x^2=1</solveEquations><p>$s[1]</p>
expect:
    shows: ＿
    diagnostics:
        - { level: warning, marks: "$s[1]", code: doenet-w0182 }
```

```yaml case
name: a scalar has no coordinates
doenetML: <math name="m">x+1</math><p>$m.x</p>
expect:
    shows: x + 1 ⟦⟧
    diagnostics:
        - { level: error, marks: $m.x }
expectedFailures:
    js:
        ref: "#3241"
        reason: "`$m.x` is the whole value, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$m.x"'
```

```yaml case
name: a coordinate past the last names nothing
doenetML: <math name="v">(1,2)</math><p>$v.z</p>
expect:
    shows: (1, 2) ⟦⟧
    diagnostics:
        - { level: error, marks: $v.z }
expectedFailures:
    js:
        ref: "#3241"
        reason: "a blank with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$v.z"'
```

```yaml case
name: a math holding a matrix has no coordinates; an index gives a row
doenetML: <math name="M" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math name="i" createIntervals>(1,2)</math><p>$M.x</p><p><boolean>$M[1] = ⟨1,2⟩</boolean>|<boolean>$M[1] = $i</boolean></p>
expect:
    shows: \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} ( 1, 2 ) ⟦⟧ true|false
    diagnostics:
        - { level: error, marks: $M.x }
expectedFailures:
    js:
        ref: "#3241"
        reason: "`$M.x` is the whole matrix, with no error, and `$M[1]` is a 1×n matrix, equal to neither the vector nor the interval: false|false"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$M.x"'
```

```yaml case
name: a matrix tag has no coordinates; an index gives a row
doenetML: <matrix name="M"><row><cell>1</cell><cell>2</cell></row><row><cell>3</cell><cell>4</cell></row></matrix><math name="i" createIntervals>(1,2)</math><p>$M.x</p><p><boolean>$M[1] = ⟨1,2⟩</boolean>|<boolean>$M[1] = $i</boolean></p>
expect:
    shows: \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} ( 1, 2 ) ⟦⟧ true|false
    diagnostics:
        - { level: error, marks: $M.x }
expectedFailures:
    js:
        ref: "#3241"
        reason: "`$M.x` is the whole matrix, with no error, and `$M[1]` is a 1×n matrix, equal to neither the vector nor the interval: false|false"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$M.x"'
```

```yaml case
principle: CHOICES-1.8
name: a selection that picks one has no numItems
doenetML: |
    <select name="s"><option><math>x</math></option><option><math>x</math></option></select>
    <selectFromSequence name="sfs" from="1" to="1"/>
    <p>$s.numItems|$sfs.numItems</p>
expect:
    shows: "x 1 ⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: $s.numItems }
        - { level: error, marks: $sfs.numItems }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$s.numItems"'
            - 'after the load: no error at "$sfs.numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$s.numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$sfs.numItems"'
```

```yaml case
name: a single tag made from a property of several values is an error at load, whatever its count and however the count is written, through a reload; an entry of it, or a list made from it, is not
doenetML: |
    <setup>
        <point name="P">(1,2,3)</point><point name="Q">(5)</point><polygon name="poly" vertices="(0,0) (1,0)"/>
        <point name="P1" xs="5" y="3"/><point name="P2" xs="5 6" z="3"/><point name="P3" xs="5" coords="(1,2)"/><point name="P4" xs="5 6" x="7"/><point name="P5" xs="1 2" coords="(1,2,3)"/><point name="P6" xs="1 2 3" coords="(1,2)" z="4"/>
        <math name="m">3</math><point name="R" coords="(1,2,3)"/><point name="P7" xs="1 2" coords="(1,$m)"/><point name="P8" xs="1 2" coords="$R"/><point name="P9" xs="1 2" coords="(7)"/>
    </setup>
    <p name="q"><math extend="$P.xs"/>|<point extend="$poly.vertices"/>|<math extend="$Q.xs"/>|<math copy="$P.xs"/>|<math extend="$P1.xs"/>|<math extend="$P2.xs"/>|<math extend="$P3.xs"/>|<math extend="$P4.xs"/>|<math extend="$P5.xs"/>|<math extend="$P6.xs"/>|<math extend="$P7.xs"/>|<math extend="$P8.xs"/>|<math extend="$P9.xs"/>|after</p>
    <p name="q2"><math extend="$P.xs[1]"/>|<list name="b" extend="$P.xs"/>|<point name="c" extend="$poly.vertices[1]"/>|<list name="e" extend="$poly.vertices"/>|$b.numItems|$e.numItems|$c.x</p>
expect:
    showsOf: &s8 [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|after" }, { name: q2, shows: "1|1, 2, 3|( 0, 0 )|( 0, 0 ), ( 1, 0 )|3|2|0" }]
    diagnostics: &d8
        - { level: error, marks: <math extend="$P.xs"/>, quotes: [$P.xs, <math>] }
        - { level: error, marks: <point extend="$poly.vertices"/>, quotes: [$poly.vertices, <point>] }
        - { level: error, marks: <math extend="$Q.xs"/>, quotes: [$Q.xs, <math>] }
        - { level: error, marks: <math copy="$P.xs"/>, quotes: [$P.xs, <math>] }
        - { level: error, marks: <math extend="$P1.xs"/>, quotes: [$P1.xs, <math>] }
        - { level: error, marks: <math extend="$P2.xs"/>, quotes: [$P2.xs, <math>] }
        - { level: error, marks: <math extend="$P3.xs"/>, quotes: [$P3.xs, <math>] }
        - { level: error, marks: <math extend="$P4.xs"/>, quotes: [$P4.xs, <math>] }
        - { level: error, marks: <math extend="$P5.xs"/>, quotes: [$P5.xs, <math>] }
        - { level: error, marks: <math extend="$P6.xs"/>, quotes: [$P6.xs, <math>] }
        - { level: error, marks: <math extend="$P7.xs"/>, quotes: [$P7.xs, <math>] }
        - { level: error, marks: <math extend="$P8.xs"/>, quotes: [$P8.xs, <math>] }
        - { level: error, marks: <math extend="$P9.xs"/>, quotes: [$P9.xs, <math>] }
        - { level: warning, marks: 'xs="5"' }
        - { level: warning, marks: 'xs="1 2 3"' }
        - { level: warning, marks: 'xs="1 2"' }
        - { level: warning, marks: 'xs="1 2"' }
        - { level: warning, marks: 'xs="1 2"' }
        - { level: warning, marks: 'xs="1 2"' }
steps:
    - do: reload
      expect:
          showsOf: *s8
          diagnostics: *d8
expectedFailures:
    js:
        ref: "#4522, #4734, #4071"
        reason: "a math made from a property of one value is that value, and one whose count the point coords decide at run time is no error; no warning at an xs that coords overrides"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "<math extend=\"$Q.xs\"/>" quoting ["$Q.xs","<math>"]'
            - 'after the load: no error at "<math extend=\"$P7.xs\"/>" quoting ["$P7.xs","<math>"]'
            - 'after the load: no error at "<math extend=\"$P8.xs\"/>" quoting ["$P8.xs","<math>"]'
            - 'after the load: no error at "<math extend=\"$P9.xs\"/>" quoting ["$P9.xs","<math>"]'
            - 'after step 1 (reload): q shows'
            - 'after step 1 (reload): no error at "<math extend=\"$Q.xs\"/>" quoting ["$Q.xs","<math>"]'
            - 'after step 1 (reload): no error at "<math extend=\"$P7.xs\"/>" quoting ["$P7.xs","<math>"]'
            - 'after step 1 (reload): no error at "<math extend=\"$P8.xs\"/>" quoting ["$P8.xs","<math>"]'
            - 'after step 1 (reload): no error at "<math extend=\"$P9.xs\"/>" quoting ["$P9.xs","<math>"]'
            - 'no warning at "xs=\"5\""'
            - 'no warning at "xs=\"1 2 3\""'
            - 'no warning at "xs=\"1 2\""'
    cells:
        ref: "#4071"
        reason: "no warning at an xs that coords overrides"
        fails:
            - 'no warning at "xs=\"5\""'
            - 'no warning at "xs=\"1 2 3\""'
            - 'no warning at "xs=\"1 2\""'
```

```yaml case
name: a math from a select that writes no numToSelect is its pick; from one that writes 2, or a reference whose value is 1, it is an error, and an index gives a pick
principle: REFERENCES-2.2
doenetML: |
    <setup><number name="n">1</number></setup>
    <select name="s1"><option><math>x</math></option></select>
    <select name="s2" numToSelect="2"><option><math>y</math></option><option><math>z</math></option></select>
    <select name="s3" numToSelect="$n"><option><math>z</math></option></select>
    <p name="p"><math extend="$s1"/>|<math extend="$s2"/>|<math extend="$s3"/></p>
    <p name="q"><math extend="$s2[1]"/>|<math extend="$s2[2]"/></p><p name="r">$s2[1]|$s2[2]</p>
expect: { showsOf: [{ name: p, shows: "x|⟦⟧|⟦⟧" }, { name: q, shows: "«a»|«b»" }, { name: r, shows: "«a»|«b»" }], diagnostics: [{ level: info, marks: '<select name="s3" numToSelect="$n"><option><math>z</math></option></select>' }, { level: error, marks: '<math extend="$s2"/>' }, { level: error, marks: '<math extend="$s3"/>' }] }
```

```yaml case
name: a number from a selectFromSequence that picks two is an error
principle: REFERENCES-2.2
doenetML: |
    <selectFromSequence name="s" from="4" to="9" numToSelect="2"/>
    <p name="p">[<number extend="$s"/>]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: [{ level: error, marks: '<number extend="$s"/>' }] }
```

```yaml case
name: a tag from a collect, a sequence or an intersection is an error even while it holds one, and one from its first entry is made
principle: REFERENCES-2.2
doenetML: |
    <setup><group name="g"><math>x</math></group><line name="l1" through="(0,0) (1,1)"/><line name="l2" through="(0,1) (1,0)"/></setup>
    <setup><collect name="c" componentType="math" from="$g"/><sequence name="q" length="1"/><intersection name="i">$l1 $l2</intersection></setup>
    <p name="p"><math extend="$c"/>|<number extend="$q"/>|<point extend="$i"/></p>
    <p name="e"><math extend="$c[1]"/>|<number extend="$q[1]"/>|<point extend="$i[1]"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧" }, { name: e, shows: "x|1|(0.5, 0.5)" }], diagnostics: [{ level: error, marks: '<math extend="$c"/>' }, { level: error, marks: '<number extend="$q"/>' }, { level: error, marks: '<point extend="$i"/>' }] }
```

```yaml case
name: a math from a repeat of one iteration is an error, and one from the iteration is made
principle: REFERENCES-2.2
doenetML: |
    <repeat name="r" for="1" valueName="v"><math>$v</math></repeat>
    <p name="p"><math extend="$r"/></p><p name="q"><math extend="$r[1]"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: "1" }], diagnostics: [{ level: error, marks: '<math extend="$r"/>' }] }
```

```yaml case
name: a transposed vector has the vector's coordinates
doenetML: <math name="m">(1,2)'</math><p name="p">$m.x|$m.y</p>
expect: { showsOf: [{ name: p, shows: "1|2" }] }
expectedFailures:
    cells:
        ref: "#5155"
        reason: "x is the whole vector, and y a blank"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a point made from the vertices of a polygon with none is an error at load, as from those of one with several
principle: DIAGNOSTICS-1.1
doenetML: |
    <setup><polygon name="poly"/><triangle name="t" vertices="(0,0) (1,0) (0,1)"/></setup>
    <p name="p"><point extend="$t.vertices"/>|<point extend="$poly.vertices"/></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: '<point extend="$t.vertices"/>', quotes: [$t.vertices, <point>] }
        - { level: error, marks: '<point extend="$poly.vertices"/>', quotes: [$poly.vertices, <point>] }
```

```yaml case
principle: [LISTS-1.3, LISTS-2.3, LISTS-2.5]
name: each kind of collection gives an item by an index, its items twice in a list, sorted in a sort and as the arguments of a function, and an entry of it is one item
doenetML: |
    <setup><function name="f" variables="x y">x+10y</function>
        <list name="a">3 1</list><list name="n" type="number">3 1</list><sequence name="g" from="3" step="-2" length="2"/><group name="G"><math>3</math><math>1</math></group><collect name="h" componentType="math" from="$G"/><sort name="i">3 1</sort><shuffle name="s">3 1</shuffle><repeat name="j" for="3 1" valueName="v"><math>$v</math></repeat><point name="P" xs="3 1"/></setup>
    <p name="p">$a[2] $n[2] $g[2] $h[2] $i[2] $j[2] $P.xs[2]</p><p name="q"><list>$a $a</list>|<list>$g $g</list>|<list>$h $h</list>|<list>$i $i</list>|<list>$j $j</list>|<list>$P.xs $P.xs</list>|<list>$a[1] $a[1]</list></p>
    <p name="s1"><sort>$a</sort>|<sort>$n</sort>|<sort>$g</sort>|<sort>$h</sort>|<sort>$s</sort>|<sort>$j</sort>|<sort>$P.xs</sort></p><p name="t">$$f($a) $$f($n) $$f($g) $$f($h) $$f($i) $$f($j) $$f($P.xs) <evaluate function="$f" input="$j"/></p>
expect:
    showsOf:
        - { name: p, shows: "1 1 1 1 3 1 1" }
        - { name: q, shows: "3, 1, 3, 1|3, 1, 3, 1|3, 1, 3, 1|1, 3, 1, 3|3, 1, 3, 1|3, 1, 3, 1|3, 3" }
        - { name: s1, shows: "1, 3|1, 3|1, 3|1, 3|1, 3|1, 3|1, 3" }
        - { name: t, shows: "13 13 13 13 31 13 13 13" }
```

### LISTS-2.3: a collection is indexed by item; a name or property after it is its own

**Rule.**

- **Index:** an item. The item reached is the component itself, with all its properties, so what
  follows an index works as on the item named alone: `$l[2].x`, `$r[2].P`.
- **Property:** the collection's own, never an item's. A collection's own properties are
  `numItems` (its entries, iterations or picks), the settings every component has (`hide`,
  `fixed`, `disabled`), and the ones that describe it as a whole: `<tally>`'s `categories`, a
  sampler's distribution (`type`, `from`, `to`, `mean`, `variance`, …, and the computed ones such
  as the expected mean), `<sampleMultivariateRandomNumber>`'s `means` and `variances`, and a
  list's `maxNumber` and `unordered`. A list's `text`, `latex` and `value` are not its own: write
  `<text>$l</text>`, `$l`, or `$l[2].text`.
- **Name:** a name after a collection is an error, suggesting an index: `$r.P` → `$r[1].P`. A
  name written inside a `<list>`, `<sort>` or `<shuffle>` is that component (`$l.P`), found as any
  name is.
- **Anything else** names nothing: an error at the reference, decided at load, which suggests an
  index in the item's spelling (`$l.x` → `$l[1].x`) or the collection's own (`numItems`). A
  collection reached through a branch or an item (`$cc.r.P`, `$o[1].t.T`) follows the same rule.
- **Counts:** `numItems` is the one name for how many items a collection has. The older count
  names (`numComponents`, `numPoints`, `numVectors`, `numValues`, …) name nothing on a `<list>`,
  and the error suggests `numItems`.

A property of every item will be written as a slice, `$r[:].P`, if authors need it; that keeps a
name or property after a collection free for the collection's own.

**Examples.**

| Written                                                                                                         | Result                                                                                            |
| --------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| `<repeat name="r" for="1 2" valueName="v"><point name="P">($v, 0)</point></repeat><p>$r.numItems $r[2].P.x</p>` | shows `(1, 0), (2, 0) 2 2`                                                                        |
| `<repeat name="r" for="1 2" valueName="v"><point name="P">($v, 0)</point></repeat><p>$r.P</p>`                  | shows `(1, 0), (2, 0)` and an error box; an error at `$r.P` (today `w0200`, suggesting `$r[1].P`) |
| `<list name="l">x y</list><p>$l.text</p>`                                                                       | shows `x, y` and an error box; an error at `$l.text`                                              |
| `<list name="l">1 2 3</list><p>$l.numComponents</p>`                                                            | shows `1, 2, 3` and an error box; an error at `$l.numComponents`, suggesting `$l.numItems`        |
| `<list name="l" hide>1 2</list><p>$l.hide</p>`                                                                  | shows `true`                                                                                      |
| `<list name="l" maxNumber="2">1 2 3</list><p>$l.maxNumber</p>`                                                  | shows `1, 2 2`                                                                                    |
| `<list name="l" unordered>1 2</list><list name="l2" extend="$l"/><p>$l.unordered $l2.unordered</p>`             | shows `1, 2 1, 2 true true`                                                                       |
| `<tally name="t">1 3 1</tally><p>$t.categories</p>`                                                             | shows `2, 1 1, 3`                                                                                 |
| `<list name="l"><point name="P">(1,2)</point><point>(3,4)</point></list><p>$l.P.x</p>`                          | shows `(1, 2), (3, 4) 1`                                                                          |

**Exceptions.**

- A list a property makes (`$P.xs`) has no `hide`, `fixed` or `disabled` of its own: asking for one
  names nothing, an error at the reference that suggests the component's (`$P.hide`). A `<list>`
  made from it (`<list extend="$P.xs"/>`) has its own, as any tag does.
- A target of an action is named the same way: ACTIONS-1.4.
- A one-shown thing reaches what it shows: CHOICES-1.8.

**Related.** LISTS-1.3, LISTS-2.4, NAMES-1.3, NAMES-1.4, DIAGNOSTICS-2.7.

**Status.** Known violations: #2674 (an error here is a warning, or has no error box:
`$l.numComponents` is a blank), #2652 (`$g.P[1]` through a group holding a list, and `$r[2].g.P`
from outside a repeat, are silent blanks), #2569 (`<collect fixed|disabled|hide>` gives them to what
it collects), #5139 (the cells core's error suggests no index, or one that names nothing), #5140
(the cells core: an index into a sort of a repeat's points is a number), #5256 (the cells core:
`numPoints`, `numVectors` and `numValues` of a list are its count, and the error at its
`numComponents` doesn't suggest `numItems`).

**Cases.**

```yaml case
name: an index then a name reaches into an item
doenetML: <repeat name="r" for="1 2" valueName="v"><point name="P">($v, 0)</point></repeat><p>$r.numItems $r[2].P.x</p>
expect: { shows: "(1, 0), (2, 0) 2 2" }
```

```yaml case
name: a name after a collection is an error
doenetML: <repeat name="r" for="1 2" valueName="v"><point name="P">($v, 0)</point></repeat><p>$r.P</p>
expect:
    shows: (1, 0), (2, 0) ⟦w0200⟧
    diagnostics:
        - { level: error, marks: $r.P, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$r.P"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.P"'
```

```yaml case
name: a list's text is not its own
doenetML: <list name="l">x y</list><p>$l.text</p>
expect:
    shows: x, y ⟦w0200⟧
    diagnostics:
        - { level: error, marks: $l.text, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the error shows no box"
        fails:
            - "after the load: shows"
```

```yaml case
name: a list's latex is not its own; an entry's is the entry's
doenetML: <list name="l">x/y a^b</list><p name="q">$l[1].latex|$l[2].latex</p><p name="r">$l.latex</p>
expect:
    showsOf:
        - { name: q, shows: "\\frac{x}{y}|a^{b}" }
        - { name: r, shows: "⟦w0200⟧" }
    diagnostics:
        - { level: error, marks: $l.latex, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the error shows no box"
        fails:
            - "after the load: r shows"
```

```yaml case
name: a collection's settings are its own
doenetML: <list name="l" hide>1 2</list><p>$l.hide</p>
expect: { shows: "true" }
```

```yaml case
name: a name written inside a list is that component
doenetML: <list name="l"><point name="P">(1,2)</point><point>(3,4)</point></list><p>$l.P.x</p>
expect: { shows: "(1, 2), (3, 4) 1" }
```

```yaml case
name: a list's maxNumber is its own property
doenetML: <list name="l" maxNumber="2">1 2 3</list><p>$l.maxNumber</p>
expect:
    shows: 1, 2 2
    diagnostics: []
```

```yaml case
name: a list's unordered is its own property, carried by an extend
doenetML: <list name="l" unordered>1 2</list><list name="l2" extend="$l"/><p>$l.unordered $l2.unordered</p>
expect:
    shows: 1, 2 1, 2 true true
    diagnostics: []
```

```yaml case
name: a tally's categories describe it as a whole
doenetML: <tally name="t">1 3 1</tally><p>$t.categories</p>
expect: { shows: "2, 1 1, 3" }
```

```yaml case
name: an older count name names nothing on a list
doenetML: <list name="l">1 2 3</list><p>$l.numComponents</p>
expect:
    shows: 1, 2, 3 ⟦⟧
    diagnostics:
        - { level: error, marks: $l.numComponents, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the error shows no box"
        fails:
            - "after the load: shows"
```

```yaml case
name: numItems counts the items of every kind of collection
doenetML: |
    <list name="l">x y z</list>
    <list name="pl" type="point">(1,2) (3,4)</list>
    <sequence name="sq" from="3" to="7"/>
    <selectFromSequence name="sfs" from="1" to="10" numToSelect="3"/>
    <selectRandomNumbers name="srn" numToSelect="2"/>
    <sampleRandomNumbers name="sarn" numSamples="4"/>
    <selectPrimeNumbers name="spn" numToSelect="2" to="20"/>
    <samplePrimeNumbers name="sapn" numSamples="3" to="20"/>
    <graph name="g"><point>(1,2)</point><point>(3,4)</point></graph>
    <collect name="cp" from="$g" componentType="point"/>
    <sort name="so">3 1 2</sort>
    <shuffle name="sh">3 1 2 4</shuffle>
    <repeat name="rp" for="1 2 3" valueName="v"><number>$v</number></repeat>
    <repeat name="rpp" for="1 2" valueName="v"><p>$v</p></repeat>
    <repeatForSequence name="rfs" length="4" valueName="v"><math>$v</math></repeatForSequence>
    <p name="counts">$l.numItems $pl.numItems $sq.numItems $sfs.numItems $srn.numItems $sarn.numItems $spn.numItems $sapn.numItems $cp.numItems $so.numItems $sh.numItems $rp.numItems $rpp.numItems $rfs.numItems</p>
expect:
    showsOf: [{ name: counts, shows: "3 2 5 3 2 4 2 3 2 3 4 3 2 4" }]
```

```yaml case
name: numItems of a list operator, a selection of several and the iterates of a function
doenetML: |
    <cumulativeSum name="cs">1 2 3</cumulativeSum>
    <differences name="df">1 4 9</differences>
    <select name="sel" numToSelect="2"><option><math>x</math></option><option><math>y</math></option><option><math>z</math></option></select>
    <function name="f">2x</function>
    <functionIterates name="fi" function="$f" initialValue="1" numIterates="5"/>
    <p name="counts">$cs.numItems $df.numItems $sel.numItems $fi.numItems</p>
expect:
    showsOf: [{ name: counts, shows: "3 2 2 5" }]
```

```yaml case
name: numItems counts the items of a list of each type and of a collect of paragraphs
doenetML: |
    <list name="nl" type="number">1 2 3 4</list>
    <list name="tl" type="text">a b</list>
    <list name="bl" type="boolean">true false</list>
    <list name="il" type="interval">(1,2) [3,4]</list>
    <list name="vl" type="vector">(1,2) (3,4) (5,6)</list>
    <list name="tul">(1,2) (3,4)</list>
    <section name="sec"><p>A</p><p>B</p><p>C</p></section>
    <collect name="cpp" from="$sec" componentType="p"/>
    <p name="counts">$nl.numItems $tl.numItems $bl.numItems $il.numItems $vl.numItems $tul.numItems $cpp.numItems</p>
expect:
    showsOf: [{ name: counts, shows: "4 2 2 2 3 2 3" }]
```

```yaml case
name: numItems follows the number of items as it changes
doenetML: |
    <mathInput name="n" prefill="2"/>
    <repeatForSequence name="r" length="$n" valueName="v"><p>$v</p></repeatForSequence>
    <sequence name="sq" length="$n"/>
    <p>$r.numItems $sq.numItems</p>
expect: { shows: "[2] 1 2 1, 2 2 2", diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - {
          do: typeMath,
          name: n,
          value: "4",
          expect: { shows: "[4] 1 2 3 4 1, 2, 3, 4 4 4" },
      }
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
name: numItems is the collection's, not an item's; an item that is a collection is reached by index
doenetML: |
    <repeat name="r" for="1 2 3" valueName="v"><sequence length="$v"/></repeat>
    <select name="s" numToSelect="2"><option><sequence length="4"/></option><option><sequence length="4"/></option></select>
    <p name="q">$r.numItems $r[3].numItems $s.numItems $s[1].numItems</p>
expect:
    showsOf: [{ name: q, shows: "3 3 2 4" }]
```

```yaml case
name: a collection's fixed, hide and disabled are its own, not its items'
doenetML: |
    <list name="pl" type="point"><point fixed>(1,2)</point> (3,4)</list>
    <sequence name="sq" length="2"/>
    <repeat name="r" for="1 2" valueName="v"><point fixed>($v, 0)</point></repeat>
    <select name="s" numToSelect="2"><option><point fixed>(1,2)</point></option><option><point fixed>(3,4)</point></option></select>
    <conditionalContent name="cc"><case condition="true"><point fixed>(5,6)</point></case></conditionalContent>
    <graph name="g"><point fixed>(1,2)</point><point>(3,4)</point></graph>
    <collect name="c" from="$g" componentType="point"/>
    <p name="p1">$pl.fixed $sq.fixed $r.fixed $s.fixed $cc.fixed $c.fixed</p>
    <p name="p2">$pl.hide $sq.hide $r.hide $s.hide $cc.hide $c.hide</p>
    <p name="p3">$pl.disabled $r.disabled $s.disabled $cc.disabled $c.disabled</p>
    <p name="p4">$pl[1].fixed $r[1].fixed $s[1].fixed $c[1].fixed</p>
expect:
    showsOf:
        - { name: p1, shows: "false false false false false false" }
        - { name: p2, shows: "false false false false false false" }
        - { name: p3, shows: "false false false false false" }
        - { name: p4, shows: "true true true true" }
```

```yaml case
principle: NAMES-1.1
name: a collection's own property written in another case names nothing
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><point fixed>($v, 0)</point></repeat>
    <graph name="g"><point>(1,2)</point></graph>
    <collect name="c" from="$g" componentType="point"/>
    <sort name="so">3 1 2</sort>
    <p name="q">$r.numitems|$c.NumItems|$so.Fixed|$r.numItems</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|2" }]
    diagnostics:
        - { level: error, marks: $r.numitems }
        - { level: error, marks: $c.NumItems }
        - { level: error, marks: $so.Fixed }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$r.numitems"'
            - 'after the load: no error at "$c.NumItems"'
            - 'after the load: no error at "$so.Fixed"'
            - 'after the load: unexpected warning doenet-w0104 at "$r.numitems"'
            - 'after the load: unexpected warning doenet-w0104 at "$c.NumItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$so.Fixed"'
```

```yaml case
principle: NAMES-1.1
name: numItems and fixed written in another case name nothing after each kind of collection
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><point fixed>($v, 0)</point></repeat>
    <select name="s" numToSelect="2"><option><point fixed>(1,2)</point></option><option><point fixed>(3,4)</point></option></select>
    <collect name="c" from="$r" componentType="point"/>
    <sort name="so">3 1 2</sort>
    <shuffle name="sh"><point fixed>(1,2)</point><point fixed>(3,4)</point></shuffle>
    <p name="q">$s.NUMITEMS|$so.numitems|$sh.numitems|$r.Fixed|$s.FIXED|$c.Fixed|$sh.Fixed|$s.numItems $c.numItems $sh.numItems</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|2 2 2" }]
    diagnostics:
        - { level: error, marks: $s.NUMITEMS }
        - { level: error, marks: $so.numitems }
        - { level: error, marks: $sh.numitems }
        - { level: error, marks: $r.Fixed }
        - { level: error, marks: $s.FIXED }
        - { level: error, marks: $c.Fixed }
        - { level: error, marks: $sh.Fixed }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$s.NUMITEMS"'
            - 'after the load: no error at "$so.numitems"'
            - 'after the load: no error at "$sh.numitems"'
            - 'after the load: no error at "$r.Fixed"'
            - 'after the load: no error at "$s.FIXED"'
            - 'after the load: no error at "$c.Fixed"'
            - 'after the load: no error at "$sh.Fixed"'
            - 'after the load: unexpected warning doenet-w0104 at "$s.NUMITEMS"'
            - 'after the load: unexpected warning doenet-w0104 at "$so.numitems"'
            - 'after the load: unexpected warning doenet-w0104 at "$sh.numitems"'
            - 'after the load: unexpected warning doenet-w0104 at "$r.Fixed"'
            - 'after the load: unexpected warning doenet-w0104 at "$s.FIXED"'
            - 'after the load: unexpected warning doenet-w0104 at "$c.Fixed"'
            - 'after the load: unexpected warning doenet-w0104 at "$sh.Fixed"'
```

```yaml case
name: a collection's attributes are not properties of its own
doenetML: |
    <graph name="g"><point>(1,2)</point><point>(3,4)</point></graph>
    <collect name="c" from="$g" componentType="point" maxNumber="5"/>
    <repeatForSequence name="r" length="2"><math>x</math></repeatForSequence>
    <sequence name="sq" length="2"/>
    <select name="sel" numToSelect="2" withReplacement><option><math>1</math></option><option><math>2</math></option></select>
    <p name="q">$c.from|$c.maxNumber|$c.componentType|$r.length|$sq.length|$sel.numToSelect|$c.numItems</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|2" }]
    diagnostics:
        - { level: error, marks: $c.from, code: doenet-w0200 }
        - { level: error, marks: $c.maxNumber, code: doenet-w0200 }
        - { level: error, marks: $c.componentType, code: doenet-w0200 }
        - { level: error, marks: $r.length, code: doenet-w0200 }
        - { level: error, marks: $sq.length, code: doenet-w0200 }
        - { level: error, marks: $sel.numToSelect, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$c.from"'
            - 'after the load: no error at "$c.maxNumber"'
            - 'after the load: no error at "$c.componentType"'
            - 'after the load: no error at "$r.length"'
            - 'after the load: no error at "$sq.length"'
            - 'after the load: no error at "$sel.numToSelect"'
            - 'after the load: unexpected warning doenet-w0200 at "$c.from"'
            - 'after the load: unexpected warning doenet-w0200 at "$c.maxNumber"'
            - 'after the load: unexpected warning doenet-w0200 at "$c.componentType"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.length"'
            - 'after the load: unexpected warning doenet-w0200 at "$sq.length"'
            - 'after the load: unexpected warning doenet-w0200 at "$sel.numToSelect"'
```

```yaml case
name: the attributes of a sort, a selection, the iterates of a function and the list operators are not their properties
doenetML: |
    <graph name="g"><point name="A">(1,2)</point><point>(3,4)</point></graph>
    <list name="ml">a b</list>
    <collect name="cm" from="$ml" componentType="math" maxNumber="5"/>
    <sort name="s" sortVectorsBy="tail" sortByComponent="1">$A <point>(0,1)</point></sort>
    <shuffle name="sh">$A <point>(0,1)</point></shuffle>
    <select name="sel" numToSelect="2" withReplacement><option><math>1</math></option><option><math>2</math></option></select>
    <function name="f">2x</function>
    <functionIterates name="fi" function="$f" initialValue="1" numIterates="2" forceSymbolic/>
    <selectFromSequence name="sfs" from="1" to="10" numToSelect="2" sort withReplacement/>
    <searchSorted name="ss" target="2" side="right">1 2 3</searchSorted>
    <binCounts name="bc" bins="0 2 4" closed="left">1 3</binCounts>
    <cumulativeSum name="cs" forceNumeric>1 2</cumulativeSum>
    <sortIndices name="si" sortVectorsBy="tail">$A <point>(0,1)</point></sortIndices>
    <p name="q">$cm.maxNumber|$s.sortVectorsBy|$s.sortByComponent|$sel.withReplacement|$fi.numIterates|$fi.forceSymbolic|$sfs.sort|$sfs.withReplacement|$sfs.numToSelect|$ss.side|$bc.closed|$cs.forceNumeric|$si.sortVectorsBy</p>
    <p name="q2">$cm.numItems $sel.numItems $fi.numItems $s.fixed $sh.numItems</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q2, shows: "2 2 2 false 2" }]
    diagnostics:
        - { level: error, marks: $cm.maxNumber, code: doenet-w0200 }
        - { level: error, marks: $s.sortVectorsBy, code: doenet-w0200 }
        - { level: error, marks: $s.sortByComponent, code: doenet-w0200 }
        - { level: error, marks: $sel.withReplacement, code: doenet-w0200 }
        - { level: error, marks: $fi.numIterates, code: doenet-w0200 }
        - { level: error, marks: $fi.forceSymbolic, code: doenet-w0200 }
        - { level: error, marks: $sfs.sort, code: doenet-w0200 }
        - { level: error, marks: $sfs.withReplacement, code: doenet-w0200 }
        - { level: error, marks: $sfs.numToSelect, code: doenet-w0200 }
        - { level: error, marks: $ss.side, code: doenet-w0200 }
        - { level: error, marks: $bc.closed, code: doenet-w0200 }
        - { level: error, marks: $cs.forceNumeric, code: doenet-w0200 }
        - { level: error, marks: $si.sortVectorsBy, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$cm.maxNumber"'
            - 'after the load: no error at "$s.sortVectorsBy"'
            - 'after the load: no error at "$s.sortByComponent"'
            - 'after the load: no error at "$sel.withReplacement"'
            - 'after the load: no error at "$fi.numIterates"'
            - 'after the load: no error at "$fi.forceSymbolic"'
            - 'after the load: no error at "$sfs.sort"'
            - 'after the load: no error at "$sfs.withReplacement"'
            - 'after the load: no error at "$sfs.numToSelect"'
            - 'after the load: no error at "$ss.side"'
            - 'after the load: no error at "$bc.closed"'
            - 'after the load: no error at "$cs.forceNumeric"'
            - 'after the load: no error at "$si.sortVectorsBy"'
            - 'after the load: unexpected warning doenet-w0200 at "$cm.maxNumber"'
            - 'after the load: unexpected warning doenet-w0200 at "$s.sortVectorsBy"'
            - 'after the load: unexpected warning doenet-w0200 at "$s.sortByComponent"'
            - 'after the load: unexpected warning doenet-w0200 at "$sel.withReplacement"'
            - 'after the load: unexpected warning doenet-w0200 at "$fi.numIterates"'
            - 'after the load: unexpected warning doenet-w0200 at "$fi.forceSymbolic"'
            - 'after the load: unexpected warning doenet-w0200 at "$sfs.sort"'
            - 'after the load: unexpected warning doenet-w0200 at "$sfs.withReplacement"'
            - 'after the load: unexpected warning doenet-w0200 at "$sfs.numToSelect"'
            - 'after the load: unexpected warning doenet-w0200 at "$ss.side"'
            - 'after the load: unexpected warning doenet-w0200 at "$bc.closed"'
            - 'after the load: unexpected warning doenet-w0200 at "$cs.forceNumeric"'
            - 'after the load: unexpected warning doenet-w0200 at "$si.sortVectorsBy"'
```

```yaml case
name: how a list reads its maths is not a property of it
doenetML: |
    <list name="ml" splitSymbols="false" functionSymbols="g">ab g(x)</list>
    <p>$ml.splitSymbols|$ml.functionSymbols|$ml.numItems</p>
expect:
    shows: "\\operatorname{ab}, g(x) ⟦⟧|⟦⟧|2"
    diagnostics:
        - { level: error, marks: $ml.splitSymbols, code: doenet-w0200 }
        - { level: error, marks: $ml.functionSymbols, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the error shows no box"
        fails:
            - "after the load: shows"
```

```yaml case
name: a sampler's distribution describes it as a whole; its count of samples is not its own
doenetML: |
    <sampleRandomNumbers name="srn" numSamples="2" from="1" to="3" type="uniform"/>
    <sampleMultivariateRandomNumber name="smv" type="hypergeometric" numInCategories="5 3 2" numDraws="4"/>
    <p name="q">$srn.mean|$srn.type|$srn.from|$smv.numTotal|$srn.numSamples</p>
expect:
    showsOf: [{ name: q, shows: "2|uniform|1|10|⟦⟧" }]
    diagnostics:
        - { level: error, marks: $srn.numSamples, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$srn.numSamples"'
            - 'after the load: unexpected warning doenet-w0200 at "$srn.numSamples"'
```

```yaml case
name: the older count names, and the aliases a list has, name nothing on a collect, sort or shuffle
doenetML: |
    <graph name="g"><point>(1,2)</point><point>(3,4)</point><vector>(1,0)</vector></graph>
    <collect name="cp" from="$g" componentType="point"/>
    <sort name="so">3 1 2</sort>
    <shuffle name="sh"><point>(1,2)</point><point>(3,4)</point></shuffle>
    <p name="q">$cp.numPoints|$cp.numComponents|$so.numValues|$so.maxNumber|$so.unordered|$sh.numPoints|$cp.x|$sh.numDimensions|$cp.numItems</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|2" }]
    diagnostics:
        - { level: error, marks: $cp.numPoints, code: doenet-w0200 }
        - { level: error, marks: $cp.numComponents, code: doenet-w0200 }
        - { level: error, marks: $so.numValues, code: doenet-w0200 }
        - { level: error, marks: $so.maxNumber, code: doenet-w0200 }
        - { level: error, marks: $so.unordered, code: doenet-w0200 }
        - { level: error, marks: $sh.numPoints, code: doenet-w0200 }
        - { level: error, marks: $cp.x, code: doenet-w0200 }
        - { level: error, marks: $sh.numDimensions, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$cp.numPoints"'
            - 'after the load: no error at "$cp.numComponents"'
            - 'after the load: no error at "$so.numValues"'
            - 'after the load: no error at "$so.maxNumber"'
            - 'after the load: no error at "$so.unordered"'
            - 'after the load: no error at "$sh.numPoints"'
            - 'after the load: no error at "$cp.x"'
            - 'after the load: no error at "$sh.numDimensions"'
            - 'after the load: unexpected warning doenet-w0200 at "$cp.numPoints"'
            - 'after the load: unexpected warning doenet-w0200 at "$cp.numComponents"'
            - 'after the load: unexpected warning doenet-w0200 at "$so.numValues"'
            - 'after the load: unexpected warning doenet-w0200 at "$so.maxNumber"'
            - 'after the load: unexpected warning doenet-w0200 at "$so.unordered"'
            - 'after the load: unexpected warning doenet-w0200 at "$sh.numPoints"'
            - 'after the load: unexpected warning doenet-w0200 at "$cp.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$sh.numDimensions"'
```

```yaml case
name: the older count names of points, vectors and intervals name nothing on a collect of them
doenetML: |
    <graph name="g"><point>(1,2)</point><point>(3,4)</point><vector>(1,0)</vector></graph>
    <section name="sec"><interval>(1,2)</interval><interval>[3,4]</interval></section>
    <collect name="cp" from="$g" componentType="point"/>
    <collect name="cv" from="$g" componentType="vector"/>
    <collect name="ci" from="$sec" componentType="interval"/>
    <shuffle name="sh"><point>(1,2)</point><point>(3,4)</point></shuffle>
    <p name="q">$cp.numValues|$cv.numVectors|$ci.numIntervals|$cv.numItems $ci.numItems $sh.numItems</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|⟦⟧|1 2 2" }]
    diagnostics:
        - { level: error, marks: $cp.numValues, code: doenet-w0200 }
        - { level: error, marks: $cv.numVectors, code: doenet-w0200 }
        - { level: error, marks: $ci.numIntervals, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$cp.numValues"'
            - 'after the load: no error at "$cv.numVectors"'
            - 'after the load: no error at "$ci.numIntervals"'
            - 'after the load: unexpected warning doenet-w0200 at "$cp.numValues"'
            - 'after the load: unexpected warning doenet-w0200 at "$cv.numVectors"'
            - 'after the load: unexpected warning doenet-w0200 at "$ci.numIntervals"'
```

```yaml case
name: "a property after a collect names nothing, so an updateValue with it changes nothing; after an index it is the entry's"
doenetML: |
    <group name="grp"><point name="p">(3,2)</point><point name="p2">(1,5)</point></group>
    <collect componentType="point" from="$grp" name="col" />
    <updateValue name="uv1" target="$col.x" newValue="2$(p.x)" />
    <updateValue name="uv2" target="$col[2].x" newValue="9" />
    <p>$p $p2</p>
expect:
    shows: "(3, 2) (1, 5) (3, 2), (1, 5) ⟦w0200⟧ (3, 2) (1, 5)"
    diagnostics:
        - { level: error, marks: $col.x, code: doenet-w0200 }
steps:
    - do: click
      name: uv1
      expect:
          shows: "(3, 2) (1, 5) (3, 2), (1, 5) ⟦w0200⟧ (3, 2) (1, 5)"
          diagnostics:
              - { level: error, marks: $col.x, code: doenet-w0200 }
    - do: click
      name: uv2
      expect:
          shows: "(3, 2) (9, 5) (3, 2), (9, 5) ⟦w0200⟧ (3, 2) (9, 5)"
          diagnostics:
              - { level: error, marks: $col.x, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$col.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$col.x"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$col.x"'
            - 'after step 1 (click): unexpected warning doenet-w0200 at "$col.x"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): no error at "$col.x"'
            - 'after step 2 (click): unexpected warning doenet-w0200 at "$col.x"'
```

```yaml case
name: an index after a property of a list, or after its value, names nothing, as the property alone does
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><list name="pl" type="point">(1,2) (3,4)</list><list name="l" type="math">1 2</list><list name="tl" type="math">(1,2) (3,4)</list></setup>
    <p name="p1">$pl.coords[1]|$pl.xs[1]|$l.value[2]|$pl.value[2].x|$tl.value[2][1]|$pl.value[2][1][1]</p>
expect:
    showsOf:
        - { name: p1, shows: '⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧' }
    diagnostics:
        - { level: error, marks: '$pl.coords[1]' }
        - { level: error, marks: '$pl.xs[1]' }
        - { level: error, marks: '$l.value[2]' }
        - { level: error, marks: '$pl.value[2].x' }
        - { level: error, marks: '$tl.value[2][1]' }
        - { level: error, marks: '$pl.value[2][1][1]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "each is an error, but shows a blank, not an error box"
        fails:
            - "after the load: p1 shows"
```

```yaml case
name: a list a property makes has no hide, fixed or disabled of its own
principle: [PROPERTIES-1.1]
doenetML: |
    <graph><point name="P" hide>(1,2)</point></graph><p>$P.xs.hide</p><p>$P.xs.fixed</p><p>$P.xs.disabled</p>
expect:
    diagnostics: [{ level: error, marks: $P.xs.hide }, { level: error, marks: $P.xs.fixed }, { level: error, marks: $P.xs.disabled }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "each is a warning, not an error, and shows a blank"
        fails:
            - 'after the load: no error at "$P.xs.hide"'
            - 'after the load: no error at "$P.xs.fixed"'
            - 'after the load: no error at "$P.xs.disabled"'
            - 'after the load: unexpected warning doenet-w0200 at "$P.xs.hide"'
            - 'after the load: unexpected warning doenet-w0200 at "$P.xs.fixed"'
            - 'after the load: unexpected warning doenet-w0200 at "$P.xs.disabled"'
```

```yaml case
name: an entry's text is the entry's
doenetML: <list name="bl" type="boolean">true true false</list><p><text>$bl</text>|$bl[3].text</p>
expect: { shows: "true, true, false true, true, false|false" }
```

```yaml case
name: an entry's list is its items, indexed, summed, joined and counted
doenetML: |
    <list name="g"><math>(1,2)</math><math>(3,4)</math></list>
    <p>$g[2].list|$g[2].list[2]|<sum>$g[1].list[1] $g[2].list[1]</sum></p>
    <p><list name="cl" type="number">$g[1].list $g[2].list</list>|$cl.numItems</p>
expect: { shows: "(1, 2), (3, 4) 3, 4|4|4 1, 2, 3, 4|4" }
```

```yaml case
principle: LISTS-1.2
name: a value typed into an item of an entry's list goes to the entry
doenetML: |
    <p><list name="g"><math>(1,2)</math><math>(3,4)</math></list></p>
    <mathInput name="mi" bindValueTo="$g[2].list[1]"/>
expect: { shows: "(1, 2), (3, 4) [3]" }
steps:
    - do: typeMath
      name: mi
      value: "9"
      expect: { shows: "(1, 2), (9, 4) [9]" }
```

```yaml case
principle: sampleMultivariateRandomNumber.draw
name: an attribute made from an entry's list takes its items
doenetML: |
    <setup><list name="g"><math>(2,3,4)</math></list><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="$g[1].list" numDraws="5"/></setup>
    <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="$g[1].list" numDraws="9"/></p>
    <p><boolean>$s.numItems = 3 and $s[1] + $s[2] + $s[3] = 5</boolean></p>
expect: { shows: "2, 3, 4 true" }
```

```yaml case
name: a value typed into an entry's matrix, a row of it or one of its entries goes to the entry, as on the math alone
doenetML: |
    <list name="g"><math>1</math><math format="latex">\begin{bmatrix}1&amp;2\\3&amp;4\end{bmatrix}</math></list>
    <mathInput name="a" bindValueTo="$g[2].matrix[1][1]"/>
    <mathInput name="b" bindValueTo="$g[2].matrix[2]"/>
    <mathInput name="d" bindValueTo="$g[2].matrix"/>
    <p>$g</p>
    <setup><math name="w" format="latex">\begin{bmatrix}1&amp;2\\3&amp;4\end{bmatrix}</math></setup>
    <mathInput name="wa" bindValueTo="$w.matrix[1][1]"/><mathInput name="wb" bindValueTo="$w.matrix[2]"/><mathInput name="wd" bindValueTo="$w.matrix"/>
    <p name="pw">$w</p>
expect: { shows: "1, \\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}\n[1]\n[\\begin{bmatrix} 3 & 4 \\end{bmatrix}]\n[\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}]\n1, \\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix} [1][\\begin{bmatrix} 3 & 4 \\end{bmatrix}][\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}] \\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}" }
steps:
    - { do: typeMath, name: a, value: "9", expect: { shows: "1, \\begin{bmatrix} 9 & 2 \\ 3 & 4 \\end{bmatrix}\n[9]\n[\\begin{bmatrix} 3 & 4 \\end{bmatrix}]\n[\\begin{bmatrix} 9 & 2 \\ 3 & 4 \\end{bmatrix}]\n1, \\begin{bmatrix} 9 & 2 \\ 3 & 4 \\end{bmatrix} [1][\\begin{bmatrix} 3 & 4 \\end{bmatrix}][\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}] \\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}" } }
    - { do: typeMath, name: b, value: "\\begin{bmatrix}7&8\\end{bmatrix}", expect: { shows: "1, \\begin{bmatrix} 9 & 2 \\ 7 & 8 \\end{bmatrix}\n[9]\n[\\begin{bmatrix}7&8\\end{bmatrix}]\n[\\begin{bmatrix} 9 & 2 \\ 7 & 8 \\end{bmatrix}]\n1, \\begin{bmatrix} 9 & 2 \\ 7 & 8 \\end{bmatrix} [1][\\begin{bmatrix} 3 & 4 \\end{bmatrix}][\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}] \\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}" } }
    - { do: typeMath, name: d, value: "\\begin{bmatrix}9&8\\\\7&6\\end{bmatrix}", expect: { shows: "1, \\begin{bmatrix} 9 & 8 \\ 7 & 6 \\end{bmatrix}\n[9]\n[\\begin{bmatrix} 7 & 6 \\end{bmatrix}]\n[\\begin{bmatrix}9&8\\\\7&6\\end{bmatrix}]\n1, \\begin{bmatrix} 9 & 8 \\ 7 & 6 \\end{bmatrix} [1][\\begin{bmatrix} 3 & 4 \\end{bmatrix}][\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}] \\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}" } }
    - { do: typeMath, name: wa, value: "9", expect: { showsOf: [{ name: pw, shows: "\\begin{bmatrix} 9 & 2 \\ 3 & 4 \\end{bmatrix}" }] } }
    - { do: typeMath, name: wb, value: "\\begin{bmatrix}7&8\\end{bmatrix}", expect: { showsOf: [{ name: pw, shows: "\\begin{bmatrix} 9 & 2 \\ 7 & 8 \\end{bmatrix}" }] } }
    - { do: typeMath, name: wd, value: "\\begin{bmatrix}9&8\\\\7&6\\end{bmatrix}", expect: { showsOf: [{ name: pw, shows: "\\begin{bmatrix} 9 & 8 \\ 7 & 6 \\end{bmatrix}" }] } }
expectedFailures:
    js:
        ref: "#4432"
        reason: "a value typed into a matrix property after an index into a list is dropped"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
```

```yaml case
principle: INHERITANCE-2.3
name: a property after an index into a list operator's results is the result's, and after the operator its own
doenetML: |
    <mathInput name="n" prefill="3"/><mathInput name="mi" prefill="2"/><mathInput name="ddi" prefill="3"/>
    <setup><number name="i">$mi</number><number name="dd">$ddi</number><sequence name="src" length="$n" from="1.23456" step="1.23456"/><cumulativeSum name="c" displayDigits="$dd">$src</cumulativeSum><sortIndices name="s">$src</sortIndices></setup>
    <p>$c[2].value|$c[2].text|$c[2].latex|$c[2].number|$c[$i].value|$c[5].text</p>
    <p>$c[2].displayDigits $c[2].fixed $c[2].hidden $c[2].isNumber $c[2].styleNumber $c[2].anchor</p>
    <p><math>$c[2].value</math>|<number>$c[2].value</number>|<math>$c[2].value + 1</math>|<text>$c[2].text</text>|<number>$c[2].displayDigits</number></p>
    <p>$c|<text>$c</text>|$c.value $c.text|$c.fixed|$c[1].fixed $c[2].fixed|$c.displayDigits|$c.styleNumber</p>
    <p><sum><repeat for="$c" valueName="ev">$ev.number</repeat></sum>|$s[2].math $s[2].text $s|<text>$s[$i].text</text></p>
expect:
    shows: "[3] [2] [3] 3.7|3.7|3.7|3.7|3.7|＿ 3 true false true 0 (0, 0) 3.7|3.7|3.7 + 1|3.7|3 1.23, 3.7, 7.41|1.23, 3.7, 7.41|⟦⟧ ⟦⟧|false|true true|⟦⟧|⟦⟧ 12.35|2 2 1, 2, 3|2"
    diagnostics:
        - { level: info, marks: "$c[5].text" }
        - { level: error, marks: $c.value, code: doenet-w0200 }
        - { level: error, marks: $c.text, code: doenet-w0200 }
        - { level: error, marks: $c.displayDigits, code: doenet-w0200 }
        - { level: error, marks: $c.styleNumber, code: doenet-w0200 }
        - { level: info, marks: "$c[2].value" }
        - { level: info, marks: "$c[2].text" }
        - { level: info, marks: "$c[2].latex" }
        - { level: info, marks: "$c[2].number" }
        - { level: info, marks: "$c[$i].value" }
        - { level: info, marks: "$c[2].displayDigits" }
        - { level: info, marks: "$c[2].fixed" }
        - { level: info, marks: "$c[2].hidden" }
        - { level: info, marks: "$c[2].isNumber" }
        - { level: info, marks: "$c[2].styleNumber" }
        - { level: info, marks: "$c[2].anchor" }
        - { level: info, marks: "$c[2].value" }
        - { level: info, marks: "$c[2].value" }
        - { level: info, marks: "$c[2].value" }
        - { level: info, marks: "$c[2].text" }
        - { level: info, marks: "$c[2].displayDigits" }
        - { level: info, marks: "$c[2].fixed" }
        - { level: info, marks: "$s[2].math" }
        - { level: info, marks: "$s[2].text" }
        - { level: info, marks: "$s[$i].text" }
        - { level: info, marks: '$c[1].fixed' }
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: 'displayDigits="$dd"' }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect:
          shows: "[4] [2] [3] 3.7|3.7|3.7|3.7|3.7|＿ 3 true false true 0 (0, 0) 3.7|3.7|3.7 + 1|3.7|3 1.23, 3.7, 7.41, 12.3|1.23, 3.7, 7.41, 12.3|⟦⟧ ⟦⟧|false|true true|⟦⟧|⟦⟧ 24.69|2 2 1, 2, 3, 4|2"
    - do: typeMath
      name: mi
      value: "3"
      expect:
          shows: "[4] [3] [3] 3.7|3.7|3.7|3.7|7.41|＿ 3 true false true 0 (0, 0) 3.7|3.7|3.7 + 1|3.7|3 1.23, 3.7, 7.41, 12.3|1.23, 3.7, 7.41, 12.3|⟦⟧ ⟦⟧|false|true true|⟦⟧|⟦⟧ 24.69|2 2 1, 2, 3, 4|3"
    - do: typeMath
      name: ddi
      value: "1"
      expect:
          shows: "[4] [3] [1] 4|4|4|4|7|＿ 1 true false true 0 (0, 0) 4|4|3.7 + 1|4|1 1, 4, 7, 10|1, 4, 7, 10|⟦⟧ ⟦⟧|false|true true|⟦⟧|⟦⟧ 24.69|2 2 1, 2, 3, 4|3"
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] [3] [1] ＿|＿|＿|＿|＿|＿ ＿ ＿ ＿ ＿ ＿ ＿ ＿|＿|＿ + 1|＿|＿ 1|1|⟦⟧ ⟦⟧|false|true ＿|⟦⟧|⟦⟧ 1|＿ ＿ 1|＿"
expectedFailures:
    js:
        ref: "#2674, #1499, #3210, #4499, #3949"
        reason: "a name after the operator is a warning with no box, and its displayDigits and styleNumber are read, each entry's; an index past an end that can change has no info; a number of a blank is NaN; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
            - 'after step 3 (typeMath): shows'
            - 'after step 4 (typeMath): shows'
            - 'no info at "$c[5].text"'
            - 'no error at "$c.value"'
            - 'no error at "$c.text"'
            - 'no error at "$c.displayDigits"'
            - 'no error at "$c.styleNumber"'
            - 'no info at "$c[2].value"'
            - 'no info at "$c[2].text"'
            - 'no info at "$c[2].latex"'
            - 'no info at "$c[2].number"'
            - 'no info at "$c[$i].value"'
            - 'no info at "$c[2].displayDigits"'
            - 'no info at "$c[2].fixed"'
            - 'no info at "$c[2].hidden"'
            - 'no info at "$c[2].isNumber"'
            - 'no info at "$c[2].styleNumber"'
            - 'no info at "$c[2].anchor"'
            - 'no info at "$s[2].math"'
            - 'no info at "$s[2].text"'
            - 'no info at "$s[$i].text"'
            - 'no info at "$c[1].fixed"'
            - 'no info at "length=\"$n\""'
            - 'no info at "displayDigits=\"$dd\""'
            - 'unexpected warning doenet-w0200 at "$c.value"'
            - 'unexpected warning doenet-w0200 at "$c.text"'
    cells:
        ref: "#4176, #4378, #3822, #5180, #3798, #3494"
        reason: "a property after an index other than value, text, latex, number, hide or hidden is refused (displayDigits, fixed, anchor, and math on sortIndices), a repeat over the operator's results has no number on its values, a property of the operator itself is not an error, and an index past an end that can change has no info; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
            - 'after step 3 (typeMath): shows'
            - 'after step 4 (typeMath): shows'
            - 'no info at "$c[5].text"'
            - 'no error at "$c.displayDigits"'
            - 'no error at "$c.styleNumber"'
            - 'no info at "$c[2].value"'
            - 'no info at "$c[2].text"'
            - 'no info at "$c[2].latex"'
            - 'no info at "$c[2].number"'
            - 'no info at "$c[$i].value"'
            - 'no info at "$c[2].displayDigits"'
            - 'no info at "$c[2].fixed"'
            - 'no info at "$c[2].hidden"'
            - 'no info at "$c[2].isNumber"'
            - 'no info at "$c[2].styleNumber"'
            - 'no info at "$c[2].anchor"'
            - 'no info at "$s[2].math"'
            - 'no info at "$s[2].text"'
            - 'no info at "$s[$i].text"'
            - 'no info at "$c[1].fixed"'
            - 'no info at "length=\"$n\""'
            - 'no info at "displayDigits=\"$dd\""'
            - 'unexpected error cells-path-too-deep at "$c[2].displayDigits"'
            - 'unexpected error cells-path-too-deep at "$c[2].fixed"'
            - 'unexpected error cells-path-too-deep at "$c[2].isNumber"'
            - 'unexpected error cells-path-too-deep at "$c[2].styleNumber"'
            - 'unexpected error cells-path-too-deep at "$c[2].anchor"'
            - 'unexpected error cells-path-too-deep at "$c[1].fixed"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a property an entry of a list in a sort doesn't have names nothing, an error at load
doenetML: |
    <p><sort name="s"><mathList>3 1</mathList><number>7</number></sort></p>
    <p>[$s[1].bogus][$s[1].hide]</p>
expect:
    shows: "1, 3, 7 [⟦⟧][false]"
    diagnostics:
        - { level: error, marks: "$s[1].bogus", code: doenet-w0104 }
        - { level: warning, marks: <mathList>3 1</mathList>, code: doenet-w0267 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$s[1].bogus"'
            - 'after the load: unexpected warning doenet-w0104 at "$s[1].bogus"'
```
```yaml case
name: a name after a property that is a list is an error, on a line, a polygon, a point, a point in a repeat and a collected one
doenetML: |
    <graph><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/><line name="l" through="(7,8) (9,10)"/><point name="Q">(1,2)</point></graph>
    <setup><repeat name="r" for="1"><point name="P">(1,2)</point></repeat><group name="gr"><point>(3,2)</point><point>(5,4)</point></group><collect name="c" from="$gr" componentType="point"/></setup>
    <p>$l.points.x|$pg.vertices.coords|$Q.xs.latex|$r[1].P.xs.text|$c[2].xs.text</p>
expect:
    shows: "[graph] ⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧"
    diagnostics:
        - { level: error, marks: $l.points.x }
        - { level: error, marks: $pg.vertices.coords }
        - { level: error, marks: $Q.xs.latex }
        - { level: error, marks: "$r[1].P.xs.text" }
        - { level: error, marks: "$c[2].xs.text" }
expectedFailures:
    js:
        ref: "#2674, #2852"
        reason: "the name is a warning, or an info in a repeat, and a blank"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$l.points.x"'
            - 'after the load: no error at "$pg.vertices.coords"'
            - 'after the load: no error at "$Q.xs.latex"'
            - 'after the load: no error at "$r[1].P.xs.text"'
            - 'after the load: no error at "$c[2].xs.text"'
            - 'after the load: unexpected warning doenet-w0200 at "$l.points.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$pg.vertices.coords"'
            - 'after the load: unexpected warning doenet-w0200 at "$Q.xs.latex"'
            - 'after the load: unexpected info doenet-i0018 at "$r[1].P.xs.text"'
            - 'after the load: unexpected warning doenet-w0104 at "$c[2].xs.text"'
```

```yaml case
name: a property of several values counts its items with numItems; a property it lacks, an older count name, and a property after an entry that the entry lacks, name nothing
doenetML: |
    <setup><point name="P">(1,2,3)</point><point name="Q">(5)</point><polygon name="poly" vertices="(0,0) (1,0)"/></setup>
    <p name="q3">$P.xs.numItems|$poly.vertices.numItems|<math>$P.xs.numItems + 1</math>|<integer extend="$P.xs.numItems"/>|$Q.xs.numItems</p>
    <p name="q4">$P.xs.text|$poly.vertices.x|$P.xs.numComponents|$P.xs[2].numItems|$poly.vertices[2].numItems|$poly.vertices[2].x</p>
expect:
    showsOf: [{ name: q3, shows: "3|2|3 + 1|3|1" }, { name: q4, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|1" }]
    diagnostics:
        - { level: error, marks: $P.xs.text, quotes: [$P.xs.text] }
        - { level: error, marks: $poly.vertices.x, quotes: [$poly.vertices.x] }
        - { level: error, marks: $P.xs.numComponents, quotes: [$P.xs.numComponents] }
        - { level: error, marks: '$P.xs[2].numItems', quotes: ['$P.xs[2].numItems'] }
        - { level: error, marks: '$poly.vertices[2].numItems', quotes: ['$poly.vertices[2].numItems'] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "each is a warning, with a blank, not an error with a box"
        fails:
            - 'after the load: q4 shows'
            - 'after the load: no error at "$P.xs.text" quoting ["$P.xs.text"]'
            - 'after the load: no error at "$poly.vertices.x" quoting ["$poly.vertices.x"]'
            - 'after the load: no error at "$P.xs.numComponents" quoting ["$P.xs.numComponents"]'
            - 'after the load: no error at "$P.xs[2].numItems" quoting ["$P.xs[2].numItems"]'
            - 'after the load: no error at "$poly.vertices[2].numItems" quoting ["$poly.vertices[2].numItems"]'
            - 'after the load: unexpected warning doenet-w0200 at "$P.xs.text"'
            - 'after the load: unexpected warning doenet-w0200 at "$poly.vertices.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$P.xs.numComponents"'
            - 'after the load: unexpected warning doenet-w0104 at "$P.xs[2].numItems"'
            - 'after the load: unexpected warning doenet-w0104 at "$poly.vertices[2].numItems"'
```

```yaml case
name: "a property after a select of several, a repeat or a group holding one is an error that suggests an index, in a text too and through a reload; the index then a name reaches the item"
doenetML: |
    <select name="s" numToSelect="2"><option><math>x</math></option><option><text>hi</text></option></select>
    <p name="p">[$s.x] [$s.value]</p><text name="t">$s.x</text>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }, { name: t, shows: "＿" }]
    diagnostics:
        - { level: error, marks: $s.x, quotes: [$s.x, "$s[1].x"] }
        - { level: error, marks: $s.value }
        - { level: error, marks: $s.x, quotes: [$s.x, "$s[1].x"] }
steps:
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }, { name: t, shows: "＿" }]
          diagnostics:
              - { level: error, marks: $s.x, quotes: [$s.x, "$s[1].x"] }
              - { level: error, marks: $s.value }
              - { level: error, marks: $s.x, quotes: [$s.x, "$s[1].x"] }
    - do: load
      doenetML: |
          <repeat name="r" for="1 2" valueName="v"><point name="P">($v,1)</point><point>($v,2)</point></repeat>
          <group name="g">$r</group>
          <select name="s" numToSelect="2"><option><point name="P">(1,2)</point><point>(3,5)</point></option><option><point name="P">(1,4)</point><point>(7,2)</point></option></select>
          <p name="p">[$r.x] [$g.x] [$s.x]</p>
          <p name="q">[$r[2].P.x] [$s[1].P.x]</p><p name="q2">[$g[2].P.x]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }, { name: q, shows: "[2] [1]" }, { name: q2, shows: "[2]" }]
          diagnostics:
              - { level: error, marks: $r.x, quotes: [$r.x, "$r[1].x"] }
              - { level: error, marks: $g.x, quotes: [$g.x, "$g[1].x"] }
              - { level: error, marks: $s.x, quotes: [$s.x, "$s[1].x"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning (w0200), a blank with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$s.x" quoting ["$s.x","$s[1].x"]'
            - 'after the load: no error at "$s.value"'
            - 'after the load: unexpected warning doenet-w0200 at "$s.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$s.value"'
            - 'after step 1 (reload): p shows'
            - 'after step 1 (reload): no error at "$s.x" quoting ["$s.x","$s[1].x"]'
            - 'after step 1 (reload): no error at "$s.value"'
            - 'after step 1 (reload): unexpected warning doenet-w0200 at "$s.x"'
            - 'after step 1 (reload): unexpected warning doenet-w0200 at "$s.value"'
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): no error at "$r.x" quoting ["$r.x","$r[1].x"]'
            - 'after step 2 (load): no error at "$g.x" quoting ["$g.x","$g[1].x"]'
            - 'after step 2 (load): no error at "$s.x" quoting ["$s.x","$s[1].x"]'
            - 'after step 2 (load): unexpected warning doenet-w0200 at "$r.x"'
            - 'after step 2 (load): unexpected warning doenet-w0200 at "$g.x"'
            - 'after step 2 (load): unexpected warning doenet-w0200 at "$s.x"'
```

```yaml case
name: a name an item holds, after a repeat of any count, or a select of several, alone or with a property after it, is an error that suggests an index
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup><repeat name="r" for="1 2" valueName="v"><point name="P">($v,3)</point><text name="t">a</text></repeat><repeat name="r1" for="5" valueName="v"><point name="P">($v,3)</point></repeat>
    <select name="s" numToSelect="2"><option><point name="P">(1,2)</point></option><option><point name="P">(3,4)</point></option></select></setup>
    <p name="p">[$r.P] [$r.P.x] [$r.t] [$r1.P.x] [$s.P.x]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }]
    diagnostics:
        - { level: error, marks: $r.P, quotes: [$r.P, "$r[1].P"] }
        - { level: error, marks: $r.P.x, quotes: [$r.P.x, "$r[1].P.x"] }
        - { level: error, marks: $r.t, quotes: [$r.t, "$r[1].t"] }
        - { level: error, marks: $r1.P.x, quotes: [$r1.P.x, "$r1[1].P.x"] }
        - { level: error, marks: $s.P.x, quotes: [$s.P.x, "$s[1].P.x"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$r.P" quoting ["$r.P","$r[1].P"]'
            - 'after the load: no error at "$r.P.x" quoting ["$r.P.x","$r[1].P.x"]'
            - 'after the load: no error at "$r.t" quoting ["$r.t","$r[1].t"]'
            - 'after the load: no error at "$r1.P.x" quoting ["$r1.P.x","$r1[1].P.x"]'
            - 'after the load: no error at "$s.P.x" quoting ["$s.P.x","$s[1].P.x"]'
            - 'after the load: unexpected warning doenet-w0200 at "$r.P"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.P.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.t"'
            - 'after the load: unexpected warning doenet-w0200 at "$r1.P.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$s.P.x"'
    cells:
        ref: "#5139"
        reason: "after a name and a property the suggestion is missing or leaves out the property"
        fails:
            - 'after the load: no error at "$r.P.x" quoting ["$r.P.x","$r[1].P.x"]'
            - 'after the load: no error at "$r1.P.x" quoting ["$r1.P.x","$r1[1].P.x"]'
            - 'after the load: no error at "$s.P.x" quoting ["$s.P.x","$s[1].P.x"]'
            - 'after the load: unexpected error cells-path-too-deep at "$r.P.x"'
            - 'after the load: unexpected error cells-path-too-deep at "$r1.P.x"'
            - 'after the load: unexpected error doenet-w0200 at "$s.P.x"'
```

```yaml case
name: a name inside what a collect gathers, written after the collect, is an error that suggests an index
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup><section name="sec"><group><point name="Q">(5,6)</point></group><group><point name="Q">(7,8)</point></group></section><collect name="c" from="$sec" componentType="group"/></setup>
    <p name="p">[$c.Q]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics: [{ level: error, marks: $c.Q, quotes: [$c.Q, "$c[1].Q"] }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$c.Q" quoting ["$c.Q","$c[1].Q"]'
            - 'after the load: unexpected warning doenet-w0200 at "$c.Q"'
    cells:
        ref: "#4716"
        reason: "a collect of groups is refused"
        fails:
            - 'after the load: unexpected error doenet-w0073 at "componentType=\"group\""'
```

```yaml case
name: a name that is an item of a collect, a sort, a shuffle or a list, made there by a repeat or a select, is an error that suggests the index alone
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup><section name="sec"><point name="A">(1,2)</point></section><collect name="c" from="$sec" componentType="point"/>
    <sort name="so"><repeat for="3 1" valueName="v"><point name="P">($v,1)</point></repeat></sort><shuffle name="sh"><select numToSelect="2"><option><text name="T">a</text></option><option><text>b</text></option></select></shuffle>
    <list name="l" type="point"><repeat for="1 2" valueName="v"><point name="P">($v,1)</point></repeat></list></setup>
    <p name="p">[$c.A] [$so.P] [$so.P.x] [$sh.T] [$l.P] [$l.P.x]</p><p name="q">$c[1] $so[1] $so[2].x $l[2]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }, { name: q, shows: "(1,2) (1,1) 3 (2,1)" }]
    diagnostics:
        - { level: error, marks: $c.A, quotes: ["$c[1]"] }
        - { level: error, marks: $so.P, quotes: ["$so[1]"] }
        - { level: error, marks: $so.P.x, quotes: ["$so[1].x"] }
        - { level: error, marks: $sh.T, quotes: ["$sh[1]"] }
        - { level: error, marks: $l.P, quotes: ["$l[1]"] }
        - { level: error, marks: $l.P.x, quotes: ["$l[1].x"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank with no box; an error with no box after a list"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$c.A" quoting ["$c[1]"]'
            - 'after the load: no error at "$so.P" quoting ["$so[1]"]'
            - 'after the load: no error at "$so.P.x" quoting ["$so[1].x"]'
            - 'after the load: no error at "$sh.T" quoting ["$sh[1]"]'
            - 'after the load: unexpected warning doenet-w0200 at "$c.A"'
            - 'after the load: unexpected warning doenet-w0200 at "$so.P"'
            - 'after the load: unexpected warning doenet-w0200 at "$so.P.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$sh.T"'
    cells:
        ref: "#5139, #5140, #3822"
        reason: "no suggestion after a sort or a shuffle, an index into a sort of a repeat's points is a number, and a list of a repeat's points is refused"
        fails:
            - 'after the load: no error at "$so.P" quoting ["$so[1]"]'
            - 'after the load: no error at "$so.P.x" quoting ["$so[1].x"]'
            - 'after the load: no error at "$sh.T" quoting ["$sh[1]"]'
            - 'after the load: no error at "$l.P" quoting ["$l[1]"]'
            - 'after the load: no error at "$l.P.x" quoting ["$l[1].x"]'
            - 'after the load: unexpected error cells-path-too-deep at "$so.P.x"'
            - 'after the load: unexpected error cells-path-too-deep at "$so[2].x"'
            - 'after the load: unexpected warning cells-request-reaches-its-source-twice at ""'
            - 'after the load: unexpected error doenet-e0106 at "$so.P"'
            - 'after the load: unexpected error doenet-e0106 at "$sh.T"'
            - 'after the load: unexpected error doenet-e0106 at "$l.P"'
            - 'after the load: unexpected error cells-path-too-deep at "$l.P.x"'
```

```yaml case
name: a property written in another case after a repeat, a collect, a list of points or a sequence is an error that suggests the item's spelling after an index
principle: [NAMES-1.1, DIAGNOSTICS-2.3]
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><point name="P">($v,3)</point></repeat><setup><section name="sec"><point>(1,2)</point></section><collect name="c" from="$sec" componentType="point"/><list name="l" type="point">(1,2) (3,4)</list><sequence name="s" to="3"/></setup>
    <p name="p">[$r.X] [$r.p] [$c.X] [$l.X] [$s.Value]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }]
    diagnostics:
        - { level: error, marks: $r.X, quotes: ["$r[1].x"] }
        - { level: error, marks: $r.p, quotes: ["$r[1].P"] }
        - { level: error, marks: $c.X, quotes: ["$c[1].x"] }
        - { level: error, marks: $l.X, quotes: ["$l[1].x"] }
        - { level: error, marks: $s.Value, quotes: ["$s[1].value"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank with no box; an error with no box after a list"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$r.X" quoting ["$r[1].x"]'
            - 'after the load: no error at "$r.p" quoting ["$r[1].P"]'
            - 'after the load: no error at "$c.X" quoting ["$c[1].x"]'
            - 'after the load: no error at "$s.Value" quoting ["$s[1].value"]'
            - 'after the load: unexpected warning doenet-w0200 at "$r.X"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.p"'
            - 'after the load: unexpected warning doenet-w0200 at "$c.X"'
            - 'after the load: unexpected warning doenet-w0200 at "$s.Value"'
    cells:
        ref: "#5139"
        reason: "the suggestion keeps the case written, or there is none"
        fails:
            - 'after the load: no error at "$r.X" quoting ["$r[1].x"]'
            - 'after the load: no error at "$r.p" quoting ["$r[1].P"]'
            - 'after the load: no error at "$c.X" quoting ["$c[1].x"]'
            - 'after the load: no error at "$l.X" quoting ["$l[1].x"]'
            - 'after the load: no error at "$s.Value" quoting ["$s[1].value"]'
            - 'after the load: unexpected error doenet-w0200 at "$r.X"'
            - 'after the load: unexpected error doenet-w0200 at "$r.p"'
            - 'after the load: unexpected error doenet-w0200 at "$c.X"'
            - 'after the load: unexpected error doenet-e0106 at "$l.X"'
            - 'after the load: unexpected error doenet-e0106 at "$s.Value"'
```

```yaml case
name: after an index into a repeat, a select of several, a repeat in a repeat or a list of points, a name or a property is the item's
principle: LISTS-1.3
doenetML: |
    <setup><repeat name="r" for="1 2" valueName="v"><point name="P">($v,3)</point><text name="t">a</text></repeat>
    <select name="s" numToSelect="2"><option><point name="P">(1,2)</point></option><option><point name="P">(1,4)</point></option></select>
    <repeat name="o" for="1 2" valueName="v"><group name="G"><math name="m">$v^2</math></group><repeat name="q" for="a b" valueName="w"><text name="t">$v$w</text></repeat></repeat>
    <list name="l" type="point">(1,2) (3,4)</list></setup>
    <p name="p">$r[2].P $r[1].P.x $s[2].P.x $o[2].G.m $o[2].q[1].t $l[2].x</p>
expect: { showsOf: [{ name: p, shows: "(2,3) 1 1 2^{2} 2a 3" }] }
```

```yaml case
name: a repeat's value and index names after the repeat are an error, and after an index the iteration's, also where the iteration holds a list
principle: REPEATS-1.2
doenetML: |
    <setup><repeat name="r" for="3 5" valueName="v" indexName="i"><math>$v+1</math></repeat><repeat name="o" for="(1,2) (3,4)" valueName="v" indexName="i"><list type="point">(7,8) (9,10)</list></repeat></setup>
    <p name="p">[$r.v] [$r.i]</p><p name="q">$r[2].v $r[1].i $o[1].v.x $o[2].v $o[2].i $o[2][2].x</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }, { name: q, shows: "5 1 1 (3,4) 2 9" }]
    diagnostics: [{ level: error, marks: $r.v }, { level: error, marks: $r.i }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$r.v"'
            - 'after the load: no error at "$r.i"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.v"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.i"'
```

```yaml case
name: a name after a repeat, written in its own template, is an error at it and no cycle, once
principle: [NAMES-1.7, DIAGNOSTICS-2.4]
doenetML: |
    <p name="p"><repeat name="r" for="1 2" valueName="v"><math name="m">$v + $r.m</math></repeat></p><p name="q">$r[1].m</p>
expect:
    showsOf: [{ name: p, shows: "1+＿⟦⟧, 2+＿⟦⟧" }, { name: q, shows: "1+＿" }]
    diagnostics: [{ level: error, marks: $r.m }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$r.m"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.m"'
```

```yaml case
name: a collection reached through a case, a pick or an iteration, at any depth, takes a name or a property after an index only, and its error suggests one
principle: [CHOICES-1.5, CHOICES-1.8]
doenetML: |
    <setup><conditionalContent name="cc"><case condition="true"><conditionalContent><case condition="true"><repeat name="r" for="1 2" valueName="v"><point name="P">($v,1)</point></repeat></case></conditionalContent></case></conditionalContent>
    <select name="s"><option><repeat name="q" for="1 2" valueName="v"><point name="Q">($v,2)</point></repeat></option></select>
    <repeat name="o" for="1"><repeat name="t" for="1 2" valueName="v"><point name="T">($v,3)</point></repeat></repeat>
    <conditionalContent name="dd"><case condition="true"><list name="l" type="point">(1,2) (3,4)</list></case></conditionalContent></setup>
    <p name="p">[$cc.r.P] [$r.P] [$s.q.Q] [$o[1].t.T] [$dd.l.x] [$dd.x]</p>
    <p name="w">$cc.r[2].P $s.q[1].Q.y $o[1].t[2].T $dd.l[2].x $dd[2].x $cc.r.numItems</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }, { name: w, shows: "(2,1) 2 (2,3) 3 3 2" }]
    diagnostics:
        - { level: error, marks: $cc.r.P, quotes: ["$cc.r[1].P"] }
        - { level: error, marks: $r.P, quotes: ["$r[1].P"] }
        - { level: error, marks: $s.q.Q, quotes: ["$s.q[1].Q"] }
        - { level: error, marks: "$o[1].t.T", quotes: ["$o[1].t[1].T"] }
        - { level: error, marks: $dd.l.x, quotes: ["$dd.l[1].x"] }
        - { level: error, marks: $dd.x, quotes: ["$dd[1].x"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and a blank with no box; an error with no box after a list"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$cc.r.P" quoting ["$cc.r[1].P"]'
            - 'after the load: no error at "$r.P" quoting ["$r[1].P"]'
            - 'after the load: no error at "$s.q.Q" quoting ["$s.q[1].Q"]'
            - 'after the load: no error at "$o[1].t.T" quoting ["$o[1].t[1].T"]'
            - 'after the load: unexpected warning doenet-w0200 at "$cc.r.P"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.P"'
            - 'after the load: unexpected warning doenet-w0200 at "$s.q.Q"'
            - 'after the load: unexpected warning doenet-w0200 at "$o[1].t.T"'
    cells:
        ref: "#5142, #4584, #5139"
        reason: "no suggestion, or one from the last name alone; an index after the name of a repeat in a conditional in a conditional, and its numItems, are refused, and an index into a list a conditional shows is a blank"
        fails:
            - 'after the load: w shows'
            - 'after the load: unexpected error cells-banned at "$cc.r[2].P"'
            - 'after the load: no error at "$cc.r.P" quoting ["$cc.r[1].P"]'
            - 'after the load: no error at "$r.P" quoting ["$r[1].P"]'
            - 'after the load: no error at "$s.q.Q" quoting ["$s.q[1].Q"]'
            - 'after the load: no error at "$o[1].t.T" quoting ["$o[1].t[1].T"]'
            - 'after the load: no error at "$dd.l.x" quoting ["$dd.l[1].x"]'
            - 'after the load: no error at "$dd.x" quoting ["$dd[1].x"]'
            - 'after the load: unexpected error doenet-w0104 at "$dd.x"'
            - 'after the load: unexpected error doenet-e0106 at "$cc.r.P"'
            - 'after the load: unexpected error doenet-e0106 at "$r.P"'
            - 'after the load: unexpected error doenet-w0200 at "$s.q.Q"'
            - 'after the load: unexpected error doenet-w0200 at "$o[1].t.T"'
            - 'after the load: unexpected error doenet-e0106 at "$dd.l.x"'
            - 'after the load: unexpected error doenet-e0106 at "$cc.r.numItems"'
```

```yaml case
name: in an iteration that holds a list, or whose case or pick does, an index after the iteration's is the list's, and a property after the iteration names nothing
principle: [LISTS-2.4, CHOICES-1.8]
doenetML: |
    <setup><repeat name="a" for="1 2" valueName="v"><conditionalContent><case condition="true"><list type="point">(1,2) (3,4)</list></case><else><list type="point">(5,6)</list></else></conditionalContent></repeat>
    <repeat name="b" for="1 2" valueName="v"><conditionalContent><case condition="true"><point>(1,2)</point></case></conditionalContent></repeat>
    <repeat name="c" for="1 2" valueName="v"><select><option><list type="point">(1,2) (3,4)</list></option><option><list type="point">(1,6)</list></option></select></repeat>
    <repeat name="d" for="1 2" valueName="v"><list type="point">(1,2) (3,4)</list></repeat></setup>
    <p name="p">[$a[1].x] [$c[1].x] [$d[1].x]</p><p name="q">$a[1][2].x $a[1].numItems $b[1].x $c[1][1].x $d[1][2].x</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }, { name: q, shows: "3 2 1 1 3" }]
    diagnostics: [{ level: error, marks: "$a[1].x" }, { level: error, marks: "$c[1].x" }, { level: error, marks: "$d[1].x" }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "an error with no box"
        fails:
            - 'after the load: p shows'
    cells:
        ref: "#4584"
        reason: "an index into the list the case shows is a blank"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: a tag made from a property after a select of several, a repeat or a list is a blank with its box, an error at the reference, whatever the count, though a component has the name of the property
principle: [DIAGNOSTICS-2.7, DIAGNOSTICS-2.4]
doenetML: |
    <setup><math name="x">1</math><number name="n">1</number><select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select><repeatForSequence name="r" length="$n" valueName="v"><point>($v,1)</point></repeatForSequence><list name="l" type="point">(1,2) (3,4)</list></setup>
    <p name="p">[<math extend="$s.x"/>] [<math extend="$r.x"/>] [<math extend="$l.x"/>]</p>
expect:
    showsOf: [{ name: p, shows: "[＿⟦⟧] [＿⟦⟧] [＿⟦⟧]" }]
    diagnostics: [{ level: error, marks: $s.x }, { level: error, marks: $r.x }, { level: error, marks: $l.x }]
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "a warning at the tag, and a blank with no box; after a list, the error at the tag, and the box alone"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$s.x"'
            - 'after the load: no error at "$r.x"'
            - 'after the load: no error at "$l.x"'
            - 'after the load: unexpected warning doenet-w0200 at "<math extend=\"$s.x\"/>"'
            - 'after the load: unexpected warning doenet-w0200 at "<math extend=\"$r.x\"/>"'
            - 'after the load: unexpected error doenet-w0200 at "<math extend=\"$l.x\"/>"'
```

```yaml case
name: a collection's own numItems, hide, fixed and disabled, as written on it, the numItems of one in a group in groups, and the maxNumber of a list with no limit
principle: LISTS-2.4
doenetML: |
    <repeat name="r" for="1 2" valueName="v" hide><point>($v,3)</point></repeat>
    <setup><select name="s" numToSelect="2" fixed><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select>
    <group name="h"><group><group><repeat for="4 5 6" valueName="v"><point name="P">($v,3)</point></repeat></group></group></group><group name="k">$h</group><list name="m">1 2</list></setup>
    <p name="p">$r.numItems $r.hide $r.fixed $s.numItems $s.fixed $s.disabled $h.numItems $k.numItems $h[2].P.x $k[3].x $m.maxNumber</p>
expect: { showsOf: [{ name: p, shows: "2 true false 2 true false 3 3 5 6 ∞" }] }
```

```yaml case
name: a name written in a list or a sort, or on a tag made with extend or copy there, reaches it after an extend of the list, a group holding it, and in each iteration of a repeat and its copies
principle: LISTS-2.4
doenetML: |
    <setup><list name="l" type="point"><point name="P">(1,2)</point><point>(3,4)</point></list><list name="l2" extend="$l"/><sort name="so"><number name="n">3</number><number>1</number></sort>
    <math name="m">x</math><list name="k"><math name="h" extend="$m"/><math name="j" copy="$m"/> 2</list><list name="e" extend="$k"/>
    <group name="g2"><list extend="$l"/></group><group name="g3"><list name="pp" extend="$l"/></group>
    <repeat name="r" for="1 2" valueName="v"><list name="rl" type="point"><point name="A">($v,2)</point></list><group name="g">$rl</group><point name="q" extend="$g.A"/><math name="w">$g.A.x</math></repeat><repeat name="r2" extend="$r"/><repeat name="r3" copy="$r"/></setup>
    <p name="p">$l2.P.x $so.n $e.h $e.j $g2.P $g3.P $g3.P.x</p><p name="q">$r[1].q $r[2].w $r2[2].q $r3[2].q</p>
expect: { showsOf: [{ name: p, shows: "1 3 x x (1,2) (1,2) 1" }, { name: q, shows: "(1,2) 2 (2,2) (2,2)" }] }
expectedFailures:
    cells:
        ref: "#3853"
        reason: "a name after a group holding an extend of a list names nothing"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-path-too-deep at "$g3.P.x"'
            - 'after the load: unexpected error doenet-e0106 at "$g2.P"'
            - 'after the load: unexpected error doenet-e0106 at "$g3.P"'
```

```yaml case
name: numDimensions after a list of points or vectors names nothing, an error; after an index it is the entry's
doenetML: |
    <list name="pl" type="point">(1,2) (3,4)</list><list name="ml" type="point">(1,2) (3,4,5)</list><list name="vl" type="vector">(1,2)</list>
    <p name="p">$pl.numDimensions; $vl.numDimensions; $ml[1].numDimensions; $ml[2].numDimensions; $vl[1].numDimensions</p>
    <p name="q"><repeat for="$ml" valueName="v">$v.numDimensions</repeat></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧; ⟦⟧; 2; 3; 2" }, { name: q, shows: "2, 3" }]
    diagnostics:
        - { level: error, marks: "$pl.numDimensions", quotes: ["$pl[1].numDimensions"] }
        - { level: error, marks: "$vl.numDimensions", quotes: ["$vl[1].numDimensions"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "no error box"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5139"
        reason: "the error suggests no index"
        fails:
            - 'no error at "$pl.numDimensions"'
            - 'no error at "$vl.numDimensions"'
            - 'unexpected error doenet-e0106 at "$pl.numDimensions"'
            - 'unexpected error doenet-e0106 at "$vl.numDimensions"'
```

```yaml case
name: no older count name names anything on a list, of points or of vectors either
principle: DIAGNOSTICS-2.3
doenetML: |
    <list type="number" name="n">1 2 3</list><list type="point" name="pp">(1,2) (3,4)</list><list type="vector" name="v">(1,2)</list>
    <p name="p">$n.numValues|$pp.numPoints|$pp.numValues|$v.numVectors|$n.numComponents|$pp.numComponents</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: '$n.numValues', quotes: ['$n.numItems'] }
        - { level: error, marks: '$pp.numPoints', quotes: ['$pp.numItems'] }
        - { level: error, marks: '$pp.numValues', quotes: ['$pp.numItems'] }
        - { level: error, marks: '$v.numVectors', quotes: ['$v.numItems'] }
        - { level: error, marks: '$n.numComponents', quotes: ['$n.numItems'] }
        - { level: error, marks: '$pp.numComponents', quotes: ['$pp.numItems'] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the error shows no box"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5256"
        reason: "each gives the count, but `numComponents`, whose error doesn't suggest `numItems`"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$n.numValues"'
            - 'after the load: no error at "$pp.numPoints"'
            - 'after the load: no error at "$pp.numValues"'
            - 'after the load: no error at "$v.numVectors"'
            - 'after the load: no error at "$n.numComponents"'
            - 'after the load: no error at "$pp.numComponents"'
            - 'after the load: unexpected error doenet-e0106 at "$n.numComponents"'
            - 'after the load: unexpected error doenet-e0106 at "$pp.numComponents"'
```

```yaml case
name: an entry's list, vector, x, matrix, rows and columns are those of the math alone, by an index too, and an index that names nothing is an error on both
doenetML: |
    <setup><list type="math" name="g"><math>(3,4)</math><math format="latex">\begin{bmatrix}1&2\\3&4\end{bmatrix}</math></list><math name="w">(3,4)</math><math name="u" format="latex">\begin{bmatrix}1&2\\3&4\end{bmatrix}</math></setup>
    <p name="p">$g[1].list|$g[1].list[2]|$g[1].vector[2]|$g[1].x|$g[1].numDimensions|$g[2].matrix[2][1]|$g[2].rows[1][2]|$g[2].columns[2][2]</p>
    <p name="q">$w.list|$w.list[2]|$w.vector[2]|$w.x|$w.numDimensions|$u.matrix[2][1]|$u.rows[1][2]|$u.columns[2][2]</p>
    <p name="r">$g[1].list[3] $g[1].list[0] $g[1].list[2][1] $g[2].matrix[3] $g[2].matrix[1][3]</p><p name="s">$w.list[3] $w.list[0] $w.list[2][1] $u.matrix[3] $u.matrix[1][3]</p>
expect:
    showsOf: [{ name: p, shows: "3, 4|4|4|3|2|3|2|4" }, { name: q, shows: "3, 4|4|4|3|2|3|2|4" }, { name: r, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }, { name: s, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: '$g[1].list[3]' }
        - { level: error, marks: '$g[1].list[0]' }
        - { level: error, marks: '$g[1].list[2][1]' }
        - { level: error, marks: '$g[2].matrix[3]' }
        - { level: error, marks: '$g[2].matrix[1][3]' }
        - { level: error, marks: '$w.list[3]' }
        - { level: error, marks: '$w.list[0]' }
        - { level: error, marks: '$w.list[2][1]' }
        - { level: error, marks: '$u.matrix[3]' }
        - { level: error, marks: '$u.matrix[1][3]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a blank with a warning or nothing, not an error"
        fails:
            - "after the load: r shows"
            - "after the load: s shows"
            - 'after the load: no error at "$g[1].list[3]"'
            - 'after the load: no error at "$g[1].list[0]"'
            - 'after the load: no error at "$g[1].list[2][1]"'
            - 'after the load: no error at "$g[2].matrix[3]"'
            - 'after the load: no error at "$g[2].matrix[1][3]"'
            - 'after the load: no error at "$w.list[3]"'
            - 'after the load: no error at "$w.list[0]"'
            - 'after the load: no error at "$w.list[2][1]"'
            - 'after the load: no error at "$u.matrix[3]"'
            - 'after the load: no error at "$u.matrix[1][3]"'
            - 'after the load: unexpected warning doenet-w0100 at "$w.list[2][1]"'
            - 'after the load: unexpected warning doenet-w0104 at "$g[1].list[0]"'
            - 'after the load: unexpected warning doenet-w0100 at "$g[1].list[2][1]"'
            - 'after the load: unexpected warning doenet-w0104 at "$w.list[0]"'
    cells:
        ref: "#2674"
        reason: "an index past the end of a math's list or matrix, or into a number in one, is a blank with no error"
        fails:
            - "after the load: r shows"
            - "after the load: s shows"
            - 'after the load: no error at "$g[1].list[3]"'
            - 'after the load: no error at "$g[1].list[2][1]"'
            - 'after the load: no error at "$g[2].matrix[3]"'
            - 'after the load: no error at "$g[2].matrix[1][3]"'
            - 'after the load: no error at "$w.list[3]"'
            - 'after the load: no error at "$w.list[2][1]"'
            - 'after the load: no error at "$u.matrix[3]"'
            - 'after the load: no error at "$u.matrix[1][3]"'
```

```yaml case
name: a point entry's coords and xs are those of the point alone, by an index too, and an index that names nothing is an error on both
doenetML: |
    <setup><list type="point" name="g">(1,2) (3,4)</list><point name="w">(3,4)</point></setup>
    <p name="p">$g[2].coords $g[2].coords[1] $g[2].xs[2]|$w.coords $w.coords[1] $w.xs[2]</p>
    <p name="r">$g[2].coords[3] $g[2].coords[1][1] $g[2].xs[0]|$w.coords[3] $w.coords[1][1] $w.xs[0]</p>
expect:
    showsOf: [{ name: p, shows: "(3, 4) 3 4|(3, 4) 3 4" }, { name: r, shows: "⟦⟧ ⟦⟧ ⟦⟧|⟦⟧ ⟦⟧ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: '$g[2].coords[3]' }
        - { level: error, marks: '$g[2].coords[1][1]' }
        - { level: error, marks: '$g[2].xs[0]' }
        - { level: error, marks: '$w.coords[3]' }
        - { level: error, marks: '$w.coords[1][1]' }
        - { level: error, marks: '$w.xs[0]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a blank with a warning or nothing, not an error"
        fails:
            - "after the load: r shows"
            - 'after the load: no error at "$g[2].coords[3]"'
            - 'after the load: no error at "$g[2].coords[1][1]"'
            - 'after the load: no error at "$g[2].xs[0]"'
            - 'after the load: no error at "$w.coords[3]"'
            - 'after the load: no error at "$w.coords[1][1]"'
            - 'after the load: no error at "$w.xs[0]"'
            - 'after the load: unexpected warning doenet-w0100 at "$g[2].coords[1][1]"'
            - 'after the load: unexpected warning doenet-w0104 at "$g[2].xs[0]"'
            - 'after the load: unexpected warning doenet-w0100 at "$w.coords[1][1]"'
            - 'after the load: unexpected warning doenet-w0104 at "$w.xs[0]"'
```

```yaml case
name: a cumulativeSum's result has the vector, list, matrix, sizes and isNumeric of the math it is, by an index and in a repeat over the results, and follows what it is computed from
doenetML: |
    <mathInput name="a" prefill="1"/><cumulativeSum name="c" hide>$a 2</cumulativeSum>
    <p name="p">$c[2].vector|$c[2].list|$c[2].matrix[1][1]|$c[2].matrixSize $c[2].numRows $c[2].numColumns $c[2].numDimensions|$c[2].isNumeric</p><p name="q"><repeat for="$c" valueName="v">$v.isNumeric</repeat></p>
expect: { showsOf: [{ name: p, shows: "3|3|3|1, 1 1 1 1|true" }, { name: q, shows: "true, true" }] }
steps:
    - { do: typeMath, name: a, value: x, expect: { showsOf: [{ name: p, shows: "x + 2|x + 2|x + 2|1, 1 1 1 1|false" }, { name: q, shows: "false, false" }] } }
expectedFailures:
    cells:
        ref: "#4378, #2987"
        reason: "each is refused, and isNumeric is no property"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'unexpected error cells-path-too-deep at "$c[2].vector"'
            - 'unexpected error cells-path-too-deep at "$c[2].list"'
            - 'unexpected error cells-path-too-deep at "$c[2].matrix[1][1]"'
            - 'unexpected error cells-path-too-deep at "$c[2].matrixSize"'
            - 'unexpected error cells-path-too-deep at "$c[2].numRows"'
            - 'unexpected error cells-path-too-deep at "$c[2].numColumns"'
            - 'unexpected error cells-path-too-deep at "$c[2].numDimensions"'
            - 'unexpected error cells-path-too-deep at "$c[2].isNumeric"'
            - 'unexpected error doenet-e0106 at "$v.isNumeric"'
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): q shows"
```

### LISTS-2.4: a tag holding one component stands for it; holding several, it only holds them

**Rule.** A `<group>`, and each iteration of a repeat, pick of a selection and case shown, is a
wrapper of what it holds.

- **One component:** a tag made from the wrapper, an index or a property after it, and a bare
  reference where a value is read apply to that component (`<math extend="$g"/>`, `$g[2]`, `$g.x`,
  `<math>$g</math>`). Where content is shown (`<p>$g</p>`), a bare reference shows the wrapper's
  content again. "One component" ignores blank text, comments, a `<setup>`, what holds nothing
  (VALUES-1.7), and, beside another component, one in error, whose error is the only one reported
  (DIAGNOSTICS-2.4). It is decided at load, so a `<conditionalContent>` that could show something is
  a component also while it shows nothing.
- **Several:** reach a component by name (`$g.P`). An index or a property after the wrapper names
  nothing: an error, which says to name the component. What a bare reference gives where a value is
  read: REFERENCES-1.3. Among the items of a list, or of a tag that computes over
  one, it is one item (LISTS-2.5).
- **None:** the wrapper holds nothing, and acts as if nothing were written there (VALUES-1.7).
- **Its own settings** are its own either way: `$g.hide` is the group's.

A `<module>` that holds one component, apart from its `<moduleAttributes>`, passes a property or an
index to it the same way: `$M.selectedIndex`, where `M` holds a `<choiceInput>`, and `$M[2]`, where
it holds a `<point>`. An attribute the module declares comes first, so `$M.x` of a module that
declares an `x` is that attribute, and not the `x` of the point it holds (module.attributes). Of a
module that holds several components, a property neither it nor its attributes have names nothing:
an error, as for a group.

A `<conditionalContent>` or a selection that picks one stands for what it shows, a wrapper. Where
every branch holds one component, a property after it that some branch's component lacks is a
warning at load, at the reference, and a blank while that branch is shown. Where a branch holds
several components, a property after it names nothing, an error at the reference, decided at load;
so does a name some branch lacks (CHOICES-1.5). A branch whose one component is a reference in error
decides nothing: a tag made from the wrapper is what the other branches make it, and a blank while
that branch is shown.

**Examples.**

| Written                                                                                                                                                                  | Result                                                                                        |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------- |
| `<group name="g"><point>(1,2)</point></group><p>$g.x $g[2]</p>`                                                                                                          | shows `(1, 2) 1 2`                                                                            |
| `<group name="g"><point>(1,2)</point><point>(3,4)</point></group><p>$g.x</p>`                                                                                            | shows `(1, 2) (3, 4)` and an error box; an error at `$g.x` (today `w0193`, suggesting a name) |
| `<group name="g"><point name="P">(1,2)</point><point>(3,4)</point></group><p>$g.P.x</p>`                                                                                 | shows `(1, 2) (3, 4) 1`                                                                       |
| `<group name="g"/><p>\|$g\|</p>`                                                                                                                                         | shows `\|\|`                                                                                  |
| `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><text>a</text></else></conditionalContent><p>\|$cc.x\|</p>` | shows `[false] a \|＿\|`, with a warning at `$cc.x`. Check `b`: `[true] (1, 2) \|1\|`         |

**Exceptions.** A `<group>` made with `extend` or `copy` from anything but a wrapper is an error:
REFERENCES-2.2. A group holding a list, as an item of a list: LISTS-2.11. A `<group>` given to a
function: LISTS-1.7.

**Related.** LISTS-1.3, LISTS-2.3, PLACEMENT-1.2, VALUES-1.7, CHOICES-1.8.

**Status.** Known violations: #2674 (an index or property after a wrapper of several is a warning),
#2569 (a reference whose one item goes away keeps its value in a `<text>`, a `<math>`, an attribute
or `bindValueTo`, where a `<p>` and a reload show nothing), #4710 (the JavaScript core gives a group
of one its component's `fixed`), #4711 (it reads `$g.Fixed`), #4712 (it warns at an index through a
reference in error, and at a cycle), #5009 (a component in error, or that holds nothing, is counted
among what a group holds), #5234 (both cores: a warning, or nothing, where the diagnostic is an
error at the attribute), #5276 (the cells core: a property of a module holding one component is an
error; the JavaScript core: one of a module holding several isn't), #5286 (both cores: an index
after a module holding one component is a warning, or an error), #5355 (the cells core: a group
holding a list by reference is refused as a function's argument).

**Cases.**

```yaml case
name: a group of one stands for it
doenetML: <group name="g"><point>(1,2)</point></group><p>$g.x $g[2]</p>
expect: { shows: "(1, 2) 1 2" }
```

```yaml case
name: a property after a group of several is an error
doenetML: <group name="g"><point>(1,2)</point><point>(3,4)</point></group><p>$g.x</p>
expect:
    shows: (1, 2) (3, 4) ⟦w0193⟧
    diagnostics:
        - { level: error, marks: $g.x, code: doenet-w0193 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$g.x"'
            - 'after the load: unexpected warning doenet-w0193 at "$g.x"'
```

```yaml case
name: a name reaches a component of a group of several
doenetML: <group name="g"><point name="P">(1,2)</point><point>(3,4)</point></group><p>$g.P.x</p>
expect: { shows: "(1, 2) (3, 4) 1" }
```

```yaml case
name: an empty group shows nothing by reference
doenetML: <group name="g"/><p>|$g|</p>
expect: { shows: "||" }
```

```yaml case
principle: CHOICES-1.8
name: a property some branch lacks warns at load and is a blank there
doenetML: <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><text>a</text></else></conditionalContent><p>|$cc.x|</p>
expect:
    shows: "[false] a |＿|"
    diagnostics:
        - { level: warning, marks: $cc.x, code: doenet-w0192 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] (1, 2) |1|"
          diagnostics:
              - { level: warning, marks: $cc.x, code: doenet-w0192 }
```

```yaml case
name: a property after a conditional or a one-pick select whose branches hold several components is an error at the reference
doenetML: |
    <booleanInput name="b" />
    <conditionalContent name="cc">
        <case condition="$b"><text>dog</text> <math>x</math></case>
        <else><text>mouse</text> <math>z</math></else>
    </conditionalContent>
    <select name="s"><option><text>cat</text> <math>y</math></option></select>
    <p name="q">$cc.value|$s.value|</p>
expect:
    showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|" }]
    diagnostics:
        - { level: error, marks: $cc.value }
        - { level: error, marks: $s.value }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: q, shows: "⟦⟧|⟦⟧|" }]
          diagnostics:
              - { level: error, marks: $cc.value }
              - { level: error, marks: $s.value }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a property after a wrapper of several is warning w0191 and a blank"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$cc.value"'
            - 'after the load: no error at "$s.value"'
            - 'after the load: unexpected warning doenet-w0191 at "$cc.value"'
            - 'after the load: unexpected warning doenet-w0191 at "$s.value"'
            - "after step 1 (setBoolean): q shows"
            - 'after step 1 (setBoolean): no error at "$cc.value"'
            - 'after step 1 (setBoolean): no error at "$s.value"'
            - 'after step 1 (setBoolean): unexpected warning doenet-w0191 at "$cc.value"'
            - 'after step 1 (setBoolean): unexpected warning doenet-w0191 at "$s.value"'
```

```yaml case
name: a group holding one collection has its numItems and settings; another property names nothing
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><point name="P">($v,0)</point></repeat>
    <graph name="gp"><point>(1,2)</point><point>(3,4)</point></graph>
    <collect name="c" from="$gp" componentType="point"/>
    <sort name="so"><number>3</number><number>1</number><number>2</number></sort>
    <conditionalContent name="cc"><case condition="true"><point>(5,6)</point></case></conditionalContent>
    <group name="gr">$r</group>
    <group name="gc">$c</group>
    <group name="gs">$so</group>
    <group name="gcc">$cc</group>
    <group name="gw"><repeat for="1 2 3" valueName="v"><point>($v,0)</point></repeat></group>
    <p name="q">$gr.numItems $gc.numItems $gs.numItems $gw.numItems $gs[1] $gr.fixed|$gcc.numItems|$gr.x|$gr.P.x|</p>
expect:
    showsOf: [{ name: q, shows: "2 2 3 3 1 false|⟦⟧|⟦⟧|⟦⟧|" }]
    diagnostics:
        - { level: error, marks: $gcc.numItems }
        - { level: error, marks: $gr.x, code: doenet-w0200 }
        - { level: error, marks: $gr.P.x, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$gcc.numItems"'
            - 'after the load: no error at "$gr.x"'
            - 'after the load: no error at "$gr.P.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$gr.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$gr.P.x"'
            - 'after the load: unexpected warning doenet-w0104 at "$gcc.numItems"'
```

```yaml case
name: an index after a group holding only a reference to a group of several names nothing
doenetML: |
    <setup><group name="g"><math>7</math><math>8</math></group></setup>
    <group name="h">$g</group>
    <p>$h[1]</p>
expect:
    shows: "7 8 ⟦⟧"
    diagnostics:
        - { level: error, marks: "$h[1]", code: doenet-w0188 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$h[1]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[1]"'
```

```yaml case
name: an index after a group holding only a reference to a group of a reference, maths and a sequence names nothing
doenetML: |
    <math name="m7">7</math>
    <setup><group name="g">$m7 <math>8</math> <sequence length="2" /> <math>9</math></group></setup>
    <group name="h">$g</group>
    <p>$h[1] $h[2] $h[3] $h[4] $h[5] $h[6]</p>
expect:
    shows: "7 7 8 1, 2 9 ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$h[1]", code: doenet-w0188 }
        - { level: error, marks: "$h[2]", code: doenet-w0188 }
        - { level: error, marks: "$h[3]", code: doenet-w0188 }
        - { level: error, marks: "$h[4]", code: doenet-w0188 }
        - { level: error, marks: "$h[5]", code: doenet-w0188 }
        - { level: error, marks: "$h[6]", code: doenet-w0188 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning at each, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$h[1]"'
            - 'after the load: no error at "$h[2]"'
            - 'after the load: no error at "$h[3]"'
            - 'after the load: no error at "$h[4]"'
            - 'after the load: no error at "$h[5]"'
            - 'after the load: no error at "$h[6]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[1]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[2]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[3]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[4]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[5]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[6]"'
```

```yaml case
name: an index after a group holding only a reference to a group whose sequence's length follows an input names nothing, however long the sequence
doenetML: |
    <mathInput name="n" prefill="2" />
    <math name="m7">7</math>
    <setup><group name="g">$m7 <math>8</math> <sequence length="$n" /> <math>9</math></group></setup>
    <group name="h">$g</group>
    <p>$h[1] $h[2] $h[3] $h[4] $h[5] $h[6]</p>
expect:
    shows: "[2] 7 7 8 1, 2 9 ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$h[1]", code: doenet-w0188 }
        - { level: error, marks: "$h[2]", code: doenet-w0188 }
        - { level: error, marks: "$h[3]", code: doenet-w0188 }
        - { level: error, marks: "$h[4]", code: doenet-w0188 }
        - { level: error, marks: "$h[5]", code: doenet-w0188 }
        - { level: error, marks: "$h[6]", code: doenet-w0188 }
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          shows: "[3] 7 7 8 1, 2, 3 9 ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] 7 7 8 1 9 ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
expectedFailures:
    js:
        ref: "#2674, #3949"
        reason: "a warning at each, with no box; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
            - 'no error at "$h[1]"'
            - 'no error at "$h[2]"'
            - 'no error at "$h[3]"'
            - 'no error at "$h[4]"'
            - 'no error at "$h[5]"'
            - 'no error at "$h[6]"'
            - 'no info at "length=\"$n\""'
            - 'unexpected warning doenet-w0188 at "$h[1]"'
            - 'unexpected warning doenet-w0188 at "$h[2]"'
            - 'unexpected warning doenet-w0188 at "$h[3]"'
            - 'unexpected warning doenet-w0188 at "$h[4]"'
            - 'unexpected warning doenet-w0188 at "$h[5]"'
            - 'unexpected warning doenet-w0188 at "$h[6]"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: an index after a group holding only a reference to a group of maths made from references names nothing
doenetML: |
    <math name="a">3</math><math name="b">1</math>
    <setup><group name="g"><math>$a</math><math>$b</math><math>5</math></group></setup>
    <group name="h">$g</group>
    <p>$h[1] $h[2] $h[3]</p>
expect:
    shows: "3 1 3 1 5 ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$h[1]", code: doenet-w0188 }
        - { level: error, marks: "$h[2]", code: doenet-w0188 }
        - { level: error, marks: "$h[3]", code: doenet-w0188 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning at each, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$h[1]"'
            - 'after the load: no error at "$h[2]"'
            - 'after the load: no error at "$h[3]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[1]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[2]"'
            - 'after the load: unexpected warning doenet-w0188 at "$h[3]"'
```

```yaml case
principle: LISTS-2.3
name: a name after a group holding only a reference to a list reaches what is named inside the list
doenetML: |
    <list name="pl"><point name="P">(1,2)</point><point>(3,4)</point></list>
    <group name="g">$pl</group>
    <p name="q">$g.P</p>
expect:
    showsOf: [{ name: q, shows: "( 1, 2 )" }]
```

```yaml case
principle: DIAGNOSTICS-2.7
name: an index after a group made from a select whose options hold text and strings is an error
variants: [1, 2]
doenetML: |
    <setup><text name="animal1">fox</text><text name="verb1">jumps</text><text name="animal2">elephant</text><text name="verb2">trumpets</text></setup>
    <p>a: <select name="a"><option>The $animal1 $verb1.</option><option>The $animal2 $verb2.</option></select></p>
    <p>a1: <group extend="$a" name="a1"/></p>
    <p>|$a1[1]|$a1[2]|$a1[3]|$a1[4]|</p>
expect:
    shows: "a: The «x» «y». a1: The «x» «y». |⟦e0095⟧|⟦e0095⟧|⟦e0095⟧|⟦e0095⟧|"
    diagnostics:
        - { level: error, marks: "$a1[1]" }
        - { level: error, marks: "$a1[2]" }
        - { level: error, marks: "$a1[3]" }
        - { level: error, marks: "$a1[4]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning w0188 and a blank"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "$a1[1]"'
            - 'after the load (variant 1): no error at "$a1[2]"'
            - 'after the load (variant 1): no error at "$a1[3]"'
            - 'after the load (variant 1): no error at "$a1[4]"'
            - 'after the load (variant 1): unexpected warning doenet-w0188 at "$a1[1]"'
            - 'after the load (variant 1): unexpected warning doenet-w0188 at "$a1[2]"'
            - 'after the load (variant 1): unexpected warning doenet-w0188 at "$a1[3]"'
            - 'after the load (variant 1): unexpected warning doenet-w0188 at "$a1[4]"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "$a1[1]"'
            - 'after the load (variant 2): no error at "$a1[2]"'
            - 'after the load (variant 2): no error at "$a1[3]"'
            - 'after the load (variant 2): no error at "$a1[4]"'
            - 'after the load (variant 2): unexpected warning doenet-w0188 at "$a1[1]"'
            - 'after the load (variant 2): unexpected warning doenet-w0188 at "$a1[2]"'
            - 'after the load (variant 2): unexpected warning doenet-w0188 at "$a1[3]"'
            - 'after the load (variant 2): unexpected warning doenet-w0188 at "$a1[4]"'
```

```yaml case
name: an index after a group holding one number is an index into the number, an error reported once
principle: NAMES-1.3
doenetML: |
    <setup><group name="g"><math>5</math></group></setup>
    <p name="p1">$g[2]</p>
expect:
    showsOf:
        - { name: p1, shows: '⟦⟧' }
    diagnostics:
        - { level: error, marks: '$g[2]' }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning or silent, and a blank, not an error"
        fails:
            - "after the load: p1 shows"
            - 'after the load: no error at "$g[2]"'
            - 'after the load: unexpected warning doenet-w0100 at "$g[2]"'
```

```yaml case
principle: [DIAGNOSTICS-2.7, PLACEMENT-1.1, INHERITANCE-2.4]
name: a hidden child of a group shown with commas isn't drawn, by reference too; an index after the group is an error, and in a math it is its content
doenetML: <p><group name="l" asList><number hide>1</number><number>2</number></group></p><p>$l</p><p>$l[1] $l[2]</p><p><math>$l</math></p>
expect:
    shows: "2 2 ⟦⟧ ⟦⟧ 1 2"
    diagnostics:
        - { level: warning, marks: asList }
        - { level: error, marks: "$l[1]", code: doenet-w0188 }
        - { level: error, marks: "$l[2]", code: doenet-w0188 }
expectedFailures:
    js:
        ref: "#2674, #2747, #2845"
        reason: "an index into the group is a warning with no box, asList makes it a list in a math, and asList is read with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList"'
            - 'after the load: no error at "$l[1]"'
            - 'after the load: no error at "$l[2]"'
            - 'after the load: unexpected warning doenet-w0188 at "$l[1]"'
            - 'after the load: unexpected warning doenet-w0188 at "$l[2]"'
```

```yaml case
principle: CHOICES-1.8
name: "a property some branch's component lacks is a warning at load and a blank while that branch shows, and one every branch has is silent, both ways and through a reload, bare, on a tag, in a math, in an attribute and in a bindValueTo"
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math name="m">(5,6)</math></case><else><text>hi</text></else></conditionalContent>
    <p name="p">[$cc.x] [$cc.value] [$cc.latex]</p>
expect:
    showsOf: [{ name: p, shows: "[＿] [hi] [＿]" }]
    diagnostics:
        - { level: warning, marks: $cc.x, quotes: [$cc.x] }
        - { level: warning, marks: $cc.latex, quotes: [$cc.latex] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: '[5] [(5, 6)] [\left( 5, 6 \right)]' }]
          diagnostics:
              - { level: warning, marks: $cc.x, quotes: [$cc.x] }
              - { level: warning, marks: $cc.latex, quotes: [$cc.latex] }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf: [{ name: p, shows: "[＿] [hi] [＿]" }]
          diagnostics:
              - { level: warning, marks: $cc.x, quotes: [$cc.x] }
              - { level: warning, marks: $cc.latex, quotes: [$cc.latex] }
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "[＿] [hi] [＿]" }]
          diagnostics:
              - { level: warning, marks: $cc.x, quotes: [$cc.x] }
              - { level: warning, marks: $cc.latex, quotes: [$cc.latex] }
    - do: load
      doenetML: |
          <booleanInput name="b"/>
          <conditionalContent name="cc"><case condition="$b"><math>(5,6)</math></case><else><text>hi</text></else></conditionalContent>
          <p name="p">[<math extend="$cc.x"/>]</p>
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: warning, marks: $cc.x }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: "[5]" }]
          diagnostics:
              - { level: warning, marks: $cc.x }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: warning, marks: $cc.x }
    - do: load
      doenetML: |
          <booleanInput name="b"/>
          <conditionalContent name="cc"><case condition="$b"><math>(5,6)</math></case><else><text>hi</text></else></conditionalContent>
          <math name="m">$cc.x+1</math><point name="Q" x="$cc.x" y="3"/><mathInput name="mi" bindValueTo="$cc.x"/>
          <p name="p">$Q</p>
      expect:
          showsOf: [{ name: m, shows: "＿ + 1" }, { name: p, shows: "(＿, 3)" }]
          diagnostics:
              - { level: warning, marks: $cc.x }
              - { level: warning, marks: $cc.x }
              - { level: warning, marks: $cc.x }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: m, shows: "5 + 1" }, { name: p, shows: "(5, 3)" }]
          diagnostics:
              - { level: warning, marks: $cc.x }
              - { level: warning, marks: $cc.x }
              - { level: warning, marks: $cc.x }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf: [{ name: m, shows: "＿ + 1" }, { name: p, shows: "(＿, 3)" }]
          diagnostics:
              - { level: warning, marks: $cc.x }
              - { level: warning, marks: $cc.x }
              - { level: warning, marks: $cc.x }
expectedFailures:
    js:
        ref: "#3886"
        reason: "a warning about a reference written in extend is marked at the tag"
        fails:
            - 'after step 4 (load): no warning at "$cc.x"'
            - 'after step 4 (load): unexpected warning doenet-w0192 at "<math extend=\"$cc.x\"/>"'
            - 'after step 5 (setBoolean): no warning at "$cc.x"'
            - 'after step 5 (setBoolean): unexpected warning doenet-w0192 at "<math extend=\"$cc.x\"/>"'
            - 'after step 6 (setBoolean): no warning at "$cc.x"'
            - 'after step 6 (setBoolean): unexpected warning doenet-w0192 at "<math extend=\"$cc.x\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: "a property every branch's component has is silent after a conditional and a one-pick select, and one no branch's component has is an error"
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc"><case condition="$b"><math>x</math></case><else><math>(1,2)</math></else></conditionalContent>
    <select name="s"><option><point>(1,2)</point></option><option><vector>(1,4)</vector></option></select>
    <p name="p">[$cc.value] [$cc.x] [$s.x]</p>
    <p name="q">[$cc.nothing]</p>
expect:
    showsOf: [{ name: p, shows: "[(1, 2)] [1] [1]" }, { name: q, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: $cc.nothing }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a property no branch's component has is a warning (w0104), a blank with no box"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "$cc.nothing"'
            - 'after the load: unexpected warning doenet-w0104 at "$cc.nothing"'
```

```yaml case
name: "a property after a one-pick select an option's component lacks is a warning, and after an index into the pick the every-option error, in every variant"
variants: [1, 2]
doenetML: |
    <select name="s"><option><math>x</math></option><option><text>hi</text></option></select>
    <p name="p">[$s.x] [$s[1].x]</p>
expect:
    diagnostics:
        - { level: warning, marks: $s.x }
        - { level: error, marks: "$s[1].x" }
```

```yaml case
name: "a property after a conditional a branch of which holds several is an error at load, whatever is shown, with no case shown too, and through a reload; its own hide is its own"
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent name="cc1"><case condition="$b"><math>x</math> <text>hi</text></case><else><math>y</math> <boolean>true</boolean></else></conditionalContent>
    <math name="m">z</math><text name="t">a</text>
    <select name="s" numToSelect="2"><option>$m</option><option>$t</option></select>
    <p name="p">[$cc1.x]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: $cc1.x }
steps:
    - do: load
      doenetML: |
          <booleanInput name="b"/>
          <conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point><point>(5,6)</point></else></conditionalContent>
          <p name="p">[$cc.x] [$cc[2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: $cc.x, quotes: [$cc.x, $cc.P.x, "<else>"] }
              - { level: error, marks: "$cc[2]", quotes: ["$cc[2]", "<else>"] }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: $cc.x, quotes: [$cc.x, $cc.P.x, "<else>"] }
              - { level: error, marks: "$cc[2]", quotes: ["$cc[2]", "<else>"] }
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: $cc.x, quotes: [$cc.x, $cc.P.x, "<else>"] }
              - { level: error, marks: "$cc[2]", quotes: ["$cc[2]", "<else>"] }
    - do: load
      doenetML: |
          <booleanInput name="b"/>
          <conditionalContent name="cc"><case condition="$b"><point>(1,2)</point><point>(3,4)</point></case></conditionalContent>
          <p name="p">[$cc.x] [$cc.hide]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [false]" }]
          diagnostics:
              - { level: error, marks: $cc.x }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [false]" }]
          diagnostics:
              - { level: error, marks: $cc.x }
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [false]" }]
          diagnostics:
              - { level: error, marks: $cc.x }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a property after a branch holding several is a warning (w0191), the value while a branch of one shows and a blank otherwise, with an info (w0193) while several show"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$cc1.x"'
            - 'after the load: unexpected warning doenet-w0191 at "$cc1.x"'
            - 'after step 1 (load): p shows'
            - 'after step 1 (load): no error at "$cc.x" quoting ["$cc.x","$cc.P.x","<else>"]'
            - 'after step 1 (load): unexpected warning doenet-w0191 at "$cc.x"'
            - 'after step 1 (load): unexpected info doenet-w0193 at "$cc.x"'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 2 (setBoolean): no error at "$cc.x" quoting ["$cc.x","$cc.P.x","<else>"]'
            - 'after step 2 (setBoolean): unexpected warning doenet-w0191 at "$cc.x"'
            - 'after step 3 (reload): p shows'
            - 'after step 3 (reload): no error at "$cc.x" quoting ["$cc.x","$cc.P.x","<else>"]'
            - 'after step 3 (reload): unexpected warning doenet-w0191 at "$cc.x"'
            - 'after step 4 (load): p shows'
            - 'after step 4 (load): no error at "$cc.x"'
            - 'after step 4 (load): unexpected warning doenet-w0191 at "$cc.x"'
            - 'after step 5 (setBoolean): p shows'
            - 'after step 5 (setBoolean): no error at "$cc.x"'
            - 'after step 5 (setBoolean): unexpected warning doenet-w0191 at "$cc.x"'
            - 'after step 6 (reload): p shows'
            - 'after step 6 (reload): no error at "$cc.x"'
            - 'after step 6 (reload): unexpected warning doenet-w0191 at "$cc.x"'
```

```yaml case
name: "a property or an index after a pick of a select of several whose options hold several is an error at load, in a text and a math too; after picks of one it passes into the pick"
doenetML: |
    <select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(3,4)</point><point>(5,6)</point></option><option>hi <math>4</math></option></select>
    <p name="p">[$s[1][2]] [$s[1].x] [$s.x]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }]
    diagnostics:
        - { level: error, marks: "$s[1][2]", quotes: ["$s[1][2]", "$s[1].P[2]", "options 2 and 3"] }
        - { level: error, marks: "$s[1].x", quotes: ["$s[1].x", "$s[1].P.x", "options 2 and 3"] }
        - { level: error, marks: $s.x }
steps:
    - do: load
      doenetML: |
          <select name="s" numToSelect="2"><option><point>(3,4)</point><point>(5,6)</point></option><option><point>(3,4)</point><point>(5,6)</point></option></select>
          <select name="t" numToSelect="2"><option><point>(3,4)</point></option><option><point>(5,6)</point></option></select>
          <p name="p">[$s[1].x] [$t[1]] [$t[1][2]] [$t[1].x]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [(«x», «y»)] [«y»] [«x»]" }]
          diagnostics:
              - { level: error, marks: "$s[1].x", quotes: ["$s[1].x", "$s[1].P.x", "options 1 and 2"] }
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [(«x», «y»)] [«y»] [«x»]" }]
          diagnostics:
              - { level: error, marks: "$s[1].x", quotes: ["$s[1].x", "$s[1].P.x", "options 1 and 2"] }
    - do: load
      doenetML: |
          <select name="s" numToSelect="2"><option><point>(1,2)</point><point>(3,4)</point></option><option><point>(5,6)</point><point>(7,8)</point></option></select>
          <text name="t">$s[1].x</text><math name="m">$s[2].x+1</math>
      expect:
          showsOf: [{ name: t, shows: "＿" }, { name: m, shows: "＿ + 1" }]
          diagnostics:
              - { level: error, marks: "$s[1].x" }
              - { level: error, marks: "$s[2].x" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a property or an index after a pick of several is a warning (w0191), with an info (w0188, w0193) while such a pick shows, and a property after the select a warning (w0200)"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$s[1][2]" quoting ["$s[1][2]","$s[1].P[2]","options 2 and 3"]'
            - 'after the load: no error at "$s[1].x" quoting ["$s[1].x","$s[1].P.x","options 2 and 3"]'
            - 'after the load: no error at "$s.x"'
            - 'after the load: unexpected warning doenet-w0191 at "$s[1][2]"'
            - 'after the load: unexpected warning doenet-w0191 at "$s[1].x"'
            - 'after the load: unexpected warning doenet-w0200 at "$s.x"'
            - 'after the load: unexpected info doenet-w0188 at "$s[1][2]"'
            - 'after the load: unexpected info doenet-w0193 at "$s[1].x"'
            - 'after step 1 (load): p shows'
            - 'after step 1 (load): no error at "$s[1].x" quoting ["$s[1].x","$s[1].P.x","options 1 and 2"]'
            - 'after step 1 (load): unexpected warning doenet-w0191 at "$s[1].x"'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): no error at "$s[1].x" quoting ["$s[1].x","$s[1].P.x","options 1 and 2"]'
            - 'after step 2 (reload): unexpected warning doenet-w0191 at "$s[1].x"'
            - 'after step 3 (load): no error at "$s[1].x"'
            - 'after step 3 (load): no error at "$s[2].x"'
            - 'after step 3 (load): unexpected warning doenet-w0191 at "$s[1].x"'
            - 'after step 3 (load): unexpected warning doenet-w0191 at "$s[2].x"'
```

```yaml case
name: "a property after a group of several is an error that says which child to name, or to write a reference as a tag with a name; a group of one passes it, and the group's own settings are its own, through a reload"
doenetML: |
    <group name="g"><point name="A">(1,2)</point><point>(3,4)</point></group>
    <group name="h"><point>(5,6)</point></group>
    <group name="k">Point: <point>(7,8)</point></group>
    <p name="p">[$g.x] [$k.x]</p><p name="p2">[$g.hide] [$g.A.x]</p><p name="p3">[$h.x]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }, { name: p2, shows: "[false] [1]" }, { name: p3, shows: "[5]" }]
    diagnostics:
        - { level: error, marks: $g.x, quotes: [$g.x, $g.A.x, "<group>", "2 components"] }
        - { level: error, marks: $k.x, quotes: [$k.x, $k.P.x, "<group>", "2 components"] }
steps:
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }, { name: p2, shows: "[false] [1]" }, { name: p3, shows: "[5]" }]
          diagnostics:
              - { level: error, marks: $g.x, quotes: [$g.x, $g.A.x] }
              - { level: error, marks: $k.x, quotes: [$k.x, $k.P.x] }
    - do: load
      doenetML: |
          <group name="g"><point name="A">(1,2)</point><point>(3,4)</point></group>
          <math name="m" extend="$g.x"/>
      expect:
          shows: "(1, 2) (3, 4) ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $g.x, quotes: [$g.x, $g.A.x, "<group>", "2 components"] }
    - do: reload
      expect:
          shows: "(1, 2) (3, 4) ＿ ⟦⟧"
          diagnostics:
              - { level: error, marks: $g.x, quotes: [$g.x, $g.A.x] }
    - do: load
      doenetML: |
          <text name="T">hi</text><point name="Q">(1,2)</point>
          <group name="g">$T$Q</group><group name="g2">$T<point extend="$Q" name="P"/></group>
          <group name="g3">$Q<point>(3,4)</point></group>
          <p name="p">[$g.x] [$g2.P.x] [$g3.x]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [1] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: $g.x, quotes: [$g.x, '<point extend="$Q" name="P"/>', $g.P.x, "<group>", "2 components"] }
              - { level: error, marks: $g3.x, quotes: [$g3.x, $g3.P.x, "<group>", "2 components"] }
    - do: load
      doenetML: |
          <group name="g0"><point>(1,2)</point><point>(3,4)</point></group>
          <group name="g1">$g0</group>
          <group name="g2"><group><point>(1,2)</point><point>(3,4)</point></group></group>
          <group name="g3"><list type="math">1 2</list></group>
          <p name="p">[$g1.x] [$g2.x] [$g3.value]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: $g1.x }
              - { level: error, marks: $g2.x }
              - { level: error, marks: $g3.value }
expectedFailures:
    js:
        ref: "#2674, #3886"
        reason: "a warning (w0193), a blank with no box, marked at the tag for the math made from it"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g.x" quoting ["$g.x","$g.A.x","<group>","2 components"]'
            - 'after the load: no error at "$k.x" quoting ["$k.x","$k.P.x","<group>","2 components"]'
            - 'after the load: unexpected warning doenet-w0193 at "$g.x"'
            - 'after the load: unexpected warning doenet-w0193 at "$k.x"'
            - 'after step 1 (reload): p shows'
            - 'after step 1 (reload): no error at "$g.x" quoting ["$g.x","$g.A.x"]'
            - 'after step 1 (reload): no error at "$k.x" quoting ["$k.x","$k.P.x"]'
            - 'after step 1 (reload): unexpected warning doenet-w0193 at "$g.x"'
            - 'after step 1 (reload): unexpected warning doenet-w0193 at "$k.x"'
            - 'after step 2 (load): shows'
            - 'after step 2 (load): no error at "$g.x" quoting ["$g.x","$g.A.x","<group>","2 components"]'
            - 'after step 2 (load): unexpected warning doenet-w0193 at "<math name=\"m\" extend=\"$g.x\"/>"'
            - 'after step 3 (reload): shows'
            - 'after step 3 (reload): no error at "$g.x" quoting ["$g.x","$g.A.x"]'
            - 'after step 3 (reload): unexpected warning doenet-w0193 at "<math name=\"m\" extend=\"$g.x\"/>"'
            - 'after step 4 (load): p shows'
            - 'after step 4 (load): no error at "$g.x" quoting ["$g.x","<point extend=\"$Q\" name=\"P\"/>","$g.P.x","<group>","2 components"]'
            - 'after step 4 (load): no error at "$g3.x" quoting ["$g3.x","$g3.P.x","<group>","2 components"]'
            - 'after step 4 (load): unexpected warning doenet-w0193 at "$g.x"'
            - 'after step 4 (load): unexpected warning doenet-w0193 at "$g3.x"'
            - 'after step 5 (load): p shows'
            - 'after step 5 (load): no error at "$g1.x"'
            - 'after step 5 (load): no error at "$g2.x"'
            - 'after step 5 (load): no error at "$g3.value"'
            - 'after step 5 (load): unexpected warning doenet-w0200 at "$g3.value"'
            - 'after step 5 (load): unexpected warning doenet-w0193 at "$g1.x"'
            - 'after step 5 (load): unexpected warning doenet-w0193 at "$g2.x"'
```

```yaml case
name: "a property after a group of several in a math, an attribute and a bindValueTo is an error, the math and the point made without it"
doenetML: |
    <group name="g"><point>(1,2)</point><point>(3,4)</point></group>
    <math name="m">$g.x+1</math><point name="Q" x="$g.x" y="3"/><mathInput name="mi" bindValueTo="$g.x"/>
    <p name="p">$Q</p>
expect:
    showsOf: [{ name: m, shows: "＿ + 1" }, { name: p, shows: "(＿, 3)" }]
    diagnostics:
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
expectedFailures:
    js:
        ref: "#2674"
        reason: "each is a warning (w0193)"
        fails:
            - 'after the load: no error at "$g.x"'
            - 'after the load: unexpected warning doenet-w0193 at "$g.x"'
```

```yaml case
principle: LISTS-2.3
name: "a property after an iteration of several is an error that says to name the child, through an extend of the iteration too, and one after the repeat is an error; an iteration's hide is its own"
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><point>($v,1)</point><point>($v,2)</point></repeat>
    <repeat name="r1" for="1 2" valueName="v"><point>($v,1)</point></repeat>
    <p name="p">[$r[1].x] [$r.x] [$r1.x]</p><p name="p2">[$r[1].hide] [$r1[1].x]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }, { name: p2, shows: "[false] [1]" }]
    diagnostics:
        - { level: error, marks: "$r[1].x", quotes: ["$r[1].x", "$r[1].P.x", "<repeat>", "2 components"] }
        - { level: error, marks: $r.x }
        - { level: error, marks: $r1.x }
steps:
    - do: load
      doenetML: |
          <repeat name="r" for="1 2" valueName="v"><point>($v,1)</point><point>($v,2)</point></repeat>
          <group name="e" extend="$r[1]"/>
          <p name="p">[$e.x]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: $e.x }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning (w0193, w0200), a blank with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$r[1].x" quoting ["$r[1].x","$r[1].P.x","<repeat>","2 components"]'
            - 'after the load: no error at "$r.x"'
            - 'after the load: no error at "$r1.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$r1.x"'
            - 'after the load: unexpected warning doenet-w0193 at "$r[1].x"'
            - 'after step 1 (load): p shows'
            - 'after step 1 (load): no error at "$e.x"'
            - 'after step 1 (load): unexpected warning doenet-w0193 at "$e.x"'
```

```yaml case
principle: [LISTS-2.4, NAMES-1.1]
name: "a group of several keeps its own fixed, disabled and fixLocation, following its attributes; a group of one has its own too, not its component's; a property in another letter case names nothing"
doenetML: |
    <booleanInput name="bi"/><group name="g" fixed="$bi"><point name="A">(1,2)</point><point>(3,4)</point></group>
    <group name="h" disabled><point fixed>(5,6)</point></group>
    <p name="p">[$g.fixed] [$g.disabled] [$g.fixLocation]</p><p name="p2">[$h.fixed] [$h.disabled]</p>
    <boolean name="b" extend="$g.fixed"/>
    <p name="q">[$g.Fixed]</p>
expect:
    showsOf: [{ name: p, shows: "[false] [false] [false]" }, { name: p2, shows: "[false] [true]" }, { name: b, shows: "false" }, { name: q, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: $g.Fixed }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          showsOf: [{ name: p, shows: "[true] [false] [false]" }, { name: p2, shows: "[false] [true]" }, { name: b, shows: "true" }, { name: q, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: $g.Fixed }
expectedFailures:
    js:
        ref: "#4710, #4711"
        reason: "a group of one gives its point's fixed as its own, and $g.Fixed is read as the group's fixed"
        fails:
            - 'after the load: p2 shows'
            - 'after the load: q shows'
            - 'after the load: no error at "$g.Fixed"'
            - 'after step 1 (setBoolean): p2 shows'
            - 'after step 1 (setBoolean): q shows'
            - 'after step 1 (setBoolean): no error at "$g.Fixed"'
```

```yaml case
name: "a property after a group of several in a case is an error at load, before the case shows"
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent><case condition="$b"><group name="g"><point>(1,2)</point><point>(3,4)</point></group></case></conditionalContent>
    <p name="p">$g.x</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: $g.x }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: "⟦⟧" }]
          diagnostics:
              - { level: error, marks: $g.x }
expectedFailures:
    js:
        ref: "#2674"
        reason: "nothing before the case shows, then a warning (w0193) and a blank"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g.x"'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 1 (setBoolean): no error at "$g.x"'
            - 'after step 1 (setBoolean): unexpected warning doenet-w0193 at "$g.x"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: "an index after a group, an iteration, a pick or a case holding several is an error that says which child to name, a setup aside"
doenetML: |
    <group name="g"><math>a</math><math>b</math></group><p name="p">[$g[2]]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: "$g[2]", quotes: ["$g[2]", "$g.x", "<group>", "2 components"] }
steps:
    - do: load
      doenetML: <group name="g"><math>a</math><math name="m">b</math></group><p name="p">[$g[2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[2]", quotes: ["$g[2]", "$g.m", "<group>", "2 components"] }
    - do: load
      doenetML: <repeatForSequence name="r" length="2" valueName="v"><math>$v</math><math>2$v</math></repeatForSequence><p name="p">[$r[2][2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$r[2][2]", quotes: ["$r[2][2]", "$r[2].x", "<repeatForSequence>", "2 components"] }
    - do: load
      doenetML: <repeat name="r" for="1 2" valueName="v"><math>$v</math><math name="w">2$v</math></repeat><p name="p">[$r[1][2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$r[1][2]", quotes: ["$r[1][2]", "$r[1].w", "<repeat>", "2 components"] }
    - do: load
      doenetML: <select name="s"><option><math>a</math><math>b</math></option></select><p name="p">[$s[2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$s[2]", quotes: ["$s[2]"] }
    - do: load
      doenetML: <conditionalContent name="cc"><case condition="true"><math>a</math><math>b</math></case></conditionalContent><p name="p">[$cc[2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$cc[2]", quotes: ["$cc[2]"] }
    - do: load
      doenetML: <select name="s"><option><math>a</math><math name="m">b</math></option></select><p name="p">$s[1] $s[2] $s[3]</p>
      expect:
          showsOf: [{ name: p, shows: "⟦⟧ ⟦⟧ ⟦⟧" }]
          diagnostics:
              - { level: error, marks: "$s[1]", quotes: ["$s[1]", "option 1"] }
              - { level: error, marks: "$s[2]", quotes: ["$s[2]", "option 1"] }
              - { level: error, marks: "$s[3]", quotes: ["$s[3]", "option 1"] }
    - do: load
      doenetML: <group name="g"><math>a</math><math name="m">b</math></group><p name="p">$g[1] $g[2] $g[3]</p>
      expect:
          showsOf: [{ name: p, shows: "⟦⟧ ⟦⟧ ⟦⟧" }]
          diagnostics:
              - { level: error, marks: "$g[1]", quotes: ["$g[1]", "$g.x", "<group>", "2 components"] }
              - { level: error, marks: "$g[2]", quotes: ["$g[2]", "$g.m", "<group>", "2 components"] }
              - { level: error, marks: "$g[3]", quotes: ["$g[3]", "<group>", "2 components"] }
    - do: load
      doenetML: <group name="g"><setup><math name="s1">1</math></setup><math name="a">a</math><math>b</math></group><p name="p">[$g[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[1]", quotes: ["$g[1]", "$g.a", "<group>", "2 components"] }
    - do: load
      doenetML: |
          <list name="nl" type="number">4 5 6</list><group name="g">Value: $nl</group><group name="h"><math>1</math><math>2</math><math>3</math></group><p name="p">[$g[1]] [$h[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[1]", quotes: ["$g[1]", "2 components"] }
              - { level: error, marks: "$h[1]", quotes: ["$h[1]", "3 components"] }
    - do: load
      doenetML: |
          <repeat name="r" for="1 2" valueName="v"><repeat for="7 8" valueName="w"><math>$w</math></repeat></repeat>
          <group name="g" extend="$r[1]"><text>more</text></group>
          <p name="p">[$g[3]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[3]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning (w0188), a blank with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g[2]" quoting ["$g[2]","$g.x","<group>","2 components"]'
            - 'after the load: unexpected warning doenet-w0188 at "$g[2]"'
            - 'after step 1 (load): p shows'
            - 'after step 1 (load): no error at "$g[2]" quoting ["$g[2]","$g.m","<group>","2 components"]'
            - 'after step 1 (load): unexpected warning doenet-w0188 at "$g[2]"'
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): no error at "$r[2][2]" quoting ["$r[2][2]","$r[2].x","<repeatForSequence>","2 components"]'
            - 'after step 2 (load): unexpected warning doenet-w0188 at "$r[2][2]"'
            - 'after step 3 (load): p shows'
            - 'after step 3 (load): no error at "$r[1][2]" quoting ["$r[1][2]","$r[1].w","<repeat>","2 components"]'
            - 'after step 3 (load): unexpected warning doenet-w0188 at "$r[1][2]"'
            - 'after step 7 (load): p shows'
            - 'after step 7 (load): no error at "$g[1]" quoting ["$g[1]","$g.x","<group>","2 components"]'
            - 'after step 7 (load): no error at "$g[2]" quoting ["$g[2]","$g.m","<group>","2 components"]'
            - 'after step 7 (load): no error at "$g[3]" quoting ["$g[3]","<group>","2 components"]'
            - 'after step 7 (load): unexpected warning doenet-w0188 at "$g[1]"'
            - 'after step 7 (load): unexpected warning doenet-w0188 at "$g[2]"'
            - 'after step 7 (load): unexpected warning doenet-w0188 at "$g[3]"'
            - 'after step 8 (load): p shows'
            - 'after step 8 (load): no error at "$g[1]" quoting ["$g[1]","$g.a","<group>","2 components"]'
            - 'after step 8 (load): unexpected warning doenet-w0188 at "$g[1]"'
            - 'after step 9 (load): p shows'
            - 'after step 9 (load): no error at "$g[1]" quoting ["$g[1]","2 components"]'
            - 'after step 9 (load): no error at "$h[1]" quoting ["$h[1]","3 components"]'
            - 'after step 9 (load): unexpected warning doenet-w0188 at "$g[1]"'
            - 'after step 9 (load): unexpected warning doenet-w0188 at "$h[1]"'
            - 'after step 10 (load): p shows'
            - 'after step 10 (load): no error at "$g[3]"'
            - 'after step 10 (load): unexpected warning doenet-w0188 at "$g[3]"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: "an index after every form of a group of several is an error, whatever the index: an extend, a copy, picks, an extend of an iteration, a collected group, a group in an iteration, one reached by name, past an iteration's content"
doenetML: |
    <group name="g"><math>a</math><math>b</math></group><group name="g2" extend="$g"/><group name="g3" copy="$g"/><p name="p">[$g2[2]] [$g3[1]]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
    diagnostics:
        - { level: error, marks: "$g2[2]" }
        - { level: error, marks: "$g3[1]" }
steps:
    - do: load
      doenetML: <select name="s" numToSelect="2"><option><math>a</math><math>b</math></option><option><math>c</math><math>d</math></option></select><p name="p">[$s[1][2]] [$s[2][1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$s[1][2]" }
              - { level: error, marks: "$s[2][1]" }
    - do: load
      doenetML: <repeat name="r" for="1 2" valueName="v"><math>$v</math><math>2$v</math></repeat><group name="gi" extend="$r[1]"/><p name="p">[$gi[2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$gi[2]" }
    - do: load
      doenetML: <section name="sec"><group><math>a</math><math>b</math></group></section><collect name="c" componentType="group" from="$sec"/><p name="p">[$c[1][2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$c[1][2]" }
    - do: load
      doenetML: <repeat name="r" for="1 2" valueName="v"><group><math>$v</math><math>2$v</math></group></repeat><section name="a"><group name="g"><math>x</math><math>y</math></group></section><p name="p">[$r[1][1][2]] [$a.g[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$r[1][1][2]" }
              - { level: error, marks: "$a.g[1]" }
    - do: load
      doenetML: <conditionalContent name="cc"><case condition="false"><math>a</math></case><else><math>b</math><math>c</math></else></conditionalContent><conditionalContent name="cc2" condition="true"><math>d</math><math>e</math></conditionalContent><p name="p">[$cc[2]] [$cc2[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$cc[2]" }
              - { level: error, marks: "$cc2[1]" }
    - do: load
      doenetML: |
          <number name="i">3</number>
          <group name="g1"><math>(4,5,6)</math><number>9</number></group>
          <group name="g2"><number>9</number><math>(4,5,6)</math></group>
          <group name="g3"><math>(4,5,6)</math><math>(7,8)</math></group>
          <group name="g4"><point>(4,5)</point><point>(7,8)</point></group>
          <p name="p">[$g1[1]] [$g1[2]] [$g1[3]] [$g1[$i]] [$g2[1]] [$g2[2]] [$g2[3]] [$g2[$i]] [$g3[1]] [$g3[2]] [$g3[3]] [$g3[$i]] [$g4[1]] [$g4[2]] [$g4[3]] [$g4[$i]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g1[1]" }
              - { level: error, marks: "$g1[2]" }
              - { level: error, marks: "$g1[3]" }
              - { level: error, marks: "$g1[$i]" }
              - { level: error, marks: "$g2[1]" }
              - { level: error, marks: "$g2[2]" }
              - { level: error, marks: "$g2[3]" }
              - { level: error, marks: "$g2[$i]" }
              - { level: error, marks: "$g3[1]" }
              - { level: error, marks: "$g3[2]" }
              - { level: error, marks: "$g3[3]" }
              - { level: error, marks: "$g3[$i]" }
              - { level: error, marks: "$g4[1]" }
              - { level: error, marks: "$g4[2]" }
              - { level: error, marks: "$g4[3]" }
              - { level: error, marks: "$g4[$i]" }
    - do: load
      doenetML: |
          <repeat name="r" for="a b" valueName="v"><text>$v</text><text>!</text></repeat>
          <repeat name="r2" extend="$r" />
          <p name="p">[$r[1][3]] [$r2[1][3]] [$r[1][3].v]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$r[1][3]", quotes: ["$r[1][3]", "2 components"] }
              - { level: error, marks: "$r2[1][3]", quotes: ["$r2[1][3]", "2 components"] }
              - { level: error, marks: "$r[1][3].v", quotes: ["$r[1][3]", "2 components"] }
    - do: load
      doenetML: |
          <repeat name="r" for="a b" valueName="v"><text>$v</text><text>!</text></repeat>
          <group name="g" extend="$r[1]" />
          <p name="p">[$g[3]] [$g[3].v]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[3]", quotes: ["$g[3]", "2 components"] }
              - { level: error, marks: "$g[3].v", quotes: ["$g[3]", "2 components"] }
    - do: load
      doenetML: <number name="i">2</number><group name="g"><math>a</math><math>b</math></group><p name="p">[$g[$i]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[$i]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning (w0188 or w0191), a blank with no box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g2[2]"'
            - 'after the load: no error at "$g3[1]"'
            - 'after the load: unexpected warning doenet-w0188 at "$g2[2]"'
            - 'after the load: unexpected warning doenet-w0188 at "$g3[1]"'
            - 'after step 1 (load): p shows'
            - 'after step 1 (load): no error at "$s[1][2]"'
            - 'after step 1 (load): no error at "$s[2][1]"'
            - 'after step 1 (load): unexpected warning doenet-w0191 at "$s[1][2]"'
            - 'after step 1 (load): unexpected warning doenet-w0191 at "$s[2][1]"'
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): no error at "$gi[2]"'
            - 'after step 2 (load): unexpected warning doenet-w0188 at "$gi[2]"'
            - 'after step 3 (load): p shows'
            - 'after step 3 (load): no error at "$c[1][2]"'
            - 'after step 3 (load): unexpected warning doenet-w0188 at "$c[1][2]"'
            - 'after step 4 (load): p shows'
            - 'after step 4 (load): no error at "$r[1][1][2]"'
            - 'after step 4 (load): no error at "$a.g[1]"'
            - 'after step 4 (load): unexpected warning doenet-w0188 at "$r[1][1][2]"'
            - 'after step 4 (load): unexpected warning doenet-w0188 at "$a.g[1]"'
            - 'after step 6 (load): p shows'
            - 'after step 6 (load): no error at "$g1[1]"'
            - 'after step 6 (load): no error at "$g1[2]"'
            - 'after step 6 (load): no error at "$g1[3]"'
            - 'after step 6 (load): no error at "$g1[$i]"'
            - 'after step 6 (load): no error at "$g2[1]"'
            - 'after step 6 (load): no error at "$g2[2]"'
            - 'after step 6 (load): no error at "$g2[3]"'
            - 'after step 6 (load): no error at "$g2[$i]"'
            - 'after step 6 (load): no error at "$g3[1]"'
            - 'after step 6 (load): no error at "$g3[2]"'
            - 'after step 6 (load): no error at "$g3[3]"'
            - 'after step 6 (load): no error at "$g3[$i]"'
            - 'after step 6 (load): no error at "$g4[1]"'
            - 'after step 6 (load): no error at "$g4[2]"'
            - 'after step 6 (load): no error at "$g4[3]"'
            - 'after step 6 (load): no error at "$g4[$i]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g1[1]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g1[2]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g1[3]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g1[$i]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g2[1]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g2[2]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g2[3]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g2[$i]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g3[1]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g3[2]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g3[3]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g3[$i]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g4[1]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g4[2]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g4[3]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g4[$i]"'
            - 'after step 7 (load): p shows'
            - 'after step 7 (load): no error at "$r[1][3]" quoting ["$r[1][3]","2 components"]'
            - 'after step 7 (load): no error at "$r2[1][3]" quoting ["$r2[1][3]","2 components"]'
            - 'after step 7 (load): no error at "$r[1][3].v" quoting ["$r[1][3]","2 components"]'
            - 'after step 7 (load): unexpected warning doenet-w0188 at "$r[1][3]"'
            - 'after step 7 (load): unexpected warning doenet-w0188 at "$r2[1][3]"'
            - 'after step 7 (load): unexpected warning doenet-w0188 at "$r[1][3].v"'
            - 'after step 8 (load): p shows'
            - 'after step 8 (load): no error at "$g[3]" quoting ["$g[3]","2 components"]'
            - 'after step 8 (load): no error at "$g[3].v" quoting ["$g[3]","2 components"]'
            - 'after step 8 (load): unexpected warning doenet-w0188 at "$g[3]"'
            - 'after step 8 (load): unexpected warning doenet-w0188 at "$g[3].v"'
            - 'after step 9 (load): p shows'
            - 'after step 9 (load): no error at "$g[$i]"'
            - 'after step 9 (load): unexpected warning doenet-w0188 at "$g[$i]"'
    cells:
        ref: "#4716, #4714"
        reason: "a collect of groups is refused"
        fails:
            - 'after step 3 (load): unexpected error doenet-w0073 at "componentType=\"group\""'
```

```yaml case
name: "an index after a group of one passes into its component, which decides what it means, written there, by reference, made by an extend, a copy or a collect, and through groups of references; a scalar, a text, a paragraph and a group of several take none"
doenetML: |
    <group name="g1"><list type="number">4 5 6</list></group>
    <group name="g2"><math>(4,5,6)</math></group>
    <group name="g3"><point>(4,5)</point></group>
    <group name="g4"><vector>(1,2)</vector></group>
    <group name="g5"><matrix><row>1 2</row><row>3 4</row></matrix></group>
    <group name="g6"><mathInput prefill="(1,2)"/></group>
    <group name="g7"><repeat for="1 2" valueName="v"><math>$v</math></repeat></group>
    <group name="g8">
        <setup><number name="k">3</number></setup>
        <math>(4,5)</math>
    </group>
    <group name="g9"><group><math>(4,5)</math></group></group>
    <number name="i">3</number>
    <p name="p">[$g1[1]] [$g1[3]] [$g2[1]] [$g2[2]] [$g2[3]] [$g2[$i]] [$g3[1]] [$g3[2]] [$g4[2]] [$g5[2][1]] [$g6[2]] [$g7[2]] [$g8[2]] [$g9[2]] [$g1[$i]]</p>
expect:
    showsOf: [{ name: p, shows: "[4] [6] [4] [5] [6] [6] [4] [5] [2] [3] [2] [2] [5] [5] [6]" }]
steps:
    - do: load
      doenetML: |
          <group name="g1"><number>4</number></group>
          <group name="g2"><p>hi</p></group>
          <group name="g3"><point>(4,5)</point></group>
          <p name="q">[$g1[1]] [$g2[1]] [$g3[3]]</p>
      expect:
          showsOf: [{ name: q, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g1[1]" }
              - { level: error, marks: "$g2[1]" }
              - { level: error, marks: "$g3[3]" }
    - do: load
      doenetML: |
          <list name="nl" type="number">4 5 6</list><math name="m">(4,5,6)</math><point name="P">(4,5)</point>
          <repeatForSequence name="r" length="3" valueName="v"><number>$v</number></repeatForSequence>
          <conditionalContent name="cc"><case condition="false"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent>
          <select name="s"><option><point>(5,6)</point></option></select>
          <group name="gg"><math>(7,8)</math></group>
          <group name="h1">$nl</group><group name="h2">$m</group><group name="h3">$P</group><group name="h4">$r</group><group name="h5">$cc</group><group name="h6">$s</group><group name="h7">$gg</group>
          <p name="p">[$h1[1]] [$h1[2]] [$h2[1]] [$h2[3]] [$h3[2]] [$h4[2]] [$h5[1]] [$h5[2]] [$h6[1]] [$h6[2]] [$h7[2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[4] [5] [4] [6] [5] [2] [3] [4] [5] [6] [8]" }]
    - do: load
      doenetML: |
          <number name="n">4</number><p name="pq">hi</p><group name="gg"><math>1</math><math>2</math></group>
          <group name="h1">$n</group><group name="h2">$pq</group><group name="h3">$gg</group>
          <p name="q">[$h1[1]] [$h2[1]] [$h3[2]]</p>
      expect:
          showsOf: [{ name: q, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$h1[1]" }
              - { level: error, marks: "$h2[1]" }
              - { level: error, marks: "$h3[2]" }
    - do: load
      doenetML: |
          <group name="g"><math>(1,2)</math></group>
          <group name="g2" extend="$g"/>
          <group name="g3" copy="$g"/>
          <section name="a"><group><math>(3,4)</math></group><group><point>(5,6)</point></group></section>
          <collect name="c" from="$a" componentType="group"/>
          <p name="p">[$g2[2]] [$g3[1]] [$c[1][2]] [$c[2][1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[2] [1] [4] [5]" }]
    - do: load
      doenetML: |
          <conditionalContent name="cc"><case condition="true"><math>(4,5)</math></case></conditionalContent>
          <group name="x">$cc</group>
          <group name="g">$x</group>
          <select name="s"><option>$x</option></select>
          <repeat name="r" for="1 2" valueName="v"><math>($v,9)</math></repeat>
          <group name="y">$r</group>
          <group name="h">$y</group>
          <p name="p">[$g[1]] [$g[2]] [$s[2]] [$h[2]] [$h[2][1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[4] [5] [5] [(2, 9)] [2]" }]
    - do: load
      doenetML: |
          <select name="s" numToSelect="3"><option><math>7</math></option><option><math>8</math></option><option><math>9</math></option></select>
          <group name="g"><math>1</math><math>2</math><math>3</math>$s</group>
          <group name="h">$g</group>
          <p name="p">[$g[1]] [$h[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[1]", quotes: ["$g[1]", "4 components"] }
              - { level: error, marks: "$h[1]", quotes: ["$h[1]", "4 components"] }
    - do: load
      doenetML: |
          <group name="g">hello</group>
          <group name="h">$g</group>
          <p name="p">[$g[1]] [$h[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[1]" }
              - { level: error, marks: "$h[1]" }
    - do: load
      doenetML: <sort name="sh"><group><math>a</math></group><group><math>b</math></group><group><math>c</math></group></sort><p name="p">[$sh[2]] [$sh[3]]</p><p name="q">[$sh[1][2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[b] [c]" }, { name: q, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$sh[1][2]" }
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list><repeat name="rp" for="1 2" valueName="w"><math>$w</math></repeat></setup>
          <group name="g">$nl</group><group name="h">$rp</group>
          <p name="p">[$g[2]] [$h[2]]</p><p name="q">[$g[5]] [$h[5]]</p>
      expect:
          showsOf: [{ name: p, shows: "[b] [2]" }, { name: q, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[5]" }
              - { level: error, marks: "$h[5]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an index into a number, a text or a paragraph, past a point's or a list's end, past a repeat or after a group of several is a warning or silent, and a blank"
        fails:
            - 'after step 1 (load): q shows'
            - 'after step 1 (load): no error at "$g1[1]"'
            - 'after step 1 (load): no error at "$g2[1]"'
            - 'after step 1 (load): no error at "$g3[3]"'
            - 'after step 1 (load): unexpected warning doenet-w0100 at "$g1[1]"'
            - 'after step 1 (load): unexpected warning doenet-w0180 at "$g2[1]"'
            - 'after step 3 (load): q shows'
            - 'after step 3 (load): no error at "$h1[1]"'
            - 'after step 3 (load): no error at "$h2[1]"'
            - 'after step 3 (load): no error at "$h3[2]"'
            - 'after step 3 (load): unexpected warning doenet-w0100 at "$h1[1]"'
            - 'after step 3 (load): unexpected warning doenet-w0180 at "$h2[1]"'
            - 'after step 3 (load): unexpected warning doenet-w0188 at "$h3[2]"'
            - 'after step 6 (load): p shows'
            - 'after step 6 (load): no error at "$g[1]" quoting ["$g[1]","4 components"]'
            - 'after step 6 (load): no error at "$h[1]" quoting ["$h[1]","4 components"]'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$g[1]"'
            - 'after step 6 (load): unexpected warning doenet-w0188 at "$h[1]"'
            - 'after step 7 (load): p shows'
            - 'after step 7 (load): no error at "$g[1]"'
            - 'after step 7 (load): no error at "$h[1]"'
            - 'after step 7 (load): unexpected warning doenet-w0100 at "$g[1]"'
            - 'after step 7 (load): unexpected warning doenet-w0100 at "$h[1]"'
            - 'after step 8 (load): q shows'
            - 'after step 8 (load): no error at "$sh[1][2]"'
            - 'after step 8 (load): unexpected warning doenet-w0100 at "$sh[1][2]"'
            - 'after step 9 (load): q shows'
            - 'after step 9 (load): no error at "$g[5]"'
            - 'after step 9 (load): no error at "$h[5]"'
            - 'after step 9 (load): unexpected warning doenet-w0181 at "$h[5]"'
    cells:
        ref: "#3853"
        reason: "a collect of groups is refused"
        fails:
            - "after step 4 (load): p shows"
            - 'after step 4 (load): unexpected error doenet-w0073 at "componentType=\"group\""'
            - 'after step 4 (load): unexpected error cells-not-indexable at "$c[1][2]"'
            - 'after step 4 (load): unexpected error cells-not-indexable at "$c[2][1]"'
```

```yaml case
name: "an index after a pick, a case or an iteration holding one component passes into it, a value typed through one goes to the entry, and a setup is not content"
doenetML: |
    <select name="s" numToSelect="2">
      <option><list type="math">a b c</list></option>
      <option><list type="math">a b c</list></option>
    </select>
    <p name="p">[$s[1][2]] [$s[2][3]] [$s[1]]</p>
expect:
    showsOf: [{ name: p, shows: "[b] [c] [a, b, c]" }]
steps:
    - do: load
      doenetML: |
          <setup><list name="nl" type="math">a b c</list></setup>
          <repeatForSequence name="s" length="2">$nl</repeatForSequence><repeat name="t" for="1 2" valueName="v">$nl</repeat>
          <p name="p">[$s[1][1]] [$s[1][2]] [$t[1][1]] [$t[1][2]]</p>
      expect:
          showsOf: [{ name: p, shows: "[a] [b] [a] [b]" }]
    - do: load
      doenetML: |
          <select name="s" numToSelect="2">
            <option><math>(1,2,3)</math></option>
            <option><point>(7,8)</point></option>
          </select>
          <math name="m">(4,5)</math>
          <select name="t"><option>$m</option></select>
          <repeat name="r" for="1 2" valueName="v"><point>($v,9)</point></repeat>
          <repeat name="r2" for="1 2" valueName="v"><math>($v,9)</math></repeat>
          <conditionalContent name="cc"><case condition="false"><math>(1,2)</math></case><else><math>(3,4)</math></else></conditionalContent>
          <conditionalContent name="cc2" condition="true"><math>(5,6)</math></conditionalContent>
          <p name="p">[<number>$s[1][1]+$s[2][1]</number>] [$t[2]] [$r[1][1]] [$r[2][2]] [$r2[2][1]] [$cc[2]] [$cc2[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[8] [5] [1] [9] [2] [4] [5]" }]
    - do: load
      doenetML: |
          <select name="s"><option><math>(1,2,3)</math></option></select>
          <repeat name="r" for="a b" valueName="v"><text>$v</text></repeat>
          <group name="g"><math>a</math><math>b</math></group>
          <p name="p">[$s[2]]</p><p name="q">[$r[1][2]] [$g[5]]</p>
      expect:
          showsOf: [{ name: p, shows: "[2]" }, { name: q, shows: "[⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$r[1][2]" }
              - { level: error, marks: "$g[5]" }
    - do: load
      doenetML: |
          <list name="ml" type="math">(1,2) (3,4)</list>
          <group name="x">$ml</group>
          <select name="s"><option>$ml</option></select>
          <repeatForSequence name="r" length="2" valueName="v"><math>($v,9)</math></repeatForSequence>
          <group name="y">$r</group>
          <mathInput name="mi" bindValueTo="$x[2][1]" />
          <p name="p">[$x[2][1]] [$s[2][2]] [$y[2][1]]</p>
          <p name="q">$ml</p>
      expect:
          showsOf: [{ name: p, shows: "[3] [4] [2]" }, { name: q, shows: "(1, 2), (3, 4)" }]
    - do: typeMath
      name: mi
      value: "7"
      expect:
          showsOf: [{ name: p, shows: "[7] [4] [2]" }, { name: q, shows: "(1, 2), (7, 4)" }]
    - do: load
      doenetML: |
          <group name="g"><math name="m">(1,2,3)</math></group>
          <mathInput name="mi" bindValueTo="$g[2]" />
          <p name="p">$m</p>
      expect:
          showsOf: [{ name: p, shows: "(1, 2, 3)" }]
    - do: typeMath
      name: mi
      value: "7"
      expect:
          showsOf: [{ name: p, shows: "(1, 7, 3)" }]
    - do: load
      doenetML: <repeat name="r" for="1 2" valueName="v"><setup><number name="n">3</number></setup><math>$v+$n</math></repeat><math name="m" extend="$r[1]"/>
      expect:
          showsOf: [{ name: m, shows: "1 + 3" }]
    - do: load
      doenetML: |
          <select name="s"><option><setup><number name="n">5</number></setup><math name="m">($n,7)</math></option></select>
          <repeat name="r" for="a b"><math>(1,7)</math><setup><number name="n">5</number></setup></repeat>
          <repeat name="r3" for="a b" valueName="v"><setup><number name="n">5</number></setup><math>(1,7)</math></repeat><repeat name="r2" extend="$r3" />
          <p name="q">[$s[2]] [$r[1][2]] [$r2[1][2]]</p><p name="p">[$s[1].n] [$r[1][2].n] [$r2[1][2].n]</p>
      expect:
          showsOf: [{ name: q, shows: "[7] [7] [7]" }, { name: p, shows: "[⟦⟧] [⟦⟧] [⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$s[1].n" }
              - { level: error, marks: "$r[1][2].n" }
              - { level: error, marks: "$r2[1][2].n" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an index into a text or a scalar, or past a group of several, is a warning (w0100, w0188) and a blank"
        fails:
            - 'after step 3 (load): q shows'
            - 'after step 3 (load): no error at "$r[1][2]"'
            - 'after step 3 (load): no error at "$g[5]"'
            - 'after step 3 (load): unexpected warning doenet-w0100 at "$r[1][2]"'
            - 'after step 3 (load): unexpected warning doenet-w0188 at "$g[5]"'
            - 'after step 9 (load): p shows'
            - 'after step 9 (load): no error at "$s[1].n"'
            - 'after step 9 (load): no error at "$r[1][2].n"'
            - 'after step 9 (load): no error at "$r2[1][2].n"'
            - 'after step 9 (load): unexpected warning doenet-w0100 at "$s[1].n"'
            - 'after step 9 (load): unexpected warning doenet-w0100 at "$r[1][2].n"'
            - 'after step 9 (load): unexpected warning doenet-w0100 at "$r2[1][2].n"'
```

```yaml case
name: an index after a group of text and a reference to a sequence is an error, however many terms there are
doenetML: |
    <mathInput name="n" prefill="1"/><setup><sequence name="s" length="$n"/></setup>
    <p name="p"><group name="g">-6 $s-8</group></p><p name="q">$g[3]</p>
expect: { showsOf: [{ name: p, shows: "-6 1-8" }, { name: q, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: "$g[3]" }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "-6 1, 2-8" }, { name: q, shows: "⟦⟧" }] } }
    - { do: typeMath, name: n, value: "0", expect: { showsOf: [{ name: p, shows: "-6 -8" }, { name: q, shows: "⟦⟧" }] } }
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "-6 1, 2-8" }, { name: q, shows: "⟦⟧" }] } }
expectedFailures:
    js:
        ref: "#2674, #3949"
        reason: "it is a warning and a blank; no info at load where a reader could cause it"
        fails:
            - 'after the load: q shows'
            - 'after step 1 (typeMath): q shows'
            - 'after step 2 (typeMath): q shows'
            - 'after step 3 (typeMath): q shows'
            - 'no error at "$g[3]"'
            - 'no info at "length=\"$n\""'
            - 'unexpected warning doenet-w0188 at "$g[3]"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: an index into a group of functions, a number or a reference, in parentheses or not, is an error at the call, which it names with its two dollar signs
doenetML: |
    <setup><group name="fs"><function name="f">x^2</function><function name="g">x^3</function></group><number name="k">2</number></setup>
    <p name="a">$$fs[$k](3)</p>
    <p name="b">$$fs[2](3)</p>
    <p name="c">$$(fs[$k])(3)</p>
    <p name="d">$$fs.g(3)</p>
expect:
    showsOf:
        - { name: a, shows: "⟦⟧" }
        - { name: b, shows: "⟦⟧" }
        - { name: c, shows: "⟦⟧" }
        - { name: d, shows: "27" }
    diagnostics:
        - { level: error, marks: "$$fs[$k](3)", quotes: ["$$fs[$k](3)"] }
        - { level: error, marks: "$$fs[2](3)", quotes: ["$$fs[2](3)"] }
        - { level: error, marks: "$$(fs[$k])(3)", quotes: ["$$fs[$k](3)"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning and a blank, not an error"
        fails:
            - 'after the load: a shows'
            - 'after the load: b shows'
            - 'after the load: c shows'
            - 'after the load: no error at "$$fs[$k](3)"'
            - 'after the load: no error at "$$fs[2](3)"'
            - 'after the load: no error at "$$(fs[$k])(3)"'
            - 'after the load: unexpected warning doenet-w0188 at "$$fs[$k](3)"'
            - 'after the load: unexpected warning doenet-w0188 at "$$fs[2](3)"'
            - 'after the load: unexpected warning doenet-w0188 at "$$(fs[$k])(3)"'
```

```yaml case
name: an index into a group of one math beside a setup is into the math, an error at the reference where it has no entries
principle: REFERENCES-2.2
doenetML: |
    <group name="g"><setup><number name="n">3</number></setup><math>x</math></group>
    <p name="p"><math extend="$g[1]"/></p>
expect: { showsOf: [{ name: p, shows: "＿⟦⟧" }], diagnostics: [{ level: error, marks: "$g[1]" }] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "an index into a math of one value is a warning (w0100) at the tag and a blank with no box, not an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g[1]"'
            - 'after the load: unexpected warning doenet-w0100 at "<math extend=\"$g[1]\"/>"'
```

```yaml case
name: on a tag, a property the one component of a group doesn't have is an error at the reference, and one it has is made
principle: DIAGNOSTICS-2.7
doenetML: |
    <setup><group name="g"><text>a</text></group><group name="h"><point>(1,2)</point></group></setup>
    <p name="p">[<text extend="$g.nothing"/>]</p><p name="q"><math extend="$h.x"/></p>
expect: { showsOf: [{ name: p, shows: "[＿⟦⟧]" }, { name: q, shows: "1" }], diagnostics: [{ level: error, marks: $g.nothing }] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a blank with a warning (w0104) at the tag, not an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g.nothing"'
            - 'after the load: unexpected warning doenet-w0104 at "<text extend=\"$g.nothing\"/>"'
```

```yaml case
principle: [DIAGNOSTICS-2.7, NAMES-1.7, DIAGNOSTICS-2.4]
name: "an index after a group whose one component is a reference passes to what that names: a paragraph takes none, and a name in error or a cycle reports only its own error, before the reference is expanded too; a group of two indices into itself is an error at each reference, whether as a cycle or as an index error is not specified"
doenetML: $g[1]<group name="g">$x</group><p name="x">hello</p><p name="p">[$g[1]]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics:
        - { level: error, marks: "$g[1]" }
        - { level: error, marks: "$g[1]" }
steps:
    - do: load
      doenetML: $g[1].y<group name="g">$x</group><p name="x">hello</p><p name="p">[$g[1].y]</p>
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧]" }]
          diagnostics:
              - { level: error, marks: "$g[1].y" }
              - { level: error, marks: "$g[1].y" }
    - do: load
      doenetML: <group name="g">$g[1]$g[2]</group>
      expect:
          diagnostics:
              - { level: error, marks: "$g[1]" }
              - { level: error, marks: "$g[2]" }
    - do: load
      doenetML: $g[1]<group name="g">$nothere</group><p name="p">[$g[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: $nothere }
    - do: load
      doenetML: $g[1]<group name="g">$$f(1)</group><p name="p">[$g[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: $$f(1) }
    - do: load
      doenetML: <group name="a">$b[1]</group><group name="b">$a[1]</group>
      expect:
          diagnostics:
              - { level: error, marks: "$b[1]" }
              - { level: error, marks: "$a[1]" }
    - do: load
      doenetML: <group name="a">$b[1]</group><group name="b">$a[1]</group><p name="p">[$a[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: "$b[1]" }
              - { level: error, marks: "$a[1]" }
    - do: load
      doenetML: <group name="g">$g[1]</group>
      expect:
          diagnostics:
              - { level: error, marks: "$g[1]" }
    - do: load
      doenetML: <group name="g">$g[1]</group><p name="p">[$g[1]]</p>
      expect:
          showsOf: [{ name: p, shows: "[＿]" }]
          diagnostics:
              - { level: error, marks: "$g[1]" }
expectedFailures:
    js:
        ref: "#2674, #4712"
        reason: "an index into a paragraph or after a group of several is a warning; a reference through one in error, and a cycle, are warnings (w0104)"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g[1]"'
            - 'after the load: unexpected warning doenet-w0180 at "$g[1]"'
            - 'after step 1 (load): p shows'
            - 'after step 1 (load): no error at "$g[1].y"'
            - 'after step 1 (load): unexpected warning doenet-w0180 at "$g[1].y"'
            - 'after step 2 (load): no error at "$g[1]"'
            - 'after step 2 (load): no error at "$g[2]"'
            - 'after step 2 (load): unexpected warning doenet-w0188 at "$g[1]"'
            - 'after step 2 (load): unexpected warning doenet-w0188 at "$g[2]"'
            - 'after step 3 (load): unexpected warning doenet-w0104 at "$g[1]"'
            - 'after step 4 (load): unexpected warning doenet-w0104 at "$g[1]"'
            - 'after step 5 (load): no error at "$b[1]"'
            - 'after step 5 (load): no error at "$a[1]"'
            - 'after step 5 (load): unexpected warning doenet-w0104 at "$b[1]"'
            - 'after step 5 (load): unexpected warning doenet-w0104 at "$a[1]"'
            - 'after step 6 (load): no error at "$b[1]"'
            - 'after step 6 (load): no error at "$a[1]"'
            - 'after step 6 (load): unexpected warning doenet-w0104 at "$b[1]"'
            - 'after step 6 (load): unexpected warning doenet-w0104 at "$a[1]"'
            - 'after step 7 (load): no error at "$g[1]"'
            - 'after step 7 (load): unexpected warning doenet-w0104 at "$g[1]"'
            - 'after step 8 (load): no error at "$g[1]"'
            - 'after step 8 (load): unexpected warning doenet-w0104 at "$g[1]"'
```

```yaml case
name: a property after a one-pick select, an option of which holds several, is an error in every variant that says to name the one meant
principle: DIAGNOSTICS-2.3
variants: [1, 2]
doenetML: |
    <setup><select name="s"><option><point>(1,2)</point><point>(3,4)</point></option><option><point>(5,6)</point></option></select></setup>
    <p name="p">[$s.x]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧]" }]
    diagnostics: [{ level: error, marks: $s.x, quotes: [$s.x, "$s.P.x"] }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, and the value or a blank with no box"
        fails:
            - 'after the load (variant 1): p shows'
            - 'after the load (variant 1): no error at "$s.x" quoting ["$s.x","$s.P.x"]'
            - 'after the load (variant 1): unexpected warning doenet-w0191 at "$s.x"'
            - 'after the load (variant 2): p shows'
            - 'after the load (variant 2): no error at "$s.x" quoting ["$s.x","$s.P.x"]'
            - 'after the load (variant 2): unexpected warning doenet-w0191 at "$s.x"'
            - 'after the load (variant 2): unexpected info doenet-w0193 at "$s.x"'
```

```yaml case
name: a component in error beside another in a group isn't counted, so a tag is made from the other, and the one error is the first's
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><group name="g"><math>(1,2)</math><bogus/></group><group name="h"><math>3</math>$nothing</group></setup>
    <p name="p"><point extend="$g"/>|<math extend="$h"/></p>
expect: { showsOf: [{ name: p, shows: "(1,2)|3" }], diagnostics: [{ level: error, marks: <bogus/> }, { level: error, marks: $nothing }] }
expectedFailures:
    js:
        ref: "#5009"
        reason: "a math from a group holding a math and a reference in error is a blank"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5009"
        reason: "a component in error is counted, so the tag is an error too"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$g\"/>"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$h\"/>"'
```

```yaml case
name: a point from a group holding a math beside a repeat with an empty for is made from the math
principle: DIAGNOSTICS-2.4
doenetML: |
    <setup><group name="g"><math>(1,2)</math><repeat for=""><math>3</math></repeat></group></setup>
    <p name="p"><point extend="$g"/></p>
expect: { showsOf: [{ name: p, shows: "(1,2)" }], diagnostics: [{ level: error, marks: 'for=""' }] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "the error is at the whole repeat"
        fails:
            - 'after the load: no error at "for=\"\""'
            - 'after the load: unexpected error doenet-e0072 at "<repeat for=\"\"><math>3</math></repeat>"'
    cells:
        ref: "#5009, #5234"
        reason: "a component in error is counted, so the point is an error too, and the error is at the whole repeat"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0065 at "<point extend=\"$g\"/>"'
```

```yaml case
name: a branch whose one component is a reference in error decides nothing, so a tag is made, and is a blank while that branch is shown
principle: CHOICES-1.8
doenetML: |
    <booleanInput name="b" prefill="true"/><setup><conditionalContent name="cc"><case condition="$b"><math>3</math></case><else>$nothing</else></conditionalContent></setup>
    <p name="p">[<math extend="$cc"/>]</p>
expect: { showsOf: [{ name: p, shows: "[3]" }], diagnostics: [{ level: error, marks: $nothing }] }
steps:
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "[＿]" }] } }
expectedFailures:
    js:
        ref: "#5009"
        reason: "the math keeps the value of the other branch while that branch is shown"
        fails:
            - "after step 1 (setBoolean): p shows"
    cells:
        ref: "#5009"
        reason: "the math is an error too"
        fails:
            - "after the load: p shows"
            - "after step 1 (setBoolean): p shows"
            - 'unexpected error doenet-e0065 at "<math extend=\"$cc\"/>"'
```

```yaml case
name: a property of a module holding one component is that component's, and a name the module declares comes first
doenetML: |
    <module name="M"><choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput></module>
    <module name="Q"><setup><math name="z">3</math></setup> <point>(3,4)</point></module>
    <module name="D"><moduleAttributes><math name="x">9</math></moduleAttributes><point>(3,4)</point></module>
    <module name="E" copy="$D" x="8"/>
    <p name="p">$M.selectedIndex</p><p name="q">$Q.x|$Q.y|$Q.hide</p><p name="r">$D.x|$D.y|$E.x|$E.y</p>
expect: { showsOf: [{ name: q, shows: "3|4|false" }, { name: r, shows: "9|4|8|4" }] }
steps:
    - do: choose
      name: ci
      text: b
      expect: { showsOf: [{ name: p, shows: "2" }] }
expectedFailures:
    cells:
        ref: "#5276"
        reason: "a property isn't read from what a module holds"
        fails:
            - "after the load: q shows"
            - "after the load: r shows"
            - 'unexpected error doenet-e0106 at "$M.selectedIndex"'
            - 'unexpected error doenet-e0106 at "$Q.x"'
            - 'unexpected error doenet-e0106 at "$Q.y"'
            - 'unexpected error doenet-e0106 at "$D.y"'
            - 'unexpected error doenet-e0106 at "$E.y"'
            - "after step 1 (choose): p shows"
```

```yaml case
name: a property of a module holding several components names nothing, an error at the reference
doenetML: |
    <module name="M"><point>(3,4)</point><math>1</math></module><p name="p">[$M.x]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }], diagnostics: [{ level: error, marks: $M.x }] }
expectedFailures:
    js:
        ref: "#5276"
        reason: "a property of a module holding several is read from each"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$M.x"'
```

```yaml case
name: an index after a module holding one component is that component's, with no diagnostic
doenetML: |
    <module name="Q"><point>(3,4)</point></module><module name="L"><list>5 6 7</list></module><module name="D"><moduleAttributes><math name="x">9</math></moduleAttributes><point>(3,4)</point></module>
    <p name="p">$Q[2]|$L[3]|$D[1]</p>
expect: { showsOf: [{ name: p, shows: "4|7|3" }], diagnostics: [] }
expectedFailures:
    js:
        ref: "#5286"
        reason: "a warning that the index names nothing, and none reaches into a list"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning doenet-w0104 at "$Q[2]"'
            - 'after the load: unexpected warning doenet-w0104 at "$L[3]"'
            - 'after the load: unexpected warning doenet-w0104 at "$D[1]"'
    cells:
        ref: "#5286"
        reason: "an error: a module takes no index"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-not-indexable at "$Q[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$L[3]"'
            - 'after the load: unexpected error cells-not-indexable at "$D[1]"'
```

```yaml case
name: a property after a group of several is one error and a blank in a paragraph, a text, a math, a list, a number, a coordinate, a line's points, a binding and an extend
principle: [DIAGNOSTICS-2.5, DIAGNOSTICS-2.7]
doenetML: |
    <setup><group name="g"><point>(1,2)</point><point>(3,4)</point></group></setup>
    <p name="p">$g.x</p><p name="t"><text>$g.x</text></p><p name="m"><math>$g.x+1</math></p><p name="l"><list>$g.x</list></p><p name="n"><number>$g.x</number></p>
    <p name="c"><point x="$g.x" y="3"/></p><p name="k"><line through="$g.x (5,6)"/></p><p name="b"><mathInput bindValueTo="$g.x"/></p><p name="e"><math extend="$g.x"/></p><p name="f"><number extend="$g.x"/></p>
expect:
    showsOf:
        - { name: p, shows: "⟦⟧" }
        - { name: t, shows: "＿ ⟦⟧" }
        - { name: m, shows: "＿ + 1 ⟦⟧" }
        - { name: l, shows: "＿ ⟦⟧" }
        - { name: n, shows: "＿ ⟦⟧" }
        - { name: c, shows: "(＿, 3) ⟦⟧" }
        - { name: k, shows: "＿ ⟦⟧" }
        - { name: b, shows: "[] ⟦⟧" }
        - { name: e, shows: "＿ ⟦⟧" }
        - { name: f, shows: "＿ ⟦⟧" }
    diagnostics:
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
        - { level: error, marks: $g.x }
expectedFailures:
    js:
        ref: "#2674, #3886, #3210, #4064"
        reason: "a warning, or on a tag one at the tag, with no box; a number with none is NaN, and a line's point is (0, 0)"
        fails:
            - 'after the load: p shows'
            - 'after the load: t shows'
            - 'after the load: m shows'
            - 'after the load: l shows'
            - 'after the load: n shows'
            - 'after the load: c shows'
            - 'after the load: k shows'
            - 'after the load: b shows'
            - 'after the load: e shows'
            - 'after the load: f shows'
            - 'after the load: no error at "$g.x"'
            - 'after the load: unexpected warning doenet-w0213 at "$g.x"'
            - 'after the load: unexpected warning doenet-w0193 at "$g.x"'
            - 'after the load: unexpected warning doenet-w0193 at "<math extend=\"$g.x\"/>"'
            - 'after the load: unexpected warning doenet-w0193 at "<number extend=\"$g.x\"/>"'
```

```yaml case
name: a group of one list, written there, by reference or in a group, gives a function the list's items
principle: LISTS-1.7
doenetML: |
    <setup><function name="f" variables="x y">10x+y</function><list type="math" name="ml">1 2</list><group name="g"><list type="math">1 2</list></group><group name="gr">$ml</group><group name="gn"><group><list type="math">1 2</list></group></group></setup>
    <p name="p">$$f($g)|$$f($gr)|$$f($gn)</p>
expect: { showsOf: [{ name: p, shows: "12|12|12" }] }
expectedFailures:
    cells:
        ref: "#5355"
        reason: "a group holding a reference to a list is refused"
        fails:
            - "after the load: p shows"
            - 'unexpected error cells-unsupported at "$$f($gr)"'
```

```yaml case
name: an index after a group or an iteration that holds one list, written or by reference, in a group in it too, is that list's entry
doenetML: |
    <setup><sequence name="s" from="4" to="6"/><group name="g"><sequence from="1" to="3"/></group><group name="h"><group>$s</group></group><group name="k">$s</group></setup>
    <setup><repeatForSequence name="r" length="1"><sequence from="1" to="3"/></repeatForSequence><repeatForSequence name="q" length="1">$s</repeatForSequence></setup>
    <p>$g[1] $g[3]|$h[2]|$k[2]|$r[1][2]|$q[1][3]</p>
expect: { shows: "1 3|5|5|2|6" }
```

### LISTS-2.5: a list, `<sort>` and `<shuffle>` take items of one type, decided at load

**Rule.** The items of a `<list>`, a `<sort>` and a `<shuffle>` (and of every tag that computes
over a list: `<sortIndices>`, `<count>`, `<indexOf>`, `<searchSorted>`, `<tally>`, `<sum>`,
`<mean>`, `<min>`, `<max>` and the rest; and a repeat's `for`, REPEATS-2.1) are found the same way:

- a list or collection among them is its items, so several lists sort together, and what holds
  nothing is no item, not a blank either (VALUES-1.7);
- a wrapper of one component is that component; a wrapper of several is one item, moved whole by a
  `<shuffle>`. So is an iteration of a repeat that makes several components. `<count>` counts it
  once; a tag that compares or combines values (`<sort>`, `<sortIndices>`, `<indexOf>`,
  `<searchSorted>`, `<tally>`, `<sum>`, `<mean>`, `<min>`, `<max>`, …) can't use it: an error at
  load, at the tag.

The items of a list, a sort, a shuffle and a tag that compares or combines values have one type,
decided at load; `<count>` counts items of any type. Every list operator acts as a `<list>` does:

- **with no `type` written**, a `<list>`, a `<sort>`, a `<shuffle>` and a tag that compares values
  take their type from what is written, and items of more than one type are an error at load, at
  the tag, and it shows an error box: objects whose tags have no common tag an author can write,
  such as a `<point>` and a `<line>`, are two types (objects of tags built on one common tag are
  of that tag, below);
- **a `type` written** on a `<sort>`, a `<shuffle>`, a `<sortIndices>`, an `<indexOf>`, a
  `<searchSorted>`, a `<tally>`, an `<argMin>`, an `<argMax>` or a `<repeat>` (for its `for`,
  REPEATS-2.1) converts, as on a `<list>`: an item
  of another value type is read as that type (LISTS-2.8), with no error.
  `<sort type="number">3 2 <text>5</text></sort>` is `2, 3, 5`;
- **a tag that does arithmetic** on its items (`<sum>`, `<product>`, `<mean>`, `<median>`,
  `<variance>`, `<standardDeviation>`, `<min>`, `<max>`, `<cumulativeSum>`, `<summaryStatistics>`
  and the like) already knows its type, so it acts as a `<list>` with that `type` written: an item
  of another value type converts by LISTS-2.8, with no error.
  `<sum><number>1</number> <text>5</text></sum>` is `6`.

An index into a selection of several whose
options differ in type (`$sel[1]`) has no one type, so among these items it is an error at the
reference, decided at load, by the every-option, one-type rule (CHOICES-1.5). The types are:

- **a value** (`<math>`, `<number>`, `<integer>`, `<text>`, `<boolean>`, and a reference to an
  input, `$mi`) has its value's type. So does, as an item or as what a branch of a
  choice holds (CHOICES-1.5), any other tag whose value is one of these, such as a `<sum>`, a
  `<latex>` or an `<and>`, unless it is an object or content, below.
  **Integer, number and math are one type**, the widest present (a math, if any item is one); so
  they are wherever one type is asked for: a list, a `<sort>`, a repeat's `for`, the branches of a
  choice (CHOICES-1.5), an `<updateValue>`'s target;
- **an object** (`<point>`, `<line>`, `<circle>`, `<function>`, `<interval>`, `<matrix>`,
  `<subsetOfReals>`, `<angle>`, `<atom>`, `<answer>`, …) has its tag, taking the tags built on it
  (a `<triangle>` is a `<polygon>`). Items of one tag are of that tag, and items of a tag and of
  tags built on it are of that tag: two `<rectangle>`s are a list of rectangles, and a
  `<rectangle>` beside a `<polygon>` a list of polygons, whose entries have only a polygon's properties (LISTS-2.8).
  Items of tags that differ but are all built on one common tag are of the nearest such tag: a
  `<rectangle>` beside a `<triangle>` is a list of polygons, so `numVertices` is read from an
  entry and `width` is an error at load. Objects whose tags have no common tag an author can
  write, such as a `<point>` and a `<line>`, are two types, an error at the list;
- **content** (`<p>`, `<div>`, sections, `<feedback>`, `<graph>`, `<image>`, `<table>`, `<m>`,
  `<label>`, `<displayDoenetML>`, and a wrapper of several) is one type.

Text beside components is read as their type. Values compare pair by pair, for ordering and
equality alike: two that have a numerical value by value (a number and a math alike: `0.5` equals
`1/2`); when only one has, it comes first; when neither has, by their text as shown. A math
whose value isn't a real number, such as `i`, has no numerical value. Ties keep
their written order. A blank equals nothing, and a value holding a blank goes after every other
value, in the order written; `<argMin>`, `<argMax>` and `<searchSorted>` skip blanks, though the
position still counts them. `NaN`, a number with no value (VALUES-1.1), isn't a blank: it is
ordered by its text, but it equals nothing, another `NaN` and itself included (decided on #3250), so
an `<indexOf>` never finds it and a `<tally>` doesn't count it. Points and vectors sort as they are, and an
`<indexOf>` compares them whole, as `=` does; a `<searchSorted>` can't search among them, an error at
it (`searchSorted.place`). Objects and content have nothing to compare, so a
`<sort>` of them needs `sortByProp`, and without it is an error at load. An `<m>` is content, not
a math: to sort it with maths, write `<math><m>…</m></math>`.

**An input written as an item is an error** at load, at the input: it is shown where it is
written, and a list shows no children. The item shows `＿`, and the error box follows the list
(DIAGNOSTICS-2.5). Write it outside with a name and put `$name` in the list. This holds for every
tag that reads its children rather than showing them (REFERENCES-1.3).

**Examples.**

| Written                                                                                                                                                | Result                                                                                       |
| ------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------- |
| `<sort><number>3</number><math>2.5</math><integer>1</integer></sort>`                                                                                  | shows `1, 2.5, 3`                                                                            |
| `<sort><math>b</math><number>10</number><math>a</math><math>2</math></sort>`                                                                           | shows `2, 10, a, b`                                                                          |
| `<sort><number>3</number><text>a</text></sort><p>c</p>`                                                                                                | shows an error box, then `c`; an error at the `<sort>` (today `e0076`)                       |
| `<sort type="number">3 2 <text>5</text></sort>`                                                                                                        | shows `2, 3, 5`                                                                       |
| `<sum><number>1</number> <text>5</text></sum>`                                                                                                         | shows `6`                                                                             |
| `<list name="a">5 1</list><list name="b">3</list><sort>$a $b</sort>`                                                                                   | shows `5, 1 3 1, 3, 5`                                                                |
| `<shuffle><group><math>1</math><math>2</math></group><group><math>1</math><math>2</math></group><group><math>1</math><math>2</math></group></shuffle>` | shows `1 2, 1 2, 1 2`, in every variant                                               |
| `<sort><group><math>1</math><math>2</math></group><math>3</math></sort>`                                                                               | shows an error box; an error at the `<sort>` (today `e0077`)                                 |
| `<count><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></count>`                                               | shows `2`                                                                             |
| `<sum><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></sum>`                                                   | shows an error box; an error at the `<sum>`                                                  |
| `<sort><p>b</p><p>a</p></sort>`                                                                                                                        | shows an error box; an error at the `<sort>` (today `e0080`, suggesting `sortByProp="text"`) |
| `<sort sortByProp="text"><p>b</p><p>a</p></sort>`                                                                                                      | shows `a b`                                                                                  |
| `<sort>$nothing 3 1</sort>`                                                                                                                            | shows `1, 3, ＿` and an error box; an error at `$nothing`                                    |
| `<list><mathInput/></list>`                                                                                                                            | shows `＿` and an error box; an error at `<mathInput/>` (today `e0100`)                       |
| `<mathInput name="mi" prefill="2"/><list>$mi 1</list>`                                                                                                 | shows `[2] 2, 1`                                                                      |
| `<list name="l"><text>a</text> $k[1]</list><list name="k"><math>1</math> $l[1]</list>`                                                                  | two error boxes; an error at each list, each holding a text and a math                |
| `<graph><list name="l"><rectangle/><triangle/></list></graph><p>$l[2].numVertices</p>`                                                                  | shows `[graph] 3`: a list of polygons                                                         |
| `<graph><list name="l"><rectangle width="4"/><triangle/></list></graph><p>$l[1].width</p>`                                                              | shows `[graph]` and an error box; an error at `$l[1].width`                                   |
| `<graph><list><point>(1,2)</point><line through="(0,0) (1,1)"/></list></graph><p>c</p>`                                                              | shows `[graph]`, an error box, then `c`; an error at the `<list>` (today `e0076`): a point and a line have no common tag |
| `<list name="k"><math><bogus/></math> 3</list><list>$k <text>a</text></list>`                                                                           | an error at `<bogus/>`, and at the second list: `$k` is a list of maths               |

**Exceptions.** How plain text in a `<sort>` is typed: TYPES-2.6. How text is cut into items:
LISTS-1.6. A list's own `type`, and the entries of another type it reads: LISTS-2.8.
Points among vectors: LISTS-2.10. A list as an item of a list: LISTS-2.11.

**Why.** Sorting `10` and `a` together, or a `<p>` by nothing, gives an order nobody asked for;
one type is what makes an index, a property after an item and a sort mean one thing.
Every list operator acts as a `<list>` does, so an author reasons one way for every tag: a
`type`, written or known to the tag, converts, as on a `<list>`, and with none the items decide.

**Related.** LISTS-1.8, LISTS-2.8, LISTS-2.11, TYPES-1.1, TYPES-2.6, REPEATS-2.1, CHOICES-1.5.

**Status.** Known violations: #2569 (a `copy` with another `type` and a wrapper of several the
DoenetML doesn't reveal are not checked at load; text beside a reference isn't read as its type;
`e0077`'s suggested `<collect>` names one tag), #4190 (the JavaScript core reads a wrapper of
several, and an iteration of several, as its components in `<count>`, `<indexOf>`, `<searchSorted>`,
`<tally>`, `<sum>` and the other operators that compute over a list), #2581 (a `<math>` whose
content doesn't parse is a blank with no diagnostic), #2857 (the JavaScript core: an input written
as an item shows its error box in the item's place, not `＿` with the box after the list), #3312 (a
list of groups of several shows no commas between its items), #4391 (the JavaScript core: a `type`
written on a `<sort>`, `<shuffle>`, `<sortIndices>`, `<indexOf>`, `<tally>` or `<argMin>` doesn't
convert an item of another type), #4397 (the JavaScript core, in an `<indexOf>`, `<searchSorted>`,
`<argMin>` or `<argMax>`: items of two types with no `type` written are no error), #4617 and #4618
(two lists of different types reading each other's entries: the JavaScript core reports only the
first, the cells core neither), #4619 (the JavaScript core: a list holding an item in error, beside
a text, is no type mix), #4719 (both cores read an entry's property from the tag written, not the
list's type: a rectangle's `width` beside a `<polygon>` or a `<triangle>`), #4717 (the cells core
refuses a `<sort>` of a referenced list of objects), #5150 (the cells core: a reference to a
`<matrixInput>` in a list or a sort is an error), #5151 (the cells core: a `<matrix>` beside a
number or a math is no error), #5328 (an `<indexOf>` or a `<searchSorted>` among points: the
JavaScript core finds one by its first coordinate, and the cells core refuses the `<indexOf>`), #5594
(the cells core: a `<latex>` beside a text, or a reference to an `<m>` beside a paragraph, is a type
mix), #5690 (the cells core: an item of a `<sort type="number">` or a `<shuffle type="number">`
written as a formula is a wrong number), #5730 (the cells core: a `<group>` or a `<select>` holding
one reference is an item of another type in a list with no `type`), #5762 (the JavaScript core: two lists beside a written `type` are a blank),
#5763 (a single number written as text beside a point, a vector or a boolean in a `<sort>`), #5764, #5765 and
#5769 (the cells core: objects or content of two types with no error, and a shuffle of polygons that is one), #5768
(an empty `sortByProp` with no warning). Open: which tags are built on
which (#3867).

**Cases.**

```yaml case
name: a math whose value isn't a real number, such as i, has no numerical value, so it goes after the numbers
doenetML: |
    <setup><list name="b">1 i 9</list><list name="c">1 9 i</list></setup>
    <p><sort>3 i 1</sort>|<sort>$b</sort></p>
    <p><searchSorted target="4">1 i 9</searchSorted> <searchSorted target="4"><math>1</math><math>i</math><math>9</math></searchSorted> <searchSorted target="4">$b</searchSorted> <searchSorted target="4">$c</searchSorted> <searchSorted target="4">1 9 i</searchSorted></p>
expect:
    shows: "1, 3, i|1, 9, i 0 0 0 2 2"
    diagnostics:
        - { level: warning, marks: <searchSorted target="4">1 i 9</searchSorted> }
        - { level: warning, marks: <searchSorted target="4"><math>1</math><math>i</math><math>9</math></searchSorted> }
        - { level: warning, marks: <searchSorted target="4">$b</searchSorted> }
```

```yaml case
name: a count counts a group of several once
doenetML: <count><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></count>
expect: { shows: "2" }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the group's components are counted: 4"
        fails:
            - "after the load: shows"
```

```yaml case
name: a sum can't add a group of several, an error at the sum
doenetML: <sum><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></sum>
expect:
    shows: "⟦⟧"
    diagnostics:
        - { level: error, marks: <sum><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></sum> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' maths are added: 10, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sum><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></sum>"'
```

```yaml case
name: a product or a mean can't use a group of several either, an error at the tag
doenetML: <p><product><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></product> <mean><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></mean></p>
expect:
    shows: "⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: <product><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></product> }
        - { level: error, marks: <mean><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></mean> }
expectedFailures:
    js:
        ref: "#4190"
        reason: "the groups' maths are used: 24 and 2.5, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<product><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></product>"'
            - 'after the load: no error at "<mean><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></mean>"'
```

```yaml case
name: integer, number and math are one type
doenetML: <sort><number>3</number><math>2.5</math><integer>1</integer></sort>
expect: { shows: "1, 2.5, 3" }
```

```yaml case
name: values with a numerical value come first, by value; the rest by text
doenetML: <sort><math>b</math><number>10</number><math>a</math><math>2</math></sort>
expect: { shows: "2, 10, a, b" }
```

```yaml case
name: a number and a text are an error at the sort
doenetML: <sort><number>3</number><text>a</text></sort><p>c</p>
expect:
    shows: ⟦e0076⟧ c
    diagnostics:
        - level: error
          marks: <sort><number>3</number><text>a</text></sort>
          quotes: [<number>, <text>]
          code: doenet-e0076
```

```yaml case
name: a type written on a sort converts an item of another type, as on a list
doenetML: <p><sort type="number">3 2 <text>5</text></sort></p><p><sort type="text"><text>b</text> <number>1</number></sort></p>
expect:
    shows: "2, 3, 5 1, b"
    diagnostics: []
expectedFailures:
    js:
        ref: "#4391"
        reason: "e0076 at each sort"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0076 at "<sort type=\"number\">3 2 <text>5</text></sort>"'
            - 'after the load: unexpected error doenet-e0076 at "<sort type=\"text\"><text>b</text> <number>1</number></sort>"'
```

```yaml case
name: a type written on a shuffle converts an item of another type
doenetML: <p><shuffle type="number"><number>3</number> <text>3</text></shuffle></p>
expect:
    shows: "3, 3"
    diagnostics: []
expectedFailures:
    js:
        ref: "#4391"
        reason: "e0076 at the shuffle"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0076 at "<shuffle type=\"number\"><number>3</number> <text>3</text></shuffle>"'
```

```yaml case
name: a type written on the other list operators that take one converts an item of another type
doenetML: <p><sortIndices type="number"><number>3</number> <text>1</text> <number>2</number></sortIndices> | <indexOf target="5" type="number"><number>3</number> <text>5</text></indexOf> | <searchSorted target="4" type="number"><number>3</number> <text>5</text></searchSorted> | <tally type="number"><number>3</number> <text>3</text> <number>4</number></tally> | <argMin type="number"><number>3</number> <text>1</text></argMin> | <argMax type="number"><number>3</number> <text>5</text></argMax></p>
expect:
    shows: "2, 3, 1 | 2 | 2 | 2, 1 | 2 | 2"
    diagnostics: []
expectedFailures:
    js:
        ref: "#4391"
        reason: "e0076 at the sortIndices and the tally; the indexOf gives 0 and the argMin 1"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0076 at "<sortIndices type=\"number\">'
            - 'after the load: unexpected error doenet-e0076 at "<tally type=\"number\">'
```

```yaml case
name: with no type written, items of two types are an error at the other tags that compare values
doenetML: <p><sortIndices><number>3</number> <text>1</text> <number>2</number></sortIndices> | <indexOf target="5"><number>3</number> <text>5</text></indexOf> | <searchSorted target="4"><number>3</number> <text>5</text></searchSorted> | <tally><number>3</number> <text>3</text> <number>4</number></tally> | <argMin><number>3</number> <text>1</text></argMin> | <argMax><number>3</number> <text>5</text></argMax></p>
expect:
    shows: "⟦e0076⟧ | ⟦e0076⟧ | ⟦e0076⟧ | ⟦e0076⟧ | ⟦e0076⟧ | ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <sortIndices><number>3</number> <text>1</text> <number>2</number></sortIndices>, code: doenet-e0076 }
        - { level: error, marks: <indexOf target="5"><number>3</number> <text>5</text></indexOf>, code: doenet-e0076 }
        - { level: error, marks: <searchSorted target="4"><number>3</number> <text>5</text></searchSorted>, code: doenet-e0076 }
        - { level: error, marks: <tally><number>3</number> <text>3</text> <number>4</number></tally>, code: doenet-e0076 }
        - { level: error, marks: <argMin><number>3</number> <text>1</text></argMin>, code: doenet-e0076 }
        - { level: error, marks: <argMax><number>3</number> <text>5</text></argMax>, code: doenet-e0076 }
expectedFailures:
    js:
        ref: "#4397"
        reason: "no error at the indexOf, the searchSorted, the argMin and the argMax: 0, 2, 1, 2"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<indexOf target=\"5\"><number>3</number> <text>5</text></indexOf>"'
            - 'after the load: no error at "<searchSorted target=\"4\"><number>3</number> <text>5</text></searchSorted>"'
            - 'after the load: no error at "<argMin><number>3</number> <text>1</text></argMin>"'
            - 'after the load: no error at "<argMax><number>3</number> <text>5</text></argMax>"'
```

```yaml case
name: a tag that does arithmetic reads a text among its numbers as a number, with no error
doenetML: <p><sum><number>1</number> <text>5</text></sum> <product><number>2</number> <text>5</text></product> <mean><number>1</number> <text>5</text></mean> <min><number>7</number> <text>5</text></min> <max><number>1</number> <text>5</text></max> <variance><number>1</number> <text>3</text> <number>5</number></variance> <standardDeviation><number>1</number> <text>3</text> <number>5</number></standardDeviation> <cumulativeSum><number>1</number> <text>5</text></cumulativeSum></p>
expect:
    shows: "6 10 3 5 5 4 2 1, 6"
    diagnostics: []
```

```yaml case
name: a boolean among a sum's items is an error at it, with a blank there, as in a list of maths
doenetML: <setup><boolean name="b">true</boolean></setup><p><sum>1 $b</sum> | <sum><number>1</number> <boolean>true</boolean></sum></p>
expect:
    shows: "1 + ＿ ⟦⟧ | 1 + ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $b }
        - { level: error, marks: <boolean>true</boolean> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'no error at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
```

```yaml case
name: a point among the items of a sum, a mean and a max is a tuple, as in a list of maths
doenetML: <p><sum>1 <point>(1,2)</point></sum> | <mean>1 <point>(1,2)</point></mean> | <max>1 <point>(1,2)</point></max></p>
expect:
    shows: "1 + ( 1, 2 ) | \\frac{1 + ( 1, 2 )}{2} | \\operatorname{max}( 1, ( 1, 2 ) )"
    diagnostics: []
```

```yaml case
name: a median reads a text among its numbers as a number
doenetML: <p><median><number>1</number> <text>2</text> <number>9</number></median></p>
expect:
    shows: "2"
    diagnostics: []
```

```yaml case
name: "each tag whose value is a math or a number is of one type with a math"
doenetML: |
    <setup><function name="f">x^2</function><math name="s">3x</math></setup>
    <p><list name="l"><math>x</math> <number>8</number> <integer>3</integer> <coords>(1,2)</coords> <evaluate function="$f" input="3"/> <extractMath type="operand" operandNumber="1">$s</extractMath> <electronConfiguration>1s^2</electronConfiguration></list></p>
    <p><list name="k"><math>x</math> <abs>-1</abs> <ceil>1.5</ceil> <floor>1.5</floor> <round>2.4</round> <sign>-2</sign> <setSmallToZero>10^(-20)</setSmallToZero> <mod>7 3</mod> <gcd>4 6</gcd> <lcm>4 6</lcm> <clampNumber>5</clampNumber> <wrapNumberPeriodic lowerValue="0" upperValue="5">7</wrapNumberPeriodic></list></p>
    <p><list name="m"><math>x</math> <count>1 2</count> <sum>1 2</sum> <product>2 3</product> <mean>1 3</mean> <median>1 2 3</median> <min>1 2</min> <max>1 2</max> <argMin>1 3</argMin> <argMax>1 3</argMax> <variance>1 2 3</variance> <standardDeviation>1 2 3</standardDeviation></list></p>
    <p name="p">$l.numItems $k.numItems $m.numItems</p>
expect:
    showsOf:
        - { name: l, shows: "x, 8, 3, (1, 2), 9, 3, 1s^{2}" }
        - { name: k, shows: "x, 1, 2, 1, 2, -1, 0, 1, 2, 12, 1, 2" }
        - { name: m, shows: "x, 2, 3, 6, 2, 2, 1, 2, 1, 2, 1, 1" }
        - { name: p, shows: "7 12 12" }
```

```yaml case
name: "each tag whose value is a text is of one type with a text, in a list and in a sort"
doenetML: |
    <p><list name="l"><text>a</text> <latex>x^2</latex> <pluralize basedOnNumber="2">cat</pluralize> <intComma>123</intComma> <extractMathOperator><math>x+1</math></extractMathOperator></list></p>
    <p name="p">$l.numItems</p><p name="q"><sort><latex>b</latex> <latex>a</latex> <text>c</text></sort></p>
expect:
    showsOf:
        - { name: l, shows: "a, x^2, cats, 123, +" }
        - { name: p, shows: "5" }
        - { name: q, shows: "a, b, c" }
expectedFailures:
    cells:
        ref: "#5594"
        reason: "an error of several types at each"
        fails:
            - 'after the load: l shows'
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"l\"><text>a</text> <latex>'
            - 'after the load: unexpected error doenet-e0076 at "<sort><latex>'
```

```yaml case
name: "each tag whose value is a boolean is of one type with a boolean"
doenetML: |
    <setup><boolean name="t">true</boolean><boolean name="n">false</boolean></setup>
    <p><list name="l"><boolean>true</boolean> <and>$t $n</and> <or>$t $n</or> <not>$t</not> <xor>$t $n</xor> <iff>$t $n</iff> <implies>$t $n</implies> <isBetween limits="0 2">1</isBetween> <isInteger>1.5</isInteger> <isNumber>1</isNumber> <isBlank><math/></isBlank> <matchesPattern pattern="x">x</matchesPattern> <hasSameFactoring><math>x</math><math>x</math></hasSameFactoring></list></p>
    <p name="p">$l.numItems</p>
expect:
    showsOf:
        - { name: l, shows: "true, false, true, false, true, false, false, true, false, true, true, true, true" }
        - { name: p, shows: "13" }
```

```yaml case
name: "content of different tags is one type"
doenetML: |
    <div><list name="l"><p>a</p><div>b</div><em>c</em><m>x</m><me>y</me><label>d</label><aside><p>e</p></aside><graph/></list></div>
    <p name="p">$l.numItems</p>
expect: { showsOf: [{ name: p, shows: "8" }] }
```

```yaml case
principle: REFERENCES-1.2
name: "a reference to an m or to a label, and a displayDoenetML, are content beside a paragraph"
doenetML: |
    <setup><m name="f">x</m><label name="lb">b</label></setup>
    <div><list name="l"><p>a</p>$f $lb</list></div><div><list name="k"><p>a</p><displayDoenetML><p>b</p></displayDoenetML></list></div>
    <p name="p">$l.numItems $k.numItems</p>
expect: { showsOf: [{ name: p, shows: "3 2" }] }
expectedFailures:
    cells:
        ref: "#5594"
        reason: "an error of several types at each list"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"l\"><p>a</p>$f $lb</list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"k\"><p>a</p><displayDoenetML>'
```

```yaml case
name: "a sequence of letters and a selection of letters are texts, and a sequence of numbers is of one type with a math"
doenetML: |
    <p><list name="l"><text>q</text> <sequence type="letters" length="3"/> <selectFromSequence type="letters" from="b" to="b"/></list></p>
    <p><list name="k"><math>x</math> <sequence length="3"/></list></p><p name="p">$l[2] $l.numItems $k.numItems</p>
expect:
    showsOf:
        - { name: l, shows: "q, a, b, c, b" }
        - { name: k, shows: "x, 1, 2, 3" }
        - { name: p, shows: "a 5 4" }
```

```yaml case
name: "a reference to a sort of points is its points: beside a point they are of one type, and beside a text an error"
doenetML: |
    <setup><sort name="s" sortByProp="x"><point>(3,4)</point><point>(1,2)</point></sort></setup>
    <p name="p"><list name="l" type="point">$s</list>|<list name="k">$s <point>(5,6)</point></list>|$l.numItems|$k[2].x</p><p name="q"><list>$s <text>a</text></list></p>
expect:
    showsOf:
        - { name: p, shows: "(1, 2), (3, 4)|(1, 2), (3, 4), (5, 6)|2|3" }
        - { name: q, shows: "⟦e0076⟧" }
    diagnostics: [{ level: error, marks: <list>$s <text>a</text></list>, code: doenet-e0076 }]
```

```yaml case
# Pinning: that nothing is said of an item with no numerical value (`absent`), which a summaryStatistics
# leaves out (summaryStatistics.missing).
name: a summaryStatistics reads a text among its numbers as a number, and leaves out one that reads as none
doenetML: <setup><summaryStatistics name="n">72 91 65 <text>88</text></summaryStatistics><summaryStatistics name="a">72 91 65 <text>absent</text></summaryStatistics></setup><p>$n.count $n.sum | $a.count $a.sum</p>
expect:
    shows: "4 316 | 3 228"
    diagnostics: []
```

```yaml case
# Pinning: no statement decides what an item with no numerical value becomes; both cores keep `abc`
# in the expression of a sum, a mean, a min, a max and a cumulativeSum, as the math `a b c`. A
# summaryStatistics leaves it out (summaryStatistics.missing), and that nothing is said of it is pinned too.
name: a text that reads as no number is kept in a sum's expression, and a summaryStatistics leaves it out
doenetML: <setup><summaryStatistics name="s"><number>1</number> <text>abc</text></summaryStatistics></setup><p><sum><number>1</number> <text>abc</text></sum> | <mean><number>1</number> <text>abc</text></mean> | <min><number>7</number> <text>abc</text></min> | <max><number>1</number> <text>abc</text></max> | <cumulativeSum><number>1</number> <text>abc</text></cumulativeSum> | $s.count $s.sum $s.mean</p>
expect:
    shows: "1 + a b c | \\frac{1 + a b c}{2} | \\operatorname{min}( 7, a b c ) | \\operatorname{max}( 1, a b c ) | 1, 1 + a b c | 1 1 1"
    diagnostics: []
```

```yaml case
principle: DIAGNOSTICS-1.1
name: a sort of two types in a case not shown is an error at load
doenetML: <booleanInput name="b"/><conditionalContent><case condition="$b"><p><sort><number>3</number><text>a</text></sort></p></case></conditionalContent><p>shown</p>
expect:
    shows: "[false] ⟦e0076⟧ shown"
    diagnostics:
        - { level: error, marks: <sort><number>3</number><text>a</text></sort>, code: doenet-e0076 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no box at the place of a case not shown"
        fails:
            - "after the load: shows"
```

```yaml case
name: lists in a sort sort together
doenetML: <list name="a">5 1</list><list name="b">3</list><sort>$a $b</sort>
expect: { shows: "5, 1 3 1, 3, 5" }
```

```yaml case
name: a shuffle moves a group of several whole
doenetML: <shuffle><group><math>1</math><math>2</math></group><group><math>1</math><math>2</math></group><group><math>1</math><math>2</math></group></shuffle>
variants: [1, 2, 3]
expect: { shows: "1 2, 1 2, 1 2" }
```

```yaml case
name: a shuffle moves groups, a repeat's iterations of two and references to groups whole, and another variant draws another order
doenetML: |
    <setup><group name="g1"><text>a</text> <text>b</text></group><group name="g2"><text>c</text> <text>d</text></group></setup>
    <p><shuffle name="sh"><group><math>1</math> <math>2</math></group><group><math>3</math> <math>4</math></group><group><math>5</math> <math>6</math></group></shuffle></p>
    <p>$sh.numItems [$sh[1]]</p>
    <p><shuffle name="r"><repeat for="1 2 3" valueName="v"><math>$v</math> <number>$v+10</number></repeat></shuffle></p>
    <p><shuffle name="sh2">$g1 $g2</shuffle></p><p>$r.numItems $sh2.numItems</p>
expect: { shows: "«a» «b», «c» «d», «e» «f» 3 [«a» «b»] «g» «h», «i» «j», «k» «l» «m» «n», «o» «p» 3 2" }
steps:
    - do: load
      variant: 2
      expect: { shows: "«≠a» «b2», «c2» «d2», «e2» «f2» 3 [«≠a» «b2»] «g2» «h2», «i2» «j2», «k2» «l2» «m2» «n2», «o2» «p2» 3 2" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a bare index into a shuffle of groups is refused (cells-unsupported)"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-unsupported at "$sh[1]"'
            - 'after step 1 (load): shows'
            - 'after step 1 (load): unexpected error cells-unsupported at "$sh[1]"'
```

```yaml case
name: a list of groups of several shows commas between its items
doenetML: <list><group><math>1</math><math>x</math></group><group><math>1</math><math>x</math></group></list>
expect: { shows: "1 x, 1 x" }
expectedFailures:
    js:
        ref: "#3312"
        reason: "no commas between the groups: `1x1x`"
        fails:
            - "after the load: shows"
```

```yaml case
name: a sort of a group of several is an error
doenetML: <sort><group><math>1</math><math>2</math></group><math>3</math></sort>
expect:
    shows: ⟦e0077⟧
    diagnostics:
        - level: error
          marks: <sort><group><math>1</math><math>2</math></group><math>3</math></sort>
          code: doenet-e0077
```

```yaml case
principle: [VALUES-1.2, DIAGNOSTICS-2.3]
name: a sort of a repeat's iterations of several, or of groups of several by reference, extended or nested, is an error, and a reference to it a blank
doenetML: |
    <setup><group name="g"><math>3</math><math>4</math></group><group name="h"><math>1</math><math>2</math></group><group name="o"><math>3</math></group><group name="w" extend="$o"><math>4</math></group></setup>
    <p><sort name="s"><repeat for="1 2" valueName="v"><math>$v</math><math>2$v</math></repeat></sort></p><p>[$s]</p>
    <p><sort name="t">$g $h</sort></p><p>[$t]</p>
    <p><sort>$w</sort></p><p><sort><group><group><number>2</number><number>1</number></group><integer>5</integer></group></sort></p>
expect:
    shows: "⟦e0077⟧ [＿] ⟦e0077⟧ [＿] ⟦e0077⟧ ⟦e0077⟧"
    diagnostics:
        - level: error
          marks: <sort name="s"><repeat for="1 2" valueName="v"><math>$v</math><math>2$v</math></repeat></sort>
          quotes: [<repeat>]
          code: doenet-e0077
        - level: error
          marks: <sort name="t">$g $h</sort>
          quotes: [<group>]
          code: doenet-e0077
        - level: error
          marks: <sort>$w</sort>
          quotes: [<group>]
          code: doenet-e0077
        - level: error
          marks: <sort><group><group><number>2</number><number>1</number></group><integer>5</integer></group></sort>
          quotes: [<group>]
          code: doenet-e0077
```

```yaml case
principle: REPEATS-2.1
name: a repeat over a sort goes over its sorted items, references among them by their values, and over a group holding a group of one list, the list
doenetML: |
    <math name="a">3</math><math name="b">1</math>
    <setup><sort name="s1"><list>6 4</list><math>5</math></sort><sort name="s2"><math>0</math><sequence length="3"/></sort><sort name="s3"><math>$a</math><math>$b</math><math>5</math></sort><group name="g"><group><list>4 5</list></group></group></setup>
    <p><repeat for="$s1" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
    <p><repeat for="$s2" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
    <p><repeat for="$s3" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
    <p><repeat for="$g" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
expect: { shows: "3 1 (1,4), (2,5), (3,6) (1,0), (2,1), (3,2), (4,3) (1,1), (2,3), (3,5) (1,4), (2,5)" }
```

```yaml case
name: a sort of content needs sortByProp
doenetML: <sort><p>b</p><p>a</p></sort>
expect:
    shows: ⟦e0080⟧
    diagnostics:
        - {
              level: error,
              marks: <sort><p>b</p><p>a</p></sort>,
              code: doenet-e0080,
          }
```

```yaml case
name: a sort of content by its text
doenetML: <sort sortByProp="text"><p>b</p><p>a</p></sort>
expect: { shows: a b }
```

```yaml case
principle: VALUES-1.2
name: a blank is kept and sorted last
doenetML: <sort>$nothing 3 1</sort>
expect:
    shows: 1, 3, ＿ ⟦e0104⟧
    diagnostics:
        - { level: error, marks: $nothing, code: doenet-e0104 }
```

```yaml case
name: an input written as an item is an error
doenetML: <list><mathInput/></list>
expect:
    shows: ＿ ⟦e0100⟧
    diagnostics:
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "the error box takes the item's place, with no `＿`: `⟦e0100⟧`"
        fails:
            - "after the load: shows"
```

```yaml case
name: a reference to an input is its value
doenetML: <mathInput name="mi" prefill="2"/><list>$mi 1</list>
expect: { shows: "[2] 2, 1" }
```

```yaml case
principle: REFERENCES-1.3
name: a reference to a text input, a boolean input or a slider in a sort is its value, sorted with the items beside it
doenetML: <textInput name="t" prefill="b"/><booleanInput name="bi" prefill="true"/><slider name="sl" from="1" to="5" initialValue="4"/><p><sort>$t<text>a</text> c</sort></p><p><sort>$bi<boolean>false</boolean></sort></p><p><sort>$sl<number>2</number></sort></p>
expect: { shows: "[b] [true] a, b, c false, true 2, 4" }
steps:
    - do: typeText
      name: t
      value: "d"
      expect: { shows: "[d] [true] a, c, d false, true 2, 4" }
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "[d] [false] a, c, d false, false 2, 4" }
    - do: slide
      name: sl
      to: 1
      expect: { shows: "[d] [false] a, c, d false, false 1, 2" }
```

```yaml case
principle: DIAGNOSTICS-2.3
name: a math input written in a sort is an error at the input, and its item a blank
doenetML: <p><sort><mathInput prefill="3"/> 1</sort></p><p>end</p>
expect:
    shows: "1, ＿ ⟦e0100⟧ end"
    diagnostics:
        - level: error
          marks: <mathInput prefill="3"/>
          quotes: [<mathInput>, <sort>]
          code: doenet-e0100
expectedFailures:
    js:
        ref: "#2857"
        reason: "the error box takes the item's place, with no `＿`: `⟦e0100⟧ 1`"
        fails:
            - "after the load: shows"
```

```yaml case
name: "text a sort makes from its sugar is maths, so a text beside it in a list is another type"
doenetML: <sort name="so">3 1 2</sort><p><list>$so <text>hi</text></list></p>
expect:
    shows: "1, 2, 3 ⟦e0076⟧"
    diagnostics:
        - {
              level: error,
              marks: <list>$so <text>hi</text></list>,
              code: doenet-e0076,
          }
```

```yaml case
name: "a shuffle's type makes texts of its sugar, which a text joins and a math doesn't"
doenetML: <shuffle name="sh" type="text">b a</shuffle><p><list>$sh <text>c</text></list></p><p><list>$sh <math>1</math></list></p>
expect:
    shows: "«s» «s», c ⟦e0076⟧"
    diagnostics:
        - {
              level: error,
              marks: <list>$sh <math>1</math></list>,
              code: doenet-e0076,
          }
```

```yaml case
name: "an index into a sort or shuffle is one of its items, in a list"
doenetML: <sort name="so">3 1 2</sort><shuffle name="sh"><math>x</math><math>y</math></shuffle><sort name="tu">(3,4) (1,2)</sort><p><list>$so[2] $so[3]</list></p><p><list>$sh[1] <math>z</math></list></p><p><list>$tu[1] $tu[2]</list></p>
expect:
    shows: "1, 2, 3 «a», «b» (1, 2), (3, 4) 2, 3 «a», z (1, 2), (3, 4)"
```

```yaml case
name: "an index into numbers and maths is a math, whichever is first"
doenetML: <math name="m">x</math><sort name="so">3 $m 2</sort><shuffle name="sh"><number>1</number><math>y</math></shuffle><p><list>$so[3]</list></p><p><list>$sh[1] $sh[2]</list></p>
variants: [1, 2]
expect:
    shows: "x 2, 3, x «a», «b» x «a», «b»"
```

```yaml case
name: "an index into a select of numbers and maths is a math"
doenetML: <select name="sel" numToSelect="2"><option><number>1</number></option><option><math>z</math></option></select><p><list>$sel[1] $sel[2]</list></p>
variants: [1, 2]
expect:
    shows: "«a», «b» «a», «b»"
```

```yaml case
name: "an index into a select of a text and a math is an error at the reference, in a list"
doenetML: <select name="sel" numToSelect="2"><option><text>a</text></option><option><math>x</math></option></select><p><list>$sel[1]</list></p>
variants: [1, 2]
expect:
    shows: "«a», «b» ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$sel[1]", code: doenet-w0213 }
expectedFailures:
    js:
        ref: "#3874"
        reason: "a warning at the reference (w0213), and the list reads the pick as a math"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "$sel[1]"'
            - 'after the load (variant 1): unexpected warning doenet-w0213 at "$sel[1]"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "$sel[1]"'
            - 'after the load (variant 2): unexpected warning doenet-w0213 at "$sel[1]"'
```

```yaml case
principle: DIAGNOSTICS-2.3
name: "an index into a sort is one of its items in a sort too"
doenetML: <sort name="so">3 1 2</sort><p><sort>$so[2] <text>hi</text></sort></p>
expect:
    shows: "1, 2, 3 ⟦e0076⟧"
    diagnostics:
        - {
              level: error,
              marks: "<sort>$so[2] <text>hi</text></sort>",
              quotes: [<sort>],
              code: doenet-e0076,
          }
```

```yaml case
principle: LISTS-1.4
name: "a number, a math and an integer with its own display sort by value; a text beside a number is an error"
doenetML: <p><sort><number>3</number><math>2.5</math><number displayDigits="1">1.23</number></sort></p><p><sort><text>b</text><number>3</number></sort></p>
expect:
    shows: "1, 2.5, 3 ⟦e0076⟧"
    diagnostics:
        - {
              level: error,
              marks: <sort><text>b</text><number>3</number></sort>,
              code: doenet-e0076,
          }
```

```yaml case
name: i has no real value, so it goes after the numbers, and equal values keep the order written, in each tag that orders, through a reload
doenetML: |
    <p><sort>3 i 2 1</sort> | <sortIndices>3 i 2 1</sortIndices> | <argMax>1 i 3</argMax> | <indexOf target="i">1 i 3</indexOf> | <searchSorted target="2">1 3 i</searchSorted></p>
    <p><sortIndices>2 4/2 x 2</sortIndices> | <sort>2 4/2 x 2</sort> | <argMin>4/2 2 x</argMin> | <argMax>x 4/2 2</argMax></p>
expect: { shows: "1, 2, 3, i | 4, 3, 1, 2 | 2 | 2 | 2 1, 2, 4, 3 | 2, \\frac{4}{2}, 2, x | 1 | 1" }
steps:
    - { do: reload, expect: { shows: "1, 2, 3, i | 4, 3, 1, 2 | 2 | 2 | 2 1, 2, 4, 3 | 2, \\frac{4}{2}, 2, x | 1 | 1" } }
```

```yaml case
principle: [tally.categories, indexOf.first-position]
name: values compare pair by pair, by value when both have one, by text when neither has, whatever else is among the items, through a reload
doenetML: |
    <p><indexOf target="0.5">1/2 x</indexOf> <indexOf target="0.5">1/2 3</indexOf> <indexOf target="4/2">1 2 x</indexOf> <searchSorted target="4/2">1 2 x</searchSorted> <indexOf target="x">1/2 x</indexOf></p>
    <p><tally>1/2 0.5 x</tally> | <tally categories="x 1">x 1 x</tally> | <tally categories="0.5 x">1/2 x x</tally> | <tally type="text" categories="1 x">1 x 1.0</tally></p>
expect:
    shows: "1 1 2 2 2 2, 1 | 2, 1 | 1, 2 | 1, 1"
    diagnostics:
        - { level: info, marks: <tally type="text" categories="1 x">1 x 1.0</tally>, code: doenet-i0050 }
steps:
    - do: reload
      expect:
          shows: "1 1 2 2 2 2, 1 | 2, 1 | 1, 2 | 1, 1"
          diagnostics:
              - { level: info, marks: <tally type="text" categories="1 x">1 x 1.0</tally>, code: doenet-i0050 }
```

```yaml case
principle: [VALUES-1.2, tally.categories, searchSorted.place]
name: a blank equals nothing, another blank and itself included, is in no category, and goes after every other value, blanks in the order written, through a reload
doenetML: |
    <setup><math name="e"/><math name="ab">a + $e</math><tally name="t1">$e $e x</tally></setup>
    <mathInput name="mi"/>
    <p name="pi"><indexOf target="$e">$e y</indexOf> <indexOf target="$mi">$mi y</indexOf> <indexOf target="$ab">$ab y</indexOf> <indexOf target="y $e">$e y</indexOf></p>
    <p name="pt">$t1 | $t1.categories | <tally>$e $ab $ab</tally></p>
    <p name="pc"><tally categories="$e">x $e</tally> | <tally categories="x $e">x $e x</tally> | <tally categories="$e $e">$e</tally></p>
    <p name="ps1"><searchSorted target="$e" side="right" allowUnsorted>$ab 1 $e</searchSorted></p>
    <p name="ps2"><searchSorted target="1" side="right">1 1 $e</searchSorted></p>
    <p name="po1"><sort>$ab 1 $e a</sort> | <sortIndices>$ab 1 $e a</sortIndices> | <sort>$ab b</sort></p>
    <p name="po2"><sortIndices>$e $ab x b</sortIndices></p>
expect:
    showsOf:
        - { name: pi, shows: "0 0 0 2, 0" }
        - { name: pt, shows: "1 | x |" }
        - { name: pc, shows: "0 | 2, 0 | 0, 0" }
        - { name: ps1, shows: "0" }
        - { name: ps2, shows: "3" }
        - { name: po1, shows: "1, a, a + ＿, ＿ | 2, 4, 1, 3 | b, a + ＿" }
        - { name: po2, shows: "4, 3, 1, 2" }
    diagnostics:
        - { level: info, marks: '<tally categories="$e">x $e</tally>', code: doenet-i0050 }
        - { level: info, marks: '<tally categories="x $e">x $e x</tally>', code: doenet-i0050 }
        - { level: info, marks: '<tally categories="$e $e">$e</tally>', code: doenet-i0050 }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: pi, shows: "0 0 0 2, 0" }
              - { name: pt, shows: "1 | x |" }
              - { name: pc, shows: "0 | 2, 0 | 0, 0" }
              - { name: ps1, shows: "0" }
              - { name: ps2, shows: "3" }
              - { name: po1, shows: "1, a, a + ＿, ＿ | 2, 4, 1, 3 | b, a + ＿" }
              - { name: po2, shows: "4, 3, 1, 2" }
          diagnostics:
              - { level: info, marks: '<tally categories="$e">x $e</tally>', code: doenet-i0050 }
              - { level: info, marks: '<tally categories="x $e">x $e x</tally>', code: doenet-i0050 }
              - { level: info, marks: '<tally categories="$e $e">$e</tally>', code: doenet-i0050 }
expectedFailures:
    js:
        ref: "#1965, #4537"
        reason: "a blank target is placed past the end, 2, and a sortIndices whose first item is a blank reference drops an item"
        fails:
            - 'after the load: ps1 shows'
            - 'after the load: po2 shows'
            - 'after step 1 (reload): ps1 shows'
            - 'after step 1 (reload): po2 shows'
    cells:
        ref: "#1965"
        reason: "a target of a value and a blank is refused"
        fails:
            - 'after the load: pi shows'
            - 'after the load: unexpected error cells-unsupported at "<indexOf target=\"y $e\">$e y</indexOf>"'
            - 'after step 1 (reload): pi shows'
            - 'after step 1 (reload): unexpected error cells-unsupported at "<indexOf target=\"y $e\">$e y</indexOf>"'
```

```yaml case
principle: [VALUES-2.3, tally.counts]
name: a number with no value is NaN, which has no numerical value, so it is ordered by its text, and equals nothing, another NaN included; a number made from a blank is a blank, through a reload
doenetML: |
    <setup><math name="e"/><number name="n">x</number><number name="m">$e</number></setup>
    <p name="po"><sort>x $n 1</sort> | <sort>$n x 1 $e</sort> | <sortIndices>x $n 1</sortIndices></p>
    <p name="pm"><sort>$m 2 $n 1</sort></p>
    <p name="pi"><indexOf target="$n">$n y</indexOf> <indexOf target="$n">1 $n</indexOf></p>
    <p name="pb"><indexOf target="$m">$m y</indexOf></p>
    <p name="pa"><argMin>$n x 1</argMin> <argMax>$n x 1</argMax></p>
    <p name="ps"><searchSorted target="2">1 $n x</searchSorted></p>
    <p name="pt"><tally categories="$n">$n $n 1</tally></p>
expect:
    showsOf:
        - { name: po, shows: "1, NaN, x | 1, NaN, x, ＿ | 3, 2, 1" }
        - { name: pm, shows: "1, 2, NaN, ＿" }
        - { name: pi, shows: "0 0" }
        - { name: pb, shows: "0" }
        - { name: pa, shows: "3 2" }
        - { name: ps, shows: "2" }
        - { name: pt, shows: "0" }
    diagnostics:
        - { level: info, marks: '<tally categories="$n">$n $n 1</tally>', code: doenet-i0050 }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: po, shows: "1, NaN, x | 1, NaN, x, ＿ | 3, 2, 1" }
              - { name: pm, shows: "1, 2, NaN, ＿" }
              - { name: pi, shows: "0 0" }
              - { name: pb, shows: "0" }
              - { name: pa, shows: "3 2" }
              - { name: ps, shows: "2" }
              - { name: pt, shows: "0" }
          diagnostics:
              - { level: info, marks: '<tally categories="$n">$n $n 1</tally>', code: doenet-i0050 }
expectedFailures:
    js:
        ref: "#4540, #3210"
        reason: "a number with no value is ordered as a blank, after x; a number made from a blank is NaN"
        fails:
            - 'after the load: po shows'
            - 'after the load: pm shows'
            - 'after the load: pa shows'
            - 'after the load: ps shows'
            - 'after the load: unexpected warning doenet-w0164 at "<searchSorted target=\"2\">1 $n x</searchSorted>"'
            - 'after step 1 (reload): po shows'
            - 'after step 1 (reload): pm shows'
            - 'after step 1 (reload): pa shows'
            - 'after step 1 (reload): ps shows'
            - 'after step 1 (reload): unexpected warning doenet-w0164 at "<searchSorted target=\"2\">1 $n x</searchSorted>"'
```

```yaml case
name: a number beside a text is an error in a tally and in a slider's markers, written there or in a group; words among the numbers of a tally written as text are maths
doenetML: |
    <p name="p1"><tally><number>1</number><text>a</text></tally></p><slider name="s1"><markers><number>1</number><text>a</text></markers></slider>
    <p name="p2"><tally><group><number>1</number><text>a</text></group></tally></p><p name="p3"><tally><group><number>1</number><number>2</number></group><text>a</text></tally></p><p name="p4"><tally>1 2 apple</tally></p><slider name="s2"><markers><group><number>1</number><text>a</text></group></markers></slider>
expect: { showsOf: [{ name: p1, shows: "⟦⟧" }, { name: p2, shows: "⟦⟧" }, { name: p3, shows: "⟦⟧" }, { name: p4, shows: "1, 1, 1" }], diagnostics: [{ level: error, marks: '<tally><group><number>1</number><number>2</number></group><text>a</text></tally>' }, { level: error, marks: '<tally><number>1</number><text>a</text></tally>' }, { level: error, marks: '<markers><number>1</number><text>a</text></markers>' }, { level: error, marks: '<tally><group><number>1</number><text>a</text></group></tally>' }, { level: error, marks: '<markers><group><number>1</number><text>a</text></group></markers>' }] }
```

```yaml case
name: an input among a sort's or a shuffle's items, or a repeat's, is an item of its value's type
principle: REPEATS-2.1
doenetML: |
    <choiceInput name="c1" preselectChoice="1"><choice>10</choice></choiceInput><slider name="sl" initialValue="3"/><slider name="st" type="text"><text>x</text></slider><choiceInput name="ci"><choice>x</choice></choiceInput><setup><number name="n">1</number></setup>
    <p name="p1"><sort>$c1<number>9</number></sort></p><p name="p2"><sort>$sl<number>2</number></sort></p><p name="p3"><shuffle>$st<text>x</text></shuffle></p><p name="p4"><repeat for="$ci $n" valueName="v">$v</repeat></p>
expect: { showsOf: [{ name: p1, shows: "⟦⟧" }, { name: p2, shows: "2, 3" }, { name: p3, shows: "x, x" }, { name: p4, shows: "⟦⟧" }], diagnostics: [{ level: error, marks: '<sort>$c1<number>9</number></sort>' }, { level: error, marks: 'for="$ci $n"' }] }
```

```yaml case
name: a reference to a slider or a choice input in a list is its value, whose type the list takes, also through an extend
doenetML: |
    <slider name="s"/><slider name="s2" extend="$s"/>
    <choiceInput name="ci" preselectChoice="1"><choice>red</choice><choice>green</choice></choiceInput>
    <choiceInput name="cm" preselectChoice="2"><choice><math>x</math></choice><choice><math>y</math></choice></choiceInput>
    <choiceInput name="ce" extend="$ci"/>
    <slider name="st" type="text"><text>a</text><text>b</text></slider>
    <p><list>$s 3</list> | <list>$ci</list> | <list>$ci blue</list> | <list>$cm 3</list> | <list>$ce</list> | <list>$st</list> | <list>$s2 3</list></p>
    <p><list>$ci <math>2</math></list></p>
    <p><list>$s2 <text>q</text></list></p>
expect:
    shows: "[red] [y] [red] 0, 3 | red | red, blue | y, 3 | red | a | 0, 3 ⟦e0076⟧ ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <list>$ci <math>2</math></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$s2 <text>q</text></list>, code: doenet-e0076 }
```

```yaml case
name: an input referenced in a list, a sort or a repeat's for is its value, and a choice input whose choice holds an entry of a list is read once that list is typed
doenetML: |
    <slider name="s"/><slider name="s2" extend="$s"/><mathInput name="mi" prefill="x"/>
    <p><list>$s2 3</list> | <sort>$s 3 1</sort> | <repeat for="$s 3" valueName="v"><number>$v+1</number></repeat> | <list>$mi 3</list> | <mathList>$mi 3</mathList></p>
    <p><list>$ci</list></p>
    <choiceInput name="ci" preselectChoice="1"><choice><math>$m[1]</math></choice></choiceInput>
    <list name="m">1 2</list>
expect:
    shows: "[x] 0, 3 | 0, 1, 3 | 1, 4 | x, 3 | x, 3 1 [1] 1, 2"
    diagnostics:
        - { level: warning, marks: <mathList>$mi 3</mathList>, code: doenet-w0267 }
```

```yaml case
name: a matrix input referenced in a list or a sort is one entry, its matrix
principle: [REFERENCES-1.11, LISTS-1.3]
doenetML: |
    <p name="p1"><list name="l">1 $mi</list></p><p name="p2"><sort>$mi 1</sort></p><p name="p3">$l.numItems</p>
    <matrixInput name="mi" prefill="(a,b)"/>
expect:
    showsOf:
        - { name: p1, shows: "1, \\begin{bmatrix} a \\ b \\end{bmatrix}" }
        - { name: p2, shows: "1, \\begin{bmatrix} a \\ b \\end{bmatrix}" }
        - { name: p3, shows: "2" }
expectedFailures:
    cells:
        ref: "#5150"
        reason: "an error at each reference, that it would make a list of lists, and a blank for the entry"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - 'after the load: unexpected error cells-list-of-lists at "$mi"'
```

```yaml case
name: an input written in a list, a typed list or a shuffle is an error at the input, naming both tags, its item a blank and the box after the list
principle: [REFERENCES-1.11, DIAGNOSTICS-2.3]
doenetML: |
    <slider name="s"/>
    <p name="p1"><list><slider/> <text>q</text></list></p>
    <p name="p2"><list><choiceInput><choice>red</choice></choiceInput></list></p>
    <p name="p3"><list name="l3"><mathInput prefill="x"/> 3</list> $l3.numItems</p>
    <p name="p4"><list type="text"><textInput/> a</list></p>
    <p name="p5"><numberList><slider/> 3</numberList></p>
    <p name="p6"><shuffle><textInput/></shuffle></p>
    <p name="p7"><list><booleanInput/> <matrixInput/></list></p>
    <p name="p8"><list><slider name="s2" extend="$s"/> 3</list></p>
expect:
    showsOf:
        - { name: p1, shows: "＿, q ⟦e0100⟧" }
        - { name: p2, shows: "＿ ⟦e0100⟧" }
        - { name: p3, shows: "＿, 3 ⟦e0100⟧ 2" }
        - { name: p4, shows: "＿, a ⟦e0100⟧" }
        - { name: p5, shows: "＿, 3 ⟦e0100⟧" }
        - { name: p6, shows: "＿ ⟦e0100⟧" }
        - { name: p7, shows: "＿, ＿ ⟦e0100⟧ ⟦e0100⟧" }
        - { name: p8, shows: "＿, 3 ⟦e0100⟧" }
    diagnostics:
        - { level: error, marks: <slider/>, quotes: [<slider>, <list>], code: doenet-e0100 }
        - { level: error, marks: <choiceInput><choice>red</choice></choiceInput>, quotes: [<choiceInput>, <list>], code: doenet-e0100 }
        - { level: error, marks: <mathInput prefill="x"/>, quotes: [<mathInput>, <list>], code: doenet-e0100 }
        - { level: error, marks: <textInput/>, quotes: [<textInput>, <list>], code: doenet-e0100 }
        - { level: error, marks: <slider/>, quotes: [<slider>, <numberList>], code: doenet-e0100 }
        - { level: error, marks: <textInput/>, quotes: [<textInput>, <shuffle>], code: doenet-e0100 }
        - { level: error, marks: <booleanInput/>, quotes: [<booleanInput>, <list>], code: doenet-e0100 }
        - { level: error, marks: <matrixInput/>, quotes: [<matrixInput>, <list>], code: doenet-e0100 }
        - { level: error, marks: <slider name="s2" extend="$s"/>, quotes: [<slider>, <list>], code: doenet-e0100 }
        - { level: warning, marks: <numberList><slider/> 3</numberList>, code: doenet-w0267 }
expectedFailures:
    js:
        ref: "#2857, #4622"
        reason: "the error box takes the input's place among the items, with no `＿`, the list is the error (its numItems is `＿`), and the error in a `<numberList>` names it `<list>`"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: p4 shows'
            - 'after the load: p5 shows'
            - 'after the load: p6 shows'
            - 'after the load: p7 shows'
            - 'after the load: p8 shows'
            - 'after the load: no error at "<slider/>" quoting ["<slider>","<numberList>"]'
            - 'after the load: unexpected error doenet-e0100 at "<slider/>"'
    cells:
        ref: "#4583"
        reason: "the error in a `<numberList>` names it `<list>`"
        fails:
            - 'after the load: no error at "<slider/>" quoting ["<slider>","<numberList>"]'
            - 'after the load: unexpected error doenet-e0100 at "<slider/>"'
```

```yaml case
name: a slider, or an extend of a math input, in a sort or a shuffle beside a text is an item of another type
doenetML: |
    <slider name="s"/><mathInput name="m" prefill="x"/><mathInput name="m2" extend="$m"/>
    <p><sort><text>z</text>$s</sort></p>
    <p><shuffle><text>z</text>$s</shuffle></p>
    <p><sort><text>z</text>$m2</sort></p>
expect:
    shows: "[x] [x] ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <sort><text>z</text>$s</sort>, code: doenet-e0076 }
        - { level: error, marks: <shuffle><text>z</text>$s</shuffle>, code: doenet-e0076 }
        - { level: error, marks: <sort><text>z</text>$m2</sort>, code: doenet-e0076 }
```

```yaml case
name: an empty list takes part in the type of a tally, a shuffle and a repeat's for
principle: [LISTS-1.8, REPEATS-2.1]
doenetML: |
    <list name="tl" type="text"/>
    <p><tally><list type="text"/><number>3</number></tally></p>
    <p><repeat for="$tl 3" valueName="v"><text>[$v]</text></repeat></p>
    <p><shuffle><atom symbol="C"/><list/></shuffle></p>
expect:
    shows: "⟦e0076⟧ ⟦e0081⟧ ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <tally><list type="text"/><number>3</number></tally>, code: doenet-e0076 }
        - { level: error, marks: for="$tl 3", code: doenet-e0081 }
        - { level: error, marks: <shuffle><atom symbol="C"/><list/></shuffle>, code: doenet-e0076 }
```

```yaml case
name: a list made from an atom in a nested repeat is a list of atoms, and an atom beside a math is a type mix
principle: LISTS-1.8
doenetML: |
    <repeatForSequence name="r" length="2" valueName="v"><repeatForSequence name="inner" length="1"><atom name="a" atomicNumber="$v"/></repeatForSequence></repeatForSequence>
    <p name="p1"><list name="w" extend="$r[1].inner[1].a"/> $w.numItems</p>
    <p name="p2"><list name="l">3 $l[1] $r[1].inner[1].a</list></p>
expect:
    showsOf:
        - { name: p1, shows: "\\text{H} 1" }
        - { name: p2, shows: "⟦e0076⟧" }
    diagnostics:
        - { level: error, marks: '<list name="l">3 $l[1] $r[1].inner[1].a</list>', code: doenet-e0076 }
expectedFailures:
    js:
        ref: "#4582"
        reason: "the atom's type isn't read at load: a warning (w0213) at the list made from it and at the reference, and the list beside a math is read as maths"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: no error at "<list name=\"l\">3 $l[1] $r[1].inner[1].a</list>"'
            - 'after the load: unexpected warning doenet-w0213 at "<list name=\"w\" extend=\"$r[1].inner[1].a\"/>"'
            - 'after the load: unexpected warning doenet-w0213 at "$r[1].inner[1].a"'
```

```yaml case
principle: NAMES-1.7
name: two lists of different types reading each other's entries are each an error at the list
doenetML: |
    <p name="p1"><list name="l"><text>a</text> $k[1]</list></p>
    <p name="p2"><list name="k"><math>1</math> $l[1]</list></p>
expect:
    showsOf:
        - { name: p1, shows: "⟦e0076⟧" }
        - { name: p2, shows: "⟦e0076⟧" }
    diagnostics:
        - { level: error, marks: '<list name="l"><text>a</text> $k[1]</list>', code: doenet-e0076 }
        - { level: error, marks: '<list name="k"><math>1</math> $l[1]</list>', code: doenet-e0076 }
expectedFailures:
    js:
        ref: "#4617"
        reason: "only the first list is an error"
        fails:
            - 'after the load: p2 shows'
            - 'after the load: no error at "<list name=\"k\"><math>1</math> $l[1]</list>"'
    cells:
        ref: "#4618"
        reason: "neither list is an error"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: no error at "<list name=\"l\"><text>a</text> $k[1]</list>"'
            - 'after the load: no error at "<list name=\"k\"><math>1</math> $l[1]</list>"'
```

```yaml case
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.5, VALUES-1.4, REPEATS-2.1]
name: a list or a math holding an item in error keeps its type, so beside a text it is a type mix, a repeat of type text converts it, and compared with true it is a type mix
doenetML: |
    <setup><list name="k1"><math><bogus/></math> 3</list><math name="k2"><mathInput/></math><list name="k3"><math><group><bogus/></group></math> 3</list></setup>
    <p name="a1"><list>$k1 <text>a</text></list></p>
    <p name="a2"><list>$k2 <text>a</text></list></p>
    <p name="a3"><list>$k3 <text>a</text></list></p>
    <p name="b1"><sort>$k1 <text>a</text></sort></p>
    <p name="b2"><sort>$k2 <text>a</text></sort></p>
    <p name="b3"><sort>$k3 <text>a</text></sort></p>
    <p name="c1"><tally>$k1 <text>a</text></tally></p>
    <p name="c2"><tally>$k2 <text>a</text></tally></p>
    <p name="c3"><tally>$k3 <text>a</text></tally></p>
    <p name="d1">[<repeat for="$k1" type="text" valueName="v"><text>$v</text></repeat>]</p>
    <p name="d2">[<repeat for="$k2" type="text" valueName="v"><text>$v</text></repeat>]</p>
    <p name="d3">[<repeat for="$k3" type="text" valueName="v"><text>$v</text></repeat>]</p>
    <p name="e"><boolean>$k1 = true</boolean> <boolean>$k2 = true</boolean> <boolean>$k3 = true</boolean></p>
expect:
    showsOf:
        - { name: a1, shows: "⟦e0076⟧" }
        - { name: a2, shows: "⟦e0076⟧" }
        - { name: a3, shows: "⟦e0076⟧" }
        - { name: b1, shows: "⟦e0076⟧" }
        - { name: b2, shows: "⟦e0076⟧" }
        - { name: b3, shows: "⟦e0076⟧" }
        - { name: c1, shows: "⟦e0076⟧" }
        - { name: c2, shows: "⟦e0076⟧" }
        - { name: c3, shows: "⟦e0076⟧" }
        - { name: d1, shows: "[＿, 3]" }
        - { name: d2, shows: "[＿]" }
        - { name: d3, shows: "[＿, 3]" }
        - { name: e, shows: "false ⟦⟧ false ⟦⟧ false ⟦⟧" }
    diagnostics:
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
        - { level: error, marks: <mathInput/>, code: doenet-e0100 }
        - { level: error, marks: <bogus/>, code: doenet-e0002 }
        - { level: error, marks: <list>$k1 <text>a</text></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$k2 <text>a</text></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$k3 <text>a</text></list>, code: doenet-e0076 }
        - { level: error, marks: <sort>$k1 <text>a</text></sort>, code: doenet-e0076 }
        - { level: error, marks: <sort>$k2 <text>a</text></sort>, code: doenet-e0076 }
        - { level: error, marks: <sort>$k3 <text>a</text></sort>, code: doenet-e0076 }
        - { level: error, marks: <tally>$k1 <text>a</text></tally>, code: doenet-e0076 }
        - { level: error, marks: <tally>$k2 <text>a</text></tally>, code: doenet-e0076 }
        - { level: error, marks: <tally>$k3 <text>a</text></tally>, code: doenet-e0076 }
        - { level: error, marks: $k1 }
        - { level: error, marks: $k2 }
        - { level: error, marks: $k3 }
expectedFailures:
    js:
        ref: "#3311, #4619, #2857"
        reason: "no error, and no error box; a list or a math holding an item in error is no type mix beside a text and gives no warning compared with true; a repeat over the list reads one blank"
        fails:
            - 'after the load: a1 shows'
            - 'after the load: a2 shows'
            - 'after the load: a3 shows'
            - 'after the load: b1 shows'
            - 'after the load: b2 shows'
            - 'after the load: b3 shows'
            - 'after the load: c1 shows'
            - 'after the load: c2 shows'
            - 'after the load: c3 shows'
            - 'after the load: d1 shows'
            - 'after the load: e shows'
            - 'no error at "<list>$k1 <text>a</text></list>"'
            - 'no error at "<list>$k2 <text>a</text></list>"'
            - 'no error at "<list>$k3 <text>a</text></list>"'
            - 'no error at "<sort>$k1 <text>a</text></sort>"'
            - 'no error at "<sort>$k2 <text>a</text></sort>"'
            - 'no error at "<sort>$k3 <text>a</text></sort>"'
            - 'no error at "<tally>$k1 <text>a</text></tally>"'
            - 'no error at "<tally>$k2 <text>a</text></tally>"'
            - 'no error at "<tally>$k3 <text>a</text></tally>"'
            - 'no error at "$k1"'
            - 'no error at "$k2"'
            - 'no error at "$k3"'
    cells:
        ref: "#3311, #3826, #3539"
        reason: "a warning, with no error box; a repeat of type text over a math with an item in error shows a box where the blank converts"
        fails:
            - 'after the load: d2 shows'
            - 'after the load: e shows'
            - 'no error at "$k1"'
            - 'no error at "$k2"'
            - 'no error at "$k3"'
            - 'unexpected warning doenet-w0203 at "$k1"'
            - 'unexpected warning doenet-w0203 at "$k2"'
            - 'unexpected warning doenet-w0203 at "$k3"'
```


```yaml case
principle: [LISTS-2.8, TYPES-2.1]
name: two rectangles with no type are a list of rectangles, so an entry's width is read in a repeat, by index and by a sort
doenetML: |
    <graph><list name="l"><rectangle width="4"><label>A</label></rectangle><rectangle width="2"><label>B</label></rectangle></list></graph>
    <p><repeat for="$l" valueName="v">$v.width</repeat></p><p>$l[1].width</p>
    <setup><sort name="s" sortByProp="width">$l</sort></setup><p>$s[1].label $s[2].label</p>
expect: { shows: "[graph: rectangle, rectangle] 4, 2 4 B A" }
```

```yaml case
principle: [LISTS-2.8, TYPES-2.1]
name: a rectangle beside a polygon with no type is a list of polygons, so an entry's width read in a repeat, by index or by a sort is an error at load
doenetML: |
    <graph><list name="l"><rectangle width="4"><label>A</label></rectangle><polygon vertices="(0,0) (2,0) (2,2) (0,2)"><label>B</label></polygon></list></graph>
    <p><repeat for="$l" valueName="v">$v.width</repeat></p><p>$l[1].width</p>
    <setup><sort name="s" sortByProp="width">$l</sort></setup><p>$s[1].label $s[2].label</p>
expect:
    shows: "[graph: rectangle, polygon] ⟦⟧, ⟦⟧ ⟦⟧ A B"
    diagnostics:
        - { level: error, marks: $v.width }
        - { level: error, marks: "$l[1].width" }
        - { level: error, marks: sortByProp="width" }
expectedFailures:
    js:
        ref: "#4719, #2674, #4503"
        reason: "an entry's property is read from its own tag: the rectangle's width is read, the polygon's is a blank with a warning, and the sort is a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$v.width"'
            - 'after the load: no error at "$l[1].width"'
            - 'after the load: no error at "sortByProp=\"width\""'
            - 'after the load: unexpected warning doenet-w0104 at "$v.width"'
            - 'after the load: unexpected warning doenet-w0198 at "sortByProp=\"width\""'
    cells:
        ref: "#4719, #4717"
        reason: "$l[1].width reads the rectangle's width; a sort of a list of polygons is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$l[1].width"'
            - 'after the load: no error at "sortByProp=\"width\""'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s\"'
            - 'after the load: unexpected error doenet-e0106 at "$s[1].label"'
            - 'after the load: unexpected error doenet-e0106 at "$s[2].label"'
```

```yaml case
principle: [LISTS-2.8, TYPES-2.1]
name: a rectangle beside a triangle with no type is a list of polygons, so an entry's numVertices is read, and its width read in a repeat, by index or by a sort is an error at load
doenetML: |
    <graph><list name="l"><rectangle width="4"><label>A</label></rectangle><triangle vertices="(0,0) (2,0) (0,2)"><label>B</label></triangle></list></graph>
    <p>$l.numItems $l[2].numVertices</p><p><repeat for="$l" valueName="v">$v.numVertices</repeat></p>
    <p><repeat for="$l" valueName="v">$v.width</repeat></p><p>$l[1].width</p>
    <setup><sort name="s" sortByProp="width">$l</sort></setup><p>$s[1].label $s[2].label</p>
expect:
    shows: "[graph: rectangle, triangle] 2 3 4, 3 ⟦⟧, ⟦⟧ ⟦⟧ A B"
    diagnostics:
        - { level: error, marks: $v.width }
        - { level: error, marks: "$l[1].width" }
        - { level: error, marks: sortByProp="width" }
expectedFailures:
    js:
        ref: "#4719, #2674, #4503"
        reason: "an entry's property is read from its own tag: the rectangle's width is read, the triangle's is a blank with a warning, and the sort is a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$v.width"'
            - 'after the load: no error at "$l[1].width"'
            - 'after the load: no error at "sortByProp=\"width\""'
            - 'after the load: unexpected warning doenet-w0104 at "$v.width"'
            - 'after the load: unexpected warning doenet-w0198 at "sortByProp=\"width\""'
    cells:
        ref: "#4719, #4717"
        reason: "$l[1].width reads the rectangle's width; a sort of a list of polygons is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$l[1].width"'
            - 'after the load: no error at "sortByProp=\"width\""'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s\"'
            - 'after the load: unexpected error doenet-e0106 at "$s[1].label"'
            - 'after the load: unexpected error doenet-e0106 at "$s[2].label"'
```

```yaml case
name: a point beside a line with no type is two types, an error at the list
doenetML: <graph><list name="l"><point>(1,2)</point><line through="(0,0) (1,1)"/></list></graph><p>c</p>
expect:
    shows: "[graph:] ⟦⟧ c"
    diagnostics:
        - { level: error, marks: '<list name="l"><point>(1,2)</point><line through="(0,0) (1,1)"/></list>', code: doenet-e0076 }
```

```yaml case
name: a repeat over an empty list of maths makes no iterations, and a list made from one in a case holds none
principle: LISTS-2.5
doenetML: <setup><list name="z" type="math"/><repeat name="rz" for="$z" valueName="v"><math>$v</math></repeat><conditionalContent name="cc0"><case condition="true"><repeat name="r" for="$z" valueName="v"><math>$v</math></repeat></case></conditionalContent><list name="le0" extend="$cc0.r"/></setup><p>$rz.numItems $le0.numItems</p>
expect: { shows: "0 0" }
```

```yaml case
name: a group or a select holding one reference is an item of the reference's type
doenetML: |
    <setup><number name="a">3</number></setup>
    <p name="p"><list>2<group>$a</group></list>|<list>2<select><option>$a</option></select></list></p>
expect: { showsOf: [{ name: p, shows: "2, 3|2, 3" }] }
expectedFailures:
    cells:
        ref: "#5730"
        reason: "it is an item of type group, a type mix"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0076 at "<list>2<group>$a</group></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list>2<select><option>$a</option></select></list>"'
```

```yaml case
name: a list by reference beside a word or another list in a sort with a type written is its items
doenetML: |
    <setup><list name="tl" type="text">Zoe Ann Cal</list><list name="n1" type="number">9 2</list><list name="n2" type="number">5</list></setup>
    <p><sort type="text">$tl Bob</sort>|<sort type="number">$n1 $n2</sort></p>
expect: { shows: "Ann, Bob, Cal, Zoe|2, 5, 9" }
expectedFailures:
    js:
        ref: "#5762"
        reason: "two lists beside a type are each read as one math, a blank with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0203 at "$n1"'
            - 'after the load: unexpected warning doenet-w0203 at "$n2"'
```

```yaml case
name: text beside maths, texts or numbers in a sort is read as their type, beside a reference too
doenetML: |
    <setup><text name="t">x</text><math name="m">x</math></setup>
    <p name="p"><sort><math>d</math> a <math>b</math></sort>|<sort><text>x</text> 3 1</sort>|<sort><number>4</number> 2 <math>1</math></sort>|<sort>$m c</sort></p>
    <p name="q"><sort>$t c</sort>|<sort>$t 3 1</sort></p>
expect: { showsOf: [{ name: p, shows: "a, b, d|1, 3, x|1, 2, 4|c, x" }, { name: q, shows: "c, x|1, 3, x" }] }
expectedFailures:
    js:
        ref: "#2569"
        reason: "text beside a reference to a text is read as a math, so the sort is a type mix, an error"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error doenet-e0076 at "<sort>$t c</sort>"'
            - 'after the load: unexpected error doenet-e0076 at "<sort>$t 3 1</sort>"'
```

```yaml case
principle: [LISTS-2.5, LISTS-1.8]
name: text beside a point or a vector in a sort is one, of one coordinate where it has one, as in a list, and the words true and false beside a boolean are booleans
doenetML: |
    <p name="p"><sort><point>(5,2)</point> (3,4) (1,1)+(1,0)</sort>|<sort><boolean>true</boolean> false FALSE</sort></p>
    <p name="q"><list><point>(4,2)</point> 3</list>|<sort><point>(4,2)</point> 3</sort>|<sort><vector>(4,2)</vector> 3</sort></p>
expect: { showsOf: [{ name: p, shows: "(2, 1), (3, 4), (5, 2)|false, false, true" }, { name: q, shows: "(4, 2), 3|3, (4, 2)|3, (4, 2)" }] }
expectedFailures:
    js:
        ref: "#5763"
        reason: "3 is read as a math, so the sort is a type mix, an error"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error doenet-e0076 at "<sort><point>(4,2)</point> 3</sort>"'
            - 'after the load: unexpected error doenet-e0076 at "<sort><vector>(4,2)</vector> 3</sort>"'
    cells:
        ref: "#5763"
        reason: "a point or a vector beside 3 is refused"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-unsupported at "<sort><point>(4,2)</point> 3</sort>"'
            - 'after the load: unexpected error cells-unsupported at "<sort><vector>(4,2)</vector> 3</sort>"'
```

```yaml case
principle: [LISTS-2.5, VALUES-1.4]
name: a number written as text beside a boolean in a sort is an error, and false there, as in a `<boolean>`
doenetML: <p><sort><boolean>true</boolean> 3</sort></p>
expect:
    shows: "false, true ⟦⟧"
    diagnostics: [{ level: error, marks: <sort><boolean>true</boolean> 3</sort> }]
expectedFailures:
    js:
        ref: "#5763"
        reason: "3 is read as a math, so the sort is a type mix, an error at it, with no items"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5763"
        reason: "3 is false, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sort><boolean>true</boolean> 3</sort>"'
```

```yaml case
name: two objects of tags with no common tag, an object beside a value or content, a value beside a group of several, and text beside content are two types, an error at the tag
doenetML: |
    <setup><line name="l"/><circle name="c"/></setup>
    <p name="p"><shuffle>$l $c</shuffle>|<sort><matrix>(1,2)</matrix><math>1</math></sort>|<sort><interval>(1,2)</interval><math>1</math></sort>|<sort><point>(1,2)</point><vector>(0,1)</vector></sort>|<shuffle><math>1</math><group><math>2</math><math>3</math></group></shuffle></p>
    <div><shuffle><atom symbol="H"/><p>x</p></shuffle></div><div><shuffle><p>a</p> b</shuffle></div>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: <shuffle>$l $c</shuffle> }
        - { level: error, marks: '<sort><matrix>(1,2)</matrix><math>1</math></sort>' }
        - { level: error, marks: '<sort><interval>(1,2)</interval><math>1</math></sort>' }
        - { level: error, marks: '<sort><point>(1,2)</point><vector>(0,1)</vector></sort>' }
        - { level: error, marks: <shuffle><math>1</math><group><math>2</math><math>3</math></group></shuffle> }
        - { level: error, marks: <shuffle><atom symbol="H"/><p>x</p></shuffle> }
        - { level: error, marks: <shuffle><p>a</p> b</shuffle> }
expectedFailures:
    cells:
        ref: "#5764, #5151"
        reason: "only the line beside the circle, the math beside the group and the text beside the paragraph are errors"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<sort><matrix>(1,2)</matrix><math>1</math></sort>"'
            - 'after the load: no error at "<sort><interval>(1,2)</interval><math>1</math></sort>"'
            - 'after the load: no error at "<sort><point>(1,2)</point><vector>(0,1)</vector></sort>"'
            - 'after the load: no error at "<shuffle><atom symbol=\"H\"/><p>x</p></shuffle>"'
```

```yaml case
name: objects of tags built on one tag, paragraphs beside a group of several and a feedback, and two atoms are each of one type in a shuffle
doenetML: |
    <graph><shuffle name="sh1"><triangle/><rectangle/><polygon vertices="(0,0) (1,0) (0,1)"/></shuffle></graph>
    <div><shuffle name="sh2"><p>a</p><group><p>a</p><p>a</p></group><feedback condition="true"><p>a</p></feedback></shuffle></div>
    <p name="p">$sh1.numItems $sh2.numItems <shuffle><atom symbol="H"/><atom symbol="H"/></shuffle></p>
expect: { showsOf: [{ name: p, shows: '3 3 \text{H}, \text{H}' }] }
expectedFailures:
    cells:
        ref: "#5769"
        reason: "the shuffle of a triangle, a rectangle and a polygon is an error"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-no-default-prop at "<shuffle name=\"sh1\"><triangle/><rectangle/><polygon vertices=\"(0,0) (1,0) (0,1)\"/></shuffle>"'
```

```yaml case
principle: [LISTS-1.2, LISTS-2.5]
name: a sort, a sequence and a collect among the items of a sort or a sortIndices are their entries
doenetML: |
    <setup><list name="a" type="number">7 2 9</list><group name="h"><math>y</math><math>x</math></group><repeat name="r" for="3 1 2" valueName="v"><number>$v</number><text>a$v</text></repeat></setup>
    <p><sort><sort>3 1</sort><sequence from="5" to="6"/> 4</sort>|<sort>$a <collect componentType="number" from="$a"/></sort>|<sort><collect componentType="math" from="$h"/></sort>|<sort><collect componentType="number" from="$r"/></sort>|<sortIndices><collect componentType="number" from="$r"/></sortIndices></p>
expect: { shows: "1, 3, 4, 5, 6|2, 2, 7, 7, 9, 9|x, y|1, 2, 3|2, 3, 1" }
```

```yaml case
name: a group of one, and an iteration of one, in a sort, a shuffle and a sortIndices is that component
doenetML: |
    <p><sort><group><math>3</math></group><math>1</math><group><math>2</math></group></sort>|<shuffle name="sh"><group><math>3</math></group><math>3</math></shuffle> $sh.numItems|<sort><repeat for="3 1 2" valueName="v"><math>$v</math></repeat></sort>|<sortIndices><group><number>3</number></group><number>1</number></sortIndices></p>
expect: { shows: "1, 2, 3|3, 3 2|1, 2, 3|2, 1" }
```

```yaml case
name: a sort or a sortIndices of atoms, intervals or spans needs sortByProp, and one written empty is not written
principle: [LISTS-2.5, DIAGNOSTICS-2.8]
doenetML: |
    <p name="p"><sort><atom symbol="O"/><atom symbol="C"/></sort>|<sort><interval>(1,2)</interval><interval>(0,2)</interval></sort>|<sortIndices><span>b</span><span>a</span></sortIndices></p>
    <p name="q"><sort sortByProp=""><atom symbol="O"/><atom symbol="C"/></sort></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: <sort><atom symbol="O"/><atom symbol="C"/></sort> }
        - { level: error, marks: '<sort><interval>(1,2)</interval><interval>(0,2)</interval></sort>' }
        - { level: error, marks: <sortIndices><span>b</span><span>a</span></sortIndices> }
        - { level: error, marks: <sort sortByProp=""><atom symbol="O"/><atom symbol="C"/></sort> }
        - { level: warning, marks: sortByProp="" }
expectedFailures:
    js:
        ref: "#5768"
        reason: "no warning at an empty sortByProp"
        fails:
            - 'after the load: no warning at "sortByProp=\"\""'
    cells:
        ref: "#5764, #5768"
        reason: "intervals are sorted, and no warning at an empty sortByProp"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<sort><interval>(1,2)</interval><interval>(0,2)</interval></sort>"'
            - 'after the load: no warning at "sortByProp=\"\""'
```

```yaml case
name: an m, an me or a span beside a math, and a label beside a text, are two types, and an m or a label in a math or a text sorts with them
doenetML: |
    <setup><m name="mm">x^2+1</m></setup>
    <p name="p"><sort><m>x</m><math>1</math></sort>|<shuffle><me>x</me><math>1</math></shuffle>|<shuffle><span>a</span><math>1</math></shuffle>|<sort><label>Speed</label><text>a</text></sort></p>
    <p name="q"><sort><math><m>\frac{x^2}{2}</m></math><math>1</math></sort>|<sort><math>$mm</math><math>3</math></sort>|<sort><text><label>Speed</label></text><text>Acceleration</text></sort></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧" }, { name: q, shows: '1, \frac{x^{2}}{2}|3, x^{2} + 1|Acceleration, Speed' }]
    diagnostics:
        - { level: error, marks: <sort><m>x</m><math>1</math></sort>, quotes: [<sort>] }
        - { level: error, marks: <shuffle><me>x</me><math>1</math></shuffle>, quotes: [<shuffle>] }
        - { level: error, marks: <shuffle><span>a</span><math>1</math></shuffle> }
        - { level: error, marks: <sort><label>Speed</label><text>a</text></sort> }
expectedFailures:
    cells:
        ref: "#5765"
        reason: "the label is left out, with a warning at it"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<sort><label>Speed</label><text>a</text></sort>"'
            - 'after the load: unexpected warning cells-label-labels-nothing at "<label>Speed</label>"'
```

```yaml case
principle: [LISTS-2.5, REFERENCES-1.3, REPEATS-2.1]
name: a reference to a choice input among the items of a sort, a shuffle or a for is of its value's type, a text or a math
doenetML: |
    <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><choiceInput name="cm"><choice><math>1</math></choice><choice><math>2</math></choice></choiceInput>
    <p name="p"><sort>$ci <math>1</math></sort>|<shuffle>$cm <text>a</text></shuffle>|<sort>$cm <math>1</math></sort>|<sort>$ci <text>c</text></sort>|<repeat for="$ci 1" valueName="v">[$v]</repeat></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|1, ＿|c, ＿|⟦⟧" }]
    diagnostics:
        - { level: error, marks: <sort>$ci <math>1</math></sort>, quotes: [<text>] }
        - { level: error, marks: <shuffle>$cm <text>a</text></shuffle>, quotes: [<text>] }
        - { level: error, marks: for="$ci 1" }
```

### LISTS-1.6: a list written as text is split by one rule: commas if there is one, spaces otherwise

**Rule.** Every list written as text (a `<list>`, an attribute made as a list such as `vertices`
or `exclude`, a `<select>`'s options, a repeat's `for`, a grid, variant names) is split the same way.
So is what is written in an operator on several items, and in every other tag that computes over
several (`<sum>`, `<max>`, `<count>`, `<and>`, `<sort>`, `<tally>`, `<indexOf>`, `<sortIndices>`, …):
`<sum>$a $b</sum>` adds two operands, `<sum>$a$b 7</sum>` the product `$a$b` and 7, and
`<sum>$a $b, 2</sum>`, with its comma, the product and 2. The rule:

- **the separator:** if the text has a comma outside brackets, commas separate the entries and the
  spaces around each are trimmed. Otherwise spaces separate them, a run of spaces counting as one.
  `x + 1, y` is two entries, `x y z` three, and `x y, z` two: the product `x y`, and `z`;
- **brackets** `( [ {` and `) ] }`, and `⟨ ⟩`, keep their contents together, any closer closing
  any opener: `(1, 2], [3, 4)` is two intervals. If they don't balance, they are ignored for the
  whole list, with a warning at the list (an error where the list is an attribute, whose value then
  can't be used, DIAGNOSTICS-2.8), or an info in a list of texts, where such text is valid
  and often meant (`a) apple, b) banana`). That is the one diagnostic: a piece the ignored brackets
  leave unparsable (`f(a` of `f(a, b`) gets none of its own, and a value they leave unusable
  (`grid="(1 2"`) gets only the attribute's error (DIAGNOSTICS-2.8), which says why
  (DIAGNOSTICS-2.3);
- **empty entries:** with commas, every comma separates two entries, so `a,,b` has an empty entry
  in the middle. Spaces never make one;
- **only written text counts.** A comma in a reference's value never chooses commas. A space beside
  a reference decides the entries as it does beside text: `2$a` is one entry, `2 $a` two (the
  editor hints at it);
- **references with nothing between them are one entry,** read as the list's type reads them: in
  maths or numbers `$a$b` is the product, in texts the two texts joined, and in booleans no
  boolean, so `false`, with an error at each (boolean.content);
- **a tag outside brackets is an entry of its own,** with or without a space or a comma beside it.
  It separates what is on either side of it, and the text and the references between tags are split
  by this rule: with `a` 3 and `b` 5, `$a<number>7</number>$a$b` is three entries, 3, 7 and the
  product. One comma outside brackets, anywhere in the list, still chooses commas for all of it. A
  single comma between a tag and what is next to it adds no entry:
  `<number>7</number><number>6</number>, 2` is 7, 6 and 2. Two commas in a row, or one at either end
  of the list, make an empty entry, as they do without tags: `<math>a</math>,, x` is three entries,
  and `<math>a</math>,` two. Inside brackets a tag splits nothing: `(<number>7</number>, 2) 5` is
  two entries. A tag may also be several entries, as a `<sequence>` is, or none (LISTS-2.5);
- **an entry that can't be a value on its own is a warning** at load, at the entry: in a list of
  maths or numbers split by spaces, an entry that is only an operator (`/`, `+`, `=`) or otherwise
  half an expression. So it is where a tag splits the expression, as `/2` in
  `<sum><number>7</number>/2</sum>`, `^2`, or a lone `-`. The warning says the spaces, or the tag,
  split one expression and suggests writing it without spaces (`3/4`), with commas, or as a
  `<math>` child. The entry stays as it is. A list of texts is exempt, as a lone `+` is valid text.

Several angles in `<constrainToAngles>` or `<attractToAngles>` are such a list: `$a $b` is two
angles, not their product. An entry that is no angle is dropped, with a warning (an info when the
angle comes from a value that can change).

**Examples.**

| Written                                                                   | Result                                                      |
| ------------------------------------------------------------------------- | ----------------------------------------------------------- |
| `<list name="l">x + 1, y</list><p>$l.numItems</p>`                        | shows `x + 1, y 2`                                          |
| `<list name="l">x y z</list><p>$l.numItems</p>`                           | shows `x, y, z 3`                                           |
| `<list name="l">x y, z</list><p>$l[1] $l.numItems</p>`                    | shows `x y, z x y 2`                                        |
| `<list name="l">(1, 2), (3, 4)</list><p>$l.numItems</p>`                  | shows `(1, 2), (3, 4) 2`                                    |
| `<list name="l" type="vector">⟨1,2⟩ ⟨0,3⟩</list><p>$l.numItems</p>`       | shows `(1, 2), (0, 3) 2`                                    |
| `<list name="l" type="text">a,,b</list><p>$l.numItems</p>`                | shows `a, , b 3`                                            |
| `<list name="l">(1, 2</list><p>$l.numItems</p>`                           | shows `＿, 2 2`, with a warning at the `<list>`             |
| `<repeat for="(1, 2" valueName="v"><p>$v</p></repeat>`                    | shows an error box; an error at `for="(1, 2"`               |
| `<list name="l" type="text">a) apple, b) banana</list><p>$l.numItems</p>` | shows `a) apple, b) banana 2`, with an info at the `<list>` |
| `<math name="a">2</math><list name="l">2$a 2 $a</list><p>$l.numItems</p>` | shows `2 2 2, 2, 2 3`                                       |
| `<number name="a">3</number><number name="b">5</number><p><sum>$a $b</sum> <sum>$a$b 7</sum> <sum>$a $b, 2</sum> <sum>2$a 7</sum></p>` | shows `3 5 8 22 17 13` |
| `<list name="l">3 / 4</list><p>$l.numItems</p>`                           | shows `3, \frac{＿}{＿}, 4 3`, with a warning at `/`      |
| `<graph grid="(1 2"/>`                                                    | draws no grid; an error at `grid="(1 2"`, and nothing else  |

**Exceptions.** `removeStrings` on a `<mathInput>` splits on spaces only, since a comma there is
usually a thousands separator; it applies to `prefillLatex` and not to `prefill`. A tuple or
interval list's own entry brackets take only `( [ {` (Tier 3).

**Why.** One rule an author can learn once. Text with a comma meant one thing in one place and
another elsewhere before.

**Related.** LISTS-1.8, TYPES-2.6, REPEATS-2.1, DIAGNOSTICS-2.2.

**Status.** Known violations: #2747 (an entry that is half an expression is silent, except in
`<constrainToAngles>`; an empty angle entry and a `<number>` child among angles), #3072, #4708 and
#4690 (a value the ignored brackets leave unusable is a warning, not an error, beside the bracket
warning, a grid's at the whole graph), #5045 (the cells core splits the lists of a
`<variantControl>` at spaces, also when they have commas), #5234 (both cores: a warning, or nothing,
where the diagnostic is an error at the attribute), #4885, #5686 and #5718 (the cells
core: with no comma, references with nothing between them, `$a$b`, are an entry each, in a list, in
a sort or a shuffle, and in an operator), #5717 (the JavaScript core takes each reference in a math
or boolean operator as an operand of its own), #1980 and #5725 (the JavaScript core: in a tag that
orders, finds or counts, such as a `<sort>` or an `<indexOf>`, `$a $b` with text beside them is one
item, and `$a$b` with a tag beside them and no text two), #5723 (both cores: a tag inside brackets
breaks them up, or is refused, and on the JavaScript core so does a reference in an operator), #4704
and #5724 (the cells core: an entry that is half an expression has no warning, and is an error in an
operator), #4726 (the cells core refuses a comparison as an operand of a logical operator), #5771 (the
cells core: a point's `xs` with an operator and commas is refused). Open:
what references to objects with nothing between them are (`<sort>$P$Q</sort>` of points,
`<intersection>$l$m</intersection>` of lines),
#5845 (the cells core: a list used in an expression among a `<constrainToAngles>`'s angles removes the point).

**Cases.**

```yaml case
name: a comma decides the separator
doenetML: <list name="l">x + 1, y</list><p>$l.numItems</p>
expect: { shows: "x + 1, y 2" }
```

```yaml case
name: with no comma, spaces separate
doenetML: <list name="l">x y z</list><p>$l.numItems</p>
expect: { shows: "x, y, z 3" }
```

```yaml case
name: with a comma, spaces stay inside an entry
doenetML: <list name="l">x y, z</list><p>$l[1] $l.numItems</p>
expect: { shows: "x y, z x y 2" }
```

```yaml case
name: brackets keep their contents together
doenetML: <list name="l">(1, 2), (3, 4)</list><p>$l.numItems</p>
expect: { shows: "(1, 2), (3, 4) 2" }
```

```yaml case
name: angle brackets keep their contents together
doenetML: <list name="l" type="vector">⟨1,2⟩ ⟨0,3⟩</list><p>$l.numItems</p>
expect: { shows: "(1, 2), (0, 3) 2" }
```

```yaml case
name: every comma separates two entries
doenetML: <list name="l" type="text">a,,b</list><p>$l.numItems</p>
expect: { shows: "a, , b 3" }
```

```yaml case
name: unbalanced brackets are ignored, with a warning
doenetML: <list name="l">(1, 2</list><p>$l.numItems</p>
expect:
    shows: ＿, 2 2
    diagnostics:
        - { level: warning, marks: '<list name="l">(1, 2</list>', code: doenet-i0058 }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: in a list of texts, unbalanced brackets are an info
doenetML: <list name="l" type="text">a) apple, b) banana</list><p>$l.numItems</p>
expect:
    shows: a) apple, b) banana 2
    diagnostics:
        - level: info
          marks: <list name="l" type="text">a) apple, b) banana</list>
          code: doenet-i0058
```

```yaml case
name: a space beside a reference decides the entries
doenetML: <math name="a">2</math><list name="l">2$a 2 $a</list><p>$l.numItems</p>
expect: { shows: "2 2 2, 2, 2 3" }
```

```yaml case
name: an entry that is half an expression is a warning
doenetML: <list name="l">3 / 4</list><p>$l.numItems</p>
expect:
    shows: "3, \\frac{＿}{＿}, 4 3"
    diagnostics:
        - { level: warning, marks: / }
expectedFailures:
    js:
        ref: "#2747"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "/"'
    cells:
        ref: "#4704"
        reason: 'no warning at "/"'
        fails:
            - 'after the load: no warning at "/"'
```

```yaml case
name: a reference inside an entry's brackets is part of that entry, and unbalanced brackets around one are ignored
doenetML: |
    <number name="x">1</number>
    <list type="vector" name="vl">⟨$x, 2⟩ ⟨3, $x⟩</list>
    <list type="point" name="pl">( $x 2</list>
    <p>$vl.numItems $pl.numItems</p>
expect:
    shows: "1 (1, 2), (3, 1) ＿, 1, 2 2 3"
    diagnostics:
        - { level: warning, marks: '<list type="point" name="pl">( $x 2</list>', code: doenet-i0058 }
expectedFailures:
    cells:
        ref: "#4389"
        reason: 'a list of points with a piece that is not a pair is refused (cells-bad-math), with no warning'
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<list type=\"point\" name=\"pl\">( $x 2</list>"'
            - 'after the load: unexpected error cells-bad-math at "<list type=\"point\" name=\"pl\">( $x 2</list>"'
```

```yaml case
name: with commas, an empty entry in a list of maths is a blank, and brackets keep a function's arguments together with either separator
doenetML: |
    <p><list name="a">f(x, y) z</list>|<list name="b">f(x, y), z</list>|<list name="c">a,</list>|<list name="d">a,,b</list>|<list name="e">a , b</list></p>
    <p>$a.numItems $b.numItems $c.numItems $d.numItems $e.numItems</p>
expect: { shows: "f(x, y), z|f(x, y), z|a, ＿|a, ＿, b|a, b 2 2 2 3 2" }
```

```yaml case
name: lists of numbers, texts and booleans are split by the same rule, and brackets keep a text entry together
doenetML: |
    <p><list type="number" name="n">1 + 1, 3</list>|<list type="number" name="n2">1,2</list>|<list type="number" name="n3">1 2 3</list>|<list type="text" name="t">hello world, goodbye</list>|<list type="text" name="t3">a b c</list>|<list type="text" name="t2">f(a, b) g</list>|<list type="boolean" name="b">true, false</list></p>
    <p>$n.numItems $n2.numItems $n3.numItems $t.numItems $t[1]|$t3.numItems $t2.numItems $t2[1]|$b.numItems</p>
expect:
    shows: "2, 3|1, 2|1, 2, 3|hello world, goodbye|a, b, c|f(a, b), g|true, false 2 2 3 2 hello world|3 2 f(a, b)|2"
    diagnostics:
        - { level: info, marks: '<list type="text" name="t2">f(a, b) g</list>', code: doenet-i0065 }
```

```yaml case
name: lists of points, vectors and intervals take either separator, and brackets keep an entry with a character outside the basic plane together
doenetML: |
    <p><list type="point" name="a">(1, 2), (3, 4)</list>|<list type="point" name="b">(1, 2) (3, 4)</list>|<list type="vector" name="c">(1, 2), (3, 4)</list>|<list type="interval" name="d">(1, 2], [3, 4)</list>|<list type="interval" name="e">(1, 2] [3, 4)</list>|<list type="text" name="f">[😀 a] b</list></p>
    <p>$a.numItems $b.numItems $c.numItems $d.numItems $e.numItems $f.numItems</p>
expect: { shows: "(1, 2), (3, 4)|(1, 2), (3, 4)|(1, 2), (3, 4)|(1, 2], [3, 4)|(1, 2], [3, 4)|[😀 a], b 2 2 2 2 2 2" }
```

```yaml case
name: a comma in a referenced list's value doesn't choose commas, and a reference written inside an entry is part of it
doenetML: |
    <math name="a">3</math><list name="l">1, 2</list>
    <p><list name="m">2$a + 1, y</list>|<list name="r">$l z</list> $m.numItems $r.numItems</p>
expect: { shows: "3 1, 2 2 3 + 1, y|1, 2, z 2 3" }
```

```yaml case
name: a repeat's for and a function's variables are split by the same rule
doenetML: |
    <p><repeat for="1, 2, 3" valueName="v">[$v]</repeat>|<repeat for="1 2 3" valueName="v">[$v]</repeat>|<repeat for="x + 1, y" valueName="v">[$v]</repeat></p>
    <setup><function name="f" variables="x, y">x - y</function></setup>
    <p>$f.numInputs $$f(2, 3)</p>
expect: { shows: "[1], [2], [3]|[1], [2], [3]|[x + 1], [y] 2 -1" }
```

```yaml case
name: a select's text options are split by the same rule
variants: [1, 2]
doenetML: |
    <setup><text name="hw">hello world</text></setup>
    <p><select name="s1" numToSelect="3">x + 1, y, z</select>|<select name="s2" numToSelect="2" type="text">hello world, goodbye</select></p>
    <p><boolean>$s1[1] + $s1[2] + $s1[3] = x + 1 + y + z</boolean> <boolean>$s2[1] = $hw or $s2[2] = $hw</boolean></p>
expect: { shows: "«a», «b», «c»|«d», «e» true true" }
```

```yaml case
name: a copy of a sort that writes type text cuts the sort's text by the rule again
doenetML: |
    <p><sort name="s" type="text">b a, c</sort>|<sort copy="$s" type="text" />|<sort name="m">3 + 1, 2, 10</sort>|<sort copy="$m" type="text" /></p>
expect: { shows: "b a, c|b a, c|2, 3 + 1, 10|10, 2, 3 + 1" }
```

```yaml case
name: a copy of a sort that writes type text converts a number the sort holds to text
doenetML: |
    <number name="x">5</number>
    <p><sort name="r">10 $x (1 + 2) 3</sort>|<sort copy="$r" type="text" /></p>
expect: { shows: "5 1 + 2, 3, 5, 10|(1 + 2), 10, 3, 5" }
expectedFailures:
    js:
        ref: "#4391"
        reason: "type text doesn't convert the number, which sorts first: 5, (1 + 2), 10, 3"
        fails:
            - 'after the load: shows'
```

```yaml case
name: a side by side's widths take either separator
doenetML: |
    <sideBySide name="a" widths="30%, 70%"><p>a</p><p>b</p></sideBySide>
    <sideBySide name="b" widths="30% 70%"><p>c</p><p>d</p></sideBySide>
expect: { shows: "a b c d", renders: { a: { widths: [30, 70] }, b: { widths: [30, 70] } } }
```

```yaml case
name: unbalanced brackets among an operator's operands and in bezierControls are ignored, with a warning at the tag, and a list of tuples reads its text with them ignored
doenetML: |
    <setup><sum>1 2)</sum><and>true (false</and></setup>
    <graph><curve through="(0,0) (1,1) (2,0)"><bezierControls>(1, 1) (2, 2</bezierControls></curve></graph>
    <list name="l">(1, 2) (3, 4</list><p>$l.numItems</p>
expect:
    shows: "[graph: curve] ＿, ＿, 4 3"
    diagnostics:
        - { level: warning, marks: '<sum>1 2)</sum>', quotes: ["<sum>"], code: doenet-i0058 }
        - { level: warning, marks: '<and>true (false</and>', quotes: ["<and>"], code: doenet-i0058 }
        - { level: warning, marks: '<bezierControls>(1, 1) (2, 2</bezierControls>', quotes: ["<bezierControls>"], code: doenet-i0058 }
        - { level: warning, marks: '<list name="l">(1, 2) (3, 4</list>', quotes: ["<list>"], code: doenet-i0058 }
```

```yaml case
name: unbalanced brackets in a list attribute are ignored, an info in variant names, and a value they leave unusable is only the attribute's error
principle: DIAGNOSTICS-2.8
doenetML: |
    <variantControl uniqueVariants="false" numVariants="2" variantNames="(a b" />
    <graph name="g1" grid="(1 2" />
    <graph name="g2" grid="1, (2" />
    <function minima="(1, 2) (3, 4" />
    <selectFromSequence from="1" to="3" numToSelect="2" excludeCombinations="(1 2) (2 1" />
    <selectPrimeNumbers from="1" to="10" numToSelect="2" excludeCombinations="(2 3) (3 2" />
expect:
    renders: { g1: { grid: none }, g2: { grid: none } }
    diagnostics:
        - { level: info, marks: 'variantNames="(a b"', quotes: ["<variantControl>"], code: doenet-i0058 }
        - { level: error, marks: 'grid="(1 2"', quotes: ["<graph>"] }
        - { level: error, marks: 'grid="1, (2"', quotes: ["<graph>"] }
        - { level: error, marks: 'minima="(1, 2) (3, 4"', quotes: ["<function>"] }
        - { level: error, marks: 'excludeCombinations="(1 2) (2 1"', quotes: ["<selectFromSequence>"] }
        - { level: error, marks: 'excludeCombinations="(2 3) (3 2"', quotes: ["<selectPrimeNumbers>"] }
expectedFailures:
    js:
        ref: "#3072, #4690, #4708"
        reason: "a value the brackets leave unusable is a warning, not an error, beside the bracket warning, and a grid's two warnings are at the whole graph"
        fails:
            - 'after the load: no error at "grid=\"(1 2\""'
            - 'after the load: no error at "grid=\"1, (2\""'
            - 'after the load: no error at "minima=\"(1, 2) (3, 4\""'
            - 'after the load: no error at "excludeCombinations=\"(1 2) (2 1\""'
            - 'after the load: no error at "excludeCombinations=\"(2 3) (3 2\""'
            - 'after the load: unexpected warning doenet-i0058 at "<graph name=\"g1\" grid=\"(1 2\" />"'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g1\" grid=\"(1 2\" />"'
            - 'after the load: unexpected warning doenet-i0058 at "<graph name=\"g2\" grid=\"1, (2\" />"'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g2\" grid=\"1, (2\" />"'
            - 'after the load: unexpected warning doenet-i0058 at "minima=\"(1, 2) (3, 4\""'
            - 'after the load: unexpected warning doenet-w0106 at "minima=\"(1, 2) (3, 4\""'
            - 'after the load: unexpected warning doenet-i0058 at "excludeCombinations=\"(1 2) (2 1\""'
            - 'after the load: unexpected warning doenet-w0106 at "excludeCombinations=\"(1 2) (2 1\""'
            - 'after the load: unexpected warning doenet-i0058 at "excludeCombinations=\"(2 3) (3 2\""'
            - 'after the load: unexpected warning doenet-w0106 at "excludeCombinations=\"(2 3) (3 2\""'
```

```yaml case
name: unbalanced brackets in a select's options and a repeat's for are an info for texts and a warning for maths
doenetML: |
    <p><select name="s" numToSelect="2" type="text">a) b, c</select>|<repeat for="(1, 2" valueName="v" type="text">[$v]</repeat></p>
    <p><select name="t" numToSelect="2">(a b</select>|<repeat for="(1, 2" valueName="v">[$v]</repeat></p>
expect:
    shows: "«a», «b»|[(1], [2] «c», «d»|⟦⟧"
    diagnostics:
        - { level: info, marks: '<select name="s" numToSelect="2" type="text">a) b, c</select>', quotes: ["<select>"], code: doenet-i0058 }
        - { level: info, marks: 'for="(1, 2"', quotes: ["<repeat>"], code: doenet-i0058 }
        - { level: warning, marks: '<select name="t" numToSelect="2">(a b</select>', quotes: ["<select>"], code: doenet-i0058 }
        - { level: error, marks: 'for="(1, 2"', quotes: ["<repeat>"] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the for, and the repeat is made"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "for=\"(1, 2\"" quoting ["<repeat>"]'
            - 'after the load: unexpected warning doenet-i0058 at "for=\"(1, 2\""'
    cells:
        ref: "#5234"
        reason: "a warning at the for, and the repeat is made"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "for=\"(1, 2\"" quoting ["<repeat>"]'
            - 'after the load: unexpected warning doenet-i0058 at "for=\"(1, 2\""'
```

```yaml case
name: a copy and an extend of a list of texts, and a paragraph's extend and copy, split it as the list does
doenetML: |
    <p name="p1"><list type="text" name="t"><text>x</text>, hello world</list></p>
    <p><list name="t2" copy="$t" />|<list name="t3" extend="$t" /></p>
    <p name="p2" extend="$p1" />
    <p name="p3" copy="$p2" />
    <p>$t.numItems $t2.numItems $t3.numItems $p2.t.numItems $p3.t.numItems|$t2[2]|$t3[2]|$p2.t[2]|$p3.t[2]</p>
expect: { shows: "x, hello world x, hello world|x, hello world x, hello world x, hello world 2 2 2 2 2|hello world|hello world|hello world|hello world" }
```

```yaml case
name: an operator's operands are split by the list rule, at a comma or at spaces
doenetML: |
    <setup><number name="a">3</number><number name="b">4</number></setup>
    <p><sum simplify>1 + 1, 3</sum>|<sum>1 2 3</sum>|<sum>$a $b</sum>|<sum>$a, $b, 1</sum>|<max simplify>1 + 5, 3</max>|<and>1 < 2, 3 > 2</and></p>
expect: { shows: "5|6|7|8|6|true" }
expectedFailures:
    cells:
        ref: "#4726"
        reason: "comparisons in an <and>'s text are refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<and>1 < 2, 3 > 2</and>"'
```

```yaml case
name: in a math operator, references with nothing between them are one operand, their product
doenetML: |
    <setup><number name="x">3</number><number name="y">5</number></setup>
    <p name="p"><sum>$x$y 7</sum>|<sum>$x $y, 2</sum>|<sum>2$x 7</sum></p>
    <p name="q"><max>$x$y 7</max>|<count>$x$y 7</count>|<median>$x$y 7</median>|<mod>$x$y 4</mod></p>
    <p name="r"><cumulativeSum>$x$y 7</cumulativeSum>|<sum><list type="number">1 2</list> $x$y</sum></p>
    <setup><list type="number" name="l">4 6</list><function name="f">x+1</function></setup>
    <p name="s"><sum>$l[1]$y 7</sum>|<sum>$$f(1)$x 7</sum></p>
expect:
    showsOf:
        - { name: p, shows: "22|17|13" }
        - { name: q, shows: "15|2|11|3" }
        - { name: r, shows: "15, 22|18" }
        - { name: s, shows: "27|13" }
expectedFailures:
    js:
        ref: "#5717"
        reason: "each reference is an operand of its own"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: s shows'
    cells:
        ref: "#5718"
        reason: "with no comma, each reference is an operand of its own"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: s shows'
```

```yaml case
name: in a tag that finds, counts or orders, references with nothing between them are one item, their product
doenetML: |
    <setup><number name="x">3</number><number name="y">5</number></setup>
    <p name="p"><tally>$x$y 15 7</tally>|<indexOf target="15">$x$y 7</indexOf>|<searchSorted target="16">$x$y 17</searchSorted></p>
    <p name="q"><sortIndices>$x$y 7</sortIndices>|<argMin>$x$y 7 4</argMin>|<argMax>$x$y 7</argMax></p>
expect:
    showsOf: [{ name: p, shows: "1, 2|1|2" }, { name: q, shows: "2, 1|3|1" }]
expectedFailures:
    cells:
        ref: "#5718"
        reason: "each reference is an item of its own"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: in a tag that finds, counts or orders, references with a space between them are two items, with text beside them too
doenetML: |
    <setup><number name="x">3</number><number name="y">5</number></setup>
    <p name="p"><sort type="number">$x $y 7</sort>|<indexOf target="7">$x $y 7</indexOf>|<tally>$x $y 7</tally></p>
    <p name="q"><sortIndices>$x $y 7</sortIndices>|<argMax>$x $y 7</argMax></p>
expect:
    showsOf: [{ name: p, shows: "3, 5, 7|3|1, 1, 1" }, { name: q, shows: "1, 2, 3|3" }]
expectedFailures:
    js:
        ref: "#1980"
        reason: "with text beside them, the two are one item, their product"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: in a tag that finds, counts or orders texts, references with nothing between them are one text
doenetML: |
    <setup><text name="a">hi</text><text name="b">yo</text></setup>
    <p name="p"><sortIndices type="text">$a$b c</sortIndices>|<indexOf type="text" target="hiyo">$a$b c</indexOf>|<tally type="text">$a$b c hiyo</tally></p>
expect: { showsOf: [{ name: p, shows: "2, 1|1|1, 2" }] }
expectedFailures:
    cells:
        ref: "#5718"
        reason: "each reference is an item of its own"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a comparison is one operand of a logical operator, the references in it included
principle: VALUES-1.4
doenetML: |
    <setup><number name="x">3</number><number name="y">5</number><boolean name="t">true</boolean></setup>
    <p name="p"><or>false, $x = 3</or>|<and>$x$y = 15, $t</and>|<xor>$x = 3, $y = 5</xor></p>
expect: { showsOf: [{ name: p, shows: "true|true|false" }] }
expectedFailures:
    js:
        ref: "#5717"
        reason: "each reference is an operand of its own, a type mix"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected warning doenet-w0203 at "$x"'
            - 'after the load: unexpected warning doenet-w0203 at "$y"'
    cells:
        ref: "#4726"
        reason: "a comparison is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-unsupported at "<or>false, $x = 3</or>"'
            - 'after the load: unexpected error cells-unsupported at "<and>$x$y = 15, $t</and>"'
            - 'after the load: unexpected error cells-unsupported at "<xor>$x = 3, $y = 5</xor>"'
```

```yaml case
name: booleans by reference with nothing between them are one entry, false with an error at each, in a list and in an operator
principle: VALUES-1.4
doenetML: |
    <setup><boolean name="t">true</boolean><boolean name="f">false</boolean></setup>
    <p name="p"><list type="boolean">$t$t true</list></p>
    <p name="q"><and>$t$t true</and></p>
    <p name="r"><xor>$t$f true</xor></p>
expect:
    showsOf: [{ name: p, shows: "false, true ⟦⟧ ⟦⟧" }, { name: q, shows: "false ⟦⟧ ⟦⟧" }, { name: r, shows: "true ⟦⟧ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: $t }
        - { level: error, marks: $t }
        - { level: error, marks: $t }
        - { level: error, marks: $t }
        - { level: error, marks: $t }
        - { level: error, marks: $f }
expectedFailures:
    js:
        ref: "#5717, #3311, #2854"
        reason: "each is an operand of its own in an operator, and in a list the entry has no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: no error at "$t"'
            - 'after the load: no error at "$f"'
    cells:
        ref: "#5718, #4885"
        reason: "each is an entry of its own"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: no error at "$t"'
            - 'after the load: no error at "$f"'
```

```yaml case
name: a tag is an entry of its own in a list, beside a reference, text, another tag or a comma
doenetML: |
    <setup><number name="a">3</number><number name="b">5</number></setup>
    <p name="p"><list>$a<number>7</number>2</list>|<list>x<math>y</math> z</list>|<list type="number"><number>7</number>, 2, <number>6</number></list></p>
    <p name="q"><list type="number"><number>7</number><number>6</number>, 2</list>|<list type="number"><number>7</number>2 $b</list>|<list>x y<math>a</math>z, w</list></p>
expect:
    showsOf: [{ name: p, shows: "3, 7, 2|x, y, z|7, 2, 6" }, { name: q, shows: "7, 6, 2|7, 2, 5|x y, a, z, w" }]
```

```yaml case
name: a tag is an entry of its own in a list of texts, beside a reference, text, another tag or a comma
doenetML: |
    <setup><text name="t">hi</text></setup>
    <p name="p"><list type="text">$t<text>c</text>d</list>|<list type="text"><text>c</text><text>d</text>, e</list>|<list type="text"><text>c</text> e, f g</list></p>
    <p name="q"><sort type="text"><text>d</text>c b</sort>|<sort type="text"><text>d</text>, c b, $t</sort></p>
expect:
    showsOf: [{ name: p, shows: "hi, c, d|c, d, e|c, e, f g" }, { name: q, shows: "b, c, d|c b, d, hi" }]
```

```yaml case
name: a comma beside a tag separates it from what is next to it, and two in a row or one at an end make an empty entry
doenetML: |
    <p name="p"><list><math>a</math>, <math>b</math></list>|<list><math>a</math>,, x</list>|<list><math>a</math>,</list>|<list>, <math>a</math></list></p>
    <p name="q"><list><math>a</math>,<math>b</math>,,<math>c</math></list>|<count><math>a</math>,, x</count>|<list>x y<math>a</math>(1, 2) z</list></p>
expect:
    showsOf: [{ name: p, shows: "a, b|a, ＿, x|a, ＿|＿, a" }, { name: q, shows: "a, b, ＿, c|3|x, y, a, (1, 2), z" }]
```

```yaml case
name: a tag that is several items is its items, and a wrapper of one component is that component, with text on either side
principle: [LISTS-2.5, PLACEMENT-1.1]
doenetML: |
    <p name="p"><list>9<sequence from="1" to="2"/>8</list>|<sum>9<sequence from="1" to="2"/>8</sum>|<list>9<list>1 2</list>8</list></p>
    <p name="q"><list>2<group><math>x</math></group>y</list>|<list>2<select><option><math>x</math></option></select>y</list>|<list>2<conditionalContent><case condition="true"><math>x</math></case></conditionalContent>y</list></p>
    <setup><number name="a">3</number></setup>
    <p name="r"><list type="number">2<group>$a</group></list>|<list type="number">2$a</list></p>
expect:
    showsOf: [{ name: p, shows: "9, 1, 2, 8|20|9, 1, 2, 8" }, { name: q, shows: "2, x, y|2, x, y|2, x, y" }, { name: r, shows: "2, 3|6" }]
```

```yaml case
name: a tag is an operand of its own, beside a reference, text, another tag or a comma
doenetML: |
    <setup><number name="a">3</number><boolean name="t">true</boolean></setup>
    <p name="p"><sum>$a<number>7</number>2</sum>|<count><number>7</number><number>6</number>, 2</count>|<max><number>7</number>2 $a</max></p>
    <p name="q"><sort type="number"><number>7</number>2 $a</sort>|<sortIndices><number>7</number>, 2, <number>6</number></sortIndices>|<xor><boolean>true</boolean>$t false</xor></p>
expect:
    showsOf: [{ name: p, shows: "12|3|7" }, { name: q, shows: "2, 3, 7|2, 3, 1|false" }]
```

```yaml case
name: references with nothing between them are one entry beside a tag too
doenetML: |
    <setup><number name="a">3</number><number name="b">5</number></setup>
    <p name="p"><list>$a<number>7</number>$a$b</list></p>
    <p name="q"><sum>$a<number>7</number>$a$b</sum>|<sum>$a $b<number>7</number>2, 4</sum></p>
    <p name="r"><sort type="number"><number>7</number>$a$b</sort></p>
expect:
    showsOf: [{ name: p, shows: "3, 7, 15" }, { name: q, shows: "25|28" }, { name: r, shows: "7, 15" }]
expectedFailures:
    js:
        ref: "#5717, #5725"
        reason: "each reference is an entry of its own in an operator, and in a sort beside a tag"
        fails:
            - 'after the load: q shows'
            - 'after the load: r shows'
    cells:
        ref: "#4885, #5686, #5718"
        reason: "each reference is an entry of its own"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
```

```yaml case
name: a tag or a reference inside brackets splits nothing
doenetML: |
    <setup><number name="a">3</number></setup>
    <p name="p"><list>(<number>7</number>, 2) 5</list></p>
    <p name="q"><sum>(<math>x</math>, 2) (1, 3)</sum></p>
    <p name="r"><count>(<number>7</number>, 2), 5</count></p>
    <p name="s"><sum>($a, 2) 5</sum></p>
    <p name="t"><list type="text">(<text>a</text> b) c</list></p>
expect:
    showsOf:
        - { name: p, shows: "(7, 2), 5" }
        - { name: q, shows: "(x, 2) + (1, 3)" }
        - { name: r, shows: "2" }
        - { name: s, shows: "(3, 2) + 5" }
        - { name: t, shows: "(a b), c" }
expectedFailures:
    js:
        ref: "#5723"
        reason: "the brackets are broken up"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: s shows'
            - 'after the load: t shows'
            - 'after the load: unexpected error doenet-e0098 at "<sum>(<math>x</math>, 2) (1, 3)</sum>"'
            - 'after the load: unexpected error doenet-e0098 at "<count>(<number>7</number>, 2), 5</count>"'
            - 'after the load: unexpected error doenet-e0098 at "<sum>($a, 2) 5</sum>"'
    cells:
        ref: "#5723"
        reason: "a tag inside brackets is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: r shows'
            - 'after the load: t shows'
            - 'after the load: unexpected error cells-unsupported at "<list>(<number>7</number>, 2) 5</list>"'
            - 'after the load: unexpected error cells-unsupported at "<sum>(<math>x</math>, 2) (1, 3)</sum>"'
            - 'after the load: unexpected error cells-unsupported at "<count>(<number>7</number>, 2), 5</count>"'
            - 'after the load: unexpected error cells-unsupported at "<list type=\"text\">(<text>a</text> b) c</list>"'
```

```yaml case
name: half an expression that a tag splits off is a warning, and stays as it is; a list of texts has none
doenetML: |
    <p name="p"><list><math>7</math>/2</list></p>
    <p name="q"><sum><number>7</number>^2</sum></p>
    <p name="r"><list type="text"><number>7</number>/2</list></p>
    <p name="s"><list><math>7</math>-<math>2</math></list>|<sum><number>7</number>-2</sum></p>
expect:
    showsOf:
        - { name: p, shows: '7, \frac{＿}{2}' }
        - { name: q, shows: '7 + ＿^{2}' }
        - { name: r, shows: "7, /2" }
        - { name: s, shows: "7, -, 2|5" }
    diagnostics: [{ level: warning, marks: /2 }, { level: warning, marks: ^2 }, { level: warning, marks: "-" }]
expectedFailures:
    js:
        ref: "#2747"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "/2"'
            - 'after the load: no warning at "^2"'
            - 'after the load: no warning at "-"'
    cells:
        ref: "#4704, #5724"
        reason: "no warning in a list, and an error in an operator"
        fails:
            - 'after the load: no warning at "/2"'
            - 'after the load: no warning at "^2"'
            - 'after the load: no warning at "-"'
            - 'after the load: q shows'
            - 'after the load: unexpected error cells-bad-math at "<sum><number>7</number>^2</sum>"'
```

```yaml case
name: a copy of a sort, an indexOf, a tally or a sortIndices that writes another type reads the text written in its source as that type
doenetML: |
    <p name="s"><sort name="a">10 3 1/2</sort>|<sort copy="$a" type="text"/>|<sort copy="$a" type="number"/>|<sort copy="$a"/></p>
    <p name="t"><sort name="b" type="text">10 3 1</sort>|<sort copy="$b" type="number"/></p>
    <p name="i"><indexOf name="c" target="1">01 1</indexOf>|<indexOf copy="$c" type="text"/></p>
    <p name="u"><tally name="d">1 01 1</tally>|<tally copy="$d" type="text"/></p>
    <p name="v"><sortIndices name="e">10 3 1</sortIndices>|<sortIndices copy="$e" type="text"/></p>
expect: { showsOf: [{ name: s, shows: '\frac{1}{2}, 3, 10|1/2, 10, 3|0.5, 3, 10|\frac{1}{2}, 3, 10' }, { name: t, shows: "1, 10, 3|1, 3, 10" }, { name: i, shows: "1|2" }, { name: u, shows: "3|1, 2" }, { name: v, shows: "3, 2, 1|3, 1, 2" }] }
```

```yaml case
name: a copy, with a type of its own, of a sort that a group's extend holds sorts what the source holds as that type
principle: COPIES-2.4
doenetML: |
    <group name="A" hide><group name="g"><sort name="s">10 3 1</sort></group></group><group name="B" hide><group name="gB" extend="$A.g"/></group>
    <p name="p"><sort copy="$B.gB.s" type="text" hide="false"/></p>
expect: { showsOf: [{ name: p, shows: "1, 10, 3" }] }
```

```yaml case
name: a copy that writes type number, of a sort of texts or of numbers holding references to numbers, sorts them all as numbers
principle: LISTS-2.5
doenetML: |
    <setup><number name="x">5</number><number name="y">20</number></setup>
    <p name="p"><sort name="t" type="text">$x 10 3 $y</sort>|<sort copy="$t" type="number"/></p><p name="q"><sort name="s">10 $x 3 1/2</sort>|<sort copy="$s" type="number"/></p>
expect: { showsOf: [{ name: p, shows: "10, 20, 3, 5|3, 5, 10, 20" }, { name: q, shows: '\frac{1}{2}, 3, 5, 10|0.5, 3, 5, 10' }] }
expectedFailures:
    js:
        ref: "#4391"
        reason: "a type written on a sort does not convert an item of another type: the sort and its copy are errors (e0076)"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-e0076 at "<sort name=\"t\" type=\"text\">$x 10 3 $y</sort>"'
            - 'after the load: unexpected error doenet-e0076 at "<sort copy=\"$t\" type=\"number\"/>"'
```

```yaml case
name: references written side by side in a list of numbers are one entry, their product
doenetML: |
    <number name="a">10</number> <number name="b">3</number>
    <list name="l" type="number">$a$b 7</list>
    <p name="p">$l; $l.numItems</p>
expect:
    showsOf: [{ name: p, shows: "30, 7; 2" }]
expectedFailures:
    cells:
        ref: "#4885"
        reason: "each reference is an entry of its own"
        fails:
            - "after the load: p shows"
```

```yaml case
name: references written side by side in a list of maths are one entry, their product
doenetML: |
    <math name="x">x</math> <math name="y">y</math>
    <list name="l">$x$y 7</list>
    <p name="p">$l; $l.numItems</p>
expect:
    showsOf: [{ name: p, shows: "x y, 7; 2" }]
expectedFailures:
    cells:
        ref: "#4885"
        reason: "each reference is an entry of its own"
        fails:
            - "after the load: p shows"
```

```yaml case
name: references written side by side in a list of texts are one entry, their texts joined
doenetML: |
    <text name="a">ab</text> <text name="b">cd</text>
    <list name="l" type="text">$a$b e</list>
    <p name="p">$l; $l.numItems</p>
expect:
    showsOf: [{ name: p, shows: "abcd, e; 2" }]
expectedFailures:
    cells:
        ref: "#4885"
        reason: "each reference is an entry of its own"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a point's xs written with references is split into coordinates at its spaces, or at its commas
doenetML: |
    <setup><number name="n1">3</number><number name="n2">4</number><math name="m1">x</math></setup>
    <p name="p"><point xs="$n1-$n2 $n1$m1"/>|<point xs="$n1 -$n2"/></p><p name="q"><point xs="$n1+$n2, $n2 $m1"/></p>
expect: { showsOf: [{ name: p, shows: "(-1, 3 x)|(3, -4)" }, { name: q, shows: "(7, 4 x)" }] }
expectedFailures:
    cells:
        ref: "#5771"
        reason: "an xs with commas and operators is refused"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-bad-attribute-value at "xs=\"$n1+$n2, $n2 $m1\""'
```

```yaml case
name: angle brackets group an entry of a list of points, of maths and of texts
doenetML: |
    <list type="point" name="pl">⟨5,6⟩ (1,2)</list><list type="math" name="ml">⟨5,6⟩ 7</list><list type="text" name="tl">⟨a,b⟩ c</list>
    <p name="p">$pl.numItems $pl[1] | $ml.numItems $ml[1] | $tl.numItems $tl[1]</p>
expect:
    showsOf: [{ name: p, shows: "2 (5, 6) | 2 \\langle 5, 6 \\rangle | 2 ⟨a,b⟩" }]
    diagnostics: [{ level: info, marks: '<list type="text" name="tl">⟨a,b⟩ c</list>', code: doenet-i0065 }]
expectedFailures:
    cells:
        ref: "#4653"
        reason: "no info"
        fails:
            - 'after the load: no info at "<list type=\"text\" name=\"tl\">⟨a,b⟩ c</list>"'
```

```yaml case
name: angles written as text are split as a list is, and a list among them gives its items, but not one that is an operand
principle: [LISTS-1.6, LISTS-1.7]
doenetML: |
    <setup><list name="l">0 pi</list><math name="a">pi/2</math></setup>
    <graph>
        <point name="A" x="3" y="1"><constrainToAngles>90deg</constrainToAngles></point><point name="B" x="3" y="1"><constrainToAngles>$a+pi/2</constrainToAngles></point>
        <point name="C" x="-3" y="-1"><constrainToAngles>$a $l</constrainToAngles></point><point name="D" x="0" y="3"><constrainToAngles>$l, pi/2</constrainToAngles></point>
        <point name="E" x="0" y="3"><constrainToAngles>3 pi / 2, 0</constrainToAngles></point><point name="F" x="0" y="3"><constrainToAngles>$l + 1, pi</constrainToAngles></point>
    </graph>
expect:
    renders: { A: { coords: [0, 3.1622776601683795] }, B: { coords: [-3.1622776601683795, 0] }, C: { coords: [-3.1622776601683795, 0] }, D: { coords: [0, 3] }, E: { coords: [3, 0] }, F: { coords: [-3, 0] } }
    diagnostics: [{ level: error, marks: $l }]
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, not an error"
        fails:
            - 'after the load: no error at "$l"'
            - 'after the load: unexpected warning doenet-w0203 at "$l"'
    cells:
        ref: "#5845"
        reason: "an error box in place of the point"
        fails:
            - "after the load: renders F: it is not drawn"
            - 'after the load: no error at "$l"'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"F\" x=\"0\" y=\"3\"><constrainToAngles>$l + 1, pi</constrainToAngles></point>"'
```

### LISTS-1.7: a math is one value; several values are a `<list>`

**Rule.** A `<math>` holds one value. Text read as one value (the content of `<math>`, `<number>`
and `<integer>`, the content and `coords` of `<point>`, `<vector>` and `<interval>`, a math
attribute) with a comma outside brackets is an error at load, at the tag, which suggests a
`<list>`, brackets for a tuple, or, for a number, writing it without a thousands separator. For a
math attribute (`<mathInput prefill="1, 2"/>`), the error is at the attribute, and the tag is made
as if the attribute weren't written, with an error box after it (DIAGNOSTICS-2.8). A
comma in `assumptions` is the error too, suggesting `and`. A `<math>` in error is not a list.

Several values are a `<list>`, and each math in a list is one entry, whatever its value.

- **A list in a math**, outside brackets, is a type mismatch, whatever its count: an error at the
  reference, with a blank in its place (VALUES-1.4). In brackets it is its items (LISTS-2.9).
- **A list where one value is read** elsewhere is the same mismatch, whatever its count, a list of
  one included (LISTS-1.3): in a `<number>`, as an attribute that takes one value, or as an index,
  it is an error at the reference, and a blank (the attribute is then read as not written, and the
  index reads nothing); as a `<boolean>`'s whole content it is `false`, with the error, as for
  anything that isn't a boolean (LISTS-2.8). A comparison (`$l = $m`), `elementof` and an attribute
  that takes a list read the list as a list.
- **One value compared with a list.** A list of one item equals that item (boolean.lists), and with
  `matchPartial` one right item of several earns part of the credit (ANSWERS-1.8). So what is
  reported where a plain input, or any other one value, is compared with a list
  (`<when>$i = $l</when>`) follows from what the list holds, by what is written. `matchPartial`
  counts where it applies to the condition the comparison is in: not in a `<boolean>` there, nor in
  a `<when matchPartial="false">` (answer.match-partial).

    | The list | `matchPartial` | At load, at the list |
    | --- | --- | --- |
    | holds one value | either | nothing: it works |
    | is written with no items | either | an error: they are never equal |
    | holds several, or a number that can change and is never one | no | an error: they are never equal. The message suggests `<mathInput list>` |
    | holds several, or a number that can change and is never one | yes | a warning: it can earn part of the credit, never all of it |
    | the same | yes, and another `<award>` of the same `<answer>` can give full credit | an info: it may be meant to give a first part of the credit |
    | holds a number of values that can change, and may be one | either | an info (DIAGNOSTICS-2.9) |

  Another `<award>` can give full credit when its `credit` isn't written, is 1 or more, or can change,
  and it isn't itself limited by this table to part of the credit or to none. When every award is
  limited so, each has its own diagnostic. The error stays whatever the other awards give, since the
  comparison can never hold.

  The same reasoning decides a comparison that is part of a larger condition. The error is the
  comparison's own, so it is there wherever the comparison is written: joined by `and` or `or`, under
  `not`, or with `≠`, which then always holds. In content the comparison keeps that value; an attribute
  that holds one is read as not written, as for any type mismatch (VALUES-1.4). The warning and the
  info with `matchPartial` are about the credit the award can earn: the warning only where the
  comparison is the whole `<when>` or is joined by `and`; where it is joined by `or`, an info if another
  part can give full credit, and the warning if none can; and nothing under `not` or with `≠`.

  A set isn't one value here: what a set, or a `<periodicSet>`, compared with a list gives is
  ANSWERS-1.6 and `periodicSet.value`. A text compared with a list of texts is open (#3541).

  **One value ordered against a list** (`$i < $l`) is ordered against the list's one item. A list
  that holds several, by the same table, or is written with no items, is the error, with
  `matchPartial` too, as an ordering earns no part of its credit: the comparison is `false`. A count
  that can change and may be one is an info.
- **A function given a list**, or anything else that is many things (`$$f($l)`, `$$f($P.xs)`), takes
  its items as its arguments. An entry, a property of one value, a math, a tuple and a wrapper of
  one are each one argument. A `<group>` of several is not a value: given to a function it is a type
  mismatch, an error, and a blank; collect its maths into a list first. An atom, an ion, a function
  and an interval aren't arguments either, though a `<math>` may hold an atom or an ion
  (REFERENCES-2.2): given to a function, alone or in a list, each is a type mismatch too, and so is
  a container, such as a `<p>`. A component with no value, such as a circle, is an error too, with a
  blank (VALUES-1.4). Too many or too few arguments is a warning (an error at the attribute where
  they are written in an `<evaluate>`'s `input`, evaluate.value), or an info, at load, when a value
  that can change decides the count. An input that holds one value is one argument whatever is typed in it, so
  `$$f($t)` of a function of two variables is a warning. A list input given as all of the arguments
  may be empty, too few, so there is an info at the reference (DIAGNOSTICS-2.9).
- **`<mathInput list>`** (written as a literal) holds a list of maths: `$mi[2]` is an entry. In a
  plain `<mathInput>`, an entry with a comma outside brackets is a blank, and the box keeps what was
  typed; there is no diagnostic, as the reader's entry decided it (INTERACTION-1.1,
  DIAGNOSTICS-2.9). On an `extend`, `list` can't be written (the extend is the same input); a `copy`
  decides it for itself, or keeps its source's.

**Examples.**

| Written                                                                                                                                    | Result                                                                 |
| ------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------- |
| `<math>1, 2</math><p>c</p>`                                                                                                                | shows an error box, then `c`; an error at the `<math>` (today `e0098`) |
| `<number>1,000</number>`                                                                                                                   | shows an error box; an error at the `<number>`                         |
| `<mathInput name="i"/><answer name="a"><award><when>$i = <list type="math">-1 2</list></when></award></answer>`                            | shows `[] [answer]` and an error box; an error at the `<list>`, which suggests `<mathInput list>` |
| `<point>1, 2</point>`                                                                                                                      | shows an error box; an error at the `<point>`                          |
| `<list name="l">1 2 3</list><math>$l + 1</math>`                                                                                           | shows `1, 2, 3 ＿ + 1` and an error box; an error at `$l` |
| `<setup><function name="f" variables="x y">x+y</function></setup><list name="l">1 2</list><math simplify>$$f($l)</math>`                   | shows `1, 2 3`                                                         |
| `<group name="g"><math>1</math><math>2</math></group><setup><function name="f" variables="x y">x+y</function></setup><math>$$f($g)</math>` | shows `1 2 ＿` and an error box; an error at `$g` |
| `<mathInput name="mi" list/><p>$mi[2]</p>`                                                                                                 | shows `[] ＿`, with an info at `$mi[2]`. Type `1, 2` in `mi`: `[1, 2] 2` |
| `<mathInput name="mi" prefill="1, 2"/><p>$mi</p>`                                                                                          | shows `[]`, an error box, then `＿`; an error at `prefill="1, 2"`       |
| `<setup><function name="f" variables="a b">a+b</function></setup><mathInput name="mi" list/><p><math>$$f($mi)</math></p>`                  | shows `[] ＿`, with an info at `$$f($mi)`                               |

**Exceptions.** An answer whose award is a list: ANSWERS-1.8. An input bound to a list:
INTERACTION-1.7.

**Why.** A math that is several values would be a second way to write a list, of a second type,
with special cases in every list, operator and answer.

**Related.** LISTS-1.8, LISTS-2.9, VALUES-1.4, ANSWERS-1.8, INTERACTION-1.7, DIAGNOSTICS-2.2.

**Status.** Known violations: #5832 (the cells core: `assumptions` with a comma is read as several),
#3311 (both cores: a type mismatch is a warning, and one value compared
with or ordered against a list of several gets no diagnostic, both with no error box), #5719 (the
cells core: `or` with `matchPartial` gives full credit as soon as a part earns some), #5720 (the
cells core: one value isn't ordered against a sequence of one whose length comes from a value), #3949
(the JavaScript core: no info where a value can make a count unusable), #2747 (the JavaScript core: a list where one value is read, a list input bound to a math), #2764 (`list` on an extend or copy of an input), #2825 (a math attribute in
error shows no error box), #5423 (both cores: too few arguments is an info where what is in an
argument can change), #4702 (an empty list input given as all of a function's arguments gives no
info), #4656 (the JavaScript core gives a function an atom's or an ion's symbol, a function or an
interval as a value, with no warning), #3312 (the JavaScript core: no commas between the items of a
list of labels, groups or `<m>`s), #2857 (the JavaScript core: the error box of an input's `list`
written with a reference takes the input's place), #2851 (the JavaScript core: `$$f()` of a function
of one input is given a blank, and a circle's center given as one argument is an info where the
center comes from an input), #5353 (the cells core: too few arguments in a point's coordinate or a
function's formula refuses the point or the function), #5354 (the cells core: no warning where the
function's `variables` is a reference), #5382 (both cores: a point whose `coords` is a list is a
blank), #5383 (the cells core refuses
a `numInputs` read from an input, and doesn't follow one read from a number a reader changes). Open: #3541 (a text compared with a list of texts).

**Cases.**

```yaml case
name: a math with a comma is an error
doenetML: <math>1, 2</math><p>c</p>
expect:
    shows: ⟦e0098⟧ c
    diagnostics:
        - { level: error, marks: "<math>1, 2</math>", code: doenet-e0098 }
```

```yaml case
name: a number with a comma is an error
doenetML: <number>1,000</number>
expect:
    shows: ⟦e0098⟧
    diagnostics:
        - { level: error, marks: "<number>1,000</number>", code: doenet-e0098 }
```

```yaml case
name: an integer with a comma is an error
doenetML: <integer>1, 2</integer>
expect:
    shows: ⟦e0098⟧
    diagnostics:
        - { level: error, marks: "<integer>1, 2</integer>", code: doenet-e0098 }
```

```yaml case
name: a point's content with a comma outside brackets is an error
doenetML: <point>1, 2</point>
expect:
    shows: ⟦e0098⟧
    diagnostics:
        - { level: error, marks: "<point>1, 2</point>", code: doenet-e0098 }
```

```yaml case
name: a list in a math, outside brackets, is a type mismatch
doenetML: <list name="l">1 2 3</list><math>$l + 1</math>
expect:
    shows: "1, 2, 3 ＿ + 1 ⟦⟧"
    diagnostics:
        - { level: error, marks: $l }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
```

```yaml case
name: one value compared with a list of several is an error at the list, and with a list of one it isn't
principle: VALUES-1.4
doenetML: |
    <mathInput name="i"/><setup><sequence name="s" length="3"/><list name="one">4</list></setup>
    <answer name="a"><award><when>$i = <list type="math">-1 2</list></when></award></answer>
    <p name="p"><boolean>$i = $s</boolean>|<boolean><list>5 6</list> = $i</boolean>|<boolean>$i = $one</boolean>|<boolean>$i elementof $s</boolean></p>
    <p name="c">$a.creditAchieved</p>
expect:
    shows: "[] [answer] ⟦⟧ false ⟦⟧|false ⟦⟧|false|false 0"
    diagnostics:
        - { level: error, marks: <list type="math">-1 2</list>, quotes: [<mathInput list>] }
        - { level: error, marks: $s }
        - { level: error, marks: <list>5 6</list> }
steps:
    - do: typeMath
      name: i
      value: "4"
      expect: { showsOf: [{ name: p, shows: "false ⟦⟧|false ⟦⟧|true|false" }] }
    - { do: typeMath, name: i, value: "2", expect: { showsOf: [{ name: p, shows: "false ⟦⟧|false ⟦⟧|false|true" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: c, shows: "0" }] } }
expectedFailures:
    js:
        ref: "#3311"
        reason: "no error, and no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list type=\"math\">-1 2</list>"'
            - 'no error at "$s"'
            - 'no error at "<list>5 6</list>"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeMath): p shows'
    cells:
        ref: "#3311"
        reason: "no error, and no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list type=\"math\">-1 2</list>"'
            - 'no error at "$s"'
            - 'no error at "<list>5 6</list>"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeMath): p shows'
```

```yaml case
name: one value compared with a list of several with matchPartial earns part of the credit, a warning at the list, also where another award gives less than full credit or is limited too
principle: ANSWERS-1.8
doenetML: |
    <mathInput name="i"/>
    <answer name="a"><award><when matchPartial>$i = <list type="math">-1 2</list></when></award></answer>
    <answer name="b"><award><when matchPartial>$i = <list type="math">-1 3</list></when></award><award credit="0.5"><when>$i = 7</when></award></answer>
    <answer name="c"><award><when matchPartial>$i = <list type="math">-1 4</list></when></award><award><when matchPartial>$i = <list type="math">-1 5</list></when></award></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved $c.creditAchieved</p>
expect:
    shows: "[] [answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: warning, marks: <list type="math">-1 2</list>, quotes: [<mathInput list>] }
        - { level: warning, marks: <list type="math">-1 3</list> }
        - { level: warning, marks: <list type="math">-1 4</list> }
        - { level: warning, marks: <list type="math">-1 5</list> }
steps:
    - { do: typeMath, name: i, value: "-1", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0.5 0 0" }] } }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "0.5 0.5 0" }] } }
    - { do: submit, name: c, expect: { showsOf: [{ name: p, shows: "0.5 0.5 0.5" }] } }
expectedFailures:
    js:
        ref: "#3311"
        reason: "no warning at the list"
        fails:
            - 'no warning at "<list type=\"math\">-1 2</list>"'
            - 'no warning at "<list type=\"math\">-1 3</list>"'
            - 'no warning at "<list type=\"math\">-1 4</list>"'
            - 'no warning at "<list type=\"math\">-1 5</list>"'
    cells:
        ref: "#3311"
        reason: "no warning at the list"
        fails:
            - 'no warning at "<list type=\"math\">-1 2</list>"'
            - 'no warning at "<list type=\"math\">-1 3</list>"'
            - 'no warning at "<list type=\"math\">-1 4</list>"'
            - 'no warning at "<list type=\"math\">-1 5</list>"'
```

```yaml case
name: one value compared with a list of several with matchPartial is an info where another award can give full credit
principle: ANSWERS-1.8
doenetML: |
    <mathInput name="i"/><mathInput name="k" prefill="0.5"/>
    <answer name="a"><award><when matchPartial>$i = <list type="math">-1 2</list></when></award><award><when>$i = 7</when></award></answer>
    <answer name="b"><award><when matchPartial>$i = <list type="math">-1 3</list></when></award><award credit="$k"><when>$i = 7</when></award></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved</p>
expect:
    shows: "[] [0.5] [answer] [answer] 0 0"
    diagnostics:
        - { level: info, marks: <list type="math">-1 2</list> }
        - { level: info, marks: <list type="math">-1 3</list> }
        - { level: info, marks: credit="$k" }
steps:
    - { do: typeMath, name: i, value: "-1", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "0.5 0" }] } }
    - { do: typeMath, name: i, value: "7", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1 0" }] } }
expectedFailures:
    js:
        ref: "#3311, #3949"
        reason: "no info at the list, nor at a credit a reader can make unusable"
        fails:
            - 'no info at "<list type=\"math\">-1 2</list>"'
            - 'no info at "<list type=\"math\">-1 3</list>"'
            - 'no info at "credit=\"$k\""'
    cells:
        ref: "#3311, #3949"
        reason: "no info at the list, nor at a credit a reader can make unusable"
        fails:
            - 'no info at "<list type=\"math\">-1 2</list>"'
            - 'no info at "<list type=\"math\">-1 3</list>"'
            - 'no info at "credit=\"$k\""'
```

```yaml case
name: an award whose one value can never equal its list is an error whatever another award gives, and gives no full credit itself
principle: ANSWERS-1.8
doenetML: |
    <mathInput name="i"/>
    <answer name="a"><award><when>$i = <list type="math">-1 2</list></when></award><award><when>$i = 7</when></award></answer>
    <answer name="b"><award><when>$i = <list type="math">-1 3</list></when></award><award><when matchPartial>$i = <list type="math">-1 4</list></when></award></answer>
    <p name="p">$a.creditAchieved $b.creditAchieved</p>
expect:
    shows: "[] [answer] ⟦⟧ [answer] ⟦⟧ 0 0"
    diagnostics:
        - { level: error, marks: <list type="math">-1 2</list> }
        - { level: error, marks: <list type="math">-1 3</list> }
        - { level: warning, marks: <list type="math">-1 4</list> }
steps:
    - { do: typeMath, name: i, value: "7", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1 0" }] } }
expectedFailures:
    js:
        ref: "#3311"
        reason: "no error, no error box, and no warning at a list"
        fails:
            - 'after the load: shows'
            - 'no error at "<list type=\"math\">-1 2</list>"'
            - 'no error at "<list type=\"math\">-1 3</list>"'
            - 'no warning at "<list type=\"math\">-1 4</list>"'
    cells:
        ref: "#3311"
        reason: "no error, no error box, and no warning at a list"
        fails:
            - 'after the load: shows'
            - 'no error at "<list type=\"math\">-1 2</list>"'
            - 'no error at "<list type=\"math\">-1 3</list>"'
            - 'no warning at "<list type=\"math\">-1 4</list>"'
```

```yaml case
name: one value compared with a list of several in a larger condition, with not equal, or with a list written with no items, is an error at the list
principle: VALUES-1.4
doenetML: |
    <mathInput name="i"/>
    <p name="p"><boolean>$i = <list>1 2</list> or $i = 3</boolean>|<boolean>not ($i = <list>3 4</list>)</boolean>|<boolean>$i != <list>5 6</list></boolean>|<boolean>$i = <list/></boolean>|<boolean>$i = 3 and $i = <list>7 8</list></boolean></p>
expect:
    showsOf: [{ name: p, shows: "false ⟦⟧|true ⟦⟧|true ⟦⟧|false ⟦⟧|false ⟦⟧" }]
    diagnostics:
        - { level: error, marks: <list>1 2</list> }
        - { level: error, marks: <list>3 4</list> }
        - { level: error, marks: <list>5 6</list> }
        - { level: error, marks: <list/> }
        - { level: error, marks: <list>7 8</list> }
steps:
    - { do: typeMath, name: i, value: "3", expect: { showsOf: [{ name: p, shows: "true ⟦⟧|true ⟦⟧|true ⟦⟧|false ⟦⟧|false ⟦⟧" }] } }
expectedFailures:
    js:
        ref: "#3311"
        reason: "no error, and no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "<list>1 2</list>"'
            - 'no error at "<list>3 4</list>"'
            - 'no error at "<list>5 6</list>"'
            - 'no error at "<list/>"'
            - 'no error at "<list>7 8</list>"'
            - 'after step 1 (typeMath): p shows'
    cells:
        ref: "#3311"
        reason: "no error, and no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "<list>1 2</list>"'
            - 'no error at "<list>3 4</list>"'
            - 'no error at "<list>5 6</list>"'
            - 'no error at "<list/>"'
            - 'no error at "<list>7 8</list>"'
            - 'after step 1 (typeMath): p shows'
```

```yaml case
name: a list whose count can change and is never one is compared as a list of several
principle: VALUES-1.4
doenetML: |
    <mathInput name="i"/><mathInput name="n" prefill="0"/>
    <p name="p"><boolean>$i = <list>1 2 <sequence length="$n"/></list></boolean></p>
expect:
    showsOf: [{ name: p, shows: "false ⟦⟧" }]
    diagnostics:
        - { level: error, marks: <list>1 2 <sequence length="$n"/></list> }
        - { level: info, marks: length="$n" }
steps:
    - { do: typeMath, name: i, value: "1", expect: { showsOf: [{ name: p, shows: "false ⟦⟧" }] } }
expectedFailures:
    js:
        ref: "#3311, #3949"
        reason: "no error, and no error box; no info at a length a reader can make unusable"
        fails:
            - 'after the load: p shows'
            - 'no error at "<list>1 2 <sequence length=\"$n\"/></list>"'
            - 'no info at "length=\"$n\""'
            - 'after step 1 (typeMath): p shows'
    cells:
        ref: "#3311, #3949"
        reason: "no error, and no error box; no info at a length a reader can make unusable"
        fails:
            - 'after the load: p shows'
            - 'no error at "<list>1 2 <sequence length=\"$n\"/></list>"'
            - 'no info at "length=\"$n\""'
            - 'after step 1 (typeMath): p shows'
```

```yaml case
name: one value ordered against a list of one is ordered against its item, and against one of several, or with no items, is an error at the list
principle: VALUES-1.4
doenetML: |
    <mathInput name="i" prefill="1"/><mathInput name="n" prefill="2"/>
    <p name="p"><boolean>$i &lt; <list>4</list></boolean>|<boolean><list>4</list> >= $i</boolean>|<boolean>$i &lt; <list>5 6</list></boolean>|<boolean><list>7 8</list> > $i</boolean>|<boolean>$i &lt;= <list/></boolean>|<boolean>$i &lt; <list>1 2 <sequence length="$n"/></list></boolean></p>
    <answer name="a"><award><when matchPartial>$i &lt; <list>9 10</list></when></award></answer>
expect:
    showsOf: [{ name: p, shows: "true|true|false ⟦⟧|false ⟦⟧|false ⟦⟧|false ⟦⟧" }]
    diagnostics:
        - { level: error, marks: <list>5 6</list> }
        - { level: error, marks: <list>7 8</list> }
        - { level: error, marks: <list/> }
        - { level: error, marks: <list>1 2 <sequence length="$n"/></list> }
        - { level: info, marks: length="$n" }
        - { level: error, marks: <list>9 10</list> }
steps:
    - { do: typeMath, name: i, value: "6", expect: { showsOf: [{ name: p, shows: "false|false|false ⟦⟧|false ⟦⟧|false ⟦⟧|false ⟦⟧" }] } }
expectedFailures:
    js:
        ref: "#3311, #3949"
        reason: "no error, and no error box; and no info that a reader can make `$n` no count"
        fails:
            - 'after the load: p shows'
            - 'no error at "<list>5 6</list>"'
            - 'no error at "<list>7 8</list>"'
            - 'no error at "<list/>"'
            - 'no error at "<list>1 2 <sequence length=\"$n\"/></list>"'
            - 'no info at "length=\"$n\""'
            - 'no error at "<list>9 10</list>"'
            - 'after step 1 (typeMath): p shows'
    cells:
        ref: "#3311, #3949"
        reason: "no error, and no error box; and no info that a reader can make `$n` no count"
        fails:
            - 'after the load: p shows'
            - 'no error at "<list>5 6</list>"'
            - 'no error at "<list>7 8</list>"'
            - 'no error at "<list/>"'
            - 'no error at "<list>1 2 <sequence length=\"$n\"/></list>"'
            - 'no info at "length=\"$n\""'
            - 'no error at "<list>9 10</list>"'
            - 'after step 1 (typeMath): p shows'
```

```yaml case
name: one value ordered against a list whose count can change, and may be one, is an info at the list
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="i" prefill="0"/><mathInput name="n" prefill="2"/><setup><sequence name="s" length="$n"/></setup>
    <p name="p"><boolean>$i &lt; $s</boolean></p>
expect:
    showsOf: [{ name: p, shows: "false" }]
    diagnostics:
        - { level: info, marks: $s }
        - { level: info, marks: length="$n" }
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "true" }] } }
expectedFailures:
    js:
        ref: "#3311, #3949"
        reason: "no info at the list; and no info that a reader can make `$n` no count"
        fails:
            - 'no info at "$s"'
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3311, #3949, #5720"
        reason: "no info at the list, and one value isn't ordered against a sequence of one whose length comes from a value; and no info that a reader can make `$n` no count"
        fails:
            - 'no info at "$s"'
            - 'no info at "length=\"$n\""'
            - 'after step 1 (typeMath): p shows'
```

```yaml case
name: an attribute that compares one value with a list of several is read as not written, with an error at the list
principle: DIAGNOSTICS-2.8
doenetML: |
    <mathInput name="i"/><setup><list name="l">1 2</list></setup>
    <p hide="$i != $l">a</p><p hide="$i = $l">b</p><p hide="$i = 4">c</p>
expect:
    shows: "[] a ⟦⟧ b ⟦⟧ c"
    diagnostics:
        - { level: error, marks: $l }
        - { level: error, marks: $l }
steps:
    - { do: typeMath, name: i, value: "4", expect: { shows: "[4] a ⟦⟧ b ⟦⟧" } }
expectedFailures:
    js:
        ref: "#3311"
        reason: "no error, and no error box: the comparison's value is used"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'after step 1 (typeMath): shows'
    cells:
        ref: "#3311"
        reason: "no error, and no error box: the comparison's value is used"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'after step 1 (typeMath): shows'
```

```yaml case
name: one value compared with a list of several with matchPartial is a warning where and joins it, an info where or joins it with a part that can give full credit, and nothing under not or with not equal
principle: ANSWERS-1.8
doenetML: |
    <mathInput name="i"/>
    <answer name="a"><award><when matchPartial>$i = <list>1 2</list> and $i = 1</when></award></answer>
    <answer name="b"><award><when matchPartial>$i = <list>1 3</list> or $i = 7</when></award></answer>
    <answer name="c"><award><when matchPartial>not ($i = <list>1 4</list>)</when></award></answer>
    <answer name="d"><award><when matchPartial>$i != <list>1 5</list></when></award></answer>
    <answer name="e"><award><when matchPartial>$i = <list>1 6</list> or $i = <list>1 7</list></when></award></answer>
    <p name="p">$b.creditAchieved $d.creditAchieved $e.creditAchieved</p>
expect:
    shows: "[] [answer] [answer] [answer] [answer] [answer] 0 0 0"
    diagnostics:
        - { level: warning, marks: <list>1 2</list> }
        - { level: info, marks: <list>1 3</list> }
        - { level: warning, marks: <list>1 6</list> }
        - { level: warning, marks: <list>1 7</list> }
steps:
    - { do: typeMath, name: i, value: "7", expect: {} }
    - { do: submit, name: b, expect: { showsOf: [{ name: p, shows: "1 0 0" }] } }
    - { do: submit, name: d, expect: { showsOf: [{ name: p, shows: "1 1 0" }] } }
    - { do: typeMath, name: i, value: "1", expect: {} }
    - { do: submit, name: e, expect: { showsOf: [{ name: p, shows: "1 1 0.5" }] } }
expectedFailures:
    js:
        ref: "#3311"
        reason: "no warning, and no info, at the list"
        fails:
            - 'no warning at "<list>1 2</list>"'
            - 'no info at "<list>1 3</list>"'
            - 'no warning at "<list>1 6</list>"'
            - 'no warning at "<list>1 7</list>"'
    cells:
        ref: "#3311, #5719"
        reason: "no warning, and no info, at the list; `or` gives 1, not the credit of the best part"
        fails:
            - 'no warning at "<list>1 2</list>"'
            - 'no info at "<list>1 3</list>"'
            - 'no warning at "<list>1 6</list>"'
            - 'no warning at "<list>1 7</list>"'
            - 'after step 5 (submit): p shows'
```

```yaml case
name: one value compared with a list whose count can change, and may be one, is an info at the list, with matchPartial or without
principle: [DIAGNOSTICS-2.9, ANSWERS-1.8]
doenetML: |
    <mathInput name="i"/><mathInput name="n" prefill="2"/><setup><sequence name="s" length="$n"/><sequence name="t" length="$n"/></setup>
    <p name="p"><boolean>$i = $s</boolean></p><answer name="a"><award><when matchPartial>$i = $t</when></award></answer><p name="c">$a.creditAchieved</p>
expect:
    showsOf: [{ name: p, shows: "false" }, { name: c, shows: "0" }]
    diagnostics:
        - { level: info, marks: $s }
        - { level: info, marks: $t }
        - { level: info, marks: 'length="$n"' }
        - { level: info, marks: 'length="$n"' }
steps:
    - { do: typeMath, name: n, value: "1", expect: {} }
    - { do: typeMath, name: i, value: "1", expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: submit, name: a, expect: { showsOf: [{ name: c, shows: "1" }] } }
expectedFailures:
    js:
        ref: "#3311, #3949"
        reason: "no info at the list, nor at a length a reader can make unusable"
        fails:
            - 'no info at "$s"'
            - 'no info at "$t"'
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3311, #3949"
        reason: "no info at the list, nor at a length a reader can make unusable"
        fails:
            - 'no info at "$s"'
            - 'no info at "$t"'
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a list input compared with a list of several is no mismatch
principle: ANSWERS-1.8
doenetML: |
    <mathInput list name="i"/><answer name="a"><award><when>$i = <list type="math">-1 2</list></when></award></answer>
    <p name="c">$a.creditAchieved</p>
expect:
    shows: "[] [answer] 0"
steps:
    - { do: typeMath, name: i, value: "-1, 2", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: c, shows: "1" }] } }
```

```yaml case
name: a function given a list takes its items as arguments
doenetML: <setup><function name="f" variables="x y">x+y</function></setup><list name="l">1 2</list><math simplify>$$f($l)</math>
expect: { shows: "1, 2 3" }
```

```yaml case
name: a group of several given to a function is a type mismatch
doenetML: <group name="g"><math>1</math><math>2</math></group><setup><function name="f" variables="x y">x+y</function></setup><math>$$f($g)</math>
expect:
    shows: "1 2 ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $g }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$g"'
            - 'unexpected warning doenet-w0203 at "$g"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$g"'
            - 'unexpected warning doenet-w0203 at "$g"'
```

```yaml case
name: a function given too many arguments is a blank, with a warning
doenetML: <setup><function name="f">x^2</function></setup><p>$$f(1,2) $$f(3)</p>
expect:
    shows: ＿ 9
    diagnostics:
        - { level: warning, marks: "$$f(1,2)", code: doenet-w0249 }
```

```yaml case
name: a list input holds a list of maths
doenetML: <mathInput name="mi" list/><p>$mi[2]</p>
expect: { shows: "[] ＿", diagnostics: [{ level: info, marks: '$mi[2]' }] }
steps:
    - do: typeMath
      name: mi
      value: 1, 2
      expect: { shows: "[1, 2] 2" }
    - do: reload
      expect: { shows: "[1, 2] 2" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$mi[2]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$mi[2]"'
```

```yaml case
name: a comma entry in a plain math input is a blank, with no diagnostic
doenetML: <mathInput name="mi" prefill="3"/><p>$mi</p>
expect: { shows: "[3] 3" }
steps:
    - do: typeMath
      name: mi
      value: 1,2
      expect:
          shows: "[1,2] ＿"
    - do: typeMath
      name: mi
      value: "(1, 2)"
      expect: { shows: "[(1, 2)] (1, 2)" }
    - do: typeMath
      name: mi
      value: "\\{1, 2\\}"
      expect:
          references:
              - { ref: $mi, value: "{1, 2}" }
    - do: typeMath
      name: mi
      value: "[1, 2)"
      expect: { shows: "[[1, 2)] [1, 2)" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes when a list is typed into a plain input"
        fails:
            - 'after step 1 (typeMath): unexpected info doenet-i0066 at "<mathInput name=\"mi\" prefill=\"3\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.5
name: a plain math input bound to a math in error is bound to a blank, and a list entered is a blank
doenetML: <math name="m">1, 2</math><p>c</p><mathInput name="bound" bindValueTo="$m"/><p>$bound</p>
expect:
    shows: ⟦e0098⟧ c [] ＿
    diagnostics:
        - { level: error, marks: "<math name=\"m\">1, 2</math>", code: doenet-e0098 }
steps:
    - do: typeMath
      name: bound
      value: "3, 4"
      expect:
          shows: ⟦e0098⟧ c [3, 4] ＿
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes when a list is typed into a plain input"
        fails:
            - 'after step 1 (typeMath): unexpected info doenet-i0066 at "<mathInput name=\"bound\" bindValueTo=\"$m\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a math attribute with a comma is an error at the attribute, and the input is made as if it weren't written
doenetML: <mathInput name="mi" prefill="1, 2"/><p>$mi</p>
expect:
    shows: "[]⟦e0098⟧＿"
    diagnostics:
        - { level: error, marks: 'prefill="1, 2"', code: doenet-e0098 }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect:
          shows: "[3]⟦e0098⟧3"
    - do: typeMath
      name: mi
      value: "3, 4"
      expect:
          shows: "[3, 4]⟦e0098⟧＿"
expectedFailures:
    js:
        ref: "#2825, #3949"
        reason: "the attribute's error shows no box; an info comes when a list is typed into a plain input"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): shows'
            - 'after step 2 (typeMath): shows'
            - 'after step 2 (typeMath): unexpected info doenet-i0066 at "<mathInput name=\"mi\" prefill=\"1, 2\"/>"'
```

```yaml case
name: a list that is a math's whole content, or written in one outside brackets, is a type mismatch
doenetML: <setup><sequence name="s" to="4"/></setup><p><math>$s</math>|<math>2<sequence to="4"/></math></p>
expect:
    shows: "＿ ⟦⟧|2 ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $s }
        - { level: error, marks: <sequence to="4"/> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$s"'
            - 'no error at "<sequence to=\"4\"/>"'
            - 'unexpected warning doenet-w0203 at "$s"'
            - 'unexpected warning doenet-w0203 at "<sequence to=\"4\"/>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$s"'
            - 'no error at "<sequence to=\"4\"/>"'
            - 'unexpected warning doenet-w0203 at "$s"'
            - 'unexpected warning doenet-w0203 at "<sequence to=\"4\"/>"'
```

```yaml case
name: a function in a math given a list takes its items
doenetML: <setup><sequence name="s" to="4"/></setup><p><math simplify>sum($s)</math></p>
expect: { shows: "10" }
```

```yaml case
name: a math with a comma beside a reference, in LaTeX, or as a thousands separator is an error, suggesting a list
doenetML: |
    <setup><math name="a">x</math></setup>
    <math>1, 2</math><math>$a, 2</math><math format="latex">\frac{1}{2}, 3</math><math>1,000</math>
expect:
    diagnostics:
        - { level: error, marks: '<math>1, 2</math>', quotes: ["<list>1, 2</list>"], code: doenet-e0098 }
        - { level: error, marks: '<math>$a, 2</math>', quotes: ["<list>$a, 2</list>"], code: doenet-e0098 }
        - { level: error, marks: '<math format="latex">\frac{1}{2}, 3</math>', code: doenet-e0098 }
        - { level: error, marks: '<math>1,000</math>', code: doenet-e0098 }
```

```yaml case
name: a repeat, a selection of several or a group holding a repeat in a number is a type mismatch, as in a math
principle: VALUES-2.8
doenetML: |
    <setup><repeat name="r" for="1 2"><line through="(0,0) (1,2)"/></repeat><select name="s" numToSelect="2"><option><line through="(0,0) (1,2)"/></option><option><line through="(0,0) (1,2)"/></option></select><repeat name="q" for="1 2" valueName="v"><number>$v</number></repeat><group name="g"><repeat for="1"><line through="(0,0) (1,2)"/></repeat></group></setup>
    <p><number>$r</number>|<number>$s</number>|<number>$q</number>|<number>$g</number></p>
expect: { shows: "＿ ⟦⟧|＿ ⟦⟧|＿ ⟦⟧|＿ ⟦⟧", diagnostics: [{ level: error, marks: $r }, { level: error, marks: $s }, { level: error, marks: $q }, { level: error, marks: $g }] }
expectedFailures:
    js:
        ref: "#3311, #2747"
        reason: "no error, and no error box; NaN, with no warning"
        fails:
            - 'after the load: shows'
            - 'no error at "$r"'
            - 'no error at "$s"'
            - 'no error at "$q"'
            - 'no error at "$g"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$r"'
            - 'no error at "$s"'
            - 'no error at "$q"'
            - 'no error at "$g"'
            - 'unexpected warning doenet-w0203 at "$r"'
            - 'unexpected warning doenet-w0203 at "$s"'
            - 'unexpected warning doenet-w0203 at "$q"'
            - 'unexpected warning doenet-w0203 at "$g"'
```

```yaml case
name: a list of one where one value is read is an error, with a blank there, and false as a boolean's content
doenetML: |
    <setup><list name="one" type="number">7</list><list name="oneN" type="number">7</list><list name="oneD" type="number">7</list><list name="oneI" type="number">7</list><list name="oneM" type="math">x</list><list name="oneT" type="text">hello</list><list name="oneB" type="boolean">true</list><list name="nl" type="number">1 2 3 4 5 6 7 8</list></setup><p><math>2 $one</math>; <number>$oneN + 1</number>; <math>$oneM^2</math>; <text>$oneT there</text>; <boolean>$oneB</boolean>; <math displayDigits="$oneD">1.23456789</math>; $nl[$oneI]</p>
expect:
    shows: "2 ＿ ⟦⟧; ＿ ⟦⟧; ＿^{2} ⟦⟧; hello there; false ⟦⟧; 1.23 ⟦⟧; ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $one }
        - { level: error, marks: $oneN }
        - { level: error, marks: $oneM }
        - { level: error, marks: $oneB }
        - { level: error, marks: $oneD }
        - { level: error, marks: $oneI }
expectedFailures:
    js:
        ref: "#3311, #2747"
        reason: "a warning in a math, with no error box; a number from it is NaN, and a boolean, an attribute and an index read it as its entry, with no warning"
        fails:
            - 'after the load: shows'
            - 'no error at "$one"'
            - 'no error at "$oneN"'
            - 'no error at "$oneM"'
            - 'no error at "$oneB"'
            - 'no error at "$oneD"'
            - 'no error at "$oneI"'
            - 'unexpected warning doenet-w0203 at "$one"'
            - 'unexpected warning doenet-w0203 at "$oneN"'
            - 'unexpected warning doenet-w0203 at "$oneM"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$one"'
            - 'no error at "$oneN"'
            - 'no error at "$oneM"'
            - 'no error at "$oneB"'
            - 'no error at "$oneD"'
            - 'no error at "$oneI"'
            - 'unexpected warning doenet-w0203 at "$one"'
            - 'unexpected warning doenet-w0203 at "$oneN"'
            - 'unexpected warning doenet-w0203 at "$oneM"'
            - 'unexpected warning doenet-w0203 at "$oneB"'
            - 'unexpected warning doenet-w0203 at "$oneD"'
            - 'unexpected warning doenet-w0203 at "$oneI"'
```

```yaml case
principle: [VALUES-1.2, LISTS-2.11, sum.value, count.items]
name: an empty list shows nothing, is an error in a math, sums to 0 with a warning, counts 0, and adds nothing to a list
doenetML: |
    <list name="empty" type="number"/><list name="emptyM" type="math"/><list name="emptyT" type="text"/>
    <p name="p">a $empty b</p>
    <p name="m"><math>$empty</math></p><p name="m2"><math>$emptyM + 1</math></p>
    <p name="s"><sum>$empty</sum></p><p name="s2"><sum>$empty 2</sum></p>
    <p name="t">[<text>$emptyT</text>]</p><p name="c"><count>$empty</count></p><p name="l"><list type="number">$empty 1</list></p>
expect:
    showsOf:
        - { name: p, shows: "a  b" }
        - { name: m, shows: "＿ ⟦⟧" }
        - { name: m2, shows: "＿ + 1 ⟦⟧" }
        - { name: s, shows: "0" }
        - { name: s2, shows: "2" }
        - { name: t, shows: "[]" }
        - { name: c, shows: "0" }
        - { name: l, shows: "1" }
    diagnostics:
        - { level: error, marks: $empty }
        - { level: error, marks: $emptyM }
        - { level: warning, marks: <sum>$empty</sum> }
expectedFailures:
    js:
        ref: "#3311, #4235"
        reason: "a warning, with no error box; the sum has no warning"
        fails:
            - 'after the load: m shows'
            - 'after the load: m2 shows'
            - 'no error at "$empty"'
            - 'no error at "$emptyM"'
            - 'no warning at "<sum>$empty</sum>"'
            - 'unexpected warning doenet-w0203 at "$empty"'
            - 'unexpected warning doenet-w0203 at "$emptyM"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: m shows'
            - 'after the load: m2 shows'
            - 'no error at "$empty"'
            - 'no error at "$emptyM"'
            - 'unexpected warning doenet-w0203 at "$empty"'
            - 'unexpected warning doenet-w0203 at "$emptyM"'
```

```yaml case
name: a list operator with no results is an error in a math and a number, nothing in a text, and 0 in a sum, with a warning there
doenetML: |
    <setup><list name="nl">10 20 30</list><list name="none"/><indexOf name="empty" target="$none">$nl</indexOf><indexOf name="emptyA" target="$none">$nl</indexOf><indexOf name="emptyN" target="$none">$nl</indexOf></setup>
    <p><math>$empty</math>|<math>$emptyA + 1</math>|<text>$empty</text>|<number>$emptyN</number>|<sum>$empty</sum>|<sum>$empty 5</sum>|[$empty]</p>
expect:
    shows: "＿ ⟦⟧|＿ + 1 ⟦⟧||＿ ⟦⟧|0|5|[]"
    diagnostics:
        - { level: error, marks: $empty }
        - { level: error, marks: $emptyA }
        - { level: error, marks: $emptyN }
        - { level: warning, marks: <sum>$empty</sum> }
expectedFailures:
    js:
        ref: "#3311, #2747, #4235"
        reason: "a warning in a math, with no error box; a number of the empty list is NaN with no warning, and a sum of it has no warning"
        fails:
            - 'after the load: shows'
            - 'no error at "$empty"'
            - 'no error at "$emptyA"'
            - 'no error at "$emptyN"'
            - 'no warning at "<sum>$empty</sum>"'
            - 'unexpected warning doenet-w0203 at "$empty"'
            - 'unexpected warning doenet-w0203 at "$emptyA"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$empty"'
            - 'no error at "$emptyA"'
            - 'no error at "$emptyN"'
            - 'unexpected warning doenet-w0203 at "$empty"'
            - 'unexpected warning doenet-w0203 at "$emptyA"'
            - 'unexpected warning doenet-w0203 at "$emptyN"'
```

```yaml case
name: a math whose value is a list, alone in a list, is its one entry, read whole by index
doenetML: |
    <setup><convertSetToList name="lm">{1, 2, 3}</convertSetToList><list name="alone" type="math">$lm</list><list name="aloneN" type="number">$lm</list></setup><p>$alone | $alone[1] | $alone.numItems | $aloneN.numItems</p>
expect: { shows: "1, 2, 3 | 1, 2, 3 | 1 | 1" }
```

```yaml case
name: a list with no entries in an operator on one value is an error, with a blank in its place
doenetML: <list name="e"/><p><abs>8 $e 0</abs></p>
expect:
    shows: "|8 ＿ 0| ⟦⟧"
    diagnostics:
        - { level: error, marks: $e }
expectedFailures:
    js:
        ref: "#3311, #4668"
        reason: "no error, and no error box; no warning"
        fails:
            - 'after the load: shows'
            - 'no error at "$e"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$e"'
            - 'unexpected warning doenet-w0203 at "$e"'
```

```yaml case
name: a reference to a math written with a comma is one blank entry, and a math with commas inside brackets is one entry
doenetML: |
    <math name="m">2, 3</math>
    <p><list name="l">1 $m 4</list> $l.numItems</p>
    <p><list name="tl"><math>(1, 2)</math><math>[0, 1)</math><math>f(x, y)</math><math>{1, 2}</math></list> $tl.numItems</p>
expect:
    shows: "⟦e0098⟧ 1, ＿, 4 3 (1, 2), [0, 1), f(x, y), \\{1, 2\\} 4"
    diagnostics:
        - { level: error, marks: '<math name="m">2, 3</math>', code: doenet-e0098 }
```

```yaml case
name: a function given a list takes its items, beside other arguments too, and a math whose value is a list is one argument
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="g">x^2</function><list name="l">2 5</list><list name="nl" type="number">2 5</list><list name="one">3</list><convertSetToList name="m">{2, 5}</convertSetToList></setup>
    <p>$$f($l) | $$f($nl) | $$f( $l ) | $$f($one, 1) | $$f($l[1], 3) | $$f($m) | <evaluate function="$f" input="$l"/> | $$g($l) | <evaluate function="$g" input="$l"/> | $$g($one)</p>
expect:
    shows: "7 | 7 | 7 | 4 | 5 | ＿ | 7 | ＿ | ＿ | 9"
    diagnostics:
        - { level: warning, marks: "$$f($m)", code: doenet-w0249 }
        - { level: warning, marks: "$$g($l)", code: doenet-w0249 }
        - { level: warning, marks: '<evaluate function="$g" input="$l"/>', code: doenet-w0249 }
```

```yaml case
name: a property holding several values given to a function gives its items, wherever it is among the arguments, and a property of one value is one argument
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="h" variables="x y z">x+2y+3z</function><function name="g">x^2</function><point name="P">(2,5)</point></setup>
    <p>$$f($P.xs) | $$f( $Q.xs ) | <evaluate function="$f" input="$P.xs"/> | $$h($P.xs, 1) | $$h(1, $P.xs) | $$f($P.x, 1) | $$f($P.xs[2], 1) | $$f($P.x) | $$g($P.xs)</p>
    <setup><point name="Q">(1,3)</point></setup>
expect:
    shows: "7 | 4 | 7 | 15 | 20 | 3 | 6 | ＿ | ＿"
    diagnostics:
        - { level: warning, marks: "$$f($P.x)", code: doenet-w0249 }
        - { level: warning, marks: "$$g($P.xs)", code: doenet-w0249 }
```

```yaml case
principle: [LISTS-1.3, LISTS-2.4]
name: a sequence, a collect, a sort, a shuffle, a repeat and a select of several given to a function give their items; a group of several is a type mismatch
doenetML: |
    <setup><function name="f" variables="x y">x+10y</function><sequence name="s" from="2" to="3"/><group name="g"><math>2</math><math>3</math></group><collect name="c" from="$g" componentType="math"/><sort name="so">3 2</sort><shuffle name="sh"><math>4</math><math>4</math></shuffle><repeat name="r" for="2 3" valueName="v"><math>$v</math></repeat><select name="sel" numToSelect="2"><option><math>4</math></option><option><math>4</math></option></select></setup>
    <p>$$f($s) | $$f($c) | $$f($so) | $$f($sh) | $$f($r) | $$f($sel) | $$f($g) | <evaluate function="$f" input="$s"/></p>
expect:
    shows: "32 | 32 | 32 | 44 | 32 | 44 | ＿ ⟦⟧ | 32"
    diagnostics:
        - { level: error, marks: $g }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$g"'
            - 'unexpected warning doenet-w0203 at "$g"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$g"'
            - 'unexpected warning doenet-w0203 at "$g"'
```

```yaml case
name: an empty list where one value is read is an error, with a blank there, false as a boolean's content, whatever its type
doenetML: |
    <list name="bl" type="boolean"/><list name="nl" type="number"/><list name="e"/>
    <p><math>$bl + 1</math> <boolean>$nl</boolean> <boolean><list type="number"/></boolean> <boolean><list/></boolean> <boolean>$e</boolean></p>
expect:
    shows: "＿ + 1 ⟦⟧ false ⟦⟧ false ⟦⟧ false ⟦⟧ false ⟦⟧"
    diagnostics:
        - { level: error, marks: $bl }
        - { level: error, marks: $nl }
        - { level: error, marks: <list type="number"/> }
        - { level: error, marks: <list/> }
        - { level: error, marks: $e }
expectedFailures:
    js:
        ref: "#3311, #2747"
        reason: "a warning, with no error box; the warning marks the `<boolean>`, not the list in it"
        fails:
            - 'after the load: shows'
            - 'no error at "$bl"'
            - 'no error at "$nl"'
            - 'no error at "<list type=\"number\"/>"'
            - 'no error at "<list/>"'
            - 'no error at "$e"'
            - 'unexpected warning doenet-w0203 at "$bl"'
            - 'unexpected warning doenet-w0203 at "<boolean>$nl</boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean><list type=\"number\"/></boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean><list/></boolean>"'
            - 'unexpected warning doenet-w0203 at "<boolean>$e</boolean>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$bl"'
            - 'no error at "$nl"'
            - 'no error at "<list type=\"number\"/>"'
            - 'no error at "<list/>"'
            - 'no error at "$e"'
            - 'unexpected warning doenet-w0203 at "$bl"'
            - 'unexpected warning doenet-w0203 at "$nl"'
            - 'unexpected warning doenet-w0203 at "<list type=\"number\"/>"'
            - 'unexpected warning doenet-w0203 at "<list/>"'
            - 'unexpected warning doenet-w0203 at "$e"'
```

```yaml case
name: a list of what has no value a function takes is an error at the reference, with a blank there, beside another argument, in an evaluate and in brackets, and one object is the same
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="g">x^2</function><circle name="c"/></setup>
    <list name="cl"><circle/><circle/></list>
    <list name="pp"><p>a</p><p>b</p></list>
    <list name="gg"><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></list>
    <list name="pg"><polygon vertices="(0,0) (1,0) (0,1)"/><polygon vertices="(0,0) (2,0) (0,1)"/></list>
    <list name="lb"><label>a</label><label>b</label></list>
    <list name="g1"><group><math>1</math><math>2</math></group></list>
    <p>$$f($cl) | $$f($cl, 3) | <evaluate function="$f" input="$cl"/> | $$f($pp) | $$f($gg) | $$f($pg) | $$f($lb) | $$f($g1) | $g1.numItems</p>
    <p>$$g($c) | <evaluate function="$g" input="$c"/> | $$g(($cl)) | <evaluate function="$g" input="($cl)"/></p>
expect:
    shows: "ab 12, 34 a, b 12 ＿ ⟦⟧ | ＿ + 3 ⟦⟧ | ＿ ⟦⟧ | ＿ ⟦⟧ | ＿ ⟦⟧ | ＿ ⟦⟧ | ＿ ⟦⟧ | ＿ ⟦⟧ | 1 ＿^{2} ⟦⟧ | ＿^{2} ⟦⟧ | ＿^{2} ⟦⟧ | ＿^{2} ⟦⟧"
    diagnostics:
        - { level: error, marks: "$cl", quotes: ["$cl"] }
        - { level: error, marks: "$cl", quotes: ["$cl"] }
        - { level: error, marks: "$cl", quotes: ["$cl"] }
        - { level: error, marks: "$pp", quotes: ["$pp"] }
        - { level: error, marks: "$gg", quotes: ["$gg"] }
        - { level: error, marks: "$pg", quotes: ["$pg"] }
        - { level: error, marks: "$lb", quotes: ["$lb"] }
        - { level: error, marks: "$g1", quotes: ["$g1"] }
        - { level: error, marks: "$c", quotes: ["$c"] }
        - { level: error, marks: "$c", quotes: ["$c"] }
        - { level: error, marks: "$cl", quotes: ["$cl"] }
        - { level: error, marks: "$cl", quotes: ["$cl"] }
expectedFailures:
    js:
        ref: "#3311, #3312"
        reason: "a warning, with no error box; no commas between the groups, or between the labels"
        fails:
            - 'after the load: shows'
            - 'no error at "$cl"'
            - 'no error at "$pp"'
            - 'no error at "$gg"'
            - 'no error at "$pg"'
            - 'no error at "$lb"'
            - 'no error at "$g1"'
            - 'no error at "$c"'
            - 'unexpected warning doenet-w0203 at "$cl"'
            - 'unexpected warning doenet-w0203 at "$pp"'
            - 'unexpected warning doenet-w0203 at "$gg"'
            - 'unexpected warning doenet-w0203 at "$pg"'
            - 'unexpected warning doenet-w0203 at "$lb"'
            - 'unexpected warning doenet-w0203 at "$g1"'
            - 'unexpected warning doenet-w0203 at "$c"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$cl"'
            - 'no error at "$pp"'
            - 'no error at "$gg"'
            - 'no error at "$pg"'
            - 'no error at "$lb"'
            - 'no error at "$g1"'
            - 'no error at "$c"'
            - 'unexpected warning doenet-w0203 at "$cl"'
            - 'unexpected warning doenet-w0203 at "$pp"'
            - 'unexpected warning doenet-w0203 at "$gg"'
            - 'unexpected warning doenet-w0203 at "$pg"'
            - 'unexpected warning doenet-w0203 at "$lb"'
            - 'unexpected warning doenet-w0203 at "$g1"'
            - 'unexpected warning doenet-w0203 at "$c"'
```

```yaml case
name: what works in its place, an item's property or a name in an item of several, gives a value; a repeat of iterations of several is an error, with a blank there
doenetML: |
    <setup><function name="h">x+1</function></setup>
    <list name="cl"><circle radius="2"/><circle radius="3"/></list>
    <list name="pp"><p>3</p><p>4</p></list>
    <list name="gg"><group><math name="P">1</math><math>2</math></group></list>
    <repeat name="r" for="1 2" valueName="v"><math name="P">$v</math><math>2$v</math></repeat>
    <p>$$h($cl[1].radius) | $$h($pp[1].text) | $$h($gg[1].P) | $$h($r[1].P) | $$h($r)</p>
expect:
    shows: "34 12 12 1, 22 2 3 | 4 | 2 | 2 | ＿ + 1 ⟦⟧"
    diagnostics:
        - { level: error, marks: "$r", quotes: ["$r"] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$r"'
            - 'unexpected warning doenet-w0203 at "$r"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$r"'
            - 'unexpected warning doenet-w0203 at "$r"'
```

```yaml case
name: a list of booleans given to a function is an error, with a blank there
principle: VALUES-1.4
doenetML: |
    <setup><function name="f" variables="x y">x+y</function></setup>
    <list name="bl"><boolean>true</boolean><boolean>false</boolean></list>
    <booleanInput name="b1"/><booleanInput name="b2"/>
    <list name="bi">$b1 $b2</list>
    <booleanList name="bb">true false</booleanList>
    <p>$$f($bl) | <evaluate function="$f" input="$bi"/> | $$f($bb)</p>
expect:
    shows: "true, false [false][false] false, false true, false ＿ ⟦⟧ | ＿ ⟦⟧ | ＿ ⟦⟧"
    diagnostics:
        - { level: warning, marks: "<booleanList name=\"bb\">true false</booleanList>", code: doenet-w0267 }
        - { level: error, marks: "$bl", quotes: ["$bl"] }
        - { level: error, marks: "$bi", quotes: ["$bi"] }
        - { level: error, marks: "$bb", quotes: ["$bb"] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$bl"'
            - 'no error at "$bi"'
            - 'no error at "$bb"'
            - 'unexpected warning doenet-w0203 at "$bl"'
            - 'unexpected warning doenet-w0203 at "$bi"'
            - 'unexpected warning doenet-w0203 at "$bb"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$bl"'
            - 'no error at "$bi"'
            - 'no error at "$bb"'
            - 'unexpected warning doenet-w0203 at "$bl"'
            - 'unexpected warning doenet-w0203 at "$bi"'
            - 'unexpected warning doenet-w0203 at "$bb"'
```

```yaml case
name: a list of points, vectors or m's given to a function gives their values, a point is one argument
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><point name="P">(1,2)</point></setup>
    <list name="pl"><point>(1,2)</point><point>(3,4)</point></list>
    <list name="vl"><vector>(1,2)</vector><vector>(3,4)</vector></list>
    <list name="ml"><m>x</m><m>y</m></list>
    <p>$$f($pl) | $$f($P) | $$f($vl) | $$f($ml)</p>
expect:
    shows: "( 1, 2 ), ( 3, 4 ) ( 1, 2 ), ( 3, 4 ) x, y ( 4, 6 ) | ＿ | ( 4, 6 ) | x + y"
    diagnostics:
        - { level: warning, marks: "$$f($P)", code: doenet-w0249 }
expectedFailures:
    js:
        ref: "#3312"
        reason: "no comma between the <m>s"
        fails:
            - "after the load: shows"
```

```yaml case
name: an atom, an ion, a function or an interval given to a function is an error at the reference, with a blank there, alone or in a list; an atom's property is a value
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="g">10x</function>
    <atom name="a" symbol="H"/><ion name="i" symbol="Na" charge="1"/><function name="h">x^2</function><interval name="iv">(1,2)</interval>
    <list name="at"><atom symbol="H"/><atom symbol="C"/></list>
    <list name="fl"><function>x^2</function><function>x</function></list>
    <list name="il"><interval>(1,2)</interval><interval>(3,4)</interval></list></setup>
    <p>$$f($at) | $$g($a) | $$g($i) | $$g($h) | $$g($iv) | $$f($fl) | $$f($il) | $$f($at[1].atomicNumber, $at[2].atomicNumber)</p>
expect:
    shows: "＿ ⟦⟧ | 10 ＿ ⟦⟧ | 10 ＿ ⟦⟧ | 10 ＿ ⟦⟧ | 10 ＿ ⟦⟧ | ＿ ⟦⟧ | ＿ ⟦⟧ | 7"
    diagnostics:
        - { level: error, marks: "$at", quotes: ["$at"] }
        - { level: error, marks: "$a", quotes: ["$a"] }
        - { level: error, marks: "$i", quotes: ["$i"] }
        - { level: error, marks: "$h", quotes: ["$h"] }
        - { level: error, marks: "$iv", quotes: ["$iv"] }
        - { level: error, marks: "$fl", quotes: ["$fl"] }
        - { level: error, marks: "$il", quotes: ["$il"] }
expectedFailures:
    js:
        ref: "#3311, #4656"
        reason: "no error, and no error box; each is given as a value, with no warning: `C + H | 10 H | 10 Na⁺ | 10 x² | 10 (1, 2) | x² + x | (1, 2) + (3, 4)`"
        fails:
            - 'after the load: shows'
            - 'no error at "$at"'
            - 'no error at "$a"'
            - 'no error at "$i"'
            - 'no error at "$h"'
            - 'no error at "$iv"'
            - 'no error at "$fl"'
            - 'no error at "$il"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$at"'
            - 'no error at "$a"'
            - 'no error at "$i"'
            - 'no error at "$h"'
            - 'no error at "$iv"'
            - 'no error at "$fl"'
            - 'no error at "$il"'
            - 'unexpected warning doenet-w0203 at "$at"'
            - 'unexpected warning doenet-w0203 at "$a"'
            - 'unexpected warning doenet-w0203 at "$i"'
            - 'unexpected warning doenet-w0203 at "$h"'
            - 'unexpected warning doenet-w0203 at "$iv"'
            - 'unexpected warning doenet-w0203 at "$fl"'
            - 'unexpected warning doenet-w0203 at "$il"'
```

```yaml case
name: a group of several, and a conditional showing several, given to a function is an error, with a blank there, pointing to a collect; a collect of their maths gives its items
principle: [LISTS-2.4, CHOICES-1.8]
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="f1">x^2</function></setup>
    <group name="g"><math>1</math><math>2</math></group>
    <conditionalContent name="cc"><case condition="true"><group><math>1</math><math>2</math></group></case></conditionalContent>
    <conditionalContent name="cc2"><case condition="true"><math>1</math><math>2</math></case></conditionalContent>
    <collect name="co" componentType="math" from="$g"/>
    <collect name="cco" componentType="math" from="$cc"/>
    <collect name="cco2" componentType="math" from="$cc2"/>
    <p>$$f($g) | $$f1($g) | <evaluate function="$f" input="$g"/> | $$f($cc) | <evaluate function="$f" input="$cc"/> | $$f($co) | $$f($cco) | $$f($cc2) | <evaluate function="$f" input="$cc2"/> | $$f($cco2)</p>
expect:
    shows: "12 12 12 1, 2 1, 2 1, 2 ＿ ⟦⟧ | ＿^{2} ⟦⟧ | ＿ ⟦⟧ | ＿ ⟦⟧ | ＿ ⟦⟧ | 3 | 3 | ＿ ⟦⟧ | ＿ ⟦⟧ | 3"
    diagnostics:
        - { level: error, marks: "$g", quotes: ["$g"] }
        - { level: error, marks: "$g", quotes: ["$g"] }
        - { level: error, marks: "$g", quotes: ["$g"] }
        - { level: error, marks: "$cc", quotes: ["$cc"] }
        - { level: error, marks: "$cc", quotes: ["$cc"] }
        - { level: error, marks: "$cc2", quotes: ["$cc2"] }
        - { level: error, marks: "$cc2", quotes: ["$cc2"] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$g"'
            - 'no error at "$cc"'
            - 'no error at "$cc2"'
            - 'unexpected warning doenet-w0203 at "$g"'
            - 'unexpected warning doenet-w0203 at "$cc"'
            - 'unexpected warning doenet-w0203 at "$cc2"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$g"'
            - 'no error at "$cc"'
            - 'no error at "$cc2"'
            - 'unexpected warning doenet-w0203 at "$g"'
            - 'unexpected warning doenet-w0203 at "$cc"'
            - 'unexpected warning doenet-w0203 at "$cc2"'
```

```yaml case
name: an input or slider given to a function is its value, also as what a group or a conditional shows
principle: [CHOICES-1.8, LISTS-2.4]
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <slider name="s" from="2" to="5"/>
    <choiceInput name="ci" preselectChoice="1"><choice>3</choice><choice>4</choice></choiceInput>
    <group name="g"><slider from="2" to="5"/></group>
    <conditionalContent name="cc"><case condition="true"><slider from="2" to="5"/></case></conditionalContent>
    <p>$$f($s) | <evaluate function="$f" input="$s"/> | $$f($ci) | <evaluate function="$f" input="$ci"/> | $$f($g) | $$f($cc)</p>
expect:
    shows: "[3] 4 | 4 | 9 | 9 | 4 | 4"
```

```yaml case
name: a name in an iteration gives a list's items or a math to a function, and an iteration of several is an error, with a blank there
principle: LISTS-2.5
doenetML: |
    <setup><function name="f">x^2</function><function name="g" variables="x y">x+y</function></setup>
    <setup><repeatForSequence name="r" length="2" valueName="v"><list name="l" type="math">$v 5</list><math name="m">$v+1</math></repeatForSequence><repeatForSequence name="r2" length="2"><math>1</math><math>2</math></repeatForSequence></setup>
    <p>$$g($r[2].l) | <evaluate function="$g" input="$r[2].l"/> | $$f($r[2].m) | $$f($r2[1]) | <evaluate function="$f" input="$r2[1]"/></p>
expect:
    shows: "7 | 7 | 9 | ＿^{2} ⟦⟧ | ＿^{2} ⟦⟧"
    diagnostics:
        - { level: error, marks: "$r2[1]", quotes: ["$r2[1]"] }
        - { level: error, marks: "$r2[1]", quotes: ["$r2[1]"] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$r2[1]"'
            - 'unexpected warning doenet-w0203 at "$r2[1]"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$r2[1]"'
            - 'unexpected warning doenet-w0203 at "$r2[1]"'
```

```yaml case
name: a list of no, one or two items in a math outside brackets, alone, in a sum or in a product, is an error, with a blank there
doenetML: |
    <setup><list name="l0"/><list name="l1">5</list><list name="l2">3 4</list></setup>
    <p><math>$l0 + 1</math>|<math>$l0</math>|<math>2$l0</math></p>
    <p><math>$l1 + 1</math>|<math>$l1</math>|<math>2$l1</math></p>
    <p><math>$l2 + 1</math>|<math>$l2</math>|<math>2$l2</math></p>
expect:
    shows: "＿ + 1 ⟦⟧|＿ ⟦⟧|2 ＿ ⟦⟧ ＿ + 1 ⟦⟧|＿ ⟦⟧|2 ＿ ⟦⟧ ＿ + 1 ⟦⟧|＿ ⟦⟧|2 ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $l0 }
        - { level: error, marks: $l0 }
        - { level: error, marks: $l0 }
        - { level: error, marks: $l1 }
        - { level: error, marks: $l1 }
        - { level: error, marks: $l1 }
        - { level: error, marks: $l2 }
        - { level: error, marks: $l2 }
        - { level: error, marks: $l2 }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l0"'
            - 'no error at "$l1"'
            - 'no error at "$l2"'
            - 'unexpected warning doenet-w0203 at "$l0"'
            - 'unexpected warning doenet-w0203 at "$l1"'
            - 'unexpected warning doenet-w0203 at "$l2"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l0"'
            - 'no error at "$l1"'
            - 'no error at "$l2"'
            - 'unexpected warning doenet-w0203 at "$l0"'
            - 'unexpected warning doenet-w0203 at "$l1"'
            - 'unexpected warning doenet-w0203 at "$l2"'
```

```yaml case
name: a list written in a math outside brackets is an error, with a blank there, of one item, of none, between two values, and a list tag
doenetML: <p><math><sequence length="1"/> + 1</math>|<math><sequence length="0"/> + 1</math>|<math>5<sequence length="0"/>1</math>|<math><list>3 4</list> + 1</math></p>
expect:
    shows: "＿ + 1 ⟦⟧|＿ + 1 ⟦⟧|5 ＿ 1 ⟦⟧|＿ + 1 ⟦⟧"
    diagnostics:
        - { level: error, marks: <sequence length="1"/> }
        - { level: error, marks: <sequence length="0"/> }
        - { level: error, marks: <sequence length="0"/> }
        - { level: error, marks: <list>3 4</list> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<sequence length=\"1\"/>"'
            - 'no error at "<sequence length=\"0\"/>"'
            - 'no error at "<list>3 4</list>"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"0\"/>"'
            - 'unexpected warning doenet-w0203 at "<list>3 4</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<sequence length=\"1\"/>"'
            - 'no error at "<sequence length=\"0\"/>"'
            - 'no error at "<list>3 4</list>"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"0\"/>"'
            - 'unexpected warning doenet-w0203 at "<list>3 4</list>"'
```

```yaml case
name: a list in brackets, given to a function, by an entry, a property of several in brackets, a function written in the math, a point and a sum or product of it give no warning
principle: LISTS-2.9
doenetML: |
    <setup><list name="l">3 4</list><list name="one">5</list><point name="P" xs="1 2"/><function name="f" variables="a b">a + 10b</function></setup>
    <p><math>($l) + 1</math>|<math>($one) + 1</math>|<math>{$l, 7}</math>|<math>$$f($l)</math>|<math>$l[1] + 1</math>|<math>($P.xs)</math>|<math>g($l)</math>|<point>($l, 7)</point>|<sum>$l</sum>|<product>$l</product></p>
expect: { shows: "(3, 4) + 1|5 + 1|\\{3, 4, 7\\}|43|3 + 1|(1, 2)|g(3, 4)|(3, 4, 7)|7|12" }
```

```yaml case
name: a property of several values, a sequence of one and a collect in a math outside brackets are errors, with a blank there, in LaTeX too, and in LaTeX braces a set
principle: LISTS-2.9
doenetML: |
    <setup><point name="P" xs="1 2"/><sequence name="s" length="1"/><group name="g"><math>1</math><math>2</math></group><collect name="c" componentType="math" from="$g"/></setup>
    <p><math>$P.xs + 1</math>|<math>$s + 1</math>|<math>$c + 1</math>|<math format="latex">\frac{$s}{2}</math>|<math format="latex">\{$s\}</math></p>
expect:
    shows: "＿ + 1 ⟦⟧|＿ + 1 ⟦⟧|＿ + 1 ⟦⟧|\\frac{＿}{2} ⟦⟧|\\{1\\}"
    diagnostics:
        - { level: error, marks: $P.xs }
        - { level: error, marks: $s }
        - { level: error, marks: $c }
        - { level: error, marks: $s }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$P.xs"'
            - 'no error at "$s"'
            - 'no error at "$c"'
            - 'unexpected warning doenet-w0203 at "$P.xs"'
            - 'unexpected warning doenet-w0203 at "$s"'
            - 'unexpected warning doenet-w0203 at "$c"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$P.xs"'
            - 'no error at "$s"'
            - 'no error at "$c"'
            - 'unexpected warning doenet-w0203 at "$P.xs"'
            - 'unexpected warning doenet-w0203 at "$s"'
            - 'unexpected warning doenet-w0203 at "$c"'
```

```yaml case
principle: LISTS-2.9
name: a repeat and a repeatForSequence written in a math outside brackets are errors, with a blank there, and in brackets their items
doenetML: <p><math><repeat for="1 2" valueName="v">$v</repeat></math>|<math><repeatForSequence to="2" valueName="v">$v</repeatForSequence></math>|<math>(<repeatForSequence to="2" valueName="v">$v</repeatForSequence>)</math></p>
expect:
    shows: "＿ ⟦⟧|＿ ⟦⟧|(1, 2)"
    diagnostics:
        - { level: error, marks: '<repeat for="1 2" valueName="v">$v</repeat>' }
        - { level: error, marks: '<repeatForSequence to="2" valueName="v">$v</repeatForSequence>' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<repeat for=\"1 2\" valueName=\"v\">$v</repeat>"'
            - 'no error at "<repeatForSequence to=\"2\" valueName=\"v\">$v</repeatForSequence>"'
            - 'unexpected warning doenet-w0203 at "<repeat for=\"1 2\" valueName=\"v\">$v</repeat>"'
            - 'unexpected warning doenet-w0203 at "<repeatForSequence to=\"2\" valueName=\"v\">$v</repeatForSequence>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<repeat for=\"1 2\" valueName=\"v\">$v</repeat>"'
            - 'no error at "<repeatForSequence to=\"2\" valueName=\"v\">$v</repeatForSequence>"'
            - 'unexpected warning doenet-w0203 at "<repeat for=\"1 2\" valueName=\"v\">$v</repeat>"'
            - 'unexpected warning doenet-w0203 at "<repeatForSequence to=\"2\" valueName=\"v\">$v</repeatForSequence>"'
```

```yaml case
name: a list input's value is a list of maths, its entries and count, summed, in brackets, in a list, and an error outside brackets
principle: [LISTS-1.2, LISTS-2.9]
doenetML: |
    <mathInput list name="mi"/>
    <p name="p">$mi|$mi[2]|$mi.numItems|<sum>$mi</sum>|<math>($mi)</math>|<math>$mi + 1</math>|<list name="l">1 $mi</list>|$l.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "|＿|0|0|＿|＿ + 1 ⟦⟧|1|1" }
    diagnostics:
        - { level: error, marks: $mi }
        - { level: info, marks: $mi, code: doenet-i0064 }
        - { level: info, marks: '$mi[2]' }
steps:
    - do: typeMath
      name: mi
      value: "3, 4"
      expect:
          showsOf:
              - { name: p, shows: "3, 4|4|2|7|(3, 4)|＿ + 1 ⟦⟧|1, 3, 4|3" }
    - do: typeMath
      name: mi
      value: "(1, 2)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2)|＿|1|(1, 2)|(1, 2)|＿ + 1 ⟦⟧|1, (1, 2)|2" }
expectedFailures:
    js:
        ref: "#3311, #4679"
        reason: "a warning, with no error box; an empty list input is one blank entry where a list is read: a list holding it counts it, brackets around it give no info, and a sum of it is a blank with no warning"
        fails:
            - 'after the load: p shows'
            - 'no error at "$mi"'
            - 'no info at "$mi"'
            - 'no info at "$mi[2]"'
            - 'unexpected warning doenet-w0203 at "$mi"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeMath): p shows'
    cells:
        ref: "#3311, #5180"
        reason: "a warning, with no error box; no info at load where a reader could cause it"
        fails:
            - 'after the load: p shows'
            - 'no error at "$mi"'
            - 'no info at "$mi"'
            - 'no info at "$mi[2]"'
            - 'unexpected warning doenet-w0203 at "$mi"'
            - 'after step 1 (typeMath): p shows'
            - 'after step 2 (typeMath): p shows'
```

```yaml case
name: a list input given to a function gives its entries, and one tuple entered is one argument, with an info at load since the input decides the count
doenetML: |
    <setup><function name="f" variables="a b">a + 10b</function></setup>
    <mathInput list name="mi" prefill="3, 4"/><p name="p"><math>$$f($mi)</math></p>
expect: { shows: "[3, 4] 43", diagnostics: [{ level: info, marks: $$f($mi), code: doenet-w0249 }] }
steps:
    - do: typeMath
      name: mi
      value: "(1, 2)"
      expect:
          shows: "[(1, 2)] ＿"
    - { do: typeMath, name: mi, value: "1, 2", expect: { shows: "[1, 2] 21" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "$$f($mi)"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: an empty list input given to a function as all its arguments is too few, an info at the reference
doenetML: |
    <setup><function name="f" variables="a b">a + 10b</function></setup>
    <mathInput list name="mi"/><p><math>$$f($mi)</math></p>
expect:
    shows: "[] ＿"
    diagnostics:
        - { level: info, marks: $$f($mi), code: doenet-w0249 }
steps:
    - { do: typeMath, name: mi, value: "3, 4", expect: { shows: "[3, 4] 43" } }
expectedFailures:
    js:
        ref: "#4702"
        reason: "an empty list input given as all the arguments is a blank with no info"
        fails:
            - 'no info at "$$f($mi)"'
```

```yaml case
name: an extend of a list input is the same input, a list input too, and a copy is its own
principle: [REFERENCES-1.9, COPIES-1.1]
doenetML: <mathInput list name="mi" prefill="1, 2"/><mathInput name="e" extend="$mi"/><mathInput name="c" copy="$mi"/><mathInput name="e2" extend="$e"/><p>$e|$c|$e2.numItems</p>
expect: { shows: "[1, 2] [1, 2] [1, 2] [1, 2] 1, 2|1, 2|2" }
steps:
    - { do: typeMath, name: e2, value: "x, y, z", expect: { shows: "[x, y, z] [x, y, z] [1, 2] [x, y, z] x, y, z|1, 2|3" } }
    - { do: typeMath, name: c, value: "4", expect: { shows: "[x, y, z] [x, y, z] [4] [x, y, z] x, y, z|4|3" } }
```

```yaml case
name: list on a math input is literal, a reference there an error at the attribute, and list="false" a plain input that refuses a list entered
principle: TYPES-2.5
doenetML: <boolean name="b">true</boolean><mathInput list="$b" name="ref"/><mathInput list="false" name="plain"/><p>$plain</p>
expect:
    shows: "true[]⟦e0090⟧[]＿"
    diagnostics:
        - { level: error, marks: list="$b" }
steps:
    - do: typeMath
      name: plain
      value: "1, 2"
      expect:
          shows: "true[]⟦e0090⟧[1, 2]＿"
expectedFailures:
    js:
        ref: "#2857, #3949"
        reason: "the error box takes the place of the input; an info comes when a list is typed into a plain input"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): shows'
            - 'after step 1 (typeMath): unexpected info doenet-i0066 at "<mathInput list=\"false\" name=\"plain\"/>"'
```

```yaml case
name: a plain math input bound to a list, by content or bindValueTo, is an error at the reference, and bound to nothing it can write
doenetML: <list name="l">3 4</list><mathInput name="mi">$l</mathInput><mathInput name="mi2" bindValueTo="$l"/>
expect:
    shows: "3, 4 [] ⟦⟧ [] ⟦⟧"
    diagnostics:
        - { level: error, marks: $l }
        - { level: error, marks: $l }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
```

```yaml case
principle: LISTS-2.1
name: a list written in a math, alone, beside text, beside a component or between two sums, is an error, with a blank there; in brackets with spaces it is its items
doenetML: |
    <p><math><list>1 2</list></math>|<math>( <list>1 2</list> )</math>|<math>3 <list>1 2</list></math>|<math><number>3</number> <list>1 2</list></math>|<math><list>1 2</list> <number>3</number></math>|<math>3 + <list>1 2</list> + 4</math></p>
expect:
    shows: "＿ ⟦⟧|(1, 2)|3 ＿ ⟦⟧|3 ＿ ⟦⟧|＿ 3 ⟦⟧|3 + ＿ + 4 ⟦⟧"
    diagnostics:
        - { level: error, marks: <list>1 2</list> }
        - { level: error, marks: <list>1 2</list> }
        - { level: error, marks: <list>1 2</list> }
        - { level: error, marks: <list>1 2</list> }
        - { level: error, marks: <list>1 2</list> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list>1 2</list>"'
            - 'unexpected warning doenet-w0203 at "<list>1 2</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list>1 2</list>"'
            - 'unexpected warning doenet-w0203 at "<list>1 2</list>"'
```

```yaml case
name: a list as the content of a point or a vector, and a group of a list or of a repeat in a math, are an error, with a blank there; a group of one math is that math
principle: [LISTS-1.3, LISTS-2.4]
doenetML: |
    <setup><list name="l" type="math">1 2</list><group name="g"><list type="math">1 2</list></group><group name="h"><repeat for="1 2" valueName="v">$v</repeat></group><group name="k"><math>5</math></group><point name="P">$l</point><vector name="V">$l</vector></setup>
    <p>$P|$V|<math>$g</math>|<math>$h</math>|<math>$k+1</math></p>
expect: { shows: "⟦⟧ ⟦⟧ ＿|＿|＿ ⟦⟧|＿ ⟦⟧|5 + 1", diagnostics: [{ level: error, marks: $l }, { level: error, marks: $l }, { level: error, marks: $g }, { level: error, marks: $h }] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'no error at "$g"'
            - 'no error at "$h"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected warning doenet-w0203 at "$g"'
            - 'unexpected warning doenet-w0203 at "$h"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'no error at "$g"'
            - 'no error at "$h"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected warning doenet-w0203 at "$g"'
            - 'unexpected warning doenet-w0203 at "$h"'
```

```yaml case
name: a point, a vector, a math holding a tuple, a point's coords and a circle's center are each one argument, too few for a function of two, a warning wherever they are dragged
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.2]
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><math name="m">(2,3)</math></setup><mathInput name="mc" prefill="(1,2)"/>
    <graph><point name="P">(2,3)</point><vector name="v">(1,2)</vector><circle name="c" center="(1,2)"/><circle name="d" center="$mc"/></graph>
    <p name="p">$$f($P)|$$f($v)|$$f($m)|$$f($P.coords)|$$f($c.center)|$$f($d.center)|$$f($P.x)</p>
expect:
    showsOf: [{ name: p, shows: "＿|＿|＿|＿|＿|＿|＿" }]
    diagnostics:
        - { level: info, marks: 'center="$mc"' }
        - { level: warning, marks: "$$f($P)", code: doenet-w0249 }
        - { level: warning, marks: "$$f($v)", code: doenet-w0249 }
        - { level: warning, marks: "$$f($m)", code: doenet-w0249 }
        - { level: warning, marks: "$$f($P.coords)", code: doenet-w0249 }
        - { level: warning, marks: "$$f($c.center)", code: doenet-w0249 }
        - { level: warning, marks: "$$f($d.center)", code: doenet-w0249 }
        - { level: warning, marks: "$$f($P.x)", code: doenet-w0249 }
expectedFailures:
    js:
        ref: "#2851, #3949"
        reason: "an info where the circle's center comes from an input, though it always has two coordinates; no info at load where a reader could cause it"
        fails:
            - 'no info at "center=\"$mc\""'
            - 'no warning at "$$f($d.center)"'
            - 'unexpected info doenet-w0249 at "$$f($d.center)"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "center=\"$mc\""'
```

```yaml case
name: an evaluation with too few arguments in a point's coordinate or in another function's formula is a blank there, with a warning at it
principle: DIAGNOSTICS-2.5
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="g" variables="x y">$$f((x, y))</function></setup>
    <graph name="gr"><point name="Q">($$f(1), 2)</point></graph>
    <p name="p">$$g(1,2)</p><p name="q">$Q</p>
expect:
    showsOf: [{ name: p, shows: "＿" }, { name: q, shows: "(＿, 2)" }]
    diagnostics:
        - { level: warning, marks: "$$f((x, y))", code: doenet-w0249 }
        - { level: warning, marks: "$$f(1)", code: doenet-w0249 }
expectedFailures:
    cells:
        ref: "#5353"
        reason: "the point and the function are refused"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'no warning at "$$f((x, y))"'
            - 'no warning at "$$f(1)"'
            - 'unexpected error cells-unsupported at "<function name=\"g\" variables=\"x y\">$$f((x, y))</function>"'
            - 'unexpected error cells-unsupported at "<point name=\"Q\">($$f(1), 2)</point>"'
```

```yaml case
name: a function whose variable is a reference takes one argument, so two are a warning, or an info where an input gives the variable
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.2]
doenetML: |
    <setup><text name="v">x</text><function name="f" variables="$v">2x</function><function name="g" variables="$vi">2x</function></setup>
    <mathInput name="vi" prefill="x"/>
    <p name="p">$$f(3)|$$g(3)|$$f(2, 3)|$$g(2, 3)</p>
expect:
    showsOf: [{ name: p, shows: "6|6|＿|＿" }]
    diagnostics:
        - { level: info, marks: 'variables="$vi"' }
        - { level: warning, marks: "$$f(2, 3)", code: doenet-w0249 }
        - { level: info, marks: "$$g(2, 3)", code: doenet-w0249 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "variables=\"$vi\""'
    cells:
        ref: "#5354"
        reason: "no diagnostic for the count"
        fails:
            - 'no warning at "$$f(2, 3)"'
            - 'no info at "$$g(2, 3)"'
```

```yaml case
name: a point whose coords is a list is made as if coords weren't written, with an error at the reference
principle: LISTS-1.3
doenetML: |
    <setup><list name="l" type="math">1 2</list><point name="P" coords="$l"/><point name="Q"/></setup><p name="p">$P|$Q</p>
expect: { showsOf: [{ name: p, shows: "(0, 0)|(0, 0)" }], diagnostics: [{ level: error, marks: $l }] }
expectedFailures:
    js:
        ref: "#3311, #5382"
        reason: "a warning, with no error box; the point is a blank"
        fails:
            - 'after the load: p shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
    cells:
        ref: "#3311, #5382"
        reason: "a warning, with no error box; the point is a blank"
        fails:
            - 'after the load: p shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
```

```yaml case
name: a count of arguments is an info where an input gives the function's numInputs
principle: [DIAGNOSTICS-2.2, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="n" prefill="2"/><setup><function name="f" numInputs="$n">x+y</function></setup><p name="p">$$f(1,2)|$$f(1)</p>
expect: { showsOf: [{ name: p, shows: "3|＿" }], diagnostics: [{ level: info, marks: 'numInputs="$n"' }, { level: info, marks: "$$f(1,2)" }, { level: info, marks: "$$f(1)" }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "＿|y + 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "numInputs=\"$n\""'
            - 'no info at "$$f(1,2)"'
            - 'no info at "$$f(1)"'
    cells:
        ref: "#5383, #5180"
        reason: "the function is refused; no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "numInputs=\"$n\""'
            - 'no info at "$$f(1,2)"'
            - 'no info at "$$f(1)"'
            - 'unexpected error cells-banned at "<function name=\"f\" numInputs=\"$n\">x+y</function>"'
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: a comma inside any brackets, in LaTeX brackets, in braces or in a subscript is part of one value, and a thin space is no comma
doenetML: |
    <p name="p"><math>(1, 2)</math> <math>[1, 2)</math> <math>{1, 2}</math> <math>f(1, 2)</math> <math>⟨1, 2⟩</math></p>
    <p name="q"><math format="latex">\{1, 2\}</math> <math format="latex">\left(1, 2\right)</math> <math format="latex">\langle 1, 2 \rangle</math> <math format="latex">x_{1, 2}</math> <math format="latex">\int x\,dx</math></p>
    <p name="r"><math name="a">(1, 2)</math> <math>$a</math> <math>$a+$a</math></p>
expect:
    showsOf:
        - { name: p, shows: '(1, 2) [1, 2) \{1, 2\} f(1, 2) \langle 1, 2 \rangle' }
        - { name: q, shows: '\{1, 2\} (1, 2) \langle 1, 2 \rangle x_{(1, 2)} \int x dx' }
        - { name: r, shows: "(1, 2) (1, 2) (1, 2) + (1, 2)" }
```

```yaml case
name: a point's x, the assumptions of a math, and coords, head and tail on a copy or an extend with a comma are an error at the attribute, read as not written there
principle: [LISTS-1.7, DIAGNOSTICS-2.8]
doenetML: |
    <setup><point name="A" x="1, 2" y="3"/><point name="Q">(5,6)</point><vector name="w">(1,1)</vector></setup>
    <setup><point name="Q2" copy="$Q" coords="7, 8"/><vector name="w2" extend="$w" head="1, 2"/><vector name="w3" copy="$w" tail="3, 4"/></setup>
    <p name="p">$A $Q2 $w2.head $w3.tail</p><p name="q"><math simplify assumptions="x > 0, y < 1">sqrt(x^2)</math></p>
expect:
    showsOf: [{ name: p, shows: "(0, 3) (5, 6) (1, 1) (0, 0)" }, { name: q, shows: '\sqrt{x^{2}} ⟦⟧' }]
    diagnostics:
        - { level: error, marks: 'x="1, 2"' }
        - { level: error, marks: 'coords="7, 8"' }
        - { level: error, marks: 'head="1, 2"' }
        - { level: error, marks: 'tail="3, 4"' }
        - { level: error, marks: 'assumptions="x > 0, y < 1"' }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attribute is a blank, not as if it weren't written, and shows no error box"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
    cells:
        ref: "#5832"
        reason: "the assumptions with a comma are read as two"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "assumptions=\"x > 0, y < 1\""'
```

```yaml case
name: commas in a list input's content and bindings, and in a text and a text input, are no error
doenetML: |
    <math name="x">1</math><math name="y">2</math><p name="t"><text>a, b</text>|<textInput prefill="a, b"/></p>
    <mathInput list name="l1" prefill="1, 2"/><mathInput list name="l2">3, 4</mathInput><mathInput list name="l3" bindValueTo="$x, $y"/><mathInput list name="l5" copy="$l1" bindValueTo="$x, $y"/>
    <p name="p">$l1[2] $l2[2] $l3[2] $l5[2]</p>
expect: { showsOf: [{ name: t, shows: "a, b|[a, b]" }, { name: p, shows: "2 4 2 2" }], diagnostics: [{ level: info, marks: '$l1[2]' }, { level: info, marks: '$l2[2]' }, { level: info, marks: '$l3[2]' }, { level: info, marks: '$l5[2]' }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l1[2]"'
            - 'no info at "$l2[2]"'
            - 'no info at "$l3[2]"'
            - 'no info at "$l5[2]"'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l1[2]"'
            - 'no info at "$l2[2]"'
            - 'no info at "$l3[2]"'
            - 'no info at "$l5[2]"'
```

```yaml case
name: a math and a prefill with a comma in a repeat's template are one error each, whatever the number of iterations
principle: [LISTS-1.7, DIAGNOSTICS-2.4]
doenetML: |
    <repeat for="1 2" valueName="v"><p><math>$v, 1</math></p></repeat><repeat for="1 2" valueName="v"><p><mathInput prefill="$v, 1"/></p></repeat>
expect:
    shows: "⟦⟧ ⟦⟧ [] ⟦⟧ [] ⟦⟧"
    diagnostics: [{ level: error, marks: '<math>$v, 1</math>' }, { level: error, marks: 'prefill="$v, 1"' }]
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attribute's error shows no box"
        fails:
            - "after the load: shows"
```

```yaml case
name: a number, a point and a vector written with a comma in a graph, or a point holding such a math, are each an error and a blank, and the rest is drawn
principle: [LISTS-1.7, DIAGNOSTICS-2.5]
doenetML: |
    <graph name="g"><integer name="i">3,4</integer><point name="P">1, 2</point><vector name="v">1, 2</vector><point name="R">(1,2),(3,4)</point><point name="M"><math>1, 2</math></point><point name="Q">(3,4)</point></graph>
    <p name="p">$i|$P|$R|$M|$Q</p><p name="q"><interval>1, 2</interval>|<interval>[1,2)</interval></p>
expect:
    showsOf: [{ name: p, shows: "＿|＿|＿|＿|(3, 4)" }, { name: q, shows: "⟦⟧|[1, 2)" }]
    renders: { Q: { coords: [3, 4] } }
    diagnostics:
        - { level: error, marks: '<integer name="i">3,4</integer>' }
        - { level: error, marks: '<point name="P">1, 2</point>' }
        - { level: error, marks: '<vector name="v">1, 2</vector>' }
        - { level: error, marks: '<point name="R">(1,2),(3,4)</point>' }
        - { level: error, marks: '<math>1, 2</math>' }
        - { level: error, marks: '<interval>1, 2</interval>' }
expectedFailures:
    js:
        ref: "#3210"
        reason: "NaN, not a blank"
        fails:
            - "after the load: p shows"
```

### LISTS-1.8: `<list>` is the tag for every list, and its type is decided at load

**Rule.** `<list>` is the one tag for a list of values, of objects, or of content. It is a
collection (LISTS-1.3): an index picks an item, `numItems` counts them, a `<sort>` or `<shuffle>`
reads its items, and a list written in a list is joined into it.

- **Its type** is decided at load from what is written: `type` when written (LISTS-2.8), else the
  components in it, else math. Pieces of text are maths unless `type` says otherwise:
  `<list>1, 2, 3</list>` is a list of maths, and `type="number"` asks for numbers (`1/4` is
  `0.25`).
- **Every list has a type, an empty one too:** `<list/>` is a list of maths, and takes part in
  every type check with that type, though it adds no items. A `<list>` with no `type` and nothing
  written, written as an item of a list, takes that list's type, so `<list>$a $b <list
name="l2"/></list>` of texts makes `l2` a list of texts. A written `type` always wins; a
  reference to an empty list doesn't take the type of the list it is in.
- **A list-valued attribute or property decides its own type:** `xs="1 2"` is a list of maths and
  `vertices` a list of points.
- **It shows** its items with commas when they are values or objects, and one after another, as a
  `<group>` does, when they are content.
- **`<ol>` and `<ul>` stay**, as content: a block moved whole by a `<shuffle>`. An `<li>` in a
  `<list>` is left out, with a warning suggesting `<ul>` or `<ol>`. A list shown as bullets is a
  repeat in a `<ul>`.
- **Hints:** an info when a math list's pieces are runs of letters, which a math reads as products
  (`red` is `r e d`; the name of a Greek letter or a function isn't one), suggesting `type="text"`;
  and one for a math list of tuples in a `<graph>`, which draws no points, suggesting
  `type="point"`. Where a list sits never changes its type.
- **A text entry holding a comma** is still one entry, but shown among the list's commas it reads as
  several: an info, naming the entry. It is at the list that shows it, naming its tag as written (a
  `<list>`, a `<sort>`), and at the outer list for a list written as another's item. A list a
  property makes (`$ci.choiceTexts`) has no tag written: the info is at the reference, naming no
  tag. A list in a `<setup>` has none there, and one where it is shown: at a reference that shows
  it, or, in a copy of what holds it, at the list as written. A list that isn't shown now, hidden
  with `hide` or in a case not shown, has the info too, at load (DIAGNOSTICS-2.9). Where a reader
  could type a comma into a text entry (a `<textInput>` in the list), the info is there whatever the
  entry is at load. Text split at its commas, an entry with none, and a list shown without commas
  (`displayWithCommas="false"`) give none.

**Examples.**

| Written                                                                                 | Result                                                              |
| --------------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `<list name="l">1, 2, 3</list><p>$l[2]</p>`                                             | shows `1, 2, 3 2`                                                   |
| `<list type="number">1/4 1</list>`                                                      | shows `0.25, 1`                                                     |
| `<list><point>(1,2)</point> (3,4)</list>`                                               | shows `(1, 2), (3, 4)`                                              |
| `<list name="e"/><list>$e <text>hi</text></list>`                                       | shows an error box; an error at the second `<list>` (today `e0076`) |
| `<list name="l"><text>a</text> <list name="l2"/></list><list>$l2 <text>b</text></list>` | shows `a b`                                                         |
| `<list type="content"><p>a</p><p>b</p></list>`                                          | shows `a b`                                                         |
| `<list><li>a</li></list>`                                                               | shows nothing, with a warning at `<li>a</li>`                       |
| `<list>red, green</list>`                                                               | shows `r e d, g r e e n`, with an info at the `<list>`              |
| `<list type="text"><text>red, green</text> blue</list>`                                 | shows `red, green, blue`, with an info at the `<list>`              |

**Exceptions.** How text is split: LISTS-1.6. Items of one type: LISTS-2.5. A list in brackets:
LISTS-2.9.

**Why.** Eight typed tags for one component drifted apart, and a `<group>` of several is one item,
so authors had no tag for a list of components.

**Related.** LISTS-1.3, LISTS-2.5, LISTS-2.8, LISTS-1.6, TYPES-2.1.

**Status.** Known violations: #4653 (the cells core gives no info for a text entry holding a comma
in a module copy's list, or one only the run knows), #4659 (the JavaScript core gives no info for a
list hidden with `hide` until it is shown), #4622 (the JavaScript core's info names a `<textList>`
`<list>`), #5317 (the cells core gives the hint for words for the name of a Greek letter or a
function), #5316, #5320 and #5331 (the cells core: a list of objects written in a sort by a property
loses an item, an entry of a list of objects or content is refused in another list, and a property
of an item of a list made from a sort's or a repeat's items is refused), #5225 (the cells core
refuses a list with an evaluation inside brackets), #5639 (the cells core: a function in a
list in a graph is drawn as its formula), #5770 (the cells core: a
piece that doesn't parse has no warning, and is `NaN` in a list of numbers).

**Cases.**

```yaml case
name: pieces of text are maths
doenetML: <list name="l">1, 2, 3</list><p>$l[2]</p>
expect: { shows: "1, 2, 3 2" }
```

```yaml case
name: type number asks for numbers
doenetML: <list type="number">1/4 1</list>
expect: { shows: "0.25, 1" }
```

```yaml case
name: text beside components is read as their type
doenetML: <list><point>(1,2)</point> (3,4)</list>
expect: { shows: "(1, 2), (3, 4)" }
```

```yaml case
principle: LISTS-2.5
name: an empty list has a type
doenetML: <list name="e"/><list>$e <text>hi</text></list>
expect:
    shows: ⟦e0076⟧
    diagnostics:
        - { level: error, marks: <list>$e <text>hi</text></list>, code: doenet-e0076 }
steps:
    - do: load
      doenetML: <list name="n"><list><list name="n2"/></list></list><list>$n2 <text>hi</text></list>
      expect:
          shows: ⟦e0076⟧
          diagnostics:
              - { level: error, marks: <list>$n2 <text>hi</text></list>, code: doenet-e0076 }
```

```yaml case
name: an empty list written in a list takes its type
doenetML: <list name="l"><text>a</text> <list name="l2"/></list><list>$l2 <text>b</text></list>
expect: { shows: a b }
```

```yaml case
principle: LISTS-2.8
name: a list of content shows its items one after another
doenetML: <list type="content"><p>a</p><p>b</p></list>
expect: { shows: a b }
```

```yaml case
name: an li in a list is left out
doenetML: <list><li>a</li></list>
expect:
    shows: ""
    diagnostics:
        - { level: warning, marks: <li>a</li>, code: doenet-w0212 }
steps:
    - do: load
      doenetML: <p><list>1 <li>a</li> 2</list></p>
      expect:
          shows: "1, 2"
          diagnostics:
              - { level: warning, marks: <li>a</li>, code: doenet-w0212 }
```

```yaml case
name: words in a math list get a hint
doenetML: <list>red, green</list>
expect:
    shows: r e d, g r e e n
    diagnostics:
        - { level: info, marks: "<list>red, green</list>", code: doenet-i0062 }
```

```yaml case
name: a text entry holding a comma is an info at the list that shows it, naming the entry and the tag
principle: DIAGNOSTICS-2.3
doenetML: |
    <p><list type="text"><text>red, green</text> blue</list></p>
    <p><textList><text>x,y</text> z</textList></p>
    <p><sort><text>b, c</text><text>a</text></sort></p>
expect:
    shows: "red, green, blue x,y, z a, b, c"
    diagnostics:
        - { level: info, marks: '<list type="text"><text>red, green</text> blue</list>', quotes: ["red, green", "<list>"], code: doenet-i0065 }
        - { level: info, marks: "<textList><text>x,y</text> z</textList>", quotes: ["x,y", "<textList>"], code: doenet-i0065 }
        - { level: warning, marks: "<textList><text>x,y</text> z</textList>", code: doenet-w0267 }
        - { level: info, marks: "<sort><text>b, c</text><text>a</text></sort>", quotes: ["b, c", "<sort>"], code: doenet-i0065 }
expectedFailures:
    js:
        ref: "#4622"
        reason: "the info at the `<textList>` names it `<list>`"
        fails:
            - 'after the load: no info at "<textList><text>x,y</text> z</textList>" quoting ["x,y","<textList>"]'
            - 'after the load: unexpected info doenet-i0065 at "<textList><text>x,y</text> z</textList>"'
    cells:
        ref: "#4653"
        reason: "the info at a retired `<textList>` names it `<list>`, the tag the parser reads it as"
        fails:
            - 'after the load: no info at "<textList><text>x,y</text> z</textList>"'
            - 'after the load: unexpected info doenet-i0065 at "<textList><text>x,y</text> z</textList>"'
```

```yaml case
name: a text entry holding a comma in a list a property makes is an info at the reference; a list extending it has its own
principle: DIAGNOSTICS-2.3
doenetML: |
    <choiceInput name="ci"><choice>a, b</choice><choice>c</choice></choiceInput>
    <p>$ci.choiceTexts</p>
    <p><list extend="$ci.choiceTexts"/></p>
expect:
    shows: "[] a, b, c a, b, c"
    diagnostics:
        - { level: info, marks: "$ci.choiceTexts", quotes: ["a, b"], code: doenet-i0065 }
        - { level: info, marks: '<list extend="$ci.choiceTexts"/>', quotes: ["a, b", "<list>"], code: doenet-i0065 }
```

```yaml case
name: no info for text split at its commas, entries with no comma, a list shown without commas, or a math list
doenetML: |
    <p><list type="text">red, green blue</list></p>
    <p><list type="text"><text>red</text> <text>green</text></list></p>
    <p><list type="text" displayWithCommas="false"><text>q, r</text> s</list></p>
    <p><list><math>(1,2)</math> 3</list></p>
expect:
    shows: "red, green blue red, green q, rs ( 1, 2 ), 3"
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004, the commas stay, and the entry holding a comma is an info"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
            - 'after the load: unexpected info doenet-i0065 at "<list type=\"text\" displayWithCommas=\"false\">'
```

```yaml case
name: a text entry holding a comma in a list in a setup is an info where the list is shown; in a list that is another's item, at the outer list
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup>
      <list name="l" type="text"><text>a, b</text> c</list>
      <module name="m"><p name="mp"><list type="text"><text>d, e</text></list></p></module>
    </setup>
    <p>$l[1].text</p>
    <p>$l</p>
    <module name="m2" copy="$m"/>
    <repeat name="r" for="1" valueName="v"><p><list type="text"><text>f, g</text></list></p></repeat>
expect:
    shows: "a, b a, b, c d, e f, g"
    diagnostics:
        - { level: info, marks: "$l", quotes: ["a, b"], code: doenet-i0065 }
        - { level: info, marks: '<list type="text"><text>d, e</text></list>', quotes: ["d, e", "<list>"], code: doenet-i0065 }
        - { level: info, marks: '<list type="text"><text>f, g</text></list>', quotes: ["f, g", "<list>"], code: doenet-i0065 }
steps:
    - do: load
      doenetML: |
          <textInput name="ti" prefill="a, b"/>
          <p><list><list type="text">$ti c</list></list></p>
          <p><list><list type="text"><text>e, f</text></list> g</list></p>
      expect:
          shows: "[a, b] a, b, c e, f, g"
          diagnostics:
              - { level: info, marks: '<list><list type="text">$ti c</list></list>', quotes: ["a, b", "<list>"], code: doenet-i0065 }
              - { level: info, marks: '<list><list type="text"><text>e, f</text></list> g</list>', quotes: ["e, f", "<list>"], code: doenet-i0065 }
expectedFailures:
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "<list type=\"text\"><text>d, e</text></list>"'
            - 'after step 1 (load): no info at "<list><list type=\"text\">$ti c</list></list>"'
```

```yaml case
name: a text entry holding a comma in a list hidden with hide is an info, before and after the list is shown
principle: [DIAGNOSTICS-2.3, DIAGNOSTICS-2.9]
doenetML: |
    <textInput name="ti" prefill="a, b"/>
    <list type="text" hide>$ti d</list>
    <booleanInput name="b"/>
    <textList hide="!$b"><text>c, d</text></textList>
expect:
    shows: "[a, b] [false]"
    diagnostics:
        - { level: info, marks: '<list type="text" hide>$ti d</list>', quotes: ["a, b", "<list>"], code: doenet-i0065 }
        - { level: info, marks: '<textList hide="!$b"><text>c, d</text></textList>', quotes: ["c, d"], code: doenet-i0065 }
        - { level: warning, marks: '<textList hide="!$b"><text>c, d</text></textList>', code: doenet-w0267 }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[a, b] [true] c, d"
          diagnostics:
              - { level: info, marks: '<list type="text" hide>$ti d</list>', quotes: ["a, b", "<list>"], code: doenet-i0065 }
              - { level: info, marks: '<textList hide="!$b"><text>c, d</text></textList>', quotes: ["c, d"], code: doenet-i0065 }
              - { level: warning, marks: '<textList hide="!$b"><text>c, d</text></textList>', code: doenet-w0267 }
expectedFailures:
    js:
        ref: "#4659"
        reason: "no info for a list hidden with `hide` until it is shown, and none for one never shown"
        fails:
            - 'after the load: no info at "<list type=\"text\" hide>$ti d</list>" quoting ["a, b","<list>"]'
            - 'after the load: no info at "<textList hide=\"!$b\"><text>c, d</text></textList>" quoting ["c, d"]'
            - 'after step 1 (setBoolean): no info at "<list type=\"text\" hide>$ti d</list>" quoting ["a, b","<list>"]'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<list type=\"text\" hide>$ti d</list>" quoting ["a, b","<list>"]'
```

```yaml case
name: type boolean asks for booleans, of pieces and of booleans written beside them
doenetML: |
    <p><list type="boolean">false true </list></p>
    <p><list type="boolean">
      <boolean>false</boolean>
      <boolean>not false</boolean>
    </list></p>
    <p><list type="boolean"><boolean>false</boolean><boolean>not false</boolean></list></p>
    <p><list type="boolean"> false true <boolean>not false</boolean> true <boolean>not true</boolean></list></p>
expect: { shows: "false, true false, true false, true false, true, true, true, false" }
```

```yaml case
name: text beside a reference is read as the type of what it names, a point, a number, a text, an entry of a list of points or a list of texts
doenetML: |
    <setup><point name="P">(1,2)</point><number name="n">3</number><text name="t">hello</text><polygon name="poly" vertices="(1,2) (3,4) (5,6)"/><list name="tl" type="text">a b</list></setup>
    <p><list>$P (7,8)</list> | <list>$n 1/4</list> | <list>$t red</list> | <list><math>x</math> 1/4</list> | <list>$poly.vertices[2] (0,0)</list> | <list>$tl red</list></p>
expect: { shows: "(1, 2), (7, 8) | 3, 0.25 | hello, red | x, \\frac{1}{4} | (3, 4), (0, 0) | a, b, red" }
```

```yaml case
name: an empty list two deep in a list of a type takes it, in a typed list too, read through a reference before it, and after a reload
doenetML: |
    <list name="first">$k2 <text>c</text></list>
    <list name="k"><text>a</text> <list><list name="k2"/></list></list>
    <list type="text">b <list name="t1"/></list><list>$t1 <text>d</text></list>
    <list type="boolean">true <list><list name="b2"/></list></list><list>$b2 <boolean>false</boolean></list>
    <list type="point">(1,2) <list><list name="q2"> </list></list></list><list>$q2 <point>(3,4)</point></list>
    <textList>e <list name="t3"/></textList><list>$t3 <text>f</text></list>
expect:
    shows: "c a b d true false (1, 2) (3, 4) e f"
    diagnostics:
        - { level: warning, marks: <textList>e <list name="t3"/></textList>, code: doenet-w0267 }
steps:
    - do: reload
      expect:
          shows: "c a b d true false (1, 2) (3, 4) e f"
          diagnostics:
              - { level: warning, marks: <textList>e <list name="t3"/></textList>, code: doenet-w0267 }
```

```yaml case
principle: [LISTS-2.5, TYPES-2.1]
name: an empty list keeps its own type where it is named, where its type is written and where it holds content
doenetML: |
    <text name="a">x</text><text name="b">y</text>
    <list>$a $b $e</list>
    <list type="line">$e</list>
    <list name="e"/>
    <list type="line"><list type="math"/></list>
    <list>$a <list type="math"/></list>
    <list>$a <list><sequence length="0"/></list></list>
    <p><list>$a <list name="l2"/></list></p><list>$l2 <math>1</math></list>
expect:
    shows: "x y ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ x ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <list>$a $b $e</list>, code: doenet-e0076 }
        - { level: error, marks: <list type="line">$e</list>, code: doenet-e0076 }
        - { level: error, marks: <list type="line"><list type="math"/></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$a <list type="math"/></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$a <list><sequence length="0"/></list></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$l2 <math>1</math></list>, code: doenet-e0076 }
```

```yaml case
principle: LISTS-2.5
name: an empty list written in a list of objects or content takes its type, and in a sort, a shuffle, a group, a math or a tally stays a list of maths
doenetML: |
    <text name="a">x</text>
    <p><list><atom symbol="N"/><list name="l1"/></list></p>
    <p><list>$l1 <atom symbol="H"/></list></p>
    <list>$l1 <math>1</math></list>
    <sort>$l1 <math>1</math></sort>
    <list><p>hi</p><list name="c1"/></list>
    <list>$c1 <math>1</math></list>
    <sort>$a <list/></sort>
    <shuffle>$a <list/></shuffle>
    <list>$a <group><list/></group></list>
    <sort><list name="s1"/></sort><list>$s1 <text>q</text></list>
    <math><list name="m1"/></math><list>$m1 <text>q</text></list>
    <tally><list name="u1"/></tally><list>$u1 <text>q</text></list>
expect:
    shows: "x \\text{N} \\text{H} ⟦e0076⟧ ⟦e0076⟧ hi ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ＿ ⟦⟧ ⟦e0076⟧ ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <list>$l1 <math>1</math></list>, code: doenet-e0076 }
        - { level: error, marks: <sort>$l1 <math>1</math></sort>, code: doenet-e0076 }
        - { level: error, marks: <list>$c1 <math>1</math></list>, code: doenet-e0076 }
        - { level: error, marks: <sort>$a <list/></sort>, code: doenet-e0076 }
        - { level: error, marks: <shuffle>$a <list/></shuffle>, code: doenet-e0076 }
        - { level: error, marks: <list>$a <group><list/></group></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$s1 <text>q</text></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$m1 <text>q</text></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$u1 <text>q</text></list>, code: doenet-e0076 }
        - { level: error, marks: <list name="m1"/> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list name=\"m1\"/>"'
            - 'unexpected warning doenet-w0203 at "<list name=\"m1\"/>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<list name=\"m1\"/>"'
            - 'unexpected warning doenet-w0203 at "<list name=\"m1\"/>"'
```

```yaml case
name: a list with no type is typed by its other items while an entry reads an entry of its own list or of another
doenetML: |
    <p><list name="l">3 $l[1]</list> | <list name="t"><text>xy</text> $t[1]</list> | <list name="n">3 <list>$n[1]</list></list></p>
    <p><list name="k1">3 $k2[1]</list> | <list name="k2">5 $k1[1]</list></p>
    <p><list name="a"><text>xy</text> $b[1]</list> | <list name="m">$b[1]</list> | <list name="b">$a[1] yz</list></p>
expect: { shows: "3, 3 | xy, xy | 3, 3 3, 5 | 5, 3 xy, xy | xy | xy, yz" }
```

```yaml case
name: an empty list with no type is a list of maths beside other items, written in a list of objects it takes their type, and a list that may hold items adds its type
principle: LISTS-2.5
doenetML: |
    <list name="a"><atom symbol="C"/><atom symbol="O"/></list><list name="e"/><list name="t" type="text">x y</list>
    <setup><number name="n">0</number><list name="se"><sequence length="$n"/></list><list name="m1"><math>1</math></list></setup>
    <p><list>$a $e</list></p>
    <p><list>$t $e</list></p>
    <p><list><atom symbol="N"/><list/></list></p>
    <p><sort sortByProp="atomicNumber"><atom symbol="O"/><list/><atom symbol="C"/></sort></p>
    <p><list name="l7">$e 1</list> $e.numItems $l7.numItems</p>
    <p><list><atom symbol="N"/> <mathList/></list></p>
    <p><sort sortByProp="atomicNumber"><atom symbol="O"/><textList/><atom symbol="C"/></sort></p>
    <p><list><atom symbol="C"/> $se</list></p>
    <p><list><atom symbol="C"/> $m1</list></p>
    <p><list>$nl $ml</list> <list>$ml $nl</list> <list>$nl <numberList/></list></p>
    <setup><numberList name="nl"/><mathList name="ml"/></setup>
expect:
    shows: "\\text{C}, \\text{O} x, y ⟦e0076⟧ ⟦e0076⟧ \\text{N} ⟦e0076⟧ 1 0 1 ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <list>$a $e</list>, code: doenet-e0076 }
        - { level: error, marks: <list>$t $e</list>, code: doenet-e0076 }
        - { level: error, marks: <sort sortByProp="atomicNumber"><atom symbol="O"/><list/><atom symbol="C"/></sort>, code: doenet-e0076 }
        - { level: error, marks: <list><atom symbol="N"/> <mathList/></list>, code: doenet-e0076 }
        - { level: error, marks: <sort sortByProp="atomicNumber"><atom symbol="O"/><textList/><atom symbol="C"/></sort>, code: doenet-e0076 }
        - { level: error, marks: <list><atom symbol="C"/> $se</list>, code: doenet-e0076 }
        - { level: error, marks: <list><atom symbol="C"/> $m1</list>, code: doenet-e0076 }
        - { level: warning, marks: <mathList/>, code: doenet-w0267 }
        - { level: warning, marks: <textList/>, code: doenet-w0267 }
        - { level: warning, marks: <numberList/>, code: doenet-w0267 }
        - { level: warning, marks: <numberList name="nl"/>, code: doenet-w0267 }
        - { level: warning, marks: <mathList name="ml"/>, code: doenet-w0267 }
```

```yaml case
name: an empty list that says its type is of that type beside other items, alone, beside text, and as a repeat's for
principle: LISTS-2.5
doenetML: |
    <list name="tl" type="text"/><list name="t" type="math"/><list name="nl" type="number"/><list name="pl" type="point"/>
    <p><list><atom symbol="C"/> $t</list></p>
    <p><list type="math">$tl 1</list></p>
    <p><list>$tl <boolean>true</boolean></list></p>
    <p><list>$tl <point>(1,2)</point></list></p>
    <p><list><list type="text"/> <point>(1,2)</point></list></p>
    <p><list>$pl <text>a</text></list></p>
    <p><list>$tl $nl</list></p>
    <p>[<list>$tl</list>] <list>a b $tl</list></p>
    <p>[<repeat for="$tl" valueName="v"><text>$v</text></repeat>]</p>
expect:
    shows: "⟦e0076⟧ 1 ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ [] a, b []"
    diagnostics:
        - { level: error, marks: <list><atom symbol="C"/> $t</list>, code: doenet-e0076 }
        - { level: error, marks: <list>$tl <boolean>true</boolean></list>, code: doenet-e0076 }
        - { level: error, marks: "<list>$tl <point>(1,2)</point></list>", code: doenet-e0076 }
        - { level: error, marks: '<list><list type="text"/> <point>(1,2)</point></list>', code: doenet-e0076 }
        - { level: error, marks: <list>$pl <text>a</text></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$tl $nl</list>, code: doenet-e0076 }
```

```yaml case
principle: LISTS-2.5
name: a typed empty list of booleans, atoms, polygons or content beside another type is an error, and so is one given to a list of another object type or content
doenetML: |
    <list name="eb" type="boolean"/><list name="ea" type="atom"/><list name="eq" type="polygon"/><list name="ec" type="content"/><list name="em" type="math"/>
    <list>$eb <math>x</math></list>
    <list>$ea <p>a</p></list>
    <list>$eq <line/></list>
    <list>$ec <math>x</math></list>
    <list type="line">$em</list>
    <list type="triangle">$eq</list>
    <list type="content">$ea</list>
    <list type="atom">$ec</list>
    <p>c</p>
expect:
    shows: "⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ c"
    diagnostics:
        - { level: error, marks: <list>$eb <math>x</math></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$ea <p>a</p></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$eq <line/></list>, code: doenet-e0076 }
        - { level: error, marks: <list>$ec <math>x</math></list>, code: doenet-e0076 }
        - { level: error, marks: <list type="line">$em</list>, code: doenet-e0076 }
        - { level: error, marks: <list type="triangle">$eq</list>, code: doenet-e0076 }
        - { level: error, marks: <list type="content">$ea</list>, code: doenet-e0076 }
        - { level: error, marks: <list type="atom">$ec</list>, code: doenet-e0076 }
```

```yaml case
principle: LISTS-2.5
name: a typed empty list of atoms or content shows nothing, counts none, and beside items of its type is no error
doenetML: |
    <p>[<list name="ea" type="atom"/>]</p>
    <p>[<list name="ec" type="content"/>]</p>
    <p>$ea.numItems $ec.numItems</p>
    <p><list>$ea <atom symbol="H"/></list></p>
    <list>$ec <p>a</p></list>
    <graph><list name="l3" type="polygon"><list/><triangle/></list></graph><p>$l3.numItems</p>
expect: { shows: "[] [] 0 0 \\text{H} a [graph: triangle] 1" }
```

```yaml case
principle: LISTS-2.5
name: an empty list of content in a sort holds nothing to compare, and beside a math in a repeat's for is an error, typed or taking the type of the list it is in
doenetML: |
    <list name="ec" type="content"/>
    <div><sort name="s1" sortByProp="text"><p>b</p>$ec<p>a</p></sort></div>
    <div><sort name="s2" sortByProp="text">$ec</sort></div>
    <div><sort>$ec<p>b</p><p>a</p></sort></div>
    <repeat for="$ec 1" valueName="v"><p>$v</p></repeat>
    <list type="content"><list name="e"/><p>c</p></list>
    <repeat for="$e 1" valueName="v"><p>$v</p></repeat>
    <p>$s1.numItems $s2.numItems</p>
expect:
    shows: "a b ⟦e0080⟧ ⟦e0081⟧ c ⟦e0081⟧ 2 0"
    diagnostics:
        - { level: error, marks: <sort>$ec<p>b</p><p>a</p></sort>, code: doenet-e0080 }
        - { level: error, marks: for="$ec 1", code: doenet-e0081 }
        - { level: error, marks: for="$e 1", code: doenet-e0081 }
```

```yaml case
principle: [LISTS-1.3, LISTS-2.3]
name: with no type, objects of one tag are a list of them, whatever separates them, indexed, counted and shown with commas
doenetML: |
    <p name="p"><list name="l"><atom symbol="H"/>, <atom symbol="He"/>,
      <atom symbol="O"/></list></p>
    <p name="q">$l[2].name $l.numItems $l[3]</p>
    <graph><list name="k"><line through="(0,0) (1,1)"/><line through="(0,1) (1,3)"/></list></graph><p name="r">$k.numItems $k[2].slope</p>
    <p name="s"><list hide name="h"><atom symbol="C"/></list>$h.hide</p>
expect:
    showsOf:
        - { name: p, shows: "\\text{H}, \\text{He}, \\text{O}" }
        - { name: q, shows: "Helium 3 \\text{O}" }
        - { name: r, shows: "2 2" }
        - { name: s, shows: "true" }
```

```yaml case
principle: LISTS-2.3
name: with no type, a list of content shows its items one after another, and an index reads an item's properties
doenetML: |
    <list name="l"><p name="a">one</p><p>two</p></list>
    <p name="p">$l.numItems $l[2].text $l.a.text</p>
expect: { shows: "one two 2 two one" }
```

```yaml case
principle: LISTS-2.5
name: a list of objects written or referenced in another is joined into it, and a sort by a property and a shuffle read its items
doenetML: |
    <p name="p"><list name="l"><atom symbol="H"/><list><atom symbol="He"/><atom symbol="C"/></list></list> $l.numItems $l[3].name</p>
    <p name="q"><list name="m">$l <atom symbol="N"/></list> $m.numItems</p>
    <setup><list name="f"><atom symbol="H"/><atom symbol="C"/><atom symbol="He"/></list></setup><p name="r"><sort sortByProp="atomicNumber"><atom symbol="N"/> $f</sort></p>
    <p name="s"><shuffle name="sh">$l</shuffle></p><p name="t">$sh.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "\\text{H}, \\text{He}, \\text{C} 3 Carbon" }
        - { name: q, shows: "\\text{H}, \\text{He}, \\text{C}, \\text{N} 4" }
        - { name: r, shows: "\\text{H}, \\text{He}, \\text{C}, \\text{N}" }
        - { name: t, shows: "3" }
```

```yaml case
principle: LISTS-2.5
name: a list of paragraphs in a sort by their text is its paragraphs, sorted
doenetML: <list name="c"><p>two</p><p>one</p></list><div name="d"><sort name="so" sortByProp="text">$c</sort></div><p name="u">$so[1].text $so.numItems</p>
expect: { showsOf: [{ name: d, shows: "one two" }, { name: u, shows: "one 2" }] }
```

```yaml case
principle: [LISTS-2.5, TYPES-2.1]
name: an item a sort, a shuffle, a collect, a select or a repeat gives by an index has its tag's type, so a list of such items is a list of that tag
doenetML: |
    <sort name="so" sortByProp="atomicNumber"><atom symbol="O"/><atom symbol="N"/></sort><group name="g"><atom symbol="F"/><atom symbol="Ne"/></group><collect name="co" componentType="atom" from="$g"/>
    <select name="sel" numToSelect="2"><option><atom symbol="B"/></option><option><atom symbol="B"/></option></select>
    <repeatForSequence name="r" length="2" valueName="v"><atom name="A" atomicNumber="$v"/><number name="k">$v</number></repeatForSequence>
    <repeat name="r2" for="1 2" valueName="v"><atom atomicNumber="$v"/></repeat><repeat name="r3" for="(1,2) (3,4)" valueName="v"><point name="P">$v</point></repeat><shuffle name="sh"><point>(5,6)</point><point>(5,6)</point></shuffle>
    <p name="p"><list>$so[1]</list> | <list>$co[2] $co[1]</list> | <list>$sel[1] $sel[2]</list> | <list>$r[2].A $r[1].A</list> | <list>$r[1].k $r[2].k</list> | <list>$r2[2] $r2[1]</list> | <list extend="$r[2].A"/></p>
    <graph name="gr"><list name="l9">$r3[2].P $r3[1].P</list><list name="l10">$sh[1] $sh[2]</list></graph><p name="q">$l9.numItems $l9[1].x | $l10[2].x</p>
expect:
    showsOf:
        - { name: p, shows: "\\text{N} | \\text{Ne}, \\text{F} | \\text{B}, \\text{B} | \\text{He}, \\text{H} | 1, 2 | \\text{He}, \\text{H} | \\text{He}" }
        - { name: q, shows: "2 3 | 5" }
        - { name: gr, shows: "[graph: point, point, point, point]" }
```

```yaml case
principle: [LISTS-2.5, TYPES-2.1]
name: an item of a list of objects or content by an index has its tag's type, in another list and in an extend
doenetML: |
    <list name="a"><atom symbol="H"/><atom symbol="C"/></list><list name="c"><p>one</p><p>two</p></list>
    <p name="p"><list name="l1">$a[2] $a[1]</list> $l1.numItems $l1[1].name</p><p name="q"><list name="l2" extend="$a[2]"/> $l2.numItems $l2[1].name</p>
    <list name="l8">$c[2] $c[1]</list><p name="t">$l8.numItems $l8[1].text</p>
expect:
    showsOf:
        - { name: p, shows: "\\text{C}, \\text{H} 2 Carbon" }
        - { name: q, shows: "\\text{C} 1 Carbon" }
        - { name: t, shows: "2 two" }
expectedFailures:
    cells:
        ref: "#5320"
        reason: "an entry of a list of objects or content is refused in another list, or a property of it is"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: t shows"
            - 'after the load: unexpected error cells-path-too-deep at "$l2[1].name"'
            - 'after the load: unexpected error cells-no-default-prop at "<list name=\"l8\">$c[2] $c[1]</list>"'
```

```yaml case
principle: LISTS-2.5
name: a list written in a sort of objects by a property, or in a list the sort reads, is its items, sorted with those beside it
doenetML: |
    <p name="r"><sort sortByProp="atomicNumber"><list><atom symbol="C"/><atom symbol="H"/></list> <atom symbol="He"/></sort></p>
    <setup><list name="l"><atom symbol="H"/><list><atom symbol="He"/><atom symbol="C"/></list></list></setup><p name="q"><sort sortByProp="atomicNumber"><atom symbol="N"/> $l</sort></p>
expect: { showsOf: [{ name: r, shows: "\\text{H}, \\text{He}, \\text{C}" }, { name: q, shows: "\\text{H}, \\text{He}, \\text{C}, \\text{N}" }] }
expectedFailures:
    cells:
        ref: "#5316"
        reason: "not sorted, and an item is lost"
        fails:
            - "after the load: r shows"
            - "after the load: q shows"
```

```yaml case
principle: LISTS-2.5
name: an item another list gives by an index has its tag's type, so text beside it is an error, and a sort of such objects has nothing to compare
doenetML: |
    <list name="a"><atom symbol="H"/><atom symbol="C"/></list>
    <p name="p"><list>$a[2] 5</list></p><p name="q"><sort>$a[2] $a[1]</sort></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: "⟦⟧" }]
    diagnostics:
        - { level: error, marks: "<list>$a[2] 5</list>" }
        - { level: error, marks: "<sort>$a[2] $a[1]</sort>" }
expectedFailures:
    cells:
        ref: "#5388"
        reason: "the text beside the item is taken, with no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<list>$a[2] 5</list>"'
```

```yaml case
principle: LISTS-2.5
name: with no type, an object beside a math, a text, a list of maths or another object, and content beside a math, are an error at the list
doenetML: |
    <p name="a"><list><atom symbol="H"/><math>x</math></list></p><p name="b"><list><atom symbol="H"/> He</list></p>
    <p name="c"><list><atom symbol="H"/><list>1 2</list></list></p><p name="d"><list><line/><circle/></list></p>
    <div name="e"><list><p>a</p><math>x</math></list></div>
expect:
    shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: '<list><atom symbol="H"/><math>x</math></list>' }
        - { level: error, marks: '<list><atom symbol="H"/> He</list>' }
        - { level: error, marks: '<list><atom symbol="H"/><list>1 2</list></list>' }
        - { level: error, marks: "<list><line/><circle/></list>" }
        - { level: error, marks: "<list><p>a</p><math>x</math></list>" }
```

```yaml case
name: a list of objects is gone over by a repeat, added to by an extend and copied
doenetML: |
    <list name="l"><atom symbol="H"/><atom symbol="C"/></list>
    <p name="p"><repeat for="$l" valueName="v">$v.name</repeat></p>
    <p name="q"><list extend="$l" name="l2"><atom symbol="O"/></list> $l2.numItems $l2[3].name</p>
    <p name="r"><list copy="$l" name="l3"/> $l3.numItems | $l.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "Hydrogen, Carbon" }
        - { name: q, shows: "\\text{H}, \\text{C}, \\text{O} 3 Oxygen" }
        - { name: r, shows: "\\text{H}, \\text{C} 2 | 2" }
```

```yaml case
principle: LISTS-2.3
name: a property after a list of objects is the list's own, so an item's is an error that suggests an index
doenetML: <list name="l"><atom symbol="H" name="h"/><atom symbol="He"/></list><p name="p">$l.atomicNumber</p><p name="q">$l[2].atomicNumber $l.h.name</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: "2 Hydrogen" }]
    diagnostics: [{ level: error, marks: "$l.atomicNumber", quotes: ["$l[1].atomicNumber"] }]
expectedFailures:
    js:
        ref: "#2674"
        reason: "no error box"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5139"
        reason: "the error suggests no index"
        fails:
            - 'no error at "$l.atomicNumber"'
            - 'unexpected error doenet-e0106 at "$l.atomicNumber"'
```

```yaml case
principle: TYPES-2.1
name: words in a math list are hinted at only where they are read as products, and so is a math list of tuples in a graph, as it draws no points
doenetML: |
    <p><list>x, y, z</list> <list>pi, alpha</list> <list>red, x+1</list> <list type="text">red, green</list> <list type="math">red, green</list> <list splitSymbols="false">red, green</list> <list>(1,2) (3,4)</list> <mathList>red, green</mathList></p>
    <graph name="g"><list>(1,2) (3,4)</list></graph><graph name="h"><list type="point">(1,2) (3,4)</list></graph><graph name="k"><list>(1,2) 3</list></graph>
expect:
    shows: "x, y, z \\pi, \\alpha r e d, x + 1 red, green r e d, g r e e n \\operatorname{red}, \\operatorname{green} (1, 2), (3, 4) r e d, g r e e n [graph: math, math] [graph: point, point] [graph: math, math]"
    diagnostics:
        - { level: info, marks: "<list>(1,2) (3,4)</list>", quotes: ['type="point"'] }
        - { level: warning, marks: "<mathList>red, green</mathList>" }
expectedFailures:
    cells:
        ref: "#5317"
        reason: "the hint for the name of a Greek letter"
        fails:
            - 'unexpected info doenet-i0062 at "<list>pi, alpha</list>"'
```

```yaml case
principle: TYPES-2.1
name: with no type, a list holding a property of a point or a polygon, or the value of a function, has that type, with no diagnostic
doenetML: |
    <setup><function name="f">x^2</function></setup><graph><point name="P">(1,2)</point><polygon name="pg" vertices="(0,0) (3,0) (0,1)"/></graph>
    <p name="p"><list>$P.xs 5</list> | <list>$$f(2) 3</list> | <list name="l">$pg.vertices</list> $l[2].x | <list><math>x</math><number>2</number></list> | <list/></p>
expect: { showsOf: [{ name: p, shows: "1, 2, 5 | 4, 3 | (0, 0), (3, 0), (0, 1) 3 | x, 2 |" }] }
```

```yaml case
principle: LISTS-2.3
name: a property after an index into a list of an item a sort or an iteration of a repeat gives is that item's
doenetML: |
    <sort name="so" sortByProp="atomicNumber"><atom symbol="O"/><atom symbol="N"/></sort><repeatForSequence name="r" length="2" valueName="v"><atom atomicNumber="$v"/></repeatForSequence>
    <p name="p"><list name="l">$so[1]</list> $l[1].name</p><p name="q"><list name="k">$r[2] $r[1]</list> $k[1].name</p>
expect: { showsOf: [{ name: p, shows: "\\text{N} Nitrogen" }, { name: q, shows: "\\text{He}, \\text{H} Helium" }] }
expectedFailures:
    cells:
        ref: "#5331"
        reason: "the property is refused"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'unexpected error cells-unsupported at "$l[1].name"'
            - 'unexpected error cells-unsupported at "$k[1].name"'
```

```yaml case
name: a list of points, of vectors or of maths with evaluations inside brackets
principle: LISTS-1.6
doenetML: |
    <function name="f">x^2</function>
    <graph><list type="point" name="l">(1,$$f(1)) (3,$$f(3))</list></graph>
    <list type="vector" name="v">(1,$$f(1))</list> <list name="m">($$f(3),1) 2</list>
    <p name="p">$l $l[2].y|$v|$m</p>
expect:
    showsOf: [{ name: p, shows: "(1, 1), (3, 9) 9|(1, 1)|(9, 1), 2" }]
expectedFailures:
    cells:
        ref: "#5225"
        reason: "an evaluation in a coordinate is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<list type=\"point\" name=\"l\">'
            - 'after the load: unexpected error cells-unsupported at "<list type=\"vector\" name=\"v\">'
            - 'after the load: unexpected error cells-unsupported at "<list name=\"m\">'
```

```yaml case
principle: [LISTS-1.8, VALUES-1.2, VALUES-2.3]
name: a piece of a list that doesn't parse is a blank entry, in maths and in numbers, with a warning at the list
doenetML: <p><list>a @ 1+1</list>|<list type="number">5 @ 2</list></p>
expect:
    shows: "a, ＿, 1 + 1|5, ＿, 2"
    diagnostics: [{ level: warning, marks: <list>a @ 1+1</list> }, { level: warning, marks: <list type="number">5 @ 2</list> }]
expectedFailures:
    js:
        ref: "#2581, #3210"
        reason: "no warning, and NaN in the list of numbers"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<list>a @ 1+1</list>"'
            - 'after the load: no warning at "<list type=\"number\">5 @ 2</list>"'
    cells:
        ref: "#5770"
        reason: "no warning, and NaN in the list of numbers"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<list>a @ 1+1</list>"'
            - 'after the load: no warning at "<list type=\"number\">5 @ 2</list>"'
```

### LISTS-2.8: a list's `type` names a value type, an object tag, or `content`

**Rule.** `type` on a `<list>` is one of:

- **a value type:** `math`, `number`, `text` or `boolean`. It says how entries are read and held,
  not which tags may be items: a `<number>` or `<integer>` in a list of maths, or a `<math>` in a
  list of numbers (holding its numerical value), converts with no error. There is no
  `type="integer"`;
- **an object tag**, matched exactly: it takes that tag and the tags built on it, decided by the
  tag written, never by a value. `type="polygon"` takes a `<triangle>`; `type="triangle"` takes no
  `<polygon>`, however many vertices it has;
- **`content`**, since all content is one type.

With a value type, `point`, `vector` or `interval`, an entry of another type is read as if wrapped
in the type's tag (`<point>`, `<math>`, `<text>`, …), so what converts is what that tag reads
(VALUES-1.1, VALUES-1.4); an entry the tag can't read is an error at load (`e0076`), such as a
`<line>` in a list of numbers or of texts (a line is read only as a math). A `<sequence>` among the
items is its items (LISTS-2.5), each an entry read so: in a list of points each is a point of one
dimension, so `(1,2) <sequence from="4" length="2"/>` is `(1,2), 4, 5`, written there or by
reference (`(1,2) $s`) (decided on #3250), and so in a copy of a list of points too. A `<group>` of several,
as an item, is an error too, until a group can be kept whole as a row (LISTS-2.11). An entry of
the type keeps its identity, with the properties of the list's type, and a change made through an
entry, such as a drag, goes back through the tag. Which properties can be read from an entry is
decided by the list's type, not by the tag written (TYPES-2.1): in a list of polygons, a
`<rectangle>`'s `width` is an error at load, read as `$v.width` in a repeat over the list, as
`$l[1].width` or by `<sort sortByProp="width">`; in a list of rectangles each of them reads the
width. Only a `type` converts: one written on the list, or on a `<sort>` or another list operator
that takes one, or the type a tag that does arithmetic already knows (LISTS-2.5). With no `type`,
the type is decided from the items, the nearest tag they are all built on for objects, and items
of more than one type are an error (LISTS-2.5).

An extend takes its type from its source, and its added children (REFERENCES-1.6) are typed with
the source's items: of a list with `type` written, it converts them under that type; of a list
whose type was decided from its items, an added child of another type is an error, as in
`<list>$ml <point/></list>`. `type` on an extend is an error at the attribute, whatever its value
(REFERENCES-1.9): write it on the source, or use `copy`.

Anything else is an error at the attribute, and the list's type is decided from what it holds.
The error suggests `number` for `integer` and `content` for a content tag such as `p`; for anything
else (`group`, an input, `banana`) it lists the types there are. `type` in another letter case is
applied, with a warning at it.

**Examples.**

| Written                                                                                                          | Result                                                                                       |
| ---------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `<list type="math"><number>1</number><integer>2</integer></list>`                                                | shows `1, 2`                                                                                 |
| `<list name="l" type="polygon"><triangle vertices="(0,0) (1,0) (0,1)"/></list><p>$l.numItems</p>`                | shows `1`                                                                                    |
| `<graph><list name="l" type="polygon"><rectangle width="4"/></list></graph><p>$l[1].width</p>`                 | shows `[graph]` and an error box; an error at `$l[1].width`                                  |
| `<graph><list name="l" type="rectangle"><rectangle width="4"/></list></graph><p>$l[1].width</p>`               | shows `[graph] 4`                                                                            |
| `<list type="integer">1 2</list><p>c</p>`                                                                        | shows `1, 2`, an error box, then `c`; an error at `type="integer"` (today `e0099`)           |
| `<list type="p"><p>a</p></list>`                                                                                 | shows `a` and an error box; an error at `type="p"`                                           |
| `<list type="group">1 2</list>`                                                                                  | shows `1, 2` and an error box; an error at `type="group"` listing the types                  |
| `<list type="text"><line through="(0,0) (1,1)"/></list>`                                                         | shows an error box; an error at the `<list>` (today `e0076`)                                 |
| `<list type="Text">a b</list>`                                                                                   | shows `a, b`, with a warning at `type="Text"`                                                |
| `<mathInput name="mi" prefill="(1,2)"/><list type="point">$mi (3,4)</list>`                                      | shows `[(1, 2)] (1, 2), (3, 4)`. Type `(5,6)` in `mi`: `[(5, 6)] (5, 6), (3, 4)`             |
| `<graph><vector name="v" tail="(1,1)" head="(3,4)"/><list name="l" type="point">$v</list></graph><p>$v.head</p>` | shows `[graph] (3, 4)`. Drag `$l[1]` to `(4, 4)`: `[graph] (5, 5)`                           |
| `<math name="m">1/4</math><list type="number">$m <math>3/4</math></list>`                                        | shows `\frac{1}{4} 0.25, 0.75`                                                               |
| `<text name="t">(1,2)</text><list type="point">$t <text>(3,4)</text></list>`                                     | shows `(1,2) (1, 2), (3, 4)`                                                                 |
| `<vector name="v" tail="(1,1)" head="(2,4)"/><list type="text">$v x</list>`                                      | shows `(1, 3) (1, 3), x`                                                                     |
| `<boolean name="b">true</boolean><list type="math">$b 2</list>`                                                  | shows `true ＿, 2` and an error box; an error at `$b` |
| `<list type="boolean"><number>1</number> true</list>`                                                            | shows `false, true` and an error box; an error at the `<number>` |
| `<point name="P" styleNumber="2">(1,2)</point><list name="l" type="point">$P</list><p>$l[1].styleNumber</p>`     | shows `(1, 2) (1, 2) 2`                                                                      |
| `<setup><line name="k" through="(0,0) (1,1)"/></setup><list type="point">$k (1,2)</list><p>c</p>`                | shows `＿, (1, 2)`, an error box, then `c`; an error at `$k` |
| `<setup><label name="L">hi</label></setup><list type="text">$L x</list>`                                         | shows `hi, x`                                                                                |
| `<setup><line name="k" through="(0,0) (1,1)"/></setup><list type="math">$k 2</list>`                             | shows `0 = -x + y, 2`                                                                        |
| `<setup><line name="k" through="(0,0) (1,1)"/></setup><list type="number">$k 2</list><p>c</p>`                   | shows an error box, then `c`; an error at the `<list>` (today `e0076`)                       |
| `<list type="boolean"><atom symbol="H"/> <line through="(0,0) (1,1)"/> <m>x</m> true</list>`                     | shows `false, false, false, true` and three error boxes; an error at each of the first three |
| `<list name="ml" type="math"><math>1</math></list><list extend="$ml"><point>(1,2)</point></list>`                | shows `1 1, (1, 2)`                                                                          |
| `<list name="ml"><math/><math/></list><list extend="$ml"><point/></list><p>c</p>`                                | shows `＿, ＿`, an error box, then `c`; an error at the extend (today `e0076`)               |
| `<list name="ml" type="math"><math>1</math></list><list name="e" extend="$ml" type="math">3</list><p>$e</p>`     | shows `1`, an error box, then `＿`; an error at `type="math"` (today `e0056`)                |

**Related.** LISTS-1.8, LISTS-2.5, LISTS-2.10, VALUES-1.1, VALUES-1.4, TYPES-2.5,
REFERENCES-1.6, REFERENCES-1.9, DIAGNOSTICS-2.8.

**Status.** Known violations: #2825 (a tag with an attribute in error shows no error box), #3263
(`<point>`, `<vector>` and `<interval>` read an `<atom>`, an `<m>` or a line as one coordinate, so
their lists refuse one, `e0076`, where it is to be a blank with an error at the entry), #3075 (the
cells core: `type="math"` on an extend of a list of numbers is no error), #3254 (the JavaScript core
leaves a vector, and a point written in the list, out of a list of texts, as out of a `<text>`),
#3163 (the cells core: the `styleNumber` of an entry written as text is a blank), #4509 (the
JavaScript core reads a list of texts among a list of booleans, or of booleans among one of maths,
as one blank),
#4719 (both cores read an entry's property from the tag written, not the list's type: a rectangle's
`width` in a list of polygons), #4717 (the cells core refuses a `<sort>` of a referenced list of
objects), #5595 (the cells core refuses `matrix` and some other objects as a type, and takes some
inputs), #5862 (the JavaScript core: `draggable` of an entry written as text is false). Open: which
tags are built on which (#3867).

**Cases.**

```yaml case
name: a value type converts integers and numbers
doenetML: <list type="math"><number>1</number><integer>2</integer></list>
expect: { shows: "1, 2" }
```

```yaml case
name: an object type takes the tags built on it
doenetML: <list name="l" type="polygon"><triangle vertices="(0,0) (1,0) (0,1)"/></list><p>$l.numItems</p>
expect: { shows: "1" }
```

```yaml case
name: type integer is an error
doenetML: <list type="integer">1 2</list><p>c</p>
expect:
    shows: 1, 2 ⟦e0099⟧ c
    diagnostics:
        - { level: error, marks: type="integer", quotes: ['type="number"'], code: doenet-e0099 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attribute's error shows no box"
        fails:
            - "after the load: shows"
```

```yaml case
name: a content tag's name is an error
doenetML: <list type="p"><p>a</p></list><list type="section"><section><p>s</p></section></list>
expect:
    shows: a ⟦e0099⟧ s ⟦e0099⟧
    diagnostics:
        - { level: error, marks: type="p", quotes: ['type="content"'], code: doenet-e0099 }
        - { level: error, marks: type="section", quotes: ['type="content"'], code: doenet-e0099 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attribute's error shows no box"
        fails:
            - "after the load: shows"
```

```yaml case
name: a type that names no type is an error at it, and the list's type is decided from what it holds
doenetML: |
    <p name="p1"><list name="l1" type="banana">a b</list></p>
    <p name="p2"><list name="l2" type="banana"><point>(1,2)</point><point>(3,4)</point></list></p>
    <p name="r">$l1 | $l2 | $l2[2].x</p>
expect:
    showsOf:
        - { name: p1, shows: "a, b ⟦e0099⟧" }
        - { name: p2, shows: "(1, 2), (3, 4) ⟦e0099⟧" }
        - { name: r, shows: "a, b | (1, 2), (3, 4) | 3" }
    diagnostics:
        - { level: error, marks: type="banana", quotes: ['"math"', '"number"', '"text"', '"boolean"', '"content"'], code: doenet-e0099 }
        - { level: error, marks: type="banana", quotes: ['"math"', '"number"', '"text"', '"boolean"', '"content"'], code: doenet-e0099 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attribute's error shows no box"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
```

```yaml case
principle: TYPES-2.5
name: a type in another letter case is applied, with a warning
doenetML: <list type="Text">a b</list>
expect:
    shows: a, b
    diagnostics:
        - { level: warning, marks: type="Text", code: doenet-w0197 }
steps:
    - do: load
      doenetML: <list type="Text">red green</list>
      expect:
          shows: red, green
          diagnostics:
              - { level: warning, marks: type="Text", code: doenet-w0197 }
```

```yaml case
name: a math input in a list of points is the point of its tuple
doenetML: <mathInput name="mi" prefill="(1,2)"/><list type="point">$mi (3,4)</list>
expect: { shows: "[(1, 2)] (1, 2), (3, 4)" }
steps:
    - do: typeMath
      name: mi
      value: (5,6)
      expect: { shows: "[(5, 6)] (5, 6), (3, 4)" }
```

```yaml case
principle: INTERACTION-1.2
name: dragging a math input's point writes back to the input
doenetML: <mathInput name="mi" prefill="(1,2)"/><graph><list name="l" type="point">$mi (3,4)</list><point name="Q" extend="$l[1]"/></graph>
expect: { shows: "[(1, 2)] [graph]" }
steps:
    - do: drag
      name: Q
      to: [5, 6]
      expect: { shows: "[(5, 6)] [graph]" }
```

```yaml case
name: an authored math tuple in a list of points
doenetML: <list type="point"><math>(1,2)</math> (3,4)</list>
expect: { shows: "(1, 2), (3, 4)" }
```

```yaml case
principle: INTERACTION-1.2
name: dragging an authored math's point writes back to the math
doenetML: <graph><list name="l" type="point"><math name="m">(1,2)</math></list><point name="Q" extend="$l[1]"/></graph><p>$m</p>
expect: { shows: "[graph] (1, 2)" }
steps:
    - do: drag
      name: Q
      to: [5, 6]
      expect: { shows: "[graph] (5, 6)" }
```

```yaml case
principle: LISTS-2.10
name: an authored vector in a list of points is the point at its displacement
doenetML: <list type="point"><vector tail="(1,1)" head="(3,4)"/></list>
expect: { shows: "(2, 3)" }
```

```yaml case
principle: [LISTS-2.10, INTERACTION-1.2]
name: dragging a vector's point moves the vector's displacement
doenetML: <graph><vector name="v" tail="(1,1)" head="(3,4)"/><list name="l" type="point">$v</list><point name="Q" extend="$l[1]"/></graph><p>$v.head</p>
expect: { shows: "[graph] (3, 4)" }
steps:
    - do: drag
      name: Q
      to: [4, 4]
      expect: { shows: "[graph] (5, 5)" }
```

```yaml case
name: a number in a list of maths
doenetML: <number name="n">0.5</number><list name="l" type="math">$n x</list>
expect: { shows: "0.5 0.5, x" }
```

```yaml case
name: a math in a list of numbers holds its numerical value
doenetML: <math name="m">1/4</math><list type="number">$m <math>3/4</math></list>
expect: { shows: "\\frac{1}{4} 0.25, 0.75" }
```

```yaml case
name: a text in a list of maths is read as a math
doenetML: <text name="t">x+1</text><list type="math">$t <text>2y</text></list>
expect: { shows: "x+1 x + 1, 2 y" }
```

```yaml case
name: text with a reference in a list of points
doenetML: <math name="a">1</math><list type="point">($a, 3)</list>
expect: { shows: "1 (1, 3)" }
```

```yaml case
principle: LISTS-2.3
name: a point in a list of points keeps its properties
doenetML: <point name="P" styleNumber="2">(1,2)</point><list name="l" type="point">$P</list><p>$l[1].styleNumber</p>
expect:
    shows: "(1, 2) (1, 2) 2"
    diagnostics:
        - { level: info, marks: styleNumber="2", code: doenet-i0067 }
```

```yaml case
principle: VALUES-1.4
name: a boolean in a list of maths is an error, with a blank there
doenetML: <boolean name="b">true</boolean><list type="math">$b 2</list>
expect:
    shows: "true ＿, 2 ⟦⟧"
    diagnostics:
        - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
principle: VALUES-1.4
name: a boolean by reference before a comma is an error in a list of maths or numbers, and a word in a list of texts
doenetML: |
    <setup><boolean name="b">true</boolean></setup>
    <p name="p"><list type="math">$b, 2</list></p>
    <p name="q"><list type="number">$b, 2</list></p>
    <p name="r"><list type="text">$b, 2</list></p>
expect:
    showsOf: [{ name: p, shows: "＿, 2 ⟦⟧" }, { name: q, shows: "＿, 2 ⟦⟧" }, { name: r, shows: "true, 2" }]
    diagnostics:
        - { level: error, marks: $b }
        - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
```

```yaml case
principle: VALUES-1.4
name: a number in a list of booleans is an error, with a blank there, as in a `<boolean>`
doenetML: <list type="boolean"><number>1</number> true</list>
expect:
    shows: "false, true ⟦⟧"
    diagnostics:
        - { level: error, marks: <number>1</number> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<number>1</number>"'
            - 'unexpected warning doenet-w0203 at "<number>1</number>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<number>1</number>"'
            - 'unexpected warning doenet-w0203 at "<number>1</number>"'
```

```yaml case
name: a text in a list of points is read as `<point>` reads it
doenetML: <text name="t">(1,2)</text><list type="point">$t <text>(3,4)</text></list>
expect: { shows: "(1,2) (1, 2), (3, 4)" }
```

```yaml case
principle: VALUES-1.4
name: a point in a list of booleans is an error, with a blank there, as in a `<boolean>`
doenetML: <setup><point name="P">(1,2)</point></setup><list type="boolean">$P true</list>
expect:
    shows: "false, true ⟦⟧"
    diagnostics:
        - { level: error, marks: $P }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$P"'
            - 'unexpected warning doenet-w0203 at "$P"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$P"'
            - 'unexpected warning doenet-w0203 at "$P"'
```

```yaml case
principle: VALUES-1.1
name: a vector in a list of texts is its displacement, as in a `<text>`
doenetML: <vector name="v" tail="(1,1)" head="(2,4)"/><list type="text">$v x</list>
expect: { shows: "(1, 3) (1, 3), x" }
expectedFailures:
    js:
        ref: "#3254"
        reason: "`<text>$v</text>` leaves the vector out (`w0107`), and the list's entry with it"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0107 at "$v"'
```

```yaml case
principle: VALUES-1.4
name: a line in a list of points is an error, with a blank there, as `<point>` will make it
doenetML: <setup><line name="k" through="(0,0) (1,1)"/></setup><list type="point">$k (1,2)</list><p>c</p>
expect:
    shows: "＿, (1, 2) ⟦⟧ c"
    diagnostics:
        - { level: error, marks: $k }
expectedFailures:
    js:
        ref: "#3311, #3263"
        reason: "no error, and no error box; `<point>` reads a line as one coordinate, so the list refuses it: e0076"
        fails:
            - 'after the load: shows'
            - 'no error at "$k"'
            - 'unexpected error doenet-e0076 at "<list type=\"point\">$k (1,2)</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$k"'
            - 'unexpected warning doenet-w0203 at "$k"'
```

```yaml case
name: "a label in a list of points is an error: `<point>` can't read it"
doenetML: <list type="point"><label>hi</label> (1,2)</list><p>c</p>
expect:
    shows: ⟦e0076⟧ c
    diagnostics:
        - level: error
          marks: <list type="point"><label>hi</label> (1,2)</list>
          code: doenet-e0076
```

```yaml case
name: a label in a list of texts is its text, as in a `<text>`
doenetML: <setup><label name="L">hi</label></setup><list type="text">$L x</list>
expect: { shows: "hi, x" }
```

```yaml case
name: a label written in a list of texts is its text, as in a `<text>`
doenetML: <list type="text"><label>hi</label> x</list>
expect: { shows: "hi, x" }
```

```yaml case
name: an angle in a list of maths is its measure, as in a `<math>`
doenetML: <setup><angle name="a">pi/2</angle></setup><list type="math">$a 2</list>
expect: { shows: "\\frac{\\pi}{2}, 2" }
```

```yaml case
name: a line in a list of maths is its equation, as in a `<math>`
doenetML: <setup><line name="k" through="(0,0) (1,1)"/></setup><list type="math">$k 2</list>
expect: { shows: "0 = -x + y, 2" }
```

```yaml case
name: an `<m>` in a list of maths is its math, as in a `<math>`
doenetML: <list type="math"><m>x^2</m> 2</list>
expect: { shows: "x^{2}, 2" }
```

```yaml case
name: "a line in a list of numbers is an error: `<number>` can't read it"
doenetML: <setup><line name="k" through="(0,0) (1,1)"/></setup><list type="number">$k 2</list><p>c</p>
expect:
    shows: ⟦e0076⟧ c
    diagnostics:
        - {
              level: error,
              marks: <list type="number">$k 2</list>,
              code: doenet-e0076,
          }
```

```yaml case
name: "an `<m>` in a list of numbers is an error: `<number>` can't read it"
doenetML: <list type="number"><m>3</m> 2</list><p>c</p>
expect:
    shows: ⟦e0076⟧ c
    diagnostics:
        - {
              level: error,
              marks: <list type="number"><m>3</m> 2</list>,
              code: doenet-e0076,
          }
```

```yaml case
name: a point written in a list of texts is its coordinates, as in a `<text>`
doenetML: <list type="text"><point>(1,2)</point> x</list>
expect: { shows: "(1, 2), x" }
expectedFailures:
    js:
        ref: "#3254"
        reason: "`<text><point>(1,2)</point></text>` leaves the point out (`w0107`), and the list's entry with it"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0107 at "<point>(1,2)</point>"'
```

```yaml case
name: a matrix in a list of maths is one entry
doenetML: <list type="math"><matrix><row>1 2</row></matrix> 3</list>
expect: { shows: "\\begin{bmatrix} 1 & 2 \\end{bmatrix}, 3" }
```

```yaml case
name: a matrix in a list of texts is read as `<text>` reads it
doenetML: <list type="text"><matrix><row>3</row></matrix> x</list>
expect: { shows: "[[3]], x" }
```

```yaml case
name: a list-valued property after an index is its entries
doenetML: <list name="g"><math>(1,2)</math><math>(3,4)</math></list><list type="number">$g[1].list $g[2].list</list>
expect: { shows: "(1, 2), (3, 4) 1, 2, 3, 4" }
```

```yaml case
principle: LISTS-2.5
name: with no type, a math and a text are still an error
doenetML: <list><math>1</math><text>a</text></list>
expect:
    shows: ⟦e0076⟧
    diagnostics:
        - level: error
          marks: <list><math>1</math><text>a</text></list>
          code: doenet-e0076
```

```yaml case
name: a text in a group in a list of points is read as `<point>` reads it
doenetML: <list type="point"><group><text>(1,2)</text></group> (3,4)</list>
expect: { shows: "(1, 2), (3, 4)" }
```

```yaml case
principle: VALUES-1.4
name: a point in a group in a list of booleans is an error, with a blank there, as in a `<boolean>`
doenetML: <list type="boolean"><group><point>(1,2)</point></group> true</list>
expect:
    shows: "false, true ⟦⟧"
    diagnostics:
        - { level: error, marks: "<point>(1,2)</point>" }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<point>(1,2)</point>"'
            - 'unexpected warning doenet-w0203 at "<point>(1,2)</point>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<point>(1,2)</point>"'
            - 'unexpected warning doenet-w0203 at "<point>(1,2)</point>"'
```

```yaml case
principle: REFERENCES-1.6
name: an extend of a list with `type` written reads its added children with that type
doenetML: <list name="ml" type="math"><math>1</math></list><list extend="$ml"><point>(1,2)</point></list>
expect: { shows: "1 1, (1, 2)" }
```

```yaml case
principle: REFERENCES-1.6
name: an extend of an extend takes the type written on the list it reaches
doenetML: <list name="a" type="math">1</list><list name="b" extend="$a"/><list extend="$b"><point>(1,2)</point></list>
expect: { shows: "1 1 1, (1, 2)" }
```

```yaml case
principle: REFERENCES-1.6
name: an extend in a `<repeat>` takes the type written on its source, whose entries name the repeat's value
doenetML: <repeat for="1 2" valueName="v"><p><list name="ml" type="math">$v</list> <list extend="$ml"><text>a</text></list></p></repeat>
expect: { shows: "1 1, a 2 2, a" }
```

```yaml case
principle: [LISTS-2.5, REFERENCES-1.6]
name: an extend of a list whose type is decided from its items is an error for an entry of another type
doenetML: <list name="ml"><math/><math/></list><list extend="$ml"><point/></list><p>c</p>
expect:
    shows: ＿, ＿ ⟦e0076⟧ c
    diagnostics:
        - { level: error, marks: <list extend="$ml"><point/></list>, code: doenet-e0076 }
steps:
    - do: load
      doenetML: <list name="ml">1, 2</list><list extend="$ml"><math>3</math></list><p>c</p>
      expect: { shows: "1, 2 1, 2, 3 c" }
```

```yaml case
principle: VALUES-1.4
name: an atom, a line or an m written in a list of booleans is an error, with a blank there, as in a `<boolean>`
doenetML: <list type="boolean"><atom symbol="H"/> <line through="(0,0) (1,1)"/> <m>x</m> true</list>
expect:
    shows: "false, false, false, true ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: <atom symbol="H"/> }
        - { level: error, marks: '<line through="(0,0) (1,1)"/>' }
        - { level: error, marks: <m>x</m> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<atom symbol=\"H\"/>"'
            - 'no error at "<line through=\"(0,0) (1,1)\"/>"'
            - 'no error at "<m>x</m>"'
            - 'unexpected warning doenet-w0203 at "<atom symbol=\"H\"/>"'
            - 'unexpected warning doenet-w0203 at "<line through=\"(0,0) (1,1)\"/>"'
            - 'unexpected warning doenet-w0203 at "<m>x</m>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<atom symbol=\"H\"/>"'
            - 'no error at "<line through=\"(0,0) (1,1)\"/>"'
            - 'no error at "<m>x</m>"'
            - 'unexpected warning doenet-w0203 at "<atom symbol=\"H\"/>"'
            - 'unexpected warning doenet-w0203 at "<line through=\"(0,0) (1,1)\"/>"'
            - 'unexpected warning doenet-w0203 at "<m>x</m>"'
```

```yaml case
principle: VALUES-1.4
name: a reference to an atom, a line or an m in a list of booleans is an error, with a blank there, as in a `<boolean>`
doenetML: <setup><atom name="A" symbol="H"/><line name="k" through="(0,0) (1,1)"/><m name="mm">x</m></setup><list type="boolean">$A $k $mm true</list>
expect:
    shows: "false, false, false, true ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $A }
        - { level: error, marks: $k }
        - { level: error, marks: $mm }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$A"'
            - 'no error at "$k"'
            - 'no error at "$mm"'
            - 'unexpected warning doenet-w0203 at "$A"'
            - 'unexpected warning doenet-w0203 at "$k"'
            - 'unexpected warning doenet-w0203 at "$mm"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$A"'
            - 'no error at "$k"'
            - 'no error at "$mm"'
            - 'unexpected warning doenet-w0203 at "$A"'
            - 'unexpected warning doenet-w0203 at "$k"'
            - 'unexpected warning doenet-w0203 at "$mm"'
```

```yaml case
principle: VALUES-1.4
name: an atom in a list of points is an error, with a blank there, as `<point>` will make it
doenetML: <list type="point"><atom symbol="H"/> (1,2)</list><p>c</p>
expect:
    shows: "＿, (1, 2) ⟦⟧ c"
    diagnostics:
        - { level: error, marks: <atom symbol="H"/> }
expectedFailures:
    js:
        ref: "#3311, #3263"
        reason: "no error, and no error box; `<point>` reads an atom as one coordinate, so the list refuses it: e0076"
        fails:
            - 'after the load: shows'
            - 'no error at "<atom symbol=\"H\"/>"'
            - 'unexpected error doenet-e0076 at "<list type=\"point\"><atom symbol=\"H\"/> (1,2)</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<atom symbol=\"H\"/>"'
            - 'unexpected warning doenet-w0203 at "<atom symbol=\"H\"/>"'
```

```yaml case
principle: VALUES-1.4
name: an m in a list of vectors is an error, with a blank there, as `<vector>` will make it
doenetML: <list type="vector"><m>x</m> (1,2)</list><p>c</p>
expect:
    shows: "＿, (1, 2) ⟦⟧ c"
    diagnostics:
        - { level: error, marks: <m>x</m> }
expectedFailures:
    js:
        ref: "#3311, #3263"
        reason: "no error, and no error box; `<vector>` reads an `<m>` as one coordinate, so the list refuses it: e0076"
        fails:
            - 'after the load: shows'
            - 'no error at "<m>x</m>"'
            - 'unexpected error doenet-e0076 at "<list type=\"vector\"><m>x</m> (1,2)</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<m>x</m>"'
            - 'unexpected warning doenet-w0203 at "<m>x</m>"'
```

```yaml case
principle: VALUES-1.4
name: a line in a list of intervals is an error, with a blank there, as `<interval>` will make it
doenetML: <setup><line name="k" through="(0,0) (1,1)"/></setup><list name="l" type="interval" hide>$k [1,2]</list><p><math>$l[2]</math></p>
expect:
    shows: "⟦⟧ [1, 2]"
    diagnostics:
        - { level: error, marks: $k }
expectedFailures:
    js:
        ref: "#3311, #3263"
        reason: "no error, and no error box; `<interval>` reads a line as one coordinate, so the list refuses it: e0076"
        fails:
            - 'after the load: shows'
            - 'no error at "$k"'
            - 'unexpected error doenet-e0076 at "<list name=\"l\" type=\"interval\" hide>$k [1,2]</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$k"'
            - 'unexpected warning doenet-w0203 at "$k"'
```

```yaml case
name: each entry of a point list is drawn as a point
doenetML: <graph><list type="point" name="Ps">(1,2) (3,4)</list></graph>
expect:
    shows: "[graph: point, point]"
    renders:
        Ps[1]: { kind: point, coords: [1, 2], movable: true }
        Ps[2]: { kind: point, coords: [3, 4], movable: true }
expectedFailures:
    js:
        ref: "#3316"
        reason: "Ps[1] does not resolve: a list's entry is not a component"
        fails:
            - "after the load: renders Ps[1]: it does not resolve"
            - "after the load: renders Ps[2]: it does not resolve"
```

```yaml case
name: a text, or a list of texts, in a list of booleans is an error, with a blank there, as in a `<boolean>`
principle: VALUES-1.4
doenetML: |
    <setup><text name="t">true</text><list name="tl" type="text">true false</list></setup>
    <p name="p"><list type="boolean">true false $t</list></p><p name="q"><list type="boolean">$tl true</list></p>
expect:
    showsOf: [{ name: p, shows: "true, false, false ⟦⟧" }, { name: q, shows: "false, false, true ⟦⟧" }]
    diagnostics: [{ level: error, marks: $t }, { level: error, marks: $tl }]
expectedFailures:
    js:
        ref: "#3311, #4509"
        reason: "a warning, with no error box; a list of texts among the items is one blank entry, not each of its texts"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'no error at "$t"'
            - 'no error at "$tl"'
            - 'unexpected warning doenet-w0203 at "$t"'
            - 'unexpected warning doenet-w0203 at "$tl"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'no error at "$t"'
            - 'no error at "$tl"'
            - 'unexpected warning doenet-w0203 at "$t"'
            - 'unexpected warning doenet-w0203 at "$tl"'
```

```yaml case
name: a list of booleans copied from a list of texts is an error, before and after a reload
principle: [COPIES-2.2, REFERENCES-2.2, DIAGNOSTICS-2.6]
doenetML: <setup><list name="s" type="text">true</list></setup><p name="p"><list type="boolean" copy="$s"/></p>
expect: { shows: "⟦⟧", diagnostics: [{ level: error, marks: <list type="boolean" copy="$s"/>, quotes: [$s] }] }
steps:
    - { do: reload, expect: { shows: "⟦⟧", diagnostics: [{ level: error, marks: <list type="boolean" copy="$s"/>, quotes: [$s] }] } }
```

```yaml case
name: lists of numbers and of texts read a list of maths, and a list of maths a list of texts
doenetML: |
    <setup><list name="ml" type="math">1/2 2</list><list name="tl" type="text">a b</list></setup>
    <p><list type="number">$ml</list></p><p><list type="text">$ml</list></p><p><list type="math">$tl</list></p>
expect: { shows: "0.5, 2 1/2, 2 a, b" }
```

```yaml case
name: children written in a list's extend are read as beside the reference in a list, a boolean in a list of maths a blank with one error
principle: [REFERENCES-1.9, VALUES-1.4]
doenetML: |
    <setup><boolean name="b">true</boolean><math name="c">3</math><number name="n">1</number>
    <list name="ml" type="math">1 2</list><list name="bl" type="boolean">true</list></setup>
    <p name="p"><list extend="$ml">$c</list></p><p name="q"><list type="math">$ml $c</list></p>
    <p name="r"><list extend="$ml">$b</list></p><p name="s"><list extend="$bl">$n</list></p>
expect:
    showsOf: [{ name: p, shows: "1, 2, 3" }, { name: q, shows: "1, 2, 3" }, { name: r, shows: "1, 2, ＿ ⟦⟧" }, { name: s, shows: "true, false ⟦⟧" }]
    diagnostics: [{ level: error, marks: $b }, { level: error, marks: $n }]
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: r shows'
            - 'after the load: s shows'
            - 'no error at "$b"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "$n"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: r shows'
            - 'after the load: s shows'
            - 'no error at "$b"'
            - 'no error at "$n"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'unexpected warning doenet-w0203 at "$n"'
```

```yaml case
name: a math, an integer and a number in a list of numbers are its numbers
doenetML: <list type="number"><math>1/4</math> <integer>3</integer> <number>2</number></list>
expect: { shows: "0.25, 3, 2" }
```

```yaml case
principle: VALUES-1.1
name: a math with no numerical value in a list of numbers is NaN, as in a `<number>`
doenetML: <math name="m">x</math><list type="number"><math>x</math> 2 $m</list>
expect: { shows: "x NaN, 2, NaN" }
```

```yaml case
name: "a circle in a list of booleans is an error: `<boolean>` can't read it"
doenetML: <list type="boolean"><circle/> true</list><p>c</p>
expect:
    shows: ⟦e0076⟧ c
    diagnostics:
        - { level: error, marks: <list type="boolean"><circle/> true</list>, code: doenet-e0076 }
```

```yaml case
name: "a line in a list of texts is an error: `<text>` can't read it, which reads a line only as a math"
doenetML: <list type="text"><line through="(0,0) (1,1)"/></list><p>c</p>
expect:
    shows: ⟦e0076⟧ c
    diagnostics:
        - { level: error, marks: '<list type="text"><line through="(0,0) (1,1)"/></list>', code: doenet-e0076 }
```

```yaml case
name: a group, an input, a repeat, an operator or a typed list's tag as a type is an error at it, and the list's type is decided from what it holds
doenetML: |
    <p><list type="group">1 2</list></p>
    <p><list type="mathInput">1 2</list></p>
    <p><list type="repeat">1 2</list></p>
    <p><list type="sum">1 2</list></p>
    <p><list type="textList">1 2</list></p>
expect:
    shows: "1, 2 ⟦e0099⟧ 1, 2 ⟦e0099⟧ 1, 2 ⟦e0099⟧ 1, 2 ⟦e0099⟧ 1, 2 ⟦e0099⟧"
    diagnostics:
        - { level: error, marks: type="group", quotes: ['"math"', '"number"', '"text"', '"boolean"', '"content"'], code: doenet-e0099 }
        - { level: error, marks: type="mathInput", quotes: ['"math"', '"number"', '"text"', '"boolean"', '"content"'], code: doenet-e0099 }
        - { level: error, marks: type="repeat", quotes: ['"math"', '"number"', '"text"', '"boolean"', '"content"'], code: doenet-e0099 }
        - { level: error, marks: type="sum", quotes: ['"math"', '"number"', '"text"', '"boolean"', '"content"'], code: doenet-e0099 }
        - { level: error, marks: type="textList", quotes: ['"math"', '"number"', '"text"', '"boolean"', '"content"'], code: doenet-e0099 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attributes' errors show no box"
        fails:
            - "after the load: shows"
```

```yaml case
name: an object type takes each tag built on it, and an entry has the type's properties
doenetML: |
    <graph><list name="l" type="polygon"><triangle/><rectangle/><polygon vertices="(0,0) (1,0) (1,1) (0,1)"/></list></graph>
    <p>$l.numItems $l[2].numVertices</p>
expect: { shows: "[graph: triangle, rectangle, polygon] 3 4" }
```

```yaml case
principle: TYPES-2.1
name: an entry of a list of polygons has only a polygon's properties, so its numVertices is read in a repeat, and a rectangle's width read in a repeat, by index or by a sort is an error at load
doenetML: |
    <graph><list name="l" type="polygon"><rectangle width="4"><label>A</label></rectangle><rectangle width="2"><label>B</label></rectangle></list></graph>
    <p><repeat for="$l" valueName="w">$w.numVertices</repeat></p>
    <p><repeat for="$l" valueName="v">$v.width</repeat></p><p>$l[1].width</p>
    <setup><sort name="s" sortByProp="width">$l</sort></setup><p>$s[1].label $s[2].label</p>
expect:
    shows: "[graph: rectangle, rectangle] 4, 4 ⟦⟧, ⟦⟧ ⟦⟧ A B"
    diagnostics:
        - { level: error, marks: $v.width }
        - { level: error, marks: "$l[1].width" }
        - { level: error, marks: sortByProp="width" }
expectedFailures:
    js:
        ref: "#4719"
        reason: "an entry's property is read from the rectangle, not the list's type: the widths are read, and the sort sorts by them with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$v.width"'
            - 'after the load: no error at "$l[1].width"'
            - 'after the load: no error at "sortByProp=\"width\""'
            - 'after the load: unexpected warning doenet-w0198 at "sortByProp=\"width\""'
    cells:
        ref: "#4719, #4717"
        reason: "$l[1].width reads the rectangle's width; a sort of a list of rectangles is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "$l[1].width"'
            - 'after the load: no error at "sortByProp=\"width\""'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s\"'
            - 'after the load: no error at "$v.width'
            - 'after the load: unexpected error doenet-e0106 at "$s[1].label"'
            - 'after the load: unexpected error doenet-e0106 at "$s[2].label"'
```

```yaml case
principle: TYPES-2.1
name: an entry of a list of rectangles has a rectangle's properties, so its width is read in a repeat, by index and by a sort
doenetML: |
    <graph><list name="l" type="rectangle"><rectangle width="4"><label>A</label></rectangle><rectangle width="2"><label>B</label></rectangle></list></graph>
    <p><repeat for="$l" valueName="v">$v.width</repeat></p><p>$l[1].width</p>
    <setup><sort name="s" sortByProp="width">$l</sort></setup><p>$s[1].label $s[2].label</p>
expect: { shows: "[graph: rectangle, rectangle] 4, 2 4 B A" }
```

```yaml case
name: a list of triangles takes a triangle, and no rectangle or polygon, however many vertices it has
doenetML: |
    <graph><list name="ok" type="triangle"><triangle/></list><list type="triangle"><rectangle/></list><list type="triangle"><polygon vertices="(0,0) (1,0) (0,1)"/></list></graph>
    <p>$ok.numItems</p>
expect:
    shows: "[graph: triangle] ⟦e0076⟧ ⟦e0076⟧ 1"
    diagnostics:
        - { level: error, marks: <list type="triangle"><rectangle/></list>, code: doenet-e0076 }
        - { level: error, marks: '<list type="triangle"><polygon vertices="(0,0) (1,0) (0,1)"/></list>', code: doenet-e0076 }
```

```yaml case
name: a list of an object type takes a reference to one, and text or another object is an error
doenetML: |
    <atom name="H" symbol="H"/>
    <p><list type="atom">$H <atom symbol="He"/></list></p>
    <p><list type="atom">$H hello</list></p>
    <p><list type="line"><point/></list></p>
    <p><list type="line">a b</list></p>
expect:
    shows: "\\text{H} \\text{H}, \\text{He} ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧"
    diagnostics:
        - { level: error, marks: <list type="atom">$H hello</list>, code: doenet-e0076 }
        - { level: error, marks: <list type="line"><point/></list>, code: doenet-e0076 }
        - { level: error, marks: <list type="line">a b</list>, code: doenet-e0076 }
```

```yaml case
principle: TYPES-2.1
name: a typed list read in another, through a reference or written in it, has its written type
doenetML: |
    <graph>
      <list name="l" type="polygon"><triangle/></list>
      <list type="triangle">$l</list>
      <list type="triangle"><list type="polygon"><triangle/></list></list>
      <list name="ok" type="polygon">$l <list type="triangle"><triangle/></list></list>
    </graph>
    <p>$ok.numItems</p>
expect:
    shows: "[graph: triangle, triangle, triangle] ⟦e0076⟧ ⟦e0076⟧ 2"
    diagnostics:
        - { level: error, marks: <list type="triangle">$l</list>, code: doenet-e0076 }
        - { level: error, marks: <list type="triangle"><list type="polygon"><triangle/></list></list>, code: doenet-e0076 }
```

```yaml case
name: a list of content takes a section, a group of several is one item, an index reads an item's properties, and a math is an error
doenetML: |
    <div><list name="l" type="content"><p>one</p><section><title>S</title><p>two</p></section><group><p>three</p><p>four</p></group></list></div>
    <p>$l.numItems $l[1].text $l[2].title</p>
    <list type="content"><p>one</p><math>x</math></list><p>c</p>
expect:
    shows: "one S two three four 3 one S ⟦e0076⟧ c"
    diagnostics:
        - { level: error, marks: <list type="content"><p>one</p><math>x</math></list>, code: doenet-e0076 }
```

```yaml case
name: a list of points takes a tag built on a point, beside a point and text
doenetML: <p><list type="point"><point>(1,2)</point> <equilibriumPoint>(3,4)</equilibriumPoint> (5,6)</list></p>
expect: { shows: "(1, 2), (3, 4), (5, 6)" }
```

```yaml case
principle: TYPES-2.5
name: an object tag or content in another letter case is applied, with a warning
doenetML: <p><list type="Atom"><atom symbol="H"/></list></p><div><list type="Content"><p>one</p></list></div>
expect:
    shows: "\\text{H} one"
    diagnostics:
        - { level: warning, marks: type="Atom", code: doenet-w0197 }
        - { level: warning, marks: type="Content", code: doenet-w0197 }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: an attribute a list of objects doesn't take is an error at it
doenetML: <p><list type="atom" displayDigits="3"><atom symbol="H"/></list></p>
expect:
    shows: "\\text{H} ⟦e0004⟧"
    diagnostics:
        - { level: error, marks: displayDigits="3", code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attribute's error shows no box"
        fails:
            - "after the load: shows"
```

```yaml case
name: "a matrix, a periodic set, a subset of the reals, a spreadsheet and an orbital diagram are objects, so each names a list's type"
doenetML: |
    <list name="a" type="matrix"><matrix><row>1 2</row></matrix><matrix><row>3 4</row></matrix></list>
    <list name="b" type="periodicSet"><periodicSet offsets="0" period="1"/><periodicSet offsets="1" period="2"/></list>
    <list name="c" type="subsetOfReals"><subsetOfReals>(1,2)</subsetOfReals></list><list name="d" type="spreadsheet"><spreadsheet minNumRows="1" minNumColumns="1"/></list><list name="e" type="orbitalDiagram"><orbitalDiagram/></list>
    <p name="p">$a.numItems $b.numItems $b[2].period $c.numItems $d.numItems $e.numItems</p>
expect: { showsOf: [{ name: p, shows: "2 2 2 1 1 1" }] }
expectedFailures:
    cells:
        ref: "#5595"
        reason: "an error at each type"
        fails:
            - 'after the load: unexpected error doenet-e0099 at "type=\"matrix\""'
            - 'after the load: unexpected error doenet-e0099 at "type=\"periodicSet\""'
            - 'after the load: unexpected error doenet-e0099 at "type=\"subsetOfReals\""'
            - 'after the load: unexpected error doenet-e0099 at "type=\"spreadsheet\""'
            - 'after the load: unexpected error doenet-e0099 at "type=\"orbitalDiagram\""'
```

```yaml case
name: "a slider, a code editor, another input or a curve's controlVectors as a type is an error at it, and the list's type is decided from what it holds"
doenetML: |
    <p name="p"><list type="slider">1 2</list>|<list type="codeEditor">1 2</list>|<list type="subsetOfRealsInput">1 2</list>|<list type="orbitalDiagramInput">1 2</list>|<list type="controlVectors">1 2</list></p>
expect:
    showsOf: [{ name: p, shows: "1, 2 ⟦e0099⟧|1, 2 ⟦e0099⟧|1, 2 ⟦e0099⟧|1, 2 ⟦e0099⟧|1, 2 ⟦e0099⟧" }]
    diagnostics:
        - { level: error, marks: type="slider", code: doenet-e0099 }
        - { level: error, marks: type="codeEditor", code: doenet-e0099 }
        - { level: error, marks: type="subsetOfRealsInput", code: doenet-e0099 }
        - { level: error, marks: type="orbitalDiagramInput", code: doenet-e0099 }
        - { level: error, marks: type="controlVectors", code: doenet-e0099 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attributes' errors show no box"
        fails:
            - 'after the load: p shows'
    cells:
        ref: "#5595"
        reason: "each is taken as a type, so the list is an error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "type=\"slider\""'
            - 'after the load: no error at "type=\"codeEditor\""'
            - 'after the load: no error at "type=\"subsetOfRealsInput\""'
            - 'after the load: no error at "type=\"orbitalDiagramInput\""'
            - 'after the load: no error at "type=\"controlVectors\""'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"slider\">1 2</list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"codeEditor\">1 2</list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"subsetOfRealsInput\">1 2</list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"orbitalDiagramInput\">1 2</list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"controlVectors\">1 2</list>"'
```

```yaml case
name: an input, a boolean or a label written in a copy of a typed list is read as in the list written alone, after the source's entries
# the math input is fixed, so its entry in a list of texts can't come to hold a comma (#3949)
doenetML: |
    <setup><list name="n" type="number">1 2</list><list name="t" type="text">a b</list><list name="l" type="point">(1,2)</list><boolean name="b">true</boolean></setup>
    <textInput name="ti" prefill="5"/> <mathInput name="mi" fixed prefill="7"/>
    <p name="p"><list type="number" copy="$n">$ti</list>|<list type="text" copy="$t">$mi</list>|<list type="number" copy="$n">$b</list>|<list type="text" copy="$t"><label>L</label></list></p>
    <p name="q"><list type="point" copy="$l">$b</list></p>
expect:
    showsOf: [{ name: p, shows: "1, 2, 5|a, b, 7|1, 2, ＿ ⟦⟧|a, b, L" }, { name: q, shows: "(1, 2), ＿ ⟦⟧" }]
    diagnostics:
        - { level: error, marks: "$b" }
        - { level: error, marks: "$b" }
steps:
    - do: typeText
      name: ti
      value: "6"
      expect:
          showsOf: [{ name: p, shows: "1, 2, 6|a, b, 7|1, 2, ＿ ⟦⟧|a, b, L" }, { name: q, shows: "(1, 2), ＿ ⟦⟧" }]
          diagnostics: [{ level: error, marks: "$b" }, { level: error, marks: "$b" }]
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'after step 1 (typeText): p shows'
            - 'after step 1 (typeText): q shows'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'no error at "$b"'
            - 'unexpected warning doenet-w0203 at "$b"'
            - 'after step 1 (typeText): p shows'
            - 'after step 1 (typeText): q shows'
```

```yaml case
name: a sequence or a list written in a copy of a typed list gives its entries after the source's
doenetML: |
    <setup><list name="n" type="number">1 2</list><list name="m" type="math">1 2</list><list name="o" type="number">8 9</list></setup>
    <p><list type="number" copy="$n"><sequence from="3" length="2"/> 7</list>|<list type="math" copy="$m"><sequence from="3" length="1"/></list>|<list type="math" copy="$m">$o</list></p>
expect: { shows: "1, 2, 3, 4, 7|1, 2, 3|1, 2, 8, 9" }
```

```yaml case
name: a sequence in a list of points is its items, each a point of one dimension, written there, by reference or in a copy
doenetML: |
    <setup><sequence name="s" from="4" length="2"/><list name="pl" type="point">(1,2)</list></setup>
    <p name="a"><list name="l" type="point">(1,2) <sequence from="4" length="2"/></list></p>
    <p name="b"><list name="m" type="point">(1,2) $s</list></p>
    <p name="c"><list type="point" copy="$pl"><sequence from="3" length="1"/></list></p>
    <p name="d">$l.numItems $m.numItems $l[2].numDimensions $m[3].x</p>
expect:
    showsOf:
        - { name: a, shows: "(1, 2), 4, 5" }
        - { name: b, shows: "(1, 2), 4, 5" }
        - { name: c, shows: "(1, 2), 3" }
        - { name: d, shows: "3 3 1 5" }
expectedFailures:
    js:
        ref: "#5125"
        reason: "a sequence written in the list is one blank point, with a warning; one by reference is left out, with a warning"
        fails:
            - "after the load: a shows"
            - "after the load: b shows"
            - "after the load: c shows"
            - "after the load: d shows"
            - 'after the load: unexpected warning doenet-w0203 at "<sequence from=\"4\" length=\"2\"/>"'
            - 'after the load: unexpected warning doenet-w0203 at "<sequence from=\"3\" length=\"1\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<list name=\"m\" type=\"point\">(1,2) $s</list>"'
    cells:
        ref: "#5126"
        reason: "the sequence's items are one point, (4, 5); in a copy of a list of points it is an error at the copy"
        fails:
            - "after the load: a shows"
            - "after the load: b shows"
            - "after the load: c shows"
            - "after the load: d shows"
            - "after the load: unexpected error cells-unsupported at \"<list name=\\\"l\\\" type=\\\"point\\\">(1,2) <sequence from=\\\"4\\\" length=\\\"2\\\"/></list>\""
            - "after the load: unexpected error cells-unsupported at \"<list name=\\\"m\\\" type=\\\"point\\\">(1,2) $s</list>\""
            - "after the load: unexpected error cells-unsupported at \"<list type=\\\"point\\\" copy=\\\"$pl\\\"><sequence from=\\\"3\\\" length=\\\"1\\\"/></list>\""
```

```yaml case
name: a value, a point, an interval, an m, a matrix, a sequence or a group in a copy of a list of maths is an entry after the source's, written there or by reference, as beside a reference to it in a list
# the math and text inputs are fixed, so no entry can come to hold what the list can't read (#3949)
doenetML: |
    <setup><list name="l" type="math">1 2</list><math name="rMath">3</math><number name="rNumber">4</number><integer name="rInteger">5</integer><text name="rText">6</text><boolean name="rBoolean">true</boolean><point name="rPoint">(3,4)</point><vector name="rVector">(5,6)</vector><interval name="rInterval">(7,8)</interval><angle name="rAngle">7</angle><m name="rM">8</m><matrix name="rMatrix"><row>1 2</row></matrix><sequence name="rSequence" from="9" length="1"/><group name="rGroup"><math>10</math></group><mathInput name="rMathInput" fixed prefill="11"/><textInput name="rTextInput" fixed prefill="12"/><booleanInput name="rBooleanInput"/><choiceInput name="rChoiceInput"><choice>3</choice></choiceInput></setup>
    <p name="c"><list type="math" copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <interval>(7,8)</interval> <angle>7</angle> <m>8</m> <matrix><row>1 2</row></matrix> <sequence from="9" length="1"/> <group><math>10</math></group></list></p>
    <p name="w"><list type="math">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <interval>(7,8)</interval> <angle>7</angle> <m>8</m> <matrix><row>1 2</row></matrix> <sequence from="9" length="1"/> <group><math>10</math></group></list></p>
    <p name="cr"><list type="math" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rPoint $rVector $rInterval $rAngle $rM $rMatrix $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
    <p name="wr"><list type="math">$l $rMath $rNumber $rInteger $rText $rBoolean $rPoint $rVector $rInterval $rAngle $rM $rMatrix $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
expect:
    showsOf:
        - { name: c, shows: "1, 2, 3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 8, \\begin{bmatrix} 1 & 2 \\end{bmatrix}, 9, 10 ⟦⟧" }
        - { name: w, shows: "1, 2, 3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 8, \\begin{bmatrix} 1 & 2 \\end{bmatrix}, 9, 10 ⟦⟧" }
        - { name: cr, shows: "1, 2, 3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 8, \\begin{bmatrix} 1 & 2 \\end{bmatrix}, 9, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "1, 2, 3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 8, \\begin{bmatrix} 1 & 2 \\end{bmatrix}, 9, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
```

```yaml case
name: a line, a function or an ion in a copy of a list of maths is an entry after the source's, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="math">1 2</list><line name="rLine" equation="y=x"/><function name="rFunction">x</function><ion name="rIon" symbol="Na" charge="1"/></setup>
    <p name="c"><list type="math" copy="$l"><line equation="y=x"/> <function>x</function></list></p>
    <p name="w"><list type="math">$l <line equation="y=x"/> <function>x</function></list></p>
    <p name="cr"><list type="math" copy="$l">$rLine $rFunction</list></p>
    <p name="wr"><list type="math">$l $rLine $rFunction</list></p>
    <p name="c2"><list type="math" copy="$l"><ion symbol="Na" charge="1"/></list></p>
    <p name="w2"><list type="math">$l <ion symbol="Na" charge="1"/></list></p>
    <p name="cr2"><list type="math" copy="$l">$rIon</list></p>
    <p name="wr2"><list type="math">$l $rIon</list></p>
expect:
    showsOf:
        - { name: c, shows: "1, 2, y = x, x" }
        - { name: w, shows: "1, 2, y = x, x" }
        - { name: cr, shows: "1, 2, y = x, x" }
        - { name: wr, shows: "1, 2, y = x, x" }
        - { name: c2, shows: "1, 2, \\operatorname{Na}^{+}" }
        - { name: w2, shows: "1, 2, \\operatorname{Na}^{+}" }
        - { name: cr2, shows: "1, 2, \\operatorname{Na}^{+}" }
        - { name: wr2, shows: "1, 2, \\operatorname{Na}^{+}" }
```

```yaml case
name: a value, an interval, a matrix, a sequence or a group in a copy of a list of numbers is an entry after the source's, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="number">1 2</list><math name="rMath">3</math><number name="rNumber">4</number><integer name="rInteger">5</integer><text name="rText">6</text><boolean name="rBoolean">true</boolean><interval name="rInterval">(7,8)</interval><angle name="rAngle">7</angle><matrix name="rMatrix"><row>1 2</row></matrix><sequence name="rSequence" from="9" length="1"/><group name="rGroup"><math>10</math></group><mathInput name="rMathInput" prefill="11"/><textInput name="rTextInput" prefill="12"/><booleanInput name="rBooleanInput"/><choiceInput name="rChoiceInput"><choice>3</choice></choiceInput></setup>
    <p name="c"><list type="number" copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <angle>7</angle> <matrix><row>1 2</row></matrix> <sequence from="9" length="1"/> <group><math>10</math></group></list></p>
    <p name="w"><list type="number">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <angle>7</angle> <matrix><row>1 2</row></matrix> <sequence from="9" length="1"/> <group><math>10</math></group></list></p>
    <p name="cr"><list type="number" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rInterval $rAngle $rMatrix $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
    <p name="wr"><list type="number">$l $rMath $rNumber $rInteger $rText $rBoolean $rInterval $rAngle $rMatrix $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
expect:
    showsOf:
        - { name: c, shows: "1, 2, 3, 4, 5, 6, ＿, NaN, 7, NaN, 9, 10 ⟦⟧" }
        - { name: w, shows: "1, 2, 3, 4, 5, 6, ＿, NaN, 7, NaN, 9, 10 ⟦⟧" }
        - { name: cr, shows: "1, 2, 3, 4, 5, 6, ＿, NaN, 7, NaN, 9, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "1, 2, 3, 4, 5, 6, ＿, NaN, 7, NaN, 9, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
```

```yaml case
name: a point or a vector in a copy of a list of numbers is an error, with a blank there, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="number">1 2</list><point name="rPoint">(3,4)</point><vector name="rVector">(5,6)</vector></setup>
    <p name="c"><list type="number" copy="$l"><point>(3,4)</point> <vector>(5,6)</vector></list></p>
    <p name="w"><list type="number">$l <point>(3,4)</point> <vector>(5,6)</vector></list></p>
    <p name="cr"><list type="number" copy="$l">$rPoint $rVector</list></p>
    <p name="wr"><list type="number">$l $rPoint $rVector</list></p>
expect:
    showsOf:
        - { name: c, shows: "1, 2, ＿, ＿ ⟦⟧ ⟦⟧" }
        - { name: w, shows: "1, 2, ＿, ＿ ⟦⟧ ⟦⟧" }
        - { name: cr, shows: "1, 2, ＿, ＿ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "1, 2, ＿, ＿ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<point>(3,4)</point>' }
        - { level: error, marks: '<vector>(5,6)</vector>' }
        - { level: error, marks: '<point>(3,4)</point>' }
        - { level: error, marks: '<vector>(5,6)</vector>' }
        - { level: error, marks: '$rPoint' }
        - { level: error, marks: '$rVector' }
        - { level: error, marks: '$rPoint' }
        - { level: error, marks: '$rVector' }
expectedFailures:
    js:
        ref: "#3311, #2804, #3210"
        reason: "no error, and no error box; each is NaN, not a blank, with no warning"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<point>(3,4)</point>"'
            - 'no error at "<vector>(5,6)</vector>"'
            - 'no error at "$rPoint"'
            - 'no error at "$rVector"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<point>(3,4)</point>"'
            - 'no error at "<vector>(5,6)</vector>"'
            - 'no error at "$rPoint"'
            - 'no error at "$rVector"'
            - 'unexpected warning doenet-w0203 at "<point>(3,4)</point>"'
            - 'unexpected warning doenet-w0203 at "<vector>(5,6)</vector>"'
            - 'unexpected warning doenet-w0203 at "$rPoint"'
            - 'unexpected warning doenet-w0203 at "$rVector"'
```

```yaml case
name: a value, an interval, a matrix, a label, a sequence or a group in a copy of a list of texts is its text after the source's, written there or by reference, as beside a reference to it in a list
# the math and text inputs are fixed, so no entry can come to hold a comma (#3949)
doenetML: |
    <setup><list name="l" type="text">a b</list><math name="rMath">3</math><number name="rNumber">4</number><integer name="rInteger">5</integer><text name="rText">6</text><boolean name="rBoolean">true</boolean><point name="rPoint">(3,4)</point><interval name="rInterval">(7,8)</interval><angle name="rAngle">7</angle><matrix name="rMatrix"><row>1 2</row></matrix><label name="rLabel">L</label><sequence name="rSequence" from="9" length="1"/><group name="rGroup"><math>10</math></group><mathInput name="rMathInput" fixed prefill="11"/><textInput name="rTextInput" fixed prefill="12"/><booleanInput name="rBooleanInput"/><choiceInput name="rChoiceInput"><choice>3</choice></choiceInput></setup>
    <p name="c"><list type="text" copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix> <label>L</label> <sequence from="9" length="1"/> <group><math>10</math></group></list></p>
    <p name="w"><list type="text">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix> <label>L</label> <sequence from="9" length="1"/> <group><math>10</math></group></list></p>
    <p name="cr"><list type="text" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
    <p name="wr"><list type="text">$l $rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
expect:
    showsOf:
        - { name: c, shows: "a, b, 3, 4, 5, 6, true, (7, 8), [[1, 2]], L, 9, 10" }
        - { name: w, shows: "a, b, 3, 4, 5, 6, true, (7, 8), [[1, 2]], L, 9, 10" }
        - { name: cr, shows: "a, b, 3, 4, 5, 6, true, (3, 4), (7, 8), 7, [[1, 2]], L, 9, 10, 11, 12, false, ＿" }
        - { name: wr, shows: "a, b, 3, 4, 5, 6, true, (3, 4), (7, 8), 7, [[1, 2]], L, 9, 10, 11, 12, false, ＿" }
    diagnostics:
        - { level: info, marks: '<list type="text" copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix> <label>L</label> <sequence from="9" length="1"/> <group><math>10</math></group></list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text" copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix> <label>L</label> <sequence from="9" length="1"/> <group><math>10</math></group></list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix> <label>L</label> <sequence from="9" length="1"/> <group><math>10</math></group></list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix> <label>L</label> <sequence from="9" length="1"/> <group><math>10</math></group></list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text">$l $rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text">$l $rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text">$l $rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list>', code: doenet-i0065 }
expectedFailures:
    cells:
        ref: "#4653"
        reason: "an info at the list for an entry holding a comma is missing"
        fails:
            - 'after the load: no info at "<list type=\"text\" copy=\"$l\"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix> <label>L</label> <sequence from=\"9\" length=\"1\"/> <group><math>10</math></group></list>"'
            - 'after the load: no info at "<list type=\"text\">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix> <label>L</label> <sequence from=\"9\" length=\"1\"/> <group><math>10</math></group></list>"'
            - 'after the load: no info at "<list type=\"text\" copy=\"$l\">$rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list>"'
            - 'after the load: no info at "<list type=\"text\">$l $rMath $rNumber $rInteger $rText $rBoolean $rPoint $rInterval $rAngle $rMatrix $rLabel $rSequence $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list>"'
```

```yaml case
name: an m or an ion in a copy of a list of texts is its text after the source's, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="text">a b</list><m name="rM">8</m><ion name="rIon" symbol="Na" charge="1"/></setup>
    <p name="c"><list type="text" copy="$l"><m>8</m></list></p>
    <p name="w"><list type="text">$l <m>8</m></list></p>
    <p name="cr"><list type="text" copy="$l">$rM</list></p>
    <p name="wr"><list type="text">$l $rM</list></p>
    <p name="c2"><list type="text" copy="$l"><ion symbol="Na" charge="1"/></list></p>
    <p name="w2"><list type="text">$l <ion symbol="Na" charge="1"/></list></p>
    <p name="cr2"><list type="text" copy="$l">$rIon</list></p>
    <p name="wr2"><list type="text">$l $rIon</list></p>
expect:
    showsOf:
        - { name: c, shows: "a, b, 8" }
        - { name: w, shows: "a, b, 8" }
        - { name: cr, shows: "a, b, 8" }
        - { name: wr, shows: "a, b, 8" }
        - { name: c2, shows: "a, b, Sodium" }
        - { name: w2, shows: "a, b, Sodium" }
        - { name: cr2, shows: "a, b, Sodium" }
        - { name: wr2, shows: "a, b, Sodium" }
expectedFailures:
    cells:
        ref: "#4970"
        reason: "an m written there is still refused, so the list is an error"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"text\" copy=\"$l\"><m>8</m></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"text\">$l <m>8</m></list>"'
```

```yaml case
name: a point, a vector or an angle written in a copy of a list of texts is its text after the source's, a vector by reference too, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="text">a b</list><vector name="rVector">(5,6)</vector></setup>
    <p name="c"><list type="text" copy="$l"><point>(3,4)</point> <vector>(5,6)</vector></list></p>
    <p name="w"><list type="text">$l <point>(3,4)</point> <vector>(5,6)</vector></list></p>
    <p name="a"><list type="text" copy="$l"><angle>7</angle></list>|<list type="text">$l <angle>7</angle></list></p>
    <p name="cr"><list type="text" copy="$l">$rVector</list></p>
    <p name="wr"><list type="text">$l $rVector</list></p>
expect:
    showsOf:
        - { name: c, shows: "a, b, (3, 4), (5, 6)" }
        - { name: w, shows: "a, b, (3, 4), (5, 6)" }
        - { name: a, shows: "a, b, 7|a, b, 7" }
        - { name: cr, shows: "a, b, (5, 6)" }
        - { name: wr, shows: "a, b, (5, 6)" }
    diagnostics:
        - { level: info, marks: '<list type="text" copy="$l"><point>(3,4)</point> <vector>(5,6)</vector></list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text" copy="$l"><point>(3,4)</point> <vector>(5,6)</vector></list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text">$l <point>(3,4)</point> <vector>(5,6)</vector></list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text">$l <point>(3,4)</point> <vector>(5,6)</vector></list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text" copy="$l">$rVector</list>', code: doenet-i0065 }
        - { level: info, marks: '<list type="text">$l $rVector</list>', code: doenet-i0065 }
expectedFailures:
    cells:
        ref: "#4653"
        reason: "an info at the list for an entry holding a comma is missing"
        fails:
            - 'after the load: no info at "<list type=\"text\" copy=\"$l\"><point>(3,4)</point> <vector>(5,6)</vector></list>"'
            - 'after the load: no info at "<list type=\"text\">$l <point>(3,4)</point> <vector>(5,6)</vector></list>"'
            - 'after the load: no info at "<list type=\"text\" copy=\"$l\">$rVector</list>"'
            - 'after the load: no info at "<list type=\"text\">$l $rVector</list>"'
    js:
        ref: "#3254, #4977"
        reason: "an angle written there is an error at the list, and a point or a vector is an empty entry with a warning"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: a shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'after the load: no info at "<list type=\"text\" copy=\"$l\"><point>(3,4)</point> <vector>(5,6)</vector></list>"'
            - 'after the load: no info at "<list type=\"text\">$l <point>(3,4)</point> <vector>(5,6)</vector></list>"'
            - 'after the load: no info at "<list type=\"text\" copy=\"$l\">$rVector</list>"'
            - 'after the load: no info at "<list type=\"text\">$l $rVector</list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"text\" copy=\"$l\"><angle>7</angle></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"text\">$l <angle>7</angle></list>"'
            - 'after the load: unexpected warning doenet-w0107 at "<point>(3,4)</point>"'
            - 'after the load: unexpected warning doenet-w0107 at "<vector>(5,6)</vector>"'
            - 'after the load: unexpected warning doenet-w0107 at "$rVector"'
```

```yaml case
name: a value that is no boolean, a point, a vector, a line, an m, an ion or a group in a copy of a list of booleans is false with an error, written there or by reference, as beside a reference to it in a list, and so is a sequence written there
doenetML: |
    <setup><list name="l" type="boolean">true true</list><math name="rMath">3</math><number name="rNumber">4</number><integer name="rInteger">5</integer><text name="rText">6</text><boolean name="rBoolean">true</boolean><point name="rPoint">(3,4)</point><vector name="rVector">(5,6)</vector><line name="rLine" equation="y=x"/><m name="rM">8</m><ion name="rIon" symbol="Na" charge="1"/><group name="rGroup"><math>10</math></group><mathInput name="rMathInput" fixed prefill="11"/><textInput name="rTextInput" fixed prefill="12"/><booleanInput name="rBooleanInput"/><choiceInput name="rChoiceInput"><choice>3</choice></choiceInput></setup>
    <p name="c"><list type="boolean" copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <line equation="y=x"/> <m>8</m> <ion symbol="Na" charge="1"/> <group><math>10</math></group> <sequence from="9" length="1"/></list></p>
    <p name="w"><list type="boolean">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <line equation="y=x"/> <m>8</m> <ion symbol="Na" charge="1"/> <group><math>10</math></group> <sequence from="9" length="1"/></list></p>
    <p name="cr"><list type="boolean" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rPoint $rVector $rLine $rM $rIon $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
    <p name="wr"><list type="boolean">$l $rMath $rNumber $rInteger $rText $rBoolean $rPoint $rVector $rLine $rM $rIon $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
expect:
    showsOf:
        - { name: c, shows: "true, true, false, false, false, false, true, false, false, false, false, false, false, false ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: w, shows: "true, true, false, false, false, false, true, false, false, false, false, false, false, false ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: cr, shows: "true, true, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "true, true, false, false, false, false, true, false, false, false, false, false, false, false, false, false, false ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<math>3</math>' }
        - { level: error, marks: '<number>4</number>' }
        - { level: error, marks: '<integer>5</integer>' }
        - { level: error, marks: '<text>6</text>' }
        - { level: error, marks: '<point>(3,4)</point>' }
        - { level: error, marks: '<vector>(5,6)</vector>' }
        - { level: error, marks: '<line equation="y=x"/>' }
        - { level: error, marks: '<m>8</m>' }
        - { level: error, marks: '<ion symbol="Na" charge="1"/>' }
        - { level: error, marks: '<math>10</math>' }
        - { level: error, marks: '<sequence from="9" length="1"/>' }
        - { level: error, marks: '<math>3</math>' }
        - { level: error, marks: '<number>4</number>' }
        - { level: error, marks: '<integer>5</integer>' }
        - { level: error, marks: '<text>6</text>' }
        - { level: error, marks: '<point>(3,4)</point>' }
        - { level: error, marks: '<vector>(5,6)</vector>' }
        - { level: error, marks: '<line equation="y=x"/>' }
        - { level: error, marks: '<m>8</m>' }
        - { level: error, marks: '<ion symbol="Na" charge="1"/>' }
        - { level: error, marks: '<math>10</math>' }
        - { level: error, marks: '<sequence from="9" length="1"/>' }
        - { level: error, marks: '$rMath' }
        - { level: error, marks: '$rNumber' }
        - { level: error, marks: '$rInteger' }
        - { level: error, marks: '$rText' }
        - { level: error, marks: '$rPoint' }
        - { level: error, marks: '$rVector' }
        - { level: error, marks: '$rLine' }
        - { level: error, marks: '$rM' }
        - { level: error, marks: '$rIon' }
        - { level: error, marks: '$rGroup' }
        - { level: error, marks: '$rMathInput' }
        - { level: error, marks: '$rTextInput' }
        - { level: error, marks: '$rChoiceInput' }
        - { level: error, marks: '$rMath' }
        - { level: error, marks: '$rNumber' }
        - { level: error, marks: '$rInteger' }
        - { level: error, marks: '$rText' }
        - { level: error, marks: '$rPoint' }
        - { level: error, marks: '$rVector' }
        - { level: error, marks: '$rLine' }
        - { level: error, marks: '$rM' }
        - { level: error, marks: '$rIon' }
        - { level: error, marks: '$rGroup' }
        - { level: error, marks: '$rMathInput' }
        - { level: error, marks: '$rTextInput' }
        - { level: error, marks: '$rChoiceInput' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<math>3</math>"'
            - 'no error at "<number>4</number>"'
            - 'no error at "<integer>5</integer>"'
            - 'no error at "<text>6</text>"'
            - 'no error at "<point>(3,4)</point>"'
            - 'no error at "<vector>(5,6)</vector>"'
            - 'no error at "<line equation=\"y=x\"/>"'
            - 'no error at "<m>8</m>"'
            - 'no error at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'no error at "<math>10</math>"'
            - 'no error at "<sequence from=\"9\" length=\"1\"/>"'
            - 'no error at "$rMath"'
            - 'no error at "$rNumber"'
            - 'no error at "$rInteger"'
            - 'no error at "$rText"'
            - 'no error at "$rPoint"'
            - 'no error at "$rVector"'
            - 'no error at "$rLine"'
            - 'no error at "$rM"'
            - 'no error at "$rIon"'
            - 'no error at "$rGroup"'
            - 'no error at "$rMathInput"'
            - 'no error at "$rTextInput"'
            - 'no error at "$rChoiceInput"'
            - 'unexpected warning doenet-w0203 at "<math>3</math>"'
            - 'unexpected warning doenet-w0203 at "<number>4</number>"'
            - 'unexpected warning doenet-w0203 at "<integer>5</integer>"'
            - 'unexpected warning doenet-w0203 at "<text>6</text>"'
            - 'unexpected warning doenet-w0203 at "<point>(3,4)</point>"'
            - 'unexpected warning doenet-w0203 at "<vector>(5,6)</vector>"'
            - 'unexpected warning doenet-w0203 at "<line equation=\"y=x\"/>"'
            - 'unexpected warning doenet-w0203 at "<m>8</m>"'
            - 'unexpected warning doenet-w0203 at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "<math>10</math>"'
            - 'unexpected warning doenet-w0203 at "<sequence from=\"9\" length=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "$rMath"'
            - 'unexpected warning doenet-w0203 at "$rNumber"'
            - 'unexpected warning doenet-w0203 at "$rInteger"'
            - 'unexpected warning doenet-w0203 at "$rText"'
            - 'unexpected warning doenet-w0203 at "$rPoint"'
            - 'unexpected warning doenet-w0203 at "$rVector"'
            - 'unexpected warning doenet-w0203 at "$rLine"'
            - 'unexpected warning doenet-w0203 at "$rM"'
            - 'unexpected warning doenet-w0203 at "$rIon"'
            - 'unexpected warning doenet-w0203 at "$rGroup"'
            - 'unexpected warning doenet-w0203 at "$rMathInput"'
            - 'unexpected warning doenet-w0203 at "$rTextInput"'
            - 'unexpected warning doenet-w0203 at "$rChoiceInput"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<math>3</math>"'
            - 'no error at "<number>4</number>"'
            - 'no error at "<integer>5</integer>"'
            - 'no error at "<text>6</text>"'
            - 'no error at "<point>(3,4)</point>"'
            - 'no error at "<vector>(5,6)</vector>"'
            - 'no error at "<line equation=\"y=x\"/>"'
            - 'no error at "<m>8</m>"'
            - 'no error at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'no error at "<math>10</math>"'
            - 'no error at "<sequence from=\"9\" length=\"1\"/>"'
            - 'no error at "$rMath"'
            - 'no error at "$rNumber"'
            - 'no error at "$rInteger"'
            - 'no error at "$rText"'
            - 'no error at "$rPoint"'
            - 'no error at "$rVector"'
            - 'no error at "$rLine"'
            - 'no error at "$rM"'
            - 'no error at "$rIon"'
            - 'no error at "$rGroup"'
            - 'no error at "$rMathInput"'
            - 'no error at "$rTextInput"'
            - 'no error at "$rChoiceInput"'
            - 'unexpected warning doenet-w0203 at "<math>3</math>"'
            - 'unexpected warning doenet-w0203 at "<number>4</number>"'
            - 'unexpected warning doenet-w0203 at "<integer>5</integer>"'
            - 'unexpected warning doenet-w0203 at "<text>6</text>"'
            - 'unexpected warning doenet-w0203 at "<point>(3,4)</point>"'
            - 'unexpected warning doenet-w0203 at "<vector>(5,6)</vector>"'
            - 'unexpected warning doenet-w0203 at "<line equation=\"y=x\"/>"'
            - 'unexpected warning doenet-w0203 at "<m>8</m>"'
            - 'unexpected warning doenet-w0203 at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "<math>10</math>"'
            - 'unexpected warning doenet-w0203 at "<sequence from=\"9\" length=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "$rMath"'
            - 'unexpected warning doenet-w0203 at "$rNumber"'
            - 'unexpected warning doenet-w0203 at "$rInteger"'
            - 'unexpected warning doenet-w0203 at "$rText"'
            - 'unexpected warning doenet-w0203 at "$rPoint"'
            - 'unexpected warning doenet-w0203 at "$rVector"'
            - 'unexpected warning doenet-w0203 at "$rLine"'
            - 'unexpected warning doenet-w0203 at "$rM"'
            - 'unexpected warning doenet-w0203 at "$rIon"'
            - 'unexpected warning doenet-w0203 at "$rGroup"'
            - 'unexpected warning doenet-w0203 at "$rMathInput"'
            - 'unexpected warning doenet-w0203 at "$rTextInput"'
            - 'unexpected warning doenet-w0203 at "$rChoiceInput"'
```

```yaml case
name: a function or a label in a copy of a list of booleans is false with an error, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="boolean">true true</list><function name="rFunction">x</function><label name="rLabel">L</label></setup>
    <p name="c"><list type="boolean" copy="$l"><function>x</function> <label>L</label></list></p>
    <p name="w"><list type="boolean">$l <function>x</function> <label>L</label></list></p>
    <p name="cr"><list type="boolean" copy="$l">$rFunction $rLabel</list></p>
    <p name="wr"><list type="boolean">$l $rFunction $rLabel</list></p>
expect:
    showsOf:
        - { name: c, shows: "true, true, false, false ⟦⟧ ⟦⟧" }
        - { name: w, shows: "true, true, false, false ⟦⟧ ⟦⟧" }
        - { name: cr, shows: "true, true, false, false ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "true, true, false, false ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<function>x</function>' }
        - { level: error, marks: '<label>L</label>' }
        - { level: error, marks: '<function>x</function>' }
        - { level: error, marks: '<label>L</label>' }
        - { level: error, marks: '$rFunction' }
        - { level: error, marks: '$rLabel' }
        - { level: error, marks: '$rFunction' }
        - { level: error, marks: '$rLabel' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<function>x</function>"'
            - 'no error at "<label>L</label>"'
            - 'no error at "$rFunction"'
            - 'no error at "$rLabel"'
            - 'unexpected warning doenet-w0203 at "<function>x</function>"'
            - 'unexpected warning doenet-w0203 at "<label>L</label>"'
            - 'unexpected warning doenet-w0203 at "$rFunction"'
            - 'unexpected warning doenet-w0203 at "$rLabel"'
    cells:
        ref: "#3311, #4970"
        reason: "a warning, with no error box; a label written there is still refused, so the list is an error"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<function>x</function>"'
            - 'no error at "<label>L</label>"'
            - 'no error at "$rFunction"'
            - 'no error at "$rLabel"'
            - 'unexpected error doenet-e0076 at "<list type=\"boolean\" copy=\"$l\"><function>x</function> <label>L</label></list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"boolean\">$l <function>x</function> <label>L</label></list>"'
            - 'unexpected warning doenet-w0203 at "$rFunction"'
            - 'unexpected warning doenet-w0203 at "$rLabel"'
```

```yaml case
name: an angle, an interval or a matrix in a copy of a list of booleans is false with an error, and so is a sequence by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="boolean">true true</list><angle name="rAngle">7</angle><interval name="rInterval">(7,8)</interval><matrix name="rMatrix"><row>1 2</row></matrix><sequence name="rSequence" from="9" length="1"/></setup>
    <p name="c"><list type="boolean" copy="$l"><angle>7</angle> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix></list></p>
    <p name="w"><list type="boolean">$l <angle>7</angle> <interval>(7,8)</interval> <matrix><row>1 2</row></matrix></list></p>
    <p name="cr"><list type="boolean" copy="$l">$rAngle $rInterval $rMatrix $rSequence</list></p>
    <p name="wr"><list type="boolean">$l $rAngle $rInterval $rMatrix $rSequence</list></p>
expect:
    showsOf:
        - { name: c, shows: "true, true, false, false, false ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: w, shows: "true, true, false, false, false ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: cr, shows: "true, true, false, false, false, false ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "true, true, false, false, false, false ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<angle>7</angle>' }
        - { level: error, marks: '<interval>(7,8)</interval>' }
        - { level: error, marks: '<matrix><row>1 2</row></matrix>' }
        - { level: error, marks: '<angle>7</angle>' }
        - { level: error, marks: '<interval>(7,8)</interval>' }
        - { level: error, marks: '<matrix><row>1 2</row></matrix>' }
        - { level: error, marks: '$rAngle' }
        - { level: error, marks: '$rInterval' }
        - { level: error, marks: '$rMatrix' }
        - { level: error, marks: '$rSequence' }
        - { level: error, marks: '$rAngle' }
        - { level: error, marks: '$rInterval' }
        - { level: error, marks: '$rMatrix' }
        - { level: error, marks: '$rSequence' }
expectedFailures:
    js:
        ref: "#3311, #4978, #4509"
        reason: "a warning at the sequence only, with no error box; an angle is true, and a sequence by reference is one blank"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<angle>7</angle>"'
            - 'no error at "<interval>(7,8)</interval>"'
            - 'no error at "<matrix><row>1 2</row></matrix>"'
            - 'no error at "$rAngle"'
            - 'no error at "$rInterval"'
            - 'no error at "$rMatrix"'
            - 'no error at "$rSequence"'
            - 'unexpected warning doenet-w0203 at "$rSequence"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<angle>7</angle>"'
            - 'no error at "<interval>(7,8)</interval>"'
            - 'no error at "<matrix><row>1 2</row></matrix>"'
            - 'no error at "$rAngle"'
            - 'no error at "$rInterval"'
            - 'no error at "$rMatrix"'
            - 'no error at "$rSequence"'
            - 'unexpected warning doenet-w0203 at "<angle>7</angle>"'
            - 'unexpected warning doenet-w0203 at "<interval>(7,8)</interval>"'
            - 'unexpected warning doenet-w0203 at "<matrix><row>1 2</row></matrix>"'
            - 'unexpected warning doenet-w0203 at "$rAngle"'
            - 'unexpected warning doenet-w0203 at "$rInterval"'
            - 'unexpected warning doenet-w0203 at "$rMatrix"'
            - 'unexpected warning doenet-w0203 at "$rSequence"'
```

```yaml case
name: a point or a vector in a copy of a list of points is an entry after the source's, written there or by reference, as beside a reference to it in a list
principle: LISTS-2.10
doenetML: |
    <setup><list name="l" type="point">(1,2) (5,6)</list><point name="rPoint">(3,4)</point><vector name="rVector">(5,6)</vector></setup>
    <p name="c"><list type="point" copy="$l"><point>(3,4)</point> <vector>(5,6)</vector></list></p>
    <p name="w"><list type="point">$l <point>(3,4)</point> <vector>(5,6)</vector></list></p>
    <p name="cr"><list type="point" copy="$l">$rPoint $rVector</list></p>
    <p name="wr"><list type="point">$l $rPoint $rVector</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), (3, 4), (5, 6)" }
        - { name: w, shows: "(1, 2), (5, 6), (3, 4), (5, 6)" }
        - { name: cr, shows: "(1, 2), (5, 6), (3, 4), (5, 6)" }
        - { name: wr, shows: "(1, 2), (5, 6), (3, 4), (5, 6)" }
```

```yaml case
name: a value, an angle or a group in a copy of a list of points is an entry after the source's, written there or by reference, as beside a reference to it in a list
# the math and text inputs are fixed, so no entry can come to hold what is no coordinates (#3949)
doenetML: |
    <setup><list name="l" type="point">(1,2) (5,6)</list><math name="rMath">3</math><number name="rNumber">4</number><integer name="rInteger">5</integer><text name="rText">6</text><boolean name="rBoolean">true</boolean><angle name="rAngle">7</angle><group name="rGroup"><math>10</math></group><mathInput name="rMathInput" fixed prefill="11"/><textInput name="rTextInput" fixed prefill="12"/><booleanInput name="rBooleanInput"/><choiceInput name="rChoiceInput"><choice>3</choice></choiceInput></setup>
    <p name="c"><list type="point" copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <angle>7</angle> <group><math>10</math></group></list></p>
    <p name="w"><list type="point">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <angle>7</angle> <group><math>10</math></group></list></p>
    <p name="cr"><list type="point" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rAngle $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
    <p name="wr"><list type="point">$l $rMath $rNumber $rInteger $rText $rBoolean $rAngle $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, 7, 10 ⟦⟧" }
        - { name: w, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, 7, 10 ⟦⟧" }
        - { name: cr, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, 7, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, 7, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
    cells:
        ref: "#3311, #4971"
        reason: "no error, and no error box; a value that is no pair makes the whole list an arity error"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected error cells-arity-mismatch at "<list type=\"point\" copy=\"$l\"><math>3</math> <number>4</number> <integer>5</integer>'
            - 'unexpected error cells-arity-mismatch at "<list type=\"point\">$l <math>3</math> <number>4</number> <integer>5</integer> <text'
            - 'unexpected error cells-arity-mismatch at "<list type=\"point\" copy=\"$l\">$rMath $rNumber $rInteger $rText $rBoolean $rAngle'
            - 'unexpected error cells-arity-mismatch at "<list type=\"point\">$l $rMath $rNumber $rInteger $rText $rBoolean $rAngle $rGroup'
```

```yaml case
name: an interval in a copy of a list of points is an error, with a blank there, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="point">(1,2) (5,6)</list><interval name="rInterval">(7,8)</interval></setup>
    <p name="c"><list type="point" copy="$l"><interval>(7,8)</interval></list></p>
    <p name="w"><list type="point">$l <interval>(7,8)</interval></list></p>
    <p name="cr"><list type="point" copy="$l">$rInterval</list></p>
    <p name="wr"><list type="point">$l $rInterval</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), ＿ ⟦⟧" }
        - { name: w, shows: "(1, 2), (5, 6), ＿ ⟦⟧" }
        - { name: cr, shows: "(1, 2), (5, 6), ＿ ⟦⟧" }
        - { name: wr, shows: "(1, 2), (5, 6), ＿ ⟦⟧" }
    diagnostics:
        - { level: error, marks: "<interval>(7,8)</interval>" }
        - { level: error, marks: "<interval>(7,8)</interval>" }
        - { level: error, marks: $rInterval }
        - { level: error, marks: $rInterval }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning at the whole list, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<interval>(7,8)</interval>"'
            - 'no error at "$rInterval"'
            - 'unexpected warning doenet-i0053 at "<list type=\"point\" copy=\"$l\"><interval>(7,8)</interval></list>"'
            - 'unexpected warning doenet-i0053 at "<list type=\"point\">$l <interval>(7,8)</interval></list>"'
            - 'unexpected warning doenet-i0053 at "<list type=\"point\" copy=\"$l\">$rInterval</list>"'
            - 'unexpected warning doenet-i0053 at "<list type=\"point\">$l $rInterval</list>"'
    cells:
        ref: "#3311, #4971"
        reason: "an interval has no diagnostic there"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<interval>(7,8)</interval>"'
            - 'no error at "$rInterval"'
```

```yaml case
name: a line, an m or an ion in a copy of a list of points is an error, with a blank there, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="point">(1,2) (5,6)</list><line name="rLine" equation="y=x"/><m name="rM">8</m><ion name="rIon" symbol="Na" charge="1"/></setup>
    <p name="c"><list type="point" copy="$l"><line equation="y=x"/> <m>8</m> <ion symbol="Na" charge="1"/></list></p>
    <p name="w"><list type="point">$l <line equation="y=x"/> <m>8</m> <ion symbol="Na" charge="1"/></list></p>
    <p name="cr"><list type="point" copy="$l">$rLine $rM $rIon</list></p>
    <p name="wr"><list type="point">$l $rLine $rM $rIon</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: w, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: cr, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<line equation="y=x"/>' }
        - { level: error, marks: '<m>8</m>' }
        - { level: error, marks: '<ion symbol="Na" charge="1"/>' }
        - { level: error, marks: '<line equation="y=x"/>' }
        - { level: error, marks: '<m>8</m>' }
        - { level: error, marks: '<ion symbol="Na" charge="1"/>' }
        - { level: error, marks: '$rLine' }
        - { level: error, marks: '$rM' }
        - { level: error, marks: '$rIon' }
        - { level: error, marks: '$rLine' }
        - { level: error, marks: '$rM' }
        - { level: error, marks: '$rIon' }
expectedFailures:
    js:
        ref: "#3311, #3263"
        reason: "no error, and no error box; a line, an m or an ion is an error at the list"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<line equation=\"y=x\"/>"'
            - 'no error at "<m>8</m>"'
            - 'no error at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'no error at "$rLine"'
            - 'no error at "$rM"'
            - 'no error at "$rIon"'
            - 'unexpected error doenet-e0076 at "<list type=\"point\" copy=\"$l\"><line equation=\"y=x\"/> <m>8</m> <ion symbol=\"Na\" charge=\"1\"/></list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"point\">$l <line equation=\"y=x\"/> <m>8</m> <ion symbol=\"Na\" charge=\"1\"/></list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"point\" copy=\"$l\">$rLine $rM $rIon</list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"point\">$l $rLine $rM $rIon</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<line equation=\"y=x\"/>"'
            - 'no error at "<m>8</m>"'
            - 'no error at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'no error at "$rLine"'
            - 'no error at "$rM"'
            - 'no error at "$rIon"'
            - 'unexpected warning doenet-w0203 at "<line equation=\"y=x\"/>"'
            - 'unexpected warning doenet-w0203 at "<m>8</m>"'
            - 'unexpected warning doenet-w0203 at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "$rLine"'
            - 'unexpected warning doenet-w0203 at "$rM"'
            - 'unexpected warning doenet-w0203 at "$rIon"'
```

```yaml case
name: a point or a vector in a copy of a list of vectors is an entry after the source's, written there or by reference, as beside a reference to it in a list
principle: LISTS-2.10
doenetML: |
    <setup><list name="l" type="vector">(1,2) (5,6)</list><point name="rPoint">(3,4)</point><vector name="rVector">(5,6)</vector></setup>
    <p name="c"><list type="vector" copy="$l"><point>(3,4)</point> <vector>(5,6)</vector></list></p>
    <p name="w"><list type="vector">$l <point>(3,4)</point> <vector>(5,6)</vector></list></p>
    <p name="cr"><list type="vector" copy="$l">$rPoint $rVector</list></p>
    <p name="wr"><list type="vector">$l $rPoint $rVector</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), (3, 4), (5, 6)" }
        - { name: w, shows: "(1, 2), (5, 6), (3, 4), (5, 6)" }
        - { name: cr, shows: "(1, 2), (5, 6), (3, 4), (5, 6)" }
        - { name: wr, shows: "(1, 2), (5, 6), (3, 4), (5, 6)" }
```

```yaml case
name: a value, an angle or a group in a copy of a list of vectors is an entry after the source's, written there or by reference, as beside a reference to it in a list
# the math and text inputs are fixed, so no entry can come to hold what is no coordinates (#3949)
doenetML: |
    <setup><list name="l" type="vector">(1,2) (5,6)</list><math name="rMath">3</math><number name="rNumber">4</number><integer name="rInteger">5</integer><text name="rText">6</text><boolean name="rBoolean">true</boolean><angle name="rAngle">7</angle><group name="rGroup"><math>10</math></group><mathInput name="rMathInput" fixed prefill="11"/><textInput name="rTextInput" fixed prefill="12"/><booleanInput name="rBooleanInput"/><choiceInput name="rChoiceInput"><choice>3</choice></choiceInput></setup>
    <p name="c"><list type="vector" copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <angle>7</angle> <group><math>10</math></group></list></p>
    <p name="w"><list type="vector">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <angle>7</angle> <group><math>10</math></group></list></p>
    <p name="cr"><list type="vector" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rAngle $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
    <p name="wr"><list type="vector">$l $rMath $rNumber $rInteger $rText $rBoolean $rAngle $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, 7, 10 ⟦⟧" }
        - { name: w, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, 7, 10 ⟦⟧" }
        - { name: cr, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, 7, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, 7, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
    cells:
        ref: "#3311, #4971"
        reason: "no error, and no error box; a value that is no pair makes the whole list an arity error"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected error cells-arity-mismatch at "<list type=\"vector\" copy=\"$l\"><math>3</math> <number>4</number> <integer>5</integer>'
            - 'unexpected error cells-arity-mismatch at "<list type=\"vector\">$l <math>3</math> <number>4</number> <integer>5</integer> <text'
            - 'unexpected error cells-arity-mismatch at "<list type=\"vector\" copy=\"$l\">$rMath $rNumber $rInteger $rText $rBoolean $rAngle'
            - 'unexpected error cells-arity-mismatch at "<list type=\"vector\">$l $rMath $rNumber $rInteger $rText $rBoolean $rAngle $rGroup'
```

```yaml case
name: an interval in a copy of a list of vectors is an error, with a blank there, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="vector">(1,2) (5,6)</list><interval name="rInterval">(7,8)</interval></setup>
    <p name="c"><list type="vector" copy="$l"><interval>(7,8)</interval></list></p>
    <p name="w"><list type="vector">$l <interval>(7,8)</interval></list></p>
    <p name="cr"><list type="vector" copy="$l">$rInterval</list></p>
    <p name="wr"><list type="vector">$l $rInterval</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), ＿ ⟦⟧" }
        - { name: w, shows: "(1, 2), (5, 6), ＿ ⟦⟧" }
        - { name: cr, shows: "(1, 2), (5, 6), ＿ ⟦⟧" }
        - { name: wr, shows: "(1, 2), (5, 6), ＿ ⟦⟧" }
    diagnostics:
        - { level: error, marks: "<interval>(7,8)</interval>" }
        - { level: error, marks: "<interval>(7,8)</interval>" }
        - { level: error, marks: $rInterval }
        - { level: error, marks: $rInterval }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning at the whole list, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<interval>(7,8)</interval>"'
            - 'no error at "$rInterval"'
            - 'unexpected warning doenet-i0053 at "<list type=\"vector\" copy=\"$l\"><interval>(7,8)</interval></list>"'
            - 'unexpected warning doenet-i0053 at "<list type=\"vector\">$l <interval>(7,8)</interval></list>"'
            - 'unexpected warning doenet-i0053 at "<list type=\"vector\" copy=\"$l\">$rInterval</list>"'
            - 'unexpected warning doenet-i0053 at "<list type=\"vector\">$l $rInterval</list>"'
    cells:
        ref: "#3311, #4971"
        reason: "an interval has no diagnostic there"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<interval>(7,8)</interval>"'
            - 'no error at "$rInterval"'
```

```yaml case
name: a line, an m or an ion in a copy of a list of vectors is an error, with a blank there, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="vector">(1,2) (5,6)</list><line name="rLine" equation="y=x"/><m name="rM">8</m><ion name="rIon" symbol="Na" charge="1"/></setup>
    <p name="c"><list type="vector" copy="$l"><line equation="y=x"/> <m>8</m> <ion symbol="Na" charge="1"/></list></p>
    <p name="w"><list type="vector">$l <line equation="y=x"/> <m>8</m> <ion symbol="Na" charge="1"/></list></p>
    <p name="cr"><list type="vector" copy="$l">$rLine $rM $rIon</list></p>
    <p name="wr"><list type="vector">$l $rLine $rM $rIon</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: w, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: cr, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<line equation="y=x"/>' }
        - { level: error, marks: '<m>8</m>' }
        - { level: error, marks: '<ion symbol="Na" charge="1"/>' }
        - { level: error, marks: '<line equation="y=x"/>' }
        - { level: error, marks: '<m>8</m>' }
        - { level: error, marks: '<ion symbol="Na" charge="1"/>' }
        - { level: error, marks: '$rLine' }
        - { level: error, marks: '$rM' }
        - { level: error, marks: '$rIon' }
        - { level: error, marks: '$rLine' }
        - { level: error, marks: '$rM' }
        - { level: error, marks: '$rIon' }
expectedFailures:
    js:
        ref: "#3311, #3263"
        reason: "no error, and no error box; a line, an m or an ion is an error at the list"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<line equation=\"y=x\"/>"'
            - 'no error at "<m>8</m>"'
            - 'no error at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'no error at "$rLine"'
            - 'no error at "$rM"'
            - 'no error at "$rIon"'
            - 'unexpected error doenet-e0076 at "<list type=\"vector\" copy=\"$l\"><line equation=\"y=x\"/> <m>8</m> <ion symbol=\"Na\" charge=\"1\"/></list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"vector\">$l <line equation=\"y=x\"/> <m>8</m> <ion symbol=\"Na\" charge=\"1\"/></list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"vector\" copy=\"$l\">$rLine $rM $rIon</list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"vector\">$l $rLine $rM $rIon</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<line equation=\"y=x\"/>"'
            - 'no error at "<m>8</m>"'
            - 'no error at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'no error at "$rLine"'
            - 'no error at "$rM"'
            - 'no error at "$rIon"'
            - 'unexpected warning doenet-w0203 at "<line equation=\"y=x\"/>"'
            - 'unexpected warning doenet-w0203 at "<m>8</m>"'
            - 'unexpected warning doenet-w0203 at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "$rLine"'
            - 'unexpected warning doenet-w0203 at "$rM"'
            - 'unexpected warning doenet-w0203 at "$rIon"'
```

```yaml case
name: a value, a point, a vector, an interval, an angle or a group in a copy of a list of intervals is an entry after the source's, written there or by reference, as beside a reference to it in a list
# the math and text inputs are fixed, so no entry can come to hold what the list can't read (#3949)
doenetML: |
    <setup><list name="l" type="interval">(1,2) (5,6)</list><math name="rMath">3</math><number name="rNumber">4</number><integer name="rInteger">5</integer><text name="rText">6</text><boolean name="rBoolean">true</boolean><point name="rPoint">(3,4)</point><vector name="rVector">(5,6)</vector><interval name="rInterval">(7,8)</interval><angle name="rAngle">7</angle><group name="rGroup"><math>10</math></group><mathInput name="rMathInput" fixed prefill="11"/><textInput name="rTextInput" fixed prefill="12"/><booleanInput name="rBooleanInput"/><choiceInput name="rChoiceInput"><choice>3</choice></choiceInput></setup>
    <p name="c"><list type="interval" copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <interval>(7,8)</interval> <angle>7</angle> <group><math>10</math></group></list></p>
    <p name="w"><list type="interval">$l <math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <interval>(7,8)</interval> <angle>7</angle> <group><math>10</math></group></list></p>
    <p name="cr"><list type="interval" copy="$l">$rMath $rNumber $rInteger $rText $rBoolean $rPoint $rVector $rInterval $rAngle $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
    <p name="wr"><list type="interval">$l $rMath $rNumber $rInteger $rText $rBoolean $rPoint $rVector $rInterval $rAngle $rGroup $rMathInput $rTextInput $rBooleanInput $rChoiceInput</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 10 ⟦⟧" }
        - { name: w, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 10 ⟦⟧" }
        - { name: cr, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 10, 11, 12, ＿, ＿ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
```

```yaml case
name: a line, an m or an ion in a copy of a list of intervals is an error, with a blank there, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="interval">(1,2) (5,6)</list><line name="rLine" equation="y=x"/><m name="rM">8</m><ion name="rIon" symbol="Na" charge="1"/></setup>
    <p name="c"><list type="interval" copy="$l"><line equation="y=x"/> <m>8</m> <ion symbol="Na" charge="1"/></list></p>
    <p name="w"><list type="interval">$l <line equation="y=x"/> <m>8</m> <ion symbol="Na" charge="1"/></list></p>
    <p name="cr"><list type="interval" copy="$l">$rLine $rM $rIon</list></p>
    <p name="wr"><list type="interval">$l $rLine $rM $rIon</list></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: w, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: cr, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
        - { name: wr, shows: "(1, 2), (5, 6), ＿, ＿, ＿ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<line equation="y=x"/>' }
        - { level: error, marks: '<m>8</m>' }
        - { level: error, marks: '<ion symbol="Na" charge="1"/>' }
        - { level: error, marks: '<line equation="y=x"/>' }
        - { level: error, marks: '<m>8</m>' }
        - { level: error, marks: '<ion symbol="Na" charge="1"/>' }
        - { level: error, marks: '$rLine' }
        - { level: error, marks: '$rM' }
        - { level: error, marks: '$rIon' }
        - { level: error, marks: '$rLine' }
        - { level: error, marks: '$rM' }
        - { level: error, marks: '$rIon' }
expectedFailures:
    js:
        ref: "#3311, #3263"
        reason: "no error, and no error box; a line, an m or an ion is an error at the list"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<line equation=\"y=x\"/>"'
            - 'no error at "<m>8</m>"'
            - 'no error at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'no error at "$rLine"'
            - 'no error at "$rM"'
            - 'no error at "$rIon"'
            - 'unexpected error doenet-e0076 at "<list type=\"interval\" copy=\"$l\"><line equation=\"y=x\"/> <m>8</m> <ion symbol=\"Na\" charge=\"1\"/></list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"interval\">$l <line equation=\"y=x\"/> <m>8</m> <ion symbol=\"Na\" charge=\"1\"/></list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"interval\" copy=\"$l\">$rLine $rM $rIon</list>"'
            - 'unexpected error doenet-e0076 at "<list type=\"interval\">$l $rLine $rM $rIon</list>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: w shows'
            - 'after the load: cr shows'
            - 'after the load: wr shows'
            - 'no error at "<line equation=\"y=x\"/>"'
            - 'no error at "<m>8</m>"'
            - 'no error at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'no error at "$rLine"'
            - 'no error at "$rM"'
            - 'no error at "$rIon"'
            - 'unexpected warning doenet-w0203 at "<line equation=\"y=x\"/>"'
            - 'unexpected warning doenet-w0203 at "<m>8</m>"'
            - 'unexpected warning doenet-w0203 at "<ion symbol=\"Na\" charge=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "$rLine"'
            - 'unexpected warning doenet-w0203 at "$rM"'
            - 'unexpected warning doenet-w0203 at "$rIon"'
```

```yaml case
name: a circle, a label, a paragraph or a span in a copy of a list of maths is an error at the copy, written there or by reference, as beside a reference to it in a list, and the source keeps its entries
doenetML: |
    <setup><circle name="rCircle"/><label name="rLabel">L</label><p name="rP">3</p><span name="rSpan">3</span></setup>
    <p name="s"><list name="l" type="math">1 2</list></p>
    <p name="c"><list type="math" copy="$l"><circle/></list>|<list type="math" copy="$l"><label>L</label></list>|<list type="math" copy="$l"><p>3</p></list>|<list type="math" copy="$l"><span>3</span></list></p>
    <p name="w"><list type="math">$l <circle/></list>|<list type="math">$l <label>L</label></list>|<list type="math">$l <p>3</p></list>|<list type="math">$l <span>3</span></list></p>
    <p name="cr"><list type="math" copy="$l">$rCircle</list>|<list type="math" copy="$l">$rLabel</list>|<list type="math" copy="$l">$rP</list>|<list type="math" copy="$l">$rSpan</list></p>
    <p name="wr"><list type="math">$l $rCircle</list>|<list type="math">$l $rLabel</list>|<list type="math">$l $rP</list>|<list type="math">$l $rSpan</list></p>
expect:
    showsOf:
        - { name: s, shows: "1, 2" }
        - { name: c, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: w, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: cr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: wr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
    diagnostics:
        - { level: error, marks: '<list type="math" copy="$l"><circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math" copy="$l"><label>L</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math" copy="$l"><p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math" copy="$l"><span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math">$l <circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math">$l <label>L</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math">$l <p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math">$l <span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math" copy="$l">$rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math" copy="$l">$rLabel</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math" copy="$l">$rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math" copy="$l">$rSpan</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math">$l $rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math">$l $rLabel</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math">$l $rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="math">$l $rSpan</list>', code: doenet-e0076 }
```

```yaml case
name: a line, a circle, an m, a function, an ion, a paragraph or a span in a copy of a list of numbers is an error at the copy, written there or by reference, as beside a reference to it in a list, and the source keeps its entries
doenetML: |
    <setup><line name="rLine" equation="y=x"/><circle name="rCircle"/><m name="rM">8</m><function name="rFunction">x</function><ion name="rIon" symbol="Na" charge="1"/><p name="rP">3</p><span name="rSpan">3</span></setup>
    <p name="s"><list name="l" type="number">1 2</list></p>
    <p name="c"><list type="number" copy="$l"><line equation="y=x"/></list>|<list type="number" copy="$l"><circle/></list>|<list type="number" copy="$l"><m>8</m></list>|<list type="number" copy="$l"><function>x</function></list>|<list type="number" copy="$l"><ion symbol="Na" charge="1"/></list>|<list type="number" copy="$l"><p>3</p></list>|<list type="number" copy="$l"><span>3</span></list></p>
    <p name="w"><list type="number">$l <line equation="y=x"/></list>|<list type="number">$l <circle/></list>|<list type="number">$l <m>8</m></list>|<list type="number">$l <function>x</function></list>|<list type="number">$l <ion symbol="Na" charge="1"/></list>|<list type="number">$l <p>3</p></list>|<list type="number">$l <span>3</span></list></p>
    <p name="cr"><list type="number" copy="$l">$rLine</list>|<list type="number" copy="$l">$rCircle</list>|<list type="number" copy="$l">$rM</list>|<list type="number" copy="$l">$rFunction</list>|<list type="number" copy="$l">$rIon</list>|<list type="number" copy="$l">$rP</list>|<list type="number" copy="$l">$rSpan</list></p>
    <p name="wr"><list type="number">$l $rLine</list>|<list type="number">$l $rCircle</list>|<list type="number">$l $rM</list>|<list type="number">$l $rFunction</list>|<list type="number">$l $rIon</list>|<list type="number">$l $rP</list>|<list type="number">$l $rSpan</list></p>
expect:
    showsOf:
        - { name: s, shows: "1, 2" }
        - { name: c, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: w, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: cr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: wr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
    diagnostics:
        - { level: error, marks: '<list type="number" copy="$l"><line equation="y=x"/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l"><circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l"><m>8</m></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l"><function>x</function></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l"><ion symbol="Na" charge="1"/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l"><p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l"><span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l <line equation="y=x"/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l <circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l <m>8</m></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l <function>x</function></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l <ion symbol="Na" charge="1"/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l <p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l <span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l">$rLine</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l">$rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l">$rM</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l">$rFunction</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l">$rIon</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l">$rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l">$rSpan</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l $rLine</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l $rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l $rM</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l $rFunction</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l $rIon</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l $rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l $rSpan</list>', code: doenet-e0076 }
```

```yaml case
name: a line, a circle, a function, a paragraph or a span in a copy of a list of texts is an error at the copy, written there or by reference, as beside a reference to it in a list, and the source keeps its entries
doenetML: |
    <setup><line name="rLine" equation="y=x"/><circle name="rCircle"/><function name="rFunction">x</function><p name="rP">3</p><span name="rSpan">3</span></setup>
    <p name="s"><list name="l" type="text">a b</list></p>
    <p name="c"><list type="text" copy="$l"><line equation="y=x"/></list>|<list type="text" copy="$l"><circle/></list>|<list type="text" copy="$l"><function>x</function></list>|<list type="text" copy="$l"><p>3</p></list>|<list type="text" copy="$l"><span>3</span></list></p>
    <p name="w"><list type="text">$l <line equation="y=x"/></list>|<list type="text">$l <circle/></list>|<list type="text">$l <function>x</function></list>|<list type="text">$l <p>3</p></list>|<list type="text">$l <span>3</span></list></p>
    <p name="cr"><list type="text" copy="$l">$rLine</list>|<list type="text" copy="$l">$rCircle</list>|<list type="text" copy="$l">$rFunction</list>|<list type="text" copy="$l">$rP</list>|<list type="text" copy="$l">$rSpan</list></p>
    <p name="wr"><list type="text">$l $rLine</list>|<list type="text">$l $rCircle</list>|<list type="text">$l $rFunction</list>|<list type="text">$l $rP</list>|<list type="text">$l $rSpan</list></p>
expect:
    showsOf:
        - { name: s, shows: "a, b" }
        - { name: c, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: w, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: cr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: wr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
    diagnostics:
        - { level: error, marks: '<list type="text" copy="$l"><line equation="y=x"/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text" copy="$l"><circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text" copy="$l"><function>x</function></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text" copy="$l"><p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text" copy="$l"><span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l <line equation="y=x"/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l <circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l <function>x</function></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l <p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l <span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text" copy="$l">$rLine</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text" copy="$l">$rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text" copy="$l">$rFunction</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text" copy="$l">$rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text" copy="$l">$rSpan</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l $rLine</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l $rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l $rFunction</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l $rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="text">$l $rSpan</list>', code: doenet-e0076 }
```

```yaml case
name: a circle, a paragraph or a span in a copy of a list of booleans is an error at the copy, written there or by reference, as beside a reference to it in a list, and the source keeps its entries
doenetML: |
    <setup><circle name="rCircle"/><p name="rP">3</p><span name="rSpan">3</span></setup>
    <p name="s"><list name="l" type="boolean">true true</list></p>
    <p name="c"><list type="boolean" copy="$l"><circle/></list>|<list type="boolean" copy="$l"><p>3</p></list>|<list type="boolean" copy="$l"><span>3</span></list></p>
    <p name="w"><list type="boolean">$l <circle/></list>|<list type="boolean">$l <p>3</p></list>|<list type="boolean">$l <span>3</span></list></p>
    <p name="cr"><list type="boolean" copy="$l">$rCircle</list>|<list type="boolean" copy="$l">$rP</list>|<list type="boolean" copy="$l">$rSpan</list></p>
    <p name="wr"><list type="boolean">$l $rCircle</list>|<list type="boolean">$l $rP</list>|<list type="boolean">$l $rSpan</list></p>
expect:
    showsOf:
        - { name: s, shows: "true, true" }
        - { name: c, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: w, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: cr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: wr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
    diagnostics:
        - { level: error, marks: '<list type="boolean" copy="$l"><circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean" copy="$l"><p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean" copy="$l"><span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean">$l <circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean">$l <p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean">$l <span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean" copy="$l">$rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean" copy="$l">$rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean" copy="$l">$rSpan</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean">$l $rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean">$l $rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="boolean">$l $rSpan</list>', code: doenet-e0076 }
```

```yaml case
name: a circle, a label, a paragraph or a span in a copy of a list of points is an error at the copy, written there or by reference, as beside a reference to it in a list, and the source keeps its entries
doenetML: |
    <setup><circle name="rCircle"/><label name="rLabel">L</label><p name="rP">3</p><span name="rSpan">3</span></setup>
    <p name="s"><list name="l" type="point">(1,2) (5,6)</list></p>
    <p name="c"><list type="point" copy="$l"><circle/></list>|<list type="point" copy="$l"><label>L</label></list>|<list type="point" copy="$l"><p>3</p></list>|<list type="point" copy="$l"><span>3</span></list></p>
    <p name="w"><list type="point">$l <circle/></list>|<list type="point">$l <label>L</label></list>|<list type="point">$l <p>3</p></list>|<list type="point">$l <span>3</span></list></p>
    <p name="cr"><list type="point" copy="$l">$rCircle</list>|<list type="point" copy="$l">$rLabel</list>|<list type="point" copy="$l">$rP</list>|<list type="point" copy="$l">$rSpan</list></p>
    <p name="wr"><list type="point">$l $rCircle</list>|<list type="point">$l $rLabel</list>|<list type="point">$l $rP</list>|<list type="point">$l $rSpan</list></p>
expect:
    showsOf:
        - { name: s, shows: "(1, 2), (5, 6)" }
        - { name: c, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: w, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: cr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: wr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
    diagnostics:
        - { level: error, marks: '<list type="point" copy="$l"><circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point" copy="$l"><label>L</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point" copy="$l"><p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point" copy="$l"><span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point">$l <circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point">$l <label>L</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point">$l <p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point">$l <span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point" copy="$l">$rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point" copy="$l">$rLabel</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point" copy="$l">$rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point" copy="$l">$rSpan</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point">$l $rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point">$l $rLabel</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point">$l $rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="point">$l $rSpan</list>', code: doenet-e0076 }
```

```yaml case
name: a circle, a label, a paragraph or a span in a copy of a list of vectors is an error at the copy, written there or by reference, as beside a reference to it in a list, and the source keeps its entries
doenetML: |
    <setup><circle name="rCircle"/><label name="rLabel">L</label><p name="rP">3</p><span name="rSpan">3</span></setup>
    <p name="s"><list name="l" type="vector">(1,2) (5,6)</list></p>
    <p name="c"><list type="vector" copy="$l"><circle/></list>|<list type="vector" copy="$l"><label>L</label></list>|<list type="vector" copy="$l"><p>3</p></list>|<list type="vector" copy="$l"><span>3</span></list></p>
    <p name="w"><list type="vector">$l <circle/></list>|<list type="vector">$l <label>L</label></list>|<list type="vector">$l <p>3</p></list>|<list type="vector">$l <span>3</span></list></p>
    <p name="cr"><list type="vector" copy="$l">$rCircle</list>|<list type="vector" copy="$l">$rLabel</list>|<list type="vector" copy="$l">$rP</list>|<list type="vector" copy="$l">$rSpan</list></p>
    <p name="wr"><list type="vector">$l $rCircle</list>|<list type="vector">$l $rLabel</list>|<list type="vector">$l $rP</list>|<list type="vector">$l $rSpan</list></p>
expect:
    showsOf:
        - { name: s, shows: "(1, 2), (5, 6)" }
        - { name: c, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: w, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: cr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: wr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
    diagnostics:
        - { level: error, marks: '<list type="vector" copy="$l"><circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector" copy="$l"><label>L</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector" copy="$l"><p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector" copy="$l"><span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector">$l <circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector">$l <label>L</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector">$l <p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector">$l <span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector" copy="$l">$rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector" copy="$l">$rLabel</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector" copy="$l">$rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector" copy="$l">$rSpan</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector">$l $rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector">$l $rLabel</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector">$l $rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="vector">$l $rSpan</list>', code: doenet-e0076 }
```

```yaml case
name: a circle, a label, a paragraph or a span in a copy of a list of intervals is an error at the copy, written there or by reference, as beside a reference to it in a list, and the source keeps its entries
doenetML: |
    <setup><circle name="rCircle"/><label name="rLabel">L</label><p name="rP">3</p><span name="rSpan">3</span></setup>
    <p name="s"><list name="l" type="interval">(1,2) (5,6)</list></p>
    <p name="c"><list type="interval" copy="$l"><circle/></list>|<list type="interval" copy="$l"><label>L</label></list>|<list type="interval" copy="$l"><p>3</p></list>|<list type="interval" copy="$l"><span>3</span></list></p>
    <p name="w"><list type="interval">$l <circle/></list>|<list type="interval">$l <label>L</label></list>|<list type="interval">$l <p>3</p></list>|<list type="interval">$l <span>3</span></list></p>
    <p name="cr"><list type="interval" copy="$l">$rCircle</list>|<list type="interval" copy="$l">$rLabel</list>|<list type="interval" copy="$l">$rP</list>|<list type="interval" copy="$l">$rSpan</list></p>
    <p name="wr"><list type="interval">$l $rCircle</list>|<list type="interval">$l $rLabel</list>|<list type="interval">$l $rP</list>|<list type="interval">$l $rSpan</list></p>
expect:
    showsOf:
        - { name: s, shows: "(1, 2), (5, 6)" }
        - { name: c, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: w, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: cr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: wr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
    diagnostics:
        - { level: error, marks: '<list type="interval" copy="$l"><circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval" copy="$l"><label>L</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval" copy="$l"><p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval" copy="$l"><span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval">$l <circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval">$l <label>L</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval">$l <p>3</p></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval">$l <span>3</span></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval" copy="$l">$rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval" copy="$l">$rLabel</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval" copy="$l">$rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval" copy="$l">$rSpan</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval">$l $rCircle</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval">$l $rLabel</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval">$l $rP</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="interval">$l $rSpan</list>', code: doenet-e0076 }
```

```yaml case
name: a label in a copy of a list of numbers is an error at the copy, written there or by reference, as beside a reference to it in a list
doenetML: |
    <setup><list name="l" type="number">1 2</list><label name="k">3</label></setup>
    <p name="p"><list type="number" copy="$l"><label>3</label></list>|<list type="number">$l <label>3</label></list></p>
    <p name="q"><list type="number" copy="$l">$k</list>|<list type="number">$l $k</list></p>
expect:
    showsOf: [{ name: p, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧" }, { name: q, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧" }]
    diagnostics:
        - { level: error, marks: '<list type="number" copy="$l"><label>3</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l <label>3</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number" copy="$l">$k</list>', code: doenet-e0076 }
        - { level: error, marks: '<list type="number">$l $k</list>', code: doenet-e0076 }
expectedFailures:
    js:
        ref: "#4976"
        reason: "a label written there is read as a number"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<list type=\"number\" copy=\"$l\"><label>3</label></list>"'
            - 'after the load: no error at "<list type=\"number\">$l <label>3</label></list>"'
```

```yaml case
name: a value, a point, an interval, an m, a matrix, a sequence or a group in a copy of a tupleList is an entry after the source's, written there or by reference, as in a tupleList written alone
# the math and text inputs are fixed, so no entry can come to hold what the list can't read (#3949)
doenetML: |
    <setup><tupleList name="l">(1,2) (5,6)</tupleList><math name="rMath">3</math><number name="rNumber">4</number><integer name="rInteger">5</integer><text name="rText">6</text><point name="rPoint">(3,4)</point><vector name="rVector">(5,6)</vector><interval name="rInterval">(7,8)</interval><angle name="rAngle">7</angle><m name="rM">8</m><matrix name="rMatrix"><row>1 2</row></matrix><sequence name="rSequence" from="9" length="1"/><group name="rGroup"><math>10</math></group><mathInput name="rMathInput" fixed prefill="11"/><textInput name="rTextInput" fixed prefill="12"/><choiceInput name="rChoiceInput"><choice>3</choice></choiceInput><boolean name="rBoolean">true</boolean><booleanInput name="rBooleanInput"/></setup>
    <p name="c"><tupleList copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <interval>(7,8)</interval> <angle>7</angle> <m>8</m> <matrix><row>1 2</row></matrix> <sequence from="9" length="1"/> <group><math>10</math></group></tupleList></p>
    <p name="a"><tupleList><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <interval>(7,8)</interval> <angle>7</angle> <m>8</m> <matrix><row>1 2</row></matrix> <sequence from="9" length="1"/> <group><math>10</math></group></tupleList></p>
    <p name="cr"><tupleList copy="$l">$rMath, $rNumber, $rInteger, $rText, $rPoint, $rVector, $rInterval, $rAngle, $rM, $rMatrix, $rSequence, $rGroup, $rMathInput, $rTextInput, $rChoiceInput</tupleList></p>
    <p name="ar"><tupleList>$rMath, $rNumber, $rInteger, $rText, $rPoint, $rVector, $rInterval, $rAngle, $rM, $rMatrix, $rSequence, $rGroup, $rMathInput, $rTextInput, $rChoiceInput</tupleList></p>
    <p name="b"><tupleList copy="$l">$rBoolean</tupleList>|<tupleList>$rBoolean</tupleList>|<tupleList copy="$l">$rBooleanInput</tupleList>|<tupleList>$rBooleanInput</tupleList></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), 3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 8, \\begin{bmatrix} 1 & 2 \\end{bmatrix}, 9, 10 ⟦⟧" }
        - { name: a, shows: "3, 4, 5, 6, ＿, (3, 4), (5, 6), (7, 8), 7, 8, \\begin{bmatrix} 1 & 2 \\end{bmatrix}, 9, 10 ⟦⟧" }
        - { name: cr, shows: "(1, 2), (5, 6), 3, 4, 5, 6, (3, 4), (5, 6), (7, 8), 7, 8, \\begin{bmatrix} 1 & 2 \\end{bmatrix}, 9, 10, 11, 12, ＿" }
        - { name: ar, shows: "3, 4, 5, 6, (3, 4), (5, 6), (7, 8), 7, 8, \\begin{bmatrix} 1 & 2 \\end{bmatrix}, 9, 10, 11, 12, ＿" }
        - { name: b, shows: "(1, 2), (5, 6), ＿ ⟦⟧|＿ ⟦⟧|(1, 2), (5, 6), ＿ ⟦⟧|＿ ⟦⟧" }
    diagnostics:
        - { level: warning, marks: '<tupleList name="l">(1,2) (5,6)</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l"><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <interval>(7,8)</interval> <angle>7</angle> <m>8</m> <matrix><row>1 2</row></matrix> <sequence from="9" length="1"/> <group><math>10</math></group></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList><math>3</math> <number>4</number> <integer>5</integer> <text>6</text> <boolean>true</boolean> <point>(3,4)</point> <vector>(5,6)</vector> <interval>(7,8)</interval> <angle>7</angle> <m>8</m> <matrix><row>1 2</row></matrix> <sequence from="9" length="1"/> <group><math>10</math></group></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l">$rMath, $rNumber, $rInteger, $rText, $rPoint, $rVector, $rInterval, $rAngle, $rM, $rMatrix, $rSequence, $rGroup, $rMathInput, $rTextInput, $rChoiceInput</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList>$rMath, $rNumber, $rInteger, $rText, $rPoint, $rVector, $rInterval, $rAngle, $rM, $rMatrix, $rSequence, $rGroup, $rMathInput, $rTextInput, $rChoiceInput</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l">$rBoolean</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList>$rBoolean</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l">$rBooleanInput</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList>$rBooleanInput</tupleList>', code: doenet-w0267 }
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '<boolean>true</boolean>' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBoolean' }
        - { level: error, marks: '$rBooleanInput' }
        - { level: error, marks: '$rBooleanInput' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: a shows'
            - 'after the load: b shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: c shows'
            - 'after the load: a shows'
            - 'after the load: b shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "$rBoolean"'
            - 'no error at "$rBooleanInput"'
            - 'unexpected warning doenet-w0203 at "<boolean>true</boolean>"'
            - 'unexpected warning doenet-w0203 at "$rBoolean"'
            - 'unexpected warning doenet-w0203 at "$rBooleanInput"'
```

```yaml case
name: a line, a function or an ion in a copy of a tupleList is an entry after the source's, written there or by reference, as in a tupleList written alone
doenetML: |
    <setup><tupleList name="l">(1,2) (5,6)</tupleList><line name="rLine" equation="y=x"/><function name="rFunction">x</function><ion name="rIon" symbol="Na" charge="1"/></setup>
    <p name="c"><tupleList copy="$l"><line equation="y=x"/> <function>x</function></tupleList></p>
    <p name="a"><tupleList><line equation="y=x"/> <function>x</function></tupleList></p>
    <p name="cr"><tupleList copy="$l">$rLine, $rFunction</tupleList></p>
    <p name="ar"><tupleList>$rLine, $rFunction</tupleList></p>
    <p name="c2"><tupleList copy="$l"><ion symbol="Na" charge="1"/></tupleList></p>
    <p name="a2"><tupleList><ion symbol="Na" charge="1"/></tupleList></p>
    <p name="cr2"><tupleList copy="$l">$rIon</tupleList></p>
    <p name="ar2"><tupleList>$rIon</tupleList></p>
expect:
    showsOf:
        - { name: c, shows: "(1, 2), (5, 6), y = x, x" }
        - { name: a, shows: "y = x, x" }
        - { name: cr, shows: "(1, 2), (5, 6), y = x, x" }
        - { name: ar, shows: "y = x, x" }
        - { name: c2, shows: "(1, 2), (5, 6), \\operatorname{Na}^{+}" }
        - { name: a2, shows: "\\operatorname{Na}^{+}" }
        - { name: cr2, shows: "(1, 2), (5, 6), \\operatorname{Na}^{+}" }
        - { name: ar2, shows: "\\operatorname{Na}^{+}" }
    diagnostics:
        - { level: warning, marks: '<tupleList name="l">(1,2) (5,6)</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l"><line equation="y=x"/> <function>x</function></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList><line equation="y=x"/> <function>x</function></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l">$rLine, $rFunction</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList>$rLine, $rFunction</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l"><ion symbol="Na" charge="1"/></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList><ion symbol="Na" charge="1"/></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l">$rIon</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList>$rIon</tupleList>', code: doenet-w0267 }
```

```yaml case
name: a circle, a label, a paragraph or a span in a copy of a tupleList is an error at the copy, written there or by reference, as in a tupleList written alone
doenetML: |
    <setup><tupleList name="l">(1,2) (5,6)</tupleList><circle name="rC"/><label name="rL">L</label><p name="rP">3</p><span name="rS">3</span></setup>
    <p name="c"><tupleList copy="$l"><circle/></tupleList>|<tupleList copy="$l"><label>L</label></tupleList>|<tupleList copy="$l"><p>3</p></tupleList>|<tupleList copy="$l"><span>3</span></tupleList></p>
    <p name="a"><tupleList><circle/></tupleList>|<tupleList><label>L</label></tupleList>|<tupleList><p>3</p></tupleList>|<tupleList><span>3</span></tupleList></p>
    <p name="cr"><tupleList copy="$l">$rC</tupleList>|<tupleList copy="$l">$rL</tupleList>|<tupleList copy="$l">$rP</tupleList>|<tupleList copy="$l">$rS</tupleList></p>
    <p name="ar"><tupleList>$rC</tupleList>|<tupleList>$rL</tupleList>|<tupleList>$rP</tupleList>|<tupleList>$rS</tupleList></p>
expect:
    showsOf:
        - { name: c, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: a, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: cr, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: ar, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
    diagnostics:
        - { level: warning, marks: '<tupleList name="l">(1,2) (5,6)</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l"><circle/></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l"><label>L</label></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l"><p>3</p></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l"><span>3</span></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList><circle/></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList><label>L</label></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList><p>3</p></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList><span>3</span></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l">$rC</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l">$rL</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l">$rP</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList copy="$l">$rS</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList>$rC</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList>$rL</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList>$rP</tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList>$rS</tupleList>', code: doenet-w0267 }
        - { level: error, marks: '<tupleList copy="$l"><circle/></tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList copy="$l"><label>L</label></tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList copy="$l"><p>3</p></tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList copy="$l"><span>3</span></tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList><circle/></tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList><label>L</label></tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList><p>3</p></tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList><span>3</span></tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList copy="$l">$rC</tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList copy="$l">$rL</tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList copy="$l">$rP</tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList copy="$l">$rS</tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList>$rC</tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList>$rL</tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList>$rP</tupleList>', code: doenet-e0076 }
        - { level: error, marks: '<tupleList>$rS</tupleList>', code: doenet-e0076 }
```

```yaml case
name: an input written in a copy of a list of maths is the error it is in the list written alone
doenetML: |
    <setup><list name="l" type="math">1 2</list></setup>
    <p name="p">$l</p><p name="q"><list type="math"><textInput/></list></p><p name="r"><list type="math" copy="$l"><textInput/></list></p>
expect:
    showsOf: [{ name: p, shows: "1, 2" }, { name: q, shows: "＿ ⟦e0100⟧" }, { name: r, shows: "1, 2, ＿ ⟦e0100⟧" }]
    diagnostics:
        - { level: error, marks: '<textInput/>', code: doenet-e0100 }
        - { level: error, marks: '<textInput/>', code: doenet-e0100 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "the error box takes the input's place, with no `＿`"
        fails:
            - "after the load: q shows"
            - "after the load: r shows"
```

```yaml case
name: what a list can't read, written in an extend of it, is an error at the extend, a label or a description too, and its source keeps its entries; a list of texts reads a label
doenetML: |
    <p name="p"><list name="u">1 2</list>|<list name="n" type="number">1 2</list>|<list name="m" type="math">1 2</list>|<list name="t" type="text">a</list></p>
    <p name="q"><list extend="$u"><text>a</text></list>|<list extend="$n"><circle/></list>|<list extend="$m"><label>L</label></list>|<list extend="$m"><shortDescription>S</shortDescription></list></p>
    <p name="r"><list extend="$t"><label>L</label></list></p>
expect:
    showsOf:
        - { name: p, shows: "1, 2|1, 2|1, 2|a" }
        - { name: q, shows: "⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧|⟦doenet-e0076⟧" }
        - { name: r, shows: "a, L" }
    diagnostics:
        - { level: error, marks: '<list extend="$u"><text>a</text></list>', code: doenet-e0076 }
        - { level: error, marks: '<list extend="$n"><circle/></list>', code: doenet-e0076 }
        - { level: error, marks: '<list extend="$m"><label>L</label></list>', code: doenet-e0076 }
        - { level: error, marks: '<list extend="$m"><shortDescription>S</shortDescription></list>', code: doenet-e0076 }
```

```yaml case
name: a type of numbers beside an atom is an error; one of texts holds its name
doenetML: <p name="p"><list type="number"><atom symbol="H"/></list></p><p name="q"><list type="text"><atom symbol="H"/></list></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: "Hydrogen" }]
    diagnostics: [{ level: error, marks: '<list type="number"><atom symbol="H"/></list>' }]
```

```yaml case
name: a booleanList or a mathList extending a list of another type is that list, with only the tag's deprecation
doenetML: |
    <setup><list name="m" type="math">x y</list><list name="n" type="number">1 2</list></setup><p name="p"><booleanList name="b" extend="$m"/>|<mathList name="c" extend="$n"/></p>
expect: { showsOf: [{ name: p, shows: "x, y|1, 2" }], diagnostics: [{ level: warning, marks: '<booleanList name="b" extend="$m"/>' }, { level: warning, marks: '<mathList name="c" extend="$n"/>' }] }
```

```yaml case
name: a function in a list of points, of vectors or of intervals, or in a copy of one, is an error at that list, written there or by reference
doenetML: |
    <setup><function name="f">x</function><list type="point" name="pl">(1,2)</list><list type="vector" name="vl">(1,2)</list><list type="interval" name="il">(1,2)</list></setup>
    <p name="p"><list type="point">(1,2) <function>x</function></list>|<list type="vector">(1,2) $f</list>|<list type="interval">(1,2) <function>x</function></list>|<list copy="$pl">$f</list>|<list copy="$vl"><function>x</function></list>|<list copy="$il">$f</list></p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧|⟦⟧" }]
    diagnostics:
        - { level: error, marks: '<list type="point">(1,2) <function>x</function></list>' }
        - { level: error, marks: '<list type="vector">(1,2) $f</list>' }
        - { level: error, marks: '<list type="interval">(1,2) <function>x</function></list>' }
        - { level: error, marks: <list copy="$pl">$f</list> }
        - { level: error, marks: <list copy="$vl"><function>x</function></list> }
        - { level: error, marks: <list copy="$il">$f</list> }
```

```yaml case
principle: [LISTS-2.8, LISTS-1.4]
name: an entry written as text in a list drawn in a graph is at the origin, can be dragged and isn't fixed, as one in the tag is
doenetML: |
    <graph><list name="nl" type="number">3 <number>4</number></list></graph><graph><number name="e" extend="$nl[1]"/></graph>
    <p name="p">$nl[1].anchor $nl[1].draggable $nl[1].fixed|$nl[2].anchor $nl[2].draggable $nl[2].fixed</p>
expect: { showsOf: [{ name: p, shows: "(0, 0) true false|(0, 0) true false" }], renders: { e: { anchor: [0, 0] } } }
steps:
    - { do: drag, name: e, to: [2, 3], expect: { showsOf: [{ name: p, shows: "(2, 3) true false|(0, 0) true false" }] } }
expectedFailures:
    js:
        ref: "#5862, #5865"
        reason: "draggable is false, and a drag of an extend of the entry doesn't move the entry"
        fails:
            - "after the load: p shows"
            - "after step 1 (drag): p shows"
    cells:
        ref: "#4378"
        reason: "each is refused"
        fails:
            - "after the load: p shows"
            - 'unexpected error cells-path-too-deep at "$nl[1].anchor"'
            - 'unexpected error cells-path-too-deep at "$nl[1].draggable"'
            - 'unexpected error cells-path-too-deep at "$nl[2].anchor"'
            - 'unexpected error cells-path-too-deep at "$nl[2].draggable"'
            - 'unexpected error cells-path-too-deep at "$nl[2].fixed"'
            - "after step 1 (drag): p shows"
```

### LISTS-2.9: a list in brackets is its items written there

**Rule.** In a math, `($l)` is a tuple of the list's items, `[$l]` an array, `{$l}` a set and
`⟨$l⟩` a vector; `($l, 7)` and `{$l, 7}` append. Whether the list shows commas doesn't matter.

- **An empty list adds no items:** `($l)`, `[$l]` and `⟨$l⟩` are `＿`, with an info that the list
  is empty (there is no empty tuple); `{$l}` is the empty set; `($l, 7)` is `7`. `($l)`, `[$l]`
  and `⟨$l⟩` are `＿` wherever they are written, inside other brackets too: `(($l), 7)` is
  `(＿, 7)`, with the info at `$l`.
- **A list of one** adds one item: `($l)` is that item (there is no 1-tuple), `{$l}` a set of one.
- **`{$l}` is exactly the set written out**, duplicates and all. A written `{}` (`{ }`, `\{\}`) is
  the empty set, so `{$l}` of an empty list equals it.
- **A list is its items only as a whole item of the brackets**, between a bracket or a comma and
  the next. Beside an operator or a value (`($l + 1)`, `(5$l 1, 4)`) it is a list in an expression,
  a type mismatch, an error at the list (LISTS-1.7).
- **An interval has two endpoints:** one written with another count (`[1, 2, 7)`, or `[$l, 7)` while
  `l` has two items) is a blank, with one warning at the `<math>` (or `<interval>`) it is written
  in, or an info there when a value that can change decides the count (DIAGNOSTICS-2.9). An interval
  needs both endpoints, so an empty list among them leaves a blank in its place, where a tuple has
  none: `($l, 7]` is `(＿, 7]`, with an info at `$l`, whereas `($l, 7)` is `7`.

The LaTeX spellings of the brackets (`\{ \}`, `\langle \rangle`, `\left( \right)`) are LaTeX, read
only where LaTeX is read: in a `<math format="latex">`, a text with `isLatex` or a `.latex`
property, and `<m>`, `<me>`, `<md>`.

**Examples.**

| Written                                                                                            | Result                                            |
| -------------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| `<list name="l">1 2</list><math>($l)</math><math>[$l]</math><math>{$l}</math><math>($l, 7)</math>` | shows `1, 2 (1, 2) [1, 2] \{1, 2\} (1, 2, 7)`     |
| `<list name="l"/><math>($l)</math><math>($l, 7)</math><math>{$l}</math>`                           | shows `＿ 7 \{\}`, with an info at the first `$l` |
| `<list name="l">5</list><math>($l)</math>`                                                         | shows `5 5`                                       |
| `<list name="l">1 2</list><math>⟨$l⟩</math>`                                                       | shows `1, 2 \langle 1, 2 \rangle`                 |
| `<list name="l">5</list><math>($l + 1)</math>`                                                     | shows `5 ＿ + 1` and an error box; an error at `$l` |
| `<math>{}</math>`                                                                                  | shows `\{\}`                                      |
| `<math>[1, 2, 7)</math>`                                                                           | shows `＿`, with a warning at the `<math>`         |
| `<list name="l"/><math>($l, 7]</math><math>($l, 7)</math>`                                         | shows `(＿, 7] 7`, with an info at the first `$l` |
| `<list name="l"/><math>(($l), 7)</math>`                                                           | shows `(＿, 7)`, with an info at `$l`             |

**Related.** LISTS-1.7, LISTS-1.1, VALUES-1.2, VALUES-2.7.

**Status.** Known violations: #4705 (the cells core doesn't read a `{}` written in round brackets,
`({},1)`), #4315 (the cells core refuses a vector with a list among its coordinates whose count
follows a value), #4718 (the JavaScript core: an empty list among an interval's endpoints gives no
info, and brackets holding only an empty list are read away inside other brackets).

**Cases.**

```yaml case
name: brackets around a list
doenetML: <list name="l">1 2</list><math>($l)</math><math>[$l]</math><math>{$l}</math><math>($l, 7)</math>
expect: { shows: "1, 2 (1, 2) [1, 2] \\{1, 2\\} (1, 2, 7)" }
```

```yaml case
name: an empty list in brackets
doenetML: <list name="l"/><math>($l)</math><math>($l, 7)</math><math>{$l}</math>
expect:
    shows: ＿ 7 \{\}
    diagnostics:
        - { level: info, marks: $l, code: doenet-i0064 }
```

```yaml case
name: a list of one in brackets is its item
doenetML: <list name="l">5</list><math>($l)</math>
expect: { shows: 5 5 }
```

```yaml case
name: a list in angle brackets is a vector
doenetML: <list name="l">1 2</list><math>⟨$l⟩</math>
expect: { shows: "1, 2 \\langle 1, 2 \\rangle" }
```

```yaml case
principle: LISTS-1.7
name: a list in brackets beside an operator or a value is not an item of them, so it is an error, with a blank there, whatever its count
doenetML: |
    <setup><list name="l0"/><list name="l1">5</list><list name="l2">3 4</list></setup>
    <p><math>($l0 + 1)</math>|<math>($l1 + 1)</math>|<math>($l2 + 1)</math>|<math>(<math>5</math><sequence length="0"/><math>1</math>, 4)</math></p>
expect:
    shows: "＿ + 1 ⟦⟧|＿ + 1 ⟦⟧|＿ + 1 ⟦⟧|(5 ＿ 1, 4) ⟦⟧"
    diagnostics:
        - { level: error, marks: $l0 }
        - { level: error, marks: $l1 }
        - { level: error, marks: $l2 }
        - { level: error, marks: <sequence length="0"/> }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l0"'
            - 'no error at "$l1"'
            - 'no error at "$l2"'
            - 'no error at "<sequence length=\"0\"/>"'
            - 'unexpected warning doenet-w0203 at "$l0"'
            - 'unexpected warning doenet-w0203 at "$l1"'
            - 'unexpected warning doenet-w0203 at "$l2"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"0\"/>"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l0"'
            - 'no error at "$l1"'
            - 'no error at "$l2"'
            - 'no error at "<sequence length=\"0\"/>"'
            - 'unexpected warning doenet-w0203 at "$l0"'
            - 'unexpected warning doenet-w0203 at "$l1"'
            - 'unexpected warning doenet-w0203 at "$l2"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"0\"/>"'
```

```yaml case
principle: [VALUES-1.2, DIAGNOSTICS-2.4]
name: an interval written with other than two endpoints is a blank, with one warning at the math, none at a copy or an extend
doenetML: |
    <p><math name="three">[1, 2, 7)</math>|<math>(1, 2, 3, 4]</math>|<math format="latex">\left[1, 2, 7\right)</math>|<math copy="$three"/>|<math extend="$three"/>|<interval>[1, 2, 7)</interval>|<math>[1, 7)</math>|<math>[1, 2, 7]</math></p>
expect:
    shows: "＿|＿|＿|＿|＿|＿|[1, 7)|[1, 2, 7]"
    diagnostics:
        - { level: warning, marks: '<math name="three">[1, 2, 7)</math>', code: doenet-w0225 }
        - { level: warning, marks: "<math>(1, 2, 3, 4]</math>", code: doenet-w0225 }
        - { level: warning, marks: '<math format="latex">\left[1, 2, 7\right)</math>', code: doenet-w0225 }
        - { level: warning, marks: "<interval>[1, 2, 7)</interval>", code: doenet-w0225 }
```

```yaml case
name: an empty list among an interval's endpoints leaves a blank in its place, with an info, where in a tuple it adds nothing
doenetML: |
    <setup><list name="l"/></setup>
    <p><math>($l, 7]</math>|<math>[7, $l)</math>|<interval>($l, 7]</interval>|<math>($l, 7)</math></p>
expect:
    shows: "( ＿, 7 ]|[ 7, ＿ )|( ＿, 7 ]|7"
    diagnostics:
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
expectedFailures:
    js:
        ref: "#4718"
        reason: "an empty list among an interval's endpoints gives no info"
        fails:
            - 'after the load: no info at "$l"'
```

```yaml case
name: brackets holding only an empty list are a blank inside other brackets too, with the info at the list
doenetML: |
    <setup><list name="l"/></setup>
    <p><math>(($l), 7)</math>|<math>([$l], 7)</math>|<math>⟨⟨$l⟩, 7⟩</math>|<math>{($l)}</math>|<math>(($l))</math>|<math>(($l) + 1, 7)</math>|<math format="latex">\frac{($l)}{2}</math></p>
expect:
    shows: "( ＿, 7 )|( ＿, 7 )|\\langle ＿, 7 \\rangle|\\{ ＿ \\}|＿|( ＿ + 1, 7 )|\\frac{＿}{2}"
    diagnostics:
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
expectedFailures:
    js:
        ref: "#4718"
        reason: "brackets holding only an empty list are read away inside other brackets: (($l), 7) is 7 and {($l)} the empty set, with no info"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$l"'
```

```yaml case
name: an empty list twice, beside a list, beside an item and in LaTeX brackets adds no items, with an info at each that is a blank
doenetML: |
    <setup><list name="l"/><list name="m">a b</list></setup>
    <p><math>($l, $l)</math>|<math>($l, $m)</math>|<math>(1, $l)</math>|<math format="latex">\left($l\right)</math>|<math format="latex">\{$l, 7\}</math></p>
expect:
    shows: "＿|( a, b )|1|＿|\\{ 7 \\}"
    diagnostics:
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: $l, code: doenet-i0064 }
```

```yaml case
principle: [VALUES-1.2, DIAGNOSTICS-2.4]
name: a list among an interval's endpoints, its count from an input, makes it a blank while it has two items, and leaves a blank endpoint while it has none, with an info at load for each
doenetML: |
    <mathInput name="n" prefill="2"/><sequence name="l" length="$n" hide/>
    <p><math>[$l, 7)</math></p>
expect:
    shows: "[2] ＿"
    diagnostics:
        - { level: info, marks: '<math>[$l, 7)</math>', code: doenet-w0225 }
        - { level: info, marks: $l, code: doenet-i0064 }
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] [ 1, 7 )" }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] [ ＿, 7 )"
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] ＿"
expectedFailures:
    js:
        ref: "#4718, #3949"
        reason: "an empty list among an interval's endpoints gives no info; no info at load where a reader could cause it"
        fails:
            - 'no info at "<math>[$l, 7)</math>"'
            - 'no info at "$l"'
            - 'no info at "length=\"$n\""'
            - 'unexpected warning doenet-w0225 at "<math>[$l, 7)</math>"'
    cells:
        ref: "#4176, #5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<math>[$l, 7)</math>"'
            - 'no info at "$l"'
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a written {} is the empty set, in every spelling, nested, as an endpoint and in a relation, equal to {$l} of an empty list, and an answer to it
doenetML: |
    <list name="l" type="math"/>
    <p><math name="s">{$l}</math>|<math>{}</math>|<math>{ }</math>|<math format="latex">\{\}</math>|<math format="latex">\left\{ \right\}</math>|<math>{x, {}}</math>|<math>[{}, 2)</math>|<math>{} &lt; x &lt;= 2</math>|<boolean>$s = {}</boolean>|<math displayDigits="20">{35203423.0235234, {}}</math>|<math format="latex" displayDigits="20">\{35203423.0235234, \{\}\}</math></p>
    <answer name="ans">$s</answer><p>$ans.creditAchieved</p>
expect:
    shows: "\\{\\}|\\{\\}|\\{\\}|\\{\\}|\\{\\}|\\{x, \\{\\}\\}|[\\{\\}, 2)|\\{\\} < x \\le 2|true|\\{35203423.0235234, \\{\\}\\}|\\{35203423.0235234, \\{\\}\\} [answer]0"
steps:
    - do: typeMath
      name: ans
      value: "\\{\\}"
      expect: { shows: "\\{\\}|\\{\\}|\\{\\}|\\{\\}|\\{\\}|\\{x, \\{\\}\\}|[\\{\\}, 2)|\\{\\} < x \\le 2|true|\\{35203423.0235234, \\{\\}\\}|\\{35203423.0235234, \\{\\}\\} [answer]0" }
    - do: submit
      name: ans
      expect: { shows: "\\{\\}|\\{\\}|\\{\\}|\\{\\}|\\{\\}|\\{x, \\{\\}\\}|[\\{\\}, 2)|\\{\\} < x \\le 2|true|\\{35203423.0235234, \\{\\}\\}|\\{35203423.0235234, \\{\\}\\} [answer]1" }
```

```yaml case
name: the points of a repeat in brackets are a tuple of vectors
doenetML: <math>(<repeat for="1 2" valueName="n"><point>($n, $n^2)</point></repeat>)</math>
expect: { shows: "((1,1),(2,4))" }
```

```yaml case
name: a repeat of points in brackets is a tuple of them, and an empty one a blank
doenetML: |
    <mathInput name="k" prefill="3"/>
    <math>(<repeatForSequence from="2" length="$k" valueName="n"><point>($n, 2$n)</point></repeatForSequence>)</math>
expect: { shows: "[3] ((2, 4), (3, 6), (4, 8))", diagnostics: [{ level: info, marks: '<repeatForSequence from="2" length="$k" valueName="n"><point>($n, 2$n)</point></repeatForSequence>' }, { level: info, marks: 'length="$k"' }] }
steps:
    - do: typeMath
      name: k
      value: "1"
      expect: { shows: "[1] (2, 4)" }
    - do: typeMath
      name: k
      value: "0"
      expect:
          shows: "[0] ＿"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "<repeatForSequence from=\"2\" length=\"$k\" valueName=\"n\"><point>($n, 2$n)</point></repeatForSequence>"'
            - 'no info at "length=\"$k\""'
    cells:
        ref: "#3796, #5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<repeatForSequence from=\"2\" length=\"$k\" valueName=\"n\"><point>($n, 2$n)</point></repeatForSequence>"'
            - 'no info at "length=\"$k\""'
```

```yaml case
name: a repeat of points in brackets over a sequence whose length and step come from inputs, and a repeatForSequence of them, are a blank while either is blank
doenetML: |
    <mathInput name="k"/><mathInput name="st"/>
    <setup><sequence name="s" from="2" length="$k" step="$st"/></setup>
    <math>(<repeat for="$s" valueName="n"><point>($n, 2$n)</point></repeat>)</math>
    <math>(<repeatForSequence from="2" length="$k" step="$st" valueName="n"><point>($n, 2$n)</point></repeatForSequence>)</math>
expect:
    shows: "[] [] ＿ ＿"
    diagnostics:
        - { level: info, marks: length="$k" }
        - { level: info, marks: length="$k" }
        - { level: info, marks: step="$st" }
        - { level: info, marks: step="$st" }
        - { level: info, marks: '<repeat for="$s" valueName="n"><point>($n, 2$n)</point></repeat>' }
        - { level: info, marks: '<repeatForSequence from="2" length="$k" step="$st" valueName="n"><point>($n, 2$n)</point></repeatForSequence>' }
steps:
    - do: typeMath
      name: k
      value: "3"
      expect:
          shows: "[3] [] ＿ ＿"
    - { do: typeMath, name: st, value: "1", expect: { shows: "[3] [1] ((2,4),(3,6),(4,8)) ((2,4),(3,6),(4,8))" } }
    - { do: typeMath, name: st, value: "0.5", expect: { shows: "[3] [0.5] ((2,4),(2.5,5),(3,6)) ((2,4),(2.5,5),(3,6))" } }
    - { do: typeMath, name: st, value: "-3", expect: { shows: "[3] [-3] ((2,4),(-1,-2),(-4,-8)) ((2,4),(-1,-2),(-4,-8))" } }
    - do: typeMath
      name: st
      value: ""
      expect:
          shows: "[3] [] ＿ ＿"
expectedFailures:
    js:
        ref: "#3797, #3949"
        reason: "a sequence's info for a parameter invalid for now marks the whole tag (i0012, i0013), and stays once the parameter is valid; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "length=\"$k\""'
            - 'no info at "step=\"$st\""'
            - 'unexpected info doenet-i0012 at "<sequence name=\"s\" from=\"2\" length=\"$k\" step=\"$st\"/>"'
            - 'unexpected info doenet-i0013 at "<sequence name=\"s\" from=\"2\" length=\"$k\" step=\"$st\"/>"'
            - 'unexpected info doenet-i0013 at "<repeatForSequence from=\"2\" length=\"$k\" step=\"$st\" valueName=\"n\"><point>($n, 2$n)</point></repeatForSequence>"'
            - 'unexpected info doenet-i0064 at "<repeatForSequence from=\"2\" length=\"$k\" step=\"$st\" valueName=\"n\"><point>($n, 2$n)</point></repeatForSequence>"'
            - 'no info at "<repeat for=\"$s\" valueName=\"n\"><point>($n, 2$n)</point></repeat>"'
    cells:
        ref: "#3798, #3949 (decided 2026-12-21; ADR 0013)"
        reason: "the infos at the sequence's parameters are decided at the load and kept, so they stay while the parameters are valid; the repeats over the sequence give none"
        fails:
            - 'no info at'
```

```yaml case
name: lists written in braces beside other items join them
doenetML: <math>{<list>a b c</list>, d, <list>e f</list>}</math>
expect: { shows: '\{a, b, c, d, e, f\}' }
```

```yaml case
name: a repeat in brackets in a math gives an entry for each iteration, the product of what the iteration holds; outside them it is a type mismatch
principle: [LISTS-1.1, LISTS-1.7]
doenetML: |
    <setup><repeat name="r" for="1 2 3" valueName="v"><number>$v^2</number> <math>x</math></repeat></setup>
    <p><math simplify>($r)</math>|<math>$r</math>|<math>2$r</math></p>
expect:
    shows: "(x, 4 x, 9 x)|＿ ⟦⟧|2 ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $r }
        - { level: error, marks: $r }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$r"'
            - 'unexpected warning doenet-w0203 at "$r"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$r"'
            - 'unexpected warning doenet-w0203 at "$r"'
```

```yaml case
name: a property of several values in brackets in a math is its items, a function's arguments among them; outside brackets it is a type mismatch
principle: LISTS-1.7
doenetML: <graph><point name="P">(1,2)</point></graph><p><math>($P.xs)</math>|<math>f($P.xs)</math>|<math>$P.xs</math></p>
expect:
    shows: "[graph] (1,2)|f(1,2)|＿ ⟦⟧"
    diagnostics: [{ level: error, marks: $P.xs }]
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$P.xs"'
            - 'unexpected warning doenet-w0203 at "$P.xs"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$P.xs"'
            - 'unexpected warning doenet-w0203 at "$P.xs"'
```

```yaml case
name: a list in angle brackets, written in unicode, in LaTeX or with left and right, is a vector of its items; beside them it is an error, with a blank there
principle: LISTS-1.7
doenetML: |
    <setup><list name="l">3 4</list></setup>
    <p><math>⟨$l⟩</math>|<math format="latex">\langle $l \rangle</math>|<math format="latex">\left\langle $l \right\rangle</math>|<math format="latex">\langle $l \rangle + $l</math></p>
expect:
    shows: "\\langle 3, 4 \\rangle|\\langle 3, 4 \\rangle|\\langle 3, 4 \\rangle|\\langle 3, 4 \\rangle + ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: $l }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "$l"'
            - 'unexpected warning doenet-w0203 at "$l"'
```

```yaml case
name: a list, a list of maths, of numbers, a sequence, a collect and a property of several values, of three items and of one, in each bracket, are their items written there
doenetML: |
    <setup><list name="l">3 1 3</list><list name="ml" type="math">3 1 3</list><list name="nl" type="number">3 1 3</list><sequence name="s" length="3"/><group name="g" hide><math>3</math><math>1</math><math>3</math></group><collect name="c" from="$g" componentType="math"/><point name="P">(3, 1, 3)</point>
    <list name="k">5</list><list name="mk" type="math">5</list><list name="nk" type="number">5</list><sequence name="sk" length="1"/><group name="gk" hide><math>5</math></group><collect name="ck" from="$gk" componentType="math"/></setup>
    <p><math>($l)</math>|<math>[$l]</math>|<math>{$l}</math>|<math>($l, 7)</math>|<math>{$l, 7}</math>|<math>⟨$l⟩</math>|<math>⟨$l, 7⟩</math></p>
    <p><math>($ml)</math>|<math>[$ml]</math>|<math>{$ml}</math>|<math>($ml, 7)</math>|<math>{$ml, 7}</math>|<math>⟨$ml⟩</math>|<math>⟨$ml, 7⟩</math></p>
    <p><math>($nl)</math>|<math>[$nl]</math>|<math>{$nl}</math>|<math>($nl, 7)</math>|<math>{$nl, 7}</math>|<math>⟨$nl⟩</math>|<math>⟨$nl, 7⟩</math></p>
    <p><math>($s)</math>|<math>[$s]</math>|<math>{$s}</math>|<math>($s, 7)</math>|<math>{$s, 7}</math>|<math>⟨$s⟩</math>|<math>⟨$s, 7⟩</math></p>
    <p><math>($c)</math>|<math>[$c]</math>|<math>{$c}</math>|<math>($c, 7)</math>|<math>{$c, 7}</math>|<math>⟨$c⟩</math>|<math>⟨$c, 7⟩</math></p>
    <p><math>($P.xs)</math>|<math>[$P.xs]</math>|<math>{$P.xs}</math>|<math>($P.xs, 7)</math>|<math>{$P.xs, 7}</math>|<math>⟨$P.xs⟩</math>|<math>⟨$P.xs, 7⟩</math></p>
    <p><math>($k)</math>|<math>[$k]</math>|<math>{$k}</math>|<math>($k, 7)</math>|<math>{$k, 7}</math>|<math>⟨$k⟩</math>|<math>⟨$k, 7⟩</math></p>
    <p><math>($mk)</math>|<math>[$mk]</math>|<math>{$mk}</math>|<math>($mk, 7)</math>|<math>{$mk, 7}</math>|<math>⟨$mk⟩</math>|<math>⟨$mk, 7⟩</math></p>
    <p><math>($nk)</math>|<math>[$nk]</math>|<math>{$nk}</math>|<math>($nk, 7)</math>|<math>{$nk, 7}</math>|<math>⟨$nk⟩</math>|<math>⟨$nk, 7⟩</math></p>
    <p><math>($sk)</math>|<math>[$sk]</math>|<math>{$sk}</math>|<math>($sk, 7)</math>|<math>{$sk, 7}</math>|<math>⟨$sk⟩</math>|<math>⟨$sk, 7⟩</math></p>
    <p><math>($ck)</math>|<math>[$ck]</math>|<math>{$ck}</math>|<math>($ck, 7)</math>|<math>{$ck, 7}</math>|<math>⟨$ck⟩</math>|<math>⟨$ck, 7⟩</math></p>
expect: { shows: "( 3, 1, 3 )|[ 3, 1, 3 ]|\\{ 3, 1, 3 \\}|( 3, 1, 3, 7 )|\\{ 3, 1, 3, 7 \\}|\\langle 3, 1, 3 \\rangle|\\langle 3, 1, 3, 7 \\rangle ( 3, 1, 3 )|[ 3, 1, 3 ]|\\{ 3, 1, 3 \\}|( 3, 1, 3, 7 )|\\{ 3, 1, 3, 7 \\}|\\langle 3, 1, 3 \\rangle|\\langle 3, 1, 3, 7 \\rangle ( 3, 1, 3 )|[ 3, 1, 3 ]|\\{ 3, 1, 3 \\}|( 3, 1, 3, 7 )|\\{ 3, 1, 3, 7 \\}|\\langle 3, 1, 3 \\rangle|\\langle 3, 1, 3, 7 \\rangle ( 1, 2, 3 )|[ 1, 2, 3 ]|\\{ 1, 2, 3 \\}|( 1, 2, 3, 7 )|\\{ 1, 2, 3, 7 \\}|\\langle 1, 2, 3 \\rangle|\\langle 1, 2, 3, 7 \\rangle ( 3, 1, 3 )|[ 3, 1, 3 ]|\\{ 3, 1, 3 \\}|( 3, 1, 3, 7 )|\\{ 3, 1, 3, 7 \\}|\\langle 3, 1, 3 \\rangle|\\langle 3, 1, 3, 7 \\rangle ( 3, 1, 3 )|[ 3, 1, 3 ]|\\{ 3, 1, 3 \\}|( 3, 1, 3, 7 )|\\{ 3, 1, 3, 7 \\}|\\langle 3, 1, 3 \\rangle|\\langle 3, 1, 3, 7 \\rangle 5|5|\\{ 5 \\}|( 5, 7 )|\\{ 5, 7 \\}|5|\\langle 5, 7 \\rangle 5|5|\\{ 5 \\}|( 5, 7 )|\\{ 5, 7 \\}|5|\\langle 5, 7 \\rangle 5|5|\\{ 5 \\}|( 5, 7 )|\\{ 5, 7 \\}|5|\\langle 5, 7 \\rangle 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle 5|5|\\{ 5 \\}|( 5, 7 )|\\{ 5, 7 \\}|5|\\langle 5, 7 \\rangle" }
```

```yaml case
name: an empty list, list of maths, list of numbers, sequence and collect give each bracket no items, with an info at each that is a blank
doenetML: |
    <setup><list name="l"/><list name="ml" type="math"/><list name="nl" type="number"/><sequence name="s" length="0"/><group name="g" hide></group><collect name="c" from="$g" componentType="math"/></setup>
    <p><math>($l)</math>|<math>[$l]</math>|<math>{$l}</math>|<math>($l, 7)</math>|<math>{$l, 7}</math>|<math>⟨$l⟩</math>|<math>⟨$l, 7⟩</math></p>
    <p><math>($ml)</math>|<math>[$ml]</math>|<math>{$ml}</math>|<math>($ml, 7)</math>|<math>{$ml, 7}</math>|<math>⟨$ml⟩</math>|<math>⟨$ml, 7⟩</math></p>
    <p><math>($nl)</math>|<math>[$nl]</math>|<math>{$nl}</math>|<math>($nl, 7)</math>|<math>{$nl, 7}</math>|<math>⟨$nl⟩</math>|<math>⟨$nl, 7⟩</math></p>
    <p><math>($s)</math>|<math>[$s]</math>|<math>{$s}</math>|<math>($s, 7)</math>|<math>{$s, 7}</math>|<math>⟨$s⟩</math>|<math>⟨$s, 7⟩</math></p>
    <p><math>($c)</math>|<math>[$c]</math>|<math>{$c}</math>|<math>($c, 7)</math>|<math>{$c, 7}</math>|<math>⟨$c⟩</math>|<math>⟨$c, 7⟩</math></p>
expect: { shows: "＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$ml' }, { level: info, marks: '$ml' }, { level: info, marks: '$ml' }, { level: info, marks: '$nl' }, { level: info, marks: '$nl' }, { level: info, marks: '$nl' }, { level: info, marks: '$s' }, { level: info, marks: '$s' }, { level: info, marks: '$s' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }] }
```

```yaml case
name: an empty sort, shuffle and repeat give each bracket no items, with an info at each that is a blank
doenetML: |
    <setup><sort name="so"></sort><shuffle name="sh"></shuffle><list name="z" type="math"/><repeat name="r" for="$z" valueName="v"><math name="m">$v</math></repeat></setup>
    <p><math>($so)</math>|<math>[$so]</math>|<math>{$so}</math>|<math>($so, 7)</math>|<math>{$so, 7}</math>|<math>⟨$so⟩</math>|<math>⟨$so, 7⟩</math></p>
    <p><math>($sh)</math>|<math>[$sh]</math>|<math>{$sh}</math>|<math>($sh, 7)</math>|<math>{$sh, 7}</math>|<math>⟨$sh⟩</math>|<math>⟨$sh, 7⟩</math></p>
    <p><math>($r)</math>|<math>[$r]</math>|<math>{$r}</math>|<math>($r, 7)</math>|<math>{$r, 7}</math>|<math>⟨$r⟩</math>|<math>⟨$r, 7⟩</math></p>
expect: { shows: "＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7", diagnostics: [{ level: info, marks: '$so' }, { level: info, marks: '$so' }, { level: info, marks: '$so' }, { level: info, marks: '$sh' }, { level: info, marks: '$sh' }, { level: info, marks: '$sh' }, { level: info, marks: '$r' }, { level: info, marks: '$r' }, { level: info, marks: '$r' }] }
```

```yaml case
name: a repeat over a list input gives each bracket its iterations' maths, none while the input is empty
doenetML: |
    <mathInput list name="mi"/><setup><repeat name="l" for="$mi" valueName="v"><math name="m">$v</math></repeat></setup>
    <p><math>($l)</math>|<math>[$l]</math>|<math>{$l}</math>|<math>($l, 7)</math>|<math>{$l, 7}</math>|<math>⟨$l⟩</math>|<math>⟨$l, 7⟩</math></p>
expect: { shows: "[] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$l' }] }
steps:
    - { do: typeMath, name: mi, value: "1, 2", expect: { shows: "[1, 2] ( 1, 2 )|[ 1, 2 ]|\\{ 1, 2 \\}|( 1, 2, 7 )|\\{ 1, 2, 7 \\}|\\langle 1, 2 \\rangle|\\langle 1, 2, 7 \\rangle" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "$l"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l"'
```

```yaml case
name: a sequence written in the brackets is its items, none while its length is 0, with the info at the sequence from the load, through a reload
doenetML: |
    <mathInput name="n" prefill="2"/>
    <p><math>(<sequence length="$n"/>)</math>|<math>[<sequence length="$n"/>]</math>|<math>{<sequence length="$n"/>}</math>|<math>(<sequence length="$n"/>, 7)</math>|<math>{<sequence length="$n"/>, 7}</math>|<math>⟨<sequence length="$n"/>⟩</math>|<math>⟨<sequence length="$n"/>, 7⟩</math>|<math format="latex">\left\{<sequence length="$n"/>\right\}</math></p>
    <p><math>{<list/>}</math>|<math>(1, <list/>, 2)</math></p>
expect: { shows: "[2] ( 1, 2 )|[ 1, 2 ]|\\{ 1, 2 \\}|( 1, 2, 7 )|\\{ 1, 2, 7 \\}|\\langle 1, 2 \\rangle|\\langle 1, 2, 7 \\rangle|\\{ 1, 2 \\} \\{ \\}|( 1, 2 )", diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }] }
steps:
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7|\\{ \\} \\{ \\}|( 1, 2 )" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle|\\{ 1 \\} \\{ \\}|( 1, 2 )" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7|\\{ \\} \\{ \\}|( 1, 2 )" } }
    - { do: reload, expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7|\\{ \\} \\{ \\}|( 1, 2 )" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle|\\{ 1 \\} \\{ \\}|( 1, 2 )" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "<sequence length=\"$n\"/>"'
    cells:
        ref: "#5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "<sequence length=\"$n\"/>"'
```

```yaml case
name: a list of no, one or two items among a point's or a vector's coordinates is its items there, and brackets holding only empty lists are a blank point, with an info at each
doenetML: |
    <setup><list name="e" type="math"/><list name="l0"/><list name="l1">1</list><list name="l2">1 2</list></setup>
    <p><point name="P0">($l0, 7)</point>|<vector name="V0">($l0, 7)</vector>|<point name="Q0">($l0)</point>|<point name="R0">($l0, $e)</point>|<point name="S0">(1, $l0, $e, 2)</point>|<math>$P0</math>|<math>$P0.x</math>|<math>($P0.xs)</math>|<number>$P0.numDimensions</number></p>
    <p><point name="P1">($l1, 7)</point>|<vector name="V1">($l1, 7)</vector>|<point name="Q1">($l1)</point>|<point name="R1">($l1, $e)</point>|<point name="S1">(1, $l1, $e, 2)</point>|<math>$P1</math>|<math>$P1.x</math>|<math>($P1.xs)</math>|<number>$P1.numDimensions</number></p>
    <p><point name="P2">($l2, 7)</point>|<vector name="V2">($l2, 7)</vector>|<point name="Q2">($l2)</point>|<point name="R2">($l2, $e)</point>|<point name="S2">(1, $l2, $e, 2)</point>|<math>$P2</math>|<math>$P2.x</math>|<math>($P2.xs)</math>|<number>$P2.numDimensions</number></p>
    <p><point name="P7">(7)</point>|<math>$P7</math>|<number>$P7.numDimensions</number></p>
expect: { shows: "7|7|＿|＿|( 1, 2 )|7|7|7|1 ( 1, 7 )|( 1, 7 )|1|1|( 1, 1, 2 )|( 1, 7 )|1|( 1, 7 )|2 ( 1, 2, 7 )|( 1, 2, 7 )|( 1, 2 )|( 1, 2 )|( 1, 1, 2, 2 )|( 1, 2, 7 )|1|( 1, 2, 7 )|3 7|7|1", diagnostics: [{ level: info, marks: '$l0' }, { level: info, marks: '$l0' }, { level: info, marks: '$e' }] }
```

```yaml case
name: a sequence among a point's coordinates, referenced or written there, is its items as its length changes, or none, with the infos from the load, through a reload
doenetML: |
    <mathInput name="n" prefill="2"/><setup><sequence name="l" length="$n"/><list name="e" type="math"/></setup>
    <p><point name="P">($l, 7)</point>|<vector>($l, 7)</vector>|<point>($l)</point>|<point>($l, $e)</point>|<point>(1, $l, $e, 2)</point>|<math>$P</math>|<math>$P.x</math>|<math>($P.xs)</math>|<number>$P.numDimensions</number></p>
    <p><point name="W">(<sequence length="$n"/>, 7)</point>|<vector>(<sequence length="$n"/>, 7)</vector>|<point>(<sequence length="$n"/>)</point>|<point>(<sequence length="$n"/>, $e)</point>|<point>(1, <sequence length="$n"/>, $e, 2)</point>|<math>$W</math>|<math>$W.x</math>|<math>($W.xs)</math>|<number>$W.numDimensions</number></p>
expect: { shows: "[2] ( 1, 2, 7 )|( 1, 2, 7 )|( 1, 2 )|( 1, 2 )|( 1, 1, 2, 2 )|( 1, 2, 7 )|1|( 1, 2, 7 )|3 ( 1, 2, 7 )|( 1, 2, 7 )|( 1, 2 )|( 1, 2 )|( 1, 1, 2, 2 )|( 1, 2, 7 )|1|( 1, 2, 7 )|3", diagnostics: [{ level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }, { level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$e' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '$e' }] }
steps:
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] 7|7|＿|＿|( 1, 2 )|7|7|7|1 7|7|＿|＿|( 1, 2 )|7|7|7|1" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] ( 1, 7 )|( 1, 7 )|1|1|( 1, 1, 2 )|( 1, 7 )|1|( 1, 7 )|2 ( 1, 7 )|( 1, 7 )|1|1|( 1, 1, 2 )|( 1, 7 )|1|( 1, 7 )|2" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] 7|7|＿|＿|( 1, 2 )|7|7|7|1 7|7|＿|＿|( 1, 2 )|7|7|7|1" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] ( 1, 2, 7 )|( 1, 2, 7 )|( 1, 2 )|( 1, 2 )|( 1, 1, 2, 2 )|( 1, 2, 7 )|1|( 1, 2, 7 )|3 ( 1, 2, 7 )|( 1, 2, 7 )|( 1, 2 )|( 1, 2 )|( 1, 1, 2, 2 )|( 1, 2, 7 )|1|( 1, 2, 7 )|3" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] 7|7|＿|＿|( 1, 2 )|7|7|7|1 7|7|＿|＿|( 1, 2 )|7|7|7|1" } }
    - { do: reload, expect: { shows: "[0] 7|7|＿|＿|( 1, 2 )|7|7|7|1 7|7|＿|＿|( 1, 2 )|7|7|7|1" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] ( 1, 7 )|( 1, 7 )|1|1|( 1, 1, 2 )|( 1, 7 )|1|( 1, 7 )|2 ( 1, 7 )|( 1, 7 )|1|1|( 1, 1, 2 )|( 1, 7 )|1|( 1, 7 )|2" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "$l"'
            - 'no info at "$e"'
            - 'no info at "<sequence length=\"$n\"/>"'
    cells:
        ref: "#4315, #5180, #3798"
        reason: "a point of four coordinates is blank, with an info at the sequence; no info for the empty list"
        fails:
            - 'no info at "length=\"$n\""'
            - 'no info at "$e"'
            - 'unexpected info cells-unsupported at "$l"'
            - 'unexpected info cells-unsupported at "<sequence length=\"$n\"/>"'
```

```yaml case
name: a sequence written in a math is a blank outside brackets and its items in them, and an extend of the paragraph or of the math shows the same, with each diagnostic once at the source
doenetML: |
    <list name="e" type="math"/>
    <p name="p"><math name="A"><sequence length="0"/> + 1</math>|<math name="B">x <sequence length="0"/> y</math>|<math name="C"><sequence length="0"/> <sequence length="2"/></math>|<math name="D">(<sequence length="0"/>, 7)</math>|<math name="E">$e + 1</math>|<math name="F">[<sequence length="0"/>]</math></p>
    <p name="p2" extend="$p"/>
    <repeat name="r" for="1"><math name="A" extend="$p.A"/></repeat>
expect: { shows: "＿ + 1 ⟦⟧|x ＿ y ⟦⟧|＿ ＿ ⟦⟧ ⟦⟧|7|＿ + 1 ⟦⟧|＿ ＿ + 1 ⟦⟧|x ＿ y ⟦⟧|＿ ＿ ⟦⟧ ⟦⟧|7|＿ + 1 ⟦⟧|＿ ＿ + 1", diagnostics: [{ level: error, marks: '<sequence length="0"/>' }, { level: error, marks: '<sequence length="0"/>' }, { level: error, marks: '<sequence length="0"/>' }, { level: error, marks: '<sequence length="2"/>' }, { level: error, marks: '$e' }, { level: info, marks: '<sequence length="0"/>' }] }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<sequence length=\"0\"/>"'
            - 'no error at "<sequence length=\"2\"/>"'
            - 'no error at "$e"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"0\"/>"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"2\"/>"'
            - 'unexpected warning doenet-w0203 at "$e"'
    cells:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: shows'
            - 'no error at "<sequence length=\"0\"/>"'
            - 'no error at "<sequence length=\"2\"/>"'
            - 'no error at "$e"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"0\"/>"'
            - 'unexpected warning doenet-w0203 at "<sequence length=\"2\"/>"'
            - 'unexpected warning doenet-w0203 at "$e"'
```

```yaml case
name: an entry of a list whose value is a list is one coordinate of a point made from the list, and a drag writes only the other
doenetML: |
    <convertSetToList name="k">{1, 2}</convertSetToList><list name="l">$k <math>3</math></list>
    <graph><point name="P">($l)</point><point name="Q">($l, 7)</point></graph><point name="W">($k, 3)</point>
    <p>$P|$Q</p>
expect: { shows: "1, 21, 2, 3 [graph: point, point]( (1, 2), 3 ) ( (1, 2), 3 )|( (1, 2), 3, 7 )" }
steps:
    - { do: drag, name: P, to: [8, 9], expect: { shows: "1, 21, 2, 9 [graph: point, point]( (1, 2), 3 ) ( (1, 2), 9 )|( (1, 2), 9, 7 )" } }
expectedFailures:
    cells:
        ref: "#4534, #4315"
        reason: "a list holding a math whose value is a list in a point's brackets is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<point name=\"P\">($l)</point>"'
            - 'unexpected error cells-unsupported at "<point name=\"Q\">($l, 7)</point>"'
            - "after step 1 (drag): Error: no drag for a <_error>"
```

```yaml case
name: brackets written with left and right hold a list's items as the brackets alone do
doenetML: |
    <setup><list name="l" type="math">1 2</list></setup>
    <p><math format="latex">\left\{$l\right\}</math>|<math format="latex">\left\{$l, 7\right\}</math>|<math format="latex">\left[$l\right]</math>|<math format="latex">\left(7, $l\right)</math>|<math format="latex">\left\langle $l \right\rangle</math>|<math format="latex">\left\{<sequence length="2"/>\right\}</math></p>
expect: { shows: "\\{ 1, 2 \\}|\\{ 1, 2, 7 \\}|[ 1, 2 ]|( 7, 1, 2 )|\\langle 1, 2 \\rangle|\\{ 1, 2 \\}" }
```

```yaml case
name: a list of three, one or no items in angle brackets, in unicode, LaTeX or with left and right, and in a point's or a vector's, is a vector of its items, the item, or a blank with an info
doenetML: |
    <setup><list name="l3" type="math">3 1 3</list><list name="l1" type="math">5</list><list name="l0" type="math"/></setup>
    <p><math>⟨$l3⟩</math>|<math>⟨$l3, 7⟩</math>|<math format="latex">\langle $l3 \rangle</math>|<math format="latex">\langle $l3, 7 \rangle</math>|<math format="latex">\left\langle $l3 \right\rangle</math>|<math format="latex">\left\langle $l3, 7 \right\rangle</math></p>
    <p><math>⟨$l1⟩</math>|<math>⟨$l1, 7⟩</math>|<math format="latex">\langle $l1 \rangle</math>|<math format="latex">\langle $l1, 7 \rangle</math>|<math format="latex">\left\langle $l1 \right\rangle</math>|<math format="latex">\left\langle $l1, 7 \right\rangle</math></p>
    <p><math>⟨$l0⟩</math>|<math>⟨$l0, 7⟩</math>|<math format="latex">\langle $l0 \rangle</math>|<math format="latex">\langle $l0, 7 \rangle</math>|<math format="latex">\left\langle $l0 \right\rangle</math>|<math format="latex">\left\langle $l0, 7 \right\rangle</math></p>
    <graph><point name="P3">⟨$l3, 7⟩</point><vector name="V3">⟨$l3, 7⟩</vector><point name="P1">⟨$l1, 7⟩</point><vector name="V1">⟨$l1, 7⟩</vector><point name="P0">⟨$l0, 7⟩</point><vector name="V0">⟨$l0, 7⟩</vector></graph>
    <p>$P3|$V3|$P1|$V1|$P0|$V0</p>
expect: { shows: "\\langle 3, 1, 3 \\rangle|\\langle 3, 1, 3, 7 \\rangle|\\langle 3, 1, 3 \\rangle|\\langle 3, 1, 3, 7 \\rangle|\\langle 3, 1, 3 \\rangle|\\langle 3, 1, 3, 7 \\rangle 5|\\langle 5, 7 \\rangle|5|\\langle 5, 7 \\rangle|5|\\langle 5, 7 \\rangle ＿|7|＿|7|＿|7 [graph: point, vector, point, vector, point, vector] ( 3, 1, 3, 7 )|( 3, 1, 3, 7 )|( 5, 7 )|( 5, 7 )|7|7", diagnostics: [{ level: info, marks: '$l0' }, { level: info, marks: '$l0' }, { level: info, marks: '$l0' }] }
```

```yaml case
name: a number, a function's formula and a math nested in brackets read an empty list in brackets as no items
doenetML: |
    <setup><list name="l"/></setup>
    <p><number>($l, 7)</number>|<function name="f">{$l, x}</function>|<math>$$f(2)</math>|<math>(<math>($l, 7)</math>, 1)</math></p>
expect: { shows: "7|\\{ x \\}|\\{ 2 \\}|( 7, 1 )" }
```

```yaml case
name: a sequence and a collect of a repeat counted by an input give each bracket their items as the count changes, or none, with an info from the load at each that can be a blank, through reloads
doenetML: |
    <mathInput name="n" prefill="3"/><setup><sequence name="l" length="$n"/><group name="g" hide><repeat for="$s" valueName="v"><math simplify>2$v</math></repeat></group><sequence name="s" length="$n" hide/><collect name="c" from="$g" componentType="math"/></setup>
    <p><math>($l)</math>|<math>[$l]</math>|<math>{$l}</math>|<math>($l, 7)</math>|<math>{$l, 7}</math>|<math>⟨$l⟩</math>|<math>⟨$l, 7⟩</math></p>
    <p><math>($c)</math>|<math>[$c]</math>|<math>{$c}</math>|<math>($c, 7)</math>|<math>{$c, 7}</math>|<math>⟨$c⟩</math>|<math>⟨$c, 7⟩</math></p>
expect: { shows: "[3] ( 1, 2, 3 )|[ 1, 2, 3 ]|\\{ 1, 2, 3 \\}|( 1, 2, 3, 7 )|\\{ 1, 2, 3, 7 \\}|\\langle 1, 2, 3 \\rangle|\\langle 1, 2, 3, 7 \\rangle ( 2, 4, 6 )|[ 2, 4, 6 ]|\\{ 2, 4, 6 \\}|( 2, 4, 6, 7 )|\\{ 2, 4, 6, 7 \\}|\\langle 2, 4, 6 \\rangle|\\langle 2, 4, 6, 7 \\rangle", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }, { level: info, marks: 'length="$n"' }, { level: info, marks: 'length="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] ( 1, 2 )|[ 1, 2 ]|\\{ 1, 2 \\}|( 1, 2, 7 )|\\{ 1, 2, 7 \\}|\\langle 1, 2 \\rangle|\\langle 1, 2, 7 \\rangle ( 2, 4 )|[ 2, 4 ]|\\{ 2, 4 \\}|( 2, 4, 7 )|\\{ 2, 4, 7 \\}|\\langle 2, 4 \\rangle|\\langle 2, 4, 7 \\rangle" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle 2|2|\\{ 2 \\}|( 2, 7 )|\\{ 2, 7 \\}|2|\\langle 2, 7 \\rangle" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle 2|2|\\{ 2 \\}|( 2, 7 )|\\{ 2, 7 \\}|2|\\langle 2, 7 \\rangle" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7" } }
    - { do: reload, expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle 2|2|\\{ 2 \\}|( 2, 7 )|\\{ 2, 7 \\}|2|\\langle 2, 7 \\rangle" } }
    - { do: reload, expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle 2|2|\\{ 2 \\}|( 2, 7 )|\\{ 2, 7 \\}|2|\\langle 2, 7 \\rangle" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "$l"'
            - 'no info at "$c"'
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l"'
            - 'no info at "$c"'
            - 'no info at "length=\"$n\""'
```

```yaml case
name: an empty sort or shuffle in braces in a math adds no entry
doenetML: <p>[<math>{<sort/>, 7}</math>|<math>(<shuffle/>, 7, 8)</math>]</p>
expect: { shows: "[\\{ 7 \\}|(7, 8)]" }
```

```yaml case
principle: [VALUES-2.7, LISTS-2.9]
name: a list of texts in brackets in a math is its texts read as maths
doenetML: <setup><list name="tl" type="text"><text>1</text> <text>abc</text><text>3x</text></list></setup><p><math>($tl)</math>|<text>$tl</text></p>
expect: { shows: "(1, a b c, 3 x)|1, abc, 3x" }
expectedFailures:
    cells:
        ref: "#4279"
        reason: "a text in a math is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math>($tl)</math>"'
```

```yaml case
name: in a repeat, a group, a conditional and a select, brackets holding an empty list are as anywhere
doenetML: |
    <setup><list name="e"/></setup>
    <p><repeat for="1 2" valueName="v">[<math>{$e, $v}</math> <math>($e)</math>]</repeat> <group><math>($e, 7)</math></group> <conditionalContent condition="true"><math>[$e]</math></conditionalContent> <select><option><math>{$e}</math></option></select></p>
expect: { shows: '[\{1\} ＿], [\{2\} ＿] 7 ＿ \{ \}', diagnostics: [{ level: info, marks: $e }, { level: info, marks: $e }] }
```

### LISTS-2.10: a list of points takes vectors, and a list of vectors takes points

**Rule.** Every list of points takes vectors, and every list of vectors takes points, entry by
entry, as `<point>` and `<vector>` do: from a child, a reference, an index or a whole list. A vector
becomes the point at its displacement (not its head); a point becomes the vector from the origin
to it. A change goes back through the same conversion. A `<list>` with no `type` holding both
points and vectors is an error at load, which suggests writing `type="point"` or `type="vector"`.
A vector's head is `$v.head`.

**Examples.**

| Written                                                                    | Result                                                       |
| -------------------------------------------------------------------------- | ------------------------------------------------------------ |
| `<vector name="v" tail="(1,1)" head="(3,4)"/><list type="point">$v</list>` | shows `(2, 3) (2, 3)`                                        |
| `<point name="P">(3,4)</point><list type="vector">$P</list>`               | shows `(3, 4) (3, 4)`                                        |
| `<list><point>(1,2)</point><vector>(3,4)</vector></list>`                  | shows an error box; an error at the `<list>` (today `e0076`) |

**Related.** LISTS-2.5, LISTS-2.8, REFERENCES-2.2.

**Status.** Known violations: #2824 (a whole list of points written in a list of vectors is refused,
with a warning).

**Cases.**

```yaml case
name: a vector in a list of points is the point at its displacement
doenetML: <vector name="v" tail="(1,1)" head="(3,4)"/><list type="point">$v</list>
expect: { shows: "(2, 3) (2, 3)" }
```

```yaml case
name: a point in a list of vectors
doenetML: <point name="P">(3,4)</point><list type="vector">$P</list>
expect: { shows: "(3, 4) (3, 4)" }
```

```yaml case
name: a polygon's vertices written as vectors are the points at their displacements, and a drag runs back through them
doenetML: |
    <math name="m" fixed>(-3,2)</math>
    <graph>
      <point name="P">(2,1)</point>
      <polygon name="pg" vertices="$v1 $v2 $v3"/>
      <vector name="v1">2(2,-3)+(3,4)</vector>
      <vector name="v2">3$P</vector>
      <vector name="v3">$P+2$m</vector>
    </graph>
expect:
    renders:
        pg: { vertices: [[7, -2], [6, 3], [-4, 5]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [3, 5]
      expect:
          renders:
              pg: { vertices: [[3, 5], [6, 3], [-4, 5]] }
              v1: { tail: [0, 0], head: [3, 5] }
    - do: drag
      name: pg
      part: 2
      to: [-9, -6]
      expect:
          renders:
              P: { coords: [-3, -2] }
              pg: { vertices: [[3, 5], [-9, -6], [-9, 2]] }
    - do: drag
      name: pg
      part: 3
      to: [-3, 1]
      expect:
          renders:
              P: { coords: [3, -3] }
              pg: { vertices: [[3, 5], [9, -9], [-3, 1]] }
```

```yaml case
name: points and vectors with no type are an error
doenetML: <list><point>(1,2)</point><vector>(3,4)</vector></list>
expect:
    shows: ⟦e0076⟧
    diagnostics:
        - level: error
          marks: <list><point>(1,2)</point><vector>(3,4)</vector></list>
          code: doenet-e0076
```

### LISTS-2.11: a list is one-dimensional: what would make a list of lists is an error

**Rule.** A list written directly in a list is joined into it (`<list>$a 3</list>`), and a
`<group>` of several is one item. The forms that would make a list of lists, as an item of a
`<list>`, a `<sort>` or a `<shuffle>`, written or by reference, are an error at load, marked at
the item. The item shows `＿`, and the error box follows the list (DIAGNOSTICS-2.5):

- a `<group>` holding one list or other collection (`<group>$l</group>`, `<group>$r</group>`, a
  selection of several);
- a `<group>` holding text the list would split into several entries (`<group>a, b, c</group>`);
- a collection each of whose items holds one collection: `<list>$r</list>` of a repeat whose
  iterations each hold a repeat or a list, and likewise picks. (A `<collect>` of lists is an error of
  its own: `collect.component-type`);
- a `<group>` of several components as an item of a list whose `type` converts its entries (a
  value type, `point`, `vector` or `interval`: LISTS-2.8). Read as one entry or as several, its
  meaning would change once a group is kept whole. In a list with no `type`, or with
  `type="content"`, a group of several stays one content item. A `<conditionalContent>` whose
  case shows several components, or text the list would split into several entries, and a repeat
  whose iterations each make several, as an item of a list whose `type` converts its entries, are
  errors too: each is one item (LISTS-2.5, LISTS-1.1), and the way to write it is a
  `<conditionalContent>` around whole lists, or a repeat of one component.

The message says lists of lists aren't supported yet, and to write the list, or the values,
without the `<group>`.
Two-dimensional data is a repeat, or groups of several named components (`$l[2].x`).

**Examples.**

| Written                                                                                                                            | Result                                                                |
| ---------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| `<list name="a">1 2</list><list>$a 3</list>`                                                                                       | shows `1, 2 1, 2, 3`                                                  |
| `<list><group><list>a, b</list></group><group><list>c, d</list></group></list><p>c</p>`                                            | shows `＿, ＿`, two error boxes, then `c`; an error at each `<group>` |
| `<list><group>a, b, c</group></list>`                                                                                              | shows `＿` and an error box; an error at the `<group>`                |
| `<repeat name="r" for="1 2" valueName="i"><repeat for="3 4" valueName="j"><number>$i+$j</number></repeat></repeat><list>$r</list>` | shows `4, 5, 5, 6 ＿`, then an error box; an error at `$r`            |
| `<list type="math"><group><math>1</math><math>x</math></group></list>`                                                             | shows `＿` and an error box; an error at the `<group>`                |
| `<list name="l"><group><math>1</math><math>x</math></group></list><list type="math">$l</list>`                                     | shows `1 x ＿`, then an error box; an error at `$l`                   |
| `<list name="l"><group><math>1</math><math>x</math></group></list><p>$l.numItems</p>`                                              | shows `1 x 1`: one content item                                       |

**Why.** Joining a list inside a group would surprise whoever meant two dimensions, and treating it
as one item would decide a question not decided yet. As errors, nothing relies on either.

**Related.** LISTS-2.3, LISTS-2.4, LISTS-2.5, LISTS-2.8, LISTS-1.8, DIAGNOSTICS-2.5.

**Status.** Known violations: #4305 (the JavaScript core spreads a `<conditionalContent>` with a
case of several into entries of a typed list), #2847 (these forms are joined, with no error, in a
`<list>`, a `<sort>` or a `<shuffle>`; in a list with a `type`, a group of several is read as
separate entries, also through a list that holds it), #3163 (the cells core: a reference to a group,
a repeat or a selection of several, in a list with no `type`, is an error, not a content item; and a
`<group>` holding a `<sequence>` or a `<selectFromSequence>`, beside other items, is an error at the
list, as items of two types, not at the group). Open: #2846 (two-dimensional lists: a `<group>` kept
whole as one item).

**Cases.**

```yaml case
name: a list written in a list is joined
doenetML: <list name="a">1 2</list><list>$a 3</list>
expect: { shows: "1, 2 1, 2, 3" }
```

```yaml case
name: a group holding a list, as an item, is an error
doenetML: <list><group><list>a, b</list></group><group><list>c, d</list></group></list><p>c</p>
expect:
    shows: ＿, ＿ ⟦⟧ ⟦⟧ c
    diagnostics:
        - { level: error, marks: "<group><list>a, b</list></group>" }
        - { level: error, marks: "<group><list>c, d</list></group>" }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group><list>a, b</list></group>"'
            - 'after the load: no error at "<group><list>c, d</list></group>"'
```

```yaml case
name: a group holding a list by reference, as an item, is an error
doenetML: <list name="l">1 2</list><list><group>$l</group> 3</list><p>c</p>
expect:
    shows: 1, 2 ＿, 3 ⟦⟧ c
    diagnostics:
        - { level: error, marks: <group>$l</group> }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group>$l</group>"'
```

```yaml case
name: a group holding a repeat, as an item, is an error
doenetML: <repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat><list><group>$r</group> 3</list>
expect:
    shows: 1, 2 ＿, 3 ⟦⟧
    diagnostics:
        - { level: error, marks: <group>$r</group> }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group>$r</group>"'
```

```yaml case
name: a group holding a selection of several, as an item, is an error
doenetML: <list><group><select numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></group> 3</list>
expect:
    shows: ＿, 3 ⟦⟧
    diagnostics:
        - {
              level: error,
              marks: <group><select numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select></group>,
          }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group><select numToSelect=\"2\"><'
```

```yaml case
name: a group of text that would split, as an item, is an error
doenetML: <list><group>a, b, c</group></list>
expect:
    shows: ＿ ⟦⟧
    diagnostics:
        - { level: error, marks: "<group>a, b, c</group>" }
expectedFailures:
    js:
        ref: "#2847"
        reason: "split and joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group>a, b, c</group>"'
```

```yaml case
name: an item after a group of text that would split survives
doenetML: <list><group>a, b, c</group> d</list>
expect:
    shows: ＿, d ⟦⟧
    diagnostics:
        - { level: error, marks: "<group>a, b, c</group>" }
expectedFailures:
    js:
        ref: "#2847"
        reason: "split and joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group>a, b, c</group>"'
```

```yaml case
name: a list of a repeat of repeats is an error
doenetML: <repeat name="r" for="1 2" valueName="i"><repeat for="3 4" valueName="j"><number>$i+$j</number></repeat></repeat><list>$r</list><p>c</p>
expect:
    shows: 4, 5, 5, 6 ＿ ⟦⟧ c
    diagnostics:
        - { level: error, marks: $r }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$r"'
```

```yaml case
name: a list of a repeat whose iterations each hold a list is an error
doenetML: <repeat name="r" for="1 2" valueName="v"><list>$v 9</list></repeat><list>$r</list><p>c</p>
expect:
    shows: 1, 9, 2, 9 ＿ ⟦⟧ c
    diagnostics:
        - { level: error, marks: $r }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$r"'
```

```yaml case
name: a repeat of repeats written in a list is an error
doenetML: <list><repeat for="1 2" valueName="i"><repeat for="3 4" valueName="j"><number>$i+$j</number></repeat></repeat></list><p>c</p>
expect:
    shows: ＿ ⟦⟧ c
    diagnostics:
        - {
              level: error,
              marks: '<repeat for="1 2" valueName="i"><repeat for="3 4" valueName="j"><number>$i+$j</number></repeat></repeat>',
          }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<repeat for=\"1 2\" valueName=\"i\"><'
```

```yaml case
name: a list of picks that each hold a list is an error
doenetML: <setup><select name="s" numToSelect="2"><option><list>1 2</list></option><option><list>3 4</list></option></select></setup><list>$s</list><p>c</p>
expect:
    shows: ＿ ⟦⟧ c
    diagnostics:
        - { level: error, marks: $s }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$s"'
```

```yaml case
name: a group holding a list, as an item of a sort, is an error
doenetML: <sort><group><list>3 1</list></group></sort><p>c</p>
expect:
    shows: ＿ ⟦⟧ c
    diagnostics:
        - { level: error, marks: <group><list>3 1</list></group> }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined and sorted, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group><list>3 1</list></group>"'
```

```yaml case
name: groups holding lists, as items of a shuffle, are errors
doenetML: <shuffle><group><list>1 2</list></group><group><list>3 4</list></group></shuffle><p>c</p>
expect:
    shows: ＿, ＿ ⟦⟧ ⟦⟧ c
    diagnostics:
        - { level: error, marks: <group><list>1 2</list></group> }
        - { level: error, marks: <group><list>3 4</list></group> }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined and shuffled, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group><list>1 2</list></group>"'
            - 'after the load: no error at "<group><list>3 4</list></group>"'
```

```yaml case
name: a group of several, as an item of a list with a value type, is an error
doenetML: <list type="math"><group><math>1</math><math>x</math></group></list><p>c</p>
expect:
    shows: ＿ ⟦⟧ c
    diagnostics:
        - { level: error, marks: <group><math>1</math><math>x</math></group> }
expectedFailures:
    js:
        ref: "#2847"
        reason: "read as two entries, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group><math>1</math><math>x</math></'
```

```yaml case
name: a group of several by reference, in a list of points, is an error
doenetML: <group name="g"><math>1</math><math>2</math></group><list type="point">$g</list><p>c</p>
expect:
    shows: 1 2 ＿ ⟦⟧ c
    diagnostics:
        - { level: error, marks: $g }
expectedFailures:
    js:
        ref: "#2847"
        reason: "read as two entries, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$g"'
```

```yaml case
name: a list holding a group of several, by reference in a list with a value type, is an error
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><list type="math">$l</list><p>c</p>
expect:
    shows: 1 x ＿ ⟦⟧ c
    diagnostics:
        - { level: error, marks: $l }
expectedFailures:
    js:
        ref: "#2847"
        reason: "read as two entries, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$l"'
```

```yaml case
name: a group of several in a list with no type is one content item
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><p>$l.numItems</p>
expect: { shows: 1 x 1 }
```

```yaml case
name: a group of several in a list of content is one content item
doenetML: <list name="l" type="content"><group><math>1</math><math>x</math></group></list><p>$l.numItems</p>
expect: { shows: 1 x 1 }
```

```yaml case
principle: LISTS-2.3
name: an index into a list holding a group of several reads the group
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><p>$l[1]</p>
expect: { shows: 1 x 1 x }
```

```yaml case
name: a repeat over a list holding a group of several has one iteration, the group
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><repeat name="r" for="$l" valueName="v"><p>$v</p></repeat><p>$r.numItems</p>
expect: { shows: 1 x 1 x 1 }
```

```yaml case
name: a list holding a group of several, written in a list with no type, adds one item to it
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><setup><list name="m">$l $l</list></setup><p>$m.numItems</p>
expect: { shows: 1 x 2 }
```

```yaml case
name: a shuffle of a list holding a group of several keeps the group whole
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><shuffle name="s">$l</shuffle><p>$s.numItems</p>
variants: [1, 2]
expect: { shows: 1 x 1 x 1 }
```

```yaml case
name: text a list would split, in a conditional's case, or a repeat whose iterations each make several, among a typed list's items is an error at it
doenetML: |
    <booleanInput name="b"/>
    <p><list name="nl" type="number">1 <conditionalContent><case condition="$b">2 3</case></conditionalContent> 4</list></p>
    <p name="ptl"><list name="tl" type="text">p <conditionalContent><case condition="$b">c</case><else>c</else></conditionalContent> d</list></p>
    <p><list name="tr" type="text">x <repeat for="u v" valueName="w"><text>$w</text> q</repeat> y</list></p>
    <textInput name="tt" bindValueTo="$tl[2]"/>
expect:
    shows: "[false]\n1, ＿, 4⟦⟧\np, c, d\nx, ＿, y⟦⟧\n[c]"
    showsOf: [{ name: ptl, shows: "p, c, d" }]
    diagnostics:
        - { level: error, marks: <conditionalContent><case condition="$b">2 3</case></conditionalContent> }
        - { level: error, marks: <repeat for="u v" valueName="w"><text>$w</text> q</repeat> }
steps:
    - do: typeText
      name: tt
      value: "X"
      expect:
          shows: "[false]\n1, ＿, 4⟦⟧\np, X, d\nx, ＿, y⟦⟧\n[X]"
          showsOf: [{ name: ptl, shows: "p, X, d" }]
          diagnostics:
                - { level: error, marks: <conditionalContent><case condition="$b">2 3</case></conditionalContent> }
                - { level: error, marks: <repeat for="u v" valueName="w"><text>$w</text> q</repeat> }
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true]\n1, ＿, 4⟦⟧\np, c, d\nx, ＿, y⟦⟧\n[c]"
          showsOf: [{ name: ptl, shows: "p, c, d" }]
          diagnostics:
                - { level: error, marks: <conditionalContent><case condition="$b">2 3</case></conditionalContent> }
                - { level: error, marks: <repeat for="u v" valueName="w"><text>$w</text> q</repeat> }
    - do: typeText
      name: tt
      value: "Y"
      expect:
          shows: "[true]\n1, ＿, 4⟦⟧\np, Y, d\nx, ＿, y⟦⟧\n[Y]"
          showsOf: [{ name: ptl, shows: "p, Y, d" }]
          diagnostics:
                - { level: error, marks: <conditionalContent><case condition="$b">2 3</case></conditionalContent> }
                - { level: error, marks: <repeat for="u v" valueName="w"><text>$w</text> q</repeat> }
    - do: reload
      expect:
          shows: "[true]\n1, ＿, 4⟦⟧\np, Y, d\nx, ＿, y⟦⟧\n[Y]"
          showsOf: [{ name: ptl, shows: "p, Y, d" }]
          diagnostics:
                - { level: error, marks: <conditionalContent><case condition="$b">2 3</case></conditionalContent> }
                - { level: error, marks: <repeat for="u v" valueName="w"><text>$w</text> q</repeat> }
    - do: setBoolean
      name: b
      value: false
      expect:
          shows: "[false]\n1, ＿, 4⟦⟧\np, X, d\nx, ＿, y⟦⟧\n[X]"
          showsOf: [{ name: ptl, shows: "p, X, d" }]
          diagnostics:
                - { level: error, marks: <conditionalContent><case condition="$b">2 3</case></conditionalContent> }
                - { level: error, marks: <repeat for="u v" valueName="w"><text>$w</text> q</repeat> }
expectedFailures:
    js:
        ref: "#4305"
        reason: "the case's text and the repeat's iterations are spread into entries, with no error"
        fails:
            - "after the load: shows"
            - "after the load: no error"
            - "after step 1 (typeText): shows"
            - "after step 1 (typeText): no error"
            - "after step 2 (setBoolean): shows"
            - "after step 2 (setBoolean): no error"
            - "after step 3 (typeText): shows"
            - "after step 3 (typeText): no error"
            - "after step 4 (reload): shows"
            - "after step 4 (reload): no error"
            - "after step 5 (setBoolean): shows"
            - "after step 5 (setBoolean): no error"
```

```yaml case
principle: [LISTS-1.3, LISTS-1.2]
name: a list, a select of several and a collect written in a list give their entries one by one, and an entry of a list of texts is a text there
doenetML: |
    <list name="t" type="text">x y</list>
    <p><list name="l3">1 <list>2, 3</list> 4</list> | <list><list type="text">a b</list> c</list> | <list>$t[2] red</list> | <list name="l4"><select numToSelect="2"><option><math>1</math></option><option><math>1</math></option></select> <collect from="$l3" componentType="math"/> 5</list> | $l4.numItems</p>
expect: { shows: "x, y 1, 2, 3, 4 | a, b, c | y, red | 1, 1, 1, 2, 3, 4, 5 | 7" }
```

```yaml case
name: a group holding one list and a setup or a comment, as an item of a list, is an error, written or by reference
principle: [LISTS-2.11, LISTS-2.4]
doenetML: |
    <list name="gs"><group><list name="a" type="math">1 2</list><setup><number name="k">3</number></setup></group></list>
    <group name="g"><list name="b" type="math">1 2</list><setup><number name="k2">3</number></setup></group><list name="rg">$g</list>
    <list name="gc"><group> <!-- a comment --> <list name="d" type="math">1 2</list> </group></list>
expect:
    shows: "＿ ⟦⟧ 1, 2 ＿ ⟦⟧ ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: '<group><list name="a" type="math">1 2</list><setup><number name="k">3</number></setup></group>' }
        - { level: error, marks: $g }
        - { level: error, marks: '<group> <!-- a comment --> <list name="d" type="math">1 2</list> </group>' }
expectedFailures:
    js:
        ref: "#2847"
        reason: "joined, with no error"
        fails:
            - "after the load: shows"
            - 'no error at "<group><list name=\"a\" type=\"math\">1 2</list><setup><'
            - 'no error at "$g"'
            - 'no error at "<group> <!-- a comment --> <list name=\"d\" type=\"math\">1 '
```

```yaml case
name: in a list of maths, a reference to an extend of a group that adds a second math, or to a group of a math and a coordinate, is an error at it
principle: PLACEMENT-1.2
doenetML: |
    <setup><point name="P">(1,2)</point><group name="g"><math>1</math></group><group name="h" extend="$g"><math>2</math></group><group name="k"><math>1</math>$P.x</group></setup>
    <p name="p">[<list type="math">$h</list>] [<list type="math">$k</list>]</p>
expect: { showsOf: [{ name: p, shows: "[＿⟦⟧] [＿⟦⟧]" }], diagnostics: [{ level: error, marks: $h }, { level: error, marks: $k }] }
expectedFailures:
    js:
        ref: "#2847"
        reason: "each group is read as two entries, with no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$h"'
            - 'after the load: no error at "$k"'
```

```yaml case
name: in a list of numbers, a group of an integer and a number, or in a list of maths, one of a math and a text, by reference, is an error at it
doenetML: |
    <setup><group name="g"><integer>3</integer><number>0.5</number></group><group name="h"><math>1</math><text>t</text></group></setup>
    <p name="p">[<list type="number">$g</list>] [<list type="math">$h</list>]</p>
expect: { showsOf: [{ name: p, shows: "[＿⟦⟧] [＿⟦⟧]" }], diagnostics: [{ level: error, marks: $g }, { level: error, marks: $h }] }
expectedFailures:
    js:
        ref: "#2847"
        reason: "each group is read as two entries, with no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$g"'
            - 'after the load: no error at "$h"'
```

```yaml case
name: in a list of maths, a reference to an iteration of two maths is an error at it
doenetML: |
    <repeat name="r" for="1 2" valueName="v"><math>$v</math><math>2</math></repeat>
    <p name="p">[<list type="math">$r[2]</list>]</p>
expect: { showsOf: [{ name: p, shows: "[＿⟦⟧]" }], diagnostics: [{ level: error, marks: '$r[2]' }] }
expectedFailures:
    js:
        ref: "#2847"
        reason: "the iteration is read as two entries, with no error"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$r[2]"'
```

```yaml case
name: a list of maths copied from a group, or an iteration, of a math and a text is an error at the list
principle: COPIES-2.2
doenetML: |
    <setup><group name="g"><math>1</math><text>t</text></group><repeat name="r" for="1 2" valueName="v"><math>$v</math><text>t</text></repeat></setup>
    <p name="p"><list type="math" copy="$g"/>|<list type="math" copy="$r[1]"/></p>
expect: { showsOf: [{ name: p, shows: "⟦⟧|⟦⟧" }], diagnostics: [{ level: error, marks: '<list type="math" copy="$g"/>' }, { level: error, marks: '<list type="math" copy="$r[1]"/>' }] }
```

```yaml case
name: a list of maths copied from an extend of a group that adds a text, or from a group of a math, a text and a coordinate, is an error at the list
principle: [COPIES-2.2, PLACEMENT-1.2]
doenetML: |
    <setup><point name="P">(1,2)</point><group name="g"><math>1</math></group><group name="h" extend="$g"><text>q</text></group><group name="k"><math>1</math><text>a</text>$P.x</group></setup>
    <p name="p">[<list type="math" copy="$h"/>]</p><p name="q">[<list type="math" copy="$k"/>]</p>
expect: { showsOf: [{ name: p, shows: "[⟦⟧]" }, { name: q, shows: "[⟦⟧]" }], diagnostics: [{ level: error, marks: '<list type="math" copy="$h"/>' }, { level: error, marks: '<list type="math" copy="$k"/>' }] }
```

### LISTS-1.9: an operator on one value, given a list, applies to each entry

**Rule.** An operator that takes one value (`<floor>`, `<ceil>`, `<abs>`, `<round>`, `<sign>`, …),
given a list, applies to each entry and gives a list of the results, in order, which an index
reads. Given lists of different lengths where it combines them entry by entry, an operator is an
error at load when the lengths are known from the DoenetML.

**Examples.**

| Written                                                               | Result                          |
| --------------------------------------------------------------------- | ------------------------------- |
| `<list name="l">1.5 2.5 -3.2</list><p><floor>$l</floor></p>`          | shows `1.5, 2.5, -3.2 1, 2, -4` |
| `<p><abs><list>-1 2</list></abs></p>`                                 | shows `1, 2`                    |
| `<list name="l">1.5 2.5</list><floor name="f">$l</floor><p>$f[2]</p>` | shows `1.5, 2.5 1, 2 2`         |

**Exceptions.** A list read where one value is read, as in a `<math>`, is a type mismatch: LISTS-1.7.

**Why.** Applying a function to each entry is what an author means by it, and it saves a repeat
for every list.

**Related.** LISTS-1.7, LISTS-1.2, LISTS-2.3.

**Status.** Known violations: #1954 (on the JavaScript core an operator given a list applies to the
list as one value, `⌊1.5, 2.5, -3.2⌋`, and an index into it names nothing; on the cells core it is
an error).

**Cases.**

```yaml case
name: an operator on one value applies to each entry of a list
doenetML: <list name="l">1.5 2.5 -3.2</list><p><floor>$l</floor></p>
expect: { shows: "1.5, 2.5, -3.2 1, 2, -4" }
expectedFailures:
    js:
        ref: "#1954"
        reason: "the floor applies to the list as one value: ⌊1.5, 2.5, -3.2⌋"
        fails:
            - "after the load: shows"
```

```yaml case
name: an operator on a list written in it
doenetML: <p><abs><list>-1 2</list></abs></p>
expect: { shows: "1, 2" }
expectedFailures:
    js:
        ref: "#1954"
        reason: "the abs applies to the list as one value: |-1, 2|"
        fails:
            - "after the load: shows"
    cells:
        ref: "#1954"
        reason: "an error: a <list> inside an <abs> is unsupported"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<abs><list>-1 2</list></abs>"'
```

```yaml case
name: an index reads an entry of an operator's list
doenetML: <list name="l">1.5 2.5</list><floor name="f">$l</floor><p>$f[2]</p>
expect: { shows: "1.5, 2.5 1, 2 2" }
expectedFailures:
    js:
        ref: "#1954"
        reason: "the floor applies to the list as one value, ⌊1.5, 2.5⌋; $f[2] is a blank with w0100"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected warning doenet-w0100 at "$f[2]"'
```

### LISTS-2.12: `<searchSorted>` and `<indexOf>` give `0` for a target that has no place

**Rule.** `<searchSorted>` gives the place a target would take among the sorted items, and
`<indexOf>` the place of the target among the items, both counted from 1. A target that has no
place gives `0`: for `<indexOf>`, one that isn't among the items; for `<searchSorted>`, one that
takes no part in the ordering, such as a symbol among numbers. A `<searchSorted>` target written in
the DoenetML that can never have a place is a warning at load, at `target`. A target of either tag
that doesn't parse (`x²`) is one error, at `target` (TYPES-2.6, DIAGNOSTICS-2.8), and gives `0`:
having no place follows from that one cause (DIAGNOSTICS-2.4).

**Examples.**

| Written                                                                                    | Result                                    |
| ------------------------------------------------------------------------------------------ | ----------------------------------------- |
| `<p><searchSorted target="4">1 3 5</searchSorted> <indexOf target="3">1 3 5</indexOf></p>` | shows `3 2`                               |
| `<p><searchSorted target="x">1 3 5</searchSorted></p>`                                     | shows `0`, with a warning at `target="x"` |
| `<p><indexOf target="x">1 3 5</indexOf></p>`                                               | shows `0`                                 |

**Exceptions.** A `<sort>` of a value that takes no part in the ordering: LISTS-2.5.

**Related.** LISTS-2.5, LISTS-1.2.

**Status.** Known violation: #1965 (the JavaScript core: `<searchSorted>` gives such a target a
place, past the end, with no warning).

**Cases.**

```yaml case
name: searchSorted and indexOf count places from 1
doenetML: <p><searchSorted target="4">1 3 5</searchSorted> <indexOf target="3">1 3 5</indexOf></p>
expect: { shows: 3 2 }
```

```yaml case
name: a searchSorted target that takes no part in the ordering gives 0, with a warning
doenetML: <p><searchSorted target="x">1 3 5</searchSorted></p>
expect:
    shows: "0"
    diagnostics:
        - { level: warning, marks: target="x" }
expectedFailures:
    js:
        ref: "#1965"
        reason: "shows 4, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "target=\"x\""'
```

```yaml case
name: an indexOf target that isn't among the items gives 0
doenetML: <p><indexOf target="x">1 3 5</indexOf></p>
expect: { shows: "0" }
```

---

## List entries

### LISTS-1.4: a list entry stands for the component it came from

**Rule.** An entry of a list, a `<collect>`, a `<sort>` or a `<shuffle>` stands for the component
it came from: its value, its label, `fixed`, `draggable`, its display settings (a display setting
the list writes decides over what the value brings, but not over one written on the item itself,
LISTS-1.5), its own `styleNumber` and its own `hide` (LISTS-1.5). A property of a component, such as `$line.point1`, is a value, not
a component, so it has no label of its own (PROPERTIES-1.1).

**Examples.**

| Written                                                                                                                       | Result                     |
| ----------------------------------------------------------------------------------------------------------------------------- | -------------------------- |
| `<list name="l" type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><p>$l[1].styleNumber $l[1].x</p>` | shows `(1, 2), (3, 4) 3 1` |
| `<list name="l"><point fixed>(1,2)</point></list><p>$l[1].fixed</p>`                                                          | shows `(1, 2) true`        |

**Related.** LISTS-1.5, LISTS-2.6, LISTS-2.7, PROPERTIES-1.1.

**Status.** Known violations: #3844 (the cells core: a tag made from an entry isn't fixed as the
entry's source is), #3949 (the JavaScript core: no info where an entry may not be there), #5312
(both cores: a label typed through an extend of an entry doesn't reach the entry's point), #5308,
#5310 and #5311 (the cells core: an entry written as text has another entry's settings, a copy of an
entry stays linked to the list, and an attribute on an extend of an entry is refused).

**Cases.**

```yaml case
name: an entry has its source's style and value
doenetML: <list name="l" type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><p>$l[1].styleNumber $l[1].x</p>
expect:
    shows: "(1, 2), (3, 4) 3 1"
    diagnostics:
        - { level: info, marks: styleNumber="3", code: doenet-i0067 }
```

```yaml case
name: an entry has its source's fixed
doenetML: <list name="l"><point fixed>(1,2)</point></list><p>$l[1].fixed</p>
expect: { shows: "(1, 2) true" }
```

```yaml case
principle: LISTS-1.5
name: an entry has its source's anchor, draggable and fixed, and a fixed list's fixed fills in its entries'
doenetML: |
    <list name="nl" type="number"><number anchor="(1,2)" draggable="false" fixed>5</number> 3</list>
    <number name="n" anchor="(3,4)">5</number>
    <list name="nlFixed" type="number" fixed>$n 3</list>
expect:
    references:
        - { ref: "$nl[1].anchor", value: "(1,2)" }
        - { ref: "$nl[1].draggable", value: false }
        - { ref: "$nl[1].fixed", value: true }
        - { ref: "$nl[2].fixed", value: false }
        - { ref: "$nlFixed[1].anchor", value: "(3,4)" }
        - { ref: "$nlFixed[1].fixed", value: true }
        - { ref: "$nlFixed[2].fixed", value: true }
        - { ref: "$n.fixed", value: false }
expectedFailures:
    cells:
        ref: "#3508"
        reason: "a number's anchor, read as a point, has no coordinates (`$n.anchor` too)"
        fails:
            - 'after the load: $nl[1].anchor is'
            - 'after the load: $nlFixed[1].anchor is'
```

```yaml case
name: a collected input is the input, not its value, by reference too
doenetML: |
    <group name="g"><mathInput name="a" prefill="x"/><textInput name="b" prefill="hello"/><booleanInput name="c"/><math>2$a</math><text>$b there</text><boolean>not $c</boolean></group>
    <p><collect name="ci" from="$g" componentType="textInput"/></p>
    <p><collect from="$g" componentType="booleanInput"/></p>
    <p>$ci</p>
    <p>$g</p>
expect: { shows: "[x] [hello] [false] 2 x hello there true [hello] [false] [hello] [x] [hello] [false] 2 x hello there true" }
steps:
    - do: typeText
      name: "ci[1]"
      value: bye
      expect: { shows: "[x] [bye] [false] 2 x bye there true [bye] [false] [bye] [x] [bye] [false] 2 x bye there true" }
```

```yaml case
name: a collected button does what its source does, with the index in its target
doenetML: |
    <list name="m" type="number">11 22 33 44</list>
    <section name="s">
      <repeatForSequence from="2" to="3" valueName="i">
        <updateValue target="$m[$i]" newValue="99" type="number"/>
      </repeatForSequence>
    </section>
    <collect from="$s" componentType="updateValue" name="c"/>
    <p name="pm">$m</p>
expect:
    showsOf: [{ name: pm, shows: "11, 22, 33, 44" }]
steps:
    - do: click
      name: "c[1]"
      expect: { showsOf: [{ name: pm, shows: "11, 99, 33, 44" }] }
    - do: click
      name: "c[2]"
      expect: { showsOf: [{ name: pm, shows: "11, 99, 99, 44" }] }
```

```yaml case
principle: [LISTS-2.3, LISTS-2.7]
name: "a collected entry has its source's properties and hide; the collect has its own"
doenetML: |
    <section name="s">
      <math styleNumber="2" anchor="(1,2)">x</math>
      <text hide>a</text>
      <text>b</text>
    </section>
    <collect name="c" componentType="math" from="$s" />
    <p>$c[1].styleNumber $c[1].anchor $c[1].text</p>
    <p>$c.styleNumber</p>
    <collect name="ct" componentType="text" from="$s" />
    <p>[$ct]</p>
    <p>[$ct[1]] [$ct[2]] $ct.hide $ct[1].hidden</p>
    <collect name="ct2" componentType="text" from="$s" hide="false" />
    <p>[$ct2] [$ct2[1]]</p>
expect:
    shows: "x b x 2 (1, 2) x ⟦w0200⟧ b [b] [] [b] false true b [b] []"
    diagnostics:
        - { level: error, marks: $c.styleNumber, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$c.styleNumber"'
            - 'after the load: unexpected warning doenet-w0200 at "$c.styleNumber"'
```

```yaml case
principle: [INHERITANCE-1.3, INHERITANCE-2.4]
name: "an extend of a collected vector takes its source's label and draggables, and a drag respects them"
doenetML: |
    <graph name="g">
      <vector name="a" headDraggable="false"><label>u</label>(1,2)</vector>
      <vector name="b" tailDraggable="false">(3,4)</vector>
      <vector name="c" draggable="false" headDraggable>(5,6)</vector>
      <vector name="d" fixed>(7,8)</vector>
    </graph>
    <collect name="cv" from="$g" componentType="vector" />
    <graph>
      <vector name="E1" extend="$cv[1]" />
      <vector name="E2" extend="$cv[2]" />
      <vector name="E3" extend="$cv[3]" />
      <vector name="E4" extend="$cv[4]" />
    </graph>
    <p>$a.tail $a.head; $b.tail $b.head; $c.tail $c.head; $d.tail $d.head</p>
expect:
  renders:
    E1: { label: u, movable: true, headMovable: false, tailMovable: true }
    E2: { label: "", movable: true, headMovable: true, tailMovable: false }
    E3: { label: "", movable: false, headMovable: true, tailMovable: false }
    E4: { label: "", movable: false, headMovable: false, tailMovable: false }
  references:
    - { ref: $E4.fixed, value: true }
    - { ref: $E1.fixed, value: false }
steps:
  - do: drag
    name: E1
    part: whole
    to: [[1, 1], [2, 3]]
    expect:
      references:
        - { ref: $a.tail, value: "(1,1)" }
        - { ref: $a.head, value: "(2,3)" }
  - do: drag
    name: E1
    part: head
    to: [9, 9]
    expect:
      references:
        - { ref: $a.head, value: "(2,3)" }
  - do: drag
    name: E2
    part: tail
    to: [-1, -1]
    expect:
      references:
        - { ref: $b.tail, value: "(0,0)" }
  - do: drag
    name: E2
    part: head
    to: [-5, -5]
    expect:
      references:
        - { ref: $b.head, value: "(-5,-5)" }
  - do: drag
    name: E3
    part: head
    to: [10, 10]
    expect:
      references:
        - { ref: $c.head, value: "(10,10)" }
  - do: drag
    name: E3
    part: whole
    to: [[1, 1], [11, 11]]
    expect:
      references:
        - { ref: $c.tail, value: "(0,0)" }
        - { ref: $c.head, value: "(10,10)" }
  - do: drag
    name: E4
    part: head
    to: [10, 10]
    expect:
      references:
        - { ref: $d.head, value: "(7,8)" }
```

```yaml case
name: a point with a label and a style, named by an index in another list of points, is read there as the point
doenetML: |
    <setup><list type="point" name="pts"><point styleNumber="3"><label>A</label>(1,2)</point> (3,4)</list><list type="point" name="pl">(0,0) $pts[$i]</list></setup><mathInput name="i" prefill="1"/><p>$pts[$i]|$pl|$pl[2].coords</p>
expect: { shows: "[1] (1,2)|(0,0), (1,2)|(1,2)", diagnostics: [{ level: info, marks: '$pts[$i]' }, { level: info, marks: '$pts[$i]' }] }
steps:
    - { do: typeMath, name: i, value: "2", expect: { shows: "[2] (3,4)|(0,0), (3,4)|(3,4)" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$pts[$i]"'
```

```yaml case
name: a sorted or shuffled point has its source's fixed
doenetML: <p><sort name="s"><point fixed>(3,4)</point><point>(1,2)</point></sort> <shuffle name="h"><point fixed>(3,4)</point></shuffle></p><p>$s[1].fixed $s[2].fixed $h[1].fixed</p>
expect: { shows: "(1, 2), (3, 4) (3, 4) false true true" }
```

```yaml case
name: a text or a math made from a list's or a collect's entry, or a text from a coordinate of one, is fixed, or fixed in place, as the entry's source is
principle: INHERITANCE-1.6
doenetML: |
    <p><list type="math" name="ml"><math fixed>a</math><math>b</math></list> <list type="point" name="pl"><point fixLocation>(1,2)</point><point>(3,4)</point></list></p>
    <p><group name="g"><math fixed>c</math><math>d</math></group> <collect from="$g" componentType="math" name="c"/></p>
    <p><text extend="$ml[1]" name="t1"/> <text extend="$ml[2]" name="t2"/> <text extend="$c[1]" name="c1"/> <text extend="$c[2]" name="c2"/></p>
    <p><text extend="$pl[1].x" name="x1"/> <text extend="$pl[2].x" name="x2"/> <math extend="$pl[1]" name="p1"/> <math extend="$pl[2]" name="p2"/></p>
    <p name="p">$t1.fixed $t2.fixed $c1.fixed $c2.fixed|$x1.fixed $x2.fixed $p1.fixed $p2.fixed</p>
    <p name="q">$x1.fixLocation $x2.fixLocation $p1.fixLocation $p2.fixLocation</p>
expect: { showsOf: [{ name: p, shows: "true false true false|false false false false" }, { name: q, shows: "true false true false" }] }
```

```yaml case
name: a math or a point made by extend or copy from an entry of a collect or a list, or from a coordinate of one, is fixed, and fixed in place, as the entry's source is
principle: INHERITANCE-1.6
doenetML: |
    <graph name="g"><math name="a" fixed fixLocation>1</math><math name="b">2</math><point name="P" fixed fixLocation>(1,2)</point></graph>
    <setup><collect name="c" componentType="math" from="$g"/><collect name="cp" componentType="point" from="$g"/><list type="point" name="pl"><point fixed fixLocation>(1,2)</point><point>(3,4)</point></list><list type="math" name="ml"><math fixed>1</math><math>2</math></list></setup>
    <p><math name="e1" extend="$c[1]"/> <math name="e2" copy="$c[1]"/> <math name="e3" extend="$c[2]"/> <math name="e4" extend="$cp[1].x"/> <math name="e5" extend="$pl[1].x"/> <math name="e6" extend="$pl[2].x"/></p>
    <p><math name="e7" extend="$ml[1]"/> <math name="e8" extend="$ml[2]"/> <point name="e9" extend="$cp[1]"/> <point name="e10" extend="$pl[1]"/></p>
    <p name="p">$e1.fixed $e2.fixed $e3.fixed $e4.fixed $e5.fixed $e6.fixed $e7.fixed $e8.fixed $e9.fixed $e10.fixed</p><p name="q">$e1.fixLocation $e2.fixLocation $e3.fixLocation $e4.fixLocation $e5.fixLocation $e6.fixLocation $e7.fixLocation $e8.fixLocation $e9.fixLocation $e10.fixLocation</p>
expect: { showsOf: [{ name: p, shows: "true true false true true false true false true true" }, { name: q, shows: "true true false true true false false false true true" }] }
```

```yaml case
name: a boolean made from an entry of a list, a collect, a sort or a list of a list is fixed as the entry's source is, one made by copy not by the group its list sits in
principle: [INHERITANCE-1.6, INHERITANCE-1.7]
doenetML: |
    <setup><list type="boolean" name="bl"><boolean fixed>true</boolean><boolean>false</boolean></list><group fixed><list type="boolean" name="gl"><boolean>true</boolean></list><list type="math" name="gm"><math>1</math></list></group><group name="g0"><boolean fixed>true</boolean><boolean>false</boolean></group><collect name="c" componentType="boolean" from="$bl"/><collect name="c0" componentType="boolean" from="$g0"/><sort name="s">$bl</sort><list type="boolean" name="bl2">$bl</list></setup>
    <p><boolean name="e1" extend="$bl[1]"/> <boolean name="e2" copy="$bl[1]"/> <boolean name="e3" extend="$bl[2]"/> <boolean name="e4" copy="$bl[2]"/> <boolean name="e5" extend="$gl[1]"/> <boolean name="e6" copy="$gl[1]"/> <math name="m5" extend="$gm[1]"/> <math name="m6" copy="$gm[1]"/></p>
    <p><boolean name="e7" extend="$c[1]"/> <boolean name="e8" extend="$c[2]"/> <boolean name="e9" extend="$c0[1]"/> <boolean name="e11" extend="$c0[2]"/> <boolean name="e10" extend="$s[2]"/> <boolean name="e13" extend="$s[1]"/> <boolean name="e12" extend="$bl2[1]"/></p>
    <p name="b">$bl[1].fixed $bl[2].fixed $gl[1].fixed</p>
    <p name="p">$e1.fixed $e2.fixed</p>
    <p name="r">$e3.fixed $e4.fixed $e5.fixed $m5.fixed</p>
    <p name="t">$e6.fixed $m6.fixed</p>
    <p name="q">$e7.fixed $e8.fixed $e9.fixed $e11.fixed $e10.fixed $e13.fixed $e12.fixed</p>
expect: { showsOf: [{ name: b, shows: "true false true" }, { name: p, shows: "true true" }, { name: r, shows: "false false true true" }, { name: t, shows: "false false" }, { name: q, shows: "true false true false true false true" }] }
expectedFailures:
    cells:
        ref: "#4995"
        reason: "a copy of an entry is fixed by the group the list sits in"
        fails:
            - 'after the load: t shows'
```

```yaml case
name: the true entry of a shuffle of a list of booleans, the one written fixed, is the one that's fixed
principle: INHERITANCE-1.6
doenetML: |
    <setup><list type="boolean" name="bl"><boolean fixed>true</boolean><boolean>false</boolean></list><shuffle name="sh">$bl</shuffle><boolean name="e1" extend="$sh[1]"/><boolean name="e2" extend="$sh[2]"/></setup>
    <p name="p"><boolean>$e1 = $e1.fixed</boolean> <boolean>$e2 = $e2.fixed</boolean> <boolean>$e1.fixed or $e2.fixed</boolean></p>
expect: { showsOf: [{ name: p, shows: "true true true" }] }
```

```yaml case
name: a math made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is
principle: INHERITANCE-1.6
doenetML: |
    <setup><list type="math" name="l"><math fixed fixLocation>1</math><math>2</math></list><list type="math" name="l2">$l[1] $l[2]</list><sort name="s">$l[1] $l[2]</sort><list type="math" name="l3">$l2[1] $l2[2]</list><list type="math" name="l4">$l2</list><sort name="s2">$l2</sort><list name="l5" extend="$l2"/><list name="l6" copy="$l2"/></setup>
    <p><math name="e1" extend="$l2[1]"/> <math name="e2" extend="$l2[2]"/> <math name="e3" extend="$s[1]"/> <math name="e4" extend="$s[2]"/> <math name="e5" extend="$l3[1]"/> <math name="e6" extend="$l3[2]"/> <math name="e7" extend="$l4[1]"/> <math name="e8" extend="$l4[2]"/> <math name="e9" extend="$s2[1]"/> <math name="e10" extend="$s2[2]"/> <math name="e11" extend="$l5[1]"/> <math name="e12" extend="$l5[2]"/> <math name="e13" extend="$l6[1]"/> <math name="e14" extend="$l6[2]"/></p>
    <p name="p">$e1.fixed $e2.fixed $e3.fixed $e4.fixed $e5.fixed $e6.fixed $e7.fixed $e8.fixed $e9.fixed $e10.fixed $e11.fixed $e12.fixed $e13.fixed $e14.fixed</p><p name="q">$e1.fixLocation $e2.fixLocation $e3.fixLocation $e4.fixLocation $e5.fixLocation $e6.fixLocation $e7.fixLocation $e8.fixLocation $e9.fixLocation $e10.fixLocation $e11.fixLocation $e12.fixLocation $e13.fixLocation $e14.fixLocation</p>
expect: { showsOf: [{ name: p, shows: "true false true false true false true false true false true false true false" }, { name: q, shows: "true false true false true false true false true false true false true false" }] }
expectedFailures:
    cells:
        ref: "#3844"
        reason: "a tag made from an entry isn't fixed, or fixed in place, as the entry's source is"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: a number made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is
principle: INHERITANCE-1.6
doenetML: |
    <setup><list type="number" name="l"><number fixed fixLocation>1</number><number>2</number></list><list type="number" name="l2">$l[1] $l[2]</list><sort name="s">$l[1] $l[2]</sort><list type="number" name="l3">$l2[1] $l2[2]</list><list type="number" name="l4">$l2</list><sort name="s2">$l2</sort><list name="l5" extend="$l2"/><list name="l6" copy="$l2"/></setup>
    <p><number name="e1" extend="$l2[1]"/> <number name="e2" extend="$l2[2]"/> <number name="e3" extend="$s[1]"/> <number name="e4" extend="$s[2]"/> <number name="e5" extend="$l3[1]"/> <number name="e6" extend="$l3[2]"/> <number name="e7" extend="$l4[1]"/> <number name="e8" extend="$l4[2]"/> <number name="e9" extend="$s2[1]"/> <number name="e10" extend="$s2[2]"/> <number name="e11" extend="$l5[1]"/> <number name="e12" extend="$l5[2]"/> <number name="e13" extend="$l6[1]"/> <number name="e14" extend="$l6[2]"/></p>
    <p name="p">$e1.fixed $e2.fixed $e3.fixed $e4.fixed $e5.fixed $e6.fixed $e7.fixed $e8.fixed $e9.fixed $e10.fixed $e11.fixed $e12.fixed $e13.fixed $e14.fixed</p><p name="q">$e1.fixLocation $e2.fixLocation $e3.fixLocation $e4.fixLocation $e5.fixLocation $e6.fixLocation $e7.fixLocation $e8.fixLocation $e9.fixLocation $e10.fixLocation $e11.fixLocation $e12.fixLocation $e13.fixLocation $e14.fixLocation</p>
expect: { showsOf: [{ name: p, shows: "true false true false true false true false true false true false true false" }, { name: q, shows: "true false true false true false true false true false true false true false" }] }
expectedFailures:
    cells:
        ref: "#3844"
        reason: "a tag made from an entry isn't fixed, or fixed in place, as the entry's source is"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: a text made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is
principle: INHERITANCE-1.6
doenetML: |
    <setup><list type="text" name="l"><text fixed fixLocation>a</text><text>b</text></list><list type="text" name="l2">$l[1] $l[2]</list><sort name="s">$l[1] $l[2]</sort><list type="text" name="l3">$l2[1] $l2[2]</list><list type="text" name="l4">$l2</list><sort name="s2">$l2</sort><list name="l5" extend="$l2"/><list name="l6" copy="$l2"/></setup>
    <p><text name="e1" extend="$l2[1]"/> <text name="e2" extend="$l2[2]"/> <text name="e3" extend="$s[1]"/> <text name="e4" extend="$s[2]"/> <text name="e5" extend="$l3[1]"/> <text name="e6" extend="$l3[2]"/> <text name="e7" extend="$l4[1]"/> <text name="e8" extend="$l4[2]"/> <text name="e9" extend="$s2[1]"/> <text name="e10" extend="$s2[2]"/> <text name="e11" extend="$l5[1]"/> <text name="e12" extend="$l5[2]"/> <text name="e13" extend="$l6[1]"/> <text name="e14" extend="$l6[2]"/></p>
    <p name="p">$e1.fixed $e2.fixed $e3.fixed $e4.fixed $e5.fixed $e6.fixed $e7.fixed $e8.fixed $e9.fixed $e10.fixed $e11.fixed $e12.fixed $e13.fixed $e14.fixed</p><p name="q">$e1.fixLocation $e2.fixLocation $e3.fixLocation $e4.fixLocation $e5.fixLocation $e6.fixLocation $e7.fixLocation $e8.fixLocation $e9.fixLocation $e10.fixLocation $e11.fixLocation $e12.fixLocation $e13.fixLocation $e14.fixLocation</p>
expect: { showsOf: [{ name: p, shows: "true false true false true false true false true false true false true false" }, { name: q, shows: "true false true false true false true false true false true false true false" }] }
expectedFailures:
    cells:
        ref: "#3844"
        reason: "a tag made from an entry isn't fixed, or fixed in place, as the entry's source is"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: a boolean made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is
principle: INHERITANCE-1.6
doenetML: |
    <setup><list type="boolean" name="l"><boolean fixed fixLocation>true</boolean><boolean>false</boolean></list><list type="boolean" name="l2">$l[1] $l[2]</list><sort name="s">$l[1] $l[2]</sort><list type="boolean" name="l3">$l2[1] $l2[2]</list><list type="boolean" name="l4">$l2</list><sort name="s2">$l2</sort><list name="l5" extend="$l2"/><list name="l6" copy="$l2"/></setup>
    <p><boolean name="e1" extend="$l2[1]"/> <boolean name="e2" extend="$l2[2]"/> <boolean name="e3" extend="$s[1]"/> <boolean name="e4" extend="$s[2]"/> <boolean name="e5" extend="$l3[1]"/> <boolean name="e6" extend="$l3[2]"/> <boolean name="e7" extend="$l4[1]"/> <boolean name="e8" extend="$l4[2]"/> <boolean name="e9" extend="$s2[1]"/> <boolean name="e10" extend="$s2[2]"/> <boolean name="e11" extend="$l5[1]"/> <boolean name="e12" extend="$l5[2]"/> <boolean name="e13" extend="$l6[1]"/> <boolean name="e14" extend="$l6[2]"/></p>
    <p name="p">$e1.fixed $e2.fixed $e3.fixed $e4.fixed $e5.fixed $e6.fixed $e7.fixed $e8.fixed $e9.fixed $e10.fixed $e11.fixed $e12.fixed $e13.fixed $e14.fixed</p><p name="q">$e1.fixLocation $e2.fixLocation $e3.fixLocation $e4.fixLocation $e5.fixLocation $e6.fixLocation $e7.fixLocation $e8.fixLocation $e9.fixLocation $e10.fixLocation $e11.fixLocation $e12.fixLocation $e13.fixLocation $e14.fixLocation</p>
expect: { showsOf: [{ name: p, shows: "true false false true true false true false false true true false true false" }, { name: q, shows: "true false false true true false true false false true true false true false" }] }
expectedFailures:
    cells:
        ref: "#3844"
        reason: "a tag made from an entry isn't fixed, or fixed in place, as the entry's source is"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: a point made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is
principle: INHERITANCE-1.6
doenetML: |
    <setup><list type="point" name="l"><point fixed fixLocation>(1,2)</point><point>(3,4)</point></list><list type="point" name="l2">$l[1] $l[2]</list><sort name="s">$l[1] $l[2]</sort><list type="point" name="l3">$l2[1] $l2[2]</list><list type="point" name="l4">$l2</list><sort name="s2">$l2</sort><list name="l5" extend="$l2"/><list name="l6" copy="$l2"/></setup>
    <p><point name="e1" extend="$l2[1]"/> <point name="e2" extend="$l2[2]"/> <point name="e3" extend="$s[1]"/> <point name="e4" extend="$s[2]"/> <point name="e5" extend="$l3[1]"/> <point name="e6" extend="$l3[2]"/> <point name="e7" extend="$l4[1]"/> <point name="e8" extend="$l4[2]"/> <point name="e9" extend="$s2[1]"/> <point name="e10" extend="$s2[2]"/> <point name="e11" extend="$l5[1]"/> <point name="e12" extend="$l5[2]"/> <point name="e13" extend="$l6[1]"/> <point name="e14" extend="$l6[2]"/></p>
    <p name="p">$e1.fixed $e2.fixed $e3.fixed $e4.fixed $e5.fixed $e6.fixed $e7.fixed $e8.fixed $e9.fixed $e10.fixed $e11.fixed $e12.fixed $e13.fixed $e14.fixed</p><p name="q">$e1.fixLocation $e2.fixLocation $e3.fixLocation $e4.fixLocation $e5.fixLocation $e6.fixLocation $e7.fixLocation $e8.fixLocation $e9.fixLocation $e10.fixLocation $e11.fixLocation $e12.fixLocation $e13.fixLocation $e14.fixLocation</p>
expect: { showsOf: [{ name: p, shows: "true false true false true false true false true false true false true false" }, { name: q, shows: "true false true false true false true false true false true false true false" }] }
expectedFailures:
    cells:
        ref: "#3844, #4717"
        reason: "a tag made from an entry isn't fixed, or fixed in place, as the entry's source is, and a sort of a list of points is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - "after the load: unexpected error cells-arity-mismatch at \"<point name=\\\"e9\\\" extend=\\\"$s2[1]\\\"/>\""
            - "after the load: unexpected error cells-no-entry at \"$s2[2]\""
```

```yaml case
name: an entry of a list or a sort of another list's entries follows its source's fixed, and which entry an index picks
principle: INHERITANCE-1.6
doenetML: |
    <booleanInput name="b" prefill="true"/> <number name="i">1</number>
    <updateValue name="two" target="$i" newValue="2"/><updateValue name="one" target="$i" newValue="1"/>
    <setup><list type="math" name="l"><math fixed="$b">1</math><math>2</math></list><list type="math" name="l2">$l[1] $l[2]</list><sort name="s">$l2</sort><list type="math" name="l3">$l[$i]</list></setup>
    <p><math name="a" extend="$l2[1]"/> <math name="b2" extend="$l2[2]"/> <math name="c" extend="$s[1]"/> <math name="d" extend="$s[2]"/> <math name="e" extend="$l3[1]"/></p>
    <p name="p">$a.fixed $b2.fixed|$c.fixed $d.fixed|$l3: $e.fixed</p>
expect: &a { showsOf: [{ name: p, shows: "true false|true false|1: true" }] }
steps:
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "false false|false false|1: false" }] } }
    - { do: setBoolean, name: b, value: true, expect: *a }
    - { do: click, name: two, expect: { showsOf: [{ name: p, shows: "true false|true false|2: false" }] } }
    - { do: click, name: one, expect: *a }
expectedFailures:
    cells:
        ref: "#3844"
        reason: "a tag made from an entry isn't fixed, or fixed in place, as the entry's source is"
        fails:
            - 'after the load: p shows'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 3 (click): p shows'
            - 'after step 4 (click): p shows'
```

```yaml case
name: a math made from an entry of a list that is a coordinate, a sequence's entry or an entry of a fixed list is fixed, or fixed in place, as that is, in a sort of the list or beside a value too
principle: INHERITANCE-1.6
doenetML: |
    <setup><graph><point name="P" fixed>(1,2)</point><point name="Q" fixLocation>(3,4)</point></graph><sequence name="seq" from="1" to="3"/><list type="math" name="ml" fixed>a b</list><list type="number" name="nl" fixed>1 2</list><list type="math" name="l">$P.x $Q.y $seq[1] $ml[2] $P.y</list><sort name="s">$nl</sort><list type="math" name="m">x $ml</list></setup>
    <p><math name="e1" extend="$l[1]"/> <math name="e2" extend="$l[2]"/> <math name="e3" extend="$l[3]"/> <math name="e4" extend="$l[4]"/> <math name="e5" extend="$l[5]"/> <math name="e6" extend="$s[1]"/> <math name="e7" extend="$s[2]"/> <math name="e8" extend="$m[1]"/> <math name="e9" extend="$m[2]"/> <math name="e10" extend="$m[3]"/></p>
    <p name="p">$e1.fixed $e2.fixed $e3.fixed $e4.fixed $e5.fixed $e6.fixed $e7.fixed $e8.fixed $e9.fixed $e10.fixed</p><p name="q">$e1.fixLocation $e2.fixLocation $e3.fixLocation $e4.fixLocation $e5.fixLocation $e6.fixLocation $e7.fixLocation $e8.fixLocation $e9.fixLocation $e10.fixLocation</p>
expect: { showsOf: [{ name: p, shows: "true false true true true true true false true true" }, { name: q, shows: "false true false false false false false false false false" }] }
expectedFailures:
    cells:
        ref: "#3844"
        reason: "a tag made from an entry isn't fixed, or fixed in place, as the entry's source is"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

```yaml case
name: an entry a collect finds for a reference has its referent's style, renderMode and hide, which it follows
principle: LISTS-1.5
doenetML: |
    <booleanInput name="h"/><setup><math name="m" hide="$h" styleNumber="3" renderMode="display">x+1</math><text name="t" hide="$h" styleNumber="4">hi</text></setup><mathInput name="mi" prefill="y"/>
    <p name="p">$m $t $mi</p><collect name="cm" componentType="math" from="$p"/><collect name="ct" componentType="text" from="$p"/>
    <p name="q">$cm|$ct</p><p name="r">$cm[1].styleNumber $cm[1].renderMode $cm[1].hide|$ct[1].styleNumber $ct[1].hide</p>
expect: &a
    showsOf: [{ name: q, shows: "x + 1, y|hi" }, { name: r, shows: "3 display false|4 false" }]
steps:
    - { do: setBoolean, name: h, value: true, expect: { showsOf: [{ name: q, shows: "y|" }, { name: r, shows: "3 display true|4 true" }] } }
    - { do: setBoolean, name: h, value: false, expect: *a }
```

```yaml case
name: the entry a collect finds for a reference to an input is its value, by an index after another entry too, with the defaults of a math, and a copy of it keeps that value
principle: REFERENCES-1.3
doenetML: |
    <setup><math name="m" styleNumber="3" renderMode="display">x+1</math></setup><mathInput name="mi" prefill="y"/>
    <p name="p">$m $mi</p><collect name="cm" componentType="math" from="$p"/>
    <p name="q">$cm|$cm.numItems</p><p name="r">$cm[2]|$cm[2].styleNumber $cm[2].renderMode $cm[2].hide</p><p name="s"><math copy="$cm[2]"/></p>
expect: { showsOf: [{ name: q, shows: "x + 1, y|2" }, { name: r, shows: "y|0 inline false" }, { name: s, shows: "y" }] }
steps:
    - { do: typeMath, name: mi, value: "z", expect: { showsOf: [{ name: q, shows: "x + 1, z|2" }, { name: r, shows: "z|0 inline false" }, { name: s, shows: "y" }] } }
expectedFailures:
    cells:
        ref: "#5038"
        reason: "an index on the entry of a reference to an input is an error, since the count of entries leaves that reference out"
        fails:
            - 'after the load: r shows'
            - 'after the load: s shows'
            - 'after the load: unexpected error cells-no-entry at "$cm[2]"'
            - 'after the load: unexpected error cells-no-entry at "$cm[2].styleNumber"'
            - 'after the load: unexpected error cells-no-entry at "$cm[2].renderMode"'
            - 'after the load: unexpected error cells-no-entry at "$cm[2].hide"'
            - 'after step 1 (typeMath): r shows'
            - 'after step 1 (typeMath): s shows'
            - 'after step 1 (typeMath): unexpected error cells-no-entry at "$cm[2]"'
            - 'after step 1 (typeMath): unexpected error cells-no-entry at "$cm[2].styleNumber"'
            - 'after step 1 (typeMath): unexpected error cells-no-entry at "$cm[2].renderMode"'
            - 'after step 1 (typeMath): unexpected error cells-no-entry at "$cm[2].hide"'
```

```yaml case
name: a math made by extend from an entry of a collect has all its source writes, simplify, style, renderMode and hide, and follows it
principle: REFERENCES-1.2
doenetML: |
    <mathInput name="mi" prefill="x+x"/><p name="pp"><math simplify styleNumber="3" renderMode="display" hide>$mi</math></p><collect name="gm" componentType="math" from="$pp"/>
    <setup><math name="um" extend="$gm[1]"/></setup><p name="q">$um.value|$um.simplify $um.styleNumber $um.renderMode $um.hide</p>
expect: { showsOf: [{ name: q, shows: "2 x|full 3 display true" }] }
steps:
    - { do: typeMath, name: mi, value: "y+y", expect: { showsOf: [{ name: q, shows: "2 y|full 3 display true" }] } }
```

```yaml case
name: a text or a number made by extend from an entry of a collect has its source's styleNumber
principle: INHERITANCE-1.5
doenetML: |
    <setup><section name="s"><text styleNumber="4">hi</text><number styleNumber="3">1</number></section></setup>
    <collect name="ct" componentType="text" from="$s"/><collect name="cn" componentType="number" from="$s"/>
    <p name="p"><text name="t" extend="$ct[1]"/> <number name="n" extend="$cn[1]"/></p><p name="q">$ct[1].styleNumber $cn[1].styleNumber</p><p name="r">$t.styleNumber $n.styleNumber</p>
expect: { showsOf: [{ name: p, shows: "hi 1" }, { name: q, shows: "4 3" }, { name: r, shows: "4 3" }] }
```

```yaml case
principle: [INHERITANCE-1.8, COPIES-1.5]
name: an entry whose own displayDigits follow an input is shown with them in the list and by index, and a copy of it holds its value with them
doenetML: |
    <mathInput name="dd" prefill="6"/>
    <p name="pl"><list name="l" type="math"><math displayDigits="$dd">2.7182818</math> 3.14159265</list></p>
    <p name="pi">$l[1] $l[2]</p>
    <p name="pc"><math name="m" copy="$l[1]"/></p>
expect: { shows: "[6] 2.71828, 3.14 2.71828 3.14 2.71828", diagnostics: [{ level: info, marks: 'displayDigits="$dd"' }] }
steps:
    - { do: typeMath, name: dd, value: "2", expect: { showsOf: [ { name: pl, shows: "2.7, 3.14" }, { name: pi, shows: "2.7 3.14" } ] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "displayDigits=\"$dd\""'
    cells:
        ref: "#3494"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$dd\""'
```

```yaml case
principle: [INHERITANCE-1.1, INHERITANCE-1.2]
name: an entry of a list of points or vectors in a graph is held by fixed or fixLocation on the list, and by fixed or draggable on what it comes from
doenetML: |
    <graph>
      <list name="a" type="point" fixed>(1,2) (3,4)</list><list name="b" type="point" fixLocation>(1,3) <point name="B">(3,5)</point></list>
      <list name="c" type="point"><point draggable="false">(1,4)</point> <point fixed>(3,6)</point> (5,7)</list>
      <list name="d" type="vector" fixLocation>(1,2) <vector name="D" tail="(1,1)" head="(2,3)"/></list>
      <polygon name="pg" vertices="$b"/>
    </graph>
    <p name="p">$a | $b | $c</p><p name="q">$d | $D.tail $D.head</p>
expect:
    renders: { "a[1]": { movable: false }, "b[1]": { movable: false }, "c[1]": { movable: false }, "c[2]": { movable: false }, "c[3]": { movable: true }, "d[1]": { movable: false } }
steps:
    - { do: drag, name: "a[2]", to: [7, 8], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4) | (1, 3), (3, 5) | (1, 4), (3, 6), (5, 7)" }] } }
    - { do: drag, name: "b[1]", to: [7, 8], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4) | (1, 3), (3, 5) | (1, 4), (3, 6), (5, 7)" }] } }
    - { do: drag, name: "b[2]", to: [7, 8], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4) | (1, 3), (3, 5) | (1, 4), (3, 6), (5, 7)" }] } }
    - { do: drag, name: "c[1]", to: [7, 8], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4) | (1, 3), (3, 5) | (1, 4), (3, 6), (5, 7)" }] } }
    - { do: drag, name: "c[3]", to: [7, 8], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4) | (1, 3), (3, 5) | (1, 4), (3, 6), (7, 8)" }] } }
    - { do: drag, name: "d[1]", to: [7, 8], expect: { showsOf: [{ name: q, shows: "(1, 2), (1, 2) | (1, 1) (2, 3)" }] } }
    - { do: drag, name: "d[2]", part: tail, to: [7, 8], expect: { showsOf: [{ name: q, shows: "(1, 2), (1, 2) | (1, 1) (2, 3)" }] } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the case runner can't name an entry of a list on this core"
        fails:
            - "after the load: renders a[1]"
            - "after the load: renders b[1]"
            - "after the load: renders c[1]"
            - "after the load: renders c[2]"
            - "after the load: renders c[3]"
            - "after the load: renders d[1]"
            - 'after step 1 (drag): Error: "a[2]" does not resolve: notFound'
    cells:
        ref: "#5308"
        reason: "an entry written as text in a list that is fixed is sent as draggable, though a drag of it is refused"
        fails:
            - "after the load: renders a[1]: movable"
            - "after the load: renders b[1]: movable"
```

```yaml case
principle: [INHERITANCE-1.1, INHERITANCE-1.3]
name: a point or a vector extending an entry of a list has its label, draggable, headDraggable and fixed, and an extend or a copy of it has them
doenetML: |
    <list name="pl" type="point"><point><label>P</label>(5,6)</point> <point fixed>(1,2)</point> <point draggable="false">(3,4)</point> (7,8)</list>
    <list name="vl" type="vector"><vector headDraggable="false"><label>u</label>(1,2)</vector> <vector draggable="false" headDraggable>(3,4)</vector> <vector tailDraggable="false">(5,6)</vector></list>
    <graph><point name="A1" extend="$pl[1]"/><point name="A2" extend="$pl[2]"/><point name="A3" extend="$pl[3]"/><point name="A4" extend="$pl[4]"/><vector name="V1" extend="$vl[1]"/><vector name="V2" extend="$vl[2]"/><vector name="V3" extend="$vl[3]"/></graph>
    <graph><vector name="W1" extend="$V1"/><vector name="W2" extend="$V2"/><vector name="W3" copy="$V1"/><point name="B1" extend="$A1"/></graph>
    <p name="p">$pl</p>
expect:
    renders:
        A1: { label: P, movable: true }
        A2: { label: "", movable: false }
        A3: { movable: false }
        A4: { label: "", movable: true }
        V1: { label: u, movable: true, headMovable: false, tailMovable: true }
        V2: { label: "", movable: false, headMovable: true, tailMovable: false }
        V3: { label: "", movable: true, headMovable: true, tailMovable: false }
        W1: { label: u, movable: true, headMovable: false, tailMovable: true }
        W2: { movable: false, headMovable: true, tailMovable: false }
        W3: { label: u, movable: true, headMovable: false, tailMovable: true }
        B1: { label: P, movable: true }
steps:
    - { do: drag, name: W1, to: [7, 7], expect: { renders: { V1: { head: [1, 2] } } } }
    - { do: drag, name: A2, to: [7, 7], expect: { showsOf: [{ name: p, shows: "(5, 6), (1, 2), (3, 4), (7, 8)" }] } }
    - { do: drag, name: B1, to: [7, 7], expect: { showsOf: [{ name: p, shows: "(7, 7), (1, 2), (3, 4), (7, 8)" }] } }
    - { do: drag, name: W2, to: [8, 8], expect: { renders: { V2: { head: [8, 8] } } } }
expectedFailures:
    cells:
        ref: "#3844"
        reason: "a copy of what extends an entry doesn't take headDraggable from the entry's source"
        fails:
            - "after the load: renders W3: headMovable"
```

```yaml case
principle: [LISTS-1.5, INHERITANCE-1.1]
name: an entry of a list of points or vectors written as text has the list's fixed and style, and no other entry's settings
doenetML: |
    <list name="fl" type="point" fixed><point draggable="false">(1,2)</point> (3,4)</list><list name="gl" type="point"><point fixed>(1,2)</point> (3,4)</list><list name="fv" type="vector" fixed>(1,2)</list>
    <list name="vl" type="vector"><vector draggable="false" headDraggable>(3,4)</vector> (5,6)</list><graph><list name="sl" type="vector" styleNumber="2">(1,2) <vector styleNumber="3" head="(3,4)"/></list></graph>
    <graph><point name="F1" extend="$fl[1]"/><point name="F2" extend="$fl[2]"/><point name="G2" extend="$gl[2]"/><vector name="V2" extend="$vl[2]"/><vector name="FV" extend="$fv[1]"/><vector name="v2" styleNumber="2">(1,2)</vector><vector name="v3" styleNumber="3">(1,2)</vector></graph>
    <p name="p">$fl[2].fixed $F2.fixed $F1.fixed $G2.fixed $fv[1].fixed $FV.fixed</p><p name="q">$sl[1].styleNumber $sl[2].styleNumber</p>
    <p name="s"><boolean>$sl[1].styleDescription = $v2.styleDescription</boolean> <boolean>$sl[2].styleDescription = $v3.styleDescription</boolean></p>
expect:
    renders: { F1: { movable: false }, F2: { movable: false }, G2: { movable: true }, FV: { movable: false }, V2: { movable: true, headMovable: true, tailMovable: true } }
    showsOf: [{ name: p, shows: "true true true false true true" }, { name: q, shows: "2 3" }, { name: s, shows: "true true" }]
expectedFailures:
    cells:
        ref: "#5308"
        reason: "it has neither the list's fixed nor its style, and the draggable of the entry beside it"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: s shows"
            - "after the load: renders F2: movable"
            - "after the load: renders V2: movable"
            - "after the load: renders V2: headMovable"
            - "after the load: renders V2: tailMovable"
```

```yaml case
principle: REFERENCES-1.5
name: a point or a vector extending an entry of a list may write its own draggable, tailDraggable and label name
doenetML: |
    <list name="pl" type="point"><point><label>P</label>(5,6)</point> (7,8)</list><list name="vl" type="vector"><vector headDraggable="false">(1,2)</vector> (5,6)</list>
    <graph><point name="A" extend="$pl[1]" labelIsName/><point name="B" extend="$pl[1]"/><vector name="V" extend="$vl[2]" draggable="false"/><vector name="W" extend="$vl[1]" draggable="false" tailDraggable="true"/></graph><graph><point name="A2" extend="$A"/></graph>
expect:
    renders: { A: { label: A }, A2: { label: A }, B: { label: P }, V: { movable: false, headMovable: false, tailMovable: false }, W: { movable: false, headMovable: false, tailMovable: true } }
expectedFailures:
    cells:
        ref: "#5311"
        reason: "an attribute on an extend of an entry is refused"
        fails:
            - "after the load: renders A: it"
            - "after the load: renders A2: it"
            - "after the load: renders V: it"
            - "after the load: renders W: it"
            - 'unexpected error cells-unsupported at "<point name=\"A\" extend=\"$pl[1]\" labelIsName/>"'
            - 'unexpected error cells-unsupported at "<vector name=\"V\" extend=\"$vl[2]\" draggable=\"false\"/>"'
            - 'unexpected error cells-unsupported at "<vector name=\"W\" extend=\"$vl[1]\" draggable=\"false\" tailDraggable=\"true\"/>"'
```

```yaml case
principle: [point.label, REFERENCES-1.2]
name: a point extending an entry of a list is labeled as the entry's point is, and a label typed through either, or an entry of a list of the list, is that point's
doenetML: |
    <list name="pl" type="point"><point name="R"><label>A</label>(1,2)</point> <point><label>B</label>(3,4)</point></list><list name="pl2" type="point">$pl</list>
    <graph><point name="X" extend="$pl[2]"/><point name="X3" extend="$pl[1]"><label>own</label></point></graph><graph><point name="Y" extend="$X"/><point name="Y3" extend="$X3"/></graph>
    <p name="q">$R.label $pl[2].label</p><p><textInput name="t2" bindValueTo="$pl2[1].label"/><textInput name="t1" bindValueTo="$pl[1].label"/><textInput name="ti" bindValueTo="$X.label"/></p>
expect:
    renders: { X: { label: B }, X3: { label: own }, Y: { label: B }, Y3: { label: own } }
    showsOf: [{ name: q, shows: "A B" }]
steps:
    - { do: typeText, name: t2, value: "hey", expect: { showsOf: [{ name: q, shows: "hey B" }] } }
    - { do: typeText, name: t1, value: "yo", expect: { showsOf: [{ name: q, shows: "yo B" }] } }
    - { do: typeText, name: ti, value: "new", expect: { renders: { X: { label: new }, Y: { label: new }, Y3: { label: own } }, showsOf: [{ name: q, shows: "yo new" }] } }
expectedFailures:
    js:
        ref: "#5312"
        reason: "a label typed through the extend stays on it"
        fails:
            - "after step 3 (typeText): q shows"
    cells:
        ref: "#5312"
        reason: "a label typed through the extend, or an entry of the list of the list, is not taken"
        fails:
            - "after step 1 (typeText): q shows"
            - "after step 3 (typeText): q shows"
            - "after step 3 (typeText): renders X: label"
            - "after step 3 (typeText): renders Y: label"
```

```yaml case
principle: [point.label, REFERENCES-1.2]
name: a label typed into an input bound to an entry of a collect is that of the point collected
doenetML: |
    <p name="s"><point name="P"><label>hi</label>(1,2)</point></p><collect name="c" componentType="point" from="$s"/>
    <p name="q">$P.label</p><textInput name="ti" bindValueTo="$c[1].label"/>
expect: { showsOf: [{ name: q, shows: "hi" }] }
steps: [{ do: typeText, name: ti, value: "bye", expect: { showsOf: [{ name: q, shows: "bye" }] } }]
```

```yaml case
principle: [COPIES-1.1, SAVING-2.1]
name: a copy of an entry of a list of points or vectors has its source's label, tail and draggables, and moves on its own, kept through a reload
doenetML: |
    <graph name="gl"><list name="pl" type="point"><point name="P1"><label><m>x^2</m></label>(1,2)</point> <point name="P2"><label>P</label>(5,6)</point> (3,4)</list></graph>
    <list name="vl" type="vector"><vector tail="(1,1)" headDraggable="false"><label>u</label>(2,3)</vector> (3,4)</list>
    <graph><point name="A" copy="$pl[1]"/><point name="B" copy="$pl[2]"/><point name="C" copy="$pl[3]"/><vector name="U" copy="$vl[1]"/><vector name="W" copy="$vl[2]"/></graph>
    <p name="p">$pl | $vl</p><p name="q">$A $B $C | $U.tail $U.head | $W.tail $W.head</p>
expect:
    renders:
        A: { label: '\(x^2\)', labelHasLatex: true }
        B: { label: P }
        C: { label: "" }
        U: { label: u, headMovable: false, tailMovable: true }
        W: { label: "", headMovable: true, tailMovable: true }
    showsOf: [{ name: q, shows: "(1, 2) (5, 6) (3, 4) | (1, 1) (3, 4) | (0, 0) (3, 4)" }]
steps:
    - { do: drag, name: A, to: [-1, -2], expect: { showsOf: [{ name: p, shows: "(1, 2), (5, 6), (3, 4) | (2, 3), (3, 4)" }, { name: q, shows: "(-1, -2) (5, 6) (3, 4) | (1, 1) (3, 4) | (0, 0) (3, 4)" }] } }
    - { do: drag, name: W, part: whole, to: [[1, 0], [4, 4]], expect: { showsOf: [{ name: p, shows: "(1, 2), (5, 6), (3, 4) | (2, 3), (3, 4)" }, { name: q, shows: "(-1, -2) (5, 6) (3, 4) | (1, 1) (3, 4) | (1, 0) (4, 4)" }] } }
    - { do: drag, name: P2, to: [7, 7], expect: { showsOf: [{ name: p, shows: "(1, 2), (7, 7), (3, 4) | (2, 3), (3, 4)" }, { name: q, shows: "(-1, -2) (5, 6) (3, 4) | (1, 1) (3, 4) | (1, 0) (4, 4)" }] } }
    - { do: reload, expect: { renders: { A: { coords: [-1, -2], labelHasLatex: true }, W: { tail: [1, 0], head: [4, 4] } }, showsOf: [{ name: p, shows: "(1, 2), (7, 7), (3, 4) | (2, 3), (3, 4)" }, { name: q, shows: "(-1, -2) (5, 6) (3, 4) | (1, 1) (3, 4) | (1, 0) (4, 4)" }] } }
expectedFailures:
    cells:
        ref: "#5310, #5308"
        reason: "a copy stays linked to the list, and an entry written as text has another entry's draggable"
        fails:
            - "after the load: renders W: headMovable"
            - "after the load: renders W: tailMovable"
            - "after step 1 (drag): p shows"
            - "after step 2 (drag): p shows"
            - "after step 2 (drag): q shows"
            - "after step 3 (drag): p shows"
            - "after step 3 (drag): q shows"
            - "after step 4 (reload): p shows"
            - "after step 4 (reload): q shows"
            - "after step 4 (reload): renders W: tail"
            - "after step 4 (reload): renders W: head"
```

```yaml case
principle: [LISTS-1.5, point.style]
name: an entry of a list of points or vectors is drawn with its source's label and style, or the list's, and follows them as they change
doenetML: |
    <p><mathInput name="n" prefill="2"/><textInput name="t" prefill="B"/></p>
    <graph>
      <list name="pl" type="point">(1,2) <point styleNumber="$n"><label>$t</label>(3,4)</point></list>
      <list name="vl" type="vector" styleNumber="2">(1,2) <vector styleNumber="3" head="(3,4)"/></list>
      <point name="p2" styleNumber="2">(0,1)</point><point name="p3" styleNumber="3">(0,2)</point>
    </graph>
    <p name="p"><boolean>$pl[2].styleDescriptionWithNoun = $p2.styleDescriptionWithNoun</boolean> <boolean>$pl[2].styleDescriptionWithNoun = $p3.styleDescriptionWithNoun</boolean> <boolean>$pl[2].textColor = $p3.textColor</boolean></p>
expect:
    renders: { "pl[1]": { label: "", style: { markerStyle: circle } }, "pl[2]": { label: B, style: { markerStyle: square } }, "vl[1]": { labelPosition: center, style: { lineColor: "#D4042D" } }, "vl[2]": { style: { lineColor: "#A6510C" } } }
    showsOf: [{ name: p, shows: "true false false" }]
    diagnostics: [{ level: info, marks: 'styleNumber="$n"' }]
steps:
    - { do: typeText, name: t, value: "C", expect: { renders: { "pl[2]": { label: C } } } }
    - { do: typeMath, name: n, value: "3", expect: { renders: { "pl[2]": { label: C, style: { markerStyle: triangle } } }, showsOf: [{ name: p, shows: "false true true" }] } }
expectedFailures:
    js:
        ref: "#3316, #3949"
        reason: "the case runner can't name an entry of a list on this core, and no info at load"
        fails:
            - "after the load: renders pl[1]"
            - "after the load: renders pl[2]"
            - "after the load: renders vl[1]"
            - "after the load: renders vl[2]"
            - "after step 1 (typeText): renders pl[2]"
            - "after step 2 (typeMath): renders pl[2]"
            - 'no info at "styleNumber=\"$n\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$n\""'
```

```yaml case
principle: LISTS-2.11
name: a point written in a list of points, one referenced there and those of a list written in it are each drawn once by it, and by a reference to it
doenetML: |
    <graph name="g"><point name="A">(0,0)</point><list name="pl" type="point"><point>(1,2)</point> (3,4) $A <list type="point">(5,6) (7,8)</list></list></graph><graph name="g2">$pl</graph>
    <p name="p">$pl</p>
expect: { shows: "[graph: point, point, point, point, point, point] [graph: point, point, point, point, point] (1, 2), (3, 4), (0, 0), (5, 6), (7, 8)" }
```

```yaml case
name: an open endpoint in a list of points is drawn open, there and by reference
doenetML: <graph><list name="pl" type="point"><endpoint name="E" open>(1,2)</endpoint> (3,4)</list></graph><graph>$pl</graph><graph><endpoint name="F" open>(1,2)</endpoint></graph>
expect:
    shows: "[graph: point, point] [graph: point, point] [graph: point]"
    renders: { "pl[1]": { style: { filled: false } }, "pl[2]": { style: { filled: true } }, F: { style: { filled: false } } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the case runner can't name an entry of a list on this core"
        fails:
            - "after the load: renders pl[1]"
            - "after the load: renders pl[2]"
    cells:
        ref: "#5308"
        reason: "drawn filled"
        fails:
            - "after the load: renders pl[1]: style.filled"
```

```yaml case
principle: [INHERITANCE-1.2, LISTS-2.2]
name: a polygon whose vertices are a list of points held in place by fixLocation doesn't move, whole or by a vertex, and one of a free list does
doenetML: |
    <graph><list name="b" type="point" fixLocation>(1,2) (3,4) (5,0)</list><polygon name="held" vertices="$b"/><list name="c" type="point">(1,2) (3,4) (5,0)</list><polygon name="free" vertices="$c"/></graph>
    <p name="p">$b | $c</p>
expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (5, 0) | (1, 2), (3, 4), (5, 0)" }] }
steps:
    - { do: drag, name: held, to: [[2, 2], [4, 4], [6, 0]], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (5, 0) | (1, 2), (3, 4), (5, 0)" }] } }
    - { do: drag, name: held, part: 1, to: [2, 2], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (5, 0) | (1, 2), (3, 4), (5, 0)" }] } }
    - { do: drag, name: free, to: [[2, 2], [4, 4], [6, 0]], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (5, 0) | (2, 2), (4, 4), (6, 0)" }] } }
```

### LISTS-2.6: a list entry is a target as the component it came from is

**Rule.** A list entry such as `$l[2]` stands for the component it came from as a target too: of
a trigger, a label, a `<ref>` or an action. Clicking or focusing the component counts as clicking or focusing the entry.

**Examples.**

| Written                                                                                                                                                                                                | Result                                    |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------- |
| `<graph><list name="l" type="point"><point name="A">(1,2)</point></list></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$l[1]" target="$n" newValue="$n+1" type="number"/>` | shows `[graph] 0`. Click `A`: `[graph] 1` |

**Related.** LISTS-1.4, ACTIONS-1.4.

**Status.** Known violations: #5234 (both cores: a warning, or nothing, where the diagnostic is an
error at the attribute), #5903 (the cells core: no focus fires a `triggerWhenObjectsFocused`).

**Cases.**

```yaml case
name: a click on an entry as drawn fires what names the entry, the list, or the component it came from, once each
doenetML: |
    <graph name="g"><list name="l" type="point"><point name="A">(1,2)</point> (3,4) (5,6)</list></graph>
    <number name="a">0</number><number name="b">0</number><number name="c">0</number><number name="z">0</number>
    <updateValue triggerWhenObjectsClicked="$l[2]" target="$a" newValue="$a+1"/><updateValue triggerWhenObjectsClicked="$l" target="$b" newValue="$b+1"/><updateValue triggerWhenObjectsClicked="$A" target="$c" newValue="$c+1"/><updateValue triggerWhenObjectsClicked="$l $l[2]" target="$z" newValue="$z+1"/>
    <p name="p">$a $b $c $z</p>
expect: { showsOf: [{ name: p, shows: "0 0 0 0" }] }
steps:
    - { do: click, name: "g/point[2]", expect: { showsOf: [{ name: p, shows: "1 1 0 1" }] } }
    - { do: click, name: "g/point[1]", expect: { showsOf: [{ name: p, shows: "1 2 1 2" }] } }
```

```yaml case
name: a focus on an entry as drawn fires what names the entry, the list, or the component it came from for a focus, once each
doenetML: |
    <graph name="g"><list name="l" type="point"><point name="A">(1,2)</point> (3,4) (5,6)</list></graph>
    <number name="a">0</number><number name="b">0</number><number name="c">0</number><number name="z">0</number>
    <updateValue triggerWhenObjectsFocused="$l[2]" target="$a" newValue="$a+1"/><updateValue triggerWhenObjectsFocused="$l" target="$b" newValue="$b+1"/><updateValue triggerWhenObjectsFocused="$A" target="$c" newValue="$c+1"/><updateValue triggerWhenObjectsFocused="$l $l[2]" target="$z" newValue="$z+1"/>
    <p name="p">$a $b $c $z</p>
expect: { showsOf: [{ name: p, shows: "0 0 0 0" }] }
steps:
    - { do: focus, name: "g/point[2]", expect: { showsOf: [{ name: p, shows: "1 1 0 1" }] } }
    - { do: focus, name: "g/point[1]", expect: { showsOf: [{ name: p, shows: "1 2 1 2" }] } }
expectedFailures:
    cells:
        ref: "#5903"
        reason: "a focus isn't translated: the action throws"
        fails:
            - "after step 1 (focus): Error: the cells bridge has no renderer action point.pointFocused"
```

```yaml case
name: a click on an entry the list grows to fires what names it, one on another doesn't, and an entry dragged fires nothing
doenetML: |
    <number name="k">2</number><graph name="g"><list name="l" type="point"><repeatForSequence length="$k" valueName="v"><point>($v,1)</point></repeatForSequence></list></graph>
    <number name="n">0</number><updateValue triggerWhenObjectsClicked="$l[3]" target="$n" newValue="$n+1"/><updateValue name="grow" target="$k" newValue="3"/><p name="p">$n</p>
expect: { showsOf: [{ name: p, shows: "0" }], diagnostics: &i [{ level: info, marks: "$l[3]" }] }
steps:
    - { do: click, name: "g/point[2]", expect: { showsOf: [{ name: p, shows: "0" }], diagnostics: *i } }
    - { do: click, name: grow, expect: { showsOf: [{ name: p, shows: "0" }], diagnostics: *i } }
    - { do: drag, name: "g/point[3]", to: [4, 2], expect: { showsOf: [{ name: p, shows: "0" }], diagnostics: *i } }
    - { do: click, name: "g/point[3]", expect: { showsOf: [{ name: p, shows: "1" }], diagnostics: *i } }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info at load"
        fails:
            - 'after the load: no info at "$l[3]"'
            - 'after step 1 (click): no info at "$l[3]"'
            - 'after step 2 (click): no info at "$l[3]"'
            - 'after step 3 (drag): no info at "$l[3]"'
            - 'after step 4 (click): no info at "$l[3]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "$l[3]"'
            - 'after step 1 (click): no info at "$l[3]"'
            - 'after step 2 (click): no info at "$l[3]"'
            - 'after step 3 (drag): no info at "$l[3]"'
            - 'after step 4 (click): no info at "$l[3]"'
```

```yaml case
name: a trigger naming an entry by an index that changes fires for the entry it names now, with a name or not
principle: NAMES-1.3
doenetML: |
    <graph name="g"><list name="l" type="point">(1,2) <point name="B">(3,4)</point></list></graph><number name="i">2</number><number name="n">0</number>
    <updateValue triggerWhenObjectsClicked="$l[$i]" target="$n" newValue="$n+1"/><updateValue name="u" target="$i" newValue="1"/><p name="p">$n</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: click, name: "g/point[1]", expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: click, name: "g/point[2]", expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: click, name: u, expect: {} }
    - { do: click, name: "g/point[2]", expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: click, name: "g/point[1]", expect: { showsOf: [{ name: p, shows: "2" }] } }
expectedFailures:
    cells:
        ref: "#5801"
        reason: "the trigger never fires"
        fails:
            - 'after step 2 (click): p shows'
            - 'after step 4 (click): p shows'
            - 'after step 5 (click): p shows'
```

```yaml case
name: a click on an entry of a fixed list fires nothing, and a trigger naming an index that is no entry's never fires
principle: [INHERITANCE-1.1, DIAGNOSTICS-2.7]
doenetML: |
    <graph name="g"><list name="f" type="point" fixed><point>(1,2)</point> (3,4)</list><list name="l" type="point">(5,6) (7,8)</list></graph>
    <number name="a">0</number><number name="b">0</number><number name="c">0</number><p name="p">$a $b $c</p>
    <updateValue triggerWhenObjectsClicked="$f $f[1] $f[2]" target="$a" newValue="$a+1"/><updateValue triggerWhenObjectsClicked="$l[0]" target="$b" newValue="$b+1"/><updateValue triggerWhenObjectsClicked="$l[2.5]" target="$b" newValue="$b+1"/><updateValue triggerWhenObjectsClicked="$l[2]" target="$c" newValue="$c+1"/>
expect: { showsOf: [{ name: p, shows: "0 0 0" }], diagnostics: &e [{ level: error, marks: "$l[0]" }, { level: error, marks: "$l[2.5]" }] }
steps:
    - { do: click, name: "g/point[4]", expect: { showsOf: [{ name: p, shows: "0 0 1" }], diagnostics: *e } }
    - { do: click, name: "g/point[1]", expect: { showsOf: [{ name: p, shows: "0 0 1" }], diagnostics: *e } }
    - { do: click, name: "g/point[2]", expect: { showsOf: [{ name: p, shows: "0 0 1" }], diagnostics: *e } }
expectedFailures:
    cells:
        ref: "#5308"
        reason: "an entry written as text doesn't have the list's fixed"
        fails:
            - 'after step 3 (click): p shows'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: an action on an entry past the end of a list the DoenetML fixes does nothing, with an error at the index
doenetML: |
    <graph><list name="pl" type="point">(1,2) (3,4)</list></graph>
    <p name="v"><number name="n">0</number> <number name="m">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$pl[5] $pl"/>
    <callAction name="ca" target="$pl[5]" actionName="pointClicked"><label>C</label></callAction>
    <updateValue name="free" target="$m" newValue="$m+1"><label>F</label></updateValue>
expect:
    showsOf: [{ name: v, shows: "0 0" }]
    diagnostics:
        - { level: error, marks: "$pl[5]" }
        - { level: error, marks: "$pl[5]" }
steps:
    - do: click
      name: ca
      expect:
          showsOf: [{ name: v, shows: "0 0" }]
          diagnostics:
              - { level: error, marks: "$pl[5]" }
              - { level: error, marks: "$pl[5]" }
    - do: click
      name: free
      expect:
          showsOf: [{ name: v, shows: "0 1" }]
          diagnostics:
              - { level: error, marks: "$pl[5]" }
              - { level: error, marks: "$pl[5]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a literal index past a fixed end is silent"
        fails:
            - 'after the load: no error at "$pl[5]"'
            - 'after step 1 (click): no error at "$pl[5]"'
            - 'after step 2 (click): no error at "$pl[5]"'
```

```yaml case
principle: ACTIONS-1.5
name: a callAction on an entry of a list of intervals runs the interval's action, and one an interval doesn't have is an error at load
doenetML: |
    <graph><list name="il" type="interval">(1,2) [3,4]</list></graph>
    <p name="v"><number name="n2">0</number> <number name="nAll">0</number></p>
    <updateValue target="$n2" newValue="$n2+1" triggerWhenObjectsClicked="$il[2]"/>
    <updateValue target="$nAll" newValue="$nAll+1" triggerWhenObjectsClicked="$il"/>
    <p name="b"><callAction name="ca" target="$il[2]" actionName="mathClicked"><label>C</label></callAction> <callAction name="other" target="$il[2]" actionName="numberClicked"><label>O</label></callAction></p>
expect:
    showsOf: [{ name: v, shows: "0 0" }, { name: b, shows: "C ⟦⟧" }]
    diagnostics:
        - { level: error, marks: actionName="numberClicked" }
steps:
    - do: click
      name: ca
      expect:
          showsOf: [{ name: v, shows: "1 1" }, { name: b, shows: "C ⟦⟧" }]
          diagnostics:
              - { level: error, marks: actionName="numberClicked" }
expectedFailures:
    js:
        ref: "#3934"
        reason: "a button, with a warning when it is clicked, not an error at load"
        fails:
            - "after the load: b shows"
            - 'after the load: no error at "actionName=\"numberClicked\""'
            - "after step 1 (click): b shows"
            - 'after step 1 (click): no error at "actionName=\"numberClicked\""'
    cells:
        ref: "#4695"
        reason: "a callAction whose target is an entry of a list of intervals is refused, and its click throws"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "actionName=\"numberClicked\""'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"ca\" target=\"$il[2]\"'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"other\" target=\"$il[2]\"'
            - 'after step 1 (click): v shows'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "actionName=\"numberClicked\"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"ca\" target=\"$il[2]\" actionName=\"mathClicked\"><label>C</label></callAction>"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"other\" target=\"$il[2]\" actionName=\"numberClicked\"><label>O</label>'
```

```yaml case
principle: [ACTIONS-1.5, callAction.action-name]
name: a callAction on an entry runs the action of the entry's tag, named in any letter case, and one the tag doesn't have is an error at load
doenetML: |
    <graph><list name="pl" type="point">(1,2) (3,4)</list></graph>
    <graph><list name="ml" type="math">x y</list></graph>
    <p name="v"><number name="n">0</number> <number name="nm">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$pl[2]"/>
    <updateValue target="$nm" newValue="$nm+1" triggerWhenObjectsClicked="$ml[2]"/>
    <p name="b"><callAction name="ca" target="$pl[2]" actionName="POINTclicked"><label>C</label></callAction> <callAction name="bad" target="$pl[2]" actionName="noSuchAction"><label>B</label></callAction> <callAction name="otherType" target="$ml[2]" actionName="numberClicked"><label>T</label></callAction> <callAction name="otherMove" target="$ml[2]" actionName="moveNumber"><label>M</label></callAction> <callAction name="mc" target="$ml[2]" actionName="mathClicked"><label>K</label></callAction></p>
expect:
    showsOf: [{ name: v, shows: "0 0" }, { name: b, shows: "C ⟦⟧ ⟦⟧ ⟦⟧ K" }]
    diagnostics:
        - { level: error, marks: actionName="noSuchAction" }
        - { level: error, marks: actionName="numberClicked" }
        - { level: error, marks: actionName="moveNumber" }
steps:
    - do: click
      name: ca
      expect:
          showsOf: [{ name: v, shows: "1 0" }, { name: b, shows: "C ⟦⟧ ⟦⟧ ⟦⟧ K" }]
          diagnostics:
              - { level: error, marks: actionName="noSuchAction" }
              - { level: error, marks: actionName="numberClicked" }
              - { level: error, marks: actionName="moveNumber" }
    - do: click
      name: mc
      expect:
          showsOf: [{ name: v, shows: "1 1" }, { name: b, shows: "C ⟦⟧ ⟦⟧ ⟦⟧ K" }]
          diagnostics:
              - { level: error, marks: actionName="noSuchAction" }
              - { level: error, marks: actionName="numberClicked" }
              - { level: error, marks: actionName="moveNumber" }
expectedFailures:
    js:
        ref: "#3934"
        reason: "buttons, each with a warning when clicked, not an error at load"
        fails:
            - "after the load: b shows"
            - 'after the load: no error at "actionName=\"noSuchAction\""'
            - 'after the load: no error at "actionName=\"numberClicked\""'
            - 'after the load: no error at "actionName=\"moveNumber\""'
            - "after step 1 (click): b shows"
            - 'after step 1 (click): no error at "actionName=\"noSuchAction\""'
            - 'after step 1 (click): no error at "actionName=\"numberClicked\""'
            - 'after step 1 (click): no error at "actionName=\"moveNumber\""'
            - "after step 2 (click): b shows"
            - 'after step 2 (click): no error at "actionName=\"noSuchAction\""'
            - 'after step 2 (click): no error at "actionName=\"numberClicked\""'
            - 'after step 2 (click): no error at "actionName=\"moveNumber\""'
    cells:
        ref: "#3934, #4695"
        reason: "no diagnostic for an action an entry of a list of points doesn't have, and a callAction whose target is an entry of a list of maths is refused, and its click throws"
        fails:
            - 'after the load: b shows'
            - 'after the load: no error at "actionName=\"noSuchAction\""'
            - 'after the load: no error at "actionName=\"numberClicked\""'
            - 'after the load: no error at "actionName=\"moveNumber\""'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"otherType\" target=\"$ml[2]\"'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"otherMove\" target=\"$ml[2]\"'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"mc\" target=\"$ml[2]\"'
            - 'after step 1 (click): b shows'
            - 'after step 1 (click): no error at "actionName=\"noSuchAction\""'
            - 'after step 1 (click): no error at "actionName=\"numberClicked\""'
            - 'after step 1 (click): no error at "actionName=\"moveNumber\""'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"otherType\" target=\"$ml[2]\"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"otherMove\" target=\"$ml[2]\"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"mc\" target=\"$ml[2]\"'
            - 'after step 2 (click): v shows'
            - 'after step 2 (click): b shows'
            - 'after step 2 (click): no error at "actionName=\"noSuchAction\"'
            - 'after step 2 (click): no error at "actionName=\"numberClicked\"'
            - 'after step 2 (click): no error at "actionName=\"moveNumber\"'
            - 'after step 2 (click): unexpected error cells-unsupported at "<callAction name=\"otherType\" target=\"$ml[2]\" actionName=\"numberClicked\"><label>T</label>'
            - 'after step 2 (click): unexpected error cells-unsupported at "<callAction name=\"otherMove\" target=\"$ml[2]\" actionName=\"moveNumber\"><label>M</label>'
            - 'after step 2 (click): unexpected error cells-unsupported at "<callAction name=\"mc\" target=\"$ml[2]\" actionName=\"mathClicked\"><label>K</label></callAction>"'
```

```yaml case
principle: [legend.for-object, DIAGNOSTICS-2.7]
name: a legend's label for an entry takes the entry's style, and one for an index past the end of a list the DoenetML fixes is an error and isn't drawn
doenetML: |
    <graph>
      <list name="pl" type="point"><point styleNumber="2">(1,2)</point> (3,4)</list>
      <legend name="lg"><label forObject="$pl[2]">second</label><label forObject="$pl[1]">first</label><label forObject="$pl[5]">none</label></legend>
    </graph>
expect:
    renders:
        lg:
            entries:
                - { swatch: marker, label: second, style: { markerColor: "#1f5dff" } }
                - { swatch: marker, label: first, style: { markerColor: "#D4042D" } }
    diagnostics:
        - { level: error, marks: "$pl[5]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a literal index past a fixed end is silent"
        fails:
            - 'after the load: no error at "$pl[5]"'
```

```yaml case
principle: [legend.for-object, legend.unpaired-labels]
name: a legend's label for an entry of a list drawn only in another graph isn't drawn, with an error at forObject
doenetML: |
    <graph><list name="pl" type="point">(1,2) (3,4)</list></graph>
    <graph>
      <list type="point">(1,2) (3,4)</list>
      <legend name="lg"><label forObject="$pl[2]">elsewhere</label></legend>
    </graph>
expect:
    renders: { lg: { entries: [] } }
    diagnostics:
        - { level: error, marks: 'forObject="$pl[2]"' }
expectedFailures:
    js:
        ref: "#5234, #4707"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "forObject=\"$pl[2]\""'
    cells:
        ref: "#5234"
        reason: "a warning at the label"
        fails:
            - 'after the load: no error at "forObject=\"$pl[2]\""'
            - 'after the load: unexpected warning cells-legend-label-unpaired at "<label forObject=\"$pl[2]\">elsewhere</label>"'
```

```yaml case
principle: [legend.for-object, DIAGNOSTICS-2.7]
name: a legend's label for an entry the list grows to is drawn once the entry is there, with an info from the load
doenetML: |
    <graph>
      <list name="pl" type="point"><repeatForSequence length="$k" valueName="v"><point>($v,1)</point></repeatForSequence></list>
      <legend name="lg"><label forObject="$pl[3]">third</label></legend>
    </graph>
    <p name="v"><integer name="k">2</integer></p>
    <updateValue name="grow" target="$k" newValue="3"><label>G</label></updateValue>
    <updateValue name="shrink" target="$k" newValue="2"><label>S</label></updateValue>
expect:
    showsOf: [{ name: v, shows: "2" }]
    renders: { lg: { entries: [] } }
    diagnostics:
        - { level: info, marks: "$pl[3]" }
steps:
    - do: click
      name: grow
      expect:
          showsOf: [{ name: v, shows: "3" }]
          renders: { lg: { entries: [{ swatch: marker, label: third }] } }
    - do: click
      name: shrink
      expect:
          showsOf: [{ name: v, shows: "2" }]
          renders: { lg: { entries: [] } }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info: an index past an end that can change is silent"
        fails:
            - 'no info at "$pl[3]"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$pl[3]"'
```

```yaml case
name: a click on an entry is a click on the point it comes from, and on no other
doenetML: |
    <graph><list name="pl" type="point"><point name="A">(1,2)</point> (3,4)</list></graph>
    <p name="p"><number name="n">0</number></p><updateValue name="uv" target="$n" newValue="$n+1" triggerWhenObjectsClicked="$A"/>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: click, name: "pl[2]", expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: click, name: "pl[1]", expect: { showsOf: [{ name: p, shows: "1" }] } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the case runner can't name an entry of a list on this core"
        fails:
            - 'after step 1 (click): Error: "pl[2]" does not resolve: notFound'
```

### LISTS-1.5: a hidden entry is not drawn but still counts; a list's own attributes act on its entries

**Rule.** For every list:

1. **A hidden entry is not drawn**, so it is not in the text shown by what holds it, such as a
   `<p>`. It still counts for indices (`$l[k]` keeps its meaning), and wherever the list is read
   as a value: `<math>($l)</math>` and `<text>$l</text>` include it (VALUES-2.2).
2. **A reference follows the entry's own `hide`.** `$l[k]` placed elsewhere is hidden when its
   source has a `hide` of its own, unless the reference sets `hide` itself, and shown when only
   something holding it is hidden: the list, or a hidden list or group between the entry and the
   list (INHERITANCE-2.4). `$l` placed elsewhere keeps an entry hidden when its source is hidden.
3. **Properties are values and include hidden entries:** `numItems`, an index, and `$l[k].text`.
4. **A copy hides the same entries as its source** (COPIES-1.1).
5. **A list's own attributes act on its entries.** For the **display settings** (`displayDigits`,
   `displayDecimals`, `padZeros`, …), what is written closest to where the value is shown wins: an
   entry's come from the first of these that applies: (1) what is written on the item in the list,
   an extend written there included; (2) what is written on the list; (3) what the value brings with
   it: its source's written setting, or a tag's own digits (what a `<round>` rounds to, a math
   input's 10 digits); (4) what is written on a container around the list (INHERITANCE-1.8); (5)
   the usual default. So with `<number name="n" displayDigits="5">3.14159265</number>`,
   `<list displayDigits="3">$n <number displayDigits="5">3.14159265</number> <number extend="$n" displayDigits="4"/></list>`
   shows `3.14, 3.1416, 3.142`. An extend or a copy of a whole list that writes a display setting
   is a list writing it: the items written in the source list keep their own. This order is for
   the display settings only. For every other attribute (`styleNumber`, `fixed`, `hide`, …), a
   list's own act as a container's do (INHERITANCE-1.5): they fill in what an entry's source
   doesn't set, and never override or clear it. `hide="false"` on a list doesn't reveal entries
   whose sources are hidden; an entry's own `styleNumber` wins, and the list's applies where the
   source sets none. To override many entries, write an extend of each.
6. **A tag that reads its children while ignoring its own hiding** (a `<choice>`'s text, the
   child an `<li>` leads with, a `<chart>`'s series) counts a child exactly when it would be drawn
   if the tag were shown, counting everything between them, the list included.

**Examples.**

| Written                                                                                                                                    | Result                     |
| ------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------- |
| `<list name="l"><number hide>1</number><number>2</number></list><text>$l</text><p>$l[1]</p>`                                               | shows `2 1, 2`             |
| `<list name="l" hide><math>x</math><math>y</math></list><p>$l[1]</p>`                                                                      | shows `x`                  |
| `<list name="l"><math hide>x</math><math>y</math></list><p>$l</p><math>($l)</math>`                                                        | shows `y y (x, y)`         |
| `<collect componentType="math" from="$g" hide="false"/><group name="g"><math hide>x</math><math>y</math></group>`                          | shows `y y`                |
| `<list name="l" styleNumber="2"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><p>$l[1].styleNumber $l[2].styleNumber</p>` | shows `(1, 2), (3, 4) 3 2` |
| `<number name="n" displayDigits="5">3.14159265</number><p><list displayDigits="3">$n <number displayDigits="5">3.14159265</number> <number extend="$n" displayDigits="4"/></list></p>` | shows `3.1416 3.14, 3.1416, 3.142` |
| `<p><list><round numDecimals="4">3.14159265</round></list> <list displayDigits="2"><round numDecimals="4">3.14159265</round></list></p>` | shows `3.1416 3.1` |

**Why.** `hide` on an entry means what it means on any component, and every list is one family.

**Related.** LISTS-2.7, LISTS-1.4, INHERITANCE-1.5, INHERITANCE-2.4, VALUES-2.2.

**Status.** Known violations: #4657 (the JavaScript core: a list's usual default digits win over the
digits a tag shows of its own, such as a round's, and a `<sort>` or `<shuffle>` takes no display
settings), #4658 (the cells core: a list's usual default digits win over what an entry's value
brings, an extend written in a list keeps its source's settings over the list's, and a sort's or
shuffle's settings win over an item written in it), #4283 (the JavaScript core: an extend's display
settings override an entry's own), #4278 (the cells core: what a `<group hide>` hides in a typed
list is drawn, or refused, and counts in a choice's text), #5782 (the cells core: an entry of a list or a
collect of points loses the style of its source, its list or its graph), #5784 (the cells core:
`styleNumber` after an index into a sort or a shuffle is refused).

**Cases.**

```yaml case
name: a hidden entry isn't drawn but counts as a value
doenetML: <list name="l"><number hide>1</number><number>2</number></list><text>$l</text><p>$l[1]</p>
expect: { shows: "2 1, 2" }
```

```yaml case
principle: INHERITANCE-2.4
name: an entry of a hidden list is shown by reference
doenetML: <list name="l" hide><math>x</math><math>y</math></list><p>$l[1]</p>
expect: { shows: x }
```

```yaml case
principle: LISTS-2.9
name: a reference to the list keeps the entry hidden; brackets include it
doenetML: <list name="l"><math hide>x</math><math>y</math></list><p>$l</p><math>($l)</math>
expect: { shows: "y y (x, y)" }
```

```yaml case
principle: INHERITANCE-1.5
name: a collect's hide=false doesn't reveal a hidden source
doenetML: <collect componentType="math" from="$g" hide="false"/><group name="g"><math hide>x</math><math>y</math></group>
expect: { shows: y y }
```

```yaml case
principle: INHERITANCE-1.5
name: an entry's own style wins; the list's fills in
doenetML: <list name="l" styleNumber="2"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><p>$l[1].styleNumber $l[2].styleNumber</p>
expect:
    shows: "(1, 2), (3, 4) 3 2"
    diagnostics:
        - { level: info, marks: styleNumber="3", code: doenet-i0067 }
```

```yaml case
name: a collect's own hide hides what it shows as the hide changes, while it follows its source
doenetML: |
    <mathInput name="n" prefill="2"/>
    <p><repeatForSequence name="r" length="$n" valueName="v"><math>$v</math></repeatForSequence></p>
    <booleanInput name="h"/>
    <p>c: <collect hide="$h" componentType="math" from="$r"/></p>
expect: { shows: "[2] 1, 2 [false] c: 1, 2", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: setBoolean, name: h, value: true, expect: { shows: "[2] 1, 2 [true] c:" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] 1, 2, 3 [true] c:" } }
    - { do: setBoolean, name: h, value: false, expect: { shows: "[3] 1, 2, 3 [false] c: 1, 2, 3" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1 [false] c: 1" } }
    - { do: setBoolean, name: h, value: true, expect: { shows: "[1] 1 [true] c:" } }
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
principle: INHERITANCE-1.5
name: a collect keeps a hidden source hidden, its hide="false" too; an extend that sets hide shows it
doenetML: |
    <p name="p1"><text hide>secret</text><text>public</text></p>
    <p>A: <collect componentType="text" from="$p1"/></p>
    <p>B: <collect name="c" componentType="text" from="$p1" hide="false"/></p>
    <p>C: <text extend="$c[1]" hide="false"/>|$c[1]|</p>
expect: { shows: "public A: public B: public C: secret||" }
```

```yaml case
principle: INHERITANCE-1.5
name: a collect's fixed fills in what an entry's source doesn't set, as it changes
doenetML: |
    <booleanInput name="f"/>
    <graph name="g1"><point name="A">(1,2)</point><point name="B" fixed="false">(3,4)</point></graph>
    <graph><collect componentType="point" from="$g1" fixed="$f" name="c"/></graph>
expect:
    references:
        - { ref: "$c[1].fixed", value: false }
        - { ref: "$c[2].fixed", value: false }
steps:
    - do: setBoolean
      name: f
      value: true
      expect:
          references:
              - { ref: "$c[1].fixed", value: true }
              - { ref: "$c[2].fixed", value: false }
              - { ref: "$A.fixed", value: false }
    - do: setBoolean
      name: f
      value: false
      expect:
          references:
              - { ref: "$c[1].fixed", value: false }
              - { ref: "$c[2].fixed", value: false }
expectedFailures:
    js:
        ref: "#3882"
        reason: 'the collect''s fixed overrides the fixed="false" the source writes'
        fails:
            - "after step 1 (setBoolean): $c[2].fixed is"
```

```yaml case
principle: INHERITANCE-1.8
name: "a collect shows its entries as their sources do, and the display settings it writes decide over theirs"
doenetML: |
    <section name="s">
      <math displayDigits="2">3.14159265</math>
      <math>2.718281828</math>
      <math hide>x</math>
      <number displayDecimals="1">1.2345</number>
    </section>
    <p><collect componentType="math" from="$s" /></p>
    <p><collect componentType="number" from="$s" /></p>
    <p><collect componentType="math" from="$s" displayDigits="5" /></p>
expect:
    shows: "3.1 2.72 1.2 3.1, 2.72 1.2 3.1416, 2.7183"
```

```yaml case
principle: INHERITANCE-1.8
name: "a collect's display settings fill in its entries'"
doenetML: |
    <section name="sec">
      <number>123456789012345678901234</number>
      <number>0.00000000000001234</number>
    </section>
    <p><collect componentType="number" from="$sec" avoidScientificNotation /></p>
expect:
    shows: "1.2345678901234569 * 10^23 1.23 * 10^(-14) 123456789012345690000000, 0.0000000000000123"
```

```yaml case
principle: INHERITANCE-1.8
name: a list's reading settings act on its pieces and fill in for a math in it, whose own win
doenetML: |
    <p><list>f(x) h(x) a(x)</list>|<list functionSymbols="h">f(x) h(x) a(x)</list>|<list functionSymbols="h a"><math functionSymbols="g">h(x)</math> <math functionSymbols="g">g(x)</math> a(x)</list></p>
    <p><list splitSymbols="false">xy yz</list>|<list splitSymbols="false">xy <math splitSymbols>yz</math> <math>zx</math></list></p>
    <setup><math name="s">u</math><math name="t">w</math></setup><p><list referencesAreFunctionSymbols="$s">$s(x) $t(x)</list>|<list referencesAreFunctionSymbols="$s"><math>$s(x)</math> <math referencesAreFunctionSymbols="$t">$s(x)</math></list></p>
    <p><list>1E-12 3E2</list>|<list parseScientificNotation>3E2 <math>2E1</math> <math parseScientificNotation="false">2E1</math></list></p>
expect:
    shows: "f(x), h x, a x|f x, h(x), a x|h x, g(x), a(x) \\operatorname{xy}, \\operatorname{yz}|\\operatorname{xy}, y z, \\operatorname{zx} u(x), w x|u(x), u x 1 E - 12, 3 \\operatorname{E2}|300, 20, 2 \\operatorname{E1}"
```

```yaml case
name: a sampler's display settings act on the numbers it draws
doenetML: <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="5 3 2" numDraws="10" displayDecimals="2" padZeros/></p>
expect: { shows: "5.00, 3.00, 2.00" }
```

```yaml case
principle: INHERITANCE-2.4
name: a hidden list's reference and a hidden entry keep their places in a list but aren't drawn; an extend with hide false is
doenetML: |
    <p><list name="h" type="boolean" hide>true true false</list></p>
    <p><list name="l" type="boolean"><boolean>false</boolean> $h <boolean hide>true</boolean> <list extend="$h" hide="false"/></list></p>
    <p><list extend="$l" maxNumber="6"/> $l.numItems</p>
expect:
    shows: "false, true, true, false false, true 8"
    references:
        - { ref: "$l[2]", value: true }
        - { ref: "$l[3]", value: true }
        - { ref: "$l[4]", value: false }
        - { ref: "$l[5]", value: true }
```

```yaml case
principle: [INHERITANCE-1.8, NAMES-1.7]
name: an entry keeps its own display settings where it is read by index, and one reading it takes the list's
doenetML: <p><list name="L" type="number" displayDigits="2"><number displayDigits="5">pi</number><number>$L[1]+1</number></list>|$L[1]|$L[2]</p>
expect: { shows: "3.1416, 4.1|3.1416|4.1" }
```

```yaml case
principle: INHERITANCE-1.8
name: an entry written in a list keeps its own display settings, and the list's decide over those a referenced entry's source writes
doenetML: |
    <math name="a" displayDigits="5">1.41421356</math>
    <p name="pl"><list type="math" displayDigits="2">3.14159265 <math displayDigits="6">2.718281828</math> <math padZeros>1</math></list></p>
    <p name="pr"><list type="math" displayDigits="2">$a</list></p>
    <p name="pn"><list type="math">$a</list></p>
expect:
    showsOf:
        - { name: pl, shows: "3.1, 2.71828, 1.0" }
        - { name: pr, shows: "1.4" }
        - { name: pn, shows: "1.4142" }
```

```yaml case
principle: INHERITANCE-1.8
name: in a list, an item's own display settings win, then the list's, then those its value's source writes
doenetML: |
    <number displayDigits="5" name="n">3.14159265</number>
    <p name="p"><list displayDigits="3">$n <number displayDigits="5">3.14159265</number> <number extend="$n" displayDigits="4"/></list></p>
    <p name="q"><list displayDigits="3"><number extend="$n"/></list></p>
expect:
    showsOf:
        - { name: p, shows: "3.14, 3.1416, 3.142" }
        - { name: q, shows: "3.14" }
```

```yaml case
principle: [INHERITANCE-1.8, VALUES-2.1]
name: in a list writing no display setting, a round and a math input's value show their own digits; a list's displayDigits decides over them
doenetML: |
    <mathInput name="mi" prefill="3.14159265"/>
    <p name="a"><list><round numDecimals="4">3.14159265</round> $mi</list></p>
    <p name="b"><list type="number"><round numDecimals="4">3.14159265</round> $mi</list></p>
    <p name="c"><list type="math"><round numDecimals="4">3.14159265</round> $mi</list></p>
    <p name="d"><list displayDigits="2"><round numDecimals="4">3.14159265</round> $mi</list></p>
    <p name="e"><list type="number" displayDigits="2"><round numDecimals="4">3.14159265</round> $mi</list></p>
    <p name="f"><list type="math" displayDigits="2"><round numDecimals="4">3.14159265</round> $mi</list></p>
expect:
    showsOf:
        - { name: a, shows: "3.1416, 3.14159265" }
        - { name: b, shows: "3.1416, 3.14159265" }
        - { name: c, shows: "3.1416, 3.14159265" }
        - { name: d, shows: "3.1, 3.1" }
        - { name: e, shows: "3.1, 3.1" }
        - { name: f, shows: "3.1, 3.1" }
expectedFailures:
    js:
        ref: "#4657"
        reason: "the list's usual default digits win over the round's and the math input's own: 3.14, 3.14"
        fails:
            - "after the load: a shows"
            - "after the load: b shows"
            - "after the load: c shows"
```

```yaml case
name: a mathList reading a repeat of rounds, an extend of it or two of its entries shows each round's digits
doenetML: |
    <list type="number" name="l">1 2 -3</list>
    <p name="p"><repeat name="r" for="$l" valueName="v"><round numDecimals="10">$v/7</round></repeat></p>
    <p name="p3"><mathList>$r</mathList></p>
    <p name="p4"><mathList extend="$r" /></p>
    <p name="p5"><mathList>$r[1] $r[2]</mathList></p>
expect:
    showsOf:
        - { name: p3, shows: "0.1428571429, 0.2857142857, -0.4285714286" }
        - { name: p4, shows: "0.1428571429, 0.2857142857, -0.4285714286" }
        - { name: p5, shows: "0.1428571429, 0.2857142857" }
    diagnostics:
        - { level: warning, marks: "<mathList>$r</mathList>", code: doenet-w0267 }
        - { level: warning, marks: '<mathList extend="$r" />', code: doenet-w0267 }
        - { level: warning, marks: "<mathList>$r[1] $r[2]</mathList>", code: doenet-w0267 }
expectedFailures:
    js:
        ref: "#4657"
        reason: "the mathList's usual default digits win over each round's own: 0.143, 0.286, -0.429"
        fails:
            - "after the load: p3 shows"
            - "after the load: p4 shows"
            - "after the load: p5 shows"
```

```yaml case
name: a sort's and a shuffle's display settings decide over those an entry's source writes, and an item written in them keeps its own
doenetML: |
    <number displayDigits="5" name="n">3.14159265</number>
    <p name="s"><sort displayDigits="3">$n <number displayDigits="5">2.718281828</number> 1.41421356</sort></p>
    <p name="h"><shuffle displayDigits="3">$n</shuffle></p>
expect:
    showsOf:
        - { name: s, shows: "1.41, 2.7183, 3.14" }
        - { name: h, shows: "3.14" }
expectedFailures:
    js:
        ref: "#4657"
        reason: "displayDigits is an invalid attribute on a <sort> and a <shuffle>: $n shows its source's 3.1416"
        fails:
            - "after the load: s shows"
            - "after the load: h shows"
            - 'after the load: unexpected error doenet-e0004 at "displayDigits=\"3\""'
```

```yaml case
principle: [COPIES-1.9, COPIES-1.5]
name: a copy or an extend of a list writing displayDigits fills in what an entry doesn't set, and copies keep the source's settings and the entry's own
doenetML: |
    <setup><list name="l" type="math"><math displayDigits="2">2.7182818</math> 3.14159265</list>
    <list name="n" type="number">3.14159265</list>
    <list name="l4" type="math" displayDigits="5"><math displayDigits="2">2.7182818</math> 3.14159265</list>
    <list name="nd" type="number" displayDecimals="3"><number displayDigits="2">2.7182818</number> 3.14159265</list></setup>
    <p name="cl"><list copy="$l" displayDigits="4"/></p><p name="el"><list extend="$l" displayDigits="4"/></p>
    <p name="ce"><math copy="$l[2]" displayDecimals="1"/></p><p name="il"><list type="math" displayDigits="5"><math copy="$l[2]"/></list></p>
    <p name="cn"><number copy="$n[1]" displayDecimals="1"/></p>
    <p name="cs"><list copy="$l4"/></p><p name="es"><list extend="$l4"/></p><p name="cnl"><list copy="$nd"/></p><p name="enl"><list extend="$nd"/></p>
expect:
    showsOf:
        - { name: cl, shows: "2.7, 3.142" }
        - { name: el, shows: "2.7, 3.142" }
        - { name: ce, shows: "3.1" }
        - { name: il, shows: "3.1416" }
        - { name: cn, shows: "3.1" }
        - { name: cs, shows: "2.7, 3.1416" }
        - { name: es, shows: "2.7, 3.1416" }
        - { name: cnl, shows: "2.7, 3.142" }
        - { name: enl, shows: "2.7, 3.142" }
expectedFailures:
    js:
        ref: "#4283"
        reason: "the display settings written on a copy and an extend of the list replace the entry's own displayDigits"
        fails:
            - "after the load: cl shows"
            - "after the load: el shows"
```

```yaml case
principle: [REFERENCES-2.5, COPIES-2.3]
name: a list's padZeros reaches an entry writing its own displayDigits, and an extend or a copy writing displayDigits keeps the source's padZeros and not its displayDecimals
doenetML: |
    <setup><list name="l" type="number" displayDecimals="3" padZeros>1 2.7182818</list></setup>
    <p name="a"><list type="number" displayDecimals="3" padZeros><number displayDigits="2">2</number> 1</list></p>
    <p name="b">$l|<list extend="$l" displayDigits="5"/>|<list copy="$l" displayDigits="5"/></p>
expect:
    showsOf:
        - { name: a, shows: "2.0, 1.000" }
        - { name: b, shows: "1.000, 2.718|1.0000, 2.7183|1.0000, 2.7183" }
```

```yaml case
principle: LISTS-1.1
name: a list operator's display settings act on its results, shown, indexed and in an extend, and asList is read with a warning
doenetML: |
    <setup><cumulativeSum name="cum" displayDigits="2">1.234 2.345 3.456</cumulativeSum><tally name="t" displayDecimals="1">1 2 2</tally></setup>
    <p>$cum|<math>($cum)</math>|$cum[2]|<cumulativeSum extend="$cum"/>|$t|<sum>$t</sum>|<cumulativeSum asList="false">1 2 3</cumulativeSum></p>
expect:
    shows: "1.2, 3.6, 7|(1.23, 3.58, 7.04)|3.6|1.2, 3.6, 7|1, 2|3|136"
    diagnostics:
        - { level: warning, marks: asList="false", code: doenet-w0108 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
```

```yaml case
name: a list operator's display settings from a value reach its results in a sort, a copy and an extend, as the value changes
doenetML: |
    <mathInput name="dd" prefill="2"/><booleanInput name="pz"/>
    <setup><number name="d">$dd</number><cumulativeSum name="c" displayDigits="$d">9.1234 0.9 0.1</cumulativeSum><cumulativeSum name="c2" padZeros displayDecimals="2">3 -1 5</cumulativeSum><cumulativeSum name="c3">9.5 0.5 -2</cumulativeSum><tally name="t" displayDigits="$d" padZeros="$pz">1 1 2</tally><sort name="s">$c</sort></setup>
    <p><sort>$c</sort>|<sort>$c2</sort>|<sort>$c 5</sort>|<sort sortByProp="number">$c3</sort>|<sortIndices sortByProp="number">$c3</sortIndices>|$s[2]</p>
    <p><math copy="$c[2]"/>|<number copy="$t[1]"/>|<math extend="$c[2]"/>|<cumulativeSum copy="$c"/></p>
expect:
    shows: "[2] [false] 9.1, 10, 10|2.00, 3.00, 7.00|5, 9.1, 10, 10|8, 9.5, 10|3, 1, 2|10 10|2|10|9.1, 10, 10"
    diagnostics:
        - { level: info, marks: 'displayDigits="$d"' }
        - { level: info, marks: 'displayDigits="$d"' }
steps:
    - do: typeMath
      name: dd
      value: "4"
      expect: { shows: "[4] [false] 9.123, 10.02, 10.12|2.00, 3.00, 7.00|5, 9.123, 10.02, 10.12|8, 9.5, 10|3, 1, 2|10.02 10.02|2|10.02|9.123, 10.02, 10.12" }
    - do: setBoolean
      name: pz
      value: true
      expect: { shows: "[4] [true] 9.123, 10.02, 10.12|2.00, 3.00, 7.00|5, 9.123, 10.02, 10.12|8, 9.5, 10|3, 1, 2|10.02 10.02|2.000|10.02|9.123, 10.02, 10.12" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "displayDigits=\"$d\""'
    cells:
        ref: "#3494"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$d\""'
```

```yaml case
principle: INHERITANCE-2.4
name: a reference to a hidden list operator is hidden with it as its hide changes, and its results collected on their own are shown
doenetML: |
    <booleanInput name="show"/>
    <section name="sec"><cumulativeSum name="cum" hide="not $show">1 2</cumulativeSum></section>
    <group name="g"><cumulativeSum hide>1 2</cumulativeSum></group>
    <group name="gRef">$cum</group>
    <p name="pRef">A $cum</p>
    <p>B <collect componentType="math" from="$sec"/>|C <collect componentType="cumulativeSum" from="$sec"/>|D <cumulativeSum extend="$cum"/>|E $g|F $gRef</p>
    <p hide>H $cum</p>
    <div>$pRef</div>
expect: { shows: "[false] A B 1, 3|C |D |E |F A" }
steps:
    - { do: setBoolean, name: show, value: true, expect: { shows: "[true] 1, 3 1, 3 A 1, 3 B 1, 3|C 1, 3|D 1, 3|E |F 1, 3 A 1, 3" } }
```

```yaml case
principle: LISTS-2.7
name: an entry whose source's hide follows a value is drawn as it changes, and its hide follows
doenetML: |
    <booleanInput name="h"/>
    <p><list name="nl" type="number"><number hide="$h">1</number><number>2</number></list></p>
    <graph><list name="pl" type="point"><point hide="$h">(1,2)</point><point>(3,4)</point></list></graph>
    <p>$nl[1].hide $pl[1].hide</p>
expect: { shows: "[false] 1, 2 [graph: point, point] false false" }
steps:
    - { do: setBoolean, name: h, value: true, expect: { shows: "[true] 2 [graph: point] true true" } }
```

```yaml case
name: a choice's text leaves out a hidden entry and a hidden list, as their hide changes
doenetML: |
    <booleanInput name="h"/>
    <list name="tl" type="text"><text hide="$h">a</text><text>b</text></list>
    <collect name="cr" hide="false" from="$s" componentType="text"/>
    <section name="s"><text hide>x</text><text>y</text></section>
    <list name="hl" type="text" hide><text>u</text></list>
    <choiceInput inline><choice name="c1">$tl</choice><choice name="c2">$cr</choice><choice name="c3">$hl[1]</choice></choiceInput>
    <choiceInput><choice name="c4"><list type="number" hide="$h">1 2</list> r</choice></choiceInput>
expect:
    shows: "[false] a, b y y [] []"
    references:
        - { ref: $c1.text, value: "a, b" }
        - { ref: $c2.text, value: "y" }
        - { ref: $c3.text, value: "u" }
        - { ref: $c4.text, value: "1, 2 r" }
steps:
    - do: setBoolean
      name: h
      value: true
      expect:
          shows: "[true] b y y [] []"
          references:
              - { ref: $c1.text, value: "b" }
              - { ref: $c2.text, value: "y" }
              - { ref: $c3.text, value: "u" }
              - { ref: $c4.text, value: " r" }
    - do: setBoolean
      name: h
      value: false
      expect:
          shows: "[false] a, b y y [] []"
          references:
              - { ref: $c1.text, value: "a, b" }
              - { ref: $c4.text, value: "1, 2 r" }
```

```yaml case
principle: INHERITANCE-2.4
name: a choice's text, like a paragraph, leaves out a hidden list, group, collect, sequence, sort or sampler and a reference to one, but not an entry of a hidden list
doenetML: |
    <setup>
      <textList name="tl" hide>q</textList>
      <section name="s"><text>q</text></section>
      <group name="g" hide><text>q</text></group>
      <sequence name="seq" hide from="1" to="2"/>
      <repeatForSequence name="rs" hide from="1" to="2" valueName="v">$v</repeatForSequence>
    </setup>
    <collect name="c" hide componentType="text" from="$s"/>
    <choiceInput><choice name="ch1"><textList hide>q</textList> r</choice></choiceInput><p>1: <textList hide>q</textList> r</p>
    <choiceInput><choice name="ch2"><group hide><text>q</text></group> r</choice></choiceInput><p>2: <group hide><text>q</text></group> r</p>
    <choiceInput><choice name="ch3">$tl r</choice></choiceInput><p>3: $tl r</p>
    <choiceInput><choice name="ch4">$g r</choice></choiceInput><p>4: $g r</p>
    <choiceInput><choice name="ch5">$tl[1] r</choice></choiceInput><p>5: $tl[1] r</p>
    <choiceInput><choice name="ch6"><textList extend="$tl"/> r</choice></choiceInput><p>6: <textList extend="$tl"/> r</p>
    <choiceInput><choice name="ch7"><group hide><textList>q</textList></group> r</choice></choiceInput><p>7: <group hide><textList>q</textList></group> r</p>
    <choiceInput><choice name="ch8">$c r</choice></choiceInput><p>8: $c r</p>
    <choiceInput><choice name="ch9"><collect hide componentType="text" from="$s"/> r</choice></choiceInput><p>9: <collect hide componentType="text" from="$s"/> r</p>
    <choiceInput><choice name="ch10"><textList><text hide>q</text></textList> r</choice></choiceInput><p>10: <textList><text hide>q</text></textList> r</p>
    <choiceInput><choice name="ch11"><sequence hide from="1" to="2"/> r</choice></choiceInput><p>11: <sequence hide from="1" to="2"/> r</p>
    <choiceInput><choice name="ch12"><group hide><sequence from="1" to="2"/></group> r</choice></choiceInput><p>12: <group hide><sequence from="1" to="2"/></group> r</p>
    <choiceInput><choice name="ch13">$seq r</choice></choiceInput><p>13: $seq r</p>
    <choiceInput><choice name="ch14"><numberList hide><number>1</number></numberList> r</choice></choiceInput><p>14: <numberList hide><number>1</number></numberList> r</p>
    <choiceInput><choice name="ch15"><mathList hide>x</mathList> r</choice></choiceInput><p>15: <mathList hide>x</mathList> r</p>
    <choiceInput><choice name="ch16"><booleanList hide>true</booleanList> r</choice></choiceInput><p>16: <booleanList hide>true</booleanList> r</p>
    <choiceInput><choice name="ch17"><sort hide>2 1</sort> r</choice></choiceInput><p>17: <sort hide>2 1</sort> r</p>
    <choiceInput><choice name="ch18"><pointList hide>(1,2)</pointList> r</choice></choiceInput><p>18: <pointList hide>(1,2)</pointList> r</p>
    <choiceInput><choice name="ch19"><sampleRandomNumbers hide numSamples="2"/> r</choice></choiceInput><p>19: <sampleRandomNumbers hide numSamples="2"/> r</p>
    <choiceInput><choice name="ch20"><group hide><cumulativeSum>1 2</cumulativeSum></group> r</choice></choiceInput><p>20: <group hide><cumulativeSum>1 2</cumulativeSum></group> r</p>
    <choiceInput><choice name="ch21"><group hide><repeatForSequence from="1" to="2" valueName="v"><point>($v,1)</point></repeatForSequence></group> r</choice></choiceInput><p>21: <group hide><repeatForSequence from="1" to="2" valueName="v"><point>($v,1)</point></repeatForSequence></group> r</p>
    <choiceInput><choice name="ch22">$rs r</choice></choiceInput><p>22: $rs r</p>
expect:
    shows: "[]1: r []2: r []3: r []4: r []5: q r []6: r []7: r []8: r []9: r []10: r []11: r []12: r []13: r []14: r []15: r []16: r []17: r []18: r []19: r []20: r []21: r []22: r"
    diagnostics:
        - { level: warning, marks: '<textList name="tl" hide>q</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList hide>q</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList hide>q</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList extend="$tl"/>', code: doenet-w0267 }
        - { level: warning, marks: '<textList extend="$tl"/>', code: doenet-w0267 }
        - { level: warning, marks: '<textList>q</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList>q</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList><text hide>q</text></textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList><text hide>q</text></textList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList hide><number>1</number></numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList hide><number>1</number></numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList hide>x</mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList hide>x</mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<booleanList hide>true</booleanList>', code: doenet-w0267 }
        - { level: warning, marks: '<booleanList hide>true</booleanList>', code: doenet-w0267 }
        - { level: warning, marks: '<pointList hide>(1,2)</pointList>', code: doenet-w0267 }
        - { level: warning, marks: '<pointList hide>(1,2)</pointList>', code: doenet-w0267 }
    references:
        - { ref: $ch1.text, value: " r" }
        - { ref: $ch2.text, value: " r" }
        - { ref: $ch3.text, value: " r" }
        - { ref: $ch4.text, value: " r" }
        - { ref: $ch5.text, value: "q r" }
        - { ref: $ch6.text, value: " r" }
        - { ref: $ch7.text, value: " r" }
        - { ref: $ch8.text, value: " r" }
        - { ref: $ch9.text, value: " r" }
        - { ref: $ch10.text, value: " r" }
        - { ref: $ch11.text, value: " r" }
        - { ref: $ch12.text, value: " r" }
        - { ref: $ch13.text, value: " r" }
        - { ref: $ch14.text, value: " r" }
        - { ref: $ch15.text, value: " r" }
        - { ref: $ch16.text, value: " r" }
        - { ref: $ch17.text, value: " r" }
        - { ref: $ch18.text, value: " r" }
        - { ref: $ch19.text, value: " r" }
        - { ref: $ch20.text, value: " r" }
        - { ref: $ch21.text, value: " r" }
        - { ref: $ch22.text, value: " r" }
```

```yaml case
principle: INHERITANCE-2.4
name: hidden content between an entry and its list hides the entry there and in a reference to the list, while a reference to the entry shows it
doenetML: |
    <setup><section name="s"><text>q</text></section></setup>
    <p>1: <textList name="m1"><textList hide>q</textList> r</textList></p><p>$m1[1]|$m1|$g1|$m1[1].hide $m1[1].hidden</p><group name="g1">$m1</group><choiceInput><choice name="ch1"><textList><textList hide>q</textList> r</textList></choice></choiceInput>
    <p>2: <numberList name="m2"><group hide><number>1</number></group><number>2</number></numberList></p><p>$m2[1]|$m2|$g2|$m2[1].hide $m2[1].hidden</p><group name="g2">$m2</group><choiceInput><choice name="ch2"><numberList><group hide><number>1</number></group><number>2</number></numberList></choice></choiceInput>
    <p>3: <textList name="m3"><collect hide componentType="text" from="$s"/> r</textList></p><p>$m3[1]|$m3|$g3|$m3[1].hide $m3[1].hidden</p><group name="g3">$m3</group><choiceInput><choice name="ch3"><textList><collect hide componentType="text" from="$s"/> r</textList></choice></choiceInput>
    <p>4: <numberList name="m4"><sequence hide from="1" to="2"/> 3</numberList></p><p>$m4[1]|$m4|$g4|$m4[1].hide $m4[1].hidden</p><group name="g4">$m4</group><choiceInput><choice name="ch4"><numberList><sequence hide from="1" to="2"/> 3</numberList></choice></choiceInput>
    <p>5: <sort name="m5"><group hide><number>1</number></group><number>2</number></sort></p><p>$m5[1]|$m5|$g5|$m5[1].hide $m5[1].hidden</p><group name="g5">$m5</group><choiceInput><choice name="ch5"><sort><group hide><number>1</number></group><number>2</number></sort></choice></choiceInput>
    <p>6: <shuffle name="m6"><group hide><number>1</number></group></shuffle></p><p>$m6[1]|$m6|$g6|$m6[1].hide $m6[1].hidden</p><group name="g6">$m6</group><choiceInput><choice name="ch6"><shuffle><group hide><number>1</number></group></shuffle></choice></choiceInput>
    <p>7: <sort name="m7"><textList hide>q</textList><text>r</text></sort></p><p>$m7[1]|$m7|$g7|$m7[1].hide $m7[1].hidden</p><group name="g7">$m7</group><choiceInput><choice name="ch7"><sort><textList hide>q</textList><text>r</text></sort></choice></choiceInput>
    <p>8: <sort name="m8"><group hide><number>1</number></group><math>2</math></sort></p><p>$m8[1]|$m8|$g8|$m8[1].hide $m8[1].hidden</p><group name="g8">$m8</group><choiceInput><choice name="ch8"><sort><group hide><number>1</number></group><math>2</math></sort></choice></choiceInput>
    <p>9: <sort name="m9"><repeatForSequence length="1" hide><number>1</number></repeatForSequence><number>2</number></sort></p><p>$m9[1]|$m9|$g9|$m9[1].hide $m9[1].hidden</p><group name="g9">$m9</group><choiceInput><choice name="ch9"><sort><repeatForSequence length="1" hide><number>1</number></repeatForSequence><number>2</number></sort></choice></choiceInput>
    <p>10: <sort name="m10"><group hide styleNumber="2"><number>1</number></group><number>2</number></sort></p><p>$m10[1]|$m10|$g10|$m10[1].hide $m10[1].hidden</p><group name="g10">$m10</group><choiceInput><choice name="ch10"><sort><group hide styleNumber="2"><number>1</number></group><number>2</number></sort></choice></choiceInput>
    <p>15: <sort name="m15"><numberList hide>1</numberList><math>2</math></sort></p><p>$m15[1]|$m15|$g15|$m15[1].hide $m15[1].hidden</p><group name="g15">$m15</group><choiceInput><choice name="ch15"><sort><numberList hide>1</numberList><math>2</math></sort></choice></choiceInput>
expect:
    shows: "1: rq|r|r|false truer[] 2: 21|2|2|false true2[] 3: rq|r|r|false truer[] 4: 31|3|3|false true3[] 5: 21|2|2|false true2[] 6: 1|||false true[] 7: rq|r|r|false truer[] 8: 21|2|2|false true2[] 9: 21|2|2|false true2[] 10: 21|2|2|false true2[] 15: 21|2|2|false true2[]"
    diagnostics:
        - { level: warning, marks: '<textList name="m1"><textList hide>q</textList> r</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList hide>q</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList><textList hide>q</textList> r</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList hide>q</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList name="m2"><group hide><number>1</number></group><number>2</number></numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList><group hide><number>1</number></group><number>2</number></numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList name="m3"><collect hide componentType="text" from="$s"/> r</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList><collect hide componentType="text" from="$s"/> r</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList name="m4"><sequence hide from="1" to="2"/> 3</numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList><sequence hide from="1" to="2"/> 3</numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList hide>q</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList hide>q</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList hide>1</numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList hide>1</numberList>', code: doenet-w0267 }
    references:
        - { ref: $ch1.text, value: "r" }
        - { ref: $ch2.text, value: "2" }
        - { ref: $ch3.text, value: "r" }
        - { ref: $ch4.text, value: "3" }
        - { ref: $ch5.text, value: "2" }
        - { ref: $ch6.text, value: "" }
        - { ref: $ch7.text, value: "r" }
        - { ref: $ch8.text, value: "2" }
        - { ref: $ch9.text, value: "2" }
        - { ref: $ch10.text, value: "2" }
        - { ref: $ch15.text, value: "2" }
expectedFailures:
    cells:
        ref: "#2982, #4178, #4278, #4502"
        reason: "hidden content in a typed list is drawn and counts in a choice's text, and an entry's hide and hidden in a sort of a repeat are refused: the sort doesn't read its entries' own hides, as are those of an entry of a collect in a list"
        fails:
            - 'after the load: shows'
            - 'after the load: $ch3.text is'
            - 'after the load: unexpected error cells-path-too-deep at "$m9[1].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$m9[1].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$m3[1].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$m3[1].hidden"'
            - 'after the load: unexpected error cells-unsupported at "$m3[1]"'
```

```yaml case
principle: INHERITANCE-2.4
name: in a shuffle, a hidden group of one around an item hides it, while a reference to the item shows it
variants: [2]
doenetML: |
    <setup><section name="s"><text>q</text></section></setup>
    <p>11: <shuffle name="m11"><group hide><number>1</number></group><math>2</math></shuffle></p><p>$m11[1]|$m11|$g11|$m11[1].hide $m11[1].hidden</p><group name="g11">$m11</group><choiceInput><choice name="ch11"><shuffle><group hide><number>1</number></group><math>2</math></shuffle></choice></choiceInput>
expect:
    shows: "11: 21|2|2|false true2[]"
    references:
        - { ref: $ch11.text, value: "2" }
expectedFailures:
    cells:
        ref: "ADR 0037, ADR 0085"
        reason: "the hidden item lands elsewhere in this variant's order, as every draw differs between the cores (ADR 0037, ADR 0085)"
        fails:
            - 'after the load (variant 2): shows'
```

```yaml case
principle: INHERITANCE-2.4
name: in a shuffle, a hidden repeat around an item hides it, while a reference to the item shows it
variants: [2]
doenetML: |
    <setup><section name="s"><text>q</text></section></setup>
    <p>12: <shuffle name="m12"><repeatForSequence length="1" hide><number>1</number></repeatForSequence><number>2</number></shuffle></p><p>$m12[1]|$m12|$g12|$m12[1].hide $m12[1].hidden</p><group name="g12">$m12</group><choiceInput><choice name="ch12"><shuffle><repeatForSequence length="1" hide><number>1</number></repeatForSequence><number>2</number></shuffle></choice></choiceInput>
expect:
    shows: "12: 21|2|2|false true2[]"
    references:
        - { ref: $ch12.text, value: "2" }
expectedFailures:
    cells:
        ref: "#4178, #4502"
        reason: "a hidden repeat's item of a shuffle is drawn and counts in a choice's text, and an entry's hide and hidden are refused: the shuffle doesn't read a repeat's items' hides"
        fails:
            - 'after the load (variant 2): shows'
            - 'after the load (variant 2): unexpected error cells-path-too-deep at "$m12[1].hide"'
            - 'after the load (variant 2): unexpected error cells-path-too-deep at "$m12[1].hidden"'
```

```yaml case
principle: INHERITANCE-2.4
name: in a shuffle, a hidden group of one with a style hides its item, while a reference to the item shows it
variants: [2]
doenetML: |
    <setup><section name="s"><text>q</text></section></setup>
    <p>13: <shuffle name="m13"><group hide styleNumber="2"><number>1</number></group><number>2</number></shuffle></p><p>$m13[1]|$m13|$g13|$m13[1].hide $m13[1].hidden</p><group name="g13">$m13</group><choiceInput><choice name="ch13"><shuffle><group hide styleNumber="2"><number>1</number></group><number>2</number></shuffle></choice></choiceInput>
expect:
    shows: "13: 21|2|2|false true2[]"
    references:
        - { ref: $ch13.text, value: "2" }
```

```yaml case
principle: INHERITANCE-2.4
name: in a shuffle, a hidden list written in it hides its entry, while a reference to the entry shows it
variants: [2]
doenetML: |
    <setup><section name="s"><text>q</text></section></setup>
    <p>16: <shuffle name="m16"><numberList hide>1</numberList><math>2</math></shuffle></p><p>$m16[1]|$m16|$g16|$m16[1].hide $m16[1].hidden</p><group name="g16">$m16</group><choiceInput><choice name="ch16"><shuffle><numberList hide>1</numberList><math>2</math></shuffle></choice></choiceInput>
expect:
    shows: "16: 21|2|2|false true2[]"
    diagnostics:
        - { level: warning, marks: '<numberList hide>1</numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList hide>1</numberList>', code: doenet-w0267 }
    references:
        - { ref: $ch16.text, value: "2" }
expectedFailures:
    cells:
        ref: "ADR 0037, ADR 0085"
        reason: "the hidden entry lands elsewhere in this variant's order, as every draw differs between the cores (ADR 0037, ADR 0085)"
        fails:
            - 'after the load (variant 2): shows'
```

```yaml case
name: a copy or extend of a list keeps the hidden content inside it hidden, while its own hide decides for the list
doenetML: |
    <mathList name="hl" hide>1 2</mathList>
    <mathList name="l"><mathList hide>1</mathList> 2</mathList>
    <p>A <mathList copy="$hl" hide="false"/>|B <mathList extend="$hl" hide="false"/>|C <mathList copy="$hl"/>|D <mathList copy="$l"/>|E <mathList extend="$l"/></p>
expect:
    shows: "2 A 1, 2|B 1, 2|C |D 2|E 2"
    diagnostics:
        - { level: warning, marks: '<mathList name="hl" hide>1 2</mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList name="l"><mathList hide>1</mathList> 2</mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList hide>1</mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList copy="$hl" hide="false"/>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList extend="$hl" hide="false"/>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList copy="$hl"/>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList copy="$l"/>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList extend="$l"/>', code: doenet-w0267 }
```

```yaml case
principle: LISTS-2.4
name: a hidden group of one in a sort is sorted with the rest, and is drawn as its hide changes
doenetML: |
    <booleanInput name="h"/>
    <p><sort name="l"><number>3</number><group hide="$h"><number>2</number></group><group hide="$h"><number>4</number></group><number>1</number></sort></p>
    <p>$l[1] $l[2] $l[3] $l[4]</p>
    <p><math>($l)</math></p>
expect: { shows: "[false] 1, 2, 3, 4 1 2 3 4 (1, 2, 3, 4)" }
steps:
    - { do: setBoolean, name: h, value: true, expect: { shows: "[true] 1, 3 1 2 3 4 (1, 2, 3, 4)" } }
```

```yaml case
name: a sort of a hidden group of one keeps hiding it as the order and the hide change, by reference, in a choice, and through a reload
doenetML: |
    <booleanInput name="h"/>
    <mathInput name="mi" prefill="5"/>
    <p><sort name="l"><number>3</number><group hide="$h"><number>2</number></group><group hide="$h"><math>4</math></group><number>$mi</number></sort></p>
    <p>$l[1] $l[2] $l[3] $l[4]|$l</p>
    <choiceInput><choice name="ch"><sort><number>3</number><group hide="$h"><number>2</number></group><group hide="$h"><math>4</math></group><number>$mi</number></sort></choice></choiceInput>
expect:
    shows: "[false] [5] 2, 3, 4, 5 2 3 4 5|2, 3, 4, 5 []"
    references: [{ ref: $ch.text, value: "2, 3, 4, 5" }]
steps:
    - { do: setBoolean, name: h, value: true, expect: { shows: "[true] [5] 3, 5 2 3 4 5|3, 5 []", references: [{ ref: $ch.text, value: "3, 5" }] } }
    - { do: typeMath, name: mi, value: "1", expect: { shows: "[true] [1] 1, 3 1 2 3 4|1, 3 []", references: [{ ref: $ch.text, value: "1, 3" }] } }
    - { do: reload, expect: { shows: "[true] [1] 1, 3 1 2 3 4|1, 3 []", references: [{ ref: $ch.text, value: "1, 3" }] } }
    - { do: typeMath, name: mi, value: "10", expect: { shows: "[true] [10] 3, 10 2 3 4 10|3, 10 []", references: [{ ref: $ch.text, value: "3, 10" }] } }
    - { do: setBoolean, name: h, value: false, expect: { shows: "[false] [10] 2, 3, 4, 10 2 3 4 10|2, 3, 4, 10 []", references: [{ ref: $ch.text, value: "2, 3, 4, 10" }] } }
```

```yaml case
name: a hidden entry of a list of points isn't drawn in a graph, by the list or a reference to it
doenetML: |
    <graph name="g"><list name="pl" type="point"><point draggable="false">(1,2)</point> <point hide>(3,4)</point> (5,6)</list></graph><graph name="g2">$pl</graph>
    <p name="p">$pl</p>
expect:
    shows: "[graph: point, point] [graph: point, point] (1, 2), (5, 6)"
```

```yaml case
name: "an entry is drawn in its source's color and typeset as it is; one whose source has none takes its list's, or that of where the list is, which a reference to it elsewhere doesn't take"
principle: INHERITANCE-2.4
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="red"/><styleDefinition styleNumber="3" textColor="green"/></setup>
    <section name="s"><number styleNumber="3">4</number> <number>1</number> <math styleNumber="3" renderMode="display">x</math></section>
    <p name="a" styleNumber="2"><collect componentType="number" from="$s" name="c"/></p><p name="b"><collect componentType="number" from="$s" styleNumber="2"/></p><p name="d"><collect componentType="math" from="$s" name="m"/></p>
    <p name="e" styleNumber="2"><sort name="o"><number styleNumber="3">2</number><number>1</number></sort></p><p name="f" styleNumber="2"><shuffle><number styleNumber="3">2</number></shuffle></p>
    <p name="g">$c[1] $c[2] $o[1] $o[2] $m[1]</p><p name="h"><number extend="$c[1]"/> <number extend="$c[2]"/> <math extend="$m[1]"/></p>
expect:
    renders:
        a: { values: [{ textColor: green }, { textColor: red }] }
        b: { values: [{ textColor: green }, { textColor: red }] }
        d: { values: [{ as: display, textColor: green }] }
        e: { values: [{ textColor: red }, { textColor: green }] }
        f: { values: [{ textColor: green }] }
        g: { values: [{ textColor: green }, { textColor: black }, { textColor: black }, { textColor: green }, { as: display, textColor: green }] }
        h: { values: [{ textColor: green }, { textColor: black }, { as: display, textColor: green }] }
expectedFailures:
    js:
        ref: "#5783, #5813"
        reason: "a reference to an entry takes the color of the paragraph its list is in, and one to a displayed entry is in the line"
        fails:
            - 'after the load: renders g: values'
            - 'after the load: renders h: values'
    cells:
        ref: "#5811"
        reason: "a sort's or a shuffle's entries aren't in their own colors, and a collect's don't take its"
        fails:
            - 'after the load: renders e: values'
            - 'after the load: renders f: values'
            - 'after the load: renders g: values'
```

```yaml case
name: a shuffle or a sort of a collect, a sort of its entries and a collect of what a collect draws have their sources' colors, and hide="false" on a collect shows no hidden one
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="red"/><styleDefinition styleNumber="3" textColor="green"/></setup>
    <booleanInput name="h" prefill="true"/><section name="s"><number hide="$h">3</number> <number styleNumber="3">4</number> <number>7</number></section><section name="t"><number hide>3</number> <number styleNumber="3">4</number></section>
    <collect componentType="number" from="$s" name="c"/><collect componentType="number" from="$s" name="d" hide="false"/><collect componentType="number" from="$t" name="u"/><section name="v"><p><collect componentType="number" from="$s" hide="false"/></p></section>
    <p name="a"><shuffle>$u</shuffle></p><p name="b"><sort>$d</sort></p><p name="e"><sort>$c[3] $c[2]</sort></p><p name="f"><collect componentType="number" from="$v"/></p><p name="g" styleNumber="2"><number extend="$c[2]"/> <number extend="$c[3]"/></p>
expect:
    renders:
        a: { values: [{ textColor: green }] }
        b: { values: [{ textColor: green }, { textColor: black }] }
        e: { values: [{ textColor: green }, { textColor: black }] }
        f: { values: [{ textColor: green }, { textColor: black }] }
        g: { values: [{ textColor: green }, { textColor: red }] }
steps:
    - do: setBoolean
      name: h
      value: false
      expect: { renders: { b: { values: [{ textColor: black }, { textColor: green }, { textColor: black }] }, f: { values: [{ textColor: black }, { textColor: green }, { textColor: black }] } } }
expectedFailures:
    cells:
        ref: "#5811"
        reason: "a sort's or a shuffle's entries aren't in their own colors"
        fails:
            - 'after the load: renders a: values'
            - 'after the load: renders b: values'
            - 'after the load: renders e: values'
            - 'after step 1 (setBoolean): renders b: values'
```

```yaml case
name: a displayed math that is an entry is displayed in the list, by a reference to the list or to it, and by an extend of it
doenetML: |
    <p name="a"><list type="math" name="l"><math renderMode="display">x</math></list></p><p name="b">$l</p><p name="d">$l[1]</p><p name="e"><math extend="$l[1]"/></p>
    <section name="s"><math renderMode="display">y</math></section><p name="f"><collect componentType="math" from="$s" name="c"/></p><p name="g">$c</p><p name="h">$c[1]</p><p name="i"><math extend="$c[1]"/></p>
expect: { renders: { a: { values: [display] }, b: { values: [display] }, d: { values: [display] }, e: { values: [display] }, f: { values: [display] }, g: { values: [display] }, h: { values: [display] }, i: { values: [display] } } }
expectedFailures:
    js:
        ref: "#5813"
        reason: "a list's math is in the line, in the list and by reference, and so is a reference to a collect's entry"
        fails:
            - 'after the load: renders a: values'
            - 'after the load: renders b: values'
            - 'after the load: renders d: values'
            - 'after the load: renders e: values'
            - 'after the load: renders h: values'
    cells:
        ref: "#5813"
        reason: "a list's math is in the line by a reference to the list or the entry, and by an extend"
        fails:
            - 'after the load: renders b: values'
            - 'after the load: renders d: values'
            - 'after the load: renders e: values'
```

```yaml case
name: an entry of a list is drawn in its own color, or in the list's, which follows a change
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="red"/><styleDefinition styleNumber="3" textColor="green"/></setup>
    <mathInput name="n" prefill="2"/><p name="a"><list type="math" styleNumber="2" name="l"><math styleNumber="3">x</math> y</list></p><p name="b"><list type="math"><math styleNumber="3">x</math> y</list></p>
    <p name="c"><list type="number" styleNumber="$n"><number styleNumber="3">5</number> 6</list></p><p name="d">$l[1] $l[2] <math extend="$l[1]"/> <math extend="$l[2]"/></p>
expect:
    renders:
        a: { values: [{ textColor: green }, { textColor: red }] }
        b: { values: [{ textColor: green }, { textColor: black }] }
        c: { values: [{ textColor: green }, { textColor: red }] }
        d: { values: [{ textColor: green }, { textColor: red }, { textColor: green }, { textColor: red }] }
steps:
    - { do: typeMath, name: n, value: "0", expect: { renders: { c: { values: [{ textColor: green }, { textColor: black }] } } } }
expectedFailures:
    cells:
        ref: "#5811, #5172"
        reason: "the list's color isn't its entries', and a reference to one has none"
        fails:
            - 'after the load: renders a: values'
            - 'after the load: renders d: values'
```

```yaml case
name: a copy of a collect, a sort or a shuffle, and of what holds one, draws its entries in its sources' colors
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="red"/><styleDefinition styleNumber="3" textColor="green"/></setup>
    <booleanInput name="h"/><section name="s"><number hide="$h">3</number> <number styleNumber="3">4</number> <math renderMode="display">x</math></section>
    <p name="a"><collect componentType="number" from="$s" name="c"/> <collect componentType="math" from="$s" name="m"/></p><p name="p"><sort name="o"><number hide="$h">9</number><number styleNumber="3">2</number></sort></p>
    <p name="b"><collect copy="$c"/> <collect copy="$m"/></p><p name="d"><sort copy="$o"/></p><p name="q" extend="$p"/><p name="e" copy="$q"/>
expect:
    renders:
        b: { values: [{ textColor: black }, { textColor: green }, { as: display, textColor: black }] }
        d: { values: [{ textColor: green }, { textColor: black }] }
        e: { values: [{ textColor: green }, { textColor: black }] }
steps:
    - do: setBoolean
      name: h
      value: true
      expect: { renders: { b: { values: [{ textColor: green }, { as: display, textColor: black }] }, d: { values: [{ textColor: green }] }, e: { values: [{ textColor: green }] } } }
expectedFailures:
    cells:
        ref: "#5811"
        reason: "a copy of a sort has no colors"
        fails:
            - 'after the load: renders d: values'
            - 'after the load: renders e: values'
            - 'after step 1 (setBoolean): renders d: values'
            - 'after step 1 (setBoolean): renders e: values'
```

```yaml case
name: a copy of a shuffle, of a repeat or of an extend that holds a collect draws its entries in their sources' colors, and an entry of a copy passes a change back
doenetML: |
    <setup><styleDefinition styleNumber="3" textColor="green"/></setup>
    <mathInput name="m" prefill="7"/><section name="s"><number hide>3</number> <number styleNumber="3">4</number> <number>$m</number></section><shuffle name="o"><number styleNumber="3">5</number><number hide>6</number></shuffle>
    <p name="a"><shuffle copy="$o"/></p><repeatForSequence length="1" name="r"><p name="q"><collect componentType="number" from="$s"/></p></repeatForSequence><repeatForSequence copy="$r" name="t"/>
    <section name="u"><p name="q"><collect componentType="number" from="$s" name="c"/></p></section><section extend="$u" name="v"/><section copy="$v" name="w"/><mathInput name="i" bindValueTo="$w.c[3]"/>
expect:
    renders:
        a: { values: [{ textColor: green }] }
        t[1].q: { values: [{ textColor: green }, { textColor: black }] }
        w.q: { values: [{ textColor: green }, { textColor: black }] }
steps:
    - do: typeMath
      name: i
      value: "8"
      expect: { showsOf: [{ name: "u.q", shows: "4, 8" }, { name: "t[1].q", shows: "4, 8" }, { name: "w.q", shows: "4, 8" }], renders: { w.q: { values: [{ textColor: green }, { textColor: black }] } } }
    - { do: reload, expect: { showsOf: [{ name: "w.q", shows: "4, 8" }], renders: { w.q: { values: [{ textColor: green }, { textColor: black }] } } } }
expectedFailures:
    cells:
        ref: "#5811"
        reason: "a copy of a shuffle has no colors"
        fails:
            - 'after the load: renders a: values'
```

```yaml case
name: a sort of a collect or of a sort draws no entry whose source is hidden, and the rest in their sources' colors
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="red"/><styleDefinition styleNumber="3" textColor="green"/></setup>
    <booleanInput name="h" prefill="true"/><section name="s"><number hide="$h">3</number> <number styleNumber="2">1</number> <number>2</number></section><collect componentType="number" from="$s" name="c"/>
    <p name="a"><sort>$c</sort></p><p name="b"><sort><sort><number hide="$h">9</number><number styleNumber="3">8</number></sort><number>4</number></sort></p>
expect:
    renders: { a: { values: [{ textColor: red }, { textColor: black }] }, b: { values: [{ textColor: black }, { textColor: green }] } }
steps:
    - { do: setBoolean, name: h, value: false, expect: { renders: { a: { values: [{ textColor: red }, { textColor: black }, { textColor: black }] }, b: { values: [{ textColor: black }, { textColor: green }, { textColor: black }] } } } }
expectedFailures:
    cells:
        ref: "#5811"
        reason: "a sort's entries have no colors"
        fails:
            - 'after the load: renders a: values'
            - 'after the load: renders b: values'
            - 'after step 1 (setBoolean): renders a: values'
            - 'after step 1 (setBoolean): renders b: values'
```

```yaml case
principle: [LISTS-1.5, INHERITANCE-2.4]
name: a hidden list by reference and a hidden component among the items of a list keep their places, and aren't drawn
doenetML: |
    <p><list name="h" type="number" hide>5 6</list><list name="hm" hide>x y</list><list name="ht" type="text" hide>x y</list></p>
    <p name="p"><list name="l" type="number">1 $h <number hide>3</number> 4</list>|<list extend="$h" hide="false"/>|<list extend="$l" maxNumber="4"/>|<list extend="$l" maxNumber="5"/></p>
    <p name="q"><list name="m">w $hm <math hide>v</math> z</list>|<list name="t" type="text">w $ht <text hide>v</text> z</list></p><p name="n">$l.numItems $m.numItems $t.numItems $l[5]</p>
expect: { showsOf: [{ name: p, shows: "1, 4|5, 6|1|1, 4" }, { name: q, shows: "w, z|w, z" }, { name: n, shows: "5 5 5 4" }] }
```

```yaml case
name: a point extending an entry of a collect or a list of points is in the style its source writes, else the list's, else that of the graph the extend is in
doenetML: |
    <graph name="g"><point name="A" styleNumber="3">(1,2)</point><point name="B">(3,4)</point></graph>
    <setup>
      <collect name="c" from="$g" componentType="point" styleNumber="2"/><collect name="d" from="$g" componentType="point"/>
      <list name="l" type="point" styleNumber="2"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><list name="m" type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list>
    </setup>
    <graph>
      <point name="c1" extend="$c[1]"/><point name="c2" extend="$c[2]"/><point name="d1" extend="$d[1]"/><point name="d2" extend="$d[2]"/>
      <point name="l1" extend="$l[1]"/><point name="l2" extend="$l[2]"/><point name="m1" extend="$m[1]"/><point name="m2" extend="$m[2]"/>
    </graph>
    <graph styleNumber="4"><point name="m3" extend="$m[2]"/></graph>
    <p name="p">$c1.styleNumber $c2.styleNumber | $d1.styleNumber $d2.styleNumber | $l1.styleNumber $l2.styleNumber | $m1.styleNumber $m2.styleNumber | $m3.styleNumber</p>
expect: { showsOf: [{ name: p, shows: "3 2 | 3 1 | 3 2 | 3 1 | 4" }] }
expectedFailures:
    cells:
        ref: "#5782"
        reason: "with no style from its source or its list, it is in style 1, not its graph's"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a collect's styleNumber fills in for a point styled only by its graph, its group or the graph its extend is in, and not for one a reference, an extend or a list gives a style
doenetML: |
    <setup><point name="A" styleNumber="3">(1,2)</point><point name="B">(1,2)</point></setup>
    <graph name="g" styleNumber="4">
      $A $B <point extend="$A"/><point>(3,4)</point><group styleNumber="6"><point>(1,1)</point></group><point styleNumber="5">(5,6)</point>
      <list type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><list type="point" styleNumber="7"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list>
    </graph>
    <setup><collect name="c" from="$g" componentType="point" styleNumber="2"/></setup>
    <p name="p">$c[1].styleNumber $c[2].styleNumber $c[3].styleNumber | $c[4].styleNumber $c[5].styleNumber $c[6].styleNumber | $c[7].styleNumber $c[8].styleNumber $c[9].styleNumber $c[10].styleNumber</p>
expect: { showsOf: [{ name: p, shows: "3 2 3 | 2 2 5 | 3 2 3 7" }] }
expectedFailures:
    js:
        ref: "#5783"
        reason: "an entry of a list has the style of its graph"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5782"
        reason: "a bare reference is in style 1, and an extend's and a list's style are lost"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a point extending an entry of a list isn't in the style of the graph the list is in
doenetML: |
    <graph styleNumber="5"><list name="l" type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list></graph>
    <graph><point name="P" extend="$l[1]"/><point name="Q" extend="$l[2]"/></graph>
    <p name="p">$l[2].styleNumber $P.styleNumber $Q.styleNumber</p>
expect: { showsOf: [{ name: p, shows: "5 3 1" }] }
expectedFailures:
    js:
        ref: "#5783"
        reason: "it is in the style of the list's graph"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5783"
        reason: "it is in the style of the list's graph"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a sort's or a shuffle's styleNumber fills in the style of each entry that writes none, one of a list it orders too
doenetML: |
    <setup><list name="l" type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list></setup>
    <graph>
      <sort name="s" styleNumber="2"><point styleNumber="3">(5,2)</point><point>(3,4)</point></sort><sort name="t" styleNumber="2">$l</sort>
      <shuffle name="h" styleNumber="2"><point>(5,2)</point><point>(3,4)</point></shuffle>
    </graph>
    <p name="p">$s[1].styleNumber $s[2].styleNumber | $t[1].styleNumber $t[2].styleNumber | $h[1].styleNumber $h[2].styleNumber</p>
expect: { showsOf: [{ name: p, shows: "2 3 | 3 2 | 2 2" }] }
expectedFailures:
    cells:
        ref: "#5784"
        reason: "styleNumber after an index into a sort or a shuffle is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-path-too-deep at "$s[1].styleNumber"'
            - 'after the load: unexpected error cells-path-too-deep at "$s[2].styleNumber"'
            - 'after the load: unexpected error cells-path-too-deep at "$t[1].styleNumber"'
            - 'after the load: unexpected error cells-path-too-deep at "$t[2].styleNumber"'
            - 'after the load: unexpected error cells-path-too-deep at "$h[1].styleNumber"'
            - 'after the load: unexpected error cells-path-too-deep at "$h[2].styleNumber"'
```

### LISTS-2.7: `.hide` and `.hidden` of a list entry

**Rule.**

1. **An entry carries its source's own `hide`.** `$l[k].hide` is the source's attribute, and
   `false` for a generated entry, such as a sequence's. A list's own `hide` never becomes its
   entries' `hide`, including for `<collect hide>`.
2. **`$l[k].hidden`** is true when the entry's `hide` is, or when anything holding it is hidden:
   the list, or a hidden list or group between the entry and the list.
3. **A change to `$l[k].hide`** goes to the source's `hide`, as a change to the entry's value does.

**Examples.**

| Written                                                                                                                 | Result                                        |
| ----------------------------------------------------------------------------------------------------------------------- | --------------------------------------------- |
| `<list name="l"><math hide>x</math><math>y</math></list><p>$l[1].hide $l[1].hidden $l[2].hidden</p>`                    | shows `y true true false`                     |
| `<list name="l" hide><math>x</math><math>y</math></list><p>$l[1].hide $l[1].hidden</p>`                                 | shows `false true`                            |
| `<sequence name="s" from="1" to="2"/><p>$s[1].hide</p>`                                                                 | shows `1, 2 false`                            |
| `<list name="l"><math name="m">1</math><math>2</math></list><booleanInput name="b" bindValueTo="$l[1].hide"/><p>$m</p>` | shows `1, 2 [false] 1`. Check `b`: `2 [true]` |

**Related.** LISTS-1.5, LISTS-1.4, INHERITANCE-2.4.

**Status.** Known violations: #3226 (a change to `$l[k].hide` does nothing).

**Cases.**

```yaml case
name: an entry's hide is its source's; hidden counts the list
doenetML: <list name="l"><math hide>x</math><math>y</math></list><p>$l[1].hide $l[1].hidden $l[2].hidden</p>
expect: { shows: y true true false }
```

```yaml case
name: a hidden list doesn't set its entries' hide
doenetML: <list name="l" hide><math>x</math><math>y</math></list><p>$l[1].hide $l[1].hidden</p>
expect: { shows: false true }
```

```yaml case
name: a generated entry's hide is false
doenetML: <sequence name="s" from="1" to="2"/><p>$s[1].hide</p>
expect:
    shows: "1, 2 false"
    references:
        - { ref: "$s[1].hidden", value: false }
```

```yaml case
name: a change to an entry's hide goes to its source
doenetML: <list name="l"><math name="m">1</math><math>2</math></list><booleanInput name="b" bindValueTo="$l[1].hide"/><p>$m</p>
expect: { shows: "1, 2 [false] 1" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "2 [true]" }
expectedFailures:
    js:
        ref: "#3226"
        reason: "the change does nothing"
        fails:
            - "after step 1 (setBoolean): shows"
```

---

```yaml case
principle: LISTS-1.5
name: a hidden entry of each typed list isn't drawn, by reference or by index either; its hide and hidden are its source's, the list's own hide is false, and brackets include it
doenetML: |
    <p>1: <mathList name="l1"><math hide>1</math><math>2</math></mathList></p><p>$l1</p><p>$l1[1] $l1[2]</p><p>$l1[1].hide $l1[1].hidden $l1[2].hide $l1[2].hidden $l1.hide <math>($l1)</math></p>
    <p>2: <numberList name="l2"><number hide>1</number><number>2</number></numberList></p><p>$l2</p><p>$l2[1] $l2[2]</p><p>$l2[1].hide $l2[1].hidden $l2[2].hide $l2[2].hidden $l2.hide <math>($l2)</math></p>
    <p>3: <textList name="l3"><text hide>a</text><text>b</text></textList></p><p>$l3</p><p>$l3[1] $l3[2]</p><p>$l3[1].hide $l3[1].hidden $l3[2].hide $l3[2].hidden $l3.hide</p>
    <p>4: <booleanList name="l4"><boolean hide>true</boolean><boolean>false</boolean></booleanList></p><p>$l4</p><p>$l4[1] $l4[2]</p><p>$l4[1].hide $l4[1].hidden $l4[2].hide $l4[2].hidden $l4.hide</p>
    <p>5: <intervalList name="l5"><interval hide>(1,2)</interval><interval>(3,4)</interval></intervalList></p><p>$l5</p><p>$l5[1] $l5[2]</p><p>$l5[1].hide $l5[1].hidden $l5[2].hide $l5[2].hidden $l5.hide</p>
    <p>6: <tupleList name="l6"><math hide>(1,2)</math><math>(3,4)</math></tupleList></p><p>$l6</p><p>$l6[1] $l6[2]</p><p>$l6[1].hide $l6[1].hidden $l6[2].hide $l6[2].hidden $l6.hide <math>($l6)</math></p>
    <p>7:</p><graph><pointList name="l7"><point hide>(1,2)</point><point>(3,4)</point></pointList></graph><graph>$l7</graph><graph>$l7[1] $l7[2]</graph><p>$l7[1].hide $l7[1].hidden $l7[2].hide $l7[2].hidden $l7.hide <math>($l7)</math></p>
    <p>8:</p><graph><vectorList name="l8"><vector hide>(1,2)</vector><vector>(3,4)</vector></vectorList></graph><graph>$l8</graph><graph>$l8[1] $l8[2]</graph><p>$l8[1].hide $l8[1].hidden $l8[2].hide $l8[2].hidden $l8.hide</p>
expect:
    shows: "1: 22 2true true false false false ( 1, 2 ) 2: 22 2true true false false false ( 1, 2 ) 3: bb btrue true false false false 4: falsefalse falsetrue true false false false 5: ( 3, 4 )( 3, 4 ) ( 3, 4 )true true false false false 6: ( 3, 4 )( 3, 4 ) ( 3, 4 )true true false false false ( ( 1, 2 ), ( 3, 4 ) ) 7:[graph: point][graph: point][graph: point]true true false false false ( ( 1, 2 ), ( 3, 4 ) ) 8:[graph: vector][graph: vector][graph: vector]true true false false false"
    diagnostics:
        - { level: warning, marks: '<mathList name="l1"><math hide>1</math><math>2</math></mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList name="l2"><number hide>1</number><number>2</number></numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<textList name="l3"><text hide>a</text><text>b</text></textList>', code: doenet-w0267 }
        - { level: warning, marks: '<booleanList name="l4"><boolean hide>true</boolean><boolean>false</boolean></booleanList>', code: doenet-w0267 }
        - { level: warning, marks: '<intervalList name="l5"><interval hide>(1,2)</interval><interval>(3,4)</interval></intervalList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList name="l6"><math hide>(1,2)</math><math>(3,4)</math></tupleList>', code: doenet-w0267 }
        - { level: warning, marks: '<pointList name="l7"><point hide>(1,2)</point><point>(3,4)</point></pointList>', code: doenet-w0267 }
        - { level: warning, marks: '<vectorList name="l8"><vector hide>(1,2)</vector><vector>(3,4)</vector></vectorList>', code: doenet-w0267 }
```

```yaml case
principle: LISTS-1.5
name: a hidden entry reached through a reference, a sort or a list written in a typed list isn't drawn, and keeps its hide and its place
doenetML: |
    <setup><math name="h9a" hide>1</math><math name="h9b">2</math></setup><p>9: <mathList name="l9">$h9a $h9b</mathList></p><p>$l9</p><p>$l9[1] $l9[2]</p><p>$l9[1].hide $l9[1].hidden $l9[2].hide $l9[2].hidden $l9.hide <math>($l9)</math></p>
    <p>10: <numberList name="l10"><sort><number hide>1</number><number>2</number></sort></numberList></p><p>$l10</p><p>$l10[1] $l10[2]</p><p>$l10[1].hide $l10[1].hidden $l10[2].hide $l10[2].hidden $l10.hide <math>($l10)</math></p>
    <p>12: <mathList name="l12"><mathList><math hide>1</math></mathList><math>2</math></mathList></p><p>$l12</p><p>$l12[1] $l12[2]</p><p>$l12[1].hide $l12[1].hidden $l12[2].hide $l12[2].hidden $l12.hide <math>($l12)</math></p>
expect:
    shows: "9: 22 2true true false false false ( 1, 2 ) 10: 22 2true true false false false ( 1, 2 ) 12: 22 2true true false false false ( 1, 2 )"
    diagnostics:
        - { level: warning, marks: '<mathList name="l9">$h9a $h9b</mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList name="l10"><sort><number hide>1</number><number>2</number></sort></numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList name="l12"><mathList><math hide>1</math></mathList><math>2</math></mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList><math hide>1</math></mathList>', code: doenet-w0267 }
```

```yaml case
principle: LISTS-1.5
name: a hidden entry of a sort, a collect, and a copy or extend of a list isn't drawn, by reference or by index either, and keeps its hide and its place
doenetML: |
    <p>13: <sort name="l13"><number hide>1</number><number>2</number></sort></p><p>$l13</p><p>$l13[1] $l13[2]</p><p>$l13[1].hide $l13[1].hidden $l13[2].hide $l13[2].hidden $l13.hide <math>($l13)</math></p>
    <setup><mathList name="k14"><math hide>1</math><math>2</math></mathList></setup><p>14: <sort name="l14">$k14</sort></p><p>$l14</p><p>$l14[1] $l14[2]</p><p>$l14[1].hide $l14[1].hidden $l14[2].hide $l14[2].hidden $l14.hide <math>($l14)</math></p>
    <setup><section name="s15"><number hide>1</number><number>2</number></section></setup><p>15: <collect name="l15" from="$s15" componentType="number" /></p><p>$l15</p><p>$l15[1] $l15[2]</p><p>$l15[1].hide $l15[1].hidden $l15[2].hide $l15[2].hidden $l15.hide <math>($l15)</math></p>
    <setup><graph name="s16"><point hide>(1,2)</point><point>(3,4)</point></graph></setup><p>16:</p><graph><collect name="l16" from="$s16" componentType="point" /></graph><graph>$l16</graph><graph>$l16[1] $l16[2]</graph><p>$l16[1].hide $l16[1].hidden $l16[2].hide $l16[2].hidden $l16.hide</p>
    <setup><mathList name="k17"><math hide>1</math><math>2</math></mathList></setup><p>17: <mathList name="l17" copy="$k17" /></p><p>$l17</p><p>$l17[1] $l17[2]</p><p>$l17[1].hide $l17[1].hidden $l17[2].hide $l17[2].hidden $l17.hide <math>($l17)</math></p>
    <setup><mathList name="k18"><math hide>1</math><math>2</math></mathList></setup><p>18: <mathList name="l18" extend="$k18" /></p><p>$l18</p><p>$l18[1] $l18[2]</p><p>$l18[1].hide $l18[1].hidden $l18[2].hide $l18[2].hidden $l18.hide <math>($l18)</math></p>
expect:
    shows: "13: 22 2true true false false false ( 1, 2 ) 14: 22 2true true false false false ( 1, 2 ) 15: 22 2true true false false false ( 1, 2 ) 16:[graph: point][graph: point][graph: point]true true false false false 17: 22 2true true false false false ( 1, 2 ) 18: 22 2true true false false false ( 1, 2 )"
    diagnostics:
        - { level: warning, marks: '<mathList name="k14"><math hide>1</math><math>2</math></mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList name="k17"><math hide>1</math><math>2</math></mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList name="l17" copy="$k17" />', code: doenet-w0267 }
        - { level: warning, marks: '<mathList name="k18"><math hide>1</math><math>2</math></mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList name="l18" extend="$k18" />', code: doenet-w0267 }
```

```yaml case
principle: [LISTS-1.5, INHERITANCE-2.4]
name: an entry of a hidden list, sort or collect is shown by reference; its hide is its source's, and hidden counts the list
doenetML: |
    <section name="s"><number>1</number><number>2</number></section>
    <p>A <list name="ml" type="math" hide>1 2</list><sort name="st" hide>2 1</sort><collect name="c" hide from="$s" componentType="number"/></p>
    <p>$ml[1] $st[1] $c[1]|$ml[1].hide $ml[1].hidden $st[1].hide $st[1].hidden $c[1].hide $c[1].hidden $c[2].hide</p>
expect: { shows: "1 2 A 1 1 1|false true false true false true false" }
```

```yaml case
principle: LISTS-1.4
name: an entry of a list written in a sort or a shuffle has the entry's value, hide and hidden
doenetML: |
    <booleanInput name="h"/>
    <p><sort name="s"><mathList hide="$h">1 3</mathList><mathList><math hide>2</math></mathList><number>7</number></sort></p>
    <setup><shuffle name="sh"><mathList hide="$h">1</mathList><number>7</number></shuffle></setup>
    <p>$s[1].hide $s[1].hidden $s[2].hide $s[2].hidden $s[3].hide $s[3].hidden|$s[1].value $s[2].text $s[3].latex $s[4].hidden</p>
    <p><sort>$sh[1] $sh[2]</sort>|<boolean>$sh[1].hide or $sh[2].hide</boolean> <boolean>$sh[1].hidden or $sh[2].hidden</boolean></p>
expect:
    shows: "[false] 1, 3, 7 false false true true false false|1 2 3 false 1, 7|false false"
    diagnostics:
        - { level: warning, marks: '<mathList hide="$h">1 3</mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList><math hide>2</math></mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList hide="$h">1</mathList>', code: doenet-w0267 }
steps:
    - do: setBoolean
      name: h
      value: true
      expect:
          shows: "[true] 7 false true true true false true|1 2 3 false 1, 7|false true"
          diagnostics:
              - { level: warning, marks: '<mathList hide="$h">1 3</mathList>', code: doenet-w0267 }
              - { level: warning, marks: '<mathList><math hide>2</math></mathList>', code: doenet-w0267 }
              - { level: warning, marks: '<mathList hide="$h">1</mathList>', code: doenet-w0267 }
```

## Tier 3

- **The typed list tags** (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`,
  `<pointList>`, `<vectorList>`, `<intervalList>`, `<tupleList>`) are being phased out (#2678): the
  converter (#2457) rewrites each to a `<list>`, writing `type` only where the default differs, and
  a `<group asList>` sorted, shuffled or indexed as a list to a `<list>`. Until then each acts as a
  `<list>` of its type, with these differences: it keeps `numComponents` (and `numPoints`,
  `numVectors`, `numValues`, `numIntervals`) beside `numItems`, names that go with the tags
  (LISTS-2.3); a `<tupleList>` checks that each piece is in brackets. A typed list's own entry brackets
  (`excludeCombinations`, a tuple or interval list) take only `( [ {`. Their tests that pin these
  (`listcomponentvaluelists.test.ts`, `listcomponentpointlists.test.ts`) keep their values once
  rewritten with `<list>`.
- **How commas are made.** One array the core builds for each composite's items, read by four
  consumers (the renderer, a text's value, the string a `<math>` parses, the flat DAST), through
  `compositeLists.ts` in `@doenet/utils`; `compositeCommas.test.tsx` pins the exact range array.
  Where implicit multiplication lands around a list in a math is not settled.
- **Which build a tag gets** (LISTS-2.2). The JavaScript core builds a repeat, collect, sort or
  shuffle as one list component when the result looks the same, and keeps a guard list of about 40
  forms that stay composites (`repeatValueLists.test.ts`); the cells core has one form. The census
  and "which form was built" assertions (`_repeatValueList`, `repeatPointLists.test.ts`,
  `listcomponentcollections.test.ts`), whether a reorder reuses or rebuilds the items
  (`sort.test.ts`, with its "more than half moved means rebuild" rule), the saved-state key formats
  of `<sort>` and `<collect>`, and the known differences between the forms (#2229, #2255) are not
  something an author can tell apart. The conformance matrix
  (`src/test/conformance/collections.test.ts`) runs every source of a collection against every
  behavior and reads private state.
- **How an entry reads its settings.** Each entry's display, presentation, `fixed` and
  `fixLocation` come from one variable that reads that entry's child once, and a list places an
  entry by the counts of the children before it, not their values (so an entry may read another
  entry of its list, NAMES-1.7).
- **A composite `<collect>`** decides an entry's style when it makes each replacement, so a source
  that switches between setting a style and not setting one is not followed (#2426).
- **An action naming both a component and its entry** (`$A $l[1]`, with `A` the list's first
  point) fires twice. Lists that aren't written (a `<sequence>`, a sampler, an operator) take no
  entry click actions.
- **PreTeXt's `<list>`**, a titled, numbered block around an `<ol>` or `<ul>`, is not supported.
  If it is added, a tag's kind would no longer come from the tag alone (LISTS-1.3).
- **Diagnostic codes** (`e0076`, `e0077`, `e0080`, `e0098`, `e0099`, `e0100`, `w0193`, `w0200`,
  `w0203`, `i0058`, `i0064`) and their texts.

## Coverage gaps

- Commas in a `<math>` for a repeat, a select, a collect and a sequence.
- Spacing: `shows` ignores spaces, so two things are unchecked: that nothing is drawn between the
  items on the page under `displayWithCommas="false"`, and the spaces kept in `<m>`, `<me>` and
  `<md>`. Only a `<text>`'s value is checked exactly, through `references`.
- LISTS-2.6: a step clicks an entry drawn in a graph by its place there (`g/point[2]`), but none that is a
  math, an interval or a vector, nor any drawn outside a graph; and on the JavaScript core a `click` on one that is
  a number or a text fails, as it is drawn as not one to click.
