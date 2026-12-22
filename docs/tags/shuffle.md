# `<shuffle>`

What a `<shuffle>` makes: its items, each once, in an order drawn from the document's variant. This
is a tag spec ([README](README.md)): each statement has an id from what it says, and under it the
cases that check it, run on the JavaScript core and the cells core.

A shuffle is a selection, and what every selection does is the principles': it draws its order
once, from the variant, and never again, not on a reload (CHOICES-1.1); the same variant draws the
same order (CHOICES-1.6). It is also a list:

- **Its items** are found as a `<list>`'s are, with one type decided at load; a wrapper of several
  is one item, moved whole (LISTS-2.5). A word needs `type="text"` (TYPES-2.6).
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
name: another variant draws another order
doenetML: <p><shuffle>1 2 3 4 5 6 7 8 9</shuffle></p>
expect: { shows: "«a»" }
steps:
    - do: load
      variant: 2
      expect: { shows: "«≠a»" }
expectedFailures:
    cells:
        ref: "#4183"
        reason: "the same order in every variant"
        fails:
            - "after step 1 (load): shows"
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
expectedFailures:
    cells:
        ref: "#4178"
        reason: "a hidden item is drawn"
        fails:
            - "after the load: shows"
```

### shuffle.follows: a shuffle holds every item when it has more or fewer

**Statement.** When the items are more or fewer (a sequence's length, a list read from an input),
the shuffle holds each of them once.

```yaml case
name: a shuffle holds every item when there are more or fewer
doenetML: <mathInput name="n" prefill="3"/><shuffle name="sh"><sequence length="$n"/></shuffle><p><sort>$sh</sort></p>
expect: { shows: "[3] «a» 1, 2, 3" }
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
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<shuffle name=\"sh\"><sequence length=\"$n\"/></shuffle>"'
            - 'after the load: unexpected error cells-boxed-referent at "<sort>$sh</sort>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<shuffle name=\"sh\"><sequence length=\"$n\"/></shuffle>"'
            - 'after step 1 (typeMath): unexpected error cells-boxed-referent at "<sort>$sh</sort>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-no-default-prop at "<shuffle name=\"sh\"><sequence length=\"$n\"/></shuffle>"'
            - 'after step 2 (typeMath): unexpected error cells-boxed-referent at "<sort>$sh</sort>"'
```
