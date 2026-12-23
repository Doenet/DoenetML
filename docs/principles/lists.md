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
`asList` is read with no warning), #2747 (`asList` makes a `<group>` in a `<math>` a list), #4126
(on the cells core, the `<li>`s a repeat makes in a list are drawn with commas and bullets),
#4311 (on the cells core, a `<text>` of a list with `displayWithCommas="false"` keeps the commas).

**Cases.**

```yaml case
name: a repeat in brackets is a tuple of its items
doenetML: <math>(<repeat for="2 3" valueName="v">$v</repeat>)</math>
expect: { shows: "(2, 3)" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "unsupported: a <repeat> inside math"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math>(<repeat for=\"2 3\"'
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
    cells:
        ref: "#3075, #3837"
        reason: "the deprecation warning is marked at the whole collect, not at the attribute, and a paragraph has no text property"
        fails:
            - "after the load: $pd.text is"
            - "after the load: $pw.text is"
            - "after the load: $pa.text is"
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected warning doenet-w0108 at "<collect componentType=\"text\" from=\"$p\" asList='
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"pd\"><collect componentType=\"text\" from=\"$p\"/>'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"pw\"><collect componentType=\"text\" from=\"$p\" displayWithCommas=\"false\"/></p>"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"pa\"><collect componentType=\"text\" from=\"$p\" asList=\"false\"/></p>"'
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
    cells:
        ref: "#4311"
        reason: "the page shows nothing between the items, but a text keeps the commas"
        fails:
            - "after the load: shows"
            - "after the load: $t.value is"
            - "after the load: $u.value is"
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
    cells:
        ref: "#2957"
        reason: "the deprecation warning marks the whole tag, not the attribute"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected warning doenet-w0108 at "<repeatForSequence to=\"3\"'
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
        ref: "#2957, #4643"
        reason: "the deprecation warning marks the whole tag, not the attribute; an extend of the paragraph shows the iterations with commas"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList'
            - "after the load: unexpected warning doenet-w0108"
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
    cells:
        ref: "#2957, #3015"
        reason: "the deprecation warning marks the whole tag, not the attribute; an extend of a paragraph holding a bare reference to the repeat is refused: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList'
            - "after the load: unexpected warning doenet-w0108"
            - 'after the load: unexpected error cells-uncopyable-type at "<p extend=\"$p3\"/>"'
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
    cells:
        ref: "#3893"
        reason: "an extend of a <select> is refused (cells-banned)"
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - 'unexpected error cells-banned at "<select extend=\"$s\" displayWithCommas=\"false\"/>"'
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
    cells:
        ref: "#3893"
        reason: "an extend of a <select> is refused (cells-banned)"
        fails:
            - "after the load (variant 1): shows"
            - "after the load (variant 2): shows"
            - 'no warning at "asList=\"false\""'
            - 'unexpected error cells-banned at "<select extend=\"$s\" asList=\"false\"/>"'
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
    cells:
        ref: "#2957"
        reason: "the deprecation warning marks the whole tag, not the attribute"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected warning doenet-w0108 at "<selectRandomNumbers extend=\"$s\"'
            - 'after the load: unexpected warning doenet-w0108 at "<sampleRandomNumbers extend=\"$t\"'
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
    cells:
        ref: "#2957"
        reason: "the deprecation warning marks the whole tag, not the attribute"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected warning doenet-w0108 at "<sampleMultivariateRandomNumber type=\"hypergeometric\" numInCategories=\"5 3 2\" numDraws=\"10\" asList='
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
    cells:
        ref: "#3075"
        reason: "the deprecation warning is marked at the whole tag, not at the attribute"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected warning doenet-w0108 at "<selectFromSequence extend='
            - 'after the load: unexpected warning doenet-w0108 at "<selectPrimeNumbers extend='
            - 'after the load: unexpected warning doenet-w0108 at "<samplePrimeNumbers extend='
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
    cells:
        ref: "#3796"
        reason: "a repeat inside a math is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math>'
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
    cells:
        ref: "#2957"
        reason: "the warning marks the whole list, not asList"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: no warning at "asList"'
            - 'after the load: unexpected warning doenet-w0108 at "<list asList=\"false\">1 2 3</list>": '
            - 'after the load: unexpected warning doenet-w0108 at "<list type=\"text\" asList=\"false\">a b</'
            - 'after the load: unexpected warning doenet-w0108 at "<list asList=\"false\"><number>1</number><'
            - 'after the load: unexpected warning doenet-w0108 at "<list asList=\"false\"><point>(1,2)</point><'
            - 'after the load: unexpected warning doenet-w0108 at "<list asList><group><math>1</math><math>2</'
            - 'after the load: unexpected warning doenet-w0267 at "<mathList asList=\"false\">x y</mathList>"'
```

```yaml case
name: asList="false" changes only how a list shows, still read with a deprecation warning; in brackets and given to a function the items are the same
principle: [LISTS-1.7, LISTS-2.9]
doenetML: |
    <setup><list type="math" name="l" asList="false">3 4</list><function name="f" variables="a b">a - b</function></setup>
    <p><math>(<sequence length="3" asList="false"/>)</math>|<math simplify>sum(<sequence length="3" asList="false"/>)</math>|<math>($l)</math>|<math>$$f($l)</math>|<math>$l + 1</math>|<math><sequence length="2" asList="false"/> + 1</math>|<math>(<repeatForSequence length="2" valueName="v" asList="false">$v</repeatForSequence>)</math>|$l</p>
expect:
    shows: "(1, 2, 3)|6|(3, 4)|-1|＿ + 1|＿ + 1|(1, 2)|34"
    diagnostics:
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: $l, code: doenet-w0203 }
        - { level: warning, marks: <sequence length="2" asList="false"/>, code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'no warning at "asList=\"false\""'
    cells:
        ref: "#2957, #4681, #3796, #4315"
        reason: "the deprecation warning marks the whole tag; an evaluation and a repeat in a math are refused; a sequence written outside brackets is its items"
        fails:
            - "after the load: shows"
            - 'no warning at "asList=\"false\""'
            - 'unexpected warning doenet-w0108 at "<list type=\"math\" name=\"l\" asList=\"false\">3 4</list>"'
            - 'unexpected warning doenet-w0108 at "<sequence length=\"3\" asList=\"false\"/>"'
            - 'unexpected error cells-unsupported at "<math>$$f($l)</math>"'
            - 'unexpected error cells-unsupported at "<math>(<repeatForSequence length=\"2\" valueName=\"v\" '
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
- inside a `<math>`, a list in brackets is its items (LISTS-2.9); outside them it is a blank with a
  warning (LISTS-1.7).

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
expectedFailures:
    cells:
        ref: "#3808"
        reason: "a line outside a graph shows its equation as 0 = y - 1, not as written"
        fails:
            - "after the load: shows"
```

```yaml case
name: lines and angles a repeat writes in a paragraph keep their commas
doenetML: |
    <p><repeat for="1 2 3" valueName="v"><line>y=$v</line></repeat></p>
    <p><repeat for="1 2 3" valueName="v"><angle>$v</angle></repeat></p>
expect: { shows: "y = 1, y = 2, y = 3 1, 2, 3" }
expectedFailures:
    cells:
        ref: "#3808"
        reason: "a line outside a graph shows its equation rearranged, 0 = y - 1"
        fails:
            - "after the load: shows"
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
    cells:
        ref: "#2957, #3837"
        reason: "the deprecation warning marks the whole tag, not the attribute, and a paragraph holding a list has no text"
        fails:
            - 'after the load: $b.text is'
            - 'after the load: $c.text is'
            - 'after the load: $d.text is'
            - 'after the load: no warning at "asList"'
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"b\"><group asList><number>1</number><number>2</number></group>|<group><number>1</number>'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number>1</number><number>2</number></group>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList=\"false\"><list>1 2 3</list></group>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><list asList=\"false\">1 2 3</list></group>"'
            - 'after the load: unexpected warning doenet-w0108 at "<list asList=\"false\">1 2 3</list>"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"c\"><group asList><group><number>1</number><number>2</number></group><number>3</number>'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><group><number>1</number><number>2</number></group><number>3</number></group>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><group asList><number>1</number><number>2</number></group><group asList><number>'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number>3</number><number>4</number></group>"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"d\"><repeatForSequence from=\"1\" to=\"2\" valueName=\"v\"><list>$v 9</list>'
            - 'after the load: unexpected warning doenet-w0108 at "<repeatForSequence asList=\"false\" from=\"1\" to=\"3\" valueName=\"v\"><number>$v</number>'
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
    cells:
        ref: "#2957, #3837"
        reason: "the deprecation warning marks the whole tag, not the attribute, and a paragraph holding a list has no text"
        fails:
            - 'after the load: $a.text is'
            - 'after the load: $b.text is'
            - 'after the load: $c.text is'
            - 'after the load: no warning at "asList"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"a\"><group asList><number>1</number><sequence length=\"0\"/><number>2</number></group>'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number>1</number><sequence length=\"0\"/><number>2</number></group>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><sequence length=\"0\"/><number>1</number><number>2</number></group>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number>1</number><number>2</number><sequence length=\"0\"/></group>"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"b\"><group asList><number hide>1</number><number>2</number><number>3</number></group>'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number hide>1</number><number>2</number><number>3</number></group>"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"c\"><group asList><number>1</number> <number>2</number> $s $s2 <number>3</number></group>'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number>1</number> <number>2</number> $s $s2 <number>3</number></group>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number>1</number><group> </group><number>2</number></group>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number>1</number> <number>2</number> $s3 <number>3</number></group>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number>1</number> <number>2</number> <number>3</number></group>"'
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
    cells:
        ref: "#2957, #3837"
        reason: "the deprecation warning marks the whole tag, not the attribute, and a paragraph holding a list has no text"
        fails:
            - 'after the load: $a.text is'
            - 'after the load: $b.text is'
            - 'after the load: $c.text is'
            - 'after the load: no warning at "asList"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"a\"><group asList><number>1</number><number>2</number><me>x</me></group></p>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><number>1</number><number>2</number><me>x</me></group>"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"b\"><group asList><list>1 2</list><me>x</me></group></p>"'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><list>1 2</list><me>x</me></group>"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"c\">lead <group asList><list>1 2</list><me>x</me></group></p>"'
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
        ref: "#2957, #3837, #4689"
        reason: "the deprecation warning marks the whole tag; a paragraph holding a list has no text; a reference to an iteration holding a repeat is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: $b.text is'
            - 'after the load: $c.text is'
            - 'after the load: no warning at "asList"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"b\">$r|$r[1]|$rr[1]</p>"'
            - 'after the load: unexpected error cells-uncopyable-type at "$rr[1]"'
            - 'after the load: unexpected warning cells-unsupported at "<p name=\"c\">$g|<group extend=\"$g\"/>|<list extend=\"$cs\"/>|<group asList><differences>'
            - 'after the load: unexpected warning doenet-w0108 at "<group asList><differences>1 4 9</differences> <text>x</text></group>"'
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
LISTS-1.3.

**Related.** LISTS-1.3, LISTS-2.3, LISTS-1.4, INTERACTION-1.2.

**Status.** Known violations: #3859 (the cells core drops a value written to a sorted entry),
#4313 (on the cells core an index into a sort of points is a number), #4314 (the JavaScript core:
once one drag of a sorted point passes its neighbor, the rest of the drag moves the neighbor).

**Cases.**

```yaml case
name: an index is an entry, numItems the count
doenetML: <list name="l">5 3 1</list><p>$l[2] $l.numItems</p>
expect: { shows: "5, 3, 1 3 3" }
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
expectedFailures:
    cells:
        ref: "#3859"
        reason: "the change is dropped, with a warning at the input, at the load and at the edit (cells-request-lands-nowhere)"
        fails:
            - "after step 1 (typeMath): shows"
            - 'after the load: unexpected warning cells-request-lands-nowhere at "<mathInput name=\"mi\">$s[1]</mathInput>'
            - 'after step 1 (typeMath): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"mi\">$s[1]</mathInput>'
```

```yaml case
principle: LISTS-1.4
name: what is typed in a collected input, or in an extend of one, goes to its source
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p><repeatForSequence length="$n" name="r"><mathInput name="mi"/></repeatForSequence></p>
    <p><collect name="col" componentType="mathInput" from="$r"/></p>
    <p><mathInput name="e" extend="$col[1]"/></p>
expect: { shows: "[1] [] [] []" }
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
```

```yaml case
name: what is typed in an entry of a reference to a collect of inputs goes to its source, as the count changes
doenetML: |
    <mathInput name="n" prefill="1"/>
    <p><repeatForSequence length="$n" name="r"><mathInput name="mi"/></repeatForSequence></p>
    <p><collect name="col" componentType="mathInput" from="$r"/></p>
    <p><group name="gc">$col</group></p>
    <p>v: <repeat for="$col" valueName="v">$v.value</repeat></p>
expect: { shows: "[1] [] [] [] v: ＿" }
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
    cells:
        ref: "#3015, #3847"
        reason: "a reference to a collect, and a repeat over one, are refused, so its entries can't be typed into"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$col"'
            - "after step 1 (typeMath): Error"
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
expect: { shows: "[1] [] [] [] [] [] ＿ 1a: ＿ 1b: ＿ 1c: ＿ 1d: ＿ 1e: ＿" }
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
    cells:
        ref: "#3015, #3847, #3868"
        reason: "a reference to a collect, a repeat over one and an extend of a group holding a repeat are refused, so the entries can't be typed into"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$col"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-uncopyable-type at "$col"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-uncopyable-type at "$col"'
            - 'after step 3 (typeMath): Error: "w[2]" does not resolve: notFound'
            - 'after the load: unexpected error cells-boxed-referent at "<list name=\"values1a\" extend=\"$values1\"/>'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<list name=\"values1a\" extend=\"$values1\"/>'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<list name=\"values1a\" extend=\"$values1\"/>'
            - 'after the load: unexpected error cells-no-default-prop at "<list type=\"math\" name=\"values1\"><repeat for=\"$col\" valueName=\"v\">$v.value</repeat></list>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<list type=\"math\" name=\"values1\"><repeat for=\"$col\" valueName=\"v\">$v.value</repeat></list>"'
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<list type=\"math\" name=\"values1\"><repeat for=\"$col\" valueName=\"v\">$v.value</repeat></list>"'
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
expectedFailures:
    cells:
        ref: "#3847"
        reason: "a collect can't be read as the polygon's vertices"
        fails:
            - "after the load: shows"
            - "after the load: $poly.vertices[3] is"
            - 'after the load: unexpected error cells-no-default-prop at "<polygon name=\"poly\" vertices=\"$c\"/>"'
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
    shows: "[x] x + 1 3 apple 3.1416 true 4.5 fig false x + 1, 3.1416 3, 4.5 apple, fig true, false (x + 1, 3.14) ＿ + 1 7.5|2|apple, fig 3, 4.5, 7|x + 1, 3.1416, z|apple, fig, kiwi|true, false, true 3.1416|4.5|apple|x + 1, 3.1416 (x + 1)^{2}"
    diagnostics:
        - { level: warning, marks: $cm, code: doenet-w0203 }
steps:
    - do: typeMath
      name: mi
      value: y
      expect:
          shows: "[y] y + 1 3 apple 3.1416 true 4.5 fig false y + 1, 3.1416 3, 4.5 apple, fig true, false (y + 1, 3.14) ＿ + 1 7.5|2|apple, fig 3, 4.5, 7|y + 1, 3.1416, z|apple, fig, kiwi|true, false, true 3.1416|4.5|apple|y + 1, 3.1416 (y + 1)^{2}"
          diagnostics:
              - { level: warning, marks: $cm, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#3847"
        reason: "a bare reference to a collect where values are read has no value (cells-no-default-prop, cells-uncopyable-type)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$cm"'
            - 'after the load: unexpected error cells-no-default-prop at "<math>($cm)</math>"'
            - 'after the load: unexpected error cells-no-default-prop at "<math>$cm + 1</math>"'
            - 'after the load: unexpected error cells-no-default-prop at "<sum>$cn</sum>"'
            - 'after the load: unexpected warning doenet-w0203 at "$ct"'
            - 'after the load: unexpected error cells-no-default-prop at "<list>$cn 7</list>"'
            - 'after the load: unexpected error cells-no-default-prop at "<list>$cm z</list>"'
            - 'after the load: unexpected error cells-no-default-prop at "<list>$ct kiwi</list>"'
            - 'after the load: unexpected error cells-no-default-prop at "<list>$cb true</list>"'
            - 'after the load: unexpected error cells-uncopyable-type at "$cm"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no warning at "$cm"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<math>($cm)</math>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<math>$cm + 1</math>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<sum>$cn</sum>"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0203 at "$ct"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<list>$cn 7</list>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<list>$cm z</list>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<list>$ct kiwi</list>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<list>$cb true</list>"'
            - 'after step 1 (typeMath): unexpected error cells-uncopyable-type at "$cm"'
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
    shows: "x 3 apple true z x, z [x] [z] [3] [apple] [true]"
steps:
    - do: typeMath
      name: mi
      value: y
      expect:
          shows: "y 3 apple true z y, z [y] [z] [3] [apple] [true]"
    - do: typeMath
      name: miFixed
      value: w
      expect:
          shows: "y 3 apple true z y, z [y] [z] [3] [apple] [true]"
    - do: typeMath
      name: ni
      value: "5"
      expect:
          shows: "y 5 apple true z y, z [y] [z] [5] [apple] [true]"
    - do: typeText
      name: ti
      value: kiwi
      expect:
          shows: "y 5 kiwi true z y, z [y] [z] [5] [kiwi] [true]"
    - do: setBoolean
      name: bi
      value: false
      expect:
          shows: "y 5 kiwi false z y, z [y] [z] [5] [kiwi] [false]"
expectedFailures:
    cells:
        ref: "#3178"
        reason: "a warning at load at the input bound to the fixed entry"
        fails:
            - 'after the load: unexpected warning cells-request-lands-nowhere at "<mathInput name=\"miFixed\" bindValueTo='
            - 'after step 1 (typeMath): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"miFixed\" bindValueTo='
            - 'after step 2 (typeMath): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"miFixed\" bindValueTo='
            - 'after step 3 (typeMath): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"miFixed\" bindValueTo='
            - 'after step 4 (typeText): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"miFixed\" bindValueTo='
            - 'after step 5 (setBoolean): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"miFixed\" bindValueTo='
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
    ref: "#4313"
    reason: "an index into a sort of points is a number, so the extend is an error (cells-arity-mismatch), with #4175's infos, and the drag step refuses a path on what is in error"
    fails:
      - "after the load: shows"
      - 'after the load: unexpected error cells-arity-mismatch at "<point name=\"P\" extend=\"$s[1]\"/>"'
      - "after step 1 (drag): Error: a drag passes through a path only for a point, not a <_error>"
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
expectedFailures:
    cells:
        ref: "#3859"
        reason: "the change is dropped, with an info at each input (cells-request-meets-no-inverse)"
        fails:
            - 'after the load: unexpected warning cells-request-lands-nowhere at "<mathInput name=\"mi1\" bindValueTo=\"$'
            - 'after the load: unexpected warning cells-request-lands-nowhere at "<mathInput name=\"mi4\" bindValueTo=\"$'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"mi1\" bindValueTo=\"$'
            - 'after step 1 (typeMath): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"mi4\" bindValueTo=\"$'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"mi1\" bindValueTo=\"$'
            - 'after step 2 (typeMath): unexpected warning cells-request-lands-nowhere at "<mathInput name=\"mi4\" bindValueTo=\"$'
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
expectedFailures:
    cells:
        ref: "#3462"
        reason: "the entry the write changed is lost on reload"
        fails:
            - "after a save and reload (variant 1)"
            - "after a save and reload (variant 2)"
            - "after a save and reload (variant 3)"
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
expectedFailures:
    cells:
        ref: "#3462"
        reason: "the booleans set are saved, but those set in pieces are lost on reload"
        fails:
            - 'after a save and reload: <span> (<p> (<document> (the document''s child 1)''s child 1)''s child 1)''s child 1 is {"element":"boolean","props":{"value":true},"children":[]}, was {"element":"boolean","props":{"value":false},"children":[]}'
            - "after a save and reload: it saves"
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
    shows: "1, 2.5, 3 x, y + 1, (a, b) a, b, c true, false, true (1, 2), [3, 4] ＿ + 1 a, b, c 6.5 3 1, 2.5, 3, 4 | x, y + 1, (a, b), z | a, b, c, d | true, false, true, false 2.5 (a, b) a false [3, 4] a (1, x) true"
    diagnostics:
        - { level: warning, marks: $ml, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4440"
        reason: "a point made from a number entry and a math entry that is a symbol shows (1, 0), dropping the symbol"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#3462"
        reason: "the values typed into pieces and into the boolean are saved, but lost on reload"
        fails:
            - "after step 7 (reload): shows"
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
    shows: "[3] 2, 3, 4|The draws are in 2, 3, 4. (2, 3, 4)|＿ + 1|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 9|3 2, 3, 4|30, 75, 87, 147 3|12|2, 5, 9|1, 2, 3, 4|(30, 75)|2"
    diagnostics:
        - { level: warning, marks: $which, code: doenet-w0203 }
steps:
    - do: typeMath
      name: n
      value: "5"
      expect:
          shows: "[5] 2, 3, 4, 5, 5|The draws are in 2, 3, 4, 5, 5. (2, 3, 4, 5, 5)|＿ + 1|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 19|5 2, 3, 4, 5, 5|30, 75, 87, 147 3|12|2, 5, 9, 14, 19|1, 2, 3, 4|(30, 75)|2"
          diagnostics:
              - { level: warning, marks: $which, code: doenet-w0203 }
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] 2|The draws are in 2. 2|＿ + 1|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 2|1 2|30, 75, 87, 147 ＿|12|2|1, 2, 3, 4|(30, 75)|2"
          diagnostics:
              - { level: warning, marks: $which, code: doenet-w0203 }
              - { level: info, marks: "$which[2]" }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] |The draws are in . ＿|＿ + 1|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 0|0 |30, 75, 87, 147 ＿|12||1, 2, 3, 4|(30, 75)|2"
          showsOf:
              - { name: p1, shows: "|The draws are in ." }
              - { name: p2, shows: "＿|＿ + 1|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4" }
              - { name: p3, shows: "0|0" }
              - { name: p5, shows: "|30, 75, 87, 147" }
              - { name: p4, shows: "＿|12||1, 2, 3, 4|(30, 75)|2" }
          diagnostics:
              - { level: warning, marks: $which, code: doenet-w0203 }
              - { level: info, marks: $which, code: doenet-i0064 }
              - { level: info, marks: "$which[2]" }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] 2, 3|The draws are in 2, 3. (2, 3)|＿ + 1|(3, 1, 2, 4)|30, 75, 87, 147|3, 1, 2, 4 5|2 2, 3|30, 75, 87, 147 3|12|2, 5|1, 2, 3, 4|(30, 75)|2"
          diagnostics:
              - { level: warning, marks: $which, code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#4235, #4192, #1499"
        reason: "a sum and a count of no results are blanks, not 0, and an index past an end that can change has no info"
        fails:
            - 'after step 2 (typeMath): no info at "$which[2]"'
            - "after step 3 (typeMath): shows"
            - "after step 3 (typeMath): p3 shows"
            - 'after step 3 (typeMath): no info at "$which[2]"'
    cells:
        ref: "#4176, #3005"
        reason: "a sequence whose length a value gives is an error as the target (cells-no-default-prop), so the searchSorted has no results"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$which"'
            - 'after the load: unexpected error cells-no-default-prop at "<searchSorted name=\"which\" target=\"$draws\">$cum</searchSorted>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no warning at "$which"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<searchSorted name=\"which\" target=\"$draws\">$cum</searchSorted>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no warning at "$which"'
            - 'after step 2 (typeMath): no info at "$which[2]"'
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<searchSorted name=\"which\" target=\"$draws\">$cum</searchSorted>"'
            - "after step 3 (typeMath): shows"
            - "after step 3 (typeMath): p1 shows"
            - "after step 3 (typeMath): p3 shows"
            - "after step 3 (typeMath): p5 shows"
            - "after step 3 (typeMath): p4 shows"
            - 'after step 3 (typeMath): no warning at "$which"'
            - 'after step 3 (typeMath): no info at "$which"'
            - 'after step 3 (typeMath): no info at "$which[2]"'
            - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<searchSorted name=\"which\" target=\"$draws\">$cum</searchSorted>"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): no warning at "$which"'
            - 'after step 4 (typeMath): unexpected error cells-no-default-prop at "<searchSorted name=\"which\" target=\"$draws\">$cum</searchSorted>"'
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
steps:
    - { do: typeMath, name: n, value: "4", expect: { shows: "[4] 1, 3, 6, 10 x 1:1, 2:3, 3:6, 4:10|2 1, 2 3, 2 6, 2 10|1, 3, 6, 10, x" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] x ||x" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] 1, 3 x 1:1, 2:3|2 1, 2 3|1, 3, x" } }
expectedFailures:
    cells:
        ref: "#4176, #3822"
        reason: "a sequence whose length a value gives among the items is an error, and a repeat over the operator is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<cumulativeSum name=\"cum\">$sq</cumulativeSum>"'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$cum\" valueName=\"c\" indexName=\"i\"><text>$'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$cum\" valueName=\"c\"><math>2$c</math></repeat>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum name=\"cum\">$sq</cumulativeSum>"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$cum\" valueName=\"c\" indexName=\"i\"><text>$'
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$cum\" valueName=\"c\"><math>2$c</math></repeat>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum name=\"cum\">$sq</cumulativeSum>"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$cum\" valueName=\"c\" indexName=\"i\"><text>$'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$cum\" valueName=\"c\"><math>2$c</math></repeat>"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum name=\"cum\">$sq</cumulativeSum>"'
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$cum\" valueName=\"c\" indexName=\"i\"><text>$'
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "<repeat for=\"$cum\" valueName=\"c\"><math>2$c</math></repeat>"'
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
steps:
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] Sums: . A B [graph: point] [], [] 2, 3, 1" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] Sums: 1. 1 A B [graph: math, point] 1 [], [] 2, 3, 1" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] Sums: 1, 3, 6. 1, 3, 6 A B [graph: math, math, math, point] 1, 2, 3 [], [] 2, 3, 1" } }
expectedFailures:
    cells:
        ref: "#4176, #4134"
        reason: "a sequence whose length a value gives among the items is an error, and a graph is sent no description"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<cumulativeSum>$sq</cumulativeSum>"'
            - 'after the load: unexpected error cells-no-default-prop at "<sortIndices>$sq</sortIndices>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum>$sq</cumulativeSum>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<sortIndices>$sq</sortIndices>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum>$sq</cumulativeSum>"'
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<sortIndices>$sq</sortIndices>"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum>$sq</cumulativeSum>"'
            - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<sortIndices>$sq</sortIndices>"'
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
collects in one build; a name after a collect differs between the builds).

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
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a sort's entries are points of two coordinates: a point of three is cut to two"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#4058"
        reason: "a list of points gives only its first point as vertices"
        fails:
            - "after the load: renders pg: vertices"
            - "after the load: renders c: vertices"
            - "after the load: $pg.numVertices is"
            - "after the load: $c.numVertices is"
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
```

```yaml case
name: a line segment's endpoints read a list of two points as its entries
doenetML: |
    <list type="point" name="l">(1,2) (3,4)</list>
    <graph><lineSegment name="s" endpoints="$l"/></graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [3, 4]] }
expectedFailures:
    cells:
        ref: "#4058"
        reason: "a list of points gives only its first point as an endpoint"
        fails:
            - "after the load: renders s: endpoints"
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
expectedFailures:
    cells:
        ref: "#3984, #3005, #3436"
        reason: "a list of targets gives an indexOf or a searchSorted one place, so neither can be indexed, and an iterate picked by an index shows as a tuple"
        fails:
            - "after the load: p4 shows"
            - "after the load: p5 shows"
            - "after the load: p12 shows"
            - 'after the load: unexpected error cells-not-indexable at "$io[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$ss[2]"'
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
  shows: CHOICES-1.8.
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

**Coordinates.** `.x`, `.y` and `.z` are coordinates, and exist only on a tuple or vector, as its
first, second and third entries. On a scalar, or on any matrix (a row or column matrix too), they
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

**Status.** Known violations: #2674 (a name or property after a collection is a warning, or an
error with no error box), #4191 (an `<indexOf>` or `<searchSorted>` of one target is a list of one on
the JavaScript core), #3984 (one of a list target is one number on the cells core), #3241 (`.x` of a scalar or a matrix is the whole value, or a matrix's first row,
with no error; `.z` past the last coordinate is a silent blank; a matrix's row is a 1×n matrix in JavaScript,
not a vector, and a `<matrix>` of `<row>`s fails to load on cells).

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
expectedFailures:
    cells:
        ref: "#3984"
        reason: "a list target of one is read as one value: an index or numItems is an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-not-indexable at "$i[1]"'
            - 'after the load: unexpected error cells-unknown-prop at "$i.numItems"'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "<solveEquations> is not supported"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$s[1]"'
            - 'after the load: unexpected error cells-not-indexable at "$s[1]"'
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
    cells:
        ref: "#3241"
        reason: "`$M.x` is the first row, with no error, and the row is the tuple `(1, 2)`, not a vector, so it equals the open interval: true|true"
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

**Status.** Known violations: #2674 (an error here is a warning, or has no error box: `$l.numComponents`
is a blank), #2652 (`$g.P[1]`
through a group holding a list, and `$r[2].g.P` from outside a repeat, are silent blanks), #2569
(`<collect fixed|disabled|hide>` gives them to what it collects).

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
    cells:
        ref: "#4378"
        reason: "a property after an index into the list is refused (cells-path-too-deep): an error with a box"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-path-too-deep at "$l[1].latex"'
            - 'after the load: unexpected error cells-path-too-deep at "$l[2].latex"'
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
expectedFailures:
    cells:
        ref: "#3913"
        reason: "`$t.categories` shows only the first category"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#3852"
        reason: "a cumulativeSum and a differences have no numItems, and a select of several refuses it"
        fails:
            - "after the load: counts shows"
            - 'after the load: unexpected error cells-unknown-prop at "$cs.numItems"'
            - 'after the load: unexpected error cells-unknown-prop at "$df.numItems"'
            - 'after the load: unexpected error cells-banned at "$sel.numItems"'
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
expectedFailures:
    cells:
        ref: "#3445, #3846, #3003"
        reason: "a list of vectors is unsupported, a collect of paragraphs is refused, and a collect has no numItems"
        fails:
            - "after the load: counts shows"
            - 'after the load: unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">'
            - 'after the load: unexpected error cells-bad-collect-type at "<collect name=\"cpp\"'
```

```yaml case
name: numItems follows the number of items as it changes
doenetML: |
    <mathInput name="n" prefill="2"/>
    <repeatForSequence name="r" length="$n" valueName="v"><p>$v</p></repeatForSequence>
    <sequence name="sq" length="$n"/>
    <p>$r.numItems $sq.numItems</p>
expect: { shows: "[2] 1 2 1, 2 2 2" }
steps:
    - {
          do: typeMath,
          name: n,
          value: "4",
          expect: { shows: "[4] 1 2 3 4 1, 2, 3, 4 4 4" },
      }
expectedFailures:
    cells:
        ref: "#3003"
        reason: "a sequence has no numItems"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$sq.numItems"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$sq.numItems"'
```

```yaml case
name: numItems is the collection's, not an item's; an item that is a collection is reached by index
doenetML: |
    <repeat name="r" for="1 2 3" valueName="v"><sequence length="$v"/></repeat>
    <select name="s" numToSelect="2"><option><sequence length="4"/></option><option><sequence length="4"/></option></select>
    <p name="q">$r.numItems $r[3].numItems $s.numItems $s[1].numItems</p>
expect:
    showsOf: [{ name: q, shows: "3 3 2 4" }]
expectedFailures:
    cells:
        ref: "#3852"
        reason: "a select of several refuses numItems, and numItems after an index names nothing"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error doenet-w0104 at "$r[3].numItems"'
            - 'after the load: unexpected error cells-banned at "$s.numItems"'
            - 'after the load: unexpected error doenet-w0104 at "$s[1].numItems"'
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
expectedFailures:
    cells:
        ref: "#3852"
        reason: "a collection's hide and disabled are missing or not booleans, and fixed after an index names nothing"
        fails:
            - "after the load: p3 shows"
            - "after the load: p4 shows"
            - 'after the load: unexpected error cells-unknown-prop at "$pl.disabled"'
            - 'after the load: unexpected error cells-unknown-prop at "$r.disabled"'
            - 'after the load: unexpected error cells-banned at "$s.disabled"'
            - 'after the load: unexpected error doenet-w0104 at "$cc.disabled"'
            - 'after the load: unexpected error cells-unknown-prop at "$c.disabled"'
            - 'after the load: unexpected error doenet-w0104 at "$r[1].fixed"'
            - 'after the load: unexpected error doenet-w0104 at "$s[1].fixed"'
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
    cells:
        ref: "#3852, #3003"
        reason: "a select of several refuses numItems, and a collect has none"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-banned at "$s.numItems"'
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
    cells:
        ref: "#3852"
        reason: "a collect's maxNumber and a repeat's length are read as properties"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$c.maxNumber"'
            - 'after the load: no error at "$r.length"'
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
    cells:
        ref: "#3852, #3003, #4175, #4361"
        reason: "a collect's maxNumber and an iterates' numIterates are read as properties, a select of several refuses numItems and a collect has none, the sort of points gives infos with no place, and forceSymbolic is refused"
        fails:
            - "after the load: q shows"
            - "after the load: q2 shows"
            - 'after the load: no error at "$cm.maxNumber"'
            - 'after the load: no error at "$fi.numIterates"'
            - 'after the load: unexpected error cells-banned at "$sel.numItems"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<functionIterates name=\"fi\"'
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
    cells:
        ref: "#3852"
        reason: "a sampler has no type or from"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-unknown-prop at "$srn.from"'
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
    cells:
        ref: "#3852"
        reason: "a sort's numValues is its count"
        fails:
            - "after the load: q shows"
            - 'after the load: no error at "$so.numValues"'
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
    cells:
        ref: "#3854"
        reason: "a click of the updateValue whose target is in error adds a warning (w0223)"
        fails:
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv1\" target=\"$col.'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv1\" target=\"$col.'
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
expectedFailures:
    cells:
        ref: "#4378"
        reason: "a property after an index is refused as too deep"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-path-too-deep at "$bl[3].text"'
```

```yaml case
name: an entry's list is its items, indexed, summed, joined and counted
doenetML: |
    <list name="g"><math>(1,2)</math><math>(3,4)</math></list>
    <p>$g[2].list|$g[2].list[2]|<sum>$g[1].list[1] $g[2].list[1]</sum></p>
    <p><list name="cl" type="number">$g[1].list $g[2].list</list>|$cl.numItems</p>
expect: { shows: "(1, 2), (3, 4) 3, 4|4|4 1, 2, 3, 4|4" }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a math has no list property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$g[2].list"'
            - 'after the load: unexpected error cells-unknown-prop at "$g[2].list[2]"'
            - 'after the load: unexpected error cells-unknown-prop at "$g[1].list[1]"'
            - 'after the load: unexpected error cells-unknown-prop at "$g[2].list[1]"'
            - 'after the load: unexpected error cells-unknown-prop at "$g[1].list"'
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
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a math has no list property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$g[2].list[1]"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$g[2].list[1]"'
```

```yaml case
principle: sampleMultivariateRandomNumber.draw
name: an attribute made from an entry's list takes its items
doenetML: |
    <setup><list name="g"><math>(2,3,4)</math></list><sampleMultivariateRandomNumber name="s" type="hypergeometric" numInCategories="$g[1].list" numDraws="5"/></setup>
    <p><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="$g[1].list" numDraws="9"/></p>
    <p><boolean>$s.numItems = 3 and $s[1] + $s[2] + $s[3] = 5</boolean></p>
expect: { shows: "2, 3, 4 true" }
expectedFailures:
    cells:
        ref: "#2987"
        reason: "a math has no list property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$g[1].list"'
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
    cells:
        ref: "#2987"
        reason: "a math has no matrix property: an error at each reference, and the inputs show error boxes"
        fails:
            - "after the load: shows"
            - "after the load: unexpected error cells-unknown-prop"
            - "after step 1 (typeMath)"
            - "after step 2 (typeMath)"
            - "after step 3 (typeMath)"
            - "after step 4 (typeMath)"
            - "after step 5 (typeMath)"
            - "after step 6 (typeMath)"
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
steps:
    - do: typeMath
      name: n
      value: "4"
      expect:
          shows: "[4] [2] [3] 3.7|3.7|3.7|3.7|3.7|＿ 3 true false true 0 (0, 0) 3.7|3.7|3.7 + 1|3.7|3 1.23, 3.7, 7.41, 12.3|1.23, 3.7, 7.41, 12.3|⟦⟧ ⟦⟧|false|true true|⟦⟧|⟦⟧ 24.69|2 2 1, 2, 3, 4|2"
          diagnostics:
              - { level: info, marks: "$c[5].text" }
              - { level: error, marks: $c.value, code: doenet-w0200 }
              - { level: error, marks: $c.text, code: doenet-w0200 }
              - { level: error, marks: $c.displayDigits, code: doenet-w0200 }
              - { level: error, marks: $c.styleNumber, code: doenet-w0200 }
    - do: typeMath
      name: mi
      value: "3"
      expect:
          shows: "[4] [3] [3] 3.7|3.7|3.7|3.7|7.41|＿ 3 true false true 0 (0, 0) 3.7|3.7|3.7 + 1|3.7|3 1.23, 3.7, 7.41, 12.3|1.23, 3.7, 7.41, 12.3|⟦⟧ ⟦⟧|false|true true|⟦⟧|⟦⟧ 24.69|2 2 1, 2, 3, 4|3"
          diagnostics:
              - { level: info, marks: "$c[5].text" }
              - { level: error, marks: $c.value, code: doenet-w0200 }
              - { level: error, marks: $c.text, code: doenet-w0200 }
              - { level: error, marks: $c.displayDigits, code: doenet-w0200 }
              - { level: error, marks: $c.styleNumber, code: doenet-w0200 }
    - do: typeMath
      name: ddi
      value: "1"
      expect:
          shows: "[4] [3] [1] 4|4|4|4|7|＿ 1 true false true 0 (0, 0) 4|4|3.7 + 1|4|1 1, 4, 7, 10|1, 4, 7, 10|⟦⟧ ⟦⟧|false|true true|⟦⟧|⟦⟧ 24.69|2 2 1, 2, 3, 4|3"
          diagnostics:
              - { level: info, marks: "$c[5].text" }
              - { level: error, marks: $c.value, code: doenet-w0200 }
              - { level: error, marks: $c.text, code: doenet-w0200 }
              - { level: error, marks: $c.displayDigits, code: doenet-w0200 }
              - { level: error, marks: $c.styleNumber, code: doenet-w0200 }
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] [3] [1] ＿|＿|＿|＿|＿|＿ ＿ ＿ ＿ ＿ ＿ ＿ ＿|＿|＿ + 1|＿|＿ 1|1|⟦⟧ ⟦⟧|false|true ＿|⟦⟧|⟦⟧ 1|＿ ＿ 1|＿"
          diagnostics:
              - { level: info, marks: "$c[2].value" }
              - { level: info, marks: "$c[2].text" }
              - { level: info, marks: "$c[2].latex" }
              - { level: info, marks: "$c[2].number" }
              - { level: info, marks: "$c[$i].value" }
              - { level: info, marks: "$c[5].text" }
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
              - { level: error, marks: $c.value, code: doenet-w0200 }
              - { level: error, marks: $c.text, code: doenet-w0200 }
              - { level: error, marks: $c.displayDigits, code: doenet-w0200 }
              - { level: error, marks: $c.styleNumber, code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674, #1499, #3210, #4499"
        reason: "a name after the operator is a warning with no box, and its displayDigits and styleNumber are read, each entry's; an index past an end that can change has no info; a number of a blank is NaN"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$c[5].text"'
            - 'after the load: no error at "$c.value"'
            - 'after the load: no error at "$c.text"'
            - 'after the load: no error at "$c.displayDigits"'
            - 'after the load: no error at "$c.styleNumber"'
            - 'after the load: unexpected warning doenet-w0200 at "$c.value"'
            - 'after the load: unexpected warning doenet-w0200 at "$c.text"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "$c[5].text"'
            - 'after step 1 (typeMath): no error at "$c.value"'
            - 'after step 1 (typeMath): no error at "$c.text"'
            - 'after step 1 (typeMath): no error at "$c.displayDigits"'
            - 'after step 1 (typeMath): no error at "$c.styleNumber"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0200 at "$c.value"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0200 at "$c.text"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no info at "$c[5].text"'
            - 'after step 2 (typeMath): no error at "$c.value"'
            - 'after step 2 (typeMath): no error at "$c.text"'
            - 'after step 2 (typeMath): no error at "$c.displayDigits"'
            - 'after step 2 (typeMath): no error at "$c.styleNumber"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0200 at "$c.value"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0200 at "$c.text"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): no info at "$c[5].text"'
            - 'after step 3 (typeMath): no error at "$c.value"'
            - 'after step 3 (typeMath): no error at "$c.text"'
            - 'after step 3 (typeMath): no error at "$c.displayDigits"'
            - 'after step 3 (typeMath): no error at "$c.styleNumber"'
            - 'after step 3 (typeMath): unexpected warning doenet-w0200 at "$c.value"'
            - 'after step 3 (typeMath): unexpected warning doenet-w0200 at "$c.text"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): no info at "$c[2].value"'
            - 'after step 4 (typeMath): no info at "$c[2].text"'
            - 'after step 4 (typeMath): no info at "$c[2].latex"'
            - 'after step 4 (typeMath): no info at "$c[2].number"'
            - 'after step 4 (typeMath): no info at "$c[$i].value"'
            - 'after step 4 (typeMath): no info at "$c[5].text"'
            - 'after step 4 (typeMath): no info at "$c[2].displayDigits"'
            - 'after step 4 (typeMath): no info at "$c[2].fixed"'
            - 'after step 4 (typeMath): no info at "$c[2].hidden"'
            - 'after step 4 (typeMath): no info at "$c[2].isNumber"'
            - 'after step 4 (typeMath): no info at "$c[2].styleNumber"'
            - 'after step 4 (typeMath): no info at "$c[2].anchor"'
            - 'after step 4 (typeMath): no info at "$s[2].math"'
            - 'after step 4 (typeMath): no info at "$s[2].text"'
            - 'after step 4 (typeMath): no info at "$s[$i].text"'
            - 'after step 4 (typeMath): no error at "$c.value"'
            - 'after step 4 (typeMath): no error at "$c.text"'
            - 'after step 4 (typeMath): no error at "$c.displayDigits"'
            - 'after step 4 (typeMath): no error at "$c.styleNumber"'
            - 'after step 4 (typeMath): unexpected warning doenet-w0200 at "$c.value"'
            - 'after step 4 (typeMath): unexpected warning doenet-w0200 at "$c.text"'
    cells:
        ref: "#4176, #4378, #3822"
        reason: "a sequence whose length a value gives among the items is an error, a property after an index is refused, and a repeat over the operator is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$c[5].text"'
            - 'after the load: no error at "$c.value"'
            - 'after the load: no error at "$c.text"'
            - 'after the load: no error at "$c.displayDigits"'
            - 'after the load: no error at "$c.styleNumber"'
            - 'after the load: unexpected error cells-no-default-prop at "<cumulativeSum name=\"c\" displayDigits=\"$dd\">$src</cumulativeSum>"'
            - 'after the load: unexpected error cells-no-default-prop at "<sortIndices name=\"s\">$src</sortIndices>"'
            - 'after the load: unexpected error cells-boxed-referent at "<p>$c[2].value|$c[2].text|$c[2].latex|$c[2].number|$c[$i].value|$c[5].text</p>"'
            - 'after the load: unexpected error cells-boxed-referent at "<p>$c[2].displayDigits $c[2].fixed $c[2].hidden $c[2].isNumber $c[2].styleNumber $c[2].anchor</p>"'
            - 'after the load: unexpected error cells-boxed-referent at "<text>$c[2].text</text>"'
            - 'after the load: unexpected error cells-boxed-referent at "<p>$c|<text>$c</text>|$c.value $c.text|$c.fixed|$c[1].fixed $c[2].fixed|$c.displayDigits|$c.styleNumber</p>"'
            - 'after the load: unexpected error cells-boxed-referent at "<p><sum><repeat for=\"$c\" valueName=\"ev\">$ev.number</repeat></sum>|$s[2].math $s[2].text $s|<text>$s[$i].text</text></p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$ev.number"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "$c[5].text"'
            - 'after step 1 (typeMath): no error at "$c.value"'
            - 'after step 1 (typeMath): no error at "$c.text"'
            - 'after step 1 (typeMath): no error at "$c.displayDigits"'
            - 'after step 1 (typeMath): no error at "$c.styleNumber"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum name=\"c\" displayDigits=\"$dd\">$src</cumulativeSum>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<sortIndices name=\"s\">$src</sortIndices>"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<p>$c[2].value|$c[2].text|$c[2].latex|$c[2].number|$c[$i].value|$c[5].text</p>"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<p>$c[2].displayDigits $c[2].fixed $c[2].hidden $c[2].isNumber $c[2].styleNumber $c[2].anchor</p>"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<text>$c[2].text</text>"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<p>$c|<text>$c</text>|$c.value $c.text|$c.fixed|$c[1].fixed $c[2].fixed|$c.displayDigits|$c.styleNumber</p>"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<p><sum><repeat for=\"$c\" valueName=\"ev\">$ev.number</repeat></sum>|$s[2].math $s[2].text $s|<text>$s[$i].text</text></p>"'
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$ev.number"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no info at "$c[5].text"'
            - 'after step 2 (typeMath): no error at "$c.value"'
            - 'after step 2 (typeMath): no error at "$c.text"'
            - 'after step 2 (typeMath): no error at "$c.displayDigits"'
            - 'after step 2 (typeMath): no error at "$c.styleNumber"'
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum name=\"c\" displayDigits=\"$dd\">$src</cumulativeSum>"'
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<sortIndices name=\"s\">$src</sortIndices>"'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<p>$c[2].value|$c[2].text|$c[2].latex|$c[2].number|$c[$i].value|$c[5].text</p>"'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<p>$c[2].displayDigits $c[2].fixed $c[2].hidden $c[2].isNumber $c[2].styleNumber $c[2].anchor</p>"'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<text>$c[2].text</text>"'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<p>$c|<text>$c</text>|$c.value $c.text|$c.fixed|$c[1].fixed $c[2].fixed|$c.displayDigits|$c.styleNumber</p>"'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<p><sum><repeat for=\"$c\" valueName=\"ev\">$ev.number</repeat></sum>|$s[2].math $s[2].text $s|<text>$s[$i].text</text></p>"'
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$ev.number"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): no info at "$c[5].text"'
            - 'after step 3 (typeMath): no error at "$c.value"'
            - 'after step 3 (typeMath): no error at "$c.text"'
            - 'after step 3 (typeMath): no error at "$c.displayDigits"'
            - 'after step 3 (typeMath): no error at "$c.styleNumber"'
            - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum name=\"c\" displayDigits=\"$dd\">$src</cumulativeSum>"'
            - 'after step 3 (typeMath): unexpected error cells-no-default-prop at "<sortIndices name=\"s\">$src</sortIndices>"'
            - 'after step 3 (typeMath): unexpected error cells-boxed-referent at "<p>$c[2].value|$c[2].text|$c[2].latex|$c[2].number|$c[$i].value|$c[5].text</p>"'
            - 'after step 3 (typeMath): unexpected error cells-boxed-referent at "<p>$c[2].displayDigits $c[2].fixed $c[2].hidden $c[2].isNumber $c[2].styleNumber $c[2].anchor</p>"'
            - 'after step 3 (typeMath): unexpected error cells-boxed-referent at "<text>$c[2].text</text>"'
            - 'after step 3 (typeMath): unexpected error cells-boxed-referent at "<p>$c|<text>$c</text>|$c.value $c.text|$c.fixed|$c[1].fixed $c[2].fixed|$c.displayDigits|$c.styleNumber</p>"'
            - 'after step 3 (typeMath): unexpected error cells-boxed-referent at "<p><sum><repeat for=\"$c\" valueName=\"ev\">$ev.number</repeat></sum>|$s[2].math $s[2].text $s|<text>$s[$i].text</text></p>"'
            - 'after step 3 (typeMath): unexpected error cells-unknown-prop at "$ev.number"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): no info at "$c[2].value"'
            - 'after step 4 (typeMath): no info at "$c[2].text"'
            - 'after step 4 (typeMath): no info at "$c[2].latex"'
            - 'after step 4 (typeMath): no info at "$c[2].number"'
            - 'after step 4 (typeMath): no info at "$c[$i].value"'
            - 'after step 4 (typeMath): no info at "$c[5].text"'
            - 'after step 4 (typeMath): no info at "$c[2].displayDigits"'
            - 'after step 4 (typeMath): no info at "$c[2].fixed"'
            - 'after step 4 (typeMath): no info at "$c[2].hidden"'
            - 'after step 4 (typeMath): no info at "$c[2].isNumber"'
            - 'after step 4 (typeMath): no info at "$c[2].styleNumber"'
            - 'after step 4 (typeMath): no info at "$c[2].anchor"'
            - 'after step 4 (typeMath): no info at "$s[2].math"'
            - 'after step 4 (typeMath): no info at "$s[2].text"'
            - 'after step 4 (typeMath): no info at "$s[$i].text"'
            - 'after step 4 (typeMath): no error at "$c.value"'
            - 'after step 4 (typeMath): no error at "$c.text"'
            - 'after step 4 (typeMath): no error at "$c.displayDigits"'
            - 'after step 4 (typeMath): no error at "$c.styleNumber"'
            - 'after step 4 (typeMath): unexpected error cells-no-default-prop at "<cumulativeSum name=\"c\" displayDigits=\"$dd\">$src</cumulativeSum>"'
            - 'after step 4 (typeMath): unexpected error cells-no-default-prop at "<sortIndices name=\"s\">$src</sortIndices>"'
            - 'after step 4 (typeMath): unexpected error cells-boxed-referent at "<p>$c[2].value|$c[2].text|$c[2].latex|$c[2].number|$c[$i].value|$c[5].text</p>"'
            - 'after step 4 (typeMath): unexpected error cells-boxed-referent at "<p>$c[2].displayDigits $c[2].fixed $c[2].hidden $c[2].isNumber $c[2].styleNumber $c[2].anchor</p>"'
            - 'after step 4 (typeMath): unexpected error cells-boxed-referent at "<text>$c[2].text</text>"'
            - 'after step 4 (typeMath): unexpected error cells-boxed-referent at "<p>$c|<text>$c</text>|$c.value $c.text|$c.fixed|$c[1].fixed $c[2].fixed|$c.displayDigits|$c.styleNumber</p>"'
            - 'after step 4 (typeMath): unexpected error cells-boxed-referent at "<p><sum><repeat for=\"$c\" valueName=\"ev\">$ev.number</repeat></sum>|$s[2].math $s[2].text $s|<text>$s[$i].text</text></p>"'
            - 'after step 4 (typeMath): unexpected error cells-unknown-prop at "$ev.number"'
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
    cells:
        ref: "#3852, #4714, #3853"
        reason: "a property after a select of several is refused (cells-banned), at the text holding it too; after a repeat or a group holding one the error doesn't suggest an index; an index after a group holding a repeat is refused"
        fails:
            - 'after the load: t shows'
            - 'after the load: no error at "$s.x" quoting ["$s.x","$s[1].x"]'
            - 'after the load: unexpected error cells-banned at "$s.x"'
            - 'after the load: unexpected error cells-banned at "<text name=\"t\">$s.x</text>"'
            - 'after step 1 (reload): t shows'
            - 'after step 1 (reload): no error at "$s.x" quoting ["$s.x","$s[1].x"]'
            - 'after step 1 (reload): unexpected error cells-banned at "$s.x"'
            - 'after step 1 (reload): unexpected error cells-banned at "<text name=\"t\">$s.x</text>"'
            - 'after step 2 (load): q2 shows'
            - 'after step 2 (load): no error at "$r.x" quoting ["$r.x","$r[1].x"]'
            - 'after step 2 (load): no error at "$g.x" quoting ["$g.x","$g[1].x"]'
            - 'after step 2 (load): no error at "$s.x" quoting ["$s.x","$s[1].x"]'
            - 'after step 2 (load): unexpected error cells-unknown-prop at "$r.x"'
            - 'after step 2 (load): unexpected error cells-unknown-prop at "$g.x"'
            - 'after step 2 (load): unexpected error cells-banned at "$s.x"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$g[2].P.x"'
```

### LISTS-2.4: a tag holding one component stands for it; holding several, it only holds them

**Rule.** A `<group>`, and each iteration of a repeat, pick of a selection and case shown, is a
wrapper of what it holds.

- **One component:** a tag made from the wrapper, an index or a property after it, and a bare
  reference where a value is read apply to that component (`<math extend="$g"/>`, `$g[2]`, `$g.x`,
  `<math>$g</math>`). Where content is shown (`<p>$g</p>`), a bare reference shows the wrapper's
  content again. "One component" ignores blank text, comments and a `<setup>`, and is decided at
  load.
- **Several:** reach a component by name (`$g.P`). An index or a property after the wrapper names
  nothing: an error, which says to name the component. What a bare reference gives where a value is
  read: REFERENCES-1.3. Among the items of a list, or of a tag that computes over
  one, it is one item (LISTS-2.5).
- **None:** the wrapper shows nothing, bare or by reference (VALUES-1.2).
- **Its own settings** are its own either way: `$g.hide` is the group's.

A `<conditionalContent>` or a selection that picks one stands for what it shows, a wrapper. Where
every branch holds one component, a property after it that some branch's component lacks is a
warning at load, at the reference, and a blank while that branch is shown. Where a branch holds
several components, a property after it names nothing, an error at the reference, decided at load;
so does a name some branch lacks (CHOICES-1.5).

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

**Related.** LISTS-1.3, LISTS-2.3, PLACEMENT-1.2, VALUES-1.2, CHOICES-1.8.

**Status.** Known violations: #2674 (an index or property after a wrapper of several is a
warning), #2569 (a reference whose one item goes away keeps its value in a `<text>`, a `<math>`,
an attribute or `bindValueTo`, where a `<p>` and a reload show nothing), #4710 (the JavaScript core
gives a group of one its component's `fixed`), #4711 (it reads `$g.Fixed`), #4712 (it warns at an
index through a reference in error, and at a cycle).

**Cases.**

```yaml case
name: a group of one stands for it
doenetML: <group name="g"><point>(1,2)</point></group><p>$g.x $g[2]</p>
expect: { shows: "(1, 2) 1 2" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no `x` there"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$g.x"'
            - 'after the load: unexpected error cells-not-indexable at "$g[2]"'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: 'no warning at "$cc.x"'
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$cc.x"'
            - 'after the load: unexpected error doenet-w0104 at "$cc.x"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): no warning at "$cc.x"'
            - 'after step 1 (setBoolean): unexpected error doenet-w0104 at "$cc.x"'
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
    cells:
        ref: "#3853"
        reason: "a group holding one collection has no numItems and no index, and a reference to a repeat, a collect or a conditionalContent in it is refused"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$c"'
            - 'after the load: unexpected error cells-banned at "$cc"'
            - 'after the load: unexpected error cells-unknown-prop at "$gr.numItems"'
            - 'after the load: unexpected error cells-unknown-prop at "$gc.numItems"'
            - 'after the load: unexpected error cells-unknown-prop at "$gs.numItems"'
            - 'after the load: unexpected error cells-unknown-prop at "$gw.numItems"'
            - 'after the load: unexpected error cells-not-indexable at "$gs[1]"'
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
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          shows: "[3] 7 7 8 1, 2, 3 9 ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$h[1]", code: doenet-w0188 }
              - { level: error, marks: "$h[2]", code: doenet-w0188 }
              - { level: error, marks: "$h[3]", code: doenet-w0188 }
              - { level: error, marks: "$h[4]", code: doenet-w0188 }
              - { level: error, marks: "$h[5]", code: doenet-w0188 }
              - { level: error, marks: "$h[6]", code: doenet-w0188 }
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] 7 7 8 1 9 ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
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
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no error at "$h[1]"'
            - 'after step 1 (typeMath): no error at "$h[2]"'
            - 'after step 1 (typeMath): no error at "$h[3]"'
            - 'after step 1 (typeMath): no error at "$h[4]"'
            - 'after step 1 (typeMath): no error at "$h[5]"'
            - 'after step 1 (typeMath): no error at "$h[6]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0188 at "$h[1]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0188 at "$h[2]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0188 at "$h[3]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0188 at "$h[4]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0188 at "$h[5]"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0188 at "$h[6]"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no error at "$h[1]"'
            - 'after step 2 (typeMath): no error at "$h[2]"'
            - 'after step 2 (typeMath): no error at "$h[3]"'
            - 'after step 2 (typeMath): no error at "$h[4]"'
            - 'after step 2 (typeMath): no error at "$h[5]"'
            - 'after step 2 (typeMath): no error at "$h[6]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0188 at "$h[1]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0188 at "$h[2]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0188 at "$h[3]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0188 at "$h[4]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0188 at "$h[5]"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0188 at "$h[6]"'
    cells:
        ref: "#4356"
        reason: "the reference to the group holding a sequence whose length is read from an input is an error box with no diagnostic"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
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
    <p name="q">$g.P.x</p>
expect:
    showsOf: [{ name: q, shows: "1" }]
expectedFailures:
    cells:
        ref: "#3853"
        reason: "a name and a property after a group are refused: only $name.prop is read"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error cells-path-too-deep at "$g.P.x"'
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
    cells:
        ref: "#3893"
        reason: "a <group> made from a <select> is cells-uncopyable-type"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-uncopyable-type at "<group extend=\"$a\" name=\"a1\"/>"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-uncopyable-type at "<group extend=\"$a\" name=\"a1\"/>"'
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
    cells:
        ref: "#2957, #3015"
        reason: "the warning is at the whole tag, and a group of several in a math is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList"'
            - 'after the load: unexpected warning doenet-w0108 at "<group name=\"l\" asList><number hide>1</number><number>2</'
            - 'after the load: unexpected error cells-no-default-prop at "<math>$l</math>"'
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
    cells:
        ref: "#4514"
        reason: "a property after a conditional is an unknown reference (w0104), an error box, and the math made from it a blank with a box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "$cc.x" quoting ["$cc.x"]'
            - 'after the load: no warning at "$cc.latex" quoting ["$cc.latex"]'
            - 'after the load: unexpected error doenet-w0104 at "$cc.x"'
            - 'after the load: unexpected error doenet-w0104 at "$cc.value"'
            - 'after the load: unexpected error doenet-w0104 at "$cc.latex"'
            - 'after step 1 (setBoolean): p shows'
            - 'after step 1 (setBoolean): no warning at "$cc.x" quoting ["$cc.x"]'
            - 'after step 1 (setBoolean): no warning at "$cc.latex" quoting ["$cc.latex"]'
            - 'after step 1 (setBoolean): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 1 (setBoolean): unexpected error doenet-w0104 at "$cc.value"'
            - 'after step 1 (setBoolean): unexpected error doenet-w0104 at "$cc.latex"'
            - 'after step 2 (setBoolean): p shows'
            - 'after step 2 (setBoolean): no warning at "$cc.x" quoting ["$cc.x"]'
            - 'after step 2 (setBoolean): no warning at "$cc.latex" quoting ["$cc.latex"]'
            - 'after step 2 (setBoolean): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 2 (setBoolean): unexpected error doenet-w0104 at "$cc.value"'
            - 'after step 2 (setBoolean): unexpected error doenet-w0104 at "$cc.latex"'
            - 'after step 3 (reload): p shows'
            - 'after step 3 (reload): no warning at "$cc.x" quoting ["$cc.x"]'
            - 'after step 3 (reload): no warning at "$cc.latex" quoting ["$cc.latex"]'
            - 'after step 3 (reload): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 3 (reload): unexpected error doenet-w0104 at "$cc.value"'
            - 'after step 3 (reload): unexpected error doenet-w0104 at "$cc.latex"'
            - 'after step 4 (load): p shows'
            - 'after step 4 (load): no warning at "$cc.x"'
            - 'after step 4 (load): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 5 (setBoolean): p shows'
            - 'after step 5 (setBoolean): no warning at "$cc.x"'
            - 'after step 5 (setBoolean): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 6 (setBoolean): p shows'
            - 'after step 6 (setBoolean): no warning at "$cc.x"'
            - 'after step 6 (setBoolean): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 7 (load): no warning at "$cc.x"'
            - 'after step 7 (load): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 8 (setBoolean): m shows'
            - 'after step 8 (setBoolean): p shows'
            - 'after step 8 (setBoolean): no warning at "$cc.x"'
            - 'after step 8 (setBoolean): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 9 (setBoolean): no warning at "$cc.x"'
            - 'after step 9 (setBoolean): unexpected error doenet-w0104 at "$cc.x"'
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
    cells:
        ref: "#4514"
        reason: "a property after a conditional or a one-pick select is an unknown reference (w0104), an error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error doenet-w0104 at "$cc.value"'
            - 'after the load: unexpected error doenet-w0104 at "$cc.x"'
            - 'after the load: unexpected error doenet-w0104 at "$s.x"'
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
expectedFailures:
    cells:
        ref: "#4514"
        reason: "a property after a one-pick select is an unknown reference (w0104), an error"
        fails:
            - 'after the load (variant 1): no warning at "$s.x"'
            - 'after the load (variant 1): unexpected error doenet-w0104 at "$s.x"'
            - 'after the load (variant 2): no warning at "$s.x"'
            - 'after the load (variant 2): unexpected error doenet-w0104 at "$s.x"'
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
    cells:
        ref: "#4514, #4584"
        reason: "a property after the conditional is an unknown reference that says nothing of a name, and an index after it is refused (cells-not-indexable)"
        fails:
            - 'after step 1 (load): no error at "$cc.x" quoting ["$cc.x","$cc.P.x","<else>"]'
            - 'after step 1 (load): no error at "$cc[2]" quoting ["$cc[2]","<else>"]'
            - 'after step 1 (load): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 1 (load): unexpected error cells-not-indexable at "$cc[2]"'
            - 'after step 2 (setBoolean): no error at "$cc.x" quoting ["$cc.x","$cc.P.x","<else>"]'
            - 'after step 2 (setBoolean): no error at "$cc[2]" quoting ["$cc[2]","<else>"]'
            - 'after step 2 (setBoolean): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 2 (setBoolean): unexpected error cells-not-indexable at "$cc[2]"'
            - 'after step 3 (reload): no error at "$cc.x" quoting ["$cc.x","$cc.P.x","<else>"]'
            - 'after step 3 (reload): no error at "$cc[2]" quoting ["$cc[2]","<else>"]'
            - 'after step 3 (reload): unexpected error doenet-w0104 at "$cc.x"'
            - 'after step 3 (reload): unexpected error cells-not-indexable at "$cc[2]"'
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
    cells:
        ref: "#4514, #3894"
        reason: "a property after an index into the picks is an unknown reference to $s.x, and an index after a pick is refused (cells-banned)"
        fails:
            - 'after the load: no error at "$s[1][2]" quoting ["$s[1][2]","$s[1].P[2]","options 2 and 3"]'
            - 'after the load: no error at "$s[1].x" quoting ["$s[1].x","$s[1].P.x","options 2 and 3"]'
            - 'after the load: unexpected error cells-banned at "$s[1][2]"'
            - 'after the load: unexpected error doenet-w0104 at "$s[1].x"'
            - 'after step 1 (load): p shows'
            - 'after step 1 (load): no error at "$s[1].x" quoting ["$s[1].x","$s[1].P.x","options 1 and 2"]'
            - 'after step 1 (load): unexpected error doenet-w0104 at "$s[1].x"'
            - 'after step 1 (load): unexpected error doenet-w0104 at "$t[1].x"'
            - 'after step 2 (reload): p shows'
            - 'after step 2 (reload): no error at "$s[1].x" quoting ["$s[1].x","$s[1].P.x","options 1 and 2"]'
            - 'after step 2 (reload): unexpected error doenet-w0104 at "$s[1].x"'
            - 'after step 2 (reload): unexpected error doenet-w0104 at "$t[1].x"'
```

```yaml case
name: "a property after a group of several is an error that says which child to name, or to write a reference as a tag with a name; a group of one passes it, and the group's own settings are its own, through a reload"
doenetML: |
    <group name="g"><point name="A">(1,2)</point><point>(3,4)</point></group>
    <group name="h"><point>(5,6)</point></group>
    <group name="k">Point: <point>(7,8)</point></group>
    <p name="p">[$g.x] [$k.x]</p><p name="p2">[$g.hide] [$g.A.x]</p><p name="p3">[$g.rendered] [$h.x]</p>
expect:
    showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }, { name: p2, shows: "[false] [1]" }, { name: p3, shows: "[true] [5]" }]
    diagnostics:
        - { level: error, marks: $g.x, quotes: [$g.x, $g.A.x, "<group>", "2 components"] }
        - { level: error, marks: $k.x, quotes: [$k.x, $k.P.x, "<group>", "2 components"] }
steps:
    - do: reload
      expect:
          showsOf: [{ name: p, shows: "[⟦⟧] [⟦⟧]" }, { name: p2, shows: "[false] [1]" }, { name: p3, shows: "[true] [5]" }]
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
    cells:
        ref: "#4714, #4715, #4514"
        reason: "the errors don't say what to write, a group's rendered is unknown, and a property after a group of one is unknown"
        fails:
            - 'after the load: p3 shows'
            - 'after the load: no error at "$g.x" quoting ["$g.x","$g.A.x","<group>","2 components"]'
            - 'after the load: no error at "$k.x" quoting ["$k.x","$k.P.x","<group>","2 components"]'
            - 'after the load: unexpected error cells-unknown-prop at "$g.x"'
            - 'after the load: unexpected error cells-unknown-prop at "$k.x"'
            - 'after the load: unexpected error cells-unknown-prop at "$g.rendered"'
            - 'after the load: unexpected error cells-unknown-prop at "$h.x"'
            - 'after step 1 (reload): p3 shows'
            - 'after step 1 (reload): no error at "$g.x" quoting ["$g.x","$g.A.x"]'
            - 'after step 1 (reload): no error at "$k.x" quoting ["$k.x","$k.P.x"]'
            - 'after step 1 (reload): unexpected error cells-unknown-prop at "$g.x"'
            - 'after step 1 (reload): unexpected error cells-unknown-prop at "$k.x"'
            - 'after step 1 (reload): unexpected error cells-unknown-prop at "$g.rendered"'
            - 'after step 1 (reload): unexpected error cells-unknown-prop at "$h.x"'
            - 'after step 2 (load): no error at "$g.x" quoting ["$g.x","$g.A.x","<group>","2 components"]'
            - 'after step 2 (load): unexpected error cells-unknown-prop at "$g.x"'
            - 'after step 3 (reload): no error at "$g.x" quoting ["$g.x","$g.A.x"]'
            - 'after step 3 (reload): unexpected error cells-unknown-prop at "$g.x"'
            - 'after step 4 (load): no error at "$g.x" quoting ["$g.x","<point extend=\"$Q\" name=\"P\"/>","$g.P.x","<group>","2 components"]'
            - 'after step 4 (load): no error at "$g3.x" quoting ["$g3.x","$g3.P.x","<group>","2 components"]'
            - 'after step 4 (load): unexpected error cells-unknown-prop at "$g.x"'
            - 'after step 4 (load): unexpected error cells-unknown-prop at "$g3.x"'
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
    cells:
        ref: "#4514, #3811"
        reason: "a property after an index into a repeat is an unknown reference to $r.x, its hide too, and a group made from an iteration is refused"
        fails:
            - 'after the load: p2 shows'
            - 'after the load: no error at "$r[1].x" quoting ["$r[1].x","$r[1].P.x","<repeat>","2 components"]'
            - 'after the load: unexpected error doenet-w0104 at "$r[1].x"'
            - 'after the load: unexpected error doenet-w0104 at "$r[1].hide"'
            - 'after the load: unexpected error doenet-w0104 at "$r1[1].x"'
            - 'after step 1 (load): unexpected error cells-uncopyable-type at "<group name=\"e\" extend=\"$r[1]\"/>"'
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
    cells:
        ref: "#4714, #4713, #4584, #3811"
        reason: "the errors don't quote the reference or say what to write, an index after an iteration selects a child, one after a conditional is refused, and a group made from an iteration is refused"
        fails:
            - 'after the load: no error at "$g[2]" quoting ["$g[2]","$g.x","<group>","2 components"]'
            - 'after the load: unexpected error cells-not-indexable at "$g[2]"'
            - 'after step 1 (load): no error at "$g[2]" quoting ["$g[2]","$g.m","<group>","2 components"]'
            - 'after step 1 (load): unexpected error cells-not-indexable at "$g[2]"'
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): no error at "$r[2][2]" quoting ["$r[2][2]","$r[2].x","<repeatForSequence>","2 components"]'
            - 'after step 3 (load): p shows'
            - 'after step 3 (load): no error at "$r[1][2]" quoting ["$r[1][2]","$r[1].w","<repeat>","2 components"]'
            - 'after step 4 (load): no error at "$s[2]" quoting ["$s[2]"]'
            - 'after step 4 (load): unexpected error cells-unsupported at "$s[2]"'
            - 'after step 5 (load): no error at "$cc[2]" quoting ["$cc[2]"]'
            - 'after step 5 (load): unexpected error cells-not-indexable at "$cc[2]"'
            - 'after step 6 (load): no error at "$s[1]" quoting ["$s[1]","option 1"]'
            - 'after step 6 (load): no error at "$s[2]" quoting ["$s[2]","option 1"]'
            - 'after step 6 (load): no error at "$s[3]" quoting ["$s[3]","option 1"]'
            - 'after step 6 (load): unexpected error cells-unsupported at "$s[1]"'
            - 'after step 6 (load): unexpected error cells-unsupported at "$s[2]"'
            - 'after step 6 (load): unexpected error cells-unsupported at "$s[3]"'
            - 'after step 7 (load): no error at "$g[1]" quoting ["$g[1]","$g.x","<group>","2 components"]'
            - 'after step 7 (load): no error at "$g[2]" quoting ["$g[2]","$g.m","<group>","2 components"]'
            - 'after step 7 (load): no error at "$g[3]" quoting ["$g[3]","<group>","2 components"]'
            - 'after step 7 (load): unexpected error cells-not-indexable at "$g[1]"'
            - 'after step 7 (load): unexpected error cells-not-indexable at "$g[2]"'
            - 'after step 7 (load): unexpected error cells-not-indexable at "$g[3]"'
            - 'after step 8 (load): no error at "$g[1]" quoting ["$g[1]","$g.a","<group>","2 components"]'
            - 'after step 8 (load): unexpected error cells-not-indexable at "$g[1]"'
            - 'after step 9 (load): no error at "$g[1]" quoting ["$g[1]","2 components"]'
            - 'after step 9 (load): no error at "$h[1]" quoting ["$h[1]","3 components"]'
            - 'after step 9 (load): unexpected error cells-not-indexable at "$g[1]"'
            - 'after step 9 (load): unexpected error cells-not-indexable at "$h[1]"'
            - 'after step 10 (load): unexpected error cells-uncopyable-type at "<group name=\"g\" extend=\"$r[1]\"><text>more</text></group>"'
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
        ref: "#3811, #4716, #4714"
        reason: "a group made from an iteration and a collect of groups are refused, and the errors don't say what to write"
        fails:
            - 'after step 2 (load): unexpected error cells-uncopyable-type at "<group name=\"gi\" extend=\"$r[1]\"/>"'
            - 'after step 3 (load): unexpected error cells-bad-collect-type at "<collect name=\"c\" componentType=\"group\" from=\"$sec\"/>"'
            - 'after step 7 (load): no error at "$r[1][3]" quoting ["$r[1][3]","2 components"]'
            - 'after step 7 (load): no error at "$r2[1][3]" quoting ["$r2[1][3]","2 components"]'
            - 'after step 7 (load): no error at "$r[1][3].v" quoting ["$r[1][3]","2 components"]'
            - 'after step 7 (load): unexpected error cells-not-indexable at "$r[1][3]"'
            - 'after step 7 (load): unexpected error cells-not-indexable at "$r2[1][3]"'
            - 'after step 7 (load): unexpected error cells-not-indexable at "$r[1][3].v"'
            - 'after step 8 (load): no error at "$g[3]" quoting ["$g[3]","2 components"]'
            - 'after step 8 (load): no error at "$g[3].v" quoting ["$g[3]","2 components"]'
            - 'after step 8 (load): unexpected error cells-uncopyable-type at "<group name=\"g\" extend=\"$r[1]\" />"'
            - 'after step 8 (load): unexpected error cells-not-indexable at "$g[3]"'
            - 'after step 8 (load): unexpected error cells-not-indexable at "$g[3].v"'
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
        ref: "#4584, #3853, #3015, #4716, #4546, #4714"
        reason: "an index after a group of one, or through one holding a reference, is refused (cells-not-indexable), a bare $cc, $s or $x is refused, a collect of groups is refused, an index into a sort's math is a silent blank, and the error after a group of several doesn't say how many it holds"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-not-indexable at "$g1[1]"'
            - 'after the load: unexpected error cells-not-indexable at "$g1[3]"'
            - 'after the load: unexpected error cells-not-indexable at "$g2[1]"'
            - 'after the load: unexpected error cells-not-indexable at "$g2[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$g2[3]"'
            - 'after the load: unexpected error cells-not-indexable at "$g2[$i]"'
            - 'after the load: unexpected error cells-not-indexable at "$g3[1]"'
            - 'after the load: unexpected error cells-not-indexable at "$g3[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$g4[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$g5[2][1]"'
            - 'after the load: unexpected error cells-not-indexable at "$g6[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$g7[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$g8[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$g9[2]"'
            - 'after the load: unexpected error cells-not-indexable at "$g1[$i]"'
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): unexpected error cells-banned at "$cc"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h1[1]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h1[2]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h2[1]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h2[3]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h3[2]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h4[2]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h5[1]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h5[2]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h6[1]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h6[2]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$h7[2]"'
            - 'after step 4 (load): p shows'
            - 'after step 4 (load): unexpected error cells-bad-collect-type at "<collect name=\"c\" from=\"$a\" componentType=\"group\"/>"'
            - 'after step 4 (load): unexpected error cells-not-indexable at "$g2[2]"'
            - 'after step 4 (load): unexpected error cells-not-indexable at "$g3[1]"'
            - 'after step 4 (load): unexpected error cells-not-indexable at "$c[1][2]"'
            - 'after step 4 (load): unexpected error cells-not-indexable at "$c[2][1]"'
            - 'after step 5 (load): p shows'
            - 'after step 5 (load): unexpected error cells-banned at "$cc"'
            - 'after step 5 (load): unexpected error cells-not-indexable at "$g[1]"'
            - 'after step 5 (load): unexpected error cells-not-indexable at "$g[2]"'
            - 'after step 5 (load): unexpected error cells-uncopyable-type at "$s[2]"'
            - 'after step 5 (load): unexpected error cells-not-indexable at "$h[2]"'
            - 'after step 5 (load): unexpected error cells-not-indexable at "$h[2][1]"'
            - 'after step 6 (load): no error at "$g[1]" quoting ["$g[1]","4 components"]'
            - 'after step 6 (load): no error at "$h[1]" quoting ["$h[1]","4 components"]'
            - 'after step 6 (load): unexpected error cells-banned at "$s"'
            - 'after step 6 (load): unexpected error cells-not-indexable at "$g[1]"'
            - 'after step 6 (load): unexpected error cells-not-indexable at "$h[1]"'
            - 'after step 8 (load): q shows'
            - 'after step 8 (load): no error at "$sh[1][2]"'
            - 'after step 9 (load): p shows'
            - 'after step 9 (load): unexpected error cells-not-indexable at "$g[2]"'
            - 'after step 9 (load): unexpected error cells-not-indexable at "$h[2]"'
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
    cells:
        ref: "#4584, #3853, #3894, #4546, #4713, #4728"
        reason: "an index after an iteration or a group holding a list, a conditional, or a one-pick select is refused or a silent blank, one after a pick of several is refused, and a setup in an iteration or an option is read as a child"
        fails:
            - 'after step 1 (load): p shows'
            - 'after step 1 (load): unexpected error cells-not-indexable at "$s[1][1]"'
            - 'after step 1 (load): unexpected error cells-not-indexable at "$s[1][2]"'
            - 'after step 1 (load): unexpected error cells-not-indexable at "$t[1][1]"'
            - 'after step 1 (load): unexpected error cells-not-indexable at "$t[1][2]"'
            - 'after step 2 (load): p shows'
            - 'after step 2 (load): unexpected error cells-banned at "<number>$s[1][1]+$s[2][1]</number>"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$r[2][2]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$cc[2]"'
            - 'after step 2 (load): unexpected error cells-not-indexable at "$cc2[1]"'
            - 'after step 3 (load): p shows'
            - 'after step 4 (load): p shows'
            - 'after step 4 (load): unexpected error cells-not-indexable at "$x[2][1]"'
            - 'after step 4 (load): unexpected error cells-banned at "$s[2][2]"'
            - 'after step 4 (load): unexpected error cells-not-indexable at "$y[2][1]"'
            - 'after step 5 (typeMath): p shows'
            - 'after step 5 (typeMath): q shows'
            - 'after step 5 (typeMath): unexpected error cells-not-indexable at "$x[2][1]"'
            - 'after step 5 (typeMath): unexpected error cells-banned at "$s[2][2]"'
            - 'after step 5 (typeMath): unexpected error cells-not-indexable at "$y[2][1]"'
            - 'after step 6 (load): unexpected error cells-not-indexable at "$g[2]"'
            - 'after step 7 (typeMath): p shows'
            - 'after step 7 (typeMath): unexpected error cells-not-indexable at "$g[2]"'
            - 'after step 8 (load): m shows'
            - 'after step 8 (load): unexpected error cells-ambiguous-iteration at "<math name=\"m\" extend=\"$r[1]\"/>"'
            - 'after step 9 (load): q shows'
            - 'after step 9 (load): p shows'
            - 'after step 9 (load): no error at "$s[1].n"'
            - 'after step 9 (load): no error at "$r[1][2].n"'
            - 'after step 9 (load): unexpected error cells-unsupported at "$s[2]"'
            - 'after step 9 (load): unexpected error cells-uncopyable-type at "$r[1][2]"'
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
    cells:
        ref: "#4584"
        reason: "an index after a group of one is refused (cells-not-indexable), an error box"
        fails:
            - 'after step 3 (load): p shows'
            - 'after step 3 (load): unexpected error cells-not-indexable at "$g[1]"'
            - 'after step 4 (load): p shows'
            - 'after step 4 (load): unexpected error cells-not-indexable at "$g[1]"'
            - 'after step 6 (load): p shows'
            - 'after step 6 (load): unexpected error cells-not-indexable at "$a[1]"'
            - 'after step 8 (load): p shows'
            - 'after step 8 (load): unexpected error cells-not-indexable at "$g[1]"'
```
### LISTS-2.5: a list, `<sort>` and `<shuffle>` take items of one type, decided at load

**Rule.** The items of a `<list>`, a `<sort>` and a `<shuffle>` (and of every tag that computes
over a list: `<sortIndices>`, `<count>`, `<indexOf>`, `<searchSorted>`, `<tally>`, `<sum>`,
`<mean>`, `<min>`, `<max>` and the rest; and a repeat's `for`, REPEATS-2.1) are found the same way:

- a list or collection among them is its items, so several lists sort together;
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
  input, `$mi`) has its value's type. **Integer, number and math are one type**, the widest
  present (a math, if any item is one); so they are wherever one type is asked for: a list, a
  `<sort>`, a repeat's `for`, the branches of a choice (CHOICES-1.5), an `<updateValue>`'s target;
- **an object** (`<point>`, `<line>`, `<circle>`, `<function>`, `<interval>`, `<matrix>`,
  `<angle>`, `<atom>`, `<answer>`, …) has its tag, taking the tags built on it (a `<triangle>` is
  a `<polygon>`). Items of one tag are of that tag, and items of a tag and of tags built on it are
  of that tag: two `<rectangle>`s are a list of rectangles, and a `<rectangle>` beside a
  `<polygon>` a list of polygons, whose entries have only a polygon's properties (LISTS-2.8).
  Items of tags that differ but are all built on one common tag are of the nearest such tag: a
  `<rectangle>` beside a `<triangle>` is a list of polygons, so `numVertices` is read from an
  entry and `width` is an error at load. Objects whose tags have no common tag an author can
  write, such as a `<point>` and a `<line>`, are two types, an error at the list;
- **content** (`<p>`, `<div>`, sections, `<feedback>`, `<graph>`, `<image>`, `<table>`, `<m>`,
  `<label>`, and a wrapper of several) is one type.

Text beside components is read as their type. Values compare pair by pair, for ordering and
equality alike: two that have a numerical value by value (a number and a math alike: `0.5` equals
`1/2`); when only one has, it comes first; when neither has, by their text as shown. A math
whose value isn't a real number, such as `i`, has no numerical value. Ties keep
their written order. A blank equals nothing, and a value holding a blank goes after every other
value, in the order written; `<argMin>`, `<argMax>` and `<searchSorted>` skip blanks, though the
position still counts them. Points and vectors sort as they are. Objects and content have nothing to compare, so a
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
`e0077`'s suggested `<collect>` names one tag), #4190 (the JavaScript core reads a wrapper of several, and an iteration
of several, as its components in `<count>`, `<indexOf>`, `<searchSorted>`, `<tally>`, `<sum>` and
the other operators that compute over a list), #2581 (a `<math>` whose content doesn't parse is a
blank with no diagnostic), #2857 (the JavaScript core: an input written as an item shows its error
box in the item's place, not `＿` with the box after the list), #3312 (a list of groups of several
shows no commas between its items), #4391 (the JavaScript core: a `type` written on a `<sort>`,
`<shuffle>`, `<sortIndices>`, `<indexOf>`, `<tally>` or `<argMin>` doesn't convert an item of
another type), #4392 (the cells core: a `type` written on a `<sort>` or `<shuffle>` doesn't convert
an item of another type, and a `<median>` misplaces a `<text>` among its numbers), #4234 (the cells
core: a boolean among a `<sum>`'s items gives `NaN`), #4395 (the cells core: a point among the
items of a `<sum>`, `<mean>`, `<min>` or `<max>` is an arity error), #4396 and #4397 (the cells
core, and the JavaScript core in an `<indexOf>`, `<searchSorted>`, `<argMin>` or `<argMax>`: items
of two types with no `type` written are no error), #4617 and #4618 (two lists of different
types reading each other's entries: the JavaScript core reports only the first, the cells core
neither), #4619 (the JavaScript core: a list holding an item in error, beside a text, is no type
mix), #4719 (both cores read an entry's property from the tag written, not the list's type: a
rectangle's `width` beside a `<polygon>` or a `<triangle>`), #4717 (the cells core refuses a
`<sort>` of a referenced list of objects).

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
expectedFailures:
    cells:
        ref: "#4352"
        reason: "the i, as components or in a list referenced, is passed over: 2, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<searchSorted target=\"4\"><math>1</math><math>i</math><math>9</math></searchSorted>"'
            - 'after the load: no warning at "<searchSorted target=\"4\">$b</searchSorted>"'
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
expectedFailures:
    cells:
        ref: "#3045"
        reason: "the message names the types, `number, text`, not the tags written"
        fails:
            - 'after the load: no error at "<sort><number>3</number><text>a</text></sort>"'
            - 'after the load: unexpected error doenet-e0076 at "<sort><number>3</number><text>a</text></sort>"'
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
    cells:
        ref: "#4392"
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
    cells:
        ref: "#4392"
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
    cells:
        ref: "#4396"
        reason: "no error at any of them: the text is read as a number"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<sortIndices><number>3</number> <text>1</text> <number>2</number></sortIndices>"'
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
name: a boolean among a sum's items is a blank, with a warning at it, as in a list of maths
doenetML: <setup><boolean name="b">true</boolean></setup><p><sum>1 $b</sum> | <sum><number>1</number> <boolean>true</boolean></sum></p>
expect:
    shows: "1 + ＿ | 1 + ＿"
    diagnostics:
        - { level: warning, marks: $b, code: doenet-w0203 }
        - { level: warning, marks: <boolean>true</boolean>, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4234"
        reason: "NaN, and the warning for the written boolean marks the sum"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<boolean>true</boolean>"'
            - 'after the load: unexpected warning doenet-w0203 at "<sum><number>1</number> <boolean>true</boolean></sum>"'
```

```yaml case
name: a point among the items of a sum, a mean and a max is a tuple, as in a list of maths
doenetML: <p><sum>1 <point>(1,2)</point></sum> | <mean>1 <point>(1,2)</point></mean> | <max>1 <point>(1,2)</point></max></p>
expect:
    shows: "1 + ( 1, 2 ) | \\frac{1 + ( 1, 2 )}{2} | \\operatorname{max}( 1, ( 1, 2 ) )"
    diagnostics: []
expectedFailures:
    cells:
        ref: "#4395"
        reason: "cells-arity-mismatch at each tag: error boxes"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<sum>1 <point>(1,2)</point></sum>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<mean>1 <point>(1,2)</point></mean>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<max>1 <point>(1,2)</point></max>"'
```

```yaml case
name: a median reads a text among its numbers as a number
doenetML: <p><median><number>1</number> <text>2</text> <number>9</number></median></p>
expect:
    shows: "2"
    diagnostics: []
expectedFailures:
    cells:
        ref: "#4392"
        reason: "the text is misplaced: 8"
        fails:
            - "after the load: shows"
```

```yaml case
# Pinning: no statement decides what a summaryStatistics does with an item that has no numerical
# value; both cores leave it out of its statistics, with no diagnostic (`absent`).
name: a summaryStatistics reads a text among its numbers as a number, and leaves out one that reads as none
doenetML: <setup><summaryStatistics name="n">72 91 65 <text>88</text></summaryStatistics><summaryStatistics name="a">72 91 65 <text>absent</text></summaryStatistics></setup><p>$n.count $n.sum | $a.count $a.sum</p>
expect:
    shows: "4 316 | 3 228"
    diagnostics: []
```

```yaml case
# Pinning: no statement decides what an item with no numerical value becomes; both cores keep `abc`
# in the expression of a sum, a mean, a min, a max and a cumulativeSum, as the math `a b c`, and a
# summaryStatistics leaves it out of its statistics.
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a group of several can't be an item"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-no-default-prop at "<shuffle><group><math>1</math><math>2</'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-no-default-prop at "<shuffle><group><math>1</math><math>2</'
            - "after the load (variant 3): shows"
            - 'after the load (variant 3): unexpected error cells-no-default-prop at "<shuffle><group><math>1</math><math>2</'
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
        ref: "#4176"
        reason: "a group of several, a repeat and a reference to a group, among a shuffle's items, are each an error at the shuffle (cells-no-default-prop)"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-no-default-prop at "<shuffle name=\"sh\">'
            - 'after the load: unexpected error cells-no-default-prop at "<shuffle name=\"r\">'
            - 'after the load: unexpected error cells-no-default-prop at "<shuffle name=\"sh2\">'
            - 'after step 1 (load): shows'
            - 'after step 1 (load): unexpected error cells-no-default-prop at "<shuffle name=\"sh\">'
            - 'after step 1 (load): unexpected error cells-no-default-prop at "<shuffle name=\"r\">'
            - 'after step 1 (load): unexpected error cells-no-default-prop at "<shuffle name=\"sh2\">'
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
    cells:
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
expectedFailures:
    cells:
        ref: "#3045"
        reason: "the error at a sort of groups by reference doesn't name the `<group>`: 'g' has no default prop"
        fails:
            - 'after the load: no error at "<sort name=\"t\">$g $h</sort>" quoting'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"t\">$g $h</sort>"'
            - 'after the load: no error at "<sort>$w</sort>" quoting'
            - 'after the load: unexpected error cells-no-default-prop at "<sort>$w</sort>"'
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
expectedFailures:
    cells:
        ref: "#4698"
        reason: "the items are not sorted"
        fails:
            - "after the load: shows"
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
    cells:
        ref: "#3163"
        reason: "the input is shown, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<mathInput/>"'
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
expectedFailures:
    cells:
        ref: "#3855"
        reason: "a list holding a sort's sugar and a text shows the sort's own tag as text, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<list>$so <text>hi</text></list>"'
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
expectedFailures:
    cells:
        ref: "#3855"
        reason: "a list holding a shuffle's texts and a math takes the math, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<list>$sh <math>1</math></list>"'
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
expectedFailures:
    cells:
        ref: "#3856"
        reason: "an index into a select of a number and a math is refused (cells-unsupported)"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-unsupported at "<list>$sel[1] $sel[2]</list>"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-unsupported at "<list>$sel[1] $sel[2]</list>"'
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
    cells:
        ref: "#3875"
        reason: "the index is refused at the list (cells-unsupported), not at the reference, and the list shows no item"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): no error at "$sel[1]"'
            - 'after the load (variant 1): unexpected error cells-unsupported at "<list>$sel[1]</list>"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): no error at "$sel[1]"'
            - 'after the load (variant 2): unexpected error cells-unsupported at "<list>$sel[1]</list>"'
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
expectedFailures:
    cells:
        ref: "#3857"
        reason: "a sorted entry loses its source's displayDigits: 1.23"
        fails:
            - "after the load: shows"
```

```yaml case
name: i has no real value, so it goes after the numbers, and equal values keep the order written, in each tag that orders, through a reload
doenetML: |
    <p><sort>3 i 2 1</sort> | <sortIndices>3 i 2 1</sortIndices> | <argMax>1 i 3</argMax> | <indexOf target="i">1 i 3</indexOf> | <searchSorted target="2">1 3 i</searchSorted></p>
    <p><sortIndices>2 4/2 x 2</sortIndices> | <sort>2 4/2 x 2</sort> | <argMin>4/2 2 x</argMin> | <argMax>x 4/2 2</argMax></p>
expect: { shows: "1, 2, 3, i | 4, 3, 1, 2 | 2 | 2 | 2 1, 2, 4, 3 | 2, \\frac{4}{2}, 2, x | 1 | 1" }
steps:
    - { do: reload, expect: { shows: "1, 2, 3, i | 4, 3, 1, 2 | 2 | 2 | 2 1, 2, 4, 3 | 2, \\frac{4}{2}, 2, x | 1 | 1" } }
expectedFailures:
    cells:
        ref: "#4535"
        reason: "an argMin of equal values gives the second, 2"
        fails:
            - "after the load: shows"
            - "after step 1 (reload): shows"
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
expectedFailures:
    cells:
        ref: "#4180, #4535"
        reason: "a piece written as a fraction in an indexOf is refused, 0.5 doesn't equal 1/2, and a tally gives no info for an unmatched item"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<tally type=\"text\" categories=\"1 x\">1 x '
            - 'after the load: unexpected error cells-unsupported at "<indexOf target=\"0.5\">1/2 3</indexOf>": '
            - "after step 1 (reload): shows"
            - 'after step 1 (reload): no info at "<tally type=\"text\" categories=\"1 x\">1 x '
            - 'after step 1 (reload): unexpected error cells-unsupported at "<indexOf target=\"0.5\">1/2 3</indexOf>": '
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
        ref: "#4180, #1965, #4535, #4624"
        reason: "a blank equals a blank in an indexOf and isn't put after every other value in a sort or sortIndices; a tally counts a blank and gives no info for an unmatched item; a blank target is placed; a target of a value and a blank is refused"
        fails:
            - 'after the load: pi shows'
            - 'after the load: pt shows'
            - 'after the load: ps1 shows'
            - 'after the load: po1 shows'
            - 'after the load: po2 shows'
            - 'after the load: no info at "<tally categories=\"$e\">x $e</tally>"'
            - 'after the load: no info at "<tally categories=\"x $e\">x $e x</tally>"'
            - 'after the load: no info at "<tally categories=\"$e $e\">$e</tally>"'
            - 'after the load: unexpected error cells-unsupported at "<indexOf target=\"y $e\">$e y</indexOf>"'
            - 'after step 1 (reload): pi shows'
            - 'after step 1 (reload): pt shows'
            - 'after step 1 (reload): ps1 shows'
            - 'after step 1 (reload): po1 shows'
            - 'after step 1 (reload): po2 shows'
            - 'after step 1 (reload): no info at "<tally categories=\"$e\">x $e</tally>"'
            - 'after step 1 (reload): no info at "<tally categories=\"x $e\">x $e x</tally>"'
            - 'after step 1 (reload): no info at "<tally categories=\"$e $e\">$e</tally>"'
            - 'after step 1 (reload): unexpected error cells-unsupported at "<indexOf target=\"y $e\">$e y</indexOf>"'
```

```yaml case
principle: [VALUES-2.3, tally.counts]
name: a number with no value is NaN, which has no numerical value, so it compares by its text, equal to another NaN; a number made from a blank is a blank, through a reload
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
        - { name: pi, shows: "1 2" }
        - { name: pb, shows: "0" }
        - { name: pa, shows: "3 2" }
        - { name: ps, shows: "2" }
        - { name: pt, shows: "2" }
    diagnostics:
        - { level: info, marks: '<tally categories="$n">$n $n 1</tally>', code: doenet-i0050 }
steps:
    - do: reload
      expect:
          showsOf:
              - { name: po, shows: "1, NaN, x | 1, NaN, x, ＿ | 3, 2, 1" }
              - { name: pm, shows: "1, 2, NaN, ＿" }
              - { name: pi, shows: "1 2" }
              - { name: pb, shows: "0" }
              - { name: pa, shows: "3 2" }
              - { name: ps, shows: "2" }
              - { name: pt, shows: "2" }
          diagnostics:
              - { level: info, marks: '<tally categories="$n">$n $n 1</tally>', code: doenet-i0050 }
expectedFailures:
    js:
        ref: "#4540, #3210, #4341"
        reason: "a number with no value is compared as a blank: after x, equal to nothing, not counted; a number made from a blank is NaN"
        fails:
            - 'after the load: po shows'
            - 'after the load: pm shows'
            - 'after the load: pi shows'
            - 'after the load: pa shows'
            - 'after the load: ps shows'
            - 'after the load: pt shows'
            - 'after the load: unexpected warning doenet-w0164 at "<searchSorted target=\"2\">1 $n x</searchSorted>"'
            - 'after step 1 (reload): po shows'
            - 'after step 1 (reload): pm shows'
            - 'after step 1 (reload): pi shows'
            - 'after step 1 (reload): pa shows'
            - 'after step 1 (reload): ps shows'
            - 'after step 1 (reload): pt shows'
            - 'after step 1 (reload): unexpected warning doenet-w0164 at "<searchSorted target=\"2\">1 $n x</searchSorted>"'
    cells:
        ref: "#4342, #4624"
        reason: "a blank goes before NaN, a blank equals itself and NaN in 1 NaN isn't found; the numbers with no value are left out of the tally, 0, with no info"
        fails:
            - 'after the load: pm shows'
            - 'after the load: pi shows'
            - 'after the load: pb shows'
            - 'after the load: pt shows'
            - 'after the load: no info at "<tally categories=\"$n\">$n $n 1</tally>"'
            - 'after step 1 (reload): pm shows'
            - 'after step 1 (reload): pi shows'
            - 'after step 1 (reload): pb shows'
            - 'after step 1 (reload): pt shows'
            - 'after step 1 (reload): no info at "<tally categories=\"$n\">$n $n 1</tally>"'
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
expectedFailures:
    cells:
        ref: "#2997"
        reason: "a slider's type is an unsupported attribute, so the shuffle has a number beside a text"
        fails:
            - "after the load: p3 shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<slider name=\"st\"'
            - 'after the load: unexpected error doenet-e0076 at "<shuffle>$st<text>x</text></shuffle>"'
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
expectedFailures:
    cells:
        ref: "#2997"
        reason: "a slider's type is refused, so the text slider is a slider of numbers"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-unsupported-attribute at "<slider name=\"st\" type=\"text\"><text>a</text><text>b</text></slider>"'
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
        ref: "#4575, #4583"
        reason: "an input written in a list is shown with no error, or makes the list a type mix (e0076 at the list); the error in a `<list type=\"text\">` names it `<textList>`"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: p7 shows'
            - 'after the load: p8 shows'
            - 'after the load: no error at "<slider/>" quoting ["<slider>","<list>"]'
            - 'after the load: no error at "<choiceInput><choice>red</choice></choiceInput>" quoting ["<choiceInput>","<list>"]'
            - 'after the load: no error at "<mathInput prefill=\"x\"/>" quoting ["<mathInput>","<list>"]'
            - 'after the load: no error at "<textInput/>" quoting ["<textInput>","<list>"]'
            - 'after the load: no error at "<booleanInput/>" quoting ["<booleanInput>","<list>"]'
            - 'after the load: no error at "<matrixInput/>" quoting ["<matrixInput>","<list>"]'
            - 'after the load: no error at "<slider name=\"s2\" extend=\"$s\"/>" quoting ["<slider>","<list>"]'
            - 'after the load: unexpected error doenet-e0076 at "<list><slider/> <text>q</text></list>"'
            - 'after the load: unexpected error doenet-e0100 at "<textInput/>"'
            - 'after the load: unexpected error doenet-e0076 at "<list><booleanInput/> <matrixInput/></list>"'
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
expectedFailures:
    cells:
        ref: "#4396"
        reason: "an empty list of texts beside a number in a tally is no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<tally><list type=\"text\"/><number>3</number></tally>"'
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
    cells:
        ref: "#4579"
        reason: "the core stops: memory access out of bounds"
        fails:
            - 'does not load: RuntimeError: unreachable: The cells core stopped: memory access '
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
        - { name: e, shows: "false false false" }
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
        - { level: warning, marks: $k1, code: doenet-w0203 }
        - { level: warning, marks: $k2, code: doenet-w0203 }
        - { level: warning, marks: $k3, code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#4619, #2857"
        reason: "a list or a math holding an item in error is no type mix beside a text and gives no warning compared with true; a repeat over the list reads one blank"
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
            - 'after the load: no error at "<list>$k1 <text>a</text></list>"'
            - 'after the load: no error at "<list>$k2 <text>a</text></list>"'
            - 'after the load: no error at "<list>$k3 <text>a</text></list>"'
            - 'after the load: no error at "<sort>$k1 <text>a</text></sort>"'
            - 'after the load: no error at "<sort>$k2 <text>a</text></sort>"'
            - 'after the load: no error at "<sort>$k3 <text>a</text></sort>"'
            - 'after the load: no error at "<tally>$k1 <text>a</text></tally>"'
            - 'after the load: no error at "<tally>$k2 <text>a</text></tally>"'
            - 'after the load: no error at "<tally>$k3 <text>a</text></tally>"'
            - 'after the load: no warning at "$k1"'
            - 'after the load: no warning at "$k2"'
            - 'after the load: no warning at "$k3"'
    cells:
        ref: "#3826, #3539"
        reason: "type on a repeat is refused, and a list or a math compared with true gives no warning"
        fails:
            - 'after the load: d1 shows'
            - 'after the load: d2 shows'
            - 'after the load: d3 shows'
            - 'after the load: no warning at "$k1"'
            - 'after the load: no warning at "$k2"'
            - 'after the load: no warning at "$k3"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<repeat for=\"$k1\" type=\"text\" valueName=\"v\"><text>$v</text></repeat>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<repeat for=\"$k2\" type=\"text\" valueName=\"v\"><text>$v</text></repeat>"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<repeat for=\"$k3\" type=\"text\" valueName=\"v\"><text>$v</text></repeat>"'
```


```yaml case
principle: [LISTS-2.8, TYPES-2.1]
name: two rectangles with no type are a list of rectangles, so an entry's width is read in a repeat, by index and by a sort
doenetML: |
    <graph><list name="l"><rectangle width="4"><label>A</label></rectangle><rectangle width="2"><label>B</label></rectangle></list></graph>
    <p><repeat for="$l" valueName="v">$v.width</repeat></p><p>$l[1].width</p>
    <setup><sort name="s" sortByProp="width">$l</sort></setup><p>$s[1].label $s[2].label</p>
expect: { shows: "[graph: rectangle, rectangle] 4, 2 4 B A" }
expectedFailures:
    cells:
        ref: "#3825, #4717"
        reason: "a repeat over a list of rectangles and a sort of one are refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$l\"'
            - 'after the load: unexpected error cells-unknown-prop at "$v.width"'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s\"'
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
        ref: "#4719, #3825, #4717"
        reason: "$l[1].width reads the rectangle's width; a repeat over a list of polygons and a sort of one are refused"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$l[1].width"'
            - 'after the load: no error at "sortByProp=\"width\""'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$l\"'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s\"'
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
        ref: "#4719, #3825, #4717"
        reason: "$l[1].width reads the rectangle's width; a repeat over a list of polygons and a sort of one are refused"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$l[1].width"'
            - 'after the load: no error at "sortByProp=\"width\""'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$l\"'
            - 'after the load: unexpected error cells-unknown-prop at "$v.numVertices"'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s\"'
```

```yaml case
name: a point beside a line with no type is two types, an error at the list
doenetML: <graph><list name="l"><point>(1,2)</point><line through="(0,0) (1,1)"/></list></graph><p>c</p>
expect:
    shows: "[graph:] ⟦⟧ c"
    diagnostics:
        - { level: error, marks: '<list name="l"><point>(1,2)</point><line through="(0,0) (1,1)"/></list>', code: doenet-e0076 }
```

### LISTS-1.6: a list written as text is split by one rule: commas if there is one, spaces otherwise

**Rule.** Every list written as text (a `<list>`, an attribute made as a list such as `vertices`
or `exclude`, a `<select>`'s options, a repeat's `for`, the operands of an operator, a grid,
variant names) is split the same way:

- **the separator:** if the text has a comma outside brackets, commas separate the entries and the
  spaces around each are trimmed. Otherwise spaces separate them, a run of spaces counting as one.
  `x + 1, y` is two entries, `x y z` three, and `x y, z` two: the product `x y`, and `z`;
- **brackets** `( [ {` and `) ] }`, and `⟨ ⟩`, keep their contents together, any closer closing
  any opener: `(1, 2], [3, 4)` is two intervals. If they don't balance, they are ignored for the
  whole list, with a warning at the list, or an info in a list of texts, where such text is valid
  and often meant (`a) apple, b) banana`). That is the one diagnostic: a piece the ignored brackets
  leave unparsable (`f(a` of `f(a, b`) gets none of its own, and a value they leave unusable
  (`grid="(1 2"`) gets only the attribute's error (DIAGNOSTICS-2.8), which says why
  (DIAGNOSTICS-2.3);
- **empty entries:** with commas, every comma separates two entries, so `a,,b` has an empty entry
  in the middle. Spaces never make one;
- **only written text counts.** A comma in a reference's value never chooses commas, and in an
  operator each reference is an operand of its own (`<sum>$a$b$c</sum>` adds three). A space beside
  a reference decides the entries as it does beside text: `2$a` is one entry, `2 $a` two (the
  editor hints at it);
- **an entry that can't be a value on its own is a warning** at load, at the entry: in a list of
  maths or numbers split by spaces, an entry that is only an operator (`/`, `+`, `=`) or otherwise
  half an expression. The warning says the spaces split one expression and suggests writing it
  without spaces (`3/4`), with commas, or as a `<math>` child. The entry stays as it is. A list of
  texts is exempt, as a lone `+` is valid text.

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
| `<list name="l" type="text">a) apple, b) banana</list><p>$l.numItems</p>` | shows `a) apple, b) banana 2`, with an info at the `<list>` |
| `<math name="a">2</math><list name="l">2$a 2 $a</list><p>$l.numItems</p>` | shows `2 2 2, 2, 2 3`                                       |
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
warning, a grid's at the whole graph).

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
expectedFailures:
    cells:
        ref: "#3445"
        reason: 'unsupported: a <list type="vector">'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<list name=\"l\" type=\"vector\">⟨1,2⟩'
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
        ref: "#3445, #4389"
        reason: 'unsupported: a <list type="vector">; a list of points with a piece that is not a pair is refused (cells-bad-math), with no warning'
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<list type=\"point\" name=\"pl\">( $x 2</list>"'
            - 'after the load: unexpected error cells-unsupported at "<list type=\"vector\" name=\"vl\">⟨$x, 2⟩ ⟨3, $x⟩</list>"'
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
expectedFailures:
    cells:
        ref: "#4653"
        reason: "no info for a text entry holding a comma"
        fails:
            - 'after the load: no info at "<list type=\"text\" name=\"t2\">f(a, b) g</list>"'
```

```yaml case
name: lists of points, vectors and intervals take either separator, and brackets keep an entry with a character outside the basic plane together
doenetML: |
    <p><list type="point" name="a">(1, 2), (3, 4)</list>|<list type="point" name="b">(1, 2) (3, 4)</list>|<list type="vector" name="c">(1, 2), (3, 4)</list>|<list type="interval" name="d">(1, 2], [3, 4)</list>|<list type="interval" name="e">(1, 2] [3, 4)</list>|<list type="text" name="f">[😀 a] b</list></p>
    <p>$a.numItems $b.numItems $c.numItems $d.numItems $e.numItems $f.numItems</p>
expect: { shows: "(1, 2), (3, 4)|(1, 2), (3, 4)|(1, 2), (3, 4)|(1, 2], [3, 4)|(1, 2], [3, 4)|[😀 a], b 2 2 2 2 2 2" }
expectedFailures:
    cells:
        ref: "#3445"
        reason: "unsupported: a <list type=\"vector\">"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-unsupported at "<list type=\"vector\" name=\"c\">(1, 2), (3, 4)</list>"'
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
expectedFailures:
    cells:
        ref: "#4687"
        reason: "variables separated by a comma: `x,` is read as a variable, with a warning"
        fails:
            - 'after the load: unexpected warning cells-bad-variable at "<function name=\"f\" variables=\"x, y\">x - y</function>"'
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
expectedFailures:
    cells:
        ref: "#4535"
        reason: "the pieces of a sort of maths are evaluated: 2, 4, 10"
        fails:
            - 'after the load: shows'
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
    cells:
        ref: "#4535, #4392"
        reason: "the pieces of a sort of maths are evaluated (3, 3, 5, 10); type text doesn't convert the number: e0076"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0076 at "<sort copy=\"$r\" type=\"text\" />"'
```

```yaml case
name: a side by side's widths take either separator
doenetML: |
    <sideBySide name="a" widths="30%, 70%"><p>a</p><p>b</p></sideBySide>
    <sideBySide name="b" widths="30% 70%"><p>c</p><p>d</p></sideBySide>
expect: { shows: "a b c d", renders: { a: { widths: [30, 70] }, b: { widths: [30, 70] } } }
expectedFailures:
    cells:
        ref: "#4688"
        reason: "widths separated by a comma are a warning that absolute widths aren't implemented"
        fails:
            - 'after the load: unexpected warning doenet-w0018 at "<sideBySide name=\"a\" widths=\"30%, 70%\"><p>a</p><p>b</p></sideBySide>"'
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
expectedFailures:
    cells:
        ref: "#4691"
        reason: "an operator's operands with unbalanced brackets are refused, and bezierControls give no warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<sum>1 2)</sum>"'
            - 'after the load: no warning at "<and>true (false</and>"'
            - 'after the load: no warning at "<bezierControls>(1, 1) (2, 2</bezierControls>"'
            - 'after the load: unexpected error cells-bad-math at "<sum>1 2)</sum>"'
            - 'after the load: unexpected error cells-unsupported at "<and>true (false</and>"'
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
    cells:
        ref: "#3072, #4691"
        reason: "no diagnostic for unbalanced brackets in an attribute; an unusable grid is a warning at the whole graph, minima an error at the whole function, and excludeCombinations an error that doesn't name its tag"
        fails:
            - 'after the load: no info at "variantNames=\"(a b\""'
            - 'after the load: no error at "grid=\"(1 2\""'
            - 'after the load: no error at "grid=\"1, (2\""'
            - 'after the load: no error at "minima=\"(1, 2) (3, 4\""'
            - 'after the load: no error at "excludeCombinations=\"(1 2) (2 1\""'
            - 'after the load: no error at "excludeCombinations=\"(2 3) (3 2\""'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g1\" grid=\"(1 2\" />"'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g2\" grid=\"1, (2\" />"'
            - 'after the load: unexpected error cells-bad-math at "<function minima=\"(1, 2) (3, 4\" />"'
            - 'after the load: unexpected error cells-bad-attribute-value at "excludeCombinations=\"(1 2) (2 1\""'
            - 'after the load: unexpected error cells-bad-attribute-value at "excludeCombinations=\"(2 3) (3 2\""'
```

```yaml case
name: unbalanced brackets in a select's options and a repeat's for are an info for texts and a warning for maths
doenetML: |
    <p><select name="s" numToSelect="2" type="text">a) b, c</select>|<repeat for="(1, 2" valueName="v" type="text">[$v]</repeat></p>
    <p><select name="t" numToSelect="2">(a b</select>|<repeat for="(1, 2" valueName="v">[$v]</repeat></p>
expect:
    shows: "«a», «b»|[(1], [2] «c», «d»|[＿], [2]"
    diagnostics:
        - { level: info, marks: '<select name="s" numToSelect="2" type="text">a) b, c</select>', quotes: ["<select>"], code: doenet-i0058 }
        - { level: info, marks: 'for="(1, 2"', quotes: ["<repeat>"], code: doenet-i0058 }
        - { level: warning, marks: '<select name="t" numToSelect="2">(a b</select>', quotes: ["<select>"], code: doenet-i0058 }
        - { level: warning, marks: 'for="(1, 2"', quotes: ["<repeat>"], code: doenet-i0058 }
expectedFailures:
    cells:
        ref: "#4691"
        reason: "a select of maths adds a parse warning at the piece, and a repeat's for of maths is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected warning cells-bad-math at "(a"'
            - 'after the load: unexpected error cells-bad-math at "<repeat for=\"(1, 2\" valueName=\"v\">[$v]</repeat>"'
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
name: an operator's operands are split by the list rule, and two references side by side are two operands
doenetML: |
    <setup><number name="a">3</number><number name="b">4</number></setup>
    <p><sum simplify>1 + 1, 3</sum>|<sum>1 2 3</sum>|<sum>$a$b, 1</sum>|<max simplify>1 + 5, 3</max>|<and>1 < 2, 3 > 2</and></p>
expect: { shows: "5|6|8|6|true" }
expectedFailures:
    cells:
        ref: "#4726"
        reason: "two references side by side are one operand, their product, and comparisons in an <and>'s text are refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<and>1 < 2, 3 > 2</and>"'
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

- **A list in a math**, outside brackets, is a type mismatch: a blank in its place, with a warning
  at the reference, whatever its count. In brackets it is its items (LISTS-2.9).
- **A list where one value is read** elsewhere is the same mismatch, whatever its count, a list of
  one included (LISTS-1.3): in a `<number>`, as an attribute that takes one value, or as an index,
  it is a blank, with a warning at the reference (the attribute is then read as not written, and the
  index reads nothing); as a `<boolean>`'s whole content it is `false`, with a warning, as for
  anything that isn't a boolean (LISTS-2.8). A comparison (`$l = $m`), `elementof` and an attribute
  that takes a list read the list as a list.
- **A function given a list**, or anything else that is many things (`$$f($l)`, `$$f($P.xs)`),
  takes its items as its arguments. An entry, a property of one value, a math, a tuple and a
  wrapper of one are each one argument. A `<group>` of several is not a value: given to a function
  it is a type mismatch, a blank with a warning; collect its maths into a list first. An atom, an
  ion, a function and an interval aren't arguments either, though a `<math>` may hold an atom or an
  ion (REFERENCES-2.2): given to a function, alone or in a list, each is a blank with a warning at
  the reference. Too many or
  too few arguments is a warning, or an info when a value decides the count: an empty list input
  given as all of them is too few, an info at the reference.
- **`<mathInput list>`** (written as a literal) holds a list of maths: `$mi[2]` is an entry. In a
  plain `<mathInput>`, an entry with a comma outside brackets is a blank, with an info at the input;
  the box keeps what was typed. On an `extend`,
  `list` can't be written (the extend is the same input); a `copy` decides it for itself, or keeps
  its source's.

**Examples.**

| Written                                                                                                                                    | Result                                                                 |
| ------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------- |
| `<math>1, 2</math><p>c</p>`                                                                                                                | shows an error box, then `c`; an error at the `<math>` (today `e0098`) |
| `<number>1,000</number>`                                                                                                                   | shows an error box; an error at the `<number>`                         |
| `<point>1, 2</point>`                                                                                                                      | shows an error box; an error at the `<point>`                          |
| `<list name="l">1 2 3</list><math>$l + 1</math>`                                                                                           | shows `1, 2, 3 ＿ + 1`, with a warning at `$l` (today `w0203`)         |
| `<setup><function name="f" variables="x y">x+y</function></setup><list name="l">1 2</list><math simplify>$$f($l)</math>`                   | shows `1, 2 3`                                                         |
| `<group name="g"><math>1</math><math>2</math></group><setup><function name="f" variables="x y">x+y</function></setup><math>$$f($g)</math>` | shows `1 2 ＿`, with a warning at `$g`                                 |
| `<mathInput name="mi" list/><p>$mi[2]</p>`                                                                                                 | shows `[] ＿`. Type `1, 2` in `mi`: `[1, 2] 2`                         |
| `<mathInput name="mi" prefill="1, 2"/><p>$mi</p>`                                                                                          | shows `[]`, an error box, then `＿`; an error at `prefill="1, 2"`       |
| `<setup><function name="f" variables="a b">a+b</function></setup><mathInput name="mi" list/><p><math>$$f($mi)</math></p>`                  | shows `[] ＿`, with an info at `$$f($mi)`                               |

**Exceptions.** An answer whose award is a list: ANSWERS-1.8. An input bound to a list:
INTERACTION-1.7.

**Why.** A math that is several values would be a second way to write a list, of a second type,
with special cases in every list, operator and answer.

**Related.** LISTS-1.8, LISTS-2.9, VALUES-1.4, ANSWERS-1.8, INTERACTION-1.7, DIAGNOSTICS-2.2.

**Status.** Known violations: #2747 and #4458 (a list where one value is read, a list input bound to
a math), #2764 (`list` on an extend or copy of an input), #2825 (a math attribute in error shows no
error box), #4702 (an empty list input given as all of a function's arguments gives no info), #4656 (the JavaScript core gives a
function an atom's or an ion's symbol, a function or an interval as a value, with no warning), #4655
(the cells core gives a function a function or an interval as a value, with no warning), #4581
(the cells core refuses a function given an atom, an ion or a list of functions).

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
    shows: 1, 2, 3 ＿ + 1
    diagnostics:
        - { level: warning, marks: $l, code: doenet-w0203 }
```

```yaml case
name: a function given a list takes its items as arguments
doenetML: <setup><function name="f" variables="x y">x+y</function></setup><list name="l">1 2</list><math simplify>$$f($l)</math>
expect: { shows: "1, 2 3" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "unsupported: an evaluation inside a math given a list"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math simplify>$$f($l)</math>"'
```

```yaml case
name: a group of several given to a function is a type mismatch
doenetML: <group name="g"><math>1</math><math>2</math></group><setup><function name="f" variables="x y">x+y</function></setup><math>$$f($g)</math>
expect:
    shows: 1 2 ＿
    diagnostics:
        - { level: warning, marks: $g, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4534"
        reason: "unsupported: an evaluation inside a math given a group"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$g"'
            - 'after the load: unexpected error cells-unsupported at "<math>$$f($g)</math>"'
```

```yaml case
name: a function given too many arguments is a blank, with a warning
doenetML: <setup><function name="f">x^2</function></setup><p>$$f(1,2) $$f(3)</p>
expect:
    shows: ＿ 9
    diagnostics:
        - { level: warning, marks: "$$f(1,2)", code: doenet-w0249 }
expectedFailures:
    cells:
        ref: "#4295"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "$$f(1,2)"'
```

```yaml case
name: a list input holds a list of maths
doenetML: <mathInput name="mi" list/><p>$mi[2]</p>
expect: { shows: "[] ＿" }
steps:
    - do: typeMath
      name: mi
      value: 1, 2
      expect: { shows: "[1, 2] 2" }
    - do: reload
      expect: { shows: "[1, 2] 2" }
```

```yaml case
name: a comma entry in a plain math input is a blank, with an info
doenetML: <mathInput name="mi" prefill="3"/><p>$mi</p>
expect: { shows: "[3] 3" }
steps:
    - do: typeMath
      name: mi
      value: 1,2
      expect:
          shows: "[1,2] ＿"
          diagnostics:
              - {
                    level: info,
                    marks: '<mathInput name="mi" prefill="3"/>',
                    code: doenet-i0066,
                }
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
    cells:
        ref: "#3780, #3630"
        reason: "the entry is the blank, as on the JavaScript core, but with no info (#3780); the box shows the blank, not what was typed (#3630)"
        fails:
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<mathInput name=\"mi\" prefill=\"3\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.5
name: a plain math input bound to a math in error is bound to a blank, and a list entered is a blank with an info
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
          diagnostics:
              - { level: error, marks: "<math name=\"m\">1, 2</math>", code: doenet-e0098 }
              - { level: info, marks: '<mathInput name="bound" bindValueTo="$m"/>', code: doenet-i0066 }
expectedFailures:
    cells:
        ref: "#3780, #3630"
        reason: "the entry is the blank, but with no info (#3780); the box shows the blank, not what was typed (#3630)"
        fails:
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<mathInput name=\"bound\" bindValueTo=\"$m\"/>"'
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
          diagnostics:
              - { level: error, marks: 'prefill="1, 2"', code: doenet-e0098 }
    - do: typeMath
      name: mi
      value: "3, 4"
      expect:
          shows: "[3, 4]⟦e0098⟧＿"
          diagnostics:
              - { level: error, marks: 'prefill="1, 2"', code: doenet-e0098 }
              - { level: info, marks: '<mathInput name="mi" prefill="1, 2"/>', code: doenet-i0066 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the attribute's error shows no box"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
    cells:
        ref: "#3075"
        reason: "the error marks the whole input, which is drawn as an error box and takes no entry"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "prefill=\"1, 2\""'
            - 'after the load: unexpected error doenet-e0098 at "<mathInput name=\"mi\" prefill=\"1, 2\"/>"'
            - "after step 1 (typeMath): Error"
```

```yaml case
name: a list that is a math's whole content, or written in one outside brackets, is a type mismatch
doenetML: <setup><sequence name="s" to="4"/></setup><p><math>$s</math>|<math>2<sequence to="4"/></math></p>
expect:
    shows: "＿|2 ＿"
    diagnostics:
        - { level: warning, marks: $s, code: doenet-w0203 }
        - { level: warning, marks: <sequence to="4"/>, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4315"
        reason: "the list is shown in the math, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$s"'
            - 'after the load: no warning at "<sequence to=\"4\"/>"'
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
expect: { shows: "＿|＿|＿|＿", diagnostics: [{ level: warning, marks: $r }, { level: warning, marks: $s }, { level: warning, marks: $q }, { level: warning, marks: $g }] }
expectedFailures:
    js:
        ref: "#2747"
        reason: "NaN, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$r"'
            - 'after the load: no warning at "$s"'
            - 'after the load: no warning at "$q"'
            - 'after the load: no warning at "$g"'
    cells:
        ref: "#3015, #3796"
        reason: "a reference to a repeat, a selection of several or a group in a number is an error, with an error box"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$r"'
            - 'after the load: no warning at "$s"'
            - 'after the load: no warning at "$q"'
            - 'after the load: no warning at "$g"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$r</number>"'
            - 'after the load: unexpected error cells-banned at "<number>$s</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$q</number>"'
            - 'after the load: unexpected error cells-no-default-prop at "<number>$g</number>"'
```

```yaml case
name: a list of one where one value is read is a blank, with a warning, and false as a boolean's content
doenetML: |
    <setup><list name="one" type="number">7</list><list name="oneN" type="number">7</list><list name="oneD" type="number">7</list><list name="oneI" type="number">7</list><list name="oneM" type="math">x</list><list name="oneT" type="text">hello</list><list name="oneB" type="boolean">true</list><list name="nl" type="number">1 2 3 4 5 6 7 8</list></setup><p><math>2 $one</math>; <number>$oneN + 1</number>; <math>$oneM^2</math>; <text>$oneT there</text>; <boolean>$oneB</boolean>; <math displayDigits="$oneD">1.23456789</math>; $nl[$oneI]</p>
expect:
    shows: "2 ＿; ＿; ＿^{2}; hello there; false; 1.23456789; ＿"
    diagnostics:
        - { level: warning, marks: $one }
        - { level: warning, marks: $oneN }
        - { level: warning, marks: $oneM }
        - { level: warning, marks: $oneB }
        - { level: warning, marks: $oneD }
        - { level: warning, marks: $oneI }
expectedFailures:
    js:
        ref: "#2747"
        reason: "a number from it is NaN, and a boolean, an attribute and an index read it as its entry, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$oneB"'
            - 'after the load: no warning at "$oneD"'
            - 'after the load: no warning at "$oneI"'
    cells:
        ref: "#4458"
        reason: "a number, a boolean, an attribute and an index read it as its entry, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$oneN"'
            - 'after the load: no warning at "$oneB"'
            - 'after the load: no warning at "$oneD"'
            - 'after the load: no warning at "$oneI"'
```

```yaml case
principle: [VALUES-1.2, LISTS-2.11, sum.value, count.items]
name: an empty list shows nothing, is a blank in a math, sums to 0 with a warning, counts 0, and adds nothing to a list
doenetML: |
    <list name="empty" type="number"/><list name="emptyM" type="math"/><list name="emptyT" type="text"/>
    <p name="p">a $empty b</p>
    <p name="m"><math>$empty</math></p><p name="m2"><math>$emptyM + 1</math></p>
    <p name="s"><sum>$empty</sum></p><p name="s2"><sum>$empty 2</sum></p>
    <p name="t">[<text>$emptyT</text>]</p><p name="c"><count>$empty</count></p><p name="l"><list type="number">$empty 1</list></p>
expect:
    showsOf:
        - { name: p, shows: "a  b" }
        - { name: m, shows: "＿" }
        - { name: m2, shows: "＿ + 1" }
        - { name: s, shows: "0" }
        - { name: s2, shows: "2" }
        - { name: t, shows: "[]" }
        - { name: c, shows: "0" }
        - { name: l, shows: "1" }
    diagnostics:
        - { level: warning, marks: $empty, code: doenet-w0203 }
        - { level: warning, marks: $emptyM, code: doenet-w0203 }
        - { level: warning, marks: <sum>$empty</sum> }
expectedFailures:
    js:
        ref: "#4235, #4192"
        reason: "a sum and a count of an empty list are blanks, and the sum has no warning"
        fails:
            - "after the load: s shows"
            - "after the load: c shows"
            - 'after the load: no warning at "<sum>$empty</sum>"'
    cells:
        ref: "#4235, #4192, #4563"
        reason: "a sum and a count of an empty list are NaN, and the sum has no warning; a text holding the empty list of texts is a blank, ＿ (#4563)"
        fails:
            - "after the load: t shows"
            - "after the load: c shows"
```

```yaml case
name: a list operator with no results is a blank in a math and a number, nothing in a text, and 0 in a sum, with a warning there
doenetML: |
    <setup><list name="nl">10 20 30</list><list name="none"/><indexOf name="empty" target="$none">$nl</indexOf><indexOf name="emptyA" target="$none">$nl</indexOf><indexOf name="emptyN" target="$none">$nl</indexOf></setup>
    <p><math>$empty</math>|<math>$emptyA + 1</math>|<text>$empty</text>|<number>$emptyN</number>|<sum>$empty</sum>|<sum>$empty 5</sum>|[$empty]</p>
expect:
    shows: "＿|＿ + 1||＿|0|5|[]"
    diagnostics:
        - { level: warning, marks: $empty, code: doenet-w0203 }
        - { level: warning, marks: $emptyA, code: doenet-w0203 }
        - { level: warning, marks: $emptyN, code: doenet-w0203 }
        - { level: warning, marks: <sum>$empty</sum> }
expectedFailures:
    js:
        ref: "#2747, #4235"
        reason: "a number of the empty list is NaN with no warning, and a sum of it is a blank with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$emptyN"'
            - 'after the load: no warning at "<sum>$empty</sum>"'
    cells:
        ref: "#3984, #4458, #4235"
        reason: "the empty target gives one 0, which a math, a number and a sum read as one value with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$empty"'
            - 'after the load: no warning at "$emptyA"'
            - 'after the load: no warning at "$emptyN"'
            - 'after the load: no warning at "<sum>$empty</sum>"'
```

```yaml case
name: a math whose value is a list, alone in a list, is its one entry, read whole by index
doenetML: |
    <setup><convertSetToList name="lm">{1, 2, 3}</convertSetToList><list name="alone" type="math">$lm</list><list name="aloneN" type="number">$lm</list></setup><p>$alone | $alone[1] | $alone.numItems | $aloneN.numItems</p>
expect: { shows: "1, 2, 3 | 1, 2, 3 | 1 | 1" }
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
expectedFailures:
    cells:
        ref: "#4295, #4534"
        reason: "a math whose value is a list gives its items, 7, and no count of arguments warns"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$$f($m)"'
            - 'after the load: no warning at "$$g($l)"'
            - 'after the load: no warning at "<evaluate function=\"$g\" input=\"$l\"/>"'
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
expectedFailures:
    cells:
        ref: "#2989, #4295"
        reason: "a point has no xs property, and no count of arguments warns"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$$f($P.x)"'
            - 'after the load: no warning at "$$g($P.xs)"'
```

```yaml case
principle: [LISTS-1.3, LISTS-2.4]
name: a sequence, a collect, a sort, a shuffle, a repeat and a select of several given to a function give their items; a group of several is a type mismatch
doenetML: |
    <setup><function name="f" variables="x y">x+10y</function><sequence name="s" from="2" to="3"/><group name="g"><math>2</math><math>3</math></group><collect name="c" from="$g" componentType="math"/><sort name="so">3 2</sort><shuffle name="sh"><math>4</math><math>4</math></shuffle><repeat name="r" for="2 3" valueName="v"><math>$v</math></repeat><select name="sel" numToSelect="2"><option><math>4</math></option><option><math>4</math></option></select></setup>
    <p>$$f($s) | $$f($c) | $$f($so) | $$f($sh) | $$f($r) | $$f($sel) | $$f($g) | <evaluate function="$f" input="$s"/></p>
expect:
    shows: "32 | 32 | 32 | 44 | 32 | 44 | ＿ | 32"
    diagnostics:
        - { level: warning, marks: $g, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#3847, #3822, #4534"
        reason: "a collect, a repeat, a select of several and a group given to a function are refused"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$g"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($c)": ''c'' has no default prop, so a bare '
            - 'after the load: unexpected error cells-no-default-prop at "$$f($r)": ''r'' has no default prop, so a bare '
            - 'after the load: unexpected error cells-banned at "$$f($sel)": not allowed: ''$sel'' needs an '
            - 'after the load: unexpected error cells-no-default-prop at "$$f($g)": ''g'' has no default prop, so a bare '
```

```yaml case
name: an empty list where one value is read is a blank, with a warning, false as a boolean's content, whatever its type
doenetML: |
    <list name="bl" type="boolean"/><list name="nl" type="number"/><list name="e"/>
    <p><math>$bl + 1</math> <boolean>$nl</boolean> <boolean><list type="number"/></boolean> <boolean><list/></boolean> <boolean>$e</boolean></p>
expect:
    shows: "＿ + 1 false false false false"
    diagnostics:
        - { level: warning, marks: $bl, code: doenet-w0203 }
        - { level: warning, marks: $nl, code: doenet-w0203 }
        - { level: warning, marks: <list type="number"/>, code: doenet-w0203 }
        - { level: warning, marks: <list/>, code: doenet-w0203 }
        - { level: warning, marks: $e, code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#2747"
        reason: "the warning marks the `<boolean>`, not the list in it"
        fails:
            - 'after the load: no warning at "$nl"'
            - 'after the load: no warning at "<list type=\"number\"/>"'
            - 'after the load: no warning at "<list/>"'
            - 'after the load: no warning at "$e"'
            - 'after the load: unexpected warning doenet-w0203 at "<boolean>$nl</boolean>"'
            - 'after the load: unexpected warning doenet-w0203 at "<boolean><list type=\"number\"/></boolean>"'
            - 'after the load: unexpected warning doenet-w0203 at "<boolean><list/></boolean>"'
            - 'after the load: unexpected warning doenet-w0203 at "<boolean>$e</boolean>"'
    cells:
        ref: "#3536, #4458"
        reason: "an empty list in a boolean, written or referenced, is an arity error"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$nl"'
            - 'after the load: no warning at "<list type=\"number\"/>"'
            - 'after the load: no warning at "<list/>"'
            - 'after the load: no warning at "$e"'
            - 'after the load: unexpected error cells-arity-mismatch at "<boolean>$nl</boolean>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<boolean><list type=\"number\"/></boolean>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<boolean><list/></boolean>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<boolean>$e</boolean>"'
```

```yaml case
name: a list of what aren't values given to a function is a blank with a warning at the reference, beside another argument, in an evaluate and in brackets, and one object is the same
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
    shows: "ab 1234 ab 12 ＿ | ＿ + 3 | ＿ | ＿ | ＿ | ＿ | ＿ | ＿ | 1 ＿^{2} | ＿^{2} | ＿^{2} | ＿^{2}"
    diagnostics:
        - { level: warning, marks: "$cl", quotes: ["$cl"], code: doenet-w0203 }
        - { level: warning, marks: "$cl", quotes: ["$cl"], code: doenet-w0203 }
        - { level: warning, marks: "$cl", quotes: ["$cl"], code: doenet-w0203 }
        - { level: warning, marks: "$pp", quotes: ["$pp"], code: doenet-w0203 }
        - { level: warning, marks: "$gg", quotes: ["$gg"], code: doenet-w0203 }
        - { level: warning, marks: "$pg", quotes: ["$pg"], code: doenet-w0203 }
        - { level: warning, marks: "$lb", quotes: ["$lb"], code: doenet-w0203 }
        - { level: warning, marks: "$g1", quotes: ["$g1"], code: doenet-w0203 }
        - { level: warning, marks: "$c", quotes: ["$c"], code: doenet-w0203 }
        - { level: warning, marks: "$c", quotes: ["$c"], code: doenet-w0203 }
        - { level: warning, marks: "$cl", quotes: ["$cl"], code: doenet-w0203 }
        - { level: warning, marks: "$cl", quotes: ["$cl"], code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4581"
        reason: "a function given an object, content or a list of them is refused (cells-no-default-prop), not a blank with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$cl" quoting ["$cl"]'
            - 'after the load: no warning at "$cl" quoting ["$cl"]'
            - 'after the load: no warning at "$cl" quoting ["$cl"]'
            - 'after the load: no warning at "$pp" quoting ["$pp"]'
            - 'after the load: no warning at "$gg" quoting ["$gg"]'
            - 'after the load: no warning at "$pg" quoting ["$pg"]'
            - 'after the load: no warning at "$lb" quoting ["$lb"]'
            - 'after the load: no warning at "$g1" quoting ["$g1"]'
            - 'after the load: no warning at "$c" quoting ["$c"]'
            - 'after the load: no warning at "$c" quoting ["$c"]'
            - 'after the load: no warning at "$cl" quoting ["$cl"]'
            - 'after the load: no warning at "$cl" quoting ["$cl"]'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cl)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cl, 3)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$cl\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($pp)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($gg)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($pg)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($lb)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($g1)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$g($c)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$g\" input=\"$c\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$g(($cl))"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$g\" input=\"($cl)\"/>"'
```

```yaml case
name: what works in its place, an item's property or a name in an item of several, gives a value; a repeat of iterations of several is a blank with a warning
doenetML: |
    <setup><function name="h">x+1</function></setup>
    <list name="cl"><circle radius="2"/><circle radius="3"/></list>
    <list name="pp"><p>3</p><p>4</p></list>
    <list name="gg"><group><math name="P">1</math><math>2</math></group></list>
    <repeat name="r" for="1 2" valueName="v"><math name="P">$v</math><math>2$v</math></repeat>
    <p>$$h($cl[1].radius) | $$h($pp[1].text) | $$h($gg[1].P) | $$h($r[1].P) | $$h($r)</p>
expect:
    shows: "34 12 12 1, 22 2 3 | 4 | 2 | 2 | ＿ + 1"
    diagnostics:
        - { level: warning, marks: "$r", quotes: ["$r"], code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4534"
        reason: "a function given a repeat is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$r" quoting ["$r"]'
            - 'after the load: unexpected error cells-no-default-prop at "$$h($r)"'
```

```yaml case
name: a list of booleans given to a function is a blank, with a warning
principle: VALUES-1.4
doenetML: |
    <setup><function name="f" variables="x y">x+y</function></setup>
    <list name="bl"><boolean>true</boolean><boolean>false</boolean></list>
    <booleanInput name="b1"/><booleanInput name="b2"/>
    <list name="bi">$b1 $b2</list>
    <booleanList name="bb">true false</booleanList>
    <p>$$f($bl) | <evaluate function="$f" input="$bi"/> | $$f($bb)</p>
expect:
    shows: "true, false [false][false] false, false true, false ＿ | ＿ | ＿"
    diagnostics:
        - { level: warning, marks: "<booleanList name=\"bb\">true false</booleanList>", code: doenet-w0267 }
        - { level: warning, marks: "$bl", quotes: ["$bl"], code: doenet-w0203 }
        - { level: warning, marks: "$bi", quotes: ["$bi"], code: doenet-w0203 }
        - { level: warning, marks: "$bb", quotes: ["$bb"], code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4581"
        reason: "a list of booleans given to a function is read as numbers, 1 and 0, with no warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$bl" quoting ["$bl"]'
            - 'after the load: no warning at "$bi" quoting ["$bi"]'
            - 'after the load: no warning at "$bb" quoting ["$bb"]'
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
    shows: "( 1, 2 ), ( 3, 4 ) ( 1, 2 ), ( 3, 4 ) xy ( 4, 6 ) | ＿ | ( 4, 6 ) | x + y"
    diagnostics:
        - { level: warning, marks: "$$f($P)", code: doenet-w0249 }
expectedFailures:
    cells:
        ref: "#4581"
        reason: "a point given to a function of two variables is two arguments, 3, with no warning, and a list of vectors or of m's is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$$f($P)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($vl)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($ml)"'
```

```yaml case
name: an atom, an ion, a function or an interval given to a function is a blank with a warning at the reference, alone or in a list; an atom's property is a value
principle: DIAGNOSTICS-2.3
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="g">10x</function>
    <atom name="a" symbol="H"/><ion name="i" symbol="Na" charge="1"/><function name="h">x^2</function><interval name="iv">(1,2)</interval>
    <list name="at"><atom symbol="H"/><atom symbol="C"/></list>
    <list name="fl"><function>x^2</function><function>x</function></list>
    <list name="il"><interval>(1,2)</interval><interval>(3,4)</interval></list></setup>
    <p>$$f($at) | $$g($a) | $$g($i) | $$g($h) | $$g($iv) | $$f($fl) | $$f($il) | $$f($at[1].atomicNumber, $at[2].atomicNumber)</p>
expect:
    shows: "＿ | 10 ＿ | 10 ＿ | 10 ＿ | 10 ＿ | ＿ | ＿ | 7"
    diagnostics:
        - { level: warning, marks: "$at", quotes: ["$at"], code: doenet-w0203 }
        - { level: warning, marks: "$a", quotes: ["$a"], code: doenet-w0203 }
        - { level: warning, marks: "$i", quotes: ["$i"], code: doenet-w0203 }
        - { level: warning, marks: "$h", quotes: ["$h"], code: doenet-w0203 }
        - { level: warning, marks: "$iv", quotes: ["$iv"], code: doenet-w0203 }
        - { level: warning, marks: "$fl", quotes: ["$fl"], code: doenet-w0203 }
        - { level: warning, marks: "$il", quotes: ["$il"], code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#4656"
        reason: "each is given as a value, with no warning: `C + H | 10 H | 10 Na⁺ | 10 x² | 10 (1, 2) | x² + x | (1, 2) + (3, 4)`"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$at" quoting ["$at"]'
            - 'after the load: no warning at "$a" quoting ["$a"]'
            - 'after the load: no warning at "$i" quoting ["$i"]'
            - 'after the load: no warning at "$h" quoting ["$h"]'
            - 'after the load: no warning at "$iv" quoting ["$iv"]'
            - 'after the load: no warning at "$fl" quoting ["$fl"]'
            - 'after the load: no warning at "$il" quoting ["$il"]'
    cells:
        ref: "#4581, #4655"
        reason: "an atom, an ion or a list of functions given to a function is refused (cells-no-default-prop); a function, an interval or a list of intervals is given as a value, with no warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$at" quoting ["$at"]'
            - 'after the load: no warning at "$a" quoting ["$a"]'
            - 'after the load: no warning at "$i" quoting ["$i"]'
            - 'after the load: no warning at "$h" quoting ["$h"]'
            - 'after the load: no warning at "$iv" quoting ["$iv"]'
            - 'after the load: no warning at "$fl" quoting ["$fl"]'
            - 'after the load: no warning at "$il" quoting ["$il"]'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($at)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$g($a)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$g($i)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($fl)"'
```

```yaml case
name: a group of several, and a conditional showing several, given to a function is a blank with a warning, pointing to a collect; a collect of their maths gives its items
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
    shows: "12 12 12 1, 2 1, 2 1, 2 ＿ | ＿^{2} | ＿ | ＿ | ＿ | 3 | 3 | ＿ | ＿ | 3"
    diagnostics:
        - { level: warning, marks: "$g", quotes: ["$g"], code: doenet-w0203 }
        - { level: warning, marks: "$g", quotes: ["$g"], code: doenet-w0203 }
        - { level: warning, marks: "$g", quotes: ["$g"], code: doenet-w0203 }
        - { level: warning, marks: "$cc", quotes: ["$cc"], code: doenet-w0203 }
        - { level: warning, marks: "$cc", quotes: ["$cc"], code: doenet-w0203 }
        - { level: warning, marks: "$cc2", quotes: ["$cc2"], code: doenet-w0203 }
        - { level: warning, marks: "$cc2", quotes: ["$cc2"], code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4534, #4581"
        reason: "a function given a group, a conditionalContent or a collect is refused (cells-no-default-prop)"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$g" quoting ["$g"]'
            - 'after the load: no warning at "$g" quoting ["$g"]'
            - 'after the load: no warning at "$g" quoting ["$g"]'
            - 'after the load: no warning at "$cc" quoting ["$cc"]'
            - 'after the load: no warning at "$cc" quoting ["$cc"]'
            - 'after the load: no warning at "$cc2" quoting ["$cc2"]'
            - 'after the load: no warning at "$cc2" quoting ["$cc2"]'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($g)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f1($g)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$g\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cc)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$cc\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($co)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cco)"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cc2)"'
            - 'after the load: unexpected error cells-no-default-prop at "<evaluate function=\"$f\" input=\"$cc2\"/>"'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cco2)"'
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
expectedFailures:
    cells:
        ref: "#4581"
        reason: "a function given a conditionalContent is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error cells-no-default-prop at "$$f($cc)"'
```

```yaml case
name: a name in an iteration gives a list's items or a math to a function, and an iteration of several is a blank with a warning
principle: LISTS-2.5
doenetML: |
    <setup><function name="f">x^2</function><function name="g" variables="x y">x+y</function></setup>
    <setup><repeatForSequence name="r" length="2" valueName="v"><list name="l" type="math">$v 5</list><math name="m">$v+1</math></repeatForSequence><repeatForSequence name="r2" length="2"><math>1</math><math>2</math></repeatForSequence></setup>
    <p>$$g($r[2].l) | <evaluate function="$g" input="$r[2].l"/> | $$f($r[2].m) | $$f($r2[1]) | <evaluate function="$f" input="$r2[1]"/></p>
expect:
    shows: "7 | 7 | 9 | ＿^{2} | ＿^{2}"
    diagnostics:
        - { level: warning, marks: "$r2[1]", quotes: ["$r2[1]"], code: doenet-w0203 }
        - { level: warning, marks: "$r2[1]", quotes: ["$r2[1]"], code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4534"
        reason: "an iteration of several given to a function is an error that the math can't be parsed, not a blank with a warning"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "$r2[1]" quoting ["$r2[1]"]'
            - 'after the load: no warning at "$r2[1]" quoting ["$r2[1]"]'
            - 'after the load: unexpected error cells-bad-math at "$$f($r2[1])"'
            - 'after the load: unexpected error cells-bad-math at "<evaluate function=\"$f\" input=\"$r2[1]\"/>"'
```

```yaml case
name: a list of no, one or two items in a math outside brackets, alone, in a sum or in a product, is a blank with a warning
doenetML: |
    <setup><list name="l0"/><list name="l1">5</list><list name="l2">3 4</list></setup>
    <p><math>$l0 + 1</math>|<math>$l0</math>|<math>2$l0</math></p>
    <p><math>$l1 + 1</math>|<math>$l1</math>|<math>2$l1</math></p>
    <p><math>$l2 + 1</math>|<math>$l2</math>|<math>2$l2</math></p>
expect:
    shows: "＿ + 1|＿|2 ＿ ＿ + 1|＿|2 ＿ ＿ + 1|＿|2 ＿"
    diagnostics:
        - { level: warning, marks: $l0, code: doenet-w0203 }
        - { level: warning, marks: $l0, code: doenet-w0203 }
        - { level: warning, marks: $l0, code: doenet-w0203 }
        - { level: warning, marks: $l1, code: doenet-w0203 }
        - { level: warning, marks: $l1, code: doenet-w0203 }
        - { level: warning, marks: $l1, code: doenet-w0203 }
        - { level: warning, marks: $l2, code: doenet-w0203 }
        - { level: warning, marks: $l2, code: doenet-w0203 }
        - { level: warning, marks: $l2, code: doenet-w0203 }
```

```yaml case
name: a list written in a math outside brackets is a blank with a warning, of one item, of none, between two values, and a list tag
doenetML: <p><math><sequence length="1"/> + 1</math>|<math><sequence length="0"/> + 1</math>|<math>5<sequence length="0"/>1</math>|<math><list>3 4</list> + 1</math></p>
expect:
    shows: "＿ + 1|＿ + 1|5 ＿ 1|＿ + 1"
    diagnostics:
        - { level: warning, marks: <sequence length="1"/>, code: doenet-w0203 }
        - { level: warning, marks: <sequence length="0"/>, code: doenet-w0203 }
        - { level: warning, marks: <sequence length="0"/>, code: doenet-w0203 }
        - { level: warning, marks: <list>3 4</list>, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4315"
        reason: "a sequence of one in a math is its value and an empty one gives no warning; a list tag written in a math is refused"
        fails:
            - "after the load: shows"
            - 'no warning at "<sequence length=\"1\"/>"'
            - 'no warning at "<sequence length=\"0\"/>"'
            - 'no warning at "<list>3 4</list>"'
            - 'unexpected error cells-unsupported at "<math><list>3 4</list> + 1</math>"'
```

```yaml case
name: a list in brackets, given to a function, by an entry, a property of several in brackets, a function written in the math, a point and a sum or product of it give no warning
principle: LISTS-2.9
doenetML: |
    <setup><list name="l">3 4</list><list name="one">5</list><point name="P" xs="1 2"/><function name="f" variables="a b">a + 10b</function></setup>
    <p><math>($l) + 1</math>|<math>($one) + 1</math>|<math>{$l, 7}</math>|<math>$$f($l)</math>|<math>$l[1] + 1</math>|<math>($P.xs)</math>|<math>g($l)</math>|<point>($l, 7)</point>|<sum>$l</sum>|<product>$l</product></p>
expect: { shows: "(3, 4) + 1|5 + 1|\\{3, 4, 7\\}|43|3 + 1|(1, 2)|g(3, 4)|(3, 4, 7)|7|12" }
expectedFailures:
    cells:
        ref: "#4681, #4315"
        reason: "unsupported: an evaluation inside a math given a list; a point of a list in brackets is an arity error; g(3, 4) shows a tuple"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<math>$$f($l)</math>"'
            - 'unexpected error cells-arity-mismatch at "<point>($l, 7)</point>"'
```

```yaml case
name: a property of several values, a sequence of one and a collect in a math outside brackets are blanks with a warning, in LaTeX too, and in LaTeX braces a set
principle: LISTS-2.9
doenetML: |
    <setup><point name="P" xs="1 2"/><sequence name="s" length="1"/><group name="g"><math>1</math><math>2</math></group><collect name="c" componentType="math" from="$g"/></setup>
    <p><math>$P.xs + 1</math>|<math>$s + 1</math>|<math>$c + 1</math>|<math format="latex">\frac{$s}{2}</math>|<math format="latex">\{$s\}</math></p>
expect:
    shows: "＿ + 1|＿ + 1|＿ + 1|\\frac{＿}{2}|\\{1\\}"
    diagnostics:
        - { level: warning, marks: $P.xs, code: doenet-w0203 }
        - { level: warning, marks: $s, code: doenet-w0203 }
        - { level: warning, marks: $c, code: doenet-w0203 }
        - { level: warning, marks: $s, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#2989, #4315, #3847, #3473"
        reason: "a point's xs and a sequence of one are read as values, with no warning; a collect has no value; a math read as LaTeX holding a reference is refused"
        fails:
            - "after the load: shows"
            - 'no warning at "$P.xs"'
            - 'no warning at "$s"'
            - 'no warning at "$c"'
            - 'unexpected error cells-no-default-prop at "<math>$c + 1</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\frac{$s}{2}</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\{$s\\}</math>"'
```

```yaml case
name: a list input's value is a list of maths, its entries and count, summed, in brackets, in a list and a blank with a warning outside brackets
principle: [LISTS-1.2, LISTS-2.9]
doenetML: |
    <mathInput list name="mi"/>
    <p name="p">$mi|$mi[2]|$mi.numItems|<sum>$mi</sum>|<math>($mi)</math>|<math>$mi + 1</math>|<list name="l">1 $mi</list>|$l.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "|＿|0|0|＿|＿ + 1|1|1" }
    diagnostics:
        - { level: warning, marks: $mi, code: doenet-w0203 }
        - { level: info, marks: $mi, code: doenet-i0064 }
        - { level: warning, marks: <sum>$mi</sum> }
steps:
    - do: typeMath
      name: mi
      value: "3, 4"
      expect:
          showsOf:
              - { name: p, shows: "3, 4|4|2|7|(3, 4)|＿ + 1|1, 3, 4|3" }
          diagnostics:
              - { level: warning, marks: $mi, code: doenet-w0203 }
    - do: typeMath
      name: mi
      value: "(1, 2)"
      expect:
          showsOf:
              - { name: p, shows: "(1, 2)|＿|1|(1, 2)|(1, 2)|＿ + 1|1, (1, 2)|2" }
          diagnostics:
              - { level: warning, marks: $mi, code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#4679"
        reason: "an empty list input is one blank entry where a list is read: a list holding it counts it, brackets around it give no info, and a sum of it is a blank with no warning"
        fails:
            - "after the load: p shows"
            - 'no info at "$mi"'
            - 'no warning at "<sum>$mi</sum>"'
    cells:
        ref: "#4458, #4315"
        reason: "an empty list input is a blank, a list input in a math outside brackets is its items with no warning, and in brackets it shows no brackets"
        fails:
            - "after the load: p shows"
            - 'no warning at "$mi"'
            - 'no info at "$mi"'
            - 'no warning at "<sum>$mi</sum>"'
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: a list input given to a function gives its entries, and one tuple entered is one argument, an info since the input decides the count
doenetML: |
    <setup><function name="f" variables="a b">a + 10b</function></setup>
    <mathInput list name="mi" prefill="3, 4"/><p name="p"><math>$$f($mi)</math></p>
expect: { shows: "[3, 4] 43" }
steps:
    - do: typeMath
      name: mi
      value: "(1, 2)"
      expect:
          shows: "[(1, 2)] ＿"
          diagnostics:
              - { level: info, marks: $$f($mi), code: doenet-w0249 }
    - { do: typeMath, name: mi, value: "1, 2", expect: { shows: "[1, 2] 21" } }
expectedFailures:
    cells:
        ref: "#4681"
        reason: "unsupported: an evaluation inside a math given a list"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<math>$$f($mi)</math>"'
            - "after step 1 (typeMath): shows"
            - 'no info at "$$f($mi)"'
            - "after step 2 (typeMath): shows"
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
            - 'after the load: no info at "$$f($mi)"'
    cells:
        ref: "#4681"
        reason: "unsupported: an evaluation inside a math given a list"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$$f($mi)"'
            - 'after the load: unexpected error cells-unsupported at "<math>$$f($mi)</math>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<math>$$f($mi)</math>"'
```

```yaml case
name: an extend of a list input is the same input, a list input too, and a copy is its own
principle: [REFERENCES-1.9, COPIES-1.1]
doenetML: <mathInput list name="mi" prefill="1, 2"/><mathInput name="e" extend="$mi"/><mathInput name="c" copy="$mi"/><mathInput name="e2" extend="$e"/><p>$e|$c|$e2.numItems</p>
expect: { shows: "[1, 2] [1, 2] [1, 2] [1, 2] 1, 2|1, 2|2" }
steps:
    - { do: typeMath, name: e2, value: "x, y, z", expect: { shows: "[x, y, z] [x, y, z] [1, 2] [x, y, z] x, y, z|1, 2|3" } }
    - { do: typeMath, name: c, value: "4", expect: { shows: "[x, y, z] [x, y, z] [4] [x, y, z] x, y, z|4|3" } }
expectedFailures:
    cells:
        ref: "#4680"
        reason: "an entry typed into an extend of a list input empties the input"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: list on a math input is literal, a reference there an error at the attribute, and list="false" a plain input that refuses a list entered
principle: TYPES-2.5
doenetML: <boolean name="b">true</boolean><mathInput list="$b" name="ref"/><mathInput list="false" name="plain"/><p>$plain</p>
expect:
    shows: "true⟦e0090⟧[]＿"
    diagnostics:
        - { level: error, marks: list="$b" }
steps:
    - do: typeMath
      name: plain
      value: "1, 2"
      expect:
          shows: "true⟦e0090⟧[1, 2]＿"
          diagnostics:
              - { level: error, marks: list="$b" }
              - { level: info, marks: <mathInput list="false" name="plain"/>, code: doenet-i0066 }
expectedFailures:
    cells:
        ref: "#3625, #3780"
        reason: "a literal attribute written with a reference is no error; no info at a list entered in a plain input"
        fails:
            - "after the load: shows"
            - 'no error at "list=\"$b\""'
            - "after step 1 (typeMath): shows"
            - 'no info at "<mathInput list=\"false\" name=\"plain\"/>"'
```

```yaml case
name: a plain math input bound to a list, by content or bindValueTo, is bound to a blank, with a warning at the reference
doenetML: <list name="l">3 4</list><mathInput name="mi">$l</mathInput><mathInput name="mi2" bindValueTo="$l"/>
expect:
    shows: "3, 4 [] []"
    diagnostics:
        - { level: warning, marks: $l, code: doenet-w0203 }
        - { level: warning, marks: $l, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4458"
        reason: "a plain input bound to a list is an arity error"
        fails:
            - "after the load: shows"
            - 'no warning at "$l"'
            - 'unexpected error cells-arity-mismatch at "<mathInput name=\"mi\">$l</mathInput>"'
            - 'unexpected error cells-arity-mismatch at "<mathInput name=\"mi2\" bindValueTo=\"$l\"/>"'
```

```yaml case
principle: LISTS-2.1
name: a list written in a math, alone, beside text, beside a component or between two sums, is a blank with a warning; in brackets with spaces it is its items
doenetML: |
    <p><math><list>1 2</list></math>|<math>( <list>1 2</list> )</math>|<math>3 <list>1 2</list></math>|<math><number>3</number> <list>1 2</list></math>|<math><list>1 2</list> <number>3</number></math>|<math>3 + <list>1 2</list> + 4</math></p>
expect:
    shows: "＿|(1, 2)|3 ＿|3 ＿|＿ 3|3 + ＿ + 4"
    diagnostics:
        - { level: warning, marks: <list>1 2</list>, code: doenet-w0203 }
        - { level: warning, marks: <list>1 2</list>, code: doenet-w0203 }
        - { level: warning, marks: <list>1 2</list>, code: doenet-w0203 }
        - { level: warning, marks: <list>1 2</list>, code: doenet-w0203 }
        - { level: warning, marks: <list>1 2</list>, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4315"
        reason: "a list tag written in a math is refused"
        fails:
            - 'after the load: shows'
            - 'after the load: no warning at "<list>1 2</list>"'
            - 'after the load: unexpected error cells-unsupported at "<math><list>1 2</list></math>"'
            - 'after the load: unexpected error cells-unsupported at "<math>( <list>1 2</list> )</math>"'
            - 'after the load: unexpected error cells-unsupported at "<math>3 <list>1 2</list></math>"'
            - 'after the load: unexpected error cells-unsupported at "<math><number>3</number> <list>1 2</list></math>"'
            - 'after the load: unexpected error cells-unsupported at "<math><list>1 2</list> <number>3</number></math>"'
            - 'after the load: unexpected error cells-unsupported at "<math>3 + <list>1 2</list> + 4</math>"'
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
  (`red` is `r e d`), suggesting `type="text"`; and one for a math list of tuples in a `<graph>`,
  which draws nothing, suggesting `type="point"`. Where a list sits never changes its type.
- **A text entry holding a comma** is still one entry, but shown among the list's commas it reads as
  several: an info, naming the entry. It is at the list that shows it, naming its tag as written (a
  `<list>`, a `<sort>`), and at the outer list for a list written as another's item. A list a
  property makes (`$ci.choiceTexts`) has no tag written: the info is at the reference, naming no
  tag. A list in a `<setup>` has none there, and one where it is shown: at a reference that shows
  it, or, in a copy of what holds it, at the list as written. `hide` doesn't take the info away:
  content hidden with `hide` still counts as shown (DIAGNOSTICS-2.9). Text split at its commas, an
  entry with none, and a list shown without commas (`displayWithCommas="false"`) give none.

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

**Status.** Known violations: #4653 (the cells core gives no info for a text entry holding a
comma), #4659 (the JavaScript core gives no info for a list hidden with `hide` until it is shown),
#4622 (the JavaScript core's info names a `<textList>` `<list>`).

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
expectedFailures:
    cells:
        ref: "#4332"
        reason: "the empty list stays a list of maths: e0076"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"l\"><text>a</text> <list'
            - 'after the load: unexpected error doenet-e0076 at "<list>$l2 <text>b</text></list>"'
```

```yaml case
principle: LISTS-2.8
name: a list of content shows its items one after another
doenetML: <list type="content"><p>a</p><p>b</p></list>
expect: { shows: a b }
expectedFailures:
    cells:
        ref: "#4692"
        reason: '`type="content"` is e0099'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0099 at "type=\"content\""'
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
        reason: "no info for a text entry holding a comma"
        fails:
            - 'after the load: no info at "<list type=\"text\"><text>red, green</text> blue</list>" quoting ["red, green","<list>"]'
            - 'after the load: no info at "<textList><text>x,y</text> z</textList>" quoting ["x,y","<textList>"]'
            - 'after the load: no info at "<sort><text>b, c</text><text>a</text></sort>" quoting ["b, c","<sort>"]'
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
expectedFailures:
    cells:
        ref: "#4653"
        reason: "no info for a text entry holding a comma"
        fails:
            - 'after the load: no info at "$ci.choiceTexts" quoting ["a, b"]'
            - 'after the load: no info at "<list extend=\"$ci.choiceTexts\"/>" quoting ["a, b","<list>"]'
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
        ref: "#4653"
        reason: "no info for a text entry holding a comma"
        fails:
            - 'after the load: no info at "$l" quoting ["a, b"]'
            - 'after the load: no info at "<list type=\"text\"><text>d, e</text></list>" quoting ["d, e","<list>"]'
            - 'after the load: no info at "<list type=\"text\"><text>f, g</text></list>" quoting ["f, g","<list>"]'
            - 'after step 1 (load): no info at "<list><list type=\"text\">$ti c</list></list>" quoting ["a, b","<list>"]'
            - 'after step 1 (load): no info at "<list><list type=\"text\"><text>e, f</text></list> g</list>" quoting ["e, f","<list>"]'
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
        ref: "#4653"
        reason: "no info for a text entry holding a comma"
        fails:
            - 'after the load: no info at "<list type=\"text\" hide>$ti d</list>" quoting ["a, b","<list>"]'
            - 'after the load: no info at "<textList hide=\"!$b\"><text>c, d</text></textList>" quoting ["c, d"]'
            - 'after step 1 (setBoolean): no info at "<list type=\"text\" hide>$ti d</list>" quoting ["a, b","<list>"]'
            - 'after step 1 (setBoolean): no info at "<textList hide=\"!$b\"><text>c, d</text></textList>" quoting ["c, d"]'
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
expectedFailures:
    cells:
        ref: "#4332, #4536"
        reason: "an empty list written in a list stays a list of maths, an error at each list of texts or booleans; in a list of points an arity error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"first\">$k2 <text>c</text></'
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"k\"><text>a</text> <list><list '
            - 'after the load: unexpected error doenet-e0076 at "<list>$t1 <text>d</text></list>": a <list> '
            - 'after the load: unexpected error doenet-e0076 at "<list>$b2 <boolean>false</boolean></list>": '
            - 'after the load: unexpected error cells-arity-mismatch at "<list type=\"point\">(1,2) <list><list name=\'
            - 'after the load: unexpected error doenet-w0104 at "$q2": unknown reference ''$q2'''
            - 'after the load: unexpected error doenet-e0076 at "<list>$t3 <text>f</text></list>": a <list> '
            - "after step 1 (reload): shows"
            - 'after step 1 (reload): unexpected error doenet-e0076 at "<list name=\"first\">$k2 <text>c</text></'
            - 'after step 1 (reload): unexpected error doenet-e0076 at "<list name=\"k\"><text>a</text> <list><list '
            - 'after step 1 (reload): unexpected error doenet-e0076 at "<list>$t1 <text>d</text></list>": a <list> '
            - 'after step 1 (reload): unexpected error doenet-e0076 at "<list>$b2 <boolean>false</boolean></list>": '
            - 'after step 1 (reload): unexpected error cells-arity-mismatch at "<list type=\"point\">(1,2) <list><list name=\'
            - 'after step 1 (reload): unexpected error doenet-w0104 at "$q2": unknown reference ''$q2'''
            - 'after step 1 (reload): unexpected error doenet-e0076 at "<list>$t3 <text>f</text></list>": a <list> '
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
expectedFailures:
    cells:
        ref: "#4332"
        reason: "the empty list written in a list of texts stays a list of maths: the error is at that list, not at the list reading it"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<list>$l2 <math>1</math></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list>$a <list name=\"l2\"/></list>": a <'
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
    shows: "x \\text{N} \\text{H} ⟦e0076⟧ ⟦e0076⟧ hi ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ⟦e0076⟧ ＿ ⟦e0076⟧ ⟦e0076⟧"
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
        - { level: warning, marks: <list name="m1"/>, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4332, #4315"
        reason: "an empty list written in a list of objects or content stays a list of maths, and a list written in a math is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<list>$l1 <math>1</math></list>"'
            - 'after the load: no error at "<list>$c1 <math>1</math></list>"'
            - 'after the load: no error at "<sort>$a <list/></sort>"'
            - 'after the load: no error at "<shuffle>$a <list/></shuffle>"'
            - 'after the load: no error at "<list>$m1 <text>q</text></list>"'
            - 'after the load: no warning at "<list name=\"m1\"/>"'
            - 'after the load: unexpected error doenet-e0076 at "<list><atom symbol=\"N\"/><list name=\"l1\"/>'
            - 'after the load: unexpected error doenet-e0076 at "<list>$l1 <atom symbol=\"H\"/></list>": a <'
            - 'after the load: unexpected error doenet-e0076 at "<list><p>hi</p><list name=\"c1\"/></list>": '
            - 'after the load: unexpected error cells-unsupported at "<math><list name=\"m1\"/></math>": '
            - 'after the load: unexpected error doenet-w0104 at "$m1": unknown reference ''$m1'''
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
expectedFailures:
    cells:
        ref: "#4332, #4580"
        reason: "an empty list written in a list of atoms stays a list of maths, an error at that list, and a list of atoms shows no commas"
        fails:
            - 'after the load: shows'
            - 'after the load: unexpected error doenet-e0076 at "<list><atom symbol=\"N\"/><list/></list>"'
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
expectedFailures:
    cells:
        ref: "#4577"
        reason: "a repeat over an empty list of texts stops the load"
        fails:
            - 'does not load: Error: prop ''value'' of <text> expects 1 cell(s) but the reference'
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
expectedFailures:
    cells:
        ref: "#4692, #4694"
        reason: '`type="content"` is e0099, so the empty list of content is one of maths, and a reference to an empty list of atoms is read as a `<group>`'
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<list>$ea <p>a</p></list>"'
            - 'after the load: no error at "<list>$ec <math>x</math></list>"'
            - 'after the load: no error at "<list type=\"content\">$ea</list>"'
            - 'after the load: unexpected error doenet-e0099 at "type=\"content\""'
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
expectedFailures:
    cells:
        ref: "#4692, #4694, #4332"
        reason: '`type="content"` is e0099, a reference to an empty list of atoms is read as a `<group>`, and an empty list written in a list of polygons stays a list of maths'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0099 at "type=\"content\""'
            - 'after the load: unexpected error doenet-e0076 at "<list>$ea <atom symbol=\"H\"/></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list>$ec <p>a</p></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"l3\" type=\"polygon\"><list/><triangle/></list>"'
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
expectedFailures:
    cells:
        ref: "#4692, #4698"
        reason: '`type="content"` is e0099, so the empty lists are of maths, and a sort of paragraphs by sortByProp holding one is refused'
        fails:
            - "after the load: shows"
            - 'after the load: no error at "for=\"$ec 1\""'
            - 'after the load: no error at "for=\"$e 1\""'
            - 'after the load: unexpected error doenet-e0099 at "type=\"content\""'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s1\" sortByProp=\"text\">'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"content\"><list name=\"e\"/><p>c</p></list>"'
            - 'after the load: unexpected error cells-boxed-referent at "<repeat for=\"$e 1\" valueName=\"v\">'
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
`<line>` in a list of numbers or of texts (a line is read only as a math). A `<group>` of several,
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
| `<boolean name="b">true</boolean><list type="math">$b 2</list>`                                                  | shows `true ＿, 2`, with a warning at `$b` (today `w0203`)                                   |
| `<list type="boolean"><number>1</number> true</list>`                                                            | shows `false, true`, with a warning at the `<number>` (today `w0203`)                        |
| `<point name="P" styleNumber="2">(1,2)</point><list name="l" type="point">$P</list><p>$l[1].styleNumber</p>`     | shows `(1, 2) (1, 2) 2`                                                                      |
| `<setup><line name="k" through="(0,0) (1,1)"/></setup><list type="point">$k (1,2)</list><p>c</p>`                | shows `＿, (1, 2)`, then `c`, with a warning at `$k`                                         |
| `<setup><label name="L">hi</label></setup><list type="text">$L x</list>`                                         | shows `hi, x`                                                                                |
| `<setup><line name="k" through="(0,0) (1,1)"/></setup><list type="math">$k 2</list>`                             | shows `0 = -x + y, 2`                                                                        |
| `<setup><line name="k" through="(0,0) (1,1)"/></setup><list type="number">$k 2</list><p>c</p>`                   | shows an error box, then `c`; an error at the `<list>` (today `e0076`)                       |
| `<list type="boolean"><atom symbol="H"/> <line through="(0,0) (1,1)"/> <m>x</m> true</list>`                     | shows `false, false, false, true`, with a warning at each of the first three (today `w0203`) |
| `<list name="ml" type="math"><math>1</math></list><list extend="$ml"><point>(1,2)</point></list>`                | shows `1 1, (1, 2)`                                                                          |
| `<list name="ml"><math/><math/></list><list extend="$ml"><point/></list><p>c</p>`                                | shows `＿, ＿`, an error box, then `c`; an error at the extend (today `e0076`)               |
| `<list name="ml" type="math"><math>1</math></list><list name="e" extend="$ml" type="math">3</list><p>$e</p>`     | shows `1`, an error box, then `＿`; an error at `type="math"` (today `e0056`)                |

**Related.** LISTS-1.8, LISTS-2.5, LISTS-2.10, VALUES-1.1, VALUES-1.4, TYPES-2.5,
REFERENCES-1.6, REFERENCES-1.9, DIAGNOSTICS-2.8.

**Status.** Known violations: #2825 (a tag with an attribute in error shows no error box), #3263
(`<point>`, `<vector>` and `<interval>` read an `<atom>`, an `<m>` or a line as one coordinate, so
their lists refuse one, `e0076`, where it is to be a blank with a warning), #3075 (the cells core:
`type` on an extend is no error), #3254 (the JavaScript core leaves a vector, and a point written in
the list, out of a list of texts, as out of a `<text>`), #3163 (the cells core: a point from a math
input or a text, an entry's `styleNumber`, a group in a list of values, a property after an index, a `<label>` written
among texts, a `<line>` or an `<m>` among maths, an `<atom>`, a `<line>` or an `<m>` among booleans,
an extend that shows only its own entries), #4509 (the JavaScript core reads a list of texts among a
list of booleans, or of booleans among one of maths, as one blank), #4719 (both cores read an
entry's property from the tag written, not the list's type: a rectangle's `width` in a list of
polygons), #4717 (the cells core refuses a `<sort>` of a referenced list of objects).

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
    cells:
        ref: "#4699"
        reason: "the error doesn't suggest `number`"
        fails:
            - 'after the load: no error at "type=\"integer\"" quoting'
            - 'after the load: unexpected error doenet-e0099 at "type=\"integer\""'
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
    cells:
        ref: "#4631"
        reason: "no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "type=\"p\""'
            - 'after the load: no error at "type=\"section\""'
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
    cells:
        ref: "#4703"
        reason: "the errors list no types"
        fails:
            - 'after the load: no error at "type=\"banana\"" quoting'
            - 'after the load: unexpected error doenet-e0099 at "type=\"banana\""'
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
expectedFailures:
    cells:
        ref: "#3444"
        reason: "a point from a math whose tuple is known only as the document runs (`<point>$mi</point>` too) is cells-arity-mismatch"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<list type=\"point\">$mi (3,4)</list>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<list type=\"point\">$mi (3,4)</list>"'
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
expectedFailures:
    cells:
        ref: "#3444"
        reason: "a point from a math whose tuple is known only as the document runs (`<point>$mi</point>` too) is cells-arity-mismatch"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<list name=\"l\" type=\"point\">$mi'
            - 'after the load: unexpected error cells-boxed-referent at "<point name=\"Q\" extend=\"$l[1]\"/>"'
            - "after step 1 (drag): Error: no drag for a <_error>"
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an entry of a list of points has no `styleNumber`: cells-unknown-prop"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "styleNumber=\"2\""'
            - 'after the load: unexpected error cells-unknown-prop at "$l[1].styleNumber"'
```

```yaml case
principle: VALUES-1.4
name: a boolean in a list of maths is a blank with a warning
doenetML: <boolean name="b">true</boolean><list type="math">$b 2</list>
expect:
    shows: true ＿, 2
    diagnostics:
        - { level: warning, marks: $b, code: doenet-w0203 }
```

```yaml case
principle: VALUES-1.4
name: a number in a list of booleans is a blank with a warning, as in a `<boolean>`
doenetML: <list type="boolean"><number>1</number> true</list>
expect:
    shows: false, true
    diagnostics:
        - { level: warning, marks: <number>1</number>, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the warning marks the list, not the `<number>`"
        fails:
            - 'after the load: no warning at "<number>1</number>"'
            - 'after the load: unexpected warning doenet-w0203 at "<list type=\"boolean\"><number>1</'
```

```yaml case
name: a text in a list of points is read as `<point>` reads it
doenetML: <text name="t">(1,2)</text><list type="point">$t <text>(3,4)</text></list>
expect: { shows: "(1,2) (1, 2), (3, 4)" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a point from a text, whose tuple is known only as the document runs, is cells-arity-mismatch"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<list type=\"point\">$t <text>(3,4)</'
```

```yaml case
principle: VALUES-1.4
name: a point in a list of booleans is a blank with a warning, as in a `<boolean>`
doenetML: <setup><point name="P">(1,2)</point></setup><list type="boolean">$P true</list>
expect:
    shows: false, true
    diagnostics:
        - { level: warning, marks: $P, code: doenet-w0203 }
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
name: a line in a list of points is a blank with a warning, as `<point>` will make it
doenetML: <setup><line name="k" through="(0,0) (1,1)"/></setup><list type="point">$k (1,2)</list><p>c</p>
expect:
    shows: ＿, (1, 2) c
    diagnostics:
        - { level: warning, marks: $k }
expectedFailures:
    js:
        ref: "#3263"
        reason: "`<point>` reads a line as one coordinate, so the list refuses it: e0076"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$k"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"point\">$k (1,2)</list>"'
    cells:
        ref: "#3263"
        reason: "`$k` has no default prop: cells-no-default-prop"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$k"'
            - 'after the load: unexpected error cells-no-default-prop at "<list type=\"point\">$k (1,2)</list>"'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "`<text><label>hi</label></text>` shows nothing, so the list leaves the label out (`e0076`)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"text\"><label>hi</label>'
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
expectedFailures:
    cells:
        ref: "#4166"
        reason: "a bare reference to a `<line>`, in a `<math>` too: cells-no-default-prop"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<list type=\"math\">$k 2</list>"'
```

```yaml case
name: an `<m>` in a list of maths is its math, as in a `<math>`
doenetML: <list type="math"><m>x^2</m> 2</list>
expect: { shows: "x^{2}, 2" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "`<math><m>x^2</m></math>` is cells-unsupported, and the list refuses the `<m>` (`e0076`)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"math\"><m>x^2</m>'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an index into the list reaches the <math> written in it, which has no list property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$g[1].list"'
            - 'after the load: unexpected error cells-unknown-prop at "$g[2].list"'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a group in a list of values: cells-no-default-prop"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<list type=\"point\"><group><text>(1,2)'
```

```yaml case
principle: VALUES-1.4
name: a point in a group in a list of booleans is a blank with a warning, as in a `<boolean>`
doenetML: <list type="boolean"><group><point>(1,2)</point></group> true</list>
expect:
    shows: false, true
    diagnostics:
        - { level: warning, marks: "<point>(1,2)</point>", code: doenet-w0203 }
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
name: an atom, a line or an m written in a list of booleans is a blank with a warning, as in a `<boolean>`
doenetML: <list type="boolean"><atom symbol="H"/> <line through="(0,0) (1,1)"/> <m>x</m> true</list>
expect:
    shows: false, false, false, true
    diagnostics:
        - { level: warning, marks: <atom symbol="H"/>, code: doenet-w0203 }
        - {
              level: warning,
              marks: '<line through="(0,0) (1,1)"/>',
              code: doenet-w0203,
          }
        - { level: warning, marks: <m>x</m>, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "`<atom>` is an unsupported tag, and a `<line>` or an `<m>` in a `<boolean>` is cells-unsupported, so the list refuses them: e0076"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<atom symbol=\"H\"/>"'
            - 'after the load: no warning at "<line through=\"(0,0) (1,1)\"/>"'
            - 'after the load: no warning at "<m>x</m>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"boolean\"><atom'
```

```yaml case
principle: VALUES-1.4
name: a reference to an atom, a line or an m in a list of booleans is a blank with a warning, as in a `<boolean>`
doenetML: <setup><atom name="A" symbol="H"/><line name="k" through="(0,0) (1,1)"/><m name="mm">x</m></setup><list type="boolean">$A $k $mm true</list>
expect:
    shows: false, false, false, true
    diagnostics:
        - { level: warning, marks: $A, code: doenet-w0203 }
        - { level: warning, marks: $k, code: doenet-w0203 }
        - { level: warning, marks: $mm, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "`<atom>` is an unsupported tag, and `$k` has no default prop: cells-no-default-prop"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$A"'
            - 'after the load: no warning at "$k"'
            - 'after the load: no warning at "$mm"'
            - 'after the load: unexpected error cells-no-default-prop at "<list type=\"boolean\">$A $k $mm'
```

```yaml case
principle: VALUES-1.4
name: an atom in a list of points is a blank with a warning, as `<point>` will make it
doenetML: <list type="point"><atom symbol="H"/> (1,2)</list><p>c</p>
expect:
    shows: ＿, (1, 2) c
    diagnostics:
        - { level: warning, marks: <atom symbol="H"/> }
expectedFailures:
    js:
        ref: "#3263"
        reason: "`<point>` reads an atom as one coordinate, so the list refuses it: e0076"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<atom symbol=\"H\"/>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"point\"><atom'
    cells:
        ref: "#3263"
        reason: "the list refuses it: e0076"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<atom symbol=\"H\"/>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"point\"><atom'
```

```yaml case
principle: VALUES-1.4
name: an m in a list of vectors is a blank with a warning, as `<vector>` will make it
doenetML: <list type="vector"><m>x</m> (1,2)</list><p>c</p>
expect:
    shows: ＿, (1, 2) c
    diagnostics:
        - { level: warning, marks: <m>x</m> }
expectedFailures:
    js:
        ref: "#3263"
        reason: "`<vector>` reads an `<m>` as one coordinate, so the list refuses it: e0076"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<m>x</m>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"vector\"><m>x</m>'
    cells:
        ref: "#3263"
        reason: "the list refuses it: e0076"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<m>x</m>"'
            - 'after the load: unexpected error doenet-e0076 at "<list type=\"vector\"><m>x</m>'
```

```yaml case
principle: VALUES-1.4
name: a line in a list of intervals is a blank with a warning, as `<interval>` will make it
doenetML: <setup><line name="k" through="(0,0) (1,1)"/></setup><list name="l" type="interval" hide>$k [1,2]</list><p><math>$l[2]</math></p>
expect:
    shows: "[1, 2]"
    diagnostics:
        - { level: warning, marks: $k }
expectedFailures:
    js:
        ref: "#3263"
        reason: "`<interval>` reads a line as one coordinate, so the list refuses it: e0076"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$k"'
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"l\" type=\"interval\"'
    cells:
        ref: "#3263"
        reason: "`$k` has no default prop: cells-no-default-prop"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$k"'
            - 'after the load: unexpected error cells-no-default-prop at "<list name=\"l\" type=\"interval\"'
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
name: a text, or a list of texts, in a list of booleans is a blank with a warning, as in a `<boolean>`
principle: VALUES-1.4
doenetML: |
    <setup><text name="t">true</text><list name="tl" type="text">true false</list></setup>
    <p name="p"><list type="boolean">true false $t</list></p><p name="q"><list type="boolean">$tl true</list></p>
expect:
    showsOf: [{ name: p, shows: "true, false, false" }, { name: q, shows: "false, false, true" }]
    diagnostics: [{ level: warning, marks: $t }, { level: warning, marks: $tl }]
expectedFailures:
    js:
        ref: "#4509"
        reason: "a list of texts among the items is one blank entry, not each of its texts"
        fails:
            - "after the load: q shows"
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
name: children written in a list's extend are read as beside the reference in a list, a boolean in a list of maths a blank with one warning
principle: [REFERENCES-1.9, VALUES-1.4]
doenetML: |
    <setup><boolean name="b">true</boolean><math name="c">3</math><number name="n">1</number>
    <list name="ml" type="math">1 2</list><list name="bl" type="boolean">true</list></setup>
    <p name="p"><list extend="$ml">$c</list></p><p name="q"><list type="math">$ml $c</list></p>
    <p name="r"><list extend="$ml">$b</list></p><p name="s"><list extend="$bl">$n</list></p>
expect:
    showsOf: [{ name: p, shows: "1, 2, 3" }, { name: q, shows: "1, 2, 3" }, { name: r, shows: "1, 2, ＿" }, { name: s, shows: "true, false" }]
    diagnostics: [{ level: warning, marks: $b }, { level: warning, marks: $n }]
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
    cells:
        ref: "#4703"
        reason: "the errors list no types"
        fails:
            - 'after the load: no error at "type=\"group\"" quoting'
            - 'after the load: unexpected error doenet-e0099 at "type=\"group\""'
            - 'after the load: no error at "type=\"mathInput\"" quoting'
            - 'after the load: unexpected error doenet-e0099 at "type=\"mathInput\""'
            - 'after the load: no error at "type=\"repeat\"" quoting'
            - 'after the load: unexpected error doenet-e0099 at "type=\"repeat\""'
            - 'after the load: no error at "type=\"sum\"" quoting'
            - 'after the load: unexpected error doenet-e0099 at "type=\"sum\""'
            - 'after the load: no error at "type=\"textList\"" quoting'
            - 'after the load: unexpected error doenet-e0099 at "type=\"textList\""'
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
        ref: "#4719, #3825, #4717"
        reason: "$l[1].width reads the rectangle's width; a repeat over a list of rectangles and a sort of one are refused"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$l[1].width"'
            - 'after the load: no error at "sortByProp=\"width\""'
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$l\"'
            - 'after the load: unexpected error cells-unknown-prop at "$w.numVertices"'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s\"'
```

```yaml case
principle: TYPES-2.1
name: an entry of a list of rectangles has a rectangle's properties, so its width is read in a repeat, by index and by a sort
doenetML: |
    <graph><list name="l" type="rectangle"><rectangle width="4"><label>A</label></rectangle><rectangle width="2"><label>B</label></rectangle></list></graph>
    <p><repeat for="$l" valueName="v">$v.width</repeat></p><p>$l[1].width</p>
    <setup><sort name="s" sortByProp="width">$l</sort></setup><p>$s[1].label $s[2].label</p>
expect: { shows: "[graph: rectangle, rectangle] 4, 2 4 B A" }
expectedFailures:
    cells:
        ref: "#3825, #4717"
        reason: "a repeat over a list of rectangles and a sort of one are refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$l\"'
            - 'after the load: unexpected error cells-unknown-prop at "$v.width"'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"s\"'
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
expectedFailures:
    cells:
        ref: "#4580, #4693"
        reason: "a list of atoms shows no commas, and text in a list of atoms or of lines is left out, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<list type=\"atom\">$H hello</list>"'
            - 'after the load: no error at "<list type=\"line\">a b</list>"'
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
expectedFailures:
    cells:
        ref: "#4694"
        reason: "a reference to a list of an object type is read as a `<group>`, and a typed list written in another is not compared with it"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<list type=\"triangle\"><list type=\"polygon\"><triangle/></list></list>"'
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"ok\" type=\"polygon\">$l <list type=\"triangle\"><triangle/></list></list>"'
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
expectedFailures:
    cells:
        ref: "#4692"
        reason: '`type="content"` is e0099'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0099 at "type=\"content\""'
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
expectedFailures:
    cells:
        ref: "#4692"
        reason: "a type in another letter case is applied only for a value type: `Atom` and `Content` are e0099"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "type=\"Atom\""'
            - 'after the load: no warning at "type=\"Content\""'
            - 'after the load: unexpected error doenet-e0099 at "type=\"Atom\""'
            - 'after the load: unexpected error doenet-e0099 at "type=\"Content\""'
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
    cells:
        ref: "#4532"
        reason: "no error for displayDigits on a list of atoms"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "displayDigits=\"3\""'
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
  a blank with a warning at the list (LISTS-1.7).
- **An interval has two endpoints:** one written with another count (`[1, 2, 7)`, or `[$l, 7)`
  while `l` has two items) is a blank, with one warning at the `<math>` (or `<interval>`) it is
  written in. An interval needs both endpoints, so an empty list among them leaves a blank in its
  place, where a tuple has none: `($l, 7]` is `(＿, 7]`, with an info at `$l`, while `($l, 7)` is
  `7`.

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
| `<list name="l">5</list><math>($l + 1)</math>`                                                     | shows `5 ＿ + 1`, with a warning at `$l`           |
| `<math>{}</math>`                                                                                  | shows `\{\}`                                      |
| `<math>[1, 2, 7)</math>`                                                                           | shows `＿`, with a warning at the `<math>`         |
| `<list name="l"/><math>($l, 7]</math><math>($l, 7)</math>`                                         | shows `(＿, 7] 7`, with an info at the first `$l` |
| `<list name="l"/><math>(($l), 7)</math>`                                                           | shows `(＿, 7)`, with an info at `$l`             |

**Related.** LISTS-1.7, LISTS-1.1, VALUES-1.2, VALUES-2.7.

**Status.** Known violations: #4315 (the cells core reads a list beside an operator in brackets as its
items), #4705 (the cells core reads a written `{}` as a set holding a blank), #4718 (the
JavaScript core: an empty list among an interval's endpoints gives no info, and brackets holding
only an empty list are read away inside other brackets).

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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an empty literal list in brackets is the blank: `($l, 7)` is (＿, 7) and `{$l}` {＿}; and no info"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$l"'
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
name: a list in brackets beside an operator or a value is not an item of them, so it is a blank with a warning, whatever its count
doenetML: |
    <setup><list name="l0"/><list name="l1">5</list><list name="l2">3 4</list></setup>
    <p><math>($l0 + 1)</math>|<math>($l1 + 1)</math>|<math>($l2 + 1)</math>|<math>(<math>5</math><sequence length="0"/><math>1</math>, 4)</math></p>
expect:
    shows: "＿ + 1|＿ + 1|＿ + 1|(5 ＿ 1, 4)"
    diagnostics:
        - { level: warning, marks: $l0, code: doenet-w0203 }
        - { level: warning, marks: $l1, code: doenet-w0203 }
        - { level: warning, marks: $l2, code: doenet-w0203 }
        - { level: warning, marks: <sequence length="0"/>, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#4315"
        reason: "a list beside an operator in brackets is its items, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$l0"'
            - 'after the load: no warning at "$l1"'
            - 'after the load: no warning at "$l2"'
            - 'after the load: no warning at "<sequence length=\"0\"/>"'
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
    cells:
        ref: "#4315"
        reason: "an empty list in a tuple beside 7 keeps the brackets, and an empty list gives no info"
        fails:
            - "after the load: shows"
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
    cells:
        ref: "#4315, #3473"
        reason: "brackets holding an empty list inside a tuple are an arity error, one beside an operator is a list in an expression, no info, and a LaTeX math holding a reference is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$l"'
            - 'after the load: unexpected error cells-arity-mismatch at "<math>(($l), 7)</math>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<math>([$l], 7)</math>"'
            - 'after the load: unexpected error cells-unsupported at "<math format=\"latex\">'
            - 'after the load: unexpected warning doenet-w0203 at "$l"'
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
expectedFailures:
    cells:
        ref: "#4315, #3473"
        reason: "an empty list in brackets keeps the brackets, with no info, and a LaTeX math holding a reference is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "$l"'
            - 'after the load: unexpected error cells-unsupported at "<math format=\"latex\">\\left($l'
            - 'after the load: unexpected error cells-unsupported at "<math format=\"latex\">\\{$l'
            - 'after the load: unexpected warning doenet-w0203 at "$l"'
```

```yaml case
principle: [VALUES-1.2, DIAGNOSTICS-2.4]
name: a list among an interval's endpoints, its count from an input, makes it a blank with a warning at the math while it has two items, and leaves a blank endpoint with an info while it has none
doenetML: |
    <mathInput name="n" prefill="2"/><sequence name="l" length="$n" hide/>
    <p><math>[$l, 7)</math></p>
expect:
    shows: "[2] ＿"
    diagnostics:
        - { level: warning, marks: "<math>[$l, 7)</math>", code: doenet-w0225 }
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
          diagnostics:
              - { level: info, marks: $l, code: doenet-i0064 }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] ＿"
          diagnostics:
              - { level: warning, marks: "<math>[$l, 7)</math>", code: doenet-w0225 }
expectedFailures:
    js:
        ref: "#4718"
        reason: "an empty list among an interval's endpoints gives no info"
        fails:
            - 'after step 2 (typeMath): no info at "$l"'
    cells:
        ref: "#4176"
        reason: "a sequence whose length a value gives is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'no warning at "<math>[$l, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>[$l, 7)</math>"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no info at "$l"'
            - "after step 3 (typeMath): shows"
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
expectedFailures:
    cells:
        ref: "#4705"
        reason: "a written {} is a set holding a blank, so {$l} = {} is false and the answer earns 0"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (submit): shows"
```

```yaml case
name: the points of a repeat in brackets are a tuple of vectors
doenetML: <math>(<repeat for="1 2" valueName="n"><point>($n, $n^2)</point></repeat>)</math>
expect: { shows: "((1,1),(2,4))" }
expectedFailures:
    cells:
        ref: "#3796"
        reason: "a repeat inside a math is refused: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math>(<repeat'
```

```yaml case
name: a repeat of points in brackets is a tuple of them, and an empty one a blank
doenetML: |
    <mathInput name="k" prefill="3"/>
    <math>(<repeatForSequence from="2" length="$k" valueName="n"><point>($n, 2$n)</point></repeatForSequence>)</math>
expect: { shows: "[3] ((2, 4), (3, 6), (4, 8))" }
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
          diagnostics:
              - {
                    level: info,
                    marks: '<repeatForSequence from="2" length="$k" valueName="n"><point>($n, 2$n)</point></repeatForSequence>',
                }
expectedFailures:
    cells:
        ref: "#3796"
        reason: "a <repeatForSequence> inside a math is cells-unsupported: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math>(<repeatForSequence'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<math>(<repeatForSequence'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no info at "<repeatForSequence from=\"2\"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<math>(<repeatForSequence'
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
          diagnostics:
              - { level: info, marks: step="$st" }
              - { level: info, marks: step="$st" }
              - { level: info, marks: '<repeat for="$s" valueName="n"><point>($n, 2$n)</point></repeat>' }
              - { level: info, marks: '<repeatForSequence from="2" length="$k" step="$st" valueName="n"><point>($n, 2$n)</point></repeatForSequence>' }
    - { do: typeMath, name: st, value: "1", expect: { shows: "[3] [1] ((2,4),(3,6),(4,8)) ((2,4),(3,6),(4,8))" } }
    - { do: typeMath, name: st, value: "0.5", expect: { shows: "[3] [0.5] ((2,4),(2.5,5),(3,6)) ((2,4),(2.5,5),(3,6))" } }
    - { do: typeMath, name: st, value: "-3", expect: { shows: "[3] [-3] ((2,4),(-1,-2),(-4,-8)) ((2,4),(-1,-2),(-4,-8))" } }
    - do: typeMath
      name: st
      value: ""
      expect:
          shows: "[3] [] ＿ ＿"
          diagnostics:
              - { level: info, marks: step="$st" }
              - { level: info, marks: step="$st" }
              - { level: info, marks: '<repeat for="$s" valueName="n"><point>($n, 2$n)</point></repeat>' }
              - { level: info, marks: '<repeatForSequence from="2" length="$k" step="$st" valueName="n"><point>($n, 2$n)</point></repeatForSequence>' }
expectedFailures:
    js:
        ref: "#3797"
        reason: "a sequence's info for a parameter invalid for now marks the whole tag (i0012, i0013), and stays once the parameter is valid"
        fails:
            - 'no info at "length=\"$k\""'
            - 'no info at "step=\"$st\""'
            - "unexpected info doenet-i0012"
            - "unexpected info doenet-i0013"
            - "unexpected info doenet-i0064"
    cells:
        ref: "#3796, #3798"
        reason: "a repeat inside a math is refused: an error box; and a sequence's parameter invalid for now gives no info"
        fails:
            - "shows"
            - 'unexpected error cells-unsupported at "<math>(<repeat for='
            - 'unexpected error cells-unsupported at "<math>(<repeatForSequence from='
            - "no info at"
```

```yaml case
name: lists written in braces beside other items join them
doenetML: <math>{<list>a b c</list>, d, <list>e f</list>}</math>
expect: { shows: '\{a, b, c, d, e, f\}' }
expectedFailures:
    cells:
        ref: "#4315"
        reason: "a list written inside a math is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math>{<list>a b c</list>, d, <list>e f</list>}</math>"'
```

```yaml case
name: a repeat in brackets in a math gives an entry for each iteration, the product of what the iteration holds; outside them it is a type mismatch
principle: [LISTS-1.1, LISTS-1.7]
doenetML: |
    <setup><repeat name="r" for="1 2 3" valueName="v"><number>$v^2</number> <math>x</math></repeat></setup>
    <p><math simplify>($r)</math>|<math>$r</math>|<math>2$r</math></p>
expect:
    shows: "(x, 4 x, 9 x)|＿|2 ＿"
    diagnostics:
        - { level: warning, marks: $r, code: doenet-w0203 }
        - { level: warning, marks: $r, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#3796"
        reason: "a repeat inside a math is refused"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$r"'
            - 'after the load: unexpected error cells-no-default-prop at "<math simplify>($r)</math>"'
            - 'after the load: unexpected error cells-no-default-prop at "<math>$r</math>"'
            - 'after the load: unexpected error cells-no-default-prop at "<math>2$r</math>"'
```

```yaml case
name: a property of several values in brackets in a math is its items, a function's arguments among them; outside brackets it is a type mismatch
principle: LISTS-1.7
doenetML: <graph><point name="P">(1,2)</point></graph><p><math>($P.xs)</math>|<math>f($P.xs)</math>|<math>$P.xs</math></p>
expect:
    shows: "[graph] (1,2)|f(1,2)|＿"
    diagnostics: [{ level: warning, marks: $P.xs }]
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point's xs outside brackets is read as a tuple, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$P.xs"'
```

```yaml case
name: a list in angle brackets, written in unicode, in LaTeX or with left and right, is a vector of its items; beside them it is a blank with a warning
principle: LISTS-1.7
doenetML: |
    <setup><list name="l">3 4</list></setup>
    <p><math>⟨$l⟩</math>|<math format="latex">\langle $l \rangle</math>|<math format="latex">\left\langle $l \right\rangle</math>|<math format="latex">\langle $l \rangle + $l</math></p>
expect:
    shows: "\\langle 3, 4 \\rangle|\\langle 3, 4 \\rangle|\\langle 3, 4 \\rangle|\\langle 3, 4 \\rangle + ＿"
    diagnostics:
        - { level: warning, marks: $l, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#3473"
        reason: "a math read as LaTeX holding a reference is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\langle $l \\rangle</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\langle $l \\right\\rangle</'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\langle $l \\rangle + $l</math>"'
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
expectedFailures:
    cells:
        ref: "#4315, #3847"
        reason: "a sequence or a property beside 7 in brackets is an arity error; a collect has no value"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-arity-mismatch at "<math>($s, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($c)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>[$c]</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$c}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($c, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$c, 7}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$c⟩</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$c, 7⟩</math>"'
            - 'unexpected error cells-arity-mismatch at "<math>($P.xs, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($ck)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>[$ck]</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$ck}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($ck, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$ck, 7}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$ck⟩</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$ck, 7⟩</math>"'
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
expectedFailures:
    cells:
        ref: "#4315, #3847"
        reason: "an empty list in brackets beside 7 keeps the brackets, with no info; a sequence beside 7 is an arity error; a collect has no value"
        fails:
            - "after the load: shows"
            - 'no info at "$l"'
            - 'no info at "$ml"'
            - 'no info at "$nl"'
            - 'no info at "$s"'
            - 'no info at "$c"'
            - 'unexpected error cells-arity-mismatch at "<math>($s, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($c)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>[$c]</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$c}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($c, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$c, 7}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$c⟩</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$c, 7⟩</math>"'
```

```yaml case
name: an empty sort, shuffle and repeat give each bracket no items, with an info at each that is a blank
doenetML: |
    <setup><sort name="so"></sort><shuffle name="sh"></shuffle><list name="z" type="math"/><repeat name="r" for="$z" valueName="v"><math name="m">$v</math></repeat></setup>
    <p><math>($so)</math>|<math>[$so]</math>|<math>{$so}</math>|<math>($so, 7)</math>|<math>{$so, 7}</math>|<math>⟨$so⟩</math>|<math>⟨$so, 7⟩</math></p>
    <p><math>($sh)</math>|<math>[$sh]</math>|<math>{$sh}</math>|<math>($sh, 7)</math>|<math>{$sh, 7}</math>|<math>⟨$sh⟩</math>|<math>⟨$sh, 7⟩</math></p>
    <p><math>($r)</math>|<math>[$r]</math>|<math>{$r}</math>|<math>($r, 7)</math>|<math>{$r, 7}</math>|<math>⟨$r⟩</math>|<math>⟨$r, 7⟩</math></p>
expect: { shows: "＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7", diagnostics: [{ level: info, marks: '$so' }, { level: info, marks: '$so' }, { level: info, marks: '$so' }, { level: info, marks: '$sh' }, { level: info, marks: '$sh' }, { level: info, marks: '$sh' }, { level: info, marks: '$r' }, { level: info, marks: '$r' }, { level: info, marks: '$r' }] }
expectedFailures:
    cells:
        ref: "#4577"
        reason: "a repeat over an empty list of maths stops the load"
        fails:
            - "does not load: Error: prop 'value' of <mathValue> expects 1 cell(s) but the reference supplies 0"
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
    cells:
        ref: "#3796"
        reason: "a repeat in a math is refused"
        fails:
            - "after the load: shows"
            - 'no info at "$l"'
            - 'unexpected error cells-no-default-prop at "<math>($l)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>[$l]</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$l}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($l, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$l, 7}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$l⟩</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$l, 7⟩</math>"'
            - "after step 1 (typeMath): shows"
```

```yaml case
name: a sequence written in the brackets is its items, none while its length is 0, with the info at the sequence, through a reload
doenetML: |
    <mathInput name="n" prefill="2"/>
    <p><math>(<sequence length="$n"/>)</math>|<math>[<sequence length="$n"/>]</math>|<math>{<sequence length="$n"/>}</math>|<math>(<sequence length="$n"/>, 7)</math>|<math>{<sequence length="$n"/>, 7}</math>|<math>⟨<sequence length="$n"/>⟩</math>|<math>⟨<sequence length="$n"/>, 7⟩</math>|<math format="latex">\left\{<sequence length="$n"/>\right\}</math></p>
    <p><math>{<list/>}</math>|<math>(1, <list/>, 2)</math></p>
expect: { shows: "[2] ( 1, 2 )|[ 1, 2 ]|\\{ 1, 2 \\}|( 1, 2, 7 )|\\{ 1, 2, 7 \\}|\\langle 1, 2 \\rangle|\\langle 1, 2, 7 \\rangle|\\{ 1, 2 \\} \\{ \\}|( 1, 2 )" }
steps:
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7|\\{ \\} \\{ \\}|( 1, 2 )", diagnostics: [{ level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }] } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle|\\{ 1 \\} \\{ \\}|( 1, 2 )" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7|\\{ \\} \\{ \\}|( 1, 2 )", diagnostics: [{ level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }] } }
    - { do: reload, expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7|\\{ \\} \\{ \\}|( 1, 2 )", diagnostics: [{ level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }] } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle|\\{ 1 \\} \\{ \\}|( 1, 2 )" } }
expectedFailures:
    cells:
        ref: "#4315, #3473"
        reason: "a sequence written in a math is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-no-default-prop at "<math>(<sequence length=\"$n\"/>)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>[<sequence length=\"$n\"/>]</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{<sequence length=\"$n\"/>}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>(<sequence length=\"$n\"/>, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{<sequence length=\"$n\"/>, 7}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨<sequence length=\"$n\"/>⟩</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨<sequence length=\"$n\"/>, 7⟩</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\{<sequence length=\"$n\"/>'
            - 'unexpected error cells-unsupported at "<math>{<list/>}</math>"'
            - 'unexpected error cells-unsupported at "<math>(1, <list/>, 2)</math>"'
            - "after step 1 (typeMath): shows"
            - 'no info at "<sequence length=\"$n\"/>"'
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (reload): shows"
            - "after step 5 (typeMath): shows"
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
expectedFailures:
    cells:
        ref: "#4315"
        reason: "a list in a point's brackets is an arity error"
        fails:
            - "after the load: shows"
            - 'no info at "$l0"'
            - 'no info at "$e"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"P0\">($l0, 7)</point>"'
            - 'unexpected error cells-arity-mismatch at "<vector name=\"V0\">($l0, 7)</vector>"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"Q0\">($l0)</point>"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"R0\">($l0, $e)</point>"'
            - 'unexpected error cells-unsupported at "<point name=\"S0\">(1, $l0, $e, 2)</point>"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"R1\">($l1, $e)</point>"'
            - 'unexpected error cells-unsupported at "<point name=\"S1\">(1, $l1, $e, 2)</point>"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"P2\">($l2, 7)</point>"'
            - 'unexpected error cells-arity-mismatch at "<vector name=\"V2\">($l2, 7)</vector>"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"Q2\">($l2)</point>"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"R2\">($l2, $e)</point>"'
            - 'unexpected error cells-unsupported at "<point name=\"S2\">(1, $l2, $e, 2)</point>"'
```

```yaml case
name: a sequence among a point's coordinates, referenced or written there, is its items as its length changes, none with the infos, through a reload
doenetML: |
    <mathInput name="n" prefill="2"/><setup><sequence name="l" length="$n"/><list name="e" type="math"/></setup>
    <p><point name="P">($l, 7)</point>|<vector>($l, 7)</vector>|<point>($l)</point>|<point>($l, $e)</point>|<point>(1, $l, $e, 2)</point>|<math>$P</math>|<math>$P.x</math>|<math>($P.xs)</math>|<number>$P.numDimensions</number></p>
    <p><point name="W">(<sequence length="$n"/>, 7)</point>|<vector>(<sequence length="$n"/>, 7)</vector>|<point>(<sequence length="$n"/>)</point>|<point>(<sequence length="$n"/>, $e)</point>|<point>(1, <sequence length="$n"/>, $e, 2)</point>|<math>$W</math>|<math>$W.x</math>|<math>($W.xs)</math>|<number>$W.numDimensions</number></p>
expect: { shows: "[2] ( 1, 2, 7 )|( 1, 2, 7 )|( 1, 2 )|( 1, 2 )|( 1, 1, 2, 2 )|( 1, 2, 7 )|1|( 1, 2, 7 )|3 ( 1, 2, 7 )|( 1, 2, 7 )|( 1, 2 )|( 1, 2 )|( 1, 1, 2, 2 )|( 1, 2, 7 )|1|( 1, 2, 7 )|3" }
steps:
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] 7|7|＿|＿|( 1, 2 )|7|7|7|1 7|7|＿|＿|( 1, 2 )|7|7|7|1", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$e' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '$e' }] } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] ( 1, 7 )|( 1, 7 )|1|1|( 1, 1, 2 )|( 1, 7 )|1|( 1, 7 )|2 ( 1, 7 )|( 1, 7 )|1|1|( 1, 1, 2 )|( 1, 7 )|1|( 1, 7 )|2" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] 7|7|＿|＿|( 1, 2 )|7|7|7|1 7|7|＿|＿|( 1, 2 )|7|7|7|1", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$e' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '$e' }] } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] ( 1, 2, 7 )|( 1, 2, 7 )|( 1, 2 )|( 1, 2 )|( 1, 1, 2, 2 )|( 1, 2, 7 )|1|( 1, 2, 7 )|3 ( 1, 2, 7 )|( 1, 2, 7 )|( 1, 2 )|( 1, 2 )|( 1, 1, 2, 2 )|( 1, 2, 7 )|1|( 1, 2, 7 )|3" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] 7|7|＿|＿|( 1, 2 )|7|7|7|1 7|7|＿|＿|( 1, 2 )|7|7|7|1", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$e' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '$e' }] } }
    - { do: reload, expect: { shows: "[0] 7|7|＿|＿|( 1, 2 )|7|7|7|1 7|7|＿|＿|( 1, 2 )|7|7|7|1", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$e' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '<sequence length="$n"/>' }, { level: info, marks: '$e' }] } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] ( 1, 7 )|( 1, 7 )|1|1|( 1, 1, 2 )|( 1, 7 )|1|( 1, 7 )|2 ( 1, 7 )|( 1, 7 )|1|1|( 1, 1, 2 )|( 1, 7 )|1|( 1, 7 )|2" } }
expectedFailures:
    cells:
        ref: "#4315"
        reason: "a list in a point's brackets is an arity error"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-no-default-prop at "<point name=\"P\">($l, 7)</point>"'
            - 'unexpected error cells-no-default-prop at "<vector>($l, 7)</vector>"'
            - 'unexpected error cells-no-default-prop at "<point>($l)</point>"'
            - 'unexpected error cells-arity-mismatch at "<point>($l, $e)</point>"'
            - 'unexpected error cells-unsupported at "<point>(1, $l, $e, 2)</point>"'
            - 'unexpected error cells-no-default-prop at "<point name=\"W\">(<sequence length=\"$n\"/>, 7)</point>"'
            - 'unexpected error cells-no-default-prop at "<vector>(<sequence length=\"$n\"/>, 7)</vector>"'
            - 'unexpected error cells-bad-math at "<point>(<sequence length=\"$n\"/>)</point>"'
            - 'unexpected error cells-arity-mismatch at "<point>(<sequence length=\"$n\"/>, $e)</point>"'
            - 'unexpected error cells-bad-math at "<point>(1, <sequence length=\"$n\"/>, $e, 2)</point>"'
            - "after step 1 (typeMath): shows"
            - 'no info at "$l"'
            - 'no info at "$e"'
            - 'no info at "<sequence length=\"$n\"/>"'
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (reload): shows"
            - "after step 7 (typeMath): shows"
```

```yaml case
name: a sequence written in a math is a blank outside brackets and its items in them, and an extend of the paragraph or of the math shows the same, with each diagnostic once at the source
doenetML: |
    <list name="e" type="math"/>
    <p name="p"><math name="A"><sequence length="0"/> + 1</math>|<math name="B">x <sequence length="0"/> y</math>|<math name="C"><sequence length="0"/> <sequence length="2"/></math>|<math name="D">(<sequence length="0"/>, 7)</math>|<math name="E">$e + 1</math>|<math name="F">[<sequence length="0"/>]</math></p>
    <p name="p2" extend="$p"/>
    <repeat name="r" for="1"><math name="A" extend="$p.A"/></repeat>
expect: { shows: "＿ + 1|x ＿ y|＿ ＿|7|＿ + 1|＿ ＿ + 1|x ＿ y|＿ ＿|7|＿ + 1|＿ ＿ + 1", diagnostics: [{ level: warning, marks: '<sequence length="0"/>' }, { level: warning, marks: '<sequence length="0"/>' }, { level: warning, marks: '<sequence length="0"/>' }, { level: warning, marks: '<sequence length="2"/>' }, { level: warning, marks: '$e' }, { level: info, marks: '<sequence length="0"/>' }] }
expectedFailures:
    cells:
        ref: "#4315"
        reason: "a sequence written in a math beside others is its items, with no warning"
        fails:
            - "after the load: shows"
            - 'no warning at "<sequence length=\"0\"/>"'
            - 'no warning at "<sequence length=\"2\"/>"'
            - 'no info at "<sequence length=\"0\"/>"'
            - 'unexpected error cells-arity-mismatch at "<math name=\"D\">(<sequence length=\"0\"/>, 7)</math>"'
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
        reason: "a list holding a math whose value is a list in a point's brackets is an arity error"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-arity-mismatch at "<point name=\"P\">($l)</point>"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"Q\">($l, 7)</point>"'
            - "after step 1 (drag): Error: no drag for a <_error>"
```

```yaml case
name: brackets written with left and right hold a list's items as the brackets alone do
doenetML: |
    <setup><list name="l" type="math">1 2</list></setup>
    <p><math format="latex">\left\{$l\right\}</math>|<math format="latex">\left\{$l, 7\right\}</math>|<math format="latex">\left[$l\right]</math>|<math format="latex">\left(7, $l\right)</math>|<math format="latex">\left\langle $l \right\rangle</math>|<math format="latex">\left\{<sequence length="2"/>\right\}</math></p>
expect: { shows: "\\{ 1, 2 \\}|\\{ 1, 2, 7 \\}|[ 1, 2 ]|( 7, 1, 2 )|\\langle 1, 2 \\rangle|\\{ 1, 2 \\}" }
expectedFailures:
    cells:
        ref: "#3473"
        reason: "a math read as LaTeX holding a reference is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\{$l\\right\\}</math>"'
            - 'unexpected warning doenet-w0203 at "$l"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\{$l, 7\\right\\}</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left[$l\\right]</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left(7, $l\\right)</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\langle $l \\right\\rangle</'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\{<sequence length=\"2\"/>'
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
expectedFailures:
    cells:
        ref: "#3473, #4315"
        reason: "a math read as LaTeX holding a reference is refused; no info at an empty list"
        fails:
            - "after the load: shows"
            - 'no info at "$l0"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\langle $l3 \\rangle</math>"'
            - 'unexpected warning doenet-w0203 at "$l3"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\langle $l3, 7 \\rangle</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\langle $l3 \\right\\rangle</'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\langle $l3, 7 '
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\langle $l1 \\rangle</math>"'
            - 'unexpected warning doenet-w0203 at "$l1"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\langle $l1, 7 \\rangle</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\langle $l1 \\right\\rangle</'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\langle $l1, 7 '
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\langle $l0 \\rangle</math>"'
            - 'unexpected warning doenet-w0203 at "$l0"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\langle $l0, 7 \\rangle</math>"'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\langle $l0 \\right\\rangle</'
            - 'unexpected error cells-unsupported at "<math format=\"latex\">\\left\\langle $l0, 7 '
            - 'unexpected error cells-arity-mismatch at "<point name=\"P3\">⟨$l3, 7⟩</point>"'
            - 'unexpected error cells-arity-mismatch at "<vector name=\"V3\">⟨$l3, 7⟩</vector>"'
            - 'unexpected error cells-arity-mismatch at "<point name=\"P0\">⟨$l0, 7⟩</point>"'
            - 'unexpected error cells-arity-mismatch at "<vector name=\"V0\">⟨$l0, 7⟩</vector>"'
```

```yaml case
name: a number, a function's formula and a math nested in brackets read an empty list in brackets as no items
doenetML: |
    <setup><list name="l"/></setup>
    <p><number>($l, 7)</number>|<function name="f">{$l, x}</function>|<math>$$f(2)</math>|<math>(<math>($l, 7)</math>, 1)</math></p>
expect: { shows: "7|\\{ x \\}|\\{ 2 \\}|( 7, 1 )" }
expectedFailures:
    cells:
        ref: "#4315, #4681"
        reason: "a number of brackets holding a list is an error; an evaluation in a math is refused"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-bad-math at "<number>($l, 7)</number>"'
            - 'unexpected error cells-unsupported at "<math>$$f(2)</math>"'
```

```yaml case
name: a sequence and a collect of a repeat counted by an input give each bracket their items as the count changes, none with an info at each blank, through reloads
doenetML: |
    <mathInput name="n" prefill="3"/><setup><sequence name="l" length="$n"/><group name="g" hide><repeat for="$s" valueName="v"><math simplify>2$v</math></repeat></group><sequence name="s" length="$n" hide/><collect name="c" from="$g" componentType="math"/></setup>
    <p><math>($l)</math>|<math>[$l]</math>|<math>{$l}</math>|<math>($l, 7)</math>|<math>{$l, 7}</math>|<math>⟨$l⟩</math>|<math>⟨$l, 7⟩</math></p>
    <p><math>($c)</math>|<math>[$c]</math>|<math>{$c}</math>|<math>($c, 7)</math>|<math>{$c, 7}</math>|<math>⟨$c⟩</math>|<math>⟨$c, 7⟩</math></p>
expect: { shows: "[3] ( 1, 2, 3 )|[ 1, 2, 3 ]|\\{ 1, 2, 3 \\}|( 1, 2, 3, 7 )|\\{ 1, 2, 3, 7 \\}|\\langle 1, 2, 3 \\rangle|\\langle 1, 2, 3, 7 \\rangle ( 2, 4, 6 )|[ 2, 4, 6 ]|\\{ 2, 4, 6 \\}|( 2, 4, 6, 7 )|\\{ 2, 4, 6, 7 \\}|\\langle 2, 4, 6 \\rangle|\\langle 2, 4, 6, 7 \\rangle" }
steps:
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }] } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[2] ( 1, 2 )|[ 1, 2 ]|\\{ 1, 2 \\}|( 1, 2, 7 )|\\{ 1, 2, 7 \\}|\\langle 1, 2 \\rangle|\\langle 1, 2, 7 \\rangle ( 2, 4 )|[ 2, 4 ]|\\{ 2, 4 \\}|( 2, 4, 7 )|\\{ 2, 4, 7 \\}|\\langle 2, 4 \\rangle|\\langle 2, 4, 7 \\rangle" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle 2|2|\\{ 2 \\}|( 2, 7 )|\\{ 2, 7 \\}|2|\\langle 2, 7 \\rangle" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }] } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle 2|2|\\{ 2 \\}|( 2, 7 )|\\{ 2, 7 \\}|2|\\langle 2, 7 \\rangle" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }] } }
    - { do: reload, expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }] } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle 2|2|\\{ 2 \\}|( 2, 7 )|\\{ 2, 7 \\}|2|\\langle 2, 7 \\rangle" } }
    - { do: reload, expect: { shows: "[1] 1|1|\\{ 1 \\}|( 1, 7 )|\\{ 1, 7 \\}|1|\\langle 1, 7 \\rangle 2|2|\\{ 2 \\}|( 2, 7 )|\\{ 2, 7 \\}|2|\\langle 2, 7 \\rangle" } }
    - { do: typeMath, name: n, value: "0", expect: { shows: "[0] ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7 ＿|＿|\\{ \\}|7|\\{ 7 \\}|＿|7", diagnostics: [{ level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$l' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }, { level: info, marks: '$c' }] } }
expectedFailures:
    cells:
        ref: "#3847, #4315"
        reason: "a sequence or a collect in brackets has no value"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-no-default-prop at "<math>($l)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>[$l]</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$l}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($l, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$l, 7}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$l⟩</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$l, 7⟩</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($c)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>[$c]</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$c}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>($c, 7)</math>"'
            - 'unexpected error cells-no-default-prop at "<math>{$c, 7}</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$c⟩</math>"'
            - 'unexpected error cells-no-default-prop at "<math>⟨$c, 7⟩</math>"'
            - "after step 1 (typeMath): shows"
            - 'no info at "$l"'
            - 'no info at "$c"'
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (reload): shows"
            - "after step 8 (typeMath): shows"
            - "after step 9 (reload): shows"
            - "after step 10 (typeMath): shows"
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
expectedFailures:
    cells:
        ref: "#3445"
        reason: 'unsupported: a <list type="vector">'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<list type=\"vector\">$P</list>"'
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
  iterations each hold a repeat or a list, and likewise picks;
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
separate entries, also through a list that holds it), #3163 (the cells core: a group holding a
collection, a group of several in a list with a value type, a list holding a group of several in a
list with a value type, and a reference to a group, a repeat or a selection of several in a list,
are an error for another reason, at the `<list>`, `<sort>` or `<shuffle>` or at the reference, not
at each item; a group of text that would split is joined, and a repeat of repeats written in a list
is one item, with no error; an index into, a repeat over, or a shuffle of a list holding a group of
several is an error), #3309 (the cells core: the items after a group that expands to several values
are dropped, with no diagnostic). Open: #2846 (two-dimensional lists: a `<group>` kept whole as one
item).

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
    cells:
        ref: "#3309"
        reason: "joined, and the `3` after the group is dropped, with no error"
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
    cells:
        ref: "#3163"
        reason: "no error: the repeat the group holds is copied as an item"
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
    cells:
        ref: "#3163"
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
    cells:
        ref: "#3309"
        reason: "shows `a, b, c` and drops `d`, with no error"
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
    cells:
        ref: "#3163"
        reason: "one item, with no error"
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
    cells:
        ref: "#3163"
        reason: "an error at the <list>, for another reason: `$s` needs an index"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$s"'
            - 'after the load: unexpected error cells-banned at "<list>$s</list>"'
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
    cells:
        ref: "#3163"
        reason: "an error for another reason: the group has no default prop"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$g"'
            - 'after the load: unexpected error cells-no-default-prop at "<list type=\"point\">$g</list>"'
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
    cells:
        ref: "#3163"
        reason: "an error at the <list>, for another reason: `l` has no default prop"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$l"'
            - 'after the load: unexpected error cells-no-default-prop at "<list type=\"math\">$l</list>"'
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
expectedFailures:
    cells:
        ref: "#4692"
        reason: '`type="content"` is e0099'
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0099 at "type=\"content\""'
```

```yaml case
principle: LISTS-2.3
name: an index into a list holding a group of several reads the group
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><p>$l[1]</p>
expect: { shows: 1 x 1 x }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an error at `$l[1]`: a <group> can't be copied"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$l[1]"'
```

```yaml case
name: a repeat over a list holding a group of several has one iteration, the group
doenetML: <list name="l"><group><math>1</math><math>x</math></group></list><repeat name="r" for="$l" valueName="v"><p>$v</p></repeat><p>$r.numItems</p>
expect: { shows: 1 x 1 x 1 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an error at the <repeat>: its `for` doesn't take a list holding a group"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat name=\"r\" for=\"$l\"'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an error at the <shuffle>, for another reason: `l` has no default prop"
        fails:
            - "after the load (variant 1): shows"
            - 'after the load (variant 1): unexpected error cells-no-default-prop at "<shuffle name=\"s\">$l</shuffle>"'
            - "after the load (variant 2): shows"
            - 'after the load (variant 2): unexpected error cells-no-default-prop at "<shuffle name=\"s\">$l</shuffle>"'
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
    cells:
        ref: "#4273, #3822"
        reason: "a conditional and a repeat among a list's items are each an error at the list (cells-no-default-prop), and typing fails"
        fails:
            - "after the load: shows"
            - "after the load: ptl shows"
            - "after the load: no error"
            - "after the load: unexpected error cells-no-default-prop"
            - 'after the load: unexpected error cells-boxed-referent at "<textInput name=\"tt\" bindValueTo=\"$tl[2]\"/>"'
            - "after step 1 (typeText)"
```

```yaml case
principle: [LISTS-1.3, LISTS-1.2]
name: a list, a select of several and a collect written in a list give their entries one by one, and an entry of a list of texts is a text there
doenetML: |
    <list name="t" type="text">x y</list>
    <p><list name="l3">1 <list>2, 3</list> 4</list> | <list><list type="text">a b</list> c</list> | <list>$t[2] red</list> | <list name="l4"><select numToSelect="2"><option><math>1</math></option><option><math>1</math></option></select> <collect from="$l3" componentType="math"/> 5</list> | $l4.numItems</p>
expect: { shows: "x, y 1, 2, 3, 4 | a, b, c | y, red | 1, 1, 1, 2, 3, 4, 5 | 7" }
expectedFailures:
    cells:
        ref: "#4531"
        reason: "a select of several written in a list is read as a group, an error at the list (e0076)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"l4\"><select numToSelect=\"2\"><'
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
    cells:
        ref: "#4682"
        reason: "the group holding a list and a setup is joined into the list, with no error"
        fails:
            - "after the load: shows"
            - 'no error at "<group><list name=\"a\" type=\"math\">1 2</list><setup><'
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
    cells:
        ref: "#1954"
        reason: "an error: <floor> takes one cell"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<floor>$l</floor>"'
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
    cells:
        ref: "#1954"
        reason: "an error: <floor> takes one cell"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-arity-mismatch at "<floor name=\"f\">$l</floor>"'
```

### LISTS-2.12: `<searchSorted>` and `<indexOf>` give `0` for a target that has no place

**Rule.** `<searchSorted>` gives the place a target would take among the sorted items, and
`<indexOf>` the place of the target among the items, both counted from 1. A target that has no
place gives `0`: for `<indexOf>`, one that isn't among the items; for `<searchSorted>`, one that
takes no part in the ordering, such as a symbol among numbers. A `<searchSorted>` target written in
the DoenetML that can never have a place is a warning at load, at `target`. A target of either tag
that doesn't parse (TYPES-2.6) has one warning, at `target`, the text that causes it: having no
place follows from that one cause (DIAGNOSTICS-2.4).

**Examples.**

| Written                                                                                    | Result                                    |
| ------------------------------------------------------------------------------------------ | ----------------------------------------- |
| `<p><searchSorted target="4">1 3 5</searchSorted> <indexOf target="3">1 3 5</indexOf></p>` | shows `3 2`                               |
| `<p><searchSorted target="x">1 3 5</searchSorted></p>`                                     | shows `0`, with a warning at `target="x"` |
| `<p><indexOf target="x">1 3 5</indexOf></p>`                                               | shows `0`                                 |

**Exceptions.** A `<sort>` of a value that takes no part in the ordering: LISTS-2.5.

**Related.** LISTS-2.5, LISTS-1.2.

**Status.** Known violations: #1965 (`<searchSorted>` gives such a target a place, with no warning:
past the end on the JavaScript core, `1` on the cells core).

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
    cells:
        ref: "#1965"
        reason: "shows 1, with no warning"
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

**Status.** Known violation: #4422 (the cells core refuses a tag made from an entry of a
`<collect>`).

**Cases.**

```yaml case
name: an entry has its source's style and value
doenetML: <list name="l" type="point"><point styleNumber="3">(1,2)</point><point>(3,4)</point></list><p>$l[1].styleNumber $l[1].x</p>
expect:
    shows: "(1, 2), (3, 4) 3 1"
    diagnostics:
        - { level: info, marks: styleNumber="3", code: doenet-i0067 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no `styleNumber` there"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "styleNumber=\"3\""'
            - 'after the load: unexpected error cells-unknown-prop at "$l[1].styleNumber"'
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
        ref: "#3508, #4378"
        reason: "a number's anchor and draggable have no value, and a property after an index into a list whose entry is written as text, or comes from a reference, is too deep"
        fails:
            - "after the load: $nl[1].anchor is"
            - "after the load: $nl[1].draggable is"
            - "after the load: $nl[2].fixed is"
            - "after the load: $nlFixed[1].anchor is"
            - "after the load: $nlFixed[1].fixed is"
            - "after the load: $nlFixed[2].fixed is"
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
expectedFailures:
    cells:
        ref: "#3015"
        reason: "a reference to a collect is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-uncopyable-type at "$ci"'
            - "after step 1 (typeText): shows"
            - 'after step 1 (typeText): unexpected error cells-uncopyable-type at "$ci"'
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
expectedFailures:
    cells:
        ref: "#3846"
        reason: "componentType updateValue is refused: only some tags can be collected"
        fails:
            - 'after the load: unexpected error cells-bad-collect-type at "<collect from=\"$s\" componentType=\"updateValue\"'
            - 'after step 1 (click): Error: "c[1]" does not resolve'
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
    shows: "x b x b 2 (1, 2) x ⟦w0200⟧ b [b] [] [b] false true b [b] []"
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
    cells:
        ref: "#3850"
        reason: "a property after a collect's entry is unknown, and a reference to the collect can't be copied"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$c[1].styleNumber"'
            - 'after the load: unexpected error cells-uncopyable-type at "$ct"'
            - 'after the load: unexpected error cells-unknown-prop at "$ct[1].hidden"'
            - 'after the load: unexpected error cells-uncopyable-type at "$ct2"'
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
expect: { shows: "[1] (1,2)|(0,0), (1,2)|(1,2)" }
steps:
    - { do: typeMath, name: i, value: "2", expect: { shows: "[2] (3,4)|(0,0), (3,4)|(3,4)" } }
expectedFailures:
    cells:
        ref: "#4568, #3949"
        reason: "a bare reference to an entry of a list of points at an index from an input is refused; and the info at an index from an input, decided at compile and kept (#3949)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "$pts[$i]"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "$pts[$i]"'
            - 'after the load: unexpected info doenet-i0054 at "$pts[$i]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$pts[$i]"'
```

```yaml case
name: a sorted or shuffled point has its source's fixed
doenetML: <p><sort name="s"><point fixed>(3,4)</point><point>(1,2)</point></sort> <shuffle name="h"><point fixed>(3,4)</point></shuffle></p><p>$s[1].fixed $s[2].fixed $h[1].fixed</p>
expect: { shows: "(1, 2), (3, 4) (3, 4) false true true" }
expectedFailures:
    cells:
        ref: "#4430"
        reason: "each sorted entry has the fixed of the point written in its place, true false"
        fails:
            - "after the load: shows"
```

```yaml case
principle: [INHERITANCE-1.8, COPIES-1.5]
name: an entry whose own displayDigits follow an input is shown with them in the list and by index, and a copy of it holds its value with them
doenetML: |
    <mathInput name="dd" prefill="6"/>
    <p name="pl"><list name="l" type="math"><math displayDigits="$dd">2.7182818</math> 3.14159265</list></p>
    <p name="pi">$l[1] $l[2]</p>
    <p name="pc"><math name="m" copy="$l[1]"/></p>
expect: { shows: "[6] 2.71828, 3.14 2.71828 3.14 2.71828" }
steps:
    - { do: typeMath, name: dd, value: "2", expect: { showsOf: [ { name: pl, shows: "2.7, 3.14" }, { name: pi, shows: "2.7 3.14" } ] } }
expectedFailures:
    cells:
        ref: "#4277, #4444"
        reason: "the piece and the entries by index are shown unrounded, and the copy of the entry as a <math> is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math name=\"m\" copy=\"$l[1]\"/>"'
            - "after step 1 (typeMath): pi shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<math name=\"m\" copy=\"$l[1]\"/>"'
```
### LISTS-2.6: a list entry is a target as the component it came from is

**Rule.** A list entry such as `$l[2]` stands for the component it came from as a target too: of
a trigger, a label, a `<ref>` or an action. Clicking the component counts as clicking the entry.

**Examples.**

| Written                                                                                                                                                                                                | Result                                    |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------- |
| `<graph><list name="l" type="point"><point name="A">(1,2)</point></list></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$l[1]" target="$n" newValue="$n+1" type="number"/>` | shows `[graph] 0`. Click `A`: `[graph] 1` |

**Related.** LISTS-1.4, ACTIONS-1.4.

**Status.** Holds.

**Cases.**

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
    cells:
        ref: "#4696"
        reason: "a literal index past a fixed end in an attribute is silent"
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
            - "after the load: b shows"
            - 'after the load: no error at "actionName=\"numberClicked\""'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"ca\" target=\"$il[2]\"'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"other\" target=\"$il[2]\"'
            - "after step 1 (click): Error: no click for a <_error>"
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
            - "after the load: b shows"
            - 'after the load: no error at "actionName=\"noSuchAction\""'
            - 'after the load: no error at "actionName=\"numberClicked\""'
            - 'after the load: no error at "actionName=\"moveNumber\""'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"otherType\" target=\"$ml[2]\"'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"otherMove\" target=\"$ml[2]\"'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"mc\" target=\"$ml[2]\"'
            - "after step 1 (click): b shows"
            - 'after step 1 (click): no error at "actionName=\"noSuchAction\""'
            - 'after step 1 (click): no error at "actionName=\"numberClicked\""'
            - 'after step 1 (click): no error at "actionName=\"moveNumber\""'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"otherType\" target=\"$ml[2]\"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"otherMove\" target=\"$ml[2]\"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"mc\" target=\"$ml[2]\"'
            - "after step 2 (click): Error: no click for a <_error>"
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
    cells:
        ref: "#3292, #4696"
        reason: "forObject does not choose an entry's object: the entries take the list's styles in order; and a literal index past a fixed end in an attribute is silent"
        fails:
            - 'after the load: renders lg: entry 1: style.markerColor is "#D4042D", expected "#1f5dff"'
            - 'after the load: renders lg: entry 2: style.markerColor is "#1f5dff", expected "#D4042D"'
            - 'after the load: no error at "$pl[5]"'
```

```yaml case
principle: [legend.for-object, legend.unpaired-labels]
name: a legend's label for an entry of a list drawn only in another graph isn't drawn, with a warning at the label
doenetML: |
    <graph><list name="pl" type="point">(1,2) (3,4)</list></graph>
    <graph>
      <list type="point">(1,2) (3,4)</list>
      <legend name="lg"><label forObject="$pl[2]">elsewhere</label></legend>
    </graph>
expect:
    renders: { lg: { entries: [] } }
    diagnostics:
        - { level: warning, marks: '<label forObject="$pl[2]">elsewhere</label>' }
expectedFailures:
    js:
        ref: "#4707"
        reason: "the label isn't drawn, with no warning"
        fails:
            - 'after the load: no warning at "<label forObject=\"$pl[2]\">elsewhere</label>"'
    cells:
        ref: "#4707, #3292"
        reason: "the label is drawn, with no warning"
        fails:
            - "after the load: renders lg: entries"
            - 'after the load: no warning at "<label forObject=\"$pl[2]\">elsewhere</label>"'
```

```yaml case
principle: [legend.for-object, DIAGNOSTICS-2.7]
name: a legend's label for an entry the list grows to is drawn once the entry is there, with an info while it isn't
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
          diagnostics:
              - { level: info, marks: "$pl[3]" }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info: an index past an end that can change is silent"
        fails:
            - 'after the load: no info at "$pl[3]"'
            - 'after step 2 (click): no info at "$pl[3]"'
    cells:
        ref: "#4697"
        reason: "a list holding a repeatForSequence of points is refused (cells-no-default-prop), so it draws nothing"
        fails:
            - 'after the load: no info at "$pl[3]"'
            - 'after the load: unexpected error cells-no-default-prop at "<list name=\"pl\" type=\"point\"><repeatForSequence'
            - "after step 1 (click): renders lg: entries has 0 entries"
            - 'after step 1 (click): unexpected error cells-no-default-prop at "<list name=\"pl\" type=\"point\"><repeatForSequence'
            - 'after step 2 (click): no info at "$pl[3]"'
            - 'after step 2 (click): unexpected error cells-no-default-prop at "<list name=\"pl\" type=\"point\"><repeatForSequence'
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

**Status.** Known violations: #4657 (the JavaScript core: a list's usual default digits win over
the digits a tag shows of its own, such as a round's, and a `<sort>` or `<shuffle>` takes no display settings), #4658 (the
cells core: a list's usual default digits win over what an entry's value brings, an extend written
in a list keeps its source's settings over the list's, and a sort's or shuffle's settings win over
an item written in it), #3851 (the cells core: a collect's own settings don't fill in its entries'), #4283
(both cores: an extend's display settings override an entry's own), #4277 (the cells core: a list of
maths doesn't give its display settings to its entries), #4278 (the cells core: a hidden list shows
through a reference in another list, and an extend of a list shows its hidden entry).

**Cases.**

```yaml case
name: a hidden entry isn't drawn but counts as a value
doenetML: <list name="l"><number hide>1</number><number>2</number></list><text>$l</text><p>$l[1]</p>
expect: { shows: "2 1, 2" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "$l[1] of a hidden entry is placed as a value, which shows"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no `styleNumber` there"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "styleNumber=\"3\""'
            - 'after the load: unexpected error cells-unknown-prop at "$l[1].styleNumber"'
            - 'after the load: unexpected error cells-unknown-prop at "$l[2].styleNumber"'
```

```yaml case
name: a collect's own hide hides what it shows as the hide changes, while it follows its source
doenetML: |
    <mathInput name="n" prefill="2"/>
    <p><repeatForSequence name="r" length="$n" valueName="v"><math>$v</math></repeatForSequence></p>
    <booleanInput name="h"/>
    <p>c: <collect hide="$h" componentType="math" from="$r"/></p>
expect: { shows: "[2] 1, 2 [false] c: 1, 2" }
steps:
    - { do: setBoolean, name: h, value: true, expect: { shows: "[2] 1, 2 [true] c:" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] 1, 2, 3 [true] c:" } }
    - { do: setBoolean, name: h, value: false, expect: { shows: "[3] 1, 2, 3 [false] c: 1, 2, 3" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[1] 1 [false] c: 1" } }
    - { do: setBoolean, name: h, value: true, expect: { shows: "[1] 1 [true] c:" } }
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
    cells:
        ref: "#3851"
        reason: "the collect's fixed doesn't reach its entries"
        fails:
            - "after step 1 (setBoolean): $c[1].fixed is"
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
expectedFailures:
    cells:
        ref: "#3851"
        reason: "the collect's displayDigits isn't given to its entries: 3.1, 2.72"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#3851"
        reason: "the collect's avoidScientificNotation isn't given to its entries"
        fails:
            - "after the load: shows"
```

```yaml case
principle: INHERITANCE-1.8
name: a list's reading settings act on its pieces and fill in for a math in it, whose own win
doenetML: |
    <p><list>f(x) h(x) a(x)</list>|<list functionSymbols="h">f(x) h(x) a(x)</list>|<list functionSymbols="h a"><math functionSymbols="g">h(x)</math> <math functionSymbols="g">g(x)</math> a(x)</list></p>
    <p><list splitSymbols="false">xy yz</list>|<list splitSymbols="false">xy <math splitSymbols>yz</math> <math>zx</math></list></p>
expect:
    shows: "f(x), h x, a x|f x, h(x), a x|h x, g(x), a(x) \\operatorname{xy}, \\operatorname{yz}|\\operatorname{xy}, y z, \\operatorname{zx}"
expectedFailures:
    cells:
        ref: "#2986"
        reason: "functionSymbols and splitSymbols are unsupported on a list: errors at the list, and its pieces are read without them, with an info that xy is a product"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected info doenet-i0062 at "<list splitSymbols=\"false\">xy yz</list>"'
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
expectedFailures:
    cells:
        ref: "#4278"
        reason: "the hidden list's entries show through its reference, and the hidden boolean too"
        fails:
            - "after the load: shows"
```

```yaml case
principle: [INHERITANCE-1.8, NAMES-1.7]
name: an entry keeps its own display settings where it is read by index, and one reading it takes the list's
doenetML: <p><list name="L" type="number" displayDigits="2"><number displayDigits="5">pi</number><number>$L[1]+1</number></list>|$L[1]|$L[2]</p>
expect: { shows: "3.1416, 4.1|3.1416|4.1" }
expectedFailures:
    cells:
        ref: "#4277"
        reason: "the entry read by index shows with the list's displayDigits, 3.1"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#4658"
        reason: "with no setting on the list, its usual default digits win over the five the referenced math writes: 1.41"
        fails:
            - "after the load: pn shows"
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
expectedFailures:
    cells:
        ref: "#4658"
        reason: "an extend written in the list with no setting of its own keeps its source's displayDigits over the list's: 3.1416"
        fails:
            - "after the load: q shows"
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
    cells:
        ref: "#4658"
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
    cells:
        ref: "#4658, #3015"
        reason: "a bare reference to a repeat and an extend of a repeat are refused; two of its entries show the mathList's usual default digits"
        fails:
            - "after the load: p3 shows"
            - "after the load: p4 shows"
            - "after the load: p5 shows"
            - 'after the load: unexpected error cells-no-default-prop at "<mathList>$r</mathList>"'
            - 'after the load: unexpected error doenet-e0065 at "<mathList extend=\"$r\" />"'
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
    cells:
        ref: "#4658"
        reason: "the sort's displayDigits wins over the one written on the number in it: 2.72"
        fails:
            - "after the load: s shows"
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
    cells:
        ref: "#4277, #4444"
        reason: "the lists of maths are shown unrounded, a copy or an extend of the list of numbers gives an entry the list's displayDecimals over its own displayDigits, and the copies of an entry as a <math> are refused"
        fails:
            - "after the load: cl shows"
            - "after the load: el shows"
            - "after the load: ce shows"
            - "after the load: il shows"
            - "after the load: cs shows"
            - "after the load: es shows"
            - "after the load: cnl shows"
            - "after the load: enl shows"
            - 'after the load: unexpected error cells-unsupported at "<math copy=\"$l[2]\" displayDecimals=\"1\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<math copy=\"$l[2]\"/>"'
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
    cells:
        ref: "#3645, #2957, #4501"
        reason: "the cumulativeSum's displayDigits is dropped, a sum of a tally's counts is NaN, and the warning is at the whole tag"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected warning doenet-w0108 at "<cumulativeSum asList=\"false\">1 2 3</cumulativeSum>"'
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
    cells:
        ref: "#3645, #4444"
        reason: "the cumulativeSum's displayDigits is dropped, and a math made from an entry of it is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<math copy=\"$c[2]\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<math copy=\"$c[2]\"/>"'
            - "after step 2 (setBoolean): shows"
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<math copy=\"$c[2]\"/>"'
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
expectedFailures:
    cells:
        ref: "#3849"
        reason: "a collect of maths, or of the operator, from the section leaves the operator out"
        fails:
            - "after the load: shows"
            - "after step 1 (setBoolean): shows"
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
expectedFailures:
    cells:
        ref: "#3015, #4278"
        reason: "a reference to a collect is refused, and a choice counts the hidden entry"
        fails:
            - "after the load: shows"
            - "after the load: $c2.text is"
            - 'after the load: unexpected error cells-uncopyable-type at "$cr"'
            - "after step 1 (setBoolean): shows"
            - "after step 1 (setBoolean): $c1.text is"
            - "after step 1 (setBoolean): $c2.text is"
            - "after step 1 (setBoolean): $c4.text is"
            - 'after step 1 (setBoolean): unexpected error cells-uncopyable-type at "$cr"'
            - "after step 2 (setBoolean): shows"
            - 'after step 2 (setBoolean): unexpected error cells-uncopyable-type at "$cr"'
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
expectedFailures:
    cells:
        ref: "#2982, #3015, #4278"
        reason: "hide on a group, a list or a sampler is unsupported, a reference to a collect or a repeat is refused, and a choice counts hidden content"
        fails:
            - "after the load: shows"
            - "after the load: $ch1.text is"
            - "after the load: $ch2.text is"
            - "after the load: $ch3.text is"
            - "after the load: $ch4.text is"
            - "after the load: $ch6.text is"
            - "after the load: $ch7.text is"
            - "after the load: $ch8.text is"
            - "after the load: $ch9.text is"
            - "after the load: $ch10.text is"
            - "after the load: $ch11.text is"
            - "after the load: $ch12.text is"
            - "after the load: $ch13.text is"
            - "after the load: $ch14.text is"
            - "after the load: $ch15.text is"
            - "after the load: $ch16.text is"
            - "after the load: $ch17.text is"
            - "after the load: $ch18.text is"
            - "after the load: $ch19.text is"
            - "after the load: $ch20.text is"
            - "after the load: $ch21.text is"
            - "after the load: $ch22.text is"
            - 'after the load: unexpected warning cells-unsupported at "<p>4: $g r</p>"'
            - 'after the load: unexpected error cells-uncopyable-type at "$c"'
            - 'after the load: unexpected error cells-arity-mismatch at "<choice name=\"ch18\"><pointList hide>(1,2)</pointList> r</choice>"'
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
    <p>14: <sort name="m14"><group hide><numberList>1</numberList></group><math>2</math></sort></p><p>$m14[1]|$m14|$g14|$m14[1].hide $m14[1].hidden</p><group name="g14">$m14</group><choiceInput><choice name="ch14"><sort><group hide><numberList>1</numberList></group><math>2</math></sort></choice></choiceInput>
    <p>15: <sort name="m15"><numberList hide>1</numberList><math>2</math></sort></p><p>$m15[1]|$m15|$g15|$m15[1].hide $m15[1].hidden</p><group name="g15">$m15</group><choiceInput><choice name="ch15"><sort><numberList hide>1</numberList><math>2</math></sort></choice></choiceInput>
expect:
    shows: "1: rq|r|r|false truer[] 2: 21|2|2|false true2[] 3: rq|r|r|false truer[] 4: 31|3|3|false true3[] 5: 21|2|2|false true2[] 6: 1|||false true[] 7: rq|r|r|false truer[] 8: 21|2|2|false true2[] 9: 21|2|2|false true2[] 10: 21|2|2|false true2[] 14: 21|2|2|false true2[] 15: 21|2|2|false true2[]"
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
        - { level: warning, marks: '<numberList>1</numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList>1</numberList>', code: doenet-w0267 }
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
        - { ref: $ch14.text, value: "2" }
        - { ref: $ch15.text, value: "2" }
expectedFailures:
    cells:
        ref: "#2982, #4178, #4278"
        reason: "hide on a group is unsupported, a property after an index is unknown, and hidden content in a list or sort is drawn"
        fails:
            - "after the load: shows"
            - "after the load: $ch1.text is"
            - "after the load: $ch2.text is"
            - "after the load: $ch3.text is"
            - "after the load: $ch4.text is"
            - "after the load: $ch5.text is"
            - "after the load: $ch6.text is"
            - "after the load: $ch7.text is"
            - "after the load: $ch8.text is"
            - "after the load: $ch9.text is"
            - "after the load: $ch10.text is"
            - "after the load: $ch14.text is"
            - "after the load: $ch15.text is"
            - 'after the load: unexpected warning cells-unsupported at "<p>$m1[1]|$m1|$g1|$m1[1].hide $m1[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m1[1].hidden"'
            - 'after the load: unexpected warning cells-unsupported at "<p>$m2[1]|$m2|$g2|$m2[1].hide $m2[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m2[1].hidden"'
            - 'after the load: unexpected error cells-no-default-prop at "<textList name=\"m3\"><collect hide componentType=\"text\" '
            - 'after the load: unexpected error cells-boxed-referent at "<p>$m3[1]|$m3|$g3|$m3[1].hide $m3[1].hidden</p>"'
            - 'after the load: unexpected error cells-no-default-prop at "<textList><collect hide componentType=\"text\" from=\"$s\"/>'
            - 'after the load: unexpected warning cells-unsupported at "<p>$m4[1]|$m4|$g4|$m4[1].hide $m4[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m4[1].hidden"'
            - 'after the load: unexpected warning cells-unsupported at "<p>$m5[1]|$m5|$g5|$m5[1].hide $m5[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m5[1].hidden"'
            - 'after the load: unexpected warning cells-unsupported at "<p>$m6[1]|$m6|$g6|$m6[1].hide $m6[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m6[1].hidden"'
            - 'after the load: unexpected warning cells-unsupported at "<p>$m7[1]|$m7|$g7|$m7[1].hide $m7[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m7[1].hidden"'
            - 'after the load: unexpected warning cells-unsupported at "<p>$m8[1]|$m8|$g8|$m8[1].hide $m8[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m8[1].hidden"'
            - 'after the load: unexpected error cells-no-default-prop at "<sort name=\"m9\"><repeatForSequence length=\"1\" hide><'
            - 'after the load: unexpected error cells-boxed-referent at "<p>$m9[1]|$m9|$g9|$m9[1].hide $m9[1].hidden</p>"'
            - 'after the load: unexpected error cells-no-default-prop at "<sort><repeatForSequence length=\"1\" hide><number>1</'
            - 'after the load: unexpected warning cells-unsupported at "<p>$m10[1]|$m10|$g10|$m10[1].hide $m10[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m10[1].hidden"'
            - 'after the load: unexpected error cells-list-of-lists at "<group hide><numberList>1</numberList></group>"'
            - 'after the load: unexpected warning cells-unsupported at "<p>$m14[1]|$m14|$g14|$m14[1].hide $m14[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m14[1].hidden"'
            - 'after the load: unexpected warning cells-unsupported at "<p>$m15[1]|$m15|$g15|$m15[1].hide $m15[1].hidden</p>"'
            - 'after the load: unexpected error cells-unknown-prop at "$m15[1].hidden"'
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
        ref: "#2982, #4178"
        reason: "hide on a group is unsupported, and a hidden item of a shuffle is drawn"
        fails:
            - "after the load (variant 2): shows"
            - "after the load (variant 2): $ch11.text is"
            - 'after the load (variant 2): unexpected warning cells-unsupported at "<p>$m11[1]|$m11|$g11|$m11[1].hide $m11[1].hidden</p>"'
            - 'after the load (variant 2): unexpected error cells-unknown-prop at "$m11[1].hidden"'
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
        ref: "#2982, #4178"
        reason: "a hidden item of a shuffle is drawn"
        fails:
            - "after the load (variant 2): shows"
            - "after the load (variant 2): $ch12.text is"
            - 'after the load (variant 2): unexpected error cells-no-default-prop at "<shuffle name=\"m12\"><repeatForSequence length=\"1\" hide><'
            - 'after the load (variant 2): unexpected error cells-boxed-referent at "<p>$m12[1]|$m12|$g12|$m12[1].hide $m12[1].hidden</p>"'
            - 'after the load (variant 2): unexpected error cells-no-default-prop at "<shuffle><repeatForSequence length=\"1\" hide><number>1</'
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
expectedFailures:
    cells:
        ref: "#2982, #4178"
        reason: "hide on a group is unsupported, and a hidden item of a shuffle is drawn"
        fails:
            - "after the load (variant 2): shows"
            - "after the load (variant 2): $ch13.text is"
            - 'after the load (variant 2): unexpected warning cells-unsupported at "<p>$m13[1]|$m13|$g13|$m13[1].hide $m13[1].hidden</p>"'
            - 'after the load (variant 2): unexpected error cells-unknown-prop at "$m13[1].hidden"'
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
        ref: "#2982, #4178"
        reason: "an entry has no hidden, and a hidden item of a shuffle is drawn"
        fails:
            - "after the load (variant 2): shows"
            - "after the load (variant 2): $ch16.text is"
            - 'after the load (variant 2): unexpected warning cells-unsupported at "<p>$m16[1]|$m16|$g16|$m16[1].hide $m16[1].hidden</p>"'
            - 'after the load (variant 2): unexpected error cells-unknown-prop at "$m16[1].hidden"'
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
expectedFailures:
    cells:
        ref: "#4278"
        reason: "a copy or extend of a list shows the hidden list nested in it"
        fails:
            - "after the load: shows"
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
expectedFailures:
    cells:
        ref: "#2982"
        reason: "hide on a group is unsupported, so the hidden items are drawn"
        fails:
            - "after step 1 (setBoolean): shows"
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
expectedFailures:
    cells:
        ref: "#2982"
        reason: "hide on a group is unsupported, so the hidden items are drawn"
        fails:
            - "after step 1 (setBoolean): shows"
            - "after step 1 (setBoolean): $ch.text is"
            - "after step 2 (typeMath): shows"
            - "after step 2 (typeMath): $ch.text is"
            - "after step 3 (reload): shows"
            - "after step 3 (reload): $ch.text is"
            - "after step 4 (typeMath): shows"
            - "after step 4 (typeMath): $ch.text is"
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "$l[1].hide is the entry's own, but there is no hidden property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$l[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l[2].hidden"'
```

```yaml case
name: a hidden list doesn't set its entries' hide
doenetML: <list name="l" hide><math>x</math><math>y</math></list><p>$l[1].hide $l[1].hidden</p>
expect: { shows: false true }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "$l[1].hide is the entry's own, but there is no hidden property"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$l[1].hidden"'
```

```yaml case
name: a generated entry's hide is false
doenetML: <sequence name="s" from="1" to="2"/><p>$s[1].hide</p>
expect:
    shows: "1, 2 false"
    references:
        - { ref: "$s[1].hidden", value: false }
expectedFailures:
    cells:
        ref: "#4378"
        reason: "a property after an index is refused as too deep"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-path-too-deep at "$s[1].hide"'
            - "after the load: $s[1].hidden is"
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
expectedFailures:
    cells:
        ref: "#2982, #4278, #3445"
        reason: "an entry has no hidden, an interval no hide, a list of vectors is unsupported, and a reference to the list, or an index into it, shows the hidden entry"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$l1[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l1[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l2[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l2[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l3[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l3[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l4[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l4[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l5[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l5[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l5.hide"'
            - 'after the load: unexpected error cells-unknown-prop at "$l6[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l6[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l7[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l7[2].hidden"'
            - 'after the load: unexpected error cells-unsupported at "<vectorList name=\"l8\"><vector hide>(1,2)</vector><vector>('
            - 'after the load: unexpected error cells-unknown-prop at "$l8[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l8[2].hidden"'
```

```yaml case
principle: LISTS-1.5
name: a hidden entry reached through a reference, a sort, a group or a list written in a typed list isn't drawn, and keeps its hide and its place
doenetML: |
    <setup><math name="h9a" hide>1</math><math name="h9b">2</math></setup><p>9: <mathList name="l9">$h9a $h9b</mathList></p><p>$l9</p><p>$l9[1] $l9[2]</p><p>$l9[1].hide $l9[1].hidden $l9[2].hide $l9[2].hidden $l9.hide <math>($l9)</math></p>
    <p>10: <numberList name="l10"><sort><number hide>1</number><number>2</number></sort></numberList></p><p>$l10</p><p>$l10[1] $l10[2]</p><p>$l10[1].hide $l10[1].hidden $l10[2].hide $l10[2].hidden $l10.hide <math>($l10)</math></p>
    <p>11: <numberList name="l11"><group><number hide>1</number><number>2</number></group></numberList></p><p>$l11</p><p>$l11[1] $l11[2]</p><p>$l11[1].hide $l11[1].hidden $l11[2].hide $l11[2].hidden $l11.hide <math>($l11)</math></p>
    <p>12: <mathList name="l12"><mathList><math hide>1</math></mathList><math>2</math></mathList></p><p>$l12</p><p>$l12[1] $l12[2]</p><p>$l12[1].hide $l12[1].hidden $l12[2].hide $l12[2].hidden $l12.hide <math>($l12)</math></p>
expect:
    shows: "9: 22 2true true false false false ( 1, 2 ) 10: 22 2true true false false false ( 1, 2 ) 11: 22 2true true false false false ( 1, 2 ) 12: 22 2true true false false false ( 1, 2 )"
    diagnostics:
        - { level: warning, marks: '<mathList name="l9">$h9a $h9b</mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList name="l10"><sort><number hide>1</number><number>2</number></sort></numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<numberList name="l11"><group><number hide>1</number><number>2</number></group></numberList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList name="l12"><mathList><math hide>1</math></mathList><math>2</math></mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList><math hide>1</math></mathList>', code: doenet-w0267 }
expectedFailures:
    cells:
        ref: "#2982, #4378, #4278"
        reason: "a property after an index is refused or unknown, a group of several in a list is an error, and a reference to the list shows the hidden entry"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-path-too-deep at "$l9[1].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l9[1].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$l9[2].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l9[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l10[1].hide"'
            - 'after the load: unexpected error cells-unknown-prop at "$l10[1].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$l10[2].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l10[2].hidden"'
            - 'after the load: unexpected error cells-list-of-lists at "<group><number hide>1</number><number>2</number></group>"'
            - 'after the load: unexpected error cells-bad-index at "$l11[2]"'
            - 'after the load: unexpected error cells-unknown-prop at "$l11[1].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$l11[2].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l11[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l12[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l12[2].hidden"'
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
expectedFailures:
    cells:
        ref: "#2982, #4378, #3015, #4278"
        reason: "an entry has no hidden, a reference to a collect is refused, and a reference to a sort or copy of a list shows the hidden entry"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$l13[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l13[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l13.hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l14[1].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l14[1].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$l14[2].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l14[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l14.hide"'
            - 'after the load: unexpected error cells-uncopyable-type at "$l15"'
            - 'after the load: unexpected error cells-unknown-prop at "$l15[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l15[2].hidden"'
            - 'after the load: unexpected error cells-no-default-prop at "<math>($l15)</math>"'
            - 'after the load: unexpected error cells-uncopyable-type at "$l16"'
            - 'after the load: unexpected error cells-unknown-prop at "$l16[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$l16[2].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$l17[1].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l17[1].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$l17[2].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l17[2].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$l18[1].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l18[1].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$l18[2].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$l18[2].hidden"'
```

```yaml case
principle: [LISTS-1.5, INHERITANCE-2.4]
name: an entry of a hidden list, sort or collect is shown by reference; its hide is its source's, and hidden counts the list
doenetML: |
    <section name="s"><number>1</number><number>2</number></section>
    <p>A <list name="ml" type="math" hide>1 2</list><sort name="st" hide>2 1</sort><collect name="c" hide from="$s" componentType="number"/></p>
    <p>$ml[1] $st[1] $c[1]|$ml[1].hide $ml[1].hidden $st[1].hide $st[1].hidden $c[1].hide $c[1].hidden $c[2].hide</p>
expect: { shows: "1 2 A 1 1 1|false true false true false true false" }
expectedFailures:
    cells:
        ref: "#4378, #2982"
        reason: "a property after an index into a list or a sort is refused, and an entry of a collect has no hidden"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-path-too-deep at "$ml[1].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$ml[1].hidden"'
            - 'after the load: unexpected error cells-path-too-deep at "$st[1].hide"'
            - 'after the load: unexpected error cells-path-too-deep at "$st[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$c[1].hidden"'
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
expectedFailures:
    cells:
        ref: "#2982, #4502"
        reason: "a property after an index into a sort holding a list is asked of the list, and an entry has no hidden"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unknown-prop at "$s[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$s[2].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$s[3].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$s[1].value"'
            - 'after the load: unexpected error cells-unknown-prop at "$s[2].text"'
            - 'after the load: unexpected error cells-path-too-deep at "$s[4].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$sh[1].hidden"'
            - 'after the load: unexpected error cells-unknown-prop at "$sh[2].hidden"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$s[1].hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$s[2].hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$s[3].hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$s[1].value"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$s[2].text"'
            - 'after step 1 (setBoolean): unexpected error cells-path-too-deep at "$s[4].hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$sh[1].hidden"'
            - 'after step 1 (setBoolean): unexpected error cells-unknown-prop at "$sh[2].hidden"'
```

## Tier 3

- **The typed list tags** (`<mathList>`, `<numberList>`, `<textList>`, `<booleanList>`,
  `<pointList>`, `<vectorList>`, `<intervalList>`, `<tupleList>`) are being phased out (#2678): the
  converter (#2457) rewrites each to a `<list>`, writing `type` only where the default differs, and
  a `<group asList>` sorted, shuffled or indexed as a list to a `<list>`. Until then each acts as a
  `<list>` of its type, with these differences: it keeps `numComponents` (and `numPoints`,
  `numVectors`, `numValues`, `numIntervals`) beside `numItems`, names that go with the tags
  (LISTS-2.3); it reads a `<group>`'s components as
  its items, where a `<list>` takes a group of several as one item (PLACEMENT's Tier 3); a
  `<tupleList>` checks that each piece is in brackets. A typed list's own entry brackets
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
- LISTS-2.6: a case's `click` names a component, so it can't click a list entry as it is drawn.
