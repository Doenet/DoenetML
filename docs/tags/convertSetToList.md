# `<convertSetToList>`

What a `<convertSetToList>` makes: the elements of a set, as a list. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

## The value

### convertSetToList.value: a set's distinct elements, as a list in the order written

**Statement.** A convertSetToList of a set is a list of the set's elements, each once, in the
order they are first written: `{1,2,3,2,1}` is `1, 2, 3`. A value that isn't a set, such as a
tuple, is kept as it is. A set whose elements come from references to values written later in the
document is converted as its elements resolve.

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
