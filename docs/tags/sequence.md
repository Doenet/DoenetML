# `<sequence>`

What a `<sequence>` makes: a list of numbers, letters or maths, counted from `from` by `step`,
toward `to`, or `length` of them, with some values left out (`exclude`). Its cases are run on both
cores, under `Principle cases > <core> core > tags/sequence.md`; the format is in
[the tag specs' README](README.md).

What every list does is the principles': its items show separated by commas, and `$s[k]` is its
k-th entry (LISTS-1.1, LISTS-1.2); a list written as text is split by one rule (LISTS-1.6). What a
sequence shares with every generated list:

- **The count.** How many values a sequence has, when floating point leaves its count just below a
  whole number, is the one rule every sequence counts by (CHOICES-2.5): `<sequence>`,
  `<selectFromSequence>`, `<repeatForSequence>` and `<animateFromSequence>` alike. Its cases are
  under CHOICES-2.5.
- **Its entries are fixed** unless `fixed="false"` is written on it or a container of it
  (INHERITANCE-2.3): a drag or an entry that would change one is refused. What a value written
  into an entry that isn't fixed becomes is `sequence.written-entry`.
- **Its display settings** act on its entries, and pass to a reference to one (INHERITANCE-1.8).
- **A parameter is read as its type** (ATTRIBUTES-1.1): `from="2-5"` is −3, and a parameter that
  is one reference reads that value as it changes (ATTRIBUTES-1.2).

`<repeatForSequence>` goes over the values a sequence with its attributes would have
([its spec](repeatForSequence.md)); `<selectFromSequence>` selects from them.

## The values

### sequence.parameters: `from`, `to`, `step` and `length` decide the values

**Statement.** A sequence counts from `from` by `step`. With nothing written, it is the ten
numbers from 1 to 10. What isn't written is found from what is:

- `from` is 1 and `step` is 1, unless they follow from what is written; without `to`, there are
  `length` values, 10 by default.
- With `to`, the values stop at the last one that doesn't go past `to`: `from="-3" to="4.1"` ends
  at 4. A step that goes away from `to` gives no values, so `from="5" to="1"` has none, and
  `from="5" to="1" step="-1"` counts down.
- With `to` and no `from`, the sequence ends at `to`: it has `length` values, or as many as it
  would have from 1, counted back from `to` by the step (`to="21" step="3"` is 3, 6, …, 21).
- With `from`, `to` and `length`, the step is what spaces `length` values from `from` to `to`; a
  `length` of 1 is `from` alone.
- With all four written, `from`, `to` and `step` decide, and `length` is ignored, with a warning at
  `length` (DIAGNOSTICS-2.8, an attribute that overspecifies).
- A `length` that isn't a whole number is rounded to the nearest one, written or read from a value,
  as an integer attribute is (ATTRIBUTES-1.1): `length="2.5"` gives 3 values, and `length="-0.4"`
  rounds to 0, no values.

How many values there are, where floating point leaves a count just short of a whole number, is
CHOICES-2.5's rule. A parameter may be an expression, written or through references, and a
parameter that reads a value that changes, such as an input, follows it.

```yaml case
name: with nothing written, a sequence is the numbers 1 to 10
doenetML: <p><sequence/></p>
expect: { shows: "1, 2, 3, 4, 5, 6, 7, 8, 9, 10" }
```

```yaml case
name: from, step or length alone, with the others from 1 by 1, ten values
doenetML: <p><sequence from="-4"/></p><p><sequence step="-2"/></p><p><sequence length="5"/></p>
expect:
    shows: "-4, -3, -2, -1, 0, 1, 2, 3, 4, 5 1, -1, -3, -5, -7, -9, -11, -13, -15, -17 1, 2, 3, 4, 5"
```

```yaml case
name: with from and a step or a length, no to
doenetML: <p><sequence from="2" step="-4"/></p><p><sequence from="11" length="3"/></p><p><sequence step="5" length="6"/></p><p><sequence from="8" step="-2" length="5"/></p>
expect:
    shows: "2, -2, -6, -10, -14, -18, -22, -26, -30, -34 11, 12, 13 1, 6, 11, 16, 21, 26 8, 6, 4, 2, 0"
```

```yaml case
name: from and to count by 1, and stop before passing to
doenetML: <p><sequence from="-3" to="4"/></p><p><sequence from="-3" to="4.1"/></p>
expect: { shows: "-3, -2, -1, 0, 1, 2, 3, 4 -3, -2, -1, 0, 1, 2, 3, 4" }
```

```yaml case
name: with to and no from, the sequence ends at to
doenetML: <p><sequence to="3"/></p><p><sequence to="21" step="3"/></p><p><sequence to="-8" length="4"/></p><p><sequence to="8" step="-2" length="5"/></p>
expect: { shows: "1, 2, 3 3, 6, 9, 12, 15, 18, 21 -11, -10, -9, -8 16, 14, 12, 10, 8" }
```

```yaml case
name: from, to and step, and a step away from to gives no values
doenetML: <p>a<sequence from="9" to="2" step="-2"/>b</p><p>c<sequence from="1" to="5" step="-1"/>d</p><p>e<sequence from="5" to="1"/>f</p><p><sequence from="5" to="1" step="-1"/></p>
expect: { shows: "a9, 7, 5, 3b cd ef 5, 4, 3, 2, 1" }
```

```yaml case
name: from, to and length give the step
doenetML: <p><sequence from="-5" to="5" length="6"/></p>
expect: { shows: "-5, -3, -1, 1, 3, 5" }
```

```yaml case
name: a length of 0 has no values, and a length of 1 with from and to is from
doenetML: <p>a<sequence length="0"/>b</p><p>c<sequence from="3" to="5" length="0"/>d</p><p>e<sequence from="2" to="5" length="1"/>f</p>
expect: { shows: "ab cd e2f" }
```

```yaml case
principle: [ATTRIBUTES-1.1, ATTRIBUTES-1.3]
name: a parameter may be an expression, written or through references
doenetML: |
    <p><sequence from="2-5" to="3+1"/></p>
    <number name="lo"><min>5 9</min></number><number name="hi"><max>13 2</max></number>
    <p><sequence from="$lo" to="$hi"/></p>
expect: { shows: "-3, -2, -1, 0, 1, 2, 3, 4 5 13 5, 6, 7, 8, 9, 10, 11, 12, 13" }
```

```yaml case
principle: [ATTRIBUTES-1.2]
name: a parameter and hide read from inputs follow them
doenetML: |
    <mathInput name="n" prefill="2"/><booleanInput name="h"/>
    <p>a<sequence length="$n" hide="$h"/>b</p>
expect: { shows: "[2] [false] a1, 2b" }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect: { shows: "[4] [false] a1, 2, 3, 4b" }
    - do: setBoolean
      name: h
      value: true
      expect: { shows: "[4] [true] ab" }
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] [true] ab" }
    - do: setBoolean
      name: h
      value: false
      expect: { shows: "[3] [false] a1, 2, 3b" }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: with all four written, length is ignored, with a warning at it
doenetML: <p><sequence from="1" to="10" step="3" length="2"/></p>
expect:
    shows: "1, 4, 7, 10"
    diagnostics:
        - { level: warning, marks: length="2" }
expectedFailures:
    js:
        ref: "#3802"
        reason: "the document doesn't load"
        fails:
            - "does not load: Error: Can't define from, to, step, and length for sequence"
    cells:
        ref: "#3802"
        reason: "an error box in place of the sequence"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "length=\"2\""'
            - 'after the load: unexpected error cells-unsupported at "<sequence from=\"1\" to=\"10\" step=\"3\" length=\"2\"/>"'
```

```yaml case
principle: [ATTRIBUTES-1.1, DIAGNOSTICS-2.2]
name: a length that isn't a whole number is rounded to the nearest one, written or from a value
doenetML: |
    <p>a<sequence length="2.5"/>b</p>
    <p>c<sequence length="3.4"/>d</p>
    <p>e<sequence from="1" to="2" length="2.5"/>f</p>
    <p>i<sequence length="-0.4"/>j</p>
    <mathInput name="n" prefill="2"/><p>g<sequence length="$n"/>h</p>
expect: { shows: "a1, 2, 3b c1, 2, 3d e1, 1.5, 2f ij [2] g1, 2h" }
steps:
    - do: typeMath
      name: n
      value: "2.5"
      expect: { shows: "a1, 2, 3b c1, 2, 3d e1, 1.5, 2f ij [2.5] g1, 2, 3h" }
    - do: typeMath
      name: n
      value: "-1"
      expect:
          shows: "a1, 2, 3b c1, 2, 3d e1, 1.5, 2f ij [-1] gh"
          diagnostics:
              - { level: info, marks: length="$n" }
expectedFailures:
    js:
        ref: "#3798"
        reason: "the info for a negative length from a value marks the whole tag"
        fails:
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
            - 'after step 2 (typeMath): unexpected info doenet-i0012 at "<sequence length=\"$n\"/>"'
    cells:
        ref: "#3798"
        reason: "a negative length from a value gives no info"
        fails:
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
```

### sequence.letters: `type="letters"` counts letters

**Statement.** With `type="letters"`, the values are letters, counted as a column of a spreadsheet
is named: `a` to `z`, then `aa`, `ab`, …, `az`, `ba`, …. `from` and `to` are letters, read without
regard to case, and `step` and `length` are numbers, as for numbers; with nothing written, the
letters are `a` to `j`. The values are lowercase, or uppercase when `from` is, whatever the case of
`to`; with no `from`, they take the case of `to`. A sequence of letters never goes before `a`,
counted down from `from` or back from `to`: it has fewer values instead. Its step is a whole
number: a `step` written that isn't is rounded to the nearest one, as an integer attribute is
(ATTRIBUTES-1.1), and one that rounds to 0 can't be honored: it is an error at `step`, and the
sequence is made as if it weren't written (`from="a" to="c" step="0.4"` is `a, b, c`). A step
worked out from `from`, `to` and `length` is rounded toward zero, so the
values never pass `to` and may stop short of it (`from="a" to="d" length="3"` is `a, b, c`, and
`from="q" to="c" length="5"` is `q, n, k, h, e`). Where that rounding makes a step of 0 from one that
isn't (`from="a" to="b" length="4"`: no whole step spaces 4 letters from `a` to `b`), the `length`
can't be honored: it is an error at `length`, and the sequence is made as if it weren't written
(DIAGNOSTICS-2.8); read from a value that can change, the sequence shows nothing, with an info at
`length` (DIAGNOSTICS-2.2). A step of exactly 0 is kept: `from="a" to="a" length="4"` is
`a, a, a, a`.

```yaml case
name: with nothing written, the letters a to j
doenetML: <p><sequence type="letters"/></p>
expect: { shows: "a, b, c, d, e, f, g, h, i, j" }
```

```yaml case
name: the case comes from from, whatever the case of to
doenetML: <p><sequence type="letters" from="c" to="O" length="5"/></p><p><sequence type="letters" from="Y" to="f" step="-4"/></p><p><sequence type="letters" from="A" to="c"/></p>
expect: { shows: "c, f, i, l, o Y, U, Q, M, I A, B, C" }
```

```yaml case
name: with no from, the case comes from to
doenetML: <p><sequence type="letters" to="E"/></p><p><sequence type="letters" to="Q" step="3" length="3"/></p><p><sequence type="letters" to="q" step="3" length="3"/></p>
expect: { shows: "A, B, C, D, E K, N, Q k, n, q" }
```

```yaml case
name: past z come two letters, counted as a spreadsheet's columns
doenetML: <p><sequence type="letters" from="z" length="3"/></p><p><sequence type="letters" from="aZ" step="3" length="4"/></p><p><sequence type="letters" from="zz" length="3"/></p>
expect: { shows: "z, aa, ab az, bc, bf, bi zz, aaa, aab" }
```

```yaml case
name: counted back from to, letters never go before a
doenetML: <p><sequence type="letters" to="q" step="3" length="10"/></p>
expect: { shows: "b, e, h, k, n, q" }
```

```yaml case
name: counted down from from, letters never go before a
doenetML: <p><sequence type="letters" from="c" step="-1"/></p><p><sequence type="letters" from="C" step="-2" length="4"/></p>
expect: { shows: "c, b, a C, A" }
expectedFailures:
    js:
        ref: "#3862"
        reason: "counting down runs past a into punctuation"
        fails:
            - "after the load: shows"
```

```yaml case
# Pinning: both cores round a step worked out from from, to and length down today, and #3792
# decided to keep it when counting up (toward zero): the values stop short of to.
name: counting up, a letters step worked out from from, to and length is rounded down
doenetML: <p><sequence type="letters" from="c" to="Q" length="5"/></p><p><sequence type="letters" from="a" to="d" length="3"/></p>
expect: { shows: "c, f, i, l, o a, b, c" }
```

```yaml case
name: counting down, a letters step worked out from from, to and length is rounded toward zero, never passing to
doenetML: <p><sequence type="letters" from="q" to="c" length="5"/></p><p><sequence type="letters" from="Q" to="b" length="3"/></p>
expect: { shows: "q, n, k, h, e Q, J, C" }
expectedFailures:
    js:
        ref: "#3862"
        reason: "the step is rounded toward minus infinity, so the values pass to: q, m, i, e, a and Q, I, A"
        fails:
            - "after the load: shows"
```

```yaml case
principle: [DIAGNOSTICS-2.8, DIAGNOSTICS-2.2]
name: a length no whole letters step can honor is an error at length, or an info when read from a value
doenetML: |
    <p>x<sequence type="letters" from="a" to="b" length="4"/>y</p>
    <p><sequence type="letters" from="a" to="a" length="4"/></p>
    <mathInput name="n" prefill="2"/><p>z<sequence type="letters" from="a" to="b" length="$n"/>w</p>
expect:
    shows: "xa, b⟦⟧y a, a, a, a [2] za, bw"
    diagnostics:
        - { level: error, marks: length="4" }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect:
          shows: "xa, b⟦⟧y a, a, a, a [4] zw"
          diagnostics:
              - { level: error, marks: length="4" }
              - { level: info, marks: length="$n" }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "xa, b⟦⟧y a, a, a, a [2] za, bw"
          diagnostics:
              - { level: error, marks: length="4" }
expectedFailures:
    js:
        ref: "#3862"
        reason: "the step rounds to 0, giving a, a, a, a, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "length=\"4\""'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no error at "length=\"4\""'
            - 'after step 1 (typeMath): no info at "length=\"$n\""'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no error at "length=\"4\""'
    cells:
        ref: "#3862"
        reason: "a length from a value that no whole step can honor gives no info, and the sequence shows blanks instead of nothing"
        fails:
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no info at "length=\"$n\""'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: counting down, a length no whole letters step can honor is an error at length too
doenetML: <p>u<sequence type="letters" from="b" to="a" length="3"/>v</p>
expect:
    shows: "u⟦⟧v"
    diagnostics:
        - { level: error, marks: length="3" }
expectedFailures:
    js:
        ref: "#3862"
        reason: "the step rounds to -1 past a: b, a, ` with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "length=\"3\""'
```

```yaml case
principle: ATTRIBUTES-1.1
name: a written letters step that isn't whole is rounded to the nearest whole number
doenetML: <p><sequence type="letters" from="a" to="i" step="1.5"/></p><p><sequence type="letters" from="a" step="2.4" length="3"/></p><p><sequence type="letters" from="i" step="-1.5" length="4"/></p>
expect: { shows: "a, c, e, g, i a, c, e i, h, g, f" }
expectedFailures:
    js:
        ref: "#3862"
        reason: "a step that isn't whole counts by it and rounds each letter down: a, b, d, e, g, h for 1.5, and i, g, f, d for -1.5"
        fails:
            - "after the load: shows"
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a written letters step that rounds to 0 is an error at step, and the sequence is made as if it weren't written
doenetML: <p>x<sequence type="letters" from="a" to="c" step="0.4"/>y</p>
expect:
    shows: "xa, b, c⟦⟧y"
    diagnostics:
        - { level: error, marks: step="0.4" }
expectedFailures:
    js:
        ref: "#3862"
        reason: "the step rounds to 0 and each value is rounded down: a, a, a, b, b, c, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "step=\"0.4\""'
```

### sequence.math: `type="math"` counts in maths

**Statement.** With `type="math"`, the values are maths: `from` and `step` may be any expressions,
and each value is the one before it plus the step, simplified. With `from`, `to` and `length`, the
step is found as for numbers, as an expression.

```yaml case
name: the step may be an expression, and is found from from, to and length
doenetML: <p><sequence type="math" from="x" step="h" length="3"/></p><p><sequence type="math" from="3x" to="3y" length="4"/></p>
expect: { shows: "x, h + x, 2 h + x 3 x, 2 x + y, x + 2 y, 3 y" }
```

### sequence.exclude: `exclude` leaves values out

**Statement.** A value equal to one in `exclude` is left out, and the rest keep their order. Numbers
are equal within the round-off of computing them (`exclude="0.3"` leaves out the 0.3 counted as
0.1 + 0.1 + 0.1), letters without regard to case, and maths as maths. `exclude` is a list: of
literals, read as the sequence's type, of expressions, each a value (`exclude="$a $b-$a"`), and of
references to values, lists or other sequences, each of whose values is left out. It follows what it
reads, such as an input, as it changes. Leaving every value out leaves none.

```yaml case
name: values in exclude are left out, numbers within round-off
doenetML: <p><sequence from="1" to="10" exclude="2 6 0"/></p><p><sequence from=".1" to=".8" step=".1" exclude=".3 .6 .7"/></p><p><sequence from="-1.8" step="0.6" length="6" exclude="0"/></p><p>a<sequence from="1" to="3" exclude="3 1 2"/>b</p>
expect: { shows: "1, 3, 4, 5, 7, 8, 9, 10 0.1, 0.2, 0.4, 0.5, 0.8 -1.8, -1.2, -0.6, 0.6, 1.2 ab" }
```

```yaml case
name: exclude follows an input
doenetML: <mathInput name="e" prefill="7"/><p><sequence from="1" to="10" exclude="$e 0 6"/></p>
expect: { shows: "[7] 1, 2, 3, 4, 5, 8, 9, 10" }
steps:
    - do: typeMath
      name: e
      value: "3"
      expect: { shows: "[3] 1, 2, 4, 5, 7, 8, 9, 10" }
    - do: typeMath
      name: e
      value: "12"
      expect: { shows: "[12] 1, 2, 3, 4, 5, 7, 8, 9, 10" }
    - do: typeMath
      name: e
      value: ""
      expect: { shows: "[] 1, 2, 3, 4, 5, 7, 8, 9, 10" }
    - do: typeMath
      name: e
      value: "6"
      expect: { shows: "[6] 1, 2, 3, 4, 5, 7, 8, 9, 10" }
```

```yaml case
name: letters are left out without regard to case
doenetML: <textInput name="t" prefill="C"/><p><sequence type="letters" from="a" to="f" exclude="$t E"/></p>
expect: { shows: "[C] a, b, d, f" }
steps:
    - do: typeText
      name: t
      value: b
      expect: { shows: "[b] a, c, d, f" }
    - do: typeText
      name: t
      value: z
      expect: { shows: "[z] a, b, c, d, f" }
    - do: typeText
      name: t
      value: d
      expect: { shows: "[d] a, b, c, f" }
    - do: typeText
      name: t
      value: ""
      expect: { shows: "[] a, b, c, d, f" }
    - do: typeText
      name: t
      value: e
      expect: { shows: "[e] a, b, c, d, f" }
```

```yaml case
name: maths are left out as maths
doenetML: <mathInput name="e" prefill="x+x+x"/><p><sequence type="math" from="x" step="x" length="6" exclude="2x $e 6x"/></p><p><sequence type="math" from=".1" to=".8" step=".1" exclude=".3 .6 .7"/></p>
expect: { shows: "[x + x + x] x, 4 x, 5 x 0.1, 0.2, 0.4, 0.5, 0.8" }
steps:
    - do: typeMath
      name: e
      value: "5x"
      expect: { shows: "[5 x] x, 3 x, 4 x 0.1, 0.2, 0.4, 0.5, 0.8" }
    - do: typeMath
      name: e
      value: ""
      expect: { shows: "[] x, 3 x, 4 x, 5 x 0.1, 0.2, 0.4, 0.5, 0.8" }
    - do: typeMath
      name: e
      value: "4x"
      expect: { shows: "[4 x] x, 3 x, 5 x 0.1, 0.2, 0.4, 0.5, 0.8" }
    - do: typeMath
      name: e
      value: "12x"
      expect: { shows: "[12 x] x, 3 x, 4 x, 5 x 0.1, 0.2, 0.4, 0.5, 0.8" }
    - do: typeMath
      name: e
      value: "6x"
      expect: { shows: "[6 x] x, 3 x, 4 x, 5 x 0.1, 0.2, 0.4, 0.5, 0.8" }
expectedFailures:
    cells:
        ref: "#3799"
        reason: "a math sequence whose exclude reads a value is cells-unsupported: an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<sequence type=\"math\" from=\"x\"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported at "<sequence type=\"math\" from=\"x\"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<sequence type=\"math\" from=\"x\"'
            - "after step 3 (typeMath): shows"
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "<sequence type=\"math\" from=\"x\"'
            - "after step 4 (typeMath): shows"
            - 'after step 4 (typeMath): unexpected error cells-unsupported at "<sequence type=\"math\" from=\"x\"'
            - "after step 5 (typeMath): shows"
            - 'after step 5 (typeMath): unexpected error cells-unsupported at "<sequence type=\"math\" from=\"x\"'
```

```yaml case
name: exclude takes expressions, lists and other sequences
doenetML: |
    <p><sequence name="every3" hide from="2" to="10" step="3"/><sequence from="1" to="10" exclude="$every3 9"/></p>
    <list name="e1" type="math">4 6</list><list name="e2" type="number">2 8</list><number name="e3">7</number>
    <p><sequence from="1" to="10" exclude="$e1 $e2 $e3"/></p>
    <number name="n1">2</number><number name="n2">6</number>
    <p><sequence from="1" to="10" exclude="$n1 $n2-$n1 $n2/$n1 $n2+1"/></p>
expect: { shows: "1, 3, 4, 6, 7, 10 4, 6 2, 8 7 1, 3, 5, 9, 10 2 6 1, 5, 6, 8, 9, 10" }
```

### sequence.written-entry: a value written into an entry is kept until a parameter changes, unless the change only adds or removes entries at the end

**Statement.** In a sequence that isn't fixed (`fixed="false"`, INHERITANCE-2.3), a value written
into an entry, by an input bound to it or a drag, replaces that entry and is kept, through a reload
too, while the parameters stay as they are. A change that only adds or removes entries at the end
(`length` or `to` alone, while `from` and `step` stay as they are) keeps the values written into
the entries that remain, as REPEATS-1.3 keeps the work in iterations that remain; an entry removed
and brought back is the sequence's own value again. Any other parameter change, such as `from` or
`step`, which move every value, makes every entry the sequence's again, and the written values are
gone; so does a change of `length` or `to` that moves the values, as in a sequence written with
`from`, `to` and `length`, whose step follows all three. `fixed` may read a value, such as an input: while it is true, a write is refused,
and once it is false again, writes are taken. An input bound past the last entry writes nothing.

```yaml case
name: a written entry is kept through a reload, and gone when from changes
doenetML: |
    <mathInput name="from" prefill="1"/>
    <p><sequence name="s" from="$from" to="5" fixed="false"/></p>
    <mathInput name="a" bindValueTo="$s[2]"/>
expect: { shows: "[1] 1, 2, 3, 4, 5 [2]" }
steps:
    - do: typeMath
      name: a
      value: "9"
      expect: { shows: "[1] 1, 9, 3, 4, 5 [9]" }
    - do: reload
      expect: { shows: "[1] 1, 9, 3, 4, 5 [9]" }
    - do: typeMath
      name: from
      value: "2"
      expect: { shows: "[2] 2, 3, 4, 5 [3]" }
expectedFailures:
    cells:
        ref: "#3799"
        reason: 'fixed="false" is ignored: the entry takes no write'
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (reload): shows"
            - "unexpected info doenet-i0054"
```

```yaml case
name: a change of length or to alone keeps the written entries that remain, and an entry brought back is the sequence's
doenetML: |
    <mathInput name="n" prefill="2"/><mathInput name="from" prefill="1"/>
    <p><sequence name="s" from="$from" length="$n" fixed="false"/></p>
    <mathInput name="a" bindValueTo="$s[1]"/><mathInput name="c" bindValueTo="$s[3]"/>
    <mathInput name="t" prefill="3"/>
    <p><sequence name="u" from="1" to="$t" fixed="false"/></p>
    <mathInput name="b" bindValueTo="$u[2]"/>
expect: { shows: "[2] [1] 1, 2 [1] [] [3] 1, 2, 3 [2]" }
steps:
    - do: typeMath
      name: a
      value: "7"
      expect: { shows: "[2] [1] 7, 2 [7] [] [3] 1, 2, 3 [2]" }
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] [1] 7, 2, 3 [7] [3] [3] 1, 2, 3 [2]" }
    - do: typeMath
      name: c
      value: "10"
      expect: { shows: "[3] [1] 7, 2, 10 [7] [10] [3] 1, 2, 3 [2]" }
    - do: typeMath
      name: n
      value: "2"
      expect: { shows: "[2] [1] 7, 2 [7] [] [3] 1, 2, 3 [2]" }
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] [1] 7, 2, 3 [7] [3] [3] 1, 2, 3 [2]" }
    - do: reload
      expect: { shows: "[3] [1] 7, 2, 3 [7] [3] [3] 1, 2, 3 [2]" }
    - do: typeMath
      name: b
      value: "9"
      expect: { shows: "[3] [1] 7, 2, 3 [7] [3] [3] 1, 9, 3 [9]" }
    - do: typeMath
      name: t
      value: "5"
      expect: { shows: "[3] [1] 7, 2, 3 [7] [3] [5] 1, 9, 3, 4, 5 [9]" }
    - do: typeMath
      name: t
      value: "1"
      expect: { shows: "[3] [1] 7, 2, 3 [7] [3] [1] 1 []" }
    - do: typeMath
      name: t
      value: "3"
      expect: { shows: "[3] [1] 7, 2, 3 [7] [3] [3] 1, 2, 3 [2]" }
    - do: typeMath
      name: from
      value: "5"
      expect: { shows: "[3] [5] 5, 6, 7 [5] [7] [3] 1, 2, 3 [2]" }
expectedFailures:
    cells:
        ref: "#3799"
        reason: 'fixed="false" is ignored: no entry takes a write'
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
            - "after step 6 (reload): shows"
            - "after step 7 (typeMath): shows"
            - "after step 8 (typeMath): shows"
            - "after step 9 (typeMath): shows"
            - "after step 10 (typeMath): shows"
            - "unexpected info doenet-i0054"
```

```yaml case
name: with from, to and length written, a change of length or to moves every value, and the written entry is gone
doenetML: |
    <mathInput name="n" prefill="4"/><mathInput name="t" prefill="10"/>
    <p><sequence name="s" from="1" to="$t" length="$n" fixed="false"/></p>
    <mathInput name="a" bindValueTo="$s[2]"/>
expect: { shows: "[4] [10] 1, 4, 7, 10 [4]" }
steps:
    - do: typeMath
      name: a
      value: "9"
      expect: { shows: "[4] [10] 1, 9, 7, 10 [9]" }
    - do: typeMath
      name: n
      value: "10"
      expect: { shows: "[10] [10] 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 [2]" }
    - do: typeMath
      name: a
      value: "0"
      expect: { shows: "[10] [10] 1, 0, 3, 4, 5, 6, 7, 8, 9, 10 [0]" }
    - do: typeMath
      name: t
      value: "19"
      expect: { shows: "[10] [19] 1, 3, 5, 7, 9, 11, 13, 15, 17, 19 [3]" }
expectedFailures:
    cells:
        ref: "#3799"
        reason: 'fixed="false" is ignored: the entry takes no write'
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "unexpected info doenet-i0054"
```

```yaml case
principle: INHERITANCE-2.3
name: fixed read from an input decides whether an entry takes a write, and past the end there is none to write
doenetML: |
    <booleanInput name="fx"/><mathInput name="step" prefill="2"/>
    <p><sequence name="s" from="1" step="$step" to="7" fixed="$fx"/></p>
    <mathInput name="a" bindValueTo="$s[1]"/><mathInput name="b" bindValueTo="$s[2]"/>
expect: { shows: "[false] [2] 1, 3, 5, 7 [1] [3]" }
steps:
    - do: typeMath
      name: b
      value: "0"
      expect: { shows: "[false] [2] 1, 0, 5, 7 [1] [0]" }
    - do: typeMath
      name: a
      value: "21"
      expect: { shows: "[false] [2] 21, 0, 5, 7 [21] [0]" }
    - do: typeMath
      name: step
      value: "3"
      expect: { shows: "[false] [3] 1, 4, 7 [1] [4]" }
    - do: typeMath
      name: step
      value: "7"
      expect: { shows: "[false] [7] 1 [1] []" }
    - do: typeMath
      name: b
      value: "41"
      expect: { shows: "[false] [7] 1 [1] []" }
    - do: typeMath
      name: a
      value: "9"
      expect: { shows: "[false] [7] 9 [9] []" }
    - do: setBoolean
      name: fx
      value: true
      expect: { shows: "[true] [7] 9 [9] []" }
    - do: typeMath
      name: step
      value: "1"
      expect: { shows: "[true] [1] 1, 2, 3, 4, 5, 6, 7 [1] [2]" }
    - do: typeMath
      name: a
      value: "9"
      expect: { shows: "[true] [1] 1, 2, 3, 4, 5, 6, 7 [1] [2]" }
    - do: typeMath
      name: b
      value: "5"
      expect: { shows: "[true] [1] 1, 2, 3, 4, 5, 6, 7 [1] [2]" }
    - do: setBoolean
      name: fx
      value: false
      expect: { shows: "[false] [1] 1, 2, 3, 4, 5, 6, 7 [1] [2]" }
    - do: typeMath
      name: a
      value: "9"
      expect: { shows: "[false] [1] 9, 2, 3, 4, 5, 6, 7 [9] [2]" }
expectedFailures:
    cells:
        ref: "#3799"
        reason: 'fixed is ignored when it is false: the entries take no write'
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 6 (typeMath): shows"
            - "after step 7 (setBoolean): shows"
            - "after step 12 (typeMath): shows"
            - 'after the load: unexpected info doenet-i0054 at "$s[1]"'
            - 'after the load: unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 3 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 3 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 4 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 4 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 5 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 5 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 6 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 6 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 7 (setBoolean): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 7 (setBoolean): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 8 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 8 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 9 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 9 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 10 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 10 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 11 (setBoolean): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 11 (setBoolean): unexpected info doenet-i0054 at "$s[2]"'
            - 'after step 12 (typeMath): unexpected info doenet-i0054 at "$s[1]"'
            - 'after step 12 (typeMath): unexpected info doenet-i0054 at "$s[2]"'
```

## When a parameter is invalid

### sequence.invalid: an invalid parameter

**Statement.** A parameter the DoenetML shows is invalid, a `length` that isn't a number or is below
0 once rounded, a `from` or `to` that isn't a number in a sequence of numbers, a `from` or `to` that isn't
letters in a sequence of letters, a `step` that isn't a number in either, a `type` that isn't `number`, `letters` or `math` (one in another case is applied, with a warning: TYPES-2.5), is an error at
the attribute, and the sequence is made as if it weren't written (DIAGNOSTICS-2.8). A parameter
that reads a value that can change, such as an input, and is invalid while it holds what it holds
(blank, or not a number), makes the sequence show nothing, with an info at the attribute
(DIAGNOSTICS-2.2); once it is valid, the sequence shows its values.

A blank written as a parameter (`from=""`), or a reference to a `<number>` the DoenetML leaves empty,
is ignored: the sequence is made as if it weren't written, with a warning at the attribute
(DIAGNOSTICS-2.8).

```yaml case
principle: DIAGNOSTICS-2.8
name: an invalid literal parameter is an error at the attribute, and is as if not written
doenetML: |
    <p>a<sequence length="-1"/>b</p>
    <p>c<sequence from="1" to="3" step="x"/>d</p>
    <p>e<sequence from="y" length="2"/>f</p>
    <p>g<sequence type="letters" from="1" length="2"/>h</p>
    <p>i<sequence type="bogus" length="2"/>j</p>
    <p>k<sequence from="1" to="x"/>l</p>
    <p>m<sequence type="letters" from="a" to="1"/>n</p>
    <p>o<sequence type="letters" step="q" length="2"/>p</p>
expect:
    shows: "a1, 2, 3, 4, 5, 6, 7, 8, 9, 10⟦⟧b c1, 2, 3⟦⟧d e1, 2⟦⟧f ga, b⟦⟧h i1, 2⟦⟧j k1, 2, 3, 4, 5, 6, 7, 8, 9, 10⟦⟧l ma, b, c, d, e, f, g, h, i, j⟦⟧n oa, b⟦⟧p"
    diagnostics:
        - { level: error, marks: length="-1" }
        - { level: error, marks: step="x" }
        - { level: error, marks: from="y" }
        - { level: error, marks: from="1" }
        - { level: error, marks: type="bogus" }
        - { level: error, marks: to="x" }
        - { level: error, marks: to="1" }
        - { level: error, marks: step="q" }
expectedFailures:
    js:
        ref: "#3798"
        reason: "each shows nothing, with an info (or, for type, a warning) at the whole tag, and no error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "length=\"-1\""'
            - 'after the load: no error at "step=\"x\""'
            - 'after the load: no error at "from=\"y\""'
            - 'after the load: no error at "from=\"1\""'
            - 'after the load: no error at "type=\"bogus\""'
            - 'after the load: no error at "to=\"x\""'
            - 'after the load: no error at "to=\"1\""'
            - 'after the load: unexpected info doenet-i0012 at "<sequence length=\"-1\"/>"'
            - 'after the load: unexpected info doenet-i0013 at "<sequence from=\"1\" to=\"3\" step=\"x\"/>"'
            - 'after the load: unexpected info doenet-i0014 at "<sequence from=\"y\" length=\"2\"/>"'
            - 'after the load: unexpected info doenet-i0015 at "<sequence type=\"letters\" from=\"1\"'
            - 'after the load: unexpected warning doenet-i0048 at "<sequence type=\"bogus\" length=\"2\"/>"'
            - 'after the load: unexpected info doenet-i0014 at "<sequence from=\"1\" to=\"x\"/>"'
            - 'after the load: unexpected info doenet-i0015 at "<sequence type=\"letters\" from=\"a\" to=\"1\"/>"'
            - 'after the load: no error at "step=\"q\""'
            - 'after the load: unexpected info doenet-i0013 at "<sequence type=\"letters\" step=\"q\"'
    cells:
        ref: "#3798"
        reason: "each shows nothing with no diagnostic, but letters from or to 1, an error at the whole tag in its place"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "length=\"-1\""'
            - 'after the load: no error at "step=\"x\""'
            - 'after the load: no error at "from=\"y\""'
            - 'after the load: no error at "type=\"bogus\""'
            - 'after the load: no error at "to=\"x\""'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: a parameter from an input shows nothing while it is invalid, with an info
doenetML: <mathInput name="n"/><p>a<sequence from="2" to="$n"/>b</p>
expect:
    shows: "[] ab"
    diagnostics:
        - { level: info, marks: to="$n" }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { shows: "[3] a2, 3b" }
    - do: typeMath
      name: n
      value: "x"
      expect:
          shows: "[x] ab"
          diagnostics:
              - { level: info, marks: to="$n" }
expectedFailures:
    js:
        ref: "#3798"
        reason: "the info marks the whole tag, and stays once the parameter is valid"
        fails:
            - 'after the load: no info at "to=\"$n\""'
            - 'after the load: unexpected info doenet-i0014 at "<sequence from=\"2\" to=\"$n\"/>"'
            - 'after step 1 (typeMath): unexpected info doenet-i0014 at "<sequence from=\"2\" to=\"$n\"/>"'
            - 'after step 2 (typeMath): no info at "to=\"$n\""'
            - 'after step 2 (typeMath): unexpected info doenet-i0014 at "<sequence from=\"2\" to=\"$n\"/>"'
    cells:
        ref: "#3798"
        reason: "no info"
        fails:
            - 'after the load: no info at "to=\"$n\""'
            - 'after step 2 (typeMath): no info at "to=\"$n\""'
```

```yaml case
name: a value written into an entry is gone once the length is invalid and valid again
doenetML: |
    <mathInput name="n" prefill="3"/>
    <p><sequence name="s" length="$n" fixed="false"/></p>
    <mathInput name="mi" bindValueTo="$s[3]"/>
expect: { shows: "[3] 1, 2, 3 [3]" }
steps:
    - { do: typeMath, name: mi, value: "10", expect: { shows: "[3] 1, 2, 10 [10]" } }
    - do: typeMath
      name: n
      value: x
      expect:
          shows: "[x] []"
          diagnostics:
              - { level: info, marks: length="$n" }
              - { level: info, marks: "$s[3]" }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[3] 1, 2, 3 [3]" } }
expectedFailures:
    js:
        ref: "#3798, #3395"
        reason: "the info for the length marks the whole tag and stays once the length is valid, and an index the shrunk sequence no longer reaches has no info"
        fails:
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
            - 'after step 2 (typeMath): no info at "$s[3]"'
            - 'unexpected info doenet-i0012 at "<sequence name=\"s\" length=\"$n\" fixed=\"false\"/>"'
    cells:
        ref: "#3799, #3798, #3949"
        reason: "a written value isn't taken, there is no info for the length, and the info at an index whose list may be shorter is decided at load and stays"
        fails:
            - "after step 1 (typeMath): shows"
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
            - 'unexpected info doenet-i0054 at "$s[3]"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a blank parameter, written or from an empty number, is ignored, with a warning at it
doenetML: |
    <p>a<sequence from="" to="3"/>b</p>
    <p>c<sequence from="2" to=""/>d</p>
    <p>e<sequence step="" length="3"/>f</p>
    <p>g<sequence length=""/>h</p>
    <setup><number name="nan"/></setup>
    <p>i<sequence from="2" to="$nan"/>j</p>
    <p>k<sequence type="math" from="$nan" to="3"/>l</p>
    <p>m<sequence type="math" from="2" to="$nan" length="3"/>n</p>
expect:
    shows: "a1, 2, 3b c2, 3, 4, 5, 6, 7, 8, 9, 10, 11d e1, 2, 3f g1, 2, 3, 4, 5, 6, 7, 8, 9, 10h i2, 3, 4, 5, 6, 7, 8, 9, 10, 11j k1, 2, 3l m2, 3, 4n"
    diagnostics:
        - { level: warning, marks: from="" }
        - { level: warning, marks: to="" }
        - { level: warning, marks: step="" }
        - { level: warning, marks: length="" }
        - { level: warning, marks: to="$nan" }
        - { level: warning, marks: from="$nan" }
        - { level: warning, marks: to="$nan" }
expectedFailures:
    js:
        ref: "#3798"
        reason: "each shows nothing, with an info at the whole tag and no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "from=\"\""'
            - 'after the load: no warning at "to=\"\""'
            - 'after the load: no warning at "step=\"\""'
            - 'after the load: no warning at "length=\"\""'
            - 'after the load: no warning at "to=\"$nan\""'
            - 'after the load: no warning at "from=\"$nan\""'
            - 'after the load: unexpected info doenet-i0014 at "<sequence from=\"\" to=\"3\"/>"'
            - 'after the load: unexpected info doenet-i0014 at "<sequence from=\"2\" to=\"\"/>"'
            - 'after the load: unexpected info doenet-i0013 at "<sequence step=\"\" length=\"3\"/>"'
            - 'after the load: unexpected info doenet-i0012 at "<sequence length=\"\"/>"'
            - 'after the load: unexpected info doenet-i0014 at "<sequence from=\"2\" to=\"$nan\"/>"'
            - 'after the load: unexpected info doenet-i0016 at "<sequence type=\"math\" from=\"$nan\" to=\"3\"/>"'
            - 'after the load: unexpected info doenet-i0016 at "<sequence type=\"math\" from=\"2\" to=\"$nan\" length=\"3\"/>"'
    cells:
        ref: "#3798"
        reason: "a blank written is ignored with no warning; one from an empty number shows nothing, and a math sequence reading it is unsupported (#3799)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "from=\"\""'
            - 'after the load: no warning at "to=\"\""'
            - 'after the load: no warning at "step=\"\""'
            - 'after the load: no warning at "length=\"\""'
            - 'after the load: no warning at "to=\"$nan\""'
            - 'after the load: no warning at "from=\"$nan\""'
            - 'after the load: unexpected error cells-unsupported at "<sequence type=\"math\" from=\"$nan\" to=\"3\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<sequence type=\"math\" from=\"2\" to=\"$nan\" length=\"3\"/>"'
```

## How it is shown

### sequence.display: entries are shown as numbers are, and the display settings act on them

**Statement.** A sequence's entries are shown rounded as a `<number>` is by default, so
`from="0" to="1" step="0.1"` shows `0.3` for the value counted as 0.1 + 0.1 + 0.1, which keeps its
value. `displayDigits`, `displayDecimals` and `padZeros` written on the sequence act on its entries,
and pass to a reference to one (INHERITANCE-1.8). Its items show separated by commas, or with
nothing between them with `displayWithCommas="false"`, which an extend may change (LISTS-1.1,
REFERENCES-1.5).

```yaml case
name: entries are rounded for display only
doenetML: <sequence name="s" from="0" to="1" step="0.1"/><p><number>10^17($s[4]-0.3)</number></p>
expect:
    shows: "0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1 5.55"
    references:
        - { ref: "$s[4]", value: 0.3 }
        - { ref: $s.numItems, value: 11 }
```

```yaml case
principle: INHERITANCE-1.8
name: display settings act on the entries and pass to a reference to one
doenetML: |
    <p><sequence name="r" from="0" to="0.3" step="0.1" displayDecimals="3" padZeros/></p>
    <sequence name="s" from="0.123456" step="1" length="2" displayDigits="2"/>
    <p><number>$s[1]</number> $s[2]</p>
    <p><sequence name="u" from="10" length="2" displayDigits="3" padZeros/></p>
    <p><number>$r[2]</number> <number>$u[1]</number></p>
expect: { shows: "0.000, 0.100, 0.200, 0.300 0.12, 1.1 0.12 1.1 10.0, 11.0 0.100 10.0" }
```

```yaml case
principle: [LISTS-1.1, REFERENCES-1.5]
name: displayWithCommas on a sequence and on its extend
doenetML: |
    <p><sequence name="s" from="1" to="3"/></p>
    <p><sequence name="t" from="1" to="3" displayWithCommas="false"/></p>
    <p><sequence extend="$s" displayWithCommas="false"/></p>
    <p><sequence extend="$t" displayWithCommas/></p>
expect: { shows: "1, 2, 3 1 2 3 1 2 3 1, 2, 3" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004, and every sequence shows commas"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas"'
```

```yaml case
principle: [LISTS-1.1, REFERENCES-1.5, INHERITANCE-1.8]
name: asList on a sequence is still read, and a reference to it, its extend and an extend of its paragraph keep the display
doenetML: |
    <p name="p1"><sequence name="nc" to="3" asList="false"/></p>
    <p>$nc</p>
    <p extend="$p1"/>
    <p><sequence extend="$nc"/></p>
    <p><sequence extend="$nc" asList/></p>
expect:
    shows: "1 2 3 1 2 3 1 2 3 1 2 3 1, 2, 3"
    diagnostics:
        - { level: warning, marks: asList="false" }
        - { level: warning, marks: asList }
expectedFailures:
    js:
        ref: "#2845"
        reason: "asList is read with no warning"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: no warning at "asList"'
    cells:
        ref: "#2957"
        reason: "the deprecation warning marks the whole tag, not the attribute"
        fails:
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: no warning at "asList"'
            - 'after the load: unexpected warning doenet-w0108 at "<sequence name=\"nc\" to=\"3\" asList=\"false\"/>"'
            - 'after the load: unexpected warning doenet-w0108 at "<sequence extend=\"$nc\" asList/>"'
```
