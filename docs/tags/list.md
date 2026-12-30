# `<list>`

A list's `maxNumber`, and the typed list tags written in place of a `<list>`. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

Almost everything a list does is the principles': `<list>` is the one tag for a list, and its type
is decided at load (LISTS-1.8, LISTS-2.8); its items are found, typed and compared by one rule
(LISTS-2.5); it shows, is read and is indexed as its entries (LISTS-1.1, LISTS-1.2); `numItems` is
its own (LISTS-1.3, LISTS-2.3); its display settings reach its entries (INHERITANCE-1.8); a copy
of it follows COPIES. This spec states what `maxNumber` does, and what the typed list tags add.

## The typed list tags

### list.typed-tags: the typed list tags (`<numberList>`, `<mathList>`, …) are a `<list>` of their type

**Statement.** The typed list tags `<numberList>`, `<mathList>`, `<textList>`, `<booleanList>`,
`<pointList>`, `<vectorList>`, `<intervalList>` and `<tupleList>` are being phased out (#2678).
Each is read as a `<list>` of its type (`type="number"`, `"math"`, `"text"`, `"boolean"`, `"point"`,
`"vector"` or `"interval"`; a `<tupleList>` is a `<list type="math">`), with a deprecation warning
at the tag. Everything a `<list>` of that type does, it does: its items may be references, values
written in it, or the values an operator, a sampler or a repeat makes; its entries are read by
index, a computed one included, in a formula; `displayDecimals` and the other display settings reach
its entries, and an entry's own win (LISTS-1.5); a `<math>` with a comma among its items is an error
there, and the list shows the rest (LISTS-1.7, LISTS-2.1); a `<conditionalContent>` among its items
stands for the case it shows (CHOICES-1.8), but one whose case shows several components (or text the
list would split), like a repeat whose iterations each make several, is one item that isn't of the
list's type, an error at load at the `<conditionalContent>` or the repeat: the item shows `＿`
and the box follows the list (LISTS-2.5, LISTS-2.11). A diagnostic names the tag as written
(`<mathList>`, not `<list>`), as DIAGNOSTICS-2.3 asks. Written instead around whole lists, a
`<conditionalContent>` shows the list of the case it shows. `copy` and `copyWithState` copy a typed
list as they copy a list. A typed list tag written with `extend` is read as `<list extend>`: it takes
its source's type, not its own (REFERENCES-1.9), with the deprecation warning. Written with `copy`,
it is `<list type="…" copy>`, a list of its type made from its source's entries (LISTS-2.5). A `<group>`
of one among its items stands for what it holds (LISTS-2.4), and a group of several components, of a
list, or of text the list would split, is an error at the group (LISTS-2.11). LISTS's Tier 3 has the
differences that stay until the converter (#2457), such as `numComponents` beside `numItems`.

```yaml case
name: a numberList's items are references and values, read by a computed index in a formula
doenetML: |
    <number name="a">3</number><numberList name="l">$a 5 7</numberList><number name="i">2</number>
    <p>$l[$i] <number>2$l[1] + $l[$i]</number> $l.numItems</p>
expect:
    shows: "3 3, 5, 7 2 5 11 3"
    diagnostics:
        - { level: warning, marks: <numberList name="l">$a 5 7</numberList> }
```

```yaml case
name: the values operators make are items
doenetML: |
    <numberList name="l"><sum>1 2</sum><min>4 2</min><max>4 2</max><median>1 3 5</median><round>2.6</round><indexOf target="3">1 3</indexOf><number>7</number></numberList>
expect:
    shows: "3, 2, 4, 3, 3, 2, 7"
    diagnostics:
        - level: warning
          marks: <numberList name="l"><sum>1 2</sum><min>4 2</min><max>4 2</max><median>1 3 5</median><round>2.6</round><indexOf target="3">1 3</indexOf><number>7</number></numberList>
```

```yaml case
principle: [INHERITANCE-1.8, LISTS-1.4]
name: displayDecimals reaches the entries, and an entry read elsewhere
doenetML: |
    <numberList name="l" displayDecimals="2">1.23456 2 1/3</numberList><p>$l[1] $l[3]</p>
    <numberList displayDecimals="1"><number>3.14159</number><sum>0.1 0.2</sum></numberList>
expect:
    shows: "1.23, 2, 0.33 1.23 0.33 3.1, 0.3"
    diagnostics:
        - { level: warning, marks: <numberList name="l" displayDecimals="2">1.23456 2 1/3</numberList> }
        - { level: warning, marks: <numberList displayDecimals="1"><number>3.14159</number><sum>0.1 0.2</sum></numberList> }
```

```yaml case
name: the values a repeat makes are items, and follow its count
doenetML: |
    <mathInput name="n" prefill="2"/>
    <numberList name="l"><repeatForSequence length="$n" valueName="v"><number>$v^2</number></repeatForSequence></numberList>
    <p>$l[2] $l.numItems</p>
expect:
    shows: "[2] 1, 4 4 2"
    diagnostics:
        - { level: warning, marks: '<numberList name="l"><repeatForSequence length="$n" valueName="v"><number>$v^2</number></repeatForSequence></numberList>' }
        - { level: info, marks: '$l[2]' }
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          shows: "[3] 1, 4, 9 4 3"
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$l[2]"'
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#5180, #3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "$l[2]"'
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a sampler's values are items
doenetML: |
    <numberList name="l"><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="40 30 30" numDraws="30"/></numberList>
    <p>$l.numItems <sum>$l</sum></p>
expect:
    shows: "«a» 3 30"
    diagnostics:
        - level: warning
          marks: <numberList name="l"><sampleMultivariateRandomNumber type="hypergeometric" numInCategories="40 30 30" numDraws="30"/></numberList>
```

```yaml case
principle: [COPIES-1.1, COPIES-1.3]
name: copy and copyWithState copy it as they copy a list
doenetML: |
    <numberList name="l">1 2 3</numberList><numberList name="c" copy="$l"/><numberList name="w" copyWithState="$l"/>
    <p>$c[2] $w[3]</p>
expect:
    shows: "1, 2, 3 1, 2, 3 1, 2, 3 2 3"
    diagnostics:
        - { level: warning, marks: <numberList name="l">1 2 3</numberList> }
        - { level: warning, marks: <numberList name="c" copy="$l"/> }
        - { level: warning, marks: <numberList name="w" copyWithState="$l"/> }
```

```yaml case
principle: [REFERENCES-1.9, REFERENCES-1.5]
name: an extend by a typed list tag of another type takes its source's type, and a copy is a list of its own type
doenetML: |
    <list name="ml" type="math" displayDigits="5" fixed>1.23456789 2</list>
    <list name="m2" type="math">x+1 2</list>
    <p name="q"><textList name="e" extend="$ml"/>|<textList name="e2" extend="$m2"/>|<textList name="c2" copy="$m2"/>|$e.fixed</p>
expect:
    showsOf: [{ name: q, shows: "1.2346, 2|x + 1, 2|x + 1, 2|true" }]
    references:
        - { ref: "$e2[1]", value: "x+1" }
    diagnostics:
        - { level: warning, marks: '<textList name="e" extend="$ml"/>', code: doenet-w0267 }
        - { level: warning, marks: '<textList name="e2" extend="$m2"/>', code: doenet-w0267 }
        - { level: warning, marks: '<textList name="c2" copy="$m2"/>', code: doenet-w0267 }
expectedFailures:
    cells:
        ref: "#4766, #4767"
        reason: "the extend of the list of maths shows 0, 1; a copy by a typed list tag of another type is an error (e0065)"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error doenet-e0065 at "<textList name=\"c2\" copy=\"$m2\"/>"'
```

```yaml case
principle: COPIES-1.3
name: a copyWithState keeps a selection's draws among the items
doenetML: |
    <setup><numberList name="l"><selectFromSequence numToSelect="3" length="100"/></numberList><numberList name="w" copyWithState="$l"/></setup>
    <p>|$l|$w|</p>
expect:
    shows: "|«a»|«a»|"
    diagnostics:
        - { level: warning, marks: <numberList name="l"><selectFromSequence numToSelect="3" length="100"/></numberList> }
        - { level: warning, marks: <numberList name="w" copyWithState="$l"/> }
```

```yaml case
name: a typed list tag reads a group of one as what it holds, and a piece beside an interval as an interval
doenetML: |
    <p><intervalList>(1,2) <interval>[3,4)</interval></intervalList></p>
    <p><intervalList>(1,2) <group>[3,4]</group></intervalList></p>
    <p><mathList><group><math>x</math></group> 8</mathList></p>
expect:
    shows: "(1, 2), [3, 4)\n(1, 2), [3, 4]\nx, 8"
    diagnostics:
        - { level: warning, marks: "<intervalList>(1,2) <interval>[3,4)</interval></intervalList>", code: doenet-w0267 }
        - { level: warning, marks: "<intervalList>(1,2) <group>[3,4]</group></intervalList>", code: doenet-w0267 }
        - { level: warning, marks: "<mathList><group><math>x</math></group> 8</mathList>", code: doenet-w0267 }
expectedFailures:
    cells:
        ref: "#4443"
        reason: "a group among a list's pieces is an error at the list (cells-no-default-prop)"
        fails:
            - "after the load: shows"
            - "after the load: unexpected error cells-no-default-prop"
```

```yaml case
principle: LISTS-2.11
name: a group of several, or of text the list would split, in a typed list tag is an error at the group, written there or by reference
doenetML: |
    <group name="g"><math>1</math><math>x</math></group>
    <p><numberList>5 <group>6 7</group> 8</numberList></p>
    <p><booleanList>true <group>false true</group></booleanList></p>
    <p><numberList><group><number>1</number><number>2</number></group> 5</numberList></p>
    <p><mathList>$g y</mathList></p>
expect:
    shows: "1 x\n5, ＿, 8 ⟦⟧\ntrue, ＿ ⟦⟧\n＿, 5 ⟦⟧\n＿, y ⟦⟧"
    diagnostics:
        - { level: warning, marks: "<numberList>5 <group>6 7</group> 8</numberList>", code: doenet-w0267 }
        - { level: error, marks: "<group>6 7</group>" }
        - { level: warning, marks: "<booleanList>true <group>false true</group></booleanList>", code: doenet-w0267 }
        - { level: error, marks: "<group>false true</group>" }
        - { level: warning, marks: "<numberList><group><number>1</number><number>2</number></group> 5</numberList>", code: doenet-w0267 }
        - { level: error, marks: "<group><number>1</number><number>2</number></group>" }
        - { level: warning, marks: "<mathList>$g y</mathList>", code: doenet-w0267 }
        - { level: error, marks: $g }
expectedFailures:
    js:
        ref: "#2847"
        reason: "the group's components, and its pieces of text, are read as items, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<group>6 7</group>"'
            - 'after the load: no error at "<group>false true</group>"'
            - 'after the load: no error at "<group><number>1</number><number>2</number></group>"'
            - 'after the load: no error at "$g"'
```

```yaml case
principle: COPIES-1.1
# Three draws from 1000 in order: the same three again by chance is negligible.
name: a copy draws a selection among the items again
variants: [1, 2]
doenetML: |
    <setup><numberList name="l"><selectFromSequence numToSelect="3" length="1000"/></numberList><numberList name="c" copy="$l"/></setup>
    <p>|$l|$c|</p>
expect:
    shows: "|«a»|«≠a»|"
    diagnostics:
        - { level: warning, marks: <numberList name="l"><selectFromSequence numToSelect="3" length="1000"/></numberList> }
        - { level: warning, marks: <numberList name="c" copy="$l"/> }
```

```yaml case
name: a mathList and a textList are lists of maths and of texts
doenetML: |
    <math name="z">z</math><text name="a">hi</text>
    <mathList name="m">x y+1 $z</mathList><textList name="t">$a there</textList>
    <p>$m[2] $t[1] $t.numItems</p>
expect:
    shows: "z hi x, y + 1, z hi, there y + 1 hi 2"
    diagnostics:
        - { level: warning, marks: <mathList name="m">x y+1 $z</mathList> }
        - { level: warning, marks: <textList name="t">$a there</textList> }
```

```yaml case
name: a booleanList, a pointList, a vectorList, an intervalList and a tupleList are lists of their types
doenetML: |
    <p><booleanList>true false</booleanList> | <list type="boolean">true false</list></p>
    <p><pointList name="pl">(1,2) <point>(3,4)</point></pointList> $pl[2].x | <list type="point">(1,2) (3,4)</list></p>
    <p><vectorList>(1,2) (3,4)</vectorList> | <list type="vector">(1,2) (3,4)</list></p>
    <p><intervalList>[1,2) (3,4]</intervalList> | <list type="interval">[1,2) (3,4]</list></p>
    <p><tupleList>(1,2) (3,4)</tupleList> | <list type="math">(1,2) (3,4)</list></p>
expect:
    shows: "true, false | true, false\n( 1, 2 ), ( 3, 4 ) 3 | ( 1, 2 ), ( 3, 4 )\n( 1, 2 ), ( 3, 4 ) | ( 1, 2 ), ( 3, 4 )\n[ 1, 2 ), ( 3, 4 ] | [ 1, 2 ), ( 3, 4 ]\n( 1, 2 ), ( 3, 4 ) | ( 1, 2 ), ( 3, 4 )"
    diagnostics:
        - { level: warning, marks: <booleanList>true false</booleanList>, code: doenet-w0267 }
        - { level: warning, marks: "<pointList name=\"pl\">(1,2) <point>(3,4)</point></pointList>", code: doenet-w0267 }
        - { level: warning, marks: "<vectorList>(1,2) (3,4)</vectorList>", code: doenet-w0267 }
        - { level: warning, marks: "<intervalList>[1,2) (3,4]</intervalList>", code: doenet-w0267 }
        - { level: warning, marks: "<tupleList>(1,2) (3,4)</tupleList>", code: doenet-w0267 }
```

```yaml case
principle: CHOICES-1.8
name: a conditional among the items stands for the case it shows
doenetML: |
    <booleanInput name="b"/>
    <numberList name="l"><conditionalContent><case condition="$b"><number>1</number></case><else><number>2</number></else></conditionalContent><number>5</number></numberList>
expect:
    shows: "[false] 2, 5"
    diagnostics:
        - level: warning
          marks: <numberList name="l"><conditionalContent><case condition="$b"><number>1</number></case><else><number>2</number></else></conditionalContent><number>5</number></numberList>
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] 1, 5"
          diagnostics:
              - level: warning
                marks: <numberList name="l"><conditionalContent><case condition="$b"><number>1</number></case><else><number>2</number></else></conditionalContent><number>5</number></numberList>
```

```yaml case
principle: [LISTS-1.7, LISTS-2.1, DIAGNOSTICS-2.5]
name: a math with a comma among the items is an error there, and the list shows the rest
doenetML: |
    <p name="p"><mathList><math>1,2</math><math>3</math></mathList></p>
    <p name="q">rest</p>
expect:
    showsOf:
        - { name: p, shows: "＿, 3 ⟦e0098⟧" }
        - { name: q, shows: "rest" }
    diagnostics:
        - { level: warning, marks: "<mathList><math>1,2</math><math>3</math></mathList>" }
        - { level: error, marks: "<math>1,2</math>", quotes: ["<list>1,"], code: doenet-e0098 }
expectedFailures:
    js:
        ref: "#2857"
        reason: "the error box takes the item's place, with no ＿ and no comma: ⟦e0098⟧3"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#4280"
        reason: "the error marks the whole list, which shows only an error box"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<math>1,2</math>"'
            - 'after the load: unexpected error doenet-e0098 at "<mathList><math>1,2</math><math>3</math></mathList>"'
```

```yaml case
principle: [LISTS-2.5, LISTS-2.11]
name: a conditional with a case of several among the items is an error at it
doenetML: |
    <booleanInput name="b"/>
    <textList><conditionalContent><case condition="$b"><text>a</text><text>b</text></case><else><text>c</text><text>d</text><text>e</text></else></conditionalContent></textList><p>f</p>
expect:
    shows: "[false] ＿ ⟦⟧ f"
    diagnostics:
        - level: warning
          marks: <textList><conditionalContent><case condition="$b"><text>a</text><text>b</text></case><else><text>c</text><text>d</text><text>e</text></else></conditionalContent></textList>
        - level: error
          marks: <conditionalContent><case condition="$b"><text>a</text><text>b</text></case><else><text>c</text><text>d</text><text>e</text></else></conditionalContent>
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] ＿ ⟦⟧ f"
          diagnostics:
              - level: warning
                marks: <textList><conditionalContent><case condition="$b"><text>a</text><text>b</text></case><else><text>c</text><text>d</text><text>e</text></else></conditionalContent></textList>
              - level: error
                marks: <conditionalContent><case condition="$b"><text>a</text><text>b</text></case><else><text>c</text><text>d</text><text>e</text></else></conditionalContent>
expectedFailures:
    js:
        ref: "#4305"
        reason: "the shown case is spread into entries, with no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<conditionalContent><case condition=\"$b\"><text>a</text><text>b</text></case><else><text>c</text><text>d</text><text>e</text></else></conditionalContent>"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): no error at "<conditionalContent><case condition=\"$b\"><text>a</text><text>b</text></case><else><text>c</text><text>d</text><text>e</text></else></conditionalContent>"'
```

```yaml case
principle: CHOICES-1.8
name: a conditional around whole lists shows the list of the case it shows
doenetML: |
    <booleanInput name="b"/>
    <conditionalContent><case condition="$b"><textList>a b</textList></case><else><textList>c d e</textList></else></conditionalContent>
expect:
    shows: "[false] c, d, e"
    diagnostics:
        - { level: warning, marks: <textList>a b</textList> }
        - { level: warning, marks: <textList>c d e</textList> }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: "[true] a, b"
          diagnostics:
              - { level: warning, marks: <textList>a b</textList> }
              - { level: warning, marks: <textList>c d e</textList> }
```

```yaml case
principle: CHOICES-1.8
name: a repeat's numbers, each holding a conditional, are items
doenetML: |
    <numberList name="l"><repeatForSequence length="3" valueName="v"><number><conditionalContent><case condition="$v > 1">10</case><else>0</else></conditionalContent></number></repeatForSequence></numberList>
expect:
    shows: "0, 10, 10"
    diagnostics:
        - level: warning
          marks: <numberList name="l"><repeatForSequence length="3" valueName="v"><number><conditionalContent><case condition="$v > 1">10</case><else>0</else></conditionalContent></number></repeatForSequence></numberList>
```

```yaml case
principle: INHERITANCE-1.8
name: displayDigits, padZeros and displaySmallAsZero reach the entries written as text, and an extend and a copy keep them
doenetML: |
    <p><numberList name="a" displayDigits="4" padZeros>2345.1535268 0.5 0.00000000000052523 0.000000000000000000006</numberList> | <numberList displayDecimals="3">2345.1535268 0.5 0.00000000000052523</numberList> | <numberList name="c" displayDecimals="4" displayDigits="3" displaySmallAsZero="false">2345.1535268 0.5 0.000000000000000000006</numberList></p>
    <p><numberList extend="$a"/> | <numberList copy="$c"/></p>
expect:
    shows: "2345, 0.5000, 5.252 * 10^(-13), 0.000 | 2345.154, 0.5, 0 | 2345.1535, 0.5, 6 * 10^(-21) 2345, 0.5000, 5.252 * 10^(-13), 0.000 | 2345.1535, 0.5, 6 * 10^(-21)"
    diagnostics:
        - { level: warning, marks: <numberList name="a" displayDigits="4" padZeros>2345.1535268 0.5 0.00000000000052523 0.000000000000000000006</numberList> }
        - { level: warning, marks: <numberList displayDecimals="3">2345.1535268 0.5 0.00000000000052523</numberList> }
        - { level: warning, marks: <numberList name="c" displayDecimals="4" displayDigits="3" displaySmallAsZero="false">2345.1535268 0.5 0.000000000000000000006</numberList> }
        - { level: warning, marks: <numberList extend="$a"/> }
        - { level: warning, marks: <numberList copy="$c"/> }
```

```yaml case
principle: INHERITANCE-1.8
name: the display settings reach the ends of the intervals written as text in a list of intervals, and an extend and a copy keep them
doenetML: |
    <p><list type="interval" name="a" displayDigits="4">(2345.1535268, 3.52343) (0.5, 0.00000000000052523) (0.000000000000000000006, 0)</list></p>
    <p><list type="interval" displayDigits="4" padZeros>(2345.1535268, 3.52343) (0.5, 0.00000000000052523) (0.000000000000000000006, 0)</list></p>
    <p><list type="interval" displayDecimals="3">(2345.1535268, 3.52343) (0.5, 0.00000000000052523)</list> | <list type="interval" displayDecimals="3" padZeros>(2345.1535268, 3.52343) (0.5, 0.00000000000052523)</list></p>
    <p><list type="interval" name="c" displayDecimals="4" displayDigits="3" displaySmallAsZero="false" padZeros>(2345.1535268, 3.52343) (0.5, 0.00000000000052523) (0.000000000000000000006, 0)</list></p>
    <section name="s"><p><list extend="$a"/></p><p><list copy="$c"/></p></section>
    <section extend="$s"/><section copy="$s"/>
expect:
    shows: |-
        (2345,3.523), (0.5,5.252 10^{-13}), (0,0)
        (2345,3.523), (0.5000,5.252 10^{-13}), (0.000,0.000)
        (2345.154,3.523), (0.5,0) | (2345.154,3.523), (0.500,0.000)
        (2345.1535,3.5234), (0.5000,5.25 10^{-13}), (6.00 10^{-21},0.0000)
        (2345,3.523), (0.5,5.252 10^{-13}), (0,0)
        (2345.1535,3.5234), (0.5000,5.25 10^{-13}), (6.00 10^{-21},0.0000)
        (2345,3.523), (0.5,5.252 10^{-13}), (0,0)
        (2345.1535,3.5234), (0.5000,5.25 10^{-13}), (6.00 10^{-21},0.0000)
        (2345,3.523), (0.5,5.252 10^{-13}), (0,0)
        (2345.1535,3.5234), (0.5000,5.25 10^{-13}), (6.00 10^{-21},0.0000)
```

```yaml case
principle: [LISTS-1.5, INHERITANCE-1.8]
name: an entry's own display settings win, and the list's fill in the ones it doesn't write
doenetML: |
    <numberList displayDigits="4" padZeros><number displayDigits="5">2345.1535268</number><number displayDecimals="4">3.52343</number><number displaySmallAsZero="false">0.00000000000000052523</number><number>0.000000000000000000006</number></numberList>
expect:
    shows: "2345.2, 3.5234, 5.252 * 10^(-16), 0.000"
    diagnostics:
        - level: warning
          marks: <numberList displayDigits="4" padZeros><number displayDigits="5">2345.1535268</number><number displayDecimals="4">3.52343</number><number displaySmallAsZero="false">0.00000000000000052523</number><number>0.000000000000000000006</number></numberList>
```

```yaml case
principle: [LISTS-1.5, INHERITANCE-1.8, REFERENCES-2.5]
name: an extend's display settings fill in what an entry doesn't set, and the entry's own win
doenetML: |
    <p><numberList name="l">34.245023482352345 <number displayDigits="7">0.0023823452358234234</number></numberList> | <numberList name="d" extend="$l" displayDigits="6"/> | <numberList name="e" extend="$l" displayDecimals="6"/> | <numberList extend="$e" displayDigits="6"/></p>
expect:
    shows: "34.25, 0.002382345 | 34.245, 0.002382345 | 34.245023, 0.002382345 | 34.245, 0.002382345"
    diagnostics:
        - { level: warning, marks: <numberList name="l">34.245023482352345 <number displayDigits="7">0.0023823452358234234</number></numberList> }
        - { level: warning, marks: <numberList name="d" extend="$l" displayDigits="6"/> }
        - { level: warning, marks: <numberList name="e" extend="$l" displayDecimals="6"/> }
        - { level: warning, marks: <numberList extend="$e" displayDigits="6"/> }
expectedFailures:
    js:
        ref: "#4283"
        reason: "an extend's display settings replace the entry's own displayDigits"
        fails:
            - "after the load: shows"
```

```yaml case
principle: [LISTS-2.11, LISTS-1.2]
name: a typed list written in it is joined, and a value typed into an entry goes to its source
doenetML: |
    <p><numberList name="l">1 <numberList name="m">2 3</numberList> <number>4</number> <numberList>5 <numberList>6 7</numberList></numberList></numberList></p>
    <mathInput name="a">$l[2]</mathInput><mathInput name="b">$l[6]</mathInput><p>$m $l.numItems</p>
expect:
    shows: "1, 2, 3, 4, 5, 6, 7 [2][6] 2, 3 7"
    diagnostics:
        - { level: warning, marks: <numberList name="l">1 <numberList name="m">2 3</numberList> <number>4</number> <numberList>5 <numberList>6 7</numberList></numberList></numberList> }
        - { level: warning, marks: <numberList name="m">2 3</numberList> }
        - { level: warning, marks: <numberList>5 <numberList>6 7</numberList></numberList> }
        - { level: warning, marks: <numberList>6 7</numberList> }
steps:
    - do: typeMath
      name: a
      value: "-2"
      expect:
          shows: "1, -2, 3, 4, 5, 6, 7 [-2][6] -2, 3 7"
          diagnostics:
              - { level: warning, marks: <numberList name="l">1 <numberList name="m">2 3</numberList> <number>4</number> <numberList>5 <numberList>6 7</numberList></numberList></numberList> }
              - { level: warning, marks: <numberList name="m">2 3</numberList> }
              - { level: warning, marks: <numberList>5 <numberList>6 7</numberList></numberList> }
              - { level: warning, marks: <numberList>6 7</numberList> }
    - do: typeMath
      name: b
      value: "-6"
      expect:
          shows: "1, -2, 3, 4, 5, -6, 7 [-2][-6] -2, 3 7"
          diagnostics:
              - { level: warning, marks: <numberList name="l">1 <numberList name="m">2 3</numberList> <number>4</number> <numberList>5 <numberList>6 7</numberList></numberList></numberList> }
              - { level: warning, marks: <numberList name="m">2 3</numberList> }
              - { level: warning, marks: <numberList>5 <numberList>6 7</numberList></numberList> }
              - { level: warning, marks: <numberList>6 7</numberList> }
```

```yaml case
principle: LISTS-1.2
name: a value typed into an entry that is a number or a piece, written in the list or in a list nested in it, goes there
doenetML: |
    <p><numberList name="l"><number>1</number> 2 <numberList><numberList><number>3</number> 4</numberList></numberList></numberList></p>
    <mathInput name="a">$l[1]</mathInput><mathInput name="b">$l[2]</mathInput><mathInput name="c">$l[3]</mathInput>
expect:
    shows: "1, 2, 3, 4 [1][2][3]"
    diagnostics:
        - { level: warning, marks: <numberList name="l"><number>1</number> 2 <numberList><numberList><number>3</number> 4</numberList></numberList></numberList> }
        - { level: warning, marks: <numberList><numberList><number>3</number> 4</numberList></numberList> }
        - { level: warning, marks: <numberList><number>3</number> 4</numberList> }
steps:
    - do: typeMath
      name: a
      value: "-1"
      expect:
          shows: "-1, 2, 3, 4 [-1][2][3]"
          diagnostics:
            - { level: warning, marks: <numberList name="l"><number>1</number> 2 <numberList><numberList><number>3</number> 4</numberList></numberList></numberList> }
            - { level: warning, marks: <numberList><numberList><number>3</number> 4</numberList></numberList> }
            - { level: warning, marks: <numberList><number>3</number> 4</numberList> }
    - do: typeMath
      name: b
      value: "-2"
      expect:
          shows: "-1, -2, 3, 4 [-1][-2][3]"
          diagnostics:
            - { level: warning, marks: <numberList name="l"><number>1</number> 2 <numberList><numberList><number>3</number> 4</numberList></numberList></numberList> }
            - { level: warning, marks: <numberList><numberList><number>3</number> 4</numberList></numberList> }
            - { level: warning, marks: <numberList><number>3</number> 4</numberList> }
    - do: typeMath
      name: c
      value: "-3"
      expect:
          shows: "-1, -2, -3, 4 [-1][-2][-3]"
          diagnostics:
            - { level: warning, marks: <numberList name="l"><number>1</number> 2 <numberList><numberList><number>3</number> 4</numberList></numberList></numberList> }
            - { level: warning, marks: <numberList><numberList><number>3</number> 4</numberList></numberList> }
            - { level: warning, marks: <numberList><number>3</number> 4</numberList> }
```

```yaml case
principle: LISTS-1.2
name: a value typed into an entry that is a math or a piece, written in the list or in a list nested in it, goes there
doenetML: |
    <p><mathList name="l"><math>a</math> b <mathList><mathList><math>c</math> d</mathList></mathList></mathList></p>
    <mathInput name="a">$l[1]</mathInput><mathInput name="b">$l[2]</mathInput><mathInput name="c">$l[3]</mathInput>
expect:
    shows: "a, b, c, d [a][b][c]"
    diagnostics:
        - { level: warning, marks: <mathList name="l"><math>a</math> b <mathList><mathList><math>c</math> d</mathList></mathList></mathList> }
        - { level: warning, marks: <mathList><mathList><math>c</math> d</mathList></mathList> }
        - { level: warning, marks: <mathList><math>c</math> d</mathList> }
steps:
    - do: typeMath
      name: a
      value: "p"
      expect:
          shows: "p, b, c, d [p][b][c]"
          diagnostics:
            - { level: warning, marks: <mathList name="l"><math>a</math> b <mathList><mathList><math>c</math> d</mathList></mathList></mathList> }
            - { level: warning, marks: <mathList><mathList><math>c</math> d</mathList></mathList> }
            - { level: warning, marks: <mathList><math>c</math> d</mathList> }
    - do: typeMath
      name: b
      value: "q"
      expect:
          shows: "p, q, c, d [p][q][c]"
          diagnostics:
            - { level: warning, marks: <mathList name="l"><math>a</math> b <mathList><mathList><math>c</math> d</mathList></mathList></mathList> }
            - { level: warning, marks: <mathList><mathList><math>c</math> d</mathList></mathList> }
            - { level: warning, marks: <mathList><math>c</math> d</mathList> }
    - do: typeMath
      name: c
      value: "r"
      expect:
          shows: "p, q, r, d [p][q][r]"
          diagnostics:
            - { level: warning, marks: <mathList name="l"><math>a</math> b <mathList><mathList><math>c</math> d</mathList></mathList></mathList> }
            - { level: warning, marks: <mathList><mathList><math>c</math> d</mathList></mathList> }
            - { level: warning, marks: <mathList><math>c</math> d</mathList> }
```

```yaml case
principle: LISTS-1.2
name: a text typed into an entry that is a text or a piece, written in the list or in a list nested in it, goes there
doenetML: |
    <p><textList name="l"><text>a</text> b <textList><textList><text>c</text> d</textList></textList></textList></p>
    <textInput name="a">$l[1]</textInput><textInput name="b">$l[2]</textInput><textInput name="c">$l[3]</textInput>
expect:
    shows: "a, b, c, d [a][b][c]"
    diagnostics:
        - { level: warning, marks: <textList name="l"><text>a</text> b <textList><textList><text>c</text> d</textList></textList></textList> }
        - { level: warning, marks: <textList><textList><text>c</text> d</textList></textList> }
        - { level: warning, marks: <textList><text>c</text> d</textList> }
steps:
    - do: typeText
      name: a
      value: "p"
      expect:
          shows: "p, b, c, d [p][b][c]"
          diagnostics:
            - { level: warning, marks: <textList name="l"><text>a</text> b <textList><textList><text>c</text> d</textList></textList></textList> }
            - { level: warning, marks: <textList><textList><text>c</text> d</textList></textList> }
            - { level: warning, marks: <textList><text>c</text> d</textList> }
    - do: typeText
      name: b
      value: "q"
      expect:
          shows: "p, q, c, d [p][q][c]"
          diagnostics:
            - { level: warning, marks: <textList name="l"><text>a</text> b <textList><textList><text>c</text> d</textList></textList></textList> }
            - { level: warning, marks: <textList><textList><text>c</text> d</textList></textList> }
            - { level: warning, marks: <textList><text>c</text> d</textList> }
    - do: typeText
      name: c
      value: "r"
      expect:
          shows: "p, q, r, d [p][q][r]"
          diagnostics:
            - { level: warning, marks: <textList name="l"><text>a</text> b <textList><textList><text>c</text> d</textList></textList></textList> }
            - { level: warning, marks: <textList><textList><text>c</text> d</textList></textList> }
            - { level: warning, marks: <textList><text>c</text> d</textList> }
```

```yaml case
principle: LISTS-1.2
name: a point typed into an input reaches the two entries it is made of, and a list reading the list follows
doenetML: |
    <p><numberList name="l"><number>9</number> <number>8</number><number>7</number></numberList></p>
    <p><mathList>$l</mathList></p>
    <mathInput name="a">$l[2]</mathInput><mathInput name="b"><point>($l[1],$l[3])</point></mathInput>
expect:
    shows: "9, 8, 7 9, 8, 7 [8][(9, 7)]"
    diagnostics:
        - { level: warning, marks: <numberList name="l"><number>9</number> <number>8</number><number>7</number></numberList> }
        - { level: warning, marks: <mathList>$l</mathList> }
steps:
    - do: typeMath
      name: a
      value: "83"
      expect:
          shows: "9, 83, 7 9, 83, 7 [83][(9, 7)]"
          diagnostics:
            - { level: warning, marks: <numberList name="l"><number>9</number> <number>8</number><number>7</number></numberList> }
            - { level: warning, marks: <mathList>$l</mathList> }
    - do: typeMath
      name: b
      value: "(-1, 2)"
      expect:
          shows: "-1, 83, 2 -1, 83, 2 [83][(-1, 2)]"
          diagnostics:
            - { level: warning, marks: <numberList name="l"><number>9</number> <number>8</number><number>7</number></numberList> }
            - { level: warning, marks: <mathList>$l</mathList> }
```

```yaml case
principle: LISTS-1.7
name: a math whose value is a list is one entry, counted once for maxNumber
doenetML: |
    <convertSetToList name="m">{1,2,3,4,5}</convertSetToList>
    <p><numberList maxNumber="3" name="nl">$m 6 7 8</numberList> $nl.numItems</p>
    <p><mathList maxNumber="3" name="ml">$m x y z</mathList> $ml.numItems $ml[1] $ml[2]</p>
    <p><list type="math">$m</list></p>
expect:
    shows: "1, 2, 3, 4, 5 NaN, 6, 7 3 1, 2, 3, 4, 5, x, y 3 1, 2, 3, 4, 5 x 1, 2, 3, 4, 5"
    diagnostics:
        - { level: warning, marks: <numberList maxNumber="3" name="nl">$m 6 7 8</numberList> }
        - { level: warning, marks: <mathList maxNumber="3" name="ml">$m x y z</mathList> }
```

```yaml case
principle: count.items
name: a count of a typed list counts a nested list's entries, and a math whose value is a list once
doenetML: |
    <convertSetToList name="lm">{1, 2, 3}</convertSetToList>
    <setup><mathList name="outer">a <mathList>b c</mathList> d</mathList><mathList name="alone">$lm</mathList><mathList name="with">$lm 4</mathList><numberList name="aloneN">$lm</numberList></setup>
    <p><count>$outer</count> <count>$alone</count> <count>$with</count> <count>$aloneN</count></p>
expect:
    shows: "1, 2, 3 4 1 2 1"
    diagnostics:
        - { level: warning, marks: <mathList name="outer">a <mathList>b c</mathList> d</mathList> }
        - { level: warning, marks: <mathList>b c</mathList> }
        - { level: warning, marks: <mathList name="alone">$lm</mathList> }
        - { level: warning, marks: <mathList name="with">$lm 4</mathList> }
        - { level: warning, marks: <numberList name="aloneN">$lm</numberList> }
```

```yaml case
principle: [LISTS-1.5, INHERITANCE-1.8]
name: a mathList's displayDigits and a numberList's displayDecimals reach its pieces, a component written in it, and an entry read by index
doenetML: |
    <mathList name="ml" displayDigits="5">3.14159265 2.718281828 <math>1.41421356</math></mathList>
    <numberList name="nl" displayDecimals="1">3.14159265 2.718281828 <number>1.41421356</number></numberList>
    <p>$ml[1] $nl[3]</p>
expect:
    shows: "3.1416, 2.7183, 1.4142 3.1, 2.7, 1.4 3.1416 1.4"
    diagnostics:
        - { level: warning, marks: <mathList name="ml" displayDigits="5">3.14159265 2.718281828 <math>1.41421356</math></mathList> }
        - { level: warning, marks: <numberList name="nl" displayDecimals="1">3.14159265 2.718281828 <number>1.41421356</number></numberList> }
```

```yaml case
principle: LISTS-1.6
name: the diagnostic for unbalanced brackets in a typed list tag names the tag as written
doenetML: |
    <textList name="tl">a) apple, b) banana</textList>
    <mathList name="ml">f(a, b</mathList>
    <tupleList name="tp">(1, 2) (3, 4</tupleList>
    <p>$tl.numItems $ml.numItems $tp.numItems</p>
expect:
    shows: "a) apple, b) banana ＿, b ＿, ＿, 4 2 2 3"
    diagnostics:
        - { level: warning, marks: '<textList name="tl">a) apple, b) banana</textList>', code: doenet-w0267 }
        - { level: warning, marks: '<mathList name="ml">f(a, b</mathList>', code: doenet-w0267 }
        - { level: warning, marks: '<tupleList name="tp">(1, 2) (3, 4</tupleList>', code: doenet-w0267 }
        - { level: info, marks: '<textList name="tl">a) apple, b) banana</textList>', quotes: ["<textList>"], code: doenet-i0058 }
        - { level: warning, marks: '<mathList name="ml">f(a, b</mathList>', quotes: ["<mathList>"], code: doenet-i0058 }
        - { level: warning, marks: '<tupleList name="tp">(1, 2) (3, 4</tupleList>', quotes: ["<tupleList>"], code: doenet-i0058 }
expectedFailures:
    js:
        ref: "#4622"
        reason: "the diagnostics name each typed list tag <list>"
        fails:
            - 'after the load: no info at "<textList name=\"tl\">a) apple, b) banana</textList>"'
            - 'after the load: no warning at "<mathList name=\"ml\">f(a, b</mathList>"'
            - 'after the load: no warning at "<tupleList name=\"tp\">(1, 2) (3, 4</tupleList>"'
            - 'after the load: unexpected info doenet-i0058 at "<textList name=\"tl\">a) apple, b) banana</textList>"'
            - 'after the load: unexpected warning doenet-i0058 at "<mathList name=\"ml\">f(a, b</mathList>"'
            - 'after the load: unexpected warning doenet-i0058 at "<tupleList name=\"tp\">(1, 2) (3, 4</tupleList>"'
    cells:
        ref: "#4691"
        reason: "the info of a textList names it <list>"
        fails:
            - 'after the load: no info at "<textList name=\"tl\">a) apple, b) banana</textList>"'
            - 'after the load: unexpected info doenet-i0058 at "<textList name=\"tl\">a) apple, b) banana</textList>"'
```

```yaml case
principle: [INHERITANCE-1.8, LISTS-1.5]
name: a math or a number written in a list of numbers or of maths keeps its display settings, and takes the list's, or its extend's, for the rest
doenetML: |
    <p name="p"><list type="number" displayDigits="4" padZeros><math displayDigits="5">2345.1535268</math><math displayDecimals="4">3.52343</math><math>0.5</math></list>|<list displayDigits="4" padZeros><math displayDigits="5">2345.1535268</math><number displayDecimals="4">3.52343</number> 0.5 0.000000000000000000006</list></p>
    <p name="q"><list name="l">34.245023482352345 <math displayDigits="7">0.0023823452358234234</math></list>|<list extend="$l" displayDigits="6"/></p>
    <p name="r"><list name="a" displayDecimals="4" displayDigits="3" displaySmallAsZero="false">2345.1535268 0.5 0.000000000000000000006</list>|<list extend="$a"/>|<list displayDecimals="3">2345.1535268 0.00000000000052523 x</list></p>
expect: { showsOf: [{ name: p, shows: "2345.2, 3.5234, 0.5000|2345.2, 3.5234, 0.5000, 0.000" }, { name: q, shows: "34.25, 0.002382345|34.245, 0.002382345" }, { name: r, shows: '2345.1535, 0.5, 6 10^{-21}|2345.1535, 0.5, 6 10^{-21}|2345.154, 0, x' }] }
expectedFailures:
    js:
        ref: "#4283"
        reason: "an extend's displayDigits replaces the entry's own"
        fails:
            - "after the load: q shows"
```

## How many entries

### list.values-in-graph: a list of values in a graph draws each entry where the component it came from is

**Statement.** A list of maths, numbers, texts or booleans in a graph draws each entry as a value of that type, at the `anchor` of the
component it came from (LISTS-1.4): one written in the list, one that a reference in it reads, or one of a list in it, of the list's type
or another (a `<number>` in a list of maths). An entry written
as text, or read from a coordinate or another property of a component (`$P.x`), which is a value and not the component (LISTS-1.4), has no
anchor written, so it is at the origin (graph.anchor). Whether a reader can drag one is open, and no case checks it. A reader's drag of an entry is a drag of its component, wherever the
entry is drawn: in the list, or where a graph reads the list. A component or a list with `fixed` or `fixLocation` holds
its entries (INHERITANCE-1.1, INHERITANCE-1.2), and so does `draggable="false"` on the component (INHERITANCE-1.3). A list of points or vectors draws them (LISTS-2.8), each in the style of its component.

```yaml case
name: an entry is drawn at its component's anchor
principle: LISTS-1.4
doenetML: |
    <graph name="g">
      <list name="l" type="math"><math name="m" anchor="(4,5)">x</math></list><list type="number"><number name="n" anchor="(1,0)">5</number></list><list type="text"><text name="t" anchor="(1,1)">a</text></list>
      <list type="math"><math anchor="(2,2)" fixLocation>z</math></list><list type="math" fixed><math anchor="(3,3)">w</math></list>
    </graph>
expect: { renders: { "g/math[1]": { anchor: [4, 5] }, "g/number[1]": { anchor: [1, 0] }, "g/text[1]": { anchor: [1, 1] }, "g/math[2]": { anchor: [2, 2], movable: false }, "g/math[3]": { anchor: [3, 3], movable: false } } }
```

```yaml case
name: an entry dragged moves its component, and one that is fixed stays
principle: [LISTS-1.4, INHERITANCE-1.1, INHERITANCE-1.2]
doenetML: |
    <graph name="g">
      <list name="l" type="math"><math name="m" anchor="(4,5)">x</math></list><list type="number"><number name="n" anchor="(1,0)">5</number></list><list type="text"><text name="t" anchor="(1,1)">a</text></list>
      <list type="math"><math anchor="(2,2)" fixLocation>z</math></list><list type="math" fixed><math anchor="(3,3)">w</math></list>
    </graph>
expect: {}
steps:
    - { do: drag, name: "g/math[1]", to: [7, 8], expect: { references: [{ ref: $m.anchor, value: "(7,8)" }], renders: { "g/math[1]": { anchor: [7, 8] } } } }
    - { do: drag, name: "g/number[1]", to: [-3, 2], expect: { references: [{ ref: $n.anchor, value: "(-3,2)" }] } }
    - { do: drag, name: "g/text[1]", to: [0, 9], expect: { references: [{ ref: $t.anchor, value: "(0,9)" }] } }
    - { do: drag, name: "g/math[2]", to: [6, 6], expect: { renders: { "g/math[2]": { anchor: [2, 2] } } } }
    - { do: drag, name: "g/math[3]", to: [6, 6], expect: { renders: { "g/math[3]": { anchor: [3, 3] } } } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the headless adapter takes no action on a list's entry"
        fails:
            - 'after step 1 (drag): Error: No component with index'
```

```yaml case
name: an entry from a reference, from a list in the list or drawn by a reference to the list is at its component's anchor, and one written as text at the origin
principle: LISTS-1.4
doenetML: |
    <graph name="g"><math name="m" anchor="(4,5)">x</math><list name="l" type="math">$m y</list><list type="math"><list type="math"><math anchor="(6,7)">v</math></list> z</list></graph><graph name="h">$l</graph>
expect: { renders: { "g/math[2]": { anchor: [4, 5] }, "g/math[3]": { anchor: [0, 0] }, "g/math[4]": { anchor: [6, 7] }, "h/math[1]": { anchor: [4, 5] } } }
steps:
    - { do: drag, name: m, to: [1, 2], expect: { renders: { "g/math[2]": { anchor: [1, 2] }, "h/math[1]": { anchor: [1, 2] } } } }
expectedFailures:
    cells:
        ref: "#5799"
        reason: "an entry not written in the list as a component has no anchor"
        fails:
            - 'after the load: renders g/math[2]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders g/math[3]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders g/math[4]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders h/math[1]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after step 1 (drag): renders g/math[2]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after step 1 (drag): renders h/math[1]: it is drawn as a math, which has no description yet: no anchor to check'
```

```yaml case
name: an entry whose component is fixed or not draggable isn't dragged, nor one that a fixed list reads by a reference, and one with no component is at the origin
principle: [LISTS-1.4, INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <graph><math name="a" anchor="(5,5)">v</math><math name="b" anchor="(6,6)">u</math><math name="free" anchor="(7,7)">t</math><point name="P">(8,9)</point></graph>
    <graph name="g"><list type="math"><math anchor="(1,1)" fixed>x</math> <math anchor="(4,4)" draggable="false">w</math> 3 $P.x</list><list type="math" fixed>$a</list><list type="math" fixLocation>$b</list><list type="math">$free</list></graph>
expect: { renders: { "g/math[1]": { anchor: [1, 1], movable: false }, "g/math[2]": { anchor: [4, 4], movable: false }, "g/math[3]": { anchor: [0, 0] }, "g/math[4]": { anchor: [0, 0] }, "g/math[5]": { anchor: [5, 5], movable: false }, "g/math[6]": { anchor: [6, 6], movable: false }, "g/math[7]": { anchor: [7, 7], movable: true } } }
steps:
    - { do: drag, name: "g/math[1]", to: [9, 9], expect: { renders: { "g/math[1]": { anchor: [1, 1] } } } }
    - { do: drag, name: "g/math[2]", to: [9, 9], expect: { renders: { "g/math[2]": { anchor: [4, 4] } } } }
    - { do: drag, name: "g/math[5]", to: [9, 9], expect: { references: [{ ref: $a.anchor, value: "(5,5)" }] } }
    - { do: drag, name: "g/math[6]", to: [9, 9], expect: { references: [{ ref: $b.anchor, value: "(6,6)" }] } }
    - { do: drag, name: "g/math[7]", to: [9, 9], expect: { references: [{ ref: $free.anchor, value: "(9,9)" }] } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the headless adapter takes no action on a list's entry"
        fails:
            - 'after step 1 (drag): Error: No component with index'
    cells:
        ref: "#5799"
        reason: "an entry not written in the list as a component has no anchor, and a drag of it does nothing"
        fails:
            - 'after the load: renders g/math[3]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders g/math[4]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders g/math[5]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders g/math[5]: it is drawn as a math, which has no description yet: no movable to check'
            - 'after the load: renders g/math[6]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders g/math[6]: it is drawn as a math, which has no description yet: no movable to check'
            - 'after the load: renders g/math[7]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders g/math[7]: it is drawn as a math, which has no description yet: no movable to check'
            - 'after step 5 (drag): $free.anchor is'
```

```yaml case
name: an entry read by a reference, from a list in the list or from a component of another type, or drawn by a reference to the list, a collect, a sort or a shuffle, is dragged as its component
principle: LISTS-1.4
doenetML: |
    <graph name="s"><math name="m" anchor="(1,2)">x</math><list name="i" type="math"><math name="n" anchor="(3,4)">y</math></list><number name="a" anchor="(1,1)">3</number><number name="b" anchor="(2,2)">1</number></graph>
    <graph name="g"><list type="math">$m $i</list></graph><graph name="h">$i</graph>
    <graph name="t"><list type="math"><number name="p" anchor="(1,2)">5</number></list><list type="text"><math name="q" anchor="(3,4)" fixed>x</math></list></graph>
    <graph name="c"><collect componentType="number" from="$s"/></graph><graph name="o"><sort>$a $b</sort></graph><graph name="f"><shuffle>$a</shuffle></graph>
expect: { renders: { "g/math[1]": { anchor: [1, 2] }, "g/math[2]": { anchor: [3, 4] }, "t/math[1]": { anchor: [1, 2] }, "t/text[1]": { anchor: [3, 4], movable: false }, "c/number[1]": { anchor: [1, 1] }, "o/number[1]": { anchor: [2, 2] }, "f/number[1]": { anchor: [1, 1] } } }
steps:
    - { do: drag, name: "g/math[1]", to: [5, 6], expect: { references: [{ ref: $m.anchor, value: "(5,6)" }] } }
    - { do: drag, name: "g/math[2]", to: [7, 8], expect: { references: [{ ref: $n.anchor, value: "(7,8)" }] } }
    - { do: drag, name: "h/math[1]", to: [0, 8], expect: { references: [{ ref: $n.anchor, value: "(0,8)" }] } }
    - { do: drag, name: "t/math[1]", to: [5, 6], expect: { references: [{ ref: $p.anchor, value: "(5,6)" }] } }
    - { do: drag, name: "t/text[1]", to: [7, 8], expect: { references: [{ ref: $q.anchor, value: "(3,4)" }] } }
    - { do: drag, name: "c/number[1]", to: [5, 5], expect: { references: [{ ref: $a.anchor, value: "(5,5)" }] } }
    - { do: drag, name: "o/number[1]", to: [-6, 7], expect: { references: [{ ref: $b.anchor, value: "(-6,7)" }], renders: { "o/number[1]": { anchor: [-6, 7] } } } }
    - { do: drag, name: "f/number[1]", to: [8, 8], expect: { references: [{ ref: $a.anchor, value: "(8,8)" }] } }
expectedFailures:
    js:
        ref: "#3316"
        reason: "the headless adapter takes no action on a list's entry"
        fails:
            - 'after step 1 (drag): Error: No component with index'
    cells:
        ref: "#5799"
        reason: "an entry read by a reference, or from a component of another type, has no anchor, and a drag of it does nothing"
        fails:
            - 'after the load: renders g/math[1]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders g/math[2]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders t/math[1]: it is drawn as a math, which has no description yet: no anchor to check'
            - 'after the load: renders t/text[1]: anchor is [null,null], expected [3,4]'
            - 'after the load: renders t/text[1]: movable is true, expected false'
            - 'after the load: renders o/number[1]: anchor is [null,null], expected [2,2]'
            - 'after the load: renders f/number[1]: anchor is [null,null], expected [1,1]'
            - 'after step 1 (drag): $m.anchor is'
            - 'after step 2 (drag): $n.anchor is'
            - 'after step 3 (drag): $n.anchor is'
            - 'after step 4 (drag): $p.anchor is'
            - 'after step 7 (drag): renders o/number[1]: anchor is [null,null], expected [-6,7]'
            - 'after step 7 (drag): $b.anchor is'
            - 'after step 8 (drag): $a.anchor is'
```

```yaml case
name: an entry of a list of points that comes from a vector or a point is drawn in its style
principle: LISTS-1.4
doenetML: <graph name="g"><vector name="v" head="(1,2)" styleNumber="2"/><list type="point">$v <vector head="(3,4)" styleNumber="3"/> <point styleNumber="2">(5,6)</point></list></graph>
expect: { renders: { "g/point[1]": { coords: [1, 2], style: { markerColor: "#D4042D" } }, "g/point[2]": { coords: [3, 4], style: { markerColor: "#a6510c" } }, "g/point[3]": { coords: [5, 6], style: { markerColor: "#D4042D" } } } }
expectedFailures:
    cells:
        ref: "#5803"
        reason: "a vector's entry is drawn in style 1"
        fails:
            - 'after the load: renders g/point[1]: style.markerColor is "#1f5dff", expected "#D4042D"'
            - 'after the load: renders g/point[2]: style.markerColor is "#1f5dff", expected "#a6510c"'
```

### list.max-number: `maxNumber` keeps the first that many entries, and may follow a value that changes

**Statement.** With `maxNumber`, a list keeps its first that many entries; with no `maxNumber`,
there is no limit, and a `maxNumber` larger than the entries there are keeps them all. A list
written in a list is cut to its own `maxNumber` before it is joined. `maxNumber` may come from a
value that can change, such as an input: the list follows it, keeping more entries or fewer, and so
does an extend of it and what reads it (`numItems`). While that value isn't a number, as when the
input is blank, the list keeps every entry (DIAGNOSTICS-2.8: the attribute is read as not written),
and there is an info at `maxNumber`, at load (DIAGNOSTICS-2.9). A `maxNumber` that isn't a whole number keeps the whole number of
entries at or below it, and one below 1 keeps none. Whether a `maxNumber` written negative or
fractional is also a warning is open.

```yaml case
name: maxNumber keeps the first entries, and a list written in it is joined with those it keeps
doenetML: |
    <p><list maxNumber="2">1 2 3</list>|<list maxNumber="5"><list maxNumber="2">1 2 3</list> 4 <list maxNumber="1">5 6</list> 7 8</list>|<list maxNumber="9">1 2</list></p>
expect:
    shows: "1, 2|1, 2, 4, 5, 7|1, 2"
```

```yaml case
principle: LISTS-2.11
name: a list nested two deep is cut to its own maxNumber before each join, in a list of booleans
doenetML: |
    <p><list name="b1" type="boolean" maxNumber="7"><boolean>true</boolean> <list name="b2" type="boolean" maxNumber="2">true false true false</list> <boolean>false</boolean> <list name="b3" type="boolean" maxNumber="4"><list name="b4" type="boolean" maxNumber="2"><boolean>false</boolean> <list name="b5" type="boolean">false true</list></list> <list name="b6" type="boolean">false true true</list></list></list></p>
    <p>$b2 | $b3 | $b4 | $b5 | $b6</p>
expect:
    shows: "true, true, false, false, false, false, false true, false | false, false, false, true | false, false | false, true | false, true, true"
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a maxNumber from an input is followed as it grows and shrinks, and while blank sets no limit
doenetML: |
    <mathInput name="n" prefill="2"/>
    <p><list name="l" maxNumber="$n">1 2 3 4</list>|<list extend="$l"/>|$l.numItems</p>
expect:
    shows: "[2] 1, 2|1, 2|2"
    diagnostics:
        - { level: info, marks: maxNumber="$n" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] 1, 2, 3|1, 2, 3|3" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1|1|1" }
    - do: typeMath
      name: n
      value: "6"
      expect: { shows: "[6] 1, 2, 3, 4|1, 2, 3, 4|4" }
    - do: typeMath
      name: n
      value: ""
      expect:
          shows: "[] 1, 2, 3, 4|1, 2, 3, 4|4"
expectedFailures:
    js:
        ref: "#4306"
        reason: "with the input blank the list keeps every entry, but with no info"
        fails:
            - 'no info at "maxNumber=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "maxNumber=\"$n\""'
```

```yaml case
name: a maxNumber from an input reaches a reference to an extend of the list, and an extend of the section that holds them
doenetML: |
    <mathInput name="n" prefill="2"/>
    <section name="s"><p><list name="l" maxNumber="$n">1 2 3 4 5 6</list>|<list name="e" extend="$l"/>|$e</p></section>
    <section extend="$s"/>
expect:
    shows: "[2] 1, 2|1, 2|1, 2 1, 2|1, 2|1, 2"
    diagnostics:
        - { level: info, marks: 'maxNumber="$n"' }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 1, 2, 3, 4|1, 2, 3, 4|1, 2, 3, 4 1, 2, 3, 4|1, 2, 3, 4|1, 2, 3, 4" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1|1|1 1|1|1" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "maxNumber=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "maxNumber=\"$n\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a maxNumber from an input cuts a list of booleans, its extend and a reference to the extend, in a section and its extend, as it grows, shrinks and is blank
doenetML: |
    <mathInput name="n" prefill="2"/>
    <section name="s"><p><list name="l" type="boolean" maxNumber="$n">true true false true false false</list>|<list name="e" extend="$l"/>|$e</p></section>
    <section extend="$s"/>
expect:
    shows: "[2] true, true|true, true|true, true true, true|true, true|true, true"
    diagnostics:
        - { level: info, marks: maxNumber="$n" }
steps:
    - do: typeMath
      name: n
      value: ""
      expect:
          shows: "[] true, true, false, true, false, false|true, true, false, true, false, false|true, true, false, true, false, false true, true, false, true, false, false|true, true, false, true, false, false|true, true, false, true, false, false"
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] true, true, false, true|true, true, false, true|true, true, false, true true, true, false, true|true, true, false, true|true, true, false, true" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] true|true|true true|true|true" }
expectedFailures:
    js:
        ref: "#4306"
        reason: "with the input blank the list keeps every entry, but with no info"
        fails:
            - 'no info at "maxNumber=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "maxNumber=\"$n\""'
```

```yaml case
name: a maxNumber from an input cuts a list joined from lists of any type written in it, nested too, and an extend follows
doenetML: |
    <mathInput name="n" prefill="2"/>
    <p><list name="a" type="number" maxNumber="$n"><list type="number">1 2 3</list></list>|<list name="b" type="number" maxNumber="$n"><list type="math">1 2 3</list></list>|<list name="c" type="text" maxNumber="$n"><list type="math">1 2 3</list></list>|<list name="d" type="text" maxNumber="$n"><list type="number">1 2 3</list></list>|<list name="e" type="math" maxNumber="$n">1 <list><list>2, 3</list> 4</list> <list>5 6</list></list></p>
    <p><list extend="$a"/>|<list extend="$b"/>|<list extend="$c"/>|<list extend="$d"/>|<list extend="$e"/></p>
expect:
    shows: "[2] 1, 2|1, 2|1, 2|1, 2|1, 2 1, 2|1, 2|1, 2|1, 2|1, 2"
    diagnostics:
        - { level: info, marks: 'maxNumber="$n"' }
        - { level: info, marks: 'maxNumber="$n"' }
        - { level: info, marks: 'maxNumber="$n"' }
        - { level: info, marks: 'maxNumber="$n"' }
        - { level: info, marks: 'maxNumber="$n"' }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] 1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3, 4 1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3, 4" }
    - do: typeMath
      name: n
      value: "1"
      expect: { shows: "[1] 1|1|1|1|1 1|1|1|1|1" }
    - do: typeMath
      name: n
      value: "5"
      expect: { shows: "[5] 1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3, 4, 5 1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3|1, 2, 3, 4, 5" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "maxNumber=\"$n\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "maxNumber=\"$n\""'
```

```yaml case
principle: [DIAGNOSTICS-2.8, REFERENCES-1.5]
name: a maxNumber written on an extend replaces the source's, and one written empty is read as not written, with a warning
doenetML: |
    <p><list name="l" maxNumber="3">1 2 3 4 5</list>|<list name="e" extend="$l" maxNumber="4"/>|<list extend="$e" maxNumber=""/>|<list extend="$l" maxNumber=""/></p>
expect:
    shows: "1, 2, 3|1, 2, 3, 4|1, 2, 3, 4|1, 2, 3"
    diagnostics:
        - { level: warning, marks: maxNumber="" }
        - { level: warning, marks: maxNumber="" }
expectedFailures:
    js:
        ref: "#4282, #4379"
        reason: "the extend's larger maxNumber is ignored, so it and its extend keep three entries (#4282), and an empty maxNumber has no warning (#4379)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "maxNumber=\"\""'
    cells:
        ref: "#4379"
        reason: "an empty maxNumber is an error at the tag (cells-bad-attribute-value), with an error box in the list's place"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "maxNumber=\"\""'
            - "after the load: unexpected error cells-bad-attribute-value at \"maxNumber=\\\"\\\"\""
```

```yaml case
name: a maxNumber below 1 keeps no entries, and one that isn't whole keeps the whole number below it
doenetML: |
    <setup><list name="nl" type="number" maxNumber="-1">1 2 3</list><list name="nz" type="number" maxNumber="0.5">1 2 3</list><list name="nlf" type="number" maxNumber="2.5">1 2 3 4</list><list name="tlf" type="text" maxNumber="1.2">a b c</list></setup><p>[$nl] [$nz] $nl.numItems $nz.numItems; $nlf; $tlf; $nlf.numItems $tlf.numItems</p>
expect: { shows: "[] [] 0 0; 1, 2; a; 2 1" }
```

```yaml case
principle: [list.max-number, REFERENCES-1.5]
name: a maxNumber from an input, written on an extend, is followed over its source's from another input
doenetML: |
    <mathInput name="m" prefill="2"/><mathInput name="k" prefill="4"/><p name="p"><list name="l" maxNumber="$m">1 2 3 4 5</list>|<list extend="$l" maxNumber="$k"/></p>
expect: { showsOf: [{ name: p, shows: "1, 2|1, 2, 3, 4" }], diagnostics: [{ level: info, marks: 'maxNumber="$m"' }, { level: info, marks: 'maxNumber="$k"' }] }
steps:
    - { do: typeMath, name: k, value: "1", expect: { showsOf: [{ name: p, shows: "1, 2|1" }] } }
    - { do: typeMath, name: m, value: "5", expect: { showsOf: [{ name: p, shows: "1, 2, 3, 4, 5|1" }] } }
    - { do: typeMath, name: k, value: "3", expect: { showsOf: [{ name: p, shows: "1, 2, 3, 4, 5|1, 2, 3" }] } }
expectedFailures:
    js:
        ref: "#4282, #4306"
        reason: "the extend's larger maxNumber is ignored, and no info where a reader could leave a maxNumber blank"
        fails:
            - "after the load: p shows"
            - 'no info at "maxNumber=\"$m\""'
            - 'no info at "maxNumber=\"$k\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "maxNumber=\"$m\""'
            - 'no info at "maxNumber=\"$k\""'
```
