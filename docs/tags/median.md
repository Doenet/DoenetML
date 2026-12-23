# `<median>`

What a `<median>` makes: the middle of its items' values. This is a tag spec ([README](README.md)):
each statement has an id from what it says, and under it the cases that check it, run on the
JavaScript core and the cells core.

What it shares with the other list operators is the principles': its items are found as a
`<list>`'s are, and a wrapper of several is one item it can't use, an error at load at the tag
(LISTS-2.5); an item of another value type, such as a `<text>`, converts as in a `<list>` with
`type` written, with no error (LISTS-2.5, LISTS-2.8); a number computed from a blank is a blank (VALUES-2.3).

## The value

### median.middle: the middle value, or the mean of the two middle ones

**Statement.** A median orders its items' values and gives the middle one, or, for an even number
of items, the mean of the two in the middle. The order written doesn't matter. A median is a
number: an item with no numerical value makes it `NaN`, and a blank item a blank (VALUES-2.3). No items is a blank: a warning at the median when the DoenetML shows it has no items, and an
info when a value leaves it none for now (DIAGNOSTICS-2.2).

```yaml case
name: the middle value, or the mean of the two middle ones, whatever the order written
doenetML: <p><median>9 1 2</median> <median>10 1 3 2</median> <median>5</median></p>
expect: { shows: "2 2.5 5" }
```

```yaml case
name: an item with no numerical value makes it NaN
doenetML: <p><median>x 1</median> <median>1 2 x</median></p>
expect: { shows: "NaN NaN" }
expectedFailures:
    cells:
        ref: "#3645"
        reason: "NaN is shown \\mathrm{NaN}"
        fails:
            - "after the load: shows"
```

```yaml case
principle: VALUES-2.3
name: a blank item makes it a blank
doenetML: <p><median><math/> 1 3</median></p>
expect: { shows: "＿" }
```

```yaml case
name: it follows its items
doenetML: <mathInput name="mi" prefill="2"/><p><median>1 $mi 9</median></p>
expect: { shows: "[2] 2" }
steps:
    - do: typeMath
      name: mi
      value: "7"
      expect: { shows: "[7] 7" }
```

```yaml case
name: a reference to a list is its entries
doenetML: <list name="l" type="number">10 1 3 2</list><p><median>$l</median></p>
expect: { shows: "10, 1, 3, 2 2.5" }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items written is a blank, with a warning
doenetML: <p>a<median/>b</p>
expect:
    shows: "a＿b"
    diagnostics:
        - { level: warning, marks: <median/> }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: no items for now, from a value, is a blank, with an info
doenetML: <mathInput name="n" prefill="2"/><p><median><sequence length="$n"/></median></p>
expect: { shows: "[2] 1.5" }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] ＿"
          diagnostics:
              - { level: info, marks: <median><sequence length="$n"/></median> }
expectedFailures:
    js:
        ref: "#4235"
        reason: "no info"
        fails:
            - 'after step 1 (typeMath): no info at "<median><sequence length=\"$n\"/></median>"'
    cells:
        ref: "#4176"
        reason: "a <sequence> whose length is read from a value is an error, cells-no-default-prop, so the info can't be seen (#4235)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<median><sequence length=\"$n\"/></median>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "<median><sequence length=\"$n\"/></median>"'
            - 'after step 1 (typeMath): unexpected error cells-no-default-prop at "<median><sequence length=\"$n\"/></median>"'
```

```yaml case
name: a median is a number, and not one when an item has no numerical value
doenetML: <p><median name="a"><number>3</number><number>17</number><number>5-4</number></median> <median name="b">1 4 5 10000</median> <median name="c">1 4 5 x+1</median></p>
expect:
    shows: "3 4.5 NaN"
    references:
        - { ref: $a.isNumber, value: true }
        - { ref: $b.isNumber, value: true }
        - { ref: $c.isNumber, value: false }
expectedFailures:
    cells:
        ref: "#3645, #2987"
        reason: "NaN is shown \\mathrm{NaN}, and a median has no isNumber"
        fails:
            - "after the load: shows"
            - "after the load: $a.isNumber is"
            - "after the load: $b.isNumber is"
            - "after the load: $c.isNumber is"
```
