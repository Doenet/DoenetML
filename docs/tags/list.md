# `<list>`

What a `<list>` is, and the typed list tags written in its place. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

Almost everything a list does is the principles': `<list>` is the one tag for a list, and its type
is decided at load (LISTS-1.8, LISTS-2.8); its items are found, typed and compared by one rule
(LISTS-2.5); it shows, is read and is indexed as its entries (LISTS-1.1, LISTS-1.2); `numItems` is
its own (LISTS-1.3, LISTS-2.3); its display settings reach its entries (INHERITANCE-1.8); a copy
of it follows COPIES. This spec states only what the typed list tags add.

## The typed list tags

### list.typed-tags: `<numberList>`, `<mathList>` and `<textList>` are a `<list>` of their type

**Statement.** `<numberList>`, `<mathList>` and `<textList>` (and the other typed list tags) are
being phased out (#2678). Each is read as a `<list>` with that `type`, `type="number"`, `"math"` or
`"text"`, with a deprecation warning at the tag. Everything a `<list>` of that type does, it does:
its items are references, values written, the values an operator, a sampler or a repeat makes; its
entries are read by index, a computed one included, in a formula; `displayDecimals` and the other
display settings reach its entries; `copy` and `copyWithState` copy it as they copy a list.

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
principle: INHERITANCE-1.8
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
        - level: warning
          marks: <numberList name="l"><repeatForSequence length="$n" valueName="v"><number>$v^2</number></repeatForSequence></numberList>
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          shows: "[3] 1, 4, 9 4 3"
          diagnostics:
              - level: warning
                marks: <numberList name="l"><repeatForSequence length="$n" valueName="v"><number>$v^2</number></repeatForSequence></numberList>
expectedFailures:
    cells:
        ref: "#3822"
        reason: "a repeat inside the list is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<numberList name=\"l\"><repeatForSequence length=\"$n\" valueName=\"v\"><number>$v^2</number></repeatForSequence></numberList>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<numberList name=\"l\"><repeatForSequence length=\"$n\" valueName=\"v\"><number>$v^2</number></repeatForSequence></numberList>"'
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
principle: COPIES-1.3
name: a copyWithState keeps a selection's draws among the items
doenetML: |
    <setup><numberList name="l"><selectFromSequence numToSelect="3" length="100"/></numberList></setup>
    <p>$l</p><numberList name="w" copyWithState="$l"/>
expect:
    shows: "«a» «a»"
    diagnostics:
        - { level: warning, marks: <numberList name="l"><selectFromSequence numToSelect="3" length="100"/></numberList> }
        - { level: warning, marks: <numberList name="w" copyWithState="$l"/> }
```

```yaml case
principle: COPIES-1.1
name: a copy draws a selection among the items again
variants: [1, 2]
doenetML: |
    <setup><numberList name="l"><selectFromSequence numToSelect="3" length="1000"/></numberList></setup>
    <p>$l</p><numberList name="c" copy="$l"/>
expect:
    shows: "«a» «≠a»"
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
expectedFailures:
    cells:
        ref: "#4273"
        reason: "an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<numberList name=\"l\"><conditionalContent><case condition=\"$b\"><number>1</number></case><else><number>2</number></else></conditionalContent><number>5</number></numberList>"'
            - "after step 1 (setBoolean): shows"
            - 'after step 1 (setBoolean): unexpected error cells-no-default-prop at "<numberList name=\"l\"><conditionalContent><case condition=\"$b\"><number>1</number></case><else><number>2</number></else></conditionalContent><number>5</number></numberList>"'
```
