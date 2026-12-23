# `<convertSetToList>`

What a `<convertSetToList>` makes: the elements of a set, as a list. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

## The value

### convertSetToList.value: a set's distinct elements, as a list in the order written

**Statement.** A convertSetToList of a set is a list of the set's elements, each once, in the order
they are first written: `{1,2,3,2,1}` is `1, 2, 3`. A value that isn't a set, such as a tuple, is
kept as it is. `{}`, the empty set (LISTS-2.9), has no elements, so it is an empty list, which shows
nothing (LISTS-1.7) and adds nothing wherever it is used: a `<count>` of it is 0, and it puts no
term in a `<sum>` and no entry in a `<list>`. A set whose elements come from references to values
written later in the document is converted as its elements resolve.

```yaml case
principle: REFERENCES-2.4
name: a set written, a set referenced, a tuple, a list converted again, and an extend
doenetML: |
    <p name="p1"><math name="math1">{1,2,3,2,1}</math> <math name="math2">(1,2,3,2,1)</math></p>
    <p name="p2"><convertSetToList name="math3">{1,2,3,1}</convertSetToList>|<convertSetToList name="c1">$math1</convertSetToList>|<convertSetToList name="c2">$math2</convertSetToList>|<convertSetToList name="c3">$math3</convertSetToList>|<convertSetToList>{3,1,2}</convertSetToList></p>
    <p name="p3"><convertSetToList extend="$c1"/>|<convertSetToList extend="$c2"/>|<convertSetToList extend="$c3"/></p>
expect:
    showsOf:
        - { name: p1, shows: "\\{ 1, 2, 3, 2, 1 \\} ( 1, 2, 3, 2, 1 )" }
        - { name: p2, shows: "1, 2, 3|1, 2, 3|( 1, 2, 3, 2, 1 )|1, 2, 3|3, 1, 2" }
        - { name: p3, shows: "1, 2, 3|( 1, 2, 3, 2, 1 )|1, 2, 3" }
```

```yaml case
principle: REFERENCES-2.4
name: a set whose elements are referenced before they are written
doenetML: |
    <p name="p1"><convertSetToList name="c"><math>{$m,$n,$k,$m}</math></convertSetToList>|<convertSetToList extend="$c"/></p>
    <setup><math name="m">7</math><number extend="$n3" name="n2"/><math extend="$num1" name="n"/><math name="num1" simplify>$n2+$num2</math><math name="num2" simplify>$n3+$num3</math><number extend="$num3" name="n3"/><number name="num3">1</number><number name="k">-4</number></setup>
expect:
    showsOf:
        - { name: p1, shows: "7, 3, -4|7, 3, -4" }
```

```yaml case
principle: LISTS-2.9
name: the empty set is an empty list, which shows nothing
doenetML: <p>[<convertSetToList name="c">{}</convertSetToList>] [<convertSetToList extend="$c"/>]</p>
expect: { shows: "[] []" }
expectedFailures:
    cells:
        ref: "#4705"
        reason: "a written {} is a set holding a blank, so the list is a blank"
        fails:
            - "after the load: shows"
```

```yaml case
principle: LISTS-1.7
name: the empty set converted adds nothing where it is used, counts 0, no term in a sum, no entry in a list
doenetML: <setup><convertSetToList name="c">{}</convertSetToList></setup><p><count>$c</count>|<sum>$c 2</sum>|<list>$c 1</list></p>
expect: { shows: "0|2|1" }
expectedFailures:
    js:
        ref: "#4729"
        reason: "counts as one entry: 1, () + 2 and , 1"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4705"
        reason: "a written {} is a set holding a blank: 1, (＿) + 2 and ＿, 1"
        fails:
            - "after the load: shows"
```

### convertSetToList.unordered: the list compares in any order

**Statement.** A convertSetToList acts as a `<list unordered>` holding the set's elements: the tag
sets `unordered` itself. So wherever a `<list unordered>` compares in any order, so does it: in a
`<boolean>` and as an answer's award (ANSWERS-1.8). It is still shown in the order its elements
are first written.

```yaml case
name: in a boolean, a converted set equals a list of its elements in any order
doenetML: <p><convertSetToList name="c">{1,2,3}</convertSetToList>|<boolean>$c = <list>3 2 1</list></boolean>|<boolean>$c = <list>1 2 3</list></boolean>|<boolean>$c = <list>1 2 4</list></boolean>|<boolean>$c = <list>3 2</list></boolean></p>
expect: { shows: "1, 2, 3|true|true|false|false" }
expectedFailures:
    cells:
        ref: "#4722"
        reason: "the converted set is compared in order"
        fails:
            - "after the load: shows"
```

```yaml case
principle: ANSWERS-1.8
name: as an answer's award, a converted set takes its elements in any order
doenetML: <answer name="a"><mathInput name="mi" list/><award><convertSetToList>{1,2,3}</convertSetToList></award></answer><answer name="b"><mathInput name="mj" list/><award><convertSetToList>{1,2,3}</convertSetToList></award></answer><p>$a.creditAchieved $b.creditAchieved</p>
expect: { shows: "[answer] [answer] 0 0" }
steps:
    - { do: typeMath, name: mi, value: "3, 2, 1", expect: {} }
    - { do: submit, name: a, expect: {} }
    - { do: typeMath, name: mj, value: "3, 2, 4", expect: {} }
    - do: submit
      name: b
      expect: { shows: "[answer] [answer] 1 0" }
expectedFailures:
    cells:
        ref: "#4722"
        reason: "the converted set is compared in order"
        fails:
            - "after step 4 (submit): shows"
```
