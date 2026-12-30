# `<shuffle>`

What a `<shuffle>` makes: its items, each once, in an order drawn from the document's variant. This
is a tag spec ([README](README.md)): each statement has an id from what it says, and under it the
cases that check it, run on the JavaScript core and the cells core.

A shuffle is a selection, and what every selection does is the principles': it draws its order
once, from the variant, and never again, not on a reload (CHOICES-1.1); the same variant draws the
same order (CHOICES-1.6). It is also a list:

- **Its items** are found as a `<list>`'s are, with one type decided at load; a wrapper of several
  is one item, moved whole; items of two types are an error unless `type` is written, which
  converts an item of another value type, as on a `<list>` (LISTS-2.5). A word needs `type="text"` (TYPES-2.6).
- **It shows** its items separated by commas, `$sh[2]` is the second in the order drawn, and
  `numItems` is its own (LISTS-1.1, LISTS-1.2, LISTS-1.3). A hidden item isn't drawn but still
  counts (LISTS-1.5).
- **A write to the shuffle as a whole** is refused (ACTIONS-1.4, INTERACTION-1.7).

In the cases, `«a»` is a value the variant draws, the same wherever it appears.

## The order

### shuffle.items: a shuffle holds each of its items once, in an order the variant draws

**Statement.** A shuffle holds the same items it is given, each once, in an order drawn from the
variant: sorting it gives what sorting its items gives, and it has as many. No items is an empty
shuffle, which shows nothing, and one item is itself. A change to an item's value shows in the
item's place in the order drawn: the shuffle doesn't draw again.

```yaml case
name: a shuffle holds each item once, in the order drawn
variants: [1, 2]
doenetML: <p><shuffle name="sh">1 2 3 4</shuffle></p><p><sort>$sh</sort></p><p>$sh[1]</p>
expect:
    shows: "«a», «b», «c», «d» 1, 2, 3, 4 «a»"
    references:
        - { ref: $sh.numItems, value: 4 }
```

```yaml case
principle: LISTS-2.5
name: a list among the items is its entries, each drawn on its own, and text beside them is read as their type
variants: [1, 2]
doenetML: <setup><list name="l">5 6</list></setup><p><shuffle name="sh"><math>3</math> 4 <list>1 2</list>$l</shuffle></p><p><sort>$sh</sort></p>
expect:
    shows: "«a», «b», «c», «d», «e», «f» 1, 2, 3, 4, 5, 6"
    references:
        - { ref: $sh.numItems, value: 6 }
```

```yaml case
principle: LISTS-2.5
name: a reference to a list of texts among typed items is its entries, each an item
variants: [1, 2]
doenetML: <setup><list name="n" type="text">Ann Cal Bob</list></setup><p><shuffle name="sh" type="text">$n Zoe</shuffle></p><p><sort>$sh</sort></p>
expect:
    shows: "«a», «b», «c», «d» Ann, Bob, Cal, Zoe"
    references:
        - { ref: $sh.numItems, value: 4 }
```

```yaml case
principle: LISTS-2.5
name: texts and lists of texts among the items are texts, each drawn on its own
variants: [1, 2]
doenetML: <p><shuffle name="sh"><text>apple</text><text>banana</text><list type="text">hello there</list><text>above</text><list type="text">9 10</list></shuffle></p><p><sort>$sh</sort></p>
expect:
    shows: "«a», «b», «c», «d», «e», «f», «g» 10, 9, above, apple, banana, hello, there"
    references:
        - { ref: $sh.numItems, value: 7 }
```

```yaml case
principle: LISTS-2.5
name: numbers and lists of numbers among the items are each drawn on their own
variants: [1, 2]
doenetML: <p><shuffle name="sh"><number>10</number><number>11</number><list type="number">101 102</list><number>-5</number><list type="number">1 2</list><number>-99</number></shuffle></p><p><sort>$sh</sort></p>
expect:
    shows: "«a», «b», «c», «d», «e», «f», «g», «h» -99, -5, 1, 2, 10, 11, 101, 102"
    references:
        - { ref: $sh.numItems, value: 8 }
```

```yaml case
principle: TYPES-2.6
name: written items typed math are maths, each once
variants: [1, 2]
doenetML: <p><shuffle name="sh" type="math">a b 10 9 x</shuffle></p><p><sort>$sh</sort></p>
expect:
    shows: "«a», «b», «c», «d», «e» 9, 10, a, b, x"
    references:
        - { ref: $sh.numItems, value: 5 }
```

```yaml case
principle: TYPES-2.6
name: written items typed number are numbers, each once
variants: [1, 2]
doenetML: <p><shuffle name="sh" type="number">101 542 1/4 51</shuffle></p><p><sort>$sh</sort></p>
expect:
    shows: "«a», «b», «c», «d» 0.25, 51, 101, 542"
    references:
        - { ref: $sh.numItems, value: 4 }
```

```yaml case
principle: TYPES-2.6
name: written items typed text are texts, each once
variants: [1, 2]
doenetML: <p><shuffle name="sh" type="text">apple banana 10 9 above</shuffle></p><p><sort>$sh</sort></p>
expect:
    shows: "«a», «b», «c», «d», «e» 10, 9, above, apple, banana"
    references:
        - { ref: $sh.numItems, value: 5 }
```

```yaml case
principle: LISTS-1.2
name: an index reaches every item, the entries of a list among them too
variants: [1, 2]
doenetML: <shuffle name="xs"><math>x</math><list>a b</list><math>q</math><list>1 2</list></shuffle><p><sort>$xs[1] $xs[2] $xs[3] $xs[4] $xs[5] $xs[6]</sort></p>
expect:
    shows: "«a», «b», «c», «d», «e», «f» 1, 2, a, b, q, x"
```

```yaml case
name: an item dragged shows in its place, and the order of the others is kept
variants: [1, 2]
doenetML: |
    <graph><point name="A">(0,1)</point><point name="B">(-2,1)</point><point name="C">(7,1)</point></graph>
    <setup><shuffle name="sh">$A $B $C</shuffle></setup>
    <p>start [$sh[1]] [$sh[2]] [$sh[3]] end</p>
expect: { shows: "[graph: point, point, point] «x»[(0, 1)]«y»" }
steps:
    - do: drag
      name: A
      to: [-8, 9]
      expect: { shows: "[graph: point, point, point] «x»[(-8, 9)]«y»" }
    - do: drag
      name: A
      to: [4, 5]
      expect: { shows: "[graph: point, point, point] «x»[(4, 5)]«y»" }
```

```yaml case
name: another variant draws another order
doenetML: <p><shuffle>1 2 3 4 5 6 7 8 9</shuffle></p>
expect: { shows: "«a»" }
steps:
    - do: load
      variant: 2
      expect: { shows: "«≠a»" }
```

```yaml case
name: no items is an empty shuffle, and one item is itself
doenetML: <p>a<shuffle/>b</p><p>c<shuffle>7</shuffle>d</p>
expect: { shows: "ab c7d" }
```

```yaml case
name: a change to an item shows in its place, and the shuffle doesn't draw again
variants: [1, 2]
doenetML: |
    <mathInput name="mi" prefill="1"/><shuffle name="sh">$mi 2 3 4 5</shuffle>
    <p><indexOf target="$mi">$sh</indexOf></p><p><sort>$sh</sort></p>
expect: { shows: "[1] «s» «i» 1, 2, 3, 4, 5" }
steps:
    - do: typeMath
      name: mi
      value: "9"
      expect: { shows: "[9] «t» «i» 2, 3, 4, 5, 9" }
```

```yaml case
principle: LISTS-1.5
name: a hidden item isn't drawn
doenetML: <p><shuffle><number hide>3</number></shuffle>|<sort><shuffle><number hide>3</number><number>1</number><number>2</number></shuffle></sort></p>
expect: { shows: "|1, 2" }
```

```yaml case
principle: CHOICES-2.10
name: a shuffle of three has a variant for each of the six orders of its items
doenetML: <p name="p"><shuffle name="sh"><text>red</text><text>blue</text><text>green</text></shuffle></p><p name="q"><sort>$sh</sort></p>
expect: { variantNames: [a, b, c, d, e, f], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "blue, green, red" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 7, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
principle: CHOICES-2.10
name: a shuffle of items written with extend has a variant for each of their orders
doenetML: |
    <text name="red">red</text> <text name="blue">blue</text> <text name="green">green</text>
    <p name="p"><shuffle name="sh"><text extend="$red"/><text extend="$blue"/><text extend="$green"/></shuffle></p><p name="q"><sort>$sh</sort></p>
expect: { variantNames: [a, b, c, d, e, f], showsOf: [{ name: p, shows: "«a»" }, { name: q, shows: "blue, green, red" }] }
steps:
    - { do: load, variant: 2, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«b»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 3, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«c»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 4, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«d»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 5, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«e»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 6, expect: { showsOf: [{ name: p, shows: "«≠a»" }, { name: p, shows: "«≠b»" }, { name: p, shows: "«≠c»" }, { name: p, shows: "«≠d»" }, { name: p, shows: "«≠e»" }, { name: q, shows: "blue, green, red" }] } }
    - { do: load, variant: 7, expect: { variant: 1, showsOf: [{ name: p, shows: "«a»" }] } }
```

```yaml case
name: references written side by side in a shuffle are one item, their product
principle: LISTS-1.6
doenetML: |
    <number name="x">10</number><number name="y">3</number>
    <p name="p"><shuffle name="s" type="number">$x$y 30</shuffle>; $s.numItems</p>
expect: { showsOf: [{ name: p, shows: "30, 30; 2" }] }
expectedFailures:
    cells:
        ref: "#5686"
        reason: "each reference is an item of its own"
        fails:
            - "after the load: p shows"
```

### shuffle.follows: a shuffle holds every item when it has more or fewer

**Statement.** When the items are more or fewer (a sequence's length, a list read from an input),
the shuffle holds each of them once.

```yaml case
name: a shuffle holds every item when there are more or fewer
doenetML: <mathInput name="n" prefill="3"/><shuffle name="sh"><sequence length="$n"/></shuffle><p><sort>$sh</sort></p>
expect: { shows: "[3] «a» 1, 2, 3", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - do: typeMath
      name: n
      value: "5"
      expect: { shows: "[5] «b» 1, 2, 3, 4, 5" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] «c» 1, 2" }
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
